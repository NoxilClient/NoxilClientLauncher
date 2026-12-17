use std::env;
use std::fs::File;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock};

pub const UPDATE_REPO: &str = "NoxilClient/NoxilClientLauncher";

/// Release asset for the current operating system.
pub fn asset_name() -> &'static str {
    #[cfg(target_os = "windows")]
    {
        "Noxil-Client-Setup.exe"
    }
    #[cfg(target_os = "macos")]
    {
        "Noxil-Client-macOS.zip"
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        "Noxil-Client-x86_64.AppImage"
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos", unix)))]
    {
        "Noxil-Client-Setup.exe"
    }
}

#[derive(Clone, Debug)]
pub struct UpdateInfo {
    pub version: String,
    pub asset_url: String,
    pub asset_name: String,
}

pub fn latest_release() -> Option<UpdateInfo> {
    let repo = env::var("NOXIL_UPDATE_REPO").unwrap_or_else(|_| UPDATE_REPO.to_string());
    if repo.contains("yourname") {
        return None;
    }
    // Use the public Atom feed instead of the GitHub REST API, so normal
    // update checks never hit the unauthenticated API rate limit.
    let feed_url = format!("https://github.com/{}/releases.atom", repo);
    let agent = ureq::AgentBuilder::new()
        .timeout(std::time::Duration::from_secs(15))
        .user_agent("noxil-launcher")
        .build();
    let resp = agent.get(&feed_url).call().ok()?;
    let body = resp.into_string().ok()?;
    let entry_start = body.find("<entry>")?;
    let entry = &body[entry_start..];
    let entry = &entry[..entry.find("</entry>").unwrap_or(entry.len())];
    let title_start = entry.find("<title>")? + "<title>".len();
    let title_end = entry[title_start..].find("</title>")? + title_start;
    let tag = entry[title_start..title_end].trim();
    if tag.is_empty() {
        return None;
    }
    let version = tag.trim_start_matches('v').to_string();
    let wanted = asset_name();
    let asset_url = format!(
        "https://github.com/{}/releases/download/{}/{}",
        repo, tag, wanted
    );
    Some(UpdateInfo {
        version,
        asset_url,
        asset_name: wanted.to_string(),
    })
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

fn download_to(url: &str, dest: &PathBuf, progress: Arc<Mutex<f32>>) -> Result<(), String> {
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
    let mut file = File::create(dest).map_err(|e| format!("create file: {}", e))?;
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
    Ok(())
}

/// Download the release asset for this OS, then install or start it.
/// Returns the path of the downloaded or installed file on success.
pub fn download_and_apply(
    url: &str,
    asset: &str,
    progress: Arc<Mutex<f32>>,
) -> Result<PathBuf, String> {
    let dest = std::env::temp_dir().join(format!("noxil-update-{}-{}", std::process::id(), asset));
    download_to(url, &dest, progress)?;

    #[cfg(target_os = "windows")]
    {
        std::process::Command::new(&dest)
            .spawn()
            .map_err(|e| format!("spawn: {}", e))?;
        return Ok(dest);
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = std::fs::metadata(&dest)
            .map_err(|e| format!("metadata: {}", e))?
            .permissions();
        perms.set_mode(0o755);
        std::fs::set_permissions(&dest, perms).map_err(|e| format!("chmod: {}", e))?;

        let target = env::var_os("APPIMAGE")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                let home = env::var_os("HOME")
                    .map(PathBuf::from)
                    .unwrap_or_else(|| PathBuf::from("."));
                let downloads = home.join("Downloads");
                let _ = std::fs::create_dir_all(&downloads);
                downloads.join(asset)
            });

        if let Some(dir) = target.parent() {
            let _ = std::fs::create_dir_all(dir);
            let tmp = dir.join(format!(".{}.update", asset));
            std::fs::copy(&dest, &tmp).map_err(|e| format!("copy: {}", e))?;
            let mut perms = std::fs::metadata(&tmp)
                .map_err(|e| format!("metadata: {}", e))?
                .permissions();
            perms.set_mode(0o755);
            std::fs::set_permissions(&tmp, perms).map_err(|e| format!("chmod: {}", e))?;
            std::fs::rename(&tmp, &target).map_err(|e| format!("replace: {}", e))?;
        }
        let _ = std::fs::remove_file(&dest);

        std::process::Command::new(&target)
            .spawn()
            .map_err(|e| format!("spawn: {}", e))?;
        // The new AppImage is now running in place of this launcher.
        std::process::exit(0);
    }

    #[cfg(target_os = "macos")]
    {
        let home = env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        let downloads = home.join("Downloads");
        let _ = std::fs::create_dir_all(&downloads);
        let target = downloads.join(asset);
        std::fs::copy(&dest, &target).map_err(|e| format!("copy: {}", e))?;
        let _ = std::fs::remove_file(&dest);
        let _ = std::process::Command::new("open").arg(&target).spawn();
        return Ok(target);
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos", unix)))]
    {
        return Ok(dest);
    }
}
