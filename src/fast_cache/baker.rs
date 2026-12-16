use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

use crate::fast_cache::atlas::{all_atlas_ids, build_atlas, decode_many, missing_texture};
use crate::fast_cache::format::{
    align_up, fnv1a64, Entry, Header, PageDesc, ASSET_ANIMATED_FLAG, ASSET_JSON, ASSET_MODEL,
    ASSET_SOUND, ASSET_TEXTURE, ATLAS_BLOCKS, ATLAS_ITEMS, ATLAS_PAINTINGS, ATLAS_PARTICLES,
    ENTRY_SIZE, HEADER_SIZE, PAGE_DESC_SIZE, PAGE_DIR_HEADER_SIZE, PAGE_DIR_OFFSET,
};
use crate::fast_cache::hash;

pub const DEFAULT_PAGE_SIZE: u32 = 4096;
pub const DEFAULT_PADDING: u8 = 2;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LayerKind {
    Base,
    Mods,
}

#[derive(Clone, Debug)]
struct PendingAsset {
    key: String,
    kind: u8,
    bytes: Vec<u8>,
    atlas_id: u16,
    animated: bool,
    /// Explicit frame size from the `.png.mcmeta`, when present.
    anim_frame: Option<(u32, u32)>,
}

#[derive(Clone, Debug)]
pub struct BakeReport {
    pub entries: usize,
    pub pages: usize,
    pub bytes: u64,
    pub skipped: Vec<String>,
    pub animated_atlases: Vec<u16>,
}

/// Incremental builder.  The launcher's existing zip scanner can feed every
/// entry directly:
///
/// ```ignore
/// let mut baker = AssetBaker::new(LayerKind::Mods, &output);
/// for entry in zip.by_index(..) {
///     let mut bytes = Vec::new();
///     entry.read_to_end(&mut bytes)?;
///     baker.ingest_jar_entry(entry.name(), &bytes);
/// }
/// baker.finish(&sources)?;
/// ```
pub struct AssetBaker {
    layer: LayerKind,
    output: PathBuf,
    assets: HashMap<String, PendingAsset>,
    animated_keys: HashMap<String, Option<(u32, u32)>>,
    page_size: u32,
    padding: u8,
}

impl AssetBaker {
    pub fn new(layer: LayerKind, output: impl Into<PathBuf>) -> Self {
        Self {
            layer,
            output: output.into(),
            assets: HashMap::new(),
            animated_keys: HashMap::new(),
            page_size: DEFAULT_PAGE_SIZE,
            padding: DEFAULT_PADDING,
        }
    }

    pub fn with_page_size(mut self, page_size: u32) -> Self {
        self.page_size = page_size.clamp(1024, 16_384);
        self
    }

    pub fn with_padding(mut self, padding: u8) -> Self {
        self.padding = padding.min(16);
        self
    }

    pub fn layer(&self) -> LayerKind {
        self.layer
    }

    pub fn output(&self) -> &Path {
        &self.output
    }

    /// Single-pass hook.  `path` is the path inside the zip
    /// (`assets/minecraft/textures/block/stone.png`), `bytes` is the already
    /// read payload.  No file is opened twice.
    pub fn ingest_jar_entry(&mut self, path: &str, bytes: &[u8]) {
        let path = path.replace('\\', "/");
        let Some(rest) = path.strip_prefix("assets/") else {
            return;
        };
        let Some((namespace, rest)) = rest.split_once('/') else {
            return;
        };
        if namespace.is_empty() || rest.is_empty() {
            return;
        }

        // Animated textures ship a sibling `.png.mcmeta`.  Only an `animation`
        // object makes the texture animated: a bare texture metadata file
        // (blur/clamp) must not be treated as an animation.
        if let Some(texture_path) = rest.strip_suffix(".mcmeta") {
            if texture_path.ends_with(".png") {
                let sprite = texture_path
                    .trim_end_matches(".png")
                    .strip_prefix("textures/")
                    .unwrap_or(texture_path.trim_end_matches(".png"));
                if atlas_for(texture_path).is_some() {
                    let key = format!("{}:{}", namespace, sprite);
                    if let Some(frame) = parse_animation_frame(bytes) {
                        self.animated_keys.insert(key.clone(), frame);
                        if let Some(existing) = self.assets.get_mut(&key) {
                            existing.animated = true;
                            existing.anim_frame = frame;
                        }
                    }
                }
            }
        }

        if rest.ends_with(".png") && !rest.ends_with(".png.mcmeta") {
            if let Some(atlas_id) = atlas_for(rest) {
                let sprite_path = rest
                    .strip_prefix("textures/")
                    .unwrap_or(rest)
                    .trim_end_matches(".png");
                let key = format!("{}:{}", namespace, sprite_path);
                let anim_frame = self.animated_keys.get(&key).copied().flatten();
                let animated = self.animated_keys.contains_key(&key);
                self.assets.insert(
                    key.clone(),
                    PendingAsset {
                        key,
                        kind: ASSET_TEXTURE,
                        bytes: bytes.to_vec(),
                        atlas_id,
                        animated,
                        anim_frame,
                    },
                );
            }
            return;
        }

        if rest.ends_with(".json") {
            let kind = if rest.starts_with("models/") || rest.starts_with("blockstates/") {
                ASSET_MODEL
            } else if rest == "sounds.json" || rest.starts_with("atlases/") {
                ASSET_JSON
            } else {
                return;
            };
            let key = format!("{}:{}", namespace, rest);
            self.assets.insert(
                key.clone(),
                PendingAsset {
                    key,
                    kind,
                    bytes: bytes.to_vec(),
                    atlas_id: 0,
                    animated: false,
                    anim_frame: None,
                },
            );
            return;
        }

        if rest.ends_with(".ogg") && rest.starts_with("sounds/") {
            // Music and records are streamed on demand and are >80% of the
            // vanilla sound payload (hundreds of MiB).  They never affect boot
            // time, so keeping them would only inflate the cache file.
            if rest.starts_with("sounds/music/") || rest.starts_with("sounds/records/") {
                return;
            }
            let key = format!("{}:{}", namespace, rest);
            self.assets.insert(
                key.clone(),
                PendingAsset {
                    key,
                    kind: ASSET_SOUND,
                    bytes: bytes.to_vec(),
                    atlas_id: 0,
                    animated: false,
                    anim_frame: None,
                },
            );
        }
    }

    /// Convenience wrapper for the launcher's scanners.  The zip is opened once
    /// and each entry is streamed through `ingest_jar_entry`.
    pub fn ingest_jar(&mut self, jar: &Path) -> Result<(), String> {
        let file = File::open(jar).map_err(|error| format!("{}: {}", jar.display(), error))?;
        let mut archive =
            zip::ZipArchive::new(file).map_err(|error| format!("{}: {}", jar.display(), error))?;
        let mut buffer = Vec::new();
        for index in 0..archive.len() {
            let mut entry = archive
                .by_index(index)
                .map_err(|error| format!("{}: entry {}: {}", jar.display(), index, error))?;
            if entry.is_dir() || entry.size() > 64 * 1024 * 1024 {
                continue;
            }
            let name = entry.name().to_string();
            if !name.starts_with("assets/") {
                continue;
            }
            buffer.clear();
            entry
                .read_to_end(&mut buffer)
                .map_err(|error| format!("{}: {}: {}", jar.display(), name, error))?;
            self.ingest_jar_entry(&name, &buffer);
        }
        Ok(())
    }

    /// Ingest the vanilla asset index (`meta/assets/indexes/<version>.json`).
    /// Textures/models live in the client jar, but sounds and a few JSON files
    /// only exist as hashed objects.
    pub fn ingest_asset_index(
        &mut self,
        index_path: &Path,
        objects_dir: &Path,
    ) -> Result<usize, String> {
        let text = std::fs::read_to_string(index_path)
            .map_err(|error| format!("{}: {}", index_path.display(), error))?;
        let json: serde_json::Value = serde_json::from_str(&text)
            .map_err(|error| format!("{}: {}", index_path.display(), error))?;
        let Some(objects) = json.get("objects").and_then(|value| value.as_object()) else {
            return Ok(0);
        };
        let mut count = 0usize;
        for (relative, meta) in objects {
            if !(relative.ends_with(".ogg") || relative.ends_with("sounds.json")) {
                continue;
            }
            // Skip streamed music/records: see `ingest_jar_entry`.
            if relative.starts_with("minecraft/sounds/music/")
                || relative.starts_with("minecraft/sounds/records/")
            {
                continue;
            }
            let Some(hash) = meta.get("hash").and_then(|value| value.as_str()) else {
                continue;
            };
            if hash.len() < 2 {
                continue;
            }
            let object_path = objects_dir.join(&hash[..2]).join(hash);
            let Ok(bytes) = std::fs::read(&object_path) else {
                continue;
            };
            let internal = format!("assets/{}", relative);
            self.ingest_jar_entry(&internal, &bytes);
            count += 1;
        }
        Ok(count)
    }

    /// Finish the bake with an atomic `.tmp` -> final rename.
    pub fn finish(self, sources: &[PathBuf]) -> Result<BakeReport, String> {
        let source_hash = hash::combine_sources(sources).unwrap_or([0u8; 32]);

        let mut texture_inputs: Vec<(String, Vec<u8>, u16, u8, bool, Option<(u32, u32)>)> =
            Vec::new();
        let mut raw_assets: Vec<(String, u8, Vec<u8>)> = Vec::new();
        let mut atlas_ids: HashSet<u16> = HashSet::new();

        for asset in self.assets.into_values() {
            match asset.kind {
                ASSET_TEXTURE => {
                    atlas_ids.insert(asset.atlas_id);
                    texture_inputs.push((
                        asset.key,
                        asset.bytes,
                        asset.atlas_id,
                        self.padding,
                        asset.animated,
                        asset.anim_frame,
                    ));
                }
                _ => raw_assets.push((asset.key, asset.kind, asset.bytes)),
            }
        }

        // Make sure every atlas that we accelerate has a `missingno` sprite.
        for atlas_id in all_atlas_ids() {
            if atlas_ids.contains(&atlas_id) {
                let missing = missing_texture(atlas_id);
                texture_inputs.push((
                    missing.key,
                    missing.rgba,
                    missing.atlas_id,
                    missing.padding,
                    false,
                    None,
                ));
            }
        }

        let (decoded, decode_errors) = decode_many(texture_inputs);
        let mut skipped = decode_errors;
        let (pages, placements, pack_skipped) = build_atlas(decoded, self.page_size, self.padding)?;
        skipped.extend(pack_skipped);

        let mut animated_atlases: Vec<u16> = Vec::new();
        if placements.iter().any(|p| p.animated) {
            for placement in placements.iter().filter(|p| p.animated) {
                if !animated_atlases.contains(&placement.atlas_id) {
                    animated_atlases.push(placement.atlas_id);
                }
            }
        }

        raw_assets.sort_by(|a, b| a.0.cmp(&b.0));

        let mut entries: Vec<Entry> = Vec::with_capacity(placements.len() + raw_assets.len());
        for placement in &placements {
            let page = pages
                .get(placement.page as usize)
                .ok_or_else(|| format!("missing atlas page {}", placement.page))?;
            let width = page.width as f32;
            let height = page.height as f32;
            entries.push(Entry {
                hash: fnv1a64(placement.key.as_bytes()),
                key_offset: 0,
                key_len: placement.key.len() as u16,
                payload_offset: 0,
                payload_len: 0,
                x: placement.x,
                y: placement.y,
                w: placement.w,
                h: placement.h,
                u0: placement.x as f32 / width,
                v0: placement.y as f32 / height,
                u1: (placement.x as u32 + placement.w as u32) as f32 / width,
                v1: (placement.y as u32 + placement.h as u32) as f32 / height,
                atlas_id: placement.atlas_id,
                page: placement.page,
                asset_type: ASSET_TEXTURE
                    | if placement.animated {
                        ASSET_ANIMATED_FLAG
                    } else {
                        0
                    },
                padding: placement.padding,
                anim_w: placement.anim_frame.map(|(w, _)| w).unwrap_or(0) as u16,
                anim_h: placement.anim_frame.map(|(_, h)| h).unwrap_or(0) as u16,
            });
        }
        // Raw blobs get their offsets assigned after the atlas pages, below.
        for (key, kind, bytes) in &raw_assets {
            entries.push(Entry {
                hash: fnv1a64(key.as_bytes()),
                key_offset: 0,
                key_len: key.len() as u16,
                payload_offset: 0,
                payload_len: bytes.len() as u32,
                x: 0,
                y: 0,
                w: 0,
                h: 0,
                u0: 0.0,
                v0: 0.0,
                u1: 0.0,
                v1: 0.0,
                atlas_id: 0,
                page: 0,
                asset_type: *kind,
                padding: 0,
                anim_w: 0,
                anim_h: 0,
            });
        }

        // The index is sorted so Java can binary-search by FNV hash.
        let mut order: Vec<usize> = (0..entries.len()).collect();
        order.sort_by(|a, b| entries[*a].cmp(&entries[*b]));

        let page_count = pages.len();
        let index_offset = align_up(
            PAGE_DIR_OFFSET + PAGE_DIR_HEADER_SIZE + page_count * PAGE_DESC_SIZE,
            64,
        );
        let strings_offset = index_offset + entries.len() * ENTRY_SIZE;

        let mut strings: Vec<u8> = Vec::with_capacity(entries.len() * 32);
        let mut key_offsets: Vec<u32> = vec![0; entries.len()];
        let mut texture_key_for_entry: Vec<Option<String>> = vec![None; entries.len()];
        for index in 0..entries.len() {
            let source_index = order[index];
            let key = if source_index < placements.len() {
                placements[source_index].key.clone()
            } else {
                raw_assets[source_index - placements.len()].0.clone()
            };
            key_offsets[index] = strings.len() as u32;
            strings.extend_from_slice(key.as_bytes());
            texture_key_for_entry[index] = Some(key);
        }

        let payload_start = align_up(strings_offset + strings.len(), 64);
        let mut page_desc: Vec<PageDesc> = Vec::with_capacity(page_count);
        let mut cursor = payload_start as u64;
        for page in &pages {
            let length = page.width as u64 * page.height as u64 * 4;
            page_desc.push(PageDesc {
                offset: cursor,
                length,
                atlas_id: page.atlas_id,
            });
            cursor += length;
        }

        // Raw blob offsets, 8-byte aligned for safe unaligned reads on all
        // architectures; the Java side reads with getInt/getLong anyway.
        let mut raw_offsets: Vec<u64> = Vec::with_capacity(raw_assets.len());
        cursor = align_up(cursor as usize, 8) as u64;
        for (_, _, bytes) in &raw_assets {
            raw_offsets.push(cursor);
            cursor = align_up((cursor as usize) + bytes.len(), 8) as u64;
        }

        // Apply the sorted order to the real entry structs.
        let mut sorted_entries: Vec<Entry> = Vec::with_capacity(entries.len());
        for (index, source_index) in order.iter().enumerate() {
            let mut entry = entries[*source_index].clone();
            entry.key_offset = key_offsets[index];
            entry.key_len = texture_key_for_entry[index]
                .as_ref()
                .map(|key| key.len() as u16)
                .unwrap_or(entry.key_len);
            if let Some(raw_index) = source_index.checked_sub(placements.len()) {
                entry.payload_offset = raw_offsets[raw_index];
            }
            sorted_entries.push(entry);
        }

        let total_size = cursor as usize;
        let mut file = vec![0u8; total_size];
        let header = Header::new(
            source_hash,
            sorted_entries.len() as u32,
            index_offset as u64,
            self.page_size,
            self.page_size,
        );
        file[0..HEADER_SIZE].copy_from_slice(&header.to_bytes());

        file[64..68].copy_from_slice(&(page_count as u32).to_le_bytes());
        file[68..72].copy_from_slice(&0u32.to_le_bytes());
        file[72..80].copy_from_slice(&(strings_offset as u64).to_le_bytes());
        for (index, desc) in page_desc.iter().enumerate() {
            let offset = PAGE_DIR_OFFSET + PAGE_DIR_HEADER_SIZE + index * PAGE_DESC_SIZE;
            file[offset..offset + PAGE_DESC_SIZE].copy_from_slice(&desc.to_bytes());
        }
        for (index, entry) in sorted_entries.iter().enumerate() {
            let offset = index_offset + index * ENTRY_SIZE;
            file[offset..offset + ENTRY_SIZE].copy_from_slice(&entry.to_bytes());
        }
        file[strings_offset..strings_offset + strings.len()].copy_from_slice(&strings);
        for (index, page) in pages.iter().enumerate() {
            let offset = page_desc[index].offset as usize;
            let end = offset + page.pixels.len();
            if end <= file.len() {
                file[offset..end].copy_from_slice(&page.pixels);
            }
        }
        for (index, (_, _, bytes)) in raw_assets.iter().enumerate() {
            let offset = raw_offsets[index] as usize;
            let end = offset + bytes.len();
            if end <= file.len() {
                file[offset..end].copy_from_slice(bytes);
            }
        }

        let tmp = self.output.with_extension("bin.tmp");
        if let Some(parent) = self.output.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|error| format!("{}: {}", parent.display(), error))?;
        }
        {
            use std::io::Write;
            let mut handle =
                File::create(&tmp).map_err(|error| format!("{}: {}", tmp.display(), error))?;
            handle
                .write_all(&file)
                .map_err(|error| format!("{}: {}", tmp.display(), error))?;
            handle
                .sync_all()
                .map_err(|error| format!("{}: {}", tmp.display(), error))?;
        }
        std::fs::rename(&tmp, &self.output)
            .map_err(|error| format!("{}: {}", self.output.display(), error))?;

        let stamp = self.output.with_extension("stamp");
        let _ = hash::write_stamp(sources, &stamp);

        Ok(BakeReport {
            entries: sorted_entries.len(),
            pages: page_count,
            bytes: file.len() as u64,
            skipped,
            animated_atlases,
        })
    }
}

/// Returns `None` when the file is not an animation, `Some(None)` for an
/// animation with the default square frame size, or explicit frame dimensions.
fn parse_animation_frame(bytes: &[u8]) -> Option<Option<(u32, u32)>> {
    let json: serde_json::Value = serde_json::from_slice(bytes).ok()?;
    let animation = json.get("animation")?;
    let width = animation
        .get("width")
        .and_then(serde_json::Value::as_u64)
        .map(|value| value as u32);
    let height = animation
        .get("height")
        .and_then(serde_json::Value::as_u64)
        .map(|value| value as u32);
    Some(match (width, height) {
        (Some(w), Some(h)) if w > 0 && h > 0 => Some((w, h)),
        _ => None,
    })
}

/// Map a path inside the `textures/` directory to the atlas that Minecraft
/// builds for it.  Unknown directories stay out of the cache and are served by
/// vanilla (GUI, entity skins, fonts, etc.).
fn atlas_for(rest: &str) -> Option<u16> {
    let path = rest.strip_prefix("textures/").unwrap_or(rest);
    if path.starts_with("block/") {
        Some(ATLAS_BLOCKS)
    } else if path.starts_with("item/") {
        Some(ATLAS_ITEMS)
    } else if path.starts_with("particle/") {
        Some(ATLAS_PARTICLES)
    } else if path.starts_with("painting/") {
        Some(ATLAS_PAINTINGS)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::atlas_for;
    use crate::fast_cache::format::{ATLAS_BLOCKS, ATLAS_ITEMS};

    #[test]
    fn recognizes_atlas_paths() {
        assert_eq!(atlas_for("textures/block/stone.png"), Some(ATLAS_BLOCKS));
        assert_eq!(atlas_for("textures/item/apple.png"), Some(ATLAS_ITEMS));
        assert_eq!(atlas_for("textures/gui/widgets.png"), None);
    }
}
