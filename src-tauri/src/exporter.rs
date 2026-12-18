use crate::models::{AppConfig, AppItem, AppSource, DictFile, STANDARD_CATEGORIES};
use crate::time_util::now_datetime_str;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupBundle {
    pub schema_version: String,
    pub exported_at: String,
    pub apps: Vec<AppItem>,
    #[serde(default)]
    pub user_dict: Option<DictFile>,
    #[serde(default)]
    pub config: Option<AppConfig>,
}

/// Filter active visible apps for Markdown / CSV inventory export.
fn filter_exportable<'a>(apps: &'a [AppItem], hide_runtimes: bool) -> Vec<&'a AppItem> {
    apps.iter()
        .filter(|a| !a.hidden && !(hide_runtimes && a.is_runtime))
        .collect()
}

/// Generate clean Markdown tables grouped by category (SPEC 3.5).
pub fn build_markdown_inventory(apps: &[AppItem], hide_runtimes: bool) -> String {
    let items = filter_exportable(apps, hide_runtimes);
    let mut grouped: BTreeMap<String, Vec<&AppItem>> = BTreeMap::new();
    for item in &items {
        grouped
            .entry(item.category.clone())
            .or_default()
            .push(*item);
    }

    // Order categories by STANDARD_CATEGORIES first, then custom/unclassified
    let mut ordered_cats: Vec<String> = Vec::new();
    for &std_cat in STANDARD_CATEGORIES {
        if grouped.contains_key(std_cat) {
            ordered_cats.push(std_cat.to_string());
        }
    }
    for cat in grouped.keys() {
        if !ordered_cats.contains(cat) {
            ordered_cats.push(cat.clone());
        }
    }

    let mut out = String::with_capacity(items.len() * 180 + 256);
    out.push_str("# ToolShelf 本地软件资产清单\n\n");
    out.push_str(&format!(
        "- **导出时间**：`{}`\n- **软件总数**：**{}** 款\n\n---\n\n",
        now_datetime_str(),
        items.len()
    ));

    for cat in ordered_cats {
        let Some(group) = grouped.get(&cat) else {
            continue;
        };
        out.push_str(&format!("## {} ({})\n\n", cat, group.len()));
        out.push_str("| 软件名称 | 类型 | 版本号 | 本地更新时间 | 官网 / 下载地址 | 备注 / 简介 |\n");
        out.push_str("| :--- | :---: | :--- | :---: | :--- | :--- |\n");

        for app in group {
            let source_label = match app.source {
                AppSource::Installed => "已安装",
                AppSource::Portable => "绿色便携",
            };
            let date_str = app.local_modified_time.as_deref().unwrap_or("-");
            let url = if !app.download_url.is_empty() {
                app.download_url.as_str()
            } else if !app.homepage.is_empty() {
                app.homepage.as_str()
            } else {
                "-"
            };
            let url_cell = if url.starts_with("http") {
                format!("[打开链接]({})", escape_md_cell(url))
            } else {
                "-".to_string()
            };
            let note = app
                .user_overrides
                .notes
                .as_deref()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or(&app.summary);

            out.push_str(&format!(
                "| {} | {} | `{}` | {} | {} | {} |\n",
                escape_md_cell(&app.name),
                source_label,
                escape_md_cell(&app.version),
                escape_md_cell(date_str),
                url_cell,
                escape_md_cell(note)
            ));
        }
        out.push('\n');
    }

    out
}

fn escape_md_cell(s: &str) -> String {
    s.replace('|', "\\|")
        .replace('\r', "")
        .replace('\n', " ")
        .trim()
        .to_string()
}

/// Generate UTF-8 with BOM (`\xEF\xBB\xBF`) CSV bytes so Windows Excel opens Chinese directly without garbled text (SPEC 3.5).
pub fn build_csv_inventory_bytes(apps: &[AppItem], hide_runtimes: bool) -> Vec<u8> {
    let items = filter_exportable(apps, hide_runtimes);
    let mut csv = String::with_capacity(items.len() * 180 + 128);
    csv.push_str("软件名称,分类,类型,版本号,发行商,本地更新时间,PE编译参考时间,官网地址,下载地址,本地路径,备注\r\n");

    for app in items {
        let source_label = match app.source {
            AppSource::Installed => "已安装",
            AppSource::Portable => "绿色便携",
        };
        let path_str = app
            .exe_path
            .as_deref()
            .or(app.install_location.as_deref())
            .unwrap_or("");
        let notes = app
            .user_overrides
            .notes
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(&app.summary);

        let cols = [
            app.name.as_str(),
            app.category.as_str(),
            source_label,
            app.version.as_str(),
            app.publisher.as_str(),
            app.local_modified_time.as_deref().unwrap_or(""),
            app.pe_build_time.as_deref().unwrap_or("未知"),
            app.homepage.as_str(),
            app.download_url.as_str(),
            path_str,
            notes,
        ];

        let line: Vec<String> = cols.iter().map(|c| escape_csv_field(c)).collect();
        csv.push_str(&line.join(","));
        csv.push_str("\r\n");
    }

    // Prepend UTF-8 BOM (EF BB BF)
    let mut bytes = Vec::with_capacity(3 + csv.len());
    bytes.extend_from_slice(&[0xEF, 0xBB, 0xBF]);
    bytes.extend_from_slice(csv.as_bytes());
    bytes
}

fn escape_csv_field(field: &str) -> String {
    let needs_quotes = field.contains(',')
        || field.contains('"')
        || field.contains('\n')
        || field.contains('\r');
    if needs_quotes {
        format!("\"{}\"", field.replace('"', "\"\""))
    } else {
        field.to_string()
    }
}

/// Export full JSON backup (`apps` + `user_dict` + `config`).
pub fn build_json_backup(
    apps: &[AppItem],
    user_dict: Option<&DictFile>,
    config: &AppConfig,
) -> Result<String, String> {
    let bundle = BackupBundle {
        schema_version: "2.0".to_string(),
        exported_at: now_datetime_str(),
        apps: apps.to_vec(),
        user_dict: user_dict.cloned(),
        config: Some(config.clone()),
    };
    serde_json::to_string_pretty(&bundle).map_err(|e| format!("序列化 JSON 备份失败: {}", e))
}

pub fn write_export_to_disk(
    format: &str,
    dest_path: &Path,
    apps: &[AppItem],
    user_dict: Option<&DictFile>,
    config: &AppConfig,
) -> Result<String, String> {
    match format.to_lowercase().as_str() {
        "md" | "markdown" => {
            let content = build_markdown_inventory(apps, config.hide_runtimes);
            fs::write(dest_path, content.as_bytes())
                .map_err(|e| format!("写入 Markdown 文件失败: {}", e))?;
        }
        "csv" => {
            let bytes = build_csv_inventory_bytes(apps, config.hide_runtimes);
            fs::write(dest_path, &bytes).map_err(|e| format!("写入 CSV 文件失败: {}", e))?;
        }
        "json" => {
            let content = build_json_backup(apps, user_dict, config)?;
            fs::write(dest_path, content.as_bytes())
                .map_err(|e| format!("写入 JSON 备份失败: {}", e))?;
        }
        other => return Err(format!("不支持的导出格式: {}", other)),
    }
    Ok(dest_path.to_string_lossy().to_string())
}
