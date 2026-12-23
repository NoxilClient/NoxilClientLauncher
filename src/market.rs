//! Noxil Marketplace: community capes bought and sold with Noxil Coins.
//!
//! HTTP client for the `minecraft-backend` market endpoints, plus the state
//! of the 64x32 cape editor (draw, erase, picker, mirror, undo, PNG upload).

use super::*;
use serde::Deserialize;
use std::io::Cursor;
use std::sync::mpsc::{Receiver, Sender};
use std::time::Duration;

/// Owner account (TTMMario): only this UUID receives review requests.
pub const ADMIN_UUID: &str = "3279e69c353a47669267f9e58533b6d6";
/// Cape atlas: FRONT on the left half, BACK on the right half. Each half has
/// the real cape proportions of Minecraft (10:16) so the texture is never
/// stretched in game. 160x256 keeps uploaded photos smooth instead of blocky.
pub const CAPE_HALF_W: usize = 160;
// Standard Minecraft cape (10:16): ends at the knees, never below them.
pub const CAPE_HALF_H: usize = 256;
pub const CAPE_W: usize = CAPE_HALF_W * 2;
pub const CAPE_H: usize = CAPE_HALF_H;

// Animated GIF capes: a vertical filmstrip PNG, 80 px wide and 176 px tall
// per frame (same 10:22 ratio as the cape), one frame after another. A small
// text marker appended after the PNG IEND chunk carries the frame delay in
// milliseconds (PNG decoders ignore trailing bytes).
pub const ANIM_W: usize = 80;
pub const ANIM_FRAME_H: usize = 128;
pub const LEGACY_ANIM_FRAME_H: usize = 176;
pub const ANIM_MAX_FRAMES: usize = 24;
pub const ANIM_MIN_FRAMES: usize = 2;
pub const ANIM_DELAY_MARKER: &str = "\nNOXILMS=";
/// Largest animated PNG we send (the backend accepts up to 1.5 MiB).
pub const ANIM_MAX_BYTES: usize = 1_400_000;

#[derive(Clone)]
pub struct CapeAnim {
    /// ANIM_W x ANIM_FRAME_H RGBA per frame.
    pub frames: Vec<Vec<u8>>,
    pub delay_ms: u32,
}

pub fn clean_uuid(value: &str) -> String {
    value.trim().replace('-', "").to_lowercase()
}

pub fn is_admin(uuid: &str) -> bool {
    clean_uuid(uuid) == ADMIN_UUID
}

#[derive(Clone, Default, Deserialize)]
pub struct Listing {
    #[serde(default)]
    pub id: u64,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub author: String,
    #[serde(rename = "authorUuid", default)]
    pub author_uuid: String,
    #[serde(default)]
    pub price: u32,
    #[serde(default)]
    pub png: String,
}

#[derive(Clone, Default, Deserialize)]
pub struct Submission {
    #[serde(default)]
    pub id: u64,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub author: String,
    #[serde(rename = "authorUuid", default)]
    pub author_uuid: String,
    #[serde(default)]
    pub price: u32,
    #[serde(default)]
    pub png: String,
    #[serde(default)]
    pub status: String,
    #[serde(rename = "reviewReason", default)]
    pub review_reason: String,
}

#[derive(Clone, Default, Deserialize)]
pub struct MarketState {
    #[serde(default)]
    pub ok: bool,
    #[serde(default)]
    pub coins: u64,
    #[serde(default)]
    pub admin: bool,
    #[serde(default)]
    pub listings: Vec<Listing>,
    #[serde(default)]
    pub owned: Vec<u64>,
    #[serde(default)]
    pub equipped: Option<u64>,
    #[serde(default)]
    pub submissions: Vec<Submission>,
    #[serde(default)]
    pub pending: Vec<Submission>,
}

impl MarketState {
    fn owns(&self, id: u64, uuid: &str) -> bool {
        self.owned.contains(&id)
            || self
                .listings
                .iter()
                .any(|l| l.id == id && clean_uuid(&l.author_uuid) == uuid)
    }
}

// ------------------------------------------------------------- transport ----

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(30))
        .user_agent("NoxilLauncher/1.0")
        .build()
}

pub fn api_url(path: &str) -> String {
    format!(
        "{}/market/{}",
        friends::backend().trim_end_matches('/'),
        path.trim_start_matches('/')
    )
}

fn server_error(body: &str, fallback: String) -> String {
    if let Ok(value) = serde_json::from_str::<serde_json::Value>(body) {
        if let Some(message) = value.get("error").and_then(|v| v.as_str()) {
            if !message.is_empty() {
                return message.to_string();
            }
        }
    }
    fallback
}

fn describe(error: ureq::Error) -> String {
    match error {
        ureq::Error::Status(code, response) => {
            let body = response.into_string().unwrap_or_default();
            server_error(&body, format!("HTTP {}", code))
        }
        ureq::Error::Transport(transport) => format!("network error: {}", transport),
    }
}

fn post_action(path: &str, body: &serde_json::Value) -> Result<(), String> {
    let text = body.to_string();
    let response = agent()
        .post(&api_url(path))
        .set("Content-Type", "application/json")
        .send_string(&text)
        .map_err(describe)?;
    let _ = response.into_string();
    Ok(())
}

pub fn fetch_state(uuid: &str) -> Result<MarketState, String> {
    let url = api_url(&format!("state/{}", clean_uuid(uuid)));
    let text = agent()
        .get(&url)
        .call()
        .map_err(describe)?
        .into_string()
        .map_err(|e| format!("read body: {}", e))?;
    serde_json::from_str::<MarketState>(&text).map_err(|e| format!("parse: {}", e))
}

// ------------------------------------------------------------- messages -----

#[derive(Clone)]
pub enum CapeSync {
    None,
    Write(Vec<u8>),
    Clear,
}

pub enum MarketMsg {
    Updated {
        state: Option<MarketState>,
        notice: Option<String>,
        error: Option<String>,
        cape: CapeSync,
    },
}

pub fn spawn_refresh(tx: Sender<MarketMsg>, uuid: String) {
    std::thread::spawn(move || {
        let (state, error) = match fetch_state(&uuid) {
            Ok(state) => (Some(state), None),
            Err(e) => (None, Some(e)),
        };
        let _ = tx.send(MarketMsg::Updated {
            state,
            notice: None,
            error,
            cape: CapeSync::None,
        });
    });
}

pub fn spawn_submit(
    tx: Sender<MarketMsg>,
    uuid: String,
    username: String,
    name: String,
    price: u32,
    png_b64: String,
) {
    std::thread::spawn(move || {
        let body = serde_json::json!({
            "uuid": uuid, "username": username, "name": name, "price": price, "png": png_b64,
        });
        let mut state = None;
        let mut notice = None;
        let mut error = None;
        match post_action("submit", &body) {
            Ok(()) => {
                notice = Some("Cape submitted for TTMMario's review".to_string());
                match fetch_state(&uuid) {
                    Ok(s) => state = Some(s),
                    Err(e) => error = Some(e),
                }
            }
            Err(e) => error = Some(e),
        }
        let _ = tx.send(MarketMsg::Updated {
            state,
            notice,
            error,
            cape: CapeSync::None,
        });
    });
}

pub fn spawn_buy(
    tx: Sender<MarketMsg>,
    uuid: String,
    cape_id: u64,
    png: Option<Vec<u8>>,
) {
    std::thread::spawn(move || {
        let body = serde_json::json!({ "uuid": uuid, "capeId": cape_id });
        let equip_body = serde_json::json!({ "uuid": uuid, "capeId": cape_id });
        let mut state = None;
        let mut notice = None;
        let mut error = None;
        let mut cape = CapeSync::None;
        match post_action("buy", &body) {
            Ok(()) => {
                // Buying a cape also tells the server to equip it and gives it to the game.
                match post_action("equip", &equip_body) {
                    Ok(()) => {
                        notice = Some("Cape purchased and equipped: it will appear in game".to_string());
                        if let Some(bytes) = png {
                            cape = CapeSync::Write(bytes);
                        }
                    }
                    Err(e) => {
                        notice = Some("Cape purchased".to_string());
                        error = Some(e);
                    }
                }
                match fetch_state(&uuid) {
                    Ok(s) => state = Some(s),
                    Err(e) => error = Some(e),
                }
            }
            Err(e) => error = Some(e),
        }
        let _ = tx.send(MarketMsg::Updated {
            state,
            notice,
            error,
            cape,
        });
    });
}

pub fn spawn_equip(
    tx: Sender<MarketMsg>,
    uuid: String,
    cape_id: u64,
    png: Option<Vec<u8>>,
) {
    std::thread::spawn(move || {
        let body = serde_json::json!({ "uuid": uuid, "capeId": cape_id });
        let mut state = None;
        let mut notice = None;
        let mut error = None;
        let mut cape = CapeSync::None;
        match post_action("equip", &body) {
            Ok(()) => {
                if cape_id == 0 {
                    notice = Some("Cape removed".to_string());
                    cape = CapeSync::Clear;
                } else {
                    notice = Some("Cape equipped: it will appear in game".to_string());
                    if let Some(bytes) = png {
                        cape = CapeSync::Write(bytes);
                    }
                }
                match fetch_state(&uuid) {
                    Ok(s) => state = Some(s),
                    Err(e) => error = Some(e),
                }
            }
            Err(e) => error = Some(e),
        }
        let _ = tx.send(MarketMsg::Updated {
            state,
            notice,
            error,
            cape,
        });
    });
}

pub fn spawn_delete(tx: Sender<MarketMsg>, uuid: String, cape_id: u64) {
    std::thread::spawn(move || {
        let body = serde_json::json!({ "uuid": uuid, "capeId": cape_id });
        let mut state = None;
        let mut notice = None;
        let mut error = None;
        match post_action("delete", &body) {
            Ok(()) => {
                notice = Some("Cape removed from the marketplace".to_string());
                match fetch_state(&uuid) {
                    Ok(s) => state = Some(s),
                    Err(e) => error = Some(e),
                }
            }
            Err(e) => error = Some(e),
        }
        let _ = tx.send(MarketMsg::Updated {
            state,
            notice,
            error,
            cape: CapeSync::None,
        });
    });
}

pub fn spawn_review(
    tx: Sender<MarketMsg>,
    admin_uuid: String,
    cape_id: u64,
    approve: bool,
    reason: String,
) {
    std::thread::spawn(move || {
        let body = serde_json::json!({
            "adminUuid": admin_uuid, "id": cape_id, "approve": approve, "reason": reason,
        });
        let mut state = None;
        let mut notice = None;
        let mut error = None;
        match post_action("review", &body) {
            Ok(()) => {
                notice = Some(if approve {
                    "Cape approved: it is now in the marketplace".to_string()
                } else {
                    "Cape rejected: the reason was sent to the author".to_string()
                });
                match fetch_state(&admin_uuid) {
                    Ok(s) => state = Some(s),
                    Err(e) => error = Some(e),
                }
            }
            Err(e) => error = Some(e),
        }
        let _ = tx.send(MarketMsg::Updated {
            state,
            notice,
            error,
            cape: CapeSync::None,
        });
    });
}

// ------------------------------------------------------------- base64 ------

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn b64_encode(data: &[u8]) -> String {
    let mut out = String::with_capacity((data.len() + 2) / 3 * 4);
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = *chunk.get(1).unwrap_or(&0) as u32;
        let b2 = *chunk.get(2).unwrap_or(&0) as u32;
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(B64[((triple >> 18) & 63) as usize] as char);
        out.push(B64[((triple >> 12) & 63) as usize] as char);
        if chunk.len() > 1 {
            out.push(B64[((triple >> 6) & 63) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(B64[(triple & 63) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

pub fn b64_decode(text: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(text.len() * 3 / 4);
    let mut buffer: u32 = 0;
    let mut bits = 0u32;
    for byte in text.bytes() {
        let value = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            b'=' | b'\n' | b'\r' | b' ' | b'\t' => continue,
            _ => return None,
        } as u32;
        buffer = (buffer << 6) | value;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(((buffer >> bits) & 0xFF) as u8);
        }
    }
    Some(out)
}

// ------------------------------------------------------------- PNG ---------

pub fn encode_cape_png(w: usize, h: usize, pixels: Vec<u8>) -> Option<Vec<u8>> {
    let image = image::RgbaImage::from_raw(w as u32, h as u32, pixels)?;
    let mut out = Vec::new();
    image::DynamicImage::ImageRgba8(image)
        .write_to(&mut Cursor::new(&mut out), image::ImageFormat::Png)
        .ok()?;
    Some(out)
}

pub fn cape_png(pixels: &[u8]) -> Option<Vec<u8>> {
    encode_cape_png(CAPE_W, CAPE_H, pixels.to_vec())
}

/// Decodes any PNG into RGBA bytes with its real width and height.
pub fn png_image(bytes: &[u8]) -> Option<(Vec<u8>, usize, usize)> {
    let decoded = image::load_from_memory(bytes).ok()?.to_rgba8();
    let w = decoded.width() as usize;
    let h = decoded.height() as usize;
    Some((decoded.into_raw(), w, h))
}

/// Texture pixels for previews: animated filmstrip PNGs show their first
/// frame in the 320x352 atlas layout (FRONT and BACK), static PNGs are
/// returned as they are.
pub fn texture_image(bytes: &[u8]) -> Option<(Vec<u8>, usize, usize)> {
    let (pixels, w, h) = png_image(bytes)?;
    // Animated filmstrip: first frame as a single design preview.
    let anim_frame = if w == ANIM_W && h >= ANIM_FRAME_H * ANIM_MIN_FRAMES && h % ANIM_FRAME_H == 0 {
        Some(ANIM_FRAME_H)
    } else if w == ANIM_W && h >= LEGACY_ANIM_FRAME_H * ANIM_MIN_FRAMES && h % LEGACY_ANIM_FRAME_H == 0 {
        Some(LEGACY_ANIM_FRAME_H)
    } else {
        None
    };
    if let Some(fh) = anim_frame {
        let first = &pixels[..ANIM_W * fh * 4];
        let src = image::RgbaImage::from_raw(ANIM_W as u32, fh as u32, first.to_vec())?;
        let design = image::imageops::resize(&src, CAPE_HALF_W as u32, CAPE_HALF_H as u32, image::imageops::FilterType::Lanczos3);
        return Some((design.into_raw(), CAPE_HALF_W, CAPE_HALF_H));
    }
    // Atlas PNG (FRONT left, BACK right): preview shows only the BACK half,
    // so the logo appears once instead of two cut halves.
    if w >= CAPE_HALF_W * 2 {
        let src = image::RgbaImage::from_raw(w as u32, h as u32, pixels)?;
        let half = src.width() / 2;
        let crop = image::imageops::crop_imm(&src, half, 0, half, src.height()).to_image();
        let design = image::imageops::resize(&crop, CAPE_HALF_W as u32, CAPE_HALF_H as u32, image::imageops::FilterType::Lanczos3);
        return Some((design.into_raw(), CAPE_HALF_W, CAPE_HALF_H));
    }
    Some((pixels, w, h))
}

/// Background color for the empty space around a fitted picture.
const CAPE_FIT_BG: image::Rgba<u8> = image::Rgba([9, 23, 48, 255]);

/// Fits any picture inside the w:h cape shape without cutting it: the whole
/// image is scaled down (or up) with its aspect ratio kept, centered on a
/// w x h RGBA canvas. The leftover area gets a dark cape background, so the
/// uploaded PNG/GIF is always fully visible on the cape.
fn cover_design(img: &image::RgbaImage, w: usize, h: usize) -> Vec<u8> {
    let (iw, ih) = (img.width().max(1), img.height().max(1));
    let target_ratio = w as f32 / h as f32;
    let ratio = iw as f32 / ih as f32;
    let (nw, nh) = if ratio > target_ratio {
        (
            w as u32,
            ((w as f32 / ratio).round().max(1.0) as u32).min(h as u32),
        )
    } else {
        (
            ((h as f32 * ratio).round().max(1.0) as u32).min(w as u32),
            h as u32,
        )
    };
    let resized = image::imageops::resize(img, nw, nh, image::imageops::FilterType::Lanczos3);
    let mut canvas = image::RgbaImage::from_pixel(w as u32, h as u32, CAPE_FIT_BG);
    let ox = ((w as u32).saturating_sub(nw)) / 2;
    let oy = ((h as u32).saturating_sub(nh)) / 2;
    image::imageops::overlay(&mut canvas, &resized, ox as i64, oy as i64);
    canvas.into_raw()
}

/// Copies a design (dw x dh) into the 320x352 cape atlas: scaled to 160x352
/// and repeated in both halves (FRONT and BACK).
fn atlas_from_design(pixels: &[u8], dw: usize, dh: usize) -> Option<Vec<u8>> {
    let design = if dw == CAPE_HALF_W && dh == CAPE_HALF_H {
        image::RgbaImage::from_raw(dw as u32, dh as u32, pixels.to_vec())?
    } else {
        let src = image::RgbaImage::from_raw(dw as u32, dh as u32, pixels.to_vec())?;
        image::imageops::resize(
            &src,
            CAPE_HALF_W as u32,
            CAPE_HALF_H as u32,
            image::imageops::FilterType::Lanczos3,
        )
    };
    let src = design.as_raw();
    let mut atlas = vec![0u8; CAPE_W * CAPE_H * 4];
    for y in 0..CAPE_HALF_H {
        for x in 0..CAPE_HALF_W {
            let s = (y * CAPE_HALF_W + x) * 4;
            for half in 0..2 {
                let d = (y * CAPE_W + half * CAPE_HALF_W + x) * 4;
                atlas[d..d + 4].copy_from_slice(&src[s..s + 4]);
            }
        }
    }
    Some(atlas)
}

/// Converts an uploaded PNG/JPG/WebP (or the first GIF frame) into a cape
/// atlas: the picture is scaled to fit the whole 10:22 cape shape (centered,
/// no cropping, dark margins) and copied into both halves (FRONT and BACK).
pub fn upload_pixels(bytes: &[u8]) -> Option<Vec<u8>> {
    let decoded = image::load_from_memory(bytes).ok()?.to_rgba8();
    let design = cover_design(&decoded, CAPE_HALF_W, CAPE_HALF_H);
    atlas_from_design(&design, CAPE_HALF_W, CAPE_HALF_H)
}

fn push_anim_frames<I>(iter: I, frames: &mut Vec<image::RgbaImage>, delays: &mut Vec<u64>) -> Option<()>
where
    I: Iterator<Item = image::ImageResult<image::Frame>>,
{
    // An animation can have hundreds of frames: 240 is plenty for sampling.
    for frame in iter.take(240) {
        let frame = frame.ok()?;
        let (num, den) = frame.delay().numer_denom_ms();
        let ms = if den == 0 { 100 } else { (num as u64 / den as u64).max(10) };
        frames.push(frame.into_buffer());
        delays.push(ms);
    }
    Some(())
}

/// Decodes every frame of an animated GIF or WebP (checked by file content,
/// not by extension: many "GIF" downloads are really animated WebP files)
/// with its delay in milliseconds. Returns None for static images.
fn decode_gif_frames(bytes: &[u8]) -> Option<(Vec<image::RgbaImage>, Vec<u64>)> {
    use image::AnimationDecoder;
    let is_gif = bytes.starts_with(b"GIF8");
    let is_webp = bytes.len() > 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP";
    let mut frames = Vec::new();
    let mut delays = Vec::new();
    if is_gif {
        let decoder = image::codecs::gif::GifDecoder::new(Cursor::new(bytes)).ok()?;
        push_anim_frames(decoder.into_frames(), &mut frames, &mut delays)?;
    } else if is_webp {
        let decoder = image::codecs::webp::WebPDecoder::new(Cursor::new(bytes)).ok()?;
        push_anim_frames(decoder.into_frames(), &mut frames, &mut delays)?;
    } else {
        return None;
    }
    Some((frames, delays))
}

/// Builds the filmstrip PNG (+ delay marker) for an animated cape.
pub fn cape_anim_png(anim: &CapeAnim) -> Option<Vec<u8>> {
    let k = anim.frames.len();
    if k < ANIM_MIN_FRAMES {
        return None;
    }
    let mut strip = Vec::with_capacity(ANIM_W * ANIM_FRAME_H * 4 * k);
    for frame in &anim.frames {
        if frame.len() != ANIM_W * ANIM_FRAME_H * 4 {
            return None;
        }
        strip.extend_from_slice(frame);
    }
    let mut png = encode_cape_png(ANIM_W, ANIM_FRAME_H * k, strip)?;
    png.extend_from_slice(format!("{}{}", ANIM_DELAY_MARKER, anim.delay_ms).as_bytes());
    Some(png)
}

/// Turns an uploaded file into cape atlas pixels (frame 0, for the editor)
/// plus, when it is a GIF with two or more frames, the animated frames.
pub fn upload_cape(bytes: &[u8]) -> Option<(Vec<u8>, Option<CapeAnim>)> {
    {
        if let Some((frames, delays)) = decode_gif_frames(bytes) {
            let n = frames.len();
            if n >= ANIM_MIN_FRAMES {
                let total: u64 = delays.iter().sum::<u64>().max(1);
                let first = cover_design(&frames[0], ANIM_W, ANIM_FRAME_H);
                let max_k = ANIM_MAX_FRAMES.min(n);
                for k in (ANIM_MIN_FRAMES..=max_k).rev() {
                    let mut picked: Vec<Vec<u8>> = Vec::with_capacity(k);
                    picked.push(first.clone());
                    for i in 1..k {
                        picked.push(cover_design(&frames[i * n / k], ANIM_W, ANIM_FRAME_H));
                    }
                    let delay = (total / k as u64).clamp(40, 250) as u32;
                    let anim = CapeAnim {
                        frames: picked,
                        delay_ms: delay,
                    };
                    if let Some(png) = cape_anim_png(&anim) {
                        if png.len() <= ANIM_MAX_BYTES || k == ANIM_MIN_FRAMES {
                            let atlas = atlas_from_design(&first, ANIM_W, ANIM_FRAME_H)?;
                            return Some((atlas, Some(anim)));
                        }
                    }
                }
            }
        }
    }
    Some((upload_pixels(bytes)?, None))
}

pub fn cape_texture(
    ctx: &egui::Context,
    key: &str,
    pixels: &[u8],
    w: usize,
    h: usize,
) -> egui::TextureHandle {
    let image = egui::ColorImage::from_rgba_unmultiplied([w, h], pixels);
    ctx.load_texture(key.to_string(), image, egui::TextureOptions::LINEAR)
}

// ------------------------------------------------------------- editor ------

pub struct CapeEditor {
    pub pixels: Vec<u8>,
    pub tool: usize, // 0 brush, 1 eraser, 2 picker
    pub color: [u8; 3],
    pub brush: usize,
    pub mirror: bool,
    pub name: String,
    pub price: String,
    pub undo: Vec<Vec<u8>>,
    pub redo: Vec<Vec<u8>>,
    pub uploaded_name: String,
    /// Animated frames when the uploaded file was an animated GIF.
    pub anim: Option<CapeAnim>,
    pub tex: Option<egui::TextureHandle>,
    pub dirty: bool,
    pub stroke_active: bool,
    pub stroke_started: bool,
}

impl CapeEditor {
    pub fn new() -> Self {
        let mut pixels = vec![0u8; CAPE_W * CAPE_H * 4];
        // Starter template: violet gradient on both FRONT and BACK panels
        // with a bright diagonal seam, so the preview is never empty.
        for y in 0..CAPE_H {
            for x in 0..CAPE_W {
                let lx = x % CAPE_HALF_W;
                let t = (y as f32 / (CAPE_H - 1) as f32).clamp(0.0, 1.0);
                let mut r = (52.0 + 46.0 * t) as u8;
                let mut g = (22.0 + 28.0 * t) as u8;
                let mut b = (118.0 + 96.0 * t) as u8;
                let diag = (lx as i32 * 8 - y as i32 * 5).abs();
                if diag < 8 {
                    r = 214;
                    g = 190;
                    b = 255;
                } else if diag < 16 {
                    r = 150;
                    g = 110;
                    b = 245;
                }
                // Dark trim at the bottom edge like a real cape hem.
                let edge = CAPE_H - 1 - y;
                if edge < 2 {
                    r = (r as u16 * 55 / 100) as u8;
                    g = (g as u16 * 55 / 100) as u8;
                    b = (b as u16 * 55 / 100) as u8;
                } else if edge < 5 {
                    r = (r as u16 * 78 / 100) as u8;
                    g = (g as u16 * 78 / 100) as u8;
                    b = (b as u16 * 78 / 100) as u8;
                }
                let i = (y * CAPE_W + x) * 4;
                pixels[i] = r;
                pixels[i + 1] = g;
                pixels[i + 2] = b;
                pixels[i + 3] = 255;
            }
        }
        Self {
            pixels,
            tool: 0,
            color: [139, 92, 246],
            brush: 2,
            mirror: false,
            name: String::new(),
            price: "100".to_string(),
            undo: Vec::new(),
            redo: Vec::new(),
            uploaded_name: String::new(),
            anim: None,
            tex: None,
            dirty: true,
            stroke_active: false,
            stroke_started: false,
        }
    }

    pub fn push_undo(&mut self) {
        self.undo.push(self.pixels.clone());
        if self.undo.len() > 40 {
            self.undo.remove(0);
        }
        self.redo.clear();
    }

    pub fn blank(&mut self) {
        self.push_undo();
        self.pixels.iter_mut().for_each(|v| *v = 0);
        self.dirty = true;
        self.uploaded_name.clear();
        self.anim = None;
    }

    pub fn load_pixels(&mut self, pixels: Vec<u8>, label: String) -> bool {
        if pixels.len() != CAPE_W * CAPE_H * 4 {
            return false;
        }
        self.push_undo();
        self.pixels = pixels;
        self.dirty = true;
        self.uploaded_name = label;
        self.anim = None;
        true
    }

    pub fn load_png_file(&mut self, path: &Path) -> Result<(), String> {
        let bytes = std::fs::read(path).map_err(|e| format!("read image: {}", e))?;
        let (pixels, anim) = upload_cape(&bytes).ok_or_else(|| "Immagine non valida".to_string())?;
        let label = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "image.png".to_string());
        if self.load_pixels(pixels, label) {
            self.anim = anim;
            Ok(())
        } else {
            Err("Immagine non valida".to_string())
        }
    }

    fn put(&mut self, x: i32, y: i32) {
        if x < 0 || y < 0 || x >= CAPE_W as i32 || y >= CAPE_H as i32 {
            return;
        }
        let i = ((y as usize) * CAPE_W + x as usize) * 4;
        // Drawing turns an animated cape into a static one.
        self.anim = None;
        match self.tool {
            2 => {
                if self.pixels[i + 3] > 0 {
                    self.color = [self.pixels[i], self.pixels[i + 1], self.pixels[i + 2]];
                }
            }
            0 => {
                self.pixels[i] = self.color[0];
                self.pixels[i + 1] = self.color[1];
                self.pixels[i + 2] = self.color[2];
                self.pixels[i + 3] = 255;
            }
            _ => {
                self.pixels[i] = 0;
                self.pixels[i + 1] = 0;
                self.pixels[i + 2] = 0;
                self.pixels[i + 3] = 0;
            }
        }
    }

    pub fn paint(&mut self, x: i32, y: i32) {
        if self.tool == 2 {
            self.put(x, y);
            return;
        }
        let size = self.brush.max(1) as i32 * 2;
        let half = size / 2;
        for dy in 0..size {
            for dx in 0..size {
                let px = x + dx - half;
                let py = y + dy - half;
                self.put(px, py);
                if self.mirror && px >= 0 && px < CAPE_W as i32 {
                    // Mirror inside the same half (FRONT stays FRONT).
                    let within = px % CAPE_HALF_W as i32;
                    let mx = px - within + (CAPE_HALF_W as i32 - 1 - within);
                    self.put(mx, py);
                }
            }
        }
        self.dirty = true;
    }

    pub fn undo(&mut self) {
        if let Some(last) = self.undo.pop() {
            self.redo.push(std::mem::replace(&mut self.pixels, last));
            self.dirty = true;
            self.anim = None;
        }
    }

    pub fn redo(&mut self) {
        if let Some(next) = self.redo.pop() {
            self.undo.push(std::mem::replace(&mut self.pixels, next));
            self.dirty = true;
            self.anim = None;
        }
    }

    pub fn png_base64(&self) -> Option<String> {
        let bytes = match &self.anim {
            Some(anim) => cape_anim_png(anim)?,
            None => cape_png(&self.pixels)?,
        };
        Some(b64_encode(&bytes))
    }

    pub fn refresh_texture(&mut self, ctx: &egui::Context) {
        if self.dirty || self.tex.is_none() {
            self.tex = Some(cape_texture(
                ctx,
                "noxil-cape-editor",
                &self.pixels,
                CAPE_W,
                CAPE_H,
            ));
            self.dirty = false;
        }
    }
}

// ------------------------------------------------------------- app state ---

pub struct MarketApp {
    pub state: Option<MarketState>,
    pub error: String,
    pub busy: bool,
    pub last_fetch: f32,
    pub next_fetch: f32,
    pub uuid: String,
    pub tab: usize, // 0 Shop, 1 My capes, 2 Create, 3 Admin
    pub tx: Sender<MarketMsg>,
    pub rx: Receiver<MarketMsg>,
    pub editor: CapeEditor,
    pub textures: HashMap<u64, egui::TextureHandle>,
    /// Animated filmstrip previews: (texture of the whole strip, frames, delay ms).
    pub anim_textures: HashMap<u64, (egui::TextureHandle, usize, u32)>,
    pub admin_badge: usize,
    /// Open reject dialog: (cape id, cape name, author name, typed reason).
    pub reject_dialog: Option<(u64, String, String, String)>,
    /// Reject reasons already shown as a toast to the cape owner.
    pub seen_reasons: HashMap<u64, String>,
    /// Local equipped slots: a cape, wings and a pet can be worn together.
    pub slot_cape: Option<u64>,
    pub slot_wings: Option<u64>,
    pub slot_pet: Option<u64>,
    pub slot_hat: Option<u64>,
    pub slots_loaded: bool,
    pub slots_had_file: bool,
}

impl MarketApp {
    pub fn new() -> Self {
        let (tx, rx) = channel();
        Self {
            state: None,
            error: String::new(),
            busy: false,
            last_fetch: -100.0,
            next_fetch: 0.0,
            uuid: String::new(),
            tab: 0,
            tx,
            rx,
            editor: CapeEditor::new(),
            textures: HashMap::new(),
            anim_textures: HashMap::new(),
            admin_badge: 0,
            reject_dialog: None,
            seen_reasons: HashMap::new(),
            slot_cape: None,
            slot_wings: None,
            slot_pet: None,
            slot_hat: None,
            slots_loaded: false,
            slots_had_file: false,
        }
    }

    pub fn refresh(&mut self, uuid: &str, now: f32) {
        if self.busy || clean_uuid(uuid).is_empty() {
            return;
        }
        self.busy = true;
        self.last_fetch = now;
        self.next_fetch = now + 6.0;
        spawn_refresh(self.tx.clone(), clean_uuid(uuid));
    }

    /// Animated preview of a listing: returns the full filmstrip texture and
    /// the UV rect of the frame to show at `time`. None for static capes.
    pub fn listing_anim(
        &mut self,
        ctx: &egui::Context,
        cape: &Listing,
        time: f32,
    ) -> Option<(egui::TextureHandle, egui::Rect)> {
        if !self.anim_textures.contains_key(&cape.id) {
            let bytes = b64_decode(&cape.png)?;
            let (pixels, w, h) = png_image(&bytes)?;
            if w != ANIM_W {
                return None;
            }
            // Community strips can be divisible by both 128 and 176: prefer the
            // legacy 176 px frames when the count fits, otherwise use 128 px frames.
            let frame_h = if h >= LEGACY_ANIM_FRAME_H * ANIM_MIN_FRAMES
                && h % LEGACY_ANIM_FRAME_H == 0
                && h / LEGACY_ANIM_FRAME_H <= 24
            {
                LEGACY_ANIM_FRAME_H
            } else if h >= ANIM_FRAME_H * ANIM_MIN_FRAMES && h % ANIM_FRAME_H == 0 {
                ANIM_FRAME_H
            } else {
                return None;
            };
            let frames = h / frame_h;
            let tail = String::from_utf8_lossy(&bytes[bytes.len().saturating_sub(48)..]);
            let delay = tail
                .rfind("NOXILMS=")
                .and_then(|i| tail[i + 8..].trim().parse::<u32>().ok())
                .unwrap_or(100)
                .clamp(40, 1200);
            let image = egui::ColorImage::from_rgba_unmultiplied([w, h], &pixels);
            let handle = ctx.load_texture(
                format!("noxil-cape-anim-{}", cape.id),
                image,
                egui::TextureOptions::LINEAR,
            );
            self.anim_textures.insert(cape.id, (handle, frames, delay));
        }
        let (handle, frames, delay) = self.anim_textures.get(&cape.id)?;
        let frame = ((time * 1000.0 / *delay as f32) as usize) % frames.max(&1);
        let t0 = frame as f32 / *frames as f32;
        let t1 = (frame + 1) as f32 / *frames as f32;
        Some((
            handle.clone(),
            egui::Rect::from_min_max(egui::pos2(0.0, t0), egui::pos2(1.0, t1)),
        ))
    }

    /// Cached texture of a listing (decoded lazily from its base64 PNG).
    pub fn listing_texture(&mut self, ctx: &egui::Context, cape: &Listing) -> Option<egui::TextureHandle> {
        if let Some(handle) = self.textures.get(&cape.id) {
            return Some(handle.clone());
        }
        let bytes = b64_decode(&cape.png)?;
        let (pixels, w, h) = texture_image(&bytes)?;
        let handle = cape_texture(ctx, &format!("noxil-cape-{}", cape.id), &pixels, w, h);
        self.textures.insert(cape.id, handle.clone());
        Some(handle)
    }
}

impl App {
    /// Drains marketplace responses and keeps the state fresh while the page
    /// is open. Called once per frame from `update`.
    pub(super) fn poll_market(&mut self, ctx: &egui::Context) {
        let mut got_state = false;
        while let Ok(message) = self.market.rx.try_recv() {
            match message {
                MarketMsg::Updated {
                    state,
                    notice,
                    error,
                    cape,
                } => {
                    self.market.busy = false;
                    if let Some(state) = state {
                        let first_load = self.market.state.is_none();
                        self.market.admin_badge = state.pending.len();
                        for sub in &state.submissions {
                            if sub.status == "rejected" && !sub.review_reason.is_empty() {
                                let fresh = self
                                    .market
                                    .seen_reasons
                                    .get(&sub.id)
                                    .map(|r| r != &sub.review_reason)
                                    .unwrap_or(!first_load);
                                if fresh {
                                    self.market
                                        .seen_reasons
                                        .insert(sub.id, sub.review_reason.clone());
                                    let msg = format!(
                                        "Cape \"{}\" rejected: {}",
                                        sub.name, sub.review_reason
                                    );
                                    self.toast(Level::Warn, msg);
                                }
                            }
                        }
                        self.market.state = Some(state);
                        self.market.error.clear();
                        got_state = true;
                    }
                    if let Some(error) = error {
                        self.market.error = error.clone();
                        self.toast(Level::Warn, error);
                    }
                    if let Some(notice) = notice {
                        self.toast(Level::Ok, notice);
                    }
                    match cape {
                        CapeSync::None => {}
                        CapeSync::Write(bytes) => {
                            self.write_noxil_cape(&bytes, true);
                            self.load_slots();
                            let tail = String::from_utf8_lossy(&bytes[bytes.len().saturating_sub(64)..]);
                            let id = self.market.state.as_ref().and_then(|s| s.equipped);
                            if let Some(id) = id {
                                if tail.contains("NOXILKIND=WINGS") {
                                    self.market.slot_wings = Some(id);
                                } else if tail.contains("NOXILKIND=PET") {
                                    self.market.slot_pet = Some(id);
                                } else if tail.contains("NOXILKIND=HAT") {
                                    self.market.slot_hat = Some(id);
                                } else {
                                    self.market.slot_cape = Some(id);
                                }
                                self.save_slots();
                            }
                        }
                        CapeSync::Clear => {}
                    }
                }
            }
        }
        if got_state {
            self.sync_equipped_cape();
        }
        let uuid = clean_uuid(&self.friends.my_uuid);
        if clean_uuid(&self.market.uuid) != uuid {
            self.market.uuid = uuid.clone();
            self.market.state = None;
            self.market.textures.clear();
            self.market.anim_textures.clear();
            self.market.admin_badge = 0;
            self.market.reject_dialog = None;
            self.market.next_fetch = 0.0;
        }
        if (self.page == Page::Market || self.page == Page::Looks)
            && !uuid.is_empty()
            && !self.market.busy
            && self.time >= self.market.next_fetch
        {
            self.market.refresh(&uuid, self.time);
            ctx.request_repaint_after(Duration::from_millis(600));
        }
    }

    fn slot_kind_of(name: &str) -> u8 {
        let n = name.to_lowercase();
        if n.contains("wing") {
            1
        } else if n.contains("pet") {
            2
        } else if n.contains("hat") {
            3
        } else {
            0
        }
    }

    pub(super) fn load_slots(&mut self) {
        if self.market.slots_loaded {
            return;
        }
        self.market.slots_loaded = true;
        let path = self.current().game_dir().join("config").join("noxil-slots.json");
        if let Ok(text) = std::fs::read_to_string(&path) {
            self.market.slots_had_file = true;
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) {
                self.market.slot_cape = v.get("cape").and_then(|x| x.as_u64());
                self.market.slot_wings = v.get("wings").and_then(|x| x.as_u64());
                self.market.slot_pet = v.get("pet").and_then(|x| x.as_u64());
                self.market.slot_hat = v.get("hat").and_then(|x| x.as_u64());
            }
        }
    }

    pub(super) fn save_slots(&self) {
        let dir = self.current().game_dir().join("config");
        let _ = std::fs::create_dir_all(&dir);
        let v = serde_json::json!({
            "cape": self.market.slot_cape,
            "wings": self.market.slot_wings,
            "pet": self.market.slot_pet,
            "hat": self.market.slot_hat,
        });
        let _ = std::fs::write(dir.join("noxil-slots.json"), v.to_string());
    }

    /// True when this listing is worn in its own slot (cape, wings or pet).
    pub(super) fn slot_equipped(&mut self, cape: &market::Listing) -> bool {
        self.load_slots();
        match Self::slot_kind_of(&cape.name) {
            1 => self.market.slot_wings == Some(cape.id),
            2 => self.market.slot_pet == Some(cape.id),
            3 => self.market.slot_hat == Some(cape.id),
            _ => self.market.slot_cape == Some(cape.id),
        }
    }

    /// Writes the listing into its own slot file at once, so equipping is instant
    /// and a cape, wings and a pet can be worn at the same time.
    pub(super) fn equip_local(&mut self, cape: &market::Listing, bytes: &[u8]) {
        self.load_slots();
        let dir = self.current().game_dir().join("config");
        let _ = std::fs::create_dir_all(&dir);
        match Self::slot_kind_of(&cape.name) {
            1 => {
                let _ = std::fs::write(dir.join("noxil-wings.png"), bytes);
                self.market.slot_wings = Some(cape.id);
            }
            2 => {
                let _ = std::fs::write(dir.join("noxil-pet.png"), bytes);
                self.market.slot_pet = Some(cape.id);
            }
            3 => {
                let _ = std::fs::write(dir.join("noxil-hat.png"), bytes);
                self.market.slot_hat = Some(cape.id);
            }
            _ => {
                let _ = std::fs::write(dir.join("noxil-cape.png"), bytes);
                self.market.slot_cape = Some(cape.id);
            }
        }
        self.save_slots();
    }

    pub(super) fn unequip_local(&mut self, id: u64) {
        self.load_slots();
        let dir = self.current().game_dir().join("config");
        if self.market.slot_wings == Some(id) {
            let _ = std::fs::remove_file(dir.join("noxil-wings.png"));
            self.market.slot_wings = None;
        }
        if self.market.slot_pet == Some(id) {
            let _ = std::fs::remove_file(dir.join("noxil-pet.png"));
            self.market.slot_pet = None;
        }
        if self.market.slot_hat == Some(id) {
            let _ = std::fs::remove_file(dir.join("noxil-hat.png"));
            self.market.slot_hat = None;
        }
        if self.market.slot_cape == Some(id) {
            let _ = std::fs::remove_file(dir.join("noxil-cape.png"));
            self.market.slot_cape = None;
        }
        self.save_slots();
    }

    /// First time on this PC: if the server says an item is equipped and no
    /// local slot file exists yet, write it to the right slot file.
    fn sync_equipped_cape(&mut self) {
        if self.market.slots_loaded {
            return;
        }
        self.load_slots();
        if self.market.slots_had_file {
            return;
        }
        let Some(state) = self.market.state.clone() else { return; };
        let Some(id) = state.equipped else { return; };
        let Some(listing) = state.listings.iter().find(|l| l.id == id).cloned() else { return; };
        let Some(bytes) = b64_decode(&listing.png) else { return; };
        self.equip_local(&listing, &bytes);
    }

    /// Writes the equipped cosmetic of the in-game client mod and the backend
    /// info into the active instance's `config` folder. The slot is picked from
    /// the NOXILKIND marker so cape, wings and pet each have their own file.
    pub(super) fn write_noxil_cape(&self, png: &[u8], write: bool) {
        if clean_uuid(&self.friends.my_uuid).is_empty() {
            return;
        }
        let dir = self.current().game_dir().join("config");
        let _ = std::fs::create_dir_all(&dir);
        if write {
            let tail = String::from_utf8_lossy(&png[png.len().saturating_sub(64)..]);
            let file = if tail.contains("NOXILKIND=WINGS") {
                "noxil-wings.png"
            } else if tail.contains("NOXILKIND=PET") {
                "noxil-pet.png"
            } else if tail.contains("NOXILKIND=HAT") {
                "noxil-hat.png"
            } else {
                "noxil-cape.png"
            };
            let _ = std::fs::write(dir.join(file), png);
        }
        let info = serde_json::json!({
            "backend": friends::backend().trim_end_matches('/'),
            "uuid": clean_uuid(&self.friends.my_uuid),
        });
        let _ = std::fs::write(
            dir.join("noxil-market.json"),
            serde_json::to_string_pretty(&info).unwrap_or_default(),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_roundtrip() {
        for data in [
            &b""[..],
            b"f",
            b"fo",
            b"foo",
            b"hello world!",
            &[0u8, 255, 128, 1, 2, 3, 250],
        ] {
            let encoded = b64_encode(data);
            assert_eq!(b64_decode(&encoded).unwrap(), data.to_vec());
        }
    }

    #[test]
    fn cape_png_roundtrip() {
        let editor = CapeEditor::new();
        let png = cape_png(&editor.pixels).unwrap();
        assert!(png.len() > 60);
        let (pixels, w, h) = png_image(&png).unwrap();
        assert_eq!((w, h), (CAPE_W, CAPE_H));
        assert_eq!(pixels, editor.pixels);

        // An uploaded PNG fits whole inside the cape (no crop) and FRONT == BACK.
        let tiny = image::RgbaImage::from_pixel(16, 16, image::Rgba([200, 50, 100, 255]));
        let mut bytes = Vec::new();
        image::DynamicImage::ImageRgba8(tiny)
            .write_to(&mut Cursor::new(&mut bytes), image::ImageFormat::Png)
            .unwrap();
        let converted = upload_pixels(&bytes).unwrap();
        assert_eq!(converted.len(), CAPE_W * CAPE_H * 4);
        // A 16:16 picture becomes a centered 160x160 square with dark bars.
        let top = (CAPE_HALF_H - CAPE_HALF_W) / 2;
        for y in 0..CAPE_H {
            for x in 0..CAPE_HALF_W {
                let l = (y * CAPE_W + x) * 4;
                let r = (y * CAPE_W + CAPE_HALF_W + x) * 4;
                if y >= top && y < top + CAPE_HALF_W {
                    assert_eq!(converted[l], 200);
                    assert_eq!(converted[l + 1], 50);
                    assert_eq!(converted[l + 2], 100);
                } else {
                    assert_eq!(&converted[l..l + 4], &[10, 7, 20, 255]);
                }
                assert_eq!(&converted[l..l + 4], &converted[r..r + 4]);
            }
        }
    }

    #[test]
    fn gif_upload_decodes_first_frame() {
        let frame = image::RgbaImage::from_pixel(16, 16, image::Rgba([10, 200, 30, 255]));
        let mut bytes = Vec::new();
        {
            let mut encoder = image::codecs::gif::GifEncoder::new(&mut bytes);
            encoder.encode_frame(image::Frame::new(frame)).unwrap();
        }
        let converted = upload_pixels(&bytes).unwrap();
        assert_eq!(converted.len(), CAPE_W * CAPE_H * 4);
        // Center pixel keeps the picture color; corners are the darkened blur.
        let mid = (CAPE_H / 2 * CAPE_W) * 4;
        assert!(converted[mid + 1] > 150 && converted[mid + 2] > 15);
    }

    #[test]
    fn animated_gif_builds_filmstrip() {
        let mut bytes = Vec::new();
        {
            let mut encoder = image::codecs::gif::GifEncoder::new(&mut bytes);
            encoder.set_repeat(image::codecs::gif::Repeat::Infinite).unwrap();
            for i in 0..4u8 {
                let frame = image::RgbaImage::from_pixel(
                    32,
                    32,
                    image::Rgba([40 * i, 100, 200, 255]),
                );
                let f = image::Frame::from_parts(
                    frame,
                    0,
                    0,
                    image::Delay::from_numer_denom_ms(80, 1),
                );
                encoder.encode_frame(f).unwrap();
            }
        }
        let (atlas, anim) = upload_cape(&bytes).unwrap();
        assert_eq!(atlas.len(), CAPE_W * CAPE_H * 4);
        let anim = anim.expect("animated frames");
        assert_eq!(anim.frames.len(), 4);
        assert_eq!(anim.delay_ms, 80);
        let png = cape_anim_png(&anim).unwrap();
        assert!(png.ends_with(b"NOXILMS=80"));
        let (pixels, w, h) = png_image(&png).unwrap();
        assert_eq!((w, h), (ANIM_W, ANIM_FRAME_H * 4));
        assert_eq!(pixels.len(), ANIM_W * ANIM_FRAME_H * 4 * 4);
        // Preview helper shows frame 0 as a single 160x256 design.
        let (preview, pw, ph) = texture_image(&png).unwrap();
        assert_eq!((pw, ph), (CAPE_HALF_W, CAPE_HALF_H));
        assert_eq!(preview.len(), CAPE_HALF_W * CAPE_HALF_H * 4);
    }
}
