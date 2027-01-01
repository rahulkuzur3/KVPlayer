//! Local-first media library with scanning, search, favorites, recents, and resume positions.

use kv_core::{is_supported_media_path, MediaItem, MediaKind};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum LibraryError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Serialization error: {0}")]
    Json(#[from] serde_json::Error),
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MediaLibrary {
    pub watched_folders: Vec<String>,
    pub items: Vec<MediaItem>,
    pub favorites: HashSet<String>,
    pub recently_played: Vec<String>,
    /// Maps media source path/URL -> last playback position in seconds.
    pub resume_positions: HashMap<String, f64>,
}

impl MediaLibrary {
    pub fn load(path: &Path) -> Result<Self, LibraryError> {
        if !path.exists() {
            return Ok(Self::default());
        }
        let raw = std::fs::read_to_string(path)?;
        Ok(serde_json::from_str(&raw)?)
    }

    pub fn save(&self, path: &Path) -> Result<(), LibraryError> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, serde_json::to_string_pretty(self)?)?;
        Ok(())
    }

    /// Recursively scans `dir` for supported local media files, avoiding duplicates.
    pub fn scan_folder(&mut self, dir: &Path) -> Result<usize, LibraryError> {
        let dir_str = dir.to_string_lossy().into_owned();
        if !self.watched_folders.contains(&dir_str) {
            self.watched_folders.push(dir_str);
        }
        let existing: HashSet<String> = self.items.iter().map(|i| i.source.clone()).collect();
        let mut added = 0usize;
        let mut found = Vec::new();
        collect_media_recursive(dir, &mut found, 6);
        for item in found {
            if !existing.contains(&item.source) {
                self.items.push(item);
                added += 1;
            }
        }
        Ok(added)
    }

    pub fn search(&self, query: &str, kind_filter: Option<MediaKind>) -> Vec<&MediaItem> {
        let q = query.trim().to_ascii_lowercase();
        self.items
            .iter()
            .filter(|item| {
                let kind_ok = kind_filter.map_or(true, |k| item.kind == k);
                if !kind_ok {
                    return false;
                }
                if q.is_empty() {
                    return true;
                }
                item.title.to_ascii_lowercase().contains(&q)
                    || item.source.to_ascii_lowercase().contains(&q)
                    || item
                        .artist
                        .as_deref()
                        .map_or(false, |a| a.to_ascii_lowercase().contains(&q))
                    || item
                        .album
                        .as_deref()
                        .map_or(false, |a| a.to_ascii_lowercase().contains(&q))
            })
            .collect()
    }

    pub fn toggle_favorite(&mut self, source: &str) -> bool {
        if self.favorites.remove(source) {
            false
        } else {
            self.favorites.insert(source.to_string());
            true
        }
    }

    pub fn record_played(&mut self, source: &str) {
        self.recently_played.retain(|s| s != source);
        self.recently_played.insert(0, source.to_string());
        self.recently_played.truncate(50);
    }

    pub fn set_resume_position(&mut self, source: &str, position_secs: f64, duration_secs: f64) {
        // Clear resume marker when playback is near the beginning or end.
        if position_secs < 5.0 || (duration_secs > 10.0 && position_secs > duration_secs - 5.0) {
            self.resume_positions.remove(source);
        } else {
            self.resume_positions.insert(source.to_string(), position_secs);
        }
    }

    pub fn get_resume_position(&self, source: &str) -> Option<f64> {
        self.resume_positions.get(source).copied()
    }
}

fn collect_media_recursive(dir: &Path, out: &mut Vec<MediaItem>, max_depth: usize) {
    if max_depth == 0 {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
            if name.starts_with('.') {
                continue;
            }
        }
        if path.is_dir() {
            collect_media_recursive(&path, out, max_depth - 1);
        } else if is_supported_media_path(&path) {
            out.push(MediaItem::from_path(path));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn favorites_recents_and_resume_work() {
        let mut lib = MediaLibrary::default();
        lib.items.push(MediaItem::from_path("/media/Alpha.mkv"));
        lib.items.push(MediaItem::from_path("/media/Beta.flac"));

        assert_eq!(lib.search("beta", None).len(), 1);
        assert_eq!(lib.search("", Some(MediaKind::Video)).len(), 1);

        assert!(lib.toggle_favorite("/media/Alpha.mkv"));
        assert!(lib.favorites.contains("/media/Alpha.mkv"));
        assert!(!lib.toggle_favorite("/media/Alpha.mkv"));

        lib.record_played("/media/Alpha.mkv");
        lib.record_played("/media/Beta.flac");
        lib.record_played("/media/Alpha.mkv");
        assert_eq!(lib.recently_played[0], "/media/Alpha.mkv");
        assert_eq!(lib.recently_played.len(), 2);

        lib.set_resume_position("/media/Alpha.mkv", 42.0, 120.0);
        assert_eq!(lib.get_resume_position("/media/Alpha.mkv"), Some(42.0));
        lib.set_resume_position("/media/Alpha.mkv", 118.0, 120.0);
        assert_eq!(lib.get_resume_position("/media/Alpha.mkv"), None);
    }
}
