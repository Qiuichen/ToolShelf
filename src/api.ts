import { invoke } from "@tauri-apps/api/core";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import type {
  AppConfig,
  BootstrapPayload,
  CmdTemplate,
  FileCryptoResult,
  FileHashResult,
  FolderDeleteCheck,
  GlossaryItem,
  HostsProfile,
  ImageCompressReport,
  ListeningPort,
  LocalSearchResponse,
  MachineDnaDiffResult,
  MachineDnaExportResult,
  MachineDnaSnapshot,
  MicroPlugin,
  PathHealthReport,
  PdfFileInfo,
  PortableRemoveMode,
  SaveTarget,
  ShelfItem,
  ShelfTransferResult,
  SiteVaultPayload,
  SnapshotFile,
  TidyOp,
  TidyOptions,
  UpdateOverridesInput,
  WorkflowDef,
  WorkflowRunResult,
} from "./types";

export const api = {
  bootstrapApp(): Promise<BootstrapPayload> {
    return invoke<BootstrapPayload>("bootstrap_app");
  },

  scanAll(): Promise<BootstrapPayload> {
    return invoke<BootstrapPayload>("scan_all");
  },

  saveSettings(newConfig: AppConfig): Promise<BootstrapPayload> {
    return invoke<BootstrapPayload>("save_settings", { newConfig });
  },

  pickScanFolder(): Promise<string | null> {
    return invoke<string | null>("pick_scan_folder");
  },

  addOrBindExeDialog(
    explicitDictId?: string | null,
    bindToAppId?: string | null
  ): Promise<BootstrapPayload | null> {
    return invoke<BootstrapPayload | null>("add_or_bind_exe_dialog", {
      explicitDictId: explicitDictId ?? null,
      bindToAppId: bindToAppId ?? null,
    });
  },

  addDroppedFiles(paths: string[]): Promise<[BootstrapPayload, number, string[]]> {
    return invoke<[BootstrapPayload, number, string[]]>("add_dropped_files", {
      paths,
    });
  },

  updateAppOverrides(input: UpdateOverridesInput): Promise<BootstrapPayload> {
    return invoke<BootstrapPayload>("update_app_overrides", { input });
  },

  resetAppOverrides(appId: string): Promise<BootstrapPayload> {
    return invoke<BootstrapPayload>("reset_app_overrides", { appId });
  },

  toggleAppFavorite(appId: string): Promise<BootstrapPayload> {
    return invoke<BootstrapPayload>("toggle_app_favorite", { appId });
  },

  setAppHidden(appId: string, hidden: boolean): Promise<BootstrapPayload> {
    return invoke<BootstrapPayload>("set_app_hidden", { appId, hidden });
  },

  removeMissingRecord(appId: string): Promise<BootstrapPayload> {
    return invoke<BootstrapPayload>("remove_missing_record", { appId });
  },

  launchApp(appId: string, asAdmin = false): Promise<void> {
    return invoke<void>("launch_app", { appId, asAdmin });
  },

  openAppFolder(appId: string): Promise<void> {
    return invoke<void>("open_app_folder", { appId });
  },

  openExternalLink(url: string): Promise<void> {
    return invoke<void>("open_external_link", { url });
  },

  precheckPortableUninstall(appId: string): Promise<FolderDeleteCheck> {
    return invoke<FolderDeleteCheck>("precheck_portable_uninstall", { appId });
  },

  uninstallInstalledApp(appId: string): Promise<[BootstrapPayload, string]> {
    return invoke<[BootstrapPayload, string]>("uninstall_installed_app", { appId });
  },

  removePortableApp(
    appId: string,
    mode: PortableRemoveMode,
    confirmedFolderTwice: boolean
  ): Promise<[BootstrapPayload, string]> {
    return invoke<[BootstrapPayload, string]>("remove_portable_app", {
      appId,
      mode,
      confirmedFolderTwice,
    });
  },

  importDictDialog(): Promise<[BootstrapPayload, number] | null> {
    return invoke<[BootstrapPayload, number] | null>("import_dict_dialog");
  },

  exportInventoryDialog(format: "md" | "csv" | "json"): Promise<string | null> {
    return invoke<string | null>("export_inventory_dialog", { format });
  },

  restoreJsonBackupDialog(): Promise<[BootstrapPayload, number] | null> {
    return invoke<[BootstrapPayload, number] | null>("restore_json_backup_dialog");
  },

  // Built-in Offline Tools
  btPickPdfs(): Promise<PdfFileInfo[]> {
    return invoke<PdfFileInfo[]>("bt_pick_pdfs");
  },
  btMergePdfs(paths: string[]): Promise<string | null> {
    return invoke<string | null>("bt_merge_pdfs", { paths });
  },
  btEditPdf(inputPath: string, deletePages: number[], rotateDeg: number): Promise<string | null> {
    return invoke<string | null>("bt_edit_pdf", { inputPath, deletePages, rotateDeg });
  },
  btSplitPdf(inputPath: string): Promise<string | null> {
    return invoke<string | null>("bt_split_pdf", { inputPath });
  },
  btPickImages(): Promise<string[]> {
    return invoke<string[]>("bt_pick_images");
  },
  btCompressImages(
    paths: string[],
    format: string,
    quality: number,
    maxWidth: number | null
  ): Promise<ImageCompressReport | null> {
    return invoke<ImageCompressReport | null>("bt_compress_images", {
      paths,
      format,
      quality,
      maxWidth,
    });
  },
  btStitchImages(paths: string[], direction: string, gapPx: number): Promise<string | null> {
    return invoke<string | null>("bt_stitch_images", { paths, direction, gapPx });
  },
  btTidyPreview(dir: string, opts: TidyOptions): Promise<TidyOp[]> {
    return invoke<TidyOp[]>("bt_tidy_preview", { dir, opts });
  },
  btTidyExecute(ops: TidyOp[]): Promise<[number, number, number]> {
    return invoke<[number, number, number]>("bt_tidy_execute", { ops });
  },
  btTidyUndo(): Promise<[string, number]> {
    return invoke<[string, number]>("bt_tidy_undo");
  },
  btTidyUndoCount(): Promise<number> {
    return invoke<number>("bt_tidy_undo_count");
  },
  btQrSvg(content: string): Promise<string> {
    return invoke<string>("bt_qr_svg", { content });
  },
  btQrSavePng(content: string): Promise<string | null> {
    return invoke<string | null>("bt_qr_save_png", { content });
  },
  btCmdList(): Promise<CmdTemplate[]> {
    return invoke<CmdTemplate[]>("bt_cmd_list");
  },
  btCmdSave(tpl: CmdTemplate): Promise<CmdTemplate[]> {
    return invoke<CmdTemplate[]>("bt_cmd_save", { tpl });
  },
  btCmdDelete(id: string): Promise<CmdTemplate[]> {
    return invoke<CmdTemplate[]>("bt_cmd_delete", { id });
  },
  btGlossaryList(): Promise<GlossaryItem[]> {
    return invoke<GlossaryItem[]>("bt_glossary_list");
  },
  btGlossarySave(item: GlossaryItem): Promise<GlossaryItem[]> {
    return invoke<GlossaryItem[]>("bt_glossary_save", { item });
  },
  btGlossaryDelete(id: string): Promise<GlossaryItem[]> {
    return invoke<GlossaryItem[]>("bt_glossary_delete", { id });
  },
  btVaultLoad(): Promise<SiteVaultPayload> {
    return invoke<SiteVaultPayload>("bt_vault_load");
  },
  btVaultUnlock(masterPassword: string): Promise<SiteVaultPayload> {
    return invoke<SiteVaultPayload>("bt_vault_unlock", { masterPassword });
  },
  btVaultLock(): Promise<SiteVaultPayload> {
    return invoke<SiteVaultPayload>("bt_vault_lock");
  },
  btVaultSetMaster(newMasterPassword: string | null): Promise<SiteVaultPayload> {
    return invoke<SiteVaultPayload>("bt_vault_set_master", { newMasterPassword });
  },
  btVaultSaveCred(
    siteId: string,
    username: string,
    password: string,
    note: string,
    totpSecret = ""
  ): Promise<SiteVaultPayload> {
    return invoke<SiteVaultPayload>("bt_vault_save_cred", {
      siteId,
      username,
      password,
      note,
      totpSecret,
    });
  },
  btVaultAddSite(
    name: string,
    category: string,
    url: string,
    description: string
  ): Promise<SiteVaultPayload> {
    return invoke<SiteVaultPayload>("bt_vault_add_site", {
      name,
      category,
      url,
      description,
    });
  },
  btVaultDelSite(siteId: string): Promise<SiteVaultPayload> {
    return invoke<SiteVaultPayload>("bt_vault_del_site", { siteId });
  },
  btVaultGenPassword(len = 16): Promise<string> {
    return invoke<string>("bt_vault_gen_password", { len });
  },
  btVaultExportTsvault(): Promise<string | null> {
    return invoke<string | null>("bt_vault_export_tsvault");
  },
  btVaultImportTsvault(): Promise<SiteVaultPayload | null> {
    return invoke<SiteVaultPayload | null>("bt_vault_import_tsvault");
  },
  // ==================== v3.0 Crypto & Hash ====================
  btPickAnyFiles(title?: string): Promise<string[]> {
    return invoke<string[]>("bt_pick_any_files", { title: title ?? null });
  },
  btFileHash(paths: string[]): Promise<FileHashResult[]> {
    return invoke<FileHashResult[]>("bt_file_hash", { paths });
  },
  btFileEncrypt(inputPath: string, password: string): Promise<FileCryptoResult> {
    return invoke<FileCryptoResult>("bt_file_encrypt", { inputPath, password });
  },
  btFileDecrypt(inputPath: string, password: string): Promise<FileCryptoResult> {
    return invoke<FileCryptoResult>("bt_file_decrypt", { inputPath, password });
  },
  // ==================== v3.0 Local Search ====================
  btSearchDirsGet(): Promise<string[]> {
    return invoke<string[]>("bt_search_dirs_get");
  },
  btSearchDirsSave(dirs: string[]): Promise<string[]> {
    return invoke<string[]>("bt_search_dirs_save", { dirs });
  },
  btLocalSearch(
    query: string,
    searchContent: boolean,
    searchPdf: boolean
  ): Promise<LocalSearchResponse> {
    return invoke<LocalSearchResponse>("bt_local_search", {
      query,
      searchContent,
      searchPdf,
    });
  },
  btOpenLocalPath(path: string, revealParent = false): Promise<void> {
    return invoke<void>("bt_open_local_path", { path, revealParent });
  },
  // ==================== v3.0 Dynamic Drop Shelf ====================
  btShelfList(): Promise<ShelfItem[]> {
    return invoke<ShelfItem[]>("bt_shelf_list");
  },
  btShelfAdd(paths: string[]): Promise<ShelfItem[]> {
    return invoke<ShelfItem[]>("bt_shelf_add", { paths });
  },
  btShelfRemove(id: string): Promise<ShelfItem[]> {
    return invoke<ShelfItem[]>("bt_shelf_remove", { id });
  },
  btShelfClear(): Promise<ShelfItem[]> {
    return invoke<ShelfItem[]>("bt_shelf_clear");
  },
  btShelfTransfer(ids: string[], moveFiles: boolean): Promise<ShelfTransferResult | null> {
    return invoke<ShelfTransferResult | null>("bt_shelf_transfer", { ids, moveFiles });
  },
  btShelfZip(ids: string[]): Promise<ShelfTransferResult | null> {
    return invoke<ShelfTransferResult | null>("bt_shelf_zip", { ids });
  },
  // ==================== v3.0 Workflows ====================
  btWfList(): Promise<WorkflowDef[]> {
    return invoke<WorkflowDef[]>("bt_wf_list");
  },
  btWfSave(workflow: WorkflowDef): Promise<WorkflowDef[]> {
    return invoke<WorkflowDef[]>("bt_wf_save", { workflow });
  },
  btWfDelete(id: string): Promise<WorkflowDef[]> {
    return invoke<WorkflowDef[]>("bt_wf_delete", { id });
  },
  btWfTogglePin(id: string): Promise<WorkflowDef[]> {
    return invoke<WorkflowDef[]>("bt_wf_toggle_pin", { id });
  },
  btWfRun(
    workflowId: string,
    inputFiles: string[],
    runtimePassword?: string | null
  ): Promise<WorkflowRunResult> {
    return invoke<WorkflowRunResult>("bt_wf_run", {
      workflowId,
      inputFiles,
      runtimePassword: runtimePassword ?? null,
    });
  },
  // ==================== v3.0 Machine DNA ====================
  btDnaPreview(): Promise<MachineDnaSnapshot> {
    return invoke<MachineDnaSnapshot>("bt_dna_preview");
  },
  btDnaExport(includeVault: boolean): Promise<MachineDnaExportResult | null> {
    return invoke<MachineDnaExportResult | null>("bt_dna_export", { includeVault });
  },
  btDnaDiffDialog(): Promise<MachineDnaDiffResult | null> {
    return invoke<MachineDnaDiffResult | null>("bt_dna_diff_dialog");
  },
  // ==================== v3.0 Micro-Plugins ====================
  btPluginsList(): Promise<MicroPlugin[]> {
    return invoke<MicroPlugin[]>("bt_plugins_list");
  },
  btPluginsSave(plugin: MicroPlugin): Promise<MicroPlugin[]> {
    return invoke<MicroPlugin[]>("bt_plugins_save", { plugin });
  },
  btPluginsImportDialog(): Promise<MicroPlugin[] | null> {
    return invoke<MicroPlugin[] | null>("bt_plugins_import_dialog");
  },
  btPluginsDelete(id: string): Promise<MicroPlugin[]> {
    return invoke<MicroPlugin[]>("bt_plugins_delete", { id });
  },
  btSaveList(): Promise<SaveTarget[]> {
    return invoke<SaveTarget[]>("bt_save_list");
  },
  btSaveAddCustom(name: string, kind: string, path: string): Promise<SaveTarget[]> {
    return invoke<SaveTarget[]>("bt_save_add_custom", { name, kind, path });
  },
  btSaveCreateSnapshot(targetId: string): Promise<string> {
    return invoke<string>("bt_save_create_snapshot", { targetId });
  },
  btSaveListSnapshots(targetId: string): Promise<SnapshotFile[]> {
    return invoke<SnapshotFile[]>("bt_save_list_snapshots", { targetId });
  },
  btSaveRestoreSnapshot(zipPath: string, targetDir: string): Promise<string> {
    return invoke<string>("bt_save_restore_snapshot", { zipPath, targetDir });
  },
  btDiagPath(): Promise<PathHealthReport> {
    return invoke<PathHealthReport>("bt_diag_path");
  },
  btDiagCleanUserPath(): Promise<string> {
    return invoke<string>("bt_diag_clean_user_path");
  },
  btDiagPorts(): Promise<ListeningPort[]> {
    return invoke<ListeningPort[]>("bt_diag_ports");
  },
  btDiagKillPid(pid: number): Promise<string> {
    return invoke<string>("bt_diag_kill_pid", { pid });
  },
  btDiagHostsRead(): Promise<string> {
    return invoke<string>("bt_diag_hosts_read");
  },
  btDiagHostsProfiles(): Promise<HostsProfile[]> {
    return invoke<HostsProfile[]>("bt_diag_hosts_profiles");
  },
  btDiagHostsSaveProfile(name: string, content: string): Promise<HostsProfile[]> {
    return invoke<HostsProfile[]>("bt_diag_hosts_save_profile", { name, content });
  },
  btDiagHostsApply(content: string): Promise<string> {
    return invoke<string>("bt_diag_hosts_apply", { content });
  },

  async listenFileDrop(
    onHoverChange: (hovering: boolean) => void,
    onDropPaths: (paths: string[]) => void
  ): Promise<() => void> {
    try {
      const webview = getCurrentWebview();
      return await webview.onDragDropEvent((event) => {
        if (event.payload.type === "enter" || event.payload.type === "over") {
          onHoverChange(true);
        } else if (event.payload.type === "leave") {
          onHoverChange(false);
        } else if (event.payload.type === "drop") {
          onHoverChange(false);
          if (event.payload.paths && event.payload.paths.length > 0) {
            onDropPaths(event.payload.paths);
          }
        }
      });
    } catch {
      return () => {};
    }
  },
};
