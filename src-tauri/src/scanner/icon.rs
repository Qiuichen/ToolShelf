use base64::Engine;
use std::fs;
use std::path::Path;

/// Deterministic 64-bit FNV-1a hash of normalized path for local PNG cache filename.
pub fn hash_exe_path(normalized_path: &str) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for b in normalized_path.as_bytes() {
        hash ^= *b as u64;
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{:016x}", hash)
}

fn read_cached_data_url(cache_path: &Path, mime: &str) -> Option<String> {
    if !cache_path.is_file() {
        return None;
    }
    let bytes = fs::read(cache_path).ok()?;
    if bytes.len() < 32 {
        return None;
    }
    let b64 = base64::engine::general_purpose::STANDARD.encode(&bytes);
    Some(format!("data:{};base64,{}", mime, b64))
}

/// Cross-platform offline icon extractor & local cache (`data/icons/<hash>.png`).
/// - Windows: Win32 `SHDefExtractIconW` / `SHGetFileInfoW` -> PNG cache
/// - macOS: converts `.icns` / `.png` icon hint via built-in `/usr/bin/sips` -> PNG cache
/// - Linux: caches `.png` or encodes `.svg` from system icon theme (`hicolor` / `pixmaps`)
pub fn extract_and_cache_icon(
    exe_path: &Path,
    normalized_key: &str,
    icons_dir: &Path,
    icon_hint: Option<&Path>,
) -> Option<String> {
    let hash = hash_exe_path(normalized_key);
    let cache_png_path = icons_dir.join(format!("{}.png", hash));

    if let Some(url) = read_cached_data_url(&cache_png_path, "image/png") {
        return Some(url);
    }

    #[cfg(target_os = "windows")]
    {
        let _ = icon_hint;
        win_impl::extract_win_icon(exe_path, &cache_png_path, icons_dir)
    }

    #[cfg(target_os = "macos")]
    {
        let _ = exe_path;
        macos_impl::extract_macos_icon(icon_hint, &cache_png_path, icons_dir)
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        let _ = exe_path;
        linux_impl::extract_linux_icon(icon_hint, &cache_png_path, icons_dir)
    }
}

#[cfg(target_os = "windows")]
mod win_impl {
    use super::read_cached_data_url;
    use std::fs::{self, File};
    use std::io::BufWriter;
    use std::mem::zeroed;
    use std::os::windows::ffi::OsStrExt;
    use std::path::Path;
    use std::ptr;
    use windows_sys::Win32::Graphics::Gdi::{
        BI_RGB, BITMAP, BITMAPINFO, BITMAPINFOHEADER, DIB_RGB_COLORS, DeleteObject, GetDC,
        GetDIBits, GetObjectW, ReleaseDC,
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

    pub fn extract_win_icon(
        exe_path: &Path,
        cache_png_path: &Path,
        icons_dir: &Path,
    ) -> Option<String> {
        if !exe_path.is_file() {
            return None;
        }
        let hicon = extract_win32_hicon(exe_path)?;
        let rgba_result = unsafe { hicon_to_rgba(hicon) };
        unsafe {
            DestroyIcon(hicon);
        }

        let (width, height, rgba) = rgba_result?;
        if width == 0 || height == 0 {
            return None;
        }

        let _ = fs::create_dir_all(icons_dir);
        if write_rgba_png(cache_png_path, width, height, &rgba).is_ok() {
            return read_cached_data_url(cache_png_path, "image/png");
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
            let mut h_large: HICON = ptr::null_mut();
            let mut h_small: HICON = ptr::null_mut();
            let size_param: u32 = (16 << 16) | 48;
            let hr =
                SHDefExtractIconW(wide.as_ptr(), 0, 0, &mut h_large, &mut h_small, size_param);
            if !h_small.is_null() {
                DestroyIcon(h_small);
            }
            if hr == 0 && !h_large.is_null() {
                return Some(h_large);
            }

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
            bmi.bmiHeader.biHeight = -(height as i32);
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
}

#[cfg(target_os = "macos")]
mod macos_impl {
    use super::read_cached_data_url;
    use std::fs;
    use std::path::Path;
    use std::process::Command;

    pub fn extract_macos_icon(
        icon_hint: Option<&Path>,
        cache_png_path: &Path,
        icons_dir: &Path,
    ) -> Option<String> {
        let src = icon_hint?;
        if !src.is_file() {
            return None;
        }
        let _ = fs::create_dir_all(icons_dir);
        if src
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("png"))
        {
            if fs::copy(src, cache_png_path).is_ok() {
                return read_cached_data_url(cache_png_path, "image/png");
            }
        }
        // Use macOS built-in `sips` to convert `.icns` (including JPEG2000 Retina ic10) to 64x64 PNG
        let status = Command::new("/usr/bin/sips")
            .args(["-s", "format", "png", "-Z", "64"])
            .arg(src)
            .arg("--out")
            .arg(cache_png_path)
            .output()
            .ok()?;
        if status.status.success() {
            return read_cached_data_url(cache_png_path, "image/png");
        }
        None
    }
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
mod linux_impl {
    use super::read_cached_data_url;
    use std::fs;
    use std::path::Path;

    pub fn extract_linux_icon(
        icon_hint: Option<&Path>,
        cache_png_path: &Path,
        icons_dir: &Path,
    ) -> Option<String> {
        let src = icon_hint?;
        if !src.is_file() {
            return None;
        }
        let ext = src
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();
        let _ = fs::create_dir_all(icons_dir);
        if ext == "png" {
            let _ = fs::copy(src, cache_png_path);
            return read_cached_data_url(cache_png_path, "image/png")
                .or_else(|| read_cached_data_url(src, "image/png"));
        }
        if ext == "svg" {
            return read_cached_data_url(src, "image/svg+xml");
        }
        None
    }
}
