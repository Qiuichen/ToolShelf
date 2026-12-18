//! Linux scanning helpers: freedesktop `.desktop` entries, Flatpak / Snap / dpkg / pacman
//! metadata, AppImage name parsing and icon theme lookup.
//! Pure std code so it compiles (and is unit-tested) on every platform.
#![allow(dead_code)]

use crate::dictionary::DictionaryEngine;
use crate::scanner::{FileMeta, RawInstalledApp};
use crate::time_util::system_time_to_date;
use std::collections::{HashMap, HashSet};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Default)]
pub struct DesktopEntry {
    pub name: String,
    pub comment: Option<String>,
    pub exec: String,
    pub try_exec: Option<String>,
    pub icon: Option<String>,
    pub categories: Vec<String>,
    pub terminal: bool,
    pub no_display: bool,
    pub hidden: bool,
    pub is_application: bool,
    pub working_dir: Option<String>,
}

fn unescape_value(v: &str) -> String {
    let mut out = String::with_capacity(v.len());
    let mut chars = v.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('s') => out.push(' '),
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some('r') => out.push('\r'),
                Some('\\') => out.push('\\'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// Parse the `[Desktop Entry]` group of a freedesktop `.desktop` file.
pub fn parse_desktop_entry(text: &str) -> Option<DesktopEntry> {
    let mut in_main = false;
    let mut e = DesktopEntry::default();
    let mut type_val: Option<String> = None;
    let (mut name, mut name_zh) = (None, None);
    let (mut comment, mut comment_zh) = (None, None);
    let (mut generic, mut generic_zh) = (None, None);

    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') {
            in_main = line == "[Desktop Entry]";
            continue;
        }
        if !in_main {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let key = k.trim();
        let val = unescape_value(v.trim());
        match key {
            "Type" => type_val = Some(val),
            "Name" => name = Some(val),
            "Name[zh_CN]" | "Name[zh_Hans]" => name_zh = Some(val),
            "Name[zh]" if name_zh.is_none() => name_zh = Some(val),
            "Comment" => comment = Some(val),
            "Comment[zh_CN]" | "Comment[zh_Hans]" => comment_zh = Some(val),
            "GenericName" => generic = Some(val),
            "GenericName[zh_CN]" => generic_zh = Some(val),
            "Exec" => e.exec = val,
            "TryExec" => e.try_exec = Some(val).filter(|s| !s.is_empty()),
            "Icon" => e.icon = Some(val).filter(|s| !s.is_empty()),
            "Categories" => {
                e.categories = val
                    .split(';')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect()
            }
            "Terminal" => e.terminal = val.eq_ignore_ascii_case("true"),
            "NoDisplay" => e.no_display = val.eq_ignore_ascii_case("true"),
            "Hidden" => e.hidden = val.eq_ignore_ascii_case("true"),
            "Path" => e.working_dir = Some(val).filter(|s| !s.is_empty()),
            _ => {}
        }
    }

    e.is_application = type_val.as_deref().map(|t| t == "Application").unwrap_or(false);
    e.name = name_zh.or(name).filter(|s| !s.trim().is_empty())?;
    e.comment = comment_zh
        .or(comment)
        .or(generic_zh)
        .or(generic)
        .filter(|s| !s.trim().is_empty());
    Some(e)
}

/// Minimal POSIX-like shell word splitting (double/single quotes + backslash escapes).
pub fn shell_split(input: &str) -> Vec<String> {
    let mut args = Vec::new();
    let mut cur = String::new();
    let mut has_token = false;
    let mut chars = input.chars().peekable();
    let mut in_double = false;
    let mut in_single = false;

    while let Some(c) = chars.next() {
        if in_single {
            if c == '\'' {
                in_single = false;
            } else {
                cur.push(c);
            }
            continue;
        }
        if in_double {
            match c {
                '"' => in_double = false,
                '\\' => {
                    if let Some(&n) = chars.peek() {
                        if matches!(n, '"' | '\\' | '$' | '`') {
                            cur.push(n);
                            chars.next();
                        } else {
                            cur.push('\\');
                        }
                    }
                }
                _ => cur.push(c),
            }
            continue;
        }
        match c {
            '"' => {
                in_double = true;
                has_token = true;
            }
            '\'' => {
                in_single = true;
                has_token = true;
            }
            '\\' => {
                if let Some(n) = chars.next() {
                    cur.push(n);
                    has_token = true;
                }
            }
            c if c.is_whitespace() => {
                if has_token {
                    args.push(std::mem::take(&mut cur));
                    has_token = false;
                }
            }
            _ => {
                cur.push(c);
                has_token = true;
            }
        }
    }
    if has_token {
        args.push(cur);
    }
    args
}

/// Split a desktop `Exec=` value into argv, stripping `%f %U ...` field codes and Flatpak `@@` markers.
pub fn parse_exec(exec: &str) -> Vec<String> {
    shell_split(exec)
        .into_iter()
        .filter(|t| {
            !matches!(
                t.as_str(),
                "%f" | "%F" | "%u" | "%U" | "%i" | "%c" | "%k" | "%d" | "%D" | "%n" | "%N" | "%v" | "%m"
                    | "@@" | "@@u" | "@@U"
            )
        })
        .map(|t| {
            let mut s = t.replace("%%", "\u{0}");
            for code in ["%f", "%F", "%u", "%U", "%i", "%c", "%k"] {
                s = s.replace(code, "");
            }
            s.replace('\u{0}', "%")
        })
        .filter(|t| !t.is_empty())
        .collect()
}

/// Index of the real program inside argv (skips `env` and `VAR=value` assignments).
pub fn program_index(argv: &[String]) -> Option<usize> {
    let mut i = 0usize;
    while i < argv.len() {
        let t = &argv[i];
        let base = t.rsplit('/').next().unwrap_or(t);
        if base == "env" || (t.contains('=') && !t.starts_with('-') && !t.contains('/')) {
            i += 1;
            continue;
        }
        if base == "env" {
            i += 1;
            continue;
        }
        return Some(i);
    }
    None
}

pub fn program_of(argv: &[String]) -> Option<String> {
    program_index(argv).map(|i| argv[i].clone())
}

pub fn basename(p: &str) -> String {
    p.rsplit('/').next().unwrap_or(p).to_string()
}

/// For `flatpak run [opts] <app-id>` returns (app-id, optional `--command=` value).
pub fn flatpak_target(argv: &[String]) -> Option<(String, Option<String>)> {
    let pi = program_index(argv)?;
    if basename(&argv[pi]) != "flatpak" {
        return None;
    }
    let run_pos = argv.iter().skip(pi).position(|t| t == "run")? + pi;
    let mut command = None;
    for t in &argv[run_pos + 1..] {
        if let Some(c) = t.strip_prefix("--command=") {
            command = Some(c.to_string());
            continue;
        }
        if t.starts_with('-') {
            continue;
        }
        return Some((t.clone(), command));
    }
    None
}

pub fn home_dir() -> PathBuf {
    env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("/root"))
}

fn data_home(home: &Path) -> PathBuf {
    env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| home.join(".local").join("share"))
}

/// Locate a program by absolute path or `$PATH` search.
pub fn which(program: &str) -> Option<PathBuf> {
    if program.is_empty() {
        return None;
    }
    if program.contains('/') {
        let p = PathBuf::from(program);
        return if p.exists() { Some(p) } else { None };
    }
    let mut dirs: Vec<PathBuf> = env::var_os("PATH")
        .map(|p| env::split_paths(&p).collect())
        .unwrap_or_default();
    let home = home_dir();
    for extra in ["/usr/local/bin", "/usr/bin", "/bin", "/usr/games", "/snap/bin"] {
        dirs.push(PathBuf::from(extra));
    }
    dirs.push(home.join(".local").join("bin"));
    dirs.into_iter().map(|d| d.join(program)).find(|c| c.is_file())
}

/// `Obsidian-1.5.3-x86_64` -> (`Obsidian`, Some(`1.5.3`))
pub fn clean_appimage_name(stem: &str) -> (String, Option<String>) {
    let mut s = stem.trim().to_string();
    let suffixes = [
        "-x86_64", "_x86_64", ".x86_64", "-x86-64", "-amd64", "_amd64", "-x64", "_x64", "-aarch64",
        "-arm64", "_arm64", "-linux", "_linux", "-linux64", ".linux", "-portable",
    ];
    loop {
        let lower = s.to_lowercase();
        match suffixes.iter().find(|suf| lower.ends_with(*suf)) {
            Some(suf) => {
                let n = s.len() - suf.len();
                s.truncate(n);
            }
            None => break,
        }
    }
    let parts: Vec<&str> = s.split(['-', '_']).filter(|p| !p.is_empty()).collect();
    let ver_pos = parts.iter().position(|p| {
        let q = p.strip_prefix('v').or_else(|| p.strip_prefix('V')).unwrap_or(p);
        q.chars().next().is_some_and(|c| c.is_ascii_digit()) && q.contains('.')
    });
    match ver_pos {
        Some(0) | None => (parts.join(" "), None),
        Some(i) => {
            let ver = parts[i..].join("-");
            let ver = ver.trim_start_matches(['v', 'V']).to_string();
            (parts[..i].join(" "), Some(ver))
        }
    }
}

pub fn desktop_dirs(home: &Path) -> Vec<PathBuf> {
    let dh = data_home(home);
    let mut dirs = vec![
        dh.join("applications"),
        dh.join("flatpak/exports/share/applications"),
        PathBuf::from("/var/lib/flatpak/exports/share/applications"),
        PathBuf::from("/var/lib/snapd/desktop/applications"),
    ];
    let data_dirs = env::var("XDG_DATA_DIRS")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "/usr/local/share:/usr/share".to_string());
    for d in data_dirs.split(':').filter(|s| !s.is_empty()) {
        dirs.push(PathBuf::from(d).join("applications"));
    }
    for d in ["/usr/local/share/applications", "/usr/share/applications"] {
        dirs.push(PathBuf::from(d));
    }
    let mut seen = HashSet::new();
    dirs.into_iter()
        .filter(|d| seen.insert(d.to_string_lossy().to_string()))
        .collect()
}

pub fn category_hint(categories: &[String]) -> Option<String> {
    let has = |names: &[&str]| categories.iter().any(|c| names.contains(&c.as_str()));
    let cat = if has(&["Archiving", "Compression"]) {
        "压缩解压"
    } else if has(&["FileTransfer", "P2P"]) {
        "下载传输"
    } else if has(&["FileManager", "FileTools"]) {
        "文件搜索与管理"
    } else if has(&["AudioVideo", "Audio", "Video", "Graphics", "Photography", "Player", "Recorder"]) {
        "影音与图像"
    } else if has(&["Development", "IDE", "Debugger"]) {
        "开发与数据调试"
    } else if has(&["Office", "TextEditor", "WordProcessor", "Viewer"]) {
        "文档与文本编辑"
    } else if has(&["Security"]) {
        "安全加密与备份同步"
    } else if has(&["Monitor", "HardwareSettings"]) {
        "硬件检测与启动盘"
    } else if has(&["Network", "RemoteAccess", "TerminalEmulator"]) {
        "进程诊断与网络工具"
    } else if has(&["Utility", "Accessibility"]) {
        "系统增强与桌面效率"
    } else {
        return None;
    };
    Some(cat.to_string())
}

fn is_system_component(e: &DesktopEntry, id: &str) -> bool {
    let sys = [
        "Settings",
        "DesktopSettings",
        "HardwareSettings",
        "X-GNOME-Settings-Panel",
        "X-KDE-settings-hardware",
        "X-XFCE-SettingsDialog",
        "X-XFCE-SystemSettings",
        "Screensaver",
        "X-LXQt-Settings",
    ];
    e.categories.iter().any(|c| sys.contains(&c.as_str()))
        || id.starts_with("org.gnome.Settings")
        || id.starts_with("gnome-") && id.ends_with("-panel")
}

// ------------------------------------------------------------------ package managers

#[derive(Debug, Default)]
pub struct PackageIndex {
    pub manager: &'static str,
    pub owner_of: HashMap<String, String>,
    pub version_of: HashMap<String, String>,
}

pub fn parse_dpkg_status(text: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for block in text.split("\n\n") {
        let mut pkg = None;
        let mut ver = None;
        let mut installed = false;
        for line in block.lines() {
            if let Some(v) = line.strip_prefix("Package:") {
                pkg = Some(v.trim().to_string());
            } else if let Some(v) = line.strip_prefix("Version:") {
                ver = Some(v.trim().to_string());
            } else if let Some(v) = line.strip_prefix("Status:") {
                installed = v.trim().ends_with("installed") && !v.contains("not-installed");
            }
        }
        if let (Some(p), Some(v), true) = (pkg, ver, installed) {
            map.insert(p, v);
        }
    }
    map
}

fn interesting_path(p: &str) -> bool {
    p.ends_with(".desktop") || p.starts_with("/usr/bin/") || p.starts_with("/usr/games/")
}

impl PackageIndex {
    pub fn build() -> Self {
        let dpkg_status = Path::new("/var/lib/dpkg/status");
        if dpkg_status.is_file() {
            let mut idx = PackageIndex {
                manager: "apt",
                ..Default::default()
            };
            if let Ok(text) = fs::read_to_string(dpkg_status) {
                idx.version_of = parse_dpkg_status(&text);
            }
            if let Ok(rd) = fs::read_dir("/var/lib/dpkg/info") {
                for ent in rd.flatten() {
                    let name = ent.file_name().to_string_lossy().to_string();
                    let Some(pkg) = name.strip_suffix(".list") else {
                        continue;
                    };
                    if pkg.starts_with("linux-") || pkg.starts_with("firmware-") {
                        continue;
                    }
                    let pkg = pkg.split(':').next().unwrap_or(pkg).to_string();
                    if let Ok(text) = fs::read_to_string(ent.path()) {
                        for line in text.lines().filter(|l| interesting_path(l)) {
                            idx.owner_of.insert(line.to_string(), pkg.clone());
                        }
                    }
                }
            }
            return idx;
        }

        let pacman_local = Path::new("/var/lib/pacman/local");
        if pacman_local.is_dir() {
            let mut idx = PackageIndex {
                manager: "pacman",
                ..Default::default()
            };
            if let Ok(rd) = fs::read_dir(pacman_local) {
                for ent in rd.flatten() {
                    let dir = ent.path();
                    let Ok(desc) = fs::read_to_string(dir.join("desc")) else {
                        continue;
                    };
                    let mut lines = desc.lines();
                    let (mut name, mut ver) = (None, None);
                    while let Some(l) = lines.next() {
                        match l.trim() {
                            "%NAME%" => name = lines.next().map(|s| s.trim().to_string()),
                            "%VERSION%" => ver = lines.next().map(|s| s.trim().to_string()),
                            _ => {}
                        }
                    }
                    let Some(name) = name else { continue };
                    if let Some(v) = ver {
                        idx.version_of.insert(name.clone(), v);
                    }
                    if let Ok(files) = fs::read_to_string(dir.join("files")) {
                        for l in files.lines() {
                            let p = format!("/{}", l.trim());
                            if interesting_path(&p) {
                                idx.owner_of.insert(p, name.clone());
                            }
                        }
                    }
                }
            }
            return idx;
        }

        if Path::new("/var/lib/rpm").exists() || Path::new("/usr/lib/sysimage/rpm").exists() {
            return PackageIndex {
                manager: "rpm",
                ..Default::default()
            };
        }
        PackageIndex::default()
    }

    pub fn lookup(&self, path: &str) -> Option<(String, Option<String>)> {
        let pkg = self.owner_of.get(path)?;
        Some((pkg.clone(), self.version_of.get(pkg).cloned()))
    }
}

pub fn metainfo_release_version(xml: &str) -> Option<String> {
    let pos = xml.find("<release ")?;
    let tag_end = xml[pos..].find('>')? + pos;
    let tag = &xml[pos..tag_end];
    let vpos = tag.find("version=")? + "version=".len();
    let quote = tag[vpos..].chars().next()?;
    let rest = &tag[vpos + quote.len_utf8()..];
    let end = rest.find(quote)?;
    Some(rest[..end].trim().to_string()).filter(|s| !s.is_empty())
}

fn flatpak_version(app_id: &str, home: &Path) -> Option<String> {
    let bases = [
        data_home(home).join("flatpak/app"),
        PathBuf::from("/var/lib/flatpak/app"),
    ];
    for b in bases {
        let files = b.join(app_id).join("current/active/files/share");
        for cand in [
            files.join("metainfo").join(format!("{}.metainfo.xml", app_id)),
            files.join("metainfo").join(format!("{}.appdata.xml", app_id)),
            files.join("appdata").join(format!("{}.appdata.xml", app_id)),
        ] {
            if let Ok(xml) = fs::read_to_string(&cand) {
                if let Some(v) = metainfo_release_version(&xml) {
                    return Some(v);
                }
            }
        }
    }
    None
}

fn snap_version(snap_name: &str) -> Option<String> {
    let yaml = fs::read_to_string(format!("/snap/{}/current/meta/snap.yaml", snap_name)).ok()?;
    yaml.lines()
        .find_map(|l| l.strip_prefix("version:"))
        .map(|v| v.trim().trim_matches(['\'', '"']).to_string())
        .filter(|s| !s.is_empty())
}

// ------------------------------------------------------------------ icons

pub fn resolve_icon(icon: &str, home: &Path) -> Option<PathBuf> {
    let icon = icon.trim();
    if icon.is_empty() {
        return None;
    }
    if icon.starts_with('/') {
        let p = PathBuf::from(icon);
        return if p.is_file() { Some(p) } else { None };
    }
    let dh = data_home(home);
    let bases = [
        dh.join("icons"),
        home.join(".icons"),
        dh.join("flatpak/exports/share/icons"),
        PathBuf::from("/var/lib/flatpak/exports/share/icons"),
        PathBuf::from("/usr/local/share/icons"),
        PathBuf::from("/usr/share/icons"),
    ];
    let sizes = ["128x128", "96x96", "64x64", "256x256", "48x48", "scalable", "512x512"];
    for base in &bases {
        for size in sizes {
            for ext in ["png", "svg"] {
                let p = base.join("hicolor").join(size).join("apps").join(format!("{}.{}", icon, ext));
                if p.is_file() {
                    return Some(p);
                }
            }
        }
    }
    for ext in ["png", "svg"] {
        let p = PathBuf::from("/usr/share/pixmaps").join(format!("{}.{}", icon, ext));
        if p.is_file() {
            return Some(p);
        }
    }
    let direct = PathBuf::from("/usr/share/pixmaps").join(icon);
    if direct.is_file() {
        return Some(direct);
    }
    None
}

// ------------------------------------------------------------------ desktop entry helpers

pub fn desktop_id_of(path: &Path) -> String {
    path.file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default()
}

pub fn load_desktop(path: &Path) -> Option<DesktopEntry> {
    let text = fs::read_to_string(path).ok()?;
    parse_desktop_entry(&text)
}

/// FileMeta for a `.desktop` file, an AppImage or a plain executable.
pub fn file_meta(path: &Path) -> FileMeta {
    let mut meta = FileMeta::default();
    if let Ok(m) = fs::metadata(path) {
        if let Ok(t) = m.modified() {
            meta.file_modified_date = system_time_to_date(t);
        }
    }
    let lower = path.to_string_lossy().to_lowercase();
    if lower.ends_with(".desktop") {
        if let Some(e) = load_desktop(path) {
            let argv = parse_exec(&e.exec);
            let flat = flatpak_target(&argv);
            meta.product_name = Some(e.name.clone());
            meta.file_description = e.comment.clone();
            meta.bundle_id = Some(
                flat.as_ref()
                    .map(|(id, _)| id.clone())
                    .unwrap_or_else(|| desktop_id_of(path)),
            );
            meta.exe_name_hint = match &flat {
                Some((_, Some(cmd))) => Some(basename(cmd)),
                Some((id, None)) => id.rsplit('.').next().map(|s| s.to_lowercase()),
                None => program_of(&argv).map(|p| basename(&p)),
            };
            meta.icon_hint = e.icon.as_deref().and_then(|i| resolve_icon(i, &home_dir()));
        }
    } else if lower.ends_with(".appimage") {
        if let Some(stem) = path.file_stem().map(|s| s.to_string_lossy().to_string()) {
            let (name, ver) = clean_appimage_name(&stem);
            if !name.is_empty() {
                meta.product_name = Some(name);
            }
            meta.version = ver;
        }
    }
    meta
}

/// argv used to launch a `.desktop` entry (field codes removed, terminal wrapped if needed).
pub fn desktop_launch_argv(path: &Path) -> Result<(Vec<String>, Option<PathBuf>), String> {
    let e = load_desktop(path).ok_or_else(|| "无法解析 .desktop 启动项".to_string())?;
    let mut argv = parse_exec(&e.exec);
    if argv.is_empty() {
        return Err("该 .desktop 启动项缺少 Exec 命令".to_string());
    }
    if let Some(pi) = program_index(&argv) {
        if pi > 0 && basename(&argv[0]) == "env" {
            // keep env prefix: env handles VAR=VALUE assignments itself
        }
    }
    if e.terminal {
        argv = wrap_in_terminal(argv)?;
    }
    let wd = e.working_dir.map(PathBuf::from).filter(|p| p.is_dir());
    Ok((argv, wd))
}

pub fn wrap_in_terminal(cmd: Vec<String>) -> Result<Vec<String>, String> {
    let terms: [(&str, &[&str]); 7] = [
        ("x-terminal-emulator", &["-e"]),
        ("gnome-terminal", &["--"]),
        ("konsole", &["-e"]),
        ("xfce4-terminal", &["-x"]),
        ("kitty", &[]),
        ("alacritty", &["-e"]),
        ("xterm", &["-e"]),
    ];
    for (t, prefix) in terms {
        if let Some(p) = which(t) {
            let mut argv = vec![p.to_string_lossy().to_string()];
            argv.extend(prefix.iter().map(|s| s.to_string()));
            argv.extend(cmd);
            return Ok(argv);
        }
    }
    Err("未找到可用的终端模拟器来运行该命令行程序".to_string())
}

/// File to highlight in the file manager for a `.desktop` item: the real binary when resolvable.
pub fn desktop_reveal_target(path: &Path) -> PathBuf {
    if let Some(e) = load_desktop(path) {
        let argv = parse_exec(&e.exec);
        if let Some((id, _)) = flatpak_target(&argv) {
            for base in [
                data_home(&home_dir()).join("flatpak/app"),
                PathBuf::from("/var/lib/flatpak/app"),
            ] {
                let d = base.join(&id);
                if d.is_dir() {
                    return d;
                }
            }
        } else if let Some(prog) = program_of(&argv) {
            if let Some(p) = which(&prog) {
                return p;
            }
        }
    }
    path.to_path_buf()
}

// ------------------------------------------------------------------ full installed scan

pub fn scan_installed(dict: &DictionaryEngine) -> Vec<RawInstalledApp> {
    let home = home_dir();
    let pkg = PackageIndex::build();
    let user_flatpak = data_home(&home).join("flatpak");
    let mut seen_ids: HashSet<String> = HashSet::new();
    let mut seen_exes: HashSet<String> = HashSet::new();
    let mut out = Vec::new();

    let mut files: Vec<PathBuf> = Vec::new();
    for dir in desktop_dirs(&home) {
        collect_desktop_files(&dir, 0, &mut files);
    }

    for path in files {
        let id = desktop_id_of(&path);
        if id.is_empty() || !seen_ids.insert(id.clone()) || id.to_lowercase().contains("toolshelf") {
            continue;
        }
        let Some(e) = load_desktop(&path) else { continue };
        if !e.is_application || e.hidden || e.no_display {
            continue;
        }
        let argv = parse_exec(&e.exec);
        let flat = flatpak_target(&argv);
        let program = program_of(&argv);

        if let Some(te) = &e.try_exec {
            if which(te).is_none() {
                continue;
            }
        }
        let resolved_bin = program.as_deref().and_then(which);
        if flat.is_none() && resolved_bin.is_none() {
            continue; // stale launcher whose program is gone
        }

        let path_str = path.to_string_lossy().to_string();
        let is_user_flatpak = path_str.starts_with(&user_flatpak.to_string_lossy().to_string());
        let (bundle_id, exe_hint, version, uninstall, location) = if let Some((app_id, cmd)) = &flat {
            let base = if is_user_flatpak { user_flatpak.join("app") } else { PathBuf::from("/var/lib/flatpak/app") };
            let hint = cmd
                .as_ref()
                .map(|c| basename(c))
                .or_else(|| app_id.rsplit('.').next().map(|s| s.to_lowercase()));
            let un = if is_user_flatpak {
                format!("flatpak uninstall --user {}", app_id)
            } else {
                format!("flatpak uninstall {}", app_id)
            };
            let loc = base.join(app_id);
            (
                app_id.clone(),
                hint,
                flatpak_version(app_id, &home),
                Some(un),
                if loc.is_dir() { Some(loc.to_string_lossy().to_string()) } else { None },
            )
        } else if path_str.starts_with("/var/lib/snapd/") {
            let snap = id.split('_').next().unwrap_or(&id).to_string();
            (
                id.clone(),
                program.as_deref().map(basename),
                snap_version(&snap),
                Some(format!("sudo snap remove {}", snap)),
                Some(format!("/snap/{}/current", snap)),
            )
        } else {
            let owner = pkg.lookup(&path_str).or_else(|| {
                resolved_bin
                    .as_ref()
                    .and_then(|b| pkg.lookup(&b.to_string_lossy()))
            });
            let un = match (&owner, pkg.manager) {
                (Some((p, _)), "apt") => Some(format!("sudo apt remove {}", p)),
                (Some((p, _)), "pacman") => Some(format!("sudo pacman -R {}", p)),
                (None, "rpm") if path_str.starts_with("/usr/") => {
                    Some(format!("sudo dnf remove \"$(rpm -qf '{}')\"", path_str))
                }
                _ => None,
            };
            (
                id.clone(),
                program.as_deref().map(basename),
                owner.and_then(|(_, v)| v),
                un,
                resolved_bin
                    .as_ref()
                    .and_then(|b| b.parent())
                    .map(|p| p.to_string_lossy().to_string()),
            )
        };

        if let Some(h) = &exe_hint {
            seen_exes.insert(h.to_lowercase());
        }
        let install_date = fs::metadata(&path)
            .ok()
            .and_then(|m| m.modified().ok())
            .and_then(system_time_to_date);

        out.push(RawInstalledApp {
            key_id: format!("desktop://{}", id.to_lowercase()),
            display_name: e.name.clone(),
            display_version: version.unwrap_or_default(),
            publisher: String::new(),
            install_location: location,
            exe_path: Some(path.clone()),
            bundle_id: Some(bundle_id),
            exe_name_hint: exe_hint,
            summary_hint: e.comment.clone(),
            category_hint: category_hint(&e.categories),
            icon_hint: e.icon.as_deref().and_then(|i| resolve_icon(i, &home)),
            uninstall_kind: uninstall.as_ref().map(|_| "command_hint".to_string()),
            uninstall_string: uninstall,
            quiet_uninstall_string: None,
            registry_url: None,
            install_date,
            is_runtime: is_system_component(&e, &id),
        });
    }

    // Command-line tools that only exist as binaries (ffmpeg, yt-dlp, pandoc ...): dictionary hits only.
    let bin_dirs = [
        PathBuf::from("/usr/bin"),
        PathBuf::from("/usr/local/bin"),
        home.join(".local/bin"),
        PathBuf::from("/snap/bin"),
    ];
    for dir in bin_dirs {
        let Ok(rd) = fs::read_dir(&dir) else { continue };
        for ent in rd.flatten() {
            let name = ent.file_name().to_string_lossy().to_string();
            if !dict.matches_exe_filename_quick(&name) || !seen_exes.insert(name.to_lowercase()) {
                continue;
            }
            let p = ent.path();
            let ps = p.to_string_lossy().to_string();
            let owner = pkg.lookup(&ps);
            let un = match (&owner, pkg.manager) {
                (Some((pk, _)), "apt") => Some(format!("sudo apt remove {}", pk)),
                (Some((pk, _)), "pacman") => Some(format!("sudo pacman -R {}", pk)),
                _ => None,
            };
            out.push(RawInstalledApp {
                key_id: format!("bin://{}", ps.to_lowercase()),
                display_version: owner.and_then(|(_, v)| v).unwrap_or_default(),
                install_location: Some(dir.to_string_lossy().to_string()),
                exe_path: Some(p.clone()),
                exe_name_hint: Some(name.clone()),
                uninstall_kind: un.as_ref().map(|_| "command_hint".to_string()),
                uninstall_string: un,
                install_date: fs::metadata(&p).ok().and_then(|m| m.modified().ok()).and_then(system_time_to_date),
                ..Default::default()
            });
        }
    }

    out
}

fn collect_desktop_files(dir: &Path, depth: u32, out: &mut Vec<PathBuf>) {
    if depth > 1 {
        return;
    }
    let Ok(rd) = fs::read_dir(dir) else { return };
    let mut entries: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            collect_desktop_files(&p, depth + 1, out);
        } else if p.extension().and_then(|e| e.to_str()) == Some("desktop") {
            out.push(p);
        }
    }
}
