use crate::models::{AtlasItem, AtlasMatchedLocal, AppItem, DictEntry, DictFile, STANDARD_CATEGORIES};
use crate::time_util::now_datetime_str;
use std::collections::HashMap;

#[cfg(target_os = "windows")]
const BUILTIN_DICT_JSON: &str = include_str!("../resources/builtin_dict_windows.json");
#[cfg(target_os = "macos")]
const BUILTIN_DICT_JSON: &str = include_str!("../resources/builtin_dict_macos.json");
#[cfg(not(any(target_os = "windows", target_os = "macos")))]
const BUILTIN_DICT_JSON: &str = include_str!("../resources/builtin_dict_linux.json");

#[derive(Debug, Clone)]
pub struct DictionaryEngine {
    /// Combined entries: user custom overrides/additions prioritized for matching,
    /// ordered cleanly for Atlas presentation.
    pub entries: Vec<DictEntry>,
    /// Priority-ordered indices (user custom entries first, then builtin entries)
    match_order: Vec<usize>,
    by_id: HashMap<String, usize>,
}

impl DictionaryEngine {
    pub fn load(user_dict: Option<&DictFile>) -> Self {
        Self::load_from_json(BUILTIN_DICT_JSON, user_dict)
    }

    pub fn load_from_json(builtin_json: &str, user_dict: Option<&DictFile>) -> Self {
        let builtin: DictFile = serde_json::from_str(builtin_json).unwrap_or(DictFile {
            schema_version: "1.1".to_string(),
            dict_version: "2026.12".to_string(),
            updated_at: "2026-12-18".to_string(),
            entries: Vec::new(),
        });

        let mut entries: Vec<DictEntry> = Vec::with_capacity(builtin.entries.len() + 16);
        let mut by_id: HashMap<String, usize> = HashMap::new();

        for mut e in builtin.entries {
            e.is_user_custom = false;
            let idx = entries.len();
            by_id.insert(e.id.to_lowercase(), idx);
            entries.push(e);
        }

        let mut user_indices = Vec::new();
        if let Some(ud) = user_dict {
            for mut ue in ud.entries.clone() {
                ue.is_user_custom = true;
                let key = ue.id.to_lowercase();
                if let Some(&existing_idx) = by_id.get(&key) {
                    entries[existing_idx] = ue;
                    user_indices.push(existing_idx);
                } else {
                    let idx = entries.len();
                    by_id.insert(key, idx);
                    entries.push(ue);
                    user_indices.push(idx);
                }
            }
        }

        // Build match_order: user custom entries first, then remaining builtin entries
        let mut match_order = Vec::with_capacity(entries.len());
        let mut seen = vec![false; entries.len()];
        for idx in user_indices {
            if !seen[idx] {
                seen[idx] = true;
                match_order.push(idx);
            }
        }
        for idx in 0..entries.len() {
            if !seen[idx] {
                match_order.push(idx);
            }
        }

        Self {
            entries,
            match_order,
            by_id,
        }
    }

    pub fn get_by_id(&self, id: &str) -> Option<&DictEntry> {
        let idx = *self.by_id.get(&id.to_lowercase())?;
        self.entries.get(idx)
    }

    /// Validate and merge external dictionary JSON string into existing `user_dict`.
    /// Returns `(updated_user_dict, imported_count)`.
    pub fn merge_external_json(
        existing_user_dict: Option<DictFile>,
        raw_json: &str,
    ) -> Result<(DictFile, usize), String> {
        let trimmed = raw_json.trim_start_matches('\u{feff}').trim();
        if trimmed.is_empty() {
            return Err("字典文件内容为空".to_string());
        }

        let incoming_file: DictFile = serde_json::from_str(trimmed)
            .map_err(|e| format!("字典 JSON 格式校验失败: {}", e))?;

        if !incoming_file.schema_version.starts_with("1.") {
            return Err(format!(
                "不支持的字典 schema_version: {}（需为 1.x）",
                incoming_file.schema_version
            ));
        }
        if incoming_file.entries.is_empty() {
            return Err("导入的字典中不包含任何 entries 条目".to_string());
        }

        let mut base = existing_user_dict.unwrap_or_else(|| DictFile {
            schema_version: "1.1".to_string(),
            dict_version: "user".to_string(),
            updated_at: now_datetime_str(),
            entries: Vec::new(),
        });

        let mut imported_count = 0usize;
        for mut entry in incoming_file.entries {
            entry.id = entry.id.trim().to_string();
            entry.name = entry.name.trim().to_string();
            entry.category = entry.category.trim().to_string();
            entry.summary = entry.summary.trim().to_string();

            if entry.id.is_empty() || entry.name.is_empty() {
                return Err("字典条目缺少必填字段 id 或 name".to_string());
            }
            if entry.category.is_empty() {
                entry.category = "系统增强与桌面效率".to_string();
            }
            if entry.summary.is_empty() {
                return Err(format!("字典条目「{}」缺少 summary 简介", entry.name));
            }
            entry.is_user_custom = true;

            if let Some(existing) = base
                .entries
                .iter_mut()
                .find(|x| x.id.eq_ignore_ascii_case(&entry.id))
            {
                *existing = entry;
            } else {
                base.entries.push(entry);
            }
            imported_count += 1;
        }

        base.updated_at = now_datetime_str();
        Ok((base, imported_count))
    }

    /// Match an application candidate against the offline dictionary:
    /// 1. User manual association (`user_matched_dict_id`)
    /// 2. Exact bundle id (macOS CFBundleIdentifier / Linux desktop id / Flatpak app id)
    /// 3. Exact `exe_names` or `original_filenames` (+ `publisher_keywords` guard)
    /// 4. `product_names` phrase match
    #[allow(clippy::too_many_arguments)]
    pub fn match_candidate<'a>(
        &'a self,
        user_matched_dict_id: Option<&str>,
        bundle_id: Option<&str>,
        exe_file_name: Option<&str>,
        pe_original_filename: Option<&str>,
        display_name: &str,
        pe_product_name: Option<&str>,
        publisher: &str,
    ) -> Option<&'a DictEntry> {
        // Priority 1: User manual association
        if let Some(uid) = user_matched_dict_id {
            if !uid.is_empty() {
                if let Some(entry) = self.get_by_id(uid) {
                    return Some(entry);
                }
            }
        }

        if let Some(bid) = bundle_id.map(|s| s.trim()).filter(|s| !s.is_empty()) {
            for &idx in &self.match_order {
                let entry = &self.entries[idx];
                if entry
                    .r#match
                    .bundle_ids
                    .iter()
                    .any(|b| b.trim().eq_ignore_ascii_case(bid))
                {
                    return Some(entry);
                }
            }
        }

        let exe_lower = exe_file_name.map(|s| s.trim().to_lowercase());
        let orig_lower = pe_original_filename.map(|s| s.trim().to_lowercase());
        let pub_lower = publisher.trim().to_lowercase();
        let disp_lower = display_name.trim().to_lowercase();
        let prod_lower = pe_product_name.map(|s| s.trim().to_lowercase());

        // Priority 2: Exact exe_names / original_filenames match + publisher guard
        for &idx in &self.match_order {
            let entry = &self.entries[idx];
            let rule = &entry.r#match;

            let hit_exe = exe_lower.as_ref().is_some_and(|el| {
                rule.exe_names
                    .iter()
                    .any(| cand | cand.trim().eq_ignore_ascii_case(el))
            });
            let hit_orig = orig_lower.as_ref().is_some_and(|ol| {
                !ol.is_empty()
                    && rule
                        .original_filenames
                        .iter()
                        .any(|cand| cand.trim().eq_ignore_ascii_case(ol))
            });

            if hit_exe || hit_orig {
                if rule.publisher_keywords.is_empty() {
                    return Some(entry);
                }
                if !pub_lower.is_empty() {
                    let pub_ok = rule.publisher_keywords.iter().any(|kw| {
                        let kw_l = kw.trim().to_lowercase();
                        !kw_l.is_empty()
                            && (pub_lower.contains(&kw_l)
                                || disp_lower.contains(&kw_l)
                                || prod_lower
                                    .as_ref()
                                    .is_some_and(|pl| pl.contains(&kw_l)))
                    });
                    if pub_ok {
                        return Some(entry);
                    }
                } else {
                    // Stripped/portable EXE without CompanyName in PE resource:
                    // accept if product/display name also matches or exe name is specific (>= 5 chars before .exe)
                    let prod_ok = rule.product_names.iter().any(|pn| {
                        let pn_l = pn.trim().to_lowercase();
                        contains_product_phrase(&disp_lower, &pn_l)
                            || prod_lower
                                .as_ref()
                                .is_some_and(|pl| contains_product_phrase(pl, &pn_l))
                    });
                    let specific_exe = exe_lower
                        .as_ref()
                        .map(|s| s.trim_end_matches(".exe").len() >= 5)
                        .unwrap_or(false);
                    if prod_ok || specific_exe {
                        return Some(entry);
                    }
                }
            }
        }

        // Priority 3: Product name keyword match
        for &idx in &self.match_order {
            let entry = &self.entries[idx];
            let rule = &entry.r#match;
            let hit_prod = rule.product_names.iter().any(|pn| {
                let pn_l = pn.trim().to_lowercase();
                if pn_l.is_empty() {
                    return false;
                }
                contains_product_phrase(&disp_lower, &pn_l)
                    || prod_lower
                        .as_ref()
                        .is_some_and(|pl| contains_product_phrase(pl, &pn_l))
            });
            if hit_prod {
                // If publisher_keywords exist and scanned item has a conflicting known publisher, verify gently
                if rule.publisher_keywords.is_empty() || pub_lower.is_empty() {
                    return Some(entry);
                }
                let pub_ok = rule.publisher_keywords.iter().any(|kw| {
                    let kw_l = kw.trim().to_lowercase();
                    !kw_l.is_empty() && (pub_lower.contains(&kw_l) || disp_lower.contains(&kw_l))
                });
                if pub_ok {
                    return Some(entry);
                }
            }
        }

        None
    }

    /// Quick check used by portable anti-flooding directory filter (> 15 exes in one folder)
    pub fn matches_exe_filename_quick(&self, exe_name: &str) -> bool {
        let lower = exe_name.trim().to_lowercase();
        self.entries.iter().any(|e| {
            e.r#match
                .exe_names
                .iter()
                .any(|cand| cand.trim().eq_ignore_ascii_case(&lower))
        })
    }

    /// Build the complete Tool Atlas list with O(1) linkage to local scanned `AppItem`s.
    pub fn build_atlas(&self, apps: &[AppItem], hide_runtimes: bool) -> Vec<AtlasItem> {
        let mut by_dict_id: HashMap<String, Vec<AtlasMatchedLocal>> = HashMap::new();

        for app in apps {
            if app.hidden {
                continue;
            }
            if hide_runtimes && app.is_runtime {
                continue;
            }
            if let Some(ref dict_id) = app.matched_dict_id {
                by_dict_id
                    .entry(dict_id.to_lowercase())
                    .or_default()
                    .push(AtlasMatchedLocal {
                        app_id: app.id.clone(),
                        name: app.name.clone(),
                        version: app.version.clone(),
                        source: app.source.clone(),
                        exe_path: app.exe_path.clone(),
                        icon_data_url: app.icon_data_url.clone(),
                    });
            }
        }

        let mut atlas: Vec<AtlasItem> = self
            .entries
            .iter()
            .map(|entry| {
                let matched = by_dict_id
                    .remove(&entry.id.to_lowercase())
                    .unwrap_or_default();
                let is_downloaded = !matched.is_empty();
                AtlasItem {
                    entry: entry.clone(),
                    is_downloaded,
                    matched_locals: matched,
                }
            })
            .collect();

        // Keep standard 10-category order cleanly
        atlas.sort_by_key(|item| {
            let cat_pos = STANDARD_CATEGORIES
                .iter()
                .position(|&c| c == item.entry.category)
                .unwrap_or(STANDARD_CATEGORIES.len());
            cat_pos
        });

        atlas
    }

    pub fn all_categories(&self) -> Vec<String> {
        let mut cats: Vec<String> = STANDARD_CATEGORIES.iter().map(|s| (*s).to_string()).collect();
        for e in &self.entries {
            if !cats.iter().any(|c| c == &e.category) {
                cats.push(e.category.clone());
            }
        }
        cats
    }
}

/// Word-boundary-aware case-insensitive phrase check so short names like "mpv" or "idm"
/// do not false-match substrings inside unrelated words.
pub fn contains_product_phrase(haystack_lower: &str, needle_lower: &str) -> bool {
    if haystack_lower.is_empty() || needle_lower.is_empty() {
        return false;
    }
    if haystack_lower == needle_lower {
        return true;
    }
    let mut start = 0usize;
    while let Some(rel) = haystack_lower[start..].find(needle_lower) {
        let pos = start + rel;
        let end = pos + needle_lower.len();

        let prev_ok = if pos == 0 {
            true
        } else {
            haystack_lower[..pos]
                .chars()
                .next_back()
                .map(|c| !c.is_ascii_alphabetic())
                .unwrap_or(true)
        };

        let next_ok = if end >= haystack_lower.len() {
            true
        } else {
            haystack_lower[end..]
                .chars()
                .next()
                .map(|c| !c.is_ascii_alphabetic())
                .unwrap_or(true)
        };

        if prev_ok && next_ok {
            return true;
        }
        start = pos + needle_lower.chars().next().map(|c| c.len_utf8()).unwrap_or(1);
    }
    false
}
