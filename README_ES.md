###### [DE](./README.md) | [EN](./README_EN.md) | [ES](./README_ES.md) | [FR](./README_FR.md) | [RU](./README_RU.md) | [ZH](./README_ZH.md)

# hono

Cliente de chat para Usenet y Nostr. Tauri 2 (Rust) + Vue 3.

*hono* — en maorí significa «conectar, unir».

Dos transportes, una interfaz:

| Transporte | Grupos | Identidad |
|---|---|---|
| Usenet (NNTP) | Newsgroups, suscripción desde el directorio del servidor | Inicio de sesión en el servidor, remitente = correo |
| Nostr | Grupos propios mediante la etiqueta `h`, metadatos del grupo como evento kind 30000 | Par de claves (npub/nsec), lista de relés |

Solo hay un transporte activo a la vez; se cambia en los ajustes. Los datos se guardan
localmente en SQLite. Los mensajes no residen en un servidor ajeno.

## Qué hace hono

Cinco áreas en la barra izquierda:

| Área | Contenido |
|---|---|
| **Inicio** | página propia: cabecera de perfil (editable ahí mismo), editor, publicaciones propias con comentarios |
| **Contactos** | personas que han escrito en tus grupos o mensajes directos; un clic abre su página con «Enviar mensaje» |
| **Mensajes** | mensajes directos (NIP-04), una conversación por interlocutor |
| **Grupos** | grupos suscritos, nuevos grupos (públicos en el directorio o privados), directorio en «Grupos públicos» |
| **Ajustes** | transporte, identidad Nostr, relés, clave de avisos, servidor Usenet, lista de bloqueo, apariencia |

- Los grupos nuevos reciben un ID formado por el nombre visible y ocho caracteres
  aleatorios (`hono-welcome-k3m9p2q7`); el ID también se puede fijar a mano.
- Los grupos públicos aparecen en el directorio `hono-groups`; los avisos de la aplicación
  en el canal `hono-announce` (opcionalmente filtrado por una clave).
- Reacciones (kind 7, una por persona y publicación) y comentarios en la página propia.
- Imágenes: se eligen en el editor, se reducen a 320 px y se incrustan como JPEG por
  debajo de unos 15 KB (URL `data:`).
- Motor de Markdown sin dependencias; interfaz en de/en/fr/ru/es/zh-Hans.
- Bandeja: cerrar y minimizar ocultan hono en la bandeja, «Salir» está en su menú.
- Comprobación de actualizaciones vía las releases de GitHub (menú arriba a la izquierda → «Buscar actualizaciones»).

**Límites honestos:** los grupos «privados» solo son no listados, no secretos — quien
conozca el ID puede leer. NIP-04 cifra el contenido de los mensajes directos, no los
metadatos (quién habla con quién). `nsec` y la contraseña de Usenet están ahora mismo en
texto claro en SQLite; el llavero del sistema sigue pendiente.

## Tecnologías

| Componente | Tecnología |
|---|---|
| Envoltorio | Tauri 2, ventana propia con esquinas redondeadas, icono en la bandeja |
| Backend | Rust: SQLite (`rusqlite`), cliente NNTP, Nostr (secp256k1, tokio-tungstenite) |
| Frontend | Vue 3 (Composition API), Vite 6, Photon CSS, motor de Markdown propio |
| Idiomas | Alemán, inglés, francés, ruso, español, chino (simplificado) |
| Persistencia | SQLite en `app_data_dir()/database/core.db`, esquema v7 con migraciones |

## Desarrollo

```bash
npm install
npm run tauri dev      # aplicación con backend Rust
npm run dev            # solo frontend en el navegador (BD en memoria)
```

Una compilación debug sin `tauri dev` carga `devUrl` y necesita el servidor Vite en el
puerto 5173.

### Probar sin acceso a Usenet

Un servidor falso local responde a los comandos que usa hono:

```bash
python3 internal-notes/dev/fake-nntp.py 1119
```

En los ajustes: servidor `127.0.0.1`, puerto `1119`, cifrado «Sin cifrar», usuario y
contraseña cualesquiera. Después suscribirse a `alt.hono.test` en el directorio del
servidor.

### Probar Nostr sin red

```bash
# relé local en memoria
cd src-tauri
cargo run --example dev_relay -- 7777

# preparar un perfil (identidad, relés, grupo) y escribir una publicación ajena
cargo run --example seed_nostr -- /ruta/a/core.db ws://127.0.0.1:7777
```

Apunta el perfil de la aplicación a esa carpeta mediante `XDG_DATA_HOME` para dejar
intacta la base de datos real:

```bash
XDG_DATA_HOME=/tmp/hono-nostr ./src-tauri/target/debug/hono
```

Comprobación de solo lectura contra relés públicos (no publica nada):

```bash
cd src-tauri && cargo run --example relay_probe
```

### Pruebas

```bash
cd src-tauri && cargo test
node internal-notes/dev/check-locales.mjs   # comprobar traducciones
```

### Traducciones

Los textos están en `src/renderer/src/i18n/locales/`. La fuente es `de.json`; si falta
una clave en otro idioma, se muestra el texto alemán. Por eso, añade siempre los textos
nuevos primero a `de.json` y luego a los otros cinco archivos.

```bash
node internal-notes/dev/check-locales.mjs
```

Avisa de claves que faltan o sobran, valores vacíos, marcadores perdidos (`{count}`,
`{channel}` …) y formas plurales que faltan en cada idioma.

## Compilación

```bash
npm run tauri build
```

### AppImage (Linux)

`npx tauri build --bundles appimage` falla en algunos sistemas por tres trampas del
entorno (falta `mksquashfs`, variables `APPDIR`/`APPIMAGE` heredadas, permisos de archivo
demasiado estrictos en el AppDir). Por eso:

```bash
internal-notes/dev/build-appimage.sh
```

Resultado: `src-tauri/target/release/bundle/appimage/hono_<version>_amd64.AppImage`.
El script descarga las herramientas que faltan en `~/opt/` sin root. GTK y WebKitGTK
**no** se incluyen a propósito: el proceso de interfaz siempre inicia los procesos
auxiliares de WebKit desde el sistema, así que la interfaz y los auxiliares deben venir
del mismo paquete del sistema — por eso el AppImage necesita GTK 3 y WebKitGTK 4.1 en el
sistema destino.

### deb y rpm

```bash
npx tauri build --bundles deb,rpm
```

Resultado en `src-tauri/target/release/bundle/deb/` y `.../rpm/`. Necesita `dpkg` o
`rpmbuild` en la máquina de compilación.

### Releases (GitHub Actions)

Una etiqueta `v*` (p. ej. `v0.4.0`) lanza `.github/workflows/release.yml`: GitHub
compila los paquetes de Windows, macOS y Linux y crea un borrador de release (AppImage,
deb, rpm, NSIS, MSI, DMG). Publícalo tras revisarlo — desde entonces el comprobador de
actualizaciones de hono avisa de versiones nuevas.

## Estructura

```
src/renderer/          Frontend Vue (raíz de Vite)
src-tauri/             Backend Rust, configuración Tauri, comandos de BD
internal-notes/        Notas de trabajo, inventario, referencia de Usenet
```

## Licencia

MIT, ver [LICENSE](LICENSE).
