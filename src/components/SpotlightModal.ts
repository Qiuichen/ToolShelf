import { BUILTIN_TOOLS } from "../builtinTools";
import { ICONS, escapeHtml } from "../icons";
import type {
  AppItem,
  AtlasItem,
  CmdTemplate,
  GlossaryItem,
  SiteVaultPayload,
  WorkflowDef,
} from "../types";

export interface SpotlightResult {
  kind: "app" | "builtin" | "vault" | "workflow" | "template" | "glossary" | "atlas";
  id: string;
  title: string;
  subtitle: string;
  badge: string;
  extra?: string;
}

export interface SpotlightState {
  open: boolean;
  query: string;
  selectedIndex: number;
}

export function buildSpotlightResults(
  query: string,
  apps: AppItem[],
  atlas: AtlasItem[],
  vault: SiteVaultPayload | null,
  workflows: WorkflowDef[],
  templates: CmdTemplate[],
  glossary: GlossaryItem[]
): SpotlightResult[] {
  const q = query.trim().toLowerCase();
  const out: SpotlightResult[] = [];

  // 1. Built-in tools
  for (const t of BUILTIN_TOOLS) {
    const hay = `${t.name} ${t.shortName} ${t.summary} ${t.tags.join(" ")}`.toLowerCase();
    if (!q || hay.includes(q)) {
      out.push({
        kind: "builtin",
        id: t.id,
        title: t.name,
        subtitle: t.summary,
        badge: "内置工具",
      });
    }
  }

  // 2. Workflows
  for (const wf of workflows) {
    const hay = `${wf.name} ${wf.description}`.toLowerCase();
    if (!q || hay.includes(q)) {
      out.push({
        kind: "workflow",
        id: wf.id,
        title: `${wf.icon} ${wf.name}`,
        subtitle: wf.description,
        badge: "快捷指令",
      });
    }
  }

  // 3. Local installed/portable apps
  for (const a of apps) {
    if (a.hidden || a.is_runtime) continue;
    const hay = `${a.name} ${a.category} ${a.summary} ${a.publisher}`.toLowerCase();
    if ((!q && a.favorite) || (q && hay.includes(q))) {
      out.push({
        kind: "app",
        id: a.id,
        title: a.name,
        subtitle: a.summary || a.category,
        badge: a.source === "portable" ? "便携启动" : "启动软件",
      });
    }
  }

  // 4. SiteVault sites (and 2FA/password quick copy)
  if (vault) {
    for (const s of vault.sites) {
      const hay = `${s.name} ${s.category} ${s.url} ${s.description} ${s.username}`.toLowerCase();
      if (q && hay.includes(q)) {
        out.push({
          kind: "vault",
          id: s.id,
          title: s.name,
          subtitle: s.has_credential
            ? `已存账号${s.totp_code ? ` · 2FA: ${s.totp_code}` : ""} · ${s.url}`
            : `${s.description} · ${s.url}`,
          badge: s.has_credential ? "密码箱" : "常用网站",
          extra: s.url,
        });
      }
    }
  }

  // 5. CmdShelf templates
  if (q) {
    for (const tpl of templates) {
      const hay = `${tpl.title} ${tpl.group} ${tpl.description} ${tpl.template}`.toLowerCase();
      if (hay.includes(q)) {
        out.push({
          kind: "template",
          id: tpl.id,
          title: tpl.title,
          subtitle: tpl.description || tpl.template.slice(0, 80),
          badge: `模板 · ${tpl.group}`,
          extra: tpl.template,
        });
      }
    }
  }

  // 6. Glossary
  if (q) {
    for (const g of glossary) {
      const hay = `${g.term} ${g.translation} ${g.category} ${g.explanation}`.toLowerCase();
      if (hay.includes(q)) {
        out.push({
          kind: "glossary",
          id: g.id,
          title: `${g.term} — ${g.translation}`,
          subtitle: g.explanation,
          badge: "名词词典",
        });
      }
    }
  }

  // 7. Atlas entries
  if (q) {
    for (const item of atlas) {
      const e = item.entry;
      const hay = `${e.name} ${e.aliases.join(" ")} ${e.category} ${e.summary} ${e.tags.join(" ")}`.toLowerCase();
      if (hay.includes(q)) {
        out.push({
          kind: "atlas",
          id: e.id,
          title: e.name,
          subtitle: e.summary,
          badge: item.is_downloaded ? "图鉴 · 已拥有" : "图鉴 · 未下载",
        });
      }
    }
  }

  return out.slice(0, 18);
}

export function renderSpotlightModal(
  st: SpotlightState,
  results: SpotlightResult[]
): string {
  if (!st.open) return "";
  const clampedIdx = results.length > 0 ? Math.min(st.selectedIndex, results.length - 1) : 0;

  return `
    <div class="spotlight-backdrop" data-action="close-spotlight">
      <div class="spotlight-panel" data-stop-prop="true">
        <div class="spotlight-input-row">
          <span class="search-icon">${ICONS.search}</span>
          <input
            id="spotlight-search-input"
            class="spotlight-input"
            type="text"
            value="${escapeHtml(st.query)}"
            placeholder="搜索已装软件、图鉴、密码箱、快捷指令、模板或词典…"
            autocomplete="off"
            spellcheck="false"
          />
          <kbd class="kbd-hint">ESC</kbd>
        </div>

        <div class="spotlight-results">
          ${
            results.length === 0
              ? `<div class="spotlight-empty">没有找到匹配项，试试搜索「N网」「PDF」「加密」或按回车去「本地秒搜」搜文档</div>`
              : results
                  .map(
                    (r, idx) => `
                <button
                  class="spotlight-item ${idx === clampedIdx ? "active" : ""}"
                  data-action="spotlight-pick"
                  data-index="${idx}"
                >
                  <div class="spotlight-item-main">
                    <div class="spotlight-item-title">${escapeHtml(r.title)}</div>
                    <div class="spotlight-item-sub">${escapeHtml(r.subtitle)}</div>
                  </div>
                  <span class="spotlight-badge">${escapeHtml(r.badge)}</span>
                </button>
              `
                  )
                  .join("")
          }
        </div>

        <div class="spotlight-footer">
          <span>↑↓ 选择</span>
          <span>↵ 执行</span>
          <span>ESC 关闭</span>
          <span style="margin-left:auto;">ToolShelf Spotlight · 100% 纯离线</span>
        </div>
      </div>
    </div>
  `;
}
