import {
  BUILTIN_TOOLS,
  type BuiltinToolDef,
  isBuiltinCategory,
} from "../builtinTools";
import { ICONS, escapeHtml, getCategorySvg, highlightText, renderGlyph } from "../icons";
import type { AtlasItem, AtlasSortMode, AtlasStatusFilter } from "../types";

export interface AtlasViewProps {
  atlas: AtlasItem[];
  categories: string[];
  selectedCategory: string;
  statusFilter: AtlasStatusFilter;
  onlyOwned: boolean;
  onlyOpenSource: boolean;
  onlyPortable: boolean;
  sortMode: AtlasSortMode;
  customOrder: string[];
  builtinPinnedState: string; // "expanded" | "collapsed" | "hidden"
  searchQuery: string;
}

export function filterAtlasItems(props: {
  atlas: AtlasItem[];
  selectedCategory: string;
  statusFilter: AtlasStatusFilter;
  onlyOwned: boolean;
  onlyOpenSource: boolean;
  onlyPortable: boolean;
  searchQuery: string;
}): AtlasItem[] {
  if (isBuiltinCategory(props.selectedCategory)) {
    return [];
  }
  const q = props.searchQuery.trim().toLowerCase();

  return props.atlas.filter((item) => {
    if (
      props.selectedCategory !== "all" &&
      item.entry.category !== props.selectedCategory
    ) {
      return false;
    }
    if (props.onlyOwned && !item.is_downloaded) return false;
    if (props.statusFilter === "downloaded" && !item.is_downloaded) return false;
    if (props.statusFilter === "undownloaded" && item.is_downloaded) return false;
    if (props.onlyOpenSource && !item.entry.license_type.includes("开源")) {
      return false;
    }
    if (props.onlyPortable && !item.entry.portable_available) return false;

    if (!q) return true;
    const e = item.entry;
    const hay = [
      e.name,
      e.aliases.join(" "),
      e.category,
      e.summary,
      e.tags.join(" "),
      e.license_type,
    ]
      .join(" ")
      .toLowerCase();

    return hay.includes(q);
  });
}

function filterBuiltinTools(query: string, selectedCategory: string): BuiltinToolDef[] {
  const q = query.trim().toLowerCase();
  return BUILTIN_TOOLS.filter((t) => {
    if (selectedCategory !== "all" && isBuiltinCategory(selectedCategory)) {
      if (t.category !== selectedCategory) return false;
    } else if (selectedCategory !== "all") {
      return false;
    }
    if (!q) return true;
    const hay = [t.name, t.shortName, t.category, t.summary, t.tags.join(" ")]
      .join(" ")
      .toLowerCase();
    return hay.includes(q);
  });
}

function applyCustomOrder<T extends { entry: { id: string } }>(
  items: T[],
  customOrder: string[]
): T[] {
  if (customOrder.length === 0) return items;
  const rank = new Map<string, number>();
  customOrder.forEach((id, i) => rank.set(id, i));
  return [...items].sort((a, b) => {
    const ra = rank.get(a.entry.id);
    const rb = rank.get(b.entry.id);
    if (ra !== undefined && rb !== undefined) return ra - rb;
    if (ra !== undefined) return -1;
    if (rb !== undefined) return 1;
    return 0;
  });
}

function renderBuiltinPinnedSection(
  pinnedState: string,
  query: string,
  selectedCategory: string
): string {
  if (isBuiltinCategory(selectedCategory)) {
    // Already viewing a dedicated built-in category below
    return "";
  }
  if (pinnedState === "hidden" && !query) {
    return "";
  }

  const matched = query
    ? BUILTIN_TOOLS.filter((t) =>
        [t.name, t.shortName, t.category, t.summary, t.tags.join(" ")]
          .join(" ")
          .toLowerCase()
          .includes(query.toLowerCase())
      )
    : BUILTIN_TOOLS;

  if (query && matched.length === 0) {
    return "";
  }

  if (pinnedState === "collapsed" && !query) {
    return `
      <div class="builtin-pinned-collapsed">
        <span class="builtin-pinned-title inline-ico-text" style="font-size:12.5px;">${renderGlyph("workflows", 14, "precision")}<span>内置免装 (${BUILTIN_TOOLS.length})</span></span>
        ${BUILTIN_TOOLS.map(
          (t) => `
          <button
            class="builtin-chip"
            data-action="open-builtin-tool"
            data-builtin-id="${escapeHtml(t.id)}"
            title="${escapeHtml(t.summary)}"
          >${escapeHtml(t.shortName)}</button>
        `
        ).join("")}
        <div style="margin-left:auto;display:flex;gap:4px;">
          <button class="btn btn-sm" data-action="set-builtin-pinned" data-state="expanded">展开</button>
          <button class="btn btn-sm" data-action="set-builtin-pinned" data-state="hidden">关闭置顶</button>
        </div>
      </div>
    `;
  }

  return `
    <section class="builtin-pinned-wrap">
      <div class="builtin-pinned-header">
        <div class="builtin-pinned-title inline-ico-text">
          ${renderGlyph("workflows", 15, "precision")}
          <span>内置轻量离线工具（置顶 · 免下载点开即用）</span>
          <span class="status-badge-lit">${matched.length} 款自带</span>
        </div>
        ${
          !query
            ? `
          <div style="display:flex;gap:5px;">
            <button class="btn btn-sm" data-action="set-builtin-pinned" data-state="collapsed" title="缩小为单行快捷胶囊条">缩小</button>
            <button class="btn btn-sm" data-action="set-builtin-pinned" data-state="hidden" title="隐藏顶部置顶区（仍可在左侧内置分类或搜索中打开）">关闭置顶</button>
          </div>
        `
            : ""
        }
      </div>
      <div class="builtin-mini-grid">
        ${matched
          .map(
            (t) => `
          <button
            class="builtin-card"
            data-action="open-builtin-tool"
            data-builtin-id="${escapeHtml(t.id)}"
          >
            <div class="builtin-card-icon">${t.svgIcon}</div>
            <div style="min-width:0;flex:1;">
              <div style="display:flex;align-items:center;justify-content:space-between;gap:6px;margin-bottom:2px;">
                <span style="font-weight:700;font-size:13px;color:var(--text-primary);">${highlightText(
                  t.name,
                  query
                )}</span>
              </div>
              <div style="font-size:11.5px;color:var(--text-secondary);display:-webkit-box;-webkit-line-clamp:2;-webkit-box-orient:vertical;overflow:hidden;">
                ${highlightText(t.summary, query)}
              </div>
            </div>
          </button>
        `
          )
          .join("")}
      </div>
    </section>
  `;
}

export function renderAtlasView(props: AtlasViewProps): string {
  const totalCount = props.atlas.length;
  const litCount = props.atlas.filter((x) => x.is_downloaded).length;
  const unlitCount = totalCount - litCount;
  const q = props.searchQuery.trim();

  const viewingBuiltinCat = isBuiltinCategory(props.selectedCategory);
  const builtinInCat = viewingBuiltinCat
    ? filterBuiltinTools(q, props.selectedCategory)
    : [];

  const filtered = filterAtlasItems({
    atlas: props.atlas,
    selectedCategory: props.selectedCategory,
    statusFilter: props.statusFilter,
    onlyOwned: props.onlyOwned,
    onlyOpenSource: props.onlyOpenSource,
    onlyPortable: props.onlyPortable,
    searchQuery: props.searchQuery,
  });

  const pinnedHtml = renderBuiltinPinnedSection(
    props.builtinPinnedState,
    q,
    props.selectedCategory
  );

  let contentHtml = "";

  if (viewingBuiltinCat) {
    contentHtml = `
      <div class="atlas-cat-heading">
        <div class="atlas-cat-title inline-ico-text">
          ${renderGlyph("studio", 15, "precision")}
          <span>${escapeHtml(props.selectedCategory)}（内置免装 · 100% 纯离线）</span>
        </div>
        <span class="nav-badge has-lit">${builtinInCat.length} 款开箱即用</span>
      </div>
      <div class="atlas-grid">
        ${builtinInCat
          .map(
            (t) => `
          <article
            class="atlas-card is-lit"
            data-action="open-builtin-tool"
            data-builtin-id="${escapeHtml(t.id)}"
          >
            <div class="card-top">
              <div class="card-icon-lit">${t.svgIcon}</div>
              <div class="card-head-info">
                <div class="card-title-row">
                  <div class="card-title">${highlightText(t.name, q)}</div>
                  <span class="status-badge-lit">${ICONS.check}<span>内置自带</span></span>
                </div>
                <div class="card-meta-row">
                  <span class="meta-mini">${escapeHtml(t.category)}</span>
                  <span class="meta-mini">纯离线零上传</span>
                </div>
              </div>
            </div>
            <p class="card-summary">${highlightText(t.summary, q)}</p>
            <div class="card-tags">
              ${t.tags
                .slice(0, 4)
                .map((tag) => `<span class="scene-tag">${highlightText(tag, q)}</span>`)
                .join("")}
            </div>
            <div class="card-actions">
              <button
                class="btn btn-sm btn-primary"
                data-action="open-builtin-tool"
                data-builtin-id="${escapeHtml(t.id)}"
              >${ICONS.play}<span>立即打开使用</span></button>
            </div>
          </article>
        `
          )
          .join("")}
      </div>
    `;
  } else if (filtered.length === 0 && !pinnedHtml) {
    contentHtml = `
      <div class="empty-state">
        <h3>未找到匹配的图鉴工具</h3>
        <p style="margin-bottom:14px;">请尝试更换需求关键词（如“PDF”、“截图”、“解压”、“查大文件”），或重置上方筛选条件。</p>
        <button class="btn" data-action="reset-atlas-filters">重置图鉴筛选条件</button>
      </div>
    `;
  } else if (filtered.length > 0) {
    const useGrouped =
      props.sortMode === "grouped" &&
      props.selectedCategory === "all" &&
      !q &&
      !props.onlyOwned;

    if (useGrouped) {
      contentHtml = props.categories
        .map((cat) => {
          const catItems = applyCustomOrder(
            filtered.filter((x) => x.entry.category === cat),
            props.customOrder
          );
          if (catItems.length === 0) return "";
          const catTotalAll = props.atlas.filter((x) => x.entry.category === cat);
          const catLitAll = catTotalAll.filter((x) => x.is_downloaded).length;
          return `
            <section class="atlas-cat-section">
              <div class="atlas-cat-heading">
                <div class="atlas-cat-title">
                  ${getCategorySvg(cat)}
                  <span>${escapeHtml(cat)}</span>
                </div>
                <span class="nav-badge ${catLitAll > 0 ? "has-lit" : ""}">
                  已点亮 ${catLitAll} / ${catTotalAll.length}
                </span>
              </div>
              <div class="atlas-grid">
                ${catItems.map((item) => renderAtlasCard(item, q)).join("")}
              </div>
            </section>
          `;
        })
        .join("");
    } else {
      let ordered: AtlasItem[];
      if (props.sortMode === "custom" && props.customOrder.length > 0) {
        ordered = applyCustomOrder(filtered, props.customOrder);
      } else {
        ordered = [...filtered].sort((a, b) => {
          if (a.is_downloaded !== b.is_downloaded) {
            return a.is_downloaded ? -1 : 1;
          }
          return a.entry.name.localeCompare(b.entry.name, "zh-CN");
        });
        if (props.customOrder.length > 0) {
          ordered = applyCustomOrder(ordered, props.customOrder);
        }
      }

      contentHtml = `
        <div style="margin-bottom:10px;display:flex;align-items:center;justify-content:space-between;font-size:12px;color:var(--text-secondary);">
          <span>
            ${
              q
                ? `搜索「<strong>${escapeHtml(q)}</strong>」命中外部图鉴 <strong>${
                    ordered.length
                  }</strong> 款`
                : props.onlyOwned
                ? `已开启「仅看已拥有」：当前展示您本机已点亮的 <strong>${ordered.length}</strong> 款工具（可直接拖拽卡片自定义顺序）`
                : `共展示 <strong>${ordered.length}</strong> 款工具（支持直接拖拽卡片调整顺序）`
            }
          </span>
        </div>
        <div class="atlas-grid">
          ${ordered.map((item) => renderAtlasCard(item, q)).join("")}
        </div>
      `;
    }
  }

  const sortLabel =
    props.sortMode === "custom"
      ? "自定义拖拽"
      : props.sortMode === "lit_first"
      ? "已点亮优先"
      : "按分类分组";

  return `
    <div class="atlas-header-panel">
      <div class="capsule-group">
        <button
          class="capsule-btn check-toggle ${props.onlyOwned ? "active" : ""}"
          data-action="toggle-atlas-only-owned"
          title="开启后仅显示本机已点亮（已拥有）的工具，配合拖拽排序秒变个人视觉启动台"
        >
          ${props.onlyOwned ? ICONS.check : `<span class="dot-blue"></span>`}
          <span>仅看已拥有 (${litCount})</span>
        </button>

        <button
          class="capsule-btn ${!props.onlyOwned && props.statusFilter === "all" ? "active" : ""}"
          data-action="filter-atlas-status"
          data-status="all"
        >
          全部 (${totalCount})
        </button>
        <button
          class="capsule-btn ${
            !props.onlyOwned && props.statusFilter === "undownloaded" ? "active" : ""
          }"
          data-action="filter-atlas-status"
          data-status="undownloaded"
        >
          <span class="dot-grey"></span>
          <span>未下载 (${unlitCount})</span>
        </button>
      </div>

      <div class="capsule-group">
        <button
          class="capsule-btn check-toggle ${props.onlyOpenSource ? "active" : ""}"
          data-action="toggle-atlas-opensource"
        >
          ${props.onlyOpenSource ? ICONS.check : ""}
          <span>开源免费</span>
        </button>
        <button
          class="capsule-btn check-toggle ${props.onlyPortable ? "active" : ""}"
          data-action="toggle-atlas-portable"
        >
          ${props.onlyPortable ? ICONS.check : ""}
          <span>支持便携</span>
        </button>
        <button
          class="capsule-btn"
          data-action="toggle-atlas-sort"
          title="切换按分类分组 / 已点亮优先 / 自定义拖拽顺序（直接拖拽任意图鉴卡片即可排序）"
        >
          排序：${sortLabel}
        </button>
        ${
          props.customOrder.length > 0
            ? `<button class="capsule-btn" data-action="reset-atlas-order" title="清空自定义拖拽排序">恢复默认序</button>`
            : ""
        }
        ${
          props.builtinPinnedState === "hidden"
            ? `<button class="capsule-btn" data-action="set-builtin-pinned" data-state="expanded">恢复内置置顶</button>`
            : ""
        }
      </div>
    </div>

    <div class="atlas-scroll">
      ${pinnedHtml}
      ${contentHtml}
    </div>
  `;
}

function renderAtlasCard(item: AtlasItem, query: string): string {
  const e = item.entry;
  const primaryLocal = item.matched_locals[0] ?? null;

  if (item.is_downloaded && primaryLocal) {
    const verLabel =
      primaryLocal.version && primaryLocal.version !== "未知"
        ? `v${primaryLocal.version.replace(/^v/i, "")}`
        : "";
    const iconHtml = primaryLocal.icon_data_url
      ? `<img src="${primaryLocal.icon_data_url}" alt="" />`
      : getCategorySvg(e.category);

    return `
      <article
        class="atlas-card is-lit"
        draggable="true"
        data-drag-card-id="${escapeHtml(e.id)}"
        data-action="inspect-atlas"
        data-dict-id="${escapeHtml(e.id)}"
        title="点击查看详情 · 按住可拖拽调整图鉴卡片顺序"
      >
        <div class="card-top">
          <div class="card-icon-lit">${iconHtml}</div>
          <div class="card-head-info">
            <div class="card-title-row">
              <div class="card-title" title="${escapeHtml(e.name)}">${highlightText(
      e.name,
      query
    )}</div>
              <span class="status-badge-lit">
                ${ICONS.check}
                <span>已下载${verLabel ? ` · ${escapeHtml(verLabel)}` : ""}</span>
              </span>
            </div>
            <div class="card-meta-row">
              <span class="meta-mini">${
                primaryLocal.source === "installed" ? "本机安装版" : "本机绿色版"
              }</span>
              <span class="meta-mini">${escapeHtml(e.license_type)}</span>
            </div>
          </div>
        </div>

        <p class="card-summary" title="${escapeHtml(e.summary)}">
          ${highlightText(e.summary, query)}
        </p>

        <div class="card-tags">
          ${e.tags
            .slice(0, 4)
            .map((t) => `<span class="scene-tag">${highlightText(t, query)}</span>`)
            .join("")}
        </div>

        <div class="card-actions">
          ${
            primaryLocal.exe_path
              ? `<button
                  class="btn btn-sm btn-primary"
                  data-action="launch-app"
                  data-app-id="${escapeHtml(primaryLocal.app_id)}"
                >${ICONS.play}<span>一键启动</span></button>
                <button
                  class="btn btn-sm btn-icon-sm"
                  data-action="launch-admin"
                  data-app-id="${escapeHtml(primaryLocal.app_id)}"
                  title="以管理员身份运行 (UAC)"
                >${ICONS.shield}</button>`
              : `<button
                  class="btn btn-sm"
                  data-action="bind-app-exe"
                  data-app-id="${escapeHtml(primaryLocal.app_id)}"
                >${ICONS.link}<span>绑定主程序</span></button>`
          }
          <button
            class="btn btn-sm btn-icon-sm"
            data-action="open-folder"
            data-app-id="${escapeHtml(primaryLocal.app_id)}"
            title="高亮打开本地所在目录"
          >${ICONS.folder}</button>
        </div>
      </article>
    `;
  }

  const dlUrl = e.download_url || e.homepage;
  return `
    <article
      class="atlas-card is-grey"
      draggable="true"
      data-drag-card-id="${escapeHtml(e.id)}"
      data-action="inspect-atlas"
      data-dict-id="${escapeHtml(e.id)}"
      title="点击查看详情 · 按住可拖拽调整图鉴卡片顺序"
    >
      <div class="card-top">
        <div class="card-icon-grey" title="纯离线分类徽章：${escapeHtml(e.category)}">
          ${getCategorySvg(e.category)}
        </div>
        <div class="card-head-info">
          <div class="card-title-row">
            <div class="card-title" title="${escapeHtml(e.name)}">${highlightText(
    e.name,
    query
  )}</div>
            <span class="status-badge-grey">未下载</span>
          </div>
          <div class="card-meta-row">
            <span class="meta-mini">${escapeHtml(e.license_type)}</span>
            ${e.portable_available ? `<span class="meta-mini">支持便携版</span>` : ""}
          </div>
        </div>
      </div>

      <p class="card-summary" title="${escapeHtml(e.summary)}">
        ${highlightText(e.summary, query)}
      </p>

      <div class="card-tags">
        ${e.tags
          .slice(0, 4)
          .map((t) => `<span class="scene-tag">${highlightText(t, query)}</span>`)
          .join("")}
      </div>

      <div class="card-actions">
        <button
          class="btn btn-sm"
          data-action="copy-url"
          data-url="${escapeHtml(dlUrl)}"
        >${ICONS.copy}<span>复制下载地址</span></button>
        <button
          class="btn btn-sm btn-icon-sm"
          data-action="open-url"
          data-url="${escapeHtml(e.homepage || dlUrl)}"
          title="在浏览器打开官网"
        >${ICONS.globe}</button>
        <button
          class="btn btn-sm btn-icon-sm"
          data-action="bind-atlas-exe"
          data-dict-id="${escapeHtml(e.id)}"
          title="手动关联本地 .exe 立即点亮为亮蓝色"
        >${ICONS.link}</button>
      </div>
    </article>
  `;
}
