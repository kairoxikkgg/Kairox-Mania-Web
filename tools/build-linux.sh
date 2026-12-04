#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
project="$PWD"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
app_id=io.kairox.Mania
mkdir -p dist
cargo build --offline --release
install -m755 target/release/kairox_server dist/KAIROX_WebSocket

stage="$work/stage"
install -Dm755 target/release/kairox_mania "$stage/usr/bin/kairox-mania"
install -Dm644 packaging/$app_id.desktop "$stage/usr/share/applications/$app_id.desktop"
install -Dm644 packaging/$app_id.metainfo.xml "$stage/usr/share/metainfo/$app_id.metainfo.xml"
install -Dm644 assets/kairox.png "$stage/usr/share/icons/hicolor/128x128/apps/$app_id.png"
for file in assets/*-License.txt; do
    install -Dm644 "$file" "$stage/usr/share/doc/kairox-mania/$(basename "$file")"
done
python3 tools/linux_packages.py "$stage" dist

flat="$work/flat"
mkdir -p "$flat/export/share"
cp -a "$stage/usr" "$flat/files"
for directory in applications icons metainfo; do
    cp -a "$stage/usr/share/$directory" "$flat/export/share/"
done
cat > "$flat/metadata" <<'METADATA'
[Application]
name=io.kairox.Mania
runtime=org.freedesktop.Platform/x86_64/25.08
sdk=org.freedesktop.Sdk/x86_64/25.08
command=kairox-mania

[Context]
shared=network;
sockets=wayland;fallback-x11;pulseaudio;
devices=dri;input;
METADATA
if [[ "${KAIROX_LOCAL_ICON_VALIDATOR:-0}" == 1 ]]; then
    FLATPAK_VALIDATE_ICON="$project/tools/validate-icon.py" flatpak build-export --disable-sandbox --no-update-summary "$work/repo" "$flat" stable
else
    flatpak build-export --no-update-summary "$work/repo" "$flat" stable
fi
flatpak build-bundle --runtime-repo=https://dl.flathub.org/repo/flathub.flatpakrepo "$work/repo" "dist/KAIROX_MANIA-x86_64.flatpak" "$app_id" stable

if [[ -z "${KAIROX_APPIMAGETOOL:-}" || -z "${KAIROX_APPIMAGE_RUNTIME:-}" ]]; then
    printf '%s\n' 'Set KAIROX_APPIMAGETOOL and KAIROX_APPIMAGE_RUNTIME to build the AppImage.' >&2
    exit 1
fi
flat_runtime="${KAIROX_FLATPAK_RUNTIME:-$(flatpak info --show-location org.freedesktop.Platform//25.08)}"
image="$work/Kairox.AppDir"
mkdir -p "$image"
cp -a "$stage/usr" "$image/"
install -Dm755 "$flat_runtime/files/lib/x86_64-linux-gnu/libSDL2-2.0.so.0" "$image/usr/lib/libSDL2-2.0.so.0"
install -Dm755 "$flat_runtime/files/lib/x86_64-linux-gnu/libSDL3.so.0" "$image/usr/lib/libSDL3.so.0"
for component in sdl2-compat SDL3; do
    cp -a "$flat_runtime/files/share/licenses/$component" "$image/usr/share/doc/kairox-mania/"
done
cp "$project/packaging/$app_id.desktop" "$image/$app_id.desktop"
cp "$project/assets/kairox.png" "$image/$app_id.png"
mv "$image/usr/share/metainfo/$app_id.metainfo.xml" "$image/usr/share/metainfo/$app_id.appdata.xml"
ln -s "$app_id.png" "$image/.DirIcon"
cat > "$image/AppRun" <<'APP_RUN'
#!/bin/sh
set -eu
image_dir="${APPDIR:-$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)}"
export LD_LIBRARY_PATH="$image_dir/usr/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
exec "$image_dir/usr/bin/kairox-mania" "$@"
APP_RUN
chmod +x "$image/AppRun"
ARCH=x86_64 "$KAIROX_APPIMAGETOOL" --no-appstream --runtime-file "$KAIROX_APPIMAGE_RUNTIME" "$image" "dist/KAIROX_MANIA-x86_64.AppImage"
