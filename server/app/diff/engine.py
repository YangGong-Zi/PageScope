"""差异引擎主流程。

   页配对  →  行对齐  →  行级 diff  →  字符级细化  →  降噪
   (DP)       (DP)      (SequenceMatcher)  (逐字符 bbox)

三个关键约定：

1. **pairId 是一等公民**：一对「修改」在旧、新两侧各产出一个区域，共享同一个
   pairId；前端 TargetCanvas 的连线完全依赖它。added/removed 只有单侧有，
   pairId 仍然唯一。

2. **坐标系**：本模块输出 PDF point（页面局部坐标）。转成页面图片像素由 pipeline
   用 to_pixel_bbox() 统一做，这里不碰 dpi。

3. **宁可分开，不要错配**：相似度低于阈值的两行不配对，退化成「删一行 + 加一行」。
   错配会把两处不相干的改动连成一条线，比多报一条更难查。
"""

from __future__ import annotations

import difflib
from dataclasses import dataclass, field
from typing import Callable, Sequence, TypeVar

from app.parser.pdf import ParsedPage, TextLine
from app.schema import DiffType

from .text import fold, is_ignored, normalize, same_after_normalize, similarity

# 页配对下限：低于这个相似度判成「删一页 + 加一页」，而不是「这页改了」
PAGE_PAIR_FLOOR = 0.35
# 行配对下限：低于这个相似度判成「删一行 + 加一行」
LINE_PAIR_FLOOR = 0.45
# 页签名最多取这么多字符，避免超长页拖慢相似度计算
_SIGNATURE_LIMIT = 8000

T = TypeVar("T")


@dataclass(frozen=True)
class RegionPt:
    """一处差异。坐标是 PDF point：x0, top, x1, bottom。"""

    text: str
    bbox: tuple[float, float, float, float]
    diff_type: DiffType
    pair_id: str


@dataclass
class DiffResult:
    """按页索引组织的差异结果（外层与输入的页列表一一对应）。"""

    old: list[list[RegionPt]] = field(default_factory=list)
    new: list[list[RegionPt]] = field(default_factory=list)
    additions: int = 0
    deletions: int = 0
    replacements: int = 0

    @property
    def total(self) -> int:
        """差异项总数 —— 一对「修改」算一项，不是两项。"""
        return self.additions + self.deletions + self.replacements


class _PairIds:
    """pairId 生成器。

    刻意用确定性序号而不是 uuid：同一对文档重跑得到同样的 id，
    排查问题可以直接对比两次结果，写测试也不用做正则替换。
    """

    def __init__(self) -> None:
        self._n = 0

    def next(self) -> str:
        self._n += 1
        return f"d{self._n:05d}"


def diff_documents(old_pages: Sequence[ParsedPage], new_pages: Sequence[ParsedPage]) -> DiffResult:
    """比对两份文档，返回逐页的差异区域。"""
    result = DiffResult(old=[[] for _ in old_pages], new=[[] for _ in new_pages])
    ids = _PairIds()

    old_sigs = [_page_signature(page) for page in old_pages]
    new_sigs = [_page_signature(page) for page in new_pages]

    for old_index, new_index in _align(old_sigs, new_sigs, similarity, PAGE_PAIR_FLOOR):
        if old_index is None:
            for line in _content_lines(new_pages[new_index]):
                result.new[new_index].append(_line_region(line, DiffType.ADDED, ids.next()))
                result.additions += 1
        elif new_index is None:
            for line in _content_lines(old_pages[old_index]):
                result.old[old_index].append(_line_region(line, DiffType.REMOVED, ids.next()))
                result.deletions += 1
        else:
            _diff_page(
                _content_lines(old_pages[old_index]),
                _content_lines(new_pages[new_index]),
                result,
                old_index,
                new_index,
                ids,
            )

    return result


def _diff_page(
    old_lines: list[TextLine],
    new_lines: list[TextLine],
    result: DiffResult,
    old_index: int,
    new_index: int,
    ids: _PairIds,
) -> None:
    """单页内的行级 diff。"""
    old_keys = [fold(line.char_text) for line in old_lines]
    new_keys = [fold(line.char_text) for line in new_lines]

    matcher = difflib.SequenceMatcher(None, old_keys, new_keys, autojunk=False)
    for tag, i1, i2, j1, j2 in matcher.get_opcodes():
        if tag == "equal":
            continue
        if tag == "delete":
            for line in old_lines[i1:i2]:
                result.old[old_index].append(_line_region(line, DiffType.REMOVED, ids.next()))
                result.deletions += 1
        elif tag == "insert":
            for line in new_lines[j1:j2]:
                result.new[new_index].append(_line_region(line, DiffType.ADDED, ids.next()))
                result.additions += 1
        else:
            _diff_block(old_lines[i1:i2], new_lines[j1:j2], result, old_index, new_index, ids)


def _diff_block(
    old_block: list[TextLine],
    new_block: list[TextLine],
    result: DiffResult,
    old_index: int,
    new_index: int,
    ids: _PairIds,
) -> None:
    """replace 块：先试两两配对成「修改」，配不上的降级成新增/删除。"""

    def score(left: TextLine, right: TextLine) -> float:
        return similarity(fold(left.char_text), fold(right.char_text))

    for i, j in _align(old_block, new_block, score, LINE_PAIR_FLOOR):
        if i is None:
            result.new[new_index].append(_line_region(new_block[j], DiffType.ADDED, ids.next()))
            result.additions += 1
            continue
        if j is None:
            result.old[old_index].append(_line_region(old_block[i], DiffType.REMOVED, ids.next()))
            result.deletions += 1
            continue

        pair_id = ids.next()
        old_region, new_region = _refine_pair(old_block[i], new_block[j], pair_id)
        if old_region is None or new_region is None:
            # 归一化后等价 —— 这类「改动」是导出差异造成的噪声，直接吞掉
            continue
        result.old[old_index].append(old_region)
        result.new[new_index].append(new_region)
        result.replacements += 1


def _refine_pair(
    old_line: TextLine,
    new_line: TextLine,
    pair_id: str,
) -> tuple[RegionPt | None, RegionPt | None]:
    """把「整行标黄」收窄到实际改动的字符范围。

    返回 (None, None) 表示这一对归一化后没有实质差别（只有全半角/空白变化）。
    """
    old_text = old_line.char_text
    new_text = new_line.char_text

    old_spans: list[tuple[int, int]] = []
    new_spans: list[tuple[int, int]] = []
    matcher = difflib.SequenceMatcher(None, old_text, new_text, autojunk=False)
    for tag, i1, i2, j1, j2 in matcher.get_opcodes():
        if tag == "equal":
            continue
        # 纯插入/删除会让某一侧的区间为空（例如「行尾追加 test」，旧侧压根没有
        # 被替换的字符）。这时退化成一个锚点字符，把「改动发生在这里」标出来。
        # 不做这一步，旧侧会退化成整行高亮，与收窄后的新侧严重不对称。
        old_spans.append(_resolve_span(i1, i2, len(old_text)))
        new_spans.append(_resolve_span(j1, j2, len(new_text)))

    if not old_spans:
        return None, None

    old_changed = "".join(old_text[start:end] for start, end in old_spans)
    new_changed = "".join(new_text[start:end] for start, end in new_spans)
    if same_after_normalize(old_changed, new_changed):
        return None, None

    return (
        _span_region(old_line, old_spans, DiffType.MODIFIED, pair_id),
        _span_region(new_line, new_spans, DiffType.MODIFIED, pair_id),
    )


def _resolve_span(start: int, end: int, total: int) -> tuple[int, int]:
    """把可能为空的区间收敛成一个必定有效的字符区间。

    - 区间非空：原样返回
    - 区间为空（纯插入/删除）：取插入点**前面**那个字符做锚点；
      插入点在行首就取后面的字符
    - 整行为空：返回空区间，调用方会退回整行框
    """
    if end > start:
        return (start, end)
    if total <= 0:
        return (0, 0)
    if start >= total:
        return (total - 1, total)
    return (start, start + 1)


def _span_region(
    line: TextLine,
    spans: Sequence[tuple[int, int]],
    diff_type: DiffType,
    pair_id: str,
) -> RegionPt:
    """字符区间 → bbox（纵向仍取整行）。"""
    x0, x1 = line.x0, line.x1
    if line.chars:
        picked = [char for start, end in spans for char in line.chars[max(0, start) : end]]
        if picked:
            x0 = min(char.x0 for char in picked)
            x1 = max(char.x1 for char in picked)
    return RegionPt(
        text=normalize(line.text),
        bbox=(x0, line.top, x1, line.bottom),
        diff_type=diff_type,
        pair_id=pair_id,
    )


def _line_region(line: TextLine, diff_type: DiffType, pair_id: str) -> RegionPt:
    """整行区域（新增/删除用）。"""
    return RegionPt(
        text=normalize(line.text),
        bbox=(line.x0, line.top, line.x1, line.bottom),
        diff_type=diff_type,
        pair_id=pair_id,
    )


def _align(
    left: Sequence[T],
    right: Sequence[T],
    score: Callable[[T, T], float],
    floor: float,
) -> list[tuple[int | None, int | None]]:
    """Needleman-Wunsch 对齐，返回 [(左索引|None, 右索引|None), ...]。

    gain = 相似度 - floor：只有「配得上」的组合才值得配对。低于 floor 的配对
    得分为负，会输给「两边各自留空」，于是自然退化成 删除 + 新增。
    这就是「宁可分开，不要错配」的落点。
    """
    n, m = len(left), len(right)
    if n and not m:
        return [(i, None) for i in range(n)]
    if m and not n:
        return [(None, j) for j in range(m)]
    if not n and not m:
        return []

    dp = [[0.0] * (m + 1) for _ in range(n + 1)]
    for i in range(1, n + 1):
        for j in range(1, m + 1):
            gain = score(left[i - 1], right[j - 1]) - floor
            best = dp[i - 1][j - 1] + gain
            if dp[i - 1][j] > best:
                best = dp[i - 1][j]
            if dp[i][j - 1] > best:
                best = dp[i][j - 1]
            dp[i][j] = best

    pairs: list[tuple[int | None, int | None]] = []
    i, j = n, m
    while i > 0 or j > 0:
        if i > 0 and j > 0:
            gain = score(left[i - 1], right[j - 1]) - floor
            if abs(dp[i][j] - (dp[i - 1][j - 1] + gain)) < 1e-9:
                pairs.append((i - 1, j - 1))
                i, j = i - 1, j - 1
                continue
        if i > 0 and abs(dp[i][j] - dp[i - 1][j]) < 1e-9:
            pairs.append((i - 1, None))
            i -= 1
            continue
        pairs.append((None, j - 1))
        j -= 1

    pairs.reverse()
    return pairs


def _content_lines(page: ParsedPage) -> list[TextLine]:
    """页面里参与比对的正文行（去掉页码等噪声）。

    ⚠️ 过滤必须对两侧一致，否则「一侧有页码、一侧没有」会被当成内容差异。
    """
    return [line for line in page.lines if not is_ignored(line.text)]


def _page_signature(page: ParsedPage) -> str:
    """页签名：正文折叠后拼起来，用于页配对。"""
    joined = " ".join(fold(line.char_text) for line in _content_lines(page))
    return joined[:_SIGNATURE_LIMIT]
