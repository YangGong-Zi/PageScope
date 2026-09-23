// 生产构建下不要弹控制台窗口
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod paths;
mod sidecar;

use tauri::{Manager, RunEvent};

fn main() {
    tauri::Builder::default()
        // 单实例锁：用户重复双击不该起第二个 App，更不该起第二个 Python。
        .plugin(tauri_plugin_single_instance::init(|app, _argv, _cwd| {
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.set_focus();
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(
            tauri_plugin_log::Builder::new()
                .level(log::LevelFilter::Info)
                .build(),
        )
        .manage(sidecar::EngineState::default())
        .invoke_handler(tauri::generate_handler![
            commands::engine::get_api_port,
            commands::engine::engine_info,
            commands::system::app_version,
        ])
        .setup(|app| {
            // dev 模式不 spawn——Python 由 `pnpm py:dev` 单独跑，改代码能热重载。
            // 每次改 Python 都重新打包 sidecar 会疯掉。
            #[cfg(not(debug_assertions))]
            {
                let handle = app.handle().clone();
                std::thread::spawn(move || {
                    if let Err(e) = sidecar::spawn(&handle) {
                        log::error!("引擎启动失败: {e}");
                    }
                });
            }
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("构建 Tauri 应用失败")
        .run(|app, event| match event {
            // ⚠️ 只在真正的退出事件里关引擎。
            //
            // 不要在 WindowEvent::CloseRequested 里关——macOS 上点红叉只是
            // 关窗口，进程还在（Dock 图标还在），用户可能马上再打开。
            // 那时引擎已经被杀了，前端所有请求都会失败。
            //
            // ExitRequested 已经覆盖了 Windows/Linux 关最后一个窗口的场景，
            // 所以不需要额外挂 CloseRequested。
            RunEvent::ExitRequested { .. } => sidecar::shutdown(app),
            // 最后的兜底
            RunEvent::Exit => sidecar::shutdown(app),
            _ => {}
        });
}
