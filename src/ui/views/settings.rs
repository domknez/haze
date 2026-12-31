//! The Settings window: its sections down the left (Appearance, Picture, Sources,
//! Hidden groups, Keyboard, Phone remote, About), the one picked on the right. ⌘, (Ctrl+,
//! elsewhere) or the gear opens it; Esc, ×, or a click beside it closes it.

use crate::settings::Appearance;
use crate::ui::app::{Act, App};
use crate::ui::icons::{self, Icon};
use crate::ui::style::{colors, metrics, typography};
use crate::ui::video::Shape;
use crate::ui::widgets;
use eframe::egui::{self, Align2, CornerRadius, Rect, Sense, Stroke, pos2, vec2};

const WIDTH: f32 = 680.0;
/// The column of sections.
const NAV: f32 = 168.0;
const HEIGHT: f32 = 460.0;
/// How far − and + move the guide, in minutes.
const GUIDE_STEP: i32 = 30;
/// The guide shifts listed go this far either way, in minutes (− and + go further).
const MOST_LISTED: i32 = 6 * 60;
/// The repository: source code, release notes, issues, the license.
const REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");
const WEBSITE: &str = "https://knez.dev";
/// Where haze can be supported (a tip, never asked for).
const SUPPORT: &str = "https://ko-fi.com/domknez";
/// What haze is, under its name in About.
const TAGLINE: &str = "A free and open source, lightweight IPTV player for M3U playlists and Xtream Codes logins.";

/// A section of the settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Page {
    #[default]
    Appearance,
    Picture,
    Recording,
    Sources,
    Groups,
    Keys,
    Phone,
    About,
}

impl Page {
    const ALL: [Page; 8] =
        [Page::Appearance, Page::Picture, Page::Recording, Page::Sources, Page::Groups, Page::Keys, Page::Phone, Page::About];

    fn label(self) -> &'static str {
        match self {
            Page::Appearance => "Appearance",
            Page::Picture => "Picture",
            Page::Recording => "Recording",
            Page::Sources => "Sources",
            Page::Groups => "Hidden groups",
            Page::Keys => "Keyboard",
            Page::Phone => "Phone remote",
            Page::About => "About",
        }
    }
}

impl App {
    /// The Settings window, centred over the dimmed app. Hidden while a dialog it
    /// opened (a source, the PIN) is up, and back after.
    pub fn settings_view(&mut self, ctx: &egui::Context, screen: Rect, page: Page, acts: &mut Vec<Act>) {
        if self.form.is_some() || self.pin.is_some() {
            return;
        }
        let p = colors();
        let width = WIDTH.min(screen.width() - 60.0);
        let height = HEIGHT.min(screen.height() - 140.0).max(240.0);
        let frame = widgets::popover().fill(p.glass_strong.to_opaque()).inner_margin(egui::Margin::same(14));
        let modal = egui::Modal::new(egui::Id::unique("settings")).frame(frame).backdrop_color(p.scrim).show(ctx, |ui| {
            ui.set_width(width);
            ui.horizontal(|ui| {
                ui.add_space(4.0);
                ui.label(egui::RichText::new("Settings").font(typography::heading()).color(p.text));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if widgets::icon_button(ui, Icon::Close, 28.0, p.faint, "Close (Esc)").clicked() {
                        acts.push(Act::Settings(None));
                    }
                });
            });
            ui.add_space(10.0);
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                ui.vertical(|ui| {
                    ui.set_width(NAV);
                    nav(ui, page, acts);
                });
                let (line, _) = ui.allocate_exact_size(vec2(21.0, height), Sense::hover());
                ui.painter().vline(line.center().x, line.y_range(), Stroke::new(1.0, p.line));
                ui.vertical(|ui| {
                    egui::ScrollArea::vertical()
                        .id_salt(("settings-page", page as u8))
                        .max_height(height)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                            ui.set_width(ui.available_width() - 10.0);
                            match page {
                                Page::Appearance => self.appearance_page(ui, acts),
                                Page::Picture => self.picture_page(ui, acts),
                                Page::Recording => self.recording_page(ui, acts),
                                Page::Sources => self.sources_page(ui, acts),
                                Page::Groups => self.groups_page(ui, acts),
                                Page::Keys => keys_page(ui),
                                Page::Phone => self.phone_page(ui, acts),
                                Page::About => self.about_page(ui, acts),
                            }
                            ui.add_space(8.0);
                        });
                });
            });
        });
        if modal.should_close() {
            acts.push(Act::Settings(None));
        }
    }

    fn appearance_page(&mut self, ui: &mut egui::Ui, acts: &mut Vec<Act>) {
        section(ui, "Theme");
        let options: Vec<(Appearance, Option<Icon>, &str)> =
            [(Appearance::System, Icon::Settings), (Appearance::Light, Icon::Sun), (Appearance::Dark, Icon::Moon)]
                .map(|(a, icon)| (a, Some(icon), a.label()))
                .into();
        if let Some(a) = widgets::segments(ui, "theme", &options, self.prefs.theme, ui.available_width()) {
            acts.push(Act::Theme(a));
        }
        note(ui, "System follows your computer's light or dark mode.");
    }

    fn picture_page(&mut self, ui: &mut egui::Ui, acts: &mut Vec<Act>) {
        section(ui, "Size");
        let fill = self.prefs.fill;
        if switch_row(ui, "Fill the window", "Cuts the edges of the picture instead of black bars (Z)", fill) {
            acts.push(Act::Fill(!fill));
        }
        section(ui, "Shape");
        let options: Vec<(Shape, Option<Icon>, &str)> = Shape::ALL.map(|s| (s, None, s.label())).into();
        if let Some(s) = widgets::segments(ui, "shape", &options, self.session.shape, ui.available_width()) {
            acts.push(Act::Shape(s));
        }
        note(ui, "For a stream that's stretched or squeezed: what plays now, until the next channel (A).");
        section(ui, "Sound and picture");
        let night = self.prefs.night;
        if switch_row(ui, "Night mode", "Loud scenes quieter, speech clearer, for late or low listening (N)", night) {
            acts.push(Act::Night(!night));
        }
        self.picture_delay_row(ui, acts);
        note(
            ui,
            &format!(
                "For {}, kept for it. The picture waits for the speaker: lips move before the sound? Delay the picture more ( ] ); after it, less ( [ ).",
                self.output.name()
            ),
        );
    }

    fn recording_page(&mut self, ui: &mut egui::Ui, acts: &mut Vec<Act>) {
        section(ui, "Folder");
        let folder = self.record_folder().map_or_else(|| "None yet".to_string(), |f| f.display().to_string());
        if button_row(ui, &folder, "Where recordings go", "Change…", false) {
            acts.push(Act::PickRecordFolder);
        }
        note(
            ui,
            "R records the channel that plays. Right-click a programme in the guide to record it, \
             in the background on a connection of its own, while haze runs.",
        );
    }

    fn sources_page(&mut self, ui: &mut egui::Ui, acts: &mut Vec<Act>) {
        let p = colors();
        section(ui, "Your sources");
        for (i, s) in self.sources.iter().enumerate() {
            let on = self.active == Some(i);
            let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 54.0), Sense::click());
            widgets::choice_named(&resp, &widgets::all_said(&[&s.name, &s.detail()]), on);
            if on || resp.hovered() {
                ui.painter().rect_filled(r, CornerRadius::same(10), if on { p.hl_strong } else { p.hl });
            }
            let tag = widgets::tag(
                ui.painter(),
                pos2(r.left() + 10.0, r.center().y),
                s.tag(),
                if on { p.accent } else { p.hl_strong },
                if on { p.on_accent } else { p.dim },
            );
            let x = tag.right() + 12.0;
            let w = r.right() - x - 90.0;
            let name = widgets::ellipsize(ui, &s.name, typography::small_strong(), p.text, w);
            ui.painter().galley(pos2(x, r.top() + 9.0), name, p.text);
            let detail = if on { format!("In use · {}", s.detail()) } else { s.detail() };
            let detail = widgets::ellipsize(ui, &detail, typography::meta(), p.faint, w);
            ui.painter().galley(pos2(x, r.top() + 30.0), detail, p.faint);
            let edit = Rect::from_center_size(pos2(r.right() - 56.0, r.center().y), vec2(30.0, 30.0));
            let remove = Rect::from_center_size(pos2(r.right() - 22.0, r.center().y), vec2(30.0, 30.0));
            let edit_resp = small_button(ui, edit, ("edit", i), Icon::Edit, "Edit", false);
            let remove_resp = small_button(ui, remove, ("remove", i), Icon::Trash, "Remove", true);
            if edit_resp.clicked() {
                acts.push(Act::EditSource(i));
            } else if remove_resp.clicked() {
                acts.push(Act::RemoveSource(i));
            } else if !on && resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text("Use this source").clicked() {
                acts.push(Act::SwitchSource(i));
            }
            ui.add_space(4.0);
        }
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            if widgets::pill(ui, Some(Icon::Plus), "Add source…", false).clicked() {
                acts.push(Act::AddSource);
            }
            if widgets::pill(ui, Some(Icon::Globe), "Free channels…", false).clicked() {
                acts.push(Act::AddFree);
            }
        });
        section(ui, "Move to another computer");
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            if widgets::pill(ui, Some(Icon::Update), "Export…", false).clicked() {
                acts.push(Act::ExportSettings);
            }
            if widgets::pill(ui, Some(Icon::File), "Import…", false).clicked() {
                acts.push(Act::ImportSettings);
            }
        });
        note(
            ui,
            "Sources, favourites, what you watched, reminders and settings in one file. \
             Passwords stay out: Xtream logins ask for theirs again. Importing adds to what's here.",
        );
        if self.source().is_none() {
            return;
        }
        section(ui, "Channels and guide");
        let status = if self.refresh.running() || self.catalog.is_loading() {
            "Loading…".to_string()
        } else {
            match self.refresh.loaded_at.and_then(|t| t.elapsed().ok()) {
                Some(age) => format!("Updated {}; again every six hours", crate::ui::app::ago(age)),
                None => "Loaded again every six hours".into(),
            }
        };
        if button_row(ui, "Refresh now", &status, "Refresh", false) {
            acts.push(Act::Refresh);
        }
        let shift = self.source().map_or(0, |s| s.guide_shift);
        let detail = if shift == 0 {
            "As the guide gives them. Move them when programmes start early or late".to_string()
        } else {
            format!("Moved {} from what the guide gives", shift_text(shift))
        };
        if let Some(to) = guide_times_row(ui, &detail, shift) {
            acts.push(Act::MoveGuide(to - shift));
        }
        if let Some(account) = self.catalog.ready().and_then(|c| c.account.clone()) {
            section(ui, "Account");
            let mut parts = vec![account.status.clone()];
            if let Some(e) = account.expires {
                let c = crate::iptv::time::civil(e);
                parts.push(format!("until {:02}/{:02}/{}", c.day, c.month, c.year));
            }
            if let (Some(a), Some(m)) = (account.active_connections, account.max_connections) {
                parts.push(format!("{a} of {m} connections in use"));
            }
            text_row(ui, "Provider account", &parts.join(" · "));
        }
    }

    fn groups_page(&mut self, ui: &mut egui::Ui, acts: &mut Vec<Act>) {
        let hidden = self.source().map_or(0, |s| s.hidden.len());
        section(ui, "This source");
        if hidden == 0 {
            text_row(ui, "No hidden groups", "Right-click a group in the list to hide it from lists, search and zapping");
        } else {
            let sub = if hidden == 1 { "1 group hidden".to_string() } else { format!("{hidden} groups hidden") };
            if switch_row(ui, "Show hidden groups", &sub, self.browse.show_hidden) {
                acts.push(Act::ShowHidden(!self.browse.show_hidden));
            }
        }
        section(ui, "PIN");
        let locked = self.prefs.pin.is_some();
        let (title, sub, button) = if locked {
            ("Locked with a PIN", "Asked for before hidden groups show", "Remove")
        } else {
            ("No PIN", "Hidden groups show for anyone who asks", "Set a PIN")
        };
        if button_row(ui, title, sub, button, false) {
            acts.push(Act::Pin(!locked));
        }
    }

    fn phone_page(&mut self, ui: &mut egui::Ui, acts: &mut Vec<Act>) {
        section(ui, "Phone remote");
        let on = self.prefs.phone;
        if switch_row(ui, "Control haze from your phone", "Channels, pause and volume from a page on your home network", on) {
            acts.push(Act::Phone(!on));
        }
        if let Some(why) = &self.phone.failed {
            note(ui, &format!("Couldn't start: {why}"));
            return;
        }
        if !on {
            note(ui, "Turn it on, then scan the code with the phone's camera. The phone has to be on the same Wi-Fi.");
            return;
        }
        let Some(link) = self.phone_link() else {
            note(ui, "This computer isn't on a home network right now.");
            return;
        };
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            qr_code(ui, &link, 168.0);
            ui.add_space(14.0);
            ui.vertical(|ui| {
                ui.label(egui::RichText::new("Scan with the phone's camera").font(typography::small_strong()).color(colors().text));
                ui.add_space(4.0);
                ui.label(egui::RichText::new(&link).font(typography::meta()).color(colors().dim));
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    if widgets::pill(ui, None, "Copy link", false).clicked() {
                        ui.ctx().copy_text(link.clone());
                    }
                    if widgets::pill(ui, None, "New link", false).clicked() {
                        acts.push(Act::NewPhoneLink);
                    }
                });
            });
        });
        ui.add_space(8.0);
        note(
            ui,
            "Only devices on your home network with this link get in. Hidden groups don't show on the phone. \
             New link stops the old one working, for a phone that shouldn't have it any more.",
        );
    }

    /// Who haze is (logo, version, what it is), updates, support, links and the log.
    fn about_page(&mut self, ui: &mut egui::Ui, acts: &mut Vec<Act>) {
        let p = colors();
        let version = crate::update::CURRENT;
        ui.add_space(14.0);
        card(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(16.0);
                ui.add(egui::Image::from_texture((self.logo.id(), vec2(64.0, 64.0))));
                ui.add_space(8.0);
                let (r, _) = ui.allocate_exact_size(vec2(140.0, 34.0), Sense::hover());
                let word = ui.painter().layout_no_wrap("haze".into(), typography::about_wordmark(), p.text);
                let under = ui.painter().layout_no_wrap("_".into(), typography::about_wordmark(), p.accent);
                let left = r.center().x - (word.size().x + under.size().x) / 2.0;
                let top = r.center().y - word.size().y / 2.0;
                let w = word.size().x;
                ui.painter().galley(pos2(left, top), word, p.text);
                ui.painter().galley(pos2(left + w, top), under, p.accent);
                ui.add_space(4.0);
                version_pill(ui, &format!("Version {version}"));
                ui.add_space(10.0);
                ui.add(egui::Label::new(egui::RichText::new(TAGLINE).font(typography::secondary()).color(p.dim)).wrap());
                ui.add_space(16.0);
            });
        });
        section(ui, "Updates");
        card(ui, |ui| {
            let title = format!("haze {version}");
            let (label, strong) = match self.updates.offer() {
                Some((_, true)) => ("Restart", true),
                Some(_) => ("Download", true),
                None => ("Check now", false),
            };
            if button_row(ui, &title, &self.updates.status(), label, strong) {
                acts.push(if strong { Act::InstallUpdate } else { Act::CheckForUpdates });
            }
            let detail = "New versions download in the background and install on restart";
            if switch_row(ui, "Update automatically", detail, self.updates.auto) {
                acts.push(Act::AutoUpdate(!self.updates.auto));
            }
        });
        section(ui, "Support");
        card(ui, |ui| {
            link_row(ui, Icon::Heart, "Support haze", "Ko-fi · a coffee keeps it going", SUPPORT);
        });
        section(ui, "Links");
        card(ui, |ui| {
            link_row(ui, Icon::Globe, "Website", "knez.dev", WEBSITE);
            link_row(ui, Icon::Code, "Source code", REPOSITORY.trim_start_matches("https://"), REPOSITORY);
            let notes = format!("{REPOSITORY}/releases/tag/v{version}");
            link_row(ui, Icon::Note, "What's new", &format!("haze {version}"), &notes);
            link_row(ui, Icon::Edit, "Report a problem", "GitHub issues · the log file helps", &format!("{REPOSITORY}/issues"));
            link_row(ui, Icon::Document, "License", "MIT · free to use, change and share", &format!("{REPOSITORY}/blob/main/LICENSE"));
        });
        section(ui, "Help");
        card(ui, |ui| {
            if button_row(ui, "Log file", "What happened with playback, sources and AirPlay", "Show", false) {
                acts.push(Act::RevealLog);
            }
        });
    }
}

/// `text` as a QR code, `size` points wide, dark on white whatever the theme
/// (cameras read it best so).
fn qr_code(ui: &mut egui::Ui, text: &str, size: f32) {
    let (r, _) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
    let Ok(code) = qrcodegen::QrCode::encode_text(text, qrcodegen::QrCodeEcc::Medium) else { return };
    let n = code.size();
    // A quiet zone of two modules around it.
    let module = size / (n + 4) as f32;
    let painter = ui.painter();
    painter.rect_filled(r, CornerRadius::same(8), egui::Color32::WHITE);
    for y in 0..n {
        for x in 0..n {
            if code.get_module(x, y) {
                let at = r.min + vec2((x + 2) as f32 * module, (y + 2) as f32 * module);
                painter.rect_filled(Rect::from_min_size(at, vec2(module + 0.3, module + 0.3)), 0.0, egui::Color32::BLACK);
            }
        }
    }
}

/// The sections down the left, the one picked inverted, and the version under them.
fn nav(ui: &mut egui::Ui, page: Page, acts: &mut Vec<Act>) {
    let p = colors();
    for pg in Page::ALL {
        let on = pg == page;
        let (r, resp) = ui.allocate_exact_size(vec2(NAV, 34.0), Sense::click());
        widgets::choice_named(&resp, pg.label(), on);
        let text = if on {
            ui.painter().rect_filled(r, CornerRadius::same(8), p.text);
            p.backdrop
        } else {
            if resp.hovered() {
                ui.painter().rect_filled(r, CornerRadius::same(8), p.hl);
            }
            if resp.hovered() { p.text } else { p.dim }
        };
        let font = if on { typography::small_strong() } else { typography::secondary() };
        ui.painter().text(pos2(r.left() + 10.0, r.center().y), Align2::LEFT_CENTER, pg.label(), font, text);
        if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() && !on {
            acts.push(Act::Settings(Some(pg)));
        }
        ui.add_space(1.0);
    }
    ui.add_space(12.0);
    ui.horizontal(|ui| {
        ui.add_space(10.0);
        ui.label(egui::RichText::new(format!("haze {}", crate::update::CURRENT)).font(typography::meta()).color(p.faint));
    });
}

fn keys_page(ui: &mut egui::Ui) {
    let p = colors();
    // ⌘ on macOS, Ctrl elsewhere.
    let cmd = if cfg!(target_os = "macos") { "⌘" } else { "Ctrl+" };
    let mut groups: Vec<(&str, Vec<(String, &str)>)> = vec![
        (
            "Watching",
            vec![
                ("↑ ↓".into(), "Previous / next channel"),
                ("← →".into(), "Back / ahead 10 seconds"),
                ("Space".into(), "Pause"),
                ("< >".into(), "Slower / faster (films, episodes, recordings)"),
                ("M".into(), "Mute"),
                ("N".into(), "Night mode"),
                ("[ ]".into(), "Picture earlier / later"),
                ("R".into(), "Record / stop recording"),
                (format!("{cmd}click"), "Watch a channel alongside (multiview)"),
            ],
        ),
        (
            "Picture",
            vec![
                ("F".into(), "Full screen"),
                ("P".into(), "Mini player"),
                ("Z".into(), "Fill the window"),
                ("A".into(), "Picture shape"),
                ("S".into(), "Save the picture (to Pictures)"),
                ("V".into(), "Multiview: picture in picture / side by side"),
            ],
        ),
        (
            "Finding",
            vec![
                ("L".into(), "Channel list"),
                ("G".into(), "Guide"),
                (format!("{cmd}F"), "Search (the guide too)"),
                (format!("{cmd}1–5"), "Tabs"),
                (format!("{cmd}R"), "Refresh the channels"),
                (format!("{cmd},"), "Settings"),
                ("Esc".into(), "Close what's on top"),
            ],
        ),
    ];
    if cfg!(target_os = "macos") {
        groups.push((
            "Window",
            vec![
                ("⌃⌘F".into(), "Full screen"),
                ("⌘W".into(), "Close the window: playing stops, haze stays in the Dock"),
                ("⌘N".into(), "Bring the window back"),
                ("⌘M".into(), "Minimize"),
                ("⌘H".into(), "Hide haze"),
                ("⌘Q".into(), "Quit"),
            ],
        ));
    }
    for (title, keys) in groups {
        section(ui, title);
        for (k, what) in keys {
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
            ui.painter().text(pos2(r.left() + 10.0, r.center().y), Align2::LEFT_CENTER, what, typography::secondary(), p.text);
            let key = ui.painter().layout_no_wrap(k, typography::meta(), p.text);
            let cap =
                Rect::from_min_size(pos2(r.right() - 10.0 - key.size().x - 16.0, r.center().y - 12.0), vec2(key.size().x + 16.0, 24.0));
            ui.painter().rect_filled(cap, CornerRadius::same(6), p.hl);
            ui.painter().galley(cap.center() - key.size() / 2.0, key, p.text);
        }
    }
}

/// A small heading over a group of settings.
fn section(ui: &mut egui::Ui, text: &str) {
    ui.add_space(14.0);
    ui.horizontal(|ui| {
        ui.add_space(4.0);
        ui.label(egui::RichText::new(text.to_uppercase()).font(typography::meta()).color(colors().faint));
    });
    ui.add_space(8.0);
}

/// A line of explanation under a setting.
fn note(ui: &mut egui::Ui, text: &str) {
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.add_space(4.0);
        ui.add(egui::Label::new(egui::RichText::new(text).font(typography::meta()).color(colors().faint)).wrap());
    });
}

/// A setting's name and a line under it, in a row of `r`.
fn row_text(ui: &egui::Ui, r: Rect, title: &str, detail: &str, room: f32) {
    let p = colors();
    let w = r.width() - room - 20.0;
    let t = widgets::ellipsize(ui, title, typography::small_strong(), p.text, w);
    ui.painter().galley(pos2(r.left() + 10.0, r.top() + 9.0), t, p.text);
    let d = widgets::ellipsize(ui, detail, typography::meta(), p.faint, w);
    ui.painter().galley(pos2(r.left() + 10.0, r.top() + 29.0), d, p.faint);
}

/// A setting with nothing to change.
fn text_row(ui: &mut egui::Ui, title: &str, detail: &str) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 52.0), Sense::hover());
    row_text(ui, r, title, detail, 0.0);
}

/// A setting with a switch; true when clicked.
fn switch_row(ui: &mut egui::Ui, title: &str, detail: &str, on: bool) -> bool {
    let p = colors();
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 52.0), Sense::click());
    widgets::switch_named(&resp, &widgets::all_said(&[title, detail]), on);
    if resp.hovered() {
        ui.painter().rect_filled(r, CornerRadius::same(10), p.hl);
    }
    row_text(ui, r, title, detail, 56.0);
    widgets::switch(
        ui,
        resp.id.with("switch"),
        Rect::from_min_size(pos2(r.right() - 10.0 - 38.0, r.center().y - 11.0), vec2(38.0, 22.0)),
        on,
    );
    resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

/// A setting with a button at its end; true when the button is clicked.
fn button_row(ui: &mut egui::Ui, title: &str, detail: &str, label: &str, strong: bool) -> bool {
    let p = colors();
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 52.0), Sense::hover());
    let fg = if strong { p.on_accent } else { p.text };
    let galley = ui.painter().layout_no_wrap(label.to_string(), typography::small_strong(), fg);
    let button =
        Rect::from_min_size(pos2(r.right() - 10.0 - galley.size().x - 28.0, r.center().y - 15.0), vec2(galley.size().x + 28.0, 30.0));
    row_text(ui, r, title, detail, button.width() + 10.0);
    let resp = ui.interact(button, ui.scope_id().with(("button", title)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    widgets::button_named(&resp, &format!("{label}: {title}"));
    let fill = match (strong, resp.hovered()) {
        (true, h) => {
            if h {
                p.accent.gamma_multiply(0.9)
            } else {
                p.accent
            }
        }
        (false, true) => p.hl_strong,
        (false, false) => p.hl,
    };
    ui.painter().rect_filled(button, CornerRadius::same(metrics::CONTROL_RADIUS), fill);
    ui.painter().galley(button.center() - galley.size() / 2.0, galley, fg);
    resp.clicked()
}

/// A group of rows on a raised panel.
fn card(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new().fill(colors().hl).corner_radius(CornerRadius::same(metrics::PANEL_RADIUS)).inner_margin(egui::Margin::same(4)).show(
        ui,
        |ui| {
            ui.set_width(ui.available_width());
            add(ui);
        },
    );
}

/// "Version 0.1.21" in a pill, centred.
fn version_pill(ui: &mut egui::Ui, text: &str) {
    let p = colors();
    let galley = ui.painter().layout_no_wrap(text.to_string(), typography::meta(), p.dim);
    let (r, _) = ui.allocate_exact_size(galley.size() + vec2(20.0, 8.0), Sense::hover());
    ui.painter().rect(r, CornerRadius::same(u8::MAX), p.hl_strong, Stroke::new(1.0, p.line), egui::StrokeKind::Inside);
    ui.painter().galley(r.center() - galley.size() / 2.0, galley, p.dim);
}

/// A row that opens `url` in the browser: an icon, its name, where it leads.
fn link_row(ui: &mut egui::Ui, icon: Icon, title: &str, shown: &str, url: &str) {
    let p = colors();
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::click());
    widgets::button_named(&resp, title);
    let resp = resp.on_hover_text(url).on_hover_cursor(egui::CursorIcon::PointingHand);
    let painter = ui.painter();
    if resp.hovered() {
        painter.rect_filled(r, CornerRadius::same(metrics::CONTROL_RADIUS), p.hl_strong);
    }
    icons::paint(painter, Rect::from_center_size(pos2(r.left() + 20.0, r.center().y), vec2(15.0, 15.0)), icon, p.dim);
    let t = widgets::ellipsize(ui, title, typography::small_strong(), p.text, 170.0);
    painter.galley(pos2(r.left() + 40.0, r.center().y - t.size().y / 2.0), t, p.text);
    let arrow = Rect::from_center_size(pos2(r.right() - 18.0, r.center().y), vec2(12.0, 12.0));
    icons::paint(painter, arrow, Icon::External, if resp.hovered() { p.text } else { p.faint });
    let galley = painter.layout_no_wrap(shown.to_string(), typography::meta(), p.faint);
    if galley.size().x <= r.width() - 40.0 - 180.0 - 30.0 {
        painter.galley(pos2(arrow.left() - 8.0 - galley.size().x, r.center().y - galley.size().y / 2.0), galley, p.faint);
    }
    if resp.clicked() {
        ui.ctx().open_url(egui::OpenUrl::new_tab(url));
    }
}

/// Show the log file in the file manager (its folder on Linux).
pub fn reveal_log() {
    let Some(path) = crate::log::file_path() else { return };
    let opened = if cfg!(target_os = "macos") {
        std::process::Command::new("open").arg("-R").arg(&path).spawn()
    } else if cfg!(windows) {
        std::process::Command::new("explorer").arg(format!("/select,{}", path.display())).spawn()
    } else {
        std::process::Command::new("xdg-open").arg(path.parent().unwrap_or(&path)).spawn()
    };
    if let Err(e) = opened {
        crate::log_warn!("could not show {}: {e}", path.display());
    }
}

/// Minutes as `+1 h 30 min`, `−30 min`, or `as given` for none.
fn shift_text(minutes: i32) -> String {
    if minutes == 0 {
        return "as given".into();
    }
    let sign = if minutes > 0 { "+" } else { "−" };
    let (h, m) = (minutes.abs() / 60, minutes.abs() % 60);
    match (h, m) {
        (0, m) => format!("{sign}{m} min"),
        (h, 0) => format!("{sign}{h} h"),
        (h, m) => format!("{sign}{h} h {m} min"),
    }
}

/// "Guide times": − and + at its end with the shift between, in a box of its own
/// width so the buttons stay put; a click on the shift lists the usual ones. The
/// shift picked, when one is.
fn guide_times_row(ui: &mut egui::Ui, detail: &str, shift: i32) -> Option<i32> {
    let p = colors();
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 52.0), Sense::hover());
    let widest = ui.painter().layout_no_wrap(shift_text(-(11 * 60 + 30)), typography::small_strong(), p.text).size().x;
    let plus = Rect::from_center_size(pos2(r.right() - 24.0, r.center().y), vec2(30.0, 30.0));
    let slot = Rect::from_min_max(pos2(plus.left() - 6.0 - widest - 36.0, plus.top()), pos2(plus.left() - 6.0, plus.bottom()));
    let minus = Rect::from_center_size(pos2(slot.left() - 6.0 - 15.0, r.center().y), vec2(30.0, 30.0));
    row_text(ui, r, "Guide times", detail, r.right() - minus.left() + 10.0);
    let mut picked = None;
    if small_button(ui, minus, ("guide-times", 0), Icon::Minus, "30 minutes earlier", false).clicked() {
        picked = Some(shift - GUIDE_STEP);
    }
    if small_button(ui, plus, ("guide-times", 1), Icon::Plus, "30 minutes later", false).clicked() {
        picked = Some(shift + GUIDE_STEP);
    }
    let value = ui.interact(slot, ui.scope_id().with("guide-times-value"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    widgets::button_named(&value, &format!("Guide times: {}", shift_text(shift)));
    let open = egui::Popup::is_id_open(ui.ctx(), egui::Popup::default_response_id(&value));
    ui.painter().rect_filled(slot, CornerRadius::same(8), if value.hovered() || open { p.hl_strong } else { p.hl });
    let text = ui.painter().layout_no_wrap(shift_text(shift), typography::small_strong(), p.text);
    let chevrons = Rect::from_center_size(pos2(slot.right() - 14.0, slot.center().y), vec2(10.0, 10.0));
    ui.painter().galley(pos2(slot.left() + 12.0, slot.center().y - text.size().y / 2.0), text, p.text);
    icons::paint(ui.painter(), chevrons, Icon::Chevrons, p.dim);
    let opening = value.clicked();
    egui::Popup::menu(&value).width(slot.width() + 60.0).show(|ui| {
        egui::ScrollArea::vertical().max_height(240.0).show(ui, |ui| {
            for minutes in (-MOST_LISTED..=MOST_LISTED).step_by(GUIDE_STEP as usize) {
                let label = if minutes == 0 { "As given".to_string() } else { shift_text(minutes) };
                let item = ui.selectable_label(minutes == shift, egui::RichText::new(label).font(typography::secondary()));
                if opening && minutes == shift {
                    item.scroll_to_me(Some(egui::Align::Center));
                }
                if item.clicked() {
                    picked = Some(minutes);
                }
            }
        });
    });
    picked
}

/// A small icon button at `r`; `danger` reddens it on hover.
fn small_button(ui: &egui::Ui, r: Rect, salt: (&str, usize), icon: Icon, tip: &str, danger: bool) -> egui::Response {
    let p = colors();
    let resp = ui.interact(r, ui.scope_id().with(salt), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(tip);
    widgets::button_named(&resp, tip);
    if resp.hovered() {
        ui.painter().rect_filled(r, CornerRadius::same(8), p.hl_strong);
    }
    let color = if resp.hovered() && danger {
        p.danger
    } else if resp.hovered() {
        p.text
    } else {
        p.dim
    };
    icons::paint(ui.painter(), r.shrink(8.0), icon, color);
    resp
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn says_how_far_the_guide_moved() {
        assert_eq!(shift_text(0), "as given");
        assert_eq!(shift_text(60), "+1 h");
        assert_eq!(shift_text(-30), "−30 min");
        assert_eq!(shift_text(-90), "−1 h 30 min");
    }
}
