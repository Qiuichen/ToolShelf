import { ICONS, escapeHtml, getCategorySvg, highlightText } from "../icons";
import type { AtlasItem, AtlasSortMode, AtlasStatusFilter } from "../types";

export interface AtlasViewProps {
  atlas: AtlasItem[];
  categories: string[];
  selectedCategory: string;
  statusFilter: AtlasStatusFilter;
  onlyOpenSource: boolean;
  onlyPortable: boolean;
  sortMode: AtlasSortMode;
  searchQuery: string;
}

export function filterAtlasItems(props: {
  atlas: AtlasItem[];
  selectedCategory: string;
  statusFilter: AtlasStatusFilter;
  onlyOpenSource: boolean;
  onlyPortable: boolean;
  searchQuery: string;
}): AtlasItem[] {
  const q = props.searchQuery.trim().toLowerCase();

  return props.atlas.filter((item) => {
    if (props.selectedCategory !== "all" && item.entry.category !== props.selectedCategory) {
      return false;
    }
    if (props.statusFilter === "downloaded" && !item.is_downloaded) return false;
    if (props.statusFilter === "undownloaded" && item.is_downloaded) return false;
    if (props.onlyOpenSource && !item.entry.license_type.includes("开源")) return false;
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

export function renderAtlasView(props: AtlasViewProps): string {
  const totalCount = props.atlas.length;
  const litCount = props.atlas.filter((x) => x.is_downloaded).length;
  const unlitCount = totalCount - litCount;

  const filtered = filterAtlasItems({
    atlas: props.atlas,
    selectedCategory: props.selectedCategory,
    statusFilter: props.statusFilter,
    onlyOpenSource: props.onlyOpenSource,
    onlyPortable: props.onlyPortable,
    searchQuery: props.searchQuery,
  });

  const q = props.searchQuery.trim();
  const useGrouped =
    props.sortMode === "grouped" && props.selectedCategory === "all" && !q;

  let contentHtml = "";
  if (filtered.length === 0) {
    contentHtml = `
      <div class="empty-state">
        <h3>未找到匹配的图鉴工具</h3>
        <p style="margin-bottom:14px;">请尝试更换需求关键词（如“截图”、“解压”、“查大文件”、“启动盘”），或重置上方筛选胶囊。</p>
        <button class="btn" data-action="reset-atlas-filters">重置图鉴筛选条件</button>
      </div>
    `;
  } else if (useGrouped) {
    contentHtml = props.categories
      .map((cat) => {
        const catItems = filtered.filter((x) => x.entry.category === cat);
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
    const sorted = [...filtered].sort((a, b) => {
      if (props.sortMode === "lit_first" || q) {
        if (a.is_downloaded !== b.is_downloaded) {
          return a.is_downloaded ? -1 : 1;
        }
      }
      return a.entry.name.localeCompare(b.entry.name, "zh-CN");
    });

    contentHtml = `
      <div style="margin-bottom:10px;font-size:12px;color:var(--text-secondary);">
        ${
          q
            ? `搜索「<strong>${escapeHtml(q)}</strong>」共命中 <strong>${
                sorted.length
              }</strong> 款工具`
            : `共展示 <strong>${sorted.length}</strong> 款工具`
        }
      </div>
      <div class="atlas-grid">
        ${sorted.map((item) => renderAtlasCard(item, q)).join("")}
      </div>
    `;
  }

  return `
    <div class="atlas-header-panel">
      <div class="capsule-group">
        <button
          class="capsule-btn ${props.statusFilter === "all" ? "active" : ""}"
          data-action="filter-atlas-status"
          data-status="all"
        >
          全部 (${totalCount})
        </button>
        <button
          class="capsule-btn ${props.statusFilter === "downloaded" ? "active" : ""}"
          data-action="filter-atlas-status"
          data-status="downloaded"
        >
          <span class="dot-blue"></span>
          <span>已下载 · 亮蓝 (${litCount})</span>
        </button>
        <button
          class="capsule-btn ${props.statusFilter === "undownloaded" ? "active" : ""}"
          data-action="filter-atlas-status"
          data-status="undownloaded"
        >
          <span class="dot-grey"></span>
          <span>未下载 · 灰色 (${unlitCount})</span>
        </button>
      </div>

      <div class="capsule-group">
        <button
          class="capsule-btn check-toggle ${props.onlyOpenSource ? "active" : ""}"
          data-action="toggle-atlas-opensource"
        >
          ${props.onlyOpenSource ? ICONS.check : ""}
          <span>仅看开源免费</span>
        </button>
        <button
          class="capsule-btn check-toggle ${props.onlyPortable ? "active" : ""}"
          data-action="toggle-atlas-portable"
        >
          ${props.onlyPortable ? ICONS.check : ""}
          <span>仅看支持便携版</span>
        </button>
        <button
          class="capsule-btn"
          data-action="toggle-atlas-sort"
          title="切换按分类分组或已点亮优先排序"
        >
          排序：${props.sortMode === "grouped" ? "按分类分组" : "已点亮优先"}
        </button>
      </div>
    </div>

    <div class="atlas-scroll">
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
        data-action="inspect-atlas"
        data-dict-id="${escapeHtml(e.id)}"
      >
        <div class="card-top">
          <div class="card-icon-lit">${iconHtml}</div>
          <div class="card-head-info">
            <div class="card-title-row">
              <div class="card-title" title="${escapeHtml(e.name)}">${highlightText(
      e.name,
      query
    )}</div>
              <span class="status-badge-lit" title="本机已收录: ${escapeHtml(
                primaryLocal.exe_path ?? primaryLocal.name
              )}">
                ${ICONS.check}
                <span>已下载${verLabel ? ` · ${escapeHtml(verLabel)}` : ""}</span>
              </span>
            </div>
            <div class="card-meta-row">
              <span class="meta-mini">${
                primaryLocal.source === "installed" ? "本机安装版" : "本机绿色版"
              }</span>
              <span class="meta-mini">${escapeHtml(e.license_type)}</span>
              ${e.is_user_custom ? `<span class="meta-mini">自定义字典</span>` : ""}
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
                  title="启动本机 ${escapeHtml(primaryLocal.name)}"
                >
                  ${ICONS.play}
                  <span>一键启动</span>
                </button>
                <button
                  class="btn btn-sm btn-icon-sm"
                  data-action="launch-admin"
                  data-app-id="${escapeHtml(primaryLocal.app_id)}"
                  title="以管理员身份运行 (UAC)"
                >
                  ${ICONS.shield}
                </button>`
              : `<button
                  class="btn btn-sm"
                  data-action="bind-app-exe"
                  data-app-id="${escapeHtml(primaryLocal.app_id)}"
                >
                  ${ICONS.link}
                  <span>绑定主程序</span>
                </button>`
          }
          <button
            class="btn btn-sm btn-icon-sm"
            data-action="open-folder"
            data-app-id="${escapeHtml(primaryLocal.app_id)}"
            title="高亮打开本地所在目录"
          >
            ${ICONS.folder}
          </button>
        </div>
      </article>
    `;
  }

  // Undownloaded / Unlit Card: Pure offline grayscale SVG badge + neutral grey styling (SPEC 3.3.2)
  const dlUrl = e.download_url || e.homepage;
  return `
    <article
      class="atlas-card is-grey"
      data-action="inspect-atlas"
      data-dict-id="${escapeHtml(e.id)}"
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
            ${e.is_user_custom ? `<span class="meta-mini">自定义字典</span>` : ""}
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
          title="复制下载地址: ${escapeHtml(dlUrl)}"
        >
          ${ICONS.copy}
          <span>复制下载地址</span>
        </button>
        <button
          class="btn btn-sm btn-icon-sm"
          data-action="open-url"
          data-url="${escapeHtml(e.homepage || dlUrl)}"
          title="在浏览器打开官网: ${escapeHtml(e.homepage || dlUrl)}"
        >
          ${ICONS.globe}
        </button>
        <button
          class="btn btn-sm btn-icon-sm"
          data-action="bind-atlas-exe"
          data-dict-id="${escapeHtml(e.id)}"
          title="本机已有改名绿色版？点击手动关联本地 .exe 立即点亮为亮蓝色"
        >
          ${ICONS.link}
        </button>
      </div>
    </article>
  `;
}
