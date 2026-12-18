use std::path::PathBuf;
use tauri::AppHandle;
use tauri_plugin_dialog::DialogExt;

/// Cross-platform native open-file picker (Win32 IFileDialog / macOS NSOpenPanel / Linux GTK3-Portal).
pub fn pick_open_file(
    app: &AppHandle,
    title: &str,
    filter_pairs: &[(&str, &[&str])],
) -> Option<PathBuf> {
    let mut builder = app.dialog().file().set_title(title);
    for &(label, exts) in filter_pairs {
        if !exts.is_empty() {
            builder = builder.add_filter(label, exts);
        }
    }
    builder.blocking_pick_file().and_then(|fp| fp.into_path().ok())
}

/// Cross-platform native save-file picker.
pub fn pick_save_file(
    app: &AppHandle,
    title: &str,
    default_filename: &str,
    filter_pairs: &[(&str, &[&str])],
) -> Option<PathBuf> {
    let mut builder = app
        .dialog()
        .file()
        .set_title(title)
        .set_file_name(default_filename);
    for &(label, exts) in filter_pairs {
        if !exts.is_empty() {
            builder = builder.add_filter(label, exts);
        }
    }
    builder.blocking_save_file().and_then(|fp| fp.into_path().ok())
}

/// Cross-platform native directory picker.
pub fn pick_directory(app: &AppHandle, title: &str) -> Option<PathBuf> {
    app.dialog()
        .file()
        .set_title(title)
        .blocking_pick_folder()
        .and_then(|fp| fp.into_path().ok())
}
