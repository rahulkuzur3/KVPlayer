//! Queue and multi-playlist management with validated M3U/M3U8 import/export.

use kv_core::{is_stream_url, validate_stream_url, MediaItem, MediaKind};
use serde::{Deserialize, Serialize};
use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum PlaylistError {
    #[error("Playlist not found: {0}")]
    NotFound(String),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Serialization error: {0}")]
    Json(#[from] serde_json::Error),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum RepeatMode {
    #[default]
    Off,
    One,
    All,
}

impl RepeatMode {
    pub fn next(self) -> Self {
        match self {
            Self::Off => Self::All,
            Self::All => Self::One,
            Self::One => Self::Off,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Playlist {
    pub name: String,
    pub items: Vec<MediaItem>,
    pub current_index: Option<usize>,
    pub repeat: RepeatMode,
    pub shuffle: bool,
}

impl Playlist {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            items: Vec::new(),
            current_index: None,
            repeat: RepeatMode::Off,
            shuffle: false,
        }
    }

    pub fn push(&mut self, item: MediaItem) {
        self.items.push(item);
        if self.current_index.is_none() {
            self.current_index = Some(0);
        }
    }

    pub fn remove(&mut self, index: usize) -> Option<MediaItem> {
        if index >= self.items.len() {
            return None;
        }
        let removed = self.items.remove(index);
        self.current_index = if self.items.is_empty() {
            None
        } else {
            self.current_index.map(|cur| cur.min(self.items.len() - 1))
        };
        Some(removed)
    }

    pub fn clear(&mut self) {
        self.items.clear();
        self.current_index = None;
    }

    pub fn current(&self) -> Option<&MediaItem> {
        self.current_index.and_then(|i| self.items.get(i))
    }

    pub fn next_item(&mut self) -> Option<&MediaItem> {
        if self.items.is_empty() {
            return None;
        }
        let next_idx = match (self.current_index, self.repeat) {
            (Some(i), RepeatMode::One) => Some(i),
            (Some(i), RepeatMode::All) => Some((i + 1) % self.items.len()),
            (Some(i), RepeatMode::Off) if i + 1 < self.items.len() => Some(i + 1),
            (None, _) => Some(0),
            _ => None,
        };
        if let Some(idx) = next_idx {
            self.current_index = Some(idx);
            self.items.get(idx)
        } else {
            None
        }
    }

    pub fn prev_item(&mut self) -> Option<&MediaItem> {
        if self.items.is_empty() {
            return None;
        }
        let prev_idx = match self.current_index {
            Some(0) if self.repeat == RepeatMode::All => self.items.len() - 1,
            Some(0) => 0,
            Some(i) => i - 1,
            None => 0,
        };
        self.current_index = Some(prev_idx);
        self.items.get(prev_idx)
    }

    /// Parses an M3U/M3U8 string while validating stream URLs and skipping malformed entries.
    pub fn from_m3u(name: impl Into<String>, content: &str) -> Self {
        let mut playlist = Self::new(name);
        let mut pending_title: Option<String> = None;
        let mut pending_duration = 0.0_f64;

        for raw in content.lines() {
            let line = raw.trim().strip_prefix('\u{feff}').unwrap_or(raw.trim());
            if line.is_empty() {
                continue;
            }
            if let Some(extinf) = line.strip_prefix("#EXTINF:") {
                let mut parts = extinf.splitn(2, ',');
                if let Some(dur_str) = parts.next() {
                    if let Ok(d) = dur_str.trim().parse::<f64>() {
                        pending_duration = d.max(0.0);
                    }
                }
                pending_title = parts
                    .next()
                    .map(|t| t.trim().to_string())
                    .filter(|t| !t.is_empty());
                continue;
            }
            if line.starts_with('#') {
                continue;
            }

            let entry = if is_stream_url(line) {
                match validate_stream_url(line) {
                    Ok(valid_url) => Some(MediaItem {
                        source: valid_url.clone(),
                        title: pending_title
                            .take()
                            .unwrap_or_else(|| valid_url.clone()),
                        kind: MediaKind::Stream,
                        duration_secs: pending_duration,
                        artist: None,
                        album: None,
                        file_size_bytes: None,
                    }),
                    Err(_) => None, // Skip disallowed URL schemes (e.g. javascript:, file://)
                }
            } else {
                let mut item = MediaItem::from_path(line);
                if let Some(title) = pending_title.take() {
                    item.title = title;
                }
                if pending_duration > 0.0 {
                    item.duration_secs = pending_duration;
                }
                Some(item)
            };

            pending_duration = 0.0;
            if let Some(item) = entry {
                playlist.push(item);
            }
        }

        playlist
    }

    /// Exports playlist to standard `#EXTM3U` format.
    pub fn to_m3u(&self) -> String {
        let mut out = String::from("#EXTM3U\n");
        for item in &self.items {
            let dur = if item.duration_secs > 0.0 {
                item.duration_secs.round() as i64
            } else {
                -1
            };
            out.push_str(&format!("#EXTINF:{dur},{}\n{}\n", item.title, item.source));
        }
        out
    }

    pub fn load_m3u_file(path: &Path) -> Result<Self, PlaylistError> {
        let name = path
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Imported".to_string());
        let content = std::fs::read_to_string(path)?;
        Ok(Self::from_m3u(name, &content))
    }

    pub fn save_m3u_file(&self, path: &Path) -> Result<(), PlaylistError> {
        std::fs::write(path, self.to_m3u())?;
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PlaylistStore {
    pub playlists: Vec<Playlist>,
}

impl PlaylistStore {
    pub fn load(path: &Path) -> Result<Self, PlaylistError> {
        if !path.exists() {
            return Ok(Self {
                playlists: vec![Playlist::new("Queue")],
            });
        }
        let raw = std::fs::read_to_string(path)?;
        Ok(serde_json::from_str(&raw)?)
    }

    pub fn save(&self, path: &Path) -> Result<(), PlaylistError> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(self)?;
        std::fs::write(path, json)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn m3u_roundtrip_and_security_filter() {
        let m3u = "#EXTM3U\n#EXTINF:120,Safe Stream\nhttps://example.com/a.m3u8\n#EXTINF:10,Bad\nfile:///etc/passwd\n#EXTINF:45,Local Clip\nvideos/clip.mp4\n";
        let pl = Playlist::from_m3u("Test", m3u);
        assert_eq!(pl.items.len(), 2);
        assert_eq!(pl.items[0].title, "Safe Stream");
        assert_eq!(pl.items[1].title, "Local Clip");
        let exported = pl.to_m3u();
        assert!(exported.starts_with("#EXTM3U\n"));
        assert!(exported.contains("https://example.com/a.m3u8"));
        assert!(!exported.contains("file:///etc/passwd"));
    }

    #[test]
    fn next_and_prev_navigation() {
        let mut pl = Playlist::new("Nav");
        pl.push(MediaItem::from_path("a.mp4"));
        pl.push(MediaItem::from_path("b.mp4"));
        assert_eq!(pl.current().unwrap().title, "a");
        assert_eq!(pl.next_item().unwrap().title, "b");
        assert!(pl.next_item().is_none());
        pl.repeat = RepeatMode::All;
        assert_eq!(pl.next_item().unwrap().title, "a");
        assert_eq!(pl.prev_item().unwrap().title, "b");
    }
}
