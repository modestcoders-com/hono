# Referenz — Usenet-Kern aus dem alten Projekt („nuez“, Electron)

Gesichert am 2026-11-15 aus `src_usenet/newsie/index.js`, `src_usenet/assets/scripts/newsie.js`,
`src_usenet/db/index.js`, bevor diese Verzeichnisse entfernt wurden.
Die Originale liegen zusätzlich auf Synology / Mega.nz.

Credentials standen hartkodiert in diesem Repo. Wenn das Repo je gepusht wurde:
Account beim Provider rotieren. Die Werte sind hier absichtlich nicht kopiert.

## Transport

- NNTPS über TLS: `reader.xsusenet.com:443` (`tlsPort: true` in newsie — also TLS direkt auf 443, nicht STARTTLS auf 119/563)
- Client-Bibliothek war `newsie` (npm, CommonJS, Node-only)
- Nach `connect()`: `AUTHINFO USER` / `AUTHINFO PASS`
- Zusätzlich wurde das Peer-Zertifikat gegen einen gepinnten Fingerprint geprüft
  (Fingerprint eines CA-Zertifikats — bricht bei Zertifikatserneuerung; im Neubau besser
  normales Chain-Validieren + optional SPKI-Pinning)
- `socket.setKeepAlive(true)`, `end`-Handler ruft `socket.destroy()`

## Lesen

```
GROUP spb.talk            → response.group.low, response.group.high
ARTICLE n  für n = low..high
```
- Nur Artikel mit `article.headers` wurden übernommen; Body landete in `articles[]`
- Fehler pro Artikel wurden gesammelt, aber im `finally` sofort wieder geleert
  (d. h. Fehler wurden effektiv verschluckt)
- Ein fester Group-Name, keine Übersicht (`LIST`/`OVER`/`XOVER`) — deshalb „kleiner Testkern“

## Schreiben

```
POST
Headers:
  from:         <alias> <nuez>
  newsgroups:   spb.talk        (hartkodiert, obwohl group-Parameter übergeben wurde)
  subject:      <group>
  organization: nuez
  MESSAGE-ID:   <timestamp>@nuez.inc    (kein echter Domain-Bezug)
body: [content]
```
- Der eigentliche `send()`-Aufruf war auskommentiert → Posten hat real nie funktioniert

## Verschlüsselung (Legacy)

- Pro Channel eine Passphrase in `localStorage` unter `_phrase_<channel>`
- Beitragsdaten als JSON, verschlüsselt mit CryptoJS **Rabbit** und dieser Passphrase
- In Kommentaren zusätzlich AES + Rabbit-Kombination (`_cypher01`, `_cypher02`, `_rabbit`)
- Passphrase-Generator im Settings-UI: zufällige Zeichenkette, Länge per Slider (max. 256)
- `bcryptjs` war für Passwort-Hashing vorbereitet, aber nie aufgerufen

Bewertung: Rabbit ist obsolet, Passphrase im `localStorage` ist keine Schlüsselverwaltung.
Im Neubau: XChaCha20-Poly1305 (oder age) mit abgeleitetem Key (Argon2id), Keys im Rust-Prozess.

## Datenmodell (Legacy, MongoDB)

- Eine Collection pro Gruppe, Dokument `{ date, datas, replies[] }`
- `datas` = verschlüsselter JSON-Block mit `date, username, userimage, posttitle, posttext, posturl, pdffile, postfile`
- Antworten als `{ ID, replyset }` in `replies[]`, ebenfalls einzeln verschlüsselt
- Gruppenliste und Gruppenprofile in `_pages`
- Change-Stream-Listener rief bei Insert/Update den kompletten Reload auf (Polling-Ersatz)

Für den Neubau passt das grob auf: `channels`, `posts`, `replies` mit `channel_id`,
plus eine `messages`-Tabelle für den Message-ID→Artikel-Mapping (zum Abgleich mit dem Server).
