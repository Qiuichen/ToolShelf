use serde::{Deserialize, Serialize};

pub const STANDARD_CATEGORIES: &[&str] = &[
    "压缩解压",
    "下载传输",
    "文件搜索与管理",
    "磁盘清理与卸载",
    "截图录屏与剪贴板",
    "影音与图像",
    "文档与文本编辑",
    "系统增强与桌面效率",
    "硬件检测与启动盘",
    "进程诊断与网络工具",
    "开发与数据调试",
    "安全加密与备份同步",
];

/// Current build target platform identifier: `windows` | `macos` | `linux`.
pub fn current_platform() -> &'static str {
    if cfg!(target_os = "windows") {
        "windows"
    } else if cfg!(target_os = "macos") {
        "macos"
    } else {
        "linux"
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AppSource {
    Installed,
    Portable,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UserOverrides {
    pub name: Option<String>,
    pub category: Option<String>,
    pub summary: Option<String>,
    pub homepage: Option<String>,
    pub download_url: Option<String>,
    pub launch_args: Option<String>,
    pub notes: Option<String>,
}

impl UserOverrides {
    pub fn has_any(&self) -> bool {
        self.name.is_some()
            || self.category.is_some()
            || self.summary.is_some()
            || self.homepage.is_some()
            || self.download_url.is_some()
            || self.launch_args.is_some()
            || self.notes.is_some()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppItem {
    /// Unique stable key: normalized lowercase exe path, or `reg://<branch>/<subkey>` if unbound
    pub id: String,
    pub name: String,
    pub source: AppSource,
    /// Full path to `.exe` if resolved or bound
    pub exe_path: Option<String>,
    /// Normalized lowercase `.exe` path for O(1) deduplication
    pub normalized_exe_path: Option<String>,
    pub install_location: Option<String>,
    pub version: String,
    pub publisher: String,
    pub category: String,
    pub summary: String,
    pub homepage: String,
    pub download_url: String,
    pub uninstall_string: Option<String>,
    pub quiet_uninstall_string: Option<String>,
    /// PE header TimeDateStamp (validated 1995..=current_year+1)
    pub pe_build_time: Option<String>,
    /// Registry InstallDate or filesystem mtime
    pub local_modified_time: Option<String>,
    /// PE raw metadata fields for transparency in DetailDrawer
    pub pe_product_name: Option<String>,
    pub pe_file_description: Option<String>,
    pub pe_original_filename: Option<String>,
    /// Base64 PNG data URL loaded from local `data/icons/<hash>.png`
    pub icon_data_url: Option<String>,
    /// Linked dictionary ID (for O(1) Tool Atlas blue highlight)
    pub matched_dict_id: Option<String>,
    /// True if user explicitly associated this item with a dictionary ID (protected on rescan)
    pub user_matched_dict_id: Option<String>,
    /// True if user manually added or bound the `.exe` path (kept across rescans even outside scan_dirs)
    #[serde(default)]
    pub manual_added: bool,
    /// True if detected as system runtime redistributable (VC++, .NET, SDK, etc.)
    #[serde(default)]
    pub is_runtime: bool,
    #[serde(default)]
    pub favorite: bool,
    #[serde(default)]
    pub hidden: bool,
    #[serde(default)]
    pub user_overrides: UserOverrides,
    /// Raw auto-detected values preserved so user can click "Restore Auto Values"
    #[serde(default)]
    pub auto_name: String,
    #[serde(default)]
    pub auto_category: String,
    #[serde(default)]
    pub auto_summary: String,
    #[serde(default)]
    pub auto_homepage: String,
    #[serde(default)]
    pub auto_download_url: String,
    /// macOS CFBundleIdentifier / Linux desktop-file id or Flatpak app id
    #[serde(default)]
    pub bundle_id: Option<String>,
    /// `registry` (Windows official uninstaller) | `trash_app_bundle` (macOS .app) | `command_hint` (Linux/Homebrew command)
    #[serde(default)]
    pub uninstall_kind: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DictMatchRule {
    #[serde(default)]
    pub exe_names: Vec<String>,
    #[serde(default)]
    pub bundle_ids: Vec<String>,
    #[serde(default)]
    pub original_filenames: Vec<String>,
    #[serde(default)]
    pub product_names: Vec<String>,
    #[serde(default)]
    pub publisher_keywords: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DictEntry {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub aliases: Vec<String>,
    pub category: String,
    pub summary: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default = "default_license_type")]
    pub license_type: String,
    #[serde(default)]
    pub portable_available: bool,
    #[serde(default)]
    pub homepage: String,
    #[serde(default)]
    pub download_url: String,
    #[serde(default)]
    pub r#match: DictMatchRule,
    #[serde(default)]
    pub is_user_custom: bool,
}

fn default_license_type() -> String {
    "免费软件".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DictFile {
    #[serde(default = "default_schema_version")]
    pub schema_version: String,
    #[serde(default)]
    pub dict_version: String,
    #[serde(default)]
    pub updated_at: String,
    pub entries: Vec<DictEntry>,
}

fn default_schema_version() -> String {
    "1.1".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AtlasMatchedLocal {
    pub app_id: String,
    pub name: String,
    pub version: String,
    pub source: AppSource,
    pub exe_path: Option<String>,
    pub icon_data_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AtlasItem {
    pub entry: DictEntry,
    pub is_downloaded: bool,
    pub matched_locals: Vec<AtlasMatchedLocal>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub scan_dirs: Vec<String>,
    pub max_scan_depth: u32,
    pub max_exes_per_dir: usize,
    pub hide_runtimes: bool,
    pub exe_blacklist: Vec<String>,
    pub theme: String,
    /// Built-in pinned strip state in Tool Atlas: "expanded" | "collapsed" | "hidden"
    #[serde(default = "default_pinned_state")]
    pub builtin_pinned_state: String,
    /// User custom drag-and-drop order of Atlas card IDs (built-in + dictionary entries)
    #[serde(default)]
    pub atlas_custom_order: Vec<String>,
    /// Quick toggle in Tool Atlas: show only owned/lit tools (+ built-in tools)
    #[serde(default)]
    pub atlas_only_owned: bool,
    /// Active Focus Mode: "all" | "office" | "gaming" | "dev"
    #[serde(default = "default_focus_mode")]
    pub focus_mode: String,
    /// User-pinned app IDs per focus mode (for 1-click launch group)
    #[serde(default)]
    pub focus_groups: std::collections::HashMap<String, Vec<String>>,
    /// Hide window to system tray when clicking close button
    #[serde(default)]
    pub minimize_to_tray: bool,
    /// Icon design system: "precision" (default, crisp 1.5px optical lines) | "squircle" (Apple SF gradient badges)
    #[serde(default = "default_icon_style")]
    pub icon_style: String,
}

fn default_pinned_state() -> String {
    "expanded".to_string()
}

fn default_focus_mode() -> String {
    "all".to_string()
}

fn default_icon_style() -> String {
    "precision".to_string()
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            scan_dirs: Vec::new(),
            max_scan_depth: 3,
            max_exes_per_dir: 15,
            hide_runtimes: true,
            exe_blacklist: default_blacklist(),
            theme: "light".to_string(),
            builtin_pinned_state: "expanded".to_string(),
            atlas_custom_order: Vec::new(),
            atlas_only_owned: false,
            focus_mode: "all".to_string(),
            focus_groups: std::collections::HashMap::new(),
            minimize_to_tray: false,
            icon_style: "precision".to_string(),
        }
    }
}

pub fn default_blacklist() -> Vec<String> {
    default_blacklist_for(current_platform())
}

pub fn default_blacklist_for(platform: &str) -> Vec<String> {
    if platform != "windows" {
        return vec![
            "*uninstall*",
            "*updater*",
            "*update-helper*",
            "*crashpad*",
            "*crash*report*",
            "chrome-sandbox",
            "*helper*",
            "*.so",
            "*.dylib",
        ]
        .into_iter()
        .map(String::from)
        .collect();
    }
    vec![
        "unins*.exe",
        "uninstall*.exe",
        "setup*.exe",
        "install*.exe",
        "msiexec.exe",
        "update*.exe",
        "updater*.exe",
        "crash*.exe",
        "reporter*.exe",
        "helper*.exe",
        "elevate*.exe",
        "launcher_helper*.exe",
        "7zG.exe",
        "console*.exe",
        "vc_redist*.exe",
        "dxsetup*.exe",
        "dotnet*.exe",
    ]
    .into_iter()
    .map(String::from)
    .collect()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FloodDirNotice {
    pub dir_path: String,
    pub total_exes: usize,
    pub kept_matched: usize,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ScanReport {
    pub total_apps: usize,
    pub installed_count: usize,
    pub portable_count: usize,
    pub atlas_lit_count: usize,
    pub atlas_total_count: usize,
    pub skipped_flood_dirs: Vec<FloodDirNotice>,
    pub duration_ms: u128,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FolderDeleteCheck {
    pub allowed: bool,
    pub reason: Option<String>,
    pub folder_path: String,
    pub file_count: usize,
    pub total_bytes: u64,
    pub formatted_size: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PortableRemoveMode {
    HideOnly,
    TrashExeOnly,
    TrashDedicatedFolder,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageInfo {
    pub data_dir: String,
    pub is_portable_mode: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BootstrapPayload {
    pub platform: String,
    pub apps: Vec<AppItem>,
    pub atlas: Vec<AtlasItem>,
    pub config: AppConfig,
    pub storage: StorageInfo,
    pub categories: Vec<String>,
    pub scan_report: Option<ScanReport>,
}
