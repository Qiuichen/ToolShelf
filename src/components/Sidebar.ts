import { BUILTIN_CATEGORIES, BUILTIN_TOOLS } from "../builtinTools";
import { escapeHtml, getCategorySvg, getIconStyle, renderGlyph } from "../icons";
import type {
  ActiveView,
  AppItem,
  AtlasItem,
  AtlasStatusFilter,
  SourceFilter,
  StorageInfo,
} from "../types";

export interface SidebarProps {
  activeView: ActiveView;
  apps: AppItem[];
  hideRuntimes: boolean;
  sourceFilter: SourceFilter;
  selectedMyCategory: string;
  atlas: AtlasItem[];
  atlasStatusFilter: AtlasStatusFilter;
  selectedAtlasCategory: string;
  categories: string[];
  storage: StorageInfo;
  shelfCount: number;
  workflowsCount: number;
  pluginsCount: number;
}

export function renderSidebar(props: SidebarProps): string {
  const nonRuntimeApps = props.apps.filter(
    (a) => !(props.hideRuntimes && a.is_runtime)
  );
  const visibleApps = nonRuntimeApps.filter((a) => !a.hidden);
  const atlasLit = props.atlas.filter((x) => x.is_downloaded).length;
  const atlasTotal = props.atlas.length;
  const icoSize = getIconStyle() === "squircle" ? 20 : 17;

  const primaryNav = `
    <div class="sidebar-group-title">工作台</div>
    <button class="nav-item ${props.activeView === "home" ? "active" : ""}" data-action="switch-view" data-view="home">
      <span class="nav-label">${renderGlyph("home", icoSize)}<span>主页工作台</span></span>
      ${props.shelfCount > 0 ? `<span class="nav-badge has-lit" title="灵动暂存岛文件数">${renderGlyph("island", 13, "precision")} ${props.shelfCount}</span>` : ""}
    </button>
    <button class="nav-item ${props.activeView === "my_tools" ? "active" : ""}" data-action="switch-view" data-view="my_tools">
      <span class="nav-label">${renderGlyph("tools", icoSize)}<span>我的工具</span></span>
      <span class="nav-badge">${visibleApps.length}</span>
    </button>
    <button class="nav-item ${props.activeView === "atlas" ? "active" : ""}" data-action="switch-view" data-view="atlas">
      <span class="nav-label">${renderGlyph("atlas", icoSize)}<span>小工具图鉴</span></span>
      <span class="nav-badge">${atlasLit}/${atlasTotal}</span>
    </button>

    <div class="sidebar-group-title" style="margin-top:8px;">效率与生态</div>
    <button class="nav-item ${props.activeView === "workflows" ? "active" : ""}" data-action="switch-view" data-view="workflows">
      <span class="nav-label">${renderGlyph("workflows", icoSize)}<span>快捷指令</span></span>
      <span class="nav-badge">${props.workflowsCount}</span>
    </button>
    <button class="nav-item ${props.activeView === "studio" ? "active" : ""}" data-action="switch-view" data-view="studio">
      <span class="nav-label">${renderGlyph("studio", icoSize)}<span>内置工坊</span></span>
      <span class="nav-badge">${BUILTIN_TOOLS.length}</span>
    </button>
    <button class="nav-item ${props.activeView === "search" ? "active" : ""}" data-action="switch-view" data-view="search">
      <span class="nav-label">${renderGlyph("search", icoSize)}<span>本地秒搜</span></span>
    </button>
    <button class="nav-item ${props.activeView === "dna_plugins" ? "active" : ""}" data-action="switch-view" data-view="dna_plugins">
      <span class="nav-label">${renderGlyph("dna", icoSize)}<span>行李箱 & 插件</span></span>
      ${props.pluginsCount > 0 ? `<span class="nav-badge">${props.pluginsCount}</span>` : ""}
    </button>
  `;

  let subSection = "";
  if (props.activeView === "my_tools") {
    subSection = renderMyToolsSubFilters(props, nonRuntimeApps, visibleApps);
  } else if (props.activeView === "atlas") {
    subSection = renderAtlasSubFilters(props);
  }

  return `
    <aside class="sidebar">
      ${primaryNav}
      ${subSection ? `<div class="sidebar-divider"></div>${subSection}` : ""}
      ${renderSidebarFooter(props.storage)}
    </aside>
  `;
}

function renderMyToolsSubFilters(
  props: SidebarProps,
  nonRuntimeApps: AppItem[],
  visibleApps: AppItem[]
): string {
  const installedCount = visibleApps.filter((a) => a.source === "installed").length;
  const portableCount = visibleApps.filter((a) => a.source === "portable").length;
  const favCount = visibleApps.filter((a) => a.favorite).length;
  const hiddenCount = nonRuntimeApps.filter((a) => a.hidden).length;

  const catCounts = new Map<string, number>();
  for (const app of visibleApps) {
    catCounts.set(app.category, (catCounts.get(app.category) ?? 0) + 1);
  }

  const orderedCats: string[] = [];
  for (const c of props.categories) {
    if ((catCounts.get(c) ?? 0) > 0) orderedCats.push(c);
  }
  for (const c of catCounts.keys()) {
    if (!orderedCats.includes(c)) orderedCats.push(c);
  }

  const sourceItems: Array<{ key: SourceFilter; label: string; count: number }> = [
    { key: "all", label: "全部工具", count: visibleApps.length },
    { key: "installed", label: "已安装软件", count: installedCount },
    { key: "portable", label: "绿色便携工具", count: portableCount },
    { key: "favorites", label: "已收藏", count: favCount },
    { key: "hidden", label: "已隐藏", count: hiddenCount },
  ];

  return `
    <div class="sidebar-group-title">来源与状态</div>
    ${sourceItems
      .map(
        (item) => `
      <button
        class="nav-item ${
          props.sourceFilter === item.key && props.selectedMyCategory === "all"
            ? "active"
            : ""
        }"
        data-action="filter-my-source"
        data-source="${item.key}"
      >
        <span class="nav-label">${escapeHtml(item.label)}</span>
        <span class="nav-badge">${item.count}</span>
      </button>
    `
      )
      .join("")}

    <div class="sidebar-group-title" style="margin-top:8px;">本机分类</div>
    <button
      class="nav-item ${props.selectedMyCategory === "all" ? "active" : ""}"
      data-action="filter-my-category"
      data-category="all"
    >
      <span class="nav-label">全部分类</span>
      <span class="nav-badge">${visibleApps.length}</span>
    </button>
    ${orderedCats
      .map((cat) => {
        const cnt = catCounts.get(cat) ?? 0;
        return `
        <button
          class="nav-item ${props.selectedMyCategory === cat ? "active" : ""}"
          data-action="filter-my-category"
          data-category="${escapeHtml(cat)}"
        >
          <span class="nav-label">${getCategorySvg(cat)}<span>${escapeHtml(cat)}</span></span>
          <span class="nav-badge">${cnt}</span>
        </button>
      `;
      })
      .join("")}
  `;
}

function renderAtlasSubFilters(props: SidebarProps): string {
  const total = props.atlas.length;
  const lit = props.atlas.filter((x) => x.is_downloaded).length;
  const unlit = total - lit;
  const pct = total > 0 ? Math.round((lit / total) * 100) : 0;

  return `
    <div class="atlas-progress-card">
      <div class="atlas-progress-top">
        <span>图鉴已点亮</span>
        <span class="atlas-progress-num">${lit} / ${total} (${pct}%)</span>
      </div>
      <div class="progress-track">
        <div class="progress-fill" style="width:${pct}%"></div>
      </div>
    </div>

    <div class="sidebar-group-title">点亮状态</div>
    <button
      class="nav-item ${
        props.atlasStatusFilter === "all" && props.selectedAtlasCategory === "all"
          ? "active"
          : ""
      }"
      data-action="filter-atlas-status"
      data-status="all"
    >
      <span class="nav-label">全部图鉴</span>
      <span class="nav-badge">${total}</span>
    </button>
    <button
      class="nav-item ${props.atlasStatusFilter === "downloaded" ? "active" : ""}"
      data-action="filter-atlas-status"
      data-status="downloaded"
    >
      <span class="nav-label"><span class="dot-blue"></span><span>已下载 · 亮蓝</span></span>
      <span class="nav-badge has-lit">${lit}</span>
    </button>
    <button
      class="nav-item ${props.atlasStatusFilter === "undownloaded" ? "active" : ""}"
      data-action="filter-atlas-status"
      data-status="undownloaded"
    >
      <span class="nav-label"><span class="dot-grey"></span><span>未下载 · 灰色</span></span>
      <span class="nav-badge">${unlit}</span>
    </button>

    <div class="sidebar-group-title" style="margin-top:8px;">内置工具分类</div>
    ${BUILTIN_CATEGORIES.map((cat) => {
      const cnt = BUILTIN_TOOLS.filter((t) => t.category === cat).length;
      return `
      <button
        class="nav-item ${props.selectedAtlasCategory === cat ? "active" : ""}"
        data-action="filter-atlas-category"
        data-category="${escapeHtml(cat)}"
      >
        <span class="nav-label"><span class="dot-blue"></span><span>${escapeHtml(cat)}</span></span>
        <span class="nav-badge has-lit">${cnt}</span>
      </button>
    `;
    }).join("")}

    <div class="sidebar-group-title" style="margin-top:8px;">图鉴分类</div>
    ${props.categories
      .map((cat) => {
        const items = props.atlas.filter((x) => x.entry.category === cat);
        if (items.length === 0) return "";
        const litCount = items.filter((x) => x.is_downloaded).length;
        return `
        <button
          class="nav-item ${props.selectedAtlasCategory === cat ? "active" : ""}"
          data-action="filter-atlas-category"
          data-category="${escapeHtml(cat)}"
        >
          <span class="nav-label">${getCategorySvg(cat)}<span>${escapeHtml(cat)}</span></span>
          <span class="nav-badge ${litCount > 0 ? "has-lit" : ""}">${litCount}/${items.length}</span>
        </button>
      `;
      })
      .join("")}
  `;
}

function renderSidebarFooter(storage: StorageInfo): string {
  return `
    <div class="sidebar-footer">
      <div class="storage-pill" title="${escapeHtml(storage.data_dir)}">
        <span>${storage.is_portable_mode ? "便携模式" : "本地数据"}</span>
        <span style="color:var(--accent-blue);font-weight:600;">纯离线</span>
      </div>
    </div>
  `;
}
