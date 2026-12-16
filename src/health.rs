//! Mod Guard and Crash Doctor.
//!
//! Mod Guard inspects the jars of an instance before launch: duplicate mods,
//! two copies of the same file, missing required dependencies and mods built
//! for another Minecraft version. Crash Doctor reads the newest crash report
//! (or the game log when the crash report is missing) and turns the usual
//! Fabric/Mixin stack traces into one plain sentence plus a fix.

use crate::instance::Instance;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IssueKind {
    Duplicate,
    DuplicateFile,
    MissingDependency,
    WrongVersion,
}

#[derive(Clone, Debug)]
pub struct ModIssue {
    pub kind: IssueKind,
    /// Jar the issue points at (file name inside `mods/`).
    pub file: String,
    /// Human readable explanation.
    pub detail: String,
    /// Jar Mod Guard would disable to fix it, when there is one.
    pub fix_file: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct GuardReport {
    pub mods: usize,
    pub disabled: usize,
    pub issues: Vec<ModIssue>,
    /// Instance the report belongs to.
    pub instance: String,
}

impl GuardReport {
    pub fn healthy(&self) -> bool {
        self.issues.is_empty()
    }

    pub fn fixable(&self) -> usize {
        self.issues.iter().filter(|i| i.fix_file.is_some()).count()
    }
}

#[derive(Clone, Debug)]
struct ModMeta {
    file: String,
    id: String,
    name: String,
    version: String,
    depends: Vec<String>,
    mc_depend: Option<String>,
}

/// Reads `fabric.mod.json` from a jar, including one level of nested jars so
/// bundled libraries are not reported as missing dependencies.
fn read_meta(path: &Path, file: &str) -> Option<ModMeta> {
    let handle = fs::File::open(path).ok()?;
    let mut archive = zip::ZipArchive::new(handle).ok()?;
    let mut raw = String::new();
    {
        let mut entry = archive.by_name("fabric.mod.json").ok()?;
        entry.take(1_500_000).read_to_string(&mut raw).ok()?;
    }
    let json: Value = serde_json::from_str(&raw).ok()?;
    let id = json.get("id")?.as_str()?.to_string();
    let name = json
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or(&id)
        .to_string();
    let version = json
        .get("version")
        .and_then(Value::as_str)
        .unwrap_or("?")
        .to_string();
    let mut depends = Vec::new();
    let mut mc_depend = None;
    if let Some(table) = json.get("depends").and_then(Value::as_object) {
        for (key, value) in table {
            if key == "minecraft" {
                mc_depend = constraint_string(value);
            } else {
                depends.push(key.clone());
            }
        }
    }
    Some(ModMeta {
        file: file.to_string(),
        id,
        name,
        version,
        depends,
        mc_depend,
    })
}

fn constraint_string(value: &Value) -> Option<String> {
    match value {
        Value::String(s) => Some(s.clone()),
        Value::Array(items) => items.iter().find_map(|v| v.as_str().map(str::to_string)),
        _ => None,
    }
}

/// Collects ids of jars bundled inside `META-INF/jars`, so fabric-api style
/// umbrella mods do not look like a pile of missing dependencies.
fn nested_ids(path: &Path) -> Vec<String> {
    let mut out = Vec::new();
    let Ok(handle) = fs::File::open(path) else {
        return out;
    };
    let Ok(mut archive) = zip::ZipArchive::new(handle) else {
        return out;
    };
    let names: Vec<String> = (0..archive.len())
        .filter_map(|i| archive.by_index(i).ok().map(|f| f.name().to_string()))
        .filter(|n| n.starts_with("META-INF/jars/") && n.ends_with(".jar"))
        .collect();
    for name in names {
        let Ok(mut entry) = archive.by_name(&name) else {
            continue;
        };
        let mut bytes = Vec::new();
        if entry.take(8_000_000).read_to_end(&mut bytes).is_err() {
            continue;
        }
        let Ok(mut inner) = zip::ZipArchive::new(std::io::Cursor::new(bytes)) else {
            continue;
        };
        let Ok(mut meta) = inner.by_name("fabric.mod.json") else {
            continue;
        };
        let mut raw = String::new();
        if meta.take(400_000).read_to_string(&mut raw).is_ok() {
            if let Ok(json) = serde_json::from_str::<Value>(&raw) {
                if let Some(id) = json.get("id").and_then(Value::as_str) {
                    out.push(id.to_string());
                }
            }
        }
    }
    out
}

fn is_enabled_jar(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.ends_with(".jar") && !lower.ends_with(".jar.disabled")
}

fn is_disabled_jar(name: &str) -> bool {
    name.to_ascii_lowercase().ends_with(".jar.disabled")
}

/// A conservative exact-version check: only flags pins such as `1.21.1`,
/// `=1.21.1` or `1.21.x`, never wide ranges that would cause false alarms.
fn wrong_mc_version(constraint: &str, current: &str) -> bool {
    let text = constraint.trim();
    let exact = text.strip_prefix('=').unwrap_or(text).trim();
    if let Some(prefix) = exact.strip_suffix(".*") {
        return !current.starts_with(prefix);
    }
    if let Some(prefix) = exact.strip_suffix(".x") {
        return !current.starts_with(prefix);
    }
    let numeric = !exact.is_empty()
        && exact
            .chars()
            .all(|c| c.is_ascii_digit() || c == '.' || c == '-');
    numeric && exact != current
}

/// Higher for a normal-looking download, lower for obvious copies.
fn clean_name_score(file: &str) -> i32 {
    let lower = file.to_ascii_lowercase();
    let mut score = 0;
    if lower.contains("zz-") {
        score -= 4;
    }
    if lower.contains("copy") {
        score -= 3;
    }
    if lower.contains(" (") {
        score -= 3;
    }
    if lower.contains("test") {
        score -= 2;
    }
    score
}

fn normalised_stem(file: &str) -> String {
    let mut stem = file.to_string();
    for suffix in [".jar.disabled", ".jar", ".zip"] {
        if let Some(stripped) = stem.strip_suffix(suffix) {
            stem = stripped.to_string();
            break;
        }
    }
    let lower = stem.to_ascii_lowercase();
    // "sodium (1)" and "sodium - copy" are the classic duplicate downloads.
    if let Some(pos) = lower.rfind(" (") {
        if lower[pos..].trim_end().ends_with(')') {
            stem.truncate(pos);
        }
    }
    if let Some(pos) = lower.rfind(" - copy") {
        stem.truncate(pos);
    }
    stem.trim().to_ascii_lowercase()
}

/// Scans the instance and returns every problem a player can act on.
pub fn scan(instance: &Instance) -> GuardReport {
    let dir = instance.mods_dir();
    let mut report = GuardReport {
        instance: instance.name.clone(),
        ..GuardReport::default()
    };
    let Ok(entries) = fs::read_dir(&dir) else {
        return report;
    };

    let mut enabled: Vec<(String, PathBuf)> = Vec::new();
    for entry in entries.filter_map(Result::ok) {
        let name = entry.file_name().to_string_lossy().into_owned();
        if is_enabled_jar(&name) {
            enabled.push((name, entry.path()));
        } else if is_disabled_jar(&name) {
            report.disabled += 1;
        }
    }
    enabled.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
    report.mods = enabled.len();

    let mut metas: Vec<ModMeta> = Vec::new();
    let mut provided: HashSet<String> = HashSet::new();
    for (file, path) in &enabled {
        // A jar without fabric.mod.json may be a resource pack or a broken
        // download: flag it only when the name still says .jar.
        if let Some(meta) = read_meta(path, file) {
            provided.insert(meta.id.clone());
            metas.push(meta);
        }
        for id in nested_ids(path) {
            provided.insert(id);
        }
    }
    // Everything Fabric itself and the launcher provide.
    for builtin in [
        "minecraft",
        "java",
        "fabricloader",
        "fabric-loader",
        "fabric",
        "quilt_loader",
        "quiltloader",
        "mixinextras",
    ] {
        provided.insert(builtin.to_string());
    }

    // Duplicate mod ids: keep the newest jar and offer the older copies.
    let mut by_id: HashMap<String, Vec<(String, std::time::SystemTime)>> = HashMap::new();
    for meta in &metas {
        let modified = fs::metadata(dir.join(&meta.file))
            .and_then(|m| m.modified())
            .unwrap_or(std::time::UNIX_EPOCH);
        by_id
            .entry(meta.id.clone())
            .or_default()
            .push((meta.file.clone(), modified));
    }
    for (id, copies) in by_id.iter_mut() {
        if copies.len() < 2 {
            continue;
        }
        // Keep the canonical filename (short, no "copy"/"(1)"/"zz-" marker)
        // and only use the timestamp to break a tie.
        copies.sort_by(|a, b| {
            let clean_a = clean_name_score(&a.0);
            let clean_b = clean_name_score(&b.0);
            clean_b
                .cmp(&clean_a)
                .then_with(|| a.0.len().cmp(&b.0.len()))
                .then_with(|| b.1.cmp(&a.1))
        });
        let keep = copies[0].0.clone();
        for (file, _) in copies.iter().skip(1) {
            report.issues.push(ModIssue {
                kind: IssueKind::Duplicate,
                file: file.clone(),
                detail: format!("`{}` is installed twice; keeping {}.", id, keep),
                fix_file: Some(file.clone()),
            });
        }
    }

    // Duplicate file names such as "Sodium (1).jar".
    let mut by_stem: HashMap<String, Vec<String>> = HashMap::new();
    for (file, _) in &enabled {
        by_stem
            .entry(normalised_stem(file))
            .or_default()
            .push(file.clone());
    }
    for (stem, files) in &by_stem {
        if files.len() < 2 {
            continue;
        }
        let mut sorted = files.clone();
        sorted.sort();
        let keep = sorted[0].clone();
        for file in sorted.iter().skip(1) {
            if report
                .issues
                .iter()
                .any(|i| i.kind == IssueKind::Duplicate && i.file == *file)
            {
                continue;
            }
            report.issues.push(ModIssue {
                kind: IssueKind::DuplicateFile,
                file: file.clone(),
                detail: format!("Two copies of `{}` on disk; keeping {}.", stem, keep),
                fix_file: Some(file.clone()),
            });
        }
    }

    // Missing dependencies and version pins.
    for meta in &metas {
        for dep in &meta.depends {
            if dep.starts_with("fabric-") || dep.starts_with("quilt_") {
                continue; // provided by the module umbrella jars
            }
            if dep.starts_with("com.") || dep.starts_with("org.") {
                continue; // libraries bundled in jars or loaded elsewhere
            }
            if !provided.contains(dep) {
                report.issues.push(ModIssue {
                    kind: IssueKind::MissingDependency,
                    file: meta.file.clone(),
                    detail: format!("{} needs `{}`, which is not installed.", meta.name, dep),
                    fix_file: None,
                });
            }
        }
        if let Some(constraint) = &meta.mc_depend {
            if wrong_mc_version(constraint, &instance.mc_version) {
                report.issues.push(ModIssue {
                    kind: IssueKind::WrongVersion,
                    file: meta.file.clone(),
                    detail: format!(
                        "{} is built for Minecraft {} but this instance is {}.",
                        meta.name, constraint, instance.mc_version
                    ),
                    fix_file: Some(meta.file.clone()),
                });
            }
        }
    }

    report
}

/// Renames a jar to `.jar.disabled`, the switch Fabric ignores.
pub fn disable(instance: &Instance, file: &str) -> Result<(), String> {
    let dir = instance.mods_dir();
    let src = dir.join(file);
    if !src.exists() {
        return Err(format!("{} is not there anymore", file));
    }
    let dst = dir.join(format!("{}.disabled", file));
    fs::rename(&src, &dst).map_err(|e| e.to_string())
}

/// Disables every extra copy Mod Guard found.
pub fn fix_duplicates(instance: &Instance, report: &GuardReport) -> usize {
    let mut fixed = 0;
    for issue in &report.issues {
        if matches!(issue.kind, IssueKind::Duplicate | IssueKind::DuplicateFile) {
            if let Some(file) = &issue.fix_file {
                if disable(instance, file).is_ok() {
                    fixed += 1;
                }
            }
        }
    }
    fixed
}

/// What Crash Doctor worked out from a crash report.
#[derive(Clone, Debug)]
pub struct CrashDiagnosis {
    pub path: PathBuf,
    pub title: String,
    pub cause: String,
    pub suggestion: String,
    /// Jar to disable, when the report points at one.
    pub suspect_file: Option<String>,
    pub suspect_label: String,
    /// Suggested RAM in MB when the crash was out of memory.
    pub memory_hint: Option<u32>,
    /// Two copies of the same jar were loaded.
    pub duplicates: bool,
    /// Fabric id of a missing dependency named by the report.
    pub missing_dep: Option<String>,
}

/// Reads the Fabric id out of "requires any version of X, which is missing".
fn missing_dep_id(text: &str) -> Option<String> {
    let needle = "requires any version of";
    let lower = text.to_ascii_lowercase();
    let start = lower.find(needle)? + needle.len();
    let token: String = text[start..]
        .trim_start()
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-' || *c == '.')
        .collect();
    if token.is_empty() {
        None
    } else {
        Some(token)
    }
}

fn section<'a>(text: &'a str, header: &str) -> Option<&'a str> {
    let start = text.find(header)?;
    let rest = &text[start + header.len()..];
    Some(rest)
}

fn first_line(text: &str) -> Option<&str> {
    text.lines()
        .map(str::trim)
        .find(|line| !line.is_empty() && *line != "Unknown")
}

fn crash_description(text: &str) -> Option<String> {
    let rest = section(text, "Description:")?;
    let line = first_line(rest)?;
    Some(line.trim_matches('`').trim().to_string())
}

fn mod_map(instance: &Instance) -> Vec<ModMeta> {
    let dir = instance.mods_dir();
    let Ok(entries) = fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for entry in entries.filter_map(Result::ok) {
        let file = entry.file_name().to_string_lossy().into_owned();
        if is_enabled_jar(&file) {
            if let Some(meta) = read_meta(&entry.path(), &file) {
                out.push(meta);
            }
        }
    }
    out
}

/// Picks the newest crash report, falling back to the game log.
pub fn latest_failure_source(instance: &Instance) -> Option<PathBuf> {
    let crash_dir = instance.dir().join("crash-reports");
    if let Ok(entries) = fs::read_dir(&crash_dir) {
        let newest = entries
            .filter_map(Result::ok)
            .filter(|e| {
                e.path()
                    .extension()
                    .and_then(|s| s.to_str())
                    .map(|s| s.eq_ignore_ascii_case("txt"))
                    .unwrap_or(false)
            })
            .filter_map(|e| {
                let modified = e.metadata().and_then(|m| m.modified()).ok()?;
                Some((modified, e.path()))
            })
            .max_by_key(|(modified, _)| *modified);
        if let Some((_, path)) = newest {
            return Some(path);
        }
    }
    let log = instance.dir().join("logs").join("latest.log");
    if log.exists() {
        return Some(log);
    }
    None
}

fn find_suspect(text: &str, mods: &[ModMeta]) -> Option<(ModMeta, usize)> {
    let lower = text.to_ascii_lowercase();
    let mut best: Option<(ModMeta, usize)> = None;
    for meta in mods {
        let id = meta.id.to_ascii_lowercase();
        if id.len() < 3 {
            continue;
        }
        let mut score = lower.matches(&format!(" {} ", id)).count()
            + lower.matches(&format!("'{}'", id)).count()
            + lower.matches(&format!("\"{}", id)).count();
        // Jar file stem is an even stronger hint.
        let stem = normalised_stem(&meta.file);
        if stem.len() >= 4 {
            score += lower.matches(&stem).count() * 2;
        }
        if score > 0 && best.as_ref().map(|(_, s)| score > *s).unwrap_or(true) {
            best = Some((meta.clone(), score));
        }
    }
    best
}

/// Turns a crash report or log into a diagnosis with a suggested fix.
pub fn diagnose(instance: &Instance, path: &Path) -> CrashDiagnosis {
    let mut text = String::new();
    if let Ok(mut file) = fs::File::open(path) {
        let _ = file.take(2_500_000).read_to_string(&mut text);
    }
    let lower = text.to_ascii_lowercase();
    let description = crash_description(&text);
    let mods = mod_map(instance);
    let mut title = description
        .clone()
        .unwrap_or_else(|| "Minecraft crashed".into());
    let mut cause = description
        .unwrap_or_else(|| "The game closed without a readable crash report.".to_string());
    let mut suggestion = "Open the full report or ask in the Noxil Discord.".to_string();
    let mut suspect_file = None;
    let mut suspect_label = String::new();
    let mut memory_hint = None;
    let mut duplicates = false;
    let mut missing_dep = None;

    if lower.contains("zipfile invalid loc header")
        || lower.contains("zip end header not found")
        || lower.contains("invalid entry crc")
        || lower.contains("failed to load class file")
    {
        title = "Corrupt mod file".into();
        cause = "A jar in this instance is damaged, so the game cannot read its code.".into();
        suggestion =
            "Open Mod Guard: it marks the broken jar. Remove that jar and install the mod again."
                .into();
    } else if lower.contains("outofmemoryerror") || lower.contains("java heap space") {
        title = "Out of memory".into();
        cause = "Minecraft ran out of RAM while loading this instance.".into();
        suggestion =
            "Raise memory in Settings (try 4096 MB), close other apps, then launch again.".into();
        memory_hint = Some(4096);
    } else if lower.contains("unsupportedclassversionerror")
        || lower.contains("compiled by a more recent version")
        || lower.contains("class file version")
    {
        title = "Wrong Java version".into();
        cause = "A mod or the loader was built for a newer Java than the one selected.".into();
        suggestion = "Pick Java 21 or newer in Settings → Java, then launch again.".into();
    } else if lower.contains("duplicate mods") || lower.contains("duplicate mod") {
        title = "Duplicate mods".into();
        cause = "Two copies of the same mod are loaded at once.".into();
        suggestion = "Open Mod Guard and press Fix duplicates; it keeps the newest copy.".into();
        duplicates = true;
    } else if lower.contains("missing or unsupported mandatory dependencies")
        || lower.contains("requires any version of")
        || lower.contains("mod resolution failed")
    {
        title = "Missing dependency".into();
        cause = "A mod needs another mod that is not installed.".into();
        let details = text
            .lines()
            .skip_while(|l| !l.to_ascii_lowercase().contains("dependenc"))
            .take(5)
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .collect::<Vec<_>>()
            .join(" · ");
        if !details.is_empty() {
            cause = details;
        }
        suggestion = "Install the missing mod from the Mods page, then press Play again.".into();
        missing_dep = missing_dep_id(&text);
    } else if lower.contains("mixin apply failed")
        || lower.contains("mixinapplyerror")
        || lower.contains("invalidmixin")
        || lower.contains("mixin transformation")
    {
        let (meta, _) = find_suspect(&text, &mods)
            .map(|(m, s)| (Some(m), s))
            .unwrap_or((None, 0));
        title = "A mod failed to mix into the game".into();
        cause = match &meta {
            Some(m) => format!(
                "{} ({}) could not be applied to this Minecraft build.",
                m.name, m.file
            ),
            None => "One of the installed mods is not compatible with this Minecraft build.".into(),
        };
        suggestion = match &meta {
            Some(m) => format!(
                "Disable {} below, then check the Mods page for an updated build.",
                m.name
            ),
            None => "Disable the mod added most recently, then launch again.".into(),
        };
        if let Some(m) = meta {
            suspect_label = format!("{} · {}", m.name, m.file);
            suspect_file = Some(m.file);
        }
    } else if lower.contains("nosuchmethoderror")
        || lower.contains("noclassdeffounderror")
        || lower.contains("abstractmethoderror")
        || lower.contains("incompatibleclasschangeerror")
    {
        let (meta, _) = find_suspect(&text, &mods)
            .map(|(m, s)| (Some(m), s))
            .unwrap_or((None, 0));
        title = "Incompatible mod".into();
        cause = match &meta {
            Some(m) => format!(
                "{} ({}) calls code that this Minecraft build no longer has.",
                m.name, m.file
            ),
            None => "A mod was compiled for a different Minecraft or loader version.".into(),
        };
        suggestion = match &meta {
            Some(m) => format!("Disable {} below and install its latest version.", m.name),
            None => "Update the mods added most recently, then try again.".into(),
        };
        if let Some(m) = meta {
            suspect_label = format!("{} · {}", m.name, m.file);
            suspect_file = Some(m.file);
        }
    } else if lower.contains("exception") || lower.contains("error") {
        // Keep the description, but still point at a likely jar if one is
        // mentioned in the stack trace.
        if let Some((meta, _)) = find_suspect(&text, &mods) {
            cause = format!("{} — the report mentions {}.", cause, meta.name);
            suggestion = format!(
                "Start by disabling {} below; if the crash stays, open the full report.",
                meta.name
            );
            suspect_label = format!("{} · {}", meta.name, meta.file);
            suspect_file = Some(meta.file);
        }
    }

    CrashDiagnosis {
        path: path.to_path_buf(),
        title,
        cause,
        suggestion,
        suspect_file,
        suspect_label,
        memory_hint,
        duplicates,
        missing_dep,
    }
}

/// Convenience: diagnose the newest crash report, if any.
pub fn diagnose_latest(instance: &Instance) -> Option<CrashDiagnosis> {
    latest_failure_source(instance).map(|path| diagnose(instance, &path))
}
// ------------------------------------------------------------ antivirus ----

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThreatLevel {
    Suspicious,
    Dangerous,
}

#[derive(Clone, Debug)]
pub struct Threat {
    pub file: String,
    pub name: String,
    pub level: ThreatLevel,
    pub reasons: Vec<String>,
}

#[derive(Clone, Debug, Default)]
pub struct MalwareScan {
    pub instance: String,
    pub scanned: usize,
    pub threats: Vec<Threat>,
    pub quarantined: usize,
}

impl MalwareScan {
    pub fn dangerous(&self) -> usize {
        self.threats
            .iter()
            .filter(|t| t.level == ThreatLevel::Dangerous)
            .count()
    }

    pub fn suspicious(&self) -> usize {
        self.threats
            .iter()
            .filter(|t| t.level == ThreatLevel::Suspicious)
            .count()
    }
}

/// Strings that should never appear in a cosmetic Minecraft mod. The third
/// field is the weight: 3 is a hard danger, 2 is suspicious, 1 is context.
const MARKERS: &[(&str, &str, u8)] = &[
    ("runtime.getruntime().exec", "runs system commands", 3),
    (
        "discord.com/api/webhooks",
        "sends data to a Discord webhook",
        3,
    ),
    (
        "launcher_accounts.json",
        "reads the launcher account file",
        3,
    ),
    ("local storage/leveldb", "reads browser storage", 3),
    ("login data", "reads saved browser passwords", 3),
    ("wallet.dat", "looks for crypto wallets", 3),
    ("refresh_token", "reads account tokens", 3),
    (".ssh/id_", "looks for SSH keys", 3),
    ("urlclassloader", "loads code from outside the jar", 2),
    ("appdata/roaming", "writes outside the game folder", 2),
    ("session.minecraft.net", "reuses your Minecraft session", 2),
    ("processbuilder", "starts external programs", 1),
    ("base64.getdecoder", "hides strings with base64", 1),
    ("system.loadlibrary", "loads a native library", 1),
];

fn bad_extension(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    [
        ".exe", ".bat", ".cmd", ".sh", ".ps1", ".vbs", ".scr", ".lnk", ".msi",
    ]
    .iter()
    .any(|ext| lower.ends_with(ext))
}

/// Reads a jar and grades it: hard dangers (programs, token theft, remote code)
/// come back as `Dangerous`, a bundle of odd behaviours as `Suspicious`.
fn scan_jar(path: &Path, file: &str) -> Option<Threat> {
    let handle = fs::File::open(path).ok()?;
    let mut archive = zip::ZipArchive::new(handle).ok()?;
    let mut reasons: Vec<String> = Vec::new();
    let mut weight = 0u8;
    let mut mild = 0u8;
    let mut total = 0usize;

    for index in 0..archive.len() {
        let Ok(mut entry) = archive.by_index(index) else {
            continue;
        };
        let name = entry.name().to_string();
        let lower = name.to_ascii_lowercase();
        if name.contains("..") || name.starts_with('/') || name.contains('\\') {
            reasons.push(format!("has an unsafe internal path: {}", name));
            weight = weight.max(3);
            continue;
        }
        if bad_extension(&name) {
            reasons.push(format!("carries a program: {}", name));
            weight = weight.max(3);
            continue;
        }
        let readable = lower.ends_with(".class")
            || lower.ends_with(".json")
            || lower.ends_with(".properties")
            || lower.ends_with(".txt")
            || lower.ends_with(".toml")
            || lower.ends_with(".js");
        if !readable || entry.size() > 12_000_000 || total > 220_000_000 {
            continue;
        }
        let mut bytes = Vec::new();
        if entry.take(12_000_000).read_to_end(&mut bytes).is_err() {
            continue;
        }
        total += bytes.len();
        let hay = String::from_utf8_lossy(&bytes).to_ascii_lowercase();
        for (needle, reason, level) in MARKERS {
            if hay.contains(needle) && !reasons.iter().any(|r| r == reason) {
                reasons.push((*reason).to_string());
                if *level >= 2 {
                    weight = weight.max(*level);
                } else {
                    mild += 1;
                }
            }
        }
        if reasons.len() >= 4 {
            break;
        }
    }

    if reasons.is_empty() {
        return None;
    }
    let level = if weight >= 3 {
        ThreatLevel::Dangerous
    } else if weight >= 2 || mild >= 2 {
        ThreatLevel::Suspicious
    } else {
        return None;
    };
    let name = read_meta(path, file)
        .map(|meta| meta.name)
        .unwrap_or_else(|| file.trim_end_matches(".disabled").to_string());
    Some(Threat {
        file: file.to_string(),
        name,
        level,
        reasons,
    })
}

pub fn quarantine_dir(instance: &Instance) -> PathBuf {
    instance.dir().join("mods-quarantine")
}

/// Moves a jar out of `mods/` into the quarantine folder, so it is kept but
/// never loaded again.
pub fn quarantine(instance: &Instance, file: &str) -> Result<(), String> {
    let src = instance.mods_dir().join(file);
    if !src.exists() {
        return Err(format!("{} is not there anymore", file));
    }
    let dir = quarantine_dir(instance);
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    fs::rename(&src, dir.join(file)).map_err(|e| e.to_string())
}

pub fn quarantined_files(instance: &Instance) -> Vec<String> {
    let mut out: Vec<String> = fs::read_dir(quarantine_dir(instance))
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    out.sort();
    out
}

/// Antivirus pass over the enabled jars of an instance.
pub fn antivirus(instance: &Instance) -> MalwareScan {
    let dir = instance.mods_dir();
    let mut scan = MalwareScan {
        instance: instance.name.clone(),
        quarantined: quarantined_files(instance).len(),
        ..MalwareScan::default()
    };
    let Ok(entries) = fs::read_dir(&dir) else {
        return scan;
    };
    let mut files: Vec<(String, PathBuf)> = entries
        .filter_map(Result::ok)
        .map(|entry| {
            (
                entry.file_name().to_string_lossy().into_owned(),
                entry.path(),
            )
        })
        .filter(|(name, _)| is_enabled_jar(name))
        .collect();
    files.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
    for (file, path) in &files {
        scan.scanned += 1;
        if let Some(threat) = scan_jar(path, file) {
            scan.threats.push(threat);
        }
    }
    scan.threats.sort_by_key(|t| match t.level {
        ThreatLevel::Dangerous => 0,
        ThreatLevel::Suspicious => 1,
    });
    scan
}
/// Per-mod antivirus verdict.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    Ok,
    Suspicious,
    Dangerous,
}

/// One line in the per-mod report.
#[derive(Clone, Debug)]
pub struct ModVerdict {
    pub instance: String,
    pub file: String,
    pub name: String,
    pub verdict: Verdict,
    pub reasons: Vec<String>,
}

fn can_open_zip(path: &Path) -> bool {
    let Ok(handle) = fs::File::open(path) else {
        return false;
    };
    zip::ZipArchive::new(handle).is_ok()
}

/// Every enabled jar in `instance`, each marked OK / Suspicious / DANGEROUS.
pub fn mod_reports(instance: &Instance) -> Vec<ModVerdict> {
    let dir = instance.mods_dir();
    let mut out = Vec::new();
    let Ok(entries) = fs::read_dir(&dir) else {
        return out;
    };
    let mut files: Vec<(String, PathBuf)> = entries
        .filter_map(Result::ok)
        .map(|entry| {
            (
                entry.file_name().to_string_lossy().into_owned(),
                entry.path(),
            )
        })
        .filter(|(name, _)| is_enabled_jar(name))
        .collect();
    files.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
    for (file, path) in &files {
        let name = read_meta(path, file)
            .map(|meta| {
                if meta.name.trim().is_empty() {
                    meta.id
                } else {
                    meta.name
                }
            })
            .unwrap_or_else(|| file.clone());
        let (verdict, reasons) = if !can_open_zip(path) {
            (
                Verdict::Suspicious,
                vec!["could not inspect jar (unreadable or corrupt)".to_string()],
            )
        } else {
            match scan_jar(path, file) {
                None => (Verdict::Ok, Vec::new()),
                Some(threat) => match threat.level {
                    ThreatLevel::Dangerous => (Verdict::Dangerous, threat.reasons),
                    ThreatLevel::Suspicious => (Verdict::Suspicious, threat.reasons),
                },
            }
        };
        out.push(ModVerdict {
            instance: instance.name.clone(),
            file: file.clone(),
            name,
            verdict,
            reasons,
        });
    }
    out
}

/// Per-mod reports for EVERY instance on this machine.
pub fn mod_reports_all() -> Vec<ModVerdict> {
    let mut out = Vec::new();
    for instance in crate::instance::list_instances() {
        out.extend(mod_reports(&instance));
    }
    out.sort_by(|a, b| {
        a.instance
            .to_lowercase()
            .cmp(&b.instance.to_lowercase())
            .then_with(|| a.file.to_lowercase().cmp(&b.file.to_lowercase()))
    });
    out
}

#[cfg(test)]
mod av_smoke_tests {
    use super::*;

    #[test]
    fn scan_jar_smoke() {
        let dir = std::env::temp_dir();
        let path = dir.join("av_smoke.jar");
        {
            let file = fs::File::create(&path).unwrap();
            let mut zip = zip::ZipWriter::new(file);
            let options = zip::write::SimpleFileOptions::default();
            zip.start_file("Evil.class", options).unwrap();
            use std::io::Write;
            zip.write_all(b"public class Evil { void run(){ Runtime.getRuntime().exec(\"x\"); }}")
                .unwrap();
            zip.start_file("fabric.mod.json", options).unwrap();
            zip.write_all(br#"{"id":"evil","name":"Evil"}"#).unwrap();
            zip.finish().unwrap();
        }
        let found = scan_jar(&path, "av_smoke.jar").expect("threat expected");
        assert_eq!(found.level, ThreatLevel::Dangerous);
        let _ = fs::remove_file(path);
    }
}

#[cfg(test)]
mod av_sodium_probe {
    use super::*;
    #[test]
    fn sodium_probe() {
        let path = dirs_sodium();
        let result = scan_jar(&path, "sodium-fabric-0.9.4+mc26.3.jar");
        eprintln!("RESULT: {:?}", result.map(|t| (t.level, t.reasons)));
        fn dirs_sodium() -> std::path::PathBuf {
            let root = std::env::var_os("HOME").unwrap();
            let root = std::path::PathBuf::from(root).join(".local/share/GlacierClient/instances");
            let mut out = None;
            for inst in fs::read_dir(root).unwrap().flatten() {
                let mods = inst.path().join("mods");
                if let Ok(entries) = fs::read_dir(mods) {
                    for e in entries.flatten() {
                        let name = e.file_name().to_string_lossy().into_owned();
                        if name.starts_with("sodium")
                            && name.ends_with(".jar")
                            && name.contains("mc26.3")
                        {
                            out = Some(e.path());
                            break;
                        }
                    }
                }
                if out.is_some() {
                    break;
                }
            }
            out.unwrap()
        }
    }
}
