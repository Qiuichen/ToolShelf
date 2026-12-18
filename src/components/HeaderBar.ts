import { ICONS, escapeHtml } from "../icons";
import type { ActiveView } from "../types";

export interface HeaderBarProps {
  activeView: ActiveView;
  myToolsCount: number;
  atlasLitCount: number;
  atlasTotalCount: number;
  searchQuery: string;
  isScanning: boolean;
  theme: string;
  exportMenuOpen: boolean;
}

export function renderHeaderBar(props: HeaderBarProps): string {
  const placeholder =
    props.activeView === "my_tools"
      ? "搜索本机工具名、简介、厂商或路径... (Ctrl+F)"
      : "搜索工具名或需求场景，如“C盘清理”、“贴图”、“批量改名”... (Ctrl+F)";

  return `
    <header class="header-bar">
      <div class="brand-title" title="ToolShelf 纯离线小工具整理与图鉴管理器">
        ${ICONS.logo}
        <span>ToolShelf</span>
      </div>

      <div class="view-tabs" role="tablist">
        <button
          class="view-tab-btn ${props.activeView === "my_tools" ? "active" : ""}"
          data-action="switch-view"
          data-view="my_tools"
          role="tab"
        >
          ${ICONS.list}
          <span>我的工具</span>
          <span class="tab-count">${props.myToolsCount}</span>
        </button>
        <button
          class="view-tab-btn ${props.activeView === "atlas" ? "active" : ""}"
          data-action="switch-view"
          data-view="atlas"
          role="tab"
        >
          ${ICONS.atlas}
          <span>小工具图鉴</span>
          <span class="tab-count">${props.atlasLitCount}/${props.atlasTotalCount}</span>
        </button>
      </div>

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
            ? `<button class="search-clear-btn" data-action="clear-search" title="清空搜索 (Esc)">${ICONS.close}</button>`
            : ""
        }
      </div>

      <div class="header-actions">
        <button
          class="btn btn-primary ${props.isScanning ? "spin" : ""}"
          data-action="scan-now"
          ${props.isScanning ? "disabled" : ""}
          title="重新扫描系统注册表与便携工具目录"
        >
          ${ICONS.refresh}
          <span>${props.isScanning ? "扫描中..." : "立即扫描"}</span>
        </button>

        <button
          class="btn"
          data-action="add-single-exe"
          title="手动选择或直接拖入 .exe / .lnk 快捷方式添加工具"
        >
          ${ICONS.plus}
          <span>添加工具</span>
        </button>

        <button class="btn" data-action="open-settings" title="管理便携扫描目录、递归深度与黑名单">
          ${ICONS.settings}
          <span>扫描设置</span>
        </button>

        <button class="btn" data-action="import-dict" title="导入外部离线工具特征字典 (.json)">
          ${ICONS.importDict}
          <span>导入字典</span>
        </button>

        <div class="dropdown-wrap">
          <button class="btn" data-action="toggle-export-menu" title="导出重装系统必备软件清单">
            ${ICONS.exportFile}
            <span>导出清单 ▾</span>
          </button>
          ${
            props.exportMenuOpen
              ? `
            <div class="dropdown-menu">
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
                <span>从 JSON 备份恢复备注/关联...</span>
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
