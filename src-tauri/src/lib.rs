mod compose;
pub mod db;
mod nntp;
pub mod nostr;
mod sync;
mod update;

#[cfg(test)]
mod test_support;

use std::fs;

use serde::Serialize;
use tauri::menu::{Menu, MenuItem};
use tauri::Emitter;
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::Manager;

use db::{DbState, NewPost};
use nntp::{NntpClient, ServerConfig, ServerInfo, TlsMode};
use nostr::{Event, Filter, Keys, KIND_DM, KIND_GROUP, KIND_NOTE, KIND_PROFILE};

pub struct NntpState {
    client: tokio::sync::Mutex<Option<NntpClient>>,
}

/// Ob der Tray-Aufbau geklappt hat. Auf Systemen ohne
/// libayatana-appindicator panikt die Bibliothek beim Laden; ohne Tray darf
/// das Fenster beim Schließen nicht verschwinden, sonst kommt man nicht zurück.
pub struct TrayAvailable(pub bool);

impl Default for NntpState {
    fn default() -> Self {
        Self {
            client: tokio::sync::Mutex::new(None),
        }
    }
}

fn parse_tls_mode(value: &str) -> TlsMode {
    match value.trim().to_ascii_lowercase().as_str() {
        "starttls" => TlsMode::StartTls,
        "none" | "plain" | "plaintext" => TlsMode::None,
        _ => TlsMode::Implicit,
    }
}

fn stored_to_config(server: db::StoredServer) -> ServerConfig {
    ServerConfig {
        host: server.host,
        port: server.port,
        tls_mode: parse_tls_mode(&server.tls_mode),
        username: server.username,
        password: server.password,
        timeout_secs: 30,
    }
}

/// Aktiver Transport aus der Datenbank. Nostr ist der Standard.
fn active_transport(conn: &rusqlite::Connection) -> String {
    db::get_meta(conn, "transport")
        .ok()
        .flatten()
        .unwrap_or_else(|| "nostr".to_string())
}

/// Verhindert, dass ein Kommando den inaktiven Transport benutzt.
fn require_transport(app: &tauri::AppHandle, want: &str) -> Result<(), String> {
    let db_state = app.state::<DbState>();
    let conn = db_state.conn.lock().map_err(|e| e.to_string())?;
    let current = active_transport(&conn);
    if current != want {
        return Err(format!(
            "Der aktive Transport ist „{current}“. Bitte zuerst in den Einstellungen wechseln."
        ));
    }
    Ok(())
}

async fn ensure_connected(app: &tauri::AppHandle) -> Result<(), String> {
    let nntp_state = app.state::<NntpState>();
    {
        let guard = nntp_state.client.lock().await;
        if guard.is_some() {
            return Ok(());
        }
    }

    let db_state = app.state::<DbState>();
    let stored = {
        let conn = db_state.conn.lock().map_err(|e| e.to_string())?;
        db::load_server(&conn).map_err(|e| e.to_string())?
    };
    let server = stored.ok_or("Kein Usenet-Server konfiguriert")?;

    let client = NntpClient::connect(&stored_to_config(server))
        .await
        .map_err(|e| e.to_string())?;

    *nntp_state.client.lock().await = Some(client);
    Ok(())
}

#[tauri::command]
async fn nntp_connect(
    app: tauri::AppHandle,
    config: Option<ServerConfig>,
) -> Result<ServerInfo, String> {
    if let Some(config) = config {
        let client = NntpClient::connect(&config)
            .await
            .map_err(|e| e.to_string())?;
        let info = client.info().clone();
        let state = app.state::<NntpState>();
        *state.client.lock().await = Some(client);
        return Ok(info);
    }

    {
        let state = app.state::<NntpState>();
        let mut guard = state.client.lock().await;
        if let Some(mut old) = guard.take() {
            old.quit().await;
        }
    }
    ensure_connected(&app).await?;
    let state = app.state::<NntpState>();
    let guard = state.client.lock().await;
    guard
        .as_ref()
        .map(|c| c.info().clone())
        .ok_or_else(|| "Verbindung fehlgeschlagen".to_string())
}

#[tauri::command]
async fn nntp_status(app: tauri::AppHandle) -> Result<Option<ServerInfo>, String> {
    let state = app.state::<NntpState>();
    let guard = state.client.lock().await;
    Ok(guard.as_ref().map(|c| c.info().clone()))
}

#[tauri::command]
async fn nntp_disconnect(app: tauri::AppHandle) -> Result<(), String> {
    let state = app.state::<NntpState>();
    let mut guard = state.client.lock().await;
    if let Some(mut client) = guard.take() {
        client.quit().await;
    }
    Ok(())
}

#[tauri::command]
async fn nntp_list_groups(
    app: tauri::AppHandle,
    filter: Option<String>,
) -> Result<Vec<nntp::Newsgroup>, String> {
    require_transport(&app, "usenet")?;

    ensure_connected(&app).await?;
    let state = app.state::<NntpState>();
    let mut guard = state.client.lock().await;
    let client = guard.as_mut().ok_or("Nicht verbunden")?;
    client
        .list_groups(filter.as_deref())
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn nntp_sync_channel(
    app: tauri::AppHandle,
    channel_id: i64,
    limit: Option<usize>,
) -> Result<sync::SyncResult, String> {
    require_transport(&app, "usenet")?;

    ensure_connected(&app).await?;

    let channel = {
        let db_state = app.state::<DbState>();
        let conn = db_state.conn.lock().map_err(|e| e.to_string())?;
        db::load_channel(&conn, channel_id)
            .map_err(|e| e.to_string())?
            .ok_or("Gruppe nicht gefunden")?
    };

    let fetched = {
        let nntp_state = app.state::<NntpState>();
        let mut guard = nntp_state.client.lock().await;
        let client = guard.as_mut().ok_or("Nicht verbunden")?;
        sync::fetch(client, &channel, limit.unwrap_or(50)).await?
    };

    let stored = {
        let db_state = app.state::<DbState>();
        let mut conn = db_state.conn.lock().map_err(|e| e.to_string())?;
        sync::store(&mut conn, channel_id, &fetched)?
    };

    Ok(sync::SyncResult {
        selection: fetched.selection,
        fetched: fetched.posts.len(),
        stored,
        high: fetched.to,
    })
}


#[derive(Debug, Serialize)]
pub struct PostedMessage {
    pub message_id: String,
    pub post: db::Post,
}

#[tauri::command]
async fn nntp_post(
    app: tauri::AppHandle,
    channel_id: i64,
    subject: Option<String>,
    body: String,
    reply_to: Option<String>,
) -> Result<PostedMessage, String> {
    require_transport(&app, "usenet")?;

    let (channel, profile) = {
        let db_state = app.state::<DbState>();
        let conn = db_state.conn.lock().map_err(|e| e.to_string())?;
        let channel = db::load_channel(&conn, channel_id)
            .map_err(|e| e.to_string())?
            .ok_or("Gruppe nicht gefunden")?;
        let profile = db::load_profile(&conn).map_err(|e| e.to_string())?;
        (channel, profile)
    };

    // Zuerst prüfen, ob der Beitrag überhaupt sendbar ist – dann verbinden.
    let message_id = nntp::generate_message_id(Some(&profile.mail));
    let date = chrono::Local::now().to_rfc2822();
    let composed = compose::compose(
        &channel,
        &profile,
        subject.as_deref(),
        &body,
        reply_to.as_deref(),
        &message_id,
        &date,
    )?;

    ensure_connected(&app).await?;

    {
        let nntp_state = app.state::<NntpState>();
        let mut guard = nntp_state.client.lock().await;
        let client = guard.as_mut().ok_or("Nicht verbunden")?;
        client
            .post(&composed.article)
            .await
            .map_err(|e| e.to_string())?;
    }

    let author = composed
        .article
        .headers
        .iter()
        .find(|(key, _)| key == "From")
        .map(|(_, value)| nntp::split_from(value).0)
        .unwrap_or_default();

    let new_post = NewPost {
        channel_id,
        article_number: None,
        message_id: Some(composed.message_id.clone()),
        subject: composed.subject.clone(),
        author,
        author_address: profile.mail.trim().to_string(),
        date: composed.date.clone(),
        body: composed.article.body.clone(),
        headers: serde_json::to_string(&composed.article.headers).ok(),
        in_reply_to: composed.parent.clone(),
        references: composed.parent.map(|parent| format!("<{parent}>")),
        is_own: true,
    };

    let stored = {
        let db_state = app.state::<DbState>();
        let conn = db_state.conn.lock().map_err(|e| e.to_string())?;
        db::store_post(&conn, &new_post).map_err(|e| e.to_string())?;
        db::find_post_by_message_id(&conn, &composed.message_id)
            .map_err(|e| e.to_string())?
            .ok_or("Beitrag wurde nicht gespeichert")?
    };

    Ok(PostedMessage {
        message_id: composed.message_id,
        post: stored,
    })
}

#[tauri::command]
fn app_quit(app: tauri::AppHandle) {
    app.exit(0);
}

/// Fragt die GitHub-Releases-API nach der neuesten Version.
#[tauri::command]
async fn check_update() -> Result<update::UpdateInfo, String> {
    update::check().await
}


// ---------------------------------------------------------------- Nostr

pub struct NostrState {
    inner: tokio::sync::Mutex<NostrInner>,
}

#[derive(Default)]
struct NostrInner {
    keys: Option<Keys>,
    subscriptions: Vec<tokio::task::JoinHandle<()>>,
    consumer: Option<tokio::task::JoinHandle<()>>,
}

impl Default for NostrState {
    fn default() -> Self {
        Self {
            inner: tokio::sync::Mutex::new(NostrInner::default()),
        }
    }
}

/// Zwei Gruppen, die jede Installation kennt.
const ANNOUNCE_GROUP: &str = "hono-announce";
const DIRECTORY_GROUP: &str = "hono-groups";

/// Empfohlene Relais für einen frischen Start (alle öffentlich und kostenlos).
const DEFAULT_RELAYS: [&str; 3] = [
    "wss://relay.damus.io",
    "wss://nos.lol",
    "wss://relay.nostr.band",
];

/// Legt die beiden Standardgruppen an und trägt beim ersten Mal die
/// empfohlenen Relais ein.
fn ensure_basics(app: &tauri::AppHandle) -> Result<(), String> {
    let db_state = app.state::<DbState>();
    let conn = db_state.conn.lock().map_err(|e| e.to_string())?;

    db::ensure_channel_once(
        &conn,
        ANNOUNCE_GROUP,
        Some("hono Hinweise"),
        Some("Meldungen zur App"),
        "nostr",
        "group",
        "public",
    )
    .map_err(|e| e.to_string())?;

    db::ensure_channel_once(
        &conn,
        DIRECTORY_GROUP,
        Some("Gruppenverzeichnis"),
        Some("Öffentlich eingetragene Gruppen"),
        "nostr",
        "group",
        "public",
    )
    .map_err(|e| e.to_string())?;

    let relay_count: i64 = conn
        .query_row("SELECT COUNT(*) FROM relays", [], |row| row.get(0))
        .map_err(|e| e.to_string())?;
    if relay_count == 0 {
        for url in DEFAULT_RELAYS {
            conn.execute("INSERT OR IGNORE INTO relays (url) VALUES (?1)", [url])
                .map_err(|e| e.to_string())?;
        }
    }

    Ok(())
}

#[derive(Debug, Serialize)]
pub struct NostrStatus {
    pub has_identity: bool,
    pub public: String,
    pub npub: String,
    pub relays: usize,
    pub subscribed_groups: usize,
    pub directory_group: String,
}

#[derive(Debug, Serialize)]
pub struct GeneratedIdentity {
    pub npub: String,
    pub nsec: String,
}

fn load_keys(app: &tauri::AppHandle) -> Option<Keys> {
    let db_state = app.state::<DbState>();
    let stored = {
        let conn = db_state.conn.lock().ok()?;
        db::load_identity(&conn).ok()?
    }?;
    Keys::from_secret_hex(&stored.0).ok()
}

fn nostr_channels(app: &tauri::AppHandle) -> Vec<db::Channel> {
    let db_state = app.state::<DbState>();
    let Ok(conn) = db_state.conn.lock() else {
        return Vec::new();
    };
    db::list_channels_inner(&conn)
        .unwrap_or_default()
        .into_iter()
        .filter(|channel| channel.transport == "nostr")
        .collect()
}

fn relays_for(app: &tauri::AppHandle, write: bool) -> Vec<String> {
    let db_state = app.state::<DbState>();
    let Ok(conn) = db_state.conn.lock() else {
        return Vec::new();
    };
    if write {
        db::write_relays(&conn).unwrap_or_default()
    } else {
        db::read_relays(&conn).unwrap_or_default()
    }
}

/// Beendet alte Abos und abonniert erneut: Gruppen, Gruppen-Metadaten, Profile.
async fn restart_subscription(app: tauri::AppHandle) {
    // Bei aktivem Usenet werden keine Relais-Verbindungen aufgebaut.
    {
        let db_state = app.state::<DbState>();
        let Ok(conn) = db_state.conn.lock() else {
            return;
        };
        if active_transport(&conn) != "nostr" {
            return;
        }
    }

    let state = app.state::<NostrState>();

    let (relays, groups, keys) = {
        let mut inner = state.inner.lock().await;
        for handle in inner.subscriptions.drain(..) {
            handle.abort();
        }
        if let Some(handle) = inner.consumer.take() {
            handle.abort();
        }
        inner.keys = load_keys(&app);
        (relays_for(&app, false), nostr_channels(&app), inner.keys.clone())
    };

    let Some(keys) = keys else {
        return;
    };
    if relays.is_empty() || groups.is_empty() {
        return;
    }

    // Das Verzeichnis ist Infrastruktur, kein Chat: es wird auch abgefragt,
    // wenn der Kanal in der Seitenleiste abbestellt wurde.
    let mut listen_groups: Vec<String> = groups.iter().map(|c| c.name.clone()).collect();
    if !listen_groups.iter().any(|name| name == DIRECTORY_GROUP) {
        listen_groups.push(DIRECTORY_GROUP.to_string());
    }

    let message_filter = Filter::new()
        .kinds(vec![KIND_NOTE])
        .tag("h", listen_groups.clone())
        .limit(300);
    let group_filter = Filter::new()
        .kinds(vec![KIND_GROUP])
        .tag("d", listen_groups)
        .limit(100);
    // Direktnachrichten an mich. Ohne #p würde jedes Relais alles liefern.
    let dm_filter = Filter::new()
        .kinds(vec![KIND_DM])
        .tag("p", vec![keys.public_hex()])
        .limit(200);
    // Kommentare auf der eigenen Seite: kind 1 mit p-Tag auf mich. Beiträge aus
    // Gruppen tragen zusätzlich ein h-Tag und werden dort einsortiert.
    let comment_filter = Filter::new()
        .kinds(vec![KIND_NOTE])
        .tag("p", vec![keys.public_hex()])
        .limit(300);

    let (tx, mut rx) = tokio::sync::mpsc::channel::<(String, Event)>(128);

    let consumer_app = app.clone();
    let consumer = tokio::spawn(async move {
        while let Some((relay, event)) = rx.recv().await {
            let stored = store_nostr_event(&consumer_app, &relay, &event, &keys);
            if stored {
                let _ = consumer_app.emit("nostr:incoming", &event.id);
            }
        }
    });

    let subscriptions = nostr::pool::RelayPool::subscribe(
        relays,
        vec![message_filter, group_filter, dm_filter, comment_filter],
        tx,
    );

    let mut inner = state.inner.lock().await;
    inner.subscriptions = subscriptions;
    inner.consumer = Some(consumer);
}

/// Holt das Verzeichnis einmalig direkt von den Relais. Die offene
/// Subscription hat eine begrenzte Menge; auf einem frischen Gerät oder nach
/// längerer Pause würde ein alter Eintrag sonst nie ankommen.
async fn sync_directory(app: &tauri::AppHandle) -> usize {
    use std::time::Duration;

    let relays = relays_for(app, false);
    let Some(keys) = load_keys(app) else {
        return 0;
    };
    if relays.is_empty() {
        return 0;
    }

    let filter = Filter::new()
        .kinds(vec![KIND_NOTE])
        .tag("h", vec![DIRECTORY_GROUP.to_string()])
        .limit(500);
    let (tx, mut rx) = tokio::sync::mpsc::channel::<(String, Event)>(128);
    let handles = nostr::pool::RelayPool::subscribe(relays, vec![filter], tx);

    let mut stored = 0usize;
    let deadline = tokio::time::Instant::now() + Duration::from_secs(6);
    loop {
        let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
        if remaining.is_zero() {
            break;
        }
        match tokio::time::timeout(remaining, rx.recv()).await {
            Ok(Some((relay, event))) => {
                if store_nostr_event(app, &relay, &event, &keys) {
                    stored += 1;
                }
            }
            _ => break,
        }
    }
    for handle in handles {
        handle.abort();
    }
    stored
}

/// Erneuert die Relais-Abos und lädt das Verzeichnis nach. Der Rückgabewert
/// zählt neu gespeicherte Verzeichniseinträge.
#[tauri::command]
async fn nostr_refresh(app: tauri::AppHandle) -> Result<usize, String> {
    require_transport(&app, "nostr")?;
    restart_subscription(app.clone()).await;
    Ok(sync_directory(&app).await)
}

/// Schreibt ein eingehendes Event in die Datenbank. Gibt `true` zurück, wenn
/// sich für die Oberfläche etwas geändert hat.
fn store_nostr_event(app: &tauri::AppHandle, _relay: &str, event: &Event, keys: &Keys) -> bool {
    let db_state = app.state::<DbState>();
    let Ok(conn) = db_state.conn.lock() else {
        return false;
    };

    match event.kind {
        KIND_PROFILE => {
            let Ok(meta) = serde_json::from_str::<serde_json::Value>(&event.content) else {
                return false;
            };
            let name = meta
                .get("name")
                .or_else(|| meta.get("display_name"))
                .and_then(|v| v.as_str());
            let about = meta.get("about").and_then(|v| v.as_str());
            let picture = meta.get("picture").and_then(|v| v.as_str());
            // Nur zwischenspeichern. Sichtbar in der Kontaktliste wird jemand
            // erst, wenn er in einer eigenen Gruppe geschrieben hat.
            let _ = db::cache_profile(&conn, &event.pubkey, name, about, picture);
            false
        }
        KIND_GROUP => {
            let Some(group) = event.first_tag("d") else {
                return false;
            };
            let Ok(meta) = serde_json::from_str::<serde_json::Value>(&event.content) else {
                return false;
            };
            let name = meta.get("name").and_then(|v| v.as_str());
            let about = meta.get("about").and_then(|v| v.as_str());
            let _ = db::update_channel_meta(
                &conn,
                &group,
                name.filter(|v| !v.trim().is_empty()),
                about,
            );
            true
        }
        KIND_DM => {
            // `p` nennt den Empfänger, `pubkey` den Absender. Für mich selbst
            // ist das Gegenüber also der jeweils andere Schlüssel.
            let me = keys.public_hex();
            let peer = if event.pubkey == me {
                match event.first_tag("p") {
                    Some(value) => value,
                    None => return false,
                }
            } else {
                event.pubkey.clone()
            };

            let Ok(text) = nostr::dm::decrypt(keys, &peer, &event.content) else {
                return false;
            };
            let Ok(channel) = db::dm_channel(&conn, &peer, None) else {
                return false;
            };

            let author = if event.pubkey == me {
                db::load_profile(&conn)
                    .map(|p| p.alias)
                    .unwrap_or_default()
            } else {
                db::contact_name(&conn, &peer)
                    .ok()
                    .flatten()
                    .unwrap_or_else(|| peer[..12.min(peer.len())].to_string())
            };

            let is_new = db::store_post(
                &conn,
                &NewPost {
                    channel_id: channel.id,
                    article_number: None,
                    message_id: Some(event.id.clone()),
                    subject: String::new(),
                    author: if author.trim().is_empty() { "ich".into() } else { author },
                    author_address: event.pubkey.clone(),
                    date: chrono::DateTime::from_timestamp(event.created_at as i64, 0)
                        .map(|d| d.to_rfc3339())
                        .unwrap_or_default(),
                    body: text,
                    headers: None,
                    in_reply_to: None,
                    references: None,
                    is_own: event.pubkey == me,
                },
            )
            .unwrap_or(false);
            is_new
        }
        KIND_NOTE => {
            // Ohne h-Tag: Kommentar auf der eigenen Seite. Der e-Tag zeigt auf
            // den Elternbeitrag; steht der in der persönlichen Seite, gehört
            // der Kommentar dorthin – auch Antworten auf Kommentare.
            let Some(group) = event.first_tag("h") else {
                let Some(parent_id) = event.first_tag("e") else {
                    return false;
                };
                let Some(parent) = db::find_post_by_message_id(&conn, &parent_id)
                    .ok()
                    .flatten()
                else {
                    return false;
                };
                let is_personal = db::load_channel(&conn, parent.channel_id)
                    .ok()
                    .flatten()
                    .map(|channel| channel.scope == "personal")
                    .unwrap_or(false);
                if !is_personal {
                    return false;
                }

                let author = db::contact_name(&conn, &event.pubkey)
                    .ok()
                    .flatten()
                    .unwrap_or_else(|| event.pubkey[..12.min(event.pubkey.len())].to_string());
                let comment = NewPost {
                    channel_id: parent.channel_id,
                    article_number: None,
                    message_id: Some(event.id.clone()),
                    subject: String::new(),
                    author,
                    author_address: event.pubkey.clone(),
                    date: chrono::DateTime::from_timestamp(event.created_at as i64, 0)
                        .map(|d| d.to_rfc3339())
                        .unwrap_or_default(),
                    body: event.content.clone(),
                    headers: serde_json::to_string(&event.tags).ok(),
                    in_reply_to: Some(parent_id),
                    references: None,
                    is_own: event.pubkey == keys.public_hex(),
                };
                return matches!(db::store_post(&conn, &comment), Ok(true));
            };
            // Auch abbestellte Kanäle nachschlagen: `hono-groups` ist
            // Infrastruktur für das Verzeichnis und darf nicht in der
            // Seitenleiste stehen, muss aber seine Einträge speichern.
            let Some(channel_id) = db::channel_id_by_name(&conn, &group, "nostr")
                .ok()
                .flatten()
            else {
                return false;
            };

            let author = db::contact_name(&conn, &event.pubkey)
                .ok()
                .flatten()
                .unwrap_or_else(|| event.pubkey[..12.min(event.pubkey.len())].to_string());

            let post = NewPost {
                channel_id,
                article_number: None,
                message_id: Some(event.id.clone()),
                subject: String::new(),
                author,
                author_address: event.pubkey.clone(),
                date: chrono::DateTime::from_timestamp(event.created_at as i64, 0)
                    .map(|d| d.to_rfc3339())
                    .unwrap_or_default(),
                body: event.content.clone(),
                headers: serde_json::to_string(&event.tags).ok(),
                in_reply_to: event.first_tag("e"),
                references: None,
                is_own: event.pubkey == keys.public_hex(),
            };

            matches!(db::store_post(&conn, &post), Ok(true))
        }
        _ => false,
    }
}

fn identity_view(app: &tauri::AppHandle) -> NostrStatus {
    let keys = load_keys(app);
    let relays = relays_for(app, false).len();
    let groups = nostr_channels(app).len();
    NostrStatus {
        has_identity: keys.is_some(),
        public: keys.as_ref().map(|k| k.public_hex()).unwrap_or_default(),
        npub: keys.as_ref().map(|k| k.npub()).unwrap_or_default(),
        relays,
        subscribed_groups: groups,
        directory_group: DIRECTORY_GROUP.to_string(),
    }
}

#[tauri::command]
async fn nostr_status(app: tauri::AppHandle) -> Result<NostrStatus, String> {
    Ok(identity_view(&app))
}

#[tauri::command]
async fn nostr_generate_identity(app: tauri::AppHandle) -> Result<GeneratedIdentity, String> {
    let keys = Keys::generate();
    {
        let db_state = app.state::<DbState>();
        let conn = db_state.conn.lock().map_err(|e| e.to_string())?;
        db::save_identity(&conn, &keys.secret_hex(), &keys.public_hex())
            .map_err(|e| e.to_string())?;
    }
    ensure_basics(&app)?;
    restart_subscription(app.clone()).await;
    Ok(GeneratedIdentity {
        npub: keys.npub(),
        nsec: keys.nsec(),
    })
}

#[tauri::command]
async fn nostr_import_identity(
    app: tauri::AppHandle,
    secret: String,
) -> Result<String, String> {
    let value = secret.trim();
    let keys = if value.starts_with("nsec1") {
        Keys::from_nsec(value).map_err(|e| e.to_string())?
    } else {
        Keys::from_secret_hex(value).map_err(|e| e.to_string())?
    };
    {
        let db_state = app.state::<DbState>();
        let conn = db_state.conn.lock().map_err(|e| e.to_string())?;
        db::save_identity(&conn, &keys.secret_hex(), &keys.public_hex())
            .map_err(|e| e.to_string())?;
    }
    ensure_basics(&app)?;
    restart_subscription(app.clone()).await;
    Ok(keys.npub())
}

/// Gibt den geheimen Schlüssel zum Sichern zurück. Nur auf ausdrückliche Anfrage.
#[tauri::command]
async fn nostr_export_identity(app: tauri::AppHandle) -> Result<String, String> {
    load_keys(&app)
        .map(|keys| keys.nsec())
        .ok_or_else(|| "Keine Identität vorhanden".to_string())
}

/// Schlägt eine Gruppen-ID vor: lesbarer Slug aus dem Anzeigenamen plus
/// zufälliges Suffix. Rein lokal, ohne Netz.
#[tauri::command]
fn nostr_new_group_id(display_name: Option<String>) -> String {
    nostr::new_group_id(display_name.as_deref().unwrap_or(""))
}

#[tauri::command]
async fn nostr_create_group(
    app: tauri::AppHandle,
    name: String,
    display_name: Option<String>,
    description: Option<String>,
    public: Option<bool>,
) -> Result<db::Channel, String> {
    require_transport(&app, "nostr")?;

    db::validate_group_id(&name)?;
    let keys = load_keys(&app).ok_or("Bitte zuerst eine Identität erzeugen")?;

    let visibility = if public.unwrap_or(false) { "public" } else { "private" };
    let channel = {
        let db_state = app.state::<DbState>();
        let conn = db_state.conn.lock().map_err(|e| e.to_string())?;
        db::subscribe_channel_full(
            &conn,
            name.trim(),
            display_name.as_deref(),
            description.as_deref(),
            "nostr",
            "group",
            visibility,
        )
        .map_err(|e| e.to_string())?
    };

    let meta = serde_json::json!({
        "name": channel.display_name,
        "about": channel.description,
    });
    let mut event = Event::draft(
        KIND_GROUP,
        vec![vec!["d".to_string(), channel.name.clone()]],
        meta.to_string(),
    );
    keys.sign(&mut event).map_err(|e| e.to_string())?;
    nostr::pool::publish(&relays_for(&app, true), &event).await;

    // Öffentlicher Eintrag: eine normale Nachricht ins Verzeichnis.
    if public.unwrap_or(false) {
        let entry = serde_json::json!({
            "id": channel.name,
            "name": channel.display_name,
            "about": channel.description,
        });
        let mut listing = Event::draft(
            KIND_NOTE,
            nostr::group_tags(DIRECTORY_GROUP, None),
            entry.to_string(),
        );
        if keys.sign(&mut listing).is_ok() {
            nostr::pool::publish(&relays_for(&app, true), &listing).await;
        }
    }

    restart_subscription(app.clone()).await;
    Ok(channel)
}

#[tauri::command]
async fn nostr_join_group(app: tauri::AppHandle, name: String) -> Result<db::Channel, String> {
    require_transport(&app, "nostr")?;

    db::validate_group_id(&name)?;
    let channel = {
        let db_state = app.state::<DbState>();
        let conn = db_state.conn.lock().map_err(|e| e.to_string())?;
        db::subscribe_channel_inner(&conn, name.trim(), None, None, "nostr")
            .map_err(|e| e.to_string())?
    };
    restart_subscription(app.clone()).await;
    Ok(channel)
}

#[tauri::command]
async fn nostr_post(
    app: tauri::AppHandle,
    channel_id: i64,
    body: String,
    reply_to: Option<String>,
) -> Result<String, String> {
    require_transport(&app, "nostr")?;

    let body = body.trim_end().to_string();
    if body.trim().is_empty() {
        return Err("Die Nachricht ist leer".into());
    }

    let keys = load_keys(&app).ok_or("Bitte zuerst eine Identität erzeugen")?;
    let channel = {
        let db_state = app.state::<DbState>();
        let conn = db_state.conn.lock().map_err(|e| e.to_string())?;
        db::load_channel(&conn, channel_id)
            .map_err(|e| e.to_string())?
            .ok_or("Gruppe nicht gefunden")?
    };
    if channel.transport != "nostr" {
        return Err("Diese Gruppe läuft über Usenet".into());
    }

    let mut event = Event::draft(
        KIND_NOTE,
        nostr::group_tags(&channel.name, reply_to.as_deref()),
        body,
    );
    keys.sign(&mut event).map_err(|e| e.to_string())?;

    let outcomes = nostr::pool::publish(&relays_for(&app, true), &event).await;
    if outcomes.is_empty() {
        return Err("Kein Relais zum Senden eingerichtet".into());
    }
    if !outcomes.iter().any(|o| o.ok) {
        let reasons: Vec<String> = outcomes
            .iter()
            .map(|o| format!("{}: {}", o.relay, o.message))
            .collect();
        return Err(format!("Kein Relais hat den Beitrag angenommen – {}", reasons.join("; ")));
    }

    // Lokal sofort sichtbar, unabhängig vom Eintreffen über die Relais.
    {
        let db_state = app.state::<DbState>();
        let conn = db_state.conn.lock().map_err(|e| e.to_string())?;
        let own_name = db::load_profile(&conn)
            .map(|p| p.alias)
            .unwrap_or_default();
        let post = NewPost {
            channel_id,
            article_number: None,
            message_id: Some(event.id.clone()),
            subject: String::new(),
            author: if own_name.trim().is_empty() { "ich".into() } else { own_name },
            author_address: keys.public_hex(),
            date: chrono::DateTime::from_timestamp(event.created_at as i64, 0)
                .map(|d| d.to_rfc3339())
                .unwrap_or_default(),
            body: event.content.clone(),
            headers: serde_json::to_string(&event.tags).ok(),
            in_reply_to: reply_to,
            references: None,
            is_own: true,
        };
        db::store_post(&conn, &post).map_err(|e| e.to_string())?;
    }

    let _ = app.emit("nostr:incoming", &event.id);
    Ok(event.id)
}

/// Öffnet (oder erzeugt) den Gesprächskanal mit einem Gegenüber.
#[tauri::command]
fn nostr_open_dm(
    app: tauri::AppHandle,
    counterpart: String,
    display_name: Option<String>,
) -> Result<db::Channel, String> {
    let counterpart = counterpart.trim();
    if counterpart.len() != 64 {
        return Err("Kein gültiger öffentlicher Schlüssel".into());
    }

    let db_state = app.state::<DbState>();
    let conn = db_state.conn.lock().map_err(|e| e.to_string())?;

    // Ohne ausdrücklich übergebenen Namen den aus dem Adressbuch nehmen.
    let name = display_name
        .filter(|value| !value.trim().is_empty())
        .or_else(|| db::contact_name(&conn, counterpart).ok().flatten());

    // Der eigene Pubkey ist bereits der Name der persönlichen Seite; eine DM
    // an sich selbst würde an der UNIQUE-Bedingung auf channels.name scheitern.
    if let Ok(Some((_, me))) = db::load_identity(&conn) {
        if counterpart == me {
            return Err("Mit sich selbst gibt es keine Direktnachricht".into());
        }
    }

    db::dm_channel(&conn, counterpart, name.as_deref()).map_err(|e| e.to_string())
}

/// Verschickt eine Direktnachricht (NIP-04) und legt sie lokal ab.
#[tauri::command]
async fn nostr_send_dm(
    app: tauri::AppHandle,
    counterpart: String,
    body: String,
) -> Result<String, String> {
    require_transport(&app, "nostr")?;

    let body = body.trim_end().to_string();
    if body.trim().is_empty() {
        return Err("Die Nachricht ist leer".into());
    }
    let counterpart = counterpart.trim().to_string();
    if counterpart.len() != 64 {
        return Err("Kein gültiger öffentlicher Schlüssel".into());
    }

    let keys = load_keys(&app).ok_or("Bitte zuerst eine Identität erzeugen")?;
    if counterpart == keys.public_hex() {
        return Err("Mit sich selbst gibt es keine Direktnachricht".into());
    }
    let sealed = nostr::dm::encrypt(&keys, &counterpart, &body).map_err(|e| e.to_string())?;

    let mut event = Event::draft(
        KIND_DM,
        vec![vec!["p".to_string(), counterpart.clone()]],
        sealed,
    );
    keys.sign(&mut event).map_err(|e| e.to_string())?;

    let outcomes = nostr::pool::publish(&relays_for(&app, true), &event).await;
    if outcomes.is_empty() {
        return Err("Kein Relais zum Senden eingerichtet".into());
    }
    if !outcomes.iter().any(|o| o.ok) {
        let reasons: Vec<String> = outcomes
            .iter()
            .map(|o| format!("{}: {}", o.relay, o.message))
            .collect();
        return Err(format!(
            "Kein Relais hat die Nachricht angenommen – {}",
            reasons.join("; ")
        ));
    }

    {
        let db_state = app.state::<DbState>();
        let conn = db_state.conn.lock().map_err(|e| e.to_string())?;
        let channel =
            db::dm_channel(&conn, &counterpart, None).map_err(|e| e.to_string())?;
        let profile = db::load_profile(&conn).unwrap_or_default();
        let post = NewPost {
            channel_id: channel.id,
            article_number: None,
            message_id: Some(event.id.clone()),
            subject: String::new(),
            author: if profile.alias.trim().is_empty() {
                "ich".into()
            } else {
                profile.alias
            },
            author_address: keys.public_hex(),
            date: chrono::DateTime::from_timestamp(event.created_at as i64, 0)
                .map(|d| d.to_rfc3339())
                .unwrap_or_default(),
            body,
            headers: None,
            in_reply_to: None,
            references: None,
            is_own: true,
        };
        db::store_post(&conn, &post).map_err(|e| e.to_string())?;
    }

    let _ = app.emit("nostr:incoming", &event.id);
    Ok(event.id)
}

/// Hinweis-Schlüssel für `hono-announce`. Leer heißt: alles anzeigen.
#[tauri::command]
fn db_get_announce(state: tauri::State<DbState>) -> Result<String, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    Ok(db::get_meta(&conn, "announce_pubkey")
        .map_err(|e| e.to_string())?
        .unwrap_or_default())
}

#[tauri::command]
fn db_set_announce(state: tauri::State<DbState>, value: String) -> Result<(), String> {
    let raw = value.trim();
    // npub ist der übliche Weg, ihn weiterzugeben; gespeichert wird hex.
    let normalized = if raw.starts_with("npub1") {
        Keys::public_from_npub(raw).map_err(|e| e.to_string())?
    } else if !raw.is_empty() && raw.len() != 64 {
        return Err("Der Schlüssel muss ein npub oder 64 Hex-Zeichen sein".into());
    } else {
        raw.to_string()
    };

    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    db::set_meta(&conn, "announce_pubkey", &normalized).map_err(|e| e.to_string())
}

#[tauri::command]
async fn nostr_restart(app: tauri::AppHandle) -> Result<(), String> {
    restart_subscription(app).await;
    Ok(())
}

// ---------------------------------------------------------------- Transport

/// Welcher Transport gerade aktiv ist: `nostr` oder `usenet`.
#[tauri::command]
fn db_get_transport(state: tauri::State<DbState>) -> Result<String, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let value = db::get_meta(&conn, "transport").map_err(|e| e.to_string())?;
    Ok(value.unwrap_or_else(|| "nostr".to_string()))
}

/// Umschalten: nur ein Transport ist aktiv. Beim Wechsel werden die
/// Verbindungen des anderen geschlossen, nicht nur ausgeblendet.
#[tauri::command]
async fn db_set_transport(app: tauri::AppHandle, transport: String) -> Result<String, String> {
    let value = match transport.trim() {
        "usenet" => "usenet",
        "nostr" => "nostr",
        other => return Err(format!("Unbekannter Transport: {other}")),
    };

    {
        let db_state = app.state::<DbState>();
        let conn = db_state.conn.lock().map_err(|e| e.to_string())?;
        db::set_meta(&conn, "transport", value).map_err(|e| e.to_string())?;
    }

    if value == "nostr" {
        // Usenet-Verbindung schließen, Relais-Abos aufbauen.
        {
            let state = app.state::<NntpState>();
            let mut guard = state.client.lock().await;
            if let Some(mut client) = guard.take() {
                client.quit().await;
            }
        }
        restart_subscription(app.clone()).await;
    } else {
        // Relais-Abos beenden, offene Usenet-Verbindung schließen.
        let state = app.state::<NostrState>();
        let mut inner = state.inner.lock().await;
        for handle in inner.subscriptions.drain(..) {
            handle.abort();
        }
        if let Some(handle) = inner.consumer.take() {
            handle.abort();
        }
        drop(inner);

        let nntp = app.state::<NntpState>();
        let mut guard = nntp.client.lock().await;
        if let Some(mut client) = guard.take() {
            client.quit().await;
        }
    }

    Ok(value.to_string())
}

// ---------------------------------------------------------------- Persönliche Seite

/// Veröffentlicht einen Beitrag ohne `h`-Tag: das ist ein normaler Nostr-Notizpost
/// auf der eigenen Pinnwand.
#[tauri::command]
async fn nostr_post_personal(app: tauri::AppHandle, body: String) -> Result<String, String> {
    require_transport(&app, "nostr")?;

    let body = body.trim_end().to_string();
    if body.trim().is_empty() {
        return Err("Die Nachricht ist leer".into());
    }

    let keys = load_keys(&app).ok_or("Bitte zuerst eine Identität erzeugen")?;

    let mut event = Event::draft(KIND_NOTE, vec![], body.clone());
    keys.sign(&mut event).map_err(|e| e.to_string())?;

    let outcomes = nostr::pool::publish(&relays_for(&app, true), &event).await;
    if outcomes.is_empty() {
        return Err("Kein Relais zum Senden eingerichtet".into());
    }
    if !outcomes.iter().any(|o| o.ok) {
        let reasons: Vec<String> = outcomes
            .iter()
            .map(|o| format!("{}: {}", o.relay, o.message))
            .collect();
        return Err(format!(
            "Kein Relais hat den Beitrag angenommen – {}",
            reasons.join("; ")
        ));
    }

    {
        let db_state = app.state::<DbState>();
        let conn = db_state.conn.lock().map_err(|e| e.to_string())?;
        let channel = db::personal_channel(&conn, &keys.public_hex()).map_err(|e| e.to_string())?;
        let profile = db::load_profile(&conn).unwrap_or_default();
        let author = if profile.alias.trim().is_empty() {
            "ich".to_string()
        } else {
            profile.alias
        };
        let post = NewPost {
            channel_id: channel.id,
            article_number: None,
            message_id: Some(event.id.clone()),
            subject: String::new(),
            author,
            author_address: keys.public_hex(),
            date: chrono::DateTime::from_timestamp(event.created_at as i64, 0)
                .map(|d| d.to_rfc3339())
                .unwrap_or_default(),
            body,
            headers: None,
            in_reply_to: None,
            references: None,
            is_own: true,
        };
        db::store_post(&conn, &post).map_err(|e| e.to_string())?;
    }

    let _ = app.emit("nostr:incoming", &event.id);
    Ok(event.id)
}

/// Kommentiert einen Beitrag der eigenen Seite (oder einen Kommentar dazu).
/// Veröffentlicht ein kind-1-Event mit e-Tag auf den Elternbeitrag und
/// p-Tags auf dessen Autor und mich.
#[tauri::command]
async fn nostr_comment(
    app: tauri::AppHandle,
    post_id: i64,
    body: String,
) -> Result<String, String> {
    require_transport(&app, "nostr")?;

    let body = body.trim_end().to_string();
    if body.trim().is_empty() {
        return Err("Die Nachricht ist leer".into());
    }

    let keys = load_keys(&app).ok_or("Bitte zuerst eine Identität erzeugen")?;
    let me = keys.public_hex();

    let (channel_id, parent_message_id, parent_author) = {
        let db_state = app.state::<DbState>();
        let conn = db_state.conn.lock().map_err(|e| e.to_string())?;
        let parent = db::find_post_by_id(&conn, post_id)
            .map_err(|e| e.to_string())?
            .ok_or("Beitrag nicht gefunden")?;
        let channel = db::load_channel(&conn, parent.channel_id)
            .map_err(|e| e.to_string())?
            .ok_or("Kanal nicht gefunden")?;
        if channel.scope != "personal" {
            return Err("Kommentare gibt es nur auf der eigenen Seite".into());
        }
        let message_id = parent
            .message_id
            .clone()
            .filter(|id| !id.is_empty())
            .ok_or("Der Beitrag hat keine Kennung")?;
        (channel.id, message_id, parent.author_address.clone())
    };

    let mut tags = vec![
        vec!["e".to_string(), parent_message_id.clone()],
        vec!["p".to_string(), me.clone()],
    ];
    if !parent_author.is_empty() && parent_author != me {
        tags.push(vec!["p".to_string(), parent_author]);
    }

    let mut event = Event::draft(KIND_NOTE, tags, body.clone());
    keys.sign(&mut event).map_err(|e| e.to_string())?;

    let outcomes = nostr::pool::publish(&relays_for(&app, true), &event).await;
    if outcomes.is_empty() {
        return Err("Kein Relais zum Senden eingerichtet".into());
    }
    if !outcomes.iter().any(|o| o.ok) {
        let reasons: Vec<String> = outcomes
            .iter()
            .map(|o| format!("{}: {}", o.relay, o.message))
            .collect();
        return Err(format!(
            "Kein Relais hat den Kommentar angenommen – {}",
            reasons.join("; ")
        ));
    }

    {
        let db_state = app.state::<DbState>();
        let conn = db_state.conn.lock().map_err(|e| e.to_string())?;
        let profile = db::load_profile(&conn).unwrap_or_default();
        let comment = NewPost {
            channel_id,
            article_number: None,
            message_id: Some(event.id.clone()),
            subject: String::new(),
            author: if profile.alias.trim().is_empty() {
                "ich".into()
            } else {
                profile.alias
            },
            author_address: me,
            date: chrono::DateTime::from_timestamp(event.created_at as i64, 0)
                .map(|d| d.to_rfc3339())
                .unwrap_or_default(),
            body,
            headers: serde_json::to_string(&event.tags).ok(),
            in_reply_to: Some(parent_message_id),
            references: None,
            is_own: true,
        };
        db::store_post(&conn, &comment).map_err(|e| e.to_string())?;
    }

    let _ = app.emit("nostr:incoming", &event.id);
    Ok(event.id)
}

/// Veröffentlicht den Steckbrief als kind 0.
#[tauri::command]
async fn nostr_publish_profile(app: tauri::AppHandle) -> Result<Vec<nostr::pool::PublishOutcome>, String> {
    require_transport(&app, "nostr")?;

    let keys = load_keys(&app).ok_or("Bitte zuerst eine Identität erzeugen")?;

    let profile = {
        let db_state = app.state::<DbState>();
        let conn = db_state.conn.lock().map_err(|e| e.to_string())?;
        db::load_profile(&conn).map_err(|e| e.to_string())?
    };

    let mut meta = serde_json::Map::new();
    if !profile.alias.trim().is_empty() {
        meta.insert("name".into(), serde_json::Value::String(profile.alias.trim().into()));
        meta.insert(
            "display_name".into(),
            serde_json::Value::String(profile.alias.trim().into()),
        );
    }
    if !profile.mail.trim().is_empty() {
        meta.insert("about".into(), serde_json::Value::String(profile.mail.trim().into()));
    }
    if !profile.avatar.trim().is_empty() {
        meta.insert(
            "picture".into(),
            serde_json::Value::String(profile.avatar.trim().into()),
        );
    }

    let mut event = Event::draft(
        KIND_PROFILE,
        vec![],
        serde_json::Value::Object(meta).to_string(),
    );
    keys.sign(&mut event).map_err(|e| e.to_string())?;

    Ok(nostr::pool::publish(&relays_for(&app, true), &event).await)
}

/// Setzt bzw. entfernt eine Emoji-Reaktion (NIP-25, kind 7).
#[tauri::command]
async fn nostr_react(app: tauri::AppHandle, post_id: i64, emoji: String) -> Result<bool, String> {
    require_transport(&app, "nostr")?;

    let emoji = emoji.trim().to_string();
    if emoji.is_empty() {
        return Err("Kein Emoji angegeben".into());
    }
    let keys = load_keys(&app).ok_or("Bitte zuerst eine Identität erzeugen")?;

    let (added, message_id) = {
        let db_state = app.state::<DbState>();
        let conn = db_state.conn.lock().map_err(|e| e.to_string())?;
        let message_id: Option<String> = conn
            .query_row(
                "SELECT message_id FROM posts WHERE id = ?1",
                rusqlite::params![post_id],
                |row| row.get(0),
            )
            .map_err(|e| e.to_string())?;
        let added = db::toggle_reaction(&conn, post_id, &emoji, &keys.public_hex())
            .map_err(|e| e.to_string())?;
        (added, message_id)
    };

    // Nur eine gesetzte Reaktion wird veröffentlicht. Beim Entfernen wird
    // lokal gelöscht, aber kein neues kind-7-Event verschickt (sonst würde
    // das Entfernen auf anderen Geräten als weitere Reaktion gelten).
    if added {
        if let Some(target) = message_id {
            let mut event = Event::draft(
                7,
                vec![vec!["e".to_string(), target]],
                emoji,
            );
            keys.sign(&mut event).map_err(|e| e.to_string())?;
            nostr::pool::publish(&relays_for(&app, true), &event).await;
        }
    }

    Ok(added)
}

/// Holt Steckbriefe (kind 0) für die Autoren, die gerade sichtbar sind.
/// Ersetzt das frühere globale Profil-Abo, das fremde Profile relayweit zog.
#[tauri::command]
async fn nostr_fetch_profiles(
    app: tauri::AppHandle,
    public_keys: Vec<String>,
) -> Result<usize, String> {
    use std::time::Duration;

    require_transport(&app, "nostr")?;

    let keys: Vec<String> = public_keys
        .into_iter()
        .filter(|key| key.len() == 64)
        .take(80)
        .collect();
    if keys.is_empty() {
        return Ok(0);
    }

    let relays = relays_for(&app, false);
    if relays.is_empty() {
        return Ok(0);
    }

    let filter = Filter::new().kinds(vec![KIND_PROFILE]).authors(keys).limit(120);
    let (tx, mut rx) = tokio::sync::mpsc::channel::<(String, Event)>(64);
    let handles = nostr::pool::RelayPool::subscribe(relays, vec![filter], tx);

    let mut updated = 0usize;
    let deadline = tokio::time::Instant::now() + Duration::from_secs(4);
    loop {
        let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
        if remaining.is_zero() {
            break;
        }
        match tokio::time::timeout(remaining, rx.recv()).await {
            Ok(Some((_relay, event))) => {
                let Ok(meta) = serde_json::from_str::<serde_json::Value>(&event.content) else {
                    continue;
                };
                let name = meta
                    .get("name")
                    .or_else(|| meta.get("display_name"))
                    .and_then(|v| v.as_str())
                    .map(str::to_string);
                let about = meta.get("about").and_then(|v| v.as_str());
                let picture = meta.get("picture").and_then(|v| v.as_str());

                let db_state = app.state::<DbState>();
                let Ok(conn) = db_state.conn.lock() else {
                    continue;
                };
                let _ = db::cache_profile(&conn, &event.pubkey, name.as_deref(), about, picture);
                if let Some(name) = name.as_deref().filter(|value| !value.trim().is_empty()) {
                    if db::apply_profile_name(&conn, &event.pubkey, name).unwrap_or(0) > 0 {
                        updated += 1;
                    }
                }
            }
            _ => break,
        }
    }

    for handle in handles {
        handle.abort();
    }

    Ok(updated)
}

/// Holt Reaktionen (kind 7) zu den sichtbaren Beiträgen. Kurzlebig und begrenzt:
/// nur die übergebenen Beitrags-IDs, nur Relais zum Lesen.
#[tauri::command]
async fn nostr_fetch_reactions(app: tauri::AppHandle, post_ids: Vec<i64>) -> Result<usize, String> {
    require_transport(&app, "nostr")?;

    use std::time::Duration;

    if post_ids.is_empty() {
        return Ok(0);
    }

    let targets = {
        let db_state = app.state::<DbState>();
        let conn = db_state.conn.lock().map_err(|e| e.to_string())?;
        db::message_ids_for_posts(&conn, &post_ids).map_err(|e| e.to_string())?
    };
    if targets.is_empty() {
        return Ok(0);
    }

    let relays = relays_for(&app, false);
    if relays.is_empty() {
        return Ok(0);
    }

    let mut by_message_id = std::collections::HashMap::new();
    for (post_id, message_id) in &targets {
        by_message_id.insert(message_id.clone(), *post_id);
    }

    let filter = Filter::new()
        .kinds(vec![7])
        .tag("e", targets.iter().map(|(_, m)| m.clone()).collect())
        .limit(300);

    let (tx, mut rx) = tokio::sync::mpsc::channel::<(String, Event)>(64);
    let handles = nostr::pool::RelayPool::subscribe(relays, vec![filter], tx);

    let mut incoming: Vec<(u64, i64, String, String)> = Vec::new();
    let deadline = tokio::time::Instant::now() + Duration::from_secs(4);
    loop {
        let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
        if remaining.is_zero() {
            break;
        }
        match tokio::time::timeout(remaining, rx.recv()).await {
            Ok(Some((_relay, event))) => {
                let Some(target) = event.first_tag("e") else {
                    continue;
                };
                let Some(post_id) = by_message_id.get(&target).copied() else {
                    continue;
                };
                let emoji = event.content.trim();
                if emoji.is_empty() || emoji.chars().count() > 8 {
                    continue;
                }
                incoming.push((
                    event.created_at,
                    post_id,
                    emoji.to_string(),
                    event.pubkey.clone(),
                ));
            }
            _ => break,
        }
    }

    // Älteste zuerst anwenden: hat jemand mehrfach reagiert, gewinnt die
    // neueste Reaktion.
    incoming.sort_by_key(|(created_at, ..)| *created_at);
    let mut added = 0usize;
    for (_created_at, post_id, emoji, author) in incoming {
        let db_state = app.state::<DbState>();
        let Ok(conn) = db_state.conn.lock() else {
            continue;
        };
        if db::add_reaction(&conn, post_id, &emoji, &author).unwrap_or(false) {
            added += 1;
        }
    }

    for handle in handles {
        handle.abort();
    }

    Ok(added)
}

// ---------------------------------------------------------------- News und Kontakte

#[derive(Debug, Serialize)]
pub struct NewsPayload {
    pub items: Vec<db::NewsItem>,
    pub since: String,
}

/// Beiträge aus abonnierten Gruppen seit dem letzten Besuch.
#[tauri::command]
fn db_news(state: tauri::State<DbState>, limit: Option<u32>) -> Result<NewsPayload, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let since = db::get_meta(&conn, "last_visit")
        .map_err(|e| e.to_string())?
        .unwrap_or_else(|| "1970-01-01T00:00:00Z".to_string());
    let transport = active_transport(&conn);
    let items =
        db::news_since(&conn, &transport, &since, limit.unwrap_or(60)).map_err(|e| e.to_string())?;
    Ok(NewsPayload { items, since })
}

/// Merkt sich den aktuellen Zeitpunkt als „letzter Besuch“.
#[tauri::command]
fn db_mark_visited(state: tauri::State<DbState>) -> Result<String, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let now = chrono::Utc::now().to_rfc3339();
    db::set_meta(&conn, "last_visit", &now).map_err(|e| e.to_string())?;
    Ok(now)
}

#[derive(Debug, Clone, Serialize)]
pub struct AuthorNote {
    pub id: String,
    pub created_at: u64,
    pub content: String,
}

/// Profil und Notizen einer fremden Person, einmalig geholt (nicht gespeichert).
#[tauri::command]
async fn nostr_fetch_author(
    app: tauri::AppHandle,
    public_key: String,
    limit: Option<u32>,
) -> Result<Vec<AuthorNote>, String> {
    require_transport(&app, "nostr")?;

    use std::time::Duration;

    let relays = relays_for(&app, false);
    if relays.is_empty() {
        return Err("Kein Relais eingerichtet".into());
    }

    let filter = Filter::new()
        .authors(vec![public_key])
        .kinds(vec![KIND_NOTE])
        .limit(limit.unwrap_or(30));

    let (tx, mut rx) = tokio::sync::mpsc::channel::<(String, Event)>(64);
    let handles = nostr::pool::RelayPool::subscribe(relays, vec![filter], tx);

    let mut notes = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let deadline = tokio::time::Instant::now() + Duration::from_secs(6);
    loop {
        let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
        if remaining.is_zero() {
            break;
        }
        match tokio::time::timeout(remaining, rx.recv()).await {
            Ok(Some((_relay, event))) => {
                // Nur Beiträge ohne Gruppenbezug gehören auf die persönliche Seite.
                if event.first_tag("h").is_some() {
                    continue;
                }
                // Dasselbe Event kommt von mehreren Relais – nur einmal zählen.
                if !seen.insert(event.id.clone()) {
                    continue;
                }
                notes.push(AuthorNote {
                    id: event.id,
                    created_at: event.created_at,
                    content: event.content,
                });
                if notes.len() >= limit.unwrap_or(30) as usize {
                    break;
                }
            }
            _ => break,
        }
    }
    for handle in handles {
        handle.abort();
    }

    notes.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    Ok(notes)
}

#[derive(Debug, Clone, Serialize)]
pub struct Contact {
    pub address: String,
    pub name: String,
    pub about: String,
    pub avatar: String,
    pub is_self: bool,
    pub is_blocked: bool,
}

/// Nur Menschen, die in den eigenen Gruppen geschrieben haben – keine
/// Fremdprofile von öffentlichen Relais.
#[tauri::command]
fn db_contacts(state: tauri::State<DbState>) -> Result<Vec<Contact>, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let me = db::load_identity(&conn)
        .map_err(|e| e.to_string())?
        .map(|(_, public)| public)
        .unwrap_or_default();

    let people = db::known_people(&conn, &me).map_err(|e| e.to_string())?;
    Ok(people
        .into_iter()
        .filter(|person| !person.is_blocked)
        .map(|person| Contact {
            address: person.address,
            name: person.name,
            about: person.about,
            avatar: person.avatar,
            is_self: person.is_self,
            is_blocked: person.is_blocked,
        })
        .collect())
}

#[tauri::command]
fn db_reactions(
    state: tauri::State<DbState>,
    post_id: i64,
) -> Result<Vec<db::ReactionSummary>, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let me = db::load_identity(&conn)
        .map_err(|e| e.to_string())?
        .map(|(_, public)| public)
        .unwrap_or_default();
    db::reactions_for(&conn, post_id, &me).map_err(|e| e.to_string())
}

#[tauri::command]
fn db_personal_channel(state: tauri::State<DbState>) -> Result<Option<db::Channel>, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let Some((_, public)) = db::load_identity(&conn).map_err(|e| e.to_string())? else {
        return Ok(None);
    };
    let channel = db::personal_channel(&conn, &public).map_err(|e| e.to_string())?;
    Ok(Some(channel))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(NntpState::default())
        .manage(NostrState::default())
        .setup(|app| {
            let app_data = app.path().app_data_dir().expect("App-Datenverzeichnis");
            let db_dir = app_data.join("database");
            fs::create_dir_all(&db_dir).expect("Datenbankverzeichnis anlegen");
            let db_path = db_dir.join("core.db");
            println!("📁 DB: {}", db_path.display());

            let mut conn = rusqlite::Connection::open(&db_path).expect("Datenbank öffnen");
            let version = db::init(&mut conn).expect("Schema initialisieren");
            println!("✅ Schema v{version}");
            app.manage(DbState {
                conn: std::sync::Mutex::new(conn),
            });

            let quit_i = MenuItem::with_id(app, "quit", "Beenden", true, None::<&str>)?;
            let show_i = MenuItem::with_id(app, "show", "Anzeigen", true, None::<&str>)?;
            let hide_i = MenuItem::with_id(app, "hide", "Ausblenden", true, None::<&str>)?;
            let refresh_i = MenuItem::with_id(app, "refresh", "Jetzt abgleichen", true, None::<&str>)?;

            let menu = Menu::with_items(app, &[&show_i, &hide_i, &refresh_i, &quit_i])?;

            // libappindicator-sys panikt, wenn keine AppIndicator-Bibliothek
            // installiert ist ("Failed to load ayatana-appindicator3"). Das ist
            // kein Grund, hono nicht zu starten: ohne Tray läuft die App
            // normal, nur eben ohne Tray-Symbol.
            let tray_ready = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                TrayIconBuilder::new()
                    .icon(app.default_window_icon().unwrap().clone())
                    .menu(&menu)
                    .on_menu_event(move |app, event| match event.id.as_ref() {
                        "quit" => app.exit(0),
                        "show" => {
                            if let Some(window) = app.get_webview_window("main") {
                                let _ = window.show();
                                let _ = window.set_focus();
                            }
                        }
                        "hide" => {
                            if let Some(window) = app.get_webview_window("main") {
                                let _ = window.hide();
                            }
                        }
                        // Die Oberfläche entscheidet, was zu tun ist: Relais-
                        // Abos erneuern (Nostr) oder Artikel laden (Usenet).
                        "refresh" => {
                            let _ = app.emit("hono:refresh", ());
                        }
                        _ => {}
                    })
                    .on_tray_icon_event(|tray, event| {
                        if let TrayIconEvent::Click {
                            button: MouseButton::Left,
                            button_state: MouseButtonState::Up,
                            ..
                        } = event
                        {
                            let app = tray.app_handle();
                            if let Some(window) = app.get_webview_window("main") {
                                if window.is_visible().unwrap_or(false) {
                                    let _ = window.hide();
                                } else {
                                    let _ = window.show();
                                    let _ = window.set_focus();
                                }
                            }
                        }
                    })
                    .build(app)
            }))
            .map(|result| result.is_ok())
            .unwrap_or(false);
            app.manage(TrayAvailable(tray_ready));
            if !tray_ready {
                eprintln!(
                    "Hinweis: Kein Tray verfügbar (libayatana-appindicator3 fehlt?). \
                     Schließen des Fensters beendet hono."
                );
            }

            // Bestehende Identität: Standardgruppen und Relais nachziehen.
            if load_keys(app.handle()).is_some() {
                if let Err(error) = ensure_basics(app.handle()) {
                    eprintln!("Grundlagen konnten nicht angelegt werden: {error}");
                }
            }

            // Relais-Abos nur aufbauen, wenn Nostr der aktive Transport ist.
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                let active = {
                    let db_state = handle.state::<DbState>();
                    let conn = db_state.conn.lock().ok();
                    conn.and_then(|conn| db::get_meta(&conn, "transport").ok().flatten())
                        .unwrap_or_else(|| "nostr".to_string())
                };
                if active == "nostr" {
                    restart_subscription(handle).await;
                }
            });

            Ok(())
        })
        .on_window_event(|window, event| {
            let has_tray = window
                .app_handle()
                .try_state::<TrayAvailable>()
                .map(|state| state.0)
                .unwrap_or(false);
            match event {
                // Schließen legt die App ins Tray; beendet wird nur über
                // „Beenden" im Tray-Menü. Ohne Tray gibt es keinen Weg zurück,
                // dann schließt das Fenster die App wie gewohnt.
                tauri::WindowEvent::CloseRequested { api, .. } => {
                    if has_tray {
                        let _ = window.hide();
                        api.prevent_close();
                    }
                }
                // Minimieren (auch über die Taskleiste) blendet ins Tray aus.
                // Beim Minimieren meldet das Fenster eine Größe von 0×0.
                tauri::WindowEvent::Resized(size) => {
                    if has_tray && size.width == 0 && size.height == 0 {
                        let _ = window.hide();
                    }
                }
                _ => {}
            }
        })
        .invoke_handler(tauri::generate_handler![
            db::db_get_profile,
            db::db_save_profile,
            db::db_get_server,
            db::db_save_server,
            db::db_list_channels,
            db::db_subscribe_channel,
            db::db_unsubscribe_channel,
            db::db_list_posts,
            nntp_connect,
            nntp_status,
            nntp_disconnect,
            nntp_list_groups,
            nntp_sync_channel,
            nntp_post,
            app_quit,
            check_update,
            nostr_status,
            nostr_generate_identity,
            nostr_import_identity,
            nostr_export_identity,
            nostr_create_group,
            nostr_new_group_id,
            nostr_join_group,
            nostr_post,
            nostr_restart,
            nostr_refresh,
            nostr_open_dm,
            nostr_send_dm,
            db_get_announce,
            db_set_announce,
            db_get_transport,
            db_set_transport,
            nostr_post_personal,
            nostr_comment,
            nostr_publish_profile,
            nostr_react,
            nostr_fetch_reactions,
            nostr_fetch_profiles,
            nostr_fetch_author,
            db_news,
            db_mark_visited,
            db_contacts,
            db_reactions,
            db_personal_channel,
            db::db_list_relays,
            db::db_add_relay,
            db::db_remove_relay,
            db::db_set_relay_enabled,
            db::db_list_blocked,
            db::db_block_group,
            db::db_unblock_group,
        ])
        .run(tauri::generate_context!())
        .expect("Tauri konnte nicht starten");
}
