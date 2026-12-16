//! Local Minecraft server managed by the launcher.
//!
//! The launcher installs a Paper server jar, writes a small
//! `server.properties`, and starts/stops the Java process from the Server
//! page. Everything lives in `~/.local/share/GlacierClient/server`.

use crate::config::Config;
use crate::http;
use crate::paths;
use serde_json::Value;
use std::fs;
use std::path::PathBuf;

/// Folder that holds the server jar, properties and world.
pub fn dir() -> PathBuf {
    let dir = paths::data_dir().join("server");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn jar_path() -> PathBuf {
    dir().join("server.jar")
}

pub fn eula_path() -> PathBuf {
    dir().join("eula.txt")
}

pub fn props_path() -> PathBuf {
    dir().join("server.properties")
}

pub fn version_path() -> PathBuf {
    dir().join("version.txt")
}

/// Paper version that is currently installed, if any.
pub fn installed_version() -> Option<String> {
    fs::read_to_string(version_path())
        .ok()
        .map(|text| text.trim().to_string())
        .filter(|text| !text.is_empty())
}

pub fn is_installed() -> bool {
    jar_path().exists()
}

/// Server software flavour actually installed.
pub fn flavor_path() -> PathBuf {
    dir().join("flavor.txt")
}

pub fn installed_flavor() -> String {
    fs::read_to_string(flavor_path())
        .map(|text| text.trim().to_string())
        .unwrap_or_default()
}

/// Every Minecraft version Paper can install, newest first.
pub fn versions() -> Result<Vec<String>, String> {
    let meta: Value = http::get_json("https://fill.papermc.io/v3/projects/paper/versions")?;
    let list = meta
        .get("versions")
        .and_then(Value::as_array)
        .ok_or("Paper API: lista versioni mancante")?;
    let mut out: Vec<String> = Vec::new();
    for entry in list {
        let Some(id) = entry
            .get("version")
            .and_then(|v| v.get("id"))
            .and_then(Value::as_str)
        else {
            continue;
        };
        // Snapshots and pre-releases only clutter the picker.
        if id.contains("-pre") || id.contains("-rc") || id.contains("snapshot") {
            continue;
        }
        out.push(id.to_string());
    }
    Ok(out)
}

/// Paper versions plus every vanilla release, so the picker covers
/// everything the launcher can actually install.
pub fn all_versions() -> Result<Vec<String>, String> {
    let mut out = versions().unwrap_or_default();
    if let Ok(manifest) =
        http::get_json::<Value>("https://piston-meta.mojang.com/mc/game/version_manifest_v2.json")
    {
        if let Some(list) = manifest.get("versions").and_then(Value::as_array) {
            for entry in list {
                if entry.get("type").and_then(Value::as_str) != Some("release") {
                    continue;
                }
                let Some(id) = entry.get("id").and_then(Value::as_str) else {
                    continue;
                };
                if !out.iter().any(|known| known == id) {
                    out.push(id.to_string());
                }
            }
        }
    }
    if out.is_empty() {
        return Err("nessuna versione disponibile".into());
    }
    Ok(out)
}

/// Downloads the best server jar for the version: Paper when the version
/// exists, otherwise the vanilla server straight from Mojang.
pub fn install<F: Fn(String)>(version: &str, log: F) -> Result<(), String> {
    let version = version.trim();
    if version.is_empty() {
        return Err("versione vuota".into());
    }

    let mut flavor = "paper";
    log(format!("Cerco Paper {}…", version));
    let (name, url) = match paper_jar(version) {
        Ok(jar) => jar,
        Err(error) => {
            log(format!("Paper non disponibile: {}", error));
            log(format!("Passo al server vanilla {}…", version));
            flavor = "vanilla";
            vanilla_jar(version)?
        }
    };

    log(format!("Scarico {}…", name));
    let target = dir().join("server.jar.download");
    let mut last_bucket = -1i32;
    http::download(&url, &target, |done, total| {
        let percent = if total > 0 {
            (done.saturating_mul(100) / total) as i32
        } else {
            0
        };
        let bucket = percent / 10;
        if bucket != last_bucket {
            last_bucket = bucket;
            log(format!("Download {}%", percent));
        }
    })?;

    fs::rename(&target, jar_path()).map_err(|e| format!("sposto il jar: {}", e))?;
    fs::write(version_path(), version).map_err(|e| format!("salvo la versione: {}", e))?;
    fs::write(flavor_path(), flavor).map_err(|e| format!("salvo il tipo: {}", e))?;
    fs::write(eula_path(), "eula=true\n").map_err(|e| format!("scrivo eula.txt: {}", e))?;
    log(format!("Pronto: {} ({})", version, flavor));
    Ok(())
}

fn paper_jar(version: &str) -> Result<(String, String), String> {
    let api = format!(
        "https://fill.papermc.io/v3/projects/paper/versions/{}/builds/latest",
        urlencoding::encode(version)
    );
    let meta: Value = http::get_json(&api).map_err(|e| format!("Paper API: {}", e))?;
    let download = meta
        .get("downloads")
        .and_then(|d| d.get("server:default"))
        .ok_or_else(|| format!("nessuna build per {}", version))?;
    let name = download
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("server.jar")
        .to_string();
    let url = download
        .get("url")
        .and_then(Value::as_str)
        .ok_or("URL di download mancante")?
        .to_string();
    Ok((name, url))
}

fn vanilla_jar(version: &str) -> Result<(String, String), String> {
    let manifest: Value =
        http::get_json("https://piston-meta.mojang.com/mc/game/version_manifest_v2.json")
            .map_err(|e| format!("Mojang: {}", e))?;
    let url = manifest
        .get("versions")
        .and_then(Value::as_array)
        .and_then(|list| {
            list.iter()
                .find(|v| v.get("id").and_then(Value::as_str) == Some(version))
        })
        .and_then(|v| v.get("url"))
        .and_then(Value::as_str)
        .ok_or_else(|| format!("Minecraft {} non esiste", version))?;
    let meta: Value = http::get_json(url).map_err(|e| format!("Mojang: {}", e))?;
    let download = meta
        .get("downloads")
        .and_then(|d| d.get("server"))
        .filter(|d| !d.is_null())
        .ok_or_else(|| format!("Minecraft {} non ha un server scaricabile", version))?;
    let name = download
        .get("url")
        .and_then(Value::as_str)
        .and_then(|u| u.rsplit('/').next())
        .unwrap_or("server.jar")
        .to_string();
    let url = download
        .get("url")
        .and_then(Value::as_str)
        .ok_or("URL di download mancante")?
        .to_string();
    Ok((name, url))
}

/// Writes `server.properties` with the values chosen in the launcher.
pub fn write_properties(
    port: u16,
    motd: &str,
    max_players: u32,
    online_mode: bool,
) -> Result<(), String> {
    let motd = motd.replace(['\n', '\r'], " ").trim().to_string();
    let motd = if motd.is_empty() {
        "Noxil Server".to_string()
    } else {
        motd
    };
    let text = format!(
        "#Minecraft server properties\n\
         server-port={}\n\
         motd={}\n\
         max-players={}\n\
         online-mode={}\n\
         enable-command-block=true\n\
         view-distance=8\n\
         simulation-distance=8\n\
         spawn-protection=0\n",
        port,
        motd,
        max_players.clamp(1, 500),
        online_mode
    );
    fs::write(props_path(), text).map_err(|e| format!("scrivo server.properties: {}", e))
}

/// Java executable to use for the server. Honours the Java path from the
/// settings and otherwise prefers a modern JDK, since Paper 26.x needs 25.
pub fn java(config: &Config) -> String {
    let custom = config.java_path.trim();
    if !custom.is_empty() {
        let path = PathBuf::from(custom);
        if path.is_dir() {
            for name in ["bin/java", "bin/java.exe", "java", "java.exe"] {
                let candidate = path.join(name);
                if candidate.exists() {
                    return candidate.to_string_lossy().into_owned();
                }
            }
        }
        if path.exists() {
            return path.to_string_lossy().into_owned();
        }
    }

    #[cfg(windows)]
    {
        "java.exe".to_string()
    }
    #[cfg(not(windows))]
    {
        for candidate in [
            "/usr/lib/jvm/java-25-openjdk-amd64/bin/java",
            "/usr/lib/jvm/java-21-openjdk-amd64/bin/java",
            "/usr/bin/java",
        ] {
            if std::path::Path::new(candidate).exists() {
                return candidate.to_string();
            }
        }
        "java".to_string()
    }
}

/// Folder for server content. Paper reads `plugins`; `mods` and
/// `resourcepacks` are kept for modded servers and resource packs.
pub fn content_dir(kind: &str) -> PathBuf {
    let folder = match kind {
        "mods" => "mods",
        "resourcepacks" => "resourcepacks",
        _ => "plugins",
    };
    let path = dir().join(folder);
    let _ = fs::create_dir_all(&path);
    path
}

pub fn content_count(kind: &str) -> usize {
    let Ok(entries) = fs::read_dir(content_dir(kind)) else {
        return 0;
    };
    entries
        .filter_map(Result::ok)
        .filter(|entry| {
            entry
                .path()
                .extension()
                .and_then(|s| s.to_str())
                .map(|ext| matches!(ext.to_ascii_lowercase().as_str(), "jar" | "zip" | "mcpack"))
                .unwrap_or(false)
        })
        .count()
}

/// Where the launcher remembers the download link of everything it put in
/// the server folders, so an invite can carry it to a friend.
fn index_path() -> PathBuf {
    dir().join("content-index.json")
}

fn read_index() -> Value {
    fs::read_to_string(index_path())
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .unwrap_or_else(|| Value::Object(Default::default()))
}

pub fn record_content(kind: &str, name: &str, url: &str) {
    let mut index = read_index();
    let entry = serde_json::json!({ "url": url, "kind": kind });
    if let Some(map) = index.as_object_mut() {
        map.insert(name.to_string(), entry);
    }
    if let Ok(text) = serde_json::to_string_pretty(&index) {
        let _ = paths::write(&index_path(), text.as_bytes());
    }
}

/// Every file in a folder with the link it came from, when known.
pub fn content_entries(kind: &str) -> Vec<(String, Option<String>)> {
    let index = read_index();
    let Ok(entries) = fs::read_dir(content_dir(kind)) else {
        return Vec::new();
    };
    let mut out: Vec<(String, Option<String>)> = entries
        .filter_map(Result::ok)
        .filter(|entry| entry.path().is_file())
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            let lower = name.to_ascii_lowercase();
            if !(lower.ends_with(".jar") || lower.ends_with(".zip") || lower.ends_with(".mcpack")) {
                return None;
            }
            let url = index
                .get(&name)
                .and_then(|value| value.get("url"))
                .and_then(Value::as_str)
                .map(|s| s.to_string());
            Some((name, url))
        })
        .collect();
    out.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
    out
}

/// Copies a local plugin/mod/resource pack into the server folder.
pub fn add_local_content(kind: &str, source: &std::path::Path) -> Result<PathBuf, String> {
    let name = source
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .ok_or_else(|| "file senza nome".to_string())?;
    let target = content_dir(kind).join(&name);
    if source != target {
        fs::copy(source, &target).map_err(|e| format!("copy {}: {}", name, e))?;
    }
    Ok(target)
}

/// Downloads a plugin/mod/resource pack into its folder.
pub fn install_content(kind: &str, url: &str, log: impl Fn(String)) -> Result<PathBuf, String> {
    let url = url.trim();
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return Err("Incolla un link http(s) al file".into());
    }
    let raw = url.split(['?', '#']).next().unwrap_or(url);
    let mut name = raw.rsplit('/').next().unwrap_or("").trim().to_string();
    let ok = [".jar", ".zip", ".mcpack"]
        .iter()
        .any(|ext| name.to_ascii_lowercase().ends_with(ext));
    if name.is_empty() || !ok {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        name = format!("download-{}.jar", stamp);
    }
    let target = content_dir(kind).join(&name);
    log(format!("Scarico {}…", name));
    let mut last = -10i32;
    http::download(url, &target, |done, total| {
        let percent = if total > 0 {
            (done.saturating_mul(100) / total) as i32
        } else {
            0
        };
        let bucket = percent / 10 * 10;
        if bucket != last {
            last = bucket;
            log(format!("Download {}%", percent));
        }
    })?;
    record_content(kind, &name, url);
    log(format!("Installato {}", name));
    Ok(target)
}

#[derive(Clone, Debug, Default)]
pub struct PlayerEntry {
    pub name: String,
    pub detail: String,
}

fn read_raw(path: PathBuf) -> Vec<Value> {
    let Ok(text) = fs::read_to_string(path) else {
        return Vec::new();
    };
    match serde_json::from_str::<Value>(&text) {
        Ok(Value::Array(items)) => items,
        _ => Vec::new(),
    }
}

fn write_raw(path: PathBuf, items: &[Value]) -> Result<(), String> {
    let text = serde_json::to_string_pretty(&Value::Array(items.to_vec()))
        .map_err(|e| format!("player list: {}", e))?;
    paths::write(&path, text.as_bytes()).map_err(|e| format!("player list: {}", e))
}

fn entries(path: PathBuf) -> Vec<PlayerEntry> {
    read_raw(path)
        .into_iter()
        .filter_map(|value| {
            let name = value
                .get("name")
                .and_then(Value::as_str)?
                .trim()
                .to_string();
            if name.is_empty() {
                return None;
            }
            let detail = value
                .get("reason")
                .and_then(Value::as_str)
                .filter(|s| !s.trim().is_empty())
                .or_else(|| value.get("source").and_then(Value::as_str))
                .unwrap_or("")
                .to_string();
            Some(PlayerEntry { name, detail })
        })
        .collect()
}

pub fn ops_path() -> PathBuf {
    dir().join("ops.json")
}

pub fn bans_path() -> PathBuf {
    dir().join("banned-players.json")
}

pub fn list_ops() -> Vec<PlayerEntry> {
    entries(ops_path())
}

pub fn list_bans() -> Vec<PlayerEntry> {
    entries(bans_path())
}

/// Adds or removes an OP entry directly in `ops.json` (server stopped).
pub fn set_op(name: &str, op: bool) -> Result<(), String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("Scrivi un nome".into());
    }
    let mut items = read_raw(ops_path());
    items.retain(|v| {
        !v.get("name")
            .and_then(Value::as_str)
            .map(|n| n.eq_ignore_ascii_case(name))
            .unwrap_or(false)
    });
    if op {
        items.push(serde_json::json!({
            "uuid": crate::md5::offline_uuid(name),
            "name": name,
            "level": 4,
            "bypassesPlayerLimit": false
        }));
    }
    write_raw(ops_path(), &items)
}

/// Adds or removes a ban directly in `banned-players.json` (server stopped).
pub fn set_ban(name: &str, ban: bool) -> Result<(), String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("Scrivi un nome".into());
    }
    let mut items = read_raw(bans_path());
    items.retain(|v| {
        !v.get("name")
            .and_then(Value::as_str)
            .map(|n| n.eq_ignore_ascii_case(name))
            .unwrap_or(false)
    });
    if ban {
        items.push(serde_json::json!({
            "uuid": crate::md5::offline_uuid(name),
            "name": name,
            "created": "2026-01-01 00:00:00 +0000",
            "source": "launcher",
            "expires": "forever",
            "reason": "Banned by the server owner"
        }));
    }
    write_raw(bans_path(), &items)
}

/// Best-effort LAN address of this machine, used for the "join me" hint.
pub fn local_ip() -> Option<String> {
    let socket = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("8.8.8.8:80").ok()?;
    let addr = socket.local_addr().ok()?;
    Some(addr.ip().to_string())
}
