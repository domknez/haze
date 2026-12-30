//! The menus at the top of the screen on macOS. winit makes only the app's own menu
//! (About, Hide, Quit); these replace it.
//!
//! macOS gives a menu's shortcut to the menu, not to the window. A pick that has a
//! shortcut in haze is handed on as that key press, so it does what the key does
//! elsewhere, wherever the viewer is (⌘A in a text field, say).
//!
//! Keys without ⌘ (Space, G, I, ...) aren't put on the menus: macOS would take them
//! from the text fields too. Help → Keyboard Shortcuts lists them.
//!
//! The Dock icon's menu (a right click on it) has the player's part of them.

use super::{Act, App, Tab};
use crate::ui::appkit;
use crate::ui::views::SettingsPage;
use eframe::egui::{self, Event, Key, KeyboardShortcut, Modifiers, ViewportCommand};
use muda::accelerator::Accelerator;
use muda::{ContextMenu, Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};
use std::ffi::CStr;
use std::sync::mpsc::{Receiver, channel};

/// What a menu item of haze's own does (the system does the rest: Hide,
/// Minimize...).
#[derive(Clone, Copy, Debug)]
enum Pick {
    About,
    Updates,
    /// Close the window: what plays stops, haze stays in the Dock.
    Close,
    /// Bring the window back.
    Show,
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    SelectAll,
    /// The same as pressing this in the window.
    Press(KeyboardShortcut),
    /// Something the window does, with the window on screen first.
    Act(fn(&App) -> Act),
    /// Something the player does, which needs no window (the Dock menu's).
    Player(fn(&App) -> Act),
    /// A page on the web.
    Open(&'static str),
    RevealLog,
}

const fn command(key: Key) -> KeyboardShortcut {
    KeyboardShortcut::new(Modifiers::COMMAND, key)
}

impl Pick {
    /// The keys shown by the item, which pick it.
    fn keys(self) -> Option<KeyboardShortcut> {
        match self {
            Pick::Close => Some(command(Key::W)),
            Pick::Show => Some(command(Key::N)),
            Pick::Undo => Some(command(Key::Z)),
            Pick::Redo => Some(KeyboardShortcut::new(Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::Z)),
            Pick::Cut => Some(command(Key::X)),
            Pick::Copy => Some(command(Key::C)),
            Pick::Paste => Some(command(Key::V)),
            Pick::SelectAll => Some(command(Key::A)),
            Pick::Press(keys) => Some(keys),
            _ => None,
        }
    }

    /// What the window is told, for the ones it handles as input.
    fn event(self) -> Option<Event> {
        match self {
            Pick::Cut => Some(Event::Cut),
            Pick::Copy => Some(Event::Copy),
            Pick::Undo | Pick::Redo | Pick::SelectAll | Pick::Press(_) => self.keys().map(|keys| Event::Key {
                key: keys.logical_key,
                physical_key: None,
                pressed: true,
                repeat: false,
                // As egui reports ⌘ held on macOS.
                modifiers: Modifiers { mac_cmd: true, ..keys.modifiers },
            }),
            _ => None,
        }
    }

    /// The AppKit action for it, for when one of the system's own windows (a file
    /// dialog, About) has the keyboard instead of haze's.
    fn system_action(self) -> Option<&'static CStr> {
        Some(match self {
            Pick::Close => c"performClose:",
            Pick::Undo => c"undo:",
            Pick::Redo => c"redo:",
            Pick::Cut => c"cut:",
            Pick::Copy => c"copy:",
            Pick::Paste => c"paste:",
            Pick::SelectAll => c"selectAll:",
            _ => return None,
        })
    }
}

/// `keys` the way menus take them.
fn accelerator(keys: KeyboardShortcut) -> Option<Accelerator> {
    let m = keys.modifiers;
    let mut text = String::from("Cmd+");
    if m.ctrl {
        text.push_str("Ctrl+");
    }
    if m.shift {
        text.push_str("Shift+");
    }
    text.push_str(keys.logical_key.name());
    text.parse().ok()
}

/// The keys of the tabs: ⌘1 to ⌘5.
pub const TAB_KEYS: [Key; 5] = [Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5];

/// The menus, up as long as this is kept.
pub struct MenuBar {
    _menu: Menu,
    _dock: Submenu,
    picked: Receiver<Pick>,
    /// Key presses for the window's next frame.
    events: Vec<Event>,
}

impl MenuBar {
    /// Put the menus up (on the main thread).
    pub fn start(ctx: &egui::Context) -> Option<Self> {
        Self::build(ctx).inspect_err(|e| log_warn!("menu bar: {e}")).ok()
    }

    fn build(ctx: &egui::Context) -> muda::Result<Self> {
        let mut picks = Vec::new();
        let mut item = |text: &str, pick: Pick| {
            let item = MenuItem::new(text, true, pick.keys().and_then(accelerator));
            picks.push((item.id().clone(), pick));
            item
        };
        let line = PredefinedMenuItem::separator;
        let haze = Submenu::with_items(
            "haze",
            true,
            &[
                &item("About haze", Pick::About),
                &line(),
                &item("Settings…", Pick::Press(command(Key::Comma))),
                &item("Check for Updates…", Pick::Updates),
                &line(),
                &PredefinedMenuItem::services(None),
                &line(),
                &PredefinedMenuItem::hide(Some("Hide haze")),
                &PredefinedMenuItem::hide_others(None),
                &PredefinedMenuItem::show_all(None),
                &line(),
                &PredefinedMenuItem::quit(Some("Quit haze")),
            ],
        )?;
        let file = Submenu::with_items(
            "File",
            true,
            &[
                &item("Add a Source…", Pick::Act(|_| Act::AddSource)),
                &item("Refresh Channels and Guide", Pick::Press(command(Key::R))),
                &line(),
                &item("Export Settings…", Pick::Act(|_| Act::ExportSettings)),
                &item("Import Settings…", Pick::Act(|_| Act::ImportSettings)),
                &line(),
                &item("Close Window", Pick::Close),
            ],
        )?;
        let edit = Submenu::with_items(
            "Edit",
            true,
            &[
                &item("Undo", Pick::Undo),
                &item("Redo", Pick::Redo),
                &line(),
                &item("Cut", Pick::Cut),
                &item("Copy", Pick::Copy),
                &item("Paste", Pick::Paste),
                &item("Select All", Pick::SelectAll),
                &line(),
                &item("Search Channels", Pick::Press(command(Key::F))),
            ],
        )?;
        let mut view_items: Vec<MenuItem> =
            Tab::ALL.into_iter().zip(TAB_KEYS).map(|(tab, key)| item(tab.label(), Pick::Press(command(key)))).collect();
        view_items.extend([
            item("Channel List", Pick::Press(command(Key::L))),
            item("Guide", Pick::Act(|_| Act::ToggleGuide)),
            item("Stream Info", Pick::Act(|_| Act::ToggleStats)),
            item("Mini Player", Pick::Act(|_| Act::ToggleMini)),
            item("Fill the Window", Pick::Act(|app| Act::Fill(!app.prefs.fill))),
        ]);
        let (tabs, rest) = view_items.split_at(Tab::ALL.len());
        let separator = (line(), line());
        let mut view_refs: Vec<&dyn muda::IsMenuItem> = tabs.iter().map(|i| i as &dyn muda::IsMenuItem).collect();
        view_refs.push(&separator.0);
        view_refs.extend(rest.iter().map(|i| i as &dyn muda::IsMenuItem));
        view_refs.push(&separator.1);
        // The system's own, so it doesn't add a second "Enter Full Screen" (⌃⌘F).
        let fullscreen = PredefinedMenuItem::fullscreen(None);
        view_refs.push(&fullscreen);
        let view = Submenu::with_items("View", true, &view_refs)?;
        // The same in the menu bar and on the Dock icon.
        let mut player = || {
            Submenu::with_items(
                "Playback",
                true,
                &[
                    &item("Play/Pause", Pick::Player(|_| Act::TogglePause)),
                    &item("Next Channel", Pick::Act(|_| Act::Step(1))),
                    &item("Previous Channel", Pick::Act(|_| Act::Step(-1))),
                    &item("Back to Live", Pick::Player(|_| Act::GoLive)),
                    &line(),
                    &item("Mute", Pick::Player(|_| Act::ToggleMute)),
                    &item("Record", Pick::Act(|_| Act::ToggleRecording)),
                ],
            )
        };
        let (playback, dock) = (player()?, player()?);
        let window = Submenu::with_items(
            "Window",
            true,
            &[
                &PredefinedMenuItem::minimize(None),
                &line(),
                &item("Main Window", Pick::Show),
                &PredefinedMenuItem::bring_all_to_front(None),
            ],
        )?;
        let repository = env!("CARGO_PKG_REPOSITORY");
        let help = Submenu::with_items(
            "Help",
            true,
            &[
                &item("Keyboard Shortcuts", Pick::Act(|_| Act::Settings(Some(SettingsPage::Keys)))),
                &item("haze on GitHub", Pick::Open(repository)),
                &item("Report a Problem…", Pick::Open(concat!(env!("CARGO_PKG_REPOSITORY"), "/issues"))),
                &item("Show the Log File", Pick::RevealLog),
            ],
        )?;
        let menu = Menu::with_items(&[&haze, &file, &edit, &view, &playback, &window, &help])?;
        menu.init_for_nsapp();
        window.set_as_windows_menu_for_nsapp();
        help.set_as_help_menu_for_nsapp();
        appkit::set_dock_menu(dock.ns_menu().cast());
        let (tx, picked) = channel();
        let ctx = ctx.clone();
        MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
            let Some((_, pick)) = picks.iter().find(|(id, _)| *id == event.id) else { return };
            if !pick.system_action().is_some_and(appkit::send_to_system_window) {
                let _ = tx.send(*pick);
                ctx.request_repaint();
            }
        }));
        Ok(Self { _menu: menu, _dock: dock, picked, events: Vec::new() })
    }
}

impl App {
    /// What was picked in the menus, done.
    pub(super) fn menu_bar_tick(&mut self, ctx: &egui::Context) {
        let picked: Vec<Pick> = self.menu_bar.iter().flat_map(|bar| bar.picked.try_iter()).collect();
        for pick in picked {
            let event = self.menu_pick(ctx, pick);
            if let Some(bar) = &mut self.menu_bar {
                bar.events.extend(event);
            }
        }
    }

    /// The key presses picked in the menus, into this frame's input: call before
    /// anything reads it.
    pub(super) fn menu_bar_input(&mut self, ctx: &egui::Context) {
        if let Some(bar) = &mut self.menu_bar {
            ctx.input_mut(|i| i.events.append(&mut bar.events));
        }
    }

    /// Do `pick`, or return the input that does it.
    fn menu_pick(&mut self, ctx: &egui::Context, pick: Pick) -> Option<Event> {
        log_debug!("menu: {pick:?}");
        match pick {
            Pick::Close => self.close_window(ctx),
            Pick::Show => appkit::show_app(),
            // egui reads the clipboard for it.
            Pick::Paste => ctx.send_viewport_cmd(ViewportCommand::RequestPaste),
            Pick::About => {
                self.full_window(ctx);
                self.apply(ctx, Act::Settings(Some(SettingsPage::About)));
            }
            Pick::Updates => {
                self.full_window(ctx);
                self.apply(ctx, Act::Settings(Some(SettingsPage::About)));
                self.apply(ctx, Act::CheckForUpdates);
            }
            Pick::Act(act) => {
                self.full_window(ctx);
                let act = act(self);
                self.apply(ctx, act);
            }
            Pick::Player(act) => {
                let act = act(self);
                self.apply(ctx, act);
            }
            Pick::Open(url) => ctx.open_url(egui::OpenUrl::new_tab(url)),
            Pick::RevealLog => self.apply(ctx, Act::RevealLog),
            Pick::Press(_) => {
                self.full_window(ctx);
                return pick.event();
            }
            _ => return pick.event(),
        }
        None
    }

    /// The full window on screen, where the settings and dialogs show.
    fn full_window(&mut self, ctx: &egui::Context) {
        appkit::show_app();
        ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
        if self.mini_on() {
            self.toggle_mini(ctx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_shortcut_has_its_menu_keys() {
        let mut keys = vec![
            command(Key::Comma),
            command(Key::R),
            command(Key::F),
            command(Key::L),
            command(Key::W),
            command(Key::N),
            KeyboardShortcut::new(Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::Z),
        ];
        keys.extend(TAB_KEYS.map(command));
        for keys in keys {
            assert!(accelerator(keys).is_some(), "{keys:?}");
        }
    }

    #[test]
    fn a_pick_is_the_key_press_the_window_knows() {
        for keys in [command(Key::F), command(Key::Num3), command(Key::Comma)] {
            let input = egui::RawInput { events: Pick::Press(keys).event().into_iter().collect(), ..Default::default() };
            let mut pressed = false;
            egui::Context::default().run_ui(input, |ui| pressed |= ui.input_mut(|i| i.consume_shortcut(&keys))).textures_delta.clear();
            assert!(pressed, "{keys:?}");
        }
    }
}
