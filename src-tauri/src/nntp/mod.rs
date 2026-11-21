//! NNTP-Client für hono.
//!
//! Deckt die für einen Chat-Client nötigen Teile von RFC 3977 ab:
//! Greeting, CAPABILITIES, AUTHINFO, LIST ACTIVE, GROUP, OVER, ARTICLE, POST.
//! Transport läuft über TCP mit implizitem TLS, STARTTLS oder (nur für Tests) Klartext.

use std::io;
use std::pin::Pin;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::task::{Context, Poll};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use thiserror::Error;
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncWrite, AsyncWriteExt, BufReader, ReadBuf};
use tokio::net::TcpStream;
use tokio::time::timeout;
use tokio_rustls::client::TlsStream;
use tokio_rustls::rustls::pki_types::ServerName;
use tokio_rustls::rustls::{ClientConfig, RootCertStore};
use tokio_rustls::TlsConnector;

/// Schutz gegen Endloszeilen von fehlerhaften Servern (1 MiB pro Zeile).
const MAX_LINE_BYTES: usize = 1024 * 1024;

static MESSAGE_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Error)]
pub enum NntpError {
    #[error("Netzwerkfehler: {0}")]
    Io(#[from] io::Error),
    #[error("TLS-Fehler: {0}")]
    Tls(String),
    #[error("Zeitüberschreitung – der Server hat nicht geantwortet")]
    Timeout,
    #[error("Server hat die Verbindung geschlossen")]
    Disconnected,
    #[error("Protokollfehler: {0}")]
    Protocol(String),
    #[error("Anmeldung fehlgeschlagen: {0}")]
    Auth(String),
    #[error("Server antwortet {code}: {text}")]
    Server { code: u16, text: String },
    #[error("Dieser Server erlaubt kein Posten")]
    PostingDisabled,
}

pub type Result<T> = std::result::Result<T, NntpError>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum TlsMode {
    #[default]
    Implicit,
    StartTls,
    None,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    pub host: String,
    #[serde(default = "default_port")]
    pub port: u16,
    #[serde(default)]
    pub tls_mode: TlsMode,
    #[serde(default)]
    pub username: Option<String>,
    #[serde(default)]
    pub password: Option<String>,
    #[serde(default = "default_timeout")]
    pub timeout_secs: u64,
}

fn default_port() -> u16 {
    563
}

fn default_timeout() -> u64 {
    30
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ServerInfo {
    pub greeting: String,
    pub capabilities: Vec<String>,
    pub can_post: bool,
    pub tls: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Newsgroup {
    pub name: String,
    pub high: i64,
    pub low: i64,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupSelection {
    pub name: String,
    pub count: i64,
    pub low: i64,
    pub high: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OverviewEntry {
    pub number: i64,
    pub subject: String,
    pub author: String,
    pub author_address: String,
    pub date: String,
    pub message_id: String,
    pub references: String,
    pub bytes: u64,
    pub lines: u64,
    pub extra: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Article {
    pub message_id: String,
    pub headers: Vec<(String, String)>,
    pub body: String,
}

impl Article {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutgoingArticle {
    pub headers: Vec<(String, String)>,
    pub body: String,
}

#[derive(Debug, Clone)]
struct Response {
    code: u16,
    text: String,
}

/// Einheitlicher Stream, damit derselbe Leser über Klartext und TLS läuft.
enum Stream {
    Plain(TcpStream),
    Tls(Box<TlsStream<TcpStream>>),
}

impl AsyncRead for Stream {
    fn poll_read(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        match self.get_mut() {
            Stream::Plain(s) => Pin::new(s).poll_read(cx, buf),
            Stream::Tls(s) => Pin::new(s.as_mut()).poll_read(cx, buf),
        }
    }
}

impl AsyncWrite for Stream {
    fn poll_write(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        match self.get_mut() {
            Stream::Plain(s) => Pin::new(s).poll_write(cx, buf),
            Stream::Tls(s) => Pin::new(s.as_mut()).poll_write(cx, buf),
        }
    }

    fn poll_flush(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        match self.get_mut() {
            Stream::Plain(s) => Pin::new(s).poll_flush(cx),
            Stream::Tls(s) => Pin::new(s.as_mut()).poll_flush(cx),
        }
    }

    fn poll_shutdown(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        match self.get_mut() {
            Stream::Plain(s) => Pin::new(s).poll_shutdown(cx),
            Stream::Tls(s) => Pin::new(s.as_mut()).poll_shutdown(cx),
        }
    }
}

fn tls_config() -> std::result::Result<Arc<ClientConfig>, NntpError> {
    let mut roots = RootCertStore::empty();
    let native = rustls_native_certs::load_native_certs();
    for cert in native.certs {
        let _ = roots.add(cert);
    }
    if roots.is_empty() {
        roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    }

    let provider = Arc::new(tokio_rustls::rustls::crypto::ring::default_provider());
    let config = ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .map_err(|e| NntpError::Tls(e.to_string()))?
        .with_root_certificates(roots)
        .with_no_client_auth();

    Ok(Arc::new(config))
}

async fn tls_connect(tcp: TcpStream, host: &str, timeout_dur: Duration) -> Result<TlsStream<TcpStream>> {
    let connector = TlsConnector::from(tls_config()?);
    let server_name = ServerName::try_from(host.to_string())
        .map_err(|_| NntpError::Tls(format!("Ungültiger Hostname: {host}")))?;
    timeout(timeout_dur, connector.connect(server_name, tcp))
        .await
        .map_err(|_| NntpError::Timeout)?
        .map_err(|e| NntpError::Tls(e.to_string()))
}

async fn read_line(reader: &mut BufReader<Stream>, timeout_dur: Duration) -> Result<String> {
    let mut buf = Vec::new();
    let read = timeout(timeout_dur, reader.read_until(b'\n', &mut buf))
        .await
        .map_err(|_| NntpError::Timeout)??;

    if read == 0 {
        return Err(NntpError::Disconnected);
    }
    if buf.len() > MAX_LINE_BYTES {
        return Err(NntpError::Protocol("Zeile zu lang".into()));
    }
    while matches!(buf.last(), Some(b'\n') | Some(b'\r')) {
        buf.pop();
    }
    // Usenet ist nicht garantiert UTF-8; kaputte Bytes dürfen die Verbindung nicht abbrechen.
    Ok(String::from_utf8_lossy(&buf).into_owned())
}

async fn read_status(reader: &mut BufReader<Stream>, timeout_dur: Duration) -> Result<Response> {
    let line = read_line(reader, timeout_dur).await?;
    if line.len() < 3 {
        return Err(NntpError::Protocol(format!("Kurzantwort: {line:?}")));
    }
    let code = line[..3]
        .parse::<u16>()
        .map_err(|_| NntpError::Protocol(format!("Kein Statuscode: {line:?}")))?;
    Ok(Response {
        code,
        text: line[3..].trim_start().to_string(),
    })
}

async fn read_data_block(reader: &mut BufReader<Stream>, timeout_dur: Duration) -> Result<Vec<String>> {
    let mut lines = Vec::new();
    loop {
        let line = read_line(reader, timeout_dur).await?;
        if line == "." {
            break;
        }
        // Dot-Stuffing rückgängig machen (RFC 3977, 3.1.1)
        lines.push(match line.strip_prefix('.') {
            Some(rest) => rest.to_string(),
            None => line,
        });
    }
    Ok(lines)
}

async fn write_line(reader: &mut BufReader<Stream>, line: &str) -> Result<()> {
    let clean = line.replace(['\r', '\n'], " ");
    let mut buf = String::with_capacity(clean.len() + 2);
    buf.push_str(&clean);
    buf.push_str("\r\n");
    let inner = reader.get_mut();
    inner.write_all(buf.as_bytes()).await?;
    inner.flush().await?;
    Ok(())
}

/// Liest die Statuszeile. Codes mit Datenblock (1xx, 215, 220 …, 224) werden nachgeladen
/// vom Aufrufer – hier wird nur entschieden, ob Daten folgen.
fn carries_data(code: u16) -> bool {
    code / 100 == 1 || matches!(code, 215 | 220 | 221 | 222 | 224 | 225 | 230)
}

pub struct NntpClient {
    reader: BufReader<Stream>,
    timeout: Duration,
    info: ServerInfo,
}

impl NntpClient {
    pub async fn connect(cfg: &ServerConfig) -> Result<Self> {
        if cfg.host.trim().is_empty() {
            return Err(NntpError::Protocol("Kein Server angegeben".into()));
        }

        let timeout_dur = Duration::from_secs(cfg.timeout_secs.clamp(5, 300));
        let tcp = timeout(timeout_dur, TcpStream::connect((cfg.host.as_str(), cfg.port)))
            .await
            .map_err(|_| NntpError::Timeout)??;
        let _ = tcp.set_nodelay(true);

        let mut tls_active = false;
        let stream = match cfg.tls_mode {
            TlsMode::Implicit => {
                tls_active = true;
                Stream::Tls(Box::new(tls_connect(tcp, &cfg.host, timeout_dur).await?))
            }
            TlsMode::StartTls | TlsMode::None => Stream::Plain(tcp),
        };

        let mut reader = BufReader::new(stream);

        let greeting = read_status(&mut reader, timeout_dur).await?;
        let can_post = match greeting.code {
            200 => true,
            201 => false,
            _ => {
                return Err(NntpError::Server {
                    code: greeting.code,
                    text: greeting.text,
                })
            }
        };

        // CAPABILITIES ist optional; ältere Server antworten mit 500.
        let mut capabilities = Vec::new();
        write_line(&mut reader, "CAPABILITIES").await?;
        let caps_status = read_status(&mut reader, timeout_dur).await?;
        if caps_status.code == 101 {
            capabilities = read_data_block(&mut reader, timeout_dur).await?;
        } else if carries_data(caps_status.code) {
            let _ = read_data_block(&mut reader, timeout_dur).await?;
        }

        if cfg.tls_mode == TlsMode::StartTls {
            let offered = capabilities
                .iter()
                .any(|c| c.to_ascii_uppercase().starts_with("STARTTLS"));
            if !offered {
                return Err(NntpError::Protocol(
                    "Server bietet kein STARTTLS an".into(),
                ));
            }

            write_line(&mut reader, "STARTTLS").await?;
            let status = read_status(&mut reader, timeout_dur).await?;
            if status.code != 382 {
                return Err(NntpError::Server {
                    code: status.code,
                    text: status.text,
                });
            }

            let plain = match reader.into_inner() {
                Stream::Plain(s) => s,
                Stream::Tls(_) => return Err(NntpError::Protocol("STARTTLS doppelt angefordert".into())),
            };
            let tls = tls_connect(plain, &cfg.host, timeout_dur).await?;
            reader = BufReader::new(Stream::Tls(Box::new(tls)));
            tls_active = true;

            // Nach dem Aufstieg müssen die Fähigkeiten neu erfragt werden.
            write_line(&mut reader, "CAPABILITIES").await?;
            let caps_status = read_status(&mut reader, timeout_dur).await?;
            if caps_status.code == 101 {
                capabilities = read_data_block(&mut reader, timeout_dur).await?;
            } else if carries_data(caps_status.code) {
                let _ = read_data_block(&mut reader, timeout_dur).await?;
            }
        }

        if let Some(user) = cfg.username.as_deref().map(str::trim).filter(|u| !u.is_empty()) {
            write_line(&mut reader, &format!("AUTHINFO USER {user}")).await?;
            let status = read_status(&mut reader, timeout_dur).await?;
            match status.code {
                281 => {}
                381 => {
                    let pass = cfg.password.as_deref().unwrap_or("");
                    write_line(&mut reader, &format!("AUTHINFO PASS {pass}")).await?;
                    let status = read_status(&mut reader, timeout_dur).await?;
                    if status.code != 281 {
                        return Err(NntpError::Auth(format!("{} {}", status.code, status.text)));
                    }
                }
                _ => {
                    return Err(NntpError::Auth(format!("{} {}", status.code, status.text)));
                }
            }
        }

        let capabilities_post = capabilities
            .iter()
            .any(|c| c.to_ascii_uppercase().starts_with("POST"));
        let can_post = can_post && (capabilities.is_empty() || capabilities_post);

        Ok(Self {
            reader,
            timeout: timeout_dur,
            info: ServerInfo {
                greeting: greeting.text,
                capabilities,
                can_post,
                tls: tls_active,
            },
        })
    }

    pub fn info(&self) -> &ServerInfo {
        &self.info
    }

    #[allow(dead_code)]
    pub fn supports(&self, capability: &str) -> bool {
        self.info
            .capabilities
            .iter()
            .any(|c| c.to_ascii_uppercase().starts_with(&capability.to_ascii_uppercase()))
    }

    async fn command(&mut self, line: &str) -> Result<Response> {
        write_line(&mut self.reader, line).await?;
        read_status(&mut self.reader, self.timeout).await
    }

    async fn command_multiline(&mut self, line: &str) -> Result<(Response, Vec<String>)> {
        let status = self.command(line).await?;
        let data = if carries_data(status.code) {
            read_data_block(&mut self.reader, self.timeout).await?
        } else {
            Vec::new()
        };
        Ok((status, data))
    }

    pub async fn list_groups(&mut self, filter: Option<&str>) -> Result<Vec<Newsgroup>> {
        let command = match filter.map(str::trim).filter(|f| !f.is_empty()) {
            Some(f) => format!("LIST ACTIVE {f}"),
            None => "LIST ACTIVE".to_string(),
        };
        let (status, lines) = self.command_multiline(&command).await?;
        if status.code != 215 {
            return Err(NntpError::Server {
                code: status.code,
                text: status.text,
            });
        }

        Ok(lines
            .iter()
            .filter_map(|line| {
                let mut parts = line.split_whitespace();
                let name = parts.next()?;
                let high = parts.next().and_then(|v| v.parse().ok()).unwrap_or(0);
                let low = parts.next().and_then(|v| v.parse().ok()).unwrap_or(0);
                let status = parts.next().unwrap_or("?").to_string();
                Some(Newsgroup {
                    name: name.to_string(),
                    high,
                    low,
                    status,
                })
            })
            .collect())
    }

    pub async fn select_group(&mut self, name: &str) -> Result<GroupSelection> {
        let status = self.command(&format!("GROUP {name}")).await?;
        if status.code != 211 {
            return Err(NntpError::Server {
                code: status.code,
                text: status.text,
            });
        }
        let mut parts = status.text.split_whitespace();
        let count = parts.next().and_then(|v| v.parse().ok()).unwrap_or(0);
        let low = parts.next().and_then(|v| v.parse().ok()).unwrap_or(0);
        let high = parts.next().and_then(|v| v.parse().ok()).unwrap_or(0);
        let name = parts.next().unwrap_or(name).to_string();
        Ok(GroupSelection {
            name,
            count,
            low,
            high,
        })
    }

    pub async fn overview(&mut self, from: i64, to: i64) -> Result<Vec<OverviewEntry>> {
        let command = if from <= 0 {
            "OVER".to_string()
        } else {
            format!("OVER {from}-{to}")
        };
        let (status, lines) = self.command_multiline(&command).await?;
        if status.code != 224 {
            return Err(NntpError::Server {
                code: status.code,
                text: status.text,
            });
        }
        Ok(lines.iter().filter_map(|line| parse_overview_line(line)).collect())
    }

    pub async fn article(&mut self, message_id: &str) -> Result<Article> {
        let arg = if message_id.trim_start().starts_with('<') {
            message_id.trim().to_string()
        } else {
            format!("<{}>", message_id.trim())
        };
        let (status, lines) = self.command_multiline(&format!("ARTICLE {arg}")).await?;
        if status.code != 220 {
            return Err(NntpError::Server {
                code: status.code,
                text: status.text,
            });
        }

        let split = lines.iter().position(|l| l.is_empty());
        let (header_lines, body_lines) = match split {
            Some(idx) => (&lines[..idx], &lines[idx + 1..]),
            None => (&lines[..], &lines[lines.len()..]),
        };

        let headers = parse_headers(header_lines);
        let message_id = headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case("message-id"))
            .map(|(_, v)| v.trim_matches(|c| c == '<' || c == '>').to_string())
            .unwrap_or_else(|| message_id.trim_matches(|c| c == '<' || c == '>').to_string());

        Ok(Article {
            message_id,
            headers,
            body: body_lines.join("\n"),
        })
    }

    pub async fn post(&mut self, article: &OutgoingArticle) -> Result<()> {
        if !self.info.can_post {
            return Err(NntpError::PostingDisabled);
        }

        let status = self.command("POST").await?;
        if status.code != 340 {
            return Err(NntpError::Server {
                code: status.code,
                text: status.text,
            });
        }

        let mut buf = String::new();
        for (name, value) in &article.headers {
            let clean_name = name.replace(['\r', '\n', ':'], "").trim().to_string();
            let clean_value = value.replace(['\r', '\n'], " ").trim().to_string();
            if clean_name.is_empty() {
                continue;
            }
            buf.push_str(&clean_name);
            buf.push_str(": ");
            buf.push_str(&clean_value);
            buf.push_str("\r\n");
        }
        buf.push_str("\r\n");

        for line in article.body.replace("\r\n", "\n").split('\n') {
            // Dot-Stuffing: Zeilen, die mit '.' beginnen, werden verdoppelt.
            if line.starts_with('.') {
                buf.push('.');
            }
            buf.push_str(line);
            buf.push_str("\r\n");
        }
        buf.push_str(".\r\n");

        let inner = self.reader.get_mut();
        inner.write_all(buf.as_bytes()).await?;
        inner.flush().await?;

        let status = read_status(&mut self.reader, self.timeout).await?;
        if status.code != 240 {
            return Err(NntpError::Server {
                code: status.code,
                text: status.text,
            });
        }
        Ok(())
    }

    pub async fn quit(&mut self) {
        let _ = write_line(&mut self.reader, "QUIT").await;
        let _ = read_status(&mut self.reader, Duration::from_secs(2)).await;
    }
}

fn parse_overview_line(line: &str) -> Option<OverviewEntry> {
    let fields: Vec<&str> = line.split('\t').collect();
    if fields.len() < 6 {
        return None;
    }
    let number = fields[0].trim().parse::<i64>().ok()?;
    let (author, author_address) = split_from(fields[2]);
    Some(OverviewEntry {
        number,
        subject: fields[1].to_string(),
        author,
        author_address,
        date: fields[3].to_string(),
        message_id: fields[4]
            .trim()
            .trim_matches(|c| c == '<' || c == '>')
            .to_string(),
        references: fields.get(5).copied().unwrap_or("").to_string(),
        bytes: fields.get(6).and_then(|v| v.trim().parse().ok()).unwrap_or(0),
        lines: fields.get(7).and_then(|v| v.trim().parse().ok()).unwrap_or(0),
        extra: fields.get(8..).unwrap_or(&[]).iter().map(|s| s.to_string()).collect(),
    })
}

/// Zerlegt "Name <adresse>" in Anzeigename und Adresse.
pub fn split_from(from: &str) -> (String, String) {
    let from = from.trim();
    if let (Some(start), Some(end)) = (from.rfind('<'), from.rfind('>')) {
        if start < end {
            let address = from[start + 1..end].trim().to_string();
            let name = from[..start].trim().trim_matches('"').trim().to_string();
            return (if name.is_empty() { address.clone() } else { name }, address);
        }
    }
    (from.to_string(), from.to_string())
}

/// Header-Block einlesen und Fortsetzungszeilen zusammenführen.
pub fn parse_headers(lines: &[String]) -> Vec<(String, String)> {
    let mut headers: Vec<(String, String)> = Vec::new();
    for line in lines {
        if line.starts_with(' ') || line.starts_with('\t') {
            if let Some(last) = headers.last_mut() {
                last.1.push(' ');
                last.1.push_str(line.trim());
            }
            continue;
        }
        if let Some((name, value)) = line.split_once(':') {
            headers.push((name.trim().to_string(), value.trim().to_string()));
        }
    }
    headers
}

/// Erzeugt eine Message-ID mit Domain aus der eigenen Mailadresse.
pub fn generate_message_id(mail: Option<&str>) -> String {
    let domain = mail
        .and_then(|m| m.split('@').nth(1))
        .map(str::trim)
        .filter(|d| !d.is_empty())
        .unwrap_or("hono.local");
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let counter = MESSAGE_COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("<{nanos:x}.{counter:x}@{}>", sanitize_domain(domain))
}

fn sanitize_domain(domain: &str) -> String {
    domain
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '-' { c } else { '-' })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support;
    use std::sync::atomic::Ordering;

    fn test_config(port: u16) -> ServerConfig {
        ServerConfig {
            host: "127.0.0.1".into(),
            port,
            tls_mode: TlsMode::None,
            username: Some("tester".into()),
            password: Some("geheim".into()),
            timeout_secs: 5,
        }
    }

    #[tokio::test]
    async fn voller_ablauf() {
        let _ = MESSAGE_COUNTER.swap(0, Ordering::Relaxed);
        let server = test_support::fake_server().await;
        let port = server.port;
        let mut client = NntpClient::connect(&test_config(port)).await.unwrap();

        assert!(!client.info().tls);
        assert!(client.info().can_post);
        assert!(client.supports("POST"));

        let groups = client.list_groups(None).await.unwrap();
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].name, test_support::GROUP);
        assert_eq!(groups[0].high, 12);
        assert_eq!(groups[1].name, "alt.leer");
        assert_eq!(groups[1].high, 0);

        let selection = client.select_group(test_support::GROUP).await.unwrap();
        assert_eq!(selection.count, 2);
        assert_eq!(selection.low, 11);
        assert_eq!(selection.high, 12);

        let overview = client.overview(11, 12).await.unwrap();
        assert_eq!(overview.len(), 2);
        assert_eq!(overview[0].message_id, "a11@example.org");
        assert_eq!(overview[0].author, "Alice");
        assert_eq!(overview[0].author_address, "alice@example.org");
        assert_eq!(overview[1].references, "<a11@example.org>");
        assert_eq!(overview[1].bytes, 140);

        let article = client.article("<a11@example.org>").await.unwrap();
        assert_eq!(article.message_id, "a11@example.org");
        assert_eq!(article.header("Subject"), Some("Willkommen"));
        assert_eq!(article.body, ".fuehrender Punkt\nErster Beitrag");

        let outgoing = OutgoingArticle {
            headers: vec![
                ("From".into(), "Bob <bob@example.org>".into()),
                ("Newsgroups".into(), test_support::GROUP.into()),
                ("Subject".into(), "test".into()),
                (
                    "Message-ID".into(),
                    generate_message_id(Some("bob@example.org")),
                ),
            ],
            body: ".beginnt mit Punkt\nzweite Zeile".into(),
        };
        client.post(&outgoing).await.unwrap();
        client.quit().await;
    }

    #[test]
    fn from_zerlegung() {
        assert_eq!(
            split_from("Alice <alice@example.org>"),
            ("Alice".to_string(), "alice@example.org".to_string())
        );
        assert_eq!(
            split_from("\"Doe, John\" <john@example.org>"),
            ("Doe, John".to_string(), "john@example.org".to_string())
        );
        assert_eq!(
            split_from("nur@example.org"),
            ("nur@example.org".to_string(), "nur@example.org".to_string())
        );
    }

    #[test]
    fn header_faltung() {
        let lines = vec![
            "Subject: ein langer".to_string(),
            "  Betreff".to_string(),
            "From: a@b.c".to_string(),
        ];
        let headers = parse_headers(&lines);
        assert_eq!(headers[0].1, "ein langer Betreff");
    }

    #[test]
    fn message_id_hat_domain() {
        let id = generate_message_id(Some("ich@meine-domain.de"));
        assert!(id.starts_with('<'));
        assert!(id.ends_with("@meine-domain.de>"));
    }
}
