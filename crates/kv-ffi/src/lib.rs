//! C ABI bridge exposing KVPlayer 3.0.2 Rust core crates to Flutter (`dart:ffi`).
//!
//! Every function returning `*mut c_char` allocates a NUL-terminated UTF-8 string
//! that the caller MUST release via [`kv_free_string`].

use kv_core::{format_timestamp, validate_stream_url};
use kv_library::MediaLibrary;
use kv_platform::{config_dir, platform_name};
use kv_playlist::Playlist;
use kv_settings::AppSettings;
use kv_subtitle::SubtitleTrack;
use serde::Serialize;
use std::ffi::{CStr, CString};
use std::os::raw::c_char;
use std::path::Path;

#[derive(Serialize)]
struct UrlCheckResult {
    ok: bool,
    url: Option<String>,
    error: Option<String>,
}

#[derive(Serialize)]
struct SubtitleCueDto {
    start_secs: f64,
    end_secs: f64,
    text: String,
}

fn to_c_string(s: String) -> *mut c_char {
    CString::new(s)
        .unwrap_or_else(|_| CString::new("").unwrap())
        .into_raw()
}

unsafe fn from_c_str<'a>(ptr: *const c_char) -> Option<&'a str> {
    if ptr.is_null() {
        return None;
    }
    CStr::from_ptr(ptr).to_str().ok()
}

/// Returns the KVPlayer core version string (e.g. `"3.0.2"`).
#[no_mangle]
pub extern "C" fn kv_version() -> *mut c_char {
    to_c_string(env!("CARGO_PKG_VERSION").to_string())
}

/// Returns the current platform identifier (`"windows"`, `"linux"`, `"macos"`, `"android"`).
#[no_mangle]
pub extern "C" fn kv_platform_name() -> *mut c_char {
    to_c_string(platform_name().to_string())
}

/// Returns the OS-appropriate config directory path.
#[no_mangle]
pub extern "C" fn kv_config_dir() -> *mut c_char {
    to_c_string(config_dir().to_string_lossy().into_owned())
}

/// Formats seconds as `MM:SS` or `HH:MM:SS`.
#[no_mangle]
pub extern "C" fn kv_format_timestamp(seconds: f64) -> *mut c_char {
    to_c_string(format_timestamp(seconds))
}

/// Validates a streaming URL against allowed schemes and returns JSON.
///
/// # Safety
/// `url` must be a valid NUL-terminated UTF-8 C string or null.
#[no_mangle]
pub unsafe extern "C" fn kv_validate_stream_url(url: *const c_char) -> *mut c_char {
    let result = match from_c_str(url) {
        Some(raw) => match validate_stream_url(raw) {
            Ok(valid) => UrlCheckResult {
                ok: true,
                url: Some(valid),
                error: None,
            },
            Err(e) => UrlCheckResult {
                ok: false,
                url: None,
                error: Some(e.to_string()),
            },
        },
        None => UrlCheckResult {
            ok: false,
            url: None,
            error: Some("Null or invalid UTF-8 URL".into()),
        },
    };
    to_c_string(serde_json::to_string(&result).unwrap_or_else(|_| "{}".into()))
}

/// Parses an SRT, VTT, or ASS/SSA subtitle string and returns a JSON array of cues.
///
/// # Safety
/// `format` and `content` must be valid NUL-terminated UTF-8 C strings or null.
#[no_mangle]
pub unsafe extern "C" fn kv_parse_subtitle(
    format: *const c_char,
    content: *const c_char,
) -> *mut c_char {
    let (Some(fmt), Some(body)) = (from_c_str(format), from_c_str(content)) else {
        return to_c_string("[]".into());
    };
    let track = match fmt.to_ascii_lowercase().as_str() {
        "srt" => SubtitleTrack::parse_srt(body),
        "vtt" => SubtitleTrack::parse_vtt(body),
        "ass" | "ssa" => SubtitleTrack::parse_ass(body),
        _ => SubtitleTrack::default(),
    };
    let dtos: Vec<SubtitleCueDto> = track
        .cues
        .into_iter()
        .map(|c| SubtitleCueDto {
            start_secs: c.start_secs,
            end_secs: c.end_secs,
            text: c.text,
        })
        .collect();
    to_c_string(serde_json::to_string(&dtos).unwrap_or_else(|_| "[]".into()))
}

/// Parses an M3U/M3U8 playlist string with stream URL validation and returns JSON.
///
/// # Safety
/// `name` and `content` must be valid NUL-terminated UTF-8 C strings or null.
#[no_mangle]
pub unsafe extern "C" fn kv_parse_m3u(
    name: *const c_char,
    content: *const c_char,
) -> *mut c_char {
    let Some(body) = from_c_str(content) else {
        return to_c_string("{}".into());
    };
    let title = from_c_str(name).unwrap_or("Imported");
    let playlist = Playlist::from_m3u(title, body);
    to_c_string(serde_json::to_string(&playlist).unwrap_or_else(|_| "{}".into()))
}

/// Recursively scans a local folder for supported media files and returns JSON array of items.
///
/// # Safety
/// `dir_path` must be a valid NUL-terminated UTF-8 C string or null.
#[no_mangle]
pub unsafe extern "C" fn kv_scan_folder(dir_path: *const c_char) -> *mut c_char {
    let Some(dir) = from_c_str(dir_path) else {
        return to_c_string("[]".into());
    };
    let mut lib = MediaLibrary::default();
    let _ = lib.scan_folder(Path::new(dir));
    to_c_string(serde_json::to_string(&lib.items).unwrap_or_else(|_| "[]".into()))
}

/// Loads settings from `path` (or returns defaults) as JSON.
///
/// # Safety
/// `path` must be a valid NUL-terminated UTF-8 C string or null.
#[no_mangle]
pub unsafe extern "C" fn kv_load_settings(path: *const c_char) -> *mut c_char {
    let settings = from_c_str(path)
        .and_then(|p| AppSettings::load(Path::new(p)).ok())
        .unwrap_or_default();
    to_c_string(serde_json::to_string(&settings).unwrap_or_else(|_| "{}".into()))
}

/// Saves JSON settings to `path`. Returns `0` on success, `-1` on error.
///
/// # Safety
/// `path` and `json` must be valid NUL-terminated UTF-8 C strings.
#[no_mangle]
pub unsafe extern "C" fn kv_save_settings(path: *const c_char, json: *const c_char) -> i32 {
    let (Some(p), Some(raw)) = (from_c_str(path), from_c_str(json)) else {
        return -1;
    };
    let Ok(mut settings) = serde_json::from_str::<AppSettings>(raw) else {
        return -1;
    };
    settings.migrate();
    if settings.save(Path::new(p)).is_ok() {
        0
    } else {
        -1
    }
}

/// Frees a string returned by any `kv_*` function.
///
/// # Safety
/// `ptr` must have been returned by this library or be null.
#[no_mangle]
pub unsafe extern "C" fn kv_free_string(ptr: *mut c_char) {
    if !ptr.is_null() {
        let _ = CString::from_raw(ptr);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    unsafe fn take_str(ptr: *mut c_char) -> String {
        assert!(!ptr.is_null());
        let s = CStr::from_ptr(ptr).to_string_lossy().into_owned();
        kv_free_string(ptr);
        s
    }

    #[test]
    fn version_and_timestamp_roundtrip() {
        unsafe {
            assert_eq!(take_str(kv_version()), env!("CARGO_PKG_VERSION"));
            assert_eq!(take_str(kv_format_timestamp(125.0)), "02:05");
        }
    }

    #[test]
    fn url_validation_and_subtitle_parse() {
        unsafe {
            let good = CString::new("https://example.com/v.mp4").unwrap();
            let bad = CString::new("javascript:alert(1)").unwrap();
            assert!(take_str(kv_validate_stream_url(good.as_ptr())).contains("\"ok\":true"));
            assert!(take_str(kv_validate_stream_url(bad.as_ptr())).contains("\"ok\":false"));

            let fmt = CString::new("srt").unwrap();
            let body = CString::new("1\n00:00:01,000 --> 00:00:02,000\nHello\n").unwrap();
            let out = take_str(kv_parse_subtitle(fmt.as_ptr(), body.as_ptr()));
            assert!(out.contains("Hello"));
        }
    }

    #[test]
    fn m3u_filters_unsafe_entries() {
        unsafe {
            let name = CString::new("Mix").unwrap();
            let m3u = CString::new("#EXTM3U\n#EXTINF:10,Bad\nfile:///etc/passwd\n#EXTINF:20,Good\nhttps://example.com/a.mp3\n").unwrap();
            let out = take_str(kv_parse_m3u(name.as_ptr(), m3u.as_ptr()));
            assert!(out.contains("Good"));
            assert!(!out.contains("/etc/passwd"));
        }
    }
}
