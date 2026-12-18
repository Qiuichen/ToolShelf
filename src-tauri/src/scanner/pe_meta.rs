use crate::time_util::{format_pe_build_timestamp, system_time_to_date};
use std::ffi::c_void;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::ptr;

#[repr(C)]
struct VsFixedFileInfo {
    dw_signature: u32,
    dw_struc_version: u32,
    dw_file_version_ms: u32,
    dw_file_version_ls: u32,
    dw_product_version_ms: u32,
    dw_product_version_ls: u32,
    dw_file_flags_mask: u32,
    dw_file_flags: u32,
    dw_file_os: u32,
    dw_file_type: u32,
    dw_file_subtype: u32,
    dw_file_date_ms: u32,
    dw_file_date_ls: u32,
}

#[link(name = "version")]
extern "system" {
    fn GetFileVersionInfoSizeW(lptstr_filename: *const u16, lpdw_handle: *mut u32) -> u32;
    fn GetFileVersionInfoW(
        lptstr_filename: *const u16,
        dw_handle: u32,
        dw_len: u32,
        lp_data: *mut c_void,
    ) -> i32;
    fn VerQueryValueW(
        p_block: *const c_void,
        lp_sub_block: *const u16,
        lplp_buffer: *mut *mut c_void,
        pu_len: *mut u32,
    ) -> i32;
}

#[derive(Debug, Clone, Default)]
pub struct PeMetadata {
    pub product_name: Option<String>,
    pub file_description: Option<String>,
    pub file_version: Option<String>,
    pub product_version: Option<String>,
    pub company_name: Option<String>,
    pub original_filename: Option<String>,
    pub pe_build_time: Option<String>,
    pub file_modified_date: Option<String>,
}

impl PeMetadata {
    pub fn best_version(&self) -> Option<String> {
        self.product_version
            .as_ref()
            .filter(|s| !s.is_empty())
            .or_else(|| self.file_version.as_ref().filter(|s| !s.is_empty()))
            .cloned()
    }
}

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn extract_pe_metadata(exe_path: &Path) -> PeMetadata {
    let mut meta = PeMetadata::default();

    if let Ok(fs_meta) = std::fs::metadata(exe_path) {
        if let Ok(mtime) = fs_meta.modified() {
            meta.file_modified_date = system_time_to_date(mtime);
        }
    }

    meta.pe_build_time = read_pe_header_timestamp(exe_path).and_then(format_pe_build_timestamp);

    let wide_path: Vec<u16> = exe_path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    unsafe {
        let mut handle: u32 = 0;
        let size = GetFileVersionInfoSizeW(wide_path.as_ptr(), &mut handle);
        if size == 0 {
            return meta;
        }

        let mut buffer = vec![0u8; size as usize];
        if GetFileVersionInfoW(wide_path.as_ptr(), 0, size, buffer.as_mut_ptr() as *mut c_void) == 0
        {
            return meta;
        }

        // 1. Dynamically discover all language/codepage pairs from \VarFileInfo\Translation
        let mut lang_cp_pairs: Vec<(u16, u16)> = Vec::new();
        let trans_query = to_wide("\\VarFileInfo\\Translation");
        let mut trans_ptr: *mut c_void = ptr::null_mut();
        let mut trans_len: u32 = 0;
        if VerQueryValueW(
            buffer.as_ptr() as *const c_void,
            trans_query.as_ptr(),
            &mut trans_ptr,
            &mut trans_len,
        ) != 0
            && !trans_ptr.is_null()
            && trans_len >= 4
        {
            let count = (trans_len as usize) / 4;
            let words = std::slice::from_raw_parts(trans_ptr as *const u16, count * 2);
            for i in 0..count {
                lang_cp_pairs.push((words[i * 2], words[i * 2 + 1]));
            }
        }

        // Common fallback translation pairs (zh-CN Unicode, en-US Unicode, neutral, Windows-1252, GBK)
        for fallback in [
            (0x0804, 0x04B0),
            (0x0409, 0x04B0),
            (0x0000, 0x04B0),
            (0x0409, 0x04E4),
            (0x0804, 0x03A8),
            (0x0409, 0x0000),
        ] {
            if !lang_cp_pairs.contains(&fallback) {
                lang_cp_pairs.push(fallback);
            }
        }

        meta.product_name = query_version_string(&buffer, &lang_cp_pairs, "ProductName");
        meta.file_description = query_version_string(&buffer, &lang_cp_pairs, "FileDescription");
        meta.file_version =
            query_version_string(&buffer, &lang_cp_pairs, "FileVersion").map(clean_version_str);
        meta.product_version =
            query_version_string(&buffer, &lang_cp_pairs, "ProductVersion").map(clean_version_str);
        meta.company_name = query_version_string(&buffer, &lang_cp_pairs, "CompanyName");
        meta.original_filename = query_version_string(&buffer, &lang_cp_pairs, "OriginalFilename");

        // 2. Fallback to VS_FIXEDFILEINFO binary version numbers if string versions are empty
        if meta.file_version.is_none() && meta.product_version.is_none() {
            let root_query = to_wide("\\");
            let mut ffi_ptr: *mut c_void = ptr::null_mut();
            let mut ffi_len: u32 = 0;
            if VerQueryValueW(
                buffer.as_ptr() as *const c_void,
                root_query.as_ptr(),
                &mut ffi_ptr,
                &mut ffi_len,
            ) != 0
                && !ffi_ptr.is_null()
                && (ffi_len as usize) >= std::mem::size_of::<VsFixedFileInfo>()
            {
                let ffi = &*(ffi_ptr as *const VsFixedFileInfo);
                if ffi.dw_signature == 0xFEEF_04BD {
                    if let Some(v) = format_fixed_version(ffi.dw_file_version_ms, ffi.dw_file_version_ls) {
                        meta.file_version = Some(v);
                    }
                    if let Some(pv) =
                        format_fixed_version(ffi.dw_product_version_ms, ffi.dw_product_version_ls)
                    {
                        meta.product_version = Some(pv);
                    }
                }
            }
        }
    }

    meta
}

unsafe fn query_version_string(
    buffer: &[u8],
    pairs: &[(u16, u16)],
    field_name: &str,
) -> Option<String> {
    for &(lang, cp) in pairs {
        let sub_block = format!("\\StringFileInfo\\{:04x}{:04x}\\{}", lang, cp, field_name);
        let wide_sub = to_wide(&sub_block);
        let mut val_ptr: *mut c_void = ptr::null_mut();
        let mut val_len: u32 = 0;
        if VerQueryValueW(
            buffer.as_ptr() as *const c_void,
            wide_sub.as_ptr(),
            &mut val_ptr,
            &mut val_len,
        ) != 0
            && !val_ptr.is_null()
            && val_len > 0
        {
            let slice = std::slice::from_raw_parts(val_ptr as *const u16, val_len as usize);
            let nul_pos = slice.iter().position(|&c| c == 0).unwrap_or(slice.len());
            let decoded = String::from_utf16_lossy(&slice[..nul_pos]).trim().to_string();
            if !decoded.is_empty() {
                return Some(decoded);
            }
        }
    }
    None
}

fn clean_version_str(raw: String) -> String {
    // Convert comma-separated resource versions like "24, 08, 0, 0" into "24.08.0.0"
    // and strip trailing parenthetical build noise like "10.0.19041.1 (WinBuild.160101.0800)"
    let head = raw.split('(').next().unwrap_or(&raw).trim();
    if head.contains(',') && head.chars().all(|c| c.is_ascii_digit() || c == ',' || c == ' ') {
        let parts: Vec<&str> = head.split(',').map(|p| p.trim()).filter(|p| !p.is_empty()).collect();
        if parts.len() >= 2 {
            return trim_trailing_zero_segments(&parts.join("."));
        }
    }
    trim_trailing_zero_segments(head)
}

fn trim_trailing_zero_segments(ver: &str) -> String {
    let parts: Vec<&str> = ver.split('.').collect();
    if parts.len() == 4 && parts[3] == "0" && parts[2] == "0" {
        return format!("{}.{}", parts[0], parts[1]);
    }
    if parts.len() == 4 && parts[3] == "0" {
        return format!("{}.{}.{}", parts[0], parts[1], parts[2]);
    }
    ver.to_string()
}

fn format_fixed_version(ms: u32, ls: u32) -> Option<String> {
    if ms == 0 && ls == 0 {
        return None;
    }
    let major = (ms >> 16) & 0xFFFF;
    let minor = ms & 0xFFFF;
    let build = (ls >> 16) & 0xFFFF;
    let rev = ls & 0xFFFF;
    let raw = format!("{}.{}.{}.{}", major, minor, build, rev);
    Some(trim_trailing_zero_segments(&raw))
}

/// Read PE `IMAGE_FILE_HEADER.TimeDateStamp` directly from disk (pure offline binary header parse).
fn read_pe_header_timestamp(exe_path: &Path) -> Option<u32> {
    let mut file = File::open(exe_path).ok()?;
    let mut dos_header = [0u8; 64];
    file.read_exact(&mut dos_header).ok()?;

    // Check "MZ" signature (0x5A4D)
    if dos_header[0] != b'M' || dos_header[1] != b'Z' {
        return None;
    }

    let e_lfanew = u32::from_le_bytes([
        dos_header[60],
        dos_header[61],
        dos_header[62],
        dos_header[63],
    ]) as u64;

    if e_lfanew < 64 || e_lfanew > 16 * 1024 * 1024 {
        return None;
    }

    file.seek(SeekFrom::Start(e_lfanew)).ok()?;
    // 4-byte "PE\0\0" signature + 20-byte IMAGE_FILE_HEADER
    let mut nt_prefix = [0u8; 24];
    file.read_exact(&mut nt_prefix).ok()?;

    if &nt_prefix[0..4] != b"PE\0\0" {
        return None;
    }

    // TimeDateStamp is at offset 4 inside IMAGE_FILE_HEADER (bytes 8..12 of nt_prefix)
    let ts = u32::from_le_bytes([nt_prefix[8], nt_prefix[9], nt_prefix[10], nt_prefix[11]]);
    Some(ts)
}
