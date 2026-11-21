//! Read-only-Prüfung gegen öffentliche Relais.
//!
//! Verbindet, abonniert ein paar Notizen und gibt sie aus. Jedes Event wird
//! dabei gegen seine eigene ID und Signatur geprüft; was hier erscheint, ist
//! also kryptografisch bestätigt. Es wird nichts veröffentlicht.
//!
//!   cargo run --example relay_probe

use std::time::Duration;

use hono_lib::nostr::{pool::RelayPool, Filter, KIND_NOTE};

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let relays = vec![
        "wss://relay.damus.io".to_string(),
        "wss://nos.lol".to_string(),
        "wss://relay.nostr.band".to_string(),
    ];

    let (tx, mut rx) = tokio::sync::mpsc::channel(64);
    let filter = Filter::new().kinds(vec![KIND_NOTE]).limit(6);
    let _handles = RelayPool::subscribe(relays, vec![filter], tx);

    let mut seen = 0;
    let deadline = tokio::time::Instant::now() + Duration::from_secs(25);

    while seen < 5 {
        let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
        if remaining.is_zero() {
            break;
        }
        match tokio::time::timeout(remaining, rx.recv()).await {
            Ok(Some((relay, event))) => {
                seen += 1;
                let preview: String = event.content.chars().take(70).collect();
                let preview = preview.replace('\n', " ");
                println!(
                    "OK  {}  {}  {}…",
                    relay,
                    &event.id[..12],
                    preview
                );
            }
            Ok(None) => break,
            Err(_) => break,
        }
    }

    if seen == 0 {
        eprintln!("Kein Event empfangen.");
        std::process::exit(1);
    }
    println!("{seen} Events empfangen, alle signaturgeprüft.");
}
