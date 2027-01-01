//! Platform abstraction layer for Windows, Linux, macOS, Android, and Ubuntu Touch.

use std::path::PathBuf;

/// Returns the user-local configuration directory for KVPlayer without external dependencies.
pub fn config_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        if let Some(appdata) = std::env::var_os("APPDATA") {
            return PathBuf::from(appdata).join("KVPlayer");
        }
    }
    #[cfg(target_os = "macos")]
    {
        if let Some(home) = std::env::var_os("HOME") {
            return PathBuf::from(home)
                .join("Library")
                .join("Application Support")
                .join("KVPlayer");
        }
    }
    #[cfg(target_os = "android")]
    {
        if let Some(home) = std::env::var_os("HOME") {
            return PathBuf::from(home).join(".config").join("kvplayer");
        }
    }
    if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME") {
        return PathBuf::from(xdg).join("kvplayer");
    }
    if let Some(home) = std::env::var_os("HOME") {
        return PathBuf::from(home).join(".config").join("kvplayer");
    }
    PathBuf::from(".kvplayer")
}

/// Returns the default directory for saving captured screenshots.
pub fn screenshots_dir() -> PathBuf {
    if let Some(home) = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")) {
        return PathBuf::from(home).join("Pictures").join("KVPlayer");
    }
    PathBuf::from("screenshots")
}

/// Platform identifier string used in diagnostics and settings.
pub const fn platform_name() -> &'static str {
    if cfg!(target_os = "windows") {
        "windows"
    } else if cfg!(target_os = "android") {
        "android"
    } else if cfg!(target_os = "macos") {
        "macos"
    } else if cfg!(target_os = "linux") {
        "linux"
    } else {
        "unknown"
    }
}

/// Whether the current runtime is a mobile/touch platform (Android, Ubuntu Touch, or override).
pub fn is_touch_platform() -> bool {
    if cfg!(target_os = "android") {
        return true;
    }
    if std::env::var("KVPLAYER_MOBILE").map(|v| v == "1" || v.eq_ignore_ascii_case("true")).unwrap_or(false) {
        return true;
    }
    std::env::var_os("UBUNTU_APP_LAUNCH_ARCH").is_some()
        || std::env::var("APP_ID").map(|id| id.contains("kvplayer.rahulkuzur")).unwrap_or(false)
}

/// Trait for platform-specific screensaver / sleep inhibition during active playback.
pub trait SleepInhibitor: Send + Sync {
    fn set_inhibited(&self, active: bool);
}

/// Default no-op inhibitor; OS-specific implementations plug in per target.
pub struct NoopSleepInhibitor;

impl SleepInhibitor for NoopSleepInhibitor {
    fn set_inhibited(&self, _active: bool) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_dir_is_non_empty() {
        assert!(!config_dir().as_os_str().is_empty());
        assert!(!screenshots_dir().as_os_str().is_empty());
    }
}
