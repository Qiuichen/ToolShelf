import { getBuiltinGlyphKey, renderGlyph } from "./icons";
import type { BuiltinToolId } from "./types";

export interface BuiltinToolDef {
  id: BuiltinToolId;
  name: string;
  shortName: string;
  category: "内置 · 日常办公" | "内置 · 效率资产" | "内置 · 系统排障";
  summary: string;
  tags: string[];
  readonly svgIcon: string;
}

export function getBuiltinToolIcon(id: BuiltinToolId, size = 22): string {
  return renderGlyph(getBuiltinGlyphKey(id), size);
}

export const BUILTIN_CATEGORIES: ReadonlyArray<BuiltinToolDef["category"]> = [
  "内置 · 日常办公",
  "内置 · 效率资产",
  "内置 · 系统排障",
];

export const BUILTIN_TOOLS: BuiltinToolDef[] = [
  {
    id: "builtin:cmd_shelf",
    name: "模板与命令箱 (CmdShelf)",
    shortName: "模板命令箱",
    category: "内置 · 效率资产",
    summary: "内置 45+ 财务公式、办公沟通、AI 提示词、Git/Docker/FFmpeg 与 Windows 排障模板，支持 {{变量}} 填空一键复制",
    tags: ["财务公式", "编程命令", "AI提示词", "办公模板", "变量填空"],
    get svgIcon() { return renderGlyph("bt_cmd_shelf", 22); },
  },
  {
    id: "builtin:site_vault",
    name: "常用网站与密码箱 (SiteVault)",
    shortName: "常用网站/密码箱",
    category: "内置 · 效率资产",
    summary: "精选 N网、GitHub、SteamDB、Hugging Face 等 40+ 全球知名网站导航，每个网站配独立 AES-256 本地加密账号密码口子",
    tags: ["N网NexusMods", "GitHub", "本地密码管理器", "AES256加密", "常用网站导航"],
    get svgIcon() { return renderGlyph("bt_site_vault", 22); },
  },
  {
    id: "builtin:glossary",
    name: "名词解释与翻译词典",
    shortName: "名词解释/翻译",
    category: "内置 · 日常办公",
    summary: "46+ 办公财务（专票/SKU/ROI）、影音格式（EXIF/CRF/WebP）、硬件网络与 AI 常见中英术语大白话速查",
    tags: ["名词解释", "术语翻译", "大白话速查", "办公财务词典", "科技缩写"],
    get svgIcon() { return renderGlyph("bt_glossary", 22); },
  },
  {
    id: "builtin:crypto_lock",
    name: "文件验真 & AES-256 加密锁",
    shortName: "哈希校验/加密",
    category: "内置 · 效率资产",
    summary: "秒算安装包 MD5 / SHA-256 / SHA-512 防篡改比对，支持对敏感合同/压缩包进行纯离线 AES-256-GCM 加解密 (.tslock)",
    tags: ["SHA256校验", "MD5验真", "AES256文件加密", "防篡改", "网盘加密"],
    get svgIcon() { return renderGlyph("bt_crypto_lock", 22); },
  },
  {
    id: "builtin:pdf",
    name: "PDF 离线排版台",
    shortName: "PDF 排版",
    category: "内置 · 日常办公",
    summary: "纯本地零上传：合并多个 PDF、删指定页、整本旋转 90° 及按单页拆分，报销发票/标书/合同防泄密",
    tags: ["PDF合并", "删页旋转", "PDF拆分", "发票合并", "纯离线零上传"],
    get svgIcon() { return renderGlyph("bt_pdf", 22); },
  },
  {
    id: "builtin:image",
    name: "图片瘦身与拼长图",
    shortName: "图片压图/拼图",
    category: "内置 · 日常办公",
    summary: "批量压缩 JPG/PNG/WebP 体积、自动抹除拍摄 EXIF 定位隐私，支持多张截图/发票一键拼长图",
    tags: ["图片压缩", "多图拼长图", "去EXIF隐私", "转WebP", "附件瘦身"],
    get svgIcon() { return renderGlyph("bt_image", 22); },
  },
  {
    id: "builtin:file_tidy",
    name: "可撤销文件整理与改名",
    shortName: "文件整理/改名",
    category: "内置 · 日常办公",
    summary: "按类型/年月自动归档或批量加前后缀与序号重命名，先预览对照表再执行，支持事务级一键撤回",
    tags: ["下载文件夹整理", "批量重命名", "一键撤销Undo", "归档分类", "防误操作"],
    get svgIcon() { return renderGlyph("bt_file_tidy", 22); },
  },
  {
    id: "builtin:diff",
    name: "文本与合同差异对比",
    shortName: "文本对比 Diff",
    category: "内置 · 日常办公",
    summary: "左右双栏粘贴两版合同、方案或配置文件，离线毫秒级红绿高亮标出逐行增删改动并统计中英文字数",
    tags: ["合同核对", "文本找不同", "Diff高亮", "字数统计", "办公校对"],
    get svgIcon() { return renderGlyph("bt_diff", 22); },
  },
  {
    id: "builtin:qr_rmb",
    name: "离线二维码 & 人民币大写",
    shortName: "二维码 / 大写",
    category: "内置 · 日常办公",
    summary: "断网生成高清 PNG 二维码（开会传内网链接/文本），集成报销财务人民币大写转换与时间戳速算",
    tags: ["离线二维码", "人民币大写", "报销财务", "时间戳转换", "开会分享"],
    get svgIcon() { return renderGlyph("bt_qr_rmb", 22); },
  },
  {
    id: "builtin:save_shelf",
    name: "配置与存档快照 (SaveShelf)",
    shortName: "配置存档快照",
    category: "内置 · 效率资产",
    summary: "自动探测本机软件配置（VS Code/Rime/OBS）与单机游戏存档，一键打时间戳 ZIP 快照与随时一键回档",
    tags: ["软件配置备份", "游戏存档备份", "一键回档", "重装迁移", "ZIP快照"],
    get svgIcon() { return renderGlyph("bt_save_shelf", 22); },
  },
  {
    id: "builtin:path_guard",
    name: "端口与 PATH 体检 (PathGuard)",
    shortName: "端口 / PATH",
    category: "内置 · 系统排障",
    summary: "一键揪出环境变量 PATH 失效死链与重复项（修改前自动备份），实时扫描端口占用进程与管理 Hosts 方案",
    tags: ["PATH死链清理", "查端口占用", "Hosts管理", "结束占用进程", "系统排障"],
    get svgIcon() { return renderGlyph("bt_path_guard", 22); },
  },
];

export function isBuiltinCategory(cat: string): boolean {
  return (BUILTIN_CATEGORIES as readonly string[]).includes(cat);
}
