use crate::models::{current_platform, AppItem, AtlasItem};
use crate::time_util::now_datetime_str;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::Path;
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DnaAppRecord {
    pub name: String,
    pub category: String,
    pub version: String,
    pub source: String,
    pub matched_dict_id: Option<String>,
    pub homepage: String,
    pub download_url: String,
    pub install_hint: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MachineDnaSnapshot {
    pub format: String,
    pub machine_name: String,
    pub platform: String,
    pub exported_at: String,
    pub total_apps: usize,
    pub atlas_lit_count: usize,
    pub apps: Vec<DnaAppRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MachineDnaExportResult {
    pub output_path: String,
    pub total_apps: usize,
    pub included_files: Vec<String>,
    pub summary: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MachineDnaDiffResult {
    pub remote_machine: String,
    pub remote_platform: String,
    pub remote_exported_at: String,
    pub missing_on_this_pc: Vec<DnaAppRecord>,
    pub extra_on_this_pc: Vec<DnaAppRecord>,
    pub common_count: usize,
    pub restore_script: String,
}

fn machine_name() -> String {
    std::env::var("COMPUTERNAME")
        .or_else(|_| std::env::var("HOSTNAME"))
        .unwrap_or_else(|_| "My-PC".to_string())
}

fn build_install_hint(name: &str, platform: &str) -> String {
    let clean = name.replace('"', "");
    match platform {
        "macos" => format!("brew search \"{}\"", clean),
        "linux" => format!("# apt / flatpak / pacman 搜索: {}", clean),
        _ => format!("winget search \"{}\"", clean),
    }
}

pub fn build_snapshot(apps: &[AppItem], atlas: &[AtlasItem]) -> MachineDnaSnapshot {
    let plat = current_platform();
    let visible: Vec<&AppItem> = apps.iter().filter(|a| !a.hidden && !a.is_runtime).collect();
    let lit = atlas.iter().filter(|a| a.is_downloaded).count();

    let records = visible
        .iter()
        .map(|a| DnaAppRecord {
            name: a.name.clone(),
            category: a.category.clone(),
            version: a.version.clone(),
            source: format!("{:?}", a.source).to_lowercase(),
            matched_dict_id: a.matched_dict_id.clone(),
            homepage: a.homepage.clone(),
            download_url: a.download_url.clone(),
            install_hint: build_install_hint(&a.name, plat),
        })
        .collect::<Vec<_>>();

    MachineDnaSnapshot {
        format: "toolshelf-dna-v1".to_string(),
        machine_name: machine_name(),
        platform: plat.to_string(),
        exported_at: now_datetime_str(),
        total_apps: records.len(),
        atlas_lit_count: lit,
        apps: records,
    }
}

fn build_restore_script(records: &[DnaAppRecord], platform: &str) -> String {
    let mut lines = Vec::new();
    if platform == "windows" {
        lines.push("# ToolShelf Machine DNA — Windows 装机快速恢复参考脚本".to_string());
        lines.push("# 说明：按需取消注释执行，或直接打开链接下载官方安装包".to_string());
        lines.push(String::new());
        for r in records {
            if !r.download_url.is_empty() {
                lines.push(format!("# {} ({}) -> {}", r.name, r.category, r.download_url));
            } else {
                lines.push(format!("# {} ({})", r.name, r.category));
            }
            lines.push(format!("# winget install --name \"{}\"", r.name.replace('"', "")));
        }
    } else {
        lines.push("#!/usr/bin/env bash".to_string());
        lines.push("# ToolShelf Machine DNA — macOS/Linux 装机快速恢复参考脚本".to_string());
        lines.push(String::new());
        for r in records {
            lines.push(format!("# {} ({}) -> {}", r.name, r.category, r.download_url));
            lines.push(format!("# {}", r.install_hint));
        }
    }
    lines.join("\n")
}

pub fn export_suitcase_zip(
    data_dir: &Path,
    apps: &[AppItem],
    atlas: &[AtlasItem],
    include_vault: bool,
    output_path: &str,
) -> Result<MachineDnaExportResult, String> {
    let snap = build_snapshot(apps, atlas);
    let snap_json = serde_json::to_string_pretty(&snap).map_err(|e| e.to_string())?;
    let script = build_restore_script(&snap.apps, &snap.platform);

    let file = File::create(output_path).map_err(|e| format!("创建行李箱文件失败: {}", e))?;
    let mut zip = ZipWriter::new(file);
    let opts = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    let mut included = Vec::new();

    zip.start_file("machine_dna.json", opts)
        .map_err(|e| e.to_string())?;
    zip.write_all(snap_json.as_bytes())
        .map_err(|e| e.to_string())?;
    included.push("machine_dna.json".to_string());

    let script_name = if snap.platform == "windows" {
        "restore_tools.ps1"
    } else {
        "restore_tools.sh"
    };
    zip.start_file(script_name, opts)
        .map_err(|e| e.to_string())?;
    zip.write_all(script.as_bytes()).map_err(|e| e.to_string())?;
    included.push(script_name.to_string());

    // Bundle portable config/assets from data_dir
    let mut candidates = vec![
        "cmd_templates.json",
        "workflows.json",
        "custom_sites.json",
        "config.json",
    ];
    if include_vault {
        candidates.push("site_vault.enc.json");
    }

    for fname in candidates {
        let p = data_dir.join(fname);
        if p.is_file() {
            if let Ok(bytes) = fs::read(&p) {
                zip.start_file(format!("data/{}", fname), opts)
                    .map_err(|e| e.to_string())?;
                zip.write_all(&bytes).map_err(|e| e.to_string())?;
                included.push(format!("data/{}", fname));
            }
        }
    }

    zip.finish().map_err(|e| e.to_string())?;
    Ok(MachineDnaExportResult {
        output_path: output_path.to_string(),
        total_apps: snap.total_apps,
        included_files: included.clone(),
        summary: format!(
            "已打包个人数字行李箱（含 {} 个工具基因 + {} 份配置文件）",
            snap.total_apps,
            included.len()
        ),
    })
}

fn app_identity_key(dict_id: &Option<String>, name: &str) -> String {
    if let Some(id) = dict_id {
        if !id.is_empty() {
            return format!("dict:{}", id.to_lowercase());
        }
    }
    format!("name:{}", name.trim().to_lowercase())
}

pub fn diff_with_snapshot(
    snapshot_path: &str,
    current_apps: &[AppItem],
    current_atlas: &[AtlasItem],
) -> Result<MachineDnaDiffResult, String> {
    let p = Path::new(snapshot_path);
    let snap: MachineDnaSnapshot = if p
        .extension()
        .map(|e| e.to_string_lossy().eq_ignore_ascii_case("zip"))
        .unwrap_or(false)
    {
        let file = File::open(p).map_err(|e| format!("打开行李箱 ZIP 失败: {}", e))?;
        let mut archive = zip::ZipArchive::new(file).map_err(|e| e.to_string())?;
        let mut dna_entry = archive
            .by_name("machine_dna.json")
            .map_err(|_| "该 ZIP 中未找到 machine_dna.json".to_string())?;
        let mut raw = String::new();
        dna_entry
            .read_to_string(&mut raw)
            .map_err(|e| e.to_string())?;
        serde_json::from_str(&raw).map_err(|_| "machine_dna.json 格式损坏".to_string())?
    } else {
        let raw = fs::read_to_string(p).map_err(|e| format!("读取 DNA 快照失败: {}", e))?;
        serde_json::from_str(&raw).map_err(|_| "不是有效的 ToolShelf Machine DNA 文件".to_string())?
    };

    let local_snap = build_snapshot(current_apps, current_atlas);
    let local_keys: HashSet<String> = local_snap
        .apps
        .iter()
        .map(|a| app_identity_key(&a.matched_dict_id, &a.name))
        .collect();
    let remote_keys: HashSet<String> = snap
        .apps
        .iter()
        .map(|a| app_identity_key(&a.matched_dict_id, &a.name))
        .collect();

    let mut missing = Vec::new();
    let mut common_count = 0usize;
    for r in &snap.apps {
        let k = app_identity_key(&r.matched_dict_id, &r.name);
        if local_keys.contains(&k) {
            common_count += 1;
        } else {
            missing.push(r.clone());
        }
    }

    let extra: Vec<DnaAppRecord> = local_snap
        .apps
        .into_iter()
        .filter(|a| !remote_keys.contains(&app_identity_key(&a.matched_dict_id, &a.name)))
        .collect();

    let restore_script = build_restore_script(&missing, current_platform());
    Ok(MachineDnaDiffResult {
        remote_machine: snap.machine_name,
        remote_platform: snap.platform,
        remote_exported_at: snap.exported_at,
        missing_on_this_pc: missing,
        extra_on_this_pc: extra,
        common_count,
        restore_script,
    })
}
