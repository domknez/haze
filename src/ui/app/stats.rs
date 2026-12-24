//! The stream info panel (I): what the stream is, how it comes in and how it plays,
//! to tell a weak stream from a weak connection or a busy computer.

use super::App;
use crate::media::{Counts, Player, StreamInfo};
use crate::ui::style::{colors, metrics, typography};
use crate::ui::widgets;
use eframe::egui::{self, Align2};
use std::collections::VecDeque;
use std::time::{Duration, Instant};

/// The rates are worked out over about this long.
const WINDOW: Duration = Duration::from_secs(3);
/// How often the panel looks again.
const EVERY: Duration = Duration::from_millis(500);

/// The panel's state: recent counts, for the rates.
#[derive(Default)]
pub struct Stats {
    samples: VecDeque<(Instant, Counts)>,
}

impl Stats {
    /// Keep `counts` as of `at`; a new stream (counts gone back) starts over.
    fn sample(&mut self, at: Instant, counts: Counts) {
        if self.samples.back().is_some_and(|(_, c)| c.bytes > counts.bytes || c.shown > counts.shown) {
            self.samples.clear();
        }
        self.samples.push_back((at, counts));
        while self.samples.len() > 2 && self.samples.front().is_some_and(|(t, _)| at.duration_since(*t) > WINDOW) {
            self.samples.pop_front();
        }
    }

    /// Bits per second read and pictures per second shown, once there's enough to tell.
    fn rates(&self) -> Option<(f64, f64)> {
        let ((t0, a), (t1, b)) = (self.samples.front()?, self.samples.back()?);
        let secs = t1.duration_since(*t0).as_secs_f64();
        (secs >= 0.5).then(|| ((b.bytes - a.bytes) as f64 * 8.0 / secs, (b.shown - a.shown) as f64 / secs))
    }
}

/// `bits` per second, as people read it.
fn bitrate(bits: f64) -> String {
    if bits >= 1e6 { format!("{:.1} Mb/s", bits / 1e6) } else { format!("{:.0} kb/s", bits / 1e3) }
}

/// The panel's lines, label and value.
fn lines(info: &StreamInfo, counts: Counts, rates: Option<(f64, f64)>, behind: Option<f64>) -> Vec<(&'static str, String)> {
    let mut out = Vec::new();
    if let Some(codec) = &info.video_codec {
        let mut v = vec![codec.clone()];
        if info.height > 0 {
            v.push(format!("{}×{}", info.width, info.height));
        }
        if let Some(fps) = info.fps {
            v.push(format!("{} fps", (fps * 100.0).round() / 100.0));
        }
        if counts.shown > 0 {
            v.push(if counts.interlaced { "interlaced" } else { "progressive" }.into());
        }
        out.push(("Picture", v.join(" · ")));
        let decoder = match counts.gpu {
            Some(true) => format!("GPU ({})", Player::GPU_DECODER),
            Some(false) => "CPU".into(),
            None => "…".into(),
        };
        out.push(("Decoded on", decoder));
    }
    if let Some(codec) = &info.audio_codec {
        let channels = match info.audio_channels {
            1 => "mono".to_string(),
            2 => "stereo".to_string(),
            n => format!("{n} channels"),
        };
        let mut a = vec![codec.clone(), channels];
        if info.audio_rate > 0 {
            a.push(format!("{} kHz", (f64::from(info.audio_rate) / 100.0).round() / 10.0));
        }
        out.push(("Sound", a.join(" · ")));
    }
    let mut s: Vec<String> = info.format.iter().cloned().collect();
    if let Some((bits, _)) = rates {
        s.push(bitrate(bits));
    }
    if !s.is_empty() {
        out.push(("Stream", s.join(" · ")));
    }
    if info.video_codec.is_some() {
        let mut f = Vec::new();
        if let Some((_, fps)) = rates {
            f.push(format!("{fps:.0} shown a second"));
        }
        f.push(format!("{} dropped", counts.dropped));
        out.push(("Frames", f.join(" · ")));
    }
    if let Some(b) = behind.filter(|b| *b >= 1.0) {
        out.push(("Behind live", crate::ui::views::duration_text(b)));
    }
    out
}

impl App {
    pub(super) fn toggle_stats(&mut self) {
        self.stats = if self.stats.is_some() { None } else { Some(Stats::default()) };
    }

    /// The panel, at the top left of the picture, while it's on and something plays.
    pub fn stats_view(&mut self, ctx: &egui::Context, screen: egui::Rect) {
        let Some(stats) = &mut self.stats else { return };
        let Some(player) = &self.session.player else { return };
        stats.sample(Instant::now(), player.counts());
        ctx.request_repaint_after(EVERY);
        let mut rows = lines(&player.info(), player.counts(), stats.rates(), player.behind());
        rows.push(("Sound on", self.output.name().to_string()));
        let delay = self.picture_delay();
        if delay != 0 {
            rows.push(("Picture delay", format!("{delay:+} ms")));
        }
        let p = colors();
        let shown = self.panels.controls_shown;
        let left =
            screen.left() + metrics::GAP * 2.0 + if shown && self.panels.rail_open { metrics::RAIL_WIDTH + metrics::GAP } else { 0.0 };
        let top = if shown { screen.top() + metrics::GAP * 2.0 + metrics::TOP_BAR } else { screen.top() + 24.0 };
        egui::Area::new(egui::Id::unique("stream-info"))
            .order(egui::Order::Foreground)
            .pivot(Align2::LEFT_TOP)
            .fixed_pos(egui::pos2(left, top))
            .interactable(false)
            .show(ctx, |ui| {
                widgets::popover().inner_margin(egui::Margin::symmetric(14, 10)).show(ui, |ui| {
                    ui.label(egui::RichText::new("Stream info").font(typography::small_strong()).color(p.text));
                    ui.add_space(6.0);
                    egui::Grid::new("stream-info-rows").num_columns(2).spacing(egui::vec2(14.0, 4.0)).show(ui, |ui| {
                        for (label, value) in rows {
                            ui.label(egui::RichText::new(label).font(typography::meta()).color(p.faint));
                            ui.add(egui::Label::new(egui::RichText::new(value).font(typography::meta()).color(p.text)).extend());
                            ui.end_row();
                        }
                    });
                    ui.add_space(6.0);
                    ui.label(egui::RichText::new("I hides this").font(typography::meta()).color(p.faint));
                });
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn works_out_rates_over_the_window_and_starts_over_for_a_new_stream() {
        let mut s = Stats::default();
        let t = Instant::now();
        s.sample(t, Counts { bytes: 0, shown: 0, ..Counts::default() });
        assert_eq!(s.rates(), None, "one sample tells nothing");
        s.sample(t + Duration::from_secs(2), Counts { bytes: 1_000_000, shown: 100, ..Counts::default() });
        assert_eq!(s.rates(), Some((4_000_000.0, 50.0)));
        s.sample(t + Duration::from_secs(3), Counts { bytes: 10, shown: 1, ..Counts::default() });
        assert_eq!(s.rates(), None, "a new stream starts over");
    }

    #[test]
    fn says_what_the_stream_is() {
        let info = StreamInfo {
            video_codec: Some("H.264".into()),
            width: 1920,
            height: 1080,
            fps: Some(25.0),
            audio_codec: Some("AAC".into()),
            audio_channels: 2,
            audio_rate: 48000,
            format: Some("HLS".into()),
            ..StreamInfo::default()
        };
        let counts = Counts { shown: 10, dropped: 2, gpu: Some(false), interlaced: true, ..Counts::default() };
        let rows = lines(&info, counts, Some((6_250_000.0, 25.0)), Some(0.2));
        let text: Vec<String> = rows.iter().map(|(l, v)| format!("{l}: {v}")).collect();
        assert_eq!(
            text,
            [
                "Picture: H.264 · 1920×1080 · 25 fps · interlaced",
                "Decoded on: CPU",
                "Sound: AAC · stereo · 48 kHz",
                "Stream: HLS · 6.2 Mb/s",
                "Frames: 25 shown a second · 2 dropped",
            ]
        );
        assert_eq!(bitrate(800_000.0), "800 kb/s");
    }
}
