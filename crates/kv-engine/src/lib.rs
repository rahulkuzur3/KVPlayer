//! Modular FFmpeg + Rodio playback engine for KVPlayer 3.0.
//!
//! Key improvements over KVPlayer 2.x:
//! - Deterministic shutdown by joining decode & presenter threads (no sleep races).
//! - Audio-only duration & seeking (falls back from video -> audio -> container duration).
//! - Resilient packet decoding (skips corrupted packets instead of aborting playback).
//! - Proper `send_eof()` draining at end of stream.
//! - Reusable audio resample frame buffer.
//! - Supports speed control, mute, rotation, frame stepping, multi-audio track selection,
//!   screenshot capture (PPM), and structured metadata/error callbacks.

use ffmpeg_next as ffmpeg;
use kv_core::{
    MediaMetadata, PlaybackState, PlayerError, PlayerEvent, Rotation, SeekRequest, TrackInfo,
};
use rodio::{OutputStream, Sink, Source};
use std::collections::VecDeque;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

const OUTPUT_SAMPLE_RATE: u32 = 44_100;
const OUTPUT_CHANNELS: u16 = 2;
const SAMPLES_PER_SEC: f64 = (OUTPUT_SAMPLE_RATE * OUTPUT_CHANNELS as u32) as f64;
const AUDIO_PREBUFFER_SAMPLES: usize = 4_000;
const AUDIO_MAX_BUFFER_SAMPLES: usize = 88_200;
const VIDEO_QUEUE_CAPACITY: usize = 12;

/// Decoded RGB24 video frame ready for UI presentation.
#[derive(Clone)]
pub struct VideoFrame {
    pub width: u32,
    pub height: u32,
    pub pts_secs: f64,
    pub data: Vec<u8>,
}

/// Callback sink implemented by the UI layer to receive frames and events.
pub trait EngineObserver: Send + Sync + 'static {
    fn on_frame(&self, frame: VideoFrame);
    fn on_event(&self, event: PlayerEvent);
}

#[derive(Clone)]
pub struct EngineConfig {
    pub max_video_dimension: u32,
    pub hardware_accel: bool,
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            max_video_dimension: 3840,
            hardware_accel: true,
        }
    }
}

struct SharedState {
    is_playing: AtomicBool,
    is_muted: AtomicBool,
    should_stop: AtomicBool,
    volume: AtomicU32, // 0..=100
    speed_bits: AtomicU32,
    rotation: Mutex<Rotation>,
    seek_target: Mutex<Option<SeekRequest>>,
    step_frame_once: AtomicBool,
    selected_audio_stream: AtomicUsize, // usize::MAX = auto
    screenshot_request: Mutex<Option<PathBuf>>,
    current_time: Mutex<f64>,
    duration_secs: Mutex<f64>,
    samples_played: AtomicU64,
    start_time: Mutex<Instant>,
    paused_duration: Mutex<Duration>,
    is_prebuffered: AtomicBool,
    state_condvar: (Mutex<bool>, Condvar),
}

impl SharedState {
    fn new() -> Self {
        Self {
            is_playing: AtomicBool::new(false),
            is_muted: AtomicBool::new(false),
            should_stop: AtomicBool::new(false),
            volume: AtomicU32::new(80),
            speed_bits: AtomicU32::new(1.0_f32.to_bits()),
            rotation: Mutex::new(Rotation::Deg0),
            seek_target: Mutex::new(None),
            step_frame_once: AtomicBool::new(false),
            selected_audio_stream: AtomicUsize::new(usize::MAX),
            screenshot_request: Mutex::new(None),
            current_time: Mutex::new(0.0),
            duration_secs: Mutex::new(0.0),
            samples_played: AtomicU64::new(0),
            start_time: Mutex::new(Instant::now()),
            paused_duration: Mutex::new(Duration::ZERO),
            is_prebuffered: AtomicBool::new(false),
            state_condvar: (Mutex::new(false), Condvar::new()),
        }
    }

    fn speed(&self) -> f64 {
        let s = f32::from_bits(self.speed_bits.load(Ordering::Relaxed));
        s.clamp(0.25, 4.0) as f64
    }

    fn notify_state(&self, playing: bool) {
        let (lock, cvar) = &self.state_condvar;
        if let Ok(mut guard) = lock.lock() {
            *guard = playing;
        }
        cvar.notify_all();
    }
}

struct AudioBufferSource {
    buffer: Arc<Mutex<VecDeque<i16>>>,
    shared: Arc<SharedState>,
}

impl Iterator for AudioBufferSource {
    type Item = i16;

    fn next(&mut self) -> Option<Self::Item> {
        if !self.shared.is_playing.load(Ordering::SeqCst) {
            return Some(0);
        }

        let Ok(mut guard) = self.buffer.lock() else {
            return Some(0);
        };

        if !self.shared.is_prebuffered.load(Ordering::Relaxed) {
            if guard.len() >= AUDIO_PREBUFFER_SAMPLES {
                self.shared.is_prebuffered.store(true, Ordering::Relaxed);
            } else {
                return Some(0);
            }
        }

        if let Some(sample) = guard.pop_front() {
            self.shared.samples_played.fetch_add(1, Ordering::Relaxed);
            if self.shared.is_muted.load(Ordering::Relaxed) {
                return Some(0);
            }
            let vol = self.shared.volume.load(Ordering::Relaxed) as f32 / 100.0;
            Some(((sample as f32) * vol).clamp(i16::MIN as f32, i16::MAX as f32) as i16)
        } else {
            self.shared.is_prebuffered.store(false, Ordering::Relaxed);
            Some(0)
        }
    }
}

impl Source for AudioBufferSource {
    fn current_frame_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> u16 {
        OUTPUT_CHANNELS
    }
    fn sample_rate(&self) -> u32 {
        OUTPUT_SAMPLE_RATE
    }
    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

/// High-level playback engine owned by the application shell.
pub struct PlaybackEngine {
    shared: Arc<SharedState>,
    audio_queue: Arc<Mutex<VecDeque<i16>>>,
    config: EngineConfig,
    observer: Arc<dyn EngineObserver>,
    decode_handle: Option<JoinHandle<()>>,
    _audio_stream: Option<OutputStream>,
    _audio_sink: Option<Sink>,
}

impl PlaybackEngine {
    pub fn new(
        config: EngineConfig,
        observer: Arc<dyn EngineObserver>,
    ) -> Result<Self, PlayerError> {
        ffmpeg::util::log::set_level(ffmpeg::util::log::Level::Error);
        ffmpeg::init().map_err(|e| PlayerError::Playback(format!("FFmpeg init failed: {e}")))?;

        let shared = Arc::new(SharedState::new());
        let audio_queue = Arc::new(Mutex::new(VecDeque::with_capacity(AUDIO_MAX_BUFFER_SAMPLES)));

        let (_audio_stream, _audio_sink) = match OutputStream::try_default() {
            Ok((stream, handle)) => match Sink::try_new(&handle) {
                Ok(sink) => {
                    sink.append(AudioBufferSource {
                        buffer: audio_queue.clone(),
                        shared: shared.clone(),
                    });
                    sink.play();
                    (Some(stream), Some(sink))
                }
                Err(e) => {
                    observer.on_event(PlayerEvent::Error(format!(
                        "Audio sink init failed (continuing muted): {e}"
                    )));
                    (Some(stream), None)
                }
            },
            Err(e) => {
                observer.on_event(PlayerEvent::Error(format!(
                    "No audio output device found (continuing muted): {e}"
                )));
                (None, None)
            }
        };

        Ok(Self {
            shared,
            audio_queue,
            config,
            observer,
            decode_handle: None,
            _audio_stream,
            _audio_sink,
        })
    }

    pub fn open(&mut self, source: String) {
        self.stop();

        if let Ok(mut q) = self.audio_queue.lock() {
            q.clear();
        }
        self.shared.should_stop.store(false, Ordering::SeqCst);
        self.shared.is_playing.store(true, Ordering::SeqCst);
        self.shared.is_prebuffered.store(false, Ordering::Relaxed);
        self.shared.samples_played.store(0, Ordering::Relaxed);
        self.shared
            .selected_audio_stream
            .store(usize::MAX, Ordering::Relaxed);
        if let Ok(mut t) = self.shared.current_time.lock() {
            *t = 0.0;
        }
        if let Ok(mut s) = self.shared.seek_target.lock() {
            *s = None;
        }
        self.shared.notify_state(true);

        self.observer
            .on_event(PlayerEvent::StateChanged(PlaybackState::Loading));

        let shared = self.shared.clone();
        let audio_queue = self.audio_queue.clone();
        let observer = self.observer.clone();
        let config = self.config.clone();

        self.decode_handle = Some(thread::spawn(move || {
            if let Err(err) = run_pipeline(source, config, shared.clone(), audio_queue, observer.clone())
            {
                observer.on_event(PlayerEvent::Error(err.to_string()));
                observer.on_event(PlayerEvent::StateChanged(PlaybackState::Error));
            }
        }));
    }

    pub fn stop(&mut self) {
        self.shared.should_stop.store(true, Ordering::SeqCst);
        self.shared.notify_state(true);
        if let Some(handle) = self.decode_handle.take() {
            let _ = handle.join();
        }
        self.shared.is_playing.store(false, Ordering::SeqCst);
        self.observer
            .on_event(PlayerEvent::StateChanged(PlaybackState::Idle));
    }

    pub fn toggle_play_pause(&self) -> bool {
        let next = !self.shared.is_playing.load(Ordering::SeqCst);
        self.set_playing(next);
        next
    }

    pub fn set_playing(&self, playing: bool) {
        self.shared.is_playing.store(playing, Ordering::SeqCst);
        self.shared.notify_state(playing);
        self.observer.on_event(PlayerEvent::StateChanged(if playing {
            PlaybackState::Playing
        } else {
            PlaybackState::Paused
        }));
    }

    pub fn seek(&self, request: SeekRequest) {
        if let Ok(mut slot) = self.shared.seek_target.lock() {
            *slot = Some(request);
        }
    }

    pub fn set_volume(&self, volume: f32) {
        let pct = (volume.clamp(0.0, 1.0) * 100.0).round() as u32;
        self.shared.volume.store(pct, Ordering::Relaxed);
    }

    pub fn toggle_mute(&self) -> bool {
        let next = !self.shared.is_muted.load(Ordering::Relaxed);
        self.shared.is_muted.store(next, Ordering::Relaxed);
        next
    }

    pub fn set_speed(&self, speed: f32) {
        let clamped = speed.clamp(0.25, 4.0);
        self.shared
            .speed_bits
            .store(clamped.to_bits(), Ordering::Relaxed);
    }

    pub fn rotate_cw(&self) -> Rotation {
        let mut r = self.shared.rotation.lock().unwrap();
        *r = r.rotate_cw();
        *r
    }

    pub fn step_frame(&self) {
        self.set_playing(false);
        self.shared.step_frame_once.store(true, Ordering::SeqCst);
        self.shared.notify_state(true);
    }

    pub fn select_audio_track(&self, stream_index: usize) {
        self.shared
            .selected_audio_stream
            .store(stream_index, Ordering::Relaxed);
    }

    pub fn request_screenshot(&self, path: PathBuf) {
        if let Ok(mut slot) = self.shared.screenshot_request.lock() {
            *slot = Some(path);
        }
    }
}

impl Drop for PlaybackEngine {
    fn drop(&mut self) {
        self.stop();
    }
}

fn run_pipeline(
    source: String,
    config: EngineConfig,
    shared: Arc<SharedState>,
    audio_queue: Arc<Mutex<VecDeque<i16>>>,
    observer: Arc<dyn EngineObserver>,
) -> Result<(), PlayerError> {
    let mut ictx = ffmpeg::format::input(&source)
        .map_err(|e| PlayerError::UnsupportedFormat(format!("Failed to open '{source}': {e}")))?;

    // Collect metadata & stream lists.
    let mut audio_tracks = Vec::new();
    let mut subtitle_tracks = Vec::new();
    for stream in ictx.streams() {
        let params = stream.parameters();
        let lang = stream.metadata().get("language").map(|s| s.to_string());
        let title = stream.metadata().get("title").map(|s| s.to_string());
        let codec_name = format!("{:?}", params.id());
        match params.medium() {
            ffmpeg::media::Type::Audio => {
                audio_tracks.push(TrackInfo {
                    stream_index: stream.index(),
                    language: lang,
                    title,
                    codec: codec_name,
                    channels: None,
                    sample_rate: None,
                });
            }
            ffmpeg::media::Type::Subtitle => {
                subtitle_tracks.push(TrackInfo {
                    stream_index: stream.index(),
                    language: lang,
                    title,
                    codec: codec_name,
                    channels: None,
                    sample_rate: None,
                });
            }
            _ => {}
        }
    }

    // Video stream setup.
    let video_input = ictx.streams().best(ffmpeg::media::Type::Video);
    let mut video_decoder = None;
    let mut video_stream_index = None;
    let mut video_time_base = ffmpeg::Rational::new(1, 30);
    let mut width_opt = None;
    let mut height_opt = None;
    let mut fps_opt = None;
    let mut video_codec_opt = None;
    let mut duration_secs = 0.0_f64;

    if let Some(input) = video_input {
        video_stream_index = Some(input.index());
        video_time_base = input.time_base();
        if input.duration() > 0 {
            duration_secs = input.duration() as f64 * f64::from(video_time_base);
        }
        let fps = input.avg_frame_rate();
        if fps.denominator() > 0 && fps.numerator() > 0 {
            fps_opt = Some(f64::from(fps));
        }
        let mut ctx = ffmpeg::codec::context::Context::from_parameters(input.parameters())
            .map_err(|e| PlayerError::Playback(e.to_string()))?;
        ctx.set_threading(ffmpeg::threading::Config {
            kind: ffmpeg::threading::Type::Frame,
            count: 0,
        });
        video_codec_opt = Some(format!("{:?}", input.parameters().id()));
        let dec = ctx
            .decoder()
            .video()
            .map_err(|e| PlayerError::Playback(e.to_string()))?;
        width_opt = Some(dec.width());
        height_opt = Some(dec.height());
        video_decoder = Some(dec);
    }

    // Audio stream setup.
    let audio_input = ictx.streams().best(ffmpeg::media::Type::Audio);
    let mut audio_decoder = None;
    let mut audio_stream_index = None;
    let mut audio_time_base = ffmpeg::Rational::new(1, OUTPUT_SAMPLE_RATE as i32);
    let mut audio_codec_opt = None;
    let mut resampler = None;

    if let Some(input) = audio_input {
        audio_stream_index = Some(input.index());
        audio_time_base = input.time_base();
        if duration_secs <= 0.0 && input.duration() > 0 {
            duration_secs = input.duration() as f64 * f64::from(audio_time_base);
        }
        let mut ctx = ffmpeg::codec::context::Context::from_parameters(input.parameters())
            .map_err(|e| PlayerError::Playback(e.to_string()))?;
        ctx.set_threading(ffmpeg::threading::Config {
            kind: ffmpeg::threading::Type::Frame,
            count: 0,
        });
        audio_codec_opt = Some(format!("{:?}", input.parameters().id()));
        let dec = ctx
            .decoder()
            .audio()
            .map_err(|e| PlayerError::Playback(e.to_string()))?;
        let swr = ffmpeg::software::resampling::context::Context::get(
            dec.format(),
            dec.channel_layout(),
            dec.rate(),
            ffmpeg::format::Sample::I16(ffmpeg::format::sample::Type::Packed),
            ffmpeg::ChannelLayout::STEREO,
            OUTPUT_SAMPLE_RATE,
        )
        .map_err(|e| PlayerError::AudioError(e.to_string()))?;
        resampler = Some(swr);
        audio_decoder = Some(dec);
    }

    // Container duration fallback (fixes audio-only & stream containers).
    if duration_secs <= 0.0 && ictx.duration() > 0 {
        duration_secs = ictx.duration() as f64 / 1_000_000.0;
    }
    if let Ok(mut d) = shared.duration_secs.lock() {
        *d = duration_secs;
    }

    let metadata = MediaMetadata {
        source: source.clone(),
        format_name: ictx.format().name().to_string(),
        duration_secs,
        width: width_opt,
        height: height_opt,
        fps: fps_opt,
        video_codec: video_codec_opt,
        audio_codec: audio_codec_opt,
        bitrate_kbps: if ictx.bit_rate() > 0 {
            Some((ictx.bit_rate() as u64) / 1000)
        } else {
            None
        },
        audio_tracks,
        subtitle_tracks,
    };
    observer.on_event(PlayerEvent::MetadataLoaded(metadata));
    observer.on_event(PlayerEvent::StateChanged(PlaybackState::Playing));

    // Scaler setup (respects configurable max_video_dimension).
    let mut scaler = None;
    let mut render_w = 0u32;
    let mut render_h = 0u32;
    if let Some(ref dec) = video_decoder {
        let native_w = dec.width();
        let native_h = dec.height();
        if native_w > 0 && native_h > 0 {
            let max_dim = config.max_video_dimension.max(640);
            let (tw, th) = if native_w > max_dim || native_h > max_dim {
                let scale = max_dim as f32 / (native_w.max(native_h) as f32);
                (
                    ((native_w as f32 * scale) as u32).max(2),
                    ((native_h as f32 * scale) as u32).max(2),
                )
            } else {
                (native_w, native_h)
            };
            render_w = tw;
            render_h = th;
            scaler = Some(
                ffmpeg::software::scaling::context::Context::get(
                    dec.format(),
                    native_w,
                    native_h,
                    ffmpeg::format::Pixel::RGB24,
                    render_w,
                    render_h,
                    ffmpeg::software::scaling::flag::Flags::BILINEAR,
                )
                .map_err(|e| PlayerError::Playback(e.to_string()))?,
            );
        }
    }

    let video_queue = Arc::new(Mutex::new(VecDeque::<VideoFrame>::with_capacity(
        VIDEO_QUEUE_CAPACITY,
    )));
    let has_audio = audio_decoder.is_some();

    // Spawn presenter thread and keep JoinHandle for deterministic shutdown.
    let p_shared = shared.clone();
    let p_queue = video_queue.clone();
    let p_observer = observer.clone();
    let presenter_handle = thread::spawn(move || {
        while !p_shared.should_stop.load(Ordering::SeqCst) {
            while !p_shared.is_playing.load(Ordering::SeqCst)
                && !p_shared.step_frame_once.load(Ordering::SeqCst)
            {
                if p_shared.should_stop.load(Ordering::SeqCst) {
                    return;
                }
                let (lock, cvar) = &p_shared.state_condvar;
                let mut started = lock.lock().unwrap();
                let pause_start = Instant::now();
                while !*started && !p_shared.step_frame_once.load(Ordering::SeqCst) {
                    started = cvar.wait(started).unwrap();
                    if p_shared.should_stop.load(Ordering::SeqCst) {
                        return;
                    }
                }
                if let Ok(mut pd) = p_shared.paused_duration.lock() {
                    *pd += pause_start.elapsed();
                }
            }

            let next_frame = p_queue.lock().ok().and_then(|mut q| q.pop_front());
            if let Some(frame) = next_frame {
                let speed = p_shared.speed();
                if let Ok(mut cur) = p_shared.current_time.lock() {
                    *cur = frame.pts_secs;
                }

                let stepped = p_shared.step_frame_once.swap(false, Ordering::SeqCst);
                if !stepped {
                    if has_audio {
                        let audio_time =
                            p_shared.samples_played.load(Ordering::Relaxed) as f64 / SAMPLES_PER_SEC;
                        let target = frame.pts_secs / speed;
                        if target < audio_time - 0.06 {
                            continue; // Drop late frame
                        } else if target > audio_time {
                            thread::sleep(Duration::from_secs_f64((target - audio_time).min(0.08)));
                        }
                    } else {
                        let start = *p_shared.start_time.lock().unwrap();
                        let paused = *p_shared.paused_duration.lock().unwrap();
                        let elapsed = start.elapsed().saturating_sub(paused);
                        let target = Duration::from_secs_f64((frame.pts_secs / speed).max(0.0));
                        if elapsed < target {
                            thread::sleep((target - elapsed).min(Duration::from_millis(80)));
                        }
                    }
                }

                if let Ok(mut req) = p_shared.screenshot_request.lock() {
                    if let Some(path) = req.take() {
                        match save_ppm_screenshot(&path, frame.width, frame.height, &frame.data) {
                            Ok(()) => p_observer.on_event(PlayerEvent::ScreenshotSaved(path)),
                            Err(e) => p_observer.on_event(PlayerEvent::Error(format!(
                                "Screenshot failed: {e}"
                            ))),
                        }
                    }
                }

                let pts = frame.pts_secs;
                p_observer.on_frame(frame);
                p_observer.on_event(PlayerEvent::PositionUpdated {
                    position_secs: pts,
                    duration_secs,
                });
            } else {
                thread::sleep(Duration::from_millis(5));
            }
        }
    });

    let mut video_frame = ffmpeg::util::frame::Video::empty();
    let mut rgb_frame = ffmpeg::util::frame::Video::empty();
    let mut audio_frame = ffmpeg::util::frame::Audio::empty();
    let mut resampled_frame = ffmpeg::util::frame::Audio::empty();
    let mut pre_roll_target: Option<f64> = None;

    'playback: loop {
        if shared.should_stop.load(Ordering::SeqCst) {
            break 'playback;
        }

        // Handle seek requests.
        let seek_req = shared.seek_target.lock().ok().and_then(|mut s| s.take());
        if let Some(req) = seek_req {
            let target_secs = match req {
                SeekRequest::Absolute(p) => (p.clamp(0.0, 1.0)) * duration_secs,
                SeekRequest::Relative(delta) => {
                    let cur = *shared.current_time.lock().unwrap();
                    (cur + delta).clamp(0.0, duration_secs.max(0.0))
                }
            };
            let target_ts = (target_secs * 1_000_000.0) as i64;
            let _ = ictx.seek(target_ts, ..target_ts);
            if let Some(ref mut dec) = video_decoder {
                dec.flush();
            }
            if let Some(ref mut dec) = audio_decoder {
                dec.flush();
            }
            if let Ok(mut q) = audio_queue.lock() {
                q.clear();
            }
            if let Ok(mut q) = video_queue.lock() {
                q.clear();
            }
            pre_roll_target = Some(target_secs);
            shared.is_prebuffered.store(false, Ordering::Relaxed);
            shared
                .samples_played
                .store((target_secs * SAMPLES_PER_SEC) as u64, Ordering::Relaxed);
            *shared.start_time.lock().unwrap() =
                Instant::now() - Duration::from_secs_f64(target_secs);
            *shared.paused_duration.lock().unwrap() = Duration::ZERO;
            *shared.current_time.lock().unwrap() = target_secs;
            observer.on_event(PlayerEvent::PositionUpdated {
                position_secs: target_secs,
                duration_secs,
            });
        }

        for (stream, packet) in ictx.packets() {
            if shared.should_stop.load(Ordering::SeqCst) {
                break 'playback;
            }
            if shared.seek_target.lock().unwrap().is_some() {
                break;
            }

            while video_queue.lock().unwrap().len() >= VIDEO_QUEUE_CAPACITY
                || audio_queue.lock().unwrap().len() > AUDIO_MAX_BUFFER_SAMPLES
            {
                if shared.should_stop.load(Ordering::SeqCst) {
                    break 'playback;
                }
                if shared.seek_target.lock().unwrap().is_some() {
                    break;
                }
                thread::sleep(Duration::from_millis(5));
            }

            while !shared.is_playing.load(Ordering::SeqCst)
                && !shared.step_frame_once.load(Ordering::SeqCst)
            {
                if shared.should_stop.load(Ordering::SeqCst) {
                    break 'playback;
                }
                if shared.seek_target.lock().unwrap().is_some() {
                    break;
                }
                thread::sleep(Duration::from_millis(15));
            }

            let stream_idx = stream.index();

            if Some(stream_idx) == video_stream_index {
                if let Some(ref mut dec) = video_decoder {
                    // Resilient: skip corrupted packets rather than terminating playback.
                    if dec.send_packet(&packet).is_err() {
                        continue;
                    }
                    while dec.receive_frame(&mut video_frame).is_ok() {
                        if shared.should_stop.load(Ordering::SeqCst) {
                            break 'playback;
                        }
                        let pts_secs = video_frame
                            .pts()
                            .map(|p| p as f64 * f64::from(video_time_base))
                            .unwrap_or(0.0);
                        *shared.current_time.lock().unwrap() = pts_secs;

                        if let Some(target) = pre_roll_target {
                            if pts_secs < target - 0.1 {
                                continue;
                            }
                            pre_roll_target = None;
                            *shared.start_time.lock().unwrap() =
                                Instant::now() - Duration::from_secs_f64(pts_secs);
                            *shared.paused_duration.lock().unwrap() = Duration::ZERO;
                            shared
                                .samples_played
                                .store((pts_secs * SAMPLES_PER_SEC) as u64, Ordering::Relaxed);
                        }

                        if let Some(ref mut sc) = scaler {
                            if sc.run(&video_frame, &mut rgb_frame).is_err() {
                                continue;
                            }
                            let w = rgb_frame.width() as usize;
                            let h = rgb_frame.height() as usize;
                            let stride = rgb_frame.stride(0);
                            let raw = rgb_frame.data(0);
                            let row = w * 3;
                            let mut buf = vec![0u8; row * h];
                            for y in 0..h {
                                buf[y * row..(y + 1) * row]
                                    .copy_from_slice(&raw[y * stride..y * stride + row]);
                            }
                            let rot = *shared.rotation.lock().unwrap();
                            let (out_w, out_h, out_data) = rotate_rgb24(w, h, buf, rot);
                            if let Ok(mut q) = video_queue.lock() {
                                q.push_back(VideoFrame {
                                    width: out_w as u32,
                                    height: out_h as u32,
                                    pts_secs,
                                    data: out_data,
                                });
                            }
                        }
                    }
                }
            } else if Some(stream_idx) == audio_stream_index {
                let wanted = shared.selected_audio_stream.load(Ordering::Relaxed);
                if wanted != usize::MAX && wanted != stream_idx {
                    continue;
                }
                if let (Some(ref mut dec), Some(ref mut swr)) = (&mut audio_decoder, &mut resampler)
                {
                    if dec.send_packet(&packet).is_err() {
                        continue;
                    }
                    while dec.receive_frame(&mut audio_frame).is_ok() {
                        if pre_roll_target.is_some() {
                            continue;
                        }
                        if swr.run(&audio_frame, &mut resampled_frame).is_err() {
                            continue;
                        }
                        let samples = resampled_frame.samples();
                        let channels = resampled_frame.channels() as usize;
                        if samples > 0 && channels > 0 {
                            let total = samples * channels;
                            let ptr = resampled_frame.data(0).as_ptr() as *const i16;
                            let pcm = unsafe { std::slice::from_raw_parts(ptr, total) };
                            if let Ok(mut q) = audio_queue.lock() {
                                q.extend(pcm.iter().copied());
                            }
                        }
                        // For audio-only media, emit timeline updates directly.
                        if video_stream_index.is_none() {
                            let pts = audio_frame
                                .pts()
                                .map(|p| p as f64 * f64::from(audio_time_base))
                                .unwrap_or_else(|| {
                                    shared.samples_played.load(Ordering::Relaxed) as f64
                                        / SAMPLES_PER_SEC
                                });
                            *shared.current_time.lock().unwrap() = pts;
                            observer.on_event(PlayerEvent::PositionUpdated {
                                position_secs: pts,
                                duration_secs,
                            });
                        }
                    }
                }
            }
        }

        if shared.seek_target.lock().unwrap().is_none() {
            // Drain decoders cleanly on EOF.
            if let Some(ref mut dec) = video_decoder {
                let _ = dec.send_eof();
                while dec.receive_frame(&mut video_frame).is_ok() {}
            }
            if let Some(ref mut dec) = audio_decoder {
                let _ = dec.send_eof();
                while dec.receive_frame(&mut audio_frame).is_ok() {}
            }
            break 'playback;
        }
    }

    shared.should_stop.store(true, Ordering::SeqCst);
    shared.notify_state(true);
    let _ = presenter_handle.join();

    if !shared.is_playing.load(Ordering::SeqCst) {
        observer.on_event(PlayerEvent::StateChanged(PlaybackState::Idle));
    } else {
        observer.on_event(PlayerEvent::Ended);
        observer.on_event(PlayerEvent::StateChanged(PlaybackState::Ended));
    }

    Ok(())
}

fn rotate_rgb24(w: usize, h: usize, data: Vec<u8>, rotation: Rotation) -> (usize, usize, Vec<u8>) {
    match rotation {
        Rotation::Deg0 => (w, h, data),
        Rotation::Deg90 => {
            let mut out = vec![0u8; w * h * 3];
            for y in 0..h {
                for x in 0..w {
                    let src = (y * w + x) * 3;
                    let dx = h - 1 - y;
                    let dy = x;
                    let dst = (dy * h + dx) * 3;
                    out[dst..dst + 3].copy_from_slice(&data[src..src + 3]);
                }
            }
            (h, w, out)
        }
        Rotation::Deg180 => {
            let mut out = vec![0u8; w * h * 3];
            for y in 0..h {
                for x in 0..w {
                    let src = (y * w + x) * 3;
                    let dst = ((h - 1 - y) * w + (w - 1 - x)) * 3;
                    out[dst..dst + 3].copy_from_slice(&data[src..src + 3]);
                }
            }
            (w, h, out)
        }
        Rotation::Deg270 => {
            let mut out = vec![0u8; w * h * 3];
            for y in 0..h {
                for x in 0..w {
                    let src = (y * w + x) * 3;
                    let dx = y;
                    let dy = w - 1 - x;
                    let dst = (dy * h + dx) * 3;
                    out[dst..dst + 3].copy_from_slice(&data[src..src + 3]);
                }
            }
            (h, w, out)
        }
    }
}

fn save_ppm_screenshot(path: &Path, w: u32, h: u32, rgb: &[u8]) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let mut file = std::fs::File::create(path)?;
    write!(file, "P6\n{w} {h}\n255\n")?;
    file.write_all(rgb)?;
    Ok(())
}
