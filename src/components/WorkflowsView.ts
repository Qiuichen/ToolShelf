import { ICONS, escapeHtml, getIconStyle, renderGlyph } from "../icons";
import type { ShelfItem, WorkflowDef, WorkflowRunResult, WorkflowStep } from "../types";

export interface WorkflowsViewState {
  list: WorkflowDef[];
  selectedId: string | null;
  editing: WorkflowDef | null;
  inputFiles: string[];
  runtimePassword: string;
  running: boolean;
  lastResult: WorkflowRunResult | null;
}

export const STEP_TEMPLATES: Array<{ kind: string; label: string; defaultParams: Record<string, string> }> = [
  { kind: "batch_rename", label: "按前缀与日期编号重命名", defaultParams: { prefix: "文件" } },
  { kind: "image_compress", label: "图片压缩/格式转换 (去EXIF)", defaultParams: { format: "webp", quality: "82", max_width: "1600" } },
  { kind: "pdf_merge", label: "合并 PDF 为单文件", defaultParams: { output_name: "合集.pdf" } },
  { kind: "file_hash", label: "生成 SHA256SUMS.txt 校验单", defaultParams: {} },
  { kind: "zip_pack", label: "打包成时间戳 ZIP 归档", defaultParams: { zip_name: "归档包" } },
  { kind: "file_encrypt", label: "AES-256-GCM 离线加密 (.tslock)", defaultParams: { password: "" } },
];

function wfIconKey(id: string): "bt_pdf" | "bt_image" | "bt_crypto_lock" | "shield" | "zip" | "workflows" {
  switch (id) {
    case "wf-invoice-pack": return "bt_pdf";
    case "wf-web-img": return "bt_image";
    case "wf-secret-lock": return "bt_crypto_lock";
    case "wf-release-check": return "shield";
    case "wf-quick-zip": return "zip";
    default: return "workflows";
  }
}

export function renderWorkflowsView(
  st: WorkflowsViewState,
  shelfItems: ShelfItem[]
): string {
  const selected = st.list.find((w) => w.id === st.selectedId) ?? st.list[0] ?? null;
  const shelfFiles = shelfItems.filter((i) => !i.is_dir && i.exists);
  const needsPwd = selected?.steps.some((s) => s.kind === "file_encrypt") ?? false;
  const icoSize = getIconStyle() === "squircle" ? 30 : 20;

  return `
    <div class="workspace-page" data-scroll-preserve="workflows">
      <div class="workspace-header">
        <div>
          <h2 class="inline-ico-heading">${renderGlyph("workflows", getIconStyle() === "squircle" ? 28 : 22)}<span>离线快捷指令流水线 (Workflows)</span></h2>
          <p>像 macOS 快捷指令一样将多个离线原子动作串成积木，文件拖入后在独立副本目录全自动运行（绝不破坏原文件）</p>
        </div>
        <button class="btn btn-primary" data-action="wf-new">${ICONS.plus}<span>新建快捷指令</span></button>
      </div>

      ${st.editing ? renderWorkflowEditor(st.editing) : ""}

      <div class="wf-layout">
        <!-- Left Gallery -->
        <div class="wf-gallery">
          ${st.list
            .map(
              (wf) => `
            <div class="wf-card ${selected?.id === wf.id ? "active" : ""}" data-action="wf-select" data-id="${escapeHtml(wf.id)}">
              <div class="wf-card-top">
                <span class="wf-icon">${renderGlyph(wfIconKey(wf.id), icoSize)}</span>
                <div class="wf-card-info">
                  <div class="wf-card-name">${escapeHtml(wf.name)}</div>
                  <div class="wf-card-meta">${wf.steps.length} 个步骤 ${wf.pinned ? "· 已置顶主页" : ""}</div>
                </div>
              </div>
              <div class="wf-card-desc">${escapeHtml(wf.description)}</div>
            </div>
          `
            )
            .join("")}
        </div>

        <!-- Right Detail & Runner -->
        <div class="wf-runner-panel">
          ${
            !selected
              ? `<div class="empty-state">请选择左侧的一条快捷指令，或点击右上角新建</div>`
              : `
            <div class="wf-runner-head">
              <div>
                <h3 class="inline-ico-heading">${renderGlyph(wfIconKey(selected.id), getIconStyle() === "squircle" ? 26 : 19)}<span>${escapeHtml(selected.name)}</span></h3>
                <p>${escapeHtml(selected.description)}</p>
              </div>
              <div style="display:flex;gap:8px;flex-wrap:wrap;">
                <button class="btn" data-action="wf-toggle-pin" data-id="${escapeHtml(selected.id)}">
                  ${renderGlyph("pin", 14, "precision")}<span>${selected.pinned ? "取消置顶" : "置顶到主页"}</span>
                </button>
                <button class="btn" data-action="wf-edit" data-id="${escapeHtml(selected.id)}">${ICONS.edit}<span>编辑积木</span></button>
                ${
                  !selected.is_builtin
                    ? `<button class="btn btn-danger" data-action="wf-delete" data-id="${escapeHtml(selected.id)}">${ICONS.trash}<span>删除</span></button>`
                    : ""
                }
              </div>
            </div>

            <div class="wf-steps-chain">
              ${selected.steps
                .map(
                  (s, idx) => `
                <div class="wf-step-node">
                  <span class="wf-step-num">${idx + 1}</span>
                  <div class="wf-step-body">
                    <div class="wf-step-title">${escapeHtml(s.label)}</div>
                    <div class="wf-step-params">${renderStepParamsSummary(s)}</div>
                  </div>
                </div>
                ${idx < selected.steps.length - 1 ? `<div class="wf-step-arrow">↓</div>` : ""}
              `
                )
                .join("")}
            </div>

            <div class="wf-input-box">
              <div class="wf-input-head">
                <strong>输入文件（已选 ${st.inputFiles.length} 个）</strong>
                <div style="display:flex;gap:8px;">
                  <button class="btn" data-action="wf-pick-files">${ICONS.folder}<span>选择本地文件…</span></button>
                  ${
                    shelfFiles.length > 0
                      ? `<button class="btn btn-accent-soft" data-action="wf-use-shelf">${renderGlyph("island", 14, "precision")}<span>导入灵动暂存岛 (${shelfFiles.length})</span></button>`
                      : ""
                  }
                  ${
                    st.inputFiles.length > 0
                      ? `<button class="btn" data-action="wf-clear-files">清空</button>`
                      : ""
                  }
                </div>
              </div>
              ${
                st.inputFiles.length > 0
                  ? `<div class="wf-file-chips">
                      ${st.inputFiles
                        .slice(0, 12)
                        .map((f) => `<span class="wf-file-chip" title="${escapeHtml(f)}">${escapeHtml(f.split(/[\\/]/).pop() || f)}</span>`)
                        .join("")}
                      ${st.inputFiles.length > 12 ? `<span class="wf-file-chip">+${st.inputFiles.length - 12} 个…</span>` : ""}
                    </div>`
                  : `<div style="font-size:12px;color:var(--text-muted);margin-top:6px;">提示：你也可以先在主页将不同目录的文件拖到「灵动暂存岛」，再一键导入这里运行。</div>`
              }
              ${
                needsPwd
                  ? `<div style="margin-top:10px;display:flex;align-items:center;gap:8px;">
                      <label class="inline-ico-text" style="font-size:12.5px;font-weight:600;">${renderGlyph("lock", 14, "precision")}<span>本次加密口令：</span></label>
                      <input id="wf-runtime-pwd" class="text-input" type="password" value="${escapeHtml(st.runtimePassword)}" placeholder="至少 4 位加密口令" style="max-width:260px;" />
                    </div>`
                  : ""
              }
              <div style="margin-top:12px;">
                <button class="btn btn-primary" data-action="wf-run" data-id="${escapeHtml(selected.id)}" ${st.running ? "disabled" : ""}>
                  ${ICONS.play}<span>${st.running ? "正在执行流水线…" : "立即执行快捷指令"}</span>
                </button>
              </div>
            </div>

            ${
              st.lastResult
                ? `
              <div class="wf-log-box">
                <div class="wf-log-head">
                  <strong class="inline-ico-text">${renderGlyph("check", 15, "precision")}<span>执行完成：${escapeHtml(st.lastResult.workflow_name)}</span></strong>
                  <button class="btn" data-action="open-local-path" data-path="${escapeHtml(st.lastResult.output_dir)}">${ICONS.folder}<span>打开输出目录</span></button>
                </div>
                <div class="wf-log-lines">
                  ${st.lastResult.logs.map((l) => `<div>${escapeHtml(l)}</div>`).join("")}
                </div>
              </div>
            `
                : ""
            }
          `
          }
        </div>
      </div>
    </div>
  `;
}

function renderStepParamsSummary(s: WorkflowStep): string {
  const entries = Object.entries(s.params).filter(([k, v]) => k !== "password" && v);
  if (entries.length === 0) return `动作类型：${escapeHtml(s.kind)}`;
  return entries.map(([k, v]) => `${escapeHtml(k)}=${escapeHtml(v)}`).join(" · ");
}

function renderWorkflowEditor(wf: WorkflowDef): string {
  return `
    <div class="wf-editor-card">
      <div class="wf-editor-head">
        <strong>${wf.id ? "编辑快捷指令" : "新建自定义快捷指令"}</strong>
        <button class="btn" data-action="wf-edit-cancel">取消</button>
      </div>
      <div class="wf-editor-row">
        <input id="wf-ed-icon" class="text-input" value="${escapeHtml(wf.icon)}" style="width:64px;text-align:center;" placeholder="WF" />
        <input id="wf-ed-name" class="text-input" value="${escapeHtml(wf.name)}" placeholder="指令名称，如：周报素材打包" style="flex:1;" />
        <input id="wf-ed-desc" class="text-input" value="${escapeHtml(wf.description)}" placeholder="一句话说明" style="flex:1.5;" />
      </div>
      <div class="wf-editor-steps">
        <div style="font-size:12px;font-weight:600;color:var(--text-secondary);margin-bottom:6px;">
          当前积木步骤（共 ${wf.steps.length} 步）：
        </div>
        ${
          wf.steps.length === 0
            ? `<div style="font-size:12px;color:var(--text-muted);margin-bottom:8px;">请点击下方按钮添加至少一个动作积木</div>`
            : wf.steps
                .map(
                  (s, i) => `
              <div class="wf-ed-step-row">
                <span>${i + 1}. ${escapeHtml(s.label)}</span>
                <button class="btn" data-action="wf-ed-rm-step" data-idx="${i}">移除</button>
              </div>
            `
                )
                .join("")
        }
        <div class="wf-add-step-bar">
          ${STEP_TEMPLATES.map(
            (t) => `<button class="btn" data-action="wf-ed-add-step" data-kind="${t.kind}">${ICONS.plus}<span>${escapeHtml(t.label)}</span></button>`
          ).join("")}
        </div>
      </div>
      <div style="margin-top:12px;display:flex;justify-content:flex-end;gap:8px;">
        <button class="btn btn-primary" data-action="wf-ed-save">${ICONS.check}<span>保存快捷指令</span></button>
      </div>
    </div>
  `;
}
