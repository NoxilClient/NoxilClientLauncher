//! Noxil Launcher v2 — new clean shell, built from scratch.
//!
//! The UI lives in `ui.rs`. This file keeps the app state and the existing
//! backend flows copied from the old launcher: login, instances, launch,
//! Bedrock, cosmetics/skin, Modrinth, Marketplace, Friends and Discord RPC.

mod auth;
mod config;
mod discord;
mod fast_cache;
mod friends;
mod http;
mod instance;
mod launch;
mod market;
mod md5;
mod modrinth;
mod paths;
mod seed;
mod servers;
mod ui;

use egui::{Color32, Rect, Rounding, Stroke, Vec2};
use instance::Instance;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub type Logs = Arc<Mutex<Vec<LogLine>>>;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Info,
    Ok,
    Warn,
}

#[derive(Clone)]
pub struct LogLine {
    pub level: Level,
    pub text: String,
}

pub fn log_line(logs: &Logs, level: Level, text: impl Into<String>) {
    if let Ok(mut list) = logs.lock() {
        list.push(LogLine {
            level,
            text: text.into(),
        });
        let len = list.len();
        if len > 500 {
            list.drain(0..len - 500);
        }
    }
}

pub fn home() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Home,
    Instances,
    Mods,
    Cosmetics,
    Friends,
    Market,
    Bedrock,
    Settings,
}

impl Page {
    pub fn title(self) -> &'static str {
        match self {
            Page::Home => "Home",
            Page::Instances => "Instances",
            Page::Mods => "Mods",
            Page::Cosmetics => "Cosmetics",
            Page::Friends => "Friends",
            Page::Market => "Marketplace",
            Page::Bedrock => "Bedrock",
            Page::Settings => "Settings",
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            Page::Home => "Your dashboard and quick launch",
            Page::Instances => "Create, select and manage your profiles",
            Page::Mods => "Search Modrinth and install mods in one click",
            Page::Cosmetics => "Wings, pets, capes, hats and your skin",
            Page::Friends => "Follow players and chat in real time",
            Page::Market => "Community capes bought with Noxil Coins",
            Page::Bedrock => "Launch Bedrock Edition on Linux",
            Page::Settings => "Account, Java, memory and Discord RPC",
        }
    }
}

#[derive(Clone, Debug)]
pub enum LaunchState {
    Idle,
    Busy,
    Done(String),
    Failed(String),
}

#[derive(Clone, Default)]
pub struct Slots {
    pub cape: Option<u64>,
    pub wings: Option<u64>,
    pub pet: Option<u64>,
    pub hat: Option<u64>,
}

impl Slots {
    pub fn load(inst: &Instance) -> Self {
        let path = inst.game_dir().join("config").join("noxil-slots.json");
        if let Ok(text) = std::fs::read_to_string(&path) {
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) {
                return Self {
                    cape: v.get("cape").and_then(|x| x.as_u64()),
                    wings: v.get("wings").and_then(|x| x.as_u64()),
                    pet: v.get("pet").and_then(|x| x.as_u64()),
                    hat: v.get("hat").and_then(|x| x.as_u64()),
                };
            }
        }
        Self::default()
    }

    pub fn save(&self, inst: &Instance) {
        let dir = inst.game_dir().join("config");
        let _ = std::fs::create_dir_all(&dir);
        let v = serde_json::json!({
            "cape": self.cape,
            "wings": self.wings,
            "pet": self.pet,
            "hat": self.hat,
        });
        let _ = std::fs::write(dir.join("noxil-slots.json"), v.to_string());
    }

    pub fn get(&self, kind: u8) -> Option<u64> {
        match kind {
            1 => self.wings,
            2 => self.pet,
            3 => self.hat,
            _ => self.cape,
        }
    }

    pub fn set(&mut self, kind: u8, id: Option<u64>) {
        match kind {
            1 => self.wings = id,
            2 => self.pet = id,
            3 => self.hat = id,
            _ => self.cape = id,
        }
    }
}

pub fn slot_kind(name: &str) -> u8 {
    let n = name.to_lowercase();
    if n.contains("wing") {
        1
    } else if n.contains("pet") {
        2
    } else if n.contains("hat") {
        3
    } else {
        0
    }
}

pub fn slot_file(kind: u8) -> &'static str {
    match kind {
        1 => "noxil-wings.png",
        2 => "noxil-pet.png",
        3 => "noxil-hat.png",
        _ => "noxil-cape.png",
    }
}

pub fn is_store_listing(l: &market::Listing) -> bool {
    let name = l.name.trim().to_lowercase();
    name == "noxil cape"
        || name.contains("wing")
        || name.contains("pet")
        || name.contains("hat")
        || name.contains(" hd")
}

pub fn store_descriptor(l: &market::Listing) -> String {
    let n = l.name.to_lowercase();
    if n.contains("hat") {
        "3D hat".to_string()
    } else if n.contains("wing") {
        if n.contains("seraph") {
            "Arcane feathered wings · animated".to_string()
        } else {
            "3D wings · animated".to_string()
        }
    } else if n.contains("pet") {
        if n.contains("kitty") {
            "3D companion · Kitty".to_string()
        } else if n.contains("kitsu") {
            "3D companion · Kitsu".to_string()
        } else if n.contains("stinkerbell") {
            "3D companion · Stinkerbell".to_string()
        } else {
            "3D companion".to_string()
        }
    } else if n.contains("cape") {
        "Cape".to_string()
    } else {
        "Cosmetic".to_string()
    }
}

pub struct App {
    pub page: Page,
    pub time: f32,
    pub config: config::Config,
    pub instances: Vec<Instance>,
    pub selected: usize,
    pub session: Option<auth::Session>,
    pub accounts: Vec<auth::Session>,
    pub toast: Option<(String, f32)>,
    pub launching: Arc<AtomicBool>,
    pub launch_state: Arc<Mutex<LaunchState>>,
    pub logs: Logs,
    pub game_pid: Arc<Mutex<Option<u32>>>,
    // Login
    pub login_open: bool,
    pub login_busy: bool,
    pub login_code: Option<(String, String)>,
    pub login_error: String,
    login_tx: Sender<LoginMsg>,
    login_rx: Receiver<LoginMsg>,
    // Skin
    pub skin_msg: String,
    pub skin_uploading: bool,
    pub skin_preview: Option<egui::TextureHandle>,
    skin_tx: Sender<SkinMsg>,
    skin_rx: Receiver<SkinMsg>,
    // Instances
    pub new_instance_open: bool,
    pub new_name: String,
    pub new_version: String,
    pub new_error: String,
    // Mods
    pub mods_query: String,
    pub mods_results: Vec<modrinth::ModHit>,
    pub mods_searching: bool,
    pub mods_installing: HashSet<String>,
    pub mods_msg: String,
    pub mods_tab: usize,
    pub mods_installed: Vec<(String, u64)>,
    mods_tx: Sender<ModsMsg>,
    mods_rx: Receiver<ModsMsg>,
    // Market / cosmetics
    pub market: market::MarketApp,
    pub shop_tab: usize,
    pub shop_filter: usize,
    pub slots: Slots,
    pub slots_instance: String,
    // Friends
    pub friends: friends::FriendsState,
    friends_tx: Sender<friends::FriendsEvent>,
    friends_rx: Receiver<friends::FriendsEvent>,
    chat_tx: Sender<friends::ChatCommand>,
    pub friends_msg: String,
    // Discord
    pub discord: discord::DiscordRpc,
    // Bedrock
    pub bedrock_path: Option<PathBuf>,
    pub bedrock_msg: String,
    // Shell
    pub account_menu: bool,
    pub edition_bedrock: bool,
    pub show_log: bool,
    pub launch_started_ms: u64,
}

enum LoginMsg {
    Code(String, String),
    Done(auth::Session),
    Failed(String),
}

enum SkinMsg {
    Uploaded(Result<(), String>),
}

enum ModsMsg {
    Results(Vec<modrinth::ModHit>),
    Installed(String, String),
    InstallErr(String, String),
    Err(String),
}

fn session_file() -> PathBuf {
    paths::data_dir().join("session.json")
}

fn accounts_file() -> PathBuf {
    paths::data_dir().join("accounts.json")
}

fn session_from_json(value: &serde_json::Value) -> Option<auth::Session> {
    Some(auth::Session {
        access_token: value.get("access_token")?.as_str()?.to_string(),
        refresh_token: value
            .get("refresh_token")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string(),
        expires_at: value
            .get("expires_at")
            .and_then(|v| v.as_u64())
            .unwrap_or(0),
        uuid: value
            .get("uuid")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string(),
        username: value
            .get("username")
            .and_then(|v| v.as_str())
            .unwrap_or("Player")
            .to_string(),
        skin_url: value
            .get("skin_url")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string(),
    })
}

fn session_json(session: &auth::Session) -> serde_json::Value {
    serde_json::json!({
        "access_token": session.access_token,
        "refresh_token": session.refresh_token,
        "expires_at": session.expires_at,
        "uuid": session.uuid,
        "username": session.username,
        "skin_url": session.skin_url,
    })
}

fn load_accounts() -> Vec<auth::Session> {
    let mut accounts: Vec<auth::Session> = Vec::new();
    if let Ok(text) = std::fs::read_to_string(accounts_file()) {
        if let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) {
            if let Some(list) = value.as_array() {
                for item in list {
                    if let Some(session) = session_from_json(item) {
                        if !session.uuid.trim().is_empty()
                            && !accounts.iter().any(|a| a.uuid == session.uuid)
                        {
                            accounts.push(session);
                        }
                    }
                }
            }
        }
    }
    if accounts.is_empty() {
        if let Some(session) = load_session() {
            accounts.push(session);
        }
    }
    accounts
}

fn save_accounts(accounts: &[auth::Session]) {
    let body = serde_json::Value::Array(accounts.iter().map(session_json).collect());
    let path = accounts_file();
    let _ = paths::write(&path, body.to_string().as_bytes());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600));
    }
}

fn load_session() -> Option<auth::Session> {
    let text = std::fs::read_to_string(session_file()).ok()?;
    let value: serde_json::Value = serde_json::from_str(&text).ok()?;
    session_from_json(&value)
}

fn save_session(session: &auth::Session) {
    let path = session_file();
    let _ = paths::write(&path, session_json(session).to_string().as_bytes());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600));
    }
}

fn clear_session() {
    let _ = std::fs::remove_file(session_file());
}

fn bedrock_launcher_path() -> Option<PathBuf> {
    let home = home();
    for dir in [
        home.join("Scaricati"),
        home.join("Downloads"),
        home.join("Desktop"),
        home.join("Applications"),
        home.clone(),
    ] {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let name = entry.file_name().to_string_lossy().to_lowercase();
            if name.ends_with(".deb") || name.ends_with(".rpm") || name.ends_with(".zip") {
                continue;
            }
            let is_bedrock = (name.contains("bedrock") || name.contains("mcpelauncher"))
                && (name.ends_with(".appimage")
                    || name.ends_with(".sh")
                    || path.extension().is_none());
            if !is_bedrock {
                continue;
            }
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                if let Ok(meta) = std::fs::metadata(&path) {
                    if meta.permissions().mode() & 0o111 != 0 {
                        return Some(path);
                    }
                }
            }
        }
    }
    if let Ok(paths) = std::env::var("PATH") {
        for dir in paths.split(':') {
            for name in ["mcpelauncher-ui-qt", "mcpelauncher-client", "bedrock-launcher"] {
                let candidate = std::path::Path::new(dir).join(name);
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
    }
    None
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        ui::install_fonts(&cc.egui_ctx);
        ui::apply_style(&cc.egui_ctx);
        let config = config::Config::load();
        let mut instances = instance::list_instances();
        if instances.is_empty() {
            instances.push(instance::create_instance("26.3", "26.3", ""));
        }
        let selected = instances
            .iter()
            .position(|i| i.name == config.active_instance)
            .or_else(|| instances.iter().position(|i| i.name == "26.3"))
            .unwrap_or(0);
        let accounts = load_accounts();
        let previous = load_session().map(|s| s.uuid).unwrap_or_default();
        let active_slot = accounts
            .iter()
            .position(|a| !config.active_account.is_empty() && a.uuid == config.active_account)
            .or_else(|| {
                accounts
                    .iter()
                    .position(|a| !previous.is_empty() && a.uuid == previous)
            })
            .unwrap_or(0);
        let session = accounts.get(active_slot).cloned();

        friends::set_backend(&config.friends_backend);

        let (login_tx, login_rx) = channel();
        let (skin_tx, skin_rx) = channel();
        let (mods_tx, mods_rx) = channel();
        let (friends_tx, friends_rx) = channel();
        let (chat_tx, chat_rx) = channel();
        let local = match &session {
            Some(s) => friends::FriendsState::new(
                s.uuid.replace('-', ""),
                s.username.clone(),
            ),
            None => friends::FriendsState::new(String::new(), String::new()),
        };
        if let Some(s) = session.clone() {
            let socket_tx = friends_tx.clone();
            let uuid = s.uuid.replace('-', "");
            let username = s.username.clone();
            std::thread::spawn(move || {
                friends::run_socket(username, uuid, socket_tx, chat_rx);
            });
            let list_tx = friends_tx.clone();
            let list_uuid = s.uuid.replace('-', "");
            std::thread::spawn(move || {
                if let Ok(value) = http::get_friends(&list_uuid) {
                    let (f, p) = friends::parse_friend_list(&value);
                    let _ = list_tx.send(friends::FriendsEvent::FriendListLoaded {
                        friends: f,
                        pending: p,
                    });
                }
            });
        }
        let mut app = Self {
            page: Page::Home,
            time: 0.0,
            config,
            instances,
            selected,
            session,
            accounts,
            toast: None,
            launching: Arc::new(AtomicBool::new(false)),
            launch_state: Arc::new(Mutex::new(LaunchState::Idle)),
            logs: Arc::new(Mutex::new(Vec::new())),
            game_pid: Arc::new(Mutex::new(None)),
            login_open: false,
            login_busy: false,
            login_code: None,
            login_error: String::new(),
            login_tx,
            login_rx,
            skin_msg: String::new(),
            skin_uploading: false,
            skin_preview: None,
            skin_tx,
            skin_rx,
            new_instance_open: false,
            new_name: String::new(),
            new_version: "26.3".into(),
            new_error: String::new(),
            mods_query: String::new(),
            mods_results: Vec::new(),
            mods_searching: false,
            mods_installing: HashSet::new(),
            mods_msg: String::new(),
            mods_tab: 0,
            mods_installed: Vec::new(),
            mods_tx,
            mods_rx,
            market: market::MarketApp::new(),
            shop_tab: 0,
            shop_filter: 0,
            slots: Slots::default(),
            slots_instance: String::new(),
            friends: local,
            friends_tx,
            friends_rx,
            chat_tx,
            friends_msg: String::new(),
            discord: discord::DiscordRpc::start(),
            bedrock_path: bedrock_launcher_path(),
            bedrock_msg: String::new(),
            account_menu: false,
            edition_bedrock: false,
            show_log: false,
            launch_started_ms: now_ms(),
        };
        app.reload_slots();
        app.refresh_installed();
        app.load_skin_preview(&cc.egui_ctx);
        app
    }

    pub fn current(&self) -> Instance {
        self.instances
            .get(self.selected)
            .cloned()
            .unwrap_or_default()
    }

    pub fn select_instance(&mut self, index: usize) {
        if index >= self.instances.len() {
            return;
        }
        self.selected = index;
        let inst = self.instances[index].clone();
        self.config.active_instance = inst.name.clone();
        self.config.mc_version = inst.mc_version.clone();
        self.config.loader = inst.loader.clone();
        self.config.save();
        self.reload_slots();
        self.refresh_installed();
    }

    pub fn toast(&mut self, message: impl Into<String>) {
        self.toast = Some((message.into(), 4.0));
    }

    pub fn save_config(&mut self) {
        self.config.save();
    }

    fn sync_account(&mut self, session: &auth::Session) {
        if let Some(slot) = self.accounts.iter_mut().find(|a| a.uuid == session.uuid) {
            *slot = session.clone();
        } else {
            self.accounts.push(session.clone());
        }
        save_accounts(&self.accounts);
        save_session(session);
        self.config.active_account = session.uuid.clone();
        self.config.save();
    }

    pub fn start_login(&mut self) {
        if self.login_busy {
            return;
        }
        self.login_open = true;
        self.login_busy = true;
        self.login_code = None;
        self.login_error.clear();
        let tx = self.login_tx.clone();
        std::thread::spawn(move || match auth::DeviceFlow::start() {
            Ok(mut flow) => {
                let _ = tx.send(LoginMsg::Code(
                    flow.user_code.clone(),
                    flow.verification_url.clone(),
                ));
                loop {
                    match flow.poll() {
                        auth::PollResult::Pending => {
                            std::thread::sleep(Duration::from_millis(250));
                        }
                        auth::PollResult::Success(session) => {
                            let _ = tx.send(LoginMsg::Done(session));
                            break;
                        }
                        auth::PollResult::Failed(error) => {
                            let _ = tx.send(LoginMsg::Failed(error));
                            break;
                        }
                    }
                }
            }
            Err(error) => {
                let _ = tx.send(LoginMsg::Failed(error));
            }
        });
    }

    pub fn cancel_login(&mut self) {
        self.login_open = false;
        self.login_busy = false;
        self.login_code = None;
    }

    pub fn activate_account(&mut self, index: usize) {
        let Some(session) = self.accounts.get(index).cloned() else {
            return;
        };
        self.session = Some(session.clone());
        save_session(&session);
        self.config.active_account = session.uuid.clone();
        self.config.username = session.username.clone();
        self.config.microsoft_uuid = session.uuid.clone();
        self.config.access_token = session.access_token.clone();
        self.config.save();
        self.sync_friends_identity();
        self.market.state = None;
        self.market.textures.clear();
        self.market.busy = false;
        self.toast(format!("Switched to {}", session.username));
    }

    pub fn sign_out(&mut self) {
        if let Some(session) = self.session.clone() {
            self.accounts.retain(|a| a.uuid != session.uuid);
            save_accounts(&self.accounts);
        }
        self.session = None;
        clear_session();
        self.config.active_account.clear();
        self.config.access_token.clear();
        self.config.microsoft_uuid.clear();
        self.config.username = "Player".into();
        self.config.save();
        let _ = self.chat_tx.send(friends::ChatCommand::Stop);
        self.friends = friends::FriendsState::new(String::new(), String::new());
        self.market.state = None;
        self.market.textures.clear();
        self.toast("Signed out");
    }

    fn sync_friends_identity(&mut self) {
        let _ = self.chat_tx.send(friends::ChatCommand::Stop);
        let Some(session) = self.session.clone() else {
            return;
        };
        let uuid = session.uuid.replace('-', "");
        let username = session.username.clone();
        self.friends.my_uuid = uuid.clone();
        self.friends.my_username = username.clone();
        self.friends.friends.clear();
        self.friends.pending_requests.clear();
        self.friends.current_chat.clear();
        self.friends.selected_friend_uuid = None;
        let (chat_tx, chat_rx) = channel();
        self.chat_tx = chat_tx;
        let sock_tx = self.friends_tx.clone();
        let sock_name = username.clone();
        let sock_uuid = uuid.clone();
        std::thread::spawn(move || {
            friends::run_socket(sock_name, sock_uuid, sock_tx, chat_rx);
        });
        let list_tx = self.friends_tx.clone();
        std::thread::spawn(move || {
            if let Ok(value) = http::get_friends(&uuid) {
                let (f, p) = friends::parse_friend_list(&value);
                let _ = list_tx.send(friends::FriendsEvent::FriendListLoaded {
                    friends: f,
                    pending: p,
                });
            }
        });
    }

    pub fn reload_friends(&mut self) {
        let uuid = self.friends.my_uuid.clone();
        if uuid.is_empty() {
            return;
        }
        let tx = self.friends_tx.clone();
        std::thread::spawn(move || {
            if let Ok(value) = http::get_friends(&uuid) {
                let (f, p) = friends::parse_friend_list(&value);
                let _ = tx.send(friends::FriendsEvent::FriendListLoaded {
                    friends: f,
                    pending: p,
                });
            }
        });
    }

    pub fn add_friend(&mut self, name: &str) {
        let to = name.trim().to_string();
        if to.is_empty() {
            return;
        }
        let uuid = self.friends.my_uuid.clone();
        let me = self.friends.my_username.clone();
        let tx = self.friends_tx.clone();
        std::thread::spawn(move || {
            let result = http::post_friend_request(&uuid, &me, &to);
            let _ = tx.send(match result {
                Ok(_) => friends::FriendsEvent::Info(format!("Request sent to {}", to)),
                Err(e) => friends::FriendsEvent::Error(format!("Request failed: {}", e)),
            });
        });
    }

    pub fn open_chat(&mut self, friend_uuid: &str) {
        let uuid = self.friends.my_uuid.clone();
        let other = friend_uuid.to_string();
        self.friends.selected_friend_uuid = Some(other.clone());
        self.friends.current_chat.clear();
        let tx = self.friends_tx.clone();
        std::thread::spawn(move || {
            if let Ok(value) = http::get_messages(&uuid, &other) {
                let messages = friends::parse_messages(&value);
                let _ = tx.send(friends::FriendsEvent::MessagesLoaded {
                    friend_uuid: other,
                    messages,
                });
            }
        });
    }

    pub fn accept_friend(&mut self, friend_uuid: &str) {
        let me = self.friends.my_uuid.clone();
        let name = self.friends.my_username.clone();
        let other = friend_uuid.to_string();
        let tx = self.friends_tx.clone();
        std::thread::spawn(move || {
            let result = http::post_friend_accept(&me, &name, &other);
            let _ = tx.send(match result {
                Ok(_) => friends::FriendsEvent::Info("Friend accepted".into()),
                Err(e) => friends::FriendsEvent::Error(e),
            });
        });
    }

    pub fn send_chat(&mut self, friend_uuid: &str, text: &str) {
        let content = text.trim().to_string();
        if content.is_empty() {
            return;
        }
        let _ = self
            .chat_tx
            .send(friends::ChatCommand::Send(friends::OutgoingMessage {
                receiver_uuid: friend_uuid.to_string(),
                content: content.clone(),
            }));
        self.friends.current_chat.push(friends::Message {
            id: 0,
            sender_uuid: self.friends.my_uuid.clone(),
            sender_username: self.friends.my_username.clone(),
            receiver_uuid: friend_uuid.to_string(),
            content,
            timestamp: "now".into(),
        });
    }

    fn ensure_valid_session(&mut self) -> bool {
        let Some(session) = self.session.clone() else {
            return true;
        };
        if !auth::needs_refresh(&session) {
            return true;
        }
        match auth::refresh(&session.refresh_token) {
            Ok(fresh) => {
                self.session = Some(fresh.clone());
                self.sync_account(&fresh);
                self.config.username = fresh.username.clone();
                self.config.access_token = fresh.access_token.clone();
                self.config.microsoft_uuid = fresh.uuid.clone();
                self.config.save();
                true
            }
            Err(e) => {
                self.toast(format!("Sign-in expired: {}", e));
                false
            }
        }
    }

    pub fn game_alive(&self) -> bool {
        let pid = *self.game_pid.lock().unwrap();
        match pid {
            Some(pid) if pid > 0 => std::path::Path::new(&format!("/proc/{}", pid)).exists(),
            _ => false,
        }
    }

    pub fn stop_game(&mut self) {
        if let Some(pid) = self.game_pid.lock().unwrap().take() {
            let _ = std::process::Command::new("kill")
                .arg(pid.to_string())
                .status();
        }
        *self.launch_state.lock().unwrap() = LaunchState::Idle;
        self.toast("Minecraft stopped");
    }

    pub fn play(&mut self) {
        if self.launching.load(Ordering::Relaxed) || self.game_alive() {
            return;
        }
        if self.edition_bedrock {
            match self.bedrock_path.clone() {
                Some(path) => match std::process::Command::new(&path).spawn() {
                    Ok(_) => self.toast("Bedrock launcher started"),
                    Err(e) => self.toast(format!("Could not start Bedrock launcher: {}", e)),
                },
                None => self.toast("Bedrock launcher not found"),
            }
            return;
        }
        if self.session.is_some() && !self.ensure_valid_session() {
            self.start_login();
            return;
        }
        let inst = self.current();
        let mut cfg = self.config.clone();
        if let Some(s) = &self.session {
            cfg.username = s.username.clone();
            cfg.access_token = s.access_token.clone();
            cfg.microsoft_uuid = s.uuid.clone();
        }
        if cfg.username.trim().is_empty() {
            cfg.username = "Player".into();
        }
        self.config = cfg.clone();
        self.config.save();
        self.launching.store(true, Ordering::Relaxed);
        *self.launch_state.lock().unwrap() = LaunchState::Busy;
        self.show_log = true;
        self.launch_started_ms = now_ms();
        self.logs.lock().unwrap().clear();
        log_line(
            &self.logs,
            Level::Info,
            format!(
                "Preparing {} · {} · {}",
                inst.name, inst.mc_version, inst.loader
            ),
        );
        let logs = self.logs.clone();
        let state = self.launch_state.clone();
        let flag = self.launching.clone();
        let pid_slot = self.game_pid.clone();
        let log_inst = inst.clone();
        std::thread::spawn(move || {
            if let Err(error) = seed::seed_instance(&inst, &logs) {
                log_line(&logs, Level::Warn, format!("Content setup: {}", error));
            }
            log_line(&logs, Level::Info, "Resolving Minecraft and loader files");
            let logger = logs.clone();
            let log = move |line: String| log_line(&logger, Level::Info, line);
            let result = launch::launch(&inst, &cfg, log, false, false);
            if result.ok {
                let pid = result.pid.unwrap_or(0);
                *pid_slot.lock().unwrap() = result.pid;
                log_line(&logs, Level::Ok, format!("Minecraft started (PID {})", pid));
                *state.lock().unwrap() =
                    LaunchState::Done(format!("Minecraft running · PID {}", pid));
            } else {
                log_line(&logs, Level::Warn, format!("Launch failed: {}", result.error));
                *state.lock().unwrap() = LaunchState::Failed(result.error.clone());
            }
            let snapshot = logs.lock().unwrap().clone();
            let dir = log_inst.dir().join("logs");
            let _ = std::fs::create_dir_all(&dir);
            let body: String = snapshot
                .iter()
                .map(|l| {
                    let tag = match l.level {
                        Level::Info => "INFO",
                        Level::Ok => "OK",
                        Level::Warn => "WARN",
                    };
                    format!("[{}] {}\n", tag, l.text)
                })
                .collect();
            let _ = std::fs::write(dir.join("launcher-latest.txt"), body);
            flag.store(false, Ordering::Relaxed);
        });
    }

    pub fn refresh_instances(&mut self) {
        let keep = self.config.active_instance.clone();
        self.instances = instance::list_instances();
        if self.instances.is_empty() {
            self.instances.push(instance::create_instance("26.3", "26.3", ""));
        }
        self.selected = self
            .instances
            .iter()
            .position(|i| i.name == keep)
            .unwrap_or(self.selected.min(self.instances.len() - 1));
        self.refresh_installed();
    }

    pub fn create_new_instance(&mut self) {
        let name = self.new_name.trim().to_string();
        if name.is_empty() {
            self.new_error = "Give the instance a name".into();
            return;
        }
        let version = self.new_version.clone();
        let created = instance::create_instance(&name, &version, "");
        self.instances = instance::list_instances();
        if let Some(idx) = self.instances.iter().position(|i| i.name == created.name) {
            self.selected = idx;
            self.config.active_instance = created.name.clone();
            self.config.mc_version = created.mc_version.clone();
            self.config.loader = created.loader.clone();
            self.config.save();
        }
        self.new_instance_open = false;
        self.new_name.clear();
        self.new_error.clear();
        self.refresh_installed();
        self.reload_slots();
        self.toast(format!("Created {}", created.name));
    }

    pub fn delete_current_instance(&mut self) {
        if self.instances.len() <= 1 {
            self.toast("Keep at least one instance");
            return;
        }
        let inst = self.current();
        if instance::delete_instance(&inst.name) {
            self.toast(format!("Deleted {}", inst.name));
            self.selected = 0;
            self.config.active_instance.clear();
            self.refresh_instances();
        } else {
            self.toast("Could not delete the instance");
        }
    }

    pub fn open_folder(&mut self) {
        let inst = self.current();
        let dir = inst.dir();
        let _ = std::fs::create_dir_all(&dir);
        let _ = std::process::Command::new("xdg-open").arg(dir).spawn();
    }

    pub fn open_url(&self, url: &str) {
        let _ = std::process::Command::new("xdg-open").arg(url).spawn();
    }

    // ------------------------------------------------------------- Mods ----

    pub fn search_mods(&mut self) {
        let query = self.mods_query.trim().to_string();
        let inst = self.current();
        let version = inst.mc_version.clone();
        let loader = inst.loader.clone();
        self.mods_searching = true;
        self.mods_msg = String::new();
        let tx = self.mods_tx.clone();
        std::thread::spawn(move || {
            match modrinth::search(&query, &version, &loader, "mod", 12) {
                Ok(hits) => {
                    let _ = tx.send(ModsMsg::Results(hits));
                }
                Err(e) => {
                    let _ = tx.send(ModsMsg::Err(e));
                }
            }
        });
    }

    pub fn install_mod(&mut self, hit: &modrinth::ModHit) {
        if self.mods_installing.contains(&hit.id) {
            return;
        }
        let inst = self.current();
        let version = inst.mc_version.clone();
        let loader = inst.loader.clone();
        let project = if !hit.id.is_empty() {
            hit.id.clone()
        } else {
            hit.slug.clone()
        };
        let key = hit.id.clone();
        self.mods_installing.insert(key.clone());
        let tx = self.mods_tx.clone();
        std::thread::spawn(move || {
            let result = modrinth::latest_file(&project, &version, &loader).and_then(|file| {
                let dest = inst.mods_dir().join(&file.filename);
                if dest.is_file() {
                    return Ok(format!("{} is already installed", file.filename));
                }
                http::download(&file.url, &dest, |_, _| {})
                    .map(|_| format!("Installed {}", file.filename))
            });
            match result {
                Ok(msg) => {
                    let _ = tx.send(ModsMsg::Installed(key.clone(), msg));
                }
                Err(e) => {
                    let _ = tx.send(ModsMsg::InstallErr(key.clone(), e));
                }
            }
        });
    }

    pub fn refresh_installed(&mut self) {
        let inst = self.current();
        let mut list = Vec::new();
        if let Ok(rd) = std::fs::read_dir(inst.mods_dir()) {
            for entry in rd.flatten() {
                let path = entry.path();
                let is_jar = path
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|e| e.eq_ignore_ascii_case("jar"))
                    .unwrap_or(false);
                if is_jar {
                    let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
                    list.push((entry.file_name().to_string_lossy().to_string(), size));
                }
            }
        }
        list.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
        self.mods_installed = list;
    }

    // -------------------------------------------------- cosmetics / market --

    pub fn reload_slots(&mut self) {
        let inst = self.current();
        if self.slots_instance != inst.name {
            self.slots = Slots::load(&inst);
            self.slots_instance = inst.name.clone();
        }
    }

    fn write_market_info(&self, inst: &Instance) {
        let dir = inst.game_dir().join("config");
        let _ = std::fs::create_dir_all(&dir);
        let info = serde_json::json!({
            "backend": friends::backend().trim_end_matches('/'),
            "uuid": market::clean_uuid(&self.friends.my_uuid),
        });
        let _ = std::fs::write(
            dir.join("noxil-market.json"),
            serde_json::to_string_pretty(&info).unwrap_or_default(),
        );
    }

    pub fn equip_listing(&mut self, listing: &market::Listing) {
        let Some(bytes) = market::b64_decode(&listing.png) else {
            self.toast("This cosmetic has an invalid file");
            return;
        };
        let inst = self.current();
        let kind = slot_kind(&listing.name);
        let dir = inst.game_dir().join("config");
        let _ = std::fs::create_dir_all(&dir);
        let _ = std::fs::write(dir.join(slot_file(kind)), &bytes);
        self.slots.set(kind, Some(listing.id));
        self.slots.save(&inst);
        self.write_market_info(&inst);
        market::spawn_equip(
            self.market.tx.clone(),
            market::clean_uuid(&self.friends.my_uuid),
            listing.id,
            Some(bytes),
        );
        self.market.busy = true;
    }

    pub fn unequip_listing(&mut self, id: u64) {
        let inst = self.current();
        let dir = inst.game_dir().join("config");
        for kind in [0u8, 1, 2, 3] {
            if self.slots.get(kind) == Some(id) {
                let _ = std::fs::remove_file(dir.join(slot_file(kind)));
                self.slots.set(kind, None);
            }
        }
        self.slots.save(&inst);
        market::spawn_equip(
            self.market.tx.clone(),
            market::clean_uuid(&self.friends.my_uuid),
            0,
            None,
        );
        self.market.busy = true;
    }

    pub fn buy_listing(&mut self, listing: &market::Listing) {
        let bytes = market::b64_decode(&listing.png);
        market::spawn_buy(
            self.market.tx.clone(),
            market::clean_uuid(&self.friends.my_uuid),
            listing.id,
            bytes,
        );
        self.market.busy = true;
    }

    fn poll_market(&mut self) {
        let mut got_state = false;
        while let Ok(market::MarketMsg::Updated {
            state,
            notice,
            error,
            cape,
        }) = self.market.rx.try_recv()
        {
            self.market.busy = false;
            if let Some(state) = state {
                self.market.state = Some(state);
                self.market.error.clear();
                got_state = true;
            }
            if let Some(error) = error {
                self.market.error = error;
            }
            if let Some(notice) = notice {
                self.toast(notice);
            }
            if let market::CapeSync::Write(bytes) = cape {
                let inst = self.current();
                let tail = String::from_utf8_lossy(&bytes[bytes.len().saturating_sub(64)..]);
                let kind = if tail.contains("NOXILKIND=WINGS") {
                    1
                } else if tail.contains("NOXILKIND=PET") {
                    2
                } else if tail.contains("NOXILKIND=HAT") {
                    3
                } else {
                    0
                };
                let dir = inst.game_dir().join("config");
                let _ = std::fs::create_dir_all(&dir);
                let _ = std::fs::write(dir.join(slot_file(kind)), &bytes);
                self.write_market_info(&inst);
                if let Some(id) = self.market.state.as_ref().and_then(|s| s.equipped) {
                    self.slots.set(kind, Some(id));
                    self.slots.save(&inst);
                }
            }
        }
        if got_state {
            let uuid = market::clean_uuid(&self.friends.my_uuid);
            let inst = self.current();
            let slots_path = inst.game_dir().join("config").join("noxil-slots.json");
            if !slots_path.exists() {
                if let Some(id) = self.market.state.as_ref().and_then(|s| s.equipped) {
                    if let Some(listing) = self
                        .market
                        .state
                        .as_ref()
                        .and_then(|s| s.listings.iter().find(|l| l.id == id).cloned())
                    {
                        if let Some(bytes) = market::b64_decode(&listing.png) {
                            let kind = slot_kind(&listing.name);
                            let dir = inst.game_dir().join("config");
                            let _ = std::fs::create_dir_all(&dir);
                            let _ = std::fs::write(dir.join(slot_file(kind)), &bytes);
                            self.slots.set(kind, Some(id));
                            self.slots.save(&inst);
                            self.write_market_info(&inst);
                        }
                    }
                }
            }
            let _ = uuid;
        }
    }

    // -------------------------------------------------------------- skin ---

    fn load_skin_preview(&mut self, ctx: &egui::Context) {
        let path = self.config.skin_path.clone();
        if path.trim().is_empty() {
            return;
        }
        let Ok(bytes) = std::fs::read(&path) else {
            return;
        };
        if let Ok(img) = image::load_from_memory(&bytes) {
            let rgba = img.to_rgba8();
            let (w, h) = rgba.dimensions();
            if w == 64 && (h == 64 || h == 32) {
                let color = egui::ColorImage::from_rgba_unmultiplied(
                    [w as usize, h as usize],
                    rgba.as_raw(),
                );
                self.skin_preview = Some(ctx.load_texture(
                    format!("skin-preview-{}", now_ms()),
                    color,
                    egui::TextureOptions::NEAREST,
                ));
            }
        }
    }

    pub fn choose_skin(&mut self, ctx: &egui::Context) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Minecraft skin", &["png"])
            .pick_file()
        else {
            return;
        };
        self.apply_skin_path(ctx, path);
    }

    pub fn apply_skin_path(&mut self, ctx: &egui::Context, path: PathBuf) {
        let Ok(bytes) = std::fs::read(&path) else {
            self.toast("Could not open that file");
            return;
        };
        let Ok(img) = image::load_from_memory(&bytes) else {
            self.toast("That PNG is not a valid skin");
            return;
        };
        let rgba = img.to_rgba8();
        let (w, h) = rgba.dimensions();
        if w != 64 || (h != 64 && h != 32) {
            self.toast("Skin must be a 64x64 or 64x32 PNG");
            return;
        }
        let color =
            egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], rgba.as_raw());
        self.skin_preview = Some(ctx.load_texture(
            format!("skin-{}", now_ms()),
            color,
            egui::TextureOptions::NEAREST,
        ));
        self.config.skin_path = path.to_string_lossy().to_string();
        self.config.save();
        self.skin_msg = "Skin saved locally".into();
        if let Some(session) = self.session.clone() {
            if !session.access_token.is_empty() {
                self.skin_uploading = true;
                self.skin_msg = "Uploading skin to your Minecraft account...".into();
                let tx = self.skin_tx.clone();
                std::thread::spawn(move || {
                    let res = auth::upload_skin(&session.access_token, &bytes, false);
                    let _ = tx.send(SkinMsg::Uploaded(res));
                });
            } else {
                self.skin_msg = "Skin saved locally. Sign in to upload it to your account.".into();
            }
        } else {
            self.skin_msg = "Skin saved locally. Sign in to upload it to your account.".into();
        }
        self.toast("Skin updated");
    }

    pub fn clear_skin(&mut self) {
        self.config.skin_path.clear();
        self.config.save();
        self.skin_preview = None;
        self.skin_msg = "Local skin removed".into();
    }

    // -------------------------------------------------------------- polls --

    fn poll(&mut self) {
        while let Ok(msg) = self.login_rx.try_recv() {
            match msg {
                LoginMsg::Code(code, url) => {
                    self.login_code = Some((code.clone(), url.clone()));
                    self.open_url(&url);
                }
                LoginMsg::Done(session) => {
                    self.login_busy = false;
                    self.login_open = false;
                    self.login_code = None;
                    self.session = Some(session.clone());
                    self.sync_account(&session);
                    self.config.username = session.username.clone();
                    self.config.microsoft_uuid = session.uuid.clone();
                    self.config.access_token = session.access_token.clone();
                    self.config.save();
                    self.sync_friends_identity();
                    self.toast(format!("Signed in as {}", session.username));
                }
                LoginMsg::Failed(error) => {
                    self.login_busy = false;
                    self.login_error = error;
                }
            }
        }
        while let Ok(msg) = self.skin_rx.try_recv() {
            self.skin_uploading = false;
            match msg {
                SkinMsg::Uploaded(Ok(())) => {
                    self.skin_msg = "Skin uploaded to your Minecraft account".into();
                    self.toast("Skin uploaded");
                }
                SkinMsg::Uploaded(Err(e)) => {
                    self.skin_msg = format!("Upload failed: {}", e);
                    self.toast("Skin upload failed");
                }
            }
        }
        while let Ok(msg) = self.mods_rx.try_recv() {
            match msg {
                ModsMsg::Results(hits) => {
                    self.mods_results = hits;
                    self.mods_searching = false;
                    if self.mods_results.is_empty() {
                        self.mods_msg = "No mods found for this version".into();
                    }
                }
                ModsMsg::Installed(id, text) => {
                    self.mods_installing.remove(&id);
                    self.mods_msg = text.clone();
                    self.toast(text);
                    self.refresh_installed();
                }
                ModsMsg::InstallErr(id, error) => {
                    self.mods_installing.remove(&id);
                    self.mods_msg = format!("Install failed: {}", error);
                    self.toast("Mod install failed");
                }
                ModsMsg::Err(error) => {
                    self.mods_searching = false;
                    self.mods_msg = format!("Search failed: {}", error);
                }
            }
        }
        while let Ok(event) = self.friends_rx.try_recv() {
            match event {
                friends::FriendsEvent::MessageReceived {
                    sender_uuid,
                    sender_username,
                    content,
                    timestamp,
                } => {
                    let selected = self.friends.selected_friend_uuid.clone();
                    let msg = friends::Message {
                        id: 0,
                        sender_uuid: sender_uuid.clone(),
                        sender_username: sender_username.clone(),
                        receiver_uuid: self.friends.my_uuid.clone(),
                        content,
                        timestamp,
                    };
                    if selected.as_deref() == Some(sender_uuid.as_str()) {
                        self.friends.current_chat.push(msg);
                    } else {
                        self.friends.unread_notification = true;
                        self.friends.unread_from = Some(sender_uuid);
                        self.toast(format!("New message from {}", sender_username));
                    }
                }
                friends::FriendsEvent::FriendRequest {
                    from_uuid,
                    from_username,
                } => {
                    if !self.friends.pending_requests.iter().any(|p| p.from_uuid == from_uuid) {
                        self.friends.pending_requests.push(friends::PendingRequest {
                            from_uuid,
                            from_username,
                        });
                    }
                }
                friends::FriendsEvent::FriendAccepted { .. } => {
                    self.reload_friends();
                }
                friends::FriendsEvent::MessagesLoaded {
                    friend_uuid,
                    messages,
                } => {
                    if self.friends.selected_friend_uuid.as_deref() == Some(friend_uuid.as_str()) {
                        self.friends.current_chat = messages;
                    }
                }
                friends::FriendsEvent::FriendListLoaded { friends, pending } => {
                    self.friends.friends = friends;
                    self.friends.pending_requests = pending;
                }
                friends::FriendsEvent::Info(text) => {
                    self.friends_msg = text.clone();
                    self.toast(text);
                    self.reload_friends();
                }
                friends::FriendsEvent::Error(text) => {
                    self.friends_msg = text.clone();
                    self.toast(text);
                }
            }
        }
        self.poll_market();
        let uuid = market::clean_uuid(&self.friends.my_uuid);
        if !uuid.is_empty() {
            self.market.refresh(&uuid, self.time);
        }
        if let Some((_, left)) = &mut self.toast {
            *left -= 1.0 / 60.0;
        }
        if self.toast.as_ref().map(|t| t.1 <= 0.0).unwrap_or(false) {
            self.toast = None;
        }
    }

    fn discord_presence(&self) -> Option<discord::Presence> {
        if !self.config.discord_rpc {
            return None;
        }
        let inst = self.current();
        let state = match self.page {
            Page::Home => format!("{} · Minecraft {}", inst.name, inst.mc_version),
            Page::Instances => "Managing instances".to_string(),
            Page::Mods => "Browsing Modrinth mods".to_string(),
            Page::Cosmetics => format!("Locker · {}", inst.name),
            Page::Friends => "Chatting with friends".to_string(),
            Page::Market => "Marketplace".to_string(),
            Page::Bedrock => "Bedrock Edition".to_string(),
            Page::Settings => "Settings".to_string(),
        };
        Some(discord::Presence {
            details: "Noxil Client".to_string(),
            state,
            large_text: "Noxil Client".to_string(),
            start_ms: self.launch_started_ms,
            ..Default::default()
        })
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.time += ctx.input(|i| i.unstable_dt).min(0.1);
        self.poll();
        let presence = self.discord_presence();
        self.discord.update(
            self.config.discord_rpc,
            &self.config.discord_app_id,
            presence,
        );
        ui::draw(self, ctx);
        ctx.request_repaint_after(Duration::from_millis(16));
    }
}

fn main() -> eframe::Result<()> {
    let icon = image::load_from_memory(include_bytes!("../assets/noxil-launcher.png"))
        .ok()
        .map(|image| {
            let rgba = image.to_rgba8();
            let (width, height) = rgba.dimensions();
            egui::IconData {
                rgba: rgba.into_raw(),
                width,
                height,
            }
        });
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([1240.0, 760.0])
        .with_min_inner_size([1040.0, 640.0])
        .with_decorations(false)
        .with_transparent(true)
        .with_title("Noxil Launcher");
    if let Some(icon) = icon {
        viewport = viewport.with_icon(Arc::new(icon));
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "Noxil Launcher",
        options,
        Box::new(|cc| Ok(Box::new(App::new(cc)))),
    )
}

// Silence unused import warnings for helpers the UI uses later.
#[allow(dead_code)]
fn _unused(_: Color32, _: Rect, _: Rounding, _: Stroke, _: Vec2) {}
