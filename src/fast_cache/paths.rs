//! Filesystem layout for the Fast Launch cache.
//!
//! ```text
//! ~/.local/share/GlacierClient/fastcache/
//!   versions/<version>/base_client.bin
//!   versions/<version>/base_client.stamp
//!   instances/<instance>/mods_patch.bin
//!   instances/<instance>/mods_patch.stamp
//! ```
//!
//! Keeping the mod patch per instance means two instances that share a
//! Minecraft version never invalidate each other's base layer, and deleting an
//! instance simply deletes its patch.

use std::path::PathBuf;

use crate::instance::Instance;
use crate::paths;

pub fn cache_dir() -> PathBuf {
    let dir = paths::data_dir().join("fastcache");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

pub fn version_dir(version: &str) -> PathBuf {
    let dir = cache_dir().join("versions").join(sanitize(version));
    let _ = std::fs::create_dir_all(&dir);
    dir
}

pub fn instance_dir(instance: &Instance) -> PathBuf {
    let dir = cache_dir().join("instances").join(sanitize(&format!(
        "{}-{}",
        instance.name, instance.mc_version
    )));
    let _ = std::fs::create_dir_all(&dir);
    dir
}

pub fn base_path(version: &str) -> PathBuf {
    version_dir(version).join("base_client.bin")
}

pub fn mods_path(instance: &Instance) -> PathBuf {
    instance_dir(instance).join("mods_patch.bin")
}

fn sanitize(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return "default".to_string();
    }
    let mut out = String::with_capacity(trimmed.len());
    for c in trimmed.chars() {
        if c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_' {
            out.push(c);
        } else {
            out.push('_');
        }
    }
    out
}
