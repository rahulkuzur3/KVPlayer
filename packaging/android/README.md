# Android Packaging (`.apk` / `.aab`)

Building a native Android APK/AAB requires:

1. Android SDK + NDK (`ANDROID_HOME`, `ANDROID_NDK_HOME`)
2. Rust Android target: `rustup target add aarch64-linux-android`
3. FFmpeg prebuilt Android `.so` libraries (or cross-compiled via NDK)
4. `cargo-apk` (`cargo install cargo-apk`) or Gradle wrapper targeting Slint's Android backend (`slint/backend-android-activity-06`).

Example build command on a configured host or GitHub Actions runner:

```bash
export FFMPEG_DIR=/path/to/ffmpeg-android-arm64
cargo apk build --release -p kvplayer
```

Artifacts are output under `target/release/apk/`.
