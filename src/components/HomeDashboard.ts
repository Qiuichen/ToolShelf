import { BUILTIN_TOOLS, getBuiltinToolIcon } from "../builtinTools";
import {
  ICONS,
  escapeHtml,
  getFileKindGlyph,
  getIconStyle,
  renderGlyph,
} from "../icons";
import type {
  AppItem,
  AtlasItem,
  ShelfItem,
  SiteVaultPayload,
  WorkflowDef,
} from "../types";

export interface HomeDashboardProps {
  apps: AppItem[];
  atlas: AtlasItem[];
  focusMode: string;
  shelfItems: ShelfItem[];
  workflows: WorkflowDef[];
  vault: SiteVaultPayload | null;
  dragHovering: boolean;
}

const FOCUS_MODES: Array<{
  id: string;
  icon: "focus_all" | "office" | "gaming" | "dev";
  label: string;
  desc: string;
}> = [
  { id: "all", icon: "focus_all", label: "全部模式", desc: "完整工具台与资产总览" },
  { id: "office", icon: "office", label: "专注办公", desc: "文档 / PDF / 财务模板 / 对比" },
  { id: "gaming", icon: "gaming", label: "游戏娱乐", desc: "N网 / SteamDB / 游戏存档快照" },
  { id: "dev", icon: "dev", label: "开发调试", desc: "GitHub / 端口与 PATH / 哈希加密" },
];

function fmtSize(bytes: number): string {
  if (!bytes) return "";
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
}

function getWfGlyphKey(wfId: string): "bt_pdf" | "bt_image" | "bt_crypto_lock" | "shield" | "zip" | "workflows" {
  switch (wfId) {
    case "wf-invoice-pack":
      return "bt_pdf";
    case "wf-web-img":
      return "bt_image";
    case "wf-secret-lock":
      return "bt_crypto_lock";
    case "wf-release-check":
      return "shield";
    case "wf-quick-zip":
      return "zip";
    default:
      return "workflows";
  }
}

export function renderHomeDashboard(props: HomeDashboardProps): string {
  const visibleApps = props.apps.filter((a) => !a.hidden && !a.is_runtime);
  const litCount = props.atlas.filter((a) => a.is_downloaded).length;
  const totalAtlas = props.atlas.length;
  const pct = totalAtlas > 0 ? Math.round((litCount / totalAtlas) * 100) : 0;
  const cardIcoSize = getIconStyle() === "squircle" ? 24 : 18;

  const focusApps = visibleApps
    .filter((a) => {
      if (props.focusMode === "office") {
        return a.favorite || /文档|办公|PDF|截图|剪贴板|编辑/.test(a.category + a.name);
      }
      if (props.focusMode === "gaming") {
        return a.favorite || /游戏|Steam|影音|下载|加速|Mod/i.test(a.category + a.name);
      }
      if (props.focusMode === "dev") {
        return a.favorite || /开发|调试|进程|网络|安全|终端|Git|Code/i.test(a.category + a.name);
      }
      return a.favorite;
    })
    .slice(0, 6);

  const quickApps = focusApps.length > 0 ? focusApps : visibleApps.slice(0, 6);
  const pinnedWfs = props.workflows.filter((w) => w.pinned).slice(0, 4);
  const vaultSites = props.vault?.sites ?? [];
  const savedCredCount = vaultSites.filter((s) => s.has_credential).length;
  const totpSites =
    props.vault && !props.vault.locked ? vaultSites.filter((s) => s.totp_code) : [];

  const hasImages = props.shelfItems.some((i) => i.file_kind === "image");
  const hasPdfs = props.shelfItems.some((i) => i.file_kind === "pdf");
  const hasExes = props.shelfItems.some((i) => i.file_kind === "executable");
  const fileCount = props.shelfItems.filter((i) => !i.is_dir).length;

  const focusTools = BUILTIN_TOOLS.filter((t) => {
    if (props.focusMode === "office") {
      return ["builtin:cmd_shelf", "builtin:pdf", "builtin:image", "builtin:diff", "builtin:qr_rmb", "builtin:glossary"].includes(t.id);
    }
    if (props.focusMode === "gaming") {
      return ["builtin:site_vault", "builtin:save_shelf", "builtin:file_tidy", "builtin:crypto_lock"].includes(t.id);
    }
    if (props.focusMode === "dev") {
      return ["builtin:cmd_shelf", "builtin:site_vault", "builtin:path_guard", "builtin:crypto_lock", "builtin:diff"].includes(t.id);
    }
    return ["builtin:cmd_shelf", "builtin:site_vault", "builtin:glossary", "builtin:crypto_lock", "builtin:pdf", "builtin:image"].includes(t.id);
  });

  return `
    <div class="home-dashboard" data-scroll-preserve="home">
      <!-- Top Focus Mode Switcher -->
      <section class="home-focus-bar">
        <div class="home-greeting">
          <h1>ToolShelf 工作台</h1>
          <p>纯离线 · 本地加密 · 随叫随到的桌面效率中枢</p>
        </div>
        <div class="focus-segmented">
          ${FOCUS_MODES.map(
            (m) => `
            <button
              class="focus-seg-btn ${props.focusMode === m.id ? "active" : ""}"
              data-action="set-focus-mode"
              data-mode="${m.id}"
              title="${escapeHtml(m.desc)}"
            >
              ${renderGlyph(m.icon, 15, "precision")}
              <span>${m.label}</span>
            </button>
          `
          ).join("")}
        </div>
      </section>

      <!-- Hero: Dynamic Drop Island (灵动暂存岛) -->
      <section class="dynamic-island-card ${props.dragHovering ? "island-drag-over" : ""}" id="dynamic-island-zone">
        <div class="island-header">
          <div class="island-title-wrap">
            ${renderGlyph("island", getIconStyle() === "squircle" ? 30 : 22)}
            <div>
              <div class="island-title">灵动暂存岛 (Drop Island)</div>
              <div class="island-sub">
                ${
                  props.shelfItems.length === 0
                    ? "拖入任意文件或文件夹暂存：跨目录收集、批量复制/移动、打包 ZIP，或直接送入快捷指令"
                    : `已暂存 <strong>${props.shelfItems.length}</strong> 项 — 可随时复制/移动到任意目标目录，或一键触发智能动作`
                }
              </div>
            </div>
          </div>
          <div class="island-header-actions">
            <button class="btn btn-primary" data-action="shelf-add-files">${ICONS.plus}<span>选文件暂存</span></button>
            ${
              props.shelfItems.length > 0
                ? `<button class="btn" data-action="shelf-clear" title="仅清空暂存架，绝不删除原文件">清空暂存</button>`
                : ""
            }
          </div>
        </div>

        ${
          props.shelfItems.length > 0
            ? `
          <div class="island-chips">
            ${props.shelfItems
              .map(
                (item) => `
              <div class="island-chip ${item.exists ? "" : "chip-missing"}" title="${escapeHtml(item.path)}">
                <span class="chip-icon">${renderGlyph(getFileKindGlyph(item.file_kind), 16, getIconStyle() === "squircle" ? "squircle" : "precision")}</span>
                <span class="chip-name" data-action="open-local-path" data-path="${escapeHtml(item.path)}">${escapeHtml(item.name)}</span>
                ${item.size_bytes ? `<span class="chip-size">${fmtSize(item.size_bytes)}</span>` : ""}
                <button class="chip-btn" data-action="reveal-local-path" data-path="${escapeHtml(item.path)}" title="打开所在文件夹">${ICONS.folder}</button>
                <button class="chip-btn chip-del" data-action="shelf-remove" data-id="${escapeHtml(item.id)}" title="移出暂存岛">${ICONS.close}</button>
              </div>
            `
              )
              .join("")}
          </div>

          <div class="island-actions-bar">
            <button class="btn" data-action="shelf-copy-to" title="将暂存岛内的文件批量复制到目标文件夹">${renderGlyph("copy", 14, "precision")}<span>复制到文件夹…</span></button>
            <button class="btn" data-action="shelf-move-to" title="将暂存岛内的文件批量移动到目标文件夹">${renderGlyph("move", 14, "precision")}<span>移动到文件夹…</span></button>
            <button class="btn" data-action="shelf-zip" title="把暂存的所有文件打包成一个 ZIP">${renderGlyph("zip", 14, "precision")}<span>打包为 ZIP…</span></button>
            ${
              fileCount > 0
                ? `<button class="btn" data-action="shelf-hash-all">${renderGlyph("shield", 14, "precision")}<span>秒算 SHA-256</span></button>`
                : ""
            }
            ${
              hasImages
                ? `<button class="btn btn-accent-soft" data-action="shelf-send-wf" data-wf="wf-web-img">${renderGlyph("bt_image", 14, "precision")}<span>图片瘦身流水线</span></button>`
                : ""
            }
            ${
              hasPdfs
                ? `<button class="btn btn-accent-soft" data-action="shelf-send-wf" data-wf="wf-invoice-pack">${renderGlyph("bt_pdf", 14, "precision")}<span>报销单/PDF整理</span></button>`
                : ""
            }
            ${
              hasExes
                ? `<button class="btn btn-accent-soft" data-action="shelf-import-exes">${ICONS.plus}<span>将程序加入我的工具</span></button>`
                : ""
            }
            <button class="btn" data-action="switch-view" data-view="workflows">${renderGlyph("workflows", 14, "precision")}<span>送入快捷指令 →</span></button>
          </div>
        `
            : `
          <div class="island-empty-drop">
            <span>将文件从资源管理器直接拖进窗口任意位置，即可自动暂存到灵动岛（支持多目录分批收集）</span>
          </div>
        `
        }
      </section>

      <!-- Apple Bento Grid -->
      <section class="bento-grid">
        <!-- Bento 1: Pinned Shortcuts / Workflows -->
        <div class="bento-card bento-span-2">
          <div class="bento-card-head">
            <h3 class="bento-h3">${renderGlyph("workflows", cardIcoSize)}<span>置顶快捷指令</span></h3>
            <button class="link-btn" data-action="switch-view" data-view="workflows">管理全部 (${props.workflows.length}) →</button>
          </div>
          <div class="bento-wf-grid">
            ${pinnedWfs
              .map(
                (wf) => `
              <button class="bento-wf-tile" data-action="home-run-wf" data-id="${escapeHtml(wf.id)}" title="${escapeHtml(wf.description)}">
                <span class="wf-tile-icon">${renderGlyph(getWfGlyphKey(wf.id), getIconStyle() === "squircle" ? 28 : 20)}</span>
                <span class="wf-tile-name">${escapeHtml(wf.name)}</span>
                <span class="wf-tile-meta">${wf.steps.length} 步自动化 · ${props.shelfItems.length > 0 ? "用暂存岛文件运行" : "选文件运行"}</span>
              </button>
            `
              )
              .join("")}
          </div>
        </div>

        <!-- Bento 2: Vault & Live 2FA -->
        <div class="bento-card">
          <div class="bento-card-head">
            <h3 class="bento-h3">${renderGlyph("bt_site_vault", cardIcoSize)}<span>网站密码箱 & 2FA</span></h3>
            <button class="link-btn" data-action="open-builtin" data-id="builtin:site_vault">打开 →</button>
          </div>
          <div class="bento-vault-body">
            ${
              props.vault?.locked
                ? `<div class="bento-vault-locked">
                    <span class="inline-ico-text">${renderGlyph("lock", 14, "precision")}<span>密码箱已由主密码锁定（已存 ${savedCredCount} 个账号）</span></span>
                    <button class="btn btn-primary" data-action="open-builtin" data-id="builtin:site_vault">输入主密码解锁</button>
                  </div>`
                : totpSites.length > 0
                  ? `<div class="totp-mini-list">
                      ${totpSites
                        .slice(0, 3)
                        .map(
                          (s) => `
                        <div class="totp-mini-row">
                          <span class="totp-mini-site">${escapeHtml(s.name)}</span>
                          <button class="totp-code-pill" data-action="copy-secret" data-val="${escapeHtml(s.totp_code)}" title="点击复制 2FA 验证码（30秒后自动清空剪贴板）">
                            <span>${escapeHtml(s.totp_code.slice(0, 3))} ${escapeHtml(s.totp_code.slice(3))}</span>
                            <small>${s.totp_remaining}s</small>
                          </button>
                        </div>
                      `
                        )
                        .join("")}
                    </div>`
                  : `<div class="bento-stat-row">
                      <div class="bento-big-num">${savedCredCount}</div>
                      <div class="bento-stat-desc">已加密托管账号（AES-256-GCM）<br/>支持离线 2FA 动态令牌与 .tsvault 迁移</div>
                    </div>`
            }
          </div>
        </div>

        <!-- Bento 3: Machine DNA & Atlas Progress -->
        <div class="bento-card">
          <div class="bento-card-head">
            <h3 class="bento-h3">${renderGlyph("dna", cardIcoSize)}<span>电脑基因 & 图鉴</span></h3>
            <button class="link-btn" data-action="switch-view" data-view="dna_plugins">数字行李箱 →</button>
          </div>
          <div class="bento-dna-stats">
            <div><span class="bento-big-num">${visibleApps.length}</span><small>本机工具</small></div>
            <div><span class="bento-big-num" style="color:var(--accent-blue)">${litCount}</span><small>已点亮图鉴 (${pct}%)</small></div>
          </div>
          <div class="progress-track" style="margin:10px 0 12px;">
            <div class="progress-fill" style="width:${pct}%"></div>
          </div>
          <div style="display:flex;gap:8px;">
            <button class="btn" style="flex:1" data-action="switch-view" data-view="dna_plugins">${renderGlyph("dna", 14, "precision")}<span>打包行李箱</span></button>
            <button class="btn" style="flex:1" data-action="switch-view" data-view="search">${ICONS.search}<span>本地秒搜</span></button>
          </div>
        </div>

        <!-- Bento 4: Quick Builtin Tools for Current Focus Mode -->
        <div class="bento-card bento-span-2">
          <div class="bento-card-head">
            <h3 class="bento-h3">${renderGlyph("studio", cardIcoSize)}<span>场景精选内置工具</span></h3>
            <button class="link-btn" data-action="switch-view" data-view="studio">全部 ${BUILTIN_TOOLS.length} 个 →</button>
          </div>
          <div class="bento-tools-row">
            ${focusTools
              .map(
                (t) => `
              <button class="bento-tool-pill" data-action="open-builtin" data-id="${t.id}" title="${escapeHtml(t.summary)}">
                <span class="bento-tool-ico">${getBuiltinToolIcon(t.id, getIconStyle() === "squircle" ? 22 : 16)}</span>
                <span>${escapeHtml(t.shortName)}</span>
              </button>
            `
              )
              .join("")}
          </div>
        </div>

        <!-- Bento 5: Quick Launch Local Apps -->
        <div class="bento-card bento-span-2">
          <div class="bento-card-head">
            <h3 class="bento-h3">${renderGlyph("rocket", cardIcoSize)}<span>常用软件一键启动</span></h3>
            <button class="link-btn" data-action="switch-view" data-view="my_tools">查看全部 (${visibleApps.length}) →</button>
          </div>
          <div class="bento-apps-row">
            ${
              quickApps.length === 0
                ? `<div style="color:var(--text-muted);font-size:13px;">点击右上角「扫描」或「添加」即可收录本机常用软件</div>`
                : quickApps
                    .map(
                      (app) => `
                  <button class="bento-app-tile" data-action="launch-app" data-id="${escapeHtml(app.id)}" title="启动 ${escapeHtml(app.name)}">
                    ${
                      app.icon_data_url
                        ? `<img class="bento-app-ico" src="${app.icon_data_url}" alt=""/>`
                        : `<span class="bento-app-ico-fallback">${escapeHtml(app.name.slice(0, 1).toUpperCase())}</span>`
                    }
                    <span class="bento-app-name">${escapeHtml(app.name)}</span>
                  </button>
                `
                    )
                    .join("")
            }
          </div>
        </div>
      </section>
    </div>
  `;
}
