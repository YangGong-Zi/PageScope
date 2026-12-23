use std::sync::{Arc, Mutex};

use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use tower::ServiceExt;

use pagescope_core::runtime::Runtime;
use pagescope_core::schema::{TaskData, TaskStatus};
use pagescope_server::{create_app, AppState};

static ENV_LOCK: Mutex<()> = Mutex::new(());

fn setup() -> (tempfile::TempDir, Arc<AppState>) {
    let dir = tempfile::tempdir().unwrap();
    std::env::set_var("PAGESCOPE_DATA_DIR", dir.path());
    let runtime = Runtime::new();
    runtime.set_shutdown_token("secret".into());
    (dir, AppState::new(runtime))
}

async fn body_json(resp: axum::response::Response) -> serde_json::Value {
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    serde_json::from_slice(&bytes).unwrap()
}

#[tokio::test]
async fn health_returns_ok() {
    let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let (_dir, state) = setup();
    let app = create_app(state);
    let resp = app
        .oneshot(Request::builder().uri("/health").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let json = body_json(resp).await;
    assert_eq!(json["ok"], true);
    assert_eq!(json["version"], "0.1.0");
    assert_eq!(json["modelLoaded"], false);
}

#[tokio::test]
async fn shutdown_requires_token() {
    let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let (_dir, state) = setup();
    let app = create_app(state);

    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/internal/shutdown")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);

    let resp = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/internal/shutdown")
                .header("x-shutdown-token", "secret")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
}

#[tokio::test]
async fn task_by_path_runs_image_diff_and_persists() {
    let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let (dir, state) = setup();
    let runtime = state.runtime.clone();
    let app = create_app(state);

    let old_path = dir.path().join("old.png");
    let new_path = dir.path().join("new.png");
    let old_img = image::RgbImage::from_pixel(80, 80, image::Rgb([255, 255, 255]));
    old_img.save(&old_path).unwrap();
    let mut new_img = image::RgbImage::from_pixel(80, 80, image::Rgb([255, 255, 255]));
    for y in 20..40 {
        for x in 20..40 {
            new_img.put_pixel(x, y, image::Rgb([0, 0, 0]));
        }
    }
    new_img.save(&new_path).unwrap();

    let body = serde_json::json!({
        "oldPath": old_path.to_string_lossy(),
        "newPath": new_path.to_string_lossy(),
        "dpi": 150,
    });
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/task/by-path")
                .header("content-type", "application/json")
                .body(Body::from(body.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let created = body_json(resp).await;
    let task_id = created["taskId"].as_str().unwrap().to_string();
    assert_eq!(created["data"]["status"], "pending");

    // 等待后台流水线结束
    let mut final_data: Option<TaskData> = None;
    for _ in 0..100 {
        if let Some(data) = runtime.get_task(&task_id) {
            if matches!(data.status, TaskStatus::Success | TaskStatus::Failed) {
                final_data = Some(data);
                break;
            }
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    let data = final_data.expect("pipeline did not finish");
    assert_eq!(data.status, TaskStatus::Success, "error={:?}", data.error);
    let render = data.render_data.expect("no render data");
    assert_eq!(render.summary.replacements, 1);
    assert_eq!(render.old.pages.len(), 1);
    assert_eq!(render.new.pages.len(), 1);
    assert!(render.old.pages[0].image.starts_with(&format!("/images/{task_id}/old/")));

    // 持久化的 task.json 可被读取
    let persisted = dir.path().join("tasks").join(&task_id).join("task.json");
    assert!(persisted.is_file());
    let text = std::fs::read_to_string(&persisted).unwrap();
    let parsed: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(parsed["status"], "success");

    // 页面图片可访问
    let image_url = render.old.pages[0].image.clone();
    let resp = app
        .clone()
        .oneshot(Request::builder().uri(&image_url).body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    assert_eq!(
        resp.headers().get("content-type").unwrap(),
        "image/png"
    );

    // 非法路径被拒绝
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/images/{task_id}/old/..%2Ftask.json"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);

    // 历史记录里有一条
    let resp = app
        .oneshot(Request::builder().uri("/history").body(Body::empty()).unwrap())
        .await
        .unwrap();
    let history_json = body_json(resp).await;
    assert_eq!(history_json["items"].as_array().unwrap().len(), 1);
    assert_eq!(history_json["items"][0]["taskId"], task_id);
}

#[tokio::test]
async fn get_task_falls_back_to_persisted_json() {
    let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let (dir, state) = setup();
    let app = create_app(state);

    let task_id = "abc-123";
    let work = dir.path().join("tasks").join(task_id);
    std::fs::create_dir_all(&work).unwrap();
    std::fs::write(
        work.join("task.json"),
        r#"{"status":"success","progress":1.0,"renderData":null}"#,
    )
    .unwrap();

    let resp = app
        .oneshot(
            Request::builder()
                .uri(format!("/task/{task_id}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let json = body_json(resp).await;
    assert_eq!(json["data"]["status"], "success");
}

#[tokio::test]
async fn clear_history_removes_records_and_cache() {
    let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let (dir, state) = setup();
    let runtime = state.runtime.clone();
    let app = create_app(state);

    runtime.insert_task("a".into(), TaskData::new(TaskStatus::Success));
    let work = dir.path().join("tasks").join("a");
    std::fs::create_dir_all(&work).unwrap();
    std::fs::write(work.join("page.png"), b"x").unwrap();

    let resp = app
        .oneshot(
            Request::builder()
                .method("DELETE")
                .uri("/history")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let json = body_json(resp).await;
    assert_eq!(json["clearedCache"], true);
    assert!(!work.exists());
}
