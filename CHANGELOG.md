# Changelog

## [5.1.3] - 2027-01-02

### Added & Changed
- **Flathub / Flatpak Packages (Lite + With Codecs)**: Added `flatpak/io.github.ahmad_ali_ak.LitePlay.yml`, `flatpak/io.github.ahmad_ali_ak.LitePlay.with-codecs.yml`, AppStream metadata (`flatpak/io.github.ahmad_ali_ak.LitePlay.metainfo.xml`), `scripts/build_flatpak.sh`, and a `build-flatpak` job in `.github/workflows/release.yml` using `org.gnome.Platform` 47 to build and upload both `LitePlay-<ver>-x86_64.flatpak` and `LitePlay-<ver>-with-codecs-x86_64.flatpak`.
- Bumped all Linux (`.deb`, `.AppImage`, Snap, Flatpak) and Windows (`.exe`, NSIS installer) targets to `v5.1.3`.

## [5.0.1] - 2027-01-02

### Added & Changed
- **About & Keyboard Shortcuts Parity (Linux)**: Updated the Linux About dialog to match the Windows layout — compact About card with **Shortcuts** button (opens a dedicated scrollable **Keyboard Shortcuts** modal with rounded key badges), **Check Updates** link button, and **Close** button while preserving all functionality including the **Auto-resume last video** toggle.
- **Snap Store Packages (Lite + With Codecs)**: Added `snap/snapcraft.yaml` (`liteplay`), `snap-with-codecs/snapcraft.yaml` (`liteplay-codecs`), `scripts/build_snap.sh`, and a `build-snap` job in `.github/workflows/release.yml` to build and upload both `LitePlay-<ver>-amd64.snap` and `LitePlay-<ver>-with-codecs-amd64.snap`.
- Bumped all Linux, Snap, and Windows targets to `v5.0.1`.

## [4.9.9] - 2027-01-02

### Fixed & Improved
- **Windows App Icon (Taskbar, Alt+Tab, Explorer, Open With, Installer)**: Added multi-resolution `windows/liteplay.ico` (16/24/32/48/64/128/256px) generated from `liteplay.png`, embedded PE icon & `VERSIONINFO` resources via `windows/liteplay.rc` and `windows/build.rs` (when `windres` is available), added runtime `WM_SETICON` loading with `CreateIconFromResourceEx` fallback on all Windows windows/dialogs, and registered `DefaultIcon` for Windows "Open With" media associations.
- **Author & GitHub Link in Installers (Linux + Windows)**: Updated `.deb` `DEBIAN/control` (`Maintainer`, `Homepage`, and `Description`) and Windows NSIS installer (`Welcome`, `Finish` clickable link, `BrandingText`, and Add/Remove Programs `Publisher`/`URLInfoAbout`/`HelpLink`) to display **Ahmed Ali (احمد)** and **https://github.com/Ahmad-Ali-AK/LitePlay**.
- Bumped all Linux and Windows targets to `v4.9.9`.

## [4.9.8] - 2027-01-02

### Improved
- **HD Anti-Aliased Windows Icons (GDI+) & Per-Monitor DPI Scaling**: Dynamically loaded `gdiplus.dll` for smooth anti-aliased vector rendering (`SmoothingModeAntiAlias`, round caps/joins, floating-point geometry) across all header, transport, utility, and playlist icons, rounded pills, seek/volume sliders, and play button. Enabled Per-Monitor v2 DPI awareness (`WM_DPICHANGED`) so UI scales crisply on high-DPI Windows displays.
- **Custom Themed About & Shortcuts Dialogs (Windows)**: Replaced native `MessageBoxW` dialogs with custom GDI+ themed card dialogs featuring app info, clickable GitHub link, interactive **Auto-resume last video** checkbox, **Shortcuts**, **Check Updates**, and rounded key-badge shortcuts view.
- **Windows NSIS Installers (Lite + With Codecs)**: Added `windows/installer.nsi` and updated `windows/build_win.sh` and `.github/workflows/release.yml` to build and attach both `LitePlay-<ver>-Setup-x64.exe` and `LitePlay-<ver>-with-codecs-Setup-x64.exe` alongside the standalone `.exe` binaries (with Start Menu/Desktop shortcuts, Add/Remove Programs uninstall entry, and "Open With" media associations).
- Bumped all Linux and Windows targets to `v4.9.8`.

## [4.9.7] - 2027-01-01

### Changed
- **Windows UI Overhaul (Parity with Linux `.deb`)**: Replaced the legacy Win32 menu bar and plain text-button bar with a custom-drawn frameless dark/themed header bar, double-buffered GDI vector icons, media info pill badge (`1080p • 30fps`), interactive seek bar with timestamps (click duration for remaining time), prominent circular Play/Pause button, Rewind/Forward/Prev/Next/Stop/Repeat/Shuffle, Subtitle toggle, Speed preset pill menu, A-B Loop pill, Screenshot, interactive Volume slider + percentage, Fullscreen auto-hide, themed Playlist sidebar with Add/Folder/Clear buttons, Network Stream URL dialog, Audio/Subtitle track switching, Aspect Ratio/Rotation/Picture EQ menus, all 9 heritage themes & 5 fonts, and persistent `%APPDATA%\LitePlay\config.ini` (including auto-resume on startup).
- **Unicode Fix on Windows**: Switched all Win32 calls to UTF-16 (`*W` APIs) to eliminate mojibake in window titles, filenames, and credits (Urdu/Arabic/emoji/dashes now render cleanly).
- Bumped all Linux and Windows targets to `v4.9.7`.

## [4.9.1] - 2026-12-30

### Fixed
- **Stop Button**: Clicking Stop now cleanly stops playback without popping up the welcome overlay or any banner.
- **Playlist Auto-Next & Repeat One**: Observed `libmpv` `eof-reached` property (since `keep-open=yes` suppresses `MPV_EVENT_END_FILE` on natural EOF) so playlist items automatically advance to the next video when finished and **Repeat One** restarts cleanly.
- **Shuffle & Repeat (Linux + Windows)**: Persisted `repeat` and `shuffle` states in `config.ini` on Linux with active highlight styling, and implemented **Repeat (Off/All/One)**, **Shuffle**, and **auto-next on EOF** in the Windows frontend (`R` / `Z` hotkeys, menu items, and control bar buttons).

### Changed
- **Release Builds (`.deb`, `.AppImage`, `.exe` — no Windows `.zip`)**: Updated `.github/workflows/release.yml` and build scripts to output both **non-bundled** and **bundled-codecs** variants for all three formats (`liteplay_<ver>_amd64.deb`, `liteplay_<ver>_with-codecs_amd64.deb`, `LitePlay-<ver>-x86_64.AppImage`, `LitePlay-<ver>-with-codecs-x86_64.AppImage`, `LitePlay-<ver>-x64.exe`, `LitePlay-<ver>-with-codecs-x64.exe`).
- Bumped all Linux and Windows targets to `v4.9.1`.

## [4.8.3] - 2026-12-29

### Fixed
- **Fullscreen Auto-Hide Controls**: Fixed synthetic GTK4 `motion` events with unchanged `(x, y)` coordinates resetting the auto-hide timer, ensured controls hide reliably after 2.4s of real pointer inactivity (checking all open popovers), and reset `control_bar` vertical alignment when exiting fullscreen.

### Changed
- **GitHub Actions Release Workflow**: Updated `.github/workflows/release.yml` so pushing a `v*` tag automatically builds and attaches both Linux `.deb` packages (`lite` and `with-codecs`), both `.AppImage` packages, the Windows `liteplay.exe` & portable `.zip`, and the `.tar.gz` archive.
- Bumped all Linux and Windows targets to `v4.8.3`.

## [4.7.0] - 2026-12-29

### Added
- **Dual Linux Release Variants**:
  - **Lite (`< 1 MB` `.deb`)**: `liteplay_4.7.0_amd64.deb` & `LitePlay-4.7.0-x86_64.AppImage` using system `libmpv2` for minimal download size.
  - **With Bundled Codecs**: `liteplay_4.7.0_with-codecs_amd64.deb` & `LitePlay-4.7.0-with-codecs-x86_64.AppImage` with embedded `libmpv` and FFmpeg codec libraries so no separate codec installation is required.
- Bumped all Linux and Windows targets to `v4.7.0`.

## [4.6.0] - 2026-12-29

### Added
- **Auto-resume on startup**: Added an *Auto-resume last video when opening app* toggle in the **About** dialog (persisted in `config.ini`). When enabled, launching LitePlay without arguments automatically resumes your last played media at its saved timestamp.
- **5 Built-in Fonts**: Added **System Sans**, **DejaVu Sans**, **Liberation Sans**, **Editorial Serif**, and **Noto Mono** in the **Themes & Fonts** menu with live CSS switching and persistence.
- **Bundled Codecs**: Embedded `libmpv` and FFmpeg codec libraries (`libavcodec`, `libavformat`, `libavutil`, `libswscale`, `libswresample`, `libass`, `libx264`, `libx265`, `libvpx`, `libdav1d`, `libaom`, `libopus`, `librav1e`, etc.) directly inside the `.deb` (`/usr/lib/liteplay`) and `.AppImage` (`usr/lib`) packages so no separate codec installation is required on Linux.

### Changed
- **Compact 2-Column Themes & Fonts Popover**: Arranged the 9 themes and 5 fonts into a compact 2-column grid for faster selection.
- **Bumped all targets** (`.deb`, `.AppImage`, Windows `.exe` / `.zip`) to `v4.6.0`.

## [4.2.0] - 2026-12-29

### Changed
- Compacted the Themes popover to show theme names cleanly.
- Expanded the header bar video title label to use available space with middle-ellipsizing without overlapping buttons.
- Bumped Linux and Windows builds to `v4.2.0`.

## [4.1.0] - 2026-12-28

### Added
- Dedicated **Themes** button and **About** dialog in the header bar, including full keyboard shortcuts reference, repository link (`https://github.com/Ahmad-Ali-AK/LitePlay`), and `احمد — Made with Love 🇵🇰`.
- Restored all 9 heritage themes: **Black Obsidian**, **Chinar Frost**, **Granite Autumn**, **Kumrat Pine**, **Makran Ochre**, **Quds Olive**, **Isfahan Turquoise**, **Diriyah Gold**, and **Anatolian Crimson**.

### Fixed
- Fixed Play/Pause button icon desync on media load and idle state.
- Enabled shrinking the playlist sidebar freely via `GtkPaned` and scrollable compact toolbar.
- Optimized resource usage (`libmpv` demuxer cache tuned to `32MiB` / `8MiB`, auto-hide timer `600ms`).
- Removed Android-related files.
