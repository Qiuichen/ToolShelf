use crate::dictionary::DictionaryEngine;
use crate::scanner::lnk::expand_env_vars;
use crate::scanner::portable::is_blacklisted_exe;
use crate::time_util::parse_registry_install_date;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_64KEY};
use winreg::{HKEY, RegKey};

#[derive(Debug, Clone)]
pub struct RawRegistryApp {
    pub reg_key_id: String,
    pub display_name: String,
    pub display_version: String,
    pub publisher: String,
    pub install_location: Option<String>,
    pub inferred_exe: Option<PathBuf>,
    pub uninstall_string: Option<String>,
    pub quiet_uninstall_string: Option<String>,
    pub registry_url: Option<String>,
    pub install_date: Option<String>,
    pub is_runtime: bool,
}

pub fn scan_registry_installed(
    blacklist: &[String],
    dict: &DictionaryEngine,
) -> Vec<RawRegistryApp> {
    let branches: &[(HKEY, &str, u32, &str)] = &[
        (
            HKEY_LOCAL_MACHINE,
            "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall",
            KEY_READ | KEY_WOW64_64KEY,
            "hklm64",
        ),
        (
            HKEY_LOCAL_MACHINE,
            "SOFTWARE\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\Uninstall",
            KEY_READ | KEY_WOW64_64KEY,
            "hklm32",
        ),
        (
            HKEY_CURRENT_USER,
            "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall",
            KEY_READ,
            "hkcu",
        ),
    ];

    let mut results = Vec::new();
    let mut seen_subkeys: HashSet<String> = HashSet::new();

    for &(hive, subkey_path, flags, tag) in branches {
        let root = RegKey::predef(hive);
        let Ok(uninst_root) = root.open_subkey_with_flags(subkey_path, flags) else {
            continue;
        };

        for sub_res in uninst_root.enum_keys() {
            let Ok(sub_name) = sub_res else {
                continue;
            };
            let Ok(sub_key) = uninst_root.open_subkey_with_flags(&sub_name, flags) else {
                continue;
            };

            let display_name = read_reg_string(&sub_key, "DisplayName");
            if display_name.is_empty() {
                continue;
            }

            // Filter 1: SystemComponent == 1
            if read_reg_dword(&sub_key, "SystemComponent") == Some(1)
                || read_reg_string(&sub_key, "SystemComponent") == "1"
            {
                continue;
            }

            // Filter 2: ParentKeyName / ParentDisplayName non-empty (patches & subcomponents)
            if !read_reg_string(&sub_key, "ParentKeyName").is_empty()
                || !read_reg_string(&sub_key, "ParentDisplayName").is_empty()
            {
                continue;
            }

            // Filter 3: ReleaseType is Update / Hotfix / Security Update
            let release_type = read_reg_string(&sub_key, "ReleaseType").to_lowercase();
            if matches!(
                release_type.as_str(),
                "update" | "hotfix" | "security update" | "update rollup" | "servicepack"
            ) {
                continue;
            }

            // Deduplicate identical subkey + display_name across views
            let dedup_sig = format!("{}|{}", sub_name.to_lowercase(), display_name.to_lowercase());
            if !seen_subkeys.insert(dedup_sig) {
                continue;
            }

            let display_version = read_reg_string(&sub_key, "DisplayVersion");
            let publisher = read_reg_string(&sub_key, "Publisher");
            let install_location_raw = expand_env_vars(&read_reg_string(&sub_key, "InstallLocation"));
            let display_icon_raw = expand_env_vars(&read_reg_string(&sub_key, "DisplayIcon"));
            let uninstall_raw = expand_env_vars(&read_reg_string(&sub_key, "UninstallString"));
            let quiet_uninstall_raw =
                expand_env_vars(&read_reg_string(&sub_key, "QuietUninstallString"));
            let url_about = read_reg_string(&sub_key, "URLInfoAbout");
            let help_link = read_reg_string(&sub_key, "HelpLink");
            let install_date = parse_registry_install_date(&read_reg_string(&sub_key, "InstallDate"));

            let uninstall_string = non_empty_opt(&uninstall_raw);
            let quiet_uninstall_string = non_empty_opt(&quiet_uninstall_raw);
            if uninstall_string.is_none() && quiet_uninstall_string.is_none() {
                continue;
            }

            let registry_url = pick_valid_http_url(&url_about)
                .or_else(|| pick_valid_http_url(&help_link));

            let install_location = clean_dir_string(&install_location_raw);
            let is_runtime = detect_is_runtime(&display_name, &publisher);

            let inferred_exe = infer_installed_main_exe(
                &display_name,
                &display_icon_raw,
                install_location.as_deref(),
                uninstall_string.as_deref(),
                blacklist,
                dict,
            );

            let reg_key_id = format!("reg://{}/{}", tag, sub_name.to_lowercase());

            results.push(RawRegistryApp {
                reg_key_id,
                display_name,
                display_version,
                publisher,
                install_location,
                inferred_exe,
                uninstall_string: uninstall_string.or_else(|| quiet_uninstall_string.clone()),
                quiet_uninstall_string,
                registry_url,
                install_date,
                is_runtime,
            });
        }
    }

    results
}

fn read_reg_string(key: &RegKey, name: &str) -> String {
    key.get_value::<String, _>(name)
        .unwrap_or_default()
        .trim()
        .trim_matches('\0')
        .trim()
        .to_string()
}

fn read_reg_dword(key: &RegKey, name: &str) -> Option<u32> {
    key.get_value::<u32, _>(name).ok()
}

fn non_empty_opt(s: &str) -> Option<String> {
    let t = s.trim();
    if t.is_empty() {
        None
    } else {
        Some(t.to_string())
    }
}

fn pick_valid_http_url(s: &str) -> Option<String> {
    let t = s.trim();
    let lower = t.to_lowercase();
    if lower.starts_with("https://") || lower.starts_with("http://") {
        Some(t.to_string())
    } else {
        None
    }
}

fn clean_dir_string(raw: &str) -> Option<String> {
    let cleaned = raw.trim().trim_matches('"').trim();
    if cleaned.is_empty() {
        return None;
    }
    let p = Path::new(cleaned);
    if p.is_dir() {
        Some(cleaned.to_string())
    } else {
        None
    }
}

/// Strip quotes and trailing icon index (e.g. `"C:\Program Files\App\App.exe",0` -> `C:\Program Files\App\App.exe`)
pub fn clean_display_icon_path(raw: &str) -> Option<PathBuf> {
    let mut s = raw.trim();
    if s.is_empty() {
        return None;
    }

    // Strip trailing `,<number>` icon index if present
    if let Some(comma_idx) = s.rfind(',') {
        let suffix = s[comma_idx + 1..].trim();
        if !suffix.is_empty()
            && suffix
                .chars()
                .enumerate()
                .all(|(i, c)| c.is_ascii_digit() || (i == 0 && c == '-'))
        {
            s = s[..comma_idx].trim();
        }
    }

    s = s.trim_matches('"').trim();
    // If arguments remain after `.exe`, isolate up to `.exe`
    let lower = s.to_lowercase();
    if let Some(exe_end) = lower.find(".exe") {
        let candidate = s[..exe_end + 4].trim_matches('"').trim();
        return Some(PathBuf::from(candidate));
    }
    None
}

fn infer_installed_main_exe(
    display_name: &str,
    display_icon_raw: &str,
    install_location: Option<&str>,
    uninstall_string: Option<&str>,
    blacklist: &[String],
    dict: &DictionaryEngine,
) -> Option<PathBuf> {
    // Strategy 1: Cleaned DisplayIcon points directly to a valid non-uninstaller/non-system `.exe`
    if let Some(icon_exe) = clean_display_icon_path(display_icon_raw) {
        if is_valid_main_exe_candidate(&icon_exe, blacklist) {
            return Some(icon_exe);
        }
    }

    // Strategy 2: Scan InstallLocation (depth 1-2) for best matching `.exe`
    let candidate_dir: Option<PathBuf> = install_location
        .map(PathBuf::from)
        .filter(|p| p.is_dir() && !is_broad_system_dir(p))
        .or_else(|| {
            // Fallback when installer omitted InstallLocation: check uninstaller's own folder if dedicated
            let uninst = uninstall_string?;
            let uninst_exe = clean_display_icon_path(uninst)?;
            let parent = uninst_exe.parent()?.to_path_buf();
            if parent.is_dir() && !is_broad_system_dir(&parent) {
                Some(parent)
            } else {
                None
            }
        });

    let dir = candidate_dir?;
    let mut candidates: Vec<(PathBuf, u32)> = Vec::new();
    collect_install_dir_exes(&dir, 1, 2, blacklist, &mut candidates);

    if candidates.is_empty() {
        return None;
    }
    if candidates.len() == 1 {
        return Some(candidates.remove(0).0);
    }

    // Score candidates by dictionary match, name similarity with DisplayName, and depth preference
    let disp_norm = normalize_alnum(display_name);
    let mut best_score: i32 = -1;
    let mut best_path: Option<PathBuf> = None;

    for (path, depth) in candidates {
        let Some(fname) = path.file_name().and_then(|s| s.to_str()) else {
            continue;
        };
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or(fname);
        let stem_norm = normalize_alnum(stem);

        let mut score: i32 = 0;
        if depth == 1 {
            score += 20;
        }
        if dict.matches_exe_filename_quick(fname) {
            score += 80;
        }
        if !stem_norm.is_empty() && !disp_norm.is_empty() {
            if disp_norm == stem_norm {
                score += 70;
            } else if disp_norm.contains(&stem_norm) && stem_norm.len() >= 3 {
                score += 45;
            } else if stem_norm.contains(&disp_norm) && disp_norm.len() >= 3 {
                score += 40;
            }
        }
        if let Ok(meta) = fs::metadata(&path) {
            // Slightly prefer substantial GUI binaries over tiny 20KB CLI stubs
            if meta.len() > 150 * 1024 {
                score += 10;
            }
        }

        if score > best_score {
            best_score = score;
            best_path = Some(path);
        }
    }

    if best_score >= 30 {
        best_path
    } else {
        None
    }
}

fn collect_install_dir_exes(
    dir: &Path,
    current_depth: u32,
    max_depth: u32,
    blacklist: &[String],
    out: &mut Vec<(PathBuf, u32)>,
) {
    if current_depth > max_depth || out.len() > 40 {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry_res in entries {
        let Ok(entry) = entry_res else {
            continue;
        };
        let path = entry.path();
        if path.is_file() {
            if is_valid_main_exe_candidate(&path, blacklist) {
                out.push((path, current_depth));
            }
        } else if current_depth < max_depth && path.is_dir() {
            collect_install_dir_exes(&path, current_depth + 1, max_depth, blacklist, out);
        }
    }
}

fn is_valid_main_exe_candidate(path: &Path, blacklist: &[String]) -> bool {
    let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
        return false;
    };
    if !ext.eq_ignore_ascii_case("exe") || !path.is_file() {
        return false;
    }
    let Some(fname) = path.file_name().and_then(|n| n.to_str()) else {
        return false;
    };
    let lower = fname.to_lowercase();
    if matches!(
        lower.as_str(),
        "msiexec.exe" | "rundll32.exe" | "cmd.exe" | "powershell.exe" | "regsvr32.exe"
    ) {
        return false;
    }
    if lower.contains("arpcache") || lower.contains("windows\\installer") {
        return false;
    }
    let full_lower = path.to_string_lossy().to_lowercase();
    if full_lower.contains("\\windows\\installer\\") || full_lower.contains("\\system32\\msiexec") {
        return false;
    }
    !is_blacklisted_exe(fname, blacklist)
}

fn is_broad_system_dir(dir: &Path) -> bool {
    let s = dir
        .to_string_lossy()
        .trim_end_matches('\\')
        .to_lowercase();
    if s.len() <= 3 && s.ends_with(':') {
        return true;
    }
    matches!(
        s.as_str(),
        "c:\\windows"
            | "c:\\windows\\system32"
            | "c:\\windows\\syswow64"
            | "c:\\program files"
            | "c:\\program files (x86)"
            | "c:\\programdata"
            | "c:\\users"
    )
}

fn normalize_alnum(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(|c| c.to_lowercase())
        .collect()
}

pub fn detect_is_runtime(display_name: &str, publisher: &str) -> bool {
    let n = display_name.to_lowercase();
    let p = publisher.to_lowercase();

    if n.contains("visual c++") && (n.contains("redistributable") || n.contains("runtime")) {
        return true;
    }
    if n.starts_with("kb") && n[2..].chars().take(4).all(|c| c.is_ascii_digit()) {
        return true;
    }
    let runtime_phrases = [
        "microsoft .net",
        "windows desktop runtime",
        "asp.net core",
        "windows software development kit",
        "windows sdk",
        "windows app certification kit",
        "universal crt",
        "winrt intellisense",
        "msvc v14",
        "vs_minshell",
        "vs_community",
        "vs_buildtools",
        "clickonce bootstrapper",
        "entity framework",
        "icecap_collection",
        "vcpp_crt.redist",
        "microsoft visual studio setup",
        "diagnosticsHub_collection",
        "edge webview2 runtime",
        "vulkan run time",
    ];
    if runtime_phrases.iter().any(|kw| n.contains(kw)) {
        return true;
    }
    if p.contains("microsoft")
        && (n.contains("redistributable")
            || n.contains("targeting pack")
            || n.contains("host fx resolver")
            || n.contains("shared framework")
            || n.contains("apphost pack"))
    {
        return true;
    }
    false
}
