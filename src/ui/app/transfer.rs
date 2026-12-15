//! Moving to another computer: everything worth taking along written to a file,
//! and such a file taken in (see [`crate::library::transfer`]).

use super::{App, Load};
use crate::library::transfer::{self, Taken};
use crate::library::{self, Marks, Plans, Progress};
use crate::settings::Prefs;
use eframe::egui;
use std::path::PathBuf;

/// How moving settings went.
pub enum Moved {
    Exported(PathBuf),
    Imported(Taken),
    Cancelled,
}

impl App {
    /// Ask where to, and write everything worth taking along there.
    pub(super) fn export_settings(&mut self, ctx: &egui::Context) {
        if self.transfer.is_loading() {
            return;
        }
        // What's watched now counts too.
        self.keep_progress();
        self.transfer = Load::start(ctx, || {
            let dir = crate::settings::dir().ok_or("there's no settings folder")?;
            let Some(path) = rfd::FileDialog::new()
                .set_title("Save haze's settings")
                .set_file_name("haze-settings.json")
                .add_filter("haze settings", &["json"])
                .save_file()
            else {
                return Ok(Moved::Cancelled);
            };
            let text = serde_json::to_string_pretty(&transfer::export(&dir)).map_err(|e| e.to_string())?;
            crate::settings::save_file(&path, text.as_bytes()).map_err(|e| e.to_string())?;
            Ok(Moved::Exported(path))
        });
    }

    /// Ask for a file saved by [`App::export_settings`], and take it in.
    pub(super) fn import_settings(&mut self, ctx: &egui::Context) {
        if self.transfer.is_loading() {
            return;
        }
        self.keep_progress();
        self.transfer = Load::start(ctx, || {
            let dir = crate::settings::dir().ok_or("there's no settings folder")?;
            let Some(path) = rfd::FileDialog::new().set_title("Take in haze's settings").add_filter("haze settings", &["json"]).pick_file()
            else {
                return Ok(Moved::Cancelled);
            };
            let text = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
            let file = serde_json::from_str(&text).map_err(|_| "that isn't a haze settings file".to_string())?;
            transfer::import(&dir, &file).map(Moved::Imported)
        });
    }

    /// When moving settings is done: say so, and after taking a file in, start
    /// from what's saved now.
    pub(super) fn poll_transfer(&mut self, ctx: &egui::Context) {
        if !self.transfer.poll() {
            return;
        }
        match std::mem::take(&mut self.transfer) {
            Load::Ready(Moved::Exported(path)) => {
                self.show_toast(&format!("Settings saved: {} (no passwords in it)", super::record::file_name(&path)));
            }
            Load::Ready(Moved::Imported(taken)) => {
                self.reload_saved(ctx);
                self.show_toast(&taken_text(&taken));
            }
            Load::Failed(e) => self.show_toast(&format!("Couldn't move the settings: {e}")),
            _ => {}
        }
    }

    /// Everything kept on disk read again.
    fn reload_saved(&mut self, ctx: &egui::Context) {
        let current = self.source().map(|s| s.id.clone());
        self.prefs = Prefs::load();
        self.sources = library::load_sources();
        self.marks = Marks::load();
        self.progress = Progress::load();
        self.reminders = Plans::reminders(crate::iptv::time::now());
        self.applied_dark = None;
        if let Some(p) = &self.session.player {
            p.set_night(self.prefs.night);
        }
        self.active = current.and_then(|id| self.sources.iter().position(|s| s.id == id));
        if self.active.is_none() && !self.sources.is_empty() {
            self.switch_source(ctx, 0, None);
        }
    }
}

/// What was taken in, in a sentence.
fn taken_text(t: &Taken) -> String {
    let sources = match t.sources {
        0 => "no new sources".to_string(),
        1 => "1 new source".to_string(),
        n => format!("{n} new sources"),
    };
    let favorites = match t.favorites {
        1 => ", 1 favourite".to_string(),
        n if n > 1 => format!(", {n} favourites"),
        _ => String::new(),
    };
    let passwords = match t.need_password.as_slice() {
        [] => String::new(),
        [one] => format!(". Edit {one} in Settings → Sources to type its password"),
        _ => format!(". Edit {} in Settings → Sources to type their passwords", t.need_password.join(", ")),
    };
    format!("Settings taken in: {sources}{favorites}{passwords}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn says_what_was_taken_in() {
        let t = Taken { sources: 2, need_password: vec!["Provider".into()], favorites: 3, settings: 2 };
        assert_eq!(
            taken_text(&t),
            "Settings taken in: 2 new sources, 3 favourites. Edit Provider in Settings → Sources to type its password"
        );
        assert_eq!(taken_text(&Taken::default()), "Settings taken in: no new sources");
    }
}
