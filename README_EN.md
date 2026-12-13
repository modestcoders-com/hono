###### [DE](./README.md) | [EN](./README_EN.md) | [ES](./README_ES.md) | [FR](./README_FR.md) | [RU](./README_RU.md) | [ZH](./README_ZH.md)

# hono

A chat client for Usenet and Nostr. Built with Tauri 2 (Rust) and Vue 3.

*hono* — Māori for "to connect, to join together."

Two transports, one interface:

| Transport | Groups | Identity |
|---|---|---|
| Usenet (NNTP) | Newsgroups, subscribed via server directory | Server login, sender defined as an email address |
| Nostr | Custom groups via `h` tag; group metadata stored as kind 30000 events | Key pair (npub/nsec), relay list |

Local persistence via SQLite. Messages are not stored on a third-party server.

## Stack

| Component | Technology |
|---|---|
| Shell | Tauri 2; custom window with rounded corners, system tray icon |
| Backend | Rust: SQLite (`rusqlite`), NNTP client, Nostr (secp256k1, tokio-tungstenite) |
| Frontend | Vue 3 (Composition API), Vite 6, Photon CSS, custom Markdown renderer |
| Languages ​​| German, English, French, Russian, Spanish, Chinese (Simplified) |
| Persistence | SQLite located at `app_data_dir()/database/core.db`, ​​schema v4 with migration support | ## Development

```bash
npm install
npm run tauri dev      # App with Rust backend
npm run dev            # Frontend only, in the browser (database in-memory)
```

A debug build (without `tauri dev`) loads `devUrl` and requires the Vite server to be running on port 5173.

### Testing without Usenet access

A local "fake" server can respond to the commands used by Hono:

```bash
python3 internal-notes/dev/fake-nntp.py 1119
```

In the settings, configure the server as follows: host `127.0.0.1`, port `1119`, encryption set to "Unencrypted," and any values ​​for username and password. Afterward, subscribe to the `alt.hono.test` newsgroup. ### Testing Nostr offline

```bash
# Local relay in-memory
cd src-tauri
cargo run --example dev_relay -- 7777

# Prepare a profile (identity, relays, group) and create a post
cargo run --example seed_nostr -- /path/to/core.db ws://127.0.0.1:7777
```

Configure the app to point to a specific folder via `XDG_DATA_HOME` so that the
actual database remains untouched:

```bash
XDG_DATA_HOME=/tmp/hono-nostr ./src-tauri/target/debug/hono
```

Check public relays in read-only mode (does not publish anything):

```bash
cd src-tauri && cargo run --example relay_probe
```

### Tests

```bash
cd src-tauri && cargo test
node internal-notes/dev/check-locales.mjs   # Verify translations
```

### Translations

Text strings are located in `src/renderer/src/i18n/locales/`. The source file is `de.json`;
if a key is missing in another language, the German text is displayed. Therefore,
always add new text to `de.json` first, then to the other five files.

```bash
node internal-notes/dev/check-locales.mjs
```

This script reports missing or extra keys, empty values, missing placeholders
(`{count}`, `{channel}`, etc.), and missing plural forms for each language. ## Build

```bash
npm run tauri build
```

## Structure

```
src/renderer/          Vue frontend (Vite root)
src-tauri/             Rust backend, Tauri config, DB commands
internal-notes/        Working notes, inventory, Usenet reference
```

## License

MIT, see [LICENSE](LICENSE).