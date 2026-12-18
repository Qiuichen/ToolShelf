use crate::time_util::now_datetime_str;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GlossaryItem {
    pub id: String,
    pub term: String,
    pub translation: String,
    pub category: String, // "办公与财务" | "文件与影音" | "电脑与硬件" | "网络与安全" | "编程与开发" | "AI与大模型"
    pub explanation: String,
    pub example: String,
    pub url: String,
    pub url_label: String,
    #[serde(default)]
    pub is_custom: bool,
}

fn custom_glossary_path(data_dir: &Path) -> PathBuf {
    data_dir.join("custom_glossary.json")
}

fn g(
    id: &str,
    term: &str,
    translation: &str,
    category: &str,
    explanation: &str,
    example: &str,
    url: &str,
    url_label: &str,
) -> GlossaryItem {
    GlossaryItem {
        id: id.into(),
        term: term.into(),
        translation: translation.into(),
        category: category.into(),
        explanation: explanation.into(),
        example: example.into(),
        url: url.into(),
        url_label: url_label.into(),
        is_custom: false,
    }
}

pub fn builtin_glossary() -> Vec<GlossaryItem> {
    vec![
        // ==================== 1. 办公与财务 ====================
        g("fin-vat", "VAT (专票 vs 普票)", "增值税发票", "办公与财务",
          "增值税专用发票（专票）可供一般纳税人企业抵扣进项税额；普通发票（普票）一般作为报销入账凭证不能抵扣（部分通行费/旅客运输电子普票除外）。",
          "公司采购报销前，先问财务：“这笔需要开专票还是数电普票？”",
          "https://inv-veri.chinatax.gov.cn/", "国家税务总局全国增值税发票查验平台"),
        g("fin-einvoice", "数电票 (OFD / XML / PDF)", "全面数字化电子发票", "办公与财务",
          "税务局最新推行的全电发票，包含 PDF（方便阅读打印）、OFD（国产版式文件标准）和 XML（财务系统入账归档必备的原始数据文件）三种格式。",
          "报销归档时记得把 XML 原件和 PDF 一起留存，防止财务退单。",
          "https://etax.chinatax.gov.cn/", "全国统一规范电子税务局"),
        g("fin-roi", "ROI / KPI / OKR", "投资回报率 / 关键绩效 / 目标与关键结果", "办公与财务",
          "ROI = (收益-成本)/成本，衡量投钱值不值；KPI 侧重考核可量化硬指标（如销售额）；OKR 侧重对齐大方向目标 (O) 与关键里程碑结果 (KR)。",
          "汇报新方案时写清预期 ROI 和本季度 KR，老板最容易批预算。",
          "https://zh.wikipedia.org/wiki/OKR", "OKR 词条说明"),
        g("fin-sku", "SKU / SPU", "库存量单位 / 标准化产品单元", "办公与财务",
          "SPU 是一款商品（如 iPhone 16）；SKU 是具体到颜色、容量、规格的最小可售库存单位（如 iPhone 16 黑色 256GB）。",
          "做进销存和电商 Excel 表格时，每行唯一编码通常对应 SKU。",
          "https://zh.wikipedia.org/wiki/%E5%BA%93%E5%AD%98%E9%87%8F%E5%8D%95%E4%BD%8D", "SKU 维基百科"),
        g("fin-saas", "SaaS / 私有化部署", "软件即服务 / 本地部署", "办公与财务",
          "SaaS 是按年/月订阅、数据存在厂商云端的在线软件；私有化/本地部署则是把软件装在自己公司内网服务器或本机，数据完全自主可控。",
          "涉及核心合同、财务账目时，优先选纯本地离线工具或私有化部署。",
          "https://zh.wikipedia.org/wiki/%E8%BD%AF%E4%BB%B6%E5%8D%B3%E6%9C%8D%E5%8A%A1", "SaaS 概念详解"),
        g("fin-bom", "UTF-8 with BOM", "带字节序标记的 UTF-8 编码", "办公与财务",
          "纯 UTF-8 的 CSV 表格在 Windows 上直接用 Excel 双击打开经常变中文乱码；在文件头加上 3 字节 BOM (EF BB BF) 后，Excel 就能自动识别中文不乱码。",
          "导出财务/客户名单 CSV 给同事用 Excel 打开时，务必选 UTF-8 BOM。",
          "https://zh.wikipedia.org/wiki/%E4%BD%8D%E5%85%83%E7%B5%84%E9%A0%86%E5%BA%8F%E8%A8%98%E8%99%9F", "UTF-8 BOM 说明"),
        g("fin-nda", "NDA / SLA", "保密协议 / 服务等级协议", "办公与财务",
          "NDA 是商务合作前签署的双向/单向保密协议；SLA 是外包或云服务合同中约定的可用性承诺（如 99.9% 在线率、故障 2 小时内响应）。",
          "对外发设计稿或接口文档前确认已签 NDA；采购云服务看清 SLA 赔付条款。",
          "https://zh.wikipedia.org/wiki/%E6%9C%8D%E5%8A%A1%E7%BA%A7%E5%88%AB%E5%8D%8F%E8%AE%AE", "SLA 词条"),
        g("fin-po", "PO / PR / ERP", "采购订单 / 采购申请 / 企业资源计划", "办公与财务",
          "PR 是部门提交的采购需求申请；审批通过后发给供应商的正式单据叫 PO（结算对账凭证）；ERP 是统筹财务、采购、库存的企业管理大系统。",
          "供应商开发票时通常需要在备注栏填上你们公司的 PO 单号。",
          "https://zh.wikipedia.org/wiki/%E4%BC%81%E4%B8%9A%E8%B5%84%E6%BA%90%E8%AE%A1%E5%88%92", "ERP 系统介绍"),

        // ==================== 2. 文件与影音 ====================
        g("fmt-webp", "WebP / AVIF", "新一代高压缩网页图片格式", "文件与影音",
          "Google/开放媒体联盟推出的现代图片格式，同等肉眼画质下体积比传统 JPG/PNG 小 30%–60%，且同时支持透明背景和动图。",
          "做网页或压缩大量产品图时转成 WebP，加载速度立刻翻倍。",
          "https://developers.google.com/speed/webp", "Google WebP 官方文档"),
        g("fmt-exif", "EXIF", "照片可交换图像元数据", "文件与影音",
          "手机或相机拍照时自动悄悄写入图片里的隐藏信息，包含精确 GPS 经纬度位置、拍摄时间、手机型号和光圈快门参数。",
          "在社交平台或论坛发原图前，建议用 ToolShelf 内置图片工具重新压缩自动抹除 EXIF 防暴露住址。",
          "https://zh.wikipedia.org/wiki/EXIF", "EXIF 词条说明"),
        g("fmt-svg", "SVG / PNG / JPG", "矢量图 vs 无损位图 vs 有损照片", "文件与影音",
          "SVG 是代码描述的矢量图，无限放大永不模糊（适合 Logo/图标）；PNG 支持透明背景且无损（适合截图/UI）；JPG 体积小但不支持透明（适合实物照片）。",
          "发给印刷厂或前端开发的 Logo 给 SVG；电脑软件截图存 PNG；风景人像存 JPG。",
          "https://developer.mozilla.org/zh-CN/docs/Web/SVG", "MDN SVG 教程"),
        g("fmt-codec", "H.264 / H.265 (HEVC) / AV1", "主流视频压缩编码标准", "文件与影音",
          "H.264 兼容性宇宙第一（老手机/老电视/微信都能播）；H.265 和开源免版税的 AV1 同画质体积只有 H.264 的一半左右，适合 4K 高清归档。",
          "发微信或给客户看的演示视频一律压成 MP4 (H.264 + AAC)，绝不翻车。",
          "https://ffmpeg.org/documentation.html", "FFmpeg 官方文档"),
        g("fmt-crf", "CRF / Bitrate (码率)", "恒定质量因子 / 视频码率", "文件与影音",
          "压制视频时，Bitrate 固定每秒数据量；CRF 则让编码器按画面复杂度智能分配码率（H.264 常用 20–26，数字越小画质越清、体积越大）。",
          "录屏教程画面静止多，用 CRF 26 往往能把 500MB 录屏无感压到 30MB。",
          "https://trac.ffmpeg.org/wiki/Encode/H.264", "FFmpeg H.264 CRF 指南"),
        g("fmt-pdfa", "PDF / PDF/A / OCR", "便携文档 / 长期归档 PDF / 光学文字识别", "文件与影音",
          "普通扫描件 PDF 其实是“把图片包进 PDF”，没法复制文字；经过 OCR 识别后会叠加上一层透明可搜索文字；PDF/A 则嵌入全部字体确保几十年后排版不变。",
          "遇到不能复制文字的扫描合同，用 Umi-OCR 离线识别即可提取正文。",
          "https://github.com/hiroi-sora/Umi-OCR", "Umi-OCR 离线文字识别"),
        g("fmt-md", "Markdown (.md)", "轻量级纯文本排版标记语言", "文件与影音",
          "用 `# 标题`、`**加粗**`、`> 引用` 等极简符号写带排版的文档，本质是纯文本，永远不怕软件倒闭打不开，是笔记、技术文档和 AI 对话的通用语言。",
          "ToolShelf 导出的软件清单 .md 文件可直接拖进 Obsidian、Typora 或 GitHub 阅读。",
          "https://markdown.com.cn/", "Markdown 中文教程"),
        g("fmt-dpi", "DPI / PPI / 分辨率", "打印像素密度 / 屏幕像素密度", "文件与影音",
          "屏幕显示看像素分辨率（如 1920×1080）与 PPI；纸质印刷看 DPI（普通办公 150 DPI 够用，精印画册/证件照需 300 DPI）。",
          "做易拉宝、名片或论文插图投稿前，先确认图片导出分辨率达到 300 DPI。",
          "https://zh.wikipedia.org/wiki/%E6%AF%8F%E8%8B%B1%E5%AF%B8%E7%82%B9%E6%95%B0", "DPI 词条"),

        // ==================== 3. 电脑与硬件 ====================
        g("hw-uac", "UAC", "用户账户控制（管理员权限弹窗）", "电脑与硬件",
          "Windows 的核心安全防线：当程序想修改系统目录、注册表或底层硬件时弹出盾牌确认框，防止木马静默破坏系统。",
          "运行 DiskGenius、SpaceSniffer 或修改 Hosts 时，右键选“以管理员身份运行”触发 UAC。",
          "https://learn.microsoft.com/zh-cn/windows/security/application-security/application-control/user-account-control/", "微软 UAC 官方说明"),
        g("hw-nvme", "NVMe / SATA / PCIe 4.0", "固态硬盘高速传输协议与通道", "电脑与硬件",
          "SATA 固态硬盘速度上限约 550 MB/s；走 PCIe 通道的 NVMe M.2 固态硬盘速度可达 3500–7400 MB/s（PCIe 4.0）甚至 14000 MB/s（PCIe 5.0）。",
          "新买笔记本或加装固态时，用 CrystalDiskInfo 一眼看清跑在 PCIe 几代几通道。",
          "https://crystalmark.info/en/software/crystaldiskinfo/", "CrystalDiskInfo 官网"),
        g("hw-4k", "4K 对齐 / S.M.A.R.T.", "固态硬盘扇区对齐 / 硬盘健康自检数据", "电脑与硬件",
          "4K 对齐让文件系统读写块与 SSD 物理闪存页对齐，避免写入放大和掉速；S.M.A.R.T. 记录硬盘温度、通电时间、坏块和剩余寿命百分比。",
          "买二手硬盘或新装机后，必查通电次数、通电小时数与 0E/健康度指标。",
          "https://zh.wikipedia.org/wiki/S.M.A.R.T.", "S.M.A.R.T. 指标详解"),
        g("hw-uefi", "UEFI / GPT / MBR", "现代主板引导模式与硬盘分区表", "电脑与硬件",
          "老式 Legacy BIOS 配 MBR 分区表（单盘上限 2TB、最多 4 主分区）；现代 Win10/11 标配 UEFI + GPT 分区表，开机更快且支持超大硬盘。",
          "用 Rufus 或 Ventoy 制作 Win11 启动 U 盘时，默认选 GPT (UEFI) 模式。",
          "https://rufus.ie/zh/", "Rufus 启动盘官网"),
        g("hw-tpm", "TPM 2.0 / Secure Boot", "可信平台模块 / 安全启动", "电脑与硬件",
          "主板/CPU 内置的硬件加密芯片与防恶意引导机制，用于 BitLocker 磁盘加密和 Windows 11 官方安装校验。",
          "老电脑想升级 Win11 遇到 TPM 提示时，Rufus 写盘界面可一键勾选绕过检测。",
          "https://learn.microsoft.com/zh-cn/windows/security/hardware-security/tpm/trusted-platform-module-overview", "微软 TPM 说明"),
        g("hw-webview2", "WebView2 / Electron", "系统共享内核 vs 自带浏览器内核", "电脑与硬件",
          "Electron 应用每个都要打包一整套 ~150MB 的 Chromium 浏览器；Tauri/WebView2 直接复用 Win10/11 系统自带的 Edge 渲染引擎，软件体积只有 3–5MB。",
          "这就是为什么 ToolShelf 塞进这么多功能依然只有 4 MB 多、启动毫秒级。",
          "https://developer.microsoft.com/zh-cn/microsoft-edge/webview2/", "微软 WebView2 官网"),
        g("hw-portable", "Portable (绿色便携版)", "免安装不写系统注册表的独立软件", "电脑与硬件",
          "所有程序文件和配置都自包含在一个文件夹内，拷进 U 盘换台电脑双击即用，删掉文件夹不留任何系统垃圾。",
          "去官网下载工具时看到 ZIP / Portable / 便携版，通常比 Installer 安装版更干净。",
          "https://portableapps.com/", "PortableApps 绿软社区"),
        g("hw-ddcci", "DDC/CI", "显示器硬件通信控制协议", "电脑与硬件",
          "允许电脑显卡直接通过 HDMI / DisplayPort / Type-C 线发送指令调节台式机外接显示器的真实背光亮度和对比度，无需伸手按显示器底部的难用实体按键。",
          "搭配 Twinkle Tray (Win) 或 MonitorControl (Mac) 即可在托盘滑动调亮度。",
          "https://twinkletray.com/", "Twinkle Tray 官网"),

        // ==================== 4. 网络与安全 ====================
        g("net-localhost", "localhost / 127.0.0.1 / 0.0.0.0", "本机回环地址与全网卡监听", "网络与安全",
          "localhost 和 127.0.0.1 都指向“你当前这台电脑自己”，数据绝不出网卡；0.0.0.0 表示监听本机所有网卡（允许同局域网手机/其他电脑访问）。",
          "本地跑服务只给自己用绑定 127.0.0.1 更安全；想让手机扫码连进来则监听 0.0.0.0。",
          "https://zh.wikipedia.org/wiki/Localhost", "Localhost 词条"),
        g("net-dns", "DNS / Hosts 文件", "域名解析系统 / 本机静态域名映射表", "网络与安全",
          "DNS 就像互联网的“电话簿”，把 github.com 翻译成 IP 地址；系统里的 Hosts 文件优先级高于外部 DNS，可用来本地开发测试或屏蔽指定域名。",
          "修改完 Hosts 如果没生效，在命令行跑一次 `ipconfig /flushdns` 清缓存。",
          "https://zh.wikipedia.org/wiki/Hosts%E6%96%87%E4%BB%B6", "Hosts 文件详解"),
        g("net-port", "Port (端口) / TCP / UDP", "网络服务门牌号与传输协议", "网络与安全",
          "如果 IP 地址是小区楼栋号，端口（0–65535）就是具体房间号（如 80=HTTP、443=HTTPS、22=SSH、3306=MySQL）；TCP 可靠有序，UDP 更快低延迟。",
          "启动本地工具报错 `Address already in use` 时，用 ToolShelf 的“端口雷达”一键查谁占了。",
          "https://zh.wikipedia.org/wiki/TCP/UDP%E7%AB%AF%E5%8F%A3%E5%88%97%E8%A1%A8", "常见端口号速查表"),
        g("net-https", "HTTPS / SSL / TLS 证书", "加密传输安全协议", "网络与安全",
          "在普通 HTTP 上加了 TLS 加密层和权威机构签发的数字证书，确保你在浏览器里输入的密码、银行卡和文档在传输途中不被运营商或公共 Wi-Fi 窃听篡改。",
          "看到浏览器地址栏锁头图标表示连接已加密；免费证书常用 Let's Encrypt。",
          "https://letsencrypt.org/zh-cn/", "Let's Encrypt 免费证书官网"),
        g("net-sha256", "SHA-256 / MD5 校验值", "文件数字指纹（防下载篡改）", "网络与安全",
          "给任意文件算出的唯一一串 64 位十六进制“指纹”；哪怕文件被黑客偷偷改了 1 个字节，SHA-256 也会完全面目全非。MD5 较老仅做防损坏，安全验真请认准 SHA-256。",
          "下载系统 ISO 或开源软件后，PowerShell 跑 `Get-FileHash 文件名` 核对官网 SHA-256。",
          "https://www.virustotal.com/", "VirusTotal 在线多引擎文件安检"),
        g("net-2fa", "2FA / TOTP / Passkey", "两步验证 / 动态口令 / 通行密钥", "网络与安全",
          "2FA 在密码之外增加第二道验证；TOTP 是每 30 秒刷新一次的 6 位离线动态验证码（推荐用 Ente Auth / KeePassXC 保管并备份种子）；Passkey 是基于指纹/面容的无密码登录新标准。",
          "GitHub、邮箱、云盘等核心账号务必开启 2FA，并把恢复码离线打印或加密备份。",
          "https://2fa.directory/", "2FA 支持网站查询目录"),
        g("net-ssh", "SSH / SFTP", "安全外壳远程登录与加密文件传输", "网络与安全",
          "运维和开发者远程连接 Linux 服务器的标准加密协议（默认 22 端口）；SFTP 走同一条 SSH 加密通道传文件，比老旧明文 FTP 安全得多。",
          "配合公钥免密登录，用 PuTTY、Tabby、WinSCP 或 Windows Terminal 秒连服务器。",
          "https://www.openssh.com/", "OpenSSH 官网"),
        g("net-cors", "CORS / Proxy (代理)", "跨域资源共享 / 请求中转代理", "网络与安全",
          "浏览器安全机制默认禁止 A 网站网页代码直接读 B 网站接口，需要服务端返回 CORS 允许头；反向代理（如 Nginx）则作为中间人帮客户端转发和汇总请求。",
          "前端调后端接口报 CORS 错，不是代码写坏了，而是后端响应头没放行该来源域名。",
          "https://developer.mozilla.org/zh-CN/docs/Web/HTTP/CORS", "MDN CORS 跨域详解"),

        // ==================== 5. 编程与开发 ====================
        g("dev-path", "PATH 环境变量", "系统命令行可执行程序搜索路径", "编程与开发",
          "当你在终端直接敲 `git`、`python`、`ffmpeg` 而不用打完整路径时，系统就是按顺序从 PATH 列出的所有文件夹里去翻找对应的 .exe。",
          "装完软件终端仍提示“不是内部或外部命令”，90% 是没把它的 bin 目录加进 PATH（或没重启终端）。",
          "https://learn.microsoft.com/zh-cn/windows/win32/procthread/environment-variables", "微软环境变量文档"),
        g("dev-git", "Git / Commit / Branch / PR", "分布式版本控制核心概念", "编程与开发",
          "Commit 是代码的一次存档快照；Branch 是互不干扰的平行开发分支；PR (Pull Request) 是把你的分支代码提交给仓库审核合并的请求。",
          "养成“改大功能前先切分支、小步高频 Commit”的习惯，代码永远不怕改崩。",
          "https://git-scm.com/book/zh/v2", "Pro Git 官方中文免费书"),
        g("dev-api", "API / RESTful / JSON / Webhook", "应用程序编程接口与数据交换", "编程与开发",
          "API 是软件之间沟通的约定菜单；JSON 是最通用的轻量键值对数据格式；Webhook 则是“事件发生时由对方主动发通知推给你”的反向回调机制。",
          "调试接口推荐纯本地开源的 Bruno，无需注册登录也不上传密钥到云端。",
          "https://developer.mozilla.org/zh-CN/docs/Web/HTTP/Methods", "MDN HTTP 请求方法参考"),
        g("dev-docker", "Docker / 容器 / 镜像", "轻量级应用沙盒打包技术", "编程与开发",
          "把程序和它依赖的所有运行库打包成一个标准“镜像 (Image)”，运行起来就是隔离的“容器 (Container)”，彻底终结“在我电脑上明明能跑”的环境地狱。",
          "Mac 强烈推荐轻快的 OrbStack，Windows 用 WSL2 + Docker，Linux 可用 Podman。",
          "https://docs.docker.com/", "Docker 官方文档"),
        g("dev-license", "MIT / Apache-2.0 / GPLv3", "常见开源软件许可证区别", "编程与开发",
          "MIT 和 Apache-2.0 最宽松，允许免费商用与闭源修改（只需保留原作者版权声明）；GPLv3 具“传染性”，修改后若对外分发也必须同步开源源码。",
          "公司在商业产品里引用开源库前，先看仓库根目录的 LICENSE 文件避免法务风险。",
          "https://choosealicense.com/", "Choose a License 开源协议速查"),
        g("dev-semver", "SemVer (v2.3.0)", "语义化版本号规范", "编程与开发",
          "格式为 `主版本.次版本.修订号`：主版本升代表不兼容大改，次版本升代表向下兼容的新功能，修订号升代表纯 Bug 修复。",
          "ToolShelf 从 v2.1.0 升级到 v2.3.0 表示新增了内置工具与知识库功能且完全兼容旧配置。",
          "https://semver.org/lang/zh-CN/", "语义化版本 2.0 中文规范"),
        g("dev-regex", "Regex (正则表达式)", "强大的文本模式匹配语法", "编程与开发",
          "用简洁规则描述一类字符串（如 `\\d{4}-\\d{2}-\\d{2}` 匹配所有日期），在批量改名、清洗日志、VS Code/Notepad++ 批量替换中效率极高。",
          "记不住正则语法没关系，去 regex101 实时可视化高亮测试一眼就能看懂。",
          "https://regex101.com/", "Regex101 实时正则测试工具"),
        g("dev-ci", "CI / CD (GitHub Actions)", "持续集成与持续交付自动化流水线", "编程与开发",
          "每次推送代码或打版本标签时，云端虚拟机自动跑测试、编译 Windows/macOS/Linux 安装包并发布到 Releases，彻底告别手动打包。",
          "ToolShelf 的三端发布就是靠 `.github/workflows/release.yml` 全自动完成的。",
          "https://docs.github.com/zh/actions", "GitHub Actions 中文文档"),

        // ==================== 6. AI 与大模型 ====================
        g("ai-llm", "LLM / Token / Context Window", "大语言模型 / 词元 / 上下文窗口", "AI与大模型",
          "LLM 是基于海量文本训练的语言模型；Token 是模型计费与切分文字的最小单位（1 个汉字约 1.5–2 Token）；Context Window 是单次对话模型能记住的最大总长度。",
          "长对话变慢或遗忘前面细节时，说明快触顶上下文窗口了，可开启新对话或做阶段总结。",
          "https://tiktokenizer.vercel.app/", "Token 切分可视化工具"),
        g("ai-prompt", "Prompt Engineering / System Prompt", "提示词工程 / 系统人设指令", "AI与大模型",
          "写清「角色 + 背景 + 任务 + 输出格式 + 约束条件」能让 AI 输出质量提升一个档次；System Prompt 则是贯穿整场对话的最高优先级全局规则。",
          "把高频好用的 Prompt 存在 ToolShelf 的“模板与命令箱”里，用 `{{变量}}` 填空秒复现。",
          "https://www.promptingguide.ai/zh", "Prompt Engineering 中文指南"),
        g("ai-rag", "RAG (检索增强生成)", "外挂知识库检索增强技术", "AI与大模型",
          "在 AI 回答前，先从你的本地文档/公司制度库里检索出最相关的段落喂给模型作为参考依据，大幅减少 AI“一本正经胡说八道（幻觉）”。",
          "企业做内部客服或个人读几百篇论文时，RAG 比重新训练模型便宜且精准得多。",
          "https://zh.wikipedia.org/wiki/%E6%A3%80%E7%B4%A2%E5%A2%9E%E5%BC%BA%E7%94%9F%E6%88%90", "RAG 技术词条"),
        g("ai-mcp", "MCP (Model Context Protocol)", "模型上下文协议（AI 的 USB-C 接口）", "AI与大模型",
          "统一 AI 助手连接本地文件、数据库、浏览器、GitHub、Notion 等外部工具的开放标准协议，装上对应 MCP Server 就能让 AI 安全调用工具干活。",
          "以前每个工具要写一套专用插件，现在遵循 MCP 协议一次开发到处通用。",
          "https://modelcontextprotocol.io/", "MCP 官方协议文档"),
        g("ai-agent", "AI Agent / Skill / Workflow", "智能体 / 技能包 / 自动化工作流", "AI与大模型",
          "普通聊天机器人只“动嘴回答”；AI Agent 具备规划、调用工具、读报错自修复的闭环执行力；Skill 则是封装给 Agent 复用的标准化经验说明书。",
          "把重复的多步操作沉淀成 Skill，下次只需一句话就能让 Agent 按既定规范稳定交付。",
          "https://huggingface.co/", "Hugging Face 开源 AI 社区"),
        g("ai-quant", "GGUF / 量化 (Q4_K_M) / Ollama", "本地离线运行大模型的常见格式与工具", "AI与大模型",
          "量化把模型权重从 16 位压缩到 4 位（如 Q4_K_M），在几乎不降智的前提下把显存需求砍到 1/4；GGUF 是主流单文件格式，Ollama 可一键在个人电脑离线跑大模型。",
          "普通 16GB 内存/8GB 显存电脑用 Ollama 跑 7B/8B Q4 量化模型即可流畅纯离线对话。",
          "https://ollama.com/", "Ollama 本地大模型官网"),
    ]
}

pub fn load_all_glossary(data_dir: &Path) -> Vec<GlossaryItem> {
    let mut list = builtin_glossary();
    if let Ok(text) = fs::read_to_string(custom_glossary_path(data_dir)) {
        if let Ok(mut custom) = serde_json::from_str::<Vec<GlossaryItem>>(&text) {
            for c in &mut custom {
                c.is_custom = true;
            }
            list.extend(custom);
        }
    }
    list
}

pub fn save_custom_glossary(
    data_dir: &Path,
    mut item: GlossaryItem,
) -> Result<Vec<GlossaryItem>, String> {
    if item.term.trim().is_empty() || item.explanation.trim().is_empty() {
        return Err("术语名称与解释内容不能为空".to_string());
    }
    item.is_custom = true;
    if item.id.trim().is_empty() {
        item.id = format!("gloss-{}", now_datetime_str().replace([' ', ':', '-'], ""));
    }
    let mut customs: Vec<GlossaryItem> = fs::read_to_string(custom_glossary_path(data_dir))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    customs.push(item);
    let json = serde_json::to_string_pretty(&customs).map_err(|e| e.to_string())?;
    fs::write(custom_glossary_path(data_dir), json).map_err(|e| e.to_string())?;
    Ok(load_all_glossary(data_dir))
}

pub fn delete_custom_glossary(data_dir: &Path, id: &str) -> Result<Vec<GlossaryItem>, String> {
    let mut customs: Vec<GlossaryItem> = fs::read_to_string(custom_glossary_path(data_dir))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    customs.retain(|x| x.id != id);
    let json = serde_json::to_string_pretty(&customs).map_err(|e| e.to_string())?;
    fs::write(custom_glossary_path(data_dir), json).map_err(|e| e.to_string())?;
    Ok(load_all_glossary(data_dir))
}
