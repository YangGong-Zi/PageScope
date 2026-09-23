"""文档解析层：PDF 文本抽取、页面渲染、OCR。"""

from app.parser.pdf import (
    DEFAULT_DPI,
    PdfParser,
    ParsedPage,
    TextLine,
    to_pixel_bbox,
)

__all__ = [
    "DEFAULT_DPI",
    "PdfParser",
    "ParsedPage",
    "TextLine",
    "to_pixel_bbox",
]
