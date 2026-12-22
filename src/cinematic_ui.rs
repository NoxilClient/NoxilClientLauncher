//! Cinematic full-bleed interface: floating glass header, branded Home,
//! Versions, Friends, Modrinth, Settings and the instance picker.
//!
//! Everything here paints with egui primitives so the look stays consistent
//! with the reference: deep violet glass, uniform 1px borders, smooth 150 ms
//! transitions, a cursor spotlight with a fading trail and animated cards.

use super::*;

fn v_deep() -> Color32 { theme_violet() }
fn v_main() -> Color32 { theme_violet() }
fn v_light() -> Color32 { theme_violet_light() }
fn v_pale() -> Color32 { cx_mix(theme_violet_light(), Color32::WHITE, 0.55) }
const INK: Color32 = Color32::from_rgb(244, 244, 245);
const MUTED: Color32 = Color32::from_rgb(161, 161, 170);
const DIM: Color32 = Color32::from_rgb(113, 113, 122);
const BORDER: Color32 = Color32::from_rgba_premultiplied(51, 58, 65, 66);
const GLASS: Color32 = Color32::from_rgba_premultiplied(28, 78, 136, 238);
const GLASS_HOVER: Color32 = Color32::from_rgba_premultiplied(46, 104, 167, 245);
const PANEL: Color32 = Color32::from_rgba_premultiplied(31, 84, 142, 232);
const CX_RAIL_W: f32 = 64.0;

/// Noxil mark: sharp four-point spark used as the launcher logo.
fn cx_noxil_mark(painter: &egui::Painter, center: egui::Pos2, size: f32, color: egui::Color32) {
    let s = size;
    // Vertical diamond
    let v = vec![
        center + egui::Vec2::new(0.0, -s * 1.25),
        center + egui::Vec2::new(s * 0.30, 0.0),
        center + egui::Vec2::new(0.0, s * 1.25),
        center + egui::Vec2::new(-s * 0.30, 0.0),
    ];
    painter.add(egui::Shape::convex_polygon(v, color, egui::Stroke::NONE));
    // Horizontal diamond (wider, slightly lower)
    let h = vec![
        center + egui::Vec2::new(s * 1.15, s * 0.05),
        center + egui::Vec2::new(0.0, s * 0.34),
        center + egui::Vec2::new(-s * 1.15, s * 0.05),
        center + egui::Vec2::new(0.0, -s * 0.20),
    ];
    painter.add(egui::Shape::convex_polygon(h, color, egui::Stroke::NONE));
}

/// Width of the wide launcher sidebar (reference layout).
const NX_SIDEBAR_W: f32 = 210.0;

/// Chunky 3D wordmark in the style of the reference launcher: dark-green
/// extrusion, dark outline and a lime gradient fill. `top_left` is the start
/// of the glyph baseline box; returns the drawn width.
fn cx_wordmark(
    painter: &egui::Painter,
    pos: egui::Pos2,
    anchor: Align2,
    text: &str,
    size: f32,
    depth: f32,
) -> f32 {
    let font = display_font(size);
    let width = cx_text_width(painter, text, &font);
    let height = size * 1.20;
    let rect = match anchor {
        Align2::LEFT_TOP => Rect::from_min_size(pos, Vec2::new(width, height)),
        Align2::CENTER_CENTER => Rect::from_center_size(pos, Vec2::new(width, height)),
        Align2::RIGHT_CENTER => Rect::from_min_size(egui::pos2(pos.x - width, pos.y - height * 0.5), Vec2::new(width, height)),
        _ => Rect::from_min_size(pos, Vec2::new(width, height)),
    };
    let draw_at = |o: Vec2, color: Color32| {
        painter.text(rect.min + o, Align2::LEFT_TOP, text, font.clone(), color);
    };
    let outline = Color32::from_rgb(24, 16, 2);
    let steps = (depth / 0.9).ceil().max(1.0) as i32;
    // Extrusion, back to front.
    for i in (1..=steps).rev() {
        let off = Vec2::new(i as f32 * 0.55, i as f32 * 0.90);
        for (dx, dy) in [(-1.6, 0.0), (1.6, 0.0), (0.0, -1.6), (0.0, 1.6)] {
            draw_at(off + Vec2::new(dx, dy), outline);
        }
        let shade = if i as f32 * 0.9 > depth * 0.55 {
            Color32::from_rgb(110, 66, 0)
        } else {
            Color32::from_rgb(196, 128, 4)
        };
        draw_at(off, shade);
    }
    // Outline around the face.
    for (dx, dy) in [
        (-1.6, 0.0),
        (1.6, 0.0),
        (0.0, -1.6),
        (0.0, 1.6),
        (-1.2, -1.2),
        (1.2, -1.2),
        (-1.2, 1.2),
        (1.2, 1.2),
    ] {
        draw_at(Vec2::new(dx, dy), outline);
    }
    // Gradient face: lime on the bottom, glowing pale at the top.
    draw_at(Vec2::ZERO, v_main());
    painter.with_clip_rect(Rect::from_min_max(
        rect.min,
        egui::pos2(rect.right(), rect.top() + height * 0.46),
    ))
    .text(
        rect.min,
        Align2::LEFT_TOP,
        text,
        font.clone(),
        cx_mix(v_light(), Color32::from_rgb(255, 248, 210), 0.55),
    );
    painter.with_clip_rect(Rect::from_min_max(
        egui::pos2(rect.left(), rect.top() + height * 0.07),
        egui::pos2(rect.right(), rect.top() + height * 0.24),
    ))
    .text(
        rect.min,
        Align2::LEFT_TOP,
        text,
        font,
        Color32::from_rgba_unmultiplied(255, 255, 255, 118),
    );
    width
}

/// Lightning bolt mark used by the sidebar logo and buttons.
fn cx_bolt(painter: &egui::Painter, center: egui::Pos2, size: f32, color: egui::Color32) {
    let s = size;
    let pts = vec![
        center + egui::Vec2::new(s * 0.22, -s * 1.15),
        center + egui::Vec2::new(-s * 0.78, s * 0.12),
        center + egui::Vec2::new(-s * 0.08, s * 0.12),
        center + egui::Vec2::new(-s * 0.28, s * 1.15),
        center + egui::Vec2::new(s * 0.78, -s * 0.16),
        center + egui::Vec2::new(s * 0.08, -s * 0.16),
    ];
    painter.add(egui::Shape::convex_polygon(pts, color, egui::Stroke::NONE));
}
const OBS_BG: Color32 = Color32::from_rgb(16, 44, 84);
const OBS_SIDE: Color32 = Color32::from_rgb(16, 46, 86);
const OBS_CARD: Color32 = Color32::from_rgb(30, 84, 146);
const OBS_HOVER: Color32 = Color32::from_rgb(58, 120, 188);
const OBS_SKEL: Color32 = Color32::from_rgb(50, 108, 172);
const OBS_TXT: Color32 = Color32::from_rgb(244, 244, 245);
const OBS_TXT2: Color32 = Color32::from_rgb(161, 161, 170);
const OBS_TXT3: Color32 = Color32::from_rgb(113, 113, 122);
const GREEN: Color32 = Color32::from_rgb(34, 197, 94);
/// Bedrock Edition builds listed in the Versions page.
const BEDROCK_VERSIONS: [&str; 12] = [
    "1.21.90", "1.21.80", "1.21.70", "1.21.60", "1.21.50", "1.21.40", "1.21.30", "1.21.20", "1.21.0",
    "1.20.81", "1.20.71", "1.20.61",
];
const GREEN_HOVER: Color32 = Color32::from_rgb(22, 163, 74);
const GREEN_DARK: Color32 = Color32::from_rgb(21, 128, 61);

// ---------------------------------------------------------------- helpers --

fn cx_mix(a: Color32, b: Color32, t: f32) -> Color32 {
    lerp_color(a, b, t.clamp(0.0, 1.0))
}

fn cx_ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

/// White bold text with the crisp dark outline from the reference labels.
fn cx_outline(
    painter: &egui::Painter,
    pos: egui::Pos2,
    anchor: Align2,
    text: &str,
    font: FontId,
    fill: Color32,
    width: f32,
) -> Rect {
    if width > 0.0 {
        let edge = Color32::from_rgba_unmultiplied(9, 6, 16, 238);
        for (dx, dy) in [
            (-1.0, 0.0),
            (1.0, 0.0),
            (0.0, -1.0),
            (0.0, 1.0),
            (-0.72, -0.72),
            (0.72, -0.72),
            (-0.72, 0.72),
            (0.72, 0.72),
        ] {
            painter.text(
                pos + Vec2::new(dx * width, dy * width),
                anchor,
                text,
                font.clone(),
                edge,
            );
        }
    }
    painter.text(pos, anchor, text, font, fill)
}

fn cx_text_width(painter: &egui::Painter, text: &str, font: &FontId) -> f32 {
    painter
        .layout_no_wrap(text.to_string(), font.clone(), Color32::WHITE)
        .size()
        .x
}

fn cx_truncate(painter: &egui::Painter, text: &str, font: &FontId, max_w: f32) -> String {
    if cx_text_width(painter, text, font) <= max_w {
        return text.to_string();
    }
    let mut out = String::new();
    for ch in text.chars() {
        let mut probe = out.clone();
        probe.push(ch);
        probe.push('…');
        if cx_text_width(painter, &probe, font) > max_w {
            break;
        }
        out.push(ch);
    }
    if out.is_empty() {
        "…".to_string()
    } else {
        format!("{}…", out)
    }
}

fn cx_wrap(
    painter: &egui::Painter,
    text: &str,
    font: &FontId,
    max_w: f32,
    max_lines: usize,
) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        let candidate = if line.is_empty() {
            word.to_string()
        } else {
            format!("{} {}", line, word)
        };
        if cx_text_width(painter, &candidate, font) <= max_w || line.is_empty() {
            line = candidate;
        } else {
            lines.push(std::mem::take(&mut line));
            line = word.to_string();
        }
    }
    if !line.is_empty() {
        lines.push(line);
    }
    if lines.len() > max_lines {
        lines.truncate(max_lines);
        if let Some(last) = lines.last_mut() {
            let mut base = last.trim_end().to_string();
            loop {
                let probe = format!("{}…", base);
                if cx_text_width(painter, &probe, font) <= max_w {
                    *last = probe;
                    break;
                }
                if base.pop().is_none() {
                    *last = "…".to_string();
                    break;
                }
            }
        }
    }
    lines
}

fn cx_human(n: u64) -> String {
    if n >= 1_000_000 {
        format!("{:.1}M", n as f64 / 1_000_000.0)
    } else if n >= 1_000 {
        format!("{:.1}K", n as f64 / 1_000.0)
    } else {
        n.to_string()
    }
}

/// Frosted dark glass card with a soft top sheen and a hover glow.
/// Scattered rounded squares behind every screen: each one slowly grows and
/// shrinks, like the reference artwork. Outlined and filled squares mix.
fn cx_tile_field(painter: &egui::Painter, rect: Rect, time: f32, strength: f32) {
    if strength <= 0.0 {
        return;
    }
    // (x fraction, y fraction, size relative to height, style, speed, phase)
    // style: 0 outline, 1 filled light, 2 filled dark
    let squares: [(f32, f32, f32, u8, f32, f32); 18] = [
        (0.295, 0.225, 0.150, 0, 0.85, 0.0),
        (0.245, 0.465, 0.125, 0, 0.65, 1.3),
        (0.600, 0.135, 0.085, 1, 1.00, 2.1),
        (0.610, 0.255, 0.105, 1, 0.75, 3.4),
        (0.705, 0.300, 0.095, 0, 0.95, 0.7),
        (0.640, 0.475, 0.070, 1, 0.60, 4.0),
        (0.730, 0.545, 0.120, 0, 0.80, 2.7),
        (0.805, 0.455, 0.065, 2, 1.10, 1.9),
        (0.100, 0.300, 0.080, 2, 0.70, 5.0),
        (0.885, 0.260, 0.100, 1, 0.70, 3.0),
        (0.155, 0.760, 0.070, 0, 0.90, 4.6),
        (0.320, 0.830, 0.060, 2, 0.75, 0.9),
        (0.570, 0.770, 0.055, 0, 1.05, 2.2),
        (0.870, 0.690, 0.085, 2, 0.80, 3.8),
        (0.445, 0.085, 0.055, 1, 0.90, 1.1),
        (0.930, 0.560, 0.065, 0, 0.65, 5.5),
        (0.060, 0.590, 0.060, 1, 0.95, 2.9),
        (0.505, 0.445, 0.050, 2, 1.15, 4.2),
    ];
    let unit = rect.height().min(rect.width() * 0.62);
    for (fx, fy, size_frac, style, speed, phase) in squares {
        let wave = 0.5 + 0.5 * (time * 0.55 * speed + phase).sin();
        // Smooth ease so the size change never snaps.
        let grow = wave * wave * (3.0 - 2.0 * wave);
        let side = (unit * size_frac * (0.76 + 0.36 * grow)).max(8.0);
        let center = egui::pos2(
            rect.left() + rect.width() * fx,
            rect.top() + rect.height() * fy,
        );
        let center = egui::pos2(
            center.x.clamp(rect.left() + side * 0.5, rect.right() - side * 0.5),
            center.y.clamp(rect.top() + side * 0.5, rect.bottom() - side * 0.5),
        );
        let tile = Rect::from_center_size(center, Vec2::splat(side));
        let round = Rounding::same((side * 0.055).clamp(2.0, 6.0));
        let fade = 0.45 + 0.55 * grow;
        let s = strength * fade;
        let tint = cx_mix(v_main(), Color32::from_rgb(150, 158, 172), 0.80);
        match style {
            0 => {
                painter.rect_stroke(
                    tile,
                    round,
                    Stroke::new(
                        (side * 0.055).clamp(3.0, 5.5),
                        alpha(tint, (165.0 * s).clamp(0.0, 255.0) as u8),
                    ),
                );
            }
            1 => {
                painter.rect_filled(
                    tile,
                    round,
                    alpha(tint, (112.0 * s).clamp(0.0, 255.0) as u8),
                );
            }
            _ => {
                painter.rect_filled(
                    tile,
                    round,
                    alpha(
                        cx_mix(tint, Color32::BLACK, 0.35),
                        (92.0 * s).clamp(0.0, 255.0) as u8,
                    ),
                );
            }
        }
    }
}

/// Draws a real 3D head from the player's skin texture: six textured faces,
/// perspective projection, and the hat layer floating just above the head.
/// `yaw` turns the head left/right, `pitch` tilts it up/down.
fn cx_head_3d(
    painter: &egui::Painter,
    center: egui::Pos2,
    size: f32,
    skin: Option<&egui::TextureHandle>,
    head: Option<&egui::TextureHandle>,
    yaw: f32,
    pitch: f32,
) {
    // Faint accent halo behind the head.
    radial_glow(painter, center, size * 0.95, v_main(), 22);
    let Some(texture) = skin.or(head) else {
        let r = Rect::from_center_size(center, Vec2::splat(size * 0.60));
        painter.rect_filled(r, Rounding::same(12.0), Color32::from_rgb(30, 30, 37));
        painter.rect_stroke(
            r,
            Rounding::same(12.0),
            Stroke::new(1.0, alpha(Color32::WHITE, 28)),
        );
        return;
    };
    let full = skin.is_some();
    let tex_size = texture.size();
    let (tw, th) = ((tex_size[0].max(1)) as f32, (tex_size[1].max(1)) as f32);

    let (cy, sy) = (yaw.cos(), yaw.sin());
    let (cp, sp) = (pitch.cos(), pitch.sin());
    let rot = |p: [f32; 3]| -> [f32; 3] {
        let x = p[0] * cy + p[2] * sy;
        let z1 = -p[0] * sy + p[2] * cy;
        let y = p[1] * cp - z1 * sp;
        let z2 = p[1] * sp + z1 * cp;
        [x, y, z2]
    };
    let project = |p: [f32; 3]| -> egui::Pos2 {
        // Gentle perspective: keeps the cube clean and blocky like the mock.
        let k = size * 1.92 / (1.92 - p[2] * 0.42);
        center + Vec2::new(p[0] * k, -p[1] * k)
    };

    // (normal, corners TL/TR/BR/BL, uv rect on the 64px skin: [u_tl, v_top, u_tr, v_bottom])
    let base_faces: [([f32; 3], [[f32; 3]; 4], [f32; 4]); 6] = [
        (
            [0.0, 0.0, 1.0],
            [[-0.5, 0.5, 0.5], [0.5, 0.5, 0.5], [0.5, -0.5, 0.5], [-0.5, -0.5, 0.5]],
            [8.0, 8.0, 16.0, 16.0],
        ),
        (
            [0.0, 0.0, -1.0],
            [[0.5, 0.5, -0.5], [-0.5, 0.5, -0.5], [-0.5, -0.5, -0.5], [0.5, -0.5, -0.5]],
            [24.0, 8.0, 32.0, 16.0],
        ),
        (
            [1.0, 0.0, 0.0],
            [[0.5, 0.5, 0.5], [0.5, 0.5, -0.5], [0.5, -0.5, -0.5], [0.5, -0.5, 0.5]],
            [16.0, 8.0, 24.0, 16.0],
        ),
        (
            [-1.0, 0.0, 0.0],
            [[-0.5, 0.5, -0.5], [-0.5, 0.5, 0.5], [-0.5, -0.5, 0.5], [-0.5, -0.5, -0.5]],
            [0.0, 8.0, 8.0, 16.0],
        ),
        (
            [0.0, 1.0, 0.0],
            [[-0.5, 0.5, -0.5], [0.5, 0.5, -0.5], [0.5, 0.5, 0.5], [-0.5, 0.5, 0.5]],
            [8.0, 0.0, 16.0, 8.0],
        ),
        (
            [0.0, -1.0, 0.0],
            [[-0.5, -0.5, 0.5], [0.5, -0.5, 0.5], [0.5, -0.5, -0.5], [-0.5, -0.5, -0.5]],
            [16.0, 0.0, 24.0, 8.0],
        ),
    ];
    let hat_faces: [([f32; 3], [[f32; 3]; 4], [f32; 4]); 6] = [
        (
            [0.0, 0.0, 1.0],
            [[-0.5, 0.5, 0.5], [0.5, 0.5, 0.5], [0.5, -0.5, 0.5], [-0.5, -0.5, 0.5]],
            [40.0, 8.0, 48.0, 16.0],
        ),
        (
            [0.0, 0.0, -1.0],
            [[0.5, 0.5, -0.5], [-0.5, 0.5, -0.5], [-0.5, -0.5, -0.5], [0.5, -0.5, -0.5]],
            [56.0, 8.0, 64.0, 16.0],
        ),
        (
            [1.0, 0.0, 0.0],
            [[0.5, 0.5, 0.5], [0.5, 0.5, -0.5], [0.5, -0.5, -0.5], [0.5, -0.5, 0.5]],
            [48.0, 8.0, 56.0, 16.0],
        ),
        (
            [-1.0, 0.0, 0.0],
            [[-0.5, 0.5, -0.5], [-0.5, 0.5, 0.5], [-0.5, -0.5, 0.5], [-0.5, -0.5, -0.5]],
            [32.0, 8.0, 40.0, 16.0],
        ),
        (
            [0.0, 1.0, 0.0],
            [[-0.5, 0.5, -0.5], [0.5, 0.5, -0.5], [0.5, 0.5, 0.5], [-0.5, 0.5, 0.5]],
            [40.0, 0.0, 48.0, 8.0],
        ),
        (
            [0.0, -1.0, 0.0],
            [[-0.5, -0.5, 0.5], [0.5, -0.5, 0.5], [0.5, -0.5, -0.5], [-0.5, -0.5, -0.5]],
            [48.0, 0.0, 56.0, 8.0],
        ),
    ];

    let paint_layer = |faces: &[([f32; 3], [[f32; 3]; 4], [f32; 4]); 6],
                       expand: f32,
                       use_uv: bool| {
        let mut visible: Vec<(f32, [[f32; 3]; 4], [f32; 4])> = Vec::new();
        for (normal, corners, uv) in faces.iter() {
            let n = rot(*normal);
            if n[2] <= 0.0 {
                continue;
            }
            let mut rotated = [[0.0_f32; 3]; 4];
            let mut depth = 0.0_f32;
            for (i, corner) in corners.iter().enumerate() {
                let p = rot([corner[0] * expand, corner[1] * expand, corner[2] * expand]);
                depth += p[2];
                rotated[i] = p;
            }
            visible.push((depth * 0.25, rotated, *uv));
        }
        visible.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
        for (_, corners, uv) in visible {
            let uvs: [(f32, f32); 4] = if use_uv {
                let (u0, v0, u1, v1) = (uv[0], uv[1], uv[2], uv[3]);
                [
                    (u0 / 64.0, v0 / 64.0),
                    (u1 / 64.0, v0 / 64.0),
                    (u1 / 64.0, v1 / 64.0),
                    (u0 / 64.0, v1 / 64.0),
                ]
            } else {
                [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
            };
            let _ = (tw, th);
            let mut mesh = egui::Mesh::with_texture(texture.id());
            let mut pts = Vec::with_capacity(4);
            for (i, corner) in corners.iter().enumerate() {
                let pos = project(*corner);
                pts.push(pos);
                mesh.vertices.push(egui::epaint::Vertex {
                    pos,
                    uv: egui::pos2(uvs[i].0, uvs[i].1),
                    color: Color32::WHITE,
                });
            }
            mesh.indices.extend_from_slice(&[0, 1, 2, 0, 2, 3]);
            painter.add(egui::Shape::mesh(mesh));
            // Light shading per face: the top catches the most light, the side
            // a little less. This keeps the cube shape readable on dark skins.
            let shade = match uv[1] {
                v if v == 0.0 => 30.0, // top / bottom
                _ => {
                    if (uv[0] - 8.0).abs() < 0.01 || (uv[0] - 40.0).abs() < 0.01 {
                        0.0 // front
                    } else {
                        14.0 // sides / back
                    }
                }
            };
            if shade > 0.0 {
                painter.add(egui::Shape::convex_polygon(
                    pts,
                    alpha(cx_mix(v_light(), Color32::WHITE, 0.5), shade as u8),
                    Stroke::NONE,
                ));
            }
        }
    };

    if full {
        paint_layer(&base_faces, 1.0, true);
        // The outer hat layer is skipped here so the big head stays a clean cube.
        let _ = &hat_faces;
    } else {
        // Only the flat face texture is available: wrap it on the cube.
        paint_layer(&base_faces, 1.0, false);
    }
}


/// Full-body 3D player skin (base + overlay layers) from a 64x64 or HD skin.
#[allow(clippy::too_many_arguments)]
fn cx_skin_3d(
    painter: &egui::Painter,
    center: egui::Pos2,
    size: f32,
    skin: Option<&egui::TextureHandle>,
    head: Option<&egui::TextureHandle>,
    yaw: f32,
    pitch: f32,
    slim: bool,
) {
    let Some(texture) = skin else {
        cx_head_3d(painter, center, size * 0.9, None, head, yaw, pitch);
        return;
    };
    let _ = slim;
    let ts = texture.size();
    let (tw, th) = ((ts[0].max(1)) as f32, (ts[1].max(1)) as f32);
    // HD skins (128x128, 256x256...) use the same layout scaled up.
    let (ux, uy) = (tw / 64.0, th / 64.0);

    type Face = ([f32; 3], [[f32; 3]; 4], [f32; 4]);
    let box_faces = |x0: f32,
                     x1: f32,
                     y0: f32,
                     y1: f32,
                     z0: f32,
                     z1: f32,
                     uv: [[f32; 4]; 6]|
     -> Vec<Face> {
        vec![
            ([0.0, 0.0, 1.0], [[x0, y1, z1], [x1, y1, z1], [x1, y0, z1], [x0, y0, z1]], uv[0]),
            ([0.0, 0.0, -1.0], [[x1, y1, z0], [x0, y1, z0], [x0, y0, z0], [x1, y0, z0]], uv[1]),
            ([1.0, 0.0, 0.0], [[x1, y1, z1], [x1, y1, z0], [x1, y0, z0], [x1, y0, z1]], uv[2]),
            ([-1.0, 0.0, 0.0], [[x0, y1, z0], [x0, y1, z1], [x0, y0, z1], [x0, y0, z0]], uv[3]),
            ([0.0, 1.0, 0.0], [[x0, y1, z0], [x1, y1, z0], [x1, y1, z1], [x0, y1, z1]], uv[4]),
            ([0.0, -1.0, 0.0], [[x0, y0, z1], [x1, y0, z1], [x1, y0, z0], [x0, y0, z0]], uv[5]),
        ]
    };

    // (x0, x1, y0, y1, z0, z1, inflate, faces)
    let mut cubes: Vec<([f32; 3], f32, Vec<Face>)> = Vec::new();
    let mut push = |bounds: [f32; 6], inflate: f32, uv: [[f32; 4]; 6]| {
        let b = [
            bounds[0] - inflate,
            bounds[1] + inflate,
            bounds[2] - inflate,
            bounds[3] + inflate,
            bounds[4] - inflate,
            bounds[5] + inflate,
        ];
        let faces = box_faces(b[0], b[1], b[2], b[3], b[4], b[5], uv);
        let c = [(b[0] + b[1]) * 0.5, (b[2] + b[3]) * 0.5, (b[4] + b[5]) * 0.5];
        cubes.push((c, inflate, faces));
    };

    // ---- Base layer ----
    // Head
    push([-4.0, 4.0, 24.0, 32.0, -4.0, 4.0], 0.0, [
        [8.0, 8.0, 16.0, 16.0], [24.0, 8.0, 32.0, 16.0], [16.0, 8.0, 24.0, 16.0],
        [0.0, 8.0, 8.0, 16.0], [8.0, 0.0, 16.0, 8.0], [16.0, 0.0, 24.0, 8.0],
    ]);
    // Torso
    push([-4.0, 4.0, 12.0, 24.0, -2.0, 2.0], 0.0, [
        [20.0, 20.0, 28.0, 32.0], [32.0, 20.0, 40.0, 32.0], [16.0, 20.0, 20.0, 32.0],
        [28.0, 20.0, 32.0, 32.0], [20.0, 16.0, 28.0, 20.0], [28.0, 16.0, 32.0, 20.0],
    ]);
    // Right arm (screen left)
    push([-8.0, -4.0, 12.0, 24.0, -2.0, 2.0], 0.0, [
        [44.0, 20.0, 48.0, 32.0], [52.0, 20.0, 56.0, 32.0], [48.0, 20.0, 52.0, 32.0],
        [40.0, 20.0, 44.0, 32.0], [44.0, 16.0, 48.0, 20.0], [48.0, 16.0, 52.0, 20.0],
    ]);
    // Left arm
    push([4.0, 8.0, 12.0, 24.0, -2.0, 2.0], 0.0, [
        [36.0, 52.0, 40.0, 64.0], [44.0, 52.0, 48.0, 64.0], [32.0, 52.0, 36.0, 64.0],
        [40.0, 52.0, 44.0, 64.0], [36.0, 48.0, 40.0, 52.0], [40.0, 48.0, 44.0, 52.0],
    ]);
    // Right leg
    push([-4.0, 0.0, 0.0, 12.0, -2.0, 2.0], 0.0, [
        [4.0, 20.0, 8.0, 32.0], [12.0, 20.0, 16.0, 32.0], [8.0, 20.0, 12.0, 32.0],
        [0.0, 20.0, 4.0, 32.0], [4.0, 16.0, 8.0, 20.0], [8.0, 16.0, 12.0, 20.0],
    ]);
    // Left leg
    push([0.0, 4.0, 0.0, 12.0, -2.0, 2.0], 0.0, [
        [20.0, 52.0, 24.0, 64.0], [28.0, 52.0, 32.0, 64.0], [16.0, 52.0, 20.0, 64.0],
        [24.0, 52.0, 28.0, 64.0], [20.0, 48.0, 24.0, 52.0], [24.0, 48.0, 28.0, 52.0],
    ]);

    // ---- Overlay layer (hat, jacket, sleeves, pants) ----
    // Hat
    push([-4.0, 4.0, 24.0, 32.0, -4.0, 4.0], 0.5, [
        [40.0, 8.0, 48.0, 16.0], [56.0, 8.0, 64.0, 16.0], [48.0, 8.0, 56.0, 16.0],
        [32.0, 8.0, 40.0, 16.0], [40.0, 0.0, 48.0, 8.0], [48.0, 0.0, 56.0, 8.0],
    ]);
    // Jacket
    push([-4.0, 4.0, 12.0, 24.0, -2.0, 2.0], 0.25, [
        [20.0, 36.0, 28.0, 48.0], [32.0, 36.0, 40.0, 48.0], [16.0, 36.0, 20.0, 48.0],
        [28.0, 36.0, 32.0, 48.0], [20.0, 32.0, 28.0, 36.0], [28.0, 32.0, 32.0, 36.0],
    ]);
    // Right sleeve
    push([-8.0, -4.0, 12.0, 24.0, -2.0, 2.0], 0.25, [
        [44.0, 36.0, 48.0, 48.0], [52.0, 36.0, 56.0, 48.0], [48.0, 36.0, 52.0, 48.0],
        [40.0, 36.0, 44.0, 48.0], [44.0, 32.0, 48.0, 36.0], [48.0, 32.0, 52.0, 36.0],
    ]);
    // Left sleeve
    push([4.0, 8.0, 12.0, 24.0, -2.0, 2.0], 0.25, [
        [52.0, 52.0, 56.0, 64.0], [60.0, 52.0, 64.0, 64.0], [48.0, 52.0, 52.0, 64.0],
        [56.0, 52.0, 60.0, 64.0], [52.0, 48.0, 56.0, 52.0], [56.0, 48.0, 60.0, 52.0],
    ]);
    // Right pant
    push([-4.0, 0.0, 0.0, 12.0, -2.0, 2.0], 0.25, [
        [4.0, 36.0, 8.0, 48.0], [12.0, 36.0, 16.0, 48.0], [8.0, 36.0, 12.0, 48.0],
        [0.0, 36.0, 4.0, 48.0], [4.0, 32.0, 8.0, 36.0], [8.0, 32.0, 12.0, 36.0],
    ]);
    // Left pant
    push([0.0, 4.0, 0.0, 12.0, -2.0, 2.0], 0.25, [
        [4.0, 52.0, 8.0, 64.0], [12.0, 52.0, 16.0, 64.0], [8.0, 52.0, 12.0, 64.0],
        [0.0, 52.0, 4.0, 64.0], [4.0, 48.0, 8.0, 52.0], [8.0, 48.0, 12.0, 52.0],
    ]);

    let (cy, sy) = (yaw.cos(), yaw.sin());
    let (cp, sp) = (pitch.cos(), pitch.sin());
    let rot = |p: [f32; 3]| -> [f32; 3] {
        let py = p[1] - 16.0;
        let x = p[0] * cy + p[2] * sy;
        let z1 = -p[0] * sy + p[2] * cy;
        let y = py * cp - z1 * sp;
        let z2 = py * sp + z1 * cp;
        [x, y, z2]
    };
    // Normals are directions: rotate them without the vertical center offset.
    let rot_dir = |p: [f32; 3]| -> [f32; 3] {
        let x = p[0] * cy + p[2] * sy;
        let z1 = -p[0] * sy + p[2] * cy;
        let y = p[1] * cp - z1 * sp;
        let z2 = p[1] * sp + z1 * cp;
        [x, y, z2]
    };
    let scale = size * 1.20 / 32.0;
    let project = |p: [f32; 3]| -> egui::Pos2 {
        let k = scale * 90.0 / (90.0 - p[2] * 0.6);
        center + Vec2::new(p[0] * k, -p[1] * k)
    };

    // Soft ground shadow under the feet.
    let feet = project(rot([0.0, 0.0, 0.0]));
    for (w, h, a) in [(size * 0.34, size * 0.055, 60u8), (size * 0.24, size * 0.038, 50u8)] {
        let sh = Rect::from_center_size(
            egui::pos2(feet.x, feet.y + size * 0.015),
            Vec2::new(w, h),
        );
        painter.rect_filled(sh, egui::Rounding::same(h * 0.5), Color32::from_rgba_unmultiplied(0, 0, 0, a));
    }

    // Painter's algorithm over whole cubes (not single faces): each cube is
    // convex, so only its visible faces are drawn and parts never pop.
    let mut order: Vec<(f32, f32, usize)> = cubes
        .iter()
        .enumerate()
        .map(|(i, (c, inflate, _))| (rot(*c)[2], *inflate, i))
        .collect();
    order.sort_by(|a, b| {
        a.0.partial_cmp(&b.0)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
    });

    for (_, _, idx) in order {
        let (_, _, faces) = &cubes[idx];
        let mut visible: Vec<(f32, [[f32; 3]; 4], [f32; 4])> = Vec::new();
        for (normal, corners, uv) in faces.iter() {
            let n = rot_dir(*normal);
            if n[2] <= 0.0 {
                continue;
            }
            let mut rc = [[0.0_f32; 3]; 4];
            let mut depth = 0.0;
            for (i, c) in corners.iter().enumerate() {
                rc[i] = rot(*c);
                depth += rc[i][2];
            }
            visible.push((depth * 0.25, rc, *uv));
        }
        for (depth, corners, uv) in visible {
            let (u0, v0, u1, v1) = (
                uv[0] * ux / 64.0,
                uv[1] * uy / 64.0,
                uv[2] * ux / 64.0,
                uv[3] * uy / 64.0,
            );
            let uvs = [(u0, v0), (u1, v0), (u1, v1), (u0, v1)];
            let mut mesh = egui::Mesh::with_texture(texture.id());
            let mut pts = Vec::with_capacity(4);
            for (i, c) in corners.iter().enumerate() {
                let pos = project(*c);
                pts.push(pos);
                mesh.vertices.push(egui::epaint::Vertex {
                    pos,
                    uv: egui::pos2(uvs[i].0, uvs[i].1),
                    color: Color32::WHITE,
                });
            }
            mesh.indices.extend_from_slice(&[0, 1, 2, 0, 2, 3]);
            painter.add(egui::Shape::mesh(mesh));
            // Simple directional shading so the blocky form reads well.
            let shade = ((depth + 6.0) / 12.0).clamp(0.0, 1.0);
            let tint = Color32::from_rgba_unmultiplied(0, 0, 0, (26.0 * (1.0 - shade)) as u8);
            painter.add(egui::Shape::convex_polygon(pts, tint, Stroke::NONE));
        }
    }
}


fn cx_card(
    painter: &egui::Painter,
    rect: Rect,
    radius: f32,
    tint: Color32,
    border: Color32,
    glow: f32,
) {
    if glow > 0.01 {
        for (grow, op) in [(6.0, 10.0), (2.0, 22.0)] {
            painter.rect_filled(
                rect.expand(grow),
                Rounding::same(radius + grow),
                alpha(v_main(), (op * glow) as u8),
            );
        }
    }
    painter.rect_filled(rect, Rounding::same(radius), tint);
    let sheen_h = (rect.height() * 0.40).clamp(14.0, 80.0);
    if sheen_h > 2.0 {
        rounded_gradient(
            painter,
            Rect::from_min_size(rect.min, Vec2::new(rect.width(), sheen_h)),
            radius,
            Color32::from_rgba_unmultiplied(255, 255, 255, 10),
            Color32::from_rgba_unmultiplied(255, 255, 255, 0),
            false,
        );
    }
    painter.rect_stroke(rect, Rounding::same(radius), Stroke::new(1.0, border));
    painter.line_segment(
        [
            egui::pos2(rect.left() + radius, rect.top() + 0.75),
            egui::pos2(rect.right() - radius, rect.top() + 0.75),
        ],
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 46)),
    );
}

/// Big glass panel used by Friends and the picker.
fn cx_panel(painter: &egui::Painter, rect: Rect, radius: f32) {
    painter.rect_filled(
        rect.translate(Vec2::new(0.0, 10.0)).expand(2.0),
        Rounding::same(radius + 2.0),
        Color32::from_rgba_unmultiplied(3, 2, 8, 110),
    );
    painter.rect_filled(
        rect,
        Rounding::same(radius),
        Color32::from_rgb(30, 84, 146),
    );
    rounded_gradient(
        painter,
        Rect::from_min_size(rect.min, Vec2::new(rect.width(), rect.height() * 0.36)),
        radius,
        Color32::from_rgba_unmultiplied(255, 255, 255, 13),
        Color32::from_rgba_unmultiplied(255, 255, 255, 0),
        false,
    );
    painter.rect_stroke(
        rect,
        Rounding::same(radius),
        Stroke::new(1.0, alpha(v_light(), 66)),
    );
    painter.line_segment(
        [
            egui::pos2(rect.left() + radius, rect.top() + 0.75),
            egui::pos2(rect.right() - radius, rect.top() + 0.75),
        ],
        Stroke::new(
            1.0,
            Color32::from_rgba_unmultiplied(255, 255, 255, 92),
        ),
    );
}

fn cx_input_frame(painter: &egui::Painter, rect: Rect, radius: f32) {
    painter.rect_filled(
        rect,
        Rounding::same(radius),
        Color32::from_rgba_unmultiplied(20, 60, 108, 224),
    );
    painter.rect_stroke(
        rect,
        Rounding::same(radius),
        Stroke::new(1.0, alpha(v_light(), 46)),
    );
    painter.line_segment(
        [
            egui::pos2(rect.left() + radius, rect.top() + 0.75),
            egui::pos2(rect.right() - radius, rect.top() + 0.75),
        ],
        Stroke::new(1.0, alpha(Color32::WHITE, 22)),
    );
}

fn cx_soft_button(text: &str) -> egui::Button<'static> {
    egui::Button::new(
        RichText::new(text.to_string())
            .size(11.2)
            .color(INK),
    )
    .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 10))
    .stroke(Stroke::new(1.0, BORDER))
    .rounding(Rounding::same(9.0))
    .min_size(Vec2::new(0.0, 30.0))
}

fn cx_primary_button(text: &str) -> egui::Button<'static> {
    egui::Button::new(
        RichText::new(text.to_string())
            .size(11.5)
            .strong()
            .color(Color32::WHITE),
    )
    .fill(v_deep())
    .stroke(Stroke::new(1.0, alpha(v_light(), 110)))
    .rounding(Rounding::same(10.0))
    .min_size(Vec2::new(84.0, 32.0))
}

/// Rounded image with different top and bottom corner radii, used for card
/// banners whose bottom edge stays straight against the card body.
fn cx_rounded_image2(
    painter: &egui::Painter,
    texture: &egui::TextureHandle,
    rect: Rect,
    uv: Rect,
    top_r: f32,
    bottom_r: f32,
    tint: Color32,
) {
    let quarter = std::f32::consts::FRAC_PI_2;
    let corners = [
        (egui::pos2(rect.right() - top_r, rect.top() + top_r), -quarter, top_r),
        (egui::pos2(rect.right() - bottom_r, rect.bottom() - bottom_r), 0.0, bottom_r),
        (egui::pos2(rect.left() + bottom_r, rect.bottom() - bottom_r), quarter, bottom_r),
        (egui::pos2(rect.left() + top_r, rect.top() + top_r), 2.0 * quarter, top_r),
    ];
    let mut points = Vec::with_capacity(30);
    for (center, start, radius) in corners {
        if radius <= 0.5 {
            points.push(center);
            continue;
        }
        for step in 0..=6 {
            let angle = start + quarter * (step as f32 / 6.0);
            points.push(center + Vec2::new(angle.cos(), angle.sin()) * radius);
        }
    }
    let mut mesh = egui::Mesh::with_texture(texture.id());
    let center_uv = egui::pos2(
        uv.left() + uv.width() * 0.5,
        uv.top() + uv.height() * 0.5,
    );
    mesh.vertices.push(egui::epaint::Vertex {
        pos: rect.center(),
        uv: center_uv,
        color: tint,
    });
    for point in &points {
        let u = uv.left() + (point.x - rect.left()) / rect.width() * uv.width();
        let v = uv.top() + (point.y - rect.top()) / rect.height() * uv.height();
        mesh.vertices.push(egui::epaint::Vertex {
            pos: *point,
            uv: egui::pos2(u, v),
            color: tint,
        });
    }
    let count = points.len() as u32;
    for index in 0..count {
        let next = (index + 1) % count;
        mesh.add_triangle(0, index + 1, next + 1);
    }
    painter.add(egui::Shape::mesh(mesh));
}

fn cx_search_icon(painter: &egui::Painter, center: egui::Pos2, size: f32, color: Color32) {
    let c = center + Vec2::new(-size * 0.12, -size * 0.12);
    let stroke = Stroke::new(1.4, color);
    painter.circle_stroke(c, size * 0.62, stroke);
    painter.line_segment(
        [
            c + Vec2::new(size * 0.44, size * 0.44),
            c + Vec2::new(size * 0.95, size * 0.95),
        ],
        stroke,
    );
}

fn cx_check(painter: &egui::Painter, center: egui::Pos2, size: f32, color: Color32, alpha_mul: f32) {
    if alpha_mul <= 0.02 {
        return;
    }
    let c = alpha(color, (color.a() as f32 * alpha_mul.clamp(0.0, 1.0)) as u8);
    let stroke = Stroke::new(1.7, c);
    painter.line_segment(
        [
            center + Vec2::new(-size, size * 0.08),
            center + Vec2::new(-size * 0.22, size * 0.78),
        ],
        stroke,
    );
    painter.line_segment(
        [
            center + Vec2::new(-size * 0.22, size * 0.78),
            center + Vec2::new(size, -size * 0.72),
        ],
        stroke,
    );
}

fn cx_chevron(painter: &egui::Painter, center: egui::Pos2, size: f32, color: Color32) {
    let stroke = Stroke::new(1.45, color);
    painter.line_segment(
        [
            center + Vec2::new(-size, -size * 0.45),
            center + Vec2::new(0.0, size * 0.5),
        ],
        stroke,
    );
    painter.line_segment(
        [
            center + Vec2::new(0.0, size * 0.5),
            center + Vec2::new(size, -size * 0.45),
        ],
        stroke,
    );
}

fn cx_arrow(painter: &egui::Painter, center: egui::Pos2, size: f32, color: Color32) {
    let stroke = Stroke::new(1.8, color);
    painter.line_segment(
        [
            center + Vec2::new(-size, 0.0),
            center + Vec2::new(size, 0.0),
        ],
        stroke,
    );
    painter.line_segment(
        [
            center + Vec2::new(size * 0.28, -size * 0.68),
            center + Vec2::new(size, 0.0),
        ],
        stroke,
    );
    painter.line_segment(
        [
            center + Vec2::new(size * 0.28, size * 0.68),
            center + Vec2::new(size, 0.0),
        ],
        stroke,
    );
}

fn cx_nav_icon(painter: &egui::Painter, kind: usize, center: egui::Pos2, size: f32, color: Color32) {
    let stroke = Stroke::new(1.5, color);
    match kind {
        0 => {
            // Home roof + body.
            painter.add(egui::Shape::line(
                vec![
                    center + Vec2::new(-size, -size * 0.05),
                    center + Vec2::new(0.0, -size),
                    center + Vec2::new(size, -size * 0.05),
                ],
                stroke,
            ));
            painter.rect_stroke(
                Rect::from_min_max(
                    center + Vec2::new(-size * 0.62, 0.0),
                    center + Vec2::new(size * 0.62, size * 0.82),
                ),
                Rounding::same(1.5),
                stroke,
            );
        }
        1 => {
            // Lightning bolt.
            painter.add(egui::Shape::line(
                vec![
                    center + Vec2::new(size * 0.18, -size),
                    center + Vec2::new(-size * 0.5, size * 0.12),
                    center + Vec2::new(-size * 0.04, size * 0.12),
                    center + Vec2::new(-size * 0.22, size),
                    center + Vec2::new(size * 0.52, -size * 0.16),
                    center + Vec2::new(size * 0.04, -size * 0.16),
                    center + Vec2::new(size * 0.18, -size),
                ],
                stroke,
            ));
        }
        2 => {
            // Grid for Mods.
            for (dx, dy) in [(-0.52, -0.52), (0.52, -0.52), (-0.52, 0.52), (0.52, 0.52)] {
                let c = center + Vec2::new(dx * size, dy * size);
                painter.rect_stroke(
                    Rect::from_center_size(c, Vec2::splat(size * 0.66)),
                    Rounding::same(2.0),
                    stroke,
                );
            }
        }
        3 => {
            // Gear.
            painter.circle_stroke(center, size * 0.42, stroke);
            painter.circle_filled(center, size * 0.14, color);
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::TAU / 8.0;
                let dir = Vec2::new(a.cos(), a.sin());
                painter.line_segment(
                    [center + dir * (size * 0.56), center + dir * (size * 0.86)],
                    stroke,
                );
            }
        }
        6 => {
            // Globe for the Server page (internet sharing).
            painter.circle_stroke(center, size * 0.82, stroke);
            painter.line_segment(
                [
                    center + Vec2::new(-size * 0.82, 0.0),
                    center + Vec2::new(size * 0.82, 0.0),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    center + Vec2::new(0.0, -size * 0.82),
                    center + Vec2::new(0.0, size * 0.82),
                ],
                stroke,
            );
            for side in [-1.0f32, 1.0] {
                painter.add(egui::Shape::line(
                    vec![
                        center + Vec2::new(side * size * 0.36, -size * 0.74),
                        center + Vec2::new(side * size * 0.52, 0.0),
                        center + Vec2::new(side * size * 0.36, size * 0.74),
                    ],
                    stroke,
                ));
            }
        }
        4 => {
            // T-shirt for Wardrobe.
            painter.add(egui::Shape::line(
                vec![
                    center + Vec2::new(-size * 0.45, -size * 0.72),
                    center + Vec2::new(-size, -size * 0.3),
                    center + Vec2::new(-size * 0.62, size * 0.2),
                    center + Vec2::new(-size * 0.4, size * 0.02),
                    center + Vec2::new(-size * 0.4, size * 0.85),
                    center + Vec2::new(size * 0.4, size * 0.85),
                    center + Vec2::new(size * 0.4, size * 0.02),
                    center + Vec2::new(size * 0.62, size * 0.2),
                    center + Vec2::new(size, -size * 0.3),
                    center + Vec2::new(size * 0.45, -size * 0.72),
                    center + Vec2::new(-size * 0.45, -size * 0.72),
                ],
                stroke,
            ));
        }
        7 => {
            // Noxil Coin for the Marketplace: ring with an inner diamond.
            painter.circle_stroke(center, size * 0.82, stroke);
            painter.add(egui::Shape::convex_polygon(
                vec![
                    center + Vec2::new(0.0, -size * 0.42),
                    center + Vec2::new(size * 0.34, 0.0),
                    center + Vec2::new(0.0, size * 0.42),
                    center + Vec2::new(-size * 0.34, 0.0),
                ],
                color,
                Stroke::NONE,
            ));
        }
        8 => {
            // Stacked layers for Versions.
            for (dy, opacity) in [(-size * 0.34, 1.0_f32), (size * 0.06, 0.62)] {
                let c = center + Vec2::new(0.0, dy);
                let c_op = alpha(color, (color.a() as f32 * opacity) as u8);
                let st = Stroke::new(1.5, c_op);
                painter.add(egui::Shape::line(
                    vec![
                        c + Vec2::new(-size, 0.0),
                        c + Vec2::new(0.0, -size * 0.52),
                        c + Vec2::new(size, 0.0),
                        c + Vec2::new(0.0, size * 0.52),
                        c + Vec2::new(-size, 0.0),
                    ],
                    st,
                ));
            }
        }
        9 => {
            // Upload arrow for Port.
            painter.line_segment(
                [
                    center + Vec2::new(0.0, size * 0.55),
                    center + Vec2::new(0.0, -size * 0.75),
                ],
                stroke,
            );
            painter.add(egui::Shape::line(
                vec![
                    center + Vec2::new(-size * 0.48, -size * 0.28),
                    center + Vec2::new(0.0, -size * 0.78),
                    center + Vec2::new(size * 0.48, -size * 0.28),
                ],
                stroke,
            ));
            painter.line_segment(
                [
                    center + Vec2::new(-size * 0.72, size * 0.84),
                    center + Vec2::new(size * 0.72, size * 0.84),
                ],
                stroke,
            );
        }
        _ => {
            // Chat bubble.
            let r = Rect::from_center_size(
                center + Vec2::new(0.0, -size * 0.08),
                Vec2::new(size * 1.7, size * 1.25),
            );
            painter.rect_stroke(r, Rounding::same(4.0), stroke);
            painter.line_segment(
                [
                    center + Vec2::new(-size * 0.45, size * 0.54),
                    center + Vec2::new(-size * 0.62, size * 0.88),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    center + Vec2::new(-size * 0.62, size * 0.88),
                    center + Vec2::new(-size * 0.12, size * 0.54),
                ],
                stroke,
            );
        }
    }
}

fn cx_gem(painter: &egui::Painter, center: egui::Pos2, size: f32, pulse: f32) {
    radial_glow(painter, center, size * 2.5, v_main(), (78.0 + pulse * 26.0) as u8);
    let p = |x: f32, y: f32| center + Vec2::new(x * size, y * size);
    let top = p(0.0, -1.05);
    let tr = p(0.85, -0.42);
    let br = p(0.85, 0.42);
    let bottom = p(0.0, 1.05);
    let bl = p(-0.85, 0.42);
    let tl = p(-0.85, -0.42);
    // Left/right halves, dark to light.
    painter.add(egui::Shape::convex_polygon(
        vec![top, p(0.0, -0.08), p(0.0, 0.3), bottom, bl, tl],
        v_main(),
        Stroke::NONE,
    ));
    painter.add(egui::Shape::convex_polygon(
        vec![top, tr, br, bottom, p(0.0, 0.3), p(0.0, -0.08)],
        v_light(),
        Stroke::NONE,
    ));
    // Top facets.
    painter.add(egui::Shape::convex_polygon(
        vec![top, tr, p(0.16, -0.26)],
        Color32::from_rgb(236, 236, 242),
        Stroke::NONE,
    ));
    painter.add(egui::Shape::convex_polygon(
        vec![top, p(0.16, -0.26), tl],
        v_main(),
        Stroke::NONE,
    ));
    // Inner sparkle diamond.
    painter.add(egui::Shape::convex_polygon(
        vec![p(0.0, -0.38), p(0.34, -0.04), p(0.0, 0.36), p(-0.34, -0.04)],
        Color32::from_rgba_unmultiplied(244, 239, 255, 235),
        Stroke::NONE,
    ));
    painter.add(egui::Shape::line(
        vec![top, tr, br, bottom, bl, tl, top],
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(240, 240, 246, 170)),
    ));
}

/// Equal-width glass segmented control with a sliding violet thumb.
fn cx_segment_row(
    ui: &mut egui::Ui,
    painter: &egui::Painter,
    rect: Rect,
    id: &'static str,
    labels: &[&str],
    selected: usize,
    text_size: f32,
) -> Option<usize> {
    painter.rect_filled(
        rect,
        Rounding::same(10.0),
        Color32::from_rgba_unmultiplied(18, 56, 104, 175),
    );
    painter.rect_stroke(
        rect,
        Rounding::same(10.0),
        Stroke::new(1.0, alpha(Color32::WHITE, 24)),
    );
    let inner = rect.shrink(3.0);
    let cell_w = inner.width() / labels.len().max(1) as f32;
    let mut slide = 0.0;
    for (i, _) in labels.iter().enumerate() {
        let t = ui
            .ctx()
            .animate_bool_with_time(egui::Id::new((id, "sel", i)), i == selected, 0.18);
        slide += t * i as f32;
    }
    let slider = Rect::from_min_size(
        egui::pos2(inner.left() + slide * cell_w, inner.top()),
        Vec2::new(cell_w, inner.height()),
    );
    rounded_gradient(painter, slider, 8.0, v_deep(), v_main(), true);
    painter.rect_stroke(
        slider,
        Rounding::same(8.0),
        Stroke::new(1.0, alpha(v_pale(), 76)),
    );
    let mut clicked = None;
    for (i, label) in labels.iter().enumerate() {
        let cell = Rect::from_min_size(
            egui::pos2(inner.left() + i as f32 * cell_w, inner.top()),
            Vec2::new(cell_w, inner.height()),
        );
        let hit = ui.interact(cell, egui::Id::new((id, "cell", i)), Sense::click());
        if hit.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        let lit = ui
            .ctx()
            .animate_bool_with_time(egui::Id::new((id, "lit", i)), i == selected, 0.15);
        if lit < 0.99 && hit.hovered() {
            painter.rect_filled(
                cell,
                Rounding::same(8.0),
                alpha(Color32::WHITE, ((1.0 - lit) * 12.0) as u8),
            );
        }
        let font = display_font(text_size);
        let shown = cx_truncate(painter, label, &font, cell.width() - 8.0);
        painter.text(
            cell.center(),
            Align2::CENTER_CENTER,
            shown,
            font,
            cx_mix(MUTED, Color32::WHITE, lit),
        );
        if hit.clicked() {
            clicked = Some(i);
        }
    }
    clicked
}


fn cx_side_icon(painter: &egui::Painter, kind: usize, center: egui::Pos2, size: f32, color: Color32) {
    let stroke = Stroke::new(1.5, color);
    match kind {
        0 => {
            // Play triangle.
            painter.add(egui::Shape::convex_polygon(
                vec![
                    center + Vec2::new(-size * 0.52, -size * 0.86),
                    center + Vec2::new(size * 0.88, 0.0),
                    center + Vec2::new(-size * 0.52, size * 0.86),
                ],
                color,
                Stroke::NONE,
            ));
        }
        1 => {
            // Stacked layers (Versions).
            painter.add(egui::Shape::line(
                vec![
                    center + Vec2::new(-size * 0.9, -size * 0.18),
                    center + Vec2::new(0.0, -size * 0.82),
                    center + Vec2::new(size * 0.9, -size * 0.18),
                    center + Vec2::new(0.0, size * 0.46),
                    center + Vec2::new(-size * 0.9, -size * 0.18),
                ],
                stroke,
            ));
            painter.add(egui::Shape::line(
                vec![
                    center + Vec2::new(-size * 0.85, size * 0.34),
                    center + Vec2::new(0.0, size * 0.92),
                    center + Vec2::new(size * 0.85, size * 0.34),
                ],
                stroke,
            ));
        }
        2 => {
            // Grid (Mods).
            for (dx, dy) in [(-0.5, -0.5), (0.5, -0.5), (-0.5, 0.5), (0.5, 0.5)] {
                let c = center + Vec2::new(dx * size, dy * size);
                painter.rect_stroke(
                    Rect::from_center_size(c, Vec2::splat(size * 0.62)),
                    Rounding::same(2.0),
                    stroke,
                );
            }
        }
        3 => {
            // Shirt (Marketplace / Wardrobe).
            painter.add(egui::Shape::line(
                vec![
                    center + Vec2::new(-size * 0.4, -size * 0.72),
                    center + Vec2::new(-size * 0.92, -size * 0.32),
                    center + Vec2::new(-size * 0.58, size * 0.16),
                    center + Vec2::new(-size * 0.38, 0.0),
                    center + Vec2::new(-size * 0.38, size * 0.82),
                    center + Vec2::new(size * 0.38, size * 0.82),
                    center + Vec2::new(size * 0.38, 0.0),
                    center + Vec2::new(size * 0.58, size * 0.16),
                    center + Vec2::new(size * 0.92, -size * 0.32),
                    center + Vec2::new(size * 0.4, -size * 0.72),
                    center + Vec2::new(-size * 0.4, -size * 0.72),
                ],
                stroke,
            ));
        }
        4 => {
            // Globe (Servers).
            painter.circle_stroke(center, size * 0.84, stroke);
            painter.line_segment(
                [
                    center + Vec2::new(-size * 0.84, 0.0),
                    center + Vec2::new(size * 0.84, 0.0),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    center + Vec2::new(0.0, -size * 0.84),
                    center + Vec2::new(0.0, size * 0.84),
                ],
                stroke,
            );
            for side in [-1.0f32, 1.0] {
                painter.add(egui::Shape::line(
                    vec![
                        center + Vec2::new(side * size * 0.34, -size * 0.76),
                        center + Vec2::new(side * size * 0.52, 0.0),
                        center + Vec2::new(side * size * 0.34, size * 0.76),
                    ],
                    stroke,
                ));
            }
        }
        5 => {
            // Chat bubble (Friends).
            let r = Rect::from_center_size(
                center + Vec2::new(0.0, -size * 0.08),
                Vec2::new(size * 1.7, size * 1.25),
            );
            painter.rect_stroke(r, Rounding::same(4.0), stroke);
            painter.line_segment(
                [
                    center + Vec2::new(-size * 0.42, size * 0.54),
                    center + Vec2::new(-size * 0.6, size * 0.9),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    center + Vec2::new(-size * 0.6, size * 0.9),
                    center + Vec2::new(-size * 0.1, size * 0.54),
                ],
                stroke,
            );
        }
        6 => {
            // Person silhouette (Account).
            painter.circle_filled(center + Vec2::new(0.0, -size * 0.34), size * 0.36, color);
            painter.rect_filled(
                Rect::from_min_max(
                    center + Vec2::new(-size * 0.68, size * 0.16),
                    center + Vec2::new(size * 0.68, size * 0.82),
                ),
                Rounding::same(size * 0.34),
                color,
            );
        }
        _ => {
            // Gear (Settings).
            painter.circle_stroke(center, size * 0.42, stroke);
            painter.circle_filled(center, size * 0.13, color);
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::TAU / 8.0;
                let dir = Vec2::new(a.cos(), a.sin());
                painter.line_segment(
                    [center + dir * (size * 0.56), center + dir * (size * 0.88)],
                    stroke,
                );
            }
        }
    }
}

fn cx_social_icon(painter: &egui::Painter, kind: usize, center: egui::Pos2, size: f32, color: Color32) {
    let stroke = Stroke::new(1.4, color);
    let p = |x: f32, y: f32| center + Vec2::new(x * size, y * size);
    match kind {
        0 => {
            // Twitter bird silhouette.
            painter.add(egui::Shape::convex_polygon(
                vec![
                    p(-0.95, 0.10), p(-0.55, 0.28), p(-0.60, 0.02), p(-0.80, -0.45),
                    p(-0.98, -0.82), p(-0.52, -0.56), p(-0.26, -0.82), p(0.02, -0.40),
                    p(0.10, 0.04), p(0.44, -0.10), p(0.82, -0.30), p(0.96, -0.62),
                    p(0.90, -0.28), p(0.98, -0.12), p(0.74, 0.02), p(0.92, 0.14),
                    p(0.62, 0.48), p(0.36, 0.82), p(0.02, 0.94), p(-0.36, 0.86),
                    p(-0.70, 0.62), p(-0.92, 0.36),
                ],
                color,
                Stroke::NONE,
            ));
        }
        1 => {
            // Discord.
            painter.rect_stroke(
                Rect::from_min_max(p(-0.86, -0.58), p(0.86, 0.72)),
                Rounding::same(size * 0.5),
                stroke,
            );
            painter.circle_filled(p(-0.34, 0.08), size * 0.14, color);
            painter.circle_filled(p(0.34, 0.08), size * 0.14, color);
            painter.line_segment([p(-0.42, 0.50), p(-0.28, 0.42)], stroke);
            painter.line_segment([p(0.42, 0.50), p(0.28, 0.42)], stroke);
        }
        2 => {
            // Instagram.
            painter.rect_stroke(
                Rect::from_min_max(p(-0.84, -0.84), p(0.84, 0.84)),
                Rounding::same(size * 0.32),
                stroke,
            );
            painter.circle_stroke(center, size * 0.38, stroke);
            painter.circle_filled(p(0.46, -0.46), size * 0.11, color);
        }
        3 => {
            // TikTok note.
            painter.line_segment([p(0.08, -0.9), p(0.08, 0.34)], stroke);
            painter.add(egui::Shape::line(
                vec![p(0.08, -0.9), p(0.42, -0.72), p(0.66, -0.38)],
                stroke,
            ));
            painter.circle_filled(p(-0.22, 0.42), size * 0.36, color);
        }
        4 => {
            // Twitch.
            painter.add(egui::Shape::convex_polygon(
                vec![
                    p(-0.86, -0.82), p(0.86, -0.82), p(0.86, 0.24), p(0.44, 0.66),
                    p(0.04, 0.66), p(0.04, 0.92), p(-0.30, 0.66), p(-0.86, 0.66),
                ],
                color,
                Stroke::NONE,
            ));
            painter.line_segment([p(-0.38, -0.50), p(-0.38, 0.10)], Stroke::new(2.0, OBS_BG));
            painter.line_segment([p(0.30, -0.50), p(0.30, 0.10)], Stroke::new(2.0, OBS_BG));
        }
        _ => {
            // YouTube.
            painter.rect_filled(
                Rect::from_min_max(p(-0.94, -0.64), p(0.94, 0.64)),
                Rounding::same(size * 0.30),
                color,
            );
            painter.add(egui::Shape::convex_polygon(
                vec![p(-0.26, -0.30), p(0.36, 0.0), p(-0.26, 0.30)],
                OBS_BG,
                Stroke::NONE,
            ));
        }
    }
}

// ------------------------------------------------------------- impl App ----

impl App {
    /// Cursor spotlight plus a fading violet trail that follows the pointer.
    pub(super) fn paint_cursor_fx(&mut self, ctx: &egui::Context) {
        let Some(pos) = ctx.pointer_latest_pos() else {
            return;
        };
        let painter = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::new("noxil-cursor-fx"),
        ));
        let screen = ctx.screen_rect();
        let painter = painter.with_clip_rect(screen);

        // Trail: connected fading glow plus soft particles.
        let trail = self.cursor_trail.clone();
        if trail.len() >= 2 {
            for pair in trail.windows(2) {
                let (a, ta) = pair[0];
                let (b, tb) = pair[1];
                let age = ((self.time - tb) / 0.5).clamp(0.0, 1.0);
                let life = ((self.time - ta) / 0.5).clamp(0.0, 1.0);
                let k = (1.0 - age) * (1.0 - life).max(0.2);
                if k <= 0.01 {
                    continue;
                }
                painter.line_segment(
                    [a, b],
                    Stroke::new(
                        1.0 + 3.2 * (1.0 - age),
                        alpha(v_light(), (78.0 * k) as u8),
                    ),
                );
            }
            let len = trail.len();
            for (i, (point, stamp)) in trail.iter().enumerate() {
                let age = ((self.time - *stamp) / 0.5).clamp(0.0, 1.0);
                let k = (1.0 - age).powf(1.5) * (i as f32 + 1.0) / len as f32;
                if k <= 0.02 {
                    continue;
                }
                radial_glow(&painter, *point, 14.0 + 34.0 * k, v_main(), (30.0 * k) as u8);
                painter.circle_filled(
                    *point,
                    1.0 + 2.2 * k,
                    alpha(v_pale(), (120.0 * k) as u8),
                );
            }
        }

        // Spotlight where the pointer sits.
        let pulse = 0.5 + 0.5 * (self.time * 2.2).sin();
        radial_glow(
            &painter,
            pos,
            118.0 + pulse * 12.0,
            v_main(),
            30,
        );
        radial_glow(
            &painter,
            pos,
            44.0,
            v_pale(),
            36,
        );
        painter.circle_filled(pos, 2.6, alpha(Color32::from_rgb(248, 248, 252), 95));
        painter.circle_stroke(
            pos,
            8.0 + pulse * 1.6,
            Stroke::new(1.0, alpha(v_pale(), 58)),
        );
    }

    const CX_RAIL_W: f32 = 78.0;

    // ------------------------------------------------------------- shell --

    pub(super) fn noxil_sidebar(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let painter = ui.painter().with_clip_rect(rect);
        let side = Rect::from_min_max(
            rect.left_top(),
            egui::pos2(rect.left() + NX_SIDEBAR_W, rect.bottom()),
        );
        painter.rect_filled(side, Rounding::ZERO, Color32::from_rgb(15, 44, 82));
        painter.line_segment(
            [side.right_top(), side.right_bottom()],
            Stroke::new(1.0, Color32::from_rgb(72, 130, 194)),
        );
        let ready = self.time > 0.8;

        // Logo: chunky 3D NOXILCLIENT wordmark, similar to the reference
        // launcher but with Noxil's own lime gradient and spark feel.
        cx_noxil_mark(&painter, egui::pos2(side.left() + 16.0, side.top() + 36.0), 6.0, v_main());
        cx_wordmark(
            &painter,
            egui::pos2(side.left() + 30.0, side.top() + 36.0),
            Align2::LEFT_CENTER,
            "NOXILCLIENT",
            17.5,
            2.4,
        );

        // Navigation items: dark rail, active item solid neon with dark text.
        let items: [(usize, &str); 10] = [
            (0, "PLAY"),
            (1, "VERSIONS"),
            (4, "SERVERS"),
            (2, "MODRINTH"),
            (5, "SHADERS"),
            (3, "RESOURCE PACKS"),
            (6, "STORE"),
            (3, "MARKETPLACE"),
            (2, "CONSOLE"),
            (7, "SETTINGS"),
        ];
        let mut y = side.top() + 80.0;
        for (idx, (icon, label)) in items.iter().enumerate() {
            let active = match idx {
                0 => self.page == Page::Home,
                1 => self.page == Page::Instances,
                2 => self.page == Page::Server,
                3 => self.page == Page::Mods && self.tab == 0,
                4 => self.page == Page::Mods && self.tab == 3,
                5 => self.page == Page::Mods && self.tab == 2,
                6 => self.page == Page::Looks && self.looks_tab != 5,
                7 => self.page == Page::Market || (self.page == Page::Looks && self.looks_tab == 5),
                8 => self.page == Page::Console,
                9 => self.page == Page::Settings,
                _ => false,
            };
            let item = Rect::from_min_size(
                egui::pos2(side.left() + 8.0, y),
                Vec2::new(NX_SIDEBAR_W - 16.0, 35.0),
            );
            let hit = ui.interact(item, egui::Id::new(("noside", *label)), Sense::click());
            if hit.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            let hover = ui.ctx().animate_bool_with_time(
                egui::Id::new(("noside-hover", *label)),
                hit.hovered(),
                0.12,
            );
            if active {
                painter.rect_filled(item, Rounding::ZERO, v_main());
            } else if hover > 0.01 {
                painter.rect_filled(item, Rounding::ZERO, alpha(Color32::WHITE, (14.0 * hover) as u8));
            }
            let fg = if active {
                Color32::from_rgb(26, 20, 4)
            } else {
                cx_mix(OBS_TXT2, Color32::WHITE, hover)
            };
            cx_side_icon(&painter, *icon, egui::pos2(item.left() + 21.0, item.center().y), 6.6, fg);
            painter.text(
                egui::pos2(item.left() + 42.0, item.center().y),
                Align2::LEFT_CENTER,
                *label,
                FontId::proportional(11.4),
                fg,
            );
            if hit.clicked() && ready {
                match idx {
                    0 => self.go(Page::Home),
                    1 => self.go(Page::Instances),
                    2 => self.go(Page::Server),
                    3 => {
                        self.tab = 0;
                        self.go(Page::Mods);
                    }
                    4 => {
                        self.tab = 3;
                        self.go(Page::Mods);
                    }
                    5 => {
                        self.tab = 2;
                        self.go(Page::Mods);
                    }
                    6 => {
                        self.go(Page::Looks);
                        if self.looks_tab == 0 {
                            self.looks_tab = 1;
                        }
                    }
                    7 => self.go(Page::Market),
                    8 => self.go(Page::Console),
                    9 => self.go(Page::Settings),
                    _ => {}
                }
            }
            y += 37.0;
        }

        // Profile card at the bottom: head + username, opens the accounts sheet.
        let display_name = self
            .session
            .as_ref()
            .map(|s| s.username.clone())
            .filter(|n| !n.trim().is_empty())
            .unwrap_or_else(|| {
                if self.config.username.trim().is_empty() {
                    "Sign In".to_string()
                } else {
                    self.config.username.clone()
                }
            });
        let card = Rect::from_min_size(
            egui::pos2(side.left() + 10.0, side.bottom() - 64.0),
            Vec2::new(NX_SIDEBAR_W - 20.0, 50.0),
        );
        let card_hit = ui.interact(card, egui::Id::new("noside-profile"), Sense::click());
        if card_hit.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        let ch = ui.ctx().animate_bool_with_time(egui::Id::new("noside-profile-hover"), card_hit.hovered(), 0.12);
        painter.rect_filled(
            card,
            Rounding::ZERO,
            cx_mix(Color32::from_rgb(20, 56, 100), Color32::from_rgb(44, 104, 170), ch),
        );
        painter.rect_stroke(card, Rounding::ZERO, Stroke::new(1.0, Color32::from_rgb(72, 130, 194)));
        painter.rect_filled(
            Rect::from_min_size(card.min, Vec2::new(3.0, card.height())),
            Rounding::ZERO,
            v_main(),
        );
        let head = Rect::from_min_size(card.left_top() + Vec2::new(12.0, 9.0), Vec2::splat(32.0));
        if let Some(h) = &self.head {
            rounded_image(&painter, h, head, uv_full(), 2.0, Color32::WHITE);
        } else {
            painter.rect_filled(head, Rounding::ZERO, Color32::from_rgb(66, 126, 192));
        }
        let name = cx_truncate(&painter, &display_name, &FontId::proportional(11.0), card.width() - 66.0);
        painter.text(
            egui::pos2(head.right() + 10.0, card.center().y),
            Align2::LEFT_CENTER,
            name,
            FontId::proportional(11.0),
            Color32::WHITE,
        );
        if card_hit.clicked() && ready {
            self.accounts_open = true;
        }
    }

    pub(super) fn cinematic_shell(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let painter = ui.painter().with_clip_rect(rect);
        // Flat near-black workspace with the wide sidebar, like the new look.
        painter.rect_filled(rect, Rounding::ZERO, Color32::from_rgb(34, 92, 160));
        let sidebar = Rect::from_min_max(
            rect.left_top(),
            egui::pos2(rect.left() + NX_SIDEBAR_W, rect.bottom()),
        );
        self.noxil_sidebar(ui, rect);

        let area = Rect::from_min_max(
            egui::pos2(rect.left() + NX_SIDEBAR_W + 26.0, rect.top() + 24.0),
            egui::pos2(rect.right() - 24.0, rect.bottom() - 20.0),
        );
        if self.page == Page::Home {
            let home_rect = Rect::from_min_max(
                egui::pos2(rect.left() + NX_SIDEBAR_W, rect.top()),
                rect.right_bottom(),
            );
            self.cinematic_home(ui, home_rect);
            return;
        }
        let header_h = 56.0;
        let enter = cx_ease(self.page_enter.clamp(0.0, 1.0));
        let header_shift = (1.0 - enter) * 10.0;
        let header_shift_x = (1.0 - enter) * 10.0 * self.page_dir;
        let (eyebrow, title) = match self.page {
            Page::Instances => {
                if self.edition == 1 {
                    ("LIBRARY", "Bedrock versions")
                } else {
                    ("LIBRARY", "Versions")
                }
            }
            Page::Settings => ("PREFERENCES", "Settings"),
            Page::Friends => ("SOCIAL", "Friends"),
            Page::Mods => {
                if self.tab == 3 {
                    ("MODRINTH", "Shaders")
                } else if self.tab == 2 {
                    ("MODRINTH", "Resource Packs")
                } else {
                    ("MODRINTH", "Modrinth")
                }
            }
            Page::Market => ("MARKETPLACE", "Market"),
            Page::Downloads => ("LIBRARY", "Downloads"),
            Page::Console => ("DEVELOPER", "Console"),
            Page::Server => ("MULTIPLAYER", "Server"),
            Page::Guard => ("SECURITY", "Guard"),
            Page::CrashFixes => ("SECURITY", "Crash fixes"),
            Page::Looks => ("STORE", "Store"),
            Page::News => ("UPDATES", "News"),
            Page::Stats => ("PROFILE", "Stats"),
            Page::Home => ("", "Home"),
        };
        paint_display_text(
            &painter,
            area.left() + 1.0 + header_shift_x,
            area.top() + 1.0 + header_shift,
            eyebrow,
            display_font(8.5),
            v_light(),
            1.5,
        );
        cx_outline(
            &painter,
            egui::pos2(area.left() + header_shift_x, area.top() + 15.0 + header_shift),
            Align2::LEFT_TOP,
            title,
            display_font(24.0),
            Color32::WHITE,
            1.1,
        );

        if self.page != Page::Friends && !(self.page == Page::Instances && self.edition == 1) {
            // Selected instance chip, with its cropped version artwork.
            let inst = self.current();
            let loader = if inst.loader == "ornithe" {
                "Ornithe"
            } else if inst.loader == "vanilla" {
                "Vanilla"
            } else {
                "Fabric"
            };
            let chip_w = 178.0;
            let chip = Rect::from_min_size(
                egui::pos2(area.right() - chip_w, area.top() + 14.0 + header_shift),
                Vec2::new(chip_w, 32.0),
            );
            let chip_hit = ui
                .interact(chip, egui::Id::new("cinematic-page-instance"), Sense::click())
                .on_hover_text("Switch instance");
            if chip_hit.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            let chip_hover = ui.ctx().animate_bool_with_time(
                egui::Id::new("cinematic-page-instance-hover"),
                chip_hit.hovered(),
                0.15,
            );
            if chip_hover > 0.01 {
                painter.rect_filled(
                    chip.expand(3.0),
                    Rounding::same(19.0),
                    alpha(v_main(), (30.0 * chip_hover) as u8),
                );
            }
            painter.rect_filled(
                chip,
                Rounding::same(16.0),
                cx_mix(GLASS, GLASS_HOVER, chip_hover),
            );
            painter.rect_stroke(
                chip,
                Rounding::same(16.0),
                Stroke::new(1.0, cx_mix(BORDER, alpha(v_light(), 150), chip_hover)),
            );
            let thumb = Rect::from_min_size(
                chip.left_top() + Vec2::new(6.0, 4.0),
                Vec2::new(36.0, 24.0),
            );
            let art = version_art_path(&inst.mc_version)
                .and_then(|path| self.instance_icon(ui.ctx(), &path.to_string_lossy()));
            if let Some(texture) = art {
                rounded_image(
                    &painter,
                    &texture,
                    thumb,
                    cover_uv(texture.size(), thumb),
                    6.0,
                    Color32::WHITE,
                );
            } else {
                painter.rect_filled(thumb, Rounding::same(6.0), alpha(v_main(), 80));
            }
            let label = format!("{} · {}", inst.mc_version, loader);
            painter.text(
                egui::pos2(thumb.right() + 9.0, chip.center().y),
                Align2::LEFT_CENTER,
                cx_truncate(
                    &painter,
                    &label,
                    &FontId::proportional(10.4),
                    chip.width() - 62.0,
                ),
                FontId::proportional(10.4),
                cx_mix(INK, Color32::WHITE, chip_hover),
            );
            cx_chevron(
                &painter,
                egui::pos2(chip.right() - 15.0, chip.center().y),
                3.6,
                cx_mix(MUTED, Color32::WHITE, chip_hover),
            );
            if chip_hit.clicked() {
                self.instance_picker = true;
            }
        }

        // Divider between header and page body.
        painter.line_segment(
            [
                egui::pos2(area.left(), area.top() + header_h - 2.0),
                egui::pos2(area.right(), area.top() + header_h - 2.0),
            ],
            Stroke::new(1.0, alpha(Color32::WHITE, 18)),
        );

        let content = Rect::from_min_max(
            egui::pos2(area.left(), area.top() + header_h + 8.0),
            area.right_bottom(),
        );
        let animated = content.translate(Vec2::new(
            (1.0 - enter) * 22.0 * self.page_dir,
            (1.0 - enter) * 12.0,
        ));
        ui.scope_builder(egui::UiBuilder::new().max_rect(animated), |ui| {
            ui.set_clip_rect(content);
            ui.set_width(animated.width());
            ui.spacing_mut().item_spacing = Vec2::new(10.0, 10.0);
            match self.page {
                Page::Instances => self.glossy_instances(ui),
                Page::Friends => self.glossy_friends(ui),
                Page::Mods => self.glossy_mods(ui),
                Page::Market => self.glossy_market(ui),
                Page::Settings => self.glossy_settings(ui),
                Page::Downloads => {
                    let h = animated.height().max(120.0);
                    egui::ScrollArea::vertical()
                        .id_salt("cine-legacy-downloads")
                        .max_height(h)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            self.page_downloads(ui);
                        });
                }
                Page::Console => {
                    let h = animated.height().max(120.0);
                    egui::ScrollArea::vertical()
                        .id_salt("cine-legacy-console")
                        .max_height(h)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            self.page_console(ui);
                        });
                }
                Page::Server => {
                    let h = animated.height().max(120.0);
                    egui::ScrollArea::vertical()
                        .id_salt("cine-legacy-server")
                        .max_height(h)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            self.page_server(ui);
                        });
                }
                Page::Guard => {
                    let h = animated.height().max(120.0);
                    egui::ScrollArea::vertical()
                        .id_salt("cine-legacy-guard")
                        .max_height(h)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            self.page_guard(ui);
                        });
                }
                Page::CrashFixes => {
                    let h = animated.height().max(120.0);
                    egui::ScrollArea::vertical()
                        .id_salt("cine-legacy-crashfix")
                        .max_height(h)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            self.page_crashfix(ui);
                        });
                }
                Page::Looks => self.glossy_looks(ui),
                Page::News => {
                    let h = animated.height().max(120.0);
                    egui::ScrollArea::vertical()
                        .id_salt("cine-legacy-news")
                        .max_height(h)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            self.page_news(ui);
                        });
                }
                Page::Stats => {
                    let h = animated.height().max(120.0);
                    egui::ScrollArea::vertical()
                        .id_salt("cine-legacy-stats")
                        .max_height(h)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            self.page_stats(ui);
                        });
                }
                Page::Home => {}
            }
        });

        // Soft cross-fade while a page changes.
        if self.page_fade > 0.001 {
            let fade = ease(self.page_fade.clamp(0.0, 1.0));
            painter.rect_filled(
                rect,
                Rounding::ZERO,
                alpha(Color32::from_rgb(34, 92, 160), (fade * 60.0) as u8),
            );
        }
    }

    pub(super) fn cinematic_rail(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let painter = ui.painter().with_clip_rect(rect);
        let rail = Rect::from_min_max(
            rect.left_top(),
            egui::pos2(rect.left() + CX_RAIL_W, rect.bottom()),
        );
        // Real frosted glass: a blurred copy of the backdrop, clipped to the rail.
        let mut drew_blur = false;
        if let Some(blur) = &self.bg_blur {
            let cover = (rect.width() / self.bg_size.x).max(rect.height() / self.bg_size.y);
            let draw_w = self.bg_size.x * cover;
            let draw_h = self.bg_size.y * cover;
            let ox = rect.center().x - draw_w * 0.5;
            let oy = rect.center().y - draw_h * 0.5;
            let u0 = ((rail.left() - ox) / draw_w).clamp(0.0, 1.0);
            let v0 = ((rail.top() - oy) / draw_h).clamp(0.0, 1.0);
            let u1 = ((rail.right() - ox) / draw_w).clamp(0.0, 1.0);
            let v1 = ((rail.bottom() - oy) / draw_h).clamp(0.0, 1.0);
            let uv = Rect::from_min_max(egui::pos2(u0, v0), egui::pos2(u1, v1));
            rounded_image(&painter, blur, rail, uv, 16.0, Color32::WHITE);
            drew_blur = true;
        }
        let rail_round = Rounding {
            nw: 16.0,
            sw: 16.0,
            ne: 0.0,
            se: 0.0,
        };
        if !drew_blur {
            painter.rect_filled(rail, rail_round, Color32::from_rgb(16, 44, 84));
        }
        // Thin dark tint so the icons stay readable over the blur.
        painter.rect_filled(rail, rail_round, Color32::from_rgba_unmultiplied(10, 12, 16, 128));
        painter.rect_stroke(
            rail,
            rail_round,
            Stroke::new(1.0, alpha(Color32::WHITE, 24)),
        );
        // Noxil emblem at the top: goes back Home.
        let logo_rect = Rect::from_center_size(
            egui::pos2(rail.center().x, rail.top() + 32.0),
            Vec2::splat(40.0),
        );
        let logo_hit = ui
            .interact(logo_rect, egui::Id::new("rail-logo"), Sense::click())
            .on_hover_text("Noxil Client");
        if logo_hit.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        let pulse = 0.5 + 0.5 * (self.time * 1.6).sin();
        cx_gem(&painter, logo_rect.center(), 12.5, pulse);
        let ready = self.time > 0.8;
        if logo_hit.clicked() && ready {
            self.go(Page::Home);
        }

        let items: [(Option<Page>, usize, &str); 7] = [
            (Some(Page::Home), 0, "Play"),
            (Some(Page::Instances), 1, "Versions"),
            (Some(Page::Mods), 2, "Mods"),
            (Some(Page::Market), 3, "Marketplace"),
            (Some(Page::Server), 4, "Servers"),
            (Some(Page::Friends), 5, "Chat"),
            (None, 6, "Account"),
        ];
        let cell = 40.0;
        let step = 46.0;
        let mut cy = rail.top() + 84.0;
        for (page, icon, label) in items.iter() {
            let r = Rect::from_center_size(egui::pos2(rail.center().x, cy), Vec2::splat(cell));
            let active = match page {
                Some(p) => self.page == *p,
                None => self.accounts_open,
            };
            let hit = ui
                .interact(r, egui::Id::new(("rail", *label)), Sense::click())
                .on_hover_text(*label);
            if hit.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            let hover = ui.ctx().animate_bool_with_time(
                egui::Id::new(("rail-hover", *label)),
                hit.hovered(),
                0.15,
            );
            let lit = ui.ctx().animate_bool_with_time(
                egui::Id::new(("rail-lit", *label)),
                active,
                0.15,
            );
            if hover > 0.01 && lit < 0.99 {
                painter.rect_filled(
                    r,
                    Rounding::same(10.0),
                    alpha(Color32::WHITE, (10.0 * hover) as u8),
                );
            }
            if lit > 0.01 {
                radial_glow(&painter, r.center(), 24.0, v_main(), (36.0 * lit) as u8);
                painter.rect_filled(
                    r,
                    Rounding::same(10.0),
                    alpha(Color32::WHITE, (28.0 * lit) as u8),
                );
                let bar = Rect::from_min_size(
                    egui::pos2(rail.left(), r.center().y - 9.0),
                    Vec2::new(3.0, 18.0),
                );
                painter.rect_filled(
                    bar,
                    Rounding {
                        nw: 0.0,
                        sw: 0.0,
                        ne: 4.0,
                        se: 4.0,
                    },
                    alpha(v_light(), (255.0 * lit) as u8),
                );
            }
            let ink = cx_mix(cx_mix(OBS_TXT3, Color32::from_rgb(228, 228, 231), hover), Color32::WHITE, lit);
            cx_side_icon(&painter, *icon, r.center(), 7.2, ink);
            if hit.clicked() && ready {
                match page {
                    Some(p) => self.go(*p),
                    None => self.accounts_open = true,
                }
            }
            cy += step;
        }

        let bottom_y = rail.bottom() - 44.0;
        let r = Rect::from_center_size(egui::pos2(rail.center().x, bottom_y), Vec2::splat(cell));
        let hit = ui
            .interact(r, egui::Id::new("rail-settings"), Sense::click())
            .on_hover_text("Settings");
        if hit.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        let hover = ui.ctx().animate_bool_with_time(egui::Id::new("rail-settings-hover"), hit.hovered(), 0.15);
        let lit = ui.ctx().animate_bool_with_time(egui::Id::new("rail-settings-lit"), self.page == Page::Settings, 0.15);
        if hover > 0.01 && lit < 0.99 {
            painter.rect_filled(r, Rounding::same(10.0), alpha(Color32::WHITE, (10.0 * hover) as u8));
        }
        if lit > 0.01 {
            radial_glow(&painter, r.center(), 24.0, v_main(), (36.0 * lit) as u8);
            painter.rect_filled(r, Rounding::same(10.0), alpha(Color32::WHITE, (28.0 * lit) as u8));
            let bar = Rect::from_min_size(egui::pos2(rail.left(), r.center().y - 9.0), Vec2::new(3.0, 18.0));
            painter.rect_filled(bar, Rounding { nw: 0.0, sw: 0.0, ne: 4.0, se: 4.0 }, alpha(v_light(), (255.0 * lit) as u8));
        }
        let ink = cx_mix(cx_mix(OBS_TXT3, Color32::from_rgb(228, 228, 231), hover), Color32::WHITE, lit);
        cx_side_icon(&painter, 7, r.center(), 7.2, ink);
        if hit.clicked() && ready {
            self.go(Page::Settings);
        }
    }

    // ---------------------------------------------------------- top bar --

    pub(super) fn cinematic_top_bar(&mut self, ui: &mut egui::Ui) {
        // Minimal title strip like the reference: only window controls and a
        // drag zone. Navigation lives in the sidebar.
        let full = ui.max_rect();
        let painter = ui.painter().with_clip_rect(full);
        let bar_h = 44.0;
        let top = full.top();
        let cy = top + 20.0;
        let right = full.right() - 14.0;

        let drag_zone = Rect::from_min_max(
            egui::pos2(full.left() + NX_SIDEBAR_W, top),
            egui::pos2(right - 74.0, top + bar_h),
        );
        let drag = ui.interact(drag_zone, egui::Id::new("top-drag-zone"), Sense::click_and_drag());
        if drag.drag_started() {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
        }
        if drag.double_clicked() {
            let maximized = ui.ctx().input(|i| i.viewport().maximized.unwrap_or(false));
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
        }

        let controls = Rect::from_min_size(
            egui::pos2(right - 64.0, cy - 15.0),
            Vec2::new(64.0, 30.0),
        );
        for kind in 0..2 {
            let cell = Rect::from_min_size(
                egui::pos2(controls.left() + kind as f32 * 32.0, controls.top()),
                Vec2::new(32.0, 30.0),
            );
            let hit = ui.interact(cell, egui::Id::new(("win-ctl", kind)), Sense::click());
            if hit.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            let hover_t = ui.ctx().animate_bool_with_time(
                egui::Id::new(("win-ctl-hover", kind)),
                hit.hovered(),
                0.15,
            );
            if hover_t > 0.01 {
                let fill = if kind == 1 {
                    Color32::from_rgba_unmultiplied(220, 50, 60, (220.0 * hover_t) as u8)
                } else {
                    alpha(Color32::WHITE, (28.0 * hover_t) as u8)
                };
                painter.rect_filled(cell.shrink(2.0), Rounding::same(6.0), fill);
            }
            let ink = Color32::from_rgb(235, 245, 255);
            let c = cell.center();
            let stroke = Stroke::new(1.6, ink);
            if kind == 0 {
                painter.line_segment(
                    [egui::pos2(c.x - 5.0, c.y), egui::pos2(c.x + 5.0, c.y)],
                    stroke,
                );
            } else {
                painter.line_segment(
                    [egui::pos2(c.x - 4.5, c.y - 4.5), egui::pos2(c.x + 4.5, c.y + 4.5)],
                    stroke,
                );
                painter.line_segment(
                    [egui::pos2(c.x + 4.5, c.y - 4.5), egui::pos2(c.x - 4.5, c.y + 4.5)],
                    stroke,
                );
            }
            if hit.clicked() {
                if kind == 0 {
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                } else {
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
        }
    }

    // -------------------------------------------------------------- home --

    pub(super) fn cinematic_home(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let painter = ui.painter().with_clip_rect(rect);
        let ready = self.time > 0.8;
        let enter = cx_ease(self.page_enter.clamp(0.0, 1.0));
        let slide = (1.0 - enter) * 14.0;

        // Smooth blue backdrop, like the reference launcher.
        let top_c = Color32::from_rgb(66, 148, 220);
        let bot_c = Color32::from_rgb(30, 86, 142);
        let gsteps = 32;
        for i in 0..gsteps {
            let t = i as f32 / gsteps as f32;
            let col = cx_mix(top_c, bot_c, t);
            let y0 = rect.top() + rect.height() * t;
            let y1 = rect.top() + rect.height() * ((i + 1) as f32 / gsteps as f32) + 1.0;
            painter.rect_filled(
                Rect::from_min_max(egui::pos2(rect.left(), y0), egui::pos2(rect.right(), y1)),
                Rounding::ZERO,
                col,
            );
        }

        let inst = self.current();
        let loader = match inst.loader.as_str() {
            "ornithe" => "Ornithe",
            "vanilla" => "Vanilla",
            _ => "Fabric",
        };
        let display_name = self
            .session
            .as_ref()
            .map(|s| s.username.clone())
            .filter(|n| !n.trim().is_empty())
            .unwrap_or_else(|| {
                if self.config.username.trim().is_empty() {
                    "Player".to_string()
                } else {
                    self.config.username.clone()
                }
            });

        let col_w = (rect.width() * 0.62).clamp(420.0, 700.0);
        let col_x = rect.center().x - col_w * 0.5;
        let mut y = rect.top() + 16.0 + slide;

        // Big centered 3D wordmark.
        let mark_size = (col_w / 12.2).clamp(32.0, 46.0);
        cx_wordmark(
            &painter,
            egui::pos2(rect.center().x, y),
            Align2::CENTER_TOP,
            "NOXILCLIENT",
            mark_size,
            4.0,
        );
        y += 68.0;

        // Java | Bedrock switch, right aligned above the selectors.
        let seg = Rect::from_min_size(egui::pos2(col_x + col_w - 128.0, y), Vec2::new(128.0, 26.0));
        painter.rect_filled(seg, Rounding::same(13.0), Color32::from_rgba_unmultiplied(10, 40, 78, 170));
        painter.rect_stroke(seg, Rounding::same(13.0), Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 34)));
        let half = seg.width() * 0.5;
        for (ei, ename) in ["Java", "Bedrock"].iter().enumerate() {
            let cell = Rect::from_min_size(egui::pos2(seg.left() + ei as f32 * half, seg.top()), Vec2::new(half, seg.height()));
            let hit = ui.interact(cell, egui::Id::new(("home-edition", ei)), Sense::click());
            if hit.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            let active = self.edition as usize == ei;
            if active {
                painter.rect_filled(cell.shrink(2.5), Rounding::same(10.0), v_main());
            }
            painter.text(
                cell.center(),
                Align2::CENTER_CENTER,
                *ename,
                FontId::proportional(10.4),
                if active { Color32::from_rgb(26, 20, 4) } else { Color32::from_rgb(214, 233, 252) },
            );
            if hit.clicked() {
                self.edition = ei as u8;
            }
        }

        let field = |r: Rect, hover: f32, painter: &egui::Painter| {
            let fill = cx_mix(
                Color32::from_rgba_unmultiplied(255, 255, 255, 26),
                Color32::from_rgba_unmultiplied(255, 255, 255, 48),
                hover,
            );
            painter.rect_filled(r, Rounding::same(4.0), fill);
            painter.rect_stroke(
                r,
                Rounding::same(4.0),
                Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 34)),
            );
        };

        // VERSION selector.
        painter.text(
            egui::pos2(col_x + 2.0, y),
            Align2::LEFT_CENTER,
            "Version",
            FontId::proportional(10.2),
            Color32::from_rgb(226, 240, 255),
        );
        y += 16.0;
        let ver = Rect::from_min_size(egui::pos2(col_x, y), Vec2::new(col_w, 42.0));
        let ver_hit = ui.interact(ver, egui::Id::new("home-version-field"), Sense::click());
        if ver_hit.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        let ver_h = ui.ctx().animate_bool_with_time(egui::Id::new("home-version-field-hover"), ver_hit.hovered(), 0.14);
        field(ver, ver_h, &painter);
        let ver_text = if self.edition == 1 {
            "Bedrock Edition".to_string()
        } else {
            format!("{}  ·  {}", inst.name, loader)
        };
        painter.text(
            egui::pos2(ver.left() + 16.0, ver.center().y),
            Align2::LEFT_CENTER,
            cx_truncate(&painter, &ver_text, &FontId::proportional(12.4), ver.width() - 54.0),
            FontId::proportional(12.4),
            Color32::WHITE,
        );
        cx_chevron(&painter, egui::pos2(ver.right() - 20.0, ver.center().y), 3.4, Color32::from_rgb(220, 236, 252));
        let ver_chev_open = self.version_menu;
        if ver_hit.clicked() && self.edition == 0 {
            self.version_menu = !self.version_menu;
        }
        let mut y_after_ver = ver.bottom() + 16.0;
        if self.version_menu && self.edition == 0 {
            let listed = self.instances.clone();
            let row_h = 34.0;
            let list_h = (listed.len() as f32 * row_h + 8.0).max(row_h + 8.0);
            let list_rect = Rect::from_min_size(
                egui::pos2(col_x, ver.bottom() + 4.0 + slide),
                Vec2::new(col_w, list_h),
            );
            painter.rect_filled(
                list_rect.translate(Vec2::new(0.0, 5.0)),
                Rounding::same(3.0),
                Color32::from_rgba_unmultiplied(8, 28, 54, 110),
            );
            painter.rect_filled(list_rect, Rounding::same(3.0), Color32::from_rgb(23, 63, 110));
            painter.rect_stroke(
                list_rect,
                Rounding::same(3.0),
                Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 34)),
            );
            let mut pick_ver: Option<usize> = None;
            for (i, item) in listed.iter().enumerate() {
                let row = Rect::from_min_size(
                    egui::pos2(list_rect.left() + 4.0, list_rect.top() + 4.0 + i as f32 * row_h),
                    Vec2::new(list_rect.width() - 8.0, row_h),
                );
                let hit = ui.interact(row, egui::Id::new(("home-ver-item", i)), Sense::click());
                if hit.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                let hov = ui.ctx().animate_bool_with_time(
                    egui::Id::new(("home-ver-item-h", i)),
                    hit.hovered(),
                    0.12,
                );
                if hov > 0.01 {
                    painter.rect_filled(
                        row,
                        Rounding::same(3.0),
                        Color32::from_rgba_unmultiplied(255, 255, 255, (20.0 * hov) as u8),
                    );
                }
                let sel = i == self.selected;
                let ink = if sel {
                    v_main()
                } else {
                    cx_mix(Color32::WHITE, v_light(), hov)
                };
                painter.text(
                    egui::pos2(row.left() + 12.0, row.center().y),
                    Align2::LEFT_CENTER,
                    cx_truncate(&painter, &item.name, &FontId::proportional(12.2), row.width() - 92.0),
                    FontId::proportional(12.2),
                    ink,
                );
                painter.text(
                    egui::pos2(row.right() - 12.0, row.center().y),
                    Align2::RIGHT_CENTER,
                    &item.mc_version,
                    FontId::proportional(10.0),
                    Color32::from_rgb(205, 228, 250),
                );
                if hit.clicked() {
                    pick_ver = Some(i);
                }
            }
            if let Some(i) = pick_ver {
                self.select_instance(i);
                self.version_menu = false;
            }
            let pointer = ui.ctx().pointer_latest_pos();
            let clicked_out = ui.ctx().input(|i| i.pointer.any_click())
                && pointer
                    .map(|p| !list_rect.contains(p) && !ver.contains(p))
                    .unwrap_or(false);
            if clicked_out {
                self.version_menu = false;
            }
            y_after_ver = list_rect.bottom() + 16.0;
        }
        let _ = ver_chev_open;
        y = y_after_ver;

        // PROFILE selector.
        painter.text(
            egui::pos2(col_x + 2.0, y),
            Align2::LEFT_CENTER,
            "Profile",
            FontId::proportional(10.2),
            Color32::from_rgb(226, 240, 255),
        );
        y += 16.0;
        let prof = Rect::from_min_size(egui::pos2(col_x, y), Vec2::new(col_w, 42.0));
        let prof_hit = ui.interact(prof, egui::Id::new("home-profile-field"), Sense::click());
        if prof_hit.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        let prof_h = ui.ctx().animate_bool_with_time(egui::Id::new("home-profile-field-hover"), prof_hit.hovered(), 0.14);
        field(prof, prof_h, &painter);
        if let Some(h) = &self.head {
            let head = Rect::from_min_size(prof.left_top() + Vec2::new(10.0, 7.0), Vec2::splat(28.0));
            rounded_image(&painter, h, head, uv_full(), 3.0, Color32::WHITE);
        }
        painter.text(
            egui::pos2(prof.left() + 48.0, prof.center().y),
            Align2::LEFT_CENTER,
            cx_truncate(&painter, &display_name, &FontId::proportional(12.4), prof.width() - 84.0),
            FontId::proportional(12.4),
            Color32::WHITE,
        );
        cx_chevron(&painter, egui::pos2(prof.right() - 20.0, prof.center().y), 3.4, Color32::from_rgb(220, 236, 252));
        if prof_hit.clicked() {
            self.accounts_open = true;
        }
        y += 42.0 + 16.0;

        // Big gold LAUNCH button, like the reference.
        let launch = Rect::from_min_size(egui::pos2(col_x, y), Vec2::new(col_w, 58.0));
        let running = self.game_alive();
        let launching = self.launching.load(std::sync::atomic::Ordering::Relaxed);
        let btn_hit = ui.interact(launch, egui::Id::new("home-launch-btn"), Sense::click());
        if btn_hit.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        let hover = ui.ctx().animate_bool_with_time(egui::Id::new("home-launch-hover"), btn_hit.hovered(), 0.15);
        let pressed = btn_hit.is_pointer_button_down_on();
        let br = if pressed { launch.translate(Vec2::new(0.0, 2.0)) } else { launch };
        let shade = Color32::from_rgb(156, 112, 0);
        painter.rect_filled(br.translate(Vec2::new(0.0, 3.0)), Rounding::same(3.0), shade);
        let fillc = if running {
            cx_mix(Color32::from_rgb(232, 66, 72), Color32::from_rgb(200, 46, 54), hover)
        } else {
            cx_mix(Color32::from_rgb(245, 184, 0), Color32::from_rgb(255, 208, 60), hover)
        };
        painter.rect_filled(br, Rounding::same(3.0), fillc);
        let label = if running {
            "STOP GAME"
        } else if launching {
            "LAUNCHING..."
        } else {
            "LAUNCH"
        };
        painter.text(
            br.center(),
            Align2::CENTER_CENTER,
            label,
            display_font(19.5),
            Color32::from_rgb(26, 20, 4),
        );
        if btn_hit.clicked() && ready && !launching {
            if running {
                self.stop_game();
            } else if self.edition == 1 {
                self.start_bedrock("Bedrock");
            } else {
                self.play();
            }
        }
        if ready && !launching && ui.ctx().input(|i| i.key_pressed(egui::Key::Enter)) {
            if running {
                self.stop_game();
            } else if self.edition == 0 {
                self.play();
            }
        }
        y += 58.0 + 24.0;

        // NEWS grid: 2 columns of cards, like the reference.
        painter.text(
            egui::pos2(col_x + 2.0, y),
            Align2::LEFT_CENTER,
            "NEWS",
            display_font(10.2),
            Color32::from_rgb(235, 246, 255),
        );
        y += 18.0;
        let mut items: Vec<(String, String)> = self
            .site_news
            .iter()
            .take(4)
            .map(|n| (n.title.clone(), n.subtitle.clone()))
            .collect();
        if items.is_empty() {
            items.push(("Added Instances".into(), "Potato performance instances tweaked to worth every FPS of your hardware.".into()));
            items.push(("Mod compatibility".into(), "Auto checks for mod compatibility with the selected version.".into()));
            items.push(("Noxil Marketplace".into(), "Buy, create and equip capes with Noxil Coins.".into()));
            items.push(("Mod Antivirus coming".into(), "Scan and fix mod issues before launch.".into()));
        }
        while items.len() < 4 {
            items.push(("Built-in Mod Antivirus".into(), "Crash fixes and mod scanning are coming to Noxil Client.".into()));
        }
        let gap = 12.0;
        let card_w = (col_w - gap) * 0.5;
        let card_h = 80.0;
        let mut clicked_news = false;
        for (i, (title, sub)) in items.iter().take(4).enumerate() {
            let cx_i = i % 2;
            let cy_i = i / 2;
            let card = Rect::from_min_size(
                egui::pos2(col_x + cx_i as f32 * (card_w + gap), y + cy_i as f32 * (card_h + gap)),
                Vec2::new(card_w, card_h),
            );
            if card.bottom() > rect.bottom() + 4.0 {
                break;
            }
            let hit = ui.interact(card, egui::Id::new(("home-news-card", i)), Sense::click());
            if hit.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            let nh = ui.ctx().animate_bool_with_time(egui::Id::new(("home-news-card-hover", i)), hit.hovered(), 0.14);
            painter.rect_filled(
                card,
                Rounding::same(4.0),
                cx_mix(Color32::from_rgba_unmultiplied(255, 255, 255, 24), Color32::from_rgba_unmultiplied(255, 255, 255, 44), nh),
            );
            painter.rect_stroke(
                card,
                Rounding::same(4.0),
                Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 32)),
            );
            let thumb = Rect::from_min_size(card.left_top() + Vec2::new(10.0, 12.0), Vec2::new(56.0, 56.0));
            painter.rect_filled(thumb, Rounding::same(3.0), Color32::from_rgb(30, 86, 146));
            painter.rect_stroke(thumb, Rounding::same(3.0), Stroke::new(1.0, alpha(v_main(), 150)));
            cx_noxil_mark(&painter, thumb.center(), 6.2, v_main());
            let tx = thumb.right() + 10.0;
            let tw = card.right() - tx - 10.0;
            painter.text(egui::pos2(tx, card.top() + 18.0), Align2::LEFT_CENTER, "News", FontId::proportional(8.8), Color32::from_rgb(210, 230, 250));
            let tf = FontId::proportional(11.0);
            let lines = cx_wrap(&painter, title, &tf, tw, 2);
            let mut ty = card.top() + 27.0;
            for line in lines {
                painter.text(egui::pos2(tx, ty), Align2::LEFT_TOP, line, tf.clone(), Color32::WHITE);
                ty += 13.5;
            }
            painter.text(
                egui::pos2(tx, ty + 2.0),
                Align2::LEFT_TOP,
                cx_truncate(&painter, sub, &FontId::proportional(8.8), tw),
                FontId::proportional(8.8),
                Color32::from_rgb(200, 224, 248),
            );
            if hit.clicked() {
                clicked_news = true;
            }
        }
        if clicked_news {
            self.go(Page::News);
        }
    }

    /// Dark glass backdrop of floating menus (no blur, keeps frames cheap).
    fn frost_menu_backdrop(&self, painter: &egui::Painter, menu: Rect) {
        painter.rect_filled(
            menu.translate(Vec2::new(0.0, 8.0)),
            Rounding::same(12.0),
            alpha(Color32::BLACK, 100),
        );
        painter.rect_filled(menu, Rounding::same(12.0), Color32::from_rgb(26, 26, 32));
        painter.rect_stroke(
            menu,
            Rounding::same(12.0),
            Stroke::new(1.0, alpha(Color32::WHITE, 26)),
        );
    }

    /// Bottom-right frosted glass "Supported Versions" card.
    pub(super) fn cinematic_supported_card(&mut self, ui: &mut egui::Ui, card: Rect) {
        let full = ui.max_rect();
        self.frost_glass(
            &ui.painter().with_clip_rect(full),
            full,
            card,
            16.0,
            Color32::from_rgba_unmultiplied(18, 56, 100, 215),
            alpha(v_light(), 64),
            true,
        );
        let painter = ui.painter().with_clip_rect(card);
        let pad = 16.0;

        // Animated shimmer along the top edge.
        let shimmer = (self.time * 0.55).sin() * 0.5 + 0.5;
        let sx = card.left() + pad + shimmer * (card.width() - pad * 2.0);
        for (dx, w, a) in [(0.0, 34.0, 26.0), (10.0, 14.0, 40.0)] {
            let seg = Rect::from_min_max(
                egui::pos2((sx + dx - w * 0.5).clamp(card.left() + pad, card.right() - pad), card.top() + 2.0),
                egui::pos2((sx + dx + w * 0.5).clamp(card.left() + pad, card.right() - pad), card.top() + 4.0),
            );
            if seg.width() > 1.0 {
                painter.rect_filled(seg, Rounding::same(1.0), alpha(Color32::WHITE, a as u8));
            }
        }

        // Header: title + version badge.
        cx_outline(
            &painter,
            egui::pos2(card.left() + pad, card.top() + 25.0),
            Align2::LEFT_CENTER,
            "Supported Versions",
            display_font(14.2),
            Color32::WHITE,
            0.9,
        );
        let range = if self.supported_tab == 0 {
            "1.21.11 - 26.3"
        } else {
            "1.8.9"
        };
        let badge_font = FontId::proportional(9.2);
        let badge_w = cx_text_width(&painter, range, &badge_font) + 20.0;
        let badge = Rect::from_min_size(
            egui::pos2(card.right() - pad - badge_w, card.top() + 14.0),
            Vec2::new(badge_w, 22.0),
        );
        painter.rect_filled(
            badge,
            Rounding::same(11.0),
            Color32::from_rgba_unmultiplied(255, 255, 255, 12),
        );
        painter.rect_stroke(
            badge,
            Rounding::same(11.0),
            Stroke::new(1.0, alpha(v_light(), 58)),
        );
        painter.text(
            badge.center(),
            Align2::CENTER_CENTER,
            range,
            badge_font,
            Color32::from_rgb(240, 240, 246),
        );

        // Loader tabs.
        let track = Rect::from_min_size(
            egui::pos2(card.left() + pad, card.top() + 46.0),
            Vec2::new(card.width() - pad * 2.0, 34.0),
        );
        if let Some(tab) = cx_segment_row(
            ui,
            &painter,
            track,
            "supported-tab",
            &["Fabric", "Ornithe"],
            self.supported_tab.min(1),
            9.8,
        ) {
            self.supported_tab = tab;
            if tab == 0 {
                self.draft.loader = "fabric".into();
                if self.draft.mc_version == "1.8.9" {
                    self.draft.mc_version = "1.21.11".into();
                }
            } else {
                self.draft.loader = "ornithe".into();
                self.draft.mc_version = "1.8.9".into();
            }
        }

        // Feature list with violet dots and violet checks on the right.
        let features = [
            "All client modules",
            "Built-in dynamic optimization",
            "Smart memory management",
            "Enhanced PvP rendering",
            "Custom HUD & themes",
            "Cross-version asset support",
        ];
        let list_top = card.top() + 92.0;
        let row_h = 23.5;
        let enter_t = self.page_enter;
        for (index, feature) in features.iter().enumerate() {
            let cy = list_top + index as f32 * row_h + row_h * 0.5;
            let reveal = ((enter_t - 0.18 - index as f32 * 0.05) / 0.34).clamp(0.0, 1.0);
            let reveal = cx_ease(reveal);
            let dot_x = card.left() + pad + 4.0;
            radial_glow(
                &painter,
                egui::pos2(dot_x, cy),
                9.0,
                v_main(),
                (70.0 * reveal) as u8,
            );
            painter.circle_filled(
                egui::pos2(dot_x, cy),
                1.8,
                alpha(v_main(), (255.0 * reveal) as u8),
            );
            painter.text(
                egui::pos2(dot_x + 10.0, cy),
                Align2::LEFT_CENTER,
                *feature,
                FontId::proportional(11.2),
                alpha(Color32::from_rgb(228, 224, 240), (255.0 * reveal) as u8),
            );
            let check_x = card.right() - pad - 7.0;
            cx_check(
                &painter,
                egui::pos2(check_x, cy),
                4.4,
                v_light(),
                reveal,
            );
        }

        // Footer: evenly spaced real brand icons.
        let divider_y = card.bottom() - 44.0;
        painter.line_segment(
            [
                egui::pos2(card.left() + pad, divider_y),
                egui::pos2(card.right() - pad, divider_y),
            ],
            Stroke::new(1.0, alpha(Color32::WHITE, 20)),
        );
        let allowed: &[&str] = if self.supported_tab == 0 {
            &["Minecraft", "Fabric", "Sodium", "Iris", "OptiFine"]
        } else {
            &["Minecraft", "OptiFine"]
        };
        let shown_brands: Vec<(usize, &egui::TextureHandle, &'static str)> = self
            .brand_icons
            .iter()
            .enumerate()
            .filter(|(_, (_, name))| allowed.contains(name))
            .map(|(index, (texture, name))| (index, texture, *name))
            .collect();
        let count = shown_brands.len();
        if count > 0 {
            let tile = 20.0;
            let inner_w = card.width() - pad * 2.0;
            let spacing = if count > 1 {
                ((inner_w - count as f32 * tile) / (count - 1) as f32).clamp(8.0, 34.0)
            } else {
                0.0
            };
            let total = count as f32 * tile + (count.saturating_sub(1)) as f32 * spacing;
            let start_x = card.left() + (card.width() - total) * 0.5;
            let icon_y = card.bottom() - 22.0;
            for (index, (_, texture, name)) in shown_brands.iter().enumerate() {
                let rect = Rect::from_min_size(
                    egui::pos2(start_x + index as f32 * (tile + spacing), icon_y - tile * 0.5),
                    Vec2::splat(tile),
                );
                let hit = ui
                    .interact(
                        rect,
                        egui::Id::new(("supported-brand", index)),
                        Sense::hover(),
                    )
                    .on_hover_text(*name);
                let hover = ui.ctx().animate_bool_with_time(
                    egui::Id::new(("supported-brand-hover", index)),
                    hit.hovered(),
                    0.15,
                );
                if hover > 0.01 {
                    radial_glow(&painter, rect.center(), 20.0, v_main(), (60.0 * hover) as u8);
                    painter.rect_filled(
                        rect.expand(3.0),
                        Rounding::same(8.0),
                        alpha(Color32::WHITE, (18.0 * hover) as u8),
                    );
                }
                let size = texture.size();
                if size[0] > 0 && size[1] > 0 {
                    let aspect = size[0] as f32 / size[1] as f32;
                    let scale = 1.0 + 0.12 * hover;
                    let (w, h) = if aspect >= 1.0 {
                        (tile * scale, tile * scale / aspect)
                    } else {
                        (tile * scale * aspect, tile * scale)
                    };
                    let img = Rect::from_center_size(rect.center(), Vec2::new(w, h));
                    let tint = cx_mix(
                        Color32::from_rgba_unmultiplied(255, 255, 255, 225),
                        Color32::WHITE,
                        hover,
                    );
                    painter.image(texture.id(), img, uv_full(), tint);
                }
            }
        }
    }

    pub(super) fn glossy_instances(&mut self, ui: &mut egui::Ui) {
        let area = ui.max_rect();
        let inner_w = (area.width() - 6.0).max(520.0);
        ui.set_width(inner_w);
        if self.edition == 1 {
            let mut pick: Option<&'static str> = None;
            egui::ScrollArea::vertical()
                .id_salt("cine-bedrock-scroll")
                .max_height(area.height().max(120.0))
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.set_width(inner_w);
                    ui.spacing_mut().item_spacing = Vec2::new(0.0, 0.0);
                    pick = self.bedrock_edition_grid(ui, area, inner_w);
                });
            if let Some(version) = pick {
                self.start_bedrock(version);
            }
            return;
        }

        let mut select_request: Option<usize> = None;
        let mut install_version: Option<&'static str> = None;
        let mut import_clicked = false;
        let listed = self.instances.clone();
        let total_hours: f32 = listed.iter().map(|i| i.playtime_secs as f32 / 3600.0).sum();
        let now_s = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        // One row per Minecraft version: prefer the selected instance.
        let mut unique_installed: Vec<usize> = Vec::new();
        for (i, item) in listed.iter().enumerate() {
            if let Some(pos) = unique_installed
                .iter()
                .position(|&j| listed[j].mc_version == item.mc_version)
            {
                if i == self.selected {
                    unique_installed[pos] = i;
                }
            } else {
                unique_installed.push(i);
            }
        }

        egui::ScrollArea::vertical()
            .id_salt("cine-instances-scroll")
            .max_height(area.height().max(120.0))
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_width(inner_w);
                ui.spacing_mut().item_spacing = Vec2::new(0.0, 0.0);

                // ---- Top row: total playtime + Import folder ----
                let (top_row, _) = ui.allocate_exact_size(Vec2::new(inner_w, 30.0), Sense::hover());
                let tp = ui.painter().with_clip_rect(area);
                tp.text(
                    egui::pos2(top_row.left() + 2.0, top_row.center().y),
                    Align2::LEFT_CENTER,
                    format!("Total playtime with Noxil Client: {:.1} hours", total_hours),
                    FontId::proportional(10.2),
                    MUTED,
                );
                let import_btn = Rect::from_min_size(
                    egui::pos2(top_row.right() - 96.0, top_row.top() + 2.0),
                    Vec2::new(94.0, 26.0),
                );
                let ihit = ui.interact(import_btn, egui::Id::new("versions-import-folder"), Sense::click());
                if ihit.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                let ih = ui.ctx().animate_bool_with_time(
                    egui::Id::new("versions-import-hover"),
                    ihit.hovered(),
                    0.14,
                );
                tp.rect_filled(
                    import_btn,
                    Rounding::same(3.0),
                    cx_mix(
                        Color32::from_rgba_unmultiplied(255, 255, 255, 22),
                        Color32::from_rgba_unmultiplied(255, 255, 255, 42),
                        ih,
                    ),
                );
                tp.rect_stroke(
                    import_btn,
                    Rounding::same(3.0),
                    Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 40)),
                );
                tp.text(
                    import_btn.center(),
                    Align2::CENTER_CENTER,
                    "Import folder",
                    FontId::proportional(10.0),
                    Color32::WHITE,
                );
                if ihit.clicked() {
                    import_clicked = true;
                }
                ui.add_space(10.0);

                // ---- INSTALLED ----
                let (h1, _) = ui.allocate_exact_size(Vec2::new(inner_w, 18.0), Sense::hover());
                let hp = ui.painter().with_clip_rect(area);
                paint_display_text(
                    &hp,
                    h1.left() + 1.0,
                    h1.top() + 2.0,
                    "INSTALLED",
                    display_font(9.5),
                    v_light(),
                    1.4,
                );
                ui.add_space(6.0);
                for &index in &unique_installed {
                    let item = &listed[index];
                    let (row, resp) = ui.allocate_exact_size(Vec2::new(inner_w, 46.0), Sense::click());
                    ui.add_space(3.0);
                    let rp = ui.painter().with_clip_rect(area);
                    let selected = index == self.selected;
                    let hover = ui.ctx().animate_bool_with_time(
                        egui::Id::new(("cine-inst-row-h", index)),
                        resp.hovered(),
                        0.12,
                    );
                    let fill = cx_mix(
                        Color32::from_rgba_unmultiplied(255, 255, 255, if selected { 24 } else { 12 }),
                        Color32::from_rgba_unmultiplied(255, 255, 255, 34),
                        hover,
                    );
                    rp.rect_filled(row, Rounding::same(3.0), fill);
                    rp.rect_stroke(
                        row,
                        Rounding::same(3.0),
                        Stroke::new(
                            if selected { 1.4 } else { 1.0 },
                            if selected {
                                alpha(v_main(), 210)
                            } else {
                                Color32::from_rgba_unmultiplied(255, 255, 255, 26)
                            },
                        ),
                    );
                    rp.text(
                        egui::pos2(row.left() + 14.0, row.center().y - 8.0),
                        Align2::LEFT_CENTER,
                        cx_truncate(&rp, &item.name, &display_font(11.6), row.width() - 160.0),
                        display_font(11.8),
                        Color32::WHITE,
                    );
                    let loader = match item.loader.as_str() {
                        "ornithe" => "Ornithe",
                        "vanilla" => "Vanilla",
                        _ => "Fabric",
                    };
                    let last = if item.last_played > 0 {
                        let days = now_s.saturating_sub(item.last_played) / 86400;
                        if days == 0 { "Played today".to_string() } else { format!("Played {}d ago", days) }
                    } else {
                        "Never played".to_string()
                    };
                    let sub = format!(
                        "{} · {} · Release · {:.2} hours played · {}",
                        item.mc_version,
                        loader,
                        item.playtime_secs as f32 / 3600.0,
                        last
                    );
                    rp.text(
                        egui::pos2(row.left() + 14.0, row.center().y + 9.0),
                        Align2::LEFT_CENTER,
                        cx_truncate(&rp, &sub, &FontId::proportional(9.2), row.width() - 130.0),
                        FontId::proportional(9.4),
                        Color32::from_rgb(205, 228, 250),
                    );
                    let manage = Rect::from_min_size(
                        egui::pos2(row.right() - 88.0, row.center().y - 14.0),
                        Vec2::new(76.0, 28.0),
                    );
                    let mhit = ui.interact(manage, egui::Id::new(("cine-inst-manage", index)), Sense::click());
                    if mhit.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    let mh = ui.ctx().animate_bool_with_time(
                        egui::Id::new(("cine-inst-manage-h", index)),
                        mhit.hovered(),
                        0.12,
                    );
                    rp.rect_filled(
                        manage,
                        Rounding::same(3.0),
                        cx_mix(
                            Color32::from_rgba_unmultiplied(255, 255, 255, 28),
                            alpha(v_main(), 210),
                            mh,
                        ),
                    );
                    rp.text(
                        manage.center(),
                        Align2::CENTER_CENTER,
                        if selected { "Selected" } else { "Manage" },
                        FontId::proportional(10.0),
                        if mh > 0.4 { Color32::from_rgb(26, 20, 4) } else { Color32::WHITE },
                    );
                    if resp.clicked() || mhit.clicked() {
                        select_request = Some(index);
                    }
                }
                ui.add_space(12.0);

                // ---- AVAILABLE header + filter bar ----
                let (h2, _) = ui.allocate_exact_size(Vec2::new(inner_w, 20.0), Sense::hover());
                let hp2 = ui.painter().with_clip_rect(area);
                paint_display_text(
                    &hp2,
                    h2.left() + 1.0,
                    h2.top() + 2.0,
                    "AVAILABLE",
                    display_font(9.5),
                    v_light(),
                    1.4,
                );
                ui.add_space(4.0);
                let (bar, _) = ui.allocate_exact_size(Vec2::new(inner_w, 36.0), Sense::hover());
                let bp = ui.painter().with_clip_rect(area);
                let seg_w = 150.0;
                let search_w = 236.0;
                let seg = Rect::from_min_size(
                    egui::pos2(bar.right() - search_w - seg_w - 12.0, bar.top() + 3.0),
                    Vec2::new(seg_w, 28.0),
                );
                let seg_sel = if self.versions_preview { 1 } else { 0 };
                if let Some(i) = cx_segment_row(
                    ui,
                    &bp,
                    seg,
                    "versions-channel",
                    &["Release", "Preview"],
                    seg_sel,
                    9.4,
                ) {
                    self.versions_preview = i == 1;
                }
                let srect = Rect::from_min_size(
                    egui::pos2(bar.right() - search_w, bar.top() + 2.0),
                    Vec2::new(search_w, 32.0),
                );
                cx_input_frame(&bp, srect, 4.0);
                cx_search_icon(&bp, egui::pos2(srect.left() + 16.0, srect.center().y), 5.0, MUTED);
                ui.scope_builder(egui::UiBuilder::new().max_rect(srect), |ui| {
                    ui.put(
                        srect,
                        egui::TextEdit::singleline(&mut self.versions_query)
                            .hint_text("Search versions")
                            .frame(false)
                            .margin(egui::Margin::symmetric(30.0, 8.0)),
                    );
                });
                ui.add_space(6.0);

                // ---- AVAILABLE rows ----
                let query = self.versions_query.trim().to_lowercase();
                for version in instance::K_VERSIONS {
                    if !query.is_empty() && !version.to_lowercase().contains(&query) {
                        continue;
                    }
                    let (row, resp) = ui.allocate_exact_size(Vec2::new(inner_w, 40.0), Sense::hover());
                    let rp = ui.painter().with_clip_rect(area);
                    let installed_idx = listed.iter().position(|i| i.mc_version == *version);
                    let selected = installed_idx.is_some_and(|i| i == self.selected);
                    let hover = ui.ctx().animate_bool_with_time(
                        egui::Id::new(("ver-row-h", *version)),
                        resp.hovered(),
                        0.12,
                    );
                    rp.rect_filled(
                        row,
                        Rounding::ZERO,
                        cx_mix(
                            Color32::from_rgba_unmultiplied(255, 255, 255, 10),
                            Color32::from_rgba_unmultiplied(255, 255, 255, 22),
                            hover,
                        ),
                    );
                    rp.line_segment(
                        [row.left_bottom(), row.right_bottom()],
                        Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 20)),
                    );
                    if selected {
                        rp.rect_filled(
                            Rect::from_min_size(row.min, Vec2::new(3.0, row.height())),
                            Rounding::ZERO,
                            v_main(),
                        );
                    }
                    rp.text(
                        egui::pos2(row.left() + 14.0, row.center().y),
                        Align2::LEFT_CENTER,
                        *version,
                        FontId::proportional(12.0),
                        Color32::WHITE,
                    );
                    let supported = matches!(*version, "26.3" | "1.21.11" | "1.8.9");
                    if let Some(idx) = installed_idx {
                        rp.text(
                            egui::pos2(row.left() + 138.0, row.center().y),
                            Align2::LEFT_CENTER,
                            "Installed on this PC",
                            FontId::proportional(10.2),
                            Color32::from_rgb(255, 224, 120),
                        );
                        let use_btn = Rect::from_min_size(
                            egui::pos2(row.right() - 88.0, row.center().y - 12.0),
                            Vec2::new(76.0, 24.0),
                        );
                        let uhit = ui.interact(use_btn, egui::Id::new(("ver-use", *version)), Sense::click());
                        if uhit.hovered() {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        let uh = ui.ctx().animate_bool_with_time(
                            egui::Id::new(("ver-use-h", *version)),
                            uhit.hovered(),
                            0.12,
                        );
                        rp.rect_filled(
                            use_btn,
                            Rounding::same(3.0),
                            cx_mix(
                                Color32::from_rgba_unmultiplied(255, 255, 255, 26),
                                alpha(v_main(), 220),
                                uh,
                            ),
                        );
                        rp.text(
                            use_btn.center(),
                            Align2::CENTER_CENTER,
                            if selected { "Selected" } else { "Select" },
                            FontId::proportional(10.0),
                            if uh > 0.4 { Color32::from_rgb(26, 20, 4) } else { Color32::WHITE },
                        );
                        if resp.clicked() || uhit.clicked() {
                            select_request = Some(idx);
                        }
                    } else {
                        rp.text(
                            egui::pos2(row.left() + 138.0, row.center().y),
                            Align2::LEFT_CENTER,
                            if supported {
                                "Supported by Noxil Client"
                            } else {
                                "Not supported by Noxil Client"
                            },
                            FontId::proportional(10.2),
                            if supported {
                                Color32::from_rgb(255, 232, 150)
                            } else {
                                Color32::from_rgb(205, 228, 250)
                            },
                        );
                        let btn = Rect::from_min_size(
                            egui::pos2(row.right() - 88.0, row.center().y - 12.0),
                            Vec2::new(76.0, 24.0),
                        );
                        let bhit = ui.interact(btn, egui::Id::new(("ver-install", *version)), Sense::click());
                        if bhit.hovered() {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        let bh = ui.ctx().animate_bool_with_time(
                            egui::Id::new(("ver-install-h", *version)),
                            bhit.hovered(),
                            0.12,
                        );
                        rp.rect_filled(btn, Rounding::same(3.0), cx_mix(v_main(), v_light(), bh));
                        rp.text(
                            btn.center(),
                            Align2::CENTER_CENTER,
                            "Install",
                            FontId::proportional(10.6),
                            Color32::from_rgb(26, 20, 4),
                        );
                        if bhit.clicked() {
                            install_version = Some(*version);
                        }
                    }
                }
                ui.add_space(14.0);
            });

        if import_clicked {
            self.toast(
                Level::Info,
                "Copy a folder into ~/.local/share/GlacierClient/instances to import it",
            );
        }
        if let Some(index) = select_request {
            self.select_instance(index);
        }
        if let Some(version) = install_version {
            let existing = self.instances.iter().position(|i| i.mc_version == version);
            if let Some(index) = existing {
                self.select_instance(index);
                self.toast(Level::Info, format!("Selected {}", version));
            } else {
                let mut created = instance::create_instance(version, version, "");
                created.loader = instance::loader_for_version(version);
                created.renderer = instance::renderer_for_version(version);
                created.save();
                self.instances = instance::list_instances();
                if let Some(index) = self.instances.iter().position(|item| item.name == created.name) {
                    self.select_instance(index);
                    self.toast(Level::Ok, format!("Installed {}", version));
                }
            }
        }
    }

    /// Launches Bedrock through BedrockOnLinux with Noxil Client injected and
    /// FPS Boost enabled. If Bedrock is already running, it injects into it.
    fn start_bedrock(&mut self, version: &str) {
        let Some(dll) = noxil_bedrock_dll_path() else {
            self.toast(
                Level::Warn,
                "NoxilClient.dll not found (Scaricati/NoxilClient-Bedrock or Documenti/noxil-bedrock-client/dist)".to_string(),
            );
            return;
        };
        if let Err(error) = prepare_noxil_bedrock(&dll) {
            self.toast(
                Level::Warn,
                format!("Could not prepare Noxil Client for Bedrock: {}", error),
            );
            return;
        }
        let Some(path) = bedrock_launcher_path() else {
            // BedrockOnLinux is missing: download it now, then launch Bedrock
            // through it with Noxil Client already prepared.
            self.toast(
                Level::Ok,
                "BedrockOnLinux not found · installing it now…".to_string(),
            );
            let dll_for_thread = dll.clone();
            std::thread::spawn(move || {
                match install_bedrock_on_linux() {
                    Ok(path) => {
                        let _ = prepare_noxil_bedrock(&dll_for_thread);
                        let spawn = std::process::Command::new(&path)
                            .arg("play")
                            .stdin(std::process::Stdio::null())
                            .stdout(std::process::Stdio::null())
                            .stderr(std::process::Stdio::null())
                            .spawn();
                        if let Err(e) = spawn {
                            log_bedrock_install(&format!("could not start BedrockOnLinux: {}", e));
                        }
                    }
                    Err(e) => log_bedrock_install(&format!("BedrockOnLinux install failed: {}", e)),
                }
            });
            return;
        };
        let running = bedrock_game_running();
        let mut command = std::process::Command::new(&path);
        if running {
            command.arg("inject").arg(&dll);
        } else {
            command.arg("play");
        }
        command
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null());
        match command.spawn() {
            Ok(_) => self.toast(
                Level::Ok,
                if running {
                    format!("Injecting Noxil Client + FPS Boost · {}", version)
                } else {
                    format!("Launching Bedrock {} with Noxil Client + FPS Boost", version)
                },
            ),
            Err(error) => self.toast(
                Level::Warn,
                format!("Could not start Bedrock with the injector: {}", error),
            ),
        }
    }

    /// Bedrock Edition version picker: a grid of Bedrock builds that opens the
    /// installed Bedrock launcher.
    fn bedrock_edition_grid(
        &mut self,
        ui: &mut egui::Ui,
        area: Rect,
        inner_w: f32,
    ) -> Option<&'static str> {
        let mut pick: Option<&'static str> = None;
        let (head, _) = ui.allocate_exact_size(Vec2::new(inner_w, 18.0), Sense::hover());
        let hp = ui.painter().with_clip_rect(area);
        let lw = display_text_width(&hp, "BEDROCK EDITION", display_font(9.5), 1.4);
        paint_display_text(
            &hp,
            head.left() + 1.0,
            head.top() + 2.0,
            "BEDROCK EDITION",
            display_font(9.5),
            v_light(),
            1.4,
        );
        hp.text(
            egui::pos2(head.left() + lw + 12.0, head.top() + 9.0),
            Align2::LEFT_CENTER,
            format!(
                "{} versions · opens your Bedrock launcher",
                BEDROCK_VERSIONS.len()
            ),
            FontId::proportional(10.0),
            DIM,
        );
        ui.add_space(8.0);
        let br_cols = ((inner_w / 150.0).floor() as usize).clamp(3, 8);
        let br_w = (inner_w - (br_cols - 1) as f32 * 10.0) / br_cols as f32;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(10.0, 10.0);
            for (bi, version) in BEDROCK_VERSIONS.iter().enumerate() {
                let (rect, response) =
                    ui.allocate_exact_size(Vec2::new(br_w, 62.0), Sense::click());
                let ctx = ui.ctx().clone();
                let hover = ctx.animate_bool_with_time(
                    egui::Id::new(("cine-bedrock-hover", bi)),
                    response.hovered(),
                    0.15,
                );
                if response.hovered() {
                    ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                let p = ui.painter().with_clip_rect(Rect::from_min_max(
                    rect.min - Vec2::new(2.0, 2.0),
                    rect.max + Vec2::new(2.0, 4.0),
                ));
                let r = rect.translate(Vec2::new(0.0, -2.0 * hover));
                cx_card(
                    &p,
                    r,
                    12.0,
                    cx_mix(
                        Color32::from_rgb(22, 22, 28),
                        Color32::from_rgb(30, 30, 38),
                        hover,
                    ),
                    cx_mix(BORDER, alpha(v_light(), 200), hover),
                    if response.hovered() { hover } else { 0.0 },
                );
                let glyph = Rect::from_min_size(
                    r.left_top() + Vec2::new(10.0, 13.0),
                    Vec2::splat(36.0),
                );
                rounded_gradient(
                    &p,
                    glyph,
                    9.0,
                    Color32::from_rgb(72, 76, 88),
                    Color32::from_rgb(28, 30, 38),
                    false,
                );
                p.rect_stroke(
                    glyph,
                    Rounding::same(9.0),
                    Stroke::new(1.0, alpha(Color32::WHITE, 34)),
                );
                for (px, py) in [
                    (7.0, 7.0),
                    (19.0, 5.0),
                    (27.0, 14.0),
                    (10.0, 21.0),
                    (22.0, 25.0),
                    (29.0, 27.0),
                    (16.0, 14.0),
                ] {
                    p.rect_filled(
                        Rect::from_min_size(
                            glyph.left_top() + Vec2::new(px, py),
                            Vec2::splat(4.0),
                        ),
                        Rounding::same(1.0),
                        alpha(Color32::WHITE, 44),
                    );
                }
                let tx = glyph.right() + 10.0;
                let title_room = (r.right() - tx - 8.0).max(30.0);
                p.text(
                    egui::pos2(tx, r.center().y - 9.0),
                    Align2::LEFT_CENTER,
                    cx_truncate(&p, "Bedrock", &FontId::proportional(10.8), title_room),
                    FontId::proportional(10.8),
                    Color32::WHITE,
                );
                p.text(
                    egui::pos2(tx, r.center().y + 9.0),
                    Align2::LEFT_CENTER,
                    cx_truncate(
                        &p,
                        &format!("Version {}", version),
                        &FontId::proportional(9.2),
                        title_room,
                    ),
                    FontId::proportional(9.2),
                    MUTED,
                );
                if response.clicked() {
                    pick = Some(*version);
                }
            }
        });
        pick
    }

    pub(super) fn overlay_instances(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.instance_picker = false;
            return;
        }
        let screen = ctx.screen_rect();
        let instances = self.instances.clone();
        let selected = self.selected;
        let arts: Vec<Option<egui::TextureHandle>> = instances
            .iter()
            .map(|inst| {
                version_art_path(&inst.mc_version)
                    .and_then(|path| self.instance_icon(&ctx, &path.to_string_lossy()))
            })
            .collect();
        let list_h = (instances.len() as f32 * 56.0).clamp(120.0, 330.0);
        let modal_h = 104.0 + list_h + 58.0;
        let modal_w = 500.0;
        let mut pick: Option<usize> = None;
        let mut create = false;
        let mut close = false;
        egui::Area::new(egui::Id::new("cine-instance-picker"))
            .order(egui::Order::Foreground)
            .fixed_pos(egui::pos2(
                screen.center().x - modal_w * 0.5 - 18.0,
                (screen.center().y - modal_h * 0.5).max(24.0),
            ))
            .show(&ctx, |ui| {
                egui::Frame::none()
                    .fill(Color32::from_rgba_unmultiplied(18, 56, 100, 245))
                    .rounding(Rounding::same(18.0))
                    .stroke(Stroke::new(1.0, alpha(v_light(), 78)))
                    .inner_margin(egui::Margin::same(18.0))
                    .show(ui, |ui| {
                        ui.set_width(modal_w - 36.0);
                        ui.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);
                        ui.label(
                            RichText::new("CHOOSE AN INSTANCE")
                                .size(9.0)
                                .strong()
                                .color(v_light()),
                        );
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new("Pick a version to play")
                                    .size(17.0)
                                    .strong()
                                    .color(Color32::WHITE),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    let (crect, cresp) = ui.allocate_exact_size(
                                        Vec2::splat(28.0),
                                        Sense::click(),
                                    );
                                    if cresp.hovered() {
                                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                    }
                                    let cp = ui.painter().with_clip_rect(crect);
                                    if cresp.hovered() {
                                        cp.rect_filled(
                                            crect,
                                            Rounding::same(8.0),
                                            Color32::from_rgba_unmultiplied(255, 255, 255, 18),
                                        );
                                    }
                                    let c = crect.center();
                                    let st = Stroke::new(
                                        1.4,
                                        if cresp.hovered() { Color32::WHITE } else { MUTED },
                                    );
                                    cp.line_segment(
                                        [c + Vec2::new(-4.5, -4.5), c + Vec2::new(4.5, 4.5)],
                                        st,
                                    );
                                    cp.line_segment(
                                        [c + Vec2::new(4.5, -4.5), c + Vec2::new(-4.5, 4.5)],
                                        st,
                                    );
                                    if cresp.clicked() {
                                        close = true;
                                    }
                                },
                            );
                        });
                        ui.add_space(4.0);
                        egui::ScrollArea::vertical()
                            .id_salt("cine-picker-scroll")
                            .max_height(list_h)
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                let row_w = ui.available_width();
                                ui.set_width(row_w);
                                for (index, inst) in instances.iter().enumerate() {
                                    let (row, resp) = ui.allocate_exact_size(
                                        Vec2::new(row_w, 52.0),
                                        Sense::click(),
                                    );
                                    let hover = ui.ctx().animate_bool_with_time(
                                        egui::Id::new(("cine-picker-row", index)),
                                        resp.hovered(),
                                        0.15,
                                    );
                                    if resp.hovered() {
                                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                    }
                                    let p = ui.painter().with_clip_rect(row);
                                    let active = index == selected;
                                    let t = hover.max(if active { 0.5 } else { 0.0 });
                                    p.rect_filled(
                                        row,
                                        Rounding::same(12.0),
                                        cx_mix(
                                            Color32::from_rgba_unmultiplied(255, 255, 255, 10),
                                            alpha(v_light(), 42),
                                            t,
                                        ),
                                    );
                                    p.rect_stroke(
                                        row,
                                        Rounding::same(12.0),
                                        Stroke::new(
                                            1.0,
                                            cx_mix(
                                                Color32::from_rgba_unmultiplied(255, 255, 255, 20),
                                                alpha(v_light(), 150),
                                                t,
                                            ),
                                        ),
                                    );
                                    let thumb = Rect::from_min_size(
                                        row.left_top() + Vec2::new(8.0, 8.0),
                                        Vec2::new(62.0, 36.0),
                                    );
                                    if let Some(Some(texture)) = arts.get(index) {
                                        rounded_image(
                                            &p,
                                            texture,
                                            thumb,
                                            cover_uv(texture.size(), thumb),
                                            8.0,
                                            Color32::WHITE,
                                        );
                                    } else {
                                        rounded_gradient(
                                            &p,
                                            thumb,
                                            8.0,
                                            Color32::from_rgb(40, 40, 50),
                                            Color32::from_rgb(23, 23, 29),
                                            false,
                                        );
                                    }
                                    let name_font = FontId::proportional(12.0);
                                    let name = cx_truncate(
                                        &p,
                                        &inst.name,
                                        &name_font,
                                        row.width() - 190.0,
                                    );
                                    p.text(
                                        egui::pos2(thumb.right() + 11.0, row.center().y - 7.0),
                                        Align2::LEFT_CENTER,
                                        name,
                                        name_font,
                                        Color32::WHITE,
                                    );
                                    let loader = if inst.loader == "ornithe" {
                                        "Ornithe"
                                    } else if inst.loader == "vanilla" {
                                        "Vanilla"
                                    } else {
                                        "Fabric"
                                    };
                                    p.text(
                                        egui::pos2(thumb.right() + 11.0, row.center().y + 8.0),
                                        Align2::LEFT_CENTER,
                                        format!("Minecraft {} · {}", inst.mc_version, loader),
                                        FontId::proportional(9.4),
                                        MUTED,
                                    );
                                    if active {
                                        let tag = Rect::from_min_size(
                                            egui::pos2(row.right() - 62.0, row.center().y - 10.0),
                                            Vec2::new(52.0, 20.0),
                                        );
                                        p.rect_filled(
                                            tag,
                                            Rounding::same(10.0),
                                            alpha(v_main(), 150),
                                        );
                                        p.text(
                                            tag.center(),
                                            Align2::CENTER_CENTER,
                                            "Active",
                                            FontId::proportional(8.8),
                                            Color32::WHITE,
                                        );
                                    }
                                    if resp.clicked() {
                                        pick = Some(index);
                                    }
                                }
                            });
                        ui.add_space(4.0);
                        if ui
                            .add_sized(
                                [ui.available_width(), 36.0],
                                cx_soft_button("+ New instance"),
                            )
                            .clicked()
                        {
                            create = true;
                        }
                    });
            });
        if close {
            self.instance_picker = false;
        }
        if let Some(index) = pick {
            self.instance_picker = false;
            self.select_instance(index);
        }
        if create {
            self.instance_picker = false;
            let version = self.current().mc_version.clone();
            let created = instance::create_instance("New instance", &version, "fabric");
            self.instances = instance::list_instances();
            if let Some(index) = self
                .instances
                .iter()
                .position(|item| item.name == created.name)
            {
                self.select_instance(index);
            }
            self.open_config(self.selected);
            self.toast(Level::Info, "Pick a name and version, then Save");
        }
    }

    pub(super) fn glossy_friends(&mut self, ui: &mut egui::Ui) {
        if self.session.is_none() {
            let area = ui.max_rect();
            let p = ui.painter().with_clip_rect(ui.clip_rect());
            let card = Rect::from_center_size(area.center(), Vec2::new(430.0, 230.0));
            let breathe = (self.time * 1.6).sin() * 0.5 + 0.5;
            radial_glow(&p, card.center(), 220.0 + breathe * 20.0, v_main(), 44);
            cx_card(&p, card, 18.0, PANEL, BORDER, 0.0);
            let icon = Rect::from_center_size(
                egui::pos2(card.center().x, card.top() + 62.0),
                Vec2::splat(52.0),
            );
            rounded_gradient(
                &p,
                icon,
                15.0,
                v_main(),
                Color32::from_rgb(38, 38, 46),
                false,
            );
            p.rect_stroke(
                icon,
                Rounding::same(15.0),
                Stroke::new(1.0, alpha(v_pale(), 110)),
            );
            cx_nav_icon(&p, 5, icon.center(), 11.0, Color32::WHITE);
            cx_outline(
                &p,
                egui::pos2(card.center().x, card.top() + 114.0),
                Align2::CENTER_CENTER,
                "YOUR MESSAGES",
                display_font(15.0),
                Color32::WHITE,
                0.9,
            );
            p.text(
                egui::pos2(card.center().x, card.top() + 140.0),
                Align2::CENTER_CENTER,
                "Sign in to see your friends and start chatting.",
                FontId::proportional(10.4),
                MUTED,
            );
            let btn = Rect::from_center_size(
                egui::pos2(card.center().x, card.bottom() - 40.0),
                Vec2::new(150.0, 36.0),
            );
            let hit = ui.interact(btn, egui::Id::new("cine-friends-signin"), Sense::click());
            if hit.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            let hov = ui.ctx().animate_bool_with_time(
                egui::Id::new("cine-friends-signin-h"),
                hit.hovered(),
                0.15,
            );
            rounded_gradient(
                &p,
                btn,
                11.0,
                cx_mix(v_deep(), v_main(), hov),
                cx_mix(v_main(), v_light(), hov),
                true,
            );
            p.rect_stroke(btn, Rounding::same(11.0), Stroke::new(1.0, alpha(v_pale(), 84)));
            cx_outline(
                &p,
                btn.center(),
                Align2::CENTER_CENTER,
                "Sign in",
                display_font(11.4),
                Color32::WHITE,
                0.7,
            );
            if hit.clicked() {
                self.start_login();
            }
            return;
        }
        while let Ok(event) = self.friends_rx.try_recv() {
            self.handle_friends_event(event);
        }
        ui.ctx().request_repaint_after(Duration::from_secs(2));
        if self.time > self.friends_refresh_at + 8.0 {
            self.friends_refresh_at = self.time;
            let tx = self.friends_tx.clone();
            let uuid = self.friends.my_uuid.clone();
            std::thread::spawn(move || {
                if let Ok(value) = http::get_friends(&uuid) {
                    let (friends, pending) = friends::parse_friend_list(&value);
                    let _ = tx.send(friends::FriendsEvent::FriendListLoaded { friends, pending });
                }
            });
        }
        let area = ui.max_rect();
        let p = ui.painter().with_clip_rect(ui.clip_rect());
        let gap = 14.0;
        let left_w = (area.width() * 0.285).clamp(300.0, 392.0);
        let left = Rect::from_min_size(area.min, Vec2::new(left_w, area.height()));
        let right = Rect::from_min_max(
            egui::pos2(left.right() + gap, area.top()),
            area.right_bottom(),
        );
        cx_panel(&p, left, 16.0);
        cx_panel(&p, right, 16.0);

        // ---------------- Left panel ----------------
        let search_rect = Rect::from_min_size(
            left.min + Vec2::new(14.0, 14.0),
            Vec2::new(left.width() - 28.0, 36.0),
        );
        cx_input_frame(&p, search_rect, 11.0);
        cx_search_icon(
            &p,
            egui::pos2(search_rect.left() + 18.0, search_rect.center().y),
            5.4,
            MUTED,
        );
        ui.scope_builder(egui::UiBuilder::new().max_rect(search_rect), |ui| {
            ui.put(
                search_rect,
                egui::TextEdit::singleline(&mut self.friends_query)
                    .id(egui::Id::new("friends-search-input"))
                    .hint_text("Search friends…")
                    .frame(false)
                    .margin(egui::Margin::symmetric(32.0, 9.0)),
            );
        });

        let friends_list = self.friends.friends.clone();
        let query = self.friends_query.trim().to_lowercase();
        let shown: Vec<friends::Friend> = friends_list
            .iter()
            .filter(|f| query.is_empty() || f.username.to_lowercase().contains(&query))
            .cloned()
            .collect();
        let online = friends_list.iter().filter(|f| f.online).count();
        let tab_rect = Rect::from_min_size(
            egui::pos2(left.left() + 14.0, search_rect.bottom() + 12.0),
            Vec2::new(160.0, 28.0),
        );
        radial_glow(&p, tab_rect.center(), 46.0, v_main(), 40);
        rounded_gradient(
            &p,
            tab_rect,
            10.0,
            v_main(),
            v_main(),
            true,
        );
        p.rect_stroke(tab_rect, Rounding::same(10.0), Stroke::new(1.0, alpha(v_pale(), 76)));
        p.text(
            tab_rect.center(),
            Align2::CENTER_CENTER,
            format!("Friends  {}", friends_list.len()),
            display_font(10.2),
            Color32::WHITE,
        );
        p.text(
            egui::pos2(left.right() - 16.0, tab_rect.center().y),
            Align2::RIGHT_CENTER,
            format!("{} online", online),
            FontId::proportional(9.6),
            DIM,
        );
        p.line_segment(
            [
                egui::pos2(left.left() + 14.0, tab_rect.bottom() + 10.0),
                egui::pos2(left.right() - 14.0, tab_rect.bottom() + 10.0),
            ],
            Stroke::new(1.0, alpha(Color32::WHITE, 18)),
        );

        let footer_h = 96.0;
        let list_rect = Rect::from_min_max(
            egui::pos2(left.left() + 10.0, tab_rect.bottom() + 18.0),
            egui::pos2(left.right() - 10.0, left.bottom() - footer_h),
        );
        let mut pick_friend: Option<friends::Friend> = None;
        ui.scope_builder(
            egui::UiBuilder::new()
                .max_rect(list_rect)
                .layout(egui::Layout::top_down(egui::Align::Min)),
            |ui| {
                ui.set_clip_rect(list_rect);
                if shown.is_empty() {
                    let text = if friends_list.is_empty() {
                        "No friends yet. Once someone adds you back, they show up here."
                    } else {
                        "No friend matches this search."
                    };
                    let font = FontId::proportional(10.4);
                    let lines = cx_wrap(ui.painter(), text, &font, list_rect.width() - 24.0, 4);
                    ui.add_space(26.0);
                    for (i, line) in lines.iter().enumerate() {
                        ui.vertical_centered(|ui| {
                            ui.label(
                                RichText::new(line)
                                    .font(font.clone())
                                    .color(DIM),
                            );
                            let _ = i;
                        });
                    }
                }
                egui::ScrollArea::vertical()
                    .id_salt("cine-friends-list")
                    .max_height(list_rect.height())
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.set_width(list_rect.width());
                        ui.spacing_mut().item_spacing = Vec2::new(0.0, 4.0);
                        for friend in &shown {
                            let selected = self.friends.selected_friend_uuid.as_deref()
                                == Some(friend.uuid.as_str());
                            let (row, resp) = ui.allocate_exact_size(
                                Vec2::new(list_rect.width(), 48.0),
                                Sense::click(),
                            );
                            if resp.hovered() {
                                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                            }
                            let hover = ui.ctx().animate_bool_with_time(
                                egui::Id::new(("cine-friend-hover", friend.uuid.clone())),
                                resp.hovered() || selected,
                                0.15,
                            );
                            let rp = ui.painter().with_clip_rect(ui.clip_rect());
                            rp.rect_filled(
                                row,
                                Rounding::same(11.0),
                                cx_mix(
                                    Color32::TRANSPARENT,
                                    alpha(v_main(), if selected { 66 } else { 34 }),
                                    hover,
                                ),
                            );
                            if selected || resp.hovered() {
                                rp.rect_stroke(
                                    row,
                                    Rounding::same(11.0),
                                    Stroke::new(
                                        1.0,
                                        alpha(v_light(), (if selected { 80.0 } else { 42.0 } * hover) as u8),
                                    ),
                                );
                            }
                            let av = Rect::from_min_size(
                                row.left_top() + Vec2::new(7.0, 6.0),
                                Vec2::splat(36.0),
                            );
                            rp.rect_filled(av, Rounding::same(10.0), Color32::from_rgb(58, 120, 188));
                            if let Some(head) = self.friend_head(&friend.uuid, &friend.username) {
                                rp.image(head, av.shrink(1.0), uv_full(), Color32::WHITE);
                            } else {
                                rp.text(
                                    av.center(),
                                    Align2::CENTER_CENTER,
                                    friend.username.chars().next().unwrap_or('?').to_uppercase().to_string(),
                                    display_font(13.0),
                                    v_pale(),
                                );
                            }
                            let dot_c = egui::pos2(av.right() - 2.0, av.bottom() - 2.0);
                            rp.circle_filled(dot_c, 5.6, Color32::from_rgb(30, 84, 146));
                            if friend.online {
                                let pulse = 0.55 + 0.45 * (self.time * 2.4 + friend.uuid.len() as f32).sin();
                                rp.circle_filled(
                                    dot_c,
                                    3.4 + pulse * 0.5,
                                    alpha(Color32::from_rgb(74, 222, 128), (180.0 + 60.0 * pulse) as u8),
                                );
                            } else {
                                rp.circle_filled(dot_c, 3.4, Color32::from_rgb(116, 116, 126));
                            }
                            let name_font = display_font(11.6);
                            let name = cx_truncate(&rp, &friend.username, &name_font, row.width() - 80.0);
                            rp.text(
                                egui::pos2(av.right() + 11.0, row.center().y - 7.0),
                                Align2::LEFT_CENTER,
                                name,
                                name_font,
                                Color32::WHITE,
                            );
                            rp.text(
                                egui::pos2(av.right() + 11.0, row.center().y + 8.0),
                                Align2::LEFT_CENTER,
                                if friend.online {
                                    "● Online"
                                } else {
                                    "Offline"
                                },
                                FontId::proportional(9.0),
                                if friend.online {
                                    Color32::from_rgb(116, 226, 152)
                                } else {
                                    DIM
                                },
                            );
                            if resp.clicked() {
                                pick_friend = Some(friend.clone());
                            }
                        }
                        let requests = self.friends.pending_requests.clone();
                        if !requests.is_empty() {
                            ui.add_space(8.0);
                            ui.label(
                                RichText::new("REQUESTS")
                                    .size(8.5)
                                    .strong()
                                    .color(DIM),
                            );
                            for req in &requests {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(format!("{} wants to follow", req.from_username))
                                            .size(9.8)
                                            .color(INK),
                                    );
                                    if ui.add(cx_soft_button("Accept")).clicked() {
                                        let tx = self.friends_tx.clone();
                                        let me = self.friends.my_uuid.clone();
                                        let name = self.friends.my_username.clone();
                                        let other = req.from_uuid.clone();
                                        std::thread::spawn(move || {
                                            let result = http::post_friend_accept(&me, &name, &other);
                                            let _ = tx.send(match result {
                                                Ok(_) => friends::FriendsEvent::Info("Friend accepted".into()),
                                                Err(e) => friends::FriendsEvent::Error(e),
                                            });
                                        });
                                    }
                                });
                            }
                        }
                    });
            },
        );
        if let Some(friend) = pick_friend {
            self.friends.selected_friend_uuid = Some(friend.uuid.clone());
            self.friends.current_chat.clear();
            self.friends.reset_unread();
            let tx = self.friends_tx.clone();
            let me = self.friends.my_uuid.clone();
            let other = friend.uuid.clone();
            std::thread::spawn(move || {
                if let Ok(value) = http::get_messages(&me, &other) {
                    let _ = tx.send(friends::FriendsEvent::MessagesLoaded {
                        friend_uuid: other,
                        messages: friends::parse_messages(&value),
                    });
                }
            });
        }

        // Group chats footer.
        let footer_top = left.bottom() - footer_h;
        p.line_segment(
            [
                egui::pos2(left.left() + 14.0, footer_top),
                egui::pos2(left.right() - 14.0, footer_top),
            ],
            Stroke::new(1.0, alpha(Color32::WHITE, 18)),
        );
        paint_display_text(
            &p,
            left.left() + 16.0,
            footer_top + 14.0,
            "GROUP CHATS",
            display_font(9.0),
            v_light(),
            1.4,
        );
        let new_btn = Rect::from_min_size(
            egui::pos2(left.right() - 16.0 - 58.0, footer_top + 8.0),
            Vec2::new(58.0, 24.0),
        );
        let new_hit = ui.interact(new_btn, egui::Id::new("cine-group-new"), Sense::click());
        if new_hit.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        let nh = ui.ctx().animate_bool_with_time(
            egui::Id::new("cine-group-new-h"),
            new_hit.hovered(),
            0.15,
        );
        p.rect_filled(
            new_btn,
            Rounding::same(8.0),
            cx_mix(Color32::from_rgba_unmultiplied(255, 255, 255, 8), alpha(v_main(), 120), nh),
        );
        p.rect_stroke(
            new_btn,
            Rounding::same(8.0),
            Stroke::new(1.0, cx_mix(BORDER, alpha(v_pale(), 150), nh)),
        );
        p.text(
            new_btn.center(),
            Align2::CENTER_CENTER,
            "+ New",
            FontId::proportional(9.6),
            cx_mix(INK, Color32::WHITE, nh),
        );
        if new_hit.clicked() {
            self.toast(Level::Info, "Group chats are coming soon");
        }
        p.text(
            egui::pos2(left.left() + 16.0, footer_top + 52.0),
            Align2::LEFT_CENTER,
            "No group chats yet.",
            FontId::proportional(10.4),
            DIM,
        );
        p.text(
            egui::pos2(left.left() + 16.0, footer_top + 70.0),
            Align2::LEFT_CENTER,
            "Create one to chat with several friends together.",
            FontId::proportional(9.4),
            Color32::from_rgb(110, 110, 120),
        );

        // ---------------- Right panel ----------------
        let selected_friend = self
            .friends
            .selected_friend_uuid
            .clone()
            .and_then(|uuid| friends_list.iter().find(|f| f.uuid == uuid).cloned());
        if let Some(friend) = selected_friend {
            let header_h = 66.0;
            let av = Rect::from_min_size(
                right.left_top() + Vec2::new(18.0, 16.0),
                Vec2::splat(38.0),
            );
            p.rect_filled(av, Rounding::same(11.0), Color32::from_rgb(58, 120, 188));
            if let Some(head) = self.friend_head(&friend.uuid, &friend.username) {
                p.image(head, av.shrink(1.0), uv_full(), Color32::WHITE);
            } else {
                p.text(
                    av.center(),
                    Align2::CENTER_CENTER,
                    friend.username.chars().next().unwrap_or('?').to_uppercase().to_string(),
                    display_font(14.0),
                    v_pale(),
                );
            }
            cx_outline(
                &p,
                egui::pos2(av.right() + 13.0, right.top() + 26.0),
                Align2::LEFT_CENTER,
                &friend.username,
                display_font(14.0),
                Color32::WHITE,
                0.9,
            );
            p.circle_filled(
                egui::pos2(av.right() + 17.0, right.top() + 44.0),
                2.8,
                if friend.online {
                    Color32::from_rgb(74, 222, 128)
                } else {
                    Color32::from_rgb(116, 116, 126)
                },
            );
            p.text(
                egui::pos2(av.right() + 25.0, right.top() + 44.0),
                Align2::LEFT_CENTER,
                if friend.online { "Online" } else { "Offline" },
                FontId::proportional(9.8),
                if friend.online {
                    Color32::from_rgb(116, 226, 152)
                } else {
                    DIM
                },
            );
            let refresh_rect = Rect::from_min_size(
                egui::pos2(right.right() - 18.0 - 92.0, right.top() + 18.0),
                Vec2::new(92.0, 30.0),
            );
            let rhit = ui.interact(refresh_rect, egui::Id::new("cine-chat-refresh"), Sense::click());
            if rhit.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            let rh = ui.ctx().animate_bool_with_time(
                egui::Id::new("cine-chat-refresh-h"),
                rhit.hovered(),
                0.15,
            );
            p.rect_filled(
                refresh_rect,
                Rounding::same(9.0),
                cx_mix(Color32::from_rgba_unmultiplied(255, 255, 255, 8), alpha(v_main(), 120), rh),
            );
            p.rect_stroke(
                refresh_rect,
                Rounding::same(9.0),
                Stroke::new(1.0, cx_mix(BORDER, alpha(v_pale(), 150), rh)),
            );
            p.text(
                refresh_rect.center(),
                Align2::CENTER_CENTER,
                "Refresh",
                FontId::proportional(9.8),
                cx_mix(INK, Color32::WHITE, rh),
            );
            if rhit.clicked() {
                let tx = self.friends_tx.clone();
                let me = self.friends.my_uuid.clone();
                let other = friend.uuid.clone();
                std::thread::spawn(move || {
                    if let Ok(value) = http::get_messages(&me, &other) {
                        let _ = tx.send(friends::FriendsEvent::MessagesLoaded {
                            friend_uuid: other,
                            messages: friends::parse_messages(&value),
                        });
                    }
                });
            }
            p.line_segment(
                [
                    egui::pos2(right.left() + 16.0, right.top() + header_h),
                    egui::pos2(right.right() - 16.0, right.top() + header_h),
                ],
                Stroke::new(1.0, alpha(Color32::WHITE, 18)),
            );

            let compose_h = 64.0;
            let msg_rect = Rect::from_min_max(
                egui::pos2(right.left() + 8.0, right.top() + header_h + 8.0),
                egui::pos2(right.right() - 8.0, right.bottom() - compose_h),
            );
            let messages = self.friends.current_chat.clone();
            ui.scope_builder(
                egui::UiBuilder::new()
                    .max_rect(msg_rect)
                    .layout(egui::Layout::top_down(egui::Align::Min)),
                |ui| {
                    ui.set_clip_rect(msg_rect);
                    if messages.is_empty() {
                        ui.add_space(40.0);
                        ui.vertical_centered(|ui| {
                            ui.label(
                                RichText::new(format!("No messages with {} yet.", friend.username))
                                    .size(10.6)
                                    .color(DIM),
                            );
                            ui.add_space(4.0);
                            ui.label(
                                RichText::new("Say hello to start the chat.")
                                    .size(9.6)
                                    .color(Color32::from_rgb(110, 110, 120)),
                            );
                        });
                    }
                    egui::ScrollArea::vertical()
                        .id_salt("cine-chat-messages")
                        .stick_to_bottom(true)
                        .max_height(msg_rect.height())
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.set_width(msg_rect.width());
                            ui.spacing_mut().item_spacing = Vec2::new(0.0, 8.0);
                            for msg in &messages {
                                let mine = msg.sender_uuid == self.friends.my_uuid;
                                let font = FontId::proportional(10.6);
                                let max_w = ((msg_rect.width() - 36.0) * 0.70).max(140.0);
                                let mp = ui.painter().clone();
                                let lines = cx_wrap(&mp, &msg.content, &font, max_w, 40);
                                let text_w = lines
                                    .iter()
                                    .map(|l| cx_text_width(&mp, l, &font))
                                    .fold(0.0f32, f32::max);
                                let bubble_w = (text_w + 24.0).max(96.0);
                                let bubble_h = 22.0 + lines.len() as f32 * 14.0;
                                let (row, _) = ui.allocate_exact_size(
                                    Vec2::new(msg_rect.width(), bubble_h),
                                    Sense::hover(),
                                );
                                let rp = ui.painter().with_clip_rect(ui.clip_rect());
                                let bx = if mine {
                                    row.right() - 12.0 - bubble_w
                                } else {
                                    row.left() + 12.0
                                };
                                let bubble = Rect::from_min_size(
                                    egui::pos2(bx, row.top()),
                                    Vec2::new(bubble_w, bubble_h),
                                );
                                if mine {
                                    rounded_gradient(
                                        &rp,
                                        bubble,
                                        12.0,
                                        v_main(),
                                        v_main(),
                                        true,
                                    );
                                    rp.rect_stroke(
                                        bubble,
                                        Rounding::same(12.0),
                                        Stroke::new(1.0, alpha(v_pale(), 80)),
                                    );
                                } else {
                                    rp.rect_filled(
                                        bubble,
                                        Rounding::same(12.0),
                                        Color32::from_rgba_unmultiplied(255, 255, 255, 14),
                                    );
                                    rp.rect_stroke(
                                        bubble,
                                        Rounding::same(12.0),
                                        Stroke::new(1.0, alpha(Color32::WHITE, 28)),
                                    );
                                }
                                rp.text(
                                    egui::pos2(bubble.left() + 12.0, bubble.top() + 8.0),
                                    Align2::LEFT_TOP,
                                    if mine {
                                        format!("You · {}", msg.timestamp)
                                    } else {
                                        format!("{} · {}", msg.sender_username, msg.timestamp)
                                    },
                                    FontId::proportional(8.2),
                                    if mine {
                                        Color32::from_rgba_unmultiplied(244, 244, 250, 190)
                                    } else {
                                        DIM
                                    },
                                );
                                for (i, line) in lines.iter().enumerate() {
                                    rp.text(
                                        egui::pos2(
                                            bubble.left() + 12.0,
                                            bubble.top() + 22.0 + i as f32 * 14.0,
                                        ),
                                        Align2::LEFT_TOP,
                                        line,
                                        font.clone(),
                                        Color32::WHITE,
                                    );
                                }
                            }
                        });
                },
            );

            let field = Rect::from_min_size(
                egui::pos2(right.left() + 16.0, right.bottom() - 48.0),
                Vec2::new(right.width() - 32.0 - 86.0, 36.0),
            );
            let send_rect = Rect::from_min_size(
                egui::pos2(field.right() + 8.0, field.top()),
                Vec2::new(78.0, 36.0),
            );
            cx_input_frame(&p, field, 11.0);
            let input_resp = ui
                .scope_builder(egui::UiBuilder::new().max_rect(field), |ui| {
                    ui.put(
                        field,
                        egui::TextEdit::singleline(&mut self.friends.chat_input)
                            .id(egui::Id::new("cine-chat-input"))
                            .hint_text("Write a message…")
                            .frame(false)
                            .margin(egui::Margin::symmetric(12.0, 9.0)),
                    )
                })
                .inner;
            let sh = ui
                .ctx()
                .animate_bool_with_time(egui::Id::new("cine-chat-send-h"), false, 0.15);
            let sh = sh;
            let send_hit = ui.interact(send_rect, egui::Id::new("cine-chat-send"), Sense::click());
            if send_hit.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            let shov = ui.ctx().animate_bool_with_time(
                egui::Id::new("cine-chat-send-h"),
                send_hit.hovered(),
                0.15,
            );
            rounded_gradient(
                &p,
                send_rect,
                11.0,
                cx_mix(v_deep(), v_main(), shov),
                cx_mix(v_main(), v_light(), shov),
                true,
            );
            p.rect_stroke(
                send_rect,
                Rounding::same(11.0),
                Stroke::new(1.0, alpha(v_pale(), 84)),
            );
            cx_outline(
                &p,
                send_rect.center(),
                Align2::CENTER_CENTER,
                "Send",
                display_font(10.8),
                Color32::WHITE,
                0.7,
            );
            let enter = input_resp.has_focus()
                && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if (send_hit.clicked() || enter) && !self.friends.chat_input.trim().is_empty() {
                let content = self.friends.chat_input.trim().to_string();
                let _ = self.chat_tx.send(friends::ChatCommand::Send(
                    friends::OutgoingMessage {
                        receiver_uuid: friend.uuid.clone(),
                        content: content.clone(),
                    },
                ));
                self.friends.current_chat.push(friends::Message {
                    id: 0,
                    sender_uuid: self.friends.my_uuid.clone(),
                    sender_username: self.friends.my_username.clone(),
                    receiver_uuid: friend.uuid.clone(),
                    content,
                    timestamp: "now".into(),
                });
                self.friends.chat_input.clear();
            }
        } else {
            let center = right.center();
            let bob = (self.time * 1.5).sin() * 3.0;
            let pulse = 0.5 + 0.5 * (self.time * 2.0).sin();
            radial_glow(
                &p,
                egui::pos2(center.x, center.y - 66.0 + bob),
                130.0 + pulse * 14.0,
                v_main(),
                52,
            );
            let icon = Rect::from_center_size(
                egui::pos2(center.x, center.y - 66.0 + bob),
                Vec2::splat(66.0),
            );
            rounded_gradient(
                &p,
                icon,
                18.0,
                v_main(),
                Color32::from_rgb(38, 38, 46),
                false,
            );
            p.rect_stroke(
                icon,
                Rounding::same(18.0),
                Stroke::new(1.0, alpha(v_pale(), (120.0 + 40.0 * pulse) as u8)),
            );
            p.line_segment(
                [
                    egui::pos2(icon.left() + 16.0, icon.top() + 1.0),
                    egui::pos2(icon.right() - 16.0, icon.top() + 1.0),
                ],
                Stroke::new(1.0, alpha(Color32::WHITE, 90)),
            );
            cx_nav_icon(&p, 5, icon.center(), 13.0, Color32::WHITE);
            cx_outline(
                &p,
                egui::pos2(center.x, center.y + 4.0),
                Align2::CENTER_CENTER,
                "YOUR MESSAGES",
                display_font(19.0),
                Color32::WHITE,
                1.1,
            );
            let sub = cx_wrap(
                &p,
                "Select a friend from the list to read and send messages.",
                &FontId::proportional(10.8),
                (right.width() * 0.62).max(200.0),
                2,
            );
            for (i, line) in sub.iter().enumerate() {
                p.text(
                    egui::pos2(center.x, center.y + 34.0 + i as f32 * 15.0),
                    Align2::CENTER_CENTER,
                    line,
                    FontId::proportional(10.8),
                    MUTED,
                );
            }
            let find = Rect::from_center_size(
                egui::pos2(center.x, center.y + 84.0),
                Vec2::new(128.0, 36.0),
            );
            let fhit = ui.interact(find, egui::Id::new("cine-friends-find"), Sense::click());
            if fhit.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            let fh = ui.ctx().animate_bool_with_time(
                egui::Id::new("cine-friends-find-h"),
                fhit.hovered(),
                0.15,
            );
            p.rect_filled(
                find,
                Rounding::same(11.0),
                cx_mix(Color32::from_rgba_unmultiplied(255, 255, 255, 10), alpha(v_main(), 140), fh),
            );
            p.rect_stroke(
                find,
                Rounding::same(11.0),
                Stroke::new(1.0, cx_mix(BORDER, alpha(v_pale(), 160), fh)),
            );
            p.text(
                find.center(),
                Align2::CENTER_CENTER,
                "Find people",
                display_font(11.0),
                cx_mix(INK, Color32::WHITE, fh),
            );
            if fhit.clicked() {
                ui.memory_mut(|m| m.request_focus(egui::Id::new("friends-search-input")));
            }
        }
    }

    pub(super) fn glossy_mods(&mut self, ui: &mut egui::Ui) {
        let inst = self.current();
        if self.search_version != inst.mc_version
            || self.search_loader != inst.loader
            || self.search_tab != self.tab
        {
            self.hits.clear();
            self.start_search();
        }
        let area = ui.max_rect();
        let inner_w = (area.width() - 6.0).max(560.0);
        ui.set_width(inner_w);

        // ---------------- Toolbar ----------------
        let bar_h = 92.0;
        let (bar, _) = ui.allocate_exact_size(Vec2::new(inner_w, bar_h), Sense::hover());
        let p = ui.painter().with_clip_rect(ui.clip_rect());
        cx_card(&p, bar, 14.0, PANEL, BORDER, 0.0);

        let r1_y = bar.top() + 10.0;
        let r1_h = 36.0;
        let library_w = 92.0;
        let tabs_w = 348.0;
        let search_w = (inner_w - 20.0 - library_w - tabs_w - 20.0).max(160.0);
        let search_rect =
            Rect::from_min_size(egui::pos2(bar.left() + 10.0, r1_y), Vec2::new(search_w, r1_h));
        cx_input_frame(&p, search_rect, 11.0);
        cx_search_icon(
            &p,
            egui::pos2(search_rect.left() + 18.0, search_rect.center().y),
            5.4,
            MUTED,
        );
        let search_resp = ui
            .scope_builder(egui::UiBuilder::new().max_rect(search_rect), |ui| {
                ui.put(
                    search_rect,
                    egui::TextEdit::singleline(&mut self.query)
                        .hint_text("Search mods, modpacks, resource packs…")
                        .frame(false)
                        .margin(egui::Margin::symmetric(32.0, 9.0)),
                )
            })
            .inner;
        if search_resp.changed() {
            self.pending = Some(Instant::now());
            self.mods_view = ModsView::Search;
        }
        let tabs_rect = Rect::from_min_size(
            egui::pos2(search_rect.right() + 10.0, r1_y + 2.0),
            Vec2::new(tabs_w, r1_h - 4.0),
        );
        if let Some(i) = cx_segment_row(
            ui,
            &p,
            tabs_rect,
            "mods-category",
            &["Mods", "Modpacks", "Resource packs", "Shaders"],
            self.tab.min(3),
            9.4,
        ) {
            if self.tab != i {
                let was_library = self.mods_view == ModsView::Installed;
                self.tab = i;
                self.hits.clear();
                self.mods_view = ModsView::Search;
                self.start_search();
                if was_library {
                    self.mods_view = ModsView::Installed;
                    self.refresh_installed();
                }
            }
        }
        let lib_rect = Rect::from_min_size(
            egui::pos2(bar.right() - 10.0 - library_w, r1_y),
            Vec2::new(library_w, r1_h),
        );
        let lib_hit = ui.interact(lib_rect, egui::Id::new("mods-library-toggle"), Sense::click());
        if lib_hit.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        let lib_active = self.mods_view == ModsView::Installed;
        let lib_hover = ui.ctx().animate_bool_with_time(
            egui::Id::new("mods-library-hover"),
            lib_hit.hovered() || lib_active,
            0.15,
        );
        p.rect_filled(
            lib_rect,
            Rounding::same(11.0),
            cx_mix(
                Color32::from_rgba_unmultiplied(22, 66, 114, 225),
                alpha(v_main(), 130),
                lib_hover,
            ),
        );
        p.rect_stroke(
            lib_rect,
            Rounding::same(11.0),
            Stroke::new(1.0, cx_mix(BORDER, alpha(v_light(), 160), lib_hover)),
        );
        p.text(
            lib_rect.center(),
            Align2::CENTER_CENTER,
            if lib_active { "Library" } else { "Library" },
            display_font(9.8),
            Color32::WHITE,
        );
        if lib_hit.clicked() {
            self.mods_view = if lib_active {
                ModsView::Search
            } else {
                ModsView::Installed
            };
            if self.mods_view == ModsView::Installed {
                self.refresh_installed();
            }
        }

        let actions_y = bar.top() + 54.0;
        let action_h = 26.0;
        let mut ax = bar.left() + 12.0;
        let mut chip = |ui: &mut egui::Ui,
                        p: &egui::Painter,
                        x: &mut f32,
                        label: &str,
                        accent: bool|
         -> bool {
            let font = FontId::proportional(9.6);
            let w = cx_text_width(p, label, &font) + 20.0;
            let rect = Rect::from_min_size(egui::pos2(*x, actions_y), Vec2::new(w, action_h));
            *x += w + 6.0;
            let id = egui::Id::new(("mods-chip", label));
            let hit = ui.interact(rect, id, Sense::click());
            if hit.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            let hov = ui.ctx().animate_bool_with_time(
                egui::Id::new(("mods-chip-h", label)),
                hit.hovered(),
                0.15,
            );
            p.rect_filled(
                rect,
                Rounding::same(8.0),
                cx_mix(
                    if accent {
                        alpha(v_deep(), 110)
                    } else {
                        Color32::from_rgba_unmultiplied(255, 255, 255, 9)
                    },
                    alpha(v_main(), 150),
                    hov,
                ),
            );
            p.rect_stroke(
                rect,
                Rounding::same(8.0),
                Stroke::new(1.0, cx_mix(BORDER, alpha(v_light(), 150), hov)),
            );
            p.text(
                rect.center(),
                Align2::CENTER_CENTER,
                label,
                font,
                cx_mix(INK, Color32::WHITE, hov),
            );
            hit.clicked()
        };
        if chip(ui, &p, &mut ax, "+ Add mod file", true) {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("Minecraft mods", &["jar", "zip"])
                .pick_file()
            {
                if let Some(name) = path.file_name() {
                    let dest = inst.mods_dir().join(name);
                    match std::fs::copy(&path, &dest) {
                        Ok(_) => {
                            self.refresh_installed();
                            self.toast(Level::Ok, "Mod added to this instance");
                        }
                        Err(e) => self.toast(Level::Warn, format!("Could not add mod: {}", e)),
                    }
                }
            }
        }
        if chip(ui, &p, &mut ax, "+ Resource pack", false) {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("Resource packs", &["zip"])
                .pick_file()
            {
                if let Some(name) = path.file_name() {
                    let dest = inst.dir().join("resourcepacks").join(name);
                    if let Some(parent) = dest.parent() {
                        let _ = std::fs::create_dir_all(parent);
                    }
                    match std::fs::copy(&path, dest) {
                        Ok(_) => self.toast(Level::Ok, "Resource pack added"),
                        Err(e) => self.toast(Level::Warn, format!("Could not add resource pack: {}", e)),
                    }
                }
            }
        }
        if chip(ui, &p, &mut ax, "+ Import modpack", false) {
            let dir = downloads_dir();
            let _ = std::fs::create_dir_all(&dir);
            if let Some(path) = rfd::FileDialog::new()
                .set_directory(&dir)
                .set_title("Import modpack")
                .add_filter("Modpack (.mrpack, .zip)", &["mrpack", "zip"])
                .pick_file()
            {
                self.pack_source = path.display().to_string();
                self.pack_open = false;
                self.start_pack_import();
                self.toast(Level::Info, "Importing modpack…");
            }
        }
        if chip(ui, &p, &mut ax, "Export modpack", false) {
            self.export_pack("");
        }
        let sync_rect = Rect::from_min_size(egui::pos2(ax, actions_y), Vec2::new(164.0, action_h));
        ui.scope_builder(egui::UiBuilder::new().max_rect(sync_rect), |ui| {
            ui.style_mut().spacing.button_padding = Vec2::new(8.0, 3.0);
            ui.menu_button(
                RichText::new("Sync from instance").size(9.8).color(INK),
                |ui| {
                    let sources = self.instances.clone();
                    for source in sources {
                        if source.name == inst.name {
                            continue;
                        }
                        if ui
                            .button(format!("{} · {}", source.name, source.mc_version))
                            .clicked()
                        {
                            let mut copied = 0usize;
                            if let Ok(entries) = std::fs::read_dir(source.mods_dir()) {
                                for entry in entries.flatten() {
                                    let path = entry.path();
                                    if path
                                        .extension()
                                        .and_then(|ext| ext.to_str())
                                        .is_some_and(|ext| {
                                            ext.eq_ignore_ascii_case("jar")
                                                || ext.eq_ignore_ascii_case("zip")
                                        })
                                    {
                                        if let Some(name) = path.file_name() {
                                            if std::fs::copy(&path, inst.mods_dir().join(name))
                                                .is_ok()
                                            {
                                                copied += 1;
                                            }
                                        }
                                    }
                                }
                            }
                            self.refresh_installed();
                            self.toast(Level::Info, format!("Synced {} mod files", copied));
                            ui.close_menu();
                        }
                    }
                },
            );
        });
        let into_text = format!(
            "INSTALLING INTO  {} · {}",
            inst.mc_version,
            inst.loader.to_uppercase()
        );
        let into_avail = bar.right() - 12.0 - (sync_rect.right() + 10.0);
        if into_avail > 60.0 {
            p.text(
                egui::pos2(sync_rect.right() + 10.0, actions_y + action_h * 0.5),
                Align2::LEFT_CENTER,
                cx_truncate(&p, &into_text, &FontId::proportional(9.2), into_avail),
                FontId::proportional(9.2),
                DIM,
            );
        }

        // ---------------- Heading ----------------
        ui.add_space(8.0);
        let (head, _) = ui.allocate_exact_size(Vec2::new(inner_w, 20.0), Sense::hover());
        let hp = ui.painter().with_clip_rect(ui.clip_rect());
        paint_display_text(
            &hp,
            head.left() + 1.0,
            head.top() + 4.0,
            if self.mods_view == ModsView::Installed {
                "YOUR LIBRARY"
            } else {
                "BROWSE & INSTALL"
            },
            display_font(9.6),
            v_light(),
            1.5,
        );
        if self.searching {
            let dots = ".".repeat(1 + ((self.time * 3.0) as usize) % 3);
            hp.text(
                egui::pos2(head.right() - 2.0, head.top() + 10.0),
                Align2::RIGHT_CENTER,
                format!("Searching Modrinth{}", dots),
                FontId::proportional(9.8),
                MUTED,
            );
        } else if !self.status.is_empty() && self.mods_view == ModsView::Search && self.hits.is_empty()
        {
            let font = FontId::proportional(9.8);
            let status = cx_truncate(&hp, &self.status, &font, 360.0);
            hp.text(
                egui::pos2(head.right() - 2.0, head.top() + 10.0),
                Align2::RIGHT_CENTER,
                status,
                font,
                DIM,
            );
        }

        if self.mods_view == ModsView::Installed {
            let content = Rect::from_min_max(ui.cursor().min, area.right_bottom());
            ui.scope_builder(egui::UiBuilder::new().max_rect(content), |ui| {
                ui.set_width(inner_w);
                ui.set_clip_rect(content);
                self.installed_list(ui);
            });
            return;
        }

        let grid_top = ui.cursor().top();
        let grid_h = (area.bottom() - grid_top - 2.0).max(140.0);
        let grid_w = inner_w;
        let cols = (((grid_w + 12.0) / 220.0).floor() as usize).clamp(1, 5);
        let card_w = ((grid_w - (cols - 1) as f32 * 12.0) / cols as f32).floor();
        let card_h = 250.0;
        let hits = self.hits.clone();
        let progress = self.progress.clone();
        if hits.is_empty() && !self.searching {
            let msg = if self.status.is_empty() {
                "Type a search above or change category."
            } else {
                &self.status
            };
            let center = egui::pos2(area.center().x, grid_top + grid_h * 0.36);
            radial_glow(&hp, center, 130.0, v_main(), 36);
            cx_outline(
                &hp,
                center + Vec2::new(0.0, -10.0),
                Align2::CENTER_CENTER,
                "Nothing here yet",
                display_font(15.0),
                Color32::WHITE,
                0.9,
            );
            hp.text(
                center + Vec2::new(0.0, 14.0),
                Align2::CENTER_CENTER,
                msg,
                FontId::proportional(10.5),
                MUTED,
            );
            return;
        }
        egui::ScrollArea::vertical()
            .id_salt("cine-mod-grid")
            .max_height(grid_h)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_width(grid_w);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(12.0, 12.0);
                    for hit in &hits {
                        let (rect, response) =
                            ui.allocate_exact_size(Vec2::new(card_w, card_h), Sense::hover());
                        let ctx = ui.ctx().clone();
                        let hover_t = ctx.animate_bool_with_time(
                            egui::Id::new(("cine-mod-hover", hit.id.clone())),
                            response.hovered(),
                            0.15,
                        );
                        let p = ui.painter().with_clip_rect(ui.clip_rect());
                        let r = rect.translate(Vec2::new(0.0, -3.0 * hover_t));
                        if hover_t > 0.01 {
                            p.rect_filled(
                                r.translate(Vec2::new(0.0, 10.0)).expand(2.0),
                                Rounding::same(18.0),
                                Color32::from_rgba_unmultiplied(4, 2, 10, (90.0 + 60.0 * hover_t) as u8),
                            );
                            for (grow, op) in [(5.0, 12.0), (1.5, 24.0)] {
                                p.rect_filled(
                                    r.expand(grow),
                                    Rounding::same(16.0 + grow),
                                    alpha(v_main(), (op * hover_t) as u8),
                                );
                            }
                        }
                        p.rect_filled(
                            r,
                            Rounding::same(16.0),
                            Color32::from_rgba_unmultiplied(22, 66, 114, 235),
                        );
                        let banner = Rect::from_min_size(r.left_top(), Vec2::new(r.width(), 104.0));
                        let hue = [
                            Color32::from_rgb(112, 114, 128),
                            Color32::from_rgb(96, 190, 112),
                            Color32::from_rgb(150, 152, 166),
                            Color32::from_rgb(108, 112, 124),
                        ][hit.name.bytes().next().unwrap_or(0) as usize % 4];
                        rounded_gradient(
                            &p,
                            banner,
                            16.0,
                            cx_mix(hue, Color32::WHITE, 0.16),
                            cx_mix(hue, Color32::from_rgb(12, 40, 76), 0.55),
                            true,
                        );
                        if !hit.icon_url.is_empty() {
                            if let Some(texture) = self.icon(&ctx, &hit.icon_url) {
                                let base = cover_uv(texture.size(), banner);
                                let zoom = 1.0 - 0.06 * hover_t;
                                let c = base.center();
                                let uv = Rect::from_min_max(
                                    egui::pos2(
                                        c.x - base.width() * 0.5 * zoom,
                                        c.y - base.height() * 0.5 * zoom,
                                    ),
                                    egui::pos2(
                                        c.x + base.width() * 0.5 * zoom,
                                        c.y + base.height() * 0.5 * zoom,
                                    ),
                                );
                                cx_rounded_image2(&p, &texture, banner, uv, 16.0, 0.0, Color32::WHITE);
                                rounded_gradient(
                                    &p,
                                    Rect::from_min_size(
                                        egui::pos2(banner.left(), banner.bottom() - 44.0),
                                        Vec2::new(banner.width(), 44.0),
                                    ),
                                    0.0,
                                    Color32::TRANSPARENT,
                                    Color32::from_rgba_unmultiplied(8, 5, 16, 90),
                                    false,
                                );
                            }
                        }
                        let source = Rect::from_min_size(
                            banner.left_top() + Vec2::new(10.0, 10.0),
                            Vec2::new(84.0, 22.0),
                        );
                        p.rect_filled(
                            source,
                            Rounding::same(11.0),
                            Color32::from_rgba_unmultiplied(10, 30, 58, 195),
                        );
                        p.circle_filled(
                            egui::pos2(source.left() + 13.0, source.center().y),
                            3.2,
                            Color32::from_rgb(74, 222, 128),
                        );
                        p.text(
                            egui::pos2(source.left() + 21.0, source.center().y),
                            Align2::LEFT_CENTER,
                            "Modrinth",
                            FontId::proportional(9.0),
                            Color32::WHITE,
                        );
                        let dl_font = FontId::proportional(8.8);
                        let dl_text = format!("{} ↓", cx_human(hit.downloads));
                        let dl_w = cx_text_width(&p, &dl_text, &dl_font) + 18.0;
                        let dl = Rect::from_min_size(
                            egui::pos2(banner.right() - 10.0 - dl_w, banner.top() + 10.0),
                            Vec2::new(dl_w, 22.0),
                        );
                        p.rect_filled(
                            dl,
                            Rounding::same(11.0),
                            Color32::from_rgba_unmultiplied(10, 30, 58, 195),
                        );
                        p.text(
                            dl.center(),
                            Align2::CENTER_CENTER,
                            dl_text,
                            dl_font,
                            Color32::WHITE,
                        );
                        let name_font = display_font(13.6);
                        let name = cx_truncate(&p, &hit.name, &name_font, r.width() - 26.0);
                        cx_outline(
                            &p,
                            egui::pos2(r.left() + 13.0, r.top() + 122.0),
                            Align2::LEFT_CENTER,
                            &name,
                            name_font,
                            Color32::WHITE,
                            0.8,
                        );
                        let desc_font = FontId::proportional(9.6);
                        let desc_lines =
                            cx_wrap(&p, &hit.description, &desc_font, r.width() - 26.0, 2);
                        for (li, line) in desc_lines.iter().enumerate() {
                            p.text(
                                egui::pos2(r.left() + 13.0, r.top() + 136.0 + li as f32 * 13.2),
                                Align2::LEFT_TOP,
                                line,
                                desc_font.clone(),
                                MUTED,
                            );
                        }
                        let button_rect = Rect::from_min_size(
                            egui::pos2(r.left() + 10.0, r.bottom() - 52.0),
                            Vec2::new(r.width() - 20.0, 40.0),
                        );
                        let installed = self.hit_installed(hit);
                        let value = progress
                            .iter()
                            .find(|(name, _)| {
                                name.to_lowercase().contains(&hit.slug.to_lowercase())
                            })
                            .map(|(_, value)| *value)
                            .unwrap_or(0.0);
                        let button = ui.interact(
                            button_rect,
                            egui::Id::new(("cine-mod-install", hit.id.clone())),
                            Sense::click(),
                        );
                        if button.hovered() && !installed && value <= 0.0 {
                            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        let b_hover = ctx.animate_bool_with_time(
                            egui::Id::new(("cine-mod-install-h", hit.id.clone())),
                            button.hovered(),
                            0.15,
                        );
                        if installed {
                            p.rect_filled(
                                button_rect,
                                Rounding::same(11.0),
                                Color32::from_rgba_unmultiplied(245, 184, 0, 36),
                            );
                            p.rect_stroke(
                                button_rect,
                                Rounding::same(11.0),
                                Stroke::new(1.0, alpha(v_main(), 110)),
                            );
                            p.line_segment(
                                [
                                    egui::pos2(button_rect.left() + 11.0, button_rect.top() + 0.75),
                                    egui::pos2(button_rect.right() - 11.0, button_rect.top() + 0.75),
                                ],
                                Stroke::new(1.0, alpha(Color32::WHITE, 36)),
                            );
                            p.text(
                                button_rect.center(),
                                Align2::CENTER_CENTER,
                                "Installed",
                                display_font(10.8),
                                Color32::from_rgb(255, 224, 120),
                            );
                        } else if value > 0.0 {
                            p.rect_filled(
                                button_rect,
                                Rounding::same(11.0),
                                Color32::from_rgba_unmultiplied(20, 60, 108, 230),
                            );
                            let fill_w = (button_rect.width() * value.clamp(0.0, 1.0)).max(8.0);
                            p.rect_filled(
                                Rect::from_min_size(button_rect.min, Vec2::new(fill_w, button_rect.height())),
                                Rounding::same(11.0),
                                alpha(v_main(), 125),
                            );
                            p.text(
                                button_rect.center(),
                                Align2::CENTER_CENTER,
                                format!("Installing… {}%", (value * 100.0) as u32),
                                display_font(10.6),
                                Color32::WHITE,
                            );
                        } else {
                            if b_hover > 0.01 {
                                for (grow, op) in [(5.0, 16.0), (1.5, 28.0)] {
                                    p.rect_filled(
                                        button_rect.expand(grow),
                                        Rounding::same(11.0 + grow),
                                        alpha(
                                            v_main(),
                                            (op * b_hover) as u8,
                                        ),
                                    );
                                }
                            }
                            rounded_gradient(
                                &p,
                                button_rect,
                                11.0,
                                cx_mix(
                                    v_main(),
                                    v_light(),
                                    b_hover,
                                ),
                                cx_mix(
                                    Color32::from_rgb(200, 148, 0),
                                    Color32::from_rgb(226, 172, 20),
                                    b_hover,
                                ),
                                true,
                            );
                            p.line_segment(
                                [
                                    egui::pos2(button_rect.left() + 11.0, button_rect.top() + 0.75),
                                    egui::pos2(button_rect.right() - 11.0, button_rect.top() + 0.75),
                                ],
                                Stroke::new(1.0, alpha(Color32::WHITE, 80)),
                            );
                            p.text(
                                button_rect.center(),
                                Align2::CENTER_CENTER,
                                "Install",
                                display_font(11.4),
                                Color32::from_rgb(26, 20, 4),
                            );
                            if button.clicked() {
                                self.install(hit);
                            }
                        }
                        p.rect_stroke(
                            r,
                            Rounding::same(16.0),
                            Stroke::new(
                                1.0,
                                cx_mix(
                                    alpha(v_light(), 50),
                                    alpha(v_light(), 195),
                                    hover_t,
                                ),
                            ),
                        );
                        p.line_segment(
                            [
                                egui::pos2(r.left() + 16.0, r.top() + 0.75),
                                egui::pos2(r.right() - 16.0, r.top() + 0.75),
                            ],
                            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 40)),
                        );
                    }
                });
                ui.add_space(10.0);
            });
    }


    /// Cosmetics page: two tabs. Client lists Noxil Client cosmetics (none
    /// yet); Community is the full marketplace with cape creation and review.
    pub(super) fn glossy_looks(&mut self, ui: &mut egui::Ui) {
        let area = ui.max_rect();
        let inner_w = (area.width() - 6.0).max(620.0);
        ui.set_width(inner_w);
        let uuid = market::clean_uuid(&self.friends.my_uuid);
        let state = self.market.state.clone();
        let total = state.as_ref().map(|s| s.listings.len()).unwrap_or(0);
        let owned_ids: Vec<u64> = state.as_ref().map(|s| s.owned.clone()).unwrap_or_default();
        let mine: Vec<market::Listing> = state
            .as_ref()
            .map(|s| {
                s.listings
                    .iter()
                    .filter(|l| {
                        owned_ids.contains(&l.id) || market::clean_uuid(&l.author_uuid) == uuid
                    })
                    .cloned()
                    .collect()
            })
            .unwrap_or_default();
        let equipped = state.as_ref().and_then(|s| s.equipped);
        let owned_count = mine.len();
        let coins = state.as_ref().map(|s| s.coins).unwrap_or(0);
        let is_admin = state.as_ref().map(|s| s.admin).unwrap_or(false);
        let mut store_acts: Vec<MarketAct> = Vec::new();

        // ---------------- header with cosmetic tabs ----------------
        let (tab_rect, _) = ui.allocate_exact_size(Vec2::new(inner_w, 46.0), Sense::hover());
        let sp = ui.painter().with_clip_rect(ui.clip_rect());
        cx_card(&sp, tab_rect, 0.0, PANEL, BORDER, 0.0);
        let labels_owned: Vec<String> = vec![
            "Skins".to_string(),
            "Store".to_string(),
            "Headwear".to_string(),
            "Wings".to_string(),
            "Pets".to_string(),
        ];
        let labels: Vec<&str> = labels_owned.iter().map(|s| s.as_str()).collect();
        let seg = Rect::from_min_size(
            egui::pos2(tab_rect.left() + 10.0, tab_rect.center().y - 15.0),
            Vec2::new(540.0, 30.0),
        );
        if let Some(tab) = cx_segment_row(
            ui,
            &sp,
            seg,
            "looks-tabs",
            &labels,
            self.looks_tab.min(4) as usize,
            8.2,
        ) {
            self.looks_tab = tab as u8;
        }
        let market_btn = Rect::from_min_size(
            egui::pos2(tab_rect.right() - 130.0, tab_rect.center().y - 14.0),
            Vec2::new(118.0, 28.0),
        );
        let hint = match self.looks_tab {
            0 => "Upload and preview the skin of your account",
            1 => "STORE: free Noxil Cape, 5 animated HD capes, 3D Wings and 3D Pets — buy with Noxil Coins",
            5 => "Create capes and see reviews in the community marketplace",
            2 => "Headwear made by Noxil Client",
            3 => "3D Wings: buy with Noxil Coins in the Store",
            _ => "3D Pets (Dog, Cat, T-Rex): buy with Noxil Coins in the Store",
        };
        let hint_avail = (market_btn.left() - seg.right() - 24.0).max(0.0);
        if hint_avail >= 50.0 {
            sp.text(
                egui::pos2(seg.right() + 14.0, tab_rect.center().y),
                Align2::LEFT_CENTER,
                cx_truncate(&sp, hint, &FontId::proportional(9.2), hint_avail),
                FontId::proportional(9.2),
                MUTED,
            );
        }
        let mhit = ui.interact(market_btn, egui::Id::new("looks-open-market"), Sense::click());
        if mhit.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if self.looks_tab == 5 {
            sp.rect_filled(market_btn, Rounding::ZERO, v_main());
        } else {
            sp.rect_filled(market_btn, Rounding::ZERO, Color32::from_rgba_unmultiplied(255, 255, 255, 26));
        }
        sp.rect_stroke(market_btn, Rounding::ZERO, Stroke::new(1.0, alpha(v_light(), 120)));
        sp.text(market_btn.center(), Align2::CENTER_CENTER, "MARKETPLACE", display_font(8.0), if self.looks_tab == 5 { Color32::from_rgb(26, 20, 4) } else { Color32::WHITE });
        if mhit.clicked() {
            self.looks_tab = 5;
        }

        if self.looks_tab == 5 {
            let content = Rect::from_min_max(
                egui::pos2(area.left(), tab_rect.bottom() + 10.0),
                area.right_bottom(),
            );
            ui.scope_builder(egui::UiBuilder::new().max_rect(content), |ui| {
                ui.set_clip_rect(content);
                ui.set_width(content.width());
                self.glossy_market(ui);
            });
            return;
        }

        let content = Rect::from_min_max(
            egui::pos2(area.left(), tab_rect.bottom() + 10.0),
            area.right_bottom(),
        );
        let mut equip_act: Option<u64> = None;
        ui.scope_builder(egui::UiBuilder::new().max_rect(content), |ui| {
            ui.set_clip_rect(content);
            ui.set_width(content.width());
            let area_h = content.height().max(120.0);
            match self.looks_tab {
                0 => {
                    // ---------------- SKINS ----------------
                    let p = ui.painter().with_clip_rect(content);
                    let base = egui::pos2(content.left() + 4.0, content.top() + 6.0);
                    let card_h = 230.0;
                    let upload = Rect::from_min_size(base, Vec2::new(190.0, card_h));
                    cx_card(&p, upload, 0.0, PANEL, BORDER, 0.0);
                    let tile = Rect::from_min_size(
                        upload.min + Vec2::new(12.0, 12.0),
                        Vec2::new(upload.width() - 24.0, 110.0),
                    );
                    p.rect_filled(tile, Rounding::same(8.0), Color32::from_rgba_unmultiplied(255, 255, 255, 22));
                    p.rect_stroke(tile, Rounding::same(8.0), Stroke::new(1.0, alpha(v_light(), 90)));
                    let tc = tile.center();
                    p.line_segment([egui::pos2(tc.x - 12.0, tc.y), egui::pos2(tc.x + 12.0, tc.y)], Stroke::new(2.2, Color32::WHITE));
                    p.line_segment([egui::pos2(tc.x, tc.y - 12.0), egui::pos2(tc.x, tc.y + 12.0)], Stroke::new(2.2, Color32::WHITE));
                    p.text(egui::pos2(upload.left() + 14.0, upload.top() + 142.0), Align2::LEFT_CENTER, "Upload a skin", display_font(10.4), Color32::WHITE);
                    p.text(egui::pos2(upload.left() + 14.0, upload.top() + 160.0), Align2::LEFT_CENTER, "PNG, 64x32, 64x64 or 128x128", FontId::proportional(8.4), MUTED);
                    let choose = Rect::from_min_size(egui::pos2(upload.left() + 14.0, upload.bottom() - 42.0), Vec2::new(104.0, 28.0));
                    let chit = ui.interact(choose, egui::Id::new("looks-choose-skin"), Sense::click());
                    if chit.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    let cho = ui.ctx().animate_bool_with_time(egui::Id::new("looks-choose-hov"), chit.hovered(), 0.12);
                    p.rect_filled(choose, Rounding::same(3.0), cx_mix(v_main(), v_light(), 0.5 * cho));
                    p.text(choose.center(), Align2::CENTER_CENTER, "CHOOSE FILE", display_font(8.0), Color32::from_rgb(26, 20, 4));
                    if chit.clicked() {
                        self.pick_skin();
                    }

                    let preview = Rect::from_min_size(
                        egui::pos2(upload.right() + 12.0, base.y),
                        Vec2::new(300.0, card_h),
                    );
                    cx_card(&p, preview, 0.0, PANEL, BORDER, 0.0);
                    p.text(egui::pos2(preview.left() + 14.0, preview.top() + 18.0), Align2::LEFT_CENTER, "YOUR SKIN", display_font(8.8), v_light());
                    let feet = egui::pos2(preview.center().x, preview.center().y + 4.0);
                    cx_skin_3d(
                        &p,
                        feet,
                        132.0,
                        self.skin.as_ref(),
                        self.head.as_ref(),
                        -0.28 + (self.time * 0.6).sin() * 0.18,
                        0.05,
                        self.skin_slim,
                    );
                    let account_name = self
                        .session
                        .as_ref()
                        .map(|s| s.username.clone())
                        .filter(|n| !n.trim().is_empty())
                        .unwrap_or_else(|| {
                            if self.config.username.trim().is_empty() {
                                "Player".to_string()
                            } else {
                                self.config.username.clone()
                            }
                        });
                    let info = format!(
                        "{}  •  {} model  •  live preview",
                        account_name,
                        if self.skin_slim { "Slim" } else { "Classic" }
                    );
                    p.text(
                        egui::pos2(preview.center().x, preview.bottom() - 14.0),
                        Align2::CENTER_CENTER,
                        cx_truncate(&p, &info, &FontId::proportional(8.4), preview.width() - 20.0),
                        FontId::proportional(8.4),
                        Color32::from_rgb(205, 228, 250),
                    );

                    // ---- Skin from a PNG link or from a player name ----
                    let src_x = preview.right() + 12.0;
                    let src_w = (content.right() - src_x - 2.0).max(260.0);
                    let src_card = Rect::from_min_size(egui::pos2(src_x, base.y), Vec2::new(src_w, card_h));
                    cx_card(&p, src_card, 0.0, PANEL, BORDER, 0.0);
                    p.text(
                        egui::pos2(src_card.left() + 14.0, src_card.top() + 18.0),
                        Align2::LEFT_CENTER,
                        "SKIN FROM LINK OR PLAYER NAME",
                        display_font(8.8),
                        v_light(),
                    );
                    let col_w = ((src_card.width() - 42.0) * 0.5).max(110.0);
                    let lx = src_card.left() + 14.0;
                    let rx = lx + col_w + 14.0;
                    p.text(
                        egui::pos2(lx + 2.0, src_card.top() + 42.0),
                        Align2::LEFT_CENTER,
                        "Skin link (PNG URL)",
                        FontId::proportional(9.0),
                        Color32::from_rgb(205, 228, 250),
                    );
                    let url_rect = Rect::from_min_size(
                        egui::pos2(lx, src_card.top() + 50.0),
                        Vec2::new(col_w, 30.0),
                    );
                    cx_input_frame(&p, url_rect, 5.0);
                    ui.scope_builder(egui::UiBuilder::new().max_rect(url_rect), |ui| {
                        ui.put(
                            url_rect,
                            egui::TextEdit::singleline(&mut self.skin_link_input)
                                .hint_text("https://.../skin.png")
                                .frame(false)
                                .margin(egui::Margin::symmetric(9.0, 6.0)),
                        );
                    });
                    let load_link = Rect::from_min_size(
                        egui::pos2(lx, src_card.top() + 86.0),
                        Vec2::new(108.0, 26.0),
                    );
                    let llhit = ui.interact(load_link, egui::Id::new("looks-load-link"), Sense::click());
                    if llhit.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    let llh = ui.ctx().animate_bool_with_time(egui::Id::new("looks-load-link-h"), llhit.hovered(), 0.12);
                    p.rect_filled(load_link, Rounding::same(3.0), cx_mix(v_main(), v_light(), 0.5 * llh));
                    p.text(load_link.center(), Align2::CENTER_CENTER, "LOAD LINK", display_font(8.0), Color32::from_rgb(26, 20, 4));
                    if llhit.clicked() {
                        self.load_skin_from_link();
                    }
                    p.text(
                        egui::pos2(rx + 2.0, src_card.top() + 131.0),
                        Align2::LEFT_CENTER,
                        "Player name",
                        FontId::proportional(9.0),
                        Color32::from_rgb(205, 228, 250),
                    );
                    let name_rect = Rect::from_min_size(
                        egui::pos2(rx, src_card.top() + 139.0),
                        Vec2::new(col_w, 30.0),
                    );
                    cx_input_frame(&p, name_rect, 5.0);
                    ui.scope_builder(egui::UiBuilder::new().max_rect(name_rect), |ui| {
                        ui.put(
                            name_rect,
                            egui::TextEdit::singleline(&mut self.skin_name_input)
                                .hint_text("Notch")
                                .frame(false)
                                .margin(egui::Margin::symmetric(9.0, 6.0)),
                        );
                    });
                    let load_name = Rect::from_min_size(
                        egui::pos2(rx, src_card.top() + 175.0),
                        Vec2::new(108.0, 26.0),
                    );
                    let lnhit = ui.interact(load_name, egui::Id::new("looks-load-name"), Sense::click());
                    if lnhit.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    let lnh = ui.ctx().animate_bool_with_time(egui::Id::new("looks-load-name-h"), lnhit.hovered(), 0.12);
                    p.rect_filled(load_name, Rounding::same(3.0), cx_mix(v_main(), v_light(), 0.5 * lnh));
                    p.text(load_name.center(), Align2::CENTER_CENTER, "LOAD PLAYER", display_font(8.0), Color32::from_rgb(26, 20, 4));
                    if lnhit.clicked() {
                        self.load_skin_from_name();
                    }
                    p.text(
                        egui::pos2(lx + 2.0, src_card.top() + 214.0),
                        Align2::LEFT_CENTER,
                        "Applies at once and is saved on this PC",
                        FontId::proportional(8.4),
                        Color32::from_rgb(205, 228, 250),
                    );
                    ui.ctx().request_repaint_after(std::time::Duration::from_millis(50));
                }
                1 | 3 | 4 => {
                    // ---------------- STORE: CAPES / WINGS / PETS ----------------
                    let want_wings = self.looks_tab == 3;
                    let want_pets = self.looks_tab == 4;
                    let items: Vec<market::Listing> = state
                        .as_ref()
                        .map(|s| {
                            s.listings
                                .iter()
                                .filter(|l| {
                                    if want_wings {
                                        is_wing_listing(l)
                                    } else if want_pets {
                                        is_pet_listing(l)
                                    } else {
                                        is_store_listing(l)
                                    }
                                })
                                .cloned()
                                .collect()
                        })
                        .unwrap_or_default();
                    let loading = state.is_none();
                    let area_h = content.height().max(120.0);
                    egui::ScrollArea::vertical()
                        .id_salt(("store-tab-scroll", self.looks_tab))
                        .max_height(area_h)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            let full_w = ui.available_width().max(620.0);
                            ui.set_width(full_w);
                            ui.spacing_mut().item_spacing = Vec2::new(10.0, 10.0);
                            let sp = ui.painter().with_clip_rect(ui.clip_rect());
                            if items.is_empty() {
                                market_empty_card(
                                    ui,
                                    &sp,
                                    full_w,
                                    if loading {
                                        "Loading the Store..."
                                    } else if want_wings {
                                        "No wings in the store yet"
                                    } else if want_pets {
                                        "No pets in the store yet"
                                    } else {
                                        "The store is empty"
                                    },
                                    "Noxil cosmetics appear here. Community capes stay in the Marketplace.",
                                );
                            } else {
                                let cols = 3usize;
                                let gap = 10.0;
                                let card_w =
                                    ((full_w - gap * (cols as f32 - 1.0)) / cols as f32).floor();
                                let card_h = 146.0;
                                for chunk in items.chunks(cols) {
                                    let (row_rect, _) = ui.allocate_exact_size(
                                        Vec2::new(full_w, card_h),
                                        Sense::hover(),
                                    );
                                    for (i, cape) in chunk.iter().enumerate() {
                                        let card = Rect::from_min_size(
                                            egui::pos2(
                                                row_rect.left() + i as f32 * (card_w + gap),
                                                row_rect.top(),
                                            ),
                                            Vec2::new(card_w, card_h),
                                        );
                                        let is_owned = owned_ids.contains(&cape.id)
                                            || market::clean_uuid(&cape.author_uuid) == uuid;
                                        let is_equipped = self.slot_equipped(cape);
                                        self.market_card(
                                            ui,
                                            &sp,
                                            card,
                                            cape,
                                            is_owned,
                                            is_equipped,
                                            coins,
                                            &uuid,
                                            is_admin,
                                            &mut store_acts,
                                        );
                                    }
                                }
                            }
                        });
                    for act in store_acts.drain(..) {
                        match act {
                            MarketAct::Buy(id) => {
                                if !self.market.busy {
                                    let png = state
                                        .as_ref()
                                        .and_then(|s| s.listings.iter().find(|l| l.id == id))
                                        .and_then(|l| market::b64_decode(&l.png));
                                    self.market.busy = true;
                                    market::spawn_buy(self.market.tx.clone(), uuid.clone(), id, png);
                                }
                            }
                            MarketAct::Equip(id) => {
                                if let Some(listing) = state
                                    .as_ref()
                                    .and_then(|s| s.listings.iter().find(|l| l.id == id))
                                    .cloned()
                                {
                                    if let Some(bytes) = market::b64_decode(&listing.png) {
                                        self.equip_local(&listing, &bytes);
                                        market::spawn_equip(
                                            self.market.tx.clone(),
                                            uuid.clone(),
                                            id,
                                            Some(bytes),
                                        );
                                    }
                                }
                            }
                            MarketAct::Unequip(id) => {
                                self.unequip_local(id);
                                market::spawn_equip(
                                    self.market.tx.clone(),
                                    uuid.clone(),
                                    0,
                                    None,
                                );
                            }
                            _ => {}
                        }
                    }
                }
                _ => {
                    // ---------------- HEADWEAR / BACKWEAR / PETS ----------------
                    let (slot, blurb, icon_kind) = match self.looks_tab {
                        2 => ("HEADWEAR", "Hats and helmets made by Noxil Client will appear here.", 0),
                        3 => ("BACKWEAR", "Wings, backpacks and jetpacks made by Noxil Client will appear here.", 1),
                        _ => ("PETS", "Little companions that follow you in game will appear here.", 2),
                    };
                    egui::ScrollArea::vertical()
                        .id_salt(("cine-looks-slot", self.looks_tab))
                        .max_height(area_h)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            let full_w = (ui.available_width() - 6.0).max(600.0);
                            ui.set_width(full_w);
                            ui.add_space(2.0);
                            let (head, _) = ui.allocate_exact_size(Vec2::new(full_w, 74.0), Sense::hover());
                            let hp = ui.painter().with_clip_rect(head);
                            cx_card(&hp, head, 0.0, PANEL, BORDER, 0.0);
                            hp.text(egui::pos2(head.left() + 18.0, head.top() + 22.0), Align2::LEFT_CENTER, slot, display_font(13.0), Color32::WHITE);
                            hp.text(egui::pos2(head.left() + 18.0, head.top() + 46.0), Align2::LEFT_CENTER, blurb, FontId::proportional(9.8), MUTED);
                            hp.rect_filled(
                                Rect::from_min_size(egui::pos2(head.right() - 112.0, head.center().y - 13.0), Vec2::new(94.0, 26.0)),
                                Rounding::ZERO,
                                alpha(v_main(), 26),
                            );
                            hp.text(egui::pos2(head.right() - 65.0, head.center().y), Align2::CENTER_CENTER, "COMING SOON", display_font(8.2), v_light());
                            ui.add_space(10.0);
                            let cols = 4usize;
                            let gap = 10.0;
                            let tw = ((full_w - gap * (cols as f32 - 1.0)) / cols as f32).floor();
                            for chunk in [0usize, 1].iter() {
                                let _ = chunk;
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing = Vec2::new(gap, gap);
                                    for i in 0..cols {
                                        let (tile, _) = ui.allocate_exact_size(Vec2::new(tw, 150.0), Sense::hover());
                                        let p = ui.painter().with_clip_rect(tile.expand(2.0));
                                        cx_card(&p, tile, 0.0, Color32::from_rgb(30, 84, 146), alpha(Color32::WHITE, 18), 0.0);
                                        let c = egui::pos2(tile.center().x, tile.top() + 54.0);
                                        // Slot icon: diamond, wing or paw depending on tab.
                                        match icon_kind {
                                            1 => {
                                                p.add(egui::Shape::convex_polygon(vec![c + Vec2::new(-20.0, 8.0), c + Vec2::new(-22.0, -10.0), c + Vec2::new(0.0, 2.0), c + Vec2::new(22.0, -10.0), c + Vec2::new(20.0, 8.0), c + Vec2::new(0.0, 14.0)], alpha(v_main(), 70), Stroke::NONE));
                                            }
                                            2 => {
                                                p.circle_filled(c + Vec2::new(0.0, 5.0), 10.0, alpha(v_main(), 70));
                                                for dx in [-12.0, -4.0, 4.0, 12.0] {
                                                    p.circle_filled(c + Vec2::new(dx, -9.0 + dx.abs() * 0.2), 4.0, alpha(v_main(), 70));
                                                }
                                            }
                                            _ => {
                                                p.add(egui::Shape::convex_polygon(vec![c + Vec2::new(0.0, -14.0), c + Vec2::new(18.0, 0.0), c + Vec2::new(0.0, 14.0), c + Vec2::new(-18.0, 0.0)], alpha(v_main(), 70), Stroke::NONE));
                                            }
                                        }
                                        p.text(egui::pos2(tile.center().x, tile.bottom() - 38.0), Align2::CENTER_CENTER, "Empty slot", FontId::proportional(10.4), Color32::WHITE);
                                        p.text(egui::pos2(tile.center().x, tile.bottom() - 20.0), Align2::CENTER_CENTER, format!("{} {}", slot.to_lowercase(), i + 1), FontId::proportional(8.8), DIM);
                                    }
                                });
                                ui.add_space(gap);
                            }
                            ui.add_space(2.0);
                            let (foot, _) = ui.allocate_exact_size(Vec2::new(full_w, 40.0), Sense::hover());
                            let fp = ui.painter().with_clip_rect(foot);
                            fp.text(egui::pos2(foot.left() + 6.0, foot.center().y), Align2::LEFT_CENTER, "New Noxil cosmetics drop with launcher updates. Everything you own will show up here.", FontId::proportional(9.4), MUTED);
                        });
                }
            }
        });
        if let Some(target) = equip_act {
            if !self.market.busy && !uuid.is_empty() {
                let png = if target != 0 {
                    state
                        .as_ref()
                        .and_then(|s| s.listings.iter().find(|l| l.id == target))
                        .and_then(|l| market::b64_decode(&l.png))
                } else {
                    None
                };
                self.market.busy = true;
                market::spawn_equip(self.market.tx.clone(), uuid.clone(), target, png);
            }
        }
    }

    fn looks_empty_state(&self, ui: &mut egui::Ui, title: &str, subtitle: &str) {
        let w = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 150.0), Sense::hover());
        let p = ui.painter().with_clip_rect(rect);
        p.rect_filled(rect, Rounding::same(12.0), Color32::from_rgb(30, 84, 146));
        p.rect_stroke(
            rect,
            Rounding::same(12.0),
            Stroke::new(1.0, alpha(Color32::WHITE, 16)),
        );
        let c = egui::pos2(rect.center().x, rect.top() + 48.0);
        p.rect_filled(
            Rect::from_center_size(c, Vec2::splat(40.0)),
            Rounding::same(12.0),
            alpha(v_main(), 26),
        );
        p.add(egui::Shape::convex_polygon(
            vec![
                c + Vec2::new(0.0, -8.0),
                c + Vec2::new(8.0, 0.0),
                c + Vec2::new(0.0, 8.0),
                c + Vec2::new(-8.0, 0.0),
            ],
            alpha(v_light(), 210),
            Stroke::NONE,
        ));
        p.text(
            egui::pos2(rect.center().x, rect.top() + 88.0),
            Align2::CENTER_CENTER,
            title,
            FontId::proportional(12.0),
            Color32::WHITE,
        );
        p.text(
            egui::pos2(rect.center().x, rect.top() + 108.0),
            Align2::CENTER_CENTER,
            subtitle,
            FontId::proportional(9.4),
            MUTED,
        );
    }

    pub(super) fn glossy_settings(&mut self, ui: &mut egui::Ui) {
        let area = ui.max_rect();
        let inner_w = (area.width() - 6.0).max(520.0);
        ui.set_width(inner_w);
        egui::ScrollArea::vertical()
            .id_salt("cine-settings-scroll")
            .max_height(area.height().max(120.0))
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let full_w = (area.width() - 8.0).max(500.0);
                ui.set_width(full_w);
                ui.spacing_mut().item_spacing = Vec2::new(12.0, 12.0);
                ui.style_mut().spacing.slider_width = 170.0;
                ui.style_mut().spacing.interact_size.y = 30.0;
                ui.style_mut().spacing.button_padding = Vec2::new(12.0, 6.0);
                let col_w = (full_w - 12.0) * 0.5;
                cx_settings_card(ui, "ACCENT THEME", |ui| {
                    ui.label(
                        RichText::new("Pick the accent colour used across the launcher.")
                            .size(10.0)
                            .color(MUTED),
                    );
                    ui.add_space(2.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(10.0, 10.0);
                        for (index, name) in ACCENT_THEME_NAMES.iter().enumerate() {
                            let (base, light) = accent_pair(index as u8);
                            let selected = self.config.accent_theme == index as u8;
                            let (rect, response) =
                                ui.allocate_exact_size(Vec2::new(112.0, 86.0), Sense::click());
                            if response.hovered() {
                                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                            }
                            let hov = ui.ctx().animate_bool_with_time(
                                egui::Id::new(("accent-theme-hover", index)),
                                response.hovered(),
                                0.14,
                            );
                            let painter = ui.painter().with_clip_rect(rect.expand(4.0));
                            let r = rect.translate(Vec2::new(0.0, -2.0 * hov));
                            let lift = hov.max(if selected { 0.55 } else { 0.0 });
                            painter.rect_filled(
                                r,
                                Rounding::same(13.0),
                                cx_mix(
                                    Color32::from_rgb(25, 25, 31),
                                    Color32::from_rgb(33, 33, 41),
                                    hov,
                                ),
                            );
                            let c = egui::pos2(r.center().x, r.top() + 31.0);
                            // Soft halo in the theme colour for the picked card.
                            painter.circle_filled(c, 24.0 + 4.0 * hov, alpha(light, (26.0 * lift) as u8));
                            // Round two-tone swatch: base on the left, light on the right.
                            painter.circle_filled(c, 19.0, base);
                            let mut half = Vec::with_capacity(17);
                            for k in 0..=16 {
                                let a = -std::f32::consts::FRAC_PI_2
                                    + std::f32::consts::PI * k as f32 / 16.0;
                                half.push(egui::pos2(c.x + a.cos() * 19.0, c.y + a.sin() * 19.0));
                            }
                            painter.add(egui::Shape::convex_polygon(half, light, Stroke::NONE));
                            painter.circle_filled(c + Vec2::new(-5.5, -6.5), 5.5, alpha(Color32::WHITE, 48));
                            painter.circle_stroke(c, 19.0, Stroke::new(1.0, alpha(Color32::BLACK, 70)));
                            painter.rect_stroke(
                                r,
                                Rounding::same(13.0),
                                Stroke::new(
                                    if selected { 2.0 } else { 1.0 },
                                    if selected {
                                        light
                                    } else {
                                        cx_mix(
                                            alpha(Color32::WHITE, 22),
                                            alpha(Color32::WHITE, 70),
                                            hov,
                                        )
                                    },
                                ),
                            );
                            if selected {
                                let badge = egui::pos2(r.right() - 15.0, r.top() + 15.0);
                                painter.circle_filled(badge, 8.5, light);
                                cx_check(&painter, badge, 6.2, Color32::from_rgb(16, 16, 20), 1.0);
                            }
                            painter.text(
                                egui::pos2(r.center().x, r.bottom() - 19.0),
                                Align2::CENTER_CENTER,
                                *name,
                                FontId::proportional(10.4),
                                if selected {
                                    Color32::WHITE
                                } else if hov > 0.4 {
                                    INK
                                } else {
                                    MUTED
                                },
                            );
                            if response.clicked() {
                                set_accent_theme(index as u8);
                                self.config.accent_theme = index as u8;
                                self.config.save();
                                style(ui.ctx());
                            }
                        }
                    });
                });
                let account_name = self
                    .session
                    .as_ref()
                    .map(|s| s.username.clone())
                    .unwrap_or_else(|| self.config.username.clone());
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(12.0, 12.0);
                    ui.vertical(|ui| {
                        ui.set_width(col_w);
                        ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
                        cx_settings_card(ui, "ACCOUNTS", |ui| {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("◉").size(18.0).color(v_light()));
                                ui.label(
                                    RichText::new(format!("{} (active)", account_name))
                                        .size(12.0)
                                        .color(INK),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if self.session.is_some()
                                            && ui.add(cx_soft_button("Remove")).clicked()
                                        {
                                            self.sign_out();
                                        }
                                    },
                                );
                            });
                            if ui.add(cx_soft_button("+ Add account")).clicked() {
                                self.accounts_open = true;
                            }
                        });
                        cx_settings_card(ui, "PERFORMANCE & JAVA", |ui| {
                            let mut fast = self.config.insta_launch;
                            if ui
                                .checkbox(
                                    &mut fast,
                                    RichText::new("Performance mode (fast launch)")
                                        .size(11.0)
                                        .color(INK),
                                )
                                .changed()
                            {
                                self.config.insta_launch = fast;
                                self.config.save();
                            }
                            let mut cache = self.config.fast_launch;
                            if ui
                                .checkbox(
                                    &mut cache,
                                    RichText::new("Layered Fast Launch asset cache")
                                        .size(11.0)
                                        .color(INK),
                                )
                                .changed()
                            {
                                self.config.fast_launch = cache;
                                self.config.save();
                            }
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("Memory").size(11.0).color(MUTED));
                                let mut ram = self.config.ram_mb;
                                if ui
                                    .add(egui::Slider::new(&mut ram, 1024..=16384).suffix(" MB"))
                                    .changed()
                                {
                                    self.config.ram_mb = ram;
                                    self.config.save();
                                }
                            });
                            ui.label(
                                RichText::new("Java path (empty = bundled/system)")
                                    .size(9.6)
                                    .color(DIM),
                            );
                            let mut java = self.config.java_path.clone();
                            if ui
                                .add(
                                    egui::TextEdit::singleline(&mut java)
                                        .desired_width(ui.available_width()),
                                )
                                .changed()
                            {
                                self.config.java_path = java;
                                self.config.save();
                            }
                        });
                        cx_settings_card(ui, "BACKGROUND", |ui| {
                            ui.label(
                                RichText::new(
                                    "PNG, JPEG, animated GIF or MP4 video · drag & drop supported",
                                )
                                .size(10.0)
                                .color(MUTED),
                            );
                            ui.horizontal(|ui| {
                                if ui.add(cx_soft_button("Choose background…")).clicked() {
                                    self.pick_background();
                                }
                                if !self.background.path.is_empty()
                                    && ui.add(cx_soft_button("Reset")).clicked()
                                {
                                    self.clear_background(ui.ctx());
                                }
                            });
                            if !self.background.path.is_empty() {
                                let mut zoom = self.config.background_zoom;
                                if ui
                                    .add(
                                        egui::Slider::new(&mut zoom, 1.0..=3.0)
                                            .text("Crop / zoom"),
                                    )
                                    .changed()
                                {
                                    self.config.background_zoom = zoom;
                                    self.config.save();
                                }
                            }
                        });
                    });
                    ui.vertical(|ui| {
                        ui.set_width(col_w);
                        ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
                        cx_settings_card(ui, "AUTO-INSTALL MODS", |ui| {
                            ui.label(
                                RichText::new(
                                    "Any .jar placed here is copied into each new instance automatically.",
                                )
                                .size(10.0)
                                .color(MUTED),
                            );
                            ui.horizontal(|ui| {
                                if ui.add(cx_soft_button("Open folder")).clicked() {
                                    open_in_file_manager(&instance::auto_mods_dir());
                                }
                                if ui.add(cx_soft_button("Add .jar")).clicked() {
                                    if let Some(path) = rfd::FileDialog::new()
                                        .add_filter("Minecraft mods", &["jar"])
                                        .pick_file()
                                    {
                                        if let Some(name) = path.file_name() {
                                            match std::fs::copy(
                                                &path,
                                                instance::auto_mods_dir().join(name),
                                            ) {
                                                Ok(_) => self.toast(Level::Ok, "Automatic mod added"),
                                                Err(e) => self.toast(
                                                    Level::Warn,
                                                    format!("Could not add mod: {}", e),
                                                ),
                                            }
                                        }
                                    }
                                }
                            });
                        });
                        cx_settings_card(ui, "MODS & FILES", |ui| {
                            ui.label(
                                RichText::new(
                                    "Manage mods for the selected instance. Additions are applied to this instance only.",
                                )
                                .size(10.0)
                                .color(MUTED),
                            );
                            ui.horizontal(|ui| {
                                if ui.add(cx_soft_button("Open mods folder")).clicked() {
                                    open_in_file_manager(&self.current().mods_dir());
                                }
                                if ui.add(cx_soft_button("Open data folder")).clicked() {
                                    open_in_file_manager(&paths::data_dir());
                                }
                            });
                        });
                        cx_settings_card(ui, "FRIENDS & PRESENCE", |ui| {
                            let mut rpc = self.config.discord_rpc;
                            if ui
                                .checkbox(
                                    &mut rpc,
                                    RichText::new("Show launcher and game on Discord")
                                        .size(11.0)
                                        .color(INK),
                                )
                                .changed()
                            {
                                self.config.discord_rpc = rpc;
                                self.config.save();
                            }
                            let notify = [
                                (self.config.notify_friend_follows, "Notify me when someone follows me", 0usize),
                                (self.config.notify_friend_followbacks, "Notify me when someone follows me back", 1),
                                (self.config.notify_friend_messages, "Notify me about messages and invites", 2),
                                (self.config.show_friend_online, "Show my online status to friends", 3),
                                (self.config.private_friend_profile, "Private profile: hide follows and followers", 4),
                            ];
                            let mut changed = false;
                            for (value, label, which) in notify {
                                let mut enabled = value;
                                if ui
                                    .checkbox(&mut enabled, RichText::new(label).size(11.0).color(INK))
                                    .changed()
                                {
                                    match which {
                                        0 => self.config.notify_friend_follows = enabled,
                                        1 => self.config.notify_friend_followbacks = enabled,
                                        2 => self.config.notify_friend_messages = enabled,
                                        3 => self.config.show_friend_online = enabled,
                                        _ => self.config.private_friend_profile = enabled,
                                    }
                                    changed = true;
                                }
                            }
                            if changed {
                                self.config.save();
                            }
                            ui.horizontal(|ui| {
                                if ui.add(cx_soft_button("Refresh friends")).clicked()
                                    && !self.friends.my_uuid.is_empty()
                                {
                                    let tx = self.friends_tx.clone();
                                    let uuid = self.friends.my_uuid.clone();
                                    std::thread::spawn(move || {
                                        if let Ok(value) = http::get_friends(&uuid) {
                                            let (friends, pending) = friends::parse_friend_list(&value);
                                            let _ = tx.send(friends::FriendsEvent::FriendListLoaded {
                                                friends,
                                                pending,
                                            });
                                        }
                                    });
                                }
                                if ui.add(cx_soft_button("Reconnect / sign in")).clicked() {
                                    self.start_login();
                                }
                            });
                        });
                    });
                });
                ui.add_space(8.0);
            });
    }
}

fn cx_settings_card<R>(ui: &mut egui::Ui, title: &str, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    egui::Frame::none()
        .fill(Color32::from_rgb(30, 84, 146))
        .rounding(Rounding::same(14.0))
        .stroke(Stroke::new(1.0, BORDER))
        .inner_margin(egui::Margin::same(14.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 7.0);
            ui.label(
                RichText::new(title)
                    .size(9.0)
                    .strong()
                    .color(v_light()),
            );
            add(ui)
        })
        .inner
}
// ------------------------------------------------------- marketplace UI ----

const MARKET_PALETTE: [[u8; 3]; 16] = [
    [255, 255, 255],
    [20, 20, 26],
    [120, 120, 132],
    [239, 68, 68],
    [249, 115, 22],
    [250, 204, 21],
    [132, 204, 22],
    [34, 197, 94],
    [6, 182, 212],
    [56, 189, 248],
    [59, 130, 246],
    [139, 92, 246],
    [168, 85, 247],
    [217, 70, 239],
    [236, 72, 153],
    [161, 98, 57],
];

fn preview_mix(a: (u8, u8, u8), b: (u8, u8, u8), t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    Color32::from_rgb(
        (a.0 as f32 + (b.0 as f32 - a.0 as f32) * t) as u8,
        (a.1 as f32 + (b.1 as f32 - a.1 as f32) * t) as u8,
        (a.2 as f32 + (b.2 as f32 - a.2 as f32) * t) as u8,
    )
}

/// Painted feathered wings preview used on Wings store cards (no cape shape).
fn preview_wings(painter: &egui::Painter, prev: Rect, style: &str, time: f32) {
    let pal: [(u8, u8, u8); 3] = if style.contains("angel") {
        [(159, 180, 214), (242, 247, 255), (255, 224, 138)]
    } else if style.contains("demon") {
        [(14, 6, 26), (107, 43, 192), (224, 160, 255)]
    } else {
        [(6, 20, 46), (22, 114, 216), (184, 240, 255)]
    };
    let root_base = egui::pos2(prev.center().x, prev.top() + 66.0);
    for side in [-1.0f32, 1.0] {
        for layer in 0..2 {
            let count: i32 = if layer == 0 { 7 } else { 5 };
            for i in 0..count {
                let tt = i as f32 / (count - 1) as f32;
                let base_deg = if layer == 0 { -10.0 + i as f32 * 11.5 } else { -2.0 + i as f32 * 15.0 };
                let deg = base_deg + (time * 2.2 + i as f32 * 0.35 + layer as f32).sin() * 6.0;
                let a = deg.to_radians();
                let len = if layer == 0 {
                    24.0 + 16.0 * (tt * std::f32::consts::PI).sin()
                } else {
                    15.0 + 9.0 * (tt * std::f32::consts::PI).sin()
                };
                let root = egui::pos2(root_base.x + side * 5.0, root_base.y);
                let dx = a.cos();
                let dy = -a.sin();
                let tip = egui::pos2(root.x + side * dx * len, root.y + dy * len);
                let perp = egui::vec2(-dy, dx);
                let wb = if layer == 0 { 5.0 } else { 3.6 };
                let wt = 1.2;
                let pts = vec![
                    root + perp * wb,
                    tip + perp * wt,
                    tip - perp * wt,
                    root - perp * wb,
                ];
                let fill = if layer == 0 {
                    preview_mix(pal[0], pal[1], 0.35 + 0.6 * tt)
                } else {
                    preview_mix(pal[1], pal[2], tt)
                };
                painter.add(egui::Shape::convex_polygon(
                    pts,
                    fill,
                    egui::Stroke::new(0.6, preview_mix(pal[2], (255, 255, 255), 0.35)),
                ));
            }
        }
    }
}

/// Painted blocky 3D pet preview used on Pets store cards (no cape shape).
fn preview_pet(painter: &egui::Painter, prev: Rect, style: &str, time: f32) {
    let k = (prev.width() / 66.0).min(prev.height() / 108.0) * 0.92;
    let bob = (time * 2.1).sin() * 2.0;
    let shift_x = if style.contains("trex") || style.contains("t-rex") { -1.0 } else { 0.0 };
    let c = egui::pos2(prev.center().x + shift_x, prev.center().y + bob);
    let pt = |x: f32, y: f32| egui::pos2(c.x + x * k, c.y + y * k);
    let shade = |rgb: (u8, u8, u8), f: f32| -> Color32 {
        Color32::from_rgb(
            ((rgb.0 as f32) * f).min(255.0) as u8,
            ((rgb.1 as f32) * f).min(255.0) as u8,
            ((rgb.2 as f32) * f).min(255.0) as u8,
        )
    };
    let block = |dx: f32, dy: f32, w: f32, h: f32, d: f32, rgb: (u8, u8, u8)| {
        let x = c.x + dx * k;
        let y = c.y + dy * k;
        let bw = w * k;
        let bh = h * k;
        let ox = d * k * 0.55;
        let oy = -d * k * 0.5;
        painter.add(egui::Shape::convex_polygon(
            vec![
                egui::pos2(x, y),
                egui::pos2(x + ox, y + oy),
                egui::pos2(x + bw + ox, y + oy),
                egui::pos2(x + bw, y),
            ],
            shade(rgb, 1.16),
            egui::Stroke::NONE,
        ));
        painter.add(egui::Shape::convex_polygon(
            vec![
                egui::pos2(x + bw, y),
                egui::pos2(x + bw + ox, y + oy),
                egui::pos2(x + bw + ox, y + bh + oy),
                egui::pos2(x + bw, y + bh),
            ],
            shade(rgb, 0.72),
            egui::Stroke::NONE,
        ));
        painter.rect_filled(
            Rect::from_min_size(egui::pos2(x, y), Vec2::new(bw, bh)),
            0.0,
            shade(rgb, 1.0),
        );
        painter.rect_stroke(
            Rect::from_min_size(egui::pos2(x, y), Vec2::new(bw, bh)),
            0.0,
            egui::Stroke::new(0.6, Color32::from_rgba_unmultiplied(4, 16, 36, 90)),
        );
    };
    let face = |dx: f32, dy: f32, w: f32, h: f32, color: Color32, round: f32| {
        painter.rect_filled(
            Rect::from_min_size(egui::pos2(c.x + dx * k, c.y + dy * k), Vec2::new(w * k, h * k)),
            round * k,
            color,
        );
    };
    let white = Color32::WHITE;
    let black = Color32::from_rgb(17, 17, 17);
    if style.contains("trex") || style.contains("t-rex") {
        let body = (143, 191, 106);
        let body2 = (127, 175, 90);
        let belly = Color32::from_rgb(201, 219, 160);
        let stripe = (94, 138, 70);
        let dark = (78, 122, 58);
        let eye_c = Color32::from_rgb(36, 26, 38);
        let mouth = Color32::from_rgb(181, 58, 58);
        let tongue = Color32::from_rgb(224, 106, 106);
        let teeth = Color32::from_rgb(242, 242, 230);
        let claw = Color32::from_rgb(237, 230, 200);
        let wag = (time * 4.0).sin() * 1.5;
        // striped tail behind
        block(30.0 + wag * 2.2, 16.0, 10.0, 9.0, 6.0, body2);
        block(21.0 + wag * 1.6, 12.0, 14.0, 12.0, 7.0, body);
        block(10.0 + wag * 0.8, 8.0, 18.0, 16.0, 9.0, body);
        face(22.0 + wag * 1.6, 12.0, 4.0, 12.0, preview_mix(stripe, (255, 255, 255), 0.05), 0.0);
        face(12.0 + wag * 0.8, 8.0, 4.0, 16.0, preview_mix(stripe, (255, 255, 255), 0.05), 0.0);
        // legs, feet and little claws
        block(-11.0, 24.0, 9.0, 8.0, 6.0, body2);
        block(2.0, 24.0, 9.0, 8.0, 6.0, body2);
        block(-12.0, 30.0, 11.0, 4.0, 5.0, body);
        block(1.0, 30.0, 11.0, 4.0, 5.0, body);
        face(-12.0, 31.0, 2.0, 2.0, claw, 1.0);
        face(-8.0, 31.0, 2.0, 2.0, claw, 1.0);
        face(2.0, 31.0, 2.0, 2.0, claw, 1.0);
        face(6.0, 31.0, 2.0, 2.0, claw, 1.0);
        // body + belly + back stripe
        block(-12.0, 2.0, 24.0, 24.0, 10.0, body);
        face(-9.0, 9.0, 15.0, 13.0, belly, 3.0);
        face(-12.0, 2.0, 24.0, 3.0, preview_mix(stripe, (255, 255, 255), 0.05), 0.0);
        // tiny arms with claws
        block(-17.0, 10.0, 5.0, 5.0, 5.0, dark);
        block(11.0, 10.0, 5.0, 5.0, 5.0, dark);
        face(-18.0, 12.0, 3.0, 2.0, claw, 1.0);
        face(14.0, 12.0, 3.0, 2.0, claw, 1.0);
        // neck + big head
        block(-8.0, -5.0, 16.0, 10.0, 8.0, body);
        block(-20.0, -27.0, 30.0, 22.0, 11.0, body);
        face(-15.0, -27.0, 8.0, 3.0, preview_mix(stripe, (255, 255, 255), 0.05), 0.0);
        // upper snout + nostrils
        block(-30.0, -19.0, 16.0, 10.0, 8.0, body);
        face(-27.0, -18.0, 2.0, 2.0, preview_mix(dark, (255, 255, 255), 0.05), 1.0);
        // open red mouth with tongue, lower jaw and white teeth
        block(-27.0, -8.0, 14.0, 4.0, 6.0, (201, 219, 160));
        face(-28.0, -11.0, 14.0, 3.0, mouth, 1.0);
        face(-24.0, -10.0, 6.0, 2.0, tongue, 1.0);
        face(-26.0, -12.0, 2.0, 2.0, teeth, 0.5);
        face(-21.0, -12.0, 2.0, 2.0, teeth, 0.5);
        face(-16.0, -12.0, 2.0, 2.0, teeth, 0.5);
        face(-24.0, -8.0, 2.0, 2.0, teeth, 0.5);
        face(-18.0, -8.0, 2.0, 2.0, teeth, 0.5);
        // big dark eyes with a white glint
        face(-17.0, -23.0, 6.0, 6.0, eye_c, 2.0);
        face(-5.0, -23.0, 6.0, 6.0, eye_c, 2.0);
        face(-15.5, -22.0, 2.2, 2.2, white, 1.0);
        face(-3.5, -22.0, 2.2, 2.2, white, 1.0);
    } else {
        let is_cat = style.contains("cat");
        let body = if is_cat { (224, 138, 60) } else { (176, 122, 69) };
        let head = if is_cat { (242, 166, 90) } else { (217, 160, 102) };
        let ear = if is_cat { (139, 74, 31) } else { (107, 68, 35) };
        let snout = if is_cat { Color32::from_rgb(255, 227, 194) } else { Color32::from_rgb(242, 215, 182) };
        let wag = (time * 2.8).sin() * 1.5;
        block(15.0 + wag, 6.0, 7.0, 7.0, 5.0, body);
        block(-8.0, 20.0, 7.0, 10.0, 5.0, body);
        block(3.0, 20.0, 7.0, 10.0, 5.0, body);
        block(-8.0, 0.0, 21.0, 20.0, 9.0, body);
        // head with ears
        block(-14.0, -16.0, 24.0, 20.0, 10.0, head);
        block(-15.0, -23.0, 6.0, 8.0, 5.0, ear);
        block(4.0, -23.0, 6.0, 8.0, 5.0, ear);
        block(-20.0, -8.0, 11.0, 8.0, 6.0, if is_cat { (224, 138, 60) } else { (176, 122, 69) });
        face(-21.0, -5.0, 12.0, 4.0, snout, 1.5);
        if is_cat {
            let green = Color32::from_rgb(59, 165, 93);
            face(-11.0, -11.0, 6.0, 6.0, green, 2.0);
            face(-2.0, -11.0, 6.0, 6.0, green, 2.0);
            face(-9.0, -9.0, 2.0, 3.0, black, 1.0);
            face(0.0, -9.0, 2.0, 3.0, black, 1.0);
            face(-17.0, -4.0, 3.0, 2.0, Color32::from_rgb(255, 154, 168), 1.0);
        } else {
            face(-11.0, -11.0, 6.0, 6.0, black, 2.0);
            face(-2.0, -11.0, 6.0, 6.0, black, 2.0);
            face(-10.0, -10.0, 2.0, 2.0, white, 1.0);
            face(-1.0, -10.0, 2.0, 2.0, white, 1.0);
            face(-18.0, -4.0, 4.5, 3.0, black, 1.0);
        }
    }
}

fn is_wing_listing(l: &market::Listing) -> bool {
    l.name.to_lowercase().contains("wing")
}

fn is_pet_listing(l: &market::Listing) -> bool {
    l.name.to_lowercase().contains("pet")
}

/// True for cosmetics sold in the STORE (Noxil logo cape, animated HD capes, 3D wings, 3D pets).
/// All community capes stay in the MARKETPLACE, free or paid.
fn is_store_listing(l: &market::Listing) -> bool {
    let name = l.name.trim().to_lowercase();
    name == "noxil cape" || name.contains("wing") || name.contains("pet") || name.contains(" hd")
}

enum MarketAct {
    Buy(u64),
    Equip(u64),
    Unequip(u64),
    Delete(u64),
    Review(u64, bool),
    Submit,
    Refresh,
}

fn market_coin(painter: &egui::Painter, center: egui::Pos2, size: f32) {
    painter.circle_filled(center, size, Color32::from_rgb(247, 201, 72));
    painter.circle_stroke(
        center,
        size,
        Stroke::new(1.0, Color32::from_rgb(161, 112, 20)),
    );
    painter.circle_stroke(
        center,
        size * 0.62,
        Stroke::new(1.0, Color32::from_rgb(196, 146, 34)),
    );
    painter.add(egui::Shape::convex_polygon(
        vec![
            center + Vec2::new(0.0, -size * 0.36),
            center + Vec2::new(size * 0.3, 0.0),
            center + Vec2::new(0.0, size * 0.36),
            center + Vec2::new(-size * 0.3, 0.0),
        ],
        Color32::from_rgb(255, 238, 176),
        Stroke::NONE,
    ));
}

fn market_button(
    ui: &mut egui::Ui,
    painter: &egui::Painter,
    rect: Rect,
    id: &str,
    label: &str,
    primary: bool,
    active: bool,
    enabled: bool,
) -> bool {
    let hit = ui.interact(
        rect,
        egui::Id::new(("market-btn", id)),
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    if hit.hovered() && enabled {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let hov = ui.ctx().animate_bool_with_time(
        hit.id.with("market-btn-hover"),
        hit.hovered() && enabled,
        0.14,
    );
    let (fill, border, ink) = if !enabled {
        (
            Color32::from_rgba_unmultiplied(255, 255, 255, 8),
            alpha(Color32::WHITE, 18),
            alpha(MUTED, 150),
        )
    } else if primary || active {
        (
            cx_mix(
                v_deep(),
                v_main(),
                if active { 0.4 + hov * 0.45 } else { hov },
            ),
            alpha(v_light(), 130),
            Color32::WHITE,
        )
    } else {
        (
            cx_mix(
                Color32::from_rgba_unmultiplied(255, 255, 255, 10),
                Color32::from_rgba_unmultiplied(255, 255, 255, 28),
                hov,
            ),
            BORDER,
            INK,
        )
    };
    painter.rect_filled(rect, Rounding::same(9.0), fill);
    painter.rect_stroke(rect, Rounding::same(9.0), Stroke::new(1.0, border));
    let font = display_font(9.8);
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        cx_truncate(painter, label, &font, rect.width() - 6.0),
        font,
        ink,
    );
    hit.clicked() && enabled
}

fn market_preview(
    painter: &egui::Painter,
    rect: Rect,
    tex: Option<egui::TextureId>,
    uv: Rect,
    accent: Color32,
    label: &str,
) {
    painter.rect_filled(
        rect,
        Rounding::same(8.0),
        Color32::from_rgba_unmultiplied(9, 6, 18, 235),
    );
    painter.rect_stroke(rect, Rounding::same(8.0), Stroke::new(1.4, accent));
    painter.text(
        rect.left_top() + Vec2::new(7.0, 10.0),
        Align2::LEFT_CENTER,
        label,
        display_font(7.8),
        accent,
    );
    let inner = Rect::from_min_max(
        rect.left_top() + Vec2::new(8.0, 22.0),
        rect.right_bottom() - Vec2::new(8.0, 8.0),
    );
    if let Some(id) = tex {
        let h = inner.height();
        let w = (h * (10.0 / 22.0)).min(inner.width());
        let cape_rect = Rect::from_center_size(inner.center(), Vec2::new(w, h));
        painter.rect_filled(
            cape_rect.expand(1.5),
            Rounding::same(2.0),
            Color32::from_rgba_unmultiplied(255, 255, 255, 16),
        );
        painter.image(id, cape_rect, uv, Color32::WHITE);
    }
}

fn market_empty_card(
    ui: &mut egui::Ui,
    painter: &egui::Painter,
    width: f32,
    title: &str,
    body: &str,
) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 96.0), Sense::hover());
    cx_card(painter, rect, 14.0, PANEL, BORDER, 0.0);
    painter.text(
        egui::pos2(rect.center().x, rect.top() + 34.0),
        Align2::CENTER_CENTER,
        title,
        display_font(12.5),
        Color32::WHITE,
    );
    painter.text(
        egui::pos2(rect.center().x, rect.top() + 58.0),
        Align2::CENTER_CENTER,
        body,
        FontId::proportional(10.0),
        MUTED,
    );
}

fn market_heading(painter: &egui::Painter, ui: &mut egui::Ui, width: f32, label: &str) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 18.0), Sense::hover());
    painter.text(
        egui::pos2(rect.left() + 4.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        display_font(9.2),
        v_light(),
    );
}

impl App {
    fn market_card(
        &mut self,
        ui: &mut egui::Ui,
        painter: &egui::Painter,
        rect: Rect,
        cape: &market::Listing,
        owned: bool,
        equipped: bool,
        coins: u64,
        uuid: &str,
        admin: bool,
        acts: &mut Vec<MarketAct>,
    ) {
        cx_card(painter, rect, 12.0, PANEL, BORDER, 0.0);
        let prev = Rect::from_min_size(rect.min + Vec2::new(10.0, 11.0), Vec2::new(66.0, 108.0));
        painter.rect_filled(
            prev,
            Rounding::same(8.0),
            Color32::from_rgba_unmultiplied(12, 18, 10, 230),
        );
        painter.rect_stroke(
            prev,
            Rounding::same(8.0),
            Stroke::new(1.0, alpha(v_light(), 52)),
        );
        let name_l = cape.name.to_lowercase();
        let wing_preview = name_l.contains("wing");
        let pet_preview = name_l.contains("pet");
        // Cape preview behind the player: animated filmstrips animate here too.
        if !wing_preview && !pet_preview {
            let anim = self.market.listing_anim(ui.ctx(), cape, self.time);
            if let Some((tex, uv)) = &anim {
                let cape_rect = Rect::from_min_size(
                    egui::pos2(prev.left() + 24.0, prev.top() + 5.0),
                    Vec2::new(38.0, 86.0),
                );
                painter.image(tex.id(), cape_rect, *uv, Color32::WHITE);
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(70));
            } else if let Some(tex) = self.market.listing_texture(ui.ctx(), cape) {
                let uv = Rect::from_min_max(egui::pos2(0.5, 0.0), egui::pos2(1.0, 1.0));
                let cape_rect = Rect::from_min_size(
                    egui::pos2(prev.left() + 24.0, prev.top() + 5.0),
                    Vec2::new(38.0, 86.0),
                );
                painter.image(tex.id(), cape_rect, uv, Color32::WHITE);
            } else {
                painter.text(
                    prev.center(),
                    Align2::CENTER_CENTER,
                    "PNG",
                    display_font(9.0),
                    alpha(MUTED, 140),
                );
            }
        }
        if wing_preview {
            // Real wings behind the player, not a cape.
            preview_wings(painter, prev, &name_l, self.time as f32);
            let feet = egui::pos2(prev.center().x, prev.center().y + 6.0);
            cx_skin_3d(
                painter,
                feet,
                54.0,
                self.skin.as_ref(),
                self.head.as_ref(),
                -0.20,
                0.04,
                self.skin_slim,
            );
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(50));
        } else if pet_preview {
            // 3D blocky pet in front, the player is not shown.
            preview_pet(painter, prev, &name_l, self.time as f32);
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(50));
        } else {
            // The logged-in account's own skin is shown in the store preview,
            // wearing the cape the card is offering.
            let feet = egui::pos2(prev.center().x - 6.0, prev.center().y + 2.0);
            cx_skin_3d(
                painter,
                feet,
                60.0,
                self.skin.as_ref(),
                self.head.as_ref(),
                -0.20,
                0.04,
                self.skin_slim,
            );
        }
        let info_left = prev.right() + 10.0;
        let info_w = (rect.right() - 10.0 - info_left).max(40.0);
        let own = market::clean_uuid(&cape.author_uuid) == uuid;
        let can_delete = admin || own;
        let title_font = display_font(12.2);
        let title_w = if can_delete {
            (info_w - 24.0).max(40.0)
        } else {
            info_w
        };
        painter.text(
            egui::pos2(info_left, rect.top() + 19.0),
            Align2::LEFT_CENTER,
            cx_truncate(painter, &cape.name, &title_font, title_w),
            title_font,
            Color32::WHITE,
        );
        let author_style = FontId::proportional(9.6);
        if can_delete {
            let del_rect = Rect::from_center_size(
                egui::pos2(rect.right() - 17.0, rect.top() + 16.0),
                Vec2::splat(22.0),
            );
            let del_hit = ui.interact(
                del_rect,
                egui::Id::new(("market-card-del", cape.id)),
                Sense::click(),
            );
            if del_hit.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            let del_hover = ui.ctx().animate_bool_with_time(
                del_hit.id.with("del-hover"),
                del_hit.hovered(),
                0.12,
            );
            painter.circle_filled(
                del_rect.center(),
                10.0,
                cx_mix(
                    Color32::from_rgba_unmultiplied(255, 255, 255, 10),
                    Color32::from_rgba_unmultiplied(248, 120, 120, 80),
                    del_hover,
                ),
            );
            painter.text(
                del_rect.center(),
                Align2::CENTER_CENTER,
                "×",
                FontId::proportional(14.0),
                if del_hit.hovered() {
                    Color32::from_rgb(255, 175, 165)
                } else {
                    MUTED
                },
            );
            if del_hit.clicked() {
                acts.push(MarketAct::Delete(cape.id));
            }
        }
        let author = if own {
            format!("by {} (you)", cape.author)
        } else {
            format!("by {}", cape.author)
        };
        painter.text(
            egui::pos2(info_left, rect.top() + 37.0),
            Align2::LEFT_CENTER,
            cx_truncate(painter, &author, &author_style, info_w),
            author_style,
            MUTED,
        );
        market_coin(painter, egui::pos2(info_left + 7.0, rect.top() + 58.0), 7.0);
        let price_font = display_font(13.2);
        let price_text = if cape.price == 0 { "FREE".to_string() } else { cape.price.to_string() };
        painter.text(
            egui::pos2(info_left + 19.0, rect.top() + 58.0),
            Align2::LEFT_CENTER,
            &price_text,
            price_font.clone(),
            Color32::from_rgb(247, 201, 72),
        );
        let price_w = cx_text_width(painter, &price_text, &price_font);
        painter.text(
            egui::pos2(info_left + 25.0 + price_w, rect.top() + 59.0),
            Align2::LEFT_CENTER,
            if own { "owned" } else if cape.price == 0 { "" } else { "coins" },
            FontId::proportional(9.0),
            MUTED,
        );
        let price = cape.price as u64;
        let short = coins < price && !owned;
        if short {
            let note = format!("Need {} more coins", price - coins);
            let note_font = FontId::proportional(9.0);
            painter.text(
                egui::pos2(info_left, rect.top() + 76.0),
                Align2::LEFT_CENTER,
                cx_truncate(painter, &note, &note_font, info_w),
                note_font,
                Color32::from_rgb(248, 150, 150),
            );
        }
        let btn = Rect::from_min_size(
            egui::pos2(info_left, rect.bottom() - 38.0),
            Vec2::new(info_w, 28.0),
        );
        let hit_id = egui::Id::new(("market-card-btn", cape.id));
        let hit = ui.interact(
            btn,
            hit_id,
            if short && !owned && !equipped {
                Sense::hover()
            } else {
                Sense::click()
            },
        );
        if hit.hovered() && (!short || owned || equipped) {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        let hov = ui.ctx().animate_bool_with_time(
            hit.id.with("card-hover"),
            hit.hovered() && (!short || owned || equipped),
            0.14,
        );
        let label = if equipped {
            "Equipped · Remove".to_string()
        } else if owned {
            "Equip cape".to_string()
        } else if cape.price == 0 {
            "Get · Free".to_string()
        } else {
            format!("Buy · {} coins", cape.price)
        };
        if equipped {
            painter.rect_filled(
                btn,
                Rounding::same(9.0),
                cx_mix(
                    Color32::from_rgba_unmultiplied(255, 255, 255, 10),
                    Color32::from_rgba_unmultiplied(255, 255, 255, 28),
                    hov,
                ),
            );
            painter.rect_stroke(btn, Rounding::same(9.0), Stroke::new(1.0, BORDER));
        } else if !short {
            painter.rect_filled(btn, Rounding::same(9.0), cx_mix(v_deep(), v_main(), hov));
            painter.rect_stroke(
                btn,
                Rounding::same(9.0),
                Stroke::new(1.0, alpha(v_light(), 120)),
            );
        } else {
            painter.rect_filled(
                btn,
                Rounding::same(9.0),
                cx_mix(
                    Color32::from_rgba_unmultiplied(22, 66, 114, 225),
                    Color32::from_rgba_unmultiplied(30, 30, 37, 240),
                    hov,
                ),
            );
            painter.rect_stroke(btn, Rounding::same(9.0), Stroke::new(1.0, BORDER));
        }
        let bf = display_font(10.2);
        let ink = if short && !owned && !equipped {
            alpha(MUTED, 150)
        } else {
            Color32::WHITE
        };
        painter.text(
            btn.center(),
            Align2::CENTER_CENTER,
            cx_truncate(painter, &label, &bf, btn.width() - 8.0),
            bf,
            ink,
        );
        if hit.clicked() {
            if equipped {
                acts.push(MarketAct::Unequip(cape.id));
            } else if owned {
                acts.push(MarketAct::Equip(cape.id));
            } else if !short {
                acts.push(MarketAct::Buy(cape.id));
            }
        }
    }

    pub(super) fn glossy_market(&mut self, ui: &mut egui::Ui) {
        let area = ui.max_rect();
        let inner_w = (area.width() - 6.0).max(820.0);
        ui.set_width(inner_w);
        let uuid = market::clean_uuid(&self.friends.my_uuid);
        let state = self.market.state.clone();
        let is_admin = state.as_ref().map(|s| s.admin).unwrap_or(false);
        let coins = state.as_ref().map(|s| s.coins).unwrap_or(0);
        let equipped = state.as_ref().and_then(|s| s.equipped);
        let owned_ids: Vec<u64> = state.as_ref().map(|s| s.owned.clone()).unwrap_or_default();
        let busy = self.market.busy;
        let outer = ui.painter().with_clip_rect(ui.clip_rect());
        let mut acts: Vec<MarketAct> = Vec::new();

        // ---------------- header with wallet + tabs ----------------
        let hdr = Rect::from_min_size(area.min, Vec2::new(inner_w, 46.0));
        cx_card(&outer, hdr, 12.0, PANEL, BORDER, 0.0);
        market_coin(&outer, egui::pos2(hdr.left() + 24.0, hdr.center().y), 9.5);
        let bal_font = display_font(14.8);
        let bal_text = match &state {
            Some(_) => coins.to_string(),
            None => "...".to_string(),
        };
        outer.text(
            egui::pos2(hdr.left() + 40.0, hdr.center().y),
            Align2::LEFT_CENTER,
            &bal_text,
            bal_font.clone(),
            Color32::from_rgb(247, 201, 72),
        );
        let bal_w = cx_text_width(&outer, &bal_text, &bal_font);
        outer.text(
            egui::pos2(hdr.left() + 46.0 + bal_w, hdr.center().y),
            Align2::LEFT_CENTER,
            "Noxil Coins",
            FontId::proportional(9.4),
            MUTED,
        );
        let mut labels_owned: Vec<String> = vec![
            "Shop".to_string(),
            "My capes".to_string(),
            "Create".to_string(),
        ];
        if is_admin {
            let pending_len = state.as_ref().map(|s| s.pending.len()).unwrap_or(0);
            labels_owned.push(if pending_len > 0 {
                format!("Revisione ({})", pending_len)
            } else {
                "Review".to_string()
            });
        }
        let labels: Vec<&str> = labels_owned.iter().map(|s| s.as_str()).collect();
        let tabs_w = if is_admin { 388.0 } else { 288.0 };
        let tabs_rect = Rect::from_min_size(
            egui::pos2(hdr.right() - 10.0 - tabs_w, hdr.center().y - 16.0),
            Vec2::new(tabs_w, 32.0),
        );
        let tab_now = self.market.tab.min(labels.len().saturating_sub(1));
        if let Some(i) = cx_segment_row(ui, &outer, tabs_rect, "market-tabs", &labels, tab_now, 9.6)
        {
            self.market.tab = i;
        }
        let tab = self.market.tab.min(labels.len().saturating_sub(1));
        let content = Rect::from_min_max(
            egui::pos2(area.left(), hdr.bottom() + 8.0),
            area.right_bottom(),
        );

        if uuid.is_empty() {
            ui.scope_builder(egui::UiBuilder::new().max_rect(content), |ui| {
                ui.set_width(content.width());
                let sp = ui.painter().with_clip_rect(ui.clip_rect());
                ui.add_space(8.0);
                let (rect, _) =
                    ui.allocate_exact_size(Vec2::new(content.width() - 8.0, 130.0), Sense::hover());
                cx_panel(&sp, rect, 14.0);
                sp.text(
                    egui::pos2(rect.center().x, rect.top() + 34.0),
                    Align2::CENTER_CENTER,
                    "Marketplace",
                    display_font(15.0),
                    Color32::WHITE,
                );
                sp.text(
                    egui::pos2(rect.center().x, rect.top() + 58.0),
                    Align2::CENTER_CENTER,
                    "Sign in with your Microsoft account to buy, sell and create capes with Noxil Coins.",
                    FontId::proportional(10.2),
                    MUTED,
                );
                let btn = Rect::from_center_size(
                    egui::pos2(rect.center().x, rect.top() + 94.0),
                    Vec2::new(150.0, 32.0),
                );
                if market_button(ui, &sp, btn, "market-goto-settings", "Open Settings", true, false, true)
                {
                    self.go(Page::Settings);
                }
            });
            return;
        }

        // Reserve the header strip so the tab content starts below it.
        ui.allocate_exact_size(Vec2::new(inner_w, 54.0), Sense::hover());

        match tab {
            0 => {
                // ---------------- SHOP ----------------
                let area_h = content.height().max(120.0);
                egui::ScrollArea::vertical()
                    .id_salt("market-shop-scroll")
                    .max_height(area_h)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let full_w = ui.available_width().max(820.0);
                        ui.set_width(full_w);
                        ui.spacing_mut().item_spacing = Vec2::new(10.0, 10.0);
                        let sp = ui.painter().with_clip_rect(ui.clip_rect());
                        let listings: Vec<market::Listing> = state
                            .as_ref()
                            .map(|s| {
                                s.listings
                                    .iter()
                                    .filter(|l| !is_store_listing(l))
                                    .cloned()
                                    .collect()
                            })
                            .unwrap_or_default();
                        if listings.is_empty() {
                            if state.is_none() {
                                market_empty_card(
                                    ui,
                                    &sp,
                                    full_w,
                                    "Connecting to the Marketplace...",
                                    "Loading community capes and your Noxil Coins.",
                                );
                            } else {
                                market_empty_card(
                                    ui,
                                    &sp,
                                    full_w,
                                    "The shop is empty for now",
                                    "Open Create, design a cape and send it for review: once approved it will appear here.",
                                );
                            }
                        } else {
                            let cols = 3usize;
                            let gap = 10.0;
                            let card_w =
                                ((full_w - gap * (cols as f32 - 1.0)) / cols as f32).floor();
                            let card_h = 146.0;
                            for chunk in listings.chunks(cols) {
                                let (row_rect, _) = ui.allocate_exact_size(
                                    Vec2::new(full_w, card_h),
                                    Sense::hover(),
                                );
                                for (i, cape) in chunk.iter().enumerate() {
                                    let card = Rect::from_min_size(
                                        egui::pos2(
                                            row_rect.left() + i as f32 * (card_w + gap),
                                            row_rect.top(),
                                        ),
                                        Vec2::new(card_w, card_h),
                                    );
                                    let is_owned = owned_ids.contains(&cape.id)
                                        || market::clean_uuid(&cape.author_uuid) == uuid;
                                    let is_equipped = self.slot_equipped(cape);
                                    self.market_card(
                                        ui,
                                        &sp,
                                        card,
                                        cape,
                                        is_owned,
                                        is_equipped,
                                        coins,
                                        &uuid,
                                        is_admin,
                                        &mut acts,
                                    );
                                }
                            }
                        }
                    });
            }
            1 => {
                // ---------------- MY CAPES ----------------
                let area_h = content.height().max(120.0);
                egui::ScrollArea::vertical()
                    .id_salt("market-mine-scroll")
                    .max_height(area_h)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let full_w = ui.available_width().max(820.0);
                        ui.set_width(full_w);
                        ui.spacing_mut().item_spacing = Vec2::new(10.0, 8.0);
                        let sp = ui.painter().with_clip_rect(ui.clip_rect());
                        let listings = state
                            .as_ref()
                            .map(|s| s.listings.clone())
                            .unwrap_or_default();
                        let mine: Vec<market::Listing> = listings
                            .iter()
                            .filter(|c| {
                                owned_ids.contains(&c.id)
                                    || market::clean_uuid(&c.author_uuid) == uuid
                            })
                            .cloned()
                            .collect();
                        market_heading(&sp, ui, full_w, "YOUR CAPES");
                        ui.add_space(0.0);
                        if mine.is_empty() {
                            market_empty_card(
                                ui,
                                &sp,
                                full_w,
                                "No capes yet",
                                "Buy a cape in the Shop or submit your own creation from Create.",
                            );
                        } else {
                            let cols = 3usize;
                            let gap = 10.0;
                            let card_w =
                                ((full_w - gap * (cols as f32 - 1.0)) / cols as f32).floor();
                            let card_h = 146.0;
                            for chunk in mine.chunks(cols) {
                                let (row_rect, _) = ui.allocate_exact_size(
                                    Vec2::new(full_w, card_h),
                                    Sense::hover(),
                                );
                                for (i, cape) in chunk.iter().enumerate() {
                                    let card = Rect::from_min_size(
                                        egui::pos2(
                                            row_rect.left() + i as f32 * (card_w + gap),
                                            row_rect.top(),
                                        ),
                                        Vec2::new(card_w, card_h),
                                    );
                                    let is_equipped = self.slot_equipped(cape);
                                    self.market_card(
                                        ui,
                                        &sp,
                                        card,
                                        cape,
                                        true,
                                        is_equipped,
                                        coins,
                                        &uuid,
                                        is_admin,
                                        &mut acts,
                                    );
                                }
                            }
                        }
                        ui.add_space(4.0);
                        let heading_rect = ui.allocate_exact_size(
                            Vec2::new(full_w, 18.0),
                            Sense::hover(),
                        );
                        sp.text(
                            egui::pos2(heading_rect.0.left() + 4.0, heading_rect.0.center().y),
                            Align2::LEFT_CENTER,
"MY SUBMISSIONS",
                            display_font(9.2),
                            v_light(),
                        );
                        let submissions = state
                            .as_ref()
                            .map(|s| s.submissions.clone())
                            .unwrap_or_default();
                        if submissions.is_empty() {
                            market_empty_card(
                                ui,
                                &sp,
                                full_w,
                                "No uploads yet",
                                "Design a cape in Create and press Submit for review.",
                            );
                        } else {
                            for sub in &submissions {
                                let has_reason =
                                    sub.status == "rejected" && !sub.review_reason.is_empty();
                                let row_h = if has_reason { 78.0 } else { 44.0 };
                                let (row, _) = ui.allocate_exact_size(
                                    Vec2::new(full_w, row_h),
                                    Sense::hover(),
                                );
                                cx_card(&sp, row, 10.0, PANEL, BORDER, 0.0);
                                let like = market::Listing {
                                    id: sub.id,
                                    name: sub.name.clone(),
                                    author: sub.author.clone(),
                                    author_uuid: sub.author_uuid.clone(),
                                    price: sub.price,
                                    png: sub.png.clone(),
                                };
                                let thumb = Rect::from_min_size(
                                    row.left_top() + Vec2::new(8.0, 5.0),
                                    Vec2::new(22.0, 34.0),
                                );
                                if let Some(tex) = self.market.listing_texture(ui.ctx(), &like) {
                                    let uv = Rect::from_min_max(
                                        egui::pos2(0.5, 0.0),
                                        egui::pos2(1.0, 1.0),
                                    );
                                    sp.image(tex.id(), thumb, uv, Color32::WHITE);
                                }
                                let top_y = if has_reason {
                                    row.top() + 16.0
                                } else {
                                    row.center().y
                                };
                                let name_font = display_font(11.2);
                                sp.text(
                                    egui::pos2(row.left() + 40.0, top_y),
                                    Align2::LEFT_CENTER,
                                    cx_truncate(&sp, &sub.name, &name_font, 320.0),
                                    name_font,
                                    Color32::WHITE,
                                );
                                market_coin(
                                    &sp,
                                    egui::pos2(row.left() + 386.0, top_y),
                                    6.5,
                                );
                                sp.text(
                                    egui::pos2(row.left() + 398.0, top_y),
                                    Align2::LEFT_CENTER,
                                    sub.price.to_string(),
                                    display_font(11.4),
                                    Color32::from_rgb(247, 201, 72),
                                );
                                let (status, color) = match sub.status.as_str() {
                                    "approved" => ("Approved", Color32::from_rgb(110, 231, 183)),
                                    "rejected" => ("Rejected", Color32::from_rgb(248, 150, 150)),
                                    _ => ("In review", Color32::from_rgb(250, 204, 21)),
                                };
                                sp.text(
                                    egui::pos2(row.right() - 14.0, top_y),
                                    Align2::RIGHT_CENTER,
                                    status,
                                    display_font(9.8),
                                    color,
                                );
                                if has_reason {
                                    let rfont = FontId::proportional(9.4);
                                    let maxw = full_w - 48.0;
                                    let bg = Rect::from_min_size(
                                        egui::pos2(row.left() + 40.0, row.top() + 30.0),
                                        Vec2::new(maxw, 42.0),
                                    );
                                    sp.rect_filled(
                                        bg,
                                        Rounding::same(6.0),
                                        Color32::from_rgba_unmultiplied(40, 18, 30, 170),
                                    );
                                    sp.rect_stroke(
                                        bg,
                                        Rounding::same(6.0),
                                        Stroke::new(1.0, Color32::from_rgba_unmultiplied(248, 150, 150, 90)),
                                    );
                                    for (i, line) in cx_wrap(
                                        &sp,
                                        &format!("Reason: {}", sub.review_reason),
                                        &rfont,
                                        maxw - 12.0,
                                        2,
                                    )
                                    .iter()
                                    .enumerate()
                                    {
                                        sp.text(
                                            egui::pos2(bg.left() + 6.0, bg.top() + 6.0 + i as f32 * 13.0),
                                            Align2::LEFT_TOP,
                                            line,
                                            rfont.clone(),
                                            Color32::from_rgb(248, 150, 150),
                                        );
                                    }
                                }
                            }
                        }
                        ui.add_space(4.0);
                        let note_font = FontId::proportional(9.4);
                        let (note_rect, _) = ui.allocate_exact_size(
                            Vec2::new(full_w, 30.0),
                            Sense::hover(),
                        );
                        for (i, line) in cx_wrap(
                            &sp,
"Uploads are reviewed only by TTMMario. When a cape is approved it enters the Shop and is added to your capes automatically.",
                            &note_font,
                            full_w - 8.0,
                            2,
                        )
                        .iter()
                        .enumerate()
                        {
                            sp.text(
                                egui::pos2(note_rect.left() + 4.0, note_rect.top() + 3.0 + i as f32 * 13.0),
                                Align2::LEFT_CENTER,
                                line,
                                note_font.clone(),
                                MUTED,
                            );
                        }
                    });
            }
            2 => {
                // ---------------- CREATE (cape editor) ----------------
                let area_h = content.height().max(120.0);
                egui::ScrollArea::vertical()
                    .id_salt("market-create-scroll")
                    .max_height(area_h)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let full_w = ui.max_rect().width().max(820.0);
                        ui.set_width(full_w);
                        ui.spacing_mut().item_spacing = Vec2::new(0.0, 0.0);
                        let panel_h = 344.0;
                        let (body, _) = ui.allocate_exact_size(
                            Vec2::new(full_w, panel_h),
                            Sense::hover(),
                        );
                        let sp = ui.painter().with_clip_rect(ui.clip_rect());
                        let left = Rect::from_min_size(body.min, Vec2::new(192.0, panel_h));
                        let mid = Rect::from_min_size(
                            egui::pos2(left.right() + 10.0, body.top()),
                            Vec2::new(400.0, panel_h),
                        );
                        let right = Rect::from_min_max(
                            egui::pos2(mid.right() + 10.0, body.top()),
                            body.right_bottom(),
                        );
                        cx_panel(&sp, left, 12.0);
                        cx_panel(&sp, mid, 12.0);
                        cx_panel(&sp, right, 12.0);

                        // ---- left column: tools, colors, actions ----
                        let lx = left.left() + 12.0;
                        let lw = left.width() - 24.0;
                        let label_font = display_font(8.2);
                        sp.text(
                            egui::pos2(lx, left.top() + 17.0),
                            Align2::LEFT_CENTER,
                            "TOOLS",
                            label_font.clone(),
                            v_light(),
                        );
                        let tools_rect = Rect::from_min_size(
                            egui::pos2(lx, left.top() + 24.0),
                            Vec2::new(lw, 28.0),
                        );
                        if let Some(i) = cx_segment_row(
                            ui,
                            &sp,
                            tools_rect,
                            "market-editor-tools",
                            &["Brush", "Eraser", "Picker"],
                            self.market.editor.tool.min(2),
                            8.6,
                        ) {
                            self.market.editor.tool = i;
                        }

                        sp.text(
                            egui::pos2(lx, left.top() + 66.0),
                            Align2::LEFT_CENTER,
                            "COLOR",
                            label_font.clone(),
                            v_light(),
                        );
                        let csw = Rect::from_min_size(
                            egui::pos2(lx, left.top() + 76.0),
                            Vec2::new(22.0, 22.0),
                        );
                        let col = self.market.editor.color;
                        sp.rect_filled(
                            csw,
                            Rounding::same(5.0),
                            Color32::from_rgb(col[0], col[1], col[2]),
                        );
                        sp.rect_stroke(
                            csw,
                            Rounding::same(5.0),
                            Stroke::new(1.0, alpha(Color32::WHITE, 80)),
                        );
                        sp.text(
                            egui::pos2(csw.right() + 8.0, csw.center().y),
                            Align2::LEFT_CENTER,
                            format!("#{:02x}{:02x}{:02x}", col[0], col[1], col[2]),
                            FontId::monospace(9.6),
                            INK,
                        );
                        sp.text(
                            egui::pos2(lx + lw, csw.center().y),
                            Align2::RIGHT_CENTER,
                            "alpha 255",
                            FontId::proportional(8.8),
                            DIM,
                        );
                        let sw_size = 17.0;
                        let sw_gap = 3.4;
                        for (i, rgb) in MARKET_PALETTE.iter().enumerate() {
                            let row = i / 8;
                            let col_i = i % 8;
                            let sw = Rect::from_min_size(
                                egui::pos2(
                                    lx + col_i as f32 * (sw_size + sw_gap),
                                    left.top() + 106.0 + row as f32 * (sw_size + sw_gap),
                                ),
                                Vec2::splat(sw_size),
                            );
                            let hit = ui.interact(
                                sw,
                                egui::Id::new(("market-swatch", i)),
                                Sense::click(),
                            );
                            if hit.hovered() {
                                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                            }
                            sp.rect_filled(
                                sw,
                                Rounding::same(4.0),
                                Color32::from_rgb(rgb[0], rgb[1], rgb[2]),
                            );
                            let selected = self.market.editor.color == *rgb;
                            sp.rect_stroke(
                                sw,
                                Rounding::same(4.0),
                                Stroke::new(
                                    if selected { 2.0 } else { 1.0 },
                                    if selected {
                                        Color32::WHITE
                                    } else {
                                        alpha(Color32::BLACK, 90)
                                    },
                                ),
                            );
                            if hit.clicked() {
                                self.market.editor.color = *rgb;
                                if self.market.editor.tool == 2 {
                                    self.market.editor.tool = 0;
                                }
                            }
                        }
                        sp.text(
                            egui::pos2(lx, left.top() + 162.0),
                            Align2::LEFT_CENTER,
                            "BRUSH",
                            label_font.clone(),
                            v_light(),
                        );
                        let minus = Rect::from_min_size(
                            egui::pos2(lx, left.top() + 170.0),
                            Vec2::new(28.0, 24.0),
                        );
                        if market_button(ui, &sp, minus, "brush-minus", "-", false, false, true) {
                            self.market.editor.brush =
                                self.market.editor.brush.saturating_sub(1).clamp(1, 8);
                        }
                        let plus = Rect::from_min_size(
                            egui::pos2(lx + lw - 28.0, left.top() + 170.0),
                            Vec2::new(28.0, 24.0),
                        );
                        if market_button(ui, &sp, plus, "brush-plus", "+", false, false, true) {
                            self.market.editor.brush =
                                (self.market.editor.brush + 1).clamp(1, 8);
                        }
                        sp.text(
                            egui::pos2(lx + lw * 0.5, left.top() + 182.0),
                            Align2::CENTER_CENTER,
                            format!("Size {}", self.market.editor.brush),
                            FontId::proportional(9.8),
                            INK,
                        );
                        let mirror_rect = Rect::from_min_size(
                            egui::pos2(lx, left.top() + 200.0),
                            Vec2::new(lw, 25.0),
                        );
                        if market_button(
                            ui,
                            &sp,
                            mirror_rect,
                            "mirror-toggle",
                            "Mirror H",
                            false,
                            self.market.editor.mirror,
                            true,
                        ) {
                            self.market.editor.mirror = !self.market.editor.mirror;
                        }
                        let half = (lw - 6.0) * 0.5;
                        let undo_rect = Rect::from_min_size(
                            egui::pos2(lx, left.top() + 231.0),
                            Vec2::new(half, 25.0),
                        );
                        let redo_rect = Rect::from_min_size(
                            egui::pos2(lx + half + 6.0, left.top() + 231.0),
                            Vec2::new(half, 25.0),
                        );
                        let can_undo = !self.market.editor.undo.is_empty();
                        let can_redo = !self.market.editor.redo.is_empty();
                        if market_button(ui, &sp, undo_rect, "undo", "Undo", false, false, can_undo)
                        {
                            self.market.editor.undo();
                        }
                        if market_button(ui, &sp, redo_rect, "redo", "Redo", false, false, can_redo)
                        {
                            self.market.editor.redo();
                        }
                        let clear_rect = Rect::from_min_size(
                            egui::pos2(lx, left.top() + 262.0),
                            Vec2::new(lw, 25.0),
                        );
                        if market_button(ui, &sp, clear_rect, "clear", "Clear", false, false, true)
                        {
                            self.market.editor.blank();
                        }
                        let upload_rect = Rect::from_min_size(
                            egui::pos2(lx, left.top() + 293.0),
                            Vec2::new(lw, 30.0),
                        );
                        if market_button(
                            ui,
                            &sp,
                            upload_rect,
                            "upload-png",
"Upload PNG / GIF",
                            true,
                            false,
                            true,
                        ) {
                            if let Some(path) = rfd::FileDialog::new()
                                .set_directory(downloads_dir())
                                .add_filter("Images (PNG, GIF, JPG, WebP)", &["png", "gif", "jpg", "jpeg", "webp"])
                                .pick_file()
                            {
                                match self.market.editor.load_png_file(&path) {
                                    Ok(()) => {
                                        let text = if let Some(anim) = &self.market.editor.anim {
                                            format!(
                                                "Animated GIF ({} frames): {}",
                                                anim.frames.len(),
                                                self.market.editor.uploaded_name
                                            )
                                        } else {
                                            format!(
                                                "Texture loaded: {}",
                                                self.market.editor.uploaded_name
                                            )
                                        };
                                        self.toast(Level::Ok, text);
                                    }
                                    Err(e) => self.toast(Level::Warn, e),
                                }
                            }
                        }
                        let up_font = FontId::proportional(8.4);
                        let up_label = if self.market.editor.uploaded_name.is_empty() {
                            "PNG, GIF, JPG or WebP converted automatically".to_string()
                        } else {
                            format!("Loaded: {}", self.market.editor.uploaded_name)
                        };
                        sp.text(
                            egui::pos2(lx + lw * 0.5, left.top() + 332.0),
                            Align2::CENTER_CENTER,
                            cx_truncate(&sp, &up_label, &up_font, lw),
                            up_font,
                            DIM,
                        );

                        // ---- middle column: canvas ----
                        sp.text(
                            egui::pos2(mid.left() + 14.0, mid.top() + 17.0),
                            Align2::LEFT_CENTER,
                            "CANVAS · FRONT | BACK",
                            label_font.clone(),
                            v_light(),
                        );
                        let canvas = Rect::from_min_size(
                            egui::pos2(mid.center().x - 100.0, mid.top() + 42.0),
                            Vec2::new(200.0, 220.0),
                        );
                        sp.rect_filled(
                            canvas.expand(2.0),
                            Rounding::same(8.0),
                            Color32::from_rgba_unmultiplied(8, 5, 16, 225),
                        );
                        sp.rect_stroke(
                            canvas.expand(2.0),
                            Rounding::same(8.0),
                            Stroke::new(1.0, alpha(v_light(), 70)),
                        );
                        self.market.editor.refresh_texture(ui.ctx());
                        if let Some(tex) = &self.market.editor.tex {
                            sp.image(
                                tex.id(),
                                canvas,
                                Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                                Color32::WHITE,
                            );
                        }
                        sp.line_segment(
                            [
                                egui::pos2(canvas.center().x, canvas.top()),
                                egui::pos2(canvas.center().x, canvas.bottom()),
                            ],
                            Stroke::new(1.0, alpha(Color32::WHITE, 70)),
                        );
                        sp.text(
                            egui::pos2(canvas.left() + 4.0, canvas.top() - 9.0),
                            Align2::LEFT_CENTER,
                            "FRONT",
                            display_font(8.0),
                            Color32::from_rgb(94, 234, 212),
                        );
                        sp.text(
                            egui::pos2(canvas.center().x + 4.0, canvas.top() - 9.0),
                            Align2::LEFT_CENTER,
                            "BACK",
                            display_font(8.0),
                            v_pale(),
                        );
                        let canvas_hit = ui.interact(
                            canvas,
                            egui::Id::new("market-cape-canvas"),
                            Sense::click_and_drag(),
                        );
                        if canvas_hit.hovered() {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
                        }
                        let pointer = ui.ctx().input(|i| i.pointer.interact_pos());
                        if canvas_hit.is_pointer_button_down_on() {
                            if !self.market.editor.stroke_started {
                                self.market.editor.push_undo();
                                self.market.editor.stroke_started = true;
                            }
                            if let Some(pos) = pointer {
                                let gx = ((pos.x - canvas.left()) * market::CAPE_W as f32
                                    / canvas.width())
                                    .floor()
                                    .clamp(0.0, (market::CAPE_W - 1) as f32)
                                    as i32;
                                let gy = ((pos.y - canvas.top()) * market::CAPE_H as f32
                                    / canvas.height())
                                    .floor()
                                    .clamp(0.0, (market::CAPE_H - 1) as f32)
                                    as i32;
                                self.market.editor.paint(gx, gy);
                            }
                        }
                        if ui.ctx().input(|i| i.pointer.any_released()) {
                            self.market.editor.stroke_started = false;
                        }
                        let tip_font = FontId::proportional(9.3);
                        sp.text(
                            egui::pos2(mid.left() + 14.0, canvas.bottom() + 24.0),
                            Align2::LEFT_CENTER,
                            "Left half = FRONT  ·  Right half = BACK",
                            tip_font.clone(),
                            MUTED,
                        );
                        sp.text(
                            egui::pos2(mid.left() + 14.0, canvas.bottom() + 42.0),
                            Align2::LEFT_CENTER,
                            "Draw, erase or pick a color. Upload PNG or GIF turns any image into a full cape. Animated GIFs play in game.",
                            tip_font.clone(),
                            DIM,
                        );
                        sp.text(
                            egui::pos2(mid.left() + 14.0, canvas.bottom() + 60.0),
                            Align2::LEFT_CENTER,
                            "In gioco la cape appare sulla schiena del tuo avatar per tutti i giocatori.",
                            tip_font.clone(),
                            DIM,
                        );

                        // ---- right column: previews + submit ----
                        let rx = right.left() + 12.0;
                        let rw = right.width() - 24.0;
                        let pv_w = ((rw - 8.0) * 0.5).floor();
                        let pv_h = 118.0;
                        let front_pv = Rect::from_min_size(
                            egui::pos2(rx, right.top() + 12.0),
                            Vec2::new(pv_w, pv_h),
                        );
                        let back_pv = Rect::from_min_size(
                            egui::pos2(front_pv.right() + 8.0, front_pv.top()),
                            Vec2::new(pv_w, pv_h),
                        );
                        let tex_id = self.market.editor.tex.as_ref().map(|t| t.id());
                        market_preview(
                            &sp,
                            front_pv,
                            tex_id,
                            Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(0.5, 1.0)),
                            Color32::from_rgb(45, 212, 191),
                            "FRONT",
                        );
                        market_preview(
                            &sp,
                            back_pv,
                            tex_id,
                            Rect::from_min_max(egui::pos2(0.5, 0.0), egui::pos2(1.0, 1.0)),
                            v_main(),
                            "BACK",
                        );
                        let fy = front_pv.bottom() + 18.0;
                        sp.text(
                            egui::pos2(rx, fy),
                            Align2::LEFT_CENTER,
                            "CAPE NAME",
                            label_font.clone(),
                            v_light(),
                        );
                        let name_rect = Rect::from_min_size(
                            egui::pos2(rx, fy + 8.0),
                            Vec2::new(rw, 30.0),
                        );
                        cx_input_frame(&sp, name_rect, 8.0);
                        ui.scope_builder(
                            egui::UiBuilder::new().max_rect(name_rect),
                            |ui| {
                                ui.style_mut()
                                    .text_styles
                                    .insert(egui::TextStyle::Body, FontId::proportional(10.8));
                                ui.put(
                                    name_rect,
                                    egui::TextEdit::singleline(&mut self.market.editor.name)
                                        .hint_text("Violet Storm")
                                        .char_limit(32)
                                        .frame(false)
                                        .margin(egui::Margin::symmetric(10.0, 7.0)),
                                );
                            },
                        );
                        let py = name_rect.bottom() + 14.0;
                        sp.text(
                            egui::pos2(rx, py),
                            Align2::LEFT_CENTER,
                            "PRICE · COINS",
                            label_font.clone(),
                            v_light(),
                        );
                        let price_rect = Rect::from_min_size(
                            egui::pos2(rx, py + 8.0),
                            Vec2::new(rw, 30.0),
                        );
                        cx_input_frame(&sp, price_rect, 8.0);
                        market_coin(
                            &sp,
                            egui::pos2(price_rect.right() - 16.0, price_rect.center().y),
                            6.5,
                        );
                        ui.scope_builder(
                            egui::UiBuilder::new().max_rect(price_rect),
                            |ui| {
                                ui.style_mut()
                                    .text_styles
                                    .insert(egui::TextStyle::Body, FontId::proportional(10.8));
                                let resp = ui.put(
                                    price_rect,
                                    egui::TextEdit::singleline(&mut self.market.editor.price)
                                        .hint_text("100")
                                        .char_limit(6)
                                        .frame(false)
                                        .margin(egui::Margin::symmetric(10.0, 7.0)),
                                );
                                if resp.changed() {
                                    let cleaned: String = self
                                        .market
                                        .editor
                                        .price
                                        .chars()
                                        .filter(|c| c.is_ascii_digit())
                                        .take(6)
                                        .collect();
                                    self.market.editor.price = cleaned;
                                }
                            },
                        );
                        let note_font = FontId::proportional(8.6);
                        let note_top = price_rect.bottom() + 10.0;
                        for (i, line) in cx_wrap(
                            &sp,
                            "Before sending check the FRONT and BACK preview. Only TTMMario can approve uploaded capes.",
                            &note_font,
                            rw,
                            3,
                        )
                        .iter()
                        .enumerate()
                        {
                            sp.text(
                                egui::pos2(rx, note_top + i as f32 * 12.0),
                                Align2::LEFT_CENTER,
                                line,
                                note_font.clone(),
                                DIM,
                            );
                        }
                        let submit_rect = Rect::from_min_size(
                            egui::pos2(rx, right.bottom() - 46.0),
                            Vec2::new(rw, 34.0),
                        );
                        let name_ok =
                            self.market.editor.name.trim().chars().count() >= 2;
                        let price_ok = self.market.editor.price.parse::<u32>().is_ok();
                        let can_submit = name_ok && price_ok && !busy && !uuid.is_empty();
                        let submit_label = if busy {
                            "Sending..."
                        } else {
                            "Submit for review"
                        };
                        if market_button(
                            ui,
                            &sp,
                            submit_rect,
                            "submit-cape",
                            submit_label,
                            true,
                            false,
                            can_submit,
                        ) {
                            acts.push(MarketAct::Submit);
                        }
                    });
            }
            _ => {
                // ---------------- ADMIN REVIEW ----------------
                let area_h = content.height().max(120.0);
                egui::ScrollArea::vertical()
                    .id_salt("market-admin-scroll")
                    .max_height(area_h)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let full_w = ui.available_width().max(820.0);
                        ui.set_width(full_w);
                        ui.spacing_mut().item_spacing = Vec2::new(10.0, 10.0);
                        let sp = ui.painter().with_clip_rect(ui.clip_rect());
                        let heading_rect = ui.allocate_exact_size(
                            Vec2::new(full_w, 16.0),
                            Sense::hover(),
                        );
                        sp.text(
                            egui::pos2(heading_rect.0.left() + 4.0, heading_rect.0.center().y),
                            Align2::LEFT_CENTER,
                            "Review requests · visible only to TTMMario",
                            display_font(9.2),
                            v_light(),
                        );
                        ui.add_space(2.0);
                        let pending = state
                            .as_ref()
                            .map(|s| s.pending.clone())
                            .unwrap_or_default();
                        if pending.is_empty() {
                            market_empty_card(
                                ui,
                                &sp,
                                full_w,
                                "No pending requests",
                                "When the community uploads a cape, its review request appears here only in TTMMario's launcher.",
                            );
                        } else {
                            for sub in &pending {
                                let (row, _) = ui.allocate_exact_size(
                                    Vec2::new(full_w, 112.0),
                                    Sense::hover(),
                                );
                                cx_card(&sp, row, 12.0, PANEL, BORDER, 0.0);
                                let like = market::Listing {
                                    id: sub.id,
                                    name: sub.name.clone(),
                                    author: sub.author.clone(),
                                    author_uuid: sub.author_uuid.clone(),
                                    price: sub.price,
                                    png: sub.png.clone(),
                                };
                                let prev = Rect::from_min_size(
                                    row.left_top() + Vec2::new(10.0, 10.0),
                                    Vec2::new(42.0, 92.0),
                                );
                                sp.rect_filled(
                                    prev,
                                    Rounding::same(8.0),
                                    Color32::from_rgba_unmultiplied(20, 60, 108, 224),
                                );
                                sp.rect_stroke(
                                    prev,
                                    Rounding::same(8.0),
                                    Stroke::new(1.0, alpha(v_light(), 52)),
                                );
                                if let Some(tex) = self.market.listing_texture(ui.ctx(), &like) {
                                    let uv = Rect::from_min_max(
                                        egui::pos2(0.5, 0.0),
                                        egui::pos2(1.0, 1.0),
                                    );
                                    sp.image(tex.id(), prev.shrink(3.0), uv, Color32::WHITE);
                                }
                                let tx = prev.right() + 14.0;
                                let name_font = display_font(13.0);
                                sp.text(
                                    egui::pos2(tx, row.top() + 28.0),
                                    Align2::LEFT_CENTER,
                                    cx_truncate(&sp, &sub.name, &name_font, 360.0),
                                    name_font,
                                    Color32::WHITE,
                                );
                                sp.text(
                                    egui::pos2(tx, row.top() + 48.0),
                                    Align2::LEFT_CENTER,
                                    format!("by {}", sub.author),
                                    FontId::proportional(10.0),
                                    MUTED,
                                );
                                market_coin(&sp, egui::pos2(tx + 7.0, row.top() + 72.0), 7.0);
                                sp.text(
                                    egui::pos2(tx + 20.0, row.top() + 72.0),
                                    Align2::LEFT_CENTER,
                                    format!("{} coins", sub.price),
                                    display_font(11.4),
                                    Color32::from_rgb(247, 201, 72),
                                );
                                let reject_rect = Rect::from_min_size(
                                    egui::pos2(row.right() - 10.0 - 80.0, row.center().y - 15.0),
                                    Vec2::new(80.0, 30.0),
                                );
                                let approve_rect = Rect::from_min_size(
                                    egui::pos2(reject_rect.left() - 8.0 - 92.0, row.center().y - 15.0),
                                    Vec2::new(92.0, 30.0),
                                );
                                if market_button(
                                    ui,
                                    &sp,
                                    reject_rect,
                                    &format!("reject-cape-{}", sub.id),
                                    "Reject",
                                    false,
                                    false,
                                    !busy,
                                ) {
                                    self.market.reject_dialog = Some((
                                        sub.id,
                                        sub.name.clone(),
                                        sub.author.clone(),
                                        String::new(),
                                    ));
                                }
                                if market_button(
                                    ui,
                                    &sp,
                                    approve_rect,
                                    &format!("approve-cape-{}", sub.id),
                                    "Approve",
                                    true,
                                    false,
                                    !busy,
                                ) {
                                    acts.push(MarketAct::Review(sub.id, true));
                                }
                            }
                        }
                    });
            }
        }

        for act in acts {
            match act {
                MarketAct::Buy(id) => {
                    if !self.market.busy {
                        let png = state
                            .as_ref()
                            .and_then(|s| s.listings.iter().find(|l| l.id == id))
                            .and_then(|l| market::b64_decode(&l.png));
                        self.market.busy = true;
                        market::spawn_buy(self.market.tx.clone(), uuid.clone(), id, png);
                    }
                }
                MarketAct::Equip(id) => {
                    if let Some(listing) = state
                        .as_ref()
                        .and_then(|s| s.listings.iter().find(|l| l.id == id))
                        .cloned()
                    {
                        if let Some(bytes) = market::b64_decode(&listing.png) {
                            self.equip_local(&listing, &bytes);
                            market::spawn_equip(
                                self.market.tx.clone(),
                                uuid.clone(),
                                id,
                                Some(bytes),
                            );
                        }
                    }
                }
                MarketAct::Unequip(id) => {
                    self.unequip_local(id);
                    market::spawn_equip(
                        self.market.tx.clone(),
                        uuid.clone(),
                        0,
                        None,
                    );
                }
                MarketAct::Delete(id) => {
                    if !self.market.busy {
                        self.market.busy = true;
                        market::spawn_delete(self.market.tx.clone(), uuid.clone(), id);
                    }
                }
                MarketAct::Review(id, approve) => {
                    if !self.market.busy {
                        self.market.busy = true;
                        market::spawn_review(
                            self.market.tx.clone(),
                            uuid.clone(),
                            id,
                            approve,
                            String::new(),
                        );
                    }
                }
                MarketAct::Submit => {
                    if !self.market.busy {
                        let name = self.market.editor.name.trim().to_string();
                        let price: u32 = self.market.editor.price.trim().parse().unwrap_or(0);
                        if name.chars().count() >= 2 {
                            if let Some(b64) = self.market.editor.png_base64() {
                                let username = self
                                    .session
                                    .as_ref()
                                    .map(|s| s.username.clone())
                                    .unwrap_or_else(|| self.config.username.clone());
                                self.market.busy = true;
                                market::spawn_submit(
                                    self.market.tx.clone(),
                                    uuid.clone(),
                                    username,
                                    name,
                                    price,
                                    b64,
                                );
                                self.market.editor.name.clear();
                            }
                        }
                    }
                }
                MarketAct::Refresh => {
                    self.market.refresh(&uuid, self.time);
                }
            }
        }

        // ---------------- reject reason dialog ----------------
        if let Some((id, name, author, old_text)) = self.market.reject_dialog.clone() {
            let screen = ui.ctx().screen_rect();
            let modal_w = 430.0;
            let modal_h = 214.0;
            let mut text = old_text;
            let mut confirm = false;
            let mut cancel = false;
            egui::Area::new(egui::Id::new("market-reject-reason"))
                .order(egui::Order::Foreground)
                .fixed_pos(egui::pos2(
                    screen.center().x - modal_w * 0.5,
                    (screen.center().y - modal_h * 0.5).max(20.0),
                ))
                .show(ui.ctx(), |ui| {
                    egui::Frame::none()
                        .fill(Color32::from_rgba_unmultiplied(18, 56, 100, 245))
                        .rounding(Rounding::same(16.0))
                        .stroke(Stroke::new(1.0, alpha(v_light(), 78)))
                        .inner_margin(egui::Margin::same(16.0))
                        .show(ui, |ui| {
                            ui.set_width(modal_w - 32.0);
                            ui.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);
                            ui.label(
                                RichText::new("REJECT CAPE")
                                    .size(9.0)
                                    .strong()
                                    .color(v_light()),
                            );
                            ui.label(
                                RichText::new(format!("Reason for rejecting \"{}\"", name))
                                    .size(15.0)
                                    .strong()
                                    .color(Color32::WHITE),
                            );
                            ui.label(
                                RichText::new(format!("The reason is sent to {}", author))
                                    .size(9.4)
                                    .color(MUTED),
                            );
                            let edit_rect = Rect::from_min_size(
                                ui.cursor().min,
                                Vec2::new(modal_w - 32.0, 68.0),
                            );
                            let ep = ui.painter().clone();
                            cx_input_frame(&ep, edit_rect, 8.0);
                            ui.scope_builder(
                                egui::UiBuilder::new().max_rect(edit_rect),
                                |ui| {
                                    ui.style_mut()
                                        .text_styles
                                        .insert(egui::TextStyle::Body, FontId::proportional(10.4));
                                    ui.put(
                                        edit_rect.shrink(1.5),
                                        egui::TextEdit::multiline(&mut text)
                                            .hint_text("Write the reason here...")
                                            .desired_rows(3)
                                            .char_limit(300)
                                            .frame(false)
                                            .margin(egui::Margin::symmetric(9.0, 7.0))
                                            .desired_width(f32::INFINITY),
                                    );
                                },
                            );
                            ui.add_space(68.0);
                            let (row, _) = ui.allocate_exact_size(
                                Vec2::new(modal_w - 32.0, 30.0),
                                Sense::hover(),
                            );
                            let cancel_rect = Rect::from_min_size(
                                egui::pos2(row.right() - 80.0, row.top()),
                                Vec2::new(80.0, 30.0),
                            );
                            let confirm_rect = Rect::from_min_size(
                                egui::pos2(cancel_rect.left() - 8.0 - 132.0, row.top()),
                                Vec2::new(132.0, 30.0),
                            );
                            let bp = ui.painter().clone();
                            if market_button(
                                ui,
                                &bp,
                                cancel_rect,
                                "reject-reason-cancel",
                                "Cancel", false, false, true,
                            ) {
                                cancel = true;
                            }
                            if market_button(
                                ui,
                                &bp,
                                confirm_rect,
                                "reject-reason-confirm",
                                "Reject cape",
                                true,
                                false,
                                !text.trim().is_empty() && !busy,
                            ) {
                                confirm = true;
                            }
                        });
                });
            if cancel {
                self.market.reject_dialog = None;
            } else if confirm {
                let reason = text.trim().to_string();
                self.market.reject_dialog = None;
                if !self.market.busy && !reason.is_empty() {
                    self.market.busy = true;
                    market::spawn_review(
                        self.market.tx.clone(),
                        uuid.clone(),
                        id,
                        false,
                        reason,
                    );
                }
            } else {
                self.market.reject_dialog = Some((id, name, author, text));
            }
        }
    }
}


/// Finds the Noxil Client Bedrock DLL: the ready copy in Scaricati first, then
/// the build output in the project.
fn noxil_bedrock_dll_path() -> Option<PathBuf> {
    let home = home_dir();
    let candidates = [
        home.join("Scaricati/NoxilClient-Bedrock/NoxilClient.dll"),
        home.join("Documenti/noxil-bedrock-client/dist/NoxilClient.dll"),
        home.join("Documenti/noxil-bedrock-client/target/x86_64-pc-windows-gnu/release/NoxilClient.dll"),
    ];
    candidates.into_iter().find(|p| p.is_file())
}

/// True when Minecraft.Windows.exe is already running under Wine/Proton.
fn bedrock_game_running() -> bool {
    std::process::Command::new("pgrep")
        .args(["-f", "Minecraft.Windows.exe"])
        .output()
        .map(|out| out.status.success() && !out.stdout.is_empty())
        .unwrap_or(false)
}

/// Downloads the latest BedrockOnLinux AppImage into ~/Scaricati and returns its path.
fn install_bedrock_on_linux() -> Result<PathBuf, String> {
    let api = "https://api.github.com/repos/Wyze3306/BedrockOnLinux/releases/latest";
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(std::time::Duration::from_secs(30))
        .build();
    let release: serde_json::Value = agent
        .get(api)
        .set("User-Agent", "NoxilClientLauncher")
        .call()
        .map_err(|e| format!("release lookup: {}", e))?
        .into_json()
        .map_err(|e| format!("release json: {}", e))?;
    let assets = release
        .get("assets")
        .and_then(|a| a.as_array())
        .cloned()
        .unwrap_or_default();
    let (name, url) = assets
        .iter()
        .filter_map(|asset| {
            let name = asset.get("name")?.as_str()?.to_string();
            let url = asset.get("browser_download_url")?.as_str()?.to_string();
            Some((name, url))
        })
        .find(|(name, _)| name.ends_with("-x86_64.AppImage") && !name.contains("SHA"))
        .ok_or_else(|| "no AppImage asset in the BedrockOnLinux release".to_string())?;
    let dir = home_dir().join("Scaricati");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let final_path = dir.join(&name);
    let part_path = dir.join(format!("{}.part", name));
    if let Ok(meta) = std::fs::metadata(&final_path) {
        if meta.len() > 50_000_000 {
            return Ok(final_path);
        }
    }
    log_bedrock_install(&format!("downloading {} from {}", name, url));
    let mut resp = agent
        .get(&url)
        .set("User-Agent", "NoxilClientLauncher")
        .call()
        .map_err(|e| format!("download: {}", e))?;
    let mut file = std::fs::File::create(&part_path).map_err(|e| e.to_string())?;
    std::io::copy(&mut resp.into_reader(), &mut file).map_err(|e| format!("write: {}", e))?;
    drop(file);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&part_path, std::fs::Permissions::from_mode(0o755));
    }
    std::fs::rename(&part_path, &final_path).map_err(|e| e.to_string())?;
    log_bedrock_install(&format!("installed {}", final_path.display()));
    Ok(final_path)
}

fn log_bedrock_install(msg: &str) {
    let dir = home_dir().join(".local/share/noxil-launcher");
    let _ = std::fs::create_dir_all(&dir);
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join("bedrock-install.log"))
    {
        use std::io::Write;
        let _ = writeln!(f, "{}", msg);
    }
}

/// Writes BedrockOnLinux auto-inject settings for our DLL and turns FPS Boost
/// on in the client config, keeping every other user setting untouched.
fn prepare_noxil_bedrock(dll: &std::path::Path) -> Result<(), String> {
    let bol_dir = home_dir().join(".local/share/bedrock-on-linux");
    let settings_path = bol_dir.join("settings.json");
    let mut settings: serde_json::Value = std::fs::read_to_string(&settings_path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_else(|| serde_json::json!({}));
    settings["injector_auto_enable"] = serde_json::json!(true);
    settings["injector_dll_type"] = serde_json::json!("file");
    settings["injector_dll_path"] = serde_json::json!(dll.to_string_lossy());
    if settings.get("injector_delay").and_then(|v| v.as_f64()).is_none() {
        settings["injector_delay"] = serde_json::json!(5);
    }
    let text = serde_json::to_string_pretty(&settings).map_err(|e| e.to_string())?;
    std::fs::write(&settings_path, text).map_err(|e| e.to_string())?;

    let cfg_dir = bol_dir.join(
        "compatdata/pfx/drive_c/users/steamuser/AppData/Roaming/Minecraft Bedrock/mods/NoxilClient",
    );
    std::fs::create_dir_all(&cfg_dir).map_err(|e| e.to_string())?;
    let cfg_path = cfg_dir.join("config.json");
    let mut cfg: serde_json::Value = std::fs::read_to_string(&cfg_path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_else(|| serde_json::json!({}));
    cfg["fps_boost"] = serde_json::json!(true);
    cfg["boost_priority"] = serde_json::json!(true);
    cfg["boost_timer"] = serde_json::json!(true);
    let text = serde_json::to_string_pretty(&cfg).map_err(|e| e.to_string())?;
    std::fs::write(&cfg_path, text).map_err(|e| e.to_string())?;
    Ok(())
}
