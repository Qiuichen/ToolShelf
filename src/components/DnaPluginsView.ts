import { ICONS, escapeHtml, getIconStyle, renderGlyph } from "../icons";
import type {
  MachineDnaDiffResult,
  MachineDnaSnapshot,
  MicroPlugin,
} from "../types";

export interface DnaPluginsState {
  tab: "dna" | "plugins";
  dnaPreview: MachineDnaSnapshot | null;
  includeVault: boolean;
  diffResult: MachineDnaDiffResult | null;
  plugins: MicroPlugin[];
  activePluginId: string | null;
  editingPlugin: MicroPlugin | null;
}

export function renderDnaPluginsView(st: DnaPluginsState): string {
  return `
    <div class="workspace-page" data-scroll-preserve="dna-plugins">
      <div class="workspace-header">
        <div>
          <h2 class="inline-ico-heading">${renderGlyph("dna", getIconStyle() === "squircle" ? 28 : 22)}<span>个人数字行李箱 & 离线微插件工坊</span></h2>
          <p>一键克隆整套桌面工具基因换电脑无痛迁移，或通过单文件 JSON 插件无限拓展你的离线桌面生态</p>
        </div>
        <div class="view-tabs">
          <button class="view-tab-btn ${st.tab === "dna" ? "active" : ""}" data-action="dp-tab" data-tab="dna">
            ${renderGlyph("dna", 15, "precision")}<span>数字行李箱 (Machine DNA)</span>
          </button>
          <button class="view-tab-btn ${st.tab === "plugins" ? "active" : ""}" data-action="dp-tab" data-tab="plugins">
            ${renderGlyph("plugins", 15, "precision")}<span>离线微插件工坊 (${st.plugins.length})</span>
          </button>
        </div>
      </div>

      ${st.tab === "dna" ? renderDnaTab(st) : renderPluginsTab(st)}
    </div>
  `;
}

function renderDnaTab(st: DnaPluginsState): string {
  const snap = st.dnaPreview;
  const cardIco = getIconStyle() === "squircle" ? 24 : 18;
  return `
    <div class="dna-grid">
      <!-- Card 1: Export Digital Suitcase -->
      <div class="dna-card">
        <h3 class="inline-ico-heading">${renderGlyph("zip", cardIco)}<span>打包个人数字行李箱</span></h3>
        <p class="dna-desc">
          将本机的 <strong>${snap?.total_apps ?? 0}</strong> 个工具基因、图鉴点亮记录、快捷指令、模板命令及装机恢复脚本（<code>restore_tools.ps1/.sh</code>）打包成一份便携 ZIP。
        </p>
        <div class="dna-meta-pills">
          <span>主机：${escapeHtml(snap?.machine_name || "本机")}</span>
          <span>平台：${escapeHtml(snap?.platform || "-")}</span>
          <span>已点亮图鉴：${snap?.atlas_lit_count ?? 0}</span>
        </div>
        <label class="toggle-chip" style="margin:12px 0;">
          <input type="checkbox" id="dna-include-vault" ${st.includeVault ? "checked" : ""} />
          <span>同时打包加密密码箱密文（<code>site_vault.enc.json</code>，AES-256 密文安全迁移）</span>
        </label>
        <div style="display:flex;gap:10px;flex-wrap:wrap;">
          <button class="btn btn-primary" data-action="dna-export">${renderGlyph("dna", 14, "precision")}<span>一键打包数字行李箱 (.zip)</span></button>
          <button class="btn" data-action="dna-poster">${renderGlyph("poster", 14, "precision")}<span>生成「我的工具栈」海报 (PNG)</span></button>
        </div>
      </div>

      <!-- Card 2: Cross-PC Diff -->
      <div class="dna-card">
        <h3 class="inline-ico-heading">${renderGlyph("diff", cardIco)}<span>跨电脑工具栈差异对比 (Diff)</span></h3>
        <p class="dna-desc">
          把家里电脑或旧电脑导出的数字行李箱（<code>.zip</code>）或 <code>machine_dna.json</code> 导入这里，立刻找出「旧电脑有、这台电脑还没装」的工具，一键生成补齐脚本。
        </p>
        <button class="btn btn-primary" data-action="dna-diff-pick">${ICONS.folder}<span>导入另一台电脑的快照进行对比…</span></button>
      </div>
    </div>

    ${
      st.diffResult
        ? `
      <div class="dna-diff-panel">
        <div class="dna-diff-head">
          <div>
            <h3>对比结果：来自「${escapeHtml(st.diffResult.remote_machine)}」(${escapeHtml(st.diffResult.remote_platform)})</h3>
            <p>快照时间：${escapeHtml(st.diffResult.remote_exported_at)} · 共同拥有 <strong>${st.diffResult.common_count}</strong> 个 · 本机缺失 <strong style="color:var(--accent-blue)">${st.diffResult.missing_on_this_pc.length}</strong> 个 · 本机独有 ${st.diffResult.extra_on_this_pc.length} 个</p>
          </div>
          <button class="btn" data-action="dna-copy-script">${ICONS.copy}<span>复制一键补齐脚本</span></button>
        </div>

        ${
          st.diffResult.missing_on_this_pc.length === 0
            ? `<div class="empty-state">对方电脑上的工具在这台电脑上已全部装齐。</div>`
            : `
          <div class="dna-missing-list">
            ${st.diffResult.missing_on_this_pc
              .map(
                (app) => `
              <div class="dna-missing-row">
                <div>
                  <strong>${escapeHtml(app.name)}</strong>
                  <span class="dna-cat-tag">${escapeHtml(app.category)}</span>
                  <div class="dna-hint-code">${escapeHtml(app.install_hint)}</div>
                </div>
                <div style="display:flex;gap:6px;">
                  <button class="btn" data-action="copy-text" data-val="${escapeHtml(app.install_hint)}">${ICONS.copy}<span>复制命令</span></button>
                  ${
                    app.download_url
                      ? `<button class="btn btn-primary" data-action="open-url" data-url="${escapeHtml(app.download_url)}">${ICONS.globe}<span>官网下载</span></button>`
                      : ""
                  }
                </div>
              </div>
            `
              )
              .join("")}
          </div>
        `
        }
      </div>
    `
        : ""
    }
  `;
}

function renderPluginsTab(st: DnaPluginsState): string {
  const active = st.plugins.find((p) => p.id === st.activePluginId) ?? st.plugins[0] ?? null;
  const icoSize = getIconStyle() === "squircle" ? 28 : 19;
  return `
    <div class="plugin-toolbar">
      <div style="font-size:12.5px;color:var(--text-secondary);">
        插件存放在 <code>data/plugins/*.json</code>，运行在严格的零联网沙盒 iframe 中，可随时一键分享给朋友导入。
      </div>
      <div style="display:flex;gap:8px;">
        <button class="btn" data-action="plug-import">${renderGlyph("download", 14, "precision")}<span>导入微插件 (.json)</span></button>
        <button class="btn btn-primary" data-action="plug-new">${ICONS.plus}<span>新建微插件</span></button>
      </div>
    </div>

    ${st.editingPlugin ? renderPluginEditor(st.editingPlugin) : ""}

    <div class="plugin-layout">
      <div class="plugin-list">
        ${st.plugins
          .map(
            (p) => `
          <div class="wf-card ${active?.id === p.id ? "active" : ""}" data-action="plug-select" data-id="${escapeHtml(p.id)}">
            <div class="wf-card-top">
              <span class="wf-icon">${renderGlyph("plugins", icoSize)}</span>
              <div class="wf-card-info">
                <div class="wf-card-name">${escapeHtml(p.name)}</div>
                <div class="wf-card-meta">${escapeHtml(p.category)} · v${escapeHtml(p.version)}</div>
              </div>
            </div>
            <div class="wf-card-desc">${escapeHtml(p.description)}</div>
          </div>
        `
          )
          .join("")}
      </div>

      <div class="plugin-stage">
        ${
          !active
            ? `<div class="empty-state">请选择左侧的离线微插件，或导入新的 .json 插件</div>`
            : `
          <div class="plugin-stage-head">
            <div>
              <h3 class="inline-ico-heading">${renderGlyph("plugins", getIconStyle() === "squircle" ? 24 : 18)}<span>${escapeHtml(active.name)} <small style="font-weight:400;color:var(--text-muted)">by ${escapeHtml(active.author)}</small></span></h3>
              <p>${escapeHtml(active.description)}</p>
            </div>
            <div style="display:flex;gap:8px;">
              <button class="btn" data-action="plug-edit" data-id="${escapeHtml(active.id)}">${ICONS.edit}<span>编辑源码</span></button>
              <button class="btn btn-danger" data-action="plug-delete" data-id="${escapeHtml(active.id)}">${ICONS.trash}<span>移入回收站</span></button>
            </div>
          </div>
          <iframe
            class="plugin-sandbox-frame"
            sandbox="allow-scripts"
            srcdoc="${escapeHtml(active.html)}"
            title="${escapeHtml(active.name)}"
          ></iframe>
        `
        }
      </div>
    </div>
  `;
}

function renderPluginEditor(p: MicroPlugin): string {
  return `
    <div class="wf-editor-card">
      <div class="wf-editor-head">
        <strong>${p.id ? "编辑离线微插件" : "创建新离线微插件"}</strong>
        <button class="btn" data-action="plug-edit-cancel">取消</button>
      </div>
      <div class="wf-editor-row">
        <input id="plug-ed-icon" class="text-input" value="${escapeHtml(p.icon)}" style="width:64px;text-align:center;" placeholder="PL" />
        <input id="plug-ed-name" class="text-input" value="${escapeHtml(p.name)}" placeholder="插件名称" style="flex:1;" />
        <input id="plug-ed-cat" class="text-input" value="${escapeHtml(p.category)}" placeholder="分类，如：财务办公" style="width:140px;" />
        <input id="plug-ed-desc" class="text-input" value="${escapeHtml(p.description)}" placeholder="一句话描述" style="flex:1.4;" />
      </div>
      <textarea id="plug-ed-html" class="text-input" rows="8" style="width:100%;margin-top:8px;font-family:var(--font-mono);font-size:12px;" placeholder="单文件离线 HTML + CSS + JS">${escapeHtml(p.html)}</textarea>
      <div style="margin-top:10px;display:flex;justify-content:flex-end;">
        <button class="btn btn-primary" data-action="plug-ed-save">${ICONS.check}<span>保存并加载插件</span></button>
      </div>
    </div>
  `;
}
