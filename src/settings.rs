//! Tiny `key=value` settings file in the platform config directory, read and
//! written as typed [`Prefs`].

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// haze's folder in the platform config directory.
pub fn dir() -> Option<PathBuf> {
    let env = |k| std::env::var_os(k).map(PathBuf::from);
    let base = if cfg!(target_os = "macos") {
        env("HOME").map(|h| h.join("Library/Application Support"))
    } else if cfg!(windows) {
        env("APPDATA")
    } else {
        env("XDG_CONFIG_HOME").or_else(|| env("HOME").map(|h| h.join(".config")))
    }?;
    Some(base.join("haze"))
}

/// Write `contents` to `path` whole or not at all: into a file beside it first, then
/// put in its place, so a crash halfway leaves the old file rather than half a new one.
pub fn save_file(path: &Path, contents: &[u8]) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let mut part = path.as_os_str().to_owned();
    part.push(".part");
    let part = PathBuf::from(part);
    std::fs::write(&part, contents)?;
    std::fs::rename(&part, path)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Appearance {
    System,
    Dark,
    Light,
}

impl Appearance {
    pub const ALL: [Appearance; 3] = [Appearance::System, Appearance::Dark, Appearance::Light];

    pub fn key(self) -> &'static str {
        match self {
            Appearance::System => "system",
            Appearance::Dark => "dark",
            Appearance::Light => "light",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Appearance::System => "System",
            Appearance::Dark => "Dark",
            Appearance::Light => "Light",
        }
    }

    fn from_key(k: &str) -> Option<Appearance> {
        Appearance::ALL.into_iter().find(|a| a.key() == k)
    }
}

/// The viewer's preferences, as kept in the settings file. Change them with
/// [`Prefs::update`], which saves what changed.
#[derive(Clone, Debug, PartialEq)]
pub struct Prefs {
    pub theme: Appearance,
    /// The source used last time (its id).
    pub source: Option<String>,
    /// The channel watched last (its key in that source).
    pub channel: Option<String>,
    /// The channel group picked last.
    pub group: Option<String>,
    /// The tab open last (`live`, `movies`, …).
    pub tab: Option<String>,
    /// AirPlay speaker (by name) to play on; None for this computer.
    pub output: Option<String>,
    pub volume: f32,
    pub muted: bool,
    /// Picture delay per output (by name), in milliseconds.
    pub picture_delays: BTreeMap<String, i32>,
    /// The hash of the PIN asked before hidden groups show, if one is set.
    pub pin: Option<String>,
    /// Look for new releases and download them in the background.
    pub auto_update: bool,
    /// The picture fills the window, its edges cut, rather than showing whole.
    pub fill: bool,
    /// The folder recorded into last.
    pub record_folder: Option<String>,
    /// Multiview shows the channel in focus big, the others small in its corner,
    /// rather than all side by side.
    pub inset: bool,
    /// Night mode: loud sound brought down, quiet sound (speech) up.
    pub night: bool,
    /// The phone remote is on …
    pub phone: bool,
    /// … and the key its link carries.
    pub phone_key: Option<String>,
    /// The settings file changes are saved to; None keeps them in memory.
    file: Option<PathBuf>,
}

impl Prefs {
    /// The saved preferences (defaults for anything missing or unreadable).
    pub fn load() -> Prefs {
        let file = dir().map(|d| d.join("settings.conf"));
        Prefs { file: file.clone(), ..Prefs::parse(&file.as_deref().map(read).unwrap_or_default()) }
    }

    /// Preferences from a settings file's text, not tied to the file.
    pub fn parse(text: &str) -> Prefs {
        let saved = entries(text);
        let get = |k: &str| saved.get(k).map(String::as_str).filter(|v| !v.is_empty());
        Prefs {
            theme: get("theme").and_then(Appearance::from_key).unwrap_or(Appearance::System),
            source: get("source").map(str::to_string),
            channel: get("channel").map(str::to_string),
            group: get("group").map(str::to_string),
            tab: get("tab").map(str::to_string),
            output: get("output").map(str::to_string),
            volume: get("volume").and_then(|v| v.parse::<f32>().ok()).map_or(0.8, |v| v.clamp(0.0, 1.0)),
            muted: get("muted") == Some("true"),
            picture_delays: get("picture_delays")
                .and_then(|v| serde_json::from_str::<serde_json::Value>(v).ok())
                .and_then(|v| v.as_object().cloned())
                .map(|o| o.into_iter().filter_map(|(k, v)| Some((k, i32::try_from(v.as_i64()?).ok()?))).collect())
                .unwrap_or_default(),
            pin: get("pin").map(str::to_string),
            auto_update: get("auto_update") != Some("false"),
            fill: get("picture") == Some("fill"),
            record_folder: get("record_folder").map(str::to_string),
            inset: get("multiview") == Some("inset"),
            night: get("night") == Some("true"),
            phone: get("phone") == Some("true"),
            phone_key: get("phone_key").filter(|k| k.len() >= 16).map(str::to_string),
            file: None,
        }
    }

    /// Change preferences and save the ones that changed. Keys this version
    /// doesn't know stay in the file as they were.
    pub fn update(&mut self, change: impl FnOnce(&mut Prefs)) {
        let before = self.values();
        change(self);
        let changed: Vec<_> = self.values().into_iter().filter(|v| !before.contains(v)).collect();
        if changed.is_empty() {
            return;
        }
        let Some(p) = &self.file else { return };
        if let Err(e) = save_file(p, merge(&read(p), &changed).as_bytes()) {
            log_warn!("could not save settings to {}: {e}", p.display());
        }
    }

    fn values(&self) -> [(&'static str, String); 17] {
        let delays: serde_json::Map<String, serde_json::Value> =
            self.picture_delays.iter().map(|(k, v)| (k.clone(), (*v).into())).collect();
        [
            ("picture_delays", if delays.is_empty() { String::new() } else { serde_json::Value::Object(delays).to_string() }),
            ("group", self.group.clone().unwrap_or_default()),
            ("tab", self.tab.clone().unwrap_or_default()),
            ("theme", self.theme.key().into()),
            ("source", self.source.clone().unwrap_or_default()),
            ("channel", self.channel.clone().unwrap_or_default()),
            ("output", self.output.clone().unwrap_or_default()),
            ("volume", format!("{:.3}", self.volume)),
            ("muted", if self.muted { "true" } else { "false" }.into()),
            ("pin", self.pin.clone().unwrap_or_default()),
            ("auto_update", if self.auto_update { "true" } else { "false" }.into()),
            ("picture", if self.fill { "fill" } else { "whole" }.into()),
            ("record_folder", self.record_folder.clone().unwrap_or_default()),
            ("multiview", if self.inset { "inset" } else { "side" }.into()),
            ("night", if self.night { "true" } else { "false" }.into()),
            ("phone", if self.phone { "true" } else { "false" }.into()),
            ("phone_key", self.phone_key.clone().unwrap_or_default()),
        ]
    }
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_default()
}

pub(crate) fn entries(text: &str) -> BTreeMap<String, String> {
    text.lines().filter_map(|l| l.split_once('=')).map(|(k, v)| (k.trim().to_string(), v.trim().to_string())).collect()
}

pub(crate) fn merge(text: &str, changes: &[(&str, String)]) -> String {
    let mut all = entries(text);
    for (k, v) in changes {
        all.insert(k.to_string(), v.clone());
    }
    all.iter().map(|(k, v)| format!("{k}={v}\n")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAVED: &str = "auto_update=false\nchannel=42\ngroup=Sports\nmultiview=inset\nmuted=true\nnight=true\noutput=Kitchen\nphone=false\nphone_key=\npicture=fill\npicture_delays={\"Kitchen\":250}\npin=ab12\nrecord_folder=/home/me/Videos\nsource=a1b2\ntab=movies\ntheme=light\nvolume=0.250\n";

    #[test]
    fn reads_a_saved_file() {
        let p = Prefs::parse(SAVED);
        assert_eq!(p.theme, Appearance::Light);
        assert_eq!((p.source.as_deref(), p.channel.as_deref(), p.output.as_deref()), (Some("a1b2"), Some("42"), Some("Kitchen")));
        assert_eq!((p.volume, p.muted, p.auto_update, p.fill), (0.25, true, false, true));
        assert_eq!(p.record_folder.as_deref(), Some("/home/me/Videos"));
        assert!(p.inset && p.night);
    }

    #[test]
    fn missing_or_odd_values_get_defaults() {
        let p = Prefs::parse("theme=blue\nvolume=7\noutput=\n");
        assert_eq!(p.theme, Appearance::System);
        assert_eq!((p.output, p.volume, p.muted, p.auto_update, p.fill, p.inset, p.night), (None, 1.0, false, true, false, false, false));
        assert!(p.picture_delays.is_empty());
    }

    #[test]
    fn keeps_picture_delays_per_output() {
        let mut p = Prefs::parse("");
        p.picture_delays.insert("Living room".into(), 350);
        p.picture_delays.insert("This computer".into(), -50);
        let text = merge("", &p.values());
        let back = Prefs::parse(&text);
        assert_eq!(back.picture_delays, p.picture_delays);
    }

    #[test]
    fn round_trips_through_the_file() {
        let text = merge("", &Prefs::parse(SAVED).values());
        assert_eq!(text, SAVED);
    }
}
