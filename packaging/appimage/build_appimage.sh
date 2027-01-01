#!/usr/bin/env bash
set -euo pipefail

VERSION="${1:-3.0.0}"
ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
APPDIR="$ROOT_DIR/target/appimage/KVPlayer.AppDir"

rm -rf "$APPDIR"
mkdir -p "$APPDIR/usr/bin" "$APPDIR/usr/share/applications" "$APPDIR/usr/share/icons/hicolor/256x256/apps"

cargo build --release -p kvplayer
cp "$ROOT_DIR/target/release/kvplayer" "$APPDIR/usr/bin/kvplayer"
cp "$ROOT_DIR/packaging/linux/kvplayer.desktop" "$APPDIR/usr/share/applications/kvplayer.desktop"
cp "$ROOT_DIR/packaging/linux/kvplayer.desktop" "$APPDIR/kvplayer.desktop"
cp "$ROOT_DIR/icon.png" "$APPDIR/usr/share/icons/hicolor/256x256/apps/kvplayer.png"
cp "$ROOT_DIR/icon.png" "$APPDIR/kvplayer.png"

cat > "$APPDIR/AppRun" << 'EOF'
#!/usr/bin/env bash
HERE="$(dirname "$(readlink -f "${0}")")"
exec "$HERE/usr/bin/kvplayer" "$@"
EOF
chmod +x "$APPDIR/AppRun"

ARCH="$(uname -m)"
OUT="$ROOT_DIR/dist/KVPlayer-${VERSION}-${ARCH}.AppImage"
mkdir -p "$ROOT_DIR/dist"

if command -v appimagetool >/dev/null 2>&1; then
  ARCH="$ARCH" appimagetool "$APPDIR" "$OUT"
  echo "Built $OUT"
else
  echo "appimagetool not found; prepared AppDir at $APPDIR" >&2
  exit 1
fi
