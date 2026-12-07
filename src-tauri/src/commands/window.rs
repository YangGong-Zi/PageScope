//! 窗口管理命令。

use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

const SETTINGS_LABEL: &str = "settings";
const MAIN_LABEL: &str = "main";

/// 从设置窗口加载历史记录后，把主窗口带到前台。
#[tauri::command]
pub fn focus_main_window(app: AppHandle) -> Result<(), String> {
    let Some(window) = app.get_webview_window(MAIN_LABEL) else {
        return Ok(());
    };
    let _ = window.unminimize();
    let _ = window.show();
    window.set_focus().map_err(|e| e.to_string())
}

/// 打开设置窗口；已存在时聚焦，避免重复创建。
///
/// ⚠️ 必须是 async command。Tauri 文档明确说明：Windows 上在同步命令里调用
/// `WebviewWindowBuilder::build()` 会死锁，表现为新窗口白屏且整个应用卡住。
/// 改成 async 后由 Tauri 的异步运行时处理窗口创建。
#[tauri::command]
pub async fn open_settings_window(app: AppHandle, title: String) -> Result<(), String> {
    if let Some(window) = app.get_webview_window(SETTINGS_LABEL) {
        // 窗口已存在时也要对齐标题：主窗口可能在上次打开之后切过语言。
        let _ = window.set_title(&title);
        let _ = window.unminimize();
        let _ = window.show();
        return window.set_focus().map_err(|e| e.to_string());
    }

    let window = WebviewWindowBuilder::new(&app, SETTINGS_LABEL, WebviewUrl::App("index.html".into()))
        .title(title)
        .inner_size(760.0, 640.0)
        .min_inner_size(520.0, 420.0)
        .resizable(true)
        .center()
        .build()
        .map_err(|e| e.to_string())?;

    window.set_focus().map_err(|e| e.to_string())
}
