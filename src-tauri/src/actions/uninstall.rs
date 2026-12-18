use crate::models::{AppConfig, AppItem, AppSource, FolderDeleteCheck, PortableRemoveMode};
use crate::scanner::{clean_display_path, normalize_exe_path};
use crate::time_util::format_bytes;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

/// Launch the official uninstaller on Windows (`UninstallString`), or move a macOS `.app` bundle
/// cleanly into Finder Trash (`trash::delete`). Never permanently deletes files!
pub fn run_official_uninstaller(
    uninstall_cmd: &str,
    uninstall_kind: Option<&str>,
    exe_path: Option<&str>,
) -> Result<String, String> {
    // macOS installed `.app` bundle -> move `.app` safely to Finder Trash
    if uninstall_kind == Some("trash_app_bundle") {
        let Some(app_path_str) = exe_path else {
            return Err("未找到目标 .app 路径".to_string());
        };
        let p = Path::new(app_path_str);
        if p.exists() {
            trash::delete(p).map_err(|e| format!("将应用移入废纸篓失败: {}", e))?;
        }
        return Ok(format!("已将 {} 安全移入系统废纸篓（可随时还原）", app_path_str));
    }

    if uninstall_kind == Some("command_hint") {
        return Err(format!(
            "该软件由系统包管理器安装，请复制以下命令在终端中安全卸载：{}",
            uninstall_cmd
        ));
    }

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::ffi::OsStrExt;
        use std::ptr;
        use windows_sys::Win32::UI::Shell::ShellExecuteW;
        use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

        let trimmed = uninstall_cmd.trim();
        if trimmed.is_empty() {
            return Err("该条目不包含系统卸载命令".to_string());
        }

        let (file_part, args_part) = split_command_line(trimmed);
        if file_part.is_empty() {
            return Err("无法解析系统卸载程序路径".to_string());
        }

        let wide_verb: Vec<u16> = "open".encode_utf16().chain(std::iter::once(0)).collect();
        let wide_file: Vec<u16> = file_part.encode_utf16().chain(std::iter::once(0)).collect();
        let wide_args: Option<Vec<u16>> = if args_part.is_empty() {
            None
        } else {
            Some(args_part.encode_utf16().chain(std::iter::once(0)).collect())
        };

        let work_dir_wide: Option<Vec<u16>> = Path::new(&file_part)
            .parent()
            .filter(|p| p.is_dir())
            .map(|p| {
                p.as_os_str()
                    .encode_wide()
                    .chain(std::iter::once(0))
                    .collect()
            });

        let code = unsafe {
            ShellExecuteW(
                ptr::null_mut(),
                wide_verb.as_ptr(),
                wide_file.as_ptr(),
                wide_args
                    .as_ref()
                    .map(|v| v.as_ptr())
                    .unwrap_or(ptr::null()),
                work_dir_wide
                    .as_ref()
                    .map(|v| v.as_ptr())
                    .unwrap_or(ptr::null()),
                SW_SHOWNORMAL,
            ) as isize
        };

        if code <= 32 {
            if code == 5 {
                return Err("已取消卸载程序管理员授权（UAC）".to_string());
            }
            return Err(format!(
                "拉起官方卸载程序失败（返回码: {}，命令: {}）",
                code, trimmed
            ));
        }

        Ok("已拉起系统官方卸载向导".to_string())
    }

    #[cfg(not(target_os = "windows"))]
    {
        Err(format!("请在终端运行卸载命令：{}", uninstall_cmd))
    }
}

/// Split a Registry `UninstallString` into `(executable, arguments)`:
pub fn split_command_line(cmd: &str) -> (String, String) {
    let s = cmd.trim();
    if let Some(rest) = s.strip_prefix('"') {
        if let Some(end_quote) = rest.find('"') {
            let exe = rest[..end_quote].trim().to_string();
            let args = rest[end_quote + 1..].trim().to_string();
            return (exe, args);
        }
    }

    let lower = s.to_lowercase();
    if lower.starts_with("msiexec.exe") {
        let args = s["msiexec.exe".len()..].trim().to_string();
        return ("msiexec.exe".to_string(), args);
    }
    if lower.starts_with("msiexec ") || lower.starts_with("msiexec/") {
        let args = s["msiexec".len()..].trim().to_string();
        return ("msiexec.exe".to_string(), args);
    }

    let mut search_from = 0usize;
    while let Some(rel) = lower[search_from..].find(".exe") {
        let end_exe = search_from + rel + 4;
        let at_boundary = end_exe == s.len()
            || s[end_exe..]
                .chars()
                .next()
                .is_some_and(|c| c.is_whitespace() || c == '/');
        if at_boundary {
            let candidate = s[..end_exe].trim();
            if Path::new(candidate).is_file() || end_exe == s.len() {
                let args = s[end_exe..].trim().to_string();
                return (candidate.to_string(), args);
            }
        }
        search_from = end_exe;
    }

    if let Some(ws) = s.find(char::is_whitespace) {
        (s[..ws].to_string(), s[ws..].trim().to_string())
    } else {
        (s.to_string(), String::new())
    }
}

/// Evaluate all 5 mandatory pre-flight safety conditions before unlocking "Move Dedicated Folder to Recycle Bin".
pub fn check_folder_delete_safety(
    target: &AppItem,
    all_apps: &[AppItem],
    config: &AppConfig,
) -> FolderDeleteCheck {
    if target.source == AppSource::Installed && target.uninstall_string.is_some() {
        return FolderDeleteCheck {
            allowed: false,
            reason: Some("该软件为系统已安装软件，请使用对应的卸载方式".to_string()),
            folder_path: String::new(),
            file_count: 0,
            total_bytes: 0,
            formatted_size: "0 B".to_string(),
        };
    }

    let Some(ref exe_str) = target.exe_path else {
        return FolderDeleteCheck {
            allowed: false,
            reason: Some("未绑定可执行文件路径".to_string()),
            folder_path: String::new(),
            file_count: 0,
            total_bytes: 0,
            formatted_size: "0 B".to_string(),
        };
    };

    let exe_path = Path::new(exe_str);
    let Some(parent_dir) = exe_path.parent() else {
        return FolderDeleteCheck {
            allowed: false,
            reason: Some("无法解析父目录".to_string()),
            folder_path: String::new(),
            file_count: 0,
            total_bytes: 0,
            formatted_size: "0 B".to_string(),
        };
    };

    let display_folder = clean_display_path(parent_dir);
    if !parent_dir.is_dir() {
        return FolderDeleteCheck {
            allowed: false,
            reason: Some("所在文件夹已不存在".to_string()),
            folder_path: display_folder,
            file_count: 0,
            total_bytes: 0,
            formatted_size: "0 B".to_string(),
        };
    }

    let parent_norm = normalize_dir_key(parent_dir);

    // Condition 1: Parent directory cannot be filesystem / drive root
    if parent_dir.parent().is_none() || is_filesystem_root(&parent_norm) {
        return locked_check(
            display_folder,
            "已锁定：所在目录为磁盘根目录（严禁删除根目录）",
        );
    }

    // Condition 2: Parent directory cannot be a critical OS / user directory (or contain ToolShelf itself)
    if let Some(sys_reason) = check_critical_system_or_self_dir(&parent_norm) {
        return locked_check(display_folder, &sys_reason);
    }

    // Condition 3: Parent directory cannot equal any configured `scan_dirs` root
    for scan_root in &config.scan_dirs {
        let root_norm = normalize_dir_key(Path::new(scan_root.trim()));
        if !root_norm.is_empty() && parent_norm == root_norm {
            return locked_check(
                display_folder,
                "已锁定：该程序直接位于您配置的公共“扫描根目录”下，为防误删其他工具，仅允许移入单个程序文件",
            );
        }
    }

    // Condition 4: Parent directory must NOT contain any other distinct recorded software in the scan index
    let sep = if cfg!(target_os = "windows") { "\\" } else { "/" };
    let folder_prefix = format!("{}{}", parent_norm, sep);
    for other in all_apps {
        if other.id == target.id {
            continue;
        }
        if let Some(ref other_exe) = other.exe_path {
            let other_norm = normalize_exe_path(Path::new(other_exe));
            if other_norm.starts_with(&folder_prefix) {
                return locked_check(
                    display_folder,
                    &format!(
                        "已锁定：该目录内还包含其他已收录工具「{}」，禁止整目录移除",
                        other.name
                    ),
                );
            }
        }
    }

    let (file_count, total_bytes) = calc_dir_stats(parent_dir);

    FolderDeleteCheck {
        allowed: true,
        reason: None,
        folder_path: display_folder,
        file_count,
        total_bytes,
        formatted_size: format_bytes(total_bytes),
    }
}

/// Execute portable tool removal strictly via OS Trash / Recycle Bin (`trash::delete`) — NEVER permanent deletion!
pub fn execute_portable_remove(
    target_id: &str,
    mode: PortableRemoveMode,
    confirmed_folder_twice: bool,
    apps: &mut Vec<AppItem>,
    config: &AppConfig,
) -> Result<String, String> {
    let idx = apps
        .iter()
        .position(|a| a.id == target_id)
        .ok_or_else(|| "未找到对应的工具条目".to_string())?;

    match mode {
        PortableRemoveMode::HideOnly => {
            apps[idx].hidden = true;
            Ok(format!(
                "已将「{}」从列表隐藏（未改动磁盘文件，可在左侧“已隐藏”中恢复）",
                apps[idx].name
            ))
        }
        PortableRemoveMode::TrashExeOnly => {
            let app_name = apps[idx].name.clone();
            if let Some(ref exe_str) = apps[idx].exe_path {
                let p = Path::new(exe_str);
                if p.exists() {
                    trash::delete(p).map_err(|e| format!("移入系统回收站/废纸篓失败: {}", e))?;
                }
            }
            apps.remove(idx);
            Ok(format!(
                "已将「{}」主程序安全移入系统回收站/废纸篓（可随时还原）",
                app_name
            ))
        }
        PortableRemoveMode::TrashDedicatedFolder => {
            if !confirmed_folder_twice {
                return Err("删除专属文件夹必须完成二次高危确认".to_string());
            }
            let target_clone = apps[idx].clone();
            let safety = check_folder_delete_safety(&target_clone, apps, config);
            if !safety.allowed {
                return Err(safety
                    .reason
                    .unwrap_or_else(|| "目录未通过防误删安全校验，已拒绝操作".to_string()));
            }
            let folder = PathBuf::from(&safety.folder_path);
            if folder.exists() {
                trash::delete(&folder)
                    .map_err(|e| format!("将文件夹移入系统回收站/废纸篓失败: {}", e))?;
            }
            let app_name = apps[idx].name.clone();
            apps.remove(idx);
            Ok(format!(
                "已将「{}」专属文件夹（{}）安全移入系统回收站/废纸篓",
                app_name, safety.folder_path
            ))
        }
    }
}

fn locked_check(folder_path: String, reason: &str) -> FolderDeleteCheck {
    FolderDeleteCheck {
        allowed: false,
        reason: Some(reason.to_string()),
        folder_path,
        file_count: 0,
        total_bytes: 0,
        formatted_size: "0 B".to_string(),
    }
}

pub fn normalize_dir_key(path: &Path) -> String {
    let abs = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    #[cfg(target_os = "windows")]
    {
        let raw = abs.to_string_lossy().replace('/', "\\");
        let stripped = raw.strip_prefix("\\\\?\\").unwrap_or(&raw);
        stripped.trim().trim_end_matches('\\').to_lowercase()
    }
    #[cfg(not(target_os = "windows"))]
    {
        let raw = abs.to_string_lossy().trim().to_string();
        if raw == "/" {
            "/".to_string()
        } else {
            raw.trim_end_matches('/').to_lowercase()
        }
    }
}

fn is_filesystem_root(norm_no_trailing: &str) -> bool {
    if norm_no_trailing == "/" || norm_no_trailing.is_empty() {
        return true;
    }
    let bytes = norm_no_trailing.as_bytes();
    bytes.len() == 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':'
}

fn check_critical_system_or_self_dir(dir_norm: &str) -> Option<String> {
    let sep = if cfg!(target_os = "windows") { "\\" } else { "/" };

    if let Ok(self_exe) = env::current_exe() {
        if let Some(self_dir) = self_exe.parent() {
            let self_dir_norm = normalize_dir_key(self_dir);
            if dir_norm == self_dir_norm
                || self_dir_norm.starts_with(&format!("{}{}", dir_norm, sep))
            {
                return Some("已锁定：不能删除 ToolShelf 自身所在的目录或上级目录".to_string());
            }
        }
    }

    let mut protected: Vec<String> = Vec::new();

    #[cfg(target_os = "windows")]
    {
        for drive in ['c', 'd', 'e', 'f'] {
            for rel in [
                "windows",
                "windows\\system32",
                "windows\\syswow64",
                "program files",
                "program files (x86)",
                "programdata",
                "users",
            ] {
                protected.push(format!("{}:\\{}", drive, rel));
            }
        }
        for env_key in [
            "USERPROFILE",
            "APPDATA",
            "LOCALAPPDATA",
            "SystemRoot",
            "ProgramFiles",
            "ProgramFiles(x86)",
        ] {
            if let Ok(val) = env::var(env_key) {
                let base = normalize_dir_key(&PathBuf::from(&val));
                if !base.is_empty() {
                    protected.push(base.clone());
                    if env_key == "USERPROFILE" {
                        for sub in [
                            "desktop", "downloads", "documents", "pictures", "music", "videos",
                            "onedrive", "appdata",
                        ] {
                            protected.push(format!("{}\\{}", base, sub));
                        }
                    }
                }
            }
        }
        if "c:\\windows".starts_with(&format!("{}\\", dir_norm)) {
            return Some("已锁定：所在目录为系统关键父级目录".to_string());
        }
    }

    #[cfg(not(target_os = "windows"))]
    {
        for sys in [
            "/",
            "/applications",
            "/system",
            "/system/applications",
            "/library",
            "/users",
            "/home",
            "/usr",
            "/usr/bin",
            "/usr/local",
            "/usr/local/bin",
            "/bin",
            "/sbin",
            "/etc",
            "/opt",
            "/opt/homebrew",
            "/opt/homebrew/bin",
            "/var",
            "/snap",
        ] {
            protected.push(sys.to_string());
        }
        if let Ok(home) = env::var("HOME") {
            let base = normalize_dir_key(&PathBuf::from(&home));
            if !base.is_empty() {
                protected.push(base.clone());
                for sub in [
                    "applications",
                    "desktop",
                    "downloads",
                    "documents",
                    "pictures",
                    "music",
                    "movies",
                    "videos",
                    "library",
                    ".local",
                    ".local/bin",
                    ".local/share",
                    ".config",
                ] {
                    protected.push(format!("{}/{}", base, sub));
                }
            }
        }
    }

    if protected.iter().any(|p| p == dir_norm) {
        return Some(
            "已锁定：所在目录为系统或用户关键目录（如应用程序/桌面/下载目录等），禁止整目录删除"
                .to_string(),
        );
    }

    None
}

fn calc_dir_stats(dir: &Path) -> (usize, u64) {
    let mut files = 0usize;
    let mut bytes = 0u64;
    walk_stats(dir, 0, &mut files, &mut bytes);
    (files, bytes)
}

fn walk_stats(dir: &Path, depth: u32, files: &mut usize, bytes: &mut u64) {
    if depth > 12 {
        return;
    }
    let Ok(rd) = fs::read_dir(dir) else {
        return;
    };
    for entry_res in rd.flatten() {
        let Ok(ft) = entry_res.file_type() else {
            continue;
        };
        if ft.is_symlink() {
            continue;
        }
        if ft.is_file() {
            *files += 1;
            if let Ok(m) = entry_res.metadata() {
                *bytes = bytes.saturating_add(m.len());
            }
        } else if ft.is_dir() {
            walk_stats(&entry_res.path(), depth + 1, files, bytes);
        }
    }
}
