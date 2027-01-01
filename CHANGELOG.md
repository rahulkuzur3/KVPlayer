# Changelog

## 3.0.0

### Architecture & Engine
- Reorganized single-crate prototype into modular Cargo workspace (`kv-core`, `kv-engine`, `kv-subtitle`, `kv-playlist`, `kv-library`, `kv-settings`, `kv-platform`, `apps/kvplayer`).
- Removed hardcoded Windows-only `FFMPEG_DIR` and `LIBCLANG_PATH` from `Cargo.toml`.
- Fixed audio-only media duration calculation and seeking (video → audio → container fallback).
- Replaced `thread::sleep(150ms)` shutdown race with deterministic `JoinHandle` joining.
- Added resilient packet decoding (skips corrupted packets) and proper `send_eof()` draining.
- Replaced per-frame audio frame allocation with a reusable resample buffer.
- Added mute toggle, playback speed cycling, 90° CW rotation, frame stepping, screenshot capture (PPM), and structured metadata/error events.

### UI/UX
- Redesigned Slint interface with Dark/Light themes, sidebar navigation (`Play`, `Lib`, `List`, `Set`), audio-only playback card, subtitle overlay, media info panel, collapsible queue drawer, and error/status banner.
- Fixed Play/Pause double-toggle bug and `key_handler` consuming unhandled keys.
- Expanded file dialog filters to cover modern video and audio formats.

### New Modules
- Subtitle parser engine supporting SRT, WebVTT, and ASS/SSA with sync offset.
- Multi-playlist queue manager with validated M3U/M3U8 import/export and safe URL filtering.
- Local-first media library scanner with search, favorites, recently played, and resume positions.
- Versioned settings with backward-compatible partial JSON migration.

### Packaging & CI
- Added packaging manifests/scripts for `.exe`, `.msix`, `.snap`, `.AppImage`, `.click`, `.dmg`, and `.apk`.
- Added GitHub Actions release workflow (`.github/workflows/release.yml`).
