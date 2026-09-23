"""系统级路由：健康检查、优雅关闭。"""

from __future__ import annotations

import hmac
import os

from fastapi import APIRouter, Header, HTTPException

from app.runtime import runtime
from app.schema import HealthResponse

router = APIRouter(tags=["system"])

VERSION = "0.1.0"


@router.get("/health", response_model=HealthResponse)
def health() -> HealthResponse:
    """Rust 侧握手后的存活探针，也用于崩溃检测。"""
    return HealthResponse(
        ok=True,
        version=VERSION,
        model_loaded=_model_loaded(),
    )


@router.post("/internal/shutdown")
def shutdown(x_shutdown_token: str = Header(default="")) -> dict[str, bool]:
    """优雅关闭入口，由 Rust 在退出时调用。

    ⚠️ 为什么需要 token：本地 HTTP 服务对**用户浏览器里的任何网页**都是可达的。
    CORS 只拦得住「读响应」，拦不住「发请求」——恶意页面可以盲发一个 POST
    把引擎关掉（CSRF）。令牌由 Rust 每次启动随机生成并传入，网页猜不到。

    令牌为空时（独立部署模式）直接放行，因为那种场景下关闭引擎是管理员行为。
    """
    if runtime.shutdown_token and not hmac.compare_digest(
        x_shutdown_token, runtime.shutdown_token
    ):
        raise HTTPException(status_code=403, detail="invalid shutdown token")

    if runtime.server is not None:
        runtime.server.should_exit = True
    return {"ok": True}


def _model_loaded() -> bool:
    """OCR 模型是否已加载。

    电子版 PDF 场景下始终为 False——这是正常的，不是故障。
    模型只在第一次遇到扫描件时才加载（惰性），避免让所有用户
    为用不到的东西付启动成本。
    """
    from app.parser import ocr

    return ocr.is_loaded()
