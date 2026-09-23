//! 系统信息命令。

use tauri::AppHandle;

#[tauri::command]
pub fn app_version(app: AppHandle) -> String {
    app.package_info().version.to_string()
}
