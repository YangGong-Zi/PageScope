"""路由注册 —— 一个路由一个文件，加功能只加文件不改老文件。

对应 upscayl 的 electron/commands/ 组织方式。
"""

from __future__ import annotations

from fastapi import FastAPI

from app.routes import history, images, system, task


def register_routes(app: FastAPI) -> None:
    app.include_router(system.router)
    app.include_router(task.router)
    app.include_router(images.router)
    app.include_router(history.router)
