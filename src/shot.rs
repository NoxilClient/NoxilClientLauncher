//! Screenshot hook for layout checks: NOXIL_SHOT=<file.png> saves one picture
//! of the window a few seconds after the start. Inert unless the variable is
//! set.

use std::sync::atomic::{AtomicBool, Ordering};

static ASKED: AtomicBool = AtomicBool::new(false);
static SAVED: AtomicBool = AtomicBool::new(false);

pub fn capture(time: f32, ctx: &egui::Context) {
    let Some(path) = std::env::var_os("NOXIL_SHOT") else {
        return;
    };
    if SAVED.load(Ordering::Relaxed) {
        return;
    }
    // Wall clock, not the launcher clock: the picture waits for the fonts and
    // the background to settle.
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    let start = START.get_or_init(std::time::Instant::now);
    if start.elapsed().as_secs_f32() < 6.0 {
        ctx.request_repaint_after(std::time::Duration::from_millis(100));
        return;
    }
    let got = ctx.input(|i| {
        i.raw.events.iter().find_map(|event| match event {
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
                let _ = std::fs::write(&path, out.into_inner());
                SAVED.store(true, Ordering::Relaxed);
            }
        }
        return;
    }
    if !ASKED.swap(true, Ordering::Relaxed) {
        ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot);
    }
    ctx.request_repaint_after(std::time::Duration::from_millis(100));
}
