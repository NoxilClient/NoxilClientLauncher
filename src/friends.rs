//! Friends and Chat state for the Noxil Client launcher.
//!
//! HTTP calls live in `http.rs`; real-time events arrive through Socket.IO.
//! The UI thread never touches the socket directly: a background thread owns
//! the client and forwards events to the UI over an mpsc channel, and reads
//! outgoing messages from a second channel.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::mpsc::{Receiver, Sender};
use std::sync::Mutex;

/// Server used when the user has not configured another one.
pub const DEFAULT_BACKEND: &str = "https://minecraft-backend-feej.onrender.com";

/// Backend chosen in Settings (empty = DEFAULT_BACKEND). It is a global
/// because the Socket.IO thread and the HTTP helpers must use the same host.
static BACKEND_URL: Mutex<String> = Mutex::new(String::new());

pub fn normalize_backend(url: &str) -> String {
    let trimmed = url.trim().trim_end_matches('/');
    if trimmed.is_empty() {
        DEFAULT_BACKEND.to_string()
    } else {
        trimmed.to_string()
    }
}

pub fn set_backend(url: &str) {
    let mut slot = BACKEND_URL.lock().unwrap_or_else(|e| e.into_inner());
    *slot = normalize_backend(url);
}

pub fn backend() -> String {
    let slot = BACKEND_URL.lock().unwrap_or_else(|e| e.into_inner());
    if slot.is_empty() {
        DEFAULT_BACKEND.to_string()
    } else {
        slot.clone()
    }
}

/// Joins the configured backend with an API path.
pub fn url(path: &str) -> String {
    format!("{}{}", backend(), path)
}

/// Struttura dati per un amico
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Friend {
    pub uuid: String, // UUID senza trattini
    pub username: String,
    pub online: bool,
}

/// Struttura per la richiesta in sospeso
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PendingRequest {
    pub from_uuid: String,
    pub from_username: String,
}

/// Struttura messaggio chat
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Message {
    pub id: usize,
    pub sender_uuid: String,
    pub sender_username: String,
    pub receiver_uuid: String,
    pub content: String,
    pub timestamp: String,
}

/// Stato globale per lo schermo amici/chat
#[derive(Clone, Debug)]
pub struct FriendsState {
    /// UUID e username dell'utente corrente
    pub my_uuid: String,
    pub my_username: String,

    /// Lista amici
    pub friends: Vec<Friend>,
    /// Richieste in sospeso
    pub pending_requests: Vec<PendingRequest>,
    /// Cronologia chat corrente (con cui sto parlando)
    pub current_chat: Vec<Message>,
    /// UUID dell'amico selezionato
    pub selected_friend_uuid: Option<String>,
    /// Input per aggiungere amico
    pub add_friend_input: String,
    /// Messaggio da inviare
    pub chat_input: String,
    /// Flag se stiamo mostrando una notifica di nuovo messaggio
    pub unread_notification: bool,
    /// UUID dell'ultimo mittente non letto
    pub unread_from: Option<String>,
}

impl FriendsState {
    pub fn new(my_uuid: String, my_username: String) -> Self {
        FriendsState {
            my_uuid,
            my_username,
            friends: Vec::new(),
            pending_requests: Vec::new(),
            current_chat: Vec::new(),
            selected_friend_uuid: None,
            add_friend_input: String::new(),
            chat_input: String::new(),
            unread_notification: false,
            unread_from: None,
        }
    }

    /// Aggiunge un messaggio alla chat e gestisce la notifica "non letto"
    pub fn add_message(&mut self, msg: Message, from_uuid: &str) {
        let is_selected = self
            .selected_friend_uuid
            .as_ref()
            .map_or(false, |u| u == from_uuid);

        // Aggiungi alla chat corrente se è la chat giusta
        if is_selected {
            self.current_chat.push(msg.clone());
        }

        // Se il messaggio non proviene da noi e non è la chat attiva, mostra notifica
        if msg.sender_uuid != self.my_uuid && !is_selected {
            self.unread_notification = true;
            self.unread_from = Some(from_uuid.to_string());
        }
    }

    /// Reset della notifica quando si apre la chat
    pub fn reset_unread(&mut self) {
        self.unread_notification = false;
        self.unread_from = None;
    }
}

/// Risolve l'URL dell'avatar per un UUID (usando mc-heads.net)
pub fn avatar_url(uuid: &str) -> String {
    format!("https://mc-heads.net/avatar/{}", uuid)
}

/// Eventi che il thread Socket.IO invia alla UI
#[derive(Clone, Debug)]
pub enum FriendsEvent {
    MessageReceived {
        sender_uuid: String,
        sender_username: String,
        content: String,
        timestamp: String,
    },
    FriendRequest {
        from_uuid: String,
        from_username: String,
    },
    FriendAccepted {
        by_uuid: String,
        by_username: String,
    },
    MessagesLoaded {
        friend_uuid: String,
        messages: Vec<Message>,
    },
    FriendListLoaded {
        friends: Vec<Friend>,
        pending: Vec<PendingRequest>,
    },
    Info(String),
    Error(String),
}

/// Messaggio in uscita: la UI lo mette nel canale, il thread socket lo emette.
#[derive(Clone, Debug)]
pub struct OutgoingMessage {
    pub receiver_uuid: String,
    pub content: String,
}

/// Command sent to the background Socket.IO thread.
#[derive(Clone, Debug)]
pub enum ChatCommand {
    Send(OutgoingMessage),
    Stop,
}

fn text_value(payload: &rust_socketio::Payload) -> Option<&Value> {
    match payload {
        rust_socketio::Payload::Text(values) => values.first(),
        _ => None,
    }
}

fn get_str<'a>(value: &'a Value, keys: &[&str]) -> Option<&'a str> {
    keys.iter()
        .find_map(|k| value.get(*k).and_then(Value::as_str))
}

/// Legge la risposta del backend per lista amici e richieste in sospeso.
/// Il formato esatto del server non è garantito, quindi si accettano
/// chiavi alternative e si degrada senza panic.
pub fn parse_friend_list(value: &Value) -> (Vec<Friend>, Vec<PendingRequest>) {
    let mut friends = Vec::new();
    let mut pending = Vec::new();

    let friends_arr = value
        .get("friends")
        .and_then(Value::as_array)
        .or_else(|| value.as_array());
    if let Some(arr) = friends_arr {
        for item in arr {
            let uuid = get_str(item, &["uuid", "id", "friendUuid"]).unwrap_or_default();
            let username =
                get_str(item, &["username", "name", "friendUsername"]).unwrap_or_default();
            if uuid.is_empty() || username.is_empty() {
                continue;
            }
            let online = item.get("online").and_then(Value::as_bool).unwrap_or(false);
            friends.push(Friend {
                uuid: uuid.replace('-', ""),
                username: username.to_string(),
                online,
            });
        }
    }

    if let Some(arr) = value.get("pendingRequests").and_then(Value::as_array) {
        for item in arr {
            let from_uuid = get_str(item, &["fromUuid", "uuid", "from"]).unwrap_or_default();
            let from_username =
                get_str(item, &["fromUsername", "username", "from"]).unwrap_or_default();
            if from_uuid.is_empty() {
                continue;
            }
            pending.push(PendingRequest {
                from_uuid: from_uuid.replace('-', ""),
                from_username: from_username.to_string(),
            });
        }
    }

    (friends, pending)
}

/// Legge la cronologia messaggi dal backend (array o { messages: [...] }).
pub fn parse_messages(value: &Value) -> Vec<Message> {
    let arr = value
        .as_array()
        .or_else(|| value.get("messages").and_then(Value::as_array));
    let mut out = Vec::new();
    if let Some(arr) = arr {
        for (index, item) in arr.iter().enumerate() {
            let sender_uuid = get_str(item, &["senderUuid", "sender_uuid", "fromUuid", "sender"])
                .unwrap_or_default();
            let sender_username =
                get_str(item, &["senderUsername", "sender_username", "fromUsername"])
                    .unwrap_or_default();
            let receiver_uuid =
                get_str(item, &["receiverUuid", "receiver_uuid", "toUuid"]).unwrap_or_default();
            let content = get_str(item, &["content", "text", "message"]).unwrap_or_default();
            let timestamp = get_str(item, &["timestamp", "createdAt", "time"]).unwrap_or_default();
            let id = item
                .get("id")
                .and_then(Value::as_u64)
                .map(|v| v as usize)
                .unwrap_or(index);
            if content.is_empty() {
                continue;
            }
            out.push(Message {
                id,
                sender_uuid: sender_uuid.replace('-', ""),
                sender_username: sender_username.to_string(),
                receiver_uuid: receiver_uuid.replace('-', ""),
                content: content.to_string(),
                timestamp: timestamp.to_string(),
            });
        }
    }
    out
}

/// Invia un messaggio tramite Socket.IO
pub fn send_message(
    client: &rust_socketio::client::Client,
    receiver_uuid: &str,
    content: &str,
    my_uuid: &str,
    my_username: &str,
) -> Result<(), String> {
    let payload = serde_json::json!({
        "receiverUuid": receiver_uuid,
        "content": content,
        "myUuid": my_uuid,
        "myUsername": my_username
    });
    client
        .emit("send_message", payload)
        .map_err(|e| format!("socket emit error: {}", e))
}

/// Thread Socket.IO: si connette, registra i listener e inoltra gli eventi.
/// Gira finché il canale `outgoing` è aperto.
pub fn run_socket(
    username: String,
    uuid: String,
    tx: Sender<FriendsEvent>,
    outgoing: Receiver<ChatCommand>,
) {
    // on_any cattura OGNI evento: i nomi esatti usati dal backend non sono
    // documentati, quindi si normalizza il nome e si instrada per parole chiave.
    //
    // La connessione viene ritentata all'infinito: il backend gratuito va in
    // sleep e impiega ~30s a risvegliarsi, e finché il socket non è aperto il
    // server non conosce l'account (registrazione in `rememberUser`).
    let mut delay = 3u64;
    let mut attempt = 0usize;
    let client = loop {
        let tx_any = tx.clone();
        let auth_uuid = uuid.clone();
        let auth_username = username.clone();
        let endpoint = backend();
        let built = rust_socketio::ClientBuilder::new(endpoint)
            .namespace("/")
            .auth(serde_json::json!({ "uuid": auth_uuid, "username": auth_username }))
            .on_any(move |event, payload: rust_socketio::Payload, _| {
                let name = event.to_string().to_lowercase().replace(['-', ' '], "_");
                let Some(v) = text_value(&payload) else {
                    return;
                };
                if name.contains("message") && !name.contains("request") {
                    let sender_uuid =
                        get_str(v, &["senderUuid", "sender_uuid", "fromUuid"]).unwrap_or_default();
                    let sender_username =
                        get_str(v, &["senderUsername", "sender_username", "fromUsername"])
                            .unwrap_or_default();
                    let content = get_str(v, &["content", "text", "message"]).unwrap_or_default();
                    let timestamp =
                        get_str(v, &["timestamp", "createdAt", "time"]).unwrap_or_default();
                    if !content.is_empty() {
                        let _ = tx_any.send(FriendsEvent::MessageReceived {
                            sender_uuid: sender_uuid.replace('-', ""),
                            sender_username: sender_username.to_string(),
                            content: content.to_string(),
                            timestamp: timestamp.to_string(),
                        });
                    }
                } else if name.contains("request") {
                    let from_uuid =
                        get_str(v, &["fromUuid", "uuid", "senderUuid"]).unwrap_or_default();
                    let from_username = get_str(v, &["fromUsername", "username", "senderUsername"])
                        .unwrap_or_default();
                    if !from_uuid.is_empty() {
                        let _ = tx_any.send(FriendsEvent::FriendRequest {
                            from_uuid: from_uuid.replace('-', ""),
                            from_username: from_username.to_string(),
                        });
                    }
                } else if name.contains("accept") {
                    let by_uuid = get_str(v, &["byUuid", "uuid", "friendUuid", "fromUuid"])
                        .unwrap_or_default();
                    let by_username = get_str(
                        v,
                        &["byUsername", "username", "friendUsername", "fromUsername"],
                    )
                    .unwrap_or_default();
                    if !by_uuid.is_empty() {
                        let _ = tx_any.send(FriendsEvent::FriendAccepted {
                            by_uuid: by_uuid.replace('-', ""),
                            by_username: by_username.to_string(),
                        });
                    }
                }
            })
            .connect();
        match built {
            Ok(client) => {
                if attempt > 0 {
                    let _ = tx.send(FriendsEvent::Info("Friends server connected".into()));
                }
                // The server registers the account as soon as the socket is
                // open; pull the fresh list so the page is never stale.
                if let Ok(value) = crate::http::get_friends(&uuid) {
                    let (friends, pending) = parse_friend_list(&value);
                    let _ = tx.send(FriendsEvent::FriendListLoaded { friends, pending });
                }
                break client;
            }
            Err(error) => {
                if attempt == 0 {
                    let _ = tx.send(FriendsEvent::Error(format!("Socket.IO: {}", error)));
                }
                attempt += 1;
                if tx
                    .send(FriendsEvent::Info(format!(
                        "Reconnecting to the friends server in {}s",
                        delay
                    )))
                    .is_err()
                {
                    return;
                }
                std::thread::sleep(std::time::Duration::from_secs(delay));
                delay = (delay * 2).min(30);
            }
        }
    };

    // Emette i messaggi che la UI mette nel canale.
    while let Ok(command) = outgoing.recv() {
        match command {
            ChatCommand::Send(msg) => {
                let _ = send_message(&client, &msg.receiver_uuid, &msg.content, &uuid, &username);
            }
            ChatCommand::Stop => {
                let _ = client.disconnect();
                break;
            }
        }
    }
}
