"""进程级运行时状态。

uvicorn 的 server 实例需要被 shutdown 路由拿到才能优雅退出，
但路由不能 import main.py（会循环依赖）。用一个极简 holder 打破环。
"""

from __future__ import annotations

from typing import TYPE_CHECKING, Any

if TYPE_CHECKING:
    import uvicorn


class Runtime:
    def __init__(self) -> None:
        self.server: "uvicorn.Server | None" = None
        self.shutdown_token: str = ""
        self.model_dir: str = ""
        self.tasks: dict[str, Any] = {}


runtime = Runtime()
