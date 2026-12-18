import "./styles/main.css";
import { api } from "./api";
import { renderAtlasView } from "./components/AtlasView";
import { type DrawerTarget, renderDetailDrawer } from "./components/DetailDrawer";
import { renderHeaderBar } from "./components/HeaderBar";
import {
  DEFAULT_BLACKLIST_PATTERNS,
  type SettingsDraft,
  createSettingsDraft,
  renderSettingsModal,
} from "./components/SettingsModal";
import { renderSidebar } from "./components/Sidebar";
import { type ContextMenuState, renderToolList } from "./components/ToolList";
import {
  type MissingFileModalState,
  type UninstallModalState,
  renderMissingFileModal,
  renderUninstallModal,
} from "./components/UninstallModal";
import { escapeHtml } from "./icons";
import type {
  ActiveView,
  AppConfig,
  AppItem,
  AtlasItem,
  AtlasSortMode,
  AtlasStatusFilter,
  PortableRemoveMode,
  ScanReport,
  SourceFilter,
  StorageInfo,
} from "./types";

interface UIState {
  initialized: boolean;
  apps: AppItem[];
  atlas: AtlasItem[];
  config: AppConfig;
  storage: StorageInfo;
  categories: string[];
  scanReport: ScanReport | null;

  activeView: ActiveView;
  mySearchQuery: string;
  atlasSearchQuery: string;

  sourceFilter: SourceFilter;
  selectedMyCategory: string;

  atlasStatusFilter: AtlasStatusFilter;
  selectedAtlasCategory: string;
  atlasOnlyOpenSource: boolean;
  atlasOnlyPortable: boolean;
  atlasSortMode: AtlasSortMode;

  isScanning: boolean;
  exportMenuOpen: boolean;
  dragHovering: boolean;

  drawerTarget: DrawerTarget;
  contextMenu: ContextMenuState | null;
  uninstallModal: UninstallModalState | null;
  missingFileModal: MissingFileModalState | null;
  settingsDraft: SettingsDraft | null;

  toasts: Array<{ id: number; message: string }>;
}

const state: UIState = {
  initialized: false,
  apps: [],
  atlas: [],
  config: {
    scan_dirs: [],
    max_scan_depth: 3,
    max_exes_per_dir: 15,
    hide_runtimes: true,
    exe_blacklist: [...DEFAULT_BLACKLIST_PATTERNS],
    theme: "light",
  },
  storage: {
    data_dir: "./data",
    is_portable_mode: true,
  },
  categories: [],
  scanReport: null,

  activeView: "my_tools",
  mySearchQuery: "",
  atlasSearchQuery: "",

  sourceFilter: "all",
  selectedMyCategory: "all",

  atlasStatusFilter: "all",
  selectedAtlasCategory: "all",
  atlasOnlyOpenSource: false,
  atlasOnlyPortable: false,
  atlasSortMode: "grouped",

  isScanning: false,
  exportMenuOpen: false,
  dragHovering: false,

  drawerTarget: null,
  contextMenu: null,
  uninstallModal: null,
  missingFileModal: null,
  settingsDraft: null,

  toasts: [],
};

let toastSeq = 1;

function showToast(message: string): void {
  const id = toastSeq++;
  state.toasts.push({ id, message });
  renderApp();
  window.setTimeout(() => {
    state.toasts = state.toasts.filter((t) => t.id !== id);
    renderApp();
  }, 3400);
}

function applyPayload(payload: {
  apps: AppItem[];
  atlas: AtlasItem[];
  config: AppConfig;
  storage: StorageInfo;
  categories: string[];
  scan_report: ScanReport | null;
}): void {
  state.apps = payload.apps;
  state.atlas = payload.atlas;
  state.config = payload.config;
  state.storage = payload.storage;
  state.categories = payload.categories;
  if (payload.scan_report) {
    state.scanReport = payload.scan_report;
  }
  document.documentElement.setAttribute(
    "data-theme",
    state.config.theme === "dark" ? "dark" : "light"
  );
}

function getCurrentSearchQuery(): string {
  return state.activeView === "my_tools"
    ? state.mySearchQuery
    : state.atlasSearchQuery;
}

function setCurrentSearchQuery(val: string): void {
  if (state.activeView === "my_tools") {
    state.mySearchQuery = val;
  } else {
    state.atlasSearchQuery = val;
  }
}

function syncSettingsDraftFromDom(): void {
  if (!state.settingsDraft) return;
  const depthEl = document.getElementById(
    "settings-depth-select"
  ) as HTMLSelectElement | null;
  const floodEl = document.getElementById(
    "settings-flood-input"
  ) as HTMLInputElement | null;
  const hideRtEl = document.getElementById(
    "settings-hide-runtimes"
  ) as HTMLInputElement | null;
  const blEl = document.getElementById(
    "settings-blacklist-textarea"
  ) as HTMLTextAreaElement | null;

  if (depthEl) state.settingsDraft.max_scan_depth = Number(depthEl.value) || 3;
  if (floodEl)
    state.settingsDraft.max_exes_per_dir = Math.max(5, Number(floodEl.value) || 15);
  if (hideRtEl) state.settingsDraft.hide_runtimes = hideRtEl.checked;
  if (blEl) state.settingsDraft.blacklist_text = blEl.value;
}

function renderApp(): void {
  const root = document.getElementById("app");
  if (!root) return;

  // Preserve search input cursor & focus across reactive re-renders
  const activeEl = document.activeElement as HTMLInputElement | null;
  const wasSearchFocused = activeEl?.id === "global-search-input";
  const selectionStart = wasSearchFocused ? activeEl.selectionStart : null;
  const selectionEnd = wasSearchFocused ? activeEl.selectionEnd : null;

  // Preserve scroll positions
  const prevTableScroll =
    root.querySelector(".table-scroll")?.scrollTop ?? 0;
  const prevAtlasScroll =
    root.querySelector(".atlas-scroll")?.scrollTop ?? 0;
  const prevSidebarScroll =
    root.querySelector(".sidebar")?.scrollTop ?? 0;

  const visibleMyCount = state.apps.filter(
    (a) => !a.hidden && !(state.config.hide_runtimes && a.is_runtime)
  ).length;
  const atlasLitCount = state.atlas.filter((x) => x.is_downloaded).length;

  const floodCount = state.scanReport?.skipped_flood_dirs.length ?? 0;
  const floodSummary =
    floodCount > 0
      ? `已智能防刷屏过滤 ${floodCount} 个密集命令行子目录（仅保留命中图鉴工具）`
      : null;

  const selectedAppId =
    state.drawerTarget?.kind === "app" ? state.drawerTarget.appId : null;

  root.innerHTML = `
    <div class="app-shell">
      ${renderHeaderBar({
        activeView: state.activeView,
        myToolsCount: visibleMyCount,
        atlasLitCount,
        atlasTotalCount: state.atlas.length,
        searchQuery: getCurrentSearchQuery(),
        isScanning: state.isScanning,
        theme: state.config.theme,
        exportMenuOpen: state.exportMenuOpen,
      })}

      <div class="workspace-body">
        ${renderSidebar({
          activeView: state.activeView,
          apps: state.apps,
          hideRuntimes: state.config.hide_runtimes,
          sourceFilter: state.sourceFilter,
          selectedMyCategory: state.selectedMyCategory,
          atlas: state.atlas,
          atlasStatusFilter: state.atlasStatusFilter,
          selectedAtlasCategory: state.selectedAtlasCategory,
          categories: state.categories,
          storage: state.storage,
        })}

        <main class="main-canvas">
          ${
            !state.initialized
              ? `<div class="empty-state"><h3>正在离线扫描本机工具并加载小工具图鉴...</h3><p>100% 本地解析，不发起任何网络请求</p></div>`
              : state.activeView === "my_tools"
              ? renderToolList({
                  apps: state.apps,
                  hideRuntimes: state.config.hide_runtimes,
                  sourceFilter: state.sourceFilter,
                  selectedCategory: state.selectedMyCategory,
                  searchQuery: state.mySearchQuery,
                  selectedAppId,
                  contextMenu: state.contextMenu,
                  floodSummary,
                })
              : renderAtlasView({
                  atlas: state.atlas,
                  categories: state.categories,
                  selectedCategory: state.selectedAtlasCategory,
                  statusFilter: state.atlasStatusFilter,
                  onlyOpenSource: state.atlasOnlyOpenSource,
                  onlyPortable: state.atlasOnlyPortable,
                  sortMode: state.atlasSortMode,
                  searchQuery: state.atlasSearchQuery,
                })
          }
        </main>
      </div>

      ${renderDetailDrawer({
        target: state.drawerTarget,
        apps: state.apps,
        atlas: state.atlas,
        categories: state.categories,
      })}

      ${renderUninstallModal(state.uninstallModal, state.apps)}
      ${renderMissingFileModal(state.missingFileModal)}
      ${renderSettingsModal(state.settingsDraft, state.storage)}

      ${
        state.dragHovering
          ? `<div class="drop-overlay"><div class="drop-overlay-box">松开鼠标，立即离线解析并收录 .exe 或 .lnk 快捷方式</div></div>`
          : ""
      }

      <div class="toast-container">
        ${state.toasts
          .map((t) => `<div class="toast-item">${escapeHtml(t.message)}</div>`)
          .join("")}
      </div>
    </div>
  `;

  // Restore scroll positions
  const newTableScroll = root.querySelector(".table-scroll");
  if (newTableScroll) newTableScroll.scrollTop = prevTableScroll;
  const newAtlasScroll = root.querySelector(".atlas-scroll");
  if (newAtlasScroll) newAtlasScroll.scrollTop = prevAtlasScroll;
  const newSidebar = root.querySelector(".sidebar");
  if (newSidebar) newSidebar.scrollTop = prevSidebarScroll;

  // Bind search input event & restore cursor position
  const searchInput = document.getElementById(
    "global-search-input"
  ) as HTMLInputElement | null;
  if (searchInput) {
    searchInput.addEventListener("input", () => {
      setCurrentSearchQuery(searchInput.value);
      renderApp();
    });
    if (wasSearchFocused) {
      searchInput.focus();
      if (selectionStart !== null && selectionEnd !== null) {
        searchInput.setSelectionRange(selectionStart, selectionEnd);
      }
    }
  }
}

async function copyTextToClipboard(text: string): Promise<void> {
  try {
    await navigator.clipboard.writeText(text);
    showToast(`已复制链接：${text}`);
  } catch {
    const ta = document.createElement("textarea");
    ta.value = text;
    document.body.appendChild(ta);
    ta.select();
    document.execCommand("copy");
    document.body.removeChild(ta);
    showToast(`已复制链接：${text}`);
  }
}

async function handleLaunch(appId: string, asAdmin: boolean): Promise<void> {
  const app = state.apps.find((a) => a.id === appId);
  if (!app) return;
  try {
    await api.launchApp(appId, asAdmin);
    showToast(
      `${asAdmin ? "已请求管理员权限启动" : "已启动"}：${app.name}`
    );
  } catch (err) {
    const msg = String(err);
    if (msg.startsWith("FILE_MISSING:")) {
      state.missingFileModal = {
        appId: app.id,
        appName: app.name,
        missingPath: app.exe_path ?? "",
      };
      renderApp();
    } else if (msg.startsWith("UNBOUND_EXE:")) {
      showToast("请先为该软件指定主程序 .exe 文件");
      await handleBindExe(null, app.id);
    } else {
      showToast(msg);
    }
  }
}

async function handleBindExe(
  explicitDictId: string | null,
  bindToAppId: string | null
): Promise<void> {
  try {
    const payload = await api.addOrBindExeDialog(explicitDictId, bindToAppId);
    if (payload) {
      applyPayload(payload);
      renderApp();
      if (explicitDictId) {
        showToast("关联成功！该图鉴工具已实时点亮为亮蓝色");
      } else if (bindToAppId) {
        showToast("主程序 .exe 绑定成功");
      } else {
        showToast("已成功添加本地工具");
      }
    }
  } catch (err) {
    showToast(String(err));
  }
}

async function handleRunScan(): Promise<void> {
  if (state.isScanning) return;
  state.isScanning = true;
  renderApp();
  try {
    const payload = await api.scanAll();
    applyPayload(payload);
    const r = payload.scan_report;
    if (r) {
      showToast(
        `扫描完成 (${r.duration_ms}ms)：共收录 ${r.total_apps} 款工具，点亮图鉴 ${r.atlas_lit_count}/${r.atlas_total_count}`
      );
    }
  } catch (err) {
    showToast(`扫描异常：${String(err)}`);
  } finally {
    state.isScanning = false;
    renderApp();
  }
}

async function openUninstallDialog(appId: string): Promise<void> {
  const app = state.apps.find((a) => a.id === appId);
  if (!app) return;

  state.uninstallModal = {
    appId,
    mode: "trash_exe_only",
    folderCheck: null,
    folderSecondStepArmed: false,
    launchedOfficialUninstaller: false,
    busy: false,
  };
  renderApp();

  if (!(app.source === "installed" && app.uninstall_string)) {
    try {
      const chk = await api.precheckPortableUninstall(appId);
      if (state.uninstallModal && state.uninstallModal.appId === appId) {
        state.uninstallModal.folderCheck = chk;
        renderApp();
      }
    } catch (err) {
      showToast(String(err));
    }
  }
}

async function saveSettingsInternal(triggerScan: boolean): Promise<void> {
  if (!state.settingsDraft) return;
  syncSettingsDraftFromDom();
  const draft = state.settingsDraft;
  const blacklist = draft.blacklist_text
    .split(/\r?\n/)
    .map((s) => s.trim())
    .filter((s) => s.length > 0);

  const nextCfg: AppConfig = {
    scan_dirs: draft.scan_dirs,
    max_scan_depth: draft.max_scan_depth,
    max_exes_per_dir: draft.max_exes_per_dir,
    hide_runtimes: draft.hide_runtimes,
    exe_blacklist: blacklist,
    theme: state.config.theme,
  };

  try {
    const payload = await api.saveSettings(nextCfg);
    applyPayload(payload);
    state.settingsDraft = null;
    renderApp();
    if (triggerScan) {
      await handleRunScan();
    } else {
      showToast("扫描设置已保存");
    }
  } catch (err) {
    showToast(String(err));
  }
}

// Global delegated click handler
document.addEventListener("click", async (ev) => {
  const target = ev.target as HTMLElement | null;
  if (!target) return;

  // Close floating menus when clicking elsewhere
  if (state.contextMenu && !target.closest(".ctx-menu")) {
    state.contextMenu = null;
    renderApp();
  }
  if (state.exportMenuOpen && !target.closest(".dropdown-wrap")) {
    state.exportMenuOpen = false;
    renderApp();
  }

  const actionEl = target.closest("[data-action]") as HTMLElement | null;
  if (!actionEl) {
    // Clicking a table row opens its DetailDrawer
    const rowEl = target.closest("[data-row-app-id]") as HTMLElement | null;
    if (rowEl && !target.closest("button")) {
      const appId = rowEl.getAttribute("data-row-app-id");
      if (appId) {
        state.drawerTarget = { kind: "app", appId };
        renderApp();
      }
    }
    return;
  }

  const action = actionEl.getAttribute("data-action");
  if (!action) return;

  // Prevent card click propagation when clicking inner action buttons on an Atlas card
  if (
    action !== "inspect-atlas" &&
    actionEl.closest(".atlas-card") &&
    actionEl.tagName === "BUTTON"
  ) {
    ev.stopPropagation();
  }

  switch (action) {
    case "switch-view": {
      const v = actionEl.getAttribute("data-view") as ActiveView;
      if (v && v !== state.activeView) {
        state.activeView = v;
        state.drawerTarget = null;
        state.contextMenu = null;
        renderApp();
      }
      break;
    }

    case "clear-search": {
      setCurrentSearchQuery("");
      renderApp();
      document.getElementById("global-search-input")?.focus();
      break;
    }

    case "scan-now": {
      await handleRunScan();
      break;
    }

    case "add-single-exe": {
      await handleBindExe(null, null);
      break;
    }

    case "toggle-theme": {
      const nextTheme = state.config.theme === "dark" ? "light" : "dark";
      const payload = await api.saveSettings({ ...state.config, theme: nextTheme });
      applyPayload(payload);
      renderApp();
      break;
    }

    case "toggle-export-menu": {
      state.exportMenuOpen = !state.exportMenuOpen;
      renderApp();
      break;
    }

    case "export-format": {
      state.exportMenuOpen = false;
      renderApp();
      const fmt = actionEl.getAttribute("data-format") as "md" | "csv" | "json";
      try {
        const savedPath = await api.exportInventoryDialog(fmt);
        if (savedPath) {
          showToast(`导出成功：${savedPath}`);
        }
      } catch (err) {
        showToast(String(err));
      }
      break;
    }

    case "restore-backup": {
      state.exportMenuOpen = false;
      renderApp();
      try {
        const res = await api.restoreJsonBackupDialog();
        if (res) {
          applyPayload(res[0]);
          renderApp();
          showToast(`已从备份成功恢复 ${res[1]} 条工具备注/关联记录`);
        }
      } catch (err) {
        showToast(String(err));
      }
      break;
    }

    case "import-dict": {
      try {
        const res = await api.importDictDialog();
        if (res) {
          applyPayload(res[0]);
          renderApp();
          showToast(`成功导入并合并 ${res[1]} 款离线字典条目，图鉴已同步刷新`);
        }
      } catch (err) {
        showToast(String(err));
      }
      break;
    }

    case "filter-my-source": {
      const s = actionEl.getAttribute("data-source") as SourceFilter;
      state.sourceFilter = s;
      state.selectedMyCategory = "all";
      renderApp();
      break;
    }

    case "filter-my-category": {
      const cat = actionEl.getAttribute("data-category") ?? "all";
      state.selectedMyCategory = cat;
      if (state.sourceFilter === "hidden") {
        state.sourceFilter = "all";
      }
      renderApp();
      break;
    }

    case "filter-atlas-status": {
      const st = actionEl.getAttribute("data-status") as AtlasStatusFilter;
      state.atlasStatusFilter = st;
      renderApp();
      break;
    }

    case "filter-atlas-category": {
      const cat = actionEl.getAttribute("data-category") ?? "all";
      state.selectedAtlasCategory = cat;
      renderApp();
      break;
    }

    case "toggle-atlas-opensource": {
      state.atlasOnlyOpenSource = !state.atlasOnlyOpenSource;
      renderApp();
      break;
    }

    case "toggle-atlas-portable": {
      state.atlasOnlyPortable = !state.atlasOnlyPortable;
      renderApp();
      break;
    }

    case "toggle-atlas-sort": {
      state.atlasSortMode =
        state.atlasSortMode === "grouped" ? "lit_first" : "grouped";
      renderApp();
      break;
    }

    case "reset-atlas-filters": {
      state.atlasStatusFilter = "all";
      state.selectedAtlasCategory = "all";
      state.atlasOnlyOpenSource = false;
      state.atlasOnlyPortable = false;
      state.atlasSearchQuery = "";
      renderApp();
      break;
    }

    case "launch-app": {
      state.contextMenu = null;
      const appId = actionEl.getAttribute("data-app-id");
      if (appId) await handleLaunch(appId, false);
      break;
    }

    case "launch-admin": {
      state.contextMenu = null;
      const appId = actionEl.getAttribute("data-app-id");
      if (appId) await handleLaunch(appId, true);
      break;
    }

    case "open-folder": {
      state.contextMenu = null;
      const appId = actionEl.getAttribute("data-app-id");
      if (appId) {
        try {
          await api.openAppFolder(appId);
        } catch (err) {
          showToast(String(err));
        }
      }
      break;
    }

    case "copy-url": {
      state.contextMenu = null;
      const url = actionEl.getAttribute("data-url");
      if (url) await copyTextToClipboard(url);
      break;
    }

    case "open-url": {
      state.contextMenu = null;
      const url = actionEl.getAttribute("data-url");
      if (url) {
        try {
          await api.openExternalLink(url);
        } catch (err) {
          showToast(String(err));
        }
      }
      break;
    }

    case "toggle-fav": {
      state.contextMenu = null;
      const appId = actionEl.getAttribute("data-app-id");
      if (appId) {
        const payload = await api.toggleAppFavorite(appId);
        applyPayload(payload);
        renderApp();
      }
      break;
    }

    case "unhide-app": {
      const appId = actionEl.getAttribute("data-app-id");
      if (appId) {
        const payload = await api.setAppHidden(appId, false);
        applyPayload(payload);
        renderApp();
        showToast("已恢复显示该工具");
      }
      break;
    }

    case "inspect-app": {
      state.contextMenu = null;
      const appId = actionEl.getAttribute("data-app-id");
      if (appId) {
        state.drawerTarget = { kind: "app", appId };
        renderApp();
      }
      break;
    }

    case "inspect-atlas": {
      const dictId = actionEl.getAttribute("data-dict-id");
      if (dictId) {
        state.drawerTarget = { kind: "atlas", dictId };
        renderApp();
      }
      break;
    }

    case "jump-to-local-app": {
      const appId = actionEl.getAttribute("data-app-id");
      if (appId) {
        state.activeView = "my_tools";
        state.sourceFilter = "all";
        state.selectedMyCategory = "all";
        state.mySearchQuery = "";
        state.drawerTarget = { kind: "app", appId };
        renderApp();
      }
      break;
    }

    case "close-drawer": {
      state.drawerTarget = null;
      renderApp();
      break;
    }

    case "bind-app-exe": {
      state.contextMenu = null;
      const appId = actionEl.getAttribute("data-app-id");
      if (appId) await handleBindExe(null, appId);
      break;
    }

    case "bind-atlas-exe": {
      const dictId = actionEl.getAttribute("data-dict-id");
      if (dictId) await handleBindExe(dictId, null);
      break;
    }

    case "save-overrides": {
      const form = document.getElementById(
        "app-override-form"
      ) as HTMLFormElement | null;
      if (!form) break;
      const appId = form.getAttribute("data-app-id");
      if (!appId) break;
      const fd = new FormData(form);
      try {
        const payload = await api.updateAppOverrides({
          app_id: appId,
          name: String(fd.get("name") ?? ""),
          category: String(fd.get("category") ?? ""),
          summary: String(fd.get("summary") ?? ""),
          homepage: String(fd.get("homepage") ?? ""),
          download_url: String(fd.get("download_url") ?? ""),
          launch_args: String(fd.get("launch_args") ?? ""),
          notes: String(fd.get("notes") ?? ""),
          manual_dict_id: String(fd.get("manual_dict_id") ?? ""),
        });
        applyPayload(payload);
        renderApp();
        showToast("修改已保存，后续重新扫描将自动保护您的自定义内容");
      } catch (err) {
        showToast(String(err));
      }
      break;
    }

    case "reset-overrides": {
      const appId = actionEl.getAttribute("data-app-id");
      if (!appId) break;
      try {
        const payload = await api.resetAppOverrides(appId);
        applyPayload(payload);
        renderApp();
        showToast("已恢复自动识别默认值");
      } catch (err) {
        showToast(String(err));
      }
      break;
    }

    case "open-uninstall": {
      state.contextMenu = null;
      const appId = actionEl.getAttribute("data-app-id");
      if (appId) await openUninstallDialog(appId);
      break;
    }

    case "close-uninstall-modal": {
      state.uninstallModal = null;
      renderApp();
      break;
    }

    case "exec-official-uninstall": {
      if (!state.uninstallModal) break;
      const modalApp = state.apps.find((a) => a.id === state.uninstallModal?.appId);
      const isMacTrash = modalApp?.uninstall_kind === "trash_app_bundle";
      state.uninstallModal.busy = true;
      renderApp();
      try {
        const [payload, msg] = await api.uninstallInstalledApp(
          state.uninstallModal.appId
        );
        applyPayload(payload);
        if (isMacTrash) {
          if (
            state.drawerTarget?.kind === "app" &&
            state.drawerTarget.appId === state.uninstallModal?.appId
          ) {
            state.drawerTarget = null;
          }
          state.uninstallModal = null;
          showToast(msg);
        } else if (state.uninstallModal) {
          state.uninstallModal.launchedOfficialUninstaller = true;
          state.uninstallModal.busy = false;
        }
      } catch (err) {
        if (state.uninstallModal) state.uninstallModal.busy = false;
        showToast(String(err));
      }
      renderApp();
      break;
    }

    case "rescan-after-uninstall": {
      state.uninstallModal = null;
      await handleRunScan();
      break;
    }

    case "select-portable-mode": {
      if (!state.uninstallModal) break;
      const m = actionEl.getAttribute("data-mode") as PortableRemoveMode;
      state.uninstallModal.mode = m;
      state.uninstallModal.folderSecondStepArmed = false;
      renderApp();
      break;
    }

    case "arm-folder-second-step": {
      if (!state.uninstallModal) break;
      state.uninstallModal.folderSecondStepArmed = true;
      renderApp();
      break;
    }

    case "confirm-portable-remove": {
      if (!state.uninstallModal) break;
      const modal = state.uninstallModal;
      modal.busy = true;
      renderApp();
      try {
        const [payload, msg] = await api.removePortableApp(
          modal.appId,
          modal.mode,
          modal.folderSecondStepArmed
        );
        if (
          state.drawerTarget?.kind === "app" &&
          state.drawerTarget.appId === modal.appId
        ) {
          state.drawerTarget = null;
        }
        state.uninstallModal = null;
        applyPayload(payload);
        renderApp();
        showToast(msg);
      } catch (err) {
        if (state.uninstallModal) state.uninstallModal.busy = false;
        renderApp();
        showToast(String(err));
      }
      break;
    }

    case "close-missing-modal": {
      state.missingFileModal = null;
      renderApp();
      break;
    }

    case "remove-missing-record": {
      const appId = actionEl.getAttribute("data-app-id");
      state.missingFileModal = null;
      if (appId) {
        const payload = await api.removeMissingRecord(appId);
        if (
          state.drawerTarget?.kind === "app" &&
          state.drawerTarget.appId === appId
        ) {
          state.drawerTarget = null;
        }
        applyPayload(payload);
        renderApp();
        showToast("已移除失效条目");
      }
      break;
    }

    case "relocate-missing-exe": {
      const appId = actionEl.getAttribute("data-app-id");
      state.missingFileModal = null;
      renderApp();
      if (appId) await handleBindExe(null, appId);
      break;
    }

    case "open-settings": {
      state.settingsDraft = createSettingsDraft(state.config);
      renderApp();
      break;
    }

    case "close-settings": {
      state.settingsDraft = null;
      renderApp();
      break;
    }

    case "settings-add-dir": {
      if (!state.settingsDraft) break;
      syncSettingsDraftFromDom();
      try {
        const folder = await api.pickScanFolder();
        if (folder && state.settingsDraft) {
          const exists = state.settingsDraft.scan_dirs.some(
            (d) => d.toLowerCase() === folder.toLowerCase()
          );
          if (!exists) {
            state.settingsDraft.scan_dirs.push(folder);
            renderApp();
          } else {
            showToast("该目录已在扫描列表中");
          }
        }
      } catch (err) {
        showToast(String(err));
      }
      break;
    }

    case "settings-remove-dir": {
      if (!state.settingsDraft) break;
      syncSettingsDraftFromDom();
      const idx = Number(actionEl.getAttribute("data-dir-index"));
      if (!Number.isNaN(idx)) {
        state.settingsDraft.scan_dirs.splice(idx, 1);
        renderApp();
      }
      break;
    }

    case "settings-reset-blacklist": {
      if (!state.settingsDraft) break;
      syncSettingsDraftFromDom();
      state.settingsDraft.blacklist_text = DEFAULT_BLACKLIST_PATTERNS.join("\n");
      renderApp();
      break;
    }

    case "save-settings-only": {
      await saveSettingsInternal(false);
      break;
    }

    case "save-settings-and-scan": {
      await saveSettingsInternal(true);
      break;
    }
  }
});

// Double-click row in "My Tools" to launch directly
document.addEventListener("dblclick", async (ev) => {
  const target = ev.target as HTMLElement | null;
  if (!target || target.closest("button")) return;
  const rowEl = target.closest("[data-row-app-id]") as HTMLElement | null;
  if (rowEl) {
    const appId = rowEl.getAttribute("data-row-app-id");
    if (appId) await handleLaunch(appId, false);
  }
});

// Right-click row in "My Tools" for custom context menu
document.addEventListener("contextmenu", (ev) => {
  const target = ev.target as HTMLElement | null;
  const rowEl = target?.closest("[data-row-app-id]") as HTMLElement | null;
  if (rowEl) {
    ev.preventDefault();
    const appId = rowEl.getAttribute("data-row-app-id");
    if (appId) {
      state.contextMenu = {
        x: ev.clientX,
        y: ev.clientY,
        appId,
      };
      renderApp();
    }
  } else if (state.contextMenu) {
    state.contextMenu = null;
    renderApp();
  }
});

// Global keyboard shortcuts: Ctrl+F focuses search bar, Esc closes modals/drawer/search
document.addEventListener("keydown", (ev) => {
  if ((ev.ctrlKey || ev.metaKey) && ev.key.toLowerCase() === "f") {
    ev.preventDefault();
    const input = document.getElementById(
      "global-search-input"
    ) as HTMLInputElement | null;
    if (input) {
      input.focus();
      input.select();
    }
  } else if (ev.key === "Escape") {
    if (state.contextMenu) {
      state.contextMenu = null;
      renderApp();
    } else if (state.exportMenuOpen) {
      state.exportMenuOpen = false;
      renderApp();
    } else if (state.uninstallModal) {
      state.uninstallModal = null;
      renderApp();
    } else if (state.missingFileModal) {
      state.missingFileModal = null;
      renderApp();
    } else if (state.settingsDraft) {
      state.settingsDraft = null;
      renderApp();
    } else if (state.drawerTarget) {
      state.drawerTarget = null;
      renderApp();
    } else if (getCurrentSearchQuery()) {
      setCurrentSearchQuery("");
      renderApp();
    }
  }
});

// Bootstrap application & register native file drag-and-drop
async function init(): Promise<void> {
  renderApp();

  await api.listenFileDrop(
    (hovering) => {
      if (state.dragHovering !== hovering) {
        state.dragHovering = hovering;
        renderApp();
      }
    },
    async (paths) => {
      try {
        const [payload, added, errors] = await api.addDroppedFiles(paths);
        applyPayload(payload);
        state.initialized = true;
        renderApp();
        if (added > 0) {
          showToast(`已成功解析并添加 ${added} 款拖入的工具`);
        }
        if (errors.length > 0) {
          showToast(errors[0]);
        }
      } catch (err) {
        showToast(String(err));
      }
    }
  );

  try {
    const payload = await api.bootstrapApp();
    state.initialized = true;
    applyPayload(payload);
    renderApp();
    if (payload.scan_report) {
      const r = payload.scan_report;
      showToast(
        `首次扫描完成：发现 ${r.total_apps} 款本地软件，自动点亮图鉴 ${r.atlas_lit_count}/${r.atlas_total_count} 款`
      );
    }
  } catch (err) {
    state.initialized = true;
    renderApp();
    showToast(`初始化失败：${String(err)}`);
  }
}

void init();
