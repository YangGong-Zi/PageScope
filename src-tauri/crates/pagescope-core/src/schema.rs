//! API 契约 —— 与 `server/app/schema.py` 保持 JSON 兼容。
//!
//! 对外 JSON 使用 camelCase（前端习惯）；历史文件 `history.json` 使用
//! snake_case（兼容旧 Python 版本写入的数据，见 `history.rs`）。

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DiffType {
    Added,
    Removed,
    Modified,
    Reference,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TaskStatus {
    Pending,
    Processing,
    Success,
    Failed,
}

impl TaskStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            TaskStatus::Pending => "pending",
            TaskStatus::Processing => "processing",
            TaskStatus::Success => "success",
            TaskStatus::Failed => "failed",
        }
    }
}

/// 相对页面图片的像素坐标，原点左上。
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
pub struct BoundingBox {
    pub left: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiffRegion {
    pub page: u32,
    pub text: String,
    pub bbox: BoundingBox,
    pub diff_type: DiffType,
    pub pair_id: String,
    #[serde(default)]
    pub conf: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DocumentPage {
    pub page: u32,
    pub image: String,
    pub width: u32,
    pub height: u32,
    #[serde(default)]
    pub diffs: Vec<DiffRegion>,
    #[serde(default)]
    pub total_bbox_count: usize,
    #[serde(default)]
    pub uuid: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DocumentDiffData {
    pub name: String,
    #[serde(default)]
    pub pages: Vec<DocumentPage>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiffSummary {
    #[serde(default)]
    pub total_diffs: usize,
    #[serde(default)]
    pub additions: usize,
    #[serde(default)]
    pub deletions: usize,
    #[serde(default)]
    pub replacements: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiffDocFieldBO {
    pub old: DocumentDiffData,
    pub new: DocumentDiffData,
    pub summary: DiffSummary,
}

/// 历史记录对外结构（API 使用 camelCase）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryEntry {
    pub task_id: String,
    #[serde(default)]
    pub cache_path: String,
    pub old_path: String,
    pub new_path: String,
    pub old_name: String,
    pub new_name: String,
    pub kind: String,
    pub status: TaskStatus,
    pub created_at: String,
    #[serde(default)]
    pub page_count_old: usize,
    #[serde(default)]
    pub page_count_new: usize,
    #[serde(default)]
    pub summary: DiffSummary,
    #[serde(default)]
    pub error: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryResponse {
    #[serde(default)]
    pub items: Vec<HistoryEntry>,
    #[serde(default)]
    pub cache_bytes: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClearHistoryResponse {
    #[serde(default)]
    pub removed: usize,
    #[serde(default)]
    pub cleared_cache: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteHistoryResponse {
    #[serde(default)]
    pub removed: bool,
    #[serde(default)]
    pub cleared_cache: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateTaskByPathRequest {
    #[serde(alias = "old_path")]
    pub old_path: String,
    #[serde(alias = "new_path")]
    pub new_path: String,
    #[serde(default = "default_dpi")]
    pub dpi: u32,
}

fn default_dpi() -> u32 {
    150
}

impl Default for CreateTaskByPathRequest {
    fn default() -> Self {
        Self {
            old_path: String::new(),
            new_path: String::new(),
            dpi: default_dpi(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskData {
    pub status: TaskStatus,
    #[serde(default)]
    pub render_data: Option<DiffDocFieldBO>,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub progress: f64,
}

impl TaskData {
    pub fn new(status: TaskStatus) -> Self {
        Self {
            status,
            render_data: None,
            error: None,
            progress: 0.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskResponse {
    pub task_id: String,
    pub data: TaskData,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HealthResponse {
    pub ok: bool,
    pub version: String,
    #[serde(default)]
    pub model_loaded: bool,
}
