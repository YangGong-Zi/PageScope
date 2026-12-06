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
#[tauri::command]
pub fn open_settings_window(app: AppHandle, title: String) -> Result<(), String> {
    if let Some(window) = app.get_webview_window(SETTINGS_LABEL) {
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
