//! What the viewer did this frame, and what it does: [`App::apply`] sends each
//! action to the part of the app it concerns.

use super::{App, Playing, Tab, Timer};
use crate::iptv::model::{Programme, Shelf};
use crate::library::Checked;
use crate::output::Output;
use crate::settings::Appearance;
use crate::ui::views::add_source::SourceForm;
use crate::ui::views::pin::{PinDialog, Purpose as PinPurpose};
use eframe::egui::{self, ViewportCommand};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Popup {
    Outputs,
    Sources,
    AudioTracks,
    Sleep,
    /// How fast it plays.
    Speed,
    /// The reminders set, from the guide.
    Reminders,
    /// The programmes to be recorded, and those being recorded.
    Recordings,
    /// Which channels the guide shows.
    GuideChannels,
}

/// What the viewer did this frame; applied after drawing.
pub enum Act {
    PlayChannel(String),
    PlayMovie(String),
    /// Show the episodes of a series (its index in the catalog), or go back to the
    /// series.
    OpenSeries(Option<usize>),
    /// An episode of the open series, by its index there.
    PlayEpisode(usize),
    /// Watch a live channel beside what's on (multiview).
    AddTile(String),
    /// Bring a channel watched beside into focus, with its sound.
    FocusTile(String),
    /// Stop watching a channel among the others.
    CloseTile(String),
    /// Watch one of the channels alone.
    Solo(String),
    /// Open a series (its index in the catalog) and carry on with the episode
    /// watched last.
    CarryOn(usize),
    PlayCatchup(String, Programme),
    /// Be reminded of a programme still to come on a channel, or not any more.
    Remind(String, Programme),
    /// Record a programme on now or still to come on a channel, or not any more.
    Record(String, Programme),
    /// Pick the folder recordings go into.
    PickRecordFolder,
    /// Watch the programme of the reminder shown (true), or let it go.
    AnswerReminder(bool),
    GoLive,
    TogglePause,
    /// Pause (true) or play on (false); nothing when it already is.
    Pause(bool),
    /// Step through the list on screen: -1 previous, +1 next.
    Step(i32),
    /// A digit of a channel number typed.
    Dial(u8),
    /// Backspace: a digit back, or the channel watched before.
    DialBack,
    /// Enter: play the channel number typed now.
    DialNow,
    /// Show or hide the stream info panel.
    ToggleStats,
    /// Move the guide's times this many minutes later (earlier when negative).
    MoveGuide(i32),
    ToggleFavorite(String),
    /// Move a favourite (the first key) just before the second, or after it.
    MoveFavorite(String, String, bool),
    /// Show the favourites in the guide (None), or a group of channels (all of them
    /// when that's None too).
    GuideChannels(Option<Option<String>>),
    Tab(Tab),
    Group(Option<String>),
    /// Show what was left part of the way through, among the movies or the series.
    Continuing,
    /// Put a playlist group with the channels, movies or series; None leaves it to
    /// what it looks like.
    Shelve(String, Option<Shelf>),
    /// Hide a group (true) or show it again.
    Hide(String, bool),
    /// Show hidden groups (asking for the PIN, if one is set), or hide them again.
    ShowHidden(bool),
    /// Set a PIN for hidden groups, or remove it (asking for it).
    Pin(bool),
    SwitchSource(usize),
    /// Load the channels and the guide of the source in use again.
    Refresh,
    /// Set the sleep timer, or turn it off.
    Sleep(Option<Timer>),
    Popup(Option<Popup>),
    /// Open the settings at a section, or close them (None).
    Settings(Option<crate::ui::views::SettingsPage>),
    /// Open the settings where they were left, or close them.
    ToggleSettings,
    Output(Output),
    Volume(f32),
    /// Change the picture delay of the output in use by this many milliseconds;
    /// None sets it back to zero.
    PictureDelay(Option<i32>),
    ToggleMute,
    ToggleFullscreen,
    /// Go to the mini player, or back to the full window.
    ToggleMini,
    /// Fill the window with the picture (its edges cut), or show it whole.
    Fill(bool),
    /// The phone remote on or off …
    Phone(bool),
    /// … and a new link for it.
    NewPhoneLink,
    /// Write the settings worth taking to another computer to a file …
    ExportSettings,
    /// … and take such a file in.
    ImportSettings,
    /// Play films, episodes and recordings this many times as fast.
    Speed(f64),
    /// Save the picture showing now as a PNG.
    SavePicture,
    /// Night mode on or off: loud sound down, speech up.
    Night(bool),
    /// Multiview: the channel in focus big and the others small in its corner, or
    /// all side by side.
    Inset(bool),
    /// Draw the picture in this shape until something else plays.
    Shape(crate::ui::video::Shape),
    ToggleRail,
    /// Open or close the guide.
    ToggleGuide,
    /// Record the live channel (a folder is asked for first), or stop recording.
    ToggleRecording,
    /// Show or hide the column of groups.
    ToggleGroups,
    Theme(Appearance),
    AddSource,
    /// Add one of the public lists of free channels.
    AddFree,
    EditSource(usize),
    RemoveSource(usize),
    /// A source checked and ready to save, with what it offers.
    SourceSaved(Box<Checked>),
    AudioTrack(usize),
    /// Show the subtitle track at this stream index, or none.
    SubtitleTrack(Option<usize>),
    Seek(f64),
    AutoUpdate(bool),
    CheckForUpdates,
    /// Show the log file in the file manager.
    RevealLog,
    /// The top bar's update button: install and restart, or open the download page.
    InstallUpdate,
}

impl App {
    pub fn apply(&mut self, ctx: &egui::Context, act: Act) {
        match act {
            Act::PlayChannel(key) => self.play(ctx, Playing::Live { key }),
            Act::PlayMovie(key) => self.play(ctx, Playing::Movie { key }),
            Act::OpenSeries(Some(i)) => self.open_series(ctx, i),
            Act::OpenSeries(None) => self.browse.close_series(),
            Act::PlayEpisode(i) => self.play_episode(ctx, i),
            Act::CarryOn(i) => self.carry_on_series(ctx, i),
            Act::AddTile(key) => self.add_tile(ctx, key),
            Act::FocusTile(key) => self.focus_tile(key),
            Act::CloseTile(key) => self.close_tile(&key),
            Act::Solo(key) => self.solo(key),
            Act::PlayCatchup(key, programme) => self.play(ctx, Playing::Catchup { key, programme }),
            Act::Remind(key, programme) => self.toggle_reminder(&key, &programme),
            Act::Record(key, programme) => self.toggle_scheduled(&key, &programme),
            Act::PickRecordFolder => self.ask_for_folder(ctx, super::record::FolderFor::Recordings),
            Act::AnswerReminder(watch) => self.answer_reminder(ctx, watch),
            Act::GoLive => self.go_live(ctx),
            Act::TogglePause => self.set_paused(!self.session.paused()),
            Act::Pause(paused) => self.set_paused(paused),
            Act::Step(d) => self.step(ctx, d),
            Act::Dial(digit) => self.dial_digit(digit),
            Act::DialBack => self.dial_back(ctx),
            Act::DialNow => self.dial_now(ctx),
            Act::ToggleStats => self.toggle_stats(),
            Act::MoveGuide(minutes) => self.move_guide(minutes),
            Act::Seek(delta) => self.seek(delta),
            Act::AudioTrack(stream) => self.audio_track(stream),
            Act::SubtitleTrack(stream) => self.subtitle_track(stream),
            Act::Output(o) => self.set_output(o),
            Act::Volume(v) => self.set_volume(v),
            Act::ToggleMute => self.toggle_mute(),
            Act::PictureDelay(change) => self.change_picture_delay(change),
            Act::ToggleFavorite(key) => self.toggle_favorite(&key),
            Act::MoveFavorite(key, target, after) => self.move_favorite(&key, &target, after),
            Act::Tab(t) => self.show_tab(t),
            Act::Group(g) => self.pick_group(g),
            Act::Continuing => self.browse.pick_continuing(),
            Act::Shelve(group, shelf) => self.shelve(ctx, group, shelf),
            Act::Hide(group, hide) => self.hide(group, hide),
            Act::ShowHidden(show) => self.ask_show_hidden(show),
            Act::Pin(set) => self.ask_pin(set),
            Act::SwitchSource(i) => self.pick_source(ctx, i),
            Act::Sleep(timer) => {
                self.panels.popup = None;
                self.set_sleep(timer);
            }
            Act::Refresh => {
                self.panels.popup = None;
                self.start_refresh(ctx, true);
            }
            Act::AddSource => self.open_form(SourceForm::new()),
            Act::AddFree => self.open_form(SourceForm::free()),
            Act::EditSource(i) => {
                if let Some(form) = self.sources.get(i).map(SourceForm::edit) {
                    self.open_form(form);
                }
            }
            Act::RemoveSource(i) => self.remove_source(ctx, i),
            Act::SourceSaved(checked) => self.save_source(ctx, *checked),
            Act::Popup(p) => self.toggle_popup(p),
            Act::Settings(page) => self.show_settings(page),
            Act::ToggleSettings => {
                let page = if self.panels.settings.is_some() { None } else { Some(self.settings_page) };
                self.show_settings(page);
            }
            Act::ToggleRail => self.panels.rail_open = !self.panels.rail_open,
            Act::ToggleGroups => self.panels.groups_open = !self.panels.groups_open,
            Act::ToggleGuide => self.toggle_guide(),
            Act::ToggleRecording => self.toggle_recording(ctx),
            Act::GuideChannels(pick) => self.guide_channels(pick),
            Act::ToggleMini => self.toggle_mini(ctx),
            Act::Fill(fill) => {
                self.prefs.update(|p| p.fill = fill);
                self.show_toast(if fill { "Picture fills the window" } else { "Whole picture" });
            }
            Act::SavePicture => self.save_picture(),
            Act::Speed(speed) => self.set_speed(speed),
            Act::Phone(on) => self.set_phone(ctx, on),
            Act::NewPhoneLink => self.new_phone_link(ctx),
            Act::ExportSettings => self.export_settings(ctx),
            Act::ImportSettings => self.import_settings(ctx),
            Act::Night(on) => {
                self.prefs.update(|p| p.night = on);
                if let Some(p) = &self.session.player {
                    p.set_night(on);
                }
                self.show_toast(if on { "Night mode: loud scenes quieter, speech clearer" } else { "Night mode off" });
            }
            Act::Inset(inset) => {
                self.set_inset(inset);
                self.show_toast(if inset { "Picture in picture" } else { "Side by side" });
            }
            Act::Shape(shape) => {
                self.session.shape = shape;
                let until = if shape == crate::ui::video::Shape::AsBroadcast { "" } else { " until the next channel" };
                self.show_toast(&format!("Picture shape: {}{until}", shape.label()));
            }
            Act::ToggleFullscreen => {
                // From the mini player, full screen goes through the full window.
                if self.mini_on() {
                    self.toggle_mini(ctx);
                }
                let full = ctx.input(|i| i.viewport().fullscreen.unwrap_or(false));
                ctx.send_viewport_cmd(ViewportCommand::Fullscreen(!full));
            }
            Act::Theme(t) => self.prefs.update(|p| p.theme = t),
            Act::AutoUpdate(on) => {
                self.updates.auto = on;
                self.prefs.update(|p| p.auto_update = on);
            }
            Act::CheckForUpdates => self.updates.check_now(ctx),
            Act::RevealLog => crate::ui::views::reveal_log(),
            Act::InstallUpdate => self.install_update(ctx),
        }
    }

    /// Open a menu, or close it when it's the one open. None closes any.
    fn toggle_popup(&mut self, popup: Option<Popup>) {
        let panels = &mut self.panels;
        panels.popup = if panels.popup == popup { None } else { popup };
        // Look again for speakers that went quiet (after sleep, a network change).
        if panels.popup == Some(Popup::Outputs)
            && let Some(d) = &self.discovery
        {
            d.refresh();
        }
    }

    fn open_form(&mut self, form: SourceForm) {
        self.panels.popup = None;
        self.form = Some(form);
    }

    fn show_tab(&mut self, tab: Tab) {
        self.prefs.update(|p| p.tab = Some(tab.key().to_string()));
        self.browse.tab = tab;
        self.panels.rail_open = true;
        self.panels.popup = None;
    }

    /// Open the settings at `page`, or close them.
    fn show_settings(&mut self, page: Option<crate::ui::views::SettingsPage>) {
        self.panels.popup = None;
        self.panels.settings = page;
        if let Some(page) = page {
            self.settings_page = page;
        }
    }

    fn toggle_guide(&mut self) {
        let panels = &mut self.panels;
        panels.settings = None;
        panels.guide_open = !panels.guide_open;
        panels.guide_jump = panels.guide_open;
        panels.popup = None;
    }

    /// Show the favourites in the guide (None), or a group of channels.
    fn guide_channels(&mut self, pick: Option<Option<String>>) {
        self.panels.popup = None;
        self.panels.guide_jump = true;
        self.panels.guide_favorites = pick.is_none();
        self.browse.group_filter.clear();
        if let Some(g) = pick {
            self.prefs.update(|p| p.group = g.clone());
            self.browse.channels.picked = g;
        }
    }

    /// Show hidden groups, asking for the PIN first when there is one.
    fn ask_show_hidden(&mut self, show: bool) {
        self.panels.popup = None;
        if show && self.prefs.pin.is_some() {
            self.pin = Some(PinDialog::new(PinPurpose::Unlock));
        } else {
            self.show_hidden(show);
        }
    }

    /// Set a PIN, or remove the one set.
    fn ask_pin(&mut self, set: bool) {
        self.panels.popup = None;
        self.pin = Some(PinDialog::new(if set { PinPurpose::Set } else { PinPurpose::Remove }));
    }

    /// Install the update and restart, or open the download page.
    fn install_update(&mut self, ctx: &egui::Context) {
        if let Some(restart) = self.updates.act(ctx) {
            self.keep_progress();
            crate::update::relaunch(&restart);
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
    }
}
