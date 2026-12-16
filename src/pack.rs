//! Shareable "server packs": a small zip with the server address, the
//! Minecraft version/loader and the client mods. A friend imports the pack
//! (link or file) and the launcher creates a ready instance and joins.

use crate::instance::{self, Instance};
use crate::paths;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

const FORMAT: &str = "noxilpack/1";

const CODE_PREFIX: &str = "NOXIL-PACK/1:";

fn b64_encode(bytes: &[u8]) -> String {
    const TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = *chunk.get(1).unwrap_or(&0) as u32;
        let b2 = *chunk.get(2).unwrap_or(&0) as u32;
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[(n >> 18) as usize & 63] as char);
        out.push(TABLE[(n >> 12) as usize & 63] as char);
        if chunk.len() > 1 {
            out.push(TABLE[(n >> 6) as usize & 63] as char);
        }
        if chunk.len() > 2 {
            out.push(TABLE[n as usize & 63] as char);
        }
    }
    out
}

fn b64_decode(text: &str) -> Option<Vec<u8>> {
    fn value(c: u8) -> Option<u32> {
        Some(match c {
            b'A'..=b'Z' => (c - b'A') as u32,
            b'a'..=b'z' => (c - b'a') as u32 + 26,
            b'0'..=b'9' => (c - b'0') as u32 + 52,
            b'-' | b'+' => 62,
            b'_' | b'/' => 63,
            _ => return None,
        })
    }
    let bytes: Vec<u8> = text.bytes().filter(|c| !c.is_ascii_whitespace()).collect();
    let mut out = Vec::new();
    for chunk in bytes.chunks(4) {
        if chunk.len() < 2 {
            return None;
        }
        let mut n = 0u32;
        for (index, byte) in chunk.iter().enumerate() {
            n |= value(*byte)? << (18 - index * 6);
        }
        out.push((n >> 16) as u8);
        if chunk.len() > 2 {
            out.push((n >> 8) as u8);
        }
        if chunk.len() > 3 {
            out.push(n as u8);
        }
    }
    Some(out)
}

/// A ready-to-paste invite: the whole pack travels inside the message, so
/// there is nothing to upload and no link to expire.
pub fn encode_code(meta: &PackMeta) -> String {
    let json = serde_json::to_vec(meta).unwrap_or_default();
    format!("{}{}", CODE_PREFIX, b64_encode(&json))
}

pub fn decode_code(text: &str) -> Option<PackMeta> {
    let start = text.find(CODE_PREFIX)? + CODE_PREFIX.len();
    let tail: String = text[start..]
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_' || *c == '=')
        .collect();
    let bytes = b64_decode(&tail)?;
    let mut meta: PackMeta = serde_json::from_slice(&bytes).ok()?;
    if meta.mc_version.trim().is_empty() {
        return None;
    }
    if meta.name.trim().is_empty() {
        meta.name = "Server pack".into();
    }
    Some(meta)
}

fn clean_file(name: &str) -> Option<String> {
    let base = name.rsplit(['/', '\\']).next()?.trim();
    if base.is_empty() || base == "." || base == ".." {
        return None;
    }
    let lower = base.to_ascii_lowercase();
    if !(lower.ends_with(".jar") || lower.ends_with(".zip") || lower.ends_with(".mcpack")) {
        return None;
    }
    Some(base.to_string())
}

/// Creates the instance for a decoded invite and downloads every client
/// file listed in it. Server-only plugins are skipped on purpose.
pub fn import_code<F: Fn(String)>(meta: &PackMeta, log: F) -> Result<(Instance, String), String> {
    let inst = instance::create_instance(&meta.name, &meta.mc_version, "");
    let mods = inst.mods_dir();
    fs::create_dir_all(&mods).map_err(|e| format!("mods folder: {}", e))?;
    let packs = inst.dir().join("resourcepacks");
    let mut installed = 0usize;
    for file in &meta.files {
        if file.url.trim().is_empty() {
            continue;
        }
        let Some(name) = clean_file(&file.name) else {
            continue;
        };
        let target_dir = match file.kind.as_str() {
            "resourcepacks" => {
                fs::create_dir_all(&packs).ok();
                packs.clone()
            }
            "mods" => mods.clone(),
            // Plugins live on the server, not in the friend's client.
            _ => continue,
        };
        log(format!("Downloading {}…", name));
        let target = target_dir.join(&name);
        match crate::http::download(file.url.trim(), &target, |_, _| {}) {
            Ok(()) => installed += 1,
            Err(error) => log(format!("{} failed: {}", name, error)),
        }
    }
    log(format!("{} client files installed", installed));
    let address = meta.address.trim().to_string();
    Ok((inst, address))
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct PackMeta {
    pub format: String,
    pub name: String,
    pub mc_version: String,
    pub loader: String,
    pub address: String,
    /// Mod file names, for display before extracting.
    pub mods: Vec<String>,
    /// Files the friend's launcher downloads for a code invite.
    pub files: Vec<PackFile>,
}

/// One client file inside a code invite.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct PackFile {
    pub name: String,
    pub url: String,
    /// "mods", "resourcepacks" or "plugins".
    pub kind: String,
}

impl Default for PackMeta {
    fn default() -> Self {
        Self {
            format: FORMAT.into(),
            name: "Server pack".into(),
            mc_version: "26.3".into(),
            loader: "fabric".into(),
            address: String::new(),
            mods: Vec::new(),
            files: Vec::new(),
        }
    }
}

fn stamp() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn safe_name(raw: &str) -> String {
    let mut out = String::new();
    for c in raw.trim().chars() {
        if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | ' ') {
            out.push(c);
        }
    }
    let out = out.trim().replace(' ', "-");
    if out.is_empty() {
        "noxil-pack".to_string()
    } else {
        out
    }
}

/// Builds `<data>/packs/<instance>-<stamp>.zip` with `pack.json` and the
/// instance's client mods.
pub fn export(inst: &Instance, address: &str) -> Result<PathBuf, String> {
    let dir = paths::data_dir().join("packs");
    fs::create_dir_all(&dir).map_err(|e| format!("packs folder: {}", e))?;
    let file = dir.join(format!("{}-{}.zip", safe_name(&inst.name), stamp()));

    let mut zip =
        zip::ZipWriter::new(fs::File::create(&file).map_err(|e| format!("create pack: {}", e))?);
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);

    let mut mods = Vec::new();
    if let Ok(entries) = fs::read_dir(inst.mods_dir()) {
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let is_mod = path
                .extension()
                .and_then(|s| s.to_str())
                .map(|s| s.eq_ignore_ascii_case("jar") || s.eq_ignore_ascii_case("zip"))
                .unwrap_or(false);
            if is_mod {
                if let Some(name) = path.file_name().map(|n| n.to_string_lossy().into_owned()) {
                    mods.push(name);
                }
            }
        }
    }
    mods.sort();

    let meta = PackMeta {
        format: FORMAT.into(),
        name: inst.name.clone(),
        mc_version: inst.mc_version.clone(),
        loader: inst.loader.clone(),
        address: address.trim().to_string(),
        mods: mods.clone(),
        files: Vec::new(),
    };
    zip.start_file("pack.json", options)
        .map_err(|e| format!("pack.json: {}", e))?;
    zip.write_all(
        serde_json::to_string_pretty(&meta)
            .map_err(|e| format!("pack json: {}", e))?
            .as_bytes(),
    )
    .map_err(|e| format!("pack.json: {}", e))?;

    for name in &mods {
        let path = inst.mods_dir().join(name);
        let Ok(mut input) = fs::File::open(&path) else {
            continue;
        };
        zip.start_file(format!("mods/{}", name), options)
            .map_err(|e| format!("pack {}: {}", name, e))?;
        std::io::copy(&mut input, &mut zip).map_err(|e| format!("pack {}: {}", name, e))?;
    }

    zip.finish().map_err(|e| format!("finish pack: {}", e))?;
    Ok(file)
}

/// Reads a pack from a local zip, creates a fresh instance and extracts the
/// mods into it. Returns the new instance and the address to join.
pub fn import(source: &Path, address_hint: &str) -> Result<(Instance, String), String> {
    let handle = fs::File::open(source).map_err(|e| format!("open pack: {}", e))?;
    let mut archive =
        zip::ZipArchive::new(handle).map_err(|e| format!("not a Noxil pack: {}", e))?;

    let mut meta = PackMeta::default();
    let mut mrpack_index: Option<String> = None;
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index).map_err(|e| e.to_string())?;
        let name = entry.name().replace('\\', "/");
        if name.eq_ignore_ascii_case("pack.json") {
            let mut text = String::new();
            entry
                .read_to_string(&mut text)
                .map_err(|e| format!("read pack.json: {}", e))?;
            meta = serde_json::from_str(&text).map_err(|e| format!("pack.json: {}", e))?;
            break;
        }
        if name.eq_ignore_ascii_case("modrinth.index.json") {
            let mut text = String::new();
            entry
                .read_to_string(&mut text)
                .map_err(|e| format!("read modrinth.index.json: {}", e))?;
            mrpack_index = Some(text);
            break;
        }
    }
    if let Some(text) = mrpack_index {
        return import_mrpack(&mut archive, &text, address_hint);
    }
    if meta.mc_version.trim().is_empty() {
        return Err("pack.json has no Minecraft version".into());
    }

    let inst = instance::create_instance(&meta.name, &meta.mc_version, "");
    fs::create_dir_all(inst.mods_dir()).map_err(|e| format!("mods folder: {}", e))?;

    let mut extracted = 0usize;
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index).map_err(|e| e.to_string())?;
        let name = entry.name().to_string();
        let Some(file_name) = name.strip_prefix("mods/") else {
            continue;
        };
        // Only plain file names: no nested paths, no traversal.
        if file_name.is_empty()
            || file_name.contains('/')
            || file_name.contains('\\')
            || file_name == ".."
        {
            continue;
        }
        let lower = file_name.to_ascii_lowercase();
        if !(lower.ends_with(".jar") || lower.ends_with(".zip")) {
            continue;
        }
        let mut bytes = Vec::new();
        entry
            .read_to_end(&mut bytes)
            .map_err(|e| format!("read {}: {}", file_name, e))?;
        if bytes.is_empty() {
            continue;
        }
        paths::write(&inst.mods_dir().join(file_name), &bytes)
            .map_err(|e| format!("write {}: {}", file_name, e))?;
        extracted += 1;
    }
    let _ = extracted;

    let address = if !meta.address.trim().is_empty() {
        meta.address.trim().to_string()
    } else {
        address_hint.trim().to_string()
    };
    Ok((inst, address))
}

/// Imports a Modrinth `.mrpack`: creates the instance, downloads the listed
/// client files (mods, resource packs, shaders) and extracts `overrides/`.
fn import_mrpack(
    archive: &mut zip::ZipArchive<fs::File>,
    text: &str,
    address_hint: &str,
) -> Result<(Instance, String), String> {
    let json: serde_json::Value =
        serde_json::from_str(text).map_err(|e| format!("modrinth.index.json: {}", e))?;
    let mc_version = json["dependencies"]["minecraft"]
        .as_str()
        .unwrap_or("")
        .trim()
        .to_string();
    if mc_version.is_empty() {
        return Err("The modpack has no Minecraft version".into());
    }
    let name = json["name"]
        .as_str()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .unwrap_or("Modrinth pack");
    let inst = instance::create_instance(name, &mc_version, "");
    let root = inst.dir();
    fs::create_dir_all(&root).map_err(|e| format!("instance folder: {}", e))?;
    let mut files_done = 0usize;
    let mut last_err: Option<String> = None;
    if let Some(files) = json["files"].as_array() {
        for file in files {
            if file["env"]["client"].as_str() == Some("unsupported") {
                continue;
            }
            let Some(rel) = file["path"].as_str() else {
                continue;
            };
            let rel = rel.replace('\\', "/");
            if rel.starts_with('/')
                || rel.split('/').any(|seg| seg.is_empty() || seg == ".." || seg == ".")
            {
                continue;
            }
            let Some(url) = file["downloads"]
                .as_array()
                .and_then(|list| list.iter().filter_map(|u| u.as_str()).next())
            else {
                continue;
            };
            let dest = root.join(&rel);
            if let Some(parent) = dest.parent() {
                let _ = fs::create_dir_all(parent);
            }
            match crate::http::download(url, &dest, |_, _| {}) {
                Ok(_) => files_done += 1,
                Err(e) => last_err = Some(format!("{}: {}", rel, e)),
            }
        }
    }
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index).map_err(|e| e.to_string())?;
        let raw = entry.name().replace('\\', "/");
        let Some(rel) = raw
            .strip_prefix("overrides/")
            .or_else(|| raw.strip_prefix("client-overrides/"))
        else {
            continue;
        };
        if rel.is_empty()
            || rel.ends_with('/')
            || rel.starts_with('/')
            || rel.split('/').any(|seg| seg.is_empty() || seg == ".." || seg == ".")
        {
            continue;
        }
        let dest = root.join(rel);
        if let Some(parent) = dest.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let mut bytes = Vec::new();
        entry.read_to_end(&mut bytes).map_err(|e| e.to_string())?;
        let _ = paths::write(&dest, &bytes);
    }
    if files_done == 0 {
        if let Some(err) = last_err {
            return Err(err);
        }
    }
    Ok((inst, address_hint.trim().to_string()))
}

/// Pulls the pack URL and the server address out of a full invite message,
/// so a friend can paste the whole text instead of a bare link.
pub fn parse_invite(text: &str) -> (String, String) {
    let mut pack = String::new();
    let mut address = String::new();
    for line in text.lines() {
        let trimmed = line.trim();
        let lower = trimmed.to_ascii_lowercase();
        if let Some(rest) = lower.strip_prefix("pack:") {
            let value = trimmed[trimmed.len() - rest.len()..].trim();
            if !value.is_empty() && !value.eq_ignore_ascii_case("none") {
                pack = value.to_string();
            }
        } else if let Some(rest) = lower.strip_prefix("ip:") {
            let value = trimmed[trimmed.len() - rest.len()..].trim();
            if !value.is_empty() {
                address = value.to_string();
            }
        }
    }
    // A bare URL (or bare address) also works.
    if pack.is_empty() && (text.starts_with("http://") || text.starts_with("https://")) {
        pack = text.trim().to_string();
    }
    if address.is_empty() && !pack.is_empty() {
        // Nothing to do: the pack.json may carry it.
    }
    (pack, address)
}
