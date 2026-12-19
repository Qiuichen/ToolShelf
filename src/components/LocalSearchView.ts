import { ICONS, escapeHtml, getIconStyle, renderGlyph } from "../icons";
import type { LocalSearchResponse } from "../types";

export interface LocalSearchState {
  dirs: string[];
  query: string;
  searchContent: boolean;
  searchPdf: boolean;
  searching: boolean;
  result: LocalSearchResponse | null;
}

function fmtSize(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
}

export function renderLocalSearchView(st: LocalSearchState): string {
  return `
    <div class="workspace-page" data-scroll-preserve="local-search">
      <div class="workspace-header">
        <div>
          <h2 class="inline-ico-heading">${renderGlyph("search", getIconStyle() === "squircle" ? 28 : 22)}<span>本地文档与全文秒搜 (Local Search)</span></h2>
          <p>纯 Rust 本地引擎，离线搜索指定目录的文件名、代码/Markdown/TXT/JSON 正文及 PDF 文档内容</p>
        </div>
        <button class="btn" data-action="ls-add-dir">${ICONS.plus}<span>添加检索目录</span></button>
      </div>

      <!-- Indexed Dirs -->
      <div class="ls-dirs-bar">
        <span class="ls-dirs-label">检索目录 (${st.dirs.length})：</span>
        ${
          st.dirs.length === 0
            ? `<span style="color:var(--text-muted);font-size:12.5px;">尚未添加目录，请点击右上角「添加检索目录」</span>`
            : st.dirs
                .map(
                  (d, idx) => `
              <span class="ls-dir-chip" title="${escapeHtml(d)}">
                ${ICONS.folder}<span>${escapeHtml(d)}</span>
                <button class="chip-btn chip-del" data-action="ls-remove-dir" data-idx="${idx}" title="移除该目录">${ICONS.close}</button>
              </span>
            `
                )
                .join("")
        }
      </div>

      <!-- Search Input Bar -->
      <div class="ls-search-card">
        <div class="ls-input-row">
          <input
            id="ls-query-input"
            class="text-input ls-query-input"
            type="text"
            value="${escapeHtml(st.query)}"
            placeholder="输入文件名或正文关键词（如合同条款、发票号、函数名），按回车开始极速离线检索…"
          />
          <button class="btn btn-primary" data-action="ls-run" ${st.searching ? "disabled" : ""}>
            ${ICONS.search}<span>${st.searching ? "检索中…" : "立即检索"}</span>
          </button>
        </div>
        <div class="ls-options-row">
          <label class="toggle-chip">
            <input type="checkbox" id="ls-opt-content" ${st.searchContent ? "checked" : ""} />
            <span>搜索正文内容（TXT / MD / JSON / CSV / 代码等）</span>
          </label>
          <label class="toggle-chip">
            <input type="checkbox" id="ls-opt-pdf" ${st.searchPdf ? "checked" : ""} />
            <span>深度检索 PDF 正文（≤15 MB）</span>
          </label>
          ${
            st.result
              ? `<span class="ls-stats">已扫描 <strong>${st.result.scanned_files}</strong> 个文件 · 命中 <strong>${st.result.hits.length}</strong> 条 · 耗时 <strong>${st.result.duration_ms} ms</strong></span>`
              : ""
          }
        </div>
      </div>

      <!-- Results List -->
      <div class="ls-results">
        ${
          !st.result
            ? `<div class="empty-state">输入关键词并回车，即可在本地目录中毫秒级定位文件与正文</div>`
            : st.result.hits.length === 0
              ? `<div class="empty-state">未在当前目录中找到与「${escapeHtml(st.result.query)}」匹配的文件或正文</div>`
              : st.result.hits
                  .map(
                    (hit) => `
                <div class="ls-hit-card">
                  <div class="ls-hit-top">
                    <div class="ls-hit-title-wrap">
                      <span class="ls-match-badge ${hit.match_type === "filename" ? "badge-name" : "badge-content"}">
                        ${hit.match_type === "filename" ? "文件名命中" : hit.match_type === "pdf" ? "PDF正文" : `正文 L${hit.line_number}`}
                      </span>
                      <strong class="ls-hit-name">${escapeHtml(hit.file_name)}</strong>
                      <span class="ls-hit-size">${fmtSize(hit.size_bytes)}</span>
                    </div>
                    <div class="ls-hit-actions">
                      <button class="btn" data-action="ls-stage-file" data-path="${escapeHtml(hit.path)}" title="暂存到灵动岛">${renderGlyph("island", 14, "precision")}<span>暂存</span></button>
                      <button class="btn" data-action="reveal-local-path" data-path="${escapeHtml(hit.path)}">${ICONS.folder}<span>定位</span></button>
                      <button class="btn btn-primary" data-action="open-local-path" data-path="${escapeHtml(hit.path)}">打开</button>
                    </div>
                  </div>
                  <div class="ls-hit-path">${escapeHtml(hit.parent_dir)}</div>
                  ${hit.snippet ? `<div class="ls-hit-snippet">${escapeHtml(hit.snippet)}</div>` : ""}
                </div>
              `
                  )
                  .join("")
        }
      </div>
    </div>
  `;
}
