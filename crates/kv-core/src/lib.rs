//! Core domain types, commands, events, errors, and utilities for KVPlayer 3.0.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use thiserror::Error;

/// Supported video file extensions (lowercase, without leading dot).
pub const VIDEO_EXTENSIONS: &[&str] = &[
    "mp4", "mkv", "avi", "mov", "webm", "flv", "wmv", "m4v", "ts", "mts", "m2ts", "mpg", "mpeg",
    "ogv", "3gp",
];

/// Supported audio file extensions (lowercase, without leading dot).
pub const AUDIO_EXTENSIONS: &[&str] = &[
    "mp3", "flac", "wav", "aac", "ogg", "opus", "m4a", "wma", "alac", "aiff", "ape",
];

/// Supported subtitle file extensions (lowercase, without leading dot).
pub const SUBTITLE_EXTENSIONS: &[&str] = &["srt", "ass", "ssa", "vtt"];

/// Supported playlist file extensions (lowercase, without leading dot).
pub const PLAYLIST_EXTENSIONS: &[&str] = &["m3u", "m3u8"];

/// Allowed network streaming URL schemes.
pub const ALLOWED_STREAM_SCHEMES: &[&str] = &["http", "https", "rtsp", "rtmp", "rtmps"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MediaKind {
    Video,
    Audio,
    Stream,
    Unknown,
}

impl MediaKind {
    pub fn from_source(source: &str) -> Self {
        if is_stream_url(source) {
            return Self::Stream;
        }
        let ext = Path::new(source)
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase());

        match ext.as_deref() {
            Some(e) if VIDEO_EXTENSIONS.contains(&e) => Self::Video,
            Some(e) if AUDIO_EXTENSIONS.contains(&e) => Self::Audio,
            _ => Self::Unknown,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MediaItem {
    pub source: String,
    pub title: String,
    pub kind: MediaKind,
    pub duration_secs: f64,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub file_size_bytes: Option<u64>,
}

impl MediaItem {
    pub fn from_path(path: impl Into<PathBuf>) -> Self {
        let p = path.into();
        let source = p.to_string_lossy().into_owned();
        let title = p
            .file_stem()
            .or_else(|| p.file_name())
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Untitled".to_string());
        let kind = MediaKind::from_source(&source);
        let file_size_bytes = std::fs::metadata(&p).ok().map(|m| m.len());
        Self {
            source,
            title,
            kind,
            duration_secs: 0.0,
            artist: None,
            album: None,
            file_size_bytes,
        }
    }

    pub fn from_url(url: impl Into<String>) -> Result<Self, PlayerError> {
        let url_str = validate_stream_url(&url.into())?;
        let title = url_str
            .rsplit('/')
            .next()
            .filter(|s| !s.is_empty())
            .unwrap_or(&url_str)
            .to_string();
        Ok(Self {
            source: url_str,
            title,
            kind: MediaKind::Stream,
            duration_secs: 0.0,
            artist: None,
            album: None,
            file_size_bytes: None,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum PlaybackState {
    #[default]
    Idle,
    Loading,
    Playing,
    Paused,
    Ended,
    Error,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum AspectRatio {
    #[default]
    Auto,
    Ratio16x9,
    Ratio4x3,
    Ratio21x9,
    Ratio1x1,
    Stretch,
}

impl AspectRatio {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Auto => "Auto",
            Self::Ratio16x9 => "16:9",
            Self::Ratio4x3 => "4:3",
            Self::Ratio21x9 => "21:9",
            Self::Ratio1x1 => "1:1",
            Self::Stretch => "Stretch",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Auto => Self::Ratio16x9,
            Self::Ratio16x9 => Self::Ratio4x3,
            Self::Ratio4x3 => Self::Ratio21x9,
            Self::Ratio21x9 => Self::Ratio1x1,
            Self::Ratio1x1 => Self::Stretch,
            Self::Stretch => Self::Auto,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Rotation {
    #[default]
    Deg0,
    Deg90,
    Deg180,
    Deg270,
}

impl Rotation {
    pub fn degrees(self) -> u16 {
        match self {
            Self::Deg0 => 0,
            Self::Deg90 => 90,
            Self::Deg180 => 180,
            Self::Deg270 => 270,
        }
    }

    pub fn rotate_cw(self) -> Self {
        match self {
            Self::Deg0 => Self::Deg90,
            Self::Deg90 => Self::Deg180,
            Self::Deg180 => Self::Deg270,
            Self::Deg270 => Self::Deg0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SeekRequest {
    /// Normalized position in `0.0..=1.0`.
    Absolute(f64),
    /// Relative offset in seconds (positive or negative).
    Relative(f64),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TrackInfo {
    pub stream_index: usize,
    pub language: Option<String>,
    pub title: Option<String>,
    pub codec: String,
    pub channels: Option<u16>,
    pub sample_rate: Option<u32>,
}

impl TrackInfo {
    pub fn display_label(&self) -> String {
        let mut parts = Vec::new();
        if let Some(ref title) = self.title {
            if !title.is_empty() {
                parts.push(title.clone());
            }
        }
        if let Some(ref lang) = self.language {
            if !lang.is_empty() {
                parts.push(lang.to_uppercase());
            }
        }
        parts.push(self.codec.to_uppercase());
        if let Some(ch) = self.channels {
            parts.push(format!("{ch}ch"));
        }
        parts.join(" · ")
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct MediaMetadata {
    pub source: String,
    pub format_name: String,
    pub duration_secs: f64,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub fps: Option<f64>,
    pub video_codec: Option<String>,
    pub audio_codec: Option<String>,
    pub bitrate_kbps: Option<u64>,
    pub audio_tracks: Vec<TrackInfo>,
    pub subtitle_tracks: Vec<TrackInfo>,
}

#[derive(Debug, Clone)]
pub enum PlayerCommand {
    Open(String),
    TogglePlayPause,
    Play,
    Pause,
    Stop,
    Seek(SeekRequest),
    SetVolume(f32),
    ToggleMute,
    SetSpeed(f32),
    SetAspectRatio(AspectRatio),
    RotateCw,
    StepFrame,
    SelectAudioTrack(usize),
    CaptureScreenshot(PathBuf),
}

#[derive(Debug, Clone)]
pub enum PlayerEvent {
    StateChanged(PlaybackState),
    MetadataLoaded(MediaMetadata),
    PositionUpdated { position_secs: f64, duration_secs: f64 },
    Error(String),
    ScreenshotSaved(PathBuf),
    Ended,
}

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum PlayerError {
    #[error("Invalid or unsupported URL: {0}")]
    InvalidUrl(String),
    #[error("Media file not found: {0}")]
    FileNotFound(String),
    #[error("Unsupported media format: {0}")]
    UnsupportedFormat(String),
    #[error("Audio output error: {0}")]
    AudioError(String),
    #[error("Playback error: {0}")]
    Playback(String),
    #[error("I/O error: {0}")]
    Io(String),
}

/// Checks whether `value` looks like a URL containing a scheme separator.
pub fn is_stream_url(value: &str) -> bool {
    let trimmed = value.trim();
    if let Some((scheme, rest)) = trimmed.split_once("://") {
        !scheme.is_empty()
            && !rest.is_empty()
            && scheme
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'+' || b == b'-' || b == b'.')
    } else {
        false
    }
}

/// Validates a streaming URL against allowed protocols and rejects control characters.
pub fn validate_stream_url(url: &str) -> Result<String, PlayerError> {
    let trimmed = url.trim();
    if trimmed.is_empty() || trimmed.bytes().any(|b| b < 0x20 || b == 0x7f) {
        return Err(PlayerError::InvalidUrl("URL is empty or contains control characters".into()));
    }
    let Some((scheme, rest)) = trimmed.split_once("://") else {
        return Err(PlayerError::InvalidUrl("Missing URL scheme (e.g. https://)".into()));
    };
    let scheme_lower = scheme.to_ascii_lowercase();
    if !ALLOWED_STREAM_SCHEMES.contains(&scheme_lower.as_str()) {
        return Err(PlayerError::InvalidUrl(format!(
            "Disallowed URL scheme '{scheme_lower}'. Allowed: {}",
            ALLOWED_STREAM_SCHEMES.join(", ")
        )));
    }
    if rest.is_empty() || rest.starts_with('/') {
        return Err(PlayerError::InvalidUrl("URL is missing a host".into()));
    }
    Ok(trimmed.to_string())
}

/// Formats seconds as `MM:SS` or `HH:MM:SS` when >= 1 hour.
pub fn format_timestamp(total_seconds: f64) -> String {
    let safe = if total_seconds.is_finite() && total_seconds >= 0.0 {
        total_seconds
    } else {
        0.0
    };
    let total = safe.floor() as u64;
    let hours = total / 3600;
    let minutes = (total % 3600) / 60;
    let seconds = total % 60;
    if hours > 0 {
        format!("{hours:02}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes:02}:{seconds:02}")
    }
}

/// Returns `true` if the path has a supported audio or video extension.
pub fn is_supported_media_path(path: &Path) -> bool {
    let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
        return false;
    };
    let ext = ext.to_ascii_lowercase();
    VIDEO_EXTENSIONS.contains(&ext.as_str()) || AUDIO_EXTENSIONS.contains(&ext.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_timestamp_handles_edge_cases() {
        assert_eq!(format_timestamp(0.0), "00:00");
        assert_eq!(format_timestamp(65.9), "01:05");
        assert_eq!(format_timestamp(3661.0), "01:01:01");
        assert_eq!(format_timestamp(-5.0), "00:00");
        assert_eq!(format_timestamp(f64::NAN), "00:00");
    }

    #[test]
    fn media_kind_detection() {
        assert_eq!(MediaKind::from_source("movie.MKV"), MediaKind::Video);
        assert_eq!(MediaKind::from_source("song.flac"), MediaKind::Audio);
        assert_eq!(MediaKind::from_source("https://example.com/live.m3u8"), MediaKind::Stream);
        assert_eq!(MediaKind::from_source("notes.txt"), MediaKind::Unknown);
    }

    #[test]
    fn stream_url_validation_blocks_unsafe_schemes() {
        assert!(validate_stream_url("https://example.com/video.mp4").is_ok());
        assert!(validate_stream_url("rtsp://cam.local/stream").is_ok());
        assert!(validate_stream_url("file:///etc/passwd").is_err());
        assert!(validate_stream_url("javascript:alert(1)").is_err());
        assert!(validate_stream_url("https://example.com/\nheader").is_err());
    }

    #[test]
    fn aspect_and_rotation_cycle() {
        assert_eq!(AspectRatio::Auto.next(), AspectRatio::Ratio16x9);
        assert_eq!(AspectRatio::Stretch.next(), AspectRatio::Auto);
        assert_eq!(Rotation::Deg0.rotate_cw().degrees(), 90);
        assert_eq!(Rotation::Deg270.rotate_cw(), Rotation::Deg0);
    }
}
