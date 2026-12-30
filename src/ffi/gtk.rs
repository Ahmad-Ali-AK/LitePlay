#![allow(dead_code)]

use std::ffi::{c_char, c_double, c_int, c_uint, c_void};

use super::glib::{
    GApplication, GAsyncReadyCallback, GAsyncResult, GBoolean, GCancellable, GError, GFile,
    GListModel, GSList, GType,
};

pub type GtkOrientation = c_int;
pub const GTK_ORIENTATION_HORIZONTAL: GtkOrientation = 0;
pub const GTK_ORIENTATION_VERTICAL: GtkOrientation = 1;

pub type GtkAlign = c_int;
pub const GTK_ALIGN_FILL: GtkAlign = 0;
pub const GTK_ALIGN_START: GtkAlign = 1;
pub const GTK_ALIGN_END: GtkAlign = 2;
pub const GTK_ALIGN_CENTER: GtkAlign = 3;

pub type GtkSelectionMode = c_int;
pub const GTK_SELECTION_NONE: GtkSelectionMode = 0;
pub const GTK_SELECTION_SINGLE: GtkSelectionMode = 1;

pub type GtkPolicyType = c_int;
pub const GTK_POLICY_ALWAYS: GtkPolicyType = 0;
pub const GTK_POLICY_AUTOMATIC: GtkPolicyType = 1;
pub const GTK_POLICY_NEVER: GtkPolicyType = 2;

pub type GtkPositionType = c_int;
pub const GTK_POS_LEFT: GtkPositionType = 0;
pub const GTK_POS_RIGHT: GtkPositionType = 1;
pub const GTK_POS_TOP: GtkPositionType = 2;
pub const GTK_POS_BOTTOM: GtkPositionType = 3;

pub type PangoEllipsizeMode = c_int;
pub const PANGO_ELLIPSIZE_NONE: PangoEllipsizeMode = 0;
pub const PANGO_ELLIPSIZE_START: PangoEllipsizeMode = 1;
pub const PANGO_ELLIPSIZE_MIDDLE: PangoEllipsizeMode = 2;
pub const PANGO_ELLIPSIZE_END: PangoEllipsizeMode = 3;

pub type GdkDragAction = c_int;
pub const GDK_ACTION_COPY: GdkDragAction = 1 << 0;

pub type GtkEventControllerScrollFlags = c_int;
pub const GTK_EVENT_CONTROLLER_SCROLL_VERTICAL: GtkEventControllerScrollFlags = 1 << 1;
pub const GTK_EVENT_CONTROLLER_SCROLL_BOTH_AXES: GtkEventControllerScrollFlags = 3;

pub type GtkApplicationInhibitFlags = c_int;
pub const GTK_APPLICATION_INHIBIT_IDLE: GtkApplicationInhibitFlags = 1 << 3;

pub const GTK_STYLE_PROVIDER_PRIORITY_APPLICATION: c_uint = 600;
pub const GTK_PHASE_CAPTURE: c_int = 1;
pub const GTK_SCROLL_JUMP: c_int = 1;

pub const GDK_SHIFT_MASK: u32 = 1 << 0;
pub const GDK_CONTROL_MASK: u32 = 1 << 2;
pub const GDK_ALT_MASK: u32 = 1 << 3;

// Standard X11 / GDK keysyms
pub const GDK_KEY_ESCAPE: u32 = 0xff1b;
pub const GDK_KEY_BACKSPACE: u32 = 0xff08;
pub const GDK_KEY_DELETE: u32 = 0xffff;
pub const GDK_KEY_RETURN: u32 = 0xff0d;
pub const GDK_KEY_LEFT: u32 = 0xff51;
pub const GDK_KEY_UP: u32 = 0xff52;
pub const GDK_KEY_RIGHT: u32 = 0xff53;
pub const GDK_KEY_DOWN: u32 = 0xff54;
pub const GDK_KEY_PAGE_UP: u32 = 0xff55;
pub const GDK_KEY_PAGE_DOWN: u32 = 0xff56;
pub const GDK_KEY_F11: u32 = 0xffc8;
pub const GDK_KEY_SPACE: u32 = 0x020;
pub const GDK_KEY_COMMA: u32 = 0x02c;
pub const GDK_KEY_MINUS: u32 = 0x02d;
pub const GDK_KEY_PERIOD: u32 = 0x02e;
pub const GDK_KEY_EQUAL: u32 = 0x03d;
pub const GDK_KEY_PLUS: u32 = 0x02b;
pub const GDK_KEY_BRACKETLEFT: u32 = 0x05b;
pub const GDK_KEY_BRACKETRIGHT: u32 = 0x05d;

#[repr(C)]
pub struct GtkWidget {
    _opaque: [u8; 0],
}

#[repr(C)]
pub struct GtkWindow {
    _opaque: [u8; 0],
}

#[repr(C)]
pub struct GtkApplication {
    _opaque: [u8; 0],
}

#[repr(C)]
pub struct GtkGLArea {
    _opaque: [u8; 0],
}

#[repr(C)]
pub struct GtkBox {
    _opaque: [u8; 0],
}

#[repr(C)]
pub struct GtkOverlay {
    _opaque: [u8; 0],
}

#[repr(C)]
pub struct GtkPaned {
    _opaque: [u8; 0],
}

#[repr(C)]
pub struct GtkHeaderBar {
    _opaque: [u8; 0],
}

#[repr(C)]
pub struct GtkLabel {
    _opaque: [u8; 0],
}

#[repr(C)]
pub struct GtkButton {
    _opaque: [u8; 0],
}

#[repr(C)]
pub struct GtkToggleButton {
    _opaque: [u8; 0],
}

#[repr(C)]
pub struct GtkMenuButton {
    _opaque: [u8; 0],
}

#[repr(C)]
pub struct GtkScale {
    _opaque: [u8; 0],
}

#[repr(C)]
pub struct GtkRange {
    _opaque: [u8; 0],
}

#[repr(C)]
pub struct GtkListBox {
    _opaque: [u8; 0],
}

#[repr(C)]
pub struct GtkListBoxRow {
    _opaque: [u8; 0],
}

#[repr(C)]
pub struct GtkScrolledWindow {
    _opaque: [u8; 0],
}

#[repr(C)]
pub struct GtkPopover {
    _opaque: [u8; 0],
}

#[repr(C)]
pub struct GtkEntry {
    _opaque: [u8; 0],
}

#[repr(C)]
pub struct GtkEditable {
    _opaque: [u8; 0],
}

#[repr(C)]
pub struct GtkCssProvider {
    _opaque: [u8; 0],
}

#[repr(C)]
pub struct GtkStyleProvider {
    _opaque: [u8; 0],
}

#[repr(C)]
pub struct GdkDisplay {
    _opaque: [u8; 0],
}

#[repr(C)]
pub struct GdkGLContext {
    _opaque: [u8; 0],
}

#[repr(C)]
pub struct GdkFileList {
    _opaque: [u8; 0],
}

#[repr(C)]
pub struct GtkEventController {
    _opaque: [u8; 0],
}

#[repr(C)]
pub struct GtkGestureSingle {
    _opaque: [u8; 0],
}

#[repr(C)]
pub struct GtkDropTarget {
    _opaque: [u8; 0],
}

#[repr(C)]
pub struct GtkFileDialog {
    _opaque: [u8; 0],
}

#[repr(C)]
pub struct GtkFileFilter {
    _opaque: [u8; 0],
}

#[repr(C)]
pub struct GtkIconTheme {
    _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct GdkRectangle {
    pub x: c_int,
    pub y: c_int,
    pub width: c_int,
    pub height: c_int,
}

#[link(name = "gtk-4")]
extern "C" {
    // Application & Window
    pub fn gtk_application_new(application_id: *const c_char, flags: c_int) -> *mut GtkApplication;
    pub fn gtk_application_window_new(application: *mut GtkApplication) -> *mut GtkWidget;
    pub fn gtk_application_inhibit(
        application: *mut GtkApplication,
        window: *mut GtkWindow,
        flags: GtkApplicationInhibitFlags,
        reason: *const c_char,
    ) -> c_uint;
    pub fn gtk_application_uninhibit(application: *mut GtkApplication, cookie: c_uint);
    pub fn gtk_window_new() -> *mut GtkWidget;
    pub fn gtk_window_set_application(window: *mut GtkWindow, application: *mut GtkApplication);
    pub fn gtk_window_set_title(window: *mut GtkWindow, title: *const c_char);
    pub fn gtk_window_set_titlebar(window: *mut GtkWindow, titlebar: *mut GtkWidget);
    pub fn gtk_window_set_child(window: *mut GtkWindow, child: *mut GtkWidget);
    pub fn gtk_window_set_default_size(window: *mut GtkWindow, width: c_int, height: c_int);
    pub fn gtk_window_get_default_size(
        window: *mut GtkWindow,
        width: *mut c_int,
        height: *mut c_int,
    );
    pub fn gtk_window_set_default_icon_name(name: *const c_char);
    pub fn gtk_window_set_icon_name(window: *mut GtkWindow, name: *const c_char);
    pub fn gtk_window_set_transient_for(window: *mut GtkWindow, parent: *mut GtkWindow);
    pub fn gtk_window_set_modal(window: *mut GtkWindow, modal: GBoolean);
    pub fn gtk_window_set_resizable(window: *mut GtkWindow, resizable: GBoolean);
    pub fn gtk_window_fullscreen(window: *mut GtkWindow);
    pub fn gtk_window_unfullscreen(window: *mut GtkWindow);
    pub fn gtk_window_is_fullscreen(window: *mut GtkWindow) -> GBoolean;
    pub fn gtk_window_present(window: *mut GtkWindow);
    pub fn gtk_window_destroy(window: *mut GtkWindow);

    // HeaderBar
    pub fn gtk_header_bar_new() -> *mut GtkWidget;
    pub fn gtk_header_bar_set_title_widget(bar: *mut GtkHeaderBar, title_widget: *mut GtkWidget);
    pub fn gtk_header_bar_pack_start(bar: *mut GtkHeaderBar, child: *mut GtkWidget);
    pub fn gtk_header_bar_pack_end(bar: *mut GtkHeaderBar, child: *mut GtkWidget);

    // Display, CSS, IconTheme
    pub fn gdk_display_get_default() -> *mut GdkDisplay;
    pub fn gtk_css_provider_new() -> *mut GtkCssProvider;
    pub fn gtk_css_provider_load_from_string(provider: *mut GtkCssProvider, string: *const c_char);
    pub fn gtk_style_context_add_provider_for_display(
        display: *mut GdkDisplay,
        provider: *mut GtkStyleProvider,
        priority: c_uint,
    );
    pub fn gtk_icon_theme_get_for_display(display: *mut GdkDisplay) -> *mut GtkIconTheme;
    pub fn gtk_icon_theme_add_search_path(theme: *mut GtkIconTheme, path: *const c_char);

    // Generic widget
    pub fn gtk_widget_set_name(widget: *mut GtkWidget, name: *const c_char);
    pub fn gtk_widget_add_css_class(widget: *mut GtkWidget, css_class: *const c_char);
    pub fn gtk_widget_remove_css_class(widget: *mut GtkWidget, css_class: *const c_char);
    pub fn gtk_widget_set_hexpand(widget: *mut GtkWidget, expand: GBoolean);
    pub fn gtk_widget_set_vexpand(widget: *mut GtkWidget, expand: GBoolean);
    pub fn gtk_widget_set_halign(widget: *mut GtkWidget, align: GtkAlign);
    pub fn gtk_widget_set_valign(widget: *mut GtkWidget, align: GtkAlign);
    pub fn gtk_widget_set_size_request(widget: *mut GtkWidget, width: c_int, height: c_int);
    pub fn gtk_widget_get_width(widget: *mut GtkWidget) -> c_int;
    pub fn gtk_widget_get_height(widget: *mut GtkWidget) -> c_int;
    pub fn gtk_widget_get_scale_factor(widget: *mut GtkWidget) -> c_int;
    pub fn gtk_widget_set_visible(widget: *mut GtkWidget, visible: GBoolean);
    pub fn gtk_widget_is_visible(widget: *mut GtkWidget) -> GBoolean;
    pub fn gtk_widget_get_mapped(widget: *mut GtkWidget) -> GBoolean;
    pub fn gtk_widget_set_sensitive(widget: *mut GtkWidget, sensitive: GBoolean);
    pub fn gtk_widget_set_focusable(widget: *mut GtkWidget, focusable: GBoolean);
    pub fn gtk_widget_grab_focus(widget: *mut GtkWidget) -> GBoolean;
    pub fn gtk_widget_set_tooltip_text(widget: *mut GtkWidget, text: *const c_char);
    pub fn gtk_widget_set_cursor_from_name(widget: *mut GtkWidget, name: *const c_char);
    pub fn gtk_widget_set_margin_start(widget: *mut GtkWidget, margin: c_int);
    pub fn gtk_widget_set_margin_end(widget: *mut GtkWidget, margin: c_int);
    pub fn gtk_widget_set_margin_top(widget: *mut GtkWidget, margin: c_int);
    pub fn gtk_widget_set_margin_bottom(widget: *mut GtkWidget, margin: c_int);
    pub fn gtk_widget_add_controller(widget: *mut GtkWidget, controller: *mut GtkEventController);
    pub fn gtk_event_controller_set_propagation_phase(
        controller: *mut GtkEventController,
        phase: c_int,
    );
    pub fn gtk_widget_set_parent(widget: *mut GtkWidget, parent: *mut GtkWidget);
    pub fn gtk_widget_unparent(widget: *mut GtkWidget);

    // Containers
    pub fn gtk_box_new(orientation: GtkOrientation, spacing: c_int) -> *mut GtkWidget;
    pub fn gtk_box_append(box_: *mut GtkBox, child: *mut GtkWidget);
    pub fn gtk_box_prepend(box_: *mut GtkBox, child: *mut GtkWidget);
    pub fn gtk_box_remove(box_: *mut GtkBox, child: *mut GtkWidget);
    pub fn gtk_box_set_homogeneous(box_: *mut GtkBox, homogeneous: GBoolean);
    pub fn gtk_overlay_new() -> *mut GtkWidget;
    pub fn gtk_overlay_set_child(overlay: *mut GtkOverlay, child: *mut GtkWidget);
    pub fn gtk_overlay_add_overlay(overlay: *mut GtkOverlay, widget: *mut GtkWidget);
    pub fn gtk_overlay_remove_overlay(overlay: *mut GtkOverlay, widget: *mut GtkWidget);
    pub fn gtk_paned_new(orientation: GtkOrientation) -> *mut GtkWidget;
    pub fn gtk_paned_set_start_child(paned: *mut GtkPaned, child: *mut GtkWidget);
    pub fn gtk_paned_set_end_child(paned: *mut GtkPaned, child: *mut GtkWidget);
    pub fn gtk_paned_set_position(paned: *mut GtkPaned, position: c_int);
    pub fn gtk_paned_set_resize_end_child(paned: *mut GtkPaned, resize: GBoolean);
    pub fn gtk_paned_set_shrink_end_child(paned: *mut GtkPaned, shrink: GBoolean);
    pub fn gtk_scrolled_window_new() -> *mut GtkWidget;
    pub fn gtk_scrolled_window_set_child(scrolled: *mut GtkScrolledWindow, child: *mut GtkWidget);
    pub fn gtk_scrolled_window_set_policy(
        scrolled: *mut GtkScrolledWindow,
        hscrollbar_policy: GtkPolicyType,
        vscrollbar_policy: GtkPolicyType,
    );
    pub fn gtk_scrolled_window_set_propagate_natural_height(
        scrolled: *mut GtkScrolledWindow,
        propagate: GBoolean,
    );
    pub fn gtk_scrolled_window_set_max_content_height(
        scrolled: *mut GtkScrolledWindow,
        height: c_int,
    );
    pub fn gtk_separator_new(orientation: GtkOrientation) -> *mut GtkWidget;

    // GLArea
    pub fn gtk_gl_area_new() -> *mut GtkWidget;
    pub fn gtk_gl_area_make_current(area: *mut GtkGLArea);
    pub fn gtk_gl_area_queue_render(area: *mut GtkGLArea);
    pub fn gtk_gl_area_set_auto_render(area: *mut GtkGLArea, auto_render: GBoolean);
    pub fn gtk_gl_area_set_has_depth_buffer(area: *mut GtkGLArea, has_depth_buffer: GBoolean);
    pub fn gtk_gl_area_set_has_stencil_buffer(area: *mut GtkGLArea, has_stencil_buffer: GBoolean);
    pub fn gtk_gl_area_set_required_version(area: *mut GtkGLArea, major: c_int, minor: c_int);

    // Controls
    pub fn gtk_label_new(str_: *const c_char) -> *mut GtkWidget;
    pub fn gtk_label_set_text(label: *mut GtkLabel, str_: *const c_char);
    pub fn gtk_label_set_ellipsize(label: *mut GtkLabel, mode: PangoEllipsizeMode);
    pub fn gtk_label_set_xalign(label: *mut GtkLabel, xalign: f32);
    pub fn gtk_label_set_max_width_chars(label: *mut GtkLabel, n_chars: c_int);

    pub fn gtk_button_new() -> *mut GtkWidget;
    pub fn gtk_button_new_from_icon_name(icon_name: *const c_char) -> *mut GtkWidget;
    pub fn gtk_button_new_with_label(label: *const c_char) -> *mut GtkWidget;
    pub fn gtk_button_set_icon_name(button: *mut GtkButton, icon_name: *const c_char);
    pub fn gtk_button_set_label(button: *mut GtkButton, label: *const c_char);

    pub fn gtk_toggle_button_new() -> *mut GtkWidget;
    pub fn gtk_toggle_button_get_active(toggle_button: *mut GtkToggleButton) -> GBoolean;
    pub fn gtk_toggle_button_set_active(toggle_button: *mut GtkToggleButton, is_active: GBoolean);
    pub fn gtk_check_button_new_with_label(label: *const c_char) -> *mut GtkWidget;
    pub fn gtk_check_button_get_active(check_button: *mut GtkWidget) -> GBoolean;
    pub fn gtk_check_button_set_active(check_button: *mut GtkWidget, setting: GBoolean);

    pub fn gtk_menu_button_new() -> *mut GtkWidget;
    pub fn gtk_menu_button_set_icon_name(button: *mut GtkMenuButton, icon_name: *const c_char);
    pub fn gtk_menu_button_set_label(button: *mut GtkMenuButton, label: *const c_char);
    pub fn gtk_menu_button_set_popover(button: *mut GtkMenuButton, popover: *mut GtkWidget);

    pub fn gtk_scale_new_with_range(
        orientation: GtkOrientation,
        min: c_double,
        max: c_double,
        step: c_double,
    ) -> *mut GtkWidget;
    pub fn gtk_scale_set_draw_value(scale: *mut GtkScale, draw_value: GBoolean);
    pub fn gtk_scale_add_mark(
        scale: *mut GtkScale,
        value: c_double,
        position: GtkPositionType,
        markup: *const c_char,
    );
    pub fn gtk_range_get_value(range: *mut GtkRange) -> c_double;
    pub fn gtk_range_set_value(range: *mut GtkRange, value: c_double);
    pub fn gtk_range_set_range(range: *mut GtkRange, min: c_double, max: c_double);
    pub fn gtk_range_set_increments(range: *mut GtkRange, step: c_double, page: c_double);

    pub fn gtk_entry_new() -> *mut GtkWidget;
    pub fn gtk_search_entry_new() -> *mut GtkWidget;
    pub fn gtk_link_button_new_with_label(uri: *const c_char, label: *const c_char) -> *mut GtkWidget;
    pub fn gtk_entry_set_placeholder_text(entry: *mut GtkEntry, text: *const c_char);
    pub fn gtk_entry_set_activates_default(entry: *mut GtkEntry, setting: GBoolean);
    pub fn gtk_editable_get_text(editable: *mut GtkEditable) -> *const c_char;
    pub fn gtk_editable_set_text(editable: *mut GtkEditable, text: *const c_char);

    // Popover
    pub fn gtk_popover_new() -> *mut GtkWidget;
    pub fn gtk_popover_set_child(popover: *mut GtkPopover, child: *mut GtkWidget);
    pub fn gtk_popover_set_has_arrow(popover: *mut GtkPopover, has_arrow: GBoolean);
    pub fn gtk_popover_set_autohide(popover: *mut GtkPopover, autohide: GBoolean);
    pub fn gtk_popover_set_position(popover: *mut GtkPopover, position: GtkPositionType);
    pub fn gtk_popover_set_pointing_to(popover: *mut GtkPopover, rect: *const GdkRectangle);
    pub fn gtk_popover_popup(popover: *mut GtkPopover);
    pub fn gtk_popover_popdown(popover: *mut GtkPopover);

    // ListBox
    pub fn gtk_list_box_new() -> *mut GtkWidget;
    pub fn gtk_list_box_append(box_: *mut GtkListBox, child: *mut GtkWidget);
    pub fn gtk_list_box_remove(box_: *mut GtkListBox, child: *mut GtkWidget);
    pub fn gtk_list_box_remove_all(box_: *mut GtkListBox);
    pub fn gtk_list_box_set_selection_mode(box_: *mut GtkListBox, mode: GtkSelectionMode);
    pub fn gtk_list_box_get_row_at_index(
        box_: *mut GtkListBox,
        index: c_int,
    ) -> *mut GtkListBoxRow;
    pub fn gtk_list_box_select_row(box_: *mut GtkListBox, row: *mut GtkListBoxRow);
    pub fn gtk_list_box_get_selected_row(box_: *mut GtkListBox) -> *mut GtkListBoxRow;
    pub fn gtk_list_box_row_get_index(row: *mut GtkListBoxRow) -> c_int;

    // Controllers & Gestures
    pub fn gtk_event_controller_key_new() -> *mut GtkEventController;
    pub fn gtk_event_controller_motion_new() -> *mut GtkEventController;
    pub fn gtk_event_controller_scroll_new(
        flags: GtkEventControllerScrollFlags,
    ) -> *mut GtkEventController;
    pub fn gtk_gesture_click_new() -> *mut GtkEventController;
    pub fn gtk_gesture_single_set_button(gesture: *mut GtkGestureSingle, button: c_uint);
    pub fn gtk_drop_target_new(gtype: GType, actions: GdkDragAction) -> *mut GtkDropTarget;
    pub fn gdk_file_list_get_type() -> GType;
    pub fn gdk_file_list_get_files(file_list: *mut GdkFileList) -> *mut GSList;

    // File Dialog & Filter
    pub fn gtk_file_filter_new() -> *mut GtkFileFilter;
    pub fn gtk_file_filter_get_type() -> GType;
    pub fn gtk_file_filter_set_name(filter: *mut GtkFileFilter, name: *const c_char);
    pub fn gtk_file_filter_add_pattern(filter: *mut GtkFileFilter, pattern: *const c_char);

    pub fn gtk_file_dialog_new() -> *mut GtkFileDialog;
    pub fn gtk_file_dialog_set_title(dialog: *mut GtkFileDialog, title: *const c_char);
    pub fn gtk_file_dialog_set_filters(dialog: *mut GtkFileDialog, filters: *mut GListModel);
    pub fn gtk_file_dialog_set_default_filter(
        dialog: *mut GtkFileDialog,
        filter: *mut GtkFileFilter,
    );
    pub fn gtk_file_dialog_set_initial_name(dialog: *mut GtkFileDialog, name: *const c_char);
    pub fn gtk_file_dialog_open(
        dialog: *mut GtkFileDialog,
        parent: *mut GtkWindow,
        cancellable: *mut GCancellable,
        callback: GAsyncReadyCallback,
        user_data: *mut c_void,
    );
    pub fn gtk_file_dialog_open_finish(
        dialog: *mut GtkFileDialog,
        result: *mut GAsyncResult,
        error: *mut *mut GError,
    ) -> *mut GFile;
    pub fn gtk_file_dialog_open_multiple(
        dialog: *mut GtkFileDialog,
        parent: *mut GtkWindow,
        cancellable: *mut GCancellable,
        callback: GAsyncReadyCallback,
        user_data: *mut c_void,
    );
    pub fn gtk_file_dialog_open_multiple_finish(
        dialog: *mut GtkFileDialog,
        result: *mut GAsyncResult,
        error: *mut *mut GError,
    ) -> *mut GListModel;
    pub fn gtk_file_dialog_select_folder(
        dialog: *mut GtkFileDialog,
        parent: *mut GtkWindow,
        cancellable: *mut GCancellable,
        callback: GAsyncReadyCallback,
        user_data: *mut c_void,
    );
    pub fn gtk_file_dialog_select_folder_finish(
        dialog: *mut GtkFileDialog,
        result: *mut GAsyncResult,
        error: *mut *mut GError,
    ) -> *mut GFile;
    pub fn gtk_file_dialog_save(
        dialog: *mut GtkFileDialog,
        parent: *mut GtkWindow,
        cancellable: *mut GCancellable,
        callback: GAsyncReadyCallback,
        user_data: *mut c_void,
    );
    pub fn gtk_file_dialog_save_finish(
        dialog: *mut GtkFileDialog,
        result: *mut GAsyncResult,
        error: *mut *mut GError,
    ) -> *mut GFile;
}

// Unused import suppressor
#[allow(dead_code)]
fn _keep_types() -> Option<(*mut GApplication, *mut GdkGLContext)> {
    None
}
