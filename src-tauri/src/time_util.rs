use std::time::{SystemTime, UNIX_EPOCH};

/// Convert Unix epoch seconds to `(year, month, day, hour, minute)` in UTC+8 / local-friendly display
/// using Howard Hinnant's civil_from_days algorithm (zero external crate dependencies).
pub fn unix_secs_to_ymdhms(secs: u64) -> (i32, u32, u32, u32, u32) {
    // Apply +8h offset for standard local display on Windows CN, or query system bias
    let offset_secs = local_utc_offset_secs();
    let adjusted = (secs as i64).saturating_add(offset_secs);
    let days = adjusted.div_euclid(86_400);
    let rem = adjusted.rem_euclid(86_400) as u32;
    let hour = rem / 3600;
    let minute = (rem % 3600) / 60;

    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u32; // [0, 146096]
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365; // [0, 399]
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // [0, 365]
    let mp = (5 * doy + 2) / 153; // [0, 11]
    let d = doy - (153 * mp + 2) / 5 + 1; // [1, 31]
    let m = if mp < 10 { mp + 3 } else { mp - 9 }; // [1, 12]
    let year = (y + if m <= 2 { 1 } else { 0 }) as i32;
    (year, m, d, hour, minute)
}

fn local_utc_offset_secs() -> i64 {
    // Default +8h (28800s) for zh-CN Windows environment
    28_800
}

pub fn current_year() -> i32 {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(d) => {
            let (y, _, _, _, _) = unix_secs_to_ymdhms(d.as_secs());
            y.max(2025)
        }
        Err(_) => 2026,
    }
}

/// Format PE `IMAGE_FILE_HEADER.TimeDateStamp` with strict validity check:
/// Returns `None` if year < 1995 or year > current_year + 1 (e.g. reproducible build hash timestamp).
pub fn format_pe_build_timestamp(raw_ts: u32) -> Option<String> {
    if raw_ts == 0 || raw_ts == u32::MAX {
        return None;
    }
    let (year, month, day, hour, min) = unix_secs_to_ymdhms(raw_ts as u64);
    let max_year = current_year() + 1;
    if year < 1995 || year > max_year {
        return None;
    }
    Some(format!("{:04}-{:02}-{:02} {:02}:{:02}", year, month, day, hour, min))
}

pub fn system_time_to_date(st: SystemTime) -> Option<String> {
    let dur = st.duration_since(UNIX_EPOCH).ok()?;
    let (year, month, day, _, _) = unix_secs_to_ymdhms(dur.as_secs());
    if year < 1980 || year > current_year() + 2 {
        return None;
    }
    Some(format!("{:04}-{:02}-{:02}", year, month, day))
}

pub fn now_datetime_str() -> String {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(d) => {
            let (y, m, day, h, min) = unix_secs_to_ymdhms(d.as_secs());
            format!("{:04}-{:02}-{:02} {:02}:{:02}", y, m, day, h, min)
        }
        Err(_) => "2026-12-18 12:00".to_string(),
    }
}

/// Parse Windows Registry `InstallDate` (usually `YYYYMMDD` or `YYYY-MM-DD` or `YYYY/MM/DD`)
pub fn parse_registry_install_date(raw: &str) -> Option<String> {
    let s = raw.trim();
    if s.is_empty() {
        return None;
    }
    let digits: String = s.chars().filter(|c| c.is_ascii_digit()).collect();
    if digits.len() == 8 {
        let year: i32 = digits[0..4].parse().ok()?;
        let month: u32 = digits[4..6].parse().ok()?;
        let day: u32 = digits[6..8].parse().ok()?;
        if (1990..=current_year() + 1).contains(&year)
            && (1..=12).contains(&month)
            && (1..=31).contains(&day)
        {
            return Some(format!("{:04}-{:02}-{:02}", year, month, day));
        }
    }
    None
}

pub fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    let b = bytes as f64;
    if b >= GB {
        format!("{:.2} GB", b / GB)
    } else if b >= MB {
        format!("{:.2} MB", b / MB)
    } else if b >= KB {
        format!("{:.1} KB", b / KB)
    } else {
        format!("{} B", bytes)
    }
}
