//! Hilfsmittel für Tests: ein kleiner NNTP-Server im Prozess.

use std::sync::{Arc, Mutex};

use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};

pub const GROUP: &str = "alt.hono.test";

const OVERVIEW: &[(i64, &str)] = &[
    (
        11,
        "11\tWillkommen\tAlice <alice@example.org>\tFri, 14 Nov 2026 10:00:00 +0000\t<a11@example.org>\t\t120\t4",
    ),
    (
        12,
        "12\tRe: Willkommen\tBob <bob@example.org>\tFri, 14 Nov 2026 11:00:00 +0000\t<a12@example.org>\t<a11@example.org>\t140\t5",
    ),
];

pub struct FakeServer {
    pub port: u16,
    /// Zeilen jedes per POST angenommenen Artikels, ohne abschließenden Punkt.
    pub posted: Arc<Mutex<Vec<Vec<String>>>>,
    pub handle: tokio::task::JoinHandle<()>,
}

pub async fn fake_server() -> FakeServer {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let posted = Arc::new(Mutex::new(Vec::new()));

    let posted_handle = posted.clone();
    let handle = tokio::spawn(async move {
        while let Ok((socket, _)) = listener.accept().await {
            tokio::spawn(handle_client(socket, posted_handle.clone()));
        }
    });

    FakeServer {
        port,
        posted,
        handle,
    }
}

async fn handle_client(socket: TcpStream, posted: Arc<Mutex<Vec<Vec<String>>>>) {
    let (read_half, mut out) = socket.into_split();
    let mut lines = BufReader::new(read_half).lines();

    out.write_all(b"200 fake ready\r\n").await.unwrap();

    while let Some(line) = lines.next_line().await.unwrap_or(None) {
        let upper = line.to_ascii_uppercase();

        if upper.starts_with("CAPABILITIES") {
            write(&mut out, "101 Capability list\r\nVERSION 2\r\nREADER\r\nPOST\r\nOVER\r\n.\r\n").await;
        } else if upper.starts_with("AUTHINFO USER") {
            write(&mut out, "381 Password required\r\n").await;
        } else if upper.starts_with("AUTHINFO PASS") {
            write(&mut out, "281 Authentication accepted\r\n").await;
        } else if upper.starts_with("LIST ACTIVE") {
            write(
                &mut out,
                "215 list follows\r\nalt.hono.test 12 11 y\r\nalt.leer 0 0 n\r\n.\r\n",
            )
            .await;
        } else if upper.starts_with("GROUP ") {
            write(&mut out, "211 2 11 12 alt.hono.test\r\n").await;
        } else if upper.starts_with("OVER") {
            let range = line[4..].trim();
            let (from, to) = match range.split_once('-') {
                Some((a, b)) => (
                    a.trim().parse::<i64>().unwrap_or(11),
                    b.trim().parse::<i64>().unwrap_or(12),
                ),
                None if !range.is_empty() => {
                    let n = range.parse::<i64>().unwrap_or(11);
                    (n, n)
                }
                None => (11, 12),
            };

            let mut payload = String::from("224 overview follows\r\n");
            for (number, line) in OVERVIEW {
                if *number >= from && *number <= to {
                    payload.push_str(line);
                    payload.push_str("\r\n");
                }
            }
            payload.push_str(".\r\n");
            write(&mut out, &payload).await;
        } else if upper.starts_with("ARTICLE ") {
            if upper.contains("A12") {
                write(
                    &mut out,
                    "220 12 <a12@example.org>\r\n\
                     From: Bob <bob@example.org>\r\n\
                     Subject: Re: Willkommen\r\n\
                     Date: Fri, 14 Nov 2026 11:00:00 +0000\r\n\
                     Message-ID: <a12@example.org>\r\n\
                     References: <a11@example.org>\r\n\
                     In-Reply-To: <a11@example.org>\r\n\
                     \r\n\
                     Antwort darauf\r\n\
                     .\r\n",
                )
                .await;
            } else {
                write(
                    &mut out,
                    "220 11 <a11@example.org>\r\n\
                     From: Alice <alice@example.org>\r\n\
                     Subject: Willkommen\r\n\
                     Date: Fri, 14 Nov 2026 10:00:00 +0000\r\n\
                     Message-ID: <a11@example.org>\r\n\
                     \r\n\
                     ..fuehrender Punkt\r\n\
                     Erster Beitrag\r\n\
                     .\r\n",
                )
                .await;
            }
        } else if upper == "POST" {
            write(&mut out, "340 send article\r\n").await;
            let mut article = Vec::new();
            while let Some(line) = lines.next_line().await.unwrap_or(None) {
                if line == "." {
                    break;
                }
                article.push(line);
            }
            posted.lock().unwrap().push(article);
            write(&mut out, "240 article received\r\n").await;
        } else if upper == "QUIT" {
            write(&mut out, "205 bye\r\n").await;
            break;
        } else {
            write(&mut out, "500 unknown\r\n").await;
        }
    }
}

async fn write(out: &mut tokio::net::tcp::OwnedWriteHalf, payload: &str) {
    let _ = out.write_all(payload.as_bytes()).await;
    let _ = out.flush().await;
}
