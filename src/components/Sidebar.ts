import { BUILTIN_CATEGORIES, BUILTIN_TOOLS } from "../builtinTools";
import { escapeHtml, getCategorySvg } from "../icons";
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
}

export function renderSidebar(props: SidebarProps): string {
  if (props.activeView === "my_tools") {
    return renderMyToolsSidebar(props);
  }
  return renderAtlasSidebar(props);
}

function renderMyToolsSidebar(props: SidebarProps): string {
  const nonRuntimeApps = props.apps.filter(
    (a) => !(props.hideRuntimes && a.is_runtime)
  );
  const visibleApps = nonRuntimeApps.filter((a) => !a.hidden);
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
    { key: "favorites", label: "已收藏 (★)", count: favCount },
    { key: "hidden", label: "已隐藏", count: hiddenCount },
  ];

  return `
    <aside class="sidebar">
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

      <div class="sidebar-group-title" style="margin-top:10px;">本机分类统计</div>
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

      ${renderSidebarFooter(props.storage)}
    </aside>
  `;
}

function renderAtlasSidebar(props: SidebarProps): string {
  const total = props.atlas.length;
  const lit = props.atlas.filter((x) => x.is_downloaded).length;
  const unlit = total - lit;
  const pct = total > 0 ? Math.round((lit / total) * 100) : 0;

  return `
    <aside class="sidebar">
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

      <div class="sidebar-group-title" style="margin-top:10px;">内置免装分类 (${BUILTIN_CATEGORIES.length})</div>
      ${BUILTIN_CATEGORIES.map((bcat) => {
        const cnt = BUILTIN_TOOLS.filter((t) => t.category === bcat).length;
        return `
          <button
            class="nav-item ${props.selectedAtlasCategory === bcat ? "active" : ""}"
            data-action="filter-atlas-category"
            data-category="${escapeHtml(bcat)}"
          >
            <span class="nav-label">${getCategorySvg(
              bcat.includes("办公")
                ? "文档与文本编辑"
                : bcat.includes("资产")
                ? "安全加密与备份同步"
                : "进程诊断与网络工具"
            )}<span>${escapeHtml(bcat)}</span></span>
            <span class="nav-badge has-lit">${cnt}/${cnt}</span>
          </button>
        `;
      }).join("")}

      <div class="sidebar-group-title" style="margin-top:10px;">${props.categories.length} 大软件图鉴分类</div>
      <button
        class="nav-item ${props.selectedAtlasCategory === "all" ? "active" : ""}"
        data-action="filter-atlas-category"
        data-category="all"
      >
        <span class="nav-label">全部分类分组</span>
        <span class="nav-badge has-lit">${lit}/${total}</span>
      </button>
      ${props.categories
        .map((cat) => {
          const items = props.atlas.filter((a) => a.entry.category === cat);
          if (items.length === 0) return "";
          const catLit = items.filter((a) => a.is_downloaded).length;
          return `
          <button
            class="nav-item ${props.selectedAtlasCategory === cat ? "active" : ""}"
            data-action="filter-atlas-category"
            data-category="${escapeHtml(cat)}"
          >
            <span class="nav-label">${getCategorySvg(cat)}<span>${escapeHtml(cat)}</span></span>
            <span class="nav-badge ${catLit > 0 ? "has-lit" : ""}">${catLit}/${items.length}</span>
          </button>
        `;
        })
        .join("")}

      ${renderSidebarFooter(props.storage)}
    </aside>
  `;
}

function renderSidebarFooter(storage: StorageInfo): string {
  return `
    <div class="sidebar-footer" title="本地存储路径: ${escapeHtml(storage.data_dir)}">
      <div>100% 纯离线 · 零联网</div>
      <div>模式：${storage.is_portable_mode ? "绿色便携 (./data)" : "用户数据目录"}</div>
    </div>
  `;
}
