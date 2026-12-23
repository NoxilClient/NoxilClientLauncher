//! Clean launcher shell, written from scratch.
//!
//! Layout researched from what Minecraft players like in modern launchers
//! (Lunar 2025, Modrinth App, Essential): a slim floating icon rail on the
//! left, a dark plum canvas with slow luminous glows, a "Welcome back" header,
//! one clear launch card with the big Play button, instance / edition pickers
//! right next to it, and the character showcase on the right.

use super::*;

const RAIL_W: f32 = 74.0;
const BG_TOP: (f32, f32, f32) = (14.0, 14.0, 18.0);
const BG_BOT: (f32, f32, f32) = (6.0, 6.0, 8.0);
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
                (120.0, 90.0, 220.0),
                0.16,
            ),
            (
                br - w * (0.18 + 0.05 * (t * 0.19 + 1.0).sin()),
                tp + h * (0.40 + 0.06 * (t * 0.23).cos()),
                w * 0.46,
                (255.0, 190.0, 90.0),
                0.12,
            ),
            (
                l + w * (0.50 + 0.07 * (t * 0.16 + 2.0).cos()),
                bt - h * 0.06,
                w * 0.44,
                (255.0, 96.0, 150.0),
                0.10,
            ),
            (
                l + w * 0.62,
                tp + h * 0.20,
                w * 0.30,
                (96.0, 190.0, 255.0),
                0.08,
            ),
            (
                cx,
                bt + h * 0.04,
                w * 0.52,
                (2.0, 2.0, 4.0),
                0.60,
            ),
            (
                cx,
                tp - h * 0.06,
                w * 0.55,
                (6.0, 6.0, 10.0),
                0.50,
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

    /// Draws backdrop, title bar and the slim icon rail. Returns the main content rect.
    fn clean_frame(&mut self, ui: &mut egui::Ui, rect: Rect) -> Rect {
        let ctx = ui.ctx().clone();
        self.clean_backdrop(ui, rect);
        let painter = ui.painter().with_clip_rect(rect);

        // ---- title bar: logo + name on the left ----
        let top_h = 44.0f32;
        let logo = Rect::from_min_size(egui::pos2(rect.left() + 18.0, rect.top() + 11.0), Vec2::splat(24.0));
        rounded_gradient(&painter, logo, 7.0, Color32::from_rgb(255, 130, 170), ROSE_B, false);
        painter.text(logo.center() + Vec2::new(0.0, 0.5), Align2::CENTER_CENTER, "N", inter_bold(13.0), Color32::WHITE);
        painter.text(egui::pos2(logo.right() + 9.0, logo.center().y), Align2::LEFT_CENTER, "NOXIL Launcher", inter_bold(12.2), TXT_HI_C);

        // ---- slim icon rail, dark rounded strip like the reference ----
        let rail = Rect::from_min_max(
            egui::pos2(rect.left() + 16.0, rect.top() + top_h + 4.0),
            egui::pos2(rect.left() + 16.0 + 54.0, rect.bottom() - 18.0),
        );
        rounded_gradient(
            &painter,
            rail,
            20.0,
            Color32::from_rgba_unmultiplied(34, 34, 42, 232),
            Color32::from_rgba_unmultiplied(20, 20, 26, 232),
            false,
        );
        painter.rect_stroke(rail, Rounding::same(20.0), Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 22)));

        // nav: Home, Instances, Locker, Marketplace ; Settings + avatar go at the bottom
        enum NavAct { Page(Page), Picker }
        let navs: [(NavAct, usize, &str); 4] = [
            (NavAct::Page(Page::Home), 0, "Home"),
            (NavAct::Picker, 9, "Instances"),
            (NavAct::Page(Page::Looks), 1, "Locker"),
            (NavAct::Page(Page::Market), 3, "Marketplace"),
        ];
        let mut go_to: Option<Page> = None;
        let mut open_picker = false;
        for (i, (act, icon, label)) in navs.iter().enumerate() {
            let active = match act {
                NavAct::Page(p) => self.page == *p,
                NavAct::Picker => self.instance_picker,
            };
            let c = egui::pos2(rail.center().x, rail.top() + 34.0 + i as f32 * 48.0);
            let br = Rect::from_center_size(c, Vec2::splat(38.0));
            let hit = ui
                .interact(br, egui::Id::new(("clean-nav", i)), Sense::click())
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text(*label);
            let hov = ctx.animate_bool_with_time(egui::Id::new(("clean-nav-h", i)), hit.hovered(), 0.14);
            if active {
                radial_glow(&painter, c, 28.0, ROSE_A, 42);
                rounded_gradient(&painter, br, 12.0, ROSE_A, ROSE_B, false);
            } else if hov > 0.01 {
                painter.rect_filled(br, Rounding::same(12.0), Color32::from_rgba_unmultiplied(255, 255, 255, (16.0 * hov) as u8));
            }
            let col = if active { Color32::WHITE } else { cx_mix(Color32::from_rgb(196, 196, 210), Color32::WHITE, hov) };
            if *icon == 9 {
                // cube icon for instances
                let st = Stroke::new(1.7, col);
                let s6 = 6.0;
                let top = c + Vec2::new(0.0, -s6 * 0.95);
                let lft = c + Vec2::new(-s6 * 0.9, -s6 * 0.35);
                let rgt = c + Vec2::new(s6 * 0.9, -s6 * 0.35);
                let mid = c + Vec2::new(0.0, s6 * 0.2);
                let bl = c + Vec2::new(-s6 * 0.9, s6 * 0.55);
                let brp = c + Vec2::new(s6 * 0.9, s6 * 0.55);
                let bot = c + Vec2::new(0.0, s6 * 1.05);
                painter.line_segment([top, lft], st);
                painter.line_segment([top, rgt], st);
                painter.line_segment([lft, mid], st);
                painter.line_segment([rgt, mid], st);
                painter.line_segment([mid, bot], st);
                painter.line_segment([lft, bl], st);
                painter.line_segment([rgt, brp], st);
                painter.line_segment([bl, bot], st);
                painter.line_segment([brp, bot], st);
            } else if *icon == 3 {
                let st = Stroke::new(1.7, col);
                let s6 = 6.0;
                painter.line_segment([c + Vec2::new(-s6, s6 * 0.9), c + Vec2::new(-s6, -s6 * 0.2)], st);
                painter.line_segment([c + Vec2::new(-s6, -s6 * 0.2), c + Vec2::new(-s6 * 0.2, -s6)], st);
                painter.line_segment([c + Vec2::new(-s6 * 0.2, -s6), c + Vec2::new(s6, -s6 * 0.2)], st);
                painter.line_segment([c + Vec2::new(s6, -s6 * 0.2), c + Vec2::new(s6 * 0.2, s6)], st);
                painter.line_segment([c + Vec2::new(s6 * 0.2, s6), c + Vec2::new(-s6, s6 * 0.9)], st);
                painter.circle_filled(c + Vec2::new(-s6 * 0.35, -s6 * 0.35), 1.2, col);
            } else {
                cookie_nav_icon(&painter, *icon, c, col, 6.4);
            }
            if hit.clicked() {
                match act {
                    NavAct::Page(p) => {
                        if self.page != *p {
                            go_to = Some(*p);
                        }
                    }
                    NavAct::Picker => open_picker = true,
                }
            }
        }
        // settings near the bottom
        {
            let c = egui::pos2(rail.center().x, rail.bottom() - 92.0);
            let br = Rect::from_center_size(c, Vec2::splat(38.0));
            let active = self.page == Page::Settings;
            let hit = ui
                .interact(br, egui::Id::new("clean-nav-settings"), Sense::click())
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text("Settings");
            let hov = ctx.animate_bool_with_time(egui::Id::new("clean-nav-settings-h"), hit.hovered(), 0.14);
            if active {
                radial_glow(&painter, c, 28.0, ROSE_A, 42);
                rounded_gradient(&painter, br, 12.0, ROSE_A, ROSE_B, false);
            } else if hov > 0.01 {
                painter.rect_filled(br, Rounding::same(12.0), Color32::from_rgba_unmultiplied(255, 255, 255, (16.0 * hov) as u8));
            }
            let col = if active { Color32::WHITE } else { cx_mix(Color32::from_rgb(196, 196, 210), Color32::WHITE, hov) };
            cookie_nav_icon(&painter, 2, c, col, 6.4);
            if hit.clicked() && !active {
                go_to = Some(Page::Settings);
            }
        }
        // avatar at the bottom of the rail
        let av_c = egui::pos2(rail.center().x, rail.bottom() - 34.0);
        let av = Rect::from_center_size(av_c, Vec2::splat(34.0));
        let initial = self.clean_name().chars().next().unwrap_or('P').to_uppercase().next().unwrap_or('P');
        rounded_gradient(&painter, av, 17.0, Color32::from_rgb(96, 74, 150), Color32::from_rgb(50, 36, 86), false);
        painter.circle_stroke(av_c, 17.0, Stroke::new(1.4, Color32::from_rgba_unmultiplied(255, 220, 232, 70)));
        painter.text(av_c, Align2::CENTER_CENTER, initial.to_string(), inter_bold(14.0), Color32::WHITE);
        painter.circle_filled(av_c + Vec2::new(11.0, 11.0), 5.5, Color32::from_rgb(16, 16, 20));
        painter.circle_filled(av_c + Vec2::new(11.0, 11.0), 3.8, Color32::from_rgb(84, 226, 140));

        // ---- instance pill in the title bar, clear of the window controls ----
        let inst = self.current();
        let inst_label = if self.edition == 1 {
            "Bedrock".to_string()
        } else {
            format!("{}  ·  {}", inst.name, loader_label(&inst))
        };
        let pf = inter_semi(11.4);
        let lw = cx_text_width(&painter, &inst_label, &pf);
        let pw = (lw + 64.0).clamp(120.0, 260.0);
        let pill = Rect::from_min_size(
            egui::pos2(rect.right() - 116.0 - pw, rect.top() + 10.0),
            Vec2::new(pw, 28.0),
        );
        let ph = ui
            .interact(pill, egui::Id::new("clean-instance-pill"), Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text("Switch instance");
        let phv = ctx.animate_bool_with_time(egui::Id::new("clean-instance-h"), ph.hovered(), 0.14);
        rounded_gradient(
            &painter,
            pill,
            14.0,
            cx_mix(Color32::from_rgba_unmultiplied(40, 40, 50, 220), Color32::from_rgba_unmultiplied(60, 56, 74, 236), phv),
            cx_mix(Color32::from_rgba_unmultiplied(24, 24, 31, 220), Color32::from_rgba_unmultiplied(38, 36, 48, 236), phv),
            false,
        );
        painter.rect_stroke(
            pill,
            Rounding::same(14.0),
            Stroke::new(1.0, cx_mix(Color32::from_rgba_unmultiplied(255, 255, 255, 28), Color32::from_rgba_unmultiplied(255, 255, 255, 80), phv)),
        );
        let ic = egui::pos2(pill.left() + 17.0, pill.center().y);
        let icc = cx_mix(TXT_MID_C, Color32::WHITE, phv);
        painter.rect_stroke(Rect::from_center_size(ic, Vec2::splat(10.0)), Rounding::same(3.0), Stroke::new(1.6, icc));
        painter.line_segment([ic + Vec2::new(-5.0, -1.8), ic + Vec2::new(0.0, -5.0)], Stroke::new(1.3, icc));
        painter.line_segment([ic + Vec2::new(0.0, -5.0), ic + Vec2::new(5.0, -1.8)], Stroke::new(1.3, icc));
        painter.text(
            egui::pos2(pill.left() + 29.0, pill.center().y),
            Align2::LEFT_CENTER,
            cx_truncate(&painter, &inst_label, &pf, pill.width() - 50.0),
            pf,
            cx_mix(TXT_HI_C, Color32::WHITE, phv),
        );
        let cvx = pill.right() - 14.0;
        painter.line_segment([egui::pos2(cvx - 3.2, pill.center().y - 1.8), egui::pos2(cvx, pill.center().y + 1.8)], Stroke::new(1.6, icc));
        painter.line_segment([egui::pos2(cvx, pill.center().y + 1.8), egui::pos2(cvx + 3.2, pill.center().y - 1.8)], Stroke::new(1.6, icc));
        if ph.clicked() {
            self.instance_picker = true;
        }

        if let Some(page) = go_to {
            self.go(page);
        }
        if open_picker {
            self.instance_picker = true;
        }

        // main content area (right of the rail, under the title bar)
        Rect::from_min_max(
            egui::pos2(rail.right() + 18.0, rect.top() + top_h + 4.0),
            egui::pos2(rect.right() - 20.0, rect.bottom() - 18.0),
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

    /// Home in the style of the reference: hero art with a glowing golden cube,
    /// a floating "Recent News" panel on the left and the launch card on the right.
    fn clean_home(&mut self, ui: &mut egui::Ui, main: Rect) {
        let ctx = ui.ctx().clone();
        let painter = ui.painter().with_clip_rect(main);
        let enter = cx_ease(self.page_enter.clamp(0.0, 1.0));
        let slide = (1.0 - enter) * 12.0;
        let name = self.clean_name();
        let running = self.game_alive();
        let launching = self.launching.load(std::sync::atomic::Ordering::Relaxed);
        let ready = self.time > 0.6;

        // ---------- hero panel ----------
        let hero = main.translate(Vec2::new(0.0, slide));
        rounded_gradient(&painter, hero, 22.0, Color32::from_rgb(24, 26, 31), Color32::from_rgb(11, 12, 15), false);
        painter.rect_stroke(hero, Rounding::same(22.0), Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 22)));

        // quilt of soft coloured tiles on the left, slowly drifting
        {
            let clip = painter.with_clip_rect(hero.shrink(2.0));
            let pal: [(u8, u8, u8); 5] = [(150, 214, 120), (96, 140, 240), (255, 208, 96), (72, 190, 200), (120, 90, 220)];
            for i in 0..34usize {
                let fi = i as f32;
                let gx = ((fi * 0.618 + 0.11) % 1.0) * 0.56;
                let gy = ((fi * 0.371 + 0.07) % 1.0) * 0.86;
                let px = hero.left() + hero.width() * (gx - 0.06) + 14.0 * (self.time * 0.22 + fi * 1.3).sin();
                let py = hero.top() + hero.height() * (gy - 0.04) + 10.0 * (self.time * 0.18 + fi * 0.9).cos();
                let sz = 34.0 + 34.0 * ((fi * 0.47 + 0.3) % 1.0);
                let ang = 0.35 + 0.25 * ((fi * 0.23) % 1.0) + 0.05 * (self.time * 0.15 + fi).sin();
                let (r, g, b) = pal[i % pal.len()];
                let fade = (1.0 - gx / 0.56).clamp(0.0, 1.0) * (1.0 - gy / 0.86).clamp(0.0, 1.0);
                let a = (110.0 * (0.25 + 0.75 * fade)) as u8;
                let (ca, sa) = (ang.cos(), ang.sin());
                let h2 = sz * 0.5;
                let pts: Vec<egui::Pos2> = [(-h2, -h2), (h2, -h2), (h2, h2), (-h2, h2)]
                    .iter()
                    .map(|(x, y)| egui::pos2(px + x * ca - y * sa, py + x * sa + y * ca))
                    .collect();
                clip.add(egui::Shape::convex_polygon(pts, Color32::from_rgba_unmultiplied(r, g, b, a), Stroke::NONE));
            }

            // glowing golden cube floating in the middle
            let bob = 8.0 * (self.time * 0.9).sin();
            let c = egui::pos2(hero.left() + hero.width() * 0.62, hero.top() + hero.height() * 0.40 + bob);
            radial_glow(&clip, c, 190.0, Color32::from_rgb(255, 196, 86), 42);
            let rot = 0.42 + 0.06 * (self.time * 0.4).sin();
            for (k, (half, col)) in [(46.0f32, Color32::from_rgb(248, 198, 74)), (40.0, Color32::from_rgb(255, 232, 150)), (30.0, Color32::from_rgb(255, 250, 214))].iter().enumerate() {
                let _ = k;
                let (ca, sa) = (rot.cos(), rot.sin());
                let pts: Vec<egui::Pos2> = [(-*half, -*half), (*half, -*half), (*half, *half), (-*half, *half)]
                    .iter()
                    .map(|(x, y)| egui::pos2(c.x + x * ca - y * sa, c.y + x * sa + y * ca))
                    .collect();
                clip.add(egui::Shape::convex_polygon(pts, *col, Stroke::NONE));
            }
            // tiny floating dust
            for i in 0..10usize {
                let fi = i as f32;
                let dx = hero.left() + hero.width() * ((fi * 0.271 + 0.13) % 1.0) + 8.0 * (self.time * 0.5 + fi).sin();
                let dy = hero.top() + hero.height() * ((fi * 0.317 + 0.21) % 1.0) + 6.0 * (self.time * 0.4 + fi * 1.7).cos();
                clip.circle_filled(egui::pos2(dx, dy), 1.4, Color32::from_rgba_unmultiplied(255, 255, 255, 60));
            }
        }

        // small welcome tag on the hero
        painter.text(
            egui::pos2(hero.left() + 22.0, hero.top() + 24.0),
            Align2::LEFT_CENTER,
            format!("Welcome back, {}", name),
            inter_semi(12.0),
            Color32::from_rgba_unmultiplied(255, 255, 255, 130),
        );

        // ---------- Recent News panel (floating bottom-left) ----------
        let bottom_y = main.bottom() - (-slide) + slide - 4.0;
        let panel_h = 172.0f32;
        let py = bottom_y - panel_h;
        let news_w = (main.width() * 0.615).max(340.0);
        let news = Rect::from_min_size(egui::pos2(main.left(), py), Vec2::new(news_w, panel_h));
        radial_glow(&painter, news.center() + Vec2::new(0.0, 10.0), news.width() * 0.55, Color32::from_rgb(2, 2, 4), 120);
        rounded_gradient(&painter, news, 20.0, Color32::from_rgba_unmultiplied(38, 38, 48, 238), Color32::from_rgba_unmultiplied(22, 22, 29, 238), false);
        painter.rect_stroke(news, Rounding::same(20.0), Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 30)));
        painter.text(egui::pos2(news.left() + 18.0, news.top() + 22.0), Align2::LEFT_CENTER, "Recent News", inter_bold(14.5), TXT_HI_C);

        let cards = [
            ("Noxil 26.3 Update", "New purple wings and cleaner pets are live in game.", (120, 86, 220), (58, 34, 128)),
            ("Marketplace Drop", "Fresh cosmetics arrived. Check the shop in the rail.", (72, 150, 120), (28, 70, 62)),
            ("Launcher Refresh", "New clean look, faster navigation and a new picker.", (170, 74, 110), (74, 28, 52)),
        ];
        let cw = (news.width() - 36.0 - 24.0) / 3.0;
        let ch = 108.0f32;
        for (i, (title, body, c1, c2)) in cards.iter().enumerate() {
            let r0 = Rect::from_min_size(
                egui::pos2(news.left() + 18.0 + i as f32 * (cw + 12.0), news.top() + 48.0),
                Vec2::new(cw, ch),
            );
            let hit = ui
                .interact(r0, egui::Id::new(("clean-news", i)), Sense::click())
                .on_hover_cursor(egui::CursorIcon::PointingHand);
            let hv = ctx.animate_bool_with_time(egui::Id::new(("clean-news-h", i)), hit.hovered(), 0.16);
            let r = r0.translate(Vec2::new(0.0, -3.0 * hv));
            if hv > 0.01 {
                radial_glow(&painter, r.center() + Vec2::new(0.0, 6.0), r.width() * 0.62, Color32::from_rgb(255, 120, 170), (26.0 * hv) as u8);
            }
            rounded_gradient(&painter, r, 12.0, Color32::from_rgb(c1.0.min(255) as u8, c1.1.min(255) as u8, c1.2.min(255) as u8), Color32::from_rgb(c2.0.min(255) as u8, c2.1.min(255) as u8, c2.2.min(255) as u8), false);
            rounded_gradient(&painter, Rect::from_min_size(r.min + Vec2::new(3.0, 2.0), Vec2::new(r.width() - 6.0, 30.0)), 9.0, Color32::from_rgba_unmultiplied(255, 255, 255, 26), Color32::from_rgba_unmultiplied(255, 255, 255, 0), false);
            painter.rect_stroke(r, Rounding::same(12.0), Stroke::new(1.0, cx_mix(Color32::from_rgba_unmultiplied(255, 255, 255, 30), Color32::from_rgba_unmultiplied(255, 220, 236, 120), hv)));
            // soft circle art inside the card
            radial_glow(&painter.with_clip_rect(r), egui::pos2(r.right() - 20.0, r.top() + 16.0), 34.0, Color32::from_rgb(255, 255, 255), 50);
            painter.text(egui::pos2(r.left() + 10.0, r.top() + 42.0), Align2::LEFT_CENTER, cx_truncate(&painter, title, &inter_bold(10.4), r.width() - 20.0), inter_bold(10.4), Color32::WHITE);
            painter.text(egui::pos2(r.left() + 10.0, r.top() + 58.0), Align2::LEFT_CENTER, cx_truncate(&painter, body, &inter_med(8.6), r.width() - 20.0), inter_med(8.6), Color32::from_rgba_unmultiplied(255, 255, 255, 190));
            painter.text(egui::pos2(r.left() + 10.0, r.top() + 72.0), Align2::LEFT_CENTER, cx_truncate(&painter, "Open in game", &inter_med(8.6), r.width() - 20.0), inter_med(8.6), Color32::from_rgba_unmultiplied(255, 255, 255, 190));
            if hit.clicked() {
                if i == 1 {
                    self.go(Page::Market);
                } else if i == 0 {
                    self.go(Page::Looks);
                }
            }
        }

        // ---------- launch card (floating bottom-right) ----------
        let card = Rect::from_min_max(
            egui::pos2(news.right() + 14.0, py),
            egui::pos2(main.right(), py + panel_h),
        );
        radial_glow(&painter, card.center() + Vec2::new(0.0, 10.0), card.width() * 0.55, Color32::from_rgb(2, 2, 4), 120);
        rounded_gradient(&painter, card, 20.0, Color32::from_rgba_unmultiplied(40, 40, 50, 240), Color32::from_rgba_unmultiplied(23, 23, 30, 240), false);
        painter.rect_stroke(card, Rounding::same(20.0), Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 30)));
        painter.text(egui::pos2(card.left() + 18.0, card.top() + 26.0), Align2::LEFT_CENTER, "NOXIL Client", inter_bold(16.5), TXT_HI_C);
        let chev = egui::pos2(card.right() - 22.0, card.top() + 26.0);
        painter.line_segment([chev + Vec2::new(-3.0, -5.0), chev + Vec2::new(2.5, 0.0)], Stroke::new(1.7, TXT_MID_C));
        painter.line_segment([chev + Vec2::new(2.5, 0.0), chev + Vec2::new(-3.0, 5.0)], Stroke::new(1.7, TXT_MID_C));
        let (status, dot) = if running {
            ("Game running".to_string(), Color32::from_rgb(255, 196, 92))
        } else if launching {
            ("Launching…".to_string(), Color32::from_rgb(160, 140, 255))
        } else {
            (format!("Ready  ·  {}", name), Color32::from_rgb(84, 226, 140))
        };
        radial_glow(&painter, egui::pos2(card.left() + 22.0, card.top() + 50.0), 10.0, dot, 90);
        painter.circle_filled(egui::pos2(card.left() + 22.0, card.top() + 50.0), 3.8, dot);
        painter.text(egui::pos2(card.left() + 32.0, card.top() + 50.0), Align2::LEFT_CENTER, cx_truncate(&painter, &status, &inter_med(11.0), card.width() - 52.0), inter_med(11.0), TXT_MID_C);

        // edition toggle (small) right under the status line
        let tg = Rect::from_min_size(egui::pos2(card.left() + 18.0, card.top() + 68.0), Vec2::new(112.0, 28.0));
        painter.rect_filled(tg, Rounding::same(14.0), Color32::from_rgba_unmultiplied(12, 12, 16, 200));
        painter.rect_stroke(tg, Rounding::same(14.0), Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 24)));
        let half = 52.0f32;
        let j_hit = ui.interact(Rect::from_min_size(egui::pos2(tg.left() + 4.0, tg.top() + 4.0), Vec2::new(half, 20.0)), egui::Id::new("clean-ed-java"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        let b_hit = ui.interact(Rect::from_min_size(egui::pos2(tg.left() + 6.0 + half, tg.top() + 4.0), Vec2::new(half, 20.0)), egui::Id::new("clean-ed-bedrock"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        let sel_k = ctx.animate_value_with_time(egui::Id::new("clean-ed-k"), self.edition as f32, 0.20);
        let seg = Rect::from_center_size(egui::pos2(tg.center().x - 28.0 + sel_k * 56.0, tg.center().y), Vec2::new(52.0, 20.0));
        rounded_gradient(&painter, seg, 10.0, Color32::from_rgb(110, 100, 140), Color32::from_rgb(72, 64, 100), false);
        let dim_c = Color32::from_rgb(160, 158, 176);
        painter.text(egui::pos2(tg.center().x - 28.0, tg.center().y), Align2::CENTER_CENTER, "Java", inter_semi(9.8), cx_mix(dim_c, Color32::WHITE, 1.0 - sel_k));
        painter.text(egui::pos2(tg.center().x + 28.0, tg.center().y), Align2::CENTER_CENTER, "Bedrock", inter_semi(9.8), cx_mix(dim_c, Color32::WHITE, sel_k));
        if j_hit.clicked() && self.edition != 0 {
            self.edition = 0;
            self.version_menu = false;
        }
        if b_hit.clicked() && self.edition != 1 {
            self.edition = 1;
            self.version_menu = false;
        }

        // big Play button: soft light pill like the reference
        let pb = Rect::from_min_max(
            egui::pos2(card.left() + 16.0, card.bottom() - 16.0 - 48.0),
            egui::pos2(card.right() - 16.0, card.bottom() - 16.0),
        );
        let phit = ui.interact(pb, egui::Id::new("clean-play"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        let phov = ctx.animate_bool_with_time(egui::Id::new("clean-play-h"), phit.hovered(), 0.15);
        let pressed = phit.is_pointer_button_down_on();
        let pbr = pb.translate(Vec2::new(0.0, if pressed { 2.0 } else { -1.0 * phov }));
        radial_glow(&painter, pbr.center() + Vec2::new(0.0, 6.0), pbr.width() * 0.46, if running { Color32::from_rgb(226, 70, 70) } else { ROSE_A }, (42.0 + 24.0 * phov + 6.0 * (self.time * 2.2).sin()) as u8);
        let (t3, b3, ink) = if running {
            (cx_mix(Color32::from_rgb(226, 86, 86), Color32::from_rgb(240, 110, 110), phov), cx_mix(Color32::from_rgb(160, 40, 44), Color32::from_rgb(186, 56, 60), phov), Color32::WHITE)
        } else {
            (cx_mix(Color32::from_rgb(250, 250, 252), Color32::from_rgb(255, 230, 240), phov), cx_mix(Color32::from_rgb(214, 214, 224), Color32::from_rgb(244, 190, 210), phov), cx_mix(Color32::from_rgb(28, 24, 38), Color32::from_rgb(96, 20, 56), phov))
        };
        rounded_gradient(&painter, pbr, 14.0, t3, b3, false);
        rounded_gradient(&painter, Rect::from_min_size(pbr.min + Vec2::new(5.0, 2.0), Vec2::new(pbr.width() - 10.0, pbr.height() * 0.44)), 11.0, Color32::from_rgba_unmultiplied(255, 255, 255, 110), Color32::from_rgba_unmultiplied(255, 255, 255, 0), false);
        painter.rect_stroke(pbr, Rounding::same(14.0), Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, if running { 60 } else { 120 })));
        let label = if running { "Stop" } else if launching { "Launching…" } else { "Play" };
        let lf = inter_bold(16.0);
        painter.text(pbr.center() + Vec2::new(0.0, 1.0), Align2::CENTER_CENTER, label, lf, ink);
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
