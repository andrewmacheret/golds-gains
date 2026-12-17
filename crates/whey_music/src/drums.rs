//! Drum one-shots, rendered once per kit when a song starts.

use crate::Rng;
use crate::song::Drum;
use std::f32::consts::TAU;

/// Pre-rendered mono samples for every [`Drum`] of one kit.
pub struct DrumBank {
    pub samples: Vec<Vec<f32>>,
}

/// Simple one-pole/biquad-free filters good enough for drums.
struct OnePole {
    a: f32,
    z: f32,
}

impl OnePole {
    fn new(cutoff: f32, sr: f32) -> Self {
        OnePole { a: (-TAU * cutoff / sr).exp(), z: 0.0 }
    }
    fn low(&mut self, x: f32) -> f32 {
        self.z = x * (1.0 - self.a) + self.z * self.a;
        self.z
    }
    fn high(&mut self, x: f32) -> f32 {
        x - self.low(x)
    }
}

/// Resonant band-pass (state-variable).
struct Band {
    f: f32,
    q: f32,
    low: f32,
    band: f32,
}

impl Band {
    fn new(center: f32, q: f32, sr: f32) -> Self {
        Band { f: 2.0 * (std::f32::consts::PI * center / sr).sin(), q: 1.0 / q, low: 0.0, band: 0.0 }
    }
    fn run(&mut self, x: f32) -> f32 {
        self.low += self.f * self.band;
        let high = x - self.low - self.q * self.band;
        self.band += self.f * high;
        self.band
    }
}

/// The six detuned square "metal" oscillators of an 808 cymbal.
fn metal(t: f32) -> f32 {
    const F: [f32; 6] = [205.3, 304.4, 369.6, 522.7, 540.0, 800.0];
    F.iter().map(|f| if (t * f * 1.7).fract() < 0.5 { 1.0 } else { -1.0 }).sum::<f32>() / 6.0
}

fn render(drum: Drum, chip: bool, sr: f32, rng: &mut Rng) -> Vec<f32> {
    let secs = match drum {
        Drum::Kick => 0.45,
        Drum::Snare => 0.3,
        Drum::Hat => 0.09,
        Drum::OpenHat => 0.45,
        Drum::Crash => 1.8,
        Drum::Ride => 1.1,
        Drum::Clap => 0.35,
        Drum::LowTom | Drum::MidTom | Drum::HighTom => 0.5,
        Drum::Cowbell => 0.35,
        Drum::Woodblock => 0.1,
        Drum::Shaker => 0.1,
        Drum::Chip => 0.18,
    };
    let n = (secs * sr) as usize;
    let mut out = Vec::with_capacity(n);
    let mut phase = 0.0f32;
    let mut hp = OnePole::new(7000.0, sr);
    let mut hp2 = OnePole::new(3000.0, sr);
    let mut lp = OnePole::new(9000.0, sr);
    let mut bp = Band::new(1100.0, 1.4, sr);
    let mut bp2 = Band::new(700.0, 3.0, sr);
    let mut lfsr: u16 = 1;
    let mut lfsr_acc = 0.0f32;
    let mut lfsr_out = 1.0f32;
    for i in 0..n {
        let t = i as f32 / sr;
        let noise = rng.bipolar();
        let v = match (drum, chip) {
            (Drum::Kick, false) => {
                let f = 48.0 + 120.0 * (-t / 0.028).exp();
                phase += f / sr;
                let body = (phase * TAU).sin() * (-t / 0.16).exp();
                let click = lp.low(noise) * (-t / 0.003).exp() * 0.6;
                (body * 1.6).tanh() + click
            }
            (Drum::Kick, true) => {
                let f = 55.0 + 240.0 * (-t / 0.035).exp();
                phase += f / sr;
                let tri = 1.0 - 4.0 * (phase.fract() - 0.5).abs();
                (tri * 8.0).round() / 8.0 * (-t / 0.12).exp()
            }
            (Drum::Snare, false) => {
                phase += 185.0 / sr;
                let tone = ((phase * TAU).sin() + 0.5 * (phase * TAU * 1.78).sin()) * (-t / 0.05).exp() * 0.6;
                let rattle = hp2.high(noise) * (-t / 0.085).exp();
                tone + rattle * 0.9
            }
            (Drum::Snare, true) | (Drum::Chip, _) => {
                lfsr_acc += 12_000.0 / sr;
                while lfsr_acc >= 1.0 {
                    lfsr_acc -= 1.0;
                    let bit = (lfsr ^ (lfsr >> 1)) & 1;
                    lfsr = (lfsr >> 1) | (bit << 14);
                    lfsr_out = if lfsr & 1 == 1 { 1.0 } else { -1.0 };
                }
                let decay = if drum == Drum::Chip { 0.045 } else { 0.07 };
                lfsr_out * (-t / decay).exp() * 0.8
            }
            (Drum::Hat, _) => {
                let s = hp.high(noise * 0.7 + metal(t) * 0.5);
                s * (-t / 0.018).exp() * 1.4
            }
            (Drum::OpenHat, _) => {
                let s = hp.high(noise * 0.7 + metal(t) * 0.5);
                s * (-t / 0.13).exp() * 1.2
            }
            (Drum::Crash, _) => {
                let s = hp2.high(noise * 0.8 + metal(t * 1.3) * 0.3);
                let attack = (t / 0.002).min(1.0);
                s * attack * (-t / 0.55).exp()
            }
            (Drum::Ride, _) => {
                let ping = bp2.run(metal(t * 2.2)) * 0.6;
                let wash = hp.high(noise) * 0.35;
                (ping + wash) * (-t / 0.4).exp()
            }
            (Drum::Clap, _) => {
                let burst = [0.0, 0.011, 0.022]
                    .iter()
                    .map(|&o| if t >= o { (-(t - o) / 0.006).exp() } else { 0.0 })
                    .sum::<f32>();
                let tail = (-t / 0.09).exp() * 0.5;
                bp.run(noise) * (burst + tail) * 2.2
            }
            (Drum::LowTom | Drum::MidTom | Drum::HighTom, _) => {
                let f0 = match drum {
                    Drum::LowTom => 90.0,
                    Drum::MidTom => 130.0,
                    _ => 180.0,
                };
                let f = f0 * (1.0 + 0.5 * (-t / 0.05).exp());
                phase += f / sr;
                let w = if chip {
                    let tri = 1.0 - 4.0 * (phase.fract() - 0.5).abs();
                    (tri * 8.0).round() / 8.0
                } else {
                    (phase * TAU).sin()
                };
                w * (-t / 0.17).exp() + lp.low(noise) * (-t / 0.01).exp() * 0.2
            }
            (Drum::Cowbell, _) => {
                let sq = |f: f32| if (t * f).fract() < 0.5 { 1.0 } else { -1.0 };
                let s = bp2.run(sq(562.0) + sq(845.0)) * 0.7;
                s * (0.6 * (-t / 0.02).exp() + 0.4 * (-t / 0.12).exp())
            }
            (Drum::Woodblock, _) => ((t * 1150.0 * TAU).sin() + 0.4 * (t * 1960.0 * TAU).sin()) * (-t / 0.022).exp(),
            (Drum::Shaker, _) => {
                let env = (t / 0.012).min(1.0) * (-t / 0.035).exp();
                hp.high(noise) * env * 1.3
            }
        };
        out.push(v);
    }
    // Normalise each drum so kits sound even, then fade the tail.
    let peak = out.iter().fold(0.0f32, |m, s| m.max(s.abs()));
    if peak > 0.0 {
        let target = match drum {
            Drum::Kick => 0.95,
            Drum::Snare | Drum::Clap => 0.8,
            Drum::Hat | Drum::Shaker => 0.35,
            Drum::OpenHat | Drum::Ride => 0.4,
            Drum::Crash => 0.5,
            Drum::Chip => 0.55,
            _ => 0.7,
        };
        for s in &mut out {
            *s *= target / peak;
        }
    }
    let fade = (0.01 * sr) as usize;
    let len = out.len();
    for (i, s) in out.iter_mut().skip(len.saturating_sub(fade)).enumerate() {
        *s *= 1.0 - i as f32 / fade as f32;
    }
    out
}

impl DrumBank {
    pub fn new(chip: bool, sr: f32) -> DrumBank {
        let mut rng = Rng::new(0x6b69_7421);
        DrumBank { samples: Drum::ALL.iter().map(|&d| render(d, chip, sr, &mut rng)).collect() }
    }
}

/// Where each drum sits in the stereo field.
pub fn drum_pan(d: Drum) -> f32 {
    match d {
        Drum::Hat | Drum::OpenHat => 0.3,
        Drum::Ride => 0.35,
        Drum::Crash => -0.3,
        Drum::LowTom => -0.35,
        Drum::MidTom => 0.0,
        Drum::HighTom => 0.35,
        Drum::Cowbell => -0.25,
        Drum::Woodblock => 0.25,
        Drum::Shaker => -0.4,
        _ => 0.0,
    }
}
