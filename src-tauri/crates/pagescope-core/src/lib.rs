//! PageScope 核心引擎：文档解析、差异计算、历史记录与流水线。

pub mod diff;
pub mod error;
pub mod history;
pub mod parser;
pub mod pipeline;
pub mod runtime;
pub mod schema;
pub mod workspace;

pub use error::{EngineError, Result};
