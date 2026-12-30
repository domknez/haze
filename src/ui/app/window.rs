//! The main window on macOS: its red button (and ⌘W) closes it and stops what
//! plays, but haze stays in the Dock with the sources and the guide loaded, as Mac
//! video players do; the Dock icon brings it back. It opens where it was last.
//! Windows and Linux close and quit as before.

use super::App;
use super::mini::Mini;
use crate::ui::appkit;
use eframe::egui::{self, ViewportCommand};

impl App {
    /// Quit haze, on every system.
    pub(super) fn quit(&mut self, ctx: &egui::Context) {
        self.quitting = true;
        ctx.send_viewport_cmd(ViewportCommand::Close);
    }

    /// Put the window away in place of closing it, on macOS.
    pub(super) fn close_tick(&mut self, ctx: &egui::Context) {
        if only_the_window_closes(ctx, self.quitting) {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            self.close_window(ctx);
        }
    }

    /// Stop what plays and hide the window. A recording of the channel that played
    /// ends with it, its file finished; programmes recorded from the guide go on.
    pub(super) fn close_window(&mut self, ctx: &egui::Context) {
        if self.record.is_some() {
            self.stop_recording();
            if let Some(player) = self.session.player.take() {
                player.stop().wait();
            }
        }
        if self.mini_on() || matches!(self.mini, Mini::Waiting(_)) {
            self.toggle_mini(ctx);
        }
        self.stop();
        self.dial = None;
        self.panels.popup = None;
        appkit::hide_app();
    }

    /// Save where the window is when that changed. The mini player and full screen
    /// have places of their own, which aren't for the next start.
    pub(super) fn keep_place(&mut self, ctx: &egui::Context) {
        let (place, fullscreen) = ctx.input(|i| (i.viewport().outer_rect, i.viewport().fullscreen == Some(true)));
        self.place_kept = cfg!(target_os = "macos") && matches!(self.mini, Mini::Off) && !fullscreen;
        if self.place_kept && place.is_some() && place != self.place {
            self.place = place;
            appkit::save_place();
        }
    }
}

/// The window was asked to close, and only it: on macOS an app goes on without its
/// window until it's told to quit.
fn only_the_window_closes(ctx: &egui::Context, quitting: bool) -> bool {
    cfg!(target_os = "macos") && !quitting && ctx.input(|i| i.viewport().close_requested())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whether the window only closes for `input`, `quitting` or not.
    fn hides(quitting: bool, close: bool) -> bool {
        let ctx = egui::Context::default();
        let mut input = egui::RawInput::default();
        if close {
            input.viewports.entry(egui::ViewportId::ROOT).or_default().events.push(egui::ViewportEvent::Close);
        }
        let mut hides = false;
        ctx.run_ui(input, |ui| hides = only_the_window_closes(ui.ctx(), quitting)).textures_delta.clear();
        hides
    }

    #[test]
    fn the_red_button_keeps_haze_only_where_apps_stay() {
        assert!(!hides(false, false), "nothing asked");
        assert_eq!(hides(false, true), cfg!(target_os = "macos"));
        assert!(!hides(true, true), "quitting quits");
    }
}
