//! 文本归一化与降噪 —— 与 `server/app/diff/text.py` 行为对齐。

use std::collections::HashMap;
use std::sync::OnceLock;

use regex::Regex;
use unicode_normalization::UnicodeNormalization;

fn ignore_patterns() -> &'static Vec<Regex> {
    static PATTERNS: OnceLock<Vec<Regex>> = OnceLock::new();
    PATTERNS.get_or_init(|| {
        vec![
            Regex::new(r"^第\s*\d+\s*页(?:\s*[/，,]\s*共\s*\d+\s*页)?$").unwrap(),
            Regex::new(r"^[-—–\s]*\d{1,3}[-—–\s]*$").unwrap(),
            Regex::new(r"^[-—–\s]*共\s*\d{1,3}\s*页[-—–\s]*$").unwrap(),
            Regex::new(r"(?i)^page\s*\d+(?:\s*(?:of|/)\s*\d+)?$").unwrap(),
        ]
    })
}

/// 全角→半角、去零宽、压缩空白。用于展示。
pub fn normalize(text: &str) -> String {
    let folded: String = text.nfkc().collect();
    let cleaned: String = folded
        .chars()
        .filter(|c| !matches!(c, '\u{200b}' | '\u{200c}' | '\u{200d}' | '\u{2060}' | '\u{feff}'))
        .map(|c| if c == '\u{00a0}' { ' ' } else { c })
        .collect();
    let collapsed = Regex::new(r"\s+").unwrap().replace_all(&cleaned, " ");
    collapsed.trim().to_string()
}

/// 压掉所有空白，得到比较键。
pub fn fold(text: &str) -> String {
    normalize(text)
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect()
}

/// 整行是否属于该忽略的噪声（页码等）。
pub fn is_ignored(text: &str) -> bool {
    let stripped = normalize(text);
    ignore_patterns().iter().any(|p| p.is_match(&stripped))
}

/// 两个片段归一化之后是否等价。
pub fn same_after_normalize(left: &str, right: &str) -> bool {
    fold(left) == fold(right)
}

/// 0-1 的相似度。入参应当是 fold() 之后的比较键。
///
/// 与 rapidfuzz.fuzz.ratio 对齐：`100 * 2 * LCS / (len1 + len2)`。
pub fn similarity(left: &str, right: &str) -> f64 {
    if left.is_empty() && right.is_empty() {
        return 1.0;
    }
    if left.is_empty() || right.is_empty() {
        return 0.0;
    }
    let a: Vec<char> = left.chars().collect();
    let b: Vec<char> = right.chars().collect();
    let lcs = lcs_len(&a, &b);
    (2.0 * lcs as f64) / ((a.len() + b.len()) as f64)
}

/// 位并行 LCS（Allison-Dix / Hyyrö），复杂度 O(n*m/64)。
fn lcs_len(a: &[char], b: &[char]) -> usize {
    if a.is_empty() || b.is_empty() {
        return 0;
    }
    let m = b.len();
    let words = (m + 63) / 64;
    let mut masks: HashMap<char, Vec<u64>> = HashMap::new();
    for (j, &ch) in b.iter().enumerate() {
        let mask = masks.entry(ch).or_insert_with(|| vec![0u64; words]);
        mask[j / 64] |= 1u64 << (j % 64);
    }

    let mut s = vec![0u64; words];
    let mut x = vec![0u64; words];
    let mut y = vec![0u64; words];
    let mut sub = vec![0u64; words];

    for &ch in a {
        let Some(mask) = masks.get(&ch) else {
            // 没有匹配字符：S 不变（x = S, y = S<<1|1, x & !(x-y) 仍为 S）
            continue;
        };
        for i in 0..words {
            x[i] = s[i] | mask[i];
        }
        // y = (s << 1) | 1
        let mut carry = 1u64;
        for i in 0..words {
            let next_carry = s[i] >> 63;
            y[i] = (s[i] << 1) | carry;
            carry = next_carry;
        }
        // sub = x - y (multi-word borrow)
        let mut borrow = 0u64;
        for i in 0..words {
            let (d1, b1) = x[i].overflowing_sub(y[i]);
            let (d2, b2) = d1.overflowing_sub(borrow);
            sub[i] = d2;
            borrow = (b1 as u64) | (b2 as u64);
        }
        for i in 0..words {
            s[i] = x[i] & !sub[i];
        }
    }

    // 最后一个 word 的高位无效位不参与 popcount
    s.iter()
        .enumerate()
        .map(|(i, &w)| {
            if i + 1 == words && m % 64 != 0 {
                (w & ((1u64 << (m % 64)) - 1)).count_ones() as usize
            } else {
                w.count_ones() as usize
            }
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lcs_dp(a: &str, b: &str) -> usize {
        let a: Vec<char> = a.chars().collect();
        let b: Vec<char> = b.chars().collect();
        let mut dp = vec![vec![0usize; b.len() + 1]; a.len() + 1];
        for i in 1..=a.len() {
            for j in 1..=b.len() {
                dp[i][j] = if a[i - 1] == b[j - 1] {
                    dp[i - 1][j - 1] + 1
                } else {
                    dp[i - 1][j].max(dp[i][j - 1])
                };
            }
        }
        dp[a.len()][b.len()]
    }

    #[test]
    fn lcs_matches_dp() {
        for (a, b) in [
            ("", ""),
            ("abc", "ac"),
            ("金额：100元", "金额: 100元"),
            ("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"),
            ("中文测试文本内容", "中文测试内容"),
        ] {
            let av: Vec<char> = a.chars().collect();
            let bv: Vec<char> = b.chars().collect();
            assert_eq!(lcs_len(&av, &bv), lcs_dp(a, b), "a={a} b={b}");
        }
    }

    #[test]
    fn fullwidth_change_is_not_a_diff() {
        assert!(same_after_normalize("金额：100元", "金额: 100元"));
    }

    #[test]
    fn page_number_is_ignored() {
        assert!(is_ignored("第 1 页 / 共 2 页"));
        assert!(is_ignored("1"));
        assert!(is_ignored("Page 3 of 10"));
        assert!(!is_ignored("金额：100元"));
    }
}
