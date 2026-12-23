//! 比对历史与任务缓存。
//!
//! `history.json` 使用 snake_case，保持与旧 Python 版本写入的数据兼容；
//! API 返回的 `HistoryEntry` 使用 camelCase。

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use crate::runtime::Runtime;
use crate::schema::{DiffSummary, HistoryEntry, TaskStatus};
use crate::workspace::{data_dir, task_dir};

pub const HISTORY_FILENAME: &str = "history.json";
pub const MAX_ENTRIES: usize = 200;

static LOCK: Mutex<()> = Mutex::new(());

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct SummaryRecord {
    #[serde(default)]
    total_diffs: usize,
    #[serde(default)]
    additions: usize,
    #[serde(default)]
    deletions: usize,
    #[serde(default)]
    replacements: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct HistoryRecord {
    task_id: String,
    #[serde(default)]
    old_path: String,
    #[serde(default)]
    new_path: String,
    #[serde(default)]
    old_name: String,
    #[serde(default)]
    new_name: String,
    #[serde(default)]
    kind: String,
    status: TaskStatus,
    #[serde(default)]
    created_at: String,
    #[serde(default)]
    page_count_old: usize,
    #[serde(default)]
    page_count_new: usize,
    #[serde(default)]
    summary: SummaryRecord,
    #[serde(default)]
    error: Option<String>,
}

impl HistoryRecord {
    fn to_entry(&self, cache_path: String) -> HistoryEntry {
        HistoryEntry {
            task_id: self.task_id.clone(),
            cache_path,
            old_path: self.old_path.clone(),
            new_path: self.new_path.clone(),
            old_name: self.old_name.clone(),
            new_name: self.new_name.clone(),
            kind: self.kind.clone(),
            status: self.status,
            created_at: self.created_at.clone(),
            page_count_old: self.page_count_old,
            page_count_new: self.page_count_new,
            summary: DiffSummary {
                total_diffs: self.summary.total_diffs,
                additions: self.summary.additions,
                deletions: self.summary.deletions,
                replacements: self.summary.replacements,
            },
            error: self.error.clone(),
        }
    }
}

fn history_path() -> PathBuf {
    data_dir().join(HISTORY_FILENAME)
}

pub fn cache_path(task_id: &str) -> String {
    match task_dir(task_id, false) {
        Ok(p) => p.to_string_lossy().into_owned(),
        Err(_) => String::new(),
    }
}

fn read_items() -> Vec<HistoryRecord> {
    let path = history_path();
    if !path.is_file() {
        return Vec::new();
    }
    let Ok(text) = fs::read_to_string(&path) else {
        return Vec::new();
    };
    let Ok(raw) = serde_json::from_str::<serde_json::Value>(&text) else {
        return Vec::new();
    };
    let items = match raw {
        serde_json::Value::Object(mut obj) => obj
            .remove("items")
            .unwrap_or(serde_json::Value::Array(Vec::new())),
        other => other,
    };
    let serde_json::Value::Array(arr) = items else {
        return Vec::new();
    };
    arr.into_iter()
        .filter_map(|v| serde_json::from_value::<HistoryRecord>(v).ok())
        .collect()
}

fn write_items(items: &[HistoryRecord]) -> Result<(), String> {
    let path = history_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let tmp = path.with_file_name(format!(".{}.tmp", HISTORY_FILENAME));
    let text = serde_json::to_string_pretty(items).map_err(|e| e.to_string())?;
    fs::write(&tmp, text).map_err(|e| e.to_string())?;
    fs::rename(&tmp, &path).map_err(|e| e.to_string())?;
    Ok(())
}

fn record(entry: HistoryRecord) -> Result<(), String> {
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut items: Vec<HistoryRecord> = read_items()
        .into_iter()
        .filter(|item| item.task_id != entry.task_id)
        .collect();
    items.insert(0, entry);
    items.truncate(MAX_ENTRIES);
    write_items(&items)
}

pub fn list_entries() -> Vec<HistoryEntry> {
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    read_items()
        .into_iter()
        .map(|record| {
            let cp = cache_path(&record.task_id);
            record.to_entry(cp)
        })
        .collect()
}

#[allow(clippy::too_many_arguments)]
pub fn record_comparison(
    task_id: &str,
    old_path: &Path,
    new_path: &Path,
    kind: &str,
    status: TaskStatus,
    page_count_old: usize,
    page_count_new: usize,
    summary: DiffSummary,
    error: Option<String>,
) {
    let entry = HistoryRecord {
        task_id: task_id.to_string(),
        old_path: old_path.to_string_lossy().into_owned(),
        new_path: new_path.to_string_lossy().into_owned(),
        old_name: old_path
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default(),
        new_name: new_path
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default(),
        kind: kind.to_string(),
        status,
        created_at: chrono::Utc::now().format("%Y-%m-%dT%H:%M:%S+00:00").to_string(),
        page_count_old,
        page_count_new,
        summary: SummaryRecord {
            total_diffs: summary.total_diffs,
            additions: summary.additions,
            deletions: summary.deletions,
            replacements: summary.replacements,
        },
        error,
    };
    if let Err(exc) = record(entry) {
        eprintln!("⚠️  写入比对历史失败：{exc}");
    }
}

pub fn clear_records() -> usize {
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let removed = read_items().len();
    let _ = write_items(&[]);
    removed
}

pub fn remove_record(task_id: &str) -> bool {
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let items = read_items();
    let original_len = items.len();
    let kept: Vec<HistoryRecord> = items
        .into_iter()
        .filter(|item| item.task_id != task_id)
        .collect();
    if kept.len() == original_len {
        return false;
    }
    let _ = write_items(&kept);
    true
}

pub fn cache_stats() -> (usize, u64) {
    fn walk(dir: &Path, count: &mut usize, size: &mut u64) {
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(&path, count, size);
            } else if path.is_file() {
                *count += 1;
                if let Ok(meta) = path.metadata() {
                    *size += meta.len();
                }
            }
        }
    }
    let root = data_dir().join("tasks");
    let mut count = 0;
    let mut size = 0;
    if root.is_dir() {
        walk(&root, &mut count, &mut size);
    }
    (count, size)
}

pub fn clear_cache(runtime: &Runtime) -> bool {
    let active = runtime.active_task_ids();
    let root = data_dir().join("tasks");
    let mut removed = false;

    if root.is_dir() {
        if let Ok(entries) = fs::read_dir(&root) {
            for entry in entries.flatten() {
                let path = entry.path();
                let name = entry.file_name().to_string_lossy().into_owned();
                if active.contains(&name) {
                    continue;
                }
                removed = true;
                if path.is_dir() {
                    let _ = fs::remove_dir_all(&path);
                } else {
                    let _ = fs::remove_file(&path);
                }
            }
        }
    }
    runtime.clear_tasks_except(&active);
    removed
}

pub fn clear_task_cache(task_id: &str, runtime: &Runtime) -> bool {
    if runtime.active_task_ids().contains(task_id) {
        return false;
    }
    let Ok(dir) = task_dir(task_id, false) else {
        return false;
    };
    if !dir.exists() {
        runtime.remove_task(task_id);
        return false;
    }
    if dir.is_dir() {
        let _ = fs::remove_dir_all(&dir);
    } else {
        let _ = fs::remove_file(&dir);
    }
    runtime.remove_task(task_id);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema::TaskData;

    static TEST_ENV_LOCK: Mutex<()> = Mutex::new(());

    fn with_data_dir<F: FnOnce()>(f: F) {
        let _guard = TEST_ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let dir = tempfile::tempdir().unwrap();
        std::env::set_var("PAGESCOPE_DATA_DIR", dir.path());
        f();
        std::env::remove_var("PAGESCOPE_DATA_DIR");
    }

    #[test]
    fn record_keeps_newest_first_and_dedupes() {
        with_data_dir(|| {
            let make = |id: &str, old_name: &str| HistoryRecord {
                task_id: id.to_string(),
                old_path: format!("/tmp/{old_name}"),
                new_path: "/tmp/new.pdf".into(),
                old_name: old_name.into(),
                new_name: "new.pdf".into(),
                kind: "pdf".into(),
                status: TaskStatus::Success,
                created_at: "2026-01-01T00:00:00+00:00".into(),
                page_count_old: 1,
                page_count_new: 1,
                summary: SummaryRecord::default(),
                error: None,
            };
            record(make("a", "old.pdf")).unwrap();
            record(make("b", "old.pdf")).unwrap();
            record(make("a", "a2.pdf")).unwrap();
            let items = list_entries();
            assert_eq!(items.iter().map(|i| i.task_id.as_str()).collect::<Vec<_>>(), vec!["a", "b"]);
            assert_eq!(items[0].old_name, "a2.pdf");
        });
    }

    #[test]
    fn corrupted_history_is_treated_as_empty() {
        with_data_dir(|| {
            let path = data_dir().join(HISTORY_FILENAME);
            fs::write(&path, "{not json").unwrap();
            assert!(list_entries().is_empty());
        });
    }

    #[test]
    fn clear_cache_keeps_running_tasks() {
        with_data_dir(|| {
            let runtime = Runtime::new();
            let root = data_dir().join("tasks");
            fs::create_dir_all(root.join("running")).unwrap();
            fs::create_dir_all(root.join("done")).unwrap();
            runtime.insert_task("running".into(), TaskData::new(TaskStatus::Processing));
            runtime.insert_task("done".into(), TaskData::new(TaskStatus::Success));
            assert!(clear_cache(&runtime));
            assert!(root.join("running").exists());
            assert!(!root.join("done").exists());
            assert!(runtime.get_task("running").is_some());
            assert!(runtime.get_task("done").is_none());
        });
    }

    #[test]
    fn cache_path_derives_from_task_id() {
        with_data_dir(|| {
            let expected = data_dir().join("tasks").join("abc-123").to_string_lossy().into_owned();
            assert_eq!(cache_path("abc-123"), expected);
            assert_eq!(cache_path("../escape"), "");
            assert_eq!(cache_path(""), "");
        });
    }
}
