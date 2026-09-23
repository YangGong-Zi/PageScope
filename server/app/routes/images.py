"""页面图片服务。

前端 <img src="http://127.0.0.1:port/images/...">，图片展示不需要 CORS，
所以这条路由不受跨域影响。
"""

from __future__ import annotations

from fastapi import APIRouter, HTTPException
from fastapi.responses import FileResponse

from app.workspace import task_dir

router = APIRouter(tags=["images"])

ALLOWED_SUFFIXES = {".png", ".jpg", ".jpeg", ".webp"}


@router.get("/images/{task_id}/{side}/{name}")
def get_image(task_id: str, side: str, name: str) -> FileResponse:
    if side not in {"old", "new"}:
        raise HTTPException(status_code=400, detail="invalid side")

    if "/" in name or "\\" in name or ".." in name:
        raise HTTPException(status_code=400, detail="invalid name")

    try:
        base = task_dir(task_id, create=False)
    except ValueError as exc:
        raise HTTPException(status_code=400, detail=str(exc)) from exc

    path = (base / side / name).resolve()

    # ⚠️ 路径穿越防护：解析后必须仍在 base 之下。
    #    只靠上面的字符串检查不够，符号链接能绕过。
    if not path.is_relative_to(base.resolve()):
        raise HTTPException(status_code=403, detail="forbidden")

    if not path.is_file() or path.suffix.lower() not in ALLOWED_SUFFIXES:
        raise HTTPException(status_code=404, detail="not found")

    return FileResponse(path)
