//! OCR —— 惰性加载（与 Python 侧一致，当前为占位）。
//!
//! 模型选型：RapidOCR + PP-OCRv5 mobile (ONNX)。
//! 真正的推理实现在 `pagescope-ocr` crate 中。

use std::sync::atomic::{AtomicBool, Ordering};

static LOADED: AtomicBool = AtomicBool::new(false);

pub fn is_loaded() -> bool {
    LOADED.load(Ordering::SeqCst)
}

pub fn recognize(
    _page: &super::ParsedPage,
    _model_dir: &str,
) -> Result<Vec<(String, (f64, f64, f64, f64))>, String> {
    Err("OCR 尚未接入。当前版本只处理电子版 PDF；扫描件支持需要先实现模型下载/离线导入。".to_string())
}
