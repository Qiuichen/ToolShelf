import { ICONS, escapeHtml, getCategorySvg } from "../icons";
import type { AppItem, AtlasItem } from "../types";

export type DrawerTarget =
  | { kind: "app"; appId: string }
  | { kind: "atlas"; dictId: string }
  | null;

export interface DetailDrawerProps {
  target: DrawerTarget;
  apps: AppItem[];
  atlas: AtlasItem[];
  categories: string[];
}

export function renderDetailDrawer(props: DetailDrawerProps): string {
  if (!props.target) return "";

  if (props.target.kind === "app") {
    const app = props.apps.find((a) => a.id === props.target?.kind && false) ??
      props.apps.find((a) => props.target?.kind === "app" && a.id === props.target.appId);
    if (!app) return "";
    return renderAppDrawer(app, props.atlas, props.categories);
  }

  const dictId = props.target.dictId;
  const atlasItem = props.atlas.find((x) => x.entry.id === dictId);
  if (!atlasItem) return "";
  return renderAtlasDrawer(atlasItem);
}

function renderAppDrawer(
  app: AppItem,
  atlas: AtlasItem[],
  categories: string[]
): string {
  const hasOverrides = Boolean(
    app.user_overrides.name ||
      app.user_overrides.category ||
      app.user_overrides.summary ||
      app.user_overrides.homepage ||
      app.user_overrides.download_url ||
      app.user_overrides.launch_args ||
      app.user_overrides.notes ||
      app.user_matched_dict_id
  );

  const allCats = [...categories];
  if (!allCats.includes(app.category)) {
    allCats.push(app.category);
  }
  if (!allCats.includes("未分类工具")) {
    allCats.push("未分类工具");
  }

  return `
    <div class="drawer-backdrop" data-action="close-drawer"></div>
    <aside class="detail-drawer">
      <div class="drawer-header">
        <div style="display:flex;align-items:center;gap:9px;min-width:0;">
          <div class="app-icon-box">
            ${
              app.icon_data_url
                ? `<img src="${app.icon_data_url}" alt="" />`
                : getCategorySvg(app.category)
            }
          </div>
          <div style="min-width:0;">
            <div style="font-weight:700;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;">
              ${escapeHtml(app.name)}
            </div>
            <div style="font-size:11px;color:var(--text-muted);">
              ${app.source === "installed" ? "系统注册表已安装" : "本地绿色便携工具"} · v${escapeHtml(
    app.version
  )}
            </div>
          </div>
        </div>
        <button class="icon-act-btn" data-action="close-drawer" title="关闭详情">${
          ICONS.close
        }</button>
      </div>

      <div class="drawer-body">
        <div style="display:flex;gap:6px;margin-bottom:12px;flex-wrap:wrap;">
          ${
            app.exe_path
              ? `
            <button class="btn btn-sm btn-primary" data-action="launch-app" data-app-id="${escapeHtml(
              app.id
            )}">${ICONS.play}<span>普通启动</span></button>
            <button class="btn btn-sm" data-action="launch-admin" data-app-id="${escapeHtml(
              app.id
            )}">${ICONS.shield}<span>管理员运行</span></button>
          `
              : ""
          }
          <button class="btn btn-sm" data-action="open-folder" data-app-id="${escapeHtml(
            app.id
          )}">${ICONS.folder}<span>高亮定位</span></button>
          <button class="btn btn-sm" data-action="bind-app-exe" data-app-id="${escapeHtml(
            app.id
          )}">${ICONS.link}<span>${
    app.exe_path ? "重绑 .exe" : "指定主程序 .exe"
  }</span></button>
        </div>

        <div class="info-kv-box">
          <div class="kv-row">
            <span class="kv-key">主程序路径</span>
            <span class="kv-val">${escapeHtml(app.exe_path ?? "未绑定主程序 (.exe)")}</span>
          </div>
          ${
            app.install_location
              ? `<div class="kv-row"><span class="kv-key">所在目录</span><span class="kv-val">${escapeHtml(
                  app.install_location
                )}</span></div>`
              : ""
          }
          <div class="kv-row">
            <span class="kv-key">发行厂商</span>
            <span class="kv-val">${escapeHtml(app.publisher || "未知")}</span>
          </div>
          <div class="kv-row">
            <span class="kv-key">本地更新时间</span>
            <span class="kv-val">${escapeHtml(app.local_modified_time ?? "未知")}</span>
          </div>
          <div class="kv-row">
            <span class="kv-key" title="读取自 PE 头 TimeDateStamp（超出 1995..当前年+1 的伪造哈希时间戳自动置为未知）">PE 编译参考时间</span>
            <span class="kv-val">${escapeHtml(app.pe_build_time ?? "未知")}</span>
          </div>
          ${
            app.pe_original_filename
              ? `<div class="kv-row"><span class="kv-key">PE 原始文件名</span><span class="kv-val">${escapeHtml(
                  app.pe_original_filename
                )}</span></div>`
              : ""
          }
        </div>

        <form id="app-override-form" data-app-id="${escapeHtml(app.id)}">
          <div class="form-group">
            <label class="form-label">
              <span>显示名称</span>
              ${app.user_overrides.name ? `<span class="pill pill-edited">手动覆写保护中</span>` : ""}
            </label>
            <input class="form-control" name="name" type="text" value="${escapeHtml(app.name)}" />
          </div>

          <div class="form-group">
            <label class="form-label">
              <span>所属分类</span>
              ${
                app.user_overrides.category
                  ? `<span class="pill pill-edited">手动覆写保护中</span>`
                  : ""
              }
            </label>
            <select class="form-control" name="category">
              ${allCats
                .map(
                  (c) =>
                    `<option value="${escapeHtml(c)}" ${
                      c === app.category ? "selected" : ""
                    }>${escapeHtml(c)}</option>`
                )
                .join("")}
            </select>
          </div>

          <div class="form-group">
            <label class="form-label">
              <span>联动点亮「小工具图鉴」条目</span>
              ${
                app.user_matched_dict_id
                  ? `<span class="pill pill-atlas-linked">手动绑定</span>`
                  : app.matched_dict_id
                  ? `<span class="pill pill-atlas-linked">自动匹配</span>`
                  : ""
              }
            </label>
            <select class="form-control" name="manual_dict_id">
              <option value="">-- 自动特征匹配 (${escapeHtml(
                app.matched_dict_id ?? "未命中"
              )}) --</option>
              ${atlas
                .map(
                  (item) =>
                    `<option value="${escapeHtml(item.entry.id)}" ${
                      (app.user_matched_dict_id ?? app.matched_dict_id) === item.entry.id
                        ? "selected"
                        : ""
                    }>[${escapeHtml(item.entry.category)}] ${escapeHtml(
                      item.entry.name
                    )}</option>`
                )
                .join("")}
            </select>
          </div>

          <div class="form-group">
            <label class="form-label"><span>功能简介</span></label>
            <textarea class="form-control" name="summary">${escapeHtml(app.summary)}</textarea>
          </div>

          <div class="form-group">
            <label class="form-label"><span>自定义启动命令行参数 (launch_args)</span></label>
            <input
              class="form-control"
              name="launch_args"
              type="text"
              placeholder="例如: --portable 或 -minimized（可留空）"
              value="${escapeHtml(app.user_overrides.launch_args ?? "")}"
            />
          </div>

          <div class="form-group">
            <label class="form-label"><span>官网地址</span></label>
            <input
              class="form-control"
              name="homepage"
              type="text"
              placeholder="https://..."
              value="${escapeHtml(app.homepage)}"
            />
          </div>

          <div class="form-group">
            <label class="form-label"><span>下载地址</span></label>
            <input
              class="form-control"
              name="download_url"
              type="text"
              placeholder="https://..."
              value="${escapeHtml(app.download_url)}"
            />
          </div>

          <div class="form-group">
            <label class="form-label"><span>个人使用备注（导出清单时同步附带）</span></label>
            <textarea
              class="form-control"
              name="notes"
              placeholder="记录快捷键、配置技巧或激活/备份说明..."
            >${escapeHtml(app.user_overrides.notes ?? "")}</textarea>
          </div>
        </form>
      </div>

      <div class="drawer-footer">
        ${
          hasOverrides
            ? `<button class="btn btn-sm" data-action="reset-overrides" data-app-id="${escapeHtml(
                app.id
              )}" title="清除手动修改，恢复字典/PE自动识别值">恢复自动识别值</button>`
            : `<span style="font-size:11px;color:var(--text-muted)">修改后重新扫描不会被覆盖</span>`
        }
        <button class="btn btn-primary" data-action="save-overrides" data-app-id="${escapeHtml(
          app.id
        )}">
          保存修改
        </button>
      </div>
    </aside>
  `;
}

function renderAtlasDrawer(item: AtlasItem): string {
  const e = item.entry;
  const dlUrl = e.download_url || e.homepage;

  return `
    <div class="drawer-backdrop" data-action="close-drawer"></div>
    <aside class="detail-drawer">
      <div class="drawer-header">
        <div style="display:flex;align-items:center;gap:10px;min-width:0;">
          <div class="${item.is_downloaded ? "card-icon-lit" : "card-icon-grey"}">
            ${
              item.is_downloaded && item.matched_locals[0]?.icon_data_url
                ? `<img src="${item.matched_locals[0].icon_data_url}" alt="" />`
                : getCategorySvg(e.category)
            }
          </div>
          <div style="min-width:0;">
            <div style="display:flex;align-items:center;gap:6px;">
              <span style="font-weight:700;font-size:14.5px;">${escapeHtml(e.name)}</span>
              ${
                item.is_downloaded
                  ? `<span class="status-badge-lit">已点亮</span>`
                  : `<span class="status-badge-grey">未下载</span>`
              }
            </div>
            <div style="font-size:11.5px;color:var(--text-muted);">
              ${escapeHtml(e.category)} · ${escapeHtml(e.license_type)}
            </div>
          </div>
        </div>
        <button class="icon-act-btn" data-action="close-drawer">${ICONS.close}</button>
      </div>

      <div class="drawer-body">
        <p style="font-size:13px;line-height:1.6;margin-bottom:12px;">
          ${escapeHtml(e.summary)}
        </p>

        <div class="info-kv-box">
          <div class="kv-row">
            <span class="kv-key">授权方式</span>
            <span class="kv-val">${escapeHtml(e.license_type)}</span>
          </div>
          <div class="kv-row">
            <span class="kv-key">绿色便携版支持</span>
            <span class="kv-val">${e.portable_available ? "官方支持绿色便携" : "通常需安装使用"}</span>
          </div>
          ${
            e.aliases.length > 0
              ? `<div class="kv-row"><span class="kv-key">常见别名</span><span class="kv-val">${escapeHtml(
                  e.aliases.join(" / ")
                )}</span></div>`
              : ""
          }
          <div class="kv-row">
            <span class="kv-key">匹配特征 (.exe)</span>
            <span class="kv-val" style="font-family:Consolas,monospace;">${escapeHtml(
              e.match.exe_names.join(", ") || "-"
            )}</span>
          </div>
        </div>

        <div style="margin-bottom:14px;">
          <div class="form-label">适用需求与场景标签</div>
          <div style="display:flex;flex-wrap:wrap;gap:6px;margin-top:4px;">
            ${e.tags
              .map(
                (t) =>
                  `<span class="pill" style="background:var(--bg-subtle);border:1px solid var(--border-color);">${escapeHtml(
                    t
                  )}</span>`
              )
              .join("")}
          </div>
        </div>

        ${
          item.is_downloaded
            ? `
          <div style="margin-bottom:14px;">
            <div class="form-label" style="color:var(--accent);">本机已收录实例 (${item.matched_locals.length})</div>
            ${item.matched_locals
              .map(
                (loc) => `
              <div class="info-kv-box" style="border-color:var(--atlas-lit-border);background:var(--atlas-lit-bg);">
                <div style="font-weight:700;margin-bottom:4px;">
                  ${escapeHtml(loc.name)} <span style="font-weight:400;color:var(--text-secondary)">(v${escapeHtml(
                  loc.version
                )})</span>
                </div>
                <div style="font-size:11.5px;color:var(--text-secondary);word-break:break-all;margin-bottom:8px;">
                  ${escapeHtml(loc.exe_path ?? "未绑定主程序 .exe")}
                </div>
                <div style="display:flex;gap:6px;flex-wrap:wrap;">
                  ${
                    loc.exe_path
                      ? `<button class="btn btn-sm btn-primary" data-action="launch-app" data-app-id="${escapeHtml(
                          loc.app_id
                        )}">${ICONS.play}<span>启动</span></button>
                        <button class="btn btn-sm" data-action="launch-admin" data-app-id="${escapeHtml(
                          loc.app_id
                        )}">${ICONS.shield}<span>管理员运行</span></button>`
                      : ""
                  }
                  <button class="btn btn-sm" data-action="open-folder" data-app-id="${escapeHtml(
                    loc.app_id
                  )}">${ICONS.folder}<span>打开目录</span></button>
                  <button class="btn btn-sm" data-action="jump-to-local-app" data-app-id="${escapeHtml(
                    loc.app_id
                  )}">${ICONS.edit}<span>跳转本地编辑/卸载</span></button>
                </div>
              </div>
            `
              )
              .join("")}
          </div>
        `
            : `
          <div class="info-kv-box" style="border-style:dashed;">
            <div style="font-weight:600;margin-bottom:4px;">本机已有该软件但未自动点亮？</div>
            <div style="color:var(--text-muted);margin-bottom:8px;">
              如果您的绿色版重命名了 .exe 或存放在未扫描的目录中，可手动选中该 .exe 立即将其关联并点亮为亮蓝色。
            </div>
            <button
              class="btn btn-primary"
              style="width:100%;"
              data-action="bind-atlas-exe"
              data-dict-id="${escapeHtml(e.id)}"
            >
              ${ICONS.link}
              <span>手动关联本地 .exe 程序</span>
            </button>
          </div>
        `
        }

        <div class="info-kv-box">
          <div class="form-label">官方网址与下载通道（点击复制或交由默认浏览器打开）</div>
          ${
            e.homepage
              ? `<div style="display:flex;align-items:center;justify-content:space-between;gap:8px;margin-top:6px;">
                  <span style="overflow:hidden;text-overflow:ellipsis;white-space:nowrap;color:var(--text-secondary);" title="${escapeHtml(
                    e.homepage
                  )}">官网：${escapeHtml(e.homepage)}</span>
                  <div style="display:flex;gap:4px;flex-shrink:0;">
                    <button class="btn btn-sm" data-action="copy-url" data-url="${escapeHtml(
                      e.homepage
                    )}">复制</button>
                    <button class="btn btn-sm" data-action="open-url" data-url="${escapeHtml(
                      e.homepage
                    )}">打开</button>
                  </div>
                </div>`
              : ""
          }
          ${
            dlUrl
              ? `<div style="display:flex;align-items:center;justify-content:space-between;gap:8px;margin-top:6px;">
                  <span style="overflow:hidden;text-overflow:ellipsis;white-space:nowrap;color:var(--text-secondary);" title="${escapeHtml(
                    dlUrl
                  )}">下载：${escapeHtml(dlUrl)}</span>
                  <div style="display:flex;gap:4px;flex-shrink:0;">
                    <button class="btn btn-sm" data-action="copy-url" data-url="${escapeHtml(
                      dlUrl
                    )}">复制</button>
                    <button class="btn btn-sm" data-action="open-url" data-url="${escapeHtml(
                      dlUrl
                    )}">打开</button>
                  </div>
                </div>`
              : ""
          }
        </div>
      </div>
    </aside>
  `;
}
