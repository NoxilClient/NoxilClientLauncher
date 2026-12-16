//! Probe: connects two fake users over Socket.IO, listens to every event
//! with `on_any`, then fires a friend request over HTTP and prints whatever
//! the backend emits. Run with:
//!   cargo run --example socket_probe

use rust_socketio::{ClientBuilder, Payload};
use std::time::Duration;

const BACKEND: &str = "https://minecraft-backend-feej.onrender.com";
const A_UUID: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const A_NAME: &str = "testfrom";
const B_UUID: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const B_NAME: &str = "testto";

fn main() {
    // User B: target of the request.
    let b = ClientBuilder::new(BACKEND)
        .namespace("/")
        .auth(serde_json::json!({ "uuid": B_UUID, "username": B_NAME }))
        .on_any(|event, payload, _| {
            println!("[B] event={} payload={:?}", event, payload);
        })
        .connect();
    match &b {
        Ok(_) => println!("B connected"),
        Err(e) => println!("B connect error: {}", e),
    }

    // User A: sender, we listen to everything it receives.
    let a = ClientBuilder::new(BACKEND)
        .namespace("/")
        .auth(serde_json::json!({ "uuid": A_UUID, "username": A_NAME }))
        .on_any(|event, payload, _| {
            println!("[A] event={} payload={:?}", event, payload);
        })
        .connect();
    match &a {
        Ok(_) => println!("A connected"),
        Err(e) => println!("A connect error: {}", e),
    }

    // Give the server a moment to register both users.
    std::thread::sleep(Duration::from_secs(3));

    // Fire the friend request over plain HTTP (ureq is a dependency).
    let body = serde_json::json!({
        "fromUuid": A_UUID,
        "fromUsername": A_NAME,
        "toUsername": B_NAME,
    });
    match ureq::post(&format!("{}/friends/request", BACKEND))
        .set("Content-Type", "application/json")
        .send_string(&body.to_string())
    {
        Ok(resp) => println!("POST ok: {}", resp.into_string().unwrap_or_default()),
        Err(e) => println!("POST error: {}", e),
    }

    // Listen for events for a while.
    std::thread::sleep(Duration::from_secs(12));

    // Check what the friend list says now.
    for uuid in [A_UUID, B_UUID] {
        match ureq::get(&format!("{}/friends/{}", BACKEND, uuid)).call() {
            Ok(resp) => println!(
                "GET friends {} -> {}",
                uuid,
                resp.into_string().unwrap_or_default()
            ),
            Err(e) => println!("GET friends {} error: {}", uuid, e),
        }
    }

    let _ = a;
    let _ = b;
}
