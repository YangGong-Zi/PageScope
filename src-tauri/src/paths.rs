//! 全项目**唯一**的路径解析处。
//!
//! 开发态和打包态的资源位置完全不同，平台之间也有差异。
//! 把这些差异全部关在这一个文件里，其他地方一律 `use crate::paths::*`，
//! 不要在业务代码里拼路径。
//!
//! 这个模式来自 upscayl 的 electron/utils/get-resource-paths.ts。

use std::path::PathBuf;

use tauri::{AppHandle, Manager};

/// 引擎可执行文件名。Windows 要带 .exe。
#[cfg(windows)]
pub const ENGINE_EXE: &str = "pagescope-engine.exe";
#[cfg(not(windows))]
pub const ENGINE_EXE: &str = "pagescope-engine";

/// 引擎可执行文件的绝对路径。
///
/// 打包后它在 `Contents/Resources/engine/`（macOS）或安装目录的
/// `resources/engine/`（Windows/Linux）下——由 tauri.conf.json 的
/// `bundle.resources` 把 PyInstaller 的 --onedir 产物整个搬过去。
pub fn engine_path(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .resource_dir()
        .map_err(|e| format!("拿不到 resource_dir: {e}"))?;
    Ok(dir.join("engine").join(ENGINE_EXE))
}

/// 模型和数据目录。
///
/// ⚠️ macOS 上**绝对不能**写进 .app bundle：那会破坏代码签名，而且
///    bundle 是只读的。必须放 app_data_dir：
///        macOS   ~/Library/Application Support/com.pagescope.app/
///        Windows %APPDATA%\com.pagescope.app\
///        Linux   ~/.local/share/com.pagescope.app/
pub fn app_data_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("拿不到 app_data_dir: {e}"))?;
    std::fs::create_dir_all(&dir).map_err(|e| format!("创建数据目录失败: {e}"))?;
    Ok(dir)
}

/// OCR 模型目录。
pub fn model_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app_data_dir(app)?.join("models");
    std::fs::create_dir_all(&dir).map_err(|e| format!("创建模型目录失败: {e}"))?;
    Ok(dir)
}

/// 任务工作目录（页面图、中间产物）。
pub fn workspace_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app_data_dir(app)?.join("workspace");
    std::fs::create_dir_all(&dir).map_err(|e| format!("创建工作目录失败: {e}"))?;
    Ok(dir)
}
