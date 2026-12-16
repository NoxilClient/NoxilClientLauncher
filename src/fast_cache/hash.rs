use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

/// Hash a single source file.  Jars are read in 1 MiB chunks so a 300 MiB mod
/// pack never materialises in memory just to be validated.
pub fn hash_file(path: &Path) -> io::Result<[u8; 32]> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; 1024 * 1024];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hasher.finalize().into())
}

/// Combined SHA-256 of every source file: `SHA256(name || SHA256(content))`.
/// The name is included so renaming a mod invalidates the cache even when the
/// bytes are identical (load order can matter).
pub fn combine_sources(paths: &[PathBuf]) -> io::Result<[u8; 32]> {
    let mut sorted = paths.to_vec();
    sorted.sort();
    let mut hasher = Sha256::new();
    for path in sorted {
        let content = hash_file(&path)?;
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.to_string_lossy().into_owned());
        hasher.update(name.as_bytes());
        hasher.update([0u8]);
        hasher.update(content);
    }
    Ok(hasher.finalize().into())
}

/// Bumped whenever the bake rules change in a way that makes old `.bin` files
/// stale (page sizing, which assets are ingested, entry layout).  The stamp
/// starts with this string, so old caches are rebuilt automatically.
pub const STAMP_REVISION: &str = "bake-v2";

/// A very cheap validation stamp.  It lives next to the `.bin` and contains
/// path + size + mtime for every source.  It is used on the hot path (Play
/// click) so we do not have to hash hundreds of MiB before starting the JVM.
/// The header still carries the full content hash for a background deep check.
pub fn write_stamp(sources: &[PathBuf], stamp_path: &Path) -> io::Result<()> {
    let mut out = String::new();
    out.push_str(STAMP_REVISION);
    out.push('\n');
    for path in sorted_existing(sources) {
        let meta = std::fs::metadata(&path)?;
        let mtime = meta
            .modified()
            .ok()
            .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        out.push_str(&path.to_string_lossy());
        out.push('\t');
        out.push_str(&meta.len().to_string());
        out.push('\t');
        out.push_str(&mtime.to_string());
        out.push('\n');
    }
    let tmp = stamp_path.with_extension("stamp.tmp");
    std::fs::write(&tmp, out.as_bytes())?;
    std::fs::rename(&tmp, stamp_path)?;
    Ok(())
}

pub fn stamp_valid(sources: &[PathBuf], stamp_path: &Path) -> bool {
    let Ok(text) = std::fs::read_to_string(stamp_path) else {
        return false;
    };
    let expected: Vec<PathBuf> = sorted_existing(sources);
    let mut lines: Vec<&str> = text
        .lines()
        .filter(|line| !line.trim().is_empty())
        .collect();
    if lines.first().copied() != Some(STAMP_REVISION) {
        return false;
    }
    lines.remove(0);
    if lines.len() != expected.len() {
        return false;
    }
    for (line, path) in lines.iter().zip(expected.iter()) {
        let mut parts = line.split('\t');
        let Some(stored_path) = parts.next() else {
            return false;
        };
        let Some(stored_size) = parts.next() else {
            return false;
        };
        let Some(stored_mtime) = parts.next() else {
            return false;
        };
        if stored_path != path.to_string_lossy() {
            return false;
        }
        let Ok(meta) = std::fs::metadata(path) else {
            return false;
        };
        let Ok(stored_size) = stored_size.parse::<u64>() else {
            return false;
        };
        let Ok(stored_mtime) = stored_mtime.parse::<u128>() else {
            return false;
        };
        if meta.len() != stored_size {
            return false;
        }
        let mtime = meta
            .modified()
            .ok()
            .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        if mtime != stored_mtime {
            return false;
        }
    }
    true
}

fn sorted_existing(sources: &[PathBuf]) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = sources.iter().filter(|p| p.is_file()).cloned().collect();
    out.sort();
    out.dedup();
    out
}

/// Read the source hash back from an existing cache header.  Useful for the
/// launcher to run a deep validation in the background without keeping the
/// whole file mapped.
pub fn header_hash(path: &Path) -> Option<[u8; 32]> {
    use std::io::Read as _;
    let mut file = File::open(path).ok()?;
    let mut header = [0u8; 64];
    file.read_exact(&mut header).ok()?;
    crate::fast_cache::format::Header::from_bytes(&header).map(|h| h.source_hash)
}
