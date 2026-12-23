//! On-disk format for `base_client.bin` and `mods_patch.bin`.
//!
//! The format is deliberately boring: fixed-size little-endian records, absolute
//! offsets and no pointers.  That makes it safe to `mmap` in Java and read with a
//! single `MappedByteBuffer` without allocating or deserializing anything.
//!
//! ```text
//! 0    .. 64    Header (64 bytes, fixed)
//! 64   .. 80    Page directory header (page_count u32, flags u32, strings_offset u64)
//! 80   .. 80+N*24  Page descriptors (offset u64, length u64, atlas_id u16, pad)
//! ...            padding to 64-byte alignment
//! index_offset .. index_offset + entry_count*64   Index table (Entry, 64 bytes each)
//! strings_offset .. strings_offset + strings_len  UTF-8 resource keys
//! payload        ..                               Atlas pages first, then raw blobs
//! ```

use std::cmp::Ordering;

pub const MAGIC: &[u8; 8] = b"MCFCAST1";
pub const FORMAT_VERSION: u32 = 1;

pub const HEADER_SIZE: usize = 64;
pub const ENTRY_SIZE: usize = 64;
pub const PAGE_DIR_HEADER_SIZE: usize = 16;
pub const PAGE_DESC_SIZE: usize = 24;
pub const PAGE_DIR_OFFSET: usize = HEADER_SIZE;

/// Asset type stored in the low 7 bits.  Bit 7 marks an animated texture.
pub const ASSET_TEXTURE: u8 = 1;
pub const ASSET_MODEL: u8 = 2;
pub const ASSET_SOUND: u8 = 3;
pub const ASSET_JSON: u8 = 4;
pub const ASSET_RAW: u8 = 5;
pub const ASSET_ANIMATED_FLAG: u8 = 0x80;

/// Atlas identifiers used by both sides.  Keep this in sync with
/// `FastCacheReader.AtlasKind` in Java.
pub const ATLAS_BLOCKS: u16 = 1;
pub const ATLAS_ITEMS: u16 = 2;
pub const ATLAS_PARTICLES: u16 = 3;
pub const ATLAS_PAINTINGS: u16 = 4;

#[derive(Clone, Debug)]
pub struct Header {
    pub version: u32,
    pub source_hash: [u8; 32],
    pub entry_count: u32,
    pub index_offset: u64,
    pub atlas_width: u32,
    pub atlas_height: u32,
}

impl Header {
    pub fn new(
        source_hash: [u8; 32],
        entry_count: u32,
        index_offset: u64,
        atlas_width: u32,
        atlas_height: u32,
    ) -> Self {
        Self {
            version: FORMAT_VERSION,
            source_hash,
            entry_count,
            index_offset,
            atlas_width,
            atlas_height,
        }
    }

    pub fn to_bytes(&self) -> [u8; HEADER_SIZE] {
        let mut out = [0u8; HEADER_SIZE];
        out[0..8].copy_from_slice(MAGIC);
        out[8..12].copy_from_slice(&self.version.to_le_bytes());
        out[12..44].copy_from_slice(&self.source_hash);
        out[44..48].copy_from_slice(&self.entry_count.to_le_bytes());
        out[48..56].copy_from_slice(&self.index_offset.to_le_bytes());
        out[56..60].copy_from_slice(&self.atlas_width.to_le_bytes());
        out[60..64].copy_from_slice(&self.atlas_height.to_le_bytes());
        out
    }

    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        if bytes.len() < HEADER_SIZE || &bytes[0..8] != MAGIC {
            return None;
        }
        let version = u32::from_le_bytes(bytes[8..12].try_into().ok()?);
        if version != FORMAT_VERSION {
            return None;
        }
        let mut source_hash = [0u8; 32];
        source_hash.copy_from_slice(&bytes[12..44]);
        Some(Self {
            version,
            source_hash,
            entry_count: u32::from_le_bytes(bytes[44..48].try_into().ok()?),
            index_offset: u64::from_le_bytes(bytes[48..56].try_into().ok()?),
            atlas_width: u32::from_le_bytes(bytes[56..60].try_into().ok()?),
            atlas_height: u32::from_le_bytes(bytes[60..64].try_into().ok()?),
        })
    }
}

#[derive(Clone, Debug)]
pub struct Entry {
    pub hash: u64,
    pub key_offset: u32,
    pub key_len: u16,
    pub payload_offset: u64,
    pub payload_len: u32,
    pub x: u16,
    pub y: u16,
    pub w: u16,
    pub h: u16,
    pub u0: f32,
    pub v0: f32,
    pub u1: f32,
    pub v1: f32,
    pub atlas_id: u16,
    pub page: u16,
    pub asset_type: u8,
    /// One byte of padding used by the atlas packer (0 for raw assets).
    pub padding: u8,
    /// Frame width/height for animated sprites (0 for static textures).  The
    /// atlas only stores the first frame; Java reloads the real animated
    /// `SpriteContents` from the resource manager and uses these to verify the
    /// cached slot size.
    pub anim_w: u16,
    pub anim_h: u16,
}

impl Entry {
    pub fn to_bytes(&self) -> [u8; ENTRY_SIZE] {
        let mut out = [0u8; ENTRY_SIZE];
        out[0..8].copy_from_slice(&self.hash.to_le_bytes());
        out[8..16].copy_from_slice(&self.payload_offset.to_le_bytes());
        out[16..20].copy_from_slice(&self.key_offset.to_le_bytes());
        out[20..24].copy_from_slice(&self.payload_len.to_le_bytes());
        out[24..26].copy_from_slice(&self.x.to_le_bytes());
        out[26..28].copy_from_slice(&self.y.to_le_bytes());
        out[28..30].copy_from_slice(&self.w.to_le_bytes());
        out[30..32].copy_from_slice(&self.h.to_le_bytes());
        out[32..36].copy_from_slice(&self.u0.to_le_bytes());
        out[36..40].copy_from_slice(&self.v0.to_le_bytes());
        out[40..44].copy_from_slice(&self.u1.to_le_bytes());
        out[44..48].copy_from_slice(&self.v1.to_le_bytes());
        out[48..50].copy_from_slice(&self.atlas_id.to_le_bytes());
        out[50..52].copy_from_slice(&self.page.to_le_bytes());
        out[52..54].copy_from_slice(&self.key_len.to_le_bytes());
        out[54] = self.asset_type;
        out[55] = self.padding;
        out[56..58].copy_from_slice(&self.anim_w.to_le_bytes());
        out[58..60].copy_from_slice(&self.anim_h.to_le_bytes());
        out
    }

    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        if bytes.len() < ENTRY_SIZE {
            return None;
        }
        Some(Self {
            hash: u64::from_le_bytes(bytes[0..8].try_into().ok()?),
            payload_offset: u64::from_le_bytes(bytes[8..16].try_into().ok()?),
            key_offset: u32::from_le_bytes(bytes[16..20].try_into().ok()?),
            payload_len: u32::from_le_bytes(bytes[20..24].try_into().ok()?),
            x: u16::from_le_bytes(bytes[24..26].try_into().ok()?),
            y: u16::from_le_bytes(bytes[26..28].try_into().ok()?),
            w: u16::from_le_bytes(bytes[28..30].try_into().ok()?),
            h: u16::from_le_bytes(bytes[30..32].try_into().ok()?),
            u0: f32::from_le_bytes(bytes[32..36].try_into().ok()?),
            v0: f32::from_le_bytes(bytes[36..40].try_into().ok()?),
            u1: f32::from_le_bytes(bytes[40..44].try_into().ok()?),
            v1: f32::from_le_bytes(bytes[44..48].try_into().ok()?),
            atlas_id: u16::from_le_bytes(bytes[48..50].try_into().ok()?),
            page: u16::from_le_bytes(bytes[50..52].try_into().ok()?),
            key_len: u16::from_le_bytes(bytes[52..54].try_into().ok()?),
            asset_type: bytes[54],
            padding: bytes[55],
            anim_w: u16::from_le_bytes(bytes[56..58].try_into().ok()?),
            anim_h: u16::from_le_bytes(bytes[58..60].try_into().ok()?),
        })
    }

    pub fn is_animated(&self) -> bool {
        self.asset_type & ASSET_ANIMATED_FLAG != 0
    }

    pub fn kind(&self) -> u8 {
        self.asset_type & 0x7f
    }
}

impl PartialEq for Entry {
    fn eq(&self, other: &Self) -> bool {
        self.hash == other.hash && self.key_offset == other.key_offset
    }
}

impl Eq for Entry {}

impl PartialOrd for Entry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Entry {
    fn cmp(&self, other: &Self) -> Ordering {
        self.hash
            .cmp(&other.hash)
            .then_with(|| self.key_offset.cmp(&other.key_offset))
    }
}

#[derive(Clone, Copy, Debug)]
pub struct PageDesc {
    pub offset: u64,
    pub length: u64,
    /// Which Minecraft atlas this page belongs to.  Pages are never shared
    /// between atlases, so each `TextureAtlas` uploads exactly its own pages.
    pub atlas_id: u16,
}

impl PageDesc {
    pub fn to_bytes(self) -> [u8; PAGE_DESC_SIZE] {
        let mut out = [0u8; PAGE_DESC_SIZE];
        out[0..8].copy_from_slice(&self.offset.to_le_bytes());
        out[8..16].copy_from_slice(&self.length.to_le_bytes());
        out[16..18].copy_from_slice(&self.atlas_id.to_le_bytes());
        out
    }

    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        if bytes.len() < PAGE_DESC_SIZE {
            return None;
        }
        Some(Self {
            offset: u64::from_le_bytes(bytes[0..8].try_into().ok()?),
            length: u64::from_le_bytes(bytes[8..16].try_into().ok()?),
            atlas_id: u16::from_le_bytes(bytes[16..18].try_into().ok()?),
        })
    }
}

#[inline]
pub fn align_up(value: usize, alignment: usize) -> usize {
    debug_assert!(alignment.is_power_of_two());
    (value + alignment - 1) & !(alignment - 1)
}

/// FNV-1a 64.  It is not cryptographic and does not need to be: the SHA-256
/// header protects the whole file, while FNV keeps the index lookup branch-free.
#[inline]
pub fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_roundtrip() {
        let header = Header::new([7u8; 32], 12, 345, 4096, 4096);
        let bytes = header.to_bytes();
        let parsed = Header::from_bytes(&bytes).expect("valid header");
        assert_eq!(parsed.entry_count, 12);
        assert_eq!(parsed.index_offset, 345);
        assert_eq!(parsed.atlas_width, 4096);
    }

    #[test]
    fn entry_roundtrip() {
        let entry = Entry {
            hash: 42,
            key_offset: 7,
            key_len: 9,
            payload_offset: 1234,
            payload_len: 99,
            x: 1,
            y: 2,
            w: 3,
            h: 4,
            u0: 0.1,
            v0: 0.2,
            u1: 0.3,
            v1: 0.4,
            atlas_id: ATLAS_BLOCKS,
            page: 0,
            asset_type: ASSET_TEXTURE | ASSET_ANIMATED_FLAG,
            padding: 1,
            anim_w: 16,
            anim_h: 16,
        };
        let parsed = Entry::from_bytes(&entry.to_bytes()).expect("valid entry");
        assert_eq!(parsed.hash, 42);
        assert!(parsed.is_animated());
        assert_eq!(parsed.kind(), ASSET_TEXTURE);
        assert_eq!(parsed.anim_h, 16);
    }
}
