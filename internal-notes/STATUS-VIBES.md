# STATUS — HONO

## ▶ Wiedereinstieg (Stand 2026-12-19 nachts, zuletzt: READMEs, Release-Workflow)

**Vor dem Öffentlich-Schalten erledigt:**
- Alle sechs READMEs neu geschrieben auf den aktuellen Stand (Schema v7, fünf Bereiche,
  Kommentare, Bilder, Update-Checker, ehrliche Grenzen, Build-Abschnitt). `README_ES.md`
  war zuvor versehentlich eine Kopie der französischen Fassung.
- `.github/workflows/release.yml`: Tag `v*` → baut auf ubuntu-22.04, windows-latest,
  macos-latest (x86_64 + aarch64), läuft `cargo test` und legt per tauri-action ein
  **Entwurf**-Release an. Veröffentlichen bleibt Handarbeit.
- `npx tauri build --bundles deb,rpm` lokal geprüft: baut
  `bundle/deb/hono_0.4.0_amd64.deb` und `bundle/rpm/hono-0.4.0-1.x86_64.rpm`.

**Als Nächstes (Nutzer):** Repo public, Tag `v0.4.0` pushen (löst Workflow aus), Entwurf
prüfen und veröffentlichen; danach testet der Nutzer auf allen Rechnern (Bilder, DMs,
Kommentare) und Wén aktualisiert die Website.

## 2026-12-19 spät — Update-Checker, Bildkomprimierung (committet)

**Neu:**
- **Update-Checker:** Hamburger-Menü → „Nach Updates suchen“. Rust-Modul `update.rs` holt
  `api.github.com/repos/modestcoders-com/hono/releases/latest` per HTTPS (tokio-rustls, kein
  neues Crate), vergleicht die Version mit `0.4.0` und zeigt ein kleines Modal mit Version,
  Release-Notizen und Link. Repository ist auf GitHub noch privat → 404 wird als freundliche
  Meldung „Kein öffentliches Release gefunden“ angezeigt (live getestet).
- **Bilder:** `lib/image.js` verkleinert per Canvas auf max. 320 px Kante, JPEG-Qualität
  sinkt bis ≤ 15 KB (getestet: 900×600 → 320×213, 2,1 KB). Composer in Gruppen/DM
  (`PostInput.vue`) und Home (`HomePage.vue`) haben einen Bild-Knopf, der `![Bild](data:…)`
  an der Cursorposition einfügt. `markdown.js` rendert `![alt](…)` für data:image und https;
  `.md-image` max. 360 px hoch. Popup/Layout bei Klick auf Bild ist bewusst noch offen.

**Offen (19.12.):**
1. Bild-Upload auf echter DB per Klick prüfen (Test im Browser: Komprimierung, Markdown-Ausgabe
   und Knöpfe gesehen; Einfügen/Senden in echter App nicht per Klick).
2. Reaktions-UI, Kommentare, Profil-Bearbeitung, NUC-Test mit aktuellem AppImage.
3. Private Gruppen = nur ungelistet, nicht geheim. TOFU für Gruppen-IDs offen.
4. Roadmap: Hashtags, URL-Vorschau, NIP-17, Keyring, NIP-02, MSIX, Android.
5. `Tabs.vue`/`Headers.vue`/`Quickmenu.vue` sind toter Code.
6. Update-Checker zeigt erst etwas, wenn auf GitHub ein Release veröffentlicht ist.

## 2026-12-19 — Home = eigene Seite, 5 Tabs, Kommentare (committet)

**Umgesetzt:** Home ist jetzt die eigene Seite (Profilkopf mit Bearbeiten direkt dort inkl.
Avatar, Composer, eigene Beiträge mit Kommentaren; News nur noch als Streifen). `Profil` ist
aus den Einstellungen raus (`ProfileSettings.vue` gelöscht). Links fünf Tabs: Home, Kontakte
(Buddy-Pages: Karte öffnet Personenseite mit „Nachricht schreiben“), Nachrichten (PM-Threads
getrennt), Gruppen, Einstellungen. Home blendet die zweite Spalte aus.

**Kommentare auf der eigenen Seite:** `nostr_comment` (kind 1 mit `e` auf Elternbeitrag, `p`
auf Autor + mich), `store_nostr_event` ordnet kind-1 ohne `h` per `e`-Elternbeitrag der
persönlichen Seite zu (auch Antworten auf Kommentare). Abo `comment_filter` (#p = ich, kind 1).
Kommentar-Antworten hängen am Wurzelbeitrag; UI zeigt sie eingerückt.

Offen dazu:
- Kommentare/Profil-Bearbeitung auf echter DB per Klick prüfen (Browser-Test nur im
  Memory-Modus: Edit → Save → Header zeigt Namen; 5 Tabs, leere Zustände gesehen).
- Profilname unbekannter Kommentatoren erst nach `nostr_fetch_profiles` (Gruppen-Chat
  besuchen), nicht automatisch beim Kommentar-Eingang.

## 2026-12-19 — Verzeichnis-Speicherung, Ansichten, Reaktionen, eigener Kontakt

**DM blieb in der Gruppenansicht stehen:** `openView('groups')` setzte nur `session.view`;
`activeChannelId` zeigte weiter auf den DM-Kanal, bis man eine Gruppe anklickte. Jetzt wählt
`openView('groups')` beim Verlassen einer DM den ersten Gruppenkanal (oder `null`) und lädt die
Beiträge. `init` und `refreshChannels` wählen nur noch Kanäle mit `scope='group'` (nicht
persönliche Seite/DM).

**Verzeichnis-JSON in den News:** `news_since` schließt `hono-groups` aus. Test
`verzeichnis_eintraege_stehen_nicht_in_den_news`.

**Lokal keine öffentlichen Gruppen, auf dem anderen Rechner schon:** `hono-groups` war lokal
abbestellt (0). `store_nostr_event` schaute über `list_channels_inner` (nur abonnierte) →
Verzeichnis-Events wurden verworfen. Jetzt `channel_id_by_name` (auch abbestellt). Geprüft mit
DB-Kopie, `hono-groups.subscribed=0`: Nach 20 s Start lagen beide Einträge lokal vor.

**„Antworten" in DMs:** In einer DM gibt es nur ein Gespräch; der Knopf setzte nur einen
verwirrenden „Antwort an …"-Banner (Routing blieb der DM-Kanal). Knopf nur noch bei
`scope !== 'dm'`; `setReplyTo` ignoriert DMs, `post()` löscht `replyTo` vor `postDm`.

**Reaktionen:** Trigger ist ein „…"-Knopf unten rechts in der Beitragsleiste; Picker und
Reaktionschips rechtsbündig. `toggle_reaction` und `add_reaction` halten eine Reaktion pro
Person/Beitrag (anderes Emoji ersetzt, gleiches entfernt). `nostr_react` veröffentlicht nur
noch das Setzen, nicht das Entfernen (sonst zählte das Entfernen auf fremden Geräten als neue
Reaktion). `nostr_fetch_reactions` sortiert fremde Ereignisse nach `created_at`, damit die
neueste Reaktion gewinnt.

**Eigener Kontakt / `UNIQUE constraint failed: channels.name`:** Eigene Karte aus der
Kontaktliste ausgeblendet (`people = contacts ohne is_self`). `nostr_open_dm` und
`nostr_send_dm` lehnen den eigenen Pubkey mit klarer Meldung ab (der eigene Name ist bereits
die persönliche Seite → UNIQUE-Konflikt).

**Zeit bis zur Zustellung (Antwort an Nutzer):** Bei offenen Verbindungen normalerweise
unter 1–2 s nach Annahme durch ein Relais; bei getrennter Verbindung bis zu ~30 s
(Reconnect-Backoff); nie, wenn Schreib-Relais und Lesen-Relais des Gegenübers sich nicht
überlappen. Senden wartet sequenziell auf OK aller Schreib-Relais (timeout 12 s).

Geprüft: 72 Rust-Tests, Frontend-Build, AppImage-Neubau (58 MB), DB-Kopie-Test für
Verzeichnis. UI (Ansichten, Reaktionen, Kontaktliste) nicht per Klick geprüft.

## 2026-12-19 — Leeres AppImage-Fenster nach WebKit-Update

**Symptom:** AppImage öffnet leeren Fensterrahmen (transparent, kein Inhalt) auf beiden
Rechnern; `tauri dev` funktioniert.

**Ursache:** linuxdeploy bundelte `libwebkit2gtk-4.1` (2.54.4) und `libjavascriptcoregtk`
(2.54.4), aber **nicht** die WebKit-Hilfsprozesse. Der UI-Prozess startet
`/usr/lib/webkit2gtk-4.1/WebKitWebProcess` und `WebKitNetworkProcess` über einen
eingebauten absoluten Pfad – die kommen also vom System. Am 15.12. wurde `webkit2gtk-4.1`
im System auf 2.54.5 aktualisiert: UI 2.54.4 ↔ Helfer 2.54.5 → „Received invalid message"
(`NetworkProcess_HasLocalStorageOrCookies`), Helfer starben nach ~1,5 s, Fenster blieb leer.
Nachgewiesen per `/proc/<pid>/maps` (gebündelte Lib) und Prozessbeobachtung (System-Helfer,
die nach ~2 s verschwinden).

**Fix:** `build-appimage.sh` schließt beide WebKit-Bibliotheken vom Bundling aus
(`--exclude-library`). UI-Prozess und Helfer kommen so aus demselben Systempaket.
AppImage schrumpft von 102 MB auf 58 MB. Hinweis: damit braucht das AppImage WebKitGTK auf
dem Zielsystem (was es ohnehin brauchte – die Helfer waren immer vom System).

Geprüft: neues AppImage gestartet, UI-Prozess mappt `/usr/lib/libwebkit2gtk-4.1.so.0.24.8`,
die Helfer bleiben am Leben, keine „invalid message"-Zeilen mehr im Log.

## 2026-12-19 — Kontaktkarten: Avatar, Alias groß, Kurz-ID; DM-Partner als Kontakt

- `known_people` (Rust): Selbstkarte nimmt Alias/Avatar aus `profile` (vorher leer → nur
  Platzhalter). Außerdem zählen Posts aus Direktnachrichten mit (`ch.scope IN ('group','dm')`),
  damit das DM-Gegenüber als Kontaktkarte mit Profil erscheint. Tests:
  `selbstkarte_nutzt_das_eigene_profil`, `dm_gegenueber_erscheint_als_kontakt`.
- `Contacts.vue`: Avatar (40 px), Alias groß mit kleinem „ich"-Badge, darunter die Kurz-ID
  (`abcdef1234…wxyz`, voll im `title`), optional die Beschreibung. Kaputte `<ul>`-Verschachtelung
  (Chats-Liste innerhalb der Kontaktliste) aufgeräumt.
- `Chats.vue`: Beitragsavatar für fremde Autoren über `avatarFor()` aus der Kontaktliste
  (vorher nur eigenes Profil, fremde immer Platzhalter).
- `loadProfiles()` lädt danach `loadContacts()` nach, damit Avatare sofort auf den Karten
  stehen. `contacts.noneText` in allen sechs Sprachen um Direktnachrichten ergänzt.
- `hono official`-Eintrag per WebSocket auf den Relais gefunden (`hono-official-0ebyj2bw`,
  nos.lol/damus.io/bitcoiner.social) – Veröffentlichen funktioniert; Gerät B muss im
  Verzeichnis beitreten.

Geprüft: 69 Rust-Tests, Frontend-Build, AppImage-Neubau (58 MB) und Start mit DB-Kopie.

## 2026-12-13 abends — Zufalls-Gruppen-IDs (Wiedereinstieg)

Gruppen-IDs werden beim Anlegen automatisch als `slug-xxxxxxxx` erzeugt, die ID steht hinter
„ID selbst festlegen“, Listen zeigen die Kurzform mit Kopierknopf. Alles committet.

**Erster Zwei-Geräte-Befund (Nutzer, 13.12. abends, ungeprüft):** Die auf dem Hauptrechner
angelegte Gruppe tauchte im zweiten Client **nicht** auf, der Nutzer dieses Rechners aber
schon als Kontaktkarte. Vor jeder Codeänderung prüfen, was davon erwartbar ist:

- Kontaktkarte auf Gerät B = Profil (kind 0) von Gerät A kam an. Das ist plausibel, wenn B
  einen Beitrag von A sieht (Autor → `nostr_fetch_profiles`).
- Eine Gruppe erscheint auf B **nicht von allein**. B muss sie über die ID aus dem
  Verzeichnis beitreten („Öffentliche Gruppen" → Hinzufügen) oder die ID direkt eintippen.
  Erst dann nimmt B die ID in den `#h`-Filter auf. War die Gruppe öffentlich eingetragen,
  sollte sie nach „Jetzt abgleichen" im Verzeichnis stehen.
- Mögliche echte Fehler, falls das Verzeichnis den Eintrag nicht zeigt: Schreib-Relais
  (`write_relays`) ≠ Lese-Relais, `public`-Häkchen nicht gesetzt, Publish abgelehnt (OK-Status
  wird nirgends angezeigt), oder B hat den Abgleich noch nicht ausgelöst.

## 2026-12-13 — Gruppen-IDs: Slug plus Zufall

**Entscheidung des Nutzers:** ID nicht verschlüsseln (die ID steht im Klartext in jedem
`h["…"]`-Tag; Verschlüsselung würde die Gruppe für Relais und fremde Clients unauffindbar
machen), sondern randomisieren. Kein `SHA256(Name+Zeit)` — Hash aus öffentlichen Eingaben
ist vorhersagbar, und der Anzeigename ist lokalisiert und änderbar.

**Umgesetzt:**
- `nostr::slug_id()` und `nostr::new_group_id()`: Umlaute ausgeschrieben, ASCII-Kleinbuchstaben,
  max. 24 Zeichen Slug, Suffix aus 8 Zeichen Crockford-Base32 (ohne i/l/o/u) aus
  `rand::thread_rng()` = 40 Bit. Beispiel `hono-welcome-k3m9p2q7`.
- Kommando `nostr_new_group_id` (rein lokal, ohne Netz) und `suggestGroupId()` im Store.
- Anlege-Formular: Anzeigename zuerst, ID als Chip darunter mit „Neu würfeln“, die ID-Eingabe
  erst hinter „ID selbst festlegen“. Wer die ID anfasst, verhindert das automatische Ersetzen
  (`idTouched`). Ohne Anzeigename gilt die eingetippte ID als Anzeigename.
- Anzeige: `shortGroupId()` = `…-k3m9p2q7` in Gruppenliste und Verzeichnis, vollständige ID im
  `title`; im Verzeichnis zusätzlich Kopierknopf (Clipboard-API, Fallback über Hilfsfeld).
- Namensstreit prüft jetzt **gleichen Anzeigenamen bei verschiedener ID** (vorher: gleiche ID,
  verschiedene Schlüssel — das passiert mit Zufalls-IDs praktisch nie). Hinweistext angepasst.

**Warum das reicht und wo die Grenze bleibt:** Zufall schützt gegen Versehen und gegen
Unbekannte, nicht gegen einen gezielten Angreifer, der denselben *Namen* mit eigener ID
anlegt. Das bleibt sichtbar (Herausgeber je Eintrag, Streit-Markierung, Autor je Beitrag).

**Geprüft:** 67 Rust-Tests (neu: 5× Slug/ID, u. a. 200 Ziehungen ohne Doppelung, Crockford-
Zeichen, Längenbegrenzung); `check-locales.mjs` grün; Frontend-Build; Start mit DB-Kopie
unter `XDG_DATA_HOME=/tmp/hono-idtest`.
**Nicht geprüft:** Das Formular per Klick (keine Eingabe-Automatik für Wayland) und eine
wirklich angelegte Gruppe — das würde mit der echten Identität auf die Relais schreiben.

## 2026-12-13 — Verzeichnis erreichbar, Abgleich, doppelte Gruppen-IDs

**Warum „hono welcome“ nirgends auftauchte:** `hono-groups` war abbestellt (`subscribed=0`),
und `list_channels_inner` liefert nur abonnierte Kanäle. Damit fehlte `hono-groups` im
`#h`-Filter der Subscription, die Einträge kamen nie an. Auf den Relais lagen sie (per
WebSocket nachgesehen: nos.lol, snort, bitcoiner.social). Zusätzlich las „Neu laden“ nur die
lokale Datenbank, fragte also nie nach.

**Geändert:**
- `restart_subscription` nimmt `hono-groups` immer in den Filter, unabhängig vom Abo
  (Infrastruktur, kein Chat). `visibleChannels` blendet den Kanal aus der Seitenleiste aus,
  `init`/`refreshChannels` wählen ihn nicht als Startansicht.
- Neues Kommando `nostr_refresh`: Abos erneuern + `hono-groups` einmalig direkt von den
  Relais holen (6 s, limit 500, `sync_directory`). `loadDirectory({refresh:true})` ruft es.
- Tray-Eintrag „Jetzt abgleichen" und Hamburger-Menü (statt `alert("working!")`) mit
  Abgleichen/Einstellungen/Beenden; das Tray sendet `hono:refresh`, die Oberfläche ruft
  `refreshNow()` (Nostr: Abos + Verzeichnis; Usenet: `syncNntp`).
- `ensure_channel_once`: Standardgruppen werden nur angelegt, wenn sie fehlen. Ein
  abbestelltes `hono-announce` kommt nicht mehr bei jedem Start zurück.
- Verzeichnis zeigt die beiden hono-Gruppen als feste Einträge (auch nach dem Abbestellen
  wiederfindbar), dazu den Publisher jedes Eintrags. Behaupten mehrere Schlüssel dieselbe
  ID, steht dort „Namensstreit" – sichtbar statt still überschrieben.
- `joinNostrGroup` fehlte im Import von `Groups.vue` (ReferenceError beim Beitreten).

**Ehrlich dazu:** Gruppen-IDs sind frei wählbar und global nicht eindeutig. Niemand kann
verhindern, dass ein anderer Schlüssel dieselbe ID oder denselben Anzeigenamen benutzt.
Hono kann es nur sichtbar machen: Publisher am Eintrag, Streit-Markierung, Autor an jedem
Beitrag. Nicht geändert, aber wichtig: auch „private" Gruppen sind nur ungelistet; der
Inhalt liegt im Klartext auf den Relais.

**Geprüft:** 62 Rust-Tests; Frontend-Build; mit einer Kopie der echten DB unter
`XDG_DATA_HOME=/tmp/hono-verify` gestartet – der Verzeichniseintrag `hono_welcome_2026`
kam beim Start an und lag danach in der lokalen Datenbank.

## 2026-12-13 — Absturz auf HESTIA: AppIndicator fehlt

Der Panic auf dem zweiten Rechner war `libappindicator-sys`: „Failed to load
ayatana-appindicator3 or appindicator3 dynamic library". Die Bibliothek wird per `dlopen`
geladen, nicht als `DT_NEEDED`; linuxdeploy sammelt nur `DT_NEEDED` ein und ließ sie deshalb
weg. Auf dem Entwicklungsrechner ist sie installiert, weshalb dort nur die
Deprecation-Warnung erschien.

Zwei Gegenmaßnahmen:

- `build-appimage.sh` gibt `--library /usr/lib/libayatana-appindicator3.so.1` an linuxdeploy;
  `libdbusmenu-glib`/`-gtk3` kommen als Abhängigkeiten mit. Fehlt die Bibliothek auf dem
  Bausystem, warnt das Skript statt zu scheitern.
- In `lib.rs` läuft der Tray-Aufbau in `catch_unwind`; `TrayAvailable(bool)` merkt sich das
  Ergebnis. Ohne Tray wird beim Schließen/Minimieren nicht mehr ins Nirgendwo versteckt,
  sondern das Fenster schließt die App — sonst gäbe es keinen Weg zurück.

Geprüft mit `bwrap`, das die System-Bibliotheken unsichtbar macht:
- mit gebündelter Bibliothek: hono startet (Tray da)
- ohne jede Bibliothek: Panic-Meldung erscheint, hono läuft weiter, Hinweis „Kein Tray
  verfügbar", kein Absturz

## 2026-12-13 — AppImage: Hook reproduzierbar, Versionen vereinheitlicht

Der Zusammenbau scheiterte zuletzt nur daran, dass eine laufende hono-Instanz die Zieldatei
offen hielt („Text file busy"). Nach Beenden des Prozesses baut das Skript durch.

Die beim Bauen aus dem GTK-Plugin stammenden Startprobleme stehen jetzt in `write_hook()` in
`internal-notes/dev/build-appimage.sh`:

- `GDK_BACKEND=x11` wird **nur** gesetzt, wenn `DISPLAY` existiert. Ohne XWayland (reines
  Wayland) bricht GTK sonst beim Start mit „cannot open display" ab — das passt zum Absturz
  auf dem zweiten Rechner.
- Auf NVIDIA (`/proc/driver/nvidia/version`) wird `WEBKIT_DISABLE_DMABUF_RENDERER=1`
  gesetzt, weil WebKitGTKs DMABUF-Renderer dort beim Start abstürzt (Arch/CachyOS).
  Wer den Software-Weg nicht will, kann die Variable selbst vorbelegen.

Paketabhängigkeiten: Nach `readelf -d` über alle mitgelieferten Bibliotheken bleibt als
Systembedarf nur der übliche Unterbau (glibc, libstdc++, libX11, EGL/GBM, freetype,
fontconfig, harfbuzz, gmp, expat, zlib). GTK und WebKit sind gebündelt. Ein fehlendes Paket
ist damit als Absturzursache unwahrscheinlich.

Geprüft: Build läuft durch, AppImage startet lokal (Schema v7; die Tray-Warnung von
libayatana-appindicator ist harmlos), Hook liegt korrekt im AppDir.

## ▶ Wiedereinstieg (Stand 2026-11-15)

Pause bis nach dem DeepVibe-Update. Nichts ist committet — alle Änderungen liegen im
Arbeitsverzeichnis (siehe `git status`). Vor dem ersten Commit: Nutzer testet.

Funktionsstand: App startet mit nativem Fenster, verbindet per NNTP (Rust), lädt Artikel
einer Gruppe, zeigt Threads, kann posten. Light/Dark umschaltbar.

Offene Punkte, in dieser Reihenfolge sinnvoll:

1. **Entscheidung: alte PNG-Avatare** (`assets/avatar/*.png`, ~620 KB) — als Presets behalten
   oder löschen? Ich lösche keine Bilder ohne Rückfrage.
2. Test gegen echten Provider (Eternal September / Mixmin brauchen Registrierung).
3. Posten per Klick in der App gegen den Fake-Server (`internal-notes/dev/fake-nntp.py`).
4. `Desktop/vue hono.rar` auf dem Samsung-Laufwerk noch nicht angesehen.
5. Phase 3: Nachladen fehlender Bodies, Hintergrund-Abgleich.
6. Phase 4: Kontakte aus Beiträgen, Suche in Beiträgen.
7. Phase 5: Verschlüsselung + Passwort raus aus dem Klartext in den OS-Keyring.
8. Git-Historie von `src-tauri/target/` befreien, dann erster Commit.

## 2026-11-15 — Bestandsaufnahme (nur gelesen, nichts umgebaut)

### Drei Codebasen liegen parallel

| Pfad | Stand | Wird gebaut? |
|---|---|---|
| `src_usenet/` | altes Electron-Projekt „nuez“, Options-API-Vue, `newsie`-Client, MongoDB, localStorage, Rabbit/RSA | nein, nirgends referenziert |
| `src/renderer/` | Tauri-App, Vue 3 Composition API, SQLite über Rust | ja (`vite root`) |
| `src-tauri/` | Rust: `db_init` / `db_query` / `db_execute`, Tray, Hide-on-Close | ja |

### Befunde

- **Usenet existiert in der neuen App nicht.** Kein NNTP, kein `newsie`, keine Abhängigkeit. Einziger Usenet-Code ist der alte `src_usenet/newsie/index.js`; `newsie`, `mongodb` und `crypto-js` sind nicht installiert → alter Code ist nicht lauffähig.
- **MongoDB ist bereits raus.** Neue Persistenz ist SQLite via `rusqlite` (die „verknüpfte Variante“). Der Chat-Prototyp transportiert aber noch lokal/WebTorrent.
- **WebTorrent ist toter Pfad.** `webtorrent`/`webtorrent-hybrid` werden in `vite.config.mjs` externalisiert; im Tauri-WebView gibt es kein Node. Die dynamischen Imports laufen ins Leere.
- **Fenstersteuerung kaputt.** `App.vue` ruft `showMenu`, `minimizeWindow`, `toggleMaximize`, `closeWindow` auf — keine davon ist definiert. Jeder Klick auf die Custom-Titlebar wirft einen ReferenceError.
- **Vue 3 ist halb migriert.** Photon-CSS + Bootstrap 5 parallel, jQuery/Bootstrap-Bundle und `bcryptjs` ungenutzt, `indexedDB`-Scripts importiert aber nicht verwendet, `Messages.vue` ist Lorem Ipsum, zwei bis drei Kopien der Torrent-Scripts, `src_usenet/views/*` toter Code.
- **Konkreter Bug:** `Groups.vue` → `createChannel()` leert `newName` und ruft danach `selectChannel(newName.value)` mit leerem String auf.
- **Rust-Robustheit:** dynamische Tabellennamen `posts_${channel}` / `replies_${channel}` werden aus Nutzereingaben interpoliert (Korrektheit + Injection-Risiko); `row.get_unwrap(i)` kann panicken; Rückgabe als JSON-String statt typisiert.
- **Repo-Hygiene:** `src-tauri/target/` ist eingecheckt (12.619 Dateien), ebenso `dist/` und `out/`; zwei Lockfiles; `test_write.txt`; README beschreibt noch Electron; `dev-app-update.yml` zeigt auf example.com; keine Lizenz (MIT fehlt komplett).
- **Build-Status:** `vite build` läuft durch (112 Module, ~1 s). Rust-Binary `hono` ist frisch gebaut.

### Zielbild (Vorschlag, noch nicht entschieden)

1. `src_usenet/` als Referenz archivieren, dann entfernen; `src/renderer` + `src-tauri` als einzige Codebasis.
2. NNTP-Client in Rust (Tokio + TLS): CAPABILITIES, AUTHINFO, GROUP, ARTICLE/HEAD/BODY, OVER/XOVER, POST, DATE, NEWNEWS, Connection-Pool, Background-Sync. Kein NNTP im WebView.
3. SQLite-Schema mit Migrationen; Channel-Namen validieren statt als Tabellennamen interpolieren (eine Tabelle `posts` mit `channel_id`).
4. Krypto: altes Rabbit ersetzen (XChaCha20-Poly1305 / age), Schlüssel pro Channel.
5. Vue 3 sauber: Photon oder eigenes Design — nicht beides; Pinia statt `localStorage` + `window`-Events; echte Fenster-Controls.
6. Repo aufräumen: `.gitignore`, `target/` raus, ein Lockfile, README, LICENSE (MIT).

### Offen

- Transport **in Rust** (Empfehlung) oder als JS im WebView?
- Photon-Optik behalten oder neu?
- Usenet-Zugang/Provider für Tests vorhanden?

## 2026-11-15 — Aufräumen (noch nicht committet)

Entfernt:

- `src_usenet/` (war nie in Git, nur auf Platte)
- `out/`, `dist/`, `test_write.txt`, `dev-app-update.yml`, `bun.lock` (behalte `package-lock.json`)
- `.vscode/launch.json` (Electron-Debug-Config, `electron-vite` ist nicht installiert)
- `src/renderer/src/scripts/` komplett: `torrent/` (inkl. Transmission-Weboberflächen-Kopie und
  CommonJS-Duplikat), `indexedDB/`, `encryption/` — alles ohne Aufrufer
- `style/css/photon.min.css` (Dublette, `photon.css` wird importiert)
- `resources/avatar/` (Byte-identisch mit `src/renderer/src/assets/avatar/`), `resources/icon.png` (unreferenziert)
- Build-Artefakte aus dem Index: `src-tauri/target/` (12.6k Dateien), `src-tauri/gen/schemas/`
  Dateien bleiben lokal, sind jetzt in `.gitignore`

Geändert:

- `.gitignore` deckt jetzt `target/`, `out/`, `gen/schemas`, Editor-/OS-Kram
- `package.json`: Lizenz MIT, Beschreibung, `private`; raus: `webtorrent`, `webtorrent-hybrid`,
  `sqlite`, `sqlite3`, `jquery`, `idb`, `bcryptjs`, `vite-plugin-node-polyfills`
- `vite.config.mjs`: leerer `external`-Block (Node-Module) entfernt
- `main.js`: Electron-Mocks (`window.fs/path/process`), IndexedDB-/Encryption-Imports und
  WebTorrent-Dynamic-Imports raus
- `index.html`: Favicon zeigte auf nicht existierendes `/resources/...`, `lang="de"`
- `LICENSE` (MIT, 2023–2026), `README.md` auf Tauri umgeschrieben
- `package-lock.json` per `npm install --package-lock-only --offline` synchronisiert

Geprüft: `vite build` läuft durch (103 Module, vorher 112), keine Referenz auf gelöschte Pfade.

Bewusst **nicht** angefasst:

- `App.vue`-Titlebar (die vier Handler existieren nicht) — nächster Schritt, ist eine Designfrage
- Bootstrap und Photon parallel — wartet auf die Optik-Entscheidung
- `src/renderer/src/[photon]/*.vue` — Beispiel-/Referenzkomponenten für Photon, bleiben bis zur Entscheidung
- Rust: dynamische Tabellennamen `posts_${channel}`, `get_unwrap` — gehört in den NNTP-Umbau

Hinweis: Die alten Provider-Zugangsdaten standen hartkodiert in den `newsie`-Dateien.
Sie waren in **diesem** Repo nie eingecheckt (Verzeichnis war untracked), liegen aber so in
den Syno-/Mega-Backups. Falls die mal geteilt wurden: dort rotieren.


## 2026-11-15 — Usenet-Kern und Oberfläche gebaut (nicht committet)

Ausgangspunkt war die Entscheidung: nur Usenet, kein WebTorrent/Relay, Photon bleibt,
Aufbau (Sidebar + Tabs + Feed + Composer) bleibt.

### Rust

- `db.rs`: Schema v2 (`profile`, `servers`, `channels`, `posts`, `contacts`), Migration über
  `PRAGMA user_version`. Alte `posts_<channel>`-Tabellen und die kollidierende `Settings`-Tabelle
  werden entfernt, das Profil wird aus `User` übernommen.
- `nntp/mod.rs`: eigener NNTP-Client. TLS direkt und STARTTLS über `tokio-rustls` (ring),
  Zertifikate aus dem System-Store mit WebPKI-Fallback. Greeting, CAPABILITIES, AUTHINFO,
  LIST ACTIVE, GROUP, OVER, ARTICLE, POST, Dot-Stuffing in beide Richtungen, Timeouts,
  Zeilenlimit, eigener Fehlertyp.
- `sync.rs`: Abgleich getrennt in `fetch` (nur Server) und `store` (nur DB), damit keine Sperre
  über ein `await` gehalten wird. Grenze beim ersten Abgleich, `last_article` wächst nur.
- `compose.rs`: Artikelaufbau (From, Newsgroups, Subject mit „Re:“-Logik, Message-ID, Datum,
  In-Reply-To, References). Message-ID und Datum werden hereingereicht → testbar.
- `lib.rs`: nur noch Kommandos, State, Tray. `app_quit` ergänzt.

### Tests

18 Tests: Protokoll gegen Fake-Server, Header-Faltung, From-Zerlegung, Message-ID,
Migration aus v1, Dubletten, Passwort-Merge, `last_article`, Abgleich (neu / nichts neu / Grenze),
Artikelaufbau, und Draht-Format beim Posten (Dot-Stuffing).

### Frontend

- `services/api.js` (Invoke + Fehlertext), `stores/session.js` (reaktiver Zustand statt
  `localStorage` + `window`-Events), `db/provider.js` + `db/memory-db.js` (gleiche API).
- Komponenten neu geschrieben, Photon-Klassen beibehalten, Bootstrap entfernt.
- Settings: Usenet-Konto mit Verbindungstest, Profil mit Avatar-Zuschnitt.
- Gruppen: Abos plus Server-Verzeichnis mit Suche (Wildmat) und Abonnieren.
- Chats: Artikel mit Antwort-Einrückung, Statuszeile, leerer Zustand, „Synchronisieren“.
- Composer: Enter sendet, Shift+Enter neue Zeile, Antwort-Kontext.
- Beim Start wird verbunden und die offene Gruppe abgeglichen.

### Verifiziert

- `vite build` grün (43 Module, CSS 34 KB).
- `cargo test`: 18/18.
- App gegen `internal-notes/dev/fake-nntp.py` gestartet: CAPABILITIES → AUTHINFO → GROUP →
  OVER 11-12 → ARTICLE zweimal, beide Beiträge in SQLite, Thread-Anzeige korrekt,
  Dot-Unstuffing sichtbar richtig, Statuszeile „Verbunden“.
- Browser-Lauf (MemoryDB): Einstellungen, Fehlerpfad des Verbindungstests, keine Konsolenfehler.

### Bewusst offen

- Posten aus der laufenden App ist nicht per Klick getestet (Wayland, keine Eingabe-Automatik
  vorhanden). Abgedeckt durch Kommando-freie Tests: Artikelaufbau + Draht-Format + `POST` gegen
  Fake-Server.
- Passwort liegt im Klartext in SQLite; OS-Keyring ist Phase 5.
- Ein echter Provider-Lauf fehlt (kein Zugang vorhanden).

## 2026-11-15 — Fenster, Theme, Platzhalter, Anbieter (nicht committet)

### Frameless entfernt

`tauri.conf.json`: `decorations: true`. Die eigene Titelbar in `App.vue` (inkl. Burger-Menü)
ist gelöscht; Navigation läuft nur noch über das Quickmenü und die Tabs. Das X im nativen
Fensterrahmen beendet die App — vorher versteckte es sie nur, was ohne sichtbaren Hinweis
eine Falle war. Ausblenden bleibt im Tray-Menü.

### Dark Mode

Fund auf dem Samsung-Laufwerk: `/mnt/samsung/Projects/[2025]/_hono ChatClient/vue nuez mongo+newsie`
ist die vollständigste alte Fassung (`nuez 0.1.1`, „The MongoDB version“, mongoose + newsie 1.2.1,
Views Home/Page/Public/Request/Settings). Dort war die App **durchgehend dunkel**, kein Umschalter:

- `#1a1515` (darker), `#1f1e1e` (lighter), `#2a2828` (lightest), Text `antiquewhite`

Diese Palette ist jetzt das dunkle Theme in `style/css/styles.css`, umschaltbar in den
Einstellungen (Hell/Dunkel). Beim ersten Start entscheidet `prefers-color-scheme`; die eigene
Wahl liegt in `localStorage` (`hono.theme`) und wird vor dem ersten Rendern gesetzt.
Photon selbst ist nur hell, deshalb überschreibt der Block „Photon dunkel“ die Flächen
(Toolbar, Panes, Listeneinträge, Buttons, Eingaben, Scrollbars).

Nicht die fertige Version sind: `[2025]/nooze` (Electron-Scaffold, gleicher Stand wie HONO vor
dem Aufräumen, ohne MongoDB/newsie, ohne Dark-CSS) und `[2026]/tauri/nuez` (leeres
Tauri-Template ohne App-Code).

### Platzhalter

Die Ganesha-PNG ist als Standardavatar raus. Neu: `components/Avatar.vue`, ein neutrales
SVG-Silhouettenbild, das über CSS-Variablen zum Theme passt, plus entfernbarer Upload in den
Einstellungen. Fehler dabei gefunden und behoben: im Avatar-CSS stand `var(--avatar-bg)`,
definiert sind `--hono-avatar-bg` — sonst wäre die Silhouette schwarz gewesen.

Die alten PNG-Avatare (`assets/avatar/*.png`, ~620 KB) liegen noch im Repo, werden aber nicht
mehr geladen. Sie können als auswählbare Presets zurückkommen oder gelöscht werden.

### Anbieter-Vorauswahl

Einstellungen → Anbieter: „Eternal September“ (news.eternal-september.org:563 TLS, mit
Registrierungshinweis), „Mixmin“ (news.mixmin.net:563 TLS) und „Eigener Anbieter“. Die Auswahl
füllt Host, Port und Verschlüsselung; gespeicherte Konfigurationen werden beim Öffnen erkannt.
Bewusst keine weiteren Anbieter: chinesische/internationale Gratis-Server kann ich ohne
Prüfung nicht seriös eintragen.

### Geprüft

- `vite build` grün, `cargo test` 18/18.
- App mit nativem Rahmen gestartet, Dark-Theme automatisch (Systemeinstellung dunkel).
- Light-Theme zusätzlich über gesetzten `localStorage`-Schlüssel im echten Fenster geprüft.
- Anbieter-Dropdown im Browser: Auswahl „Eternal September“ füllt
  `news.eternal-september.org` / `563` / TLS korrekt.
- Sende-Knopf war ein dunkles PNG (im Dunkelmodus unsichtbar) → jetzt Photon-Icon `icon-paper-plane`.

## 2026-11-21 — Fenster, Markdown, Vorfall mit der Test-DB

### Fenster

Nutzer hatte selbst `transparent: true`, `decorations: false` und einen Radius gesetzt
(`.app-container` 8px, zusätzlich `body` 10px, plus `1px solid #333`). Der gerade Strich
kam vom Rahmen; zusätzlich kollidierten zwei Radien. Jetzt:

- `body`-Radius entfernt, der tote Block mit `#root` aus `photon.css` entfernt
  (`#root` existiert nicht, die App hängt an `#app`)
- `.app-container`: Radius 10px, `overflow: hidden`, kein Rahmen;
  Kante als `box-shadow: inset 0 0 0 1px` → folgt der Rundung
- eigene Titelbar zurück: Quickmenu + Tabs links, drei Punkte rechts
  (gelb = minimieren, grün = maximieren, rot = beenden)
- `Headers.vue` liefert nach Nutzeränderung direkt `.toolbar-actions` (ohne `.toolbar`-Wrapper).
  Das CSS zielt jetzt auf beide Varianten; vorher standen die Punkte mitten in der Leiste.

### Markdown

- `lib/markdown.js`: eigener Renderer, escape-first, nur eigene Tags → `v-html` unbedenklich.
  Unterstützt Fett, Kursiv, Durchgestrichen, Inline-Code, Codeblöcke, Zitate, Listen,
  Überschriften, Trennlinien, Links (nur http/https/mailto).
- `components/MarkdownText.vue` rendert Beitragstexte.
- Composer: Werkzeugleiste (Fett, Kursiv, Code, Link, Zitat, Liste), ein-/ausblendbar.
- Gesendet wird weiterhin reiner Text mit Markdown-Zeichen; andere Clients sehen die Rohform.

### Vorfall (wichtig)

Beim Anlegen von Testdaten habe ich die **echte** Datenbank benutzt
(`~/.local/share/eu.modestcoder.hono/database/core.db`) und dabei `servers` und `channels`
geleert. Die mixmin-Konfiguration und die Abos sind damit weg; in der Datei finden sich
keine Reste mehr (auch nicht in freien Seiten), Recovery war nicht möglich.
Erhalten geblieben ist das Profil (Alias, Mail, Avatar).

Konsequenz für alle weiteren Tests: eigenes Profil über `XDG_DATA_HOME`
(`XDG_DATA_HOME=/tmp/hono-profile ./src-tauri/target/debug/hono`), nie die echte DB.

### Geprüft

- `vite build` grün.
- Renderer-Tests per Node: Escaping, unsichere Links, Codeblöcke, Blockstruktur.
- Im Browser: Fensterknöpfe rechts (x 953..1024 bei 1024 Breite), Markdown-Darstellung.
- Im echten Fenster (isoliertes Profil): runde Ecken, keine gerade Kante, drei Punkte,
  Markdown mit Codeblock/Zitat/Liste korrekt.

## 2026-11-21 — Nostr-Kern (nicht committet)

Entscheidung des Nutzers nach der Nostr-Abwägung: **eigenes Gruppenformat zuerst,
NIP-29 später.** Usenet bleibt als Transport erhalten, nichts wurde entfernt.

### Aufbau

- `src/nostr/mod.rs`: NIP-01 (Event, ID = SHA-256 über
  `[0,pubkey,created_at,kind,tags,content]`, Schnorr-Signatur), NIP-19 (npub/nsec),
  Filter mit `#h`/`#d`-Tags, Schlüsselverwaltung, Verifikation eingehender Events.
- `src/nostr/pool.rs`: `publish` (parallel, Zeitlimit, wertet `OK`/`NOTICE`/`CLOSED` aus)
  und `subscribe` (Task pro Relais, Wiederverbindung mit Backoff 2→30 s, Ping alle 25 s).
- `src/nostr/test_relay.rs` + `examples/dev_relay.rs`: lokaler Relay.
- `examples/seed_nostr.rs`: legt Identität, Relais und Gruppe an und schreibt einen
  fremden Beitrag – für Ende-zu-Ende-Tests ohne Netz.

### Gruppenformat

- Nachricht: kind 1 mit `["h", "<gruppen-id>"]`, Antwort zusätzlich `["e", "<event-id>"]`.
  Das ist das Format von NIP-29 – ein späterer Wechsel braucht keine Datenänderung.
- Gruppe: kind 30000 (addressable) mit `["d", "<gruppen-id>"]`,
  content `{"name":…, "about":…}`. Das ist das eigene Format.
- Gruppen-IDs: nur `a-z A-Z 0-9 - _ .`, max. 64 Zeichen (`validate_group_id`).
- Profile: kind 0 wird in `contacts` abgelegt, damit Namen statt pubkeys erscheinen.

### Datenbank v4

- `channels.transport` (`nntp`/`nostr`), bestehende Gruppen bleiben `nntp`
- `relays` (URL, lesen/senden getrennt), `nostr_identity` (secret/public im Klartext
  wie das Usenet-Passwort – Keyring steht noch aus)
- `blocked_groups` (Wildmat-Muster) – siehe nächster Punkt

### Blockliste für Gruppen

Anlass: Das Verzeichnis von Mixmin ist ungefiltert, in `alt.*` stehen Gruppen mit
Namen, die man nicht lesen will. Lösung: Muster mit `*`/`?` (Wildmat), Verwaltung in
den Einstellungen, „Ausblenden“ direkt am Suchergebnis. Filter greift beim Anzeigen
der Suchliste; Abos bleiben unberührt.

### Geprüft

- 39 Rust-Tests: Signatur/ID, Fälschungserkennung, npub/nsec-Rundreise, Filter,
  Migration v1→v4, Relais-Normalisierung, Ende-zu-Ende über den lokalen Relay
  (senden + empfangen + manipulierte Events abgelehnt), Speichern als Beitrag.
- Read-only gegen öffentliche Relais (`cargo run --example relay_probe`):
  fremde Events empfangen und ihre Signatur geprüft – bestätigt die ID-Berechnung
  gegen echte Clients. Es wurde nichts veröffentlicht.
- Migration v2→v4 an einer **Kopie der echten DB** getestet: Profil und bestehender
  Channel erhalten, `transport` ergänzt.
- App im isolierten Profil gestartet: Relay-Abo `REQ`, fremder Beitrag kam an,
  Signatur geprüft, in `posts` gespeichert, in der Oberfläche mit NOSTR-Kennzeichnung
  und formatierter Schrift sichtbar. Statuszeile: „Nostr · 1 Relais“.

### Vor dem ersten Start der echten App

Die echte DB steht noch auf v2 (Backup: `core.db.bak-2026-11-21`). Beim Start läuft
v2→v3→v4 automatisch.

### Offen

- Posten per Klick in der Oberfläche (nicht automatisierbar hier; der Weg über
  Kommandos/Tests ist abgedeckt).
- NIP-17 (verschlüsselte DMs), NIP-29 (Relais-Gruppen), Profilanzeige mit Avatar.
- Identität als Schlüsselpaar ersetzt langfristig Alias/Mail; beides läuft parallel.

## 2026-11-21 — Einstellungen aufgeteilt (nicht committet)

`Settings.vue` hatte 573 Zeilen mit sechs unabhängigen Bereichen. Jetzt Shell plus
sechs Komponenten unter `components/subs/content/settings/`:

| Datei | Zeilen | Inhalt |
|---|---|---|
| `main/Settings.vue` | 60 | nur Navigation + Einbindung |
| `settings/AppearanceSettings.vue` | 40 | Theme |
| `settings/ProfileSettings.vue` | 99 | Avatar, Alias, Mail |
| `settings/UsenetSettings.vue` | 200 | Anbieter, Server, Verbindung |
| `settings/GroupFilterSettings.vue` | 67 | ausgeblendete Gruppen |
| `settings/NostrIdentitySettings.vue` | 120 | Schlüssel erzeugen/importieren/anzeigen |
| `settings/RelaySettings.vue` | 94 | Relais-Liste |

Links eine Navigation mit vier Punkten: Darstellung, Profil, **Usenet**, **Nostr**.
Usenet und Nostr sind damit auf Navigationsebene getrennt; die Blockliste hängt im
Usenet-Abschnitt, weil sie dort greift.

Tabs bleiben per `v-show` gemountet, nicht `v-if`: sonst wären angefangene Eingaben
beim Umschalten weg. Geprüft: Wert in „Server“ eingetippt, zu Nostr gewechselt,
zurück – Wert stand noch da. IDs im DOM bleiben eindeutig (je 1).

Verhalten unverändert, nur verschoben: gleiche Funktionen, gleiche Texte, gleiche
Kommandos.

Geprüft: `vite build` grün, alle vier Tabs im Browser durchgeklickt (Überschriften und
Felder je Tab korrekt), helles und dunkles Theme, keine Konsolenfehler.

### Beobachtung am Rand (nicht angefasst)

In `App.vue` des Nutzers fehlt `<Headers />`; dadurch gibt es kein Quickmenu und keine
Tabs mehr, und die Einstellungen sind über die Oberfläche nicht erreichbar. Außerdem
steht dort `s@dblclick="toggleMaximize"` statt `@dblclick` – Doppelklick zum Maximieren
greift deshalb nicht. Beides ist Nutzerstand und wurde bewusst nicht korrigiert.

## 2026-11-21 — Aufbau, Panel, Fehlerbehebungen (nicht committet)

Nutzer hat inzwischen selbst Hand angelegt (eigene Palette in `styles.css`, Menüleiste
links in `Menubar.vue`, Relais von Hand eingetragen, Identität erzeugt). Diese Änderungen
bleiben unangetastet.

### Behoben

- **Fensterknöpfe ohne Wirkung:** Beim Wechsel auf native Fensterdeko hatte ich die
  Fensterrechte aus `capabilities/default.json` entfernt. Jetzt wieder drin:
  `allow-minimize/unminimize/maximize/unmaximize/toggle-maximize/is-maximized/is-minimized/
  is-visible/hide/show/set-focus/close` plus `allow-start-dragging`. Identifiers im
  generierten Schema geprüft.
- **`s@dblclick`** in `App.vue` → `@dblclick`; Doppelklick auf die Titelleiste maximiert
  wieder.
- **Braunstich der aktiven Schaltfläche:** Ursache war Photons `.btn-group .active` (grau)
  gegen die Dunkel-Regel für `.btn-default`. Der Nutzer hat das mit `--hono-btn-active`
  selbst gelöst; meine konkurrierende Akzent-Regel ist wieder entfernt.

### Einstellungen

- Navigation liegt jetzt in derselben Sidebar wie alle anderen Ansichten (260 px),
  Komponenten unverändert getrennt.
- Reihenfolge: **Nostr (Standard, mit Abzeichen)**, Usenet, Profil, Darstellung.
- Relais: Dropdown mit acht öffentlichen Vorschlägen (damus, nos.lol, nostr.band,
  snort.social, primal-Cache, nostr.info, wellorder, bitcoiner.social) plus
  „Eigene Adresse …“.

### Aufbau

- Menü links, danach Sidebar + Inhalt — für alle vier Ansichten gleich:
  - **Home**: Sidebar = Beitrag verfassen + letzte eigene Beiträge; Inhalt = Neues aus
    abonnierten Gruppen seit dem letzten Besuch („Gelesen“ setzt den Zeitstempel).
  - **Gruppen**: Sidebar = Abos und Serververzeichnis; Inhalt = Beiträge + Composer.
  - **Kontakte**: Sidebar = Kontaktliste; Inhalt = Profilseite mit Beiträgen (einmalig
    geholt, nicht gespeichert).
  - **Einstellungen**: Sidebar = Abschnitte; Inhalt = der jeweilige Bereich.
- Composer: eigener abgerundeter Kasten (max. 760 px), Werkzeugleiste innen,
  Senden-Knopf als Feld rechts unten.

### Datenbank v5

- `channels.scope`: `group`, `personal` (genau eine Pinnwand), `directory`
- `posts.created_at` wird für „seit letztem Besuch“ genutzt; Vergleich über
  `datetime(...)`, weil SQLite mit Leerzeichen und das Frontend mit `T` schreibt
- `reactions` (Emoji, Autor, eindeutig je Beitrag) und `app_meta` (`last_visit`)
- Migration v1→v5 an Kopie der echten Daten geprüft; die echte DB des Nutzers steht
  bereits auf v5 (er hat die App gestartet), 50 Beiträge erhalten

### Neu

- Zwei Standardgruppen, die jede Installation anlegt: `hono-announce` (Hinweise) und
  `hono-groups` (Gruppenverzeichnis). Angelegt bei Identitätserzeugung, -import und beim
  Start mit bestehender Identität.
- Gruppen anlegen: Checkbox „Öffentlich ins Gruppenverzeichnis eintragen“. Bei Auswahl
  wird zusätzlich ein Eintrag (JSON mit id/name/about) in `hono-groups` veröffentlicht.
- Steckbrief: „Steckbrief veröffentlichen“ im Profil schickt kind 0 (Name, Mail, Bild).
- Eigene Beiträge: kind 1 ohne `h`-Tag, erscheinen auf Home und im Profil.
- Reaktionen: NIP-25 (kind 7), Auswahl aus sechs Emojis, Zähler, eigene Reaktion
  umschaltbar; nur lokal gezählt (fremde Reaktionen werden noch nicht abonniert).
- Empfohlene Relais werden nur eingetragen, wenn noch keins existiert.

### Geprüft

- `cargo test`: 45 Tests grün (u. a. Pinnwand, News, Zeitvergleich, Reaktionen).
- `vite build` grün (46 Module).
- Browser: Home, Einstellungen (Sidebar 260 px, Nostr zuerst), Kontakte + Profilseite
  ohne Konsolenfehler.
- Tauri, isoliertes Profil: Schema v5, Standardgruppen angelegt, Abo-`REQ` beim Start,
  kein Fehler im Log.
- **Nicht** per Klick geprüft: die drei Fensterknöpfe (keine Eingabe-Automatik für
  Wayland-Fenster hier). Rechte und Aufruf sind korrekt verdrahtet; bitte einmal testen.

### Offen / nächster Schritt

- Gruppenverzeichnis lesen: `hono-groups` ist angelegt und wird gefüllt, aber es gibt
  noch keine eigene Ansicht „Gruppen finden“ mit Liste der Einträge.
- Fremde Reaktionen abonnieren (Filter `#e` auf sichtbare Beiträge).
- Kontaktliste aus NIP-02 (kind 3) statt nur aus eingetroffenen Steckbriefen.
- `Headers.vue`, `Quickmenu.vue`, `Tabs.vue` sind jetzt unbenutzt; nicht gelöscht, weil
  der Nutzer selbst daran arbeitet.

## 2026-11-21 (spät) — Drei Funde des Nutzers behoben

### 1. Klick auf eine Gruppe landete auf Home
`Groups.vue` rief nach `selectChannel()` noch `openView('home')` – ein Rest aus der
Zeit, als „home" der Chat war. Jetzt `openView('groups')`.

### 2. Kontakte waren Fremde
Keine Mockdaten: Der Client hatte bei jedem Start `kind 0` mit `limit 200` von sieben
öffentlichen Relais abonniert und **alle** Profile in `contacts` geschrieben. In der
echten DB standen dadurch 911 fremde Profile.

Jetzt:
- Schema v6 mit `profile_cache` – Profile werden zwischengespeichert, aber nicht angezeigt
- `known_people()` liefert nur Menschen, die in **eigenen Nostr-Gruppen** geschrieben
  haben, plus man selbst; Usenet-Autoren (Mailadressen) bleiben draußen
- Die 911 Altzeilen in `contacts` bleiben liegen, werden aber nicht mehr angezeigt;
  `contacts` dient nur noch `is_blocked`
- Profil-Abo auf `limit 100` gesenkt

### 3. Usenet und Nostr gleichzeitig aktiv
Neu: `app_meta.transport` (`nostr` Standard / `usenet`), Umschalter oben in der
Einstellungs-Sidebar. Beim Wechsel wird der andere Transport **getrennt**, nicht nur
ausgeblendet:
- → Nostr: NNTP-Client schließt, Relais-Abos starten
- → Usenet: Relais-Abos werden abgebrochen, NNTP-Verbindung geschlossen
- Beim Start wird nur der aktive Transport verbunden

Gruppen-Sidebar zeigt nur Abos des aktiven Transports; „Eigene Gruppen" nur bei Nostr,
Server-Verzeichnis nur bei Usenet. Kontaktliste ist Nostr-only (mit Hinweis im
Usenet-Modus).

### Nebenbei

- Profilseite dedupliziert Notizen (dasselbe Event kam von mehreren Relais doppelt)
- Relais-Wiederholungen loggen nicht mehr im Sekundentakt, nur bei Wechsel des Fehlers
- **Eigener Fehler gefunden:** Meine v6-Vorbereitung hatte in `V5_SCHEMA` versehentlich
  die `reactions`-Tabelle durch `profile_cache` ersetzt. Aufgefallen im Test; die echte
  DB war nicht betroffen (beide Tabellen dort korrekt geprüft).

### Geprüft

- 50 Rust-Tests grün, darunter neue für Kontaktfilter (Fremdprofil ohne Beitrag,
  Pinnwand zählt nicht, doppelter Autor, Blockliste)
- Transport im Browser: Umschalten wechselt Seitenleisten-Inhalte korrekt
- Im Tauri-Fenster mit Datenbankkopie: `transport=usenet` → kein einziges `REQ` am
  Test-Relay; `transport=nostr` → Abos starten wieder
- Build grün

### Offen

- `relay.damus.io` und `relay.wellorder.net` antworten hier mit HTTP 503,
  `cache1.primal.net` mit 200 auf den WebSocket-Handshake. Das sind Server- bzw.
  Endpunkt-Probleme, kein Clientfehler; die Liste der Vorschläge sollte darauf geprüft
  werden. Betrifft nur die Vorauswahl, nicht eigene Relais.

## 2026-11-22 — Minions-Runde: Trennung gehärtet, Verzeichnis, fremde Reaktionen

Zwei Prüf-Agenten (nur lesend) haben die Transport-Trennung und alle Netzwerkzugriffe
inventarisiert. Beide haben echte Löcher gefunden; alles Relevante ist eingearbeitet.

### Transport-Trennung (Befunde umgesetzt)

Frontend:
- `activeChannel` filtert jetzt auf `session.transport`. Vorher blieb nach dem
  Umschalten der alte Kanal „aktiv“ und ein Usenet-Beitrag stand in der Nostr-Ansicht.
- `selectChannel` lehnt Kanäle des anderen Transports ab.
- `refreshChannels` wählt nur Kanäle des aktiven Transports, sonst `null`.
- `setTransport` räumt auf: `posts`, `activeChannelId`, `replyTo`, `selectedContact`,
  `personalPosts`, `directory`; aus „Kontakte“ wird bei Usenet auf „Home“ gewechselt.
- Reagieren-Knopf, Emoji-Auswahl, Pinnwand-Composer, Kontaktseite nur bei Nostr.
- Statuszeile richtet sich nach `session.transport`, nicht nach dem Kanal.
- Gruppen-Suche verlangt einen Begriff; vorher zog `LIST ACTIVE` ohne Filter die
  komplette Serverliste (Zehntausende Zeilen), gekappt wurde erst im Frontend.

Rust:
- `require_transport()` in 11 Kommandos (nntp_list_groups, nntp_sync_channel, nntp_post,
  nostr_post, nostr_post_personal, nostr_publish_profile, nostr_react, nostr_create_group,
  nostr_join_group, nostr_fetch_author, nostr_fetch_reactions/:profiles).
- `restart_subscription` baut bei aktivem Usenet keine Relais-Verbindungen auf.
- `db_news`/`news_since` filtern nach Transport.

### Privatsphäre

Das globale Profil-Abo ist **entfernt** (`kinds:[0]` ohne `authors`, limit 100 pro Relais):
es zog beim Start bis zu 300 Fremdprofile und danach jeden neuen kind 0 relayweit.
Ersatz: `nostr_fetch_profiles(pubkeys)` — kurzlebig (4 s), nur für Autoren der sichtbaren
Beiträge, höchstens 80 Schlüssel. Treffen Namen ein, werden sie in bestehende Beiträge
nachgetragen (`apply_profile_name`); selbst gesetzte Namen bleiben unangetastet.

### Neu

- **Gruppenverzeichnis** in der Gruppen-Sidebar (Nostr): liest die Einträge aus
  `hono-groups`, dedupliziert nach Gruppen-ID (zuletzt geschrieben gewinnt), zeigt Name,
  ID und Beschreibung mit „Beitreten“.
- **Fremde Reaktionen**: `nostr_fetch_reactions(post_ids)` holt kind 7 nur für die
  sichtbaren Beiträge (4 s, limit 300), speichert einmalig je (Beitrag, Emoji, Person).
  Anzeige zählt jetzt auch fremde Reaktionen, eigene bleiben umschaltbar.

### Geprüft

- 53 Rust-Tests (neu: News je Transport, Profilname nachtragen ohne Überschreiben,
  fremde Reaktion nur einmal, Kontaktfilter)
- `vite build` grün
- Browser: Verzeichnis rendert Einträge mit Beitreten-Knopf; bei `transport=nostr` und
  `activeChannelId` eines Usenet-Kanals bleibt die Gruppenliste korrekt bei Nostr
- Tauri mit Test-Relay: Empfang, Speicherung und keine Profil-Abos mehr im Log

### Bewusst nicht gemacht

- `Tabs.vue` prüft noch `session.channels` statt `visibleChannels`. Die Datei ist mit
  `Headers.vue`/`Quickmenu.vue` derzeit unbenutzt, weil der Nutzer die Kopfzeile aus
  `Main.vue` entfernt hat. Wird korrigiert, falls die Tabs zurückkommen.
- `subscription`-Wiederaufbau lädt weiterhin alle Gruppen (limit 300) neu. Inkrementell
  (`since`) wäre der nächste Schritt, aber erst sinnvoll, wenn es viele Gruppen gibt.

## 2026-11-22 — Nächster Schritt notiert: i18n (noch nicht begonnen)

Wunsch des Nutzers: Übersetzungen nach dem üblichen Weg. Sprachen:
**Deutsch, Englisch, Französisch, Russisch, Spanisch, Chinesisch (vereinfacht)**.
Übersetzungen durch Minions, danach Kontrolle.

### Umfang (gezählt, nicht geschätzt)

- **14 Vue-Dateien** mit deutschen UI-Texten
- **38 Fehlertexte in Rust**, die über `errorText()` direkt in der Oberfläche landen
  (`lib.rs`, `db.rs`, `nntp/mod.rs`, `compose.rs`) – z. B. „Bitte zuerst eine Identität
  erzeugen", „Kein Relais zum Senden eingerichtet", NNTP-Timeouts
- **4 fest verdrahtete `toLocaleString('de-DE')`**: `Chats.vue`, `HomeFeed.vue`,
  `ContactPage.vue`, `HomeSidebar.vue`

### Entscheidungen, die vor dem Bauen nötig sind

1. **Rust-Fehler**: Als Codes zurückgeben und im Frontend übersetzen (saubere Lösung,
   aber jede Fehlerstelle anfassen) oder erste Ausbaustufe nur mit übersetzter Hülle
   und deutschen Fehlertexten. Empfehlung: Hülle zuerst, Codes danach – sonst ist der
   sichtbare Fortschritt null, während viel Risiko entsteht.
2. **Bibliothek**: eigenes Modul (ca. 60 Zeilen) + `Intl.PluralRules` für die wenigen
   Zähltexte, oder `vue-i18n`. Empfehlung: eigenes Modul, weil keine Abhängigkeit nötig.
3. **Rückfall**: Systemsprache erkennen, Rückfall Deutsch (Quellsprache).
4. **Ablage**: `src/renderer/src/i18n/locales/{de,en,fr,ru,es,zh}.json`, Auswahl in den
   Einstellungen unter „Darstellung“, gespeichert in `localStorage`.

### Fallstricke

- Russisch hat drei Pluralformen (1, 2–4, 5+), Chinesisch keine – Zähltexte wie
  „3 Beiträge" brauchen `Intl.PluralRules`.
- Deutsche Bezeichnungen sind lang, russische länger. Die Sidebar ist 260 px breit,
  die Menüleiste 44 px. Layout muss mit der längsten Sprache geprüft werden.
- Chinesisch braucht einen Font-Fallback; Photon bringt keinen mit.
- Fachbegriffe müssen über alle Sprachen konsistent bleiben: Relais, Gruppe,
  Verzeichnis, Beitrag, Identität, Schlüssel.

### Minions-Einsatz (sicher)

Nicht auf Vue-Dateien ansetzen – parallele Edits an denselben Dateien überschreiben
sich. Stattdessen: ich extrahiere die Texte nach `de.json` und setze `t()` ein; danach
**je Sprache ein Agent, der nur seine eigene JSON-Datei füllt**. Sechs getrennte Dateien,
kein Konflikt.

Mechanisch prüfbar (Skript): vollständige Schlüssel, keine zusätzlichen, keine leeren
Werte, Platzhalter wie `{count}` erhalten, gültiges JSON.
Nicht prüfbar: Ton, Terminologie, russische Pluralformen. Das sehe ich selbst durch.

## 2026-11-22 — Erster Commit und Push

Endlich committet und gepusht, nachdem der Nutzer getestet und die gefundenen Fehler
behoben waren. Ziel: `gitea` (http://192.168.0.40/modest/HONO), Branch `master`.

- `ba56c0ca` Aufräumen: Build-Artefakte und Altstand aus dem Repo entfernen
- `6997ed9b` Usenet in Rust, Nostr als zweiter Transport, Oberfläche neu
- Vorher: 53 Tests grün, `vite build` grün, Arbeitsverzeichnis danach sauber
- Der Stand vor diesem Commit ist `93748754` (falls verglichen werden soll)

**Offen: 2,2 GB `.git`.** Der erste Commit enthält die 12.619
`src-tauri/target/`-Dateien. Sie sind jetzt aus dem Index, stecken aber weiter in
der Historie — lokal und auf dem Remote (`size-pack: 2.14 GiB`). Ein Aufräumen
bedeutet `git filter-repo` (nicht installiert) und einen Force-Push, also ein
Umschreiben der Historie auf dem Server. Das braucht die Zustimmung des Nutzers.
Bis dahin: Klonen dauert, und der Server-Platz bleibt belegt.

## 2026-11-22 — i18n: sechs Sprachen

Sprachschicht ohne Bibliothek, `src/renderer/src/i18n/`:
- `index.js`: `t(key, params)`, `tn(key, count)`, `formatDate`/`formatShort`, Sprachwahl,
  Rückfall auf Deutsch, Platzhalter `{count}`/`{channel}`/…, `Intl.PluralRules`,
  gespeichert in `localStorage` (`hono.locale`), Systemsprache als Startwert
- `locales/{de,en,fr,ru,es,zh}.json`, je 237 Schlüssel
- Sprachwahl unter Einstellungen → Darstellung, wirkt sofort

Umgestellt: 15 Komponenten plus `stores/session.js` (Status- und Fehlermeldungen).
Datumsformate laufen über `formatDate` statt fest verdrahtetem `de-DE`.
Bundle wächst dadurch von 140 auf 204 KB (gzip 48 → 66 KB).

Pluralformen: Deutsch/Englisch/Spanisch `one`/`other`, Französisch `one`/`many`/`other`,
Russisch `one`/`few`/`many`/`other`, Chinesisch nur `other`.

### Ablauf mit den Minions

Die Textextraktion und das Einsetzen der `t()`-Aufrufe habe ich selbst gemacht —
fünf Agenten gleichzeitig auf denselben Vue-Dateien hätten sich überschrieben.
Danach bekam **jeder Agent genau eine JSON-Datei**; kein Konflikt.
Vorgaben pro Agent: gleiche Schlüssel, Platzhalter erhalten, Pluralkategorien der
Zielsprache, Glossar für Fachbegriffe, de.json nicht anfassen.

### Prüfung

`internal-notes/dev/check-locales.mjs` prüft maschinell:
Schlüsselgleichheit (keine fehlenden, keine zusätzlichen), leere Werte,
Platzhaltergleichheit, vorhandene Pluralkategorien, `{count}` in Pluralformen.
Ergebnis: „Alle 5 Übersetzungen vollständig."

Sichtprüfung im Browser: Russisch (längste Sprache), Chinesisch, Französisch, Englisch;
Russische Pluralformen stimmen (1 публикация / 2 публикации / 5 публикаций),
Statuszeile „Nostr · 1 реле". Layout trägt die längeren Wörter, keine Überläufe.
Echtes Fenster: deutsche Oberfläche startet, keine Fehler im Log.

### Nicht geprüft (ehrlich)

- Ton und Terminologie der fünf Sprachen: maschinell nicht prüfbar, ich habe
  Stichproben gesehen (Relais→relé/реле/中继, Steckbrief→profile/профиль/个人资料).
  Ein Muttersprachler sollte vor einem Release drüberschauen.
- Chinesische Schrift braucht einen Font-Fallback; im Test lief es, auf einem System
  ohne CJK-Schrift kann es anders aussehen.
- Rust-Fehlertexte (38 Stellen) sind weiterhin deutsch; sie erscheinen in der
  Statuszeile bei Fehlern. Zweite Stufe: Fehlercodes statt Texte.

## 2026-11-22 — Historie bereinigt, beide Remotes aktuell

Der Push nach GitHub hing an 2,14 GB: der erste Commit trug `src-tauri/target/`
(805 MB `libhono_lib.a`, zwei ~250-MB-Binaries). Gitea hatte den Ballast schon.

Vorgehen (auf Wunsch des Nutzers, Option A):
1. Sicherung: `~/backups/hono-history-20261122-1708.bundle` (2,2 GB, `git bundle verify` ok)
2. Zwei verlinkte Kilo-Arbeitsverzeichnisse entfernt — beide sauber, detached, keine Änderungen;
   ihre HEADs hätten die alten Objekte am Leben gehalten
3. `git filter-branch --index-filter 'git rm -r --cached --ignore-unmatch src-tauri/target out dist' -- --all`
4. `refs/original` gelöscht, Reflog abgelaufen, `git gc --prune=now`

Ergebnis: `.git` **2,2 GB → 2,5 MB**, sechs Commits neu geschrieben
(`2d0c7cc1` … `096fe338`), Arbeitsverzeichnis sauber, 53 Tests und Build grün.
`src-tauri/target/` liegt weiter lokal als Build-Cache und ist ignoriert.

Beide Remotes stehen auf `096fe338`: gitea (force) und GitHub `origin` (neu angelegt,
privat). Die alten hashes existieren nur noch im Bundle.

## 2026-12-13 — Neuer Arbeitsplatz, READMEs committet

**Achtung, Pfade:** Das Projekt liegt jetzt unter **`/home/modest/Projekte/HONO`**
(vorher `/home/me/Projects/HONO`). `/home/me` gehört einem anderen Konto und ist
nicht mehr lesbar. Alle älteren Pfadangaben in diesen Notizen sind entsprechend
veraltet. DeepVibe-Konfiguration liegt unter `/home/modest/.deepvibe/`.

- `src-tauri/target/` wurde mitkopiert und ist brauchbar (53 Tests grün, `vite build` grün).
- Der rustup-Shim funktioniert hier wieder normal (`cargo 1.100.1`, nur `stable`),
  der Umweg über `~/.rustup/toolchains/…/bin/cargo` ist nicht mehr nötig.
- Git-Identität war am neuen Ort nicht gesetzt; repo-lokal auf
  `modest coder <me@modestcoder.eu>` gesetzt (nicht global).
- `git log`: letzter Committ vom 22.11. war `05ef35b`.

Committet: **`8e1d68a` README in sechs Sprachen** (DE als Quelle plus EN/ES/FR/RU/ZH
mit Sprachumschalter), der Stand, der seit dem 22.11. uncommittet lag.

### AppImage-Bau (13.12.2026)

Der übliche Weg `npx tauri build --bundles appimage` scheitert auf diesem System
dreimal, jedes Mal mit einer nichtssagenden Meldung:
- `mksquashfs` fehlt (squashfs-tools); ohne Root lokal nach `~/opt/squashfs` geholt
- `appimagetool` bricht mit „no such file or directory:" ab, wenn es `APPDIR`/`APPIMAGE`
  aus der DeepVibe-AppImage-Umgebung erbt → Variablen entfernen
- AppDir-Dateien sind 770, `appimagetool` verlangt weltweit lesbar → `chmod -R a+rX`

Ergebnis: **`internal-notes/dev/build-appimage.sh`** (getestet, exit 0).
Artefakt: `src-tauri/target/release/bundle/appimage/hono_0.4.0_amd64.AppImage`, 102 MB.

**Systemseitig offen (nur mit Root zu beheben):** `gdk-pixbuf2` hat keine Loader unter
`/usr/lib/gdk-pixbuf-2.0/2.10.0/loaders/` (bekannte 2.44/glycin-Regression; hier zusätzlich
Folge des fehlgeschlagenen CachyOS-Updates). `gdk-pixbuf-query-loaders` listet **null**
Loader. Folgen:
- das `linuxdeploy`-GTK-Plugin scheitert → das Skript baut ohne Plugin, d. h. das AppImage
  ist **nicht** vollständig selbsttragend und braucht GTK 3 + WebKitGTK auf dem Zielsystem
- in GTK-Programmen dieser Maschine können PNG/JPEG-Icons fehlen

Reparaturvorschlag für den Nutzer:
`sudo pacman -S --needed gdk-pixbuf2 libpng librsvg glycin`, danach
`sudo gdk-pixbuf-query-loaders --update-cache` und erneut bauen.

## 2026-12-13 — Tray, öffentliche Gruppen, Direktnachrichten

### Tray
Schließen (`CloseRequested`) und Minimieren (0×0-Resize) legen das Fenster ins Tray,
`api.prevent_close()` verhindert das Beenden. „Beenden" im Tray-Menü ruft `app.exit(0)`.
Die beiden Fensterknöpfe in `App.vue` rufen jetzt `hide()` statt `minimize()`/`close()`.
**Nicht per Klick geprüft** (keine Eingabe-Automatik für Wayland); Logik kompiliert, Verhalten
muss der Nutzer sehen.

### Schema v7
`channels.visibility` (`public`/`private`, Standard `public`). Migration an einer Kopie der
echten Datenbank geprüft: 50 Beiträge erhalten, bestehende Kanäle werden `public`.
`subscribe_channel_full()` trägt Sichtbarkeit; `db_subscribe_channel` und
`nostr_create_group` reichen sie durch. Nur `public` erzeugt einen Verzeichniseintrag.

### Verzeichnis
- Fester Knopf „Öffentliche Gruppen" am Fuß der Gruppen-Sidebar (`.groups-footer`,
  `margin-top: auto`) → Ansicht `directory`
- `DirectoryPage.vue`: Karten mit Name, ID, Beschreibung, „+"/„Abonniert"
- der alte ausklappbare Verzeichnisblock in der Sidebar ist entfernt (Dublette)

### Direktnachrichten (NIP-04)
- `nostr/dm.rs`: ECDH über die rohe x-Koordinate (`PublicKey::mul_tweak`), AES-256-CBC/Pkcs7,
  Format `ciphertext?iv=iv` in Base64. **Nicht** `SharedSecret::new` – das hasht den
  komprimierten Punkt und damit die Parität; NIP-04 nimmt die x-Koordinate.
- Dauerhaftes Abo auf kind 4 mit `#p = eigener Schlüssel`
- `store_nostr_event` entschlüsselt und legt im Kanal `scope='dm'` ab (Name = Gegenüber-Pubkey)
- Kommandos `nostr_open_dm`, `nostr_send_dm`; `post()` in `session.js` leitet bei `scope='dm'` um
- Kontakte: Karten (Avatar, Alias, Beschreibung) oben, darunter „Chats"; Klick öffnet den Chat
- Knopf neben den Userdaten eines fremden Beitrags öffnet den Chat mit dem Autor

Grenzen, dokumentiert im Code: Text ist verschlüsselt, **Metadaten nicht** (wer mit wem).
NIP-04 ist abgekündigt; NIP-17 steht in der Roadmap.

### Hinweis-Schlüssel
`app_meta.announce_pubkey`, Feld unter Einstellungen → Nostr. `npub` wird beim Speichern in
hex umgewandelt; leer = alles anzeigen. `visiblePosts` in `session.js` filtert
`hono-announce` entsprechend.

### Geprüft
- 60 Rust-Tests (neu: 4× NIP-04 inkl. falscher Absender und frischer IV, 3× DM-Kanal)
- Migration v6→v7 im echten Binary mit echter Datenkopie
- Browser: Badges public/private, Verzeichnis-Karten, Kontaktkarten, DM-Ansicht ohne
  Sync-Knopf und ohne Adresszeile
- Übersetzungen: 22 neue Schlüssel × 5 Sprachen, `check-locales.mjs` grün

**Nicht geprüft:** Tray-Verhalten per Klick; Empfang einer echten DM über zwei Geräte
(der NUC-Test mit dem AppImage steht noch aus).
