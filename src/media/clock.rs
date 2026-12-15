//! The playback clock: which moment of the stream is being heard right now. Audio
//! drives it (the speaker can't be told to wait, the picture can); without audio
//! the wall clock does, at the speed played.

use crate::sync::Lock;
use std::sync::Mutex;
use std::time::Instant;

#[derive(Default)]
pub struct Clock(Mutex<State>);

#[derive(Clone, Copy)]
struct State {
    /// Stream time (seconds) heard at `at`; none before the first sample.
    base: Option<(f64, Instant)>,
    paused: bool,
    /// Seconds of the stream a second plays.
    speed: f64,
}

impl Default for State {
    fn default() -> Self {
        State { base: None, paused: false, speed: 1.0 }
    }
}

impl State {
    fn now(&self) -> Option<f64> {
        let (t, at) = self.base?;
        Some(if self.paused { t } else { t + at.elapsed().as_secs_f64() * self.speed })
    }
}

impl Clock {
    /// Stream time now, if the clock has started.
    pub fn now(&self) -> Option<f64> {
        self.0.locked().now()
    }

    /// Play `speed` seconds of the stream a second from now on.
    pub fn set_speed(&self, speed: f64) {
        let mut s = self.0.locked();
        if let Some(now) = s.now() {
            s.base = Some((now, Instant::now()));
        }
        s.speed = speed;
    }

    /// Stream time `t` is being heard now.
    pub fn set(&self, t: f64) {
        let mut s = self.0.locked();
        s.base = Some((t, Instant::now()));
    }

    pub fn set_paused(&self, paused: bool) {
        let mut s = self.0.locked();
        if s.paused == paused {
            return;
        }
        // Freeze at (or restart from) the current moment.
        if let Some(now) = s.now() {
            s.base = Some((now, Instant::now()));
        }
        s.paused = paused;
    }

    pub fn reset(&self) {
        let mut s = self.0.locked();
        s.base = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn runs_and_pauses() {
        let c = Clock::default();
        assert_eq!(c.now(), None);
        c.set(10.0);
        std::thread::sleep(Duration::from_millis(20));
        let t = c.now().unwrap();
        assert!(t > 10.015 && t < 10.5, "{t}");
        c.set_paused(true);
        let frozen = c.now().unwrap();
        std::thread::sleep(Duration::from_millis(20));
        assert_eq!(c.now().unwrap(), frozen);
        c.set_paused(false);
        assert!(c.now().unwrap() - frozen < 0.01);
    }

    #[test]
    fn runs_at_the_speed_played() {
        let c = Clock::default();
        let start = std::time::Instant::now();
        c.set(0.0);
        c.set_speed(2.0);
        std::thread::sleep(Duration::from_millis(50));
        let (t, elapsed) = (c.now().unwrap(), start.elapsed().as_secs_f64());
        // Twice the time passed, however long the sleep took on a busy machine.
        assert!(t > elapsed * 1.9 && t <= elapsed * 2.0 + 1e-3, "{t} after {elapsed}");
    }
}
