###### [DE](./README.md) | [EN](./README_EN.md) | [ES](./README_ES.md) | [FR](./README_FR.md) | [RU](./README_RU.md) | [ZH](./README_ZH.md)

# hono

Client de discussion pour Usenet et Nostr. Tauri 2 (Rust) + Vue 3.

*hono* — signifie « relier, assembler » en maori.

Deux transports, une interface unique :

| Transport | Groupes | Identité |
|---|---|---|
| Usenet (NNTP) | Groupes de discussion (newsgroups), abonnement via le répertoire du serveur | Connexion au serveur, expéditeur = adresse e-mail |
| Nostr | Groupes personnalisés via la balise `h`, métadonnées du groupe en événement kind 30000 | Paire de clés (npub/nsec), liste de relais |

Un seul transport est actif à la fois ; on change dans les paramètres. Les données sont
stockées localement dans SQLite. Les messages ne résident pas sur un serveur tiers.

## Ce que fait hono

Cinq espaces dans la barre de gauche :

| Espace | Contenu |
|---|---|
| **Accueil** | page personnelle : en-tête de profil (modifiable sur place), éditeur, propres publications avec commentaires |
| **Contacts** | personnes ayant écrit dans vos groupes ou en message privé ; un clic ouvre leur page avec « Envoyer un message » |
| **Messages** | messages privés (NIP-04), une conversation par interlocuteur |
| **Groupes** | groupes abonnés, nouveaux groupes (publics dans le répertoire ou privés), répertoire sous « Groupes publics » |
| **Paramètres** | transport, identité Nostr, relais, clé d'annonce, serveur Usenet, liste de blocage, apparence |

- Les nouveaux groupes reçoivent un identifiant composé du nom affiché et de huit
  caractères aléatoires (`hono-welcome-k3m9p2q7`) ; l'identifiant peut aussi être saisi
  manuellement.
- Les groupes publics figurent dans le répertoire `hono-groups` ; les annonces de
  l'application dans le canal `hono-announce` (filtrable sur une clé).
- Réactions (kind 7, une par personne et par message) et commentaires sur la page
  personnelle.
- Images : choisies dans l'éditeur, réduites à 320 px et intégrées en JPEG sous environ
  15 Ko (URL `data:`).
- Moteur de rendu Markdown sans dépendance ; interface en de/en/fr/ru/es/zh-Hans.
- Barre système : fermer et réduire met hono dans le tray, « Quitter » est dans le menu.
- Vérification des mises à jour via les releases GitHub (menu en haut à gauche → « Rechercher des mises à jour »).

**Limites honnêtes :** les groupes « privés » sont seulement non répertoriés, pas secrets
— quiconque connaît l'identifiant peut lire. NIP-04 chiffre le contenu des messages
privés, pas les métadonnées (qui parle à qui). `nsec` et le mot de passe Usenet sont
actuellement en clair dans SQLite ; le trousseau du système reste à faire.

## Pile technologique

| Composant | Technologie |
|---|---|
| Interface (Shell) | Tauri 2, fenêtre personnalisée aux coins arrondis, icône dans le tray |
| Backend | Rust : SQLite (`rusqlite`), client NNTP, Nostr (secp256k1, tokio-tungstenite) |
| Frontend | Vue 3 (Composition API), Vite 6, Photon CSS, moteur Markdown maison |
| Langues | Allemand, anglais, français, russe, espagnol, chinois (simplifié) |
| Persistance | SQLite dans `app_data_dir()/database/core.db`, schéma v7 avec migration |

## Développement

```bash
npm install
npm run tauri dev      # application avec backend Rust
npm run dev            # frontend seul dans le navigateur (base en mémoire)
```

Une version de débogage sans `tauri dev` charge `devUrl` et nécessite le serveur Vite
sur le port 5173.

### Tester sans accès Usenet

Un faux serveur local répond aux commandes utilisées par hono :

```bash
python3 internal-notes/dev/fake-nntp.py 1119
```

Dans les paramètres : hôte `127.0.0.1`, port `1119`, chiffrement « Non chiffré », nom
d'utilisateur et mot de passe quelconques. Ensuite, s'abonner à `alt.hono.test` dans le
répertoire du serveur.

### Tester Nostr hors ligne

```bash
# relais local en mémoire
cd src-tauri
cargo run --example dev_relay -- 7777

# préparer un profil (identité, relais, groupe) et écrire un message étranger
cargo run --example seed_nostr -- /chemin/vers/core.db ws://127.0.0.1:7777
```

Faire pointer le profil de l'application vers ce dossier via `XDG_DATA_HOME` afin que
la vraie base de données reste intacte :

```bash
XDG_DATA_HOME=/tmp/hono-nostr ./src-tauri/target/debug/hono
```

Vérification en lecture seule contre les relais publics (ne publie rien) :

```bash
cd src-tauri && cargo run --example relay_probe
```

### Tests

```bash
cd src-tauri && cargo test
node internal-notes/dev/check-locales.mjs   # vérifier les traductions
```

### Traductions

Les textes se trouvent dans `src/renderer/src/i18n/locales/`. La source est `de.json` ;
si une clé manque dans une autre langue, le texte allemand s'affiche. Ajouter donc
toujours les nouveaux textes dans `de.json` d'abord, puis dans les cinq autres fichiers.

```bash
node internal-notes/dev/check-locales.mjs
```

Signale les clés manquantes ou superflues, les valeurs vides, les espaces réservés
perdus (`{count}`, `{channel}` …) et les formes plurielles manquantes pour chaque langue.

## Construction

```bash
npm run tauri build
```

### AppImage (Linux)

`npx tauri build --bundles appimage` échoue sur certains systèmes à cause de trois
pièges d'environnement (`mksquashfs` absent, variables `APPDIR`/`APPIMAGE` héritées,
droits de fichiers trop stricts dans l'AppDir). C'est pourquoi :

```bash
internal-notes/dev/build-appimage.sh
```

Résultat : `src-tauri/target/release/bundle/appimage/hono_<version>_amd64.AppImage`.
Le script récupère les outils manquants dans `~/opt/` sans root. GTK et WebKitGTK ne
sont volontairement **pas** intégrés : le processus UI lance toujours les processus
auxiliaires WebKit depuis le système, l'interface et les auxiliaires doivent donc venir
du même paquet système — l'AppImage a donc besoin de GTK 3 et WebKitGTK 4.1 sur la
machine cible.

### deb et rpm

```bash
npx tauri build --bundles deb,rpm
```

Résultat dans `src-tauri/target/release/bundle/deb/` et `.../rpm/`. Nécessite `dpkg` ou
`rpmbuild` sur la machine de build.

### Releases (GitHub Actions)

Un tag `v*` (p. ex. `v0.4.0`) déclenche `.github/workflows/release.yml` : GitHub construit
les paquets Windows, macOS et Linux et crée une release en brouillon (AppImage, deb, rpm,
NSIS, MSI, DMG). La publier après vérification — à partir de là, le vérificateur de mises
à jour dans hono signale les nouvelles versions.

## Structure

```
src/renderer/          Frontend Vue (racine Vite)
src-tauri/             Backend Rust, configuration Tauri, commandes de base de données
internal-notes/        Notes de travail, état des lieux, référence Usenet
```

## Licence

MIT, voir [LICENSE](LICENSE).
