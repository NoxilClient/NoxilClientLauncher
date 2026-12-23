//! New Noxil Launcher UI, written from scratch.
//!
//! Layout close to what players like in Moon / Flux / OneClient launchers:
//! a slim left navigation sidebar, one big hero card with the selected
//! instance and a light Play button, a row of instance cards, then focused
//! pages for Modrinth mods, cosmetics and skin, friends, marketplace,
//! Bedrock and settings.

use crate::*;
use egui::{
    Align2, Color32, FontFamily, FontId, Pos2, Rect, RichText, Rounding, ScrollArea, Sense, Stroke,
    UiBuilder, Vec2,
};

const BG: Color32 = Color32::from_rgb(10, 10, 15);
const PANEL: Color32 = Color32::from_rgb(17, 17, 24);
const CARD: Color32 = Color32::from_rgb(22, 22, 31);
const CARD_HI: Color32 = Color32::from_rgb(30, 30, 42);
const LINE: Color32 = Color32::from_rgb(38, 38, 52);
const TXT: Color32 = Color32::from_rgb(244, 244, 250);
const MUTED: Color32 = Color32::from_rgb(150, 150, 170);
const DIM: Color32 = Color32::from_rgb(104, 104, 126);
const ACCENT: Color32 = Color32::from_rgb(150, 118, 255);
fn accent_soft() -> Color32 { Color32::from_rgba_unmultiplied(150, 118, 255, 40) }
const GREEN: Color32 = Color32::from_rgb(74, 222, 128);
const GOLD: Color32 = Color32::from_rgb(255, 205, 110);
const RED: Color32 = Color32::from_rgb(240, 98, 112);

pub fn sans(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("inter".into()))
}
pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("inter-bold".into()))
}
pub fn display(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("display".into()))
}

pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    for (key, bytes) in [
        (
            "inter-regular",
            &include_bytes!("../assets/Inter-Regular.otf")[..],
        ),
        (
            "inter-medium",
            &include_bytes!("../assets/Inter-Medium.otf")[..],
        ),
        (
            "inter-semi",
            &include_bytes!("../assets/Inter-SemiBold.otf")[..],
        ),
        ("inter-bold", &include_bytes!("../assets/Inter-Bold.otf")[..]),
        (
            "inter-display",
            &include_bytes!("../assets/InterDisplay-ExtraBold.otf")[..],
        ),
    ] {
        fonts
            .font_data
            .insert(key.to_owned(), egui::FontData::from_static(bytes).into());
    }
    fonts.families.insert(
        FontFamily::Name("inter".into()),
        vec![
            "inter-medium".to_owned(),
            "inter-regular".to_owned(),
            "inter-semi".to_owned(),
        ],
    );
    fonts.families.insert(
        FontFamily::Name("inter-bold".into()),
        vec![
            "inter-bold".to_owned(),
            "inter-semi".to_owned(),
            "inter-regular".to_owned(),
        ],
    );
    fonts.families.insert(
        FontFamily::Name("display".into()),
        vec!["inter-display".to_owned(), "inter-bold".to_owned()],
    );
    fonts.families.insert(
        FontFamily::Proportional,
        vec![
            "inter-medium".to_owned(),
            "inter-regular".to_owned(),
            "inter-semi".to_owned(),
        ],
    );
    fonts.families.insert(
        FontFamily::Monospace,
        vec!["inter-regular".to_owned()],
    );
    ctx.set_fonts(fonts);
}

pub fn apply_style(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.override_text_color = Some(TXT);
    visuals.panel_fill = Color32::TRANSPARENT;
    visuals.window_fill = CARD;
    visuals.window_stroke = Stroke::new(1.0, LINE);
    visuals.window_rounding = Rounding::same(14.0);
    visuals.extreme_bg_color = Color32::from_rgb(12, 12, 18);
    visuals.faint_bg_color = CARD;
    visuals.widgets.noninteractive.bg_fill = CARD;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, LINE);
    visuals.widgets.noninteractive.rounding = Rounding::same(10.0);
    visuals.widgets.inactive.bg_fill = CARD_HI;
    visuals.widgets.inactive.weak_bg_fill = CARD_HI;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, LINE);
    visuals.widgets.inactive.rounding = Rounding::same(10.0);
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(40, 38, 58);
    visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(40, 38, 58);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, Color32::from_rgba_unmultiplied(150, 118, 255, 140));
    visuals.widgets.hovered.rounding = Rounding::same(10.0);
    visuals.widgets.active.bg_fill = ACCENT;
    visuals.widgets.active.weak_bg_fill = ACCENT;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0, Color32::WHITE);
    visuals.widgets.active.rounding = Rounding::same(10.0);
    visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(150, 118, 255, 110);
    visuals.selection.stroke = Stroke::new(1.0, TXT);
    visuals.hyperlink_color = ACCENT;
    ctx.set_visuals(visuals);
    let mut style = (*ctx.style()).clone();
    style.animation_time = 0.12;
    style.spacing.item_spacing = Vec2::new(8.0, 8.0);
    style.spacing.button_padding = Vec2::new(14.0, 7.0);
    style.spacing.scroll = egui::style::ScrollStyle::thin();
    style.text_styles = [
        (egui::TextStyle::Heading, bold(21.0)),
        (egui::TextStyle::Body, sans(13.0)),
        (egui::TextStyle::Monospace, sans(12.0)),
        (egui::TextStyle::Button, bold(12.5)),
        (egui::TextStyle::Small, sans(11.0)),
    ]
    .into();
    ctx.set_style(style);
}

// ------------------------------------------------------------- painting ----

fn glow(painter: &egui::Painter, center: Pos2, radius: f32, color: Color32, strength: f32) {
    let steps = 10;
    for i in 0..steps {
        let t = i as f32 / steps as f32;
        let r = radius * (1.0 - t * 0.82);
        let a = (strength * 255.0 * (t * 0.85).powf(2.0) * (1.0 - t * 0.2)) as u8;
        painter.circle_filled(
            center,
            r,
            Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), a),
        );
    }
}

fn card(painter: &egui::Painter, rect: Rect, r: f32, fill: Color32, stroke: Option<Color32>) {
    painter.rect_filled(rect, Rounding::same(r), fill);
    if let Some(color) = stroke {
        painter.rect_stroke(rect, Rounding::same(r), Stroke::new(1.0, color));
    } else {
        painter.rect_stroke(rect, Rounding::same(r), Stroke::new(1.0, LINE));
    }
}

fn chip(painter: &egui::Painter, pos: Pos2, text: &str, fill: Color32, color: Color32) -> f32 {
    let w = text.chars().count() as f32 * 6.4 + 18.0;
    let rect = Rect::from_min_size(pos, Vec2::new(w, 22.0));
    painter.rect_filled(rect, Rounding::same(11.0), fill);
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        text,
        bold(10.5),
        color,
    );
    w
}

#[derive(Clone, Copy, PartialEq)]
enum Btn {
    Light,
    Accent,
    Ghost,
    Danger,
}

/// Flat drawn button. Returns true when clicked.
fn flat_button(ui: &mut egui::Ui, label: &str, w: f32, h: f32, kind: Btn) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    let painter = ui.painter();
    let hovered = resp.hovered();
    let (fill, text, stroke) = match kind {
        Btn::Light => (
            if hovered {
                Color32::from_rgb(255, 255, 255)
            } else {
                Color32::from_rgb(238, 238, 246)
            },
            Color32::from_rgb(12, 12, 18),
            Stroke::new(1.0, Color32::from_rgb(255, 255, 255)),
        ),
        Btn::Accent => (
            if hovered {
                Color32::from_rgb(170, 142, 255)
            } else {
                ACCENT
            },
            Color32::WHITE,
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 60)),
        ),
        Btn::Ghost => (
            if hovered {
                Color32::from_rgb(40, 40, 56)
            } else {
                Color32::from_rgb(25, 25, 36)
            },
            TXT,
            Stroke::new(1.0, LINE),
        ),
        Btn::Danger => (
            if hovered {
                Color32::from_rgb(200, 70, 86)
            } else {
                Color32::from_rgba_unmultiplied(240, 98, 112, 40)
            },
            if hovered { Color32::WHITE } else { RED },
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(240, 98, 112, 120)),
        ),
    };
    painter.rect_filled(rect, Rounding::same(10.0), fill);
    painter.rect_stroke(rect, Rounding::same(10.0), stroke);
    let font = if kind == Btn::Light {
        bold(13.0)
    } else {
        bold(12.0)
    };
    painter.text(rect.center(), Align2::CENTER_CENTER, label, font, text);
    resp.clicked()
}

fn text_field(ui: &mut egui::Ui, value: &mut String, hint: &str, width: f32) -> egui::Response {
    ui.add(
        egui::TextEdit::singleline(value)
            .hint_text(RichText::new(hint).color(DIM))
            .desired_width(width)
            .font(sans(13.0)),
    )
}

fn field_label(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text).font(bold(11.0)).color(MUTED));
}

fn loader_label(loader: &str) -> &'static str {
    match loader.to_lowercase().as_str() {
        "fabric" => "Fabric",
        "forge" => "Forge",
        "neoforge" => "NeoForge",
        "quilt" => "Quilt",
        "" => "Vanilla",
        _ => "Custom",
    }
}

fn human_size(bytes: u64) -> String {
    if bytes >= 1024 * 1024 {
        format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
    } else {
        format!("{} KB", bytes / 1024)
    }
}

fn human_downloads(n: u64) -> String {
    if n >= 1_000_000 {
        format!("{:.1}M", n as f64 / 1_000_000.0)
    } else if n >= 1_000 {
        format!("{:.1}k", n as f64 / 1_000.0)
    } else {
        n.to_string()
    }
}

fn fmt_num(n: u64) -> String {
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

fn page_icon(painter: &egui::Painter, page: Page, c: Pos2, color: Color32) {
    let s = Stroke::new(1.7, color);
    match page {
        Page::Home => {
            let pts = vec![
                c + Vec2::new(-7.0, -1.0),
                c + Vec2::new(0.0, -8.0),
                c + Vec2::new(7.0, -1.0),
                c + Vec2::new(7.0, 7.0),
                c + Vec2::new(-7.0, 7.0),
            ];
            for w in pts.windows(2) {
                painter.line_segment([w[0], w[1]], s);
            }
            painter.line_segment([pts[4], pts[0]], s);
            painter.rect_stroke(
                Rect::from_center_size(c + Vec2::new(0.0, 3.0), Vec2::new(5.0, 8.0)),
                Rounding::same(1.0),
                s,
            );
        }
        Page::Instances => {
            painter.rect_stroke(
                Rect::from_center_size(c, Vec2::splat(14.0)),
                Rounding::same(3.0),
                s,
            );
            painter.line_segment([c + Vec2::new(-4.5, -2.0), c + Vec2::new(4.5, -2.0)], s);
            painter.line_segment([c + Vec2::new(-4.5, 2.0), c + Vec2::new(4.5, 2.0)], s);
            painter.line_segment([c + Vec2::new(-2.0, -4.5), c + Vec2::new(-2.0, 4.5)], s);
        }
        Page::Mods => {
            painter.rect_stroke(
                Rect::from_center_size(c + Vec2::new(-1.0, -1.0), Vec2::new(11.0, 11.0)),
                Rounding::same(2.0),
                s,
            );
            painter.line_segment([c + Vec2::new(5.0, 5.0), c + Vec2::new(9.0, 9.0)], Stroke::new(2.2, color));
        }
        Page::Cosmetics => {
            painter.circle_filled(c + Vec2::new(-4.0, -2.0), 2.2, color);
            painter.circle_filled(c + Vec2::new(4.0, -2.0), 2.2, color);
            let pts = vec![
                c + Vec2::new(-7.0, 5.0),
                c + Vec2::new(0.0, 0.5),
                c + Vec2::new(7.0, 5.0),
            ];
            painter.line_segment([pts[0], pts[1]], s);
            painter.line_segment([pts[1], pts[2]], s);
        }
        Page::Friends => {
            painter.circle_filled(c + Vec2::new(-3.5, -3.0), 3.2, color);
            painter.circle_filled(c + Vec2::new(4.5, -1.5), 2.4, color);
            painter.rect_filled(
                Rect::from_center_size(c + Vec2::new(-3.5, 5.0), Vec2::new(11.0, 6.0)),
                Rounding::same(3.0),
                color,
            );
            painter.rect_filled(
                Rect::from_center_size(c + Vec2::new(5.0, 5.5), Vec2::new(7.0, 5.0)),
                Rounding::same(2.5),
                color,
            );
        }
        Page::Market => {
            painter.circle_filled(c, 7.5, color);
            painter.circle_filled(c, 5.0, PANEL);
            painter.line_segment([c + Vec2::new(-2.0, -2.5), c + Vec2::new(2.0, 2.5)], s);
        }
        Page::Bedrock => {
            painter.rect_stroke(
                Rect::from_center_size(c, Vec2::new(15.0, 10.0)),
                Rounding::same(3.0),
                s,
            );
            painter.line_segment([c + Vec2::new(-3.0, 0.0), c + Vec2::new(-1.5, 2.5)], s);
            painter.line_segment([c + Vec2::new(-1.5, 2.5), c + Vec2::new(2.5, -2.5)], s);
        }
        Page::Settings => {
            painter.circle_stroke(c, 6.5, s);
            painter.circle_filled(c, 2.2, color);
            for i in 0..6 {
                let a = i as f32 / 6.0 * std::f32::consts::TAU;
                let d = Vec2::new(a.cos(), a.sin());
                painter.line_segment([c + d * 6.5, c + d * 8.5], s);
            }
        }
    }
}

// -------------------------------------------------------------- backdrop ----

fn paint_backdrop(painter: &egui::Painter, rect: Rect, time: f32) {
    let rounding = Rounding::same(14.0);
    painter.rect_filled(rect, rounding, BG);
    // slow violet and warm glows behind everything
    glow(
        painter,
        rect.left_top() + Vec2::new(rect.width() * 0.72, rect.height() * 0.10),
        rect.width() * 0.55,
        Color32::from_rgb(88, 64, 190),
        0.20,
    );
    glow(
        painter,
        rect.right_bottom() - Vec2::new(rect.width() * 0.08, rect.height() * 0.05),
        rect.width() * 0.38,
        Color32::from_rgb(255, 170, 90),
        0.07,
    );
    // tiny drifting stars
    for i in 0..38 {
        let fi = i as f32;
        let x = rect.left() + rect.width() * ((fi * 0.618 + 0.13) % 1.0);
        let y = rect.top() + rect.height() * ((fi * 0.377 + 0.21) % 1.0);
        let tw = 0.35 + 0.65 * (time * (0.5 + (fi % 5.0) * 0.17) + fi).sin().abs();
        painter.circle_filled(
            Pos2::new(x, y),
            1.0 + (fi % 3.0) * 0.35,
            Color32::from_rgba_unmultiplied(220, 220, 255, (36.0 * tw) as u8),
        );
    }
    painter.rect_stroke(
        rect.shrink(1.0),
        rounding,
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 22)),
    );
}

// ------------------------------------------------------------------ root ----

pub fn draw(app: &mut App, ctx: &egui::Context) {
    let screen = ctx.screen_rect();
    egui::CentralPanel::default()
        .frame(egui::Frame::none().fill(Color32::TRANSPARENT))
        .show(ctx, |ui| {
            let painter = ui.painter().with_clip_rect(screen);
            paint_backdrop(&painter, screen, app.time);

            // ---- title bar ----
            let title = Rect::from_min_size(screen.min, Vec2::new(screen.width(), 46.0));
            let drag = ui.interact(title, egui::Id::new("title-drag"), Sense::drag());
            if drag.drag_started() {
                ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
            }
            // logo
            let logo = Rect::from_center_size(
                Pos2::new(screen.left() + 34.0, title.center().y),
                Vec2::splat(26.0),
            );
            painter.rect_filled(logo, Rounding::same(8.0), ACCENT);
            painter.text(
                logo.center(),
                Align2::CENTER_CENTER,
                "N",
                bold(15.0),
                Color32::WHITE,
            );
            painter.text(
                Pos2::new(logo.right() + 9.0, title.center().y),
                Align2::LEFT_CENTER,
                "NOXIL",
                bold(14.0),
                TXT,
            );
            let nx = logo.right() + 9.0 + 55.0;
            painter.text(
                Pos2::new(nx, title.center().y),
                Align2::LEFT_CENTER,
                "LAUNCHER",
                bold(10.0),
                DIM,
            );
            chip(
                &painter,
                Pos2::new(nx + 68.0, title.center().y - 9.0),
                "v2.0",
                Color32::from_rgb(28, 26, 44),
                ACCENT,
            );

            // account chip + window controls (right)
            let close_c = Pos2::new(screen.right() - 28.0, title.center().y);
            let min_c = Pos2::new(screen.right() - 64.0, title.center().y);
            let max_c = Pos2::new(screen.right() - 100.0, title.center().y);
            let close = ui
                .interact(
                    Rect::from_center_size(close_c, Vec2::splat(30.0)),
                    egui::Id::new("win-close"),
                    Sense::click(),
                )
                .on_hover_cursor(egui::CursorIcon::PointingHand);
            let min = ui
                .interact(
                    Rect::from_center_size(min_c, Vec2::splat(30.0)),
                    egui::Id::new("win-min"),
                    Sense::click(),
                )
                .on_hover_cursor(egui::CursorIcon::PointingHand);
            let max = ui
                .interact(
                    Rect::from_center_size(max_c, Vec2::splat(30.0)),
                    egui::Id::new("win-max"),
                    Sense::click(),
                )
                .on_hover_cursor(egui::CursorIcon::PointingHand);
            if close.hovered() {
                painter.circle_filled(close_c, 13.0, Color32::from_rgba_unmultiplied(240, 98, 112, 90));
            } else if min.hovered() || max.hovered() {
                painter.circle_filled(
                    if min.hovered() { min_c } else { max_c },
                    13.0,
                    Color32::from_rgba_unmultiplied(255, 255, 255, 22),
                );
            }
            let wc = if close.hovered() { Color32::WHITE } else { MUTED };
            painter.line_segment(
                [close_c + Vec2::new(-5.0, -5.0), close_c + Vec2::new(5.0, 5.0)],
                Stroke::new(1.7, wc),
            );
            painter.line_segment(
                [close_c + Vec2::new(5.0, -5.0), close_c + Vec2::new(-5.0, 5.0)],
                Stroke::new(1.7, wc),
            );
            painter.line_segment(
                [min_c + Vec2::new(-5.0, 0.0), min_c + Vec2::new(5.0, 0.0)],
                Stroke::new(1.7, MUTED),
            );
            painter.rect_stroke(
                Rect::from_center_size(max_c, Vec2::splat(9.0)),
                Rounding::same(1.5),
                Stroke::new(1.5, MUTED),
            );
            if min.clicked() {
                ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
            }
            if max.clicked() {
                let is_max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!is_max));
            }
            if close.clicked() {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            // online chip
            let online = app.session.is_some();
            let status_text = if online { "Online" } else { "Offline" };
            let status_color = if online { GREEN } else { DIM };
            let sw = 62.0;
            let srect = Rect::from_min_size(
                Pos2::new(max_c.x - 34.0 - sw, title.center().y - 11.0),
                Vec2::new(sw, 22.0),
            );
            painter.rect_filled(srect, Rounding::same(11.0), Color32::from_rgb(20, 20, 30));
            painter.circle_filled(srect.left_center() + Vec2::new(11.0, 0.0), 3.2, status_color);
            painter.text(
                srect.left_center() + Vec2::new(19.0, 0.0),
                Align2::LEFT_CENTER,
                status_text,
                bold(10.5),
                MUTED,
            );

            // ---- sidebar ----
            let side = Rect::from_min_max(
                Pos2::new(screen.left() + 14.0, screen.top() + 54.0),
                Pos2::new(screen.left() + 224.0, screen.bottom() - 14.0),
            );
            card(&painter, side, 16.0, Color32::from_rgb(15, 15, 22), None);
            let mut side_rect = side;
            let side_inner = side.shrink2(Vec2::new(10.0, 12.0));
            ui.scope_builder(UiBuilder::new().max_rect(side_inner), |ui| {
                side_rect = side;
                ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
                ui.label(
                    RichText::new("NAVIGATION")
                        .font(bold(9.5))
                        .color(DIM),
                );
                ui.add_space(4.0);
                let nav: [(Page, &str); 8] = [
                    (Page::Home, "Home"),
                    (Page::Instances, "Instances"),
                    (Page::Mods, "Mods"),
                    (Page::Cosmetics, "Cosmetics"),
                    (Page::Friends, "Friends"),
                    (Page::Market, "Marketplace"),
                    (Page::Bedrock, "Bedrock"),
                    (Page::Settings, "Settings"),
                ];
                for (page, label) in nav {
                    let (rect, resp) =
                        ui.allocate_exact_size(Vec2::new(ui.available_width(), 36.0), Sense::click());
                    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
                    let active = app.page == page;
                    if active {
                        ui.painter().rect_filled(rect, Rounding::same(10.0), accent_soft());
                        ui.painter().rect_stroke(
                            rect,
                            Rounding::same(10.0),
                            Stroke::new(1.0, Color32::from_rgba_unmultiplied(150, 118, 255, 120)),
                        );
                    } else if resp.hovered() {
                        ui.painter()
                            .rect_filled(rect, Rounding::same(10.0), Color32::from_rgb(24, 24, 35));
                    }
                    let color = if active { TXT } else { MUTED };
                    page_icon(ui.painter(), page, rect.left_center() + Vec2::new(18.0, 0.0), color);
                    ui.painter().text(
                        Pos2::new(rect.left() + 38.0, rect.center().y),
                        Align2::LEFT_CENTER,
                        label,
                        if active { bold(12.8) } else { sans(12.8) },
                        color,
                    );
                    if page == Page::Friends && app.friends.unread_notification {
                        ui.painter().circle_filled(
                            rect.right_center() - Vec2::new(14.0, 0.0),
                            3.2,
                            ACCENT,
                        );
                    }
                    if resp.clicked() {
                        if page == Page::Cosmetics {
                            app.shop_tab = 0;
                        }
                        if page == Page::Market {
                            app.shop_tab = 1;
                        }
                        app.page = page;
                        app.account_menu = false;
                    }
                }

                // account card pinned to the bottom of the sidebar
                let acc_h = 62.0;
                let acc_rect = Rect::from_min_max(
                    Pos2::new(side_inner.left(), side_inner.bottom() - acc_h),
                    Pos2::new(side_inner.right(), side_inner.bottom()),
                );
                let acc_resp =
                    ui.interact(acc_rect, egui::Id::new("side-account"), Sense::click())
                        .on_hover_cursor(egui::CursorIcon::PointingHand);
                if acc_resp.hovered() {
                    ui.painter().rect_filled(acc_rect, Rounding::same(12.0), Color32::from_rgb(24, 24, 36));
                }
                ui.painter().rect_filled(acc_rect, Rounding::same(12.0), Color32::from_rgb(21, 21, 31));
                ui.painter().rect_stroke(acc_rect, Rounding::same(12.0), Stroke::new(1.0, LINE));
                let name = app
                    .session
                    .as_ref()
                    .map(|s| s.username.clone())
                    .unwrap_or_else(|| "Sign in".to_string());
                let initial = name.chars().next().unwrap_or('?').to_uppercase().next().unwrap_or('?');
                let av = Rect::from_center_size(
                    Pos2::new(acc_rect.left() + 24.0, acc_rect.center().y),
                    Vec2::splat(32.0),
                );
                ui.painter().rect_filled(av, Rounding::same(9.0), ACCENT);
                ui.painter().text(av.center(), Align2::CENTER_CENTER, initial.to_string(), bold(14.0), Color32::WHITE);
                ui.painter().circle_filled(
                    av.right_bottom() - Vec2::new(1.0, 1.0),
                    4.2,
                    if app.session.is_some() { GREEN } else { DIM },
                );
                ui.painter().text(
                    Pos2::new(av.right() + 10.0, acc_rect.center().y - 7.0),
                    Align2::LEFT_CENTER,
                    name,
                    bold(12.5),
                    TXT,
                );
                ui.painter().text(
                    Pos2::new(av.right() + 10.0, acc_rect.center().y + 8.0),
                    Align2::LEFT_CENTER,
                    if app.session.is_some() { "Microsoft account" } else { "Click to sign in" },
                    sans(10.0),
                    DIM,
                );
                if acc_resp.clicked() {
                    if app.session.is_some() {
                        app.page = Page::Settings;
                    } else {
                        app.start_login();
                    }
                }
                // keep the account card clear of the flow above
                let _ = side_rect;
            });

            // ---- content ----
            let content = Rect::from_min_max(
                Pos2::new(side.right() + 18.0, screen.top() + 54.0),
                Pos2::new(screen.right() - 16.0, screen.bottom() - 14.0),
            );
            ui.scope_builder(UiBuilder::new().max_rect(content), |ui| {
                ui.spacing_mut().item_spacing = Vec2::new(10.0, 10.0);
                // page header
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new(app.page.title()).font(bold(23.0)).color(TXT));
                        ui.label(RichText::new(app.page.subtitle()).font(sans(11.5)).color(MUTED));
                    });
                });
                ui.add_space(4.0);
                let body = ui.available_rect_before_wrap();
                ui.scope_builder(UiBuilder::new().max_rect(body), |ui| match app.page {
                    Page::Home => page_home(app, ui),
                    Page::Instances => page_instances(app, ui),
                    Page::Mods => page_mods(app, ui),
                    Page::Cosmetics => page_cosmetics(app, ctx, ui),
                    Page::Friends => page_friends(app, ui),
                    Page::Market => page_market(app, ctx, ui),
                    Page::Bedrock => page_bedrock(app, ui),
                    Page::Settings => page_settings(app, ui),
                });
            });

            // ---- overlays ----
            if app.new_instance_open {
                overlay_new_instance(app, ctx, screen);
            }
            if app.login_open {
                overlay_login(app, ctx, screen);
            }
            if let Some((msg, left)) = app.toast.clone() {
                let fade = left.min(0.4) / 0.4;
                let w = msg.chars().count() as f32 * 6.4 + 36.0;
                let trect = Rect::from_min_size(
                    Pos2::new(screen.right() - w - 22.0, screen.bottom() - 54.0),
                    Vec2::new(w, 34.0),
                );
                painter.rect_filled(
                    trect,
                    Rounding::same(10.0),
                    Color32::from_rgba_unmultiplied(26, 26, 38, (240.0 * fade) as u8),
                );
                painter.rect_stroke(
                    trect,
                    Rounding::same(10.0),
                    Stroke::new(1.0, Color32::from_rgba_unmultiplied(150, 118, 255, (140.0 * fade) as u8)),
                );
                painter.text(
                    trect.center(),
                    Align2::CENTER_CENTER,
                    &msg,
                    sans(12.0),
                    Color32::from_rgba_unmultiplied(244, 244, 250, (255.0 * fade) as u8),
                );
            }
        });
}

// ------------------------------------------------------------------ Home ----

fn page_home(app: &mut App, ui: &mut egui::Ui) {
    let full = ui.available_rect_before_wrap();
    ScrollArea::vertical()
        .id_salt("home-scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.set_width(full.width());
            let w = ui.available_width();
            let inst = app.current();
            let busy = app.launching.load(Ordering::Relaxed);
            let alive = app.game_alive();
            let state_txt = match &*app.launch_state.lock().unwrap() {
                LaunchState::Idle => "Ready to play".to_string(),
                LaunchState::Busy => "Preparing the game...".to_string(),
                LaunchState::Done(t) => t.clone(),
                LaunchState::Failed(e) => format!("Launch failed: {}", e),
            };

            // ---------------- hero card ----------------
            let (hero, _) = ui.allocate_exact_size(Vec2::new(w, 224.0), Sense::hover());
            let painter = ui.painter();
            card(painter, hero, 16.0, Color32::from_rgb(18, 17, 28), Some(Color32::from_rgb(48, 44, 72)));
            // warm fire glow and purple haze inside the hero, like the reference
            glow(painter, hero.right_top() + Vec2::new(-160.0, 60.0), 260.0, Color32::from_rgb(255, 150, 70), 0.20);
            glow(painter, hero.left_bottom() + Vec2::new(120.0, 40.0), 220.0, Color32::from_rgb(120, 90, 255), 0.16);
            painter.text(
                hero.right_top() + Vec2::new(-36.0, 26.0),
                Align2::RIGHT_TOP,
                "N",
                display(150.0),
                Color32::from_rgba_unmultiplied(255, 255, 255, 10),
            );
            // small animated golden cube
            let cube_c = hero.right_top() + Vec2::new(-120.0, 96.0);
            glow(painter, cube_c, 118.0, GOLD, 0.22);
            let rot = app.time * 0.7;
            let s = 30.0;
            let pts: Vec<Pos2> = (0..4)
                .map(|i| {
                    let a = rot + i as f32 * std::f32::consts::FRAC_PI_2 + 0.5;
                    Pos2::new(cube_c.x + a.cos() * s, cube_c.y + a.sin() * s * 0.55)
                })
                .collect();
            let top = Pos2::new(cube_c.x, cube_c.y - s * 0.9);
            let bot = Pos2::new(cube_c.x, cube_c.y + s * 0.9);
            for i in 0..4 {
                let a = pts[i];
                let b = pts[(i + 1) % 4];
                let col = match i % 3 {
                    0 => Color32::from_rgb(255, 190, 90),
                    1 => Color32::from_rgb(255, 160, 60),
                    _ => Color32::from_rgb(240, 140, 50),
                };
                painter.add(egui::Shape::convex_polygon(vec![a, b, bot], col, Stroke::NONE));
                painter.add(egui::Shape::convex_polygon(
                    vec![a, b, top],
                    Color32::from_rgb(255, 220, 140),
                    Stroke::NONE,
                ));
            }
            painter.circle_stroke(cube_c, 74.0, Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 205, 110, 45)));

            let inner = hero.shrink2(Vec2::new(24.0, 20.0));
            ui.scope_builder(UiBuilder::new().max_rect(inner), |ui| {
                ui.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);
                chip(ui.painter(), ui.cursor().min, "SELECTED INSTANCE", Color32::from_rgb(34, 30, 56), Color32::from_rgb(186, 168, 255));
                ui.add_space(20.0);
                ui.label(RichText::new(&inst.name).font(bold(30.0)).color(TXT));
                let loader = loader_label(&inst.loader);
                let mods = app.mods_installed.len();
                ui.label(
                    RichText::new(format!(
                        "Minecraft {} · {} · {} GB RAM · {} mods · {}",
                        inst.mc_version,
                        loader,
                        app.config.ram_mb / 1024,
                        mods,
                        state_txt
                    ))
                    .font(sans(12.5))
                    .color(MUTED),
                );
                ui.add_space(2.0);
                ui.horizontal(|ui| {
                    let (w1, _) = (0.0, 0.0);
                    let _ = w1;
                    chip(ui.painter(), ui.cursor().min, &format!("Java {}", if app.edition_bedrock { "Bedrock" } else { "Edition" }), Color32::from_rgb(26, 26, 38), MUTED);
                    ui.add_space(128.0);
                    chip(ui.painter(), ui.cursor().min, &format!("Minecraft {}", inst.mc_version), Color32::from_rgb(26, 26, 38), MUTED);
                    ui.add_space(102.0);
                    chip(ui.painter(), ui.cursor().min, loader, Color32::from_rgb(26, 26, 38), MUTED);
                    ui.add_space(70.0);
                    chip(ui.painter(), ui.cursor().min, &format!("{} GB RAM", app.config.ram_mb / 1024), Color32::from_rgb(26, 26, 38), MUTED);
                });
                ui.add_space(8.0);
                // edition toggle + buttons
                ui.horizontal(|ui| {
                    let label = if alive {
                        "■  Stop"
                    } else if busy {
                        "Launching..."
                    } else if app.edition_bedrock {
                        "▶  Play Bedrock"
                    } else {
                        "▶  Play"
                    };
                    if flat_button(ui, label, 172.0, 42.0, Btn::Light) {
                        if alive {
                            app.stop_game();
                        } else if !busy {
                            app.play();
                        }
                    }
                    if flat_button(ui, "Configure", 108.0, 42.0, Btn::Ghost) {
                        app.page = Page::Instances;
                    }
                    if flat_button(ui, "+ New Instance", 126.0, 42.0, Btn::Ghost) {
                        app.new_instance_open = true;
                        app.new_error.clear();
                    }
                    // small Java / Bedrock switch
                    let (sw_rect, sw_resp) = ui.allocate_exact_size(Vec2::new(122.0, 34.0), Sense::click());
                    let sw_resp = sw_resp.on_hover_cursor(egui::CursorIcon::PointingHand);
                    let p = ui.painter();
                    p.rect_filled(sw_rect, Rounding::same(17.0), Color32::from_rgb(24, 24, 36));
                    p.rect_stroke(sw_rect, Rounding::same(17.0), Stroke::new(1.0, LINE));
                    let half = sw_rect.width() / 2.0;
                    let java_on = !app.edition_bedrock;
                    let sel = Rect::from_min_size(
                        if java_on { sw_rect.min } else { sw_rect.min + Vec2::new(half, 0.0) },
                        Vec2::new(half, sw_rect.height()),
                    );
                    p.rect_filled(sel.shrink(2.0), Rounding::same(15.0), ACCENT);
                    p.text(
                        Pos2::new(sw_rect.left() + half * 0.5, sw_rect.center().y),
                        Align2::CENTER_CENTER,
                        "Java",
                        bold(10.5),
                        if java_on { Color32::WHITE } else { MUTED },
                    );
                    p.text(
                        Pos2::new(sw_rect.left() + half * 1.5, sw_rect.center().y),
                        Align2::CENTER_CENTER,
                        "Bedrock",
                        bold(10.5),
                        if java_on { MUTED } else { Color32::WHITE },
                    );
                    if sw_resp.clicked() {
                        app.edition_bedrock = !app.edition_bedrock;
                    }
                });
            });

            ui.add_space(12.0);

            // ---------------- your library ----------------
            ui.horizontal(|ui| {
                ui.label(RichText::new("Your Library").font(bold(16.0)).color(TXT));
                ui.add_space(4.0);
                ui.label(
                    RichText::new(format!("{} instances", app.instances.len()))
                        .font(sans(11.5))
                        .color(DIM),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if flat_button(ui, "+ New Instance", 118.0, 30.0, Btn::Ghost) {
                        app.new_instance_open = true;
                        app.new_error.clear();
                    }
                    if flat_button(ui, "Refresh", 76.0, 30.0, Btn::Ghost) {
                        app.refresh_instances();
                    }
                });
            });
            ui.add_space(2.0);
            let gap = 12.0f32;
            let cols = 3usize;
            let cw = (w - gap * (cols as f32 - 1.0)) / cols as f32;
            let visible = app.instances.clone();
            let mut select_now: Option<usize> = None;
            let mut play_now: Option<usize> = None;
            for row in visible.chunks(cols) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    for (j, item) in row.iter().enumerate() {
                        let idx = app.instances.iter().position(|i| i.name == item.name).unwrap_or(j);
                        let (rect, resp) = ui.allocate_exact_size(Vec2::new(cw, 104.0), Sense::click());
                        let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
                        let selected = app.selected == idx;
                        let p = ui.painter();
                        card(
                            p,
                            rect,
                            13.0,
                            if selected { Color32::from_rgb(28, 25, 46) } else { CARD },
                            Some(if selected { ACCENT } else if resp.hovered() { Color32::from_rgb(64, 60, 90) } else { LINE }),
                        );
                        glow(p, rect.right_top() + Vec2::new(-30.0, 20.0), 90.0, ACCENT, if selected { 0.16 } else { 0.06 });
                        let loader = loader_label(&item.loader);
                        p.text(
                            Pos2::new(rect.left() + 14.0, rect.top() + 16.0),
                            Align2::LEFT_CENTER,
                            format!("MINECRAFT {}", item.mc_version),
                            bold(9.0),
                            DIM,
                        );
                        p.text(
                            Pos2::new(rect.left() + 14.0, rect.top() + 40.0),
                            Align2::LEFT_CENTER,
                            &item.name,
                            bold(14.5),
                            TXT,
                        );
                        p.text(
                            Pos2::new(rect.left() + 14.0, rect.bottom() - 18.0),
                            Align2::LEFT_CENTER,
                            format!("{} · {} · {:.1} GB", item.mc_version, loader, app.config.ram_mb as f32 / 1024.0),
                            sans(10.5),
                            MUTED,
                        );
                        // round play chip
                        let pr = Rect::from_center_size(
                            Pos2::new(rect.right() - 30.0, rect.center().y),
                            Vec2::splat(30.0),
                        );
                        let play_resp = ui
                            .interact(pr, egui::Id::new(("lib-play", idx)), Sense::click())
                            .on_hover_cursor(egui::CursorIcon::PointingHand);
                        p.circle_filled(
                            pr.center(),
                            15.0,
                            if play_resp.hovered() { Color32::WHITE } else { Color32::from_rgb(36, 34, 54) },
                        );
                        let tri_col = if play_resp.hovered() { BG } else { TXT };
                        p.add(egui::Shape::convex_polygon(
                            vec![
                                pr.center() + Vec2::new(-4.0, -6.0),
                                pr.center() + Vec2::new(7.0, 0.0),
                                pr.center() + Vec2::new(-4.0, 6.0),
                            ],
                            tri_col,
                            Stroke::NONE,
                        ));
                        if play_resp.clicked() {
                            play_now = Some(idx);
                        } else if resp.clicked() {
                            select_now = Some(idx);
                        }
                    }
                });
            }
            if let Some(idx) = select_now {
                app.select_instance(idx);
            }
            if let Some(idx) = play_now {
                app.select_instance(idx);
                app.play();
            }

            ui.add_space(12.0);

            // ---------------- bottom row: status + quick actions ----------------
            let row_h = 168.0f32;
            let left_w = (w - gap) * 0.56;
            let right_w = w - gap - left_w;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                // status card
                let (lrect, _) = ui.allocate_exact_size(Vec2::new(left_w, row_h), Sense::hover());
                card(ui.painter(), lrect, 14.0, CARD, None);
                let p = ui.painter();
                p.text(
                    Pos2::new(lrect.left() + 16.0, lrect.top() + 18.0),
                    Align2::LEFT_CENTER,
                    "CLIENT STATUS",
                    bold(9.5),
                    DIM,
                );
                let username = app
                    .session
                    .as_ref()
                    .map(|s| s.username.clone())
                    .unwrap_or_else(|| "Not signed in".into());
                p.text(
                    Pos2::new(lrect.left() + 16.0, lrect.top() + 46.0),
                    Align2::LEFT_CENTER,
                    &username,
                    bold(18.0),
                    TXT,
                );
                p.circle_filled(Pos2::new(lrect.left() + 20.0, lrect.top() + 74.0), 3.5, if app.session.is_some() { GREEN } else { DIM });
                p.text(
                    Pos2::new(lrect.left() + 32.0, lrect.top() + 74.0),
                    Align2::LEFT_CENTER,
                    format!(
                        "{} mods in {} · Discord RPC {}",
                        app.mods_installed.len(),
                        app.current().name,
                        if app.config.discord_rpc { "on" } else { "off" }
                    ),
                    sans(11.5),
                    MUTED,
                );
                let _ = p;
                let brand = Rect::from_min_size(
                    Pos2::new(lrect.left() + 16.0, lrect.top() + 100.0),
                    Vec2::new(lrect.width() - 32.0, 48.0),
                );
                ui.scope_builder(UiBuilder::new().max_rect(brand), |ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(8.0, 0.0);
                    if app.session.is_none() {
                        if flat_button(ui, "Sign in with Microsoft", 178.0, 34.0, Btn::Accent) {
                            app.start_login();
                        }
                    } else if flat_button(ui, "Account", 96.0, 34.0, Btn::Ghost) {
                        app.page = Page::Settings;
                    }
                    if flat_button(ui, "Instance folder", 126.0, 34.0, Btn::Ghost) {
                        app.open_folder();
                    }
                    if flat_button(ui, "Settings", 88.0, 34.0, Btn::Ghost) {
                        app.page = Page::Settings;
                    }
                });

                // quick actions card
                let (rrect, _) = ui.allocate_exact_size(Vec2::new(right_w, row_h), Sense::hover());
                card(ui.painter(), rrect, 14.0, CARD, None);
                ui.painter().text(
                    Pos2::new(rrect.left() + 16.0, rrect.top() + 18.0),
                    Align2::LEFT_CENTER,
                    "QUICK ACTIONS",
                    bold(9.5),
                    DIM,
                );
                let inner = Rect::from_min_max(
                    Pos2::new(rrect.left() + 14.0, rrect.top() + 34.0),
                    Pos2::new(rrect.right() - 14.0, rrect.bottom() - 12.0),
                );
                ui.scope_builder(UiBuilder::new().max_rect(inner), |ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
                    let bw = (inner.width() - 8.0) / 2.0;
                    ui.horizontal(|ui| {
                        if flat_button(ui, "Modrinth mods", bw, 38.0, Btn::Ghost) {
                            app.page = Page::Mods;
                        }
                        if flat_button(ui, "Cosmetics & skin", bw, 38.0, Btn::Ghost) {
                            app.page = Page::Cosmetics;
                            app.shop_tab = 0;
                        }
                    });
                    ui.horizontal(|ui| {
                        if flat_button(ui, "Friends", bw, 38.0, Btn::Ghost) {
                            app.page = Page::Friends;
                        }
                        if flat_button(ui, "Marketplace", bw, 38.0, Btn::Ghost) {
                            app.page = Page::Market;
                            app.shop_tab = 1;
                        }
                    });
                });
            });

            // ---------------- launch log ----------------
            if app.show_log {
                ui.add_space(12.0);
                let lines = app.logs.lock().unwrap().clone();
                let h = 140.0f32;
                let (lrect, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
                card(ui.painter(), lrect, 14.0, Color32::from_rgb(13, 13, 20), None);
                ui.painter().text(
                    Pos2::new(lrect.left() + 16.0, lrect.top() + 18.0),
                    Align2::LEFT_CENTER,
                    "LAUNCH LOG",
                    bold(9.5),
                    DIM,
                );
                let close = Rect::from_center_size(
                    Pos2::new(lrect.right() - 22.0, lrect.top() + 18.0),
                    Vec2::splat(24.0),
                );
                let cr = ui
                    .interact(close, egui::Id::new("log-close"), Sense::click())
                    .on_hover_cursor(egui::CursorIcon::PointingHand);
                if cr.hovered() {
                    ui.painter().circle_filled(close.center(), 10.0, Color32::from_rgb(34, 34, 48));
                }
                ui.painter().text(close.center(), Align2::CENTER_CENTER, "×", bold(14.0), MUTED);
                if cr.clicked() {
                    app.show_log = false;
                }
                let log_rect = Rect::from_min_max(
                    Pos2::new(lrect.left() + 14.0, lrect.top() + 32.0),
                    Pos2::new(lrect.right() - 14.0, lrect.bottom() - 10.0),
                );
                ui.scope_builder(UiBuilder::new().max_rect(log_rect), |ui| {
                    ScrollArea::vertical()
                        .id_salt("home-log")
                        .stick_to_bottom(true)
                        .show(ui, |ui| {
                            ui.set_width(log_rect.width());
                            if lines.is_empty() {
                                ui.label(RichText::new("No output yet").font(sans(11.0)).color(DIM));
                            }
                            for line in lines.iter().rev().take(30).collect::<Vec<_>>().into_iter().rev() {
                                let col = match line.level {
                                    Level::Ok => GREEN,
                                    Level::Warn => GOLD,
                                    Level::Info => MUTED,
                                };
                                ui.label(RichText::new(&line.text).font(sans(10.5)).color(col));
                            }
                        });
                });
            }
            ui.add_space(10.0);
        });
}

// ------------------------------------------------------------- Instances ----

fn page_instances(app: &mut App, ui: &mut egui::Ui) {
    let full = ui.available_rect_before_wrap();
    ScrollArea::vertical()
        .id_salt("inst-scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.set_width(full.width());
            ui.horizontal(|ui| {
                if flat_button(ui, "+ New Instance", 126.0, 32.0, Btn::Accent) {
                    app.new_instance_open = true;
                    app.new_error.clear();
                }
                if flat_button(ui, "Refresh", 78.0, 32.0, Btn::Ghost) {
                    app.refresh_instances();
                }
                if flat_button(ui, "Open folder", 104.0, 32.0, Btn::Ghost) {
                    app.open_folder();
                }
                if flat_button(ui, "Delete selected", 124.0, 32.0, Btn::Danger) {
                    app.delete_current_instance();
                }
            });
            ui.add_space(4.0);
            let instances = app.instances.clone();
            let selected = app.selected;
            let mut select_now = None;
            let mut play_now = None;
            for (idx, inst) in instances.iter().enumerate() {
                let (rect, resp) = ui.allocate_exact_size(
                    Vec2::new(ui.available_width(), 86.0),
                    Sense::click(),
                );
                let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
                let sel = idx == selected;
                let p = ui.painter();
                card(
                    p,
                    rect,
                    14.0,
                    if sel { Color32::from_rgb(27, 24, 44) } else { CARD },
                    Some(if sel { ACCENT } else if resp.hovered() { Color32::from_rgb(60, 58, 86) } else { LINE }),
                );
                let badge = Rect::from_center_size(
                    Pos2::new(rect.left() + 36.0, rect.center().y),
                    Vec2::splat(40.0),
                );
                p.rect_filled(badge, Rounding::same(11.0), accent_soft());
                p.text(
                    badge.center(),
                    Align2::CENTER_CENTER,
                    inst.mc_version.chars().take(2).collect::<String>(),
                    bold(13.0),
                    Color32::from_rgb(196, 180, 255),
                );
                p.text(
                    Pos2::new(rect.left() + 68.0, rect.center().y - 11.0),
                    Align2::LEFT_CENTER,
                    &inst.name,
                    bold(15.0),
                    TXT,
                );
                let loader = loader_label(&inst.loader);
                p.text(
                    Pos2::new(rect.left() + 68.0, rect.center().y + 11.0),
                    Align2::LEFT_CENTER,
                    format!(
                        "Minecraft {} · {} · {} mods · {:.1} GB RAM{}",
                        inst.mc_version,
                        loader,
                        inst.mod_count(),
                        app.config.ram_mb as f32 / 1024.0,
                        if sel { " · selected" } else { "" }
                    ),
                    sans(11.0),
                    MUTED,
                );
                if sel {
                    chip(
                        p,
                        Pos2::new(rect.right() - 194.0, rect.center().y - 11.0),
                        "SELECTED",
                        accent_soft(),
                        Color32::from_rgb(196, 180, 255),
                    );
                }
                // play button on the right
                let pr = Rect::from_center_size(
                    Pos2::new(rect.right() - 36.0, rect.center().y),
                    Vec2::new(64.0, 32.0),
                );
                let play_resp = ui
                    .interact(pr, egui::Id::new(("inst-play", idx)), Sense::click())
                    .on_hover_cursor(egui::CursorIcon::PointingHand);
                p.rect_filled(
                    pr,
                    Rounding::same(9.0),
                    if play_resp.hovered() { Color32::WHITE } else { Color32::from_rgb(236, 236, 244) },
                );
                p.text(
                    pr.center(),
                    Align2::CENTER_CENTER,
                    "▶ Play",
                    bold(11.5),
                    Color32::from_rgb(12, 12, 18),
                );
                if play_resp.clicked() {
                    play_now = Some(idx);
                } else if resp.clicked() {
                    select_now = Some(idx);
                }
                ui.add_space(2.0);
            }
            if let Some(idx) = select_now {
                app.select_instance(idx);
            }
            if let Some(idx) = play_now {
                app.select_instance(idx);
                app.play();
            }
        });
}

// ------------------------------------------------------------------ Mods ----

fn page_mods(app: &mut App, ui: &mut egui::Ui) {
    let full = ui.available_rect_before_wrap();
    let inst = app.current();
    ui.horizontal(|ui| {
        let discover = app.mods_tab == 0;
        if flat_button(ui, "Discover Modrinth", 146.0, 32.0, if discover { Btn::Accent } else { Btn::Ghost }) {
            app.mods_tab = 0;
        }
        if flat_button(
            ui,
            &format!("Installed · {}", app.mods_installed.len()),
            128.0,
            32.0,
            if !discover { Btn::Accent } else { Btn::Ghost },
        ) {
            app.mods_tab = 1;
            app.refresh_installed();
        }
        ui.label(
            RichText::new(format!("Target: Minecraft {} · {}", inst.mc_version, inst.loader))
                .font(sans(11.0))
                .color(DIM),
        );
    });
    ui.add_space(2.0);
    if app.mods_tab == 0 {
        ui.horizontal(|ui| {
            let resp = text_field(ui, &mut app.mods_query, "Sodium, Iris, Lithium...", 340.0);
            let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if flat_button(ui, if app.mods_searching { "Searching..." } else { "Search" }, 96.0, 32.0, Btn::Accent)
                || enter
            {
                if !app.mods_searching {
                    app.search_mods();
                }
            }
            if flat_button(ui, "Popular now", 104.0, 32.0, Btn::Ghost) {
                app.mods_query.clear();
                app.search_mods();
            }
        });
        if !app.mods_msg.is_empty() {
            ui.label(RichText::new(&app.mods_msg).font(sans(11.5)).color(GOLD));
        }
        ui.add_space(2.0);
        let results = app.mods_results.clone();
        let installing = app.mods_installing.clone();
        let body = ui.available_rect_before_wrap();
        ScrollArea::vertical()
            .id_salt("mods-results")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_width(body.width());
                if results.is_empty() && !app.mods_searching {
                    let (r, _) = ui.allocate_exact_size(Vec2::new(body.width(), 110.0), Sense::hover());
                    card(ui.painter(), r, 14.0, CARD, None);
                    ui.painter().text(
                        r.center(),
                        Align2::CENTER_CENTER,
                        "Search Modrinth for mods that fit this instance",
                        sans(13.0),
                        MUTED,
                    );
                }
                for hit in results {
                    let (rect, _) = ui.allocate_exact_size(
                        Vec2::new(body.width(), 88.0),
                        Sense::hover(),
                    );
                    card(ui.painter(), rect, 13.0, CARD, None);
                    let p = ui.painter();
                    p.rect_filled(
                        Rect::from_center_size(Pos2::new(rect.left() + 34.0, rect.center().y), Vec2::splat(38.0)),
                        Rounding::same(10.0),
                        accent_soft(),
                    );
                    p.text(
                        Pos2::new(rect.left() + 34.0, rect.center().y),
                        Align2::CENTER_CENTER,
                        hit.name.chars().next().unwrap_or('?').to_uppercase().next().unwrap_or('?').to_string(),
                        bold(15.0),
                        Color32::from_rgb(196, 180, 255),
                    );
                    p.text(
                        Pos2::new(rect.left() + 64.0, rect.top() + 20.0),
                        Align2::LEFT_CENTER,
                        &hit.name,
                        bold(13.5),
                        TXT,
                    );
                    p.text(
                        Pos2::new(rect.left() + 64.0, rect.top() + 38.0),
                        Align2::LEFT_CENTER,
                        format!("by {} · {} downloads", hit.author, human_downloads(hit.downloads)),
                        sans(10.5),
                        DIM,
                    );
                    let desc: String = hit.description.chars().take(110).collect();
                    p.text(
                        Pos2::new(rect.left() + 64.0, rect.top() + 60.0),
                        Align2::LEFT_CENTER,
                        desc,
                        sans(11.2),
                        MUTED,
                    );
                    let br = Rect::from_center_size(
                        Pos2::new(rect.right() - 62.0, rect.center().y),
                        Vec2::new(92.0, 32.0),
                    );
                    let resp = ui
                        .interact(br, egui::Id::new(("mod-install", &hit.id)), Sense::click())
                        .on_hover_cursor(egui::CursorIcon::PointingHand);
                    let busy = installing.contains(&hit.id);
                    p.rect_filled(
                        br,
                        Rounding::same(9.0),
                        if busy { Color32::from_rgb(40, 38, 58) } else if resp.hovered() { Color32::WHITE } else { Color32::from_rgb(236, 236, 244) },
                    );
                    p.text(
                        br.center(),
                        Align2::CENTER_CENTER,
                        if busy { "Installing..." } else { "Install" },
                        bold(11.0),
                        if busy { MUTED } else { Color32::from_rgb(12, 12, 18) },
                    );
                    if resp.clicked() && !busy {
                        app.install_mod(&hit);
                    }
                    ui.add_space(2.0);
                }
            });
    } else {
        let body = ui.available_rect_before_wrap();
        ScrollArea::vertical()
            .id_salt("mods-installed")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_width(body.width());
                let installed = app.mods_installed.clone();
                if installed.is_empty() {
                    ui.label(RichText::new("No mods installed in this instance yet.").color(MUTED));
                }
                for (name, size) in installed {
                    let (rect, _) = ui.allocate_exact_size(Vec2::new(body.width(), 40.0), Sense::hover());
                    card(ui.painter(), rect, 10.0, CARD, None);
                    ui.painter().text(
                        Pos2::new(rect.left() + 14.0, rect.center().y),
                        Align2::LEFT_CENTER,
                        &name,
                        sans(12.0),
                        TXT,
                    );
                    ui.painter().text(
                        Pos2::new(rect.right() - 14.0, rect.center().y),
                        Align2::RIGHT_CENTER,
                        human_size(size),
                        sans(10.5),
                        DIM,
                    );
                }
            });
    }
}

// ------------------------------------------------------------- Cosmetics ----

fn owned_listing(app: &App, l: &market::Listing) -> bool {
    let uuid = market::clean_uuid(&app.friends.my_uuid);
    l.price == 0
        || market::clean_uuid(&l.author_uuid) == uuid
        || app
            .market
            .state
            .as_ref()
            .map(|s| s.owned.contains(&l.id))
            .unwrap_or(false)
}

fn market_grid(app: &mut App, ctx: &egui::Context, ui: &mut egui::Ui, store: bool) {
    if app.session.is_none() || app.friends.my_uuid.is_empty() {
        let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 110.0), Sense::hover());
        card(ui.painter(), r, 14.0, CARD, None);
        ui.painter().text(
            Pos2::new(r.left() + 20.0, r.top() + 34.0),
            Align2::LEFT_CENTER,
            "Sign in to your Microsoft account",
            bold(15.0),
            TXT,
        );
        ui.painter().text(
            Pos2::new(r.left() + 20.0, r.top() + 58.0),
            Align2::LEFT_CENTER,
            "Cosmetics, the marketplace and friends need your account.",
            sans(12.0),
            MUTED,
        );
        let br = Rect::from_min_size(Pos2::new(r.left() + 20.0, r.top() + 74.0), Vec2::new(176.0, 30.0));
        ui.scope_builder(UiBuilder::new().max_rect(br), |ui| {
            if flat_button(ui, "Sign in with Microsoft", 176.0, 30.0, Btn::Accent) {
                app.start_login();
            }
        });
        return;
    }
    // top bar: coins, refresh, filters
    let coins = app.market.state.as_ref().map(|s| s.coins).unwrap_or(0);
    ui.horizontal(|ui| {
        chip(
            ui.painter(),
            ui.cursor().min,
            &format!("● {} Noxil Coins", fmt_num(coins)),
            Color32::from_rgb(38, 32, 20),
            GOLD,
        );
        ui.add_space(148.0);
        if store {
            let filters = ["All", "Wings", "Pets", "Capes", "Hats"];
            for (i, f) in filters.iter().enumerate() {
                if flat_button(
                    ui,
                    f,
                    62.0,
                    28.0,
                    if app.shop_filter == i { Btn::Accent } else { Btn::Ghost },
                ) {
                    app.shop_filter = i;
                }
            }
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if flat_button(ui, "Refresh", 76.0, 28.0, Btn::Ghost) {
                let uuid = market::clean_uuid(&app.friends.my_uuid);
                app.market.busy = false;
                app.market.refresh(&uuid, app.time);
            }
        });
    });
    if !app.market.error.is_empty() {
        ui.label(RichText::new(&app.market.error).font(sans(11.0)).color(GOLD));
    }
    if app.market.state.is_none() {
        ui.label(RichText::new("Loading cosmetics from the Noxil market...").font(sans(12.0)).color(MUTED));
    }
    let listings: Vec<market::Listing> = app
        .market
        .state
        .as_ref()
        .map(|s| {
            s.listings
                .iter()
                .filter(|l| is_store_listing(l) == store)
                .filter(|l| {
                    if !store || app.shop_filter == 0 {
                        return true;
                    }
                    let kind = slot_kind(&l.name);
                    match app.shop_filter {
                        1 => kind == 1,
                        2 => kind == 2,
                        3 => kind == 0 && !l.name.to_lowercase().contains("cape is") && !l.name.to_lowercase().contains("hat"),
                        4 => kind == 3,
                        _ => true,
                    }
                })
                .cloned()
                .collect()
        })
        .unwrap_or_default();
    let body = ui.available_rect_before_wrap();
    let gap = 12.0f32;
    let cols = 3usize;
    let cw = ((body.width() - gap * (cols as f32 - 1.0)) / cols as f32).max(180.0);
    let ch = 228.0f32;
    ScrollArea::vertical()
        .id_salt(if store { "cosmetics-grid" } else { "market-grid" })
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.set_width(body.width());
            if listings.is_empty() && app.market.state.is_some() {
                ui.label(RichText::new("No cosmetics in this category yet.").color(MUTED));
            }
            for row in listings.chunks(cols) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    for listing in row {
                        let l = listing.clone();
                        let (rect, _) = ui.allocate_exact_size(Vec2::new(cw, ch), Sense::hover());
                        let p = ui.painter().clone();
                        card(&p, rect, 14.0, CARD, None);
                        let tex = app.market.listing_texture(ctx, &l);
                        let prev = Rect::from_min_size(
                            Pos2::new(rect.left() + 12.0, rect.top() + 12.0),
                            Vec2::new(cw - 24.0, 104.0),
                        );
                        p.rect_filled(prev, Rounding::same(10.0), Color32::from_rgb(14, 14, 22));
                        if let Some(tex) = tex {
                            let size = tex.size_vec2();
                            let scale = (prev.width() / size.x).min(prev.height() / size.y);
                            let draw = Rect::from_center_size(prev.center(), size * scale * 0.92);
                            p.image(tex.id(), draw, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
                        } else {
                            page_icon(&p, Page::Cosmetics, prev.center(), Color32::from_rgb(90, 86, 120));
                        }
                        p.text(
                            Pos2::new(rect.left() + 14.0, rect.top() + 134.0),
                            Align2::LEFT_CENTER,
                            &l.name,
                            bold(13.5),
                            TXT,
                        );
                        p.text(
                            Pos2::new(rect.left() + 14.0, rect.top() + 152.0),
                            Align2::LEFT_CENTER,
                            store_descriptor(&l),
                            sans(10.5),
                            MUTED,
                        );
                        let kind = slot_kind(&l.name);
                        let equipped = app.slots.get(kind) == Some(l.id);
                        let owned = owned_listing(app, &l);
                        let label = if equipped {
                            "Unequip".to_string()
                        } else if owned {
                            "Equip".to_string()
                        } else {
                            format!("Buy · {} coins", fmt_num(l.price as u64))
                        };
                        let br = Rect::from_min_size(
                            Pos2::new(rect.left() + 12.0, rect.bottom() - 46.0),
                            Vec2::new(cw - 24.0, 34.0),
                        );
                        let resp = ui
                            .interact(br, egui::Id::new(("mkt-btn", l.id, store)), Sense::click())
                            .on_hover_cursor(egui::CursorIcon::PointingHand);
                        let can = equipped || owned || coins >= l.price as u64;
                        let fill = if !can {
                            Color32::from_rgb(30, 30, 42)
                        } else if equipped {
                            Color32::from_rgba_unmultiplied(150, 118, 255, 60)
                        } else if resp.hovered() {
                            Color32::WHITE
                        } else {
                            ACCENT
                        };
                        let txt = if !can {
                            DIM
                        } else if equipped || resp.hovered() && !owned {
                            Color32::WHITE
                        } else if resp.hovered() {
                            Color32::from_rgb(12, 12, 18)
                        } else {
                            Color32::WHITE
                        };
                        p.rect_filled(br, Rounding::same(9.0), fill);
                        p.text(br.center(), Align2::CENTER_CENTER, &label, bold(11.5), txt);
                        if resp.clicked() && can {
                            if equipped {
                                app.unequip_listing(l.id);
                            } else if owned {
                                app.equip_listing(&l);
                            } else {
                                app.buy_listing(&l);
                            }
                        }
                    }
                });
                ui.add_space(2.0);
            }
        });
}

fn page_cosmetics(app: &mut App, ctx: &egui::Context, ui: &mut egui::Ui) {
    let full = ui.available_rect_before_wrap();
    app.reload_slots();
    ScrollArea::vertical()
        .id_salt("cosmetics-scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.set_width(full.width());
            // ---- skin studio ----
            let w = ui.available_width();
            let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 132.0), Sense::hover());
            card(ui.painter(), rect, 14.0, CARD, None);
            let prev = Rect::from_min_size(Pos2::new(rect.left() + 16.0, rect.top() + 16.0), Vec2::new(100.0, 100.0));
            ui.painter().rect_filled(prev, Rounding::same(12.0), Color32::from_rgb(14, 14, 22));
            if let Some(tex) = &app.skin_preview {
                ui.painter().image(
                    tex.id(),
                    prev.shrink(8.0),
                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                    Color32::WHITE,
                );
            } else {
                page_icon(ui.painter(), Page::Cosmetics, prev.center(), Color32::from_rgb(84, 80, 112));
            }
            ui.painter().text(
                Pos2::new(rect.left() + 136.0, rect.top() + 28.0),
                Align2::LEFT_CENTER,
                "Skin Studio",
                bold(16.0),
                TXT,
            );
            let path_txt = if app.config.skin_path.is_empty() {
                "No local skin selected — your account skin is used in game.".to_string()
            } else {
                app.config.skin_path.clone()
            };
            ui.painter().text(
                Pos2::new(rect.left() + 136.0, rect.top() + 50.0),
                Align2::LEFT_CENTER,
                path_txt.chars().take(84).collect::<String>(),
                sans(11.0),
                MUTED,
            );
            if !app.skin_msg.is_empty() {
                ui.painter().text(
                    Pos2::new(rect.left() + 136.0, rect.top() + 70.0),
                    Align2::LEFT_CENTER,
                    &app.skin_msg,
                    sans(11.0),
                    GOLD,
                );
            }
            let btns = Rect::from_min_size(Pos2::new(rect.left() + 136.0, rect.top() + 84.0), Vec2::new(w - 152.0, 34.0));
            ui.scope_builder(UiBuilder::new().max_rect(btns), |ui| {
                ui.spacing_mut().item_spacing = Vec2::new(8.0, 0.0);
                if flat_button(ui, "Choose PNG...", 118.0, 34.0, Btn::Accent) {
                    app.choose_skin(ctx);
                }
                if flat_button(ui, "Clear local skin", 126.0, 34.0, Btn::Ghost) && !app.config.skin_path.is_empty() {
                    app.clear_skin();
                }
                ui.label(
                    RichText::new("64x64 or 64x32 PNG · uploaded to your Microsoft account when signed in")
                        .font(sans(10.0))
                        .color(DIM),
                );
            });

            ui.add_space(10.0);
            // ---- store / market switcher ----
            ui.horizontal(|ui| {
                if flat_button(ui, "Cosmetics Store", 138.0, 32.0, if app.shop_tab == 0 { Btn::Accent } else { Btn::Ghost }) {
                    app.shop_tab = 0;
                }
                if flat_button(ui, "Community Marketplace", 172.0, 32.0, if app.shop_tab == 1 { Btn::Accent } else { Btn::Ghost }) {
                    app.shop_tab = 1;
                }
            });
            ui.add_space(2.0);
            if app.shop_tab == 0 {
                market_grid(app, ctx, ui, true);
            } else {
                market_grid(app, ctx, ui, false);
            }
            ui.add_space(10.0);
        });
}

fn page_market(app: &mut App, ctx: &egui::Context, ui: &mut egui::Ui) {
    app.reload_slots();
    app.shop_tab = 1;
    market_grid(app, ctx, ui, false);
}

// --------------------------------------------------------------- Friends ----

fn page_friends(app: &mut App, ui: &mut egui::Ui) {
    let full = ui.available_rect_before_wrap();
    if app.session.is_none() || app.friends.my_uuid.is_empty() {
        let (r, _) = ui.allocate_exact_size(Vec2::new(full.width(), 120.0), Sense::hover());
        card(ui.painter(), r, 14.0, CARD, None);
        ui.painter().text(
            Pos2::new(r.left() + 20.0, r.top() + 36.0),
            Align2::LEFT_CENTER,
            "Meet your friends on Noxil",
            bold(16.0),
            TXT,
        );
        ui.painter().text(
            Pos2::new(r.left() + 20.0, r.top() + 60.0),
            Align2::LEFT_CENTER,
            "Sign in with Microsoft to follow players and chat in real time.",
            sans(12.0),
            MUTED,
        );
        let br = Rect::from_min_size(Pos2::new(r.left() + 20.0, r.top() + 78.0), Vec2::new(176.0, 30.0));
        ui.scope_builder(UiBuilder::new().max_rect(br), |ui| {
            if flat_button(ui, "Sign in with Microsoft", 176.0, 30.0, Btn::Accent) {
                app.start_login();
            }
        });
        return;
    }
    let left_w = 284.0f32;
    let gap = 12.0f32;
    let right_rect = Rect::from_min_max(
        Pos2::new(full.left() + left_w + gap, full.top()),
        full.max,
    );
    let mut open_chat: Option<String> = None;
    let mut accept: Option<String> = None;
    let mut add_now: Option<String> = None;
    {
        let left_rect = Rect::from_min_max(full.min, Pos2::new(full.left() + left_w, full.bottom()));
        ui.scope_builder(UiBuilder::new().max_rect(left_rect), |ui| {
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);
            let (h, _) = ui.allocate_exact_size(Vec2::new(left_rect.width(), 34.0), Sense::hover());
            let input_rect = Rect::from_min_size(h.min, Vec2::new(left_rect.width() - 74.0, 32.0));
            ui.scope_builder(UiBuilder::new().max_rect(input_rect), |ui| {
                let resp = text_field(ui, &mut app.friends.add_friend_input, "Add friend by username", input_rect.width());
                if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    add_now = Some(app.friends.add_friend_input.clone());
                }
            });
            let add_rect = Rect::from_min_size(Pos2::new(h.right() - 68.0, h.top()), Vec2::new(68.0, 32.0));
            ui.scope_builder(UiBuilder::new().max_rect(add_rect), |ui| {
                if flat_button(ui, "Add", 68.0, 32.0, Btn::Accent) {
                    add_now = Some(app.friends.add_friend_input.clone());
                }
            });
            let pending = app.friends.pending_requests.clone();
            if !pending.is_empty() {
                ui.label(RichText::new("REQUESTS").font(bold(9.5)).color(DIM));
            }
            for req in pending {
                let (rect, _) = ui.allocate_exact_size(Vec2::new(left_rect.width(), 40.0), Sense::hover());
                card(ui.painter(), rect, 10.0, CARD, None);
                ui.painter().text(
                    Pos2::new(rect.left() + 12.0, rect.center().y),
                    Align2::LEFT_CENTER,
                    &req.from_username,
                    sans(12.0),
                    TXT,
                );
                let ar = Rect::from_min_size(Pos2::new(rect.right() - 80.0, rect.top() + 7.0), Vec2::new(70.0, 26.0));
                let resp = ui
                    .interact(ar, egui::Id::new(("accept", &req.from_uuid)), Sense::click())
                    .on_hover_cursor(egui::CursorIcon::PointingHand);
                ui.painter().rect_filled(ar, Rounding::same(8.0), ACCENT);
                ui.painter().text(ar.center(), Align2::CENTER_CENTER, "Accept", bold(10.5), Color32::WHITE);
                if resp.clicked() {
                    accept = Some(req.from_uuid.clone());
                }
            }
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("FRIENDS · {}", app.friends.friends.len()))
                        .font(bold(9.5))
                        .color(DIM),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if flat_button(ui, "Refresh", 68.0, 24.0, Btn::Ghost) {
                        app.reload_friends();
                    }
                });
            });
            let friends_list = app.friends.friends.clone();
            let selected = app.friends.selected_friend_uuid.clone();
            let list_rect = ui.available_rect_before_wrap();
            ScrollArea::vertical()
                .id_salt("friends-list")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.set_width(list_rect.width());
                    if friends_list.is_empty() {
                        ui.label(RichText::new("No friends yet. Add someone by username.").font(sans(11.5)).color(MUTED));
                    }
                    for f in &friends_list {
                        let (rect, resp) = ui.allocate_exact_size(Vec2::new(list_rect.width(), 40.0), Sense::click());
                        let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
                        let sel = selected.as_deref() == Some(f.uuid.as_str());
                        card(
                            ui.painter(),
                            rect,
                            10.0,
                            if sel { Color32::from_rgb(30, 27, 50) } else { CARD },
                            Some(if sel { ACCENT } else { LINE }),
                        );
                        let initial = f.username.chars().next().unwrap_or('?').to_uppercase().next().unwrap_or('?');
                        let av = Rect::from_center_size(Pos2::new(rect.left() + 22.0, rect.center().y), Vec2::splat(26.0));
                        ui.painter().rect_filled(av, Rounding::same(8.0), accent_soft());
                        ui.painter().text(av.center(), Align2::CENTER_CENTER, initial.to_string(), bold(11.0), Color32::from_rgb(196, 180, 255));
                        ui.painter().circle_filled(Pos2::new(rect.left() + 40.0, rect.center().y + 5.0), 3.5, if f.online { GREEN } else { DIM });
                        ui.painter().text(
                            Pos2::new(rect.left() + 48.0, rect.center().y),
                            Align2::LEFT_CENTER,
                            &f.username,
                            sans(12.5),
                            TXT,
                        );
                        if resp.clicked() {
                            open_chat = Some(f.uuid.clone());
                        }
                    }
                });
        });
    }
    // chat panel
    let selected_friend = app.friends.selected_friend_uuid.clone();
    ui.scope_builder(UiBuilder::new().max_rect(right_rect), |ui| {
        card(ui.painter(), right_rect, 14.0, Color32::from_rgb(14, 14, 22), None);
        let inner = right_rect.shrink(14.0);
        ui.scope_builder(UiBuilder::new().max_rect(inner), |ui| {
            let friend_name = selected_friend
                .as_ref()
                .and_then(|id| app.friends.friends.iter().find(|f| &f.uuid == id))
                .map(|f| f.username.clone());
            match (&selected_friend, friend_name) {
                (Some(fid), Some(name)) => {
                    ui.label(RichText::new(format!("Chat with {}", name)).font(bold(14.0)).color(TXT));
                    let input_h = 38.0;
                    let messages_rect = Rect::from_min_max(
                        inner.min + Vec2::new(0.0, 30.0),
                        Pos2::new(inner.right(), inner.bottom() - input_h - 8.0),
                    );
                    ScrollArea::vertical()
                        .id_salt("chat-log")
                        .stick_to_bottom(true)
                        .max_height(messages_rect.height())
                        .show(ui, |ui| {
                            ui.set_width(messages_rect.width());
                            for msg in &app.friends.current_chat {
                                let mine = msg.sender_uuid == app.friends.my_uuid;
                                let txt = if mine {
                                    format!("{}", msg.content)
                                } else {
                                    format!("{}: {}", msg.sender_username, msg.content)
                                };
                                ui.with_layout(
                                    if mine {
                                        egui::Layout::right_to_left(egui::Align::Center)
                                    } else {
                                        egui::Layout::left_to_right(egui::Align::Center)
                                    },
                                    |ui| {
                                        egui::Frame::none()
                                            .fill(if mine { Color32::from_rgb(64, 50, 118) } else { CARD })
                                            .rounding(Rounding::same(10.0))
                                            .inner_margin(egui::Margin::symmetric(10.0, 6.0))
                                            .show(ui, |ui| {
                                                ui.label(RichText::new(txt).font(sans(12.0)).color(TXT));
                                            });
                                    },
                                );
                            }
                            if app.friends.current_chat.is_empty() {
                                ui.label(RichText::new("Say hi!").font(sans(12.0)).color(DIM));
                            }
                        });
                    // input anchored at the bottom
                    let input_rect = Rect::from_min_size(
                        Pos2::new(inner.left(), inner.bottom() - input_h),
                        Vec2::new(inner.width(), input_h),
                    );
                    ui.scope_builder(UiBuilder::new().max_rect(input_rect), |ui| {
                        let send_w = 78.0;
                        let field = Rect::from_min_size(input_rect.min, Vec2::new(input_rect.width() - send_w - 8.0, 36.0));
                        let mut send = false;
                        ui.scope_builder(UiBuilder::new().max_rect(field), |ui| {
                            let resp = text_field(ui, &mut app.friends.chat_input, "Write a message...", field.width());
                            if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                                send = true;
                            }
                        });
                        let br = Rect::from_min_size(Pos2::new(input_rect.right() - send_w, input_rect.top()), Vec2::new(send_w, 36.0));
                        ui.scope_builder(UiBuilder::new().max_rect(br), |ui| {
                            if flat_button(ui, "Send", send_w, 36.0, Btn::Accent) {
                                send = true;
                            }
                        });
                        if send {
                            let text = app.friends.chat_input.clone();
                            app.friends.chat_input.clear();
                            app.send_chat(fid, &text);
                        }
                    });
                }
                _ => {
                    ui.painter().text(
                        inner.center(),
                        Align2::CENTER_CENTER,
                        "Select a friend to start chatting",
                        sans(13.0),
                        MUTED,
                    );
                }
            }
        });
    });
    if let Some(uuid) = open_chat {
        app.open_chat(&uuid);
    }
    if let Some(uuid) = accept {
        app.accept_friend(&uuid);
    }
    if let Some(name) = add_now {
        app.friends.add_friend_input.clear();
        app.add_friend(&name);
    }
}

// ---------------------------------------------------------------- Bedrock ----

fn page_bedrock(app: &mut App, ui: &mut egui::Ui) {
    let full = ui.available_rect_before_wrap();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(full.width(), 200.0), Sense::hover());
    card(ui.painter(), rect, 14.0, CARD, None);
    glow(ui.painter(), rect.right_top() + Vec2::new(-90.0, 70.0), 180.0, Color32::from_rgb(80, 200, 140), 0.14);
    ui.painter().text(
        Pos2::new(rect.left() + 22.0, rect.top() + 30.0),
        Align2::LEFT_CENTER,
        "Bedrock Edition",
        bold(20.0),
        TXT,
    );
    ui.painter().text(
        Pos2::new(rect.left() + 22.0, rect.top() + 56.0),
        Align2::LEFT_CENTER,
        "Noxil can start the Bedrock launcher installed on your PC (BedrockOnLinux / mcpelauncher).",
        sans(12.0),
        MUTED,
    );
    let status = match &app.bedrock_path {
        Some(p) => format!("Found: {}", p.display()),
        None => "No Bedrock launcher found in Scaricati, Downloads, Desktop or PATH.".to_string(),
    };
    ui.painter().text(
        Pos2::new(rect.left() + 22.0, rect.top() + 86.0),
        Align2::LEFT_CENTER,
        status,
        sans(12.0),
        if app.bedrock_path.is_some() { GREEN } else { GOLD },
    );
    if !app.bedrock_msg.is_empty() {
        ui.painter().text(
            Pos2::new(rect.left() + 22.0, rect.top() + 108.0),
            Align2::LEFT_CENTER,
            &app.bedrock_msg,
            sans(11.0),
            MUTED,
        );
    }
    let btns = Rect::from_min_size(Pos2::new(rect.left() + 22.0, rect.top() + 128.0), Vec2::new(full.width() - 44.0, 38.0));
    ui.scope_builder(UiBuilder::new().max_rect(btns), |ui| {
        ui.spacing_mut().item_spacing = Vec2::new(8.0, 0.0);
        if flat_button(ui, "Open Bedrock Launcher", 182.0, 36.0, Btn::Accent) {
            match app.bedrock_path.clone() {
                Some(path) => match std::process::Command::new(&path).spawn() {
                    Ok(_) => app.bedrock_msg = "Bedrock launcher started".into(),
                    Err(e) => app.bedrock_msg = format!("Could not start: {}", e),
                },
                None => app.bedrock_msg = "Install BedrockOnLinux first, then press Search again.".into(),
            }
        }
        if flat_button(ui, "Search again", 112.0, 36.0, Btn::Ghost) {
            app.bedrock_path = bedrock_launcher_path();
            app.bedrock_msg = "Search completed".into();
        }
        let mut use_bedrock = app.edition_bedrock;
        if ui.checkbox(&mut use_bedrock, RichText::new("Use Bedrock on the Home Play button").font(sans(12.0))).changed() {
            app.edition_bedrock = use_bedrock;
        }
    });
}

// --------------------------------------------------------------- Settings ----

fn page_settings(app: &mut App, ui: &mut egui::Ui) {
    let full = ui.available_rect_before_wrap();
    ScrollArea::vertical()
        .id_salt("settings-scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.set_width(full.width());
            let w = ui.available_width();

            // -------- account --------
            let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 156.0), Sense::hover());
            card(ui.painter(), rect, 14.0, CARD, None);
            ui.painter().text(
                Pos2::new(rect.left() + 18.0, rect.top() + 22.0),
                Align2::LEFT_CENTER,
                "ACCOUNT",
                bold(9.5),
                DIM,
            );
            let name = app
                .session
                .as_ref()
                .map(|s| s.username.clone())
                .unwrap_or_else(|| "Not signed in".into());
            let sub = app
                .session
                .as_ref()
                .map(|s| format!("UUID {}", s.uuid))
                .unwrap_or_else(|| "Sign in with Microsoft to play online, use cosmetics and friends.".into());
            ui.painter().text(
                Pos2::new(rect.left() + 18.0, rect.top() + 48.0),
                Align2::LEFT_CENTER,
                &name,
                bold(17.0),
                TXT,
            );
            ui.painter().text(
                Pos2::new(rect.left() + 18.0, rect.top() + 68.0),
                Align2::LEFT_CENTER,
                sub,
                sans(11.0),
                MUTED,
            );
            let br = Rect::from_min_size(Pos2::new(rect.left() + 18.0, rect.top() + 88.0), Vec2::new(w - 36.0, 34.0));
            ui.scope_builder(UiBuilder::new().max_rect(br), |ui| {
                ui.spacing_mut().item_spacing = Vec2::new(8.0, 0.0);
                if app.session.is_some() {
                    if flat_button(ui, "Sign out", 96.0, 34.0, Btn::Danger) {
                        app.sign_out();
                    }
                } else if flat_button(ui, "Sign in with Microsoft", 176.0, 34.0, Btn::Accent) {
                    app.start_login();
                }
                for (i, account) in app.accounts.clone().iter().enumerate() {
                    if app.session.as_ref().map(|s| s.uuid == account.uuid).unwrap_or(false) {
                        continue;
                    }
                    if flat_button(ui, &format!("Use {}", account.username), 150.0, 34.0, Btn::Ghost) {
                        app.activate_account(i);
                    }
                }
            });
            ui.add_space(10.0);

            // -------- Java & memory --------
            let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 150.0), Sense::hover());
            card(ui.painter(), rect, 14.0, CARD, None);
            let mut body = egui::UiBuilder::new().max_rect(rect.shrink(16.0));
            body = body;
            ui.scope_builder(body, |ui| {
                ui.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);
                ui.label(RichText::new("JAVA & MEMORY").font(bold(9.5)).color(DIM));
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Memory").font(sans(12.5)).color(TXT));
                    let mut ram = app.config.ram_mb;
                    let slider = ui.add(
                        egui::Slider::new(&mut ram, 1024..=16384)
                            .step_by(512.0)
                            .suffix(" MB")
                            .custom_formatter(|v, _| format!("{:.1} GB", v / 1024.0)),
                    );
                    if slider.changed() {
                        app.config.ram_mb = ram;
                        app.config.save();
                    }
                    ui.label(RichText::new(format!("for {}", app.current().name)).font(sans(11.0)).color(DIM));
                });
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Java path").font(sans(12.5)).color(TXT));
                    text_field(ui, &mut app.config.java_path, "Auto detect (leave empty)", 320.0);
                    if flat_button(ui, "Save", 70.0, 30.0, Btn::Accent) {
                        app.config.save();
                        app.toast("Settings saved");
                    }
                });
                ui.label(
                    RichText::new("Empty Java path uses the Java that matches each Minecraft version automatically.")
                        .font(sans(10.5))
                        .color(DIM),
                );
            });
            ui.add_space(10.0);

            // -------- Discord RPC --------
            let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 122.0), Sense::hover());
            card(ui.painter(), rect, 14.0, CARD, None);
            ui.scope_builder(UiBuilder::new().max_rect(rect.shrink(16.0)), |ui| {
                ui.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);
                ui.label(RichText::new("DISCORD RICH PRESENCE").font(bold(9.5)).color(DIM));
                ui.horizontal(|ui| {
                    let mut on = app.config.discord_rpc;
                    if ui.checkbox(&mut on, RichText::new("Show Noxil Launcher on Discord").font(sans(12.5))).changed() {
                        app.config.discord_rpc = on;
                        app.config.save();
                    }
                    ui.label(
                        RichText::new(match app.discord.status() {
                            discord::STATUS_CONNECTED => "Connected",
                            discord::STATUS_CONNECTING => "Connecting...",
                            discord::STATUS_ERROR => "Discord not detected",
                            _ => "Off",
                        })
                        .font(sans(11.0))
                        .color(if app.discord.status() == discord::STATUS_CONNECTED { GREEN } else { DIM }),
                    );
                });
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Application ID").font(sans(12.5)).color(TXT));
                    text_field(ui, &mut app.config.discord_app_id, "Discord developer application id", 300.0);
                    if flat_button(ui, "Save", 70.0, 30.0, Btn::Accent) {
                        app.config.save();
                        app.toast("Discord RPC saved");
                    }
                });
            });
            ui.add_space(10.0);

            // -------- Network / friends backend --------
            let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 140.0), Sense::hover());
            card(ui.painter(), rect, 14.0, CARD, None);
            ui.scope_builder(UiBuilder::new().max_rect(rect.shrink(16.0)), |ui| {
                ui.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);
                ui.label(RichText::new("FRIENDS & MARKETPLACE BACKEND").font(bold(9.5)).color(DIM));
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Server URL").font(sans(12.5)).color(TXT));
                    text_field(ui, &mut app.config.friends_backend, friends::DEFAULT_BACKEND, 340.0);
                    if flat_button(ui, "Save", 70.0, 30.0, Btn::Accent) {
                        friends::set_backend(&app.config.friends_backend);
                        app.config.save();
                        app.market.state = None;
                        app.market.busy = false;
                        app.toast("Backend saved");
                    }
                });
                ui.checkbox(
                    &mut app.config.minimize_on_launch,
                    RichText::new("Minimize the launcher when Minecraft starts").font(sans(12.0)),
                );
                ui.label(
                    RichText::new("Empty URL uses the built-in Noxil backend.")
                        .font(sans(10.5))
                        .color(DIM),
                );
            });
            ui.add_space(10.0);

            // -------- about --------
            let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 96.0), Sense::hover());
            card(ui.painter(), rect, 14.0, CARD, None);
            ui.painter().text(
                Pos2::new(rect.left() + 18.0, rect.top() + 22.0),
                Align2::LEFT_CENTER,
                "ABOUT",
                bold(9.5),
                DIM,
            );
            ui.painter().text(
                Pos2::new(rect.left() + 18.0, rect.top() + 44.0),
                Align2::LEFT_CENTER,
                "Noxil Launcher v2.0 · new shell built from scratch",
                sans(12.0),
                TXT,
            );
            let br = Rect::from_min_size(Pos2::new(rect.left() + 18.0, rect.top() + 58.0), Vec2::new(w - 36.0, 30.0));
            ui.scope_builder(UiBuilder::new().max_rect(br), |ui| {
                ui.spacing_mut().item_spacing = Vec2::new(8.0, 0.0);
                if flat_button(ui, "Open data folder", 130.0, 30.0, Btn::Ghost) {
                    let dir = paths::data_dir();
                    let _ = std::process::Command::new("xdg-open").arg(dir).spawn();
                }
                if flat_button(ui, "Noxil website", 112.0, 30.0, Btn::Ghost) {
                    app.open_url("https://noxilclient.github.io");
                }
            });
            ui.add_space(12.0);
        });
}

// --------------------------------------------------------------- overlays ----

fn modal_frame(ctx: &egui::Context, screen: Rect, size: Vec2) -> Rect {
    let _ = ctx;
    let rect = Rect::from_center_size(screen.center(), size);
    rect
}

fn overlay_new_instance(app: &mut App, ctx: &egui::Context, screen: Rect) {
    let veil = egui::Area::new(egui::Id::new("new-instance-veil"))
        .order(egui::Order::Foreground)
        .fixed_pos(screen.min);
    veil.show(ctx, |ui| {
        let (full, _) = ui.allocate_exact_size(screen.size(), Sense::click());
        ui.painter().rect_filled(full, Rounding::ZERO, Color32::from_rgba_unmultiplied(4, 4, 8, 170));
        let panel = modal_frame(ctx, screen, Vec2::new(420.0, 238.0));
        card(ui.painter(), panel, 16.0, Color32::from_rgb(20, 20, 30), Some(ACCENT));
        ui.painter().text(
            Pos2::new(panel.left() + 22.0, panel.top() + 28.0),
            Align2::LEFT_CENTER,
            "New instance",
            bold(18.0),
            TXT,
        );
        let inner = Rect::from_min_max(
            Pos2::new(panel.left() + 22.0, panel.top() + 52.0),
            Pos2::new(panel.right() - 22.0, panel.bottom() - 16.0),
        );
        let mut create = false;
        let mut cancel = false;
        ui.scope_builder(UiBuilder::new().max_rect(inner), |ui| {
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 7.0);
            field_label(ui, "Name");
            text_field(ui, &mut app.new_name, "My instance", inner.width());
            field_label(ui, "Minecraft version");
            egui::ComboBox::from_id_salt("new-inst-version")
                .selected_text(app.new_version.clone())
                .width(inner.width())
                .show_ui(ui, |ui| {
                    for v in ["26.3", "1.21.11", "1.21.4", "1.21.1", "1.20.1", "1.8.9", "1.7.10"] {
                        ui.selectable_value(&mut app.new_version, v.to_string(), v);
                    }
                });
            if !app.new_error.is_empty() {
                ui.label(RichText::new(&app.new_error).font(sans(11.0)).color(RED));
            }
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if flat_button(ui, "Create", 120.0, 34.0, Btn::Accent) {
                    create = true;
                }
                if flat_button(ui, "Cancel", 96.0, 34.0, Btn::Ghost) {
                    cancel = true;
                }
            });
        });
        if create {
            app.create_new_instance();
        }
        if cancel || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            app.new_instance_open = false;
        }
    });
}

fn overlay_login(app: &mut App, ctx: &egui::Context, screen: Rect) {
    let veil = egui::Area::new(egui::Id::new("login-veil"))
        .order(egui::Order::Foreground)
        .fixed_pos(screen.min);
    veil.show(ctx, |ui| {
        let (full, _) = ui.allocate_exact_size(screen.size(), Sense::click());
        ui.painter().rect_filled(full, Rounding::ZERO, Color32::from_rgba_unmultiplied(4, 4, 8, 180));
        let panel = modal_frame(ctx, screen, Vec2::new(440.0, 280.0));
        card(ui.painter(), panel, 16.0, Color32::from_rgb(20, 20, 30), Some(ACCENT));
        let p = ui.painter();
        p.text(
            Pos2::new(panel.left() + 22.0, panel.top() + 28.0),
            Align2::LEFT_CENTER,
            "Sign in with Microsoft",
            bold(18.0),
            TXT,
        );
        let inner = Rect::from_min_max(
            Pos2::new(panel.left() + 22.0, panel.top() + 54.0),
            Pos2::new(panel.right() - 22.0, panel.bottom() - 16.0),
        );
        match app.login_code.clone() {
            Some((code, url)) => {
                p.text(
                    Pos2::new(inner.left(), inner.top() + 12.0),
                    Align2::LEFT_CENTER,
                    "Open this page and enter the code:",
                    sans(12.5),
                    MUTED,
                );
                p.text(
                    Pos2::new(inner.left(), inner.top() + 34.0),
                    Align2::LEFT_CENTER,
                    url.clone(),
                    sans(11.5),
                    ACCENT,
                );
                let code_rect = Rect::from_min_size(Pos2::new(inner.left(), inner.top() + 52.0), Vec2::new(inner.width(), 58.0));
                p.rect_filled(code_rect, Rounding::same(12.0), Color32::from_rgb(12, 12, 20));
                p.rect_stroke(code_rect, Rounding::same(12.0), Stroke::new(1.0, LINE));
                p.text(code_rect.center(), Align2::CENTER_CENTER, &code, display(30.0), TXT);
            }
            None => {
                p.text(
                    Pos2::new(inner.left(), inner.top() + 14.0),
                    Align2::LEFT_CENTER,
                    "Contacting Microsoft...",
                    sans(12.5),
                    MUTED,
                );
            }
        }
        if !app.login_error.is_empty() {
            p.text(
                Pos2::new(inner.left(), inner.top() + 128.0),
                Align2::LEFT_CENTER,
                &app.login_error,
                sans(11.5),
                RED,
            );
        }
        p.text(
            Pos2::new(inner.left(), inner.top() + 152.0),
            Align2::LEFT_CENTER,
            if app.login_busy {
                "Waiting for approval in the browser..."
            } else {
                "Sign-in finished."
            },
            sans(11.0),
            DIM,
        );
        let br = Rect::from_min_size(Pos2::new(inner.left(), inner.bottom() - 38.0), Vec2::new(inner.width(), 34.0));
        let mut copy = false;
        let mut close = false;
        ui.scope_builder(UiBuilder::new().max_rect(br), |ui| {
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 0.0);
            if app.login_code.is_some() && flat_button(ui, "Open page again", 134.0, 34.0, Btn::Accent) {
                copy = true;
            }
            if flat_button(ui, "Cancel", 92.0, 34.0, Btn::Ghost) {
                close = true;
            }
        });
        if copy {
            if let Some((_, url)) = &app.login_code {
                app.open_url(url);
            }
        }
        if close || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            app.cancel_login();
        }
    });
}
