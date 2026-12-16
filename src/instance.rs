use crate::paths;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

pub const K_VERSIONS: &[&str] = &[
    "26.3", "26.2", "1.21.11", "1.21.5", "1.21.4", "1.21.1", "1.20.6", "1.20.4", "1.20.1",
    "1.19.4", "1.19.2", "1.18.2", "1.16.5", "1.12.2", "1.8.9",
];

pub fn loader_for_version(version: &str) -> String {
    if version == "1.8.9" || version == "1.7.10" {
        "ornithe".to_string()
    } else {
        "fabric".to_string()
    }
}

pub fn renderer_for_version(version: &str) -> String {
    if version == "1.8.9" {
        "vulkan".to_string()
    } else {
        "normal".to_string()
    }
}

pub fn version_index(version: &str) -> usize {
    K_VERSIONS.iter().position(|v| *v == version).unwrap_or(0)
}

fn sanitize(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return "Drift".to_string();
    }
    let mut out = String::new();
    for c in trimmed.chars() {
        if matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') {
            out.push('_');
        } else {
            out.push(c);
        }
    }
    out
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Instance {
    pub name: String,
    pub mc_version: String,
    pub loader: String,
    /// Per-instance renderer choice; Vulkan/Astatine is only available on 1.8.9.
    #[serde(default)]
    pub renderer: String,
    pub icon_url: String,
    /// PNG on this computer used as the icon of the profile.
    pub icon_path: String,
    /// Seconds the player spent in this instance, accumulated at game exit.
    pub playtime_secs: u64,
    /// Unix seconds of the last launch, 0 when never played.
    pub last_played: u64,
}

impl Default for Instance {
    fn default() -> Self {
        Self {
            name: "Drift".into(),
            mc_version: "26.3".into(),
            loader: "fabric".into(),
            renderer: "normal".into(),
            icon_url: String::new(),
            icon_path: String::new(),
            playtime_secs: 0,
            last_played: 0,
        }
    }
}

impl Instance {
    pub fn dir(&self) -> PathBuf {
        paths::instances_dir().join(sanitize(&self.name))
    }

    pub fn mods_dir(&self) -> PathBuf {
        self.dir().join("mods")
    }

    pub fn meta_file(&self) -> PathBuf {
        self.dir().join("instance.json")
    }

    pub fn game_dir(&self) -> PathBuf {
        self.dir()
    }

    pub fn save(&self) {
        if let Ok(text) = serde_json::to_string_pretty(self) {
            let _ = paths::write(&self.meta_file(), text.as_bytes());
        }
    }

    pub fn fps_marker(&self) -> PathBuf {
        self.dir()
            .join(format!(".drift-fps-{}.json", self.mc_version))
    }

    pub fn mod_count(&self) -> usize {
        let Ok(entries) = fs::read_dir(self.mods_dir()) else {
            return 0;
        };
        entries
            .filter_map(Result::ok)
            .filter(|e| {
                e.path()
                    .extension()
                    .and_then(|s| s.to_str())
                    .map(|s| s.eq_ignore_ascii_case("jar") || s.eq_ignore_ascii_case("zip"))
                    .unwrap_or(false)
            })
            .count()
    }
}

pub fn load_instance(dir: &Path) -> Option<Instance> {
    let path = dir.join("instance.json");
    let text = fs::read_to_string(path).ok()?;
    let mut instance: Instance = serde_json::from_str(&text).ok()?;
    if instance.name.is_empty() {
        instance.name = dir.file_name()?.to_string_lossy().into_owned();
    }
    let mut changed = false;
    if instance.loader.trim().is_empty() {
        instance.loader = loader_for_version(&instance.mc_version);
        changed = true;
    }
    if instance.renderer.trim().is_empty() {
        instance.renderer = renderer_for_version(&instance.mc_version);
        changed = true;
    }
    if instance.mc_version != "1.8.9" && instance.renderer.eq_ignore_ascii_case("vulkan") {
        instance.renderer = "normal".to_string();
        changed = true;
    }
    if changed {
        instance.save();
    }
    Some(instance)
}

pub fn list_instances() -> Vec<Instance> {
    let mut out = Vec::new();
    if let Ok(entries) = fs::read_dir(paths::instances_dir()) {
        for entry in entries.flatten() {
            if entry.path().is_dir() {
                if let Some(instance) = load_instance(&entry.path()) {
                    out.push(instance);
                }
            }
        }
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

pub fn find_instance(instances: &[Instance], name: &str) -> Option<Instance> {
    instances.iter().find(|i| i.name == name).cloned()
}

pub fn auto_mods_dir() -> PathBuf {
    let dir = paths::data_dir().join("auto-mods");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn create_instance(name: &str, version: &str, icon_url: &str) -> Instance {
    let base = sanitize(name);
    let mut final_name = base.clone();
    let root = paths::instances_dir();
    for suffix in 2..10_000 {
        if !root.join(&final_name).exists() {
            break;
        }
        final_name = format!("{} {}", base, suffix);
    }
    let instance = Instance {
        name: final_name,
        mc_version: version.to_string(),
        loader: loader_for_version(version),
        renderer: renderer_for_version(version),
        icon_url: icon_url.to_string(),
        icon_path: String::new(),
        playtime_secs: 0,
        last_played: 0,
    };
    let mods = instance.mods_dir();
    let _ = fs::create_dir_all(&mods);
    // Seed every new profile with the user's shared automatic mod templates.
    if let Ok(entries) = fs::read_dir(auto_mods_dir()) {
        for entry in entries.flatten() {
            let source = entry.path();
            let is_jar = source
                .extension()
                .and_then(|ext| ext.to_str())
                .is_some_and(|ext| ext.eq_ignore_ascii_case("jar"));
            if is_jar {
                if let Some(name) = source.file_name() {
                    let _ = fs::copy(&source, mods.join(name));
                }
            }
        }
    }
    instance.save();
    instance
}

pub fn delete_instance(name: &str) -> bool {
    if name.trim().is_empty() {
        return false;
    }
    let dir = paths::instances_dir().join(sanitize(name));
    if !dir.exists() {
        return false;
    }
    fs::remove_dir_all(dir).is_ok()
}
