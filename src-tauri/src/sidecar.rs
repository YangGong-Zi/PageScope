//! 引擎进程管理。
//!
//! 新架构下引擎是进程内的 Rust axum 服务，不再拉起 Python sidecar：
//!   - 桌面端：Tauri setup 时在进程内启动，随机端口
//!   - 开发态：`pnpm engine:dev` 单独跑 `pagescope-server --port 8000`
//!
//! 前端仍然通过 HTTP 与引擎通信，所以 `EngineInfo` 的结构保持不变。

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use pagescope_core::runtime::Runtime;
use pagescope_server::AppState;

use crate::paths;

#[derive(Debug, Clone, Serialize)]
pub struct EngineInfo {
    pub port: u16,
    pub pid: u32,
}

pub struct Engine {
    info: Option<EngineInfo>,
    state: Option<Arc<AppState>>,
}

impl Default for Engine {
    fn default() -> Self {
        Self {
            info: None,
            state: None,
        }
    }
}

#[derive(Default)]
pub struct EngineState(pub Mutex<Engine>);

static SHUTTING_DOWN: AtomicBool = AtomicBool::new(false);

/// 启动进程内引擎（幂等）。
#[allow(dead_code)]
pub fn spawn(app: &AppHandle) -> Result<EngineInfo, String> {
    {
        let state = app.state::<EngineState>();
        let guard = state.0.lock().map_err(|_| "state poisoned")?;
        if let Some(info) = &guard.info {
            return Ok(info.clone());
        }
    }

    let data_dir = paths::app_data_dir(app)?;
    let model_dir = paths::model_dir(app)?;
    std::env::set_var("PAGESCOPE_DATA_DIR", &data_dir);
    if let Some(pdfium) = paths::pdfium_path(app) {
        std::env::set_var("PAGESCOPE_PDFIUM_PATH", pdfium);
    }

    let token = uuid::Uuid::new_v4().to_string();
    let runtime = Runtime::new();
    runtime.set_model_dir(model_dir.to_string_lossy().into_owned());
    runtime.set_shutdown_token(token.clone());
    let server_state = AppState::new(runtime);

    let (listener, port) = tauri::async_runtime::block_on(pagescope_server::bind(0))
        .map_err(|e| format!("绑定引擎端口失败: {e}"))?;

    let serve_state = server_state.clone();
    tauri::async_runtime::spawn(async move {
        if let Err(e) = pagescope_server::serve_listener(listener, serve_state).await {
            log::error!("内嵌引擎退出: {e}");
        }
    });

    let info = EngineInfo {
        port,
        pid: std::process::id(),
    };
    log::info!("内嵌 Rust 引擎就绪 port={}", info.port);

    let state = app.state::<EngineState>();
    let mut guard = state.0.lock().map_err(|_| "state poisoned")?;
    guard.info = Some(info.clone());
    guard.state = Some(server_state);
    drop(guard);

    let _ = app.emit("engine-ready", info.clone());
    Ok(info)
}

pub fn current_info(app: &AppHandle) -> Option<EngineInfo> {
    let state = app.state::<EngineState>();
    let guard = state.0.lock().ok()?;
    guard.info.clone()
}

/// 关闭引擎：通知 axum graceful shutdown。
pub fn shutdown(app: &AppHandle) {
    SHUTTING_DOWN.store(true, Ordering::SeqCst);

    let state = app.state::<EngineState>();
    let server_state = {
        let Ok(mut g) = state.0.lock() else { return };
        g.info = None;
        g.state.take()
    };

    if let Some(server_state) = server_state {
        server_state.shutdown.notify_waiters();
        // 给正在退出的请求/任务一点收尾时间
        std::thread::sleep(Duration::from_millis(50));
    }
    log::info!("内嵌 Rust 引擎已关闭");
}
