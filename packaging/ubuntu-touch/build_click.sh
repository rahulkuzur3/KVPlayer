#!/usr/bin/env bash
set -euo pipefail

VERSION="${1:-3.0.0}"
ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
PKG_DIR="$ROOT_DIR/target/click-pkg"
OUT_DIR="$ROOT_DIR/dist"
OUT_CLICK="$OUT_DIR/kvplayer.rahulkuzur_${VERSION}_arm64.click"

rm -rf "$PKG_DIR"
mkdir -p "$PKG_DIR/DEBIAN" "$PKG_DIR/assets" "$OUT_DIR"

cargo build --release -p kvplayer
cp "$ROOT_DIR/target/release/kvplayer" "$PKG_DIR/kvplayer"
chmod +x "$PKG_DIR/kvplayer"
cp "$ROOT_DIR/icon.png" "$PKG_DIR/assets/logo.png"
cp "$ROOT_DIR/packaging/ubuntu-touch/kvplayer.apparmor" "$PKG_DIR/kvplayer.apparmor"
cp "$ROOT_DIR/packaging/ubuntu-touch/kvplayer.desktop" "$PKG_DIR/kvplayer.desktop"

cat > "$PKG_DIR/manifest.json" << EOF
{
    "name": "kvplayer.rahulkuzur",
    "description": "KVPlayer ${VERSION} — Fast, lightweight, privacy-first media player",
    "architecture": "arm64",
    "title": "KVPlayer",
    "hooks": {
        "kvplayer": {
            "apparmor": "kvplayer.apparmor",
            "desktop": "kvplayer.desktop"
        }
    },
    "version": "${VERSION}",
    "maintainer": "Rahul Kuzur <https://github.com/rahulkuzur3>",
    "framework": "ubuntu-touch-24.04-1.x"
}
EOF

cat > "$PKG_DIR/DEBIAN/control" << EOF
Package: kvplayer.rahulkuzur
Version: ${VERSION}
Architecture: arm64
Maintainer: Rahul Kuzur <https://github.com/rahulkuzur3>
Description: KVPlayer ${VERSION} — Fast, lightweight, privacy-first media player
Click-Version: 0.4
EOF

dpkg-deb --root-owner-group --build "$PKG_DIR" "$OUT_CLICK"
echo "Built $OUT_CLICK"
