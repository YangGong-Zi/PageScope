//! Python 引擎进程的生命周期管理。
//!
//! 只做进程管理，不碰任何业务数据（见 README 的「边界铁律」）。
//!
//! 这个文件处理三个容易翻车的点：
//!   1. 握手超时    —— 引擎起不来时不能无限阻塞
//!   2. 管道堵塞    —— stdout 不抽干，Python 的 print 会阻塞导致整个服务假死
//!   3. 孤儿进程    —— 关闭阶梯 + stdin EOF 自杀，双保险

use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Mutex};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};

use crate::paths;

/// 握手超时。首次启动要加载 Python 运行时，给宽裕一点。
const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(20);
/// 优雅关闭的等待时间，超时就强杀。
const GRACEFUL_TIMEOUT: Duration = Duration::from_secs(3);

#[derive(Debug, Clone, Serialize)]
pub struct EngineInfo {
    pub port: u16,
    pub pid: u32,
}

#[derive(Deserialize)]
struct Handshake {
    #[serde(rename = "type")]
    kind: String,
    port: u16,
    pid: u32,
}

pub struct Engine {
    info: Option<EngineInfo>,
    child: Option<Child>,
    shutdown_token: String,
}

impl Default for Engine {
    fn default() -> Self {
        Self {
            info: None,
            child: None,
            shutdown_token: String::new(),
        }
    }
}

#[derive(Default)]
pub struct EngineState(pub Mutex<Engine>);

/// 正在主动关闭。用于区分「我们关的」和「它自己崩的」。
static SHUTTING_DOWN: AtomicBool = AtomicBool::new(false);

/// 拉起引擎并等待握手。幂等——已经活着就直接返回。
pub fn spawn(app: &AppHandle) -> Result<EngineInfo, String> {
    {
        let state = app.state::<EngineState>();
        let guard = state.0.lock().map_err(|_| "state poisoned")?;
        if let Some(info) = &guard.info {
            return Ok(info.clone());
        }
    }

    let exe = paths::engine_path(app)?;
    if !exe.is_file() {
        return Err(format!(
            "引擎不存在：{}\n请先运行 `pnpm py:build` 生成 sidecar 产物。",
            exe.display()
        ));
    }

    let model_dir = paths::model_dir(app)?;
    let data_dir = paths::app_data_dir(app)?;
    let token = uuid::Uuid::new_v4().to_string();

    let mut cmd = Command::new(&exe);
    cmd.arg("--port").arg("0")
        .arg("--model-dir").arg(&model_dir)
        .arg("--shutdown-token").arg(&token)
        // 让 Python 知道自己是 sidecar，启用 stdin EOF 自杀
        .arg("--watch-parent")
        .env("PAGESCOPE_DATA_DIR", &data_dir)
        .stdin(Stdio::piped()) // ⚠️ 必须保持打开，Python 靠它感知父进程死亡
        .stdout(Stdio::piped()) // 握手走这里
        .stderr(Stdio::piped());

    // Windows：GUI 应用 spawn 控制台程序会弹黑框
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let mut child = cmd.spawn().map_err(|e| format!("启动引擎失败: {e}"))?;
    let stdout = child.stdout.take().ok_or("拿不到 stdout")?;
    let stderr = child.stderr.take().ok_or("拿不到 stderr")?;

    // ---- 握手：用一个线程读首行，主线程带超时等待 ----
    let (tx, rx) = mpsc::channel::<String>();
    // ⚠️ 线程要求 'static，所以必须先 clone 出一份 AppHandle 的所有权，
    //    不能把外面借来的 &AppHandle 借进线程里。
    let handle = app.clone();
    let mut reader = BufReader::new(stdout);
    std::thread::spawn(move || {
        let mut line = String::new();
        if reader.read_line(&mut line).is_ok() && !line.is_empty() {
            let _ = tx.send(line);
        }
        // ⚠️ 握手之后必须继续抽干 stdout。
        //    管道缓冲区（通常 64KB）写满后，Python 的 print 会直接阻塞，
        //    整个服务假死——这个 bug 极难排查。
        for l in reader.lines().map_while(Result::ok) {
            log::debug!("[engine] {l}");
        }
        // EOF = 进程退出了
        if !SHUTTING_DOWN.load(Ordering::SeqCst) {
            log::error!("引擎意外退出");
            let _ = handle.emit("engine-exited", ());
        }
    });

    // stderr 同理，不抽干会阻塞
    std::thread::spawn(move || {
        for l in BufReader::new(stderr).lines().map_while(Result::ok) {
            log::warn!("[engine:err] {l}");
        }
    });

    let line = match rx.recv_timeout(HANDSHAKE_TIMEOUT) {
        Ok(l) => l,
        Err(_) => {
            let _ = child.kill();
            return Err(format!("引擎启动超时（{}s）", HANDSHAKE_TIMEOUT.as_secs()));
        }
    };

    let hs: Handshake = serde_json::from_str(line.trim())
        .map_err(|e| format!("握手数据解析失败: {e}\n原始内容: {line:?}"))?;
    if hs.kind != "ready" {
        let _ = child.kill();
        return Err(format!("引擎未就绪，收到: {}", hs.kind));
    }

    let info = EngineInfo {
        port: hs.port,
        pid: hs.pid,
    };
    log::info!("引擎就绪 port={} pid={}", info.port, info.pid);

    let state = app.state::<EngineState>();
    let mut guard = state.0.lock().map_err(|_| "state poisoned")?;
    guard.info = Some(info.clone());
    guard.child = Some(child);
    guard.shutdown_token = token;
    drop(guard);

    // 通知所有窗口：引擎已就绪。前端可能比 sidecar 启动得早，
    // 只靠启动时调一次 engine_info 会拿到 None，然后状态永远卡在「连接中」。
    let _ = app.emit("engine-ready", info.clone());

    Ok(info)
}

/// 读当前端口。前端启动时调一次。
pub fn current_info(app: &AppHandle) -> Option<EngineInfo> {
    let state = app.state::<EngineState>();
    let guard = state.0.lock().ok()?;
    guard.info.clone()
}

/// 关闭阶梯。每一层都**无条件**执行，不放在 else 分支里——
/// 一旦前面的判断出错，端口就永久泄漏了。
pub fn shutdown(app: &AppHandle) {
    SHUTTING_DOWN.store(true, Ordering::SeqCst);

    let state = app.state::<EngineState>();
    let (port, token, mut child) = {
        let Ok(mut g) = state.0.lock() else { return };
        let port = g.info.as_ref().map(|i| i.port);
        let token = g.shutdown_token.clone();
        (port, token, g.child.take())
    };

    // ---- 第 1 层：优雅关闭 ----
    // 用裸 TCP 发 HTTP 请求，省掉一个 reqwest 依赖（只为发这一次请求不值得）。
    if let Some(p) = port {
        graceful_shutdown_request(p, &token);
    }

    // ---- 第 2 层：等它自己退 ----
    if let Some(c) = child.as_mut() {
        let deadline = std::time::Instant::now() + GRACEFUL_TIMEOUT;
        while std::time::Instant::now() < deadline {
            match c.try_wait() {
                Ok(Some(_)) => {
                    log::info!("引擎已优雅退出");
                    return;
                }
                Ok(None) => std::thread::sleep(Duration::from_millis(100)),
                Err(_) => break,
            }
        }
    }

    // ---- 第 3 层：强杀 + 第 4 层：进程树 ----
    // 进程树这层是为 OCR 准备的：如果 Python 侧用了 ProcessPoolExecutor，
    // 那些 worker 是孙子进程，只杀父进程会留下它们继续占着端口。
    if let Some(mut c) = child {
        let pid = c.id();
        let _ = c.kill();
        let _ = c.wait();
        kill_process_tree(pid);
    }

    // ---- 第 5 层：端口兜底 ----
    // 前四层正常情况下已经够了，这层是为了兜住「连 child 都没拿到」
    // 这种极端情况（比如上一轮启动失败留下的残骸）。
    if let Some(p) = port {
        kill_by_port(p);
    }

    if let Ok(mut g) = state.0.lock() {
        g.info = None;
    }
    log::info!("引擎已关闭");
}

/// 发一个带令牌的关闭请求。写完就走，不等响应——
/// 反正后面有强杀兜底，等响应只会拖慢退出。
fn graceful_shutdown_request(port: u16, token: &str) {
    use std::io::Write;
    use std::net::{SocketAddr, TcpStream};

    let addr: SocketAddr = match format!("127.0.0.1:{port}").parse() {
        Ok(a) => a,
        Err(_) => return,
    };
    let Ok(mut s) = TcpStream::connect_timeout(&addr, Duration::from_millis(500)) else {
        return;
    };
    let _ = s.set_write_timeout(Some(Duration::from_millis(500)));
    let req = format!(
        "POST /internal/shutdown HTTP/1.1\r\n\
         Host: 127.0.0.1\r\n\
         X-Shutdown-Token: {token}\r\n\
         Content-Length: 0\r\n\
         Connection: close\r\n\r\n"
    );
    let _ = s.write_all(req.as_bytes());
    let _ = s.flush();
}

#[cfg(unix)]
fn kill_process_tree(pid: u32) {
    let _ = Command::new("pkill")
        .args(["-9", "-P", &pid.to_string()])
        .output();
}

#[cfg(windows)]
fn kill_process_tree(pid: u32) {
    let _ = Command::new("taskkill")
        .args(["/F", "/T", "/PID", &pid.to_string()])
        .output();
}

#[cfg(unix)]
fn kill_by_port(port: u16) {
    let _ = Command::new("sh")
        .args(["-c", &format!("lsof -ti :{port} | xargs -r kill -9")])
        .output();
}

#[cfg(windows)]
fn kill_by_port(port: u16) {
    // netstat -ano 找 LISTENING 的 PID 再 taskkill
    let out = Command::new("netstat").args(["-ano", "-p", "TCP"]).output();
    let Ok(out) = out else { return };
    let text = String::from_utf8_lossy(&out.stdout);
    let needle = format!(":{port} ");
    for line in text.lines() {
        if line.contains(&needle) && line.contains("LISTENING") {
            if let Some(pid) = line.split_whitespace().last() {
                let _ = Command::new("taskkill")
                    .args(["/F", "/PID", pid])
                    .output();
            }
        }
    }
}
