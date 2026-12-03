"""图片解析的单元测试。"""

from __future__ import annotations

from pathlib import Path

from PIL import Image

from app.parser.image import parse_image


def test_multi_frame_tiff_becomes_multiple_pages(tmp_path: Path) -> None:
    first = Image.new("RGB", (100, 120), "white")
    second = Image.new("RGB", (100, 120), "black")
    source = tmp_path / "multi.tif"
    first.save(source, save_all=True, append_images=[second])

    pages = parse_image(source, tmp_path / "out", "old")

    assert [page.index for page in pages] == [0, 1]
    assert [(page.width_px, page.height_px) for page in pages] == [(100, 120), (100, 120)]
    assert all(page.image_path.is_file() for page in pages)


def test_transparent_png_is_composited_on_white(tmp_path: Path) -> None:
    source = tmp_path / "transparent.png"
    Image.new("RGBA", (20, 20), (0, 0, 0, 0)).save(source)

    pages = parse_image(source, tmp_path / "out", "old")

    with Image.open(pages[0].image_path) as rendered:
        assert rendered.convert("RGB").getpixel((10, 10)) == (255, 255, 255)
