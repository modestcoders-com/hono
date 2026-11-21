//! Bereitet ein Profil für den Nostr-Test vor und schreibt einen fremden Beitrag.
//!
//!   cargo run --example seed_nostr -- <db-pfad> <relay-url>

use hono_lib::db;
use hono_lib::nostr::{group_tags, pool, Event, Keys, KIND_NOTE};

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let mut args = std::env::args().skip(1);
    let db_path = args.next().expect("db-pfad fehlt");
    let relay = args.next().unwrap_or_else(|| "ws://127.0.0.1:7777".into());

    let mut conn = rusqlite::Connection::open(&db_path).expect("DB öffnen");
    db::init(&mut conn).expect("Schema");

    let me = Keys::generate();
    db::save_identity(&conn, &me.secret_hex(), &me.public_hex()).expect("Identität");
    conn.execute("INSERT OR IGNORE INTO relays (url) VALUES (?1)", [&relay])
        .expect("Relais");
    db::subscribe_channel_inner(&conn, "hono-test", Some("Hono Test"), None, "nostr")
        .expect("Gruppe");

    println!("Eigene Identität   {}", me.npub());
    println!("Relais             {relay}");
    println!("Gruppe             hono-test");

    // Ein anderer Nutzer schreibt in die Gruppe.
    let bob = Keys::generate();
    let mut event = Event::draft(
        KIND_NOTE,
        group_tags("hono-test", None),
        "Hallo aus dem Test-Relay. **Markdown** auch hier.",
    );
    bob.sign(&mut event).expect("signieren");

    let outcomes = pool::publish(&[relay.clone()], &event).await;
    for outcome in &outcomes {
        println!(
            "Publish {}  ok={}  {}",
            outcome.relay, outcome.ok, outcome.message
        );
    }
    println!("Fremder Beitrag    {} ({})", event.id, bob.npub());
}
