//! PageScope HTTP 引擎 —— 与旧 FastAPI 接口保持契约兼容。

use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;

use axum::extract::{Multipart, Path as AxumPath, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use serde_json::json;
use tokio::io::AsyncWriteExt;
use tokio::net::TcpListener;
use tokio::sync::Notify;
use uuid::Uuid;

use pagescope_core::history;
use pagescope_core::parser::image::IMAGE_SUFFIXES;
use pagescope_core::parser::DEFAULT_DPI;
use pagescope_core::pipeline::run_pipeline;
use pagescope_core::runtime::Runtime;
use pagescope_core::schema::{
    ClearHistoryResponse, CreateTaskByPathRequest, DeleteHistoryResponse, HealthResponse,
    HistoryResponse, TaskData, TaskResponse, TaskStatus,
};
use pagescope_core::workspace::task_dir;
use tower_http::cors::{AllowHeaders, AllowMethods, AllowOrigin, CorsLayer};

pub const VERSION: &str = "0.1.0";

#[derive(Clone)]
pub struct AppState {
    pub runtime: Runtime,
    pub shutdown: Arc<Notify>,
}

impl AppState {
    pub fn new(runtime: Runtime) -> Arc<Self> {
        Arc::new(Self {
            runtime,
            shutdown: Arc::new(Notify::new()),
        })
    }
}

#[derive(Debug)]
pub struct ApiError {
    pub status: StatusCode,
    pub detail: String,
}

impl ApiError {
    fn bad_request(detail: impl Into<String>) -> Self {
        Self { status: StatusCode::BAD_REQUEST, detail: detail.into() }
    }
    fn not_found(detail: impl Into<String>) -> Self {
        Self { status: StatusCode::NOT_FOUND, detail: detail.into() }
    }
    fn forbidden(detail: impl Into<String>) -> Self {
        Self { status: StatusCode::FORBIDDEN, detail: detail.into() }
    }
    fn internal(detail: impl Into<String>) -> Self {
        Self { status: StatusCode::INTERNAL_SERVER_ERROR, detail: detail.into() }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.status, Json(json!({ "detail": self.detail }))).into_response()
    }
}

pub fn create_app(state: Arc<AppState>) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(AllowOrigin::list([
            HeaderValue::from_static("tauri://localhost"),
            HeaderValue::from_static("http://tauri.localhost"),
            HeaderValue::from_static("http://localhost:5173"),
            HeaderValue::from_static("http://127.0.0.1:5173"),
        ]))
        .allow_credentials(true)
        .allow_methods(AllowMethods::mirror_request())
        .allow_headers(AllowHeaders::mirror_request());

    Router::new()
        .route("/health", get(health))
        .route("/internal/shutdown", post(shutdown))
        .route("/task/by-path", post(create_task_by_path))
        .route("/task", post(create_task))
        .route("/task/{task_id}", get(get_task))
        .route("/history", get(get_history).delete(clear_history))
        .route("/history/{task_id}", delete(delete_history_entry))
        .route("/images/{task_id}/{side}/{name}", get(get_image))
        .layer(cors)
        .with_state(state)
}

async fn health(State(state): State<Arc<AppState>>) -> Json<HealthResponse> {
    let _ = state;
    Json(HealthResponse {
        ok: true,
        version: VERSION.to_string(),
        model_loaded: pagescope_ocr::is_loaded(),
    })
}

async fn shutdown(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, ApiError> {
    let expected = state.runtime.shutdown_token();
    let provided = headers
        .get("x-shutdown-token")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    if !expected.is_empty() && provided != expected {
        return Err(ApiError::forbidden("invalid shutdown token"));
    }
    state.shutdown.notify_waiters();
    Ok(Json(json!({ "ok": true })))
}

async fn create_task_by_path(
    State(state): State<Arc<AppState>>,
    Json(body): Json<CreateTaskByPathRequest>,
) -> Result<Json<TaskResponse>, ApiError> {
    let old_path = expand_home(&body.old_path);
    let new_path = expand_home(&body.new_path);
    for (p, label) in [(&old_path, "旧版"), (&new_path, "新版")] {
        if !p.is_file() {
            return Err(ApiError::bad_request(format!(
                "{label}文件不存在：{}",
                p.display()
            )));
        }
    }

    let task_id = Uuid::new_v4().to_string();
    state
        .runtime
        .insert_task(task_id.clone(), TaskData::new(TaskStatus::Pending));
    let data = state
        .runtime
        .get_task(&task_id)
        .ok_or_else(|| ApiError::internal("task disappeared"))?;

    spawn_pipeline(&state, task_id.clone(), old_path, new_path, body.dpi);
    Ok(Json(TaskResponse { task_id, data }))
}

async fn create_task(
    State(state): State<Arc<AppState>>,
    mut multipart: Multipart,
) -> Result<Json<TaskResponse>, ApiError> {
    let task_id = Uuid::new_v4().to_string();
    let work = task_dir(&task_id, true).map_err(|e| ApiError::bad_request(e.to_string()))?;
    let mut old_path: Option<PathBuf> = None;
    let mut new_path: Option<PathBuf> = None;
    let mut dpi = DEFAULT_DPI;

    while let Some(mut field) = multipart
        .next_field()
        .await
        .map_err(|e| ApiError::bad_request(format!("multipart 解析失败：{e}")))?
    {
        let name = field.name().unwrap_or("").to_string();
        match name.as_str() {
            "old" | "new" => {
                let suffix = safe_suffix(field.file_name());
                let dest = work.join(format!("{name}{suffix}"));
                let mut file = tokio::fs::File::create(&dest)
                    .await
                    .map_err(|e| ApiError::internal(e.to_string()))?;
                while let Some(chunk) = field
                    .chunk()
                    .await
                    .map_err(|e| ApiError::bad_request(format!("上传读取失败：{e}")))?
                {
                    file.write_all(&chunk)
                        .await
                        .map_err(|e| ApiError::internal(e.to_string()))?;
                }
                file.flush().await.map_err(|e| ApiError::internal(e.to_string()))?;
                if name == "old" {
                    old_path = Some(dest);
                } else {
                    new_path = Some(dest);
                }
            }
            "dpi" => {
                let text = field.text().await.unwrap_or_default();
                if let Ok(v) = text.parse::<u32>() {
                    if v > 0 {
                        dpi = v;
                    }
                }
            }
            _ => {}
        }
    }

    let (Some(old_path), Some(new_path)) = (old_path, new_path) else {
        return Err(ApiError::bad_request("缺少上传文件 old / new"));
    };

    state
        .runtime
        .insert_task(task_id.clone(), TaskData::new(TaskStatus::Pending));
    let data = state
        .runtime
        .get_task(&task_id)
        .ok_or_else(|| ApiError::internal("task disappeared"))?;

    spawn_pipeline(&state, task_id.clone(), old_path, new_path, dpi);
    Ok(Json(TaskResponse { task_id, data }))
}

fn spawn_pipeline(state: &Arc<AppState>, task_id: String, old_path: PathBuf, new_path: PathBuf, dpi: u32) {
    let runtime = state.runtime.clone();
    tokio::task::spawn_blocking(move || {
        run_pipeline(&runtime, &task_id, &old_path, &new_path, dpi);
    });
}

async fn get_task(
    State(state): State<Arc<AppState>>,
    AxumPath(task_id): AxumPath<String>,
) -> Result<Json<TaskResponse>, ApiError> {
    if let Some(data) = state.runtime.get_task(&task_id) {
        return Ok(Json(TaskResponse { task_id, data }));
    }
    if let Some(data) = load_persisted(&task_id) {
        return Ok(Json(TaskResponse { task_id, data }));
    }
    Err(ApiError::not_found("task not found"))
}

fn load_persisted(task_id: &str) -> Option<TaskData> {
    let dir = task_dir(task_id, false).ok()?;
    let path = dir.join("task.json");
    if !path.is_file() {
        return None;
    }
    let text = std::fs::read_to_string(path).ok()?;
    serde_json::from_str::<TaskData>(&text).ok()
}

async fn get_history(State(_state): State<Arc<AppState>>) -> Json<HistoryResponse> {
    let items = history::list_entries();
    let (_, cache_bytes) = history::cache_stats();
    Json(HistoryResponse { items, cache_bytes })
}

async fn delete_history_entry(
    State(state): State<Arc<AppState>>,
    AxumPath(task_id): AxumPath<String>,
) -> Json<DeleteHistoryResponse> {
    let removed = history::remove_record(&task_id);
    let cleared_cache = history::clear_task_cache(&task_id, &state.runtime);
    Json(DeleteHistoryResponse { removed, cleared_cache })
}

async fn clear_history(State(state): State<Arc<AppState>>) -> Json<ClearHistoryResponse> {
    let removed = history::clear_records();
    let cleared_cache = history::clear_cache(&state.runtime);
    Json(ClearHistoryResponse { removed, cleared_cache })
}

async fn get_image(
    State(_state): State<Arc<AppState>>,
    AxumPath((task_id, side, name)): AxumPath<(String, String, String)>,
) -> Result<Response, ApiError> {
    if side != "old" && side != "new" {
        return Err(ApiError::bad_request("invalid side"));
    }
    if name.contains('/') || name.contains('\\') || name.contains("..") {
        return Err(ApiError::bad_request("invalid name"));
    }
    let base = task_dir(&task_id, false).map_err(|e| ApiError::bad_request(e.to_string()))?;
    let base_canon = tokio::fs::canonicalize(&base)
        .await
        .map_err(|_| ApiError::not_found("not found"))?;
    let path = base.join(&side).join(&name);
    let path = tokio::fs::canonicalize(&path)
        .await
        .map_err(|_| ApiError::not_found("not found"))?;
    if !path.starts_with(&base_canon) {
        return Err(ApiError::forbidden("forbidden"));
    }
    if !path.is_file() {
        return Err(ApiError::not_found("not found"));
    }
    let suffix = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| format!(".{}", e.to_lowercase()))
        .unwrap_or_default();
    if !matches!(suffix.as_str(), ".png" | ".jpg" | ".jpeg" | ".webp") {
        return Err(ApiError::not_found("not found"));
    }
    let bytes = tokio::fs::read(&path)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;
    let mime = match suffix.as_str() {
        ".jpg" | ".jpeg" => "image/jpeg",
        ".webp" => "image/webp",
        _ => "image/png",
    };
    Ok(([(header::CONTENT_TYPE, mime)], bytes).into_response())
}

fn safe_suffix(filename: Option<&str>) -> &'static str {
    let suffix = filename
        .and_then(|f| std::path::Path::new(f).extension())
        .and_then(|e| e.to_str())
        .map(|e| format!(".{}", e.to_lowercase()))
        .unwrap_or_default();
    if suffix == ".pdf" {
        ".pdf"
    } else if IMAGE_SUFFIXES.contains(&suffix.as_str()) {
        // 返回静态字符串
        match suffix.as_str() {
            ".png" => ".png",
            ".jpg" => ".jpg",
            ".jpeg" => ".jpeg",
            ".tif" => ".tif",
            ".tiff" => ".tiff",
            _ => ".pdf",
        }
    } else {
        ".pdf"
    }
}

fn expand_home(raw: &str) -> PathBuf {
    if raw == "~" || raw.starts_with("~/") {
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(home).join(raw.trim_start_matches("~/"));
        }
    }
    PathBuf::from(raw)
}

/// 绑定 127.0.0.1 并返回实际监听端口。
pub async fn bind(port: u16) -> std::io::Result<(TcpListener, u16)> {
    let listener = TcpListener::bind(("127.0.0.1", port)).await?;
    let actual = listener.local_addr()?.port();
    Ok((listener, actual))
}

/// 在已绑定的 listener 上启动服务，直到 `/internal/shutdown` 触发。
pub async fn serve_listener(listener: TcpListener, state: Arc<AppState>) -> std::io::Result<()> {
    let shutdown = state.shutdown.clone();
    let app = create_app(state);
    axum::serve(listener, app)
        .with_graceful_shutdown(async move {
            shutdown.notified().await;
        })
        .await
}

pub async fn serve(addr: SocketAddr, state: Arc<AppState>) -> std::io::Result<()> {
    let listener = TcpListener::bind(addr).await?;
    serve_listener(listener, state).await
}
