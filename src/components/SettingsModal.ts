import { ICONS, escapeHtml, renderGlyph } from "../icons";
import type { AppConfig, StorageInfo } from "../types";

export const DEFAULT_BLACKLIST_PATTERNS: string[] = [
  "unins*.exe",
  "uninstall*.exe",
  "setup*.exe",
  "install*.exe",
  "msiexec.exe",
  "update*.exe",
  "updater*.exe",
  "crash*.exe",
  "reporter*.exe",
  "helper*.exe",
  "elevate*.exe",
  "launcher_helper*.exe",
  "7zG.exe",
  "console*.exe",
  "vc_redist*.exe",
  "dxsetup*.exe",
  "dotnet*.exe",
];

export interface SettingsDraft {
  scan_dirs: string[];
  max_scan_depth: number;
  max_exes_per_dir: number;
  hide_runtimes: boolean;
  minimize_to_tray: boolean;
  icon_style: "precision" | "squircle";
  blacklist_text: string;
}

export function createSettingsDraft(cfg: AppConfig): SettingsDraft {
  return {
    scan_dirs: [...cfg.scan_dirs],
    max_scan_depth: cfg.max_scan_depth,
    max_exes_per_dir: cfg.max_exes_per_dir,
    hide_runtimes: cfg.hide_runtimes,
    minimize_to_tray: Boolean(cfg.minimize_to_tray),
    icon_style: cfg.icon_style === "squircle" ? "squircle" : "precision",
    blacklist_text: cfg.exe_blacklist.join("\n"),
  };
}

export function renderSettingsModal(
  draft: SettingsDraft | null,
  storage: StorageInfo
): string {
  if (!draft) return "";

  return `
    <div class="modal-overlay">
      <div class="modal-card" style="width:580px;">
        <div class="modal-header">
          <span>扫描目录与便携规则设置</span>
          <button class="icon-act-btn" data-action="close-settings">${ICONS.close}</button>
        </div>

        <div class="modal-body">
          <div class="info-kv-box">
            <div class="kv-row">
              <span class="kv-key">当前数据存储模式</span>
              <span class="kv-val" style="font-weight:600;color:var(--accent);">
                ${
                  storage.is_portable_mode
                    ? "绿色便携模式（程序同级 ./data 目录）"
                    : "标准用户目录回退模式（%APPDATA%\\ToolShelf）"
                }
              </span>
            </div>
            <div class="kv-row">
              <span class="kv-key">本地配置与图标缓存路径</span>
              <span class="kv-val">${escapeHtml(storage.data_dir)}</span>
            </div>
          </div>

          <div class="form-group">
            <div class="form-label">
              <span>绿色便携小工具扫描根目录（例如 D:\\Tools、E:\\Portable）</span>
              <button class="btn btn-sm btn-primary" data-action="settings-add-dir">
                ${ICONS.plus}
                <span>添加文件夹...</span>
              </button>
            </div>
            ${
              draft.scan_dirs.length === 0
                ? `<div class="info-kv-box" style="color:var(--text-muted);text-align:center;">
                    尚未添加自定义便携软件目录。点击右上角「添加文件夹...」可批量扫描散落在硬盘各处的绿色软件。
                  </div>`
                : `<div style="display:flex;flex-direction:column;gap:5px;">
                    ${draft.scan_dirs
                      .map(
                        (dir, idx) => `
                      <div style="display:flex;align-items:center;justify-content:space-between;gap:8px;padding:6px 10px;border-radius:6px;background:var(--bg-subtle);border:1px solid var(--border-color);">
                        <span style="word-break:break-all;font-family:Consolas,monospace;font-size:12px;">${escapeHtml(
                          dir
                        )}</span>
                        <button
                          class="btn btn-sm"
                          data-action="settings-remove-dir"
                          data-dir-index="${idx}"
                        >移除</button>
                      </div>
                    `
                      )
                      .join("")}
                  </div>`
            }
          </div>

          <div style="display:grid;grid-template-columns:1fr 1fr;gap:12px;">
            <div class="form-group">
              <label class="form-label"><span>最大递归子目录深度（1–5 层）</span></label>
              <select id="settings-depth-select" class="form-control">
                ${[1, 2, 3, 4, 5]
                  .map(
                    (d) =>
                      `<option value="${d}" ${
                        draft.max_scan_depth === d ? "selected" : ""
                      }>${d} 层 ${d === 3 ? "（默认推荐）" : ""}</option>`
                  )
                  .join("")}
              </select>
            </div>

            <div class="form-group">
              <label class="form-label"><span>单目录防刷屏阈值（超过仅留图鉴项）</span></label>
              <input
                id="settings-flood-input"
                class="form-control"
                type="number"
                min="5"
                max="200"
                value="${draft.max_exes_per_dir}"
              />
            </div>
          </div>

          <div class="form-group">
            <label class="form-label"><span>界面图标设计体系（C 默认精密线条 / A 苹果彩釉徽章）</span></label>
            <div style="display:grid;grid-template-columns:1fr 1fr;gap:8px;">
              <button
                type="button"
                class="icon-theme-opt ${draft.icon_style === "precision" ? "active" : ""}"
                data-action="settings-pick-icon-style"
                data-style="precision"
              >
                ${renderGlyph("atlas", 20, "precision")}
                <div>
                  <div style="font-weight:600;font-size:12.5px;">C · 极细精密线条（默认）</div>
                  <div style="font-size:11px;color:var(--text-muted);">Raycast / Vercel 单色 1.5px 光学线</div>
                </div>
              </button>
              <button
                type="button"
                class="icon-theme-opt ${draft.icon_style === "squircle" ? "active" : ""}"
                data-action="settings-pick-icon-style"
                data-style="squircle"
              >
                ${renderGlyph("atlas", 22, "squircle")}
                <div>
                  <div style="font-weight:600;font-size:12.5px;">A · Apple 彩釉圆角徽章</div>
                  <div style="font-size:11px;color:var(--text-muted);">macOS 系统设置渐变超椭圆徽章</div>
                </div>
              </button>
            </div>
          </div>

          <div class="form-group">
            <label style="display:flex;align-items:center;gap:8px;cursor:pointer;padding:6px 0;">
              <input
                id="settings-hide-runtimes"
                type="checkbox"
                ${draft.hide_runtimes ? "checked" : ""}
              />
              <span>自动隐藏系统底层运行库（如 Microsoft Visual C++ Redistributable、.NET Runtime、Windows SDK）</span>
            </label>
            <label style="display:flex;align-items:center;gap:8px;cursor:pointer;padding:4px 0;">
              <input
                id="settings-minimize-tray"
                type="checkbox"
                ${draft.minimize_to_tray ? "checked" : ""}
              />
              <span>点击窗口关闭按钮时最小化到系统托盘常驻（点击托盘图标可随时秒开）</span>
            </label>
          </div>

          <div class="form-group" style="margin-bottom:0;">
            <div class="form-label">
              <span>杂项辅助程序 .exe 过滤黑名单（每行一条，支持 * 通配符，不区分大小写）</span>
              <button class="btn btn-sm" data-action="settings-reset-blacklist">恢复默认黑名单</button>
            </div>
            <textarea
              id="settings-blacklist-textarea"
              class="form-control"
              style="min-height:115px;font-family:Consolas,monospace;font-size:12px;"
            >${escapeHtml(draft.blacklist_text)}</textarea>
          </div>
        </div>

        <div class="modal-footer">
          <button class="btn" data-action="close-settings">取消</button>
          <button class="btn" data-action="save-settings-only">仅保存设置</button>
          <button class="btn btn-primary" data-action="save-settings-and-scan">
            ${ICONS.refresh}
            <span>保存并立即扫描</span>
          </button>
        </div>
      </div>
    </div>
  `;
}
