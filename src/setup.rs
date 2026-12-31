#![cfg_attr(windows, windows_subsystem = "windows")]
// It borrows a few of haze's files (below) and uses only part of each.
#![allow(dead_code)]

//! haze's Windows installer, `haze-<version>-windows-x64-setup.exe`. haze.exe can't
//! start without ffmpeg's DLLs beside it, so this is a program of its own: haze's
//! look and its install code (`install.rs`, `ui/setup.rs`), no ffmpeg, with the
//! release's Windows zip inside.
//!
//! Built with the `setup` feature and `HAZE_ZIP`, the zip's full path, by the Release
//! workflow; without them it has nothing to install and says so. Away from Windows it
//! does nothing, but builds, so it's checked everywhere.

#[cfg(any(windows, test))]
mod icon;
#[cfg(any(windows, test))]
mod install;
#[cfg(any(windows, test))]
mod ui {
    pub mod fit;
    pub mod icons;
    pub mod setup;
    pub mod style;
    pub mod widgets;
}

#[cfg(feature = "setup")]
const ZIP: &[u8] = include_bytes!(env!("HAZE_ZIP"));
#[cfg(not(feature = "setup"))]
const ZIP: &[u8] = &[];

#[cfg(windows)]
fn main() -> eframe::Result {
    if ZIP.is_empty() {
        eprintln!("haze-setup: this build has no haze inside (see src/setup.rs)");
        std::process::exit(1);
    }
    ui::setup::install(ZIP)
}

#[cfg(not(windows))]
fn main() {
    eprintln!("haze-setup installs haze on Windows");
    std::process::exit(1);
}
