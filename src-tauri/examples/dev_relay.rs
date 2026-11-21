//! Kleiner Nostr-Relay für die Entwicklung (nur im Arbeitsspeicher).
//!
//! Nimmt EVENTS an, antwortet auf REQ mit allem Gespeicherten.
//! Ersatz für einen echten Relay beim Testen ohne Netz.
//!
//!   cargo run --example dev_relay -- 7777

use std::sync::{Arc, Mutex};

use futures_util::{SinkExt, StreamExt};
use tokio::net::{TcpListener, TcpStream};
use tokio_tungstenite::tungstenite::Message;

type Store = Arc<Mutex<Vec<serde_json::Value>>>;

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let port: u16 = std::env::args()
        .nth(1)
        .and_then(|v| v.parse().ok())
        .unwrap_or(7777);

    let listener = TcpListener::bind(("127.0.0.1", port)).await.expect("Port belegt");
    let store: Store = Arc::new(Mutex::new(Vec::new()));
    println!("dev relay auf ws://127.0.0.1:{port}");

    loop {
        let Ok((socket, _)) = listener.accept().await else {
            continue;
        };
        let store = store.clone();
        tokio::spawn(async move {
            let _ = handle(socket, store).await;
        });
    }
}

async fn handle(socket: TcpStream, store: Store) -> Result<(), ()> {
    let mut ws = tokio_tungstenite::accept_async(socket).await.map_err(|_| ())?;

    while let Some(message) = ws.next().await {
        let Ok(message) = message else { break };
        let Message::Text(text) = message else {
            if matches!(message, Message::Close(_)) {
                break;
            }
            continue;
        };

        let Ok(value) = serde_json::from_str::<serde_json::Value>(text.as_str()) else {
            continue;
        };

        match value.get(0).and_then(|v| v.as_str()) {
            Some("EVENT") => {
                let Some(event) = value.get(1).cloned() else { continue };
                let id = event
                    .get("id")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .to_string();
                println!("EVENT  {}  kind {}", &id[..12.min(id.len())], event.get("kind").unwrap_or(&serde_json::Value::Null));
                store.lock().unwrap().push(event);
                let answer = serde_json::json!(["OK", id, true, ""]);
                ws.send(Message::text(answer.to_string())).await.map_err(|_| ())?;
            }
            Some("REQ") => {
                let subscription = value
                    .get(1)
                    .and_then(|v| v.as_str())
                    .unwrap_or("sub")
                    .to_string();
                let stored = store.lock().unwrap().clone();
                println!("REQ    {}  ({} gespeichert)", subscription, stored.len());
                for event in stored {
                    let answer = serde_json::json!(["EVENT", subscription, event]);
                    ws.send(Message::text(answer.to_string())).await.map_err(|_| ())?;
                }
                let eose = serde_json::json!(["EOSE", subscription]);
                ws.send(Message::text(eose.to_string())).await.map_err(|_| ())?;
            }
            Some("CLOSE") => break,
            _ => {}
        }
    }
    Ok(())
}
