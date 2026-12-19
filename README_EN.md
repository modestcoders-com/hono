###### [DE](./README.md) | [EN](./README_EN.md) | [ES](./README_ES.md) | [FR](./README_FR.md) | [RU](./README_RU.md) | [ZH](./README_ZH.md)

# hono

A chat client for Usenet and Nostr. Built with Tauri 2 (Rust) and Vue 3.

*hono* — Māori for "to connect, to join together".

Two transports, one interface:

| Transport | Groups | Identity |
|---|---|---|
| Usenet (NNTP) | Newsgroups, subscribed via the server directory | Server login, sender = email address |
| Nostr | Custom groups via `h` tag; group metadata as kind 30000 events | Key pair (npub/nsec), relay list |

Only one transport is active at a time; switch in the settings. Data is persisted
locally in SQLite. Messages are not stored on a third-party server.

## What hono does

Five areas in the left bar:

| Area | Content |
|---|---|
| **Home** | own page: profile header (edited right there), composer, own posts with comments |
| **Contacts** | people who have written in your groups or direct messages; click opens their page with "Send message" |
| **Messages** | direct messages (NIP-04), one conversation per peer |
| **Groups** | subscribed groups, new groups (public in the directory or private), directory under "Public groups" |
| **Settings** | transport, Nostr identity, relays, notice key, Usenet server, block list, appearance |

- New groups get an ID made of the display name plus eight random characters
  (`hono-welcome-k3m9p2q7`); the ID can also be set manually.
- Public groups are listed in the `hono-groups` directory; app notices live in the
  `hono-announce` channel (optionally filtered to one key).
- Reactions (kind 7, one per person and post) and comments on your own page.
- Images: picked in the composer, scaled to 320 px and embedded as JPEG under about
  15 KB (`data:` URL).
- Dependency-free Markdown renderer; interface in de/en/fr/ru/es/zh-Hans.
- Tray: closing and minimising hide hono to the tray, "Quit" is in the tray menu.
- Update check against GitHub releases (top-left menu → "Check for updates").

**Honest limits:** "private" groups are merely unlisted, not secret — anyone who knows
the ID can read along. NIP-04 encrypts the content of direct messages, not the metadata
(who talks to whom). `nsec` and the Usenet password are currently stored in plain text
in SQLite; the OS keyring is still pending.

## Stack

| Component | Technology |
|---|---|
| Shell | Tauri 2, custom window with rounded corners, tray icon |
| Backend | Rust: SQLite (`rusqlite`), NNTP client, Nostr (secp256k1, tokio-tungstenite) |
| Frontend | Vue 3 (Composition API), Vite 6, Photon CSS, custom Markdown renderer |
| Languages | German, English, French, Russian, Spanish, Chinese (Simplified) |
| Persistence | SQLite in `app_data_dir()/database/core.db`, schema v7 with migrations |

## Development

```bash
npm install
npm run tauri dev      # App with Rust backend
npm run dev            # frontend only in the browser (in-memory database)
```

A debug build without `tauri dev` loads `devUrl` and needs the Vite server on port 5173.

### Testing without Usenet access

A local fake server answers the commands hono uses:

```bash
python3 internal-notes/dev/fake-nntp.py 1119
```

In the settings: host `127.0.0.1`, port `1119`, encryption "Unencrypted", any username
and password. Then subscribe to `alt.hono.test` in the server directory.

### Testing Nostr offline

```bash
# in-memory local relay
cd src-tauri
cargo run --example dev_relay -- 7777

# prepare a profile (identity, relays, group) and write a foreign post
cargo run --example seed_nostr -- /path/to/core.db ws://127.0.0.1:7777
```

Point the app profile at that folder via `XDG_DATA_HOME` so the real database stays
untouched:

```bash
XDG_DATA_HOME=/tmp/hono-nostr ./src-tauri/target/debug/hono
```

Read-only check against public relays (publishes nothing):

```bash
cd src-tauri && cargo run --example relay_probe
```

### Tests

```bash
cd src-tauri && cargo test
node internal-notes/dev/check-locales.mjs   # verify translations
```

### Translations

Texts live in `src/renderer/src/i18n/locales/`. The source is `de.json`; if a key is
missing in another language, the German text is shown. So always add new texts to
`de.json` first, then to the other five files.

```bash
node internal-notes/dev/check-locales.mjs
```

Reports missing or extra keys, empty values, lost placeholders (`{count}`, `{channel}` …)
and missing plural forms for each language.

## Build

```bash
npm run tauri build
```

### AppImage (Linux)

`npx tauri build --bundles appimage` fails on some systems because of three environment
traps (missing `mksquashfs`, inherited `APPDIR`/`APPIMAGE` variables, overly strict file
permissions in the AppDir). Therefore:

```bash
internal-notes/dev/build-appimage.sh
```

Result: `src-tauri/target/release/bundle/appimage/hono_<version>_amd64.AppImage`.
The script fetches missing tools to `~/opt/` without root. GTK and WebKitGTK are
deliberately **not** bundled: the UI process always starts the WebKit helper processes
from the system, so UI and helpers have to come from the same system package — hence the
AppImage needs GTK 3 and WebKitGTK 4.1 on the target system.

### deb and rpm

```bash
npx tauri build --bundles deb,rpm
```

Output in `src-tauri/target/release/bundle/deb/` and `.../rpm/`. Needs `dpkg` or
`rpmbuild` on the build machine.

### Releases (GitHub Actions)

A tag `v*` (e.g. `v0.4.0`) triggers `.github/workflows/release.yml`: GitHub builds
Windows, macOS and Linux packages and creates a draft release (AppImage, deb, rpm, NSIS,
MSI, DMG). Publish it after checking — from then on the update checker in hono reports
new versions.

## Structure

```
src/renderer/          Vue frontend (Vite root)
src-tauri/             Rust backend, Tauri config, DB commands
internal-notes/        Working notes, inventory, Usenet reference
```

## License

MIT, see [LICENSE](LICENSE).
