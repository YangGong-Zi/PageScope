"""比对任务路由。

两种入口对应两种部署形态：

    POST /task           multipart 上传  → 服务器部署
    POST /task/by-path   JSON 传路径     → 桌面应用（推荐）

桌面模式用 by-path：系统对话框给的就是绝对路径，直接让 Python 去读，
省掉一次完整的文件拷贝。
"""

from __future__ import annotations

import shutil
import uuid
from pathlib import Path

from fastapi import APIRouter, BackgroundTasks, File, Form, HTTPException, UploadFile

from app.parser.image import IMAGE_SUFFIXES
from app.parser.pdf import DEFAULT_DPI
from app.pipeline import run_pipeline
from app.runtime import runtime
from app.schema import (
    CreateTaskByPathRequest,
    TaskData,
    TaskResponse,
    TaskStatus,
)
from app.workspace import task_dir

router = APIRouter(tags=["task"])


@router.post("/task/by-path", response_model=TaskResponse)
def create_task_by_path(
    body: CreateTaskByPathRequest,
    background: BackgroundTasks,
) -> TaskResponse:
    """桌面模式：前端从系统对话框拿到两个绝对路径，直接传过来。"""
    old_path = Path(body.old_path).expanduser()
    new_path = Path(body.new_path).expanduser()

    for p, label in ((old_path, "旧版"), (new_path, "新版")):
        if not p.is_file():
            raise HTTPException(status_code=400, detail=f"{label}文件不存在：{p}")

    task_id = str(uuid.uuid4())
    runtime.tasks[task_id] = TaskData(status=TaskStatus.PENDING)
    background.add_task(run_pipeline, task_id, old_path, new_path, body.dpi)

    return TaskResponse(task_id=task_id, data=runtime.tasks[task_id])


@router.post("/task", response_model=TaskResponse)
async def create_task(
    background: BackgroundTasks,
    old: UploadFile = File(..., description="旧版文档"),
    new: UploadFile = File(..., description="新版文档"),
    dpi: int = Form(DEFAULT_DPI),
) -> TaskResponse:
    """服务器模式：文件走 multipart 上传，落到任务工作目录。"""
    task_id = str(uuid.uuid4())
    work = task_dir(task_id)

    old_path = work / f"old{_safe_suffix(old.filename)}"
    new_path = work / f"new{_safe_suffix(new.filename)}"
    # 流式落盘，避免把整个 PDF 读进内存
    for upload, dest in ((old, old_path), (new, new_path)):
        with dest.open("wb") as f:
            shutil.copyfileobj(upload.file, f)
        upload.file.close()

    runtime.tasks[task_id] = TaskData(status=TaskStatus.PENDING)
    background.add_task(run_pipeline, task_id, old_path, new_path, dpi)

    return TaskResponse(task_id=task_id, data=runtime.tasks[task_id])


@router.get("/task/{task_id}", response_model=TaskResponse)
def get_task(task_id: str) -> TaskResponse:
    data = runtime.tasks.get(task_id)
    if data is None:
        # 重启后内存里的任务没了，但结果文件还在，历史记录要能重新打开它。
        data = _load_persisted(task_id)
    if data is None:
        raise HTTPException(status_code=404, detail="task not found")
    return TaskResponse(task_id=task_id, data=data)


def _load_persisted(task_id: str) -> TaskData | None:
    """从任务目录读取落盘的 task.json。"""
    try:
        path = task_dir(task_id, create=False) / "task.json"
    except ValueError:
        return None

    if not path.is_file():
        return None

    try:
        return TaskData.model_validate_json(path.read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return None


def _safe_suffix(filename: str | None) -> str:
    """只取扩展名，且限制在白名单内。

    文件名来自用户，直接拼进路径会有穿越风险。
    """
    suffix = Path(filename or "").suffix.lower()
    return suffix if suffix in {".pdf", *IMAGE_SUFFIXES} else ".pdf"
