//! 引擎相关命令：前端拿端口用。

use tauri::AppHandle;

use crate::sidecar::{self, EngineInfo};

/// 前端启动时调一次，拿到 Python 的端口。
///
/// dev 模式下 sidecar 不由 Rust 拉起（Python 是 `pnpm py:dev` 单独跑的），
/// 所以这里返回 None，前端会退回固定端口 8000。
#[tauri::command]
pub fn get_api_port(app: AppHandle) -> Option<u16> {
    sidecar::current_info(&app).map(|i| i.port)
}

/// 完整信息（端口 + PID），排查问题时有用。
#[tauri::command]
pub fn engine_info(app: AppHandle) -> Option<EngineInfo> {
    sidecar::current_info(&app)
}
