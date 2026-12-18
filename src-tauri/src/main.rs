#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod actions;
mod builtin_tools;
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
    ScanReport, UserOverrides, current_platform,
};
use crate::storage::StorageManager;
use serde::Deserialize;
use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, State};

struct AppStateInner {
    storage: StorageManager,
    config: AppConfig,
    user_dict: Option<DictFile>,
    dict: DictionaryEngine,
    apps: Vec<AppItem>,
    /// Memory-only unlocked master password for SiteVault (never written to disk)
    vault_master_password: Option<String>,
}

impl AppStateInner {
    fn build_payload(&self, scan_report: Option<ScanReport>) -> BootstrapPayload {
        let atlas = self.dict.build_atlas(&self.apps, self.config.hide_runtimes);
        BootstrapPayload {
            platform: current_platform().to_string(),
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
async fn pick_scan_folder(app: AppHandle) -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        Ok(
            actions::dialogs::pick_directory(&app, "选择绿色便携工具扫描目录")
                .map(|p| p.to_string_lossy().to_string()),
        )
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn add_or_bind_exe_dialog(
    app: AppHandle,
    explicit_dict_id: Option<String>,
    bind_to_app_id: Option<String>,
    state: State<'_, SharedState>,
) -> Result<Option<BootstrapPayload>, String> {
    let shared = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let title = if explicit_dict_id.is_some() {
            "选择本机对应的本地程序以点亮图鉴"
        } else if bind_to_app_id.is_some() {
            "为已安装软件手动指定主程序路径"
        } else {
            "手动添加本地小工具"
        };

        let chosen_path = if cfg!(target_os = "windows") {
            if bind_to_app_id.is_some() {
                actions::dialogs::pick_open_file(&app, title, &[("可执行程序", &["exe"])])
            } else {
                actions::dialogs::pick_open_file(
                    &app,
                    title,
                    &[
                        ("可执行程序或快捷方式", &["exe", "lnk"]),
                        ("可执行程序", &["exe"]),
                        ("快捷方式", &["lnk"]),
                    ],
                )
            }
        } else if cfg!(target_os = "macos") {
            actions::dialogs::pick_open_file(&app, title, &[("macOS 应用", &["app"])])
        } else {
            actions::dialogs::pick_open_file(&app, title, &[])
        };

        let Some(chosen_path) = chosen_path else {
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
                app.bundle_id.as_deref(),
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
        app.bundle_id.as_deref(),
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
            .ok_or_else(|| "UNBOUND_EXE:该安装条目尚未绑定主程序路径，请先在详情中手动指定".to_string())?;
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
fn uninstall_installed_app(
    app_id: String,
    state: State<'_, SharedState>,
) -> Result<(BootstrapPayload, String), String> {
    let (uninst_cmd, uninst_kind, exe_path) = {
        let guard = state.lock().map_err(|_| "状态锁异常".to_string())?;
        let app = guard
            .apps
            .iter()
            .find(|a| a.id == app_id)
            .ok_or_else(|| "未找到对应的工具条目".to_string())?;
        (
            app.uninstall_string
                .clone()
                .ok_or_else(|| "该软件没有注册系统卸载命令".to_string())?,
            app.uninstall_kind.clone(),
            app.exe_path.clone(),
        )
    };
    let msg = actions::uninstall::run_official_uninstaller(
        &uninst_cmd,
        uninst_kind.as_deref(),
        exe_path.as_deref(),
    )?;
    let mut guard = state.lock().map_err(|_| "状态锁异常".to_string())?;
    if uninst_kind.as_deref() == Some("trash_app_bundle") {
        guard.apps.retain(|a| a.id != app_id);
        let _ = guard.storage.save_apps(&guard.apps);
    }
    Ok((guard.build_payload(None), msg))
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
    app: AppHandle,
    state: State<'_, SharedState>,
) -> Result<Option<(BootstrapPayload, usize)>, String> {
    let shared = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let Some(path) = actions::dialogs::pick_open_file(
            &app,
            "导入外部离线工具特征字典 (.json)",
            &[("JSON 离线字典", &["json"])],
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

        let dict_clone = guard.dict.clone();
        for app_item in &mut guard.apps {
            let exe_fname = app_item
                .exe_path
                .as_deref()
                .and_then(|s| std::path::Path::new(s).file_name())
                .and_then(|s| s.to_str());
            if let Some(entry) = dict_clone.match_candidate(
                app_item.user_matched_dict_id.as_deref(),
                app_item.bundle_id.as_deref(),
                exe_fname,
                app_item.pe_original_filename.as_deref(),
                &app_item.auto_name,
                app_item.pe_product_name.as_deref(),
                &app_item.publisher,
            ) {
                app_item.matched_dict_id = Some(entry.id.clone());
                scanner::apply_dict_metadata_respecting_overrides(app_item, entry);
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
    app: AppHandle,
    format: String,
    state: State<'_, SharedState>,
) -> Result<Option<String>, String> {
    let shared = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let (title, def_name, filters): (&str, &str, &[(&str, &[&str])]) =
            match format.to_lowercase().as_str() {
                "md" | "markdown" => (
                    "导出 Markdown 软件资产清单",
                    "ToolShelf-软件清单.md",
                    &[("Markdown 文档", &["md"])],
                ),
                "csv" => (
                    "导出 Excel 兼容 CSV 软件清单 (UTF-8 BOM)",
                    "ToolShelf-软件清单.csv",
                    &[("CSV 表格", &["csv"])],
                ),
                "json" => (
                    "导出 JSON 完整备份包",
                    "ToolShelf-完整备份.json",
                    &[("JSON 备份文件", &["json"])],
                ),
                other => return Err(format!("不支持的导出格式: {}", other)),
            };

        let Some(save_path) = actions::dialogs::pick_save_file(&app, title, def_name, filters)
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
    app: AppHandle,
    state: State<'_, SharedState>,
) -> Result<Option<(BootstrapPayload, usize)>, String> {
    let shared = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let Some(path) = actions::dialogs::pick_open_file(
            &app,
            "从 JSON 备份恢复软件备注与配置",
            &[("JSON 备份文件", &["json"])],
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
                .is_some_and(|p| scanner::is_existing_app_path(std::path::Path::new(p)))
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

#[tauri::command]
async fn bt_pick_pdfs(app: AppHandle) -> Result<Vec<builtin_tools::pdf_tool::PdfFileInfo>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let paths: Vec<String> =
            builtin_tools::pick_multiple_files(&app, "选择 PDF 文件（可多选）", "PDF 文档", &["pdf"])
                .into_iter()
                .map(|p| p.to_string_lossy().to_string())
                .collect();
        Ok(builtin_tools::pdf_tool::inspect_pdfs(&paths))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn bt_merge_pdfs(app: AppHandle, paths: Vec<String>) -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let Some(out) = actions::dialogs::pick_save_file(
            &app,
            "保存合并后的 PDF 文件",
            "ToolShelf-合并文档.pdf",
            &[("PDF 文档", &["pdf"])],
        ) else {
            return Ok(None);
        };
        builtin_tools::pdf_tool::merge_pdfs(&paths, &out).map(Some)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn bt_edit_pdf(
    app: AppHandle,
    input_path: String,
    delete_pages: Vec<u32>,
    rotate_deg: i64,
) -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let Some(out) = actions::dialogs::pick_save_file(
            &app,
            "保存处理后的 PDF 文件",
            "ToolShelf-已编辑.pdf",
            &[("PDF 文档", &["pdf"])],
        ) else {
            return Ok(None);
        };
        builtin_tools::pdf_tool::edit_pdf_pages(
            std::path::Path::new(&input_path),
            &delete_pages,
            rotate_deg,
            &out,
        )
        .map(Some)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn bt_split_pdf(app: AppHandle, input_path: String) -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let Some(dir) = actions::dialogs::pick_directory(&app, "选择拆分单页 PDF 输出目录") else {
            return Ok(None);
        };
        builtin_tools::pdf_tool::split_pdf_to_dir(std::path::Path::new(&input_path), &dir).map(Some)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn bt_pick_images(app: AppHandle) -> Result<Vec<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        Ok(builtin_tools::pick_multiple_files(
            &app,
            "选择图片文件（可多选）",
            "图片文件",
            &["png", "jpg", "jpeg", "webp", "bmp"],
        )
        .into_iter()
        .map(|p| p.to_string_lossy().to_string())
        .collect())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn bt_compress_images(
    app: AppHandle,
    paths: Vec<String>,
    format: String,
    quality: u8,
    max_width: Option<u32>,
) -> Result<Option<builtin_tools::image_tool::ImageCompressReport>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let Some(dir) = actions::dialogs::pick_directory(&app, "选择压缩后图片保存目录") else {
            return Ok(None);
        };
        builtin_tools::image_tool::compress_images_batch(&paths, &format, quality, max_width, &dir)
            .map(Some)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn bt_stitch_images(
    app: AppHandle,
    paths: Vec<String>,
    direction: String,
    gap_px: u32,
) -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let Some(out) = actions::dialogs::pick_save_file(
            &app,
            "保存拼接后的长图",
            "ToolShelf-拼图.png",
            &[("PNG 图片", &["png"]), ("JPG 图片", &["jpg"])],
        ) else {
            return Ok(None);
        };
        builtin_tools::image_tool::stitch_images(&paths, &direction, gap_px, &out).map(Some)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn bt_tidy_preview(
    dir: String,
    opts: builtin_tools::file_tidy::TidyOptions,
) -> Result<Vec<builtin_tools::file_tidy::TidyOp>, String> {
    builtin_tools::file_tidy::preview_tidy(std::path::Path::new(&dir), &opts)
}

#[tauri::command]
fn bt_tidy_execute(
    ops: Vec<builtin_tools::file_tidy::TidyOp>,
    state: State<'_, SharedState>,
) -> Result<(usize, usize, usize), String> {
    let data_dir = state
        .lock()
        .map_err(|_| "状态锁异常".to_string())?
        .storage
        .data_dir
        .clone();
    let (done, skipped) = builtin_tools::file_tidy::execute_tidy(&ops, &data_dir)?;
    let undo_cnt = builtin_tools::file_tidy::undo_batch_count(&data_dir);
    Ok((done, skipped, undo_cnt))
}

#[tauri::command]
fn bt_tidy_undo(state: State<'_, SharedState>) -> Result<(String, usize), String> {
    let data_dir = state
        .lock()
        .map_err(|_| "状态锁异常".to_string())?
        .storage
        .data_dir
        .clone();
    let msg = builtin_tools::file_tidy::undo_last_tidy(&data_dir)?;
    let undo_cnt = builtin_tools::file_tidy::undo_batch_count(&data_dir);
    Ok((msg, undo_cnt))
}

#[tauri::command]
fn bt_tidy_undo_count(state: State<'_, SharedState>) -> Result<usize, String> {
    let data_dir = state
        .lock()
        .map_err(|_| "状态锁异常".to_string())?
        .storage
        .data_dir
        .clone();
    Ok(builtin_tools::file_tidy::undo_batch_count(&data_dir))
}

#[tauri::command]
fn bt_qr_svg(content: String) -> Result<String, String> {
    builtin_tools::qr_tool::generate_qr_svg(&content)
}

#[tauri::command]
async fn bt_qr_save_png(app: AppHandle, content: String) -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let Some(out) = actions::dialogs::pick_save_file(
            &app,
            "保存高清二维码 PNG",
            "ToolShelf-QRCode.png",
            &[("PNG 图片", &["png"])],
        ) else {
            return Ok(None);
        };
        builtin_tools::qr_tool::save_qr_png(&content, &out).map(Some)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn bt_cmd_list(state: State<'_, SharedState>) -> Result<Vec<builtin_tools::assets_tool::CmdTemplate>, String> {
    let data_dir = state.lock().map_err(|_| "状态锁异常".to_string())?.storage.data_dir.clone();
    Ok(builtin_tools::assets_tool::load_all_templates(&data_dir))
}

#[tauri::command]
fn bt_cmd_save(
    tpl: builtin_tools::assets_tool::CmdTemplate,
    state: State<'_, SharedState>,
) -> Result<Vec<builtin_tools::assets_tool::CmdTemplate>, String> {
    let data_dir = state.lock().map_err(|_| "状态锁异常".to_string())?.storage.data_dir.clone();
    builtin_tools::assets_tool::save_custom_template(&data_dir, tpl)
}

#[tauri::command]
fn bt_cmd_delete(
    id: String,
    state: State<'_, SharedState>,
) -> Result<Vec<builtin_tools::assets_tool::CmdTemplate>, String> {
    let data_dir = state.lock().map_err(|_| "状态锁异常".to_string())?.storage.data_dir.clone();
    builtin_tools::assets_tool::delete_custom_template(&data_dir, &id)
}

#[tauri::command]
fn bt_glossary_list(
    state: State<'_, SharedState>,
) -> Result<Vec<builtin_tools::glossary::GlossaryItem>, String> {
    let data_dir = state.lock().map_err(|_| "状态锁异常".to_string())?.storage.data_dir.clone();
    Ok(builtin_tools::glossary::load_all_glossary(&data_dir))
}

#[tauri::command]
fn bt_glossary_save(
    item: builtin_tools::glossary::GlossaryItem,
    state: State<'_, SharedState>,
) -> Result<Vec<builtin_tools::glossary::GlossaryItem>, String> {
    let data_dir = state.lock().map_err(|_| "状态锁异常".to_string())?.storage.data_dir.clone();
    builtin_tools::glossary::save_custom_glossary(&data_dir, item)
}

#[tauri::command]
fn bt_glossary_delete(
    id: String,
    state: State<'_, SharedState>,
) -> Result<Vec<builtin_tools::glossary::GlossaryItem>, String> {
    let data_dir = state.lock().map_err(|_| "状态锁异常".to_string())?.storage.data_dir.clone();
    builtin_tools::glossary::delete_custom_glossary(&data_dir, &id)
}

#[tauri::command]
fn bt_save_list(state: State<'_, SharedState>) -> Result<Vec<builtin_tools::assets_tool::SaveTarget>, String> {
    let data_dir = state.lock().map_err(|_| "状态锁异常".to_string())?.storage.data_dir.clone();
    Ok(builtin_tools::assets_tool::list_save_targets(&data_dir))
}

#[tauri::command]
fn bt_save_add_custom(
    name: String,
    kind: String,
    path: String,
    state: State<'_, SharedState>,
) -> Result<Vec<builtin_tools::assets_tool::SaveTarget>, String> {
    let data_dir = state.lock().map_err(|_| "状态锁异常".to_string())?.storage.data_dir.clone();
    builtin_tools::assets_tool::add_custom_save_target(&data_dir, name, kind, path)
}

#[tauri::command]
async fn bt_save_create_snapshot(
    target_id: String,
    state: State<'_, SharedState>,
) -> Result<String, String> {
    let data_dir = state.lock().map_err(|_| "状态锁异常".to_string())?.storage.data_dir.clone();
    tauri::async_runtime::spawn_blocking(move || {
        builtin_tools::assets_tool::create_snapshot(&data_dir, &target_id)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn bt_save_list_snapshots(
    target_id: String,
    state: State<'_, SharedState>,
) -> Result<Vec<builtin_tools::assets_tool::SnapshotFile>, String> {
    let data_dir = state.lock().map_err(|_| "状态锁异常".to_string())?.storage.data_dir.clone();
    Ok(builtin_tools::assets_tool::list_snapshots(&data_dir, &target_id))
}

#[tauri::command]
async fn bt_save_restore_snapshot(
    zip_path: String,
    target_dir: String,
) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        builtin_tools::assets_tool::restore_snapshot(
            std::path::Path::new(&zip_path),
            std::path::Path::new(&target_dir),
        )
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn bt_diag_path() -> builtin_tools::sys_diag::PathHealthReport {
    builtin_tools::sys_diag::inspect_env_path()
}

#[tauri::command]
fn bt_diag_clean_user_path(state: State<'_, SharedState>) -> Result<String, String> {
    let data_dir = state.lock().map_err(|_| "状态锁异常".to_string())?.storage.data_dir.clone();
    builtin_tools::sys_diag::clean_user_env_path(&data_dir)
}

#[tauri::command]
async fn bt_diag_ports() -> Result<Vec<builtin_tools::sys_diag::ListeningPort>, String> {
    tauri::async_runtime::spawn_blocking(builtin_tools::sys_diag::scan_listening_ports)
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
fn bt_diag_kill_pid(pid: u32) -> Result<String, String> {
    builtin_tools::sys_diag::kill_process_by_pid(pid)
}

#[tauri::command]
fn bt_diag_hosts_read() -> Result<String, String> {
    builtin_tools::sys_diag::read_system_hosts()
}

#[tauri::command]
fn bt_diag_hosts_profiles(
    state: State<'_, SharedState>,
) -> Result<Vec<builtin_tools::sys_diag::HostsProfile>, String> {
    let data_dir = state.lock().map_err(|_| "状态锁异常".to_string())?.storage.data_dir.clone();
    Ok(builtin_tools::sys_diag::list_hosts_profiles(&data_dir))
}

#[tauri::command]
fn bt_diag_hosts_save_profile(
    name: String,
    content: String,
    state: State<'_, SharedState>,
) -> Result<Vec<builtin_tools::sys_diag::HostsProfile>, String> {
    let data_dir = state.lock().map_err(|_| "状态锁异常".to_string())?.storage.data_dir.clone();
    builtin_tools::sys_diag::save_hosts_profile(&data_dir, name, content)
}

#[tauri::command]
fn bt_diag_hosts_apply(content: String) -> Result<String, String> {
    builtin_tools::sys_diag::apply_system_hosts(&content)
}

#[tauri::command]
fn bt_vault_load(
    state: State<'_, SharedState>,
) -> Result<builtin_tools::site_vault::SiteVaultPayload, String> {
    let guard = state.lock().map_err(|_| "状态锁异常".to_string())?;
    Ok(builtin_tools::site_vault::build_vault_payload(
        &guard.storage.data_dir,
        guard.vault_master_password.as_deref(),
    ))
}

#[tauri::command]
fn bt_vault_unlock(
    master_password: String,
    state: State<'_, SharedState>,
) -> Result<builtin_tools::site_vault::SiteVaultPayload, String> {
    let mut guard = state.lock().map_err(|_| "状态锁异常".to_string())?;
    builtin_tools::site_vault::verify_master_password(&guard.storage.data_dir, &master_password)?;
    guard.vault_master_password = Some(master_password);
    Ok(builtin_tools::site_vault::build_vault_payload(
        &guard.storage.data_dir,
        guard.vault_master_password.as_deref(),
    ))
}

#[tauri::command]
fn bt_vault_lock(
    state: State<'_, SharedState>,
) -> Result<builtin_tools::site_vault::SiteVaultPayload, String> {
    let mut guard = state.lock().map_err(|_| "状态锁异常".to_string())?;
    guard.vault_master_password = None;
    Ok(builtin_tools::site_vault::build_vault_payload(
        &guard.storage.data_dir,
        None,
    ))
}

#[tauri::command]
fn bt_vault_set_master(
    new_master_password: Option<String>,
    state: State<'_, SharedState>,
) -> Result<builtin_tools::site_vault::SiteVaultPayload, String> {
    let mut guard = state.lock().map_err(|_| "状态锁异常".to_string())?;
    let trimmed = new_master_password
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    builtin_tools::site_vault::set_or_change_master_password(
        &guard.storage.data_dir,
        guard.vault_master_password.as_deref(),
        trimmed.as_deref(),
    )?;
    guard.vault_master_password = trimmed;
    Ok(builtin_tools::site_vault::build_vault_payload(
        &guard.storage.data_dir,
        guard.vault_master_password.as_deref(),
    ))
}

#[tauri::command]
fn bt_vault_save_cred(
    site_id: String,
    username: String,
    password: String,
    note: String,
    totp_secret: Option<String>,
    state: State<'_, SharedState>,
) -> Result<builtin_tools::site_vault::SiteVaultPayload, String> {
    let guard = state.lock().map_err(|_| "状态锁异常".to_string())?;
    builtin_tools::site_vault::save_site_credential(
        &guard.storage.data_dir,
        guard.vault_master_password.as_deref(),
        &site_id,
        username,
        password,
        note,
        totp_secret.unwrap_or_default(),
    )
}

#[tauri::command]
fn bt_vault_add_site(
    name: String,
    category: String,
    url: String,
    description: String,
    state: State<'_, SharedState>,
) -> Result<builtin_tools::site_vault::SiteVaultPayload, String> {
    let guard = state.lock().map_err(|_| "状态锁异常".to_string())?;
    builtin_tools::site_vault::add_custom_site(
        &guard.storage.data_dir,
        guard.vault_master_password.as_deref(),
        name,
        category,
        url,
        description,
    )
}

#[tauri::command]
fn bt_vault_del_site(
    site_id: String,
    state: State<'_, SharedState>,
) -> Result<builtin_tools::site_vault::SiteVaultPayload, String> {
    let guard = state.lock().map_err(|_| "状态锁异常".to_string())?;
    builtin_tools::site_vault::delete_custom_site(
        &guard.storage.data_dir,
        guard.vault_master_password.as_deref(),
        &site_id,
    )
}

#[tauri::command]
fn bt_vault_gen_password(len: usize) -> String {
    builtin_tools::site_vault::generate_strong_password(len)
}

#[tauri::command]
async fn bt_vault_export_tsvault(
    app: AppHandle,
    state: State<'_, SharedState>,
) -> Result<Option<String>, String> {
    let data_dir = {
        let guard = state.lock().map_err(|_| "状态锁异常".to_string())?;
        guard.storage.data_dir.clone()
    };
    tauri::async_runtime::spawn_blocking(move || {
        use tauri_plugin_dialog::DialogExt;
        let picked = app
            .dialog()
            .file()
            .set_title("导出加密密码箱备份 (.tsvault)")
            .set_file_name("ToolShelf-Vault.tsvault")
            .add_filter("ToolShelf Vault", &["tsvault"])
            .blocking_save_file();
        let Some(fp) = picked else {
            return Ok(None);
        };
        let path = fp.into_path().map_err(|e| e.to_string())?;
        builtin_tools::site_vault::export_tsvault(&data_dir, &path).map(Some)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn bt_vault_import_tsvault(
    app: AppHandle,
    state: State<'_, SharedState>,
) -> Result<Option<builtin_tools::site_vault::SiteVaultPayload>, String> {
    let (data_dir, master) = {
        let guard = state.lock().map_err(|_| "状态锁异常".to_string())?;
        (guard.storage.data_dir.clone(), guard.vault_master_password.clone())
    };
    tauri::async_runtime::spawn_blocking(move || {
        use tauri_plugin_dialog::DialogExt;
        let picked = app
            .dialog()
            .file()
            .set_title("导入加密密码箱备份 (.tsvault)")
            .add_filter("ToolShelf Vault", &["tsvault", "json"])
            .blocking_pick_file();
        let Some(fp) = picked else {
            return Ok(None);
        };
        let path = fp.into_path().map_err(|e| e.to_string())?;
        builtin_tools::site_vault::import_tsvault(&data_dir, &path, master.as_deref()).map(Some)
    })
    .await
    .map_err(|e| e.to_string())?
}

// ==================== v3.0 Crypto & Hash ====================

#[tauri::command]
async fn bt_pick_any_files(app: AppHandle, title: Option<String>) -> Result<Vec<String>, String> {
    let t = title.unwrap_or_else(|| "选择一个或多个文件".to_string());
    tauri::async_runtime::spawn_blocking(move || {
        use tauri_plugin_dialog::DialogExt;
        Ok(app
            .dialog()
            .file()
            .set_title(&t)
            .blocking_pick_files()
            .unwrap_or_default()
            .into_iter()
            .filter_map(|fp| fp.into_path().ok())
            .map(|p| p.to_string_lossy().to_string())
            .collect())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn bt_file_hash(paths: Vec<String>) -> Result<Vec<builtin_tools::crypto_tool::FileHashResult>, String> {
    tauri::async_runtime::spawn_blocking(move || builtin_tools::crypto_tool::hash_files(&paths))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn bt_file_encrypt(
    input_path: String,
    password: String,
) -> Result<builtin_tools::crypto_tool::FileCryptoResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        builtin_tools::crypto_tool::encrypt_file(&input_path, &password)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn bt_file_decrypt(
    input_path: String,
    password: String,
) -> Result<builtin_tools::crypto_tool::FileCryptoResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        builtin_tools::crypto_tool::decrypt_file(&input_path, &password)
    })
    .await
    .map_err(|e| e.to_string())?
}

// ==================== v3.0 Local Search ====================

#[tauri::command]
fn bt_search_dirs_get(state: State<'_, SharedState>) -> Result<Vec<String>, String> {
    let guard = state.lock().map_err(|_| "状态锁异常".to_string())?;
    Ok(builtin_tools::local_search::load_search_dirs(&guard.storage.data_dir))
}

#[tauri::command]
fn bt_search_dirs_save(
    dirs: Vec<String>,
    state: State<'_, SharedState>,
) -> Result<Vec<String>, String> {
    let guard = state.lock().map_err(|_| "状态锁异常".to_string())?;
    builtin_tools::local_search::save_search_dirs(&guard.storage.data_dir, dirs)
}

#[tauri::command]
async fn bt_local_search(
    query: String,
    search_content: bool,
    search_pdf: bool,
    state: State<'_, SharedState>,
) -> Result<builtin_tools::local_search::LocalSearchResponse, String> {
    let data_dir = {
        let guard = state.lock().map_err(|_| "状态锁异常".to_string())?;
        guard.storage.data_dir.clone()
    };
    tauri::async_runtime::spawn_blocking(move || {
        builtin_tools::local_search::run_local_search(&data_dir, &query, search_content, search_pdf, 80)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn bt_open_local_path(path: String, reveal_parent: bool) -> Result<(), String> {
    let p = PathBuf::from(&path);
    if !p.exists() {
        return Err("路径不存在".to_string());
    }
    if reveal_parent {
        if p.is_dir() {
            actions::explorer::open_in_explorer_highlight(None, Some(&path))
        } else {
            actions::explorer::open_in_explorer_highlight(Some(&path), None)
        }
    } else {
        #[cfg(target_os = "windows")]
        {
            std::process::Command::new("explorer.exe")
                .arg(&path)
                .spawn()
                .map_err(|e| format!("打开路径失败: {}", e))?;
            Ok(())
        }
        #[cfg(target_os = "macos")]
        {
            std::process::Command::new("/usr/bin/open")
                .arg(&path)
                .spawn()
                .map_err(|e| format!("打开路径失败: {}", e))?;
            Ok(())
        }
        #[cfg(not(any(target_os = "windows", target_os = "macos")))]
        {
            std::process::Command::new("xdg-open")
                .arg(&path)
                .spawn()
                .map_err(|e| format!("打开路径失败: {}", e))?;
            Ok(())
        }
    }
}

// ==================== v3.0 Dynamic Drop Shelf (灵动暂存岛) ====================

#[tauri::command]
fn bt_shelf_list(state: State<'_, SharedState>) -> Result<Vec<builtin_tools::drop_shelf::ShelfItem>, String> {
    let guard = state.lock().map_err(|_| "状态锁异常".to_string())?;
    Ok(builtin_tools::drop_shelf::list_shelf_items(&guard.storage.data_dir))
}

#[tauri::command]
fn bt_shelf_add(
    paths: Vec<String>,
    state: State<'_, SharedState>,
) -> Result<Vec<builtin_tools::drop_shelf::ShelfItem>, String> {
    let guard = state.lock().map_err(|_| "状态锁异常".to_string())?;
    builtin_tools::drop_shelf::add_shelf_items(&guard.storage.data_dir, paths)
}

#[tauri::command]
fn bt_shelf_remove(
    id: String,
    state: State<'_, SharedState>,
) -> Result<Vec<builtin_tools::drop_shelf::ShelfItem>, String> {
    let guard = state.lock().map_err(|_| "状态锁异常".to_string())?;
    builtin_tools::drop_shelf::remove_shelf_item(&guard.storage.data_dir, &id)
}

#[tauri::command]
fn bt_shelf_clear(state: State<'_, SharedState>) -> Result<Vec<builtin_tools::drop_shelf::ShelfItem>, String> {
    let guard = state.lock().map_err(|_| "状态锁异常".to_string())?;
    builtin_tools::drop_shelf::clear_shelf(&guard.storage.data_dir)
}

#[tauri::command]
async fn bt_shelf_transfer(
    app: AppHandle,
    ids: Vec<String>,
    move_files: bool,
    state: State<'_, SharedState>,
) -> Result<Option<builtin_tools::drop_shelf::ShelfTransferResult>, String> {
    let data_dir = {
        let guard = state.lock().map_err(|_| "状态锁异常".to_string())?;
        guard.storage.data_dir.clone()
    };
    tauri::async_runtime::spawn_blocking(move || {
        use tauri_plugin_dialog::DialogExt;
        let picked = app
            .dialog()
            .file()
            .set_title(if move_files {
                "选择要移动到的目标文件夹"
            } else {
                "选择要复制到的目标文件夹"
            })
            .blocking_pick_folder();
        let Some(fp) = picked else {
            return Ok(None);
        };
        let dir = fp.into_path().map_err(|e| e.to_string())?;
        builtin_tools::drop_shelf::transfer_shelf_items(
            &data_dir,
            ids,
            &dir.to_string_lossy(),
            move_files,
        )
        .map(Some)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn bt_shelf_zip(
    app: AppHandle,
    ids: Vec<String>,
    state: State<'_, SharedState>,
) -> Result<Option<builtin_tools::drop_shelf::ShelfTransferResult>, String> {
    let data_dir = {
        let guard = state.lock().map_err(|_| "状态锁异常".to_string())?;
        guard.storage.data_dir.clone()
    };
    tauri::async_runtime::spawn_blocking(move || {
        use tauri_plugin_dialog::DialogExt;
        let picked = app
            .dialog()
            .file()
            .set_title("将暂存岛文件打包为 ZIP")
            .set_file_name("ToolShelf-Staged.zip")
            .add_filter("ZIP Archive", &["zip"])
            .blocking_save_file();
        let Some(fp) = picked else {
            return Ok(None);
        };
        let path = fp.into_path().map_err(|e| e.to_string())?;
        builtin_tools::drop_shelf::zip_shelf_items(&data_dir, ids, &path.to_string_lossy())
            .map(Some)
    })
    .await
    .map_err(|e| e.to_string())?
}

// ==================== v3.0 Offline Workflows (快捷指令) ====================

#[tauri::command]
fn bt_wf_list(state: State<'_, SharedState>) -> Result<Vec<builtin_tools::workflow_engine::WorkflowDef>, String> {
    let guard = state.lock().map_err(|_| "状态锁异常".to_string())?;
    Ok(builtin_tools::workflow_engine::load_workflows(&guard.storage.data_dir))
}

#[tauri::command]
fn bt_wf_save(
    workflow: builtin_tools::workflow_engine::WorkflowDef,
    state: State<'_, SharedState>,
) -> Result<Vec<builtin_tools::workflow_engine::WorkflowDef>, String> {
    let guard = state.lock().map_err(|_| "状态锁异常".to_string())?;
    builtin_tools::workflow_engine::upsert_workflow(&guard.storage.data_dir, workflow)
}

#[tauri::command]
fn bt_wf_delete(
    id: String,
    state: State<'_, SharedState>,
) -> Result<Vec<builtin_tools::workflow_engine::WorkflowDef>, String> {
    let guard = state.lock().map_err(|_| "状态锁异常".to_string())?;
    builtin_tools::workflow_engine::delete_workflow(&guard.storage.data_dir, &id)
}

#[tauri::command]
fn bt_wf_toggle_pin(
    id: String,
    state: State<'_, SharedState>,
) -> Result<Vec<builtin_tools::workflow_engine::WorkflowDef>, String> {
    let guard = state.lock().map_err(|_| "状态锁异常".to_string())?;
    builtin_tools::workflow_engine::toggle_pin_workflow(&guard.storage.data_dir, &id)
}

#[tauri::command]
async fn bt_wf_run(
    workflow_id: String,
    input_files: Vec<String>,
    runtime_password: Option<String>,
    state: State<'_, SharedState>,
) -> Result<builtin_tools::workflow_engine::WorkflowRunResult, String> {
    let data_dir = {
        let guard = state.lock().map_err(|_| "状态锁异常".to_string())?;
        guard.storage.data_dir.clone()
    };
    tauri::async_runtime::spawn_blocking(move || {
        builtin_tools::workflow_engine::run_workflow(
            &data_dir,
            &workflow_id,
            input_files,
            runtime_password,
        )
    })
    .await
    .map_err(|e| e.to_string())?
}

// ==================== v3.0 Machine DNA (个人数字行李箱) ====================

#[tauri::command]
fn bt_dna_preview(state: State<'_, SharedState>) -> Result<builtin_tools::machine_dna::MachineDnaSnapshot, String> {
    let guard = state.lock().map_err(|_| "状态锁异常".to_string())?;
    let atlas = guard.dict.build_atlas(&guard.apps, guard.config.hide_runtimes);
    Ok(builtin_tools::machine_dna::build_snapshot(&guard.apps, &atlas))
}

#[tauri::command]
async fn bt_dna_export(
    app: AppHandle,
    include_vault: bool,
    state: State<'_, SharedState>,
) -> Result<Option<builtin_tools::machine_dna::MachineDnaExportResult>, String> {
    let (data_dir, apps, atlas) = {
        let guard = state.lock().map_err(|_| "状态锁异常".to_string())?;
        let atlas = guard.dict.build_atlas(&guard.apps, guard.config.hide_runtimes);
        (guard.storage.data_dir.clone(), guard.apps.clone(), atlas)
    };
    tauri::async_runtime::spawn_blocking(move || {
        use tauri_plugin_dialog::DialogExt;
        let picked = app
            .dialog()
            .file()
            .set_title("打包个人数字行李箱 (.zip)")
            .set_file_name("ToolShelf-Machine-DNA.zip")
            .add_filter("Digital Suitcase ZIP", &["zip"])
            .blocking_save_file();
        let Some(fp) = picked else {
            return Ok(None);
        };
        let path = fp.into_path().map_err(|e| e.to_string())?;
        builtin_tools::machine_dna::export_suitcase_zip(
            &data_dir,
            &apps,
            &atlas,
            include_vault,
            &path.to_string_lossy(),
        )
        .map(Some)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn bt_dna_diff_dialog(
    app: AppHandle,
    state: State<'_, SharedState>,
) -> Result<Option<builtin_tools::machine_dna::MachineDnaDiffResult>, String> {
    let (apps, atlas) = {
        let guard = state.lock().map_err(|_| "状态锁异常".to_string())?;
        let atlas = guard.dict.build_atlas(&guard.apps, guard.config.hide_runtimes);
        (guard.apps.clone(), atlas)
    };
    tauri::async_runtime::spawn_blocking(move || {
        use tauri_plugin_dialog::DialogExt;
        let picked = app
            .dialog()
            .file()
            .set_title("选择另一台电脑的数字行李箱 (.zip) 或 machine_dna.json")
            .add_filter("Machine DNA", &["zip", "json"])
            .blocking_pick_file();
        let Some(fp) = picked else {
            return Ok(None);
        };
        let path = fp.into_path().map_err(|e| e.to_string())?;
        builtin_tools::machine_dna::diff_with_snapshot(&path.to_string_lossy(), &apps, &atlas)
            .map(Some)
    })
    .await
    .map_err(|e| e.to_string())?
}

// ==================== v3.0 Micro-Plugins (离线微插件工坊) ====================

#[tauri::command]
fn bt_plugins_list(state: State<'_, SharedState>) -> Result<Vec<builtin_tools::plugin_hub::MicroPlugin>, String> {
    let guard = state.lock().map_err(|_| "状态锁异常".to_string())?;
    Ok(builtin_tools::plugin_hub::list_plugins(&guard.storage.data_dir))
}

#[tauri::command]
fn bt_plugins_save(
    plugin: builtin_tools::plugin_hub::MicroPlugin,
    state: State<'_, SharedState>,
) -> Result<Vec<builtin_tools::plugin_hub::MicroPlugin>, String> {
    let guard = state.lock().map_err(|_| "状态锁异常".to_string())?;
    builtin_tools::plugin_hub::save_plugin(&guard.storage.data_dir, plugin)
}

#[tauri::command]
async fn bt_plugins_import_dialog(
    app: AppHandle,
    state: State<'_, SharedState>,
) -> Result<Option<Vec<builtin_tools::plugin_hub::MicroPlugin>>, String> {
    let data_dir = {
        let guard = state.lock().map_err(|_| "状态锁异常".to_string())?;
        guard.storage.data_dir.clone()
    };
    tauri::async_runtime::spawn_blocking(move || {
        use tauri_plugin_dialog::DialogExt;
        let picked = app
            .dialog()
            .file()
            .set_title("导入 ToolShelf 离线微插件 (.json)")
            .add_filter("ToolShelf Micro-Plugin", &["json"])
            .blocking_pick_file();
        let Some(fp) = picked else {
            return Ok(None);
        };
        let path = fp.into_path().map_err(|e| e.to_string())?;
        builtin_tools::plugin_hub::import_plugin_file(&data_dir, &path.to_string_lossy()).map(Some)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn bt_plugins_delete(
    id: String,
    state: State<'_, SharedState>,
) -> Result<Vec<builtin_tools::plugin_hub::MicroPlugin>, String> {
    let guard = state.lock().map_err(|_| "状态锁异常".to_string())?;
    builtin_tools::plugin_hub::delete_plugin(&guard.storage.data_dir, &id)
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
        vault_master_password: None,
    }));
    let tray_state = shared_state.clone();

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(shared_state)
        .setup(|app| {
            use tauri::menu::{Menu, MenuItem};
            use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
            use tauri::Manager;

            if let Ok(show_i) = MenuItem::with_id(app, "tray_show", "显示 ToolShelf 主界面", true, None::<&str>) {
                if let Ok(quit_i) = MenuItem::with_id(app, "tray_quit", "退出 ToolShelf", true, None::<&str>) {
                    if let Ok(menu) = Menu::with_items(app, &[&show_i, &quit_i]) {
                        let mut builder = TrayIconBuilder::new()
                            .menu(&menu)
                            .tooltip("ToolShelf — 纯离线桌面效率中枢")
                            .on_menu_event(|app, event| match event.id.as_ref() {
                                "tray_show" => {
                                    if let Some(win) = app.get_webview_window("main") {
                                        let _ = win.show();
                                        let _ = win.unminimize();
                                        let _ = win.set_focus();
                                    }
                                }
                                "tray_quit" => {
                                    app.exit(0);
                                }
                                _ => {}
                            })
                            .on_tray_icon_event(|tray, event| {
                                if let TrayIconEvent::Click {
                                    button: MouseButton::Left,
                                    button_state: MouseButtonState::Up,
                                    ..
                                } = event
                                {
                                    let app = tray.app_handle();
                                    if let Some(win) = app.get_webview_window("main") {
                                        let _ = win.show();
                                        let _ = win.unminimize();
                                        let _ = win.set_focus();
                                    }
                                }
                            });
                        if let Some(icon) = app.default_window_icon() {
                            builder = builder.icon(icon.clone());
                        }
                        let _ = builder.build(app);
                    }
                }
            }
            Ok(())
        })
        .on_window_event(move |window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                let hide_to_tray = tray_state
                    .lock()
                    .map(|g| g.config.minimize_to_tray)
                    .unwrap_or(false);
                if hide_to_tray {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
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
            bt_pick_pdfs,
            bt_merge_pdfs,
            bt_edit_pdf,
            bt_split_pdf,
            bt_pick_images,
            bt_compress_images,
            bt_stitch_images,
            bt_tidy_preview,
            bt_tidy_execute,
            bt_tidy_undo,
            bt_tidy_undo_count,
            bt_qr_svg,
            bt_qr_save_png,
            bt_cmd_list,
            bt_cmd_save,
            bt_cmd_delete,
            bt_glossary_list,
            bt_glossary_save,
            bt_glossary_delete,
            bt_vault_load,
            bt_vault_unlock,
            bt_vault_lock,
            bt_vault_set_master,
            bt_vault_save_cred,
            bt_vault_add_site,
            bt_vault_del_site,
            bt_vault_gen_password,
            bt_vault_export_tsvault,
            bt_vault_import_tsvault,
            bt_pick_any_files,
            bt_file_hash,
            bt_file_encrypt,
            bt_file_decrypt,
            bt_search_dirs_get,
            bt_search_dirs_save,
            bt_local_search,
            bt_open_local_path,
            bt_shelf_list,
            bt_shelf_add,
            bt_shelf_remove,
            bt_shelf_clear,
            bt_shelf_transfer,
            bt_shelf_zip,
            bt_wf_list,
            bt_wf_save,
            bt_wf_delete,
            bt_wf_toggle_pin,
            bt_wf_run,
            bt_dna_preview,
            bt_dna_export,
            bt_dna_diff_dialog,
            bt_plugins_list,
            bt_plugins_save,
            bt_plugins_import_dialog,
            bt_plugins_delete,
            bt_save_list,
            bt_save_add_custom,
            bt_save_create_snapshot,
            bt_save_list_snapshots,
            bt_save_restore_snapshot,
            bt_diag_path,
            bt_diag_clean_user_path,
            bt_diag_ports,
            bt_diag_kill_pid,
            bt_diag_hosts_read,
            bt_diag_hosts_profiles,
            bt_diag_hosts_save_profile,
            bt_diag_hosts_apply,
        ])
        .run(tauri::generate_context!())
        .expect("运行 ToolShelf 桌面程序失败");
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actions::uninstall::{check_folder_delete_safety, split_command_line};
    use crate::models::{AppSource, default_blacklist_for};
    use crate::scanner::linux::{clean_appimage_name, parse_desktop_entry, parse_exec};
    use crate::scanner::portable::is_blacklisted_exe;
    use crate::time_util::{format_pe_build_timestamp, parse_registry_install_date};

    #[test]
    fn test_all_three_platform_dictionaries_loaded_and_match() {
        let win_eng = DictionaryEngine::load_from_json(
            include_str!("../resources/builtin_dict_windows.json"),
            None,
        );
        let mac_eng = DictionaryEngine::load_from_json(
            include_str!("../resources/builtin_dict_macos.json"),
            None,
        );
        let lin_eng = DictionaryEngine::load_from_json(
            include_str!("../resources/builtin_dict_linux.json"),
            None,
        );

        assert!(win_eng.entries.len() >= 180, "Windows dict: {}", win_eng.entries.len());
        assert!(mac_eng.entries.len() >= 150, "macOS dict: {}", mac_eng.entries.len());
        assert!(lin_eng.entries.len() >= 145, "Linux dict: {}", lin_eng.entries.len());

        // Windows match + publisher guard
        let m1 = win_eng
            .match_candidate(None, None, Some("7zFM.exe"), None, "7-Zip 24.08", None, "Igor Pavlov")
            .expect("7zFM.exe should match 7-zip");
        assert_eq!(m1.id, "7-zip");

        let m_wrong = win_eng.match_candidate(
            None,
            None,
            Some("Code.exe"),
            None,
            "Unrelated Game Launcher",
            None,
            "Acme Indie Studio",
        );
        assert!(m_wrong.is_none());

        // macOS bundle_id match
        let mac_hit = mac_eng
            .match_candidate(None, Some("com.colliderli.iina"), None, None, "IINA", None, "")
            .expect("macOS bundle_id should match IINA");
        assert_eq!(mac_hit.id, "iina");

        // Linux desktop/flatpak bundle_id match
        let lin_hit = lin_eng
            .match_candidate(None, Some("org.flameshot.Flameshot"), None, None, "Flameshot", None, "")
            .expect("Linux Flatpak id should match Flameshot");
        assert_eq!(lin_hit.id, "flameshot");

        // User manual association overrides everything
        let m_manual = win_eng
            .match_candidate(Some("wiztree"), None, Some("renamed.exe"), None, "Custom", None, "")
            .expect("Manual association must win");
        assert_eq!(m_manual.id, "wiztree");
    }

    #[test]
    fn test_linux_desktop_and_appimage_parsers() {
        let sample = "[Desktop Entry]\nType=Application\nName=Flameshot\nName[zh_CN]=火焰截图\nExec=env QT_QPA_PLATFORM=xcb /usr/bin/flameshot gui %u\nIcon=org.flameshot.Flameshot\nCategories=Graphics;Utility;\n";
        let e = parse_desktop_entry(sample).expect("parse desktop");
        assert!(e.is_application);
        assert_eq!(e.name, "火焰截图");
        let argv = parse_exec(&e.exec);
        assert_eq!(argv, vec!["env", "QT_QPA_PLATFORM=xcb", "/usr/bin/flameshot", "gui"]);

        let (name, ver) = clean_appimage_name("Obsidian-1.7.7-x86_64");
        assert_eq!(name, "Obsidian");
        assert_eq!(ver.as_deref(), Some("1.7.7"));
    }

    #[test]
    fn test_blacklist_and_timestamps() {
        let bl = default_blacklist_for("windows");
        assert!(is_blacklisted_exe("unins000.exe", &bl));
        assert!(is_blacklisted_exe("7zG.exe", &bl));
        assert!(!is_blacklisted_exe("7zFM.exe", &bl));

        assert_eq!(format_pe_build_timestamp(0), None);
        assert_eq!(format_pe_build_timestamp(0xFFFF_FFFE), None);
        assert!(format_pe_build_timestamp(1_723_363_200).unwrap().starts_with("2024-08-11"));
        assert_eq!(parse_registry_install_date("20251024"), Some("2025-10-24".to_string()));

        let (exe1, args1) = split_command_line("\"C:\\Program Files\\App\\unins000.exe\" /SILENT");
        assert_eq!(exe1, "C:\\Program Files\\App\\unins000.exe");
        assert_eq!(args1, "/SILENT");
    }

    #[test]
    fn test_folder_delete_safety_and_csv_bom() {
        let tmp_root = std::env::temp_dir().join("toolshelf_unit_safety_v21");
        let sub_shared = tmp_root.join("SharedBox");
        let sub_dedicated = tmp_root.join("DedicatedApp");
        let _ = fs::create_dir_all(&sub_shared);
        let _ = fs::create_dir_all(&sub_dedicated);

        let root_exe = tmp_root.join("single.exe");
        let shared_a = sub_shared.join("a.exe");
        let shared_b = sub_shared.join("b.exe");
        let dedicated_exe = sub_dedicated.join("Snipaste.exe");
        for f in [&root_exe, &shared_a, &shared_b, &dedicated_exe] {
            let _ = fs::write(f, b"MZ-mock");
        }

        let mk = |id: &str, p: &std::path::Path| AppItem {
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
            bundle_id: None,
            uninstall_kind: None,
        };

        let app_root = mk("root_app", &root_exe);
        let app_sa = mk("shared_a", &shared_a);
        let app_sb = mk("shared_b", &shared_b);
        let app_ded = mk("dedicated", &dedicated_exe);
        let all = vec![app_root.clone(), app_sa.clone(), app_sb.clone(), app_ded.clone()];

        let mut cfg = AppConfig::default();
        cfg.scan_dirs = vec![tmp_root.to_string_lossy().to_string()];

        assert!(!check_folder_delete_safety(&app_root, &all, &cfg).allowed);
        assert!(!check_folder_delete_safety(&app_sa, &all, &cfg).allowed);
        let ded = check_folder_delete_safety(&app_ded, &all, &cfg);
        assert!(ded.allowed);
        assert_eq!(ded.file_count, 1);

        let csv_bytes = exporter::build_csv_inventory_bytes(&[], true);
        assert!(csv_bytes.starts_with(&[0xEF, 0xBB, 0xBF]));
    }
}
