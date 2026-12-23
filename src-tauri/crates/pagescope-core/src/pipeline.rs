//! 比对流水线：解析 → 页配对 → 行 diff / 像素 diff → 组装响应。

use std::path::Path;

use crate::diff::image::diff_images;
use crate::diff::{diff_documents, RegionPt};
use crate::history;
use crate::parser::image::{is_image_path, parse_image};
use crate::parser::{to_pixel_bbox, ParsedPage, PdfParser};
use crate::runtime::Runtime;
use crate::schema::{
    BoundingBox, DiffDocFieldBO, DiffRegion, DiffSummary, DocumentDiffData, DocumentPage, TaskData,
    TaskStatus,
};
use crate::workspace::task_dir;

pub fn run_pipeline(runtime: &Runtime, task_id: &str, old_path: &Path, new_path: &Path, dpi: u32) {
    if runtime.get_task(task_id).is_none() {
        return;
    }

    let old_is_image = is_image_path(old_path);
    let new_is_image = is_image_path(new_path);
    let kind = if old_is_image { "image" } else { "pdf" };

    let mut old_pages: Vec<ParsedPage> = Vec::new();
    let mut new_pages: Vec<ParsedPage> = Vec::new();
    let mut work = None;

    let outcome: Result<(), String> = (|| {
        runtime.update_task(task_id, |d| {
            d.status = TaskStatus::Processing;
            d.progress = 0.1;
        });

        let dir = task_dir(task_id, true).map_err(|e| e.to_string())?;
        work = Some(dir.clone());

        if old_is_image != new_is_image {
            return Err("暂不支持 PDF 与图片混合比对，请选择同类型的两个文件".to_string());
        }

        let (diff_result, scale) = if old_is_image {
            old_pages = parse_image(old_path, &dir.join("old"), "old").map_err(|e| e.to_string())?;
            runtime.update_task(task_id, |d| d.progress = 0.4);
            new_pages = parse_image(new_path, &dir.join("new"), "new").map_err(|e| e.to_string())?;
            runtime.update_task(task_id, |d| d.progress = 0.6);
            let result = diff_images(&old_pages, &new_pages).map_err(|e| e.to_string())?;
            (result, 1.0)
        } else {
            let parser = PdfParser::new(dpi);
            old_pages = parser.parse(old_path, &dir.join("old"), "old").map_err(|e| e.to_string())?;
            runtime.update_task(task_id, |d| d.progress = 0.5);
            new_pages = parser.parse(new_path, &dir.join("new"), "new").map_err(|e| e.to_string())?;
            runtime.update_task(task_id, |d| d.progress = 0.7);
            let result = diff_documents(&old_pages, &new_pages);
            (result, parser.scale())
        };

        runtime.update_task(task_id, |d| d.progress = 0.9);

        let old_doc = to_document(
            &old_path
                .file_name()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default(),
            &old_pages,
            task_id,
            "old",
            &diff_result.old,
            scale,
        );
        let new_doc = to_document(
            &new_path
                .file_name()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default(),
            &new_pages,
            task_id,
            "new",
            &diff_result.new,
            scale,
        );

        let summary = DiffSummary {
            total_diffs: diff_result.total(),
            additions: diff_result.additions,
            deletions: diff_result.deletions,
            replacements: diff_result.replacements,
        };
        runtime.update_task(task_id, |d| {
            d.render_data = Some(DiffDocFieldBO {
                old: old_doc,
                new: new_doc,
                summary: summary.clone(),
            });
            d.progress = 1.0;
            d.status = TaskStatus::Success;
        });

        history::record_comparison(
            task_id,
            old_path,
            new_path,
            kind,
            TaskStatus::Success,
            old_pages.len(),
            new_pages.len(),
            summary,
            None,
        );
        Ok(())
    })();

    if let Err(message) = outcome {
        runtime.update_task(task_id, |d| {
            d.status = TaskStatus::Failed;
            d.error = Some(message.clone());
        });
        eprintln!("{message}");
        history::record_comparison(
            task_id,
            old_path,
            new_path,
            kind,
            TaskStatus::Failed,
            old_pages.len(),
            new_pages.len(),
            DiffSummary::default(),
            Some(message),
        );
    }

    if work.is_some() {
        if let Some(data) = runtime.get_task(task_id) {
            let path = work.unwrap().join("task.json");
            match serde_json::to_string(&data) {
                Ok(json) => {
                    if let Err(e) = std::fs::write(&path, json) {
                        eprintln!("⚠️  写入比对结果失败：{e}");
                    }
                }
                Err(e) => eprintln!("⚠️  写入比对结果失败：{e}"),
            }
        }
    }
}

fn to_document(
    name: &str,
    pages: &[ParsedPage],
    task_id: &str,
    side: &str,
    regions: &[Vec<RegionPt>],
    scale: f64,
) -> DocumentDiffData {
    let mut out_pages = Vec::with_capacity(pages.len());
    for (index, page) in pages.iter().enumerate() {
        let page_regions = regions.get(index).map(|v| v.as_slice()).unwrap_or(&[]);
        let diffs = page_regions
            .iter()
            .map(|region| {
                let (x0, top, x1, bottom) = region.bbox;
                DiffRegion {
                    page: (page.index + 1) as u32,
                    text: region.text.clone(),
                    bbox: to_pixel_bbox_with(x0, top, x1, bottom, scale),
                    diff_type: region.diff_type,
                    pair_id: region.pair_id.clone(),
                    conf: None,
                }
            })
            .collect::<Vec<_>>();
        let image_name = page
            .image_path
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        out_pages.push(DocumentPage {
            page: (page.index + 1) as u32,
            image: format!("/images/{task_id}/{side}/{image_name}"),
            width: page.width_px,
            height: page.height_px,
            diffs,
            total_bbox_count: page_regions.len(),
            uuid: String::new(),
        });
    }
    DocumentDiffData {
        name: name.to_string(),
        pages: out_pages,
    }
}

fn to_pixel_bbox_with(x0: f64, top: f64, x1: f64, bottom: f64, scale: f64) -> BoundingBox {
    to_pixel_bbox(x0, top, x1, bottom, scale)
}

// 保留一个便于测试的构造入口
pub fn task_data_with_status(status: TaskStatus) -> TaskData {
    TaskData::new(status)
}
