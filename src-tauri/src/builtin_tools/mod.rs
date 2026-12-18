pub mod assets_tool;
pub mod file_tidy;
pub mod glossary;
pub mod image_tool;
pub mod pdf_tool;
pub mod qr_tool;
pub mod site_vault;
pub mod sys_diag;

use std::path::PathBuf;
use tauri::AppHandle;
use tauri_plugin_dialog::DialogExt;

/// Multi-file native picker for batch PDF / Image operations.
pub fn pick_multiple_files(
    app: &AppHandle,
    title: &str,
    filter_label: &str,
    exts: &[&str],
) -> Vec<PathBuf> {
    app.dialog()
        .file()
        .set_title(title)
        .add_filter(filter_label, exts)
        .blocking_pick_files()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|fp| fp.into_path().ok())
        .collect()
}
