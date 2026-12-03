"""图片 diff 的单元测试。

用 Pillow 合成图片，不依赖真实扫描件，保证快且稳定。
"""

from __future__ import annotations

from pathlib import Path

from PIL import Image, ImageDraw

from app.diff.image import diff_images
from app.parser.pdf import ParsedPage
from app.schema import DiffType


def make_page(
    tmp_path: Path,
    name: str,
    size: tuple[int, int],
    box: tuple[int, int, int, int] | None = None,
    index: int = 0,
) -> ParsedPage:
    image = Image.new("RGB", size, "white")
    if box is not None:
        ImageDraw.Draw(image).rectangle(box, fill="black")

    path = tmp_path / f"{name}.png"
    image.save(path)
    return ParsedPage(
        index=index,
        width_px=size[0],
        height_px=size[1],
        image_path=path,
        lines=[],
        is_scanned=True,
    )


def test_identical_images_produce_no_diff(tmp_path: Path) -> None:
    old = [make_page(tmp_path, "old", (200, 200))]
    new = [make_page(tmp_path, "new", (200, 200))]

    result = diff_images(old, new)

    assert result.total == 0
    assert result.old == [[]]
    assert result.new == [[]]


def test_changed_rectangle_produces_paired_region(tmp_path: Path) -> None:
    old = [make_page(tmp_path, "old", (200, 200))]
    new = [make_page(tmp_path, "new", (200, 200), box=(50, 50, 80, 80))]

    result = diff_images(old, new)

    assert result.replacements == 1
    assert len(result.old[0]) == 1
    assert len(result.new[0]) == 1

    old_region, new_region = result.old[0][0], result.new[0][0]
    assert old_region.pair_id == new_region.pair_id
    assert old_region.diff_type is DiffType.MODIFIED
    assert old_region.text == ""

    left, top, right, bottom = old_region.bbox
    # 50..80 的变化 + 膨胀，允许一点误差
    assert 40 <= left <= 52
    assert 75 <= right <= 90
    assert 40 <= top <= 52
    assert 75 <= bottom <= 90


def test_different_sizes_scale_bbox_back(tmp_path: Path) -> None:
    old = [make_page(tmp_path, "old", (200, 200), box=(50, 50, 80, 80))]
    new = [make_page(tmp_path, "new", (400, 400), box=(100, 100, 160, 160))]

    result = diff_images(old, new)

    assert result.replacements == 1
    old_region, new_region = result.old[0][0], result.new[0][0]

    # 旧侧是参考坐标
    assert 40 <= old_region.bbox[0] <= 52
    assert 75 <= old_region.bbox[2] <= 90

    # 新侧按 2 倍缩放回原始尺寸（膨胀约 2px 对应 4px）
    assert 88 <= new_region.bbox[0] <= 104
    assert 150 <= new_region.bbox[2] <= 176


def test_size_only_change_produces_no_diff(tmp_path: Path) -> None:
    old = [make_page(tmp_path, "old", (200, 200))]
    new = [make_page(tmp_path, "new", (400, 400))]

    result = diff_images(old, new)

    assert result.total == 0


def test_extra_page_is_marked_as_added(tmp_path: Path) -> None:
    old = [make_page(tmp_path, "old", (200, 200))]
    new = [
        make_page(tmp_path, "new0", (200, 200), index=0),
        make_page(tmp_path, "new1", (200, 200), box=(10, 10, 30, 30), index=1),
    ]

    result = diff_images(old, new)

    assert result.additions == 1
    assert len(result.new[1]) == 1
    assert result.new[1][0].diff_type is DiffType.ADDED
