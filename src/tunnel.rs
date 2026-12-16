//! playit.gg tunnel support.
//!
//! The launcher downloads the official playit agent and runs it next to the
//! local Paper server. The agent gives the server a public address, so friends
//! in other cities can join without touching the router. The address assigned
//! by playit is read back from the agent's local IPC socket.

use crate::http;
use crate::paths;
use serde_json::Value;
use std::fs;
use std::path::PathBuf;

pub fn dir() -> PathBuf {
    let dir = paths::data_dir().join("server").join("playit");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn binary() -> PathBuf {
    #[cfg(windows)]
    {
        dir().join("playit.exe")
    }
    #[cfg(not(windows))]
    {
        dir().join("playit")
    }
}

pub fn version_file() -> PathBuf {
    dir().join("version.txt")
}

pub fn socket_file() -> PathBuf {
    dir().join("playit.sock")
}

pub fn log_file() -> PathBuf {
    dir().join("playit.log")
}

pub fn installed_version() -> Option<String> {
    fs::read_to_string(version_file())
        .ok()
        .map(|text| text.trim().to_string())
        .filter(|text| !text.is_empty())
}

pub fn is_installed() -> bool {
    binary().exists()
}

/// Name of the release asset for the current platform.
fn asset_name() -> Option<String> {
    #[cfg(target_os = "windows")]
    {
        return Some(match std::env::consts::ARCH {
            "x86" => "playit-windows-x86.exe".into(),
            _ => "playit-windows-x86_64.exe".into(),
        });
    }
    #[cfg(target_os = "linux")]
    {
        return Some(match std::env::consts::ARCH {
            "aarch64" => "playit-linux-aarch64".into(),
            "arm" => "playit-linux-armv7".into(),
            "x86" => "playit-linux-i686".into(),
            _ => "playit-linux-amd64".into(),
        });
    }
    #[cfg(target_os = "macos")]
    {
        return Some("playit-macos-universal.tar.gz".into());
    }
    #[allow(unreachable_code)]
    None
}

/// Downloads the latest playit agent from GitHub.
pub fn install<F: Fn(String)>(log: F) -> Result<(), String> {
    let asset = asset_name().ok_or("playit non supporta questa piattaforma")?;
    log("Cerco l'ultima versione di playit.gg…".to_string());
    let release: Value =
        http::get_json("https://api.github.com/repos/playit-cloud/playit-agent/releases/latest")
            .map_err(|e| format!("playit.gg API: {}", e))?;
    let tag = release
        .get("tag_name")
        .and_then(Value::as_str)
        .unwrap_or("latest")
        .to_string();
    let download_url = release
        .get("assets")
        .and_then(Value::as_array)
        .and_then(|assets| {
            assets
                .iter()
                .find(|item| item.get("name").and_then(Value::as_str) == Some(asset.as_str()))
        })
        .and_then(|item| item.get("browser_download_url"))
        .and_then(Value::as_str)
        .ok_or_else(|| format!("download {} non trovato", asset))?;

    log(format!("Scarico playit {}…", tag));
    let temp = dir().join("playit.download");
    let mut last_bucket = -1i32;
    http::download(download_url, &temp, |done, total| {
        let percent = if total > 0 {
            (done.saturating_mul(100) / total) as i32
        } else {
            0
        };
        let bucket = percent / 20;
        if bucket != last_bucket {
            last_bucket = bucket;
            log(format!("Download playit {}%", percent));
        }
    })?;

    #[cfg(target_os = "macos")]
    {
        let status = std::process::Command::new("tar")
            .arg("-xzf")
            .arg(&temp)
            .arg("-C")
            .arg(dir())
            .status()
            .map_err(|e| format!("estrazione playit: {}", e))?;
        if !status.success() {
            return Err("estrazione playit non riuscita".into());
        }
        let extracted = dir().join("playit-macos-universal").join("playit");
        fs::rename(&extracted, binary()).map_err(|e| format!("sposto playit: {}", e))?;
        let _ = fs::remove_file(&temp);
    }
    #[cfg(not(target_os = "macos"))]
    {
        fs::rename(&temp, binary()).map_err(|e| format!("salvo playit: {}", e))?;
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(binary(), fs::Permissions::from_mode(0o755));
    }

    fs::write(version_file(), &tag).map_err(|e| format!("salvo la versione: {}", e))?;
    log(format!("playit {} installato", tag));
    Ok(())
}

/// Starts the agent and waits for it to open its IPC socket.
pub fn start(secret: &str) -> Result<std::process::Child, String> {
    use std::process::{Command, Stdio};

    let _ = fs::create_dir_all(dir());
    let _ = fs::remove_file(socket_file());

    let mut command = Command::new(binary());
    command
        .arg("--secret")
        .arg(secret)
        .arg("--socket-path")
        .arg(socket_file())
        .arg("--platform-docker")
        .arg("-l")
        .arg(log_file())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    command.spawn().map_err(|e| format!("avvio playit: {}", e))
}

/// What the agent currently reports about its tunnels.
#[derive(Default, Clone)]
pub struct TunnelStatus {
    pub running: bool,
    pub addresses: Vec<String>,
    pub error: Option<String>,
}

/// Reads the tunnel addresses from the agent's local IPC socket.
pub fn status() -> TunnelStatus {
    #[cfg(unix)]
    {
        match query_unix() {
            Ok(status) => return status,
            Err(error) => {
                return TunnelStatus {
                    error: Some(error),
                    ..Default::default()
                }
            }
        }
    }
    #[cfg(not(unix))]
    {
        TunnelStatus::default()
    }
}

#[cfg(unix)]
fn query_unix() -> Result<TunnelStatus, String> {
    use std::io::{BufRead, BufReader, Write};
    use std::os::unix::net::UnixStream;
    use std::time::Duration;

    let stream = UnixStream::connect(socket_file()).map_err(|e| format!("socket playit: {}", e))?;
    stream
        .set_read_timeout(Some(Duration::from_millis(800)))
        .ok();
    stream
        .set_write_timeout(Some(Duration::from_millis(800)))
        .ok();
    let mut writer = stream
        .try_clone()
        .map_err(|e| format!("clono il socket: {}", e))?;
    let mut reader = BufReader::new(stream);

    // The daemon greets every client with a hello frame.
    let mut line = String::new();
    reader
        .read_line(&mut line)
        .map_err(|e| format!("hello playit: {}", e))?;

    writer
        .write_all(b"{\"ipc_version\":3,\"request_id\":1,\"request\":{\"type\":\"subscribe\"}}\n")
        .map_err(|e| format!("subscribe playit: {}", e))?;
    writer.flush().ok();

    for _ in 0..8 {
        let mut line = String::new();
        if reader.read_line(&mut line).unwrap_or(0) == 0 {
            break;
        }
        let Ok(value) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        if value.get("message_kind").and_then(Value::as_str) != Some("response") {
            continue;
        }
        let Some(response) = value.get("data").and_then(|d| d.get("response")) else {
            continue;
        };
        if response.get("type").and_then(Value::as_str) != Some("subscribe") {
            continue;
        }
        let Some(snapshot) = response.get("data").and_then(|d| d.get("snapshot")) else {
            continue;
        };
        let Some(lifecycle) = snapshot.get("lifecycle") else {
            continue;
        };
        let state = lifecycle.get("state").and_then(Value::as_str).unwrap_or("");
        match state {
            "running" => {
                let mut addresses = Vec::new();
                if let Some(tunnels) = lifecycle
                    .get("data")
                    .and_then(|d| d.get("tunnels"))
                    .and_then(Value::as_array)
                {
                    for tunnel in tunnels {
                        let disabled = tunnel
                            .get("is_disabled")
                            .and_then(Value::as_bool)
                            .unwrap_or(false);
                        if disabled {
                            continue;
                        }
                        if let Some(address) = tunnel.get("display_address").and_then(Value::as_str)
                        {
                            if !address.is_empty() && !addresses.iter().any(|a| a == address) {
                                addresses.push(address.to_string());
                            }
                        }
                    }
                }
                return Ok(TunnelStatus {
                    running: true,
                    addresses,
                    error: None,
                });
            }
            "error" | "has_invalid_secret" => {
                let message = lifecycle
                    .get("data")
                    .and_then(|d| d.get("message"))
                    .and_then(Value::as_str)
                    .unwrap_or("playit ha rifiutato il secret")
                    .to_string();
                return Ok(TunnelStatus {
                    running: false,
                    addresses: Vec::new(),
                    error: Some(message),
                });
            }
            "waiting_for_secret" => {
                return Ok(TunnelStatus {
                    running: false,
                    addresses: Vec::new(),
                    error: Some("Secret playit mancante".into()),
                });
            }
            _ => {
                return Ok(TunnelStatus {
                    running: false,
                    addresses: Vec::new(),
                    error: None,
                });
            }
        }
    }

    Ok(TunnelStatus::default())
}
