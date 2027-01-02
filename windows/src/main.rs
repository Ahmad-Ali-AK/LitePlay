#![windows_subsystem = "windows"]
#![allow(non_snake_case, dead_code)]

//! LitePlay for Windows (v4.9.8)
//! Modern frameless media player built in pure Rust + Win32 UTF-16 + GDI+ HD vector UI
//! + dynamic libmpv (zero external crates required).
//! Created by Ahmed — Made with Love in Pakistan
//! https://github.com/Ahmad-Ali-AK/LitePlay

use std::ffi::{c_char, c_int, c_void, CStr, CString};
use std::path::{Path, PathBuf};
use std::ptr;

const VERSION: &str = "4.9.9";
const APP_ICO: &[u8] = include_bytes!("../liteplay.ico");
const GITHUB_URL: &str = "https://github.com/Ahmad-Ali-AK/LitePlay";
const RELEASES_URL: &str = "https://github.com/Ahmad-Ali-AK/LitePlay/releases";

const BASE_HEADER_H: i32 = 44;
const BASE_CTRL_H: i32 = 76;
const BASE_PL_HEADER_H: i32 = 40;
const BASE_PL_DEFAULT_W: i32 = 276;
const RESIZE_BORDER: i32 = 6;

const TIMER_UI: usize = 1;
const TIMER_INTERVAL_MS: u32 = 250;
const FS_HIDE_TICKS: u32 = 10; // ~2.5s

// ============================================================
// Win32 UTF-16 FFI (zero external crates)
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
type HPEN = *mut c_void;
type HFONT = *mut c_void;
type HBITMAP = *mut c_void;
type HICON = *mut c_void;
type HCURSOR = *mut c_void;
type HDROP = *mut c_void;
type HMONITOR = *mut c_void;
type ATOM = u16;
type COLORREF = u32;

const fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
    (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
}

const fn argb(c: COLORREF, a: u8) -> u32 {
    let r = c & 0xFF;
    let g = (c >> 8) & 0xFF;
    let b = (c >> 16) & 0xFF;
    ((a as u32) << 24) | (r << 16) | (g << 8) | b
}

const fn blend(fg: COLORREF, bg: COLORREF, alpha: f32) -> COLORREF {
    let fr = (fg & 0xFF) as f32;
    let fg_ = ((fg >> 8) & 0xFF) as f32;
    let fb = ((fg >> 16) & 0xFF) as f32;
    let br = (bg & 0xFF) as f32;
    let bg_ = ((bg >> 8) & 0xFF) as f32;
    let bb = ((bg >> 16) & 0xFF) as f32;
    let inv = 1.0 - alpha;
    rgb(
        (fr * alpha + br * inv).clamp(0.0, 255.0) as u8,
        (fg_ * alpha + bg_ * inv).clamp(0.0, 255.0) as u8,
        (fb * alpha + bb * inv).clamp(0.0, 255.0) as u8,
    )
}

// Window styles
const WS_POPUP: DWORD = 0x8000_0000;
const WS_CHILD: DWORD = 0x4000_0000;
const WS_VISIBLE: DWORD = 0x1000_0000;
const WS_CLIPCHILDREN: DWORD = 0x0200_0000;
const WS_CLIPSIBLINGS: DWORD = 0x0400_0000;
const WS_THICKFRAME: DWORD = 0x0004_0000;
const WS_MINIMIZEBOX: DWORD = 0x0002_0000;
const WS_MAXIMIZEBOX: DWORD = 0x0001_0000;
const WS_SYSMENU: DWORD = 0x0008_0000;
const WS_CAPTION: DWORD = 0x00C0_0000;
const WS_BORDER: DWORD = 0x0080_0000;
const WS_VSCROLL: DWORD = 0x0020_0000;
const WS_TABSTOP: DWORD = 0x0001_0000;
const ES_AUTOHSCROLL: DWORD = 0x0080;
const BS_PUSHBUTTON: DWORD = 0x0000;
const BS_DEFPUSHBUTTON: DWORD = 0x0001;
const LBS_NOTIFY: DWORD = 0x0001;
const LBS_NOINTEGRALHEIGHT: DWORD = 0x0100;
const CS_DBLCLKS: UINT = 0x0008;

// Messages
const WM_DESTROY: UINT = 0x0002;
const WM_SIZE: UINT = 0x0005;
const WM_PAINT: UINT = 0x000F;
const WM_CLOSE: UINT = 0x0010;
const WM_ERASEBKGND: UINT = 0x0014;
const WM_GETMINMAXINFO: UINT = 0x0024;
const WM_SETFONT: UINT = 0x0030;
const WM_SETICON: UINT = 0x0080;
const ICON_SMALL: WPARAM = 0;
const ICON_BIG: WPARAM = 1;
const IMAGE_ICON: UINT = 1;
const LR_DEFAULTCOLOR: UINT = 0x0000;
const WM_NCCALCSIZE: UINT = 0x0083;
const WM_NCHITTEST: UINT = 0x0084;
const WM_KEYDOWN: UINT = 0x0100;
const WM_COMMAND: UINT = 0x0111;
const WM_TIMER: UINT = 0x0113;
const WM_CTLCOLORLISTBOX: UINT = 0x0134;
const WM_CTLCOLORSTATIC: UINT = 0x0138;
const WM_MOUSEMOVE: UINT = 0x0200;
const WM_LBUTTONDOWN: UINT = 0x0201;
const WM_LBUTTONUP: UINT = 0x0202;
const WM_LBUTTONDBLCLK: UINT = 0x0203;
const WM_MOUSEWHEEL: UINT = 0x020A;
const WM_DROPFILES: UINT = 0x0233;
const WM_MOUSELEAVE: UINT = 0x02A3;
const WM_DPICHANGED: UINT = 0x02E0;

// Hit test codes
const HTCLIENT: LRESULT = 1;
const HTCAPTION: LRESULT = 2;
const HTLEFT: LRESULT = 10;
const HTRIGHT: LRESULT = 11;
const HTTOP: LRESULT = 12;
const HTTOPLEFT: LRESULT = 13;
const HTTOPRIGHT: LRESULT = 14;
const HTBOTTOM: LRESULT = 15;
const HTBOTTOMLEFT: LRESULT = 16;
const HTBOTTOMRIGHT: LRESULT = 17;

// ShowWindow
const SW_HIDE: c_int = 0;
const SW_SHOW: c_int = 5;
const SW_MINIMIZE: c_int = 6;
const SW_MAXIMIZE: c_int = 3;
const SW_RESTORE: c_int = 9;
const SW_SHOWNOACTIVATE: c_int = 4;

// Virtual keys
const VK_BACK: usize = 0x08;
const VK_ESCAPE: usize = 0x1B;
const VK_SPACE: usize = 0x20;
const VK_LEFT: usize = 0x25;
const VK_UP: usize = 0x26;
const VK_RIGHT: usize = 0x27;
const VK_DOWN: usize = 0x28;
const VK_F11: usize = 0x7A;
const VK_OEM_4: usize = 0xDB; // [
const VK_OEM_6: usize = 0xDD; // ]
const VK_OEM_COMMA: usize = 0xBC;
const VK_OEM_PERIOD: usize = 0xBE;

// MessageBox
const MB_OK: UINT = 0x00;
const MB_ICONINFORMATION: UINT = 0x40;

// OpenFileName
const OFN_EXPLORER: DWORD = 0x0008_0000;
const OFN_FILEMUSTEXIST: DWORD = 0x0000_1000;
const OFN_ALLOWMULTISELECT: DWORD = 0x0000_0200;
const OFN_NOCHANGEDIR: DWORD = 0x0000_0008;

// ListBox
const LB_ADDSTRING: UINT = 0x0180;
const LB_RESETCONTENT: UINT = 0x0184;
const LB_SETCURSEL: UINT = 0x0186;
const LB_GETCURSEL: UINT = 0x0188;
const LBN_DBLCLK: usize = 2;

// Cursors & Stock
const IDC_ARROW: *const u16 = 32512 as *const u16;
const IDC_HAND: *const u16 = 32649 as *const u16;
const TRANSPARENT: c_int = 1;
const PS_SOLID: c_int = 0;

// DrawText flags
const DT_LEFT: UINT = 0x0000;
const DT_CENTER: UINT = 0x0001;
const DT_RIGHT: UINT = 0x0002;
const DT_VCENTER: UINT = 0x0004;
const DT_SINGLELINE: UINT = 0x0020;
const DT_NOPREFIX: UINT = 0x0800;
const DT_PATH_ELLIPSIS: UINT = 0x4000;

// Fonts
const FW_NORMAL: c_int = 400;
const FW_SEMIBOLD: c_int = 600;
const FW_BOLD: c_int = 700;
const DEFAULT_CHARSET: DWORD = 1;
const CLEARTYPE_QUALITY: DWORD = 5;

// Menus
const MF_STRING: UINT = 0x0000;
const MF_CHECKED: UINT = 0x0008;
const MF_POPUP: UINT = 0x0010;
const MF_SEPARATOR: UINT = 0x0800;
const TPM_RIGHTBUTTON: UINT = 0x0002;
const TPM_RETURNCMD: UINT = 0x0100;
const TPM_NONOTIFY: UINT = 0x0080;

// Monitor
const MONITOR_DEFAULTTONEAREST: DWORD = 2;
const TME_LEAVE: DWORD = 0x0000_0002;
const SRCCOPY: DWORD = 0x00CC_0020;
const SWP_NOZORDER: UINT = 0x0004;
const SWP_FRAMECHANGED: UINT = 0x0020;
const SWP_NOACTIVATE: UINT = 0x0010;

// Command IDs
const CMD_OPEN_FILE: usize = 1001;
const CMD_OPEN_FOLDER: usize = 1002;
const CMD_OPEN_URL: usize = 1003;
const CMD_OPEN_SUB: usize = 1004;
const CMD_QUIT: usize = 1005;

const CMD_PLAY_TOGGLE: usize = 2001;
const CMD_STOP: usize = 2002;
const CMD_PREV: usize = 2003;
const CMD_NEXT: usize = 2004;
const CMD_REWIND: usize = 2005;
const CMD_FORWARD: usize = 2006;
const CMD_REPEAT: usize = 2007;
const CMD_SHUFFLE: usize = 2008;
const CMD_AB: usize = 2009;
const CMD_SHOT: usize = 2010;
const CMD_MUTE: usize = 2011;
const CMD_FS: usize = 2012;
const CMD_PLAYLIST: usize = 2013;
const CMD_SUB_TOGGLE: usize = 2014;
const CMD_SUB_CYCLE: usize = 2015;
const CMD_AUDIO_CYCLE: usize = 2016;
const CMD_AUTO_RESUME: usize = 2017;

const CMD_ASPECT_BASE: usize = 2200;
const CMD_ROTATE_BASE: usize = 2220;
const CMD_SPEED_BASE: usize = 2300;
const CMD_BRIGHT_UP: usize = 2401;
const CMD_BRIGHT_DN: usize = 2402;
const CMD_CONTRAST_UP: usize = 2403;
const CMD_CONTRAST_DN: usize = 2404;
const CMD_SAT_UP: usize = 2405;
const CMD_SAT_DN: usize = 2406;
const CMD_EQ_RESET: usize = 2407;

const CMD_THEME_BASE: usize = 3000;
const CMD_FONT_BASE: usize = 3100;
const CMD_AUDIO_TRACK_BASE: usize = 3200;
const CMD_SUB_TRACK_BASE: usize = 3300;
const CMD_SUB_OFF: usize = 3399;

const CMD_ABOUT: usize = 4001;
const CMD_SHORTCUTS: usize = 4002;
const CMD_GITHUB: usize = 4003;
const CMD_UPDATES: usize = 4004;

const ID_LIST_PLAYLIST: usize = 5001;
const ID_URL_EDIT: usize = 5101;
const ID_URL_OK: usize = 5102;
const ID_URL_CANCEL: usize = 5103;

const SPEED_PRESETS: &[f64] = &[0.25, 0.5, 0.75, 1.0, 1.25, 1.5, 2.0, 3.0, 4.0];
const ASPECT_PRESETS: &[(&str, &str)] = &[
    ("Auto", "-1"), ("16:9", "16:9"), ("4:3", "4:3"), ("21:9", "21:9"), ("1:1", "1:1"),
];
const ROTATE_PRESETS: &[(&str, &str)] = &[
    ("0°", "0"), ("90°", "90"), ("180°", "180"), ("270°", "270"),
];
const SHORTCUT_ITEMS: &[(&str, &str)] = &[
    ("Space", "Play / Pause"),
    ("F / F11", "Toggle Fullscreen (or double-click)"),
    ("Esc", "Exit Fullscreen / Close dialog"),
    ("← / →", "Seek ±5s (Shift ±1s, Ctrl ±60s)"),
    ("↑ / ↓", "Volume ±5% (or mouse wheel)"),
    ("M", "Mute / Unmute"),
    ("[ / ]", "Speed -0.25x / +0.25x"),
    ("Backspace", "Reset Speed to 1.0x"),
    (". / ,", "Frame Step Forward / Backward"),
    ("R / Z", "Cycle Repeat / Toggle Shuffle"),
    ("L", "Set / Clear A-B Loop"),
    ("S", "Take Screenshot"),
    ("V / C / B", "Subtitles Toggle / Cycle / Audio"),
    ("P", "Toggle Playlist Sidebar"),
    ("Ctrl+O", "Open Media File(s)"),
    ("Ctrl+U", "Open Network Stream URL"),
    ("Q", "Quit LitePlay"),
];

#[repr(C)]
#[derive(Copy, Clone, Default)]
struct POINT {
    x: i32,
    y: i32,
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
struct PointF {
    x: f32,
    y: f32,
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
struct RECT {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

impl RECT {
    fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.left && x < self.right && y >= self.top && y < self.bottom
    }
    fn w(&self) -> i32 { self.right - self.left }
    fn h(&self) -> i32 { self.bottom - self.top }
    fn cx(&self) -> f32 { (self.left + self.right) as f32 * 0.5 }
    fn cy(&self) -> f32 { (self.top + self.bottom) as f32 * 0.5 }
}

#[repr(C)]
struct WNDCLASSW {
    style: UINT,
    lpfnWndProc: Option<unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> LRESULT>,
    cbClsExtra: c_int,
    cbWndExtra: c_int,
    hInstance: HINSTANCE,
    hIcon: HICON,
    hCursor: HCURSOR,
    hbrBackground: HBRUSH,
    lpszMenuName: *const u16,
    lpszClassName: *const u16,
}

#[repr(C)]
struct MSG {
    hwnd: HWND,
    message: UINT,
    wParam: WPARAM,
    lParam: LPARAM,
    time: DWORD,
    pt: POINT,
}

#[repr(C)]
struct PAINTSTRUCT {
    hdc: HDC,
    fErase: BOOL,
    rcPaint: RECT,
    fRestore: BOOL,
    fIncUpdate: BOOL,
    rgbReserved: [u8; 32],
}

#[repr(C)]
struct OPENFILENAMEW {
    lStructSize: DWORD,
    hwndOwner: HWND,
    hInstance: HINSTANCE,
    lpstrFilter: *const u16,
    lpstrCustomFilter: *mut u16,
    nMaxCustFilter: DWORD,
    nFilterIndex: DWORD,
    lpstrFile: *mut u16,
    nMaxFile: DWORD,
    lpstrFileTitle: *mut u16,
    nMaxFileTitle: DWORD,
    lpstrInitialDir: *const u16,
    lpstrTitle: *const u16,
    Flags: DWORD,
    nFileOffset: u16,
    nFileExtension: u16,
    lpstrDefExt: *const u16,
    lCustData: LPARAM,
    lpfnHook: *mut c_void,
    lpTemplateName: *const u16,
    pvReserved: *mut c_void,
    dwReserved: DWORD,
    FlagsEx: DWORD,
}

#[repr(C)]
struct BROWSEINFOW {
    hwndOwner: HWND,
    pidlRoot: *mut c_void,
    pszDisplayName: *mut u16,
    lpszTitle: *const u16,
    ulFlags: UINT,
    lpfn: *mut c_void,
    lParam: LPARAM,
    iImage: c_int,
}

#[repr(C)]
struct TRACKMOUSEEVENT {
    cbSize: DWORD,
    dwFlags: DWORD,
    hwndTrack: HWND,
    dwHoverTime: DWORD,
}

#[repr(C)]
struct MONITORINFO {
    cbSize: DWORD,
    rcMonitor: RECT,
    rcWork: RECT,
    dwFlags: DWORD,
}

#[repr(C)]
struct MINMAXINFO {
    ptReserved: POINT,
    ptMaxSize: POINT,
    ptMaxPosition: POINT,
    ptMinTrackSize: POINT,
    ptMaxTrackSize: POINT,
}

#[repr(C)]
struct NCCALCSIZE_PARAMS {
    rgrc: [RECT; 3],
    lppos: *mut c_void,
}

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(lpModuleName: *const u16) -> HMODULE;
    fn LoadLibraryA(lpLibFileName: *const u8) -> HMODULE;
    fn GetProcAddress(hModule: HMODULE, lpProcName: *const u8) -> *mut c_void;
}

#[link(name = "user32")]
extern "system" {
    fn RegisterClassW(lpWndClass: *const WNDCLASSW) -> ATOM;
    fn CreateWindowExW(
        dwExStyle: DWORD,
        lpClassName: *const u16,
        lpWindowName: *const u16,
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
    fn DestroyWindow(hWnd: HWND) -> BOOL;
    fn ShowWindow(hWnd: HWND, nCmdShow: c_int) -> BOOL;
    fn UpdateWindow(hWnd: HWND) -> BOOL;
    fn GetMessageW(lpMsg: *mut MSG, hWnd: HWND, min: UINT, max: UINT) -> BOOL;
    fn TranslateMessage(lpMsg: *const MSG) -> BOOL;
    fn DispatchMessageW(lpMsg: *const MSG) -> LRESULT;
    fn DefWindowProcW(hWnd: HWND, msg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
    fn PostQuitMessage(nExitCode: c_int);
    fn GetClientRect(hWnd: HWND, lpRect: *mut RECT) -> BOOL;
    fn GetWindowRect(hWnd: HWND, lpRect: *mut RECT) -> BOOL;
    fn MoveWindow(hWnd: HWND, x: c_int, y: c_int, w: c_int, h: c_int, repaint: BOOL) -> BOOL;
    fn SetWindowPos(hWnd: HWND, after: HWND, x: c_int, y: c_int, cx: c_int, cy: c_int, flags: UINT) -> BOOL;
    fn SetWindowTextW(hWnd: HWND, lpString: *const u16) -> BOOL;
    fn GetWindowTextW(hWnd: HWND, lpString: *mut u16, nMaxCount: c_int) -> c_int;
    fn SendMessageW(hWnd: HWND, msg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
    fn LoadCursorW(hInstance: HINSTANCE, lpCursorName: *const u16) -> HCURSOR;
    fn LoadImageW(hInst: HINSTANCE, name: *const u16, kind: UINT, cx: c_int, cy: c_int, fuLoad: UINT) -> *mut c_void;
    fn CreateIconFromResourceEx(
        presbits: *const u8,
        dwResSize: DWORD,
        fIcon: BOOL,
        dwVer: DWORD,
        cxDesired: c_int,
        cyDesired: c_int,
        Flags: UINT,
    ) -> HICON;
    fn SetCursor(hCursor: HCURSOR) -> HCURSOR;
    fn MessageBoxW(hWnd: HWND, lpText: *const u16, lpCaption: *const u16, uType: UINT) -> c_int;
    fn CreatePopupMenu() -> HMENU;
    fn DestroyMenu(hMenu: HMENU) -> BOOL;
    fn AppendMenuW(hMenu: HMENU, uFlags: UINT, uIDNewItem: usize, lpNewItem: *const u16) -> BOOL;
    fn TrackPopupMenu(hMenu: HMENU, uFlags: UINT, x: c_int, y: c_int, nReserved: c_int, hWnd: HWND, prcRect: *const RECT) -> BOOL;
    fn ClientToScreen(hWnd: HWND, lpPoint: *mut POINT) -> BOOL;
    fn GetCursorPos(lpPoint: *mut POINT) -> BOOL;
    fn SetTimer(hWnd: HWND, nIDEvent: usize, uElapse: UINT, lpTimerFunc: *mut c_void) -> usize;
    fn KillTimer(hWnd: HWND, uIDEvent: usize) -> BOOL;
    fn InvalidateRect(hWnd: HWND, lpRect: *const RECT, bErase: BOOL) -> BOOL;
    fn GetKeyState(nVirtKey: c_int) -> i16;
    fn BeginPaint(hWnd: HWND, lpPaint: *mut PAINTSTRUCT) -> HDC;
    fn EndPaint(hWnd: HWND, lpPaint: *const PAINTSTRUCT) -> BOOL;
    fn FillRect(hdc: HDC, lprc: *const RECT, hbr: HBRUSH) -> c_int;
    fn DrawTextW(hdc: HDC, lpchText: *const u16, cchText: c_int, lprc: *mut RECT, format: UINT) -> c_int;
    fn SetCapture(hWnd: HWND) -> HWND;
    fn ReleaseCapture() -> BOOL;
    fn SetFocus(hWnd: HWND) -> HWND;
    fn IsZoomed(hWnd: HWND) -> BOOL;
    fn EnableWindow(hWnd: HWND, bEnable: BOOL) -> BOOL;
    fn MonitorFromWindow(hwnd: HWND, dwFlags: DWORD) -> HMONITOR;
    fn GetMonitorInfoW(hMonitor: HMONITOR, lpmi: *mut MONITORINFO) -> BOOL;
    fn TrackMouseEvent(lpEventTrack: *mut TRACKMOUSEEVENT) -> BOOL;
    fn GetSystemMetrics(nIndex: c_int) -> c_int;
}

#[link(name = "gdi32")]
extern "system" {
    fn CreateSolidBrush(color: COLORREF) -> HBRUSH;
    fn CreatePen(iStyle: c_int, cWidth: c_int, color: COLORREF) -> HPEN;
    fn CreateFontW(
        cHeight: c_int,
        cWidth: c_int,
        cEscapement: c_int,
        cOrientation: c_int,
        cWeight: c_int,
        bItalic: DWORD,
        bUnderline: DWORD,
        bStrikeOut: DWORD,
        iCharSet: DWORD,
        iOutPrecision: DWORD,
        iClipPrecision: DWORD,
        iQuality: DWORD,
        iPitchAndFamily: DWORD,
        pszFaceName: *const u16,
    ) -> HFONT;
    fn SelectObject(hdc: HDC, h: *mut c_void) -> *mut c_void;
    fn DeleteObject(ho: *mut c_void) -> BOOL;
    fn SetBkColor(hdc: HDC, color: COLORREF) -> COLORREF;
    fn SetBkMode(hdc: HDC, mode: c_int) -> c_int;
    fn SetTextColor(hdc: HDC, color: COLORREF) -> COLORREF;
    fn MoveToEx(hdc: HDC, x: c_int, y: c_int, lppt: *mut POINT) -> BOOL;
    fn LineTo(hdc: HDC, x: c_int, y: c_int) -> BOOL;
    fn CreateCompatibleDC(hdc: HDC) -> HDC;
    fn DeleteDC(hdc: HDC) -> BOOL;
    fn CreateCompatibleBitmap(hdc: HDC, cx: c_int, cy: c_int) -> HBITMAP;
    fn BitBlt(hdc: HDC, x: c_int, y: c_int, cx: c_int, cy: c_int, hdcSrc: HDC, x1: c_int, y1: c_int, rop: DWORD) -> BOOL;
}

#[link(name = "comdlg32")]
extern "system" {
    fn GetOpenFileNameW(lpofn: *mut OPENFILENAMEW) -> BOOL;
}

#[link(name = "shell32")]
extern "system" {
    fn DragAcceptFiles(hWnd: HWND, fAccept: BOOL);
    fn DragQueryFileW(hDrop: HDROP, iFile: UINT, lpszFile: *mut u16, cch: UINT) -> UINT;
    fn DragFinish(hDrop: HDROP);
    fn ShellExecuteW(
        hwnd: HWND,
        lpOperation: *const u16,
        lpFile: *const u16,
        lpParameters: *const u16,
        lpDirectory: *const u16,
        nShowCmd: c_int,
    ) -> HINSTANCE;
    fn SHBrowseForFolderW(lpbi: *mut BROWSEINFOW) -> *mut c_void;
    fn SHGetPathFromIDListW(pidl: *const c_void, pszPath: *mut u16) -> BOOL;
}

#[link(name = "ole32")]
extern "system" {
    fn CoTaskMemFree(pv: *mut c_void);
}

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn from_wide(buf: &[u16]) -> String {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

fn c_bytes(s: &str) -> Vec<u8> {
    let mut v = s.as_bytes().to_vec();
    v.push(0);
    v
}

// ============================================================
// Dynamic DPI Awareness (Per-Monitor v2 with fallback)
// ============================================================

unsafe fn enable_dpi_awareness() {
    let user32 = LoadLibraryA(b"user32.dll\0".as_ptr());
    if user32.is_null() {
        return;
    }
    let p_ctx = GetProcAddress(user32, b"SetProcessDpiAwarenessContext\0".as_ptr());
    if !p_ctx.is_null() {
        let f: unsafe extern "system" fn(isize) -> BOOL = std::mem::transmute(p_ctx);
        if f(-4isize /* DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2 */) != 0 {
            return;
        }
    }
    let p_old = GetProcAddress(user32, b"SetProcessDPIAware\0".as_ptr());
    if !p_old.is_null() {
        let f: unsafe extern "system" fn() -> BOOL = std::mem::transmute(p_old);
        f();
    }
}

unsafe fn query_window_dpi(hwnd: HWND) -> i32 {
    let user32 = LoadLibraryA(b"user32.dll\0".as_ptr());
    if !user32.is_null() {
        let p = GetProcAddress(user32, b"GetDpiForWindow\0".as_ptr());
        if !p.is_null() {
            let f: unsafe extern "system" fn(HWND) -> UINT = std::mem::transmute(p);
            let d = f(hwnd) as i32;
            if d >= 72 {
                return d;
            }
        }
    }
    96
}

// ============================================================
// Dynamic GDI+ Anti-Aliased HD Vector Engine (zero extra libs!)
// ============================================================

#[repr(C)]
struct GdiplusStartupInput {
    gdiplus_version: u32,
    debug_event_callback: *mut c_void,
    suppress_background_thread: BOOL,
    suppress_external_codecs: BOOL,
}

type GpStartupFn = unsafe extern "system" fn(*mut usize, *const GdiplusStartupInput, *mut c_void) -> i32;
type GpShutdownFn = unsafe extern "system" fn(usize);
type GpCreateFromHDCFn = unsafe extern "system" fn(HDC, *mut *mut c_void) -> i32;
type GpDeleteGraphicsFn = unsafe extern "system" fn(*mut c_void) -> i32;
type GpSetModeFn = unsafe extern "system" fn(*mut c_void, i32) -> i32;
type GpCreateSolidFillFn = unsafe extern "system" fn(u32, *mut *mut c_void) -> i32;
type GpDeleteBrushFn = unsafe extern "system" fn(*mut c_void) -> i32;
type GpCreatePen1Fn = unsafe extern "system" fn(u32, f32, i32, *mut *mut c_void) -> i32;
type GpDeletePenFn = unsafe extern "system" fn(*mut c_void) -> i32;
type GpSetPenCapFn = unsafe extern "system" fn(*mut c_void, i32) -> i32;
type GpDrawLineFn = unsafe extern "system" fn(*mut c_void, *mut c_void, f32, f32, f32, f32) -> i32;
type GpDrawLinesFn = unsafe extern "system" fn(*mut c_void, *mut c_void, *const PointF, c_int) -> i32;
type GpDrawArcFn = unsafe extern "system" fn(*mut c_void, *mut c_void, f32, f32, f32, f32, f32, f32) -> i32;
type GpDrawEllipseFn = unsafe extern "system" fn(*mut c_void, *mut c_void, f32, f32, f32, f32) -> i32;
type GpFillEllipseFn = unsafe extern "system" fn(*mut c_void, *mut c_void, f32, f32, f32, f32) -> i32;
type GpFillPolygonFn = unsafe extern "system" fn(*mut c_void, *mut c_void, *const PointF, c_int, i32) -> i32;
type GpCreatePathFn = unsafe extern "system" fn(i32, *mut *mut c_void) -> i32;
type GpDeletePathFn = unsafe extern "system" fn(*mut c_void) -> i32;
type GpAddPathArcFn = unsafe extern "system" fn(*mut c_void, f32, f32, f32, f32, f32, f32) -> i32;
type GpClosePathFigureFn = unsafe extern "system" fn(*mut c_void) -> i32;
type GpFillPathFn = unsafe extern "system" fn(*mut c_void, *mut c_void, *mut c_void) -> i32;
type GpDrawPathFn = unsafe extern "system" fn(*mut c_void, *mut c_void, *mut c_void) -> i32;

struct GdiPlus {
    token: usize,
    shutdown: GpShutdownFn,
    create_from_hdc: GpCreateFromHDCFn,
    delete_graphics: GpDeleteGraphicsFn,
    set_smoothing_mode: GpSetModeFn,
    set_pixel_offset_mode: GpSetModeFn,
    create_solid_fill: GpCreateSolidFillFn,
    delete_brush: GpDeleteBrushFn,
    create_pen1: GpCreatePen1Fn,
    delete_pen: GpDeletePenFn,
    set_pen_start_cap: GpSetPenCapFn,
    set_pen_end_cap: GpSetPenCapFn,
    set_pen_line_join: GpSetPenCapFn,
    draw_line: GpDrawLineFn,
    draw_lines: GpDrawLinesFn,
    draw_arc: GpDrawArcFn,
    draw_ellipse: GpDrawEllipseFn,
    fill_ellipse: GpFillEllipseFn,
    fill_polygon: GpFillPolygonFn,
    create_path: GpCreatePathFn,
    delete_path: GpDeletePathFn,
    add_path_arc: GpAddPathArcFn,
    close_path_figure: GpClosePathFigureFn,
    fill_path: GpFillPathFn,
    draw_path: GpDrawPathFn,
}

impl GdiPlus {
    unsafe fn load() -> Option<Self> {
        let dll = LoadLibraryA(b"gdiplus.dll\0".as_ptr());
        if dll.is_null() {
            return None;
        }
        macro_rules! sym {
            ($name:literal) => {{
                let p = GetProcAddress(dll, concat!($name, "\0").as_ptr());
                if p.is_null() { return None; }
                std::mem::transmute(p)
            }};
        }
        let startup: GpStartupFn = sym!("GdiplusStartup");
        let input = GdiplusStartupInput {
            gdiplus_version: 1,
            debug_event_callback: ptr::null_mut(),
            suppress_background_thread: 0,
            suppress_external_codecs: 0,
        };
        let mut token: usize = 0;
        if startup(&mut token, &input, ptr::null_mut()) != 0 {
            return None;
        }
        Some(Self {
            token,
            shutdown: sym!("GdiplusShutdown"),
            create_from_hdc: sym!("GdipCreateFromHDC"),
            delete_graphics: sym!("GdipDeleteGraphics"),
            set_smoothing_mode: sym!("GdipSetSmoothingMode"),
            set_pixel_offset_mode: sym!("GdipSetPixelOffsetMode"),
            create_solid_fill: sym!("GdipCreateSolidFill"),
            delete_brush: sym!("GdipDeleteBrush"),
            create_pen1: sym!("GdipCreatePen1"),
            delete_pen: sym!("GdipDeletePen"),
            set_pen_start_cap: sym!("GdipSetPenStartCap"),
            set_pen_end_cap: sym!("GdipSetPenEndCap"),
            set_pen_line_join: sym!("GdipSetPenLineJoin"),
            draw_line: sym!("GdipDrawLine"),
            draw_lines: sym!("GdipDrawLines"),
            draw_arc: sym!("GdipDrawArc"),
            draw_ellipse: sym!("GdipDrawEllipse"),
            fill_ellipse: sym!("GdipFillEllipse"),
            fill_polygon: sym!("GdipFillPolygon"),
            create_path: sym!("GdipCreatePath"),
            delete_path: sym!("GdipDeletePath"),
            add_path_arc: sym!("GdipAddPathArc"),
            close_path_figure: sym!("GdipClosePathFigure"),
            fill_path: sym!("GdipFillPath"),
            draw_path: sym!("GdipDrawPath"),
        })
    }

    unsafe fn begin(&self, hdc: HDC) -> *mut c_void {
        let mut g = ptr::null_mut();
        (self.create_from_hdc)(hdc, &mut g);
        if !g.is_null() {
            (self.set_smoothing_mode)(g, 4); // SmoothingModeAntiAlias
            (self.set_pixel_offset_mode)(g, 4); // PixelOffsetModeHalf (crisp vectors)
        }
        g
    }

    unsafe fn end(&self, g: *mut c_void) {
        if !g.is_null() {
            (self.delete_graphics)(g);
        }
    }

    unsafe fn pen(&self, color: COLORREF, alpha: u8, width: f32) -> *mut c_void {
        let mut p = ptr::null_mut();
        (self.create_pen1)(argb(color, alpha), width, 2 /* UnitPixel */, &mut p);
        if !p.is_null() {
            (self.set_pen_start_cap)(p, 2); // LineCapRound
            (self.set_pen_end_cap)(p, 2); // LineCapRound
            (self.set_pen_line_join)(p, 2); // LineJoinRound
        }
        p
    }

    unsafe fn brush(&self, color: COLORREF, alpha: u8) -> *mut c_void {
        let mut b = ptr::null_mut();
        (self.create_solid_fill)(argb(color, alpha), &mut b);
        b
    }

    unsafe fn round_rect(&self, g: *mut c_void, rc: &RECT, radius: f32, fill: Option<(COLORREF, u8)>, stroke: Option<(COLORREF, u8, f32)>) {
        if g.is_null() { return; }
        let x = rc.left as f32;
        let y = rc.top as f32;
        let w = (rc.w() as f32).max(1.0);
        let h = (rc.h() as f32).max(1.0);
        let d = (radius * 2.0).min(w).min(h);
        if d <= 0.5 {
            if let Some((c, a)) = fill {
                let b = self.brush(c, a);
                let mut path = ptr::null_mut();
                (self.create_path)(0, &mut path);
                let pts = [
                    PointF { x, y }, PointF { x: x + w, y },
                    PointF { x: x + w, y: y + h }, PointF { x, y: y + h },
                ];
                (self.fill_polygon)(g, b, pts.as_ptr(), 4, 0);
                if !path.is_null() { (self.delete_path)(path); }
                (self.delete_brush)(b);
            }
            if let Some((c, a, sw)) = stroke {
                let p = self.pen(c, a, sw);
                let pts = [
                    PointF { x, y }, PointF { x: x + w, y },
                    PointF { x: x + w, y: y + h }, PointF { x, y: y + h },
                    PointF { x, y },
                ];
                (self.draw_lines)(g, p, pts.as_ptr(), 5);
                (self.delete_pen)(p);
            }
            return;
        }
        let mut path = ptr::null_mut();
        (self.create_path)(0, &mut path);
        if path.is_null() { return; }
        (self.add_path_arc)(path, x, y, d, d, 180.0, 90.0);
        (self.add_path_arc)(path, x + w - d, y, d, d, 270.0, 90.0);
        (self.add_path_arc)(path, x + w - d, y + h - d, d, d, 0.0, 90.0);
        (self.add_path_arc)(path, x, y + h - d, d, d, 90.0, 90.0);
        (self.close_path_figure)(path);
        if let Some((c, a)) = fill {
            let b = self.brush(c, a);
            (self.fill_path)(g, b, path);
            (self.delete_brush)(b);
        }
        if let Some((c, a, sw)) = stroke {
            let p = self.pen(c, a, sw);
            (self.draw_path)(g, p, path);
            (self.delete_pen)(p);
        }
        (self.delete_path)(path);
    }

    unsafe fn circle(&self, g: *mut c_void, cx: f32, cy: f32, r: f32, fill: Option<(COLORREF, u8)>, stroke: Option<(COLORREF, u8, f32)>) {
        if g.is_null() { return; }
        if let Some((c, a)) = fill {
            let b = self.brush(c, a);
            (self.fill_ellipse)(g, b, cx - r, cy - r, r * 2.0, r * 2.0);
            (self.delete_brush)(b);
        }
        if let Some((c, a, sw)) = stroke {
            let p = self.pen(c, a, sw);
            (self.draw_ellipse)(g, p, cx - r, cy - r, r * 2.0, r * 2.0);
            (self.delete_pen)(p);
        }
    }

    unsafe fn line(&self, g: *mut c_void, x1: f32, y1: f32, x2: f32, y2: f32, c: COLORREF, w: f32) {
        let p = self.pen(c, 255, w);
        (self.draw_line)(g, p, x1, y1, x2, y2);
        (self.delete_pen)(p);
    }

    unsafe fn lines(&self, g: *mut c_void, pts: &[PointF], c: COLORREF, w: f32) {
        let p = self.pen(c, 255, w);
        (self.draw_lines)(g, p, pts.as_ptr(), pts.len() as c_int);
        (self.delete_pen)(p);
    }

    unsafe fn fill_poly(&self, g: *mut c_void, pts: &[PointF], c: COLORREF) {
        let b = self.brush(c, 255);
        (self.fill_polygon)(g, b, pts.as_ptr(), pts.len() as c_int, 0);
        (self.delete_brush)(b);
    }

    unsafe fn arc(&self, g: *mut c_void, cx: f32, cy: f32, r: f32, start: f32, sweep: f32, c: COLORREF, w: f32) {
        let p = self.pen(c, 255, w);
        (self.draw_arc)(g, p, cx - r, cy - r, r * 2.0, r * 2.0, start, sweep);
        (self.delete_pen)(p);
    }
}

impl Drop for GdiPlus {
    fn drop(&mut self) {
        unsafe {
            if self.token != 0 {
                (self.shutdown)(self.token);
            }
        }
    }
}

// ============================================================
// Themes & Fonts (exact match to Linux LitePlay)
// ============================================================

struct Theme {
    id: &'static str,
    name: &'static str,
    bg: COLORREF,
    surface: COLORREF,
    panel: COLORREF,
    border: COLORREF,
    hover: COLORREF,
    text: COLORREF,
    muted: COLORREF,
    accent: COLORREF,
    accent_fg: COLORREF,
}

const THEMES: &[Theme] = &[
    Theme {
        id: "obsidian", name: "Black Obsidian",
        bg: rgb(0, 0, 0), surface: rgb(10, 10, 12), panel: rgb(6, 6, 8),
        border: rgb(31, 33, 38), hover: rgb(24, 26, 32), text: rgb(240, 242, 245),
        muted: rgb(156, 163, 175), accent: rgb(229, 231, 235), accent_fg: rgb(10, 10, 12),
    },
    Theme {
        id: "chinar-frost", name: "Chinar Frost",
        bg: rgb(238, 242, 246), surface: rgb(248, 250, 252), panel: rgb(230, 236, 242),
        border: rgb(203, 213, 225), hover: rgb(220, 228, 238), text: rgb(24, 33, 47),
        muted: rgb(82, 96, 116), accent: rgb(184, 29, 56), accent_fg: rgb(255, 255, 255),
    },
    Theme {
        id: "granite-autumn", name: "Granite Autumn",
        bg: rgb(22, 25, 30), surface: rgb(31, 35, 42), panel: rgb(26, 30, 36),
        border: rgb(47, 53, 64), hover: rgb(42, 48, 58), text: rgb(233, 237, 242),
        muted: rgb(152, 162, 179), accent: rgb(217, 138, 43), accent_fg: rgb(22, 25, 30),
    },
    Theme {
        id: "kumrat-pine", name: "Kumrat Pine",
        bg: rgb(11, 21, 17), surface: rgb(17, 32, 26), panel: rgb(14, 26, 21),
        border: rgb(31, 55, 45), hover: rgb(25, 45, 37), text: rgb(227, 240, 235),
        muted: rgb(143, 179, 165), accent: rgb(110, 196, 167), accent_fg: rgb(11, 21, 17),
    },
    Theme {
        id: "makran-ochre", name: "Makran Ochre",
        bg: rgb(27, 18, 15), surface: rgb(38, 26, 21), panel: rgb(32, 21, 17),
        border: rgb(61, 42, 34), hover: rgb(51, 34, 28), text: rgb(243, 231, 222),
        muted: rgb(184, 159, 144), accent: rgb(45, 157, 154), accent_fg: rgb(255, 255, 255),
    },
    Theme {
        id: "quds-olive", name: "Quds Olive",
        bg: rgb(20, 23, 18), surface: rgb(30, 34, 26), panel: rgb(25, 28, 22),
        border: rgb(49, 55, 42), hover: rgb(39, 45, 33), text: rgb(236, 232, 218),
        muted: rgb(164, 170, 150), accent: rgb(125, 148, 77), accent_fg: rgb(255, 255, 255),
    },
    Theme {
        id: "isfahan-turquoise", name: "Isfahan Turquoise",
        bg: rgb(11, 23, 34), surface: rgb(18, 35, 51), panel: rgb(14, 29, 43),
        border: rgb(31, 58, 82), hover: rgb(24, 48, 68), text: rgb(232, 242, 247),
        muted: rgb(138, 176, 196), accent: rgb(27, 179, 184), accent_fg: rgb(7, 19, 26),
    },
    Theme {
        id: "diriyah-gold", name: "Diriyah Gold",
        bg: rgb(24, 19, 13), surface: rgb(35, 28, 19), panel: rgb(29, 23, 16),
        border: rgb(60, 48, 32), hover: rgb(48, 38, 25), text: rgb(244, 236, 220),
        muted: rgb(181, 164, 137), accent: rgb(212, 162, 76), accent_fg: rgb(24, 19, 13),
    },
    Theme {
        id: "anatolian-crimson", name: "Anatolian Crimson",
        bg: rgb(19, 21, 26), surface: rgb(28, 32, 40), panel: rgb(23, 26, 33),
        border: rgb(47, 52, 66), hover: rgb(38, 43, 54), text: rgb(238, 240, 244),
        muted: rgb(154, 162, 179), accent: rgb(214, 40, 57), accent_fg: rgb(255, 255, 255),
    },
];

struct FontPreset {
    id: &'static str,
    name: &'static str,
    face: &'static str,
}

const FONTS: &[FontPreset] = &[
    FontPreset { id: "default", name: "System Sans", face: "Segoe UI" },
    FontPreset { id: "dejavu", name: "DejaVu Sans", face: "DejaVu Sans" },
    FontPreset { id: "liberation", name: "Liberation Sans", face: "Arial" },
    FontPreset { id: "serif", name: "Editorial Serif", face: "Georgia" },
    FontPreset { id: "mono", name: "Noto Mono", face: "Consolas" },
];

// ============================================================
// Config persistence (%APPDATA%\LitePlay\config.ini)
// ============================================================

struct Config {
    theme_idx: usize,
    font_idx: usize,
    volume: f64,
    repeat_mode: u8,
    shuffle: bool,
    auto_resume: bool,
    last_file: String,
    last_pos: f64,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            theme_idx: 7, // Diriyah Gold
            font_idx: 0,
            volume: 80.0,
            repeat_mode: 0,
            shuffle: false,
            auto_resume: false,
            last_file: String::new(),
            last_pos: 0.0,
        }
    }
}

fn config_path() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .or_else(|| std::env::var_os("LOCALAPPDATA"))
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("LitePlay");
    let _ = std::fs::create_dir_all(&base);
    base.join("config.ini")
}

impl Config {
    fn load() -> Self {
        let mut cfg = Self::default();
        let Ok(content) = std::fs::read_to_string(config_path()) else { return cfg; };
        for line in content.lines() {
            let Some((k, v)) = line.split_once('=') else { continue };
            let (k, v) = (k.trim(), v.trim());
            match k {
                "theme" => if let Some(i) = THEMES.iter().position(|t| t.id == v) { cfg.theme_idx = i; },
                "font" => if let Some(i) = FONTS.iter().position(|f| f.id == v) { cfg.font_idx = i; },
                "volume" => if let Ok(x) = v.parse::<f64>() { cfg.volume = x.clamp(0.0, 150.0); },
                "repeat" => cfg.repeat_mode = match v { "all" | "1" => 1, "one" | "2" => 2, _ => 0 },
                "shuffle" => cfg.shuffle = v == "1" || v == "true",
                "auto_resume" => cfg.auto_resume = v == "1" || v == "true",
                "last_file" => cfg.last_file = v.to_string(),
                "last_pos" => if let Ok(x) = v.parse::<f64>() { cfg.last_pos = x.max(0.0); },
                _ => {}
            }
        }
        cfg
    }

    fn save(&self) {
        let rep = match self.repeat_mode { 1 => "all", 2 => "one", _ => "off" };
        let text = format!(
            "theme={}\nfont={}\nvolume={:.0}\nrepeat={}\nshuffle={}\nauto_resume={}\nlast_file={}\nlast_pos={:.1}\n",
            THEMES[self.theme_idx].id,
            FONTS[self.font_idx].id,
            self.volume,
            rep,
            if self.shuffle { 1 } else { 0 },
            if self.auto_resume { 1 } else { 0 },
            self.last_file,
            self.last_pos,
        );
        let _ = std::fs::write(config_path(), text);
    }
}

// ============================================================
// Dynamic libmpv loader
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

struct TrackInfo {
    id: i32,
    kind: String,
    label: String,
    selected: bool,
}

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
        .map(PathBuf::from)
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
    unsafe fn load_and_create(video_hwnd: HWND, init_vol: f64) -> Option<Self> {
        let mut dll: HMODULE = ptr::null_mut();
        #[cfg(feature = "bundled-codecs")]
        { dll = load_embedded_libmpv(); }
        if dll.is_null() {
            for name in [b"libmpv-2.dll\0".as_ptr(), b"mpv-2.dll\0".as_ptr(), b"mpv-1.dll\0".as_ptr()] {
                dll = LoadLibraryA(name);
                if !dll.is_null() { break; }
            }
        }
        if dll.is_null() { return None; }
        let get = |sym: &[u8]| -> *mut c_void { GetProcAddress(dll, sym.as_ptr()) };
        let (p_create, p_init, p_destroy, p_set_opt, p_set_prop, p_get_prop, p_free, p_cmd) = (
            get(b"mpv_create\0"), get(b"mpv_initialize\0"), get(b"mpv_terminate_destroy\0"),
            get(b"mpv_set_option_string\0"), get(b"mpv_set_property_string\0"),
            get(b"mpv_get_property_string\0"), get(b"mpv_free\0"), get(b"mpv_command\0"),
        );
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
        if handle.is_null() { return None; }

        let wid = CString::new((video_hwnd as usize).to_string()).unwrap();
        let vol = CString::new(format!("{:.0}", init_vol.clamp(0.0, 150.0))).unwrap();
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
        set_opt(handle, c"demuxer-max-bytes".as_ptr(), c"32MiB".as_ptr());
        set_opt(handle, c"demuxer-max-back-bytes".as_ptr(), c"8MiB".as_ptr());
        set_opt(handle, c"keep-open".as_ptr(), c"yes".as_ptr());
        set_opt(handle, c"idle".as_ptr(), c"yes".as_ptr());
        set_opt(handle, c"osc".as_ptr(), c"no".as_ptr());
        set_opt(handle, c"volume".as_ptr(), vol.as_ptr());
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
        if p.is_null() { return None; }
        let s = CStr::from_ptr(p).to_string_lossy().into_owned();
        (self.free)(p as *mut c_void);
        Some(s)
    }

    unsafe fn get_f64(&self, key: &str) -> Option<f64> {
        self.get_str(key)?.parse::<f64>().ok()
    }

    unsafe fn osd(&self, msg: &str) { self.cmd(&["show-text", msg, "1600"]); }
    unsafe fn toggle_pause(&self) { self.cmd(&["cycle", "pause"]); }
    unsafe fn seek_rel(&self, sec: f64) { self.cmd(&["seek", &format!("{sec:.1}"), "relative"]); }
    unsafe fn seek_abs(&self, sec: f64) { self.cmd(&["seek", &format!("{sec:.2}"), "absolute"]); }

    unsafe fn adjust_eq(&self, prop: &str, delta: i32) {
        let cur = self.get_f64(prop).unwrap_or(0.0) as i32;
        let next = (cur + delta).clamp(-100, 100);
        self.set_str(prop, &next.to_string());
        self.osd(&format!("{prop}: {next}"));
    }

    unsafe fn list_tracks(&self) -> Vec<TrackInfo> {
        let count = self.get_f64("track-list/count").unwrap_or(0.0) as usize;
        let mut out = Vec::new();
        for i in 0..count {
            let kind = self.get_str(&format!("track-list/{i}/type")).unwrap_or_default();
            if kind != "audio" && kind != "sub" { continue; }
            let id = self.get_f64(&format!("track-list/{i}/id")).unwrap_or(0.0) as i32;
            let title = self.get_str(&format!("track-list/{i}/title")).unwrap_or_default();
            let lang = self.get_str(&format!("track-list/{i}/lang")).unwrap_or_default();
            let selected = self.get_str(&format!("track-list/{i}/selected")).as_deref() == Some("yes");
            let label = match (!title.is_empty(), !lang.is_empty()) {
                (true, true) => format!("{id}: {title} ({lang})"),
                (true, false) => format!("{id}: {title}"),
                (false, true) => format!("{id}: {lang}"),
                (false, false) => format!("Track {id}"),
            };
            out.push(TrackInfo { id, kind, label, selected });
        }
        out
    }
}

impl Drop for Mpv {
    fn drop(&mut self) {
        unsafe {
            if !self.handle.is_null() { (self.destroy)(self.handle); }
        }
    }
}

// ============================================================
// UI Buttons & Hit Boxes
// ============================================================

#[derive(Copy, Clone, PartialEq, Eq)]
enum BtnId {
    None,
    HdrOpenFile, HdrOpenFolder, HdrOpenUrl, HdrTheme, HdrAbout, HdrHelp,
    HdrPlaylist, HdrMenu, HdrMin, HdrMax, HdrClose,
    SeekBar, TimeRight,
    Prev, Rewind, Play, Forward, Next, Stop, Repeat, Shuffle,
    Sub, Speed, AbLoop, Screenshot, Mute, VolSlider, Fullscreen,
    PlAdd, PlFolder, PlClear, PlClose,
    AboutAutoResume, AboutGithub, AboutShortcuts, AboutUpdates, AboutClose,
    ScClose,
}

#[derive(Copy, Clone)]
struct HitBox { id: BtnId, rc: RECT }

// ============================================================
// App State
// ============================================================

struct App {
    hinst: HINSTANCE,
    dpi: i32,
    gp: Option<GdiPlus>,
    main_hwnd: HWND,
    header_hwnd: HWND,
    video_hwnd: HWND,
    ctrl_hwnd: HWND,
    pl_hwnd: HWND,
    pl_hdr_hwnd: HWND,
    list_hwnd: HWND,
    url_dlg_hwnd: HWND,
    url_edit_hwnd: HWND,
    about_hwnd: HWND,
    shortcuts_hwnd: HWND,

    font_ui: HFONT,
    font_title: HFONT,
    font_big: HFONT,
    font_small: HFONT,
    font_mono: HFONT,
    font_badge: HFONT,
    bg_brush: HBRUSH,
    panel_brush: HBRUSH,

    hdr_hits: Vec<HitBox>,
    ctrl_hits: Vec<HitBox>,
    pl_hits: Vec<HitBox>,
    about_hits: Vec<HitBox>,
    sc_hits: Vec<HitBox>,
    seek_rc: RECT,
    vol_rc: RECT,

    hdr_hover: BtnId,
    ctrl_hover: BtnId,
    pl_hover: BtnId,
    about_hover: BtnId,
    sc_hover: BtnId,
    dragging_seek: bool,
    dragging_vol: bool,
    drag_pos: f64,

    cfg: Config,
    playlist: Vec<String>,
    current: usize,
    current_title: String,
    media_badge: String,
    pos: f64,
    dur: f64,
    paused: bool,
    muted: bool,
    speed: f64,
    sub_visible: bool,
    ab_state: u8,
    show_remaining: bool,
    aspect_idx: usize,
    rotate_idx: usize,
    rng_state: u64,

    playlist_visible: bool,
    fullscreen: bool,
    fs_controls_hidden: bool,
    last_cursor: POINT,
    idle_ticks: u32,

    mpv: Option<Mpv>,
}

static mut APP: *mut App = ptr::null_mut();

fn theme(app: &App) -> &'static Theme { &THEMES[app.cfg.theme_idx % THEMES.len()] }
fn sx(app: &App, px: i32) -> i32 { (px * app.dpi + 48) / 96 }
fn sf(app: &App, px: f32) -> f32 { px * (app.dpi as f32 / 96.0) }

fn format_time(sec: f64) -> String {
    let total = sec.max(0.0) as u64;
    let (h, m, s) = (total / 3600, (total % 3600) / 60, total % 60);
    if h > 0 { format!("{h}:{m:02}:{s:02}") } else { format!("{m:02}:{s:02}") }
}

fn is_media_file(path: &Path) -> bool {
    let Some(ext) = path.extension().and_then(|e| e.to_str()) else { return false };
    matches!(
        ext.to_ascii_lowercase().as_str(),
        "mp4" | "mkv" | "avi" | "mov" | "wmv" | "webm" | "flv" | "m4v" | "ts" | "mts"
            | "mpg" | "mpeg" | "3gp" | "ogv" | "mp3" | "flac" | "wav" | "ogg" | "opus"
            | "m4a" | "aac" | "wma"
    )
}

unsafe fn rebuild_fonts_and_brushes(app: &mut App) {
    let face = to_wide(FONTS[app.cfg.font_idx % FONTS.len()].face);
    let mono_face = to_wide("Consolas");
    for f in [app.font_ui, app.font_title, app.font_big, app.font_small, app.font_mono, app.font_badge] {
        if !f.is_null() { DeleteObject(f); }
    }
    let dpi = app.dpi;
    let mk = |h: i32, w: i32, f: &[u16]| {
        let px = (h * dpi + 48) / 96;
        CreateFontW(-px, 0, 0, 0, w, 0, 0, 0, DEFAULT_CHARSET, 0, 0, CLEARTYPE_QUALITY, 0, f.as_ptr())
    };
    app.font_ui = mk(13, FW_NORMAL, &face);
    app.font_title = mk(14, FW_SEMIBOLD, &face);
    app.font_big = mk(22, FW_BOLD, &face);
    app.font_small = mk(11, FW_BOLD, &face);
    app.font_badge = mk(10, FW_BOLD, &face);
    app.font_mono = mk(12, FW_NORMAL, &mono_face);

    let th = theme(app);
    if !app.bg_brush.is_null() { DeleteObject(app.bg_brush); }
    if !app.panel_brush.is_null() { DeleteObject(app.panel_brush); }
    app.bg_brush = CreateSolidBrush(th.bg);
    app.panel_brush = CreateSolidBrush(th.panel);
    if !app.list_hwnd.is_null() {
        SendMessageW(app.list_hwnd, WM_SETFONT, app.font_ui as WPARAM, 1);
    }
}

unsafe fn repaint_ui(app: &App) {
    InvalidateRect(app.header_hwnd, ptr::null(), 0);
    InvalidateRect(app.ctrl_hwnd, ptr::null(), 0);
    InvalidateRect(app.pl_hdr_hwnd, ptr::null(), 0);
    InvalidateRect(app.list_hwnd, ptr::null(), 1);
    if !app.about_hwnd.is_null() { InvalidateRect(app.about_hwnd, ptr::null(), 0); }
    if !app.shortcuts_hwnd.is_null() { InvalidateRect(app.shortcuts_hwnd, ptr::null(), 0); }
}

unsafe fn apply_theme(app: &mut App, idx: usize) {
    app.cfg.theme_idx = idx % THEMES.len();
    app.cfg.save();
    rebuild_fonts_and_brushes(app);
    repaint_ui(app);
    InvalidateRect(app.main_hwnd, ptr::null(), 1);
}

unsafe fn apply_font(app: &mut App, idx: usize) {
    app.cfg.font_idx = idx % FONTS.len();
    app.cfg.save();
    rebuild_fonts_and_brushes(app);
    repaint_ui(app);
}

unsafe fn layout(app: &App) {
    let mut rc = RECT::default();
    GetClientRect(app.main_hwnd, &mut rc);
    let w = rc.w().max(200);
    let h = rc.h().max(200);
    let hide_chrome = app.fullscreen && app.fs_controls_hidden;
    let hdr_h = if hide_chrome { 0 } else { sx(app, BASE_HEADER_H) };
    let ctrl_h = if hide_chrome { 0 } else { sx(app, BASE_CTRL_H) };
    let pl_hdr_h = sx(app, BASE_PL_HEADER_H);
    let pl_w = if app.playlist_visible && !app.fullscreen { sx(app, BASE_PL_DEFAULT_W).min(w / 2) } else { 0 };
    let mid_h = (h - hdr_h - ctrl_h).max(60);
    let vid_w = (w - pl_w).max(100);

    MoveWindow(app.header_hwnd, 0, 0, w, hdr_h, 1);
    ShowWindow(app.header_hwnd, if hdr_h > 0 { SW_SHOWNOACTIVATE } else { SW_HIDE });
    MoveWindow(app.video_hwnd, 0, hdr_h, vid_w, mid_h, 1);

    if pl_w > 0 {
        MoveWindow(app.pl_hwnd, vid_w, hdr_h, pl_w, mid_h, 1);
        MoveWindow(app.pl_hdr_hwnd, 0, 0, pl_w, pl_hdr_h, 1);
        MoveWindow(app.list_hwnd, 0, pl_hdr_h, pl_w, (mid_h - pl_hdr_h).max(20), 1);
        ShowWindow(app.pl_hwnd, SW_SHOWNOACTIVATE);
    } else {
        ShowWindow(app.pl_hwnd, SW_HIDE);
    }

    MoveWindow(app.ctrl_hwnd, 0, h - ctrl_h, w, ctrl_h, 1);
    ShowWindow(app.ctrl_hwnd, if ctrl_h > 0 { SW_SHOWNOACTIVATE } else { SW_HIDE });
}

// ============================================================
// Drawing Helpers (HD GDI+ Anti-Aliased Vector Icons!)
// ============================================================

unsafe fn fill_rect_color(hdc: HDC, rc: &RECT, color: COLORREF) {
    let br = CreateSolidBrush(color);
    FillRect(hdc, rc, br);
    DeleteObject(br);
}

unsafe fn draw_line_gdi(hdc: HDC, x1: i32, y1: i32, x2: i32, y2: i32, color: COLORREF, width: i32) {
    let pen = CreatePen(PS_SOLID, width, color);
    let old_p = SelectObject(hdc, pen);
    MoveToEx(hdc, x1, y1, ptr::null_mut());
    LineTo(hdc, x2, y2);
    SelectObject(hdc, old_p);
    DeleteObject(pen);
}

unsafe fn draw_text_utf16(hdc: HDC, text: &str, mut rc: RECT, color: COLORREF, font: HFONT, flags: UINT) {
    let old_f = SelectObject(hdc, font);
    SetBkMode(hdc, TRANSPARENT);
    SetTextColor(hdc, color);
    let w = to_wide(text);
    DrawTextW(hdc, w.as_ptr(), (w.len() - 1) as c_int, &mut rc, flags | DT_NOPREFIX);
    SelectObject(hdc, old_f);
}

unsafe fn draw_icon_hd(app: &App, gp: &GdiPlus, g: *mut c_void, id: BtnId, rc: &RECT, col: COLORREF, accent_fg: COLORREF) {
    let cx = rc.cx();
    let cy = rc.cy();
    let s = sf(app, 1.0);
    let sw = (1.7 * s).max(1.4);

    match id {
        BtnId::HdrOpenFile => {
            let pts = [
                PointF { x: cx - 5.5 * s, y: cy - 7.0 * s },
                PointF { x: cx + 1.5 * s, y: cy - 7.0 * s },
                PointF { x: cx + 5.5 * s, y: cy - 3.0 * s },
                PointF { x: cx + 5.5 * s, y: cy + 7.0 * s },
                PointF { x: cx - 5.5 * s, y: cy + 7.0 * s },
                PointF { x: cx - 5.5 * s, y: cy - 7.0 * s },
            ];
            gp.lines(g, &pts, col, sw);
            gp.lines(g, &[
                PointF { x: cx + 1.5 * s, y: cy - 7.0 * s },
                PointF { x: cx + 1.5 * s, y: cy - 3.0 * s },
                PointF { x: cx + 5.5 * s, y: cy - 3.0 * s },
            ], col, sw);
        }
        BtnId::HdrOpenFolder | BtnId::PlFolder => {
            let pts = [
                PointF { x: cx - 7.0 * s, y: cy - 5.0 * s },
                PointF { x: cx - 2.0 * s, y: cy - 5.0 * s },
                PointF { x: cx + 0.0 * s, y: cy - 2.8 * s },
                PointF { x: cx + 7.0 * s, y: cy - 2.8 * s },
                PointF { x: cx + 7.0 * s, y: cy + 5.8 * s },
                PointF { x: cx - 7.0 * s, y: cy + 5.8 * s },
                PointF { x: cx - 7.0 * s, y: cy - 5.0 * s },
            ];
            gp.lines(g, &pts, col, sw);
        }
        BtnId::HdrOpenUrl => {
            gp.arc(g, cx, cy + 4.5 * s, 9.2 * s, 215.0, 110.0, col, sw);
            gp.arc(g, cx, cy + 4.5 * s, 5.6 * s, 215.0, 110.0, col, sw);
            gp.circle(g, cx, cy + 4.5 * s, 1.7 * s, Some((col, 255)), None);
        }
        BtnId::HdrTheme => {
            gp.circle(g, cx, cy, 7.2 * s, None, Some((col, 255, sw)));
            for (dx, dy) in [(-2.6, -2.2), (2.4, -2.2), (-2.6, 2.2), (2.8, 1.8)] {
                gp.circle(g, cx + dx * s, cy + dy * s, 1.3 * s, Some((col, 255)), None);
            }
        }
        BtnId::HdrHelp => {
            gp.arc(g, cx, cy - 2.0 * s, 5.2 * s, 130.0, 280.0, col, sw);
            gp.line(g, cx - 2.8 * s, cy + 2.4 * s, cx - 2.2 * s, cy + 4.8 * s, col, sw);
            gp.line(g, cx + 2.8 * s, cy + 2.4 * s, cx + 2.2 * s, cy + 4.8 * s, col, sw);
            gp.line(g, cx - 2.5 * s, cy + 5.2 * s, cx + 2.5 * s, cy + 5.2 * s, col, sw);
            gp.line(g, cx - 1.8 * s, cy + 7.5 * s, cx + 1.8 * s, cy + 7.5 * s, col, sw);
        }
        BtnId::HdrPlaylist => {
            for dy in [-4.5, 0.0, 4.5] {
                gp.circle(g, cx - 6.2 * s, cy + dy * s, 1.2 * s, Some((col, 255)), None);
                gp.line(g, cx - 2.5 * s, cy + dy * s, cx + 7.0 * s, cy + dy * s, col, sw);
            }
        }
        BtnId::HdrMenu => {
            for dy in [-5.0, 0.0, 5.0] {
                gp.line(g, cx - 6.8 * s, cy + dy * s, cx + 6.8 * s, cy + dy * s, col, sw);
            }
        }
        BtnId::HdrMin => {
            gp.line(g, cx - 5.2 * s, cy + 0.5 * s, cx + 5.2 * s, cy + 0.5 * s, col, (1.3 * s).max(1.1));
        }
        BtnId::HdrMax => {
            let r = RECT {
                left: (cx - 5.0 * s) as i32, top: (cy - 5.0 * s) as i32,
                right: (cx + 5.0 * s) as i32, bottom: (cy + 5.0 * s) as i32,
            };
            gp.round_rect(g, &r, 1.5 * s, None, Some((col, 255, (1.3 * s).max(1.1))));
        }
        BtnId::HdrClose | BtnId::PlClose => {
            let w = (1.5 * s).max(1.3);
            gp.line(g, cx - 4.8 * s, cy - 4.8 * s, cx + 4.8 * s, cy + 4.8 * s, col, w);
            gp.line(g, cx + 4.8 * s, cy - 4.8 * s, cx - 4.8 * s, cy + 4.8 * s, col, w);
        }
        BtnId::Prev => {
            gp.line(g, cx - 6.0 * s, cy - 6.0 * s, cx - 6.0 * s, cy + 6.0 * s, col, 2.0 * s);
            gp.fill_poly(g, &[
                PointF { x: cx + 5.5 * s, y: cy - 6.2 * s },
                PointF { x: cx - 3.8 * s, y: cy },
                PointF { x: cx + 5.5 * s, y: cy + 6.2 * s },
            ], col);
        }
        BtnId::Next => {
            gp.line(g, cx + 6.0 * s, cy - 6.0 * s, cx + 6.0 * s, cy + 6.0 * s, col, 2.0 * s);
            gp.fill_poly(g, &[
                PointF { x: cx - 5.5 * s, y: cy - 6.2 * s },
                PointF { x: cx + 3.8 * s, y: cy },
                PointF { x: cx - 5.5 * s, y: cy + 6.2 * s },
            ], col);
        }
        BtnId::Rewind => {
            gp.fill_poly(g, &[
                PointF { x: cx + 0.2 * s, y: cy - 5.4 * s },
                PointF { x: cx - 7.0 * s, y: cy },
                PointF { x: cx + 0.2 * s, y: cy + 5.4 * s },
            ], col);
            gp.fill_poly(g, &[
                PointF { x: cx + 7.2 * s, y: cy - 5.4 * s },
                PointF { x: cx + 0.0 * s, y: cy },
                PointF { x: cx + 7.2 * s, y: cy + 5.4 * s },
            ], col);
        }
        BtnId::Forward => {
            gp.fill_poly(g, &[
                PointF { x: cx - 7.2 * s, y: cy - 5.4 * s },
                PointF { x: cx + 0.0 * s, y: cy },
                PointF { x: cx - 7.2 * s, y: cy + 5.4 * s },
            ], col);
            gp.fill_poly(g, &[
                PointF { x: cx - 0.2 * s, y: cy - 5.4 * s },
                PointF { x: cx + 7.0 * s, y: cy },
                PointF { x: cx - 0.2 * s, y: cy + 5.4 * s },
            ], col);
        }
        BtnId::Play => {
            if app.paused {
                gp.fill_poly(g, &[
                    PointF { x: cx - 4.2 * s, y: cy - 7.2 * s },
                    PointF { x: cx + 7.4 * s, y: cy },
                    PointF { x: cx - 4.2 * s, y: cy + 7.2 * s },
                ], accent_fg);
            } else {
                let l = RECT {
                    left: (cx - 5.2 * s) as i32, top: (cy - 6.8 * s) as i32,
                    right: (cx - 1.3 * s) as i32, bottom: (cy + 6.8 * s) as i32,
                };
                let r = RECT {
                    left: (cx + 1.3 * s) as i32, top: (cy - 6.8 * s) as i32,
                    right: (cx + 5.2 * s) as i32, bottom: (cy + 6.8 * s) as i32,
                };
                gp.round_rect(g, &l, 1.5 * s, Some((accent_fg, 255)), None);
                gp.round_rect(g, &r, 1.5 * s, Some((accent_fg, 255)), None);
            }
        }
        BtnId::Stop => {
            let r = RECT {
                left: (cx - 5.2 * s) as i32, top: (cy - 5.2 * s) as i32,
                right: (cx + 5.2 * s) as i32, bottom: (cy + 5.2 * s) as i32,
            };
            gp.round_rect(g, &r, 2.2 * s, Some((col, 255)), None);
        }
        BtnId::Repeat => {
            gp.lines(g, &[
                PointF { x: cx - 6.5 * s, y: cy - 1.5 * s },
                PointF { x: cx - 6.5 * s, y: cy - 3.6 * s },
                PointF { x: cx + 5.8 * s, y: cy - 3.6 * s },
            ], col, sw);
            gp.lines(g, &[
                PointF { x: cx + 3.2 * s, y: cy - 6.2 * s },
                PointF { x: cx + 6.0 * s, y: cy - 3.6 * s },
                PointF { x: cx + 3.2 * s, y: cy - 1.0 * s },
            ], col, sw);
            gp.lines(g, &[
                PointF { x: cx + 6.5 * s, y: cy + 1.5 * s },
                PointF { x: cx + 6.5 * s, y: cy + 3.6 * s },
                PointF { x: cx - 5.8 * s, y: cy + 3.6 * s },
            ], col, sw);
            gp.lines(g, &[
                PointF { x: cx - 3.2 * s, y: cy + 1.0 * s },
                PointF { x: cx - 6.0 * s, y: cy + 3.6 * s },
                PointF { x: cx - 3.2 * s, y: cy + 6.2 * s },
            ], col, sw);
        }
        BtnId::Shuffle => {
            gp.lines(g, &[
                PointF { x: cx - 7.0 * s, y: cy - 4.0 * s },
                PointF { x: cx - 2.2 * s, y: cy - 4.0 * s },
                PointF { x: cx + 2.4 * s, y: cy + 4.0 * s },
                PointF { x: cx + 7.0 * s, y: cy + 4.0 * s },
            ], col, sw);
            gp.lines(g, &[
                PointF { x: cx - 7.0 * s, y: cy + 4.0 * s },
                PointF { x: cx - 2.2 * s, y: cy + 4.0 * s },
                PointF { x: cx + 2.4 * s, y: cy - 4.0 * s },
                PointF { x: cx + 7.0 * s, y: cy - 4.0 * s },
            ], col, sw);
            gp.lines(g, &[
                PointF { x: cx + 4.6 * s, y: cy - 6.2 * s },
                PointF { x: cx + 7.2 * s, y: cy - 4.0 * s },
                PointF { x: cx + 4.6 * s, y: cy - 1.8 * s },
            ], col, sw);
            gp.lines(g, &[
                PointF { x: cx + 4.6 * s, y: cy + 1.8 * s },
                PointF { x: cx + 7.2 * s, y: cy + 4.0 * s },
                PointF { x: cx + 4.6 * s, y: cy + 6.2 * s },
            ], col, sw);
        }
        BtnId::Sub => {
            let r = RECT {
                left: (cx - 8.2 * s) as i32, top: (cy - 5.8 * s) as i32,
                right: (cx + 8.2 * s) as i32, bottom: (cy + 5.8 * s) as i32,
            };
            gp.round_rect(g, &r, 2.8 * s, None, Some((col, 255, sw)));
            gp.line(g, cx - 4.8 * s, cy + 1.2 * s, cx + 0.8 * s, cy + 1.2 * s, col, sw);
            gp.line(g, cx + 2.8 * s, cy + 1.2 * s, cx + 4.8 * s, cy + 1.2 * s, col, sw);
            gp.line(g, cx - 4.8 * s, cy + 3.4 * s, cx + 4.8 * s, cy + 3.4 * s, col, (1.2 * s).max(1.0));
        }
        BtnId::Screenshot => {
            let r = RECT {
                left: (cx - 7.5 * s) as i32, top: (cy - 4.2 * s) as i32,
                right: (cx + 7.5 * s) as i32, bottom: (cy + 6.2 * s) as i32,
            };
            gp.round_rect(g, &r, 2.8 * s, None, Some((col, 255, sw)));
            gp.lines(g, &[
                PointF { x: cx - 3.6 * s, y: cy - 4.2 * s },
                PointF { x: cx - 2.0 * s, y: cy - 6.6 * s },
                PointF { x: cx + 2.0 * s, y: cy - 6.6 * s },
                PointF { x: cx + 3.6 * s, y: cy - 4.2 * s },
            ], col, sw);
            gp.circle(g, cx, cy + 1.0 * s, 2.9 * s, None, Some((col, 255, sw)));
        }
        BtnId::Mute => {
            gp.fill_poly(g, &[
                PointF { x: cx - 7.2 * s, y: cy - 2.8 * s },
                PointF { x: cx - 3.4 * s, y: cy - 2.8 * s },
                PointF { x: cx + 0.8 * s, y: cy - 6.2 * s },
                PointF { x: cx + 0.8 * s, y: cy + 6.2 * s },
                PointF { x: cx - 3.4 * s, y: cy + 2.8 * s },
                PointF { x: cx - 7.2 * s, y: cy + 2.8 * s },
            ], col);
            if app.muted || app.cfg.volume <= 0.5 {
                let err = rgb(235, 85, 85);
                gp.line(g, cx + 3.4 * s, cy - 2.8 * s, cx + 8.0 * s, cy + 2.8 * s, err, sw);
                gp.line(g, cx + 8.0 * s, cy - 2.8 * s, cx + 3.4 * s, cy + 2.8 * s, err, sw);
            } else {
                gp.arc(g, cx + 1.0 * s, cy, 4.0 * s, -48.0, 96.0, col, sw);
                if app.cfg.volume > 50.0 {
                    gp.arc(g, cx + 1.0 * s, cy, 7.0 * s, -48.0, 96.0, col, sw);
                }
            }
        }
        BtnId::Fullscreen => {
            let d = 7.0 * s;
            let k = 3.2 * s;
            gp.lines(g, &[PointF { x: cx - d, y: cy - k }, PointF { x: cx - d, y: cy - d }, PointF { x: cx - k, y: cy - d }], col, sw);
            gp.lines(g, &[PointF { x: cx + k, y: cy - d }, PointF { x: cx + d, y: cy - d }, PointF { x: cx + d, y: cy - k }], col, sw);
            gp.lines(g, &[PointF { x: cx - d, y: cy + k }, PointF { x: cx - d, y: cy + d }, PointF { x: cx - k, y: cy + d }], col, sw);
            gp.lines(g, &[PointF { x: cx + k, y: cy + d }, PointF { x: cx + d, y: cy + d }, PointF { x: cx + d, y: cy + k }], col, sw);
        }
        BtnId::PlAdd => {
            gp.line(g, cx - 5.2 * s, cy, cx + 5.2 * s, cy, col, sw);
            gp.line(g, cx, cy - 5.2 * s, cx, cy + 5.2 * s, col, sw);
        }
        BtnId::PlClear => {
            let r = RECT {
                left: (cx - 4.5 * s) as i32, top: (cy - 3.5 * s) as i32,
                right: (cx + 4.5 * s) as i32, bottom: (cy + 6.0 * s) as i32,
            };
            gp.round_rect(g, &r, 1.8 * s, None, Some((col, 255, sw)));
            gp.line(g, cx - 6.2 * s, cy - 4.2 * s, cx + 6.2 * s, cy - 4.2 * s, col, sw);
            gp.line(g, cx - 2.0 * s, cy - 6.4 * s, cx + 2.0 * s, cy - 6.4 * s, col, sw);
        }
        _ => {}
    }
}

// ============================================================
// Double-Buffered Paints: Header, Control Bar, Playlist Header
// ============================================================

unsafe fn paint_header(app: &mut App, hwnd: HWND) {
    let mut ps: PAINTSTRUCT = std::mem::zeroed();
    let hdc = BeginPaint(hwnd, &mut ps);
    let mut rc = RECT::default();
    GetClientRect(hwnd, &mut rc);
    let (w, h) = (rc.w(), rc.h());
    if w <= 0 || h <= 0 { EndPaint(hwnd, &ps); return; }

    let mem = CreateCompatibleDC(hdc);
    let bmp = CreateCompatibleBitmap(hdc, w, h);
    let old_bmp = SelectObject(mem, bmp);

    let th = theme(app);
    fill_rect_color(mem, &rc, th.surface);
    draw_line_gdi(mem, 0, h - 1, w, h - 1, th.border, 1);

    let gp_ptr = app.gp.as_ref().map(|gp| gp as *const GdiPlus);
    let g = gp_ptr.map(|gp| (*gp).begin(mem)).unwrap_or(ptr::null_mut());

    app.hdr_hits.clear();
    let cy = h / 2;
    let bh = sx(app, 30);
    let bw = sx(app, 34);
    let top = cy - bh / 2;
    let rad = sf(app, 7.0);

    // Left icons
    let mut lx = sx(app, 8);
    for id in [BtnId::HdrOpenFile, BtnId::HdrOpenFolder, BtnId::HdrOpenUrl] {
        let br = RECT { left: lx, top, right: lx + bw, bottom: top + bh };
        if let Some(gp) = gp_ptr {
            if app.hdr_hover == id { (*gp).round_rect(g, &br, rad, Some((th.hover, 255)), None); }
            draw_icon_hd(app, &*gp, g, id, &br, th.text, th.accent_fg);
        }
        app.hdr_hits.push(HitBox { id, rc: br });
        lx += bw + sx(app, 2);
    }

    // Right icons
    let mut rx = w;
    let win_bw = sx(app, 42);
    for id in [BtnId::HdrClose, BtnId::HdrMax, BtnId::HdrMin] {
        let br = RECT { left: rx - win_bw, top: 0, right: rx, bottom: h - 1 };
        let is_hot = app.hdr_hover == id;
        if is_hot {
            fill_rect_color(mem, &br, if id == BtnId::HdrClose { rgb(208, 42, 42) } else { th.hover });
        }
        if let Some(gp) = gp_ptr {
            let ic = if is_hot && id == BtnId::HdrClose { rgb(255, 255, 255) } else { th.text };
            draw_icon_hd(app, &*gp, g, id, &br, ic, th.accent_fg);
        }
        app.hdr_hits.push(HitBox { id, rc: br });
        rx -= win_bw;
    }
    rx -= sx(app, 6);
    for id in [BtnId::HdrMenu, BtnId::HdrPlaylist, BtnId::HdrHelp] {
        let br = RECT { left: rx - bw, top, right: rx, bottom: top + bh };
        let active = id == BtnId::HdrPlaylist && app.playlist_visible;
        if let Some(gp) = gp_ptr {
            if active {
                (*gp).round_rect(g, &br, rad, Some((th.accent, 52)), None);
            } else if app.hdr_hover == id {
                (*gp).round_rect(g, &br, rad, Some((th.hover, 255)), None);
            }
            draw_icon_hd(app, &*gp, g, id, &br, if active { th.accent } else { th.text }, th.accent_fg);
        }
        app.hdr_hits.push(HitBox { id, rc: br });
        rx -= bw + sx(app, 2);
    }

    // About button
    let about_w = sx(app, 54);
    let about_rc = RECT { left: rx - about_w, top, right: rx, bottom: top + bh };
    if let Some(gp) = gp_ptr {
        if app.hdr_hover == BtnId::HdrAbout { (*gp).round_rect(g, &about_rc, rad, Some((th.hover, 255)), None); }
    }
    draw_text_utf16(mem, "About", about_rc, th.text, app.font_ui, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
    app.hdr_hits.push(HitBox { id: BtnId::HdrAbout, rc: about_rc });
    rx -= about_w + sx(app, 4);

    // Theme palette button
    let th_rc = RECT { left: rx - bw, top, right: rx, bottom: top + bh };
    if let Some(gp) = gp_ptr {
        if app.hdr_hover == BtnId::HdrTheme { (*gp).round_rect(g, &th_rc, rad, Some((th.hover, 255)), None); }
        draw_icon_hd(app, &*gp, g, BtnId::HdrTheme, &th_rc, th.accent, th.accent_fg);
    }
    app.hdr_hits.push(HitBox { id: BtnId::HdrTheme, rc: th_rc });
    rx -= bw + sx(app, 8);

    // Center title + media badge
    let avail_l = lx + sx(app, 8);
    let avail_r = rx - sx(app, 8);
    if avail_r > avail_l + sx(app, 60) {
        let show_badge = !app.media_badge.is_empty() && (avail_r - avail_l) > sx(app, 220);
        let badge_w = if show_badge { (app.media_badge.len() as i32 * sx(app, 6) + sx(app, 20)).clamp(sx(app, 68), sx(app, 136)) } else { 0 };
        let title_r = avail_r - if show_badge { badge_w + sx(app, 10) } else { 0 };
        let title_text = if app.current_title.is_empty() { format!("LitePlay v{VERSION}") } else { app.current_title.clone() };
        let title_rc = RECT { left: avail_l, top: 0, right: title_r, bottom: h };
        draw_text_utf16(mem, &title_text, title_rc, th.text, app.font_title, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_PATH_ELLIPSIS);
        if show_badge {
            let brc = RECT { left: title_r + sx(app, 4), top: cy - sx(app, 10), right: title_r + sx(app, 4) + badge_w, bottom: cy + sx(app, 10) };
            if let Some(gp) = gp_ptr {
                (*gp).round_rect(g, &brc, sf(app, 10.0), Some((th.accent, 36)), Some((th.accent, 110, sf(app, 1.0))));
            }
            draw_text_utf16(mem, &app.media_badge, brc, th.accent, app.font_badge, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        }
    }

    if let Some(gp) = gp_ptr { (*gp).end(g); }
    BitBlt(hdc, 0, 0, w, h, mem, 0, 0, SRCCOPY);
    SelectObject(mem, old_bmp);
    DeleteObject(bmp);
    DeleteDC(mem);
    EndPaint(hwnd, &ps);
}

unsafe fn paint_ctrl(app: &mut App, hwnd: HWND) {
    let mut ps: PAINTSTRUCT = std::mem::zeroed();
    let hdc = BeginPaint(hwnd, &mut ps);
    let mut rc = RECT::default();
    GetClientRect(hwnd, &mut rc);
    let (w, h) = (rc.w(), rc.h());
    if w <= 0 || h <= 0 { EndPaint(hwnd, &ps); return; }

    let mem = CreateCompatibleDC(hdc);
    let bmp = CreateCompatibleBitmap(hdc, w, h);
    let old_bmp = SelectObject(mem, bmp);

    let th = theme(app);
    fill_rect_color(mem, &rc, th.surface);
    draw_line_gdi(mem, 0, 0, w, 0, th.border, 1);

    let gp_ptr = app.gp.as_ref().map(|gp| gp as *const GdiPlus);
    let g = gp_ptr.map(|gp| (*gp).begin(mem)).unwrap_or(ptr::null_mut());

    app.ctrl_hits.clear();
    let rad = sf(app, 7.0);

    // ---- Row 1: Timestamps + Seek bar ----
    let row1_y = sx(app, 18);
    let pad = sx(app, 14);
    let time_w = sx(app, 58);
    let cur_pos = if app.dragging_seek { app.drag_pos } else { app.pos };
    let left_time = RECT { left: pad, top: sx(app, 6), right: pad + time_w, bottom: sx(app, 30) };
    draw_text_utf16(mem, &format_time(cur_pos), left_time, th.muted, app.font_mono, DT_LEFT | DT_VCENTER | DT_SINGLELINE);

    let right_txt = if app.show_remaining && app.dur > 0.0 {
        format!("-{}", format_time((app.dur - cur_pos).max(0.0)))
    } else {
        format_time(app.dur)
    };
    let right_time = RECT { left: w - pad - time_w, top: sx(app, 6), right: w - pad, bottom: sx(app, 30) };
    draw_text_utf16(mem, &right_txt, right_time, th.muted, app.font_mono, DT_RIGHT | DT_VCENTER | DT_SINGLELINE);
    app.ctrl_hits.push(HitBox { id: BtnId::TimeRight, rc: right_time });

    let seek_l = pad + time_w + sx(app, 8);
    let seek_r = (w - pad - time_w - sx(app, 8)).max(seek_l + sx(app, 40));
    app.seek_rc = RECT { left: seek_l, top: sx(app, 6), right: seek_r, bottom: sx(app, 30) };
    app.ctrl_hits.push(HitBox { id: BtnId::SeekBar, rc: app.seek_rc });

    let seek_hot = app.ctrl_hover == BtnId::SeekBar || app.dragging_seek;
    let thalf = sx(app, if seek_hot { 3 } else { 2 });
    let trough = RECT { left: seek_l, top: row1_y - thalf, right: seek_r, bottom: row1_y + thalf };
    let frac = if app.dur > 0.0 { (cur_pos / app.dur).clamp(0.0, 1.0) } else { 0.0 };
    let thumb_x = seek_l + ((seek_r - seek_l) as f64 * frac) as i32;
    if let Some(gp) = gp_ptr {
        (*gp).round_rect(g, &trough, sf(app, 3.0), Some((th.border, 255)), None);
        if thumb_x > seek_l {
            let fill = RECT { left: seek_l, top: row1_y - thalf, right: thumb_x, bottom: row1_y + thalf };
            (*gp).round_rect(g, &fill, sf(app, 3.0), Some((th.accent, 255)), None);
        }
        (*gp).circle(g, thumb_x as f32, row1_y as f32, sf(app, if seek_hot { 7.5 } else { 6.2 }), Some((rgb(255, 255, 255), 255)), Some((th.accent, 255, sf(app, 2.0))));
    }

    // ---- Row 2: Transport & Utility Controls ----
    let row2_cy = sx(app, 52);
    let bh = sx(app, 32);
    let btop = row2_cy - bh / 2;

    let mut x = pad;
    for (id, bw_base) in [
        (BtnId::Prev, 32), (BtnId::Rewind, 32), (BtnId::Play, 38), (BtnId::Forward, 32),
        (BtnId::Next, 32), (BtnId::Stop, 32), (BtnId::Repeat, 34), (BtnId::Shuffle, 34),
    ] {
        let bw = sx(app, bw_base);
        if id == BtnId::Play {
            let r = sx(app, 18);
            let pr = RECT { left: x, top: row2_cy - r, right: x + r * 2, bottom: row2_cy + r };
            if let Some(gp) = gp_ptr {
                let fill = if app.ctrl_hover == id { blend(rgb(255, 255, 255), th.accent, 0.16) } else { th.accent };
                (*gp).circle(g, pr.cx(), pr.cy(), r as f32, Some((fill, 255)), None);
                draw_icon_hd(app, &*gp, g, id, &pr, th.accent_fg, th.accent_fg);
            }
            app.ctrl_hits.push(HitBox { id, rc: pr });
            x += r * 2 + sx(app, 6);
            continue;
        }
        let br = RECT { left: x, top: btop, right: x + bw, bottom: btop + bh };
        let active = match id {
            BtnId::Repeat => app.cfg.repeat_mode != 0,
            BtnId::Shuffle => app.cfg.shuffle,
            _ => false,
        };
        if let Some(gp) = gp_ptr {
            if active {
                (*gp).round_rect(g, &br, rad, Some((th.accent, 52)), None);
            } else if app.ctrl_hover == id {
                (*gp).round_rect(g, &br, rad, Some((th.hover, 255)), None);
            }
            draw_icon_hd(app, &*gp, g, id, &br, if active { th.accent } else { th.text }, th.accent_fg);
        }
        if id == BtnId::Repeat && app.cfg.repeat_mode == 2 {
            let badge = RECT { left: br.right - sx(app, 12), top: br.top, right: br.right, bottom: br.top + sx(app, 14) };
            draw_text_utf16(mem, "1", badge, th.accent, app.font_badge, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        }
        app.ctrl_hits.push(HitBox { id, rc: br });
        x += bw + sx(app, 4);
    }

    // Right side controls
    let mut rx = w - pad;
    let fs_w = sx(app, 32);
    let fs_rc = RECT { left: rx - fs_w, top: btop, right: rx, bottom: btop + bh };
    if let Some(gp) = gp_ptr {
        if app.ctrl_hover == BtnId::Fullscreen { (*gp).round_rect(g, &fs_rc, rad, Some((th.hover, 255)), None); }
        draw_icon_hd(app, &*gp, g, BtnId::Fullscreen, &fs_rc, th.text, th.accent_fg);
    }
    app.ctrl_hits.push(HitBox { id: BtnId::Fullscreen, rc: fs_rc });
    rx -= fs_w + sx(app, 6);

    // Volume %
    let vp_w = sx(app, 40);
    let vlbl_rc = RECT { left: rx - vp_w, top: btop, right: rx, bottom: btop + bh };
    let vlbl_col = if app.cfg.volume > 100.0 { th.accent } else { th.muted };
    draw_text_utf16(mem, &format!("{:.0}%", app.cfg.volume), vlbl_rc, vlbl_col, app.font_mono, DT_RIGHT | DT_VCENTER | DT_SINGLELINE);
    rx -= vp_w + sx(app, 6);

    // Volume slider
    let vs_w = sx(app, 90);
    app.vol_rc = RECT { left: rx - vs_w, top: row2_cy - sx(app, 12), right: rx, bottom: row2_cy + sx(app, 12) };
    if app.vol_rc.left > x + sx(app, 120) {
        let vt = RECT { left: app.vol_rc.left, top: row2_cy - sx(app, 2), right: app.vol_rc.right, bottom: row2_cy + sx(app, 2) };
        let vfrac = (app.cfg.volume / 150.0).clamp(0.0, 1.0);
        let vx = app.vol_rc.left + (vs_w as f64 * vfrac) as i32;
        if let Some(gp) = gp_ptr {
            (*gp).round_rect(g, &vt, sf(app, 2.0), Some((th.border, 255)), None);
            if vx > app.vol_rc.left {
                let vf = RECT { left: app.vol_rc.left, top: vt.top, right: vx, bottom: vt.bottom };
                (*gp).round_rect(g, &vf, sf(app, 2.0), Some((th.accent, 255)), None);
            }
            (*gp).circle(g, vx as f32, row2_cy as f32, sf(app, 5.2), Some((rgb(245, 247, 250), 255)), Some((th.accent, 255, sf(app, 1.5))));
        }
        app.ctrl_hits.push(HitBox { id: BtnId::VolSlider, rc: app.vol_rc });
        rx -= vs_w + sx(app, 8);
    }

    // Mute
    let mw = sx(app, 32);
    let mute_rc = RECT { left: rx - mw, top: btop, right: rx, bottom: btop + bh };
    if let Some(gp) = gp_ptr {
        if app.ctrl_hover == BtnId::Mute { (*gp).round_rect(g, &mute_rc, rad, Some((th.hover, 255)), None); }
        draw_icon_hd(app, &*gp, g, BtnId::Mute, &mute_rc, th.text, th.accent_fg);
    }
    app.ctrl_hits.push(HitBox { id: BtnId::Mute, rc: mute_rc });
    rx -= mw + sx(app, 6);

    // Screenshot
    if rx - sx(app, 32) > x + sx(app, 60) {
        let sw_b = sx(app, 32);
        let sr = RECT { left: rx - sw_b, top: btop, right: rx, bottom: btop + bh };
        if let Some(gp) = gp_ptr {
            if app.ctrl_hover == BtnId::Screenshot { (*gp).round_rect(g, &sr, rad, Some((th.hover, 255)), None); }
            draw_icon_hd(app, &*gp, g, BtnId::Screenshot, &sr, th.text, th.accent_fg);
        }
        app.ctrl_hits.push(HitBox { id: BtnId::Screenshot, rc: sr });
        rx -= sw_b + sx(app, 6);
    }

    // A-B Loop pill
    let ab_w = sx(app, 40);
    if rx - ab_w > x + sx(app, 40) {
        let ab_rc = RECT { left: rx - ab_w, top: row2_cy - sx(app, 13), right: rx, bottom: row2_cy + sx(app, 13) };
        let active = app.ab_state != 0;
        if let Some(gp) = gp_ptr {
            let fill = if active { (th.accent, 52) } else if app.ctrl_hover == BtnId::AbLoop { (th.hover, 255) } else { (th.panel, 255) };
            let bd = if active { (th.accent, 180, sf(app, 1.0)) } else { (th.border, 255, sf(app, 1.0)) };
            (*gp).round_rect(g, &ab_rc, sf(app, 6.0), Some(fill), Some(bd));
        }
        let label = match app.ab_state { 1 => "A-..", 2 => "A-B*", _ => "A-B" };
        draw_text_utf16(mem, label, ab_rc, if active { th.accent } else { th.text }, app.font_small, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        app.ctrl_hits.push(HitBox { id: BtnId::AbLoop, rc: ab_rc });
        rx -= ab_w + sx(app, 6);
    }

    // Speed pill
    let sp_w = sx(app, 48);
    if rx - sp_w > x + sx(app, 40) {
        let sp_rc = RECT { left: rx - sp_w, top: row2_cy - sx(app, 13), right: rx, bottom: row2_cy + sx(app, 13) };
        let active = (app.speed - 1.0).abs() > 0.01;
        if let Some(gp) = gp_ptr {
            let fill = if active { (th.accent, 52) } else if app.ctrl_hover == BtnId::Speed { (th.hover, 255) } else { (th.panel, 255) };
            let bd = if active { (th.accent, 180, sf(app, 1.0)) } else { (th.border, 255, sf(app, 1.0)) };
            (*gp).round_rect(g, &sp_rc, sf(app, 6.0), Some(fill), Some(bd));
        }
        draw_text_utf16(mem, &format!("{:.1}x", app.speed), sp_rc, if active { th.accent } else { th.text }, app.font_small, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        app.ctrl_hits.push(HitBox { id: BtnId::Speed, rc: sp_rc });
        rx -= sp_w + sx(app, 6);
    }

    // Subtitle toggle
    let sub_w = sx(app, 32);
    if rx - sub_w > x + sx(app, 20) {
        let sub_rc = RECT { left: rx - sub_w, top: btop, right: rx, bottom: btop + bh };
        if let Some(gp) = gp_ptr {
            if app.sub_visible {
                (*gp).round_rect(g, &sub_rc, rad, Some((th.accent, 52)), None);
            } else if app.ctrl_hover == BtnId::Sub {
                (*gp).round_rect(g, &sub_rc, rad, Some((th.hover, 255)), None);
            }
            draw_icon_hd(app, &*gp, g, BtnId::Sub, &sub_rc, if app.sub_visible { th.accent } else { th.text }, th.accent_fg);
        }
        app.ctrl_hits.push(HitBox { id: BtnId::Sub, rc: sub_rc });
    }

    if let Some(gp) = gp_ptr { (*gp).end(g); }
    BitBlt(hdc, 0, 0, w, h, mem, 0, 0, SRCCOPY);
    SelectObject(mem, old_bmp);
    DeleteObject(bmp);
    DeleteDC(mem);
    EndPaint(hwnd, &ps);
}

unsafe fn paint_pl_hdr(app: &mut App, hwnd: HWND) {
    let mut ps: PAINTSTRUCT = std::mem::zeroed();
    let hdc = BeginPaint(hwnd, &mut ps);
    let mut rc = RECT::default();
    GetClientRect(hwnd, &mut rc);
    let (w, h) = (rc.w(), rc.h());
    let mem = CreateCompatibleDC(hdc);
    let bmp = CreateCompatibleBitmap(hdc, w, h);
    let old_bmp = SelectObject(mem, bmp);

    let th = theme(app);
    fill_rect_color(mem, &rc, th.panel);
    draw_line_gdi(mem, 0, 0, 0, h, th.border, 1);
    draw_line_gdi(mem, 0, h - 1, w, h - 1, th.border, 1);

    let title_rc = RECT { left: sx(app, 10), top: 0, right: w - sx(app, 120), bottom: h };
    draw_text_utf16(mem, &format!("Playlist ({})", app.playlist.len()), title_rc, th.text, app.font_title, DT_LEFT | DT_VCENTER | DT_SINGLELINE);

    let gp_ptr = app.gp.as_ref().map(|gp| gp as *const GdiPlus);
    let g = gp_ptr.map(|gp| (*gp).begin(mem)).unwrap_or(ptr::null_mut());
    app.pl_hits.clear();
    let mut rx = w - sx(app, 6);
    let bw = sx(app, 26);
    for id in [BtnId::PlClose, BtnId::PlClear, BtnId::PlFolder, BtnId::PlAdd] {
        let br = RECT { left: rx - bw, top: sx(app, 6), right: rx, bottom: h - sx(app, 6) };
        if let Some(gp) = gp_ptr {
            if app.pl_hover == id { (*gp).round_rect(g, &br, sf(app, 6.0), Some((th.hover, 255)), None); }
            draw_icon_hd(app, &*gp, g, id, &br, th.text, th.accent_fg);
        }
        app.pl_hits.push(HitBox { id, rc: br });
        rx -= bw + sx(app, 2);
    }
    if let Some(gp) = gp_ptr { (*gp).end(g); }
    BitBlt(hdc, 0, 0, w, h, mem, 0, 0, SRCCOPY);
    SelectObject(mem, old_bmp);
    DeleteObject(bmp);
    DeleteDC(mem);
    EndPaint(hwnd, &ps);
}

// ============================================================
// Custom Themed About & Shortcuts Dialogs
// ============================================================

unsafe fn draw_pill_btn(app: &App, gp: Option<*const GdiPlus>, g: *mut c_void, hdc: HDC, rc: &RECT, label: &str, hover: bool, accent: bool) {
    let th = theme(app);
    if let Some(gp) = gp {
        let fill = if accent {
            if hover { (blend(rgb(255, 255, 255), th.accent, 0.14), 255) } else { (th.accent, 255) }
        } else if hover {
            (th.hover, 255)
        } else {
            (th.panel, 255)
        };
        let bd = if accent { None } else { Some((if hover { th.accent } else { th.border }, 255, sf(app, 1.0))) };
        (*gp).round_rect(g, rc, sf(app, 8.0), Some(fill), bd);
    }
    let tc = if accent { th.accent_fg } else { th.text };
    draw_text_utf16(hdc, label, *rc, tc, app.font_ui, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
}

unsafe fn paint_about(app: &mut App, hwnd: HWND) {
    let mut ps: PAINTSTRUCT = std::mem::zeroed();
    let hdc = BeginPaint(hwnd, &mut ps);
    let mut rc = RECT::default();
    GetClientRect(hwnd, &mut rc);
    let (w, h) = (rc.w(), rc.h());
    let mem = CreateCompatibleDC(hdc);
    let bmp = CreateCompatibleBitmap(hdc, w, h);
    let old_bmp = SelectObject(mem, bmp);

    let th = theme(app);
    fill_rect_color(mem, &rc, th.surface);
    let gp_ptr = app.gp.as_ref().map(|gp| gp as *const GdiPlus);
    let g = gp_ptr.map(|gp| (*gp).begin(mem)).unwrap_or(ptr::null_mut());

    let pad = sx(app, 24);
    let mut y = sx(app, 20);
    app.about_hits.clear();

    // Header title + version pill
    draw_text_utf16(mem, &format!("LitePlay v{VERSION}"), RECT { left: pad, top: y, right: w - pad, bottom: y + sx(app, 32) }, th.text, app.font_big, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
    y += sx(app, 34);
    draw_text_utf16(mem, "Lightweight, fast, bloat-free media player built in Rust with Win32, GDI+ and libmpv.", RECT { left: pad, top: y, right: w - pad, bottom: y + sx(app, 22) }, th.muted, app.font_ui, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
    y += sx(app, 28);
    draw_text_utf16(mem, "احمد  —  Made with Love  🇵🇰", RECT { left: pad, top: y, right: w - pad, bottom: y + sx(app, 24) }, th.text, app.font_title, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
    y += sx(app, 30);

    // GitHub link
    let link_rc = RECT { left: pad, top: y, right: pad + sx(app, 300), bottom: y + sx(app, 24) };
    let link_col = if app.about_hover == BtnId::AboutGithub { blend(rgb(255, 255, 255), th.accent, 0.2) } else { th.accent };
    draw_text_utf16(mem, GITHUB_URL, link_rc, link_col, app.font_ui, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
    app.about_hits.push(HitBox { id: BtnId::AboutGithub, rc: link_rc });
    y += sx(app, 34);

    // Card with details
    let card = RECT { left: pad, top: y, right: w - pad, bottom: y + sx(app, 118) };
    if let Some(gp) = gp_ptr {
        (*gp).round_rect(g, &card, sf(app, 10.0), Some((th.panel, 255)), Some((th.border, 255, sf(app, 1.0))));
    }
    let rows = [
        ("Version", VERSION),
        ("Engine", "libmpv2 + GDI+ HD vector UI"),
        ("Appearance", "9 heritage themes & 5 fonts"),
        ("License", "GPL-3.0-or-later"),
    ];
    let mut ry = card.top + sx(app, 10);
    for (k, v) in rows {
        draw_text_utf16(mem, k, RECT { left: card.left + sx(app, 14), top: ry, right: card.left + sx(app, 112), bottom: ry + sx(app, 22) }, th.muted, app.font_ui, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
        draw_text_utf16(mem, v, RECT { left: card.left + sx(app, 116), top: ry, right: card.right - sx(app, 12), bottom: ry + sx(app, 22) }, th.text, app.font_title, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
        ry += sx(app, 25);
    }
    y = card.bottom + sx(app, 18);

    // Auto-resume checkbox
    let chk_rc = RECT { left: pad, top: y, right: w - pad, bottom: y + sx(app, 28) };
    let box_sz = sx(app, 18);
    let box_rc = RECT { left: pad, top: y + sx(app, 5), right: pad + box_sz, bottom: y + sx(app, 5) + box_sz };
    if let Some(gp) = gp_ptr {
        let fill = if app.cfg.auto_resume { (th.accent, 255) } else { (th.panel, 255) };
        let bd = Some((if app.cfg.auto_resume || app.about_hover == BtnId::AboutAutoResume { th.accent } else { th.border }, 255, sf(app, 1.5)));
        (*gp).round_rect(g, &box_rc, sf(app, 4.0), Some(fill), bd);
        if app.cfg.auto_resume {
            let s = sf(app, 1.0);
            let (cx, cy) = (box_rc.cx(), box_rc.cy());
            (*gp).lines(g, &[
                PointF { x: cx - 4.2 * s, y: cy + 0.2 * s },
                PointF { x: cx - 1.2 * s, y: cy + 3.4 * s },
                PointF { x: cx + 4.4 * s, y: cy - 3.4 * s },
            ], th.accent_fg, 2.0 * s);
        }
    }
    draw_text_utf16(mem, "Auto-resume last video when opening app", RECT { left: pad + box_sz + sx(app, 10), top: y, right: w - pad, bottom: y + sx(app, 28) }, th.text, app.font_ui, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
    app.about_hits.push(HitBox { id: BtnId::AboutAutoResume, rc: chk_rc });

    // Bottom buttons
    let by = h - sx(app, 54);
    let bh = sx(app, 34);
    let sc_rc = RECT { left: pad, top: by, right: pad + sx(app, 106), bottom: by + bh };
    let up_rc = RECT { left: sc_rc.right + sx(app, 10), top: by, right: sc_rc.right + sx(app, 134), bottom: by + bh };
    let cl_rc = RECT { left: w - pad - sx(app, 92), top: by, right: w - pad, bottom: by + bh };
    draw_pill_btn(app, gp_ptr, g, mem, &sc_rc, "Shortcuts", app.about_hover == BtnId::AboutShortcuts, false);
    draw_pill_btn(app, gp_ptr, g, mem, &up_rc, "Check Updates", app.about_hover == BtnId::AboutUpdates, false);
    draw_pill_btn(app, gp_ptr, g, mem, &cl_rc, "Close", app.about_hover == BtnId::AboutClose, true);
    app.about_hits.push(HitBox { id: BtnId::AboutShortcuts, rc: sc_rc });
    app.about_hits.push(HitBox { id: BtnId::AboutUpdates, rc: up_rc });
    app.about_hits.push(HitBox { id: BtnId::AboutClose, rc: cl_rc });

    if let Some(gp) = gp_ptr { (*gp).end(g); }
    BitBlt(hdc, 0, 0, w, h, mem, 0, 0, SRCCOPY);
    SelectObject(mem, old_bmp);
    DeleteObject(bmp);
    DeleteDC(mem);
    EndPaint(hwnd, &ps);
}

unsafe fn paint_shortcuts(app: &mut App, hwnd: HWND) {
    let mut ps: PAINTSTRUCT = std::mem::zeroed();
    let hdc = BeginPaint(hwnd, &mut ps);
    let mut rc = RECT::default();
    GetClientRect(hwnd, &mut rc);
    let (w, h) = (rc.w(), rc.h());
    let mem = CreateCompatibleDC(hdc);
    let bmp = CreateCompatibleBitmap(hdc, w, h);
    let old_bmp = SelectObject(mem, bmp);

    let th = theme(app);
    fill_rect_color(mem, &rc, th.surface);
    let gp_ptr = app.gp.as_ref().map(|gp| gp as *const GdiPlus);
    let g = gp_ptr.map(|gp| (*gp).begin(mem)).unwrap_or(ptr::null_mut());

    let pad = sx(app, 22);
    let mut y = sx(app, 18);
    draw_text_utf16(mem, "Keyboard Shortcuts", RECT { left: pad, top: y, right: w - pad, bottom: y + sx(app, 28) }, th.text, app.font_big, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
    y += sx(app, 36);

    for (key, desc) in SHORTCUT_ITEMS {
        let badge = RECT { left: pad, top: y + sx(app, 1), right: pad + sx(app, 96), bottom: y + sx(app, 23) };
        if let Some(gp) = gp_ptr {
            (*gp).round_rect(g, &badge, sf(app, 5.0), Some((th.hover, 255)), Some((th.border, 255, sf(app, 1.0))));
        }
        draw_text_utf16(mem, key, badge, th.accent, app.font_small, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        draw_text_utf16(mem, desc, RECT { left: badge.right + sx(app, 12), top: y, right: w - pad, bottom: y + sx(app, 24) }, th.text, app.font_ui, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
        y += sx(app, 26);
    }

    app.sc_hits.clear();
    let cl_rc = RECT { left: w - pad - sx(app, 92), top: h - sx(app, 48), right: w - pad, bottom: h - sx(app, 16) };
    draw_pill_btn(app, gp_ptr, g, mem, &cl_rc, "Close", app.sc_hover == BtnId::ScClose, true);
    app.sc_hits.push(HitBox { id: BtnId::ScClose, rc: cl_rc });

    if let Some(gp) = gp_ptr { (*gp).end(g); }
    BitBlt(hdc, 0, 0, w, h, mem, 0, 0, SRCCOPY);
    SelectObject(mem, old_bmp);
    DeleteObject(bmp);
    DeleteDC(mem);
    EndPaint(hwnd, &ps);
}

unsafe extern "system" fn about_proc(hwnd: HWND, msg: UINT, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if APP.is_null() { return DefWindowProcW(hwnd, msg, wp, lp); }
    let app = &mut *APP;
    match msg {
        WM_ERASEBKGND => 1,
        WM_PAINT => { paint_about(app, hwnd); 0 }
        WM_MOUSEMOVE => {
            let (x, y) = mouse_xy(lp);
            track_leave(hwnd);
            let hit = find_hit(&app.about_hits, x, y).map(|h| h.id).unwrap_or(BtnId::None);
            if hit != app.about_hover {
                app.about_hover = hit;
                InvalidateRect(hwnd, ptr::null(), 0);
            }
            SetCursor(LoadCursorW(ptr::null_mut(), if hit != BtnId::None { IDC_HAND } else { IDC_ARROW }));
            0
        }
        WM_MOUSELEAVE => {
            if app.about_hover != BtnId::None {
                app.about_hover = BtnId::None;
                InvalidateRect(hwnd, ptr::null(), 0);
            }
            0
        }
        WM_LBUTTONDOWN => {
            let (x, y) = mouse_xy(lp);
            if let Some(h) = find_hit(&app.about_hits, x, y) {
                match h.id {
                    BtnId::AboutAutoResume => {
                        app.cfg.auto_resume = !app.cfg.auto_resume;
                        app.cfg.save();
                        InvalidateRect(hwnd, ptr::null(), 0);
                    }
                    BtnId::AboutGithub => open_url_external(hwnd, GITHUB_URL),
                    BtnId::AboutUpdates => open_url_external(hwnd, RELEASES_URL),
                    BtnId::AboutShortcuts => show_shortcuts(app),
                    BtnId::AboutClose => {
                        EnableWindow(app.main_hwnd, 1);
                        DestroyWindow(hwnd);
                        app.about_hwnd = ptr::null_mut();
                        SetFocus(app.main_hwnd);
                    }
                    _ => {}
                }
            }
            0
        }
        WM_KEYDOWN if wp == VK_ESCAPE => {
            EnableWindow(app.main_hwnd, 1);
            DestroyWindow(hwnd);
            app.about_hwnd = ptr::null_mut();
            SetFocus(app.main_hwnd);
            0
        }
        WM_CLOSE => {
            EnableWindow(app.main_hwnd, 1);
            app.about_hwnd = ptr::null_mut();
            DestroyWindow(hwnd);
            SetFocus(app.main_hwnd);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

unsafe extern "system" fn shortcuts_proc(hwnd: HWND, msg: UINT, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if APP.is_null() { return DefWindowProcW(hwnd, msg, wp, lp); }
    let app = &mut *APP;
    match msg {
        WM_ERASEBKGND => 1,
        WM_PAINT => { paint_shortcuts(app, hwnd); 0 }
        WM_MOUSEMOVE => {
            let (x, y) = mouse_xy(lp);
            track_leave(hwnd);
            let hit = find_hit(&app.sc_hits, x, y).map(|h| h.id).unwrap_or(BtnId::None);
            if hit != app.sc_hover {
                app.sc_hover = hit;
                InvalidateRect(hwnd, ptr::null(), 0);
            }
            SetCursor(LoadCursorW(ptr::null_mut(), if hit != BtnId::None { IDC_HAND } else { IDC_ARROW }));
            0
        }
        WM_LBUTTONDOWN => {
            let (x, y) = mouse_xy(lp);
            if find_hit(&app.sc_hits, x, y).is_some() {
                DestroyWindow(hwnd);
                app.shortcuts_hwnd = ptr::null_mut();
            }
            0
        }
        WM_KEYDOWN if wp == VK_ESCAPE => {
            DestroyWindow(hwnd);
            app.shortcuts_hwnd = ptr::null_mut();
            0
        }
        WM_CLOSE => {
            app.shortcuts_hwnd = ptr::null_mut();
            DestroyWindow(hwnd);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

unsafe fn show_about(app: &mut App) {
    if !app.about_hwnd.is_null() { return; }
    let mut prc = RECT::default();
    GetWindowRect(app.main_hwnd, &mut prc);
    let (dw, dh) = (sx(app, 520), sx(app, 420));
    let dx = prc.left + (prc.w() - dw) / 2;
    let dy = prc.top + (prc.h() - dh) / 2;
    app.about_hwnd = CreateWindowExW(
        0, to_wide("LitePlayAboutDlg").as_ptr(), to_wide("About LitePlay").as_ptr(),
        WS_POPUP | WS_CAPTION | WS_SYSMENU | WS_VISIBLE,
        dx, dy, dw, dh, app.main_hwnd, ptr::null_mut(), app.hinst, ptr::null_mut(),
    );
    apply_window_icons(app.hinst, app.about_hwnd);
    EnableWindow(app.main_hwnd, 0);
}

unsafe fn show_shortcuts(app: &mut App) {
    if !app.shortcuts_hwnd.is_null() { return; }
    let mut prc = RECT::default();
    GetWindowRect(app.main_hwnd, &mut prc);
    let (dw, dh) = (sx(app, 470), sx(app, 560));
    let dx = prc.left + (prc.w() - dw) / 2;
    let dy = prc.top + (prc.h() - dh) / 2;
    let owner = if !app.about_hwnd.is_null() { app.about_hwnd } else { app.main_hwnd };
    app.shortcuts_hwnd = CreateWindowExW(
        0, to_wide("LitePlayShortcutsDlg").as_ptr(), to_wide("Keyboard Shortcuts").as_ptr(),
        WS_POPUP | WS_CAPTION | WS_SYSMENU | WS_VISIBLE,
        dx, dy, dw, dh, owner, ptr::null_mut(), app.hinst, ptr::null_mut(),
    );
    apply_window_icons(app.hinst, app.shortcuts_hwnd);
}

// ============================================================
// Playback & Playlist Operations
// ============================================================

unsafe fn play_index(app: &mut App, idx: usize) {
    if idx >= app.playlist.len() { return; }
    app.current = idx;
    let target = app.playlist[idx].clone();
    SendMessageW(app.list_hwnd, LB_SETCURSEL, idx, 0);
    let fname = Path::new(&target).file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| target.clone());
    app.current_title = fname.clone();
    app.media_badge.clear();
    app.paused = false;
    app.ab_state = 0;
    app.cfg.last_file = target.clone();
    app.cfg.last_pos = 0.0;
    app.cfg.save();

    SetWindowTextW(app.main_hwnd, to_wide(&format!("{fname} — LitePlay")).as_ptr());
    if let Some(mpv) = &app.mpv {
        mpv.cmd(&["loadfile", &target, "replace"]);
        mpv.set_str("pause", "no");
    }
    repaint_ui(app);
}

unsafe fn add_file(app: &mut App, path: String, play: bool) {
    let fname = Path::new(&path).file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| path.clone());
    SendMessageW(app.list_hwnd, LB_ADDSTRING, 0, to_wide(&fname).as_ptr() as LPARAM);
    app.playlist.push(path);
    let idx = app.playlist.len() - 1;
    if play { play_index(app, idx); } else { InvalidateRect(app.pl_hdr_hwnd, ptr::null(), 0); }
}

unsafe fn clear_playlist(app: &mut App) {
    app.playlist.clear();
    app.current = 0;
    SendMessageW(app.list_hwnd, LB_RESETCONTENT, 0, 0);
    InvalidateRect(app.pl_hdr_hwnd, ptr::null(), 0);
}

unsafe fn next_rand(app: &mut App, max: usize) -> usize {
    if max <= 1 { return 0; }
    let mut x = app.rng_state;
    x ^= x >> 12; x ^= x << 25; x ^= x >> 27;
    app.rng_state = x;
    ((x.wrapping_mul(0x2545_f491_4f6c_dd1d)) as usize) % max
}

unsafe fn cycle_repeat(app: &mut App) {
    app.cfg.repeat_mode = (app.cfg.repeat_mode + 1) % 3;
    app.cfg.save();
    if let Some(m) = &app.mpv {
        m.osd(match app.cfg.repeat_mode { 1 => "Repeat: All", 2 => "Repeat: One", _ => "Repeat: Off" });
    }
    InvalidateRect(app.ctrl_hwnd, ptr::null(), 0);
}

unsafe fn toggle_shuffle(app: &mut App) {
    app.cfg.shuffle = !app.cfg.shuffle;
    app.cfg.save();
    if let Some(m) = &app.mpv { m.osd(if app.cfg.shuffle { "Shuffle: On" } else { "Shuffle: Off" }); }
    InvalidateRect(app.ctrl_hwnd, ptr::null(), 0);
}

unsafe fn advance_playlist(app: &mut App, manual: bool) {
    if app.playlist.is_empty() { return; }
    if !manual && app.cfg.repeat_mode == 2 { play_index(app, app.current); return; }
    if app.cfg.shuffle && app.playlist.len() > 1 {
        let mut next = next_rand(app, app.playlist.len());
        if next == app.current { next = (next + 1) % app.playlist.len(); }
        play_index(app, next);
        return;
    }
    if app.current + 1 < app.playlist.len() { play_index(app, app.current + 1); }
    else if manual || app.cfg.repeat_mode == 1 { play_index(app, 0); }
}

unsafe fn toggle_fullscreen(app: &mut App) {
    app.fullscreen = !app.fullscreen;
    app.fs_controls_hidden = false;
    app.idle_ticks = 0;
    ShowWindow(app.main_hwnd, if app.fullscreen { SW_MAXIMIZE } else { SW_RESTORE });
    layout(app);
}

unsafe fn set_volume(app: &mut App, vol: f64) {
    app.cfg.volume = vol.clamp(0.0, 150.0);
    if let Some(m) = &app.mpv {
        m.set_str("volume", &format!("{:.0}", app.cfg.volume));
        m.osd(&format!("Volume: {:.0}%", app.cfg.volume));
    }
    InvalidateRect(app.ctrl_hwnd, ptr::null(), 0);
}

unsafe fn step_speed(app: &mut App, delta: f64) {
    let next = (((app.speed + delta) * 4.0).round() / 4.0).clamp(0.25, 4.0);
    app.speed = next;
    if let Some(m) = &app.mpv {
        m.set_str("speed", &format!("{next:.2}"));
        m.osd(&format!("Speed: {next:.2}x"));
    }
    InvalidateRect(app.ctrl_hwnd, ptr::null(), 0);
}

unsafe fn cycle_ab_loop(app: &mut App) {
    if let Some(m) = &app.mpv {
        m.cmd(&["ab-loop"]);
        app.ab_state = (app.ab_state + 1) % 3;
        m.osd(match app.ab_state { 1 => "A-B Loop: A set", 2 => "A-B Loop: Active", _ => "A-B Loop: Cleared" });
    }
    InvalidateRect(app.ctrl_hwnd, ptr::null(), 0);
}

// ============================================================
// File / Folder / Subtitle / URL Dialogs
// ============================================================

unsafe fn open_file_dialog(app: &mut App) {
    let mut buf = vec![0u16; 32768];
    let filter = to_wide("Media Files\0*.mp4;*.mkv;*.avi;*.mov;*.wmv;*.webm;*.flv;*.m4v;*.ts;*.mp3;*.flac;*.wav;*.ogg;*.opus;*.m4a;*.aac\0All Files\0*.*\0");
    let title = to_wide("Open Media File(s)");
    let mut ofn: OPENFILENAMEW = std::mem::zeroed();
    ofn.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as DWORD;
    ofn.hwndOwner = app.main_hwnd;
    ofn.lpstrFilter = filter.as_ptr();
    ofn.lpstrFile = buf.as_mut_ptr();
    ofn.nMaxFile = buf.len() as DWORD;
    ofn.lpstrTitle = title.as_ptr();
    ofn.Flags = OFN_EXPLORER | OFN_FILEMUSTEXIST | OFN_ALLOWMULTISELECT | OFN_NOCHANGEDIR;
    if GetOpenFileNameW(&mut ofn) != 0 {
        let mut parts = Vec::new();
        let mut start = 0;
        while start < buf.len() {
            if let Some(rel) = buf[start..].iter().position(|&c| c == 0) {
                if rel == 0 { break; }
                parts.push(String::from_utf16_lossy(&buf[start..start + rel]));
                start += rel + 1;
            } else { break; }
        }
        if parts.len() == 1 { add_file(app, parts[0].clone(), true); }
        else if parts.len() > 1 {
            let dir = &parts[0];
            let first = app.playlist.len();
            for name in &parts[1..] { add_file(app, format!("{dir}\\{name}"), false); }
            play_index(app, first);
        }
    }
}

unsafe fn open_subtitle_dialog(app: &mut App) {
    let mut buf = vec![0u16; 4096];
    let filter = to_wide("Subtitles\0*.srt;*.ass;*.ssa;*.vtt;*.sub\0All Files\0*.*\0");
    let title = to_wide("Load External Subtitle");
    let mut ofn: OPENFILENAMEW = std::mem::zeroed();
    ofn.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as DWORD;
    ofn.hwndOwner = app.main_hwnd;
    ofn.lpstrFilter = filter.as_ptr();
    ofn.lpstrFile = buf.as_mut_ptr();
    ofn.nMaxFile = buf.len() as DWORD;
    ofn.lpstrTitle = title.as_ptr();
    ofn.Flags = OFN_EXPLORER | OFN_FILEMUSTEXIST | OFN_NOCHANGEDIR;
    if GetOpenFileNameW(&mut ofn) != 0 {
        let path = from_wide(&buf);
        if let Some(m) = &app.mpv {
            m.cmd(&["sub-add", &path, "select"]);
            app.sub_visible = true;
            m.osd("Subtitle loaded");
        }
        InvalidateRect(app.ctrl_hwnd, ptr::null(), 0);
    }
}

unsafe fn open_folder_dialog(app: &mut App) {
    let mut display = vec![0u16; 1024];
    let title = to_wide("Select Media Folder");
    let mut bi: BROWSEINFOW = std::mem::zeroed();
    bi.hwndOwner = app.main_hwnd;
    bi.pszDisplayName = display.as_mut_ptr();
    bi.lpszTitle = title.as_ptr();
    bi.ulFlags = 0x0041;
    let pidl = SHBrowseForFolderW(&mut bi);
    if !pidl.is_null() {
        let mut path_buf = vec![0u16; 1024];
        if SHGetPathFromIDListW(pidl, path_buf.as_mut_ptr()) != 0 {
            let folder = from_wide(&path_buf);
            if let Ok(entries) = std::fs::read_dir(&folder) {
                let mut files: Vec<PathBuf> = entries.filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.is_file() && is_media_file(p)).collect();
                files.sort();
                let first = app.playlist.len();
                let added = files.len();
                for f in files { add_file(app, f.to_string_lossy().into_owned(), false); }
                if added > 0 { play_index(app, first); }
            }
        }
        CoTaskMemFree(pidl);
    }
}

unsafe extern "system" fn url_dlg_proc(hwnd: HWND, msg: UINT, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_COMMAND => {
            let id = wp & 0xFFFF;
            if (id == ID_URL_OK || id == ID_URL_CANCEL) && !APP.is_null() {
                let app = &mut *APP;
                if id == ID_URL_OK {
                    let mut buf = vec![0u16; 2048];
                    let len = GetWindowTextW(app.url_edit_hwnd, buf.as_mut_ptr(), 2048);
                    if len > 0 {
                        let url = from_wide(&buf[..len as usize]).trim().to_string();
                        if !url.is_empty() { add_file(app, url, true); }
                    }
                }
                EnableWindow(app.main_hwnd, 1);
                DestroyWindow(hwnd);
                app.url_dlg_hwnd = ptr::null_mut();
                SetFocus(app.main_hwnd);
            }
            0
        }
        WM_CLOSE => {
            if !APP.is_null() {
                let app = &mut *APP;
                EnableWindow(app.main_hwnd, 1);
                app.url_dlg_hwnd = ptr::null_mut();
            }
            DestroyWindow(hwnd);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

unsafe fn open_url_dialog(app: &mut App) {
    if !app.url_dlg_hwnd.is_null() { return; }
    let mut prc = RECT::default();
    GetWindowRect(app.main_hwnd, &mut prc);
    let (dw, dh) = (sx(app, 460), sx(app, 140));
    let dlg = CreateWindowExW(
        0, to_wide("LitePlayUrlDlg").as_ptr(), to_wide("Open Network Stream").as_ptr(),
        WS_POPUP | WS_CAPTION | WS_SYSMENU | WS_VISIBLE,
        prc.left + (prc.w() - dw) / 2, prc.top + (prc.h() - dh) / 2, dw, dh,
        app.main_hwnd, ptr::null_mut(), app.hinst, ptr::null_mut(),
    );
    apply_window_icons(app.hinst, dlg);
    app.url_dlg_hwnd = dlg;
    let lbl = CreateWindowExW(0, to_wide("STATIC").as_ptr(), to_wide("Enter stream URL (http / https / rtsp / udp):").as_ptr(), WS_CHILD | WS_VISIBLE, sx(app, 16), sx(app, 14), sx(app, 420), sx(app, 20), dlg, ptr::null_mut(), app.hinst, ptr::null_mut());
    let edit = CreateWindowExW(0, to_wide("EDIT").as_ptr(), to_wide("").as_ptr(), WS_CHILD | WS_VISIBLE | WS_BORDER | ES_AUTOHSCROLL | WS_TABSTOP, sx(app, 16), sx(app, 38), sx(app, 412), sx(app, 26), dlg, ID_URL_EDIT as HMENU, app.hinst, ptr::null_mut());
    let ok = CreateWindowExW(0, to_wide("BUTTON").as_ptr(), to_wide("Open").as_ptr(), WS_CHILD | WS_VISIBLE | BS_DEFPUSHBUTTON | WS_TABSTOP, sx(app, 260), sx(app, 74), sx(app, 80), sx(app, 28), dlg, ID_URL_OK as HMENU, app.hinst, ptr::null_mut());
    let cancel = CreateWindowExW(0, to_wide("BUTTON").as_ptr(), to_wide("Cancel").as_ptr(), WS_CHILD | WS_VISIBLE | BS_PUSHBUTTON | WS_TABSTOP, sx(app, 348), sx(app, 74), sx(app, 80), sx(app, 28), dlg, ID_URL_CANCEL as HMENU, app.hinst, ptr::null_mut());
    for h in [lbl, edit, ok, cancel] { SendMessageW(h, WM_SETFONT, app.font_ui as WPARAM, 1); }
    app.url_edit_hwnd = edit;
    EnableWindow(app.main_hwnd, 0);
    SetFocus(edit);
}

unsafe fn open_url_external(hwnd: HWND, url: &str) {
    ShellExecuteW(hwnd, to_wide("open").as_ptr(), to_wide(url).as_ptr(), ptr::null(), ptr::null(), SW_SHOW);
}

// ============================================================
// Popup Menus
// ============================================================

unsafe fn show_popup_at(app: &mut App, anchor: HWND, menu: HMENU, x: i32, y: i32) {
    let mut pt = POINT { x, y };
    ClientToScreen(anchor, &mut pt);
    let cmd = TrackPopupMenu(menu, TPM_RIGHTBUTTON | TPM_RETURNCMD | TPM_NONOTIFY, pt.x, pt.y, 0, app.main_hwnd, ptr::null()) as usize;
    DestroyMenu(menu);
    if cmd != 0 { dispatch_cmd(app, cmd); }
}

unsafe fn show_themes_menu(app: &mut App, anchor: HWND, rc: &RECT) {
    let menu = CreatePopupMenu();
    for (i, th) in THEMES.iter().enumerate() {
        AppendMenuW(menu, MF_STRING | if i == app.cfg.theme_idx { MF_CHECKED } else { 0 }, CMD_THEME_BASE + i, to_wide(th.name).as_ptr());
    }
    AppendMenuW(menu, MF_SEPARATOR, 0, ptr::null());
    for (i, f) in FONTS.iter().enumerate() {
        AppendMenuW(menu, MF_STRING | if i == app.cfg.font_idx { MF_CHECKED } else { 0 }, CMD_FONT_BASE + i, to_wide(&format!("Font: {}", f.name)).as_ptr());
    }
    show_popup_at(app, anchor, menu, rc.left, rc.bottom);
}

unsafe fn show_speed_menu(app: &mut App, anchor: HWND, rc: &RECT) {
    let menu = CreatePopupMenu();
    for (i, &s) in SPEED_PRESETS.iter().enumerate() {
        AppendMenuW(menu, MF_STRING | if (app.speed - s).abs() < 0.01 { MF_CHECKED } else { 0 }, CMD_SPEED_BASE + i, to_wide(&format!("{s:.2}x")).as_ptr());
    }
    show_popup_at(app, anchor, menu, rc.left, rc.top);
}

unsafe fn show_main_menu(app: &mut App, anchor: HWND, rc: &RECT) {
    let menu = CreatePopupMenu();
    let file = CreatePopupMenu();
    AppendMenuW(file, MF_STRING, CMD_OPEN_FILE, to_wide("Open File(s)...\tCtrl+O").as_ptr());
    AppendMenuW(file, MF_STRING, CMD_OPEN_FOLDER, to_wide("Open Folder...").as_ptr());
    AppendMenuW(file, MF_STRING, CMD_OPEN_URL, to_wide("Open Network Stream...\tCtrl+U").as_ptr());
    AppendMenuW(file, MF_STRING, CMD_OPEN_SUB, to_wide("Load External Subtitle...").as_ptr());
    AppendMenuW(file, MF_SEPARATOR, 0, ptr::null());
    AppendMenuW(file, MF_STRING | if app.cfg.auto_resume { MF_CHECKED } else { 0 }, CMD_AUTO_RESUME, to_wide("Auto-resume last video on startup").as_ptr());
    AppendMenuW(file, MF_SEPARATOR, 0, ptr::null());
    AppendMenuW(file, MF_STRING, CMD_QUIT, to_wide("Quit\tQ").as_ptr());
    AppendMenuW(menu, MF_POPUP, file as usize, to_wide("File").as_ptr());

    let tracks = CreatePopupMenu();
    if let Some(m) = &app.mpv {
        let list = m.list_tracks();
        let audio = CreatePopupMenu();
        let mut any_a = false;
        for t in list.iter().filter(|t| t.kind == "audio") {
            any_a = true;
            AppendMenuW(audio, MF_STRING | if t.selected { MF_CHECKED } else { 0 }, CMD_AUDIO_TRACK_BASE + t.id as usize, to_wide(&t.label).as_ptr());
        }
        if !any_a { AppendMenuW(audio, MF_STRING, 0, to_wide("(No audio tracks)").as_ptr()); }
        AppendMenuW(tracks, MF_POPUP, audio as usize, to_wide("Audio Tracks").as_ptr());

        let subs = CreatePopupMenu();
        AppendMenuW(subs, MF_STRING | if !app.sub_visible { MF_CHECKED } else { 0 }, CMD_SUB_OFF, to_wide("Off").as_ptr());
        for t in list.iter().filter(|t| t.kind == "sub") {
            AppendMenuW(subs, MF_STRING | if t.selected && app.sub_visible { MF_CHECKED } else { 0 }, CMD_SUB_TRACK_BASE + t.id as usize, to_wide(&t.label).as_ptr());
        }
        AppendMenuW(subs, MF_SEPARATOR, 0, ptr::null());
        AppendMenuW(subs, MF_STRING, CMD_OPEN_SUB, to_wide("Load Subtitle File...").as_ptr());
        AppendMenuW(tracks, MF_POPUP, subs as usize, to_wide("Subtitles").as_ptr());
    }
    AppendMenuW(menu, MF_POPUP, tracks as usize, to_wide("Tracks").as_ptr());

    let video = CreatePopupMenu();
    let aspect = CreatePopupMenu();
    for (i, (label, _)) in ASPECT_PRESETS.iter().enumerate() {
        AppendMenuW(aspect, MF_STRING | if i == app.aspect_idx { MF_CHECKED } else { 0 }, CMD_ASPECT_BASE + i, to_wide(label).as_ptr());
    }
    AppendMenuW(video, MF_POPUP, aspect as usize, to_wide("Aspect Ratio").as_ptr());

    let rot = CreatePopupMenu();
    for (i, (label, _)) in ROTATE_PRESETS.iter().enumerate() {
        AppendMenuW(rot, MF_STRING | if i == app.rotate_idx { MF_CHECKED } else { 0 }, CMD_ROTATE_BASE + i, to_wide(label).as_ptr());
    }
    AppendMenuW(video, MF_POPUP, rot as usize, to_wide("Rotate").as_ptr());

    let eq = CreatePopupMenu();
    AppendMenuW(eq, MF_STRING, CMD_BRIGHT_UP, to_wide("Brightness +5").as_ptr());
    AppendMenuW(eq, MF_STRING, CMD_BRIGHT_DN, to_wide("Brightness -5").as_ptr());
    AppendMenuW(eq, MF_STRING, CMD_CONTRAST_UP, to_wide("Contrast +5").as_ptr());
    AppendMenuW(eq, MF_STRING, CMD_CONTRAST_DN, to_wide("Contrast -5").as_ptr());
    AppendMenuW(eq, MF_STRING, CMD_SAT_UP, to_wide("Saturation +5").as_ptr());
    AppendMenuW(eq, MF_STRING, CMD_SAT_DN, to_wide("Saturation -5").as_ptr());
    AppendMenuW(eq, MF_SEPARATOR, 0, ptr::null());
    AppendMenuW(eq, MF_STRING, CMD_EQ_RESET, to_wide("Reset Picture").as_ptr());
    AppendMenuW(video, MF_POPUP, eq as usize, to_wide("Picture").as_ptr());
    AppendMenuW(menu, MF_POPUP, video as usize, to_wide("Video").as_ptr());

    AppendMenuW(menu, MF_SEPARATOR, 0, ptr::null());
    AppendMenuW(menu, MF_STRING, CMD_SHORTCUTS, to_wide("Keyboard Shortcuts").as_ptr());
    AppendMenuW(menu, MF_STRING, CMD_GITHUB, to_wide("Open GitHub Page").as_ptr());
    AppendMenuW(menu, MF_STRING, CMD_UPDATES, to_wide("Check for Updates...").as_ptr());
    AppendMenuW(menu, MF_STRING, CMD_ABOUT, to_wide("About LitePlay").as_ptr());

    show_popup_at(app, anchor, menu, rc.left, rc.bottom);
}

unsafe fn dispatch_cmd(app: &mut App, cmd: usize) {
    match cmd {
        CMD_OPEN_FILE => open_file_dialog(app),
        CMD_OPEN_FOLDER => open_folder_dialog(app),
        CMD_OPEN_URL => open_url_dialog(app),
        CMD_OPEN_SUB => open_subtitle_dialog(app),
        CMD_QUIT => PostQuitMessage(0),
        CMD_PLAY_TOGGLE => if let Some(m) = &app.mpv { m.toggle_pause(); },
        CMD_STOP => {
            if let Some(m) = &app.mpv { m.cmd(&["stop"]); }
            app.pos = 0.0; app.dur = 0.0; app.paused = true; app.media_badge.clear();
            repaint_ui(app);
        }
        CMD_PREV => if !app.playlist.is_empty() {
            let prev = if app.current > 0 { app.current - 1 } else { app.playlist.len() - 1 };
            play_index(app, prev);
        },
        CMD_NEXT => advance_playlist(app, true),
        CMD_REWIND => if let Some(m) = &app.mpv { m.seek_rel(-10.0); },
        CMD_FORWARD => if let Some(m) = &app.mpv { m.seek_rel(10.0); },
        CMD_REPEAT => cycle_repeat(app),
        CMD_SHUFFLE => toggle_shuffle(app),
        CMD_AB => cycle_ab_loop(app),
        CMD_SHOT => if let Some(m) = &app.mpv { m.cmd(&["screenshot", "video"]); m.osd("Screenshot saved"); },
        CMD_MUTE => if let Some(m) = &app.mpv { m.cmd(&["cycle", "mute"]); },
        CMD_FS => toggle_fullscreen(app),
        CMD_PLAYLIST => { app.playlist_visible = !app.playlist_visible; layout(app); InvalidateRect(app.header_hwnd, ptr::null(), 0); }
        CMD_SUB_TOGGLE => if let Some(m) = &app.mpv { m.cmd(&["cycle", "sub-visibility"]); },
        CMD_SUB_CYCLE => if let Some(m) = &app.mpv { m.cmd(&["cycle", "sub"]); },
        CMD_AUDIO_CYCLE => if let Some(m) = &app.mpv { m.cmd(&["cycle", "audio"]); },
        CMD_AUTO_RESUME => { app.cfg.auto_resume = !app.cfg.auto_resume; app.cfg.save(); }
        CMD_BRIGHT_UP => if let Some(m) = &app.mpv { m.adjust_eq("brightness", 5); },
        CMD_BRIGHT_DN => if let Some(m) = &app.mpv { m.adjust_eq("brightness", -5); },
        CMD_CONTRAST_UP => if let Some(m) = &app.mpv { m.adjust_eq("contrast", 5); },
        CMD_CONTRAST_DN => if let Some(m) = &app.mpv { m.adjust_eq("contrast", -5); },
        CMD_SAT_UP => if let Some(m) = &app.mpv { m.adjust_eq("saturation", 5); },
        CMD_SAT_DN => if let Some(m) = &app.mpv { m.adjust_eq("saturation", -5); },
        CMD_EQ_RESET => if let Some(m) = &app.mpv {
            m.set_str("brightness", "0"); m.set_str("contrast", "0"); m.set_str("saturation", "0");
            m.osd("Picture reset");
        },
        CMD_ABOUT => show_about(app),
        CMD_SHORTCUTS => show_shortcuts(app),
        CMD_GITHUB => open_url_external(app.main_hwnd, GITHUB_URL),
        CMD_UPDATES => open_url_external(app.main_hwnd, RELEASES_URL),
        CMD_SUB_OFF => { if let Some(m) = &app.mpv { m.set_str("sid", "no"); } app.sub_visible = false; InvalidateRect(app.ctrl_hwnd, ptr::null(), 0); }
        x if x >= CMD_THEME_BASE && x < CMD_THEME_BASE + THEMES.len() => apply_theme(app, x - CMD_THEME_BASE),
        x if x >= CMD_FONT_BASE && x < CMD_FONT_BASE + FONTS.len() => apply_font(app, x - CMD_FONT_BASE),
        x if x >= CMD_SPEED_BASE && x < CMD_SPEED_BASE + SPEED_PRESETS.len() => {
            let s = SPEED_PRESETS[x - CMD_SPEED_BASE];
            app.speed = s;
            if let Some(m) = &app.mpv { m.set_str("speed", &format!("{s:.2}")); m.osd(&format!("Speed: {s:.2}x")); }
            InvalidateRect(app.ctrl_hwnd, ptr::null(), 0);
        }
        x if x >= CMD_ASPECT_BASE && x < CMD_ASPECT_BASE + ASPECT_PRESETS.len() => {
            app.aspect_idx = x - CMD_ASPECT_BASE;
            let (label, val) = ASPECT_PRESETS[app.aspect_idx];
            if let Some(m) = &app.mpv { m.set_str("video-aspect-override", val); m.osd(&format!("Aspect: {label}")); }
        }
        x if x >= CMD_ROTATE_BASE && x < CMD_ROTATE_BASE + ROTATE_PRESETS.len() => {
            app.rotate_idx = x - CMD_ROTATE_BASE;
            let (label, val) = ROTATE_PRESETS[app.rotate_idx];
            if let Some(m) = &app.mpv { m.set_str("video-rotate", val); m.osd(&format!("Rotate: {label}")); }
        }
        x if x >= CMD_AUDIO_TRACK_BASE && x < CMD_AUDIO_TRACK_BASE + 90 => {
            if let Some(m) = &app.mpv { m.set_str("aid", &(x - CMD_AUDIO_TRACK_BASE).to_string()); }
        }
        x if x >= CMD_SUB_TRACK_BASE && x < CMD_SUB_TRACK_BASE + 90 => {
            if let Some(m) = &app.mpv {
                m.set_str("sid", &(x - CMD_SUB_TRACK_BASE).to_string());
                m.set_str("sub-visibility", "yes");
            }
            app.sub_visible = true;
            InvalidateRect(app.ctrl_hwnd, ptr::null(), 0);
        }
        _ => {}
    }
}

unsafe fn find_hit(hits: &[HitBox], x: i32, y: i32) -> Option<HitBox> {
    hits.iter().copied().find(|h| h.rc.contains(x, y))
}

unsafe fn track_leave(hwnd: HWND) {
    let mut tme = TRACKMOUSEEVENT { cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as DWORD, dwFlags: TME_LEAVE, hwndTrack: hwnd, dwHoverTime: 0 };
    TrackMouseEvent(&mut tme);
}

fn mouse_xy(lp: LPARAM) -> (i32, i32) {
    ((lp & 0xFFFF) as i16 as i32, ((lp >> 16) & 0xFFFF) as i16 as i32)
}

// ============================================================
// Child Window Procedures
// ============================================================

unsafe extern "system" fn header_proc(hwnd: HWND, msg: UINT, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if APP.is_null() { return DefWindowProcW(hwnd, msg, wp, lp); }
    let app = &mut *APP;
    match msg {
        WM_ERASEBKGND => 1,
        WM_PAINT => { paint_header(app, hwnd); 0 }
        WM_NCHITTEST => {
            let (sx_, sy_) = mouse_xy(lp);
            let mut wrc = RECT::default();
            GetWindowRect(hwnd, &mut wrc);
            if find_hit(&app.hdr_hits, sx_ - wrc.left, sy_ - wrc.top).is_some() { HTCLIENT }
            else { DefWindowProcW(app.main_hwnd, msg, wp, lp) }
        }
        WM_MOUSEMOVE => {
            let (x, y) = mouse_xy(lp);
            track_leave(hwnd);
            let hit = find_hit(&app.hdr_hits, x, y).map(|h| h.id).unwrap_or(BtnId::None);
            if hit != app.hdr_hover { app.hdr_hover = hit; InvalidateRect(hwnd, ptr::null(), 0); }
            SetCursor(LoadCursorW(ptr::null_mut(), if hit != BtnId::None { IDC_HAND } else { IDC_ARROW }));
            0
        }
        WM_MOUSELEAVE => {
            if app.hdr_hover != BtnId::None { app.hdr_hover = BtnId::None; InvalidateRect(hwnd, ptr::null(), 0); }
            0
        }
        WM_LBUTTONDOWN => {
            let (x, y) = mouse_xy(lp);
            if let Some(h) = find_hit(&app.hdr_hits, x, y) {
                match h.id {
                    BtnId::HdrOpenFile => dispatch_cmd(app, CMD_OPEN_FILE),
                    BtnId::HdrOpenFolder => dispatch_cmd(app, CMD_OPEN_FOLDER),
                    BtnId::HdrOpenUrl => dispatch_cmd(app, CMD_OPEN_URL),
                    BtnId::HdrTheme => show_themes_menu(app, hwnd, &h.rc),
                    BtnId::HdrAbout => show_about(app),
                    BtnId::HdrHelp => show_shortcuts(app),
                    BtnId::HdrPlaylist => dispatch_cmd(app, CMD_PLAYLIST),
                    BtnId::HdrMenu => show_main_menu(app, hwnd, &h.rc),
                    BtnId::HdrMin => { ShowWindow(app.main_hwnd, SW_MINIMIZE); }
                    BtnId::HdrMax => { ShowWindow(app.main_hwnd, if IsZoomed(app.main_hwnd) != 0 { SW_RESTORE } else { SW_MAXIMIZE }); }
                    BtnId::HdrClose => PostQuitMessage(0),
                    _ => {}
                }
            } else {
                SendMessageW(app.main_hwnd, 0x00A1, HTCAPTION as WPARAM, 0);
            }
            SetFocus(app.main_hwnd);
            0
        }
        WM_LBUTTONDBLCLK => {
            let (x, y) = mouse_xy(lp);
            if find_hit(&app.hdr_hits, x, y).is_none() {
                ShowWindow(app.main_hwnd, if IsZoomed(app.main_hwnd) != 0 { SW_RESTORE } else { SW_MAXIMIZE });
            }
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

unsafe extern "system" fn ctrl_proc(hwnd: HWND, msg: UINT, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if APP.is_null() { return DefWindowProcW(hwnd, msg, wp, lp); }
    let app = &mut *APP;
    match msg {
        WM_ERASEBKGND => 1,
        WM_PAINT => { paint_ctrl(app, hwnd); 0 }
        WM_MOUSEMOVE => {
            let (x, y) = mouse_xy(lp);
            track_leave(hwnd);
            if app.dragging_seek && app.seek_rc.w() > 0 {
                let f = ((x - app.seek_rc.left) as f64 / app.seek_rc.w() as f64).clamp(0.0, 1.0);
                app.drag_pos = f * app.dur;
                InvalidateRect(hwnd, ptr::null(), 0);
                return 0;
            }
            if app.dragging_vol && app.vol_rc.w() > 0 {
                let f = ((x - app.vol_rc.left) as f64 / app.vol_rc.w() as f64).clamp(0.0, 1.0);
                set_volume(app, f * 150.0);
                return 0;
            }
            let hit = find_hit(&app.ctrl_hits, x, y).map(|h| h.id).unwrap_or(BtnId::None);
            if hit != app.ctrl_hover { app.ctrl_hover = hit; InvalidateRect(hwnd, ptr::null(), 0); }
            SetCursor(LoadCursorW(ptr::null_mut(), if hit != BtnId::None { IDC_HAND } else { IDC_ARROW }));
            0
        }
        WM_MOUSELEAVE => {
            if app.ctrl_hover != BtnId::None && !app.dragging_seek && !app.dragging_vol {
                app.ctrl_hover = BtnId::None;
                InvalidateRect(hwnd, ptr::null(), 0);
            }
            0
        }
        WM_LBUTTONDOWN => {
            let (x, y) = mouse_xy(lp);
            if let Some(h) = find_hit(&app.ctrl_hits, x, y) {
                match h.id {
                    BtnId::SeekBar if app.seek_rc.w() > 0 => {
                        app.dragging_seek = true;
                        let f = ((x - app.seek_rc.left) as f64 / app.seek_rc.w() as f64).clamp(0.0, 1.0);
                        app.drag_pos = f * app.dur;
                        SetCapture(hwnd);
                        InvalidateRect(hwnd, ptr::null(), 0);
                        return 0;
                    }
                    BtnId::VolSlider if app.vol_rc.w() > 0 => {
                        app.dragging_vol = true;
                        let f = ((x - app.vol_rc.left) as f64 / app.vol_rc.w() as f64).clamp(0.0, 1.0);
                        set_volume(app, f * 150.0);
                        SetCapture(hwnd);
                        return 0;
                    }
                    BtnId::TimeRight => { app.show_remaining = !app.show_remaining; InvalidateRect(hwnd, ptr::null(), 0); }
                    BtnId::Prev => dispatch_cmd(app, CMD_PREV),
                    BtnId::Rewind => dispatch_cmd(app, CMD_REWIND),
                    BtnId::Play => dispatch_cmd(app, CMD_PLAY_TOGGLE),
                    BtnId::Forward => dispatch_cmd(app, CMD_FORWARD),
                    BtnId::Next => dispatch_cmd(app, CMD_NEXT),
                    BtnId::Stop => dispatch_cmd(app, CMD_STOP),
                    BtnId::Repeat => dispatch_cmd(app, CMD_REPEAT),
                    BtnId::Shuffle => dispatch_cmd(app, CMD_SHUFFLE),
                    BtnId::Sub => dispatch_cmd(app, CMD_SUB_TOGGLE),
                    BtnId::Speed => show_speed_menu(app, hwnd, &h.rc),
                    BtnId::AbLoop => dispatch_cmd(app, CMD_AB),
                    BtnId::Screenshot => dispatch_cmd(app, CMD_SHOT),
                    BtnId::Mute => dispatch_cmd(app, CMD_MUTE),
                    BtnId::Fullscreen => dispatch_cmd(app, CMD_FS),
                    _ => {}
                }
            }
            SetFocus(app.main_hwnd);
            0
        }
        WM_LBUTTONUP => {
            if app.dragging_seek {
                app.dragging_seek = false;
                ReleaseCapture();
                if let Some(m) = &app.mpv { m.seek_abs(app.drag_pos); }
                app.pos = app.drag_pos;
                InvalidateRect(hwnd, ptr::null(), 0);
            }
            if app.dragging_vol { app.dragging_vol = false; ReleaseCapture(); app.cfg.save(); }
            SetFocus(app.main_hwnd);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

unsafe extern "system" fn pl_hdr_proc(hwnd: HWND, msg: UINT, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if APP.is_null() { return DefWindowProcW(hwnd, msg, wp, lp); }
    let app = &mut *APP;
    match msg {
        WM_ERASEBKGND => 1,
        WM_PAINT => { paint_pl_hdr(app, hwnd); 0 }
        WM_MOUSEMOVE => {
            let (x, y) = mouse_xy(lp);
            track_leave(hwnd);
            let hit = find_hit(&app.pl_hits, x, y).map(|h| h.id).unwrap_or(BtnId::None);
            if hit != app.pl_hover { app.pl_hover = hit; InvalidateRect(hwnd, ptr::null(), 0); }
            SetCursor(LoadCursorW(ptr::null_mut(), if hit != BtnId::None { IDC_HAND } else { IDC_ARROW }));
            0
        }
        WM_MOUSELEAVE => {
            if app.pl_hover != BtnId::None { app.pl_hover = BtnId::None; InvalidateRect(hwnd, ptr::null(), 0); }
            0
        }
        WM_LBUTTONDOWN => {
            let (x, y) = mouse_xy(lp);
            if let Some(h) = find_hit(&app.pl_hits, x, y) {
                match h.id {
                    BtnId::PlAdd => open_file_dialog(app),
                    BtnId::PlFolder => open_folder_dialog(app),
                    BtnId::PlClear => clear_playlist(app),
                    BtnId::PlClose => dispatch_cmd(app, CMD_PLAYLIST),
                    _ => {}
                }
            }
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

unsafe extern "system" fn pl_container_proc(hwnd: HWND, msg: UINT, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if APP.is_null() { return DefWindowProcW(hwnd, msg, wp, lp); }
    let app = &mut *APP;
    match msg {
        WM_CTLCOLORLISTBOX | WM_CTLCOLORSTATIC => {
            let th = theme(app);
            SetBkColor(wp as HDC, th.panel);
            SetTextColor(wp as HDC, th.text);
            app.panel_brush as LRESULT
        }
        WM_COMMAND => {
            if (wp & 0xFFFF) == ID_LIST_PLAYLIST && ((wp >> 16) & 0xFFFF) == LBN_DBLCLK {
                let sel = SendMessageW(app.list_hwnd, LB_GETCURSEL, 0, 0);
                if sel >= 0 { play_index(app, sel as usize); }
                SetFocus(app.main_hwnd);
            }
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

// ============================================================
// Main Window Procedure
// ============================================================

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: UINT, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_NCCALCSIZE => {
            if wp != 0 && IsZoomed(hwnd) != 0 {
                let params = &mut *(lp as *mut NCCALCSIZE_PARAMS);
                let mon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
                let mut mi = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as DWORD, rcMonitor: RECT::default(), rcWork: RECT::default(), dwFlags: 0 };
                if GetMonitorInfoW(mon, &mut mi) != 0 { params.rgrc[0] = mi.rcWork; }
            }
            0
        }
        WM_NCHITTEST => {
            if IsZoomed(hwnd) != 0 { return HTCLIENT; }
            let (sx_, sy_) = mouse_xy(lp);
            let mut rc = RECT::default();
            GetWindowRect(hwnd, &mut rc);
            let (l, r, t, b) = (sx_ < rc.left + RESIZE_BORDER, sx_ >= rc.right - RESIZE_BORDER, sy_ < rc.top + RESIZE_BORDER, sy_ >= rc.bottom - RESIZE_BORDER);
            match (l, r, t, b) {
                (true, _, true, _) => HTTOPLEFT,
                (_, true, true, _) => HTTOPRIGHT,
                (true, _, _, true) => HTBOTTOMLEFT,
                (_, true, _, true) => HTBOTTOMRIGHT,
                (true, _, _, _) => HTLEFT,
                (_, true, _, _) => HTRIGHT,
                (_, _, true, _) => HTTOP,
                (_, _, _, true) => HTBOTTOM,
                _ => HTCLIENT,
            }
        }
        WM_DPICHANGED => {
            if !APP.is_null() {
                let app = &mut *APP;
                let new_dpi = (wp & 0xFFFF) as i32;
                if new_dpi >= 72 {
                    app.dpi = new_dpi;
                    rebuild_fonts_and_brushes(app);
                    let nr = &*(lp as *const RECT);
                    SetWindowPos(hwnd, ptr::null_mut(), nr.left, nr.top, nr.w(), nr.h(), SWP_NOZORDER | SWP_NOACTIVATE);
                    layout(app);
                    repaint_ui(app);
                }
            }
            0
        }
        WM_GETMINMAXINFO => {
            let mmi = &mut *(lp as *mut MINMAXINFO);
            mmi.ptMinTrackSize = POINT { x: 640, y: 400 };
            0
        }
        WM_SIZE => { if !APP.is_null() { layout(&*APP); } 0 }
        WM_ERASEBKGND => 1,
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);
            if !APP.is_null() {
                let mut rc = RECT::default();
                GetClientRect(hwnd, &mut rc);
                fill_rect_color(hdc, &rc, theme(&*APP).bg);
            }
            EndPaint(hwnd, &ps);
            0
        }
        WM_DROPFILES => {
            if !APP.is_null() {
                let app = &mut *APP;
                let hdrop = wp as HDROP;
                let count = DragQueryFileW(hdrop, 0xFFFF_FFFF, ptr::null_mut(), 0);
                let first = app.playlist.len();
                let mut media_added = 0;
                for i in 0..count {
                    let mut buf = vec![0u16; 1024];
                    let len = DragQueryFileW(hdrop, i, buf.as_mut_ptr(), 1024);
                    if len > 0 {
                        let s = from_wide(&buf[..len as usize]);
                        let ext = Path::new(&s).extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
                        if matches!(ext.as_str(), "srt" | "ass" | "ssa" | "vtt" | "sub") {
                            if let Some(m) = &app.mpv {
                                m.cmd(&["sub-add", &s, "select"]);
                                app.sub_visible = true;
                                m.osd("Subtitle loaded");
                            }
                        } else {
                            add_file(app, s, false);
                            media_added += 1;
                        }
                    }
                }
                DragFinish(hdrop);
                if media_added > 0 { play_index(app, first); }
            }
            0
        }
        WM_LBUTTONDBLCLK => { if !APP.is_null() { toggle_fullscreen(&mut *APP); } 0 }
        WM_MOUSEWHEEL => {
            if !APP.is_null() {
                let app = &mut *APP;
                let delta = ((wp >> 16) as u16) as i16;
                set_volume(app, app.cfg.volume + if delta > 0 { 5.0 } else { -5.0 });
            }
            0
        }
        WM_KEYDOWN => {
            if !APP.is_null() {
                let app = &mut *APP;
                let ctrl = (GetKeyState(0x11) & (0x8000u16 as i16)) != 0;
                let shift = (GetKeyState(0x10) & (0x8000u16 as i16)) != 0;
                if ctrl && wp == b'O' as usize { dispatch_cmd(app, CMD_OPEN_FILE); return 0; }
                if ctrl && wp == b'U' as usize { dispatch_cmd(app, CMD_OPEN_URL); return 0; }
                match wp {
                    VK_SPACE => dispatch_cmd(app, CMD_PLAY_TOGGLE),
                    VK_LEFT => if let Some(m) = &app.mpv { m.seek_rel(if ctrl { -60.0 } else if shift { -1.0 } else { -5.0 }); },
                    VK_RIGHT => if let Some(m) = &app.mpv { m.seek_rel(if ctrl { 60.0 } else if shift { 1.0 } else { 5.0 }); },
                    VK_UP => set_volume(app, app.cfg.volume + 5.0),
                    VK_DOWN => set_volume(app, app.cfg.volume - 5.0),
                    VK_OEM_4 => step_speed(app, -0.25),
                    VK_OEM_6 => step_speed(app, 0.25),
                    VK_BACK => {
                        app.speed = 1.0;
                        if let Some(m) = &app.mpv { m.set_str("speed", "1.0"); m.osd("Speed: 1.0x"); }
                        InvalidateRect(app.ctrl_hwnd, ptr::null(), 0);
                    }
                    VK_OEM_PERIOD => if let Some(m) = &app.mpv { m.cmd(&["frame-step"]); },
                    VK_OEM_COMMA => if let Some(m) = &app.mpv { m.cmd(&["frame-back-step"]); },
                    VK_F11 => toggle_fullscreen(app),
                    VK_ESCAPE if app.fullscreen => toggle_fullscreen(app),
                    k if k == b'F' as usize => toggle_fullscreen(app),
                    k if k == b'M' as usize => dispatch_cmd(app, CMD_MUTE),
                    k if k == b'S' as usize => dispatch_cmd(app, CMD_SHOT),
                    k if k == b'V' as usize => dispatch_cmd(app, CMD_SUB_TOGGLE),
                    k if k == b'C' as usize => dispatch_cmd(app, CMD_SUB_CYCLE),
                    k if k == b'B' as usize => dispatch_cmd(app, CMD_AUDIO_CYCLE),
                    k if k == b'L' as usize => dispatch_cmd(app, CMD_AB),
                    k if k == b'R' as usize => dispatch_cmd(app, CMD_REPEAT),
                    k if k == b'Z' as usize => dispatch_cmd(app, CMD_SHUFFLE),
                    k if k == b'P' as usize => dispatch_cmd(app, CMD_PLAYLIST),
                    k if k == b'Q' as usize => PostQuitMessage(0),
                    _ => {}
                }
            }
            0
        }
        WM_TIMER => {
            if !APP.is_null() && wp == TIMER_UI {
                let app = &mut *APP;
                let mut eof = false;
                if let Some(m) = &app.mpv {
                    eof = m.get_str("eof-reached").as_deref() == Some("yes");
                    if let Some(p) = m.get_f64("time-pos") { app.pos = p; app.cfg.last_pos = p; }
                    if let Some(d) = m.get_f64("duration") { app.dur = d; }
                    if let Some(v) = m.get_f64("volume") { app.cfg.volume = v; }
                    if let Some(s) = m.get_f64("speed") { app.speed = s; }
                    app.paused = m.get_str("pause").as_deref() == Some("yes");
                    app.muted = m.get_str("mute").as_deref() == Some("yes");
                    app.sub_visible = m.get_str("sub-visibility").as_deref() == Some("yes");

                    let vw = m.get_f64("video-params/w").unwrap_or(0.0) as u32;
                    let vh = m.get_f64("video-params/h").unwrap_or(0.0) as u32;
                    let fps = m.get_f64("container-fps").unwrap_or(0.0);
                    let new_badge = if vw > 0 && vh > 0 {
                        if fps > 0.5 { format!("{vh}p • {fps:.0}fps") } else { format!("{vw}×{vh}") }
                    } else { String::new() };
                    if new_badge != app.media_badge {
                        app.media_badge = new_badge;
                        InvalidateRect(app.header_hwnd, ptr::null(), 0);
                    }
                }
                if !app.dragging_seek { InvalidateRect(app.ctrl_hwnd, ptr::null(), 0); }
                if eof && !app.playlist.is_empty() { advance_playlist(app, false); }

                let mut pt = POINT::default();
                GetCursorPos(&mut pt);
                if pt.x != app.last_cursor.x || pt.y != app.last_cursor.y {
                    app.last_cursor = pt;
                    app.idle_ticks = 0;
                    if app.fullscreen && app.fs_controls_hidden { app.fs_controls_hidden = false; layout(app); }
                } else if app.fullscreen && !app.fs_controls_hidden {
                    app.idle_ticks += 1;
                    if app.idle_ticks >= FS_HIDE_TICKS { app.fs_controls_hidden = true; layout(app); }
                }
            }
            0
        }
        WM_DESTROY => {
            KillTimer(hwnd, TIMER_UI);
            if !APP.is_null() { (*APP).cfg.save(); }
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

unsafe fn load_icon_from_ico(data: &[u8], desired_px: i32) -> HICON {
    if data.len() < 6 {
        return ptr::null_mut();
    }
    let count = u16::from_le_bytes([data[4], data[5]]) as usize;
    if count == 0 || data.len() < 6 + count * 16 {
        return ptr::null_mut();
    }
    let mut best: Option<(usize, usize, i32)> = None;
    for i in 0..count {
        let base = 6 + i * 16;
        let w = if data[base] == 0 { 256 } else { data[base] as i32 };
        let size = u32::from_le_bytes([data[base + 8], data[base + 9], data[base + 10], data[base + 11]]) as usize;
        let offset = u32::from_le_bytes([data[base + 12], data[base + 13], data[base + 14], data[base + 15]]) as usize;
        if offset + size > data.len() {
            continue;
        }
        let diff = (w - desired_px).abs();
        let better = match best {
            None => true,
            Some((_, _, best_diff)) => diff < best_diff,
        };
        if better {
            best = Some((offset, size, diff));
        }
    }
    if let Some((offset, size, _)) = best {
        CreateIconFromResourceEx(
            data[offset..].as_ptr(),
            size as DWORD,
            1,
            0x0003_0000,
            desired_px,
            desired_px,
            LR_DEFAULTCOLOR,
        )
    } else {
        ptr::null_mut()
    }
}

unsafe fn load_app_icon(hinst: HINSTANCE, desired_px: i32) -> HICON {
    let from_res = LoadImageW(hinst, 1 as *const u16, IMAGE_ICON, desired_px, desired_px, LR_DEFAULTCOLOR);
    if !from_res.is_null() {
        return from_res;
    }
    load_icon_from_ico(APP_ICO, desired_px)
}

unsafe fn apply_window_icons(hinst: HINSTANCE, hwnd: HWND) {
    let big = load_app_icon(hinst, 256);
    let small = load_app_icon(hinst, 32);
    if !big.is_null() {
        SendMessageW(hwnd, WM_SETICON, ICON_BIG, big as LPARAM);
    }
    if !small.is_null() {
        SendMessageW(hwnd, WM_SETICON, ICON_SMALL, small as LPARAM);
    }
}

unsafe fn reg_class(hinst: HINSTANCE, name: &str, proc: unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> LRESULT, bg: HBRUSH) -> Vec<u16> {
    let cls = to_wide(name);
    let icon = load_app_icon(hinst, 48);
    let wc = WNDCLASSW {
        style: CS_DBLCLKS, lpfnWndProc: Some(proc), cbClsExtra: 0, cbWndExtra: 0,
        hInstance: hinst, hIcon: icon, hCursor: LoadCursorW(ptr::null_mut(), IDC_ARROW),
        hbrBackground: bg, lpszMenuName: ptr::null(), lpszClassName: cls.as_ptr(),
    };
    RegisterClassW(&wc);
    cls
}

fn main() {
    unsafe {
        enable_dpi_awareness();
        let gp = GdiPlus::load();

        let hinst = GetModuleHandleW(ptr::null());
        let cfg = Config::load();
        let init_bg = CreateSolidBrush(THEMES[cfg.theme_idx].bg);
        let init_panel = CreateSolidBrush(THEMES[cfg.theme_idx].panel);

        let main_cls = reg_class(hinst, "LitePlayMainWin", wnd_proc, init_bg);
        let hdr_cls = reg_class(hinst, "LitePlayHeader", header_proc, init_panel);
        let ctrl_cls = reg_class(hinst, "LitePlayCtrl", ctrl_proc, init_panel);
        let pl_cls = reg_class(hinst, "LitePlayPlBox", pl_container_proc, init_panel);
        let pl_hdr_cls = reg_class(hinst, "LitePlayPlHdr", pl_hdr_proc, init_panel);
        reg_class(hinst, "LitePlayUrlDlg", url_dlg_proc, init_panel);
        reg_class(hinst, "LitePlayAboutDlg", about_proc, init_panel);
        reg_class(hinst, "LitePlayShortcutsDlg", shortcuts_proc, init_panel);

        let sw = GetSystemMetrics(0);
        let sh = GetSystemMetrics(1);
        let w = 1120.min(sw - 80).max(640);
        let h = 680.min(sh - 80).max(400);
        let x = ((sw - w) / 2).max(0);
        let y = ((sh - h) / 2).max(0);

        let hwnd = CreateWindowExW(
            0, main_cls.as_ptr(), to_wide(&format!("LitePlay v{VERSION}")).as_ptr(),
            WS_POPUP | WS_THICKFRAME | WS_MINIMIZEBOX | WS_MAXIMIZEBOX | WS_SYSMENU | WS_CLIPCHILDREN,
            x, y, w, h, ptr::null_mut(), ptr::null_mut(), hinst, ptr::null_mut(),
        );
        if hwnd.is_null() { return; }
        apply_window_icons(hinst, hwnd);
        DragAcceptFiles(hwnd, 1);

        let dpi = query_window_dpi(hwnd);
        let header_hwnd = CreateWindowExW(0, hdr_cls.as_ptr(), to_wide("").as_ptr(), WS_CHILD | WS_VISIBLE | WS_CLIPSIBLINGS, 0, 0, w, BASE_HEADER_H, hwnd, ptr::null_mut(), hinst, ptr::null_mut());
        let video_hwnd = CreateWindowExW(0, to_wide("STATIC").as_ptr(), to_wide("").as_ptr(), WS_CHILD | WS_VISIBLE | WS_CLIPSIBLINGS, 0, BASE_HEADER_H, w, h - BASE_HEADER_H - BASE_CTRL_H, hwnd, ptr::null_mut(), hinst, ptr::null_mut());
        let ctrl_hwnd = CreateWindowExW(0, ctrl_cls.as_ptr(), to_wide("").as_ptr(), WS_CHILD | WS_VISIBLE | WS_CLIPSIBLINGS, 0, h - BASE_CTRL_H, w, BASE_CTRL_H, hwnd, ptr::null_mut(), hinst, ptr::null_mut());
        let pl_hwnd = CreateWindowExW(0, pl_cls.as_ptr(), to_wide("").as_ptr(), WS_CHILD | WS_CLIPCHILDREN, w - BASE_PL_DEFAULT_W, BASE_HEADER_H, BASE_PL_DEFAULT_W, h - BASE_HEADER_H - BASE_CTRL_H, hwnd, ptr::null_mut(), hinst, ptr::null_mut());
        let pl_hdr_hwnd = CreateWindowExW(0, pl_hdr_cls.as_ptr(), to_wide("").as_ptr(), WS_CHILD | WS_VISIBLE, 0, 0, BASE_PL_DEFAULT_W, BASE_PL_HEADER_H, pl_hwnd, ptr::null_mut(), hinst, ptr::null_mut());
        let list_hwnd = CreateWindowExW(0, to_wide("LISTBOX").as_ptr(), to_wide("").as_ptr(), WS_CHILD | WS_VISIBLE | WS_VSCROLL | LBS_NOTIFY | LBS_NOINTEGRALHEIGHT, 0, BASE_PL_HEADER_H, BASE_PL_DEFAULT_W, h - BASE_HEADER_H - BASE_CTRL_H - BASE_PL_HEADER_H, pl_hwnd, ID_LIST_PLAYLIST as HMENU, hinst, ptr::null_mut());

        let mpv = Mpv::load_and_create(video_hwnd, cfg.volume);
        if mpv.is_none() {
            let msg = to_wide("LitePlay Windows needs libmpv-2.dll in the same folder as liteplay.exe (or in PATH).\r\n\r\nDownload the with-codecs installer/exe from:\r\nhttps://github.com/Ahmad-Ali-AK/LitePlay/releases");
            MessageBoxW(hwnd, msg.as_ptr(), to_wide("libmpv-2.dll not found").as_ptr(), MB_OK | MB_ICONINFORMATION);
        }

        let mut app = Box::new(App {
            hinst, dpi, gp, main_hwnd: hwnd, header_hwnd, video_hwnd, ctrl_hwnd,
            pl_hwnd, pl_hdr_hwnd, list_hwnd, url_dlg_hwnd: ptr::null_mut(), url_edit_hwnd: ptr::null_mut(),
            about_hwnd: ptr::null_mut(), shortcuts_hwnd: ptr::null_mut(),
            font_ui: ptr::null_mut(), font_title: ptr::null_mut(), font_big: ptr::null_mut(),
            font_small: ptr::null_mut(), font_mono: ptr::null_mut(), font_badge: ptr::null_mut(),
            bg_brush: init_bg, panel_brush: init_panel,
            hdr_hits: Vec::new(), ctrl_hits: Vec::new(), pl_hits: Vec::new(),
            about_hits: Vec::new(), sc_hits: Vec::new(),
            seek_rc: RECT::default(), vol_rc: RECT::default(),
            hdr_hover: BtnId::None, ctrl_hover: BtnId::None, pl_hover: BtnId::None,
            about_hover: BtnId::None, sc_hover: BtnId::None,
            dragging_seek: false, dragging_vol: false, drag_pos: 0.0,
            cfg, playlist: Vec::new(), current: 0, current_title: String::new(), media_badge: String::new(),
            pos: 0.0, dur: 0.0, paused: true, muted: false, speed: 1.0, sub_visible: true, ab_state: 0,
            show_remaining: false, aspect_idx: 0, rotate_idx: 0, rng_state: 0x9e37_79b9_7f4a_7c15,
            playlist_visible: false, fullscreen: false, fs_controls_hidden: false,
            last_cursor: POINT::default(), idle_ticks: 0, mpv,
        });
        rebuild_fonts_and_brushes(&mut app);
        APP = Box::into_raw(app);

        SetWindowPos(hwnd, ptr::null_mut(), x, y, w, h, SWP_NOZORDER | SWP_FRAMECHANGED | SWP_NOACTIVATE);
        layout(&*APP);
        SetTimer(hwnd, TIMER_UI, TIMER_INTERVAL_MS, ptr::null_mut());
        ShowWindow(hwnd, SW_SHOW);
        UpdateWindow(hwnd);

        let args: Vec<String> = std::env::args().skip(1).collect();
        if !args.is_empty() {
            for a in args { add_file(&mut *APP, a, false); }
            play_index(&mut *APP, 0);
        } else if (*APP).cfg.auto_resume && !(&(*APP).cfg.last_file).is_empty() && Path::new(&(*APP).cfg.last_file).exists() {
            let last = (*APP).cfg.last_file.clone();
            let pos = (*APP).cfg.last_pos;
            add_file(&mut *APP, last, true);
            if pos > 2.0 {
                if let Some(m) = &(*APP).mpv { m.seek_abs(pos); }
            }
        }

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        drop(Box::from_raw(APP));
        APP = ptr::null_mut();
    }
}
