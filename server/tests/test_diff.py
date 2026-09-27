"""差异引擎的单元测试。

全部用合成数据（手工构造 ParsedPage / TextLine），不依赖 PDF 文件，
所以既快又稳定。真实 PDF 的解析链路由 test_parser 那一层保证。

运行：
    cd server && ./.venv/bin/python -m pytest
"""

from __future__ import annotations

from app.diff import diff_documents
from app.diff.engine import LINE_PAIR_FLOOR
from app.parser.pdf import CharBox, ParsedPage, TextLine
from app.schema import DiffType


def make_line(
    text: str,
    top: float = 100.0,
    char_width: float = 10.0,
    chars_text: str | None = None,
) -> TextLine:
    """造一行等宽字符的文本，方便断言收窄后的 x 范围。

    `chars_text` 用来模拟 pdfplumber 的真实行为：显示文本里有空格，
    但 chars 列表里并没有对应的字符（空格是它自己插进去的）。
    """
    spelling = chars_text if chars_text is not None else text
    x0 = 50.0
    chars = [
        CharBox(text=ch, x0=x0 + i * char_width, x1=x0 + (i + 1) * char_width)
        for i, ch in enumerate(spelling)
    ]
    return TextLine(
        text=text,
        x0=x0,
        top=top,
        x1=x0 + len(spelling) * char_width,
        bottom=top + 14.0,
        chars=chars,
    )


def make_page(index: int, lines: list[TextLine]) -> ParsedPage:
    return ParsedPage(
        index=index,
        width_px=1240,
        height_px=1755,
        image_path=__import__("pathlib").Path(f"p{index}.png"),
        lines=lines,
    )


def page_of_text(index: int, *texts: str) -> ParsedPage:
    return make_page(index, [make_line(t, top=100.0 + i * 20) for i, t in enumerate(texts)])


# --------------------------------------------------------------------------- #
# 基础行为
# --------------------------------------------------------------------------- #


def test_identical_documents_produce_no_diff() -> None:
    old = [page_of_text(0, "甲方：A 公司", "金额：100 元")]
    new = [page_of_text(0, "甲方：A 公司", "金额：100 元")]

    result = diff_documents(old, new)

    assert result.total == 0
    assert result.old == [[]]
    assert result.new == [[]]


def test_modified_line_shares_pair_id_and_narrows_bbox() -> None:
    old = [page_of_text(0, "Price:100USD")]
    new = [page_of_text(0, "Price:120USD")]

    result = diff_documents(old, new)

    assert (result.additions, result.deletions, result.replacements) == (0, 0, 1)
    assert len(result.old[0]) == 1 and len(result.new[0]) == 1

    old_region, new_region = result.old[0][0], result.new[0][0]
    # 一对修改共享同一个 pairId —— 前端连线完全依赖这一点
    assert old_region.pair_id == new_region.pair_id
    assert old_region.diff_type is DiffType.MODIFIED
    assert new_region.diff_type is DiffType.MODIFIED

    # 只有下标 7 的 '0' → '2' 变了：x0 = 50 + 7 * 10 = 120，宽度 10
    # 而整行是 12 个字符、宽 120 —— 说明确实收窄了，不是整行标黄
    old_left, _, old_right, _ = old_region.bbox
    assert old_left == 120.0
    assert old_right == 130.0
    assert old_right - old_left == 10.0
    assert old_right - old_left < 12 * 10.0


def test_narrowing_uses_chars_not_display_text() -> None:
    """显示文本里的空格在 chars 里并不存在，偏移量必须按 chars 算。"""
    old_page = make_page(0, [make_line("Price: 100 USD", chars_text="Price:100USD")])
    new_page = make_page(0, [make_line("Price: 120 USD", chars_text="Price:120USD")])

    result = diff_documents([old_page], [new_page])

    assert result.replacements == 1
    old_left, _, old_right, _ = result.old[0][0].bbox
    # 收窄到一个字符宽，且落在整行范围内
    assert old_right - old_left == 10.0
    assert 50.0 <= old_left < old_right <= 50.0 + 12 * 10.0


def test_pure_insertion_still_emits_both_sides() -> None:
    """旧行里没有字符被替换（纯插入）时，旧侧也要给一个非空锚点框。"""
    old = [page_of_text(0, "Total: 100 USD")]
    new = [page_of_text(0, "Total: 1000 USD")]

    result = diff_documents(old, new)

    assert result.replacements == 1
    old_left, _, old_right, _ = result.old[0][0].bbox
    assert old_right > old_left  # 宽度不能是 0，否则前端画不出来


def test_added_line_only_on_new_side() -> None:
    old = [page_of_text(0, "第一条", "第三条")]
    new = [page_of_text(0, "第一条", "第二条", "第三条")]

    result = diff_documents(old, new)

    assert (result.additions, result.deletions, result.replacements) == (1, 0, 0)
    assert result.old[0] == []
    assert result.new[0][0].diff_type is DiffType.ADDED
    assert result.new[0][0].text == "第二条"


def test_removed_line_only_on_old_side() -> None:
    old = [page_of_text(0, "第一条", "第二条", "第三条")]
    new = [page_of_text(0, "第一条", "第三条")]

    result = diff_documents(old, new)

    assert (result.additions, result.deletions, result.replacements) == (0, 1, 0)
    assert result.new[0] == []
    assert result.old[0][0].diff_type is DiffType.REMOVED


# --------------------------------------------------------------------------- #
# 降噪
# --------------------------------------------------------------------------- #


def test_page_footer_is_ignored() -> None:
    """一侧有页码、另一侧没有，不该算差异。"""
    old = [page_of_text(0, "正文内容", "第 1 页 / 共 2 页")]
    new = [page_of_text(0, "正文内容")]

    assert diff_documents(old, new).total == 0


def test_bare_page_numbers_are_ignored() -> None:
    old = [page_of_text(0, "正文", "1")]
    new = [page_of_text(0, "正文", "2")]

    assert diff_documents(old, new).total == 0


def test_fullwidth_change_is_not_a_diff() -> None:
    """全角/半角、空格的差异属于导出噪声。"""
    old = [page_of_text(0, "金额：100元")]
    new = [page_of_text(0, "金额: 100元")]

    assert diff_documents(old, new).total == 0


def test_low_similarity_lines_are_split_not_paired() -> None:
    """相似度低于阈值时宁可拆成删除+新增，也不要错配成一条修改。"""
    old = [page_of_text(0, "AAAA BBBB CCCC")]
    new = [page_of_text(0, "XXXX YYYY ZZZZ")]

    result = diff_documents(old, new)

    assert result.replacements == 0
    assert (result.deletions, result.additions) == (1, 1)
    assert result.old[0][0].diff_type is DiffType.REMOVED
    assert result.new[0][0].diff_type is DiffType.ADDED


# --------------------------------------------------------------------------- #
# 页级对齐
# --------------------------------------------------------------------------- #


def test_multi_page_diffs_land_on_correct_page_index() -> None:
    old = [
        page_of_text(0, "第一页内容"),
        page_of_text(1, "第二页内容"),
    ]
    new = [
        page_of_text(0, "第一页内容"),
        page_of_text(1, "第二页内容（已修改）"),
    ]

    result = diff_documents(old, new)

    assert result.old[0] == [] and result.new[0] == []
    assert len(result.old[1]) == 1 and len(result.new[1]) == 1
    assert result.replacements == 1


def test_inserted_page_is_all_added_and_keeps_alignment() -> None:
    """中间插一页：新页整体 added，最后一页仍应与旧页正确配对。"""
    old = [
        page_of_text(0, "合同正文第一页"),
        page_of_text(1, "合同正文第二页"),
    ]
    new = [
        page_of_text(0, "合同正文第一页"),
        page_of_text(1, "补充协议：全新的一页内容，与前后都不相似"),
        page_of_text(2, "合同正文第二页"),
    ]

    result = diff_documents(old, new)

    # 旧文档没有差异；新文档只有中间那页有 added
    assert result.old == [[], []]
    assert result.new[0] == []
    assert result.new[2] == []
    assert len(result.new[1]) == 1
    assert result.new[1][0].diff_type is DiffType.ADDED
    assert result.additions == 1


def test_deleted_page_is_all_removed() -> None:
    old = [
        page_of_text(0, "合同正文第一页"),
        page_of_text(1, "附件：与正文完全不相似的内容"),
        page_of_text(2, "合同正文第二页"),
    ]
    new = [
        page_of_text(0, "合同正文第一页"),
        page_of_text(1, "合同正文第二页"),
    ]

    result = diff_documents(old, new)

    assert result.new == [[], []]
    assert result.old[0] == [] and result.old[2] == []
    assert len(result.old[1]) == 1
    assert result.old[1][0].diff_type is DiffType.REMOVED
    assert result.deletions == 1


def test_threshold_is_configurable_and_sane() -> None:
    """阈值本身要落在合理区间，否则配对行为会整体失真。"""
    assert 0.0 < LINE_PAIR_FLOOR < 1.0
