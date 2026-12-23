//! OCR 引擎（PP-OCRv5 ONNX）。
//!
//! 目前与 Python 侧保持相同状态：只提供健康检查所需的占位实现。
//! 推理接入计划使用 `ort` + PP-OCRv5 mobile ONNX 模型。

use std::sync::atomic::{AtomicBool, Ordering};

static LOADED: AtomicBool = AtomicBool::new(false);

/// 模型是否已加载。电子版 PDF 场景下始终为 false。
pub fn is_loaded() -> bool {
    LOADED.load(Ordering::SeqCst)
}

/// 对单页图片做 OCR，返回行级 `(text, bbox_pt)`。
pub fn recognize(_image_path: &std::path::Path, _model_dir: &str) -> Result<Vec<(String, (f64, f64, f64, f64))>, String> {
    Err("OCR 尚未接入。当前版本只处理电子版 PDF；扫描件支持需要先实现模型下载/离线导入。".to_string())
}
