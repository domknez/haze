//! What comes in besides clicks on the panels: keys, files dropped on the window,
//! the pointer going still, and remote controls (the AirPlay speaker's buttons,
//! media keys, the system's Now Playing).

use super::{Act, App, Tab};
use crate::media::Status;
use crate::output::airplay::dacp::{self, Remote};
use crate::ui::now_playing::{NowPlaying, Press};
use crate::ui::style::metrics;
use crate::ui::views::add_source::SourceForm;
use eframe::egui::{self, Key, Modifiers};
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

/// Keys that act on their own (no modifier), unless a text field has the keyboard.
const KEYS: [(Key, fn() -> Act); 16] = [
    (Key::Space, || Act::TogglePause),
    (Key::ArrowDown, || Act::Step(1)),
    (Key::PageDown, || Act::Step(1)),
    (Key::ArrowUp, || Act::Step(-1)),
    (Key::PageUp, || Act::Step(-1)),
    (Key::ArrowRight, || Act::Seek(10.0)),
    (Key::ArrowLeft, || Act::Seek(-10.0)),
    (Key::End, || Act::GoLive),
    (Key::F, || Act::ToggleFullscreen),
    (Key::P, || Act::ToggleMini),
    (Key::M, || Act::ToggleMute),
    (Key::L, || Act::ToggleRail),
    (Key::G, || Act::ToggleGuide),
    (Key::R, || Act::ToggleRecording),
    (Key::CloseBracket, || Act::PictureDelay(Some(50))),
    (Key::OpenBracket, || Act::PictureDelay(Some(-50))),
];

/// Whether ⌘`number` (Ctrl elsewhere) was pressed, consumed. Layouts whose number
/// row types something else without Shift (French: `'` on 4) go by where the key is,
/// except for the keys that zoom and those typed with Alt (AltGr).
fn consume_number(input: &mut egui::InputState, number: Key) -> bool {
    if input.consume_key(Modifiers::COMMAND, number) {
        return true;
    }
    let before = input.events.len();
    input.events.retain(|event| {
        !matches!(event, egui::Event::Key { key, physical_key: Some(place), pressed: true, modifiers, .. }
            if *place == number
                && !matches!(key, Key::Plus | Key::Minus | Key::Equals)
                && !modifiers.shift
                && !modifiers.alt
                && modifiers.matches_logically(Modifiers::COMMAND))
    });
    input.events.len() != before
}

/// When the pointer last moved (or a key or the wheel was used), so the panels can
/// fade out while the picture is watched.
pub struct Pointer {
    at: Option<egui::Pos2>,
    moved: Instant,
}

impl Default for Pointer {
    fn default() -> Self {
        Pointer { at: None, moved: Instant::now() }
    }
}

impl Pointer {
    pub fn track(&mut self, ctx: &egui::Context) {
        let (at, used) = ctx.input(|i| {
            let used =
                i.pointer.any_down() || i.events.iter().any(|e| matches!(e, egui::Event::Key { .. } | egui::Event::MouseWheel { .. }));
            (i.pointer.hover_pos(), used)
        });
        if at != self.at || used {
            self.at = at;
            self.moved = Instant::now();
        }
    }

    fn still_for(&self) -> Duration {
        self.moved.elapsed()
    }
}

/// The AirPlay speaker's buttons, and the OS's media keys and Now Playing widget.
pub struct Remotes {
    speaker: Option<(dacp::Server, Receiver<Remote>)>,
    pub now_playing: Option<NowPlaying>,
}

impl Remotes {
    pub fn start(cc: &eframe::CreationContext) -> Self {
        let (tx, rx) = std::sync::mpsc::channel();
        let repaint = cc.egui_ctx.clone();
        let speaker = dacp::start(move |r| {
            let _ = tx.send(r);
            repaint.request_repaint();
        })
        .inspect_err(|e| log_warn!("speaker remote control unavailable: {e}"))
        .ok()
        .map(|server| (server, rx));
        Remotes { speaker, now_playing: NowPlaying::start(cc) }
    }

    /// What was pressed since the last frame; `volume` is the one set now.
    pub fn presses(&self, volume: f32) -> Vec<Act> {
        let speaker = self.speaker.iter().flat_map(|(_, rx)| rx.try_iter()).map(|r| match r {
            Remote::PlayPause => Act::TogglePause,
            Remote::Play => Act::Pause(false),
            Remote::Pause => Act::Pause(true),
            Remote::Next => Act::Step(1),
            Remote::Prev => Act::Step(-1),
            Remote::Volume(v) => Act::Volume(v),
            Remote::VolumeStep(d) => Act::Volume(volume + d),
        });
        let keys = self.now_playing.iter().flat_map(|n| n.presses()).map(|p| match p {
            Press::Toggle => Act::TogglePause,
            Press::Play => Act::Pause(false),
            Press::Pause => Act::Pause(true),
            Press::Next => Act::Step(1),
            Press::Prev => Act::Step(-1),
            Press::Seek(d) => Act::Seek(d),
            Press::Volume(v) => Act::Volume(v),
        });
        speaker.chain(keys).collect()
    }
}

impl App {
    /// Whether the panels over the picture show: always, unless something plays and
    /// the pointer has been still for a while.
    pub(super) fn controls_visible(&self, ctx: &egui::Context) -> bool {
        let playing = self.session.player.as_ref().is_some_and(|p| p.status() == Status::Playing && !p.paused());
        if !playing
            || self.panels.popup.is_some()
            || self.panels.settings.is_some()
            || self.form.is_some()
            || self.pin.is_some()
            || self.panels.focus_search
        {
            return true;
        }
        let hide = Duration::from_secs_f32(metrics::IDLE_HIDE);
        let still = self.pointer.still_for();
        if still < hide {
            ctx.request_repaint_after(hide - still + Duration::from_millis(50));
            return true;
        }
        false
    }

    pub(super) fn shortcuts(&mut self, ctx: &egui::Context, acts: &mut Vec<Act>) {
        let typing = ctx.memory(|m| m.focused().is_some());
        let full = ctx.input(|i| i.viewport().fullscreen == Some(true));
        ctx.input_mut(|i| {
            let cmd = Modifiers::COMMAND;
            for (n, tab) in [Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5].into_iter().zip(Tab::ALL) {
                if consume_number(i, n) {
                    acts.push(Act::Tab(tab));
                }
            }
            if i.consume_key(cmd, Key::F) {
                self.panels.rail_open = true;
                self.panels.focus_search = true;
            }
            if i.consume_key(cmd, Key::L) {
                acts.push(Act::ToggleRail);
            }
            if i.consume_key(cmd, Key::R) {
                acts.push(Act::Refresh);
            }
            // ⌘, on macOS, Ctrl+, elsewhere: where every app keeps its settings.
            if i.consume_key(cmd, Key::Comma) {
                acts.push(Act::ToggleSettings);
            }
            if i.consume_key(Modifiers::NONE, Key::Escape) {
                acts.extend(self.escape(full));
            }
            if !typing {
                acts.extend(KEYS.iter().filter(|(key, _)| i.consume_key(Modifiers::NONE, *key)).map(|(_, act)| act()));
                if i.consume_key(Modifiers::NONE, Key::Z) {
                    acts.push(Act::Fill(!self.prefs.fill));
                }
                if i.consume_key(Modifiers::SHIFT, Key::Period) {
                    acts.push(Act::Speed(self.speed_step(true)));
                }
                if i.consume_key(Modifiers::SHIFT, Key::Comma) {
                    acts.push(Act::Speed(self.speed_step(false)));
                }
                if i.consume_key(Modifiers::NONE, Key::S) {
                    acts.push(Act::SavePicture);
                }
                if i.consume_key(Modifiers::NONE, Key::N) {
                    acts.push(Act::Night(!self.prefs.night));
                }
                if self.multi.on() && i.consume_key(Modifiers::NONE, Key::V) {
                    acts.push(Act::Inset(!self.prefs.inset));
                }
                if i.consume_key(Modifiers::NONE, Key::A) {
                    acts.push(Act::Shape(self.session.shape.next()));
                }
                let digits = [Key::Num0, Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5, Key::Num6, Key::Num7, Key::Num8, Key::Num9];
                for (d, key) in (0u8..).zip(digits) {
                    if i.consume_key(Modifiers::NONE, key) {
                        acts.push(Act::Dial(d));
                    }
                }
                if i.consume_key(Modifiers::NONE, Key::I) {
                    acts.push(Act::ToggleStats);
                }
                if i.consume_key(Modifiers::NONE, Key::Backspace) {
                    acts.push(Act::DialBack);
                }
                if self.dial.is_some() && i.consume_key(Modifiers::NONE, Key::Enter) {
                    acts.push(Act::DialNow);
                }
            }
        });
    }

    /// Esc closes what's on top: a channel number being typed, a menu or dialog, then settings, then the guide, then the mini player
    /// or full screen.
    fn escape(&mut self, full: bool) -> Option<Act> {
        if self.dial.take().is_some() {
            None
        } else if self.panels.popup.is_some() || self.form.is_some() || self.pin.is_some() {
            self.form = None;
            self.pin = None;
            Some(Act::Popup(None))
        } else if self.panels.settings.is_some() {
            Some(Act::Settings(None))
        } else if self.panels.guide_open {
            Some(Act::ToggleGuide)
        } else if self.mini_on() {
            Some(Act::ToggleMini)
        } else {
            full.then_some(Act::ToggleFullscreen)
        }
    }

    /// Files dropped on the window: subtitles for what plays, or playlists to add.
    pub(super) fn dropped_files(&mut self, ctx: &egui::Context) {
        let dropped = ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).find(|p| !p.as_os_str().is_empty()));
        if let Some(path) = dropped {
            self.open_file(&path);
        }
    }

    /// Files the system opened with haze (macOS: Finder's Open With, or dropped on
    /// the Dock icon), one at a time: the next waits while a dialog is open.
    pub(super) fn opened_files(&mut self, ctx: &egui::Context) {
        if self.form.is_some() || self.pin.is_some() {
            return;
        }
        if let Some(path) = crate::ui::appkit::next_opened() {
            crate::ui::appkit::show_app();
            if self.mini_on() {
                self.toggle_mini(ctx);
            }
            self.panels.settings = None;
            self.open_file(&path);
            ctx.request_repaint();
        }
    }

    /// Subtitles for what plays, or a playlist to add (the source form opens on it:
    /// nothing is added before the viewer says so).
    fn open_file(&mut self, path: &std::path::Path) {
        let ext = path.extension().map(|e| e.to_string_lossy().to_lowercase());
        if matches!(ext.as_deref(), Some("srt" | "vtt")) {
            self.subtitles_from(path);
        } else {
            self.form = Some(SourceForm::for_file(&path.to_string_lossy()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_key_does_one_thing() {
        let mut keys: Vec<_> = KEYS.iter().map(|(k, _)| *k).collect();
        keys.sort_by_key(|k| k.name());
        keys.dedup();
        assert_eq!(keys.len(), KEYS.len());
    }

    /// Whether `key`, typed where `place` is on a US keyboard, picks the tab of `number`.
    fn picks(key: Key, place: Option<Key>, modifiers: Modifiers, number: Key) -> bool {
        let press = egui::Event::Key { key, physical_key: place, pressed: true, repeat: false, modifiers };
        let input = egui::RawInput { events: vec![press], ..Default::default() };
        let mut picked = false;
        egui::Context::default().run_ui(input, |ui| picked = ui.input_mut(|i| consume_number(i, number))).textures_delta.clear();
        picked
    }

    #[test]
    fn number_keys_work_where_they_type_something_else() {
        let command = Modifiers::COMMAND;
        assert!(picks(Key::Num2, None, command, Key::Num2));
        assert!(picks(Key::Quote, Some(Key::Num4), command, Key::Num4), "⌘4 on a French keyboard");
        assert!(!picks(Key::Minus, Some(Key::Num6), command, Key::Num6), "zooms out");
        assert!(!picks(Key::OpenCurlyBracket, Some(Key::Num4), command | Modifiers::ALT, Key::Num4), "typed with AltGr");
        assert!(!picks(Key::Quote, Some(Key::Num4), Modifiers::NONE, Key::Num4));
    }

    #[test]
    fn r_records() {
        assert!(KEYS.iter().any(|(key, act)| *key == Key::R && matches!(act(), Act::ToggleRecording)));
    }

    #[test]
    fn the_speaker_steps_the_volume_from_where_it_is() {
        let (tx, rx) = std::sync::mpsc::channel();
        let remotes = Remotes { speaker: Some((dacp::Server, rx)), now_playing: None };
        tx.send(Remote::VolumeStep(-0.1)).unwrap();
        tx.send(Remote::Next).unwrap();
        let acts = remotes.presses(0.5);
        assert!(matches!(acts[..], [Act::Volume(v), Act::Step(1)] if (v - 0.4).abs() < 1e-6));
        assert!(remotes.presses(0.5).is_empty());
    }
}
