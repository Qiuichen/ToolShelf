#[cfg(not(target_os = "windows"))]
use crate::scanner::is_existing_app_path;
use std::path::Path;
use std::process::Command;

/// Open the OS file manager and directly highlight/select the target program:
/// - Windows: `explorer.exe /select,"<path>"`
/// - macOS: `open -R "<path>"` (Finder native highlight)
/// - Linux: D-Bus `org.freedesktop.FileManager1.ShowItems` (highlights in Nautilus/Dolphin/Nemo/Thunar), fallback `xdg-open <parent>`
pub fn open_in_explorer_highlight(
    exe_path_opt: Option<&str>,
    fallback_dir_opt: Option<&str>,
) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;

        if let Some(exe_str) = exe_path_opt {
            let trimmed = exe_str.trim();
            if !trimmed.is_empty() {
                let exe_path = Path::new(trimmed);
                if exe_path.is_file() {
                    let normalized = trimmed.replace('/', "\\");
                    Command::new("explorer.exe")
                        .raw_arg(format!("/select,\"{}\"", normalized))
                        .spawn()
                        .map_err(|e| format!("打开资源管理器失败: {}", e))?;
                    return Ok(());
                }
                if let Some(parent) = exe_path.parent() {
                    if parent.is_dir() {
                        let normalized = parent.to_string_lossy().replace('/', "\\");
                        Command::new("explorer.exe")
                            .raw_arg(format!("\"{}\"", normalized))
                            .spawn()
                            .map_err(|e| format!("打开父目录失败: {}", e))?;
                        return Ok(());
                    }
                }
            }
        }

        if let Some(dir_str) = fallback_dir_opt {
            let trimmed = dir_str.trim();
            if !trimmed.is_empty() && Path::new(trimmed).is_dir() {
                let normalized = trimmed.replace('/', "\\");
                Command::new("explorer.exe")
                    .raw_arg(format!("\"{}\"", normalized))
                    .spawn()
                    .map_err(|e| format!("打开安装目录失败: {}", e))?;
                return Ok(());
            }
        }
        Err("目标程序及其所在文件夹均不存在".to_string())
    }

    #[cfg(target_os = "macos")]
    {
        if let Some(exe_str) = exe_path_opt {
            let p = Path::new(exe_str.trim());
            if is_existing_app_path(p) {
                Command::new("/usr/bin/open")
                    .arg("-R")
                    .arg(p)
                    .spawn()
                    .map_err(|e| format!("在 Finder 中高亮定位失败: {}", e))?;
                return Ok(());
            }
            if let Some(parent) = p.parent().filter(|d| d.is_dir()) {
                Command::new("/usr/bin/open")
                    .arg(parent)
                    .spawn()
                    .map_err(|e| format!("在 Finder 中打开目录失败: {}", e))?;
                return Ok(());
            }
        }
        if let Some(dir_str) = fallback_dir_opt {
            let d = Path::new(dir_str.trim());
            if d.is_dir() {
                Command::new("/usr/bin/open")
                    .arg(d)
                    .spawn()
                    .map_err(|e| format!("在 Finder 中打开目录失败: {}", e))?;
                return Ok(());
            }
        }
        Err("目标应用及其所在目录均不存在".to_string())
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        if let Some(exe_str) = exe_path_opt {
            let raw_p = Path::new(exe_str.trim());
            let target = if raw_p.to_string_lossy().to_lowercase().ends_with(".desktop") {
                crate::scanner::linux::desktop_reveal_target(raw_p)
            } else {
                raw_p.to_path_buf()
            };

            if is_existing_app_path(&target) || target.exists() {
                let uri = format!("file://{}", target.to_string_lossy());
                let dbus_ok = Command::new("dbus-send")
                    .args([
                        "--session",
                        "--dest=org.freedesktop.FileManager1",
                        "--type=method_call",
                        "/org/freedesktop/FileManager1",
                        "org.freedesktop.FileManager1.ShowItems",
                        &format!("array:string:{}", uri),
                        "string:",
                    ])
                    .output()
                    .is_ok_and(|o| o.status.success());
                if dbus_ok {
                    return Ok(());
                }
                if let Some(parent) = target.parent().filter(|d| d.is_dir()) {
                    Command::new("xdg-open")
                        .arg(parent)
                        .spawn()
                        .map_err(|e| format!("打开文件管理器失败: {}", e))?;
                    return Ok(());
                }
            }
        }
        if let Some(dir_str) = fallback_dir_opt {
            let d = Path::new(dir_str.trim());
            if d.is_dir() {
                Command::new("xdg-open")
                    .arg(d)
                    .spawn()
                    .map_err(|e| format!("打开目录失败: {}", e))?;
                return Ok(());
            }
        }
        Err("目标程序及其所在目录均不存在".to_string())
    }
}
