# ToolShelf — Windows 纯离线小工具扫描与整合管理器 (SPEC v2)

本项目严格遵循 SPEC v2 工程规格书构建：

1. **100% 纯离线零联网**：`Cargo.toml` 与 `package.json` 零 HTTP/网络客户端依赖，前端启用严格离线 CSP，小工具图鉴未下载卡片全部采用本地内联灰阶 SVG 渲染。
2. **极小体积与便携优先**：基于 Tauri v2 + Rust 原生 Win32 API + Vite/TypeScript 原生 CSS 构建；优先使用程序同级 `data/` 便携目录，无写权限时自动回退至 `%APPDATA%\ToolShelf\`。
3. **文件安全红线**：全库禁用不可逆删除 API（`remove_file` / `remove_dir_all`），绿色软件移除强制走 Windows 回收站接口（`trash`），且删除专属文件夹受 5 项前置安全校验与二次红色告警保护。
4. **双视图核心能力**：
   - **我的工具**：注册表卸载分支（64/32 位 + HKCU）+ 自定义目录便携扫描 + PE 版本/编译时间解析 + 高清图标本地 PNG 缓存 + 用户覆写保护 + `ShellExecuteW` 普通/管理员启动 + `explorer /select` 高亮定位 + Markdown/CSV(UTF-8 BOM)/JSON 导出。
   - **小工具图鉴**：内置 85+ 款高口碑 Windows 实用工具字典（覆盖 10 大分类，含中文场景标签、授权类型、便携支持标记），实时联动本机扫描结果（**已下载亮蓝色点亮 / 未下载灰阶展示**），支持中文需求词检索、状态/属性筛选、手动关联本地 `.exe` 即时点亮与外部 JSON 字典导入。
