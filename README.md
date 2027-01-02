[![Listed on Rustyard](https://rustyard.store/badge.svg)](https://rustyard.store/apps/lite-play/)
   __ _ _         ___ _             
  / /(_) |_ ___  / _ \ | __ _ _   _ 
 / / | | __/ _ \/ /_)/ |/ _` | | | |
/ /__| | ||  __/ ___/| | (_| | |_| |
\____/_|\__\___\/    |_|\__,_|\__, |
                              |___/ 
# LitePlay v4.9.9 -> Forget VLC

A lightweight, fast, feature-rich, and bloat-free VLC-like media player for **Linux & Windows**, built in **Rust** with **GTK4** and **libmpv**.

## Philosophy: Essentials Only, Zero Bloat

* **Zero external Rust crates** — pure `std` + direct FFI bindings to system `libmpv2` and `libgtk-4-1`
* **No duplicate bundled codecs** — uses system `libmpv2` / FFmpeg with hardware decoding (`hwdec=auto-safe`)
* **Removed bloat** — no telemetry, no update checks, no cloud feeds, no Lua extensions, no heavy skins engine, no transcoding wizard, no web server, no DLNA/UPnP/podcast directories
* **Snappy & tiny footprint** — `opt-level = 3` LTO stripped release binary with zero-allocation URL, extension, and natural-sort paths, plus compact native installers for Linux and Windows

## Features

* **Appearance & Typography**: **9 built-in themes** and **5 curated fonts** to customize the interface cleanly without external skin engines
* **Core playback**: Play/Pause, Stop, Previous, Next, accurate seek bar, elapsed/remaining time toggle, volume boost (0–150%), mute, playback speed (0.25x–4.0x), frame step forward/back, A-B loop
* **Video**: OpenGL rendering via `libmpv` render API (works on X11, Wayland, and Windows), fullscreen with auto-hiding controls & cursor, aspect ratio override (Auto, 16:9, 4:3, 21:9), 90° rotation, hardware decoding toggle, PNG screenshots (`~/Pictures/`)
* **Picture & sync adjustments**: Brightness, contrast, saturation, gamma, hue, audio delay, subtitle delay, subtitle scale, reset all
* **Audio & subtitles**: Dynamic embedded audio & subtitle track switching, external subtitle loading (`.srt`, `.ass`, `.ssa`, `.vtt`, `.sub`, `.idx`, `.sup`), fuzzy subtitle auto-loading
* **Playlists & streams**: Collapsible sidebar, multi-file open, recursive folder scan with natural sort, drag-and-drop, `.m3u` / `.m3u8` load & save, repeat (Off / All / One), shuffle, HTTP/HTTPS/RTSP/HLS/UDP network streams
* **Desktop integration**: Native `.desktop` launcher (Linux), MIME associations, vector icon, CLI arguments (`liteplay file1.mp4 ...`), idle/screensaver inhibit during playback

## Themes

LitePlay comes with **9 built-in themes**. 

| Obsidian | Chinar Frost | Granite Autumn |
| :---: | :---: | :---: |
| ![Obsidian](assets/obsidian.jpg) | ![Chinar Frost](assets/chinar-frost.jpg) | ![Granite Autumn](assets/granite-autumn.jpg) |
| **Kumrat Pine** | **Makran Ochre** | **Quds Olive** |
| ![Kumrat Pine](assets/kumrat-pine.jpg) | ![Makran Ochre](assets/makran-ochre.jpg) | ![Quds Olive](assets/quds-olive.jpg) |
| **Isfahan Turquoise** | **Diriyah Gold** | **Anatolian Crimson** |
| ![Isfahan Turquoise](assets/isfahan-turquoise.jpg) | ![Diriyah Gold](assets/diriyah-gold.jpg) | ![Anatolian Crimson](assets/anatolian-crimson.jpg) |

## Installing the `.deb`

```bash
sudo apt install ./liteplay_4.9.9_amd64.deb
```

Or with `dpkg`:

```bash
sudo dpkg -i liteplay_4.9.9_amd64.deb
sudo apt -f install
```

## Keyboard Shortcuts

| Key | Action |
|---|---|
| `Space` | Play / Pause |
| `F` / `F11` / Double-click | Toggle Fullscreen |
| `Esc` | Exit Fullscreen |
| `←` / `→` | Seek ±5s (`Shift`: ±1s, `Ctrl`: ±60s) |
| `↑` / `↓` / Scroll wheel | Volume ±5% (up to 150%) |
| `M` | Mute / Unmute |
| `[` / `]` / `Backspace` | Speed -0.25x / +0.25x / reset 1.0x |
| `.` / `,` | Frame step forward / back |
| `S` | Screenshot to `~/Pictures` |
| `V` / `C` | Toggle / Cycle Subtitles |
| `B` | Cycle Audio Track |
| `J` / `K` | Audio Delay ±100 ms |
| `G` / `H` | Subtitle Delay ±100 ms |
| `L` | Toggle A-B Loop |
| `R` / `Z` | Cycle Repeat / Toggle Shuffle |
| `N` / `Shift+P` (`PageDown` / `PageUp`) | Next / Previous item |
| `P` / `Ctrl+L` | Toggle Playlist sidebar |
| `Ctrl+O` / `Ctrl+Shift+O` | Open File(s) / Open Folder |
| `Ctrl+N` | Open Network Stream |
| `Q` / `Ctrl+Q` | Quit |

## Building from Source

```bash
./scripts/build_deb.sh
```

Requires `rustc`/`cargo` and the runtime libraries (`libmpv2`, `libgtk-4-1`, `libglib2.0-0t64`, `libegl1`, `libglx0`) — no `-dev` packages needed.

[![Listed on Rustyard](https://rustyard.store/badge.svg)](https://rustyard.store/apps/lite-play/)
