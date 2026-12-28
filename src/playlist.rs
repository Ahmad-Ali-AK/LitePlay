use std::cmp::Ordering;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub const MEDIA_EXTENSIONS: &[&str] = &[
    // Video
    "mp4", "mkv", "avi", "mov", "wmv", "flv", "webm", "m4v", "mpg", "mpeg", "m2ts", "mts", "ts",
    "vob", "ogv", "3gp", "3g2", "asf", "rm", "rmvb", "divx", "f4v", "mxf", "dv",
    // Audio
    "mp3", "flac", "wav", "ogg", "opus", "m4a", "aac", "wma", "ape", "alac", "aiff", "aif",
    "ac3", "dts", "mka", "wv", "mpc", "amr", "mid", "midi",
];

pub const SUBTITLE_EXTENSIONS: &[&str] = &["srt", "ass", "ssa", "vtt", "sub", "idx", "sup"];

pub const PLAYLIST_EXTENSIONS: &[&str] = &["m3u", "m3u8"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RepeatMode {
    Off,
    All,
    One,
}

impl RepeatMode {
    pub fn next(self) -> Self {
        match self {
            RepeatMode::Off => RepeatMode::All,
            RepeatMode::All => RepeatMode::One,
            RepeatMode::One => RepeatMode::Off,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            RepeatMode::Off => "Off",
            RepeatMode::All => "All",
            RepeatMode::One => "One",
        }
    }

    pub fn icon_name(self) -> &'static str {
        match self {
            RepeatMode::Off => "media-playlist-consecutive-symbolic",
            RepeatMode::All => "media-playlist-repeat-symbolic",
            RepeatMode::One => "media-playlist-repeat-song-symbolic",
        }
    }
}

#[derive(Debug, Clone)]
pub struct PlaylistItem {
    pub target: String, // file path or URL
    pub title: String,  // display name
}

impl PlaylistItem {
    pub fn from_target(target: String) -> Self {
        let title = display_name(&target);
        Self { target, title }
    }

    pub fn with_title(target: String, title: Option<String>) -> Self {
        let title = title
            .map(|t| t.trim().to_string())
            .filter(|t| !t.is_empty())
            .unwrap_or_else(|| display_name(&target));
        Self { target, title }
    }
}

pub fn display_name(target: &str) -> String {
    if is_url(target) {
        let trimmed = target.split('?').next().unwrap_or(target);
        if let Some(last) = trimmed.rsplit('/').next() {
            if !last.is_empty() {
                return last.to_string();
            }
        }
        return target.to_string();
    }
    Path::new(target)
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| target.to_string())
}

#[inline]
fn starts_with_ignore_ascii_case(s: &str, prefix: &str) -> bool {
    s.len() >= prefix.len()
        && s.as_bytes()[..prefix.len()].eq_ignore_ascii_case(prefix.as_bytes())
}

pub fn is_url(s: &str) -> bool {
    starts_with_ignore_ascii_case(s, "http://")
        || starts_with_ignore_ascii_case(s, "https://")
        || starts_with_ignore_ascii_case(s, "rtsp://")
        || starts_with_ignore_ascii_case(s, "rtmp://")
        || starts_with_ignore_ascii_case(s, "udp://")
        || starts_with_ignore_ascii_case(s, "rtp://")
        || starts_with_ignore_ascii_case(s, "mms://")
        || starts_with_ignore_ascii_case(s, "dvd://")
        || starts_with_ignore_ascii_case(s, "bd://")
}

#[inline]
fn has_extension(path: &Path, exts: &[&str]) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| exts.iter().any(|ext| ext.eq_ignore_ascii_case(e)))
        .unwrap_or(false)
}

pub fn is_media_file(path: &Path) -> bool {
    has_extension(path, MEDIA_EXTENSIONS)
}

pub fn is_subtitle_file(path: &Path) -> bool {
    has_extension(path, SUBTITLE_EXTENSIONS)
}

pub fn is_playlist_file(path: &Path) -> bool {
    has_extension(path, PLAYLIST_EXTENSIONS)
}

/// Natural (human) case-insensitive comparison: "ep2.mkv" < "ep10.mkv".
pub fn natural_cmp(a: &str, b: &str) -> Ordering {
    let ab = a.as_bytes();
    let bb = b.as_bytes();
    let mut ai = 0;
    let mut bi = 0;

    while ai < ab.len() && bi < bb.len() {
        let ac = ab[ai];
        let bc = bb[bi];
        if ac.is_ascii_digit() && bc.is_ascii_digit() {
            let a_start = ai;
            while ai < ab.len() && ab[ai].is_ascii_digit() {
                ai += 1;
            }
            let b_start = bi;
            while bi < bb.len() && bb[bi].is_ascii_digit() {
                bi += 1;
            }
            let a_slice = &ab[a_start..ai];
            let b_slice = &bb[b_start..bi];
            let a_trim = &a_slice[a_slice.iter().position(|&c| c != b'0').unwrap_or(a_slice.len())..];
            let b_trim = &b_slice[b_slice.iter().position(|&c| c != b'0').unwrap_or(b_slice.len())..];
            let ord = a_trim
                .len()
                .cmp(&b_trim.len())
                .then_with(|| a_trim.cmp(b_trim))
                .then_with(|| a_slice.len().cmp(&b_slice.len()));
            if ord != Ordering::Equal {
                return ord;
            }
        } else if ac.is_ascii() && bc.is_ascii() {
            let ord = ac.to_ascii_lowercase().cmp(&bc.to_ascii_lowercase());
            if ord != Ordering::Equal {
                return ord;
            }
            ai += 1;
            bi += 1;
        } else {
            let a_ch = a[ai..].chars().next().unwrap();
            let b_ch = b[bi..].chars().next().unwrap();
            let ord = a_ch.to_lowercase().cmp(b_ch.to_lowercase());
            if ord != Ordering::Equal {
                return ord;
            }
            ai += a_ch.len_utf8();
            bi += b_ch.len_utf8();
        }
    }
    ab.len().cmp(&bb.len())
}

pub fn collect_media_in_dir(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut paths: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    paths.sort_by(|a, b| {
        let an = a.file_name().unwrap_or_default().to_string_lossy();
        let bn = b.file_name().unwrap_or_default().to_string_lossy();
        natural_cmp(&an, &bn)
    });
    for p in paths {
        if p.is_dir() {
            if out.len() < 5000 {
                collect_media_in_dir(&p, out);
            }
        } else if is_media_file(&p) {
            out.push(p);
        }
    }
}

pub fn parse_m3u(path: &Path) -> Result<Vec<PlaylistItem>, String> {
    let content = fs::read_to_string(path).map_err(|e| format!("Failed to read playlist: {e}"))?;
    let base_dir = path.parent().unwrap_or_else(|| Path::new("."));
    let mut items = Vec::new();
    let mut pending_title: Option<String> = None;

    for raw_line in content.lines() {
        let line = raw_line.trim().trim_start_matches('\u{feff}');
        if line.is_empty() {
            continue;
        }
        if let Some(rest) = line.strip_prefix("#EXTINF:") {
            pending_title = rest.split_once(',').map(|(_, t)| t.trim().to_string());
            continue;
        }
        if line.starts_with('#') {
            continue;
        }
        let target = if is_url(line) {
            line.to_string()
        } else {
            let p = PathBuf::from(line);
            if p.is_absolute() {
                p.to_string_lossy().into_owned()
            } else {
                base_dir.join(p).to_string_lossy().into_owned()
            }
        };
        items.push(PlaylistItem::with_title(target, pending_title.take()));
    }
    Ok(items)
}

pub fn write_m3u(path: &Path, items: &[PlaylistItem]) -> Result<(), String> {
    let mut out = String::from("#EXTM3U\n");
    for item in items {
        out.push_str(&format!("#EXTINF:-1,{}\n{}\n", item.title, item.target));
    }
    fs::write(path, out).map_err(|e| format!("Failed to save playlist: {e}"))
}

pub struct Playlist {
    pub items: Vec<PlaylistItem>,
    pub current: Option<usize>,
    pub repeat: RepeatMode,
    pub shuffle: bool,
    rng_state: u64,
}

impl Playlist {
    pub fn new() -> Self {
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9e37_79b9_7f4a_7c15);
        Self {
            items: Vec::new(),
            current: None,
            repeat: RepeatMode::Off,
            shuffle: false,
            rng_state: seed ^ 0xa5a5_5a5a_f0f0_0f0f,
        }
    }

    fn next_rand(&mut self, max: usize) -> usize {
        if max <= 1 {
            return 0;
        }
        // xorshift64*
        let mut x = self.rng_state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.rng_state = x;
        let val = x.wrapping_mul(0x2545_f491_4f6c_dd1d);
        (val as usize) % max
    }

    pub fn add_target(&mut self, target: String) -> usize {
        self.items.push(PlaylistItem::from_target(target));
        self.items.len() - 1
    }

    pub fn add_item(&mut self, item: PlaylistItem) -> usize {
        self.items.push(item);
        self.items.len() - 1
    }

    pub fn clear(&mut self) {
        self.items.clear();
        self.current = None;
    }

    pub fn remove(&mut self, idx: usize) -> Option<PlaylistItem> {
        if idx >= self.items.len() {
            return None;
        }
        let removed = self.items.remove(idx);
        self.current = match self.current {
            Some(_c) if self.items.is_empty() => None,
            Some(c) if c == idx => Some(idx.min(self.items.len() - 1)),
            Some(c) if c > idx => Some(c - 1),
            other => other,
        };
        Some(removed)
    }

    pub fn move_up(&mut self, idx: usize) -> Option<usize> {
        if idx == 0 || idx >= self.items.len() {
            return None;
        }
        self.items.swap(idx - 1, idx);
        if self.current == Some(idx) {
            self.current = Some(idx - 1);
        } else if self.current == Some(idx - 1) {
            self.current = Some(idx);
        }
        Some(idx - 1)
    }

    pub fn move_down(&mut self, idx: usize) -> Option<usize> {
        if idx + 1 >= self.items.len() {
            return None;
        }
        self.items.swap(idx, idx + 1);
        if self.current == Some(idx) {
            self.current = Some(idx + 1);
        } else if self.current == Some(idx + 1) {
            self.current = Some(idx);
        }
        Some(idx + 1)
    }

    pub fn sort_alpha(&mut self) {
        let cur_target = self.current_item().map(|i| i.target.clone());
        self.items.sort_by(|a, b| natural_cmp(&a.title, &b.title));
        if let Some(t) = cur_target {
            self.current = self.items.iter().position(|i| i.target == t);
        }
    }

    pub fn reverse(&mut self) {
        let cur_target = self.current_item().map(|i| i.target.clone());
        self.items.reverse();
        if let Some(t) = cur_target {
            self.current = self.items.iter().position(|i| i.target == t);
        }
    }

    pub fn remove_missing(&mut self) -> usize {
        let cur_target = self.current_item().map(|i| i.target.clone());
        let before = self.items.len();
        self.items
            .retain(|item| is_url(&item.target) || Path::new(&item.target).exists());
        let removed = before.saturating_sub(self.items.len());
        self.current = cur_target.and_then(|t| self.items.iter().position(|i| i.target == t));
        removed
    }

    pub fn filtered_indices(&self, query: &str) -> Vec<usize> {
        let q = query.trim().to_ascii_lowercase();
        if q.is_empty() {
            return (0..self.items.len()).collect();
        }
        self.items
            .iter()
            .enumerate()
            .filter(|(_, item)| item.title.to_ascii_lowercase().contains(&q))
            .map(|(i, _)| i)
            .collect()
    }

    pub fn current_item(&self) -> Option<&PlaylistItem> {
        self.current.and_then(|i| self.items.get(i))
    }

    /// Computes next index on natural EOF (respects RepeatMode::One).
    pub fn next_on_eof(&mut self) -> Option<usize> {
        if self.items.is_empty() {
            return None;
        }
        if self.repeat == RepeatMode::One {
            return self.current;
        }
        if self.shuffle && self.items.len() > 1 {
            let cur = self.current.unwrap_or(0);
            let mut next = self.next_rand(self.items.len());
            if next == cur {
                next = (next + 1) % self.items.len();
            }
            self.current = Some(next);
            return Some(next);
        }
        match self.current {
            Some(i) if i + 1 < self.items.len() => {
                self.current = Some(i + 1);
                Some(i + 1)
            }
            Some(_) if self.repeat == RepeatMode::All => {
                self.current = Some(0);
                Some(0)
            }
            None => {
                self.current = Some(0);
                Some(0)
            }
            _ => None,
        }
    }

    /// Explicit "Next" button press.
    pub fn next_manual(&mut self) -> Option<usize> {
        if self.items.is_empty() {
            return None;
        }
        if self.shuffle && self.items.len() > 1 {
            let cur = self.current.unwrap_or(0);
            let mut next = self.next_rand(self.items.len());
            if next == cur {
                next = (next + 1) % self.items.len();
            }
            self.current = Some(next);
            return Some(next);
        }
        let next = match self.current {
            Some(i) if i + 1 < self.items.len() => i + 1,
            _ => 0,
        };
        self.current = Some(next);
        Some(next)
    }

    /// Explicit "Previous" button press.
    pub fn prev_manual(&mut self) -> Option<usize> {
        if self.items.is_empty() {
            return None;
        }
        let prev = match self.current {
            Some(i) if i > 0 => i - 1,
            _ => self.items.len() - 1,
        };
        self.current = Some(prev);
        Some(prev)
    }
}

pub fn format_time(secs: f64) -> String {
    if !secs.is_finite() || secs < 0.0 {
        return "00:00".to_string();
    }
    let total = secs.round() as u64;
    let h = total / 3600;
    let m = (total % 3600) / 60;
    let s = total % 60;
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m:02}:{s:02}")
    }
}
