//! Persistent log of every crash the launcher has seen and which fix,
//! if any, was applied. Stored as JSON in `<data>/crash_fixes.json`.
//!
//! Entries are keyed by the crash source (report path + title); a new
//! diagnosis upserts the entry, an applied fix marks it.

use crate::health::CrashDiagnosis;
use crate::paths;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CrashFixEntry {
    /// Stable key: report path + title, or `instance:synthetic-...`.
    pub id: String,
    /// Precise local wall-clock time when first recorded, `YYYY-MM-DD HH:MM:SS`.
    pub timestamp: String,
    /// Unix epoch milliseconds when first recorded.
    pub timestamp_ms: u128,
    /// Precise timestamp inside the crash report itself, when it carries one.
    pub crash_timestamp: String,
    pub instance: String,
    pub title: String,
    pub cause: String,
    pub suggestion: String,
    /// The fix applied, if any. `None` = crash seen, no fix applied.
    pub fix_applied: Option<String>,
    /// When a fix was applied (`YYYY-MM-DD HH:MM:SS`), if it was.
    pub fix_timestamp: Option<String>,
    pub report_path: String,
}

pub fn log_path() -> PathBuf {
    paths::data_dir().join("crash_fixes.json")
}

fn now_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

/// Converts Unix seconds to a civil `YYYY-MM-DD HH:MM:SS` (UTC), correcting
/// for local offset when we can read it. We try `date` first; pure UTC is the
/// fallback. Precision: one second.
pub fn format_time(ms: u128) -> String {
    let secs = (ms / 1000) as i64;
    // Try the system `date` for a local-time rendering, matching what users
    // see in crash reports. Fall back to pure UTC conversion.
    if let Ok(out) = std::process::Command::new("date")
        .arg(format!("-d @{}", secs))
        .arg("+%Y-%m-%d %H:%M:%S")
        .output()
    {
        if out.status.success() {
            let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !text.is_empty() {
                return text;
            }
        }
    }
    format_time_utc(ms)
}

fn format_time_utc(ms: u128) -> String {
    let secs = (ms / 1000) as i64;
    let days = secs.div_euclid(86_400);
    let tod = secs.rem_euclid(86_400);
    let (h, m, s) = (tod / 3600, (tod % 3600) / 60, tod % 60);
    let (y, mo, d) = civil_from_days(days);
    format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02}", y, mo, d, h, m, s)
}

/// Howard Hinnant's `civil_from_days`.
fn civil_from_days(z0: i64) -> (i64, u32, u32) {
    let z = z0 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = if m <= 2 { y + 1 } else { y };
    (y, m, d)
}

/// Pulls `crash-2026-12-06_20.02.15-client.txt` into `2026-12-06 20:02:15`.
fn timestamp_from_report_path(path: &str) -> String {
    let name = path.rsplit(['/', '\\']).next().unwrap_or(path);
    let Some(rest) = name.strip_prefix("crash-") else {
        return String::new();
    };
    let bytes: Vec<char> = rest.chars().collect();
    // `YYYY-MM-DD_HH.MM.SS`
    if rest.len() >= 19 {
        let date = &rest[0..10];
        let time = rest[11..19].replace('.', ":");
        let _ = bytes;
        return format!("{} {}", date, time);
    }
    String::new()
}

fn read_all() -> Vec<CrashFixEntry> {
    let Ok(text) = fs::read_to_string(log_path()) else {
        return Vec::new();
    };
    serde_json::from_str::<Vec<CrashFixEntry>>(&text).unwrap_or_default()
}

fn write_all(entries: &[CrashFixEntry]) {
    if let Ok(text) = serde_json::to_string_pretty(entries) {
        let _ = paths::write(&log_path(), text.as_bytes());
    }
}

/// Everything recorded so far, newest first.
pub fn history() -> Vec<CrashFixEntry> {
    let mut entries = read_all();
    entries.sort_by(|a, b| b.timestamp_ms.cmp(&a.timestamp_ms));
    entries
}

/// Records (or refreshes) a crash diagnosis. Returns its key.
pub fn record_crash(instance: &str, doc: &CrashDiagnosis) -> String {
    let id = format!("{}#{}", doc.path.display(), doc.title);
    let mut entries = read_all();
    if let Some(entry) = entries.iter_mut().find(|e| e.id == id) {
        // Refresh the diagnosis text; keep fix info and original time.
        entry.title = doc.title.clone();
        entry.cause = doc.cause.clone();
        entry.suggestion = doc.suggestion.clone();
        entry.instance = instance.to_string();
        let key = id.clone();
        write_all(&entries);
        return key;
    }
    let ms = now_ms();
    let report_path = doc.path.display().to_string();
    let crash_timestamp = timestamp_from_report_path(&report_path);
    entries.push(CrashFixEntry {
        id: id.clone(),
        timestamp: format_time(ms),
        timestamp_ms: ms,
        crash_timestamp,
        instance: instance.to_string(),
        title: doc.title.clone(),
        cause: doc.cause.clone(),
        suggestion: doc.suggestion.clone(),
        fix_applied: None,
        fix_timestamp: None,
        report_path,
    });
    write_all(&entries);
    id
}

/// Marks the entry for `doc` (current instance) with an applied fix.
pub fn record_fix(instance: &str, doc: &CrashDiagnosis, fix: &str) {
    let id = record_crash(instance, doc);
    let mut entries = read_all();
    if let Some(entry) = entries.iter_mut().find(|e| e.id == id) {
        let already = entry.fix_applied.as_deref() == Some(fix);
        let mut applied = entry.fix_applied.clone().unwrap_or_default();
        if !applied.split(" + ").any(|part| part == fix) {
            if !applied.is_empty() {
                applied.push_str(" + ");
            }
            applied.push_str(fix);
        }
        entry.fix_applied = Some(applied);
        if !already {
            entry.fix_timestamp = Some(format_time(now_ms()));
        }
    }
    write_all(&entries);
}

/// Records a standalone event (e.g. an automatic repair) with no report.
pub fn record_event(instance: &str, title: &str, cause: &str, fix: &str) {
    let id = format!("synthetic#{}#{}", instance, title);
    let mut entries = read_all();
    if let Some(entry) = entries.iter_mut().find(|e| e.id == id) {
        entry.fix_applied = Some(fix.to_string());
        entry.fix_timestamp = Some(format_time(now_ms()));
    } else {
        let ms = now_ms();
        entries.push(CrashFixEntry {
            id,
            timestamp: format_time(ms),
            timestamp_ms: ms,
            crash_timestamp: String::new(),
            instance: instance.to_string(),
            title: title.to_string(),
            cause: cause.to_string(),
            suggestion: fix.to_string(),
            fix_applied: Some(fix.to_string()),
            fix_timestamp: Some(format_time(ms)),
            report_path: String::new(),
        });
    }
    write_all(&entries);
}

pub fn clear() {
    let _ = fs::remove_file(log_path());
}
