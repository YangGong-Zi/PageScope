//! PDF 解析 POC 测试。
//!
//! 需要本机有 PDFium 动态库并设置：
//!   PAGESCOPE_PDFIUM_PATH=/path/to/libpdfium.dylib
//!   PAGESCOPE_PDF_SAMPLE=/path/to/sample.pdf
//!
//! 运行：
//!   cargo test -p pagescope-core --test pdf_poc -- --nocapture --ignored

use std::path::Path;

use pagescope_core::parser::PdfParser;

#[test]
#[ignore]
fn parse_sample_pdf() {
    let pdf = std::env::var("PAGESCOPE_PDF_SAMPLE").expect("set PAGESCOPE_PDF_SAMPLE");

    let out = tempfile::tempdir().unwrap();
    let parser = PdfParser::new(150);
    let pages = parser.parse(Path::new(&pdf), out.path(), "old").unwrap();

    println!("pages={}", pages.len());
    for page in &pages {
        println!(
            "page {} {}x{} scanned={} lines={}",
            page.index,
            page.width_px,
            page.height_px,
            page.is_scanned,
            page.lines.len()
        );
        for line in &page.lines {
            println!(
                "  top={:.2} bottom={:.2} x0={:.2} x1={:.2} text={:?} chars={}",
                line.top,
                line.bottom,
                line.x0,
                line.x1,
                line.text,
                line.chars.len()
            );
        }
    }

    assert_eq!(pages.len(), 1);
    assert!(!pages[0].lines.is_empty());
    assert!(pages[0].lines.iter().any(|l| l.text.contains("Hello Contract 100 USD")));
    assert!(pages[0].lines.iter().any(|l| l.text.contains("Amount: 100 USD")));
    assert!(pages[0].lines.iter().any(|l| l.text.contains("Signed: Alice")));
    assert!(pages[0].lines[0].chars.len() > 5);
    assert!(pages[0].image_path.is_file());
}
