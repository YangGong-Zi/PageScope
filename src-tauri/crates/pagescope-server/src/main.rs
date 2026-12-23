use std::io::BufRead;

use pagescope_core::runtime::Runtime;
use pagescope_server::{bind, serve_listener, AppState};

fn main() {
    let mut port: u16 = 0;
    let mut model_dir = String::new();
    let mut shutdown_token = String::new();
    let mut watch_parent = false;

    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--port" => {
                port = args.next().and_then(|v| v.parse().ok()).unwrap_or(0);
            }
            "--model-dir" => {
                model_dir = args.next().unwrap_or_default();
            }
            "--shutdown-token" => {
                shutdown_token = args.next().unwrap_or_default();
            }
            "--watch-parent" => {
                watch_parent = true;
            }
            _ => {}
        }
    }

    let runtime = Runtime::new();
    runtime.set_model_dir(model_dir);
    runtime.set_shutdown_token(shutdown_token);
    let state = AppState::new(runtime);

    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("构建 tokio runtime 失败");

    let (listener, actual_port) = rt.block_on(bind(port)).expect("绑定端口失败");

    println!(
        "{}",
        serde_json::json!({
            "type": "ready",
            "port": actual_port,
            "pid": std::process::id(),
        })
    );
    // 必须 flush，否则 Rust 侧会一直等握手
    use std::io::Write;
    let _ = std::io::stdout().flush();

    if watch_parent {
        let state_clone = state.clone();
        std::thread::spawn(move || {
            let stdin = std::io::stdin();
            for line in stdin.lock().lines() {
                if line.is_err() {
                    break;
                }
            }
            state_clone.shutdown.notify_waiters();
        });
    }

    let signal_state = state.clone();
    rt.spawn(async move {
        let _ = tokio::signal::ctrl_c().await;
        signal_state.shutdown.notify_waiters();
    });

    rt.block_on(async {
        let _ = serve_listener(listener, state).await;
    });
}
