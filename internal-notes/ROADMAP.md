# ROADMAP — hono

Usenet-Chat-Client. Tauri 2 + Rust + Vue 3, Photon-Optik, MIT.

Legende: `[ ]` offen · `[~]` in Arbeit · `[x]` erledigt · `[!]` blockiert

Stand: 2026-11-15

---

## Phase 0 — Aufräumen

- [x] Altprojekt `src_usenet/` entfernen (Usenet-Fakten in `REFERENZ-USENET.md` gesichert)
- [x] `out/`, `dist/`, `test_write.txt`, `dev-app-update.yml`, `bun.lock` entfernen
- [x] Electron-Debug-Config (`.vscode/launch.json`) entfernen
- [x] `src/renderer/src/scripts/` entfernen (WebTorrent-Reste, IndexedDB, ungenutztes bcrypt)
- [x] Build-Artefakte (`src-tauri/target/`, `gen/schemas`) aus dem Git-Index nehmen
- [x] `.gitignore` erweitern
- [x] Tote npm-Abhängigkeiten entfernen (webtorrent, sqlite3, jquery, idb, bcryptjs …)
- [x] `LICENSE` (MIT) + `README.md` auf Tauri umschreiben
- [x] Alten Git-Ballast entfernt: Historie von `target/` befreit, .git 2,2 GB → 2,5 MB
- [x] Commits und Push (gitea und GitHub `origin`, privat)

## Phase 1 — Fundament

- [x] Rust-Module aufteilen (`lib.rs` → `db.rs`, `nntp/`, `sync.rs`, `compose.rs`)
- [x] DB-Schema v2 mit `PRAGMA user_version` und Migration
- [x] Schema: `profile`, `servers`, `channels`, `posts`, `contacts`
- [x] Dynamische Tabellennamen `posts_<channel>` durch `posts.channel_id` ersetzt
- [x] `row.get_unwrap` entfernt; echte Fehlerbehandlung
- [x] Typisierte Tauri-Kommandos statt roher SQL-Durchreichung ans Frontend
- [x] Frontend-DB-Schicht neu (Tauri + MemoryDB mit identischer API)
- [x] Gemeinsamer Session-Store statt `localStorage` + `window`-Events
- [x] Migration übernimmt das Profil, verwirft nur Entwicklungsreste

## Phase 2 — NNTP-Kern (Rust)

- [x] `tokio` + `tokio-rustls` eingebunden
- [x] Verbindung: implizites TLS (563/443), STARTTLS (119), Klartext (nur Tests)
- [x] Greeting auswerten (200 = Posten erlaubt, 201 = nur lesen)
- [x] `CAPABILITIES` parsen (auch erneut nach STARTTLS)
- [x] `AUTHINFO USER` / `AUTHINFO PASS`
- [x] `LIST ACTIVE [wildmat]` → Newsgroup-Liste
- [x] `GROUP <name>` → Anzahl, low, high
- [x] `OVER` → Übersicht mit From/Autor-Zerlegung
- [x] `ARTICLE <message-id>` → Header (mit Faltung) + Body
- [x] `POST` → Artikel senden, Dot-Stuffing, Message-ID erzeugen
- [x] Timeouts, Zeilenlängen-Limit, eigener Fehlertyp
- [x] Verbindungszustand als Tauri-State
- [x] Kommandos: `connect`, `status`, `disconnect`, `list_groups`, `sync_channel`, `post`

## Phase 3 — Abgleich

- [x] `GROUP` → `OVER` des neuen Bereichs → `ARTICLE` je neuem Artikel
- [x] Artikel in `posts` speichern (Message-ID als Schlüssel, Dubletten ignorieren)
- [x] Thread-Bezug über `References` / `In-Reply-To`
- [x] Letzten Artikelstand pro Channel merken (`last_article`, wächst nur)
- [x] Grenze beim ersten Abgleich (nur die neuesten N)
- [x] Fehlender Body: Kopfzeilen trotzdem speichern
- [ ] Nachladen fehlender Bodies
- [ ] Mehrere Verbindungen (Reader-Pool) für paralleles Laden
- [ ] Hintergrund-Abgleich im Intervall

## Phase 4 — Oberfläche (Photon)

- [x] Frameless entfernt: native Fensterdeko, eigene Titelbar gelöscht
- [x] Schließen beendet die App; Ausblenden über das Tray-Menü
- [x] Quickmenü: Profil / Gruppen / Kontakte / Einstellungen
- [x] Tabs zeigen abonnierte Gruppen, Schließen-bestellt-ab
- [x] Einstellungen: Usenet-Konto (Host, Port, TLS, Benutzer, Passwort), Verbindungstest
- [x] Einstellungen: Profil (Alias, Mail, Avatar)
- [x] Gruppen-Sidebar: abonnierte Gruppen
- [x] Gruppen-Sidebar: Server-Verzeichnis durchsuchen und abonnieren
- [x] Chats: Artikel mit eingerückten Antworten, Autor, Datum, Artikelnummer
- [x] Posten per NNTP, Antworten mit `In-Reply-To`
- [x] Zustände: leer, nicht verbunden, Fehler, Statuszeile
- [x] Bootstrap entfernt; nur noch Photon (CSS von 262 KB auf 34 KB)
- [x] Automatisch verbinden und die offene Gruppe abgleichen
- [x] Navigation links, Sidebar + Inhalt für alle vier Ansichten gleich
- [x] Home mit „Neues seit letztem Besuch“ und eigener Pinnwand
- [x] Kontaktliste und Profilseite
- [x] Composer als eigener Kasten mit Werkzeugleiste
- [x] Reaktionen mit Emojis (NIP-25)
- [x] Steckbrief veröffentlichen (kind 0)
- [x] Zwei Standardgruppen (Hinweise, Gruppenverzeichnis)
- [x] Ansicht „Gruppen finden“ (Einträge aus hono-groups lesen, Beitreten-Knopf)
- [x] Strenge Transport-Trennung: Zustand, Anzeige und Kommandos abgesichert
- [x] Keine fremden Profile mehr abonnieren (nur Autoren der sichtbaren Beiträge)
- [x] Fremde Reaktionen abrufen (kurzlebig, nur sichtbare Beiträge)
- [ ] Kontaktliste über NIP-02 (kind 3)
- [ ] Suche in Gruppen und Beiträgen
- [ ] Tabs wirklich parallel (mehrere Gruppen gleichzeitig offen)

## Phase 4b — Nostr (Kern gebaut)

Entscheidung: eigenes Gruppenformat zuerst, NIP-29 später. Usenet bleibt.

- [x] Entscheidung: Usenet behalten, Nostr ergänzen
- [x] Gruppenmodell: kind 1 mit `h`-Tag, Gruppe als kind 30000 mit `d`-Tag
- [x] Relais-Liste (lesen/senden getrennt) statt einzelnem Server
- [x] Identität als Schlüsselpaar (npub/nsec), Import/Export
- [x] Signaturprüfung eingehender Events
- [x] Event-Empfang schreibt in die Datenbank, Oberfläche aktualisiert sich
- [x] Gruppen anlegen/beitreten, Nachrichten senden
- [x] Gruppen-Blockliste (Wildmat) für unerwünschte Verzeichniseinträge
- [ ] Profil-Avatar aus kind 0 anzeigen
- [ ] Verschlüsselte DMs (NIP-17)
- [ ] NIP-29, wenn ein eigenes Relais steht
- [ ] Schlüssel in den OS-Keyring statt Klartext in SQLite

## Phase 4c — i18n (beschlossen, nicht begonnen)

Sprachen: de (Quelle), en, fr, ru, es, zh-Hans. Umsetzung und Fallstricke stehen in
`STATUS-VIBES.md` (Eintrag 2026-11-22).

- [x] Textextraktion aus 15 Vue-Dateien nach `i18n/locales/de.json` (237 Schlüssel)
- [x] Umschaltbare Sprache in den Einstellungen, Systemsprache als Startwert
- [x] Zähltexte mit `Intl.PluralRules` (Russisch: vier Formen, Chinesisch: eine)
- [x] Datums-/Zeitformat an die Sprache binden
- [x] Fünf Sprachdateien durch Minions füllen, je ein Agent pro Datei
- [x] Prüfskript: `internal-notes/dev/check-locales.mjs`
- [x] Layout mit Russisch und Chinesisch geprüft
- [ ] Muttersprachliche Durchsicht vor einem Release (22 Schlüssel kamen am 13.12. dazu)
- [ ] Rust-Fehlertexte auf Codes umstellen (zweite Stufe)
- [ ] Font-Fallback für Chinesisch auf Systemen ohne CJK-Schrift

## Phase 5 — Verschlüsselung

- [ ] Ersatz für CryptoJS-Rabbit: XChaCha20-Poly1305 oder age
- [ ] Schlüsselableitung Argon2id aus Gruppen-Passphrase
- [ ] Schlüssel bleiben im Rust-Prozess, nie im Frontend
- [ ] Schlüsselbund-Ablage (OS-Keyring) für Passphrasen

## Phase 6 — Härtung

- [x] Fehlerpfade: Auth-Fehler, Timeout, kein Posten erlaubt, fehlende Mail
- [ ] Reconnect mit Backoff
- [ ] Logging (Rust → Datei, ohne Credentials)
- [x] Tests: 18 Rust-Unit-Tests (Protokoll, DB, Migration, Abgleich, Artikelaufbau)
- [x] Ende-zu-Ende gegen lokalen Fake-Server geprüft (`internal-notes/dev/fake-nntp.py`)
- [ ] Echter Lauf gegen einen Provider (braucht Zugang)
- [ ] Paketierung für Linux/Windows/macOS
- [ ] Auto-Update entscheiden (aktuell entfernt)
- [ ] Passwort nicht im Klartext in SQLite (aktuell so, dokumentiert)

---

## Offene Entscheidungen

- Transport: NNTP in Rust (gesetzt)
- Optik: Photon (gesetzt)
- Aufbau: Einzel- und Gruppenchats in der bestehenden Anordnung (gesetzt)
- Provider für echte End-to-End-Tests: offen

## Phase 7 — Öffentliche Gruppen und Privatnachrichten (beschlossen 2026-12-13)

Ziel: Gruppen sind entweder **öffentlich** (im Verzeichnis gelistet, für alle
beitretbar) oder **privat** (nur über Direktnachricht weitergegeben). Dazu
Direktnachrichten zwischen Personen.

- [x] Tray: Schließen und Minimieren legen die App ins Tray, „Beenden" im Tray beendet
- [x] Schema v7: `channels.visibility` (`public`/`private`)
- [x] Beim Anlegen: Checkbox setzt `visibility`; nur `public` erzeugt einen Verzeichniseintrag
- [x] Badge `public`/`private` unter „Abonniert"
- [x] Fester Knopf am unteren Rand der Gruppen-Sidebar → öffnet das Verzeichnis
- [x] Verzeichnis als eigene Hauptansicht: Name, ID, Beschreibung, „+" zum Abonnieren
- [x] Direktnachrichten: NIP-04 (kind 4), Kanal mit `scope = 'dm'` je Gegenüber
- [x] Kontakte als Karten (Avatar, Alias, Kurzbeschreibung), Klick öffnet den Chat
- [x] Knopf neben den Userdaten eines Beitrags → Direktnachricht an diesen Autor
- [x] Hinweis-Schlüssel für `hono-announce` in den Einstellungen (leer = alles zeigen)

**Ehrliche Grenze:** „Privat" heißt bei uns *nicht gelistet*, nicht *geheim*.
Unsere Gruppen nutzen ein `h`-Tag; wer die ID kennt, kann mitlesen und mitschreiben.
Echte Vertraulichkeit braucht verschlüsselten Gruppeninhalt (Phase 5).
Für Direktnachrichten gilt dasselbe eingeschränkt: NIP-04 verschlüsselt den Text,
aber nicht, *wer* mit *wem* schreibt.
