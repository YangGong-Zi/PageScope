//! 差异引擎主流程 —— 与 `server/app/diff/engine.py` 对齐。

use std::collections::HashMap;
use std::hash::Hash;

use crate::parser::{ParsedPage, TextLine};
use crate::schema::DiffType;

use super::text::{fold, is_ignored, normalize, same_after_normalize, similarity};

pub const PAGE_PAIR_FLOOR: f64 = 0.35;
pub const LINE_PAIR_FLOOR: f64 = 0.45;
const SIGNATURE_LIMIT: usize = 8000;

#[derive(Debug, Clone, PartialEq)]
pub struct RegionPt {
    pub text: String,
    pub bbox: (f64, f64, f64, f64),
    pub diff_type: DiffType,
    pub pair_id: String,
}

#[derive(Debug, Clone, Default)]
pub struct DiffResult {
    pub old: Vec<Vec<RegionPt>>,
    pub new: Vec<Vec<RegionPt>>,
    pub additions: usize,
    pub deletions: usize,
    pub replacements: usize,
}

impl DiffResult {
    pub fn total(&self) -> usize {
        self.additions + self.deletions + self.replacements
    }
}

struct PairIds {
    n: usize,
}

impl PairIds {
    fn new() -> Self {
        Self { n: 0 }
    }
    fn next(&mut self) -> String {
        self.n += 1;
        format!("d{:05}", self.n)
    }
}

pub fn diff_documents(old_pages: &[ParsedPage], new_pages: &[ParsedPage]) -> DiffResult {
    let mut result = DiffResult {
        old: vec![Vec::new(); old_pages.len()],
        new: vec![Vec::new(); new_pages.len()],
        ..Default::default()
    };
    let mut ids = PairIds::new();

    let old_sigs: Vec<String> = old_pages.iter().map(page_signature).collect();
    let new_sigs: Vec<String> = new_pages.iter().map(page_signature).collect();

    for (old_index, new_index) in align(&old_sigs, &new_sigs, |a, b| similarity(a, b), PAGE_PAIR_FLOOR) {
        match (old_index, new_index) {
            (None, Some(ni)) => {
                for line in content_lines(&new_pages[ni]) {
                    let pid = ids.next();
                    result.new[ni].push(line_region(line, DiffType::Added, pid));
                    result.additions += 1;
                }
            }
            (Some(oi), None) => {
                for line in content_lines(&old_pages[oi]) {
                    let pid = ids.next();
                    result.old[oi].push(line_region(line, DiffType::Removed, pid));
                    result.deletions += 1;
                }
            }
            (Some(oi), Some(ni)) => {
                diff_page(
                    &content_lines(&old_pages[oi]),
                    &content_lines(&new_pages[ni]),
                    &mut result,
                    oi,
                    ni,
                    &mut ids,
                );
            }
            (None, None) => {}
        }
    }
    result
}

fn diff_page(
    old_lines: &[&TextLine],
    new_lines: &[&TextLine],
    result: &mut DiffResult,
    old_index: usize,
    new_index: usize,
    ids: &mut PairIds,
) {
    let old_keys: Vec<String> = old_lines.iter().map(|l| fold(&l.char_text())).collect();
    let new_keys: Vec<String> = new_lines.iter().map(|l| fold(&l.char_text())).collect();

    for op in sequence_opcodes(&old_keys, &new_keys) {
        match op.tag {
            OpTag::Equal => {}
            OpTag::Delete => {
                for line in &old_lines[op.i1..op.i2] {
                    let pid = ids.next();
                    result.old[old_index].push(line_region(line, DiffType::Removed, pid));
                    result.deletions += 1;
                }
            }
            OpTag::Insert => {
                for line in &new_lines[op.j1..op.j2] {
                    let pid = ids.next();
                    result.new[new_index].push(line_region(line, DiffType::Added, pid));
                    result.additions += 1;
                }
            }
            OpTag::Replace => {
                diff_block(
                    &old_lines[op.i1..op.i2],
                    &new_lines[op.j1..op.j2],
                    result,
                    old_index,
                    new_index,
                    ids,
                );
            }
        }
    }
}

fn diff_block(
    old_block: &[&TextLine],
    new_block: &[&TextLine],
    result: &mut DiffResult,
    old_index: usize,
    new_index: usize,
    ids: &mut PairIds,
) {
    for (i, j) in align(old_block, new_block, |left, right| {
        similarity(&fold(&left.char_text()), &fold(&right.char_text()))
    }, LINE_PAIR_FLOOR) {
        match (i, j) {
            (None, Some(j)) => {
                let pid = ids.next();
                result.new[new_index].push(line_region(new_block[j], DiffType::Added, pid));
                result.additions += 1;
            }
            (Some(i), None) => {
                let pid = ids.next();
                result.old[old_index].push(line_region(old_block[i], DiffType::Removed, pid));
                result.deletions += 1;
            }
            (Some(i), Some(j)) => {
                let pair_id = ids.next();
                if let Some((old_region, new_region)) =
                    refine_pair(old_block[i], new_block[j], &pair_id)
                {
                    result.old[old_index].push(old_region);
                    result.new[new_index].push(new_region);
                    result.replacements += 1;
                }
            }
            (None, None) => {}
        }
    }
}

fn refine_pair(
    old_line: &TextLine,
    new_line: &TextLine,
    pair_id: &str,
) -> Option<(RegionPt, RegionPt)> {
    let old_text = old_line.char_text();
    let new_text = new_line.char_text();

    let old_chars: Vec<char> = old_text.chars().collect();
    let new_chars: Vec<char> = new_text.chars().collect();

    let mut old_spans: Vec<(usize, usize)> = Vec::new();
    let mut new_spans: Vec<(usize, usize)> = Vec::new();
    for op in sequence_opcodes(&old_chars, &new_chars) {
        if op.tag == OpTag::Equal {
            continue;
        }
        old_spans.push(resolve_span(op.i1, op.i2, old_chars.len()));
        new_spans.push(resolve_span(op.j1, op.j2, new_chars.len()));
    }
    if old_spans.is_empty() {
        return None;
    }

    let old_changed: String = old_spans
        .iter()
        .flat_map(|&(s, e)| old_chars[s..e].iter())
        .collect();
    let new_changed: String = new_spans
        .iter()
        .flat_map(|&(s, e)| new_chars[s..e].iter())
        .collect();
    if same_after_normalize(&old_changed, &new_changed) {
        return None;
    }

    Some((
        span_region(old_line, &old_spans, DiffType::Modified, pair_id),
        span_region(new_line, &new_spans, DiffType::Modified, pair_id),
    ))
}

fn resolve_span(start: usize, end: usize, total: usize) -> (usize, usize) {
    if end > start {
        return (start, end);
    }
    if total == 0 {
        return (0, 0);
    }
    if start >= total {
        return (total - 1, total);
    }
    (start, start + 1)
}

fn span_region(
    line: &TextLine,
    spans: &[(usize, usize)],
    diff_type: DiffType,
    pair_id: &str,
) -> RegionPt {
    let mut x0 = line.x0;
    let mut x1 = line.x1;
    if !line.chars.is_empty() {
        let mut min_x0 = f64::INFINITY;
        let mut max_x1 = f64::NEG_INFINITY;
        let mut any = false;
        for &(start, end) in spans {
            let from = start.min(line.chars.len());
            let to = end.min(line.chars.len());
            for ch in &line.chars[from..to] {
                min_x0 = min_x0.min(ch.x0);
                max_x1 = max_x1.max(ch.x1);
                any = true;
            }
        }
        if any {
            x0 = min_x0;
            x1 = max_x1;
        }
    }
    RegionPt {
        text: normalize(&line.text),
        bbox: (x0, line.top, x1, line.bottom),
        diff_type,
        pair_id: pair_id.to_string(),
    }
}

fn line_region(line: &TextLine, diff_type: DiffType, pair_id: String) -> RegionPt {
    RegionPt {
        text: normalize(&line.text),
        bbox: (line.x0, line.top, line.x1, line.bottom),
        diff_type,
        pair_id,
    }
}

/// Needleman-Wunsch 对齐。
pub fn align<T, F>(
    left: &[T],
    right: &[T],
    score: F,
    floor: f64,
) -> Vec<(Option<usize>, Option<usize>)>
where
    F: Fn(&T, &T) -> f64,
{
    let n = left.len();
    let m = right.len();
    if n > 0 && m == 0 {
        return (0..n).map(|i| (Some(i), None)).collect();
    }
    if m > 0 && n == 0 {
        return (0..m).map(|j| (None, Some(j))).collect();
    }
    if n == 0 && m == 0 {
        return Vec::new();
    }

    let mut dp = vec![vec![0.0f64; m + 1]; n + 1];
    for i in 1..=n {
        for j in 1..=m {
            let gain = score(&left[i - 1], &right[j - 1]) - floor;
            let mut best = dp[i - 1][j - 1] + gain;
            if dp[i - 1][j] > best {
                best = dp[i - 1][j];
            }
            if dp[i][j - 1] > best {
                best = dp[i][j - 1];
            }
            dp[i][j] = best;
        }
    }

    let mut pairs = Vec::new();
    let mut i = n;
    let mut j = m;
    while i > 0 || j > 0 {
        if i > 0 && j > 0 {
            let gain = score(&left[i - 1], &right[j - 1]) - floor;
            if (dp[i][j] - (dp[i - 1][j - 1] + gain)).abs() < 1e-9 {
                pairs.push((Some(i - 1), Some(j - 1)));
                i -= 1;
                j -= 1;
                continue;
            }
        }
        if i > 0 && (dp[i][j] - dp[i - 1][j]).abs() < 1e-9 {
            pairs.push((Some(i - 1), None));
            i -= 1;
            continue;
        }
        pairs.push((None, Some(j - 1)));
        j -= 1;
    }
    pairs.reverse();
    pairs
}

fn content_lines(page: &ParsedPage) -> Vec<&TextLine> {
    page.lines
        .iter()
        .filter(|line| !is_ignored(&line.text))
        .collect()
}

fn page_signature(page: &ParsedPage) -> String {
    let joined = content_lines(page)
        .iter()
        .map(|line| fold(&line.char_text()))
        .collect::<Vec<_>>()
        .join(" ");
    joined.chars().take(SIGNATURE_LIMIT).collect()
}

// --------------------------------------------------------------------------- //
// SequenceMatcher port
// --------------------------------------------------------------------------- //

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpTag {
    Replace,
    Delete,
    Insert,
    Equal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Opcode {
    pub tag: OpTag,
    pub i1: usize,
    pub i2: usize,
    pub j1: usize,
    pub j2: usize,
}

/// 等价于 Python `difflib.SequenceMatcher(None, a, b, autojunk=False).get_opcodes()`。
pub fn sequence_opcodes<T: Eq + Hash>(a: &[T], b: &[T]) -> Vec<Opcode> {
    let mut b2j: HashMap<&T, Vec<usize>> = HashMap::new();
    for (j, item) in b.iter().enumerate() {
        b2j.entry(item).or_default().push(j);
    }

    let mut queue: Vec<(usize, usize, usize, usize)> = vec![(0, a.len(), 0, b.len())];
    let mut matching_blocks: Vec<(usize, usize, usize)> = Vec::new();

    while let Some((alo, ahi, blo, bhi)) = queue.pop() {
        let (i, j, k) = find_longest_match(a, b, &b2j, alo, ahi, blo, bhi);
        if k > 0 {
            matching_blocks.push((i, j, k));
            if alo < i && blo < j {
                queue.push((alo, i, blo, j));
            }
            if i + k < ahi && j + k < bhi {
                queue.push((i + k, ahi, j + k, bhi));
            }
        }
    }
    matching_blocks.sort_unstable();

    // 合并相邻块 —— 与 Python get_matching_blocks 保持一致
    let mut non_adjacent: Vec<(usize, usize, usize)> = Vec::new();
    let mut i1 = 0;
    let mut j1 = 0;
    let mut k1 = 0;
    for (i2, j2, k2) in matching_blocks {
        if i1 + k1 == i2 && j1 + k1 == j2 {
            k1 += k2;
        } else {
            if k1 > 0 {
                non_adjacent.push((i1, j1, k1));
            }
            i1 = i2;
            j1 = j2;
            k1 = k2;
        }
    }
    if k1 > 0 {
        non_adjacent.push((i1, j1, k1));
    }
    non_adjacent.push((a.len(), b.len(), 0));

    let mut opcodes = Vec::new();
    let mut i = 0usize;
    let mut j = 0usize;
    for (ai, bj, size) in non_adjacent {
        let mut tag = None;
        if i < ai && j < bj {
            tag = Some(OpTag::Replace);
        } else if i < ai {
            tag = Some(OpTag::Delete);
        } else if j < bj {
            tag = Some(OpTag::Insert);
        }
        if let Some(tag) = tag {
            opcodes.push(Opcode { tag, i1: i, i2: ai, j1: j, j2: bj });
        }
        i = ai + size;
        j = bj + size;
        if size > 0 {
            opcodes.push(Opcode {
                tag: OpTag::Equal,
                i1: ai,
                i2: ai + size,
                j1: bj,
                j2: bj + size,
            });
        }
    }
    opcodes
}

fn find_longest_match<T: Eq + Hash>(
    a: &[T],
    b: &[T],
    b2j: &HashMap<&T, Vec<usize>>,
    alo: usize,
    ahi: usize,
    blo: usize,
    bhi: usize,
) -> (usize, usize, usize) {
    let mut best_i = alo;
    let mut best_j = blo;
    let mut best_size = 0usize;

    let mut j2len: HashMap<usize, usize> = HashMap::new();
    for i in alo..ahi {
        let mut new_j2len: HashMap<usize, usize> = HashMap::new();
        if let Some(indices) = b2j.get(&a[i]) {
            for &j in indices {
                if j < blo {
                    continue;
                }
                if j >= bhi {
                    break;
                }
                let k = j2len.get(&j.saturating_sub(1)).copied().unwrap_or(0) + 1;
                new_j2len.insert(j, k);
                if k > best_size {
                    best_i = i + 1 - k;
                    best_j = j + 1 - k;
                    best_size = k;
                }
            }
        }
        j2len = new_j2len;
    }

    while best_i > alo && best_j > blo && a[best_i - 1] == b[best_j - 1] {
        best_i -= 1;
        best_j -= 1;
        best_size += 1;
    }
    while best_i + best_size < ahi
        && best_j + best_size < bhi
        && a[best_i + best_size] == b[best_j + best_size]
    {
        best_size += 1;
    }

    (best_i, best_j, best_size)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opcodes_basic() {
        let a: Vec<char> = "Price:100USD".chars().collect();
        let b: Vec<char> = "Price:120USD".chars().collect();
        let ops = sequence_opcodes(&a, &b);
        assert!(ops.iter().any(|o| o.tag == OpTag::Replace || o.tag == OpTag::Insert || o.tag == OpTag::Delete));
        let equal: usize = ops.iter().filter(|o| o.tag == OpTag::Equal).map(|o| o.i2 - o.i1).sum();
        assert_eq!(equal, 11);
    }

    #[test]
    fn opcodes_handles_empty() {
        let a: Vec<char> = vec![];
        let b: Vec<char> = "abc".chars().collect();
        let ops = sequence_opcodes(&a, &b);
        assert_eq!(ops, vec![Opcode { tag: OpTag::Insert, i1: 0, i2: 0, j1: 0, j2: 3 }]);
    }
}
