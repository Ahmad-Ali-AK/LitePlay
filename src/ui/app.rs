use std::cell::RefCell;
use std::ffi::{c_char, c_double, c_int, c_uint, c_void, CStr};
use std::path::PathBuf;
use std::ptr;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::ffi::gl;
use crate::ffi::glib::*;
use crate::ffi::gtk::*;
use crate::ffi::mpv::*;
use crate::player::*;
use crate::playlist::*;
use crate::state_store::StateStore;
use crate::ui::style::{build_theme_css, find_font, find_theme, APP_CSS, FONTS, THEMES};

static ALIVE: AtomicBool = AtomicBool::new(false);
static WAKEUP_PENDING: AtomicBool = AtomicBool::new(false);
static RENDER_PENDING: AtomicBool = AtomicBool::new(false);
static LAST_MOTION_MS: AtomicU64 = AtomicU64::new(0);
static LAST_MOTION_X: AtomicU64 = AtomicU64::new(0);
static LAST_MOTION_Y: AtomicU64 = AtomicU64::new(0);
static LAST_HISTORY_SAVE_MS: AtomicU64 = AtomicU64::new(0);

thread_local! {
    static APP_STATE: RefCell<Option<Rc<AppState>>> = const { RefCell::new(None) };
    static INITIAL_ARGS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn with_app<F: FnOnce(&Rc<AppState>)>(f: F) {
    APP_STATE.with(|slot| {
        if let Some(app) = slot.borrow().as_ref() {
            f(app);
        }
    });
}

pub fn run(args: Vec<String>) -> i32 {
    INITIAL_ARGS.with(|slot| *slot.borrow_mut() = args);

    unsafe {
        let app_id = cstr("com.liteplay.player");
        let app = gtk_application_new(app_id.as_ptr(), G_APPLICATION_NON_UNIQUE);
        if app.is_null() {
            eprintln!("Failed to initialize GTK4 application");
            return 1;
        }
        connect_signal(
            app,
            "activate",
            std::mem::transmute(on_activate as unsafe extern "C" fn(*mut GtkApplication, *mut c_void)),
            ptr::null_mut(),
        );
        connect_signal(
            app,
            "shutdown",
            std::mem::transmute(on_shutdown as unsafe extern "C" fn(*mut GtkApplication, *mut c_void)),
            ptr::null_mut(),
        );
        let status = g_application_run(app as *mut GApplication, 0, ptr::null_mut());
        g_object_unref(app as *mut c_void);
        status
    }
}

struct AppState {
    gtk_app: *mut GtkApplication,
    window: *mut GtkWindow,
    header: *mut GtkWidget,
    header_title_label: *mut GtkLabel,
    header_badge_label: *mut GtkLabel,
    root_box: *mut GtkBox,
    video_overlay: *mut GtkOverlay,
    gl_area: *mut GtkGLArea,
    welcome_box: *mut GtkWidget,
    recent_box: *mut GtkBox,
    toast_pill: *mut GtkWidget,
    toast_label: *mut GtkLabel,
    resume_banner: *mut GtkWidget,
    resume_label: *mut GtkLabel,
    control_bar: *mut GtkWidget,
    playlist_panel: *mut GtkWidget,
    playlist_list: *mut GtkListBox,
    playlist_count_label: *mut GtkLabel,
    playlist_search: *mut GtkEditable,

    play_btn: *mut GtkButton,
    mute_btn: *mut GtkButton,
    vol_label: *mut GtkLabel,
    repeat_btn: *mut GtkButton,
    shuffle_btn: *mut GtkToggleButton,
    playlist_btn: *mut GtkToggleButton,
    fullscreen_btn: *mut GtkButton,
    speed_btn: *mut GtkButton,
    ab_btn: *mut GtkButton,

    seek_scale: *mut GtkRange,
    vol_scale: *mut GtkRange,
    time_elapsed_label: *mut GtkLabel,
    time_total_btn: *mut GtkButton,

    context_popover: *mut GtkPopover,
    more_popover: *mut GtkPopover,
    themes_popover: *mut GtkPopover,
    tracks_popover: *mut GtkPopover,
    speed_popover: *mut GtkPopover,
    theme_provider: *mut GtkCssProvider,

    player: RefCell<MpvPlayer>,
    playlist: RefCell<Playlist>,
    store: RefCell<StateStore>,
    visible_indices: RefCell<Vec<usize>>,

    updating_seek: RefCell<bool>,
    updating_vol: RefCell<bool>,
    updating_toggles: RefCell<bool>,
    show_remaining: RefCell<bool>,
    is_fullscreen: RefCell<bool>,
    zen_mode: RefCell<bool>,
    controls_hidden: RefCell<bool>,
    hwdec_enabled: RefCell<bool>,
    inhibit_cookie: RefCell<c_uint>,
    duration: RefCell<f64>,
    position: RefCell<f64>,
    has_media: RefCell<bool>,
    stopped_by_user: RefCell<bool>,
    current_target: RefCell<String>,
    last_media_title: RefCell<String>,
    pending_resume_pos: RefCell<Option<f64>>,
    pending_seek_pos: RefCell<Option<f64>>,
    seek_debounce_id: RefCell<c_uint>,
    seek_last_commit_ms: RefCell<u64>,
    hide_timer_id: RefCell<c_uint>,
    toast_timer_id: RefCell<c_uint>,
    resume_timer_id: RefCell<c_uint>,
}

unsafe extern "C" fn on_activate(gtk_app: *mut GtkApplication, _data: *mut c_void) {
    let store = StateStore::load();
    let cfg = store.config.clone();

    let player = match MpvPlayer::new() {
        Ok(p) => p,
        Err(e) => {
            eprintln!("LitePlay error: {e}");
            g_application_quit(gtk_app as *mut GApplication);
            return;
        }
    };
    player.set_volume(cfg.volume);
    player.set_flag("mute", cfg.muted);
    player.set_str("hwdec", if cfg.hwdec { "auto-safe" } else { "no" });

    let theme_provider = install_css_and_icons(&cfg.theme, &cfg.font);

    let window = gtk_application_window_new(gtk_app) as *mut GtkWindow;
    gtk_window_set_title(window, cstr("LitePlay").as_ptr());
    gtk_window_set_default_size(window, cfg.win_width, cfg.win_height);
    let icon_name = cstr("liteplay");
    gtk_window_set_default_icon_name(icon_name.as_ptr());
    gtk_window_set_icon_name(window, icon_name.as_ptr());

    // Header bar with compact title + live resolution/FPS/HW badge
    let header = gtk_header_bar_new();
    let hb = header as *mut GtkHeaderBar;

    let open_btn = icon_btn("document-open-symbolic", "Open File(s) (Ctrl+O)");
    let folder_btn = icon_btn("folder-open-symbolic", "Open Folder (Ctrl+Shift+O)");
    let stream_btn = icon_btn("network-wireless-symbolic", "Open Network Stream (Ctrl+N)");
    gtk_header_bar_pack_start(hb, open_btn);
    gtk_header_bar_pack_start(hb, folder_btn);
    gtk_header_bar_pack_start(hb, stream_btn);

    let title_box = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 8);
    gtk_widget_set_hexpand(title_box, GTRUE);
    gtk_widget_set_halign(title_box, GTK_ALIGN_FILL);
    gtk_widget_set_valign(title_box, GTK_ALIGN_CENTER);
    let header_title_label = gtk_label_new(cstr("LitePlay").as_ptr());
    gtk_widget_add_css_class(header_title_label, cstr("header-title").as_ptr());
    gtk_widget_set_hexpand(header_title_label, GTRUE);
    gtk_label_set_ellipsize(header_title_label as *mut GtkLabel, PANGO_ELLIPSIZE_MIDDLE);
    gtk_label_set_xalign(header_title_label as *mut GtkLabel, 0.5);
    let header_badge_label = gtk_label_new(cstr("").as_ptr());
    gtk_widget_add_css_class(header_badge_label, cstr("media-badge").as_ptr());
    gtk_widget_set_visible(header_badge_label, GFALSE);
    gtk_box_append(title_box as *mut GtkBox, header_title_label);
    gtk_box_append(title_box as *mut GtkBox, header_badge_label);
    gtk_header_bar_set_title_widget(hb, title_box);

    let menu_btn = gtk_menu_button_new();
    gtk_menu_button_set_icon_name(menu_btn as *mut GtkMenuButton, cstr("open-menu-symbolic").as_ptr());
    gtk_widget_set_tooltip_text(menu_btn, cstr("Menu, Recent, Tracks & Info").as_ptr());
    let more_popover = gtk_popover_new();
    gtk_popover_set_has_arrow(more_popover as *mut GtkPopover, GTRUE);
    gtk_menu_button_set_popover(menu_btn as *mut GtkMenuButton, more_popover);
    gtk_header_bar_pack_end(hb, menu_btn);

    let playlist_btn = gtk_toggle_button_new();
    gtk_button_set_icon_name(
        playlist_btn as *mut GtkButton,
        cstr("view-list-symbolic").as_ptr(),
    );
    gtk_widget_set_tooltip_text(playlist_btn, cstr("Toggle Playlist (P / Ctrl+L)").as_ptr());
    gtk_toggle_button_set_active(
        playlist_btn as *mut GtkToggleButton,
        if cfg.playlist_open { GTRUE } else { GFALSE },
    );
    gtk_header_bar_pack_end(hb, playlist_btn);

    let info_btn = icon_btn("dialog-information-symbolic", "Media Info (I)");
    gtk_header_bar_pack_end(hb, info_btn);

    let about_btn = gtk_button_new_with_label(cstr("About").as_ptr());
    gtk_widget_set_tooltip_text(
        about_btn,
        cstr("About LitePlay, Shortcuts & GitHub").as_ptr(),
    );
    gtk_header_bar_pack_end(hb, about_btn);

    let themes_btn = gtk_menu_button_new();
    gtk_menu_button_set_icon_name(
        themes_btn as *mut GtkMenuButton,
        cstr("preferences-desktop-theme-symbolic").as_ptr(),
    );
    gtk_widget_set_tooltip_text(
        themes_btn,
        cstr("Themes (9 built-in themes)").as_ptr(),
    );
    let themes_popover = gtk_popover_new();
    gtk_popover_set_has_arrow(themes_popover as *mut GtkPopover, GTRUE);
    gtk_menu_button_set_popover(themes_btn as *mut GtkMenuButton, themes_popover);
    gtk_header_bar_pack_end(hb, themes_btn);

    gtk_window_set_titlebar(window, header);

    // Root layout
    let root_box = gtk_box_new(GTK_ORIENTATION_VERTICAL, 0);
    gtk_widget_set_hexpand(root_box, GTRUE);
    gtk_widget_set_vexpand(root_box, GTRUE);

    let paned = gtk_paned_new(GTK_ORIENTATION_HORIZONTAL);
    gtk_widget_set_hexpand(paned, GTRUE);
    gtk_widget_set_vexpand(paned, GTRUE);
    gtk_paned_set_resize_end_child(paned as *mut GtkPaned, GFALSE);
    gtk_paned_set_shrink_end_child(paned as *mut GtkPaned, GTRUE);

    // Video overlay
    let video_overlay = gtk_overlay_new();
    gtk_widget_set_hexpand(video_overlay, GTRUE);
    gtk_widget_set_vexpand(video_overlay, GTRUE);
    gtk_widget_add_css_class(video_overlay, cstr("video-stage").as_ptr());

    let gl_area = gtk_gl_area_new();
    gtk_widget_set_hexpand(gl_area, GTRUE);
    gtk_widget_set_vexpand(gl_area, GTRUE);
    gtk_widget_set_focusable(gl_area, GTRUE);
    gtk_gl_area_set_auto_render(gl_area as *mut GtkGLArea, GFALSE);
    gtk_gl_area_set_has_depth_buffer(gl_area as *mut GtkGLArea, GFALSE);
    gtk_gl_area_set_has_stencil_buffer(gl_area as *mut GtkGLArea, GFALSE);
    gtk_overlay_set_child(video_overlay as *mut GtkOverlay, gl_area);

    // Welcome overlay when idle (includes recent files)
    let (welcome_box, recent_box) = build_welcome_overlay();
    gtk_overlay_add_overlay(video_overlay as *mut GtkOverlay, welcome_box);

    // Top-center floating toast pill (errors, screenshots, speed, loop, etc.)
    let (toast_pill, toast_label) = build_toast_overlay();
    gtk_overlay_add_overlay(video_overlay as *mut GtkOverlay, toast_pill);

    // Non-blocking Resume Playback banner
    let (resume_banner, resume_label) = build_resume_banner();
    gtk_overlay_add_overlay(video_overlay as *mut GtkOverlay, resume_banner);

    // Right-click context popover attached to video_overlay
    let context_popover = gtk_popover_new();
    gtk_popover_set_has_arrow(context_popover as *mut GtkPopover, GFALSE);
    gtk_popover_set_autohide(context_popover as *mut GtkPopover, GTRUE);
    gtk_widget_set_parent(context_popover, video_overlay);

    gtk_paned_set_start_child(paned as *mut GtkPaned, video_overlay);

    // Playlist sidebar
    let (
        playlist_panel,
        playlist_list,
        playlist_count_label,
        playlist_search,
        pl_add,
        pl_rem,
        pl_up,
        pl_dn,
        pl_sort,
        pl_rev,
        pl_clr,
        pl_save,
    ) = build_playlist_sidebar();
    gtk_widget_set_visible(
        playlist_panel,
        if cfg.playlist_open { GTRUE } else { GFALSE },
    );
    gtk_paned_set_end_child(paned as *mut GtkPaned, playlist_panel);
    gtk_paned_set_position(paned as *mut GtkPaned, (cfg.win_width - 240).max(480));

    gtk_box_append(root_box as *mut GtkBox, paned);

    // Bottom control bar
    let (
        control_bar,
        seek_scale,
        time_elapsed_label,
        time_total_btn,
        play_btn,
        prev_btn,
        back10_btn,
        fwd10_btn,
        stop_btn,
        next_btn,
        repeat_btn,
        shuffle_btn,
        _tracks_btn,
        tracks_popover,
        speed_btn,
        speed_popover,
        ab_btn,
        shot_btn,
        fullscreen_btn,
        mute_btn,
        vol_scale,
        vol_label,
    ) = build_control_bar(&cfg);

    gtk_box_append(root_box as *mut GtkBox, control_bar);
    gtk_window_set_child(window, root_box);

    let mut playlist = Playlist::new();
    playlist.repeat = cfg.repeat;
    playlist.shuffle = cfg.shuffle;

    let state = Rc::new(AppState {
        gtk_app,
        window,
        header,
        header_title_label: header_title_label as *mut GtkLabel,
        header_badge_label: header_badge_label as *mut GtkLabel,
        root_box: root_box as *mut GtkBox,
        video_overlay: video_overlay as *mut GtkOverlay,
        gl_area: gl_area as *mut GtkGLArea,
        welcome_box,
        recent_box: recent_box as *mut GtkBox,
        toast_pill,
        toast_label: toast_label as *mut GtkLabel,
        resume_banner,
        resume_label: resume_label as *mut GtkLabel,
        control_bar,
        playlist_panel,
        playlist_list: playlist_list as *mut GtkListBox,
        playlist_count_label: playlist_count_label as *mut GtkLabel,
        playlist_search: playlist_search as *mut GtkEditable,
        play_btn: play_btn as *mut GtkButton,
        mute_btn: mute_btn as *mut GtkButton,
        vol_label: vol_label as *mut GtkLabel,
        repeat_btn: repeat_btn as *mut GtkButton,
        shuffle_btn: shuffle_btn as *mut GtkToggleButton,
        playlist_btn: playlist_btn as *mut GtkToggleButton,
        fullscreen_btn: fullscreen_btn as *mut GtkButton,
        speed_btn: speed_btn as *mut GtkButton,
        ab_btn: ab_btn as *mut GtkButton,
        seek_scale: seek_scale as *mut GtkRange,
        vol_scale: vol_scale as *mut GtkRange,
        time_elapsed_label: time_elapsed_label as *mut GtkLabel,
        time_total_btn: time_total_btn as *mut GtkButton,
        context_popover: context_popover as *mut GtkPopover,
        more_popover: more_popover as *mut GtkPopover,
        themes_popover: themes_popover as *mut GtkPopover,
        tracks_popover: tracks_popover as *mut GtkPopover,
        speed_popover: speed_popover as *mut GtkPopover,
        theme_provider,
        player: RefCell::new(player),
        playlist: RefCell::new(playlist),
        store: RefCell::new(store),
        visible_indices: RefCell::new(Vec::new()),
        updating_seek: RefCell::new(false),
        updating_vol: RefCell::new(false),
        updating_toggles: RefCell::new(false),
        show_remaining: RefCell::new(cfg.show_remaining),
        is_fullscreen: RefCell::new(false),
        zen_mode: RefCell::new(false),
        controls_hidden: RefCell::new(false),
        hwdec_enabled: RefCell::new(cfg.hwdec),
        inhibit_cookie: RefCell::new(0),
        duration: RefCell::new(0.0),
        position: RefCell::new(0.0),
        has_media: RefCell::new(false),
        stopped_by_user: RefCell::new(false),
        current_target: RefCell::new(String::new()),
        last_media_title: RefCell::new(String::new()),
        pending_resume_pos: RefCell::new(None),
        pending_seek_pos: RefCell::new(None),
        seek_debounce_id: RefCell::new(0),
        seek_last_commit_ms: RefCell::new(0),
        hide_timer_id: RefCell::new(0),
        toast_timer_id: RefCell::new(0),
        resume_timer_id: RefCell::new(0),
    });

    APP_STATE.with(|slot| *slot.borrow_mut() = Some(state.clone()));
    ALIVE.store(true, Ordering::SeqCst);

    update_mute_icon(&state, cfg.volume, cfg.muted);
    update_vol_label(&state, cfg.volume, cfg.muted);
    refresh_recent_chips(&state);

    // Connect libmpv wakeup callback
    state
        .player
        .borrow()
        .set_wakeup_callback(Some(mpv_wakeup_cb), ptr::null_mut());

    // Wire GLArea signals
    connect_signal(
        gl_area,
        "realize",
        std::mem::transmute(on_gl_realize as unsafe extern "C" fn(*mut GtkGLArea, *mut c_void)),
        ptr::null_mut(),
    );
    connect_signal(
        gl_area,
        "render",
        std::mem::transmute(
            on_gl_render
                as unsafe extern "C" fn(*mut GtkGLArea, *mut GdkGLContext, *mut c_void) -> GBoolean,
        ),
        ptr::null_mut(),
    );
    connect_signal(
        gl_area,
        "unrealize",
        std::mem::transmute(on_gl_unrealize as unsafe extern "C" fn(*mut GtkGLArea, *mut c_void)),
        ptr::null_mut(),
    );

    // Header buttons & dynamic popovers
    connect_clicked(open_btn, on_open_files_clicked);
    connect_clicked(folder_btn, on_open_folder_clicked);
    connect_clicked(stream_btn, on_open_stream_clicked);
    connect_clicked(info_btn, on_info_clicked);
    connect_clicked(about_btn, on_about_clicked);
    connect_signal(
        playlist_btn,
        "toggled",
        std::mem::transmute(on_playlist_toggled as unsafe extern "C" fn(*mut GtkToggleButton, *mut c_void)),
        ptr::null_mut(),
    );
    connect_signal(
        more_popover,
        "show",
        std::mem::transmute(on_more_popover_show as unsafe extern "C" fn(*mut GtkWidget, *mut c_void)),
        ptr::null_mut(),
    );
    connect_signal(
        themes_popover,
        "show",
        std::mem::transmute(on_themes_popover_show as unsafe extern "C" fn(*mut GtkWidget, *mut c_void)),
        ptr::null_mut(),
    );
    connect_signal(
        tracks_popover,
        "show",
        std::mem::transmute(on_tracks_popover_show as unsafe extern "C" fn(*mut GtkWidget, *mut c_void)),
        ptr::null_mut(),
    );
    connect_signal(
        speed_popover,
        "show",
        std::mem::transmute(on_speed_popover_show as unsafe extern "C" fn(*mut GtkWidget, *mut c_void)),
        ptr::null_mut(),
    );

    // Control bar buttons
    connect_clicked(play_btn, on_play_pause_clicked);
    connect_clicked(prev_btn, on_prev_clicked);
    connect_clicked(back10_btn, on_back10_clicked);
    connect_clicked(fwd10_btn, on_fwd10_clicked);
    connect_clicked(stop_btn, on_stop_clicked);
    connect_clicked(next_btn, on_next_clicked);
    connect_clicked(repeat_btn, on_repeat_clicked);
    connect_signal(
        shuffle_btn,
        "toggled",
        std::mem::transmute(on_shuffle_toggled as unsafe extern "C" fn(*mut GtkToggleButton, *mut c_void)),
        ptr::null_mut(),
    );
    connect_clicked(speed_btn, on_speed_btn_clicked);
    connect_clicked(ab_btn, on_ab_clicked);
    connect_clicked(shot_btn, on_screenshot_clicked);
    connect_clicked(fullscreen_btn, on_fullscreen_clicked);
    connect_clicked(mute_btn, on_mute_clicked);
    connect_clicked(time_total_btn, on_time_total_clicked);

    // Jitter-free seek scrubbing via `change-value` (user interaction only!)
    connect_signal(
        seek_scale,
        "change-value",
        std::mem::transmute(
            on_seek_user_change
                as unsafe extern "C" fn(*mut GtkRange, c_int, c_double, *mut c_void) -> GBoolean,
        ),
        ptr::null_mut(),
    );
    let seek_scroll = gtk_event_controller_scroll_new(GTK_EVENT_CONTROLLER_SCROLL_BOTH_AXES);
    connect_signal(
        seek_scroll,
        "scroll",
        std::mem::transmute(
            on_seek_scroll
                as unsafe extern "C" fn(*mut GtkEventController, c_double, c_double, *mut c_void) -> GBoolean,
        ),
        ptr::null_mut(),
    );
    gtk_widget_add_controller(seek_scale, seek_scroll);

    connect_signal(
        vol_scale,
        "value-changed",
        std::mem::transmute(on_vol_changed as unsafe extern "C" fn(*mut GtkRange, *mut c_void)),
        ptr::null_mut(),
    );
    let vol_scroll = gtk_event_controller_scroll_new(GTK_EVENT_CONTROLLER_SCROLL_VERTICAL);
    connect_signal(
        vol_scroll,
        "scroll",
        std::mem::transmute(
            on_vol_scroll
                as unsafe extern "C" fn(*mut GtkEventController, c_double, c_double, *mut c_void) -> GBoolean,
        ),
        ptr::null_mut(),
    );
    gtk_widget_add_controller(vol_scale, vol_scroll);

    // Playlist buttons + live search
    connect_clicked(pl_add, on_open_files_clicked);
    connect_clicked(pl_rem, on_pl_remove_clicked);
    connect_clicked(pl_up, on_pl_up_clicked);
    connect_clicked(pl_dn, on_pl_down_clicked);
    connect_clicked(pl_sort, on_pl_sort_clicked);
    connect_clicked(pl_rev, on_pl_reverse_clicked);
    connect_clicked(pl_clr, on_pl_clear_clicked);
    connect_clicked(pl_save, on_save_playlist_clicked);
    connect_signal(
        playlist_list,
        "row-activated",
        std::mem::transmute(
            on_playlist_row_activated
                as unsafe extern "C" fn(*mut GtkListBox, *mut GtkListBoxRow, *mut c_void),
        ),
        ptr::null_mut(),
    );
    connect_signal(
        playlist_search,
        "search-changed",
        std::mem::transmute(on_playlist_search_changed as unsafe extern "C" fn(*mut GtkWidget, *mut c_void)),
        ptr::null_mut(),
    );

    // Keyboard controller on window (skip when typing inside playlist search)
    let key_ctrl = gtk_event_controller_key_new();
    gtk_event_controller_set_propagation_phase(key_ctrl, GTK_PHASE_CAPTURE);
    connect_signal(
        key_ctrl,
        "key-pressed",
        std::mem::transmute(
            on_key_pressed
                as unsafe extern "C" fn(*mut GtkEventController, u32, u32, u32, *mut c_void) -> GBoolean,
        ),
        ptr::null_mut(),
    );
    gtk_widget_add_controller(window as *mut GtkWidget, key_ctrl);

    // Video mouse clicks: left double-click fullscreen, middle-click play/pause, right-click menu
    let left_click = gtk_gesture_click_new();
    gtk_gesture_single_set_button(left_click as *mut GtkGestureSingle, 1);
    connect_signal(
        left_click,
        "pressed",
        std::mem::transmute(
            on_video_left_click
                as unsafe extern "C" fn(*mut GtkEventController, c_int, c_double, c_double, *mut c_void),
        ),
        ptr::null_mut(),
    );
    gtk_widget_add_controller(gl_area, left_click);

    let mid_click = gtk_gesture_click_new();
    gtk_gesture_single_set_button(mid_click as *mut GtkGestureSingle, 2);
    connect_signal(
        mid_click,
        "pressed",
        std::mem::transmute(
            on_video_middle_click
                as unsafe extern "C" fn(*mut GtkEventController, c_int, c_double, c_double, *mut c_void),
        ),
        ptr::null_mut(),
    );
    gtk_widget_add_controller(gl_area, mid_click);

    let right_click = gtk_gesture_click_new();
    gtk_gesture_single_set_button(right_click as *mut GtkGestureSingle, 3);
    connect_signal(
        right_click,
        "pressed",
        std::mem::transmute(
            on_video_right_click
                as unsafe extern "C" fn(*mut GtkEventController, c_int, c_double, c_double, *mut c_void),
        ),
        ptr::null_mut(),
    );
    gtk_widget_add_controller(gl_area, right_click);

    let scroll_ctrl = gtk_event_controller_scroll_new(GTK_EVENT_CONTROLLER_SCROLL_BOTH_AXES);
    connect_signal(
        scroll_ctrl,
        "scroll",
        std::mem::transmute(
            on_video_scroll
                as unsafe extern "C" fn(*mut GtkEventController, c_double, c_double, *mut c_void) -> GBoolean,
        ),
        ptr::null_mut(),
    );
    gtk_widget_add_controller(gl_area, scroll_ctrl);

    let motion_ctrl = gtk_event_controller_motion_new();
    connect_signal(
        motion_ctrl,
        "motion",
        std::mem::transmute(
            on_video_motion
                as unsafe extern "C" fn(*mut GtkEventController, c_double, c_double, *mut c_void),
        ),
        ptr::null_mut(),
    );
    gtk_widget_add_controller(window as *mut GtkWidget, motion_ctrl);

    // Drag & Drop files onto window
    let drop_target = gtk_drop_target_new(gdk_file_list_get_type(), GDK_ACTION_COPY);
    connect_signal(
        drop_target,
        "drop",
        std::mem::transmute(
            on_drop
                as unsafe extern "C" fn(*mut GtkDropTarget, *const GValue, c_double, c_double, *mut c_void) -> GBoolean,
        ),
        ptr::null_mut(),
    );
    gtk_widget_add_controller(window as *mut GtkWidget, drop_target as *mut GtkEventController);

    connect_signal(
        window,
        "close-request",
        std::mem::transmute(on_close_request as unsafe extern "C" fn(*mut GtkWindow, *mut c_void) -> GBoolean),
        ptr::null_mut(),
    );

    let timer_id = g_timeout_add_full(
        G_PRIORITY_DEFAULT,
        600,
        Some(on_autohide_tick),
        ptr::null_mut(),
        None,
    );
    *state.hide_timer_id.borrow_mut() = timer_id;

    gtk_window_present(window);
    gtk_widget_grab_focus(gl_area);

    let init_args = INITIAL_ARGS.with(|slot| slot.borrow_mut().drain(..).collect::<Vec<_>>());
    if !init_args.is_empty() {
        open_targets(&state, init_args, true);
    } else if cfg.auto_resume {
        let last = state.store.borrow().recent_items(1).into_iter().next();
        if let Some(entry) = last {
            open_targets(&state, vec![entry.target], true);
        }
    }
}

unsafe extern "C" fn on_shutdown(_app: *mut GtkApplication, _data: *mut c_void) {
    cleanup_state();
}

unsafe extern "C" fn on_close_request(_win: *mut GtkWindow, _data: *mut c_void) -> GBoolean {
    cleanup_state();
    GFALSE
}

unsafe fn cleanup_state() {
    ALIVE.store(false, Ordering::SeqCst);
    APP_STATE.with(|slot| {
        if let Some(app) = slot.borrow_mut().take() {
            // Persist preferences + current playback position atomically
            save_current_progress(&app);
            {
                let mut st = app.store.borrow_mut();
                let mut w: c_int = 0;
                let mut h: c_int = 0;
                gtk_window_get_default_size(app.window, &mut w, &mut h);
                if w >= 560 && h >= 360 {
                    st.config.win_width = w;
                    st.config.win_height = h;
                }
                st.config.volume = app.player.borrow().get_double("volume").unwrap_or(st.config.volume);
                st.config.muted = app.player.borrow().get_flag("mute");
                st.config.hwdec = *app.hwdec_enabled.borrow();
                st.config.repeat = app.playlist.borrow().repeat;
                st.config.shuffle = app.playlist.borrow().shuffle;
                st.config.show_remaining = *app.show_remaining.borrow();
                st.config.playlist_open = gtk_widget_is_visible(app.playlist_panel) != 0;
                st.save_config();
                st.save_history();
            }

            for tid_cell in [
                &app.hide_timer_id,
                &app.toast_timer_id,
                &app.resume_timer_id,
                &app.seek_debounce_id,
            ] {
                let tid = *tid_cell.borrow();
                if tid != 0 {
                    g_source_remove(tid);
                    *tid_cell.borrow_mut() = 0;
                }
            }
            let cookie = *app.inhibit_cookie.borrow();
            if cookie != 0 {
                gtk_application_uninhibit(app.gtk_app, cookie);
                *app.inhibit_cookie.borrow_mut() = 0;
            }
            gtk_gl_area_make_current(app.gl_area);
            app.player.borrow_mut().free_render_context();
            app.player.borrow().set_wakeup_callback(None, ptr::null_mut());
            gtk_widget_unparent(app.context_popover as *mut GtkWidget);
            gtk_widget_unparent(app.speed_popover as *mut GtkWidget);
        }
    });
}

unsafe fn save_current_progress(app: &Rc<AppState>) {
    let target = app.current_target.borrow().clone();
    if target.is_empty() || !*app.has_media.borrow() {
        return;
    }
    let title = app.last_media_title.borrow().clone();
    let pos = *app.position.borrow();
    let dur = *app.duration.borrow();
    app.store.borrow_mut().record_position(&target, &title, pos, dur);
}

unsafe fn install_css_and_icons(initial_theme: &str, initial_font: &str) -> *mut GtkCssProvider {
    let display = gdk_display_get_default();
    if display.is_null() {
        return ptr::null_mut();
    }
    let provider = gtk_css_provider_new();
    let css = cstr(APP_CSS);
    gtk_css_provider_load_from_string(provider, css.as_ptr());
    gtk_style_context_add_provider_for_display(
        display,
        provider as *mut GtkStyleProvider,
        GTK_STYLE_PROVIDER_PRIORITY_APPLICATION,
    );
    g_object_unref(provider as *mut c_void);

    let theme_provider = gtk_css_provider_new();
    let t_css = cstr(&build_theme_css(
        find_theme(initial_theme),
        find_font(initial_font),
    ));
    gtk_css_provider_load_from_string(theme_provider, t_css.as_ptr());
    gtk_style_context_add_provider_for_display(
        display,
        theme_provider as *mut GtkStyleProvider,
        GTK_STYLE_PROVIDER_PRIORITY_APPLICATION + 1,
    );

    let theme = gtk_icon_theme_get_for_display(display);
    if !theme.is_null() {
        gtk_icon_theme_add_search_path(theme, cstr("/usr/share/icons/hicolor").as_ptr());
    }
    theme_provider
}

unsafe fn refresh_appearance_css(app: &Rc<AppState>) {
    let (tid, fid) = {
        let st = app.store.borrow();
        (st.config.theme.clone(), st.config.font.clone())
    };
    let t = find_theme(&tid);
    let f = find_font(&fid);
    if !app.theme_provider.is_null() {
        let css = cstr(&build_theme_css(t, f));
        gtk_css_provider_load_from_string(app.theme_provider, css.as_ptr());
    }
}

unsafe fn apply_theme(app: &Rc<AppState>, id: &str) {
    let t = find_theme(id);
    {
        let mut st = app.store.borrow_mut();
        st.config.theme = t.id.to_string();
        st.save_config();
    }
    refresh_appearance_css(app);
    show_toast(app, &format!("Theme: {}", t.name), false);
}

unsafe fn apply_font(app: &Rc<AppState>, id: &str) {
    let f = find_font(id);
    {
        let mut st = app.store.borrow_mut();
        st.config.font = f.id.to_string();
        st.save_config();
    }
    refresh_appearance_css(app);
    show_toast(app, &format!("Font: {}", f.name), false);
}

unsafe fn sync_play_icon(app: &Rc<AppState>, paused: bool) {
    let icon = if paused || !*app.has_media.borrow() {
        "media-playback-start-symbolic"
    } else {
        "media-playback-pause-symbolic"
    };
    gtk_button_set_icon_name(app.play_btn, cstr(icon).as_ptr());
}

unsafe fn icon_btn(icon: &str, tooltip: &str) -> *mut GtkWidget {
    let btn = gtk_button_new_from_icon_name(cstr(icon).as_ptr());
    gtk_widget_set_tooltip_text(btn, cstr(tooltip).as_ptr());
    gtk_widget_set_focusable(btn, GFALSE);
    btn
}

unsafe fn connect_clicked(
    btn: *mut GtkWidget,
    cb: unsafe extern "C" fn(*mut GtkButton, *mut c_void),
) {
    connect_signal(btn, "clicked", std::mem::transmute(cb), ptr::null_mut());
}

unsafe fn build_welcome_overlay() -> (*mut GtkWidget, *mut GtkWidget) {
    let outer = gtk_box_new(GTK_ORIENTATION_VERTICAL, 10);
    gtk_widget_set_halign(outer, GTK_ALIGN_CENTER);
    gtk_widget_set_valign(outer, GTK_ALIGN_CENTER);
    gtk_widget_add_css_class(outer, cstr("welcome-box").as_ptr());

    let title = gtk_label_new(cstr("LitePlay").as_ptr());
    gtk_widget_add_css_class(title, cstr("welcome-title").as_ptr());

    let sub = gtk_label_new(cstr("Fast, zero-bloat playback • Drop files, folders, or subtitles here").as_ptr());
    gtk_widget_add_css_class(sub, cstr("welcome-sub").as_ptr());

    let row = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 10);
    gtk_widget_set_halign(row, GTK_ALIGN_CENTER);
    gtk_widget_set_margin_top(row, 8);

    let open_btn = gtk_button_new_with_label(cstr("Open File(s)").as_ptr());
    gtk_widget_add_css_class(open_btn, cstr("accent-btn").as_ptr());
    connect_clicked(open_btn, on_open_files_clicked);

    let folder_btn = gtk_button_new_with_label(cstr("Open Folder").as_ptr());
    gtk_widget_add_css_class(folder_btn, cstr("ghost-btn").as_ptr());
    connect_clicked(folder_btn, on_open_folder_clicked);

    let stream_btn = gtk_button_new_with_label(cstr("Open Stream").as_ptr());
    gtk_widget_add_css_class(stream_btn, cstr("ghost-btn").as_ptr());
    connect_clicked(stream_btn, on_open_stream_clicked);

    gtk_box_append(row as *mut GtkBox, open_btn);
    gtk_box_append(row as *mut GtkBox, folder_btn);
    gtk_box_append(row as *mut GtkBox, stream_btn);

    let recent_box = gtk_box_new(GTK_ORIENTATION_VERTICAL, 5);
    gtk_widget_set_margin_top(recent_box, 8);

    gtk_box_append(outer as *mut GtkBox, title);
    gtk_box_append(outer as *mut GtkBox, sub);
    gtk_box_append(outer as *mut GtkBox, row);
    gtk_box_append(outer as *mut GtkBox, recent_box);
    (outer, recent_box)
}

unsafe fn clear_box_children(box_ptr: *mut GtkBox) {
    // GTK4 removed gtk_container_foreach; remove via widget_get_first_child
    extern "C" {
        fn gtk_widget_get_first_child(widget: *mut GtkWidget) -> *mut GtkWidget;
    }
    loop {
        let child = gtk_widget_get_first_child(box_ptr as *mut GtkWidget);
        if child.is_null() {
            break;
        }
        gtk_box_remove(box_ptr, child);
    }
}

unsafe fn refresh_recent_chips(app: &Rc<AppState>) {
    clear_box_children(app.recent_box);
    let recent = app.store.borrow().recent_items(5);
    if recent.is_empty() {
        gtk_widget_set_visible(app.recent_box as *mut GtkWidget, GFALSE);
        return;
    }
    gtk_widget_set_visible(app.recent_box as *mut GtkWidget, GTRUE);
    let hdr = gtk_label_new(cstr("RECENT").as_ptr());
    gtk_widget_add_css_class(hdr, cstr("recent-header").as_ptr());
    gtk_label_set_xalign(hdr as *mut GtkLabel, 0.0);
    gtk_box_append(app.recent_box, hdr);

    for entry in recent {
        let suffix = if entry.position >= 10.0 && entry.duration > 0.0 {
            format!("  •  {}", format_time(entry.position))
        } else {
            String::new()
        };
        let label = format!("{}{}", truncate_chars(&entry.title, 44), suffix);
        let btn = gtk_button_new_with_label(cstr(&label).as_ptr());
        gtk_widget_add_css_class(btn, cstr("recent-chip").as_ptr());
        gtk_widget_set_halign(btn, GTK_ALIGN_FILL);
        gtk_widget_set_tooltip_text(btn, cstr(&entry.target).as_ptr());

        let target = entry.target.clone();
        unsafe extern "C" fn on_recent(_b: *mut GtkButton, data: *mut c_void) {
            let t = &*(data as *const String);
            with_app(|a| open_targets(a, vec![t.clone()], true));
        }
        connect_signal_owned(
            btn,
            "clicked",
            std::mem::transmute(on_recent as unsafe extern "C" fn(*mut GtkButton, *mut c_void)),
            target,
        );
        gtk_box_append(app.recent_box, btn);
    }
}

fn truncate_chars(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let mut out: String = s.chars().take(max.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}

unsafe fn build_toast_overlay() -> (*mut GtkWidget, *mut GtkWidget) {
    let box_ = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 6);
    gtk_widget_set_halign(box_, GTK_ALIGN_CENTER);
    gtk_widget_set_valign(box_, GTK_ALIGN_START);
    gtk_widget_set_margin_top(box_, 16);
    gtk_widget_add_css_class(box_, cstr("toast-pill").as_ptr());
    gtk_widget_set_visible(box_, GFALSE);

    let lbl = gtk_label_new(cstr("").as_ptr());
    gtk_box_append(box_ as *mut GtkBox, lbl);
    (box_, lbl)
}

unsafe fn show_toast(app: &Rc<AppState>, msg: &str, is_error: bool) {
    let prev = *app.toast_timer_id.borrow();
    if prev != 0 {
        g_source_remove(prev);
    }
    gtk_label_set_text(app.toast_label, cstr(msg).as_ptr());
    if is_error {
        gtk_widget_add_css_class(app.toast_pill, cstr("toast-error").as_ptr());
    } else {
        gtk_widget_remove_css_class(app.toast_pill, cstr("toast-error").as_ptr());
    }
    gtk_widget_set_visible(app.toast_pill, GTRUE);

    unsafe extern "C" fn hide_toast(_d: *mut c_void) -> GBoolean {
        with_app(|a| {
            gtk_widget_set_visible(a.toast_pill, GFALSE);
            *a.toast_timer_id.borrow_mut() = 0;
        });
        GFALSE
    }
    let ms = if is_error { 4200 } else { 2200 };
    let tid = g_timeout_add_full(G_PRIORITY_DEFAULT, ms, Some(hide_toast), ptr::null_mut(), None);
    *app.toast_timer_id.borrow_mut() = tid;
}

unsafe fn build_resume_banner() -> (*mut GtkWidget, *mut GtkWidget) {
    let box_ = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 10);
    gtk_widget_set_halign(box_, GTK_ALIGN_CENTER);
    gtk_widget_set_valign(box_, GTK_ALIGN_START);
    gtk_widget_set_margin_top(box_, 62);
    gtk_widget_add_css_class(box_, cstr("resume-banner").as_ptr());
    gtk_widget_set_visible(box_, GFALSE);

    let lbl = gtk_label_new(cstr("Resume playback?").as_ptr());
    gtk_widget_add_css_class(lbl, cstr("resume-label").as_ptr());

    let yes = gtk_button_new_with_label(cstr("Resume").as_ptr());
    gtk_widget_add_css_class(yes, cstr("accent-btn-sm").as_ptr());
    connect_clicked(yes, on_resume_yes_clicked);

    let no = gtk_button_new_with_label(cstr("Start Over").as_ptr());
    gtk_widget_add_css_class(no, cstr("ghost-btn-sm").as_ptr());
    connect_clicked(no, on_resume_dismiss_clicked);

    let close = icon_btn("window-close-symbolic", "Dismiss");
    gtk_widget_add_css_class(close, cstr("ctrl-btn").as_ptr());
    connect_clicked(close, on_resume_dismiss_clicked);

    gtk_box_append(box_ as *mut GtkBox, lbl);
    gtk_box_append(box_ as *mut GtkBox, yes);
    gtk_box_append(box_ as *mut GtkBox, no);
    gtk_box_append(box_ as *mut GtkBox, close);
    (box_, lbl)
}

unsafe fn show_resume_banner(app: &Rc<AppState>, pos: f64) {
    let prev = *app.resume_timer_id.borrow();
    if prev != 0 {
        g_source_remove(prev);
    }
    *app.pending_resume_pos.borrow_mut() = Some(pos);
    gtk_label_set_text(
        app.resume_label,
        cstr(&format!("Resume from {}?", format_time(pos))).as_ptr(),
    );
    gtk_widget_set_visible(app.resume_banner, GTRUE);

    unsafe extern "C" fn auto_dismiss(_d: *mut c_void) -> GBoolean {
        with_app(|a| {
            gtk_widget_set_visible(a.resume_banner, GFALSE);
            *a.pending_resume_pos.borrow_mut() = None;
            *a.resume_timer_id.borrow_mut() = 0;
        });
        GFALSE
    }
    let tid = g_timeout_add_full(
        G_PRIORITY_DEFAULT,
        12_000,
        Some(auto_dismiss),
        ptr::null_mut(),
        None,
    );
    *app.resume_timer_id.borrow_mut() = tid;
}

unsafe fn hide_resume_banner(app: &Rc<AppState>) {
    let prev = *app.resume_timer_id.borrow();
    if prev != 0 {
        g_source_remove(prev);
        *app.resume_timer_id.borrow_mut() = 0;
    }
    *app.pending_resume_pos.borrow_mut() = None;
    gtk_widget_set_visible(app.resume_banner, GFALSE);
}

unsafe extern "C" fn on_resume_yes_clicked(_b: *mut GtkButton, _d: *mut c_void) {
    with_app(|app| {
        if let Some(pos) = app.pending_resume_pos.borrow_mut().take() {
            app.player.borrow().seek_absolute(pos);
            show_toast(app, &format!("Resumed at {}", format_time(pos)), false);
        }
        hide_resume_banner(app);
    });
}

unsafe extern "C" fn on_resume_dismiss_clicked(_b: *mut GtkButton, _d: *mut c_void) {
    with_app(|app| hide_resume_banner(app));
}

unsafe fn build_playlist_sidebar() -> (
    *mut GtkWidget,
    *mut GtkWidget,
    *mut GtkWidget,
    *mut GtkWidget,
    *mut GtkWidget,
    *mut GtkWidget,
    *mut GtkWidget,
    *mut GtkWidget,
    *mut GtkWidget,
    *mut GtkWidget,
    *mut GtkWidget,
    *mut GtkWidget,
) {
    let panel = gtk_box_new(GTK_ORIENTATION_VERTICAL, 0);
    gtk_widget_set_size_request(panel, 120, -1);
    gtk_widget_add_css_class(panel, cstr("playlist-panel").as_ptr());

    let header = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 4);
    gtk_widget_add_css_class(header, cstr("playlist-header").as_ptr());

    let title = gtk_label_new(cstr("Playlist").as_ptr());
    gtk_widget_add_css_class(title, cstr("playlist-title").as_ptr());
    gtk_widget_set_hexpand(title, GTRUE);
    gtk_label_set_xalign(title as *mut GtkLabel, 0.0);

    let count_lbl = gtk_label_new(cstr("0 items").as_ptr());
    gtk_widget_add_css_class(count_lbl, cstr("welcome-sub").as_ptr());

    gtk_box_append(header as *mut GtkBox, title);
    gtk_box_append(header as *mut GtkBox, count_lbl);
    gtk_box_append(panel as *mut GtkBox, header);

    // Search filter box
    let search = gtk_search_entry_new();
    gtk_widget_add_css_class(search, cstr("playlist-search").as_ptr());
    gtk_widget_set_margin_start(search, 8);
    gtk_widget_set_margin_end(search, 8);
    gtk_widget_set_margin_top(search, 6);
    gtk_widget_set_margin_bottom(search, 2);
    gtk_box_append(panel as *mut GtkBox, search);

    // Compact scrollable action toolbar so the sidebar can shrink freely
    let toolbar_scroll = gtk_scrolled_window_new();
    gtk_scrolled_window_set_policy(
        toolbar_scroll as *mut GtkScrolledWindow,
        GTK_POLICY_AUTOMATIC,
        GTK_POLICY_NEVER,
    );
    let toolbar = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 1);
    gtk_widget_set_margin_start(toolbar, 4);
    gtk_widget_set_margin_end(toolbar, 4);
    gtk_widget_set_margin_top(toolbar, 2);
    gtk_widget_set_margin_bottom(toolbar, 2);

    let add_btn = icon_btn("list-add-symbolic", "Add Files");
    let rem_btn = icon_btn("list-remove-symbolic", "Remove Selected (Delete)");
    let up_btn = icon_btn("go-up-symbolic", "Move Up");
    let dn_btn = icon_btn("go-down-symbolic", "Move Down");
    let sort_btn = icon_btn("view-sort-ascending-symbolic", "Sort A–Z");
    let rev_btn = icon_btn("object-flip-vertical-symbolic", "Reverse Order");
    let clr_btn = icon_btn("edit-clear-all-symbolic", "Clear Playlist");
    let save_btn = icon_btn("document-save-symbolic", "Save Playlist (.m3u8)");

    for b in [add_btn, rem_btn, up_btn, dn_btn, sort_btn, rev_btn, clr_btn, save_btn] {
        gtk_widget_add_css_class(b, cstr("playlist-toolbar-btn").as_ptr());
        gtk_box_append(toolbar as *mut GtkBox, b);
    }
    gtk_scrolled_window_set_child(toolbar_scroll as *mut GtkScrolledWindow, toolbar);
    gtk_box_append(panel as *mut GtkBox, toolbar_scroll);

    let scrolled = gtk_scrolled_window_new();
    gtk_widget_set_vexpand(scrolled, GTRUE);
    gtk_widget_set_hexpand(scrolled, GTRUE);
    gtk_scrolled_window_set_policy(
        scrolled as *mut GtkScrolledWindow,
        GTK_POLICY_NEVER,
        GTK_POLICY_AUTOMATIC,
    );

    let list = gtk_list_box_new();
    gtk_widget_add_css_class(list, cstr("playlist-list").as_ptr());
    gtk_list_box_set_selection_mode(list as *mut GtkListBox, GTK_SELECTION_SINGLE);
    gtk_scrolled_window_set_child(scrolled as *mut GtkScrolledWindow, list);
    gtk_box_append(panel as *mut GtkBox, scrolled);

    (
        panel, list, count_lbl, search, add_btn, rem_btn, up_btn, dn_btn, sort_btn, rev_btn,
        clr_btn, save_btn,
    )
}

unsafe fn build_control_bar(
    cfg: &crate::state_store::AppConfig,
) -> (
    *mut GtkWidget,
    *mut GtkWidget,
    *mut GtkWidget,
    *mut GtkWidget,
    *mut GtkWidget,
    *mut GtkWidget,
    *mut GtkWidget,
    *mut GtkWidget,
    *mut GtkWidget,
    *mut GtkWidget,
    *mut GtkWidget,
    *mut GtkWidget,
    *mut GtkWidget,
    *mut GtkWidget,
    *mut GtkWidget,
    *mut GtkWidget,
    *mut GtkWidget,
    *mut GtkWidget,
    *mut GtkWidget,
    *mut GtkWidget,
    *mut GtkWidget,
    *mut GtkWidget,
) {
    let bar = gtk_box_new(GTK_ORIENTATION_VERTICAL, 4);
    gtk_widget_add_css_class(bar, cstr("control-bar").as_ptr());

    // Seek row
    let seek_row = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 8);
    let time_elapsed = gtk_label_new(cstr("00:00").as_ptr());
    gtk_widget_add_css_class(time_elapsed, cstr("time-label").as_ptr());

    let seek_scale = gtk_scale_new_with_range(GTK_ORIENTATION_HORIZONTAL, 0.0, 1.0, 0.1);
    gtk_scale_set_draw_value(seek_scale as *mut GtkScale, GFALSE);
    gtk_widget_set_hexpand(seek_scale, GTRUE);
    gtk_widget_set_focusable(seek_scale, GFALSE);
    gtk_widget_add_css_class(seek_scale, cstr("seek-scale").as_ptr());

    let time_total_btn = gtk_button_new_with_label(cstr("00:00").as_ptr());
    gtk_widget_add_css_class(time_total_btn, cstr("time-btn").as_ptr());
    gtk_widget_set_focusable(time_total_btn, GFALSE);
    gtk_widget_set_tooltip_text(time_total_btn, cstr("Click to toggle Total / Remaining").as_ptr());

    gtk_box_append(seek_row as *mut GtkBox, time_elapsed);
    gtk_box_append(seek_row as *mut GtkBox, seek_scale);
    gtk_box_append(seek_row as *mut GtkBox, time_total_btn);
    gtk_box_append(bar as *mut GtkBox, seek_row);

    // Transport + productivity row
    let row = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 5);

    let prev_btn = icon_btn("media-skip-backward-symbolic", "Previous (PageUp / Shift+P)");
    let back10_btn = icon_btn("media-seek-backward-symbolic", "Back 10s (←)");
    let play_btn = icon_btn("media-playback-start-symbolic", "Play / Pause (Space)");
    gtk_widget_add_css_class(play_btn, cstr("play-btn").as_ptr());
    let fwd10_btn = icon_btn("media-seek-forward-symbolic", "Forward 10s (→)");
    let next_btn = icon_btn("media-skip-forward-symbolic", "Next (PageDown / N)");
    let stop_btn = icon_btn("media-playback-stop-symbolic", "Stop");

    let repeat_btn = icon_btn(
        cfg.repeat.icon_name(),
        &format!("Repeat: {} (R)", cfg.repeat.label()),
    );
    if cfg.repeat != RepeatMode::Off {
        gtk_widget_add_css_class(repeat_btn, cstr("ctrl-active").as_ptr());
    }
    let shuffle_btn = gtk_toggle_button_new();
    gtk_button_set_icon_name(
        shuffle_btn as *mut GtkButton,
        cstr("media-playlist-shuffle-symbolic").as_ptr(),
    );
    gtk_toggle_button_set_active(
        shuffle_btn as *mut GtkToggleButton,
        if cfg.shuffle { GTRUE } else { GFALSE },
    );
    gtk_widget_set_tooltip_text(shuffle_btn, cstr("Shuffle (Z)").as_ptr());
    gtk_widget_set_focusable(shuffle_btn, GFALSE);

    for b in [prev_btn, back10_btn, fwd10_btn, next_btn, stop_btn, repeat_btn, shuffle_btn] {
        gtk_widget_add_css_class(b, cstr("ctrl-btn").as_ptr());
    }

    gtk_box_append(row as *mut GtkBox, prev_btn);
    gtk_box_append(row as *mut GtkBox, back10_btn);
    gtk_box_append(row as *mut GtkBox, play_btn);
    gtk_box_append(row as *mut GtkBox, fwd10_btn);
    gtk_box_append(row as *mut GtkBox, next_btn);
    gtk_box_append(row as *mut GtkBox, stop_btn);
    gtk_box_append(row as *mut GtkBox, repeat_btn);
    gtk_box_append(row as *mut GtkBox, shuffle_btn);

    let spacer = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 0);
    gtk_widget_set_hexpand(spacer, GTRUE);
    gtk_box_append(row as *mut GtkBox, spacer);

    // Quick Audio & Subtitles popover button
    let tracks_btn = gtk_menu_button_new();
    gtk_menu_button_set_icon_name(
        tracks_btn as *mut GtkMenuButton,
        cstr("media-view-subtitles-symbolic").as_ptr(),
    );
    gtk_widget_add_css_class(tracks_btn, cstr("ctrl-btn").as_ptr());
    gtk_widget_set_focusable(tracks_btn, GFALSE);
    gtk_widget_set_tooltip_text(tracks_btn, cstr("Audio & Subtitles (B / V / C)").as_ptr());
    let tracks_popover = gtk_popover_new();
    gtk_popover_set_has_arrow(tracks_popover as *mut GtkPopover, GTRUE);
    gtk_menu_button_set_popover(tracks_btn as *mut GtkMenuButton, tracks_popover);

    // Speed pill + dynamic popover
    let speed_btn = gtk_button_new_with_label(cstr("1.0×").as_ptr());
    gtk_widget_add_css_class(speed_btn, cstr("pill-btn").as_ptr());
    gtk_widget_set_focusable(speed_btn, GFALSE);
    gtk_widget_set_tooltip_text(speed_btn, cstr("Playback Speed ([ / ] / Backspace)").as_ptr());
    let speed_popover = gtk_popover_new();
    gtk_popover_set_has_arrow(speed_popover as *mut GtkPopover, GTRUE);
    gtk_widget_set_parent(speed_popover, speed_btn);

    // A-B Loop pill
    let ab_btn = gtk_button_new_with_label(cstr("A-B").as_ptr());
    gtk_widget_add_css_class(ab_btn, cstr("pill-btn").as_ptr());
    gtk_widget_set_focusable(ab_btn, GFALSE);
    gtk_widget_set_tooltip_text(ab_btn, cstr("Set A-B Loop (L)").as_ptr());

    let shot_btn = icon_btn("camera-photo-symbolic", "Take Screenshot (S)");
    gtk_widget_add_css_class(shot_btn, cstr("ctrl-btn").as_ptr());

    let mute_btn = icon_btn("audio-volume-high-symbolic", "Mute / Unmute (M)");
    gtk_widget_add_css_class(mute_btn, cstr("ctrl-btn").as_ptr());

    let vol_scale = gtk_scale_new_with_range(GTK_ORIENTATION_HORIZONTAL, 0.0, 150.0, 1.0);
    gtk_scale_set_draw_value(vol_scale as *mut GtkScale, GFALSE);
    gtk_scale_add_mark(vol_scale as *mut GtkScale, 100.0, GTK_POS_TOP, ptr::null());
    gtk_range_set_value(vol_scale as *mut GtkRange, cfg.volume);
    gtk_widget_set_size_request(vol_scale, 96, -1);
    gtk_widget_set_focusable(vol_scale, GFALSE);
    gtk_widget_set_tooltip_text(vol_scale, cstr("Volume (up to 150% boost)").as_ptr());
    gtk_widget_add_css_class(vol_scale, cstr("vol-scale").as_ptr());

    let vol_label = gtk_label_new(cstr(&format!("{:.0}%", cfg.volume)).as_ptr());
    gtk_widget_add_css_class(vol_label, cstr("vol-label").as_ptr());

    let fullscreen_btn = icon_btn("view-fullscreen-symbolic", "Fullscreen (F / Double-Click)");
    gtk_widget_add_css_class(fullscreen_btn, cstr("ctrl-btn").as_ptr());

    gtk_box_append(row as *mut GtkBox, tracks_btn);
    gtk_box_append(row as *mut GtkBox, speed_btn);
    gtk_box_append(row as *mut GtkBox, ab_btn);
    gtk_box_append(row as *mut GtkBox, shot_btn);
    gtk_box_append(row as *mut GtkBox, mute_btn);
    gtk_box_append(row as *mut GtkBox, vol_scale);
    gtk_box_append(row as *mut GtkBox, vol_label);
    gtk_box_append(row as *mut GtkBox, fullscreen_btn);

    gtk_box_append(bar as *mut GtkBox, row);

    (
        bar,
        seek_scale,
        time_elapsed,
        time_total_btn,
        play_btn,
        prev_btn,
        back10_btn,
        fwd10_btn,
        stop_btn,
        next_btn,
        repeat_btn,
        shuffle_btn,
        tracks_btn,
        tracks_popover,
        speed_btn,
        speed_popover,
        ab_btn,
        shot_btn,
        fullscreen_btn,
        mute_btn,
        vol_scale,
        vol_label,
    )
}

unsafe fn menu_item_btn(label: &str, active: bool) -> *mut GtkWidget {
    let btn = gtk_button_new_with_label(cstr(label).as_ptr());
    gtk_widget_add_css_class(btn, cstr("menu-item").as_ptr());
    if active {
        gtk_widget_add_css_class(btn, cstr("menu-item-active").as_ptr());
    }
    gtk_widget_set_hexpand(btn, GTRUE);
    gtk_widget_set_halign(btn, GTK_ALIGN_FILL);
    btn
}

unsafe fn menu_section_label(text: &str) -> *mut GtkWidget {
    let lbl = gtk_label_new(cstr(text).as_ptr());
    gtk_label_set_xalign(lbl as *mut GtkLabel, 0.0);
    gtk_widget_add_css_class(lbl, cstr("menu-section").as_ptr());
    lbl
}

// ============================================================
// libmpv <-> GTK4 GL Area & Thread-Safe Event Wakeup
// ============================================================

unsafe extern "C" fn mpv_wakeup_cb(_ctx: *mut c_void) {
    if !ALIVE.load(Ordering::SeqCst) {
        return;
    }
    if WAKEUP_PENDING
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_ok()
    {
        g_idle_add_full(
            G_PRIORITY_DEFAULT_IDLE,
            Some(on_mpv_events_idle),
            ptr::null_mut(),
            None,
        );
    }
}

unsafe extern "C" fn mpv_render_update_cb(_ctx: *mut c_void) {
    if !ALIVE.load(Ordering::SeqCst) {
        return;
    }
    if RENDER_PENDING
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_ok()
    {
        g_idle_add_full(
            G_PRIORITY_DEFAULT_IDLE,
            Some(on_mpv_render_idle),
            ptr::null_mut(),
            None,
        );
    }
}

unsafe extern "C" fn on_mpv_render_idle(_data: *mut c_void) -> GBoolean {
    RENDER_PENDING.store(false, Ordering::Release);
    if !ALIVE.load(Ordering::SeqCst) {
        return GFALSE;
    }
    with_app(|app| {
        if app.player.borrow().has_render_ctx() {
            app.player.borrow().consume_render_update();
            gtk_gl_area_queue_render(app.gl_area);
        }
    });
    GFALSE
}

unsafe extern "C" fn on_gl_realize(area: *mut GtkGLArea, _data: *mut c_void) {
    gtk_gl_area_make_current(area);
    with_app(|app| {
        if let Err(e) = app.player.borrow_mut().init_render_context(
            gl::get_proc_address,
            Some(mpv_render_update_cb),
            ptr::null_mut(),
        ) {
            show_toast(app, &format!("OpenGL error: {e}"), true);
        }
    });
}

unsafe extern "C" fn on_gl_render(
    area: *mut GtkGLArea,
    _ctx: *mut GdkGLContext,
    _data: *mut c_void,
) -> GBoolean {
    with_app(|app| {
        let scale = gtk_widget_get_scale_factor(area as *mut GtkWidget).max(1);
        let w = gtk_widget_get_width(area as *mut GtkWidget) * scale;
        let h = gtk_widget_get_height(area as *mut GtkWidget) * scale;
        let fbo = gl::current_framebuffer();
        app.player.borrow().render_frame(fbo, w, h);
    });
    GTRUE
}

unsafe extern "C" fn on_gl_unrealize(area: *mut GtkGLArea, _data: *mut c_void) {
    gtk_gl_area_make_current(area);
    with_app(|app| {
        app.player.borrow_mut().free_render_context();
    });
}

unsafe extern "C" fn on_mpv_events_idle(_data: *mut c_void) -> GBoolean {
    WAKEUP_PENDING.store(false, Ordering::Release);
    if !ALIVE.load(Ordering::SeqCst) {
        return GFALSE;
    }

    let mut advance_next = false;
    let mut err_msg: Option<String> = None;

    with_app(|app| {
        loop {
            let ev_ptr = app.player.borrow().wait_event(0.0);
            if ev_ptr.is_null() {
                break;
            }
            let ev = &*ev_ptr;
            match ev.event_id {
                MPV_EVENT_NONE => break,
                MPV_EVENT_SHUTDOWN => {
                    g_application_quit(app.gtk_app as *mut GApplication);
                    break;
                }
                MPV_EVENT_FILE_LOADED => {
                    *app.has_media.borrow_mut() = true;
                    *app.stopped_by_user.borrow_mut() = false;
                    LAST_MOTION_MS.store(now_ms(), Ordering::Relaxed);
                    gtk_widget_set_visible(app.welcome_box, GFALSE);
                    gtk_gl_area_queue_render(app.gl_area);
                    refresh_title_and_badge(app);
                    refresh_playlist_ui(app);
                    let paused = app.player.borrow().get_flag("pause");
                    sync_play_icon(app, paused);
                    update_inhibit(app, !paused);

                    // Check resume history
                    let target = app.current_target.borrow().clone();
                    if let Some((pos, _dur)) = app.store.borrow().resume_position_for(&target) {
                        if app.store.borrow().config.auto_resume {
                            app.player.borrow().seek_absolute(pos);
                            show_toast(app, &format!("Resumed at {}", format_time(pos)), false);
                        } else {
                            show_resume_banner(app, pos);
                        }
                    } else {
                        hide_resume_banner(app);
                    }
                    save_current_progress(app);
                    app.store.borrow().save_history();
                }
                MPV_EVENT_VIDEO_RECONFIG => {
                    refresh_title_and_badge(app);
                }
                MPV_EVENT_END_FILE => {
                    if !ev.data.is_null() {
                        let end = &*(ev.data as *const MpvEventEndFile);
                        if end.reason == MPV_END_FILE_REASON_EOF {
                            save_current_progress(app);
                            advance_next = true;
                        } else if end.reason == MPV_END_FILE_REASON_ERROR {
                            let s = CStr::from_ptr(mpv_error_string(end.error))
                                .to_string_lossy()
                                .into_owned();
                            err_msg = Some(format!("Playback error: {s}"));
                        }
                    }
                }
                MPV_EVENT_PROPERTY_CHANGE => {
                    if !ev.data.is_null() {
                        let prop = &*(ev.data as *const MpvEventProperty);
                        handle_property_change(app, ev.reply_userdata, prop);
                    }
                }
                _ => {}
            }
        }

        if let Some(msg) = err_msg {
            show_toast(app, &msg, true);
        }

        if advance_next {
            let next_target = {
                let mut pl = app.playlist.borrow_mut();
                pl.next_on_eof()
                    .and_then(|i| pl.items.get(i).map(|item| item.target.clone()))
            };
            if let Some(target) = next_target {
                *app.current_target.borrow_mut() = target.clone();
                app.player.borrow().load_file(&target);
                refresh_playlist_ui(app);
            }
        }
    });

    GFALSE
}

unsafe fn handle_property_change(app: &Rc<AppState>, prop_id: u64, prop: &MpvEventProperty) {
    match prop_id {
        PROP_PAUSE => {
            if prop.format == MPV_FORMAT_FLAG && !prop.data.is_null() {
                let paused = *(prop.data as *const c_int) != 0;
                sync_play_icon(app, paused);
                update_inhibit(app, !paused && *app.has_media.borrow());
                if paused {
                    save_current_progress(app);
                    app.store.borrow().save_history();
                }
            }
        }
        PROP_TIME_POS => {
            if prop.format == MPV_FORMAT_DOUBLE && !prop.data.is_null() {
                let pos = *(prop.data as *const f64);
                *app.position.borrow_mut() = pos;

                // Don't fight the user while a debounced seek is in flight
                if app.pending_seek_pos.borrow().is_none() {
                    *app.updating_seek.borrow_mut() = true;
                    gtk_range_set_value(app.seek_scale, pos);
                    *app.updating_seek.borrow_mut() = false;
                    update_time_labels(app);
                }

                // Periodically save resume position (every 5s)
                let now = now_ms();
                if now.saturating_sub(LAST_HISTORY_SAVE_MS.load(Ordering::Relaxed)) > 5000 {
                    LAST_HISTORY_SAVE_MS.store(now, Ordering::Relaxed);
                    save_current_progress(app);
                    app.store.borrow().save_history();
                }
            }
        }
        PROP_DURATION => {
            if prop.format == MPV_FORMAT_DOUBLE && !prop.data.is_null() {
                let dur = *(prop.data as *const f64);
                *app.duration.borrow_mut() = dur;
                *app.updating_seek.borrow_mut() = true;
                gtk_range_set_range(app.seek_scale, 0.0, dur.max(1.0));
                *app.updating_seek.borrow_mut() = false;
                update_time_labels(app);
            }
        }
        PROP_VOLUME => {
            if prop.format == MPV_FORMAT_DOUBLE && !prop.data.is_null() {
                let vol = *(prop.data as *const f64);
                *app.updating_vol.borrow_mut() = true;
                gtk_range_set_value(app.vol_scale, vol);
                *app.updating_vol.borrow_mut() = false;
                let muted = app.player.borrow().get_flag("mute");
                update_mute_icon(app, vol, muted);
                update_vol_label(app, vol, muted);
            }
        }
        PROP_MUTE => {
            if prop.format == MPV_FORMAT_FLAG && !prop.data.is_null() {
                let muted = *(prop.data as *const c_int) != 0;
                let vol = app.player.borrow().get_double("volume").unwrap_or(100.0);
                update_mute_icon(app, vol, muted);
                update_vol_label(app, vol, muted);
            }
        }
        PROP_SPEED => {
            if prop.format == MPV_FORMAT_DOUBLE && !prop.data.is_null() {
                let spd = *(prop.data as *const f64);
                let txt = if (spd - spd.round()).abs() < 0.01 {
                    format!("{spd:.1}×")
                } else {
                    format!("{spd:.2}×")
                };
                gtk_button_set_label(app.speed_btn, cstr(&txt).as_ptr());
                if (spd - 1.0).abs() > 0.01 {
                    gtk_widget_add_css_class(
                        app.speed_btn as *mut GtkWidget,
                        cstr("pill-btn-active").as_ptr(),
                    );
                } else {
                    gtk_widget_remove_css_class(
                        app.speed_btn as *mut GtkWidget,
                        cstr("pill-btn-active").as_ptr(),
                    );
                }
            }
        }
        PROP_AB_LOOP_A | PROP_AB_LOOP_B => {
            let a = app.player.borrow().get_double("ab-loop-a");
            let b = app.player.borrow().get_double("ab-loop-b");
            match (a, b) {
                (Some(av), Some(bv)) => {
                    gtk_button_set_label(app.ab_btn, cstr("A-B ●").as_ptr());
                    gtk_widget_add_css_class(
                        app.ab_btn as *mut GtkWidget,
                        cstr("pill-btn-active").as_ptr(),
                    );
                    gtk_widget_set_tooltip_text(
                        app.ab_btn as *mut GtkWidget,
                        cstr(&format!("Loop: {} → {} (L to clear)", format_time(av), format_time(bv)))
                            .as_ptr(),
                    );
                }
                (Some(av), None) => {
                    gtk_button_set_label(app.ab_btn, cstr("A-…").as_ptr());
                    gtk_widget_add_css_class(
                        app.ab_btn as *mut GtkWidget,
                        cstr("pill-btn-active").as_ptr(),
                    );
                    gtk_widget_set_tooltip_text(
                        app.ab_btn as *mut GtkWidget,
                        cstr(&format!("A set at {} (press L for B)", format_time(av))).as_ptr(),
                    );
                }
                _ => {
                    gtk_button_set_label(app.ab_btn, cstr("A-B").as_ptr());
                    gtk_widget_remove_css_class(
                        app.ab_btn as *mut GtkWidget,
                        cstr("pill-btn-active").as_ptr(),
                    );
                    gtk_widget_set_tooltip_text(
                        app.ab_btn as *mut GtkWidget,
                        cstr("Set A-B Loop (L)").as_ptr(),
                    );
                }
            }
        }
        PROP_IDLE_ACTIVE => {
            if prop.format == MPV_FORMAT_FLAG && !prop.data.is_null() {
                let idle = *(prop.data as *const c_int) != 0;
                if idle {
                    save_current_progress(app);
                    app.store.borrow().save_history();
                    *app.has_media.borrow_mut() = false;
                    *app.position.borrow_mut() = 0.0;
                    *app.duration.borrow_mut() = 0.0;
                    *app.current_target.borrow_mut() = String::new();
                    hide_resume_banner(app);
                    if !*app.stopped_by_user.borrow() {
                        refresh_recent_chips(app);
                        gtk_widget_set_visible(app.welcome_box, GTRUE);
                    } else {
                        gtk_widget_set_visible(app.welcome_box, GFALSE);
                    }
                    gtk_widget_set_visible(app.header_badge_label as *mut GtkWidget, GFALSE);
                    gtk_label_set_text(app.header_title_label, cstr("LitePlay").as_ptr());
                    gtk_button_set_icon_name(
                        app.play_btn,
                        cstr("media-playback-start-symbolic").as_ptr(),
                    );
                    gtk_window_set_title(app.window, cstr("LitePlay").as_ptr());
                    if !*app.is_fullscreen.borrow() && !*app.zen_mode.borrow() {
                        *app.controls_hidden.borrow_mut() = false;
                        gtk_widget_set_visible(app.control_bar, GTRUE);
                    }
                    update_time_labels(app);
                    update_inhibit(app, false);
                }
            }
        }
        PROP_EOF_REACHED => {
            if prop.format == MPV_FORMAT_FLAG && !prop.data.is_null() {
                let eof = *(prop.data as *const c_int) != 0;
                if eof && *app.has_media.borrow() {
                    save_current_progress(app);
                    let repeat_mode = app.playlist.borrow().repeat;
                    if repeat_mode == RepeatMode::One {
                        app.player.borrow().seek_absolute(0.0);
                        app.player.borrow().set_flag("pause", false);
                    } else {
                        let next_target = {
                            let mut pl = app.playlist.borrow_mut();
                            pl.next_on_eof()
                                .and_then(|i| pl.items.get(i).map(|item| item.target.clone()))
                        };
                        if let Some(target) = next_target {
                            *app.current_target.borrow_mut() = target.clone();
                            app.player.borrow().load_file(&target);
                            refresh_playlist_ui(app);
                        }
                    }
                }
            }
        }
        PROP_MEDIA_TITLE => {
            if prop.format == MPV_FORMAT_STRING && !prop.data.is_null() {
                let ptr = *(prop.data as *const *const c_char);
                if !ptr.is_null() {
                    let s = CStr::from_ptr(ptr).to_string_lossy().into_owned();
                    *app.last_media_title.borrow_mut() = s;
                    refresh_title_and_badge(app);
                }
            }
        }
        PROP_WIDTH | PROP_HEIGHT | PROP_HWDEC_CURRENT => {
            refresh_title_and_badge(app);
        }
        _ => {}
    }
}

unsafe fn update_inhibit(app: &Rc<AppState>, active: bool) {
    let mut cookie = app.inhibit_cookie.borrow_mut();
    if active && *cookie == 0 {
        let c = gtk_application_inhibit(
            app.gtk_app,
            app.window,
            GTK_APPLICATION_INHIBIT_IDLE,
            cstr("Playing media").as_ptr(),
        );
        *cookie = c;
    } else if !active && *cookie != 0 {
        gtk_application_uninhibit(app.gtk_app, *cookie);
        *cookie = 0;
    }
}

unsafe fn update_mute_icon(app: &Rc<AppState>, vol: f64, muted: bool) {
    let icon = if muted || vol <= 0.1 {
        "audio-volume-muted-symbolic"
    } else if vol < 40.0 {
        "audio-volume-low-symbolic"
    } else if vol < 85.0 {
        "audio-volume-medium-symbolic"
    } else {
        "audio-volume-high-symbolic"
    };
    gtk_button_set_icon_name(app.mute_btn, cstr(icon).as_ptr());
}

unsafe fn update_vol_label(app: &Rc<AppState>, vol: f64, muted: bool) {
    let text = if muted {
        "Mute".to_string()
    } else {
        format!("{vol:.0}%")
    };
    gtk_label_set_text(app.vol_label, cstr(&text).as_ptr());
    if !muted && vol > 100.5 {
        gtk_widget_add_css_class(app.vol_label as *mut GtkWidget, cstr("vol-label-boost").as_ptr());
    } else {
        gtk_widget_remove_css_class(
            app.vol_label as *mut GtkWidget,
            cstr("vol-label-boost").as_ptr(),
        );
    }
}

unsafe fn update_time_labels(app: &Rc<AppState>) {
    let pos = app.pending_seek_pos.borrow().unwrap_or(*app.position.borrow());
    let dur = *app.duration.borrow();
    let show_rem = *app.show_remaining.borrow();

    gtk_label_set_text(app.time_elapsed_label, cstr(&format_time(pos)).as_ptr());
    let right = if show_rem && dur > 0.0 {
        format!("-{}", format_time((dur - pos).max(0.0)))
    } else {
        format_time(dur)
    };
    gtk_button_set_label(app.time_total_btn, cstr(&right).as_ptr());
}

unsafe fn refresh_title_and_badge(app: &Rc<AppState>) {
    let t = app.last_media_title.borrow().clone();
    let display = if !t.is_empty() {
        t
    } else if let Some(item) = app.playlist.borrow().current_item() {
        item.title.clone()
    } else {
        "LitePlay".to_string()
    };
    gtk_label_set_text(app.header_title_label, cstr(&display).as_ptr());
    let win_title = if display == "LitePlay" {
        "LitePlay".to_string()
    } else {
        format!("{display} — LitePlay")
    };
    gtk_window_set_title(app.window, cstr(&win_title).as_ptr());

    if *app.has_media.borrow() {
        let badge = app.player.borrow().short_badge();
        if badge.is_empty() {
            gtk_widget_set_visible(app.header_badge_label as *mut GtkWidget, GFALSE);
        } else {
            gtk_label_set_text(app.header_badge_label, cstr(&badge).as_ptr());
            gtk_widget_set_visible(app.header_badge_label as *mut GtkWidget, GTRUE);
        }
    } else {
        gtk_widget_set_visible(app.header_badge_label as *mut GtkWidget, GFALSE);
    }
}

// ============================================================
// Playlist & File Loading
// ============================================================

unsafe fn open_targets(app: &Rc<AppState>, targets: Vec<String>, play_first: bool) {
    let mut first_added: Option<usize> = None;
    let mut added_count = 0usize;
    let mut first_sub: Option<String> = None;

    {
        let mut pl = app.playlist.borrow_mut();
        for t in targets {
            if is_url(&t) {
                let idx = pl.add_target(t);
                if first_added.is_none() {
                    first_added = Some(idx);
                }
                added_count += 1;
                continue;
            }
            let path = PathBuf::from(&t);
            if path.is_dir() {
                let mut found = Vec::new();
                collect_media_in_dir(&path, &mut found);
                for f in found {
                    let idx = pl.add_target(f.to_string_lossy().into_owned());
                    if first_added.is_none() {
                        first_added = Some(idx);
                    }
                    added_count += 1;
                }
            } else if is_subtitle_file(&path) {
                first_sub = Some(t);
            } else if is_playlist_file(&path) {
                if let Ok(items) = parse_m3u(&path) {
                    for item in items {
                        let idx = pl.add_item(item);
                        if first_added.is_none() {
                            first_added = Some(idx);
                        }
                        added_count += 1;
                    }
                }
            } else if path.exists() {
                let idx = pl.add_target(t);
                if first_added.is_none() {
                    first_added = Some(idx);
                }
                added_count += 1;
            }
        }
    }

    if let Some(sub) = first_sub {
        app.player.borrow().add_subtitle(&sub);
        show_toast(app, "External subtitle loaded", false);
    }

    if added_count > 1 {
        show_toast(app, &format!("Added {added_count} items to playlist"), false);
    }

    if play_first {
        if let Some(idx) = first_added {
            play_index(app, idx);
        }
    }
    refresh_playlist_ui(app);
}

unsafe fn play_index(app: &Rc<AppState>, idx: usize) {
    save_current_progress(app);
    let target = {
        let mut pl = app.playlist.borrow_mut();
        if idx >= pl.items.len() {
            return;
        }
        pl.current = Some(idx);
        pl.items[idx].target.clone()
    };
    *app.current_target.borrow_mut() = target.clone();
    *app.position.borrow_mut() = 0.0;
    hide_resume_banner(app);
    app.player.borrow().load_file(&target);
    refresh_playlist_ui(app);
}

unsafe fn refresh_playlist_ui(app: &Rc<AppState>) {
    gtk_list_box_remove_all(app.playlist_list);
    let query = read_cstr(gtk_editable_get_text(app.playlist_search));
    let pl = app.playlist.borrow();
    let cur = pl.current;
    let total = pl.items.len();
    let indices = pl.filtered_indices(&query);

    let count_str = if query.trim().is_empty() {
        if total == 1 {
            "1 item".to_string()
        } else {
            format!("{total} items")
        }
    } else {
        format!("{}/{total}", indices.len())
    };
    gtk_label_set_text(app.playlist_count_label, cstr(&count_str).as_ptr());

    for &i in &indices {
        let item = &pl.items[i];
        let prefix = if cur == Some(i) { "▶ " } else { "" };
        let lbl = gtk_label_new(cstr(&format!("{prefix}{}. {}", i + 1, item.title)).as_ptr());
        gtk_label_set_xalign(lbl as *mut GtkLabel, 0.0);
        gtk_label_set_ellipsize(lbl as *mut GtkLabel, PANGO_ELLIPSIZE_MIDDLE);
        gtk_label_set_max_width_chars(lbl as *mut GtkLabel, 34);
        if cur == Some(i) {
            gtk_widget_add_css_class(lbl, cstr("playlist-row-active").as_ptr());
        }
        gtk_list_box_append(app.playlist_list, lbl);
    }

    *app.visible_indices.borrow_mut() = indices;
}

unsafe fn selected_playlist_real_index(app: &Rc<AppState>) -> Option<usize> {
    let row = gtk_list_box_get_selected_row(app.playlist_list);
    if row.is_null() {
        return None;
    }
    let vis_idx = gtk_list_box_row_get_index(row);
    if vis_idx < 0 {
        return None;
    }
    app.visible_indices.borrow().get(vis_idx as usize).copied()
}

unsafe fn toggle_playlist(app: &Rc<AppState>) {
    let vis = gtk_widget_is_visible(app.playlist_panel) != 0;
    gtk_widget_set_visible(app.playlist_panel, if vis { GFALSE } else { GTRUE });
    *app.updating_toggles.borrow_mut() = true;
    gtk_toggle_button_set_active(app.playlist_btn, if vis { GFALSE } else { GTRUE });
    *app.updating_toggles.borrow_mut() = false;
}

// ============================================================
// Fullscreen, Zen Mode & Auto-Hide Controls
// ============================================================

unsafe fn toggle_zen_mode(app: &Rc<AppState>) {
    if *app.is_fullscreen.borrow() {
        return;
    }
    let next = !*app.zen_mode.borrow();
    *app.zen_mode.borrow_mut() = next;
    gtk_widget_set_visible(app.header, if next { GFALSE } else { GTRUE });
    gtk_widget_set_visible(app.control_bar, if next { GFALSE } else { GTRUE });
    show_toast(
        app,
        if next {
            "Minimal mode (Ctrl+H / Esc to exit)"
        } else {
            "Controls restored"
        },
        false,
    );
}

unsafe fn toggle_fullscreen(app: &Rc<AppState>) {
    let fs = gtk_window_is_fullscreen(app.window) != 0;
    if fs {
        gtk_window_unfullscreen(app.window);
        *app.is_fullscreen.borrow_mut() = false;
        let show_chrome = !*app.zen_mode.borrow();
        gtk_widget_set_visible(app.header, if show_chrome { GTRUE } else { GFALSE });
        gtk_widget_set_visible(app.control_bar, if show_chrome { GTRUE } else { GFALSE });
        gtk_widget_set_cursor_from_name(app.video_overlay as *mut GtkWidget, ptr::null());
        gtk_widget_remove_css_class(app.control_bar, cstr("control-bar-fullscreen").as_ptr());
        gtk_widget_add_css_class(app.control_bar, cstr("control-bar").as_ptr());
        gtk_widget_set_valign(app.control_bar, GTK_ALIGN_FILL);
        gtk_button_set_icon_name(
            app.fullscreen_btn,
            cstr("view-fullscreen-symbolic").as_ptr(),
        );
        g_object_ref(app.control_bar as *mut c_void);
        gtk_overlay_remove_overlay(app.video_overlay, app.control_bar);
        gtk_box_append(app.root_box, app.control_bar);
        g_object_unref(app.control_bar as *mut c_void);
        *app.controls_hidden.borrow_mut() = false;
    } else {
        gtk_window_fullscreen(app.window);
        *app.is_fullscreen.borrow_mut() = true;
        gtk_widget_set_visible(app.header, GFALSE);
        gtk_widget_set_visible(app.control_bar, GTRUE);
        gtk_widget_remove_css_class(app.control_bar, cstr("control-bar").as_ptr());
        gtk_widget_add_css_class(app.control_bar, cstr("control-bar-fullscreen").as_ptr());
        gtk_widget_set_valign(app.control_bar, GTK_ALIGN_END);
        gtk_button_set_icon_name(
            app.fullscreen_btn,
            cstr("view-restore-symbolic").as_ptr(),
        );
        g_object_ref(app.control_bar as *mut c_void);
        gtk_box_remove(app.root_box, app.control_bar);
        gtk_overlay_add_overlay(app.video_overlay, app.control_bar);
        g_object_unref(app.control_bar as *mut c_void);
        LAST_MOTION_MS.store(now_ms(), Ordering::Relaxed);
    }
    gtk_widget_grab_focus(app.gl_area as *mut GtkWidget);
}

unsafe fn show_fullscreen_controls(app: &Rc<AppState>) {
    LAST_MOTION_MS.store(now_ms(), Ordering::Relaxed);
    if *app.controls_hidden.borrow() {
        *app.controls_hidden.borrow_mut() = false;
        if !*app.zen_mode.borrow() {
            gtk_widget_set_visible(app.control_bar, GTRUE);
        }
        gtk_widget_set_cursor_from_name(app.video_overlay as *mut GtkWidget, ptr::null());
    }
}

unsafe extern "C" fn on_autohide_tick(_data: *mut c_void) -> GBoolean {
    if !ALIVE.load(Ordering::SeqCst) {
        return GFALSE;
    }
    with_app(|app| {
        let is_fs = *app.is_fullscreen.borrow() || gtk_window_is_fullscreen(app.window) != 0;
        let should_autohide = is_fs || *app.has_media.borrow();
        if should_autohide
            && !*app.zen_mode.borrow()
            && !*app.controls_hidden.borrow()
            && gtk_widget_get_mapped(app.context_popover as *mut GtkWidget) == 0
            && gtk_widget_get_mapped(app.tracks_popover as *mut GtkWidget) == 0
            && gtk_widget_get_mapped(app.speed_popover as *mut GtkWidget) == 0
            && gtk_widget_get_mapped(app.more_popover as *mut GtkWidget) == 0
            && gtk_widget_get_mapped(app.themes_popover as *mut GtkWidget) == 0
        {
            let elapsed = now_ms().saturating_sub(LAST_MOTION_MS.load(Ordering::Relaxed));
            if elapsed > 2400 {
                *app.controls_hidden.borrow_mut() = true;
                gtk_widget_set_visible(app.control_bar, GFALSE);
                if is_fs {
                    gtk_widget_set_cursor_from_name(
                        app.video_overlay as *mut GtkWidget,
                        cstr("none").as_ptr(),
                    );
                }
            }
        }
    });
    GTRUE
}

// ============================================================
// Dynamic Popover Menus (Zero Closure Leaks!)
// ============================================================

unsafe fn populate_tracks_popover(popover: *mut GtkPopover, app: &Rc<AppState>) {
    let box_ = gtk_box_new(GTK_ORIENTATION_VERTICAL, 2);
    let b = box_ as *mut GtkBox;
    gtk_widget_set_size_request(box_, 240, -1);

    gtk_box_append(b, menu_section_label("AUDIO TRACK"));
    let audio_tracks = app.player.borrow().list_tracks("audio");
    if audio_tracks.is_empty() {
        let lbl = menu_item_btn("No audio tracks", false);
        gtk_widget_set_sensitive(lbl, GFALSE);
        gtk_box_append(b, lbl);
    } else {
        for tr in audio_tracks {
            let btn = menu_item_btn(&tr.label, tr.selected);
            let id = tr.id;
            connect_menu_action(btn, popover, move || {
                with_app(|a| a.player.borrow().set_str("aid", &id.to_string()))
            });
            gtk_box_append(b, btn);
        }
    }

    gtk_box_append(b, gtk_separator_new(GTK_ORIENTATION_HORIZONTAL));
    gtk_box_append(b, menu_section_label("SUBTITLES"));
    let sub_tracks = app.player.borrow().list_tracks("sub");
    let sub_vis = app.player.borrow().get_flag("sub-visibility");
    let mi_off = menu_item_btn("Off", !sub_vis);
    connect_menu_action(mi_off, popover, || {
        with_app(|a| a.player.borrow().set_flag("sub-visibility", false))
    });
    gtk_box_append(b, mi_off);

    for tr in sub_tracks {
        let btn = menu_item_btn(&tr.label, sub_vis && tr.selected);
        let id = tr.id;
        connect_menu_action(btn, popover, move || {
            with_app(|a| {
                a.player.borrow().set_str("sid", &id.to_string());
                a.player.borrow().set_flag("sub-visibility", true);
            })
        });
        gtk_box_append(b, btn);
    }

    let mi_add = menu_item_btn("Load External Subtitle…", false);
    connect_menu_action(mi_add, popover, || with_app(|a| show_open_subtitle_dialog(a)));
    gtk_box_append(b, mi_add);

    gtk_popover_set_child(popover, box_);
}

unsafe fn populate_speed_popover(popover: *mut GtkPopover, app: &Rc<AppState>) {
    let cur = app.player.borrow().get_double("speed").unwrap_or(1.0);
    let box_ = gtk_box_new(GTK_ORIENTATION_VERTICAL, 2);
    let b = box_ as *mut GtkBox;

    let step_row = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 4);
    let minus = menu_item_btn("−0.25×", false);
    connect_menu_action(minus, popover, || with_app(|a| a.player.borrow().step_speed(-0.25)));
    let reset = menu_item_btn("1.0×", (cur - 1.0).abs() < 0.01);
    connect_menu_action(reset, popover, || with_app(|a| a.player.borrow().set_speed(1.0)));
    let plus = menu_item_btn("+0.25×", false);
    connect_menu_action(plus, popover, || with_app(|a| a.player.borrow().step_speed(0.25)));
    gtk_box_append(step_row as *mut GtkBox, minus);
    gtk_box_append(step_row as *mut GtkBox, reset);
    gtk_box_append(step_row as *mut GtkBox, plus);
    gtk_box_append(b, step_row);
    gtk_box_append(b, gtk_separator_new(GTK_ORIENTATION_HORIZONTAL));

    for spd in [0.25_f64, 0.5, 0.75, 1.0, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0, 4.0] {
        let lbl = if (spd - spd.round()).abs() < 0.01 {
            format!("{spd:.1}×")
        } else {
            format!("{spd:.2}×")
        };
        let btn = menu_item_btn(&lbl, (cur - spd).abs() < 0.02);
        connect_menu_action(btn, popover, move || with_app(|a| a.player.borrow().set_speed(spd)));
        gtk_box_append(b, btn);
    }

    gtk_popover_set_child(popover, box_);
}

unsafe fn populate_menu(popover: *mut GtkPopover, app: &Rc<AppState>) {
    let scrolled = gtk_scrolled_window_new();
    gtk_scrolled_window_set_policy(
        scrolled as *mut GtkScrolledWindow,
        GTK_POLICY_NEVER,
        GTK_POLICY_AUTOMATIC,
    );

    let box_ = gtk_box_new(GTK_ORIENTATION_VERTICAL, 2);
    let b = box_ as *mut GtkBox;

    // Quick open actions
    let mi_open = menu_item_btn("Open File(s)…   Ctrl+O", false);
    connect_menu_action(mi_open, popover, || with_app(|a| show_open_files_dialog(a)));
    gtk_box_append(b, mi_open);

    let mi_folder = menu_item_btn("Open Folder…   Ctrl+Shift+O", false);
    connect_menu_action(mi_folder, popover, || with_app(|a| show_open_folder_dialog(a)));
    gtk_box_append(b, mi_folder);

    let mi_stream = menu_item_btn("Open Stream…   Ctrl+N", false);
    connect_menu_action(mi_stream, popover, || with_app(|a| show_stream_dialog(a)));
    gtk_box_append(b, mi_stream);

    // Recent files
    let recents = app.store.borrow().recent_items(5);
    if !recents.is_empty() {
        gtk_box_append(b, gtk_separator_new(GTK_ORIENTATION_HORIZONTAL));
        gtk_box_append(b, menu_section_label("RECENT"));
        for e in recents {
            let lbl = truncate_chars(&e.title, 30);
            let btn = menu_item_btn(&lbl, false);
            let target = e.target.clone();
            connect_menu_action(btn, popover, move || {
                with_app(|a| open_targets(a, vec![target.clone()], true))
            });
            gtk_box_append(b, btn);
        }
    }

    gtk_box_append(b, gtk_separator_new(GTK_ORIENTATION_HORIZONTAL));
    gtk_box_append(b, menu_section_label("VIDEO"));

    let aspect_row = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 2);
    for (lbl, val) in [("Auto", "-1"), ("16:9", "16:9"), ("4:3", "4:3"), ("21:9", "21:9")] {
        let btn = menu_item_btn(lbl, false);
        let v = val.to_string();
        connect_menu_action(btn, popover, move || {
            with_app(|a| a.player.borrow().set_aspect_ratio(&v))
        });
        gtk_box_append(aspect_row as *mut GtkBox, btn);
    }
    gtk_box_append(b, aspect_row);

    let mi_rot = menu_item_btn("Rotate 90°", false);
    connect_menu_action(mi_rot, popover, || with_app(|a| a.player.borrow().rotate_90()));
    gtk_box_append(b, mi_rot);

    let mi_zen = menu_item_btn(
        if *app.zen_mode.borrow() {
            "✓ Minimal Mode   Ctrl+H"
        } else {
            "Minimal Mode   Ctrl+H"
        },
        *app.zen_mode.borrow(),
    );
    connect_menu_action(mi_zen, popover, || with_app(|a| toggle_zen_mode(a)));
    gtk_box_append(b, mi_zen);

    let mi_pic = menu_item_btn("Picture & Sync Adjustments…", false);
    connect_menu_action(mi_pic, popover, || with_app(|a| show_adjustments_dialog(a)));
    gtk_box_append(b, mi_pic);

    let hw = *app.hwdec_enabled.borrow();
    let mi_hw = menu_item_btn(
        if hw {
            "✓ Hardware Decoding"
        } else {
            "Hardware Decoding"
        },
        hw,
    );
    connect_menu_action(mi_hw, popover, || {
        with_app(|a| {
            let next = !*a.hwdec_enabled.borrow();
            *a.hwdec_enabled.borrow_mut() = next;
            a.player.borrow().set_hwdec(next);
            show_toast(
                a,
                if next {
                    "Hardware decoding: On"
                } else {
                    "Hardware decoding: Off"
                },
                false,
            );
        })
    });
    gtk_box_append(b, mi_hw);

    let mi_shot = menu_item_btn("Screenshot   S", false);
    connect_menu_action(mi_shot, popover, || {
        with_app(|a| {
            a.player.borrow().screenshot();
            show_toast(a, "Screenshot saved to ~/Pictures", false);
        })
    });
    gtk_box_append(b, mi_shot);

    gtk_box_append(b, gtk_separator_new(GTK_ORIENTATION_HORIZONTAL));
    gtk_box_append(b, menu_section_label("THEMES"));
    let active_theme = app.store.borrow().config.theme.clone();
    for t in THEMES {
        let is_active = active_theme == t.id;
        let label = if is_active {
            format!("●  {}", t.name)
        } else {
            format!("    {}", t.name)
        };
        let mi_t = menu_item_btn(&label, is_active);
        gtk_widget_set_tooltip_text(mi_t, cstr(t.description).as_ptr());
        let tid = t.id;
        connect_menu_action(mi_t, popover, move || with_app(|a| apply_theme(a, tid)));
        gtk_box_append(b, mi_t);
    }

    gtk_box_append(b, gtk_separator_new(GTK_ORIENTATION_HORIZONTAL));
    gtk_box_append(b, menu_section_label("PLAYLIST & INFO"));

    let mi_save_pl = menu_item_btn("Save Playlist (.m3u8)…", false);
    connect_menu_action(mi_save_pl, popover, || with_app(|a| show_save_playlist_dialog(a)));
    gtk_box_append(b, mi_save_pl);

    let mi_prune = menu_item_btn("Remove Missing Files", false);
    connect_menu_action(mi_prune, popover, || {
        with_app(|a| {
            let removed = a.playlist.borrow_mut().remove_missing();
            refresh_playlist_ui(a);
            show_toast(a, &format!("Removed {removed} missing item(s)"), false);
        })
    });
    gtk_box_append(b, mi_prune);

    let mi_info = menu_item_btn("Media Info   I", false);
    connect_menu_action(mi_info, popover, || with_app(|a| show_media_info_dialog(a)));
    gtk_box_append(b, mi_info);

    let mi_keys = menu_item_btn("Keyboard Shortcuts", false);
    connect_menu_action(mi_keys, popover, || with_app(|a| show_shortcuts_dialog(a)));
    gtk_box_append(b, mi_keys);

    let mi_about = menu_item_btn("About LitePlay", false);
    connect_menu_action(mi_about, popover, || with_app(|a| show_about_dialog(a)));
    gtk_box_append(b, mi_about);

    let mi_quit = menu_item_btn("Quit   Q", false);
    connect_menu_action(mi_quit, popover, || {
        with_app(|a| g_application_quit(a.gtk_app as *mut GApplication))
    });
    gtk_box_append(b, mi_quit);

    gtk_scrolled_window_set_child(scrolled as *mut GtkScrolledWindow, box_);
    gtk_scrolled_window_set_propagate_natural_height(scrolled as *mut GtkScrolledWindow, GTRUE);
    gtk_scrolled_window_set_max_content_height(scrolled as *mut GtkScrolledWindow, 500);
    gtk_widget_set_size_request(scrolled, 256, -1);
    gtk_popover_set_child(popover, scrolled);
}

unsafe fn connect_menu_action<F: Fn() + 'static>(
    btn: *mut GtkWidget,
    popover: *mut GtkPopover,
    action: F,
) {
    struct Ctx {
        popover: *mut GtkPopover,
        action: Box<dyn Fn()>,
    }
    unsafe extern "C" fn tramp(_b: *mut GtkButton, data: *mut c_void) {
        let ctx = &*(data as *const Ctx);
        gtk_popover_popdown(ctx.popover);
        (ctx.action)();
    }
    connect_signal_owned(
        btn,
        "clicked",
        std::mem::transmute(tramp as unsafe extern "C" fn(*mut GtkButton, *mut c_void)),
        Ctx {
            popover,
            action: Box::new(action),
        },
    );
}

// ============================================================
// Signal Handlers & Smooth Seek Debouncing
// ============================================================

unsafe extern "C" fn on_more_popover_show(_w: *mut GtkWidget, _data: *mut c_void) {
    with_app(|app| populate_menu(app.more_popover, app));
}

unsafe extern "C" fn on_themes_popover_show(_w: *mut GtkWidget, _data: *mut c_void) {
    with_app(|app| populate_themes_popover(app.themes_popover, app));
}

unsafe fn populate_themes_popover(popover: *mut GtkPopover, app: &Rc<AppState>) {
    let box_ = gtk_box_new(GTK_ORIENTATION_VERTICAL, 2);
    gtk_widget_set_size_request(box_, 280, -1);
    let b = box_ as *mut GtkBox;

    gtk_box_append(b, menu_section_label("THEMES"));
    let active_theme = app.store.borrow().config.theme.clone();
    for pair in THEMES.chunks(2) {
        let row = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 4);
        gtk_box_set_homogeneous(row as *mut GtkBox, GTRUE);
        for t in pair {
            let is_active = active_theme == t.id;
            let label = if is_active {
                format!("● {}", t.name)
            } else {
                t.name.to_string()
            };
            let mi_t = menu_item_btn(&label, is_active);
            let tid = t.id;
            connect_menu_action(mi_t, popover, move || with_app(|a| apply_theme(a, tid)));
            gtk_box_append(row as *mut GtkBox, mi_t);
        }
        gtk_box_append(b, row);
    }

    gtk_box_append(b, gtk_separator_new(GTK_ORIENTATION_HORIZONTAL));
    gtk_box_append(b, menu_section_label("FONTS"));
    let active_font = app.store.borrow().config.font.clone();
    for pair in FONTS.chunks(2) {
        let row = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 4);
        gtk_box_set_homogeneous(row as *mut GtkBox, GTRUE);
        for f in pair {
            let is_active = active_font == f.id;
            let label = if is_active {
                format!("● {}", f.name)
            } else {
                f.name.to_string()
            };
            let mi_f = menu_item_btn(&label, is_active);
            let fid = f.id;
            connect_menu_action(mi_f, popover, move || with_app(|a| apply_font(a, fid)));
            gtk_box_append(row as *mut GtkBox, mi_f);
        }
        gtk_box_append(b, row);
    }

    gtk_popover_set_child(popover, box_);
}

unsafe extern "C" fn on_tracks_popover_show(_w: *mut GtkWidget, _data: *mut c_void) {
    with_app(|app| populate_tracks_popover(app.tracks_popover, app));
}

unsafe extern "C" fn on_speed_popover_show(_w: *mut GtkWidget, _data: *mut c_void) {
    with_app(|app| populate_speed_popover(app.speed_popover, app));
}

unsafe extern "C" fn on_video_right_click(
    _g: *mut GtkEventController,
    _n_press: c_int,
    x: c_double,
    y: c_double,
    _data: *mut c_void,
) {
    with_app(|app| {
        show_fullscreen_controls(app);
        populate_menu(app.context_popover, app);
        let rect = GdkRectangle {
            x: x as c_int,
            y: y as c_int,
            width: 1,
            height: 1,
        };
        gtk_popover_set_pointing_to(app.context_popover, &rect);
        gtk_popover_popup(app.context_popover);
    });
}

unsafe extern "C" fn on_video_left_click(
    _g: *mut GtkEventController,
    n_press: c_int,
    _x: c_double,
    _y: c_double,
    _data: *mut c_void,
) {
    with_app(|app| {
        gtk_widget_grab_focus(app.gl_area as *mut GtkWidget);
        if n_press == 2 {
            toggle_fullscreen(app);
        }
    });
}

unsafe extern "C" fn on_video_middle_click(
    _g: *mut GtkEventController,
    _n_press: c_int,
    _x: c_double,
    _y: c_double,
    _data: *mut c_void,
) {
    with_app(|app| app.player.borrow().toggle_pause());
}

unsafe extern "C" fn on_video_scroll(
    _ctrl: *mut GtkEventController,
    dx: c_double,
    dy: c_double,
    _data: *mut c_void,
) -> GBoolean {
    with_app(|app| {
        if dx.abs() > dy.abs() && dx.abs() > 0.05 {
            let step = if dx > 0.0 { 5.0 } else { -5.0 };
            app.player.borrow().seek_relative(step);
        } else {
            let delta = if dy < 0.0 { 5.0 } else { -5.0 };
            app.player.borrow().adjust_volume(delta);
        }
    });
    GTRUE
}

unsafe extern "C" fn on_seek_scroll(
    _ctrl: *mut GtkEventController,
    _dx: c_double,
    dy: c_double,
    _data: *mut c_void,
) -> GBoolean {
    with_app(|app| {
        let delta = if dy < 0.0 { 5.0 } else { -5.0 };
        app.player.borrow().seek_relative(delta);
    });
    GTRUE
}

unsafe extern "C" fn on_vol_scroll(
    _ctrl: *mut GtkEventController,
    _dx: c_double,
    dy: c_double,
    _data: *mut c_void,
) -> GBoolean {
    with_app(|app| {
        let delta = if dy < 0.0 { 2.0 } else { -2.0 };
        app.player.borrow().adjust_volume(delta);
    });
    GTRUE
}

unsafe extern "C" fn on_video_motion(
    _ctrl: *mut GtkEventController,
    x: c_double,
    y: c_double,
    _data: *mut c_void,
) {
    let xi = x.round() as i64 as u64;
    let yi = y.round() as i64 as u64;
    let prev_x = LAST_MOTION_X.swap(xi, Ordering::Relaxed) as i64;
    let prev_y = LAST_MOTION_Y.swap(yi, Ordering::Relaxed) as i64;
    if (xi as i64 - prev_x).abs() > 2 || (yi as i64 - prev_y).abs() > 2 {
        with_app(|a| show_fullscreen_controls(a));
    }
}

unsafe extern "C" fn on_seek_user_change(
    range: *mut GtkRange,
    _scroll: c_int,
    value: c_double,
    _data: *mut c_void,
) -> GBoolean {
    with_app(|app| {
        if *app.updating_seek.borrow() || !*app.has_media.borrow() {
            return;
        }
        let dur = *app.duration.borrow();
        let clamped = value.clamp(0.0, dur.max(1.0));
        *app.pending_seek_pos.borrow_mut() = Some(clamped);
        *app.updating_seek.borrow_mut() = true;
        gtk_range_set_value(range, clamped);
        *app.updating_seek.borrow_mut() = false;
        update_time_labels(app);

        // Responsive fast keyframe preview while dragging, exact settle after 110ms idle
        let now = now_ms();
        if now.saturating_sub(*app.seek_last_commit_ms.borrow()) > 60 {
            *app.seek_last_commit_ms.borrow_mut() = now;
            app.player.borrow().seek_fast(clamped);
        }

        let prev = *app.seek_debounce_id.borrow();
        if prev != 0 {
            g_source_remove(prev);
        }
        unsafe extern "C" fn commit_exact_seek(_d: *mut c_void) -> GBoolean {
            with_app(|a| {
                *a.seek_debounce_id.borrow_mut() = 0;
                if let Some(pos) = a.pending_seek_pos.borrow_mut().take() {
                    a.player.borrow().seek_absolute(pos);
                }
            });
            GFALSE
        }
        let tid = g_timeout_add_full(
            G_PRIORITY_DEFAULT,
            110,
            Some(commit_exact_seek),
            ptr::null_mut(),
            None,
        );
        *app.seek_debounce_id.borrow_mut() = tid;
    });
    GTRUE
}

unsafe extern "C" fn on_drop(
    _target: *mut GtkDropTarget,
    value: *const GValue,
    _x: c_double,
    _y: c_double,
    _data: *mut c_void,
) -> GBoolean {
    let file_list = g_value_get_boxed(value) as *mut GdkFileList;
    if file_list.is_null() {
        return GFALSE;
    }
    let mut paths = Vec::new();
    let mut node = gdk_file_list_get_files(file_list);
    while !node.is_null() {
        let file = (*node).data as *mut GFile;
        if !file.is_null() {
            if let Some(p) = take_gstring(g_file_get_path(file)) {
                paths.push(p);
            } else if let Some(u) = take_gstring(g_file_get_uri(file)) {
                paths.push(u);
            }
        }
        node = (*node).next;
    }
    if !paths.is_empty() {
        with_app(|app| open_targets(app, paths, true));
        return GTRUE;
    }
    GFALSE
}

unsafe extern "C" fn on_key_pressed(
    _ctrl: *mut GtkEventController,
    keyval: u32,
    _keycode: u32,
    state: u32,
    _data: *mut c_void,
) -> GBoolean {
    // Allow normal typing while playlist search box is focused
    let mut in_search = false;
    with_app(|app| {
        if gtk_widget_is_visible(app.playlist_panel) != 0 {
            extern "C" {
                fn gtk_widget_has_focus(widget: *mut GtkWidget) -> GBoolean;
            }
            in_search = gtk_widget_has_focus(app.playlist_search as *mut GtkWidget) != 0;
        }
    });
    if in_search && keyval != GDK_KEY_ESCAPE {
        return GFALSE;
    }

    let ctrl = (state & GDK_CONTROL_MASK) != 0;
    let shift = (state & GDK_SHIFT_MASK) != 0;
    let lower = if keyval <= 0x7f {
        (keyval as u8).to_ascii_lowercase()
    } else {
        0
    };
    let mut handled = true;

    with_app(|app| {
        if ctrl {
            match (keyval, lower) {
                (_, b'o') if shift => show_open_folder_dialog(app),
                (_, b'o') => show_open_files_dialog(app),
                (_, b'n') => show_stream_dialog(app),
                (_, b'l') => toggle_playlist(app),
                (_, b'h') => toggle_zen_mode(app),
                (_, b'q') => g_application_quit(app.gtk_app as *mut GApplication),
                (GDK_KEY_LEFT, _) => app.player.borrow().seek_relative(-60.0),
                (GDK_KEY_RIGHT, _) => app.player.borrow().seek_relative(60.0),
                _ => handled = false,
            }
            return;
        }

        match (keyval, lower) {
            (GDK_KEY_SPACE, _) => app.player.borrow().toggle_pause(),
            (GDK_KEY_ESCAPE, _) => {
                if in_search {
                    gtk_widget_grab_focus(app.gl_area as *mut GtkWidget);
                } else if *app.zen_mode.borrow() {
                    toggle_zen_mode(app);
                } else if *app.is_fullscreen.borrow() {
                    toggle_fullscreen(app);
                } else {
                    handled = false;
                }
            }
            (GDK_KEY_RETURN, _) if app.pending_resume_pos.borrow().is_some() => {
                on_resume_yes_clicked(ptr::null_mut(), ptr::null_mut());
            }
            (GDK_KEY_F11, _) | (_, b'f') => toggle_fullscreen(app),
            (GDK_KEY_LEFT, _) => app
                .player
                .borrow()
                .seek_relative(if shift { -1.0 } else { -5.0 }),
            (GDK_KEY_RIGHT, _) => app
                .player
                .borrow()
                .seek_relative(if shift { 1.0 } else { 5.0 }),
            (GDK_KEY_UP, _) => app.player.borrow().adjust_volume(5.0),
            (GDK_KEY_DOWN, _) => app.player.borrow().adjust_volume(-5.0),
            (_, b'm') => app.player.borrow().toggle_mute(),
            (GDK_KEY_BRACKETLEFT, _) => app.player.borrow().step_speed(-0.25),
            (GDK_KEY_BRACKETRIGHT, _) => app.player.borrow().step_speed(0.25),
            (GDK_KEY_BACKSPACE, _) => app.player.borrow().set_speed(1.0),
            (_, b's') => {
                app.player.borrow().screenshot();
                show_toast(app, "Screenshot saved to ~/Pictures", false);
            }
            (_, b'v') => app.player.borrow().toggle_subtitles(),
            (_, b'b') => app.player.borrow().cycle_audio(),
            (_, b'c') => app.player.borrow().cycle_subtitle(),
            (_, b'j') => app.player.borrow().adjust_audio_delay(-0.1),
            (_, b'k') => app.player.borrow().adjust_audio_delay(0.1),
            (_, b'g') => app.player.borrow().adjust_sub_delay(-0.1),
            (_, b'h') => app.player.borrow().adjust_sub_delay(0.1),
            (_, b'l') => on_ab_clicked(ptr::null_mut(), ptr::null_mut()),
            (_, b'i') => show_media_info_dialog(app),
            (_, b'p') if !shift => toggle_playlist(app),
            (GDK_KEY_PAGE_UP, _) | (_, b'p') => on_prev_clicked(ptr::null_mut(), ptr::null_mut()),
            (GDK_KEY_PAGE_DOWN, _) | (_, b'n') => on_next_clicked(ptr::null_mut(), ptr::null_mut()),
            (_, b'r') => on_repeat_clicked(ptr::null_mut(), ptr::null_mut()),
            (_, b'z') => {
                let active = gtk_toggle_button_get_active(app.shuffle_btn) != 0;
                gtk_toggle_button_set_active(app.shuffle_btn, if active { GFALSE } else { GTRUE });
            }
            (GDK_KEY_PERIOD, _) => app.player.borrow().frame_step(),
            (GDK_KEY_COMMA, _) => app.player.borrow().frame_back_step(),
            (GDK_KEY_DELETE, _) => {
                if gtk_widget_is_visible(app.playlist_panel) != 0 {
                    on_pl_remove_clicked(ptr::null_mut(), ptr::null_mut());
                } else {
                    handled = false;
                }
            }
            (_, b'q') => g_application_quit(app.gtk_app as *mut GApplication),
            _ => handled = false,
        }
    });

    if handled { GTRUE } else { GFALSE }
}

unsafe extern "C" fn on_open_files_clicked(_b: *mut GtkButton, _d: *mut c_void) {
    with_app(|a| show_open_files_dialog(a));
}
unsafe extern "C" fn on_open_folder_clicked(_b: *mut GtkButton, _d: *mut c_void) {
    with_app(|a| show_open_folder_dialog(a));
}
unsafe extern "C" fn on_open_stream_clicked(_b: *mut GtkButton, _d: *mut c_void) {
    with_app(|a| show_stream_dialog(a));
}
unsafe extern "C" fn on_info_clicked(_b: *mut GtkButton, _d: *mut c_void) {
    with_app(|a| show_media_info_dialog(a));
}

unsafe extern "C" fn on_about_clicked(_b: *mut GtkButton, _d: *mut c_void) {
    with_app(|a| show_about_dialog(a));
}
unsafe extern "C" fn on_save_playlist_clicked(_b: *mut GtkButton, _d: *mut c_void) {
    with_app(|a| show_save_playlist_dialog(a));
}
unsafe extern "C" fn on_play_pause_clicked(_b: *mut GtkButton, _d: *mut c_void) {
    with_app(|app| app.player.borrow().toggle_pause());
}
unsafe extern "C" fn on_back10_clicked(_b: *mut GtkButton, _d: *mut c_void) {
    with_app(|app| app.player.borrow().seek_relative(-10.0));
}
unsafe extern "C" fn on_fwd10_clicked(_b: *mut GtkButton, _d: *mut c_void) {
    with_app(|app| app.player.borrow().seek_relative(10.0));
}
unsafe extern "C" fn on_stop_clicked(_b: *mut GtkButton, _d: *mut c_void) {
    with_app(|app| {
        *app.stopped_by_user.borrow_mut() = true;
        hide_resume_banner(app);
        gtk_widget_set_visible(app.welcome_box, GFALSE);
        save_current_progress(app);
        app.store.borrow().save_history();
        app.player.borrow().stop();
    });
}
unsafe extern "C" fn on_prev_clicked(_b: *mut GtkButton, _d: *mut c_void) {
    with_app(|app| {
        let idx = app.playlist.borrow_mut().prev_manual();
        if let Some(i) = idx {
            play_index(app, i);
        }
    });
}
unsafe extern "C" fn on_next_clicked(_b: *mut GtkButton, _d: *mut c_void) {
    with_app(|app| {
        let idx = app.playlist.borrow_mut().next_manual();
        if let Some(i) = idx {
            play_index(app, i);
        }
    });
}
unsafe extern "C" fn on_ab_clicked(_b: *mut GtkButton, _d: *mut c_void) {
    with_app(|app| {
        let (a, b) = app.player.borrow().toggle_ab_loop();
        match (a, b) {
            (Some(av), None) => {
                show_toast(app, &format!("A-B Loop: A set at {}", format_time(av)), false);
            }
            (Some(av), Some(bv)) => {
                show_toast(
                    app,
                    &format!("A-B Loop: {} → {}", format_time(av), format_time(bv)),
                    false,
                );
            }
            _ => show_toast(app, "A-B Loop cleared", false),
        }
    });
}
unsafe extern "C" fn on_repeat_clicked(_b: *mut GtkButton, _d: *mut c_void) {
    with_app(|app| {
        let mode = {
            let mut pl = app.playlist.borrow_mut();
            pl.repeat = pl.repeat.next();
            pl.repeat
        };
        {
            let mut st = app.store.borrow_mut();
            st.config.repeat = mode;
            st.save_config();
        }
        gtk_button_set_icon_name(app.repeat_btn, cstr(mode.icon_name()).as_ptr());
        if mode == RepeatMode::Off {
            gtk_widget_remove_css_class(
                app.repeat_btn as *mut GtkWidget,
                cstr("ctrl-active").as_ptr(),
            );
        } else {
            gtk_widget_add_css_class(
                app.repeat_btn as *mut GtkWidget,
                cstr("ctrl-active").as_ptr(),
            );
        }
        gtk_widget_set_tooltip_text(
            app.repeat_btn as *mut GtkWidget,
            cstr(&format!("Repeat: {} (R)", mode.label())).as_ptr(),
        );
        show_toast(app, &format!("Repeat: {}", mode.label()), false);
    });
}
unsafe extern "C" fn on_shuffle_toggled(btn: *mut GtkToggleButton, _d: *mut c_void) {
    with_app(|app| {
        let on = gtk_toggle_button_get_active(btn) != 0;
        app.playlist.borrow_mut().shuffle = on;
        {
            let mut st = app.store.borrow_mut();
            st.config.shuffle = on;
            st.save_config();
        }
        show_toast(app, if on { "Shuffle: On" } else { "Shuffle: Off" }, false);
    });
}
unsafe extern "C" fn on_playlist_toggled(_btn: *mut GtkToggleButton, _d: *mut c_void) {
    with_app(|app| {
        if *app.updating_toggles.borrow() {
            return;
        }
        let active = gtk_toggle_button_get_active(app.playlist_btn) != 0;
        gtk_widget_set_visible(app.playlist_panel, if active { GTRUE } else { GFALSE });
    });
}
unsafe extern "C" fn on_playlist_search_changed(_w: *mut GtkWidget, _d: *mut c_void) {
    with_app(|app| refresh_playlist_ui(app));
}
unsafe extern "C" fn on_speed_btn_clicked(_b: *mut GtkButton, _d: *mut c_void) {
    with_app(|app| {
        populate_speed_popover(app.speed_popover, app);
        gtk_popover_popup(app.speed_popover);
    });
}
unsafe extern "C" fn on_screenshot_clicked(_b: *mut GtkButton, _d: *mut c_void) {
    with_app(|app| {
        app.player.borrow().screenshot();
        show_toast(app, "Screenshot saved to ~/Pictures", false);
    });
}
unsafe extern "C" fn on_fullscreen_clicked(_b: *mut GtkButton, _d: *mut c_void) {
    with_app(|a| toggle_fullscreen(a));
}
unsafe extern "C" fn on_mute_clicked(_b: *mut GtkButton, _d: *mut c_void) {
    with_app(|app| app.player.borrow().toggle_mute());
}
unsafe extern "C" fn on_time_total_clicked(_b: *mut GtkButton, _d: *mut c_void) {
    with_app(|app| {
        let cur = *app.show_remaining.borrow();
        *app.show_remaining.borrow_mut() = !cur;
        update_time_labels(app);
    });
}
unsafe extern "C" fn on_vol_changed(range: *mut GtkRange, _d: *mut c_void) {
    with_app(|app| {
        if *app.updating_vol.borrow() {
            return;
        }
        let vol = gtk_range_get_value(range);
        app.player.borrow().set_volume(vol);
    });
}
unsafe extern "C" fn on_playlist_row_activated(
    _lb: *mut GtkListBox,
    row: *mut GtkListBoxRow,
    _d: *mut c_void,
) {
    let vis_idx = gtk_list_box_row_get_index(row);
    if vis_idx >= 0 {
        with_app(|app| {
            let real = app.visible_indices.borrow().get(vis_idx as usize).copied();
            if let Some(idx) = real {
                play_index(app, idx);
            }
        });
    }
}
unsafe extern "C" fn on_pl_remove_clicked(_b: *mut GtkButton, _d: *mut c_void) {
    with_app(|app| {
        if let Some(idx) = selected_playlist_real_index(app) {
            app.playlist.borrow_mut().remove(idx);
            refresh_playlist_ui(app);
        }
    });
}
unsafe extern "C" fn on_pl_up_clicked(_b: *mut GtkButton, _d: *mut c_void) {
    with_app(|app| {
        if let Some(idx) = selected_playlist_real_index(app) {
            if let Some(new_idx) = app.playlist.borrow_mut().move_up(idx) {
                refresh_playlist_ui(app);
                if let Some(vis) = app.visible_indices.borrow().iter().position(|&x| x == new_idx) {
                    let nr = gtk_list_box_get_row_at_index(app.playlist_list, vis as c_int);
                    if !nr.is_null() {
                        gtk_list_box_select_row(app.playlist_list, nr);
                    }
                }
            }
        }
    });
}
unsafe extern "C" fn on_pl_down_clicked(_b: *mut GtkButton, _d: *mut c_void) {
    with_app(|app| {
        if let Some(idx) = selected_playlist_real_index(app) {
            if let Some(new_idx) = app.playlist.borrow_mut().move_down(idx) {
                refresh_playlist_ui(app);
                if let Some(vis) = app.visible_indices.borrow().iter().position(|&x| x == new_idx) {
                    let nr = gtk_list_box_get_row_at_index(app.playlist_list, vis as c_int);
                    if !nr.is_null() {
                        gtk_list_box_select_row(app.playlist_list, nr);
                    }
                }
            }
        }
    });
}
unsafe extern "C" fn on_pl_sort_clicked(_b: *mut GtkButton, _d: *mut c_void) {
    with_app(|app| {
        app.playlist.borrow_mut().sort_alpha();
        refresh_playlist_ui(app);
        show_toast(app, "Playlist sorted A–Z", false);
    });
}
unsafe extern "C" fn on_pl_reverse_clicked(_b: *mut GtkButton, _d: *mut c_void) {
    with_app(|app| {
        app.playlist.borrow_mut().reverse();
        refresh_playlist_ui(app);
        show_toast(app, "Playlist reversed", false);
    });
}
unsafe extern "C" fn on_pl_clear_clicked(_b: *mut GtkButton, _d: *mut c_void) {
    with_app(|app| {
        app.playlist.borrow_mut().clear();
        refresh_playlist_ui(app);
    });
}

// ============================================================
// Native GTK4 Dialogs
// ============================================================

unsafe fn make_filter(name: &str, patterns: &[&str]) -> *mut GtkFileFilter {
    let f = gtk_file_filter_new();
    gtk_file_filter_set_name(f, cstr(name).as_ptr());
    for p in patterns {
        gtk_file_filter_add_pattern(f, cstr(p).as_ptr());
    }
    f
}

unsafe fn show_open_files_dialog(app: &Rc<AppState>) {
    let dialog = gtk_file_dialog_new();
    gtk_file_dialog_set_title(dialog, cstr("Open Media File(s)").as_ptr());

    let store = g_list_store_new(gtk_file_filter_get_type());
    let media_f = make_filter(
        "Media Files (Video, Audio, Playlists)",
        &[
            "*.mp4", "*.mkv", "*.avi", "*.mov", "*.wmv", "*.flv", "*.webm", "*.m4v", "*.mpg",
            "*.mpeg", "*.ts", "*.m2ts", "*.vob", "*.ogv", "*.3gp", "*.mp3", "*.flac", "*.wav",
            "*.ogg", "*.opus", "*.m4a", "*.aac", "*.wma", "*.m3u", "*.m3u8",
        ],
    );
    let all_f = make_filter("All Files", &["*"]);
    g_list_store_append(store, media_f as *mut c_void);
    g_list_store_append(store, all_f as *mut c_void);
    gtk_file_dialog_set_filters(dialog, store as *mut GListModel);
    gtk_file_dialog_set_default_filter(dialog, media_f);
    g_object_unref(media_f as *mut c_void);
    g_object_unref(all_f as *mut c_void);
    g_object_unref(store as *mut c_void);

    unsafe extern "C" fn cb(obj: *mut GObject, res: *mut GAsyncResult, _data: *mut c_void) {
        let mut err: *mut GError = ptr::null_mut();
        let list = gtk_file_dialog_open_multiple_finish(obj as *mut GtkFileDialog, res, &mut err);
        if !err.is_null() {
            g_error_free(err);
            return;
        }
        if !list.is_null() {
            let n = g_list_model_get_n_items(list);
            let mut paths = Vec::new();
            for i in 0..n {
                let item = g_list_model_get_item(list, i) as *mut GFile;
                if !item.is_null() {
                    if let Some(p) = take_gstring(g_file_get_path(item)) {
                        paths.push(p);
                    }
                    g_object_unref(item as *mut c_void);
                }
            }
            g_object_unref(list as *mut c_void);
            if !paths.is_empty() {
                with_app(|a| open_targets(a, paths, true));
            }
        }
    }

    gtk_file_dialog_open_multiple(dialog, app.window, ptr::null_mut(), Some(cb), ptr::null_mut());
    g_object_unref(dialog as *mut c_void);
}

unsafe fn show_open_folder_dialog(app: &Rc<AppState>) {
    let dialog = gtk_file_dialog_new();
    gtk_file_dialog_set_title(dialog, cstr("Open Folder").as_ptr());

    unsafe extern "C" fn cb(obj: *mut GObject, res: *mut GAsyncResult, _data: *mut c_void) {
        let mut err: *mut GError = ptr::null_mut();
        let file = gtk_file_dialog_select_folder_finish(obj as *mut GtkFileDialog, res, &mut err);
        if !err.is_null() {
            g_error_free(err);
            return;
        }
        if !file.is_null() {
            if let Some(p) = take_gstring(g_file_get_path(file)) {
                with_app(|a| open_targets(a, vec![p], true));
            }
            g_object_unref(file as *mut c_void);
        }
    }

    gtk_file_dialog_select_folder(dialog, app.window, ptr::null_mut(), Some(cb), ptr::null_mut());
    g_object_unref(dialog as *mut c_void);
}

unsafe fn show_open_subtitle_dialog(app: &Rc<AppState>) {
    let dialog = gtk_file_dialog_new();
    gtk_file_dialog_set_title(dialog, cstr("Load External Subtitle").as_ptr());

    let store = g_list_store_new(gtk_file_filter_get_type());
    let sub_f = make_filter(
        "Subtitles (.srt, .ass, .ssa, .vtt, .sub)",
        &["*.srt", "*.ass", "*.ssa", "*.vtt", "*.sub", "*.idx", "*.sup"],
    );
    g_list_store_append(store, sub_f as *mut c_void);
    gtk_file_dialog_set_filters(dialog, store as *mut GListModel);
    gtk_file_dialog_set_default_filter(dialog, sub_f);
    g_object_unref(sub_f as *mut c_void);
    g_object_unref(store as *mut c_void);

    unsafe extern "C" fn cb(obj: *mut GObject, res: *mut GAsyncResult, _data: *mut c_void) {
        let mut err: *mut GError = ptr::null_mut();
        let file = gtk_file_dialog_open_finish(obj as *mut GtkFileDialog, res, &mut err);
        if !err.is_null() {
            g_error_free(err);
            return;
        }
        if !file.is_null() {
            if let Some(p) = take_gstring(g_file_get_path(file)) {
                with_app(|a| {
                    a.player.borrow().add_subtitle(&p);
                    show_toast(a, "External subtitle loaded", false);
                });
            }
            g_object_unref(file as *mut c_void);
        }
    }

    gtk_file_dialog_open(dialog, app.window, ptr::null_mut(), Some(cb), ptr::null_mut());
    g_object_unref(dialog as *mut c_void);
}

unsafe fn show_save_playlist_dialog(app: &Rc<AppState>) {
    let dialog = gtk_file_dialog_new();
    gtk_file_dialog_set_title(dialog, cstr("Save Playlist").as_ptr());
    gtk_file_dialog_set_initial_name(dialog, cstr("playlist.m3u8").as_ptr());

    unsafe extern "C" fn cb(obj: *mut GObject, res: *mut GAsyncResult, _data: *mut c_void) {
        let mut err: *mut GError = ptr::null_mut();
        let file = gtk_file_dialog_save_finish(obj as *mut GtkFileDialog, res, &mut err);
        if !err.is_null() {
            g_error_free(err);
            return;
        }
        if !file.is_null() {
            if let Some(p) = take_gstring(g_file_get_path(file)) {
                with_app(|a| {
                    let pl = a.playlist.borrow();
                    if let Err(e) = write_m3u(&PathBuf::from(&p), &pl.items) {
                        show_toast(a, &e, true);
                    } else {
                        show_toast(a, "Playlist saved", false);
                    }
                });
            }
            g_object_unref(file as *mut c_void);
        }
    }

    gtk_file_dialog_save(dialog, app.window, ptr::null_mut(), Some(cb), ptr::null_mut());
    g_object_unref(dialog as *mut c_void);
}

unsafe fn attach_esc_close(win: *mut GtkWindow) {
    let kc = gtk_event_controller_key_new();
    unsafe extern "C" fn on_esc(
        _c: *mut GtkEventController,
        keyval: u32,
        _code: u32,
        _st: u32,
        data: *mut c_void,
    ) -> GBoolean {
        if keyval == GDK_KEY_ESCAPE {
            gtk_window_destroy(data as *mut GtkWindow);
            GTRUE
        } else {
            GFALSE
        }
    }
    connect_signal(
        kc,
        "key-pressed",
        std::mem::transmute(
            on_esc
                as unsafe extern "C" fn(*mut GtkEventController, u32, u32, u32, *mut c_void) -> GBoolean,
        ),
        win as *mut c_void,
    );
    gtk_widget_add_controller(win as *mut GtkWidget, kc);
}

unsafe fn show_stream_dialog(app: &Rc<AppState>) {
    let win = gtk_window_new() as *mut GtkWindow;
    gtk_window_set_title(win, cstr("Open Network Stream").as_ptr());
    gtk_window_set_transient_for(win, app.window);
    gtk_window_set_modal(win, GTRUE);
    gtk_window_set_resizable(win, GFALSE);
    gtk_window_set_default_size(win, 460, 140);
    attach_esc_close(win);

    let card = gtk_box_new(GTK_ORIENTATION_VERTICAL, 12);
    gtk_widget_add_css_class(card, cstr("dialog-card").as_ptr());

    let lbl = gtk_label_new(cstr("HTTP, HTTPS, RTSP, HLS (.m3u8), or UDP stream URL:").as_ptr());
    gtk_label_set_xalign(lbl as *mut GtkLabel, 0.0);

    let entry = gtk_entry_new();
    gtk_entry_set_placeholder_text(
        entry as *mut GtkEntry,
        cstr("https://example.com/stream.m3u8").as_ptr(),
    );

    let btn_row = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 8);
    gtk_widget_set_halign(btn_row, GTK_ALIGN_END);

    let cancel = gtk_button_new_with_label(cstr("Cancel").as_ptr());
    gtk_widget_add_css_class(cancel, cstr("ghost-btn").as_ptr());
    let play = gtk_button_new_with_label(cstr("Play Stream").as_ptr());
    gtk_widget_add_css_class(play, cstr("accent-btn").as_ptr());

    #[derive(Clone, Copy)]
    struct Ctx {
        win: *mut GtkWindow,
        entry: *mut GtkEditable,
    }
    unsafe extern "C" fn on_cancel(_b: *mut GtkButton, data: *mut c_void) {
        gtk_window_destroy(data as *mut GtkWindow);
    }
    unsafe extern "C" fn on_submit(_w: *mut GtkWidget, data: *mut c_void) {
        let ctx = &*(data as *const Ctx);
        let url = read_cstr(gtk_editable_get_text(ctx.entry)).trim().to_string();
        if !url.is_empty() {
            with_app(|a| open_targets(a, vec![url], true));
        }
        gtk_window_destroy(ctx.win);
    }

    let ctx = Ctx {
        win,
        entry: entry as *mut GtkEditable,
    };
    connect_signal(
        cancel,
        "clicked",
        std::mem::transmute(on_cancel as unsafe extern "C" fn(*mut GtkButton, *mut c_void)),
        win as *mut c_void,
    );
    connect_signal_owned(
        play,
        "clicked",
        std::mem::transmute(on_submit as unsafe extern "C" fn(*mut GtkWidget, *mut c_void)),
        ctx,
    );
    connect_signal_owned(
        entry,
        "activate",
        std::mem::transmute(on_submit as unsafe extern "C" fn(*mut GtkWidget, *mut c_void)),
        ctx,
    );

    gtk_box_append(btn_row as *mut GtkBox, cancel);
    gtk_box_append(btn_row as *mut GtkBox, play);
    gtk_box_append(card as *mut GtkBox, lbl);
    gtk_box_append(card as *mut GtkBox, entry);
    gtk_box_append(card as *mut GtkBox, btn_row);
    gtk_window_set_child(win, card);
    gtk_window_present(win);
    gtk_widget_grab_focus(entry);
}

unsafe fn show_media_info_dialog(app: &Rc<AppState>) {
    let win = gtk_window_new() as *mut GtkWindow;
    gtk_window_set_title(win, cstr("Media Info").as_ptr());
    gtk_window_set_transient_for(win, app.window);
    gtk_window_set_resizable(win, GFALSE);
    gtk_window_set_default_size(win, 380, 290);
    attach_esc_close(win);

    let card = gtk_box_new(GTK_ORIENTATION_VERTICAL, 8);
    gtk_widget_add_css_class(card, cstr("dialog-card").as_ptr());

    let info = app.player.borrow().media_info();
    let title = {
        let t = app.last_media_title.borrow();
        if t.is_empty() { "No media loaded".to_string() } else { t.clone() }
    };
    let hdr = gtk_label_new(cstr(&truncate_chars(&title, 44)).as_ptr());
    gtk_widget_add_css_class(hdr, cstr("header-title").as_ptr());
    gtk_label_set_xalign(hdr as *mut GtkLabel, 0.0);
    gtk_box_append(card as *mut GtkBox, hdr);
    gtk_box_append(card as *mut GtkBox, gtk_separator_new(GTK_ORIENTATION_HORIZONTAL));

    let rows = [
        ("Container", info.container),
        ("Resolution", info.resolution),
        ("Frame Rate", info.fps),
        ("Video Codec", info.video_codec),
        ("HW Decoder", info.hwdec),
        ("Video Bitrate", info.video_bitrate),
        ("Audio Codec", info.audio_codec),
        ("Audio Format", info.audio_layout),
        ("File Size", info.file_size),
    ];

    for (k, v) in rows {
        let row = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 10);
        let kl = gtk_label_new(cstr(k).as_ptr());
        gtk_widget_add_css_class(kl, cstr("info-key").as_ptr());
        gtk_widget_set_size_request(kl, 110, -1);
        gtk_label_set_xalign(kl as *mut GtkLabel, 0.0);
        let vl = gtk_label_new(cstr(&v).as_ptr());
        gtk_widget_add_css_class(vl, cstr("info-val").as_ptr());
        gtk_label_set_xalign(vl as *mut GtkLabel, 0.0);
        gtk_label_set_ellipsize(vl as *mut GtkLabel, PANGO_ELLIPSIZE_END);
        gtk_widget_set_hexpand(vl, GTRUE);
        gtk_box_append(row as *mut GtkBox, kl);
        gtk_box_append(row as *mut GtkBox, vl);
        gtk_box_append(card as *mut GtkBox, row);
    }

    let ok = gtk_button_new_with_label(cstr("Close").as_ptr());
    gtk_widget_add_css_class(ok, cstr("accent-btn").as_ptr());
    gtk_widget_set_halign(ok, GTK_ALIGN_END);
    gtk_widget_set_margin_top(ok, 8);
    unsafe extern "C" fn on_ok(_b: *mut GtkButton, data: *mut c_void) {
        gtk_window_destroy(data as *mut GtkWindow);
    }
    connect_signal(
        ok,
        "clicked",
        std::mem::transmute(on_ok as unsafe extern "C" fn(*mut GtkButton, *mut c_void)),
        win as *mut c_void,
    );
    gtk_box_append(card as *mut GtkBox, ok);
    gtk_window_set_child(win, card);
    gtk_window_present(win);
}

unsafe fn show_adjustments_dialog(app: &Rc<AppState>) {
    let win = gtk_window_new() as *mut GtkWindow;
    gtk_window_set_title(win, cstr("Picture & Sync Adjustments").as_ptr());
    gtk_window_set_transient_for(win, app.window);
    gtk_window_set_resizable(win, GFALSE);
    gtk_window_set_default_size(win, 360, 340);
    attach_esc_close(win);

    let card = gtk_box_new(GTK_ORIENTATION_VERTICAL, 10);
    gtk_widget_add_css_class(card, cstr("dialog-card").as_ptr());

    let mut sliders: Vec<(*mut GtkRange, f64)> = Vec::new();
    let specs: &[(&str, &str, f64, f64, f64, f64)] = &[
        ("Brightness", "brightness", -100.0, 100.0, 1.0, 0.0),
        ("Contrast", "contrast", -100.0, 100.0, 1.0, 0.0),
        ("Saturation", "saturation", -100.0, 100.0, 1.0, 0.0),
        ("Gamma", "gamma", -100.0, 100.0, 1.0, 0.0),
        ("Hue", "hue", -100.0, 100.0, 1.0, 0.0),
        ("Audio Delay (s)", "audio-delay", -5.0, 5.0, 0.05, 0.0),
        ("Sub Delay (s)", "sub-delay", -5.0, 5.0, 0.05, 0.0),
        ("Sub Scale", "sub-scale", 0.4, 3.0, 0.05, 1.0),
    ];

    for (title, prop, min, max, step, default_val) in specs {
        let row = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 10);
        let lbl = gtk_label_new(cstr(title).as_ptr());
        gtk_label_set_xalign(lbl as *mut GtkLabel, 0.0);
        gtk_widget_set_size_request(lbl, 118, -1);

        let scale = gtk_scale_new_with_range(GTK_ORIENTATION_HORIZONTAL, *min, *max, *step);
        gtk_widget_set_hexpand(scale, GTRUE);
        let cur = app.player.borrow().get_double(prop).unwrap_or(*default_val);
        gtk_range_set_value(scale as *mut GtkRange, cur);

        unsafe extern "C" fn on_adj(range: *mut GtkRange, data: *mut c_void) {
            let prop = &*(data as *const String);
            let val = gtk_range_get_value(range);
            with_app(|a| a.player.borrow().set_double(prop, val));
        }
        connect_signal_owned(
            scale,
            "value-changed",
            std::mem::transmute(on_adj as unsafe extern "C" fn(*mut GtkRange, *mut c_void)),
            (*prop).to_string(),
        );

        sliders.push((scale as *mut GtkRange, *default_val));
        gtk_box_append(row as *mut GtkBox, lbl);
        gtk_box_append(row as *mut GtkBox, scale);
        gtk_box_append(card as *mut GtkBox, row);
    }

    let btn_row = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 8);
    gtk_widget_set_halign(btn_row, GTK_ALIGN_END);
    gtk_widget_set_margin_top(btn_row, 8);

    let reset_btn = gtk_button_new_with_label(cstr("Reset All").as_ptr());
    gtk_widget_add_css_class(reset_btn, cstr("ghost-btn").as_ptr());
    let close_btn = gtk_button_new_with_label(cstr("Close").as_ptr());
    gtk_widget_add_css_class(close_btn, cstr("accent-btn").as_ptr());

    unsafe extern "C" fn on_reset(_b: *mut GtkButton, data: *mut c_void) {
        let sliders = &*(data as *const Vec<(*mut GtkRange, f64)>);
        for (r, def) in sliders {
            gtk_range_set_value(*r, *def);
        }
        with_app(|a| a.player.borrow().reset_picture());
    }
    unsafe extern "C" fn on_close(_b: *mut GtkButton, data: *mut c_void) {
        gtk_window_destroy(data as *mut GtkWindow);
    }

    connect_signal_owned(
        reset_btn,
        "clicked",
        std::mem::transmute(on_reset as unsafe extern "C" fn(*mut GtkButton, *mut c_void)),
        sliders,
    );
    connect_signal(
        close_btn,
        "clicked",
        std::mem::transmute(on_close as unsafe extern "C" fn(*mut GtkButton, *mut c_void)),
        win as *mut c_void,
    );

    gtk_box_append(btn_row as *mut GtkBox, reset_btn);
    gtk_box_append(btn_row as *mut GtkBox, close_btn);
    gtk_box_append(card as *mut GtkBox, btn_row);
    gtk_window_set_child(win, card);
    gtk_window_present(win);
}

unsafe fn show_shortcuts_dialog(app: &Rc<AppState>) {
    let win = gtk_window_new() as *mut GtkWindow;
    gtk_window_set_title(win, cstr("Keyboard Shortcuts").as_ptr());
    gtk_window_set_transient_for(win, app.window);
    gtk_window_set_modal(win, GTRUE);
    gtk_window_set_resizable(win, GFALSE);
    gtk_window_set_default_size(win, 430, 500);
    attach_esc_close(win);

    let card = gtk_box_new(GTK_ORIENTATION_VERTICAL, 6);
    gtk_widget_add_css_class(card, cstr("dialog-card").as_ptr());

    let pairs = [
        ("Space / Mid-Click", "Play / Pause"),
        ("F / F11 / Dbl-Click", "Toggle Fullscreen"),
        ("Ctrl+H", "Minimal (Zen) Mode"),
        ("Esc", "Exit Minimal / Fullscreen"),
        ("← / →", "Seek ±5s (Shift ±1s, Ctrl ±60s)"),
        ("↑ / ↓ / Scroll", "Volume ±5% (up to 150%)"),
        ("M", "Mute / Unmute"),
        ("[ / ] / Backspace", "Speed −0.25× / +0.25× / 1.0×"),
        (". / ,", "Frame step forward / back"),
        ("S", "Screenshot to ~/Pictures"),
        ("V / C / B", "Toggle Sub / Cycle Sub / Audio"),
        ("J / K  •  G / H", "Audio / Sub Delay ±100 ms"),
        ("L", "Set / Clear A-B Loop"),
        ("I", "Media Info"),
        ("R / Z", "Cycle Repeat / Toggle Shuffle"),
        ("N / Shift+P", "Next / Previous item"),
        ("P / Ctrl+L", "Toggle Playlist sidebar"),
        ("Ctrl+O / Ctrl+Shift+O", "Open File(s) / Folder"),
        ("Ctrl+N", "Open Network Stream"),
        ("Q / Ctrl+Q", "Quit (saves progress & settings)"),
    ];

    for (key, desc) in pairs {
        let row = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 12);
        let k = gtk_label_new(cstr(key).as_ptr());
        gtk_widget_add_css_class(k, cstr("shortcut-key").as_ptr());
        gtk_widget_set_size_request(k, 175, -1);
        gtk_label_set_xalign(k as *mut GtkLabel, 0.5);

        let d = gtk_label_new(cstr(desc).as_ptr());
        gtk_label_set_xalign(d as *mut GtkLabel, 0.0);
        gtk_widget_set_hexpand(d, GTRUE);

        gtk_box_append(row as *mut GtkBox, k);
        gtk_box_append(row as *mut GtkBox, d);
        gtk_box_append(card as *mut GtkBox, row);
    }

    let ok = gtk_button_new_with_label(cstr("Close").as_ptr());
    gtk_widget_add_css_class(ok, cstr("accent-btn").as_ptr());
    gtk_widget_set_halign(ok, GTK_ALIGN_END);
    gtk_widget_set_margin_top(ok, 10);
    unsafe extern "C" fn on_ok(_b: *mut GtkButton, data: *mut c_void) {
        gtk_window_destroy(data as *mut GtkWindow);
    }
    connect_signal(
        ok,
        "clicked",
        std::mem::transmute(on_ok as unsafe extern "C" fn(*mut GtkButton, *mut c_void)),
        win as *mut c_void,
    );
    gtk_box_append(card as *mut GtkBox, ok);
    gtk_window_set_child(win, card);
    gtk_window_present(win);
}

unsafe fn show_about_shortcuts_dialog(parent: *mut GtkWindow) {
    let win = gtk_window_new() as *mut GtkWindow;
    gtk_window_set_title(win, cstr("Keyboard Shortcuts").as_ptr());
    gtk_window_set_transient_for(win, parent);
    gtk_window_set_modal(win, GTRUE);
    gtk_window_set_default_size(win, 540, 560);
    attach_esc_close(win);

    let outer = gtk_box_new(GTK_ORIENTATION_VERTICAL, 10);
    gtk_widget_add_css_class(outer, cstr("dialog-card").as_ptr());

    let title = gtk_label_new(cstr("Keyboard Shortcuts").as_ptr());
    gtk_widget_add_css_class(title, cstr("welcome-title").as_ptr());
    gtk_label_set_xalign(title as *mut GtkLabel, 0.0);
    gtk_box_append(outer as *mut GtkBox, title);

    let scrolled = gtk_scrolled_window_new();
    gtk_widget_set_vexpand(scrolled, GTRUE);
    gtk_scrolled_window_set_policy(
        scrolled as *mut GtkScrolledWindow,
        GTK_POLICY_NEVER,
        GTK_POLICY_AUTOMATIC,
    );
    let sc_box = gtk_box_new(GTK_ORIENTATION_VERTICAL, 6);
    let shortcuts = [
        ("Space", "Play or Pause current media"),
        ("F / F11 / Double-click", "Toggle Fullscreen mode"),
        ("Esc", "Exit Fullscreen / close dialogs"),
        ("← / →", "Seek backward / forward 5 seconds (Shift: 1s, Ctrl: 60s)"),
        ("↑ / ↓ / Scroll wheel", "Adjust volume ±5% (boost up to 150%)"),
        ("M", "Mute / Unmute audio"),
        ("[ / ] / Backspace", "Decrease / Increase / Reset playback speed (1.0x)"),
        (". / ,", "Step one frame forward / backward"),
        ("S", "Save PNG screenshot to ~/Pictures"),
        ("V / C", "Toggle subtitles visibility / Cycle subtitle track"),
        ("B", "Cycle embedded audio track"),
        ("J / K", "Adjust audio delay ±100 ms"),
        ("G / H", "Adjust subtitle delay ±100 ms"),
        ("L", "Set A point / B point / Clear A-B loop"),
        ("R / Z", "Cycle repeat mode (Off/All/One) / Toggle shuffle"),
        ("N / Shift+P", "Play next / previous item in playlist"),
        ("P / Ctrl+L", "Show / hide collapsible playlist sidebar"),
        ("Ctrl+O / Ctrl+Shift+O", "Open media file(s) / Open folder recursively"),
        ("Ctrl+N", "Open HTTP/HTTPS/RTSP/HLS/UDP network stream"),
        ("I", "Show detailed Media Info"),
        ("Q / Ctrl+Q", "Quit LitePlay (saves progress & settings)"),
    ];
    for (key, desc) in shortcuts {
        let row = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 10);
        let k = gtk_label_new(cstr(key).as_ptr());
        gtk_widget_add_css_class(k, cstr("shortcut-key").as_ptr());
        gtk_widget_set_size_request(k, 165, -1);
        gtk_label_set_xalign(k as *mut GtkLabel, 0.5);

        let d = gtk_label_new(cstr(desc).as_ptr());
        gtk_label_set_xalign(d as *mut GtkLabel, 0.0);
        gtk_widget_set_hexpand(d, GTRUE);

        gtk_box_append(row as *mut GtkBox, k);
        gtk_box_append(row as *mut GtkBox, d);
        gtk_box_append(sc_box as *mut GtkBox, row);
    }
    gtk_scrolled_window_set_child(scrolled as *mut GtkScrolledWindow, sc_box);
    gtk_box_append(outer as *mut GtkBox, scrolled);

    let ok = gtk_button_new_with_label(cstr("Close").as_ptr());
    gtk_widget_add_css_class(ok, cstr("accent-btn").as_ptr());
    gtk_widget_set_halign(ok, GTK_ALIGN_END);
    gtk_widget_set_margin_top(ok, 6);
    unsafe extern "C" fn on_sc_close(_b: *mut GtkButton, data: *mut c_void) {
        gtk_window_destroy(data as *mut GtkWindow);
    }
    connect_signal(
        ok,
        "clicked",
        std::mem::transmute(on_sc_close as unsafe extern "C" fn(*mut GtkButton, *mut c_void)),
        win as *mut c_void,
    );
    gtk_box_append(outer as *mut GtkBox, ok);
    gtk_window_set_child(win, outer);
    gtk_window_present(win);
}

unsafe fn show_about_dialog(app: &Rc<AppState>) {
    let win = gtk_window_new() as *mut GtkWindow;
    gtk_window_set_title(win, cstr("About LitePlay").as_ptr());
    gtk_window_set_transient_for(win, app.window);
    gtk_window_set_modal(win, GTRUE);
    gtk_window_set_default_size(win, 520, 380);
    attach_esc_close(win);

    let outer = gtk_box_new(GTK_ORIENTATION_VERTICAL, 10);
    gtk_widget_add_css_class(outer, cstr("dialog-card").as_ptr());

    let title = gtk_label_new(cstr("LitePlay v5.0.1").as_ptr());
    gtk_widget_add_css_class(title, cstr("welcome-title").as_ptr());
    gtk_label_set_xalign(title as *mut GtkLabel, 0.0);
    gtk_box_append(outer as *mut GtkBox, title);

    let sub = gtk_label_new(
        cstr("Lightweight, fast, bloat-free media player built in Rust with GTK4 and libmpv.")
            .as_ptr(),
    );
    gtk_widget_add_css_class(sub, cstr("welcome-sub").as_ptr());
    gtk_label_set_xalign(sub as *mut GtkLabel, 0.0);
    gtk_box_append(outer as *mut GtkBox, sub);

    let credit = gtk_label_new(cstr("احمد  —  Made with Love  🇵🇰").as_ptr());
    gtk_widget_add_css_class(credit, cstr("resume-label").as_ptr());
    gtk_label_set_xalign(credit as *mut GtkLabel, 0.0);
    gtk_box_append(outer as *mut GtkBox, credit);

    let repo_url = "https://github.com/Ahmad-Ali-AK/LitePlay";
    let link = gtk_link_button_new_with_label(cstr(repo_url).as_ptr(), cstr(repo_url).as_ptr());
    gtk_widget_set_halign(link, GTK_ALIGN_START);
    gtk_box_append(outer as *mut GtkBox, link);

    let details = [
        ("Version", "5.0.1"),
        ("Engine", "libmpv2 + GTK4 OpenGL (bundled codecs)"),
        ("Appearance", "9 built-in themes & 5 fonts"),
        ("License", "GPL-3.0-or-later"),
    ];
    for (k, v) in details {
        let row = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 12);
        let kl = gtk_label_new(cstr(k).as_ptr());
        gtk_widget_add_css_class(kl, cstr("info-key").as_ptr());
        gtk_widget_set_size_request(kl, 90, -1);
        gtk_label_set_xalign(kl as *mut GtkLabel, 0.0);

        let vl = gtk_label_new(cstr(v).as_ptr());
        gtk_widget_add_css_class(vl, cstr("info-val").as_ptr());
        gtk_label_set_xalign(vl as *mut GtkLabel, 0.0);
        gtk_widget_set_hexpand(vl, GTRUE);

        gtk_box_append(row as *mut GtkBox, kl);
        gtk_box_append(row as *mut GtkBox, vl);
        gtk_box_append(outer as *mut GtkBox, row);
    }

    let auto_resume_chk =
        gtk_check_button_new_with_label(cstr("Auto-resume last video when opening app").as_ptr());
    gtk_check_button_set_active(
        auto_resume_chk,
        if app.store.borrow().config.auto_resume {
            GTRUE
        } else {
            GFALSE
        },
    );
    unsafe extern "C" fn on_auto_resume_toggled(btn: *mut GtkWidget, _d: *mut c_void) {
        let active = gtk_check_button_get_active(btn) != 0;
        with_app(|a| {
            {
                let mut st = a.store.borrow_mut();
                st.config.auto_resume = active;
                st.save_config();
            }
            show_toast(
                a,
                if active {
                    "Auto-resume on startup: On"
                } else {
                    "Auto-resume on startup: Off"
                },
                false,
            );
        });
    }
    connect_signal(
        auto_resume_chk,
        "toggled",
        std::mem::transmute(on_auto_resume_toggled as unsafe extern "C" fn(*mut GtkWidget, *mut c_void)),
        ptr::null_mut(),
    );
    gtk_box_append(outer as *mut GtkBox, auto_resume_chk);

    let btn_row = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 10);
    gtk_widget_set_margin_top(btn_row, 10);

    let sc_btn = gtk_button_new_with_label(cstr("Shortcuts").as_ptr());
    gtk_widget_add_css_class(sc_btn, cstr("ghost-btn").as_ptr());
    unsafe extern "C" fn on_open_sc(_b: *mut GtkButton, data: *mut c_void) {
        show_about_shortcuts_dialog(data as *mut GtkWindow);
    }
    connect_signal(
        sc_btn,
        "clicked",
        std::mem::transmute(on_open_sc as unsafe extern "C" fn(*mut GtkButton, *mut c_void)),
        win as *mut c_void,
    );
    gtk_box_append(btn_row as *mut GtkBox, sc_btn);

    let updates_btn = gtk_link_button_new_with_label(
        cstr("https://github.com/Ahmad-Ali-AK/LitePlay/releases").as_ptr(),
        cstr("Check Updates").as_ptr(),
    );
    gtk_widget_add_css_class(updates_btn, cstr("ghost-btn").as_ptr());
    gtk_box_append(btn_row as *mut GtkBox, updates_btn);

    let spacer = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 0);
    gtk_widget_set_hexpand(spacer, GTRUE);
    gtk_box_append(btn_row as *mut GtkBox, spacer);

    let ok = gtk_button_new_with_label(cstr("Close").as_ptr());
    gtk_widget_add_css_class(ok, cstr("accent-btn").as_ptr());
    unsafe extern "C" fn on_ok(_b: *mut GtkButton, data: *mut c_void) {
        gtk_window_destroy(data as *mut GtkWindow);
    }
    connect_signal(
        ok,
        "clicked",
        std::mem::transmute(on_ok as unsafe extern "C" fn(*mut GtkButton, *mut c_void)),
        win as *mut c_void,
    );
    gtk_box_append(btn_row as *mut GtkBox, ok);
    gtk_box_append(outer as *mut GtkBox, btn_row);

    gtk_window_set_child(win, outer);
    gtk_window_present(win);
}
