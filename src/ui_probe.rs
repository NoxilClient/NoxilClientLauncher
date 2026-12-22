//! Development probe: NOXIL_UI_PROBE=<dir> makes the launcher script itself
//! (go to a page, open a sheet) and save a screenshot, so the layout can be
//! checked without a human at the screen. Inert unless the variable is set.

use super::{Page, App};
use std::path::PathBuf;

pub fn capture(app: &mut App, ctx: &egui::Context) {
    let Some(dir) = std::env::var_os("NOXIL_UI_PROBE") else {
        return;
    };
    let dir = PathBuf::from(dir);
    let done = dir.join("done");
    if done.exists() {
        return;
    }
    if app.time > 60.0 {
        let _ = std::fs::write(&done, "timeout");
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        return;
    }
    let step = std::fs::read_to_string(dir.join("step")).ok();
    let script: Vec<(&str, &str)> = vec![
        ("home", "home"),
        ("versions", "versions"),
        ("settings", "settings"),
        ("friends", "friends"),
        ("mods", "mods"),
        ("pick", "instances"),
        ("close", "close"),
        ("stats", "stats"),
        ("looks", "looks"),
        ("console", "console"),
        ("market", "market"),
        ("market_mine", "market_mine"),
        ("market_create", "market_create"),
        ("market_admin", "market_admin"),
        ("accounts", "accounts"),
    ];
    // NOXIL_UI_PROBE_ONLY=market_create,accounts captures just those steps.
    let only = std::env::var("NOXIL_UI_PROBE_ONLY").ok();
    let script: Vec<(&str, &str)> = script
        .into_iter()
        .filter(|(label, _)| match &only {
            Some(list) => list.split(',').any(|item| item.trim() == *label),
            None => true,
        })
        .collect();
    let script = if script.is_empty() { vec![("home", "home")] } else { script };
    let index = step
        .as_deref()
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(0);
    let (label, action) = script[index.min(script.len() - 1)];
    match action {
        "versions" => app.go(Page::Instances),
        "mods" => {
            if let Ok(tab) = std::env::var("NOXIL_MODS_TAB") {
                if let Ok(value) = tab.parse::<usize>() {
                    app.tab = value;
                }
            }
            app.go(Page::Mods);
        }
        "settings" => app.go(Page::Settings),
        "friends" => app.go(Page::Friends),
        "console" => app.go(Page::Console),
        "server" => app.go(Page::Server),
        "stats" => app.go(Page::Stats),
        "looks" => {
            if let Ok(tab) = std::env::var("NOXIL_LOOKS_TAB") {
                if let Ok(value) = tab.parse::<u8>() {
                    app.looks_tab = value.min(4);
                }
            }
            app.go(Page::Looks);
        }
        "market" => app.go(Page::Market),
        "market_mine" => {
            app.go(Page::Market);
            app.market.tab = 1;
        }
        "market_create" => {
            app.go(Page::Market);
            app.market.tab = 2;
        }
        "market_admin" => {
            app.go(Page::Market);
            app.market.tab = 3;
        }
        "instances" => app.instance_picker = true,
        "accounts" => app.accounts_open = true,
        "close" => { app.instance_picker = false; app.go(Page::Home); }
        _ => app.go(Page::Home),
    }
    // Let the page settle, then grab the framebuffer.
    if app.time < 6.0 + index as f32 * 3.0 {
        return;
    }
    let shot = dir.join(format!("{:02}-{}.png", index, label));
    let pending = std::fs::read_to_string(dir.join("pending")).unwrap_or_default();
    if pending != index.to_string() {
        // A fresh page: ask the backend for a screenshot of THIS frame.
        let _ = std::fs::write(dir.join("pending"), index.to_string());
        ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot);
        ctx.request_repaint();
        return;
    }
    // Read the answer to the previous request first.
    let got = ctx.input(|i| {
        i.raw.events.iter().find_map(|e| match e {
            egui::Event::Screenshot { image, .. } => Some(image.clone()),
            _ => None,
        })
    });
    if let Some(image) = got {
        let size = image.size;
        let bytes: Vec<u8> = image.pixels.iter().flat_map(|p| p.to_array()).collect();
        if let Some(rgba) = image::RgbaImage::from_raw(size[0] as u32, size[1] as u32, bytes) {
            let mut out = std::io::Cursor::new(Vec::new());
            if image::DynamicImage::ImageRgba8(rgba)
                .write_to(&mut out, image::ImageFormat::Png)
                .is_ok()
            {
                let _ = std::fs::write(&shot, out.into_inner());
            }
        }
        let _ = std::fs::write(dir.join("step"), (index + 1).to_string());
        if index + 1 >= script.len() {
            let _ = std::fs::write(&done, "ok");
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        return;
    }
    if !shot.exists() {
        ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot);
        ctx.request_repaint();
        return;
    }
    // Without a framebuffer answer after a few seconds, shell out to xwd.
    if app.time > 6.0 + index as f32 * 2.0 {
        let _ = std::process::Command::new("sh")
            .arg("-c")
            .arg(format!("xwd -root -display $DISPLAY | convert xwd:- {}", shot.display()))
            .status();
        let _ = std::fs::write(dir.join("step"), (index + 1).to_string());
        if index + 1 >= script.len() {
            let _ = std::fs::write(&done, "xwd");
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}
