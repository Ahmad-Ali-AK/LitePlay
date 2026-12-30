use std::env;
use std::ffi::{c_char, c_int, c_void, CStr};
use std::fs;
use std::path::PathBuf;
use std::ptr;

use crate::ffi::glib::cstr;
use crate::ffi::mpv::*;

pub const PROP_PAUSE: u64 = 1;
pub const PROP_TIME_POS: u64 = 2;
pub const PROP_DURATION: u64 = 3;
pub const PROP_VOLUME: u64 = 4;
pub const PROP_MUTE: u64 = 5;
pub const PROP_SPEED: u64 = 6;
pub const PROP_IDLE_ACTIVE: u64 = 7;
pub const PROP_MEDIA_TITLE: u64 = 8;
pub const PROP_SID: u64 = 9;
pub const PROP_AID: u64 = 10;
pub const PROP_SUB_VIS: u64 = 11;
pub const PROP_VIDEO_FORMAT: u64 = 12;
pub const PROP_WIDTH: u64 = 13;
pub const PROP_HEIGHT: u64 = 14;
pub const PROP_HWDEC_CURRENT: u64 = 15;
pub const PROP_AB_LOOP_A: u64 = 16;
pub const PROP_AB_LOOP_B: u64 = 17;
pub const PROP_EOF_REACHED: u64 = 18;

#[derive(Debug, Clone)]
pub struct MediaInfo {
    pub container: String,
    pub resolution: String,
    pub fps: String,
    pub video_codec: String,
    pub hwdec: String,
    pub video_bitrate: String,
    pub audio_codec: String,
    pub audio_layout: String,
    pub file_size: String,
}

#[derive(Debug, Clone)]
pub struct MediaTrack {
    pub id: i64,
    pub label: String,
    pub selected: bool,
}

pub struct MpvPlayer {
    handle: *mut MpvHandle,
    render_ctx: *mut MpvRenderContext,
}

const LC_NUMERIC: c_int = 1;

extern "C" {
    fn setlocale(category: c_int, locale: *const c_char) -> *mut c_char;
}

impl MpvPlayer {
    pub fn new() -> Result<Self, String> {
        unsafe {
            // libmpv requires LC_NUMERIC=C (GTK initializes the process locale first).
            setlocale(LC_NUMERIC, b"C\0".as_ptr() as *const c_char);

            let handle = mpv_create();
            if handle.is_null() {
                return Err("mpv_create failed".to_string());
            }

            let set_opt = |k: &str, v: &str| {
                let ck = cstr(k);
                let cv = cstr(v);
                mpv_set_option_string(handle, ck.as_ptr(), cv.as_ptr());
            };

            // Clean, fast, bloat-free libmpv configuration
            set_opt("vo", "libmpv");
            set_opt("hwdec", "auto-safe");
            set_opt("keep-open", "yes");
            set_opt("idle", "yes");
            set_opt("osc", "no");
            set_opt("input-default-bindings", "no");
            set_opt("input-vo-keyboard", "no");
            set_opt("terminal", "no");
            set_opt("msg-level", "all=error");
            set_opt("cache", "yes");
            set_opt("demuxer-max-bytes", "32MiB");
            set_opt("demuxer-max-back-bytes", "8MiB");
            set_opt("hr-seek-framedrop", "yes");
            set_opt("video-sync", "audio");
            set_opt("reset-on-next-file", "pause");
            set_opt("volume-max", "150");
            set_opt("volume", "100");
            set_opt("audio-file-auto", "fuzzy");
            set_opt("sub-auto", "fuzzy");
            set_opt("sub-font-size", "42");
            set_opt("osd-duration", "1600");
            set_opt("osd-font-size", "32");
            set_opt("osd-level", "1");
            set_opt("ytdl", "no");
            set_opt("audio-display", "embedded-first");
            set_opt("screenshot-format", "png");
            set_opt("screenshot-template", "liteplay-%F-%P");

            let pic_dir = default_pictures_dir();
            let _ = fs::create_dir_all(&pic_dir);
            set_opt("screenshot-directory", &pic_dir.to_string_lossy());

            let rc = mpv_initialize(handle);
            if rc < 0 {
                let msg = CStr::from_ptr(mpv_error_string(rc))
                    .to_string_lossy()
                    .into_owned();
                mpv_terminate_destroy(handle);
                return Err(format!("mpv_initialize failed: {msg}"));
            }

            let obs = |id: u64, name: &str, fmt: MpvFormat| {
                let cn = cstr(name);
                mpv_observe_property(handle, id, cn.as_ptr(), fmt);
            };
            obs(PROP_PAUSE, "pause", MPV_FORMAT_FLAG);
            obs(PROP_TIME_POS, "time-pos", MPV_FORMAT_DOUBLE);
            obs(PROP_DURATION, "duration", MPV_FORMAT_DOUBLE);
            obs(PROP_VOLUME, "volume", MPV_FORMAT_DOUBLE);
            obs(PROP_MUTE, "mute", MPV_FORMAT_FLAG);
            obs(PROP_SPEED, "speed", MPV_FORMAT_DOUBLE);
            obs(PROP_IDLE_ACTIVE, "idle-active", MPV_FORMAT_FLAG);
            obs(PROP_MEDIA_TITLE, "media-title", MPV_FORMAT_STRING);
            obs(PROP_SID, "sid", MPV_FORMAT_STRING);
            obs(PROP_AID, "aid", MPV_FORMAT_STRING);
            obs(PROP_SUB_VIS, "sub-visibility", MPV_FORMAT_FLAG);
            obs(PROP_VIDEO_FORMAT, "video-format", MPV_FORMAT_STRING);
            obs(PROP_WIDTH, "width", MPV_FORMAT_INT64);
            obs(PROP_HEIGHT, "height", MPV_FORMAT_INT64);
            obs(PROP_HWDEC_CURRENT, "hwdec-current", MPV_FORMAT_STRING);
            obs(PROP_AB_LOOP_A, "ab-loop-a", MPV_FORMAT_DOUBLE);
            obs(PROP_AB_LOOP_B, "ab-loop-b", MPV_FORMAT_DOUBLE);
            obs(PROP_EOF_REACHED, "eof-reached", MPV_FORMAT_FLAG);

            Ok(Self {
                handle,
                render_ctx: ptr::null_mut(),
            })
        }
    }

    pub fn has_render_ctx(&self) -> bool {
        !self.render_ctx.is_null()
    }

    pub fn set_wakeup_callback(&self, cb: MpvWakeupCallback, ctx: *mut c_void) {
        unsafe {
            mpv_set_wakeup_callback(self.handle, cb, ctx);
        }
    }

    pub fn init_render_context(
        &mut self,
        get_proc_address: unsafe extern "C" fn(*mut c_void, *const c_char) -> *mut c_void,
        update_cb: MpvRenderUpdateFn,
        update_ctx: *mut c_void,
    ) -> Result<(), String> {
        unsafe {
            if !self.render_ctx.is_null() {
                return Ok(());
            }
            let mut gl_init = MpvOpenGLInitParams {
                get_proc_address: Some(get_proc_address),
                get_proc_address_ctx: ptr::null_mut(),
            };
            let mut params = [
                MpvRenderParam {
                    type_: MPV_RENDER_PARAM_API_TYPE,
                    data: MPV_RENDER_API_TYPE_OPENGL.as_ptr() as *mut c_void,
                },
                MpvRenderParam {
                    type_: MPV_RENDER_PARAM_OPENGL_INIT_PARAMS,
                    data: &mut gl_init as *mut _ as *mut c_void,
                },
                MpvRenderParam {
                    type_: MPV_RENDER_PARAM_INVALID,
                    data: ptr::null_mut(),
                },
            ];
            let mut ctx: *mut MpvRenderContext = ptr::null_mut();
            let rc = mpv_render_context_create(&mut ctx, self.handle, params.as_mut_ptr());
            if rc < 0 {
                let msg = CStr::from_ptr(mpv_error_string(rc))
                    .to_string_lossy()
                    .into_owned();
                return Err(format!("mpv_render_context_create failed: {msg}"));
            }
            mpv_render_context_set_update_callback(ctx, update_cb, update_ctx);
            self.render_ctx = ctx;
            Ok(())
        }
    }

    pub fn render_frame(&self, fbo: c_int, width: c_int, height: c_int) {
        if self.render_ctx.is_null() || width <= 0 || height <= 0 {
            return;
        }
        unsafe {
            let mut gl_fbo = MpvOpenGLFBO {
                fbo,
                w: width,
                h: height,
                internal_format: 0,
            };
            let mut flip_y: c_int = 1;
            let mut params = [
                MpvRenderParam {
                    type_: MPV_RENDER_PARAM_OPENGL_FBO,
                    data: &mut gl_fbo as *mut _ as *mut c_void,
                },
                MpvRenderParam {
                    type_: MPV_RENDER_PARAM_FLIP_Y,
                    data: &mut flip_y as *mut _ as *mut c_void,
                },
                MpvRenderParam {
                    type_: MPV_RENDER_PARAM_INVALID,
                    data: ptr::null_mut(),
                },
            ];
            let _ = mpv_render_context_render(self.render_ctx, params.as_mut_ptr());
        }
    }

    pub fn consume_render_update(&self) -> u64 {
        if self.render_ctx.is_null() {
            return 0;
        }
        unsafe { mpv_render_context_update(self.render_ctx) }
    }

    pub fn free_render_context(&mut self) {
        if !self.render_ctx.is_null() {
            unsafe {
                mpv_render_context_set_update_callback(self.render_ctx, None, ptr::null_mut());
                mpv_render_context_free(self.render_ctx);
            }
            self.render_ctx = ptr::null_mut();
        }
    }

    pub fn command_async(&self, args: &[&str]) {
        let cargs: Vec<_> = args.iter().map(|s| cstr(s)).collect();
        let mut ptrs: Vec<*const c_char> = cargs.iter().map(|s| s.as_ptr()).collect();
        ptrs.push(ptr::null());
        unsafe {
            let _ = mpv_command_async(self.handle, 0, ptrs.as_ptr());
        }
    }

    pub fn set_str(&self, name: &str, value: &str) {
        let cn = cstr(name);
        let cv = cstr(value);
        unsafe {
            mpv_set_property_string(self.handle, cn.as_ptr(), cv.as_ptr());
        }
    }

    pub fn set_double(&self, name: &str, mut value: f64) {
        let cn = cstr(name);
        unsafe {
            mpv_set_property(
                self.handle,
                cn.as_ptr(),
                MPV_FORMAT_DOUBLE,
                &mut value as *mut f64 as *mut c_void,
            );
        }
    }

    pub fn set_flag(&self, name: &str, value: bool) {
        let cn = cstr(name);
        let mut v: c_int = if value { 1 } else { 0 };
        unsafe {
            mpv_set_property(
                self.handle,
                cn.as_ptr(),
                MPV_FORMAT_FLAG,
                &mut v as *mut c_int as *mut c_void,
            );
        }
    }

    pub fn get_str(&self, name: &str) -> Option<String> {
        let cn = cstr(name);
        unsafe {
            let p = mpv_get_property_string(self.handle, cn.as_ptr());
            if p.is_null() {
                return None;
            }
            let s = CStr::from_ptr(p).to_string_lossy().into_owned();
            mpv_free(p as *mut c_void);
            Some(s)
        }
    }

    pub fn get_double(&self, name: &str) -> Option<f64> {
        let cn = cstr(name);
        let mut val: f64 = 0.0;
        let rc = unsafe {
            mpv_get_property(
                self.handle,
                cn.as_ptr(),
                MPV_FORMAT_DOUBLE,
                &mut val as *mut f64 as *mut c_void,
            )
        };
        if rc >= 0 {
            Some(val)
        } else {
            None
        }
    }

    pub fn get_int64(&self, name: &str) -> Option<i64> {
        let cn = cstr(name);
        let mut val: i64 = 0;
        let rc = unsafe {
            mpv_get_property(
                self.handle,
                cn.as_ptr(),
                MPV_FORMAT_INT64,
                &mut val as *mut i64 as *mut c_void,
            )
        };
        if rc >= 0 {
            Some(val)
        } else {
            None
        }
    }

    pub fn get_flag(&self, name: &str) -> bool {
        let cn = cstr(name);
        let mut val: c_int = 0;
        let rc = unsafe {
            mpv_get_property(
                self.handle,
                cn.as_ptr(),
                MPV_FORMAT_FLAG,
                &mut val as *mut c_int as *mut c_void,
            )
        };
        rc >= 0 && val != 0
    }

    pub fn wait_event(&self, timeout: f64) -> *mut MpvEvent {
        unsafe { mpv_wait_event(self.handle, timeout) }
    }

    // Convenience playback methods
    pub fn load_file(&self, target: &str) {
        self.command_async(&["loadfile", target, "replace"]);
        self.set_flag("pause", false);
    }

    pub fn toggle_pause(&self) {
        let paused = self.get_flag("pause");
        self.set_flag("pause", !paused);
    }

    pub fn stop(&self) {
        self.command_async(&["stop"]);
    }

    pub fn seek_relative(&self, seconds: f64) {
        let s = format!("{seconds:.2}");
        self.command_async(&["seek", &s, "relative"]);
    }

    pub fn seek_absolute(&self, seconds: f64) {
        let s = format!("{:.3}", seconds.max(0.0));
        self.command_async(&["seek", &s, "absolute", "exact"]);
    }

    pub fn seek_fast(&self, seconds: f64) {
        let s = format!("{:.2}", seconds.max(0.0));
        self.command_async(&["seek", &s, "absolute", "keyframes"]);
    }

    pub fn set_volume(&self, vol: f64) {
        self.set_double("volume", vol.clamp(0.0, 150.0));
    }

    pub fn adjust_volume(&self, delta: f64) {
        let cur = self.get_double("volume").unwrap_or(100.0);
        let next = (cur + delta).clamp(0.0, 150.0);
        self.set_double("volume", next);
        self.show_osd(&format!("Volume: {:.0}%", next));
    }

    pub fn toggle_mute(&self) {
        let muted = self.get_flag("mute");
        self.set_flag("mute", !muted);
        self.show_osd(if !muted { "Muted" } else { "Unmuted" });
    }

    pub fn set_speed(&self, speed: f64) {
        let clamped = speed.clamp(0.25, 4.0);
        self.set_double("speed", clamped);
        self.show_osd(&format!("Speed: {clamped:.2}x"));
    }

    pub fn step_speed(&self, delta: f64) {
        let cur = self.get_double("speed").unwrap_or(1.0);
        let next = ((cur + delta) * 20.0).round() / 20.0;
        self.set_speed(next);
    }

    pub fn frame_step(&self) {
        self.command_async(&["frame-step"]);
    }

    pub fn frame_back_step(&self) {
        self.command_async(&["frame-back-step"]);
    }

    pub fn screenshot(&self) {
        self.command_async(&["screenshot", "video"]);
        self.show_osd("Screenshot saved to Pictures");
    }

    pub fn toggle_subtitles(&self) {
        let vis = self.get_flag("sub-visibility");
        self.set_flag("sub-visibility", !vis);
        self.show_osd(if !vis {
            "Subtitles: On"
        } else {
            "Subtitles: Off"
        });
    }

    pub fn add_subtitle(&self, path: &str) {
        self.command_async(&["sub-add", path, "select"]);
        self.set_flag("sub-visibility", true);
        self.show_osd("External subtitle loaded");
    }

    pub fn cycle_audio(&self) {
        self.command_async(&["cycle", "audio"]);
        self.show_osd("Audio track cycled");
    }

    pub fn cycle_subtitle(&self) {
        self.command_async(&["cycle", "sub"]);
        self.show_osd("Subtitle track cycled");
    }

    pub fn adjust_audio_delay(&self, delta: f64) {
        let cur = self.get_double("audio-delay").unwrap_or(0.0);
        let next = cur + delta;
        self.set_double("audio-delay", next);
        self.show_osd(&format!("Audio delay: {:+.0} ms", next * 1000.0));
    }

    pub fn adjust_sub_delay(&self, delta: f64) {
        let cur = self.get_double("sub-delay").unwrap_or(0.0);
        let next = cur + delta;
        self.set_double("sub-delay", next);
        self.show_osd(&format!("Subtitle delay: {:+.0} ms", next * 1000.0));
    }

    pub fn set_aspect_ratio(&self, ratio: &str) {
        self.set_str("video-aspect-override", ratio);
        let label = if ratio == "-1" { "Auto" } else { ratio };
        self.show_osd(&format!("Aspect: {label}"));
    }

    pub fn rotate_90(&self) {
        let cur = self.get_int64("video-rotate").unwrap_or(0);
        let next = (cur + 90) % 360;
        self.set_str("video-rotate", &next.to_string());
        self.show_osd(&format!("Rotation: {next}°"));
    }

    pub fn set_hwdec(&self, enabled: bool) {
        self.set_str("hwdec", if enabled { "auto-safe" } else { "no" });
        self.show_osd(if enabled {
            "Hardware decoding: On"
        } else {
            "Hardware decoding: Off"
        });
    }

    pub fn toggle_ab_loop(&self) -> (Option<f64>, Option<f64>) {
        let a_before = self.get_double("ab-loop-a");
        let b_before = self.get_double("ab-loop-b");
        let pos = self.get_double("time-pos").unwrap_or(0.0);
        match (a_before, b_before) {
            (None, _) => {
                self.set_double("ab-loop-a", pos);
                (Some(pos), None)
            }
            (Some(a), None) if pos > a + 0.1 => {
                self.set_double("ab-loop-b", pos);
                (Some(a), Some(pos))
            }
            _ => {
                self.set_str("ab-loop-a", "no");
                self.set_str("ab-loop-b", "no");
                (None, None)
            }
        }
    }

    pub fn short_badge(&self) -> String {
        let w = self.get_int64("width").unwrap_or(0);
        let h = self.get_int64("height").unwrap_or(0);
        let fps = self.get_double("container-fps").unwrap_or(0.0);
        let hw = self.get_str("hwdec-current").unwrap_or_default();
        if h > 0 {
            let res = if h >= 2100 || w >= 3800 {
                "4K".to_string()
            } else if h >= 1400 {
                "1440p".to_string()
            } else {
                format!("{h}p")
            };
            let mut parts = vec![res];
            if fps > 1.0 {
                parts.push(format!("{fps:.0}fps"));
            }
            if !hw.is_empty() && hw != "no" {
                parts.push("HW".to_string());
            }
            parts.join(" • ")
        } else if self.get_str("audio-codec-name").is_some() {
            "Audio".to_string()
        } else {
            String::new()
        }
    }

    pub fn media_info(&self) -> MediaInfo {
        let w = self.get_int64("width").unwrap_or(0);
        let h = self.get_int64("height").unwrap_or(0);
        let fps = self.get_double("container-fps").unwrap_or(0.0);
        let vb = self.get_double("video-bitrate").unwrap_or(0.0);
        let sr = self.get_int64("audio-params/samplerate").unwrap_or(0);
        let ch = self.get_str("audio-params/channel-count").unwrap_or_default();
        let fsize = self.get_int64("file-size").unwrap_or(0);

        let size_str = if fsize >= 1024 * 1024 * 1024 {
            format!("{:.2} GB", fsize as f64 / (1024.0 * 1024.0 * 1024.0))
        } else if fsize >= 1024 * 1024 {
            format!("{:.1} MB", fsize as f64 / (1024.0 * 1024.0))
        } else if fsize >= 1024 {
            format!("{:.0} KB", fsize as f64 / 1024.0)
        } else if fsize > 0 {
            format!("{fsize} B")
        } else {
            "—".to_string()
        };

        let hw = self.get_str("hwdec-current").unwrap_or_default();
        let audio_layout = match (ch.is_empty(), sr > 0) {
            (false, true) => format!("{ch} ch • {:.1} kHz", sr as f64 / 1000.0),
            (false, false) => format!("{ch} ch"),
            (true, true) => format!("{:.1} kHz", sr as f64 / 1000.0),
            (true, false) => "—".to_string(),
        };

        MediaInfo {
            container: self
                .get_str("file-format")
                .unwrap_or_else(|| "—".to_string()),
            resolution: if w > 0 && h > 0 {
                format!("{w} × {h}")
            } else {
                "—".to_string()
            },
            fps: if fps > 0.0 {
                format!("{fps:.2} fps")
            } else {
                "—".to_string()
            },
            video_codec: self
                .get_str("video-codec")
                .or_else(|| self.get_str("video-format"))
                .unwrap_or_else(|| "—".to_string()),
            hwdec: if hw.is_empty() || hw == "no" {
                "Software".to_string()
            } else {
                hw.to_uppercase()
            },
            video_bitrate: if vb > 0.0 {
                format!("{:.2} Mbps", vb / 1_000_000.0)
            } else {
                "—".to_string()
            },
            audio_codec: self
                .get_str("audio-codec")
                .or_else(|| self.get_str("audio-codec-name"))
                .unwrap_or_else(|| "—".to_string()),
            audio_layout,
            file_size: size_str,
        }
    }

    pub fn reset_picture(&self) {
        for prop in ["brightness", "contrast", "saturation", "gamma", "hue"] {
            self.set_double(prop, 0.0);
        }
        self.show_osd("Picture reset");
    }

    pub fn show_osd(&self, msg: &str) {
        self.command_async(&["show-text", msg, "1600"]);
    }

    pub fn list_tracks(&self, kind: &str) -> Vec<MediaTrack> {
        let count = self.get_int64("track-list/count").unwrap_or(0);
        let mut tracks = Vec::new();
        for i in 0..count {
            let t = self
                .get_str(&format!("track-list/{i}/type"))
                .unwrap_or_default();
            if t != kind {
                continue;
            }
            let id = self.get_int64(&format!("track-list/{i}/id")).unwrap_or(0);
            let title = self
                .get_str(&format!("track-list/{i}/title"))
                .unwrap_or_default();
            let lang = self
                .get_str(&format!("track-list/{i}/lang"))
                .unwrap_or_default();
            let codec = self
                .get_str(&format!("track-list/{i}/codec"))
                .unwrap_or_default();
            let selected = self.get_flag(&format!("track-list/{i}/selected"));

            let mut parts = Vec::new();
            parts.push(format!("#{id}"));
            if !title.is_empty() {
                parts.push(title);
            }
            if !lang.is_empty() {
                parts.push(format!("[{lang}]"));
            }
            if !codec.is_empty() {
                parts.push(format!("({codec})"));
            }
            tracks.push(MediaTrack {
                id,
                label: parts.join(" "),
                selected,
            });
        }
        tracks
    }
}

impl Drop for MpvPlayer {
    fn drop(&mut self) {
        self.free_render_context();
        if !self.handle.is_null() {
            unsafe {
                mpv_terminate_destroy(self.handle);
            }
            self.handle = ptr::null_mut();
        }
    }
}

fn default_pictures_dir() -> PathBuf {
    if let Ok(xdg) = env::var("XDG_PICTURES_DIR") {
        let p = PathBuf::from(xdg);
        if p.is_absolute() {
            return p;
        }
    }
    if let Ok(home) = env::var("HOME") {
        return PathBuf::from(home).join("Pictures");
    }
    PathBuf::from("/tmp")
}
