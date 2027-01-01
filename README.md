# KVPlayer 3.0

**A fast, lightweight, privacy-first, open-source cross-platform media player built with Rust, Slint, and FFmpeg.**

- **No accounts · No ads · No telemetry · Local-first**
- **License**: MIT ([LICENSE](LICENSE))

## Architecture

KVPlayer 3.0 is organized as a modular Cargo workspace:

| Crate / App | Responsibility |
| :--- | :--- |
| `crates/kv-core` | Shared domain types, commands, events, errors, URL validation, timestamp formatting |
| `crates/kv-engine` | FFmpeg + Rodio playback engine, deterministic shutdown, audio-only duration fix, speed, mute, rotation, frame step, screenshot capture |
| `crates/kv-subtitle` | SRT, WebVTT, and ASS/SSA subtitle parsers with sync offset support |
| `crates/kv-playlist` | Multi-playlist queue management and validated M3U/M3U8 import/export |
| `crates/kv-library` | Local-first folder scanner, search, filters, favorites, recents, and resume positions |
| `crates/kv-settings` | Versioned settings with backward-compatible migration and Dark/Light themes |
| `crates/kv-platform` | Cross-platform OS abstractions (Windows, Linux, macOS, Android, Ubuntu Touch) |
| `apps/kvplayer` | Modern Slint 1.9 UI shell with sidebar navigation, playback stage, queue drawer, media info overlay, and settings |

The legacy Python/Kivy prototype is preserved untouched in `python version/`.

## Quick Build

See [BUILD.md](BUILD.md) for platform prerequisites and packaging instructions (`.exe`, `.msix`, `.snap`, `.AppImage`, `.click`, `.dmg`, `.apk`).

```bash
# Run pure-Rust unit tests (no FFmpeg/GUI required)
cargo test -p kv-core -p kv-subtitle -p kv-playlist -p kv-library -p kv-settings -p kv-platform

# Build and run KVPlayer 3.0
cargo run --release -p kvplayer
```

## Automated Multi-Platform Releases

Push a tag matching `v3.*` (or trigger manually in GitHub Actions) to run [`.github/workflows/release.yml`](.github/workflows/release.yml) across native Ubuntu, Windows, and macOS runners.
