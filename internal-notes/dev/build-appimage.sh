#!/usr/bin/env bash
# Baut das AppImage für hono.
#
# Nötig, weil der übliche Weg `npx tauri build --bundles appimage` auf diesem
# System an drei Stellen scheitert (13.12.2026 nachgewiesen):
#
#   1. `mksquashfs` fehlt (Paket squashfs-tools). Ohne Root-Rechte lädt das
#      Skript es einmalig nach ~/opt/squashfs und nutzt es von dort.
#   2. appimagetool bricht mit "no such file or directory: " ab, wenn die
#      Umgebung APPDIR/APPIMAGE vom laufenden DeepVibe-AppImage erbt.
#      Deshalb werden beide Variablen entfernt und APPIMAGE_EXTRACT_AND_RUN
#      gesetzt.
#   3. appimagetool verlangt, dass alle Dateien im AppDir für alle lesbar sind;
#      Tauri legt sie als 770 an. Ein `chmod -R a+rX` vor dem Bundling reicht.
#
# Aufruf: internal-notes/dev/build-appimage.sh
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$ROOT"

TOOLS="$HOME/opt/squashfs/usr/bin"
APPIMAGETOOL="$HOME/opt/appimage/appimagetool"

# 1. mksquashfs bereitstellen
if ! command -v mksquashfs >/dev/null 2>&1 && [ ! -x "$TOOLS/mksquashfs" ]; then
  echo "==> mksquashfs fehlt, hole squashfs-tools ohne Root"
  mkdir -p "$HOME/opt/squashfs" "$HOME/pkgcache"
  # Version bei Bedarf anpassen: https://archlinux.org/packages/extra/x86_64/squashfs-tools/json/
  curl -sSLo "$HOME/pkgcache/squashfs-tools.pkg.tar.zst" \
    "https://geo.mirror.pkgbuild.com/extra/os/x86_64/squashfs-tools-4.7.5-1-x86_64.pkg.tar.zst"
  bsdtar -xf "$HOME/pkgcache/squashfs-tools.pkg.tar.zst" -C "$HOME/opt/squashfs"
fi

# 2. appimagetool bereitstellen
if [ ! -x "$APPIMAGETOOL" ]; then
  echo "==> appimagetool fehlt, hole es"
  mkdir -p "$HOME/opt/appimage"
  curl -sSLo "$APPIMAGETOOL" \
    "https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-x86_64.AppImage"
  chmod +x "$APPIMAGETOOL"
fi

VERSION="$(python3 -c 'import json;print(json.load(open("src-tauri/tauri.conf.json"))["version"])')"
APPDIR="$ROOT/src-tauri/target/release/bundle/appimage/hono.AppDir"
OUT="$ROOT/src-tauri/target/release/bundle/appimage/hono_${VERSION}_amd64.AppImage"

echo "==> Release-Binary bauen"
npx tauri build --no-bundle

# Tauri legt den AppDir nur beim Bundling an. Wir erzeugen ihn deshalb selbst
# über linuxdeploy; das erledigt auch Bibliotheken, Icon und .desktop.
echo "==> AppDir erzeugen (linuxdeploy)"
rm -rf "$APPDIR"
mkdir -p "$APPDIR/usr/bin"
cp "src-tauri/target/release/hono" "$APPDIR/usr/bin/hono"

# Metadaten aus der Tauri-Konfiguration ableiten
python3 - "$APPDIR" <<'PY'
import json, sys, pathlib
appdir = pathlib.Path(sys.argv[1])
conf = json.load(open("src-tauri/tauri.conf.json"))
name = conf.get("productName", "hono")
icon = conf["bundle"]["icon"][0]
icon_src = pathlib.Path("src-tauri") / icon
icons = appdir / "usr/share/icons/hicolor/256x256/apps"
icons.mkdir(parents=True, exist_ok=True)
(icons / f"{name}.png").write_bytes(icon_src.read_bytes())
apps = appdir / "usr/share/applications"
apps.mkdir(parents=True, exist_ok=True)
(apps / f"{name}.desktop").write_text(
    f"""[Desktop Entry]
Type=Application
Name={name}
Comment={conf.get('identifier', '')}
Exec={name}
Icon={name}
Terminal=false
Categories=Network;Chat;
"""
)
PY

# Der AppRun-Hook kommt normalerweise vom GTK-Plugin. Bricht das Plugin ab, fehlt
# er – und AppRun bricht dann beim Start ab ("source: No such file"). Deshalb
# schreiben wir ihn nach dem Deploy selbst.
HOOK_DIR="$APPDIR/apprun-hooks"

write_hook() {
  mkdir -p "$HOOK_DIR"
  cat > "$HOOK_DIR/linuxdeploy-plugin-gtk.sh" <<'HOOK'
#! /usr/bin/env bash
# Von build-appimage.sh geschrieben, nicht vom linuxdeploy-Plugin.

export APPDIR="${APPDIR:-"$(dirname "$(realpath "$0")")"}"
export GTK_DATA_PREFIX="$APPDIR"
export GTK_THEME="${APPIMAGE_GTK_THEME:-Adwaita}"
export XDG_DATA_DIRS="$APPDIR/usr/share:/usr/share:${XDG_DATA_DIRS:-}"
export GSETTINGS_SCHEMA_DIR="$APPDIR/usr/share/glib-2.0/schemas"
export GI_TYPELIB_PATH="$APPDIR/usr/lib/girepository-1.0"
export GTK_EXE_PREFIX="$APPDIR/usr"
export GTK_PATH="$APPDIR/usr/lib/gtk-3.0"
export GTK_IM_MODULE_FILE="$APPDIR/usr/lib/gtk-3.0/3.0.0/immodules.cache"

# Tauri stuerzt mit dem Wayland-Backend ab (tauri#8541). X11 zu erzwingen kostet
# aber XWayland; ohne DISPLAY bleibt GTK die Backend-Wahl selbst ueberlassen.
if [ -n "${DISPLAY:-}" ]; then
  export GDK_BACKEND=x11
fi

# WebKitGTKs DMABUF-Renderer bringt den Prozess auf NVIDIA-Treibern beim Start
# zum Absturz (bekannt unter Arch/CachyOS). Der Software-Weg ist langsamer,
# aber stabil; wer ihn abschalten will, setzt die Variable selbst.
if [ -e /proc/driver/nvidia/version ] && [ -z "${WEBKIT_DISABLE_DMABUF_RENDERER:-}" ]; then
  export WEBKIT_DISABLE_DMABUF_RENDERER=1
fi
HOOK
  chmod 755 "$HOOK_DIR/linuxdeploy-plugin-gtk.sh"
}


echo "==> Bibliotheken einsammeln"
chmod -R a+rX "$APPDIR"
DEPLOY=(env -u APPDIR -u APPIMAGE PATH="$TOOLS:$PATH" ARCH=x86_64 \
  APPIMAGE_EXTRACT_AND_RUN=1 NO_STRIP=1 \
  "$HOME/.cache/tauri/linuxdeploy-x86_64.AppImage" --appdir "$APPDIR")

# libayatana-appindicator wird zur Laufzeit per dlopen geladen; linuxdeploy
# sieht nur DT_NEEDED und lässt sie deshalb weg. Fehlt sie auf dem Zielsystem,
# stirbt hono beim Tray-Aufbau ("Failed to load ayatana-appindicator3").
# Deshalb explizit mitgeben – linuxdeploy zieht libdbusmenu & Co. mit.
LIB_APPINDICATOR=/usr/lib/libayatana-appindicator3.so.1
if [ -e "$LIB_APPINDICATOR" ]; then
  DEPLOY+=(--library "$LIB_APPINDICATOR")
else
  echo "WARNUNG: $LIB_APPINDICATOR fehlt; das AppImage bekommt keinen Tray-Support."
fi

# WebKitGTK nicht bündeln: Der UI-Prozess lädt zwar die Bibliothek aus dem
# AppDir, die Hilfsprozesse (WebKitWebProcess/WebKitNetworkProcess) startet er
# aber immer über den eingebauten absoluten Pfad /usr/lib/webkit2gtk-4.1 – also
# vom System. Nach einem WebKit-Update (18.12.: 2.54.4 → 2.54.5) passen UI und
# Helfer nicht mehr zusammen ("Received invalid message"), und das Fenster
# bleibt leer. UI und Helfer müssen aus demselben Paket kommen, deshalb beide
# vom System verwenden.
DEPLOY+=(--exclude-library "libwebkit2gtk-4.1.so*" --exclude-library "libjavascriptcoregtk-4.1.so*")

# Das GTK-Plugin sammelt GTK, GStreamer und die Pixbuf-Loader ein. Es scheitert
# auf Systemen, deren gdk-pixbuf2 keine Loader mehr nach
# /usr/lib/gdk-pixbuf-2.0/2.10.0/loaders/ legt (bekannte 2.44/glycin-Regression).
# Dann ohne Plugin weiterbauen: das AppImage braucht auf dem Zielsystem GTK und
# WebKit aus der Distribution, ist also nicht vollständig selbsttragend.
if ! "${DEPLOY[@]}" --plugin gtk; then
  echo "WARNUNG: GTK-Plugin fehlgeschlagen (gdk-pixbuf-Loader fehlen)."
  echo "         Baue ohne Plugin; auf dem Zielsystem müssen GTK 3 und WebKitGTK"
  echo "         installiert sein. Systemseitig reparieren mit z. B."
  echo "           sudo pacman -S --needed gdk-pixbuf2 libpng librsvg glycin"
  echo "         danach gdk-pixbuf-query-loaders neu erzeugen und erneut bauen."
  "${DEPLOY[@]}"
fi

write_hook
chmod -R a+rX "$APPDIR"

# Nicht `linuxdeploy --output appimage`: das meldet "Success", schreibt die
# Datei aber nicht, wenn es über das Plugin läuft. appimagetool direkt mit
# absolutem Zielpfad ist der Weg, der hier nachweislich funktioniert.
echo "==> AppImage schreiben"
env -u APPDIR -u APPIMAGE \
  PATH="$TOOLS:$PATH" \
  ARCH=x86_64 \
  APPIMAGE_EXTRACT_AND_RUN=1 \
  "$APPIMAGETOOL" "$APPDIR" "$OUT"

ls -lh "$OUT"
