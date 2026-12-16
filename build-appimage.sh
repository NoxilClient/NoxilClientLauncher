#!/usr/bin/env bash
# Genera Noxil-Client-x86_64.AppImage
set -euo pipefail
cd "$(dirname "$0")"

cargo build --release

rm -rf AppDir
mkdir -p AppDir/usr/bin
cp target/release/noxil-launcher AppDir/usr/bin/noxil-launcher
cp assets/noxil-launcher.png AppDir/noxil-launcher.png

cat > AppDir/noxil-launcher.desktop <<DESK
[Desktop Entry]
Type=Application
Name=NoxilLacunher
Exec=noxil-launcher
Icon=noxil-launcher
Categories=Game;
Terminal=false
DESK

cat > AppDir/AppRun <<'RUN'
#!/bin/sh
HERE="$(dirname "$(readlink -f "$0")")"
exec "$HERE/usr/bin/noxil-launcher" "$@"
RUN
chmod +x AppDir/AppRun

if [ ! -f appimagetool ]; then
  wget -q -O appimagetool https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-x86_64.AppImage
  chmod +x appimagetool
fi

# Ensure mksquashfs is on PATH using squashfs-root if needed
if ! command -v mksquashfs >/dev/null 2>&1; then
  if [ -d "$PWD/squashfs-root/usr/bin" ]; then
    export PATH="$PWD/squashfs-root/usr/bin:$PATH"
  else
    ./appimagetool --appimage-extract >/dev/null 2>&1 || true
    if [ -d "$PWD/squashfs-root/usr/bin" ]; then
      export PATH="$PWD/squashfs-root/usr/bin:$PATH"
    fi
  fi
fi

ARCH=x86_64 ./appimagetool --appimage-extract-and-run "$PWD/AppDir" "$PWD/NoxilLacunher-x86_64.AppImage"
cp -f "$PWD/NoxilLacunher-x86_64.AppImage" "$PWD/Noxil-Client-x86_64.AppImage"
echo "Fatto: NoxilLacunher-x86_64.AppImage e Noxil-Client-x86_64.AppImage"
