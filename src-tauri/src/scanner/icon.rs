use base64::Engine;
use std::fs::{self, File};
use std::io::BufWriter;
use std::mem::zeroed;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::ptr;
use windows_sys::Win32::Graphics::Gdi::{
    BI_RGB, BITMAP, BITMAPINFO, BITMAPINFOHEADER, DIB_RGB_COLORS, DeleteObject, GetDC, GetDIBits,
    GetObjectW, ReleaseDC,
};
use windows_sys::Win32::UI::Shell::{SHGFI_ICON, SHGFI_LARGEICON, SHFILEINFOW, SHGetFileInfoW};
use windows_sys::Win32::UI::WindowsAndMessaging::{DestroyIcon, GetIconInfo, HICON, ICONINFO};

#[link(name = "shell32")]
extern "system" {
    fn SHDefExtractIconW(
        psz_icon_file: *const u16,
        i_index: i32,
        u_flags: u32,
        phicon_large: *mut HICON,
        phicon_small: *mut HICON,
        n_icon_size: u32,
    ) -> i32;
}

/// Deterministic 64-bit FNV-1a hash of normalized path for local PNG cache filename
pub fn hash_exe_path(normalized_path: &str) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for b in normalized_path.as_bytes() {
        hash ^= *b as u64;
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{:016x}", hash)
}

/// Extract high-DPI program icon from `.exe`, cache as `data/icons/<path_hash>.png`,
/// and return `data:image/png;base64,...` for offline rendering.
pub fn extract_and_cache_icon(
    exe_path: &Path,
    normalized_key: &str,
    icons_dir: &Path,
) -> Option<String> {
    if !exe_path.is_file() {
        return None;
    }

    let hash = hash_exe_path(normalized_key);
    let cache_png_path = icons_dir.join(format!("{}.png", hash));

    // 1. Return directly from disk cache if already extracted
    if cache_png_path.is_file() {
        if let Ok(bytes) = fs::read(&cache_png_path) {
            if bytes.len() > 64 {
                let b64 = base64::engine::general_purpose::STANDARD.encode(&bytes);
                return Some(format!("data:image/png;base64,{}", b64));
            }
        }
    }

    // 2. Extract HICON via Win32 (prefer 48x48 crisp icon via SHDefExtractIconW, fallback to SHGetFileInfoW)
    let hicon = extract_win32_hicon(exe_path)?;
    let rgba_result = unsafe { hicon_to_rgba(hicon) };
    unsafe {
        DestroyIcon(hicon);
    }

    let (width, height, rgba) = rgba_result?;
    if width == 0 || height == 0 {
        return None;
    }

    // 3. Encode RGBA to PNG and save in `data/icons/<hash>.png`
    let _ = fs::create_dir_all(icons_dir);
    if write_rgba_png(&cache_png_path, width, height, &rgba).is_ok() {
        if let Ok(bytes) = fs::read(&cache_png_path) {
            let b64 = base64::engine::general_purpose::STANDARD.encode(&bytes);
            return Some(format!("data:image/png;base64,{}", b64));
        }
    }

    None
}

fn extract_win32_hicon(exe_path: &Path) -> Option<HICON> {
    let wide: Vec<u16> = exe_path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    unsafe {
        // Request 48x48 large icon (low word = 48, high word = 16)
        let mut h_large: HICON = ptr::null_mut();
        let mut h_small: HICON = ptr::null_mut();
        let size_param: u32 = (16 << 16) | 48;
        let hr = SHDefExtractIconW(wide.as_ptr(), 0, 0, &mut h_large, &mut h_small, size_param);
        if !h_small.is_null() {
            DestroyIcon(h_small);
        }
        if hr == 0 && !h_large.is_null() {
            return Some(h_large);
        }

        // Fallback: SHGetFileInfoW (SHGFI_ICON | SHGFI_LARGEICON)
        let mut shfi: SHFILEINFOW = zeroed();
        let res = SHGetFileInfoW(
            wide.as_ptr(),
            0,
            &mut shfi,
            std::mem::size_of::<SHFILEINFOW>() as u32,
            SHGFI_ICON | SHGFI_LARGEICON,
        );
        if res != 0 && !shfi.hIcon.is_null() {
            return Some(shfi.hIcon);
        }
    }
    None
}

unsafe fn hicon_to_rgba(hicon: HICON) -> Option<(u32, u32, Vec<u8>)> {
    let mut icon_info: ICONINFO = zeroed();
    if GetIconInfo(hicon, &mut icon_info) == 0 {
        return None;
    }

    let hbm_color = icon_info.hbmColor;
    let hbm_mask = icon_info.hbmMask;

    let result = (|| -> Option<(u32, u32, Vec<u8>)> {
        let target_bmp = if !hbm_color.is_null() {
            hbm_color
        } else {
            hbm_mask
        };
        if target_bmp.is_null() {
            return None;
        }

        let mut bmp: BITMAP = zeroed();
        if GetObjectW(
            target_bmp,
            std::mem::size_of::<BITMAP>() as i32,
            &mut bmp as *mut _ as *mut _,
        ) == 0
        {
            return None;
        }

        let width = bmp.bmWidth.unsigned_abs();
        let mut height = bmp.bmHeight.unsigned_abs();
        if hbm_color.is_null() {
            height /= 2;
        }
        if width == 0 || height == 0 || width > 512 || height > 512 {
            return None;
        }

        let hdc = GetDC(ptr::null_mut());
        if hdc.is_null() {
            return None;
        }

        let mut bmi: BITMAPINFO = zeroed();
        bmi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        bmi.bmiHeader.biWidth = width as i32;
        bmi.bmiHeader.biHeight = -(height as i32); // Top-down DIB
        bmi.bmiHeader.biPlanes = 1;
        bmi.bmiHeader.biBitCount = 32;
        bmi.bmiHeader.biCompression = BI_RGB;

        let pixel_count = (width * height) as usize;
        let mut bgra = vec![0u8; pixel_count * 4];

        let scanlines = if !hbm_color.is_null() {
            GetDIBits(
                hdc,
                hbm_color,
                0,
                height,
                bgra.as_mut_ptr() as *mut _,
                &mut bmi,
                DIB_RGB_COLORS,
            )
        } else {
            0
        };

        // Read mask bitmap as fallback in case the icon lacks a 32-bit alpha channel
        let mut mask_bgra = vec![0u8; pixel_count * 4];
        let mut has_mask = false;
        if !hbm_mask.is_null() {
            let mut mask_bmi = bmi;
            if GetDIBits(
                hdc,
                hbm_mask,
                0,
                height,
                mask_bgra.as_mut_ptr() as *mut _,
                &mut mask_bmi,
                DIB_RGB_COLORS,
            ) != 0
            {
                has_mask = true;
            }
        }

        ReleaseDC(ptr::null_mut(), hdc);

        if scanlines == 0 {
            return None;
        }

        let any_nonzero_alpha = bgra.chunks_exact(4).any(|px| px[3] != 0);
        let mut rgba = Vec::with_capacity(pixel_count * 4);
        for (i, px) in bgra.chunks_exact(4).enumerate() {
            let b = px[0];
            let g = px[1];
            let r = px[2];
            let a = if any_nonzero_alpha {
                px[3]
            } else if has_mask {
                // In Win32 icon AND mask, 0 = opaque pixel, 255 = transparent pixel
                if mask_bgra[i * 4] == 0 { 255 } else { 0 }
            } else {
                255
            };
            rgba.extend_from_slice(&[r, g, b, a]);
        }

        Some((width, height, rgba))
    })();

    if !hbm_color.is_null() {
        DeleteObject(hbm_color as _);
    }
    if !hbm_mask.is_null() {
        DeleteObject(hbm_mask as _);
    }

    result
}

fn write_rgba_png(path: &Path, width: u32, height: u32, rgba: &[u8]) -> Result<(), String> {
    let file = File::create(path).map_err(|e| e.to_string())?;
    let w = BufWriter::new(file);
    let mut encoder = png::Encoder::new(w, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
    writer.write_image_data(rgba).map_err(|e| e.to_string())
}
