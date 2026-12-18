use crate::dictionary::DictionaryEngine;
use crate::models::FloodDirNotice;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Default)]
pub struct PortableScanOutput {
    pub exe_paths: Vec<PathBuf>,
    pub skipped_flood_dirs: Vec<FloodDirNotice>,
}

pub fn scan_portable_dirs(
    scan_dirs: &[String],
    max_depth: u32,
    max_exes_per_dir: usize,
    blacklist: &[String],
    dict: &DictionaryEngine,
) -> PortableScanOutput {
    let clamped_depth = max_depth.clamp(1, 5);
    let flood_threshold = if max_exes_per_dir == 0 {
        15
    } else {
        max_exes_per_dir
    };
    let mut output = PortableScanOutput::default();

    for dir_str in scan_dirs {
        let root = Path::new(dir_str.trim());
        if !root.is_dir() {
            continue;
        }
        walk_dir_recursive(
            root,
            1,
            clamped_depth,
            flood_threshold,
            blacklist,
            dict,
            &mut output,
        );
    }

    output
}

fn walk_dir_recursive(
    dir: &Path,
    current_depth: u32,
    max_depth: u32,
    flood_threshold: usize,
    blacklist: &[String],
    dict: &DictionaryEngine,
    output: &mut PortableScanOutput,
) {
    if current_depth > max_depth {
        return;
    }

    let Ok(read_dir) = fs::read_dir(dir) else {
        return;
    };

    let mut direct_items: Vec<PathBuf> = Vec::new();
    let mut subdirs: Vec<PathBuf> = Vec::new();

    for entry_res in read_dir {
        let Ok(entry) = entry_res else {
            continue;
        };
        let Ok(ft) = entry.file_type() else {
            continue;
        };
        if ft.is_symlink() {
            continue;
        }
        let path = entry.path();
        if ft.is_dir() {
            if let Some(dname) = path.file_name().and_then(|n| n.to_str()) {
                let dl = dname.to_lowercase();
                if dl.starts_with('.')
                    || matches!(
                        dl.as_str(),
                        "$recycle.bin"
                            | "system volume information"
                            | "node_modules"
                            | "__pycache__"
                            | "locales"
                            | "resources"
                    )
                {
                    continue;
                }
                // On macOS, `.app` bundle directory is a portable application itself — do not descend inside!
                #[cfg(target_os = "macos")]
                if dl.ends_with(".app") {
                    if !is_blacklisted_exe(dname, blacklist) {
                        direct_items.push(path);
                    }
                    continue;
                }
            }
            subdirs.push(path);
        } else if ft.is_file() {
            if is_portable_candidate_file(&path, blacklist) {
                direct_items.push(path);
            }
        }
    }

    if direct_items.len() > flood_threshold {
        let total = direct_items.len();
        let mut kept = 0usize;
        for item in direct_items {
            if let Some(fname) = item.file_name().and_then(|n| n.to_str()) {
                if dict.matches_exe_filename_quick(fname) {
                    output.exe_paths.push(item);
                    kept += 1;
                }
            }
        }
        output.skipped_flood_dirs.push(FloodDirNotice {
            dir_path: dir.to_string_lossy().to_string(),
            total_exes: total,
            kept_matched: kept,
        });
    } else {
        output.exe_paths.extend(direct_items);
    }

    if current_depth < max_depth {
        for sub in subdirs {
            walk_dir_recursive(
                &sub,
                current_depth + 1,
                max_depth,
                flood_threshold,
                blacklist,
                dict,
                output,
            );
        }
    }
}

fn is_portable_candidate_file(path: &Path, blacklist: &[String]) -> bool {
    let Some(fname) = path.file_name().and_then(|n| n.to_str()) else {
        return false;
    };
    if is_blacklisted_exe(fname, blacklist) {
        return false;
    }

    #[cfg(target_os = "windows")]
    {
        path.extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("exe"))
    }

    #[cfg(not(target_os = "windows"))]
    {
        let lower = fname.to_lowercase();
        if lower.ends_with(".appimage") {
            return true;
        }
        // Skip obvious non-program assets
        if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
            let el = ext.to_lowercase();
            if matches!(
                el.as_str(),
                "txt" | "md" | "json" | "yaml" | "yml" | "toml" | "ini" | "cfg" | "conf" | "log"
                    | "png" | "jpg" | "jpeg" | "gif" | "svg" | "ico" | "icns" | "pdf" | "zip"
                    | "tar" | "gz" | "xz" | "7z" | "rar" | "deb" | "rpm" | "dmg" | "pkg" | "so"
                    | "dylib" | "a" | "o" | "py" | "js" | "ts" | "sh" | "desktop"
            ) {
                return false;
            }
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            if let Ok(meta) = fs::metadata(path) {
                return (meta.permissions().mode() & 0o111) != 0;
            }
        }
        false
    }
}

/// Case-insensitive wildcard (`*`) filename blacklist matcher.
pub fn is_blacklisted_exe(filename: &str, patterns: &[String]) -> bool {
    let fname_lower = filename.trim().to_lowercase();
    for pat in patterns {
        let p = pat.trim().to_lowercase();
        if p.is_empty() {
            continue;
        }
        if wildcard_match(&p, &fname_lower) {
            return true;
        }
    }
    false
}

pub fn wildcard_match(pattern: &str, text: &str) -> bool {
    if pattern == "*" {
        return true;
    }
    if !pattern.contains('*') {
        return pattern == text;
    }

    let parts: Vec<&str> = pattern.split('*').collect();
    let starts_with_star = pattern.starts_with('*');
    let ends_with_star = pattern.ends_with('*');

    let mut pos = 0usize;
    for (idx, part) in parts.iter().enumerate() {
        if part.is_empty() {
            continue;
        }
        if idx == 0 && !starts_with_star {
            if !text.starts_with(part) {
                return false;
            }
            pos = part.len();
        } else if idx == parts.len() - 1 && !ends_with_star {
            if !text[pos..].ends_with(part) {
                return false;
            }
            pos = text.len();
        } else if let Some(found) = text[pos..].find(part) {
            pos += found + part.len();
        } else {
            return false;
        }
    }
    true
}
