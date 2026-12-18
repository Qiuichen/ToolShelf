use crate::time_util::format_bytes;
use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::{ImageFormat, Rgba, RgbaImage};
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::BufWriter;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageCompressReport {
    pub processed: usize,
    pub total_before_bytes: u64,
    pub total_after_bytes: u64,
    pub saved_percent: i32,
    pub formatted_before: String,
    pub formatted_after: String,
    pub output_dir: String,
}

/// Batch compress / convert images offline (JPG / PNG / WebP).
/// Re-encoding cleanly strips EXIF GPS & camera privacy metadata automatically.
pub fn compress_images_batch(
    paths: &[String],
    target_format: &str,
    quality: u8,
    max_width: Option<u32>,
    output_dir: &Path,
) -> Result<ImageCompressReport, String> {
    if paths.is_empty() {
        return Err("请先选择至少一张图片".to_string());
    }
    fs::create_dir_all(output_dir).map_err(|e| format!("创建输出目录失败: {}", e))?;

    let fmt_lower = target_format.trim().to_lowercase();
    let q = quality.clamp(20, 100);
    let mut processed = 0usize;
    let mut total_before = 0u64;
    let mut total_after = 0u64;

    for raw in paths {
        let p = Path::new(raw.trim());
        if !p.is_file() {
            continue;
        }
        let before = fs::metadata(p).map(|m| m.len()).unwrap_or(0);
        let mut img = image::open(p)
            .map_err(|e| format!("无法解码图片 {}: {}", p.display(), e))?;

        if let Some(mw) = max_width.filter(|&w| w >= 64) {
            if img.width() > mw {
                let ratio = mw as f64 / img.width() as f64;
                let new_h = ((img.height() as f64) * ratio).round().max(1.0) as u32;
                img = img.resize(mw, new_h, FilterType::Lanczos3);
            }
        }

        let stem = p
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "image".to_string());

        let (ext, out_path) = match fmt_lower.as_str() {
            "jpg" | "jpeg" => ("jpg", output_dir.join(format!("{}_min.jpg", stem))),
            "webp" => ("webp", output_dir.join(format!("{}_min.webp", stem))),
            "png" => ("png", output_dir.join(format!("{}_min.png", stem))),
            _ => ("jpg", output_dir.join(format!("{}_min.jpg", stem))),
        };

        match ext {
            "jpg" => {
                let rgb = img.to_rgb8();
                let f = File::create(&out_path).map_err(|e| e.to_string())?;
                let mut enc = JpegEncoder::new_with_quality(BufWriter::new(f), q);
                enc.encode_image(&rgb).map_err(|e| e.to_string())?;
            }
            "webp" => {
                img.save_with_format(&out_path, ImageFormat::WebP)
                    .map_err(|e| format!("保存 WebP 失败: {}", e))?;
            }
            _ => {
                img.save_with_format(&out_path, ImageFormat::Png)
                    .map_err(|e| format!("保存 PNG 失败: {}", e))?;
            }
        }

        let after = fs::metadata(&out_path).map(|m| m.len()).unwrap_or(0);
        total_before = total_before.saturating_add(before);
        total_after = total_after.saturating_add(after);
        processed += 1;
    }

    let saved_percent = if total_before > 0 {
        (((total_before as f64 - total_after as f64) / total_before as f64) * 100.0).round() as i32
    } else {
        0
    };

    Ok(ImageCompressReport {
        processed,
        total_before_bytes: total_before,
        total_after_bytes: total_after,
        saved_percent,
        formatted_before: format_bytes(total_before),
        formatted_after: format_bytes(total_after),
        output_dir: output_dir.to_string_lossy().to_string(),
    })
}

/// Stitch multiple images vertically or horizontally into a single long image (e.g. receipts / chat logs).
pub fn stitch_images(
    paths: &[String],
    direction: &str,
    gap_px: u32,
    output_path: &Path,
) -> Result<String, String> {
    if paths.len() < 2 {
        return Err("请至少选择 2 张图片进行拼接".to_string());
    }

    let mut imgs = Vec::with_capacity(paths.len());
    for raw in paths {
        let p = Path::new(raw.trim());
        let im = image::open(p).map_err(|e| format!("解码图片 {} 失败: {}", p.display(), e))?;
        imgs.push(im);
    }

    let vertical = direction != "horizontal";
    let gap = gap_px.min(120);

    let canvas = if vertical {
        let target_w = imgs.iter().map(|i| i.width()).max().unwrap_or(1);
        let resized: Vec<RgbaImage> = imgs
            .into_iter()
            .map(|i| {
                if i.width() != target_w {
                    let h = ((i.height() as f64) * (target_w as f64 / i.width() as f64))
                        .round()
                        .max(1.0) as u32;
                    i.resize_exact(target_w, h, FilterType::Lanczos3).to_rgba8()
                } else {
                    i.to_rgba8()
                }
            })
            .collect();
        let total_h: u32 = resized.iter().map(|i| i.height()).sum::<u32>()
            + gap * (resized.len().saturating_sub(1) as u32);
        let mut out = RgbaImage::from_pixel(target_w, total_h, Rgba([255, 255, 255, 255]));
        let mut y = 0u32;
        for im in resized {
            image::imageops::overlay(&mut out, &im, 0, y as i64);
            y += im.height() + gap;
        }
        out
    } else {
        let target_h = imgs.iter().map(|i| i.height()).max().unwrap_or(1);
        let resized: Vec<RgbaImage> = imgs
            .into_iter()
            .map(|i| {
                if i.height() != target_h {
                    let w = ((i.width() as f64) * (target_h as f64 / i.height() as f64))
                        .round()
                        .max(1.0) as u32;
                    i.resize_exact(w, target_h, FilterType::Lanczos3).to_rgba8()
                } else {
                    i.to_rgba8()
                }
            })
            .collect();
        let total_w: u32 = resized.iter().map(|i| i.width()).sum::<u32>()
            + gap * (resized.len().saturating_sub(1) as u32);
        let mut out = RgbaImage::from_pixel(total_w, target_h, Rgba([255, 255, 255, 255]));
        let mut x = 0u32;
        for im in resized {
            image::imageops::overlay(&mut out, &im, x as i64, 0);
            x += im.width() + gap;
        }
        out
    };

    let (w, h) = canvas.dimensions();
    canvas
        .save(output_path)
        .map_err(|e| format!("保存拼接长图失败: {}", e))?;

    Ok(format!(
        "成功拼接 {} 张图片（{}×{} px），已保存至 {}",
        paths.len(),
        w,
        h,
        output_path.display()
    ))
}
