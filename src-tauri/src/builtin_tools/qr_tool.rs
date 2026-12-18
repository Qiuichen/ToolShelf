use image::{Luma, Rgb, RgbImage};
use qrcode::render::svg;
use qrcode::QrCode;
use std::path::Path;

pub fn generate_qr_svg(content: &str) -> Result<String, String> {
    let trimmed = content.trim();
    if trimmed.is_empty() {
        return Err("请输入要生成二维码的文本或链接".to_string());
    }
    let code = QrCode::new(trimmed.as_bytes())
        .map_err(|e| format!("内容过长或无法编码为二维码: {}", e))?;
    let svg_str = code
        .render::<svg::Color>()
        .min_dimensions(220, 220)
        .dark_color(svg::Color("#0f172a"))
        .light_color(svg::Color("#ffffff"))
        .quiet_zone(true)
        .build();
    Ok(svg_str)
}

pub fn save_qr_png(content: &str, output_path: &Path) -> Result<String, String> {
    let trimmed = content.trim();
    if trimmed.is_empty() {
        return Err("请输入要生成二维码的内容".to_string());
    }
    let code = QrCode::new(trimmed.as_bytes())
        .map_err(|e| format!("生成二维码失败: {}", e))?;

    let luma_img = code
        .render::<Luma<u8>>()
        .min_dimensions(512, 512)
        .quiet_zone(true)
        .build();

    let (w, h) = luma_img.dimensions();
    let mut rgb = RgbImage::new(w, h);
    for (x, y, px) in luma_img.enumerate_pixels() {
        let v = px.0[0];
        rgb.put_pixel(x, y, Rgb([v, v, v]));
    }
    rgb.save(output_path)
        .map_err(|e| format!("保存二维码 PNG 失败: {}", e))?;

    Ok(output_path.to_string_lossy().to_string())
}
