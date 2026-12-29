use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::playlist::{display_name, is_url, RepeatMode};

const MAX_HISTORY: usize = 200;

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub volume: f64,
    pub muted: bool,
    pub hwdec: bool,
    pub repeat: RepeatMode,
    pub shuffle: bool,
    pub show_remaining: bool,
    pub playlist_open: bool,
    pub win_width: i32,
    pub win_height: i32,
    pub theme: String,
    pub font: String,
    pub auto_resume: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            volume: 100.0,
            muted: false,
            hwdec: true,
            repeat: RepeatMode::Off,
            shuffle: false,
            show_remaining: false,
            playlist_open: false,
            win_width: 1120,
            win_height: 670,
            theme: "obsidian".to_string(),
            font: "default".to_string(),
            auto_resume: false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct HistoryEntry {
    pub target: String,
    pub title: String,
    pub position: f64,
    pub duration: f64,
    pub updated_unix: u64,
}

pub struct StateStore {
    config_path: PathBuf,
    history_path: PathBuf,
    pub config: AppConfig,
    pub history: Vec<HistoryEntry>,
}

impl StateStore {
    pub fn load() -> Self {
        let config_path = xdg_dir("XDG_CONFIG_HOME", ".config")
            .join("liteplay")
            .join("config.ini");
        let history_path = xdg_dir("XDG_STATE_HOME", ".local/state")
            .join("liteplay")
            .join("history.tsv");

        let config = load_config(&config_path);
        let history = load_history(&history_path);
        Self {
            config_path,
            history_path,
            config,
            history,
        }
    }

    pub fn save_config(&self) {
        let repeat_str = match self.config.repeat {
            RepeatMode::Off => "off",
            RepeatMode::All => "all",
            RepeatMode::One => "one",
        };
        let content = format!(
            "volume={:.1}\n\
             muted={}\n\
             hwdec={}\n\
             repeat={}\n\
             shuffle={}\n\
             show_remaining={}\n\
             playlist_open={}\n\
             win_width={}\n\
             win_height={}\n\
             theme={}\n\
             font={}\n\
             auto_resume={}\n",
            self.config.volume.clamp(0.0, 150.0),
            self.config.muted,
            self.config.hwdec,
            repeat_str,
            self.config.shuffle,
            self.config.show_remaining,
            self.config.playlist_open,
            self.config.win_width.clamp(560, 7680),
            self.config.win_height.clamp(360, 4320),
            self.config.theme,
            self.config.font,
            self.config.auto_resume,
        );
        let _ = atomic_write(&self.config_path, &content);
    }

    pub fn record_position(&mut self, target: &str, title: &str, pos: f64, dur: f64) {
        if target.trim().is_empty() || !pos.is_finite() {
            return;
        }
        let safe_target = sanitize_tsv(target);
        let fallback_title = display_name(target);
        let safe_title = sanitize_tsv(if title.trim().is_empty() {
            &fallback_title
        } else {
            title
        });
        let clean_pos = if dur > 0.0 && pos >= dur * 0.96 {
            0.0 // finished; next open starts from beginning
        } else {
            pos.max(0.0)
        };
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);

        self.history.retain(|e| e.target != safe_target);
        self.history.insert(
            0,
            HistoryEntry {
                target: safe_target,
                title: safe_title,
                position: clean_pos,
                duration: dur.max(0.0),
                updated_unix: ts,
            },
        );
        self.history.truncate(MAX_HISTORY);
    }

    pub fn save_history(&self) {
        let mut out = String::new();
        for e in &self.history {
            out.push_str(&format!(
                "{}\t{}\t{:.2}\t{:.2}\t{}\n",
                e.updated_unix,
                sanitize_tsv(&e.target),
                e.position,
                e.duration,
                sanitize_tsv(&e.title),
            ));
        }
        let _ = atomic_write(&self.history_path, &out);
    }

    pub fn resume_position_for(&self, target: &str) -> Option<(f64, f64)> {
        let entry = self.history.iter().find(|e| e.target == target)?;
        if entry.position >= 10.0 && (entry.duration <= 0.0 || entry.position < entry.duration * 0.95)
        {
            Some((entry.position, entry.duration))
        } else {
            None
        }
    }

    pub fn recent_items(&self, limit: usize) -> Vec<HistoryEntry> {
        self.history
            .iter()
            .filter(|e| is_url(&e.target) || Path::new(&e.target).exists())
            .take(limit)
            .cloned()
            .collect()
    }
}

fn sanitize_tsv(s: &str) -> String {
    s.replace(['\t', '\n', '\r'], " ")
}

fn xdg_dir(env_key: &str, fallback_rel: &str) -> PathBuf {
    if let Ok(v) = env::var(env_key) {
        let p = PathBuf::from(v);
        if p.is_absolute() {
            return p;
        }
    }
    if let Ok(home) = env::var("HOME") {
        return PathBuf::from(home).join(fallback_rel);
    }
    PathBuf::from("/tmp")
}

fn atomic_write(path: &Path, content: &str) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, content)?;
    fs::rename(&tmp, path)?;
    Ok(())
}

fn load_config(path: &Path) -> AppConfig {
    let mut cfg = AppConfig::default();
    let Ok(text) = fs::read_to_string(path) else {
        return cfg;
    };
    for line in text.lines() {
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let key = k.trim();
        let val = v.trim();
        match key {
            "volume" => {
                if let Ok(n) = val.parse::<f64>() {
                    cfg.volume = n.clamp(0.0, 150.0);
                }
            }
            "muted" => cfg.muted = val == "true",
            "hwdec" => cfg.hwdec = val == "true",
            "repeat" => {
                cfg.repeat = match val {
                    "all" => RepeatMode::All,
                    "one" => RepeatMode::One,
                    _ => RepeatMode::Off,
                };
            }
            "shuffle" => cfg.shuffle = val == "true",
            "show_remaining" => cfg.show_remaining = val == "true",
            "playlist_open" => cfg.playlist_open = val == "true",
            "win_width" => {
                if let Ok(n) = val.parse::<i32>() {
                    cfg.win_width = n.clamp(560, 7680);
                }
            }
            "win_height" => {
                if let Ok(n) = val.parse::<i32>() {
                    cfg.win_height = n.clamp(360, 4320);
                }
            }
            "theme" => {
                if !val.is_empty() {
                    cfg.theme = val.to_string();
                }
            }
            "font" => {
                if !val.is_empty() {
                    cfg.font = val.to_string();
                }
            }
            "auto_resume" => cfg.auto_resume = val == "true",
            _ => {}
        }
    }
    cfg
}

fn load_history(path: &Path) -> Vec<HistoryEntry> {
    let Ok(text) = fs::read_to_string(path) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for line in text.lines() {
        let mut parts = line.splitn(5, '\t');
        let (Some(ts), Some(target), Some(pos), Some(dur), Some(title)) = (
            parts.next(),
            parts.next(),
            parts.next(),
            parts.next(),
            parts.next(),
        ) else {
            continue;
        };
        let updated_unix = ts.parse::<u64>().unwrap_or(0);
        let position = pos.parse::<f64>().unwrap_or(0.0);
        let duration = dur.parse::<f64>().unwrap_or(0.0);
        if target.is_empty() {
            continue;
        }
        out.push(HistoryEntry {
            target: target.to_string(),
            title: title.to_string(),
            position: position.max(0.0),
            duration: duration.max(0.0),
            updated_unix,
        });
        if out.len() >= MAX_HISTORY {
            break;
        }
    }
    out
}
