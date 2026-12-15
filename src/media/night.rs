//! Night mode: the loud parts of the sound brought down and the quiet ones (most
//! speech) up, so nothing startles at a volume where voices are still clear. A
//! compressor over the stereo output (both sides together, so the sound stays where
//! it is), then a soft limit that keeps peaks from clipping.

/// Sound above this (dBFS) is pressed down …
const THRESHOLD_DB: f32 = -30.0;
/// … to a quarter of how much it is over it.
const RATIO: f32 = 4.0;
/// Then everything is raised by this much, so speech comes out louder than before.
const MAKEUP_DB: f32 = 10.0;
/// How fast the level follows sound getting louder (a bang is caught within this) …
const ATTACK_S: f32 = 0.005;
/// … and quieter (slow enough not to pump between words).
const RELEASE_S: f32 = 0.3;
/// Peaks above this fraction of full scale are rounded off rather than clipped …
const CEILING: f32 = 0.9;
/// … towards this, never reached.
const TOP: f32 = 0.99;

pub struct Night {
    /// The level followed, as a fraction of full scale.
    level: f32,
    attack: f32,
    release: f32,
}

impl Night {
    /// For sound at `rate` frames a second.
    pub fn new(rate: u32) -> Night {
        let coefficient = |seconds: f32| (-1.0 / (seconds * rate as f32)).exp();
        Night { level: 0.0, attack: coefficient(ATTACK_S), release: coefficient(RELEASE_S) }
    }

    /// Process interleaved stereo `samples` in place.
    pub fn process(&mut self, samples: &mut [i16]) {
        for frame in samples.chunks_exact_mut(2) {
            let (l, r) = (f32::from(frame[0]) / 32768.0, f32::from(frame[1]) / 32768.0);
            let peak = l.abs().max(r.abs());
            let k = if peak > self.level { self.attack } else { self.release };
            self.level = peak + k * (self.level - peak);
            let gain = gain_for(self.level);
            frame[0] = to_i16(limit(l * gain));
            frame[1] = to_i16(limit(r * gain));
        }
    }
}

/// The gain for sound at `level` (fraction of full scale): above the threshold the
/// excess shrinks by the ratio; everything gets the makeup.
fn gain_for(level: f32) -> f32 {
    let db = 20.0 * level.max(1e-6).log10();
    let over = (db - THRESHOLD_DB).max(0.0);
    let reduction = over - over / RATIO;
    db_to_gain(MAKEUP_DB - reduction)
}

fn db_to_gain(db: f32) -> f32 {
    10f32.powf(db / 20.0)
}

/// Below the ceiling as it is; above, bent smoothly towards the top, never past.
fn limit(x: f32) -> f32 {
    let a = x.abs();
    if a <= CEILING {
        return x;
    }
    let room = TOP - CEILING;
    x.signum() * (CEILING + room * ((a - CEILING) / room).tanh())
}

fn to_i16(x: f32) -> i16 {
    (x * 32767.0).round().clamp(-32768.0, 32767.0) as i16
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: u32 = 44_100;

    /// One second of a stereo sine at `amplitude` (fraction of full scale).
    fn tone(amplitude: f32) -> Vec<i16> {
        (0..RATE)
            .flat_map(|i| {
                let s = to_i16(amplitude * (i as f32 * 440.0 * std::f32::consts::TAU / RATE as f32).sin());
                [s, s]
            })
            .collect()
    }

    /// The peak of the last half: once the level has settled.
    fn settled_peak(samples: &[i16]) -> f32 {
        samples[samples.len() / 2..].iter().map(|s| f32::from(*s).abs() / 32768.0).fold(0.0, f32::max)
    }

    fn db(x: f32) -> f32 {
        20.0 * x.log10()
    }

    #[test]
    fn brings_loud_and_quiet_closer() {
        let (quiet, loud) = (0.02, 0.9);
        let mut q = tone(quiet);
        let mut l = tone(loud);
        Night::new(RATE).process(&mut q);
        Night::new(RATE).process(&mut l);
        let before = db(loud) - db(quiet);
        let after = db(settled_peak(&l)) - db(settled_peak(&q));
        assert!(after < before / 2.0, "{before:.1} dB apart before, {after:.1} after");
        assert!(settled_peak(&q) > quiet * 2.0, "quiet sound (speech) comes up: {}", settled_peak(&q));
        assert!(settled_peak(&l) < loud, "loud sound goes down: {}", settled_peak(&l));
    }

    #[test]
    fn catches_a_sudden_bang_and_never_clips() {
        let mut s = tone(0.03);
        s.extend(tone(1.0));
        Night::new(RATE).process(&mut s);
        let bang = &s[RATE as usize * 2..];
        // Within the attack time the bang is already well down.
        let after_attack = (ATTACK_S * 4.0 * RATE as f32) as usize * 2;
        let peak = bang[after_attack..].iter().map(|x| f32::from(*x).abs() / 32768.0).fold(0.0, f32::max);
        assert!(peak < 0.75, "{peak}");
        assert!(s.iter().all(|x| *x > i16::MIN && *x < i16::MAX), "no sample at full scale");
    }

    #[test]
    fn silence_stays_silent() {
        let mut s = vec![0i16; 2000];
        Night::new(RATE).process(&mut s);
        assert!(s.iter().all(|x| *x == 0));
    }
}
