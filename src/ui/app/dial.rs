//! Picking a channel by its number, as on a TV remote. Digits typed show the number
//! and the channel it names; it plays after a short pause, on Enter, or at the fourth
//! digit. Backspace takes a digit back or, with none typed, goes back to the channel
//! watched before.

use super::App;
use crate::iptv::model::Channel;
use crate::ui::session::Playing;
use crate::ui::style::{colors, metrics, typography};
use crate::ui::widgets;
use eframe::egui::{self, Align2};
use std::time::{Duration, Instant};

/// How long after the last digit the channel plays.
const WAIT: Duration = Duration::from_millis(1500);
/// Digits a channel number can have; the last one plays it at once.
const MOST: usize = 4;
/// The number's box is at least this wide, and a channel's name at most.
const MIN_WIDTH: f32 = 120.0;
const NAME_WIDTH: f32 = 320.0;

/// The number being typed.
pub struct Dial {
    digits: String,
    at: Instant,
}

impl Dial {
    fn number(&self) -> Option<u32> {
        self.digits.parse().ok()
    }
}

/// The channel numbered `n` among `channels`, skipping those whose group doesn't show.
fn numbered(channels: &[Channel], n: u32, shows: impl Fn(&str) -> bool) -> Option<usize> {
    channels.iter().position(|c| c.number == Some(n) && shows(&c.group))
}

impl App {
    /// A digit typed.
    pub(super) fn dial_digit(&mut self, digit: u8) {
        let dial = self.dial.get_or_insert_with(|| Dial { digits: String::new(), at: Instant::now() });
        if dial.digits.len() < MOST {
            dial.digits.push(char::from(b'0' + digit));
        }
        dial.at = Instant::now();
    }

    /// Backspace: a digit back, or the channel watched before.
    pub(super) fn dial_back(&mut self, ctx: &egui::Context) {
        match &mut self.dial {
            Some(dial) => {
                dial.digits.pop();
                dial.at = Instant::now();
                if dial.digits.is_empty() {
                    self.dial = None;
                }
            }
            None => self.previous_channel(ctx),
        }
    }

    /// Play the channel typed, now.
    pub(super) fn dial_now(&mut self, ctx: &egui::Context) {
        let Some(n) = self.dial.take().and_then(|d| d.number()) else { return };
        match self.dialled(n) {
            Some(key) => self.play(ctx, Playing::Live { key }),
            None => self.show_toast(&format!("No channel {n}")),
        }
    }

    /// Each frame: play the channel once typing stopped, or look again when it will have.
    pub(super) fn dial_tick(&mut self, ctx: &egui::Context) {
        let Some(dial) = &self.dial else { return };
        let since = dial.at.elapsed();
        if since >= WAIT || dial.digits.len() >= MOST {
            self.dial_now(ctx);
        } else {
            ctx.request_repaint_after(WAIT - since);
        }
    }

    /// The key of the channel numbered `n`, unless it's in a hidden group.
    fn dialled(&self, n: u32) -> Option<String> {
        let channels = &self.catalog.ready()?.channels;
        numbered(channels, n, |g| self.browse.shows(g)).map(|i| channels[i].key.clone())
    }

    /// Back to the live channel watched before this one.
    pub(super) fn previous_channel(&mut self, ctx: &egui::Context) {
        let back = self
            .previous
            .clone()
            .filter(|key| self.catalog.ready().is_some_and(|c| c.channels.iter().any(|ch| &ch.key == key && self.browse.shows(&ch.group))));
        match back {
            Some(key) => self.play(ctx, Playing::Live { key }),
            None => self.show_toast("No channel watched before this one"),
        }
    }

    /// The number typed, at the top, with the channel it names.
    pub fn dial_view(&self, ctx: &egui::Context, screen: egui::Rect) {
        let Some(dial) = &self.dial else { return };
        let p = colors();
        let channels = self.catalog.ready().map_or(&[][..], |c| c.channels.as_slice());
        let name = dial.number().and_then(|n| numbered(channels, n, |g| self.browse.shows(g))).map(|i| channels[i].name.clone());
        let top = if self.panels.controls_shown { screen.top() + metrics::GAP * 2.0 + metrics::TOP_BAR } else { screen.top() + 24.0 };
        egui::Area::new(egui::Id::unique("dial"))
            .order(egui::Order::Tooltip)
            .pivot(Align2::CENTER_TOP)
            .fixed_pos(egui::pos2(screen.center().x, top))
            .show(ctx, |ui| {
                widgets::popover().inner_margin(egui::Margin::symmetric(22, 12)).show(ui, |ui| {
                    // Painted on one line each, never wrapped: the area would otherwise
                    // shrink around the number and break it over lines.
                    let typed = format!("{}{}", dial.digits, "–".repeat(MOST.min(3).saturating_sub(dial.digits.len())));
                    let number = ui.painter().layout_no_wrap(typed, typography::dial(), p.text);
                    let (text, color) = match &name {
                        Some(name) => (name.as_str(), p.dim),
                        None => ("No channel with this number", p.faint),
                    };
                    let line = widgets::ellipsize(ui, text, typography::secondary(), color, NAME_WIDTH);
                    let width = number.size().x.max(line.size().x).max(MIN_WIDTH);
                    let (r, _) = ui.allocate_exact_size(egui::vec2(width, number.size().y + 4.0 + line.size().y), egui::Sense::hover());
                    let below = r.top() + number.size().y + 4.0;
                    ui.painter().galley(egui::pos2(r.center().x - number.size().x / 2.0, r.top()), number, p.text);
                    ui.painter().galley(egui::pos2(r.center().x - line.size().x / 2.0, below), line, color);
                });
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn channel(number: Option<u32>, group: &str) -> Channel {
        Channel {
            key: format!("{number:?}{group}"),
            name: String::new(),
            number,
            logo: None,
            group: group.into(),
            url: String::new(),
            epg_id: None,
            catchup: None,
            user_agent: None,
            referrer: None,
            guide_shift: 0,
        }
    }

    #[test]
    fn finds_a_channel_by_number_outside_hidden_groups() {
        let channels = [channel(Some(1), "News"), channel(Some(2), "Adult"), channel(None, "News"), channel(Some(2), "Sport")];
        let shows = |g: &str| g != "Adult";
        assert_eq!(numbered(&channels, 1, shows), Some(0));
        assert_eq!(numbered(&channels, 2, shows), Some(3), "the hidden one is skipped");
        assert_eq!(numbered(&channels, 3, shows), None);
    }

    #[test]
    fn reads_the_digits_typed() {
        let dial = Dial { digits: "012".into(), at: Instant::now() };
        assert_eq!(dial.number(), Some(12));
    }
}
