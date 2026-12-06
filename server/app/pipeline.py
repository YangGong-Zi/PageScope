"""比对流水线：解析 → 页配对 → 行 diff → 字符级细化 → 组装响应。

差异算法本身在 app/diff/ 里，这里只负责串起来，并把坐标从
PDF point 换成页面图片的像素（前端 bbox 的单位是像素）。
"""

from __future__ import annotations

import traceback
from pathlib import Path

from app import history
from app.diff import RegionPt, diff_documents
from app.diff.image import diff_images
from app.parser import PdfParser
from app.parser.image import IMAGE_SUFFIXES, parse_image
from app.parser.pdf import ParsedPage, to_pixel_bbox
from app.runtime import runtime
from app.schema import (
    BoundingBox,
    DiffDocFieldBO,
    DiffRegion,
    DiffSummary,
    DocumentDiffData,
    DocumentPage,
    TaskData,
    TaskStatus,
)
from app.workspace import task_dir


def _is_image(path: Path) -> bool:
    return path.suffix.lower() in IMAGE_SUFFIXES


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

    old_is_image = _is_image(old_path)
    new_is_image = _is_image(new_path)
    kind = "image" if old_is_image else "pdf"

    old_pages: list[ParsedPage] = []
    new_pages: list[ParsedPage] = []
    work: Path | None = None

    try:
        data.status = TaskStatus.PROCESSING
        data.progress = 0.1

        work = task_dir(task_id)

        if old_is_image != new_is_image:
            raise ValueError("暂不支持 PDF 与图片混合比对，请选择同类型的两个文件")

        if old_is_image:
            # 图片没有文本，走像素 diff；坐标单位是像素，scale 固定为 1。
            old_pages = parse_image(old_path, work / "old", "old")
            data.progress = 0.4
            new_pages = parse_image(new_path, work / "new", "new")
            data.progress = 0.6
            diff_result = diff_images(old_pages, new_pages)
            scale = 1.0
        else:
            parser = PdfParser(dpi=dpi)
            old_pages = parser.parse(old_path, work / "old", "old")
            data.progress = 0.5
            new_pages = parser.parse(new_path, work / "new", "new")
            data.progress = 0.7
            diff_result = diff_documents(old_pages, new_pages)
            scale = parser.scale

        data.progress = 0.9

        old_doc = _to_document(
            old_path.name, old_pages, task_id, "old", diff_result.old, scale
        )
        new_doc = _to_document(
            new_path.name, new_pages, task_id, "new", diff_result.new, scale
        )

        data.render_data = DiffDocFieldBO(
            old=old_doc,
            new=new_doc,
            summary=DiffSummary(
                total_diffs=diff_result.total,
                additions=diff_result.additions,
                deletions=diff_result.deletions,
                replacements=diff_result.replacements,
            ),
        )
        data.progress = 1.0
        data.status = TaskStatus.SUCCESS

        history.record_comparison(
            task_id=task_id,
            old_path=old_path,
            new_path=new_path,
            kind=kind,
            status=TaskStatus.SUCCESS,
            page_count_old=len(old_pages),
            page_count_new=len(new_pages),
            summary={
                "total_diffs": diff_result.total,
                "additions": diff_result.additions,
                "deletions": diff_result.deletions,
                "replacements": diff_result.replacements,
            },
        )

    except Exception as exc:  # noqa: BLE001 — 后台任务必须兜住所有异常
        data.status = TaskStatus.FAILED
        data.error = f"{type(exc).__name__}: {exc}"
        traceback.print_exc()

        history.record_comparison(
            task_id=task_id,
            old_path=old_path,
            new_path=new_path,
            kind=kind,
            status=TaskStatus.FAILED,
            page_count_old=len(old_pages),
            page_count_new=len(new_pages),
            error=data.error,
        )

    finally:
        # 结果落盘，重启后仍能从历史记录里重新打开。
        # 写失败不影响任务状态，只是这条历史点击加载时会提示缓存已清理。
        if work is not None:
            try:
                (work / "task.json").write_text(
                    data.model_dump_json(by_alias=True),
                    encoding="utf-8",
                )
            except OSError as exc:
                print(f"⚠️  写入比对结果失败：{exc}")


def _to_document(
    name: str,
    pages: list[ParsedPage],
    task_id: str,
    side: str,
    regions: list[list[RegionPt]],
    scale: float,
) -> DocumentDiffData:
    """ParsedPage + 差异区域 → 前端契约的 DocumentDiffData。

    ⚠️ 坐标在这里从 PDF point 换成像素（scale = dpi / 72），且换算只此一处。
       页宽高来自实际渲染出的图片，两者必须同源，否则 bbox 会整体错位。
    """
    return DocumentDiffData(
        name=name,
        pages=[
            DocumentPage(
                page=page.index + 1,
                image=f"/images/{task_id}/{side}/{page.image_path.name}",
                width=page.width_px,
                height=page.height_px,
                diffs=[
                    DiffRegion(
                        page=page.index + 1,
                        text=region.text,
                        bbox=BoundingBox(**to_pixel_bbox(*region.bbox, scale)),
                        diff_type=region.diff_type,
                        pair_id=region.pair_id,
                        conf=None,
                    )
                    for region in regions[index]
                ],
                total_bbox_count=len(regions[index]),
                uuid="",  # 由前端 initializePages 填充
            )
            for index, page in enumerate(pages)
        ],
    )
