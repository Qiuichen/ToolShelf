import { ICONS, escapeHtml, getCategorySvg, highlightText } from "../icons";
import type { AppItem, SourceFilter } from "../types";

export interface ContextMenuState {
  x: number;
  y: number;
  appId: string;
}

export interface ToolListProps {
  apps: AppItem[];
  hideRuntimes: boolean;
  sourceFilter: SourceFilter;
  selectedCategory: string;
  searchQuery: string;
  selectedAppId: string | null;
  contextMenu: ContextMenuState | null;
  floodSummary: string | null;
}

export function filterMyApps(props: {
  apps: AppItem[];
  hideRuntimes: boolean;
  sourceFilter: SourceFilter;
  selectedCategory: string;
  searchQuery: string;
}): AppItem[] {
  const q = props.searchQuery.trim().toLowerCase();

  return props.apps.filter((app) => {
    if (props.hideRuntimes && app.is_runtime) return false;

    if (props.sourceFilter === "hidden") {
      if (!app.hidden) return false;
    } else {
      if (app.hidden) return false;
      if (props.sourceFilter === "installed" && app.source !== "installed") return false;
      if (props.sourceFilter === "portable" && app.source !== "portable") return false;
      if (props.sourceFilter === "favorites" && !app.favorite) return false;
    }

    if (props.selectedCategory !== "all" && app.category !== props.selectedCategory) {
      return false;
    }

    if (!q) return true;
    const hay = [
      app.name,
      app.summary,
      app.publisher,
      app.category,
      app.version,
      app.exe_path ?? "",
      app.install_location ?? "",
      app.user_overrides.notes ?? "",
    ]
      .join(" ")
      .toLowerCase();

    return hay.includes(q);
  });
}

function hasAnyOverride(app: AppItem): boolean {
  const o = app.user_overrides;
  return Boolean(
    o.name ||
      o.category ||
      o.summary ||
      o.homepage ||
      o.download_url ||
      o.launch_args ||
      o.notes ||
      app.user_matched_dict_id
  );
}

export function renderToolList(props: ToolListProps): string {
  const filtered = filterMyApps({
    apps: props.apps,
    hideRuntimes: props.hideRuntimes,
    sourceFilter: props.sourceFilter,
    selectedCategory: props.selectedCategory,
    searchQuery: props.searchQuery,
  });

  const q = props.searchQuery.trim();

  return `
    <div class="list-toolbar">
      <div>
        当前显示 <strong>${filtered.length}</strong> 款工具
        ${
          props.selectedCategory !== "all"
            ? ` · 分类：<strong>${escapeHtml(props.selectedCategory)}</strong>`
            : ""
        }
        ${
          props.floodSummary
            ? `<span style="margin-left:10px;color:var(--warning);">(${escapeHtml(
                props.floodSummary
              )})</span>`
            : ""
        }
      </div>
      <div style="color:var(--text-muted)">
        提示：双击条目直接启动 · 右键呼出管理员运行菜单 · 支持直接拖入 .exe / .lnk
      </div>
    </div>

    <div class="table-scroll">
      ${
        filtered.length === 0
          ? `
        <div class="empty-state">
          <h3>没有匹配的工具条目</h3>
          <p style="margin-bottom:14px;">
            ${
              props.sourceFilter === "portable" && !q
                ? "尚未扫描到绿色便携小工具，点击上方「扫描设置」添加您的绿色软件文件夹（如 D:\\Tools），或直接将 .exe / .lnk 拖入窗口。"
                : "可尝试更换搜索词、切换左侧筛选条件，或前往「小工具图鉴」按需求发现好用工具。"
            }
          </p>
          <div style="display:inline-flex;gap:8px;">
            <button class="btn btn-primary" data-action="open-settings">配置便携扫描目录</button>
            <button class="btn" data-action="switch-view" data-view="atlas">浏览小工具图鉴</button>
          </div>
        </div>
      `
          : `
        <table class="tool-table">
          <thead>
            <tr>
              <th class="col-name">软件名称与简介</th>
              <th class="col-source">来源与分类</th>
              <th class="col-ver">版本号</th>
              <th class="col-date">本地更新</th>
              <th class="col-site">官网/下载</th>
              <th class="col-actions">快捷操作</th>
            </tr>
          </thead>
          <tbody>
            ${filtered
              .map((app) => renderToolRow(app, q, props.selectedAppId === app.id))
              .join("")}
          </tbody>
        </table>
      `
      }
    </div>

    ${props.contextMenu ? renderContextMenu(props.contextMenu, props.apps) : ""}
  `;
}

function renderToolRow(app: AppItem, query: string, isSelected: boolean): string {
  const bestUrl = app.download_url || app.homepage;
  const edited = hasAnyOverride(app);
  const subText = app.user_overrides.notes
    ? `备注：${app.user_overrides.notes}`
    : app.summary;

  return `
    <tr
      class="tool-row ${isSelected ? "selected" : ""}"
      data-row-app-id="${escapeHtml(app.id)}"
    >
      <td class="col-name">
        <div class="app-cell">
          <div class="app-icon-box">
            ${
              app.icon_data_url
                ? `<img src="${app.icon_data_url}" alt="" />`
                : getCategorySvg(app.category)
            }
          </div>
          <div class="app-title-wrap">
            <div class="app-title-line">
              <span class="app-title-text" title="${escapeHtml(app.name)}">${highlightText(
    app.name,
    query
  )}</span>
              ${
                app.matched_dict_id
                  ? `<span class="pill pill-atlas-linked" title="已联动点亮小工具图鉴">图鉴</span>`
                  : ""
              }
              ${
                edited
                  ? `<span class="pill pill-edited" title="用户手动编辑字段受扫描保护">已保护</span>`
                  : ""
              }
            </div>
            <div class="app-sub-line" title="${escapeHtml(
              app.exe_path ?? app.install_location ?? subText
            )}">
              ${highlightText(subText, query)}
            </div>
          </div>
        </div>
      </td>

      <td class="col-source">
        <div style="display:flex;flex-direction:column;align-items:flex-start;gap:3px;">
          <div>
            ${
              app.source === "installed"
                ? `<span class="pill pill-installed">已安装</span>`
                : `<span class="pill pill-portable">绿色便携</span>`
            }
            ${
              !app.exe_path
                ? `<span class="pill pill-unbound" title="未自动定位主程序，点击右侧可手动指定 .exe">未绑exe</span>`
                : ""
            }
          </div>
          <span style="font-size:11px;color:var(--text-muted)">${escapeHtml(
            app.category
          )}</span>
        </div>
      </td>

      <td class="col-ver" title="版本号: ${escapeHtml(app.version)}${
    app.pe_build_time ? ` | PE编译时间: ${escapeHtml(app.pe_build_time)}` : ""
  }">
        <span style="font-family:Consolas,monospace;font-size:12px;">${escapeHtml(
          app.version
        )}</span>
      </td>

      <td class="col-date" style="color:var(--text-secondary);font-size:12px;">
        ${escapeHtml(app.local_modified_time ?? "-")}
      </td>

      <td class="col-site">
        ${
          bestUrl
            ? `<button
                class="btn btn-sm"
                data-action="open-url"
                data-url="${escapeHtml(app.homepage || bestUrl)}"
                title="在系统默认浏览器中打开: ${escapeHtml(app.homepage || bestUrl)}"
              >${ICONS.globe}<span>官网</span></button>`
            : `<span style="color:var(--text-muted)">-</span>`
        }
      </td>

      <td class="col-actions">
        <div class="row-actions">
          <button
            class="icon-act-btn ${app.favorite ? "star-on" : ""}"
            data-action="toggle-fav"
            data-app-id="${escapeHtml(app.id)}"
            title="${app.favorite ? "取消收藏" : "星标收藏"}"
          >
            ${app.favorite ? ICONS.starFilled : ICONS.star}
          </button>

          ${
            app.exe_path
              ? `<button
                  class="icon-act-btn primary-launch"
                  data-action="launch-app"
                  data-app-id="${escapeHtml(app.id)}"
                  title="启动 ${escapeHtml(app.name)}（右键可以管理员身份运行）"
                >${ICONS.play}</button>`
              : `<button
                  class="icon-act-btn"
                  data-action="bind-app-exe"
                  data-app-id="${escapeHtml(app.id)}"
                  title="手动指定主程序 .exe"
                  style="color:var(--warning)"
                >${ICONS.link}</button>`
          }

          <button
            class="icon-act-btn"
            data-action="open-folder"
            data-app-id="${escapeHtml(app.id)}"
            title="在资源管理器中高亮定位所在目录"
          >
            ${ICONS.folder}
          </button>

          ${
            bestUrl
              ? `<button
                  class="icon-act-btn"
                  data-action="copy-url"
                  data-url="${escapeHtml(bestUrl)}"
                  title="复制官网/下载地址: ${escapeHtml(bestUrl)}"
                >${ICONS.copy}</button>`
              : ""
          }

          <button
            class="icon-act-btn"
            data-action="inspect-app"
            data-app-id="${escapeHtml(app.id)}"
            title="查看 PE 详情、配置启动参数与备注"
          >
            ${ICONS.edit}
          </button>

          ${
            app.hidden
              ? `<button
                  class="btn btn-sm"
                  data-action="unhide-app"
                  data-app-id="${escapeHtml(app.id)}"
                  title="恢复显示在列表中"
                >恢复</button>`
              : `<button
                  class="icon-act-btn"
                  data-action="open-uninstall"
                  data-app-id="${escapeHtml(app.id)}"
                  title="${
                    app.source === "installed"
                      ? "调用官方卸载程序"
                      : "安全移除（移入回收站或隐藏）"
                  }"
                >${ICONS.trash}</button>`
          }
        </div>
      </td>
    </tr>
  `;
}

function renderContextMenu(ctx: ContextMenuState, apps: AppItem[]): string {
  const app = apps.find((a) => a.id === ctx.appId);
  if (!app) return "";

  const left = Math.min(ctx.x, window.innerWidth - 220);
  const top = Math.min(ctx.y, window.innerHeight - 280);
  const bestUrl = app.download_url || app.homepage;

  return `
    <div class="ctx-menu" style="left:${left}px;top:${top}px;">
      ${
        app.exe_path
          ? `
        <button class="dropdown-item" data-action="launch-app" data-app-id="${escapeHtml(
          app.id
        )}">
          <span>启动软件</span>
          ${ICONS.play}
        </button>
        <button class="dropdown-item" data-action="launch-admin" data-app-id="${escapeHtml(
          app.id
        )}">
          <span>以管理员身份运行 (UAC)</span>
          ${ICONS.shield}
        </button>
      `
          : ""
      }
      <button class="dropdown-item" data-action="bind-app-exe" data-app-id="${escapeHtml(
        app.id
      )}">
        <span>${app.exe_path ? "更换绑定主程序 (.exe)..." : "手动指定主程序 (.exe)..."}</span>
        ${ICONS.link}
      </button>
      <button class="dropdown-item" data-action="open-folder" data-app-id="${escapeHtml(
        app.id
      )}">
        <span>高亮打开文件所在目录</span>
        ${ICONS.folder}
      </button>
      <div class="dropdown-divider"></div>
      ${
        bestUrl
          ? `
        <button class="dropdown-item" data-action="copy-url" data-url="${escapeHtml(bestUrl)}">
          <span>复制下载地址</span>
          ${ICONS.copy}
        </button>
        <button class="dropdown-item" data-action="open-url" data-url="${escapeHtml(
          app.homepage || bestUrl
        )}">
          <span>在浏览器中打开官网</span>
          ${ICONS.globe}
        </button>
        <div class="dropdown-divider"></div>
      `
          : ""
      }
      <button class="dropdown-item" data-action="toggle-fav" data-app-id="${escapeHtml(
        app.id
      )}">
        <span>${app.favorite ? "取消星标收藏" : "加入星标收藏"}</span>
        ${app.favorite ? ICONS.starFilled : ICONS.star}
      </button>
      <button class="dropdown-item" data-action="inspect-app" data-app-id="${escapeHtml(
        app.id
      )}">
        <span>编辑元数据与启动参数</span>
        ${ICONS.edit}
      </button>
      <button
        class="dropdown-item"
        style="color:var(--danger)"
        data-action="open-uninstall"
        data-app-id="${escapeHtml(app.id)}"
      >
        <span>${app.source === "installed" ? "调用官方卸载程序..." : "安全移除 / 回收站..."}</span>
        ${ICONS.trash}
      </button>
    </div>
  `;
}
