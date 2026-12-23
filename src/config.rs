use crate::paths;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub username: String,
    pub microsoft_email: String,
    pub microsoft_uuid: String,
    pub ram_mb: u32,
    pub java_path: String,
    pub mc_version: String,
    pub loader: String,
    pub curseforge_key: String,
    pub active_instance: String,
    pub minimize_on_launch: bool,
    pub ui_sounds: bool,
    pub language: String,
    /// One-time migration to keep the redesigned launcher in English on first start.
    pub english_ui_migrated: bool,
    pub log_retention_sec: u64,
    pub data_override: String,
    pub insta_launch: bool,
    pub fast_chunks: bool,
    /// Bake and use the layered Fast Launch asset cache (base_client.bin +
    /// mods_patch.bin). Off falls back to the normal classpath cache.
    pub fast_launch: bool,
    pub active_cores: i32,
    pub worker_threads: i32,
    pub trim_background: bool,
    pub auto_optimize: bool,
    pub skin_path: String,
    pub cape_path: String,
    pub skin_variant: String,
    /// Path of the picture or video used as the launcher background.
    pub background: String,
    /// Framing controls for the custom background: focus (0..=1) and zoom.
    pub background_focus_x: f32,
    pub background_focus_y: f32,
    pub background_zoom: f32,
    /// Winter reskin: snow, frost and festive colours.
    pub christmas_theme: bool,
    /// Accent theme index (0 Blue, 1 Sunrise, 2 Emerald, 3 Mono, 4 Crimson, 5 Violet).
    #[serde(default)]
    pub accent_theme: u8,
    /// One-time swap of the old theme order (0 Violet / 5 Mono -> 0 Mono / 5 Violet).
    #[serde(default)]
    pub accent_theme_migrated: bool,
    /// Opt-in to the beta channel from the launcher header.
    pub beta_channel: bool,
    /// Show the launcher and the running game on the Discord profile.
    pub discord_rpc: bool,
    #[serde(default = "default_true")]
    pub notify_friend_follows: bool,
    #[serde(default = "default_true")]
    pub notify_friend_followbacks: bool,
    #[serde(default = "default_true")]
    pub notify_friend_messages: bool,
    #[serde(default = "default_true")]
    pub show_friend_online: bool,
    #[serde(default)]
    pub private_friend_profile: bool,
    /// Discord application id used for Rich Presence (empty = not set up).
    pub discord_app_id: String,
    /// Agent secret used to open the local server on the internet with playit.gg.
    pub playit_secret: String,
    /// Friends/chat backend base URL (empty = the built-in server).
    pub friends_backend: String,
    /// UUID of the account last selected in the account switcher.
    pub active_account: String,
    /// Servers on the home dashboard ("The Boost"). Empty until the user
    /// adds the servers they play on.
    pub boost_servers: Vec<crate::servers::ServerEntry>,

    /// Memory-only Minecraft session token. Never serialized to config.json.
    #[serde(skip)]
    pub access_token: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            username: "Player".into(),
            microsoft_email: String::new(),
            microsoft_uuid: String::new(),
            ram_mb: 4096,
            java_path: String::new(),
            mc_version: "26.3".into(),
            loader: "fabric".into(),
            curseforge_key: String::new(),
            active_instance: "Drift".into(),
            minimize_on_launch: true,
            ui_sounds: false,
            language: "en".into(),
            english_ui_migrated: false,
            log_retention_sec: 86_400,
            data_override: String::new(),
            insta_launch: false,
            fast_chunks: true,
            fast_launch: true,
            active_cores: 0,
            worker_threads: 0,
            trim_background: true,
            auto_optimize: true,
            skin_path: String::new(),
            cape_path: String::new(),
            skin_variant: "classic".into(),
            background: String::new(),
            background_focus_x: 0.5,
            background_focus_y: 0.5,
            background_zoom: 1.0,
            christmas_theme: false,
            accent_theme: 0,
            accent_theme_migrated: true,
            beta_channel: false,
            discord_rpc: true,
            notify_friend_follows: true,
            notify_friend_followbacks: true,
            notify_friend_messages: true,
            show_friend_online: true,
            private_friend_profile: false,
            discord_app_id: String::new(),
            playit_secret: String::new(),
            friends_backend: String::new(),
            active_account: String::new(),
            boost_servers: Vec::new(),
            access_token: String::new(),
        }
    }
}

fn default_true() -> bool {
    true
}

impl Config {
    pub fn load() -> Self {
        let path = paths::config_file();
        match std::fs::read_to_string(&path) {
            Ok(text) => serde_json::from_str(&text).unwrap_or_default(),
            Err(_) => Self::default(),
        }
    }

    pub fn save(&self) {
        if let Ok(text) = serde_json::to_string_pretty(self) {
            let _ = paths::write(&paths::config_file(), text.as_bytes());
        }
    }
}
