//! 图片解析：把图片帧渲染成 PNG 页面。
//!
//! 支持 PNG / JPG / JPEG / TIFF（多帧 TIFF 拆成多页），透明背景压到白底，
//! 并处理 EXIF 方向。

use std::fs::File;
use std::io::BufReader;
use std::path::Path;

use image::metadata::Orientation;
use image::{DynamicImage, ImageDecoder, ImageReader, Rgb, RgbImage};

use crate::error::{EngineError, Result};
use super::ParsedPage;

pub const IMAGE_SUFFIXES: &[&str] = &[".png", ".jpg", ".jpeg", ".tif", ".tiff"];

pub fn is_image_path(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|ext| {
            let suffix = format!(".{}", ext.to_lowercase());
            IMAGE_SUFFIXES.contains(&suffix.as_str())
        })
        .unwrap_or(false)
}

pub fn parse_image(path: &Path, out_dir: &Path, stem: &str) -> Result<Vec<ParsedPage>> {
    std::fs::create_dir_all(out_dir)?;
    let mut pages = Vec::new();

    let is_tiff = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| matches!(e.to_lowercase().as_str(), "tif" | "tiff"))
        .unwrap_or(false);

    if is_tiff {
        let frames = decode_tiff_frames(path)?;
        for (index, frame) in frames.into_iter().enumerate() {
            let image_path = out_dir.join(format!("{stem}_p{index}.png"));
            let (w, h) = save_rgb_png(&frame, &image_path)?;
            pages.push(ParsedPage {
                index,
                width_px: w,
                height_px: h,
                image_path,
                lines: Vec::new(),
                is_scanned: true,
            });
        }
    } else {
        let img = decode_with_orientation(path)?;
        let rgb = to_rgb_white(&img);
        let image_path = out_dir.join(format!("{stem}_p0.png"));
        let (w, h) = save_rgb_png(&rgb, &image_path)?;
        pages.push(ParsedPage {
            index: 0,
            width_px: w,
            height_px: h,
            image_path,
            lines: Vec::new(),
            is_scanned: true,
        });
    }

    if pages.is_empty() {
        return Err(EngineError::Message(format!("图片没有可读取的帧：{}", path.display())));
    }
    Ok(pages)
}

fn decode_with_orientation(path: &Path) -> Result<DynamicImage> {
    let reader = ImageReader::open(path)?.with_guessed_format()?;
    let mut decoder = reader.into_decoder()?;
    let orientation = decoder.orientation()?;
    let mut img = DynamicImage::from_decoder(decoder)?;
    img.apply_orientation(orientation);
    Ok(img)
}

/// 透明背景压到白底，统一输出 RGB。
fn to_rgb_white(img: &DynamicImage) -> RgbImage {
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    let mut out = RgbImage::new(w, h);
    for (x, y, px) in rgba.enumerate_pixels() {
        let a = px[3] as u32;
        let blend = |c: u8| -> u8 {
            ((c as u32 * a + 255 * (255 - a) + 127) / 255) as u8
        };
        out.put_pixel(x, y, Rgb([blend(px[0]), blend(px[1]), blend(px[2])]));
    }
    out
}

fn save_rgb_png(img: &RgbImage, path: &Path) -> Result<(u32, u32)> {
    let (w, h) = img.dimensions();
    img.save(path)?;
    Ok((w, h))
}

fn decode_tiff_frames(path: &Path) -> Result<Vec<RgbImage>> {
    let file = File::open(path)?;
    let mut decoder = tiff::decoder::Decoder::new(BufReader::new(file))
        .map_err(|e| EngineError::Message(format!("TIFF 解码失败：{e}")))?;

    let mut frames = Vec::new();
    loop {
        let (w, h) = decoder
            .dimensions()
            .map_err(|e| EngineError::Message(format!("TIFF 尺寸读取失败：{e}")))?;
        let color_type = decoder
            .colortype()
            .map_err(|e| EngineError::Message(format!("TIFF 色彩类型读取失败：{e}")))?;
        let result = decoder
            .read_image()
            .map_err(|e| EngineError::Message(format!("TIFF 帧解码失败：{e}")))?;
        let orientation = decoder
            .get_tag_u32(tiff::tags::Tag::Orientation)
            .ok()
            .and_then(|v| u8::try_from(v).ok())
            .and_then(Orientation::from_exif)
            .unwrap_or(Orientation::NoTransforms);

        let rgb = tiff_result_to_rgb(result, color_type, w, h)?;
        let mut dyn_img = DynamicImage::ImageRgb8(rgb);
        dyn_img.apply_orientation(orientation);
        frames.push(dyn_img.to_rgb8());

        if decoder.more_images() {
            decoder
                .next_image()
                .map_err(|e| EngineError::Message(format!("TIFF 切帧失败：{e}")))?;
        } else {
            break;
        }
    }
    Ok(frames)
}

fn tiff_result_to_rgb(
    result: tiff::decoder::DecodingResult,
    color_type: tiff::ColorType,
    w: u32,
    h: u32,
) -> Result<RgbImage> {
    use tiff::decoder::DecodingResult;
    let n = (w as usize) * (h as usize);

    let bytes: Vec<u8> = match result {
        DecodingResult::U8(v) => v,
        DecodingResult::U16(v) => v.iter().map(|&x| (x >> 8) as u8).collect(),
        DecodingResult::U32(v) => v.iter().map(|&x| (x >> 24) as u8).collect(),
        DecodingResult::U64(v) => v.iter().map(|&x| (x >> 56) as u8).collect(),
        DecodingResult::F32(v) => v.iter().map(|&x| (x.clamp(0.0, 1.0) * 255.0) as u8).collect(),
        DecodingResult::F64(v) => v.iter().map(|&x| (x.clamp(0.0, 1.0) * 255.0) as u8).collect(),
        _ => return Err(EngineError::Message("不支持的 TIFF 像素格式".into())),
    };

    let mut out = RgbImage::new(w, h);
    match color_type {
        tiff::ColorType::RGB(_) => {
            if bytes.len() < n * 3 {
                return Err(EngineError::Message("TIFF RGB 数据长度不足".into()));
            }
            for i in 0..n {
                out.put_pixel(
                    (i % w as usize) as u32,
                    (i / w as usize) as u32,
                    Rgb([bytes[i * 3], bytes[i * 3 + 1], bytes[i * 3 + 2]]),
                );
            }
        }
        tiff::ColorType::RGBA(_) => {
            if bytes.len() < n * 4 {
                return Err(EngineError::Message("TIFF RGBA 数据长度不足".into()));
            }
            for i in 0..n {
                let a = bytes[i * 4 + 3] as u32;
                let blend = |c: u8| -> u8 { ((c as u32 * a + 255 * (255 - a) + 127) / 255) as u8 };
                out.put_pixel(
                    (i % w as usize) as u32,
                    (i / w as usize) as u32,
                    Rgb([
                        blend(bytes[i * 4]),
                        blend(bytes[i * 4 + 1]),
                        blend(bytes[i * 4 + 2]),
                    ]),
                );
            }
        }
        tiff::ColorType::Gray(_) => {
            if bytes.len() < n {
                return Err(EngineError::Message("TIFF Gray 数据长度不足".into()));
            }
            for i in 0..n {
                let g = bytes[i];
                out.put_pixel(
                    (i % w as usize) as u32,
                    (i / w as usize) as u32,
                    Rgb([g, g, g]),
                );
            }
        }
        tiff::ColorType::GrayA(_) => {
            if bytes.len() < n * 2 {
                return Err(EngineError::Message("TIFF GrayA 数据长度不足".into()));
            }
            for i in 0..n {
                let g = bytes[i * 2] as u32;
                let a = bytes[i * 2 + 1] as u32;
                let v = ((g * a + 255 * (255 - a) + 127) / 255) as u8;
                out.put_pixel(
                    (i % w as usize) as u32,
                    (i / w as usize) as u32,
                    Rgb([v, v, v]),
                );
            }
        }
        _ => {
            return Err(EngineError::Message(format!(
                "暂不支持的 TIFF 色彩类型：{:?}",
                color_type
            )))
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multi_frame_tiff_becomes_multiple_pages() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("multi.tif");

        // 用 tiff crate 写一个两帧的 RGB8 TIFF
        {
            let file = File::create(&path).unwrap();
            let mut encoder = tiff::encoder::TiffEncoder::new(file).unwrap();
            let mut buf1 = Vec::new();
            for _ in 0..120 {
                for _ in 0..100 {
                    buf1.extend_from_slice(&[255, 255, 255]);
                }
            }
            let buf2 = vec![0u8; 100 * 120 * 3];
            encoder
                .write_image::<tiff::encoder::colortype::RGB8>(100, 120, &buf1)
                .unwrap();
            encoder
                .write_image::<tiff::encoder::colortype::RGB8>(100, 120, &buf2)
                .unwrap();
        }

        let pages = parse_image(&path, &tmp.path().join("out"), "old").unwrap();
        assert_eq!(pages.len(), 2);
        assert_eq!((pages[0].width_px, pages[0].height_px), (100, 120));
        assert_eq!((pages[1].width_px, pages[1].height_px), (100, 120));
        assert!(pages.iter().all(|p| p.image_path.is_file()));
    }

    #[test]
    fn transparent_png_is_composited_on_white() {
        let tmp = tempfile::tempdir().unwrap();
        let source = tmp.path().join("transparent.png");
        let img = image::RgbaImage::from_pixel(20, 20, image::Rgba([0, 0, 0, 0]));
        img.save(&source).unwrap();

        let pages = parse_image(&source, &tmp.path().join("out"), "old").unwrap();
        let rendered = image::open(&pages[0].image_path).unwrap().to_rgb8();
        assert_eq!(*rendered.get_pixel(10, 10), Rgb([255, 255, 255]));
    }
}
