use crate::time_util::now_datetime_str;
use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use base64::Engine;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SiteEntry {
    pub id: String,
    pub name: String,
    pub category: String, // "游戏与Mod" | "开源与开发" | "软件与安全" | "AI与工具" | "设计与效率" | "自定义网站"
    pub url: String,
    pub description: String,
    #[serde(default)]
    pub is_custom: bool,
    /// Decrypted credential fields (empty if none saved or vault is locked)
    #[serde(default)]
    pub has_credential: bool,
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub password: String,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub totp_secret: String,
    #[serde(default)]
    pub totp_code: String,
    #[serde(default)]
    pub totp_remaining: u64,
    #[serde(default)]
    pub updated_at: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct StoredCredential {
    username: String,
    password: String,
    note: String,
    #[serde(default)]
    totp_secret: String,
    updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct CustomSiteRecord {
    id: String,
    name: String,
    category: String,
    url: String,
    description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct EncryptedVaultFile {
    version: u32,
    /// True if user configured an explicit master password; false = local device-key quick mode
    has_master_password: bool,
    salt_hex: String,
    nonce_b64: String,
    ciphertext_b64: String,
    /// Non-sensitive list of site IDs that have credentials stored (so badges show even when locked)
    #[serde(default)]
    credential_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SiteVaultPayload {
    pub locked: bool,
    pub has_master_password: bool,
    pub sites: Vec<SiteEntry>,
}

fn vault_file_path(data_dir: &Path) -> PathBuf {
    data_dir.join("site_vault.enc.json")
}

fn custom_sites_path(data_dir: &Path) -> PathBuf {
    data_dir.join("custom_sites.json")
}

fn site(id: &str, name: &str, cat: &str, url: &str, desc: &str) -> CustomSiteRecord {
    CustomSiteRecord {
        id: id.into(),
        name: name.into(),
        category: cat.into(),
        url: url.into(),
        description: desc.into(),
    }
}

fn builtin_sites() -> Vec<CustomSiteRecord> {
    vec![
        // ==================== 1. 游戏与 Mod ====================
        site("nexusmods", "Nexus Mods (N网)", "游戏与Mod", "https://www.nexusmods.com/",
             "全球最大的 PC 单机游戏 Mod 模组社区（老滚/赛博朋克/博德3/老头环/黑神话等）"),
        site("steamdb", "SteamDB", "游戏与Mod", "https://steamdb.info/",
             "权威 Steam 史低价格查询、在线人数曲线、免费喜加一与版本更新追踪"),
        site("pcgamingwiki", "PCGamingWiki", "游戏与Mod", "https://www.pcgamingwiki.com/",
             "PC 游戏排障圣经：精准查询任意游戏的存档路径、闪退修复补丁与画质优化"),
        site("protondb", "ProtonDB", "游戏与Mod", "https://www.protondb.com/",
             "Steam Deck 与 Linux 玩 Windows 游戏的兼容性评分与启动参数数据库"),
        site("modrinth", "Modrinth", "游戏与Mod", "https://modrinth.com/",
             "现代清爽、无广告高速下载的开源 Minecraft 模组、光影与整合包平台"),
        site("curseforge", "CurseForge", "游戏与Mod", "https://www.curseforge.com/",
             "老牌魔兽世界插件、Minecraft 与模拟人生等游戏模组托管平台"),
        site("itch", "itch.io", "游戏与Mod", "https://itch.io/",
             "全球独立游戏创作者聚集地，海量创意免费/开源独立小游戏与像素素材"),
        site("hltb", "HowLongToBeat", "游戏与Mod", "https://howlongtobeat.com/",
             "查询任意单机游戏主线通关、支线与全成就平均耗时的玩家数据库"),

        // ==================== 2. 开源与开发 ====================
        site("github", "GitHub", "开源与开发", "https://github.com/",
             "全球最大的开源代码托管、Release 成品下载与自动化 CI/CD 协作平台"),
        site("gitlab", "GitLab", "开源与开发", "https://gitlab.com/",
             "开源 DevOps 代码托管与免费私有仓库 CI 流水线平台"),
        site("huggingface", "Hugging Face", "开源与开发", "https://huggingface.co/",
             "全球 AI 开源大模型权重 (GGUF/Safetensors)、数据集与在线 Demo 中心"),
        site("stackoverflow", "Stack Overflow", "开源与开发", "https://stackoverflow.com/",
             "全球程序员报错排查与技术问答权威社区"),
        site("mdn", "MDN Web Docs", "开源与开发", "https://developer.mozilla.org/zh-CN/",
             "Mozilla 维护的前端 HTML / CSS / JavaScript / Web API 最权威参考文档"),
        site("crates", "Crates.io", "开源与开发", "https://crates.io/",
             "Rust 语言官方开源依赖包仓库"),
        site("npmjs", "npm Registry", "开源与开发", "https://www.npmjs.com/",
             "JavaScript / TypeScript 生态包检索平台"),
        site("dockerhub", "Docker Hub", "开源与开发", "https://hub.docker.com/",
             "官方与社区容器镜像检索仓库"),
        site("regex101", "Regex101", "开源与开发", "https://regex101.com/",
             "实时高亮解释与调试正则表达式的在线神器"),

        // ==================== 3. 软件与安全 ====================
        site("alternativeto", "AlternativeTo", "软件与安全", "https://alternativeto.net/",
             "全球口碑最好的软件平替搜索引擎：搜任意付费软件秒找免费开源替代品"),
        site("virustotal", "VirusTotal", "软件与安全", "https://www.virustotal.com/",
             "Google 旗下 70+ 款杀毒引擎联合在线查毒与哈希验真平台"),
        site("flathub", "Flathub", "软件与安全", "https://flathub.org/",
             "Linux 桌面最全的开源 Flatpak 应用商店"),
        site("fosshub", "FossHub", "软件与安全", "https://www.fosshub.com/",
             "纯净高速、无捆绑的开源自由软件官方镜像下载站"),
        site("majorgeeks", "MajorGeeks", "软件与安全", "https://www.majorgeeks.com/",
             "老牌极客人工审核的 Windows 实用小工具与硬件检测软件下载站"),
        site("portableapps", "PortableApps", "软件与安全", "https://portableapps.com/",
             "专注于免安装绿色便携版 Windows 软件的开源社区"),
        site("archive", "Internet Archive", "软件与安全", "https://archive.org/",
             "互联网档案馆：时光机网页快照、绝版老软件镜像、公版电子书与历史影音库"),
        site("2fadir", "2FA Directory", "软件与安全", "https://2fa.directory/",
             "查询各大主流网站是否支持两步验证 (TOTP / Passkey) 与开启指南"),

        // ==================== 4. AI 与工具 ====================
        site("chatgpt", "ChatGPT", "AI与工具", "https://chatgpt.com/",
             "OpenAI 对话、编程与多模态 AI 助手"),
        site("claude", "Claude", "AI与工具", "https://claude.ai/",
             "Anthropic 出品的长文本深度写作与代码分析 AI 助手"),
        site("aistudio", "Google AI Studio", "AI与工具", "https://aistudio.google.com/",
             "Google Gemini 大模型调试、长上下文文档处理与 API 控制台"),
        site("perplexity", "Perplexity", "AI与工具", "https://www.perplexity.ai/",
             "带实时出处引用的 AI 搜索引擎，查资料调研效率极高"),
        site("civitai", "Civitai (C站)", "AI与工具", "https://civitai.com/",
             "全球最大的开源 AI 绘画模型 (Stable Diffusion / Flux / LoRA) 社区"),
        site("openrouter", "OpenRouter", "AI与工具", "https://openrouter.ai/",
             "统一接口聚合各大主流闭源与开源大模型的 API 路由平台"),
        site("deepl", "DeepL 翻译", "AI与工具", "https://www.deepl.com/zh/translator",
             "译文自然度口碑极高的精准多语言翻译与文档翻译平台"),

        // ==================== 5. 设计与效率 ====================
        site("figma", "Figma", "设计与效率", "https://www.figma.com/",
             "跨平台界面 UI/UX 设计与团队实时协作白板"),
        site("photopea", "Photopea", "设计与效率", "https://www.photopea.com/",
             "打开浏览器就能直接编辑 PSD / AI / Sketch / RAW 的免费在线版 Photoshop"),
        site("excalidraw", "Excalidraw", "设计与效率", "https://excalidraw.com/",
             "极简手绘风格开源白板与系统架构流程图绘制工具"),
        site("unsplash", "Unsplash", "设计与效率", "https://unsplash.com/",
             "全球高质量免费无版权商用高清摄影图库"),
        site("lucide", "Lucide Icons", "设计与效率", "https://lucide.dev/icons/",
             "简洁统一的开源矢量 SVG 图标库（点击直接复制 SVG）"),
        site("wolframalpha", "WolframAlpha", "设计与效率", "https://www.wolframalpha.com/",
             "世界级数学公式求解、微积分绘图与科学数据计算知识引擎"),
        site("cloudflare", "Cloudflare Dashboard", "设计与效率", "https://dash.cloudflare.com/",
             "免费 DNS 域名解析、CDN 加速、Pages 静态托管与 Workers 控制台"),
        site("vercel", "Vercel", "设计与效率", "https://vercel.com/",
             "绑定 GitHub 自动构建部署前端站点与个人主页的云平台"),
    ]
}

fn device_quick_secret() -> String {
    let user = env::var("USERNAME")
        .or_else(|_| env::var("USER"))
        .unwrap_or_else(|_| "toolshelf-user".into());
    let host = env::var("COMPUTERNAME")
        .or_else(|_| env::var("HOSTNAME"))
        .unwrap_or_else(|_| "toolshelf-host".into());
    format!("ToolShelf-LocalVault-v2.4::{}::{}", user, host)
}

fn derive_key(secret: &str, salt_hex: &str) -> [u8; 32] {
    // 60,000-round iterated SHA-256 key derivation (fast < 15ms, zero extra crates, offline secure)
    let mut state = Sha256::new();
    state.update(secret.as_bytes());
    state.update(b"::");
    state.update(salt_hex.as_bytes());
    let mut key: [u8; 32] = state.finalize().into();
    for i in 0u32..60_000 {
        let mut h = Sha256::new();
        h.update(key);
        h.update(salt_hex.as_bytes());
        h.update(i.to_le_bytes());
        key = h.finalize().into();
    }
    key
}

fn pseudo_random_bytes(len: usize) -> Vec<u8> {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(123456789);
    let pid = std::process::id();
    let mut out = Vec::with_capacity(len);
    let mut counter = 0u64;
    while out.len() < len {
        let mut h = Sha256::new();
        h.update(nanos.to_le_bytes());
        h.update(pid.to_le_bytes());
        h.update(counter.to_le_bytes());
        let digest = h.finalize();
        out.extend_from_slice(&digest);
        counter += 1;
    }
    out.truncate(len);
    out
}

fn bytes_to_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{:02x}", b)).collect()
}

fn encrypt_map(
    creds: &HashMap<String, StoredCredential>,
    secret: &str,
    has_master_password: bool,
) -> Result<EncryptedVaultFile, String> {
    let salt_hex = bytes_to_hex(&pseudo_random_bytes(16));
    let nonce_bytes = pseudo_random_bytes(12);
    let key = derive_key(secret, &salt_hex);
    let cipher = Aes256Gcm::new_from_slice(&key).map_err(|e| e.to_string())?;
    let nonce = Nonce::from_slice(&nonce_bytes);
    let plain = serde_json::to_vec(creds).map_err(|e| e.to_string())?;
    let ct = cipher
        .encrypt(nonce, plain.as_ref())
        .map_err(|_| "加密本地密码库失败".to_string())?;

    let credential_ids: Vec<String> = creds
        .iter()
        .filter(|(_, v)| !v.username.is_empty() || !v.password.is_empty() || !v.note.is_empty())
        .map(|(k, _)| k.clone())
        .collect();

    Ok(EncryptedVaultFile {
        version: 1,
        has_master_password,
        salt_hex,
        nonce_b64: base64::engine::general_purpose::STANDARD.encode(&nonce_bytes),
        ciphertext_b64: base64::engine::general_purpose::STANDARD.encode(&ct),
        credential_ids,
    })
}

fn decrypt_map(
    file: &EncryptedVaultFile,
    secret: &str,
) -> Result<HashMap<String, StoredCredential>, String> {
    let key = derive_key(secret, &file.salt_hex);
    let cipher = Aes256Gcm::new_from_slice(&key).map_err(|e| e.to_string())?;
    let nonce_bytes = base64::engine::general_purpose::STANDARD
        .decode(&file.nonce_b64)
        .map_err(|_| "损坏的密文 Nonce".to_string())?;
    let ct = base64::engine::general_purpose::STANDARD
        .decode(&file.ciphertext_b64)
        .map_err(|_| "损坏的密文数据".to_string())?;
    let plain = cipher
        .decrypt(Nonce::from_slice(&nonce_bytes), ct.as_ref())
        .map_err(|_| "主密码错误，无法解密本地密码保险箱".to_string())?;
    serde_json::from_slice(&plain).map_err(|e| format!("解析密码库数据失败: {}", e))
}

fn load_vault_file(data_dir: &Path) -> Option<EncryptedVaultFile> {
    let text = fs::read_to_string(vault_file_path(data_dir)).ok()?;
    serde_json::from_str(&text).ok()
}

fn save_vault_file(data_dir: &Path, vf: &EncryptedVaultFile) -> Result<(), String> {
    let json = serde_json::to_string_pretty(vf).map_err(|e| e.to_string())?;
    fs::write(vault_file_path(data_dir), json).map_err(|e| format!("写入加密密码库失败: {}", e))
}

fn load_all_site_defs(data_dir: &Path) -> Vec<(CustomSiteRecord, bool)> {
    let mut out: Vec<(CustomSiteRecord, bool)> = builtin_sites()
        .into_iter()
        .map(|s| (s, false))
        .collect();
    if let Ok(text) = fs::read_to_string(custom_sites_path(data_dir)) {
        if let Ok(customs) = serde_json::from_str::<Vec<CustomSiteRecord>>(&text) {
            for c in customs {
                out.push((c, true));
            }
        }
    }
    out
}

pub fn build_vault_payload(
    data_dir: &Path,
    unlocked_master: Option<&str>,
) -> SiteVaultPayload {
    let vf = load_vault_file(data_dir);
    let has_master = vf.as_ref().is_some_and(|v| v.has_master_password);

    let (locked, creds_map, cred_ids): (bool, HashMap<String, StoredCredential>, Vec<String>) =
        match &vf {
            None => (false, HashMap::new(), Vec::new()),
            Some(file) => {
                if file.has_master_password {
                    if let Some(pwd) = unlocked_master {
                        match decrypt_map(file, pwd) {
                            Ok(m) => (false, m, file.credential_ids.clone()),
                            Err(_) => (true, HashMap::new(), file.credential_ids.clone()),
                        }
                    } else {
                        (true, HashMap::new(), file.credential_ids.clone())
                    }
                } else {
                    let m = decrypt_map(file, &device_quick_secret()).unwrap_or_default();
                    (false, m, file.credential_ids.clone())
                }
            }
        };

    let defs = load_all_site_defs(data_dir);
    let sites = defs
        .into_iter()
        .map(|(s, is_custom)| {
            let has_cred = if locked {
                cred_ids.iter().any(|id| id == &s.id)
            } else {
                creds_map.get(&s.id).is_some_and(|c| {
                    !c.username.is_empty()
                        || !c.password.is_empty()
                        || !c.note.is_empty()
                        || !c.totp_secret.is_empty()
                })
            };
            let c = creds_map.get(&s.id);
            let secret_str = c.map(|x| x.totp_secret.clone()).unwrap_or_default();
            let (totp_code, totp_remaining) = if !locked && !secret_str.trim().is_empty() {
                compute_totp_now(&secret_str).unwrap_or_default()
            } else {
                (String::new(), 0)
            };
            SiteEntry {
                id: s.id,
                name: s.name,
                category: s.category,
                url: s.url,
                description: s.description,
                is_custom,
                has_credential: has_cred,
                username: c.map(|x| x.username.clone()).unwrap_or_default(),
                password: c.map(|x| x.password.clone()).unwrap_or_default(),
                note: c.map(|x| x.note.clone()).unwrap_or_default(),
                totp_secret: secret_str,
                totp_code,
                totp_remaining,
                updated_at: c.map(|x| x.updated_at.clone()).unwrap_or_default(),
            }
        })
        .collect();

    SiteVaultPayload {
        locked,
        has_master_password: has_master,
        sites,
    }
}

pub fn verify_master_password(data_dir: &Path, master_pwd: &str) -> Result<(), String> {
    let Some(vf) = load_vault_file(data_dir) else {
        return Ok(());
    };
    if !vf.has_master_password {
        return Ok(());
    }
    decrypt_map(&vf, master_pwd).map(|_| ())
}

pub fn set_or_change_master_password(
    data_dir: &Path,
    current_unlocked_master: Option<&str>,
    new_master_pwd: Option<&str>,
) -> Result<(), String> {
    let existing_creds = if let Some(vf) = load_vault_file(data_dir) {
        let cur_secret = if vf.has_master_password {
            current_unlocked_master
                .ok_or_else(|| "请先输入当前主密码解锁后再修改主密码".to_string())?
                .to_string()
        } else {
            device_quick_secret()
        };
        decrypt_map(&vf, &cur_secret)?
    } else {
        HashMap::new()
    };

    let (next_secret, has_master) = match new_master_pwd.map(|s| s.trim()).filter(|s| !s.is_empty())
    {
        Some(pwd) => (pwd.to_string(), true),
        None => (device_quick_secret(), false),
    };

    let encrypted = encrypt_map(&existing_creds, &next_secret, has_master)?;
    save_vault_file(data_dir, &encrypted)
}

pub fn save_site_credential(
    data_dir: &Path,
    unlocked_master: Option<&str>,
    site_id: &str,
    username: String,
    password: String,
    note: String,
    totp_secret: String,
) -> Result<SiteVaultPayload, String> {
    let vf = load_vault_file(data_dir);
    let (secret, has_master, mut creds) = match vf {
        None => (device_quick_secret(), false, HashMap::new()),
        Some(file) => {
            if file.has_master_password {
                let pwd = unlocked_master
                    .ok_or_else(|| "密码箱已锁定，请先输入主密码解锁".to_string())?;
                let map = decrypt_map(&file, pwd)?;
                (pwd.to_string(), true, map)
            } else {
                let sec = device_quick_secret();
                let map = decrypt_map(&file, &sec).unwrap_or_default();
                (sec, false, map)
            }
        }
    };

    let u = username.trim().to_string();
    let p = password.trim().to_string();
    let n = note.trim().to_string();
    let t = totp_secret.trim().replace(' ', "").to_uppercase();
    if !t.is_empty() && decode_base32(&t).is_none() {
        return Err("2FA TOTP 密钥格式不正确，应为 Base32 字符（A-Z、2-7）".to_string());
    }

    if u.is_empty() && p.is_empty() && n.is_empty() && t.is_empty() {
        creds.remove(site_id);
    } else {
        creds.insert(
            site_id.to_string(),
            StoredCredential {
                username: u,
                password: p,
                note: n,
                totp_secret: t,
                updated_at: now_datetime_str(),
            },
        );
    }

    let next_vf = encrypt_map(&creds, &secret, has_master)?;
    save_vault_file(data_dir, &next_vf)?;
    Ok(build_vault_payload(data_dir, unlocked_master))
}

pub fn add_custom_site(
    data_dir: &Path,
    unlocked_master: Option<&str>,
    name: String,
    category: String,
    url: String,
    description: String,
) -> Result<SiteVaultPayload, String> {
    let nm = name.trim().to_string();
    let u = url.trim().to_string();
    if nm.is_empty() || !(u.starts_with("http://") || u.starts_with("https://")) {
        return Err("请填写网站名称及 http:// 或 https:// 开头的有效网址".to_string());
    }
    let mut customs: Vec<CustomSiteRecord> = fs::read_to_string(custom_sites_path(data_dir))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    customs.push(CustomSiteRecord {
        id: format!("site-{}", now_datetime_str().replace([' ', ':', '-'], "")),
        name: nm,
        category: if category.trim().is_empty() {
            "自定义网站".to_string()
        } else {
            category.trim().to_string()
        },
        url: u,
        description: description.trim().to_string(),
    });
    let json = serde_json::to_string_pretty(&customs).map_err(|e| e.to_string())?;
    fs::write(custom_sites_path(data_dir), json).map_err(|e| e.to_string())?;
    Ok(build_vault_payload(data_dir, unlocked_master))
}

pub fn delete_custom_site(
    data_dir: &Path,
    unlocked_master: Option<&str>,
    site_id: &str,
) -> Result<SiteVaultPayload, String> {
    let mut customs: Vec<CustomSiteRecord> = fs::read_to_string(custom_sites_path(data_dir))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    customs.retain(|s| s.id != site_id);
    let json = serde_json::to_string_pretty(&customs).map_err(|e| e.to_string())?;
    fs::write(custom_sites_path(data_dir), json).map_err(|e| e.to_string())?;
    Ok(build_vault_payload(data_dir, unlocked_master))
}

pub fn generate_strong_password(len: usize) -> String {
    const CHARSET: &[u8] =
        b"ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz23456789!@#$%^&*-_+=";
    let target_len = len.clamp(10, 32);
    let rnd = pseudo_random_bytes(target_len);
    rnd.into_iter()
        .map(|b| CHARSET[(b as usize) % CHARSET.len()] as char)
        .collect()
}

// ==================== Pure-Rust RFC 6238 TOTP (HMAC-SHA1 + Base32) ====================

fn decode_base32(input: &str) -> Option<Vec<u8>> {
    let clean: String = input
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '-' && *c != '=')
        .map(|c| c.to_ascii_uppercase())
        .collect();
    if clean.is_empty() {
        return None;
    }
    let mut out = Vec::with_capacity(clean.len() * 5 / 8);
    let mut buf: u32 = 0;
    let mut bits: u32 = 0;
    for ch in clean.bytes() {
        let val: u32 = match ch {
            b'A'..=b'Z' => (ch - b'A') as u32,
            b'2'..=b'7' => (ch - b'2' + 26) as u32,
            _ => return None,
        };
        buf = (buf << 5) | val;
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            out.push(((buf >> bits) & 0xff) as u8);
        }
    }
    Some(out)
}

fn sha1_digest(data: &[u8]) -> [u8; 20] {
    let mut h0: u32 = 0x67452301;
    let mut h1: u32 = 0xEFCDAB89;
    let mut h2: u32 = 0x98BADCFE;
    let mut h3: u32 = 0x10325476;
    let mut h4: u32 = 0xC3D2E1F0;

    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut msg = data.to_vec();
    msg.push(0x80);
    while (msg.len() % 64) != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 80];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let (mut a, mut b, mut c, mut d, mut e) = (h0, h1, h2, h3, h4);
        for (i, &wi) in w.iter().enumerate() {
            let (f, k) = match i {
                0..=19 => ((b & c) | ((!b) & d), 0x5A827999u32),
                20..=39 => (b ^ c ^ d, 0x6ED9EBA1u32),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1BBCDCu32),
                _ => (b ^ c ^ d, 0xCA62C1D6u32),
            };
            let temp = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(wi);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = temp;
        }
        h0 = h0.wrapping_add(a);
        h1 = h1.wrapping_add(b);
        h2 = h2.wrapping_add(c);
        h3 = h3.wrapping_add(d);
        h4 = h4.wrapping_add(e);
    }

    let mut out = [0u8; 20];
    out[0..4].copy_from_slice(&h0.to_be_bytes());
    out[4..8].copy_from_slice(&h1.to_be_bytes());
    out[8..12].copy_from_slice(&h2.to_be_bytes());
    out[12..16].copy_from_slice(&h3.to_be_bytes());
    out[16..20].copy_from_slice(&h4.to_be_bytes());
    out
}

fn hmac_sha1(key: &[u8], msg: &[u8]) -> [u8; 20] {
    let mut k = [0u8; 64];
    if key.len() > 64 {
        let h = sha1_digest(key);
        k[..20].copy_from_slice(&h);
    } else {
        k[..key.len()].copy_from_slice(key);
    }
    let mut ipad = [0x36u8; 64];
    let mut opad = [0x5cu8; 64];
    for i in 0..64 {
        ipad[i] ^= k[i];
        opad[i] ^= k[i];
    }
    let mut inner = Vec::with_capacity(64 + msg.len());
    inner.extend_from_slice(&ipad);
    inner.extend_from_slice(msg);
    let inner_hash = sha1_digest(&inner);

    let mut outer = Vec::with_capacity(64 + 20);
    outer.extend_from_slice(&opad);
    outer.extend_from_slice(&inner_hash);
    sha1_digest(&outer)
}

pub fn compute_totp_now(base32_secret: &str) -> Option<(String, u64)> {
    let key = decode_base32(base32_secret)?;
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let step = now / 30;
    let remaining = 30 - (now % 30);
    let hash = hmac_sha1(&key, &step.to_be_bytes());
    let offset = (hash[19] & 0x0f) as usize;
    let bin_code = (((hash[offset] & 0x7f) as u32) << 24)
        | ((hash[offset + 1] as u32) << 16)
        | ((hash[offset + 2] as u32) << 8)
        | (hash[offset + 3] as u32);
    let otp = bin_code % 1_000_000;
    Some((format!("{:06}", otp), remaining))
}

// ==================== Portable Encrypted .tsvault Export / Import ====================

#[derive(Debug, Clone, Serialize, Deserialize)]
struct TsVaultBundle {
    format: String,
    exported_at: String,
    vault: Option<EncryptedVaultFile>,
    custom_sites: Vec<CustomSiteRecord>,
}

pub fn export_tsvault(data_dir: &Path, target_path: &Path) -> Result<String, String> {
    let vault = load_vault_file(data_dir);
    let custom_sites: Vec<CustomSiteRecord> = fs::read_to_string(custom_sites_path(data_dir))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    let bundle = TsVaultBundle {
        format: "toolshelf-vault-v1".to_string(),
        exported_at: now_datetime_str(),
        vault,
        custom_sites,
    };
    let json = serde_json::to_string_pretty(&bundle).map_err(|e| e.to_string())?;
    fs::write(target_path, json).map_err(|e| format!("写入 .tsvault 失败: {}", e))?;
    Ok(target_path.to_string_lossy().to_string())
}

pub fn import_tsvault(
    data_dir: &Path,
    source_path: &Path,
    unlocked_master: Option<&str>,
) -> Result<SiteVaultPayload, String> {
    let raw = fs::read_to_string(source_path).map_err(|e| format!("读取 .tsvault 失败: {}", e))?;
    let bundle: TsVaultBundle =
        serde_json::from_str(&raw).map_err(|_| "文件不是有效的 ToolShelf .tsvault 密文备份".to_string())?;
    if bundle.format != "toolshelf-vault-v1" {
        return Err("不支持的 .tsvault 版本格式".to_string());
    }
    if let Some(vf) = bundle.vault {
        save_vault_file(data_dir, &vf)?;
    }
    if !bundle.custom_sites.is_empty() {
        let mut existing: Vec<CustomSiteRecord> = fs::read_to_string(custom_sites_path(data_dir))
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        for s in bundle.custom_sites {
            if !existing.iter().any(|e| e.id == s.id) {
                existing.push(s);
            }
        }
        let json = serde_json::to_string_pretty(&existing).map_err(|e| e.to_string())?;
        fs::write(custom_sites_path(data_dir), json).map_err(|e| e.to_string())?;
    }
    Ok(build_vault_payload(data_dir, unlocked_master))
}
