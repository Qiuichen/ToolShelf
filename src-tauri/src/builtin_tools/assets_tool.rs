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

pub fn builtin_cmd_templates() -> Vec<CmdTemplate> {
    vec![
        CmdTemplate {
            id: "excel-xlookup".into(),
            title: "Excel XLOOKUP 跨表精准查找".into(),
            group: "办公公式".into(),
            description: "替代老旧 VLOOKUP，查不到时自动返回“未找到”".into(),
            template: "=XLOOKUP({{查找值单元格:A2}}, {{查找区域:Sheet2!A:A}}, {{返回区域:Sheet2!B:B}}, \"{{未找到提示:未找到}}\")".into(),
            is_custom: false,
        },
        CmdTemplate {
            id: "excel-sumifs".into(),
            title: "Excel SUMIFS 多条件汇总求和".into(),
            group: "办公公式".into(),
            description: "按部门/日期等多条件统计报销或销售总额".into(),
            template: "=SUMIFS({{求和列:C:C}}, {{条件列1:A:A}}, \"{{条件值1:研发部}}\", {{条件列2:B:B}}, \">={{起始日期:2026-01-01}}\")".into(),
            is_custom: false,
        },
        CmdTemplate {
            id: "excel-dedup-count".into(),
            title: "Excel 标记重复项（防重复报销/录入）".into(),
            group: "办公公式".into(),
            description: "检查当前行单号在整列中是否重复出现".into(),
            template: "=IF(COUNTIF({{检查列:A:A}}, {{当前单元格:A2}})>1, \"重复\", \"正常\")".into(),
            is_custom: false,
        },
        CmdTemplate {
            id: "excel-id-birth".into(),
            title: "Excel 从 18 位身份证提取出生日期".into(),
            group: "办公公式".into(),
            description: "将身份证号码自动转为 YYYY-MM-DD 格式".into(),
            template: "=TEXT(MID({{身份证单元格:A2}},7,8),\"0000-00-00\")".into(),
            is_custom: false,
        },
        CmdTemplate {
            id: "office-meeting-summary".into(),
            title: "会议纪要与行动项标准模板".into(),
            group: "办公公式".into(),
            description: "会后 1 分钟整理发群，明确结论与负责人".into(),
            template: "【{{会议主题:项目周会}} 会议纪要】\n时间：{{时间:2026-12-19}}\n参会人：{{参会人:全体成员}}\n\n一、核心结论\n1. {{结论1:确认下周发布计划}}\n\n二、待办事项 (Action Items)\n- [ ] {{事项1:完成验收文档}}（负责人：{{负责人1:张三}}，截止：{{截止1:周五}}）".into(),
            is_custom: false,
        },
        CmdTemplate {
            id: "ffmpeg-compress".into(),
            title: "FFmpeg 视频高画质压缩瘦身（适合发微信/OA）".into(),
            group: "视频与图片".into(),
            description: "H.264 压制，CRF 23-28 越大体积越小".into(),
            template: "ffmpeg -i \"{{输入视频:input.mp4}}\" -vcodec libx264 -crf {{画质CRF_23到28:26}} -preset medium -acodec aac -b:a 128k \"{{输出视频:output_min.mp4}}\"".into(),
            is_custom: false,
        },
        CmdTemplate {
            id: "ffmpeg-cut".into(),
            title: "FFmpeg 无损秒剪视频片段（不重编码）".into(),
            group: "视频与图片".into(),
            description: "数秒内精确截取指定时间段，零画质损失".into(),
            template: "ffmpeg -ss {{开始时间:00:01:00}} -to {{结束时间:00:02:30}} -i \"{{输入视频:input.mp4}}\" -c copy \"{{输出视频:clip.mp4}}\"".into(),
            is_custom: false,
        },
        CmdTemplate {
            id: "ffmpeg-extract-audio".into(),
            title: "FFmpeg 提取视频中的纯音频 (MP3)".into(),
            group: "视频与图片".into(),
            description: "将会议录像或课程视频导出为音频".into(),
            template: "ffmpeg -i \"{{输入视频:meeting.mp4}}\" -vn -acodec libmp3lame -q:a 2 \"{{输出音频:audio.mp3}}\"".into(),
            is_custom: false,
        },
        CmdTemplate {
            id: "ffmpeg-gif".into(),
            title: "FFmpeg 高清调色板转 GIF 动图".into(),
            group: "视频与图片".into(),
            description: "使用调色板滤镜避免 GIF 发灰发花".into(),
            template: "ffmpeg -i \"{{输入视频:demo.mp4}}\" -vf \"fps={{帧率:12}},scale={{宽度像素:720}}:-1:flags=lanczos,split[s0][s1];[s0]palettegen[p];[s1][p]paletteuse\" \"{{输出GIF:demo.gif}}\"".into(),
            is_custom: false,
        },
        CmdTemplate {
            id: "git-undo-commit".into(),
            title: "Git 撤销最近一次提交（保留修改代码）".into(),
            group: "Git与开发".into(),
            description: "提交写错了或漏改文件，安全撤回到暂存区".into(),
            template: "git reset --soft HEAD~{{回退提交数:1}}".into(),
            is_custom: false,
        },
        CmdTemplate {
            id: "git-clean-tag".into(),
            title: "Git 删除本地与远端错误标签 (Tag)".into(),
            group: "Git与开发".into(),
            description: "发版标签打错时一键清理本地和远端".into(),
            template: "git tag -d {{标签名:v1.0.0}} && git push origin :refs/tags/{{标签名:v1.0.0}}".into(),
            is_custom: false,
        },
        CmdTemplate {
            id: "win-port-check".into(),
            title: "Windows 命令行速查占用端口进程".into(),
            group: "Windows排障".into(),
            description: "快速找出占用指定端口号的 PID".into(),
            template: "netstat -ano | findstr :{{端口号:8080}}".into(),
            is_custom: false,
        },
        CmdTemplate {
            id: "win-sfc-dism".into(),
            title: "Windows 系统文件损坏一键修复（管理员）".into(),
            group: "Windows排障".into(),
            description: "系统蓝屏或组件异常时的官方无损修复命令".into(),
            template: "DISM /Online /Cleanup-Image /RestoreHealth && sfc /scannow".into(),
            is_custom: false,
        },
        CmdTemplate {
            id: "win-dns-flush".into(),
            title: "刷新本地 DNS 缓存（修改 Hosts 后立即生效）".into(),
            group: "Windows排障".into(),
            description: "让刚修改的 Hosts 或域名解析立即生效".into(),
            template: "ipconfig /flushdns".into(),
            is_custom: false,
        },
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
