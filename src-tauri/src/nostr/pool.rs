//! WebSocket-Verbindungen zu Nostr-Relais.
//!
//! Zwei Betriebsarten:
//! * `publish` – kurzlebig, parallel, mit Zeitlimit: Event an mehrere Relais schicken.
//! * `subscribe` – langlaufend: pro Relais eine Aufgabe mit Wiederverbindung,
//!   eingehende Events gehen über einen Kanal an die App.

use std::time::Duration;

use futures_util::future::join_all;
use futures_util::{SinkExt, StreamExt};
use serde::Serialize;
use tokio::sync::mpsc;
use tokio_tungstenite::tungstenite::Message;

use super::{Event, Filter, NostrError, Result};

const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const PUBLISH_TIMEOUT: Duration = Duration::from_secs(12);
const PING_INTERVAL: Duration = Duration::from_secs(25);

#[derive(Debug, Clone, Serialize)]
pub struct PublishOutcome {
    pub relay: String,
    pub ok: bool,
    pub message: String,
}

/// Schickt ein Event an alle Relais und sammelt die Antworten (`OK`).
/// Abgelehnte Relais sind ein normaler Fall, kein Fehler der ganzen Operation.
pub async fn publish(relays: &[String], event: &Event) -> Vec<PublishOutcome> {
    let tasks = relays.iter().map(|relay| async move {
        match publish_one(relay, event).await {
            Ok(outcome) => outcome,
            Err(error) => PublishOutcome {
                relay: relay.clone(),
                ok: false,
                message: error.to_string(),
            },
        }
    });

    join_all(tasks).await
}

async fn publish_one(relay: &str, event: &Event) -> Result<PublishOutcome> {
    let (mut socket, _) = tokio::time::timeout(CONNECT_TIMEOUT, tokio_tungstenite::connect_async(relay))
        .await
        .map_err(|_| NostrError::Network(format!("{relay} antwortet nicht")))?
        .map_err(|e| NostrError::Network(format!("{relay}: {e}")))?;

    let payload = serde_json::json!(["EVENT", event]);
    socket
        .send(Message::text(payload.to_string()))
        .await
        .map_err(|e| NostrError::Network(format!("{relay}: {e}")))?;

    let expected_id = event.id.clone();
    let answer = tokio::time::timeout(PUBLISH_TIMEOUT, async {
        while let Some(message) = socket.next().await {
            let message = match message {
                Ok(m) => m,
                Err(e) => return Err(NostrError::Network(format!("{relay}: {e}"))),
            };

            match message {
                Message::Text(text) => {
                    let value: serde_json::Value = match serde_json::from_str(text.as_str()) {
                        Ok(v) => v,
                        Err(_) => continue,
                    };
                    match value.get(0).and_then(|v| v.as_str()) {
                        Some("OK") => {
                            let id = value.get(1).and_then(|v| v.as_str()).unwrap_or_default();
                            if id != expected_id {
                                continue;
                            }
                            let ok = value.get(2).and_then(|v| v.as_bool()).unwrap_or(false);
                            let detail = value
                                .get(3)
                                .and_then(|v| v.as_str())
                                .unwrap_or_default()
                                .to_string();
                            return Ok((ok, detail));
                        }
                        Some("NOTICE") => {
                            let detail = value
                                .get(1)
                                .and_then(|v| v.as_str())
                                .unwrap_or_default()
                                .to_string();
                            return Ok((false, detail));
                        }
                        Some("CLOSED") => {
                            let detail = value
                                .get(2)
                                .and_then(|v| v.as_str())
                                .unwrap_or_default()
                                .to_string();
                            return Ok((false, detail));
                        }
                        _ => {}
                    }
                }
                Message::Ping(_) => {
                    let _ = socket.send(Message::Pong(Vec::new().into())).await;
                }
                Message::Close(_) => break,
                _ => {}
            }
        }
        Err(NostrError::Network(format!("{relay}: Verbindung ohne Antwort beendet")))
    })
    .await
    .map_err(|_| NostrError::Network(format!("{relay}: Zeitüberschreitung")))??;

    let (ok, message) = answer;
    let _ = socket.close(None).await;

    Ok(PublishOutcome {
        relay: relay.to_string(),
        ok,
        message,
    })
}

/// Hält je Relais eine Verbindung offen und liefert alle passenden Events.
/// Die Aufgaben enden, wenn der Empfänger geschlossen wird.
pub struct RelayPool;

impl RelayPool {
    pub fn subscribe(
        relays: Vec<String>,
        filters: Vec<Filter>,
        events: mpsc::Sender<(String, Event)>,
    ) -> Vec<tokio::task::JoinHandle<()>> {
        relays
            .into_iter()
            .map(|relay| {
                let filters = filters.clone();
                let events = events.clone();
                tokio::spawn(async move {
                    run_relay(relay, filters, events).await;
                })
            })
            .collect()
    }
}

async fn run_relay(relay: String, filters: Vec<Filter>, events: mpsc::Sender<(String, Event)>) {
    let mut backoff = Duration::from_secs(2);
    let subscription_id = format!("hono-{}", super::now());
    // Dieselbe Störung nicht im Sekundentakt wiederholen.
    let mut last_error: Option<String> = None;

    loop {
        if events.is_closed() {
            return;
        }

        match connect_and_read(&relay, &subscription_id, &filters, &events).await {
            Ok(()) => {
                if last_error.is_some() {
                    eprintln!("Relais {relay}: wieder erreichbar");
                    last_error = None;
                }
                backoff = Duration::from_secs(2);
            }
            Err(error) => {
                let text = error.to_string();
                if last_error.as_deref() != Some(text.as_str()) {
                    eprintln!("Relais {relay}: {text}");
                    last_error = Some(text);
                }
            }
        }

        tokio::time::sleep(backoff).await;
        backoff = (backoff * 2).min(Duration::from_secs(30));
    }
}

async fn connect_and_read(
    relay: &str,
    subscription_id: &str,
    filters: &[Filter],
    events: &mpsc::Sender<(String, Event)>,
) -> Result<()> {
    let (mut socket, _) = tokio::time::timeout(CONNECT_TIMEOUT, tokio_tungstenite::connect_async(relay))
        .await
        .map_err(|_| NostrError::Network("Verbindungsaufbau zu langsam".into()))?
        .map_err(|e| NostrError::Network(e.to_string()))?;

    let mut request = vec![serde_json::Value::String("REQ".into())];
    request.push(serde_json::Value::String(subscription_id.to_string()));
    for filter in filters {
        request.push(filter.to_value());
    }
    socket
        .send(Message::text(serde_json::to_string(&request)?))
        .await
        .map_err(|e| NostrError::Network(e.to_string()))?;

    let mut heartbeat = tokio::time::interval(PING_INTERVAL);

    loop {
        tokio::select! {
            _ = heartbeat.tick() => {
                if socket.send(Message::Ping(Vec::new().into())).await.is_err() {
                    return Ok(());
                }
            }
            incoming = socket.next() => {
                let Some(incoming) = incoming else { return Ok(()) };
                let message = incoming.map_err(|e| NostrError::Network(e.to_string()))?;

                match message {
                    Message::Text(text) => {
                        let Ok(value) = serde_json::from_str::<serde_json::Value>(text.as_str()) else {
                            continue;
                        };
                        match value.get(0).and_then(|v| v.as_str()) {
                            Some("EVENT") => {
                                let Some(raw) = value.get(2) else { continue };
                                let Ok(event) = serde_json::from_value::<Event>(raw.clone()) else {
                                    continue;
                                };
                                // Ungeprüfte Events werden nicht übernommen.
                                if event.verify().is_err() {
                                    continue;
                                }
                                if events.send((relay.to_string(), event)).await.is_err() {
                                    return Ok(());
                                }
                            }
                            Some("CLOSED") => {
                                let detail = value
                                    .get(2)
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("ohne Grund")
                                    .to_string();
                                return Err(NostrError::Rejected(detail));
                            }
                            Some("NOTICE") => {
                                if let Some(detail) = value.get(1).and_then(|v| v.as_str()) {
                                    eprintln!("Relais {relay} meldet: {detail}");
                                }
                            }
                            _ => {}
                        }
                    }
                    Message::Ping(_) => {
                        let _ = socket.send(Message::Pong(Vec::new().into())).await;
                    }
                    Message::Close(_) => return Ok(()),
                    _ => {}
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nostr::Keys;

    #[test]
    fn outcome_ist_serialisierbar() {
        let outcome = PublishOutcome {
            relay: "wss://beispiel.test".into(),
            ok: true,
            message: "gespeichert".into(),
        };
        let json = serde_json::to_string(&outcome).unwrap();
        assert!(json.contains("wss://beispiel.test"));
    }

    #[tokio::test]
    async fn publish_ohne_relais_ist_leer() {
        let keys = Keys::generate();
        let mut event = Event::draft(1, vec![], "x");
        keys.sign(&mut event).unwrap();
        assert!(publish(&[], &event).await.is_empty());
    }

    #[tokio::test]
    async fn unerreichbares_relais_meldet_fehler_statt_zu_haengen() {
        let keys = Keys::generate();
        let mut event = Event::draft(1, vec![], "x");
        keys.sign(&mut event).unwrap();

        let outcome = publish(&["ws://127.0.0.1:1".to_string()], &event).await;
        assert_eq!(outcome.len(), 1);
        assert!(!outcome[0].ok);
    }
}
