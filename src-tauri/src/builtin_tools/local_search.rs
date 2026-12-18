use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Instant, UNIX_EPOCH};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocalSearchHit {
    pub path: String,
    pub file_name: String,
    pub parent_dir: String,
    pub ext: String,
    pub size_bytes: u64,
    pub modified_ts: u64,
    pub match_type: String, // "filename" | "content" | "pdf"
    pub snippet: String,
    pub line_number: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocalSearchResponse {
    pub query: String,
    pub dirs: Vec<String>,
    pub scanned_files: usize,
    pub duration_ms: u128,
    pub hits: Vec<LocalSearchHit>,
}

const SKIP_DIRS: &[&str] = &[
    ".git",
    "node_modules",
    "target",
    "__pycache__",
    ".venv",
    "venv",
    "$recycle.bin",
    "system volume information",
    "windows",
    ".idea",
    ".vscode",
    "dist",
    "build",
];

const TEXT_EXTS: &[&str] = &[
    "txt", "md", "markdown", "json", "csv", "tsv", "log", "ini", "cfg", "conf", "toml", "yaml",
    "yml", "xml", "html", "htm", "css", "js", "ts", "jsx", "tsx", "rs", "py", "go", "java", "c",
    "cpp", "h", "hpp", "cs", "sql", "sh", "bat", "ps1", "env", "gitignore",
];

fn dirs_config_path(data_dir: &Path) -> PathBuf {
    data_dir.join("search_index_dirs.json")
}

pub fn load_search_dirs(data_dir: &Path) -> Vec<String> {
    fs::read_to_string(dirs_config_path(data_dir))
        .ok()
        .and_then(|s| serde_json::from_str::<Vec<String>>(&s).ok())
        .unwrap_or_else(|| {
            // Sensible default: Desktop & Documents if they exist
            let mut defaults = Vec::new();
            if let Ok(home) = std::env::var("USERPROFILE").or_else(|_| std::env::var("HOME")) {
                for sub in ["Desktop", "Documents"] {
                    let p = PathBuf::from(&home).join(sub);
                    if p.is_dir() {
                        defaults.push(p.to_string_lossy().to_string());
                    }
                }
            }
            defaults
        })
}

pub fn save_search_dirs(data_dir: &Path, dirs: Vec<String>) -> Result<Vec<String>, String> {
    let mut clean: Vec<String> = Vec::new();
    for d in dirs {
        let t = d.trim().to_string();
        if !t.is_empty() && !clean.iter().any(|x| x.eq_ignore_ascii_case(&t)) {
            clean.push(t);
        }
    }
    let json = serde_json::to_string_pretty(&clean).map_err(|e| e.to_string())?;
    fs::write(dirs_config_path(data_dir), json).map_err(|e| e.to_string())?;
    Ok(clean)
}

fn extract_snippet(text: &str, needle_lower: &str) -> Option<(usize, String)> {
    for (idx, line) in text.lines().enumerate() {
        let lower = line.to_lowercase();
        if let Some(pos) = lower.find(needle_lower) {
            let trimmed = line.trim();
            let snippet = if trimmed.chars().count() > 140 {
                // Keep window around match
                let char_start = line[..pos].chars().count().saturating_sub(35);
                let slice: String = line.chars().skip(char_start).take(130).collect();
                format!("…{}…", slice.trim())
            } else {
                trimmed.to_string()
            };
            return Some((idx + 1, snippet));
        }
    }
    None
}

fn search_pdf_text(path: &Path, needle_lower: &str) -> Option<(usize, String)> {
    let doc = lopdf::Document::load(path).ok()?;
    let pages = doc.get_pages();
    for (page_num, _id) in pages.iter().take(40) {
        if let Ok(text) = doc.extract_text(&[*page_num]) {
            if let Some((_ln, snip)) = extract_snippet(&text, needle_lower) {
                return Some((*page_num as usize, format!("第 {} 页: {}", page_num, snip)));
            }
        }
    }
    None
}

fn walk_dir(
    dir: &Path,
    depth: usize,
    max_depth: usize,
    needle_lower: &str,
    search_content: bool,
    search_pdf: bool,
    max_hits: usize,
    scanned: &mut usize,
    hits: &mut Vec<LocalSearchHit>,
) {
    if depth > max_depth || hits.len() >= max_hits || *scanned > 35_000 {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        if hits.len() >= max_hits || *scanned > 35_000 {
            break;
        }
        let path = entry.path();
        let file_name = entry.file_name().to_string_lossy().to_string();
        let lower_name = file_name.to_lowercase();
        if path.is_dir() {
            if SKIP_DIRS.contains(&lower_name.as_str()) || lower_name.starts_with('.') {
                continue;
            }
            walk_dir(
                &path,
                depth + 1,
                max_depth,
                needle_lower,
                search_content,
                search_pdf,
                max_hits,
                scanned,
                hits,
            );
            continue;
        }

        *scanned += 1;
        let ext = path
            .extension()
            .map(|e| e.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        let meta = entry.metadata().ok();
        let size_bytes = meta.as_ref().map(|m| m.len()).unwrap_or(0);
        let modified_ts = meta
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_secs())
            .unwrap_or(0);

        let parent_dir = path
            .parent()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default();

        // 1. Filename match
        if lower_name.contains(needle_lower) {
            hits.push(LocalSearchHit {
                path: path.to_string_lossy().to_string(),
                file_name,
                parent_dir,
                ext,
                size_bytes,
                modified_ts,
                match_type: "filename".to_string(),
                snippet: String::new(),
                line_number: 0,
            });
            continue;
        }

        // 2. Content match (text files <= 4 MB)
        if search_content && size_bytes > 0 && size_bytes <= 4 * 1024 * 1024 {
            if TEXT_EXTS.contains(&ext.as_str()) {
                if let Ok(text) = fs::read_to_string(&path) {
                    if let Some((line_number, snippet)) = extract_snippet(&text, needle_lower) {
                        hits.push(LocalSearchHit {
                            path: path.to_string_lossy().to_string(),
                            file_name,
                            parent_dir,
                            ext,
                            size_bytes,
                            modified_ts,
                            match_type: "content".to_string(),
                            snippet,
                            line_number,
                        });
                    }
                }
            } else if search_pdf && ext == "pdf" && size_bytes <= 15 * 1024 * 1024 {
                if let Some((page_num, snippet)) = search_pdf_text(&path, needle_lower) {
                    hits.push(LocalSearchHit {
                        path: path.to_string_lossy().to_string(),
                        file_name,
                        parent_dir,
                        ext,
                        size_bytes,
                        modified_ts,
                        match_type: "pdf".to_string(),
                        snippet,
                        line_number: page_num,
                    });
                }
            }
        }
    }
}

pub fn run_local_search(
    data_dir: &Path,
    query: &str,
    search_content: bool,
    search_pdf: bool,
    max_hits: usize,
) -> Result<LocalSearchResponse, String> {
    let q = query.trim();
    let dirs = load_search_dirs(data_dir);
    if q.is_empty() {
        return Ok(LocalSearchResponse {
            query: String::new(),
            dirs,
            scanned_files: 0,
            duration_ms: 0,
            hits: Vec::new(),
        });
    }
    let start = Instant::now();
    let needle_lower = q.to_lowercase();
    let mut scanned = 0usize;
    let mut hits = Vec::new();
    let cap = max_hits.clamp(10, 200);

    for d in &dirs {
        let p = Path::new(d);
        if p.is_dir() {
            walk_dir(
                p,
                0,
                5,
                &needle_lower,
                search_content,
                search_pdf,
                cap,
                &mut scanned,
                &mut hits,
            );
        }
    }

    // Sort filename matches first, then most recently modified
    hits.sort_by(|a, b| {
        let rank_a = if a.match_type == "filename" { 0 } else { 1 };
        let rank_b = if b.match_type == "filename" { 0 } else { 1 };
        rank_a
            .cmp(&rank_b)
            .then_with(|| b.modified_ts.cmp(&a.modified_ts))
    });

    Ok(LocalSearchResponse {
        query: q.to_string(),
        dirs,
        scanned_files: scanned,
        duration_ms: start.elapsed().as_millis(),
        hits,
    })
}
