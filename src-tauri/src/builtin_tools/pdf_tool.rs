use crate::time_util::format_bytes;
use lopdf::{Document, Object, ObjectId};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PdfFileInfo {
    pub path: String,
    pub name: String,
    pub page_count: usize,
    pub formatted_size: String,
}

pub fn inspect_pdfs(paths: &[String]) -> Vec<PdfFileInfo> {
    let mut out = Vec::new();
    for raw in paths {
        let p = Path::new(raw.trim());
        if !p.is_file() {
            continue;
        }
        let name = p
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| raw.clone());
        let size = fs::metadata(p).map(|m| m.len()).unwrap_or(0);
        let page_count = Document::load(p)
            .map(|doc| doc.get_pages().len())
            .unwrap_or(0);
        out.push(PdfFileInfo {
            path: p.to_string_lossy().to_string(),
            name,
            page_count,
            formatted_size: format_bytes(size),
        });
    }
    out
}

/// Pure offline PDF merger using `lopdf` (renumbers objects cleanly across all input PDFs).
pub fn merge_pdfs(paths: &[String], output_path: &Path) -> Result<String, String> {
    if paths.len() < 2 {
        return Err("请至少选择 2 个 PDF 文件进行合并".to_string());
    }

    let mut max_id = 1u32;
    let mut documents_pages: BTreeMap<ObjectId, Object> = BTreeMap::new();
    let mut documents_objects: BTreeMap<ObjectId, Object> = BTreeMap::new();
    let mut document = Document::with_version("1.5");

    for raw in paths {
        let p = Path::new(raw.trim());
        let mut doc = Document::load(p)
            .map_err(|e| format!("无法读取 PDF ({}): {}", p.display(), e))?;
        doc.renumber_objects_with(max_id);
        max_id = doc.max_id + 1;

        for (_, object_id) in doc.get_pages() {
            if let Ok(obj) = doc.get_object(object_id) {
                documents_pages.insert(object_id, obj.clone());
            }
        }
        documents_objects.extend(doc.objects);
    }

    let mut catalog_object: Option<(ObjectId, Object)> = None;
    let mut pages_object: Option<(ObjectId, Object)> = None;

    for (object_id, object) in documents_objects.iter() {
        match object.type_name().unwrap_or("") {
            "Catalog" => {
                if catalog_object.is_none() {
                    catalog_object = Some((*object_id, object.clone()));
                }
            }
            "Pages" => {
                if let Ok(dictionary) = object.as_dict() {
                    let mut dictionary = dictionary.clone();
                    if let Some((_, ref existing)) = pages_object {
                        if let Ok(old_dict) = existing.as_dict() {
                            dictionary.extend(old_dict);
                        }
                    }
                    pages_object = Some((
                        pages_object.map(|(id, _)| id).unwrap_or(*object_id),
                        Object::Dictionary(dictionary),
                    ));
                }
            }
            "Page" | "Outlines" | "Outline" => {}
            _ => {
                document.objects.insert(*object_id, object.clone());
            }
        }
    }

    let (pages_id, pages_obj) =
        pages_object.ok_or_else(|| "无法构建合并后的 PDF 页面树".to_string())?;
    let (catalog_id, catalog_obj) =
        catalog_object.ok_or_else(|| "无法构建合并后的 PDF 目录结构".to_string())?;

    for (object_id, object) in documents_pages.iter() {
        if let Ok(dictionary) = object.as_dict() {
            let mut dictionary = dictionary.clone();
            dictionary.set("Parent", pages_id);
            document
                .objects
                .insert(*object_id, Object::Dictionary(dictionary));
        }
    }

    if let Ok(dictionary) = pages_obj.as_dict() {
        let mut dictionary = dictionary.clone();
        dictionary.set("Count", documents_pages.len() as u32);
        dictionary.set(
            "Kids",
            documents_pages
                .keys()
                .map(|&id| Object::Reference(id))
                .collect::<Vec<_>>(),
        );
        document
            .objects
            .insert(pages_id, Object::Dictionary(dictionary));
    }

    if let Ok(dictionary) = catalog_obj.as_dict() {
        let mut dictionary = dictionary.clone();
        dictionary.set("Pages", pages_id);
        dictionary.remove(b"Outlines");
        document
            .objects
            .insert(catalog_id, Object::Dictionary(dictionary));
    }

    document.trailer.set("Root", catalog_id);
    document.max_id = document.objects.len() as u32;
    document.renumber_objects();
    document.adjust_zero_pages();
    document.compress();
    document
        .save(output_path)
        .map_err(|e| format!("保存合并后的 PDF 失败: {}", e))?;

    Ok(format!(
        "成功合并 {} 个文件（共 {} 页）至 {}",
        paths.len(),
        documents_pages.len(),
        output_path.display()
    ))
}

/// Edit a single PDF: keep only selected 1-based page numbers (deleting others) and/or rotate pages.
pub fn edit_pdf_pages(
    input_path: &Path,
    delete_pages: &[u32],
    rotate_deg: i64,
    output_path: &Path,
) -> Result<String, String> {
    let mut doc = Document::load(input_path)
        .map_err(|e| format!("读取 PDF 失败: {}", e))?;

    let total_before = doc.get_pages().len();
    if !delete_pages.is_empty() {
        if delete_pages.len() >= total_before {
            return Err("不能删除全部页面，至少需保留 1 页".to_string());
        }
        doc.delete_pages(delete_pages);
    }

    if rotate_deg % 360 != 0 {
        let pages = doc.get_pages();
        for (_, page_id) in pages {
            if let Ok(dict) = doc.get_dictionary_mut(page_id) {
                let current_rot = dict
                    .get(b"Rotate")
                    .ok()
                    .and_then(|o| o.as_i64().ok())
                    .unwrap_or(0);
                let next_rot = (current_rot + rotate_deg).rem_euclid(360);
                dict.set("Rotate", Object::Integer(next_rot));
            }
        }
    }

    doc.prune_objects();
    let total_after = doc.get_pages().len();
    doc.save(output_path)
        .map_err(|e| format!("保存处理后的 PDF 失败: {}", e))?;

    Ok(format!(
        "处理完成：保留 {} 页（原 {} 页），已保存至 {}",
        total_after,
        total_before,
        output_path.display()
    ))
}

/// Split a PDF into individual single-page PDFs inside `output_dir`.
pub fn split_pdf_to_dir(input_path: &Path, output_dir: &Path) -> Result<String, String> {
    let base_doc = Document::load(input_path)
        .map_err(|e| format!("读取 PDF 失败: {}", e))?;
    let total = base_doc.get_pages().len();
    if total == 0 {
        return Err("该 PDF 不包含可拆分的页面".to_string());
    }
    let stem = input_path
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "split".to_string());

    fs::create_dir_all(output_dir).map_err(|e| format!("创建输出目录失败: {}", e))?;

    for page_num in 1..=(total as u32) {
        let mut single = base_doc.clone();
        let to_delete: Vec<u32> = (1..=(total as u32))
            .filter(|&p| p != page_num)
            .collect();
        if !to_delete.is_empty() {
            single.delete_pages(&to_delete);
        }
        single.prune_objects();
        let out_file = output_dir.join(format!("{}_P{:03}.pdf", stem, page_num));
        single
            .save(&out_file)
            .map_err(|e| format!("写出第 {} 页失败: {}", page_num, e))?;
    }

    Ok(format!(
        "已成功将「{}」拆分为 {} 个单页 PDF 至 {}",
        stem,
        total,
        output_dir.display()
    ))
}
