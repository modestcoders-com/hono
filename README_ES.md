###### [DE](./README.md) | [EN](./README_EN.md) | [ES](./README_ES.md) | [FR](./README_FR.md) | [RU](./README_RU.md) | [ZH](./README_ZH.md)

# hono

Client de discussion pour Usenet et Nostr. Tauri 2 (Rust) + Vue 3.

*hono* — signifie « relier, assembler » en maori.

Deux protocoles de transport, une interface unique :

| Transport | Groupes | Identité |
|---|---|---|
| Usenet (NNTP) | Groupes de discussion (newsgroups), abonnement via le répertoire du serveur | Connexion au serveur, expéditeur = adresse e-mail |
| Nostr | Groupes personnalisés via la balise `h`, métadonnées du groupe dans un événement de type 30000 | Paire de clés (npub/nsec), liste de relais |

Persistance locale via SQLite. Les messages ne sont pas stockés sur un serveur tiers.

## Pile technologique

| Composant | Technologie |
|---|---|
| Interface (Shell) | Tauri 2, fenêtre personnalisée aux coins arrondis, icône dans la barre des tâches (tray) |
| Backend | Rust : SQLite (`rusqlite`), client NNTP, Nostr (secp256k1, tokio-tungstenite) |
| Frontend | Vue 3 (Composition API), Vite 6, Photon-CSS, moteur de rendu Markdown personnalisé |
| Langues | Allemand, anglais, français, russe, espagnol, chinois (simplifié) |
| Persistance | SQLite dans `app_data_dir()/database/core.db`, ​​schéma v4 avec migration | ## Développement

```bash
npm install
npm run tauri dev      # Application avec backend Rust
npm run dev            # Frontend uniquement dans le navigateur (base de données en mémoire vive)
```

Une version de débogage (« debug build ») exécutée sans `tauri dev` charge la `devUrl` et nécessite le serveur Vite sur le port 5173.

### Tester sans accès Usenet

Un faux serveur local répond aux commandes utilisées par Hono :

```bash
python3 internal-notes/dev/fake-nntp.py 1119
```

Dans les paramètres, configurez le serveur sur `127.0.0.1`, port `1119`, chiffrement « Non chiffré » ;
le nom d'utilisateur et le mot de passe peuvent être quelconques. Ensuite, abonnez-vous au groupe `alt.hono.test` sur ce serveur. ### Tester Nostr hors ligne

```bash
# Relais local en mémoire
cd src-tauri
cargo run --example dev_relay -- 7777

# Préparer le profil (identité, relais, groupe) et publier un message
cargo run --example seed_nostr -- /chemin/vers/core.db ws://127.0.0.1:7777
```

Dans l'application, configurez le profil pour qu'il pointe vers un dossier via `XDG_DATA_HOME`, afin de préserver la base de données réelle :

```bash
XDG_DATA_HOME=/tmp/hono-nostr ./src-tauri/target/debug/hono
```

Vérifier les relais publics en mode lecture seule (aucune publication n'est effectuée) :

```bash
cd src-tauri && cargo run --example relay_probe
```

### Tests

```bash
cd src-tauri && cargo test
node internal-notes/dev/check-locales.mjs   # Vérifier les traductions
```

### Traductions

Les textes se trouvent dans `src/renderer/src/i18n/locales/`. Le fichier source est `de.json` ; si une clé est manquante dans une autre langue, le texte en allemand s'affiche. Par conséquent, ajoutez toujours les nouveaux textes dans `de.json` en premier, puis dans les cinq autres fichiers.

```bash
node internal-notes/dev/check-locales.mjs
```

Ce script signale les clés manquantes ou superflues, les valeurs vides, les espaces réservés (*placeholders*) manquants (`{count}`, `{channel}`…) ainsi que les formes plurielles manquantes pour chaque langue. ## Construction

```bash
npm run tauri build
```

## Structure

```
src/renderer/          Frontend Vue (racine Vite)
src-tauri/             Backend Rust, configuration Tauri, commandes de base de données
internal-notes/        Notes de travail, état des lieux, référence Usenet
```

## Licence

MIT, voir [LICENSE](LICENSE).