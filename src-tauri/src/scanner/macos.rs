//! macOS `.app` bundle & Homebrew CLI scanning helpers.
//! Pure std + `plist` crate so it compiles and is unit-tested on every platform.
#![allow(dead_code)]

use crate::dictionary::DictionaryEngine;
use crate::scanner::{FileMeta, RawInstalledApp};
use crate::time_util::system_time_to_date;
use std::collections::HashSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Default)]
pub struct MacBundleInfo {
    pub name: String,
    pub version: String,
    pub bundle_id: Option<String>,
    pub publisher: String,
    pub executable: Option<String>,
    pub icon_path: Option<PathBuf>,
}

/// Parse `<App>.app/Contents/Info.plist` (supports both Apple binary plist and XML plist).
pub fn parse_app_bundle(app_dir: &Path) -> Option<MacBundleInfo> {
    let contents = app_dir.join("Contents");
    let plist_path = contents.join("Info.plist");
    if !plist_path.is_file() {
        return None;
    }

    let val = plist::Value::from_file(&plist_path).ok()?;
    let dict = val.as_dictionary()?;

    let str_field = |key: &str| -> Option<String> {
        dict.get(key)
            .and_then(|v| v.as_string())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
    };

    let stem = app_dir
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "Unknown App".to_string());

    let name = str_field("CFBundleDisplayName")
        .or_else(|| str_field("CFBundleName"))
        .unwrap_or(stem);

    let version = str_field("CFBundleShortVersionString")
        .or_else(|| str_field("CFBundleVersion"))
        .unwrap_or_default();

    let bundle_id = str_field("CFBundleIdentifier");
    let executable = str_field("CFBundleExecutable");

    let publisher = str_field("NSHumanReadableCopyright")
        .map(|s| clean_copyright(&s))
        .unwrap_or_default();

    let resources = contents.join("Resources");
    let icon_path = resolve_mac_icon(&resources, str_field("CFBundleIconFile").as_deref())
        .or_else(|| resolve_mac_icon(&resources, str_field("CFBundleIconName").as_deref()))
        .or_else(|| find_any_icns(&resources));

    Some(MacBundleInfo {
        name,
        version,
        bundle_id,
        publisher,
        executable,
        icon_path,
    })
}

fn clean_copyright(raw: &str) -> String {
    let trimmed = raw
        .replace("Copyright", "")
        .replace("©", "")
        .replace("All rights reserved.", "")
        .replace("All Rights Reserved.", "");
    trimmed.trim().trim_matches([',', '.', '-']).trim().to_string()
}

fn resolve_mac_icon(resources: &Path, icon_name: Option<&str>) -> Option<PathBuf> {
    let raw = icon_name?.trim();
    if raw.is_empty() || !resources.is_dir() {
        return None;
    }
    let direct = resources.join(raw);
    if direct.is_file() {
        return Some(direct);
    }
    for ext in ["icns", "png"] {
        let with_ext = resources.join(format!("{}.{}", raw, ext));
        if with_ext.is_file() {
            return Some(with_ext);
        }
    }
    None
}

fn find_any_icns(resources: &Path) -> Option<PathBuf> {
    let rd = fs::read_dir(resources).ok()?;
    for ent in rd.flatten() {
        let p = ent.path();
        if p.is_file()
            && p.extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case("icns"))
        {
            return Some(p);
        }
    }
    None
}

pub fn file_meta(path: &Path) -> FileMeta {
    let mut meta = FileMeta::default();
    if let Ok(m) = fs::metadata(path) {
        if let Ok(t) = m.modified() {
            meta.file_modified_date = system_time_to_date(t);
        }
    }

    if path.is_dir()
        && path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("app"))
    {
        if let Some(info) = parse_app_bundle(path) {
            meta.product_name = Some(info.name);
            meta.version = if info.version.is_empty() {
                None
            } else {
                Some(info.version)
            };
            meta.company_name = if info.publisher.is_empty() {
                None
            } else {
                Some(info.publisher)
            };
            meta.bundle_id = info.bundle_id;
            meta.exe_name_hint = info.executable.or_else(|| {
                path.file_stem().map(|s| s.to_string_lossy().to_string())
            });
            meta.icon_hint = info.icon_path;
        }
    }
    meta
}

fn home_dir() -> PathBuf {
    env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/Users/Shared"))
}

pub fn scan_installed(dict: &DictionaryEngine) -> Vec<RawInstalledApp> {
    let home = home_dir();
    let app_roots = [
        PathBuf::from("/Applications"),
        home.join("Applications"),
        PathBuf::from("/Applications/Utilities"),
    ];

    let mut out = Vec::new();
    let mut seen_bundles: HashSet<String> = HashSet::new();
    let mut seen_bins: HashSet<String> = HashSet::new();

    for root in &app_roots {
        collect_app_bundles(root, 0, 2, &mut |app_path| {
            let Some(info) = parse_app_bundle(app_path) else {
                return;
            };
            let bid_lower = info
                .bundle_id
                .as_deref()
                .unwrap_or("")
                .to_lowercase();
            if bid_lower.contains("toolshelf") || info.name.eq_ignore_ascii_case("ToolShelf") {
                return;
            }
            let dedup_key = if !bid_lower.is_empty() {
                bid_lower.clone()
            } else {
                app_path.to_string_lossy().to_lowercase()
            };
            if !seen_bundles.insert(dedup_key) {
                return;
            }

            let is_apple_system = bid_lower.starts_with("com.apple.");
            let install_date = fs::metadata(app_path)
                .ok()
                .and_then(|m| m.modified().ok())
                .and_then(system_time_to_date);

            let path_str = app_path.to_string_lossy().to_string();
            let exe_hint = info.executable.clone().or_else(|| {
                app_path.file_stem().map(|s| s.to_string_lossy().to_string())
            });
            if let Some(ref h) = exe_hint {
                seen_bins.insert(h.to_lowercase());
            }

            out.push(RawInstalledApp {
                key_id: format!("macapp://{}", path_str.to_lowercase()),
                display_name: info.name,
                display_version: info.version,
                publisher: info.publisher,
                install_location: app_path
                    .parent()
                    .map(|p| p.to_string_lossy().to_string()),
                exe_path: Some(app_path.to_path_buf()),
                bundle_id: info.bundle_id,
                exe_name_hint: exe_hint,
                summary_hint: None,
                category_hint: None,
                icon_hint: info.icon_path,
                uninstall_kind: if is_apple_system {
                    None
                } else {
                    Some("trash_app_bundle".to_string())
                },
                uninstall_string: if is_apple_system {
                    None
                } else {
                    Some(format!("将 {} 移入 macOS 废纸篓", path_str))
                },
                quiet_uninstall_string: None,
                registry_url: None,
                install_date,
                is_runtime: is_apple_system,
            });
        });
    }

    // Homebrew / local CLI tools that match the offline dictionary (brew, ffmpeg, yt-dlp, pandoc, lazygit, 7zz...)
    let cli_dirs = [
        PathBuf::from("/opt/homebrew/bin"),
        PathBuf::from("/usr/local/bin"),
    ];
    for dir in cli_dirs {
        let Ok(rd) = fs::read_dir(&dir) else { continue };
        for ent in rd.flatten() {
            let name = ent.file_name().to_string_lossy().to_string();
            if !dict.matches_exe_filename_quick(&name) || !seen_bins.insert(name.to_lowercase()) {
                continue;
            }
            let p = ent.path();
            let ps = p.to_string_lossy().to_string();
            let is_brew = dir.starts_with("/opt/homebrew");
            let uninst = if is_brew {
                Some(format!("brew uninstall {}", name))
            } else {
                None
            };
            out.push(RawInstalledApp {
                key_id: format!("macbin://{}", ps.to_lowercase()),
                display_name: name.clone(),
                display_version: String::new(),
                publisher: if is_brew {
                    "Homebrew".to_string()
                } else {
                    String::new()
                },
                install_location: Some(dir.to_string_lossy().to_string()),
                exe_path: Some(p.clone()),
                bundle_id: None,
                exe_name_hint: Some(name),
                summary_hint: None,
                category_hint: None,
                icon_hint: None,
                uninstall_kind: uninst.as_ref().map(|_| "command_hint".to_string()),
                uninstall_string: uninst,
                quiet_uninstall_string: None,
                registry_url: None,
                install_date: fs::metadata(&p)
                    .ok()
                    .and_then(|m| m.modified().ok())
                    .and_then(system_time_to_date),
                is_runtime: false,
            });
        }
    }

    out
}

fn collect_app_bundles<F: FnMut(&Path)>(dir: &Path, depth: u32, max_depth: u32, cb: &mut F) {
    if depth > max_depth || !dir.is_dir() {
        return;
    }
    let Ok(rd) = fs::read_dir(dir) else { return };
    for ent in rd.flatten() {
        let p = ent.path();
        if !p.is_dir() {
            continue;
        }
        if p.extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("app"))
        {
            cb(&p);
        } else if depth < max_depth {
            collect_app_bundles(&p, depth + 1, max_depth, cb);
        }
    }
}
