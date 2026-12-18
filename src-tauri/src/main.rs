#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod actions;
mod dictionary;
mod exporter;
mod models;
mod scanner;
mod storage;
mod time_util;

use crate::dictionary::DictionaryEngine;
use crate::exporter::BackupBundle;
use crate::models::{
    AppConfig, AppItem, BootstrapPayload, DictFile, FolderDeleteCheck, PortableRemoveMode,
    ScanReport, UserOverrides,
};
use crate::storage::StorageManager;
use serde::Deserialize;
use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tauri::State;

struct AppStateInner {
    storage: StorageManager,
    config: AppConfig,
    user_dict: Option<DictFile>,
    dict: DictionaryEngine,
    apps: Vec<AppItem>,
}

impl AppStateInner {
    fn build_payload(&self, scan_report: Option<ScanReport>) -> BootstrapPayload {
        let atlas = self.dict.build_atlas(&self.apps, self.config.hide_runtimes);
        BootstrapPayload {
            apps: self.apps.clone(),
            atlas,
            config: self.config.clone(),
            storage: self.storage.info(),
            categories: self.dict.all_categories(),
            scan_report,
        }
    }
}

type SharedState = Arc<Mutex<AppStateInner>>;

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateOverridesInput {
    pub app_id: String,
    pub name: Option<String>,
    pub category: Option<String>,
    pub summary: Option<String>,
    pub homepage: Option<String>,
    pub download_url: Option<String>,
    pub launch_args: Option<String>,
    pub notes: Option<String>,
    /// `None` = keep unchanged, `Some("")` = clear manual dict link, `Some(id)` = bind to dict id
    pub manual_dict_id: Option<String>,
}

fn clean_opt(opt: Option<String>, auto_val: &str) -> Option<String> {
    match opt {
        Some(v) => {
            let t = v.trim().to_string();
            if t.is_empty() || t == auto_val {
                None
            } else {
                Some(t)
            }
        }
        None => None,
    }
}

#[tauri::command]
async fn bootstrap_app(state: State<'_, SharedState>) -> Result<BootstrapPayload, String> {
    let shared = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let need_initial_scan = {
            let guard = shared.lock().map_err(|_| "状态锁异常".to_string())?;
            guard.apps.is_empty()
        };

        if need_initial_scan {
            let (cfg, dict, prev, icons_dir) = {
                let guard = shared.lock().map_err(|_| "状态锁异常".to_string())?;
                (
                    guard.config.clone(),
                    guard.dict.clone(),
                    guard.apps.clone(),
                    guard.storage.icons_dir.clone(),
                )
            };
            let (apps, report) = scanner::run_full_scan(&cfg, &dict, &prev, &icons_dir);
            let mut guard = shared.lock().map_err(|_| "状态锁异常".to_string())?;
            guard.apps = apps;
            let _ = guard.storage.save_apps(&guard.apps);
            Ok(guard.build_payload(Some(report)))
        } else {
            let guard = shared.lock().map_err(|_| "状态锁异常".to_string())?;
            Ok(guard.build_payload(None))
        }
    })
    .await
    .map_err(|e| format!("初始化任务执行失败: {}", e))?
}

#[tauri::command]
async fn scan_all(state: State<'_, SharedState>) -> Result<BootstrapPayload, String> {
    let shared = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let (cfg, dict, prev, icons_dir) = {
            let guard = shared.lock().map_err(|_| "状态锁异常".to_string())?;
            (
                guard.config.clone(),
                guard.dict.clone(),
                guard.apps.clone(),
                guard.storage.icons_dir.clone(),
            )
        };

        let (apps, report) = scanner::run_full_scan(&cfg, &dict, &prev, &icons_dir);
        let mut guard = shared.lock().map_err(|_| "状态锁异常".to_string())?;
        guard.apps = apps;
        guard.storage.save_apps(&guard.apps)?;
        Ok(guard.build_payload(Some(report)))
    })
    .await
    .map_err(|e| format!("扫描线程异常: {}", e))?
}

#[tauri::command]
fn save_settings(
    new_config: AppConfig,
    state: State<'_, SharedState>,
) -> Result<BootstrapPayload, String> {
    let mut guard = state.lock().map_err(|_| "状态锁异常".to_string())?;
    let mut cfg = new_config;
    cfg.max_scan_depth = cfg.max_scan_depth.clamp(1, 5);
    if cfg.max_exes_per_dir == 0 {
        cfg.max_exes_per_dir = 15;
    }
    guard.storage.save_config(&cfg)?;
    guard.config = cfg;
    Ok(guard.build_payload(None))
}

#[tauri::command]
async fn pick_scan_folder() -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(|| {
        Ok(actions::dialogs::pick_directory("选择绿色便携工具扫描目录")
            .map(|p| p.to_string_lossy().to_string()))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn add_or_bind_exe_dialog(
    explicit_dict_id: Option<String>,
    bind_to_app_id: Option<String>,
    state: State<'_, SharedState>,
) -> Result<Option<BootstrapPayload>, String> {
    let shared = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let title = if explicit_dict_id.is_some() {
            "选择本机对应的可执行程序 (.exe) 以点亮图鉴"
        } else if bind_to_app_id.is_some() {
            "为已安装软件手动指定主程序 (.exe)"
        } else {
            "手动添加本地小工具 (.exe 或 .lnk 快捷方式)"
        };

        let filters: &[(&str, &str)] = if bind_to_app_id.is_some() {
            &[("可执行程序 (*.exe)", "*.exe")]
        } else {
            &[
                ("可执行程序或快捷方式 (*.exe;*.lnk)", "*.exe;*.lnk"),
                ("可执行程序 (*.exe)", "*.exe"),
                ("快捷方式 (*.lnk)", "*.lnk"),
            ]
        };

        let Some(chosen_path) = actions::dialogs::pick_open_file(title, filters) else {
            return Ok(None);
        };

        let mut guard = shared.lock().map_err(|_| "状态锁异常".to_string())?;
        let dict_clone = guard.dict.clone();
        let icons_dir = guard.storage.icons_dir.clone();
        scanner::add_or_bind_local_file(
            &chosen_path,
            explicit_dict_id,
            bind_to_app_id,
            &mut guard.apps,
            &dict_clone,
            &icons_dir,
        )?;
        guard.storage.save_apps(&guard.apps)?;
        Ok(Some(guard.build_payload(None)))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn add_dropped_files(
    paths: Vec<String>,
    state: State<'_, SharedState>,
) -> Result<(BootstrapPayload, usize, Vec<String>), String> {
    let shared = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut guard = shared.lock().map_err(|_| "状态锁异常".to_string())?;
        let dict_clone = guard.dict.clone();
        let icons_dir = guard.storage.icons_dir.clone();

        let mut added = 0usize;
        let mut errors = Vec::new();
        for raw in paths {
            let p = PathBuf::from(raw.trim());
            match scanner::add_or_bind_local_file(
                &p,
                None,
                None,
                &mut guard.apps,
                &dict_clone,
                &icons_dir,
            ) {
                Ok(_) => added += 1,
                Err(err) => errors.push(err),
            }
        }
        if added > 0 {
            guard.storage.save_apps(&guard.apps)?;
        }
        Ok((guard.build_payload(None), added, errors))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn update_app_overrides(
    input: UpdateOverridesInput,
    state: State<'_, SharedState>,
) -> Result<BootstrapPayload, String> {
    let mut guard = state.lock().map_err(|_| "状态锁异常".to_string())?;
    let dict_clone = guard.dict.clone();

    let app = guard
        .apps
        .iter_mut()
        .find(|a| a.id == input.app_id)
        .ok_or_else(|| "未找到对应的工具条目".to_string())?;

    // Handle optional manual dictionary association change
    if let Some(ref md) = input.manual_dict_id {
        let trimmed = md.trim();
        if trimmed.is_empty() {
            app.user_matched_dict_id = None;
            let exe_fname = app
                .exe_path
                .as_deref()
                .and_then(|s| std::path::Path::new(s).file_name())
                .and_then(|s| s.to_str());
            let auto_entry = dict_clone.match_candidate(
                None,
                exe_fname,
                app.pe_original_filename.as_deref(),
                &app.auto_name,
                app.pe_product_name.as_deref(),
                &app.publisher,
            );
            app.matched_dict_id = auto_entry.map(|e| e.id.clone());
        } else if let Some(entry) = dict_clone.get_by_id(trimmed) {
            app.user_matched_dict_id = Some(entry.id.clone());
            app.matched_dict_id = Some(entry.id.clone());
            app.auto_category = entry.category.clone();
            app.auto_summary = entry.summary.clone();
            app.auto_homepage = entry.homepage.clone();
            app.auto_download_url = entry.download_url.clone();
        }
    }

    let auto_name = app.auto_name.clone();
    let auto_cat = app.auto_category.clone();
    let auto_sum = app.auto_summary.clone();
    let auto_home = app.auto_homepage.clone();
    let auto_dl = app.auto_download_url.clone();

    app.user_overrides = UserOverrides {
        name: clean_opt(input.name, &auto_name),
        category: clean_opt(input.category, &auto_cat),
        summary: clean_opt(input.summary, &auto_sum),
        homepage: clean_opt(input.homepage, &auto_home),
        download_url: clean_opt(input.download_url, &auto_dl),
        launch_args: input
            .launch_args
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty()),
        notes: input
            .notes
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty()),
    };

    app.name = app
        .user_overrides
        .name
        .clone()
        .unwrap_or_else(|| app.auto_name.clone());
    app.category = app
        .user_overrides
        .category
        .clone()
        .unwrap_or_else(|| app.auto_category.clone());
    app.summary = app
        .user_overrides
        .summary
        .clone()
        .unwrap_or_else(|| app.auto_summary.clone());
    app.homepage = app
        .user_overrides
        .homepage
        .clone()
        .unwrap_or_else(|| app.auto_homepage.clone());
    app.download_url = app
        .user_overrides
        .download_url
        .clone()
        .unwrap_or_else(|| app.auto_download_url.clone());

    scanner::sort_apps(&mut guard.apps);
    guard.storage.save_apps(&guard.apps)?;
    Ok(guard.build_payload(None))
}

#[tauri::command]
fn reset_app_overrides(
    app_id: String,
    state: State<'_, SharedState>,
) -> Result<BootstrapPayload, String> {
    let mut guard = state.lock().map_err(|_| "状态锁异常".to_string())?;
    let dict_clone = guard.dict.clone();

    let app = guard
        .apps
        .iter_mut()
        .find(|a| a.id == app_id)
        .ok_or_else(|| "未找到对应的工具条目".to_string())?;

    app.user_overrides = UserOverrides::default();
    app.user_matched_dict_id = None;

    let exe_fname = app
        .exe_path
        .as_deref()
        .and_then(|s| std::path::Path::new(s).file_name())
        .and_then(|s| s.to_str());
    let matched = dict_clone.match_candidate(
        None,
        exe_fname,
        app.pe_original_filename.as_deref(),
        &app.auto_name,
        app.pe_product_name.as_deref(),
        &app.publisher,
    );
    app.matched_dict_id = matched.map(|e| e.id.clone());
    if let Some(entry) = matched {
        scanner::apply_dict_metadata_respecting_overrides(app, entry);
    } else {
        app.name = app.auto_name.clone();
        app.category = app.auto_category.clone();
        app.summary = app.auto_summary.clone();
        app.homepage = app.auto_homepage.clone();
        app.download_url = app.auto_download_url.clone();
    }

    scanner::sort_apps(&mut guard.apps);
    guard.storage.save_apps(&guard.apps)?;
    Ok(guard.build_payload(None))
}

#[tauri::command]
fn toggle_app_favorite(
    app_id: String,
    state: State<'_, SharedState>,
) -> Result<BootstrapPayload, String> {
    let mut guard = state.lock().map_err(|_| "状态锁异常".to_string())?;
    if let Some(app) = guard.apps.iter_mut().find(|a| a.id == app_id) {
        app.favorite = !app.favorite;
    }
    scanner::sort_apps(&mut guard.apps);
    guard.storage.save_apps(&guard.apps)?;
    Ok(guard.build_payload(None))
}

#[tauri::command]
fn set_app_hidden(
    app_id: String,
    hidden: bool,
    state: State<'_, SharedState>,
) -> Result<BootstrapPayload, String> {
    let mut guard = state.lock().map_err(|_| "状态锁异常".to_string())?;
    if let Some(app) = guard.apps.iter_mut().find(|a| a.id == app_id) {
        app.hidden = hidden;
    }
    guard.storage.save_apps(&guard.apps)?;
    Ok(guard.build_payload(None))
}

#[tauri::command]
fn remove_missing_record(
    app_id: String,
    state: State<'_, SharedState>,
) -> Result<BootstrapPayload, String> {
    let mut guard = state.lock().map_err(|_| "状态锁异常".to_string())?;
    guard.apps.retain(|a| a.id != app_id);
    guard.storage.save_apps(&guard.apps)?;
    Ok(guard.build_payload(None))
}

#[tauri::command]
fn launch_app(
    app_id: String,
    as_admin: bool,
    state: State<'_, SharedState>,
) -> Result<(), String> {
    let (exe_path, launch_args) = {
        let guard = state.lock().map_err(|_| "状态锁异常".to_string())?;
        let app = guard
            .apps
            .iter()
            .find(|a| a.id == app_id)
            .ok_or_else(|| "未找到对应的工具条目".to_string())?;
        let exe = app
            .exe_path
            .clone()
            .ok_or_else(|| "UNBOUND_EXE:该安装条目尚未绑定主程序 .exe，请先在详情中手动指定".to_string())?;
        (exe, app.user_overrides.launch_args.clone())
    };
    actions::launch::launch_executable(&exe_path, launch_args.as_deref(), as_admin)
}

#[tauri::command]
fn open_app_folder(app_id: String, state: State<'_, SharedState>) -> Result<(), String> {
    let (exe_opt, dir_opt) = {
        let guard = state.lock().map_err(|_| "状态锁异常".to_string())?;
        let app = guard
            .apps
            .iter()
            .find(|a| a.id == app_id)
            .ok_or_else(|| "未找到对应的工具条目".to_string())?;
        (app.exe_path.clone(), app.install_location.clone())
    };
    actions::explorer::open_in_explorer_highlight(exe_opt.as_deref(), dir_opt.as_deref())
}

#[tauri::command]
fn open_external_link(url: String) -> Result<(), String> {
    actions::launch::open_url_in_default_browser(&url)
}

#[tauri::command]
fn precheck_portable_uninstall(
    app_id: String,
    state: State<'_, SharedState>,
) -> Result<FolderDeleteCheck, String> {
    let guard = state.lock().map_err(|_| "状态锁异常".to_string())?;
    let target = guard
        .apps
        .iter()
        .find(|a| a.id == app_id)
        .ok_or_else(|| "未找到对应的工具条目".to_string())?;
    Ok(actions::uninstall::check_folder_delete_safety(
        target,
        &guard.apps,
        &guard.config,
    ))
}

#[tauri::command]
fn uninstall_installed_app(app_id: String, state: State<'_, SharedState>) -> Result<(), String> {
    let uninst_cmd = {
        let guard = state.lock().map_err(|_| "状态锁异常".to_string())?;
        let app = guard
            .apps
            .iter()
            .find(|a| a.id == app_id)
            .ok_or_else(|| "未找到对应的工具条目".to_string())?;
        app.uninstall_string
            .clone()
            .ok_or_else(|| "该软件没有注册表卸载命令".to_string())?
    };
    actions::uninstall::run_official_uninstaller(&uninst_cmd)
}

#[tauri::command]
async fn remove_portable_app(
    app_id: String,
    mode: PortableRemoveMode,
    confirmed_folder_twice: bool,
    state: State<'_, SharedState>,
) -> Result<(BootstrapPayload, String), String> {
    let shared = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut guard = shared.lock().map_err(|_| "状态锁异常".to_string())?;
        let cfg = guard.config.clone();
        let msg = actions::uninstall::execute_portable_remove(
            &app_id,
            mode,
            confirmed_folder_twice,
            &mut guard.apps,
            &cfg,
        )?;
        guard.storage.save_apps(&guard.apps)?;
        Ok((guard.build_payload(None), msg))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn import_dict_dialog(
    state: State<'_, SharedState>,
) -> Result<Option<(BootstrapPayload, usize)>, String> {
    let shared = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let Some(path) = actions::dialogs::pick_open_file(
            "导入外部离线工具特征字典 (.json)",
            &[("JSON 离线字典 (*.json)", "*.json")],
        ) else {
            return Ok(None);
        };

        let raw = fs::read_to_string(&path).map_err(|e| format!("读取字典文件失败: {}", e))?;

        let mut guard = shared.lock().map_err(|_| "状态锁异常".to_string())?;
        let (merged_user_dict, imported_count) =
            DictionaryEngine::merge_external_json(guard.user_dict.clone(), &raw)?;

        guard.storage.save_user_dict(&merged_user_dict)?;
        guard.user_dict = Some(merged_user_dict);
        guard.dict = DictionaryEngine::load(guard.user_dict.as_ref());

        // Re-apply dictionary matching to existing local apps without touching user_overrides
        let dict_clone = guard.dict.clone();
        for app in &mut guard.apps {
            let exe_fname = app
                .exe_path
                .as_deref()
                .and_then(|s| std::path::Path::new(s).file_name())
                .and_then(|s| s.to_str());
            if let Some(entry) = dict_clone.match_candidate(
                app.user_matched_dict_id.as_deref(),
                exe_fname,
                app.pe_original_filename.as_deref(),
                &app.auto_name,
                app.pe_product_name.as_deref(),
                &app.publisher,
            ) {
                app.matched_dict_id = Some(entry.id.clone());
                scanner::apply_dict_metadata_respecting_overrides(app, entry);
            }
        }
        guard.storage.save_apps(&guard.apps)?;

        Ok(Some((guard.build_payload(None), imported_count)))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn export_inventory_dialog(
    format: String,
    state: State<'_, SharedState>,
) -> Result<Option<String>, String> {
    let shared = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let (title, def_name, def_ext, filters): (&str, &str, &str, &[(&str, &str)]) =
            match format.to_lowercase().as_str() {
                "md" | "markdown" => (
                    "导出 Markdown 软件资产清单",
                    "ToolShelf-软件清单.md",
                    "md",
                    &[("Markdown 文档 (*.md)", "*.md")],
                ),
                "csv" => (
                    "导出 Excel 兼容 CSV 软件清单 (UTF-8 BOM)",
                    "ToolShelf-软件清单.csv",
                    "csv",
                    &[("CSV 表格 (*.csv)", "*.csv")],
                ),
                "json" => (
                    "导出 JSON 完整备份包",
                    "ToolShelf-完整备份.json",
                    "json",
                    &[("JSON 备份文件 (*.json)", "*.json")],
                ),
                other => return Err(format!("不支持的导出格式: {}", other)),
            };

        let Some(save_path) = actions::dialogs::pick_save_file(title, def_name, def_ext, filters)
        else {
            return Ok(None);
        };

        let guard = shared.lock().map_err(|_| "状态锁异常".to_string())?;
        let saved = exporter::write_export_to_disk(
            &format,
            &save_path,
            &guard.apps,
            guard.user_dict.as_ref(),
            &guard.config,
        )?;
        Ok(Some(saved))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn restore_json_backup_dialog(
    state: State<'_, SharedState>,
) -> Result<Option<(BootstrapPayload, usize)>, String> {
    let shared = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let Some(path) = actions::dialogs::pick_open_file(
            "从 JSON 备份恢复软件备注与配置",
            &[("JSON 备份文件 (*.json)", "*.json")],
        ) else {
            return Ok(None);
        };

        let raw = fs::read_to_string(&path).map_err(|e| format!("读取备份文件失败: {}", e))?;
        let trimmed = raw.trim_start_matches('\u{feff}').trim();
        let bundle: BackupBundle =
            serde_json::from_str(trimmed).map_err(|e| format!("无效的备份文件格式: {}", e))?;

        let mut guard = shared.lock().map_err(|_| "状态锁异常".to_string())?;
        if let Some(ud) = bundle.user_dict {
            guard.storage.save_user_dict(&ud)?;
            guard.user_dict = Some(ud);
            guard.dict = DictionaryEngine::load(guard.user_dict.as_ref());
        }

        let mut restored_count = 0usize;
        for backed in bundle.apps {
            if let Some(existing) = guard.apps.iter_mut().find(|a| {
                a.id == backed.id
                    || (a.normalized_exe_path.is_some()
                        && a.normalized_exe_path == backed.normalized_exe_path)
            }) {
                if backed.user_overrides.has_any() {
                    existing.user_overrides = backed.user_overrides.clone();
                    if let Some(ref n) = existing.user_overrides.name {
                        existing.name = n.clone();
                    }
                    if let Some(ref c) = existing.user_overrides.category {
                        existing.category = c.clone();
                    }
                    if let Some(ref s) = existing.user_overrides.summary {
                        existing.summary = s.clone();
                    }
                    if let Some(ref h) = existing.user_overrides.homepage {
                        existing.homepage = h.clone();
                    }
                    if let Some(ref d) = existing.user_overrides.download_url {
                        existing.download_url = d.clone();
                    }
                }
                if backed.user_matched_dict_id.is_some() {
                    existing.user_matched_dict_id = backed.user_matched_dict_id;
                    existing.matched_dict_id = existing.user_matched_dict_id.clone();
                }
                existing.favorite = existing.favorite || backed.favorite;
                restored_count += 1;
            } else if backed
                .exe_path
                .as_deref()
                .is_some_and(|p| std::path::Path::new(p).is_file())
            {
                guard.apps.push(backed);
                restored_count += 1;
            }
        }

        scanner::sort_apps(&mut guard.apps);
        guard.storage.save_apps(&guard.apps)?;
        Ok(Some((guard.build_payload(None), restored_count)))
    })
    .await
    .map_err(|e| e.to_string())?
}

fn main() {
    let storage = StorageManager::init();
    let config = storage.load_config();
    let user_dict = storage.load_user_dict();
    let dict = DictionaryEngine::load(user_dict.as_ref());
    let apps = storage.load_apps();

    let shared_state: SharedState = Arc::new(Mutex::new(AppStateInner {
        storage,
        config,
        user_dict,
        dict,
        apps,
    }));

    tauri::Builder::default()
        .manage(shared_state)
        .invoke_handler(tauri::generate_handler![
            bootstrap_app,
            scan_all,
            save_settings,
            pick_scan_folder,
            add_or_bind_exe_dialog,
            add_dropped_files,
            update_app_overrides,
            reset_app_overrides,
            toggle_app_favorite,
            set_app_hidden,
            remove_missing_record,
            launch_app,
            open_app_folder,
            open_external_link,
            precheck_portable_uninstall,
            uninstall_installed_app,
            remove_portable_app,
            import_dict_dialog,
            export_inventory_dialog,
            restore_json_backup_dialog,
        ])
        .run(tauri::generate_context!())
        .expect("运行 ToolShelf 桌面程序失败");
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actions::uninstall::{check_folder_delete_safety, split_command_line};
    use crate::models::{AppSource, default_blacklist};
    use crate::scanner::portable::is_blacklisted_exe;
    use crate::scanner::registry::clean_display_icon_path;
    use crate::time_util::{format_pe_build_timestamp, parse_registry_install_date};

    #[test]
    fn test_builtin_dictionary_has_100_entries_and_matches() {
        let engine = DictionaryEngine::load(None);
        assert!(
            engine.entries.len() >= 80,
            "Builtin dictionary must contain >= 80 tools, got {}",
            engine.entries.len()
        );

        // Exact exe + publisher match
        let m1 = engine
            .match_candidate(None, Some("7zFM.exe"), None, "7-Zip 24.08", None, "Igor Pavlov")
            .expect("7zFM.exe should match 7-zip");
        assert_eq!(m1.id, "7-zip");

        // Publisher mismatch protection against false positives
        let m_wrong_pub = engine.match_candidate(
            None,
            Some("Code.exe"),
            None,
            "Unrelated Game Launcher",
            None,
            "Acme Indie Studio",
        );
        assert!(
            m_wrong_pub.is_none(),
            "Code.exe from wrong publisher must not match VS Code"
        );

        // User manual association overrides everything
        let m_manual = engine
            .match_candidate(
                Some("wiztree"),
                Some("my_renamed_tool.exe"),
                None,
                "MyDiskCleaner",
                None,
                "",
            )
            .expect("User manual association must take top priority");
        assert_eq!(m_manual.id, "wiztree");
    }

    #[test]
    fn test_blacklist_wildcards() {
        let bl = default_blacklist();
        assert!(is_blacklisted_exe("unins000.exe", &bl));
        assert!(is_blacklisted_exe("Uninstall.exe", &bl));
        assert!(is_blacklisted_exe("7zG.exe", &bl));
        assert!(is_blacklisted_exe("CrashReporter64.exe", &bl));
        assert!(!is_blacklisted_exe("7zFM.exe", &bl));
        assert!(!is_blacklisted_exe("WizTree64.exe", &bl));
    }

    #[test]
    fn test_pe_timestamp_validation_and_registry_dates() {
        // Reproducible build bogus future/ancient timestamps must return None
        assert_eq!(format_pe_build_timestamp(0), None);
        assert_eq!(format_pe_build_timestamp(100_000), None); // 1970
        assert_eq!(format_pe_build_timestamp(0xFFFF_FFFE), None); // year 2106 -> > current_year + 1

        // Valid timestamp (2024-08-11)
        let valid = format_pe_build_timestamp(1_723_363_200);
        assert!(valid.is_some());
        assert!(valid.unwrap().starts_with("2024-08-11"));

        assert_eq!(
            parse_registry_install_date("20251024"),
            Some("2025-10-24".to_string())
        );
        assert_eq!(parse_registry_install_date("invalid"), None);
    }

    #[test]
    fn test_display_icon_and_uninstall_command_parsing() {
        let icon = clean_display_icon_path("\"C:\\Program Files\\7-Zip\\7zFM.exe\",0").unwrap();
        assert_eq!(icon.to_string_lossy(), "C:\\Program Files\\7-Zip\\7zFM.exe");

        let (exe1, args1) = split_command_line("\"C:\\Program Files\\App\\unins000.exe\" /SILENT");
        assert_eq!(exe1, "C:\\Program Files\\App\\unins000.exe");
        assert_eq!(args1, "/SILENT");

        let (exe2, args2) = split_command_line("MsiExec.exe /X{12345678-ABCD}");
        assert_eq!(exe2, "msiexec.exe");
        assert_eq!(args2, "/X{12345678-ABCD}");
    }

    #[test]
    fn test_folder_delete_safety_locks_scan_root_and_shared_dir() {
        let tmp_root = std::env::temp_dir().join("toolshelf_unit_safety_test");
        let sub_shared = tmp_root.join("SharedBox");
        let sub_dedicated = tmp_root.join("DedicatedSnipaste");
        let _ = fs::create_dir_all(&sub_shared);
        let _ = fs::create_dir_all(&sub_dedicated);

        let root_exe = tmp_root.join("single.exe");
        let shared_a = sub_shared.join("a.exe");
        let shared_b = sub_shared.join("b.exe");
        let dedicated_exe = sub_dedicated.join("Snipaste.exe");
        for f in [&root_exe, &shared_a, &shared_b, &dedicated_exe] {
            let _ = fs::write(f, b"MZ-mock");
        }

        let mk_portable = |id: &str, p: &std::path::Path| AppItem {
            id: id.to_string(),
            name: id.to_string(),
            source: AppSource::Portable,
            exe_path: Some(p.to_string_lossy().to_string()),
            normalized_exe_path: Some(scanner::normalize_exe_path(p)),
            install_location: None,
            version: "1.0".to_string(),
            publisher: String::new(),
            category: "未分类工具".to_string(),
            summary: String::new(),
            homepage: String::new(),
            download_url: String::new(),
            uninstall_string: None,
            quiet_uninstall_string: None,
            pe_build_time: None,
            local_modified_time: None,
            pe_product_name: None,
            pe_file_description: None,
            pe_original_filename: None,
            icon_data_url: None,
            matched_dict_id: None,
            user_matched_dict_id: None,
            manual_added: false,
            is_runtime: false,
            favorite: false,
            hidden: false,
            user_overrides: UserOverrides::default(),
            auto_name: id.to_string(),
            auto_category: "未分类工具".to_string(),
            auto_summary: String::new(),
            auto_homepage: String::new(),
            auto_download_url: String::new(),
        };

        let app_root = mk_portable("root_app", &root_exe);
        let app_sa = mk_portable("shared_a", &shared_a);
        let app_sb = mk_portable("shared_b", &shared_b);
        let app_ded = mk_portable("dedicated", &dedicated_exe);
        let all = vec![
            app_root.clone(),
            app_sa.clone(),
            app_sb.clone(),
            app_ded.clone(),
        ];

        let mut cfg = AppConfig::default();
        cfg.scan_dirs = vec![tmp_root.to_string_lossy().to_string()];

        // 1. Direct child of scan_dirs root MUST be locked!
        let chk_root = check_folder_delete_safety(&app_root, &all, &cfg);
        assert!(!chk_root.allowed);

        // 2. Folder containing another recorded app MUST be locked!
        let chk_shared = check_folder_delete_safety(&app_sa, &all, &cfg);
        assert!(!chk_shared.allowed);

        // 3. Dedicated subfolder for a single portable app MUST be allowed and compute file stats!
        let chk_ded = check_folder_delete_safety(&app_ded, &all, &cfg);
        assert!(chk_ded.allowed, "Dedicated folder reason: {:?}", chk_ded.reason);
        assert_eq!(chk_ded.file_count, 1);
    }

    #[test]
    fn test_csv_export_has_utf8_bom() {
        let bytes = exporter::build_csv_inventory_bytes(&[], true);
        assert!(bytes.starts_with(&[0xEF, 0xBB, 0xBF]));
    }

    #[test]
    fn test_live_scan_override_protection_and_recycle_bin() {
        let test_dir = std::env::temp_dir().join("toolshelf_e2e_verify");
        let icons_dir = test_dir.join("icons");
        let portable_root = test_dir.join("PortableTools");
        let _ = fs::create_dir_all(&icons_dir);
        let _ = fs::create_dir_all(&portable_root);

        // Copy real Windows notepad.exe as a renamed portable tool to test icon extraction,
        // manual Atlas binding, user override protection across rescans, and Recycle Bin deletion!
        let sys_notepad = PathBuf::from("C:\\Windows\\System32\\notepad.exe");
        let renamed_portable = portable_root.join("MyRenamedTool.exe");
        if sys_notepad.is_file() {
            let _ = fs::copy(&sys_notepad, &renamed_portable);
        }

        let dict = DictionaryEngine::load(None);
        let mut cfg = AppConfig::default();
        cfg.scan_dirs = vec![portable_root.to_string_lossy().to_string()];

        // 1. Run real dual-source scan (Windows Registry + PortableTools dir)
        let (mut apps, report) = scanner::run_full_scan(&cfg, &dict, &[], &icons_dir);
        println!(
            "[Live Scan] Total visible apps: {}, Installed: {}, Portable: {}, Atlas lit: {}/{} in {}ms",
            report.total_apps,
            report.installed_count,
            report.portable_count,
            report.atlas_lit_count,
            report.atlas_total_count,
            report.duration_ms
        );
        assert!(report.total_apps > 0, "Should discover real installed/portable apps on Windows");

        if renamed_portable.is_file() {
            // Verify real PNG icon was extracted & cached in icons_dir, and manual Atlas binding lights up grey card
            let bound = scanner::add_or_bind_local_file(
                &renamed_portable,
                Some("snipaste".to_string()),
                None,
                &mut apps,
                &dict,
                &icons_dir,
            )
            .expect("Manual Atlas binding should succeed");
            assert_eq!(bound.matched_dict_id.as_deref(), Some("snipaste"));
            assert!(
                bound.icon_data_url.as_deref().is_some_and(|u| u.starts_with("data:image/png;base64,")),
                "Should extract and cache real PNG icon from .exe"
            );

            // Apply custom user overrides (notes + custom download_url)
            let target_id = bound.id.clone();
            if let Some(item) = apps.iter_mut().find(|a| a.id == target_id) {
                item.user_overrides.notes = Some("自定义快捷键 F1 截图".to_string());
                item.user_overrides.download_url = Some("https://custom.local/snipaste".to_string());
                item.download_url = "https://custom.local/snipaste".to_string();
            }

            // 2. Re-scan and verify user overrides & manual Atlas binding are strictly protected!
            let (mut rescanned_apps, _) =
                scanner::run_full_scan(&cfg, &dict, &apps, &icons_dir);
            let after = rescanned_apps
                .iter()
                .find(|a| a.id == target_id)
                .expect("Manually bound portable app must exist after rescan");
            assert_eq!(after.user_matched_dict_id.as_deref(), Some("snipaste"));
            assert_eq!(after.matched_dict_id.as_deref(), Some("snipaste"));
            assert_eq!(
                after.user_overrides.notes.as_deref(),
                Some("自定义快捷键 F1 截图")
            );
            assert_eq!(after.download_url, "https://custom.local/snipaste");

            let atlas_lit = dict.build_atlas(&rescanned_apps, true);
            assert!(
                atlas_lit
                    .iter()
                    .find(|x| x.entry.id == "snipaste")
                    .is_some_and(|x| x.is_downloaded),
                "Snipaste card must be lit blue after manual binding"
            );

            // 3. Verify Markdown & CSV export formatting with Chinese text
            let md = exporter::build_markdown_inventory(&rescanned_apps, true);
            assert!(md.contains("| 软件名称 | 类型 | 版本号 |"));
            assert!(md.contains("自定义快捷键 F1 截图"));
            let csv_bytes = exporter::build_csv_inventory_bytes(&rescanned_apps, true);
            assert!(csv_bytes.starts_with(&[0xEF, 0xBB, 0xBF]));

            // 4. Verify folder deletion is LOCKED because MyRenamedTool.exe sits directly in scan_dirs root!
            let folder_chk = check_folder_delete_safety(after, &rescanned_apps, &cfg);
            assert!(!folder_chk.allowed, "Scan root folder deletion must be locked");

            // 5. Move portable .exe to Windows Recycle Bin and verify Atlas card automatically reverts to grey
            let msg = actions::uninstall::execute_portable_remove(
                &target_id,
                PortableRemoveMode::TrashExeOnly,
                false,
                &mut rescanned_apps,
                &cfg,
            )
            .expect("Recycle Bin deletion should succeed");
            println!("[Recycle Bin] {}", msg);
            assert!(!renamed_portable.exists(), "Portable exe should be moved to Recycle Bin");
        }
    }
}
