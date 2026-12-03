"""图片解析：把图片帧渲染成 PNG 页面。

图片没有可抽取文本，所以差异完全走像素比对（见 app/diff/image.py）。
多帧 TIFF 会拆成多页，和 PDF 的「页」概念保持一致。
"""

from __future__ import annotations

from pathlib import Path

from PIL import Image, ImageOps, ImageSequence

from app.parser.pdf import ParsedPage

IMAGE_SUFFIXES = {".png", ".jpg", ".jpeg", ".tif", ".tiff"}


def _to_rgb(image: Image.Image) -> Image.Image:
    """透明背景压到白底，其余模式统一转 RGB。

    直接用 convert("RGB") 会把透明区域变成黑色（或保留未定义的 RGB），
    视觉上和用户看到的白底不一致，差异会凭空多出来。
    """
    if image.mode in {"RGBA", "LA"} or (image.mode == "P" and "transparency" in image.info):
        rgba = image.convert("RGBA")
        background = Image.new("RGB", rgba.size, "white")
        background.paste(rgba, mask=rgba.getchannel("A"))
        return background
    return image.convert("RGB")


def parse_image(path: Path, out_dir: Path, stem: str) -> list[ParsedPage]:
    """把一张（或多帧）图片转成页面列表，页面图片落在 out_dir 下。"""
    out_dir.mkdir(parents=True, exist_ok=True)
    pages: list[ParsedPage] = []

    with Image.open(path) as source:
        for index, frame in enumerate(ImageSequence.Iterator(source)):
            page = _to_rgb(ImageOps.exif_transpose(frame))
            image_path = out_dir / f"{stem}_p{index}.png"
            page.save(image_path, "PNG")
            pages.append(
                ParsedPage(
                    index=index,
                    width_px=page.width,
                    height_px=page.height,
                    image_path=image_path,
                    lines=[],
                    is_scanned=True,
                )
            )

    if not pages:
        raise ValueError(f"图片没有可读取的帧：{path}")

    return pages
