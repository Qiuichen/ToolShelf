import { BUILTIN_TOOLS } from "../builtinTools";
import { ICONS, escapeHtml, highlightText, renderGlyph } from "../icons";
import type {
  BuiltinToolId,
  CmdTemplate,
  FileCryptoResult,
  FileHashResult,
  GlossaryItem,
  HostsProfile,
  ImageCompressReport,
  ListeningPort,
  PathHealthReport,
  PdfFileInfo,
  SaveTarget,
  SiteVaultPayload,
  SnapshotFile,
  TidyOp,
  TidyOptions,
} from "../types";

export interface BuiltinToolModalState {
  activeTool: BuiltinToolId | null;
  busy: boolean;
  // 1. PDF
  pdfFiles: PdfFileInfo[];
  pdfDeletePages: string;
  pdfRotateDeg: number;
  // 2. Image
  imgFiles: string[];
  imgSubTab: "compress" | "stitch";
  imgFormat: "jpg" | "webp" | "png";
  imgQuality: number;
  imgMaxWidth: string;
  imgStitchDir: "vertical" | "horizontal";
  imgStitchGap: number;
  imgReport: ImageCompressReport | null;
  // 3. FileTidy
  tidyDir: string;
  tidyOpts: TidyOptions;
  tidyOps: TidyOp[];
  tidyUndoCount: number;
  // 4. Diff
  diffLeft: string;
  diffRight: string;
  // 5. QR & RMB & Timestamp
  qrText: string;
  qrSvg: string;
  rmbInput: string;
  tsInput: string;
  // 6. CmdShelf
  cmdList: CmdTemplate[];
  cmdGroup: string;
  cmdSearch: string;
  cmdSelectedId: string;
  cmdVars: Record<string, string>;
  cmdAddOpen: boolean;
  // 6b. Glossary (Independent)
  glossaryList: GlossaryItem[];
  glossaryCat: string;
  glossarySearch: string;
  glossaryAddOpen: boolean;
  // 6c. SiteVault (Independent Websites + Encrypted Password Manager)
  vault: SiteVaultPayload | null;
  vaultCat: string;
  vaultSearch: string;
  vaultOnlyWithCred: boolean;
  vaultSelectedId: string;
  vaultShowPwd: boolean;
  vaultAddSiteOpen: boolean;
  vaultMasterPanelOpen: boolean;
  // 7. SaveShelf
  saveTargets: SaveTarget[];
  saveExpandedId: string | null;
  saveSnapshots: SnapshotFile[];
  // 8. PathGuard
  diagTab: "path" | "ports" | "hosts";
  pathReport: PathHealthReport | null;
  ports: ListeningPort[];
  portFilter: string;
  hostsContent: string;
  hostsProfiles: HostsProfile[];
  // 9. Crypto & Hash (v3.0)
  cryptoTab: "hash" | "lock";
  cryptoHashResults: FileHashResult[];
  cryptoExpectedHash: string;
  cryptoTargetFile: string;
  cryptoPassword: string;
  cryptoResult: FileCryptoResult | null;
}

export function createInitialBuiltinState(): BuiltinToolModalState {
  return {
    activeTool: null,
    busy: false,
    pdfFiles: [],
    pdfDeletePages: "",
    pdfRotateDeg: 0,
    imgFiles: [],
    imgSubTab: "compress",
    imgFormat: "jpg",
    imgQuality: 82,
    imgMaxWidth: "",
    imgStitchDir: "vertical",
    imgStitchGap: 0,
    imgReport: null,
    tidyDir: "",
    tidyOpts: {
      mode: "by_type",
      prefix: "",
      suffix: "",
      find_text: "",
      replace_text: "",
      add_seq: false,
    },
    tidyOps: [],
    tidyUndoCount: 0,
    diffLeft: "",
    diffRight: "",
    qrText: "https://github.com/Qiuichen/ToolShelf",
    qrSvg: "",
    rmbInput: "12345.67",
    tsInput: String(Math.floor(Date.now() / 1000)),
    cmdList: [],
    cmdGroup: "全部",
    cmdSearch: "",
    cmdSelectedId: "",
    cmdVars: {},
    cmdAddOpen: false,
    glossaryList: [],
    glossaryCat: "全部",
    glossarySearch: "",
    glossaryAddOpen: false,
    vault: null,
    vaultCat: "全部",
    vaultSearch: "",
    vaultOnlyWithCred: false,
    vaultSelectedId: "nexusmods",
    vaultShowPwd: false,
    vaultAddSiteOpen: false,
    vaultMasterPanelOpen: false,
    saveTargets: [],
    saveExpandedId: null,
    saveSnapshots: [],
    diagTab: "path",
    pathReport: null,
    ports: [],
    portFilter: "",
    hostsContent: "",
    hostsProfiles: [],
    cryptoTab: "hash",
    cryptoHashResults: [],
    cryptoExpectedHash: "",
    cryptoTargetFile: "",
    cryptoPassword: "",
    cryptoResult: null,
  };
}

/** Convert numeric amount (e.g. `12345.67`) to Chinese financial uppercase RMB string. */
export function numberToChineseRmb(raw: string): string {
  const num = Number(raw.replace(/,/g, "").trim());
  if (!Number.isFinite(num) || num < 0 || num >= 1e12) {
    return "请输入 0 到 1 万亿以内的有效金额";
  }
  const digits = ["零", "壹", "贰", "叁", "肆", "伍", "陆", "柒", "捌", "玖"];
  const radices = ["", "拾", "佰", "仟"];
  const bigRadices = ["", "万", "亿"];

  const totalCents = Math.round(num * 100);
  const intPart = Math.floor(totalCents / 100);
  const decPart = totalCents % 100;
  const jiao = Math.floor(decPart / 10);
  const fen = decPart % 10;

  let res = "";
  if (intPart === 0) {
    res = "零元";
  } else {
    const intStr = String(intPart);
    let zeroCount = 0;
    for (let i = 0; i < intStr.length; i++) {
      const p = intStr.length - i - 1;
      const d = Number(intStr[i]);
      const quotient = Math.floor(p / 4);
      const modulus = p % 4;
      if (d === 0) {
        zeroCount++;
      } else {
        if (zeroCount > 0) res += digits[0];
        zeroCount = 0;
        res += digits[d] + radices[modulus];
      }
      if (modulus === 0 && zeroCount < 4) {
        res += bigRadices[quotient];
        zeroCount = 0;
      }
    }
    res += "元";
  }

  if (decPart === 0) {
    res += "整";
  } else {
    if (jiao > 0) res += digits[jiao] + "角";
    else if (intPart > 0) res += "零";
    if (fen > 0) res += digits[fen] + "分";
  }
  return res;
}

/** Parse `{{varName:defaultVal}}` placeholders from a CmdShelf template. */
export function extractTemplateVars(tpl: string): Array<{ key: string; def: string }> {
  const seen = new Set<string>();
  const out: Array<{ key: string; def: string }> = [];
  const re = /\{\{([^}]+)\}\}/g;
  let m: RegExpExecArray | null;
  while ((m = re.exec(tpl)) !== null) {
    const raw = m[1];
    const idx = raw.indexOf(":");
    const key = (idx >= 0 ? raw.slice(0, idx) : raw).trim();
    const def = (idx >= 0 ? raw.slice(idx + 1) : "").trim();
    if (key && !seen.has(key)) {
      seen.add(key);
      out.push({ key, def });
    }
  }
  return out;
}

export function renderTemplateString(tpl: string, vars: Record<string, string>): string {
  return tpl.replace(/\{\{([^}]+)\}\}/g, (_all, raw: string) => {
    const idx = raw.indexOf(":");
    const key = (idx >= 0 ? raw.slice(0, idx) : raw).trim();
    const def = (idx >= 0 ? raw.slice(idx + 1) : "").trim();
    return vars[key] !== undefined ? vars[key] : def;
  });
}

function computeLineDiff(left: string, right: string): Array<{ kind: "eq" | "del" | "add"; text: string }> {
  const a = left ? left.split(/\r?\n/) : [];
  const b = right ? right.split(/\r?\n/) : [];
  const m = a.length;
  const n = b.length;
  if (m * n > 250000) {
    return [
      ...a.map((text) => ({ kind: "del" as const, text })),
      ...b.map((text) => ({ kind: "add" as const, text })),
    ];
  }
  const dp: number[][] = Array.from({ length: m + 1 }, () => new Array(n + 1).fill(0));
  for (let i = m - 1; i >= 0; i--) {
    for (let j = n - 1; j >= 0; j--) {
      dp[i][j] = a[i] === b[j] ? dp[i + 1][j + 1] + 1 : Math.max(dp[i + 1][j], dp[i][j + 1]);
    }
  }
  const out: Array<{ kind: "eq" | "del" | "add"; text: string }> = [];
  let i = 0;
  let j = 0;
  while (i < m && j < n) {
    if (a[i] === b[j]) {
      out.push({ kind: "eq", text: a[i] });
      i++;
      j++;
    } else if (dp[i + 1][j] >= dp[i][j + 1]) {
      out.push({ kind: "del", text: a[i] });
      i++;
    } else {
      out.push({ kind: "add", text: b[j] });
      j++;
    }
  }
  while (i < m) out.push({ kind: "del", text: a[i++] });
  while (j < n) out.push({ kind: "add", text: b[j++] });
  return out;
}

export function renderBuiltinToolModal(st: BuiltinToolModalState): string {
  if (!st.activeTool) return "";
  const def = BUILTIN_TOOLS.find((t) => t.id === st.activeTool);
  if (!def) return "";

  let body = "";
  switch (st.activeTool) {
    case "builtin:pdf":
      body = renderPdfBody(st);
      break;
    case "builtin:image":
      body = renderImageBody(st);
      break;
    case "builtin:file_tidy":
      body = renderTidyBody(st);
      break;
    case "builtin:diff":
      body = renderDiffBody(st);
      break;
    case "builtin:qr_rmb":
      body = renderQrRmbBody(st);
      break;
    case "builtin:cmd_shelf":
      body = renderTemplatesTab(st);
      break;
    case "builtin:site_vault":
      body = renderSiteVaultBody(st);
      break;
    case "builtin:glossary":
      body = renderGlossaryTab(st);
      break;
    case "builtin:crypto_lock":
      body = renderCryptoLockBody(st);
      break;
    case "builtin:save_shelf":
      body = renderSaveShelfBody(st);
      break;
    case "builtin:path_guard":
      body = renderPathGuardBody(st);
      break;
  }

  return `
    <div class="modal-overlay">
      <div class="modal-card bt-modal-card">
        <div class="modal-header">
          <div style="display:flex;align-items:center;gap:8px;">
            <span style="color:var(--accent);display:flex;">${def.svgIcon}</span>
            <span>${escapeHtml(def.name)}</span>
            <span class="pill pill-atlas-linked">100% 本地纯离线</span>
          </div>
          <button class="icon-act-btn" data-action="close-builtin-tool">${ICONS.close}</button>
        </div>
        <div class="modal-body" data-scroll-preserve="bt-modal-body">${body}</div>
      </div>
    </div>
  `;
}

function renderPdfBody(st: BuiltinToolModalState): string {
  return `
    <div style="display:flex;align-items:center;justify-content:space-between;margin-bottom:10px;">
      <span style="color:var(--text-secondary);font-size:12px;">
        选择多个 PDF 可一键合并；选择单个 PDF 可删页、旋转 90° 或拆分为单页。
      </span>
      <div style="display:flex;gap:6px;">
        <button class="btn btn-primary" data-action="bt-pdf-pick">${ICONS.plus}<span>选择 PDF 文件...</span></button>
        ${st.pdfFiles.length > 0 ? `<button class="btn" data-action="bt-pdf-clear">清空</button>` : ""}
      </div>
    </div>

    ${
      st.pdfFiles.length === 0
        ? `<div class="info-kv-box" style="text-align:center;padding:24px;color:var(--text-muted);">尚未选择 PDF 文件，点击右上角「选择 PDF 文件...」开始离线处理。</div>`
        : `
      <div style="margin-bottom:12px;">
        ${st.pdfFiles
          .map(
            (f, idx) => `
          <div class="bt-list-item">
            <div style="min-width:0;flex:1;">
              <strong>${idx + 1}. ${escapeHtml(f.name)}</strong>
              <span style="color:var(--text-muted);margin-left:8px;">${f.page_count} 页 · ${escapeHtml(
              f.formatted_size
            )}</span>
            </div>
            <div style="display:flex;gap:4px;">
              <button class="btn btn-sm" data-action="bt-pdf-move" data-idx="${idx}" data-dir="-1" ${
              idx === 0 ? "disabled" : ""
            }>↑</button>
              <button class="btn btn-sm" data-action="bt-pdf-move" data-idx="${idx}" data-dir="1" ${
              idx === st.pdfFiles.length - 1 ? "disabled" : ""
            }>↓</button>
              <button class="btn btn-sm" data-action="bt-pdf-remove" data-idx="${idx}">移除</button>
            </div>
          </div>
        `
          )
          .join("")}
      </div>

      <div style="display:flex;gap:8px;flex-wrap:wrap;margin-bottom:14px;">
        <button class="btn btn-primary" data-action="bt-pdf-merge" ${
          st.pdfFiles.length < 2 || st.busy ? "disabled" : ""
        }>
          合并以上 ${st.pdfFiles.length} 个 PDF 为一个文件...
        </button>
        <button class="btn" data-action="bt-pdf-split" ${st.busy ? "disabled" : ""}>
          将第 1 个 PDF 拆分为单页...
        </button>
      </div>

      <div class="info-kv-box">
        <div class="form-label">对第 1 个 PDF（${escapeHtml(st.pdfFiles[0].name)}）删页 / 旋转</div>
        <div style="display:grid;grid-template-columns:1fr 160px auto;gap:8px;align-items:end;margin-top:6px;">
          <div>
            <label class="form-label">要删除的页码（逗号分隔，如 2,4,5，留空则不删）</label>
            <input id="bt-pdf-del-input" class="form-control" type="text" value="${escapeHtml(
              st.pdfDeletePages
            )}" placeholder="例如: 1,3" />
          </div>
          <div>
            <label class="form-label">顺时针旋转角度</label>
            <select id="bt-pdf-rot-select" class="form-control">
              <option value="0" ${st.pdfRotateDeg === 0 ? "selected" : ""}>不旋转 (0°)</option>
              <option value="90" ${st.pdfRotateDeg === 90 ? "selected" : ""}>顺时针 90°</option>
              <option value="180" ${st.pdfRotateDeg === 180 ? "selected" : ""}>旋转 180°</option>
              <option value="270" ${st.pdfRotateDeg === 270 ? "selected" : ""}>逆时针 90°</option>
            </select>
          </div>
          <button class="btn btn-primary" data-action="bt-pdf-edit" ${st.busy ? "disabled" : ""}>导出新 PDF...</button>
        </div>
      </div>
    `
    }
  `;
}

function renderImageBody(st: BuiltinToolModalState): string {
  return `
    <div class="bt-tabs">
      <button class="capsule-btn ${st.imgSubTab === "compress" ? "active" : ""}" data-action="bt-img-tab" data-tab="compress">
        批量压缩瘦身 / 转格式（自动去 EXIF 隐私）
      </button>
      <button class="capsule-btn ${st.imgSubTab === "stitch" ? "active" : ""}" data-action="bt-img-tab" data-tab="stitch">
        多图拼长图（发票/聊天记录）
      </button>
      <button class="btn btn-sm btn-primary" style="margin-left:auto;" data-action="bt-img-pick">
        ${ICONS.plus}<span>选择图片 (${st.imgFiles.length})...</span>
      </button>
    </div>

    ${
      st.imgFiles.length > 0
        ? `<div style="max-height:130px;overflow-y:auto;margin-bottom:10px;">
            ${st.imgFiles
              .map(
                (p, idx) => `
              <div class="bt-list-item">
                <span style="overflow:hidden;text-overflow:ellipsis;white-space:nowrap;">${idx + 1}. ${escapeHtml(p)}</span>
                <button class="btn btn-sm" data-action="bt-img-remove" data-idx="${idx}">移除</button>
              </div>
            `
              )
              .join("")}
          </div>`
        : `<div class="info-kv-box" style="text-align:center;color:var(--text-muted);">点击右上角选择 JPG / PNG / WebP / BMP 图片（支持多选）</div>`
    }

    ${
      st.imgSubTab === "compress"
        ? `
      <div style="display:grid;grid-template-columns:1fr 1fr 1fr;gap:10px;margin-bottom:12px;">
        <div>
          <label class="form-label">目标输出格式</label>
          <select id="bt-img-fmt" class="form-control">
            <option value="jpg" ${st.imgFormat === "jpg" ? "selected" : ""}>JPG（体积最小）</option>
            <option value="webp" ${st.imgFormat === "webp" ? "selected" : ""}>WebP（现代高压缩）</option>
            <option value="png" ${st.imgFormat === "png" ? "selected" : ""}>PNG（无损透明）</option>
          </select>
        </div>
        <div>
          <label class="form-label">JPG 画质 (20-100)：${st.imgQuality}</label>
          <input id="bt-img-quality" class="form-control" type="number" min="20" max="100" value="${st.imgQuality}" />
        </div>
        <div>
          <label class="form-label">限制最大宽度 px（留空保持原尺寸）</label>
          <input id="bt-img-maxw" class="form-control" type="number" placeholder="如 1920" value="${escapeHtml(
            st.imgMaxWidth
          )}" />
        </div>
      </div>
      <button class="btn btn-primary" data-action="bt-img-compress" ${
        st.imgFiles.length === 0 || st.busy ? "disabled" : ""
      }>开始批量压缩并选择保存目录...</button>
      ${
        st.imgReport
          ? `<div class="info-kv-box" style="margin-top:10px;border-color:var(--accent);background:var(--atlas-lit-bg);">
              完成 <strong>${st.imgReport.processed}</strong> 张图片处理：
              <strong>${escapeHtml(st.imgReport.formatted_before)}</strong> →
              <strong>${escapeHtml(st.imgReport.formatted_after)}</strong>
              （节省 <strong>${st.imgReport.saved_percent}%</strong>），已保存至 ${escapeHtml(
              st.imgReport.output_dir
            )}
            </div>`
          : ""
      }
    `
        : `
      <div style="display:grid;grid-template-columns:1fr 1fr;gap:10px;margin-bottom:12px;">
        <div>
          <label class="form-label">拼接方向</label>
          <select id="bt-img-stitch-dir" class="form-control">
            <option value="vertical" ${st.imgStitchDir === "vertical" ? "selected" : ""}>垂直拼成长图（默认）</option>
            <option value="horizontal" ${st.imgStitchDir === "horizontal" ? "selected" : ""}>水平横向拼图</option>
          </select>
        </div>
        <div>
          <label class="form-label">图片间距（像素 px）</label>
          <input id="bt-img-stitch-gap" class="form-control" type="number" min="0" max="120" value="${st.imgStitchGap}" />
        </div>
      </div>
      <button class="btn btn-primary" data-action="bt-img-stitch" ${
        st.imgFiles.length < 2 || st.busy ? "disabled" : ""
      }>拼接以上 ${st.imgFiles.length} 张图片并保存...</button>
    `
    }
  `;
}

function renderTidyBody(st: BuiltinToolModalState): string {
  return `
    <div style="display:flex;align-items:center;gap:8px;margin-bottom:10px;">
      <input class="form-control" readonly value="${escapeHtml(
        st.tidyDir || "请先选择要整理的文件夹（例如桌面或下载目录）"
      )}" />
      <button class="btn btn-primary" data-action="bt-tidy-pick-dir">选择文件夹...</button>
      ${
        st.tidyUndoCount > 0
          ? `<button class="btn" style="color:var(--warning);border-color:var(--warning);" data-action="bt-tidy-undo">
              ↩ 一键撤销上次整理 (${st.tidyUndoCount})
            </button>`
          : ""
      }
    </div>

    <div class="bt-tabs">
      <button class="capsule-btn ${st.tidyOpts.mode === "by_type" ? "active" : ""}" data-action="bt-tidy-mode" data-mode="by_type">按文件类型自动归档</button>
      <button class="capsule-btn ${st.tidyOpts.mode === "by_month" ? "active" : ""}" data-action="bt-tidy-mode" data-mode="by_month">按修改年月 (YYYY-MM) 归档</button>
      <button class="capsule-btn ${st.tidyOpts.mode === "batch_rename" ? "active" : ""}" data-action="bt-tidy-mode" data-mode="batch_rename">可视化批量重命名</button>
    </div>

    ${
      st.tidyOpts.mode === "batch_rename"
        ? `
      <div style="display:grid;grid-template-columns:1fr 1fr 1fr 1fr;gap:8px;margin-bottom:10px;">
        <div><label class="form-label">添加前缀</label><input id="bt-tidy-prefix" class="form-control" value="${escapeHtml(st.tidyOpts.prefix)}" placeholder="如 报销_" /></div>
        <div><label class="form-label">添加后缀</label><input id="bt-tidy-suffix" class="form-control" value="${escapeHtml(st.tidyOpts.suffix)}" placeholder="如 _定稿" /></div>
        <div><label class="form-label">查找文字</label><input id="bt-tidy-find" class="form-control" value="${escapeHtml(st.tidyOpts.find_text)}" /></div>
        <div><label class="form-label">替换为</label><input id="bt-tidy-replace" class="form-control" value="${escapeHtml(st.tidyOpts.replace_text)}" /></div>
      </div>
      <label style="display:inline-flex;align-items:center;gap:6px;margin-bottom:10px;cursor:pointer;">
        <input id="bt-tidy-seq" type="checkbox" ${st.tidyOpts.add_seq ? "checked" : ""} />
        <span>自动添加递增序号前缀 (001_, 002_...)</span>
      </label>
    `
        : ""
    }

    <div style="display:flex;gap:8px;margin-bottom:10px;">
      <button class="btn" data-action="bt-tidy-preview" ${!st.tidyDir ? "disabled" : ""}>生成前后预览对照表</button>
      <button class="btn btn-primary" data-action="bt-tidy-exec" ${
        st.tidyOps.length === 0 || st.busy ? "disabled" : ""
      }>确认执行以上 ${st.tidyOps.length} 项移动/改名（支持一键撤回）</button>
    </div>

    <div style="max-height:240px;overflow-y:auto;border:1px solid var(--border-color);border-radius:6px;padding:6px;">
      ${
        st.tidyOps.length === 0
          ? `<div style="padding:18px;text-align:center;color:var(--text-muted);">点击「生成前后预览对照表」查看将要移动或改名的文件明细，绝不盲目操作。</div>`
          : st.tidyOps
              .map(
                (op) => `
            <div class="bt-list-item">
              <span style="color:var(--text-secondary);">${escapeHtml(op.from_name)}</span>
              <span style="color:var(--accent);font-weight:700;">→ ${escapeHtml(op.to_rel)}</span>
            </div>
          `
              )
              .join("")
      }
    </div>
  `;
}

function renderDiffBody(st: BuiltinToolModalState): string {
  const diffLines = computeLineDiff(st.diffLeft, st.diffRight);
  const added = diffLines.filter((d) => d.kind === "add").length;
  const removed = diffLines.filter((d) => d.kind === "del").length;
  const cjkCount = (st.diffRight.match(/[\u4e00-\u9fff]/g) ?? []).length;

  return `
    <div class="diff-grid">
      <div>
        <label class="form-label">原文（旧版本 / 原合同）</label>
        <textarea id="bt-diff-left" class="form-control" style="min-height:140px;font-family:Consolas,monospace;" placeholder="在此粘贴原文...">${escapeHtml(
          st.diffLeft
        )}</textarea>
      </div>
      <div>
        <label class="form-label">新文（修改后版本）</label>
        <textarea id="bt-diff-right" class="form-control" style="min-height:140px;font-family:Consolas,monospace;" placeholder="在此粘贴修改后的文本...">${escapeHtml(
          st.diffRight
        )}</textarea>
      </div>
    </div>

    <div style="display:flex;align-items:center;justify-content:space-between;margin-bottom:6px;font-size:12px;">
      <div>
        差异统计：<strong style="color:var(--success)">+${added} 行新增</strong> ·
        <strong style="color:var(--danger)">-${removed} 行删除</strong>
      </div>
      <div style="color:var(--text-muted);">
        新文统计：总字符 ${st.diffRight.length} · 汉字 ${cjkCount} · 行数 ${
    st.diffRight ? st.diffRight.split(/\r?\n/).length : 0
  }
      </div>
    </div>

    <div class="diff-output">
      ${
        diffLines.length === 0
          ? `<div style="padding:18px;text-align:center;color:var(--text-muted);">在上方左右框粘贴内容，即时纯本地高亮展示差异。</div>`
          : diffLines
              .map(
                (l) =>
                  `<div class="diff-line ${l.kind}">${
                    l.kind === "add" ? "+ " : l.kind === "del" ? "- " : "  "
                  }${escapeHtml(l.text)}</div>`
              )
              .join("")
      }
    </div>
  `;
}

function renderQrRmbBody(st: BuiltinToolModalState): string {
  const rmbUpper = numberToChineseRmb(st.rmbInput);
  const tsNum = Number(st.tsInput.trim());
  const tsDateStr =
    Number.isFinite(tsNum) && tsNum > 0
      ? new Date(tsNum > 1e12 ? tsNum : tsNum * 1000).toLocaleString("zh-CN")
      : "请输入有效 Unix 时间戳（秒或毫秒）";

  return `
    <div style="display:grid;grid-template-columns:1fr 250px;gap:14px;margin-bottom:14px;">
      <div>
        <label class="form-label">离线二维码内容（内网网址、Wi-Fi、文字均可，100% 不联网）</label>
        <textarea id="bt-qr-input" class="form-control" style="min-height:125px;">${escapeHtml(
          st.qrText
        )}</textarea>
        <div style="display:flex;gap:8px;margin-top:8px;">
          <button class="btn btn-primary" data-action="bt-qr-render">生成 / 刷新预览</button>
          <button class="btn" data-action="bt-qr-save">保存 512px 高清 PNG...</button>
        </div>
      </div>
      <div class="qr-preview-box">
        ${st.qrSvg || `<span style="color:#64748b;font-size:12px;">点击左侧生成二维码</span>`}
      </div>
    </div>

    <div style="display:grid;grid-template-columns:1fr 1fr;gap:12px;">
      <div class="info-kv-box">
        <div class="form-label">报销金额 → 人民币财务大写</div>
        <input id="bt-rmb-input" class="form-control" type="text" value="${escapeHtml(
          st.rmbInput
        )}" placeholder="输入数字金额，如 12345.67" />
        <div style="margin-top:8px;display:flex;align-items:center;justify-content:space-between;gap:6px;">
          <strong style="color:var(--accent);font-size:13.5px;user-select:text;">${escapeHtml(
            rmbUpper
          )}</strong>
          <button class="btn btn-sm" data-action="copy-url" data-url="${escapeHtml(rmbUpper)}">复制</button>
        </div>
      </div>

      <div class="info-kv-box">
        <div class="form-label">Unix 时间戳 ↔ 本地时间速算</div>
        <div style="display:flex;gap:6px;">
          <input id="bt-ts-input" class="form-control" type="text" value="${escapeHtml(st.tsInput)}" />
          <button class="btn btn-sm" data-action="bt-ts-now">当前秒</button>
        </div>
        <div style="margin-top:8px;display:flex;align-items:center;justify-content:space-between;gap:6px;">
          <strong style="user-select:text;">${escapeHtml(tsDateStr)}</strong>
          <button class="btn btn-sm" data-action="copy-url" data-url="${escapeHtml(tsDateStr)}">复制</button>
        </div>
      </div>
    </div>
  `;
}

function renderTemplatesTab(st: BuiltinToolModalState): string {
  const groups = [
    "全部",
    "财务与表格",
    "办公与沟通",
    "AI提示词",
    "编程与开发",
    "影音与图片",
    "系统与排障",
    "自定义模板",
  ];
  const q = st.cmdSearch.trim().toLowerCase();
  const filtered = st.cmdList.filter((c) => {
    if (st.cmdGroup !== "全部" && c.group !== st.cmdGroup) return false;
    if (!q) return true;
    return [c.title, c.group, c.description, c.template]
      .join(" ")
      .toLowerCase()
      .includes(q);
  });

  const selected =
    filtered.find((c) => c.id === st.cmdSelectedId) ?? filtered[0] ?? null;

  const vars = selected ? extractTemplateVars(selected.template) : [];
  const rendered = selected ? renderTemplateString(selected.template, st.cmdVars) : "";

  return `
    <div style="display:flex;gap:8px;align-items:center;margin-bottom:10px;flex-wrap:wrap;">
      <input
        id="bt-cmd-search"
        class="form-control"
        style="max-width:260px;"
        placeholder="搜索模板（如 增值税、XLOOKUP、周报、Git、FFmpeg）..."
        value="${escapeHtml(st.cmdSearch)}"
      />
      <button class="btn btn-sm btn-primary" style="margin-left:auto;" data-action="bt-cmd-toggle-add">
        ${ICONS.plus}<span>${st.cmdAddOpen ? "取消新增" : "新增自定义模板"}</span>
      </button>
    </div>
    <div style="display:flex;gap:5px;flex-wrap:wrap;margin-bottom:10px;">
      ${groups
        .map(
          (g) =>
            `<button class="capsule-btn ${st.cmdGroup === g ? "active" : ""}" data-action="bt-cmd-group" data-group="${escapeHtml(
              g
            )}">${escapeHtml(g)}</button>`
        )
        .join("")}
    </div>

    ${
      st.cmdAddOpen
        ? `
      <div class="info-kv-box" style="border-color:var(--accent);">
        <div style="display:grid;grid-template-columns:1fr 160px;gap:8px;margin-bottom:8px;">
          <input id="bt-cmd-new-title" class="form-control" placeholder="模板标题（如：常用报销邮件回复）" />
          <select id="bt-cmd-new-group" class="form-control">
            <option value="自定义模板">自定义模板</option>
            <option value="财务与表格">财务与表格</option>
            <option value="办公与沟通">办公与沟通</option>
            <option value="AI提示词">AI提示词</option>
            <option value="编程与开发">编程与开发</option>
            <option value="影音与图片">影音与图片</option>
            <option value="系统与排障">系统与排障</option>
          </select>
        </div>
        <textarea id="bt-cmd-new-body" class="form-control" placeholder="模板内容，支持使用 {{变量名:默认值}} 动态填空，例如：您好 {{姓名:张经理}}，附件为 {{月份:12}} 月报表。"></textarea>
        <div style="margin-top:8px;text-align:right;">
          <button class="btn btn-primary" data-action="bt-cmd-save-new">保存到本地模板库</button>
        </div>
      </div>
    `
        : ""
    }

    <div style="display:grid;grid-template-columns:270px 1fr;gap:12px;">
      <div data-scroll-preserve="cmd-list" style="max-height:410px;overflow-y:auto;padding-right:3px;">
        ${
          filtered.length === 0
            ? `<div style="padding:20px;text-align:center;color:var(--text-muted);">未找到匹配模板</div>`
            : filtered
                .map(
                  (c) => `
          <div
            class="bt-list-item"
            style="cursor:pointer;${
              selected?.id === c.id
                ? "border-color:var(--accent);background:var(--bg-selected);"
                : ""
            }"
            data-action="bt-cmd-select"
            data-id="${escapeHtml(c.id)}"
          >
            <div style="min-width:0;flex:1;">
              <div style="font-weight:600;line-height:1.35;">${highlightText(
                c.title,
                st.cmdSearch
              )}</div>
              <div style="font-size:11px;color:var(--text-muted);margin-top:2px;">${escapeHtml(
                c.group
              )}</div>
            </div>
            ${
              c.is_custom
                ? `<button class="btn btn-sm" data-action="bt-cmd-del" data-id="${escapeHtml(
                    c.id
                  )}">删</button>`
                : ""
            }
          </div>
        `
                )
                .join("")
        }
      </div>

      <div data-scroll-preserve="cmd-detail" style="max-height:410px;overflow-y:auto;padding-right:4px;">
        ${
          selected
            ? `
          <div style="display:flex;align-items:center;gap:6px;margin-bottom:4px;">
            <span class="pill pill-atlas-linked">${escapeHtml(selected.group)}</span>
            <span style="font-weight:700;font-size:14.5px;">${escapeHtml(selected.title)}</span>
          </div>
          <div style="font-size:12px;color:var(--text-secondary);margin-bottom:10px;">${escapeHtml(
            selected.description
          )}</div>
          ${
            vars.length > 0
              ? `<div class="info-kv-box">
                  <div class="form-label">填写变量自动拼装（实时生效）</div>
                  <div style="display:grid;grid-template-columns:1fr 1fr;gap:8px;margin-top:5px;">
                    ${vars
                      .map(
                        (v) => `
                      <div>
                        <label class="form-label">${escapeHtml(v.key)}</label>
                        <input
                          class="form-control bt-cmd-var-input"
                          data-var-key="${escapeHtml(v.key)}"
                          value="${escapeHtml(
                            st.cmdVars[v.key] !== undefined ? st.cmdVars[v.key] : v.def
                          )}"
                        />
                      </div>
                    `
                      )
                      .join("")}
                  </div>
                </div>`
              : ""
          }
          <div class="form-label">生成结果（一键复制直接使用）</div>
          <pre class="code-block" style="white-space:pre-wrap;margin-bottom:10px;line-height:1.55;">${escapeHtml(
            rendered
          )}</pre>
          <button class="btn btn-primary" data-action="copy-url" data-url="${escapeHtml(
            rendered
          )}">${ICONS.copy}<span>一键复制生成结果</span></button>
        `
            : `<div class="empty-state">请从左侧选择一个模板</div>`
        }
      </div>
    </div>
  `;
}

function renderGlossaryTab(st: BuiltinToolModalState): string {
  const cats = ["全部", "办公与财务", "文件与影音", "电脑与硬件", "网络与安全", "编程与开发", "AI与大模型"];
  const q = st.glossarySearch.trim().toLowerCase();
  const filtered = st.glossaryList.filter((item) => {
    if (st.glossaryCat !== "全部" && item.category !== st.glossaryCat) return false;
    if (!q) return true;
    return [
      item.term,
      item.translation,
      item.category,
      item.explanation,
      item.example,
      item.url_label,
    ]
      .join(" ")
      .toLowerCase()
      .includes(q);
  });

  return `
    <div style="display:flex;gap:8px;align-items:center;margin-bottom:8px;flex-wrap:wrap;">
      <input
        id="bt-gloss-search"
        class="form-control"
        style="max-width:270px;"
        placeholder="搜英文缩写或中文词（如 EXIF、ROI、专票、DNS、MCP）..."
        value="${escapeHtml(st.glossarySearch)}"
      />
      <button class="btn btn-sm btn-primary" style="margin-left:auto;" data-action="bt-gloss-toggle-add">
        ${ICONS.plus}<span>${st.glossaryAddOpen ? "取消新增" : "新增名词解释"}</span>
      </button>
    </div>
    <div style="display:flex;gap:5px;flex-wrap:wrap;margin-bottom:10px;">
      ${cats
        .map(
          (c) =>
            `<button class="capsule-btn ${st.glossaryCat === c ? "active" : ""}" data-action="bt-gloss-cat" data-cat="${escapeHtml(
              c
            )}">${escapeHtml(c)}</button>`
        )
        .join("")}
    </div>

    ${
      st.glossaryAddOpen
        ? `
      <div class="info-kv-box" style="border-color:var(--accent);">
        <div style="display:grid;grid-template-columns:1fr 1fr 130px;gap:8px;margin-bottom:8px;">
          <input id="bt-gloss-term" class="form-control" placeholder="英文/术语名（如：VPN / SLA）" />
          <input id="bt-gloss-trans" class="form-control" placeholder="中文翻译（如：虚拟专用网络）" />
          <select id="bt-gloss-cat-sel" class="form-control">
            <option value="办公与财务">办公与财务</option>
            <option value="文件与影音">文件与影音</option>
            <option value="电脑与硬件">电脑与硬件</option>
            <option value="网络与安全">网络与安全</option>
            <option value="编程与开发">编程与开发</option>
            <option value="AI与大模型">AI与大模型</option>
          </select>
        </div>
        <textarea id="bt-gloss-exp" class="form-control" style="min-height:50px;margin-bottom:8px;" placeholder="大白话解释（一句话说明它是干嘛的）..."></textarea>
        <div style="display:grid;grid-template-columns:1fr 1fr auto;gap:8px;">
          <input id="bt-gloss-url" class="form-control" placeholder="参考官网/常用网址（可选 https://...）" />
          <input id="bt-gloss-url-label" class="form-control" placeholder="网址标题（如：国税局查验平台）" />
          <button class="btn btn-primary" data-action="bt-gloss-save-new">保存收藏</button>
        </div>
      </div>
    `
        : ""
    }

    <div data-scroll-preserve="gloss-list" style="max-height:410px;overflow-y:auto;padding-right:4px;">
      ${
        filtered.length === 0
          ? `<div class="empty-state">没有匹配的名词解释，试试更换关键词或点击右上角自己收藏一条！</div>`
          : filtered
              .map(
                (item) => `
          <div class="bt-list-item" style="flex-direction:column;align-items:stretch;gap:5px;padding:10px 12px;">
            <div style="display:flex;align-items:center;justify-content:space-between;gap:8px;flex-wrap:wrap;">
              <div style="display:flex;align-items:center;gap:7px;flex-wrap:wrap;">
                <strong style="font-size:13.5px;color:var(--text-primary);">${highlightText(
                  item.term,
                  st.glossarySearch
                )}</strong>
                <span class="pill pill-atlas-linked">${highlightText(
                  item.translation,
                  st.glossarySearch
                )}</span>
                <span class="pill" style="background:var(--bg-subtle);color:var(--text-muted);">${escapeHtml(
                  item.category
                )}</span>
              </div>
              <div style="display:flex;gap:5px;align-items:center;">
                ${
                  item.url
                    ? `<button
                        class="btn btn-sm"
                        data-action="open-url"
                        data-url="${escapeHtml(item.url)}"
                        title="${escapeHtml(item.url)}"
                      >${ICONS.globe}<span>${escapeHtml(item.url_label || "权威参考")}</span></button>
                      <button
                        class="btn btn-sm"
                        data-action="copy-url"
                        data-url="${escapeHtml(item.url)}"
                        title="复制网址"
                      >${ICONS.copy}</button>`
                    : ""
                }
                ${
                  item.is_custom
                    ? `<button class="btn btn-sm" data-action="bt-gloss-del" data-id="${escapeHtml(
                        item.id
                      )}">删</button>`
                    : ""
                }
              </div>
            </div>
            <div style="font-size:12.5px;color:var(--text-primary);line-height:1.55;">
              ${highlightText(item.explanation, st.glossarySearch)}
            </div>
            ${
              item.example
                ? `<div style="font-size:11.5px;color:var(--text-muted);">
                    场景：${highlightText(item.example, st.glossarySearch)}
                  </div>`
                : ""
            }
          </div>
        `
              )
              .join("")
      }
    </div>
  `;
}

function renderSiteVaultBody(st: BuiltinToolModalState): string {
  const vault = st.vault;
  if (!vault) {
    return `<div class="empty-state">正在加载本地加密网站密码箱...</div>`;
  }

  // Master password lock screen
  if (vault.locked) {
    const savedCount = vault.sites.filter((s) => s.has_credential).length;
    return `
      <div style="max-width:380px;margin:34px auto;text-align:center;">
        <div style="width:52px;height:52px;border-radius:14px;background:var(--accent-soft);color:var(--accent);display:inline-flex;align-items:center;justify-content:center;margin-bottom:12px;">
          ${ICONS.shield}
        </div>
        <h3 style="font-size:16px;margin-bottom:6px;">本地 AES-256 密码箱已锁定</h3>
        <p style="font-size:12.5px;color:var(--text-secondary);margin-bottom:16px;">
          当前已加密托管 <strong>${savedCount}</strong> 个网站的登录凭据，请输入您的本地主密码解锁（纯离线校验，绝不联网）。
        </p>
        <div style="display:flex;gap:8px;">
          <input id="bt-vault-unlock-input" class="form-control" type="password" placeholder="输入主密码..." />
          <button class="btn btn-primary" data-action="bt-vault-unlock">解锁</button>
        </div>
      </div>
    `;
  }

  const cats = ["全部", "游戏与Mod", "开源与开发", "软件与安全", "AI与工具", "设计与效率", "自定义网站"];
  const q = st.vaultSearch.trim().toLowerCase();
  const savedCount = vault.sites.filter((s) => s.has_credential).length;
  const filtered = vault.sites.filter((s) => {
    if (st.vaultOnlyWithCred && !s.has_credential) return false;
    if (st.vaultCat !== "全部" && s.category !== st.vaultCat) return false;
    if (!q) return true;
    return [s.name, s.category, s.url, s.description, s.username, s.note]
      .join(" ")
      .toLowerCase()
      .includes(q);
  });

  const selected =
    filtered.find((s) => s.id === st.vaultSelectedId) ?? filtered[0] ?? null;

  return `
    <div style="display:flex;gap:8px;align-items:center;margin-bottom:8px;flex-wrap:wrap;">
      <input
        id="bt-vault-search"
        class="form-control"
        style="max-width:240px;"
        placeholder="搜网站名或网址（如 N网、GitHub、SteamDB）..."
        value="${escapeHtml(st.vaultSearch)}"
      />
      <button
        class="capsule-btn check-toggle ${st.vaultOnlyWithCred ? "active" : ""}"
        data-action="bt-vault-toggle-only-cred"
      >
        ${renderGlyph("key", 13, "precision")}<span>仅看已存账号 (${savedCount})</span>
      </button>
      <div style="margin-left:auto;display:flex;gap:6px;flex-wrap:wrap;">
        <button class="btn btn-sm" data-action="bt-vault-export" title="导出加密 .tsvault 单文件用于换电脑迁移">${renderGlyph("upload", 13, "precision")}<span>导出 .tsvault</span></button>
        <button class="btn btn-sm" data-action="bt-vault-import" title="导入加密 .tsvault 备份">${renderGlyph("download", 13, "precision")}<span>导入</span></button>
        <button class="btn btn-sm" data-action="bt-vault-toggle-master-panel">
          ${renderGlyph("lock", 13, "precision")}<span>${vault.has_master_password ? "主密码设置" : "设主密码锁"}</span>
        </button>
        ${
          vault.has_master_password
            ? `<button class="btn btn-sm" data-action="bt-vault-lock">立即上锁</button>`
            : ""
        }
        <button class="btn btn-sm btn-primary" data-action="bt-vault-toggle-add">
          ${ICONS.plus}<span>${st.vaultAddSiteOpen ? "取消" : "添加网站"}</span>
        </button>
      </div>
    </div>

    <div style="display:flex;gap:5px;flex-wrap:wrap;margin-bottom:10px;">
      ${cats
        .map(
          (c) =>
            `<button class="capsule-btn ${st.vaultCat === c ? "active" : ""}" data-action="bt-vault-cat" data-cat="${escapeHtml(
              c
            )}">${escapeHtml(c)}</button>`
        )
        .join("")}
    </div>

    ${
      st.vaultMasterPanelOpen
        ? `
      <div class="info-kv-box" style="border-color:var(--accent);">
        <div class="form-label">
          <span>本地 AES-256-GCM 加密主密码设置（留空点击保存则切回本机快捷加密免输模式）</span>
        </div>
        <div style="display:flex;gap:8px;margin-top:6px;">
          <input id="bt-vault-new-master" class="form-control" type="password" placeholder="输入新的主密码（留空则取消主密码）..." />
          <button class="btn btn-primary" data-action="bt-vault-save-master">应用设置</button>
        </div>
      </div>
    `
        : ""
    }

    ${
      st.vaultAddSiteOpen
        ? `
      <div class="info-kv-box" style="border-color:var(--accent);">
        <div style="display:grid;grid-template-columns:1fr 140px;gap:8px;margin-bottom:8px;">
          <input id="bt-vault-new-name" class="form-control" placeholder="网站名称（如：B站 / Pixiv / 公司后台）" />
          <select id="bt-vault-new-cat" class="form-control">
            <option value="自定义网站">自定义网站</option>
            <option value="游戏与Mod">游戏与Mod</option>
            <option value="开源与开发">开源与开发</option>
            <option value="软件与安全">软件与安全</option>
            <option value="AI与工具">AI与工具</option>
            <option value="设计与效率">设计与效率</option>
          </select>
        </div>
        <div style="display:grid;grid-template-columns:1fr 1fr auto;gap:8px;">
          <input id="bt-vault-new-url" class="form-control" placeholder="网址（https://...）" />
          <input id="bt-vault-new-desc" class="form-control" placeholder="一句话简介（可选）" />
          <button class="btn btn-primary" data-action="bt-vault-save-site">添加</button>
        </div>
      </div>
    `
        : ""
    }

    <div style="display:grid;grid-template-columns:285px 1fr;gap:12px;">
      <div data-scroll-preserve="vault-list" style="max-height:400px;overflow-y:auto;padding-right:3px;">
        ${
          filtered.length === 0
            ? `<div style="padding:20px;text-align:center;color:var(--text-muted);">未找到匹配网站</div>`
            : filtered
                .map(
                  (s) => `
          <div
            class="bt-list-item"
            style="cursor:pointer;${
              selected?.id === s.id
                ? "border-color:var(--accent);background:var(--bg-selected);"
                : ""
            }"
            data-action="bt-vault-select"
            data-id="${escapeHtml(s.id)}"
          >
            <div style="min-width:0;flex:1;">
              <div style="display:flex;align-items:center;gap:5px;">
                <span style="font-weight:600;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;">${highlightText(
                  s.name,
                  st.vaultSearch
                )}</span>
                ${
                  s.has_credential
                    ? `<span class="pill pill-atlas-linked" title="已保存加密账号/密码">${renderGlyph("key", 12, "precision")}</span>`
                    : ""
                }
              </div>
              <div style="font-size:11px;color:var(--text-muted);overflow:hidden;text-overflow:ellipsis;white-space:nowrap;margin-top:2px;">
                ${escapeHtml(s.category)} · ${escapeHtml(s.url.replace(/^https?:\/\//, ""))}
              </div>
            </div>
            <button
              class="icon-act-btn"
              data-action="open-url"
              data-url="${escapeHtml(s.url)}"
              title="在浏览器打开 ${escapeHtml(s.name)}"
            >${ICONS.globe}</button>
          </div>
        `
                )
                .join("")
        }
      </div>

      <div data-scroll-preserve="vault-detail" style="max-height:400px;overflow-y:auto;padding-right:4px;">
        ${
          selected
            ? `
          <div style="display:flex;align-items:flex-start;justify-content:space-between;gap:8px;margin-bottom:8px;">
            <div>
              <div style="display:flex;align-items:center;gap:6px;">
                <strong style="font-size:15px;">${escapeHtml(selected.name)}</strong>
                <span class="pill" style="background:var(--bg-subtle);color:var(--text-secondary);">${escapeHtml(
                  selected.category
                )}</span>
              </div>
              <div style="font-size:12px;color:var(--text-secondary);margin-top:3px;">
                ${escapeHtml(selected.description)}
              </div>
            </div>
            <div style="display:flex;gap:5px;flex-shrink:0;">
              <button class="btn btn-sm btn-primary" data-action="open-url" data-url="${escapeHtml(
                selected.url
              )}">${ICONS.globe}<span>打开网站</span></button>
              <button class="btn btn-sm" data-action="copy-url" data-url="${escapeHtml(
                selected.url
              )}" title="复制网址">${ICONS.copy}</button>
              ${
                selected.is_custom
                  ? `<button class="btn btn-sm" style="color:var(--danger);" data-action="bt-vault-del-site" data-id="${escapeHtml(
                      selected.id
                    )}">删站</button>`
                  : ""
              }
            </div>
          </div>

          <div class="info-kv-box" style="border-color:rgba(0,122,255,0.28);">
            <div class="form-label" style="margin-bottom:8px;">
              <span class="inline-ico-text">${renderGlyph("key", 14, "precision")}<span>专属本地加密账号密码（AES-256-GCM 密文存于 data/site_vault.enc.json）</span></span>
              ${
                selected.updated_at
                  ? `<span style="font-weight:400;color:var(--text-muted);">更新于 ${escapeHtml(
                      selected.updated_at
                    )}</span>`
                  : ""
              }
            </div>

            <div class="form-group">
              <label class="form-label"><span>登录账号 / 邮箱 / 用户名</span></label>
              <div style="display:flex;gap:6px;">
                <input
                  id="bt-vault-cred-user"
                  class="form-control"
                  type="text"
                  placeholder="输入该网站的登录邮箱或用户名..."
                  value="${escapeHtml(selected.username)}"
                />
                <button
                  class="btn btn-sm"
                  data-action="copy-url"
                  data-url="${escapeHtml(selected.username)}"
                  ${!selected.username ? "disabled" : ""}
                >复制账号</button>
              </div>
            </div>

            <div class="form-group">
              <label class="form-label"><span>登录密码</span></label>
              <div style="display:flex;gap:6px;">
                <input
                  id="bt-vault-cred-pass"
                  class="form-control"
                  type="${st.vaultShowPwd ? "text" : "password"}"
                  placeholder="输入或右侧一键生成强密码..."
                  value="${escapeHtml(selected.password)}"
                />
                <button class="btn btn-sm" data-action="bt-vault-toggle-pwd">
                  ${st.vaultShowPwd ? "隐藏" : "显示"}
                </button>
                <button class="btn btn-sm" data-action="bt-vault-gen-pwd" title="离线随机生成 16 位高强度密码">
                  ${renderGlyph("dice", 13, "precision")}<span>生成</span>
                </button>
                <button
                  class="btn btn-sm"
                  data-action="copy-secret"
                  data-val="${escapeHtml(selected.password)}"
                  ${!selected.password ? "disabled" : ""}
                  title="复制密码并在 30 秒后自动清空剪贴板"
                >安全复制</button>
              </div>
            </div>

            <div class="form-group">
              <label class="form-label">
                <span class="inline-ico-text">${renderGlyph("shield", 14, "precision")}<span>离线 2FA 动态验证器（TOTP Base32 密钥，可选）</span></span>
                ${
                  selected.totp_code
                    ? `<button class="totp-code-pill" data-action="copy-secret" data-val="${escapeHtml(
                        selected.totp_code
                      )}" title="点击复制 6 位实时验证码（30秒自毁）">
                        <span>${escapeHtml(selected.totp_code.slice(0, 3))} ${escapeHtml(
                          selected.totp_code.slice(3)
                        )}</span>
                        <small>${selected.totp_remaining}s</small>
                      </button>`
                    : ""
                }
              </label>
              <input
                id="bt-vault-cred-totp"
                class="form-control"
                type="text"
                style="font-family:var(--font-mono);font-size:12.5px;"
                placeholder="粘贴 GitHub / N网 / Steam 开启 2FA 时的 Base32 密钥（如 JBSWY3DPEHPK3PXP）"
                value="${escapeHtml(selected.totp_secret || "")}"
              />
            </div>

            <div class="form-group">
              <label class="form-label"><span>2FA 恢复码 / 绑定方式 / 备注</span></label>
              <textarea
                id="bt-vault-cred-note"
                class="form-control"
                style="min-height:66px;"
                placeholder="例如：Google 账号快捷登录 / 2FA 备用恢复码 / 会员到期日..."
              >${escapeHtml(selected.note)}</textarea>
            </div>

            <div style="display:flex;justify-content:space-between;align-items:center;">
              <button
                class="btn btn-sm"
                style="color:var(--danger);"
                data-action="bt-vault-clear-cred"
                data-id="${escapeHtml(selected.id)}"
                ${!selected.has_credential ? "disabled" : ""}
              >清空此站凭据</button>
              <button
                class="btn btn-primary"
                data-action="bt-vault-save-cred"
                data-id="${escapeHtml(selected.id)}"
              >加密保存账号密码</button>
            </div>
          </div>
        `
            : `<div class="empty-state">请从左侧选择一个网站</div>`
        }
      </div>
    </div>
  `;
}

function renderCryptoLockBody(st: BuiltinToolModalState): string {
  const expected = st.cryptoExpectedHash.trim().toLowerCase();
  return `
    <div style="display:flex;gap:8px;margin-bottom:12px;">
      <button class="capsule-btn ${st.cryptoTab === "hash" ? "active" : ""}" data-action="bt-crypto-tab" data-tab="hash">
        ${renderGlyph("shield", 14, "precision")}<span>文件防篡改哈希校验 (MD5 / SHA-256 / SHA-512)</span>
      </button>
      <button class="capsule-btn ${st.cryptoTab === "lock" ? "active" : ""}" data-action="bt-crypto-tab" data-tab="lock">
        ${renderGlyph("lock", 14, "precision")}<span>AES-256-GCM 离线文件加解密 (.tslock)</span>
      </button>
    </div>

    ${
      st.cryptoTab === "hash"
        ? `
      <div style="display:flex;gap:8px;align-items:center;margin-bottom:10px;flex-wrap:wrap;">
        <button class="btn btn-primary" data-action="bt-crypto-pick-hash" ${st.busy ? "disabled" : ""}>
          ${st.busy ? "计算中…" : "选择文件计算哈希…"}
        </button>
        <input
          id="bt-crypto-expected"
          class="form-control"
          style="flex:1;min-width:260px;font-family:var(--font-mono);font-size:12px;"
          placeholder="可选：粘贴官网公布的 MD5 / SHA-256 哈希值自动比对是否一致…"
          value="${escapeHtml(st.cryptoExpectedHash)}"
        />
      </div>
      ${
        st.cryptoHashResults.length === 0
          ? `<div class="empty-state">选择任意安装包、压缩包或镜像文件，纯离线秒算 MD5 / SHA-256 / SHA-512 指纹</div>`
          : `<div style="display:flex;flex-direction:column;gap:8px;max-height:380px;overflow-y:auto;">
              ${st.cryptoHashResults
                .map((r) => {
                  const matched =
                    expected.length >= 16 &&
                    (r.md5 === expected || r.sha256 === expected || r.sha512 === expected);
                  const mismatched = expected.length >= 16 && !matched;
                  return `
                  <div class="info-kv-box" style="${
                    matched
                      ? "border-color:#22c55e;background:rgba(34,197,94,0.06);"
                      : mismatched
                        ? "border-color:#ef4444;background:rgba(239,68,68,0.06);"
                        : ""
                  }">
                    <div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:6px;">
                      <strong>${escapeHtml(r.file_name)}</strong>
                      ${
                        matched
                          ? `<span class="pill" style="background:#22c55e;color:#fff;">${renderGlyph("check", 12, "precision")}<span>哈希完全一致</span></span>`
                          : mismatched
                            ? `<span class="pill" style="background:#ef4444;color:#fff;">${ICONS.warning}<span>哈希不匹配</span></span>`
                            : `<span style="font-size:11.5px;color:var(--text-muted);">${(r.size_bytes / 1024).toFixed(1)} KB</span>`
                      }
                    </div>
                    <div class="kv-row"><span class="kv-key">MD5</span><span class="kv-val" style="font-family:var(--font-mono);font-size:11.5px;">${r.md5}</span><button class="btn btn-sm" data-action="copy-url" data-url="${r.md5}">复制</button></div>
                    <div class="kv-row"><span class="kv-key">SHA-256</span><span class="kv-val" style="font-family:var(--font-mono);font-size:11.5px;">${r.sha256}</span><button class="btn btn-sm" data-action="copy-url" data-url="${r.sha256}">复制</button></div>
                    <div class="kv-row"><span class="kv-key">SHA-512</span><span class="kv-val" style="font-family:var(--font-mono);font-size:11px;word-break:break-all;">${r.sha512}</span><button class="btn btn-sm" data-action="copy-url" data-url="${r.sha512}">复制</button></div>
                  </div>
                `;
                })
                .join("")}
            </div>`
      }
    `
        : `
      <div class="info-kv-box">
        <div class="form-group">
          <label class="form-label"><span>目标文件（加密任意文件生成 .tslock，或选择 .tslock 解密还原）</span></label>
          <div style="display:flex;gap:8px;">
            <input id="bt-crypto-file" class="form-control" readonly value="${escapeHtml(st.cryptoTargetFile)}" placeholder="点击右侧选择文件…" />
            <button class="btn" data-action="bt-crypto-pick-lock">选择文件…</button>
          </div>
        </div>
        <div class="form-group">
          <label class="form-label"><span>加密 / 解密口令（AES-256-GCM + 60,000 轮 SHA-256 KDF，至少 4 位）</span></label>
          <input id="bt-crypto-pwd" class="form-control" type="password" value="${escapeHtml(st.cryptoPassword)}" placeholder="输入加密或解密口令…" />
        </div>
        <div style="display:flex;gap:8px;">
          <button class="btn btn-primary" data-action="bt-crypto-encrypt" ${st.busy ? "disabled" : ""}>${renderGlyph("lock", 14, "precision")}<span>离线加密 (.tslock)</span></button>
          <button class="btn" data-action="bt-crypto-decrypt" ${st.busy ? "disabled" : ""}>${renderGlyph("unlock", 14, "precision")}<span>离线解密还原</span></button>
        </div>
        ${
          st.cryptoResult
            ? `<div style="margin-top:12px;padding:10px 12px;border-radius:10px;background:var(--accent-soft);display:flex;justify-content:space-between;align-items:center;gap:8px;">
                <span class="inline-ico-text" style="font-size:12.5px;">${renderGlyph("check", 14, "precision")}<span>${escapeHtml(st.cryptoResult.summary)}</span></span>
                <button class="btn btn-sm" data-action="reveal-local-path" data-path="${escapeHtml(st.cryptoResult.output_path)}">${ICONS.folder}<span>打开位置</span></button>
              </div>`
            : ""
        }
      </div>
    `
    }
  `;
}

function renderSaveShelfBody(st: BuiltinToolModalState): string {
  return `
    <div style="display:flex;align-items:center;justify-content:space-between;margin-bottom:10px;">
      <span style="font-size:12px;color:var(--text-secondary);">
        自动探测本机常用软件配置与热门单机游戏存档路径，支持一键打时间戳 ZIP 快照与随时回档。
      </span>
      <button class="btn btn-primary" data-action="bt-save-add-custom">
        ${ICONS.plus}<span>添加自定义配置/存档目录...</span>
      </button>
    </div>

    <div data-scroll-preserve="save-list" style="max-height:390px;overflow-y:auto;">
      ${st.saveTargets
        .map((t) => {
          const isExp = st.saveExpandedId === t.id;
          return `
          <div class="bt-list-item" style="flex-direction:column;align-items:stretch;${
            t.exists ? "border-color:rgba(37,99,235,0.4);background:var(--atlas-lit-bg);" : ""
          }">
            <div style="display:flex;align-items:center;justify-content:space-between;gap:8px;">
              <div style="min-width:0;flex:1;">
                <div style="display:flex;align-items:center;gap:6px;">
                  <strong>${escapeHtml(t.name)}</strong>
                  <span class="pill ${t.exists ? "pill-atlas-linked" : ""}" style="${
            t.exists ? "" : "background:var(--bg-subtle);color:var(--text-muted);"
          }">${t.exists ? "本机已检测到" : "本机未找到"}</span>
                  <span class="pill" style="background:var(--bg-subtle);color:var(--text-secondary);">${escapeHtml(
                    t.kind
                  )}</span>
                </div>
                <div style="font-size:11px;color:var(--text-muted);word-break:break-all;margin-top:2px;">
                  ${escapeHtml(t.path)}
                </div>
              </div>
              <div style="display:flex;gap:5px;flex-shrink:0;">
                <button
                  class="btn btn-sm btn-primary"
                  data-action="bt-save-snap"
                  data-id="${escapeHtml(t.id)}"
                  ${!t.exists || st.busy ? "disabled" : ""}
                >立即打快照</button>
                <button
                  class="btn btn-sm"
                  data-action="bt-save-toggle-history"
                  data-id="${escapeHtml(t.id)}"
                >历史快照 (${t.snapshot_count})</button>
              </div>
            </div>
            ${
              isExp
                ? `<div style="margin-top:8px;padding-top:8px;border-top:1px solid var(--border-color);">
                    ${
                      st.saveSnapshots.length === 0
                        ? `<span style="font-size:11.5px;color:var(--text-muted);">暂无历史快照，点击上方「立即打快照」即可生成 ZIP 备份。</span>`
                        : st.saveSnapshots
                            .map(
                              (sf) => `
                          <div style="display:flex;align-items:center;justify-content:space-between;padding:4px 0;font-size:12px;">
                            <span class="inline-ico-text">${renderGlyph("zip", 14, "precision")}<span>${escapeHtml(sf.file_name)} <small style="color:var(--text-muted)">(${escapeHtml(
                                sf.formatted_size
                              )})</small></span></span>
                            <button
                              class="btn btn-sm"
                              data-action="bt-save-restore"
                              data-zip="${escapeHtml(sf.full_path)}"
                              data-target="${escapeHtml(t.path)}"
                            >一键回档还原</button>
                          </div>
                        `
                            )
                            .join("")
                    }
                  </div>`
                : ""
            }
          </div>
        `;
        })
        .join("")}
    </div>
  `;
}

function renderPathGuardBody(st: BuiltinToolModalState): string {
  return `
    <div class="bt-tabs">
      <button class="capsule-btn ${st.diagTab === "path" ? "active" : ""}" data-action="bt-diag-tab" data-tab="path">
        环境变量 PATH 体检
      </button>
      <button class="capsule-btn ${st.diagTab === "ports" ? "active" : ""}" data-action="bt-diag-tab" data-tab="ports">
        本机端口占用雷达 (${st.ports.length})
      </button>
      <button class="capsule-btn ${st.diagTab === "hosts" ? "active" : ""}" data-action="bt-diag-tab" data-tab="hosts">
        Hosts 方案查看与管理
      </button>
    </div>

    ${
      st.diagTab === "path"
        ? renderPathTab(st)
        : st.diagTab === "ports"
        ? renderPortsTab(st)
        : renderHostsTab(st)
    }
  `;
}

function renderPathTab(st: BuiltinToolModalState): string {
  const rep = st.pathReport;
  if (!rep) return `<div class="empty-state">正在读取本机 PATH 环境变量...</div>`;
  return `
    <div style="display:flex;align-items:center;justify-content:space-between;margin-bottom:10px;">
      <div>
        共 <strong>${rep.entries.length}</strong> 条路径 ·
        <strong style="color:var(--danger)">失效死链 ${rep.dead_count} 条</strong> ·
        <strong style="color:var(--warning)">重复项 ${rep.duplicate_count} 条</strong>
      </div>
      <div style="display:flex;gap:6px;">
        <button class="btn btn-sm" data-action="bt-diag-refresh-path">重新体检</button>
        <button class="btn btn-sm btn-primary" data-action="bt-diag-clean-path">
          一键清理用户 PATH 死链与重复项（自动备份）
        </button>
      </div>
    </div>
    <div data-scroll-preserve="diag-list" style="max-height:330px;overflow-y:auto;">
      ${rep.entries
        .map(
          (e) => `
        <div class="bt-list-item">
          <span style="font-family:Consolas,monospace;word-break:break-all;">${escapeHtml(e.raw)}</span>
          <div style="display:flex;gap:4px;flex-shrink:0;">
            <span class="pill" style="background:var(--bg-subtle);color:var(--text-secondary);">${
              e.scope === "user" ? "用户" : "系统"
            }</span>
            ${
              !e.exists
                ? `<span class="pill" style="background:var(--danger-bg);color:var(--danger);">死链不存在</span>`
                : ""
            }
            ${
              e.is_duplicate
                ? `<span class="pill pill-unbound">重复</span>`
                : ""
            }
          </div>
        </div>
      `
        )
        .join("")}
    </div>
  `;
}

function renderPortsTab(st: BuiltinToolModalState): string {
  const q = st.portFilter.trim().toLowerCase();
  const list = st.ports.filter(
    (p) =>
      !q ||
      String(p.port).includes(q) ||
      p.process_name.toLowerCase().includes(q) ||
      String(p.pid).includes(q)
  );
  return `
    <div style="display:flex;gap:8px;margin-bottom:10px;">
      <input id="bt-port-filter" class="form-control" placeholder="按端口号、进程名或 PID 筛选（如 8080、node、nginx）..." value="${escapeHtml(
        st.portFilter
      )}" />
      <button class="btn" data-action="bt-diag-refresh-ports">${ICONS.refresh}<span>刷新端口</span></button>
    </div>
    <div data-scroll-preserve="diag-list" style="max-height:330px;overflow-y:auto;">
      ${
        list.length === 0
          ? `<div class="empty-state">无匹配的监听端口</div>`
          : list
              .map(
                (p) => `
            <div class="bt-list-item">
              <div>
                <span class="pill pill-atlas-linked">${escapeHtml(p.protocol)} :${p.port}</span>
                <strong style="margin-left:8px;">${escapeHtml(p.process_name)}</strong>
                <span style="color:var(--text-muted);margin-left:6px;">PID ${p.pid} · ${escapeHtml(
                  p.local_address
                )}</span>
              </div>
              <button
                class="btn btn-sm"
                style="color:var(--danger);"
                data-action="bt-diag-kill-pid"
                data-pid="${p.pid}"
                ${p.pid <= 4 ? "disabled" : ""}
              >结束进程</button>
            </div>
          `
              )
              .join("")
      }
    </div>
  `;
}

function renderHostsTab(st: BuiltinToolModalState): string {
  return `
    <div style="display:flex;align-items:center;justify-content:space-between;gap:8px;margin-bottom:8px;flex-wrap:wrap;">
      <div style="display:flex;gap:6px;flex-wrap:wrap;">
        <button class="btn btn-sm" data-action="bt-hosts-reload">读取系统当前 hosts</button>
        ${st.hostsProfiles
          .map(
            (hp) =>
              `<button class="capsule-btn" data-action="bt-hosts-load-profile" data-id="${escapeHtml(
                hp.id
              )}">${escapeHtml(hp.name)}</button>`
          )
          .join("")}
      </div>
      <div style="display:flex;gap:6px;">
        <button class="btn btn-sm" data-action="bt-hosts-save-profile">存为新方案</button>
        <button class="btn btn-sm btn-primary" data-action="bt-hosts-apply">应用写入系统 hosts</button>
      </div>
    </div>
    <textarea id="bt-hosts-textarea" class="form-control" style="min-height:290px;font-family:Consolas,monospace;font-size:12px;">${escapeHtml(
      st.hostsContent
    )}</textarea>
  `;
}
