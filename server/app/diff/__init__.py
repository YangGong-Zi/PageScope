"""差异引擎：页配对 → 行对齐 → 行级 diff → 字符级细化 → 降噪。

对外只暴露一个入口：

    from app.diff import diff_documents

输入两份文档的 ParsedPage 列表，输出每页的差异区域。坐标是 PDF point
（页面局部坐标），转成页面图片像素由 pipeline 统一调用 to_pixel_bbox() 完成。
"""

from app.diff.engine import DiffResult, RegionPt, diff_documents

__all__ = ["DiffResult", "RegionPt", "diff_documents"]
