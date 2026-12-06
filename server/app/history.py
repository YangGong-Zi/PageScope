"""比对历史与任务缓存。

两类数据都落在 `data_dir()` 下：

    history.json   比对记录（元数据，几十 KB）
    tasks/         每次比对渲染出的页面图片（缓存，可以随时删）

历史只是辅助信息——写历史失败绝不能让比对任务失败，所以
`record_comparison` 会吞掉异常，只打日志。

⚠️ 本机单用户场景，但 FastAPI 用线程池处理请求，读写都要加锁。
"""

from __future__ import annotations

import json
import os
import shutil
import threading
from datetime import datetime, timezone
from pathlib import Path
from typing import Any

from app.runtime import runtime
from app.schema import TaskStatus
from app.workspace import data_dir, task_dir

HISTORY_FILENAME = "history.json"

# 历史只是给用户回看的，没必要无限增长。
MAX_ENTRIES = 200

_lock = threading.Lock()


def _history_path() -> Path:
    return data_dir() / HISTORY_FILENAME


def cache_path(task_id: str) -> str:
    """某次比对的页面缓存目录。

    task_id 非法（老数据或手工改过文件）时返回空串，不让整个历史列表挂掉。
    """
    try:
        return str(task_dir(task_id, create=False))
    except ValueError:
        return ""


def _now() -> str:
    """UTC ISO 时间；前端按用户本地时区展示。"""
    return datetime.now(timezone.utc).isoformat(timespec="seconds")


def _read_items() -> list[dict[str, Any]]:
    path = _history_path()
    if not path.is_file():
        return []

    try:
        raw = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError):
        # 文件损坏时当作没有历史，不要因此让设置页整个加载失败。
        return []

    items = raw.get("items", []) if isinstance(raw, dict) else raw
    if not isinstance(items, list):
        return []
    return [item for item in items if isinstance(item, dict)]


def _write_items(items: list[dict[str, Any]]) -> None:
    path = _history_path()
    path.parent.mkdir(parents=True, exist_ok=True)
    tmp = path.with_name(f".{path.name}.tmp")
    tmp.write_text(
        json.dumps(items, ensure_ascii=False, indent=2),
        encoding="utf-8",
    )
    # 先写临时文件再原子替换，避免进程被强杀时留下半截 JSON。
    os.replace(tmp, path)


def record(entry: dict[str, Any]) -> None:
    """插入一条记录；同一 task_id 覆盖旧记录，最新的排在最前面。"""
    with _lock:
        items = [
            item
            for item in _read_items()
            if item.get("task_id") != entry.get("task_id")
        ]
        items.insert(0, entry)
        del items[MAX_ENTRIES:]
        _write_items(items)


def list_entries() -> list[dict[str, Any]]:
    with _lock:
        return _read_items()


def record_comparison(
    *,
    task_id: str,
    old_path: Path,
    new_path: Path,
    kind: str,
    status: TaskStatus,
    page_count_old: int = 0,
    page_count_new: int = 0,
    summary: dict[str, int] | None = None,
    error: str | None = None,
) -> None:
    """流水线用：把一次比对的结果写进历史。

    失败只打日志——历史写不进去不该影响任务本身的成败。
    """
    entry: dict[str, Any] = {
        "task_id": task_id,
        "old_path": str(old_path),
        "new_path": str(new_path),
        "old_name": old_path.name,
        "new_name": new_path.name,
        "kind": kind,
        "status": status.value,
        "created_at": _now(),
        "page_count_old": page_count_old,
        "page_count_new": page_count_new,
        "summary": summary or {},
        "error": error,
    }
    try:
        record(entry)
    except Exception as exc:  # noqa: BLE001 — 辅助功能，不能拖垮主流程
        print(f"⚠️  写入比对历史失败：{exc}")


def clear_records() -> int:
    """清空历史记录，返回删除的条数。"""
    with _lock:
        removed = len(_read_items())
        _write_items([])
        return removed


def remove_record(task_id: str) -> bool:
    """删除单条历史记录，返回是否真的存在并删掉了。"""
    with _lock:
        items = _read_items()
        kept = [item for item in items if item.get("task_id") != task_id]
        if len(kept) == len(items):
            return False
        _write_items(kept)
        return True


def cache_stats() -> tuple[int, int]:
    """页面缓存统计：(文件数, 字节数)。"""
    root = data_dir() / "tasks"
    count = 0
    size = 0
    if not root.is_dir():
        return count, size

    for path in root.rglob("*"):
        if not path.is_file():
            continue
        count += 1
        try:
            size += path.stat().st_size
        except OSError:
            pass
    return count, size


def _active_task_ids() -> set[str]:
    """仍在跑的任务。它们的页面图片正在被写入，不能删。"""
    active = {TaskStatus.PENDING, TaskStatus.PROCESSING}
    return {
        task_id
        for task_id, data in runtime.tasks.items()
        if getattr(data, "status", None) in active
    }


def clear_cache() -> bool:
    """删除任务工作目录和已完成任务的内存数据。

    正在运行的任务会保留，否则它渲染到一半的页面图片被删掉，
    前端会看到一堆裂图。返回是否真的删掉了东西。
    """
    active = _active_task_ids()
    root = data_dir() / "tasks"
    removed = False

    if root.is_dir():
        for child in root.iterdir():
            if child.name in active:
                continue
            removed = True
            if child.is_dir():
                shutil.rmtree(child, ignore_errors=True)
            else:
                child.unlink(missing_ok=True)

    for task_id in list(runtime.tasks):
        if task_id not in active:
            del runtime.tasks[task_id]

    return removed


def clear_task_cache(task_id: str) -> bool:
    """删除单次比对的页面缓存，返回是否真的删掉了。

    运行中的任务返回 False——它的页面图片正在被写入。
    """
    if task_id in _active_task_ids():
        return False

    try:
        d = task_dir(task_id, create=False)
    except ValueError:
        return False

    if not d.exists():
        runtime.tasks.pop(task_id, None)
        return False

    if d.is_dir():
        shutil.rmtree(d, ignore_errors=True)
    else:
        d.unlink(missing_ok=True)
    runtime.tasks.pop(task_id, None)
    return True
