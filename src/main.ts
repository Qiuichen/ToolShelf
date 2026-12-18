import "./styles/main.css";
import { api } from "./api";
import { renderAtlasView } from "./components/AtlasView";
import {
  type BuiltinToolModalState,
  createInitialBuiltinState,
  renderBuiltinToolModal,
} from "./components/BuiltinToolModal";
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
  BuiltinToolId,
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
  builtinModal: BuiltinToolModalState;
  draggingCardId: string | null;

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
    builtin_pinned_state: "expanded",
    atlas_custom_order: [],
    atlas_only_owned: false,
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
  builtinModal: createInitialBuiltinState(),
  draggingCardId: null,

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
  if (state.config.atlas_custom_order && state.config.atlas_custom_order.length > 0 && state.atlasSortMode === "grouped") {
    state.atlasSortMode = "custom";
  }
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

  // Preserve input cursor & focus across reactive re-renders
  const activeEl = document.activeElement as HTMLInputElement | HTMLTextAreaElement | null;
  const focusedId = activeEl?.id || "";
  const focusedVarKey = activeEl?.getAttribute("data-var-key") || "";
  const selectionStart =
    activeEl && "selectionStart" in activeEl ? activeEl.selectionStart : null;
  const selectionEnd =
    activeEl && "selectionEnd" in activeEl ? activeEl.selectionEnd : null;

  // Preserve scroll positions across main canvas & ALL [data-scroll-preserve] containers inside modals
  const prevTableScroll =
    root.querySelector(".table-scroll")?.scrollTop ?? 0;
  const prevAtlasScroll =
    root.querySelector(".atlas-scroll")?.scrollTop ?? 0;
  const prevSidebarScroll =
    root.querySelector(".sidebar")?.scrollTop ?? 0;
  const preservedScrolls = new Map<string, number>();
  root.querySelectorAll<HTMLElement>("[data-scroll-preserve]").forEach((el) => {
    const key = el.getAttribute("data-scroll-preserve");
    if (key) preservedScrolls.set(key, el.scrollTop);
  });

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
                  onlyOwned: state.config.atlas_only_owned,
                  onlyOpenSource: state.atlasOnlyOpenSource,
                  onlyPortable: state.atlasOnlyPortable,
                  sortMode: state.atlasSortMode,
                  customOrder: state.config.atlas_custom_order,
                  builtinPinnedState: state.config.builtin_pinned_state || "expanded",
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
      ${renderBuiltinToolModal(state.builtinModal)}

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
  preservedScrolls.forEach((top, key) => {
    const el = root.querySelector<HTMLElement>(
      `[data-scroll-preserve="${CSS.escape(key)}"]`
    );
    if (el) el.scrollTop = top;
  });

  // Bind search input event & restore cursor position
  const searchInput = document.getElementById(
    "global-search-input"
  ) as HTMLInputElement | null;
  if (searchInput) {
    searchInput.addEventListener("input", () => {
      setCurrentSearchQuery(searchInput.value);
      renderApp();
    });
  }

  // Restore focus & caret for search input or live built-in tool inputs
  if (focusedId) {
    const el = document.getElementById(focusedId) as HTMLInputElement | HTMLTextAreaElement | null;
    if (el) {
      el.focus();
      if (selectionStart !== null && selectionEnd !== null && "setSelectionRange" in el) {
        try {
          el.setSelectionRange(selectionStart, selectionEnd);
        } catch {}
      }
    }
  } else if (focusedVarKey) {
    const el = root.querySelector(
      `.bt-cmd-var-input[data-var-key="${CSS.escape(focusedVarKey)}"]`
    ) as HTMLInputElement | null;
    if (el) {
      el.focus();
      if (selectionStart !== null && selectionEnd !== null) {
        try {
          el.setSelectionRange(selectionStart, selectionEnd);
        } catch {}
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
    ...state.config,
    scan_dirs: draft.scan_dirs,
    max_scan_depth: draft.max_scan_depth,
    max_exes_per_dir: draft.max_exes_per_dir,
    hide_runtimes: draft.hide_runtimes,
    exe_blacklist: blacklist,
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
      if (state.config.atlas_only_owned) {
        const nextCfg = { ...state.config, atlas_only_owned: false };
        state.config = nextCfg;
        void api.saveSettings(nextCfg);
      }
      renderApp();
      break;
    }

    case "toggle-atlas-only-owned": {
      const nextOwned = !state.config.atlas_only_owned;
      const nextCfg = { ...state.config, atlas_only_owned: nextOwned };
      state.config = nextCfg;
      if (nextOwned) {
        state.atlasStatusFilter = "all";
      }
      renderApp();
      void api.saveSettings(nextCfg);
      break;
    }

    case "set-builtin-pinned": {
      const nextSt = actionEl.getAttribute("data-state") || "expanded";
      const nextCfg = { ...state.config, builtin_pinned_state: nextSt };
      state.config = nextCfg;
      renderApp();
      void api.saveSettings(nextCfg);
      break;
    }

    case "reset-atlas-order": {
      const nextCfg = { ...state.config, atlas_custom_order: [] };
      state.config = nextCfg;
      state.atlasSortMode = "grouped";
      renderApp();
      void api.saveSettings(nextCfg);
      showToast("已恢复图鉴默认排序");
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
      if (state.atlasSortMode === "grouped") {
        state.atlasSortMode = "lit_first";
      } else if (
        state.atlasSortMode === "lit_first" &&
        state.config.atlas_custom_order.length > 0
      ) {
        state.atlasSortMode = "custom";
      } else {
        state.atlasSortMode = "grouped";
      }
      renderApp();
      break;
    }

    case "reset-atlas-filters": {
      state.atlasStatusFilter = "all";
      state.selectedAtlasCategory = "all";
      state.atlasOnlyOpenSource = false;
      state.atlasOnlyPortable = false;
      state.atlasSearchQuery = "";
      if (state.config.atlas_only_owned) {
        state.config = { ...state.config, atlas_only_owned: false };
        void api.saveSettings(state.config);
      }
      renderApp();
      break;
    }

    // =========================================================================
    // Built-in Offline Tools Modal Actions
    // =========================================================================
    case "open-builtin-tool": {
      const bid = actionEl.getAttribute("data-builtin-id") as BuiltinToolId | null;
      if (!bid) break;
      state.builtinModal.activeTool = bid;
      state.drawerTarget = null;
      renderApp();
      // Lazy-load backend data for selected built-in tool
      try {
        if (bid === "builtin:file_tidy") {
          state.builtinModal.tidyUndoCount = await api.btTidyUndoCount();
        } else if (bid === "builtin:qr_rmb" && state.builtinModal.qrText) {
          state.builtinModal.qrSvg = await api.btQrSvg(state.builtinModal.qrText);
        } else if (bid === "builtin:cmd_shelf") {
          state.builtinModal.cmdList = await api.btCmdList();
          if (!state.builtinModal.cmdSelectedId && state.builtinModal.cmdList.length > 0) {
            state.builtinModal.cmdSelectedId = state.builtinModal.cmdList[0].id;
          }
        } else if (bid === "builtin:glossary") {
          state.builtinModal.glossaryList = await api.btGlossaryList();
        } else if (bid === "builtin:site_vault") {
          state.builtinModal.vault = await api.btVaultLoad();
          state.builtinModal.vaultShowPwd = false;
        } else if (bid === "builtin:save_shelf") {
          state.builtinModal.saveTargets = await api.btSaveList();
        } else if (bid === "builtin:path_guard") {
          state.builtinModal.pathReport = await api.btDiagPath();
          state.builtinModal.ports = await api.btDiagPorts();
          state.builtinModal.hostsProfiles = await api.btDiagHostsProfiles();
          try {
            state.builtinModal.hostsContent = await api.btDiagHostsRead();
          } catch {}
        }
        renderApp();
      } catch (err) {
        showToast(String(err));
      }
      break;
    }

    case "close-builtin-tool": {
      state.builtinModal.activeTool = null;
      renderApp();
      break;
    }

    // 1. PDF
    case "bt-pdf-pick": {
      try {
        const picked = await api.btPickPdfs();
        if (picked.length > 0) {
          state.builtinModal.pdfFiles.push(...picked);
          renderApp();
        }
      } catch (err) {
        showToast(String(err));
      }
      break;
    }
    case "bt-pdf-clear": {
      state.builtinModal.pdfFiles = [];
      renderApp();
      break;
    }
    case "bt-pdf-remove": {
      const idx = Number(actionEl.getAttribute("data-idx"));
      state.builtinModal.pdfFiles.splice(idx, 1);
      renderApp();
      break;
    }
    case "bt-pdf-move": {
      const idx = Number(actionEl.getAttribute("data-idx"));
      const dir = Number(actionEl.getAttribute("data-dir"));
      const arr = state.builtinModal.pdfFiles;
      const targetIdx = idx + dir;
      if (targetIdx >= 0 && targetIdx < arr.length) {
        [arr[idx], arr[targetIdx]] = [arr[targetIdx], arr[idx]];
        renderApp();
      }
      break;
    }
    case "bt-pdf-merge": {
      state.builtinModal.busy = true;
      renderApp();
      try {
        const msg = await api.btMergePdfs(state.builtinModal.pdfFiles.map((f) => f.path));
        if (msg) showToast(msg);
      } catch (err) {
        showToast(String(err));
      } finally {
        state.builtinModal.busy = false;
        renderApp();
      }
      break;
    }
    case "bt-pdf-split": {
      const first = state.builtinModal.pdfFiles[0];
      if (!first) break;
      state.builtinModal.busy = true;
      renderApp();
      try {
        const msg = await api.btSplitPdf(first.path);
        if (msg) showToast(msg);
      } catch (err) {
        showToast(String(err));
      } finally {
        state.builtinModal.busy = false;
        renderApp();
      }
      break;
    }
    case "bt-pdf-edit": {
      const first = state.builtinModal.pdfFiles[0];
      if (!first) break;
      const delInput = (document.getElementById("bt-pdf-del-input") as HTMLInputElement | null)?.value ?? "";
      const rotVal = Number((document.getElementById("bt-pdf-rot-select") as HTMLSelectElement | null)?.value ?? "0");
      state.builtinModal.pdfDeletePages = delInput;
      state.builtinModal.pdfRotateDeg = rotVal;
      const deletePages = delInput
        .split(/[,，\s]+/)
        .map((s) => Number(s.trim()))
        .filter((n) => Number.isInteger(n) && n >= 1);
      state.builtinModal.busy = true;
      renderApp();
      try {
        const msg = await api.btEditPdf(first.path, deletePages, rotVal);
        if (msg) showToast(msg);
      } catch (err) {
        showToast(String(err));
      } finally {
        state.builtinModal.busy = false;
        renderApp();
      }
      break;
    }

    // 2. Image
    case "bt-img-tab": {
      state.builtinModal.imgSubTab =
        actionEl.getAttribute("data-tab") === "stitch" ? "stitch" : "compress";
      renderApp();
      break;
    }
    case "bt-img-pick": {
      try {
        const picked = await api.btPickImages();
        if (picked.length > 0) {
          state.builtinModal.imgFiles.push(...picked);
          renderApp();
        }
      } catch (err) {
        showToast(String(err));
      }
      break;
    }
    case "bt-img-remove": {
      const idx = Number(actionEl.getAttribute("data-idx"));
      state.builtinModal.imgFiles.splice(idx, 1);
      renderApp();
      break;
    }
    case "bt-img-compress": {
      const fmt = ((document.getElementById("bt-img-fmt") as HTMLSelectElement | null)?.value ?? "jpg") as "jpg" | "webp" | "png";
      const q = Number((document.getElementById("bt-img-quality") as HTMLInputElement | null)?.value ?? "82");
      const maxWStr = (document.getElementById("bt-img-maxw") as HTMLInputElement | null)?.value ?? "";
      state.builtinModal.imgFormat = fmt;
      state.builtinModal.imgQuality = q;
      state.builtinModal.imgMaxWidth = maxWStr;
      const maxW = maxWStr.trim() ? Number(maxWStr.trim()) : null;
      state.builtinModal.busy = true;
      renderApp();
      try {
        const rep = await api.btCompressImages(state.builtinModal.imgFiles, fmt, q, maxW);
        if (rep) {
          state.builtinModal.imgReport = rep;
          showToast(`批量压缩完成：节省 ${rep.saved_percent}% 空间`);
        }
      } catch (err) {
        showToast(String(err));
      } finally {
        state.builtinModal.busy = false;
        renderApp();
      }
      break;
    }
    case "bt-img-stitch": {
      const dir = ((document.getElementById("bt-img-stitch-dir") as HTMLSelectElement | null)?.value ?? "vertical") as "vertical" | "horizontal";
      const gap = Number((document.getElementById("bt-img-stitch-gap") as HTMLInputElement | null)?.value ?? "0");
      state.builtinModal.imgStitchDir = dir;
      state.builtinModal.imgStitchGap = gap;
      state.builtinModal.busy = true;
      renderApp();
      try {
        const msg = await api.btStitchImages(state.builtinModal.imgFiles, dir, gap);
        if (msg) showToast(msg);
      } catch (err) {
        showToast(String(err));
      } finally {
        state.builtinModal.busy = false;
        renderApp();
      }
      break;
    }

    // 3. FileTidy
    case "bt-tidy-pick-dir": {
      const dir = await api.pickScanFolder();
      if (dir) {
        state.builtinModal.tidyDir = dir;
        state.builtinModal.tidyOps = [];
        renderApp();
      }
      break;
    }
    case "bt-tidy-mode": {
      const m = actionEl.getAttribute("data-mode") as "by_type" | "by_month" | "batch_rename";
      state.builtinModal.tidyOpts.mode = m;
      state.builtinModal.tidyOps = [];
      renderApp();
      break;
    }
    case "bt-tidy-preview": {
      if (state.builtinModal.tidyOpts.mode === "batch_rename") {
        state.builtinModal.tidyOpts.prefix = (document.getElementById("bt-tidy-prefix") as HTMLInputElement | null)?.value ?? "";
        state.builtinModal.tidyOpts.suffix = (document.getElementById("bt-tidy-suffix") as HTMLInputElement | null)?.value ?? "";
        state.builtinModal.tidyOpts.find_text = (document.getElementById("bt-tidy-find") as HTMLInputElement | null)?.value ?? "";
        state.builtinModal.tidyOpts.replace_text = (document.getElementById("bt-tidy-replace") as HTMLInputElement | null)?.value ?? "";
        state.builtinModal.tidyOpts.add_seq = (document.getElementById("bt-tidy-seq") as HTMLInputElement | null)?.checked ?? false;
      }
      try {
        state.builtinModal.tidyOps = await api.btTidyPreview(
          state.builtinModal.tidyDir,
          state.builtinModal.tidyOpts
        );
        renderApp();
      } catch (err) {
        showToast(String(err));
      }
      break;
    }
    case "bt-tidy-exec": {
      state.builtinModal.busy = true;
      renderApp();
      try {
        const [done, skipped, undoCnt] = await api.btTidyExecute(state.builtinModal.tidyOps);
        state.builtinModal.tidyOps = [];
        state.builtinModal.tidyUndoCount = undoCnt;
        showToast(`整理完成：成功处理 ${done} 个文件${skipped ? `，跳过冲突 ${skipped} 个` : ""}（支持一键撤销）`);
      } catch (err) {
        showToast(String(err));
      } finally {
        state.builtinModal.busy = false;
        renderApp();
      }
      break;
    }
    case "bt-tidy-undo": {
      try {
        const [msg, undoCnt] = await api.btTidyUndo();
        state.builtinModal.tidyUndoCount = undoCnt;
        renderApp();
        showToast(msg);
      } catch (err) {
        showToast(String(err));
      }
      break;
    }

    // 5. QR & Timestamp
    case "bt-qr-render": {
      const txt = (document.getElementById("bt-qr-input") as HTMLTextAreaElement | null)?.value ?? "";
      state.builtinModal.qrText = txt;
      try {
        state.builtinModal.qrSvg = await api.btQrSvg(txt);
        renderApp();
      } catch (err) {
        showToast(String(err));
      }
      break;
    }
    case "bt-qr-save": {
      const txt = (document.getElementById("bt-qr-input") as HTMLTextAreaElement | null)?.value ?? state.builtinModal.qrText;
      state.builtinModal.qrText = txt;
      try {
        const saved = await api.btQrSavePng(txt);
        if (saved) showToast(`二维码已保存：${saved}`);
      } catch (err) {
        showToast(String(err));
      }
      break;
    }
    case "bt-ts-now": {
      state.builtinModal.tsInput = String(Math.floor(Date.now() / 1000));
      renderApp();
      break;
    }

    // 6. CmdShelf & Glossary & SiteVault
    case "bt-vault-cat": {
      state.builtinModal.vaultCat = actionEl.getAttribute("data-cat") || "全部";
      renderApp();
      break;
    }
    case "bt-vault-toggle-only-cred": {
      state.builtinModal.vaultOnlyWithCred = !state.builtinModal.vaultOnlyWithCred;
      renderApp();
      break;
    }
    case "bt-vault-select": {
      const id = actionEl.getAttribute("data-id") || "";
      if (id && id !== state.builtinModal.vaultSelectedId) {
        state.builtinModal.vaultSelectedId = id;
        state.builtinModal.vaultShowPwd = false;
        renderApp();
      }
      break;
    }
    case "bt-vault-toggle-pwd": {
      const curPass = (document.getElementById("bt-vault-cred-pass") as HTMLInputElement | null)?.value;
      const curUser = (document.getElementById("bt-vault-cred-user") as HTMLInputElement | null)?.value;
      const curNote = (document.getElementById("bt-vault-cred-note") as HTMLTextAreaElement | null)?.value;
      const sel = state.builtinModal.vault?.sites.find((s) => s.id === state.builtinModal.vaultSelectedId);
      if (sel) {
        if (curPass !== undefined) sel.password = curPass;
        if (curUser !== undefined) sel.username = curUser;
        if (curNote !== undefined) sel.note = curNote;
      }
      state.builtinModal.vaultShowPwd = !state.builtinModal.vaultShowPwd;
      renderApp();
      break;
    }
    case "bt-vault-gen-pwd": {
      const generated = await api.btVaultGenPassword(16);
      const passEl = document.getElementById("bt-vault-cred-pass") as HTMLInputElement | null;
      if (passEl) {
        passEl.value = generated;
        passEl.type = "text";
      }
      const sel = state.builtinModal.vault?.sites.find((s) => s.id === state.builtinModal.vaultSelectedId);
      if (sel) sel.password = generated;
      state.builtinModal.vaultShowPwd = true;
      renderApp();
      showToast("已离线生成 16 位高强度随机密码（记得点击加密保存）");
      break;
    }
    case "bt-vault-save-cred": {
      const id = actionEl.getAttribute("data-id") || "";
      const username = (document.getElementById("bt-vault-cred-user") as HTMLInputElement | null)?.value ?? "";
      const password = (document.getElementById("bt-vault-cred-pass") as HTMLInputElement | null)?.value ?? "";
      const note = (document.getElementById("bt-vault-cred-note") as HTMLTextAreaElement | null)?.value ?? "";
      try {
        state.builtinModal.vault = await api.btVaultSaveCred(id, username, password, note);
        renderApp();
        showToast("已通过 AES-256-GCM 加密保存至本地密码箱");
      } catch (err) {
        showToast(String(err));
      }
      break;
    }
    case "bt-vault-clear-cred": {
      const id = actionEl.getAttribute("data-id") || "";
      try {
        state.builtinModal.vault = await api.btVaultSaveCred(id, "", "", "");
        renderApp();
        showToast("已清空该网站的保存凭据");
      } catch (err) {
        showToast(String(err));
      }
      break;
    }
    case "bt-vault-toggle-add": {
      state.builtinModal.vaultAddSiteOpen = !state.builtinModal.vaultAddSiteOpen;
      renderApp();
      break;
    }
    case "bt-vault-save-site": {
      const name = (document.getElementById("bt-vault-new-name") as HTMLInputElement | null)?.value ?? "";
      const category = (document.getElementById("bt-vault-new-cat") as HTMLSelectElement | null)?.value ?? "自定义网站";
      const url = (document.getElementById("bt-vault-new-url") as HTMLInputElement | null)?.value ?? "";
      const description = (document.getElementById("bt-vault-new-desc") as HTMLInputElement | null)?.value ?? "";
      try {
        state.builtinModal.vault = await api.btVaultAddSite(name, category, url, description);
        state.builtinModal.vaultAddSiteOpen = false;
        state.builtinModal.vaultCat = category;
        const added = state.builtinModal.vault.sites[state.builtinModal.vault.sites.length - 1];
        if (added) state.builtinModal.vaultSelectedId = added.id;
        renderApp();
        showToast(`已添加网站：${name}`);
      } catch (err) {
        showToast(String(err));
      }
      break;
    }
    case "bt-vault-del-site": {
      const id = actionEl.getAttribute("data-id") || "";
      try {
        state.builtinModal.vault = await api.btVaultDelSite(id);
        renderApp();
        showToast("已删除自定义网站");
      } catch (err) {
        showToast(String(err));
      }
      break;
    }
    case "bt-vault-toggle-master-panel": {
      state.builtinModal.vaultMasterPanelOpen = !state.builtinModal.vaultMasterPanelOpen;
      renderApp();
      break;
    }
    case "bt-vault-save-master": {
      const pwd = (document.getElementById("bt-vault-new-master") as HTMLInputElement | null)?.value ?? "";
      try {
        state.builtinModal.vault = await api.btVaultSetMaster(pwd.trim() ? pwd.trim() : null);
        state.builtinModal.vaultMasterPanelOpen = false;
        renderApp();
        showToast(pwd.trim() ? "已启用本地主密码 AES-256 锁定保护" : "已切回本机快捷加密模式");
      } catch (err) {
        showToast(String(err));
      }
      break;
    }
    case "bt-vault-unlock": {
      const pwd = (document.getElementById("bt-vault-unlock-input") as HTMLInputElement | null)?.value ?? "";
      try {
        state.builtinModal.vault = await api.btVaultUnlock(pwd);
        renderApp();
        showToast("本地加密密码箱已解锁");
      } catch (err) {
        showToast(String(err));
      }
      break;
    }
    case "bt-vault-lock": {
      state.builtinModal.vault = await api.btVaultLock();
      state.builtinModal.vaultShowPwd = false;
      renderApp();
      showToast("密码箱已立即锁定");
      break;
    }
    case "bt-cmd-group": {
      const nextGroup = actionEl.getAttribute("data-group") || "全部";
      state.builtinModal.cmdGroup = nextGroup;
      const firstInGroup = state.builtinModal.cmdList.find(
        (c) => nextGroup === "全部" || c.group === nextGroup
      );
      if (firstInGroup) {
        state.builtinModal.cmdSelectedId = firstInGroup.id;
      }
      state.builtinModal.cmdVars = {};
      renderApp();
      break;
    }
    case "bt-cmd-select": {
      const nextId = actionEl.getAttribute("data-id") || "";
      if (nextId && nextId !== state.builtinModal.cmdSelectedId) {
        state.builtinModal.cmdSelectedId = nextId;
        state.builtinModal.cmdVars = {};
        renderApp();
      }
      break;
    }
    case "bt-gloss-cat": {
      state.builtinModal.glossaryCat = actionEl.getAttribute("data-cat") || "全部";
      renderApp();
      break;
    }
    case "bt-gloss-toggle-add": {
      state.builtinModal.glossaryAddOpen = !state.builtinModal.glossaryAddOpen;
      renderApp();
      break;
    }
    case "bt-gloss-save-new": {
      const term = (document.getElementById("bt-gloss-term") as HTMLInputElement | null)?.value ?? "";
      const translation = (document.getElementById("bt-gloss-trans") as HTMLInputElement | null)?.value ?? "";
      const category = (document.getElementById("bt-gloss-cat-sel") as HTMLSelectElement | null)?.value ?? "办公与财务";
      const explanation = (document.getElementById("bt-gloss-exp") as HTMLTextAreaElement | null)?.value ?? "";
      const url = (document.getElementById("bt-gloss-url") as HTMLInputElement | null)?.value ?? "";
      const url_label = (document.getElementById("bt-gloss-url-label") as HTMLInputElement | null)?.value ?? "";
      try {
        state.builtinModal.glossaryList = await api.btGlossarySave({
          id: "",
          term,
          translation,
          category,
          explanation,
          example: "",
          url,
          url_label,
          is_custom: true,
        });
        state.builtinModal.glossaryAddOpen = false;
        state.builtinModal.glossaryCat = category;
        renderApp();
        showToast("已收藏至本地名词与网址词典");
      } catch (err) {
        showToast(String(err));
      }
      break;
    }
    case "bt-gloss-del": {
      ev.stopPropagation();
      const id = actionEl.getAttribute("data-id") || "";
      state.builtinModal.glossaryList = await api.btGlossaryDelete(id);
      renderApp();
      showToast("已删除自定义名词条目");
      break;
    }
    case "bt-cmd-toggle-add": {
      state.builtinModal.cmdAddOpen = !state.builtinModal.cmdAddOpen;
      renderApp();
      break;
    }
    case "bt-cmd-save-new": {
      const title = (document.getElementById("bt-cmd-new-title") as HTMLInputElement | null)?.value ?? "";
      const group = (document.getElementById("bt-cmd-new-group") as HTMLSelectElement | null)?.value ?? "自定义模板";
      const template = (document.getElementById("bt-cmd-new-body") as HTMLTextAreaElement | null)?.value ?? "";
      try {
        state.builtinModal.cmdList = await api.btCmdSave({
          id: "",
          title,
          group,
          description: "用户自定义本地模板",
          template,
          is_custom: true,
        });
        state.builtinModal.cmdAddOpen = false;
        state.builtinModal.cmdGroup = group;
        renderApp();
        showToast("已保存自定义模板");
      } catch (err) {
        showToast(String(err));
      }
      break;
    }
    case "bt-cmd-del": {
      ev.stopPropagation();
      const id = actionEl.getAttribute("data-id") || "";
      state.builtinModal.cmdList = await api.btCmdDelete(id);
      renderApp();
      showToast("已删除自定义模板");
      break;
    }

    // 7. SaveShelf
    case "bt-save-add-custom": {
      const dir = await api.pickScanFolder();
      if (!dir) break;
      const folderName = dir.split(/[\\/]/).filter(Boolean).pop() || "自定义备份目录";
      try {
        state.builtinModal.saveTargets = await api.btSaveAddCustom(folderName, "自定义目录", dir);
        renderApp();
        showToast(`已添加备份目标：${folderName}`);
      } catch (err) {
        showToast(String(err));
      }
      break;
    }
    case "bt-save-snap": {
      const id = actionEl.getAttribute("data-id") || "";
      state.builtinModal.busy = true;
      renderApp();
      try {
        const msg = await api.btSaveCreateSnapshot(id);
        state.builtinModal.saveTargets = await api.btSaveList();
        if (state.builtinModal.saveExpandedId === id) {
          state.builtinModal.saveSnapshots = await api.btSaveListSnapshots(id);
        }
        showToast(msg);
      } catch (err) {
        showToast(String(err));
      } finally {
        state.builtinModal.busy = false;
        renderApp();
      }
      break;
    }
    case "bt-save-toggle-history": {
      const id = actionEl.getAttribute("data-id") || "";
      if (state.builtinModal.saveExpandedId === id) {
        state.builtinModal.saveExpandedId = null;
        renderApp();
      } else {
        state.builtinModal.saveExpandedId = id;
        state.builtinModal.saveSnapshots = await api.btSaveListSnapshots(id);
        renderApp();
      }
      break;
    }
    case "bt-save-restore": {
      const zipPath = actionEl.getAttribute("data-zip") || "";
      const targetDir = actionEl.getAttribute("data-target") || "";
      state.builtinModal.busy = true;
      renderApp();
      try {
        const msg = await api.btSaveRestoreSnapshot(zipPath, targetDir);
        showToast(msg);
      } catch (err) {
        showToast(String(err));
      } finally {
        state.builtinModal.busy = false;
        renderApp();
      }
      break;
    }

    // 8. PathGuard
    case "bt-diag-tab": {
      const tab = actionEl.getAttribute("data-tab") as "path" | "ports" | "hosts";
      state.builtinModal.diagTab = tab;
      renderApp();
      break;
    }
    case "bt-diag-refresh-path": {
      state.builtinModal.pathReport = await api.btDiagPath();
      renderApp();
      showToast("已重新扫描 PATH 环境变量");
      break;
    }
    case "bt-diag-clean-path": {
      try {
        const msg = await api.btDiagCleanUserPath();
        state.builtinModal.pathReport = await api.btDiagPath();
        renderApp();
        showToast(msg);
      } catch (err) {
        showToast(String(err));
      }
      break;
    }
    case "bt-diag-refresh-ports": {
      state.builtinModal.ports = await api.btDiagPorts();
      renderApp();
      showToast(`已刷新：检测到 ${state.builtinModal.ports.length} 个监听端口`);
      break;
    }
    case "bt-diag-kill-pid": {
      const pid = Number(actionEl.getAttribute("data-pid"));
      try {
        const msg = await api.btDiagKillPid(pid);
        state.builtinModal.ports = await api.btDiagPorts();
        renderApp();
        showToast(msg);
      } catch (err) {
        showToast(String(err));
      }
      break;
    }
    case "bt-hosts-reload": {
      try {
        state.builtinModal.hostsContent = await api.btDiagHostsRead();
        renderApp();
        showToast("已读取系统当前 hosts");
      } catch (err) {
        showToast(String(err));
      }
      break;
    }
    case "bt-hosts-load-profile": {
      const id = actionEl.getAttribute("data-id");
      const found = state.builtinModal.hostsProfiles.find((p) => p.id === id);
      if (found) {
        state.builtinModal.hostsContent = found.content;
        renderApp();
      }
      break;
    }
    case "bt-hosts-save-profile": {
      const content = (document.getElementById("bt-hosts-textarea") as HTMLTextAreaElement | null)?.value ?? state.builtinModal.hostsContent;
      state.builtinModal.hostsContent = content;
      const name = `方案_${new Date().toLocaleTimeString("zh-CN", { hour12: false })}`;
      try {
        state.builtinModal.hostsProfiles = await api.btDiagHostsSaveProfile(name, content);
        renderApp();
        showToast(`已保存为本地 Hosts 方案：${name}`);
      } catch (err) {
        showToast(String(err));
      }
      break;
    }
    case "bt-hosts-apply": {
      const content = (document.getElementById("bt-hosts-textarea") as HTMLTextAreaElement | null)?.value ?? state.builtinModal.hostsContent;
      state.builtinModal.hostsContent = content;
      try {
        const msg = await api.btDiagHostsApply(content);
        showToast(msg);
      } catch (err) {
        showToast(String(err));
      }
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
    } else if (state.builtinModal.activeTool) {
      state.builtinModal.activeTool = null;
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

// Live reactive input bindings for built-in offline tools (Diff / RMB / Timestamp / CmdVars / PortFilter)
document.addEventListener("input", (ev) => {
  const el = ev.target as HTMLInputElement | HTMLTextAreaElement | null;
  if (!el) return;
  if (el.id === "bt-diff-left") {
    state.builtinModal.diffLeft = el.value;
    renderApp();
  } else if (el.id === "bt-diff-right") {
    state.builtinModal.diffRight = el.value;
    renderApp();
  } else if (el.id === "bt-rmb-input") {
    state.builtinModal.rmbInput = el.value;
    renderApp();
  } else if (el.id === "bt-ts-input") {
    state.builtinModal.tsInput = el.value;
    renderApp();
  } else if (el.id === "bt-port-filter") {
    state.builtinModal.portFilter = el.value;
    renderApp();
  } else if (el.id === "bt-cmd-search") {
    state.builtinModal.cmdSearch = el.value;
    renderApp();
  } else if (el.id === "bt-gloss-search") {
    state.builtinModal.glossarySearch = el.value;
    renderApp();
  } else if (el.id === "bt-vault-search") {
    state.builtinModal.vaultSearch = el.value;
    renderApp();
  } else if (el.classList.contains("bt-cmd-var-input")) {
    const k = el.getAttribute("data-var-key");
    if (k) {
      state.builtinModal.cmdVars[k] = el.value;
      renderApp();
    }
  }
});

// HTML5 Drag & Drop Reordering for Tool Atlas cards
document.addEventListener("dragstart", (ev) => {
  const card = (ev.target as HTMLElement | null)?.closest("[data-drag-card-id]") as HTMLElement | null;
  if (!card) return;
  const id = card.getAttribute("data-drag-card-id");
  if (!id) return;
  state.draggingCardId = id;
  card.classList.add("is-dragging");
  ev.dataTransfer?.setData("text/plain", id);
});

document.addEventListener("dragover", (ev) => {
  if (!state.draggingCardId) return;
  const card = (ev.target as HTMLElement | null)?.closest("[data-drag-card-id]") as HTMLElement | null;
  if (!card) return;
  const targetId = card.getAttribute("data-drag-card-id");
  if (targetId && targetId !== state.draggingCardId) {
    ev.preventDefault();
    card.classList.add("drag-over");
  }
});

document.addEventListener("dragleave", (ev) => {
  const card = (ev.target as HTMLElement | null)?.closest("[data-drag-card-id]") as HTMLElement | null;
  card?.classList.remove("drag-over");
});

document.addEventListener("drop", (ev) => {
  if (!state.draggingCardId) return;
  const card = (ev.target as HTMLElement | null)?.closest("[data-drag-card-id]") as HTMLElement | null;
  card?.classList.remove("drag-over");
  if (!card) return;
  const targetId = card.getAttribute("data-drag-card-id");
  const sourceId = state.draggingCardId;
  state.draggingCardId = null;
  if (!targetId || targetId === sourceId) return;
  ev.preventDefault();

  // Build complete ID order array, move sourceId before targetId, and persist to config.json
  const currentIds =
    state.config.atlas_custom_order.length > 0
      ? [...state.config.atlas_custom_order]
      : state.atlas.map((a) => a.entry.id);
  for (const a of state.atlas) {
    if (!currentIds.includes(a.entry.id)) currentIds.push(a.entry.id);
  }
  const fromIdx = currentIds.indexOf(sourceId);
  const toIdx = currentIds.indexOf(targetId);
  if (fromIdx !== -1 && toIdx !== -1) {
    currentIds.splice(fromIdx, 1);
    currentIds.splice(toIdx, 0, sourceId);
    state.config = { ...state.config, atlas_custom_order: currentIds };
    state.atlasSortMode = "custom";
    renderApp();
    void api.saveSettings(state.config);
    showToast("已保存图鉴自定义拖拽顺序");
  }
});

document.addEventListener("dragend", () => {
  state.draggingCardId = null;
  document.querySelectorAll(".is-dragging,.drag-over").forEach((el) => {
    el.classList.remove("is-dragging", "drag-over");
  });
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
