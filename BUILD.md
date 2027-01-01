# Building & Packaging KVPlayer 3.0

## Prerequisites

- **Rust** (stable toolchain, 2021 edition)
- **Clang / libclang** (for `ffmpeg-next` bindgen)
- **FFmpeg development libraries** (`libavcodec`, `libavformat`, `libavutil`, `libswscale`, `libswresample`, `libavfilter`, `libavdevice`)
- **Platform audio/windowing libraries**:
  - **Linux**: `libasound2-dev`, `libfontconfig1-dev`, `libxkbcommon-dev`, `libwayland-dev`, `libgl1-mesa-dev`
  - **Windows**: `vcpkg install ffmpeg:x64-windows` + set `FFMPEG_DIR`
  - **macOS**: `brew install ffmpeg pkg-config`

## Packaging Targets

| Target | Format | Script / Manifest | Host Required |
| :--- | :--- | :--- | :--- |
| Windows | `.exe` | `cargo build --release -p kvplayer` | Windows |
| Windows | `.msix` | `packaging/windows/build_msix.ps1` + `AppxManifest.xml` | Windows SDK (`makeappx`) |
| Linux | `.AppImage` | `packaging/appimage/build_appimage.sh` | Linux + `appimagetool` |
| Linux | `.snap` | `packaging/snap/snapcraft.yaml` | Linux + `snapcraft` |
| Ubuntu Touch | `.click` | `packaging/ubuntu-touch/clickable.yaml` | Linux + `clickable` |
| macOS | `.dmg` | `packaging/macos/build_dmg.sh` | macOS (`hdiutil`) |
| Android | `.apk` / `.aab` | `packaging/android/README.md` | Android SDK/NDK + FFmpeg arm64 libs |

All targets are wired into [`.github/workflows/release.yml`](.github/workflows/release.yml).
