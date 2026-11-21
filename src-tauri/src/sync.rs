//! Abgleich einer Gruppe mit dem Server.
//!
//! Getrennt in zwei Schritte, damit keine Sperre über ein `await` gehalten wird:
//! `fetch` spricht nur mit dem Server, `store` schreibt nur in die Datenbank.

use rusqlite::Connection;
use serde::Serialize;

use crate::db::{self, Channel, NewPost};
use crate::nntp::{GroupSelection, NntpClient};

#[derive(Debug, Clone, Serialize)]
pub struct SyncResult {
    pub selection: GroupSelection,
    pub fetched: usize,
    pub stored: usize,
    pub high: i64,
}

#[derive(Debug)]
pub struct Fetched {
    pub selection: GroupSelection,
    pub posts: Vec<NewPost>,
    pub to: i64,
}

/// Holt die noch fehlenden Artikel einer Gruppe. Ohne gespeicherten Stand werden
/// höchstens `limit` der neuesten Artikel geholt, damit alte Gruppen nicht
/// beim ersten Aufruf komplett geladen werden.
pub async fn fetch(
    client: &mut NntpClient,
    channel: &Channel,
    limit: usize,
) -> Result<Fetched, String> {
    let selection = client
        .select_group(&channel.name)
        .await
        .map_err(|e| e.to_string())?;

    if selection.high <= 0 || selection.count <= 0 {
        return Ok(Fetched {
            selection,
            posts: Vec::new(),
            to: 0,
        });
    }

    let limit = limit.clamp(1, 5000) as i64;
    let mut from = if channel.last_article > 0 {
        channel.last_article + 1
    } else {
        selection.low
    };
    from = from.max(selection.low);
    from = from.max((selection.high - limit + 1).max(selection.low));
    let to = selection.high;

    if from > to {
        return Ok(Fetched {
            selection,
            posts: Vec::new(),
            to,
        });
    }

    let overview = client
        .overview(from, to)
        .await
        .map_err(|e| e.to_string())?;

    let mut posts = Vec::with_capacity(overview.len());
    for entry in &overview {
        let mut post = NewPost {
            channel_id: channel.id,
            article_number: Some(entry.number),
            message_id: Some(entry.message_id.clone()).filter(|m| !m.is_empty()),
            subject: entry.subject.clone(),
            author: entry.author.clone(),
            author_address: entry.author_address.clone(),
            date: entry.date.clone(),
            body: String::new(),
            headers: None,
            in_reply_to: None,
            references: Some(entry.references.clone()).filter(|r| !r.is_empty()),
            is_own: false,
        };

        if post.message_id.is_some() {
            match client.article(entry.message_id.as_str()).await {
                Ok(article) => {
                    if let Some(value) = article.header("Subject").filter(|v| !v.is_empty()) {
                        post.subject = value.to_string();
                    }
                    if let Some(value) = article.header("From").filter(|v| !v.is_empty()) {
                        let (name, address) = crate::nntp::split_from(value);
                        post.author = name;
                        post.author_address = address;
                    }
                    if let Some(value) = article.header("Date").filter(|v| !v.is_empty()) {
                        post.date = value.to_string();
                    }
                    if let Some(value) = article.header("References").filter(|v| !v.is_empty()) {
                        post.references = Some(value.to_string());
                    }
                    if let Some(value) = article.header("In-Reply-To").filter(|v| !v.is_empty()) {
                        post.in_reply_to =
                            Some(value.trim_matches(|c| c == '<' || c == '>').to_string());
                    }
                    post.body = article.body;
                    post.headers = serde_json::to_string(&article.headers).ok();
                }
                Err(error) => {
                    // Kopfzeilen aus der Übersicht bleiben erhalten, der Text fehlt.
                    eprintln!("Artikel {} nicht ladbar: {error}", entry.message_id);
                }
            }
        }

        posts.push(post);
    }

    Ok(Fetched {
        selection,
        posts,
        to,
    })
}

/// Schreibt die geholten Artikel und merkt sich den neuen Stand der Gruppe.
pub fn store(conn: &mut Connection, channel_id: i64, fetched: &Fetched) -> Result<usize, String> {
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    let mut stored = 0usize;
    for post in &fetched.posts {
        if db::store_post(&tx, post).map_err(|e| e.to_string())? {
            stored += 1;
        }
    }
    if fetched.to > 0 {
        db::set_last_article(&tx, channel_id, fetched.to).map_err(|e| e.to_string())?;
    }
    tx.commit().map_err(|e| e.to_string())?;
    Ok(stored)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nntp::{ServerConfig, TlsMode};
    use crate::test_support;

    async fn client_for(port: u16) -> NntpClient {
        let config = ServerConfig {
            host: "127.0.0.1".into(),
            port,
            tls_mode: TlsMode::None,
            username: Some("tester".into()),
            password: Some("geheim".into()),
            timeout_secs: 5,
        };
        NntpClient::connect(&config).await.unwrap()
    }

    fn channel(conn: &Connection) -> Channel {
        conn.execute(
            "INSERT INTO channels (name, display_name) VALUES (?1, ?1)",
            [test_support::GROUP],
        )
        .unwrap();
        let id = conn.last_insert_rowid();
        db::load_channel(conn, id).unwrap().unwrap()
    }

    #[tokio::test]
    async fn abgleich_speichert_artikel_und_stand() {
        let server = test_support::fake_server().await;
        let port = server.port;
        let mut client = client_for(port).await;
        let mut conn = rusqlite::Connection::open_in_memory().unwrap();
        db::init(&mut conn).unwrap();
        let channel = channel(&conn);

        let fetched = fetch(&mut client, &channel, 50).await.unwrap();
        assert_eq!(fetched.posts.len(), 2);

        let stored = store(&mut conn, channel.id, &fetched).unwrap();
        assert_eq!(stored, 2);

        let posts = db::list_posts(&conn, channel.id).unwrap();
        assert_eq!(posts.len(), 2);
        assert_eq!(posts[0].message_id.as_deref(), Some("a11@example.org"));
        assert_eq!(posts[0].body, ".fuehrender Punkt\nErster Beitrag");
        assert_eq!(posts[1].in_reply_to.as_deref(), Some("a11@example.org"));
        assert_eq!(posts[1].author, "Bob");

        let updated = db::load_channel(&conn, channel.id).unwrap().unwrap();
        assert_eq!(updated.last_article, 12);
    }

    #[tokio::test]
    async fn zweiter_abgleich_holt_nichts_neues() {
        let server = test_support::fake_server().await;
        let port = server.port;
        let mut client = client_for(port).await;
        let mut conn = rusqlite::Connection::open_in_memory().unwrap();
        db::init(&mut conn).unwrap();
        let channel = channel(&conn);

        let first = fetch(&mut client, &channel, 50).await.unwrap();
        store(&mut conn, channel.id, &first).unwrap();

        let reloaded = db::load_channel(&conn, channel.id).unwrap().unwrap();
        let second = fetch(&mut client, &reloaded, 50).await.unwrap();
        assert!(second.posts.is_empty());
        assert_eq!(second.to, 12);
        assert_eq!(store(&mut conn, channel.id, &second).unwrap(), 0);
    }

    #[tokio::test]
    async fn grenze_begrenzt_den_ersten_abgleich() {
        let server = test_support::fake_server().await;
        let port = server.port;
        let mut client = client_for(port).await;
        let mut conn = rusqlite::Connection::open_in_memory().unwrap();
        db::init(&mut conn).unwrap();
        let channel = channel(&conn);

        let fetched = fetch(&mut client, &channel, 1).await.unwrap();
        // Server hat nur zwei Artikel (11, 12): mit Grenze 1 bleibt der ältere liegen.
        assert_eq!(fetched.posts.len(), 1);
        assert_eq!(fetched.posts[0].article_number, Some(12));
    }
}
