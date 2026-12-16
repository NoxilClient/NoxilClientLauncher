use std::env;

pub const UPDATE_REPO: &str = "NoxilClient/NoxilClientLauncher";

pub fn latest_release_version() -> Option<String> {
    let repo = env::var("NOXIL_UPDATE_REPO").unwrap_or_else(|_| UPDATE_REPO.to_string());
    if repo.contains("yourname") {
        return None;
    }
    let url = format!("https://api.github.com/repos/{}/releases/latest", repo);
    let resp = ureq::get(&url)
        .set("User-Agent", "noxil-launcher")
        .set("Accept", "application/vnd.github+json")
        .call()
        .ok()?;
    let json: serde_json::Value = resp.into_json().ok()?;
    json.get("tag_name")?.as_str().map(|s| s.trim_start_matches('v').to_string())
}

use std::sync::{Mutex, OnceLock};

static UPDATE_RESULT: OnceLock<Mutex<Option<String>>> = OnceLock::new();

pub fn start_check() {
    let cell = UPDATE_RESULT.get_or_init(|| Mutex::new(None));
    let _ = cell;
    std::thread::spawn(|| {
        if let Some(v) = latest_release_version() {
            if let Some(cell) = UPDATE_RESULT.get() {
                if let Ok(mut g) = cell.lock() {
                    *g = Some(v);
                }
            }
        }
    });
}

pub fn take_result() -> Option<String> {
    let cell = UPDATE_RESULT.get()?;
    let mut g = cell.lock().ok()?;
    g.take()
}

pub fn is_newer(latest: &str, current: &str) -> bool {
    let parse = |s: &str| -> Vec<u32> {
        s.split('.').filter_map(|p| p.parse().ok()).collect()
    };
    let a = parse(latest);
    let b = parse(current);
    for i in 0..a.len().max(b.len()) {
        let x = a.get(i).copied().unwrap_or(0);
        let y = b.get(i).copied().unwrap_or(0);
        if x != y {
            return x > y;
        }
    }
    false
}
