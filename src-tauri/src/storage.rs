use crate::models::{AppConfig, AppItem, DictFile, StorageInfo};
use std::env;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct StorageManager {
    pub data_dir: PathBuf,
    pub icons_dir: PathBuf,
    pub is_portable_mode: bool,
}

impl StorageManager {
    /// Detect portable `data/` directory next to the running `.exe`.
    /// If write access is denied (e.g. inside `C:\Program Files`), automatically fall back to `%APPDATA%\ToolShelf\data`.
    /// Note: Never uses permanent file deletion APIs.
    pub fn init() -> Self {
        if let Some(exe_dir) = env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        {
            // Avoid writing inside Program Files unless user already placed a writable data/ directory there
            let portable_data = exe_dir.join("data");
            if Self::probe_writable_dir(&portable_data) {
                let icons_dir = portable_data.join("icons");
                let _ = fs::create_dir_all(&icons_dir);
                return Self {
                    data_dir: portable_data,
                    icons_dir,
                    is_portable_mode: true,
                };
            }
        }

        // Fallback: %APPDATA%\ToolShelf\data
        let fallback_base = env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| env::temp_dir())
            .join("ToolShelf")
            .join("data");
        let icons_dir = fallback_base.join("icons");
        let _ = fs::create_dir_all(&icons_dir);
        Self {
            data_dir: fallback_base,
            icons_dir,
            is_portable_mode: false,
        }
    }

    fn probe_writable_dir(dir: &Path) -> bool {
        if fs::create_dir_all(dir).is_err() {
            return false;
        }
        let marker = dir.join(".portable_mode");
        match OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(&marker)
        {
            Ok(mut f) => f.write_all(b"ToolShelf Portable Data Directory\n").is_ok(),
            Err(_) => false,
        }
    }

    pub fn info(&self) -> StorageInfo {
        StorageInfo {
            data_dir: self.data_dir.to_string_lossy().to_string(),
            is_portable_mode: self.is_portable_mode,
        }
    }

    pub fn config_path(&self) -> PathBuf {
        self.data_dir.join("config.json")
    }

    pub fn apps_path(&self) -> PathBuf {
        self.data_dir.join("apps.json")
    }

    pub fn user_dict_path(&self) -> PathBuf {
        self.data_dir.join("user_dict.json")
    }

    pub fn load_config(&self) -> AppConfig {
        let path = self.config_path();
        if let Ok(text) = fs::read_to_string(&path) {
            if let Ok(mut cfg) = serde_json::from_str::<AppConfig>(&text) {
                cfg.max_scan_depth = cfg.max_scan_depth.clamp(1, 5);
                if cfg.max_exes_per_dir == 0 {
                    cfg.max_exes_per_dir = 15;
                }
                return cfg;
            }
        }
        let cfg = AppConfig::default();
        let _ = self.save_config(&cfg);
        cfg
    }

    pub fn save_config(&self, cfg: &AppConfig) -> Result<(), String> {
        let json = serde_json::to_string_pretty(cfg).map_err(|e| e.to_string())?;
        fs::write(self.config_path(), json).map_err(|e| format!("保存配置失败: {}", e))
    }

    pub fn load_apps(&self) -> Vec<AppItem> {
        let path = self.apps_path();
        if let Ok(text) = fs::read_to_string(&path) {
            if let Ok(apps) = serde_json::from_str::<Vec<AppItem>>(&text) {
                return apps;
            }
        }
        Vec::new()
    }

    pub fn save_apps(&self, apps: &[AppItem]) -> Result<(), String> {
        let json = serde_json::to_string_pretty(apps).map_err(|e| e.to_string())?;
        fs::write(self.apps_path(), json).map_err(|e| format!("保存软件缓存失败: {}", e))
    }

    pub fn load_user_dict(&self) -> Option<DictFile> {
        let path = self.user_dict_path();
        let text = fs::read_to_string(&path).ok()?;
        serde_json::from_str::<DictFile>(&text).ok()
    }

    pub fn save_user_dict(&self, dict: &DictFile) -> Result<(), String> {
        let json = serde_json::to_string_pretty(dict).map_err(|e| e.to_string())?;
        fs::write(self.user_dict_path(), json).map_err(|e| format!("保存用户字典失败: {}", e))
    }
}
