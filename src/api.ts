import { invoke } from "@tauri-apps/api/core";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import type {
  AppConfig,
  BootstrapPayload,
  FolderDeleteCheck,
  PortableRemoveMode,
  UpdateOverridesInput,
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
