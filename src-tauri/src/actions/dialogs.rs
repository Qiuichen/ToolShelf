use std::mem::zeroed;
use std::path::PathBuf;
use std::ptr;
use windows_sys::Win32::UI::Controls::Dialogs::{
    GetOpenFileNameW, GetSaveFileNameW, OFN_EXPLORER, OFN_FILEMUSTEXIST, OFN_NOCHANGEDIR,
    OFN_OVERWRITEPROMPT, OFN_PATHMUSTEXIST, OPENFILENAMEW,
};
use windows_sys::Win32::UI::Shell::{
    BIF_NEWDIALOGSTYLE, BIF_RETURNONLYFSDIRS, BROWSEINFOW, SHBrowseForFolderW,
    SHGetPathFromIDListW,
};

fn to_wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Open native Win32 file picker (`GetOpenFileNameW`).
/// `filter_spec` uses `\0` pairs, e.g. `"可执行程序或快捷方式 (*.exe;*.lnk)\0*.exe;*.lnk\0\0"`.
pub fn pick_open_file(title: &str, filter_pairs: &[(&str, &str)]) -> Option<PathBuf> {
    let mut filter_wide: Vec<u16> = Vec::new();
    for (label, pattern) in filter_pairs {
        filter_wide.extend(label.encode_utf16());
        filter_wide.push(0);
        filter_wide.extend(pattern.encode_utf16());
        filter_wide.push(0);
    }
    filter_wide.push(0);

    let title_wide = to_wide_null(title);
    let mut file_buf = vec![0u16; 1024];

    unsafe {
        let mut ofn: OPENFILENAMEW = zeroed();
        ofn.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
        ofn.hwndOwner = ptr::null_mut();
        ofn.lpstrFilter = filter_wide.as_ptr();
        ofn.lpstrFile = file_buf.as_mut_ptr();
        ofn.nMaxFile = file_buf.len() as u32;
        ofn.lpstrTitle = title_wide.as_ptr();
        ofn.Flags = OFN_EXPLORER | OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR;

        if GetOpenFileNameW(&mut ofn) != 0 {
            let end = file_buf
                .iter()
                .position(|&c| c == 0)
                .unwrap_or(file_buf.len());
            let path_str = String::from_utf16_lossy(&file_buf[..end]);
            if !path_str.is_empty() {
                return Some(PathBuf::from(path_str));
            }
        }
    }
    None
}

/// Open native Win32 save-file dialog (`GetSaveFileNameW`).
pub fn pick_save_file(
    title: &str,
    default_filename: &str,
    default_ext: &str,
    filter_pairs: &[(&str, &str)],
) -> Option<PathBuf> {
    let mut filter_wide: Vec<u16> = Vec::new();
    for (label, pattern) in filter_pairs {
        filter_wide.extend(label.encode_utf16());
        filter_wide.push(0);
        filter_wide.extend(pattern.encode_utf16());
        filter_wide.push(0);
    }
    filter_wide.push(0);

    let title_wide = to_wide_null(title);
    let def_ext_wide = to_wide_null(default_ext);
    let mut file_buf = vec![0u16; 1024];
    for (i, u) in default_filename.encode_utf16().take(900).enumerate() {
        file_buf[i] = u;
    }

    unsafe {
        let mut ofn: OPENFILENAMEW = zeroed();
        ofn.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
        ofn.hwndOwner = ptr::null_mut();
        ofn.lpstrFilter = filter_wide.as_ptr();
        ofn.lpstrFile = file_buf.as_mut_ptr();
        ofn.nMaxFile = file_buf.len() as u32;
        ofn.lpstrTitle = title_wide.as_ptr();
        ofn.lpstrDefExt = def_ext_wide.as_ptr();
        ofn.Flags = OFN_EXPLORER | OFN_OVERWRITEPROMPT | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR;

        if GetSaveFileNameW(&mut ofn) != 0 {
            let end = file_buf
                .iter()
                .position(|&c| c == 0)
                .unwrap_or(file_buf.len());
            let path_str = String::from_utf16_lossy(&file_buf[..end]);
            if !path_str.is_empty() {
                return Some(PathBuf::from(path_str));
            }
        }
    }
    None
}

/// Open native Win32 directory browser (`SHBrowseForFolderW`).
pub fn pick_directory(title: &str) -> Option<PathBuf> {
    let title_wide = to_wide_null(title);
    let mut display_buf = vec![0u16; 260];

    unsafe {
        let mut bi: BROWSEINFOW = zeroed();
        bi.hwndOwner = ptr::null_mut();
        bi.pszDisplayName = display_buf.as_mut_ptr();
        bi.lpszTitle = title_wide.as_ptr();
        bi.ulFlags = BIF_RETURNONLYFSDIRS | BIF_NEWDIALOGSTYLE;

        let pidl = SHBrowseForFolderW(&mut bi);
        if pidl.is_null() {
            return None;
        }

        let mut path_buf = vec![0u16; 1024];
        let ok = SHGetPathFromIDListW(pidl, path_buf.as_mut_ptr());
        windows_sys_com::CoTaskMemFree(pidl as *const _);
        if ok != 0 {
            let end = path_buf
                .iter()
                .position(|&c| c == 0)
                .unwrap_or(path_buf.len());
            let s = String::from_utf16_lossy(&path_buf[..end]);
            if !s.is_empty() {
                return Some(PathBuf::from(s));
            }
        }
    }
    None
}

mod windows_sys_com {
    #[link(name = "ole32")]
    extern "system" {
        pub fn CoTaskMemFree(pv: *const std::ffi::c_void);
    }
}
