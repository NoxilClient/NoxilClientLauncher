use std::env;
use std::fs::File;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock};

pub const UPDATE_REPO: &str = "NoxilClient/NoxilClientLauncher";

#[derive(Clone, Debug)]
pub struct UpdateInfo {
    pub version: String,
    pub setup_url: String,
}

pub fn latest_release() -> Option<UpdateInfo> {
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
    let version = json.get("tag_name")?.as_str()?.trim_start_matches('v').to_string();
    let assets = json.get("assets")?.as_array()?;
    let setup_url = assets
        .iter()
        .filter_map(|a| {
            let name = a.get("name")?.as_str()?;
            if name.eq_ignore_ascii_case("Noxil-Client-Setup.exe") {
                a.get("browser_download_url")?.as_str().map(|s| s.to_string())
            } else {
                None
            }
        })
        .next()?;
    Some(UpdateInfo { version, setup_url })
}

static UPDATE_RESULT: OnceLock<Mutex<Option<UpdateInfo>>> = OnceLock::new();

pub fn start_check() {
    let cell = UPDATE_RESULT.get_or_init(|| Mutex::new(None));
    let _ = cell;
    std::thread::spawn(|| {
        if let Some(info) = latest_release() {
            if let Some(cell) = UPDATE_RESULT.get() {
                if let Ok(mut g) = cell.lock() {
                    *g = Some(info);
                }
            }
        }
    });
}

pub fn take_result() -> Option<UpdateInfo> {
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

/// Download the installer to a temp path, reporting progress 0..1 into `progress`.
/// Then launch it. Returns the path to the downloaded installer on success.
pub fn download_and_run_setup(
    url: &str,
    progress: Arc<Mutex<f32>>,
) -> Result<PathBuf, String> {
    let agent = ureq::AgentBuilder::new()
        .timeout(std::time::Duration::from_secs(300))
        .user_agent("noxil-launcher")
        .build();
    let resp = agent.get(url).call().map_err(|e| format!("http: {}", e))?;
    let total = resp
        .header("Content-Length")
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(0);
    let mut reader = resp.into_reader();
    let dest = std::env::temp_dir().join("Noxil-Client-Setup.exe");
    let mut file = File::create(&dest).map_err(|e| format!("create file: {}", e))?;
    let mut buffer = [0u8; 64 * 1024];
    let mut done = 0u64;
    loop {
        let read = reader.read(&mut buffer).map_err(|e| format!("read: {}", e))?;
        if read == 0 {
            break;
        }
        file.write_all(&buffer[..read]).map_err(|e| format!("write: {}", e))?;
        done += read as u64;
        if total > 0 {
            if let Ok(mut g) = progress.lock() {
                *g = (done as f32 / total as f32).clamp(0.0, 1.0);
            }
        }
    }
    file.flush().map_err(|e| format!("flush: {}", e))?;
    if let Ok(mut g) = progress.lock() {
        *g = 1.0;
    }
    // Launch the installer.
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new(&dest).spawn().map_err(|e| format!("spawn: {}", e))?;
    }
    #[cfg(not(target_os = "windows"))]
    {
        // On non-Windows, just open the file location; installer is Windows-only.
        let _ = std::process::Command::new("xdg-open").arg(&dest).spawn();
    }
    Ok(dest)
}