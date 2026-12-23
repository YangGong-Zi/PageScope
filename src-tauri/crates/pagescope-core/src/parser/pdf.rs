//! PDF 解析：抽文本 + bbox，并渲染页面图片（PDFium）。
//!
//! 坐标系：
//!   PDFium 页面坐标  单位 point，原点左下
//!   pdfplumber      单位 point，原点左上（本模块对外统一成这一套）
//!   前端 <img>      单位 pixel，原点左上
//!
//! 所以这里把 PDFium 的 y 坐标翻转成左上原点，pipeline 再用
//! `scale = dpi / 72` 统一换算成像素。

use std::path::Path;

use pdfium_render::prelude::{PdfDocument, PdfRenderConfig, Pdfium};

use crate::error::{EngineError, Result};

use super::{CharBox, ParsedPage, TextLine, MIN_TEXT_LINES, POINTS_PER_INCH};

pub struct PdfParser {
    dpi: u32,
}

impl PdfParser {
    pub fn new(dpi: u32) -> Self {
        Self { dpi }
    }

    pub fn dpi(&self) -> u32 {
        self.dpi
    }

    pub fn scale(&self) -> f64 {
        self.dpi as f64 / POINTS_PER_INCH
    }

    pub fn parse(&self, pdf_path: &Path, out_dir: &Path, stem: &str) -> Result<Vec<ParsedPage>> {
        std::fs::create_dir_all(out_dir)?;
        let pdfium = load_pdfium()?;
        let document = pdfium
            .load_pdf_from_file(pdf_path, None)
            .map_err(|e| EngineError::Pdf(format!("打开 PDF 失败：{e}")))?;

        let scale = self.scale();
        let mut pages = Vec::new();

        for (index, page) in document.pages().iter().enumerate() {
            let page_img = out_dir.join(format!("{stem}_p{index}.png"));
            let config = PdfRenderConfig::new().scale_page_by_factor(scale as f32);
            let bitmap = page
                .render_with_config(&config)
                .map_err(|e| EngineError::Pdf(format!("渲染页面失败：{e}")))?;
            let image = bitmap.as_image().to_rgb8();
            let (width_px, height_px) = image.dimensions();
            image
                .save(&page_img)
                .map_err(|e| EngineError::Pdf(format!("保存页面图片失败：{e}")))?;

            let lines = extract_lines(&document, index, &page)?;
            let is_scanned = lines.len() < MIN_TEXT_LINES;

            pages.push(ParsedPage {
                index,
                width_px,
                height_px,
                image_path: page_img,
                lines,
                is_scanned,
            });
        }

        Ok(pages)
    }
}

fn load_pdfium() -> Result<Pdfium> {
    let candidates: Vec<std::path::PathBuf> = if let Ok(raw) = std::env::var("PAGESCOPE_PDFIUM_PATH") {
        if raw.is_empty() {
            Vec::new()
        } else {
            let path = std::path::PathBuf::from(&raw);
            if path.is_dir() {
                vec![Pdfium::pdfium_platform_library_name_at_path(&path)]
            } else {
                vec![path]
            }
        }
    } else {
        // 开发态默认搜索仓库里的资源目录（打包态由 Tauri 设置 PAGESCOPE_PDFIUM_PATH）
        let name = Pdfium::pdfium_platform_library_name();
        [
            std::path::PathBuf::from("src-tauri/resources/pdfium").join(&name),
            std::path::PathBuf::from("resources/pdfium").join(&name),
            std::path::PathBuf::from("../resources/pdfium").join(&name),
            // 编译期定位仓库资源目录，保证从任意 cwd 启动开发引擎都能找到
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../resources/pdfium")
                .join(&name),
        ]
        .into_iter()
        .filter(|p| p.is_file())
        .collect()
    };

    // 显式指定路径时优先用它；否则先尝试系统库，再尝试仓库资源目录。
    let explicit = std::env::var("PAGESCOPE_PDFIUM_PATH")
        .map(|v| !v.is_empty())
        .unwrap_or(false);

    let mut last_err: Option<String> = None;
    for path in &candidates {
        match Pdfium::bind_to_library(path) {
            Ok(bindings) => return Ok(Pdfium::new(bindings)),
            Err(e) => last_err = Some(e.to_string()),
        }
    }
    if !explicit {
        match Pdfium::bind_to_system_library() {
            Ok(bindings) => return Ok(Pdfium::new(bindings)),
            Err(e) => last_err = Some(e.to_string()),
        }
    }
    let searched = if candidates.is_empty() {
        Pdfium::pdfium_platform_library_name().to_string_lossy().into_owned()
    } else {
        candidates
            .iter()
            .map(|p| p.display().to_string())
            .collect::<Vec<_>>()
            .join(", ")
    };
    Err(EngineError::Pdf(format!(
        "加载 PDFium 失败（可执行 `pnpm pdfium:fetch`，或设置 PAGESCOPE_PDFIUM_PATH，\
         或把动态库放到 src-tauri/resources/pdfium/）：{}；已尝试：{}",
        last_err.unwrap_or_else(|| "未找到 PDFium".to_string()),
        searched
    )))
}

#[derive(Debug, Clone)]
struct RawChar {
    text: String,
    x0: f64,
    x1: f64,
    top: f64,
    bottom: f64,
    font: String,
    size: f64,
}

#[derive(Debug, Clone)]
struct LineAccum {
    chars: Vec<RawChar>,
    top: f64,
    bottom: f64,
    x0: f64,
    x1: f64,
}

impl LineAccum {
    fn new(ch: RawChar) -> Self {
        Self {
            top: ch.top,
            bottom: ch.bottom,
            x0: ch.x0,
            x1: ch.x1,
            chars: vec![ch],
        }
    }
    fn center_y(&self) -> f64 {
        (self.top + self.bottom) / 2.0
    }
    fn height(&self) -> f64 {
        (self.bottom - self.top).abs().max(0.1)
    }
    fn add(&mut self, ch: RawChar) {
        self.top = self.top.min(ch.top);
        self.bottom = self.bottom.max(ch.bottom);
        self.x0 = self.x0.min(ch.x0);
        self.x1 = self.x1.max(ch.x1);
        self.chars.push(ch);
    }
}

fn extract_lines(
    _document: &PdfDocument<'_>,
    _page_index: usize,
    page: &pdfium_render::prelude::PdfPage<'_>,
) -> Result<Vec<TextLine>> {
    let page_height = page.height().value as f64;
    let text = page
        .text()
        .map_err(|e| EngineError::Pdf(format!("读取页面文本失败：{e}")))?;
    let chars = text.chars();
    let mut raw_chars = Vec::new();

    for i in 0..chars.len() {
        let Ok(ch) = chars.get(i) else {
            continue;
        };
        let Some(unicode) = ch.unicode_char() else {
            continue;
        };
        if unicode == '\u{0}' || unicode.is_whitespace() {
            continue;
        }
        let Ok(rect) = ch.tight_bounds() else {
            continue;
        };
        let left = rect.left().value as f64;
        let right = rect.right().value as f64;
        let bottom_pdf = rect.bottom().value as f64;
        let top_pdf = rect.top().value as f64;
        if !left.is_finite() || !right.is_finite() || !top_pdf.is_finite() || !bottom_pdf.is_finite() {
            continue;
        }
        if right - left <= 0.0 && top_pdf - bottom_pdf <= 0.0 {
            continue;
        }
        let top = page_height - top_pdf;
        let bottom = page_height - bottom_pdf;
        raw_chars.push(RawChar {
            text: unicode.to_string(),
            x0: left,
            x1: right,
            top: top.min(bottom),
            bottom: top.max(bottom),
            font: ch.font_name(),
            size: ch.scaled_font_size().value as f64,
        });
    }

    if raw_chars.is_empty() {
        return Ok(Vec::new());
    }

    // 按阅读顺序近似排序：先纵后横
    raw_chars.sort_by(|a, b| {
        a.top
            .partial_cmp(&b.top)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.x0.partial_cmp(&b.x0).unwrap_or(std::cmp::Ordering::Equal))
    });

    let mut lines: Vec<LineAccum> = Vec::new();
    for ch in raw_chars {
        let ch_center = (ch.top + ch.bottom) / 2.0;
        let ch_height = (ch.bottom - ch.top).abs().max(0.1);
        let mut best: Option<usize> = None;
        let mut best_overlap = 0.0f64;

        for (idx, line) in lines.iter().enumerate() {
            let overlap = (line.bottom.min(ch.bottom) - line.top.max(ch.top)).max(0.0);
            let ratio = overlap / ch_height.min(line.height());
            if ratio > best_overlap {
                best_overlap = ratio;
                best = Some(idx);
            }
        }

        // 兜底：中心线足够接近也归为同一行（字符框上下沿不完全对齐时）
        let target = best.filter(|_| best_overlap >= 0.5).or_else(|| {
            lines.iter().position(|line| {
                let center_diff = (line.center_y() - ch_center).abs();
                center_diff <= line.height().max(ch_height) * 0.5
            })
        });

        match target {
            Some(idx) => lines[idx].add(ch),
            None => lines.push(LineAccum::new(ch)),
        }
    }

    let mut out = Vec::new();
    for mut line in lines {
        line.chars.sort_by(|a, b| {
            a.x0
                .partial_cmp(&b.x0)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        let mut text = String::new();
        let mut char_boxes = Vec::new();
        let mut prev_x1: Option<f64> = None;
        let mut prev_size = 0.0f64;

        for ch in &line.chars {
            if let Some(px1) = prev_x1 {
                let gap = ch.x0 - px1;
                let ref_size = ch.size.max(prev_size);
                let threshold = if ref_size > 0.0 {
                    ref_size * 0.25
                } else {
                    (ch.bottom - ch.top).max(1.0) * 0.25
                };
                if gap > threshold.max(0.5) {
                    text.push(' ');
                }
            }
            text.push_str(&ch.text);
            char_boxes.push(CharBox {
                text: ch.text.clone(),
                x0: ch.x0,
                x1: ch.x1,
            });
            prev_x1 = Some(ch.x1);
            prev_size = ch.size;
        }

        let display = text.trim().to_string();
        if display.is_empty() {
            continue;
        }
        let first = &line.chars[0];
        out.push(TextLine {
            text: display,
            x0: line.x0,
            top: line.top,
            x1: line.x1,
            bottom: line.bottom,
            font: first.font.clone(),
            size: first.size,
            chars: char_boxes,
        });
    }

    out.sort_by(|a, b| {
        a.top
            .partial_cmp(&b.top)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.x0.partial_cmp(&b.x0).unwrap_or(std::cmp::Ordering::Equal))
    });
    Ok(out)
}
