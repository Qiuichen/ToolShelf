import { ICONS, escapeHtml, getIconStyle, renderAppLogo, renderGlyph } from "../icons";
import type { ActiveView } from "../types";

export interface HeaderBarProps {
  activeView: ActiveView;
  myToolsCount: number;
  atlasLitCount: number;
  atlasTotalCount: number;
  shelfCount: number;
  focusMode: string;
  searchQuery: string;
  isScanning: boolean;
  theme: string;
  exportMenuOpen: boolean;
}

const FOCUS_META: Record<string, { icon: "focus_all" | "office" | "gaming" | "dev"; label: string }> = {
  all: { icon: "focus_all", label: "全部模式" },
  office: { icon: "office", label: "专注办公" },
  gaming: { icon: "gaming", label: "游戏娱乐" },
  dev: { icon: "dev", label: "开发调试" },
};

export function renderHeaderBar(props: HeaderBarProps): string {
  const showInlineFilter = props.activeView === "my_tools" || props.activeView === "atlas";
  const placeholder =
    props.activeView === "my_tools"
      ? "筛选本机工具名、简介、厂商或路径... (Ctrl+F)"
      : "筛选图鉴工具名或需求场景... (Ctrl+F)";
  const fm = FOCUS_META[props.focusMode] || FOCUS_META.all;
  const iconStyle = getIconStyle();

  return `
    <header class="header-bar">
      <div class="brand-title" data-action="switch-view" data-view="home" style="cursor:pointer" title="返回 ToolShelf 主页工作台">
        ${renderAppLogo(24)}
        <span>ToolShelf</span>
        <span class="brand-ver-pill">3.1</span>
      </div>

      ${
        showInlineFilter
          ? `
        <div class="search-box">
          <span class="search-icon">${ICONS.search}</span>
          <input
            id="global-search-input"
            class="search-input"
            type="text"
            value="${escapeHtml(props.searchQuery)}"
            placeholder="${escapeHtml(placeholder)}"
            autocomplete="off"
            spellcheck="false"
          />
          ${
            props.searchQuery
              ? `<button class="search-clear-btn" data-action="clear-search" title="清空筛选 (Esc)">${ICONS.close}</button>`
              : ""
          }
        </div>
      `
          : `
        <button class="spotlight-pill-btn" data-action="open-spotlight" title="随时按 Ctrl+K 呼出全局 Spotlight 搜索">
          <span class="search-icon">${ICONS.search}</span>
          <span class="spotlight-pill-text">Spotlight 全局秒搜软件、密码、2FA、模板与指令…</span>
          <kbd class="kbd-hint">Ctrl+K</kbd>
        </button>
      `
      }

      <div class="header-actions">
        ${
          showInlineFilter
            ? `<button class="btn" data-action="open-spotlight" title="呼出全局 Spotlight (Ctrl+K)">${ICONS.search}<span>秒搜</span></button>`
            : ""
        }
        <button
          class="btn focus-pill-btn ${props.focusMode !== "all" ? "focus-active" : ""}"
          data-action="cycle-focus-mode"
          title="点击切换工作区场景模式（办公 / 游戏 / 开发 / 全部）"
        >
          ${renderGlyph(fm.icon, 15, "precision")}
          <span>${fm.label}</span>
        </button>

        <button
          class="btn btn-icon-only icon-style-btn ${iconStyle === "squircle" ? "is-squircle" : ""}"
          data-action="toggle-icon-style"
          title="${
            iconStyle === "precision"
              ? "当前图标风格：极细精密线条 (C) — 点击切换为 Apple 彩釉徽章 (A)"
              : "当前图标风格：Apple 彩釉徽章 (A) — 点击切换为极细精密线条 (C)"
          }"
        >
          ${renderGlyph("palette", 15, "precision")}
        </button>

        <button
          class="btn btn-primary ${props.isScanning ? "spin" : ""}"
          data-action="scan-now"
          ${props.isScanning ? "disabled" : ""}
          title="重新扫描系统已装软件与绿色便携目录"
        >
          ${ICONS.refresh}
          <span>${props.isScanning ? "扫描中…" : "扫描"}</span>
        </button>

        <button
          class="btn"
          data-action="add-single-exe"
          title="手动选择或直接拖入 .exe / .lnk 快捷方式添加工具"
        >
          ${ICONS.plus}
          <span>添加</span>
        </button>

        <div class="dropdown-wrap">
          <button class="btn" data-action="toggle-export-menu" title="导入字典、导出清单与设置">
            ${ICONS.exportFile}
            <span>更多 ▾</span>
          </button>
          ${
            props.exportMenuOpen
              ? `
            <div class="dropdown-menu">
              <button class="dropdown-item" data-action="toggle-icon-style">
                <span>切换图标风格：${iconStyle === "precision" ? "Apple 彩釉徽章 (A)" : "极细精密线条 (C)"}</span>
                <small style="color:var(--text-muted)">当前 ${iconStyle === "precision" ? "C" : "A"}</small>
              </button>
              <button class="dropdown-item" data-action="open-settings">
                <span>扫描、图标与托盘设置…</span>
              </button>
              <button class="dropdown-item" data-action="import-dict">
                <span>导入外部离线字典 (.json)</span>
              </button>
              <div class="dropdown-divider"></div>
              <button class="dropdown-item" data-action="export-format" data-format="md">
                <span>导出 Markdown 表格 (.md)</span>
                <small style="color:var(--text-muted)">按分类</small>
              </button>
              <button class="dropdown-item" data-action="export-format" data-format="csv">
                <span>导出 Excel 表格 (.csv)</span>
                <small style="color:var(--text-muted)">UTF-8 BOM</small>
              </button>
              <button class="dropdown-item" data-action="export-format" data-format="json">
                <span>导出完整资产备份 (.json)</span>
                <small style="color:var(--text-muted)">含备注</small>
              </button>
              <div class="dropdown-divider"></div>
              <button class="dropdown-item" data-action="restore-backup">
                <span>从 JSON 备份恢复备注/关联…</span>
              </button>
            </div>
          `
              : ""
          }
        </div>

        <button
          class="btn btn-icon-only"
          data-action="toggle-theme"
          title="${props.theme === "dark" ? "切换至浅色模式" : "切换至深色模式"}"
        >
          ${props.theme === "dark" ? ICONS.sun : ICONS.moon}
        </button>
      </div>
    </header>
  `;
}
