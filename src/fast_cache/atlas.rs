use etagere::{size2, AtlasAllocator};
use rayon::prelude::*;
use std::collections::BTreeMap;

/// A decoded texture ready to be placed in an atlas page.
#[derive(Clone)]
pub struct TextureInput {
    pub key: String,
    pub atlas_id: u16,
    /// Width/height of one frame.  For animated textures the full strip is
    /// cropped to its first frame before it reaches the packer.
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
    /// 0 for the generated `missingno`, otherwise the mip-safe border size.
    pub padding: u8,
    pub animated: bool,
    /// Frame dimensions from the `.png.mcmeta` (None for static textures).
    pub anim_frame: Option<(u32, u32)>,
}

#[derive(Clone, Debug)]
pub struct Placement {
    pub key: String,
    pub atlas_id: u16,
    pub page: u16,
    pub x: u16,
    pub y: u16,
    pub w: u16,
    pub h: u16,
    pub padding: u8,
    pub animated: bool,
    pub anim_frame: Option<(u32, u32)>,
}

#[derive(Clone)]
pub struct Page {
    pub atlas_id: u16,
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

/// Decode a PNG off the main thread.  `image` is already a dependency of the
/// launcher, so this adds no extra codec to the final binary.
///
/// Animated textures are vertical strips: only the first frame is kept for the
/// atlas, while the frame size is recorded so Java can recreate the real
/// animated `SpriteContents` from the resource manager.
pub fn decode_png(
    bytes: &[u8],
    key: &str,
    atlas_id: u16,
    padding: u8,
    animated: bool,
    anim_frame: Option<(u32, u32)>,
) -> Result<TextureInput, String> {
    let image = image::load_from_memory_with_format(bytes, image::ImageFormat::Png)
        .map_err(|error| format!("{}: {}", key, error))?;
    let rgba = image.to_rgba8();
    let (full_w, full_h) = rgba.dimensions();
    if full_w == 0 || full_h == 0 {
        return Err(format!("{}: empty image", key));
    }

    let (frame_w, frame_h) = if animated {
        // Same rule as AnimationMetadataSection.calculateFrameSize: explicit
        // width/height win, otherwise square min(w, h).
        let (fw, fh) = anim_frame.unwrap_or_else(|| {
            let side = full_w.min(full_h);
            (side, side)
        });
        (fw.clamp(1, full_w), fh.clamp(1, full_h))
    } else {
        (full_w, full_h)
    };

    let rgba = if animated && (frame_w != full_w || frame_h != full_h) {
        crop_top_left(&rgba.into_raw(), full_w, frame_w, frame_h)
    } else {
        rgba.into_raw()
    };

    Ok(TextureInput {
        key: key.to_string(),
        atlas_id,
        width: frame_w,
        height: frame_h,
        rgba,
        padding,
        animated,
        anim_frame: animated.then_some((frame_w, frame_h)),
    })
}

fn crop_top_left(source: &[u8], source_width: u32, width: u32, height: u32) -> Vec<u8> {
    let mut out = vec![0u8; width as usize * height as usize * 4];
    let source_stride = source_width as usize * 4;
    let out_stride = width as usize * 4;
    for row in 0..height as usize {
        let src = row * source_stride;
        let dst = row * out_stride;
        if src + out_stride <= source.len() {
            out[dst..dst + out_stride].copy_from_slice(&source[src..src + out_stride]);
        }
    }
    out
}

/// Pack textures into RGBA8 pages, one page set per Minecraft atlas.
///
/// Mixing atlases in the same page would force Minecraft to upload the whole
/// page once per atlas (wasting tens of MiB of VRAM), so each `atlas_id` gets
/// its own pages.  The packer runs single-threaded (etagere is not `Sync`), but
/// decoding is done by the caller with `rayon`: decoding dominates.
///
/// `max_page_size` is a cap, not a target: each atlas gets the smallest power of
/// two that reasonably fits its contents, so a 52-sprite painting atlas costs
/// 4 MiB instead of 64 MiB.
pub fn build_atlas(
    textures: Vec<TextureInput>,
    max_page_size: u32,
    default_padding: u8,
) -> Result<(Vec<Page>, Vec<Placement>, Vec<String>), String> {
    let mut pages: Vec<Page> = Vec::new();
    let mut placements: Vec<Placement> = Vec::new();
    let mut skipped: Vec<String> = Vec::new();

    let mut groups: BTreeMap<u16, Vec<TextureInput>> = BTreeMap::new();
    for texture in textures {
        groups.entry(texture.atlas_id).or_default().push(texture);
    }
    for (atlas_id, group) in groups {
        let page_size = choose_page_size(&group, max_page_size, default_padding);
        pack_group(
            group,
            atlas_id,
            page_size,
            default_padding,
            &mut pages,
            &mut placements,
            &mut skipped,
        );
    }

    Ok((pages, placements, skipped))
}

/// Smallest power-of-two square that holds the group with ~15% slack for the
/// packer's fragmentation.  Never smaller than 1024 (mipmapping and old GPUs
/// are happier there) and never larger than the configured cap.
fn choose_page_size(textures: &[TextureInput], max_page_size: u32, default_padding: u8) -> u32 {
    let cap = max_page_size.clamp(1024, 16_384);
    let mut area: u64 = 0;
    let mut largest = 0u32;
    for texture in textures {
        let padding = if texture.padding == 0 {
            0
        } else {
            u32::from(default_padding)
        };
        let slot_w = u64::from(texture.width) + u64::from(padding) * 2;
        let slot_h = u64::from(texture.height) + u64::from(padding) * 2;
        area = area.saturating_add(slot_w * slot_h);
        largest = largest.max(slot_w as u32).max(slot_h as u32);
    }
    let with_slack = (area as f64 * 1.15).ceil() as u64;
    let mut side = 1024u32;
    while u64::from(side) * u64::from(side) < with_slack && side < cap {
        side = side.saturating_mul(2);
    }
    side.max(largest).min(cap)
}

fn pack_group(
    mut textures: Vec<TextureInput>,
    atlas_id: u16,
    page_size: u32,
    default_padding: u8,
    pages: &mut Vec<Page>,
    placements: &mut Vec<Placement>,
    skipped: &mut Vec<String>,
) {
    // Big textures first: the classic shelf-packing heuristic keeps the number
    // of pages down for mod packs with a few huge item sheets.
    textures.sort_by(|a, b| {
        let area_a = u64::from(a.width) * u64::from(a.height);
        let area_b = u64::from(b.width) * u64::from(b.height);
        area_b.cmp(&area_a).then_with(|| a.key.cmp(&b.key))
    });

    let page_size_i = page_size as i32;
    let mut allocator = AtlasAllocator::new(size2(page_size_i, page_size_i));
    let mut pixels = vec![0u8; page_size as usize * page_size as usize * 4];
    let mut dirty = false;

    for texture in textures {
        let padding = if texture.padding == 0 {
            0
        } else {
            default_padding
        };
        let pad = u32::from(padding);
        let slot_w = texture.width.saturating_add(pad * 2);
        let slot_h = texture.height.saturating_add(pad * 2);
        if slot_w == 0 || slot_h == 0 || slot_w > page_size || slot_h > page_size {
            skipped.push(texture.key);
            continue;
        }

        let mut allocation = allocator.allocate(size2(slot_w as i32, slot_h as i32));
        if allocation.is_none() {
            pages.push(Page {
                atlas_id,
                width: page_size,
                height: page_size,
                pixels: std::mem::replace(
                    &mut pixels,
                    vec![0u8; page_size as usize * page_size as usize * 4],
                ),
            });
            allocator = AtlasAllocator::new(size2(page_size_i, page_size_i));
            dirty = false;
            allocation = allocator.allocate(size2(slot_w as i32, slot_h as i32));
        }
        let Some(allocation) = allocation else {
            skipped.push(texture.key);
            continue;
        };

        let page_index = pages.len() as u16;
        let origin_x = allocation.rectangle.min.x as u32 + pad;
        let origin_y = allocation.rectangle.min.y as u32 + pad;
        blit_with_padding(
            &mut pixels,
            page_size,
            origin_x,
            origin_y,
            texture.width,
            texture.height,
            pad,
            &texture.rgba,
        );

        placements.push(Placement {
            key: texture.key,
            atlas_id,
            page: page_index,
            x: origin_x as u16,
            y: origin_y as u16,
            w: texture.width as u16,
            h: texture.height as u16,
            padding,
            animated: texture.animated,
            anim_frame: texture.anim_frame,
        });
        dirty = true;
    }

    if dirty {
        pages.push(Page {
            atlas_id,
            width: page_size,
            height: page_size,
            pixels,
        });
    }
}

fn blit_with_padding(
    page: &mut [u8],
    page_width: u32,
    origin_x: u32,
    origin_y: u32,
    width: u32,
    height: u32,
    padding: u32,
    source: &[u8],
) {
    let page_stride = page_width as usize * 4;
    let source_stride = width as usize * 4;
    for row in 0..height as usize {
        let src_start = row * source_stride;
        let dst_start = (origin_y as usize + row) * page_stride + origin_x as usize * 4;
        if src_start + source_stride <= source.len() && dst_start + source_stride <= page.len() {
            page[dst_start..dst_start + source_stride]
                .copy_from_slice(&source[src_start..src_start + source_stride]);
        }
    }
    if padding == 0 {
        return;
    }

    // Replicate the border so mipmaps and bilinear sampling do not pull in a
    // neighbouring sprite.  This is what the vanilla stitcher does, just with a
    // different rectangle packer.
    for border in 0..padding as usize {
        let top = (origin_y as i64 - 1 - border as i64).max(0) as usize;
        let bottom = (origin_y as usize + height as usize + border).min(page_width as usize - 1);
        let left = (origin_x as i64 - 1 - border as i64).max(0) as usize;
        let right = (origin_x as usize + width as usize + border).min(page_width as usize - 1);

        let first_src = (origin_y as usize * page_stride) + origin_x as usize * 4;
        let last_src =
            ((origin_y as usize + height as usize - 1) * page_stride) + origin_x as usize * 4;
        let row_len = width as usize * 4;
        if first_src + row_len <= page.len()
            && top * page_stride + origin_x as usize * 4 + row_len <= page.len()
        {
            page.copy_within(
                first_src..first_src + row_len,
                top * page_stride + origin_x as usize * 4,
            );
        }
        if last_src + row_len <= page.len()
            && bottom * page_stride + origin_x as usize * 4 + row_len <= page.len()
        {
            page.copy_within(
                last_src..last_src + row_len,
                bottom * page_stride + origin_x as usize * 4,
            );
        }
        for row in top..=bottom {
            let row_start = row * page_stride;
            let left_src = row_start + origin_x as usize * 4;
            let right_src = row_start + (origin_x as usize + width as usize - 1) * 4;
            let left_dst = row_start + left * 4;
            let right_dst = row_start + right * 4;
            if left_src + 4 <= page.len() && left_dst + 4 <= page.len() {
                page.copy_within(left_src..left_src + 4, left_dst);
            }
            if right_src + 4 <= page.len() && right_dst + 4 <= page.len() {
                page.copy_within(right_src..right_src + 4, right_dst);
            }
        }
    }
}

/// The magenta/black checker Minecraft uses for a missing texture.  We reserve
/// one 16x16 slot per atlas page-set so `TextureAtlas.upload` always finds a
/// `missingno` sprite in our `Preparations.regions` map.
pub fn missing_texture(atlas_id: u16) -> TextureInput {
    const SIZE: u32 = 16;
    let mut rgba = vec![0u8; (SIZE * SIZE * 4) as usize];
    for y in 0..SIZE {
        for x in 0..SIZE {
            let magenta = ((x / 8) + (y / 8)) % 2 == 0;
            let index = ((y * SIZE + x) * 4) as usize;
            let (r, g, b, a) = if magenta {
                (255, 0, 255, 255)
            } else {
                (0, 0, 0, 255)
            };
            rgba[index] = r;
            rgba[index + 1] = g;
            rgba[index + 2] = b;
            rgba[index + 3] = a;
        }
    }
    TextureInput {
        key: "minecraft:missingno".to_string(),
        atlas_id,
        width: SIZE,
        height: SIZE,
        rgba,
        padding: 0,
        animated: false,
        anim_frame: None,
    }
}

/// All atlas ids that can contain block/item sprites.  The caller only adds a
/// missing texture for ids that are actually present.
pub fn all_atlas_ids() -> [u16; 4] {
    use crate::fast_cache::format::{ATLAS_BLOCKS, ATLAS_ITEMS, ATLAS_PAINTINGS, ATLAS_PARTICLES};
    [ATLAS_BLOCKS, ATLAS_ITEMS, ATLAS_PARTICLES, ATLAS_PAINTINGS]
}

/// Parallel decode helper used by the baker.  The last tuple member is the
/// optional animation frame size from the `.mcmeta`.
#[allow(clippy::type_complexity)]
pub fn decode_many(
    inputs: Vec<(String, Vec<u8>, u16, u8, bool, Option<(u32, u32)>)>,
) -> (Vec<TextureInput>, Vec<String>) {
    let results: Vec<Result<TextureInput, String>> = inputs
        .into_par_iter()
        .map(|(key, bytes, atlas_id, padding, animated, anim_frame)| {
            decode_png(&bytes, &key, atlas_id, padding, animated, anim_frame)
        })
        .collect();
    let mut decoded = Vec::with_capacity(results.len());
    let mut errors = Vec::new();
    for result in results {
        match result {
            Ok(texture) => decoded.push(texture),
            Err(error) => errors.push(error),
        }
    }
    (decoded, errors)
}
