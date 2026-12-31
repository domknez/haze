//! The windows that install haze on Windows and take it off again (`crate::install`
//! does the work): one question, then what came of it. The installer (`haze-setup`)
//! and `haze.exe --uninstall` both show it.

use super::style::{self, colors, typography};
use super::widgets;
use crate::install;
use eframe::egui::{self, Align2, CornerRadius, Rect, RichText, Sense, Ui, Vec2, ViewportCommand, pos2, vec2};
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, channel};

const SIZE: [f32; 2] = [420.0, 460.0];
const LOGO: f32 = 64.0;
const ROW_WIDTH: f32 = 300.0;

#[derive(Clone, Copy, PartialEq)]
enum Job {
    Install,
    Uninstall,
}

enum Step {
    Ask,
    Working(Receiver<Result<Option<PathBuf>, String>>),
    /// Done; the installed executable, when installing.
    Done(Option<PathBuf>),
}

struct Setup {
    job: Job,
    /// What gets installed: the release's Windows zip.
    zip: &'static [u8],
    step: Step,
    /// The version that was there when the window opened.
    installed: Option<String>,
    desktop: bool,
    error: Option<String>,
    logo: egui::TextureHandle,
    dark: Option<bool>,
}

/// The installer, with `zip` inside: with a window, or without (`--quiet`).
pub fn install(zip: &'static [u8]) -> eframe::Result {
    if std::env::args().any(|a| a == install::QUIET_ARG) {
        quietly(install::install(zip, false).map(drop));
        return Ok(());
    }
    window(Job::Install, zip)
}

/// `haze --uninstall`, the same way.
pub fn uninstall(quiet: bool) -> bool {
    if quiet {
        quietly(install::uninstall());
    } else if let Err(e) = window(Job::Uninstall, &[]) {
        quietly(Err(e.to_string()));
    }
    true
}

/// Without a window, the exit code says whether it worked.
fn quietly(done: Result<(), String>) {
    if let Err(e) = done {
        eprintln!("haze: {e}");
        install::note(&e);
        std::process::exit(1);
    }
}

fn window(job: Job, zip: &'static [u8]) -> eframe::Result {
    let title = if job == Job::Install { "Install haze" } else { "Uninstall haze" };
    let viewport = egui::ViewportBuilder::default()
        .with_title(title)
        .with_inner_size(SIZE)
        .with_resizable(false)
        .with_maximize_button(false)
        .with_icon(std::sync::Arc::new(crate::icon::window_icon()));
    let options = eframe::NativeOptions { viewport, centered: true, ..Default::default() };
    eframe::run_native(title, options, Box::new(move |cc| Ok(Box::new(Setup::new(&cc.egui_ctx, job, zip)))))
}

impl Setup {
    fn new(ctx: &egui::Context, job: Job, zip: &'static [u8]) -> Self {
        style::install_fonts(ctx);
        Self {
            job,
            zip,
            step: Step::Ask,
            installed: install::installed(),
            desktop: false,
            error: None,
            logo: crate::icon::logo_texture(ctx),
            dark: None,
        }
    }

    /// The system's light or dark, as haze follows it by default.
    fn sync_appearance(&mut self, ctx: &egui::Context) {
        let dark = ctx.system_theme().is_none_or(|t| t == egui::Theme::Dark);
        if self.dark != Some(dark) {
            style::apply(ctx, dark);
            self.dark = Some(dark);
        }
    }

    fn start(&mut self, ctx: &egui::Context, job: Job) {
        let (desktop, zip, ctx, (tx, rx)) = (self.desktop, self.zip, ctx.clone(), channel());
        self.error = None;
        self.step = Step::Working(rx);
        std::thread::spawn(move || {
            let _ = tx.send(match job {
                Job::Install => install::install(zip, desktop).map(Some),
                Job::Uninstall => install::uninstall().map(|()| None),
            });
            ctx.request_repaint();
        });
    }

    fn ask(&mut self, ui: &mut Ui) {
        let p = colors();
        let installing = self.job == Job::Install;
        let current = env!("CARGO_PKG_VERSION");
        let up_to_date = self.installed.as_ref().is_some_and(|v| !install::is_newer(current, v));
        if installing && self.installed.is_none() && desktop_row(ui, self.desktop) {
            self.desktop = !self.desktop;
        }
        if installing && up_to_date {
            ui.label(RichText::new("haze is up to date.").color(p.text).font(typography::heading()));
            ui.add_space(18.0);
        } else if installing {
            let label = if self.installed.is_some() { "Update haze" } else { "Install haze" };
            if widgets::pill(ui, None, label, true).clicked() {
                self.start(ui.ctx(), Job::Install);
            }
            ui.add_space(10.0);
        }
        if !installing || self.installed.is_some() {
            if widgets::pill(ui, None, "Uninstall haze", !installing).clicked() {
                self.start(ui.ctx(), Job::Uninstall);
            }
            ui.add_space(10.0);
            ui.label(RichText::new("Your settings, sources and recordings stay.").color(p.faint).font(typography::secondary()));
        }
        if let Some(e) = &self.error {
            ui.add_space(12.0);
            ui.label(RichText::new(e).color(p.danger).font(typography::body()));
        }
    }

    fn done(&self, ui: &mut Ui, exe: Option<&PathBuf>) {
        let said = match exe {
            Some(_) if self.installed.is_some() => "haze is updated.",
            Some(_) => "haze is installed.",
            None => "haze is uninstalled.",
        };
        ui.label(RichText::new(said).color(colors().text).font(typography::heading()));
        ui.add_space(18.0);
        if widgets::pill(ui, None, if exe.is_some() { "Open haze" } else { "Close" }, true).clicked() {
            if let Some(Err(e)) = exe.map(|exe| std::process::Command::new(exe).spawn()) {
                eprintln!("haze: opening haze: {e}");
            }
            ui.ctx().send_viewport_cmd(ViewportCommand::Close);
        }
    }
}

/// "Shortcut on the desktop" with a switch; true when clicked.
fn desktop_row(ui: &mut Ui, on: bool) -> bool {
    let p = colors();
    let (r, resp) = ui.allocate_exact_size(vec2(ROW_WIDTH, 44.0), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(r, CornerRadius::same(10), p.hl);
    }
    ui.painter().text(pos2(r.left() + 12.0, r.center().y), Align2::LEFT_CENTER, "Shortcut on the desktop", typography::control(), p.text);
    widgets::switch(ui, resp.id.with("switch"), Rect::from_min_size(pos2(r.right() - 48.0, r.center().y - 11.0), vec2(38.0, 22.0)), on);
    ui.add_space(14.0);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

impl eframe::App for Setup {
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        self.sync_appearance(ui.ctx());
        if let Step::Working(rx) = &self.step
            && let Ok(result) = rx.try_recv()
        {
            self.step = match result {
                Ok(exe) => Step::Done(exe),
                Err(e) => {
                    install::note(&e);
                    self.error = Some(e);
                    Step::Ask
                }
            };
        }
        let p = colors();
        egui::CentralPanel::default().frame(egui::Frame::new().fill(p.backdrop).inner_margin(20)).show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(36.0);
                ui.add(egui::Image::from_texture((self.logo.id(), Vec2::splat(LOGO))));
                ui.add_space(8.0);
                let word = ui.painter().layout_no_wrap("haze".into(), typography::about_wordmark(), p.text);
                let under = ui.painter().layout_no_wrap("_".into(), typography::about_wordmark(), p.accent);
                let (r, _) = ui.allocate_exact_size(vec2(word.size().x + under.size().x, word.size().y), Sense::hover());
                let under_at = pos2(r.left() + word.size().x, r.top());
                ui.painter().galley(r.min, word, p.text);
                ui.painter().galley(under_at, under, p.accent);
                ui.label(RichText::new(concat!("Version ", env!("CARGO_PKG_VERSION"))).color(p.dim).font(typography::meta()));
                ui.add_space(30.0);
                match &self.step {
                    Step::Ask => self.ask(ui),
                    Step::Working(_) => {
                        ui.spinner();
                    }
                    Step::Done(exe) => self.done(ui, exe.as_ref()),
                }
            });
        });
    }
}
