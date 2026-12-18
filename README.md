# ToolShelf — 跨平台纯离线小工具扫描与图鉴管理器

> **Windows / macOS / Linux 三端原生支持 · 100% 纯离线零联网 · 500+ 精选高口碑工具图鉴 · 回收站/废纸篓防误删保护**

**ToolShelf** 是一款面向 Windows、macOS 与 Linux 桌面的纯公益本地软件整理与高口碑小工具离线发现管理器。基于 **Tauri v2 + Rust + TypeScript** 构建，直接复用系统原生 WebView，无任何网络请求、遥测或广告捆绑。

---

## 核心特性

### 1. 三端原生离线扫描与整合（「我的工具」）
- **Windows**：扫描 64/32 位 `HKLM` & `HKCU` 注册表卸载分支 + 自定义绿色软件目录，离线解析 PE 多语言版本信息、编译时间戳与 `.lnk` 快捷方式，提取高清图标缓存至 `data/icons/`；`ShellExecuteW` 启动（支持右键 UAC 管理员提权）与 `explorer /select` 高亮定位。
- **macOS**：扫描 `/Applications`、`~/Applications` 的 `.app` 应用包（原生解析二进制/XML `Info.plist` 版本、Bundle ID 与 `.icns` 图标）及 Homebrew CLI 工具，支持自定义便携目录扫描、`open -a` 启动、`open -R` Finder 高亮定位与安全移入废纸篓。
- **Linux**：扫描 XDG `.desktop` 应用入口、Flatpak、Snap 及本地 `dpkg` / `pacman` 包版本数据库，支持集中管理散落的 **`.AppImage`** 绿色单文件与可执行程序，支持 D-Bus `FileManager1.ShowItems` 文件管理器高亮定位。
- **用户覆写保护**：手动编辑的名称、分类、备注、自定义启动参数与手动图鉴绑定在重新扫描时绝不被覆盖。

### 2. 扩充版「小工具图鉴」（三端共 505 款精选工具，零凑数）
覆盖 **12 大标准分类**（新增「开发与数据调试」与「安全加密与备份同步」），内置三套按平台精心甄选的高口碑工具离线字典（每款均含中文需求场景词，支持按功能需求秒搜，例如 `C盘清理`、`贴图`、`批量改名`、`离线OCR`、`禁止软件联网`、`查缺失DLL`）：
- **Windows 图鉴**：**195 款**实用工具
- **macOS 图鉴**：**159 款**实用工具
- **Linux 图鉴**：**151 款**实用工具
- **未下载灰 / 已下载亮蓝实时联动**：本机已收录工具自动以亮蓝色点亮并展示真实本地图标与版本号；未下载工具使用纯本地内联灰阶分类 SVG 渲染，支持一键复制官方下载地址或**手动关联本地程序立即点亮**，并支持导入外部 `.json` 字典扩展。

### 3. 安全卸载与重装清单导出
- **回收站 / 废纸篓强保护**：全库禁用 `remove_file` / `remove_dir_all`，便携工具与 macOS `.app` 移除强制走系统回收站/废纸篓；整目录移除内置 **5 重防误删安全锁** 与红色路径二次确认。
- **三格式清单导出**：支持按分类导出 **Markdown (`.md`)**、Excel 无乱码 **CSV (`UTF-8 with BOM`)** 及可恢复备注的 **JSON 备份**。

---

## 各平台安装与使用提示

- **Windows**：下载 Releases 中的 `ToolShelf-Windows-x64-Portable.zip` 解压即用（单文件约 3.1 MB）。若首次遇到 SmartScreen 提示，点「更多信息 → 仍要运行」即可。
- **macOS (Apple Silicon / Intel 通用版)**：下载 `ToolShelf-macOS-Universal.dmg` 拖入「应用程序」。因个人开源应用未购买苹果商业签名，首次打开若提示无法验证/已损坏，在终端执行一次：
  ```bash
  sudo xattr -rd com.apple.quarantine /Applications/ToolShelf.app
  ```
- **Linux**：下载 `ToolShelf-Linux-x64.AppImage`（赋予可执行权限 `chmod +x` 即可绿色便携运行，数据自动保存在同级 `ToolShelf-data/`）或安装 `ToolShelf-Linux-x64.deb`。

---

## 本地构建

```bash
npm install
npm run build
cd src-tauri && cargo test
cd .. && npx tauri build
```
