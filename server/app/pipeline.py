"""比对流水线：解析 → 对齐 → diff → 降噪 → 组装响应。

当前实现到「解析 + 渲染」为止，diff 引擎是 TODO。
即便如此，这条链路已经能产出前端可渲染的真实页面图，
可以立刻用来验证坐标系换算是否正确——那是整个项目最容易出错的一环。
"""

from __future__ import annotations

import traceback
from pathlib import Path

from app.parser import PdfParser
from app.parser.pdf import ParsedPage
from app.runtime import runtime
from app.schema import (
    DiffDocFieldBO,
    DiffSummary,
    DocumentDiffData,
    DocumentPage,
    TaskData,
    TaskStatus,
)
from app.workspace import task_dir


def run_pipeline(
    task_id: str,
    old_path: Path,
    new_path: Path,
    dpi: int = 150,
) -> None:
    """在后台线程里跑完整条流水线。异常必须自己兜住，否则任务永远卡在 processing。"""
    data = runtime.tasks.get(task_id)
    if data is None:
        return

    try:
        data.status = TaskStatus.PROCESSING
        data.progress = 0.1

        parser = PdfParser(dpi=dpi)
        work = task_dir(task_id)

        old_pages = parser.parse(old_path, work / "old", "old")
        data.progress = 0.5

        new_pages = parser.parse(new_path, work / "new", "new")
        data.progress = 0.7

        # ------------------------------------------------------------------ #
        # TODO: diff 引擎
        #
        # 1. 页配对   —— 文本签名 / pHash / DP 对齐（处理页码增删）
        # 2. 行序列   —— 按阅读顺序拉平
        # 3. 行级 diff —— difflib.SequenceMatcher(autojunk=False)
        # 4. 字符级   —— 对 replace 块再 diff 一次，把「整行变黄」细化到「只标改动的几个字」
        # 5. 降噪     —— 归一化 + rapidfuzz 相似度容忍 + 正则忽略表
        #
        # 产出必须是 DiffRegion 列表，且 old/new 两侧共享同一个 pairId——
        # 前端 TargetCanvas 的连线完全依赖它。
        # ------------------------------------------------------------------ #
        old_doc = _to_document(old_path.name, old_pages, task_id, "old")
        new_doc = _to_document(new_path.name, new_pages, task_id, "new")

        data.render_data = DiffDocFieldBO(
            old=old_doc,
            new=new_doc,
            summary=DiffSummary(),  # TODO: 从 diff 结果统计
        )
        data.progress = 1.0
        data.status = TaskStatus.SUCCESS

    except Exception as exc:  # noqa: BLE001 — 后台任务必须兜住所有异常
        data.status = TaskStatus.FAILED
        data.error = f"{type(exc).__name__}: {exc}"
        traceback.print_exc()


def _to_document(
    name: str,
    pages: list[ParsedPage],
    task_id: str,
    side: str,
) -> DocumentDiffData:
    """ParsedPage → 前端契约的 DocumentDiffData。"""
    return DocumentDiffData(
        name=name,
        pages=[
            DocumentPage(
                page=p.index + 1,
                image=f"/images/{task_id}/{side}/{p.image_path.name}",
                width=p.width_px,
                height=p.height_px,
                diffs=[],  # TODO: diff 引擎产出
                total_bbox_count=0,
                uuid="",  # 由前端 initializePages 填充
            )
            for p in pages
        ],
    )
