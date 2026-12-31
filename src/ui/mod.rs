//! egui front-end in the "Cinema" look: the picture fills the window and the
//! controls float over it as glass panels, fading away while you watch.
//!
//! - [`app`]: state, what happens each frame, and what actions do; [`browse`]:
//!   what the rail lists; [`session`]: what plays
//! - [`views`]: the top bar, channel rail, bottom panel, menus, dialogs
//! - [`video`]: the picture, drawn on the GPU from the decoder's YUV planes
//! - [`style`], [`icons`], [`widgets`]: the look
//! - [`logos`]: channel logos and posters; [`load`]: background loads
//! - [`now_playing`]: media keys and the OS "Now Playing" widget
//! - [`updates`]: new releases, downloaded in the background
//! - `fullscreen`: full screen on macOS without the menu bar and the Dock
//! - [`appkit`]: what haze asks of macOS itself: hiding, the window's place, the Dock
//!   menu, files opened with haze, Reduce Motion
//! - `setup`: the windows that install and uninstall haze on Windows

mod app;
mod appkit;
mod browse;
mod fit;
#[cfg(target_os = "macos")]
mod fullscreen;
mod icons;
mod load;
mod logos;
mod now_playing;
mod session;
#[cfg(windows)]
pub mod setup;
mod style;
mod updates;
mod video;
mod views;
mod widgets;

use eframe::egui;
use style::metrics;

/// Open the main window and run the app until it closes.
pub fn run() -> eframe::Result {
    crate::log::to_file();
    log_info!("haze {} starting ({} {})", env!("CARGO_PKG_VERSION"), std::env::consts::OS, std::env::consts::ARCH);
    crate::update::clean_up();
    // As an app on macOS, haze has its icon from its bundle, sharp at every size. An
    // empty one leaves it be; a bare binary has none.
    let icon = if appkit::in_bundle() { egui::IconData::default() } else { crate::icon::window_icon() };
    #[cfg(windows)]
    {
        if let Err(e) = crate::install::keep_version() {
            log_warn!("{e}");
        }
        crate::install::tidy();
    }
    let viewport = egui::ViewportBuilder::default()
        .with_title("haze")
        .with_inner_size(metrics::WINDOW_SIZE)
        .with_min_inner_size(metrics::MIN_WINDOW_SIZE)
        .with_drag_and_drop(true)
        .with_icon(std::sync::Arc::new(icon));
    // The picture under a transparent title bar, traffic lights floating over it.
    #[cfg(target_os = "macos")]
    let viewport = viewport.with_fullsize_content_view(true).with_title_shown(false).with_titlebar_shown(false);
    let options = eframe::NativeOptions { viewport, ..Default::default() };
    appkit::accept_opened();
    eframe::run_native(
        "haze",
        options,
        Box::new(|cc| {
            #[cfg(target_os = "macos")]
            fullscreen::hide_bars();
            Ok(Box::new(app::App::new(cc)))
        }),
    )
}
