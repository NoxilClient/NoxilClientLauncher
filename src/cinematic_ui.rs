//! Cinematic full-bleed interface: floating glass header, branded Home,
//! Versions, Friends, Modrinth, Settings and the instance picker.
//!
//! Everything here paints with egui primitives so the look stays consistent
//! with the reference: deep violet glass, uniform 1px borders, smooth 150 ms
//! transitions, a cursor spotlight with a fading trail and animated cards.

use super::*;

const V_DEEP: Color32 = Color32::from_rgb(139, 92, 246);
const V_MAIN: Color32 = Color32::from_rgb(139, 92, 246);
const V_LIGHT: Color32 = Color32::from_rgb(168, 85, 247);
const V_PALE: Color32 = Color32::from_rgb(196, 181, 253);
const INK: Color32 = Color32::from_rgb(244, 244, 245);
const MUTED: Color32 = Color32::from_rgb(161, 161, 170);
const DIM: Color32 = Color32::from_rgb(113, 113, 122);
const BORDER: Color32 = Color32::from_rgba_premultiplied(10, 10, 13, 210);
const GLASS: Color32 = Color32::from_rgba_premultiplied(14, 14, 18, 235);
const GLASS_HOVER: Color32 = Color32::from_rgba_premultiplied(24, 24, 31, 245);
const PANEL: Color32 = Color32::from_rgba_premultiplied(15, 15, 19, 240);
const CX_RAIL_W: f32 = 64.0;
const OBS_BG: Color32 = Color32::from_rgb(12, 8, 22);
const OBS_SIDE: Color32 = Color32::from_rgb(16, 11, 28);
const OBS_CARD: Color32 = Color32::from_rgb(23, 17, 37);
const OBS_HOVER: Color32 = Color32::from_rgb(33, 23, 55);
const OBS_SKEL: Color32 = Color32::from_rgb(31, 24, 48);
const OBS_TXT: Color32 = Color32::from_rgb(244, 244, 245);
const OBS_TXT2: Color32 = Color32::from_rgb(161, 161, 170);
const OBS_TXT3: Color32 = Color32::from_rgb(113, 113, 122);
const GREEN: Color32 = Color32::from_rgb(34, 197, 94);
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
                alpha(V_MAIN, (op * glow) as u8),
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
        Color32::from_rgba_unmultiplied(22, 15, 40, 205),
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
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(167, 139, 250, 66)),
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
        Color32::from_rgba_unmultiplied(11, 8, 22, 220),
    );
    painter.rect_stroke(
        rect,
        Rounding::same(radius),
        Stroke::new(1.0, alpha(V_LIGHT, 46)),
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
    .fill(V_DEEP)
    .stroke(Stroke::new(1.0, alpha(V_LIGHT, 110)))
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
    radial_glow(painter, center, size * 2.5, V_MAIN, (78.0 + pulse * 26.0) as u8);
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
        Color32::from_rgb(100, 52, 210),
        Stroke::NONE,
    ));
    painter.add(egui::Shape::convex_polygon(
        vec![top, tr, br, bottom, p(0.0, 0.3), p(0.0, -0.08)],
        Color32::from_rgb(167, 139, 250),
        Stroke::NONE,
    ));
    // Top facets.
    painter.add(egui::Shape::convex_polygon(
        vec![top, tr, p(0.16, -0.26)],
        Color32::from_rgb(214, 202, 255),
        Stroke::NONE,
    ));
    painter.add(egui::Shape::convex_polygon(
        vec![top, p(0.16, -0.26), tl],
        Color32::from_rgb(139, 92, 246),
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
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(226, 216, 255, 170)),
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
        Color32::from_rgba_unmultiplied(8, 5, 16, 165),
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
    rounded_gradient(painter, slider, 8.0, V_DEEP, V_MAIN, true);
    painter.rect_stroke(
        slider,
        Rounding::same(8.0),
        Stroke::new(1.0, alpha(V_PALE, 76)),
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
                        alpha(V_LIGHT, (78.0 * k) as u8),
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
                radial_glow(&painter, *point, 14.0 + 34.0 * k, V_MAIN, (30.0 * k) as u8);
                painter.circle_filled(
                    *point,
                    1.0 + 2.2 * k,
                    alpha(V_PALE, (120.0 * k) as u8),
                );
            }
        }

        // Spotlight where the pointer sits.
        let pulse = 0.5 + 0.5 * (self.time * 2.2).sin();
        radial_glow(
            &painter,
            pos,
            118.0 + pulse * 12.0,
            Color32::from_rgb(139, 92, 246),
            30,
        );
        radial_glow(
            &painter,
            pos,
            44.0,
            Color32::from_rgb(196, 181, 253),
            36,
        );
        painter.circle_filled(pos, 2.6, alpha(Color32::from_rgb(240, 235, 255), 95));
        painter.circle_stroke(
            pos,
            8.0 + pulse * 1.6,
            Stroke::new(1.0, alpha(V_PALE, 58)),
        );
    }

    const CX_RAIL_W: f32 = 78.0;

    // ------------------------------------------------------------- shell --

    pub(super) fn cinematic_shell(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let painter = ui.painter().with_clip_rect(rect);
        let corner = 16.0;
        painter.rect_filled(rect, Rounding::same(corner), OBS_BG);

        if self.page == Page::Home {
            self.cinematic_home(ui, rect);
            self.cinematic_rail(ui, rect);
            return;
        }

        // Secondary pages: obsidian backdrop with soft violet ambient glow.
        if let Some(texture) = self.background.texture() {
            let uv = cover_uv_focus(
                texture.size(),
                rect,
                [
                    self.config.background_focus_x,
                    self.config.background_focus_y,
                ],
                self.config.background_zoom,
            );
            rounded_image(
                &painter,
                texture,
                rect,
                uv,
                corner,
                alpha(Color32::WHITE, 70),
            );
        }
        rounded_gradient(
            &painter,
            rect,
            corner,
            Color32::from_rgba_unmultiplied(16, 10, 30, 205),
            Color32::from_rgba_unmultiplied(10, 7, 18, 238),
            false,
        );
        radial_glow(
            &painter,
            egui::pos2(rect.left() + 160.0, rect.top() + 40.0),
            460.0,
            V_MAIN,
            24,
        );
        painter.rect_stroke(
            rect.shrink(0.5),
            Rounding::same(corner),
            Stroke::new(1.0, alpha(Color32::WHITE, 18)),
        );

        let area = Rect::from_min_max(
            egui::pos2(rect.left() + CX_RAIL_W + 24.0, rect.top() + 72.0),
            egui::pos2(rect.right() - 24.0, rect.bottom() - 20.0),
        );
        let header_h = 56.0;
        let enter = cx_ease(self.page_enter.clamp(0.0, 1.0));
        let header_shift = (1.0 - enter) * 10.0;
        let header_shift_x = (1.0 - enter) * 10.0 * self.page_dir;
        let (eyebrow, title) = match self.page {
            Page::Instances => ("LIBRARY", "Versions"),
            Page::Settings => ("PREFERENCES", "Settings"),
            Page::Friends => ("SOCIAL", "Friends"),
            Page::Mods => ("CONTENT", "Mods"),
            Page::Market => ("MARKETPLACE", "Market"),
            Page::Downloads => ("LIBRARY", "Downloads"),
            Page::Console => ("DEVELOPER", "Console"),
            Page::Server => ("MULTIPLAYER", "Server"),
            Page::Guard => ("SECURITY", "Guard"),
            Page::CrashFixes => ("SECURITY", "Crash fixes"),
            Page::Looks => ("CUSTOMISE", "Wardrobe"),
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
            V_LIGHT,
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

        if self.page != Page::Friends {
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
                    alpha(V_MAIN, (30.0 * chip_hover) as u8),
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
                Stroke::new(1.0, cx_mix(BORDER, alpha(V_LIGHT, 150), chip_hover)),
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
                painter.rect_filled(thumb, Rounding::same(6.0), alpha(V_MAIN, 80));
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
                Page::Looks => {
                    let h = animated.height().max(120.0);
                    egui::ScrollArea::vertical()
                        .id_salt("cine-legacy-looks")
                        .max_height(h)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            self.page_looks(ui);
                        });
                }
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
                Rounding::same(corner),
                alpha(Color32::from_rgb(8, 5, 16), (fade * 60.0) as u8),
            );
        }
        self.cinematic_rail(ui, rect);
    }

    pub(super) fn cinematic_rail(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let painter = ui.painter().with_clip_rect(rect);
        let rail = Rect::from_min_max(
            rect.left_top(),
            egui::pos2(rect.left() + CX_RAIL_W, rect.bottom()),
        );
        painter.rect_filled(
            rail,
            Rounding {
                nw: 16.0,
                sw: 16.0,
                ne: 0.0,
                se: 0.0,
            },
            OBS_SIDE,
        );
        painter.line_segment(
            [
                egui::pos2(rail.right(), rail.top() + 10.0),
                egui::pos2(rail.right(), rail.bottom() - 10.0),
            ],
            Stroke::new(1.0, alpha(Color32::WHITE, 16)),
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
                painter.rect_filled(
                    r,
                    Rounding::same(10.0),
                    Color32::from_rgba_unmultiplied(255, 255, 255, (22.0 * lit) as u8),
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
                    alpha(V_LIGHT, (255.0 * lit) as u8),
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

        // Divider above Settings, pinned to the bottom.
        let bottom_y = rail.bottom() - 44.0;
        painter.line_segment(
            [
                egui::pos2(rail.left() + 14.0, bottom_y - 30.0),
                egui::pos2(rail.right() - 14.0, bottom_y - 30.0),
            ],
            Stroke::new(1.0, alpha(Color32::WHITE, 14)),
        );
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
            painter.rect_filled(r, Rounding::same(10.0), Color32::from_rgba_unmultiplied(255, 255, 255, (22.0 * lit) as u8));
            let bar = Rect::from_min_size(egui::pos2(rail.left(), r.center().y - 9.0), Vec2::new(3.0, 18.0));
            painter.rect_filled(bar, Rounding { nw: 0.0, sw: 0.0, ne: 4.0, se: 4.0 }, alpha(V_LIGHT, (255.0 * lit) as u8));
        }
        let ink = cx_mix(cx_mix(OBS_TXT3, Color32::from_rgb(228, 228, 231), hover), Color32::WHITE, lit);
        cx_side_icon(&painter, 7, r.center(), 7.2, ink);
        if hit.clicked() && ready {
            self.go(Page::Settings);
        }
    }

    // ---------------------------------------------------------- top bar --

    pub(super) fn cinematic_top_bar(&mut self, ui: &mut egui::Ui) {
        let full = ui.max_rect();
        let painter = ui.painter().with_clip_rect(full);
        let bar_h = 56.0;
        let top = full.top();
        let center_y = top + bar_h * 0.5;
        let left = full.left() + CX_RAIL_W + 24.0;
        let right = full.right() - 24.0;

        // Social links: X, Discord, Instagram, TikTok, Twitch, YouTube.
        let socials: [&str; 6] = ["Twitter", "Discord", "Instagram", "TikTok", "Twitch", "YouTube"];
        let mut x = left;
        for (kind, name) in socials.iter().enumerate() {
            let cell = Rect::from_center_size(egui::pos2(x + 8.0, center_y), Vec2::new(22.0, 22.0));
            let hit = ui
                .interact(cell, egui::Id::new(("social", *name)), Sense::click())
                .on_hover_text(*name);
            if hit.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            let hover = ui.ctx().animate_bool_with_time(
                egui::Id::new(("social-hover", *name)),
                hit.hovered(),
                0.15,
            );
            let ink = cx_mix(OBS_TXT3, OBS_TXT, hover);
            cx_social_icon(&painter, kind, cell.center(), 7.2, ink);
            if hit.clicked() {
                match *name {
                    "Discord" => open_url(DISCORD_INVITE),
                    _ => open_url("https://noxilclient.github.io/"),
                }
            }
            x += 28.0;
        }

        // Separator.
        let sep_x = x + 8.0;
        painter.line_segment(
            [
                egui::pos2(sep_x, center_y - 7.0),
                egui::pos2(sep_x, center_y + 7.0),
            ],
            Stroke::new(1.0, alpha(Color32::WHITE, 26)),
        );

        // Live online players: you plus your online friends.
        let friends_online = self.friends.friends.iter().filter(|f| f.online).count();
        let online = if self.session.is_some() || !self.config.username.trim().is_empty() {
            1 + friends_online
        } else {
            friends_online
        };
        let online_text = if online == 1 {
            "1 player online".to_string()
        } else {
            format!("{} players online", online)
        };
        let status_font = FontId::proportional(11.4);
        let dot = egui::pos2(sep_x + 16.0, center_y);
        let dot_pulse = 0.5 + 0.5 * (self.time * 2.0).sin();
        radial_glow(&painter, dot, 9.0 + 2.0 * dot_pulse, GREEN, (60.0 + 30.0 * dot_pulse) as u8);
        painter.circle_filled(dot, 3.4, GREEN);
        let status_x = dot.x + 11.0;
        painter.text(
            egui::pos2(status_x, center_y),
            Align2::LEFT_CENTER,
            &online_text,
            status_font.clone(),
            OBS_TXT2,
        );
        let status_right = status_x + cx_text_width(&painter, &online_text, &status_font) + 6.0;

        // Window controls: minimize and close.
        let controls = Rect::from_min_size(
            egui::pos2(right - 64.0, center_y - 15.0),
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
                    Color32::from_rgba_unmultiplied(239, 68, 68, (200.0 * hover_t) as u8)
                } else {
                    alpha(Color32::WHITE, (20.0 * hover_t) as u8)
                };
                painter.rect_filled(cell.shrink(2.0), Rounding::same(8.0), fill);
            }
            let ink = cx_mix(OBS_TXT3, OBS_TXT, hover_t);
            let c = cell.center();
            let stroke = Stroke::new(1.5, ink);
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

        // Account profile pill.
        let signed_in = self.session.is_some();
        let display_name = self
            .session
            .as_ref()
            .map(|s| s.username.clone())
            .filter(|n| !n.trim().is_empty())
            .unwrap_or_else(|| "Sign in".to_string());
        let name_font = FontId::proportional(11.6);
        let pill_w = (cx_text_width(&painter, &display_name, &name_font) + 86.0).clamp(112.0, 200.0);
        let pill = Rect::from_min_size(
            egui::pos2(controls.left() - 10.0 - pill_w, center_y - 17.0),
            Vec2::new(pill_w, 34.0),
        );
        let pill_hit = ui
            .interact(pill, egui::Id::new("profile-pill"), Sense::click())
            .on_hover_text("Account");
        if pill_hit.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        let pill_hover = ui.ctx().animate_bool_with_time(
            egui::Id::new("profile-pill-hover"),
            pill_hit.hovered() || self.profile_menu,
            0.15,
        );
        painter.rect_filled(
            pill,
            Rounding::same(10.0),
            cx_mix(Color32::from_rgb(24, 18, 38), OBS_HOVER, pill_hover),
        );
        painter.rect_stroke(
            pill,
            Rounding::same(10.0),
            Stroke::new(
                1.0,
                cx_mix(alpha(Color32::WHITE, 20), alpha(V_LIGHT, 160), pill_hover),
            ),
        );
        let avatar = Rect::from_min_size(
            egui::pos2(pill.left() + 7.0, pill.top() + 7.0),
            Vec2::splat(20.0),
        );
        if let Some(head) = &self.head {
            rounded_image(&painter, head, avatar, uv_full(), 4.0, Color32::WHITE);
        } else {
            painter.rect_filled(avatar, Rounding::same(4.0), alpha(V_MAIN, 170));
            let initial = display_name
                .chars()
                .next()
                .unwrap_or('N')
                .to_uppercase()
                .next()
                .unwrap_or('N');
            painter.text(
                avatar.center(),
                Align2::CENTER_CENTER,
                initial.to_string(),
                display_font(9.5),
                Color32::WHITE,
            );
        }
        painter.text(
            egui::pos2(avatar.right() + 8.0, pill.center().y),
            Align2::LEFT_CENTER,
            cx_truncate(&painter, &display_name, &name_font, pill.width() - 72.0),
            name_font,
            cx_mix(OBS_TXT, Color32::WHITE, pill_hover),
        );
        painter.circle_filled(
            egui::pos2(pill.right() - 24.0, pill.center().y),
            2.8,
            if signed_in { GREEN } else { OBS_TXT3 },
        );
        cx_chevron(
            &painter,
            egui::pos2(pill.right() - 13.0, pill.center().y),
            3.0,
            cx_mix(OBS_TXT3, OBS_TXT2, pill_hover),
        );
        if pill_hit.clicked() && self.time > 0.8 {
            self.profile_menu = !self.profile_menu;
        }

        // Profile dropdown.
        if self.profile_menu {
            let menu_w = 232.0;
            let menu_h = if signed_in { 152.0 } else { 104.0 };
            let menu = Rect::from_min_size(
                egui::pos2((pill.right() - menu_w).max(left), pill.bottom() + 8.0),
                Vec2::new(menu_w, menu_h),
            );
            painter.rect_filled(
                menu.translate(Vec2::new(0.0, 6.0)),
                Rounding::same(12.0),
                alpha(Color32::BLACK, 90),
            );
            painter.rect_filled(menu, Rounding::same(12.0), Color32::from_rgb(24, 18, 38));
            painter.rect_stroke(
                menu,
                Rounding::same(12.0),
                Stroke::new(1.0, alpha(Color32::WHITE, 26)),
            );

            let coins = self
                .market
                .state
                .as_ref()
                .map(|st| st.coins)
                .filter(|_| signed_in);
            let coins_text = match coins {
                Some(c) => human(c),
                None => "—".to_string(),
            };
            painter.text(
                egui::pos2(menu.left() + 14.0, menu.top() + 20.0),
                Align2::LEFT_CENTER,
                "Noxil Coins",
                FontId::proportional(10.6),
                OBS_TXT2,
            );
            painter.text(
                egui::pos2(menu.right() - 14.0, menu.top() + 20.0),
                Align2::RIGHT_CENTER,
                format!("♦ {}", coins_text),
                FontId::proportional(11.4),
                V_PALE,
            );
            let entries: Vec<(&str, usize)> = if signed_in {
                vec![("Open Wardrobe", 0), ("Switch Account", 1), ("Log Out", 2)]
            } else {
                vec![("Sign In", 1)]
            };
            let mut y = menu.top() + 42.0;
            let mut clicked: Option<usize> = None;
            for (label, action) in entries {
                let row = Rect::from_min_size(
                    egui::pos2(menu.left() + 6.0, y),
                    Vec2::new(menu.width() - 12.0, 32.0),
                );
                let hit = ui.interact(row, egui::Id::new(("profile-item", label)), Sense::click());
                if hit.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                let hov = ui.ctx().animate_bool_with_time(
                    egui::Id::new(("profile-item-hover", label)),
                    hit.hovered(),
                    0.12,
                );
                if hov > 0.01 {
                    painter.rect_filled(row, Rounding::same(8.0), alpha(Color32::WHITE, (14.0 * hov) as u8));
                }
                let ink = if action == 2 { Color32::from_rgb(248, 113, 113) } else { cx_mix(OBS_TXT2, OBS_TXT, hov) };
                painter.text(
                    egui::pos2(row.left() + 10.0, row.center().y),
                    Align2::LEFT_CENTER,
                    label,
                    FontId::proportional(11.4),
                    ink,
                );
                if hit.clicked() {
                    clicked = Some(action);
                }
                y += 35.0;
            }
            let pointer = ui.ctx().pointer_latest_pos();
            let clicked_out = ui.ctx().input(|i| i.pointer.any_click())
                && pointer.map(|p| !menu.contains(p) && !pill.contains(p)).unwrap_or(false);
            if ui.ctx().input(|i| i.key_pressed(egui::Key::Escape)) || clicked_out {
                self.profile_menu = false;
            }
            if let Some(action) = clicked {
                self.profile_menu = false;
                match action {
                    0 => self.go(Page::Looks),
                    1 => self.accounts_open = true,
                    _ => self.sign_out(),
                }
            }
        }

        // Drag zones for the frameless window.
        let drag_zone = Rect::from_min_max(
            egui::pos2(status_right + 4.0, top + 8.0),
            egui::pos2(pill.left() - 8.0, top + bar_h - 8.0),
        );
        let drag = ui.interact(drag_zone, egui::Id::new("cinematic-drag"), Sense::click_and_drag());
        if drag.drag_started() {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
        }
        if drag.double_clicked() {
            let maximized = ui.ctx().input(|i| i.viewport().maximized.unwrap_or(false));
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
        }
        let drag2 = ui.interact(
            Rect::from_min_max(egui::pos2(left - 4.0, top + 4.0), egui::pos2(left, top + bar_h)),
            egui::Id::new("cinematic-drag-edge"),
            Sense::click_and_drag(),
        );
        if drag2.drag_started() {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
        }
    }

    // -------------------------------------------------------------- home --

    pub(super) fn cinematic_home(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let painter = ui.painter().with_clip_rect(rect);
        let left = rect.left() + CX_RAIL_W + 24.0;
        let right = rect.right() - 24.0;
        let top = rect.top() + 56.0 + 12.0;
        let bottom = rect.bottom() - 24.0;
        let content_w = (right - left).max(420.0);
        let content_h = (bottom - top).max(300.0);
        let ready = self.time > 0.8;
        let enter_t = self.page_enter;
        let enter = move |delay: f32| -> f32 {
            let t = ((enter_t - delay) / 0.55).clamp(0.0, 1.0);
            1.0 - (1.0 - t).powi(3)
        };

        let quick_h = 60.0;
        let news_card_h = (content_h * 0.25).clamp(118.0, 168.0);
        let news_top = bottom - news_card_h;
        let label_y = news_top - 24.0;
        let hero_top = top + quick_h + 12.0;
        let hero_h = (label_y - 12.0 - hero_top).clamp(210.0, 340.0);
        let hero = Rect::from_min_size(
            egui::pos2(left, hero_top + (1.0 - enter(0.0)) * 12.0),
            Vec2::new(content_w, hero_h),
        );

        // ------------------------------------------------ QUICKPLAY BAR --
        let qp_bar = Rect::from_min_size(
            egui::pos2(left, top + (1.0 - enter(0.0)) * 8.0),
            Vec2::new(content_w, quick_h),
        );
        painter.rect_filled(qp_bar, Rounding::same(14.0), Color32::from_rgb(15, 15, 19));
        painter.rect_stroke(
            qp_bar,
            Rounding::same(14.0),
            Stroke::new(1.0, alpha(Color32::WHITE, 16)),
        );
        paint_display_text(
            &painter,
            qp_bar.left() + 18.0,
            qp_bar.center().y - 4.5,
            "QUICKPLAY",
            display_font(7.2),
            OBS_TXT3,
            1.4,
        );
        let mut pill_x = qp_bar.left() + 118.0;
        let pill_area_right = qp_bar.right() - 12.0;
        let instances: Vec<Instance> = self.instances.clone();
        let mut picked: Option<usize> = None;
        if instances.is_empty() {
            painter.text(
                egui::pos2(pill_x, qp_bar.center().y),
                Align2::LEFT_CENTER,
                "No instances yet",
                FontId::proportional(10.6),
                OBS_TXT3,
            );
        } else {
            for (index, inst) in instances.iter().enumerate() {
                let label = inst.name.clone();
                let font = FontId::proportional(10.8);
                let pw = cx_text_width(&painter, &label, &font) + 54.0;
                if pill_x + pw > pill_area_right {
                    break;
                }
                let pr = Rect::from_min_size(
                    egui::pos2(pill_x, qp_bar.center().y - 17.0),
                    Vec2::new(pw, 34.0),
                );
                let hit = ui
                    .interact(pr, egui::Id::new(("qp-instance", index)), Sense::click())
                    .on_hover_text(format!("{} · {}", inst.mc_version, inst.loader));
                if hit.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                let hov = ui.ctx().animate_bool_with_time(
                    egui::Id::new(("qp-instance-hover", index)),
                    hit.hovered(),
                    0.15,
                );
                let selected = index == self.selected;
                painter.rect_filled(
                    pr,
                    Rounding::same(10.0),
                    cx_mix(OBS_CARD, OBS_HOVER, hov),
                );
                painter.rect_stroke(
                    pr,
                    Rounding::same(10.0),
                    Stroke::new(
                        1.0,
                        if selected {
                            alpha(V_LIGHT, 170)
                        } else {
                            cx_mix(alpha(Color32::WHITE, 16), alpha(V_LIGHT, 110), hov)
                        },
                    ),
                );
                let thumb = Rect::from_min_size(
                    egui::pos2(pr.left() + 6.0, pr.center().y - 11.0),
                    Vec2::splat(22.0),
                );
                if let Some(texture) = version_art_path(&inst.mc_version)
                    .and_then(|path| self.instance_icon(ui.ctx(), &path.to_string_lossy()))
                {
                    rounded_image(&painter, &texture, thumb, cover_uv(texture.size(), thumb), 5.0, Color32::WHITE);
                } else {
                    painter.rect_filled(thumb, Rounding::same(5.0), alpha(V_MAIN, 110));
                    painter.text(
                        thumb.center(),
                        Align2::CENTER_CENTER,
                        inst.mc_version.chars().take(3).collect::<String>(),
                        FontId::proportional(7.4),
                        Color32::WHITE,
                    );
                }
                painter.text(
                    egui::pos2(thumb.right() + 8.0, pr.center().y),
                    Align2::LEFT_CENTER,
                    cx_truncate(&painter, &label, &font, pw - 42.0),
                    font,
                    cx_mix(OBS_TXT2, OBS_TXT, hov.max(if selected { 1.0 } else { 0.0 })),
                );
                if hit.clicked() && ready {
                    picked = Some(index);
                }
                pill_x += pw + 8.0;
            }
        }
        if let Some(index) = picked {
            self.select_instance(index);
        }

        // ------------------------------------------------------ HERO CARD --
        painter.rect_filled(hero, Rounding::same(16.0), Color32::from_rgb(15, 11, 22));
        if let Some(texture) = self.background.texture() {
            let breath = (self.time * 0.18).sin();
            let zoom = (self.config.background_zoom * (1.0 + 0.006 * breath)).max(1.0);
            let fx = (self.config.background_focus_x + 0.003 * (self.time * 0.09).sin()).clamp(0.0, 1.0);
            let fy = (self.config.background_focus_y + 0.002 * (self.time * 0.07).cos()).clamp(0.0, 1.0);
            let uv = cover_uv_focus(texture.size(), hero, [fx, fy], zoom);
            rounded_image(&painter, texture, hero, uv, 16.0, Color32::WHITE);
        }
        // Vignette + bottom gradient for contrast.
        rounded_gradient(
            &painter,
            hero,
            16.0,
            alpha(Color32::from_rgb(10, 10, 14), 110),
            Color32::TRANSPARENT,
            false,
        );
        let lower = Rect::from_min_max(
            egui::pos2(hero.left(), hero.top() + hero.height() * 0.42),
            hero.right_bottom(),
        );
        rounded_gradient(
            &painter,
            lower,
            16.0,
            Color32::TRANSPARENT,
            alpha(Color32::from_rgb(10, 10, 14), 220),
            false,
        );
        radial_glow(
            &painter,
            egui::pos2(hero.center().x, hero.center().y - 14.0),
            170.0,
            V_MAIN,
            54,
        );

        // Lightweight drifting snow motes inside the banner.
        for i in 0..24u32 {
            let seed = i as f32 * 12.9898;
            let bx = (seed.sin() * 43758.547).fract().abs();
            let speed = 0.012 + (i % 5) as f32 * 0.006;
            let by = ((seed.cos() * 9631.17).fract().abs() + self.time * speed) % 1.0;
            let drift = (self.time * 0.35 + i as f32) .sin() * 6.0;
            let px = hero.left() + 8.0 + bx * (hero.width() - 16.0) + drift;
            let py = hero.top() + 6.0 + by * (hero.height() - 12.0);
            if px > hero.left() + 4.0 && px < hero.right() - 4.0 {
                let size = 1.2 + (i % 4) as f32 * 0.55;
                let a = 40.0 + ((i * 37) % 90) as f32;
                painter.circle_filled(egui::pos2(px, py), size, alpha(Color32::WHITE, a as u8));
            }
        }
        painter.rect_stroke(
            hero,
            Rounding::same(16.0),
            Stroke::new(1.0, alpha(Color32::WHITE, 22)),
        );

        // Floating Noxil emblem.
        let float = (self.time * 1.1).sin() * 3.0;
        let pulse = 0.5 + 0.5 * (self.time * 1.5).sin();
        let mark = egui::pos2(hero.center().x, hero.center().y - 44.0 + float);
        cx_gem(&painter, mark, 26.0 + pulse * 1.2, pulse);
        paint_display_text(
            &painter,
            mark.x - 21.0,
            mark.y + 34.0,
            "NOXIL",
            display_font(9.2),
            Color32::from_rgba_unmultiplied(236, 230, 250, 190),
            2.4,
        );

        // ------------------------------------------- SPLIT LAUNCH BUTTON --
        let inst = self.current();
        let loader = if inst.loader == "ornithe" {
            "Ornithe"
        } else if inst.loader == "vanilla" {
            "Vanilla"
        } else {
            "Fabric"
        };
        let launch_w = 324.0_f32.min(hero.width() - 48.0);
        let launch_h = 60.0;
        let launch = Rect::from_center_size(
            egui::pos2(hero.center().x, hero.bottom() - 24.0 - launch_h * 0.5),
            Vec2::new(launch_w, launch_h),
        );
        let arrow_w = 46.0;
        let main_rect = Rect::from_min_max(
            launch.left_top(),
            egui::pos2(launch.right() - arrow_w, launch.bottom()),
        );
        let arrow_rect = Rect::from_min_max(
            egui::pos2(launch.right() - arrow_w, launch.top()),
            launch.right_bottom(),
        );
        let main_hit = ui
            .interact(main_rect, egui::Id::new("launch-main"), Sense::click())
            .on_hover_text(if self.game_alive() { "Stop the game" } else { "Launch Minecraft" });
        let arrow_hit = ui
            .interact(arrow_rect, egui::Id::new("launch-arrow"), Sense::click())
            .on_hover_text("Choose version");
        if main_hit.hovered() || arrow_hit.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        let launching = self.launching.load(Ordering::Relaxed);
        let running = self.game_alive();
        let hovered = ui.ctx().animate_bool_with_time(
            egui::Id::new("launch-main-hover"),
            main_hit.hovered(),
            0.15,
        );
        let arrow_hover = ui.ctx().animate_bool_with_time(
            egui::Id::new("launch-arrow-hover"),
            arrow_hit.hovered() || self.version_menu,
            0.15,
        );
        let pressed = main_hit.is_pointer_button_down_on();
        let (from, to) = if running {
            (Color32::from_rgb(220, 38, 38), Color32::from_rgb(185, 28, 28))
        } else if launching {
            (GREEN_HOVER, Color32::from_rgb(21, 128, 61))
        } else {
            (
                cx_mix(GREEN, Color32::from_rgb(38, 211, 103), hovered),
                cx_mix(Color32::from_rgb(30, 185, 88), GREEN, hovered),
            )
        };
        // Soft emerald glow (red, and much weaker, while the game is running).
        if !running {
            let glow = 26.0 + hovered * 10.0;
            for (grow, op) in [(7.0, glow * 0.55), (2.0, glow)] {
                painter.rect_filled(
                    launch.expand(grow),
                    Rounding::same(12.0 + grow),
                    alpha(Color32::from_rgb(34, 197, 94), op as u8),
                );
            }
        }
        let body = launch.translate(Vec2::new(0.0, if pressed { 1.0 } else { 0.0 }));
        painter.rect_filled(
            body.translate(Vec2::new(0.0, 4.0)),
            Rounding::same(12.0),
            alpha(Color32::BLACK, 90),
        );
        rounded_gradient(&painter, body, 12.0, from, to, true);
        painter.line_segment(
            [
                egui::pos2(body.left() + 14.0, body.top() + 1.0),
                egui::pos2(body.right() - 14.0, body.top() + 1.0),
            ],
            Stroke::new(1.0, alpha(Color32::WHITE, 64)),
        );
        painter.rect_stroke(
            body,
            Rounding::same(12.0),
            Stroke::new(1.0, alpha(Color32::WHITE, 40)),
        );
        let divider_x = body.right() - arrow_w;
        painter.line_segment(
            [
                egui::pos2(divider_x, body.top() + 10.0),
                egui::pos2(divider_x, body.bottom() - 10.0),
            ],
            Stroke::new(1.0, alpha(Color32::BLACK, 50)),
        );
        if arrow_hover > 0.01 {
            painter.rect_filled(
                Rect::from_min_max(
                    egui::pos2(divider_x + 1.0, body.top() + 1.0),
                    egui::pos2(body.right() - 1.0, body.bottom() - 1.0),
                ),
                Rounding { nw: 0.0, sw: 0.0, ne: 11.0, se: 11.0 },
                alpha(Color32::BLACK, (34.0 * arrow_hover) as u8),
            );
        }
        let title = if running {
            "Stop Game".to_string()
        } else if launching {
            "Launching…".to_string()
        } else {
            "Launch Game".to_string()
        };
        let sub = format!("Noxil Client {} · {}", inst.mc_version, loader);
        painter.text(
            egui::pos2(body.left() + 20.0, body.center().y - 9.0),
            Align2::LEFT_CENTER,
            &title,
            display_font(14.6),
            Color32::WHITE,
        );
        painter.text(
            egui::pos2(body.left() + 20.0, body.center().y + 11.0),
            Align2::LEFT_CENTER,
            cx_truncate(&painter, &sub, &FontId::proportional(10.4), launch_w - arrow_w - 36.0),
            FontId::proportional(10.4),
            Color32::from_rgba_unmultiplied(255, 255, 255, 216),
        );
        cx_chevron(
            &painter,
            egui::pos2(divider_x + arrow_w * 0.5, body.center().y),
            4.0,
            Color32::WHITE,
        );
        if main_hit.clicked() && ready && !launching {
            if running {
                self.stop_game();
            } else {
                self.rocket_origin = Some(launch.center());
                self.play();
            }
        }
        if arrow_hit.clicked() && ready {
            self.version_menu = !self.version_menu;
        }

        // -------------------------------------------- NEWS & UPDATES GRID --
        paint_display_text(
            &painter,
            left + 1.0,
            label_y,
            "NEWS & UPDATES",
            display_font(7.8),
            OBS_TXT3,
            1.4,
        );
        let gap = 16.0;
        let cols = 3.0;
        let cw = ((content_w - gap * (cols - 1.0)) / cols).max(120.0);
        let site_count = self.site_news.len().min(3);
        for i in 0..3 {
            let cr_base = Rect::from_min_size(
                egui::pos2(
                    left + i as f32 * (cw + gap),
                    news_top + (1.0 - enter(0.12 + i as f32 * 0.05)) * 14.0,
                ),
                Vec2::new(cw, news_card_h),
            );
            let hit = ui.interact(cr_base, egui::Id::new(("news-card", i)), Sense::click());
            let hov = ui.ctx().animate_bool_with_time(
                egui::Id::new(("news-card-hover", i)),
                hit.hovered(),
                0.15,
            );
            let cr = cr_base.translate(Vec2::new(0.0, -2.0 * hov));
            if i < site_count {
                // Real news card loaded from the Noxil website.
                let (title, subtitle, tag) = {
                    let item = &self.site_news[i];
                    (item.title.clone(), item.subtitle.clone(), item.tag.clone())
                };
                painter.rect_filled(cr, Rounding::same(14.0), OBS_CARD);
                if let Some(Some(tex)) = self.site_news_textures.get(i) {
                    rounded_image(&painter, tex, cr, cover_uv(tex.size(), cr), 14.0, Color32::WHITE);
                } else {
                    rounded_gradient(
                        &painter,
                        cr,
                        14.0,
                        cx_mix(Color32::from_rgb(52, 26, 100), Color32::from_rgb(78, 38, 148), hov),
                        cx_mix(Color32::from_rgb(20, 12, 38), Color32::from_rgb(28, 16, 52), hov),
                        true,
                    );
                }
                rounded_gradient(
                    &painter,
                    cr,
                    14.0,
                    alpha(Color32::from_rgb(8, 5, 16), 20),
                    Color32::from_rgba_unmultiplied(8, 5, 16, 225),
                    false,
                );
                // Tag pill.
                let tag_text = if tag.trim().is_empty() { "NEWS".to_string() } else { tag.to_uppercase() };
                let tag_font = FontId::proportional(8.2);
                let tag_w = cx_text_width(&painter, &tag_text, &tag_font) + 16.0;
                let tag_rect = Rect::from_min_size(
                    egui::pos2(cr.left() + 12.0, cr.top() + 12.0),
                    Vec2::new(tag_w, 20.0),
                );
                painter.rect_filled(tag_rect, Rounding::same(6.0), Color32::from_rgba_unmultiplied(139, 92, 246, 220));
                painter.text(
                    tag_rect.center(),
                    Align2::CENTER_CENTER,
                    &tag_text,
                    tag_font,
                    Color32::WHITE,
                );
                let tf = display_font(11.4);
                let sf = FontId::proportional(9.4);
                painter.text(
                    egui::pos2(cr.left() + 14.0, cr.bottom() - 32.0),
                    Align2::LEFT_CENTER,
                    cx_truncate(&painter, &title, &tf, cw - 28.0),
                    tf,
                    Color32::WHITE,
                );
                if !subtitle.is_empty() {
                    painter.text(
                        egui::pos2(cr.left() + 14.0, cr.bottom() - 15.0),
                        Align2::LEFT_CENTER,
                        cx_truncate(&painter, &subtitle, &sf, cw - 28.0),
                        sf,
                        Color32::from_rgb(198, 192, 216),
                    );
                }
                painter.rect_stroke(
                    cr,
                    Rounding::same(14.0),
                    Stroke::new(
                        1.0,
                        cx_mix(alpha(Color32::WHITE, 18), alpha(V_MAIN, 170), hov),
                    ),
                );
            } else {
                // Empty placeholder card (until the website has news).
                painter.rect_filled(
                    cr,
                    Rounding::same(14.0),
                    cx_mix(OBS_CARD, Color32::from_rgb(30, 22, 48), hov),
                );
                let img_h = news_card_h * 0.56;
                let img_rect = Rect::from_min_max(
                    cr.left_top() + Vec2::new(1.0, 1.0),
                    egui::pos2(cr.right() - 1.0, cr.top() + img_h),
                );
                painter.rect_filled(
                    img_rect,
                    Rounding { nw: 13.0, ne: 13.0, sw: 0.0, se: 0.0 },
                    cx_mix(OBS_SKEL, Color32::from_rgb(38, 28, 60), hov),
                );
                // Shimmer sweep on the image header.
                let sweep = ((self.time * 0.55 + i as f32 * 0.4) % 1.6) / 1.6;
                if sweep < 1.0 {
                    let sx = img_rect.left() - 60.0 + sweep * (img_rect.width() + 120.0);
                    painter.add(egui::Shape::convex_polygon(
                        vec![
                            egui::pos2(sx, img_rect.top()),
                            egui::pos2(sx + 34.0, img_rect.top()),
                            egui::pos2(sx + 14.0, img_rect.bottom()),
                            egui::pos2(sx - 20.0, img_rect.bottom()),
                        ],
                        Color32::from_rgba_unmultiplied(255, 255, 255, 8),
                        Stroke::NONE,
                    ));
                }
                painter.line_segment(
                    [
                        egui::pos2(cr.left() + 1.0, cr.top() + img_h),
                        egui::pos2(cr.right() - 1.0, cr.top() + img_h),
                    ],
                    Stroke::new(1.0, alpha(Color32::WHITE, 12)),
                );
                let bar_x = cr.left() + 16.0;
                let bars_top = cr.top() + img_h + 16.0;
                let bar = |w: f32, y: f32| {
                    painter.rect_filled(
                        Rect::from_min_size(egui::pos2(bar_x, y), Vec2::new(w, 8.0)),
                        Rounding::same(4.0),
                        Color32::from_rgb(40, 31, 60),
                    );
                };
                bar((cw - 32.0) * (0.72 + 0.05 * hov), bars_top);
                bar((cw - 32.0) * 0.46, bars_top + 16.0);
                painter.rect_stroke(
                    cr,
                    Rounding::same(14.0),
                    Stroke::new(1.0, cx_mix(alpha(Color32::WHITE, 16), alpha(V_MAIN, 130), hov)),
                );
            }
            let _ = &hit;
        }

        // ------------------------------------------ VERSION DROPDOWN --
        if self.version_menu {
            let items: Vec<Instance> = self.instances.clone();
            let count = items.len().max(1);
            let menu_w = 264.0;
            let row_h = 36.0;
            let menu_h = count as f32 * row_h + 14.0;
            let mut menu = Rect::from_min_size(
                egui::pos2(
                    (launch.right() - menu_w).max(left),
                    launch.bottom() + 8.0,
                ),
                Vec2::new(menu_w, menu_h),
            );
            if menu.bottom() > rect.bottom() - 8.0 {
                menu = Rect::from_min_size(
                    egui::pos2(menu.left(), launch.top() - 8.0 - menu_h),
                    Vec2::new(menu_w, menu_h),
                );
            }
            self.frost_menu_backdrop(&painter, menu);
            let mut chosen: Option<usize> = None;
            let mut y = menu.top() + 7.0;
            for (index, item) in items.iter().enumerate() {
                let row = Rect::from_min_size(
                    egui::pos2(menu.left() + 6.0, y),
                    Vec2::new(menu.width() - 12.0, row_h - 2.0),
                );
                let hit = ui.interact(row, egui::Id::new(("version-row", index)), Sense::click());
                if hit.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                let hov = ui.ctx().animate_bool_with_time(
                    egui::Id::new(("version-row-hover", index)),
                    hit.hovered(),
                    0.12,
                );
                if hov > 0.01 {
                    painter.rect_filled(row, Rounding::same(8.0), alpha(Color32::WHITE, (14.0 * hov) as u8));
                }
                let selected = index == self.selected;
                let item_loader = if item.loader == "ornithe" {
                    "Ornithe"
                } else if item.loader == "vanilla" {
                    "Vanilla"
                } else {
                    "Fabric"
                };
                let label = format!("{} · {}", item.mc_version, item_loader);
                painter.text(
                    egui::pos2(row.left() + 10.0, row.center().y - 6.0),
                    Align2::LEFT_CENTER,
                    cx_truncate(&painter, &item.name, &FontId::proportional(11.0), row.width() - 46.0),
                    FontId::proportional(11.0),
                    if selected { OBS_TXT } else { cx_mix(OBS_TXT2, OBS_TXT, hov) },
                );
                painter.text(
                    egui::pos2(row.left() + 10.0, row.center().y + 7.0),
                    Align2::LEFT_CENTER,
                    cx_truncate(&painter, &label, &FontId::proportional(9.0), row.width() - 46.0),
                    FontId::proportional(9.0),
                    OBS_TXT3,
                );
                if selected {
                    let c = egui::pos2(row.right() - 14.0, row.center().y);
                    let stroke = Stroke::new(1.8, V_LIGHT);
                    painter.line_segment([c + Vec2::new(-4.5, 0.0), c + Vec2::new(-1.5, 3.2)], stroke);
                    painter.line_segment([c + Vec2::new(-1.5, 3.2), c + Vec2::new(4.5, -3.4)], stroke);
                }
                if hit.clicked() {
                    chosen = Some(index);
                }
                y += row_h;
            }
            let pointer = ui.ctx().pointer_latest_pos();
            let clicked_out = ui.ctx().input(|i| i.pointer.any_click())
                && pointer
                    .map(|p| !menu.contains(p) && !arrow_rect.contains(p))
                    .unwrap_or(false);
            if ui.ctx().input(|i| i.key_pressed(egui::Key::Escape)) || clicked_out {
                self.version_menu = false;
            }
            if let Some(index) = chosen {
                self.version_menu = false;
                self.select_instance(index);
            }
        }
    }

    /// Dark glass backdrop of floating menus (no blur, keeps frames cheap).
    fn frost_menu_backdrop(&self, painter: &egui::Painter, menu: Rect) {
        painter.rect_filled(
            menu.translate(Vec2::new(0.0, 8.0)),
            Rounding::same(12.0),
            alpha(Color32::BLACK, 100),
        );
        painter.rect_filled(menu, Rounding::same(12.0), Color32::from_rgb(24, 18, 38));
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
            Color32::from_rgba_unmultiplied(16, 11, 30, 199),
            alpha(V_LIGHT, 64),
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
            Stroke::new(1.0, alpha(V_LIGHT, 58)),
        );
        painter.text(
            badge.center(),
            Align2::CENTER_CENTER,
            range,
            badge_font,
            Color32::from_rgb(232, 224, 250),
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
                V_MAIN,
                (70.0 * reveal) as u8,
            );
            painter.circle_filled(
                egui::pos2(dot_x, cy),
                1.8,
                alpha(V_MAIN, (255.0 * reveal) as u8),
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
                V_LIGHT,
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
                    radial_glow(&painter, rect.center(), 20.0, V_MAIN, (60.0 * hover) as u8);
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
        let mut select_request: Option<usize> = None;
        let mut create_draft = false;
        let mut create_version: Option<String> = None;

        let scroll_out = egui::ScrollArea::vertical()
            .id_salt("cine-instances-scroll")
            .max_height(area.height().max(120.0))
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_width(inner_w);
                ui.spacing_mut().item_spacing = Vec2::new(0.0, 0.0);

                // ---- Create panel ----
                let create_h = 170.0;
                let (panel, _) =
                    ui.allocate_exact_size(Vec2::new(inner_w, create_h), Sense::hover());
                let p = ui.painter().with_clip_rect(area);
                cx_card(&p, panel, 16.0, PANEL, BORDER, 0.0);
                let preview = Rect::from_min_size(
                    panel.left_top() + Vec2::new(14.0, 14.0),
                    Vec2::new(236.0, 142.0),
                );
                let art = version_art_path(&self.draft.mc_version)
                    .and_then(|path| self.instance_icon(ui.ctx(), &path.to_string_lossy()));
                if let Some(texture) = art {
                    rounded_image(
                        &p,
                        &texture,
                        preview,
                        cover_uv(texture.size(), preview),
                        12.0,
                        Color32::WHITE,
                    );
                } else {
                    rounded_gradient(
                        &p,
                        preview,
                        12.0,
                        Color32::from_rgb(52, 35, 86),
                        Color32::from_rgb(18, 11, 30),
                        false,
                    );
                }
                p.rect_stroke(
                    preview,
                    Rounding::same(12.0),
                    Stroke::new(1.0, alpha(Color32::WHITE, 40)),
                );
                let tag = Rect::from_min_size(
                    preview.left_top() + Vec2::new(8.0, 8.0),
                    Vec2::new(82.0, 20.0),
                );
                p.rect_filled(
                    tag,
                    Rounding::same(10.0),
                    Color32::from_rgba_unmultiplied(10, 8, 18, 175),
                );
                p.text(
                    tag.center(),
                    Align2::CENTER_CENTER,
                    format!("Minecraft {}", self.draft.mc_version),
                    FontId::proportional(8.8),
                    Color32::WHITE,
                );

                let mid_left = preview.right() + 20.0;
                let btn_w = 176.0;
                let mid_right = panel.right() - 14.0 - btn_w - 18.0;
                let mid_w = (mid_right - mid_left).max(260.0);
                let mid_top = panel.top() + 16.0;
                cx_outline(
                    &p,
                    egui::pos2(mid_left, mid_top + 8.0),
                    Align2::LEFT_CENTER,
                    "CREATE INSTANCE",
                    display_font(12.2),
                    Color32::WHITE,
                    0.9,
                );
                p.text(
                    egui::pos2(mid_right, mid_top + 8.0),
                    Align2::RIGHT_CENTER,
                    "Pick a loader and build for your next profile",
                    FontId::proportional(9.8),
                    DIM,
                );
                let seg_rect = Rect::from_min_size(
                    egui::pos2(mid_left, mid_top + 22.0),
                    Vec2::new(mid_w.min(320.0), 32.0),
                );
                let selected_loader = match self.draft.loader.as_str() {
                    "ornithe" => 1,
                    "vanilla" => 2,
                    _ => 0,
                };
                if let Some(i) = cx_segment_row(
                    ui,
                    &p,
                    seg_rect,
                    "draft-loader",
                    &["Fabric", "Ornithe", "Vanilla"],
                    selected_loader,
                    9.8,
                ) {
                    self.draft.loader = match i {
                        1 => "ornithe",
                        2 => "vanilla",
                        _ => "fabric",
                    }
                    .into();
                    if self.draft.loader == "ornithe" {
                        self.draft.mc_version = "1.8.9".into();
                    }
                }
                p.text(
                    egui::pos2(mid_left, mid_top + 70.0),
                    Align2::LEFT_CENTER,
                    "Your mods and settings stay separate for each instance.",
                    FontId::proportional(9.8),
                    MUTED,
                );
                let row_y = panel.bottom() - 14.0 - 34.0;
                p.text(
                    egui::pos2(mid_left, row_y - 11.0),
                    Align2::LEFT_CENTER,
                    "BUILD",
                    FontId::proportional(8.2),
                    DIM,
                );
                let build_rect = Rect::from_min_size(
                    egui::pos2(mid_left, row_y),
                    Vec2::new(104.0, 34.0),
                );
                let name_rect = Rect::from_min_max(
                    egui::pos2(build_rect.right() + 9.0, row_y),
                    egui::pos2(mid_right, row_y + 34.0),
                );
                p.text(
                    egui::pos2(name_rect.left(), row_y - 11.0),
                    Align2::LEFT_CENTER,
                    "NAME",
                    FontId::proportional(8.2),
                    DIM,
                );
                rounded_gradient(
                    &p,
                    preview,
                    0.0,
                    Color32::TRANSPARENT,
                    alpha(Color32::from_rgb(8, 5, 16), 0),
                    false,
                );
                ui.scope_builder(egui::UiBuilder::new().max_rect(build_rect), |ui| {
                    ui.spacing_mut().interact_size.y = 32.0;
                    ui.spacing_mut().button_padding = Vec2::new(11.0, 7.0);
                    egui::ComboBox::from_id_salt("cine-build-version")
                        .selected_text(
                            RichText::new(self.draft.mc_version.clone())
                                .size(11.2)
                                .color(INK),
                        )
                        .show_ui(ui, |ui| {
                            for version in instance::K_VERSIONS {
                                if ui
                                    .selectable_label(
                                        self.draft.mc_version == *version,
                                        RichText::new(*version).size(11.2),
                                    )
                                    .clicked()
                                {
                                    self.draft.mc_version = (*version).to_string();
                                    if self.draft.loader == "ornithe"
                                        && self.draft.mc_version != "1.8.9"
                                    {
                                        self.draft.loader = "fabric".into();
                                    }
                                }
                            }
                        });
                });
                ui.scope_builder(egui::UiBuilder::new().max_rect(name_rect), |ui| {
                    ui.add_sized(
                        [name_rect.width(), 34.0],
                        egui::TextEdit::singleline(&mut self.draft.name)
                            .hint_text("Instance name")
                            .margin(egui::Margin::symmetric(10.0, 7.0)),
                    );
                });
                let btn = Rect::from_min_size(
                    egui::pos2(panel.right() - 14.0 - btn_w, panel.bottom() - 14.0 - 44.0),
                    Vec2::new(btn_w, 44.0),
                );
                let bhit = ui.interact(btn, egui::Id::new("cine-create-instance"), Sense::click());
                if bhit.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                let bh = ui.ctx().animate_bool_with_time(
                    egui::Id::new("cine-create-hover"),
                    bhit.hovered(),
                    0.15,
                );
                if bh > 0.01 {
                    for (grow, op) in [(5.0, 16.0), (1.5, 26.0)] {
                        p.rect_filled(
                            btn.expand(grow),
                            Rounding::same(12.0 + grow),
                            alpha(V_MAIN, (op * bh) as u8),
                        );
                    }
                }
                let b = btn.translate(Vec2::new(0.0, if bhit.is_pointer_button_down_on() { 1.5 } else { 0.0 }));
                rounded_gradient(
                    &p,
                    b,
                    12.0,
                    cx_mix(V_DEEP, Color32::from_rgb(142, 72, 248), bh),
                    cx_mix(Color32::from_rgb(147, 51, 234), Color32::from_rgb(170, 84, 248), bh),
                    true,
                );
                p.line_segment(
                    [
                        egui::pos2(b.left() + 14.0, b.top() + 1.0),
                        egui::pos2(b.right() - 14.0, b.top() + 1.0),
                    ],
                    Stroke::new(1.0, alpha(Color32::WHITE, 76)),
                );
                p.rect_stroke(b, Rounding::same(12.0), Stroke::new(1.0, alpha(V_PALE, 84)));
                cx_outline(
                    &p,
                    b.center(),
                    Align2::CENTER_CENTER,
                    "CREATE INSTANCE",
                    display_font(11.2),
                    Color32::WHITE,
                    0.8,
                );
                if bhit.clicked() {
                    create_draft = true;
                }

                // ---- Your instances ----
                ui.add_space(14.0);
                let (head1, _) = ui.allocate_exact_size(Vec2::new(inner_w, 18.0), Sense::hover());
                let hp = ui.painter().with_clip_rect(area);
                let lw = display_text_width(&hp, "YOUR INSTANCES", display_font(9.5), 1.4);
                paint_display_text(
                    &hp,
                    head1.left() + 1.0,
                    head1.top() + 2.0,
                    "YOUR INSTANCES",
                    display_font(9.5),
                    V_LIGHT,
                    1.4,
                );
                hp.text(
                    egui::pos2(head1.left() + lw + 12.0, head1.top() + 9.0),
                    Align2::LEFT_CENTER,
                    format!("{} installed", self.instances.len()),
                    FontId::proportional(10.0),
                    DIM,
                );
                ui.add_space(6.0);
                let inst_cols = ((inner_w / 230.0).floor() as usize).clamp(2, 5);
                let inst_w = (inner_w - (inst_cols - 1) as f32 * 10.0) / inst_cols as f32;
                let listed = self.instances.clone();
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(10.0, 10.0);
                    for (index, item) in listed.iter().enumerate() {
                        let (rect, response) =
                            ui.allocate_exact_size(Vec2::new(inst_w, 66.0), Sense::click());
                        let ctx = ui.ctx().clone();
                        let selected = index == self.selected;
                        let hover = ctx.animate_bool_with_time(
                            egui::Id::new(("cine-inst-hover", index)),
                            response.hovered() || selected,
                            0.15,
                        );
                        if response.hovered() {
                            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        let custom = self.instance_icon(&ctx, &item.icon_path);
                        let art = custom.or_else(|| {
                            version_art_path(&item.mc_version).and_then(|path| {
                                self.instance_icon(&ctx, &path.to_string_lossy())
                            })
                        });
                        let p = ui.painter().with_clip_rect(Rect::from_min_max(
                            rect.min - Vec2::new(2.0, 2.0),
                            rect.max + Vec2::new(2.0, 4.0),
                        ));
                        let r = rect.translate(Vec2::new(0.0, -2.0 * hover));
                        cx_card(
                            &p,
                            r,
                            12.0,
                            if selected {
                                Color32::from_rgba_unmultiplied(28, 18, 50, 226)
                            } else {
                                Color32::from_rgba_unmultiplied(20, 13, 36, 214)
                            },
                            cx_mix(BORDER, V_LIGHT, hover.max(if selected { 0.55 } else { 0.0 })),
                            if response.hovered() { hover } else { 0.0 },
                        );
                        let thumb = Rect::from_min_size(
                            r.left_top() + Vec2::new(8.0, 8.0),
                            Vec2::new(72.0, 50.0),
                        );
                        if let Some(texture) = art {
                            rounded_image(
                                &p,
                                &texture,
                                thumb,
                                cover_uv(texture.size(), thumb),
                                9.0,
                                Color32::WHITE,
                            );
                        } else {
                            rounded_gradient(
                                &p,
                                thumb,
                                9.0,
                                Color32::from_rgb(62, 42, 104),
                                Color32::from_rgb(20, 13, 34),
                                false,
                            );
                        }
                        p.rect_stroke(
                            thumb,
                            Rounding::same(9.0),
                            Stroke::new(1.0, alpha(Color32::WHITE, 28)),
                        );
                        let tx = thumb.right() + 10.0;
                        let name_font = display_font(11.4);
                        let name = cx_truncate(&p, &item.name, &name_font, r.right() - tx - 10.0);
                        p.text(
                            egui::pos2(tx, r.center().y - 8.0),
                            Align2::LEFT_CENTER,
                            name,
                            name_font,
                            Color32::WHITE,
                        );
                        let loader = if item.loader == "ornithe" {
                            "Ornithe"
                        } else if item.loader == "vanilla" {
                            "Vanilla"
                        } else {
                            "Fabric"
                        };
                        p.text(
                            egui::pos2(tx, r.center().y + 9.0),
                            Align2::LEFT_CENTER,
                            format!("{} · {}", item.mc_version, loader),
                            FontId::proportional(9.4),
                            MUTED,
                        );
                        if response.clicked() {
                            select_request = Some(index);
                        }
                    }
                });

                // ---- All versions ----
                ui.add_space(14.0);
                let (head2, _) = ui.allocate_exact_size(Vec2::new(inner_w, 18.0), Sense::hover());
                let hp = ui.painter().with_clip_rect(area);
                let lw2 = display_text_width(&hp, "ALL VERSIONS", display_font(9.5), 1.4);
                paint_display_text(
                    &hp,
                    head2.left() + 1.0,
                    head2.top() + 2.0,
                    "ALL VERSIONS",
                    display_font(9.5),
                    V_LIGHT,
                    1.4,
                );
                hp.text(
                    egui::pos2(head2.left() + lw2 + 12.0, head2.top() + 9.0),
                    Align2::LEFT_CENTER,
                    format!("{} builds", instance::K_VERSIONS.len()),
                    FontId::proportional(10.0),
                    DIM,
                );
                ui.add_space(6.0);
                let ver_cols = ((inner_w / 172.0).floor() as usize).clamp(2, 7);
                let ver_w = (inner_w - (ver_cols - 1) as f32 * 10.0) / ver_cols as f32;
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(10.0, 10.0);
                    for version in instance::K_VERSIONS {
                        let (rect, response) =
                            ui.allocate_exact_size(Vec2::new(ver_w, 88.0), Sense::click());
                        let ctx = ui.ctx().clone();
                        let hover = ctx.animate_bool_with_time(
                            egui::Id::new(("cine-ver-hover", *version)),
                            response.hovered(),
                            0.15,
                        );
                        if response.hovered() {
                            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        let art = version_art_path(version)
                            .and_then(|path| self.instance_icon(&ctx, &path.to_string_lossy()));
                        let p = ui.painter().with_clip_rect(Rect::from_min_max(
                            rect.min - Vec2::new(2.0, 2.0),
                            rect.max + Vec2::new(2.0, 4.0),
                        ));
                        let r = rect.translate(Vec2::new(0.0, -2.0 * hover));
                        cx_card(
                            &p,
                            r,
                            12.0,
                            Color32::from_rgba_unmultiplied(20, 13, 36, 220),
                            cx_mix(BORDER, alpha(V_LIGHT, 200), hover),
                            if response.hovered() { hover } else { 0.0 },
                        );
                        if let Some(texture) = art {
                            let base = cover_uv(texture.size(), r);
                            let zoom = 1.0 - 0.05 * hover;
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
                            rounded_image(&p, &texture, r, uv, 12.0, Color32::WHITE);
                        } else {
                            rounded_gradient(
                                &p,
                                r,
                                12.0,
                                Color32::from_rgb(62, 42, 104),
                                Color32::from_rgb(20, 13, 34),
                                false,
                            );
                        }
                        rounded_gradient(
                            &p,
                            Rect::from_min_max(
                                egui::pos2(r.left(), r.bottom() - 34.0),
                                r.right_bottom(),
                            ),
                            12.0,
                            Color32::TRANSPARENT,
                            Color32::from_rgba_unmultiplied(8, 5, 16, 150),
                            false,
                        );
                        let pill_font = display_font(9.6);
                        let pw = cx_text_width(&p, version, &pill_font) + 16.0;
                        let pill = Rect::from_min_size(
                            r.left_top() + Vec2::new(7.0, 7.0),
                            Vec2::new(pw, 20.0),
                        );
                        p.rect_filled(
                            pill,
                            Rounding::same(10.0),
                            Color32::from_rgba_unmultiplied(10, 8, 18, 185),
                        );
                        p.text(
                            pill.center(),
                            Align2::CENTER_CENTER,
                            *version,
                            pill_font,
                            Color32::WHITE,
                        );
                        if hover > 0.01 {
                            let btn = Rect::from_min_size(
                                egui::pos2(r.right() - 68.0, r.bottom() - 28.0),
                                Vec2::new(61.0, 22.0),
                            );
                            p.rect_filled(
                                btn,
                                Rounding::same(8.0),
                                alpha(V_MAIN, (235.0 * hover) as u8),
                            );
                            p.rect_stroke(
                                btn,
                                Rounding::same(8.0),
                                Stroke::new(1.0, alpha(V_PALE, (120.0 * hover) as u8)),
                            );
                            p.text(
                                btn.center(),
                                Align2::CENTER_CENTER,
                                "CREATE",
                                display_font(8.6),
                                alpha(Color32::WHITE, (255.0 * hover) as u8),
                            );
                        }
                        if response.clicked() {
                            create_version = Some((*version).to_string());
                        }
                    }
                });
                ui.add_space(12.0);
            });
        let _ = &scroll_out;

        if let Some(index) = select_request {
            self.select_instance(index);
        }
        if create_draft {
            let version = self.draft.mc_version.clone();
            let name = if self.draft.name.trim().is_empty() {
                version.clone()
            } else {
                self.draft.name.trim().to_string()
            };
            let loader = if self.draft.loader == "ornithe" && version == "1.8.9" {
                "ornithe"
            } else if self.draft.loader == "vanilla" {
                "vanilla"
            } else {
                "fabric"
            };
            let created = instance::create_instance(&name, &version, "");
            let mut created = created;
            created.loader = loader.into();
            created.save();
            self.instances = instance::list_instances();
            if let Some(index) = self
                .instances
                .iter()
                .position(|item| item.name == created.name)
            {
                self.select_instance(index);
                self.toast(Level::Ok, format!("Created {}", created.name));
            }
            self.draft.name.clear();
        }
        if let Some(version) = create_version {
            let created = instance::create_instance(&version, &version, "");
            created.save();
            self.instances = instance::list_instances();
            if let Some(index) = self
                .instances
                .iter()
                .position(|item| item.name == created.name)
            {
                self.select_instance(index);
                self.toast(Level::Ok, format!("Created {}", created.name));
            }
        }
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
                    .fill(Color32::from_rgba_unmultiplied(17, 11, 32, 250))
                    .rounding(Rounding::same(18.0))
                    .stroke(Stroke::new(1.0, alpha(V_LIGHT, 78)))
                    .inner_margin(egui::Margin::same(18.0))
                    .show(ui, |ui| {
                        ui.set_width(modal_w - 36.0);
                        ui.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);
                        ui.label(
                            RichText::new("CHOOSE AN INSTANCE")
                                .size(9.0)
                                .strong()
                                .color(V_LIGHT),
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
                                            Color32::from_rgba_unmultiplied(167, 139, 250, 42),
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
                                                alpha(V_LIGHT, 150),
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
                                            Color32::from_rgb(62, 42, 104),
                                            Color32::from_rgb(20, 13, 34),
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
                                            alpha(V_MAIN, 150),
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
            radial_glow(&p, card.center(), 220.0 + breathe * 20.0, V_MAIN, 44);
            cx_card(&p, card, 18.0, PANEL, BORDER, 0.0);
            let icon = Rect::from_center_size(
                egui::pos2(card.center().x, card.top() + 62.0),
                Vec2::splat(52.0),
            );
            rounded_gradient(
                &p,
                icon,
                15.0,
                Color32::from_rgb(139, 92, 246),
                Color32::from_rgb(88, 28, 135),
                false,
            );
            p.rect_stroke(
                icon,
                Rounding::same(15.0),
                Stroke::new(1.0, alpha(V_PALE, 110)),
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
                cx_mix(V_DEEP, Color32::from_rgb(142, 72, 248), hov),
                cx_mix(Color32::from_rgb(147, 51, 234), Color32::from_rgb(170, 84, 248), hov),
                true,
            );
            p.rect_stroke(btn, Rounding::same(11.0), Stroke::new(1.0, alpha(V_PALE, 84)));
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
        radial_glow(&p, tab_rect.center(), 46.0, V_MAIN, 40);
        rounded_gradient(
            &p,
            tab_rect,
            10.0,
            Color32::from_rgb(124, 58, 237),
            Color32::from_rgb(145, 96, 246),
            true,
        );
        p.rect_stroke(tab_rect, Rounding::same(10.0), Stroke::new(1.0, alpha(V_PALE, 76)));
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
                                    Color32::from_rgba_unmultiplied(139, 92, 246, if selected { 66 } else { 34 }),
                                    hover,
                                ),
                            );
                            if selected || resp.hovered() {
                                rp.rect_stroke(
                                    row,
                                    Rounding::same(11.0),
                                    Stroke::new(
                                        1.0,
                                        alpha(V_LIGHT, (if selected { 80.0 } else { 42.0 } * hover) as u8),
                                    ),
                                );
                            }
                            let av = Rect::from_min_size(
                                row.left_top() + Vec2::new(7.0, 6.0),
                                Vec2::splat(36.0),
                            );
                            rp.rect_filled(av, Rounding::same(10.0), Color32::from_rgb(46, 30, 80));
                            if let Some(head) = self.friend_head(&friend.uuid, &friend.username) {
                                rp.image(head, av.shrink(1.0), uv_full(), Color32::WHITE);
                            } else {
                                rp.text(
                                    av.center(),
                                    Align2::CENTER_CENTER,
                                    friend.username.chars().next().unwrap_or('?').to_uppercase().to_string(),
                                    display_font(13.0),
                                    V_PALE,
                                );
                            }
                            let dot_c = egui::pos2(av.right() - 2.0, av.bottom() - 2.0);
                            rp.circle_filled(dot_c, 5.6, Color32::from_rgb(22, 15, 40));
                            if friend.online {
                                let pulse = 0.55 + 0.45 * (self.time * 2.4 + friend.uuid.len() as f32).sin();
                                rp.circle_filled(
                                    dot_c,
                                    3.4 + pulse * 0.5,
                                    alpha(Color32::from_rgb(74, 222, 128), (180.0 + 60.0 * pulse) as u8),
                                );
                            } else {
                                rp.circle_filled(dot_c, 3.4, Color32::from_rgb(110, 104, 128));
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
            V_LIGHT,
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
            cx_mix(Color32::from_rgba_unmultiplied(255, 255, 255, 8), alpha(V_MAIN, 120), nh),
        );
        p.rect_stroke(
            new_btn,
            Rounding::same(8.0),
            Stroke::new(1.0, cx_mix(BORDER, alpha(V_PALE, 150), nh)),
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
            Color32::from_rgb(104, 98, 126),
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
            p.rect_filled(av, Rounding::same(11.0), Color32::from_rgb(46, 30, 80));
            if let Some(head) = self.friend_head(&friend.uuid, &friend.username) {
                p.image(head, av.shrink(1.0), uv_full(), Color32::WHITE);
            } else {
                p.text(
                    av.center(),
                    Align2::CENTER_CENTER,
                    friend.username.chars().next().unwrap_or('?').to_uppercase().to_string(),
                    display_font(14.0),
                    V_PALE,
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
                    Color32::from_rgb(110, 104, 128)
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
                cx_mix(Color32::from_rgba_unmultiplied(255, 255, 255, 8), alpha(V_MAIN, 120), rh),
            );
            p.rect_stroke(
                refresh_rect,
                Rounding::same(9.0),
                Stroke::new(1.0, cx_mix(BORDER, alpha(V_PALE, 150), rh)),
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
                                    .color(Color32::from_rgb(104, 98, 126)),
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
                                        Color32::from_rgb(124, 58, 237),
                                        Color32::from_rgb(139, 92, 246),
                                        true,
                                    );
                                    rp.rect_stroke(
                                        bubble,
                                        Rounding::same(12.0),
                                        Stroke::new(1.0, alpha(V_PALE, 80)),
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
                                        Color32::from_rgba_unmultiplied(232, 224, 255, 190)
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
                cx_mix(V_DEEP, Color32::from_rgb(142, 72, 248), shov),
                cx_mix(Color32::from_rgb(147, 51, 234), Color32::from_rgb(170, 84, 248), shov),
                true,
            );
            p.rect_stroke(
                send_rect,
                Rounding::same(11.0),
                Stroke::new(1.0, alpha(V_PALE, 84)),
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
                V_MAIN,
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
                Color32::from_rgb(145, 96, 246),
                Color32::from_rgb(88, 28, 135),
                false,
            );
            p.rect_stroke(
                icon,
                Rounding::same(18.0),
                Stroke::new(1.0, alpha(V_PALE, (120.0 + 40.0 * pulse) as u8)),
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
                cx_mix(Color32::from_rgba_unmultiplied(255, 255, 255, 10), alpha(V_MAIN, 140), fh),
            );
            p.rect_stroke(
                find,
                Rounding::same(11.0),
                Stroke::new(1.0, cx_mix(BORDER, alpha(V_PALE, 160), fh)),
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
        if self.search_version != inst.mc_version || self.search_loader != inst.loader {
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
                self.tab = i;
                self.hits.clear();
                self.mods_view = ModsView::Search;
                self.start_search();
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
                Color32::from_rgba_unmultiplied(20, 13, 36, 210),
                alpha(V_MAIN, 130),
                lib_hover,
            ),
        );
        p.rect_stroke(
            lib_rect,
            Rounding::same(11.0),
            Stroke::new(1.0, cx_mix(BORDER, alpha(V_LIGHT, 160), lib_hover)),
        );
        p.text(
            lib_rect.center(),
            Align2::CENTER_CENTER,
            if lib_active { "Library ✓" } else { "Library" },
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
                        alpha(V_DEEP, 110)
                    } else {
                        Color32::from_rgba_unmultiplied(255, 255, 255, 9)
                    },
                    alpha(V_MAIN, 150),
                    hov,
                ),
            );
            p.rect_stroke(
                rect,
                Rounding::same(8.0),
                Stroke::new(1.0, cx_mix(BORDER, alpha(V_LIGHT, 150), hov)),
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
        p.text(
            egui::pos2(bar.right() - 12.0, actions_y + action_h * 0.5),
            Align2::RIGHT_CENTER,
            format!(
                "INSTALLING INTO  {} · {}",
                inst.mc_version,
                inst.loader.to_uppercase()
            ),
            FontId::proportional(9.2),
            DIM,
        );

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
            V_LIGHT,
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
            radial_glow(&hp, center, 130.0, V_MAIN, 36);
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
                                    alpha(V_MAIN, (op * hover_t) as u8),
                                );
                            }
                        }
                        p.rect_filled(
                            r,
                            Rounding::same(16.0),
                            Color32::from_rgba_unmultiplied(20, 13, 36, 236),
                        );
                        let banner = Rect::from_min_size(r.left_top(), Vec2::new(r.width(), 104.0));
                        let hue = [
                            Color32::from_rgb(146, 108, 236),
                            Color32::from_rgb(96, 190, 112),
                            Color32::from_rgb(196, 132, 235),
                            Color32::from_rgb(104, 112, 140),
                        ][hit.name.bytes().next().unwrap_or(0) as usize % 4];
                        rounded_gradient(
                            &p,
                            banner,
                            16.0,
                            cx_mix(hue, Color32::WHITE, 0.16),
                            cx_mix(hue, Color32::from_rgb(18, 10, 34), 0.55),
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
                            Color32::from_rgba_unmultiplied(10, 8, 18, 195),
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
                            Color32::from_rgba_unmultiplied(10, 8, 18, 195),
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
                                Color32::from_rgba_unmultiplied(34, 197, 94, 30),
                            );
                            p.rect_stroke(
                                button_rect,
                                Rounding::same(11.0),
                                Stroke::new(1.0, alpha(Color32::from_rgb(74, 222, 128), 78)),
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
                                "Installed ✓",
                                display_font(10.8),
                                Color32::from_rgb(138, 238, 176),
                            );
                        } else if value > 0.0 {
                            p.rect_filled(
                                button_rect,
                                Rounding::same(11.0),
                                Color32::from_rgba_unmultiplied(16, 12, 30, 225),
                            );
                            let fill_w = (button_rect.width() * value.clamp(0.0, 1.0)).max(8.0);
                            p.rect_filled(
                                Rect::from_min_size(button_rect.min, Vec2::new(fill_w, button_rect.height())),
                                Rounding::same(11.0),
                                alpha(V_MAIN, 125),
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
                                            Color32::from_rgb(74, 222, 128),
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
                                    Color32::from_rgb(74, 222, 128),
                                    Color32::from_rgb(112, 242, 156),
                                    b_hover,
                                ),
                                cx_mix(
                                    Color32::from_rgb(34, 197, 94),
                                    Color32::from_rgb(66, 216, 120),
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
                                Color32::from_rgb(8, 26, 17),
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
                                    Color32::from_rgba_unmultiplied(167, 139, 250, 50),
                                    alpha(V_LIGHT, 195),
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
                                ui.label(RichText::new("◉").size(18.0).color(V_LIGHT));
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
        .fill(Color32::from_rgba_unmultiplied(22, 15, 40, 205))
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
                    .color(V_LIGHT),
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

enum MarketAct {
    Buy(u64),
    Equip(u64),
    Unequip,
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
                V_DEEP,
                V_MAIN,
                if active { 0.4 + hov * 0.45 } else { hov },
            ),
            alpha(V_LIGHT, 130),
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
        V_LIGHT,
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
        let prev = Rect::from_min_size(rect.min + Vec2::new(10.0, 11.0), Vec2::new(44.0, 96.0));
        painter.rect_filled(
            prev,
            Rounding::same(8.0),
            Color32::from_rgba_unmultiplied(10, 7, 20, 220),
        );
        painter.rect_stroke(
            prev,
            Rounding::same(8.0),
            Stroke::new(1.0, alpha(V_LIGHT, 52)),
        );
        if let Some(tex) = self.market.listing_texture(ui.ctx(), cape) {
            let uv = Rect::from_min_max(egui::pos2(0.5, 0.0), egui::pos2(1.0, 1.0));
            painter.image(tex.id(), prev.shrink(3.0), uv, Color32::WHITE);
        } else {
            painter.text(
                prev.center(),
                Align2::CENTER_CENTER,
                "PNG",
                display_font(9.0),
                alpha(MUTED, 140),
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
        let price_text = cape.price.to_string();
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
            if own { "owned" } else { "coins" },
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
            "Equipped ✓ · Remove".to_string()
        } else if owned {
            "Equip cape".to_string()
        } else {
            format!("Buy · {}", cape.price)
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
            painter.rect_filled(btn, Rounding::same(9.0), cx_mix(V_DEEP, V_MAIN, hov));
            painter.rect_stroke(
                btn,
                Rounding::same(9.0),
                Stroke::new(1.0, alpha(V_LIGHT, 120)),
            );
        } else {
            painter.rect_filled(
                btn,
                Rounding::same(9.0),
                cx_mix(
                    Color32::from_rgba_unmultiplied(20, 13, 36, 220),
                    Color32::from_rgba_unmultiplied(34, 22, 58, 240),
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
                acts.push(MarketAct::Unequip);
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
                        let listings = state
                            .as_ref()
                            .map(|s| s.listings.clone())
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
                                    let is_equipped = equipped == Some(cape.id);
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
                                    self.market_card(
                                        ui,
                                        &sp,
                                        card,
                                        cape,
                                        true,
                                        equipped == Some(cape.id),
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
                            V_LIGHT,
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
                            V_LIGHT,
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
                            V_LIGHT,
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
                            V_LIGHT,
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
                            V_LIGHT,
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
                            Stroke::new(1.0, alpha(V_LIGHT, 70)),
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
                            Color32::from_rgb(196, 181, 253),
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
                            Color32::from_rgb(139, 92, 246),
                            "BACK",
                        );
                        let fy = front_pv.bottom() + 18.0;
                        sp.text(
                            egui::pos2(rx, fy),
                            Align2::LEFT_CENTER,
                            "CAPE NAME",
                            label_font.clone(),
                            V_LIGHT,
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
                            V_LIGHT,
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
                            V_LIGHT,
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
                                    Color32::from_rgba_unmultiplied(10, 7, 20, 220),
                                );
                                sp.rect_stroke(
                                    prev,
                                    Rounding::same(8.0),
                                    Stroke::new(1.0, alpha(V_LIGHT, 52)),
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
                        self.market.busy = true;
                        market::spawn_buy(self.market.tx.clone(), uuid.clone(), id);
                    }
                }
                MarketAct::Equip(id) => {
                    if !self.market.busy {
                        let png = state
                            .as_ref()
                            .and_then(|s| s.listings.iter().find(|l| l.id == id))
                            .and_then(|l| market::b64_decode(&l.png));
                        self.market.busy = true;
                        market::spawn_equip(self.market.tx.clone(), uuid.clone(), id, png);
                    }
                }
                MarketAct::Unequip => {
                    if !self.market.busy {
                        self.market.busy = true;
                        market::spawn_equip(
                            self.market.tx.clone(),
                            uuid.clone(),
                            0,
                            None,
                        );
                    }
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
                        .fill(Color32::from_rgba_unmultiplied(17, 11, 32, 250))
                        .rounding(Rounding::same(16.0))
                        .stroke(Stroke::new(1.0, alpha(V_LIGHT, 78)))
                        .inner_margin(egui::Margin::same(16.0))
                        .show(ui, |ui| {
                            ui.set_width(modal_w - 32.0);
                            ui.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);
                            ui.label(
                                RichText::new("REJECT CAPE")
                                    .size(9.0)
                                    .strong()
                                    .color(V_LIGHT),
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
