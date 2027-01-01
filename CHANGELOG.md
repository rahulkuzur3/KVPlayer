# Changelog

## 3.0.1

### UI/UX Redesign (Dedicated Desktop & Mobile Interfaces)
- Split the Slint UI into dedicated `desktop_ui.slint`, `mobile_ui.slint`, and shared `common.slint` modules.
- **Desktop Studio UI** (Windows, Linux, macOS): Slim left navigation rail with active accent bar, top title/status header, real logo welcome screen, cinema video stage, hover-highlighted controls, seekbar with thumb knob, right Up Next drawer, and 5-color accent picker.
- **Mobile Touch UI** (Android, Ubuntu Touch, and narrow windows `< 720px`): Edge-to-edge playback canvas, tap-to-toggle overlay HUD, large 48–58px thumb-friendly playback controls, tall touch cards, and bottom navigation bar (`Play`, `Library`, `Queue`, `Settings`).
- Added persisted accent color selection in `settings.json`.
- Updated `kv-platform::is_touch_platform()` to detect Android, Ubuntu Touch, and `KVPLAYER_MOBILE=1`.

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
