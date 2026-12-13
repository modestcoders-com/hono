//! Direktnachrichten nach NIP-04.
//!
//! Text wird mit einem aus ECDH abgeleiteten Schlüssel per AES-256-CBC
//! verschlüsselt; das Ergebnis steht als `ciphertext?iv=iv` (beides Base64) im
//! `content` eines kind-4-Events mit `p`-Tag.
//!
//! Grenzen, die man kennen muss:
//! * NIP-04 ist offiziell abgekündigt; NIP-17 verbirgt zusätzlich, wer mit wem
//!   schreibt. Hier bleibt das sichtbar (Relais sehen Absender und Empfänger).
//! * Der IV ist zufällig, der Schlüssel ist das rohe ECDH-Ergebnis – so
//!   verlangt es NIP-04. Es wird nicht gestreckt (kein HKDF).

use aes::Aes256;
use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use cbc::cipher::{block_padding::Pkcs7, BlockDecryptMut, BlockEncryptMut, KeyIvInit};
use rand::RngCore;
use secp256k1::{Parity, PublicKey, Secp256k1, XOnlyPublicKey};

use super::{Keys, NostrError, Result};

type Encryptor = cbc::Encryptor<Aes256>;
type Decryptor = cbc::Decryptor<Aes256>;

/// Gemeinsames Geheimnis nach NIP-04: die x-Koordinate von `d · P`.
///
/// `SharedSecret::new` ist hier unbrauchbar: es hasht den komprimierten Punkt
/// und damit auch die Parität. NIP-04 nimmt die rohe x-Koordinate, und die ist
/// für P und −P gleich – die Parität der x-only-Keys fällt damit heraus.
fn shared_secret(keys: &Keys, peer_hex: &str) -> Result<[u8; 32]> {
    let peer_bytes =
        hex::decode(peer_hex.trim()).map_err(|e| NostrError::Key(e.to_string()))?;
    let xonly = XOnlyPublicKey::from_slice(&peer_bytes)
        .map_err(|e| NostrError::Key(e.to_string()))?;
    let public = PublicKey::from_x_only_public_key(xonly, Parity::Even);

    let secp = Secp256k1::new();
    let scalar = secp256k1::Scalar::from_be_bytes(keys.secret_bytes())
        .map_err(|e| NostrError::Key(e.to_string()))?;
    let point = public
        .mul_tweak(&secp, &scalar)
        .map_err(|e| NostrError::Key(e.to_string()))?;

    let compressed = point.serialize();
    Ok(compressed[1..33]
        .try_into()
        .map_err(|_| NostrError::Key("ECDH-Punkt zu kurz".into()))?)
}

/// Verschlüsselt `plaintext` für `peer_hex`. Rückgabe ist der `content`-Wert.
pub fn encrypt(keys: &Keys, peer_hex: &str, plaintext: &str) -> Result<String> {
    let key = shared_secret(keys, peer_hex)?;

    let mut iv = [0u8; 16];
    rand::thread_rng().fill_bytes(&mut iv);

    let ciphertext = Encryptor::new(&key.into(), &iv.into())
        .encrypt_padded_vec_mut::<Pkcs7>(plaintext.as_bytes());

    Ok(format!(
        "{}?iv={}",
        BASE64.encode(ciphertext),
        BASE64.encode(iv)
    ))
}

/// Entschlüsselt einen `content`-Wert von `peer_hex`.
pub fn decrypt(keys: &Keys, peer_hex: &str, content: &str) -> Result<String> {
    let (data, iv) = content
        .split_once("?iv=")
        .ok_or_else(|| NostrError::Event("Nachricht ohne IV".into()))?;

    let ciphertext = BASE64
        .decode(data.trim())
        .map_err(|e| NostrError::Event(format!("Ungültiges Base64: {e}")))?;
    let iv = BASE64
        .decode(iv.trim())
        .map_err(|e| NostrError::Event(format!("Ungültiger IV: {e}")))?;
    let iv: [u8; 16] = iv
        .as_slice()
        .try_into()
        .map_err(|_| NostrError::Event("IV muss 16 Byte haben".into()))?;

    let key = shared_secret(keys, peer_hex)?;
    let plaintext = Decryptor::new(&key.into(), &iv.into())
        .decrypt_padded_vec_mut::<Pkcs7>(&ciphertext)
        .map_err(|_| NostrError::Event("Entschlüsselung fehlgeschlagen".into()))?;

    String::from_utf8(plaintext)
        .map_err(|_| NostrError::Event("Nachricht ist kein gültiges UTF-8".into()))
}

/// Prüft, ob ein Text wie ein NIP-04-Inhalt aussieht.
pub fn looks_encrypted(content: &str) -> bool {
    content.contains("?iv=")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hin_und_zurueck() {
        let alice = Keys::generate();
        let bob = Keys::generate();

        let message = "Hallo Bob, das ist eine Direktnachricht. ✓";
        let sealed = encrypt(&alice, &bob.public_hex(), message).unwrap();
        assert!(sealed.contains("?iv="));
        assert!(!sealed.contains("Hallo"));

        let opened = decrypt(&bob, &alice.public_hex(), &sealed).unwrap();
        assert_eq!(opened, message);
    }

    #[test]
    fn falscher_absender_kann_nicht_lesen() {
        let alice = Keys::generate();
        let bob = Keys::generate();
        let eve = Keys::generate();

        let sealed = encrypt(&alice, &bob.public_hex(), "geheim").unwrap();
        assert!(decrypt(&eve, &alice.public_hex(), &sealed).is_err());
    }

    #[test]
    fn kaputter_inhalt_wird_abgelehnt() {
        let alice = Keys::generate();
        let bob = Keys::generate();

        assert!(decrypt(&bob, &alice.public_hex(), "ohne iv").is_err());
        assert!(decrypt(&bob, &alice.public_hex(), "abcd?iv=abcd").is_err());
    }

    #[test]
    fn jeder_aufruf_nutzt_einen_neuen_iv() {
        let alice = Keys::generate();
        let bob = Keys::generate();

        let first = encrypt(&alice, &bob.public_hex(), "gleich").unwrap();
        let second = encrypt(&alice, &bob.public_hex(), "gleich").unwrap();
        assert_ne!(first, second, "gleicher Text muss anders aussehen");
        assert_eq!(decrypt(&bob, &alice.public_hex(), &first).unwrap(), "gleich");
        assert_eq!(decrypt(&bob, &alice.public_hex(), &second).unwrap(), "gleich");
    }
}
