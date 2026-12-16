//! Import of game profiles that live in other launchers.
//!
//! Prism Launcher, MultiMC, PolyMC and their forks (Dawn Client, FastClient)
//! write one folder per instance with `instance.cfg` and `mmc-pack.json`.
//! The Modrinth App writes one folder per profile with `profile.json`.
//! Both formats are read here and copied into a noxil instance.

use crate::instance;
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

/// One profile found on the disk, before it becomes a noxil instance.
#[derive(Clone)]
pub struct Found {
    pub launcher: String,
    pub name: String,
    pub mc_version: String,
    pub loader: String,
    pub playtime_secs: u64,
    pub game_dir: PathBuf,
    pub mods: usize,
}

fn home() -> Option<PathBuf> {
    std::env::var_os("HOME").map(PathBuf::from)
}

/// The folders to look into, with the name of the launcher that owns them.
fn roots() -> Vec<(String, PathBuf)> {
    let mut out: Vec<(String, PathBuf)> = Vec::new();
    let mut add = |launcher: &str, path: PathBuf| {
        if path.is_dir() {
            out.push((launcher.to_string(), path));
        }
    };
    if let Some(home) = home() {
        let share = home.join(".local/share");
        add("Prism Launcher", share.join("PrismLauncher/instances"));
        add("MultiMC", share.join("multimc/instances"));
        add("MultiMC", share.join("MultiMC/instances"));
        add("PolyMC", share.join("PolyMC/instances"));
        add("Dawn Client", share.join("DawnClient/instances"));
        add("Dawn Client", share.join("dawnclient/instances"));
        add("FastClient", share.join("FastClient/instances"));
        add("FastClient", share.join("fastclient/instances"));
        add("Modrinth App", share.join("ModrinthApp/profiles"));
        let flatpak = home.join(".var/app");
        add(
            "Prism Launcher",
            flatpak.join("org.prismlauncher.PrismLauncher/data/PrismLauncher/instances"),
        );
        add(
            "MultiMC",
            flatpak.join("org.multimc.MultiMC/data/MultiMC/instances"),
        );
        add(
            "Modrinth App",
            flatpak.join("com.modrinth.ModrinthApp/data/ModrinthApp/profiles"),
        );
    }
    if let Some(appdata) = std::env::var_os("APPDATA").map(PathBuf::from) {
        add("Prism Launcher", appdata.join("PrismLauncher/instances"));
        add("MultiMC", appdata.join("MultiMC/instances"));
        add("Dawn Client", appdata.join("DawnClient/instances"));
        add("FastClient", appdata.join("FastClient/instances"));
        add("Modrinth App", appdata.join("Modrinth App/profiles"));
    }
    out
}

fn count_mods(dir: &Path) -> usize {
    let Ok(entries) = fs::read_dir(dir.join("mods")) else {
        return 0;
    };
    entries
        .filter_map(Result::ok)
        .filter(|entry| {
            entry
                .path()
                .extension()
                .and_then(|ext| ext.to_str())
                .map(|ext| ext.eq_ignore_ascii_case("jar"))
                .unwrap_or(false)
        })
        .count()
}

fn version_or_default(version: &str) -> String {
    let trimmed = version.trim();
    if trimmed.is_empty() {
        "1.21.1".to_string()
    } else {
        trimmed.to_string()
    }
}

/// The folder that holds `mods` and `saves`. Prism calls it `minecraft`,
/// MultiMC and the Modrinth App call it `.minecraft`.
fn game_dir_of(dir: &Path) -> PathBuf {
    for name in ["minecraft", ".minecraft"] {
        let inner = dir.join(name);
        if inner.is_dir() {
            return inner;
        }
    }
    dir.to_path_buf()
}

/// `key=value` lines of an `instance.cfg`.
fn cfg_pairs(text: &str) -> Vec<(String, String)> {
    text.lines()
        .filter_map(|line| {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') || line.starts_with('[') {
                return None;
            }
            line.split_once('=')
                .map(|(key, value)| (key.trim().to_string(), value.trim().to_string()))
        })
        .collect()
}

/// The instances of a Prism-style launcher.
fn prism_instances(root: &Path, launcher: &str) -> Vec<Found> {
    let mut out = Vec::new();
    let Ok(entries) = fs::read_dir(root) else {
        return out;
    };
    for entry in entries.flatten() {
        let dir = entry.path();
        if !dir.is_dir() {
            continue;
        }
        let cfg = fs::read_to_string(dir.join("instance.cfg")).unwrap_or_default();
        let pack = fs::read_to_string(dir.join("mmc-pack.json")).unwrap_or_default();
        if cfg.is_empty() && pack.is_empty() {
            continue;
        }
        let pairs = cfg_pairs(&cfg);
        let get = |key: &str| {
            pairs
                .iter()
                .find(|(name, _)| name == key)
                .map(|(_, value)| value.clone())
                .unwrap_or_default()
        };
        let mut name = get("name");
        if name.is_empty() {
            name = dir
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_else(|| "Instance".to_string());
        }
        let mut version = String::new();
        if let Ok(json) = serde_json::from_str::<Value>(&pack) {
            if let Some(parts) = json.get("components").and_then(|parts| parts.as_array()) {
                for part in parts {
                    let uid = part.get("uid").and_then(|uid| uid.as_str()).unwrap_or("");
                    let value = part
                        .get("version")
                        .and_then(|value| value.as_str())
                        .unwrap_or("");
                    if uid == "net.minecraft" {
                        version = value.to_string();
                    }
                }
            }
        }
        if version.is_empty() {
            version = get("IntendedVersion");
        }
        let version = version_or_default(&version);
        let playtime = get("totalTimePlayed").parse::<u64>().unwrap_or(0);
        let game_dir = game_dir_of(&dir);
        out.push(Found {
            launcher: launcher.to_string(),
            name,
            loader: instance::loader_for_version(&version),
            mods: count_mods(&game_dir),
            mc_version: version,
            playtime_secs: playtime,
            game_dir,
        });
    }
    out
}

/// The profiles of the Modrinth App.
fn modrinth_instances(root: &Path) -> Vec<Found> {
    let mut out = Vec::new();
    let Ok(entries) = fs::read_dir(root) else {
        return out;
    };
    for entry in entries.flatten() {
        let dir = entry.path();
        if !dir.is_dir() {
            continue;
        }
        let Ok(text) = fs::read_to_string(dir.join("profile.json")) else {
            continue;
        };
        let Ok(json) = serde_json::from_str::<Value>(&text) else {
            continue;
        };
        let name = json
            .get("name")
            .and_then(|value| value.as_str())
            .map(|value| value.to_string())
            .unwrap_or_else(|| {
                dir.file_name()
                    .map(|name| name.to_string_lossy().into_owned())
                    .unwrap_or_else(|| "Instance".to_string())
            });
        let version = version_or_default(
            json.get("game_version")
                .and_then(|value| value.as_str())
                .unwrap_or(""),
        );
        let loader = json
            .get("loader")
            .and_then(|value| value.as_str())
            .map(|value| {
                if value.eq_ignore_ascii_case("fabric") {
                    "fabric".to_string()
                } else {
                    instance::loader_for_version(&version)
                }
            })
            .unwrap_or_else(|| instance::loader_for_version(&version));
        // `path` is relative to the profile folder in most builds.
        let game_dir = match json.get("path").and_then(|value| value.as_str()) {
            Some(path) if !path.is_empty() => {
                let path = PathBuf::from(path);
                if path.is_absolute() {
                    path
                } else if dir.join(&path).is_dir() {
                    dir.join(path)
                } else {
                    dir.clone()
                }
            }
            _ => dir.clone(),
        };
        out.push(Found {
            launcher: "Modrinth App".to_string(),
            name,
            loader,
            mods: count_mods(&game_dir),
            mc_version: version,
            playtime_secs: 0,
            game_dir,
        });
    }
    out
}

/// The client launchers that do not use a fixed path. The folders are found
/// by name under `~/.local/share`, `~/.config` and the home folder.
const CLIENTS: &[(&str, &str)] = &[
    ("fastclient", "FastClient"),
    ("dawn", "Dawn Client"),
    ("oneclient", "OneClient"),
    ("norisk", "NoRisk Client"),
    ("millida", "Millida Launcher"),
    ("layuncer", "Layuncer"),
    ("luka", "Luka Client"),
    ("hiro", "Hiro Client"),
    ("roi", "Roi Client"),
];

/// Folders of the launchers above, with the name to show.
fn discover() -> Vec<(String, PathBuf)> {
    let mut out: Vec<(String, PathBuf)> = Vec::new();
    let Some(home) = home() else {
        return out;
    };
    for base in [
        home.join(".local/share"),
        home.join(".config"),
        home.clone(),
    ] {
        let Ok(entries) = fs::read_dir(&base) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }
            // Keep only folders that really hold a game.
            if !path.join("instances").is_dir()
                && !path.join("minecraft").is_dir()
                && !path.join(".minecraft").is_dir()
            {
                continue;
            }
            let name = entry.file_name().to_string_lossy().to_lowercase();
            if let Some((_, label)) = CLIENTS.iter().find(|(key, _)| name.contains(key)) {
                out.push((label.to_string(), path));
            }
        }
    }
    out
}

/// The version of a game folder that has no profile file.
fn guess_version(game: &Path) -> Option<String> {
    if let Ok(text) = fs::read_to_string(game.join("instance.json")) {
        if let Ok(json) = serde_json::from_str::<Value>(&text) {
            if let Some(value) = json.get("mc_version").and_then(|value| value.as_str()) {
                return Some(value.to_string());
            }
        }
    }
    let entries = fs::read_dir(game.join("versions")).ok()?;
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        // `1.21.11` or `fabric-loader-0.16.9-1.21.11`.
        let tail = name.rsplit('-').next().unwrap_or(&name).to_string();
        if tail
            .chars()
            .next()
            .map(|c| c.is_ascii_digit())
            .unwrap_or(false)
            && tail.contains('.')
        {
            return Some(tail);
        }
    }
    None
}

/// Every profile inside one launcher folder, whatever its layout.
fn harvest(dir: &Path, launcher: &str) -> Vec<Found> {
    let mut out = prism_instances(dir, launcher);
    let instances = dir.join("instances");
    if instances.is_dir() {
        out.extend(prism_instances(&instances, launcher));
    }
    // The folder itself may be one game folder.
    let game = game_dir_of(dir);
    if game.join("mods").is_dir() {
        let name = dir
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| launcher.to_string());
        let version = version_or_default(&guess_version(&game).unwrap_or_default());
        out.push(Found {
            launcher: launcher.to_string(),
            name,
            loader: instance::loader_for_version(&version),
            mods: count_mods(&game),
            mc_version: version,
            playtime_secs: 0,
            game_dir: game,
        });
    }
    // Or it may hold one game folder per profile.
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_dir() || path == instances {
                continue;
            }
            let game = game_dir_of(&path);
            if !game.join("mods").is_dir() {
                continue;
            }
            let version = version_or_default(&guess_version(&game).unwrap_or_default());
            out.push(Found {
                launcher: launcher.to_string(),
                name: entry.file_name().to_string_lossy().into_owned(),
                loader: instance::loader_for_version(&version),
                mods: count_mods(&game),
                mc_version: version,
                playtime_secs: 0,
                game_dir: game,
            });
        }
    }
    out
}

/// Every profile found on the disk, grouped by launcher.
pub fn scan() -> Vec<Found> {
    let mut out = Vec::new();
    for (launcher, root) in roots() {
        if launcher == "Modrinth App" {
            out.extend(modrinth_instances(&root));
        } else {
            out.extend(prism_instances(&root, &launcher));
        }
    }
    for (launcher, root) in discover() {
        out.extend(harvest(&root, &launcher));
    }
    out.sort_by(|a, b| a.launcher.cmp(&b.launcher).then(a.name.cmp(&b.name)));
    out.dedup_by(|a, b| a.game_dir == b.game_dir);
    out
}

fn copy_tree(src: &Path, dst: &Path) {
    let Ok(entries) = fs::read_dir(src) else {
        return;
    };
    let _ = fs::create_dir_all(dst);
    for entry in entries.flatten() {
        let path = entry.path();
        let target = dst.join(entry.file_name());
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_symlink() {
            continue;
        }
        if kind.is_dir() {
            copy_tree(&path, &target);
        } else if kind.is_file() {
            let _ = fs::copy(&path, &target);
        }
    }
}

/// Copy one profile into a noxil instance. Returns the new instance name.
pub fn import_instance(found: &Found) -> Option<String> {
    if found.game_dir.as_os_str().is_empty() {
        return None;
    }
    let created = instance::create_instance(&found.name, &found.mc_version, "");
    let mut record = created.clone();
    record.loader = found.loader.clone();
    record.playtime_secs = found.playtime_secs;
    record.save();
    let dst = record.dir();
    for part in ["mods", "saves", "resourcepacks", "shaderpacks", "config"] {
        copy_tree(&found.game_dir.join(part), &dst.join(part));
    }
    for file in ["options.txt", "servers.dat", "usercache.json"] {
        let src = found.game_dir.join(file);
        if src.is_file() {
            let _ = fs::copy(&src, dst.join(file));
        }
    }
    Some(record.name)
}
