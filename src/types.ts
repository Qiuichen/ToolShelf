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
  builtin_pinned_state: "expanded" | "collapsed" | "hidden" | string;
  atlas_custom_order: string[];
  atlas_only_owned: boolean;
  focus_mode?: string;
  focus_groups?: Record<string, string[]>;
  minimize_to_tray?: boolean;
  icon_style?: "precision" | "squircle";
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

export type ActiveView =
  | "home"
  | "my_tools"
  | "atlas"
  | "workflows"
  | "studio"
  | "search"
  | "dna_plugins";
export type FocusMode = "all" | "office" | "gaming" | "dev";
export type SourceFilter = "all" | "installed" | "portable" | "favorites" | "hidden";
export type AtlasStatusFilter = "all" | "downloaded" | "undownloaded";
export type AtlasSortMode = "grouped" | "lit_first" | "custom";

export type BuiltinToolId =
  | "builtin:cmd_shelf"
  | "builtin:site_vault"
  | "builtin:glossary"
  | "builtin:crypto_lock"
  | "builtin:pdf"
  | "builtin:image"
  | "builtin:file_tidy"
  | "builtin:diff"
  | "builtin:qr_rmb"
  | "builtin:save_shelf"
  | "builtin:path_guard";

export interface PdfFileInfo {
  path: string;
  name: string;
  page_count: number;
  formatted_size: string;
}

export interface ImageCompressReport {
  processed: number;
  total_before_bytes: number;
  total_after_bytes: number;
  saved_percent: number;
  formatted_before: string;
  formatted_after: string;
  output_dir: string;
}

export interface TidyOp {
  from: string;
  to: string;
  from_name: string;
  to_rel: string;
}

export interface TidyOptions {
  mode: "by_type" | "by_month" | "batch_rename";
  prefix: string;
  suffix: string;
  find_text: string;
  replace_text: string;
  add_seq: boolean;
}

export interface CmdTemplate {
  id: string;
  title: string;
  group: string;
  description: string;
  template: string;
  is_custom: boolean;
}

export interface GlossaryItem {
  id: string;
  term: string;
  translation: string;
  category: string;
  explanation: string;
  example: string;
  url: string;
  url_label: string;
  is_custom: boolean;
}

export interface SiteEntry {
  id: string;
  name: string;
  category: string;
  url: string;
  description: string;
  is_custom: boolean;
  has_credential: boolean;
  username: string;
  password: string;
  note: string;
  totp_secret: string;
  totp_code: string;
  totp_remaining: number;
  updated_at: string;
}

export interface SiteVaultPayload {
  locked: boolean;
  has_master_password: boolean;
  sites: SiteEntry[];
}

export interface SaveTarget {
  id: string;
  name: string;
  kind: string;
  path: string;
  exists: boolean;
  snapshot_count: number;
  last_snapshot: string | null;
  is_custom: boolean;
}

export interface SnapshotFile {
  file_name: string;
  full_path: string;
  formatted_size: string;
}

export interface PathEntryInfo {
  scope: string;
  raw: string;
  exists: boolean;
  is_duplicate: boolean;
}

export interface PathHealthReport {
  entries: PathEntryInfo[];
  dead_count: number;
  duplicate_count: number;
}

export interface ListeningPort {
  protocol: string;
  local_address: string;
  port: number;
  pid: number;
  process_name: string;
}

export interface HostsProfile {
  id: string;
  name: string;
  content: string;
}

export interface FileHashResult {
  path: string;
  file_name: string;
  size_bytes: number;
  md5: string;
  sha256: string;
  sha512: string;
}

export interface FileCryptoResult {
  output_path: string;
  size_bytes: number;
  summary: string;
}

export interface LocalSearchHit {
  path: string;
  file_name: string;
  parent_dir: string;
  ext: string;
  size_bytes: number;
  modified_ts: number;
  match_type: "filename" | "content" | "pdf" | string;
  snippet: string;
  line_number: number;
}

export interface LocalSearchResponse {
  query: string;
  dirs: string[];
  scanned_files: number;
  duration_ms: number;
  hits: LocalSearchHit[];
}

export interface ShelfItem {
  id: string;
  path: string;
  name: string;
  ext: string;
  is_dir: boolean;
  size_bytes: number;
  file_kind: "image" | "pdf" | "archive" | "executable" | "text" | "folder" | "other" | string;
  added_at: string;
  exists: boolean;
}

export interface ShelfTransferResult {
  count: number;
  target_dir: string;
  summary: string;
}

export interface WorkflowStep {
  kind: "batch_rename" | "image_compress" | "pdf_merge" | "file_hash" | "file_encrypt" | "zip_pack" | string;
  label: string;
  params: Record<string, string>;
}

export interface WorkflowDef {
  id: string;
  name: string;
  icon: string;
  description: string;
  pinned: boolean;
  is_builtin: boolean;
  steps: WorkflowStep[];
}

export interface WorkflowRunResult {
  workflow_name: string;
  output_dir: string;
  output_files: string[];
  logs: string[];
}

export interface DnaAppRecord {
  name: string;
  category: string;
  version: string;
  source: string;
  matched_dict_id: string | null;
  homepage: string;
  download_url: string;
  install_hint: string;
}

export interface MachineDnaSnapshot {
  format: string;
  machine_name: string;
  platform: string;
  exported_at: string;
  total_apps: number;
  atlas_lit_count: number;
  apps: DnaAppRecord[];
}

export interface MachineDnaExportResult {
  output_path: string;
  total_apps: number;
  included_files: string[];
  summary: string;
}

export interface MachineDnaDiffResult {
  remote_machine: string;
  remote_platform: string;
  remote_exported_at: string;
  missing_on_this_pc: DnaAppRecord[];
  extra_on_this_pc: DnaAppRecord[];
  common_count: number;
  restore_script: string;
}

export interface MicroPlugin {
  id: string;
  name: string;
  icon: string;
  category: string;
  version: string;
  author: string;
  description: string;
  html: string;
  file_path: string;
}
