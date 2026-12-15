//! Playing faster or slower without the voices going up or down: WSOLA. Short
//! overlapping pieces of the sound are taken further apart (faster) or closer
//! together (slower) than they are laid down again, each piece picked, within a
//! few milliseconds of where it should come from, where it best continues the one
//! before, so the waves join up and the pitch stays where it was.

/// Frames (stereo pairs) in a piece: about 35 ms at 44.1 kHz.
const PIECE: usize = 1536;
/// Pieces are laid down this far apart: half a piece, so each overlaps the next.
const HOP: usize = PIECE / 2;
/// How far from where it should come from a piece may be taken.
const SEARCH: usize = 256;
/// The search compares every this-many-th frame: plenty to find where waves line up.
const STRIDE: usize = 2;

pub struct Stretch {
    speed: f64,
    window: Vec<f32>,
    /// The input not yet used, stereo interleaved, and the number of its first frame
    /// counted from the start.
    input: Vec<f32>,
    input_first: usize,
    /// The stream time of frame 0, and what frame the next input should start at.
    time_zero: Option<f64>,
    input_end: usize,
    /// Where the next piece should come from (a frame number), and where the last
    /// one did come from.
    next: f64,
    last: Option<usize>,
    /// Pieces laid down and added up, the first `HOP` frames of it finished.
    out: Vec<f32>,
}

impl Stretch {
    pub fn new(speed: f64) -> Stretch {
        // A periodic Hann window: pieces half a piece apart add up to exactly one.
        let window = (0..PIECE).map(|i| (0.5 - 0.5 * (std::f64::consts::TAU * i as f64 / PIECE as f64).cos()) as f32).collect();
        Stretch {
            speed,
            window,
            input: Vec::new(),
            input_first: 0,
            time_zero: None,
            input_end: 0,
            next: 0.0,
            last: None,
            out: vec![0.0; PIECE * 2],
        }
    }

    /// Start again (after a seek, or a gap in the stream): what's held is dropped.
    pub fn reset(&mut self) {
        *self = Stretch::new(self.speed);
    }

    /// Take `samples` (interleaved stereo at `rate`) that start at stream time
    /// `start`, and give back what's ready: pieces of stretched sound, each with the
    /// stream time it starts at.
    pub fn process(&mut self, samples: &[i16], start: Option<f64>, rate: u32) -> Vec<(Vec<i16>, Option<f64>)> {
        let rate = f64::from(rate);
        if let (Some(zero), Some(start)) = (self.time_zero, start)
            && ((zero + self.input_end as f64 / rate) - start).abs() > 0.1
        {
            // Not where the last left off: a jump in the stream.
            self.reset();
        }
        if self.time_zero.is_none() {
            self.time_zero = start.map(|s| s - self.input_end as f64 / rate);
        }
        self.input.extend(samples.iter().map(|s| f32::from(*s) / 32768.0));
        self.input_end += samples.len() / 2;
        let mut ready = Vec::new();
        while let Some(piece) = self.lay_down() {
            let time = self.time_zero.map(|z| z + piece.1 as f64 / rate);
            ready.push((piece.0, time));
        }
        ready
    }

    /// Lay down the next piece, if enough input is there; returns the frames that
    /// are finished and the input frame they start from.
    fn lay_down(&mut self) -> Option<(Vec<i16>, usize)> {
        let nominal = self.next.round() as usize;
        if self.input_first + self.input.len() / 2 < nominal + SEARCH + PIECE {
            return None;
        }
        let from = match self.last {
            None => nominal,
            Some(last) => self.best_match(last + HOP, nominal),
        };
        let at = (from - self.input_first) * 2;
        for (i, w) in self.window.iter().enumerate() {
            self.out[i * 2] += self.input[at + i * 2] * w;
            self.out[i * 2 + 1] += self.input[at + i * 2 + 1] * w;
        }
        let done: Vec<i16> = self.out[..HOP * 2].iter().map(|x| (x * 32768.0).round().clamp(-32768.0, 32767.0) as i16).collect();
        self.out.drain(..HOP * 2);
        self.out.resize(PIECE * 2, 0.0);
        let starts = self.last.map_or(from, |l| l + HOP);
        self.last = Some(from);
        self.next += HOP as f64 * self.speed;
        // Keep only what the next search might still look at.
        let keep_from = (self.next.round() as usize).saturating_sub(SEARCH).min(from + HOP);
        if keep_from > self.input_first {
            self.input.drain(..(keep_from - self.input_first) * 2);
            self.input_first = keep_from;
        }
        Some((done, starts))
    }

    /// Of the pieces starting within `SEARCH` of `nominal`, the one that best
    /// continues the sound at `follows` (the input right after the last piece).
    fn best_match(&self, follows: usize, nominal: usize) -> usize {
        let mono = |frame: usize| {
            let i = (frame - self.input_first) * 2;
            self.input[i] + self.input[i + 1]
        };
        let lowest = nominal.saturating_sub(SEARCH).max(self.input_first);
        let (mut best, mut best_score) = (nominal.max(lowest), f32::MIN);
        // Only the half that overlaps the last piece matters.
        for start in (lowest..=nominal + SEARCH).step_by(STRIDE) {
            let mut score = 0.0;
            for k in (0..HOP).step_by(STRIDE) {
                score += mono(start + k) * mono(follows + k);
            }
            if score > best_score {
                (best, best_score) = (start, score);
            }
        }
        best
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: u32 = 44_100;

    /// `seconds` of a stereo sine at `hz`.
    fn tone(hz: f64, seconds: f64) -> Vec<i16> {
        let n = (seconds * f64::from(RATE)) as usize;
        (0..n)
            .flat_map(|i| {
                let s = (0.5 * (i as f64 * hz * std::f64::consts::TAU / f64::from(RATE)).sin() * 32767.0) as i16;
                [s, s]
            })
            .collect()
    }

    /// Everything out of `samples` fed in pieces of 1024 frames.
    fn run(speed: f64, samples: &[i16]) -> (Vec<i16>, Vec<Option<f64>>) {
        let mut s = Stretch::new(speed);
        let (mut out, mut times) = (Vec::new(), Vec::new());
        for (i, chunk) in samples.chunks(2048).enumerate() {
            let start = Some(10.0 + (i * 1024) as f64 / f64::from(RATE));
            for (piece, time) in s.process(chunk, start, RATE) {
                out.extend(piece);
                times.push(time);
            }
        }
        (out, times)
    }

    /// The pitch, by counting rising zero crossings of the left side.
    fn pitch(samples: &[i16]) -> f64 {
        let left: Vec<i16> = samples.iter().step_by(2).copied().collect();
        let rising = left.windows(2).filter(|w| w[0] < 0 && w[1] >= 0).count();
        rising as f64 / (left.len() as f64 / f64::from(RATE))
    }

    #[test]
    fn plays_faster_or_slower_at_the_same_pitch() {
        let input = tone(440.0, 4.0);
        for speed in [0.75, 1.5, 2.0] {
            let (out, _) = run(speed, &input);
            let expected = input.len() as f64 / speed;
            let ratio = out.len() as f64 / expected;
            assert!(ratio > 0.9 && ratio <= 1.0, "{speed}x: {} samples for {expected}", out.len());
            let hz = pitch(&out[out.len() / 4..out.len() * 3 / 4]);
            assert!((hz - 440.0).abs() < 8.0, "{speed}x: {hz} Hz");
        }
    }

    #[test]
    fn keeps_the_loudness() {
        let input = tone(440.0, 2.0);
        let (out, _) = run(1.5, &input);
        let peak = |s: &[i16]| s.iter().map(|x| i32::from(*x).abs()).max().unwrap_or(0);
        let (a, b) = (peak(&input), peak(&out[out.len() / 4..out.len() * 3 / 4]));
        assert!((f64::from(b) / f64::from(a) - 1.0).abs() < 0.1, "{a} in, {b} out");
    }

    #[test]
    fn says_what_time_comes_out() {
        let (_, times) = run(2.0, &tone(440.0, 3.0));
        let times: Vec<f64> = times.into_iter().map(Option::unwrap).collect();
        assert!((times[0] - 10.0).abs() < 0.01, "{}", times[0]);
        // Each piece of output (HOP frames) moves the stream on by twice that.
        let step = (times[times.len() - 1] - times[0]) / (times.len() - 1) as f64;
        let expected = 2.0 * HOP as f64 / f64::from(RATE);
        assert!((step - expected).abs() < 0.002, "{step} vs {expected}");
    }

    #[test]
    fn starts_again_after_a_jump() {
        let mut s = Stretch::new(1.5);
        let input = tone(440.0, 1.0);
        let _ = s.process(&input, Some(5.0), RATE);
        let after = s.process(&input, Some(100.0), RATE);
        let first = after.first().and_then(|(_, t)| *t).unwrap();
        assert!((first - 100.0).abs() < 0.01, "{first}");
    }
}
