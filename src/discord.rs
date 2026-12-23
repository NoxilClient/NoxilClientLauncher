//! Dependency-free Discord Rich Presence.
//!
//! Discord exposes a tiny IPC protocol over a local socket: every frame is an
//! 8-byte header (little-endian opcode + payload length) followed by JSON. We
//! connect, send the handshake, wait for `READY`, then push `SET_ACTIVITY`
//! frames whenever the presence changes. Everything runs on a background
//! thread so a missing or closed Discord never blocks the launcher.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde_json::{json, Value};

const OP_HANDSHAKE: u32 = 0;
const OP_FRAME: u32 = 1;
const OP_CLOSE: u32 = 2;
const OP_PING: u32 = 3;
const OP_PONG: u32 = 4;

/// Status values shared with the settings page.
pub const STATUS_OFF: u8 = 0;
pub const STATUS_CONNECTING: u8 = 1;
pub const STATUS_CONNECTED: u8 = 2;
pub const STATUS_ERROR: u8 = 3;

/// The two lines Discord shows under the app name, plus an optional rich
/// presence image and button. Empty strings are omitted from the payload.
#[derive(Clone, PartialEq, Default)]
pub struct Presence {
    pub details: String,
    pub state: String,
    pub large_image: String,
    pub large_text: String,
    pub small_image: String,
    pub small_text: String,
    pub start_ms: u64,
    pub button_label: String,
    pub button_url: String,
}

impl Presence {
    fn activity(&self) -> Value {
        let mut activity = serde_json::Map::new();
        if !self.details.is_empty() {
            activity.insert("details".into(), Value::String(clip(&self.details, 128)));
        }
        if !self.state.is_empty() {
            activity.insert("state".into(), Value::String(clip(&self.state, 128)));
        }
        if self.start_ms > 0 {
            activity.insert("timestamps".into(), json!({ "start": self.start_ms }));
        }
        let mut assets = serde_json::Map::new();
        if !self.large_image.is_empty() {
            assets.insert(
                "large_image".into(),
                Value::String(self.large_image.clone()),
            );
        }
        if !self.large_text.is_empty() {
            assets.insert(
                "large_text".into(),
                Value::String(clip(&self.large_text, 128)),
            );
        }
        if !self.small_image.is_empty() {
            assets.insert(
                "small_image".into(),
                Value::String(self.small_image.clone()),
            );
        }
        if !self.small_text.is_empty() {
            assets.insert(
                "small_text".into(),
                Value::String(clip(&self.small_text, 128)),
            );
        }
        if !assets.is_empty() {
            activity.insert("assets".into(), Value::Object(assets));
        }
        if !self.button_label.is_empty() && !self.button_url.is_empty() {
            activity.insert(
                "buttons".into(),
                json!([{ "label": clip(&self.button_label, 32), "url": self.button_url }]),
            );
        }
        Value::Object(activity)
    }

    fn payload(&self) -> String {
        json!({
            "cmd": "SET_ACTIVITY",
            "args": {
                "pid": std::process::id(),
                "activity": self.activity(),
            },
            "nonce": nonce(),
        })
        .to_string()
    }
}

enum Command {
    Configure { enabled: bool, app_id: String },
    Presence(Option<Presence>),
}

/// Handle owned by the app. Cheap to call every frame: it only messages the
/// worker when something actually changed.
pub struct DiscordRpc {
    tx: Sender<Command>,
    status: Arc<AtomicU8>,
    applied: Option<(bool, String)>,
    desired: Option<Presence>,
}

impl DiscordRpc {
    pub fn start() -> Self {
        let (tx, rx) = channel();
        let status = Arc::new(AtomicU8::new(STATUS_OFF));
        let worker_status = status.clone();
        thread::spawn(move || run(rx, worker_status));
        Self {
            tx,
            status,
            applied: None,
            desired: None,
        }
    }

    pub fn status(&self) -> u8 {
        self.status.load(Ordering::Relaxed)
    }

    pub fn update(&mut self, enabled: bool, app_id: &str, presence: Option<Presence>) {
        let app_id = app_id.trim().to_string();
        let config_changed = match &self.applied {
            Some((was_enabled, was_id)) => *was_enabled != enabled || *was_id != app_id,
            None => true,
        };
        if config_changed {
            self.applied = Some((enabled, app_id.clone()));
            let _ = self.tx.send(Command::Configure { enabled, app_id });
        }
        if presence != self.desired {
            self.desired = presence.clone();
            let _ = self.tx.send(Command::Presence(presence));
        }
    }
}

fn run(rx: Receiver<Command>, status: Arc<AtomicU8>) {
    let mut enabled = false;
    let mut app_id = String::new();
    let mut presence: Option<Presence> = None;
    let mut connection: Option<Connection> = None;
    let mut last_sent: Option<String> = None;

    loop {
        match rx.recv_timeout(Duration::from_millis(180)) {
            Ok(Command::Configure {
                enabled: next_enabled,
                app_id: next_id,
            }) => {
                enabled = next_enabled;
                app_id = next_id;
                connection = None;
                last_sent = None;
            }
            Ok(Command::Presence(next)) => presence = next,
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }

        // Discord application ids are snowflakes; while the field is being
        // typed it is shorter than this, so don't hammer the socket.
        if !enabled || app_id.len() < 15 {
            connection = None;
            last_sent = None;
            status.store(STATUS_OFF, Ordering::Relaxed);
            continue;
        }

        if connection.is_none() {
            status.store(STATUS_CONNECTING, Ordering::Relaxed);
            match Connection::connect(&app_id) {
                Ok(conn) => {
                    connection = Some(conn);
                    last_sent = None;
                    status.store(STATUS_CONNECTED, Ordering::Relaxed);
                }
                Err(_) => {
                    status.store(STATUS_ERROR, Ordering::Relaxed);
                    thread::sleep(Duration::from_millis(1200));
                    continue;
                }
            }
        }

        if let Some(conn) = connection.as_mut() {
            match conn.pump() {
                Ok(true) => {}
                Ok(false) => {
                    connection = None;
                    last_sent = None;
                    continue;
                }
                Err(_) => {
                    connection = None;
                    last_sent = None;
                    status.store(STATUS_ERROR, Ordering::Relaxed);
                    continue;
                }
            }
        }

        let signature = presence.as_ref().map(|p| p.activity().to_string());
        if signature != last_sent {
            if let Some(conn) = connection.as_mut() {
                let payload = presence
                    .as_ref()
                    .map(Presence::payload)
                    .unwrap_or_else(clear_payload);
                if conn.send(OP_FRAME, payload.as_bytes()).is_ok() {
                    last_sent = signature;
                } else {
                    connection = None;
                    last_sent = None;
                    status.store(STATUS_ERROR, Ordering::Relaxed);
                }
            }
        }
    }
}

fn clear_payload() -> String {
    json!({
        "cmd": "SET_ACTIVITY",
        "args": { "pid": std::process::id(), "activity": Value::Null },
        "nonce": nonce(),
    })
    .to_string()
}

fn nonce() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("{}-{}", std::process::id(), nanos)
}

fn clip(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        text.to_string()
    } else {
        let mut out: String = text.chars().take(max.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}

fn candidate_paths(index: u32) -> Vec<PathBuf> {
    let name = format!("discord-ipc-{index}");
    let mut paths = Vec::new();
    #[cfg(unix)]
    {
        let mut dirs: Vec<PathBuf> = Vec::new();
        if let Ok(dir) = std::env::var("XDG_RUNTIME_DIR") {
            let dir = PathBuf::from(dir);
            // Flatpak and Snap builds keep their socket inside an app folder
            // (e.g. $XDG_RUNTIME_DIR/app/com.discordapp.Discord), so look
            // there before the plain runtime directory.
            if let Ok(entries) = std::fs::read_dir(dir.join("app")) {
                for entry in entries.flatten() {
                    dirs.push(entry.path());
                }
            }
            dirs.push(dir.join("app").join("com.discordapp.Discord"));
            dirs.push(dir.join("snap.discord"));
            dirs.push(dir);
        }
        if let Ok(dir) = std::env::var("TMPDIR") {
            dirs.push(PathBuf::from(dir));
        }
        dirs.push(PathBuf::from("/tmp"));
        for dir in dirs {
            let path = dir.join(&name);
            if !paths.contains(&path) {
                paths.push(path);
            }
        }
    }
    #[cfg(windows)]
    {
        paths.push(PathBuf::from(format!(r"\\.\pipe\discord-ipc-{index}")));
    }
    paths
}

#[cfg(unix)]
type Stream = std::os::unix::net::UnixStream;
#[cfg(windows)]
type Stream = std::fs::File;

struct Connection {
    stream: Stream,
    buffer: Vec<u8>,
}

impl Connection {
    fn connect(app_id: &str) -> std::io::Result<Self> {
        let mut last =
            std::io::Error::new(std::io::ErrorKind::NotFound, "Discord IPC socket not found");
        for index in 0..10 {
            for path in candidate_paths(index) {
                match Self::open(&path) {
                    Ok(mut conn) => {
                        let handshake = json!({ "v": 1, "client_id": app_id }).to_string();
                        if conn.send(OP_HANDSHAKE, handshake.as_bytes()).is_err() {
                            continue;
                        }
                        if conn.wait_ready(Duration::from_millis(2500)) {
                            return Ok(conn);
                        }
                        last = std::io::Error::new(
                            std::io::ErrorKind::ConnectionRefused,
                            "Discord rejected the handshake",
                        );
                    }
                    Err(error) => last = error,
                }
            }
        }
        Err(last)
    }

    #[cfg(unix)]
    fn open(path: &Path) -> std::io::Result<Self> {
        let stream = Stream::connect(path)?;
        stream.set_read_timeout(Some(Duration::from_millis(8)))?;
        stream.set_write_timeout(Some(Duration::from_millis(1000)))?;
        Ok(Self {
            stream,
            buffer: Vec::new(),
        })
    }

    #[cfg(windows)]
    fn open(path: &Path) -> std::io::Result<Self> {
        let stream = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(path)?;
        Ok(Self {
            stream,
            buffer: Vec::new(),
        })
    }

    fn send(&mut self, opcode: u32, payload: &[u8]) -> std::io::Result<()> {
        use std::io::Write;
        let mut frame = Vec::with_capacity(8 + payload.len());
        frame.extend_from_slice(&opcode.to_le_bytes());
        frame.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        frame.extend_from_slice(payload);
        self.stream.write_all(&frame)?;
        self.stream.flush()
    }

    #[cfg(unix)]
    fn fill(&mut self) -> std::io::Result<()> {
        use std::io::Read;
        let mut chunk = [0u8; 4096];
        match self.stream.read(&mut chunk) {
            Ok(0) => Err(std::io::Error::new(
                std::io::ErrorKind::ConnectionAborted,
                "Discord closed the connection",
            )),
            Ok(n) => {
                self.buffer.extend_from_slice(&chunk[..n]);
                Ok(())
            }
            Err(error)
                if error.kind() == std::io::ErrorKind::WouldBlock
                    || error.kind() == std::io::ErrorKind::TimedOut =>
            {
                Ok(())
            }
            Err(error) => Err(error),
        }
    }

    #[cfg(windows)]
    fn fill(&mut self) -> std::io::Result<()> {
        // Named pipes don't expose a read timeout easily; a writer-only pipe
        // is enough for presence updates.
        Ok(())
    }

    fn take_frame(&mut self) -> Option<(u32, Vec<u8>)> {
        if self.buffer.len() < 8 {
            return None;
        }
        let opcode = u32::from_le_bytes(self.buffer[0..4].try_into().ok()?);
        let length = u32::from_le_bytes(self.buffer[4..8].try_into().ok()?) as usize;
        if length > 8 * 1024 * 1024 {
            self.buffer.clear();
            return None;
        }
        if self.buffer.len() < 8 + length {
            return None;
        }
        let payload = self.buffer[8..8 + length].to_vec();
        self.buffer.drain(..8 + length);
        Some((opcode, payload))
    }

    fn read_frame(&mut self) -> std::io::Result<Option<(u32, Vec<u8>)>> {
        if let Some(frame) = self.take_frame() {
            return Ok(Some(frame));
        }
        self.fill()?;
        Ok(self.take_frame())
    }

    fn pump(&mut self) -> std::io::Result<bool> {
        loop {
            match self.read_frame()? {
                Some((OP_PING, data)) => self.send(OP_PONG, &data)?,
                Some((OP_CLOSE, _)) => return Ok(false),
                Some((OP_FRAME, data)) => {
                    let text = String::from_utf8_lossy(&data);
                    if text.contains("\"evt\":\"ERROR\"") || text.contains("\"evt\": \"ERROR\"") {
                        return Ok(false);
                    }
                }
                Some(_) => {}
                None => return Ok(true),
            }
        }
    }

    fn wait_ready(&mut self, timeout: Duration) -> bool {
        let deadline = Instant::now() + timeout;
        while Instant::now() < deadline {
            match self.read_frame() {
                Ok(Some((OP_PING, data))) => {
                    let _ = self.send(OP_PONG, &data);
                }
                Ok(Some((OP_CLOSE, _))) => return false,
                Ok(Some((OP_FRAME, data))) => {
                    let text = String::from_utf8_lossy(&data);
                    if text.contains("\"evt\":\"READY\"") || text.contains("\"evt\": \"READY\"") {
                        return true;
                    }
                    if text.contains("\"evt\":\"ERROR\"") || text.contains("\"evt\": \"ERROR\"") {
                        return false;
                    }
                }
                Ok(Some(_)) => {}
                Ok(None) => thread::sleep(Duration::from_millis(8)),
                Err(_) => return false,
            }
        }
        // Some Discord builds stay quiet until the first frame; a silent
        // connection without an explicit close is still usable.
        true
    }
}
