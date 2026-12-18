use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::ptr;
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

fn to_wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Launch a local `.exe` via Win32 `ShellExecuteW` (SPEC 3.4.1):
/// - `as_admin = false` -> `lpOperation = "open"`
/// - `as_admin = true`  -> `lpOperation = "runas"` (triggers native UAC elevation without Error 740)
/// - `lpDirectory` is strictly forced to `exe_path.parent()` so portable `.ini`/`.dll` files load properly.
pub fn launch_executable(
    exe_path_str: &str,
    launch_args: Option<&str>,
    as_admin: bool,
) -> Result<(), String> {
    let exe_path = Path::new(exe_path_str.trim());
    if !exe_path.is_file() {
        return Err(format!(
            "FILE_MISSING:目标程序文件不存在（{}），可能已被移动或重命名",
            exe_path.display()
        ));
    }

    let parent_dir = exe_path
        .parent()
        .ok_or_else(|| "无法解析目标程序所在的工作目录".to_string())?;

    let verb = if as_admin { "runas" } else { "open" };
    let wide_verb = to_wide_null(verb);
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
    let wide_args = args_clean.map(to_wide_null);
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

/// Hand off an `http://` or `https://` official homepage / download URL to the user's default system browser.
/// ToolShelf itself makes ZERO network connections.
pub fn open_url_in_default_browser(url: &str) -> Result<(), String> {
    let trimmed = url.trim();
    let lower = trimmed.to_lowercase();
    if !(lower.starts_with("https://") || lower.starts_with("http://")) {
        return Err("安全限制：仅允许打开 http:// 或 https:// 开头的网页链接".to_string());
    }

    let wide_verb = to_wide_null("open");
    let wide_url = to_wide_null(trimmed);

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
