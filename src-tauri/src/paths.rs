//! 全项目**唯一**的路径解析处。
//!
//! 新架构下引擎是进程内 Rust 服务，不再需要解析 Python sidecar 可执行文件路径。

use std::path::PathBuf;

use tauri::{AppHandle, Manager};

/// 应用数据目录。
///
/// macOS 上不能写进 .app bundle（只读且破坏签名），必须放 app_data_dir：
///   macOS   ~/Library/Application Support/com.pagescope.app/
///   Windows %APPDATA%\com.pagescope.app\
///   Linux   ~/.local/share/com.pagescope.app/
#[allow(dead_code)]
pub fn app_data_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("拿不到 app_data_dir: {e}"))?;
    std::fs::create_dir_all(&dir).map_err(|e| format!("创建数据目录失败: {e}"))?;
    Ok(dir)
}

/// OCR 模型目录。
#[allow(dead_code)]
pub fn model_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app_data_dir(app)?.join("models");
    std::fs::create_dir_all(&dir).map_err(|e| format!("创建模型目录失败: {e}"))?;
    Ok(dir)
}

/// PDFium 动态库候选路径（打包后随 resources 分发）。
#[allow(dead_code)]
pub fn pdfium_path(app: &AppHandle) -> Option<PathBuf> {
    if let Ok(existing) = std::env::var("PAGESCOPE_PDFIUM_PATH") {
        if !existing.is_empty() {
            return Some(PathBuf::from(existing));
        }
    }

    let dir = app.path().resource_dir().ok()?.join("pdfium");
    #[cfg(target_os = "macos")]
    let names = ["libpdfium.dylib"];
    #[cfg(target_os = "windows")]
    let names = ["pdfium.dll"];
    #[cfg(all(unix, not(target_os = "macos")))]
    let names = ["libpdfium.so"];

    for name in names {
        let candidate = dir.join(name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}
