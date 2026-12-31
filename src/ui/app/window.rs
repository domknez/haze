//! The main window on macOS: its red button (and ⌘W) closes it and stops what
//! plays, but haze stays in the Dock with the sources and the guide loaded, as Mac
//! video players do; the Dock icon brings it back. It opens where it was last.
//! Windows and Linux close and quit as before.

use super::App;
use super::mini::Mini;
use crate::ui::appkit;
use eframe::egui::{self, ViewportCommand};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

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
        // Nor does the channel watched last come back on by itself meanwhile.
        self.resume = None;
        self.dial = None;
        self.panels.popup = None;
        self.closed = Some(ctx.cumulative_pass_nr());
        appkit::hide_app();
    }

    /// Keep [`logic`](eframe::App::logic) ticking while the window isn't drawn
    /// (closed, minimized, covered). A repaint asked for from `logic` doesn't wake
    /// eframe for a hidden window on macOS, so a thread asks from outside.
    pub(super) fn tick_unseen(&mut self, ctx: &egui::Context) {
        let unseen = self.closed.is_some() || ctx.input(|i| unseen(i.viewport()));
        self.ticker.set(ctx, unseen);
    }

    /// Bring the window back, in front: from the Dock menu, ⌘N, a file opened.
    pub(super) fn show_window(&self, ctx: &egui::Context) {
        appkit::show_app();
        ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
        ctx.send_viewport_cmd(ViewportCommand::Focus);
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

/// How often the app looks at the time while its window isn't drawn.
const UNSEEN_TICK: Duration = Duration::from_secs(1);

/// A thread that wakes the app every [`UNSEEN_TICK`] while it's on.
#[derive(Default)]
pub struct Ticker(Option<Arc<AtomicBool>>);

impl Ticker {
    fn set(&mut self, ctx: &egui::Context, on: bool) {
        match (&self.0, on) {
            (None, true) => {
                let running = Arc::new(AtomicBool::new(true));
                let (still, ctx) = (running.clone(), ctx.clone());
                let started = std::thread::Builder::new().name("unseen-tick".into()).spawn(move || {
                    while still.load(Ordering::Relaxed) {
                        std::thread::sleep(UNSEEN_TICK);
                        ctx.request_repaint();
                    }
                });
                if started.is_ok() {
                    self.0 = Some(running);
                }
            }
            (Some(running), false) => {
                running.store(false, Ordering::Relaxed);
                self.0 = None;
            }
            _ => {}
        }
    }
}

impl Drop for Ticker {
    fn drop(&mut self) {
        if let Some(running) = &self.0 {
            running.store(false, Ordering::Relaxed);
        }
    }
}

/// The window isn't drawn: minimized or covered.
fn unseen(viewport: &egui::ViewportInfo) -> bool {
    viewport.minimized == Some(true) || viewport.occluded == Some(true)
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
    fn a_window_not_drawn_keeps_ticking() {
        let mut info = egui::ViewportInfo::default();
        assert!(!unseen(&info), "on screen");
        info.minimized = Some(true);
        assert!(unseen(&info));
        info = egui::ViewportInfo { occluded: Some(true), ..Default::default() };
        assert!(unseen(&info), "covered or hidden");
    }

    #[test]
    fn the_ticker_wakes_the_app_while_on() {
        let ctx = egui::Context::default();
        let woken = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let count = woken.clone();
        ctx.set_request_repaint_callback(move |_| {
            count.fetch_add(1, Ordering::Relaxed);
        });
        let mut ticker = Ticker::default();
        ticker.set(&ctx, true);
        ticker.set(&ctx, true);
        std::thread::sleep(UNSEEN_TICK * 2 + Duration::from_millis(300));
        let on = woken.load(Ordering::Relaxed);
        assert!((1..=3).contains(&on), "about once a second, one thread: {on}");
        ticker.set(&ctx, false);
        std::thread::sleep(UNSEEN_TICK + Duration::from_millis(300));
        let after = woken.load(Ordering::Relaxed);
        std::thread::sleep(UNSEEN_TICK + Duration::from_millis(200));
        assert_eq!(woken.load(Ordering::Relaxed), after, "off");
    }

    #[test]
    fn the_red_button_keeps_haze_only_where_apps_stay() {
        assert!(!hides(false, false), "nothing asked");
        assert_eq!(hides(false, true), cfg!(target_os = "macos"));
        assert!(!hides(true, true), "quitting quits");
    }
}
