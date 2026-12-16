use crate::http;
use serde::Deserialize;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// Public Azure application with the device-code flow enabled and the
/// XboxLive scopes approved (no client secret is involved).
pub const CLIENT_ID: &str = "499c8d36-be2a-4231-9ebd-ef291b7bb64c";
const DEVICE_URL: &str = "https://login.microsoftonline.com/consumers/oauth2/v2.0/devicecode";
const TOKEN_URL: &str = "https://login.microsoftonline.com/consumers/oauth2/v2.0/token";
const SCOPE: &str = "XboxLive.signin offline_access";

#[derive(Clone, Debug, Default)]
pub struct Session {
    pub access_token: String,
    /// Microsoft refresh token, kept so the launcher can renew the Minecraft
    /// session after the access token expires (~24 hours).
    pub refresh_token: String,
    /// Unix timestamp (seconds) at which `access_token` stops working.
    pub expires_at: u64,
    pub uuid: String,
    pub username: String,
    pub skin_url: String,
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Builds a full Minecraft session from a Microsoft token response, keeping
/// the refresh token and the expiry so the login can be renewed later.
fn session_from_token(token: &serde_json::Value) -> Result<Session, String> {
    let ms_access = token
        .get("access_token")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "token response: access_token mancante".to_string())?;
    let mut session = complete_login(ms_access)?;
    session.refresh_token = token
        .get("refresh_token")
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string();
    let expires_in = token
        .get("expires_in")
        .and_then(|v| v.as_u64())
        .unwrap_or(86_400);
    session.expires_at = now_secs() + expires_in;
    Ok(session)
}

/// True when the Minecraft services still accept `token`. Starting the game
/// with a dead token would join as an invalid session (no skin, kicked from
/// online servers), so the launcher checks before playing.
pub fn token_valid(token: &str) -> bool {
    if token.trim().is_empty() {
        return false;
    }
    http::get_text_with_headers(
        "https://api.minecraftservices.com/minecraft/profile",
        &[("Authorization", &format!("Bearer {}", token))],
    )
    .is_ok()
}

/// True when the access token is close to expiry and should be renewed.
pub fn needs_refresh(session: &Session) -> bool {
    if session.access_token.is_empty() {
        return false;
    }
    if session.expires_at == 0 {
        // Session saved by an older launcher that did not record the expiry.
        return true;
    }
    now_secs() + 300 >= session.expires_at
}

/// Renews an expired Minecraft session from the stored Microsoft refresh token.
pub fn refresh(refresh_token: &str) -> Result<Session, String> {
    let body = http::post_form(
        TOKEN_URL,
        &[
            ("grant_type", "refresh_token"),
            ("refresh_token", refresh_token),
            ("client_id", CLIENT_ID),
            ("scope", SCOPE),
        ],
    )
    .map_err(|e| friendly(&e))?;
    let token: serde_json::Value =
        serde_json::from_str(&body).map_err(|e| format!("token response: {}", e))?;
    if token.get("error").is_some() {
        let code = token
            .get("error")
            .and_then(|v| v.as_str())
            .unwrap_or("refresh_failed");
        if code == "invalid_grant" {
            return Err("Sign-in expired. Sign in again.".into());
        }
        return Err(friendly(code));
    }
    let mut session = session_from_token(&token)?;
    if session.refresh_token.is_empty() {
        session.refresh_token = refresh_token.to_string();
    }
    Ok(session)
}

#[derive(Debug)]
pub struct DeviceFlow {
    pub verification_url: String,
    pub user_code: String,
    device_code: String,
    interval: Duration,
    expires: Instant,
    next_poll: Instant,
}

#[derive(Clone, Debug)]
pub enum PollResult {
    Pending,
    Success(Session),
    Failed(String),
}

#[derive(Debug, Deserialize)]
struct DeviceStart {
    user_code: String,
    device_code: String,
    #[serde(alias = "verification_uri")]
    verification_url: String,
    #[serde(default = "default_expiry")]
    expires_in: u64,
    #[serde(default = "default_interval")]
    interval: u64,
}

fn default_expiry() -> u64 {
    900
}
fn default_interval() -> u64 {
    5
}

impl DeviceFlow {
    pub fn start() -> Result<Self, String> {
        let body = http::post_form(DEVICE_URL, &[("client_id", CLIENT_ID), ("scope", SCOPE)])
            .map_err(|e| friendly(&e))?;
        let start: DeviceStart =
            serde_json::from_str(&body).map_err(|e| format!("device code response: {}", e))?;
        Ok(Self {
            verification_url: start.verification_url,
            user_code: start.user_code,
            device_code: start.device_code,
            interval: Duration::from_secs(start.interval.max(3)),
            expires: Instant::now() + Duration::from_secs(start.expires_in),
            next_poll: Instant::now(),
        })
    }

    pub fn poll(&mut self) -> PollResult {
        if Instant::now() >= self.expires {
            return PollResult::Failed("The code expired. Try signing in again.".into());
        }
        if Instant::now() < self.next_poll {
            return PollResult::Pending;
        }
        self.next_poll = Instant::now() + self.interval;

        let body = match http::post_form(
            TOKEN_URL,
            &[
                ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
                ("device_code", &self.device_code),
                ("client_id", CLIENT_ID),
            ],
        ) {
            Ok(body) => body,
            Err(error) => {
                if error.contains("authorization_pending") {
                    return PollResult::Pending;
                }
                if error.contains("slow_down") {
                    self.next_poll = Instant::now() + self.interval + Duration::from_secs(2);
                    return PollResult::Pending;
                }
                if error.contains("expired_token") {
                    return PollResult::Failed("The code expired. Try signing in again.".into());
                }
                if error.contains("authorization_declined") || error.contains("access_denied") {
                    return PollResult::Failed("Sign-in was declined in the browser.".into());
                }
                return PollResult::Failed(friendly(&error));
            }
        };

        let token: serde_json::Value = match serde_json::from_str(&body) {
            Ok(value) => value,
            Err(e) => return PollResult::Failed(format!("token response: {}", e)),
        };
        if token.get("access_token").and_then(|v| v.as_str()).is_none() {
            return PollResult::Pending;
        }

        match session_from_token(&token) {
            Ok(session) => PollResult::Success(session),
            Err(error) => PollResult::Failed(error),
        }
    }
}

/// Turns raw Microsoft/Xbox errors into a short sentence a player can act on.
fn friendly(error: &str) -> String {
    if error.contains("2148916233") {
        return "This Microsoft account has no Xbox profile yet. Create one at xbox.com, then retry.".into();
    }
    if error.contains("2148916235") {
        return "Xbox Live is not available in this account's country.".into();
    }
    if error.contains("2148916238") {
        return "This is a child account: an adult must add it to a Microsoft family first.".into();
    }
    if error.contains("invalid_client") {
        return "Microsoft rejected the sign-in app registration.".into();
    }
    if error.contains("network") {
        return format!("Network problem: {}", error);
    }
    error.to_string()
}

fn xbox_user_token(ms_access: &str) -> Result<String, String> {
    // Azure AD access tokens must be delegated with the `d=` prefix before
    // Xbox Live will accept them.
    let body = serde_json::json!({
        "Properties": {
            "AuthMethod": "RPS",
            "SiteName": "user.auth.xboxlive.com",
            "RpsTicket": format!("d={}", ms_access)
        },
        "RelyingParty": "http://auth.xboxlive.com",
        "TokenType": "JWT"
    })
    .to_string();
    let response = http::post_json(
        "https://user.auth.xboxlive.com/user/authenticate",
        &body,
        Some(&[("x-xbl-contract-version", "1")]),
    )
    .map_err(|e| friendly(&e))?;
    let json: serde_json::Value =
        serde_json::from_str(&response).map_err(|e| format!("Xbox auth response: {}", e))?;
    json.get("Token")
        .and_then(|v| v.as_str())
        .map(str::to_string)
        .ok_or_else(|| "Xbox auth: missing token".to_string())
}

fn xsts_token(xbox_token: &str) -> Result<(String, String), String> {
    let body = serde_json::json!({
        "Properties": {
            "SandboxId": "RETAIL",
            "UserTokens": [xbox_token]
        },
        "RelyingParty": "rp://api.minecraftservices.com/",
        "TokenType": "JWT"
    })
    .to_string();
    let response = http::post_json(
        "https://xsts.auth.xboxlive.com/xsts/authorize",
        &body,
        Some(&[("x-xbl-contract-version", "3")]),
    )
    .map_err(|e| friendly(&e))?;
    let json: serde_json::Value =
        serde_json::from_str(&response).map_err(|e| format!("XSTS response: {}", e))?;
    let token = json
        .get("Token")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "XSTS: missing token".to_string())?
        .to_string();
    let userhash = json
        .get("DisplayClaims")
        .and_then(|v| v.get("xui"))
        .and_then(|v| v.get(0))
        .and_then(|v| v.get("uhs"))
        .and_then(|v| v.as_str())
        .ok_or_else(|| "XSTS: missing user hash".to_string())?
        .to_string();
    Ok((token, userhash))
}

fn minecraft_token(xsts: &str, userhash: &str) -> Result<String, String> {
    let body = serde_json::json!({
        "identityToken": format!("XBL3.0 x={};{}", userhash, xsts),
        "ensureLegacyInstall": false
    })
    .to_string();
    let response = http::post_json(
        "https://api.minecraftservices.com/authentication/login_with_xbox",
        &body,
        Some(&[]),
    )
    .map_err(|e| friendly(&e))?;
    let json: serde_json::Value =
        serde_json::from_str(&response).map_err(|e| format!("Minecraft auth response: {}", e))?;
    json.get("access_token")
        .and_then(|v| v.as_str())
        .map(str::to_string)
        .ok_or_else(|| "Minecraft auth: missing token".to_string())
}

fn profile(token: &str) -> Result<(String, String, String), String> {
    let body = http::get_text_with_headers(
        "https://api.minecraftservices.com/minecraft/profile",
        &[("Authorization", &format!("Bearer {}", token))],
    )
    .map_err(|e| {
        if e.contains("404") {
            "This account does not own Minecraft: Java Edition.".to_string()
        } else {
            friendly(&e)
        }
    })?;
    let json: serde_json::Value =
        serde_json::from_str(&body).map_err(|e| format!("profile response: {}", e))?;
    let uuid = json
        .get("id")
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string();
    let username = json
        .get("name")
        .and_then(|v| v.as_str())
        .unwrap_or("Player")
        .to_string();
    let skin_url = json
        .get("skins")
        .and_then(|v| v.as_array())
        .and_then(|list| list.first())
        .and_then(|skin| skin.get("url"))
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string();
    Ok((uuid, username, skin_url))
}

/// The skin the account wears right now, read from Mojang's public APIs so a
/// skin changed in game or on minecraft.net shows up without signing in again.
/// Works for every premium name, even when the stored token has expired.
pub fn live_skin(username: &str) -> Result<(String, String), String> {
    let name = username.trim();
    if name.is_empty() {
        return Err("no username".into());
    }
    let lookup = http::get_text(&format!(
        "https://api.mojang.com/users/profiles/minecraft/{}",
        urlencoding::encode(name)
    ))?;
    let lookup: serde_json::Value =
        serde_json::from_str(&lookup).map_err(|e| format!("lookup: {}", e))?;
    let id = lookup
        .get("id")
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string();
    let shown = lookup
        .get("name")
        .and_then(|v| v.as_str())
        .unwrap_or(name)
        .to_string();
    if id.is_empty() {
        return Err("profile not found".into());
    }
    let profile = http::get_text(&format!(
        "https://sessionserver.mojang.com/session/minecraft/profile/{}",
        urlencoding::encode(&id)
    ))?;
    let profile: serde_json::Value =
        serde_json::from_str(&profile).map_err(|e| format!("profile: {}", e))?;
    let encoded = profile
        .get("properties")
        .and_then(|v| v.as_array())
        .and_then(|list| {
            list.iter()
                .find(|p| p.get("name").and_then(|n| n.as_str()) == Some("textures"))
        })
        .and_then(|p| p.get("value"))
        .and_then(|v| v.as_str())
        .ok_or_else(|| "no skin uploaded".to_string())?;
    let decoded = b64_decode(encoded).ok_or_else(|| "bad skin data".to_string())?;
    let decoded = String::from_utf8(decoded).map_err(|e| format!("skin data: {}", e))?;
    let textures: serde_json::Value =
        serde_json::from_str(&decoded).map_err(|e| format!("textures: {}", e))?;
    let url = textures
        .get("textures")
        .and_then(|t| t.get("SKIN"))
        .and_then(|s| s.get("url"))
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string();
    Ok((shown, url))
}

/// Standard base64, used for the textures property above.
fn b64_decode(input: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(input.len() * 3 / 4);
    let mut buffer = 0u32;
    let mut bits = 0u32;
    for ch in input.bytes() {
        if ch == b'=' {
            break;
        }
        let value = match ch {
            b'A'..=b'Z' => ch - b'A',
            b'a'..=b'z' => ch - b'a' + 26,
            b'0'..=b'9' => ch - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            _ => continue,
        };
        buffer = (buffer << 6) | value as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(((buffer >> bits) & 0xff) as u8);
        }
    }
    Some(out)
}

/// Uploads `bytes` as the current skin of the signed-in Minecraft account.
/// This is Mojang's official endpoint, so the change shows up in game, on
/// minecraft.net and on sites like NameMC, not just inside the launcher.
pub fn upload_skin(token: &str, bytes: &[u8], slim: bool) -> Result<(), String> {
    let variant = if slim { "slim" } else { "classic" };
    http::post_multipart_bearer(
        "https://api.minecraftservices.com/minecraft/profile/skins",
        token,
        &[("variant", variant.to_string())],
        "file",
        "skin.png",
        "image/png",
        bytes,
    )
    .map(|_| ())
    .map_err(|error| {
        if error.contains("HTTP 401") || error.contains("HTTP 403") {
            "Minecraft rejected the session. Sign in again.".to_string()
        } else {
            error
        }
    })
}

pub fn complete_login(ms_access: &str) -> Result<Session, String> {
    let xbox = xbox_user_token(ms_access)?;
    let (xsts, userhash) = xsts_token(&xbox)?;
    let access_token = minecraft_token(&xsts, &userhash)?;
    let (uuid, username, skin_url) = profile(&access_token)?;
    Ok(Session {
        access_token,
        refresh_token: String::new(),
        expires_at: 0,
        uuid,
        username,
        skin_url,
    })
}
