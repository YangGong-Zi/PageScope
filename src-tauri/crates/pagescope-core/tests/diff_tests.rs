use std::path::PathBuf;

use pagescope_core::diff::engine::LINE_PAIR_FLOOR;
use pagescope_core::diff::{diff_documents, DiffResult};
use pagescope_core::parser::{CharBox, ParsedPage, TextLine};
use pagescope_core::schema::DiffType;

fn make_line(text: &str, top: f64, char_width: f64, chars_text: Option<&str>) -> TextLine {
    let spelling = chars_text.unwrap_or(text);
    let x0 = 50.0;
    let chars = spelling
        .chars()
        .enumerate()
        .map(|(i, ch)| CharBox {
            text: ch.to_string(),
            x0: x0 + i as f64 * char_width,
            x1: x0 + (i + 1) as f64 * char_width,
        })
        .collect();
    TextLine {
        text: text.to_string(),
        x0,
        top,
        x1: x0 + spelling.chars().count() as f64 * char_width,
        bottom: top + 14.0,
        font: String::new(),
        size: 0.0,
        chars,
    }
}

fn make_page(index: usize, lines: Vec<TextLine>) -> ParsedPage {
    ParsedPage {
        index,
        width_px: 1240,
        height_px: 1755,
        image_path: PathBuf::from(format!("p{index}.png")),
        lines,
        is_scanned: false,
    }
}

fn page_of_text(index: usize, texts: &[&str]) -> ParsedPage {
    let lines = texts
        .iter()
        .enumerate()
        .map(|(i, t)| make_line(t, 100.0 + i as f64 * 20.0, 10.0, None))
        .collect();
    make_page(index, lines)
}

fn assert_counts(result: &DiffResult, additions: usize, deletions: usize, replacements: usize) {
    assert_eq!(
        (result.additions, result.deletions, result.replacements),
        (additions, deletions, replacements)
    );
}

#[test]
fn identical_documents_produce_no_diff() {
    let old = vec![page_of_text(0, &["甲方：A 公司", "金额：100 元"])];
    let new = vec![page_of_text(0, &["甲方：A 公司", "金额：100 元"])];
    let result = diff_documents(&old, &new);
    assert_eq!(result.total(), 0);
    assert!(result.old[0].is_empty());
    assert!(result.new[0].is_empty());
}

#[test]
fn modified_line_shares_pair_id_and_narrows_bbox() {
    let old = vec![page_of_text(0, &["Price:100USD"])];
    let new = vec![page_of_text(0, &["Price:120USD"])];
    let result = diff_documents(&old, &new);
    assert_counts(&result, 0, 0, 1);
    let old_region = &result.old[0][0];
    let new_region = &result.new[0][0];
    assert_eq!(old_region.pair_id, new_region.pair_id);
    assert_eq!(old_region.diff_type, DiffType::Modified);
    assert_eq!(new_region.diff_type, DiffType::Modified);
    let (old_left, _, old_right, _) = old_region.bbox;
    assert_eq!(old_left, 120.0);
    assert_eq!(old_right, 130.0);
    assert!(old_right - old_left < 12.0 * 10.0);
}

#[test]
fn narrowing_uses_chars_not_display_text() {
    let old = vec![make_page(
        0,
        vec![make_line("Price: 100 USD", 100.0, 10.0, Some("Price:100USD"))],
    )];
    let new = vec![make_page(
        0,
        vec![make_line("Price: 120 USD", 100.0, 10.0, Some("Price:120USD"))],
    )];
    let result = diff_documents(&old, &new);
    assert_eq!(result.replacements, 1);
    let (l, _, r, _) = result.old[0][0].bbox;
    assert_eq!(r - l, 10.0);
    assert!(50.0 <= l && l < r && r <= 50.0 + 12.0 * 10.0);
}

#[test]
fn pure_insertion_still_emits_both_sides() {
    let old = vec![page_of_text(0, &["Total: 100 USD"])];
    let new = vec![page_of_text(0, &["Total: 1000 USD"])];
    let result = diff_documents(&old, &new);
    assert_eq!(result.replacements, 1);
    let (l, _, r, _) = result.old[0][0].bbox;
    assert!(r > l);
}

#[test]
fn added_line_only_on_new_side() {
    let old = vec![page_of_text(0, &["第一条", "第三条"])];
    let new = vec![page_of_text(0, &["第一条", "第二条", "第三条"])];
    let result = diff_documents(&old, &new);
    assert_counts(&result, 1, 0, 0);
    assert!(result.old[0].is_empty());
    assert_eq!(result.new[0][0].diff_type, DiffType::Added);
    assert_eq!(result.new[0][0].text, "第二条");
}

#[test]
fn removed_line_only_on_old_side() {
    let old = vec![page_of_text(0, &["第一条", "第二条", "第三条"])];
    let new = vec![page_of_text(0, &["第一条", "第三条"])];
    let result = diff_documents(&old, &new);
    assert_counts(&result, 0, 1, 0);
    assert!(result.new[0].is_empty());
    assert_eq!(result.old[0][0].diff_type, DiffType::Removed);
}

#[test]
fn page_footer_is_ignored() {
    let old = vec![page_of_text(0, &["正文内容", "第 1 页 / 共 2 页"])];
    let new = vec![page_of_text(0, &["正文内容"])];
    assert_eq!(diff_documents(&old, &new).total(), 0);
}

#[test]
fn bare_page_numbers_are_ignored() {
    let old = vec![page_of_text(0, &["正文", "1"])];
    let new = vec![page_of_text(0, &["正文", "2"])];
    assert_eq!(diff_documents(&old, &new).total(), 0);
}

#[test]
fn fullwidth_change_is_not_a_diff() {
    let old = vec![page_of_text(0, &["金额：100元"])];
    let new = vec![page_of_text(0, &["金额: 100元"])];
    assert_eq!(diff_documents(&old, &new).total(), 0);
}

#[test]
fn low_similarity_lines_are_split_not_paired() {
    let old = vec![page_of_text(0, &["AAAA BBBB CCCC"])];
    let new = vec![page_of_text(0, &["XXXX YYYY ZZZZ"])];
    let result = diff_documents(&old, &new);
    assert_eq!(result.replacements, 0);
    assert_eq!((result.deletions, result.additions), (1, 1));
    assert_eq!(result.old[0][0].diff_type, DiffType::Removed);
    assert_eq!(result.new[0][0].diff_type, DiffType::Added);
}

#[test]
fn multi_page_diffs_land_on_correct_page_index() {
    let old = vec![
        page_of_text(0, &["第一页内容"]),
        page_of_text(1, &["第二页内容"]),
    ];
    let new = vec![
        page_of_text(0, &["第一页内容"]),
        page_of_text(1, &["第二页内容（已修改）"]),
    ];
    let result = diff_documents(&old, &new);
    assert!(result.old[0].is_empty() && result.new[0].is_empty());
    assert_eq!(result.old[1].len(), 1);
    assert_eq!(result.new[1].len(), 1);
    assert_eq!(result.replacements, 1);
}

#[test]
fn inserted_page_is_all_added_and_keeps_alignment() {
    let old = vec![
        page_of_text(0, &["合同正文第一页"]),
        page_of_text(1, &["合同正文第二页"]),
    ];
    let new = vec![
        page_of_text(0, &["合同正文第一页"]),
        page_of_text(1, &["补充协议：全新的一页内容，与前后都不相似"]),
        page_of_text(2, &["合同正文第二页"]),
    ];
    let result = diff_documents(&old, &new);
    assert!(result.old.iter().all(|p| p.is_empty()));
    assert!(result.new[0].is_empty());
    assert!(result.new[2].is_empty());
    assert_eq!(result.new[1].len(), 1);
    assert_eq!(result.new[1][0].diff_type, DiffType::Added);
    assert_eq!(result.additions, 1);
}

#[test]
fn deleted_page_is_all_removed() {
    let old = vec![
        page_of_text(0, &["合同正文第一页"]),
        page_of_text(1, &["附件：与正文完全不相似的内容"]),
        page_of_text(2, &["合同正文第二页"]),
    ];
    let new = vec![
        page_of_text(0, &["合同正文第一页"]),
        page_of_text(1, &["合同正文第二页"]),
    ];
    let result = diff_documents(&old, &new);
    assert!(result.new.iter().all(|p| p.is_empty()));
    assert!(result.old[0].is_empty() && result.old[2].is_empty());
    assert_eq!(result.old[1].len(), 1);
    assert_eq!(result.old[1][0].diff_type, DiffType::Removed);
    assert_eq!(result.deletions, 1);
}

#[test]
fn threshold_is_configurable_and_sane() {
    assert!(0.0 < LINE_PAIR_FLOOR && LINE_PAIR_FLOOR < 1.0);
}
