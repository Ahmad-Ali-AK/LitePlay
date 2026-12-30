#![windows_subsystem = "windows"]
#![allow(non_snake_case, dead_code)]

//! LitePlay for Windows (v4.9.1)
//! Built in pure Rust + native Win32 API + dynamic libmpv (zero external crates).
//! Created by Ahmed — Made with ❤️ in 🇵🇰 Pakistan
//! https://github.com/Ahmad-Ali-AK/LitePlay-/

use std::ffi::{c_char, c_int, c_void, CStr, CString};
use std::path::Path;
use std::ptr;

const GITHUB_URL: &str = "https://github.com/Ahmad-Ali-AK/LitePlay";
const RELEASES_URL: &str = "https://github.com/Ahmad-Ali-AK/LitePlay-/releases";

// ============================================================
// Minimal Win32 FFI (no external crates required)
// ============================================================

type BOOL = i32;
type DWORD = u32;
type UINT = u32;
type WPARAM = usize;
type LPARAM = isize;
type LRESULT = isize;
type HWND = *mut c_void;
type HINSTANCE = *mut c_void;
type HMODULE = *mut c_void;
type HMENU = *mut c_void;
type HDC = *mut c_void;
type HBRUSH = *mut c_void;
type HICON = *mut c_void;
type HCURSOR = *mut c_void;
type HDROP = *mut c_void;
type ATOM = u16;
type COLORREF = u32;

const WS_OVERLAPPEDWINDOW: DWORD = 0x00CF_0000;
const WS_CHILD: DWORD = 0x4000_0000;
const WS_VISIBLE: DWORD = 0x1000_0000;
const WS_CLIPCHILDREN: DWORD = 0x0200_0000;
const WS_CLIPSIBLINGS: DWORD = 0x0400_0000;
const WS_BORDER: DWORD = 0x0080_0000;
const WS_VSCROLL: DWORD = 0x0020_0000;
const BS_PUSHBUTTON: DWORD = 0x0000_0000;
const LBS_NOTIFY: DWORD = 0x0001;
const LBS_NOINTEGRALHEIGHT: DWORD = 0x0100;
const SS_CENTER: DWORD = 0x0001;
const SS_CENTERIMAGE: DWORD = 0x0200;

const WM_CREATE: UINT = 0x0001;
const WM_DESTROY: UINT = 0x0002;
const WM_SIZE: UINT = 0x0005;
const WM_PAINT: UINT = 0x000F;
const WM_KEYDOWN: UINT = 0x0100;
const WM_COMMAND: UINT = 0x0111;
const WM_TIMER: UINT = 0x0113;
const WM_CTLCOLORSTATIC: UINT = 0x0138;
const WM_CTLCOLORLISTBOX: UINT = 0x0134;
const WM_MOUSEWHEEL: UINT = 0x020A;
const WM_LBUTTONDBLCLK: UINT = 0x0203;
const WM_DROPFILES: UINT = 0x0233;

const SW_SHOW: c_int = 5;
const SW_MAXIMIZE: c_int = 3;
const SW_RESTORE: c_int = 9;
const CW_USEDEFAULT: c_int = -0x8000_0000;

const VK_SPACE: usize = 0x20;
const VK_LEFT: usize = 0x25;
const VK_UP: usize = 0x26;
const VK_RIGHT: usize = 0x27;
const VK_DOWN: usize = 0x28;
const VK_ESCAPE: usize = 0x1B;
const VK_BACK: usize = 0x08;
const VK_F11: usize = 0x7A;
const VK_OEM_4: usize = 0xDB; // [
const VK_OEM_6: usize = 0xDD; // ]
const VK_OEM_COMMA: usize = 0xBC;
const VK_OEM_PERIOD: usize = 0xBE;

const MB_OK: UINT = 0x00;
const MB_YESNO: UINT = 0x04;
const MB_ICONINFORMATION: UINT = 0x40;
const IDYES: c_int = 6;

const OFN_EXPLORER: DWORD = 0x0008_0000;
const OFN_FILEMUSTEXIST: DWORD = 0x0000_1000;
const OFN_ALLOWMULTISELECT: DWORD = 0x0000_0200;
const OFN_NOCHANGEDIR: DWORD = 0x0000_0008;

const LB_ADDSTRING: UINT = 0x0180;
const LB_RESETCONTENT: UINT = 0x0184;
const LB_GETCURSEL: UINT = 0x0188;
const LB_SETCURSEL: UINT = 0x0186;
const LBN_DBLCLK: usize = 2;

const COLOR_WINDOW: c_int = 5;
const IDC_ARROW: *const u8 = 32512 as *const u8;
const MF_STRING: UINT = 0x0000;
const MF_POPUP: UINT = 0x0010;
const MF_SEPARATOR: UINT = 0x0800;

const ID_FILE_OPEN: usize = 1001;
const ID_FILE_EXIT: usize = 1002;
const ID_PLAY_TOGGLE: usize = 2001;
const ID_PLAY_STOP: usize = 2002;
const ID_PLAY_PREV: usize = 2003;
const ID_PLAY_NEXT: usize = 2004;
const ID_PLAY_MUTE: usize = 2005;
const ID_PLAY_FS: usize = 2006;
const ID_PLAY_SHOT: usize = 2007;
const ID_PLAY_AB: usize = 2008;
const ID_PLAY_PLAYLIST: usize = 2009;
const ID_PLAY_SPEED_DOWN: usize = 2010;
const ID_PLAY_SPEED_UP: usize = 2011;
const ID_PLAY_SPEED_RESET: usize = 2012;
const ID_PLAY_REPEAT: usize = 2013;
const ID_PLAY_SHUFFLE: usize = 2014;
const ID_THEME_BASE: usize = 3000;
const ID_HELP_ABOUT: usize = 4001;
const ID_HELP_GITHUB: usize = 4002;
const ID_HELP_UPDATES: usize = 4003;
const ID_LIST_PLAYLIST: usize = 5001;

const fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
    (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
}

#[repr(C)]
struct WNDCLASSA {
    style: UINT,
    lpfnWndProc: Option<unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> LRESULT>,
    cbClsExtra: c_int,
    cbWndExtra: c_int,
    hInstance: HINSTANCE,
    hIcon: HICON,
    hCursor: HCURSOR,
    hbrBackground: HBRUSH,
    lpszMenuName: *const u8,
    lpszClassName: *const u8,
}

#[repr(C)]
struct MSG {
    hwnd: HWND,
    message: UINT,
    wParam: WPARAM,
    lParam: LPARAM,
    time: DWORD,
    pt_x: i32,
    pt_y: i32,
}

#[repr(C)]
struct RECT {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[repr(C)]
struct OPENFILENAMEA {
    lStructSize: DWORD,
    hwndOwner: HWND,
    hInstance: HINSTANCE,
    lpstrFilter: *const c_char,
    lpstrCustomFilter: *mut c_char,
    nMaxCustFilter: DWORD,
    nFilterIndex: DWORD,
    lpstrFile: *mut c_char,
    nMaxFile: DWORD,
    lpstrFileTitle: *mut c_char,
    nMaxFileTitle: DWORD,
    lpstrInitialDir: *const c_char,
    lpstrTitle: *const c_char,
    Flags: DWORD,
    nFileOffset: u16,
    nFileExtension: u16,
    lpstrDefExt: *const c_char,
    lCustData: LPARAM,
    lpfnHook: *mut c_void,
    lpTemplateName: *const c_char,
    pvReserved: *mut c_void,
    dwReserved: DWORD,
    FlagsEx: DWORD,
}

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleA(lpModuleName: *const u8) -> HMODULE;
    fn LoadLibraryA(lpLibFileName: *const u8) -> HMODULE;
    fn GetProcAddress(hModule: HMODULE, lpProcName: *const u8) -> *mut c_void;
}

#[link(name = "user32")]
extern "system" {
    fn RegisterClassA(lpWndClass: *const WNDCLASSA) -> ATOM;
    fn CreateWindowExA(
        dwExStyle: DWORD,
        lpClassName: *const u8,
        lpWindowName: *const u8,
        dwStyle: DWORD,
        X: c_int,
        Y: c_int,
        nWidth: c_int,
        nHeight: c_int,
        hWndParent: HWND,
        hMenu: HMENU,
        hInstance: HINSTANCE,
        lpParam: *mut c_void,
    ) -> HWND;
    fn ShowWindow(hWnd: HWND, nCmdShow: c_int) -> BOOL;
    fn UpdateWindow(hWnd: HWND) -> BOOL;
    fn GetMessageA(lpMsg: *mut MSG, hWnd: HWND, min: UINT, max: UINT) -> BOOL;
    fn TranslateMessage(lpMsg: *const MSG) -> BOOL;
    fn DispatchMessageA(lpMsg: *const MSG) -> LRESULT;
    fn DefWindowProcA(hWnd: HWND, msg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
    fn PostQuitMessage(nExitCode: c_int);
    fn GetClientRect(hWnd: HWND, lpRect: *mut RECT) -> BOOL;
    fn MoveWindow(hWnd: HWND, x: c_int, y: c_int, w: c_int, h: c_int, repaint: BOOL) -> BOOL;
    fn SetWindowTextA(hWnd: HWND, lpString: *const u8) -> BOOL;
    fn SendMessageA(hWnd: HWND, msg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
    fn LoadCursorA(hInstance: HINSTANCE, lpCursorName: *const u8) -> HCURSOR;
    fn MessageBoxA(hWnd: HWND, lpText: *const u8, lpCaption: *const u8, uType: UINT) -> c_int;
    fn CreateMenu() -> HMENU;
    fn CreatePopupMenu() -> HMENU;
    fn AppendMenuA(hMenu: HMENU, uFlags: UINT, uIDNewItem: usize, lpNewItem: *const u8) -> BOOL;
    fn SetMenu(hWnd: HWND, hMenu: HMENU) -> BOOL;
    fn SetTimer(hWnd: HWND, nIDEvent: usize, uElapse: UINT, lpTimerFunc: *mut c_void) -> usize;
    fn KillTimer(hWnd: HWND, uIDEvent: usize) -> BOOL;
    fn InvalidateRect(hWnd: HWND, lpRect: *const RECT, bErase: BOOL) -> BOOL;
    fn GetKeyState(nVirtKey: c_int) -> i16;
}

#[link(name = "gdi32")]
extern "system" {
    fn CreateSolidBrush(color: COLORREF) -> HBRUSH;
    fn DeleteObject(ho: *mut c_void) -> BOOL;
    fn SetBkColor(hdc: HDC, color: COLORREF) -> COLORREF;
    fn SetTextColor(hdc: HDC, color: COLORREF) -> COLORREF;
}

#[link(name = "comdlg32")]
extern "system" {
    fn GetOpenFileNameA(lpofn: *mut OPENFILENAMEA) -> BOOL;
}

#[link(name = "shell32")]
extern "system" {
    fn DragAcceptFiles(hWnd: HWND, fAccept: BOOL);
    fn DragQueryFileA(hDrop: HDROP, iFile: UINT, lpszFile: *mut c_char, cch: UINT) -> UINT;
    fn DragFinish(hDrop: HDROP);
    fn ShellExecuteA(
        hwnd: HWND,
        lpOperation: *const u8,
        lpFile: *const u8,
        lpParameters: *const u8,
        lpDirectory: *const u8,
        nShowCmd: c_int,
    ) -> HINSTANCE;
}

// ============================================================
// Themes (matching Linux LitePlay)
// ============================================================

struct Theme {
    name: &'static str,
    bg: COLORREF,
    surface: COLORREF,
    text: COLORREF,
}

const THEMES: &[Theme] = &[
    Theme { name: "Black Obsidian",    bg: rgb(0, 0, 0),      surface: rgb(10, 10, 12),   text: rgb(240, 242, 245) },
    Theme { name: "Chinar Frost",      bg: rgb(238, 242, 246), surface: rgb(248, 250, 252), text: rgb(24, 33, 47) },
    Theme { name: "Granite Autumn",    bg: rgb(22, 25, 30),   surface: rgb(31, 35, 42),   text: rgb(233, 237, 242) },
    Theme { name: "Kumrat Pine",       bg: rgb(11, 21, 17),   surface: rgb(17, 32, 26),   text: rgb(227, 240, 235) },
    Theme { name: "Makran Ochre",      bg: rgb(27, 18, 15),   surface: rgb(38, 26, 21),   text: rgb(243, 231, 222) },
    Theme { name: "Quds Olive",        bg: rgb(20, 23, 18),   surface: rgb(30, 34, 26),   text: rgb(236, 232, 218) },
    Theme { name: "Isfahan Turquoise", bg: rgb(11, 23, 34),   surface: rgb(18, 35, 51),   text: rgb(232, 242, 247) },
    Theme { name: "Diriyah Gold",      bg: rgb(24, 19, 13),   surface: rgb(35, 28, 19),   text: rgb(244, 236, 220) },
    Theme { name: "Anatolian Crimson", bg: rgb(19, 21, 26),   surface: rgb(28, 32, 40),   text: rgb(238, 240, 244) },
];

// ============================================================
// Dynamic libmpv loader (no link-time .lib required!)
// ============================================================

type MpvHandle = c_void;
type MpvCreateFn = unsafe extern "C" fn() -> *mut MpvHandle;
type MpvInitFn = unsafe extern "C" fn(*mut MpvHandle) -> c_int;
type MpvDestroyFn = unsafe extern "C" fn(*mut MpvHandle);
type MpvSetOptStrFn = unsafe extern "C" fn(*mut MpvHandle, *const c_char, *const c_char) -> c_int;
type MpvSetPropStrFn = unsafe extern "C" fn(*mut MpvHandle, *const c_char, *const c_char) -> c_int;
type MpvGetPropStrFn = unsafe extern "C" fn(*mut MpvHandle, *const c_char) -> *mut c_char;
type MpvFreeFn = unsafe extern "C" fn(*mut c_void);
type MpvCmdFn = unsafe extern "C" fn(*mut MpvHandle, *const *const c_char) -> c_int;

struct Mpv {
    handle: *mut MpvHandle,
    destroy: MpvDestroyFn,
    set_opt: MpvSetOptStrFn,
    set_prop: MpvSetPropStrFn,
    get_prop: MpvGetPropStrFn,
    free: MpvFreeFn,
    command: MpvCmdFn,
}

#[cfg(feature = "bundled-codecs")]
const EMBEDDED_LIBMPV: &[u8] = include_bytes!(env!("LITEPLAY_LIBMPV_DLL"));

#[cfg(feature = "bundled-codecs")]
unsafe fn load_embedded_libmpv() -> HMODULE {
    let base = std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("TEMP"))
        .map(std::path::PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("LitePlay");
    let _ = std::fs::create_dir_all(&base);
    let dll_path = base.join("libmpv-2.dll");
    let needs_write = std::fs::metadata(&dll_path)
        .map(|m| m.len() != EMBEDDED_LIBMPV.len() as u64)
        .unwrap_or(true);
    if needs_write {
        let _ = std::fs::write(&dll_path, EMBEDDED_LIBMPV);
    }
    let s = dll_path.to_string_lossy();
    let cs = c_bytes(&s);
    LoadLibraryA(cs.as_ptr())
}

impl Mpv {
    unsafe fn load_and_create(video_hwnd: HWND) -> Option<Self> {
        let mut dll: HMODULE = ptr::null_mut();
        #[cfg(feature = "bundled-codecs")]
        {
            dll = load_embedded_libmpv();
        }
        if dll.is_null() {
            for name in [b"libmpv-2.dll\0".as_ptr(), b"mpv-2.dll\0".as_ptr(), b"mpv-1.dll\0".as_ptr()] {
                dll = LoadLibraryA(name);
                if !dll.is_null() {
                    break;
                }
            }
        }
        if dll.is_null() {
            return None;
        }
        let get = |sym: &[u8]| -> *mut c_void { GetProcAddress(dll, sym.as_ptr()) };
        let p_create = get(b"mpv_create\0");
        let p_init = get(b"mpv_initialize\0");
        let p_destroy = get(b"mpv_terminate_destroy\0");
        let p_set_opt = get(b"mpv_set_option_string\0");
        let p_set_prop = get(b"mpv_set_property_string\0");
        let p_get_prop = get(b"mpv_get_property_string\0");
        let p_free = get(b"mpv_free\0");
        let p_cmd = get(b"mpv_command\0");
        if p_create.is_null() || p_init.is_null() || p_destroy.is_null() || p_set_opt.is_null()
            || p_set_prop.is_null() || p_get_prop.is_null() || p_free.is_null() || p_cmd.is_null()
        {
            return None;
        }

        let create: MpvCreateFn = std::mem::transmute(p_create);
        let init: MpvInitFn = std::mem::transmute(p_init);
        let destroy: MpvDestroyFn = std::mem::transmute(p_destroy);
        let set_opt: MpvSetOptStrFn = std::mem::transmute(p_set_opt);
        let set_prop: MpvSetPropStrFn = std::mem::transmute(p_set_prop);
        let get_prop: MpvGetPropStrFn = std::mem::transmute(p_get_prop);
        let free: MpvFreeFn = std::mem::transmute(p_free);
        let command: MpvCmdFn = std::mem::transmute(p_cmd);

        let handle = create();
        if handle.is_null() {
            return None;
        }

        let wid = CString::new((video_hwnd as usize).to_string()).unwrap();
        set_opt(handle, c"wid".as_ptr(), wid.as_ptr());
        set_opt(handle, c"hwdec".as_ptr(), c"auto-safe".as_ptr());
        set_opt(handle, c"hwdec-codecs".as_ptr(), c"all".as_ptr());
        set_opt(handle, c"vd-lavc-fast".as_ptr(), c"yes".as_ptr());
        set_opt(handle, c"scale".as_ptr(), c"bilinear".as_ptr());
        set_opt(handle, c"dscale".as_ptr(), c"bilinear".as_ptr());
        set_opt(handle, c"cscale".as_ptr(), c"bilinear".as_ptr());
        set_opt(handle, c"deband".as_ptr(), c"no".as_ptr());
        set_opt(handle, c"interpolation".as_ptr(), c"no".as_ptr());
        set_opt(handle, c"framedrop".as_ptr(), c"vo".as_ptr());
        set_opt(handle, c"cache-secs".as_ptr(), c"10".as_ptr());
        set_opt(handle, c"demuxer-readahead-secs".as_ptr(), c"10".as_ptr());
        set_opt(handle, c"keep-open".as_ptr(), c"yes".as_ptr());
        set_opt(handle, c"idle".as_ptr(), c"yes".as_ptr());
        set_opt(handle, c"osc".as_ptr(), c"no".as_ptr());
        set_opt(handle, c"volume-max".as_ptr(), c"150".as_ptr());
        set_opt(handle, c"sub-auto".as_ptr(), c"fuzzy".as_ptr());
        set_opt(handle, c"osd-level".as_ptr(), c"1".as_ptr());
        set_opt(handle, c"ytdl".as_ptr(), c"no".as_ptr());
        if init(handle) < 0 {
            destroy(handle);
            return None;
        }

        Some(Self { handle, destroy, set_opt, set_prop, get_prop, free, command })
    }

    unsafe fn cmd(&self, args: &[&str]) {
        let cs: Vec<CString> = args.iter().filter_map(|s| CString::new(*s).ok()).collect();
        let mut ptrs: Vec<*const c_char> = cs.iter().map(|c| c.as_ptr()).collect();
        ptrs.push(ptr::null());
        (self.command)(self.handle, ptrs.as_ptr());
    }

    unsafe fn set_str(&self, key: &str, val: &str) {
        if let (Ok(k), Ok(v)) = (CString::new(key), CString::new(val)) {
            (self.set_prop)(self.handle, k.as_ptr(), v.as_ptr());
        }
    }

    unsafe fn get_str(&self, key: &str) -> Option<String> {
        let k = CString::new(key).ok()?;
        let p = (self.get_prop)(self.handle, k.as_ptr());
        if p.is_null() {
            return None;
        }
        let s = CStr::from_ptr(p).to_string_lossy().into_owned();
        (self.free)(p as *mut c_void);
        Some(s)
    }

    unsafe fn osd(&self, msg: &str) {
        self.cmd(&["show-text", msg, "1600"]);
    }

    unsafe fn toggle_pause(&self) {
        self.cmd(&["cycle", "pause"]);
    }

    unsafe fn seek(&self, sec: f64) {
        self.cmd(&["seek", &format!("{sec:.1}"), "relative"]);
    }

    unsafe fn adjust_vol(&self, delta: f64) {
        let cur = self.get_str("volume").and_then(|s| s.parse::<f64>().ok()).unwrap_or(100.0);
        let next = (cur + delta).clamp(0.0, 150.0);
        self.set_str("volume", &format!("{next:.0}"));
        self.osd(&format!("Volume: {next:.0}%"));
    }

    unsafe fn step_speed(&self, delta: f64) {
        let cur = self.get_str("speed").and_then(|s| s.parse::<f64>().ok()).unwrap_or(1.0);
        let next = ((cur + delta) * 4.0).round() / 4.0;
        let clamped = next.clamp(0.25, 4.0);
        self.set_str("speed", &format!("{clamped:.2}"));
        self.osd(&format!("Speed: {clamped:.2}x"));
    }
}

impl Drop for Mpv {
    fn drop(&mut self) {
        unsafe {
            if !self.handle.is_null() {
                (self.destroy)(self.handle);
            }
        }
    }
}

// ============================================================
// App State
// ============================================================

struct App {
    main_hwnd: HWND,
    video_hwnd: HWND,
    bar_hwnd: HWND,
    status_hwnd: HWND,
    list_hwnd: HWND,
    btn_prev: HWND,
    btn_play: HWND,
    btn_next: HWND,
    btn_stop: HWND,
    btn_repeat: HWND,
    btn_shuffle: HWND,
    btn_mute: HWND,
    btn_pl: HWND,
    btn_fs: HWND,
    playlist: Vec<String>,
    current: usize,
    repeat_mode: u8, // 0 = Off, 1 = All, 2 = One
    shuffle: bool,
    rng_state: u64,
    playlist_visible: bool,
    fullscreen: bool,
    theme_idx: usize,
    bg_brush: HBRUSH,
    surface_brush: HBRUSH,
    mpv: Option<Mpv>,
}

static mut APP: *mut App = ptr::null_mut();

unsafe fn c_bytes(s: &str) -> Vec<u8> {
    let mut v = s.as_bytes().to_vec();
    v.push(0);
    v
}

unsafe fn open_url(hwnd: HWND, url: &str) {
    let op = c_bytes("open");
    let u = c_bytes(url);
    ShellExecuteA(hwnd, op.as_ptr(), u.as_ptr(), ptr::null(), ptr::null(), SW_SHOW);
}

unsafe fn show_about(hwnd: HWND) {
    let text = format!(
        "LitePlay v4.9.1 for Windows\r\n\
         Fast, battery-friendly, bloat-free media player (Rust + Win32 + libmpv)\r\n\r\n\
         احمد — Made with Love 🇵🇰\r\n\r\n\
         GitHub: {GITHUB_URL}\r\n\r\n\
         Shortcuts:\r\n\
         Space: Play/Pause | F/F11: Fullscreen | Esc: Exit\r\n\
         Left/Right: Seek ±5s | Up/Down: Volume ±5% | M: Mute\r\n\
         [ / ] / BS: Speed | . / ,: Frame Step | S: Screenshot\r\n\
         V / C / B: Subtitles & Audio | L: A-B Loop | P: Playlist\r\n\
         Ctrl+O: Open File(s) | Q: Quit\r\n\r\n\
         Open GitHub page now?"
    );
    let t = c_bytes(&text);
    let cap = c_bytes("About LitePlay");
    if MessageBoxA(hwnd, t.as_ptr(), cap.as_ptr(), MB_YESNO | MB_ICONINFORMATION) == IDYES {
        open_url(hwnd, GITHUB_URL);
    }
}

unsafe fn apply_theme(app: &mut App, idx: usize) {
    app.theme_idx = idx % THEMES.len();
    let th = &THEMES[app.theme_idx];
    if !app.bg_brush.is_null() {
        DeleteObject(app.bg_brush);
    }
    if !app.surface_brush.is_null() {
        DeleteObject(app.surface_brush);
    }
    app.bg_brush = CreateSolidBrush(th.bg);
    app.surface_brush = CreateSolidBrush(th.surface);
    InvalidateRect(app.main_hwnd, ptr::null(), 1);
    InvalidateRect(app.bar_hwnd, ptr::null(), 1);
    InvalidateRect(app.status_hwnd, ptr::null(), 1);
    InvalidateRect(app.list_hwnd, ptr::null(), 1);
}

unsafe fn layout(app: &App) {
    let mut rc = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    GetClientRect(app.main_hwnd, &mut rc);
    let w = rc.right - rc.left;
    let h = rc.bottom - rc.top;
    let bar_h = if app.fullscreen { 0 } else { 46 };
    let pl_w = if app.playlist_visible && !app.fullscreen { 260 } else { 0 };
    let video_w = (w - pl_w).max(100);
    let video_h = (h - bar_h).max(100);

    MoveWindow(app.video_hwnd, 0, 0, video_w, video_h, 1);
    MoveWindow(app.list_hwnd, video_w, 0, pl_w, video_h, 1);
    MoveWindow(app.bar_hwnd, 0, video_h, w, bar_h, 1);

    if bar_h > 0 {
        let mut x = 8;
        let bh = 30;
        let by = 8;
        for (btn, bw) in [
            (app.btn_prev, 38),
            (app.btn_play, 52),
            (app.btn_next, 38),
            (app.btn_stop, 46),
            (app.btn_repeat, 54),
            (app.btn_shuffle, 52),
            (app.btn_mute, 48),
        ] {
            MoveWindow(btn, x, by, bw, bh, 1);
            x += bw + 5;
        }
        let right_x = w - 8;
        MoveWindow(app.btn_fs, right_x - 42, by, 42, bh, 1);
        MoveWindow(app.btn_pl, right_x - 42 - 6 - 58, by, 58, bh, 1);
        let status_w = (right_x - 42 - 6 - 58 - 10 - x).max(60);
        MoveWindow(app.status_hwnd, x, by, status_w, bh, 1);
    }
}

unsafe fn play_index(app: &mut App, idx: usize) {
    if idx >= app.playlist.len() {
        return;
    }
    app.current = idx;
    let target = app.playlist[idx].clone();
    SendMessageA(app.list_hwnd, LB_SETCURSEL, idx, 0);
    let fname = Path::new(&target)
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| target.clone());
    let title = c_bytes(&format!("{fname} — LitePlay"));
    SetWindowTextA(app.main_hwnd, title.as_ptr());

    if let Some(mpv) = &app.mpv {
        mpv.cmd(&["loadfile", &target, "replace"]);
        mpv.set_str("pause", "no");
    }
}

unsafe fn add_file(app: &mut App, path: String, play: bool) {
    let fname = Path::new(&path)
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.clone());
    let cs = c_bytes(&fname);
    SendMessageA(app.list_hwnd, LB_ADDSTRING, 0, cs.as_ptr() as LPARAM);
    app.playlist.push(path);
    let idx = app.playlist.len() - 1;
    if play {
        play_index(app, idx);
    }
}

unsafe fn open_file_dialog(app: &mut App) {
    let mut buf = vec![0i8; 32768];
    let filter = b"Media Files\0*.mp4;*.mkv;*.avi;*.mov;*.wmv;*.webm;*.flv;*.m4v;*.ts;*.mp3;*.flac;*.wav;*.ogg;*.opus;*.m4a;*.aac\0All Files\0*.*\0\0";
    let mut ofn: OPENFILENAMEA = std::mem::zeroed();
    ofn.lStructSize = std::mem::size_of::<OPENFILENAMEA>() as DWORD;
    ofn.hwndOwner = app.main_hwnd;
    ofn.lpstrFilter = filter.as_ptr() as *const c_char;
    ofn.lpstrFile = buf.as_mut_ptr();
    ofn.nMaxFile = buf.len() as DWORD;
    ofn.Flags = OFN_EXPLORER | OFN_FILEMUSTEXIST | OFN_ALLOWMULTISELECT | OFN_NOCHANGEDIR;

    if GetOpenFileNameA(&mut ofn) != 0 {
        let bytes: &[u8] = std::slice::from_raw_parts(buf.as_ptr() as *const u8, buf.len());
        let mut parts = Vec::new();
        let mut start = 0;
        while start < bytes.len() {
            if let Some(rel) = bytes[start..].iter().position(|&b| b == 0) {
                if rel == 0 {
                    break;
                }
                parts.push(String::from_utf8_lossy(&bytes[start..start + rel]).into_owned());
                start += rel + 1;
            } else {
                break;
            }
        }
        if parts.len() == 1 {
            add_file(app, parts[0].clone(), true);
        } else if parts.len() > 1 {
            let dir = &parts[0];
            let first_idx = app.playlist.len();
            for name in &parts[1..] {
                add_file(app, format!("{dir}\\{name}"), false);
            }
            play_index(app, first_idx);
        }
    }
}

unsafe fn toggle_fullscreen(app: &mut App) {
    app.fullscreen = !app.fullscreen;
    ShowWindow(app.main_hwnd, if app.fullscreen { SW_MAXIMIZE } else { SW_RESTORE });
    layout(app);
}

unsafe fn next_rand(app: &mut App, max: usize) -> usize {
    if max <= 1 {
        return 0;
    }
    let mut x = app.rng_state;
    x ^= x >> 12;
    x ^= x << 25;
    x ^= x >> 27;
    app.rng_state = x;
    ((x.wrapping_mul(0x2545_f491_4f6c_dd1d)) as usize) % max
}

unsafe fn cycle_repeat(app: &mut App) {
    app.repeat_mode = (app.repeat_mode + 1) % 3;
    let label = match app.repeat_mode {
        1 => "Rpt:All",
        2 => "Rpt:One",
        _ => "Rpt:Off",
    };
    SetWindowTextA(app.btn_repeat, c_bytes(label).as_ptr());
    if let Some(m) = &app.mpv {
        m.osd(label);
    }
}

unsafe fn toggle_shuffle(app: &mut App) {
    app.shuffle = !app.shuffle;
    let label = if app.shuffle { "Shuf:On" } else { "Shuf" };
    SetWindowTextA(app.btn_shuffle, c_bytes(label).as_ptr());
    if let Some(m) = &app.mpv {
        m.osd(if app.shuffle { "Shuffle: On" } else { "Shuffle: Off" });
    }
}

unsafe fn advance_playlist(app: &mut App, manual: bool) {
    if app.playlist.is_empty() {
        return;
    }
    if !manual && app.repeat_mode == 2 {
        play_index(app, app.current);
        return;
    }
    if app.shuffle && app.playlist.len() > 1 {
        let mut next = next_rand(app, app.playlist.len());
        if next == app.current {
            next = (next + 1) % app.playlist.len();
        }
        play_index(app, next);
        return;
    }
    if app.current + 1 < app.playlist.len() {
        play_index(app, app.current + 1);
    } else if manual || app.repeat_mode == 1 {
        play_index(app, 0);
    }
}

unsafe fn build_menu(hwnd: HWND) {
    let menu = CreateMenu();

    let file = CreatePopupMenu();
    AppendMenuA(file, MF_STRING, ID_FILE_OPEN, c_bytes("&Open File(s)...\tCtrl+O").as_ptr());
    AppendMenuA(file, MF_SEPARATOR, 0, ptr::null());
    AppendMenuA(file, MF_STRING, ID_FILE_EXIT, c_bytes("E&xit\tQ").as_ptr());
    AppendMenuA(menu, MF_POPUP, file as usize, c_bytes("&File").as_ptr());

    let play = CreatePopupMenu();
    AppendMenuA(play, MF_STRING, ID_PLAY_TOGGLE, c_bytes("&Play / Pause\tSpace").as_ptr());
    AppendMenuA(play, MF_STRING, ID_PLAY_STOP, c_bytes("&Stop").as_ptr());
    AppendMenuA(play, MF_STRING, ID_PLAY_PREV, c_bytes("Pre&vious").as_ptr());
    AppendMenuA(play, MF_STRING, ID_PLAY_NEXT, c_bytes("&Next").as_ptr());
    AppendMenuA(play, MF_STRING, ID_PLAY_REPEAT, c_bytes("Cycle &Repeat\tR").as_ptr());
    AppendMenuA(play, MF_STRING, ID_PLAY_SHUFFLE, c_bytes("Toggle S&huffle\tZ").as_ptr());
    AppendMenuA(play, MF_SEPARATOR, 0, ptr::null());
    AppendMenuA(play, MF_STRING, ID_PLAY_SPEED_DOWN, c_bytes("Speed -0.25x\t[").as_ptr());
    AppendMenuA(play, MF_STRING, ID_PLAY_SPEED_UP, c_bytes("Speed +0.25x\t]").as_ptr());
    AppendMenuA(play, MF_STRING, ID_PLAY_SPEED_RESET, c_bytes("Speed 1.0x\tBackspace").as_ptr());
    AppendMenuA(play, MF_SEPARATOR, 0, ptr::null());
    AppendMenuA(play, MF_STRING, ID_PLAY_AB, c_bytes("Toggle A-B Loop\tL").as_ptr());
    AppendMenuA(play, MF_STRING, ID_PLAY_SHOT, c_bytes("Screenshot\tS").as_ptr());
    AppendMenuA(play, MF_STRING, ID_PLAY_PLAYLIST, c_bytes("Toggle Playlist\tP").as_ptr());
    AppendMenuA(play, MF_STRING, ID_PLAY_FS, c_bytes("Fullscreen\tF").as_ptr());
    AppendMenuA(menu, MF_POPUP, play as usize, c_bytes("&Playback").as_ptr());

    let themes = CreatePopupMenu();
    for (i, th) in THEMES.iter().enumerate() {
        AppendMenuA(themes, MF_STRING, ID_THEME_BASE + i, c_bytes(th.name).as_ptr());
    }
    AppendMenuA(menu, MF_POPUP, themes as usize, c_bytes("&Themes").as_ptr());

    let help = CreatePopupMenu();
    AppendMenuA(help, MF_STRING, ID_HELP_GITHUB, c_bytes("Open &GitHub Page").as_ptr());
    AppendMenuA(help, MF_STRING, ID_HELP_UPDATES, c_bytes("Check for &Updates...").as_ptr());
    AppendMenuA(help, MF_SEPARATOR, 0, ptr::null());
    AppendMenuA(help, MF_STRING, ID_HELP_ABOUT, c_bytes("&About LitePlay").as_ptr());
    AppendMenuA(menu, MF_POPUP, help as usize, c_bytes("&Help").as_ptr());

    SetMenu(hwnd, menu);
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: UINT, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_SIZE => {
            if !APP.is_null() {
                layout(&*APP);
            }
            0
        }
        WM_CTLCOLORSTATIC | WM_CTLCOLORLISTBOX => {
            if !APP.is_null() {
                let app = &*APP;
                let th = &THEMES[app.theme_idx];
                SetBkColor(wp as HDC, th.surface);
                SetTextColor(wp as HDC, th.text);
                return app.surface_brush as LRESULT;
            }
            DefWindowProcA(hwnd, msg, wp, lp)
        }
        WM_DROPFILES => {
            if !APP.is_null() {
                let app = &mut *APP;
                let hdrop = wp as HDROP;
                let count = DragQueryFileA(hdrop, 0xFFFF_FFFF, ptr::null_mut(), 0);
                let first = app.playlist.len();
                for i in 0..count {
                    let mut buf = vec![0i8; 1024];
                    let len = DragQueryFileA(hdrop, i, buf.as_mut_ptr(), 1024);
                    if len > 0 {
                        let s = CStr::from_ptr(buf.as_ptr()).to_string_lossy().into_owned();
                        add_file(app, s, false);
                    }
                }
                DragFinish(hdrop);
                if count > 0 {
                    play_index(app, first);
                }
            }
            0
        }
        WM_LBUTTONDBLCLK => {
            if !APP.is_null() {
                toggle_fullscreen(&mut *APP);
            }
            0
        }
        WM_MOUSEWHEEL => {
            if !APP.is_null() {
                let delta = ((wp >> 16) as u16) as i16;
                if let Some(mpv) = &(*APP).mpv {
                    mpv.adjust_vol(if delta > 0 { 5.0 } else { -5.0 });
                }
            }
            0
        }
        WM_KEYDOWN => {
            if !APP.is_null() {
                let app = &mut *APP;
                let ctrl = (GetKeyState(0x11) & (0x8000u16 as i16)) != 0;
                let shift = (GetKeyState(0x10) & (0x8000u16 as i16)) != 0;
                if ctrl && wp == b'O' as usize {
                    open_file_dialog(app);
                    return 0;
                }
                match wp {
                    VK_SPACE => if let Some(m) = &app.mpv { m.toggle_pause(); },
                    VK_LEFT => if let Some(m) = &app.mpv { m.seek(if ctrl { -60.0 } else if shift { -1.0 } else { -5.0 }); },
                    VK_RIGHT => if let Some(m) = &app.mpv { m.seek(if ctrl { 60.0 } else if shift { 1.0 } else { 5.0 }); },
                    VK_UP => if let Some(m) = &app.mpv { m.adjust_vol(5.0); },
                    VK_DOWN => if let Some(m) = &app.mpv { m.adjust_vol(-5.0); },
                    VK_OEM_4 => if let Some(m) = &app.mpv { m.step_speed(-0.25); },
                    VK_OEM_6 => if let Some(m) = &app.mpv { m.step_speed(0.25); },
                    VK_BACK => if let Some(m) = &app.mpv { m.set_str("speed", "1.0"); m.osd("Speed: 1.0x"); },
                    VK_OEM_PERIOD => if let Some(m) = &app.mpv { m.cmd(&["frame-step"]); },
                    VK_OEM_COMMA => if let Some(m) = &app.mpv { m.cmd(&["frame-back-step"]); },
                    VK_F11 => toggle_fullscreen(app),
                    VK_ESCAPE if app.fullscreen => toggle_fullscreen(app),
                    k if k == b'F' as usize => toggle_fullscreen(app),
                    k if k == b'M' as usize => if let Some(m) = &app.mpv { m.cmd(&["cycle", "mute"]); },
                    k if k == b'S' as usize => if let Some(m) = &app.mpv { m.cmd(&["screenshot", "video"]); m.osd("Screenshot saved"); },
                    k if k == b'V' as usize => if let Some(m) = &app.mpv { m.cmd(&["cycle", "sub-visibility"]); },
                    k if k == b'C' as usize => if let Some(m) = &app.mpv { m.cmd(&["cycle", "sub"]); },
                    k if k == b'B' as usize => if let Some(m) = &app.mpv { m.cmd(&["cycle", "audio"]); },
                    k if k == b'L' as usize => if let Some(m) = &app.mpv { m.cmd(&["ab-loop"]); m.osd("A-B Loop updated"); },
                    k if k == b'R' as usize => cycle_repeat(app),
                    k if k == b'Z' as usize => toggle_shuffle(app),
                    k if k == b'P' as usize => {
                        app.playlist_visible = !app.playlist_visible;
                        layout(app);
                    }
                    k if k == b'Q' as usize => PostQuitMessage(0),
                    _ => {}
                }
            }
            0
        }
        WM_COMMAND => {
            if !APP.is_null() {
                let app = &mut *APP;
                let id = wp & 0xFFFF;
                let notif = (wp >> 16) & 0xFFFF;
                if id == ID_LIST_PLAYLIST && notif == LBN_DBLCLK {
                    let sel = SendMessageA(app.list_hwnd, LB_GETCURSEL, 0, 0);
                    if sel >= 0 {
                        play_index(app, sel as usize);
                    }
                    return 0;
                }
                match id {
                    ID_FILE_OPEN => open_file_dialog(app),
                    ID_FILE_EXIT => PostQuitMessage(0),
                    ID_PLAY_TOGGLE => if let Some(m) = &app.mpv { m.toggle_pause(); },
                    ID_PLAY_STOP => if let Some(m) = &app.mpv { m.cmd(&["stop"]); },
                    ID_PLAY_PREV => if !app.playlist.is_empty() {
                        let prev = if app.current > 0 { app.current - 1 } else { app.playlist.len() - 1 };
                        play_index(app, prev);
                    },
                    ID_PLAY_NEXT => advance_playlist(app, true),
                    ID_PLAY_REPEAT => cycle_repeat(app),
                    ID_PLAY_SHUFFLE => toggle_shuffle(app),
                    ID_PLAY_MUTE => if let Some(m) = &app.mpv { m.cmd(&["cycle", "mute"]); },
                    ID_PLAY_FS => toggle_fullscreen(app),
                    ID_PLAY_SHOT => if let Some(m) = &app.mpv { m.cmd(&["screenshot", "video"]); m.osd("Screenshot saved"); },
                    ID_PLAY_AB => if let Some(m) = &app.mpv { m.cmd(&["ab-loop"]); m.osd("A-B Loop updated"); },
                    ID_PLAY_PLAYLIST => {
                        app.playlist_visible = !app.playlist_visible;
                        layout(app);
                    }
                    ID_PLAY_SPEED_DOWN => if let Some(m) = &app.mpv { m.step_speed(-0.25); },
                    ID_PLAY_SPEED_UP => if let Some(m) = &app.mpv { m.step_speed(0.25); },
                    ID_PLAY_SPEED_RESET => if let Some(m) = &app.mpv { m.set_str("speed", "1.0"); m.osd("Speed: 1.0x"); },
                    ID_HELP_GITHUB => open_url(hwnd, GITHUB_URL),
                    ID_HELP_UPDATES => open_url(hwnd, RELEASES_URL),
                    ID_HELP_ABOUT => show_about(hwnd),
                    x if x >= ID_THEME_BASE && x < ID_THEME_BASE + THEMES.len() => {
                        apply_theme(app, x - ID_THEME_BASE);
                    }
                    _ => {}
                }
            }
            0
        }
        WM_TIMER => {
            if !APP.is_null() {
                let app = &mut *APP;
                let mut eof = false;
                if let Some(mpv) = &app.mpv {
                    eof = mpv.get_str("eof-reached").as_deref() == Some("yes");
                    let pos = mpv.get_str("time-pos").and_then(|s| s.parse::<f64>().ok()).unwrap_or(0.0);
                    let dur = mpv.get_str("duration").and_then(|s| s.parse::<f64>().ok()).unwrap_or(0.0);
                    let vol = mpv.get_str("volume").and_then(|s| s.parse::<f64>().ok()).unwrap_or(100.0);
                    let spd = mpv.get_str("speed").and_then(|s| s.parse::<f64>().ok()).unwrap_or(1.0);
                    let txt = format!(
                        "{:02}:{:02} / {:02}:{:02}  |  {spd:.2}x  |  Vol {vol:.0}%  |  احمد 🇵🇰",
                        (pos as u64) / 60, (pos as u64) % 60,
                        (dur as u64) / 60, (dur as u64) % 60,
                    );
                    SetWindowTextA(app.status_hwnd, c_bytes(&txt).as_ptr());
                }
                if eof && !app.playlist.is_empty() {
                    advance_playlist(app, false);
                }
            }
            0
        }
        WM_DESTROY => {
            KillTimer(hwnd, 1);
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcA(hwnd, msg, wp, lp),
    }
}

fn main() {
    unsafe {
        let hinst = GetModuleHandleA(ptr::null());
        let cls = c_bytes("LitePlayWindowClass");
        let wc = WNDCLASSA {
            style: 0x0008, // CS_DBLCLKS
            lpfnWndProc: Some(wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinst,
            hIcon: ptr::null_mut(),
            hCursor: LoadCursorA(ptr::null_mut(), IDC_ARROW),
            hbrBackground: CreateSolidBrush(THEMES[0].bg),
            lpszMenuName: ptr::null(),
            lpszClassName: cls.as_ptr(),
        };
        RegisterClassA(&wc);

        let hwnd = CreateWindowExA(
            0,
            cls.as_ptr(),
            c_bytes("LitePlay v4.9.1").as_ptr(),
            WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            1080,
            660,
            ptr::null_mut(),
            ptr::null_mut(),
            hinst,
            ptr::null_mut(),
        );
        if hwnd.is_null() {
            return;
        }
        build_menu(hwnd);
        DragAcceptFiles(hwnd, 1);

        let static_cls = c_bytes("STATIC");
        let btn_cls = c_bytes("BUTTON");
        let lb_cls = c_bytes("LISTBOX");

        let video_hwnd = CreateWindowExA(0, static_cls.as_ptr(), c_bytes("").as_ptr(), WS_CHILD | WS_VISIBLE | WS_CLIPSIBLINGS, 0, 0, 800, 560, hwnd, ptr::null_mut(), hinst, ptr::null_mut());
        let bar_hwnd = CreateWindowExA(0, static_cls.as_ptr(), c_bytes("").as_ptr(), WS_CHILD | WS_VISIBLE | WS_CLIPCHILDREN, 0, 560, 1080, 46, hwnd, ptr::null_mut(), hinst, ptr::null_mut());
        let list_hwnd = CreateWindowExA(0, lb_cls.as_ptr(), c_bytes("").as_ptr(), WS_CHILD | WS_VISIBLE | WS_BORDER | WS_VSCROLL | LBS_NOTIFY | LBS_NOINTEGRALHEIGHT, 800, 0, 260, 560, hwnd, ID_LIST_PLAYLIST as HMENU, hinst, ptr::null_mut());

        let mk_btn = |label: &str, id: usize| {
            CreateWindowExA(0, btn_cls.as_ptr(), c_bytes(label).as_ptr(), WS_CHILD | WS_VISIBLE | BS_PUSHBUTTON, 0, 0, 50, 30, bar_hwnd, id as HMENU, hinst, ptr::null_mut())
        };
        let btn_prev = mk_btn("<<", ID_PLAY_PREV);
        let btn_play = mk_btn("Play", ID_PLAY_TOGGLE);
        let btn_next = mk_btn(">>", ID_PLAY_NEXT);
        let btn_stop = mk_btn("Stop", ID_PLAY_STOP);
        let btn_repeat = mk_btn("Rpt:Off", ID_PLAY_REPEAT);
        let btn_shuffle = mk_btn("Shuf", ID_PLAY_SHUFFLE);
        let btn_mute = mk_btn("Mute", ID_PLAY_MUTE);
        let btn_pl = mk_btn("List", ID_PLAY_PLAYLIST);
        let btn_fs = mk_btn("FS", ID_PLAY_FS);
        let status_hwnd = CreateWindowExA(0, static_cls.as_ptr(), c_bytes("Ready — Drop media or File > Open  |  Made with Love in Pakistan by Ahmed").as_ptr(), WS_CHILD | WS_VISIBLE | SS_CENTER | SS_CENTERIMAGE, 0, 0, 400, 30, bar_hwnd, ptr::null_mut(), hinst, ptr::null_mut());

        let mpv = Mpv::load_and_create(video_hwnd);
        if mpv.is_none() {
            let msg = c_bytes("LitePlay Windows needs libmpv-2.dll in the same folder as liteplay.exe (or in PATH).\r\n\r\nYou can grab it from:\r\nhttps://sourceforge.net/projects/mpv-player-windows/files/libmpv/\r\n\r\nCreated by Ahmed — Made with Love in Pakistan\r\nGitHub: https://github.com/Ahmad-Ali-AK/LitePlay-/");
            MessageBoxA(hwnd, msg.as_ptr(), c_bytes("libmpv-2.dll not found").as_ptr(), MB_OK | MB_ICONINFORMATION);
        }

        let app = Box::new(App {
            main_hwnd: hwnd,
            video_hwnd,
            bar_hwnd,
            status_hwnd,
            list_hwnd,
            btn_prev,
            btn_play,
            btn_next,
            btn_stop,
            btn_repeat,
            btn_shuffle,
            btn_mute,
            btn_pl,
            btn_fs,
            playlist: Vec::new(),
            current: 0,
            repeat_mode: 0,
            shuffle: false,
            rng_state: 0x9e37_79b9_7f4a_7c15,
            playlist_visible: false,
            fullscreen: false,
            theme_idx: 0,
            bg_brush: CreateSolidBrush(THEMES[0].bg),
            surface_brush: CreateSolidBrush(THEMES[0].surface),
            mpv,
        });
        APP = Box::into_raw(app);

        layout(&*APP);
        SetTimer(hwnd, 1, 1000, ptr::null_mut());
        ShowWindow(hwnd, SW_SHOW);
        UpdateWindow(hwnd);

        let args: Vec<String> = std::env::args().skip(1).collect();
        if !args.is_empty() {
            for a in args {
                add_file(&mut *APP, a, false);
            }
            play_index(&mut *APP, 0);
        }

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageA(&mut msg, ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageA(&msg);
        }

        drop(Box::from_raw(APP));
        APP = ptr::null_mut();
    }
}
