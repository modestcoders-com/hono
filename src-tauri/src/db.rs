//! Datenbank-Schicht: Schema, Migration und typisierte Kommandos.
//!
//! Schema v2 ersetzt die alten, pro Channel dynamisch erzeugten Tabellen
//! (`posts_<channel>`) durch eine Tabelle `posts` mit `channel_id`.

use std::sync::Mutex;

use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

pub struct DbState {
    pub conn: Mutex<Connection>,
}

const SCHEMA_VERSION: i64 = 7;

const V2_SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS profile (
    id         INTEGER PRIMARY KEY CHECK (id = 1),
    alias      TEXT,
    mail       TEXT,
    avatar     TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS servers (
    id         INTEGER PRIMARY KEY CHECK (id = 1),
    host       TEXT NOT NULL,
    port       INTEGER NOT NULL,
    tls_mode   TEXT NOT NULL DEFAULT 'implicit',
    username   TEXT,
    password   TEXT,
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS channels (
    id           INTEGER PRIMARY KEY AUTOINCREMENT,
    name         TEXT NOT NULL UNIQUE,
    display_name TEXT,
    description  TEXT,
    subscribed   INTEGER NOT NULL DEFAULT 1,
    last_article INTEGER NOT NULL DEFAULT 0,
    created_at   TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS posts (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    channel_id      INTEGER NOT NULL REFERENCES channels(id) ON DELETE CASCADE,
    article_number  INTEGER,
    message_id      TEXT UNIQUE,
    subject         TEXT NOT NULL DEFAULT '',
    author          TEXT NOT NULL DEFAULT '',
    author_address  TEXT NOT NULL DEFAULT '',
    date            TEXT,
    body            TEXT NOT NULL DEFAULT '',
    headers         TEXT,
    in_reply_to     TEXT,
    references_list TEXT,
    is_own          INTEGER NOT NULL DEFAULT 0,
    created_at      TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_posts_channel ON posts(channel_id, article_number);
CREATE INDEX IF NOT EXISTS idx_posts_parent ON posts(channel_id, in_reply_to);

CREATE TABLE IF NOT EXISTS contacts (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    address    TEXT NOT NULL UNIQUE,
    name       TEXT,
    avatar     TEXT,
    is_blocked INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
"#;

/// Ab v3: Nostr. Der geheime Schlüssel liegt wie das Usenet-Passwort im Klartext
/// in der Datenbank (Dateirechte schützen sie); ein Keyring ist noch offen.
const V3_SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS relays (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    url        TEXT NOT NULL UNIQUE,
    can_read   INTEGER NOT NULL DEFAULT 1,
    can_write  INTEGER NOT NULL DEFAULT 1,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS nostr_identity (
    id         INTEGER PRIMARY KEY CHECK (id = 1),
    secret     TEXT NOT NULL,
    public     TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);
"#;

/// Ab v4: unerwünschte Gruppen ausblenden (Wildmat: `*`, `?`).
const V4_SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS blocked_groups (
    pattern    TEXT PRIMARY KEY,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
"#;

/// Ab v5: persönliche Seite, Reaktionen und Zeitstempel für „seit letztem Besuch“.
const V5_SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS app_meta (
    key   TEXT PRIMARY KEY,
    value TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS reactions (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    post_id    INTEGER NOT NULL REFERENCES posts(id) ON DELETE CASCADE,
    emoji      TEXT NOT NULL,
    author     TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    UNIQUE(post_id, emoji, author)
);
"#;

/// Ab v6: Profile werden zwischengespeichert, aber die Kontaktliste speist sich
/// nur aus Menschen, die tatsächlich in den eigenen Gruppen geschrieben haben.
/// Vorher landeten 200 Fremdprofile von öffentlichen Relais in der Liste.
/// Ab v7: Sichtbarkeit von Gruppen. `private` heißt: nicht im Verzeichnis,
/// wird nur über Direktnachricht weitergegeben. Die Inhalte bleiben lesbar,
/// wer die Gruppen-ID kennt.
const V7_SCHEMA: &str = r#"
"#;

const V6_SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS profile_cache (
    pubkey     TEXT PRIMARY KEY,
    name       TEXT,
    about      TEXT,
    avatar     TEXT,
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);
"#;

// ---------------------------------------------------------------- Typen

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Profile {
    #[serde(default)]
    pub alias: String,
    #[serde(default)]
    pub mail: String,
    #[serde(default)]
    pub avatar: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerInput {
    pub host: String,
    #[serde(default = "default_port")]
    pub port: u16,
    #[serde(default = "default_tls")]
    pub tls_mode: String,
    #[serde(default)]
    pub username: Option<String>,
    /// `None` oder leer: bestehendes Passwort behalten.
    #[serde(default)]
    pub password: Option<String>,
}

fn default_port() -> u16 {
    563
}

fn default_tls() -> String {
    "implicit".into()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredServer {
    pub host: String,
    pub port: u16,
    pub tls_mode: String,
    pub username: Option<String>,
    pub password: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerView {
    pub host: String,
    pub port: u16,
    pub tls_mode: String,
    pub username: Option<String>,
    pub has_password: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Channel {
    pub id: i64,
    pub name: String,
    pub display_name: String,
    pub description: String,
    pub subscribed: bool,
    pub last_article: i64,
    /// `nntp` oder `nostr`.
    pub transport: String,
    /// `group`, `personal` (eigene Pinnwand), `directory` (Gruppenverzeichnis)
    /// oder `dm` (Direktnachricht).
    pub scope: String,
    /// `public` oder `private`.
    pub visibility: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Post {
    pub id: i64,
    pub channel_id: i64,
    pub article_number: Option<i64>,
    pub message_id: Option<String>,
    pub subject: String,
    pub author: String,
    pub author_address: String,
    pub date: String,
    pub body: String,
    pub in_reply_to: Option<String>,
    pub references: Option<String>,
    pub is_own: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewPost {
    pub channel_id: i64,
    #[serde(default)]
    pub article_number: Option<i64>,
    #[serde(default)]
    pub message_id: Option<String>,
    #[serde(default)]
    pub subject: String,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub author_address: String,
    #[serde(default)]
    pub date: String,
    #[serde(default)]
    pub body: String,
    #[serde(default)]
    pub headers: Option<String>,
    #[serde(default)]
    pub in_reply_to: Option<String>,
    #[serde(default)]
    pub references: Option<String>,
    #[serde(default)]
    pub is_own: bool,
}

// ---------------------------------------------------------------- Init / Migration

pub fn init(conn: &mut Connection) -> rusqlite::Result<i64> {
    conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON;")?;

    let version: i64 = conn.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    if version < 2 {
        migrate_to_v2(conn)?;
    }
    if version < 3 {
        migrate_to_v3(conn)?;
    }
    if version < 4 {
        migrate_to_v4(conn)?;
    }
    if version < 5 {
        migrate_to_v5(conn)?;
    }
    if version < 6 {
        migrate_to_v6(conn)?;
    }
    if version < 7 {
        migrate_to_v7(conn)?;
    }
    Ok(SCHEMA_VERSION)
}

fn table_exists(conn: &Connection, name: &str) -> rusqlite::Result<bool> {
    let count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name = ?1 COLLATE NOCASE",
        params![name],
        |row| row.get(0),
    )?;
    Ok(count > 0)
}

/// Schema v1 hatte Tabellen pro Channel und eine feste `Settings`-Tabelle.
/// Diese Daten sind Entwicklungsreste; nur das Profil wird übernommen.
fn migrate_to_v2(conn: &mut Connection) -> rusqlite::Result<()> {
    let tx = conn.transaction()?;

    let legacy_profile: Option<(Option<String>, Option<String>, Option<String>)> =
        if table_exists(&tx, "User")? {
            tx.query_row(
                "SELECT avatar, account, mail FROM User LIMIT 1",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .optional()?
        } else {
            None
        };

    let mut tables: Vec<String> = Vec::new();
    {
        let mut stmt = tx.prepare("SELECT name FROM sqlite_master WHERE type='table'")?;
        let rows = stmt.query_map([], |row| row.get::<_, String>(0))?;
        for name in rows {
            tables.push(name?);
        }
    }

    for name in tables {
        let lower = name.to_ascii_lowercase();
        let legacy = matches!(lower.as_str(), "user" | "settings" | "channels" | "contacts")
            || lower.starts_with("posts_")
            || lower.starts_with("replies_");
        if legacy {
            let quoted = name.replace('"', "\"\"");
            tx.execute_batch(&format!("DROP TABLE IF EXISTS \"{quoted}\""))?;
        }
    }

    tx.execute_batch(V2_SCHEMA)?;

    if let Some((avatar, alias, mail)) = legacy_profile {
        tx.execute(
            "INSERT INTO profile (id, alias, mail, avatar) VALUES (1, ?1, ?2, ?3)",
            params![alias, mail, avatar],
        )?;
    }

    tx.pragma_update(None, "user_version", 2)?;
    tx.commit()?;
    Ok(())
}

fn column_exists(conn: &Connection, table: &str, column: &str) -> rusqlite::Result<bool> {
    let mut stmt = conn.prepare(&format!("PRAGMA table_info({table})"))?;
    let mut rows = stmt.query([])?;
    while let Some(row) = rows.next()? {
        let name: String = row.get(1)?;
        if name.eq_ignore_ascii_case(column) {
            return Ok(true);
        }
    }
    Ok(false)
}

fn migrate_to_v3(conn: &mut Connection) -> rusqlite::Result<()> {
    let needs_column = !column_exists(conn, "channels", "transport")?;

    let tx = conn.transaction()?;
    if needs_column {
        tx.execute_batch(
            "ALTER TABLE channels ADD COLUMN transport TEXT NOT NULL DEFAULT 'nntp'",
        )?;
    }
    tx.execute_batch(V3_SCHEMA)?;
    tx.execute_batch(
        "CREATE INDEX IF NOT EXISTS idx_channels_transport ON channels(transport, subscribed)",
    )?;
    tx.pragma_update(None, "user_version", 3)?;
    tx.commit()?;
    Ok(())
}

fn migrate_to_v4(conn: &mut Connection) -> rusqlite::Result<()> {
    let tx = conn.transaction()?;
    tx.execute_batch(V4_SCHEMA)?;
    tx.pragma_update(None, "user_version", 4)?;
    tx.commit()?;
    Ok(())
}

fn migrate_to_v7(conn: &mut Connection) -> rusqlite::Result<()> {
    let needs_column = !column_exists(conn, "channels", "visibility")?;

    let tx = conn.transaction()?;
    if needs_column {
        tx.execute_batch(
            "ALTER TABLE channels ADD COLUMN visibility TEXT NOT NULL DEFAULT 'public'",
        )?;
    }
    tx.execute_batch(V7_SCHEMA)?;
    tx.pragma_update(None, "user_version", 7)?;
    tx.commit()?;
    Ok(())
}

fn migrate_to_v6(conn: &mut Connection) -> rusqlite::Result<()> {
    let tx = conn.transaction()?;
    tx.execute_batch(V6_SCHEMA)?;
    tx.pragma_update(None, "user_version", 6)?;
    tx.commit()?;
    Ok(())
}

fn migrate_to_v5(conn: &mut Connection) -> rusqlite::Result<()> {
    let needs_scope = !column_exists(conn, "channels", "scope")?;

    let tx = conn.transaction()?;
    if needs_scope {
        // `group` = normale Gruppe, `personal` = eigene Pinnwand, `directory` = Verzeichnis.
        tx.execute_batch(
            "ALTER TABLE channels ADD COLUMN scope TEXT NOT NULL DEFAULT 'group'",
        )?;
    }
    tx.execute_batch(V5_SCHEMA)?;
    tx.execute_batch(
        "CREATE INDEX IF NOT EXISTS idx_reactions_post ON reactions(post_id, emoji)",
    )?;
    if table_exists(&tx, "posts")? {
        tx.execute_batch("CREATE INDEX IF NOT EXISTS idx_posts_created ON posts(created_at)")?;
    }
    tx.pragma_update(None, "user_version", 5)?;
    tx.commit()?;
    Ok(())
}

// ---------------------------------------------------------------- Kommandos: Profil

#[tauri::command]
pub fn db_get_profile(state: tauri::State<DbState>) -> Result<Profile, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    load_profile(&conn).map_err(|e| e.to_string())
}

pub fn load_profile(conn: &Connection) -> rusqlite::Result<Profile> {
    let profile = conn
        .query_row(
            "SELECT alias, mail, avatar FROM profile WHERE id = 1",
            [],
            |row| {
                Ok(Profile {
                    alias: row.get::<_, Option<String>>(0)?.unwrap_or_default(),
                    mail: row.get::<_, Option<String>>(1)?.unwrap_or_default(),
                    avatar: row.get::<_, Option<String>>(2)?.unwrap_or_default(),
                })
            },
        )
        .optional()?;
    Ok(profile.unwrap_or_default())
}

#[tauri::command]
pub fn db_save_profile(state: tauri::State<DbState>, profile: Profile) -> Result<(), String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO profile (id, alias, mail, avatar) VALUES (1, ?1, ?2, ?3)
         ON CONFLICT(id) DO UPDATE SET
             alias = excluded.alias,
             mail = excluded.mail,
             avatar = excluded.avatar,
             updated_at = datetime('now')",
        params![profile.alias, profile.mail, profile.avatar],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

// ---------------------------------------------------------------- Kommandos: Server

#[tauri::command]
pub fn db_get_server(state: tauri::State<DbState>) -> Result<Option<ServerView>, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let stored = load_server(&conn).map_err(|e| e.to_string())?;
    Ok(stored.map(|s| ServerView {
        has_password: s.password.as_deref().map(|p| !p.is_empty()).unwrap_or(false),
        host: s.host,
        port: s.port,
        tls_mode: s.tls_mode,
        username: s.username,
    }))
}

/// Ein leeres Passwortfeld bedeutet: gespeichertes Passwort behalten.
fn merge_password(existing: Option<String>, input: Option<&str>) -> Option<String> {
    match input.map(str::trim) {
        Some(value) if !value.is_empty() => Some(value.to_string()),
        _ => existing,
    }
}

#[tauri::command]
pub fn db_save_server(state: tauri::State<DbState>, server: ServerInput) -> Result<(), String> {    let conn = state.conn.lock().map_err(|e| e.to_string())?;

    let existing = load_server(&conn).map_err(|e| e.to_string())?;
    let password = merge_password(existing.and_then(|s| s.password), server.password.as_deref());

    conn.execute(
        "INSERT INTO servers (id, host, port, tls_mode, username, password)
         VALUES (1, ?1, ?2, ?3, ?4, ?5)
         ON CONFLICT(id) DO UPDATE SET
             host = excluded.host,
             port = excluded.port,
             tls_mode = excluded.tls_mode,
             username = excluded.username,
             password = excluded.password,
             updated_at = datetime('now')",
        params![
            server.host.trim(),
            server.port,
            server.tls_mode,
            server.username,
            password
        ],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn load_server(conn: &Connection) -> rusqlite::Result<Option<StoredServer>> {
    conn.query_row(
        "SELECT host, port, tls_mode, username, password FROM servers WHERE id = 1",
        [],
        |row| {
            Ok(StoredServer {
                host: row.get(0)?,
                port: row.get::<_, i64>(1)? as u16,
                tls_mode: row.get(2)?,
                username: row.get(3)?,
                password: row.get(4)?,
            })
        },
    )
    .optional()
}

// ---------------------------------------------------------------- Kommandos: Channels

fn row_to_channel(row: &rusqlite::Row<'_>) -> rusqlite::Result<Channel> {
    let name: String = row.get(1)?;
    let display: Option<String> = row.get(2)?;
    let transport: Option<String> = row.get(6)?;
    let scope: Option<String> = row.get(7)?;
    let visibility: Option<String> = row.get(8)?;
    Ok(Channel {
        id: row.get(0)?,
        display_name: display
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| name.clone()),
        name,
        description: row.get::<_, Option<String>>(3)?.unwrap_or_default(),
        subscribed: row.get::<_, i64>(4)? != 0,
        last_article: row.get(5)?,
        transport: transport.unwrap_or_else(|| "nntp".into()),
        scope: scope.unwrap_or_else(|| "group".into()),
        visibility: visibility.unwrap_or_else(|| "public".into()),
    })
}

pub fn list_channels_inner(conn: &Connection) -> rusqlite::Result<Vec<Channel>> {
    list_channels_query(conn, false)
}

fn list_channels_query(conn: &Connection, include_unsubscribed: bool) -> rusqlite::Result<Vec<Channel>> {
    let sql = if include_unsubscribed {
        "SELECT id, name, display_name, description, subscribed, last_article, transport, scope, visibility FROM channels ORDER BY name"
    } else {
        "SELECT id, name, display_name, description, subscribed, last_article, transport, scope, visibility FROM channels WHERE subscribed = 1 ORDER BY name"
    };
    let mut stmt = conn.prepare(sql)?;
    let rows = stmt.query_map([], row_to_channel)?.collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(rows)
}

#[tauri::command]
pub fn db_list_channels(
    state: tauri::State<DbState>,
    include_unsubscribed: Option<bool>,
) -> Result<Vec<Channel>, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    list_channels_query(&conn, include_unsubscribed.unwrap_or(false))
        .map_err(|e| e.to_string())
}

pub fn subscribe_channel_inner(
    conn: &Connection,
    name: &str,
    display_name: Option<&str>,
    description: Option<&str>,
    transport: &str,
) -> Result<Channel, String> {
    subscribe_channel_full(conn, name, display_name, description, transport, "group", "public")
}

pub fn subscribe_channel_scoped(
    conn: &Connection,
    name: &str,
    display_name: Option<&str>,
    description: Option<&str>,
    transport: &str,
    scope: &str,
) -> Result<Channel, String> {
    subscribe_channel_full(conn, name, display_name, description, transport, scope, "public")
}

#[allow(clippy::too_many_arguments)]
pub fn subscribe_channel_full(
    conn: &Connection,
    name: &str,
    display_name: Option<&str>,
    description: Option<&str>,
    transport: &str,
    scope: &str,
    visibility: &str,
) -> Result<Channel, String> {
    let name = name.trim().to_string();
    if name.is_empty() {
        return Err("Gruppenname fehlt".into());
    }
    if transport == "nostr" {
        validate_group_id(&name)?;
    }
    if !matches!(transport, "nntp" | "nostr") {
        return Err(format!("Unbekannter Transport: {transport}"));
    }

    conn.execute(
        "INSERT INTO channels (name, display_name, description, subscribed, transport, scope, visibility)
         VALUES (?1, ?2, ?3, 1, ?4, ?5, ?6)
         ON CONFLICT(name) DO UPDATE SET
             subscribed = 1,
             transport = excluded.transport,
             scope = excluded.scope,
             visibility = excluded.visibility,
             display_name = COALESCE(excluded.display_name, channels.display_name),
             description = COALESCE(excluded.description, channels.description)",
        params![name, display_name, description, transport, scope, visibility],
    )
    .map_err(|e| e.to_string())?;

    conn.query_row(
        "SELECT id, name, display_name, description, subscribed, last_article, transport, scope, visibility FROM channels WHERE name = ?1",
        params![name],
        row_to_channel,
    )
    .map_err(|e| e.to_string())
}

/// Legt einen Kanal nur an, wenn es ihn noch nicht gibt. Ein bereits
/// abbestellter Kanal bleibt abbestellt – so kommen die Standardgruppen nach
/// dem Entfernen nicht bei jedem Start zurück.
pub fn ensure_channel_once(
    conn: &Connection,
    name: &str,
    display_name: Option<&str>,
    description: Option<&str>,
    transport: &str,
    scope: &str,
    visibility: &str,
) -> Result<Channel, String> {
    let name = name.trim().to_string();
    if transport == "nostr" {
        validate_group_id(&name)?;
    }
    conn.execute(
        "INSERT INTO channels (name, display_name, description, subscribed, transport, scope, visibility)
         VALUES (?1, ?2, ?3, 1, ?4, ?5, ?6)
         ON CONFLICT(name) DO UPDATE SET
             display_name = COALESCE(channels.display_name, excluded.display_name),
             description = COALESCE(channels.description, excluded.description)",
        params![name, display_name, description, transport, scope, visibility],
    )
    .map_err(|e| e.to_string())?;

    conn.query_row(
        "SELECT id, name, display_name, description, subscribed, last_article, transport, scope, visibility FROM channels WHERE name = ?1",
        params![name],
        row_to_channel,
    )
    .map_err(|e| e.to_string())
}

/// Kanal per Name, auch wenn er abbestellt ist. Das Verzeichnis wird lokal
/// gespeichert, obwohl `hono-groups` nicht in der Seitenleiste steht.
pub fn channel_id_by_name(
    conn: &Connection,
    name: &str,
    transport: &str,
) -> rusqlite::Result<Option<i64>> {
    conn.query_row(
        "SELECT id FROM channels WHERE name = ?1 AND transport = ?2",
        params![name, transport],
        |row| row.get(0),
    )
    .optional()
}

#[tauri::command]
pub fn db_subscribe_channel(
    state: tauri::State<DbState>,
    name: String,
    display_name: Option<String>,
    description: Option<String>,
    transport: Option<String>,
    visibility: Option<String>,) -> Result<Channel, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let transport = match transport.as_deref().map(str::trim) {
        Some("nostr") => "nostr",
        Some("nntp") | None => "nntp",
        Some(other) => return Err(format!("Unbekannter Transport: {other}")),
    };
    let visibility = match visibility.as_deref().map(str::trim) {
        Some("private") => "private",
        _ => "public",
    };
    subscribe_channel_full(
        &conn,
        &name,
        display_name.as_deref(),
        description.as_deref(),
        transport,
        "group",
        visibility,
    )
}

#[tauri::command]
pub fn db_unsubscribe_channel(state: tauri::State<DbState>, id: i64) -> Result<(), String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    conn.execute("UPDATE channels SET subscribed = 0 WHERE id = ?1", params![id])
        .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn load_channel(conn: &Connection, id: i64) -> rusqlite::Result<Option<Channel>> {
    conn.query_row(
        "SELECT id, name, display_name, description, subscribed, last_article, transport, scope, visibility FROM channels WHERE id = ?1",
        params![id],
        row_to_channel,
    )
    .optional()
}

pub fn set_last_article(conn: &Connection, id: i64, article: i64) -> rusqlite::Result<()> {
    conn.execute(
        "UPDATE channels SET last_article = MAX(last_article, ?2) WHERE id = ?1",
        params![id, article],
    )?;
    Ok(())
}

// ---------------------------------------------------------------- Kommandos: Posts

fn row_to_post(row: &rusqlite::Row<'_>) -> rusqlite::Result<Post> {
    Ok(Post {
        id: row.get(0)?,
        channel_id: row.get(1)?,
        article_number: row.get(2)?,
        message_id: row.get(3)?,
        subject: row.get::<_, Option<String>>(4)?.unwrap_or_default(),
        author: row.get::<_, Option<String>>(5)?.unwrap_or_default(),
        author_address: row.get::<_, Option<String>>(6)?.unwrap_or_default(),
        date: row.get::<_, Option<String>>(7)?.unwrap_or_default(),
        body: row.get::<_, Option<String>>(8)?.unwrap_or_default(),
        in_reply_to: row.get(9)?,
        references: row.get(10)?,
        is_own: row.get::<_, i64>(11)? != 0,
    })
}

const POST_COLUMNS: &str =
    "id, channel_id, article_number, message_id, subject, author, author_address, date, body, in_reply_to, references_list, is_own";

#[tauri::command]
pub fn db_list_posts(state: tauri::State<DbState>, channel_id: i64) -> Result<Vec<Post>, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    list_posts(&conn, channel_id).map_err(|e| e.to_string())
}

pub fn list_posts(conn: &Connection, channel_id: i64) -> rusqlite::Result<Vec<Post>> {
    let sql = format!(
        "SELECT {POST_COLUMNS} FROM posts WHERE channel_id = ?1
         ORDER BY article_number IS NULL, article_number ASC, id ASC"
    );
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt
        .query_map(params![channel_id], row_to_post)?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(rows)
}

/// Legt einen Beitrag an oder aktualisiert ihn. Gibt `true` zurück, wenn er neu war.
pub fn store_post(conn: &Connection, post: &NewPost) -> rusqlite::Result<bool> {
    if let Some(message_id) = post.message_id.as_deref().filter(|m| !m.is_empty()) {
        let existing: Option<i64> = conn
            .query_row(
                "SELECT id FROM posts WHERE message_id = ?1",
                params![message_id],
                |row| row.get(0),
            )
            .optional()?;

        if let Some(id) = existing {
            conn.execute(
                "UPDATE posts SET
                     article_number = COALESCE(?2, article_number),
                     subject = CASE WHEN ?3 = '' THEN subject ELSE ?3 END,
                     author = CASE WHEN ?4 = '' THEN author ELSE ?4 END,
                     author_address = CASE WHEN ?5 = '' THEN author_address ELSE ?5 END,
                     date = COALESCE(NULLIF(?6, ''), date),
                     body = CASE WHEN ?7 = '' THEN body ELSE ?7 END,
                     headers = COALESCE(?8, headers),
                     in_reply_to = COALESCE(?9, in_reply_to),
                     references_list = COALESCE(?10, references_list)
                 WHERE id = ?1",
                params![
                    id,
                    post.article_number,
                    post.subject,
                    post.author,
                    post.author_address,
                    post.date,
                    post.body,
                    post.headers,
                    post.in_reply_to,
                    post.references,
                ],
            )?;
            return Ok(false);
        }
    }

    conn.execute(
        "INSERT INTO posts
             (channel_id, article_number, message_id, subject, author, author_address,
              date, body, headers, in_reply_to, references_list, is_own)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
        params![
            post.channel_id,
            post.article_number,
            post.message_id,
            post.subject,
            post.author,
            post.author_address,
            post.date,
            post.body,
            post.headers,
            post.in_reply_to,
            post.references,
            post.is_own as i64,
        ],
    )?;
    Ok(true)
}

// ---------------------------------------------------------------- Nostr: Gruppen, Relais, Identität

/// Gruppen-IDs werden als `h`-Tag verschickt und landen in Filtern.
/// Deshalb nur harmlose Zeichen und keine Leerzeichen.
pub fn validate_group_id(name: &str) -> Result<(), String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("Gruppen-ID fehlt".into());
    }
    if name.chars().count() > 64 {
        return Err("Gruppen-ID darf höchstens 64 Zeichen haben".into());
    }
    if !name
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    {
        return Err("Gruppen-ID darf nur Buchstaben, Ziffern, - _ und . enthalten".into());
    }
    Ok(())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Relay {
    pub id: i64,
    pub url: String,
    pub can_read: bool,
    pub can_write: bool,
}

fn row_to_relay(row: &rusqlite::Row<'_>) -> rusqlite::Result<Relay> {
    Ok(Relay {
        id: row.get(0)?,
        url: row.get(1)?,
        can_read: row.get::<_, i64>(2)? != 0,
        can_write: row.get::<_, i64>(3)? != 0,
    })
}

/// `wss://` ergänzen, Slash am Ende entfernen, Schema prüfen.
pub fn normalize_relay_url(input: &str) -> Result<String, String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err("Relais-Adresse fehlt".into());
    }
    let with_scheme = if trimmed.starts_with("wss://") || trimmed.starts_with("ws://") {
        trimmed.to_string()
    } else if trimmed.contains("://") {
        return Err("Relais muss mit wss:// oder ws:// beginnen".into());
    } else {
        format!("wss://{trimmed}")
    };
    let url = with_scheme.trim_end_matches('/').to_string();
    let host = url
        .split_once("://")
        .map(|(_, rest)| rest)
        .unwrap_or_default();
    if host.is_empty() || host.contains(' ') {
        return Err("Relais-Adresse ist unvollständig".into());
    }
    Ok(url)
}

pub fn list_relays(conn: &Connection) -> rusqlite::Result<Vec<Relay>> {
    let mut stmt =
        conn.prepare("SELECT id, url, can_read, can_write FROM relays ORDER BY url")?;
    let rows = stmt.query_map([], row_to_relay)?.collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(rows)
}

pub fn write_relays(conn: &Connection) -> rusqlite::Result<Vec<String>> {
    let mut stmt = conn.prepare("SELECT url FROM relays WHERE can_write = 1 ORDER BY url")?;
    let rows = stmt.query_map([], |row| row.get(0))?.collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(rows)
}

pub fn read_relays(conn: &Connection) -> rusqlite::Result<Vec<String>> {
    let mut stmt = conn.prepare("SELECT url FROM relays WHERE can_read = 1 ORDER BY url")?;
    let rows = stmt.query_map([], |row| row.get(0))?.collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(rows)
}

#[tauri::command]
pub fn db_list_relays(state: tauri::State<DbState>) -> Result<Vec<Relay>, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    list_relays(&conn).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn db_add_relay(state: tauri::State<DbState>, url: String) -> Result<Relay, String> {
    let url = normalize_relay_url(&url)?;
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    conn.execute("INSERT OR IGNORE INTO relays (url) VALUES (?1)", params![url])
        .map_err(|e| e.to_string())?;
    conn.query_row(
        "SELECT id, url, can_read, can_write FROM relays WHERE url = ?1",
        params![url],
        row_to_relay,
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn db_remove_relay(state: tauri::State<DbState>, id: i64) -> Result<(), String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM relays WHERE id = ?1", params![id])
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn db_set_relay_enabled(
    state: tauri::State<DbState>,
    id: i64,
    can_read: bool,
    can_write: bool,
) -> Result<(), String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "UPDATE relays SET can_read = ?2, can_write = ?3 WHERE id = ?1",
        params![id, can_read as i64, can_write as i64],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn load_identity(conn: &Connection) -> rusqlite::Result<Option<(String, String)>> {
    conn.query_row(
        "SELECT secret, public FROM nostr_identity WHERE id = 1",
        [],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )
    .optional()
}

pub fn save_identity(conn: &Connection, secret: &str, public: &str) -> rusqlite::Result<()> {
    conn.execute(
        "INSERT INTO nostr_identity (id, secret, public) VALUES (1, ?1, ?2)
         ON CONFLICT(id) DO UPDATE SET
             secret = excluded.secret,
             public = excluded.public,
             updated_at = datetime('now')",
        params![secret, public],
    )?;
    Ok(())
}

pub fn update_channel_meta(
    conn: &Connection,
    name: &str,
    display_name: Option<&str>,
    description: Option<&str>,
) -> rusqlite::Result<()> {
    conn.execute(
        "UPDATE channels SET
             display_name = COALESCE(?2, display_name),
             description = COALESCE(?3, description)
         WHERE name = ?1 AND transport = 'nostr'",
        params![name, display_name, description],
    )?;
    Ok(())
}

pub fn upsert_contact(
    conn: &Connection,
    address: &str,
    name: Option<&str>,
    avatar: Option<&str>,
) -> rusqlite::Result<()> {
    conn.execute(
        "INSERT INTO contacts (address, name, avatar) VALUES (?1, ?2, ?3)
         ON CONFLICT(address) DO UPDATE SET
             name = COALESCE(excluded.name, contacts.name),
             avatar = COALESCE(excluded.avatar, contacts.avatar)",
        params![address, name, avatar],
    )?;
    Ok(())
}

pub fn cache_profile(
    conn: &Connection,
    pubkey: &str,
    name: Option<&str>,
    about: Option<&str>,
    avatar: Option<&str>,
) -> rusqlite::Result<()> {
    conn.execute(
        "INSERT INTO profile_cache (pubkey, name, about, avatar) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(pubkey) DO UPDATE SET
             name = COALESCE(excluded.name, profile_cache.name),
             about = COALESCE(excluded.about, profile_cache.about),
             avatar = COALESCE(excluded.avatar, profile_cache.avatar),
             updated_at = datetime('now')",
        params![pubkey, name, about, avatar],
    )?;
    Ok(())
}

/// Bis das Profil bekannt ist, steht im Beitrag der Anfang des Schlüssels.
/// Sobald der Name eintrifft, wird er nachgetragen.
pub fn apply_profile_name(conn: &Connection, pubkey: &str, name: &str) -> rusqlite::Result<usize> {
    conn.execute(
        "UPDATE posts SET author = ?2
         WHERE author_address = ?1
           AND (author = '' OR author = substr(?1, 1, 12))",
        params![pubkey, name],
    )
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KnownPerson {
    pub address: String,
    pub name: String,
    pub about: String,
    pub avatar: String,
    pub is_self: bool,
    pub is_blocked: bool,
}

/// Menschen, die in den eigenen Nostr-Gruppen oder Direktnachrichten
/// geschrieben haben – plus man selbst. Usenet-Autoren bleiben draußen: ihre
/// Adresse ist eine Mailadresse, ihr Profil gibt es nicht auf Relais.
pub fn known_people(conn: &Connection, me: &str) -> rusqlite::Result<Vec<KnownPerson>> {
    let own = load_profile(conn).unwrap_or_default();
    let mut stmt = conn.prepare(
        "SELECT DISTINCT p.author_address,
                COALESCE(c.name, ''),
                COALESCE(c.about, ''),
                COALESCE(c.avatar, ''),
                COALESCE(k.is_blocked, 0)
         FROM posts p
         JOIN channels ch ON ch.id = p.channel_id
         LEFT JOIN profile_cache c ON c.pubkey = p.author_address
         LEFT JOIN contacts k ON k.address = p.author_address
         WHERE ch.scope IN ('group', 'dm')
           AND ch.transport = 'nostr'
           AND p.author_address IS NOT NULL
           AND p.author_address <> ''
         ORDER BY c.name COLLATE NOCASE, p.author_address",
    )?;
    let mut people = stmt
        .query_map([], |row| {
            let address: String = row.get(0)?;
            Ok(KnownPerson {
                is_self: address == me,
                address,
                name: row.get(1)?,
                about: row.get(2)?,
                avatar: row.get(3)?,
                is_blocked: row.get::<_, i64>(4)? != 0,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    // Das eigene Profil steht in `profile`, nicht im Profil-Cache: Name und
    // Avatar für die eigene Karte von dort nehmen.
    for person in people.iter_mut().filter(|person| person.is_self) {
        if !own.alias.trim().is_empty() {
            person.name = own.alias.clone();
        }
        if !own.avatar.trim().is_empty() {
            person.avatar = own.avatar.clone();
        }
    }

    if !me.is_empty() && !people.iter().any(|person| person.is_self) {
        people.insert(
            0,
            KnownPerson {
                address: me.to_string(),
                name: own.alias,
                about: String::new(),
                avatar: own.avatar,
                is_self: true,
                is_blocked: false,
            },
        );
    }

    Ok(people)
}

pub fn contact_name(conn: &Connection, address: &str) -> rusqlite::Result<Option<String>> {
    conn.query_row(
        "SELECT COALESCE(
             (SELECT name FROM contacts WHERE address = ?1),
             (SELECT name FROM profile_cache WHERE pubkey = ?1)
         )",
        params![address],
        |row| row.get::<_, Option<String>>(0),
    )
    .optional()
    .map(|value| value.flatten())
}

// ---------------------------------------------------------------- Ausgeblendete Gruppen

#[tauri::command]
pub fn db_list_blocked(state: tauri::State<DbState>) -> Result<Vec<String>, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare("SELECT pattern FROM blocked_groups ORDER BY pattern")
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |row| row.get(0))
        .map_err(|e| e.to_string())?
        .collect::<rusqlite::Result<Vec<String>>>()
        .map_err(|e| e.to_string())?;
    Ok(rows)
}

#[tauri::command]
pub fn db_block_group(state: tauri::State<DbState>, pattern: String) -> Result<(), String> {
    let pattern = pattern.trim().to_string();
    if pattern.is_empty() {
        return Err("Muster fehlt".into());
    }
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT OR IGNORE INTO blocked_groups (pattern) VALUES (?1)",
        params![pattern],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn db_unblock_group(state: tauri::State<DbState>, pattern: String) -> Result<(), String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM blocked_groups WHERE pattern = ?1", params![pattern])
        .map_err(|e| e.to_string())?;
    Ok(())
}

// ---------------------------------------------------------------- Persönliche Seite, News, Reaktionen

/// Eigene Pinnwand: ein Channel mit `scope = 'personal'`, benannt nach dem pubkey.
/// Es gibt genau eine Pinnwand. Wechselt die Identität, folgt der Name dem
/// neuen Schlüssel – die bisherigen eigenen Beiträge bleiben erhalten.
pub fn personal_channel(conn: &Connection, public_key: &str) -> rusqlite::Result<Channel> {
    let existing: Option<Channel> = conn
        .query_row(
            "SELECT id, name, display_name, description, subscribed, last_article, transport, scope, visibility
             FROM channels WHERE scope = 'personal' ORDER BY id LIMIT 1",
            [],
            row_to_channel,
        )
        .optional()?;

    if let Some(channel) = existing {
        if channel.name != public_key {
            conn.execute(
                "UPDATE channels SET name = ?2 WHERE id = ?1",
                params![channel.id, public_key],
            )?;
        }
        return conn.query_row(
            "SELECT id, name, display_name, description, subscribed, last_article, transport, scope, visibility
             FROM channels WHERE id = ?1",
            params![channel.id],
            row_to_channel,
        );
    }

    conn.execute(
        "INSERT INTO channels (name, display_name, description, subscribed, transport, scope)
         VALUES (?1, 'Meine Seite', '', 1, 'nostr', 'personal')",
        params![public_key],
    )?;

    conn.query_row(
        "SELECT id, name, display_name, description, subscribed, last_article, transport, scope, visibility
         FROM channels WHERE scope = 'personal' ORDER BY id LIMIT 1",
        [],
        row_to_channel,
    )
}

/// Ein Kanal je Gesprächspartner. Der Name ist der Pubkey des Gegenübers,
/// damit er eindeutig bleibt; der Anzeigename kommt aus dem Adressbuch.
pub fn dm_channel(
    conn: &Connection,
    counterpart: &str,
    display_name: Option<&str>,
) -> rusqlite::Result<Channel> {
    let counterpart = counterpart.trim();
    if let Some(existing) = conn
        .query_row(
            "SELECT id, name, display_name, description, subscribed, last_article, transport, scope, visibility
             FROM channels WHERE scope = 'dm' AND name = ?1",
            params![counterpart],
            row_to_channel,
        )
        .optional()?
    {
        if let Some(name) = display_name.filter(|n| !n.trim().is_empty()) {
            if existing.display_name != name {
                conn.execute(
                    "UPDATE channels SET display_name = ?2 WHERE id = ?1",
                    params![existing.id, name],
                )?;
                return conn.query_row(
                    "SELECT id, name, display_name, description, subscribed, last_article, transport, scope, visibility
                     FROM channels WHERE id = ?1",
                    params![existing.id],
                    row_to_channel,
                );
            }
        }
        return Ok(existing);
    }

    conn.execute(
        "INSERT INTO channels (name, display_name, description, subscribed, transport, scope, visibility)
         VALUES (?1, ?2, '', 1, 'nostr', 'dm', 'private')",
        params![counterpart, display_name.unwrap_or(counterpart)],
    )?;

    conn.query_row(
        "SELECT id, name, display_name, description, subscribed, last_article, transport, scope, visibility
         FROM channels WHERE scope = 'dm' AND name = ?1",
        params![counterpart],
        row_to_channel,
    )
}

pub fn group_channels(conn: &Connection) -> rusqlite::Result<Vec<Channel>> {
    let mut stmt = conn.prepare(
        "SELECT id, name, display_name, description, subscribed, last_article, transport, scope, visibility
         FROM channels WHERE subscribed = 1 AND scope = 'group' ORDER BY name",
    )?;
    let rows = stmt.query_map([], row_to_channel)?.collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(rows)
}

pub fn get_meta(conn: &Connection, key: &str) -> rusqlite::Result<Option<String>> {
    conn.query_row("SELECT value FROM app_meta WHERE key = ?1", params![key], |row| {
        row.get(0)
    })
    .optional()
}

pub fn set_meta(conn: &Connection, key: &str, value: &str) -> rusqlite::Result<()> {
    conn.execute(
        "INSERT INTO app_meta (key, value) VALUES (?1, ?2)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![key, value],
    )?;
    Ok(())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewsItem {
    pub id: i64,
    pub channel_id: i64,
    pub channel_name: String,
    pub channel_display: String,
    pub author: String,
    pub date: String,
    pub body: String,
    pub message_id: Option<String>,
}

/// Beiträge aus abonnierten Gruppen seit dem übergebenen Zeitstempel (ISO-8601).
pub fn news_since(
    conn: &Connection,
    transport: &str,
    since: &str,
    limit: u32,
) -> rusqlite::Result<Vec<NewsItem>> {
    let mut stmt = conn.prepare(
        "SELECT p.id, p.channel_id, c.name, c.display_name, p.author, p.date, p.body, p.message_id
         FROM posts p
         JOIN channels c ON c.id = p.channel_id
         WHERE c.scope = 'group' AND c.subscribed = 1
           AND c.name <> 'hono-groups'
           AND c.transport = ?1
           AND datetime(p.created_at) > datetime(?2)
         ORDER BY p.created_at DESC
         LIMIT ?3",
    )?;
    let rows = stmt
        .query_map(params![transport, since, limit], |row| {
            Ok(NewsItem {
                id: row.get(0)?,
                channel_id: row.get(1)?,
                channel_name: row.get(2)?,
                channel_display: row.get::<_, Option<String>>(3)?.unwrap_or_default(),
                author: row.get(4)?,
                date: row.get::<_, Option<String>>(5)?.unwrap_or_default(),
                body: row.get::<_, Option<String>>(6)?.unwrap_or_default(),
                message_id: row.get(7)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(rows)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReactionSummary {
    pub emoji: String,
    pub count: i64,
    pub mine: bool,
}

pub fn reactions_for(conn: &Connection, post_id: i64, me: &str) -> rusqlite::Result<Vec<ReactionSummary>> {
    let mut stmt = conn.prepare(
        "SELECT emoji, COUNT(*) AS n, SUM(CASE WHEN author = ?2 THEN 1 ELSE 0 END) AS mine
         FROM reactions WHERE post_id = ?1 GROUP BY emoji ORDER BY n DESC",
    )?;
    let rows = stmt
        .query_map(params![post_id, me], |row| {
            Ok(ReactionSummary {
                emoji: row.get(0)?,
                count: row.get(1)?,
                mine: row.get::<_, i64>(2)? > 0,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(rows)
}

/// Reaktion einer fremden Person eintragen. Gibt `true` zurück, wenn sie neu war.
/// Eine Person hat höchstens eine Reaktion je Beitrag: ein neues Emoji ersetzt
/// das vorherige.
pub fn add_reaction(
    conn: &Connection,
    post_id: i64,
    emoji: &str,
    author: &str,
) -> rusqlite::Result<bool> {
    let existing: Option<String> = conn
        .query_row(
            "SELECT emoji FROM reactions WHERE post_id = ?1 AND author = ?2
             ORDER BY id DESC LIMIT 1",
            params![post_id, author],
            |row| row.get(0),
        )
        .optional()?;
    if existing.as_deref() == Some(emoji) {
        return Ok(false);
    }
    conn.execute(
        "DELETE FROM reactions WHERE post_id = ?1 AND author = ?2",
        params![post_id, author],
    )?;
    conn.execute(
        "INSERT INTO reactions (post_id, emoji, author) VALUES (?1, ?2, ?3)",
        params![post_id, emoji, author],
    )?;
    Ok(true)
}

pub fn post_id_for_message_id(
    conn: &Connection,
    message_id: &str,
) -> rusqlite::Result<Option<i64>> {
    conn.query_row(
        "SELECT id FROM posts WHERE message_id = ?1",
        params![message_id],
        |row| row.get(0),
    )
    .optional()
}

pub fn message_ids_for_posts(
    conn: &Connection,
    ids: &[i64],
) -> rusqlite::Result<Vec<(i64, String)>> {
    let mut result = Vec::new();
    let mut stmt = conn.prepare("SELECT id, message_id FROM posts WHERE id = ?1")?;
    for id in ids {
        let row: Option<Option<String>> = stmt
            .query_row(params![id], |row| row.get(0))
            .optional()?;
        if let Some(Some(message_id)) = row {
            if !message_id.is_empty() {
                result.push((*id, message_id));
            }
        }
    }
    Ok(result)
}

/// Schaltet die Reaktion einer Person um. Eine Person hat höchstens eine
/// Reaktion je Beitrag: ein anderes Emoji ersetzt das bisherige, dasselbe
/// Emoji entfernt die Reaktion. Gibt `true` zurück, wenn danach eine Reaktion
/// gesetzt ist, `false`, wenn keine mehr da ist.
pub fn toggle_reaction(
    conn: &Connection,
    post_id: i64,
    emoji: &str,
    author: &str,
) -> rusqlite::Result<bool> {
    let existing: Option<String> = conn
        .query_row(
            "SELECT emoji FROM reactions WHERE post_id = ?1 AND author = ?2
             ORDER BY id DESC LIMIT 1",
            params![post_id, author],
            |row| row.get(0),
        )
        .optional()?;

    conn.execute(
        "DELETE FROM reactions WHERE post_id = ?1 AND author = ?2",
        params![post_id, author],
    )?;

    if existing.as_deref() == Some(emoji) {
        return Ok(false);
    }

    conn.execute(
        "INSERT INTO reactions (post_id, emoji, author) VALUES (?1, ?2, ?3)",
        params![post_id, emoji, author],
    )?;
    Ok(true)
}

pub fn find_post_by_message_id(
    conn: &Connection,
    message_id: &str,
) -> rusqlite::Result<Option<Post>> {
    let sql = format!("SELECT {POST_COLUMNS} FROM posts WHERE message_id = ?1");
    conn.query_row(&sql, params![message_id], row_to_post)
        .optional()
}

pub fn find_post_by_id(conn: &Connection, id: i64) -> rusqlite::Result<Option<Post>> {
    let sql = format!("SELECT {POST_COLUMNS} FROM posts WHERE id = ?1");
    conn.query_row(&sql, params![id], row_to_post)
        .optional()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn legacy_connection() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE User (id INTEGER PRIMARY KEY, avatar TEXT, account TEXT, mail TEXT);
             INSERT INTO User (id, avatar, account, mail) VALUES (1, 'alt.png', 'alter-name', 'alt@example.org');
             CREATE TABLE Settings (id INTEGER PRIMARY KEY, tracker1 TEXT, tracker2 TEXT, theme TEXT);
             CREATE TABLE posts_general (id INTEGER PRIMARY KEY, body TEXT);
             INSERT INTO posts_general (body) VALUES ('alter Beitrag');
             INSERT INTO Settings (tracker1) VALUES ('wss://alt');",
        )
        .unwrap();
        conn
    }

    #[test]
    fn migration_uebernimmt_das_profil() {
        let mut conn = legacy_connection();
        let version = init(&mut conn).unwrap();
        assert_eq!(version, 7);

        let profile = load_profile(&conn).unwrap();
        assert_eq!(profile.alias, "alter-name");
        assert_eq!(profile.mail, "alt@example.org");
        assert_eq!(profile.avatar, "alt.png");

        assert!(!table_exists(&conn, "posts_general").unwrap());
        assert!(!table_exists(&conn, "User").unwrap());

        let stored: i64 = conn
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .unwrap();
        assert_eq!(stored, 7);

        // v1 -> v2 -> v3 in einem Rutsch
        assert!(table_exists(&conn, "relays").unwrap());
        assert!(table_exists(&conn, "nostr_identity").unwrap());
    }

    #[test]
    fn init_ist_wiederholbar() {
        let mut conn = legacy_connection();
        init(&mut conn).unwrap();
        init(&mut conn).unwrap();

        let profile = load_profile(&conn).unwrap();
        assert_eq!(profile.alias, "alter-name");
    }

    #[test]
    fn beitraege_werden_nicht_doppelt_gespeichert() {
        let mut conn = Connection::open_in_memory().unwrap();
        init(&mut conn).unwrap();

        conn.execute(
            "INSERT INTO channels (name, display_name) VALUES ('alt.test', 'alt.test')",
            [],
        )
        .unwrap();
        let channel_id: i64 = conn.last_insert_rowid();

        let post = NewPost {
            channel_id,
            article_number: Some(7),
            message_id: Some("abc@example.org".into()),
            subject: "hallo".into(),
            author: "Alice".into(),
            author_address: "alice@example.org".into(),
            date: "Fri, 14 Nov 2026 10:00:00 +0000".into(),
            body: "erster Text".into(),
            headers: None,
            in_reply_to: None,
            references: None,
            is_own: false,
        };

        assert!(store_post(&conn, &post).unwrap());

        let updated = NewPost {
            body: "korrigierter Text".into(),
            ..post
        };
        assert!(!store_post(&conn, &updated).unwrap());

        let posts = list_posts(&conn, channel_id).unwrap();
        assert_eq!(posts.len(), 1);
        assert_eq!(posts[0].body, "korrigierter Text");
        assert_eq!(posts[0].article_number, Some(7));

        let found = find_post_by_message_id(&conn, "abc@example.org")
            .unwrap()
            .unwrap();
        assert_eq!(found.author, "Alice");
    }

    #[test]
    fn passwort_wird_nur_bei_eingabe_ersetzt() {
        assert_eq!(
            merge_password(Some("alt".into()), Some("neu")),
            Some("neu".to_string())
        );
        assert_eq!(
            merge_password(Some("alt".into()), Some("   ")),
            Some("alt".to_string())
        );
        assert_eq!(merge_password(Some("alt".into()), None), Some("alt".to_string()));
        assert_eq!(merge_password(None, Some("neu")), Some("neu".to_string()));
        assert_eq!(merge_password(None, None), None);
    }

    #[test]
    fn last_article_waechst_nur() {
        let mut conn = Connection::open_in_memory().unwrap();
        init(&mut conn).unwrap();
        conn.execute(
            "INSERT INTO channels (name, display_name, last_article) VALUES ('a.b', 'a.b', 10)",
            [],
        )
        .unwrap();
        let id = conn.last_insert_rowid();

        set_last_article(&conn, id, 20).unwrap();
        set_last_article(&conn, id, 15).unwrap();

        let channel = load_channel(&conn, id).unwrap().unwrap();
        assert_eq!(channel.last_article, 20);
    }
}

#[cfg(test)]
mod v3_tests {
    use super::*;

    fn v2_connection() -> Connection {
        let mut conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE channels (
                 id INTEGER PRIMARY KEY AUTOINCREMENT,
                 name TEXT NOT NULL UNIQUE,
                 display_name TEXT,
                 description TEXT,
                 subscribed INTEGER NOT NULL DEFAULT 1,
                 last_article INTEGER NOT NULL DEFAULT 0,
                 created_at TEXT DEFAULT (datetime('now'))
             );
             INSERT INTO channels (name, display_name) VALUES ('alt.hono.test', 'Alt Hono Test');",
        )
        .unwrap();
        conn.pragma_update(None, "user_version", 2).unwrap();
        conn
    }

    #[test]
    fn migration_ergaenzt_transport_und_nostr_tabellen() {
        let mut conn = v2_connection();
        assert_eq!(init(&mut conn).unwrap(), 7);

        let channel = load_channel(&conn, 1).unwrap().unwrap();
        assert_eq!(channel.name, "alt.hono.test");
        assert_eq!(channel.transport, "nntp", "bestehende Gruppen bleiben Usenet");
        assert_eq!(channel.scope, "group", "bestehende Gruppen bleiben normale Gruppen");

        let version: i64 = conn
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .unwrap();
        assert_eq!(version, 7);

        assert!(table_exists(&conn, "relays").unwrap());
        assert!(table_exists(&conn, "nostr_identity").unwrap());
    }

    #[test]
    fn migration_ist_wiederholbar() {
        let mut conn = v2_connection();
        init(&mut conn).unwrap();
        init(&mut conn).unwrap();
        let channel = load_channel(&conn, 1).unwrap().unwrap();
        assert_eq!(channel.transport, "nntp");
    }

    #[test]
    fn gruppen_id_wird_geprueft() {
        assert!(validate_group_id("meine-gruppe").is_ok());
        assert!(validate_group_id("alt.chat.hono_2").is_ok());
        assert!(validate_group_id("").is_err());
        assert!(validate_group_id("mit leerzeichen").is_err());
        assert!(validate_group_id("mit/slash").is_err());
        assert!(validate_group_id(&"x".repeat(65)).is_err());
    }

    #[test]
    fn relais_adresse_wird_normalisiert() {
        assert_eq!(normalize_relay_url("relay.damus.io").unwrap(), "wss://relay.damus.io");
        assert_eq!(
            normalize_relay_url("wss://nos.lol/").unwrap(),
            "wss://nos.lol"
        );
        assert_eq!(normalize_relay_url(" ws://127.0.0.1:7777 ").unwrap(), "ws://127.0.0.1:7777");
        assert!(normalize_relay_url("https://nos.lol").is_err());
        assert!(normalize_relay_url("   ").is_err());
    }

    #[test]
    fn relais_lesen_schreiben_trennen() {
        let mut conn = Connection::open_in_memory().unwrap();
        init(&mut conn).unwrap();

        conn.execute("INSERT INTO relays (url, can_write) VALUES ('wss://nur-lesen.test', 0)", [])
            .unwrap();
        conn.execute("INSERT INTO relays (url) VALUES ('wss://beides.test')", [])
            .unwrap();

        assert_eq!(write_relays(&conn).unwrap(), vec!["wss://beides.test".to_string()]);
        let mut reading = read_relays(&conn).unwrap();
        reading.sort();
        assert_eq!(reading.len(), 2);
        assert_eq!(list_relays(&conn).unwrap().len(), 2);
    }

    #[test]
    fn identitaet_wird_gespeichert_und_ueberschrieben() {
        let mut conn = Connection::open_in_memory().unwrap();
        init(&mut conn).unwrap();

        assert!(load_identity(&conn).unwrap().is_none());
        save_identity(&conn, "aa", "bb").unwrap();
        assert_eq!(load_identity(&conn).unwrap(), Some(("aa".into(), "bb".into())));
        save_identity(&conn, "cc", "dd").unwrap();
        assert_eq!(load_identity(&conn).unwrap(), Some(("cc".into(), "dd".into())));
    }
}

#[cfg(test)]
mod blocklist_tests {
    use super::*;

    #[test]
    fn migration_legt_blockliste_an() {
        let mut conn = Connection::open_in_memory().unwrap();
        assert_eq!(init(&mut conn).unwrap(), 7);
        assert!(table_exists(&conn, "blocked_groups").unwrap());
        assert!(table_exists(&conn, "reactions").unwrap());
        assert!(table_exists(&conn, "app_meta").unwrap());
        assert!(table_exists(&conn, "profile_cache").unwrap());
        assert!(column_exists(&conn, "channels", "visibility").unwrap());
    }
}

#[cfg(test)]
mod personal_tests {
    use super::*;

    fn setup() -> Connection {
        let mut conn = Connection::open_in_memory().unwrap();
        init(&mut conn).unwrap();
        conn
    }

    fn post(conn: &Connection, channel_id: i64, body: &str, created: &str) -> i64 {
        conn.execute(
            "INSERT INTO posts (channel_id, message_id, author, author_address, date, body, created_at)
             VALUES (?1, lower(hex(randomblob(8))), 'Alice', 'alice', '2026-11-21T10:00:00Z', ?2, ?3)",
            params![channel_id, body, created],
        )
        .unwrap();
        conn.last_insert_rowid()
    }

    #[test]
    fn pinnwand_wird_einmal_angelegt() {
        let conn = setup();
        let first = personal_channel(&conn, "abc").unwrap();
        let second = personal_channel(&conn, "def").unwrap();

        assert_eq!(first.id, second.id, "es gibt genau eine Pinnwand");
        assert_eq!(first.scope, "personal");
        assert_eq!(second.name, "def", "der Name folgt dem aktuellen Schlüssel");
        assert_eq!(personal_channel(&conn, "abc").unwrap().name, "abc");
    }

    #[test]
    fn pinnwand_zaehlt_nicht_zu_den_gruppen() {
        let conn = setup();
        let own = personal_channel(&conn, "abc").unwrap();
        let group = subscribe_channel_inner(&conn, "meine-gruppe", None, None, "nostr").unwrap();

        post(&conn, own.id, "persönlich", "2026-11-21T10:00:00Z");
        post(&conn, group.id, "in der Gruppe", "2026-11-21T10:00:00Z");

        let groups = group_channels(&conn).unwrap();
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].id, group.id);
    }

    #[test]
    fn news_zeigt_nur_neue_gruppenbeitraege() {
        let conn = setup();
        let own = personal_channel(&conn, "abc").unwrap();
        let group = subscribe_channel_inner(&conn, "g1", None, None, "nostr").unwrap();

        // created_at kommt in der Datenbank im SQLite-Format, `since` im ISO-Format.
        post(&conn, own.id, "alt", "2026-11-20 10:00:00");
        post(&conn, group.id, "alt", "2026-11-20 10:00:00");
        post(&conn, group.id, "neu", "2026-11-21 12:00:00");

        let news = news_since(&conn, "nostr", "2026-11-21T00:00:00+00:00", 50).unwrap();
        assert_eq!(news.len(), 1);
        assert_eq!(news[0].body, "neu");
        assert_eq!(news[0].channel_name, "g1");
    }

    #[test]
    fn ausbestellte_gruppe_verschwindet_aus_den_news() {
        let conn = setup();
        let group = subscribe_channel_inner(&conn, "g1", None, None, "nostr").unwrap();
        post(&conn, group.id, "neu", "2026-11-21 12:00:00");

        conn.execute("UPDATE channels SET subscribed = 0 WHERE id = ?1", params![group.id])
            .unwrap();

        assert!(news_since(&conn, "nostr", "2026-11-21T00:00:00+00:00", 50)
            .unwrap()
            .is_empty());
    }

    #[test]
    fn reaktion_umschalten() {
        let conn = setup();
        let group = subscribe_channel_inner(&conn, "g1", None, None, "nostr").unwrap();
        let post_id = post(&conn, group.id, "text", "2026-11-21T10:00:00Z");

        assert!(toggle_reaction(&conn, post_id, "👍", "me").unwrap());
        toggle_reaction(&conn, post_id, "👍", "other").unwrap();

        let summary = reactions_for(&conn, post_id, "me").unwrap();
        assert_eq!(summary.len(), 1);
        assert_eq!(summary[0].emoji, "👍");
        assert_eq!(summary[0].count, 2);
        assert!(summary[0].mine);

        // Nochmal dieselbe Person: Reaktion wird entfernt.
        assert!(!toggle_reaction(&conn, post_id, "👍", "me").unwrap());
        let after = reactions_for(&conn, post_id, "me").unwrap();
        assert_eq!(after[0].count, 1);
        assert!(!after[0].mine);
    }

    #[test]
    fn meta_wird_gespeichert_und_ueberschrieben() {
        let conn = setup();
        assert!(get_meta(&conn, "last_visit").unwrap().is_none());
        set_meta(&conn, "last_visit", "2026-11-21T00:00:00Z").unwrap();
        assert_eq!(
            get_meta(&conn, "last_visit").unwrap().as_deref(),
            Some("2026-11-21T00:00:00Z")
        );
        set_meta(&conn, "last_visit", "2026-11-22T00:00:00Z").unwrap();
        assert_eq!(
            get_meta(&conn, "last_visit").unwrap().as_deref(),
            Some("2026-11-22T00:00:00Z")
        );
    }
}

#[cfg(test)]
mod contact_tests {
    use super::*;

    fn setup() -> Connection {
        let mut conn = Connection::open_in_memory().unwrap();
        init(&mut conn).unwrap();
        conn
    }

    fn note(conn: &Connection, channel_id: i64, author: &str, body: &str) {
        conn.execute(
            "INSERT INTO posts (channel_id, message_id, author, author_address, date, body)
             VALUES (?1, lower(hex(randomblob(8))), '', ?2, '2026-11-21T10:00:00Z', ?3)",
            params![channel_id, author, body],
        )
        .unwrap();
    }

    #[test]
    fn fremdprofile_ohne_beitrag_erscheinen_nicht() {
        let conn = setup();
        let group = subscribe_channel_inner(&conn, "g1", None, None, "nostr").unwrap();

        note(&conn, group.id, "alice", "hallo");
        // Ein Profil von jemandem, der nie geschrieben hat (kommt von öffentlichen Relais).
        cache_profile(&conn, "fremder", Some("Fremder"), None, None).unwrap();
        cache_profile(&conn, "alice", Some("Alice"), None, Some("bild")).unwrap();

        let people = known_people(&conn, "").unwrap();
        assert_eq!(people.len(), 1);
        assert_eq!(people[0].address, "alice");
        assert_eq!(people[0].name, "Alice");
        assert_eq!(people[0].avatar, "bild");
    }

    #[test]
    fn beitraege_aus_der_pinnwand_zaehlen_nicht() {
        let conn = setup();
        let own = personal_channel(&conn, "me").unwrap();
        note(&conn, own.id, "me", "nur ich");

        let people = known_people(&conn, "me").unwrap();
        assert_eq!(people.len(), 1, "nur das eigene Ich, nicht als Gruppenautor");
        assert!(people[0].is_self);
    }

    #[test]
    fn man_selbst_steht_in_der_liste() {
        let conn = setup();
        let people = known_people(&conn, "mein-key").unwrap();
        assert_eq!(people.len(), 1);
        assert!(people[0].is_self);
        assert_eq!(people[0].address, "mein-key");
    }

    #[test]
    fn autor_ohne_profil_bekommt_den_cache_namen_nicht_doppelt() {
        let conn = setup();
        let group = subscribe_channel_inner(&conn, "g1", None, None, "nostr").unwrap();
        note(&conn, group.id, "bob", "eins");
        note(&conn, group.id, "bob", "zwei");

        assert_eq!(known_people(&conn, "").unwrap().len(), 1, "DISTINCT Autor");
        assert_eq!(contact_name(&conn, "bob").unwrap(), None);

        cache_profile(&conn, "bob", Some("Bob"), None, None).unwrap();
        assert_eq!(contact_name(&conn, "bob").unwrap().as_deref(), Some("Bob"));
    }

    #[test]
    fn blockiert_status_wird_geliefert() {
        let conn = setup();
        let group = subscribe_channel_inner(&conn, "g1", None, None, "nostr").unwrap();
        note(&conn, group.id, "troll", "spam");
        conn.execute(
            "INSERT INTO contacts (address, is_blocked) VALUES ('troll', 1)",
            [],
        )
        .unwrap();

        let people = known_people(&conn, "").unwrap();
        assert!(people[0].is_blocked);
    }

    #[test]
    fn selbstkarte_nutzt_das_eigene_profil() {
        let conn = setup();
        conn.execute(
            "INSERT INTO profile (id, alias, mail, avatar) VALUES (1, 'myself', '', 'bild')",
            [],
        )
        .unwrap();

        let people = known_people(&conn, "mein-key").unwrap();
        assert!(people[0].is_self);
        assert_eq!(people[0].name, "myself");
        assert_eq!(people[0].avatar, "bild");
    }

    #[test]
    fn dm_gegenueber_erscheint_als_kontakt() {
        let conn = setup();
        let peer = "ab".repeat(32);
        let dm = dm_channel(&conn, &peer, None).unwrap();
        note(&conn, dm.id, &peer, "hallo");

        let people = known_people(&conn, "mein-key").unwrap();
        assert!(
            people.iter().any(|person| person.address == peer && !person.is_self),
            "DM-Gegenüber ist ein Kontakt"
        );
    }
}

#[cfg(test)]
mod isolation_tests {
    use super::*;

    fn setup() -> Connection {
        let mut conn = Connection::open_in_memory().unwrap();
        init(&mut conn).unwrap();
        conn
    }

    fn post(conn: &Connection, channel_id: i64, author: &str, body: &str) {
        conn.execute(
            "INSERT INTO posts (channel_id, message_id, author, author_address, date, body, created_at)
             VALUES (?1, lower(hex(randomblob(8))), '', ?2, '2026-11-21T10:00:00Z', ?3, '2026-11-21 12:00:00')",
            params![channel_id, author, body],
        )
        .unwrap();
    }

    #[test]
    fn news_trennt_die_transporte() {
        let conn = setup();
        let nostr = subscribe_channel_inner(&conn, "g-nostr", None, None, "nostr").unwrap();
        let usenet = subscribe_channel_inner(&conn, "g-usenet", None, None, "nntp").unwrap();

        post(&conn, nostr.id, "a@b", "aus nostr");
        post(&conn, usenet.id, "c@d", "aus usenet");

        let only_nostr = news_since(&conn, "nostr", "2026-11-21T00:00:00+00:00", 50).unwrap();
        assert_eq!(only_nostr.len(), 1);
        assert_eq!(only_nostr[0].body, "aus nostr");

        let only_usenet = news_since(&conn, "nntp", "2026-11-21T00:00:00+00:00", 50).unwrap();
        assert_eq!(only_usenet.len(), 1);
        assert_eq!(only_usenet[0].body, "aus usenet");
    }

    #[test]
    fn profilname_wird_nachgetragen() {
        let conn = setup();
        let group = subscribe_channel_inner(&conn, "g1", None, None, "nostr").unwrap();
        let key = "ab".repeat(32);

        // Beitrag ohne bekannten Namen: es steht der Schlüsselanfang drin.
        conn.execute(
            "INSERT INTO posts (channel_id, message_id, author, author_address, date, body, created_at)
             VALUES (?1, 'm1', ?2, ?3, 'd', 'text', '2026-11-21 12:00:00')",
            params![group.id, &key[..12], key],
        )
        .unwrap();

        assert_eq!(apply_profile_name(&conn, &key, "Alice").unwrap(), 1);

        let posts = list_posts(&conn, group.id).unwrap();
        assert_eq!(posts[0].author, "Alice");

        // Ein selbst gewählter Name wird nicht überschrieben.
        conn.execute(
            "INSERT INTO posts (channel_id, message_id, author, author_address, date, body, created_at)
             VALUES (?1, 'm2', 'Eigener Name', ?2, 'd', 'text', '2026-11-21 12:00:00')",
            params![group.id, key],
        )
        .unwrap();
        apply_profile_name(&conn, &key, "Anders").unwrap();
        let posts = list_posts(&conn, group.id).unwrap();
        let own = posts.iter().find(|p| p.message_id.as_deref() == Some("m2")).unwrap();
        assert_eq!(own.author, "Eigener Name");
    }

    #[test]
    fn fremde_reaktion_wird_nur_einmal_gespeichert() {
        let conn = setup();
        let group = subscribe_channel_inner(&conn, "g1", None, None, "nostr").unwrap();
        post(&conn, group.id, "a@b", "text");
        let post_id = conn.last_insert_rowid();

        assert!(add_reaction(&conn, post_id, "👍", "fremd").unwrap());
        assert!(!add_reaction(&conn, post_id, "👍", "fremd").unwrap());

        let summary = reactions_for(&conn, post_id, "ich").unwrap();
        assert_eq!(summary[0].count, 1);
        assert!(!summary[0].mine, "fremde Reaktion ist nicht meine");
    }

    #[test]
    fn zweites_emoji_ersetzt_die_eigene_reaktion() {
        let conn = setup();
        let group = subscribe_channel_inner(&conn, "g1", None, None, "nostr").unwrap();
        post(&conn, group.id, "a@b", "text");
        let post_id = conn.last_insert_rowid();

        assert!(toggle_reaction(&conn, post_id, "👍", "me").unwrap());
        assert!(toggle_reaction(&conn, post_id, "❤️", "me").unwrap());

        let summary = reactions_for(&conn, post_id, "me").unwrap();
        assert_eq!(summary.len(), 1, "eine Person, eine Reaktion");
        assert_eq!(summary[0].emoji, "❤️");
        assert_eq!(summary[0].count, 1);
        assert!(summary[0].mine);
    }

    #[test]
    fn fremdes_zweites_emoji_ersetzt_die_reaktion() {
        let conn = setup();
        let group = subscribe_channel_inner(&conn, "g1", None, None, "nostr").unwrap();
        post(&conn, group.id, "a@b", "text");
        let post_id = conn.last_insert_rowid();

        assert!(add_reaction(&conn, post_id, "👍", "fremd").unwrap());
        assert!(add_reaction(&conn, post_id, "❤️", "fremd").unwrap());

        let summary = reactions_for(&conn, post_id, "ich").unwrap();
        assert_eq!(summary.len(), 1);
        assert_eq!(summary[0].emoji, "❤️");
    }

    #[test]
    fn verzeichnis_eintraege_stehen_nicht_in_den_news() {
        let conn = setup();
        let directory = subscribe_channel_inner(&conn, "hono-groups", None, None, "nostr").unwrap();
        let group = subscribe_channel_inner(&conn, "g1", None, None, "nostr").unwrap();
        post(&conn, directory.id, "a@b", "{\"id\":\"x\"}");
        post(&conn, group.id, "a@b", "hallo");

        let items = news_since(&conn, "nostr", "2026-11-21T00:00:00+00:00", 50).unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].body, "hallo");
    }
}

#[cfg(test)]
mod dm_tests {
    use super::*;

    fn setup() -> Connection {
        let mut conn = Connection::open_in_memory().unwrap();
        init(&mut conn).unwrap();
        conn
    }

    #[test]
    fn dm_kanal_wird_einmal_angelegt_und_bleibt_privat() {
        let conn = setup();
        let peer = "ab".repeat(32);

        let first = dm_channel(&conn, &peer, Some("Alice")).unwrap();
        let second = dm_channel(&conn, &peer, None).unwrap();

        assert_eq!(first.id, second.id, "kein zweiter Kanal fürs selbe Gegenüber");
        assert_eq!(first.scope, "dm");
        assert_eq!(first.visibility, "private");
        assert_eq!(second.display_name, "Alice", "Name bleibt erhalten");
    }

    #[test]
    fn dm_kanal_erscheint_nicht_bei_den_gruppen() {
        let conn = setup();
        let peer = "cd".repeat(32);
        dm_channel(&conn, &peer, Some("Bob")).unwrap();
        subscribe_channel_inner(&conn, "echte-gruppe", None, None, "nostr").unwrap();

        let groups = group_channels(&conn).unwrap();
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].name, "echte-gruppe");
    }

    #[test]
    fn dm_name_wird_nachgetragen_wenn_bekannt() {
        let conn = setup();
        let peer = "ef".repeat(32);
        let first = dm_channel(&conn, &peer, None).unwrap();
        assert_eq!(first.display_name, peer, "ohne Namen steht der Schlüssel darin");

        let named = dm_channel(&conn, &peer, Some("Carol")).unwrap();
        assert_eq!(named.display_name, "Carol");
        assert_eq!(named.id, first.id);
    }

    #[test]
    fn abbestellte_standardgruppe_kommt_nicht_zurueck() {
        let conn = setup();
        let first = ensure_channel_once(
            &conn,
            "hono-announce",
            Some("hono Hinweise"),
            Some("Meldungen zur App"),
            "nostr",
            "group",
            "public",
        )
        .unwrap();
        assert!(first.subscribed);

        conn.execute("UPDATE channels SET subscribed = 0 WHERE id = ?1", [first.id])
            .unwrap();

        let again = ensure_channel_once(
            &conn,
            "hono-announce",
            Some("hono Hinweise"),
            Some("Meldungen zur App"),
            "nostr",
            "group",
            "public",
        )
        .unwrap();
        assert!(!again.subscribed, "Abbestellen muss dauerhaft sein");
        assert_eq!(again.id, first.id, "kein zweiter Kanal");
    }

    #[test]
    fn verzeichniskanal_ist_auch_abbestellt_lesbar() {
        let conn = setup();
        let channel = ensure_channel_once(
            &conn,
            "hono-groups",
            Some("Gruppenverzeichnis"),
            None,
            "nostr",
            "group",
            "public",
        )
        .unwrap();
        conn.execute("UPDATE channels SET subscribed = 0 WHERE id = ?1", [channel.id])
            .unwrap();

        assert_eq!(
            channel_id_by_name(&conn, "hono-groups", "nostr").unwrap(),
            Some(channel.id)
        );
        assert!(list_channels_inner(&conn).unwrap().is_empty(), "nicht in der Seitenleiste");
    }
}
