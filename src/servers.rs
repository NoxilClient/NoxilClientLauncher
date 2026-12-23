//! The Boost servers of the home dashboard.
//!
//! The list starts empty: the user adds the servers they really play on, and
//! the launcher asks a public status API how many players are online right now.

use serde::{Deserialize, Serialize};

/// One server the user added. Only the name, the address and the colour of
/// its tile are saved in the config.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct ServerEntry {
    pub name: String,
    pub address: String,
    /// RGB of the tile, stored as `0xRRGGBB`.
    pub color: u32,
}

impl Default for ServerEntry {
    fn default() -> Self {
        Self {
            name: String::new(),
            address: String::new(),
            color: 0x2A2A2E,
        }
    }
}

/// The tile colour, ready for the painter.
pub fn tile_color(color: u32) -> egui::Color32 {
    egui::Color32::from_rgb(
        ((color >> 16) & 0xFF) as u8,
        ((color >> 8) & 0xFF) as u8,
        (color & 0xFF) as u8,
    )
}

/// What the status API says about one server.
#[derive(Clone, Debug, Default)]
pub struct Status {
    pub online: bool,
    pub players: u32,
    pub max: u32,
    pub version: String,
    /// True once the server answered at least once (online or not).
    pub checked: bool,
}

/// Ask mcsrvstat.us for the players of one address. Runs on a worker thread,
/// so a slow or offline server never blocks the interface.
pub fn fetch(address: &str) -> Status {
    let address = address.trim();
    let mut status = Status {
        checked: true,
        ..Default::default()
    };
    if address.is_empty() {
        return status;
    }
    let url = format!(
        "https://api.mcsrvstat.us/3/{}",
        urlencoding::encode(address)
    );
    let Ok(text) = crate::http::get_text(&url) else {
        return status;
    };
    let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) else {
        return status;
    };
    status.online = value
        .get("online")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    if let Some(players) = value.get("players") {
        status.players = players.get("online").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
        status.max = players.get("max").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
    }
    if let Some(version) = value.get("version") {
        if let Some(name) = version.as_str() {
            status.version = name.to_string();
        }
    }
    status
}
