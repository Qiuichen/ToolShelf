use crate::time_util::{format_bytes, now_datetime_str};
use serde::{Deserialize, Serialize};
use std::env;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

// ============================================================================
// 1. CmdShelf — Pure Offline Command & Office Prompt Template Library
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CmdTemplate {
    pub id: String,
    pub title: String,
    pub group: String, // "办公公式" | "视频与图片" | "Git与开发" | "Windows排障" | "自定义模板"
    pub description: String,
    pub template: String,
    #[serde(default)]
    pub is_custom: bool,
}

fn custom_templates_path(data_dir: &Path) -> PathBuf {
    data_dir.join("cmd_templates.json")
}

fn t(id: &str, title: &str, group: &str, desc: &str, tpl: &str) -> CmdTemplate {
    CmdTemplate {
        id: id.into(),
        title: title.into(),
        group: group.into(),
        description: desc.into(),
        template: tpl.into(),
        is_custom: false,
    }
}

pub fn builtin_cmd_templates() -> Vec<CmdTemplate> {
    vec![
        // ==================== 1. 财务与表格 (10) ====================
        t("excel-xlookup", "Excel XLOOKUP 跨表精准查找", "财务与表格",
          "替代老旧 VLOOKUP，不受列顺序限制，查不到自动返回友好提示",
          "=XLOOKUP({{查找值单元格:A2}}, {{查找区域:Sheet2!A:A}}, {{返回区域:Sheet2!B:B}}, \"{{未找到提示:未找到}}\")"),
        t("excel-sumifs", "Excel SUMIFS 多条件汇总求和", "财务与表格",
          "按部门、科目与日期范围多条件统计报销、营收或成本总额",
          "=SUMIFS({{求和金额列:C:C}}, {{条件列1:A:A}}, \"{{条件值1:研发部}}\", {{日期列:B:B}}, \">={{起始日期:2026-01-01}}\")"),
        t("excel-dedup-count", "Excel 标记重复发票/单号（防重复报销）", "财务与表格",
          "自动扫描整列发票号码或订单号，出现超过 1 次立即标红预警",
          "=IF(COUNTIF({{发票号列:A:A}}, {{当前单元格:A2}})>1, \"重复预警\", \"正常\")"),
        t("fin-tax-exclude", "Excel 含税金额反算不含税价与税额", "财务与表格",
          "常见 13% / 9% / 6% / 3% / 1% 增值税含税总额一键拆分不含税价（保留 2 位小数）",
          "不含税金额：=ROUND({{含税单元格:B2}}/(1+{{税率小数:0.06}}), 2)\n增值税税额：=ROUND({{含税单元格:B2}}-{{含税单元格:B2}}/(1+{{税率小数:0.06}}), 2)"),
        t("fin-recon-diff", "Excel 银行流水与财务账目自动对账找差异", "财务与表格",
          "对比两张表同一单号的金额是否一致，瞬间标出少记、多记或漏单",
          "=IFERROR(IF(ROUND({{本表金额:C2}}-XLOOKUP({{单号:A2}},{{对账表A列:Sheet2!A:A}},{{对账表金额列:Sheet2!C:C}}),2)=0,\"一致\",\"差额:\"&TEXT({{本表金额:C2}}-XLOOKUP({{单号:A2}},{{对账表A列:Sheet2!A:A}},{{对账表金额列:Sheet2!C:C}}),\"0.00\")),\"对方缺单\")"),
        t("excel-id-birth", "Excel 从 18 位身份证提取出生日期与年龄", "财务与表格",
          "人事与薪酬统计高频公式：自动解析出生日期与周岁",
          "出生日期：=TEXT(MID({{身份证格:A2}},7,8),\"0000-00-00\")\n当前周岁：=DATEDIF(TEXT(MID({{身份证格:A2}},7,8),\"0000-00-00\"),TODAY(),\"Y\")"),
        t("excel-id-gender", "Excel 从 18 位身份证自动提取性别", "财务与表格",
          "根据第 17 位奇偶性自动输出男/女",
          "=IF(MOD(MID({{身份证格:A2}},17,1),2)=1,\"男\",\"女\")"),
        t("excel-gross-margin", "Excel 毛利率与同比增长率防报错公式", "财务与表格",
          "自动套用 IFERROR 防止去年同期为 0 时出现难看的 #DIV/0!",
          "毛利率：=IFERROR(({{收入格:B2}}-{{成本格:C2}})/{{收入格:B2}}, 0)\n同比增长：=IFERROR(({{本期格:B2}}-{{同期格:D2}})/ABS({{同期格:D2}}), 0)"),
        t("fin-invoice-notice", "财务开票资料标准发送模板", "财务与表格",
          "发给供应商或客户的完整开票信息，避免错开专票/普票反复红冲",
          "【{{公司名称:XX科技有限公司}} 开票信息】\n发票类型：{{发票类型:增值税专用发票（数电票）}}\n公司抬头：{{公司名称:XX科技有限公司}}\n纳税人识别号：{{税号:91110000XXXXXXXXXX}}\n开户银行：{{开户行:招商银行XX支行}}\n银行账号：{{账号:1109XXXXXXXXXX}}\n收票邮箱：{{收票邮箱:finance@company.com}}"),
        t("fin-reimburse-remind", "月底报销与发票催交群公告模板", "财务与表格",
          "财务月底关账前发部门群的清晰通知，减少临时补票",
          "【{{月份:12}}月费用报销关账提醒】\n各位同事好，本月财务关账截止时间为 {{截止时间:12月28日 17:00}}。\n1. 请尽快在 OA 提交本月差旅、招待及采购报销单；\n2. 数电票请务必同时上传 PDF 与 XML 原件；\n3. 逾期未交单据将顺延至下月入账，感谢配合！"),

        // ==================== 2. 办公与沟通 (7) ====================
        t("office-meeting-summary", "会议纪要与行动项标准模板", "办公与沟通",
          "会后 1 分钟整理发群，明确核心结论、负责人与截止日期",
          "【{{会议主题:项目周会}} 会议纪要】\n时间：{{时间:2026-12-19}} | 参会人：{{参会人:全体成员}}\n\n一、核心结论\n1. {{结论1:确认下周版本发布计划}}\n\n二、待办行动项 (Action Items)\n- [ ] {{事项1:完成上线前验收}}（负责人：{{负责人1:张三}}，截止：{{截止1:本周五}}）\n- [ ] {{事项2:同步客户培训文档}}（负责人：{{负责人2:李四}}，截止：{{截止2:下周一}}）"),
        t("office-weekly-report", "高情商结构化周报模板（结果导向）", "办公与沟通",
          "按“核心成果 + 风险阻塞 + 下周重点”三段式呈现，领导一眼看懂价值",
          "【{{姓名:我}} - {{周期:第51周}} 工作周报】\n\n一、本周核心成果（已完成）\n1. {{成果1:完成核心模块上线，处理效率提升30%}}\n2. {{成果2:闭环历史遗留问题 5 项}}\n\n二、当前风险与需协调事项\n- {{风险1:需设计侧在周三前确认终版切图}}\n\n三、下周工作计划\n1. {{计划1:推进 v2.3 版本灰度发布与数据复盘}}"),
        t("office-cross-req", "跨部门协作需求对接单", "办公与沟通",
          "把背景、交付物标准和期望截止日一次说清，大幅减少来回拉扯",
          "【协作需求】{{需求标题:官网活动页素材支持}}\n背景与目标：{{背景:配合月底大促推广，预计带来 20% 咨询转化}}\n期望交付物：{{交付物:主视觉 Banner (1920x600 PNG) + 移动端长图}}\n期望完成时间：{{截止时间:本周四 18:00}}\n对接人：{{对接人:王五}}（随时可拉短会确认细节）"),
        t("office-delay-warn", "项目进度延期风险提前预警模板", "办公与沟通",
          "遇到突发阻塞时提前同步现状与备选方案，掌握沟通主动权",
          "【进度风险同步】{{项目名:Q4 数据看板}}\n原定节点：{{原定时间:12月20日}} → 预计调整为：{{新时间:12月23日}}\n核心原因：{{原因:上游接口字段变更需联调回归}}\n应对方案：已拆分为两期，核心指标页按原计划交付，明细导出延后 2 个工作日。\n如需优先保全部功能，需协调 {{支持方:后端同事}} 支援 1 人日。"),
        t("office-leave", "规范请假与工作交接申请模板", "办公与沟通",
          "写明工作交接人与紧急联系方式，审批秒通过",
          "【请假申请】{{假别:年假/事假}}\n时间：{{开始时间:12月24日 09:00}} 至 {{结束时间:12月25日 18:00}}（共 {{天数:2}} 天）\n工作交接：日常事务已委托 {{交接人:李四}} 暂代处理，相关文档已归档至群文件。\n紧急联系：微信/手机可正常联系，感谢领导审批！"),
        t("office-file-naming", "团队统一文档版本命名规范", "办公与沟通",
          "告别“最终版_最终最终版_不改了.docx”的命名灾难",
          "{{日期:20261219}}_{{项目或模块:年度预算方案}}_{{文档类型:汇报PPT}}_{{版本:v1.2}}_{{作者:张三}}"),
        t("office-client-followup", "客户报价/方案跟进温和催促模板", "办公与沟通",
          "不显生硬地推进客户决策，附带清晰下一步动作",
          "{{客户称呼:张总}}您好！前两天发您的《{{方案名:企业版合作方案与报价}}》不知您这边是否方便审阅？\n针对您上次重点关注的「{{关注点:数据纯本地离线安全}}」，我们补充了一份 1 页对比说明。如您本周 {{建议时间:周四下午}} 方便，可约 15 分钟线上演示答疑，期待您的反馈！"),

        // ==================== 3. AI 提示词 (6) ====================
        t("ai-polish-report", "AI 提示词：周报/汇报材料专业润色提炼", "AI提示词",
          "把流水账工作记录一键转化为数据化、结果导向的高级管理汇报",
          "请你扮演资深互联网/企业管理顾问，将我下面的工作流水账改写为一份给 {{汇报对象:部门总监}} 看的精炼汇报。\n要求：\n1. 按「核心结果（量化价值）」「关键进展」「风险与需支持项」分组；\n2. 去除口水话，每条不超过 35 字，突出业务影响；\n3. 保持专业克制，不编造我未提供的数据。\n\n原始记录：\n{{粘贴原始记录:本周修了几个bug，开了两次需求会}}"),
        t("ai-doc-summary", "AI 提示词：长文档/合同核心摘要与风险排查", "AI提示词",
          "快速吃透几十页方案、制度或合同，自动抽离关键条款与潜在坑点",
          "请帮我深度阅读以下《{{文档类型:合作合同/需求文档}}》，并严格按以下 4 部分输出：\n1. 【一句话核心结论】\n2. 【关键时间节点、金额与交付指标】（用 Markdown 表格列出）\n3. 【对我方最需要注意的 3–5 个潜在风险或模糊条款】\n4. 【建议下一步确认的问题清单】\n\n文档正文：\n{{粘贴正文:在此粘贴文档内容}}"),
        t("ai-email-bilingual", "AI 提示词：中英文专业商务邮件双向润色", "AI提示词",
          "写外企邮件或对接海外客户时，保持礼貌地道且直奔主题",
          "请将下面这段中文草稿润色并翻译成自然、地道、礼貌的 {{语言风格:简洁美式商务英文}} 邮件（附带一个精准的邮件 Subject 标题，避免生硬中式直译）：\n\n邮件意图：{{意图:礼貌跟进对方确认发票与付款时间}}\n草稿内容：\n{{草稿:您好，请问上次的发票收到了吗？大概什么时候能安排付款？}}"),
        t("ai-excel-formula", "AI 提示词：自然语言秒生成复杂 Excel 公式", "AI提示词",
          "不用死记嵌套函数，直接描述表格列结构让 AI 写出可直接粘贴的公式",
          "你是 Excel 与财务表格专家。我的表格结构如下：\n- {{表结构描述:A列是日期，B列是部门，C列是报销类别，D列是金额}}\n\n请帮我写出可以直接粘贴到 {{目标单元格:E2}} 的公式，实现目标：{{目标需求:统计2026年12月研发部差旅费总和}}。\n要求：优先兼容 Office 2021 / WPS，同时解释公式每一段的作用，并标注常见报错防踩坑点。"),
        t("ai-debug-expert", "AI 提示词：代码报错精准定位与最小修复", "AI提示词",
          "直接定位根因并给出最小改动方案，避免 AI 胡乱重写整个文件",
          "请你作为资深 {{语言框架:Rust / TypeScript}} 工程师分析下面这个报错：\n- 运行环境：{{环境:Windows 11 + Rust 1.85}}\n- 报错日志：\n```\n{{报错信息:粘贴完整报错}}\n```\n- 相关代码片段：\n```\n{{代码片段:粘贴出错附近20行代码}}\n```\n请输出：1) 根本原因（2句话内）；2) 最小侵入式修复补丁；3) 如何防止同类问题复发。"),
        t("ai-decision-matrix", "AI 提示词：多方案选型对比决策表", "AI提示词",
          "软件选型、采购比价、技术架构决策时一键生成客观评分矩阵",
          "我需要在以下候选项中做选型决策：{{候选项:方案A、方案B、方案C}}。\n核心应用场景是：{{使用场景:团队10人纯离线文档管理与协作}}，最看重的维度是：{{评估维度:成本、数据隐私、学习门槛、后期维护}}。\n请用 Markdown 表格做横向对比，明确指出每个方案最大的“劝退点”，最后给出明确的首选建议。"),

        // ==================== 4. 编程与开发 (10) ====================
        t("git-undo-commit", "Git 撤销最近一次提交（保留修改代码）", "编程与开发",
          "提交信息写错或漏改文件时，安全撤回到暂存区绝不丢代码",
          "git reset --soft HEAD~{{回退提交数:1}}"),
        t("git-stash-switch", "Git 临时暂存当前改动并切分支修紧急 Bug", "编程与开发",
          "活干到一半要切分支救急，先存栈再切回恢复",
          "git stash push -m \"{{备注:wip}}\" && git checkout {{目标分支:main}}\n# 修完切回后恢复：git stash pop"),
        t("git-force-sync", "Git 放弃本地改动，强制与远端分支完全同步", "编程与开发",
          "本地分支改乱了想一键恢复到和 origin 远端一模一样（慎用：会清空未提交改动）",
          "git fetch origin && git reset --hard origin/{{远端分支名:main}}"),
        t("git-clean-tag", "Git 删除本地与远端错误标签 (Tag)", "编程与开发",
          "发版标签打错时一键清理本地和远端 GitHub 标签",
          "git tag -d {{标签名:v1.0.0}} && git push origin :refs/tags/{{标签名:v1.0.0}}"),
        t("docker-clean", "Docker 清理悬空镜像与无用缓存释放磁盘", "编程与开发",
          "C 盘或服务器硬盘被 Docker 吃满时的安全大扫除命令",
          "docker system df && docker image prune -f && docker builder prune -f"),
        t("docker-run-map", "Docker 后台启动容器并映射端口与本地卷", "编程与开发",
          "标准后台常驻容器启动模板（含自动重启策略）",
          "docker run -d --name {{容器名:my-app}} --restart unless-stopped -p {{宿主机端口:8080}}:{{容器端口:80}} -v \"{{本地目录:./data}}:{{容器目录:/data}}\" {{镜像名:nginx:alpine}}"),
        t("py-venv", "Python 创建并激活独立虚拟环境 (Windows/Linux)", "编程与开发",
          "隔离不同项目的依赖包版本，避免全局 Python 环境污染",
          "python -m venv {{环境目录:.venv}}\n# Windows PowerShell 激活：\n.\\{{环境目录:.venv}}\\Scripts\\Activate.ps1\n# Linux/macOS 激活：\nsource {{环境目录:.venv}}/bin/activate"),
        t("npm-mirror", "Node / npm 切换国内淘宝镜像与清缓存", "编程与开发",
          "解决 npm install 卡死或下载极慢的问题",
          "npm config set registry https://registry.npmmirror.com && npm cache clean --force"),
        t("ssh-keygen", "生成 Ed25519 高强度 SSH 密钥（GitHub/服务器免密）", "编程与开发",
          "比老旧 RSA 更短更快的现代 SSH 密钥标准",
          "ssh-keygen -t ed25519 -C \"{{邮箱备注:user@example.com}}\" -f ~/.ssh/{{密钥文件名:id_ed25519}}"),
        t("curl-post-json", "Curl 本地接口调试（POST JSON + 打印状态码）", "编程与开发",
          "无需打开重型调试工具，终端一行直测后端 API 接口",
          "curl -i -X POST \"{{接口地址:http://127.0.0.1:8080/api/test}}\" -H \"Content-Type: application/json\" -d '{\"{{字段名:key}}\":\"{{字段值:value}}\"}'"),

        // ==================== 5. 影音与图片 (6) ====================
        t("ffmpeg-compress", "FFmpeg 视频高画质压缩瘦身（发微信/OA）", "影音与图片",
          "H.264 黄金兼容压制，CRF 23–28 数字越大体积越小",
          "ffmpeg -i \"{{输入视频:input.mp4}}\" -vcodec libx264 -crf {{画质CRF_23到28:26}} -preset medium -acodec aac -b:a 128k \"{{输出视频:output_min.mp4}}\""),
        t("ffmpeg-cut", "FFmpeg 无损秒剪视频片段（不重新编码）", "影音与图片",
          "数秒内精确掐头去尾或截取精彩片段，零画质损失",
          "ffmpeg -ss {{开始时间:00:01:00}} -to {{结束时间:00:02:30}} -i \"{{输入视频:input.mp4}}\" -c copy \"{{输出视频:clip.mp4}}\""),
        t("ffmpeg-extract-audio", "FFmpeg 提取视频中的纯音频 (MP3)", "影音与图片",
          "把会议录像或网课视频一键提取为高音质音频文件",
          "ffmpeg -i \"{{输入视频:meeting.mp4}}\" -vn -acodec libmp3lame -q:a 2 \"{{输出音频:audio.mp3}}\""),
        t("ffmpeg-gif", "FFmpeg 高清调色板转 GIF 动图", "影音与图片",
          "两步调色板滤镜彻底解决普通转 GIF 画面发灰发花的问题",
          "ffmpeg -i \"{{输入视频:demo.mp4}}\" -vf \"fps={{帧率:12}},scale={{宽度像素:720}}:-1:flags=lanczos,split[s0][s1];[s0]palettegen[p];[s1][p]paletteuse\" \"{{输出GIF:demo.gif}}\""),
        t("ffmpeg-concat", "FFmpeg 多段同规格视频无损拼接合并", "影音与图片",
          "先建 list.txt（每行写 file 'a.mp4'），一秒无损合并多段录像",
          "ffmpeg -f concat -safe 0 -i \"{{清单文件:list.txt}}\" -c copy \"{{输出合并视频:merged.mp4}}\""),
        t("ffmpeg-speed", "FFmpeg 视频静音与倍速处理（2倍速演示）", "影音与图片",
          "把冗长的操作录屏加速成 2 倍速并去除环境杂音",
          "ffmpeg -i \"{{输入视频:screen.mp4}}\" -an -filter:v \"setpts={{倍数倒数_2倍填0.5:0.5}}*PTS\" \"{{输出视频:fast_mute.mp4}}\""),

        // ==================== 6. 系统与排障 (6) ====================
        t("win-port-check", "Windows 命令行速查占用端口并强杀进程", "系统与排障",
          "本地服务端口冲突时的经典两步排障命令",
          "netstat -ano | findstr :{{端口号:8080}}\n# 查出最后一列 PID 后强制结束：\ntaskkill /PID {{进程PID:12345}} /F"),
        t("win-sfc-dism", "Windows 系统文件损坏一键无损修复（管理员）", "系统与排障",
          "系统更新报错、莫名蓝屏或开始菜单失灵时的微软官方修复组合拳",
          "DISM /Online /Cleanup-Image /RestoreHealth && sfc /scannow"),
        t("win-dns-flush", "刷新本地 DNS 缓存（改完 Hosts 立即生效）", "系统与排障",
          "修改 Hosts 或切换网络后让域名解析立即刷新",
          "ipconfig /flushdns"),
        t("win-wifi-pwd", "Windows 查看当前/历史连过的 Wi-Fi 明文密码", "系统与排障",
          "手机连办公室或家里 Wi-Fi 忘了密码时，终端一行直接查出",
          "netsh wlan show profile name=\"{{WiFi名称:MyWiFi}}\" key=clear | findstr \"关键内容 Key\""),
        t("win-find-large", "PowerShell 速查指定目录下最大的前 20 个文件", "系统与排障",
          "不装软件也能瞬间找出某个文件夹里是谁占满了硬盘",
          "Get-ChildItem \"{{目标目录:C:\\Users}}\" -Recurse -File -ErrorAction SilentlyContinue | Sort-Object Length -Descending | Select-Object -First 20 FullName, @{N='MB';E={[math]::Round($_.Length/1MB,1)}}"),
        t("win-file-hash", "PowerShell 计算下载文件的 SHA-256 校验值", "系统与排障",
          "核对官网提供的 SHA-256 指纹，确认安装包未被篡改或下载损坏",
          "Get-FileHash \"{{文件路径:ToolShelf.exe}}\" -Algorithm SHA256"),
    ]
}

pub fn load_all_templates(data_dir: &Path) -> Vec<CmdTemplate> {
    let mut list = builtin_cmd_templates();
    if let Ok(text) = fs::read_to_string(custom_templates_path(data_dir)) {
        if let Ok(mut custom) = serde_json::from_str::<Vec<CmdTemplate>>(&text) {
            for c in &mut custom {
                c.is_custom = true;
            }
            list.extend(custom);
        }
    }
    list
}

pub fn save_custom_template(data_dir: &Path, mut tpl: CmdTemplate) -> Result<Vec<CmdTemplate>, String> {
    if tpl.title.trim().is_empty() || tpl.template.trim().is_empty() {
        return Err("模板标题与内容不能为空".to_string());
    }
    tpl.is_custom = true;
    if tpl.id.trim().is_empty() {
        tpl.id = format!("custom-{}", now_datetime_str().replace([' ', ':', '-'], ""));
    }
    let mut customs: Vec<CmdTemplate> = fs::read_to_string(custom_templates_path(data_dir))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();

    if let Some(ex) = customs.iter_mut().find(|x| x.id == tpl.id) {
        *ex = tpl;
    } else {
        customs.push(tpl);
    }

    let json = serde_json::to_string_pretty(&customs).map_err(|e| e.to_string())?;
    fs::write(custom_templates_path(data_dir), json).map_err(|e| e.to_string())?;
    Ok(load_all_templates(data_dir))
}

pub fn delete_custom_template(data_dir: &Path, id: &str) -> Result<Vec<CmdTemplate>, String> {
    let mut customs: Vec<CmdTemplate> = fs::read_to_string(custom_templates_path(data_dir))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    customs.retain(|x| x.id != id);
    let json = serde_json::to_string_pretty(&customs).map_err(|e| e.to_string())?;
    fs::write(custom_templates_path(data_dir), json).map_err(|e| e.to_string())?;
    Ok(load_all_templates(data_dir))
}

// ============================================================================
// 2. SaveShelf — Software Config & Single-Player Game Save Snapshot Manager
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveTarget {
    pub id: String,
    pub name: String,
    pub kind: String, // "软件配置" | "游戏存档" | "自定义目录"
    pub path: String,
    pub exists: bool,
    pub snapshot_count: usize,
    pub last_snapshot: Option<String>,
    pub is_custom: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotFile {
    pub file_name: String,
    pub full_path: String,
    pub formatted_size: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct CustomSaveRecord {
    id: String,
    name: String,
    kind: String,
    path: String,
}

fn custom_saves_path(data_dir: &Path) -> PathBuf {
    data_dir.join("saveshelf_custom.json")
}

fn snapshots_root(data_dir: &Path) -> PathBuf {
    data_dir.join("snapshots")
}

fn expand_save_path(raw: &str) -> PathBuf {
    let home = env::var("USERPROFILE")
        .or_else(|_| env::var("HOME"))
        .unwrap_or_default();
    let appdata = env::var("APPDATA").unwrap_or_else(|_| format!("{}\\AppData\\Roaming", home));
    let local = env::var("LOCALAPPDATA").unwrap_or_else(|_| format!("{}\\AppData\\Local", home));
    let docs = format!("{}\\Documents", home);
    let expanded = raw
        .replace("%APPDATA%", &appdata)
        .replace("%LOCALAPPDATA%", &local)
        .replace("%DOCUMENTS%", &docs)
        .replace("%USERPROFILE%", &home);
    PathBuf::from(expanded)
}

fn builtin_save_targets() -> Vec<(&'static str, &'static str, &'static str, &'static str)> {
    vec![
        ("cfg-vscode", "VS Code 用户配置与快捷键", "软件配置", "%APPDATA%\\Code\\User"),
        ("cfg-rime", "Rime 小狼毫词库与方案", "软件配置", "%APPDATA%\\Rime"),
        ("cfg-obsidian", "Obsidian 全局配置", "软件配置", "%APPDATA%\\obsidian"),
        ("cfg-everything", "Everything 搜索配置", "软件配置", "%APPDATA%\\Everything"),
        ("cfg-obs", "OBS Studio 场景与推流配置", "软件配置", "%APPDATA%\\obs-studio\\basic"),
        ("cfg-wt", "Windows Terminal 终端配色配置", "软件配置", "%LOCALAPPDATA%\\Packages\\Microsoft.WindowsTerminal_8wekyb3d8bbwe\\LocalState"),
        ("cfg-ssh", "SSH 密钥与连接配置 (~/.ssh)", "软件配置", "%USERPROFILE%\\.ssh"),
        ("game-elden-ring", "艾尔登法环 (Elden Ring) 存档", "游戏存档", "%APPDATA%\\EldenRing"),
        ("game-cyberpunk", "赛博朋克 2077 存档", "游戏存档", "%USERPROFILE%\\Saved Games\\CD Projekt Red\\Cyberpunk 2077"),
        ("game-bg3", "博德之门 3 (BG3) 存档", "游戏存档", "%LOCALAPPDATA%\\Larian Studios\\Baldur's Gate 3\\PlayerProfiles"),
        ("game-stardew", "星露谷物语 (Stardew Valley) 存档", "游戏存档", "%APPDATA%\\StardewValley\\Saves"),
        ("game-terraria", "泰拉瑞亚 (Terraria) 人物与世界存档", "游戏存档", "%DOCUMENTS%\\My Games\\Terraria"),
        ("game-hollowknight", "空洞骑士 (Hollow Knight) 存档", "游戏存档", "%USERPROFILE%\\AppData\\LocalLow\\Team Cherry\\Hollow Knight"),
        ("game-minecraft", "我的世界 (Minecraft) 存档", "游戏存档", "%APPDATA%\\.minecraft\\saves"),
    ]
}

pub fn list_save_targets(data_dir: &Path) -> Vec<SaveTarget> {
    let snap_root = snapshots_root(data_dir);
    let mut out = Vec::new();

    for (id, name, kind, raw_path) in builtin_save_targets() {
        let p = expand_save_path(raw_path);
        let (cnt, last) = count_snapshots(&snap_root.join(id));
        out.push(SaveTarget {
            id: id.to_string(),
            name: name.to_string(),
            kind: kind.to_string(),
            path: p.to_string_lossy().to_string(),
            exists: p.exists(),
            snapshot_count: cnt,
            last_snapshot: last,
            is_custom: false,
        });
    }

    let customs: Vec<CustomSaveRecord> = fs::read_to_string(custom_saves_path(data_dir))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();

    for c in customs {
        let p = PathBuf::from(&c.path);
        let (cnt, last) = count_snapshots(&snap_root.join(&c.id));
        out.push(SaveTarget {
            id: c.id,
            name: c.name,
            kind: c.kind,
            path: c.path,
            exists: p.exists(),
            snapshot_count: cnt,
            last_snapshot: last,
            is_custom: true,
        });
    }

    // Sort existing paths to top so user sees detected saves/configs immediately
    out.sort_by(|a, b| b.exists.cmp(&a.exists).then_with(|| a.name.cmp(&b.name)));
    out
}

fn count_snapshots(dir: &Path) -> (usize, Option<String>) {
    let Ok(rd) = fs::read_dir(dir) else {
        return (0, None);
    };
    let mut names: Vec<String> = rd
        .flatten()
        .map(|e| e.file_name().to_string_lossy().to_string())
        .filter(|n| n.ends_with(".zip"))
        .collect();
    names.sort();
    let last = names.last().cloned();
    (names.len(), last)
}

pub fn add_custom_save_target(
    data_dir: &Path,
    name: String,
    kind: String,
    path: String,
) -> Result<Vec<SaveTarget>, String> {
    if name.trim().is_empty() || !Path::new(path.trim()).exists() {
        return Err("请填写名称并选择存在的文件夹路径".to_string());
    }
    let mut customs: Vec<CustomSaveRecord> = fs::read_to_string(custom_saves_path(data_dir))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    let id = format!(
        "custom-save-{}",
        now_datetime_str().replace([' ', ':', '-'], "")
    );
    customs.push(CustomSaveRecord {
        id,
        name: name.trim().to_string(),
        kind: if kind.trim().is_empty() {
            "自定义目录".to_string()
        } else {
            kind
        },
        path: path.trim().to_string(),
    });
    let json = serde_json::to_string_pretty(&customs).map_err(|e| e.to_string())?;
    fs::write(custom_saves_path(data_dir), json).map_err(|e| e.to_string())?;
    Ok(list_save_targets(data_dir))
}

pub fn create_snapshot(data_dir: &Path, target_id: &str) -> Result<String, String> {
    let targets = list_save_targets(data_dir);
    let target = targets
        .into_iter()
        .find(|t| t.id == target_id)
        .ok_or_else(|| "未找到对应的配置/存档条目".to_string())?;
    let src_dir = Path::new(&target.path);
    if !src_dir.is_dir() {
        return Err(format!("源目录不存在: {}", target.path));
    }

    let snap_dir = snapshots_root(data_dir).join(&target.id);
    fs::create_dir_all(&snap_dir).map_err(|e| format!("创建快照目录失败: {}", e))?;

    let stamp = now_datetime_str()
        .replace(':', "")
        .replace('-', "")
        .replace(' ', "_");
    let zip_path = snap_dir.join(format!("{}_{}.zip", target.id, stamp));

    let file = File::create(&zip_path).map_err(|e| format!("创建快照 ZIP 失败: {}", e))?;
    let mut zip = ZipWriter::new(file);
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);

    let mut file_count = 0usize;
    zip_dir_recursive(src_dir, src_dir, &mut zip, options, &mut file_count)?;
    zip.finish().map_err(|e| format!("完成快照打包失败: {}", e))?;

    let size = fs::metadata(&zip_path).map(|m| m.len()).unwrap_or(0);
    Ok(format!(
        "已为「{}」创建快照（{} 个文件，{}）：{}",
        target.name,
        file_count,
        format_bytes(size),
        zip_path.display()
    ))
}

fn zip_dir_recursive(
    base: &Path,
    current: &Path,
    zip: &mut ZipWriter<File>,
    options: SimpleFileOptions,
    file_count: &mut usize,
) -> Result<(), String> {
    let Ok(rd) = fs::read_dir(current) else {
        return Ok(());
    };
    let mut buf = Vec::new();
    for entry in rd.flatten() {
        let p = entry.path();
        if entry.file_type().is_ok_and(|ft| ft.is_symlink()) {
            continue;
        }
        let rel = p
            .strip_prefix(base)
            .map_err(|e| e.to_string())?
            .to_string_lossy()
            .replace('\\', "/");
        if p.is_dir() {
            // Skip huge cache directories inside configs like Code/User/workspaceStorage cache
            let lower = rel.to_lowercase();
            if lower.contains("cache") || lower.contains("crashdumps") {
                continue;
            }
            zip_dir_recursive(base, &p, zip, options, file_count)?;
        } else if p.is_file() {
            if let Ok(mut f) = File::open(&p) {
                buf.clear();
                if f.read_to_end(&mut buf).is_ok() {
                    let _ = zip.start_file(&rel, options);
                    let _ = zip.write_all(&buf);
                    *file_count += 1;
                }
            }
        }
    }
    Ok(())
}

pub fn list_snapshots(data_dir: &Path, target_id: &str) -> Vec<SnapshotFile> {
    let dir = snapshots_root(data_dir).join(target_id);
    let Ok(rd) = fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut list: Vec<SnapshotFile> = rd
        .flatten()
        .filter_map(|e| {
            let p = e.path();
            if !p.is_file() {
                return None;
            }
            let name = p.file_name()?.to_string_lossy().to_string();
            if !name.ends_with(".zip") {
                return None;
            }
            let sz = e.metadata().map(|m| m.len()).unwrap_or(0);
            Some(SnapshotFile {
                file_name: name,
                full_path: p.to_string_lossy().to_string(),
                formatted_size: format_bytes(sz),
            })
        })
        .collect();
    list.sort_by(|a, b| b.file_name.cmp(&a.file_name));
    list
}

pub fn restore_snapshot(zip_path: &Path, target_dir: &Path) -> Result<String, String> {
    let file = File::open(zip_path).map_err(|e| format!("打开快照文件失败: {}", e))?;
    let mut archive = ZipArchive::new(file).map_err(|e| format!("读取 ZIP 快照失败: {}", e))?;
    fs::create_dir_all(target_dir).map_err(|e| format!("准备还原目录失败: {}", e))?;

    let mut restored = 0usize;
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| e.to_string())?;
        let Some(enclosed) = entry.enclosed_name() else {
            continue;
        };
        let out_path = target_dir.join(enclosed);
        if entry.is_dir() {
            let _ = fs::create_dir_all(&out_path);
        } else {
            if let Some(parent) = out_path.parent() {
                let _ = fs::create_dir_all(parent);
            }
            let mut out_file = File::create(&out_path)
                .map_err(|e| format!("还原文件 {} 失败: {}", out_path.display(), e))?;
            std::io::copy(&mut entry, &mut out_file).map_err(|e| e.to_string())?;
            restored += 1;
        }
    }

    Ok(format!(
        "回档成功！已还原 {} 个文件至 {}",
        restored,
        target_dir.display()
    ))
}
