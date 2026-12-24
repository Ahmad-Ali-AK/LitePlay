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
    padding: 8px 10px 6px 10px;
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
    min-width: 2px;
}
"#;
