# Changelog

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
