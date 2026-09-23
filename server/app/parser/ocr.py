"""OCR —— 惰性加载。

主输入是电子版 PDF，大部分用户根本用不到 OCR。模型只在第一次遇到
扫描件时才加载，避免让所有人为用不到的东西付启动成本。

模型选型：RapidOCR + PP-OCRv5 mobile (ONNX)
    - det + rec + cls ≈ 21MB
    - ~5M 参数，纯 CPU，笔记本可跑
    - 单页 1-3 秒
    - Apache-2.0

⚠️ 绝对不要在模块顶层 import rapidocr / onnxruntime——那会让每次启动
都付出加载成本（几百毫秒到数秒），而绝大多数会话根本用不到。
"""

from __future__ import annotations

import os
from typing import TYPE_CHECKING, Any

if TYPE_CHECKING:
    from app.parser.pdf import ParsedPage

_engine: Any = None


def is_loaded() -> bool:
    """模型是否已加载。健康检查用。

    电子版 PDF 场景下始终为 False——这是正常的，不是故障。
    """
    return _engine is not None


def get_engine(model_dir: str | None = None):
    """获取 OCR 引擎，必要时加载。第一次调用会付出加载成本。"""
    global _engine
    if _engine is None:
        from rapidocr import RapidOCR

        kwargs: dict[str, Any] = {}
        md = model_dir or os.environ.get("PAGESCOPE_MODEL_DIR", "")
        if md:
            # TODO: 把 det/rec/cls 三个 onnx 路径指向 md 目录。
            #      具体 key 名以 rapidocr 当前版本为准，接模型下载功能时一并做。
            kwargs["params"] = {"Global.model_root": md}
        _engine = RapidOCR(**kwargs)
    return _engine


def recognize(page: "ParsedPage", model_dir: str | None = None) -> list:
    """对单页做 OCR，返回行级 (text, bbox_pt)。

    TODO: 接模型下载后再实现。当前留桩，避免主输入是电子版 PDF 时
          引入不必要的依赖。
    """
    raise NotImplementedError(
        "OCR 尚未接入。当前版本只处理电子版 PDF；"
        "扫描件支持需要先实现模型下载/离线导入。"
    )
