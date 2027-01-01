slint::include_modules!();

use kv_core::{
    format_timestamp, AspectRatio, MediaItem, MediaKind, PlaybackState, PlayerEvent, SeekRequest,
};
#[cfg(not(target_os = "android"))]
use kv_core::{AUDIO_EXTENSIONS, SUBTITLE_EXTENSIONS, VIDEO_EXTENSIONS};
use kv_engine::{EngineConfig, EngineObserver, PlaybackEngine, VideoFrame};
use kv_library::MediaLibrary;
use kv_platform::{config_dir, is_touch_platform, screenshots_dir};
use kv_playlist::Playlist;
use kv_settings::{AppSettings, ThemeMode};
use kv_subtitle::SubtitleTrack;
#[cfg(not(target_os = "android"))]
use rfd::FileDialog;
use slint::{Image, ModelRc, Rgb8Pixel, SharedPixelBuffer, VecModel, Weak};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const SPEED_STEPS: &[f32] = &[0.5, 0.75, 1.0, 1.25, 1.5, 2.0];
const ACCENT_PALETTE: &[(u8, u8, u8, &str)] = &[
    (0x3b, 0x82, 0xf6, "#3b82f6"),
    (0x8b, 0x5c, 0xf6, "#8b5cf6"),
    (0x10, 0xb9, 0x81, "#10b981"),
    (0xf5, 0x9e, 0x0b, "#f59e0b"),
    (0xf4, 0x3f, 0x5e, "#f43f5e"),
];

struct SlintObserver {
    ui: Weak<MainWindow>,
    subtitle: Arc<Mutex<Option<SubtitleTrack>>>,
}

impl EngineObserver for SlintObserver {
    fn on_frame(&self, frame: VideoFrame) {
        let ui_weak = self.ui.clone();
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(ui) = ui_weak.upgrade() {
                let mut buf = SharedPixelBuffer::<Rgb8Pixel>::new(frame.width, frame.height);
                let dst = buf.make_mut_bytes();
                if dst.len() == frame.data.len() {
                    dst.copy_from_slice(&frame.data);
                    ui.set_video_frame(Image::from_rgb8(buf));
                }
            }
        });
    }

    fn on_event(&self, event: PlayerEvent) {
        let ui_weak = self.ui.clone();
        let subtitle = self.subtitle.clone();
        let _ = slint::invoke_from_event_loop(move || {
            let Some(ui) = ui_weak.upgrade() else {
                return;
            };
            match event {
                PlayerEvent::StateChanged(state) => {
                    ui.set_is_playing(state == PlaybackState::Playing);
                }
                PlayerEvent::PositionUpdated {
                    position_secs,
                    duration_secs,
                } => {
                    let progress = if duration_secs > 0.0 {
                        (position_secs / duration_secs).clamp(0.0, 1.0) as f32
                    } else {
                        0.0
                    };
                    ui.set_progress(progress);
                    ui.set_time_display(
                        format!(
                            "{} / {}",
                            format_timestamp(position_secs),
                            format_timestamp(duration_secs)
                        )
                        .into(),
                    );
                    if let Ok(guard) = subtitle.lock() {
                        let text = guard
                            .as_ref()
                            .and_then(|t| t.active_text(position_secs))
                            .unwrap_or("");
                        ui.set_subtitle_text(text.into());
                    }
                }
                PlayerEvent::MetadataLoaded(meta) => {
                    let is_audio = meta.video_codec.is_none();
                    ui.set_is_audio_only(is_audio);
                    let res = match (meta.width, meta.height) {
                        (Some(w), Some(h)) => format!("{w}×{h}"),
                        _ => "Audio only".into(),
                    };
                    let info = format!(
                        "Container: {}\nResolution: {}\nVideo: {}\nAudio: {}\nAudio tracks: {}\nSubtitle tracks: {}\nDuration: {}",
                        meta.format_name,
                        res,
                        meta.video_codec.unwrap_or_else(|| "None".into()),
                        meta.audio_codec.unwrap_or_else(|| "None".into()),
                        meta.audio_tracks.len(),
                        meta.subtitle_tracks.len(),
                        format_timestamp(meta.duration_secs),
                    );
                    ui.set_media_info_text(info.into());
                }
                PlayerEvent::Error(msg) => {
                    ui.set_status_banner(msg.into());
                }
                PlayerEvent::ScreenshotSaved(path) => {
                    ui.set_status_banner(format!("Screenshot saved: {}", path.display()).into());
                }
                PlayerEvent::Ended => {
                    ui.set_is_playing(false);
                }
            }
        });
    }
}

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: slint::android::AndroidApp) {
    slint::android::init(app).expect("Failed to initialize Slint Android backend");
    let _ = run_app();
}

pub fn run_app() -> Result<(), slint::PlatformError> {
    let cfg_dir = config_dir();
    let settings_path = cfg_dir.join("settings.json");
    let library_path = cfg_dir.join("library.json");

    let settings = Arc::new(Mutex::new(AppSettings::load(&settings_path).unwrap_or_default()));
    let library = Arc::new(Mutex::new(MediaLibrary::load(&library_path).unwrap_or_default()));
    let playlist = Arc::new(Mutex::new(Playlist::new("Queue")));
    let subtitle: Arc<Mutex<Option<SubtitleTrack>>> = Arc::new(Mutex::new(None));
    let speed_idx = Arc::new(Mutex::new(2usize)); // 1.0x
    let aspect_state = Arc::new(Mutex::new(AspectRatio::Auto));

    let ui = MainWindow::new()?;
    ui.set_force_mobile(is_touch_platform());
    {
        let s = settings.lock().unwrap();
        ui.set_dark_mode(s.theme == ThemeMode::Dark);
        ui.set_volume(s.default_volume);
        let idx = ACCENT_PALETTE
            .iter()
            .position(|(_, _, _, hex)| hex.eq_ignore_ascii_case(&s.accent_hex))
            .unwrap_or(0);
        let (r, g, b, _) = ACCENT_PALETTE[idx];
        ui.set_accent_index(idx as i32);
        ui.set_accent(slint::Color::from_rgb_u8(r, g, b));
    }
    refresh_library_ui(&ui, &library.lock().unwrap());

    let observer = Arc::new(SlintObserver {
        ui: ui.as_weak(),
        subtitle: subtitle.clone(),
    });
    let engine_cfg = {
        let s = settings.lock().unwrap();
        EngineConfig {
            max_video_dimension: s.max_video_dimension,
            hardware_accel: s.hardware_accel,
        }
    };
    let engine = match PlaybackEngine::new(engine_cfg, observer) {
        Ok(eng) => Rc::new(RefCell::new(eng)),
        Err(e) => {
            ui.set_status_banner(format!("Engine init error: {e}").into());
            return ui.run();
        }
    };

    // Helper: open a MediaItem
    let open_item = {
        let engine = engine.clone();
        let ui_weak = ui.as_weak();
        let playlist = playlist.clone();
        let library = library.clone();
        let lib_path = library_path.clone();
        move |item: MediaItem, push_to_queue: bool| {
            {
                let mut pl = playlist.lock().unwrap();
                if push_to_queue {
                    pl.push(item.clone());
                    pl.current_index = Some(pl.items.len() - 1);
                }
            }
            {
                let mut lib = library.lock().unwrap();
                lib.record_played(&item.source);
                let _ = lib.save(&lib_path);
            }
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_has_media(true);
                ui.set_is_audio_only(item.kind == MediaKind::Audio);
                ui.set_now_playing_title(item.title.clone().into());
                ui.set_status_banner("".into());
                refresh_queue_ui(&ui, &playlist.lock().unwrap());
            }
            engine.borrow_mut().open(item.source);
        }
    };

    // Open media file
    {
        let open_item = open_item.clone();
        let ui_weak = ui.as_weak();
        ui.on_open_file_clicked(move || {
            #[cfg(not(target_os = "android"))]
            {
                let _ = &ui_weak;
                let mut exts: Vec<&str> = Vec::new();
                exts.extend_from_slice(VIDEO_EXTENSIONS);
                exts.extend_from_slice(AUDIO_EXTENSIONS);
                if let Some(path) = FileDialog::new()
                    .add_filter("Media Files", &exts)
                    .pick_file()
                {
                    open_item(MediaItem::from_path(path), true);
                }
            }
            #[cfg(target_os = "android")]
            {
                let _ = &open_item;
                if let Some(ui) = ui_weak.upgrade() {
                    ui.set_status_banner("Use Scan Library or grant storage access to open local media on Android.".into());
                }
            }
        });
    }

    // Open external subtitle
    {
        let subtitle = subtitle.clone();
        let ui_weak = ui.as_weak();
        ui.on_open_subtitle_clicked(move || {
            #[cfg(not(target_os = "android"))]
            if let Some(path) = FileDialog::new()
                .add_filter("Subtitles", SUBTITLE_EXTENSIONS)
                .pick_file()
            {
                match SubtitleTrack::load_from_path(&path) {
                    Ok(track) => {
                        *subtitle.lock().unwrap() = Some(track);
                        if let Some(ui) = ui_weak.upgrade() {
                            ui.set_status_banner("".into());
                        }
                    }
                    Err(e) => {
                        if let Some(ui) = ui_weak.upgrade() {
                            ui.set_status_banner(format!("Subtitle error: {e}").into());
                        }
                    }
                }
            }
            #[cfg(target_os = "android")]
            {
                let _ = &subtitle;
                if let Some(ui) = ui_weak.upgrade() {
                    ui.set_status_banner("External subtitle picker on Android is coming soon.".into());
                }
            }
        });
    }

    // Scan local folder into library
    {
        let library = library.clone();
        let lib_path = library_path.clone();
        let ui_weak = ui.as_weak();
        ui.on_scan_folder_clicked(move || {
            #[cfg(not(target_os = "android"))]
            let picked = FileDialog::new().pick_folder();
            #[cfg(target_os = "android")]
            let picked = Some(std::path::PathBuf::from("/sdcard/Movies"));
            if let Some(dir) = picked {
                let mut lib = library.lock().unwrap();
                match lib.scan_folder(&dir) {
                    Ok(added) => {
                        let _ = lib.save(&lib_path);
                        if let Some(ui) = ui_weak.upgrade() {
                            refresh_library_ui(&ui, &lib);
                            ui.set_library_summary(
                                format!("Indexed {} media files (+{added} new).", lib.items.len())
                                    .into(),
                            );
                        }
                    }
                    Err(e) => {
                        if let Some(ui) = ui_weak.upgrade() {
                            ui.set_status_banner(format!("Scan failed: {e}").into());
                        }
                    }
                }
            }
        });
    }

    // Play / Pause
    {
        let engine = engine.clone();
        ui.on_play_pause_clicked(move || {
            engine.borrow().toggle_play_pause();
        });
    }

    // Stop
    {
        let engine = engine.clone();
        ui.on_stop_clicked(move || {
            engine.borrow_mut().stop();
        });
    }

    // Prev / Next in Queue
    {
        let playlist = playlist.clone();
        let open_item = open_item.clone();
        ui.on_prev_clicked(move || {
            let item = playlist.lock().unwrap().prev_item().cloned();
            if let Some(it) = item {
                open_item(it, false);
            }
        });
    }
    {
        let playlist = playlist.clone();
        let open_item = open_item.clone();
        ui.on_next_clicked(move || {
            let item = playlist.lock().unwrap().next_item().cloned();
            if let Some(it) = item {
                open_item(it, false);
            }
        });
    }

    // Skip ±10s & frame step
    {
        let engine = engine.clone();
        ui.on_skip_back_clicked(move || {
            engine.borrow().seek(SeekRequest::Relative(-10.0));
        });
    }
    {
        let engine = engine.clone();
        ui.on_skip_forward_clicked(move || {
            engine.borrow().seek(SeekRequest::Relative(10.0));
        });
    }
    {
        let engine = engine.clone();
        ui.on_frame_step_clicked(move || {
            engine.borrow().step_frame();
        });
    }

    // Seekbar throttled
    {
        let engine = engine.clone();
        let last_seek = Arc::new(Mutex::new(Instant::now()));
        ui.on_seek_requested(move |progress| {
            let mut last = last_seek.lock().unwrap();
            if last.elapsed() > Duration::from_millis(80) {
                *last = Instant::now();
                engine
                    .borrow()
                    .seek(SeekRequest::Absolute(progress as f64));
            }
        });
    }

    // Volume & Mute
    {
        let engine = engine.clone();
        ui.on_volume_changed(move |v| {
            engine.borrow().set_volume(v);
        });
    }
    {
        let engine = engine.clone();
        let ui_weak = ui.as_weak();
        ui.on_mute_clicked(move || {
            let muted = engine.borrow().toggle_mute();
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_is_muted(muted);
            }
        });
    }

    // Speed cycle
    {
        let engine = engine.clone();
        let speed_idx = speed_idx.clone();
        let ui_weak = ui.as_weak();
        ui.on_speed_cycle_clicked(move || {
            let mut idx = speed_idx.lock().unwrap();
            *idx = (*idx + 1) % SPEED_STEPS.len();
            let spd = SPEED_STEPS[*idx];
            engine.borrow().set_speed(spd);
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_speed_label(format!("{spd:.2}×").into());
            }
        });
    }

    // Aspect cycle
    {
        let aspect_state = aspect_state.clone();
        let ui_weak = ui.as_weak();
        ui.on_aspect_cycle_clicked(move || {
            let mut asp = aspect_state.lock().unwrap();
            *asp = asp.next();
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_aspect_label(asp.label().into());
            }
        });
    }

    // Rotate 90° CW
    {
        let engine = engine.clone();
        ui.on_rotate_clicked(move || {
            engine.borrow().rotate_cw();
        });
    }

    // Screenshot (PPM)
    {
        let engine = engine.clone();
        ui.on_screenshot_clicked(move || {
            let ts = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);
            let out = screenshots_dir().join(format!("kvplayer-{ts}.ppm"));
            engine.borrow().request_screenshot(out);
        });
    }

    // Fullscreen
    {
        let ui_weak = ui.as_weak();
        ui.on_fullscreen_clicked(move || {
            if let Some(ui) = ui_weak.upgrade() {
                let fs = ui.window().is_fullscreen();
                ui.window().set_fullscreen(!fs);
            }
        });
    }

    // Theme toggle (persisted)
    {
        let settings = settings.clone();
        let settings_path = settings_path.clone();
        let ui_weak = ui.as_weak();
        ui.on_toggle_theme_clicked(move || {
            let mut s = settings.lock().unwrap();
            s.theme = match s.theme {
                ThemeMode::Dark => ThemeMode::Light,
                ThemeMode::Light => ThemeMode::Dark,
            };
            let _ = s.save(&settings_path);
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_dark_mode(s.theme == ThemeMode::Dark);
            }
        });
    }

    // Accent color picker (persisted)
    {
        let settings = settings.clone();
        let settings_path = settings_path.clone();
        let ui_weak = ui.as_weak();
        ui.on_accent_selected(move |idx| {
            let i = (idx.max(0) as usize).min(ACCENT_PALETTE.len() - 1);
            let (r, g, b, hex) = ACCENT_PALETTE[i];
            {
                let mut s = settings.lock().unwrap();
                s.accent_hex = hex.to_string();
                let _ = s.save(&settings_path);
            }
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_accent_index(i as i32);
                ui.set_accent(slint::Color::from_rgb_u8(r, g, b));
            }
        });
    }

    // Queue / Library clicks
    {
        let playlist = playlist.clone();
        let open_item = open_item.clone();
        ui.on_queue_item_clicked(move |idx| {
            let item = {
                let mut pl = playlist.lock().unwrap();
                let i = idx as usize;
                if i < pl.items.len() {
                    pl.current_index = Some(i);
                    Some(pl.items[i].clone())
                } else {
                    None
                }
            };
            if let Some(it) = item {
                open_item(it, false);
            }
        });
    }
    {
        let library = library.clone();
        let open_item = open_item.clone();
        let ui_weak = ui.as_weak();
        ui.on_library_item_clicked(move |idx| {
            let item = {
                let lib = library.lock().unwrap();
                lib.items.get(idx as usize).cloned()
            };
            if let Some(it) = item {
                open_item(it, true);
                if let Some(ui) = ui_weak.upgrade() {
                    ui.set_active_tab(0);
                }
            }
        });
    }

    // Dismiss banner
    {
        let ui_weak = ui.as_weak();
        ui.on_dismiss_banner_clicked(move || {
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_status_banner("".into());
            }
        });
    }

    // Keyboard shortcuts (returns true only when handled)
    {
        let engine = engine.clone();
        let ui_weak = ui.as_weak();
        ui.on_key_pressed(move |key| {
            let Some(ui) = ui_weak.upgrade() else {
                return false;
            };
            match key.as_str() {
                " " => {
                    engine.borrow().toggle_play_pause();
                    true
                }
                "d" | "D" => {
                    engine.borrow().seek(SeekRequest::Relative(10.0));
                    true
                }
                "a" | "A" => {
                    engine.borrow().seek(SeekRequest::Relative(-10.0));
                    true
                }
                "w" | "W" => {
                    let v = (ui.get_volume() + 0.05).min(1.0);
                    ui.set_volume(v);
                    engine.borrow().set_volume(v);
                    true
                }
                "s" | "S" => {
                    let v = (ui.get_volume() - 0.05).max(0.0);
                    ui.set_volume(v);
                    engine.borrow().set_volume(v);
                    true
                }
                "m" | "M" => {
                    let muted = engine.borrow().toggle_mute();
                    ui.set_is_muted(muted);
                    true
                }
                "f" | "F" => {
                    let fs = ui.window().is_fullscreen();
                    ui.window().set_fullscreen(!fs);
                    true
                }
                "p" | "P" => {
                    let ts = SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .map(|d| d.as_secs())
                        .unwrap_or(0);
                    let out = screenshots_dir().join(format!("kvplayer-{ts}.ppm"));
                    engine.borrow().request_screenshot(out);
                    true
                }
                _ => false,
            }
        });
    }

    ui.run()
}

fn refresh_queue_ui(ui: &MainWindow, playlist: &Playlist) {
    let entries: Vec<QueueEntry> = playlist
        .items
        .iter()
        .enumerate()
        .map(|(i, item)| QueueEntry {
            title: item.title.clone().into(),
            subtitle: format!("{:?}", item.kind).into(),
            active: playlist.current_index == Some(i),
        })
        .collect();
    ui.set_queue_items(ModelRc::from(Rc::new(VecModel::from(entries))));
}

fn refresh_library_ui(ui: &MainWindow, library: &MediaLibrary) {
    let entries: Vec<QueueEntry> = library
        .items
        .iter()
        .map(|item| QueueEntry {
            title: item.title.clone().into(),
            subtitle: item.source.clone().into(),
            active: false,
        })
        .collect();
    ui.set_library_items(ModelRc::from(Rc::new(VecModel::from(entries))));
    if !library.items.is_empty() {
        ui.set_library_summary(format!("{} media files indexed locally.", library.items.len()).into());
    }
}
