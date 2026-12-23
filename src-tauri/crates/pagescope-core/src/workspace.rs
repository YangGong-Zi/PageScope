//! 任务工作目录。
//!
//! 由 Tauri 传入 `PAGESCOPE_DATA_DIR`；独立部署时退回系统临时目录。

use std::path::PathBuf;

use crate::error::{EngineError, Result};

pub fn data_dir() -> PathBuf {
    let raw = std::env::var("PAGESCOPE_DATA_DIR").unwrap_or_default();
    let base = if raw.is_empty() {
        std::env::temp_dir().join("pagescope")
    } else {
        PathBuf::from(raw)
    };
    let _ = std::fs::create_dir_all(&base);
    base
}

/// 单个任务的工作目录。
///
/// task_id 来自 URL，只接受十六进制字符和连字符，避免路径穿越。
pub fn task_dir(task_id: &str, create: bool) -> Result<PathBuf> {
    let valid = !task_id.is_empty()
        && task_id
            .chars()
            .all(|c| c.is_ascii_hexdigit() || c == '-');
    if !valid {
        return Err(EngineError::InvalidTaskId(task_id.to_string()));
    }
    let dir = data_dir().join("tasks").join(task_id);
    if create {
        std::fs::create_dir_all(&dir)?;
    }
    Ok(dir)
}
