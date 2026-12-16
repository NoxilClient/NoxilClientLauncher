//! A skin editor: choose a part of the body, choose one face of it, paint on a
//! zoomed pixel grid, then save a 64x64 PNG that Minecraft reads.

use std::path::Path;

/// Skins are always 64x64 pixels.
pub const SIZE: usize = 64;

/// One face of one part: its place on the skin file.
#[derive(Clone, Copy)]
pub struct FaceInfo {
    pub name: &'static str,
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

/// One part of the model, with the six faces in this order:
/// front, back, right, left, top, bottom.
#[derive(Clone, Copy)]
pub struct PartInfo {
    pub name: &'static str,
    pub faces: [FaceInfo; 6],
}

const fn face(name: &'static str, x: u32, y: u32, w: u32, h: u32) -> FaceInfo {
    FaceInfo { name, x, y, w, h }
}

/// The layout of the classic 64x64 skin.
pub const PARTS: [PartInfo; 6] = [
    PartInfo {
        name: "Head",
        faces: [
            face("Front", 8, 8, 8, 8),
            face("Back", 24, 8, 8, 8),
            face("Right", 0, 8, 8, 8),
            face("Left", 16, 8, 8, 8),
            face("Top", 8, 0, 8, 8),
            face("Bottom", 16, 0, 8, 8),
        ],
    },
    PartInfo {
        name: "Body",
        faces: [
            face("Front", 20, 20, 8, 12),
            face("Back", 32, 20, 8, 12),
            face("Right", 16, 20, 4, 12),
            face("Left", 28, 20, 4, 12),
            face("Top", 20, 16, 8, 4),
            face("Bottom", 28, 16, 8, 4),
        ],
    },
    PartInfo {
        name: "Right arm",
        faces: [
            face("Front", 44, 20, 4, 12),
            face("Back", 52, 20, 4, 12),
            face("Right", 40, 20, 4, 12),
            face("Left", 48, 20, 4, 12),
            face("Top", 44, 16, 4, 4),
            face("Bottom", 48, 16, 4, 4),
        ],
    },
    PartInfo {
        name: "Left arm",
        faces: [
            face("Front", 36, 52, 4, 12),
            face("Back", 44, 52, 4, 12),
            face("Right", 32, 52, 4, 12),
            face("Left", 40, 52, 4, 12),
            face("Top", 36, 48, 4, 4),
            face("Bottom", 40, 48, 4, 4),
        ],
    },
    PartInfo {
        name: "Right leg",
        faces: [
            face("Front", 4, 20, 4, 12),
            face("Back", 12, 20, 4, 12),
            face("Right", 0, 20, 4, 12),
            face("Left", 8, 20, 4, 12),
            face("Top", 4, 16, 4, 4),
            face("Bottom", 8, 16, 4, 4),
        ],
    },
    PartInfo {
        name: "Left leg",
        faces: [
            face("Front", 20, 52, 4, 12),
            face("Back", 28, 52, 4, 12),
            face("Right", 16, 52, 4, 12),
            face("Left", 24, 52, 4, 12),
            face("Top", 20, 48, 4, 4),
            face("Bottom", 24, 48, 4, 4),
        ],
    },
];

/// The paint, the pencil and the face in view.
pub struct SkinEditor {
    pub pixels: Vec<[u8; 4]>,
    pub color: [u8; 3],
    pub brush: i32,
    pub part: usize,
    pub face: usize,
    pub clipboard: Option<(u32, u32, Vec<[u8; 4]>)>,
}

impl Default for SkinEditor {
    fn default() -> Self {
        Self {
            // Blank and clear: what you do not paint stays transparent, so a
            // fresh canvas never hides the skin you already wear.
            pixels: vec![[0u8, 0, 0, 0]; SIZE * SIZE],
            color: [235, 235, 245],
            brush: 1,
            part: 0,
            face: 0,
            clipboard: None,
        }
    }
}

impl SkinEditor {
    /// Load a picture into the canvas, as the base to paint on.
    pub fn from_image(&mut self, image: &image::RgbaImage) {
        let mut fresh = vec![[0u8, 0, 0, 0]; SIZE * SIZE];
        for y in 0..SIZE.min(image.height() as usize) {
            for x in 0..SIZE.min(image.width() as usize) {
                let pixel = image.get_pixel(x as u32, y as u32);
                // Preserve alpha exactly: transparent outer layers are part of
                // valid Minecraft skins and must not turn into opaque pixels.
                fresh[y * SIZE + x] = [pixel[0], pixel[1], pixel[2], pixel[3]];
            }
        }

        // Legacy 64x32 skins store only the right arm and leg. The editor
        // writes modern 64x64 skins, so copy those textures into the left-limb
        // slots too; otherwise applying an edited old skin makes the left side
        // of the character disappear.
        if image.width() >= SIZE as u32 && image.height() == 32 {
            for y in 0..16usize {
                for x in 0..16usize {
                    fresh[(48 + y) * SIZE + 32 + x] = fresh[(16 + y) * SIZE + 40 + x];
                    fresh[(48 + y) * SIZE + 16 + x] = fresh[(16 + y) * SIZE + x];
                }
            }
        }
        self.pixels = fresh;
    }

    /// The face in view.
    pub fn current(&self) -> &'static FaceInfo {
        &PARTS[self.part.min(PARTS.len() - 1)].faces[self.face.min(5)]
    }

    pub fn texel(&self, x: u32, y: u32) -> [u8; 4] {
        if x >= SIZE as u32 || y >= SIZE as u32 {
            return [0, 0, 0, 0];
        }
        self.pixels[y as usize * SIZE + x as usize]
    }

    /// Paint at a point of the face, in face pixels.
    pub fn paint_face(&mut self, fx: u32, fy: u32) {
        let face = self.current();
        if fx >= face.w || fy >= face.h {
            return;
        }
        let half = (self.brush.max(1) as u32 - 1) / 2;
        for dy in 0..(half * 2 + 1) {
            for dx in 0..(half * 2 + 1) {
                let x = fx.wrapping_add(dx).wrapping_sub(half);
                let y = fy.wrapping_add(dy).wrapping_sub(half);
                if x >= face.w || y >= face.h {
                    continue;
                }
                let tx = face.x + x;
                let ty = face.y + y;
                let index = ty as usize * SIZE + tx as usize;
                self.pixels[index] = [self.color[0], self.color[1], self.color[2], 255];
            }
        }
    }

    /// Take the whole face away, to paste it on another one.
    pub fn copy(&mut self) {
        let face = self.current();
        let mut out = Vec::with_capacity((face.w * face.h) as usize);
        for y in 0..face.h {
            for x in 0..face.w {
                out.push(self.texel(face.x + x, face.y + y));
            }
        }
        self.clipboard = Some((face.w, face.h, out));
    }

    /// Put the copied pixels on this face, centred when the sizes differ.
    pub fn paste(&mut self) {
        let Some((width, height, pixels)) = self.clipboard.clone() else {
            return;
        };
        let face = self.current();
        for y in 0..face.h {
            for x in 0..face.w {
                let sx = x.min(width.saturating_sub(1));
                let sy = y.min(height.saturating_sub(1));
                if x >= width || y >= height {
                    continue;
                }
                let index = (face.y + y) as usize * SIZE + (face.x + x) as usize;
                self.pixels[index] = pixels[(sy * width + sx) as usize];
            }
        }
    }

    /// Fill the whole 64x64 file, the quickest base for a new skin.
    pub fn fill_all(&mut self) {
        for pixel in self.pixels.iter_mut() {
            *pixel = [self.color[0], self.color[1], self.color[2], 255];
        }
    }

    /// Fill the face with the pencil colour.
    pub fn fill(&mut self) {
        let face = self.current();
        for y in 0..face.h {
            for x in 0..face.w {
                let index = (face.y + y) as usize * SIZE + (face.x + x) as usize;
                self.pixels[index] = [self.color[0], self.color[1], self.color[2], 255];
            }
        }
    }

    /// Erase the face: pixels become clear again.
    pub fn clear(&mut self) {
        let face = self.current();
        for y in 0..face.h {
            for x in 0..face.w {
                let index = (face.y + y) as usize * SIZE + (face.x + x) as usize;
                self.pixels[index] = [0, 0, 0, 0];
            }
        }
    }

    /// A 64x64 PNG that Minecraft reads.
    pub fn save(&self, path: &Path) -> Result<(), String> {
        let bytes: Vec<u8> = self.pixels.iter().flatten().copied().collect();
        let image = image::RgbaImage::from_raw(SIZE as u32, SIZE as u32, bytes)
            .ok_or_else(|| "bad canvas".to_string())?;
        image.save(path).map_err(|error| error.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A painted pixel must land on the right place of the saved file.
    #[test]
    fn painted_pixel_reaches_the_png() {
        let mut editor = SkinEditor::default();
        editor.part = 0;
        editor.face = 0;
        editor.color = [255, 0, 0];
        editor.paint_face(0, 0);
        let path = std::env::temp_dir().join("noxil-skin-test.png");
        editor.save(&path).expect("save");
        let loaded = image::open(&path).expect("open").to_rgba8();
        assert_eq!(loaded.dimensions(), (64, 64));
        // The head front face starts at 8,8 on the skin file.
        let pixel = loaded.get_pixel(8, 8);
        assert_eq!([pixel[0], pixel[1], pixel[2], pixel[3]], [255, 0, 0, 255]);
        // Untouched pixels stay clear.
        assert_eq!(loaded.get_pixel(0, 0)[3], 0);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn loading_legacy_skin_copies_limbs_into_modern_slots() {
        let mut legacy = image::RgbaImage::from_pixel(64, 32, image::Rgba([0, 0, 0, 0]));
        legacy.put_pixel(40, 16, image::Rgba([220, 30, 40, 255]));
        legacy.put_pixel(0, 16, image::Rgba([30, 220, 40, 255]));
        let mut editor = SkinEditor::default();
        editor.from_image(&legacy);

        assert_eq!(editor.texel(40, 16), [220, 30, 40, 255]);
        assert_eq!(editor.texel(32, 48), [220, 30, 40, 255]);
        assert_eq!(editor.texel(0, 16), [30, 220, 40, 255]);
        assert_eq!(editor.texel(16, 48), [30, 220, 40, 255]);
    }

    #[test]
    fn loading_and_saving_preserves_transparent_skin_pixels() {
        let mut original = image::RgbaImage::from_pixel(64, 64, image::Rgba([20, 40, 60, 255]));
        original.put_pixel(0, 0, image::Rgba([220, 10, 30, 0]));
        original.put_pixel(1, 0, image::Rgba([80, 90, 100, 96]));
        let mut editor = SkinEditor::default();
        editor.from_image(&original);
        let path = std::env::temp_dir().join("noxil-skin-alpha-test.png");
        editor.save(&path).expect("save");
        let loaded = image::open(&path).expect("open").to_rgba8();
        assert_eq!(loaded.get_pixel(0, 0), &image::Rgba([220, 10, 30, 0]));
        assert_eq!(loaded.get_pixel(1, 0), &image::Rgba([80, 90, 100, 96]));
        assert_eq!(loaded.get_pixel(8, 8), &image::Rgba([20, 40, 60, 255]));
        let _ = std::fs::remove_file(&path);
    }
}
