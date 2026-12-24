#![allow(dead_code)]

use std::ffi::{c_char, c_int, c_void};

pub type MpvFormat = c_int;
pub const MPV_FORMAT_NONE: MpvFormat = 0;
pub const MPV_FORMAT_STRING: MpvFormat = 1;
pub const MPV_FORMAT_OSD_STRING: MpvFormat = 2;
pub const MPV_FORMAT_FLAG: MpvFormat = 3;
pub const MPV_FORMAT_INT64: MpvFormat = 4;
pub const MPV_FORMAT_DOUBLE: MpvFormat = 5;

pub type MpvEventId = c_int;
pub const MPV_EVENT_NONE: MpvEventId = 0;
pub const MPV_EVENT_SHUTDOWN: MpvEventId = 1;
pub const MPV_EVENT_END_FILE: MpvEventId = 7;
pub const MPV_EVENT_FILE_LOADED: MpvEventId = 8;
pub const MPV_EVENT_VIDEO_RECONFIG: MpvEventId = 17;
pub const MPV_EVENT_PLAYBACK_RESTART: MpvEventId = 21;
pub const MPV_EVENT_PROPERTY_CHANGE: MpvEventId = 22;

pub const MPV_END_FILE_REASON_EOF: c_int = 0;
pub const MPV_END_FILE_REASON_STOP: c_int = 2;
pub const MPV_END_FILE_REASON_QUIT: c_int = 3;
pub const MPV_END_FILE_REASON_ERROR: c_int = 4;

pub type MpvRenderParamType = c_int;
pub const MPV_RENDER_PARAM_INVALID: MpvRenderParamType = 0;
pub const MPV_RENDER_PARAM_API_TYPE: MpvRenderParamType = 1;
pub const MPV_RENDER_PARAM_OPENGL_INIT_PARAMS: MpvRenderParamType = 2;
pub const MPV_RENDER_PARAM_OPENGL_FBO: MpvRenderParamType = 3;
pub const MPV_RENDER_PARAM_FLIP_Y: MpvRenderParamType = 4;
pub const MPV_RENDER_PARAM_SKIP_RENDERING: MpvRenderParamType = 13;

pub const MPV_RENDER_API_TYPE_OPENGL: &[u8] = b"opengl\0";

#[repr(C)]
pub struct MpvHandle {
    _opaque: [u8; 0],
}

#[repr(C)]
pub struct MpvRenderContext {
    _opaque: [u8; 0],
}

#[repr(C)]
pub struct MpvEvent {
    pub event_id: MpvEventId,
    pub error: c_int,
    pub reply_userdata: u64,
    pub data: *mut c_void,
}

#[repr(C)]
pub struct MpvEventProperty {
    pub name: *const c_char,
    pub format: MpvFormat,
    pub data: *mut c_void,
}

#[repr(C)]
pub struct MpvEventEndFile {
    pub reason: c_int,
    pub error: c_int,
    pub playlist_entry_id: i64,
    pub playlist_insert_id: i64,
    pub playlist_insert_num_entries: c_int,
}

#[repr(C)]
pub struct MpvRenderParam {
    pub type_: MpvRenderParamType,
    pub data: *mut c_void,
}

#[repr(C)]
pub struct MpvOpenGLInitParams {
    pub get_proc_address:
        Option<unsafe extern "C" fn(ctx: *mut c_void, name: *const c_char) -> *mut c_void>,
    pub get_proc_address_ctx: *mut c_void,
}

#[repr(C)]
pub struct MpvOpenGLFBO {
    pub fbo: c_int,
    pub w: c_int,
    pub h: c_int,
    pub internal_format: c_int,
}

pub type MpvWakeupCallback = Option<unsafe extern "C" fn(*mut c_void)>;
pub type MpvRenderUpdateFn = Option<unsafe extern "C" fn(*mut c_void)>;

#[link(name = "mpv")]
extern "C" {
    pub fn mpv_create() -> *mut MpvHandle;
    pub fn mpv_initialize(ctx: *mut MpvHandle) -> c_int;
    pub fn mpv_terminate_destroy(ctx: *mut MpvHandle);
    pub fn mpv_error_string(error: c_int) -> *const c_char;
    pub fn mpv_free(data: *mut c_void);

    pub fn mpv_set_option_string(
        ctx: *mut MpvHandle,
        name: *const c_char,
        data: *const c_char,
    ) -> c_int;
    pub fn mpv_set_property(
        ctx: *mut MpvHandle,
        name: *const c_char,
        format: MpvFormat,
        data: *mut c_void,
    ) -> c_int;
    pub fn mpv_set_property_string(
        ctx: *mut MpvHandle,
        name: *const c_char,
        data: *const c_char,
    ) -> c_int;
    pub fn mpv_get_property(
        ctx: *mut MpvHandle,
        name: *const c_char,
        format: MpvFormat,
        data: *mut c_void,
    ) -> c_int;
    pub fn mpv_get_property_string(ctx: *mut MpvHandle, name: *const c_char) -> *mut c_char;
    pub fn mpv_command(ctx: *mut MpvHandle, args: *const *const c_char) -> c_int;
    pub fn mpv_command_async(
        ctx: *mut MpvHandle,
        reply_userdata: u64,
        args: *const *const c_char,
    ) -> c_int;
    pub fn mpv_observe_property(
        mpv: *mut MpvHandle,
        reply_userdata: u64,
        name: *const c_char,
        format: MpvFormat,
    ) -> c_int;
    pub fn mpv_wait_event(ctx: *mut MpvHandle, timeout: f64) -> *mut MpvEvent;
    pub fn mpv_set_wakeup_callback(
        ctx: *mut MpvHandle,
        cb: MpvWakeupCallback,
        d: *mut c_void,
    );

    pub fn mpv_render_context_create(
        res: *mut *mut MpvRenderContext,
        mpv: *mut MpvHandle,
        params: *mut MpvRenderParam,
    ) -> c_int;
    pub fn mpv_render_context_set_update_callback(
        ctx: *mut MpvRenderContext,
        callback: MpvRenderUpdateFn,
        callback_ctx: *mut c_void,
    );
    pub fn mpv_render_context_update(ctx: *mut MpvRenderContext) -> u64;
    pub fn mpv_render_context_render(
        ctx: *mut MpvRenderContext,
        params: *mut MpvRenderParam,
    ) -> c_int;
    pub fn mpv_render_context_free(ctx: *mut MpvRenderContext);
}
