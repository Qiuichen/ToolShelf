use std::env;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct ParsedShortcut {
    pub target_path: PathBuf,
    pub arguments: Option<String>,
}

/// Pure offline `[MS-SHLLINK]` Windows `.lnk` binary shortcut parser.
/// Extracts target `.exe` path and command-line arguments without spawning PowerShell or COM threads.
pub fn parse_lnk_shortcut(lnk_path: &Path) -> Result<ParsedShortcut, String> {
    let data = fs::read(lnk_path).map_err(|e| format!("读取快捷方式失败: {}", e))?;
    if data.len() < 76 {
        return Err("无效的 .lnk 快捷方式文件（文件头过短）".to_string());
    }

    let header_size = read_u32(&data, 0).unwrap_or(0);
    if header_size != 0x0000_004C {
        return Err("不是标准的 Windows .lnk 快捷方式文件".to_string());
    }

    let link_flags = read_u32(&data, 0x14).unwrap_or(0);
    let has_id_list = (link_flags & 0x01) != 0;
    let has_link_info = (link_flags & 0x02) != 0;
    let has_name = (link_flags & 0x04) != 0;
    let has_relative_path = (link_flags & 0x08) != 0;
    let has_working_dir = (link_flags & 0x10) != 0;
    let has_arguments = (link_flags & 0x20) != 0;
    let has_icon_location = (link_flags & 0x40) != 0;
    let is_unicode = (link_flags & 0x80) != 0;

    let mut pos: usize = 76;

    // 1. Skip LinkTargetIDList
    if has_id_list {
        let id_list_size = read_u16(&data, pos).ok_or("损坏的 IDList 结构")? as usize;
        pos = pos.saturating_add(2 + id_list_size);
    }

    // 2. Parse LinkInfo block for LocalBasePath (+ CommonPathSuffix)
    let mut link_info_target: Option<String> = None;
    if has_link_info && pos + 28 <= data.len() {
        let info_size = read_u32(&data, pos).unwrap_or(0) as usize;
        let info_hdr_size = read_u32(&data, pos + 4).unwrap_or(0) as usize;
        let info_flags = read_u32(&data, pos + 8).unwrap_or(0);
        if info_size >= 28 && pos + info_size <= data.len() {
            let block = &data[pos..pos + info_size];
            if (info_flags & 0x01) != 0 {
                // VolumeIDAndLocalBasePath
                if info_hdr_size >= 0x24 && block.len() >= 0x24 {
                    let base_uni_off = read_u32(block, 0x1C).unwrap_or(0) as usize;
                    let suffix_uni_off = read_u32(block, 0x20).unwrap_or(0) as usize;
                    if base_uni_off > 0 && base_uni_off < block.len() {
                        let base = read_utf16_z(block, base_uni_off);
                        let suffix = if suffix_uni_off > 0 && suffix_uni_off < block.len() {
                            read_utf16_z(block, suffix_uni_off)
                        } else {
                            String::new()
                        };
                        let combined = join_base_and_suffix(&base, &suffix);
                        if !combined.is_empty() {
                            link_info_target = Some(combined);
                        }
                    }
                }
                if link_info_target.is_none() {
                    let base_off = read_u32(block, 0x10).unwrap_or(0) as usize;
                    let suffix_off = read_u32(block, 0x18).unwrap_or(0) as usize;
                    if base_off > 0 && base_off < block.len() {
                        let base = read_ansi_z(block, base_off);
                        let suffix = if suffix_off > 0 && suffix_off < block.len() {
                            read_ansi_z(block, suffix_off)
                        } else {
                            String::new()
                        };
                        let combined = join_base_and_suffix(&base, &suffix);
                        if !combined.is_empty() {
                            link_info_target = Some(combined);
                        }
                    }
                }
            }
        }
        pos = pos.saturating_add(info_size);
    }

    // 3. Parse StringData sections in spec order
    let mut relative_path: Option<String> = None;
    let mut working_dir: Option<String> = None;
    let mut arguments: Option<String> = None;

    if has_name {
        let _ = read_counted_string(&data, &mut pos, is_unicode);
    }
    if has_relative_path {
        relative_path = read_counted_string(&data, &mut pos, is_unicode);
    }
    if has_working_dir {
        working_dir = read_counted_string(&data, &mut pos, is_unicode);
    }
    if has_arguments {
        arguments = read_counted_string(&data, &mut pos, is_unicode)
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
    }
    if has_icon_location {
        let _ = read_counted_string(&data, &mut pos, is_unicode);
    }

    // 4. Parse ExtraData blocks for EnvironmentVariableDataBlock (0xA0000001)
    let mut env_target: Option<String> = None;
    while pos + 8 <= data.len() {
        let blk_size = read_u32(&data, pos).unwrap_or(0) as usize;
        if blk_size < 4 || pos + blk_size > data.len() {
            break;
        }
        let sig = read_u32(&data, pos + 4).unwrap_or(0);
        if sig == 0xA000_0001 && blk_size >= 788 {
            // TargetUnicode starts at offset 268 (520 bytes)
            let uni = read_utf16_z(&data[pos..pos + blk_size], 268);
            if !uni.is_empty() {
                env_target = Some(expand_env_vars(&uni));
            } else {
                let ansi = read_ansi_z(&data[pos..pos + blk_size], 8);
                if !ansi.is_empty() {
                    env_target = Some(expand_env_vars(&ansi));
                }
            }
        }
        pos += blk_size;
    }

    // Resolve best candidate path
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Some(ref t) = link_info_target {
        candidates.push(PathBuf::from(expand_env_vars(t)));
    }
    if let Some(ref et) = env_target {
        candidates.push(PathBuf::from(et));
    }
    if let Some(ref rel) = relative_path {
        if let Some(parent) = lnk_path.parent() {
            candidates.push(parent.join(rel));
        }
        if let Some(ref wd) = working_dir {
            candidates.push(PathBuf::from(expand_env_vars(wd)).join(rel));
        }
    }

    for cand in &candidates {
        if cand.is_file() {
            return Ok(ParsedShortcut {
                target_path: cand.clone(),
                arguments,
            });
        }
    }

    if let Some(first) = candidates.into_iter().next() {
        return Ok(ParsedShortcut {
            target_path: first,
            arguments,
        });
    }

    Err("无法从快捷方式中解析目标可执行文件路径".to_string())
}

pub fn expand_env_vars(input: &str) -> String {
    if !input.contains('%') {
        return input.to_string();
    }
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '%' {
            let mut var_name = String::new();
            let mut closed = false;
            while let Some(&nc) = chars.peek() {
                chars.next();
                if nc == '%' {
                    closed = true;
                    break;
                }
                var_name.push(nc);
            }
            if closed && !var_name.is_empty() {
                if let Ok(val) = env::var(&var_name) {
                    out.push_str(&val);
                } else {
                    out.push('%');
                    out.push_str(&var_name);
                    out.push('%');
                }
            } else {
                out.push('%');
                out.push_str(&var_name);
            }
        } else {
            out.push(ch);
        }
    }
    out
}

fn join_base_and_suffix(base: &str, suffix: &str) -> String {
    if suffix.is_empty() {
        return base.to_string();
    }
    if base.ends_with('\\') || suffix.starts_with('\\') {
        format!("{}{}", base, suffix)
    } else {
        format!("{}\\{}", base, suffix)
    }
}

fn read_u16(buf: &[u8], off: usize) -> Option<u16> {
    let slice = buf.get(off..off + 2)?;
    Some(u16::from_le_bytes([slice[0], slice[1]]))
}

fn read_u32(buf: &[u8], off: usize) -> Option<u32> {
    let slice = buf.get(off..off + 4)?;
    Some(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

fn read_utf16_z(buf: &[u8], off: usize) -> String {
    let mut units = Vec::new();
    let mut p = off;
    while p + 2 <= buf.len() {
        let u = u16::from_le_bytes([buf[p], buf[p + 1]]);
        if u == 0 {
            break;
        }
        units.push(u);
        p += 2;
    }
    String::from_utf16_lossy(&units)
}

fn read_ansi_z(buf: &[u8], off: usize) -> String {
    let mut end = off;
    while end < buf.len() && buf[end] != 0 {
        end += 1;
    }
    String::from_utf8_lossy(&buf[off..end]).to_string()
}

fn read_counted_string(buf: &[u8], pos: &mut usize, is_unicode: bool) -> Option<String> {
    let count = read_u16(buf, *pos)? as usize;
    *pos += 2;
    if is_unicode {
        let byte_len = count.checked_mul(2)?;
        let slice = buf.get(*pos..*pos + byte_len)?;
        *pos += byte_len;
        let units: Vec<u16> = slice
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        Some(String::from_utf16_lossy(&units))
    } else {
        let slice = buf.get(*pos..*pos + count)?;
        *pos += count;
        Some(String::from_utf8_lossy(slice).to_string())
    }
}
