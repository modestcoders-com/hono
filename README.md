###### [DE](./README.md) | [EN](./README_EN.md) | [ES](./README_ES.md) | [FR](./README_FR.md) | [RU](./README_RU.md) | [ZH](./README_ZH.md)

# hono

Chat-Client für Usenet und Nostr. Tauri 2 (Rust) + Vue 3.

*hono* — Māori für „verbinden, zusammenfügen".

Zwei Transporte, eine Oberfläche:

| Transport | Gruppen | Identität |
|---|---|---|
| Usenet (NNTP) | Newsgroups, Abo aus dem Server-Verzeichnis | Server-Login, Absender = Mail |
| Nostr | eigene Gruppen über `h`-Tag, Gruppen-Metadaten als kind 30000 | Schlüsselpaar (npub/nsec), Relais-Liste |

Persistenz lokal in SQLite. Nachrichten liegen nicht auf einem fremden Server.

## Stack

| Teil | Technik |
|---|---|
| Shell | Tauri 2, eigenes Fenster mit runden Ecken, Tray-Icon |
| Backend | Rust: SQLite (`rusqlite`), NNTP-Client, Nostr (secp256k1, tokio-tungstenite) |
| Frontend | Vue 3 (Composition API), Vite 6, Photon-CSS, eigener Markdown-Renderer |
| Sprachen | Deutsch, Englisch, Französisch, Russisch, Spanisch, Chinesisch (vereinfacht) |
| Persistenz | SQLite in `app_data_dir()/database/core.db`, Schema v4 mit Migration |

## Entwicklung

```bash
npm install
npm run tauri dev      # App mit Rust-Backend
npm run dev            # nur Frontend im Browser (DB im Arbeitsspeicher)
```

Ein Debug-Build ohne `tauri dev` lädt `devUrl` und braucht den Vite-Server auf Port 5173.

### Ohne Usenet-Zugang testen

Ein lokaler Fake-Server beantwortet die Kommandos, die hono benutzt:

```bash
python3 internal-notes/dev/fake-nntp.py 1119
```

In den Einstellungen: Server `127.0.0.1`, Port `1119`, Verschlüsselung „Unverschlüsselt“,
Benutzer und Passwort beliebig. Danach im Server-Verzeichnis `alt.hono.test` abonnieren.

### Nostr ohne Netz testen

```bash
# lokaler Relay im Speicher
cd src-tauri
cargo run --example dev_relay -- 7777

# Profil vorbereiten (Identität, Relais, Gruppe) und einen fremden Beitrag schreiben
cargo run --example seed_nostr -- /pfad/zu/core.db ws://127.0.0.1:7777
```

In der App das Profil über `XDG_DATA_HOME` auf den Ordner zeigen lassen, damit die
echte Datenbank unangetastet bleibt:

```bash
XDG_DATA_HOME=/tmp/hono-nostr ./src-tauri/target/debug/hono
```

Nur lesend gegen öffentliche Relais prüfen (veröffentlicht nichts):

```bash
cd src-tauri && cargo run --example relay_probe
```

### Tests

```bash
cd src-tauri && cargo test
node internal-notes/dev/check-locales.mjs   # Übersetzungen prüfen
```

### Übersetzungen

Texte liegen in `src/renderer/src/i18n/locales/`. Quelle ist `de.json`; fehlt ein
Schlüssel in einer anderen Sprache, erscheint der deutsche Text. Neue Texte also
immer zuerst in `de.json` ergänzen, dann in die übrigen fünf Dateien.

```bash
node internal-notes/dev/check-locales.mjs
```

Meldet fehlende oder zusätzliche Schlüssel, leere Werte, verlorene Platzhalter
(`{count}`, `{channel}` …) und fehlende Pluralformen der jeweiligen Sprache.

## Build

```bash
npm run tauri build
```

### AppImage (Linux)

`npx tauri build --bundles appimage` scheitert auf manchen Systemen an drei
Umgebungsfallen (fehlendes `mksquashfs`, geerbte `APPDIR`/`APPIMAGE`-Variablen,
zu strenge Dateirechte im AppDir). Deshalb:

```bash
internal-notes/dev/build-appimage.sh
```

Ergebnis: `src-tauri/target/release/bundle/appimage/hono_<version>_amd64.AppImage`.
Das Skript holt fehlende Werkzeuge ohne Root nach `~/opt/` und baut bei fehlendem
GTK-Plugin ohne Bibliotheken weiter — dann muss GTK 3 und WebKitGTK auf dem
Zielsystem vorhanden sein.

## Struktur

```
src/renderer/          Vue-Frontend (Vite-Root)
src-tauri/             Rust-Backend, Tauri-Config, DB-Kommandos
internal-notes/        Arbeitsnotizen, Bestandsaufnahme, Usenet-Referenz
```

## Lizenz

MIT, siehe [LICENSE](LICENSE).
