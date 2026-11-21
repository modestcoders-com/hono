//! Lokaler Nostr-Relay für Tests: nimmt EVENTS an, antwortet auf REQ.

use std::sync::{Arc, Mutex};

use futures_util::{SinkExt, StreamExt};
use tokio::net::{TcpListener, TcpStream};
use tokio_tungstenite::tungstenite::Message;

use super::Event;

pub struct TestRelay {
    pub port: u16,
    pub events: Arc<Mutex<Vec<Event>>>,
}

pub fn url(port: u16) -> String {
    format!("ws://127.0.0.1:{port}")
}

pub async fn start() -> TestRelay {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let events = Arc::new(Mutex::new(Vec::new()));
    let store = events.clone();

    tokio::spawn(async move {
        while let Ok((socket, _)) = listener.accept().await {
            let store = store.clone();
            tokio::spawn(async move {
                let _ = handle(socket, store).await;
            });
        }
    });

    TestRelay { port, events }
}

async fn handle(socket: TcpStream, store: Arc<Mutex<Vec<Event>>>) -> Result<(), ()> {
    let mut ws = tokio_tungstenite::accept_async(socket).await.map_err(|_| ())?;

    while let Some(message) = ws.next().await {
        let message = message.map_err(|_| ())?;
        let text = match message {
            Message::Text(text) => text.to_string(),
            Message::Close(_) => break,
            _ => continue,
        };
        let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) else {
            continue;
        };

        match value.get(0).and_then(|v| v.as_str()) {
            Some("EVENT") => {
                let Some(raw) = value.get(1) else { continue };
                let Ok(event) = serde_json::from_value::<Event>(raw.clone()) else {
                    continue;
                };
                let id = event.id.clone();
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
