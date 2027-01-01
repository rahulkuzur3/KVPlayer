//! Versioned application settings with backward-compatible defaults.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;
use thiserror::Error;

pub const CURRENT_SETTINGS_VERSION: u32 = 3;

#[derive(Debug, Error)]
pub enum SettingsError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ThemeMode {
    #[default]
    Dark,
    Light,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    pub version: u32,
    pub theme: ThemeMode,
    pub accent_hex: String,
    pub default_volume: f32,
    pub playback_speed: f32,
    pub hardware_accel: bool,
    pub resume_playback: bool,
    pub max_video_dimension: u32,
    pub auto_load_subtitles: bool,
    pub subtitle_font_size: u16,
    pub keybindings: BTreeMap<String, String>,
}

impl Default for AppSettings {
    fn default() -> Self {
        let mut keybindings = BTreeMap::new();
        keybindings.insert("play_pause".into(), "Space".into());
        keybindings.insert("seek_back".into(), "A".into());
        keybindings.insert("seek_forward".into(), "D".into());
        keybindings.insert("volume_up".into(), "W".into());
        keybindings.insert("volume_down".into(), "S".into());
        keybindings.insert("mute".into(), "M".into());
        keybindings.insert("fullscreen".into(), "F".into());
        keybindings.insert("screenshot".into(), "P".into());
        Self {
            version: CURRENT_SETTINGS_VERSION,
            theme: ThemeMode::Dark,
            accent_hex: "#2563EB".into(),
            default_volume: 0.8,
            playback_speed: 1.0,
            hardware_accel: true,
            resume_playback: true,
            max_video_dimension: 3840,
            auto_load_subtitles: true,
            subtitle_font_size: 20,
            keybindings,
        }
    }
}

impl AppSettings {
    pub fn load(path: &Path) -> Result<Self, SettingsError> {
        if !path.exists() {
            return Ok(Self::default());
        }
        let raw = std::fs::read_to_string(path)?;
        let mut settings: Self = serde_json::from_str(&raw)?;
        settings.migrate();
        Ok(settings)
    }

    pub fn save(&self, path: &Path) -> Result<(), SettingsError> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, serde_json::to_string_pretty(self)?)?;
        Ok(())
    }

    pub fn migrate(&mut self) {
        self.default_volume = self.default_volume.clamp(0.0, 1.0);
        self.playback_speed = self.playback_speed.clamp(0.25, 4.0);
        if self.max_video_dimension < 640 {
            self.max_video_dimension = 3840;
        }
        self.version = CURRENT_SETTINGS_VERSION;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrates_legacy_partial_json() {
        let legacy = r#"{"default_volume": 1.5, "theme": "Light"}"#;
        let mut s: AppSettings = serde_json::from_str(legacy).unwrap();
        s.migrate();
        assert_eq!(s.version, CURRENT_SETTINGS_VERSION);
        assert_eq!(s.theme, ThemeMode::Light);
        assert_eq!(s.default_volume, 1.0);
        assert!(s.hardware_accel);
    }
}
