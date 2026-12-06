"""比对历史路由。

历史记录和页面缓存都由 Python 管理——Rust 只负责开设置窗口，
这样独立部署的服务器版也能拿到同一份历史能力。
"""

from __future__ import annotations

from fastapi import APIRouter
from pydantic import ValidationError

from app import history
from app.schema import (
    ClearHistoryResponse,
    DeleteHistoryResponse,
    HistoryEntry,
    HistoryResponse,
)

router = APIRouter(tags=["history"])


@router.get("/history", response_model=HistoryResponse)
def get_history() -> HistoryResponse:
    items: list[HistoryEntry] = []
    for raw in history.list_entries():
        try:
            entry = HistoryEntry.model_validate(raw)
        except ValidationError:
            # 旧版本留下的记录格式不兼容时跳过，不让整页加载失败。
            continue
        # 缓存目录由当前数据目录推导，不依赖历史文件里的旧值。
        items.append(
            entry.model_copy(update={"cache_path": history.cache_path(entry.task_id)})
        )

    _, cache_bytes = history.cache_stats()
    return HistoryResponse(items=items, cache_bytes=cache_bytes)


@router.delete("/history/{task_id}", response_model=DeleteHistoryResponse)
def delete_history_entry(task_id: str) -> DeleteHistoryResponse:
    """删除单条历史记录，并清理它对应的页面缓存。"""
    removed = history.remove_record(task_id)
    cleared_cache = history.clear_task_cache(task_id)
    return DeleteHistoryResponse(removed=removed, cleared_cache=cleared_cache)


@router.delete("/history", response_model=ClearHistoryResponse)
def clear_history() -> ClearHistoryResponse:
    """清除历史记录和页面缓存。

    正在运行的任务的缓存会保留，避免删掉它正在写入的页面图片。
    """
    removed = history.clear_records()
    cleared_cache = history.clear_cache()
    return ClearHistoryResponse(removed=removed, cleared_cache=cleared_cache)
