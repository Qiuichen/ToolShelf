use crate::builtin_tools::{crypto_tool, image_tool, pdf_tool};
use crate::time_util::now_datetime_str;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowStep {
    /// "batch_rename" | "image_compress" | "pdf_merge" | "file_hash" | "file_encrypt" | "zip_pack"
    pub kind: String,
    pub label: String,
    #[serde(default)]
    pub params: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowDef {
    pub id: String,
    pub name: String,
    pub icon: String,
    pub description: String,
    #[serde(default)]
    pub pinned: bool,
    #[serde(default)]
    pub is_builtin: bool,
    pub steps: Vec<WorkflowStep>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowRunResult {
    pub workflow_name: String,
    pub output_dir: String,
    pub output_files: Vec<String>,
    pub logs: Vec<String>,
}

fn workflows_file(data_dir: &Path) -> PathBuf {
    data_dir.join("workflows.json")
}

fn step(kind: &str, label: &str, pairs: &[(&str, &str)]) -> WorkflowStep {
    let mut params = HashMap::new();
    for (k, v) in pairs {
        params.insert((*k).to_string(), (*v).to_string());
    }
    WorkflowStep {
        kind: kind.to_string(),
        label: label.to_string(),
        params,
    }
}

fn default_workflows() -> Vec<WorkflowDef> {
    vec![
        WorkflowDef {
            id: "wf-invoice-pack".into(),
            name: "报销单/截图一键整理".into(),
            icon: "🧾".into(),
            description: "将拖入的截图或 PDF 按日期统一命名 → 图片轻量压缩 → 合并 PDF → 打 ZIP 备份".into(),
            pinned: true,
            is_builtin: true,
            steps: vec![
                step("batch_rename", "按前缀与日期编号重命名", &[("prefix", "报销单")]),
                step("image_compress", "图片压缩转 JPEG (85%)", &[("format", "jpg"), ("quality", "85"), ("max_width", "1920")]),
                step("pdf_merge", "合并同批次 PDF 为单文件", &[("output_name", "报销单合集.pdf")]),
                step("zip_pack", "打包成时间戳 ZIP 归档", &[("zip_name", "报销单归档")]),
            ],
        },
        WorkflowDef {
            id: "wf-web-img".into(),
            name: "网页/文档图片瘦身".into(),
            icon: "🖼️".into(),
            description: "批量将 PNG/JPG 转为 WebP（宽不超 1600px）并生成校验清单".into(),
            pinned: true,
            is_builtin: true,
            steps: vec![
                step("image_compress", "批量转 WebP (质量 82%)", &[("format", "webp"), ("quality", "82"), ("max_width", "1600")]),
                step("batch_rename", "按序号整理文件名", &[("prefix", "img")]),
            ],
        },
        WorkflowDef {
            id: "wf-secret-lock".into(),
            name: "私密文件加密归档".into(),
            icon: "🔐".into(),
            description: "先生成 SHA-256 校验码 → 打包 ZIP → 使用 AES-256-GCM 离线加密（适合网盘/外发）".into(),
            pinned: true,
            is_builtin: true,
            steps: vec![
                step("file_hash", "生成 SHA256SUMS.txt 校验单", &[]),
                step("zip_pack", "打包成统一压缩包", &[("zip_name", "密文归档")]),
                step("file_encrypt", "AES-256-GCM 离线加密 (.tslock)", &[("password", "")]),
            ],
        },
        WorkflowDef {
            id: "wf-release-check".into(),
            name: "安装包/文件验真打包".into(),
            icon: "🛡️".into(),
            description: "批量计算 MD5 / SHA-256 指纹并输出校验文本清单".into(),
            pinned: false,
            is_builtin: true,
            steps: vec![
                step("file_hash", "计算 MD5 / SHA-256 / SHA-512 清单", &[]),
            ],
        },
        WorkflowDef {
            id: "wf-quick-zip".into(),
            name: "文件快速快照归档".into(),
            icon: "📦".into(),
            description: "将任意文件集合打成带时间戳的便携 ZIP 包".into(),
            pinned: false,
            is_builtin: true,
            steps: vec![
                step("zip_pack", "生成时间戳 ZIP 快照", &[("zip_name", "ToolShelf快照")]),
            ],
        },
    ]
}

pub fn load_workflows(data_dir: &Path) -> Vec<WorkflowDef> {
    let path = workflows_file(data_dir);
    if let Ok(raw) = fs::read_to_string(&path) {
        if let Ok(list) = serde_json::from_str::<Vec<WorkflowDef>>(&raw) {
            if !list.is_empty() {
                return list;
            }
        }
    }
    let defs = default_workflows();
    let _ = save_workflows(data_dir, &defs);
    defs
}

pub fn save_workflows(data_dir: &Path, list: &[WorkflowDef]) -> Result<(), String> {
    let json = serde_json::to_string_pretty(list).map_err(|e| e.to_string())?;
    fs::write(workflows_file(data_dir), json).map_err(|e| e.to_string())
}

pub fn upsert_workflow(data_dir: &Path, mut wf: WorkflowDef) -> Result<Vec<WorkflowDef>, String> {
    if wf.name.trim().is_empty() {
        return Err("请填写快捷指令名称".to_string());
    }
    if wf.steps.is_empty() {
        return Err("请至少添加一个动作步骤".to_string());
    }
    let mut list = load_workflows(data_dir);
    if wf.id.trim().is_empty() {
        wf.id = format!("wf-{}", now_datetime_str().replace([' ', ':', '-'], ""));
    }
    if let Some(existing) = list.iter_mut().find(|w| w.id == wf.id) {
        *existing = wf;
    } else {
        list.insert(0, wf);
    }
    save_workflows(data_dir, &list)?;
    Ok(list)
}

pub fn delete_workflow(data_dir: &Path, id: &str) -> Result<Vec<WorkflowDef>, String> {
    let mut list = load_workflows(data_dir);
    list.retain(|w| w.id != id);
    save_workflows(data_dir, &list)?;
    Ok(list)
}

pub fn toggle_pin_workflow(data_dir: &Path, id: &str) -> Result<Vec<WorkflowDef>, String> {
    let mut list = load_workflows(data_dir);
    if let Some(w) = list.iter_mut().find(|w| w.id == id) {
        w.pinned = !w.pinned;
    }
    save_workflows(data_dir, &list)?;
    Ok(list)
}

pub fn run_workflow(
    data_dir: &Path,
    workflow_id: &str,
    input_files: Vec<String>,
    runtime_password: Option<String>,
) -> Result<WorkflowRunResult, String> {
    let list = load_workflows(data_dir);
    let wf = list
        .into_iter()
        .find(|w| w.id == workflow_id)
        .ok_or_else(|| "未找到指定的快捷指令".to_string())?;

    let valid_inputs: Vec<PathBuf> = input_files
        .into_iter()
        .map(PathBuf::from)
        .filter(|p| p.is_file())
        .collect();
    if valid_inputs.is_empty() {
        return Err("请先选择或拖入至少一个文件再运行流水线".to_string());
    }

    // Create isolated output folder next to the first input file so original files are NEVER modified!
    let stamp = now_datetime_str().replace([' ', ':'], "-");
    let base_parent = valid_inputs[0]
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .to_path_buf();
    let out_dir = base_parent.join(format!("ToolShelf_WF_{}", stamp));
    fs::create_dir_all(&out_dir).map_err(|e| format!("创建输出目录失败: {}", e))?;

    let mut current_files: Vec<PathBuf> = Vec::new();
    for p in &valid_inputs {
        let name = p
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "file".to_string());
        let dst = out_dir.join(name);
        fs::copy(p, &dst).map_err(|e| format!("准备输入副本失败: {}", e))?;
        current_files.push(dst);
    }

    let mut logs: Vec<String> = vec![format!(
        "▶ 已在独立安全目录创建 {} 个文件副本（原文件不受影响）",
        current_files.len()
    )];

    for (idx, step) in wf.steps.iter().enumerate() {
        let step_no = idx + 1;
        match step.kind.as_str() {
            "batch_rename" => {
                let prefix = step
                    .params
                    .get("prefix")
                    .map(|s| s.trim())
                    .filter(|s| !s.is_empty())
                    .unwrap_or("item");
                let date_part = stamp.split('-').take(3).collect::<Vec<_>>().join("");
                let mut renamed = Vec::new();
                for (i, p) in current_files.iter().enumerate() {
                    let ext = p
                        .extension()
                        .map(|e| format!(".{}", e.to_string_lossy()))
                        .unwrap_or_default();
                    let new_name = format!("{}_{}_{:02}{}", prefix, date_part, i + 1, ext);
                    let target = out_dir.join(new_name);
                    if fs::rename(p, &target).is_ok() {
                        renamed.push(target);
                    } else {
                        renamed.push(p.clone());
                    }
                }
                current_files = renamed;
                logs.push(format!(
                    "✓ 步骤 {} [批量重命名] 已按「{}」编号重命名 {} 个文件",
                    step_no,
                    prefix,
                    current_files.len()
                ));
            }
            "image_compress" => {
                let fmt = step
                    .params
                    .get("format")
                    .map(|s| s.as_str())
                    .unwrap_or("jpg");
                let quality: u8 = step
                    .params
                    .get("quality")
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(85);
                let max_width: Option<u32> = step
                    .params
                    .get("max_width")
                    .and_then(|s| s.parse().ok())
                    .filter(|&w| w > 0);
                let img_exts = ["png", "jpg", "jpeg", "webp", "bmp"];
                let img_paths: Vec<String> = current_files
                    .iter()
                    .filter(|p| {
                        p.extension()
                            .map(|e| img_exts.contains(&e.to_string_lossy().to_lowercase().as_str()))
                            .unwrap_or(false)
                    })
                    .map(|p| p.to_string_lossy().to_string())
                    .collect();

                if img_paths.is_empty() {
                    logs.push(format!("○ 步骤 {} [图片处理] 当前批次无图片，已跳过", step_no));
                } else {
                    let img_out = out_dir.join("images_processed");
                    let _ = fs::create_dir_all(&img_out);
                    let res = image_tool::compress_images_batch(
                        &img_paths,
                        fmt,
                        quality,
                        max_width,
                        &img_out,
                    )?;
                    // Replace images in current_files with processed ones
                    current_files.retain(|p| {
                        !img_paths
                            .iter()
                            .any(|ip| ip.eq_ignore_ascii_case(&p.to_string_lossy()))
                    });
                    if let Ok(entries) = fs::read_dir(&img_out) {
                        for entry in entries.flatten() {
                            if entry.path().is_file() {
                                current_files.push(entry.path());
                            }
                        }
                    }
                    logs.push(format!(
                        "✓ 步骤 {} [图片处理] 已转换/压缩 {} 张图片为 {}（节省 {}%）",
                        step_no,
                        res.processed,
                        fmt.to_uppercase(),
                        res.saved_percent
                    ));
                }
            }
            "pdf_merge" => {
                let pdfs: Vec<String> = current_files
                    .iter()
                    .filter(|p| {
                        p.extension()
                            .map(|e| e.to_string_lossy().eq_ignore_ascii_case("pdf"))
                            .unwrap_or(false)
                    })
                    .map(|p| p.to_string_lossy().to_string())
                    .collect();
                if pdfs.len() < 2 {
                    logs.push(format!(
                        "○ 步骤 {} [PDF 合并] PDF 数量少于 2 个（{}），已跳过",
                        step_no,
                        pdfs.len()
                    ));
                } else {
                    let out_name = step
                        .params
                        .get("output_name")
                        .map(|s| s.trim())
                        .filter(|s| !s.is_empty())
                        .unwrap_or("merged.pdf");
                    let merged_path = out_dir.join(out_name);
                    let res = pdf_tool::merge_pdfs(&pdfs, &merged_path)?;
                    current_files.retain(|p| {
                        !pdfs
                            .iter()
                            .any(|pp| pp.eq_ignore_ascii_case(&p.to_string_lossy()))
                    });
                    current_files.push(merged_path);
                    logs.push(format!(
                        "✓ 步骤 {} [PDF 合并] {}",
                        step_no,
                        res
                    ));
                }
            }
            "file_hash" => {
                let paths: Vec<String> = current_files
                    .iter()
                    .map(|p| p.to_string_lossy().to_string())
                    .collect();
                let hashes = crypto_tool::hash_files(&paths)?;
                let mut lines = vec![format!(
                    "# ToolShelf File Integrity Checksums ({})",
                    now_datetime_str()
                )];
                for h in &hashes {
                    lines.push(format!("{}  {}  (MD5: {})", h.sha256, h.file_name, h.md5));
                }
                let sum_file = out_dir.join("SHA256SUMS.txt");
                fs::write(&sum_file, lines.join("\n")).map_err(|e| e.to_string())?;
                current_files.push(sum_file);
                logs.push(format!(
                    "✓ 步骤 {} [哈希验真] 已为 {} 个文件生成 SHA256SUMS.txt",
                    step_no,
                    hashes.len()
                ));
            }
            "zip_pack" => {
                let base_name = step
                    .params
                    .get("zip_name")
                    .map(|s| s.trim())
                    .filter(|s| !s.is_empty())
                    .unwrap_or("archive");
                let zip_path = out_dir.join(format!("{}_{}.zip", base_name, stamp));
                let zf = File::create(&zip_path).map_err(|e| e.to_string())?;
                let mut zip = ZipWriter::new(zf);
                let opts = SimpleFileOptions::default()
                    .compression_method(zip::CompressionMethod::Deflated);
                for p in &current_files {
                    if p.is_file() {
                        let name = p
                            .file_name()
                            .map(|n| n.to_string_lossy().to_string())
                            .unwrap_or_else(|| "file".to_string());
                        zip.start_file(name, opts).map_err(|e| e.to_string())?;
                        let mut f = File::open(p).map_err(|e| e.to_string())?;
                        let mut buf = Vec::new();
                        f.read_to_end(&mut buf).map_err(|e| e.to_string())?;
                        zip.write_all(&buf).map_err(|e| e.to_string())?;
                    }
                }
                zip.finish().map_err(|e| e.to_string())?;
                logs.push(format!(
                    "✓ 步骤 {} [ZIP 打包] 已将 {} 个文件归档为 {}",
                    step_no,
                    current_files.len(),
                    zip_path.file_name().unwrap_or_default().to_string_lossy()
                ));
                current_files = vec![zip_path];
            }
            "file_encrypt" => {
                let pwd = runtime_password
                    .as_deref()
                    .map(|s| s.trim())
                    .filter(|s| !s.is_empty())
                    .or_else(|| {
                        step.params
                            .get("password")
                            .map(|s| s.trim())
                            .filter(|s| !s.is_empty())
                    })
                    .ok_or_else(|| "加密步骤需要输入至少 4 位加密口令".to_string())?;
                let mut enc_files = Vec::new();
                for p in &current_files {
                    let res = crypto_tool::encrypt_file(&p.to_string_lossy(), pwd)?;
                    enc_files.push(PathBuf::from(res.output_path));
                }
                logs.push(format!(
                    "✓ 步骤 {} [AES-256 加密] 已加密生成 {} 个 .tslock 文件",
                    step_no,
                    enc_files.len()
                ));
                current_files = enc_files;
            }
            other => {
                logs.push(format!("○ 跳过未知步骤类型: {}", other));
            }
        }
    }

    Ok(WorkflowRunResult {
        workflow_name: wf.name,
        output_dir: out_dir.to_string_lossy().to_string(),
        output_files: current_files
            .into_iter()
            .map(|p| p.to_string_lossy().to_string())
            .collect(),
        logs,
    })
}
