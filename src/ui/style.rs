pub const APP_CSS: &str = r#"
window, window.background {
    background-color: #0f1014;
    color: #e9ecf2;
}

headerbar {
    background: #16171d;
    border-bottom: 1px solid #242731;
    min-height: 42px;
    box-shadow: none;
}

headerbar button {
    background: transparent;
    border: none;
    border-radius: 7px;
    color: #d6dae4;
    padding: 4px 8px;
}

headerbar button:hover {
    background: #252834;
    color: #ffffff;
}

headerbar button:checked {
    background: rgba(255, 122, 26, 0.22);
    color: #ff9a47;
}

.header-title {
    font-size: 13px;
    font-weight: 600;
    color: #eef1f6;
}

.media-badge {
    font-size: 10px;
    font-weight: 700;
    color: #ffaa66;
    background: rgba(255, 122, 26, 0.14);
    border: 1px solid rgba(255, 122, 26, 0.30);
    border-radius: 99px;
    padding: 1px 8px;
}

.video-stage {
    background-color: #000000;
}

.toast-pill {
    background: rgba(18, 19, 25, 0.88);
    border: 1px solid rgba(255, 255, 255, 0.12);
    border-radius: 99px;
    padding: 6px 16px;
    font-size: 12px;
    font-weight: 600;
    color: #f4f6fa;
}

.toast-error {
    background: rgba(92, 24, 24, 0.92);
    border-color: rgba(255, 96, 96, 0.45);
    color: #ffdfdf;
}

.resume-banner {
    background: rgba(20, 22, 29, 0.94);
    border: 1px solid rgba(255, 122, 26, 0.42);
    border-radius: 12px;
    padding: 8px 14px;
}

.resume-label {
    font-size: 13px;
    font-weight: 600;
    color: #f2f4f8;
}

.welcome-box {
    background: rgba(17, 18, 24, 0.82);
    border: 1px solid #282b36;
    border-radius: 18px;
    padding: 28px 34px;
}

.welcome-title {
    font-size: 22px;
    font-weight: 700;
    color: #f5f7fa;
}

.welcome-sub {
    font-size: 12px;
    color: #9ba3b4;
}

.recent-header {
    font-size: 10px;
    font-weight: 700;
    color: #7c8599;
    margin-top: 8px;
}

.recent-chip {
    background: #1c1e27;
    color: #dce1ec;
    border: 1px solid #2b2f3d;
    border-radius: 8px;
    padding: 5px 10px;
    font-size: 12px;
}

.recent-chip:hover {
    background: #252834;
    border-color: #ff7a1a;
    color: #ffffff;
}

.accent-btn {
    background: linear-gradient(135deg, #ff881c, #e85d00);
    color: #ffffff;
    border: none;
    border-radius: 8px;
    padding: 7px 16px;
    font-weight: 600;
}

.accent-btn:hover {
    background: linear-gradient(135deg, #ff993b, #ff6c0d);
}

.accent-btn-sm {
    background: #ff7a1a;
    color: #ffffff;
    border: none;
    border-radius: 7px;
    padding: 4px 12px;
    font-size: 12px;
    font-weight: 600;
}

.accent-btn-sm:hover {
    background: #ff8f3a;
}

.ghost-btn {
    background: #20222c;
    color: #e1e5ed;
    border: 1px solid #303443;
    border-radius: 8px;
    padding: 7px 14px;
    font-weight: 500;
}

.ghost-btn:hover {
    background: #2a2d3a;
}

.ghost-btn-sm {
    background: #232632;
    color: #d7dce6;
    border: 1px solid #323646;
    border-radius: 7px;
    padding: 4px 10px;
    font-size: 12px;
}

.ghost-btn-sm:hover {
    background: #2d3140;
}

.control-bar {
    background: #16171d;
    border-top: 1px solid #242731;
    padding: 6px 14px 10px 14px;
}

.control-bar-fullscreen {
    background: linear-gradient(to top, rgba(10, 11, 14, 0.94), rgba(10, 11, 14, 0.76));
    border: 1px solid rgba(255, 255, 255, 0.08);
    border-radius: 14px;
    margin: 0 20px 16px 20px;
    padding: 8px 16px 10px 16px;
}

.ctrl-btn {
    background: transparent;
    border: none;
    border-radius: 7px;
    color: #dfe3eb;
    min-width: 30px;
    min-height: 28px;
    padding: 2px 6px;
}

.ctrl-btn:hover {
    background: #282b37;
    color: #ffffff;
}

.ctrl-btn:checked, .ctrl-active {
    background: rgba(255, 122, 26, 0.22);
    color: #ff9a47;
}

.play-btn {
    background: #ff7a1a;
    color: #ffffff;
    border: none;
    border-radius: 50%;
    min-width: 36px;
    min-height: 36px;
    padding: 0;
}

.play-btn:hover {
    background: #ff913f;
}

.pill-btn {
    background: #22242e;
    color: #e4e7ee;
    border: 1px solid #303444;
    border-radius: 6px;
    font-size: 11px;
    font-weight: 700;
    padding: 2px 8px;
    min-height: 26px;
}

.pill-btn:hover {
    background: #2d303d;
    border-color: #ff7a1a;
}

.pill-btn-active {
    background: rgba(255, 122, 26, 0.22);
    color: #ff9a47;
    border-color: rgba(255, 122, 26, 0.55);
}

.time-label {
    font-family: monospace;
    font-size: 12px;
    color: #c2c9d6;
    min-width: 52px;
}

.vol-label {
    font-family: monospace;
    font-size: 11px;
    color: #aeb6c7;
    min-width: 36px;
}

.vol-label-boost {
    color: #ff9e4a;
    font-weight: 700;
}

.time-btn {
    background: transparent;
    border: none;
    padding: 0 4px;
    min-height: 20px;
    color: #c2c9d6;
    font-family: monospace;
    font-size: 12px;
}

.time-btn:hover {
    color: #ffffff;
}

scale.seek-scale trough {
    min-height: 5px;
    border-radius: 3px;
    background: #2e3240;
}

scale.seek-scale:hover trough {
    min-height: 7px;
}

scale.seek-scale highlight {
    min-height: 5px;
    border-radius: 3px;
    background: #ff7a1a;
}

scale.seek-scale:hover highlight {
    min-height: 7px;
}

scale.seek-scale slider {
    min-width: 13px;
    min-height: 13px;
    border-radius: 50%;
    background: #ffffff;
    border: 2px solid #ff7a1a;
    margin: -4px 0;
}

scale.vol-scale trough {
    min-height: 4px;
    border-radius: 2px;
    background: #2e3240;
}

scale.vol-scale highlight {
    min-height: 4px;
    border-radius: 2px;
    background: #ff8c38;
}

scale.vol-scale slider {
    min-width: 11px;
    min-height: 11px;
    border-radius: 50%;
    background: #f2f4f8;
    margin: -4px 0;
}

.playlist-panel {
    background: #14151b;
    border-left: 1px solid #242731;
}

.playlist-header {
    padding: 6px 8px 4px 8px;
    border-bottom: 1px solid #22252f;
}

.playlist-title {
    font-size: 13px;
    font-weight: 700;
    color: #eceff5;
}

entry.playlist-search {
    background: #1c1e26;
    border: 1px solid #2b2f3d;
    border-radius: 7px;
    color: #e8ecf3;
    min-height: 28px;
    padding: 0 8px;
    font-size: 12px;
}

.playlist-list {
    background: transparent;
}

.playlist-list row {
    padding: 6px 10px;
    border-radius: 6px;
    margin: 2px 6px;
    color: #cfd5e1;
}

.playlist-list row:hover {
    background: #21232d;
}

.playlist-list row:selected {
    background: rgba(255, 122, 26, 0.22);
    color: #ffffff;
}

.playlist-row-active {
    color: #ff9a47;
    font-weight: 600;
}

popover > contents {
    background: #191a22;
    border: 1px solid #2c303d;
    border-radius: 10px;
    padding: 6px;
    color: #e6e9f0;
}

.menu-item {
    background: transparent;
    border: none;
    border-radius: 6px;
    color: #e2e6ee;
    padding: 5px 10px;
    font-size: 13px;
    min-height: 26px;
}

.menu-item:hover {
    background: #272a36;
    color: #ffffff;
}

.menu-item-active {
    color: #ff9a47;
    font-weight: 600;
}

.menu-section {
    font-size: 10px;
    font-weight: 700;
    color: #7e879c;
    padding: 6px 10px 2px 10px;
}

.dialog-card {
    background: #16171e;
    padding: 16px 18px;
}

.info-key {
    font-size: 12px;
    color: #8f98ab;
}

.info-val {
    font-size: 12px;
    font-weight: 600;
    color: #edf0f5;
}

.shortcut-key {
    font-family: monospace;
    font-size: 12px;
    background: #252834;
    border: 1px solid #35394a;
    border-radius: 5px;
    padding: 2px 7px;
    color: #ff9e52;
}

paned > separator {
    background: #242630;
    min-width: 5px;
    transition: background 120ms ease;
}

paned > separator:hover {
    background: #ff7a1a;
}

.playlist-toolbar-btn {
    background: transparent;
    border: none;
    border-radius: 6px;
    color: #dfe3eb;
    min-width: 24px;
    min-height: 24px;
    padding: 2px 4px;
}

.playlist-toolbar-btn:hover {
    background: #282b37;
    color: #ffffff;
}
"#;

pub struct Theme {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub bg: &'static str,
    pub surface: &'static str,
    pub panel: &'static str,
    pub border: &'static str,
    pub hover: &'static str,
    pub text: &'static str,
    pub muted: &'static str,
    pub accent: &'static str,
    pub accent_fg: &'static str,
    pub accent_soft: &'static str,
}

pub const THEMES: &[Theme] = &[
    Theme {
        id: "obsidian",
        name: "Black Obsidian",
        description: "Pure OLED/charcoal black with crisp silver-white accents",
        bg: "#000000",
        surface: "#0a0a0c",
        panel: "#060608",
        border: "#1f2126",
        hover: "#181a20",
        text: "#f0f2f5",
        muted: "#9ca3af",
        accent: "#e5e7eb",
        accent_fg: "#0a0a0c",
        accent_soft: "rgba(229, 231, 235, 0.16)",
    },
    Theme {
        id: "chinar-frost",
        name: "Chinar Frost",
        description: "Icy white winter slate paired with deep chinar crimson",
        bg: "#eef2f6",
        surface: "#f8fafc",
        panel: "#e6ecf2",
        border: "#cbd5e1",
        hover: "#dce4ee",
        text: "#18212f",
        muted: "#526074",
        accent: "#b81d38",
        accent_fg: "#ffffff",
        accent_soft: "rgba(184, 29, 56, 0.15)",
    },
    Theme {
        id: "granite-autumn",
        name: "Granite Autumn",
        description: "Cool granite grey with golden poplar and rust accents",
        bg: "#16191e",
        surface: "#1f232a",
        panel: "#1a1e24",
        border: "#2f3540",
        hover: "#2a303a",
        text: "#e9edf2",
        muted: "#98a2b3",
        accent: "#d98a2b",
        accent_fg: "#16191e",
        accent_soft: "rgba(217, 138, 43, 0.22)",
    },
    Theme {
        id: "kumrat-pine",
        name: "Kumrat Pine",
        description: "Deep deodar forest green with soft glacial-mist highlights",
        bg: "#0b1511",
        surface: "#11201a",
        panel: "#0e1a15",
        border: "#1f372d",
        hover: "#192d25",
        text: "#e3f0eb",
        muted: "#8fb3a5",
        accent: "#6ec4a7",
        accent_fg: "#0b1511",
        accent_soft: "rgba(110, 196, 167, 0.20)",
    },
    Theme {
        id: "makran-ochre",
        name: "Makran Ochre",
        description: "Sun-baked terracotta/sandstone with coastal twilight teal",
        bg: "#1b120f",
        surface: "#261a15",
        panel: "#201511",
        border: "#3d2a22",
        hover: "#33221c",
        text: "#f3e7de",
        muted: "#b89f90",
        accent: "#2d9d9a",
        accent_fg: "#ffffff",
        accent_soft: "rgba(45, 157, 154, 0.22)",
    },
    Theme {
        id: "quds-olive",
        name: "Quds Olive",
        description: "Olive leaf green, warm limestone, charcoal, and poppy crimson",
        bg: "#141712",
        surface: "#1e221a",
        panel: "#191c16",
        border: "#31372a",
        hover: "#272d21",
        text: "#ece8da",
        muted: "#a4aa96",
        accent: "#7d944d",
        accent_fg: "#ffffff",
        accent_soft: "rgba(200, 50, 50, 0.20)",
    },
    Theme {
        id: "isfahan-turquoise",
        name: "Isfahan Turquoise",
        description: "Glazed turquoise/cobalt tile with subtle saffron-gold warmth",
        bg: "#0b1722",
        surface: "#122333",
        panel: "#0e1d2b",
        border: "#1f3a52",
        hover: "#183044",
        text: "#e8f2f7",
        muted: "#8ab0c4",
        accent: "#1bb3b8",
        accent_fg: "#07131a",
        accent_soft: "rgba(27, 179, 184, 0.22)",
    },
    Theme {
        id: "diriyah-gold",
        name: "Diriyah Gold",
        description: "Warm mud-brick sandstone & gold",
        bg: "#18130d",
        surface: "#231c13",
        panel: "#1d1710",
        border: "#3c3020",
        hover: "#302619",
        text: "#f4ecdc",
        muted: "#b5a489",
        accent: "#d4a24c",
        accent_fg: "#18130d",
        accent_soft: "rgba(212, 162, 76, 0.22)",
    },
    Theme {
        id: "anatolian-crimson",
        name: "Anatolian Crimson",
        description: "Flag crimson & slate",
        bg: "#13151a",
        surface: "#1c2028",
        panel: "#171a21",
        border: "#2f3442",
        hover: "#262b36",
        text: "#eef0f4",
        muted: "#9aa2b3",
        accent: "#d62839",
        accent_fg: "#ffffff",
        accent_soft: "rgba(214, 40, 57, 0.22)",
    },
];

pub struct FontPreset {
    pub id: &'static str,
    pub name: &'static str,
    pub family: &'static str,
}

pub const FONTS: &[FontPreset] = &[
    FontPreset {
        id: "default",
        name: "System Sans",
        family: "\"Noto Sans\", \"Ubuntu\", \"Segoe UI\", sans-serif",
    },
    FontPreset {
        id: "dejavu",
        name: "DejaVu Sans",
        family: "\"DejaVu Sans\", \"Liberation Sans\", sans-serif",
    },
    FontPreset {
        id: "liberation",
        name: "Liberation Sans",
        family: "\"Liberation Sans\", \"Arial\", sans-serif",
    },
    FontPreset {
        id: "serif",
        name: "Editorial Serif",
        family: "\"Liberation Serif\", \"Noto Serif\", \"Georgia\", serif",
    },
    FontPreset {
        id: "mono",
        name: "Noto Mono",
        family: "\"Noto Mono\", \"DejaVu Sans Mono\", monospace",
    },
];

pub fn find_font(id: &str) -> &'static FontPreset {
    FONTS
        .iter()
        .find(|f| f.id == id)
        .unwrap_or(&FONTS[0])
}

pub fn find_theme(id: &str) -> &'static Theme {
    THEMES
        .iter()
        .find(|t| t.id == id)
        .unwrap_or(&THEMES[0])
}

pub fn build_theme_css(t: &Theme, f: &FontPreset) -> String {
    format!(
        r#"
window, window.background {{
    background-color: {bg};
    color: {text};
    font-family: {font_family};
}}
headerbar {{
    background: {surface};
    border-bottom: 1px solid {border};
    color: {text};
}}
headerbar button {{
    color: {text};
}}
headerbar button:hover {{
    background: {hover};
    color: {text};
}}
headerbar button:checked {{
    background: {accent_soft};
    color: {accent};
}}
.header-title, .playlist-title, .resume-label, .welcome-title, .info-val {{
    color: {text};
}}
.welcome-sub, .info-key, .time-label, .vol-label, .time-btn, .menu-section, .recent-header {{
    color: {muted};
}}
.media-badge {{
    color: {accent};
    background: {accent_soft};
    border-color: {accent};
}}
.welcome-box, .resume-banner, .dialog-card, popover > contents {{
    background: {surface};
    border-color: {border};
    color: {text};
}}
.recent-chip, .ghost-btn, .ghost-btn-sm, .pill-btn, entry.playlist-search {{
    background: {panel};
    border-color: {border};
    color: {text};
}}
.recent-chip:hover, .ghost-btn:hover, .ghost-btn-sm:hover, .pill-btn:hover {{
    background: {hover};
    border-color: {accent};
    color: {text};
}}
.control-bar {{
    background: {surface};
    border-top: 1px solid {border};
}}
.ctrl-btn, .playlist-toolbar-btn, .menu-item {{
    color: {text};
}}
.ctrl-btn:hover, .playlist-toolbar-btn:hover, .menu-item:hover {{
    background: {hover};
    color: {text};
}}
.ctrl-btn:checked, .ctrl-active, .pill-btn-active, .menu-item-active, .playlist-row-active {{
    background: {accent_soft};
    color: {accent};
    border-color: {accent};
}}
.play-btn, .accent-btn, .accent-btn-sm {{
    background: {accent};
    color: {accent_fg};
}}
.play-btn:hover, .accent-btn:hover, .accent-btn-sm:hover {{
    background: {accent};
    opacity: 0.9;
}}
scale.seek-scale highlight, scale.vol-scale highlight {{
    background: {accent};
}}
scale.seek-scale slider {{
    border-color: {accent};
}}
scale.seek-scale trough, scale.vol-scale trough {{
    background: {border};
}}
.playlist-panel {{
    background: {panel};
    border-left: 1px solid {border};
}}
.playlist-header {{
    border-bottom: 1px solid {border};
}}
.playlist-list row {{
    color: {text};
}}
.playlist-list row:hover {{
    background: {hover};
}}
.playlist-list row:selected {{
    background: {accent_soft};
    color: {text};
}}
.shortcut-key {{
    background: {hover};
    border-color: {border};
    color: {accent};
}}
paned > separator {{
    background: {border};
}}
paned > separator:hover {{
    background: {accent};
}}
"#,
        bg = t.bg,
        surface = t.surface,
        panel = t.panel,
        border = t.border,
        hover = t.hover,
        text = t.text,
        muted = t.muted,
        accent = t.accent,
        accent_fg = t.accent_fg,
        accent_soft = t.accent_soft,
        font_family = f.family,
    )
}
