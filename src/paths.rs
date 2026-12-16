use std::fs;
use std::path::{Path, PathBuf};

/// Keeps the same data folder as the old launcher so existing installs,
/// instances and downloaded metadata remain usable after the Rust rewrite.
pub fn data_dir() -> PathBuf {
    #[cfg(windows)]
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("USERPROFILE").map(|p| PathBuf::from(p).join("AppData\\Roaming"))
        })
        .unwrap_or_else(|| PathBuf::from("."));
    #[cfg(not(windows))]
    let base = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".local/share");

    let dir = base.join("GlacierClient");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn config_file() -> PathBuf {
    data_dir().join("config.json")
}

pub fn instances_dir() -> PathBuf {
    let dir = data_dir().join("instances");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn meta_dir() -> PathBuf {
    let dir = data_dir().join("meta");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn libraries_dir() -> PathBuf {
    let dir = meta_dir().join("libraries");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn versions_dir() -> PathBuf {
    let dir = meta_dir().join("versions");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn assets_dir() -> PathBuf {
    let dir = meta_dir().join("assets");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn natives_dir(version: &str) -> PathBuf {
    let dir = versions_dir().join(version).join("natives");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn wardrobe_dir() -> PathBuf {
    let dir = data_dir().join("wardrobe");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn logs_dir() -> PathBuf {
    let dir = data_dir().join("logs");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn ensure_parent(path: &Path) {
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
}

pub fn write(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    ensure_parent(path);
    fs::write(path, bytes)
}

pub fn read_string(path: &Path) -> Option<String> {
    fs::read_to_string(path).ok()
}
