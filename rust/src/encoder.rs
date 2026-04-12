use anyhow::{Context, Result};
use image::{ImageBuffer, Rgb, ExtendedColorType};
use image::codecs::jpeg::JpegEncoder;

use crate::cursor::CursorInfo;

pub fn encode_jpeg(
    bgra:        &[u8],
    src_w:       u32,
    src_h:       u32,
    quality:     u8,
    target_size: Option<(u32, u32)>,
    cursor_info: Option<&CursorInfo>,
) -> Result<Vec<u8>> {
    // BGRA → RGB (descarta canal alpha, reordena B↔R)
    let rgb: Vec<u8> = bgra
        .chunks_exact(4)
        .flat_map(|p| [p[2], p[1], p[0]])
        .collect();

    let img = ImageBuffer::<Rgb<u8>, Vec<u8>>::from_raw(src_w, src_h, rgb)
        .context("Buffer BGRA incompatível com as dimensões fornecidas")?;

    let mut canvas = match target_size {
        Some((tw, th)) => image::imageops::resize(&img, tw, th, image::imageops::FilterType::Triangle),
        None           => img,
    };

    if let Some(ci) = cursor_info {
        crate::cursor::draw_cursor(&mut canvas, ci, src_w, src_h);
    }

    let final_img = image::DynamicImage::ImageRgb8(canvas);

    let mut out = Vec::new();
    JpegEncoder::new_with_quality(&mut out, quality)
        .encode(
            final_img.as_bytes(),
            final_img.width(),
            final_img.height(),
            ExtendedColorType::Rgb8,
        )
        .context("Falha ao codificar JPEG")?;

    Ok(out)
}
