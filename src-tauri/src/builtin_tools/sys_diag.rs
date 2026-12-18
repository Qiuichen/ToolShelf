use crate::time_util::now_datetime_str;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

// ============================================================================
// 1. Environment PATH Health Inspection & Safe User PATH Cleanup
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PathEntryInfo {
    pub scope: String, // "user" | "system"
    pub raw: String,
    pub exists: bool,
    pub is_duplicate: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PathHealthReport {
    pub entries: Vec<PathEntryInfo>,
    pub dead_count: usize,
    pub duplicate_count: usize,
}

pub fn inspect_env_path() -> PathHealthReport {
    let mut entries = Vec::new();
    let mut seen_lower: HashSet<String> = HashSet::new();
    let mut dead_count = 0usize;
    let mut duplicate_count = 0usize;

    let mut push_raw_list = |scope: &str, raw_str: &str| {
        let sep = if cfg!(target_os = "windows") { ';' } else { ':' };
        for part in raw_str.split(sep) {
            let trimmed = part.trim();
            if trimmed.is_empty() {
                continue;
            }
            let expanded = expand_path_vars(trimmed);
            let exists = Path::new(&expanded).exists();
            let norm = expanded
                .trim_end_matches(['\\', '/'])
                .to_lowercase();
            let is_dup = !seen_lower.insert(norm);
            if !exists {
                dead_count += 1;
            }
            if is_dup {
                duplicate_count += 1;
            }
            entries.push(PathEntryInfo {
                scope: scope.to_string(),
                raw: trimmed.to_string(),
                exists,
                is_duplicate: is_dup,
            });
        }
    };

    #[cfg(target_os = "windows")]
    {
        use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ};
        use winreg::RegKey;

        if let Ok(k) = RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags("Environment", KEY_READ) {
            if let Ok(v) = k.get_value::<String, _>("Path") {
                push_raw_list("user", &v);
            }
        }
        if let Ok(k) = RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey_with_flags(
            "SYSTEM\\CurrentControlSet\\Control\\Session Manager\\Environment",
            KEY_READ,
        ) {
            if let Ok(v) = k.get_value::<String, _>("Path") {
                push_raw_list("system", &v);
            }
        }
    }

    #[cfg(not(target_os = "windows"))]
    {
        if let Ok(v) = std::env::var("PATH") {
            push_raw_list("user", &v);
        }
    }

    PathHealthReport {
        entries,
        dead_count,
        duplicate_count,
    }
}

fn expand_path_vars(raw: &str) -> String {
    #[cfg(target_os = "windows")]
    {
        crate::scanner::lnk::expand_env_vars(raw)
    }
    #[cfg(not(target_os = "windows"))]
    {
        raw.to_string()
    }
}

/// Safely clean dead & duplicate entries from Windows User PATH (`HKCU\Environment\Path`),
/// automatically saving a JSON backup snapshot to `data/path_backup.json` first!
pub fn clean_user_env_path(data_dir: &Path) -> Result<String, String> {
    #[cfg(target_os = "windows")]
    {
        use winreg::enums::{HKEY_CURRENT_USER, KEY_READ, KEY_WRITE};
        use winreg::RegKey;

        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let env_key = hkcu
            .open_subkey_with_flags("Environment", KEY_READ | KEY_WRITE)
            .map_err(|e| format!("无法打开用户环境变量注册表: {}", e))?;

        let orig: String = env_key.get_value("Path").unwrap_or_default();
        // Backup original value before any mutation
        let backup_obj = serde_json::json!({
            "backed_up_at": now_datetime_str(),
            "original_user_path": orig
        });
        let _ = fs::write(
            data_dir.join("path_backup.json"),
            serde_json::to_string_pretty(&backup_obj).unwrap_or_default(),
        );

        let mut seen = HashSet::new();
        let mut kept = Vec::new();
        let mut removed = 0usize;

        for part in orig.split(';') {
            let trimmed = part.trim();
            if trimmed.is_empty() {
                continue;
            }
            let expanded = expand_path_vars(trimmed);
            let norm = expanded.trim_end_matches('\\').to_lowercase();
            if Path::new(&expanded).exists() && seen.insert(norm) {
                kept.push(trimmed.to_string());
            } else {
                removed += 1;
            }
        }

        if removed == 0 {
            return Ok("当前用户 PATH 非常干净，没有失效死链或重复项".to_string());
        }

        let cleaned = kept.join(";");
        env_key
            .set_value("Path", &cleaned)
            .map_err(|e| format!("写入清理后的用户 PATH 失败: {}", e))?;

        Ok(format!(
            "已安全清理 {} 条失效/重复的用户 PATH（原值已自动备份至 data/path_backup.json）",
            removed
        ))
    }

    #[cfg(not(target_os = "windows"))]
    {
        let _ = data_dir;
        Err("PATH 自动清理目前仅支持 Windows 注册表用户环境变量".to_string())
    }
}

// ============================================================================
// 2. Listening Port Radar (Local Process Inspection — Zero Network Calls)
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListeningPort {
    pub protocol: String,
    pub local_address: String,
    pub port: u16,
    pub pid: u32,
    pub process_name: String,
}

pub fn scan_listening_ports() -> Result<Vec<ListeningPort>, String> {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;

        // 1. Build PID -> ProcessName map via `tasklist /FO CSV /NH`
        let mut pid_map: HashMap<u32, String> = HashMap::new();
        if let Ok(out) = Command::new("tasklist")
            .args(["/FO", "CSV", "/NH"])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
        {
            let text = String::from_utf8_lossy(&out.stdout);
            for line in text.lines() {
                let cols: Vec<&str> = line.split("\",\"").collect();
                if cols.len() >= 2 {
                    let pname = cols[0].trim_matches('"').to_string();
                    if let Ok(pid) = cols[1].trim_matches('"').parse::<u32>() {
                        pid_map.insert(pid, pname);
                    }
                }
            }
        }

        // 2. Parse `netstat -ano`
        let net_out = Command::new("netstat")
            .args(["-ano"])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map_err(|e| format!("执行 netstat 失败: {}", e))?;
        let text = String::from_utf8_lossy(&net_out.stdout);

        let mut ports = Vec::new();
        let mut seen = HashSet::new();
        for line in text.lines() {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() < 4 {
                continue;
            }
            let proto = parts[0].to_uppercase();
            if proto == "TCP" && parts.len() >= 5 && parts[3].eq_ignore_ascii_case("LISTENING") {
                let local_addr = parts[1];
                let pid: u32 = parts[4].parse().unwrap_or(0);
                if let Some(port) = extract_port(local_addr) {
                    if seen.insert((proto.clone(), port, pid)) {
                        ports.push(ListeningPort {
                            protocol: proto,
                            local_address: local_addr.to_string(),
                            port,
                            pid,
                            process_name: pid_map
                                .get(&pid)
                                .cloned()
                                .unwrap_or_else(|| format!("PID {}", pid)),
                        });
                    }
                }
            } else if proto == "UDP" && parts.len() >= 4 {
                let local_addr = parts[1];
                let pid: u32 = parts[3].parse().unwrap_or(0);
                if let Some(port) = extract_port(local_addr) {
                    if port < 49152 && seen.insert((proto.clone(), port, pid)) {
                        ports.push(ListeningPort {
                            protocol: proto,
                            local_address: local_addr.to_string(),
                            port,
                            pid,
                            process_name: pid_map
                                .get(&pid)
                                .cloned()
                                .unwrap_or_else(|| format!("PID {}", pid)),
                        });
                    }
                }
            }
        }

        ports.sort_by_key(|p| (p.port, p.pid));
        Ok(ports)
    }

    #[cfg(not(target_os = "windows"))]
    {
        Ok(Vec::new())
    }
}

fn extract_port(addr: &str) -> Option<u16> {
    let idx = addr.rfind(':')?;
    addr[idx + 1..].parse::<u16>().ok()
}

pub fn kill_process_by_pid(pid: u32) -> Result<String, String> {
    if pid <= 4 {
        return Err("安全拦截：严禁结束 Windows 系统内核关键进程".to_string());
    }
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let out = Command::new("taskkill")
            .args(["/PID", &pid.to_string(), "/F"])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map_err(|e| format!("结束进程失败: {}", e))?;
        if out.status.success() {
            Ok(format!("已结束进程 PID {}", pid))
        } else {
            Err("结束进程失败（目标进程可能需要以管理员身份运行 ToolShelf 才能结束）".to_string())
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        Err("当前仅支持 Windows 端结束进程".to_string())
    }
}

// ============================================================================
// 3. Hosts File Viewer & Local Profile Manager
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HostsProfile {
    pub id: String,
    pub name: String,
    pub content: String,
}

fn system_hosts_path() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        PathBuf::from(r"C:\Windows\System32\drivers\etc\hosts")
    }
    #[cfg(not(target_os = "windows"))]
    {
        PathBuf::from("/etc/hosts")
    }
}

fn hosts_profiles_path(data_dir: &Path) -> PathBuf {
    data_dir.join("hosts_profiles.json")
}

pub fn read_system_hosts() -> Result<String, String> {
    fs::read_to_string(system_hosts_path()).map_err(|e| format!("读取系统 hosts 失败: {}", e))
}

pub fn list_hosts_profiles(data_dir: &Path) -> Vec<HostsProfile> {
    fs::read_to_string(hosts_profiles_path(data_dir))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_hosts_profile(
    data_dir: &Path,
    name: String,
    content: String,
) -> Result<Vec<HostsProfile>, String> {
    if name.trim().is_empty() {
        return Err("请填写 Hosts 方案名称".to_string());
    }
    let mut list = list_hosts_profiles(data_dir);
    let id = format!("hosts-{}", now_datetime_str().replace([' ', ':', '-'], ""));
    list.push(HostsProfile {
        id,
        name: name.trim().to_string(),
        content,
    });
    let json = serde_json::to_string_pretty(&list).map_err(|e| e.to_string())?;
    fs::write(hosts_profiles_path(data_dir), json).map_err(|e| e.to_string())?;
    Ok(list)
}

pub fn apply_system_hosts(content: &str) -> Result<String, String> {
    fs::write(system_hosts_path(), content).map_err(|_| {
        "写入系统 hosts 需要管理员权限：请右键以管理员身份运行 ToolShelf 后再点击应用，或先复制内容手动粘贴。"
            .to_string()
    })?;
    Ok("已成功写入系统 hosts 文件！（可到命令箱执行 ipconfig /flushdns 立即刷新生效）".to_string())
}
