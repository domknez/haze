//! Command-line tools for looking into a stream or a source without the window.

use crate::media::{Player, Request, Status};
use crate::output::Output;
use std::time::{Duration, Instant};

pub enum Command {
    /// Play a stream for a few seconds (from a point in it, for a recording) and
    /// report what it is.
    Probe {
        url: String,
        seconds: u64,
        from: Option<f64>,
    },
    /// Is a newer release out, and can this copy install it.
    CheckUpdate,
    /// Install the latest release in place (no relaunch).
    SelfUpdate,
    /// Take an installed haze off this computer (Windows).
    #[cfg(windows)]
    Uninstall {
        quiet: bool,
    },
    Help,
    /// Something that isn't a command: usage, and a failure.
    Unknown,
}

impl Command {
    pub fn parse(mut args: impl Iterator<Item = String>) -> Option<Command> {
        let first = args.next()?;
        Some(match first.as_str() {
            "probe" => match args.next() {
                Some(url) => {
                    let seconds = args.next().and_then(|s| s.parse().ok()).unwrap_or(8);
                    Command::Probe { url, seconds, from: args.next().and_then(|s| s.parse().ok()) }
                }
                None => Command::Unknown,
            },
            "check-update" => Command::CheckUpdate,
            "self-update" => Command::SelfUpdate,
            #[cfg(windows)]
            crate::install::UNINSTALL_ARG => Command::Uninstall { quiet: args.next().as_deref() == Some(crate::install::QUIET_ARG) },
            "help" | "--help" | "-h" => Command::Help,
            _ => Command::Unknown,
        })
    }

    /// Run the command; false when it failed.
    pub fn run(self) -> bool {
        match self {
            Command::Probe { url, seconds, from } => probe(&url, seconds, from),
            Command::CheckUpdate => check_update(),
            Command::SelfUpdate => self_update(),
            #[cfg(windows)]
            Command::Uninstall { quiet } => crate::ui::setup::uninstall(quiet),
            Command::Help => {
                println!("{USAGE}");
                true
            }
            Command::Unknown => {
                eprintln!("{USAGE}");
                false
            }
        }
    }
}

const USAGE: &str = "usage: haze [probe <url> [seconds] [from] | check-update | self-update]";

fn check_update() -> bool {
    match crate::update::check() {
        Ok(Some(release)) => {
            println!("haze {} is available (you have {})", release.version, crate::update::CURRENT);
            println!("installs in place: {}", crate::update::can_install(&release));
        }
        Ok(None) => println!("haze {} is the latest version", crate::update::CURRENT),
        Err(e) => {
            eprintln!("couldn't check for updates: {e}");
            return false;
        }
    }
    true
}

fn self_update() -> bool {
    let release = match crate::update::check() {
        Ok(Some(release)) => release,
        Ok(None) => {
            println!("haze {} is the latest version", crate::update::CURRENT);
            return true;
        }
        Err(e) => {
            eprintln!("couldn't check for updates: {e}");
            return false;
        }
    };
    let progress = std::sync::Arc::new(std::sync::atomic::AtomicU32::new(0));
    match crate::update::install(&release, &progress) {
        Ok(_) => {
            println!("installed haze {}", release.version);
            #[cfg(windows)]
            if let Err(e) = crate::install::note_version(&release.version) {
                eprintln!("{e}");
            }
        }
        Err(e) => {
            eprintln!("update failed: {e}");
            return false;
        }
    }
    true
}

/// Play `url` for `seconds` and say what happens; false when it fails.
fn probe(url: &str, seconds: u64, from: Option<f64>) -> bool {
    // A file on disk is a recording; anything else is taken for a live channel.
    let live = !std::path::Path::new(url).is_file();
    let request = Request { url: url.to_string(), user_agent: None, referrer: None, live, start_at: from, timeshift: false };
    let player = Player::open(request, Output::Local, 0.3, None, || {});
    let start = Instant::now();
    let mut last = (0, Status::Opening);
    let (mut subtitles_on, mut said) = (false, None);
    while start.elapsed() < Duration::from_secs(seconds) {
        std::thread::sleep(Duration::from_millis(250));
        // The first subtitle track with text, shown as it goes.
        if !subtitles_on && let Some(track) = player.info().subtitle_tracks.first() {
            println!("subtitles: {}", track.label);
            player.set_subtitle_track(Some(track.stream));
            subtitles_on = true;
        }
        let (text, pictures) = player.subtitles();
        let line = text.or_else(|| {
            let sizes: Vec<String> = pictures
                .iter()
                .map(|p| format!("[picture {}x{} at {},{} on {}x{}]", p.width, p.height, p.x, p.y, p.canvas.0, p.canvas.1))
                .collect();
            (!sizes.is_empty()).then(|| sizes.join(" "))
        });
        if line.is_some() && line != said {
            println!(
                "{:5.1}s subtitle at {:.2}: {}",
                start.elapsed().as_secs_f32(),
                player.position().unwrap_or(0.0),
                line.as_deref().unwrap_or("").replace('\n', " / ")
            );
        }
        said = line;
        let (serial, frame) = player.frame();
        let status = player.status();
        if status != last.1 || serial != last.0 {
            let size = frame.map(|f| format!("{}x{} {:?} pts {:.2}", f.width, f.height, f.layout, f.pts)).unwrap_or_default();
            println!("{:5.1}s {status:?} frames {serial} {size} clock {:?}", start.elapsed().as_secs_f32(), player.position());
            last = (serial, status.clone());
        }
        if let Status::Failed(_) | Status::Ended = status {
            break;
        }
        if let Some(n) = player.take_notice() {
            println!("notice: {n}");
        }
    }
    println!("{:#?}", player.info());
    !matches!(player.status(), Status::Failed(_))
}

#[cfg(all(test, windows))]
mod tests {
    use super::Command;

    fn parse(args: &[&str]) -> Option<Command> {
        Command::parse(args.iter().map(|a| a.to_string()))
    }

    #[test]
    fn uninstalling_never_opens_the_app() {
        assert!(matches!(parse(&["--uninstall"]), Some(Command::Uninstall { quiet: false })));
        assert!(matches!(parse(&["--uninstall", "--quiet"]), Some(Command::Uninstall { quiet: true })));
    }
}
