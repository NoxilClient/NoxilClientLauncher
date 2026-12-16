//! Fast Launch: a two-layer, memory-mappable asset cache for Minecraft.
//!
//! # Why
//!
//! A cold Minecraft start spends most of its time stitching texture atlases,
//! decoding PNGs, parsing thousands of model JSON files, reading sounds, and
//! building `DataFixerUpper`.  All of that work produces exactly the same bytes
//! on every launch for a given client + mod set.  This module bakes the result
//! once into two files:
//!
//! * `base_client.bin` – the vanilla client jar and its asset index.
//! * `mods_patch.bin`  – only the jars in the instance `mods/` folder.
//!
//! On Play the Java client maps both files and serves textures, models, sound
//! bytes and (optionally) a lazy data fixer from them, skipping the vanilla
//! stitcher and decoder.  The split makes invalidation cheap: adding a mod only
//! rebuilds `mods_patch.bin`, and the mods overlay wins over the base layer at
//! lookup time.
//!
//! # Layout
//!
//! See [`format`] for the exact byte layout.  It is little-endian, fixed-width
//! and pointer-free so `FileChannel.map` in Java is a single call.
//!
//! # Failure policy
//!
//! Baking never blocks Play.  If a cache is missing or stale, it is rebuilt on
//! a background thread and the game starts in standard mode; the next launch
//! takes the fast path.  If Java sees a corrupt or version-mismatched file it
//! ignores it and falls back to vanilla, so a broken cache can never prevent
//! the game from starting.

pub mod appcds;
pub mod atlas;
pub mod baker;
pub mod format;
pub mod hash;
pub mod launch;
pub mod paths;
pub mod watcher;

pub use baker::{AssetBaker, BakeReport, LayerKind};

/// Versions whose renderer and mappings are covered by the Java Fast Cache
/// mixins.  Older versions (Ornithe/Feather, 1.8.9 and 1.7.10) keep the vanilla
/// path until a legacy adapter is written.
pub fn supports(version: &str) -> bool {
    matches!(
        version,
        "26.3" | "26.2" | "26.1" | "1.21.11" | "1.21.5" | "1.21.4" | "1.21.1"
    )
}

/// True when the Java on this machine is recent enough for `AutoCreateSharedArchive`
/// (JDK 19+).  The launcher only passes CDS flags for modern versions anyway.
pub fn supports_cds(version: &str) -> bool {
    supports(version)
}
