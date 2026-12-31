#![cfg_attr(windows, windows_subsystem = "windows")]
#![allow(clippy::chunks_exact_to_as_chunks)]

//! haze — a free and open source, lightweight IPTV player with AirPlay output.

#[macro_use]
mod log;
mod awake;
mod cli;
mod credentials;
mod icon;
#[cfg(windows)]
mod install;
mod iptv;
mod library;
mod media;
mod output;
mod phone;
mod settings;
mod sync;
mod ui;
mod update;

fn main() -> eframe::Result {
    log::install_panic_hook();
    match cli::Command::parse(std::env::args().skip(1)) {
        Some(command) => {
            if !command.run() {
                std::process::exit(1);
            }
            Ok(())
        }
        None => ui::run(),
    }
}
