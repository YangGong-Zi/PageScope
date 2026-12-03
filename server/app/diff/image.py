"""图片 diff：像素差异 → 连通区域 → bbox。

和文本 diff 不同，这里不依赖任何文字：

    统一尺寸 → 像素差 → 阈值 → 膨胀 → 网格连通域 → 合并 bbox

输出仍然是 DiffResult/RegionPt，坐标单位直接是像素；pipeline 用
scale=1.0 走同一套 _to_document，前端契约不用改。

⚠️ 刻意不引入 numpy/opencv：
    - 像素差、模糊、膨胀都用 Pillow 的 C 实现；
    - 连通域在降采样后的网格上做，避免逐像素 Python 循环。
    这样 sidecar 体积几乎不增加。
"""

from __future__ import annotations

import math

from PIL import Image, ImageChops, ImageFilter

from app.diff.engine import DiffResult, RegionPt
from app.parser.pdf import ParsedPage
from app.schema import DiffType

# 噪声容忍：JPEG 压缩、抗锯齿、轻微扫描偏移都会产生低幅像素差
PIXEL_THRESHOLD = 28
BLUR_RADIUS = 1.0
# 膨胀，把相邻笔画连成一个区域
DILATE_SIZE = 5
# 连通域检测用的网格边长（像素）
GRID = 8
# 过滤噪点区域的最小 bbox 面积（像素²）
MIN_REGION_AREA = 24
# 相邻 bbox 的合并间距（像素）
MERGE_MARGIN = 12


def diff_images(old_pages: list[ParsedPage], new_pages: list[ParsedPage]) -> DiffResult:
    """逐页做像素 diff，返回与文本 diff 相同结构的差异区域。"""
    result = DiffResult(old=[[] for _ in old_pages], new=[[] for _ in new_pages])
    pair_seq = 0

    def next_id() -> str:
        nonlocal pair_seq
        pair_seq += 1
        return f"d{pair_seq:05d}"

    for index in range(min(len(old_pages), len(new_pages))):
        for old_bbox, new_bbox in _diff_page_images(old_pages[index], new_pages[index]):
            pair_id = next_id()
            result.old[index].append(
                RegionPt(
                    text="",
                    bbox=old_bbox,
                    diff_type=DiffType.MODIFIED,
                    pair_id=pair_id,
                )
            )
            result.new[index].append(
                RegionPt(
                    text="",
                    bbox=new_bbox,
                    diff_type=DiffType.MODIFIED,
                    pair_id=pair_id,
                )
            )
            result.replacements += 1

    # 多帧图片页数不一致时，多出来的整页按新增/删除处理
    for index in range(len(old_pages), len(new_pages)):
        page = new_pages[index]
        result.new[index].append(
            RegionPt(
                text="",
                bbox=(0.0, 0.0, float(page.width_px), float(page.height_px)),
                diff_type=DiffType.ADDED,
                pair_id=next_id(),
            )
        )
        result.additions += 1

    for index in range(len(new_pages), len(old_pages)):
        page = old_pages[index]
        result.old[index].append(
            RegionPt(
                text="",
                bbox=(0.0, 0.0, float(page.width_px), float(page.height_px)),
                diff_type=DiffType.REMOVED,
                pair_id=next_id(),
            )
        )
        result.deletions += 1

    return result


def _diff_page_images(
    old_page: ParsedPage, new_page: ParsedPage
) -> list[tuple[tuple[float, float, float, float], tuple[float, float, float, float]]]:
    """比较一页，返回 [(旧 bbox, 新 bbox)]，坐标分别是两侧的原始像素。"""
    with Image.open(old_page.image_path) as old_source:
        old_image = old_source.convert("RGB")
    with Image.open(new_page.image_path) as new_source:
        new_image = new_source.convert("RGB")

    ref_w, ref_h = old_image.size

    # 尺寸不同：以旧页为参考缩放新页，避免逐像素错位。
    # bbox 计算完再按原始尺寸缩放回新页坐标，展示的仍是大图。
    if new_image.size == old_image.size:
        comparable_new = new_image
    else:
        comparable_new = new_image.resize((ref_w, ref_h), Image.Resampling.LANCZOS)

    mask = _diff_mask(old_image, comparable_new)
    if mask.getbbox() is None:
        return []

    boxes = _merge_boxes(_connected_boxes(mask), MERGE_MARGIN)

    scale_x = new_image.width / ref_w
    scale_y = new_image.height / ref_h

    regions: list[
        tuple[tuple[float, float, float, float], tuple[float, float, float, float]]
    ] = []
    for x0, y0, x1, y1 in boxes:
        regions.append(
            (
                (float(x0), float(y0), float(x1), float(y1)),
                (x0 * scale_x, y0 * scale_y, x1 * scale_x, y1 * scale_y),
            )
        )
    return regions


def _diff_mask(old_image: Image.Image, new_image: Image.Image) -> Image.Image:
    """生成二值差异掩码（0/255）。"""
    # 轻微模糊，压掉 JPEG 噪点和抗锯齿边缘
    old_blur = old_image.filter(ImageFilter.GaussianBlur(BLUR_RADIUS))
    new_blur = new_image.filter(ImageFilter.GaussianBlur(BLUR_RADIUS))
    diff = ImageChops.difference(old_blur, new_blur)

    # 取 RGB 三个通道里最大的差值：纯色相变化也不会漏掉
    red, green, blue = diff.split()
    max_diff = ImageChops.lighter(ImageChops.lighter(red, green), blue)

    mask = max_diff.point(lambda value: 255 if value >= PIXEL_THRESHOLD else 0)
    return mask.filter(ImageFilter.MaxFilter(DILATE_SIZE))


def _connected_boxes(mask: Image.Image) -> list[tuple[int, int, int, int]]:
    """在降采样网格上找连通域，再回到全分辨率收紧 bbox。"""
    width, height = mask.size
    grid_w = max(1, math.ceil(width / GRID))
    grid_h = max(1, math.ceil(height / GRID))

    small = mask.resize((grid_w, grid_h), Image.Resampling.BOX)
    pixels = small.load()
    active = [[pixels[x, y] > 0 for x in range(grid_w)] for y in range(grid_h)]
    visited = [[False] * grid_w for _ in range(grid_h)]

    boxes: list[tuple[int, int, int, int]] = []

    for y in range(grid_h):
        for x in range(grid_w):
            if not active[y][x] or visited[y][x]:
                continue

            stack = [(x, y)]
            visited[y][x] = True
            min_x = max_x = x
            min_y = max_y = y

            while stack:
                cx, cy = stack.pop()
                min_x = min(min_x, cx)
                max_x = max(max_x, cx)
                min_y = min(min_y, cy)
                max_y = max(max_y, cy)

                for dx in (-1, 0, 1):
                    for dy in (-1, 0, 1):
                        if dx == 0 and dy == 0:
                            continue
                        nx, ny = cx + dx, cy + dy
                        if (
                            0 <= nx < grid_w
                            and 0 <= ny < grid_h
                            and active[ny][nx]
                            and not visited[ny][nx]
                        ):
                            visited[ny][nx] = True
                            stack.append((nx, ny))

            base_x0 = min_x * GRID
            base_y0 = min_y * GRID
            base_x1 = min((max_x + 1) * GRID, width)
            base_y1 = min((max_y + 1) * GRID, height)

            # 网格 bbox 是 8px 精度，这里在掩码上收紧到真实像素边界
            inner = mask.crop((base_x0, base_y0, base_x1, base_y1)).getbbox()
            if inner is None:
                continue

            box = (
                base_x0 + inner[0],
                base_y0 + inner[1],
                base_x0 + inner[2],
                base_y0 + inner[3],
            )
            if (box[2] - box[0]) * (box[3] - box[1]) >= MIN_REGION_AREA:
                boxes.append(box)

    return boxes


def _merge_boxes(
    boxes: list[tuple[int, int, int, int]], margin: int
) -> list[tuple[int, int, int, int]]:
    """把相邻/重叠的 bbox 合并，避免一个改动碎成很多小块。"""
    pending = list(boxes)
    merged = True

    while merged:
        merged = False
        result: list[tuple[int, int, int, int]] = []
        while pending:
            box = pending.pop()
            index = 0
            while index < len(pending):
                other = pending[index]
                if _near(box, other, margin):
                    box = _union(box, other)
                    pending.pop(index)
                    merged = True
                else:
                    index += 1
            result.append(box)
        pending = result

    return pending


def _near(
    a: tuple[int, int, int, int], b: tuple[int, int, int, int], margin: int
) -> bool:
    return not (
        a[2] + margin < b[0]
        or b[2] + margin < a[0]
        or a[3] + margin < b[1]
        or b[3] + margin < a[1]
    )


def _union(
    a: tuple[int, int, int, int], b: tuple[int, int, int, int]
) -> tuple[int, int, int, int]:
    return (min(a[0], b[0]), min(a[1], b[1]), max(a[2], b[2]), max(a[3], b[3]))
