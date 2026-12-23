//! 文档解析层：PDF 文本抽取、页面渲染、图片解析。

use std::path::PathBuf;

pub mod image;
pub mod ocr;
pub mod pdf;

pub const POINTS_PER_INCH: f64 = 72.0;
pub const DEFAULT_DPI: u32 = 150;
/// 少于这个行数就认为该页是扫描件。
pub const MIN_TEXT_LINES: usize = 3;

/// 单个字符的水平范围（PDF point）。
#[derive(Debug, Clone, Default)]
pub struct CharBox {
    pub text: String,
    pub x0: f64,
    pub x1: f64,
}

/// 一行文本及其在页面坐标点下的位置。
#[derive(Debug, Clone, Default)]
pub struct TextLine {
    pub text: String,
    pub x0: f64,
    pub top: f64,
    pub x1: f64,
    pub bottom: f64,
    pub font: String,
    pub size: f64,
    pub chars: Vec<CharBox>,
}

impl TextLine {
    /// 与 `chars` 逐字符对齐的文本；没有 chars 时退回 text。
    pub fn char_text(&self) -> String {
        if self.chars.is_empty() {
            self.text.clone()
        } else {
            self.chars.iter().map(|c| c.text.as_str()).collect()
        }
    }
}

/// 页面解析结果（pdf / image 共用）。
#[derive(Debug, Clone)]
pub struct ParsedPage {
    pub index: usize,
    pub width_px: u32,
    pub height_px: u32,
    pub image_path: PathBuf,
    pub lines: Vec<TextLine>,
    pub is_scanned: bool,
}

/// point → pixel，并转成前端契约的 BoundingBox 形状。
pub fn to_pixel_bbox(x0: f64, top: f64, x1: f64, bottom: f64, scale: f64) -> crate::schema::BoundingBox {
    crate::schema::BoundingBox {
        left: round2(x0 * scale),
        top: round2(top * scale),
        width: round2((x1 - x0) * scale),
        height: round2((bottom - top) * scale),
    }
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

pub use pdf::PdfParser;
