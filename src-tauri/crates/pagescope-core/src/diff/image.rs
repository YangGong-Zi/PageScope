//! 图片 diff：像素差异 → 连通区域 → bbox。
//!
//! 与 `server/app/diff/image.py` 行为对齐，输出仍使用统一的 DiffResult。

use image::{Rgb, RgbImage};

use crate::error::Result;
use crate::parser::ParsedPage;
use crate::schema::DiffType;

use super::engine::{DiffResult, RegionPt};

pub const PIXEL_THRESHOLD: u8 = 28;
pub const BLUR_RADIUS: f32 = 1.0;
pub const DILATE_SIZE: u32 = 5;
pub const GRID: u32 = 8;
pub const MIN_REGION_AREA: u32 = 24;
pub const MERGE_MARGIN: i32 = 12;

pub fn diff_images(old_pages: &[ParsedPage], new_pages: &[ParsedPage]) -> Result<DiffResult> {
    let mut result = DiffResult {
        old: vec![Vec::new(); old_pages.len()],
        new: vec![Vec::new(); new_pages.len()],
        ..Default::default()
    };
    let mut pair_seq = 0usize;
    let mut next_id = || {
        pair_seq += 1;
        format!("d{:05}", pair_seq)
    };

    let paired = old_pages.len().min(new_pages.len());
    for index in 0..paired {
        for (old_bbox, new_bbox) in diff_page_images(&old_pages[index], &new_pages[index])? {
            let pair_id = next_id();
            result.old[index].push(RegionPt {
                text: String::new(),
                bbox: old_bbox,
                diff_type: DiffType::Modified,
                pair_id: pair_id.clone(),
            });
            result.new[index].push(RegionPt {
                text: String::new(),
                bbox: new_bbox,
                diff_type: DiffType::Modified,
                pair_id,
            });
            result.replacements += 1;
        }
    }

    for index in old_pages.len()..new_pages.len() {
        let page = &new_pages[index];
        result.new[index].push(RegionPt {
            text: String::new(),
            bbox: (
                0.0,
                0.0,
                page.width_px as f64,
                page.height_px as f64,
            ),
            diff_type: DiffType::Added,
            pair_id: next_id(),
        });
        result.additions += 1;
    }

    for index in new_pages.len()..old_pages.len() {
        let page = &old_pages[index];
        result.old[index].push(RegionPt {
            text: String::new(),
            bbox: (
                0.0,
                0.0,
                page.width_px as f64,
                page.height_px as f64,
            ),
            diff_type: DiffType::Removed,
            pair_id: next_id(),
        });
        result.deletions += 1;
    }

    Ok(result)
}

type Bbox = (f64, f64, f64, f64);

fn diff_page_images(old_page: &ParsedPage, new_page: &ParsedPage) -> Result<Vec<(Bbox, Bbox)>> {
    let old_image = image::open(&old_page.image_path)?.to_rgb8();
    let new_image = image::open(&new_page.image_path)?.to_rgb8();

    let (ref_w, ref_h) = old_image.dimensions();
    let comparable_new = if new_image.dimensions() == old_image.dimensions() {
        new_image.clone()
    } else {
        image::imageops::resize(&new_image, ref_w, ref_h, image::imageops::FilterType::Lanczos3)
    };

    let mask = diff_mask(&old_image, &comparable_new);
    if bbox_of(&mask, ref_w, ref_h).is_none() {
        return Ok(Vec::new());
    }

    let boxes = merge_boxes(connected_boxes(&mask, ref_w, ref_h), MERGE_MARGIN);

    let scale_x = new_image.width() as f64 / ref_w as f64;
    let scale_y = new_image.height() as f64 / ref_h as f64;

    let regions = boxes
        .into_iter()
        .map(|(x0, y0, x1, y1)| {
            let old = (x0 as f64, y0 as f64, x1 as f64, y1 as f64);
            let new = (
                x0 as f64 * scale_x,
                y0 as f64 * scale_y,
                x1 as f64 * scale_x,
                y1 as f64 * scale_y,
            );
            (old, new)
        })
        .collect();
    Ok(regions)
}

fn diff_mask(old: &RgbImage, new: &RgbImage) -> Vec<u8> {
    let old_blur = gaussian_blur(old, BLUR_RADIUS);
    let new_blur = gaussian_blur(new, BLUR_RADIUS);
    let (w, h) = old.dimensions();
    let mut mask = vec![0u8; (w * h) as usize];
    for y in 0..h {
        for x in 0..w {
            let a = *old_blur.get_pixel(x, y);
            let b = *new_blur.get_pixel(x, y);
            let d = (a[0] as i16 - b[0] as i16)
                .abs()
                .max((a[1] as i16 - b[1] as i16).abs())
                .max((a[2] as i16 - b[2] as i16).abs());
            if d >= PIXEL_THRESHOLD as i16 {
                mask[(y * w + x) as usize] = 255;
            }
        }
    }
    dilate(&mask, w, h, DILATE_SIZE)
}

/// 3x3 / 5x5 高斯核的近似（Pillow 的 GaussianBlur 也是近似实现）。
fn gaussian_blur(src: &RgbImage, radius: f32) -> RgbImage {
    let (w, h) = src.dimensions();
    let sigma = radius.max(0.1) as f64;
    let kernel_radius = radius.ceil() as i32;
    let size = (kernel_radius * 2 + 1) as usize;
    let mut kernel = vec![0.0f64; size];
    let mut sum = 0.0;
    for i in 0..size {
        let x = i as i32 - kernel_radius;
        let v = (-((x * x) as f64) / (2.0 * sigma * sigma)).exp();
        kernel[i] = v;
        sum += v;
    }
    for v in &mut kernel {
        *v /= sum;
    }

    let mut tmp = vec![[0.0f64; 3]; (w * h) as usize];
    // horizontal
    for y in 0..h {
        for x in 0..w {
            let mut acc = [0.0f64; 3];
            for (ki, &kv) in kernel.iter().enumerate() {
                let sx = (x as i32 + ki as i32 - kernel_radius).clamp(0, w as i32 - 1) as u32;
                let p = src.get_pixel(sx, y);
                for c in 0..3 {
                    acc[c] += p[c] as f64 * kv;
                }
            }
            tmp[(y * w + x) as usize] = acc;
        }
    }
    // vertical
    let mut out = RgbImage::new(w, h);
    for y in 0..h {
        for x in 0..w {
            let mut acc = [0.0f64; 3];
            for (ki, &kv) in kernel.iter().enumerate() {
                let sy = (y as i32 + ki as i32 - kernel_radius).clamp(0, h as i32 - 1) as u32;
                let p = tmp[(sy * w + x) as usize];
                for c in 0..3 {
                    acc[c] += p[c] * kv;
                }
            }
            let px = Rgb([
                acc[0].round().clamp(0.0, 255.0) as u8,
                acc[1].round().clamp(0.0, 255.0) as u8,
                acc[2].round().clamp(0.0, 255.0) as u8,
            ]);
            out.put_pixel(x, y, px);
        }
    }
    out
}

/// 最大值滤波（膨胀），size 必须为奇数。
fn dilate(mask: &[u8], w: u32, h: u32, size: u32) -> Vec<u8> {
    let r = (size / 2) as i32;
    let mut tmp = vec![0u8; (w * h) as usize];
    for y in 0..h {
        for x in 0..w {
            let mut m = 0u8;
            for dx in -r..=r {
                let sx = (x as i32 + dx).clamp(0, w as i32 - 1) as u32;
                m = m.max(mask[(y * w + sx) as usize]);
            }
            tmp[(y * w + x) as usize] = m;
        }
    }
    let mut out = vec![0u8; (w * h) as usize];
    for y in 0..h {
        for x in 0..w {
            let mut m = 0u8;
            for dy in -r..=r {
                let sy = (y as i32 + dy).clamp(0, h as i32 - 1) as u32;
                m = m.max(tmp[(sy * w + x) as usize]);
            }
            out[(y * w + x) as usize] = m;
        }
    }
    out
}

fn bbox_of(mask: &[u8], w: u32, h: u32) -> Option<(u32, u32, u32, u32)> {
    let mut min_x = u32::MAX;
    let mut min_y = u32::MAX;
    let mut max_x = 0u32;
    let mut max_y = 0u32;
    let mut any = false;
    for y in 0..h {
        for x in 0..w {
            if mask[(y * w + x) as usize] > 0 {
                any = true;
                min_x = min_x.min(x);
                min_y = min_y.min(y);
                max_x = max_x.max(x);
                max_y = max_y.max(y);
            }
        }
    }
    if any {
        Some((min_x, min_y, max_x + 1, max_y + 1))
    } else {
        None
    }
}

fn connected_boxes(mask: &[u8], w: u32, h: u32) -> Vec<(i32, i32, i32, i32)> {
    let grid_w = ((w as f64 / GRID as f64).ceil() as u32).max(1);
    let grid_h = ((h as f64 / GRID as f64).ceil() as u32).max(1);
    let mut active = vec![false; (grid_w * grid_h) as usize];

    // BOX 降采样后像素 > 0 ⇔ 对应源区域内存在非零掩码
    for gy in 0..grid_h {
        let sy0 = ((gy as u64 * h as u64) / grid_h as u64) as u32;
        let sy1 = (((gy + 1) as u64 * h as u64) / grid_h as u64) as u32;
        for gx in 0..grid_w {
            let sx0 = ((gx as u64 * w as u64) / grid_w as u64) as u32;
            let sx1 = (((gx + 1) as u64 * w as u64) / grid_w as u64) as u32;
            let mut hit = false;
            'outer: for y in sy0..sy1.max(sy0 + 1).min(h) {
                for x in sx0..sx1.max(sx0 + 1).min(w) {
                    if mask[(y * w + x) as usize] > 0 {
                        hit = true;
                        break 'outer;
                    }
                }
            }
            active[(gy * grid_w + gx) as usize] = hit;
        }
    }

    let mut visited = vec![false; (grid_w * grid_h) as usize];
    let mut boxes = Vec::new();

    for gy in 0..grid_h {
        for gx in 0..grid_w {
            let idx = (gy * grid_w + gx) as usize;
            if !active[idx] || visited[idx] {
                continue;
            }
            let mut stack = vec![(gx, gy)];
            visited[idx] = true;
            let mut min_x = gx;
            let mut max_x = gx;
            let mut min_y = gy;
            let mut max_y = gy;

            while let Some((cx, cy)) = stack.pop() {
                min_x = min_x.min(cx);
                max_x = max_x.max(cx);
                min_y = min_y.min(cy);
                max_y = max_y.max(cy);
                for dx in -1i32..=1 {
                    for dy in -1i32..=1 {
                        if dx == 0 && dy == 0 {
                            continue;
                        }
                        let nx = cx as i32 + dx;
                        let ny = cy as i32 + dy;
                        if nx < 0 || ny < 0 || nx >= grid_w as i32 || ny >= grid_h as i32 {
                            continue;
                        }
                        let nidx = (ny as u32 * grid_w + nx as u32) as usize;
                        if active[nidx] && !visited[nidx] {
                            visited[nidx] = true;
                            stack.push((nx as u32, ny as u32));
                        }
                    }
                }
            }

            let base_x0 = (min_x * GRID) as i32;
            let base_y0 = (min_y * GRID) as i32;
            let base_x1 = (((max_x + 1) * GRID) as i32).min(w as i32);
            let base_y1 = (((max_y + 1) * GRID) as i32).min(h as i32);
            if base_x0 >= base_x1 || base_y0 >= base_y1 {
                continue;
            }
            let bw = (base_x1 - base_x0) as u32;
            let bh = (base_y1 - base_y0) as u32;
            let mut crop = vec![0u8; (bw * bh) as usize];
            for y in 0..bh {
                for x in 0..bw {
                    crop[(y * bw + x) as usize] =
                        mask[((base_y0 as u32 + y) * w + (base_x0 as u32 + x)) as usize];
                }
            }
            let Some(inner) = bbox_of(&crop, bw, bh) else {
                continue;
            };
            let bx0 = base_x0 + inner.0 as i32;
            let by0 = base_y0 + inner.1 as i32;
            let bx1 = base_x0 + inner.2 as i32;
            let by1 = base_y0 + inner.3 as i32;
            let area = (bx1 - bx0).max(0) as u32 * (by1 - by0).max(0) as u32;
            if area >= MIN_REGION_AREA {
                boxes.push((bx0, by0, bx1, by1));
            }
        }
    }
    boxes
}

fn merge_boxes(boxes: Vec<(i32, i32, i32, i32)>, margin: i32) -> Vec<(i32, i32, i32, i32)> {
    let mut pending = boxes;
    let mut merged = true;
    while merged {
        merged = false;
        let mut result = Vec::new();
        while let Some(mut b) = pending.pop() {
            let mut index = 0;
            while index < pending.len() {
                let other = pending[index];
                if near(b, other, margin) {
                    b = union(b, other);
                    pending.remove(index);
                    merged = true;
                } else {
                    index += 1;
                }
            }
            result.push(b);
        }
        pending = result;
    }
    pending
}

fn near(a: (i32, i32, i32, i32), b: (i32, i32, i32, i32), margin: i32) -> bool {
    !(a.2 + margin < b.0 || b.2 + margin < a.0 || a.3 + margin < b.1 || b.3 + margin < a.1)
}

fn union(a: (i32, i32, i32, i32), b: (i32, i32, i32, i32)) -> (i32, i32, i32, i32) {
    (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn make_page(tmp: &std::path::Path, name: &str, size: (u32, u32), rect: Option<(u32, u32, u32, u32)>) -> ParsedPage {
        let mut img = RgbImage::from_pixel(size.0, size.1, Rgb([255, 255, 255]));
        if let Some((x0, y0, x1, y1)) = rect {
            for y in y0..y1 {
                for x in x0..x1 {
                    img.put_pixel(x, y, Rgb([0, 0, 0]));
                }
            }
        }
        let path: PathBuf = tmp.join(format!("{name}.png"));
        img.save(&path).unwrap();
        ParsedPage {
            index: 0,
            width_px: size.0,
            height_px: size.1,
            image_path: path,
            lines: Vec::new(),
            is_scanned: true,
        }
    }

    #[test]
    fn identical_images_no_diff() {
        let tmp = tempfile::tempdir().unwrap();
        let old = vec![make_page(tmp.path(), "old", (200, 200), None)];
        let new = vec![make_page(tmp.path(), "new", (200, 200), None)];
        let result = diff_images(&old, &new).unwrap();
        assert_eq!(result.total(), 0);
    }

    #[test]
    fn changed_rect_produces_paired_region() {
        let tmp = tempfile::tempdir().unwrap();
        let old = vec![make_page(tmp.path(), "old", (200, 200), None)];
        let new = vec![make_page(tmp.path(), "new", (200, 200), Some((50, 50, 80, 80)))];
        let result = diff_images(&old, &new).unwrap();
        assert_eq!(result.replacements, 1);
        let old_region = &result.old[0][0];
        let new_region = &result.new[0][0];
        assert_eq!(old_region.pair_id, new_region.pair_id);
        let (l, t, r, b) = old_region.bbox;
        assert!(l >= 40.0 && l <= 52.0, "l={l}");
        assert!(r >= 75.0 && r <= 90.0, "r={r}");
        assert!(t >= 40.0 && t <= 52.0, "t={t}");
        assert!(b >= 75.0 && b <= 90.0, "b={b}");
    }

    #[test]
    fn extra_page_added() {
        let tmp = tempfile::tempdir().unwrap();
        let old = vec![make_page(tmp.path(), "old0", (200, 200), None)];
        let new = vec![
            make_page(tmp.path(), "new0", (200, 200), None),
            make_page(tmp.path(), "new1", (200, 200), Some((10, 10, 30, 30))),
        ];
        let result = diff_images(&old, &new).unwrap();
        assert_eq!(result.additions, 1);
        assert_eq!(result.new[1][0].diff_type, DiffType::Added);
    }
}
