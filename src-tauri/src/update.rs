//! Update-Prüfung: fragt die GitHub-Releases-API des Projekts ab.
//!
//! Bewusst klein gehalten: ein HTTPS-GET auf `/releases/latest`, kein
//! Updater-Framework, kein automatischer Download. Ergebnis ist nur ein
//! Hinweis mit Version und Link.

use std::sync::Arc;
use std::time::Duration;

use serde::Serialize;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio_rustls::rustls::pki_types::ServerName;
use tokio_rustls::rustls::{ClientConfig, RootCertStore};
use tokio_rustls::TlsConnector;

const HOST: &str = "api.github.com";
const PATH: &str = "/repos/modestcoders-com/hono/releases/latest";
const TIMEOUT: Duration = Duration::from_secs(12);

#[derive(Debug, Clone, Serialize)]
pub struct UpdateInfo {
    pub current: String,
    pub latest: String,
    pub tag: String,
    pub url: String,
    pub notes: String,
    pub published_at: String,
    pub update_available: bool,
}

fn tls_config() -> Result<Arc<ClientConfig>, String> {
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
        .map_err(|e| e.to_string())?
        .with_root_certificates(roots)
        .with_no_client_auth();
    Ok(Arc::new(config))
}

/// Zerlegt eine HTTP/1.1-Antwort mit `Connection: close` in Status und Body.
fn parse_http_response(raw: &[u8]) -> Result<(u16, Vec<u8>), String> {
    let split = raw
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .ok_or("Ungültige HTTP-Antwort")?;
    let head = String::from_utf8_lossy(&raw[..split]).to_string();
    let mut lines = head.split("\r\n");
    let status_line = lines.next().unwrap_or_default();
    let status: u16 = status_line
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .ok_or("Kein Statuscode in der HTTP-Antwort")?;

    let chunked = lines.any(|line| {
        line.to_ascii_lowercase()
            .starts_with("transfer-encoding:")
            && line.to_ascii_lowercase().contains("chunked")
    });
    let body = raw[split + 4..].to_vec();
    if !chunked {
        return Ok((status, body));
    }

    // Chunked: "<größe hex>\r\n<daten>\r\n...0\r\n\r\n"
    let mut out = Vec::new();
    let mut rest: &[u8] = &body;
    loop {
        let Some(pos) = rest.windows(2).position(|w| w == b"\r\n") else {
            break;
        };
        let size_text = String::from_utf8_lossy(&rest[..pos]);
        let size = usize::from_str_radix(size_text.trim().split(';').next().unwrap_or("0"), 16)
            .map_err(|_| "Ungültiger Chunk in der HTTP-Antwort")?;
        rest = &rest[pos + 2..];
        if size == 0 {
            break;
        }
        if rest.len() < size {
            return Err("Abgeschnittene HTTP-Antwort".into());
        }
        out.extend_from_slice(&rest[..size]);
        rest = &rest[size..];
        if rest.starts_with(b"\r\n") {
            rest = &rest[2..];
        }
    }
    Ok((status, out))
}

async fn https_get(path: &str) -> Result<(u16, Vec<u8>), String> {
    let tcp = tokio::time::timeout(TIMEOUT, TcpStream::connect((HOST, 443)))
        .await
        .map_err(|_| "Verbindung zu GitHub hat zu lange gedauert".to_string())?
        .map_err(|e| format!("GitHub nicht erreichbar: {e}"))?;

    let connector = TlsConnector::from(tls_config()?);
    let server_name = ServerName::try_from(HOST.to_string()).map_err(|e| e.to_string())?;
    let mut stream = tokio::time::timeout(TIMEOUT, connector.connect(server_name, tcp))
        .await
        .map_err(|_| "TLS-Handshake mit GitHub hat zu lange gedauert".to_string())?
        .map_err(|e| format!("TLS-Fehler: {e}"))?;

    let request = format!(
        "GET {path} HTTP/1.1\r\nHost: {HOST}\r\nUser-Agent: hono/{}\r\nAccept: application/vnd.github+json\r\nConnection: close\r\n\r\n",
        env!("CARGO_PKG_VERSION")
    );
    stream
        .write_all(request.as_bytes())
        .await
        .map_err(|e| format!("Anfrage fehlgeschlagen: {e}"))?;

    let mut raw = Vec::new();
    tokio::time::timeout(TIMEOUT, stream.read_to_end(&mut raw))
        .await
        .map_err(|_| "Antwort von GitHub hat zu lange gedauert".to_string())?
        .map_err(|e| format!("Antwort nicht lesbar: {e}"))?;

    parse_http_response(&raw)
}

/// Vergleicht zwei Versionsnummern schlicht nach ihren Zahlteilen.
/// `true`, wenn `candidate` neuer als `current` ist.
pub fn is_newer(candidate: &str, current: &str) -> bool {
    fn parts(value: &str) -> Vec<u64> {
        value
            .trim()
            .trim_start_matches(['v', 'V'])
            .split(['.', '-', '+'])
            .map(|part| {
                part.chars()
                    .take_while(|c| c.is_ascii_digit())
                    .collect::<String>()
                    .parse::<u64>()
                    .unwrap_or(0)
            })
            .take(4)
            .collect()
    }
    let mut a = parts(candidate);
    let mut b = parts(current);
    let len = a.len().max(b.len());
    a.resize(len, 0);
    b.resize(len, 0);
    a > b
}

pub async fn check() -> Result<UpdateInfo, String> {
    let (status, body) = https_get(PATH).await?;
    let current = env!("CARGO_PKG_VERSION").to_string();

    if status == 404 {
        return Err(format!(
            "Kein öffentliches Release gefunden (Repository noch privat oder noch kein Release veröffentlicht). Installiert: {current}"
        ));
    }
    if status != 200 {
        return Err(format!("GitHub antwortet mit Status {status}"));
    }

    let value: serde_json::Value =
        serde_json::from_slice(&body).map_err(|e| format!("Antwort nicht lesbar: {e}"))?;
    let tag = value
        .get("tag_name")
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string();
    let tag = if tag.is_empty() {
        return Err("Release ohne Versionsnummer".into());
    } else {
        tag
    };
    let latest = tag.trim_start_matches(['v', 'V']).to_string();
    let url = value
        .get("html_url")
        .and_then(|v| v.as_str())
        .unwrap_or("https://github.com/modestcoders-com/hono/releases")
        .to_string();
    let notes = value
        .get("body")
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string();
    let published_at = value
        .get("published_at")
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string();

    Ok(UpdateInfo {
        update_available: is_newer(&latest, &current),
        current,
        latest,
        tag,
        url,
        notes,
        published_at,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn update_erkennt_juengere_version() {
        assert!(is_newer("0.5.0", "0.4.0"));
        assert!(is_newer("v0.4.1", "0.4.0"));
        assert!(!is_newer("0.4.0", "0.4.0"));
        assert!(!is_newer("0.3.9", "0.4.0"));
    }

    #[test]
    fn update_vergleicht_zaehlerrichtig() {
        assert!(is_newer("0.10.0", "0.9.9"));
        assert!(is_newer("1.0", "0.9"));
        assert!(!is_newer("v0.4.0", "0.4"));
    }

    #[test]
    fn chunked_antwort_wird_ausgepackt() {
        let raw = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n5\r\nhello\r\n6\r\n world\r\n0\r\n\r\n";
        let (status, body) = parse_http_response(raw).unwrap();
        assert_eq!(status, 200);
        assert_eq!(String::from_utf8(body).unwrap(), "hello world");
    }

    #[test]
    fn antwort_mit_content_length_bleibt_unveraendert() {
        let raw = b"HTTP/1.1 404 Not Found\r\nContent-Length: 2\r\n\r\n{}";
        let (status, body) = parse_http_response(raw).unwrap();
        assert_eq!(status, 404);
        assert_eq!(body, b"{}");
    }

    /// Echter Abruf gegen GitHub. Läuft nur mit `cargo test -- --ignored`.
    #[tokio::test]
    #[ignore]
    async fn live_abruf_gegen_github() {
        let result = check().await;
        println!("{result:?}");
        assert!(result.is_ok() || result.unwrap_err().contains("Release"));
    }
}
