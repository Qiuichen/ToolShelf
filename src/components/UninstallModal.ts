import { ICONS, escapeHtml } from "../icons";
import type { AppItem, FolderDeleteCheck, PortableRemoveMode } from "../types";

export interface UninstallModalState {
  appId: string;
  mode: PortableRemoveMode;
  folderCheck: FolderDeleteCheck | null;
  folderSecondStepArmed: boolean;
  launchedOfficialUninstaller: boolean;
  busy: boolean;
}

export interface MissingFileModalState {
  appId: string;
  appName: string;
  missingPath: string;
}

export function renderUninstallModal(
  state: UninstallModalState | null,
  apps: AppItem[]
): string {
  if (!state) return "";
  const app = apps.find((a) => a.id === state.appId);
  if (!app) return "";

  // Branch A: Installed software (Windows Registry / macOS .app Trash / Linux & Homebrew command hint)
  if (app.source === "installed" && app.uninstall_string) {
    const kind = app.uninstall_kind ?? "registry";
    if (kind === "command_hint") {
      return `
        <div class="modal-overlay">
          <div class="modal-card">
            <div class="modal-header">
              <span>卸载已安装软件 — ${escapeHtml(app.name)}</span>
              <button class="icon-act-btn" data-action="close-uninstall-modal">${ICONS.close}</button>
            </div>
            <div class="modal-body">
              <p style="margin-bottom:10px;color:var(--text-secondary);">
                该软件由系统包管理器安装。为保障系统包依赖安全，请复制下方官方卸载命令到终端中执行，卸载完成后点击刷新同步状态：
              </p>
              <div class="form-label">推荐终端卸载命令</div>
              <div class="code-block" style="margin-bottom:12px;">${escapeHtml(
                app.uninstall_string
              )}</div>
            </div>
            <div class="modal-footer">
              <button class="btn" data-action="close-uninstall-modal">关闭</button>
              <button class="btn" data-action="rescan-after-uninstall">
                ${ICONS.refresh}
                <span>已卸载，刷新列表</span>
              </button>
              <button
                class="btn btn-primary"
                data-action="copy-url"
                data-url="${escapeHtml(app.uninstall_string)}"
              >
                ${ICONS.copy}
                <span>复制卸载命令</span>
              </button>
            </div>
          </div>
        </div>
      `;
    }

    if (kind === "trash_app_bundle") {
      return `
        <div class="modal-overlay">
          <div class="modal-card">
            <div class="modal-header">
              <span>移入 macOS 废纸篓 — ${escapeHtml(app.name)}</span>
              <button class="icon-act-btn" data-action="close-uninstall-modal">${ICONS.close}</button>
            </div>
            <div class="modal-body">
              <p style="margin-bottom:10px;color:var(--text-secondary);">
                点击确认后将把该应用程序包安全移入 <strong>macOS 废纸篓 (Finder Trash)</strong>，不会永久删除，随时可在废纸篓中“放回原处”：
              </p>
              <div class="code-block" style="margin-bottom:12px;">${escapeHtml(
                app.exe_path ?? app.uninstall_string
              )}</div>
            </div>
            <div class="modal-footer">
              <button class="btn" data-action="close-uninstall-modal">取消</button>
              <button class="btn btn-danger" data-action="exec-official-uninstall" ${
                state.busy ? "disabled" : ""
              }>
                <span>移入废纸篓</span>
              </button>
            </div>
          </div>
        </div>
      `;
    }

    return `
      <div class="modal-overlay">
        <div class="modal-card">
          <div class="modal-header">
            <span>卸载已安装软件 — ${escapeHtml(app.name)}</span>
            <button class="icon-act-btn" data-action="close-uninstall-modal">${ICONS.close}</button>
          </div>
          <div class="modal-body">
            <p style="margin-bottom:10px;color:var(--text-secondary);">
              为保障系统稳定性，ToolShelf 绝不擅自强删安装目录或篡改注册表，而是通过系统 Shell 安全拉起该软件注册的官方卸载程序：
            </p>
            <div class="form-label">即将执行的系统官方卸载命令</div>
            <div class="code-block" style="margin-bottom:12px;">${escapeHtml(
              app.uninstall_string
            )}</div>
            ${
              state.launchedOfficialUninstaller
                ? `
              <div class="info-kv-box" style="border-color:var(--accent);background:var(--bg-selected);">
                <strong style="color:var(--accent);">已拉起系统官方卸载向导！</strong>
                <div style="margin-top:4px;color:var(--text-secondary);">
                  请在弹出的软件卸载窗口中完成卸载步骤，随后点击下方「卸载完成，刷新列表」同步本机与图鉴状态。
                </div>
              </div>
            `
                : ""
            }
          </div>
          <div class="modal-footer">
            <button class="btn" data-action="close-uninstall-modal">关闭</button>
            ${
              state.launchedOfficialUninstaller
                ? `<button class="btn btn-primary" data-action="rescan-after-uninstall">
                    ${ICONS.refresh}
                    <span>卸载完成，立即刷新列表</span>
                  </button>`
                : `<button class="btn btn-danger" data-action="exec-official-uninstall" ${
                    state.busy ? "disabled" : ""
                  }>
                    <span>调用官方卸载程序</span>
                  </button>`
            }
          </div>
        </div>
      </div>
    `;
  }

  // Branch B: Portable software — 3-tier Recycle Bin safety isolation (SPEC 3.4.3)
  const chk = state.folderCheck;
  const folderAllowed = Boolean(chk && chk.allowed);

  return `
    <div class="modal-overlay">
      <div class="modal-card">
        <div class="modal-header">
          <span>安全移除绿色便携工具 — ${escapeHtml(app.name)}</span>
          <button class="icon-act-btn" data-action="close-uninstall-modal">${ICONS.close}</button>
        </div>

        <div class="modal-body">
          <div style="margin-bottom:11px;font-size:12px;color:var(--text-secondary);">
            安全承诺：所有磁盘移除操作<strong>100% 移入 Windows 系统回收站</strong>（严禁永久删除），您随时可从桌面回收站还原。
          </div>

          <div
            class="radio-option-card ${state.mode === "hide_only" ? "selected" : ""}"
            data-action="select-portable-mode"
            data-mode="hide_only"
          >
            <input type="radio" name="p_mode" ${state.mode === "hide_only" ? "checked" : ""} />
            <div>
              <div style="font-weight:700;">1. 仅从列表中隐藏</div>
              <div style="font-size:12px;color:var(--text-muted);">
                不改动磁盘上的任何文件，仅在当前清单中隐藏（可在左侧“已隐藏”分类随时一键恢复）。
              </div>
            </div>
          </div>

          <div
            class="radio-option-card ${state.mode === "trash_exe_only" ? "selected" : ""}"
            data-action="select-portable-mode"
            data-mode="trash_exe_only"
          >
            <input type="radio" name="p_mode" ${state.mode === "trash_exe_only" ? "checked" : ""} />
            <div>
              <div style="font-weight:700;">
                2. 【默认推荐】仅将主 .exe 程序移入回收站
              </div>
              <div style="font-size:12px;color:var(--text-muted);word-break:break-all;">
                仅将 <code>${escapeHtml(app.exe_path ?? "")}</code> 移入 Windows 回收站，绝不波及同文件夹内的其他工具或数据。
              </div>
            </div>
          </div>

          <div
            class="radio-option-card ${
              state.mode === "trash_dedicated_folder" ? "selected" : ""
            } ${!folderAllowed ? "disabled" : ""}"
            ${
              folderAllowed
                ? `data-action="select-portable-mode" data-mode="trash_dedicated_folder"`
                : ""
            }
          >
            <input
              type="radio"
              name="p_mode"
              ${state.mode === "trash_dedicated_folder" ? "checked" : ""}
              ${!folderAllowed ? "disabled" : ""}
            />
            <div style="flex:1;min-width:0;">
              <div style="font-weight:700;color:${
                folderAllowed ? "var(--danger)" : "var(--text-secondary)"
              }">
                3. 【高危受限】将专属文件夹整目录移入回收站
              </div>
              ${
                !folderAllowed
                  ? `<div style="font-size:12px;color:var(--warning);margin-top:3px;">
                      ${escapeHtml(
                        chk?.reason ?? "正在执行父目录防误删五重安全校验..."
                      )}
                    </div>`
                  : `<div style="font-size:12px;color:var(--text-muted);">
                      该目录已通过独立子目录安全核验（非根目录/非系统目录/非扫描根目录/不含其他已收录软件）。
                    </div>`
              }
            </div>
          </div>

          ${
            state.mode === "trash_dedicated_folder" && folderAllowed && chk
              ? `
            <div class="danger-warning-box">
              <div style="display:flex;align-items:center;gap:6px;margin-bottom:4px;">
                ${ICONS.warning}
                <span>高危操作红色警示：请仔细核对即将整目录移入回收站的路径！</span>
              </div>
              <div>• 完整目录路径：<strong>${escapeHtml(chk.folder_path)}</strong></div>
              <div>• 目录内文件总数：<strong>${chk.file_count} 个文件</strong></div>
              <div>• 占用磁盘总大小：<strong>${escapeHtml(chk.formatted_size)}</strong></div>
            </div>
          `
              : ""
          }
        </div>

        <div class="modal-footer">
          <button class="btn" data-action="close-uninstall-modal">取消</button>
          ${
            state.mode === "trash_dedicated_folder"
              ? state.folderSecondStepArmed
                ? `<button class="btn btn-danger" data-action="confirm-portable-remove" ${
                    state.busy ? "disabled" : ""
                  }>
                    二次最终确认：将整个文件夹移入回收站
                  </button>`
                : `<button class="btn btn-danger" data-action="arm-folder-second-step">
                    我已核对完整路径，点击进行二次确认
                  </button>`
              : `<button class="btn btn-primary" data-action="confirm-portable-remove" ${
                  state.busy ? "disabled" : ""
                }>
                  ${
                    state.mode === "hide_only"
                      ? "确认仅从列表隐藏"
                      : "确认将主 .exe 移入回收站"
                  }
                </button>`
          }
        </div>
      </div>
    </div>
  `;
}

export function renderMissingFileModal(state: MissingFileModalState | null): string {
  if (!state) return "";
  return `
    <div class="modal-overlay">
      <div class="modal-card" style="width:460px;">
        <div class="modal-header">
          <span>未找到目标程序文件</span>
          <button class="icon-act-btn" data-action="close-missing-modal">${ICONS.close}</button>
        </div>
        <div class="modal-body">
          <p style="margin-bottom:8px;">
            无法启动「<strong>${escapeHtml(state.appName)}</strong>」，其绑定的本地文件可能已被外部移动、重命名或删除：
          </p>
          <div class="code-block" style="margin-bottom:12px;">${escapeHtml(
            state.missingPath
          )}</div>
          <p style="font-size:12px;color:var(--text-secondary);">
            您可以立即重新定位新的 <code>.exe</code> 位置，或将该失效记录从列表中清理移除。
          </p>
        </div>
        <div class="modal-footer">
          <button class="btn" data-action="close-missing-modal">取消</button>
          <button
            class="btn btn-danger"
            data-action="remove-missing-record"
            data-app-id="${escapeHtml(state.appId)}"
          >
            移除失效记录
          </button>
          <button
            class="btn btn-primary"
            data-action="relocate-missing-exe"
            data-app-id="${escapeHtml(state.appId)}"
          >
            ${ICONS.link}
            <span>重新定位 .exe...</span>
          </button>
        </div>
      </div>
    </div>
  `;
}
