import { BUILTIN_CATEGORIES, BUILTIN_TOOLS } from "../builtinTools";
import { escapeHtml } from "../icons";

export function renderStudioView(): string {
  return `
    <div class="workspace-page" data-scroll-preserve="studio">
      <div class="workspace-header">
        <div>
          <h2>🧰 内置离线工坊 (Built-in Studio)</h2>
          <p>共 ${BUILTIN_TOOLS.length} 款开箱即用的纯离线高频工具，零联网、零上传、数据全部保存在本地 data/ 目录</p>
        </div>
      </div>

      ${BUILTIN_CATEGORIES.map((cat) => {
        const tools = BUILTIN_TOOLS.filter((t) => t.category === cat);
        return `
          <section class="studio-section">
            <h3 class="studio-cat-title">${escapeHtml(cat)} <span class="studio-cat-count">${tools.length}</span></h3>
            <div class="studio-grid">
              ${tools
                .map(
                  (t) => `
                <button class="studio-card" data-action="open-builtin" data-id="${t.id}">
                  <div class="studio-card-top">
                    <span class="studio-card-icon">${t.svgIcon}</span>
                    <div class="studio-card-title">${escapeHtml(t.name)}</div>
                  </div>
                  <p class="studio-card-desc">${escapeHtml(t.summary)}</p>
                  <div class="studio-card-tags">
                    ${t.tags.slice(0, 4).map((tag) => `<span class="studio-tag">${escapeHtml(tag)}</span>`).join("")}
                  </div>
                </button>
              `
                )
                .join("")}
            </div>
          </section>
        `;
      }).join("")}
    </div>
  `;
}
