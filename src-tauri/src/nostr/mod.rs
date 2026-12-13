//! Nostr-Kern: Schlüssel, Events, Signaturen, Filter.
//!
//! Deckt NIP-01 ab: Event-Format, Event-ID als SHA-256 über die serialisierte
//! Form, Signatur mit Schnorr (BIP-340). NIP-19 für npub/nsec.
//!
//! Nachrichten in Gruppen tragen ein `h`-Tag. Das ist das Format, das NIP-29
//! verwendet – ein späterer Wechsel zu einem Relay mit echter Gruppenverwaltung
//! braucht damit keine Umschreibung der Daten.

use sha2::{Digest, Sha256};
use thiserror::Error;

pub mod dm;
pub mod pool;

#[cfg(test)]
mod test_relay;


pub const KIND_PROFILE: u64 = 0;
pub const KIND_NOTE: u64 = 1;
pub const KIND_CONTACT_LIST: u64 = 3;
/// Direktnachricht (NIP-04, veraltet aber verbreitet).
pub const KIND_DM: u64 = 4;
/// Gruppen-Metadaten (addressable, `d`-Tag = Gruppen-ID).
pub const KIND_GROUP: u64 = 30000;

#[derive(Debug, Error)]
pub enum NostrError {
    #[error("Ungültiger Schlüssel: {0}")]
    Key(String),
    #[error("Ungültiges Event: {0}")]
    Event(String),
    #[error("JSON-Fehler: {0}")]
    Json(#[from] serde_json::Error),
    #[error("Netzwerkfehler: {0}")]
    Network(String),
    #[error("Relais hat abgelehnt: {0}")]
    Rejected(String),
}

pub type Result<T> = std::result::Result<T, NostrError>;

// ---------------------------------------------------------------- Events

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Event {
    pub id: String,
    pub pubkey: String,
    pub created_at: u64,
    pub kind: u64,
    pub tags: Vec<Vec<String>>,
    pub content: String,
    pub sig: String,
}

impl Event {
    /// Unsigniertes Event; `sign` ergänzt pubkey, id und Signatur.
    pub fn draft(kind: u64, tags: Vec<Vec<String>>, content: impl Into<String>) -> Self {
        Self {
            id: String::new(),
            pubkey: String::new(),
            created_at: now(),
            kind,
            tags,
            content: content.into(),
            sig: String::new(),
        }
    }

    /// Genau die Form, über die die ID gebildet wird:
    /// `[0, pubkey, created_at, kind, tags, content]`.
    fn id_payload(&self) -> std::result::Result<String, NostrError> {
        let payload = serde_json::json!([
            0,
            self.pubkey,
            self.created_at,
            self.kind,
            self.tags,
            self.content
        ]);
        Ok(serde_json::to_string(&payload)?)
    }

    pub fn compute_id(&self) -> std::result::Result<String, NostrError> {
        let payload = self.id_payload()?;
        let digest = Sha256::digest(payload.as_bytes());
        Ok(hex::encode(digest))
    }

    /// Prüft ID und Signatur eines eingehenden Events.
    pub fn verify(&self) -> std::result::Result<(), NostrError> {
        let expected = self.compute_id()?;
        if expected != self.id {
            return Err(NostrError::Event("ID passt nicht zum Inhalt".into()));
        }
        Keys::verify_signature(&self.pubkey, &self.id, &self.sig)
    }

    pub fn tag_values(&self, name: &str) -> Vec<String> {
        self.tags
            .iter()
            .filter(|tag| tag.first().map(|t| t.as_str()) == Some(name))
            .filter_map(|tag| tag.get(1).cloned())
            .collect()
    }

    pub fn first_tag(&self, name: &str) -> Option<String> {
        self.tag_values(name).into_iter().next()
    }

    pub fn is_group_message(&self) -> bool {
        self.first_tag("h").is_some()
    }
}

pub fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

// ---------------------------------------------------------------- Gruppen-IDs

/// Lesbare Zufallszeichen: Crockford-Base32 ohne i, l, o und u. Verwechselbare
/// Zeichen fallen weg, und es entsteht kein Wort, das jemanden ärgert.
const CROCKFORD: &[u8; 32] = b"0123456789abcdefghjkmnpqrstvwxyz";

/// Suffix-Länge. Acht Zeichen sind 40 Bit Zufall; eine Doppelung wird erst ab
/// etwa einer Million Gruppen wahrscheinlich.
const SUFFIX_LEN: usize = 8;

/// Macht aus einem Anzeigenamen einen Slug: ASCII, klein, nur a-z, 0-9 und
/// Bindestriche. Umlaute werden ausgeschrieben, alles andere zu '-' gefasst.
pub fn slug_id(text: &str) -> String {
    let mut out = String::new();
    for ch in text.to_lowercase().chars() {
        match ch {
            'ä' => out.push_str("ae"),
            'ö' => out.push_str("oe"),
            'ü' => out.push_str("ue"),
            'ß' => out.push_str("ss"),
            'a'..='z' | '0'..='9' => out.push(ch),
            // Akzente und Ähnliches: der Grundbuchstabe genügt.
            'à' | 'á' | 'â' | 'ã' | 'å' => out.push('a'),
            'è' | 'é' | 'ê' | 'ë' => out.push('e'),
            'ì' | 'í' | 'î' | 'ï' => out.push('i'),
            'ò' | 'ó' | 'ô' | 'õ' | 'ø' => out.push('o'),
            'ù' | 'ú' | 'û' => out.push('u'),
            'ç' => out.push('c'),
            'ñ' => out.push('n'),
            _ => out.push('-'),
        }
    }

    // Mehrfache Trennzeichen zusammenfassen, an den Rändern entfernen.
    let mut slug = String::with_capacity(out.len());
    let mut last_dash = false;
    for ch in out.chars() {
        if ch == '-' {
            if !last_dash {
                slug.push('-');
            }
            last_dash = true;
        } else {
            slug.push(ch);
            last_dash = false;
        }
    }
    let slug = slug.trim_matches('-');
    // 24 Zeichen genügen; die ID soll sich noch vorlesen lassen.
    let slug: String = slug.chars().take(24).collect();
    let slug = slug.trim_matches('-').to_string();
    if slug.is_empty() {
        "gruppe".to_string()
    } else {
        slug
    }
}

/// Neue Gruppen-ID: sprechender Slug plus zufälliges Suffix, etwa
/// `hono-welcome-k3m9p2q7`. Der Slug macht sie lesbar, der Zufall eindeutig.
pub fn new_group_id(display_name: &str) -> String {
    use rand::Rng;
    let mut rng = rand::thread_rng();
    let suffix: String = (0..SUFFIX_LEN)
        .map(|_| CROCKFORD[rng.gen_range(0..CROCKFORD.len())] as char)
        .collect();
    format!("{}-{}", slug_id(display_name), suffix)
}

// ---------------------------------------------------------------- Schlüssel

#[derive(Clone)]
pub struct Keys {
    secret: [u8; 32],
    public: [u8; 32],
}

impl std::fmt::Debug for Keys {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Das Geheimnis gehört nicht in Logs.
        write!(f, "Keys({})", self.public_hex())
    }
}

impl Keys {
    fn secp() -> secp256k1::Secp256k1<secp256k1::All> {
        secp256k1::Secp256k1::new()
    }

    pub fn generate() -> Self {
        let (secret, public) = {
            let secp = Self::secp();
            let (secret_key, _) = secp.generate_keypair(&mut rand::thread_rng());
            let keypair = secp256k1::Keypair::from_secret_key(&secp, &secret_key);
            let (xonly, _) = keypair.x_only_public_key();
            (secret_key.secret_bytes(), xonly.serialize())
        };
        Self { secret, public }
    }

    pub fn from_secret_hex(secret_hex: &str) -> Result<Self> {
        let bytes = hex::decode(secret_hex.trim()).map_err(|e| NostrError::Key(e.to_string()))?;
        let secret: [u8; 32] = bytes
            .as_slice()
            .try_into()
            .map_err(|_| NostrError::Key("Geheimer Schlüssel muss 32 Byte haben".into()))?;

        let secp = Self::secp();
        let secret_key = secp256k1::SecretKey::from_slice(&secret)
            .map_err(|e| NostrError::Key(e.to_string()))?;
        let keypair = secp256k1::Keypair::from_secret_key(&secp, &secret_key);
        let (xonly, _) = keypair.x_only_public_key();

        Ok(Self {
            secret,
            public: xonly.serialize(),
        })
    }

    /// Import aus `nsec1…`.
    pub fn from_nsec(nsec: &str) -> Result<Self> {
        let (hrp, data) = bech32::decode(nsec.trim())
            .map_err(|e| NostrError::Key(format!("nsec nicht lesbar: {e}")))?;
        if hrp.as_str() != "nsec" {
            return Err(NostrError::Key(format!("Erwartet nsec, gefunden {}", hrp.as_str())));
        }
        if data.len() != 32 {
            return Err(NostrError::Key("nsec hat falsche Länge".into()));
        }
        Self::from_secret_hex(&hex::encode(data))
    }

    /// Import aus `npub1…` – nur für Anzeige/Prüfung, ohne Signierfähigkeit.
    pub fn public_from_npub(npub: &str) -> Result<String> {
        let (hrp, data) = bech32::decode(npub.trim())
            .map_err(|e| NostrError::Key(format!("npub nicht lesbar: {e}")))?;
        if hrp.as_str() != "npub" {
            return Err(NostrError::Key(format!("Erwartet npub, gefunden {}", hrp.as_str())));
        }
        if data.len() != 32 {
            return Err(NostrError::Key("npub hat falsche Länge".into()));
        }
        Ok(hex::encode(data))
    }

    pub fn secret_hex(&self) -> String {
        hex::encode(self.secret)
    }

    /// Rohbytes für Krypto außerhalb dieses Moduls (NIP-04).
    pub(crate) fn secret_bytes(&self) -> [u8; 32] {
        self.secret
    }

    pub fn public_hex(&self) -> String {
        hex::encode(self.public)
    }

    pub fn npub(&self) -> String {
        let hrp = bech32::Hrp::parse("npub").expect("fester Prefix");
        bech32::encode::<bech32::Bech32>(hrp, &self.public).unwrap_or_default()
    }

    pub fn nsec(&self) -> String {
        let hrp = bech32::Hrp::parse("nsec").expect("fester Prefix");
        bech32::encode::<bech32::Bech32>(hrp, &self.secret).unwrap_or_default()
    }

    pub fn sign(&self, event: &mut Event) -> Result<()> {
        event.pubkey = self.public_hex();
        event.id = event.compute_id()?;

        let secp = Self::secp();
        let secret_key = secp256k1::SecretKey::from_slice(&self.secret)
            .map_err(|e| NostrError::Key(e.to_string()))?;
        let keypair = secp256k1::Keypair::from_secret_key(&secp, &secret_key);
        let digest = digest_array(&event.id)?;
        let signature = secp.sign_schnorr_no_aux_rand(&digest, &keypair);
        event.sig = hex::encode(signature.to_byte_array());
        Ok(())
    }

    fn verify_signature(pubkey_hex: &str, id_hex: &str, sig_hex: &str) -> Result<()> {
        let public = hex::decode(pubkey_hex).map_err(|e| NostrError::Event(e.to_string()))?;
        let signature = hex::decode(sig_hex).map_err(|e| NostrError::Event(e.to_string()))?;

        let secp = Self::secp();
        let xonly = secp256k1::XOnlyPublicKey::from_slice(&public)
            .map_err(|e| NostrError::Event(e.to_string()))?;
        let signature = secp256k1::schnorr::Signature::from_slice(&signature)
            .map_err(|e| NostrError::Event(e.to_string()))?;
        let digest = digest_array(id_hex)?;
        secp.verify_schnorr(&signature, &digest, &xonly)
            .map_err(|e| NostrError::Event(format!("Signatur ungültig: {e}")))
    }
}

fn digest_array(hex_value: &str) -> Result<[u8; 32]> {
    let bytes = hex::decode(hex_value).map_err(|e| NostrError::Event(e.to_string()))?;
    bytes
        .as_slice()
        .try_into()
        .map_err(|_| NostrError::Event("ID muss 32 Byte haben".into()))
}

// ---------------------------------------------------------------- Filter

/// Filter für `REQ`. Tags werden als `#h`, `#e`, `#p` usw. gesetzt.
#[derive(Debug, Clone, Default)]
pub struct Filter {
    inner: serde_json::Map<String, serde_json::Value>,
}

impl Filter {
    pub fn new() -> Self {
        Self::default()
    }

    fn set(&mut self, key: &str, value: serde_json::Value) -> &mut Self {
        self.inner.insert(key.to_string(), value);
        self
    }

    pub fn ids(mut self, values: Vec<String>) -> Self {
        self.set("ids", serde_json::json!(values));
        self
    }

    pub fn authors(mut self, values: Vec<String>) -> Self {
        self.set("authors", serde_json::json!(values));
        self
    }

    pub fn kinds(mut self, values: Vec<u64>) -> Self {
        self.set("kinds", serde_json::json!(values));
        self
    }

    pub fn since(mut self, value: u64) -> Self {
        self.set("since", serde_json::json!(value));
        self
    }

    pub fn until(mut self, value: u64) -> Self {
        self.set("until", serde_json::json!(value));
        self
    }

    pub fn limit(mut self, value: u32) -> Self {
        self.set("limit", serde_json::json!(value));
        self
    }

    /// `tag` ohne Raute, z. B. `"h"` → `"#h"`.
    pub fn tag(mut self, tag: &str, values: Vec<String>) -> Self {
        self.set(&format!("#{tag}"), serde_json::json!(values));
        self
    }

    pub fn to_value(&self) -> serde_json::Value {
        serde_json::Value::Object(self.inner.clone())
    }
}

// ---------------------------------------------------------------- Gruppenhelfer

/// Tags für eine Gruppennachricht: Gruppen-ID im `h`-Tag, optional Antwortbezug.
pub fn group_tags(group: &str, reply_to: Option<&str>) -> Vec<Vec<String>> {
    let mut tags = vec![vec!["h".to_string(), group.to_string()]];
    if let Some(parent) = reply_to {
        tags.push(vec!["e".to_string(), parent.to_string()]);
    }
    tags
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slug_ist_klein_und_ascii() {
        assert_eq!(slug_id("Hono Willkommen"), "hono-willkommen");
        assert_eq!(slug_id("Grüße & Kaffee"), "gruesse-kaffee");
        assert_eq!(slug_id("  viele --- Bindestriche  "), "viele-bindestriche");
        assert_eq!(slug_id("Café"), "cafe");
        assert_eq!(slug_id("!!!"), "gruppe", "ohne Buchstaben bleibt ein Ersatzname");
    }

    #[test]
    fn slug_wird_gekuerzt() {
        let long = "a".repeat(80);
        let slug = slug_id(&long);
        assert_eq!(slug.len(), 24);
        assert!(!slug.ends_with('-'));
    }

    #[test]
    fn gruppen_id_hat_lesbaren_slug_und_zufallssuffix() {
        let id = new_group_id("Hono Welcome");
        let (slug, suffix) = id.rsplit_once('-').unwrap();
        assert_eq!(slug, "hono-welcome");
        assert_eq!(suffix.len(), 8);
        assert!(suffix.chars().all(|c| CROCKFORD.contains(&(c as u8))));
        assert!(
            !suffix.contains(['i', 'l', 'o', 'u']),
            "verwechselbare Zeichen sind ausgeschlossen"
        );
    }

    #[test]
    fn zwei_ids_sind_verschieden() {
        let ids: std::collections::HashSet<String> =
            (0..200).map(|_| new_group_id("test")).collect();
        assert_eq!(ids.len(), 200, "200 Ziehungen dürfen sich nicht doppeln");
    }

    #[test]
    fn gruppen_id_besteht_die_validierung() {
        let id = new_group_id("Meine Gruppe");
        assert!(crate::db::validate_group_id(&id).is_ok());
    }

    #[test]
    fn event_id_haengt_am_inhalt() {
        let keys = Keys::generate();
        let mut event = Event::draft(KIND_NOTE, vec![], "hallo");
        event.created_at = 1_700_000_000;
        keys.sign(&mut event).unwrap();

        let before = event.id.clone();
        event.content = "hallo Welt".into();
        let after = event.compute_id().unwrap();
        assert_ne!(before, after);
        assert_eq!(after.len(), 64);
    }

    #[test]
    fn signatur_ist_gueltig_und_bindet_den_inhalt() {
        let keys = Keys::generate();
        let mut event = Event::draft(KIND_NOTE, group_tags("alt.chat.hono", None), "Text");
        event.created_at = 1_700_000_000;
        keys.sign(&mut event).unwrap();

        assert_eq!(event.pubkey, keys.public_hex());
        assert!(event.verify().is_ok());

        // Nachträgliche Änderung muss auffallen.
        event.content = "gefälscht".into();
        assert!(event.verify().is_err());
    }

    #[test]
    fn fremde_signatur_passt_nicht() {
        let alice = Keys::generate();
        let bob = Keys::generate();
        let mut event = Event::draft(KIND_NOTE, vec![], "von alice");
        event.created_at = 1_700_000_000;
        alice.sign(&mut event).unwrap();

        event.pubkey = bob.public_hex();
        assert!(event.verify().is_err());
    }

    #[test]
    fn id_payload_hat_die_nip01_reihenfolge() {
        let mut event = Event::draft(KIND_NOTE, vec![vec!["h".into(), "g".into()]], "x");
        event.pubkey = "ab".repeat(32);
        event.created_at = 42;
        let payload = event.id_payload().unwrap();
        assert_eq!(
            payload,
            format!("[0,\"{}\",42,1,[[\"h\",\"g\"]],\"x\"]", "ab".repeat(32))
        );
    }

    #[test]
    fn schluessel_rundreise_ueber_nsec() {
        let keys = Keys::generate();
        let nsec = keys.nsec();
        assert!(nsec.starts_with("nsec1"));

        let loaded = Keys::from_nsec(&nsec).unwrap();
        assert_eq!(loaded.public_hex(), keys.public_hex());
        assert_eq!(loaded.npub(), keys.npub());
        assert!(keys.npub().starts_with("npub1"));

        let from_npub = Keys::public_from_npub(&keys.npub()).unwrap();
        assert_eq!(from_npub, keys.public_hex());
    }

    #[test]
    fn gruppen_tags_enthalten_h_und_antwortbezug() {
        let tags = group_tags("meine-gruppe", Some("abc"));
        assert_eq!(tags[0], vec!["h".to_string(), "meine-gruppe".to_string()]);
        assert_eq!(tags[1], vec!["e".to_string(), "abc".to_string()]);

        let event = Event::draft(KIND_NOTE, tags, "x");
        assert_eq!(event.first_tag("h").as_deref(), Some("meine-gruppe"));
        assert!(event.is_group_message());
    }

    #[test]
    fn filter_serialisiert_tags_als_raute() {
        let filter = Filter::new()
            .kinds(vec![KIND_NOTE])
            .tag("h", vec!["g1".into()])
            .limit(50);
        let value = filter.to_value();
        assert_eq!(value["kinds"], serde_json::json!([1]));
        assert_eq!(value["#h"], serde_json::json!(["g1"]));
        assert_eq!(value["limit"], serde_json::json!(50));
    }
}

#[cfg(test)]
mod relay_tests {
    use super::*;
    use std::time::Duration;

    #[tokio::test(flavor = "current_thread")]
    async fn senden_und_empfangen_ueber_relay() {
        let relay = super::test_relay::start().await;
        let url = super::test_relay::url(relay.port);

        let keys = Keys::generate();
        let mut event = Event::draft(KIND_NOTE, group_tags("meine-gruppe", None), "hallo von hono");
        keys.sign(&mut event).unwrap();

        // Senden: das Relais bestätigt.
        let outcomes = pool::publish(&[url.clone()], &event).await;
        assert_eq!(outcomes.len(), 1);
        assert!(outcomes[0].ok, "Relais: {}", outcomes[0].message);

        let stored = relay.events.lock().unwrap().clone();
        assert_eq!(stored.len(), 1);
        assert_eq!(stored[0].id, event.id);
        assert!(stored[0].verify().is_ok());

        // Empfangen: Abo liefert das Event zurück.
        let (tx, mut rx) = tokio::sync::mpsc::channel(8);
        let _handles = pool::RelayPool::subscribe(
            vec![url],
            vec![Filter::new().kinds(vec![KIND_NOTE]).tag("h", vec!["meine-gruppe".into()])],
            tx,
        );

        let received = tokio::time::timeout(Duration::from_secs(10), rx.recv())
            .await
            .expect("kein Event empfangen")
            .expect("Kanal geschlossen");

        assert_eq!(received.1.id, event.id);
        assert_eq!(received.1.content, "hallo von hono");
        assert_eq!(received.1.first_tag("h").as_deref(), Some("meine-gruppe"));
        assert!(received.1.verify().is_ok());
    }

    #[tokio::test(flavor = "current_thread")]
    async fn manipuliertes_event_wird_nicht_angenommen() {
        let relay = super::test_relay::start().await;
        let url = super::test_relay::url(relay.port);

        // Ein Event mit falscher Signatur direkt ins Relais legen.
        let mut broken = Event::draft(KIND_NOTE, group_tags("g", None), "untergeschoben");
        broken.pubkey = "00".repeat(32);
        broken.id = broken.compute_id().unwrap();
        relay.events.lock().unwrap().push(broken);

        let (tx, mut rx) = tokio::sync::mpsc::channel(8);
        let _handles = pool::RelayPool::subscribe(vec![url], vec![Filter::new()], tx);

        let outcome = tokio::time::timeout(Duration::from_secs(3), rx.recv()).await;
        assert!(outcome.is_err(), "gefaelschtes Event darf nicht durchkommen");
    }
}

#[cfg(test)]
mod store_tests {
    use super::*;
    use crate::db;

    #[test]
    fn empfangener_beitrag_wird_als_post_gespeichert() {
        let mut conn = rusqlite::Connection::open_in_memory().unwrap();
        db::init(&mut conn).unwrap();
        let channel = db::subscribe_channel_inner(&conn, "meine-gruppe", Some("Meine Gruppe"), None, "nostr")
            .unwrap();

        let keys = Keys::generate();
        let mut event = Event::draft(
            KIND_NOTE,
            group_tags("meine-gruppe", None),
            "**hallo** aus Nostr",
        );
        keys.sign(&mut event).unwrap();

        let post = db::NewPost {
            channel_id: channel.id,
            article_number: None,
            message_id: Some(event.id.clone()),
            subject: String::new(),
            author: keys.npub(),
            author_address: event.pubkey.clone(),
            date: "2026-11-21T09:00:00Z".into(),
            body: event.content.clone(),
            headers: None,
            in_reply_to: None,
            references: None,
            is_own: true,
        };
        assert!(db::store_post(&conn, &post).unwrap());

        let posts = db::list_posts(&conn, channel.id).unwrap();
        assert_eq!(posts.len(), 1);
        assert_eq!(posts[0].body, "**hallo** aus Nostr");
        assert_eq!(posts[0].message_id.as_deref(), Some(event.id.as_str()));
        assert!(posts[0].is_own);
    }

    #[test]
    fn antwort_verweist_auf_das_eltern_event() {
        let parent = "a".repeat(64);
        let tags = group_tags("g", Some(&parent));
        let event = Event::draft(KIND_NOTE, tags, "antwort");
        assert_eq!(event.first_tag("e").as_deref(), Some(parent.as_str()));
        assert_eq!(event.first_tag("h").as_deref(), Some("g"));
    }
}
