"""PDF 解析：抽文本 + bbox，并渲染页面图片。

⚠️ 坐标系换算是整个项目最容易出错的地方，全部收敛在这个文件里。

    PDF (pdfplumber)  单位 point，原点左上
    前端 <img>        单位 pixel，原点左上

原点一致（都是左上），所以只需要一个比例缩放：

    scale = dpi / 72        # 1 point = 1/72 英寸

前端契约的 BoundingBox 是 {left, top, width, height}，与这里 1:1 对应。

注意 pdfplumber 的 bbox 顺序是 (x0, top, x1, bottom)——
命名和 PyMuPDF 的 (x0, y0, x1, y1) 不同，别混。
"""

from __future__ import annotations

from dataclasses import dataclass, field
from pathlib import Path

POINTS_PER_INCH = 72.0
DEFAULT_DPI = 150


@dataclass
class CharBox:
    """单个字符的水平范围（PDF point）。

    ⚠️ 只保留 x0/x1：纵向范围用整行的 top/bottom——同一行内字符的高度差异
    对高亮框没有意义，取整行反而更稳。
    """

    text: str
    x0: float
    x1: float


@dataclass
class TextLine:
    """一行文本及其在**页面坐标点**下的位置。"""

    text: str
    x0: float
    top: float
    x1: float
    bottom: float
    font: str = ""
    size: float = 0.0
    chars: list[CharBox] = field(default_factory=list)
    """逐字符位置，用于把高亮框收窄到「真正改动的那几个字」。

    ⚠️ 不要用 `text` 的下标去索引 `chars`：pdfplumber 会在字符间隙自动插空格，
    `text` 里的空格在 chars 里并不存在（实测 text="Contract A" 时 chars 只有 9 个）。
    需要按字符定位请用 `char_text`。"""

    @property
    def char_text(self) -> str:
        """与 `chars` **逐字符对齐**的文本；抽不到 chars 时退回 `text`。"""
        if not self.chars:
            return self.text
        return "".join(c.text for c in self.chars)


@dataclass
class ParsedPage:
    index: int  # 0-based
    width_px: int
    height_px: int
    image_path: Path
    lines: list[TextLine] = field(default_factory=list)
    is_scanned: bool = False
    """本页是否没有可抽取文本（需要走 OCR）。"""


class PdfParser:
    def __init__(self, dpi: int = DEFAULT_DPI) -> None:
        self.dpi = dpi
        self.scale = dpi / POINTS_PER_INCH

    def parse(self, pdf_path: Path, out_dir: Path, stem: str) -> list[ParsedPage]:
        """解析 PDF，渲染每页为 PNG。

        先判断每页有没有可抽取文本：电子版直接抽（精确、免费），
        抽不出字的页才标记 is_scanned，留给上层决定要不要 OCR。
        """
        import pdfplumber
        import pypdfium2 as pdfium

        out_dir.mkdir(parents=True, exist_ok=True)
        pages: list[ParsedPage] = []

        # --- 渲染：pypdfium2（Apache-2.0，商用无忧）---
        doc = pdfium.PdfDocument(str(pdf_path))
        try:
            # --- 抽文本：pdfplumber（MIT）---
            with pdfplumber.open(str(pdf_path)) as pdf:
                for i in range(len(doc)):
                    page_img = out_dir / f"{stem}_p{i}.png"
                    bitmap = doc[i].render(scale=self.scale)
                    bitmap.to_pil().save(page_img)

                    lines: list[TextLine] = []
                    if i < len(pdf.pages):
                        lines = self._extract_lines(pdf.pages[i])

                    img_w, img_h = bitmap.width, bitmap.height
                    pages.append(
                        ParsedPage(
                            index=i,
                            width_px=img_w,
                            height_px=img_h,
                            image_path=page_img,
                            lines=lines,
                            is_scanned=len(lines) < MIN_TEXT_LINES,
                        )
                    )
        finally:
            doc.close()

        return pages

    @staticmethod
    def _extract_lines(page) -> list[TextLine]:
        """把字符聚成行。

        pdfplumber >= 0.11 自带 extract_text_lines()，直接用它。
        低版本需要自己按 top 坐标聚类，这里不做兼容——把依赖钉在 pyproject 里。
        """
        lines: list[TextLine] = []
        for ln in page.extract_text_lines():
            text = (ln.get("text") or "").strip()
            if not text:
                continue
            chars = ln.get("chars") or []
            font = chars[0].get("fontname", "") if chars else ""
            size = chars[0].get("size", 0.0) if chars else 0.0
            lines.append(
                TextLine(
                    text=text,
                    x0=ln["x0"],
                    top=ln["top"],
                    x1=ln["x1"],
                    bottom=ln["bottom"],
                    font=font,
                    size=size,
                    chars=[
                        CharBox(
                            text=c.get("text", ""),
                            x0=float(c.get("x0", 0.0)),
                            x1=float(c.get("x1", 0.0)),
                        )
                        for c in chars
                    ],
                )
            )
        return lines


# 少于这个行数就认为该页是扫描件。取 3 是为了容忍封面、分隔页这类
# 只有一两行文字的页面——它们走 OCR 反而更准。
MIN_TEXT_LINES = 3


def to_pixel_bbox(
    x0: float, top: float, x1: float, bottom: float, scale: float
) -> dict[str, float]:
    """point → pixel，并转成前端契约的 BoundingBox 形状。"""
    return {
        "left": round(x0 * scale, 2),
        "top": round(top * scale, 2),
        "width": round((x1 - x0) * scale, 2),
        "height": round((bottom - top) * scale, 2),
    }
