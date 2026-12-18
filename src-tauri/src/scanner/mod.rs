pub mod icon;
pub mod lnk;
pub mod pe_meta;
pub mod portable;
pub mod registry;

use crate::dictionary::DictionaryEngine;
use crate::models::{AppConfig, AppItem, AppSource, ScanReport, UserOverrides};
use std::collections::HashMap;
use std::env;
use std::path::{Path, PathBuf};
use std::time::Instant;

/// Canonicalize/normalize an `.exe` path into a unified lowercase Windows path key
/// (absolute, backslash separators, stripped `\\?\` verbatim prefix, lowercase).
pub fn normalize_exe_path(path: &Path) -> String {
    let abs = if path.is_absolute() {
        path.to_path_buf()
    } else {
        env::current_dir()
            .map(|cwd| cwd.join(path))
            .unwrap_or_else(|_| path.to_path_buf())
    };
    let resolved = std::fs::canonicalize(&abs).unwrap_or(abs);
    let raw = resolved.to_string_lossy().replace('/', "\\");
    let stripped = raw.strip_prefix("\\\\?\\").unwrap_or(&raw);
    stripped.trim().to_lowercase()
}

pub fn clean_display_path(path: &Path) -> String {
    let abs = if path.is_absolute() {
        path.to_path_buf()
    } else {
        env::current_dir()
            .map(|cwd| cwd.join(path))
            .unwrap_or_else(|_| path.to_path_buf())
    };
    let raw = abs.to_string_lossy().replace('/', "\\");
    raw.strip_prefix("\\\\?\\").unwrap_or(&raw).trim().to_string()
}

/// Run full dual-source offline scan (Windows Registry + Custom Portable Directories),
/// deduplicating by normalized `.exe` path, enriching with PE metadata & icon cache,
/// linking with Offline Dictionary, and strictly preserving user manual edits/associations.
pub fn run_full_scan(
    config: &AppConfig,
    dict: &DictionaryEngine,
    previous_apps: &[AppItem],
    icons_dir: &Path,
) -> (Vec<AppItem>, ScanReport) {
    let started = Instant::now();

    // Index previous items by both `id` and `normalized_exe_path` so user overrides are never lost
    let mut prev_by_id: HashMap<String, &AppItem> = HashMap::new();
    let mut prev_by_exe: HashMap<String, &AppItem> = HashMap::new();
    for prev in previous_apps {
        prev_by_id.insert(prev.id.to_lowercase(), prev);
        if let Some(ref norm) = prev.normalized_exe_path {
            prev_by_exe.insert(norm.to_lowercase(), prev);
        }
    }

    // Skip scanning ToolShelf's own executable
    let self_exe_norm = env::current_exe()
        .ok()
        .map(|p| normalize_exe_path(&p))
        .unwrap_or_default();

    // 1. Scan Windows Registry Installed Software
    let reg_items = registry::scan_registry_installed(&config.exe_blacklist, dict);
    let mut merged_by_key: HashMap<String, AppItem> = HashMap::new();
    let mut seen_exe_norms: HashMap<String, String> = HashMap::new(); // exe_norm -> map_key

    for reg in reg_items {
        // Restore manually bound `.exe` if user previously bound one to this unbound registry key
        let prev_reg = prev_by_id.get(&reg.reg_key_id.to_lowercase()).copied();
        let effective_exe_path: Option<PathBuf> = reg
            .inferred_exe
            .clone()
            .or_else(|| {
                prev_reg
                    .and_then(|p| p.exe_path.as_ref())
                    .map(PathBuf::from)
                    .filter(|p| p.is_file())
            });

        let norm_exe = effective_exe_path.as_ref().map(|p| normalize_exe_path(p));
        if norm_exe.as_deref() == Some(self_exe_norm.as_str()) && !self_exe_norm.is_empty() {
            continue;
        }

        // If another registry entry already claimed the exact same `.exe`, skip duplicate
        if let Some(ref ne) = norm_exe {
            if seen_exe_norms.contains_key(ne) {
                continue;
            }
        }

        let prev_match = norm_exe
            .as_ref()
            .and_then(|ne| prev_by_exe.get(ne).copied())
            .or(prev_reg);

        let item_id = norm_exe.clone().unwrap_or_else(|| reg.reg_key_id.clone());

        let item = build_app_item(
            item_id.clone(),
            AppSource::Installed,
            effective_exe_path.as_deref(),
            norm_exe.clone(),
            Some(&reg.display_name),
            Some(&reg.display_version),
            Some(&reg.publisher),
            reg.install_location.clone(),
            reg.uninstall_string.clone(),
            reg.quiet_uninstall_string.clone(),
            reg.registry_url.clone(),
            reg.install_date.clone(),
            reg.is_runtime,
            false,
            prev_match,
            dict,
            icons_dir,
        );

        if let Some(ne) = norm_exe {
            seen_exe_norms.insert(ne, item_id.clone());
        }
        merged_by_key.insert(item_id, item);
    }

    // 2. Scan User Custom Portable Directories
    let portable_out = portable::scan_portable_dirs(
        &config.scan_dirs,
        config.max_scan_depth,
        config.max_exes_per_dir,
        &config.exe_blacklist,
        dict,
    );

    for exe_buf in portable_out.exe_paths {
        let norm = normalize_exe_path(&exe_buf);
        if norm.is_empty() || norm == self_exe_norm {
            continue;
        }
        // Deduplication rule (SPEC 3.1.D): if same `.exe` already scanned from Registry, keep Installed record
        if seen_exe_norms.contains_key(&norm) {
            continue;
        }

        let prev_match = prev_by_exe
            .get(&norm)
            .copied()
            .or_else(|| prev_by_id.get(&norm).copied());

        let item = build_app_item(
            norm.clone(),
            AppSource::Portable,
            Some(&exe_buf),
            Some(norm.clone()),
            None,
            None,
            None,
            exe_buf.parent().map(clean_display_path),
            None,
            None,
            None,
            None,
            false,
            prev_match.map(|p| p.manual_added).unwrap_or(false),
            prev_match,
            dict,
            icons_dir,
        );

        seen_exe_norms.insert(norm.clone(), norm.clone());
        merged_by_key.insert(norm, item);
    }

    // 3. Preserve manually added / dragged / Atlas-bound portable tools outside `scan_dirs`
    for prev in previous_apps {
        if prev.source == AppSource::Portable && prev.manual_added {
            if let Some(ref exe_str) = prev.exe_path {
                let p = Path::new(exe_str);
                if p.is_file() {
                    let norm = normalize_exe_path(p);
                    if !seen_exe_norms.contains_key(&norm) && !merged_by_key.contains_key(&norm) {
                        let refreshed = build_app_item(
                            norm.clone(),
                            AppSource::Portable,
                            Some(p),
                            Some(norm.clone()),
                            None,
                            None,
                            None,
                            p.parent().map(clean_display_path),
                            None,
                            None,
                            None,
                            None,
                            false,
                            true,
                            Some(prev),
                            dict,
                            icons_dir,
                        );
                        seen_exe_norms.insert(norm.clone(), norm.clone());
                        merged_by_key.insert(norm, refreshed);
                    }
                }
            }
        }
    }

    let mut apps: Vec<AppItem> = merged_by_key.into_values().collect();
    sort_apps(&mut apps);

    // Compute scan summary metrics
    let visible_apps: Vec<&AppItem> = apps
        .iter()
        .filter(|a| !a.hidden && !(config.hide_runtimes && a.is_runtime))
        .collect();
    let installed_count = visible_apps
        .iter()
        .filter(|a| a.source == AppSource::Installed)
        .count();
    let portable_count = visible_apps
        .iter()
        .filter(|a| a.source == AppSource::Portable)
        .count();
    let atlas = dict.build_atlas(&apps, config.hide_runtimes);
    let atlas_lit_count = atlas.iter().filter(|x| x.is_downloaded).count();

    let report = ScanReport {
        total_apps: visible_apps.len(),
        installed_count,
        portable_count,
        atlas_lit_count,
        atlas_total_count: atlas.len(),
        skipped_flood_dirs: portable_out.skipped_flood_dirs,
        duration_ms: started.elapsed().as_millis(),
    };

    (apps, report)
}

/// Add or update a single local `.exe` or `.lnk` file (via drag-drop, manual add, or Atlas manual binding).
pub fn add_or_bind_local_file(
    raw_file_path: &Path,
    explicit_dict_id: Option<String>,
    bind_to_app_id: Option<String>,
    apps: &mut Vec<AppItem>,
    dict: &DictionaryEngine,
    icons_dir: &Path,
) -> Result<AppItem, String> {
    if !raw_file_path.is_file() {
        return Err(format!("文件不存在: {}", raw_file_path.display()));
    }

    let ext = raw_file_path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    let (exe_path, shortcut_args) = if ext == "lnk" {
        let parsed = lnk::parse_lnk_shortcut(raw_file_path)?;
        let target_ext = parsed
            .target_path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();
        if target_ext != "exe" {
            return Err(format!(
                "快捷方式指向的目标不是 .exe 程序: {}",
                parsed.target_path.display()
            ));
        }
        if !parsed.target_path.is_file() {
            return Err(format!(
                "快捷方式指向的目标程序不存在: {}",
                parsed.target_path.display()
            ));
        }
        (parsed.target_path, parsed.arguments)
    } else if ext == "exe" {
        (raw_file_path.to_path_buf(), None)
    } else {
        return Err("仅支持拖入或选择 .exe 可执行程序或 .lnk 快捷方式".to_string());
    };

    let norm = normalize_exe_path(&exe_path);

    // Case A: Binding an `.exe` to an existing unbound Installed registry entry
    if let Some(target_app_id) = bind_to_app_id {
        if let Some(existing) = apps.iter_mut().find(|a| a.id == target_app_id) {
            let pe = pe_meta::extract_pe_metadata(&exe_path);
            let icon_url = icon::extract_and_cache_icon(&exe_path, &norm, icons_dir);
            existing.exe_path = Some(clean_display_path(&exe_path));
            existing.normalized_exe_path = Some(norm.clone());
            if existing.version.is_empty() || existing.version == "未知" {
                if let Some(v) = pe.best_version() {
                    existing.version = v;
                }
            }
            existing.pe_build_time = pe.pe_build_time;
            if existing.local_modified_time.is_none() {
                existing.local_modified_time = pe.file_modified_date;
            }
            existing.pe_product_name = pe.product_name.clone();
            existing.pe_file_description = pe.file_description.clone();
            existing.pe_original_filename = pe.original_filename.clone();
            existing.icon_data_url = icon_url;

            if let Some(did) = explicit_dict_id {
                existing.user_matched_dict_id = Some(did.clone());
                existing.matched_dict_id = Some(did);
            } else if existing.matched_dict_id.is_none() {
                let exe_fname = exe_path.file_name().and_then(|s| s.to_str());
                if let Some(matched) = dict.match_candidate(
                    existing.user_matched_dict_id.as_deref(),
                    exe_fname,
                    existing.pe_original_filename.as_deref(),
                    &existing.name,
                    existing.pe_product_name.as_deref(),
                    &existing.publisher,
                ) {
                    existing.matched_dict_id = Some(matched.id.clone());
                    apply_dict_metadata_respecting_overrides(existing, matched);
                }
            }
            return Ok(existing.clone());
        }
    }

    // Case B: Already exists in `apps` by normalized `.exe` path -> update dict association / unhide
    if let Some(existing) = apps
        .iter_mut()
        .find(|a| a.normalized_exe_path.as_deref() == Some(norm.as_str()) || a.id == norm)
    {
        existing.hidden = false;
        existing.manual_added = true;
        if let Some(args) = shortcut_args {
            if existing.user_overrides.launch_args.is_none() {
                existing.user_overrides.launch_args = Some(args);
            }
        }
        if let Some(did) = explicit_dict_id {
            existing.user_matched_dict_id = Some(did.clone());
            existing.matched_dict_id = Some(did.clone());
            if let Some(entry) = dict.get_by_id(&did) {
                apply_dict_metadata_respecting_overrides(existing, entry);
            }
        }
        if existing.icon_data_url.is_none() {
            existing.icon_data_url = icon::extract_and_cache_icon(&exe_path, &norm, icons_dir);
        }
        return Ok(existing.clone());
    }

    // Case C: Brand new portable tool entry
    let mut stub_prev: Option<AppItem> = None;
    if explicit_dict_id.is_some() || shortcut_args.is_some() {
        let mut overrides = UserOverrides::default();
        overrides.launch_args = shortcut_args;
        stub_prev = Some(AppItem {
            id: norm.clone(),
            name: String::new(),
            source: AppSource::Portable,
            exe_path: Some(clean_display_path(&exe_path)),
            normalized_exe_path: Some(norm.clone()),
            install_location: exe_path.parent().map(clean_display_path),
            version: String::new(),
            publisher: String::new(),
            category: String::new(),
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
            matched_dict_id: explicit_dict_id.clone(),
            user_matched_dict_id: explicit_dict_id,
            manual_added: true,
            is_runtime: false,
            favorite: false,
            hidden: false,
            user_overrides: overrides,
            auto_name: String::new(),
            auto_category: String::new(),
            auto_summary: String::new(),
            auto_homepage: String::new(),
            auto_download_url: String::new(),
        });
    }

    let new_item = build_app_item(
        norm.clone(),
        AppSource::Portable,
        Some(&exe_path),
        Some(norm),
        None,
        None,
        None,
        exe_path.parent().map(clean_display_path),
        None,
        None,
        None,
        None,
        false,
        true,
        stub_prev.as_ref(),
        dict,
        icons_dir,
    );

    apps.push(new_item.clone());
    sort_apps(apps);
    Ok(new_item)
}

#[allow(clippy::too_many_arguments)]
fn build_app_item(
    id: String,
    source: AppSource,
    exe_path: Option<&Path>,
    normalized_exe_path: Option<String>,
    reg_name: Option<&str>,
    reg_version: Option<&str>,
    reg_publisher: Option<&str>,
    install_location: Option<String>,
    uninstall_string: Option<String>,
    quiet_uninstall_string: Option<String>,
    registry_url: Option<String>,
    reg_install_date: Option<String>,
    is_runtime: bool,
    manual_added: bool,
    prev: Option<&AppItem>,
    dict: &DictionaryEngine,
    icons_dir: &Path,
) -> AppItem {
    let pe = exe_path
        .filter(|p| p.is_file())
        .map(pe_meta::extract_pe_metadata)
        .unwrap_or_default();

    let icon_data_url = match (exe_path, normalized_exe_path.as_deref()) {
        (Some(p), Some(norm)) if p.is_file() => icon::extract_and_cache_icon(p, norm, icons_dir),
        _ => prev.and_then(|pr| pr.icon_data_url.clone()),
    };

    let exe_file_name = exe_path
        .and_then(|p| p.file_name())
        .and_then(|s| s.to_str());
    let exe_stem = exe_path
        .and_then(|p| p.file_stem())
        .and_then(|s| s.to_str())
        .unwrap_or("未命名工具");

    let raw_display_name = reg_name
        .filter(|s| !s.trim().is_empty())
        .map(|s| s.trim().to_string())
        .or_else(|| pe.product_name.clone().filter(|s| !s.trim().is_empty()))
        .or_else(|| pe.file_description.clone().filter(|s| !s.trim().is_empty()))
        .unwrap_or_else(|| exe_stem.to_string());

    let publisher = reg_publisher
        .filter(|s| !s.trim().is_empty())
        .map(|s| s.trim().to_string())
        .or_else(|| pe.company_name.clone().filter(|s| !s.trim().is_empty()))
        .unwrap_or_default();

    let version = reg_version
        .filter(|s| !s.trim().is_empty())
        .map(|s| s.trim().to_string())
        .or_else(|| pe.best_version())
        .unwrap_or_else(|| "未知".to_string());

    let user_matched_dict_id = prev.and_then(|p| p.user_matched_dict_id.clone());

    // Offline Dictionary lookup (Priority 1: user_matched_dict_id -> 2: exact exe/orig -> 3: product name)
    let matched_entry = dict.match_candidate(
        user_matched_dict_id.as_deref(),
        exe_file_name,
        pe.original_filename.as_deref(),
        &raw_display_name,
        pe.product_name.as_deref(),
        &publisher,
    );

    let matched_dict_id = matched_entry.map(|e| e.id.clone());

    let auto_name = if source == AppSource::Portable {
        matched_entry
            .map(|e| e.name.clone())
            .unwrap_or(raw_display_name)
    } else {
        raw_display_name
    };

    let auto_category = matched_entry
        .map(|e| e.category.clone())
        .unwrap_or_else(|| {
            if is_runtime {
                "系统运行库".to_string()
            } else {
                "未分类工具".to_string()
            }
        });

    let auto_summary = matched_entry
        .map(|e| e.summary.clone())
        .or_else(|| pe.file_description.clone().filter(|s| !s.is_empty()))
        .unwrap_or_else(|| {
            if exe_path.is_none() {
                "未自动绑定主程序 .exe，可在右侧详情中手动指定".to_string()
            } else if !publisher.is_empty() {
                format!("由 {} 提供的本地工具", publisher)
            } else {
                "本地扫描收录的 Windows 工具程序".to_string()
            }
        });

    // Priority 4: Registry URL fallback if dictionary did not match
    let auto_homepage = matched_entry
        .map(|e| e.homepage.clone())
        .filter(|s| !s.is_empty())
        .or_else(|| registry_url.clone())
        .unwrap_or_default();

    let auto_download_url = matched_entry
        .map(|e| e.download_url.clone())
        .filter(|s| !s.is_empty())
        .or(registry_url)
        .unwrap_or_default();

    // Dual timestamps (SPEC 3.1.C):
    // Installed prefers Registry InstallDate, falls back to exe mtime; Portable uses exe mtime.
    let local_modified_time = match source {
        AppSource::Installed => reg_install_date.or(pe.file_modified_date),
        AppSource::Portable => pe.file_modified_date,
    };

    // Preserve user manual overrides (SPEC 3.1.D: NEVER overwrite non-empty user_overrides!)
    let overrides = prev
        .map(|p| p.user_overrides.clone())
        .unwrap_or_default();

    let final_name = overrides
        .name
        .clone()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| auto_name.clone());
    let final_category = overrides
        .category
        .clone()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| auto_category.clone());
    let final_summary = overrides
        .summary
        .clone()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| auto_summary.clone());
    let final_homepage = overrides
        .homepage
        .clone()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| auto_homepage.clone());
    let final_download_url = overrides
        .download_url
        .clone()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| auto_download_url.clone());

    AppItem {
        id,
        name: final_name,
        source,
        exe_path: exe_path.map(clean_display_path),
        normalized_exe_path,
        install_location,
        version,
        publisher,
        category: final_category,
        summary: final_summary,
        homepage: final_homepage,
        download_url: final_download_url,
        uninstall_string,
        quiet_uninstall_string,
        pe_build_time: pe.pe_build_time,
        local_modified_time,
        pe_product_name: pe.product_name,
        pe_file_description: pe.file_description,
        pe_original_filename: pe.original_filename,
        icon_data_url,
        matched_dict_id,
        user_matched_dict_id,
        manual_added,
        is_runtime,
        favorite: prev.map(|p| p.favorite).unwrap_or(false),
        hidden: prev.map(|p| p.hidden).unwrap_or(false),
        user_overrides: overrides,
        auto_name,
        auto_category,
        auto_summary,
        auto_homepage,
        auto_download_url,
    }
}

pub fn apply_dict_metadata_respecting_overrides(
    item: &mut AppItem,
    entry: &crate::models::DictEntry,
) {
    item.auto_category = entry.category.clone();
    item.auto_summary = entry.summary.clone();
    item.auto_homepage = entry.homepage.clone();
    item.auto_download_url = entry.download_url.clone();
    if item.source == AppSource::Portable {
        item.auto_name = entry.name.clone();
    }

    if item.user_overrides.name.is_none() && item.source == AppSource::Portable {
        item.name = entry.name.clone();
    }
    if item.user_overrides.category.is_none() {
        item.category = entry.category.clone();
    }
    if item.user_overrides.summary.is_none() {
        item.summary = entry.summary.clone();
    }
    if item.user_overrides.homepage.is_none() {
        item.homepage = entry.homepage.clone();
    }
    if item.user_overrides.download_url.is_none() {
        item.download_url = entry.download_url.clone();
    }
}

pub fn sort_apps(apps: &mut [AppItem]) {
    apps.sort_by(|a, b| {
        b.favorite
            .cmp(&a.favorite)
            .then_with(|| b.matched_dict_id.is_some().cmp(&a.matched_dict_id.is_some()))
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
}
