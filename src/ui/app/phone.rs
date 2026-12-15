//! The phone remote's side in the app: started and stopped from the settings,
//! told what plays and what channels there are, and what the phone asks for
//! done as if pressed here.

use super::{Act, App, Playing};
use crate::phone::{Command, Phone};
use eframe::egui;
use serde_json::{Value, json};
use std::sync::Arc;

/// The phone remote while it's on, and what the page was last given.
#[derive(Default)]
pub struct Remote {
    pub server: Option<Phone>,
    /// What the channel list was made from: the source, the channels loaded, the
    /// favourites.
    listed: Option<(String, usize, u64)>,
    revision: u64,
    /// Why it couldn't start, for the settings.
    pub failed: Option<String>,
}

impl App {
    /// Start the phone remote (or stop it), as the setting says.
    pub(super) fn set_phone(&mut self, ctx: &egui::Context, on: bool) {
        self.prefs.update(|p| p.phone = on);
        self.phone.server = None;
        self.phone.listed = None;
        self.phone.failed = None;
        if !on {
            return;
        }
        let key = match &self.prefs.phone_key {
            Some(key) => key.clone(),
            None => {
                let key = crate::phone::new_key();
                self.prefs.update(|p| p.phone_key = Some(key.clone()));
                key
            }
        };
        let repaint = ctx.clone();
        match Phone::start(key, move || repaint.request_repaint()) {
            Ok(server) => self.phone.server = Some(server),
            Err(e) => {
                log_warn!("phone remote: {e}");
                self.phone.failed = Some(e);
            }
        }
    }

    /// A new link: the one shown so far stops working.
    pub(super) fn new_phone_link(&mut self, ctx: &egui::Context) {
        self.prefs.update(|p| p.phone_key = Some(crate::phone::new_key()));
        self.set_phone(ctx, true);
        self.show_toast("New link: scan the code again on your phone");
    }

    /// The link to open on the phone, while the remote is on.
    pub fn phone_link(&self) -> Option<String> {
        let server = self.phone.server.as_ref()?;
        Some(crate::phone::link(crate::phone::address()?, server.port, self.prefs.phone_key.as_deref()?))
    }

    /// What the phone asked for, as acts; and the page told what's on now.
    pub(super) fn poll_phone(&mut self) -> Vec<Act> {
        let Some(server) = &self.phone.server else { return Vec::new() };
        let acts = server
            .commands()
            .into_iter()
            .map(|c| match c {
                Command::TogglePause => Act::TogglePause,
                Command::Step(d) => Act::Step(d),
                Command::Volume(v) => Act::Volume(v),
                Command::ToggleMute => Act::ToggleMute,
                Command::GoLive => Act::GoLive,
                Command::Seek(d) => Act::Seek(d),
                Command::Play(key) => Act::PlayChannel(key),
            })
            .collect();
        let now = self.phone_now();
        let channels = self.phone_channels();
        if let Some(server) = &self.phone.server
            && let Ok(mut shown) = server.shown.lock()
        {
            shown.now = now;
            if let Some(channels) = channels {
                shown.channels = Arc::new(channels);
                shown.channels_revision = self.phone.revision;
            }
        }
        acts
    }

    fn phone_now(&self) -> Value {
        let player = self.session.player.as_ref();
        let key = match &self.session.playing {
            Some(Playing::Live { key } | Playing::Catchup { key, .. }) => Some(key.clone()),
            _ => None,
        };
        json!({
            "name": self.playing_name(),
            "programme": self.programme_playing().map(|p| p.title.clone()),
            "key": key,
            "paused": player.is_some_and(|p| p.paused()),
            "muted": self.prefs.muted,
            "volume": self.prefs.volume,
            "behind": self.behind_live().is_some() || matches!(self.session.playing, Some(Playing::Catchup { .. })),
        })
    }

    /// The channels for the page, when they changed since it was last given them.
    /// Hidden groups stay out (they may be behind a PIN).
    fn phone_channels(&mut self) -> Option<Value> {
        let catalog = self.catalog.ready();
        let source = self.source();
        let made_from = (source.map(|s| s.id.clone()).unwrap_or_default(), catalog.map_or(0, |c| c.channels.len()), self.marks.revision());
        if self.phone.listed.as_ref() == Some(&made_from) {
            return None;
        }
        let id = made_from.0.clone();
        let list: Vec<Value> = catalog
            .into_iter()
            .flat_map(|c| &c.channels)
            .filter(|c| !source.is_some_and(|s| s.hidden.contains(&c.group)))
            .map(|c| json!({"k": c.key, "n": c.name, "g": c.group, "f": self.marks.is_favorite(&id, &c.key)}))
            .collect();
        self.phone.listed = Some(made_from);
        self.phone.revision += 1;
        Some(Value::from(list))
    }
}
