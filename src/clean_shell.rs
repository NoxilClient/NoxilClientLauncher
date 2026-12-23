//! Clean launcher shell, written from scratch.
//!
//! Layout researched from what Minecraft players like in modern launchers
//! (Lunar 2025, Modrinth App, Essential): a slim floating icon rail on the
//! left, a dark plum canvas with slow luminous glows, a "Welcome back" header,
//! one clear launch card with the big Play button, instance / edition pickers
//! right next to it, and the character showcase on the right.

use super::*;

const RAIL_W: f32 = 74.0;
const BG_TOP: (f32, f32, f32) = (23.0, 14.0, 30.0);
const BG_BOT: (f32, f32, f32) = (10.0, 7.0, 15.0);
const CARD_TOP: (u8, u8, u8) = (34, 22, 46);
const CARD_BOT: (u8, u8, u8) = (22, 14, 32);
fn card_edge() -> Color32 { Color32::from_rgba_unmultiplied(255, 214, 228, 30) }

fn loader_label(inst: &Instance) -> String {
    match inst.loader.to_lowercase().as_str() {
        "fabric" => "Fabric".to_string(),
        "forge" => "Forge".to_string(),
        "neoforge" => "NeoForge".to_string(),
        "quilt" => "Quilt".to_string(),
        "" => "Vanilla".to_string(),
        other => other.to_string(),
    }
}
const TXT_HI_C: Color32 = Color32::from_rgb(255, 246, 249);
const TXT_MID_C: Color32 = Color32::from_rgb(207, 196, 218);
const TXT_LOW_C: Color32 = Color32::from_rgb(140, 128, 160);
const ROSE_A: Color32 = Color32::from_rgb(255, 112, 158);
const ROSE_B: Color32 = Color32::from_rgb(232, 52, 118);
const VIOLET: Color32 = Color32::from_rgb(150, 110, 255);

impl App {
    /// Entry point called by `cookie_shell` for Home, Locker, Marketplace and Settings.
    pub(super) fn clean_shell(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let main = self.clean_frame(ui, rect);
        match self.page {
            Page::Home => self.clean_home(ui, main),
            Page::Looks | Page::Market => {
                let inner = Rect::from_min_max(
                    main.min + Vec2::new(8.0, 12.0),
                    main.max - Vec2::new(14.0, 10.0),
                );
                self.cookie_locker(ui, inner);
            }
            Page::Settings => self.clean_settings(ui, main),
            _ => {
                self.go(Page::Home);
            }
        }
        if self.instance_picker {
            self.clean_picker(ui, rect);
        }
        self.cookie_window_controls(ui, rect);
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(16));
    }

    // ------------------------------------------------------------ backdrop ----

    /// Smooth animated dark plum canvas with slow rose and violet glows.
    fn clean_backdrop(&self, ui: &mut egui::Ui, rect: Rect) {
        let painter = ui.painter().with_clip_rect(rect);
        let r = 22.0f32;
        let t = self.time;
        let w = rect.width();
        let h = rect.height();
        let l = rect.left();
        let tp = rect.top();
        let cx = rect.center().x;
        let cy = rect.center().y;
        let br = rect.right();
        let bt = rect.bottom();

        let glows: [(f32, f32, f32, (f32, f32, f32), f32); 6] = [
            (
                l + w * (0.26 + 0.06 * (t * 0.21).sin()),
                tp + h * (0.24 + 0.05 * (t * 0.17).cos()),
                w * 0.50,
                (255.0, 70.0, 124.0),
                0.40,
            ),
            (
                br - w * (0.18 + 0.05 * (t * 0.19 + 1.0).sin()),
                tp + h * (0.40 + 0.06 * (t * 0.23).cos()),
                w * 0.46,
                (126.0, 72.0, 255.0),
                0.34,
            ),
            (
                l + w * (0.50 + 0.07 * (t * 0.16 + 2.0).cos()),
                bt - h * 0.06,
                w * 0.44,
                (255.0, 110.0, 150.0),
                0.20,
            ),
            (
                l + w * 0.62,
                tp + h * 0.20,
                w * 0.30,
                (96.0, 190.0, 255.0),
                0.10,
            ),
            (
                cx,
                bt + h * 0.04,
                w * 0.52,
                (4.0, 2.0, 8.0),
                0.55,
            ),
            (
                cx,
                tp - h * 0.06,
                w * 0.55,
                (12.0, 8.0, 18.0),
                0.45,
            ),
        ];

        let nx = 48usize;
        let ny = 32usize;
        let mut mesh = egui::Mesh::default();
        for iy in 0..=ny {
            let fy = iy as f32 / ny as f32;
            for ix in 0..=nx {
                let fx = ix as f32 / nx as f32;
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
                let g = ((p.y - tp) / h).clamp(0.0, 1.0);
                let mut c = [
                    BG_TOP.0 + (BG_BOT.0 - BG_TOP.0) * g,
                    BG_TOP.1 + (BG_BOT.1 - BG_TOP.1) * g,
                    BG_TOP.2 + (BG_BOT.2 - BG_TOP.2) * g,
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
                mesh.colored_vertex(
                    p,
                    Color32::from_rgb(
                        c[0].clamp(0.0, 255.0) as u8,
                        c[1].clamp(0.0, 255.0) as u8,
                        c[2].clamp(0.0, 255.0) as u8,
                    ),
                );
            }
        }
        let row = nx + 1;
        for iy in 0..ny {
            for ix in 0..nx {
                let i0 = (iy * row + ix) as u32;
                mesh.add_triangle(i0, i0 + 1, i0 + row as u32);
                mesh.add_triangle(i0 + 1, i0 + row as u32 + 1, i0 + row as u32);
            }
        }
        painter.add(egui::Shape::mesh(mesh));

        // tiny drifting embers
        for i in 0..8 {
            let fi = i as f32;
            let prog = (fi * 0.137 + 0.09 + t * (0.016 + 0.010 * ((fi * 0.31) % 1.0))) % 1.0;
            let fx = 0.08 + 0.84 * ((fi * 0.618 + 0.23) % 1.0) + 0.015 * (t * 0.4 + fi).sin();
            let p = egui::pos2(l + w * fx, bt - h * (0.08 + 0.84 * prog));
            let fade = (prog * 6.0).min(1.0) * ((1.0 - prog) * 4.0).min(1.0);
            let rad = 2.0 + 2.0 * ((fi * 0.43 + 0.15) % 1.0);
            radial_glow(&painter, p, rad * 4.0, Color32::from_rgb(255, 150, 190), (30.0 * fade) as u8);
            painter.circle_filled(p, rad, Color32::from_rgba_unmultiplied(255, 226, 240, (90.0 * fade) as u8));
        }

        painter.rect_stroke(
            rect.shrink(1.0),
            Rounding::same(r - 1.0),
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 220, 232, 40)),
        );
    }

    // -------------------------------------------------------------- frame -----

    /// Draws backdrop, floating left rail and top bar. Returns the main content rect.
    fn clean_frame(&mut self, ui: &mut egui::Ui, rect: Rect) -> Rect {
        let ctx = ui.ctx().clone();
        self.clean_backdrop(ui, rect);
        let painter = ui.painter().with_clip_rect(rect);

        // ---- floating icon rail ----
        let rail = Rect::from_min_size(
            egui::pos2(rect.left() + 14.0, rect.top() + 14.0),
            Vec2::new(RAIL_W, rect.height() - 28.0),
        );
        radial_glow(&painter, rail.center(), rail.width() * 1.3, Color32::from_rgb(4, 2, 8), 90);
        rounded_gradient(
            &painter,
            rail,
            22.0,
            Color32::from_rgba_unmultiplied(42, 28, 58, 232),
            Color32::from_rgba_unmultiplied(24, 16, 36, 232),
            false,
        );
        painter.rect_stroke(
            rail,
            Rounding::same(22.0),
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 220, 232, 34)),
        );

        // logo mark: gradient tile with an "N"
        let logo = Rect::from_center_size(egui::pos2(rail.center().x, rail.top() + 34.0), Vec2::splat(40.0));
        radial_glow(&painter, logo.center(), 34.0, ROSE_A, 42);
        rounded_gradient3(&painter, logo, 13.0, Color32::from_rgb(255, 176, 200), ROSE_A, ROSE_B);
        rounded_gradient(
            &painter,
            Rect::from_min_size(logo.min + Vec2::new(3.0, 2.0), Vec2::new(logo.width() - 6.0, logo.height() * 0.44)),
            9.0,
            Color32::from_rgba_unmultiplied(255, 255, 255, 70),
            Color32::from_rgba_unmultiplied(255, 255, 255, 0),
            false,
        );
        let nf = inter_bold(20.0);
        let nw = cx_text_width(&painter, "N", &nf);
        painter.text(
            logo.center() + Vec2::new(0.0, 1.0),
            Align2::CENTER_CENTER,
            "N",
            nf,
            Color32::WHITE,
        );
        let _ = nw;

        // nav items: Home / Locker / Marketplace / Settings
        let navs: [(Page, usize, &str); 4] = [
            (Page::Home, 0, "Home"),
            (Page::Looks, 1, "Locker"),
            (Page::Market, 3, "Marketplace"),
            (Page::Settings, 2, "Settings"),
        ];
        let mut go_to: Option<Page> = None;
        for (i, (page, icon, label)) in navs.iter().enumerate() {
            let active = self.page == *page
                || (*page == Page::Looks && self.page == Page::Market && false);
            let c = egui::pos2(rail.center().x, rail.top() + 96.0 + i as f32 * 54.0);
            let br = Rect::from_center_size(c, Vec2::splat(42.0));
            let hit = ui
                .interact(br, egui::Id::new(("clean-nav", i)), Sense::click())
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text(*label);
            let hov = ctx.animate_bool_with_time(egui::Id::new(("clean-nav-h", i)), hit.hovered(), 0.14);
            if active {
                radial_glow(&painter, c, 34.0, ROSE_A, 52);
                rounded_gradient(&painter, br, 13.0, ROSE_A, ROSE_B, false);
                rounded_gradient(
                    &painter,
                    Rect::from_min_size(br.min + Vec2::new(3.0, 2.0), Vec2::new(br.width() - 6.0, br.height() * 0.44)),
                    9.0,
                    Color32::from_rgba_unmultiplied(255, 255, 255, 60),
                    Color32::from_rgba_unmultiplied(255, 255, 255, 0),
                    false,
                );
            } else if hov > 0.01 {
                painter.rect_filled(
                    br,
                    Rounding::same(13.0),
                    Color32::from_rgba_unmultiplied(255, 214, 230, (28.0 * hov) as u8),
                );
            }
            let col = if active {
                Color32::WHITE
            } else {
                cx_mix(Color32::from_rgb(206, 194, 218), Color32::WHITE, hov)
            };
            if *icon == 3 {
                // marketplace: tag / bag icon
                let st = Stroke::new(1.9, col);
                let s = 6.0;
                painter.line_segment([c + Vec2::new(-s, s * 0.9), c + Vec2::new(-s, -s * 0.2)], st);
                painter.line_segment([c + Vec2::new(-s, -s * 0.2), c + Vec2::new(-s * 0.2, -s)], st);
                painter.line_segment([c + Vec2::new(-s * 0.2, -s), c + Vec2::new(s, -s * 0.2)], st);
                painter.line_segment([c + Vec2::new(s, -s * 0.2), c + Vec2::new(s * 0.2, s)], st);
                painter.line_segment([c + Vec2::new(s * 0.2, s), c + Vec2::new(-s, s * 0.9)], st);
                painter.circle_filled(c + Vec2::new(-s * 0.35, -s * 0.35), 1.2, col);
            } else {
                cookie_nav_icon(&painter, *icon, c, col, 6.6);
            }
            if hit.clicked() && !active {
                go_to = Some(*page);
            }
        }

        // account avatar at the bottom of the rail
        let av_c = egui::pos2(rail.center().x, rail.bottom() - 38.0);
        let av = Rect::from_center_size(av_c, Vec2::splat(38.0));
        let initial = self
            .clean_name()
            .chars()
            .next()
            .unwrap_or('P')
            .to_uppercase()
            .next()
            .unwrap_or('P');
        rounded_gradient(&painter, av, 19.0, Color32::from_rgb(92, 70, 140), Color32::from_rgb(54, 38, 88), false);
        painter.circle_stroke(av_c, 19.0, Stroke::new(1.5, Color32::from_rgba_unmultiplied(255, 220, 232, 70)));
        painter.text(av_c, Align2::CENTER_CENTER, initial.to_string(), inter_bold(15.0), Color32::WHITE);
        // online dot
        painter.circle_filled(av_c + Vec2::new(13.0, 13.0), 6.0, Color32::from_rgb(18, 12, 26));
        painter.circle_filled(av_c + Vec2::new(13.0, 13.0), 4.2, Color32::from_rgb(84, 226, 140));

        // ---- top bar: instance pill + (window controls are drawn by the caller) ----
        let inst = self.current();
        let inst_label = if self.edition == 1 {
            "Bedrock".to_string()
        } else {
            format!("{}  ·  {}", inst.name, loader_label(&inst))
        };
        let pf = inter_semi(11.6);
        let lw = cx_text_width(&painter, &inst_label, &pf);
        let pw = (lw + 64.0).clamp(120.0, 280.0);
        let pill = Rect::from_min_size(
            egui::pos2(rect.right() - 96.0 - pw, rect.top() + 16.0),
            Vec2::new(pw, 34.0),
        );
        let ph = ui
            .interact(pill, egui::Id::new("clean-instance-pill"), Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text("Switch instance");
        let phv = ctx.animate_bool_with_time(egui::Id::new("clean-instance-h"), ph.hovered(), 0.14);
        rounded_gradient(
            &painter,
            pill,
            17.0,
            cx_mix(Color32::from_rgba_unmultiplied(46, 30, 64, 220), Color32::from_rgba_unmultiplied(74, 46, 98, 236), phv),
            cx_mix(Color32::from_rgba_unmultiplied(26, 17, 38, 220), Color32::from_rgba_unmultiplied(44, 28, 62, 236), phv),
            false,
        );
        painter.rect_stroke(
            pill,
            Rounding::same(17.0),
            Stroke::new(1.0, cx_mix(card_edge(), Color32::from_rgba_unmultiplied(255, 220, 232, 90), phv)),
        );
        // cube icon
        let ic = egui::pos2(pill.left() + 19.0, pill.center().y);
        let icc = cx_mix(TXT_MID_C, Color32::WHITE, phv);
        painter.rect_stroke(Rect::from_center_size(ic, Vec2::splat(11.0)), Rounding::same(3.0), Stroke::new(1.7, icc));
        painter.line_segment([ic + Vec2::new(-5.5, -2.0), ic + Vec2::new(0.0, -5.5)], Stroke::new(1.4, icc));
        painter.line_segment([ic + Vec2::new(0.0, -5.5), ic + Vec2::new(5.5, -2.0)], Stroke::new(1.4, icc));
        painter.text(
            egui::pos2(pill.left() + 32.0, pill.center().y),
            Align2::LEFT_CENTER,
            cx_truncate(&painter, &inst_label, &pf, pill.width() - 54.0),
            pf,
            cx_mix(TXT_HI_C, Color32::WHITE, phv),
        );
        let cvx = pill.right() - 16.0;
        painter.line_segment([egui::pos2(cvx - 3.5, pill.center().y - 2.0), egui::pos2(cvx, pill.center().y + 2.0)], Stroke::new(1.7, icc));
        painter.line_segment([egui::pos2(cvx, pill.center().y + 2.0), egui::pos2(cvx + 3.5, pill.center().y - 2.0)], Stroke::new(1.7, icc));
        if ph.clicked() {
            self.instance_picker = true;
        }

        if let Some(page) = go_to {
            self.go(page);
        }

        // main content area (right of the rail, under the top bar)
        Rect::from_min_max(
            egui::pos2(rail.right() + 26.0, rect.top() + 66.0),
            egui::pos2(rect.right() - 22.0, rect.bottom() - 20.0),
        )
    }

    fn clean_name(&self) -> String {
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

    // --------------------------------------------------------------- home -----

    fn clean_home(&mut self, ui: &mut egui::Ui, main: Rect) {
        let ctx = ui.ctx().clone();
        let painter = ui.painter().with_clip_rect(main);
        let enter = cx_ease(self.page_enter.clamp(0.0, 1.0));
        let slide = (1.0 - enter) * 14.0;
        let name = self.clean_name();
        let running = self.game_alive();
        let launching = self.launching.load(std::sync::atomic::Ordering::Relaxed);
        let ready = self.time > 0.6;

        let left_w = (main.width() * 0.44).clamp(300.0, 440.0);
        let left = Rect::from_min_max(main.min, egui::pos2(main.left() + left_w, main.bottom()));
        let right = Rect::from_min_max(egui::pos2(left.right() + 26.0, main.top()), main.max);

        // ---------- welcome header ----------
        let wy = left.top() + 18.0 + slide;
        painter.text(
            egui::pos2(left.left() + 4.0, wy),
            Align2::LEFT_CENTER,
            "Welcome back,",
            inter_med(13.5),
            TXT_MID_C,
        );
        let name_f = inter_bold(38.0);
        let name_shown = cx_truncate(&painter, &name, &name_f, left.width() - 24.0);
        radial_glow(&painter, egui::pos2(left.left() + 110.0, wy + 36.0), 150.0, ROSE_A, 30);
        painter.text(
            egui::pos2(left.left() + 5.0, wy + 38.0),
            Align2::LEFT_CENTER,
            &name_shown,
            name_f.clone(),
            Color32::from_rgba_unmultiplied(6, 3, 12, 150),
        );
        painter.text(
            egui::pos2(left.left() + 4.0, wy + 36.0),
            Align2::LEFT_CENTER,
            &name_shown,
            name_f,
            TXT_HI_C,
        );
        // status line
        let (status, dot) = if running {
            ("Game running", Color32::from_rgb(255, 196, 92))
        } else if launching {
            ("Launching…", Color32::from_rgb(160, 140, 255))
        } else {
            ("Ready to play", Color32::from_rgb(84, 226, 140))
        };
        let sy = wy + 74.0;
        let sf = inter_med(12.0);
        let sw = cx_text_width(&painter, status, &sf);
        let dot_x = left.left() + 4.0 + 5.0;
        radial_glow(&painter, egui::pos2(dot_x, sy), 11.0, dot, 90);
        painter.circle_filled(egui::pos2(dot_x, sy), 4.2, dot);
        painter.text(egui::pos2(dot_x + 13.0, sy), Align2::LEFT_CENTER, status, sf, TXT_MID_C);
        let _ = sw;

        // ---------- launch card ----------
        let card = Rect::from_min_size(
            egui::pos2(left.left(), sy + 26.0),
            Vec2::new(left.width(), 268.0),
        );
        radial_glow(&painter, card.center() + Vec2::new(0.0, 16.0), card.width() * 0.62, Color32::from_rgb(4, 2, 8), 130);
        rounded_gradient(&painter, card, 22.0, Color32::from_rgb(CARD_TOP.0, CARD_TOP.1, CARD_TOP.2), Color32::from_rgb(CARD_BOT.0, CARD_BOT.1, CARD_BOT.2), false);
        rounded_gradient(
            &painter,
            Rect::from_min_size(card.min + Vec2::new(10.0, 2.0), Vec2::new(card.width() - 20.0, 54.0)),
            16.0,
            Color32::from_rgba_unmultiplied(255, 224, 238, 16),
            Color32::from_rgba_unmultiplied(255, 224, 238, 0),
            false,
        );
        painter.rect_stroke(card, Rounding::same(22.0), Stroke::new(1.0, card_edge()));

        // instance row inside the card
        let inst = self.current();
        let iy = card.top() + 46.0;
        let icon = Rect::from_min_size(egui::pos2(card.left() + 20.0, iy - 22.0), Vec2::splat(44.0));
        rounded_gradient(&painter, icon, 12.0, Color32::from_rgb(255, 130, 172), ROSE_B, false);
        let vshort = inst.mc_version.split('.').take(2).collect::<Vec<_>>().join(".");
        painter.text(icon.center(), Align2::CENTER_CENTER, cx_truncate(&painter, &vshort, &inter_bold(13.0), 36.0), inter_bold(13.0), Color32::WHITE);
        painter.text(
            egui::pos2(icon.right() + 12.0, iy - 8.0),
            Align2::LEFT_CENTER,
            cx_truncate(&painter, &inst.name, &inter_semi(15.0), card.width() - 220.0),
            inter_semi(15.0),
            TXT_HI_C,
        );
        let sub = format!("Minecraft {}  ·  {}", inst.mc_version, loader_label(&inst));
        painter.text(
            egui::pos2(icon.right() + 12.0, iy + 10.0),
            Align2::LEFT_CENTER,
            cx_truncate(&painter, &sub, &inter_med(11.2), card.width() - 220.0),
            inter_med(11.2),
            TXT_LOW_C,
        );

        // Java / Bedrock sliding toggle at the right of the instance row
        let tg = Rect::from_min_size(egui::pos2(card.right() - 18.0 - 124.0, iy - 17.0), Vec2::new(124.0, 34.0));
        painter.rect_filled(tg, Rounding::same(17.0), Color32::from_rgba_unmultiplied(12, 8, 20, 200));
        painter.rect_stroke(tg, Rounding::same(17.0), Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 220, 232, 26)));
        let half = 58.0f32;
        let j_hit = ui.interact(Rect::from_min_size(egui::pos2(tg.left() + 4.0, tg.top() + 4.0), Vec2::new(half, 26.0)), egui::Id::new("clean-ed-java"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        let b_hit = ui.interact(Rect::from_min_size(egui::pos2(tg.left() + 4.0 + half + 2.0, tg.top() + 4.0), Vec2::new(half, 26.0)), egui::Id::new("clean-ed-bedrock"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        let sel_k = ctx.animate_value_with_time(egui::Id::new("clean-ed-k"), self.edition as f32, 0.20);
        let seg = Rect::from_center_size(
            egui::pos2(tg.center().x - 31.0 + sel_k * 62.0, tg.center().y),
            Vec2::new(56.0, 26.0),
        );
        rounded_gradient(&painter, seg, 13.0, ROSE_A, ROSE_B, false);
        let dim_c = Color32::from_rgb(168, 156, 186);
        painter.text(egui::pos2(tg.center().x - 31.0, tg.center().y), Align2::CENTER_CENTER, "Java", inter_semi(11.2), cx_mix(dim_c, Color32::WHITE, 1.0 - sel_k));
        painter.text(egui::pos2(tg.center().x + 31.0, tg.center().y), Align2::CENTER_CENTER, "Bedrock", inter_semi(11.2), cx_mix(dim_c, Color32::WHITE, sel_k));
        if j_hit.clicked() && self.edition != 0 {
            self.edition = 0;
            self.version_menu = false;
        }
        if b_hit.clicked() && self.edition != 1 {
            self.edition = 1;
            self.version_menu = false;
        }

        // big Play button
        let pb = Rect::from_min_size(egui::pos2(card.left() + 18.0, iy + 42.0), Vec2::new(card.width() - 36.0, 72.0));
        let phit = ui
            .interact(pb, egui::Id::new("clean-play"), Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        let phov = ctx.animate_bool_with_time(egui::Id::new("clean-play-h"), phit.hovered(), 0.15);
        let pressed = phit.is_pointer_button_down_on();
        let pbr = pb.translate(Vec2::new(0.0, if pressed { 3.0 } else { -2.0 * phov }));
        radial_glow(&painter, pbr.center() + Vec2::new(0.0, 10.0), pbr.width() * 0.48, if running { Color32::from_rgb(226, 70, 70) } else { ROSE_A }, (70.0 + 26.0 * phov + 8.0 * (self.time * 2.2).sin()) as u8);
        let (t3, m3, b3) = if running {
            (
                cx_mix(Color32::from_rgb(255, 158, 150), Color32::from_rgb(255, 184, 176), phov),
                cx_mix(Color32::from_rgb(244, 96, 88), Color32::from_rgb(255, 120, 110), phov),
                cx_mix(Color32::from_rgb(196, 48, 48), Color32::from_rgb(222, 66, 60), phov),
            )
        } else {
            (
                cx_mix(Color32::from_rgb(255, 200, 220), Color32::from_rgb(255, 224, 236), phov),
                cx_mix(Color32::from_rgb(255, 104, 158), Color32::from_rgb(255, 136, 180), phov),
                cx_mix(Color32::from_rgb(216, 40, 112), Color32::from_rgb(238, 66, 134), phov),
            )
        };
        rounded_gradient3(&painter, pbr, 36.0, t3, m3, b3);
        rounded_gradient(
            &painter,
            Rect::from_min_size(pbr.min + Vec2::new(6.0, 2.5), Vec2::new(pbr.width() - 12.0, pbr.height() * 0.44)),
            30.0,
            Color32::from_rgba_unmultiplied(255, 255, 255, 90),
            Color32::from_rgba_unmultiplied(255, 255, 255, 0),
            false,
        );
        {
            let phase = (self.time * 0.42) % 1.0;
            let sx = pbr.left() - 70.0 + phase * (pbr.width() + 140.0);
            let clip_p = painter.with_clip_rect(pbr);
            radial_glow(&clip_p, egui::pos2(sx, pbr.center().y - 8.0), 34.0, Color32::WHITE, 40);
        }
        painter.rect_stroke(pbr, Rounding::same(36.0), Stroke::new(1.3, Color32::from_rgba_unmultiplied(255, 255, 255, 90)));
        let label = if running { "Stop" } else if launching { "Launching…" } else { "Play" };
        let lf = inter_bold(23.0);
        let ltw = cx_text_width(&painter, label, &lf);
        let group = 16.0 + 12.0 + ltw;
        let gx = pbr.center().x - group * 0.5;
        let iy2 = pbr.center().y;
        let icon_draw = |oy: f32, c: Color32| -> egui::Shape {
            let pts = if running {
                vec![
                    egui::pos2(gx + 2.0, iy2 - 8.0 + oy),
                    egui::pos2(gx + 15.0, iy2 - 8.0 + oy),
                    egui::pos2(gx + 15.0, iy2 + 8.0 + oy),
                    egui::pos2(gx + 2.0, iy2 + 8.0 + oy),
                ]
            } else {
                vec![
                    egui::pos2(gx + 1.0, iy2 - 9.0 + oy),
                    egui::pos2(gx + 1.0, iy2 + 9.0 + oy),
                    egui::pos2(gx + 15.0, iy2 - 1.0 + oy),
                    egui::pos2(gx + 15.0, iy2 + 1.0 + oy),
                ]
            };
            egui::Shape::convex_polygon(pts, c, Stroke::NONE)
        };
        painter.add(icon_draw(2.0, Color32::from_rgba_unmultiplied(110, 12, 48, 110)));
        painter.add(icon_draw(0.0, Color32::WHITE));
        painter.text(egui::pos2(gx + 28.0, iy2 + 1.5), Align2::LEFT_CENTER, label, lf.clone(), Color32::from_rgba_unmultiplied(110, 12, 48, 110));
        painter.text(egui::pos2(gx + 28.0, iy2), Align2::LEFT_CENTER, label, lf, Color32::WHITE);
        if phit.clicked() && ready && !launching {
            if running {
                self.stop_game();
            } else if self.edition == 1 {
                self.start_bedrock("Bedrock");
            } else {
                self.play();
            }
        }
        if ready && !launching && ctx.input(|i| i.key_pressed(egui::Key::Enter)) && self.edition == 0 {
            if running {
                self.stop_game();
            } else {
                self.play();
            }
        }

        // quick buttons row (instances + locker)
        let qy = pb.bottom() + 16.0;
        let qh = 36.0f32;
        let qw = (card.width() - 36.0 - 10.0) * 0.5;
        let q1 = Rect::from_min_size(egui::pos2(card.left() + 18.0, qy), Vec2::new(qw, qh));
        let q2 = Rect::from_min_size(egui::pos2(q1.right() + 10.0, qy), Vec2::new(qw, qh));
        let mut open_picker = false;
        let mut open_locker = false;
        for (i, (r, txt, _)) in [(q1, "Instances", 0), (q2, "Locker", 1)].iter().enumerate() {
            let hit = ui
                .interact(*r, egui::Id::new(("clean-quick", i)), Sense::click())
                .on_hover_cursor(egui::CursorIcon::PointingHand);
            let hv = ctx.animate_bool_with_time(egui::Id::new(("clean-quick-h", i)), hit.hovered(), 0.14);
            rounded_gradient(
                &painter,
                *r,
                12.0,
                cx_mix(Color32::from_rgb(42, 28, 58), Color32::from_rgb(64, 42, 84), hv),
                cx_mix(Color32::from_rgb(28, 18, 40), Color32::from_rgb(44, 28, 60), hv),
                false,
            );
            painter.rect_stroke(
                *r,
                Rounding::same(12.0),
                Stroke::new(1.0, cx_mix(Color32::from_rgba_unmultiplied(255, 214, 228, 26), Color32::from_rgba_unmultiplied(255, 220, 232, 80), hv)),
            );
            painter.text(r.center(), Align2::CENTER_CENTER, *txt, inter_semi(12.2), cx_mix(TXT_MID_C, Color32::WHITE, hv));
            if hit.clicked() {
                if i == 0 {
                    open_picker = true;
                } else {
                    open_locker = true;
                }
            }
        }
        if open_picker {
            self.instance_picker = true;
        }
        if open_locker {
            self.go(Page::Looks);
        }

        // footer line
        let foot = format!("Noxil Client  ·  {} instances", self.instances.len());
        painter.text(egui::pos2(left.left() + 4.0, card.bottom() + 26.0), Align2::LEFT_CENTER, foot, inter_med(11.0), TXT_LOW_C);

        // ---------- character showcase ----------
        let sc = Rect::from_min_size(right.min, Vec2::new(right.width(), right.height().max(240.0)));
        radial_glow(&painter, sc.center() + Vec2::new(0.0, sc.height() * 0.30), sc.width() * 0.62, Color32::from_rgb(4, 2, 8), 110);
        rounded_gradient(&painter, sc, 24.0, Color32::from_rgb(30, 20, 44), Color32::from_rgb(18, 12, 28), false);
        radial_glow(&painter, sc.center() + Vec2::new(0.0, sc.height() * 0.10), sc.width() * 0.55, ROSE_A, 34);
        rounded_gradient(
            &painter,
            Rect::from_min_size(sc.min + Vec2::new(12.0, 2.0), Vec2::new(sc.width() - 24.0, 70.0)),
            18.0,
            Color32::from_rgba_unmultiplied(255, 224, 238, 14),
            Color32::from_rgba_unmultiplied(255, 224, 238, 0),
            false,
        );
        painter.rect_stroke(sc, Rounding::same(24.0), Stroke::new(1.0, card_edge()));

        // pedestal
        let ped_c = egui::pos2(sc.center().x, sc.bottom() - 62.0);
        radial_glow(&painter, ped_c + Vec2::new(0.0, 4.0), sc.width() * 0.34, Color32::from_rgb(255, 96, 150), 40);
        let ped = Rect::from_center_size(ped_c, Vec2::new(sc.width() * 0.46, 20.0));
        rounded_gradient(&painter, ped, 10.0, Color32::from_rgba_unmultiplied(92, 62, 124, 150), Color32::from_rgba_unmultiplied(40, 26, 60, 90), false);
        painter.rect_stroke(ped, Rounding::same(10.0), Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 214, 232, 40)));

        let size = (sc.height() * 0.46).clamp(150.0, 230.0);
        let center = egui::pos2(sc.center().x, sc.top() + sc.height() * 0.52);
        self.clean_player(ui, sc, center, size, &name);
    }

    /// Still 3D character that turns when dragged, with the pet beside it and
    /// the name pill clearly above the head.
    fn clean_player(&mut self, ui: &mut egui::Ui, sc: Rect, center: egui::Pos2, size: f32, name: &str) {
        let ctx = ui.ctx().clone();
        let painter = ui.painter().with_clip_rect(sc);
        self.load_slots();
        let feet = egui::pos2(center.x, center.y + size * 0.5);
        let head_top = feet.y - size * 1.20;
        radial_glow(&painter, egui::pos2(feet.x, feet.y - size * 0.5), size * 1.05, ROSE_A, 42);

        // pet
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
            egui::pos2(feet.x - size * 0.40, feet.y - size * 0.22),
            Vec2::splat(size * 0.60),
        );
        preview_pet(&painter, pet_rect, &pet_name, self.time);

        // drag area to rotate the model
        let area = Rect::from_min_max(
            egui::pos2(center.x - size * 0.50, head_top - 4.0),
            egui::pos2(center.x + size * 0.50, feet.y + 6.0),
        );
        let rot = ui.interact(area, egui::Id::new("clean-skin-drag"), Sense::drag());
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

        // name pill, centered and floating above the head with a clear gap
        let nf = inter_semi(11.6);
        let tw = cx_text_width(&painter, name, &nf);
        let coin_r = 5.5f32;
        let gap = 7.0f32;
        let group_w = tw + gap + coin_r * 2.0;
        let pill_w = group_w + 34.0;
        let pill = Rect::from_min_size(
            egui::pos2(center.x - pill_w * 0.5, head_top - 40.0),
            Vec2::new(pill_w, 26.0),
        );
        radial_glow(&painter, pill.center() + Vec2::new(0.0, 4.0), pill_w * 0.7, Color32::from_rgb(4, 2, 8), 90);
        rounded_gradient(
            &painter,
            pill,
            13.0,
            Color32::from_rgb(70, 46, 100),
            Color32::from_rgb(38, 24, 58),
            false,
        );
        rounded_gradient(
            &painter,
            Rect::from_min_size(pill.min + Vec2::new(4.0, 1.5), Vec2::new(pill.width() - 8.0, 10.0)),
            6.0,
            Color32::from_rgba_unmultiplied(255, 230, 242, 34),
            Color32::from_rgba_unmultiplied(255, 230, 242, 0),
            false,
        );
        painter.rect_stroke(
            pill,
            Rounding::same(13.0),
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 220, 236, 70)),
        );
        let text_left = pill.center().x - group_w * 0.5;
        painter.text(
            egui::pos2(text_left, pill.center().y),
            Align2::LEFT_CENTER,
            name,
            nf,
            TXT_HI_C,
        );
        market_coin(&painter, egui::pos2(text_left + tw + gap + coin_r, pill.center().y), coin_r);

        // small hint at the bottom of the showcase
        painter.text(
            egui::pos2(sc.center().x, sc.bottom() - 26.0),
            Align2::CENTER_CENTER,
            "drag to rotate",
            inter_med(10.2),
            Color32::from_rgba_unmultiplied(207, 196, 218, 130),
        );
    }

    // ----------------------------------------------------------- settings -----

    /// New settings page: clean header on the left and a single glass panel.
    fn clean_settings(&mut self, ui: &mut egui::Ui, main: Rect) {
        let painter = ui.painter().with_clip_rect(main);
        let enter = cx_ease(self.page_enter.clamp(0.0, 1.0));
        let slide = (1.0 - enter) * 12.0;
        painter.text(egui::pos2(main.left() + 4.0, main.top() + 30.0 + slide), Align2::LEFT_CENTER, "Settings", inter_bold(32.0), TXT_HI_C);
        painter.text(egui::pos2(main.left() + 5.0, main.top() + 60.0 + slide), Align2::LEFT_CENTER, "Tune the launcher the way you like it.", inter_med(12.5), TXT_MID_C);
        let panel = Rect::from_min_max(
            egui::pos2(main.left(), main.top() + 84.0),
            egui::pos2(main.right(), main.bottom()),
        );
        rounded_gradient(&painter, panel, 22.0, Color32::from_rgb(CARD_TOP.0, CARD_TOP.1, CARD_TOP.2), Color32::from_rgb(CARD_BOT.0, CARD_BOT.1, CARD_BOT.2), false);
        painter.rect_stroke(panel, Rounding::same(22.0), Stroke::new(1.0, card_edge()));
        let inner = panel.shrink2(Vec2::new(20.0, 16.0));
        ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
            ui.set_clip_rect(inner);
            ui.set_width(inner.width());
            self.glossy_settings(ui);
        });
    }

    // ------------------------------------------------------ instance picker ---

    /// Full-screen modal that replaces the old instance list.
    fn clean_picker(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let ctx = ui.ctx().clone();
        let painter = ui.painter().with_clip_rect(rect);
        let open = ctx.animate_bool_with_time(egui::Id::new("clean-picker-open"), self.instance_picker, 0.18);
        painter.rect_filled(rect, Rounding::ZERO, Color32::from_rgba_unmultiplied(6, 4, 12, (170.0 * open) as u8));

        // click on the dim area closes the modal
        let dim = ui.interact(rect, egui::Id::new("clean-picker-dim"), Sense::click());
        if dim.clicked() || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.instance_picker = false;
        }

        let insts = self.instances.clone();
        let selected = self.selected;
        let pw = (rect.width() * 0.52).clamp(420.0, 620.0).min(rect.width() - 80.0);
        let ph = (rect.height() * 0.70).clamp(360.0, 560.0).min(rect.height() - 80.0);
        let panel = Rect::from_center_size(rect.center(), Vec2::new(pw, ph)).translate(Vec2::new(0.0, (1.0 - open) * 16.0));
        radial_glow(&painter, panel.center() + Vec2::new(0.0, 20.0), pw * 0.72, Color32::from_rgb(4, 2, 8), (150.0 * open) as u8);
        rounded_gradient(&painter, panel, 24.0, Color32::from_rgb(36, 24, 50), Color32::from_rgb(20, 13, 32), false);
        rounded_gradient(
            &painter,
            Rect::from_min_size(panel.min + Vec2::new(12.0, 2.0), Vec2::new(panel.width() - 24.0, 60.0)),
            18.0,
            Color32::from_rgba_unmultiplied(255, 224, 238, 16),
            Color32::from_rgba_unmultiplied(255, 224, 238, 0),
            false,
        );
        painter.rect_stroke(panel, Rounding::same(24.0), Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 214, 228, 60)));

        // header
        painter.text(egui::pos2(panel.left() + 24.0, panel.top() + 32.0), Align2::LEFT_CENTER, "Instances", inter_bold(20.0), TXT_HI_C);
        painter.text(egui::pos2(panel.left() + 24.0, panel.top() + 54.0), Align2::LEFT_CENTER, format!("{} available  ·  pick one to play", insts.len()), inter_med(11.2), TXT_LOW_C);
        let xr = Rect::from_center_size(egui::pos2(panel.right() - 30.0, panel.top() + 32.0), Vec2::splat(30.0));
        let xhit = ui.interact(xr, egui::Id::new("clean-picker-x"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        let xhv = ctx.animate_bool_with_time(egui::Id::new("clean-picker-xh"), xhit.hovered(), 0.14);
        painter.rect_filled(xr, Rounding::same(10.0), Color32::from_rgba_unmultiplied(255, 255, 255, (16.0 + 22.0 * xhv) as u8));
        let xc = color_mix_local(TXT_MID_C, Color32::WHITE, xhv);
        painter.line_segment([xr.center() + Vec2::new(-5.0, -5.0), xr.center() + Vec2::new(5.0, 5.0)], Stroke::new(1.8, xc));
        painter.line_segment([xr.center() + Vec2::new(5.0, -5.0), xr.center() + Vec2::new(-5.0, 5.0)], Stroke::new(1.8, xc));
        if xhit.clicked() {
            self.instance_picker = false;
        }

        // footer buttons
        let fh = 40.0f32;
        let fy = panel.bottom() - 18.0 - fh;
        let add_r = Rect::from_min_size(egui::pos2(panel.left() + 20.0, fy), Vec2::new(170.0, fh));
        let done_r = Rect::from_min_size(egui::pos2(panel.right() - 20.0 - 120.0, fy), Vec2::new(120.0, fh));
        let mut pick: Option<usize> = None;
        let mut create = false;

        // list area
        let list = Rect::from_min_max(egui::pos2(panel.left() + 16.0, panel.top() + 78.0), egui::pos2(panel.right() - 16.0, fy - 14.0));
        painter.rect_filled(list, Rounding::same(14.0), Color32::from_rgba_unmultiplied(10, 7, 18, 120));
        ui.scope_builder(egui::UiBuilder::new().max_rect(list), |ui| {
            ui.set_clip_rect(list);
            egui::ScrollArea::vertical().id_salt("clean-picker-scroll").auto_shrink([false, false]).show(ui, |ui| {
                ui.set_width(list.width());
                ui.add_space(8.0);
                for (i, inst) in insts.iter().enumerate() {
                    let row = ui.allocate_exact_size(Vec2::new(list.width() - 16.0, 60.0), Sense::click());
                    let r = row.0.translate(Vec2::new(8.0, 0.0));
                    let hit = row.1.on_hover_cursor(egui::CursorIcon::PointingHand);
                    let hv = ctx.animate_bool_with_time(egui::Id::new(("clean-pk-h", i)), hit.hovered(), 0.14);
                    let is_sel = i == selected;
                    let p = ui.painter().with_clip_rect(list);
                    if is_sel {
                        rounded_gradient(&p, r.shrink2(Vec2::new(0.0, 3.0)), 14.0, Color32::from_rgba_unmultiplied(255, 112, 158, 46), Color32::from_rgba_unmultiplied(232, 52, 118, 26), false);
                        p.rect_stroke(r.shrink2(Vec2::new(0.0, 3.0)), Rounding::same(14.0), Stroke::new(1.2, Color32::from_rgba_unmultiplied(255, 150, 190, 140)));
                    } else {
                        p.rect_filled(r.shrink2(Vec2::new(0.0, 3.0)), Rounding::same(14.0), Color32::from_rgba_unmultiplied(255, 255, 255, (8.0 + 14.0 * hv) as u8));
                    }
                    let ic = Rect::from_min_size(egui::pos2(r.left() + 12.0, r.center().y - 21.0), Vec2::splat(42.0));
                    rounded_gradient(&p, ic, 12.0, Color32::from_rgb(255, 130, 172), ROSE_B, false);
                    let vshort = inst.mc_version.split('.').take(2).collect::<Vec<_>>().join(".");
                    p.text(ic.center(), Align2::CENTER_CENTER, cx_truncate(&p, &vshort, &inter_bold(13.0), 34.0), inter_bold(13.0), Color32::WHITE);
                    p.text(egui::pos2(ic.right() + 12.0, r.center().y - 9.0), Align2::LEFT_CENTER, cx_truncate(&p, &inst.name, &inter_semi(14.5), r.width() - 190.0), inter_semi(14.5), TXT_HI_C);
                    let sub = format!("Minecraft {}  ·  {}", inst.mc_version, loader_label(inst));
                    p.text(egui::pos2(ic.right() + 12.0, r.center().y + 10.0), Align2::LEFT_CENTER, sub, inter_med(11.0), TXT_LOW_C);
                    if is_sel {
                        let chip = Rect::from_center_size(egui::pos2(r.right() - 58.0, r.center().y), Vec2::new(84.0, 24.0));
                        rounded_gradient(&p, chip, 12.0, ROSE_A, ROSE_B, false);
                        p.text(chip.center(), Align2::CENTER_CENTER, "Selected", inter_semi(10.2), Color32::WHITE);
                    } else if hv > 0.05 {
                        let chip = Rect::from_center_size(egui::pos2(r.right() - 46.0, r.center().y), Vec2::new(60.0, 24.0));
                        p.rect_stroke(chip, Rounding::same(12.0), Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 214, 228, (90.0 * hv) as u8)));
                        p.text(chip.center(), Align2::CENTER_CENTER, "Select", inter_semi(10.2), cx_mix(TXT_MID_C, Color32::WHITE, hv));
                    }
                    if hit.clicked() {
                        pick = Some(i);
                    }
                    ui.add_space(6.0);
                }
                ui.add_space(6.0);
            });
        });

        // add instance button (outline)
        let ah = ui.interact(add_r, egui::Id::new("clean-picker-add"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        let ahv = ctx.animate_bool_with_time(egui::Id::new("clean-picker-addh"), ah.hovered(), 0.14);
        painter.rect_filled(add_r, Rounding::same(12.0), cx_mix(Color32::from_rgb(44, 30, 60), Color32::from_rgb(66, 44, 88), ahv));
        painter.rect_stroke(add_r, Rounding::same(12.0), Stroke::new(1.0, cx_mix(Color32::from_rgba_unmultiplied(255, 214, 228, 40), Color32::from_rgba_unmultiplied(255, 220, 232, 100), ahv)));
        painter.text(add_r.center(), Align2::CENTER_CENTER, "+  New instance", inter_semi(12.2), cx_mix(TXT_MID_C, Color32::WHITE, ahv));
        if ah.clicked() {
            create = true;
        }
        // done button (gradient)
        let dh = ui.interact(done_r, egui::Id::new("clean-picker-done"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        let dhv = ctx.animate_bool_with_time(egui::Id::new("clean-picker-doneh"), dh.hovered(), 0.14);
        radial_glow(&painter, done_r.center(), 70.0, ROSE_A, 34);
        rounded_gradient(&painter, done_r, 12.0, cx_mix(ROSE_A, Color32::from_rgb(255, 158, 190), dhv), cx_mix(ROSE_B, Color32::from_rgb(242, 72, 140), dhv), false);
        painter.text(done_r.center(), Align2::CENTER_CENTER, "Done", inter_semi(12.6), Color32::WHITE);
        if dh.clicked() {
            self.instance_picker = false;
        }

        if let Some(i) = pick {
            self.instance_picker = false;
            self.select_instance(i);
        }
        if create {
            self.instance_picker = false;
            let version = self.current().mc_version.clone();
            let created = instance::create_instance("New instance", &version, "fabric");
            self.instances = instance::list_instances();
            if let Some(i) = self.instances.iter().position(|it| it.name == created.name) {
                self.select_instance(i);
            }
            self.open_config(self.selected);
            self.toast(Level::Info, "Pick a name and version, then Save");
        }
    }
}

fn color_mix_local(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    Color32::from_rgb(
        (a.r() as f32 + (b.r() as f32 - a.r() as f32) * t) as u8,
        (a.g() as f32 + (b.g() as f32 - a.g() as f32) * t) as u8,
        (a.b() as f32 + (b.b() as f32 - a.b() as f32) * t) as u8,
    )
}
