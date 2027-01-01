<div align="center">

<img src="icon.png" alt="KVPlayer Logo" width="96" height="96" />

# KVPlayer 3.0.2

**A fast, lightweight, privacy-first, open-source cross-platform media player.**

Powered by a **Rust Core** (`kv-core`, `kv-ffi`, `kv-engine`, `kv-subtitle`, `kv-playlist`, `kv-library`, `kv-settings`, `kv-platform`) with a **Flutter** UI (`apps/kvplayer_flutter`) — plus the companion **Slint 1.9** desktop/mobile shell (`apps/kvplayer`).

[![License: MIT](https://img.shields.io/badge/License-MIT-2563eb?style=for-the-badge)](LICENSE)
[![Built with Rust](https://img.shields.io/badge/Rust-2021-orange?style=for-the-badge&logo=rust)](Cargo.toml)
[![UI: Slint](https://img.shields.io/badge/UI-Slint%201.9-16a34a?style=for-the-badge)](apps/kvplayer/ui/app_window.slint)
[![Engine: FFmpeg](https://img.shields.io/badge/Engine-FFmpeg-red?style=for-the-badge&logo=ffmpeg)](crates/kv-engine/src/lib.rs)

[![Microsoft Store](https://img.shields.io/badge/Microsoft%20Store-Get%20KV%20Player-0078D4?style=for-the-badge&logo=microsoft)](https://apps.microsoft.com/detail/9p2z4w2cc734)
[![Snapcraft](https://img.shields.io/badge/Snapcraft-sudo%20snap%20install%20kvplayer-82BEA0?style=for-the-badge&logo=snapcraft)](https://snapcraft.io/kvplayer)

[Downloads](#-downloads) · [Features](#-features) · [Architecture](#-architecture) · [Keyboard Shortcuts](#%EF%B8%8F-keyboard-shortcuts) · [Build & Package](#-building--packaging) · [Privacy](#-privacy)

</div>

---

## 📦 Downloads (v3.0.2 — Rust Core + Flutter)

| Platform | Flutter + Rust Core (`v3.0.2`) | Store / Slint Companion |
| :--- | :--- | :--- |
| **Windows 10/11** | [Flutter ZIP (`+ kv_ffi.dll`)](https://github.com/rahulkuzur3/KVPlayer/releases/download/v3.0.2/KVPlayer-3.0.2-flutter-windows-x64.zip) | [Microsoft Store](https://apps.microsoft.com/detail/9p2z4w2cc734) · [v3.0.2 Releases](https://github.com/rahulkuzur3/KVPlayer/releases/tag/v3.0.2) |
| **Linux (x64)** | [Flutter `.tar.gz` (`+ libkv_ffi.so`)](https://github.com/rahulkuzur3/KVPlayer/releases/download/v3.0.2/KVPlayer-3.0.2-flutter-linux-x64.tar.gz) | [Snapcraft Store](https://snapcraft.io/kvplayer) (`sudo snap install kvplayer`) |
| **macOS** | [Flutter `.zip` (`+ libkv_ffi.dylib`)](https://github.com/rahulkuzur3/KVPlayer/releases/download/v3.0.2/KVPlayer-3.0.2-flutter-macos.zip) | [v3.0.2 Releases](https://github.com/rahulkuzur3/KVPlayer/releases/tag/v3.0.2) |
| **Android (`arm64-v8a`)** | [Flutter APK (`+ libkv_ffi.so`)](https://github.com/rahulkuzur3/KVPlayer/releases/download/v3.0.2/KVPlayer-3.0.2-flutter-arm64-v8a.apk) | [v3.0.1 Slint APK](https://github.com/rahulkuzur3/KVPlayer/releases/download/v3.0.1/KVPlayer-3.0.1-arm64-v8a.apk) |
| **Ubuntu Touch (`arm64`)** | — | [v3.0.1 Click (`.click`)](https://github.com/rahulkuzur3/KVPlayer/releases/download/v3.0.1/kvplayer.rahulkuzur_3.0.1_arm64.click) |

🌐 Official website: [https://kvplayer.kuzur.uk](https://kvplayer.kuzur.uk)

---

## ✨ Features

- **Universal Playback Engine** (`kv-engine`)
  - Plays video and audio formats supported by FFmpeg (`MP4`, `MKV`, `AVI`, `MOV`, `WebM`, `FLV`, `WMV`, `TS`, `MP3`, `FLAC`, `WAV`, `AAC`, `OGG`, `OPUS`, `M4A`, and more).
  - Audio-clock-synchronized A/V playback with **audio-only duration & seeking support**.
  - Resilient decoding (skips corrupted packets instead of crashing) and clean EOF draining.
  - Deterministic thread shutdown when switching files (no race conditions).
  - Playback speed cycling (`0.5×` – `2.0×`), mute toggle, frame stepping, 90° CW rotation, aspect ratio cycling, and PPM screenshot capture.
- **Subtitle Support** (`kv-subtitle`)
  - External **SRT**, **WebVTT**, and **ASS/SSA** subtitle parsers.
  - Sync offset adjustment and clean tag stripping.
- **Local-First Media Library** (`kv-library`)
  - Recursive local folder scanning with zero cloud dependency.
  - Search, video/audio filtering, favorites, recently played, and resume positions.
- **Playlists & Queue** (`kv-playlist`)
  - Collapsible Up Next queue drawer with multi-playlist support.
  - Validated **M3U / M3U8** import & export with safe URL scheme filtering (`http`, `https`, `rtsp`, `rtmp`, `rtmps`).
- **Modern Slint Interface** (`apps/kvplayer`)
  - **Dark & Light themes** persisted across sessions.
  - Compact sidebar navigation (**Play**, **Library**, **Playlists**, **Settings**).
  - Dedicated audio-only playback view, subtitle overlay, media info overlay, and in-app status/error banner.
- **Versioned Settings** (`kv-settings`)
  - Backward-compatible JSON configuration with automatic defaults and migration.

---

## 🧱 Architecture

KVPlayer 3.0 is organized as a modular Cargo workspace:

```text
KVPlayer/
├── apps/
│   └── kvplayer/          # Slint 1.9 UI shell & desktop/mobile entry point
├── crates/
│   ├── kv-core/           # Domain types, commands, events, errors, URL validation
│   ├── kv-engine/         # FFmpeg + Rodio playback pipeline
│   ├── kv-subtitle/       # SRT, WebVTT, ASS/SSA parsers & cue lookup
│   ├── kv-playlist/       # Queue manager & validated M3U/M3U8 support
│   ├── kv-library/        # Local media indexing, search, favorites, resume positions
│   ├── kv-settings/       # Versioned preferences & Dark/Light theme config
│   └── kv-platform/       # OS paths & platform integrations
├── packaging/             # Windows, Linux, Snap, AppImage, Ubuntu Touch, macOS, Android
├── .github/workflows/     # Automated multi-platform CI/CD release builds
└── python version/        # Legacy Python/Kivy prototype (preserved for reference)
```

---

## ⌨️ Keyboard Shortcuts

| Key | Action |
| :--- | :--- |
| `Space` | Play / Pause |
| `A` / `D` | Seek backward / forward 10 seconds |
| `W` / `S` | Volume up / down 5% |
| `M` | Toggle mute |
| `F` | Toggle fullscreen |
| `P` | Capture screenshot |

---

## 🛠 Building & Packaging

### Quick Start

```bash
# Run pure-Rust unit tests (no FFmpeg or GUI libraries required)
cargo test -p kv-core -p kv-subtitle -p kv-playlist -p kv-library -p kv-settings -p kv-platform

# Build and run KVPlayer 3.0
cargo run --release -p kvplayer
```

### Supported Release Targets

Automated release builds are configured in [`.github/workflows/release.yml`](.github/workflows/release.yml) for native runners. Push a tag matching `v3.*` or trigger the workflow manually under **Actions → KVPlayer 3.0 Release Builds**.

| Platform | Format | Manifest / Script |
| :--- | :--- | :--- |
| Windows 10/11 | `.exe` | `cargo build --release -p kvplayer` |
| Windows 10/11 | `.msix` | [`packaging/windows/build_msix.ps1`](packaging/windows/build_msix.ps1) |
| Linux | `.AppImage` | [`packaging/appimage/build_appimage.sh`](packaging/appimage/build_appimage.sh) |
| Linux | `.snap` | [`packaging/snap/snapcraft.yaml`](packaging/snap/snapcraft.yaml) |
| Ubuntu Touch | `.click` | [`packaging/ubuntu-touch/clickable.yaml`](packaging/ubuntu-touch/clickable.yaml) |
| macOS | `.dmg` | [`packaging/macos/build_dmg.sh`](packaging/macos/build_dmg.sh) |
| Android | `.apk` / `.aab` | [`packaging/android/README.md`](packaging/android/README.md) |

Full prerequisites are listed in [BUILD.md](BUILD.md).

---

## 🔒 Privacy

KVPlayer is designed to be completely private and offline-first:

- **No mandatory account**
- **No telemetry or analytics**
- **No advertisements or tracking**
- **Local-only library indexing**
- **Strict URL scheme validation** for external streams and imported M3U playlists

Read the full [Privacy Policy](Privacy%20Policy.md).

---

## 🤝 Contributing & Changelog

- Contributions are welcome — see [CONTRIBUTING.md](CONTRIBUTING.md).
- Release notes — see [CHANGELOG.md](CHANGELOG.md).

## 📜 License

MIT License © 2025 [Rahul Kuzur](https://github.com/rahulkuzur3) — see [LICENSE](LICENSE).
