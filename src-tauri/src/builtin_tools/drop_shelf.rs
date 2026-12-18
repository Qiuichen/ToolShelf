use crate::time_util::now_datetime_str;
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShelfItem {
    pub id: String,
    pub path: String,
    pub name: String,
    pub ext: String,
    pub is_dir: bool,
    pub size_bytes: u64,
    /// "image" | "pdf" | "archive" | "executable" | "text" | "folder" | "other"
    pub file_kind: String,
    pub added_at: String,
    #[serde(default = "default_true")]
    pub exists: bool,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShelfTransferResult {
    pub count: usize,
    pub target_dir: String,
    pub summary: String,
}

fn shelf_file(data_dir: &Path) -> PathBuf {
    data_dir.join("drop_shelf.json")
}

pub fn classify_file_kind(path: &Path) -> String {
    if path.is_dir() {
        return "folder".to_string();
    }
    let ext = path
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "png" | "jpg" | "jpeg" | "webp" | "bmp" | "gif" | "ico" | "svg" => "image".to_string(),
        "pdf" => "pdf".to_string(),
        "zip" | "7z" | "rar" | "tar" | "gz" | "xz" | "bz2" => "archive".to_string(),
        "exe" | "msi" | "appimage" | "dmg" | "deb" | "rpm" | "bat" | "cmd" | "ps1" | "sh" => {
            "executable".to_string()
        }
        "txt" | "md" | "json" | "csv" | "xml" | "yaml" | "yml" | "toml" | "ini" | "log" | "rs"
        | "ts" | "js" | "py" | "html" | "css" | "sql" => "text".to_string(),
        _ => "other".to_string(),
    }
}

fn load_raw(data_dir: &Path) -> Vec<ShelfItem> {
    fs::read_to_string(shelf_file(data_dir))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn save_raw(data_dir: &Path, items: &[ShelfItem]) -> Result<(), String> {
    let json = serde_json::to_string_pretty(items).map_err(|e| e.to_string())?;
    fs::write(shelf_file(data_dir), json).map_err(|e| e.to_string())
}

pub fn list_shelf_items(data_dir: &Path) -> Vec<ShelfItem> {
    load_raw(data_dir)
        .into_iter()
        .map(|mut item| {
            let p = Path::new(&item.path);
            item.exists = p.exists();
            if item.exists {
                item.is_dir = p.is_dir();
                if !item.is_dir {
                    item.size_bytes = fs::metadata(p).map(|m| m.len()).unwrap_or(item.size_bytes);
                }
            }
            item
        })
        .collect()
}

pub fn add_shelf_items(data_dir: &Path, paths: Vec<String>) -> Result<Vec<ShelfItem>, String> {
    let mut items = load_raw(data_dir);
    let now = now_datetime_str();
    let mut seq = 0usize;
    for raw_p in paths {
        let trimmed = raw_p.trim();
        if trimmed.is_empty() {
            continue;
        }
        let p = Path::new(trimmed);
        if !p.exists() {
            continue;
        }
        if items.iter().any(|x| x.path.eq_ignore_ascii_case(trimmed)) {
            continue;
        }
        seq += 1;
        let is_dir = p.is_dir();
        let size_bytes = if is_dir {
            0
        } else {
            fs::metadata(p).map(|m| m.len()).unwrap_or(0)
        };
        let name = p
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| trimmed.to_string());
        let ext = if is_dir {
            String::new()
        } else {
            p.extension()
                .map(|e| e.to_string_lossy().to_lowercase())
                .unwrap_or_default()
        };
        items.insert(
            0,
            ShelfItem {
                id: format!("sh-{}-{}", now.replace([' ', ':', '-'], ""), seq),
                path: trimmed.to_string(),
                name,
                ext,
                is_dir,
                size_bytes,
                file_kind: classify_file_kind(p),
                added_at: now.clone(),
                exists: true,
            },
        );
    }
    save_raw(data_dir, &items)?;
    Ok(list_shelf_items(data_dir))
}

pub fn remove_shelf_item(data_dir: &Path, id: &str) -> Result<Vec<ShelfItem>, String> {
    let mut items = load_raw(data_dir);
    items.retain(|x| x.id != id);
    save_raw(data_dir, &items)?;
    Ok(list_shelf_items(data_dir))
}

pub fn clear_shelf(data_dir: &Path) -> Result<Vec<ShelfItem>, String> {
    save_raw(data_dir, &[])?;
    Ok(Vec::new())
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<(), String> {
    fs::create_dir_all(dst).map_err(|e| e.to_string())?;
    for entry in fs::read_dir(src).map_err(|e| e.to_string())?.flatten() {
        let p = entry.path();
        let target = dst.join(entry.file_name());
        if p.is_dir() {
            copy_dir_recursive(&p, &target)?;
        } else {
            fs::copy(&p, &target).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

fn unique_dest(dir: &Path, name: &str) -> PathBuf {
    let cand = dir.join(name);
    if !cand.exists() {
        return cand;
    }
    let p = Path::new(name);
    let stem = p
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| name.to_string());
    let ext = p
        .extension()
        .map(|e| format!(".{}", e.to_string_lossy()))
        .unwrap_or_default();
    for i in 1..1000 {
        let next = dir.join(format!("{}_{}{}", stem, i, ext));
        if !next.exists() {
            return next;
        }
    }
    cand
}

pub fn transfer_shelf_items(
    data_dir: &Path,
    ids: Vec<String>,
    target_dir: &str,
    move_files: bool,
) -> Result<ShelfTransferResult, String> {
    let dst_root = Path::new(target_dir);
    if !dst_root.is_dir() {
        return Err("请选择有效的目标文件夹".to_string());
    }
    let mut items = load_raw(data_dir);
    let selected_ids: Vec<String> = if ids.is_empty() {
        items.iter().map(|i| i.id.clone()).collect()
    } else {
        ids
    };

    let mut count = 0usize;
    for item in &mut items {
        if !selected_ids.contains(&item.id) {
            continue;
        }
        let src = Path::new(&item.path);
        if !src.exists() {
            continue;
        }
        let dest = unique_dest(dst_root, &item.name);
        if move_files {
            if fs::rename(src, &dest).is_err() {
                // Cross-drive fallback: copy + move source to Recycle Bin (zero permanent delete!)
                if src.is_dir() {
                    copy_dir_recursive(src, &dest)?;
                } else {
                    fs::copy(src, &dest).map_err(|e| format!("复制失败: {}", e))?;
                }
                let _ = trash::delete(src);
            }
            item.path = dest.to_string_lossy().to_string();
        } else if src.is_dir() {
            copy_dir_recursive(src, &dest)?;
        } else {
            fs::copy(src, &dest).map_err(|e| format!("复制失败: {}", e))?;
        }
        count += 1;
    }

    if move_files {
        save_raw(data_dir, &items)?;
    }

    Ok(ShelfTransferResult {
        count,
        target_dir: target_dir.to_string(),
        summary: format!(
            "已{} {} 个暂存项到 {}",
            if move_files { "移动" } else { "复制" },
            count,
            target_dir
        ),
    })
}

fn zip_add_path(
    zip: &mut ZipWriter<File>,
    path: &Path,
    prefix: &str,
    opts: SimpleFileOptions,
) -> Result<usize, String> {
    let mut added = 0usize;
    if path.is_file() {
        let name = if prefix.is_empty() {
            path.file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "file".to_string())
        } else {
            prefix.to_string()
        };
        zip.start_file(name, opts).map_err(|e| e.to_string())?;
        let mut f = File::open(path).map_err(|e| e.to_string())?;
        let mut buf = Vec::new();
        f.read_to_end(&mut buf).map_err(|e| e.to_string())?;
        zip.write_all(&buf).map_err(|e| e.to_string())?;
        added += 1;
    } else if path.is_dir() {
        for entry in fs::read_dir(path).map_err(|e| e.to_string())?.flatten() {
            let p = entry.path();
            let sub = format!("{}/{}", prefix, entry.file_name().to_string_lossy());
            added += zip_add_path(zip, &p, &sub, opts)?;
        }
    }
    Ok(added)
}

pub fn zip_shelf_items(
    data_dir: &Path,
    ids: Vec<String>,
    output_zip_path: &str,
) -> Result<ShelfTransferResult, String> {
    let items = load_raw(data_dir);
    let selected: Vec<&ShelfItem> = if ids.is_empty() {
        items.iter().collect()
    } else {
        items.iter().filter(|i| ids.contains(&i.id)).collect()
    };
    if selected.is_empty() {
        return Err("暂存岛为空，请先拖入文件".to_string());
    }
    let out_file = File::create(output_zip_path).map_err(|e| format!("创建 ZIP 失败: {}", e))?;
    let mut zip = ZipWriter::new(out_file);
    let opts = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    let mut total = 0usize;
    for item in selected {
        let p = Path::new(&item.path);
        if p.exists() {
            total += zip_add_path(&mut zip, p, &item.name, opts)?;
        }
    }
    zip.finish().map_err(|e| e.to_string())?;
    Ok(ShelfTransferResult {
        count: total,
        target_dir: output_zip_path.to_string(),
        summary: format!("已将 {} 个文件打包为 {}", total, output_zip_path),
    })
}
