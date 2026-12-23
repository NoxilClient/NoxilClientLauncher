use crate::paths;
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;
use std::time::Duration;

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(60))
        .user_agent("GlacierClient/1.0 (NOXIL CLIENT)")
        .build()
}

fn describe(error: ureq::Error) -> String {
    match error {
        ureq::Error::Status(code, response) => {
            let body = response.into_string().unwrap_or_default();
            format!("HTTP {}: {}", code, truncate(&body, 300))
        }
        ureq::Error::Transport(t) => format!("network error: {}", t),
    }
}

fn truncate(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_string();
    }
    text.chars().take(max).collect::<String>() + "..."
}

/// GET testuale
pub fn get_text(url: &str) -> Result<String, String> {
    agent()
        .get(url)
        .call()
        .map_err(describe)?
        .into_string()
        .map_err(|e| format!("read body: {}", e))
}

/// GET testuale con header personalizzati
pub fn get_text_with_headers(url: &str, headers: &[(&str, &str)]) -> Result<String, String> {
    let mut request = agent().get(url);
    for (key, value) in headers {
        request = request.set(key, value);
    }
    request
        .call()
        .map_err(describe)?
        .into_string()
        .map_err(|e| format!("read body: {}", e))
}

/// GET bytes
pub fn get_bytes(url: &str) -> Result<Vec<u8>, String> {
    let mut reader = agent().get(url).call().map_err(describe)?.into_reader();
    let mut out = Vec::new();
    reader
        .read_to_end(&mut out)
        .map_err(|e| format!("read body: {}", e))?;
    Ok(out)
}

/// GET JSON
pub fn get_json<T: DeserializeOwned>(url: &str) -> Result<T, String> {
    agent()
        .get(url)
        .call()
        .map_err(describe)?
        .into_json::<T>()
        .map_err(|e| format!("parse JSON: {}", e))
}

/// POST form
pub fn post_form(url: &str, form: &[(&str, &str)]) -> Result<String, String> {
    let body = form
        .iter()
        .map(|(k, v)| format!("{}={}", urlencoding::encode(k), urlencoding::encode(v)))
        .collect::<Vec<_>>()
        .join("&");
    agent()
        .post(url)
        .set("Content-Type", "application/x-www-form-urlencoded")
        .send_string(&body)
        .map_err(describe)?
        .into_string()
        .map_err(|e| format!("read body: {}", e))
}

/// POST JSON with optional headers
pub fn post_json(
    url: &str,
    body: &str,
    headers: Option<&[(&str, &str)]>,
) -> Result<String, String> {
    let mut request = agent().post(url).set("Content-Type", "application/json");
    if let Some(hdrs) = headers {
        for (key, value) in hdrs {
            request = request.set(key, value);
        }
    }
    request
        .send_string(body)
        .map_err(describe)?
        .into_string()
        .map_err(|e| format!("read body: {}", e))
}

/// POST JSON con Bearer token
pub fn post_json_bearer(url: &str, token: &str, body: &str) -> Result<String, String> {
    post_json(
        url,
        body,
        Some(&[("Authorization", &format!("Bearer {}", token))]),
    )
}

/// PUT JSON con Bearer token
pub fn put_json_bearer(url: &str, token: &str, body: &str) -> Result<String, String> {
    let mut request = agent()
        .put(url)
        .set("Content-Type", "application/json")
        .set("Authorization", &format!("Bearer {}", token));
    request = request.set("Content-Type", "application/json");
    request
        .send_string(body)
        .map_err(describe)?
        .into_string()
        .map_err(|e| format!("read body: {}", e))
}

/// DELETE con Bearer token
pub fn delete_bearer(url: &str, token: &str) -> Result<String, String> {
    agent()
        .delete(url)
        .set("Authorization", &format!("Bearer {}", token))
        .call()
        .map_err(describe)?
        .into_string()
        .map_err(|e| format!("read body: {}", e))
}

/// Minimal multipart/form-data implementation
pub fn post_multipart_bearer(
    url: &str,
    token: &str,
    fields: &[(&str, String)],
    file_field: &str,
    filename: &str,
    mime: &str,
    bytes: &[u8],
) -> Result<String, String> {
    let boundary = format!("----NoxilBoundary{}", std::process::id());
    let mut body = Vec::new();
    for (name, value) in fields {
        body.extend_from_slice(
            format!(
                "--{}\r\nContent-Disposition: form-data; name=\"{}\"\r\n\r\n{}\r\n",
                boundary, name, value
            )
            .as_bytes(),
        );
    }
    body.extend_from_slice(
        format!(
            "--{}\r\nContent-Disposition: form-data; name=\"{}\"; filename=\"{}\"\r\nContent-Type: {}\r\n\r\n",
            boundary, file_field, filename, mime
        )
        .as_bytes(),
    );
    body.extend_from_slice(bytes);
    body.extend_from_slice(format!("\r\n--{}--\r\n", boundary).as_bytes());

    let content_type = format!("multipart/form-data; boundary={}", boundary);
    agent()
        .post(url)
        .set("Authorization", &format!("Bearer {}", token))
        .set("Content-Type", &content_type)
        .send_bytes(&body)
        .map_err(describe)?
        .into_string()
        .map_err(|e| format!("read body: {}", e))
}

/// Download a file from a URL with progress callback
pub fn download<F: FnMut(u64, u64)>(
    url: &str,
    destination: &Path,
    mut progress: F,
) -> Result<(), String> {
    paths::ensure_parent(destination);
    let response = agent().get(url).call().map_err(describe)?;
    let total = response
        .header("Content-Length")
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(0);
    let mut reader = response.into_reader();
    let mut file = File::create(destination).map_err(|e| format!("create file: {}", e))?;
    let mut buffer = [0u8; 64 * 1024];
    let mut done = 0u64;
    loop {
        let read = reader
            .read(&mut buffer)
            .map_err(|e| format!("read body: {}", e))?;
        if read == 0 {
            break;
        }
        file.write_all(&buffer[..read])
            .map_err(|e| format!("write file: {}", e))?;
        done += read as u64;
        progress(done, total);
    }
    file.flush().map_err(|e| format!("flush file: {}", e))?;
    Ok(())
}

/// === FUNZIONI AMICI E CHAT ===

/// Ottiene lista amici e richieste in sospeso
pub fn get_friends(my_uuid: &str) -> Result<Value, String> {
    let url = crate::friends::url(&format!("/friends/{}", my_uuid));
    get_json::<Value>(&url).map_err(|e| format!("get friends: {}", e))
}

/// Invia richiesta di amicizia
pub fn post_friend_request(
    from_uuid: &str,
    from_username: &str,
    to_username: &str,
) -> Result<String, String> {
    let url = crate::friends::url("/friends/request");
    let body = serde_json::json!({
        "fromUuid": from_uuid,
        "fromUsername": from_username,
        "toUsername": to_username
    });
    post_json(
        &url,
        &body.to_string(),
        Some(&[("Content-Type", "application/json")]),
    )
    .map_err(|e| format!("post friend request: {}", e))
}

/// Accetta richiesta di amicizia
pub fn post_friend_accept(
    my_uuid: &str,
    my_username: &str,
    friend_uuid: &str,
) -> Result<String, String> {
    let url = crate::friends::url("/friends/accept");
    let body = serde_json::json!({
        "myUuid": my_uuid,
        "myUsername": my_username,
        "friendUuid": friend_uuid
    });
    post_json(
        &url,
        &body.to_string(),
        Some(&[("Content-Type", "application/json")]),
    )
    .map_err(|e| format!("post friend accept: {}", e))
}

/// Carica cronologia chat con un amico
pub fn get_messages(my_uuid: &str, friend_uuid: &str) -> Result<Value, String> {
    let url = crate::friends::url(&format!("/messages/{}/{}", my_uuid, friend_uuid));
    get_json::<Value>(&url).map_err(|e| format!("get messages: {}", e))
}
