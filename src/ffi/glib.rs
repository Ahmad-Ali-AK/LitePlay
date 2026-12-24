#![allow(dead_code)]

use std::ffi::{c_char, c_int, c_uint, c_ulong, c_void, CStr, CString};

pub type GBoolean = c_int;
pub type GType = usize;
pub type GQuark = u32;
pub type GCallback = Option<unsafe extern "C" fn()>;
pub type GDestroyNotify = Option<unsafe extern "C" fn(*mut c_void)>;
pub type GSourceFunc = Option<unsafe extern "C" fn(*mut c_void) -> GBoolean>;
pub type GAsyncReadyCallback =
    Option<unsafe extern "C" fn(*mut GObject, *mut GAsyncResult, *mut c_void)>;

pub const GFALSE: GBoolean = 0;
pub const GTRUE: GBoolean = 1;

pub const G_PRIORITY_DEFAULT: c_int = 0;
pub const G_PRIORITY_DEFAULT_IDLE: c_int = 200;
pub const G_CONNECT_DEFAULT: c_int = 0;

pub const G_APPLICATION_NON_UNIQUE: c_int = 1 << 5;

#[repr(C)]
pub struct GObject {
    _opaque: [u8; 0],
}

#[repr(C)]
pub struct GAsyncResult {
    _opaque: [u8; 0],
}

#[repr(C)]
pub struct GError {
    pub domain: GQuark,
    pub code: c_int,
    pub message: *mut c_char,
}

#[repr(C)]
pub struct GList {
    pub data: *mut c_void,
    pub next: *mut GList,
    pub prev: *mut GList,
}

#[repr(C)]
pub struct GSList {
    pub data: *mut c_void,
    pub next: *mut GSList,
}

#[repr(C)]
pub struct GValue {
    pub g_type: GType,
    pub data: [u64; 2],
}

#[repr(C)]
pub struct GFile {
    _opaque: [u8; 0],
}

#[repr(C)]
pub struct GListModel {
    _opaque: [u8; 0],
}

#[repr(C)]
pub struct GListStore {
    _opaque: [u8; 0],
}

#[repr(C)]
pub struct GApplication {
    _opaque: [u8; 0],
}

#[repr(C)]
pub struct GCancellable {
    _opaque: [u8; 0],
}

#[link(name = "glib-2.0")]
extern "C" {
    pub fn g_free(mem: *mut c_void);
    pub fn g_error_free(error: *mut GError);
    pub fn g_idle_add_full(
        priority: c_int,
        function: GSourceFunc,
        data: *mut c_void,
        notify: GDestroyNotify,
    ) -> c_uint;
    pub fn g_timeout_add_full(
        priority: c_int,
        interval: c_uint,
        function: GSourceFunc,
        data: *mut c_void,
        notify: GDestroyNotify,
    ) -> c_uint;
    pub fn g_source_remove(tag: c_uint) -> GBoolean;
}

#[link(name = "gobject-2.0")]
extern "C" {
    pub fn g_object_ref(object: *mut c_void) -> *mut c_void;
    pub fn g_object_unref(object: *mut c_void);
    pub fn g_signal_connect_data(
        instance: *mut c_void,
        detailed_signal: *const c_char,
        c_handler: GCallback,
        data: *mut c_void,
        destroy_data: Option<unsafe extern "C" fn(*mut c_void, *mut c_void)>,
        connect_flags: c_int,
    ) -> c_ulong;
    pub fn g_value_get_boxed(value: *const GValue) -> *mut c_void;
}

#[link(name = "gio-2.0")]
extern "C" {
    pub fn g_application_run(
        application: *mut GApplication,
        argc: c_int,
        argv: *mut *mut c_char,
    ) -> c_int;
    pub fn g_application_quit(application: *mut GApplication);
    pub fn g_file_get_path(file: *mut GFile) -> *mut c_char;
    pub fn g_file_get_uri(file: *mut GFile) -> *mut c_char;
    pub fn g_list_model_get_n_items(list: *mut GListModel) -> c_uint;
    pub fn g_list_model_get_item(list: *mut GListModel, position: c_uint) -> *mut c_void;
    pub fn g_list_store_new(item_type: GType) -> *mut GListStore;
    pub fn g_list_store_append(store: *mut GListStore, item: *mut c_void);
}

#[inline]
pub fn cstr(s: &str) -> CString {
    CString::new(s).unwrap_or_else(|_| {
        let cleaned: String = s.chars().filter(|c| *c != '\0').collect();
        CString::new(cleaned).unwrap()
    })
}

#[inline]
pub unsafe fn take_gstring(ptr: *mut c_char) -> Option<String> {
    if ptr.is_null() {
        return None;
    }
    let s = CStr::from_ptr(ptr).to_string_lossy().into_owned();
    g_free(ptr as *mut c_void);
    Some(s)
}

#[inline]
pub unsafe fn read_cstr(ptr: *const c_char) -> String {
    if ptr.is_null() {
        return String::new();
    }
    CStr::from_ptr(ptr).to_string_lossy().into_owned()
}

pub unsafe fn connect_signal<T>(
    instance: *mut T,
    signal: &str,
    callback: GCallback,
    data: *mut c_void,
) -> c_ulong {
    let sig = cstr(signal);
    g_signal_connect_data(
        instance as *mut c_void,
        sig.as_ptr(),
        callback,
        data,
        None,
        G_CONNECT_DEFAULT,
    )
}

pub unsafe extern "C" fn drop_boxed<T>(data: *mut c_void, _closure: *mut c_void) {
    if !data.is_null() {
        drop(Box::from_raw(data as *mut T));
    }
}

/// Connects a signal and automatically drops `Box<D>` when the signal handler is disconnected
/// or the widget is destroyed — zero memory leaks across dynamic popovers and dialogs.
pub unsafe fn connect_signal_owned<T, D>(
    instance: *mut T,
    signal: &str,
    callback: GCallback,
    data: D,
) -> c_ulong {
    let sig = cstr(signal);
    let raw = Box::into_raw(Box::new(data)) as *mut c_void;
    g_signal_connect_data(
        instance as *mut c_void,
        sig.as_ptr(),
        callback,
        raw,
        Some(drop_boxed::<D>),
        G_CONNECT_DEFAULT,
    )
}
