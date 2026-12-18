use crate::scanner::is_existing_app_path;
use std::path::Path;

/// Launch a local application across Windows, macOS, and Linux:
/// - Windows: Win32 `ShellExecuteW` (`open` / `runas`) with working dir strictly set to parent dir.
/// - macOS: `open -a <app>` for `.app` bundles (with `--args`), or direct spawn / `osascript` admin elevation.
/// - Linux: `.desktop` Exec argv (wrapped in terminal if `Terminal=true`), or direct spawn / `pkexec` elevation.
pub fn launch_executable(
    exe_path_str: &str,
    launch_args: Option<&str>,
    as_admin: bool,
) -> Result<(), String> {
    let exe_path = Path::new(exe_path_str.trim());
    if !is_existing_app_path(exe_path) {
        return Err(format!(
            "FILE_MISSING:目标程序文件不存在（{}），可能已被移动或重命名",
            exe_path.display()
        ));
    }

    #[cfg(target_os = "windows")]
    {
        win_launch(exe_path, launch_args, as_admin)
    }

    #[cfg(target_os = "macos")]
    {
        macos_launch(exe_path, launch_args, as_admin)
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        linux_launch(exe_path, launch_args, as_admin)
    }
}

/// Hand off an `http://` or `https://` official URL to the user's default system browser.
/// ToolShelf itself makes ZERO network connections.
pub fn open_url_in_default_browser(url: &str) -> Result<(), String> {
    let trimmed = url.trim();
    let lower = trimmed.to_lowercase();
    if !(lower.starts_with("https://") || lower.starts_with("http://")) {
        return Err("安全限制：仅允许打开 http:// 或 https:// 开头的网页链接".to_string());
    }

    #[cfg(target_os = "windows")]
    {
        use std::ptr;
        use windows_sys::Win32::UI::Shell::ShellExecuteW;
        use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

        let wide_verb: Vec<u16> = "open".encode_utf16().chain(std::iter::once(0)).collect();
        let wide_url: Vec<u16> = trimmed.encode_utf16().chain(std::iter::once(0)).collect();
        let code = unsafe {
            ShellExecuteW(
                ptr::null_mut(),
                wide_verb.as_ptr(),
                wide_url.as_ptr(),
                ptr::null(),
                ptr::null(),
                SW_SHOWNORMAL,
            ) as isize
        };
        if code <= 32 {
            return Err(format!("调用系统默认浏览器失败（错误码: {}）", code));
        }
        Ok(())
    }

    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("/usr/bin/open")
            .arg(trimmed)
            .spawn()
            .map_err(|e| format!("调用系统默认浏览器失败: {}", e))?;
        Ok(())
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        std::process::Command::new("xdg-open")
            .arg(trimmed)
            .spawn()
            .map_err(|e| format!("调用系统默认浏览器失败: {}", e))?;
        Ok(())
    }
}

#[cfg(target_os = "windows")]
fn win_launch(exe_path: &Path, launch_args: Option<&str>, as_admin: bool) -> Result<(), String> {
    use std::os::windows::ffi::OsStrExt;
    use std::ptr;
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let parent_dir = exe_path
        .parent()
        .ok_or_else(|| "无法解析目标程序所在的工作目录".to_string())?;

    let verb = if as_admin { "runas" } else { "open" };
    let wide_verb: Vec<u16> = verb.encode_utf16().chain(std::iter::once(0)).collect();
    let wide_file: Vec<u16> = exe_path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let wide_dir: Vec<u16> = parent_dir
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    let args_clean = launch_args.map(|s| s.trim()).filter(|s| !s.is_empty());
    let wide_args: Option<Vec<u16>> =
        args_clean.map(|s| s.encode_utf16().chain(std::iter::once(0)).collect());
    let params_ptr = wide_args
        .as_ref()
        .map(|v| v.as_ptr())
        .unwrap_or(ptr::null());

    let code = unsafe {
        ShellExecuteW(
            ptr::null_mut(),
            wide_verb.as_ptr(),
            wide_file.as_ptr(),
            params_ptr,
            wide_dir.as_ptr(),
            SW_SHOWNORMAL,
        ) as isize
    };

    if code <= 32 {
        if code == 5 {
            return Err("已取消管理员权限授权（UAC），或当前账户无访问权限".to_string());
        }
        return Err(format!("启动程序失败（Win32 ShellExecute 返回码: {}）", code));
    }
    Ok(())
}

#[cfg(target_os = "macos")]
fn macos_launch(exe_path: &Path, launch_args: Option<&str>, as_admin: bool) -> Result<(), String> {
    use crate::scanner::linux::shell_split;
    use std::process::Command;

    let extra_args: Vec<String> = launch_args
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(shell_split)
        .unwrap_or_default();

    let is_app_bundle = exe_path.is_dir()
        && exe_path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("app"));

    if is_app_bundle && !as_admin {
        let mut cmd = Command::new("/usr/bin/open");
        cmd.arg("-a").arg(exe_path);
        if !extra_args.is_empty() {
            cmd.arg("--args").args(&extra_args);
        }
        cmd.spawn()
            .map_err(|e| format!("启动 macOS 应用失败: {}", e))?;
        return Ok(());
    }

    if as_admin {
        let target_str = exe_path.to_string_lossy().replace('\'', "'\\''");
        let shell_cmd = if is_app_bundle {
            format!("open -a '{}'", target_str)
        } else {
            format!("'{}'", target_str)
        };
        let apple_script = format!(
            "do shell script \"{}\" with administrator privileges",
            shell_cmd.replace('"', "\\\"")
        );
        Command::new("/usr/bin/osascript")
            .args(["-e", &apple_script])
            .spawn()
            .map_err(|e| format!("以管理员权限启动失败: {}", e))?;
        return Ok(());
    }

    let mut cmd = Command::new(exe_path);
    if let Some(parent) = exe_path.parent() {
        cmd.current_dir(parent);
    }
    cmd.args(&extra_args);
    cmd.spawn()
        .map_err(|e| format!("启动可执行文件失败: {}", e))?;
    Ok(())
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn linux_launch(exe_path: &Path, launch_args: Option<&str>, as_admin: bool) -> Result<(), String> {
    use crate::scanner::linux::{desktop_launch_argv, shell_split};
    use std::process::Command;

    let extra_args: Vec<String> = launch_args
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(shell_split)
        .unwrap_or_default();

    let lower = exe_path.to_string_lossy().to_lowercase();
    let (mut argv, work_dir) = if lower.ends_with(".desktop") {
        desktop_launch_argv(exe_path)?
    } else {
        (
            vec![exe_path.to_string_lossy().to_string()],
            exe_path.parent().map(|p| p.to_path_buf()),
        )
    };
    argv.extend(extra_args);
    if argv.is_empty() {
        return Err("无法解析启动命令".to_string());
    }

    let mut cmd = if as_admin {
        let mut c = Command::new("pkexec");
        c.args(&argv);
        c
    } else {
        let mut c = Command::new(&argv[0]);
        c.args(&argv[1..]);
        c
    };

    if let Some(wd) = work_dir {
        if wd.is_dir() {
            cmd.current_dir(wd);
        }
    }
    cmd.spawn()
        .map_err(|e| format!("启动 Linux 程序失败: {}", e))?;
    Ok(())
}
