//! 进程级运行时状态：任务表、关闭令牌、模型目录。

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use crate::schema::{TaskData, TaskStatus};

#[derive(Clone, Default)]
pub struct Runtime {
    inner: Arc<RuntimeInner>,
}

#[derive(Default)]
struct RuntimeInner {
    pub shutdown_token: Mutex<String>,
    pub model_dir: Mutex<String>,
    pub tasks: Mutex<HashMap<String, TaskData>>,
}

impl Runtime {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_shutdown_token(&self, token: String) {
        if let Ok(mut guard) = self.inner.shutdown_token.lock() {
            *guard = token;
        }
    }

    pub fn shutdown_token(&self) -> String {
        self.inner
            .shutdown_token
            .lock()
            .map(|g| g.clone())
            .unwrap_or_default()
    }

    pub fn set_model_dir(&self, dir: String) {
        if let Ok(mut guard) = self.inner.model_dir.lock() {
            *guard = dir;
        }
    }

    pub fn model_dir(&self) -> String {
        self.inner
            .model_dir
            .lock()
            .map(|g| g.clone())
            .unwrap_or_default()
    }

    pub fn insert_task(&self, task_id: String, data: TaskData) {
        if let Ok(mut tasks) = self.inner.tasks.lock() {
            tasks.insert(task_id, data);
        }
    }

    pub fn get_task(&self, task_id: &str) -> Option<TaskData> {
        self.inner
            .tasks
            .lock()
            .ok()
            .and_then(|tasks| tasks.get(task_id).cloned())
    }

    pub fn update_task<F>(&self, task_id: &str, f: F)
    where
        F: FnOnce(&mut TaskData),
    {
        if let Ok(mut tasks) = self.inner.tasks.lock() {
            if let Some(data) = tasks.get_mut(task_id) {
                f(data);
            }
        }
    }

    pub fn remove_task(&self, task_id: &str) -> Option<TaskData> {
        self.inner
            .tasks
            .lock()
            .ok()
            .and_then(|mut tasks| tasks.remove(task_id))
    }

    pub fn clear_tasks_except(&self, active: &std::collections::HashSet<String>) {
        if let Ok(mut tasks) = self.inner.tasks.lock() {
            tasks.retain(|id, _| active.contains(id));
        }
    }

    pub fn active_task_ids(&self) -> std::collections::HashSet<String> {
        let mut result = std::collections::HashSet::new();
        if let Ok(tasks) = self.inner.tasks.lock() {
            for (task_id, data) in tasks.iter() {
                if matches!(data.status, TaskStatus::Pending | TaskStatus::Processing) {
                    result.insert(task_id.clone());
                }
            }
        }
        result
    }
}
