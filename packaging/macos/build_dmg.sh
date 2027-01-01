#!/usr/bin/env bash
set -euo pipefail

VERSION="${1:-3.0.0}"
ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
APP_BUNDLE="$ROOT_DIR/target/macos/KVPlayer.app"
OUT_DMG="$ROOT_DIR/dist/KVPlayer-${VERSION}-macos.dmg"

rm -rf "$APP_BUNDLE"
mkdir -p "$APP_BUNDLE/Contents/MacOS" "$APP_BUNDLE/Contents/Resources" "$ROOT_DIR/dist"

cargo build --release -p kvplayer
cp "$ROOT_DIR/target/release/kvplayer" "$APP_BUNDLE/Contents/MacOS/kvplayer"
cp "$ROOT_DIR/packaging/macos/Info.plist" "$APP_BUNDLE/Contents/Info.plist"

if command -v hdiutil >/dev/null 2>&1; then
  rm -f "$OUT_DMG"
  hdiutil create -volname "KVPlayer" -srcfolder "$APP_BUNDLE" -ov -format UDZO "$OUT_DMG"
  echo "Built $OUT_DMG"
else
  echo "hdiutil is only available on macOS; prepared bundle at $APP_BUNDLE" >&2
  exit 1
fi
