"""任务工作目录。

由 Tauri 通过 --model-dir 传入 app_data_dir；独立部署时退回系统临时目录。
"""

from __future__ import annotations

import os
import tempfile
from pathlib import Path


def data_dir() -> Path:
    """根数据目录。"""
    raw = os.environ.get("PAGESCOPE_DATA_DIR", "")
    base = Path(raw) if raw else Path(tempfile.gettempdir()) / "pagescope"
    base.mkdir(parents=True, exist_ok=True)
    return base


def task_dir(task_id: str, *, create: bool = True) -> Path:
    """单个任务的工作目录。

    ⚠️ task_id 来自 URL，必须校验。这里只接受 uuid 的十六进制+连字符形式，
    否则 `../` 之类的输入能读写任意路径。
    """
    if not task_id or not all(c in "0123456789abcdef-" for c in task_id.lower()):
        raise ValueError(f"invalid task id: {task_id!r}")
    d = data_dir() / "tasks" / task_id
    if create:
        d.mkdir(parents=True, exist_ok=True)
    return d
