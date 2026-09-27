"""文本归一化与降噪 —— 差异引擎的「同一化」层。

为什么单独一层：同一份合同经不同工具导出的 PDF，全角/半角、零宽字符、
空格插入规则都可能不一样。不做归一化的话，一行只改了一个数字，
也会因为「标点全半角不同」被连坐成整行替换。
"""

from __future__ import annotations

import re
import unicodedata

from rapidfuzz import fuzz

# 零宽字符：导出的 PDF 里经常混进来，肉眼看不见但会让两行不相等
_ZERO_WIDTH = dict.fromkeys(map(ord, "\u200b\u200c\u200d\u2060\ufeff"), None)

# 页眉页脚/页码这类「必然不同但不该报警」的行。
#
# ⚠️ 每条都是**整行匹配**。一旦放宽成部分匹配，正文里的数字也会被吃掉，
#    变成「明明改了金额却报无差异」——漏报比误报危险得多。
#    要加规则请只加「整行就是页码」这种形态。
_IGNORE_PATTERNS = (
    re.compile(r"^第\s*\d+\s*页(?:\s*[/，,]\s*共\s*\d+\s*页)?$"),
    re.compile(r"^[-—–\s]*\d{1,3}[-—–\s]*$"),
    re.compile(r"^[-—–\s]*共\s*\d{1,3}\s*页[-—–\s]*$"),
    re.compile(r"^page\s*\d+(?:\s*(?:of|/)\s*\d+)?$", re.IGNORECASE),
)


def normalize(text: str) -> str:
    """全角→半角、去零宽、压缩空白。用于展示。"""
    folded = unicodedata.normalize("NFKC", text)
    folded = folded.translate(_ZERO_WIDTH)
    folded = folded.replace("\u00a0", " ")
    return re.sub(r"\s+", " ", folded).strip()


def fold(text: str) -> str:
    """压掉所有空白，得到比较键。

    ⚠️ 只用于「相等/相似度」判断，**不要**拿返回值去做偏移量——
       空白被删掉之后，索引就和原文本对不上了。
    """
    return re.sub(r"\s+", "", normalize(text))


def is_ignored(text: str) -> bool:
    """整行是否属于该忽略的噪声（页码等）。"""
    stripped = normalize(text)
    return any(pattern.match(stripped) for pattern in _IGNORE_PATTERNS)


def same_after_normalize(left: str, right: str) -> bool:
    """两个片段归一化之后是否等价（只差全半角/空白/零宽）。"""
    return fold(left) == fold(right)


def similarity(left: str, right: str) -> float:
    """0-1 的相似度。入参应当是 fold() 之后的比较键。"""
    if not left and not right:
        return 1.0
    if not left or not right:
        return 0.0
    return fuzz.ratio(left, right) / 100.0
