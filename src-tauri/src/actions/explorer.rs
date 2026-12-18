use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::Command;

/// Open Windows Explorer and directly highlight/select the target `.exe` file (`/select,"<path>"`).
/// If the `.exe` no longer exists on disk, gracefully fall back to opening its parent/install directory.
pub fn open_in_explorer_highlight(
    exe_path_opt: Option<&str>,
    fallback_dir_opt: Option<&str>,
) -> Result<(), String> {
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
