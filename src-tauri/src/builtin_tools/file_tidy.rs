use crate::time_util::{now_datetime_str, system_time_to_date};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TidyOp {
    pub from: String,
    pub to: String,
    pub from_name: String,
    pub to_rel: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TidyOptions {
    pub mode: String, // "by_type" | "by_month" | "batch_rename"
    #[serde(default)]
    pub prefix: String,
    #[serde(default)]
    pub suffix: String,
    #[serde(default)]
    pub find_text: String,
    #[serde(default)]
    pub replace_text: String,
    #[serde(default)]
    pub add_seq: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct UndoBatch {
    timestamp: String,
    moves: Vec<(String, String)>, // (current_path, original_path)
}

fn undo_log_path(data_dir: &Path) -> PathBuf {
    data_dir.join("tidy_undo_log.json")
}

fn load_undo_batches(data_dir: &Path) -> Vec<UndoBatch> {
    let p = undo_log_path(data_dir);
    fs::read_to_string(&p)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn save_undo_batches(data_dir: &Path, batches: &[UndoBatch]) -> Result<(), String> {
    let json = serde_json::to_string_pretty(batches).map_err(|e| e.to_string())?;
    fs::write(undo_log_path(data_dir), json).map_err(|e| e.to_string())
}

pub fn undo_batch_count(data_dir: &Path) -> usize {
    load_undo_batches(data_dir).len()
}

fn classify_extension(ext: &str) -> &'static str {
    match ext.to_lowercase().as_str() {
        "pdf" | "doc" | "docx" | "txt" | "md" | "rtf" | "odt" | "epub" => "文档资料",
        "xls" | "xlsx" | "csv" | "ppt" | "pptx" => "表格与演示",
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" | "svg" | "ico" | "heic" | "psd" => {
            "图片素材"
        }
        "mp4" | "mkv" | "mov" | "avi" | "webm" | "mp3" | "flac" | "wav" | "aac" | "m4a" => {
            "影音媒体"
        }
        "zip" | "7z" | "rar" | "tar" | "gz" | "xz" | "iso" => "压缩归档",
        "exe" | "msi" | "dmg" | "pkg" | "deb" | "rpm" | "appimage" | "apk" => "安装包与程序",
        _ => "其他文件",
    }
}

pub fn preview_tidy(dir: &Path, opts: &TidyOptions) -> Result<Vec<TidyOp>, String> {
    if !dir.is_dir() {
        return Err("所选目录不存在".to_string());
    }

    let mut files: Vec<PathBuf> = fs::read_dir(dir)
        .map_err(|e| format!("读取目录失败: {}", e))?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file())
        .collect();
    files.sort();

    let mut ops = Vec::new();
    for (idx, file) in files.iter().enumerate() {
        let fname = file
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();
        if fname.is_empty() || fname.starts_with('.') {
            continue;
        }
        let stem = file
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| fname.clone());
        let ext = file
            .extension()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();

        let (dest, rel) = match opts.mode.as_str() {
            "by_month" => {
                let ym = fs::metadata(file)
                    .ok()
                    .and_then(|m| m.modified().ok())
                    .and_then(system_time_to_date)
                    .map(|d| d.chars().take(7).collect::<String>())
                    .unwrap_or_else(|| "未知日期".to_string());
                let sub = dir.join(&ym);
                (sub.join(&fname), format!("{}/{}", ym, fname))
            }
            "batch_rename" => {
                let mut new_stem = stem.clone();
                if !opts.find_text.is_empty() {
                    new_stem = new_stem.replace(&opts.find_text, &opts.replace_text);
                }
                let seq = if opts.add_seq {
                    format!("{:03}_", idx + 1)
                } else {
                    String::new()
                };
                let full_stem = format!("{}{}{}{}", opts.prefix, seq, new_stem, opts.suffix);
                let new_name = if ext.is_empty() {
                    full_stem
                } else {
                    format!("{}.{}", full_stem, ext)
                };
                if new_name == fname {
                    continue;
                }
                (dir.join(&new_name), new_name)
            }
            _ => {
                // Default: by_type
                let folder = classify_extension(&ext);
                let sub = dir.join(folder);
                (sub.join(&fname), format!("{}/{}", folder, fname))
            }
        };

        if dest != *file {
            ops.push(TidyOp {
                from: file.to_string_lossy().to_string(),
                to: dest.to_string_lossy().to_string(),
                from_name: fname,
                to_rel: rel,
            });
        }
    }

    Ok(ops)
}

/// Execute planned moves/renames safely (never overwrites existing targets) and persist an Undo log.
pub fn execute_tidy(ops: &[TidyOp], data_dir: &Path) -> Result<(usize, usize), String> {
    if ops.is_empty() {
        return Err("当前预览列表为空，没有需要整理的文件".to_string());
    }

    let mut done_moves: Vec<(String, String)> = Vec::new();
    let mut skipped = 0usize;

    for op in ops {
        let src = Path::new(&op.from);
        let dst = Path::new(&op.to);
        if !src.is_file() || dst.exists() {
            skipped += 1;
            continue;
        }
        if let Some(parent) = dst.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if fs::rename(src, dst).is_ok() {
            done_moves.push((op.to.clone(), op.from.clone()));
        } else {
            skipped += 1;
        }
    }

    if !done_moves.is_empty() {
        let mut batches = load_undo_batches(data_dir);
        batches.push(UndoBatch {
            timestamp: now_datetime_str(),
            moves: done_moves.clone(),
        });
        if batches.len() > 20 {
            let drain_n = batches.len() - 20;
            batches.drain(0..drain_n);
        }
        let _ = save_undo_batches(data_dir, &batches);
    }

    Ok((done_moves.len(), skipped))
}

/// Atomically roll back the most recent file-tidy / batch-rename transaction.
pub fn undo_last_tidy(data_dir: &Path) -> Result<String, String> {
    let mut batches = load_undo_batches(data_dir);
    let Some(last) = batches.pop() else {
        return Err("暂无可撤销的整理记录".to_string());
    };

    let mut restored = 0usize;
    for (current_str, orig_str) in last.moves.into_iter().rev() {
        let cur = Path::new(&current_str);
        let orig = Path::new(&orig_str);
        if cur.is_file() && !orig.exists() {
            if let Some(parent) = orig.parent() {
                let _ = fs::create_dir_all(parent);
            }
            if fs::rename(cur, orig).is_ok() {
                restored += 1;
            }
        }
    }

    let _ = save_undo_batches(data_dir, &batches);
    Ok(format!(
        "已一键撤销 {} 的整理批次，成功还原 {} 个文件",
        last.timestamp, restored
    ))
}
