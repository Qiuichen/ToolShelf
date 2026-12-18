export type AppSource = "installed" | "portable";
export type Platform = "windows" | "macos" | "linux";

export interface UserOverrides {
  name: string | null;
  category: string | null;
  summary: string | null;
  homepage: string | null;
  download_url: string | null;
  launch_args: string | null;
  notes: string | null;
}

export interface AppItem {
  id: string;
  name: string;
  source: AppSource;
  exe_path: string | null;
  normalized_exe_path: string | null;
  install_location: string | null;
  version: string;
  publisher: string;
  category: string;
  summary: string;
  homepage: string;
  download_url: string;
  uninstall_string: string | null;
  quiet_uninstall_string: string | null;
  pe_build_time: string | null;
  local_modified_time: string | null;
  pe_product_name: string | null;
  pe_file_description: string | null;
  pe_original_filename: string | null;
  icon_data_url: string | null;
  matched_dict_id: string | null;
  user_matched_dict_id: string | null;
  manual_added: boolean;
  is_runtime: boolean;
  favorite: boolean;
  hidden: boolean;
  user_overrides: UserOverrides;
  auto_name: string;
  auto_category: string;
  auto_summary: string;
  auto_homepage: string;
  auto_download_url: string;
  bundle_id: string | null;
  uninstall_kind: string | null;
}

export interface DictMatchRule {
  exe_names: string[];
  bundle_ids: string[];
  original_filenames: string[];
  product_names: string[];
  publisher_keywords: string[];
}

export interface DictEntry {
  id: string;
  name: string;
  aliases: string[];
  category: string;
  summary: string;
  tags: string[];
  license_type: string;
  portable_available: boolean;
  homepage: string;
  download_url: string;
  match: DictMatchRule;
  is_user_custom: boolean;
}

export interface AtlasMatchedLocal {
  app_id: string;
  name: string;
  version: string;
  source: AppSource;
  exe_path: string | null;
  icon_data_url: string | null;
}

export interface AtlasItem {
  entry: DictEntry;
  is_downloaded: boolean;
  matched_locals: AtlasMatchedLocal[];
}

export interface AppConfig {
  scan_dirs: string[];
  max_scan_depth: number;
  max_exes_per_dir: number;
  hide_runtimes: boolean;
  exe_blacklist: string[];
  theme: string;
}

export interface FloodDirNotice {
  dir_path: string;
  total_exes: number;
  kept_matched: number;
}

export interface ScanReport {
  total_apps: number;
  installed_count: number;
  portable_count: number;
  atlas_lit_count: number;
  atlas_total_count: number;
  skipped_flood_dirs: FloodDirNotice[];
  duration_ms: number;
}

export interface StorageInfo {
  data_dir: string;
  is_portable_mode: boolean;
}

export interface BootstrapPayload {
  platform: Platform;
  apps: AppItem[];
  atlas: AtlasItem[];
  config: AppConfig;
  storage: StorageInfo;
  categories: string[];
  scan_report: ScanReport | null;
}

export interface FolderDeleteCheck {
  allowed: boolean;
  reason: string | null;
  folder_path: string;
  file_count: number;
  total_bytes: number;
  formatted_size: string;
}

export type PortableRemoveMode =
  | "hide_only"
  | "trash_exe_only"
  | "trash_dedicated_folder";

export interface UpdateOverridesInput {
  app_id: string;
  name: string | null;
  category: string | null;
  summary: string | null;
  homepage: string | null;
  download_url: string | null;
  launch_args: string | null;
  notes: string | null;
  manual_dict_id: string | null;
}

export type ActiveView = "my_tools" | "atlas";
export type SourceFilter = "all" | "installed" | "portable" | "favorites" | "hidden";
export type AtlasStatusFilter = "all" | "downloaded" | "undownloaded";
export type AtlasSortMode = "grouped" | "lit_first";
