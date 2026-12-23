//! Cinematic full-bleed interface: floating glass header, branded Home,
//! Versions, Friends, Modrinth, Settings and the instance picker.
//!
//! Everything here paints with egui primitives so the look stays consistent
//! with the reference: deep violet glass, uniform 1px borders, smooth 150 ms
//! transitions, a cursor spotlight with a fading trail and animated cards.

use super::*;

#[path = "clean_shell.rs"]
mod clean_shell;

fn v_deep() -> Color32 { theme_violet() }
fn v_main() -> Color32 { theme_violet() }
fn v_light() -> Color32 { theme_violet_light() }
fn v_pale() -> Color32 { cx_mix(theme_violet_light(), Color32::WHITE, 0.55) }
const INK: Color32 = Color32::from_rgb(255, 243, 246);
const MUTED: Color32 = Color32::from_rgb(222, 180, 190);
const DIM: Color32 = Color32::from_rgb(172, 128, 140);
const BORDER: Color32 = Color32::from_rgba_premultiplied(24, 24, 24, 24);
const GLASS: Color32 = Color32::from_rgba_premultiplied(62, 24, 36, 232);
const GLASS_HOVER: Color32 = Color32::from_rgba_premultiplied(90, 36, 54, 242);
const PANEL: Color32 = Color32::from_rgba_premultiplied(46, 17, 27, 232);
const CX_RAIL_W: f32 = 64.0;

/// Near-black shell ink for the modern dark surface.
const SHELL_BG: Color32 = Color32::from_rgb(30, 10, 17);
const SHELL_RAIL: Color32 = Color32::from_rgb(36, 13, 21);
const CARD_BG: Color32 = Color32::from_rgba_premultiplied(54, 21, 32, 228);
const CARD_LINE: Color32 = Color32::from_rgba_premultiplied(28, 22, 22, 22);
const TXT_HI: Color32 = Color32::from_rgb(255, 244, 247);
const TXT_MID: Color32 = Color32::from_rgb(238, 204, 212);
const TXT_LOW: Color32 = Color32::from_rgb(196, 152, 164);
const PURPLE: Color32 = Color32::from_rgb(255, 108, 152);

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

/// Width of the narrow icon rail on the left, as in the reference layout.
const NX_SIDEBAR_W: f32 = 88.0;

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
        // Callers pass the ground point under the feet: the model stands on
        // `center` and rises 32 units above it.
        center + Vec2::new(p[0] * k, -(p[1] + 16.0) * k)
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
        Color32::from_rgb(17, 15, 26),
    );
    rounded_gradient(
        painter,
        Rect::from_min_size(rect.min, Vec2::new(rect.width(), rect.height() * 0.36)),
        radius,
        Color32::from_rgba_unmultiplied(255, 255, 255, 10),
        Color32::from_rgba_unmultiplied(255, 255, 255, 0),
        false,
    );
    painter.rect_stroke(
        rect,
        Rounding::same(radius),
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 24)),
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
        Color32::from_rgba_unmultiplied(12, 10, 21, 225),
    );
    painter.rect_stroke(
        rect,
        Rounding::same(radius),
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 30)),
    );
    painter.line_segment(
        [
            egui::pos2(rect.left() + radius, rect.top() + 0.75),
            egui::pos2(rect.right() - radius, rect.top() + 0.75),
        ],
        Stroke::new(1.0, alpha(Color32::WHITE, 16)),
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
        Color32::from_rgba_unmultiplied(12, 10, 20, 185),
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

// ----------------------------------------------- modern dark shell kit --

fn inter(size: f32) -> FontId {
    FontId::new(size, egui::FontFamily::Name("inter".into()))
}
fn inter_med(size: f32) -> FontId {
    FontId::new(size, egui::FontFamily::Name("inter-medium".into()))
}
fn inter_semi(size: f32) -> FontId {
    FontId::new(size, egui::FontFamily::Name("inter-semi".into()))
}
fn inter_bold(size: f32) -> FontId {
    FontId::new(size, egui::FontFamily::Name("inter-bold".into()))
}

/// One flat quad whose four corners can each carry their own colour.
fn gradient_quad(
    painter: &egui::Painter,
    rect: Rect,
    tl: Color32,
    tr: Color32,
    br: Color32,
    bl: Color32,
) {
    let mut mesh = egui::Mesh::default();
    for (pos, color) in [
        (rect.left_top(), tl),
        (rect.right_top(), tr),
        (rect.right_bottom(), br),
        (rect.left_bottom(), bl),
    ] {
        mesh.colored_vertex(pos, color);
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(egui::Shape::mesh(mesh));
}

fn h_grad(painter: &egui::Painter, rect: Rect, left: Color32, right: Color32) {
    gradient_quad(painter, rect, left, right, right, left);
}

fn v_grad(painter: &egui::Painter, rect: Rect, top: Color32, bottom: Color32) {
    gradient_quad(painter, rect, top, top, bottom, bottom);
}

/// Rounded image draw for textures referenced by id (friend heads, etc.).
fn paint_round_tex(
    painter: &egui::Painter,
    id: egui::TextureId,
    rect: Rect,
    uv: Rect,
    radius: f32,
    tint: Color32,
) {
    if radius <= 0.5 {
        painter.image(id, rect, uv, tint);
        return;
    }
    let points = rounded_perimeter(rect, radius);
    let mut mesh = egui::Mesh::with_texture(id);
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

/// Line icons drawn for the narrow icon rail and the title strip.
fn cx_rail_icon(painter: &egui::Painter, kind: usize, center: egui::Pos2, size: f32, color: Color32) {
    let stroke = Stroke::new(1.8, color);
    let p = |x: f32, y: f32| center + Vec2::new(x * size, y * size);
    match kind {
        0 => {
            // House (Home).
            painter.add(egui::Shape::line(
                vec![p(-0.98, -0.02), p(0.0, -0.92), p(0.98, -0.02)],
                stroke,
            ));
            painter.add(egui::Shape::line(
                vec![
                    p(-0.72, -0.18),
                    p(-0.72, 0.86),
                    p(0.72, 0.86),
                    p(0.72, -0.18),
                ],
                stroke,
            ));
            painter.add(egui::Shape::line(
                vec![p(-0.26, 0.86), p(-0.26, 0.24), p(0.26, 0.24), p(0.26, 0.86)],
                stroke,
            ));
        }
        1 => {
            // Isometric cube (Instances).
            painter.add(egui::Shape::closed_line(
                vec![
                    p(0.0, -0.96),
                    p(0.86, -0.48),
                    p(0.86, 0.48),
                    p(0.0, 0.96),
                    p(-0.86, 0.48),
                    p(-0.86, -0.48),
                ],
                stroke,
            ));
            painter.add(egui::Shape::line(
                vec![p(-0.86, -0.48), p(0.0, 0.02), p(0.86, -0.48)],
                stroke,
            ));
            painter.line_segment([p(0.0, 0.02), p(0.0, 0.96)], stroke);
        }
        2 => {
            // Shopping bag (Store).
            let body = Rect::from_min_max(p(-0.82, -0.26), p(0.82, 0.9));
            painter.rect_stroke(body, Rounding::same(size * 0.24), stroke);
            let mut handle = Vec::new();
            for i in 0..=14 {
                let a = std::f32::consts::PI * i as f32 / 14.0;
                handle.push(p(a.cos() * 0.42, -0.26 - a.sin() * 0.44));
            }
            painter.add(egui::Shape::line(handle, stroke));
        }
        3 => {
            // Storefront (Marketplace).
            painter.add(egui::Shape::line(
                vec![
                    p(-0.96, -0.24),
                    p(-0.70, -0.86),
                    p(0.70, -0.86),
                    p(0.96, -0.24),
                ],
                stroke,
            ));
            painter.line_segment([p(-0.96, -0.24), p(0.96, -0.24)], stroke);
            painter.add(egui::Shape::line(
                vec![p(-0.72, -0.24), p(-0.72, 0.88), p(0.72, 0.88), p(0.72, -0.24)],
                stroke,
            ));
            painter.add(egui::Shape::line(
                vec![p(-0.24, 0.88), p(-0.24, 0.2), p(0.24, 0.2), p(0.24, 0.88)],
                stroke,
            ));
        }
        4 => {
            // Four tiles (Mods).
            for (dx, dy) in [(-0.44, -0.44), (0.44, -0.44), (-0.44, 0.44), (0.44, 0.44)] {
                let c = center + Vec2::new(dx * size, dy * size);
                painter.rect_stroke(
                    Rect::from_center_size(c, Vec2::splat(size * 0.62)),
                    Rounding::same(size * 0.2),
                    stroke,
                );
            }
        }
        5 => {
            // Cog (Settings).
            painter.circle_stroke(center, size * 0.52, stroke);
            painter.circle_filled(center, size * 0.15, color);
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::TAU / 8.0 + 0.39;
                let dir = Vec2::new(a.cos(), a.sin());
                painter.line_segment(
                    [center + dir * (size * 0.62), center + dir * (size * 1.0)],
                    Stroke::new((size * 0.28).max(2.0), color),
                );
            }
        }
        _ => {}
    }
}

/// User-plus glyph for the title strip.
fn cx_person_plus(painter: &egui::Painter, center: egui::Pos2, size: f32, color: Color32) {
    let stroke = Stroke::new(1.7, color);
    let c = center + Vec2::new(-0.18 * size, 0.0);
    painter.circle_stroke(c + Vec2::new(0.0, -0.42 * size), 0.34 * size, stroke);
    let mut pts = Vec::new();
    for i in 0..=18 {
        let a = std::f32::consts::PI * i as f32 / 18.0;
        pts.push(c + Vec2::new(-a.cos() * 0.80 * size, 0.88 * size - a.sin() * 0.72 * size));
    }
    painter.add(egui::Shape::line(pts, stroke));
    let plus = center + Vec2::new(0.66 * size, -0.40 * size);
    let s = 0.32 * size;
    painter.line_segment(
        [plus - Vec2::new(s, 0.0), plus + Vec2::new(s, 0.0)],
        Stroke::new(1.9, color),
    );
    painter.line_segment(
        [plus - Vec2::new(0.0, s), plus + Vec2::new(0.0, s)],
        Stroke::new(1.9, color),
    );
}

/// Little megaphone for the Home announcement pill.
fn cx_megaphone(painter: &egui::Painter, center: egui::Pos2, size: f32, color: Color32) {
    let p = |x: f32, y: f32| center + Vec2::new(x * size, y * size);
    painter.add(egui::Shape::convex_polygon(
        vec![p(-0.92, -0.16), p(0.24, -0.78), p(0.24, 0.50), p(-0.92, 0.12)],
        color,
        Stroke::NONE,
    ));
    painter.add(egui::Shape::line(
        vec![p(-0.46, 0.12), p(-0.64, 0.74), p(-0.36, 0.82), p(-0.2, 0.26)],
        Stroke::new((size * 0.2).max(1.6), color),
    ));
    let wave = Stroke::new((size * 0.16).max(1.4), color);
    painter.line_segment([p(0.50, -0.44), p(0.86, -0.66)], wave);
    painter.line_segment([p(0.50, 0.02), p(0.92, 0.02)], wave);
}

/// Feathered wings painted behind a character. `k` scales the whole pair:
/// the wings span roughly 190*k pixels from tip to tip.
fn paint_hero_wings(painter: &egui::Painter, root: egui::Pos2, k: f32, style: &str, time: f32) {
    let pal: [(u8, u8, u8); 3] = if style.contains("angel") {
        [(154, 172, 206), (240, 246, 255), (255, 228, 164)]
    } else if style.contains("demon") {
        [(14, 6, 26), (107, 43, 192), (224, 160, 255)]
    } else {
        [(6, 20, 46), (22, 114, 216), (184, 240, 255)]
    };
    let arm = |side: f32, t: f32| -> egui::Pos2 {
        let p0 = egui::pos2(side * 4.0 * k, 0.0);
        let p1 = egui::pos2(side * 38.0 * k, -30.0 * k);
        let p2 = egui::pos2(side * 68.0 * k, -42.0 * k);
        let u = 1.0 - t;
        egui::pos2(
            root.x + u * u * p0.x + 2.0 * u * t * p1.x + t * t * p2.x,
            root.y + u * u * p0.y + 2.0 * u * t * p1.y + t * t * p2.y,
        )
    };
    // layer, count, t0, t1, length scale, start angle, end angle, half width
    let layers: [(usize, usize, f32, f32, f32, f32, f32, f32); 3] = [
        (0, 9, 0.10, 1.0, 1.08, -80.0, -2.0, 4.0),
        (1, 10, 0.04, 1.0, 1.0, -74.0, 8.0, 4.3),
        (2, 8, 0.02, 0.82, 0.46, -66.0, 2.0, 3.4),
    ];
    for side in [-1.0f32, 1.0] {
        let shade = if side < 0.0 { 0.88 } else { 1.0 };
        let tint = |c: Color32| -> Color32 {
            Color32::from_rgb(
                (c.r() as f32 * shade) as u8,
                (c.g() as f32 * shade) as u8,
                (c.b() as f32 * shade) as u8,
            )
        };
        for (layer, count, t0, t1, len_scale, deg0, deg1, width) in layers {
            for i in 0..count {
                let f = i as f32 / (count - 1).max(1) as f32;
                let tt = t0 + (t1 - t0) * f;
                let base = arm(side, tt);
                let flutter = (time * 1.5 + tt * 3.2 + layer as f32 * 0.9 + side * 0.6).sin();
                let deg = deg0 + (deg1 - deg0) * f + flutter * 2.4;
                let a = deg.to_radians();
                let dir = Vec2::new(side * a.cos(), -a.sin());
                let len = k
                    * len_scale
                    * (24.0 + 34.0 * (tt * std::f32::consts::PI * 0.85 + 0.08).sin());
                let perp = Vec2::new(-dir.y, dir.x);
                let w0 = width * k * 0.55;
                let wm = width * k * 0.98;
                let wo = width * k * 0.62;
                let mid = base + dir * (len * 0.46) + perp * (len * 0.04);
                let out = base + dir * (len * 0.82);
                let tip = base + dir * len;
                let pts = vec![
                    base + perp * w0,
                    mid + perp * wm,
                    out + perp * wo,
                    tip,
                    out - perp * wo,
                    mid - perp * wm,
                    base - perp * w0,
                ];
                let fill_rgb = match layer {
                    0 => preview_mix(pal[0], pal[1], 0.24 + 0.36 * f),
                    1 => preview_mix(pal[1], pal[2], 0.08 + 0.46 * f),
                    _ => preview_mix(pal[1], pal[2], 0.36 + 0.42 * f),
                };
                let edge_rgb = if layer == 2 {
                    preview_mix(pal[2], (255, 255, 255), 0.28)
                } else {
                    preview_mix(pal[0], (18, 16, 30), 0.22)
                };
                let edge_alpha = if layer == 2 { 200 } else { 150 };
                painter.add(egui::Shape::convex_polygon(
                    pts,
                    tint(Color32::from_rgb(fill_rgb.r(), fill_rgb.g(), fill_rgb.b())),
                    Stroke::new(
                        (0.75 * k).clamp(0.5, 1.6),
                        tint(alpha(
                            Color32::from_rgb(edge_rgb.r(), edge_rgb.g(), edge_rgb.b()),
                            edge_alpha,
                        )),
                    ),
                ));
                // quill highlight down the middle of the bigger feathers
                if layer != 0 {
                    let h0 = base + dir * (len * 0.16) + perp * (k * 0.6);
                    let h1 = base + dir * (len * 0.80) + perp * (k * 0.4);
                    let hi = preview_mix(pal[2], (255, 255, 255), 0.45);
                    painter.line_segment(
                        [h0, h1],
                        Stroke::new(
                            (0.9 * k).clamp(0.5, 1.6),
                            tint(Color32::from_rgba_unmultiplied(
                                hi.r(),
                                hi.g(),
                                hi.b(),
                                if layer == 2 { 110 } else { 72 },
                            )),
                        ),
                    );
                }
            }
            // leading edge of the wing arm after the flight feathers
            if layer == 1 {
                let mut pts = Vec::with_capacity(14);
                for i in 0..=12 {
                    let p = arm(side, i as f32 / 12.0);
                    pts.push(p + Vec2::new(0.0, -2.0 * k));
                }
                let hi = preview_mix(pal[2], (255, 255, 255), 0.35);
                painter.add(egui::Shape::line(
                    pts,
                    Stroke::new(
                        (1.7 * k).clamp(0.8, 2.6),
                        tint(Color32::from_rgba_unmultiplied(hi.r(), hi.g(), hi.b(), 170)),
                    ),
                ));
            }
        }
    }
}

/// Tiny pixel creature for the SpikePvP row on Home.
fn paint_server_badge(painter: &egui::Painter, rect: Rect, kind: usize) {
    match kind {
        0 => {
            rounded_gradient(
                painter,
                rect,
                10.0,
                Color32::from_rgb(64, 148, 255),
                Color32::from_rgb(28, 84, 224),
                false,
            );
            let rows = [
                "R......R",
                ".R.WW.R.",
                "..WWWW..",
                ".WWBWBW.",
                "WWWWWWWW",
                ".WRWWRW.",
                "..WWWW..",
                "...RR...",
            ];
            let cell = rect.width() / 10.0;
            let ox = rect.left() + cell;
            let oy = rect.top() + cell;
            for (y, row) in rows.iter().enumerate() {
                for (x, ch) in row.chars().enumerate() {
                    let col = match ch {
                        'R' => Color32::from_rgb(236, 64, 74),
                        'W' => Color32::from_rgb(248, 250, 255),
                        'B' => Color32::from_rgb(18, 34, 96),
                        _ => continue,
                    };
                    painter.rect_filled(
                        Rect::from_min_size(
                            egui::pos2(ox + x as f32 * cell, oy + y as f32 * cell),
                            Vec2::splat(cell + 0.4),
                        ),
                        0.0,
                        col,
                    );
                }
            }
        }
        _ => {
            rounded_gradient(
                painter,
                rect,
                10.0,
                Color32::from_rgb(96, 24, 34),
                Color32::from_rgb(44, 12, 20),
                false,
            );
            let c = rect.center();
            let r = rect.width() * 0.27;
            let red = Color32::from_rgb(240, 72, 84);
            painter.circle_stroke(c, r, Stroke::new(2.4, red));
            let d = r * 0.72;
            painter.line_segment(
                [egui::pos2(c.x + d, c.y - d), egui::pos2(c.x - d, c.y + d)],
                Stroke::new(2.4, red),
            );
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
        let ctx = ui.ctx().clone();
        self.ensure_home_art(&ctx);
        let painter = ui.painter().with_clip_rect(rect);
        let side = Rect::from_min_max(
            rect.left_top(),
            egui::pos2(rect.left() + NX_SIDEBAR_W, rect.bottom()),
        );
        painter.rect_filled(side, Rounding::ZERO, SHELL_RAIL);
        v_grad(
            &painter,
            Rect::from_min_max(
                side.left_top(),
                egui::pos2(side.right(), side.top() + 220.0),
            ),
            Color32::from_rgba_unmultiplied(46, 34, 82, 30),
            Color32::from_rgba_unmultiplied(46, 34, 82, 0),
        );
        painter.line_segment(
            [side.right_top(), side.right_bottom()],
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 12)),
        );
        let ready = self.time > 0.8;

        // Blue rounded logo tile: goes back Home.
        let logo = Rect::from_min_size(
            egui::pos2(side.left() + 17.0, side.top() + 18.0),
            Vec2::splat(54.0),
        );
        let logo_hit = ui
            .interact(logo, egui::Id::new("rail-logo"), Sense::click())
            .on_hover_text("Noxil Client · Home");
        if logo_hit.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if logo_hit.clicked() && ready {
            self.go(Page::Home);
        }
        let logo_hover = ui.ctx().animate_bool_with_time(
            egui::Id::new("rail-logo-hover"),
            logo_hit.hovered(),
            0.15,
        );
        radial_glow(
            &painter,
            logo.center() + Vec2::new(0.0, 5.0),
            56.0,
            Color32::from_rgb(36, 120, 255),
            (54.0 + 30.0 * logo_hover) as u8,
        );
        rounded_gradient(
            &painter,
            logo,
            16.0,
            cx_mix(
                Color32::from_rgb(74, 158, 255),
                Color32::from_rgb(108, 182, 255),
                logo_hover,
            ),
            Color32::from_rgb(6, 102, 248),
            false,
        );
        rounded_gradient(
            &painter,
            Rect::from_min_size(logo.min, Vec2::new(logo.width(), logo.height() * 0.5)),
            16.0,
            Color32::from_rgba_unmultiplied(255, 255, 255, 42),
            Color32::from_rgba_unmultiplied(255, 255, 255, 0),
            false,
        );
        painter.rect_stroke(
            logo,
            Rounding::same(16.0),
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 48)),
        );
        cx_noxil_mark(&painter, logo.center(), 12.5, Color32::WHITE);

        // Main navigation group: Home, Instances, Store, Marketplace, Mods.
        let group = Rect::from_min_size(
            egui::pos2(side.left() + 12.0, side.top() + 102.0),
            Vec2::new(64.0, 310.0),
        );
        painter.rect_filled(group, Rounding::same(18.0), Color32::from_rgb(16, 14, 25));
        painter.rect_stroke(
            group,
            Rounding::same(18.0),
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 9)),
        );

        let items: [(usize, Page, &str); 5] = [
            (0, Page::Home, "Home"),
            (1, Page::Instances, "Instances"),
            (2, Page::Looks, "Store"),
            (3, Page::Market, "Marketplace"),
            (4, Page::Mods, "Mods"),
        ];
        for (i, (icon, page, label)) in items.iter().enumerate() {
            let tile = Rect::from_min_size(
                egui::pos2(group.center().x - 28.0, group.top() + 4.0 + i as f32 * 61.0),
                Vec2::splat(56.0),
            );
            let active = self.page == *page;
            let hit = ui
                .interact(tile, egui::Id::new(("rail-nav", *label)), Sense::click())
                .on_hover_text(*label);
            if hit.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            let hover = ui.ctx().animate_bool_with_time(
                egui::Id::new(("rail-nav-h", *label)),
                hit.hovered(),
                0.13,
            );
            let lit = ui.ctx().animate_bool_with_time(
                egui::Id::new(("rail-nav-l", *label)),
                active,
                0.18,
            );
            if lit < 0.99 && hover > 0.01 {
                painter.rect_filled(
                    tile,
                    Rounding::same(15.0),
                    alpha(Color32::WHITE, (13.0 * hover * (1.0 - lit)) as u8),
                );
            }
            if lit > 0.01 {
                radial_glow(
                    &painter,
                    tile.center(),
                    44.0,
                    Color32::from_rgb(255, 92, 138),
                    (70.0 * lit) as u8,
                );
                rounded_gradient(
                    &painter,
                    tile,
                    15.0,
                    Color32::from_rgba_unmultiplied(74, 36, 146, (255.0 * lit) as u8),
                    Color32::from_rgba_unmultiplied(44, 16, 96, (255.0 * lit) as u8),
                    false,
                );
                painter.rect_stroke(
                    tile,
                    Rounding::same(15.0),
                    Stroke::new(
                        1.0,
                        Color32::from_rgba_unmultiplied(180, 134, 255, (74.0 * lit) as u8),
                    ),
                );
                let bar = Rect::from_min_size(
                    egui::pos2(side.left() + 9.0, tile.center().y - 14.0),
                    Vec2::new(4.0, 28.0),
                );
                rounded_gradient(
                    &painter,
                    bar,
                    2.0,
                    Color32::from_rgba_unmultiplied(184, 130, 255, (255.0 * lit) as u8),
                    Color32::from_rgba_unmultiplied(122, 58, 246, (255.0 * lit) as u8),
                    false,
                );
            }
            let ink = cx_mix(
                cx_mix(Color32::from_rgb(150, 146, 168), Color32::WHITE, hover),
                Color32::WHITE,
                lit,
            );
            cx_rail_icon(&painter, *icon, tile.center(), 9.6, ink);
            if hit.clicked() && ready {
                if *page == Page::Looks {
                    self.looks_tab = 0;
                }
                self.go(*page);
            }
        }

        // Bottom group: Settings + Discord.
        let bottom = Rect::from_min_size(
            egui::pos2(side.left() + 12.0, side.bottom() - 14.0 - 118.0),
            Vec2::new(64.0, 118.0),
        );
        painter.rect_filled(bottom, Rounding::same(18.0), Color32::from_rgb(16, 14, 25));
        painter.rect_stroke(
            bottom,
            Rounding::same(18.0),
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 9)),
        );
        for kind in 0..2usize {
            let tile = Rect::from_min_size(
                egui::pos2(bottom.center().x - 27.0, bottom.top() + 5.0 + kind as f32 * 54.0),
                Vec2::splat(54.0),
            );
            let active = kind == 0 && self.page == Page::Settings;
            let hit = ui
                .interact(
                    tile,
                    egui::Id::new(("rail-bottom", kind)),
                    Sense::click(),
                )
                .on_hover_text(if kind == 0 {
                    "Settings"
                } else {
                    "Join our Discord"
                });
            if hit.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            let hover = ui.ctx().animate_bool_with_time(
                egui::Id::new(("rail-bottom-h", kind)),
                hit.hovered(),
                0.13,
            );
            let lit = ui.ctx().animate_bool_with_time(
                egui::Id::new(("rail-bottom-l", kind)),
                active,
                0.18,
            );
            if lit < 0.99 && hover > 0.01 {
                painter.rect_filled(
                    tile,
                    Rounding::same(15.0),
                    alpha(Color32::WHITE, (13.0 * hover * (1.0 - lit)) as u8),
                );
            }
            if lit > 0.01 {
                radial_glow(
                    &painter,
                    tile.center(),
                    42.0,
                    Color32::from_rgb(255, 92, 138),
                    (66.0 * lit) as u8,
                );
                rounded_gradient(
                    &painter,
                    tile,
                    15.0,
                    Color32::from_rgba_unmultiplied(74, 36, 146, (255.0 * lit) as u8),
                    Color32::from_rgba_unmultiplied(44, 16, 96, (255.0 * lit) as u8),
                    false,
                );
                painter.rect_stroke(
                    tile,
                    Rounding::same(15.0),
                    Stroke::new(
                        1.0,
                        Color32::from_rgba_unmultiplied(180, 134, 255, (74.0 * lit) as u8),
                    ),
                );
                let bar = Rect::from_min_size(
                    egui::pos2(side.left() + 9.0, tile.center().y - 14.0),
                    Vec2::new(4.0, 28.0),
                );
                rounded_gradient(
                    &painter,
                    bar,
                    2.0,
                    Color32::from_rgba_unmultiplied(184, 130, 255, (255.0 * lit) as u8),
                    Color32::from_rgba_unmultiplied(122, 58, 246, (255.0 * lit) as u8),
                    false,
                );
            }
            let ink = cx_mix(
                cx_mix(Color32::from_rgb(150, 146, 168), Color32::WHITE, hover),
                Color32::WHITE,
                lit,
            );
            if kind == 0 {
                cx_rail_icon(&painter, 5, tile.center(), 9.4, ink);
                if hit.clicked() && ready {
                    self.go(Page::Settings);
                }
            } else {
                if let Some(glyph) = &self.discord_glyph {
                    let glyph_rect = Rect::from_center_size(tile.center(), Vec2::splat(24.0));
                    painter.image(glyph.id(), glyph_rect, uv_full(), ink);
                } else {
                    draw_discord(&painter, tile.center(), 20.0, ink);
                }
                if hit.clicked() && ready {
                    open_url(DISCORD_INVITE);
                }
            }
        }
    }

    pub(super) fn cinematic_shell(&mut self, ui: &mut egui::Ui, rect: Rect) {
        if matches!(self.page, Page::Home | Page::Looks | Page::Market | Page::Settings) {
            self.cookie_shell(ui, rect);
            return;
        }
        let painter = ui.painter().with_clip_rect(rect);
        // Flat near-black workspace with the narrow icon rail on the left.
        painter.rect_filled(rect, Rounding::ZERO, SHELL_BG);
        self.noxil_sidebar(ui, rect);
        let main_left = rect.left() + NX_SIDEBAR_W;

        if self.page == Page::Home {
            let home_rect =
                Rect::from_min_max(egui::pos2(main_left, rect.top()), rect.right_bottom());
            self.cinematic_home(ui, home_rect);
            self.cinematic_bottom_nav(ui, rect);
            return;
        }
        if self.page == Page::Looks {
            // The Store is its own full-bleed dark storefront.
            let store_rect = Rect::from_min_max(
                egui::pos2(main_left, rect.top() + 46.0),
                egui::pos2(rect.right(), rect.bottom() - 10.0),
            );
            let enter = cx_ease(self.page_enter.clamp(0.0, 1.0));
            let animated = store_rect.translate(Vec2::new((1.0 - enter) * 18.0, 0.0));
            ui.scope_builder(egui::UiBuilder::new().max_rect(animated), |ui| {
                ui.set_clip_rect(store_rect);
                ui.set_width(animated.width());
                self.glossy_looks(ui);
            });
            if self.page_fade > 0.001 {
                let fade = ease(self.page_fade.clamp(0.0, 1.0));
                painter.rect_filled(rect, Rounding::ZERO, alpha(SHELL_BG, (fade * 70.0) as u8));
            }
            self.cinematic_bottom_nav(ui, rect);
            return;
        }

        let area = Rect::from_min_max(
            egui::pos2(main_left + 26.0, rect.top() + 32.0),
            egui::pos2(rect.right() - 24.0, rect.bottom() - 20.0),
        );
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
            painter.rect_filled(rect, Rounding::ZERO, alpha(SHELL_BG, (fade * 72.0) as u8));
        }
        self.cinematic_bottom_nav(ui, rect);
    }

    /// Floating pill navigation at the bottom: Home / Locker / Settings.
    pub(super) fn cinematic_bottom_nav(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let painter = ui.painter().with_clip_rect(rect);
        let items: [(Page, &str); 3] = [
            (Page::Home, "Home"),
            (Page::Looks, "Locker"),
            (Page::Settings, "Settings"),
        ];
        let pw = 104.0f32;
        let gap = 6.0f32;
        let h = 44.0f32;
        let inner_h = h - 10.0;
        let total = pw * 3.0 + gap * 2.0 + 20.0;
        let bar = Rect::from_min_size(
            egui::pos2(rect.center().x - total * 0.5, rect.bottom() - h - 20.0),
            Vec2::new(total, h),
        );
        painter.rect_filled(
            bar,
            Rounding::same(h * 0.5),
            Color32::from_rgba_unmultiplied(42, 15, 24, 234),
        );
        painter.rect_stroke(
            bar,
            Rounding::same(h * 0.5),
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 150, 178, 76)),
        );
        let mut target: Option<Page> = None;
        for (i, (page, label)) in items.iter().enumerate() {
            let r = Rect::from_min_size(
                egui::pos2(
                    bar.left() + 10.0 + i as f32 * (pw + gap),
                    bar.top() + 5.0,
                ),
                Vec2::new(pw, inner_h),
            );
            let active = self.page == *page
                || (*page == Page::Looks && (self.page == Page::Market || self.page == Page::Mods));
            let hit = ui
                .interact(r, egui::Id::new(("bottom-nav", i)), Sense::click())
                .on_hover_cursor(egui::CursorIcon::PointingHand);
            let hov = ui.ctx().animate_bool_with_time(
                egui::Id::new(("bottom-nav-h", i)),
                hit.hovered(),
                0.14,
            );
            if active {
                rounded_gradient(
                    &painter,
                    r,
                    inner_h * 0.5,
                    Color32::from_rgb(255, 132, 166),
                    Color32::from_rgb(255, 76, 130),
                    false,
                );
                painter.text(
                    r.center(),
                    Align2::CENTER_CENTER,
                    *label,
                    inter_semi(13.4),
                    Color32::WHITE,
                );
            } else {
                if hov > 0.01 {
                    painter.rect_filled(
                        r,
                        Rounding::same(inner_h * 0.5),
                        Color32::from_rgba_unmultiplied(255, 150, 178, (40.0 * hov) as u8),
                    );
                }
                painter.text(
                    r.center(),
                    Align2::CENTER_CENTER,
                    *label,
                    inter_semi(13.4),
                    cx_mix(Color32::from_rgb(232, 190, 200), Color32::WHITE, hov),
                );
            }
            if hit.clicked() {
                target = Some(*page);
            }
        }
        if let Some(page) = target {
            if self.page != page {
                self.go(page);
            }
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
            painter.rect_filled(rail, rail_round, Color32::from_rgb(9, 8, 15));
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
        // Minimal title strip: user-plus shortcut, window controls and a drag
        // zone. Navigation lives in the narrow rail.
        let full = ui.max_rect();
        let ctx = ui.ctx().clone();
        let painter = ui.painter().with_clip_rect(full);
        let bar_h = 46.0;
        let top = full.top();
        let cy = top + 23.0;
        let ready = self.time > 0.8;
        let overlay = matches!(self.page, Page::Home | Page::Looks);

        if !overlay {
            // Soft top shade so the light controls read on every page.
            v_grad(
                &painter,
                Rect::from_min_max(
                    egui::pos2(full.left() + NX_SIDEBAR_W, top),
                    egui::pos2(full.right(), top + bar_h + 10.0),
                ),
                Color32::from_rgba_unmultiplied(6, 5, 12, 210),
                Color32::from_rgba_unmultiplied(6, 5, 12, 0),
            );
        }

        let ctl_right = full.right() - 8.0;
        let btn_w = 32.0;
        let person = Rect::from_center_size(
            egui::pos2(ctl_right - btn_w * 3.0 - 30.0, cy),
            Vec2::new(36.0, 30.0),
        );
        let drag_zone = Rect::from_min_max(
            egui::pos2(full.left() + NX_SIDEBAR_W, top),
            egui::pos2(person.left() - 8.0, top + bar_h),
        );
        let drag = ui.interact(drag_zone, egui::Id::new("top-drag-zone"), Sense::click_and_drag());
        if drag.drag_started() {
            ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
        }
        if drag.double_clicked() {
            let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
        }

        // User-plus shortcut with the blue count badge.
        let pp_hit = ui
            .interact(person, egui::Id::new("top-user-plus"), Sense::click())
            .on_hover_text("Friends · pending requests");
        if pp_hit.hovered() {
            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        let pp_hover = ctx.animate_bool_with_time(
            egui::Id::new("top-user-plus-hover"),
            pp_hit.hovered(),
            0.14,
        );
        if pp_hover > 0.01 {
            painter.rect_filled(
                person.shrink2(Vec2::new(1.0, 0.0)),
                Rounding::same(9.0),
                alpha(Color32::WHITE, (22.0 * pp_hover) as u8),
            );
        }
        cx_person_plus(
            &painter,
            person.center() + Vec2::new(-2.0, 0.0),
            9.0,
            cx_mix(Color32::from_rgb(226, 222, 238), Color32::WHITE, pp_hover),
        );
        let badge = person.center() + Vec2::new(11.0, -10.0);
        painter.circle_filled(badge, 8.5, Color32::from_rgb(56, 132, 246));
        painter.circle_stroke(
            badge,
            8.5,
            Stroke::new(1.6, if overlay { SHELL_RAIL } else { SHELL_BG }),
        );
        painter.text(
            badge + Vec2::new(0.0, 0.4),
            Align2::CENTER_CENTER,
            "3",
            inter_semi(9.2),
            Color32::WHITE,
        );
        if pp_hit.clicked() && ready {
            self.go(Page::Friends);
        }

        // Minimize / maximize / close.
        for kind in 0..3usize {
            let cell = Rect::from_min_size(
                egui::pos2(ctl_right - (3 - kind) as f32 * btn_w, cy - 15.0),
                Vec2::new(btn_w, 30.0),
            );
            let hit = ui.interact(cell, egui::Id::new(("win-ctl", kind)), Sense::click());
            if hit.hovered() {
                ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            let hover_t = ctx.animate_bool_with_time(
                egui::Id::new(("win-ctl-hover", kind)),
                hit.hovered(),
                0.14,
            );
            if hover_t > 0.01 {
                let fill = if kind == 2 {
                    Color32::from_rgba_unmultiplied(224, 56, 66, (230.0 * hover_t) as u8)
                } else {
                    alpha(Color32::WHITE, (26.0 * hover_t) as u8)
                };
                painter.rect_filled(cell.shrink2(Vec2::new(1.0, 1.0)), Rounding::same(8.0), fill);
            }
            let ink = Color32::from_rgb(234, 230, 242);
            let c = cell.center();
            let stroke = Stroke::new(1.5, ink);
            match kind {
                0 => {
                    painter.line_segment(
                        [egui::pos2(c.x - 5.0, c.y), egui::pos2(c.x + 5.0, c.y)],
                        stroke,
                    );
                }
                1 => {
                    painter.rect_stroke(
                        Rect::from_center_size(c, Vec2::splat(9.5)),
                        Rounding::same(1.5),
                        stroke,
                    );
                }
                _ => {
                    let d = 4.6;
                    painter.line_segment(
                        [egui::pos2(c.x - d, c.y - d), egui::pos2(c.x + d, c.y + d)],
                        stroke,
                    );
                    painter.line_segment(
                        [egui::pos2(c.x + d, c.y - d), egui::pos2(c.x - d, c.y + d)],
                        stroke,
                    );
                }
            }
            if hit.clicked() {
                match kind {
                    0 => ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true)),
                    1 => {
                        let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                        ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
                    }
                    _ => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
                }
            }
        }
    }

    // -------------------------------------------------------------- home --

    pub(super) fn cinematic_home(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let ctx = ui.ctx().clone();
        self.ensure_home_art(&ctx);
        let painter = ui.painter().with_clip_rect(rect);
        let ready = self.time > 0.8;
        let enter = cx_ease(self.page_enter.clamp(0.0, 1.0));
        let slide = (1.0 - enter) * 14.0;
        let left = rect.left();
        let top = rect.top();
        let w = rect.width();
        let h = rect.height();
        let hero_h = (h - 88.0).max(320.0);
        let strip_y = top + hero_h;

        // Right column geometry, resolved first so the hero overlays can
        // darken exactly where the cards sit.
        let col_w = (w * 0.26).clamp(232.0, 257.0);
        let col_x = rect.right() - 24.0 - col_w;
        let friends_h = 98.0;
        let servers_h = 130.0;
        let playing_h = 68.0;
        let gap = 56.0;
        let bottom_margin = 72.0;
        let friends_top = top + hero_h - bottom_margin - friends_h;
        let friends_head = friends_top - 24.0;
        let servers_top = friends_head - gap - servers_h;
        let servers_head = servers_top - 24.0;
        let playing_top = servers_head - gap - playing_h;
        let playing_head = playing_top - 22.0;

        // ---- full-bleed hero artwork -------------------------------------
        painter.rect_filled(rect, Rounding::ZERO, Color32::from_rgb(5, 4, 11));
        if let Some(hero) = &self.home_hero {
            let uv = cover_uv_focus(hero.size(), rect, [0.5, 0.5], 1.0);
            painter.image(hero.id(), rect, uv, Color32::WHITE);
        } else {
            gradient_quad(
                &painter,
                rect,
                Color32::from_rgb(28, 12, 9),
                Color32::from_rgb(72, 30, 12),
                Color32::from_rgb(20, 10, 16),
                Color32::from_rgb(8, 5, 12),
            );
        }
        let hero_rect =
            Rect::from_min_max(egui::pos2(left, top), egui::pos2(rect.right(), strip_y));
        // Left wash keeps the big copy crisp over the artwork.
        h_grad(
            &painter,
            Rect::from_min_max(
                egui::pos2(left, top),
                egui::pos2(left + w * 0.54, strip_y),
            ),
            Color32::from_rgba_unmultiplied(4, 3, 10, 242),
            Color32::from_rgba_unmultiplied(4, 3, 10, 0),
        );
        // Right wash behind the account / servers / friends column.
        h_grad(
            &painter,
            Rect::from_min_max(
                egui::pos2(col_x - 70.0, top),
                egui::pos2(rect.right(), strip_y),
            ),
            Color32::from_rgba_unmultiplied(4, 3, 10, 0),
            Color32::from_rgba_unmultiplied(4, 3, 10, 232),
        );
        // Soft shade behind the title strip.
        v_grad(
            &painter,
            Rect::from_min_max(egui::pos2(left, top), egui::pos2(rect.right(), top + 96.0)),
            Color32::from_rgba_unmultiplied(4, 3, 10, 168),
            Color32::from_rgba_unmultiplied(4, 3, 10, 0),
        );
        // Bottom fade into the "What's new" strip.
        let fade_y = (strip_y - 190.0).max(top);
        v_grad(
            &painter,
            Rect::from_min_max(egui::pos2(left, fade_y), egui::pos2(rect.right(), strip_y)),
            Color32::from_rgba_unmultiplied(5, 4, 11, 0),
            Color32::from_rgba_unmultiplied(5, 4, 11, 252),
        );
        let _ = hero_rect;
        // Bottom strip.
        let strip = Rect::from_min_max(egui::pos2(left, strip_y), rect.right_bottom());
        painter.rect_filled(strip, Rounding::ZERO, Color32::from_rgb(5, 4, 11));
        radial_glow(
            &painter,
            egui::pos2(left + 40.0, top + h + 40.0),
            300.0,
            Color32::from_rgb(108, 60, 220),
            24,
        );
        painter.line_segment(
            [
                egui::pos2(left + 56.0, strip_y),
                egui::pos2(rect.right() - 24.0, strip_y),
            ],
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 18)),
        );

        // ---- announcement pill ------------------------------------------
        if !self.home_banner_closed {
            let banner_text = "New: pick your capes and change your skin in Cosmetics";
            let banner_font = inter_med(13.4);
            let tw = cx_text_width(&painter, banner_text, &banner_font);
            let bw = (tw + 98.0).min(w - 96.0);
            let banner = Rect::from_min_size(
                egui::pos2(left + 36.0, top + 50.0 + slide * 0.5),
                Vec2::new(bw, 38.0),
            );
            let hit = ui
                .interact(banner, egui::Id::new("home-banner"), Sense::click())
                .on_hover_cursor(egui::CursorIcon::PointingHand);
            let hover = ui.ctx().animate_bool_with_time(
                egui::Id::new("home-banner-hover"),
                hit.hovered(),
                0.14,
            );
            let close_zone = Rect::from_min_size(
                egui::pos2(banner.right() - 40.0, banner.top()),
                Vec2::new(34.0, banner.height()),
            );
            let hover_zone = hit
                .hover_pos()
                .map(|p| close_zone.contains(p))
                .unwrap_or(false);
            radial_glow(
                &painter,
                banner.center(),
                banner.width() * 0.55,
                Color32::from_rgb(120, 76, 220),
                14,
            );
            painter.rect_filled(
                banner,
                Rounding::same(19.0),
                cx_mix(
                    Color32::from_rgba_unmultiplied(18, 14, 26, 232),
                    Color32::from_rgba_unmultiplied(28, 22, 40, 240),
                    hover,
                ),
            );
            painter.rect_stroke(
                banner,
                Rounding::same(19.0),
                Stroke::new(
                    1.0,
                    cx_mix(
                        Color32::from_rgba_unmultiplied(255, 255, 255, 18),
                        Color32::from_rgba_unmultiplied(188, 152, 255, 90),
                        hover,
                    ),
                ),
            );
            cx_megaphone(
                &painter,
                egui::pos2(banner.left() + 22.0, banner.center().y),
                9.0,
                Color32::from_rgb(183, 152, 255),
            );
            painter.text(
                egui::pos2(banner.left() + 44.0, banner.center().y),
                Align2::LEFT_CENTER,
                cx_truncate(&painter, banner_text, &banner_font, close_zone.left() - banner.left() - 46.0),
                banner_font,
                Color32::from_rgb(238, 233, 247),
            );
            let xc = close_zone.center();
            let x_col = if hover_zone {
                Color32::WHITE
            } else {
                Color32::from_rgb(158, 151, 176)
            };
            if hover_zone {
                painter.circle_filled(xc, 12.0, Color32::from_rgba_unmultiplied(255, 255, 255, 22));
            }
            let xs = 4.2;
            painter.line_segment(
                [xc + Vec2::new(-xs, -xs), xc + Vec2::new(xs, xs)],
                Stroke::new(1.5, x_col),
            );
            painter.line_segment(
                [xc + Vec2::new(xs, -xs), xc + Vec2::new(-xs, xs)],
                Stroke::new(1.5, x_col),
            );
            if hit.clicked() {
                let close_click = hit
                    .interact_pointer_pos()
                    .map(|p| close_zone.contains(p))
                    .unwrap_or(false);
                if close_click {
                    self.home_banner_closed = true;
                } else {
                    self.looks_tab = 0;
                    self.go(Page::Looks);
                }
            }
        }

        // ---- left copy ---------------------------------------------------
        let inst = self.current();
        let loader = match inst.loader.as_str() {
            "ornithe" => "Ornithe",
            "vanilla" => "Vanilla",
            _ => "Fabric",
        };
        let _ = loader;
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
        let account_kind = if self
            .session
            .as_ref()
            .map(|s| !s.username.trim().is_empty())
            .unwrap_or(false)
        {
            "Microsoft account"
        } else if !self.config.username.trim().is_empty() {
            "Offline profile"
        } else {
            "Not signed in"
        };

        let copy_x = left + 56.0;
        let btn_y = top + hero_h - 162.0 + slide;
        let btn_w = 288.0;
        let btn_h = 67.0;
        let meta_y = btn_y - 46.0;
        let name_y = btn_y - 112.0;
        let greet_y = btn_y - 178.0;

        let greet = match self.greeting_hour {
            5..=11 => "Good morning",
            12..=17 => "Good afternoon",
            18..=22 => "Good evening",
            _ => "Good night",
        };
        painter.text(
            egui::pos2(copy_x, greet_y),
            Align2::LEFT_CENTER,
            greet,
            inter_med(21.5),
            Color32::from_rgb(255, 236, 240),
        );

        let name_max = 490.0_f32.min((col_x - 34.0 - copy_x).max(220.0));
        let name_full = inter_bold(68.0);
        let raw_w = cx_text_width(&painter, &display_name, &name_full);
        let name_size = if raw_w > name_max {
            (68.0 * name_max / raw_w).clamp(34.0, 68.0)
        } else {
            68.0
        };
        let name_font = inter_bold(name_size);
        painter.text(
            egui::pos2(copy_x + 1.0, name_y + 4.0),
            Align2::LEFT_CENTER,
            &display_name,
            name_font.clone(),
            Color32::from_rgba_unmultiplied(0, 0, 0, 110),
        );
        painter.text(
            egui::pos2(copy_x, name_y),
            Align2::LEFT_CENTER,
            &display_name,
            name_font,
            Color32::from_rgb(255, 246, 248),
        );

        // Meta line: "<Instance>, Minecraft <ver>, played <ago>"
        let played = if inst.last_played > 0 {
            format!("played {} ago", human_ago(inst.last_played))
        } else if inst.playtime_secs > 0 {
            format!("played {}", human_playtime(inst.playtime_secs))
        } else {
            "ready to play".to_string()
        };
        let meta_max = (col_x - 36.0 - copy_x).max(220.0);
        let meta_font = inter(15.5);
        let meta_bold = inter_semi(15.5);
        let name_fit = cx_truncate(&painter, &inst.name, &meta_bold, meta_max * 0.55);
        let inst_w = cx_text_width(&painter, &name_fit, &meta_bold);
        let rest = format!(", Minecraft {}, {}", inst.mc_version, played);
        let rest_fit = cx_truncate(&painter, &rest, &meta_font, (meta_max - inst_w).max(40.0));
        painter.text(
            egui::pos2(copy_x, meta_y),
            Align2::LEFT_CENTER,
            name_fit,
            meta_bold,
            PURPLE,
        );
        painter.text(
            egui::pos2(copy_x + inst_w, meta_y),
            Align2::LEFT_CENTER,
            rest_fit,
            meta_font,
            Color32::from_rgb(238, 202, 210),
        );

        // ---- 3D skin preview (own skin, transparent cut-out, no crown) ----
        let copy_right = copy_x + btn_w + 20.0 + 120.0;
        let skin_x = (copy_right + 0.22 * (col_x - copy_right)).min(col_x - 104.0);
        let skin_size = (h * 0.272).clamp(200.0, 310.0);
        let skin_feet = egui::pos2(skin_x, top + hero_h - 22.0);
        let skin_bob = (self.time * 1.1).sin() * 2.2;
        radial_glow(
            &painter,
            skin_feet - Vec2::new(0.0, skin_size * 0.55),
            skin_size * 1.02,
            Color32::from_rgb(255, 120, 152),
            34,
        );
        cx_skin_3d(
            &painter,
            skin_feet + Vec2::new(0.0, skin_bob),
            skin_size,
            self.skin.as_ref(),
            self.head.as_ref(),
            -0.34 + (self.time * 0.42).sin() * 0.30,
            0.05,
            self.skin_slim,
        );

        // ---- Launch button + instance picker -----------------------------
        let running = self.game_alive();
        let launching = self.launching.load(std::sync::atomic::Ordering::Relaxed);
        let launch = Rect::from_min_size(egui::pos2(copy_x, btn_y), Vec2::new(btn_w, btn_h));
        let btn_hit = ui
            .interact(launch, egui::Id::new("home-launch-btn"), Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        let hover = ui.ctx().animate_bool_with_time(
            egui::Id::new("home-launch-hover"),
            btn_hit.hovered(),
            0.15,
        );
        let pressed = btn_hit.is_pointer_button_down_on();
        let br = launch.translate(Vec2::new(0.0, if pressed { 2.0 } else { 0.0 }));
        radial_glow(
            &painter,
            br.center() + Vec2::new(0.0, 12.0),
            btn_w * 0.72,
            if running {
                Color32::from_rgb(230, 60, 70)
            } else {
                Color32::from_rgb(124, 58, 248)
            },
            (if running { 44.0 } else { 70.0 + 26.0 * hover }) as u8,
        );
        let (top_c, bot_c) = if running {
            (
                cx_mix(Color32::from_rgb(244, 92, 100), Color32::from_rgb(255, 122, 128), hover),
                cx_mix(Color32::from_rgb(196, 44, 58), Color32::from_rgb(224, 62, 74), hover),
            )
        } else {
            (
                cx_mix(Color32::from_rgb(255, 116, 156), Color32::from_rgb(255, 146, 180), hover),
                cx_mix(Color32::from_rgb(255, 68, 124), Color32::from_rgb(255, 88, 140), hover),
            )
        };
        rounded_gradient(&painter, br, 16.5, top_c, bot_c, false);
        rounded_gradient(
            &painter,
            Rect::from_min_size(br.min, Vec2::new(br.width(), br.height() * 0.5)),
            16.5,
            Color32::from_rgba_unmultiplied(255, 255, 255, 26),
            Color32::from_rgba_unmultiplied(255, 255, 255, 0),
            false,
        );
        painter.rect_stroke(
            br,
            Rounding::same(16.5),
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 50)),
        );
        let label = if running {
            "Stop"
        } else if launching {
            "Launching…"
        } else {
            "Launch"
        };
        let lf = inter_semi(22.0);
        let lw = cx_text_width(&painter, label, &lf);
        let group_w = 15.0 + 14.0 + lw;
        let gx = br.center().x - group_w * 0.5;
        let icon_c = egui::pos2(gx + 7.5, br.center().y);
        if running {
            painter.rect_filled(
                Rect::from_center_size(icon_c, Vec2::splat(14.0)),
                Rounding::same(3.0),
                Color32::WHITE,
            );
        } else {
            painter.add(egui::Shape::convex_polygon(
                vec![
                    icon_c + Vec2::new(-5.5, -9.5),
                    icon_c + Vec2::new(10.5, 0.0),
                    icon_c + Vec2::new(-5.5, 9.5),
                ],
                Color32::WHITE,
                Stroke::NONE,
            ));
        }
        painter.text(
            egui::pos2(gx + 29.0, br.center().y - 0.5),
            Align2::LEFT_CENTER,
            label,
            lf,
            Color32::WHITE,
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

        // ---- Java / Bedrock edition switcher with arrows ------------------
        let ed_h = 40.0f32;
        let ed = Rect::from_min_size(
            egui::pos2(copy_x, launch.bottom() + 16.0),
            Vec2::new(btn_w, ed_h),
        );
        let ed_l = Rect::from_min_size(ed.min, Vec2::new(46.0, ed_h));
        let ed_r = Rect::from_min_size(egui::pos2(ed.right() - 46.0, ed.top()), Vec2::new(46.0, ed_h));
        let ed_lh = ui.interact(ed_l, egui::Id::new("home-ed-left"), Sense::click());
        let ed_rh = ui.interact(ed_r, egui::Id::new("home-ed-right"), Sense::click());
        if ed_lh.hovered() || ed_rh.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        let edl_a = ui.ctx().animate_bool_with_time(egui::Id::new("home-ed-left-h"), ed_lh.hovered(), 0.14);
        let edr_a = ui.ctx().animate_bool_with_time(egui::Id::new("home-ed-right-h"), ed_rh.hovered(), 0.14);
        painter.rect_filled(ed, Rounding::same(ed_h * 0.5), Color32::from_rgba_unmultiplied(56, 20, 32, 226));
        painter.rect_stroke(
            ed,
            Rounding::same(ed_h * 0.5),
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 144, 172, 92)),
        );
        let chev_len = 6.0f32;
        let lc = Color32::from_rgb(238, 190, 200);
        let lcol = cx_mix(lc, Color32::WHITE, edl_a);
        let lx = ed_l.center().x + if edl_a > 0.5 { -2.0 } else { 0.0 };
        painter.line_segment(
            [egui::pos2(lx + 3.5, ed_l.center().y - chev_len), egui::pos2(lx - 3.5, ed_l.center().y)],
            Stroke::new(2.0, lcol),
        );
        painter.line_segment(
            [egui::pos2(lx - 3.5, ed_l.center().y), egui::pos2(lx + 3.5, ed_l.center().y + chev_len)],
            Stroke::new(2.0, lcol),
        );
        let rcol = cx_mix(lc, Color32::WHITE, edr_a);
        let rx2 = ed_r.center().x + if edr_a > 0.5 { 2.0 } else { 0.0 };
        painter.line_segment(
            [egui::pos2(rx2 - 3.5, ed_r.center().y - chev_len), egui::pos2(rx2 + 3.5, ed_r.center().y)],
            Stroke::new(2.0, rcol),
        );
        painter.line_segment(
            [egui::pos2(rx2 + 3.5, ed_r.center().y), egui::pos2(rx2 - 3.5, ed_r.center().y + chev_len)],
            Stroke::new(2.0, rcol),
        );
        let ed_label = if self.edition == 1 { "Bedrock" } else { "Java" };
        painter.circle_filled(
            egui::pos2(ed.center().x - 32.0, ed.center().y),
            4.0,
            if self.edition == 1 {
                Color32::from_rgb(120, 210, 255)
            } else {
                Color32::from_rgb(255, 132, 164)
            },
        );
        painter.text(
            egui::pos2(ed.center().x + 4.0, ed.center().y),
            Align2::CENTER_CENTER,
            ed_label,
            inter_semi(13.4),
            Color32::from_rgb(255, 238, 242),
        );
        if ed_lh.clicked() || ed_rh.clicked() {
            self.edition = if self.edition == 1 { 0 } else { 1 };
            self.version_menu = false;
        }

        let picker = Rect::from_min_size(
            egui::pos2(launch.right() + 20.0, btn_y),
            Vec2::new(120.0, btn_h),
        );
        let phit = ui
            .interact(picker, egui::Id::new("home-instance-picker"), Sense::click())
            .on_hover_text("Switch instance");
        if phit.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        let ph = ui.ctx().animate_bool_with_time(
            egui::Id::new("home-instance-picker-h"),
            phit.hovered(),
            0.14,
        );
        if self.version_menu && self.edition == 0 {
            painter.rect_filled(
                picker.expand(2.0),
                Rounding::same(18.5),
                Color32::from_rgba_unmultiplied(150, 110, 255, 54),
            );
        }
        painter.rect_filled(
            picker,
            Rounding::same(16.5),
            cx_mix(
                Color32::from_rgba_unmultiplied(18, 13, 26, 228),
                Color32::from_rgba_unmultiplied(30, 22, 44, 240),
                ph,
            ),
        );
        painter.rect_stroke(
            picker,
            Rounding::same(16.5),
            Stroke::new(
                1.0,
                Color32::from_rgba_unmultiplied(255, 255, 255, (22.0 + 26.0 * ph) as u8),
            ),
        );
        painter.text(
            egui::pos2(picker.left() + 16.0, picker.top() + 18.0),
            Align2::LEFT_CENTER,
            "Instance",
            inter(11.0),
            Color32::from_rgb(164, 158, 180),
        );
        painter.text(
            egui::pos2(picker.left() + 16.0, picker.top() + 42.0),
            Align2::LEFT_CENTER,
            cx_truncate(&painter, &inst.name, &inter_semi(13.5), picker.width() - 46.0),
            inter_semi(13.5),
            Color32::from_rgb(248, 247, 251),
        );
        cx_chevron(
            &painter,
            egui::pos2(picker.right() - 18.0, picker.top() + 42.0),
            4.0,
            Color32::from_rgb(183, 178, 198),
        );
        if phit.clicked() {
            self.version_menu = !self.version_menu;
        }

        // ---- right column: Playing as / Top servers / Friends ------------
        let col_shift = Vec2::new((1.0 - enter) * 16.0, slide * 0.6);
        let mut real_friends: Vec<(String, Option<egui::TextureId>, bool)> = Vec::new();
        let friend_list = self.friends.friends.clone();
        if friend_list.is_empty() {
            real_friends.push((
                "Alex".to_string(),
                self.home_alex.as_ref().map(|t| t.id()),
                true,
            ));
            real_friends.push((
                "Steve".to_string(),
                self.home_steve.as_ref().map(|t| t.id()),
                false,
            ));
        } else {
            for f in friend_list.iter().take(2) {
                let tex = self.friend_head(&f.uuid, &f.username);
                real_friends.push((f.username.clone(), tex, f.online));
            }
        }

        // "Playing as"
        painter.text(
            egui::pos2(col_x + col_shift.x, playing_head + col_shift.y),
            Align2::LEFT_CENTER,
            "Playing as",
            inter_semi(16.0),
            TXT_HI,
        );
        let playing = Rect::from_min_size(
            egui::pos2(col_x, playing_top) + col_shift,
            Vec2::new(col_w, playing_h),
        );
        let p_hit = ui
            .interact(playing, egui::Id::new("home-playing-as"), Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        let p_h = ui.ctx().animate_bool_with_time(
            egui::Id::new("home-playing-as-h"),
            p_hit.hovered(),
            0.14,
        );
        painter.rect_filled(
            playing,
            Rounding::same(14.0),
            cx_mix(CARD_BG, Color32::from_rgba_unmultiplied(32, 25, 46, 238), p_h),
        );
        painter.rect_stroke(
            playing,
            Rounding::same(14.0),
            Stroke::new(
                1.0,
                cx_mix(CARD_LINE, Color32::from_rgba_unmultiplied(190, 160, 255, 64), p_h),
            ),
        );
        let head_rect = Rect::from_min_size(
            playing.left_top() + Vec2::new(14.0, (playing_h - 38.0) * 0.5),
            Vec2::splat(38.0),
        );
        painter.rect_filled(head_rect, Rounding::same(9.0), Color32::from_rgb(42, 32, 64));
        if let Some(head) = &self.head {
            rounded_image(&painter, head, head_rect, uv_full(), 9.0, Color32::WHITE);
        } else {
            cx_rail_icon(&painter, 0, head_rect.center(), 8.0, Color32::from_rgb(196, 180, 240));
        }
        let text_x = head_rect.right() + 13.0;
        painter.text(
            egui::pos2(text_x, playing.top() + 25.0),
            Align2::LEFT_CENTER,
            cx_truncate(&painter, &display_name, &inter_semi(14.5), playing.right() - text_x - 34.0),
            inter_semi(14.5),
            TXT_HI,
        );
        painter.text(
            egui::pos2(text_x, playing.top() + 45.0),
            Align2::LEFT_CENTER,
            account_kind,
            inter(11.5),
            TXT_LOW,
        );
        cx_chevron(
            &painter,
            egui::pos2(playing.right() - 20.0, playing.center().y),
            4.2,
            Color32::from_rgb(168, 162, 186),
        );
        if p_hit.clicked() && ready {
            self.accounts_open = true;
        }

        // "Top servers"
        painter.text(
            egui::pos2(col_x + col_shift.x, servers_head + col_shift.y),
            Align2::LEFT_CENTER,
            "Top servers",
            inter_semi(16.0),
            TXT_HI,
        );
        let servers = Rect::from_min_size(
            egui::pos2(col_x, servers_top) + col_shift,
            Vec2::new(col_w, servers_h),
        );
        painter.rect_filled(servers, Rounding::same(14.0), CARD_BG);
        painter.rect_stroke(servers, Rounding::same(14.0), Stroke::new(1.0, CARD_LINE));
        let server_rows = [("SpikePvP", "1 online"), ("DisableSMP", "0 online")];
        let pointer = ui.ctx().pointer_latest_pos();
        for (i, (sname, online)) in server_rows.iter().enumerate() {
            let row = Rect::from_min_size(
                egui::pos2(servers.left(), servers.top() + 11.0 + i as f32 * 55.0),
                Vec2::new(servers.width(), 52.0),
            );
            let join = Rect::from_center_size(
                egui::pos2(row.right() - 14.0 - 26.0, row.center().y),
                Vec2::new(52.0, 31.0),
            );
            let hovered = ui.rect_contains_pointer(row) && ready;
            let join_hover = hovered && pointer.map(|p| join.contains(p)).unwrap_or(false);
            if hovered {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if hovered {
                painter.rect_filled(row.shrink2(Vec2::new(6.0, 0.0)), Rounding::same(10.0), alpha(Color32::WHITE, 8));
            }
            let badge = Rect::from_center_size(
                egui::pos2(row.left() + 14.0 + 19.0, row.center().y),
                Vec2::splat(38.0),
            );
            paint_server_badge(&painter, badge, i);
            let tx = badge.right() + 12.0;
            painter.text(
                egui::pos2(tx, row.center().y - 9.0),
                Align2::LEFT_CENTER,
                cx_truncate(&painter, sname, &inter_med(14.0), join.left() - tx - 6.0),
                inter_med(14.0),
                TXT_HI,
            );
            painter.text(
                egui::pos2(tx, row.center().y + 10.0),
                Align2::LEFT_CENTER,
                *online,
                inter(11.5),
                TXT_LOW,
            );
            painter.rect_filled(
                join,
                Rounding::same(10.0),
                cx_mix(
                    Color32::from_rgba_unmultiplied(255, 255, 255, 13),
                    Color32::from_rgba_unmultiplied(255, 255, 255, 34),
                    if join_hover { 1.0 } else { 0.0 },
                ),
            );
            painter.rect_stroke(
                join,
                Rounding::same(10.0),
                Stroke::new(
                    1.0,
                    Color32::from_rgba_unmultiplied(255, 255, 255, if join_hover { 40 } else { 18 }),
                ),
            );
            painter.text(
                join.center(),
                Align2::CENTER_CENTER,
                "Join",
                inter_semi(12.0),
                Color32::WHITE,
            );
            if hovered && ui.ctx().input(|inp| inp.pointer.any_click()) {
                self.go(Page::Server);
                break;
            }
        }

        // "Friends"
        painter.text(
            egui::pos2(col_x + col_shift.x, friends_head + col_shift.y),
            Align2::LEFT_CENTER,
            "Friends",
            inter_semi(16.0),
            TXT_HI,
        );
        let friends_rect = Rect::from_min_size(
            egui::pos2(col_x, friends_top) + col_shift,
            Vec2::new(col_w, friends_h),
        );
        let f_hit = ui
            .interact(friends_rect, egui::Id::new("home-friends-card"), Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        let f_h = ui.ctx().animate_bool_with_time(
            egui::Id::new("home-friends-card-h"),
            f_hit.hovered(),
            0.14,
        );
        painter.rect_filled(
            friends_rect,
            Rounding::same(14.0),
            cx_mix(CARD_BG, Color32::from_rgba_unmultiplied(32, 25, 46, 238), f_h),
        );
        painter.rect_stroke(
            friends_rect,
            Rounding::same(14.0),
            Stroke::new(
                1.0,
                cx_mix(CARD_LINE, Color32::from_rgba_unmultiplied(190, 160, 255, 64), f_h),
            ),
        );
        let show_n = real_friends.len().min(2);
        let slot_centers: Vec<f32> = if show_n == 2 {
            vec![friends_rect.top() + 27.0, friends_rect.top() + 71.0]
        } else {
            vec![friends_rect.center().y]
        };
        for (i, (fname, ftex, online)) in real_friends.iter().take(2).enumerate() {
            let cy = slot_centers[i];
            let avatar = Rect::from_center_size(
                egui::pos2(friends_rect.left() + 16.0 + 17.0, cy),
                Vec2::splat(34.0),
            );
            if let Some(id) = ftex {
                paint_round_tex(&painter, *id, avatar, uv_full(), 9.0, Color32::WHITE);
            } else {
                painter.rect_filled(avatar, Rounding::same(9.0), Color32::from_rgb(46, 36, 66));
                painter.circle_filled(avatar.center() + Vec2::new(0.0, -3.0), 5.5, Color32::from_rgb(180, 168, 210));
                painter.rect_filled(
                    Rect::from_center_size(avatar.center() + Vec2::new(0.0, 9.0), Vec2::new(16.0, 9.0)),
                    Rounding::same(4.0),
                    Color32::from_rgb(180, 168, 210),
                );
            }
            if *online {
                let dot = egui::pos2(avatar.right() - 3.0, avatar.bottom() - 3.0);
                painter.circle_filled(dot, 5.2, Color32::from_rgb(52, 199, 92));
                painter.circle_stroke(dot, 5.2, Stroke::new(1.6, CARD_BG));
            }
            painter.text(
                egui::pos2(avatar.right() + 13.0, cy),
                Align2::LEFT_CENTER,
                cx_truncate(&painter, fname, &inter_med(13.8), friends_rect.right() - avatar.right() - 40.0),
                inter_med(13.8),
                TXT_HI,
            );
        }
        if f_hit.clicked() && ready {
            self.go(Page::Friends);
        }

        // ---- instance picker popup (opens upward) -------------------------
        if self.version_menu && self.edition == 0 {
            let listed = self.instances.clone();
            let selected = self.selected;
            let row_h = 36.0;
            let list_w = 252.0_f32.min((col_x + col_w - picker.left()).max(210.0));
            let list_h = (listed.len().max(1) as f32 * row_h + 8.0).min(6.0 * row_h + 8.0);
            let list_rect = Rect::from_min_size(
                egui::pos2(picker.left(), picker.top() - 8.0 - list_h),
                Vec2::new(list_w, list_h),
            );
            painter.rect_filled(
                list_rect.translate(Vec2::new(0.0, 7.0)),
                Rounding::same(14.0),
                Color32::from_rgba_unmultiplied(0, 0, 0, 110),
            );
            painter.rect_filled(list_rect, Rounding::same(14.0), Color32::from_rgb(18, 14, 27));
            painter.rect_stroke(
                list_rect,
                Rounding::same(14.0),
                Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 28)),
            );
            let pop_painter = ui.painter().with_clip_rect(list_rect);
            let mut pick: Option<usize> = None;
            ui.scope_builder(
                egui::UiBuilder::new().max_rect(list_rect.shrink(4.0)),
                |ui| {
                    ui.set_clip_rect(list_rect.shrink(2.0));
                    ui.set_width(list_w - 8.0);
                    egui::ScrollArea::vertical()
                        .id_salt("home-inst-popup")
                        .max_height(list_h - 8.0)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(0.0, 0.0);
                            for (i, item) in listed.iter().enumerate() {
                                let (row, rh) = ui.allocate_exact_size(
                                    Vec2::new(list_w - 12.0, row_h),
                                    Sense::click(),
                                );
                                if rh.hovered() {
                                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                }
                                let hov = ui.ctx().animate_bool_with_time(
                                    rh.id.with("hov"),
                                    rh.hovered(),
                                    0.1,
                                );
                                let sel = i == selected;
                                if sel {
                                    pop_painter.rect_filled(
                                        row,
                                        Rounding::same(9.0),
                                        Color32::from_rgba_unmultiplied(124, 58, 246, 46),
                                    );
                                } else if hov > 0.01 {
                                    pop_painter.rect_filled(
                                        row,
                                        Rounding::same(9.0),
                                        alpha(Color32::WHITE, (14.0 * hov) as u8),
                                    );
                                }
                                pop_painter.text(
                                    egui::pos2(row.left() + 12.0, row.center().y),
                                    Align2::LEFT_CENTER,
                                    cx_truncate(
                                        &pop_painter,
                                        &item.name,
                                        &inter_med(12.5),
                                        row.width() - 76.0,
                                    ),
                                    inter_med(12.5),
                                    if sel {
                                        Color32::from_rgb(200, 174, 255)
                                    } else {
                                        TXT_HI
                                    },
                                );
                                pop_painter.text(
                                    egui::pos2(row.right() - 10.0, row.center().y),
                                    Align2::RIGHT_CENTER,
                                    &item.mc_version,
                                    inter(10.8),
                                    TXT_LOW,
                                );
                                if rh.clicked() {
                                    pick = Some(i);
                                }
                            }
                        });
                },
            );
            if let Some(i) = pick {
                self.select_instance(i);
                self.version_menu = false;
            } else {
                let pointer = ui.ctx().pointer_latest_pos();
                let clicked_out = ui.ctx().input(|inp| inp.pointer.any_click())
                    && pointer
                        .map(|p| !list_rect.contains(p) && !picker.contains(p))
                        .unwrap_or(false);
                if clicked_out {
                    self.version_menu = false;
                }
            }
        }

        // ---- "What's new" strip ------------------------------------------
        let strip_hit = ui
            .interact(
                Rect::from_min_max(egui::pos2(left + 56.0, strip_y), egui::pos2(rect.right() - 24.0, rect.bottom())),
                egui::Id::new("home-whats-new"),
                Sense::click(),
            )
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        let strip_h = ui.ctx().animate_bool_with_time(
            egui::Id::new("home-whats-new-h"),
            strip_hit.hovered(),
            0.14,
        );
        let strip_cy = strip_y + (rect.bottom() - strip_y) * 0.5;
        painter.text(
            egui::pos2(left + 56.0, strip_cy),
            Align2::LEFT_CENTER,
            "What's new",
            inter_semi(17.5),
            cx_mix(Color32::from_rgb(244, 242, 249), Color32::WHITE, strip_h),
        );
        if strip_hit.clicked() && ready {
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
            Color32::from_rgba_unmultiplied(17, 15, 27, 225),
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
                    .fill(Color32::from_rgba_unmultiplied(16, 14, 25, 248))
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
                            rp.rect_filled(av, Rounding::same(10.0), Color32::from_rgb(44, 36, 66));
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
                            rp.circle_filled(dot_c, 5.6, Color32::from_rgb(17, 15, 26));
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
            p.rect_filled(av, Rounding::same(11.0), Color32::from_rgb(44, 36, 66));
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
                Color32::from_rgba_unmultiplied(24, 21, 36, 235),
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
                            Color32::from_rgba_unmultiplied(22, 19, 33, 240),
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
                            Color32::from_rgba_unmultiplied(10, 9, 17, 215),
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
                            Color32::from_rgba_unmultiplied(10, 9, 17, 215),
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
                                Color32::from_rgba_unmultiplied(28, 24, 42, 240),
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


    // ------------------------------------------------------------- store ----

    /// Store front: showcase hero, capes, wings, pets and the skin studio.
    /// The community marketplace stays a separate page.
    pub(super) fn glossy_looks(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        self.ensure_home_art(&ctx);
        let area = ui.max_rect();
        let bg = ui.painter().with_clip_rect(area);
        bg.rect_filled(area, Rounding::ZERO, Color32::from_rgb(30, 10, 17));
        radial_glow(
            &bg,
            egui::pos2(area.left() + 90.0, area.top() + 6.0),
            520.0,
            Color32::from_rgb(255, 92, 138),
            46,
        );
        radial_glow(
            &bg,
            egui::pos2(area.right() - 40.0, area.bottom()),
            520.0,
            Color32::from_rgb(255, 150, 120),
            22,
        );

        let left = area.left() + 28.0;
        let right = area.right() - 24.0;
        let full_w = (right - left).max(620.0);
        let uuid = market::clean_uuid(&self.friends.my_uuid);
        let state = self.market.state.clone();
        let coins = state.as_ref().map(|s| s.coins).unwrap_or(0);
        let owned_ids: Vec<u64> = state.as_ref().map(|s| s.owned.clone()).unwrap_or_default();
        let mut store_acts: Vec<MarketAct> = Vec::new();
        let mut tab_jump: Option<u8> = None;
        let mut market_jump = false;

        // ---- header: title, wallet and the Marketplace doorway ------------
        let header = Rect::from_min_size(
            egui::pos2(left, area.top() + 2.0),
            Vec2::new(full_w, 58.0),
        );
        bg.text(
            egui::pos2(left + 2.0, header.top() + 19.0),
            Align2::LEFT_CENTER,
            "Store",
            inter_bold(27.0),
            Color32::from_rgb(248, 247, 252),
        );
        bg.text(
            egui::pos2(left + 2.0, header.top() + 43.0),
            Align2::LEFT_CENTER,
            "Capes, wings and pets — pick a look and equip it in one click.",
            inter(12.0),
            TXT_LOW,
        );

        let mp_rect = Rect::from_min_size(
            egui::pos2(right - 142.0, header.top() + 12.0),
            Vec2::new(142.0, 34.0),
        );
        let mp_hit = ui.interact(mp_rect, egui::Id::new("store-open-market"), Sense::click());
        if mp_hit.hovered() {
            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        let mp_h = ctx.animate_bool_with_time(
            egui::Id::new("store-open-market-h"),
            mp_hit.hovered(),
            0.14,
        );
        bg.rect_filled(
            mp_rect,
            Rounding::same(11.0),
            cx_mix(
                Color32::from_rgba_unmultiplied(255, 255, 255, 12),
                Color32::from_rgba_unmultiplied(255, 255, 255, 28),
                mp_h,
            ),
        );
        bg.rect_stroke(
            mp_rect,
            Rounding::same(11.0),
            Stroke::new(
                1.0,
                cx_mix(
                    Color32::from_rgba_unmultiplied(255, 255, 255, 24),
                    Color32::from_rgba_unmultiplied(196, 166, 255, 120),
                    mp_h,
                ),
            ),
        );
        let mp_font = inter_semi(12.5);
        let mp_label = "Marketplace";
        let mp_tw = cx_text_width(&bg, mp_label, &mp_font);
        let mgx = mp_rect.center().x - (mp_tw + 15.0) * 0.5;
        bg.text(
            egui::pos2(mgx, mp_rect.center().y),
            Align2::LEFT_CENTER,
            mp_label,
            mp_font,
            Color32::from_rgb(244, 241, 250),
        );
        let ac = egui::pos2(mgx + mp_tw + 10.0, mp_rect.center().y + 1.0);
        let ast = Stroke::new(1.5, Color32::from_rgb(244, 241, 250));
        bg.line_segment([ac + Vec2::new(-3.0, 3.0), ac + Vec2::new(3.0, -3.0)], ast);
        bg.add(egui::Shape::line(
            vec![
                ac + Vec2::new(-3.0, -3.0),
                ac + Vec2::new(3.0, -3.0),
                ac + Vec2::new(3.0, 3.0),
            ],
            ast,
        ));
        if mp_hit.clicked() {
            market_jump = true;
        }

        let pill = Rect::from_min_size(
            egui::pos2(mp_rect.left() - 12.0 - 178.0, header.top() + 12.0),
            Vec2::new(178.0, 34.0),
        );
        bg.rect_filled(
            pill,
            Rounding::same(17.0),
            Color32::from_rgba_unmultiplied(255, 255, 255, 10),
        );
        bg.rect_stroke(
            pill,
            Rounding::same(17.0),
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 18)),
        );
        market_coin(&bg, egui::pos2(pill.left() + 22.0, pill.center().y), 8.5);
        let bal_text = match &state {
            Some(s) => fmt_store_num(s.coins),
            None => "...".to_string(),
        };
        let bal_font = inter_semi(13.5);
        bg.text(
            egui::pos2(pill.left() + 38.0, pill.center().y),
            Align2::LEFT_CENTER,
            &bal_text,
            bal_font.clone(),
            Color32::from_rgb(248, 206, 96),
        );
        let bw = cx_text_width(&bg, &bal_text, &bal_font);
        bg.text(
            egui::pos2(pill.left() + 43.0 + bw, pill.center().y),
            Align2::LEFT_CENTER,
            "Noxil Coins",
            inter(10.5),
            TXT_LOW,
        );

        // ---- pill tabs -----------------------------------------------------
        let labels = ["Store", "Capes", "Wings", "Hats", "Pets", "Skins"];
        let active = (self.looks_tab as usize).min(5);
        let tab_y = header.bottom() + 6.0;
        let tab_w = 96.0;
        for (i, label) in labels.iter().enumerate() {
            let r = Rect::from_min_size(
                egui::pos2(left + i as f32 * (tab_w + 6.0), tab_y),
                Vec2::new(tab_w, 36.0),
            );
            let hit = ui.interact(r, egui::Id::new(("store-tab", i)), Sense::click());
            if hit.hovered() {
                ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            let hov = ctx.animate_bool_with_time(
                egui::Id::new(("store-tab-h", i)),
                hit.hovered(),
                0.14,
            );
            let (ink, sheen) = if i == active {
                radial_glow(
                    &bg,
                    r.center(),
                    64.0,
                    Color32::from_rgb(255, 92, 138),
                    30,
                );
                rounded_gradient(
                    &bg,
                    r,
                    12.0,
                    Color32::from_rgb(255, 118, 158),
                    Color32::from_rgb(255, 76, 128),
                    false,
                );
                bg.rect_stroke(
                    r,
                    Rounding::same(12.0),
                    Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 40)),
                );
                (Color32::WHITE, true)
            } else {
                bg.rect_filled(
                    r,
                    Rounding::same(12.0),
                    cx_mix(
                        Color32::from_rgba_unmultiplied(255, 255, 255, 8),
                        Color32::from_rgba_unmultiplied(255, 255, 255, 22),
                        hov,
                    ),
                );
                bg.rect_stroke(
                    r,
                    Rounding::same(12.0),
                    Stroke::new(
                        1.0,
                        cx_mix(
                            Color32::from_rgba_unmultiplied(255, 255, 255, 14),
                            Color32::from_rgba_unmultiplied(255, 255, 255, 34),
                            hov,
                        ),
                    ),
                );
                (cx_mix(TXT_MID, TXT_HI, hov), false)
            };
            if sheen {
                rounded_gradient(
                    &bg,
                    Rect::from_min_size(r.min, Vec2::new(r.width(), r.height() * 0.5)),
                    12.0,
                    Color32::from_rgba_unmultiplied(255, 255, 255, 24),
                    Color32::from_rgba_unmultiplied(255, 255, 255, 0),
                    false,
                );
            }
            bg.text(r.center(), Align2::CENTER_CENTER, *label, inter_semi(12.8), ink);
            if hit.clicked() && i != active {
                tab_jump = Some(i as u8);
            }
        }
        let hint = match active {
            0 => "Featured drops and full collections",
            1 => "Animated HD capes · 8 frames",
            2 => "3D wings with an idle flutter",
            3 => "3D hats for your character",
            4 => "3D companions that follow you",
            _ => "Upload or fetch a skin for your account",
        };
        bg.text(
            egui::pos2(right - 2.0, tab_y + 18.0),
            Align2::RIGHT_CENTER,
            hint,
            inter(11.4),
            Color32::from_rgb(204, 160, 170),
        );

        let content_top = tab_y + 36.0 + 14.0;
        let content = Rect::from_min_max(
            egui::pos2(left, content_top),
            egui::pos2(right, area.bottom() - 6.0),
        );

        if active == 5 {
            self.store_skins(ui, content);
            if let Some(tab) = tab_jump {
                self.looks_tab = tab;
            }
            if market_jump {
                self.go(Page::Market);
            }
            return;
        }

        // ---- collect listings by family -----------------------------------
        let all: Vec<market::Listing> = state
            .as_ref()
            .map(|s| s.listings.clone())
            .unwrap_or_default()
            .into_iter()
            .filter(|l| l.id != 30 && l.id != 51)
            .collect();
        let mut hd_capes: Vec<market::Listing> = all
            .iter()
            .filter(|l| is_store_listing(l) && !is_wing_listing(l) && !is_pet_listing(l) && !is_hat_listing(l))
            .filter(|l| l.name.to_lowercase().contains(" hd"))
            .cloned()
            .collect();
        hd_capes.reverse();
        let mut plain_capes: Vec<market::Listing> = all
            .iter()
            .filter(|l| is_store_listing(l) && !is_wing_listing(l) && !is_pet_listing(l) && !is_hat_listing(l))
            .filter(|l| !l.name.to_lowercase().contains(" hd"))
            .cloned()
            .collect();
        let mut capes_all = hd_capes;
        capes_all.append(&mut plain_capes);
        let mut wings_all: Vec<market::Listing> = all
            .iter()
            .filter(|l| is_wing_listing(l))
            .cloned()
            .collect();
        wings_all.sort_by_key(|l| {
            let n = l.name.to_lowercase();
            if n.contains("angel") {
                0
            } else if n.contains("dragon") {
                1
            } else {
                2
            }
        });
        let pets_all: Vec<market::Listing> = all
            .iter()
            .filter(|l| is_pet_listing(l))
            .cloned()
            .collect();
        let hats_all: Vec<market::Listing> = all
            .iter()
            .filter(|l| is_hat_listing(l))
            .cloned()
            .collect();
        let featured_capes: Vec<market::Listing> = capes_all.iter().take(3).cloned().collect();
        let loading = state.is_none();

        let mut sections: Vec<(&str, &str, u8, Vec<market::Listing>)> = Vec::new();
        if !loading {
            match active {
                0 => {
                    sections.push((
                        "Capes",
                        "Animated HD capes, 8 frames each",
                        1,
                        featured_capes,
                    ));
                    sections.push((
                        "Wings",
                        "3D feathered wings with an idle flutter",
                        2,
                        wings_all.clone(),
                    ));
                    sections.push((
                        "Pets",
                        "Tiny 3D companions that follow you",
                        3,
                        pets_all.clone(),
                    ));
                }
                1 => sections.push((
                    "Capes",
                    "Animated HD capes and the free Noxil cape",
                    1,
                    capes_all,
                )),
                2 => sections.push((
                    "Wings",
                    "3D wings that flutter behind your character",
                    2,
                    wings_all,
                )),
                3 => sections.push((
                    "Hats",
                    "3D hats that sit on your character",
                    3,
                    hats_all.clone(),
                )),
                4 => sections.push((
                    "Pets",
                    "Tiny 3D companions that follow you",
                    4,
                    pets_all,
                )),
                _ => {}
            }
        }

        let scroll_h = content.height().max(120.0);
        ui.scope_builder(egui::UiBuilder::new().max_rect(content), |ui| {
            ui.set_clip_rect(content);
            ui.set_width(content.width());
            egui::ScrollArea::vertical()
                .id_salt(("store-scroll", active))
                .max_height(scroll_h)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let w = full_w;
                    ui.set_width(w);
                    ui.spacing_mut().item_spacing = Vec2::new(0.0, 0.0);
                    let sp = ui.painter().with_clip_rect(ui.clip_rect());

                    if active == 0 {
                        let (hero, _) = ui.allocate_exact_size(
                            Vec2::new(w, 196.0),
                            Sense::hover(),
                        );
                        self.gloss_store_hero(ui, &sp, hero, &mut tab_jump);
                        ui.add_space(24.0);
                    }

                    if loading {
                        let (panel, _) =
                            ui.allocate_exact_size(Vec2::new(w, 132.0), Sense::hover());
                        sp.rect_filled(panel, Rounding::same(16.0), Color32::from_rgb(48, 18, 29));
                        sp.rect_stroke(
                            panel,
                            Rounding::same(16.0),
                            Stroke::new(1.0, CARD_LINE),
                        );
                        sp.text(
                            panel.center() - Vec2::new(0.0, 10.0),
                            Align2::CENTER_CENTER,
                            "Loading the Store…",
                            inter_semi(16.0),
                            TXT_HI,
                        );
                        sp.text(
                            panel.center() + Vec2::new(0.0, 14.0),
                            Align2::CENTER_CENTER,
                            "Fetching capes, wings and pets from the Noxil market.",
                            inter(11.8),
                            TXT_LOW,
                        );
                    } else {
                        for (title, caption, view_tab, items) in &sections {
                            let (head, _) =
                                ui.allocate_exact_size(Vec2::new(w, 30.0), Sense::hover());
                            rounded_gradient(
                                &sp,
                                Rect::from_min_size(
                                    egui::pos2(head.left(), head.top() + 7.0),
                                    Vec2::new(4.0, 16.0),
                                ),
                                2.0,
                                Color32::from_rgb(255, 150, 180),
                                Color32::from_rgb(255, 86, 132),
                                false,
                            );
                            let title_font = inter_semi(19.0);
                            sp.text(
                                egui::pos2(head.left() + 14.0, head.center().y),
                                Align2::LEFT_CENTER,
                                *title,
                                title_font.clone(),
                                TXT_HI,
                            );
                            let title_w = cx_text_width(&sp, title, &title_font);
                            let cap_x = head.left() + 14.0 + title_w + 12.0;
                            let cap_avail = (head.right() - 96.0 - cap_x).max(40.0);
                            sp.text(
                                egui::pos2(cap_x, head.center().y + 1.0),
                                Align2::LEFT_CENTER,
                                cx_truncate(&sp, caption, &inter(11.5), cap_avail),
                                inter(11.5),
                                TXT_LOW,
                            );
                            if active == 0 {
                                let link = Rect::from_min_max(
                                    egui::pos2(head.right() - 84.0, head.top() + 1.0),
                                    egui::pos2(head.right(), head.bottom() - 1.0),
                                );
                                let hit = ui.interact(
                                    link,
                                    egui::Id::new(("store-viewall", *view_tab)),
                                    Sense::click(),
                                );
                                if hit.hovered() {
                                    ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                                }
                                let lh = ctx.animate_bool_with_time(
                                    hit.id.with("viewall-h"),
                                    hit.hovered(),
                                    0.13,
                                );
                                let ink = cx_mix(
                                    Color32::from_rgb(176, 148, 255),
                                    Color32::from_rgb(226, 210, 255),
                                    lh,
                                );
                                let lf = inter_semi(11.8);
                                let lw = cx_text_width(&sp, "View all", &lf);
                                sp.text(
                                    egui::pos2(link.right() - 15.0, head.center().y),
                                    Align2::RIGHT_CENTER,
                                    "View all",
                                    lf,
                                    ink,
                                );
                                let a = egui::pos2(link.right() - 7.0, head.center().y);
                                let s = Stroke::new(1.5, ink);
                                sp.line_segment([a + Vec2::new(-4.5, 0.0), a + Vec2::new(3.5, 0.0)], s);
                                sp.add(egui::Shape::line(
                                    vec![
                                        a + Vec2::new(0.0, -3.6),
                                        a + Vec2::new(3.6, 0.0),
                                        a + Vec2::new(0.0, 3.6),
                                    ],
                                    s,
                                ));
                                let _ = lw;
                                if hit.clicked() {
                                    tab_jump = Some(*view_tab);
                                }
                            } else {
                                sp.text(
                                    egui::pos2(head.right(), head.center().y + 1.0),
                                    Align2::RIGHT_CENTER,
                                    format!("{} items", items.len()),
                                    inter(11.5),
                                    TXT_LOW,
                                );
                            }
                            ui.add_space(10.0);
                            if items.is_empty() {
                                let (empty, _) =
                                    ui.allocate_exact_size(Vec2::new(w, 112.0), Sense::hover());
                                sp.rect_filled(
                                    empty,
                                    Rounding::same(14.0),
                                    Color32::from_rgb(17, 14, 27),
                                );
                                sp.rect_stroke(
                                    empty,
                                    Rounding::same(14.0),
                                    Stroke::new(1.0, CARD_LINE),
                                );
                                sp.text(
                                    empty.center() - Vec2::new(0.0, 9.0),
                                    Align2::CENTER_CENTER,
                                    "Nothing here yet",
                                    inter_semi(14.0),
                                    TXT_HI,
                                );
                                sp.text(
                                    empty.center() + Vec2::new(0.0, 12.0),
                                    Align2::CENTER_CENTER,
                                    "New Noxil cosmetics will show up here as soon as they drop.",
                                    inter(11.2),
                                    TXT_LOW,
                                );
                            } else {
                                let gap = 14.0;
                                let card_w = ((w - gap * 2.0) / 3.0).floor();
                                let card_h = 184.0;
                                for chunk in items.chunks(3) {
                                    let (row, _) = ui.allocate_exact_size(
                                        Vec2::new(w, card_h),
                                        Sense::hover(),
                                    );
                                    for (i, listing) in chunk.iter().enumerate() {
                                        let card = Rect::from_min_size(
                                            egui::pos2(
                                                row.left() + i as f32 * (card_w + gap),
                                                row.top(),
                                            ),
                                            Vec2::new(card_w, card_h),
                                        );
                                        let owned = owned_ids.contains(&listing.id)
                                            || market::clean_uuid(&listing.author_uuid) == uuid;
                                        let equipped = self.slot_equipped(listing);
                                        self.gloss_store_card(
                                            ui,
                                            &sp,
                                            card,
                                            listing,
                                            owned,
                                            equipped,
                                            coins,
                                            &uuid,
                                            &mut store_acts,
                                        );
                                    }
                                    ui.add_space(gap);
                                }
                                // the row gap after the last row is not needed
                                ui.add_space(-gap);
                            }
                            ui.add_space(26.0);
                        }
                        if sections.is_empty() {
                            let (panel, _) =
                                ui.allocate_exact_size(Vec2::new(w, 120.0), Sense::hover());
                            sp.rect_filled(
                                panel,
                                Rounding::same(14.0),
                                Color32::from_rgb(17, 14, 27),
                            );
                            sp.rect_stroke(
                                panel,
                                Rounding::same(14.0),
                                Stroke::new(1.0, CARD_LINE),
                            );
                            sp.text(
                                panel.center(),
                                Align2::CENTER_CENTER,
                                "Nothing in this collection yet.",
                                inter_semi(13.5),
                                TXT_MID,
                            );
                        }
                        ui.add_space(4.0);
                    }
                });
        });

        if let Some(tab) = tab_jump {
            self.looks_tab = tab;
        }
        if market_jump {
            self.go(Page::Market);
            return;
        }
        for act in store_acts.drain(..) {
            match act {
                MarketAct::Buy(id) => {
                    if !self.market.busy && !uuid.is_empty() {
                        let png = state
                            .as_ref()
                            .and_then(|s| s.listings.iter().find(|l| l.id == id))
                            .and_then(|l| market::b64_decode(&l.png));
                        self.market.busy = true;
                        market::spawn_buy(self.market.tx.clone(), uuid.clone(), id, png);
                    }
                }
                MarketAct::Equip(id) => {
                    if !uuid.is_empty() {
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
                }
                MarketAct::Unequip(id) => {
                    if !uuid.is_empty() {
                        self.unequip_local(id);
                        market::spawn_equip(self.market.tx.clone(), uuid.clone(), 0, None);
                    }
                }
                _ => {}
            }
        }
    }

    /// Showcase banner at the top of the Store: royal dragon cape + winged skin.
    fn gloss_store_hero(
        &mut self,
        ui: &mut egui::Ui,
        painter: &egui::Painter,
        rect: Rect,
        tab_jump: &mut Option<u8>,
    ) {
        let ctx = ui.ctx().clone();
        // card body
        painter.rect_filled(
            rect.translate(Vec2::new(0.0, 8.0)),
            Rounding::same(22.0),
            Color32::from_rgba_unmultiplied(0, 0, 0, 74),
        );
        rounded_gradient(
            painter,
            rect,
            18.0,
            Color32::from_rgb(31, 18, 58),
            Color32::from_rgb(13, 10, 24),
            true,
        );
        let hp = painter.with_clip_rect(rect.shrink(1.0));
        radial_glow(
            &hp,
            egui::pos2(rect.left() + 80.0, rect.top() + 24.0),
            230.0,
            Color32::from_rgb(118, 66, 236),
            44,
        );
        radial_glow(
            &hp,
            egui::pos2(rect.right() - 180.0, rect.center().y + 6.0),
            180.0,
            Color32::from_rgb(247, 186, 80),
            46,
        );
        radial_glow(
            &hp,
            egui::pos2(rect.right() - 262.0, rect.center().y - 8.0),
            128.0,
            Color32::from_rgb(126, 72, 242),
            48,
        );
        // subtle diagonal light streak
        h_grad(
            &hp,
            Rect::from_min_max(
                egui::pos2(rect.left(), rect.top()),
                egui::pos2(rect.left() + rect.width() * 0.45, rect.bottom()),
            ),
            Color32::from_rgba_unmultiplied(255, 255, 255, 8),
            Color32::from_rgba_unmultiplied(255, 255, 255, 0),
        );
        painter.rect_stroke(
            rect,
            Rounding::same(18.0),
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 22)),
        );
        // soft top rim
        rounded_gradient(
            painter,
            Rect::from_min_max(
                egui::pos2(rect.left() + 1.0, rect.top() + 1.0),
                egui::pos2(rect.right() - 1.0, rect.top() + 1.0 + rect.height() * 0.36),
            ),
            17.0,
            Color32::from_rgba_unmultiplied(255, 255, 255, 12),
            Color32::from_rgba_unmultiplied(255, 255, 255, 0),
            false,
        );

        // ---- copy on the left --------------------------------------------
        let lx = rect.left() + 30.0;
        let eb_font = inter_semi(9.8);
        let eb_text = "FEATURED IN THE STORE";
        let eb_w = cx_text_width(painter, eb_text, &eb_font) + 22.0;
        let eb_rect = Rect::from_min_size(
            egui::pos2(lx, rect.top() + 21.0),
            Vec2::new(eb_w, 22.0),
        );
        painter.rect_filled(
            eb_rect,
            Rounding::same(11.0),
            Color32::from_rgba_unmultiplied(160, 112, 255, 36),
        );
        painter.rect_stroke(
            eb_rect,
            Rounding::same(11.0),
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(190, 150, 255, 86)),
        );
        painter.text(
            eb_rect.center(),
            Align2::CENTER_CENTER,
            eb_text,
            eb_font,
            Color32::from_rgb(216, 194, 255),
        );
        painter.text(
            egui::pos2(lx, rect.top() + 68.0),
            Align2::LEFT_CENTER,
            "Royal Dragon Cape & Angel Wings",
            inter_bold(30.0),
            Color32::from_rgb(250, 249, 255),
        );
        let body_font = inter(13.2);
        let body_col = Color32::from_rgb(208, 201, 224);
        painter.text(
            egui::pos2(lx, rect.top() + 101.0),
            Align2::LEFT_CENTER,
            "The black-and-gold dragon cape meets feathered angel wings.",
            body_font.clone(),
            body_col,
        );
        painter.text(
            egui::pos2(lx, rect.top() + 122.0),
            Align2::LEFT_CENTER,
            "Own the showpiece look and bring it into every world you play.",
            body_font,
            body_col,
        );

        // CTA buttons
        let btn_y = rect.top() + 150.0;
        let btn_h = 34.0;
        let primary = Rect::from_min_size(egui::pos2(lx, btn_y), Vec2::new(124.0, btn_h));
        let p_hit = ui.interact(primary, egui::Id::new("store-hero-capes"), Sense::click());
        if p_hit.hovered() {
            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        let p_h = ctx.animate_bool_with_time(
            egui::Id::new("store-hero-capes-h"),
            p_hit.hovered(),
            0.14,
        );
        radial_glow(
            painter,
            primary.center() + Vec2::new(0.0, 4.0),
            80.0,
            Color32::from_rgb(124, 58, 246),
            44,
        );
        rounded_gradient(
            painter,
            primary,
            11.0,
            cx_mix(Color32::from_rgb(166, 104, 255), Color32::from_rgb(188, 134, 255), p_h),
            cx_mix(Color32::from_rgb(120, 50, 248), Color32::from_rgb(136, 66, 251), p_h),
            false,
        );
        rounded_gradient(
            painter,
            Rect::from_min_size(primary.min, Vec2::new(primary.width(), primary.height() * 0.5)),
            11.0,
            Color32::from_rgba_unmultiplied(255, 255, 255, 28),
            Color32::from_rgba_unmultiplied(255, 255, 255, 0),
            false,
        );
        painter.rect_stroke(
            primary,
            Rounding::same(11.0),
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 52)),
        );
        painter.text(
            primary.center(),
            Align2::CENTER_CENTER,
            "Shop capes",
            inter_semi(12.6),
            Color32::WHITE,
        );
        if p_hit.clicked() {
            *tab_jump = Some(1);
        }

        let secondary = Rect::from_min_size(
            egui::pos2(primary.right() + 12.0, btn_y),
            Vec2::new(124.0, btn_h),
        );
        let s_hit = ui.interact(secondary, egui::Id::new("store-hero-wings"), Sense::click());
        if s_hit.hovered() {
            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        let s_h = ctx.animate_bool_with_time(
            egui::Id::new("store-hero-wings-h"),
            s_hit.hovered(),
            0.14,
        );
        painter.rect_filled(
            secondary,
            Rounding::same(11.0),
            cx_mix(
                Color32::from_rgba_unmultiplied(255, 255, 255, 14),
                Color32::from_rgba_unmultiplied(255, 255, 255, 32),
                s_h,
            ),
        );
        painter.rect_stroke(
            secondary,
            Rounding::same(11.0),
            Stroke::new(
                1.0,
                cx_mix(
                    Color32::from_rgba_unmultiplied(255, 255, 255, 30),
                    Color32::from_rgba_unmultiplied(214, 190, 255, 110),
                    s_h,
                ),
            ),
        );
        painter.text(
            secondary.center(),
            Align2::CENTER_CENTER,
            "Shop wings",
            inter_semi(12.6),
            Color32::from_rgb(244, 241, 251),
        );
        if s_hit.clicked() {
            *tab_jump = Some(2);
        }
        painter.text(
            egui::pos2(secondary.right() + 14.0, secondary.center().y + 1.0),
            Align2::LEFT_CENTER,
            "Showcase · 8-frame animated cape + 3D wings",
            inter(10.8),
            Color32::from_rgb(150, 143, 172),
        );

        // ---- composition on the right: royal cape, winged skin, sparkles --
        let comp = painter.with_clip_rect(rect);
        let rc = egui::pos2(rect.right() - 190.0, rect.center().y + 2.0);
        comp.circle_stroke(
            rc + Vec2::new(-28.0, -10.0),
            82.0,
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 16)),
        );
        comp.circle_stroke(
            rc + Vec2::new(-28.0, -10.0),
            100.0,
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 9)),
        );

        // cape flag tilted like it hangs on a back
        let flag_c = rc + Vec2::new(-84.0, 2.0);
        let flag_size = Vec2::new(84.0, 134.0);
        let flag_angle = -0.11 + (self.time * 0.9).sin() * 0.022;
        radial_glow(
            &comp,
            flag_c + Vec2::new(0.0, 8.0),
            86.0,
            Color32::from_rgb(247, 190, 86),
            34,
        );
        paint_rotated_image(
            &comp,
            None,
            flag_c + Vec2::new(5.0, 7.0),
            flag_size,
            flag_angle,
            Color32::from_rgba_unmultiplied(0, 0, 0, 105),
        );
        if let Some(cape) = &self.store_cape {
            paint_rotated_image(
                &comp,
                Some(cape.id()),
                flag_c,
                flag_size,
                flag_angle,
                Color32::WHITE,
            );
        } else {
            let corners = rotated_corners(flag_c, flag_size, flag_angle);
            comp.add(egui::Shape::convex_polygon(
                corners.to_vec(),
                Color32::from_rgb(20, 17, 30),
                Stroke::NONE,
            ));
        }
        let outline = rotated_corners(flag_c, flag_size, flag_angle);
        comp.add(egui::Shape::closed_line(
            outline.to_vec(),
            Stroke::new(1.2, Color32::from_rgba_unmultiplied(248, 204, 118, 150)),
        ));

        // winged character in front
        let feet = rc + Vec2::new(32.0, 86.0);
        let skin_size = 110.0;
        let shoulder = egui::pos2(feet.x, feet.y - skin_size * 1.2 * 0.66);
        radial_glow(
            &comp,
            egui::pos2(feet.x, feet.y - 4.0),
            58.0,
            Color32::from_rgb(0, 0, 0),
            96,
        );
        paint_hero_wings(
            &comp,
            shoulder + Vec2::new(0.0, 2.0),
            1.20,
            "wings angel",
            self.time,
        );
        cx_skin_3d(
            &comp,
            feet,
            skin_size,
            self.skin.as_ref(),
            self.head.as_ref(),
            -0.42 + (self.time * 0.5).sin() * 0.20,
            0.05,
            self.skin_slim,
        );

        // sparkles around the flag
        for (i, (dx, dy, size)) in [
            (-152.0f32, -62.0f32, 2.6f32),
            (-112.0, 82.0, 2.0),
            (-18.0, -74.0, 2.2),
            (-176.0, 20.0, 1.7),
            (-40.0, 70.0, 1.8),
        ]
        .iter()
        .enumerate()
        {
            let tw = ((self.time * 1.8 + i as f32 * 1.7).sin() * 0.5 + 0.5).clamp(0.0, 1.0);
            let pos = rc + Vec2::new(*dx, *dy);
            let col = Color32::from_rgba_unmultiplied(255, 226, 156, (110.0 + 120.0 * tw) as u8);
            comp.circle_filled(pos, *size * (0.8 + 0.4 * tw), col);
            radial_glow(&comp, pos, size * 4.6, Color32::from_rgb(255, 214, 130), (46.0 * tw) as u8);
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(40));
    }

    /// One storefront card: preview, badges and a one-click Buy/Equip action.
    fn gloss_store_card(
        &mut self,
        ui: &mut egui::Ui,
        painter: &egui::Painter,
        rect: Rect,
        listing: &market::Listing,
        owned: bool,
        equipped: bool,
        coins: u64,
        uuid: &str,
        acts: &mut Vec<MarketAct>,
    ) {
        let ctx = ui.ctx().clone();
        let hovered = ui.rect_contains_pointer(rect);
        let hov = ctx.animate_bool_with_time(
            egui::Id::new(("store-card-h", listing.id)),
            hovered,
            0.14,
        );
        let card = rect.translate(Vec2::new(0.0, -2.0 * hov));
        if hov > 0.01 {
            painter.rect_filled(
                card.expand(1.5),
                Rounding::same(18.0),
                Color32::from_rgba_unmultiplied(124, 74, 248, (18.0 * hov) as u8),
            );
        }
        painter.rect_filled(
            card,
            Rounding::same(16.0),
            cx_mix(
                Color32::from_rgb(54, 21, 32),
                Color32::from_rgb(72, 29, 43),
                hov,
            ),
        );
        painter.rect_stroke(
            card,
            Rounding::same(16.0),
            Stroke::new(
                1.0,
                cx_mix(
                    Color32::from_rgba_unmultiplied(255, 255, 255, 16),
                    Color32::from_rgba_unmultiplied(176, 136, 255, 112),
                    hov,
                ),
            ),
        );

        // preview panel
        let prev = Rect::from_min_size(
            card.min + Vec2::new(8.0, 8.0),
            Vec2::new(card.width() - 16.0, 104.0),
        );
        let (glow_rgb, base_rgb) = store_palette(listing);
        let glow = Color32::from_rgb(glow_rgb.0, glow_rgb.1, glow_rgb.2);
        let base = Color32::from_rgb(base_rgb.0, base_rgb.1, base_rgb.2);
        rounded_gradient(
            painter,
            prev,
            12.0,
            cx_mix(base, glow, 0.30),
            Color32::from_rgb(36, 13, 22),
            false,
        );
        let pp = painter.with_clip_rect(prev);
        radial_glow(
            &pp,
            prev.center() + Vec2::new(0.0, 6.0),
            92.0,
            glow,
            (46.0 + 14.0 * hov) as u8,
        );
        pp.circle_stroke(
            prev.center() + Vec2::new(0.0, 2.0),
            40.0,
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 14)),
        );
        pp.circle_stroke(
            prev.center() + Vec2::new(0.0, 2.0),
            58.0,
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 8)),
        );
        pp.line_segment(
            [
                egui::pos2(prev.left() + 12.0, prev.bottom() - 0.5),
                egui::pos2(prev.right() - 12.0, prev.bottom() - 0.5),
            ],
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 12)),
        );
        painter.rect_stroke(
            prev,
            Rounding::same(12.0),
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 16)),
        );

        let name_l = listing.name.to_lowercase();
        let is_wing = is_wing_listing(listing);
        let is_pet = is_pet_listing(listing);
        let is_hat = is_hat_listing(listing);
        if is_wing {
            radial_glow(
                &pp,
                prev.center() + Vec2::new(0.0, 10.0),
                84.0,
                glow,
                44,
            );
            let feet = prev.center() + Vec2::new(0.0, 44.0);
            let size = 60.0;
            let shoulder = egui::pos2(feet.x, feet.y - size * 1.2 * 0.66);
            paint_hero_wings(&pp, shoulder + Vec2::new(0.0, 1.0), 0.74, &name_l, self.time);
            cx_skin_3d(
                &pp,
                feet,
                size,
                self.skin.as_ref(),
                self.head.as_ref(),
                -0.30 + (self.time * 0.45).sin() * 0.20,
                0.05,
                self.skin_slim,
            );
            ctx.request_repaint_after(std::time::Duration::from_millis(50));
        } else if is_pet {
            let pet_rect = Rect::from_center_size(prev.center(), Vec2::new(120.0, 170.0));
            preview_pet(&pp, pet_rect, &name_l, self.time);
            ctx.request_repaint_after(std::time::Duration::from_millis(50));
        } else if is_hat {
            let hat_rect = Rect::from_center_size(prev.center(), Vec2::new(128.0, 102.0));
            if let Some(tex) = self.market.listing_texture(&ctx, listing) {
                pp.image(tex.id(), hat_rect, uv_full(), Color32::WHITE);
            } else {
                pp.text(
                    hat_rect.center(),
                    Align2::CENTER_CENTER,
                    "HAT",
                    inter_semi(10.0),
                    alpha(TXT_LOW, 160),
                );
            }
        } else {
            // Animated filmstrip (or static half) hanging beside the player.
            let cape_center = prev.center() + Vec2::new(-34.0, 0.0);
            let cape_rect = Rect::from_center_size(cape_center, Vec2::new(42.0, 90.0));
            radial_glow(&pp, cape_center, 56.0, glow, 38);
            let mut animated = false;
            if let Some((tex, uv)) = self.market.listing_anim(&ctx, listing, self.time) {
                pp.image(tex.id(), cape_rect, uv, Color32::WHITE);
                animated = true;
            } else if let Some(tex) = self.market.listing_texture(&ctx, listing) {
                let half = Rect::from_min_max(egui::pos2(0.5, 0.0), egui::pos2(1.0, 1.0));
                pp.image(tex.id(), cape_rect, half, Color32::WHITE);
            } else {
                rounded_gradient(
                    &pp,
                    cape_rect,
                    4.0,
                    Color32::from_rgb(72, 30, 42),
                    Color32::from_rgb(44, 16, 25),
                    false,
                );
                pp.text(
                    cape_rect.center(),
                    Align2::CENTER_CENTER,
                    "PNG",
                    inter_semi(9.0),
                    alpha(TXT_LOW, 150),
                );
            }
            pp.rect_stroke(
                cape_rect.expand(2.0),
                Rounding::same(3.0),
                Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 18)),
            );
            let feet = prev.center() + Vec2::new(26.0, 46.0);
            cx_skin_3d(
                &pp,
                feet,
                52.0,
                self.skin.as_ref(),
                self.head.as_ref(),
                -0.30 + (self.time * 0.55).sin() * 0.22,
                0.05,
                self.skin_slim,
            );
            ctx.request_repaint_after(std::time::Duration::from_millis(if animated { 60 } else { 50 }));
        }

        // badges over the preview
        let kind_label = if is_hat {
            "HAT"
        } else if is_wing || is_pet {
            "3D"
        } else if name_l.contains(" hd") {
            "HD"
        } else {
            "CAPE"
        };
        let kf = inter_semi(8.8);
        let kw = cx_text_width(painter, kind_label, &kf) + 14.0;
        let krect = Rect::from_min_size(prev.min + Vec2::new(9.0, 9.0), Vec2::new(kw, 19.0));
        painter.rect_filled(
            krect,
            Rounding::same(6.0),
            Color32::from_rgba_unmultiplied(8, 6, 14, 176),
        );
        painter.rect_stroke(
            krect,
            Rounding::same(6.0),
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 28)),
        );
        painter.text(
            krect.center(),
            Align2::CENTER_CENTER,
            kind_label,
            kf,
            Color32::from_rgb(255, 236, 240),
        );
        if equipped || owned {
            let (label, fg, bgc, bd) = if equipped {
                (
                    "Equipped",
                    Color32::from_rgb(168, 244, 192),
                    Color32::from_rgba_unmultiplied(24, 92, 54, 190),
                    Color32::from_rgba_unmultiplied(82, 200, 122, 150),
                )
            } else {
                (
                    "Owned",
                    Color32::from_rgb(216, 194, 255),
                    Color32::from_rgba_unmultiplied(62, 36, 118, 190),
                    Color32::from_rgba_unmultiplied(160, 120, 255, 140),
                )
            };
            let bf = inter_semi(8.8);
            let bwid = cx_text_width(painter, label, &bf) + 16.0;
            let brect = Rect::from_min_size(
                egui::pos2(prev.right() - 9.0 - bwid, prev.top() + 9.0),
                Vec2::new(bwid, 19.0),
            );
            painter.rect_filled(brect, Rounding::same(9.5), bgc);
            painter.rect_stroke(brect, Rounding::same(9.5), Stroke::new(1.0, bd));
            if equipped {
                painter.circle_filled(
                    egui::pos2(brect.left() + 9.0, brect.center().y),
                    2.4,
                    fg,
                );
            }
            painter.text(
                egui::pos2(brect.center().x + if equipped { 3.0 } else { 0.0 }, brect.center().y),
                Align2::CENTER_CENTER,
                label,
                bf,
                fg,
            );
        }

        // info block + action button
        let btn_w = 104.0;
        let btn_h = 32.0;
        let btn = Rect::from_min_size(
            egui::pos2(card.right() - 12.0 - btn_w, card.bottom() - 12.0 - btn_h),
            Vec2::new(btn_w, btn_h),
        );
        let name_font = inter_semi(14.4);
        let name_avail = (btn.left() - 10.0 - (card.left() + 14.0)).max(60.0);
        painter.text(
            egui::pos2(card.left() + 14.0, prev.bottom() + 24.0),
            Align2::LEFT_CENTER,
            cx_truncate(painter, &listing.name, &name_font, name_avail),
            name_font,
            TXT_HI,
        );
        let desc = store_descriptor(listing);
        let desc_font = inter(11.6);
        painter.text(
            egui::pos2(card.left() + 14.0, prev.bottom() + 45.0),
            Align2::LEFT_CENTER,
            cx_truncate(painter, &desc, &desc_font, name_avail),
            desc_font,
            TXT_LOW,
        );

        let price = listing.price as u64;
        let short = coins < price && !owned;
        let hit = ui.interact(
            btn,
            egui::Id::new(("store-buy", listing.id)),
            if short && !equipped {
                Sense::hover()
            } else {
                Sense::click()
            },
        );
        let enabled = !short || owned || equipped;
        if hit.hovered() && enabled {
            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        let bh = ctx.animate_bool_with_time(
            hit.id.with("buy-h"),
            hit.hovered() && enabled,
            0.14,
        );
        let id = listing.id;
        if equipped {
            painter.rect_filled(
                btn,
                Rounding::same(10.0),
                cx_mix(
                    Color32::from_rgba_unmultiplied(255, 255, 255, 10),
                    Color32::from_rgba_unmultiplied(226, 72, 86, 70),
                    bh,
                ),
            );
            painter.rect_stroke(
                btn,
                Rounding::same(10.0),
                Stroke::new(
                    1.0,
                    cx_mix(
                        Color32::from_rgba_unmultiplied(255, 255, 255, 24),
                        Color32::from_rgba_unmultiplied(246, 124, 134, 130),
                        bh,
                    ),
                ),
            );
            painter.text(
                btn.center(),
                Align2::CENTER_CENTER,
                "Unequip",
                inter_semi(11.8),
                cx_mix(TXT_MID, Color32::WHITE, bh),
            );
            if hit.clicked() && !uuid.is_empty() {
                acts.push(MarketAct::Unequip(id));
            }
        } else if owned {
            painter.rect_filled(
                btn,
                Rounding::same(10.0),
                cx_mix(
                    Color32::from_rgba_unmultiplied(146, 96, 250, 42),
                    Color32::from_rgba_unmultiplied(156, 108, 255, 92),
                    bh,
                ),
            );
            painter.rect_stroke(
                btn,
                Rounding::same(10.0),
                Stroke::new(
                    1.0,
                    cx_mix(
                        Color32::from_rgba_unmultiplied(176, 140, 255, 104),
                        Color32::from_rgba_unmultiplied(206, 180, 255, 190),
                        bh,
                    ),
                ),
            );
            painter.text(
                btn.center(),
                Align2::CENTER_CENTER,
                "Equip",
                inter_semi(11.8),
                Color32::WHITE,
            );
            if hit.clicked() && !uuid.is_empty() {
                acts.push(MarketAct::Equip(id));
            }
        } else if short {
            painter.rect_filled(
                btn,
                Rounding::same(10.0),
                Color32::from_rgba_unmultiplied(255, 255, 255, 8),
            );
            painter.rect_stroke(
                btn,
                Rounding::same(10.0),
                Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 16)),
            );
            let label = fmt_store_num(price);
            let f = inter_semi(12.0);
            let tw = cx_text_width(painter, &label, &f);
            let gx = btn.center().x - (tw + 15.0) * 0.5;
            market_coin(painter, egui::pos2(gx + 7.0, btn.center().y), 6.8);
            painter.text(
                egui::pos2(gx + 18.0, btn.center().y),
                Align2::LEFT_CENTER,
                label,
                f,
                Color32::from_rgba_unmultiplied(238, 198, 104, 150),
            );
            let _ = hit.on_hover_text(format!(
                "Need {} more Noxil Coins",
                fmt_store_num(price - coins)
            ));
        } else {
            let from = cx_mix(
                Color32::from_rgb(162, 100, 255),
                Color32::from_rgb(186, 132, 255),
                bh,
            );
            let to = cx_mix(
                Color32::from_rgb(112, 48, 244),
                Color32::from_rgb(132, 62, 250),
                bh,
            );
            rounded_gradient(painter, btn, 10.0, from, to, false);
            rounded_gradient(
                painter,
                Rect::from_min_size(btn.min, Vec2::new(btn.width(), btn.height() * 0.5)),
                10.0,
                Color32::from_rgba_unmultiplied(255, 255, 255, 26),
                Color32::from_rgba_unmultiplied(255, 255, 255, 0),
                false,
            );
            painter.rect_stroke(
                btn,
                Rounding::same(10.0),
                Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 46)),
            );
            if price == 0 {
                painter.text(
                    btn.center(),
                    Align2::CENTER_CENTER,
                    "Get · Free",
                    inter_semi(11.8),
                    Color32::WHITE,
                );
            } else {
                let label = fmt_store_num(price);
                let f = inter_semi(12.0);
                let tw = cx_text_width(painter, &label, &f);
                let gx = btn.center().x - (tw + 15.0) * 0.5;
                market_coin(painter, egui::pos2(gx + 7.0, btn.center().y), 6.8);
                painter.text(
                    egui::pos2(gx + 18.0, btn.center().y),
                    Align2::LEFT_CENTER,
                    label,
                    f,
                    Color32::WHITE,
                );
            }
            if hit.clicked() && !uuid.is_empty() {
                acts.push(MarketAct::Buy(id));
            }
        }
    }

    /// Skins tab of the Store: upload, live preview and link / player fetch.
    fn store_skins(&mut self, ui: &mut egui::Ui, content: Rect) {
        let p = ui.painter().with_clip_rect(content);
        let top = content.top() + 2.0;
        let gap = 14.0;
        let full_w = content.width();
        let upload_w = 224.0;
        let preview_w = 306.0;
        let src_w = (full_w - upload_w - preview_w - gap * 2.0).max(300.0);
        let card_h = 252.0;
        let upload = Rect::from_min_size(content.min + Vec2::new(0.0, 2.0), Vec2::new(upload_w, card_h));
        let preview = Rect::from_min_size(
            egui::pos2(upload.right() + gap, top),
            Vec2::new(preview_w, card_h),
        );
        let src = Rect::from_min_size(
            egui::pos2(preview.right() + gap, top),
            Vec2::new(src_w, card_h),
        );
        for card in [upload, preview, src] {
            rounded_gradient(
                &p,
                card,
                16.0,
                Color32::from_rgb(24, 19, 38),
                Color32::from_rgb(16, 13, 26),
                false,
            );
            p.rect_stroke(
                card,
                Rounding::same(16.0),
                Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 18)),
            );
        }

        // ---- upload card ---------------------------------------------------
        let ux = upload.left() + 16.0;
        p.text(
            egui::pos2(ux, upload.top() + 26.0),
            Align2::LEFT_CENTER,
            "Custom skin",
            inter_semi(15.5),
            TXT_HI,
        );
        p.text(
            egui::pos2(ux, upload.top() + 47.0),
            Align2::LEFT_CENTER,
            "PNG · 64×32 · 64×64 · 128×128",
            inter(11.0),
            TXT_LOW,
        );
        let tile = Rect::from_min_size(
            egui::pos2(upload.left() + 14.0, upload.top() + 64.0),
            Vec2::new(upload.width() - 28.0, 104.0),
        );
        rounded_gradient(
            &p,
            tile,
            12.0,
            Color32::from_rgba_unmultiplied(44, 31, 78, 190),
            Color32::from_rgba_unmultiplied(20, 15, 34, 210),
            false,
        );
        p.rect_stroke(
            tile,
            Rounding::same(12.0),
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(172, 132, 255, 96)),
        );
        let plus_c = tile.center() - Vec2::new(0.0, 12.0);
        p.circle_filled(plus_c, 18.0, Color32::from_rgba_unmultiplied(162, 112, 255, 52));
        p.circle_stroke(
            plus_c,
            18.0,
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(190, 156, 255, 120)),
        );
        let pc_stroke = Stroke::new(2.0, Color32::WHITE);
        p.line_segment(
            [plus_c - Vec2::new(6.0, 0.0), plus_c + Vec2::new(6.0, 0.0)],
            pc_stroke,
        );
        p.line_segment(
            [plus_c - Vec2::new(0.0, 6.0), plus_c + Vec2::new(0.0, 6.0)],
            pc_stroke,
        );
        p.text(
            egui::pos2(tile.center().x, tile.bottom() - 20.0),
            Align2::CENTER_CENTER,
            "Drop or choose a skin file",
            inter_med(11.4),
            Color32::from_rgb(214, 200, 244),
        );
        let choose = Rect::from_min_size(
            egui::pos2(upload.left() + 14.0, upload.top() + 184.0),
            Vec2::new(upload.width() - 28.0, 36.0),
        );
        let chit = ui.interact(choose, egui::Id::new("store-choose-skin"), Sense::click());
        if chit.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        let chov = ui.ctx().animate_bool_with_time(
            egui::Id::new("store-choose-skin-h"),
            chit.hovered(),
            0.13,
        );
        rounded_gradient(
            &p,
            choose,
            11.0,
            cx_mix(Color32::from_rgb(162, 100, 255), Color32::from_rgb(186, 132, 255), chov),
            cx_mix(Color32::from_rgb(112, 48, 244), Color32::from_rgb(132, 62, 250), chov),
            false,
        );
        rounded_gradient(
            &p,
            Rect::from_min_size(choose.min, Vec2::new(choose.width(), choose.height() * 0.5)),
            11.0,
            Color32::from_rgba_unmultiplied(255, 255, 255, 26),
            Color32::from_rgba_unmultiplied(255, 255, 255, 0),
            false,
        );
        p.rect_stroke(
            choose,
            Rounding::same(11.0),
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 46)),
        );
        p.text(
            choose.center(),
            Align2::CENTER_CENTER,
            "Choose file",
            inter_semi(12.4),
            Color32::WHITE,
        );
        if chit.clicked() {
            self.pick_skin();
        }
        p.text(
            egui::pos2(upload.center().x, upload.bottom() - 15.0),
            Align2::CENTER_CENTER,
            "Applies at once and is saved on this PC",
            inter(10.2),
            alpha(TXT_LOW, 200),
        );

        // ---- preview card --------------------------------------------------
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
        p.text(
            egui::pos2(preview.left() + 18.0, preview.top() + 26.0),
            Align2::LEFT_CENTER,
            "Live preview",
            inter_semi(15.5),
            TXT_HI,
        );
        p.text(
            egui::pos2(preview.left() + 18.0, preview.top() + 47.0),
            Align2::LEFT_CENTER,
            format!(
                "{} · {} model",
                account_name,
                if self.skin_slim { "Slim" } else { "Classic" }
            ),
            inter(11.0),
            TXT_LOW,
        );
        let live_badge = Rect::from_min_size(
            egui::pos2(preview.right() - 64.0, preview.top() + 17.0),
            Vec2::new(48.0, 20.0),
        );
        p.rect_filled(
            live_badge,
            Rounding::same(10.0),
            Color32::from_rgba_unmultiplied(30, 92, 58, 150),
        );
        p.circle_filled(
            egui::pos2(live_badge.left() + 11.0, live_badge.center().y),
            2.6,
            Color32::from_rgb(92, 224, 140),
        );
        p.text(
            egui::pos2(live_badge.left() + 18.0, live_badge.center().y),
            Align2::LEFT_CENTER,
            "LIVE",
            inter_semi(8.8),
            Color32::from_rgb(158, 240, 188),
        );
        let feet = egui::pos2(preview.center().x, preview.bottom() - 20.0);
        let pp = p.with_clip_rect(preview);
        radial_glow(
            &pp,
            feet - Vec2::new(0.0, 6.0),
            124.0,
            Color32::from_rgb(128, 74, 246),
            50,
        );
        radial_glow(
            &pp,
            feet + Vec2::new(28.0, -2.0),
            70.0,
            Color32::from_rgb(250, 176, 84),
            26,
        );
        cx_skin_3d(
            &pp,
            feet,
            132.0,
            self.skin.as_ref(),
            self.head.as_ref(),
            -0.30 + (self.time * 0.6).sin() * 0.20,
            0.05,
            self.skin_slim,
        );
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(50));

        // ---- link / player card -------------------------------------------
        let sx = src.left() + 18.0;
        p.text(
            egui::pos2(sx, src.top() + 26.0),
            Align2::LEFT_CENTER,
            "Skin from a link or player name",
            inter_semi(15.5),
            TXT_HI,
        );
        p.text(
            egui::pos2(sx, src.top() + 47.0),
            Align2::LEFT_CENTER,
            "We download the PNG, apply it and store it locally.",
            inter(11.0),
            TXT_LOW,
        );
        let col_gap = 14.0;
        let col_w = ((src.width() - 36.0 - col_gap) * 0.5).max(120.0);
        let lx = src.left() + 18.0;
        let rx = lx + col_w + col_gap;
        let label_f = inter_med(11.4);
        p.text(
            egui::pos2(lx, src.top() + 82.0),
            Align2::LEFT_CENTER,
            "Skin link (PNG URL)",
            label_f.clone(),
            TXT_MID,
        );
        p.text(
            egui::pos2(rx, src.top() + 82.0),
            Align2::LEFT_CENTER,
            "Player name",
            label_f,
            TXT_MID,
        );

        let url_rect = Rect::from_min_size(egui::pos2(lx, src.top() + 92.0), Vec2::new(col_w, 34.0));
        let name_rect =
            Rect::from_min_size(egui::pos2(rx, src.top() + 92.0), Vec2::new(col_w, 34.0));
        for r in [url_rect, name_rect] {
            p.rect_filled(
                r,
                Rounding::same(9.0),
                Color32::from_rgba_unmultiplied(10, 8, 18, 220),
            );
            p.rect_stroke(
                r,
                Rounding::same(9.0),
                Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 26)),
            );
        }
        ui.scope_builder(egui::UiBuilder::new().max_rect(url_rect), |ui| {
            ui.put(
                url_rect,
                egui::TextEdit::singleline(&mut self.skin_link_input)
                    .hint_text("https://.../skin.png")
                    .frame(false)
                    .margin(egui::Margin::symmetric(10.0, 8.0)),
            );
        });
        ui.scope_builder(egui::UiBuilder::new().max_rect(name_rect), |ui| {
            ui.put(
                name_rect,
                egui::TextEdit::singleline(&mut self.skin_name_input)
                    .hint_text("Notch")
                    .frame(false)
                    .margin(egui::Margin::symmetric(10.0, 8.0)),
            );
        });

        let load_link = Rect::from_min_size(
            egui::pos2(lx, src.top() + 136.0),
            Vec2::new(col_w, 36.0),
        );
        let load_name = Rect::from_min_size(
            egui::pos2(rx, src.top() + 136.0),
            Vec2::new(col_w, 36.0),
        );
        for (r, id, label, primary) in [
            (load_link, "store-load-link", "Load from link", true),
            (load_name, "store-load-name", "Load player", false),
        ] {
            let hit = ui.interact(r, egui::Id::new(id), Sense::click());
            if hit.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            let hv = ui.ctx().animate_bool_with_time(
                egui::Id::new((id, "h")),
                hit.hovered(),
                0.13,
            );
            if primary {
                rounded_gradient(
                    &p,
                    r,
                    11.0,
                    cx_mix(Color32::from_rgb(162, 100, 255), Color32::from_rgb(186, 132, 255), hv),
                    cx_mix(Color32::from_rgb(112, 48, 244), Color32::from_rgb(132, 62, 250), hv),
                    false,
                );
                p.rect_stroke(
                    r,
                    Rounding::same(11.0),
                    Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 44)),
                );
                p.text(r.center(), Align2::CENTER_CENTER, label, inter_semi(12.2), Color32::WHITE);
            } else {
                p.rect_filled(
                    r,
                    Rounding::same(11.0),
                    cx_mix(
                        Color32::from_rgba_unmultiplied(255, 255, 255, 12),
                        Color32::from_rgba_unmultiplied(255, 255, 255, 28),
                        hv,
                    ),
                );
                p.rect_stroke(
                    r,
                    Rounding::same(11.0),
                    Stroke::new(
                        1.0,
                        cx_mix(
                            Color32::from_rgba_unmultiplied(255, 255, 255, 28),
                            Color32::from_rgba_unmultiplied(214, 190, 255, 108),
                            hv,
                        ),
                    ),
                );
                p.text(
                    r.center(),
                    Align2::CENTER_CENTER,
                    label,
                    inter_semi(12.2),
                    Color32::from_rgb(244, 241, 251),
                );
            }
            if hit.clicked() {
                if primary {
                    self.load_skin_from_link();
                } else {
                    self.load_skin_from_name();
                }
            }
        }
        p.line_segment(
            [
                egui::pos2(src.left() + 18.0, src.top() + 190.0),
                egui::pos2(src.right() - 18.0, src.top() + 190.0),
            ],
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 12)),
        );
        p.text(
            egui::pos2(sx, src.top() + 212.0),
            Align2::LEFT_CENTER,
            "Applies at once and is saved on this PC.",
            inter(11.0),
            TXT_LOW,
        );
        p.text(
            egui::pos2(sx, src.top() + 230.0),
            Align2::LEFT_CENTER,
            "Supports classic and slim skins up to 128×128.",
            inter(11.0),
            alpha(TXT_LOW, 190),
        );
    }

    fn looks_empty_state(&self, ui: &mut egui::Ui, title: &str, subtitle: &str) {
        let w = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 150.0), Sense::hover());
        let p = ui.painter().with_clip_rect(rect);
        p.rect_filled(rect, Rounding::same(12.0), Color32::from_rgb(17, 15, 26));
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
    // ============================================================ cookie shell
    fn cookie_name(&self) -> String {
        self.session
            .as_ref()
            .map(|s| s.username.clone())
            .filter(|n| !n.trim().is_empty())
            .unwrap_or_else(|| {
                if self.config.username.trim().is_empty() {
                    "Player".to_string()
                } else {
                    self.config.username.clone()
                }
            })
    }

    /// Full-window animated rose glass backdrop: a per-vertex gradient mesh
    /// (smooth, never banded) with soft glows that drift slowly over time.
    fn cookie_backdrop(&self, ui: &mut egui::Ui, rect: Rect) {
        let painter = ui.painter().with_clip_rect(rect);
        let r = 26.0f32;
        let t = self.time;
        let w = rect.width();
        let h = rect.height();
        let l = rect.left();
        let tp = rect.top();
        let cx = rect.center().x;
        let cy = rect.center().y;
        let br = rect.right();
        let bt = rect.bottom();

        // drifting glow sources: (x, y, radius, rgb, strength)
        let glows: [(f32, f32, f32, (f32, f32, f32), f32); 7] = [
            (
                cx - w * 0.06 + (t * 0.23).sin() * w * 0.045,
                cy - h * 0.05 + (t * 0.19).cos() * h * 0.055,
                w * 0.60,
                (242.0, 74.0, 116.0),
                0.92,
            ),
            (
                l + w * (0.16 + 0.055 * (t * 0.27).sin()),
                bt - h * (0.20 + 0.055 * (t * 0.21).cos()),
                w * 0.42,
                (255.0, 142.0, 140.0),
                0.60,
            ),
            (
                br - w * (0.16 + 0.045 * (t * 0.17 + 1.0).sin()),
                tp + h * (0.36 + 0.055 * (t * 0.25).cos()),
                w * 0.44,
                (182.0, 46.0, 128.0),
                0.72,
            ),
            (
                l + w * (0.22 + 0.05 * (t * 0.20 + 2.0).cos()),
                tp + h * (0.12 + 0.035 * (t * 0.31).sin()),
                w * 0.32,
                (255.0, 176.0, 196.0),
                0.40,
            ),
            (
                br - w * (0.10 + 0.04 * (t * 0.24).sin()),
                bt - h * (0.12 + 0.04 * (t * 0.18).cos()),
                w * 0.28,
                (255.0, 150.0, 122.0),
                0.34,
            ),
            (
                cx + (t * 0.14).sin() * w * 0.03,
                bt + h * 0.03,
                w * 0.58,
                (22.0, 4.0, 12.0),
                0.72,
            ),
            (
                cx + (t * 0.11).cos() * w * 0.04,
                tp - h * 0.04,
                w * 0.50,
                (30.0, 6.0, 16.0),
                0.55,
            ),
        ];

        let nx = 58usize;
        let ny = 40usize;
        let mut mesh = egui::Mesh::default();
        for iy in 0..=ny {
            let fy = iy as f32 / ny as f32;
            for ix in 0..=nx {
                let fx = ix as f32 / nx as f32;
                // project the sample into the rounded window shape so the
                // mesh silhouette is exactly the rounded glass
                let sx0 = l + fx * w;
                let sy0 = tp + fy * h;
                let qx = sx0.clamp(l + r, br - r);
                let qy = sy0.clamp(tp + r, bt - r);
                let dx = sx0 - qx;
                let dy = sy0 - qy;
                let dist = (dx * dx + dy * dy).sqrt();
                let p = if dist > r {
                    egui::pos2(qx + dx / dist * r, qy + dy / dist * r)
                } else {
                    egui::pos2(sx0, sy0)
                };
                // base vertical gradient (warm plum -> deep wine)
                let g = ((p.y - tp) / h).clamp(0.0, 1.0);
                let mut c = [
                    104.0 + (38.0 - 104.0) * g,
                    26.0 + (8.0 - 26.0) * g,
                    50.0 + (22.0 - 50.0) * g,
                ];
                for (gx, gy, gr, gc, gs) in glows.iter() {
                    let dd = ((p.x - gx) * (p.x - gx) + (p.y - gy) * (p.y - gy)).sqrt() / *gr;
                    if dd >= 1.0 {
                        continue;
                    }
                    let q = 1.0 - dd;
                    let f = q * q * (3.0 - 2.0 * q) * gs;
                    c[0] += (gc.0 - c[0]) * f;
                    c[1] += (gc.1 - c[1]) * f;
                    c[2] += (gc.2 - c[2]) * f;
                }
                let color = Color32::from_rgb(
                    c[0].clamp(0.0, 255.0) as u8,
                    c[1].clamp(0.0, 255.0) as u8,
                    c[2].clamp(0.0, 255.0) as u8,
                );
                mesh.colored_vertex(p, color);
            }
        }
        let row = nx + 1;
        for iy in 0..ny {
            for ix in 0..nx {
                let i0 = (iy * row + ix) as u32;
                let i1 = i0 + 1;
                let i2 = i0 + row as u32;
                let i3 = i2 + 1;
                mesh.add_triangle(i0, i1, i2);
                mesh.add_triangle(i1, i3, i2);
            }
        }
        painter.add(egui::Shape::mesh(mesh));

        // soft floating light dots drifting upward
        for i in 0..9 {
            let fi = i as f32;
            let speed = 0.020 + 0.012 * ((fi * 0.31) % 1.0);
            let prog = (fi * 0.137 + 0.11 + t * speed) % 1.0;
            let fx = 0.10 + 0.80 * ((fi * 0.618 + 0.23) % 1.0) + 0.02 * (t * 0.5 + fi).sin();
            let p = egui::pos2(l + w * fx, bt - h * (0.08 + 0.80 * prog));
            let fade = (prog * 6.0).min(1.0) * ((1.0 - prog) * 4.0).min(1.0);
            let rad = 5.0 + 6.0 * ((fi * 0.43 + 0.15) % 1.0);
            radial_glow(&painter, p, rad * 2.6, Color32::from_rgb(255, 196, 212), (26.0 * fade) as u8);
            painter.circle_filled(p, rad * 0.42, Color32::from_rgba_unmultiplied(255, 226, 234, (72.0 * fade) as u8));
        }

        // glass edge: crisp rim + soft top sheen
        rounded_gradient(
            &painter,
            Rect::from_min_size(egui::pos2(rect.left() + 2.0, rect.top() + 2.0), Vec2::new(w - 4.0, h * 0.30)),
            r,
            Color32::from_rgba_unmultiplied(255, 240, 244, 26),
            Color32::from_rgba_unmultiplied(255, 240, 244, 0),
            false,
        );
        painter.rect_stroke(
            rect.shrink(0.75),
            Rounding::same(r - 0.75),
            Stroke::new(1.5, Color32::from_rgba_unmultiplied(255, 206, 220, 64)),
        );
        painter.rect_stroke(
            rect.shrink(2.2),
            Rounding::same(r - 2.2),
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(80, 18, 34, 80)),
        );
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(16));
    }

    /// Drag strip + round minimize and close buttons in the top-right corner.
    fn cookie_window_controls(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let painter = ui.painter().with_clip_rect(rect);
        let ctx = ui.ctx().clone();
        let drag = ui.interact(
            Rect::from_min_size(rect.min, Vec2::new(rect.width() - 120.0, 64.0)),
            egui::Id::new("cookie-drag"),
            Sense::drag(),
        );
        if drag.drag_started() {
            ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
        }
        let cy = rect.top() + 26.0;
        let min_c = egui::pos2(rect.right() - 76.0, cy);
        let cls_c = egui::pos2(rect.right() - 40.0, cy);
        let mh = ui
            .interact(Rect::from_center_size(min_c, Vec2::splat(30.0)), egui::Id::new("cookie-min"), Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        let ch = ui
            .interact(Rect::from_center_size(cls_c, Vec2::splat(30.0)), egui::Id::new("cookie-close"), Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        let ma = ctx.animate_bool_with_time(egui::Id::new("cookie-min-h"), mh.hovered(), 0.12);
        let ca = ctx.animate_bool_with_time(egui::Id::new("cookie-close-h"), ch.hovered(), 0.12);
        if ma > 0.01 {
            painter.circle_filled(min_c, 14.0, Color32::from_rgba_unmultiplied(255, 200, 210, (34.0 * ma) as u8));
        }
        if ca > 0.01 {
            painter.circle_filled(cls_c, 14.0, Color32::from_rgba_unmultiplied(255, 200, 210, (44.0 * ca) as u8));
        }
        let ic = Color32::from_rgb(255, 228, 234);
        painter.line_segment([min_c + Vec2::new(-8.0, 0.0), min_c + Vec2::new(8.0, 0.0)], Stroke::new(2.0, ic));
        painter.line_segment([cls_c + Vec2::new(-7.0, -7.0), cls_c + Vec2::new(7.0, 7.0)], Stroke::new(2.0, ic));
        painter.line_segment([cls_c + Vec2::new(7.0, -7.0), cls_c + Vec2::new(-7.0, 7.0)], Stroke::new(2.0, ic));
        if mh.clicked() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
        }
        if ch.clicked() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    pub(super) fn cookie_shell(&mut self, ui: &mut egui::Ui, rect: Rect) {
        self.clean_shell(ui, rect);
    }

    /// Floating bottom pill navigation: Home / Locker / Settings, with a sliding
    /// rose gradient pill and painted icons.
    fn cookie_nav(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let ctx = ui.ctx().clone();
        let painter = ui.painter().with_clip_rect(rect);
        let items: [(Page, &str); 3] = [
            (Page::Home, "Home"),
            (Page::Looks, "Locker"),
            (Page::Settings, "Settings"),
        ];
        let pw = 116.0f32;
        let gap = 6.0f32;
        let h = 54.0f32;
        let inner_h = h - 12.0f32;
        let total = pw * 3.0 + gap * 2.0 + 16.0;
        let bar = Rect::from_min_size(
            egui::pos2(rect.center().x - total * 0.5, rect.bottom() - h - 22.0),
            Vec2::new(total, h),
        );
        radial_glow(&painter, bar.center() + Vec2::new(0.0, 10.0), total * 0.42, Color32::from_rgb(30, 6, 14), 110);
        rounded_gradient(
            &painter,
            bar,
            h * 0.5,
            Color32::from_rgba_unmultiplied(98, 34, 50, 190),
            Color32::from_rgba_unmultiplied(58, 18, 30, 190),
            false,
        );
        rounded_gradient(
            &painter,
            Rect::from_min_size(bar.min + Vec2::new(10.0, 1.5), Vec2::new(bar.width() - 20.0, h * 0.42)),
            h * 0.40,
            Color32::from_rgba_unmultiplied(255, 226, 234, 26),
            Color32::from_rgba_unmultiplied(255, 226, 234, 0),
            false,
        );
        painter.rect_stroke(
            bar,
            Rounding::same(h * 0.5),
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 200, 214, 64)),
        );
        let idx_f = match self.page {
            Page::Home => 0.0,
            Page::Looks | Page::Market => 1.0,
            Page::Settings => 2.0,
            _ => 0.0,
        };
        let k = ctx.animate_value_with_time(egui::Id::new("cookie-nav-k"), idx_f, 0.20);
        let pill = Rect::from_min_size(
            egui::pos2(bar.left() + 8.0 + k * (pw + gap), bar.top() + 6.0),
            Vec2::new(pw, inner_h),
        );
        radial_glow(&painter, pill.center(), pw * 0.62, Color32::from_rgb(255, 96, 140), 70);
        rounded_gradient(
            &painter,
            pill,
            inner_h * 0.5,
            Color32::from_rgb(255, 152, 180),
            Color32::from_rgb(255, 78, 130),
            false,
        );
        rounded_gradient(
            &painter,
            Rect::from_min_size(pill.min + Vec2::new(6.0, 1.5), Vec2::new(pill.width() - 12.0, inner_h * 0.46)),
            inner_h * 0.42,
            Color32::from_rgba_unmultiplied(255, 255, 255, 60),
            Color32::from_rgba_unmultiplied(255, 255, 255, 0),
            false,
        );
        painter.rect_stroke(
            pill,
            Rounding::same(inner_h * 0.5),
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 70)),
        );

        let mut target: Option<Page> = None;
        for (i, (page, label)) in items.iter().enumerate() {
            let r = Rect::from_min_size(
                egui::pos2(bar.left() + 8.0 + i as f32 * (pw + gap), bar.top() + 6.0),
                Vec2::new(pw, inner_h),
            );
            let active = self.page == *page || (*page == Page::Looks && self.page == Page::Market);
            let hit = ui
                .interact(r, egui::Id::new(("cookie-nav", i)), Sense::click())
                .on_hover_cursor(egui::CursorIcon::PointingHand);
            let hov = ctx.animate_bool_with_time(egui::Id::new(("cookie-nav-h", i)), hit.hovered(), 0.14);
            let lf = inter_semi(13.2);
            let lw = cx_text_width(&painter, label, &lf);
            let iw = 16.0f32;
            let gap2 = 7.0f32;
            let group = iw + gap2 + lw;
            let x0 = r.center().x - group * 0.5;
            let col = if active {
                Color32::WHITE
            } else {
                cx_mix(Color32::from_rgb(255, 214, 222), Color32::WHITE, hov)
            };
            if hov > 0.01 && !active {
                painter.rect_filled(
                    r,
                    Rounding::same(inner_h * 0.5),
                    Color32::from_rgba_unmultiplied(255, 200, 210, (26.0 * hov) as u8),
                );
            }
            cookie_nav_icon(&painter, i, egui::pos2(x0 + iw * 0.5, r.center().y), col, 6.2);
            if active {
                painter.text(
                    egui::pos2(x0 + iw + gap2 + 0.7, r.center().y + 1.2),
                    Align2::LEFT_CENTER,
                    *label,
                    lf.clone(),
                    Color32::from_rgba_unmultiplied(140, 24, 60, 90),
                );
            }
            painter.text(
                egui::pos2(x0 + iw + gap2, r.center().y),
                Align2::LEFT_CENTER,
                *label,
                lf,
                col,
            );
            if hit.clicked() {
                target = Some(*page);
            }
        }
        if let Some(page) = target {
            if self.page != page {
                self.go(page);
            }
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(16));
    }

    /// 3D player character, equipped pet and floating name pill.
    fn cookie_player(&mut self, ui: &mut egui::Ui, rect: Rect, center: egui::Pos2, size: f32) {
        let ctx = ui.ctx().clone();
        let painter = ui.painter().with_clip_rect(rect);
        self.load_slots();
        // the character stands still; dragging rotates it around its vertical axis
        let feet = egui::pos2(center.x, center.y + size * 0.5);
        radial_glow(
            &painter,
            feet - Vec2::new(0.0, size * 0.5),
            size * 1.0,
            Color32::from_rgb(255, 110, 146),
            52,
        );
        let pet_name = self
            .market
            .state
            .as_ref()
            .and_then(|s| {
                let id = self.market.slot_pet?;
                s.listings.iter().find(|l| l.id == id).map(|l| l.name.to_lowercase())
            })
            .unwrap_or_else(|| "kitty".to_string());
        let pet_rect = Rect::from_center_size(
            egui::pos2(feet.x - size * 0.34, feet.y - size * 0.22),
            Vec2::splat(size * 0.56),
        );
        preview_pet(&painter, pet_rect, &pet_name, self.time);

        // drag handle: rotate the character horizontally
        let drag_area = Rect::from_min_max(
            egui::pos2(center.x - size * 0.46, center.y - size * 0.56),
            egui::pos2(center.x + size * 0.46, feet.y + 6.0),
        );
        let rot = ui.interact(drag_area, egui::Id::new("cookie-skin-drag"), Sense::drag());
        if rot.dragged() {
            self.cookie_yaw += rot.drag_delta().x * 0.012;
            ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
        } else if rot.hovered() {
            ctx.set_cursor_icon(egui::CursorIcon::Grab);
        }
        cx_skin_3d(
            &painter,
            feet,
            size,
            self.skin.as_ref(),
            self.head.as_ref(),
            self.cookie_yaw,
            0.06,
            self.skin_slim,
        );

        // name pill, exactly centered over the character: [name] + coin
        let name = self.cookie_name();
        let nf = inter_semi(11.6);
        let tw = cx_text_width(&painter, &name, &nf);
        let coin_r = 5.5f32;
        let gap = 7.0f32;
        let group_w = tw + gap + coin_r * 2.0;
        let pill_w = group_w + 34.0;
        let head_top = feet.y - size * 1.20;
        let pill = Rect::from_min_size(
            egui::pos2(center.x - pill_w * 0.5, head_top - 38.0),
            Vec2::new(pill_w, 26.0),
        );
        radial_glow(
            &painter,
            pill.center() + Vec2::new(0.0, 4.0),
            pill_w * 0.7,
            Color32::from_rgb(20, 4, 12),
            70,
        );
        rounded_gradient(
            &painter,
            pill,
            13.0,
            Color32::from_rgba_unmultiplied(118, 38, 60, 220),
            Color32::from_rgba_unmultiplied(62, 18, 34, 220),
            false,
        );
        rounded_gradient(
            &painter,
            Rect::from_min_size(pill.min + Vec2::new(4.0, 1.5), Vec2::new(pill.width() - 8.0, 10.0)),
            6.0,
            Color32::from_rgba_unmultiplied(255, 230, 238, 34),
            Color32::from_rgba_unmultiplied(255, 230, 238, 0),
            false,
        );
        painter.rect_stroke(
            pill,
            Rounding::same(13.0),
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 196, 212, 70)),
        );
        let text_left = pill.center().x - group_w * 0.5;
        painter.text(
            egui::pos2(text_left, pill.center().y),
            Align2::LEFT_CENTER,
            &name,
            nf,
            Color32::from_rgb(255, 246, 248),
        );
        market_coin(&painter, egui::pos2(text_left + tw + gap + coin_r, pill.center().y), coin_r);

        // small hint under the feet
        painter.text(
            egui::pos2(center.x, feet.y + 22.0),
            Align2::CENTER_CENTER,
            "drag to rotate",
            inter_med(10.0),
            Color32::from_rgba_unmultiplied(255, 224, 232, 110),
        );
        ctx.request_repaint_after(std::time::Duration::from_millis(16));
    }

    /// Home: centered pink title, big pink Launch pill, Java/Bedrock arrows and the player.
    fn cookie_home(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let ctx = ui.ctx().clone();
        self.ensure_home_art(&ctx);
        let painter = ui.painter().with_clip_rect(rect);
        let enter = cx_ease(self.page_enter.clamp(0.0, 1.0));
        let slide = (1.0 - enter) * 16.0;
        let ready = self.time > 0.8;
        let center_x = rect.center().x - rect.width() * 0.07;
        let name = self.cookie_name();

        // big pink title with soft glow and dark shadow
        let title_font = inter_bold(54.0);
        let ty = rect.center().y - 124.0 + slide;
        radial_glow(
            &painter,
            egui::pos2(center_x, ty),
            280.0,
            Color32::from_rgb(255, 122, 162),
            (36.0 + 8.0 * (self.time * 1.3).sin()) as u8,
        );
        painter.text(
            egui::pos2(center_x + 1.0, ty + 3.0),
            Align2::CENTER_CENTER,
            &name,
            title_font.clone(),
            Color32::from_rgba_unmultiplied(60, 10, 24, 140),
        );
        painter.text(
            egui::pos2(center_x, ty),
            Align2::CENTER_CENTER,
            &name,
            title_font,
            Color32::from_rgb(255, 130, 162),
        );

        // ---- Launch pill ----
        let running = self.game_alive();
        let launching = self.launching.load(std::sync::atomic::Ordering::Relaxed);
        let bw = 300.0f32;
        let bh = 74.0f32;
        let launch = Rect::from_min_size(
            egui::pos2(center_x - bw * 0.5, rect.center().y - 44.0 + slide),
            Vec2::new(bw, bh),
        );
        let hit = ui
            .interact(launch, egui::Id::new("cookie-launch"), Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        let hover = ctx.animate_bool_with_time(egui::Id::new("cookie-launch-h"), hit.hovered(), 0.16);
        let pressed = hit.is_pointer_button_down_on();
        let br = launch.translate(Vec2::new(0.0, if pressed { 3.0 } else { -2.5 * hover }));
        // soft dark drop shadow + pink halo
        radial_glow(
            &painter,
            br.center() + Vec2::new(0.0, bh * 0.44),
            bw * 0.58,
            Color32::from_rgb(10, 2, 6),
            (120.0 + 20.0 * hover) as u8,
        );
        radial_glow(
            &painter,
            br.center() + Vec2::new(0.0, 12.0),
            bw * 0.62,
            if running {
                Color32::from_rgb(226, 52, 62)
            } else {
                Color32::from_rgb(255, 88, 136)
            },
            (92.0 + 34.0 * hover + 8.0 * (self.time * 2.2).sin()) as u8,
        );
        let (tc, mc, bc) = if running {
            (
                cx_mix(Color32::from_rgb(255, 152, 158), Color32::from_rgb(255, 176, 180), hover),
                cx_mix(Color32::from_rgb(240, 82, 90), Color32::from_rgb(252, 104, 112), hover),
                cx_mix(Color32::from_rgb(188, 36, 50), Color32::from_rgb(214, 52, 64), hover),
            )
        } else {
            (
                cx_mix(Color32::from_rgb(255, 198, 216), Color32::from_rgb(255, 220, 232), hover),
                cx_mix(Color32::from_rgb(255, 92, 146), Color32::from_rgb(255, 126, 170), hover),
                cx_mix(Color32::from_rgb(214, 32, 98), Color32::from_rgb(238, 62, 122), hover),
            )
        };
        rounded_gradient3(&painter, br, bh * 0.5, tc, mc, bc);
        // glossy top shine
        rounded_gradient(
            &painter,
            Rect::from_min_size(br.min + Vec2::new(5.0, 2.5), Vec2::new(br.width() - 10.0, br.height() * 0.46)),
            bh * 0.42,
            Color32::from_rgba_unmultiplied(255, 255, 255, 96),
            Color32::from_rgba_unmultiplied(255, 255, 255, 0),
            false,
        );
        // animated shine that sweeps across the pill
        {
            let phase = (self.time * 0.42) % 1.0;
            let sx = br.left() - 70.0 + phase * (br.width() + 140.0);
            let clip = painter.with_clip_rect(br);
            radial_glow(&clip, egui::pos2(sx, br.center().y - bh * 0.10), 34.0, Color32::WHITE, 46);
            radial_glow(&clip, egui::pos2(sx + 16.0, br.center().y - bh * 0.06), 22.0, Color32::WHITE, 30);
        }
        painter.rect_stroke(
            br,
            Rounding::same(bh * 0.5),
            Stroke::new(1.4, Color32::from_rgba_unmultiplied(255, 255, 255, 96)),
        );
        painter.rect_stroke(
            br.shrink(2.2),
            Rounding::same(bh * 0.5 - 2.2),
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(120, 14, 52, 60)),
        );
        let label = if running {
            "Stop"
        } else if launching {
            "Launching…"
        } else {
            "Launch"
        };
        let lf = inter_bold(24.0);
        let ltw = cx_text_width(&painter, label, &lf);
        let iw = 16.0f32;
        let gap = 12.0f32;
        let group_w = iw + gap + ltw;
        let gx = br.center().x - group_w * 0.5;
        let iy = br.center().y;
        let shc = Color32::from_rgba_unmultiplied(120, 16, 54, 120);
        let icon = |ox: f32, oy: f32, c: Color32| {
            if running {
                painter.rect_filled(
                    Rect::from_min_size(egui::pos2(gx + ox + 2.0, iy - 8.0 + oy), Vec2::new(13.0, 13.0)),
                    Rounding::same(3.5),
                    c,
                );
            } else if launching {
                for d in 0..3 {
                    let ph = (self.time * 3.0 - d as f32 * 0.35).sin() * 0.5 + 0.5;
                    painter.circle_filled(
                        egui::pos2(gx + ox + 8.0, iy - 7.0 + oy + d as f32 * 7.0),
                        1.9,
                        Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (c.a() as f32 * (0.35 + 0.65 * ph)) as u8),
                    );
                }
            } else {
                painter.add(egui::Shape::convex_polygon(
                    vec![
                        egui::pos2(gx + ox + 1.0, iy - 9.0 + oy),
                        egui::pos2(gx + ox + 1.0, iy + 9.0 + oy),
                        egui::pos2(gx + ox + 15.0, iy - 1.0 + oy),
                        egui::pos2(gx + ox + 15.0, iy + 1.0 + oy),
                    ],
                    c,
                    egui::Stroke::NONE,
                ));
            }
        };
        icon(0.0, 2.0, shc);
        icon(0.0, 0.0, Color32::WHITE);
        painter.text(
            egui::pos2(gx + iw + gap, iy + 1.5),
            Align2::LEFT_CENTER,
            label,
            lf.clone(),
            shc,
        );
        painter.text(
            egui::pos2(gx + iw + gap, iy),
            Align2::LEFT_CENTER,
            label,
            lf,
            Color32::WHITE,
        );
        if hit.clicked() && ready && !launching {
            if running {
                self.stop_game();
            } else if self.edition == 1 {
                self.start_bedrock("Bedrock");
            } else {
                self.play();
            }
        }
        if ready && !launching && ctx.input(|i| i.key_pressed(egui::Key::Enter)) {
            if running {
                self.stop_game();
            } else if self.edition == 0 {
                self.play();
            }
        }

        // ---- Java / Bedrock edition pill with arrows ----
        let eh = 40.0f32;
        let ew = 240.0f32;
        let ed = Rect::from_min_size(
            egui::pos2(center_x - ew * 0.5, launch.bottom() + 22.0),
            Vec2::new(ew, eh),
        );
        let ed_l = Rect::from_min_size(ed.min, Vec2::new(46.0, eh));
        let ed_r = Rect::from_min_size(egui::pos2(ed.right() - 46.0, ed.top()), Vec2::new(46.0, eh));
        let ed_lh = ui.interact(ed_l, egui::Id::new("cookie-ed-left"), Sense::click());
        let ed_rh = ui.interact(ed_r, egui::Id::new("cookie-ed-right"), Sense::click());
        if ed_lh.hovered() || ed_rh.hovered() {
            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        let edl = ctx.animate_bool_with_time(egui::Id::new("cookie-ed-left-h"), ed_lh.hovered(), 0.14);
        let edr = ctx.animate_bool_with_time(egui::Id::new("cookie-ed-right-h"), ed_rh.hovered(), 0.14);
        painter.rect_filled(ed, Rounding::same(eh * 0.5), Color32::from_rgba_unmultiplied(72, 24, 36, 162));
        painter.rect_stroke(
            ed,
            Rounding::same(eh * 0.5),
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 190, 205, 46)),
        );
        // sliding selected segment behind Java / Bedrock
        let sel_k = ctx.animate_value_with_time(egui::Id::new("cookie-edition-k"), self.edition as f32, 0.22);
        let seg_h = eh - 12.0;
        let seg = Rect::from_center_size(
            egui::pos2(ed.center().x - 36.0 + sel_k * 72.0, ed.center().y),
            Vec2::new(68.0, seg_h),
        );
        painter.rect_filled(seg.expand(1.5), Rounding::same(seg_h * 0.5 + 1.5), Color32::from_rgba_unmultiplied(28, 8, 16, 80));
        rounded_gradient(&painter, seg, seg_h * 0.5, Color32::from_rgb(255, 150, 178), Color32::from_rgb(255, 82, 132), false);
        rounded_gradient(
            &painter,
            Rect::from_min_size(seg.min + Vec2::new(3.0, 1.0), Vec2::new(seg.width() - 6.0, seg.height() * 0.46)),
            seg_h * 0.42,
            Color32::from_rgba_unmultiplied(255, 255, 255, 54),
            Color32::from_rgba_unmultiplied(255, 255, 255, 0),
            false,
        );
        let dim_c = Color32::from_rgb(255, 198, 210);
        painter.text(
            egui::pos2(ed.center().x - 36.0, ed.center().y),
            Align2::CENTER_CENTER,
            "Java",
            inter_semi(13.0),
            cx_mix(dim_c, Color32::WHITE, 1.0 - sel_k),
        );
        painter.text(
            egui::pos2(ed.center().x + 36.0, ed.center().y),
            Align2::CENTER_CENTER,
            "Bedrock",
            inter_semi(13.0),
            cx_mix(dim_c, Color32::WHITE, sel_k),
        );
        // chevrons
        let base_c = Color32::from_rgb(255, 214, 222);
        let lc = cx_mix(base_c, Color32::WHITE, edl);
        let lx = ed_l.center().x + if edl > 0.5 { -2.0 } else { 0.0 };
        let ly = ed_l.center().y;
        painter.line_segment([egui::pos2(lx + 3.5, ly - 6.0), egui::pos2(lx - 3.5, ly)], Stroke::new(2.0, lc));
        painter.line_segment([egui::pos2(lx - 3.5, ly), egui::pos2(lx + 3.5, ly + 6.0)], Stroke::new(2.0, lc));
        let rc = cx_mix(base_c, Color32::WHITE, edr);
        let rx = ed_r.center().x + if edr > 0.5 { 2.0 } else { 0.0 };
        let ry = ed_r.center().y;
        painter.line_segment([egui::pos2(rx - 3.5, ry - 6.0), egui::pos2(rx + 3.5, ry)], Stroke::new(2.0, rc));
        painter.line_segment([egui::pos2(rx + 3.5, ry), egui::pos2(rx - 3.5, ry + 6.0)], Stroke::new(2.0, rc));
        if ed_lh.clicked() || ed_rh.clicked() {
            self.edition = if self.edition == 1 { 0 } else { 1 };
            self.version_menu = false;
        }

        // ---- instance selector pill (opens the instance picker) ----
        if self.edition == 0 {
            let inst_name = self.current().name.clone();
            let ih = 36.0f32;
            let ip = Rect::from_min_size(
                egui::pos2(center_x - ew * 0.5, ed.bottom() + 12.0),
                Vec2::new(ew, ih),
            );
            let ip_hit = ui
                .interact(ip, egui::Id::new("cookie-instance-pill"), Sense::click())
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text("Switch instance");
            let ip_h = ctx.animate_bool_with_time(egui::Id::new("cookie-instance-h"), ip_hit.hovered(), 0.14);
            painter.rect_filled(
                ip.expand(1.5),
                Rounding::same(ih * 0.5 + 1.5),
                Color32::from_rgba_unmultiplied(28, 8, 16, 70),
            );
            rounded_gradient(
                &painter,
                ip,
                ih * 0.5,
                cx_mix(Color32::from_rgba_unmultiplied(92, 32, 48, 200), Color32::from_rgba_unmultiplied(128, 46, 66, 220), ip_h),
                cx_mix(Color32::from_rgba_unmultiplied(60, 20, 32, 200), Color32::from_rgba_unmultiplied(86, 30, 46, 220), ip_h),
                false,
            );
            painter.rect_stroke(
                ip,
                Rounding::same(ih * 0.5),
                Stroke::new(1.0, cx_mix(Color32::from_rgba_unmultiplied(255, 190, 205, 46), Color32::from_rgba_unmultiplied(255, 214, 224, 100), ip_h)),
            );
            let lab = "Instance";
            let lf1 = inter_med(10.2);
            let lf2 = inter_semi(12.4);
            let lw1 = cx_text_width(&painter, lab, &lf1);
            let inst_tr = cx_truncate(&painter, &inst_name, &lf2, ew - 24.0 - lw1 - 12.0 - 16.0);
            let lw2 = cx_text_width(&painter, &inst_tr, &lf2);
            let total = lw1 + 10.0 + lw2 + 18.0;
            let x0 = ip.center().x - total * 0.5;
            painter.text(egui::pos2(x0, ip.center().y), Align2::LEFT_CENTER, lab, lf1, Color32::from_rgba_unmultiplied(255, 198, 210, 190));
            painter.text(egui::pos2(x0 + lw1 + 10.0, ip.center().y), Align2::LEFT_CENTER, inst_tr, lf2, Color32::from_rgb(255, 246, 248));
            // small down chevron
            let cxv = x0 + lw1 + 10.0 + lw2 + 9.0;
            let cvc = Color32::from_rgb(255, 214, 224);
            painter.line_segment([egui::pos2(cxv - 4.0, ip.center().y - 2.0), egui::pos2(cxv, ip.center().y + 2.0)], Stroke::new(1.8, cvc));
            painter.line_segment([egui::pos2(cxv, ip.center().y + 2.0), egui::pos2(cxv + 4.0, ip.center().y - 2.0)], Stroke::new(1.8, cvc));
            if ip_hit.clicked() {
                self.instance_picker = true;
            }
        }

        // ---- character + pet on the right ----
        let px = (rect.left() + rect.width() * 0.77).min(rect.right() - 150.0);
        let size = (rect.height() * 0.36).clamp(190.0, 270.0);
        self.cookie_player(ui, rect, egui::pos2(px, rect.center().y - 12.0), size);
    }

    /// Locker / Marketplace: title, pill tabs, doorway pill and a grid of cosmetic cards.
    fn cookie_locker(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let ctx = ui.ctx().clone();
        self.load_slots();
        let painter = ui.painter().with_clip_rect(rect);
        let left = rect.left() + 56.0;
        let right = rect.right() - 56.0;
        let top = rect.top() + 44.0;
        let market_page = self.page == Page::Market;
        let tf = inter_bold(27.0);
        if market_page {
            painter.text(
                egui::pos2(left, top + 14.0),
                Align2::LEFT_CENTER,
                "Marketplace",
                tf,
                Color32::from_rgb(255, 132, 164),
            );
        } else {
            painter.text(
                egui::pos2(left, top + 14.0),
                Align2::LEFT_CENTER,
                "Your",
                tf.clone(),
                Color32::from_rgb(255, 244, 247),
            );
            let yw = cx_text_width(&painter, "Your ", &tf);
            painter.text(
                egui::pos2(left + yw, top + 14.0),
                Align2::LEFT_CENTER,
                "Locker",
                tf,
                Color32::from_rgb(255, 132, 164),
            );
        }

        // tabs (Cloaks / Wings / Hats / Pets)
        let tabs = ["Cloaks", "Wings", "Hats", "Pets"];
        let active = (self.looks_tab as usize).min(3);
        let mut tab_click: Option<u8> = None;
        if !market_page {
            let tab_k = ctx.animate_value_with_time(egui::Id::new("cookie-tab-k"), active as f32, 0.20);
            let tx0 = left + 236.0;
            let tw = 78.0f32;
            let th = 32.0f32;
            let pill = Rect::from_min_size(
                egui::pos2(tx0 + tab_k * (tw + 6.0), top),
                Vec2::new(tw, th),
            );
            radial_glow(&painter, pill.center(), tw * 0.7, Color32::from_rgb(255, 92, 138), 58);
            rounded_gradient(
                &painter,
                pill,
                th * 0.5,
                Color32::from_rgb(255, 150, 178),
                Color32::from_rgb(255, 82, 132),
                false,
            );
            rounded_gradient(
                &painter,
                Rect::from_min_size(pill.min + Vec2::new(4.0, 1.5), Vec2::new(pill.width() - 8.0, th * 0.44)),
                th * 0.40,
                Color32::from_rgba_unmultiplied(255, 255, 255, 50),
                Color32::from_rgba_unmultiplied(255, 255, 255, 0),
                false,
            );
            for (i, label) in tabs.iter().enumerate() {
                let r = Rect::from_min_size(egui::pos2(tx0 + i as f32 * (tw + 6.0), top), Vec2::new(tw, th));
                let sel = i == active;
                let hit = ui
                    .interact(r, egui::Id::new(("locker-tab", i)), Sense::click())
                    .on_hover_cursor(egui::CursorIcon::PointingHand);
                let hov = ctx.animate_bool_with_time(egui::Id::new(("locker-tab-h", i)), hit.hovered(), 0.14);
                if !sel {
                    painter.rect_filled(
                        r,
                        Rounding::same(th * 0.5),
                        Color32::from_rgba_unmultiplied(72, 24, 36, (if hov > 0.3 { 200 } else { 140 }) + (hov * 20.0) as u8),
                    );
                    painter.rect_stroke(
                        r,
                        Rounding::same(th * 0.5),
                        Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 190, 205, (30.0 + 40.0 * hov) as u8)),
                    );
                }
                let tc = if sel {
                    Color32::WHITE
                } else {
                    cx_mix(Color32::from_rgb(255, 210, 220), Color32::WHITE, hov)
                };
                if sel {
                    painter.text(
                        r.center() + Vec2::new(0.6, 1.0),
                        Align2::CENTER_CENTER,
                        *label,
                        inter_semi(12.8),
                        Color32::from_rgba_unmultiplied(140, 24, 60, 90),
                    );
                }
                painter.text(r.center(), Align2::CENTER_CENTER, *label, inter_semi(12.8), tc);
                if hit.clicked() && !sel {
                    tab_click = Some(i as u8);
                }
            }
        }
        // marketplace / locker doorway pill
        let mb = Rect::from_min_size(egui::pos2(right - 128.0, top + 2.0), Vec2::new(128.0, 28.0));
        let mb_hit = ui
            .interact(mb, egui::Id::new("locker-market"), Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        let mb_h = ctx.animate_bool_with_time(egui::Id::new("locker-market-h"), mb_hit.hovered(), 0.14);
        painter.rect_filled(
            mb,
            Rounding::same(14.0),
            Color32::from_rgba_unmultiplied(92, 32, 46, if mb_h > 0.3 { 232 } else { 172 }),
        );
        painter.rect_stroke(
            mb,
            Rounding::same(14.0),
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 190, 205, 70)),
        );
        let mb_label = if market_page { "Locker" } else { "Marketplace" };
        painter.text(
            mb.center(),
            Align2::CENTER_CENTER,
            mb_label,
            inter_semi(12.0),
            Color32::from_rgb(255, 236, 240),
        );
        let go_market = mb_hit.clicked();
        if let Some(t) = tab_click {
            self.looks_tab = t;
        }

        // listings
        let uuid = market::clean_uuid(&self.friends.my_uuid);
        let state = self.market.state.clone();
        let coins = state.as_ref().map(|s| s.coins).unwrap_or(0);
        let owned_ids: Vec<u64> = state.as_ref().map(|s| s.owned.clone()).unwrap_or_default();
        let all: Vec<market::Listing> = state
            .as_ref()
            .map(|s| s.listings.clone())
            .unwrap_or_default()
            .into_iter()
            .filter(|l| l.id != 30 && l.id != 51)
            .collect();
        let items: Vec<market::Listing> = if market_page {
            all.into_iter().filter(|l| !is_store_listing(l)).collect()
        } else {
            match active {
                0 => all
                    .into_iter()
                    .filter(|l| is_store_listing(l) && !is_wing_listing(l) && !is_pet_listing(l) && !is_hat_listing(l))
                    .collect(),
                1 => all.into_iter().filter(|l| is_wing_listing(l) && is_store_listing(l)).collect(),
                2 => all.into_iter().filter(|l| is_hat_listing(l)).collect(),
                _ => all.into_iter().filter(|l| is_pet_listing(l) && is_store_listing(l)).collect(),
            }
        };
        let cp = format!("{} coins", fmt_store_num(coins));
        painter.text(
            egui::pos2(right - 2.0, top + 48.0),
            Align2::RIGHT_CENTER,
            &cp,
            inter_med(11.4),
            Color32::from_rgb(255, 214, 150),
        );

        let content = Rect::from_min_max(egui::pos2(left, top + 58.0), egui::pos2(right, rect.bottom() - 96.0));
        let loading = state.is_none();
        let mut acts: Vec<MarketAct> = Vec::new();
        let active_u = active;
        ui.scope_builder(egui::UiBuilder::new().max_rect(content), |ui| {
            ui.set_clip_rect(content);
            ui.set_width(content.width());
            egui::ScrollArea::vertical()
                .id_salt(("cookie-locker", market_page, active_u))
                .max_height(content.height().max(100.0))
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.set_width(content.width());
                    ui.spacing_mut().item_spacing = Vec2::new(12.0, 12.0);
                    if loading {
                        ui.label(
                            RichText::new("Loading the Locker…")
                                .size(12.0)
                                .color(Color32::from_rgb(255, 214, 222)),
                        );
                    } else if items.is_empty() {
                        ui.label(
                            RichText::new("Nothing here yet.")
                                .size(12.0)
                                .color(Color32::from_rgb(255, 214, 222)),
                        );
                    }
                    let cols = 4usize;
                    let gap = 12.0f32;
                    let cw = ((content.width() - gap * (cols as f32 - 1.0)) / cols as f32).floor().max(120.0);
                    let ch = 196.0f32;
                    for row_items in items.chunks(cols) {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(gap, 0.0);
                            for l in row_items {
                                let (card, _) = ui.allocate_exact_size(Vec2::new(cw, ch), Sense::hover());
                                self.cookie_locker_card(ui, &ctx, card, l, &uuid, &owned_ids, coins, &mut acts);
                            }
                        });
                    }
                });
        });

        for act in acts {
            match act {
                MarketAct::Buy(id) => {
                    if !self.market.busy && !uuid.is_empty() {
                        let png = state
                            .as_ref()
                            .and_then(|s| s.listings.iter().find(|l| l.id == id))
                            .and_then(|l| market::b64_decode(&l.png));
                        self.market.busy = true;
                        market::spawn_buy(self.market.tx.clone(), uuid.clone(), id, png);
                    }
                }
                MarketAct::Equip(id) => {
                    if !uuid.is_empty() {
                        if let Some(listing) = state
                            .as_ref()
                            .and_then(|s| s.listings.iter().find(|l| l.id == id))
                            .cloned()
                        {
                            if let Some(bytes) = market::b64_decode(&listing.png) {
                                self.equip_local(&listing, &bytes);
                                market::spawn_equip(self.market.tx.clone(), uuid.clone(), id, Some(bytes));
                            }
                        }
                    }
                }
                MarketAct::Unequip(id) => {
                    if !uuid.is_empty() {
                        self.unequip_local(id);
                        market::spawn_equip(self.market.tx.clone(), uuid.clone(), 0, None);
                    }
                }
                _ => {}
            }
        }
        if go_market {
            if market_page {
                self.go(Page::Looks);
            } else {
                self.go(Page::Market);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn cookie_locker_card(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        rect: Rect,
        l: &market::Listing,
        uuid: &str,
        owned_ids: &[u64],
        coins: u64,
        acts: &mut Vec<MarketAct>,
    ) {
        let hovered = ui.rect_contains_pointer(rect);
        let hov = ctx.animate_bool_with_time(egui::Id::new(("lk-card-h", l.id)), hovered, 0.14);
        let card = rect.translate(Vec2::new(0.0, -2.0 * hov));
        let p = ui.painter().with_clip_rect(rect.expand(6.0));
        p.rect_filled(
            card,
            Rounding::same(18.0),
            cx_mix(
                Color32::from_rgba_unmultiplied(58, 22, 34, 214),
                Color32::from_rgba_unmultiplied(86, 32, 48, 232),
                hov,
            ),
        );
        p.rect_stroke(
            card,
            Rounding::same(18.0),
            Stroke::new(
                1.0,
                cx_mix(
                    Color32::from_rgba_unmultiplied(255, 190, 205, 34),
                    Color32::from_rgba_unmultiplied(255, 176, 198, 130),
                    hov,
                ),
            ),
        );
        if hov > 0.01 {
            radial_glow(&p, card.center() + Vec2::new(0.0, 20.0), card.width() * 0.72, Color32::from_rgb(255, 80, 128), (30.0 * hov) as u8);
        }
        // preview panel with gradient base
        let prev = Rect::from_min_size(card.min + Vec2::new(10.0, 10.0), Vec2::new(card.width() - 20.0, 118.0));
        rounded_gradient(
            &p,
            prev,
            12.0,
            cx_mix(Color32::from_rgb(46, 14, 24), Color32::from_rgb(70, 22, 38), hov),
            Color32::from_rgb(22, 7, 13),
            false,
        );
        radial_glow(
            &p,
            prev.center() + Vec2::new(0.0, -6.0),
            prev.width() * 0.58,
            Color32::from_rgb(255, 96, 142),
            (34.0 + 18.0 * hov) as u8,
        );
        let pp = p.with_clip_rect(prev);
        let lp = prev.shrink(4.0);
        let name_l = l.name.to_lowercase();
        if let Some((tex, uv)) = self.market.listing_anim(ctx, l, self.time) {
            let h = lp.height();
            let w = (h * 0.625).min(lp.width());
            pp.image(tex.id(), Rect::from_center_size(lp.center(), Vec2::new(w, h)), uv, Color32::WHITE);
            ctx.request_repaint_after(std::time::Duration::from_millis(60));
        } else if let Some(tex) = self.market.listing_texture(ctx, l) {
            if is_wing_listing(l) {
                // live painted wings matching the in-game model
                preview_wings(&pp, lp, &name_l, self.time);
            } else if is_pet_listing(l) {
                // live plush pet preview
                preview_pet(&pp, lp, &name_l, self.time);
            } else if is_hat_listing(l) {
                // 320x256 poster: keep the whole drawing inside the panel
                let zoom = 1.0 + 0.07 * hov;
                let pw0 = (lp.height() / 0.8).min(lp.width());
                let r2 = Rect::from_center_size(lp.center(), Vec2::new(pw0 * zoom, pw0 * 0.8 * zoom));
                pp.image(tex.id(), r2, uv_full(), Color32::WHITE);
            } else {
                let h = lp.height();
                let w = (h * 0.625).min(lp.width());
                pp.image(
                    tex.id(),
                    Rect::from_center_size(lp.center(), Vec2::new(w, h)),
                    Rect::from_min_max(egui::pos2(0.5, 0.0), egui::pos2(1.0, 1.0)),
                    Color32::WHITE,
                );
            }
        }
        // name
        let nf = inter_semi(12.6);
        let ncol = if name_l.contains("kitty")
            || name_l.contains("santa")
            || name_l.contains("present")
            || name_l.contains("witch")
        {
            Color32::from_rgb(255, 150, 180)
        } else if name_l.contains("kitsu") {
            Color32::from_rgb(255, 178, 96)
        } else {
            Color32::from_rgb(255, 244, 247)
        };
        p.text(
            egui::pos2(card.center().x, prev.bottom() + 15.0),
            Align2::CENTER_CENTER,
            cx_truncate(&p, &l.name, &nf, card.width() - 22.0),
            nf,
            ncol,
        );
        // action button
        let owned = owned_ids.contains(&l.id) || market::clean_uuid(&l.author_uuid) == uuid;
        let equipped = self.slot_equipped(l);
        let btn = Rect::from_min_size(
            egui::pos2(card.left() + 12.0, card.bottom() - 42.0),
            Vec2::new(card.width() - 24.0, 28.0),
        );
        let bh = ui.interact(btn, egui::Id::new(("lk-btn", l.id)), Sense::click());
        if bh.hovered() {
            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        let bhov = ctx.animate_bool_with_time(egui::Id::new(("lk-btn-h", l.id)), bh.hovered(), 0.14);
        if equipped {
            radial_glow(&p, btn.center() + Vec2::new(0.0, 4.0), btn.width() * 0.5, Color32::from_rgb(255, 90, 136), 60);
            rounded_gradient(&p, btn, 14.0, Color32::from_rgb(255, 150, 178), Color32::from_rgb(240, 70, 118), false);
            rounded_gradient(
                &p,
                Rect::from_min_size(btn.min + Vec2::new(4.0, 1.5), Vec2::new(btn.width() - 8.0, btn.height() * 0.44)),
                6.0,
                Color32::from_rgba_unmultiplied(255, 255, 255, 56),
                Color32::from_rgba_unmultiplied(255, 255, 255, 0),
                false,
            );
            p.rect_stroke(btn, Rounding::same(14.0), Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 80)));
            let lf = inter_semi(12.0);
            let lw = cx_text_width(&p, "Equipped", &lf);
            let gx = btn.center().x - (lw + 15.0) * 0.5;
            let ck = egui::pos2(gx + 4.0, btn.center().y);
            p.line_segment([ck + Vec2::new(-0.5, 0.5), ck + Vec2::new(1.8, 2.8)], Stroke::new(1.8, Color32::WHITE));
            p.line_segment([ck + Vec2::new(1.8, 2.8), ck + Vec2::new(5.2, -2.4)], Stroke::new(1.8, Color32::WHITE));
            p.text(egui::pos2(gx + 15.0, btn.center().y), Align2::LEFT_CENTER, "Equipped", lf, Color32::WHITE);
        } else {
            let top = cx_mix(Color32::from_rgba_unmultiplied(104, 38, 54, 220), Color32::from_rgb(255, 158, 186), bhov);
            let bot = cx_mix(Color32::from_rgba_unmultiplied(70, 24, 38, 220), Color32::from_rgb(255, 82, 132), bhov);
            if bhov > 0.02 {
                radial_glow(&p, btn.center() + Vec2::new(0.0, 4.0), btn.width() * 0.5, Color32::from_rgb(255, 90, 136), (56.0 * bhov) as u8);
            }
            rounded_gradient(&p, btn, 14.0, top, bot, false);
            if bhov > 0.02 {
                rounded_gradient(
                    &p,
                    Rect::from_min_size(btn.min + Vec2::new(4.0, 1.5), Vec2::new(btn.width() - 8.0, btn.height() * 0.44)),
                    6.0,
                    Color32::from_rgba_unmultiplied(255, 255, 255, (52.0 * bhov) as u8),
                    Color32::from_rgba_unmultiplied(255, 255, 255, 0),
                    false,
                );
            }
            p.rect_stroke(
                btn,
                Rounding::same(14.0),
                Stroke::new(1.0, cx_mix(Color32::from_rgba_unmultiplied(255, 190, 205, 70), Color32::from_rgba_unmultiplied(255, 255, 255, 110), bhov)),
            );
            if owned || l.price == 0 {
                p.text(btn.center(), Align2::CENTER_CENTER, "Equip", inter_semi(12.0), Color32::WHITE);
            } else {
                let pf = inter_semi(11.8);
                let ptxt = fmt_store_num(l.price as u64);
                let tw = cx_text_width(&p, &ptxt, &pf);
                let group = 24.0 + 5.0 + tw;
                let gx = btn.center().x - group * 0.5;
                market_coin(&p, egui::pos2(gx + 9.0, btn.center().y), 6.5);
                p.text(
                    egui::pos2(gx + 22.0, btn.center().y),
                    Align2::LEFT_CENTER,
                    &ptxt,
                    pf,
                    Color32::from_rgb(255, 244, 247),
                );
            }
        }
        if is_wing_listing(l) || is_pet_listing(l) || is_hat_listing(l) {
            ctx.request_repaint_after(std::time::Duration::from_millis(16));
        }
        if bh.clicked() {
            if equipped {
                acts.push(MarketAct::Unequip(l.id));
            } else if owned || l.price == 0 {
                acts.push(MarketAct::Equip(l.id));
            } else if coins >= l.price as u64 {
                acts.push(MarketAct::Buy(l.id));
            }
        }
    }

    /// Settings: centered "Your Settings" title above a frosted glass panel.
    fn cookie_settings(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let painter = ui.painter().with_clip_rect(rect);
        let enter = cx_ease(self.page_enter.clamp(0.0, 1.0));
        let tf = inter_bold(26.0);
        let title = "Your Settings";
        let tw = cx_text_width(&painter, title, &tf);
        let tx = rect.center().x - tw * 0.5;
        let ty = rect.top() + 44.0;
        painter.text(
            egui::pos2(tx, ty),
            Align2::LEFT_CENTER,
            "Your",
            tf.clone(),
            Color32::from_rgb(255, 244, 247),
        );
        let yw = cx_text_width(&painter, "Your ", &tf);
        painter.text(
            egui::pos2(tx + yw, ty),
            Align2::LEFT_CENTER,
            "Settings",
            tf,
            Color32::from_rgb(255, 132, 164),
        );
        let panel_w = (rect.width() * 0.72).clamp(720.0, 900.0).min(rect.width() - 120.0);
        let panel_h = (rect.height() * 0.64).min(rect.height() - 170.0);
        let panel = Rect::from_center_size(
            egui::pos2(rect.center().x, ty + 60.0 + panel_h * 0.5),
            Vec2::new(panel_w, panel_h),
        );
        painter.rect_filled(panel, Rounding::same(20.0), Color32::from_rgba_unmultiplied(48, 16, 26, 172));
        painter.rect_stroke(
            panel,
            Rounding::same(20.0),
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 190, 205, 36)),
        );
        let inner = panel
            .shrink2(Vec2::new(18.0, 16.0))
            .translate(Vec2::new(0.0, (1.0 - enter) * 12.0));
        ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
            ui.set_clip_rect(inner);
            ui.set_width(inner.width());
            self.glossy_settings(ui);
        });
    }
}

fn cx_settings_card<R>(ui: &mut egui::Ui, title: &str, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    egui::Frame::none()
        .fill(Color32::from_rgb(17, 15, 26))
        .rounding(Rounding::same(14.0))
        .stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 24)))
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
/// Rich painted wing preview used on Wing cards: three layered tiers of tapered
/// feathers, a curved arm, a soft halo and a golden ring for the Seraph wings.
fn preview_wings(painter: &egui::Painter, prev: Rect, style: &str, time: f32) {
    let low = style.to_lowercase();
    let is_seraph = low.contains("seraph") || low.contains("angel");
    let is_demon = low.contains("demon");
    let (base, mid, tip_c, shaft, glow): ((u8, u8, u8), (u8, u8, u8), (u8, u8, u8), (u8, u8, u8), (u8, u8, u8)) =
        if is_seraph {
            ((214, 226, 246), (250, 252, 255), (188, 206, 238), (150, 174, 222), (255, 208, 120))
        } else if is_demon {
            ((24, 10, 42), (92, 38, 164), (58, 22, 108), (176, 110, 255), (150, 60, 240))
        } else {
            ((12, 34, 72), (30, 130, 232), (16, 78, 150), (140, 214, 255), (60, 170, 255))
        };
    let k = (prev.width() / 150.0).min(prev.height() / 118.0);
    let root = egui::pos2(prev.center().x, prev.bottom() - 18.0 * k);
    let pt = |x: f32, y: f32| egui::pos2(root.x + x * k, root.y + y * k);
    let puff = 1.0 + 0.025 * (time * 1.8).sin();
    // soft glow behind the wings
    radial_glow(painter, pt(0.0, -34.0), 62.0 * k, Color32::from_rgb(glow.0, glow.1, glow.2), 46);
    if is_seraph {
        // golden halo ring above the wings
        for i in 0..20 {
            let a = i as f32 / 20.0 * std::f32::consts::TAU + time * 0.3;
            let c = pt(a.cos() * 11.0, -70.0 + a.sin() * 3.4);
            let col = if i % 2 == 0 { Color32::from_rgb(255, 232, 150) } else { Color32::from_rgb(245, 199, 74) };
            painter.circle_filled(c, 1.7 * k, col);
        }
    }
    for side in [-1.0f32, 1.0] {
        // wing transform: local (x outward, y up), mirrored per side
        let wpt = |x: f32, y: f32| pt(side * x * puff, -y);
        let mut feather = |deg: f32, r0: f32, len: f32, wid: f32, c0: (u8, u8, u8), c1: (u8, u8, u8)| {
            let a = deg.to_radians();
            let (dx, dy) = (a.cos(), a.sin());
            let bx = side * (r0 * dx) * puff;
            let by = r0 * dy;
            let mut pts = Vec::new();
            let segs = 5;
            for j in 0..=segs {
                let t = j as f32 / segs as f32;
                let w = wid * (1.0 - t * 0.72) * (0.35 + 0.65 * (t * 3.4).sin().min(1.0));
                let cx = bx + side * dx * len * t * puff;
                let cy = by + dy * len * t - t * t * len * 0.14;
                let nx = -dy * side;
                let ny = dx;
                pts.push(egui::pos2(root.x + chart_x(cx) * k, root.y + (cy + 46.0) * k));
                let _ = (nx, ny, w);
                let _ = &mut pts;
            }
            let _ = (c0, c1);
        };
        let _ = &mut feather;

        // arm bone: shoulder -> elbow -> wrist
        let arm = [wpt(0.0, 4.0), wpt(18.0, 16.0), wpt(36.0, 32.0)];
        painter.line_segment([arm[0], arm[1]], Stroke::new(4.2 * k, Color32::from_rgb(mid.0, mid.1, mid.2)));
        painter.line_segment([arm[1], arm[2]], Stroke::new(3.6 * k, Color32::from_rgb(mid.0, mid.1, mid.2)));
        let wrist = wpt(36.0, 32.0);

        // feather tiers from back to front
        let tiers: [(f32, i32, f32, f32, f32); 3] = [
            (0.0, 10, 34.0, 9.0, 2.6),
            (0.0, 9, 24.0, 7.5, 2.2),
            (0.0, 8, 13.0, 6.0, 1.8),
        ];
        for (ti, (_z, count, base_len, _bw, _th)) in tiers.iter().enumerate() {
            for i in 0..*count {
                let t = i as f32 / (*count - 1) as f32;
                let (deg_hi, deg_span) = match ti {
                    0 => (60.0, 122.0),
                    1 => (40.0, 92.0),
                    _ => (24.0, 66.0),
                };
                let deg = deg_hi - t * deg_span + (time * 1.6 + i as f32 * 0.3).sin() * 2.2;
                let len = base_len * (0.70 + 0.34 * (t * std::f32::consts::PI).sin()) * puff;
                let wid = (if ti == 0 { 4.6 } else if ti == 1 { 4.0 } else { 3.4 }) * (1.0 - 0.28 * t);
                let (rx, ry) = if ti == 0 {
                    (36.0, 32.0)
                } else if ti == 1 {
                    (34.0, 30.0)
                } else {
                    (24.0 + t * 8.0, 22.0 + t * 7.0)
                };
                let a = deg.to_radians();
                let (dx, dy) = (a.cos(), a.sin());
                let pv = wpt(rx + dx * len * 0.5, ry + dy * len * 0.5);
                let a2 = (deg - 9.0).to_radians();
                let pv2 = wpt(rx + dx * len * 0.5 + a2.cos() * len * 0.5, ry + dy * len * 0.5 + a2.sin() * len * 0.5);
                let side_v = Vec2::new(-(dy * len), dx * len);
                let side_perp = Vec2::new(-side_v.y, side_v.x).normalized() * (wid * k);
                let _ = side_perp;
                let mid_col = if ti == 0 {
                    preview_mix(base, mid, 0.25 + 0.55 * t)
                } else if ti == 1 {
                    preview_mix(mid, tip_c, 0.35 + 0.3 * t)
                } else {
                    preview_mix(mid, (255, 255, 255), 0.25)
                };
                let tip_col = if ti == 0 { preview_mix(mid, tip_c, 0.25 + 0.5 * t) } else { preview_mix(mid, (255, 255, 255), 0.35) };
                // draw feather as tapered quad pair (base wide, tip narrow, drooping)
                let hw = wid * k * 0.5;
                let n = Vec2::new(dy, -dx);
                let root_p = wpt(rx, ry);
                let mid_p1 = pv + n * hw;
                let mid_p2 = pv - n * hw;
                let tip_p = pv2 + Vec2::new(dy, -dx) * (hw * 0.30);
                let tip_p2 = pv2 - Vec2::new(dy, -dx) * (hw * 0.30);
                // note: n built per point keeps the feather straight in screen space
                let _ = (root_p, mid_p1, mid_p2, tip_p, tip_p2);
                // build the quad in local-space by transforming the 4 corners
                let c0 = wpt(rx, ry);
                let c1 = wpt(rx + dx * len * 0.55, ry + dy * len * 0.55);
                let c0a = c0 + Vec2::new(-(side * dy), dx).normalized() * hw;
                let c0b = c0 - Vec2::new(-(side * dy), dx).normalized() * hw;
                let c1a = c1 + Vec2::new(-(side * a2.sin()), a2.cos()).normalized() * (hw * 0.64);
                let c1b = c1 - Vec2::new(-(side * a2.sin()), a2.cos()).normalized() * (hw * 0.64);
                let c2 = wpt(rx + dx * len * 0.55 + a2.cos() * len * 0.45, ry + dy * len * 0.55 + a2.sin() * len * 0.45);
                let c2a = c2 + Vec2::new(-(side * a2.sin()), a2.cos()).normalized() * (hw * 0.19);
                let c2b = c2 - Vec2::new(-(side * a2.sin()), a2.cos()).normalized() * (hw * 0.19);
                let edge = Color32::from_rgba_unmultiplied(mid.0 / 2, mid.1 / 2, mid.2 / 2, 70);
                painter.add(egui::Shape::convex_polygon(vec![c0a, c1a, c1b, c0b], mid_col, Stroke::NONE));
                painter.add(egui::Shape::convex_polygon(vec![c1a, c2a, c2b, c1b], tip_col, Stroke::NONE));
                painter.line_segment([c0, c2], Stroke::new((0.85 * k).max(0.6), Color32::from_rgb(shaft.0, shaft.1, shaft.2)));
                painter.line_segment([c0a, c1a], Stroke::new(0.7, edge));
                painter.line_segment([c1a, c2a], Stroke::new(0.7, edge));
                painter.line_segment([c0b, c1b], Stroke::new(0.7, edge));
                painter.line_segment([c1b, c2b], Stroke::new(0.7, edge));
            }
        }
        // wrist joint + golden accent
        painter.circle_filled(wrist, 4.4 * k, Color32::from_rgb(mid.0, mid.1, mid.2));
        painter.circle_filled(wrist, 2.2 * k, Color32::from_rgb(if is_seraph { 245 } else { shaft.0 }, if is_seraph { 199 } else { shaft.1 }, if is_seraph { 74 } else { shaft.2 }));
    }
}

/// Helper kept simple: identity mapping hook (no flip needed because wpt mirrors).
fn chart_x(x: f32) -> f32 {
    x
}

/// Painted blocky 3D pet preview used on Pets store cards (no cape shape).
/// Plush 2.5D preview for the three store pets (Kitty Christmas, Kitsu, Stinkerbell).
/// Big head, big glossy eyes, soft shading, santa hat / teal scarf / white blaze.
fn preview_trio(painter: &egui::Painter, prev: Rect, style: &str, time: f32) {
    let is_kitty = style.contains("kitty");
    let is_kitsu = style.contains("kitsu");
    let _ = (is_kitty, is_kitsu);
    let is_skunk = style.contains("stinkerbell") || style.contains("stinker");
    let k = (prev.width() / 84.0).min(prev.height() / 84.0);
    let c = egui::pos2(prev.center().x, prev.center().y + 2.0 * k);
    let p = |x: f32, y: f32| egui::pos2(c.x + x * k, c.y + y * k);
    let f = |x: f32, y: f32, w: f32, h: f32, rad: f32, rgb: (u8, u8, u8), a: u8| {
        painter.rect_filled(
            Rect::from_min_size(p(x, y), Vec2::new(w * k, h * k)),
            Rounding::same(rad * k),
            Color32::from_rgba_unmultiplied(rgb.0, rgb.1, rgb.2, a),
        );
    };
    let fs = |x: f32, y: f32, w: f32, h: f32, rad: f32, rgb: (u8, u8, u8), a: u8, edge: (u8, u8, u8)| {
        let r = Rect::from_min_size(p(x, y), Vec2::new(w * k, h * k));
        painter.rect_filled(r, Rounding::same(rad * k), Color32::from_rgba_unmultiplied(rgb.0, rgb.1, rgb.2, a));
        painter.rect_stroke(r, Rounding::same(rad * k), Stroke::new(k * 1.0, Color32::from_rgba_unmultiplied(edge.0, edge.1, edge.2, 130)));
    };
    let el = |x: f32, y: f32, rx: f32, ry: f32, rgb: (u8, u8, u8), a: u8| {
        let mut pts = Vec::new();
        for i in 0..30 {
            let ang = i as f32 / 30.0 * std::f32::consts::TAU;
            pts.push(p(x + ang.cos() * rx, y + ang.sin() * ry));
        }
        painter.add(egui::Shape::convex_polygon(pts, Color32::from_rgba_unmultiplied(rgb.0, rgb.1, rgb.2, a), egui::Stroke::NONE));
    };
    let tri = |a: (f32, f32), b: (f32, f32), d: (f32, f32), rgb: (u8, u8, u8), edge: (u8, u8, u8)| {
        let pts = vec![p(a.0, a.1), p(b.0, b.1), p(d.0, d.1)];
        painter.add(egui::Shape::convex_polygon(pts.clone(), Color32::from_rgb(rgb.0, rgb.1, rgb.2), egui::Stroke::new(k * 1.0, Color32::from_rgba_unmultiplied(edge.0, edge.1, edge.2, 130))));
    };
    let ln = |x0: f32, y0: f32, x1: f32, y1: f32, rgb: (u8, u8, u8), a: u8, w: f32| {
        painter.line_segment([p(x0, y0), p(x1, y1)], Stroke::new(k * w, Color32::from_rgba_unmultiplied(rgb.0, rgb.1, rgb.2, a)));
    };
    let shade = |rgb: (u8, u8, u8), m: f32| -> (u8, u8, u8) {
        ((rgb.0 as f32 * m).min(255.0) as u8, (rgb.1 as f32 * m).min(255.0) as u8, (rgb.2 as f32 * m).min(255.0) as u8)
    };
    let mix = |a: (u8, u8, u8), b: (u8, u8, u8), t: f32| -> (u8, u8, u8) {
        ((a.0 as f32 + (b.0 as f32 - a.0 as f32) * t) as u8, (a.1 as f32 + (b.1 as f32 - a.1 as f32) * t) as u8, (a.2 as f32 + (b.2 as f32 - a.2 as f32) * t) as u8)
    };
    let blink = ((time * 0.9).sin() * 6.0).max(0.0) < 0.06;

    // palette
    let (fur, fur_l, fur_d, belly, ear_in, edge, nose, eye): ((u8,u8,u8),(u8,u8,u8),(u8,u8,u8),(u8,u8,u8),(u8,u8,u8),(u8,u8,u8),(u8,u8,u8),(u8,u8,u8)) =
        if is_skunk {
            ((55, 50, 64), (86, 80, 100), (34, 30, 42), (242, 240, 246), (250, 190, 200), (18, 14, 24), (255, 150, 170), (245, 245, 250))
        } else if is_kitsu {
            ((242, 132, 36), (255, 160, 64), (178, 84, 18), (255, 232, 196), (255, 214, 170), (92, 44, 12), (74, 38, 22), (22, 14, 18))
        } else {
            ((164, 170, 194), (200, 206, 224), (112, 118, 142), (238, 240, 246), (255, 190, 202), (82, 86, 108), (255, 150, 168), (22, 18, 26))
        };

    // ground shadow
    el(0.0, 35.0, 26.0, 4.6, (18, 4, 10), 110);

    // ---- tail (behind the body, right side) ----
    if is_skunk {
        el(24.0, 6.0, 14.0, 20.0, mix(fur_l, (255, 255, 255), 0.55), 255);
        el(27.0, -10.0, 11.0, 13.0, (250, 248, 252), 255);
        el(24.0, 12.0, 10.0, 12.0, shade(fur_l, 0.82), 140);
        el(27.0, -11.0, 8.0, 9.0, (255, 255, 255), 255);
        el(22.0, 4.0, 5.0, 10.0, mix(fur, (255, 255, 255), 0.25), 140);
    } else if is_kitsu {
        el(24.0, 16.0, 11.0, 13.0, fur, 255);
        el(28.0, 3.0, 10.5, 13.0, fur_l, 255);
        el(27.0, -9.0, 9.0, 10.0, belly, 255);
        el(25.0, 20.0, 8.0, 8.0, fur_d, 90);
    } else {
        // grey cat tail curling up
        f(18.0, 14.0, 9.0, 16.0, 4.5, fur, 255);
        f(22.0, 2.0, 9.0, 16.0, 4.5, fur_l, 255);
        f(23.0, -2.0, 7.5, 5.0, 2.5, fur_d, 150);
        f(23.0, 8.0, 7.5, 3.0, 1.5, fur_d, 110);
    }

    // ---- body ----
    fs(-17.0, 5.0, 34.0, 30.0, 11.0, fur, 255, edge);
    // top highlight + bottom shade
    f(-13.0, 7.0, 18.0, 8.0, 4.0, fur_l, 110);
    f(-15.0, 27.0, 30.0, 7.0, 3.5, shade(fur, 0.62), 130);
    // belly patch
    el(0.0, 21.0, 11.5, 11.0, belly, 255);
    if is_skunk {
        el(0.0, 23.0, 7.0, 8.0, (255, 255, 255), 255);
    }
    // front paws
    fs(-15.0, 28.0, 12.0, 8.5, 4.2, fur_l, 255, edge);
    fs(3.0, 28.0, 12.0, 8.5, 4.2, fur_l, 255, edge);
    f(-11.0, 30.5, 1.3, 3.2, 0.6, shade(fur, 0.55), 130);
    f(-6.5, 30.5, 1.3, 3.2, 0.6, shade(fur, 0.55), 130);
    f(6.5, 30.5, 1.3, 3.2, 0.6, shade(fur, 0.55), 130);
    f(11.0, 30.5, 1.3, 3.2, 0.6, shade(fur, 0.55), 130);

    // ---- ears (behind head) ----
    if is_kitsu {
        tri((-25.0, -18.0), (-17.0, -41.0), (-5.0, -25.0), fur, edge);
        tri((-21.0, -21.0), (-17.0, -36.0), (-9.0, -25.0), ear_in, edge);
        tri((25.0, -18.0), (17.0, -41.0), (5.0, -25.0), fur, edge);
        tri((21.0, -21.0), (17.0, -36.0), (9.0, -25.0), ear_in, edge);
        // dark fox ear tips
        tri((-19.5, -34.0), (-17.0, -41.0), (-13.0, -36.0), (70, 34, 12), edge);
        tri((19.5, -34.0), (17.0, -41.0), (13.0, -36.0), (70, 34, 12), edge);
    } else if is_skunk {
        el(-17.0, -27.0, 8.0, 8.5, fur, 255);
        el(-17.0, -27.0, 4.5, 5.0, ear_in, 220);
        el(17.0, -27.0, 8.0, 8.5, fur, 255);
        el(17.0, -27.0, 4.5, 5.0, ear_in, 220);
    } else {
        tri((-25.0, -14.0), (-20.0, -38.0), (-6.0, -24.0), fur, edge);
        tri((-21.5, -18.0), (-19.0, -33.0), (-10.5, -24.5), ear_in, edge);
        tri((25.0, -14.0), (20.0, -38.0), (6.0, -24.0), fur, edge);
        tri((21.5, -18.0), (19.0, -33.0), (10.5, -24.5), ear_in, edge);
    }

    // ---- head ----
    fs(-23.0, -28.0, 46.0, 35.0, 12.5, fur_l, 255, edge);
    // head shading: bottom rim + side shade + forehead highlight
    f(-21.0, 0.0, 42.0, 7.0, 3.5, shade(fur, 0.68), 120);
    f(-22.5, -22.0, 5.0, 24.0, 2.5, shade(fur, 0.80), 110);
    f(-14.0, -25.0, 20.0, 6.0, 3.0, (255, 255, 255), 60);
    if is_kitty {
        // grey tabby forehead stripes
        f(-4.0, -28.0, 2.4, 8.0, 1.2, fur_d, 190);
        f(-9.5, -27.0, 2.2, 6.5, 1.1, fur_d, 170);
        f(7.1, -27.0, 2.2, 6.5, 1.1, fur_d, 170);
        f(-21.0, -22.0, 2.0, 7.0, 1.0, fur_d, 150);
        f(19.0, -22.0, 2.0, 7.0, 1.0, fur_d, 150);
    }
    if is_skunk {
        // bold white blaze from forehead to muzzle
        el(0.0, -15.0, 5.5, 12.0, (248, 246, 252), 255);
        el(0.0, -9.0, 3.4, 7.0, (255, 255, 255), 255);
        // white top tuft (Stinkerbell's hair)
        el(-2.0, -30.0, 8.5, 5.5, (250, 248, 253), 255);
        el(4.0, -32.0, 4.5, 4.0, (255, 255, 255), 255);
    }
    // cheek fluff
    if is_kitsu {
        el(-20.0, -2.0, 6.0, 5.0, (255, 240, 214), 255);
        el(20.0, -2.0, 6.0, 5.0, (255, 240, 214), 255);
    }

    // ---- face ----
    // muzzle
    if is_kitsu {
        el(0.0, -1.5, 10.5, 7.5, belly, 255);
        el(-6.0, 1.0, 7.0, 5.0, (255, 244, 222), 230);
        el(6.0, 1.0, 7.0, 5.0, (255, 244, 222), 230);
    } else if is_skunk {
        el(0.0, -1.0, 9.5, 7.0, (244, 242, 248), 255);
    } else {
        el(0.0, -1.0, 9.5, 6.5, belly, 255);
    }
    // eyes
    let eye_h = if blink { 1.2 } else { 4.6 };
    let eye_y = -11.0;
    if is_skunk {
        el(-10.5, eye_y, 4.6, eye_h, (250, 246, 255), 255);
        el(10.5, eye_y, 4.6, eye_h, (250, 246, 255), 255);
    } else {
        el(-10.5, eye_y, 4.5, eye_h, eye, 255);
        el(10.5, eye_y, 4.5, eye_h, eye, 255);
    }
    if !blink {
        let pupil = if is_skunk { (40, 34, 52) } else { (255, 255, 255) };
        el(-11.6, eye_y - 1.4, 1.7, 1.7, pupil, 255);
        el(9.4, eye_y - 1.4, 1.7, 1.7, pupil, 255);
        let p2 = if is_skunk { (120, 112, 140) } else { (255, 255, 255) };
        el(-9.2, eye_y + 1.3, 0.8, 0.8, p2, 230);
        el(11.8, eye_y + 1.3, 0.8, 0.8, p2, 230);
    }
    // blush
    el(-15.5, -2.0, 4.5, 2.6, (255, 140, 164), 90);
    el(15.5, -2.0, 4.5, 2.6, (255, 140, 164), 90);
    // nose
    el(0.0, -3.6, 2.6, 1.9, nose, 255);
    f(-0.9, -4.4, 1.8, 0.9, 0.5, (255, 255, 255), 120);
    // mouth (small w)
    ln(0.0, -1.8, 0.0, 0.4, shade(nose, 0.9), 200, 1.0);
    ln(0.0, 0.4, -3.2, 1.6, shade(nose, 0.9), 200, 1.0);
    ln(0.0, 0.4, 3.2, 1.6, shade(nose, 0.9), 200, 1.0);
    // whiskers
    if !is_kitsu && !is_skunk {
        ln(-15.0, 0.0, -24.0, -1.5, (255, 255, 255), 190, 0.8);
        ln(-15.0, 2.5, -24.0, 4.5, (255, 255, 255), 190, 0.8);
        ln(15.0, 0.0, 24.0, -1.5, (255, 255, 255), 190, 0.8);
        ln(15.0, 2.5, 24.0, 4.5, (255, 255, 255), 190, 0.8);
    }

    // ---- accessories ----
    if is_kitty {
        // Santa hat: red cap leaning right with white fluffy brim and pompom
        tri((-23.0, -23.0), (2.0, -47.0), (21.0, -26.0), (228, 52, 62), (120, 16, 28));
        el(8.0, -42.0, 6.5, 5.0, (226, 48, 60), 255);
        el(10.0, -40.0, 2.5, 1.5, (255, 255, 255), 70);
        // white brim
        f(-25.0, -29.0, 49.0, 9.0, 4.5, (246, 246, 252), 255);
        f(-23.0, -27.6, 45.0, 3.0, 1.5, (255, 255, 255), 200);
        f(-24.0, -22.6, 47.0, 2.4, 1.2, (196, 200, 216), 170);
        // pompom
        el(21.0, -33.0, 6.0, 6.0, (250, 250, 255), 255);
        el(19.5, -34.5, 2.4, 2.0, (255, 255, 255), 230);
        el(22.5, -31.0, 3.0, 2.4, (206, 210, 224), 150);
        // little gold bell on the brim
        el(0.0, -20.6, 2.8, 2.8, (255, 204, 88), 255);
        el(0.0, -19.8, 0.9, 0.9, (160, 100, 20), 220);
    }
    if is_kitsu {
        // teal knit scarf wrapped under the chin with a hanging end
        fs(-20.0, -4.0, 40.0, 9.5, 4.7, (38, 198, 178), 255, (14, 96, 90));
        f(-18.0, -2.5, 36.0, 2.6, 1.3, (120, 232, 216), 160);
        for i in 0..6 {
            let x = -15.0 + i as f32 * 6.0;
            ln(x, -3.0, x, 4.5, (22, 146, 136), 170, 1.0);
        }
        fs(11.0, 3.0, 9.5, 17.0, 4.2, (34, 184, 166), 255, (14, 96, 90));
        ln(13.5, 9.0, 18.0, 9.0, (22, 146, 136), 160, 1.0);
        ln(13.5, 13.0, 18.0, 13.0, (22, 146, 136), 160, 1.0);
        f(13.0, 18.0, 1.6, 4.0, 0.8, (20, 150, 140), 255);
        f(15.7, 18.0, 1.6, 4.0, 0.8, (20, 150, 140), 255);
        f(18.4, 18.0, 1.6, 4.0, 0.8, (20, 150, 140), 255);
        // cream chest fluff
        el(0.0, 11.0, 6.5, 6.0, (255, 244, 222), 255);
    }
    if is_skunk {
        // soft pink ribbon under the chin
        fs(-13.0, -4.0, 26.0, 6.0, 3.0, (255, 128, 164), 255, (150, 40, 74));
        el(-12.0, -1.0, 4.0, 3.4, (255, 150, 180), 255);
        el(12.0, -1.0, 4.0, 3.4, (255, 150, 180), 255);
        el(0.0, -1.0, 2.6, 2.6, (255, 196, 214), 255);
    }
}

fn preview_pet(painter: &egui::Painter, prev: Rect, style: &str, time: f32) {
    if style.contains("kitty") || style.contains("kitsu") || style.contains("stinkerbell") || style.contains("stinker") {
        preview_trio(painter, prev, style, time);
        return;
    }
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
        let is_kitty = style.contains("kitty");
        let is_kitsu = style.contains("kitsu");
        let is_skunk = style.contains("stinkerbell") || style.contains("stinker");
        let is_cat = style.contains("cat") || is_kitty;
        let body = if is_skunk {
            (62, 56, 70)
        } else if is_kitsu {
            (232, 132, 36)
        } else if is_kitty {
            (150, 154, 176)
        } else if is_cat {
            (224, 138, 60)
        } else {
            (176, 122, 69)
        };
        let head = if is_skunk {
            (80, 74, 90)
        } else if is_kitsu {
            (246, 156, 58)
        } else if is_kitty {
            (178, 182, 200)
        } else if is_cat {
            (242, 166, 90)
        } else {
            (217, 160, 102)
        };
        let ear = if is_skunk {
            (30, 26, 38)
        } else if is_kitsu {
            (92, 52, 24)
        } else if is_kitty {
            (96, 100, 124)
        } else if is_cat {
            (139, 74, 31)
        } else {
            (107, 68, 35)
        };
        let snout = if is_skunk {
            Color32::from_rgb(238, 236, 242)
        } else if is_cat || is_kitsu {
            Color32::from_rgb(255, 227, 194)
        } else {
            Color32::from_rgb(242, 215, 182)
        };
        let wag = (time * 2.8).sin() * 1.5;
        block(15.0 + wag, 6.0, 7.0, 7.0, 5.0, body);
        block(-8.0, 20.0, 7.0, 10.0, 5.0, body);
        block(3.0, 20.0, 7.0, 10.0, 5.0, body);
        block(-8.0, 0.0, 21.0, 20.0, 9.0, body);
        // head with ears
        block(-14.0, -16.0, 24.0, 20.0, 10.0, head);
        block(-15.0, -23.0, 6.0, 8.0, 5.0, ear);
        block(4.0, -23.0, 6.0, 8.0, 5.0, ear);
        block(-20.0, -8.0, 11.0, 8.0, 6.0, body);
        face(-21.0, -5.0, 12.0, 4.0, snout, 1.5);
        if is_kitsu {
            // teal scarf around the fox neck
            block(-10.0, -16.5, 20.0, 4.0, 5.0, (30, 188, 172));
        }
        if is_skunk {
            // white stripe on the forehead
            face(-6.0, -16.0, 6.0, 10.0, Color32::from_rgb(238, 236, 242), 1.0);
        }
        if is_kitty {
            // santa hat on the grey cat
            block(-11.0, -27.0, 18.0, 5.0, 5.0, (228, 52, 62));
            block(-4.0, -31.0, 8.0, 4.0, 4.0, (228, 52, 62));
            face(-15.0, -23.5, 24.0, 2.5, white, 1.0);
            face(6.0, -30.0, 4.0, 4.0, white, 2.0);
        }
        if is_cat && !is_kitsu && !is_kitty && !is_skunk {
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

/// Small line icons for the bottom navigation (0 = home, 1 = hanger, 2 = gear).
fn cookie_nav_icon(painter: &egui::Painter, kind: usize, c: egui::Pos2, col: Color32, s: f32) {
    let st = Stroke::new(1.9, col);
    match kind {
        0 => {
            painter.line_segment([egui::pos2(c.x - s, c.y - 0.5), egui::pos2(c.x, c.y - s)], st);
            painter.line_segment([egui::pos2(c.x, c.y - s), egui::pos2(c.x + s, c.y - 0.5)], st);
            painter.line_segment([egui::pos2(c.x - s * 0.78, c.y - 0.7), egui::pos2(c.x - s * 0.78, c.y + s * 0.85)], st);
            painter.line_segment([egui::pos2(c.x + s * 0.78, c.y - 0.7), egui::pos2(c.x + s * 0.78, c.y + s * 0.85)], st);
            painter.line_segment([egui::pos2(c.x - s * 0.78, c.y + s * 0.85), egui::pos2(c.x + s * 0.78, c.y + s * 0.85)], st);
            painter.rect_filled(
                Rect::from_center_size(egui::pos2(c.x, c.y + s * 0.42), Vec2::new(s * 0.62, s * 0.86)),
                Rounding::same(1.2),
                col,
            );
        }
        1 => {
            painter.circle_stroke(egui::pos2(c.x, c.y - s * 0.86), s * 0.24, st);
            painter.line_segment([egui::pos2(c.x + s * 0.24, c.y - s * 0.72), egui::pos2(c.x, c.y - s * 0.62)], st);
            painter.line_segment([egui::pos2(c.x, c.y - s * 0.62), egui::pos2(c.x - s * 0.95, c.y + s * 0.55)], st);
            painter.line_segment([egui::pos2(c.x, c.y - s * 0.62), egui::pos2(c.x + s * 0.95, c.y + s * 0.55)], st);
            painter.line_segment([egui::pos2(c.x - s * 0.95, c.y + s * 0.55), egui::pos2(c.x + s * 0.95, c.y + s * 0.55)], st);
        }
        _ => {
            painter.circle_stroke(c, s * 0.50, st);
            painter.circle_filled(c, s * 0.16, col);
            for i in 0..8 {
                let a = i as f32 / 8.0 * std::f32::consts::TAU;
                let d = Vec2::new(a.cos(), a.sin());
                painter.line_segment([c + d * (s * 0.68), c + d * (s * 1.02)], st);
            }
        }
    }
}

fn is_wing_listing(l: &market::Listing) -> bool {
    l.name.to_lowercase().contains("wing")
}

fn is_pet_listing(l: &market::Listing) -> bool {
    l.name.to_lowercase().contains("pet")
}

fn is_hat_listing(l: &market::Listing) -> bool {
    l.name.to_lowercase().contains("hat")
}

/// True for cosmetics sold in the STORE (animated HD capes, 3D wings, 3D pets, 3D hats).
/// All community capes stay in the MARKETPLACE, free or paid.
fn is_store_listing(l: &market::Listing) -> bool {
    let name = l.name.trim().to_lowercase();
    name == "noxil cape"
        || name.contains("wing")
        || name.contains("pet")
        || name.contains("hat")
        || name.contains(" hd")
}

/// Thousands separator for coin balances and prices (4000 -> "4,000").
fn fmt_store_num(n: u64) -> String {
    if n >= 1_000_000_000_000 {
        let v = n as f64 / 1_000_000_000_000.0;
        return format!("{:.1}T", (v * 10.0).floor() / 10.0);
    }
    if n >= 1_000_000_000 {
        let v = n as f64 / 1_000_000_000.0;
        return format!("{:.1}B", (v * 10.0).floor() / 10.0);
    }
    if n >= 1_000_000 {
        let v = n as f64 / 1_000_000.0;
        return format!("{:.1}M", (v * 10.0).floor() / 10.0);
    }
    let raw = n.to_string();
    let mut out = String::new();
    for (i, ch) in raw.chars().enumerate() {
        if i > 0 && (raw.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

/// Short descriptor line shown under a Store listing name.
fn store_descriptor(l: &market::Listing) -> String {
    let n = l.name.to_lowercase();
    if n.contains("hat") {
        if n.contains("santa") {
            "3D hat · Santa".to_string()
        } else if n.contains("witch") {
            "3D hat · Witch".to_string()
        } else if n.contains("present") {
            "3D hat · Present".to_string()
        } else if n.contains("top") {
            "3D hat · Top hat".to_string()
        } else {
            "3D hat".to_string()
        }
    } else if n.contains("wing") {
        if n.contains("seraph") {
            "3D feathered angel wings · animated".to_string()
        } else if n.contains("angel") {
            "3D feathered wings · animated".to_string()
        } else if n.contains("demon") {
            "3D demon wings · animated".to_string()
        } else if n.contains("dragon") {
            "3D dragon wings · animated".to_string()
        } else {
            "3D animated wings".to_string()
        }
    } else if n.contains("pet") {
        if n.contains("kitty") {
            "3D companion · Kitty (Christmas)".to_string()
        } else if n.contains("kitsu") {
            "3D companion · Kitsu".to_string()
        } else if n.contains("stinkerbell") {
            "3D companion · Stinkerbell".to_string()
        } else if n.contains("trex") || n.contains("t-rex") {
            "3D companion · T-Rex".to_string()
        } else if n.contains("cat") {
            "3D companion · Cat".to_string()
        } else if n.contains("dog") {
            "3D companion · Dog".to_string()
        } else {
            "3D companion".to_string()
        }
    } else if n.contains(" hd") {
        "Animated HD cape · 8 frames".to_string()
    } else if n == "noxil cape" {
        "Signature Noxil cape · free".to_string()
    } else {
        format!("Cape · by {}", l.author)
    }
}

/// Accent glow + dark base used by a listing's preview panel.
fn store_palette(l: &market::Listing) -> ((u8, u8, u8), (u8, u8, u8)) {
    let n = l.name.to_lowercase();
    if n.contains("aurora") {
        ((40, 196, 158), (10, 40, 40))
    } else if n.contains("crimson") {
        ((226, 68, 86), (46, 12, 22))
    } else if n.contains("cyber") {
        ((52, 176, 255), (12, 28, 54))
    } else if n.contains("frost") {
        ((122, 188, 255), (16, 28, 52))
    } else if n.contains("galaxy") {
        ((156, 98, 255), (28, 16, 54))
    } else if n == "noxil cape" {
        ((72, 140, 250), (14, 24, 52))
    } else if n.contains("angel") {
        ((250, 206, 128), (44, 34, 20))
    } else if n.contains("demon") {
        ((166, 86, 244), (28, 12, 44))
    } else if n.contains("dragon") {
        ((52, 148, 250), (10, 22, 48))
    } else if n.contains("trex") || n.contains("t-rex") {
        ((118, 188, 96), (18, 34, 18))
    } else if n.contains("cat") {
        ((242, 148, 72), (42, 24, 12))
    } else if n.contains("dog") {
        ((206, 150, 92), (40, 28, 14))
    } else {
        ((132, 88, 246), (24, 16, 44))
    }
}

/// Four corners (TL, TR, BR, BL) of a rectangle rotated around its centre.
fn rotated_corners(center: egui::Pos2, size: Vec2, angle: f32) -> [egui::Pos2; 4] {
    let (s, c) = angle.sin_cos();
    let hw = size.x * 0.5;
    let hh = size.y * 0.5;
    let mut out = [egui::Pos2::ZERO; 4];
    for (i, (x, y)) in [(-hw, -hh), (hw, -hh), (hw, hh), (-hw, hh)].iter().enumerate() {
        out[i] = egui::pos2(center.x + x * c - y * s, center.y + x * s + y * c);
    }
    out
}

/// Draws a texture (or a flat shadow when `id` is None) as a tilted quad.
fn paint_rotated_image(
    painter: &egui::Painter,
    id: Option<egui::TextureId>,
    center: egui::Pos2,
    size: Vec2,
    angle: f32,
    tint: Color32,
) {
    let corners = rotated_corners(center, size, angle);
    let Some(tex) = id else {
        painter.add(egui::Shape::convex_polygon(
            corners.to_vec(),
            tint,
            Stroke::NONE,
        ));
        return;
    };
    let uvs = [
        egui::pos2(0.0, 0.0),
        egui::pos2(1.0, 0.0),
        egui::pos2(1.0, 1.0),
        egui::pos2(0.0, 1.0),
    ];
    let mut mesh = egui::Mesh::with_texture(tex);
    for (corner, uv) in corners.iter().zip(uvs.iter()) {
        mesh.vertices.push(egui::epaint::Vertex {
            pos: *corner,
            uv: *uv,
            color: tint,
        });
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(egui::Shape::mesh(mesh));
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
            let note = format!("Need {} more coins", fmt_store_num(price - coins));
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
            format!("Buy · {} coins", fmt_store_num(cape.price as u64))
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
                    Color32::from_rgba_unmultiplied(24, 21, 36, 235),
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
            Some(_) => fmt_store_num(coins),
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
                        let tip_font = FontId::proportional(9.1);
                        let mp = sp.with_clip_rect(mid.shrink(2.0));
                        let tip_x = mid.left() + 14.0;
                        let tip_w = mid.width() - 28.0;
                        mp.text(
                            egui::pos2(tip_x, canvas.bottom() + 24.0),
                            Align2::LEFT_CENTER,
                            "Left half = FRONT  ·  Right half = BACK",
                            tip_font.clone(),
                            MUTED,
                        );
                        let mut tip_y = canvas.bottom() + 42.0;
                        for line in cx_wrap(
                            &mp,
                            "Draw, erase or pick a color. Upload PNG or GIF turns any image into a full cape. Animated GIFs play in game.",
                            &tip_font,
                            tip_w,
                            2,
                        ) {
                            mp.text(
                                egui::pos2(tip_x, tip_y),
                                Align2::LEFT_CENTER,
                                line,
                                tip_font.clone(),
                                DIM,
                            );
                            tip_y += 12.0;
                        }
                        mp.text(
                            egui::pos2(tip_x, tip_y + 2.0),
                            Align2::LEFT_CENTER,
                            cx_truncate(
                                &mp,
                                "In gioco la cape appare sulla schiena del tuo avatar per tutti i giocatori.",
                                &tip_font,
                                tip_w,
                            ),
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
                                    Color32::from_rgba_unmultiplied(24, 21, 36, 235),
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
                        .fill(Color32::from_rgba_unmultiplied(16, 14, 25, 248))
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
