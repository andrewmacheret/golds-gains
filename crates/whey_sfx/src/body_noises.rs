//! Characterful body noises: farts, belches and grunts.
//!
//! * Farts: a pulsing "sphincter" oscillator with a jittery random-walk period, rasped by
//!   an amplitude "flutter", through a resonant low-pass, plus optional wet band-passed
//!   noise, sputter dropouts and popping bubbles.
//! * Belches/grunts: a glottal (Rosenberg) pulse train with jitter and a period-doubling
//!   "creak", shaped by two sweeping formant band-passes, with amplitude roughness and
//!   optional breathy noise.

use crate::SAMPLE_RATE;
use crate::dsp::{Biquad, contour, lerp, samples_for, smoothstep};
use crate::rng::Rng;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const SR: f32 = SAMPLE_RATE as f32;
const FILTER_STRIDE: usize = 32;

/// Parameters for [`fart`]. Times are seconds, frequencies Hz, amounts 0..1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FartParams {
    /// Length of the body (attack included, tail excluded).
    pub duration: f32,
    pub attack: f32,
    /// Release appended after the body, with the pitch drooping.
    pub tail: f32,
    /// How much the level falls across the body.
    pub body_decay: f32,
    /// Pitch at the start, middle and end of the body.
    pub pitch: [f32; 3],
    /// Pitch multiplier reached at the end of the tail ("deflating").
    pub droop: f32,
    /// Random-walk jitter on the period (rasp).
    pub jitter: f32,
    /// Open fraction of each sphincter cycle (small = buzzy/narrow).
    pub duty: f32,
    /// Mix from soft pulses (0) toward a brassy saw (1).
    pub brightness: f32,
    pub flutter_rate: f32,
    pub flutter_depth: f32,
    /// Randomisation of each flutter cycle's rate.
    pub flutter_jitter: f32,
    pub vibrato_rate: f32,
    /// Vibrato depth as a fraction of the pitch.
    pub vibrato_depth: f32,
    /// Low-pass cutoff.
    pub cutoff: f32,
    /// Low-pass Q.
    pub resonance: f32,
    /// Level of the band-passed "wet/airy" noise.
    pub wetness: f32,
    /// Centre of the noise band.
    pub noise_freq: f32,
    /// Random amplitude dropouts.
    pub sputter: f32,
    /// Bubble pops per second.
    pub bubbles: f32,
    /// Number of staccato bursts in the body (0 or 1 = continuous).
    pub bursts: u8,
    /// Silent fraction of each burst slot.
    pub burst_gap: f32,
    pub volume: f32,
}

impl FartParams {
    pub const DEFAULT: FartParams = FartParams {
        duration: 0.3,
        attack: 0.01,
        tail: 0.06,
        body_decay: 0.3,
        pitch: [130.0, 145.0, 110.0],
        droop: 0.8,
        jitter: 0.25,
        duty: 0.35,
        brightness: 0.3,
        flutter_rate: 28.0,
        flutter_depth: 0.4,
        flutter_jitter: 0.3,
        vibrato_rate: 0.0,
        vibrato_depth: 0.0,
        cutoff: 1100.0,
        resonance: 2.0,
        wetness: 0.1,
        noise_freq: 900.0,
        sputter: 0.1,
        bubbles: 0.0,
        bursts: 1,
        burst_gap: 0.3,
        volume: 0.8,
    };
}

impl Default for FartParams {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// A short decaying sine "blip" that glides upward: a popping bubble.
#[derive(Clone, Copy)]
struct Bubble {
    age: f32,
    freq: f32,
    phase: f32,
    amp: f32,
}

impl Bubble {
    const LIFE: f32 = 0.05;

    fn sample(&mut self) -> f32 {
        if self.age >= Self::LIFE {
            return 0.0;
        }
        self.phase = (self.phase + self.freq / SR).fract();
        self.freq *= 1.000_05;
        let s = (TAU * self.phase).sin() * self.amp * (-self.age / 0.012).exp();
        self.age += 1.0 / SR;
        s
    }
}

/// Render a fart. Deterministic for a given `seed`.
pub fn fart(p: &FartParams, seed: u64) -> Vec<f32> {
    let body = p.duration.max(0.02);
    let tail = p.tail.max(0.0);
    let attack = p.attack.clamp(0.001, body);
    let n = samples_for(body + tail);
    let duty = p.duty.clamp(0.05, 0.95);
    let brightness = p.brightness.clamp(0.0, 1.0);
    let ln_pitch = p.pitch.map(|f| f.max(10.0).ln());
    let bursts = p.bursts.max(1);
    let slot = body / f32::from(bursts);
    let burst_on = (1.0 - p.burst_gap.clamp(0.0, 0.9)) * slot;

    let mut rng = Rng::new(seed);
    let mut lp = Biquad::lowpass(p.cutoff, p.resonance);
    let mut noise_bp = Biquad::bandpass(p.noise_freq, 1.2);
    let mut out = Vec::with_capacity(n);

    let mut phase = 0.0f32;
    let mut walk = 0.0f32;
    let mut cycle_mult = 1.0f32;
    let mut cycle_amp = 1.0f32;
    let mut fl_phase = rng.next_f32();
    let mut fl_rate = p.flutter_rate;
    let mut sputter = 1.0f32;
    let mut sputter_target = 1.0f32;
    let mut sputter_timer = 0usize;
    let mut burst_idx = usize::MAX;
    let mut burst_mult = 1.0f32;
    let mut bubble = Bubble { age: Bubble::LIFE, freq: 0.0, phase: 0.0, amp: 0.0 };

    for i in 0..n {
        let t = i as f32 / SR;
        let u = (t / body).min(1.0);
        let in_tail = t >= body;
        let tail_u = if in_tail && tail > 0.0 { ((t - body) / tail).min(1.0) } else { 0.0 };

        let mut f = contour(&ln_pitch, u);
        if in_tail {
            f *= lerp(1.0, p.droop, tail_u);
        }
        if p.vibrato_depth != 0.0 {
            f *= 1.0 + p.vibrato_depth * (TAU * p.vibrato_rate * t).sin();
        }

        let mut gate = 1.0;
        if bursts > 1 && !in_tail {
            let k = ((t / slot) as usize).min(usize::from(bursts) - 1);
            if k != burst_idx {
                burst_idx = k;
                burst_mult = 1.0 + rng.bipolar() * 0.08;
            }
            let local = t - k as f32 * slot;
            gate = if local < burst_on {
                let up = (local / 0.006).min(1.0);
                let down = ((burst_on - local) / 0.012).min(1.0);
                up * down * (1.0 - 0.45 * local / burst_on)
            } else {
                0.0
            };
            f *= burst_mult;
        }

        phase += f * cycle_mult / SR;
        if phase >= 1.0 {
            phase -= phase.floor();
            walk = (walk * 0.8 + rng.bipolar() * p.jitter * 0.25).clamp(-0.45, 0.45);
            cycle_mult = 1.0 + walk;
            cycle_amp = 1.0 - p.jitter * 0.5 * rng.next_f32();
        }
        let pulse = if phase < duty {
            let s = (PI * phase / duty).sin();
            s * s
        } else {
            0.0
        };
        let saw = 1.0 - 2.0 * phase;
        let tone = (pulse - duty * 0.5) * 2.0 * (1.0 - brightness) + saw * brightness;

        fl_phase += fl_rate / SR;
        if fl_phase >= 1.0 {
            fl_phase -= fl_phase.floor();
            fl_rate = p.flutter_rate * (1.0 + rng.bipolar() * p.flutter_jitter * 0.5);
        }
        let am = 1.0 - p.flutter_depth * (0.5 + 0.5 * (TAU * fl_phase).sin());

        if p.sputter > 0.0 {
            if sputter_timer == 0 {
                // Short dropouts ("pt-pt") once the body is under way; never during the attack.
                if t > attack + 0.04 && !in_tail && rng.chance(p.sputter * 0.35) {
                    sputter_target = 0.0;
                    sputter_timer = (SR / rng.range(45.0, 90.0)) as usize;
                } else {
                    sputter_target = 1.0 - p.sputter * 0.6 * rng.next_f32();
                    sputter_timer = (SR / rng.range(18.0, 40.0)) as usize;
                }
            }
            sputter_timer -= 1;
            sputter += (sputter_target - sputter) * 0.004;
        }

        if p.bubbles > 0.0 && !in_tail && rng.chance(p.bubbles / SR) {
            bubble = Bubble {
                age: 0.0,
                freq: rng.range(280.0, 800.0),
                phase: 0.0,
                amp: rng.range(0.3, 0.8) * p.wetness.max(0.2),
            };
        }

        let env = if t < attack {
            t / attack
        } else if !in_tail {
            1.0 - p.body_decay * u
        } else {
            let r = 1.0 - tail_u;
            (1.0 - p.body_decay) * r * r
        };

        if i % FILTER_STRIDE == 0 {
            lp.set_lowpass(p.cutoff * (0.55 + 0.45 * env.min(1.0)), p.resonance);
        }
        let noise = noise_bp.process(rng.bipolar()) * (0.35 + pulse) * p.wetness * 4.5;
        let y = (lp.process(tone * cycle_amp) + noise) * am * sputter + bubble.sample();
        out.push(y * env * gate * p.volume);
    }
    out
}

/// Parameters for [`belch`] (also used for grunts). Times are seconds, frequencies Hz.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BelchParams {
    /// Voiced length (excluding breath onset and release).
    pub duration: f32,
    pub attack: f32,
    pub release: f32,
    /// Pitch at the start, middle and end of the voiced part.
    pub pitch: [f32; 3],
    /// Random-walk jitter on the period.
    pub jitter: f32,
    /// Subharmonic period-doubling "creak" / vocal fry (0..1).
    pub creak: f32,
    /// Glottal open quotient (0.3..0.8; lower = buzzier).
    pub open_quotient: f32,
    /// Amplitude roughness (0..1).
    pub roughness: f32,
    pub roughness_rate: f32,
    /// First formant at start/end.
    pub f1: [f32; 2],
    /// Second formant at start/end.
    pub f2: [f32; 2],
    pub formant_q: f32,
    /// Low "chest" rumble level (low-passed glottal flow).
    pub chest: f32,
    /// Breathy noise level.
    pub breath: f32,
    /// Seconds of breath-only noise before voicing starts (the "HH" of "HRRNGH").
    pub breath_onset: f32,
    /// If > 0, a short gap at this fraction of the voiced part (hiccup double).
    pub hiccup: f32,
    pub volume: f32,
}

impl BelchParams {
    pub const DEFAULT: BelchParams = BelchParams {
        duration: 0.7,
        attack: 0.02,
        release: 0.12,
        pitch: [95.0, 85.0, 70.0],
        jitter: 0.2,
        creak: 0.4,
        open_quotient: 0.5,
        roughness: 0.5,
        roughness_rate: 30.0,
        f1: [550.0, 680.0],
        f2: [950.0, 1200.0],
        formant_q: 4.0,
        chest: 0.35,
        breath: 0.1,
        breath_onset: 0.0,
        hiccup: 0.0,
        volume: 0.8,
    };
}

impl Default for BelchParams {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// Rosenberg glottal flow pulse for phase in `[0, 1)`.
#[inline]
fn glottal(phase: f32, oq: f32) -> f32 {
    let rise = oq * 0.66;
    let fall = oq - rise;
    if phase < rise {
        0.5 * (1.0 - (PI * phase / rise).cos())
    } else if phase < oq {
        (FRAC_PI_2 * (phase - rise) / fall).cos()
    } else {
        0.0
    }
}

/// Render a belch (or grunt). Deterministic for a given `seed`.
pub fn belch(p: &BelchParams, seed: u64) -> Vec<f32> {
    let onset = p.breath_onset.max(0.0);
    let voiced = p.duration.max(0.02);
    let release = p.release.max(0.0);
    let attack = p.attack.clamp(0.001, voiced);
    let n = samples_for(onset + voiced + release);
    let oq = p.open_quotient.clamp(0.2, 0.9);
    let ln_pitch = p.pitch.map(|f| f.max(10.0).ln());
    let hiccup_at = p.hiccup * voiced;
    const HICCUP_GAP: f32 = 0.07;

    let mut rng = Rng::new(seed);
    let mut f1 = Biquad::bandpass(p.f1[0], p.formant_q);
    let mut f2 = Biquad::bandpass(p.f2[0], p.formant_q * 1.3);
    let mut chest = Biquad::lowpass(260.0, 0.9);
    let mut breath_bp = Biquad::bandpass(1600.0, 0.8);
    let mut out = Vec::with_capacity(n);

    let mut phase = 0.0f32;
    let mut walk = 0.0f32;
    let mut odd = false;
    let mut cycle_mult = 1.0f32;
    let mut cycle_amp = 1.0f32;
    let mut g_prev = 0.0f32;
    let mut rough = 0.0f32;
    let mut rough_target = 0.0f32;
    let mut rough_timer = 0usize;

    for i in 0..n {
        let t = i as f32 / SR;
        let tv = t - onset;
        let u = (tv / voiced).clamp(0.0, 1.0);

        let mut f = contour(&ln_pitch, u);
        if tv > voiced && release > 0.0 {
            f *= lerp(1.0, 0.85, ((tv - voiced) / release).min(1.0));
        }

        phase += f * cycle_mult / SR;
        if phase >= 1.0 {
            phase -= phase.floor();
            odd = !odd;
            walk = (walk * 0.75 + rng.bipolar() * p.jitter * 0.2).clamp(-0.4, 0.4);
            let creak_shift = if odd { -p.creak * 0.12 } else { p.creak * 0.12 };
            cycle_mult = (1.0 + walk) * (1.0 + creak_shift);
            cycle_amp = if rng.chance(p.creak * 0.1) {
                0.15
            } else if odd {
                1.0 - p.creak * 0.5
            } else {
                1.0
            };
        }
        let g = glottal(phase, oq) * cycle_amp;
        let period = SR / f.max(10.0);
        let excitation = (g - g_prev) * period * 0.3;
        g_prev = g;

        if i % FILTER_STRIDE == 0 {
            let k = smoothstep(u);
            f1.set_bandpass(lerp(p.f1[0], p.f1[1], k), p.formant_q);
            f2.set_bandpass(lerp(p.f2[0], p.f2[1], k), p.formant_q * 1.3);
        }
        let voice = f1.process(excitation) + 0.6 * f2.process(excitation) + p.chest * chest.process(g);

        if rough_timer == 0 {
            rough_timer = (SR / (p.roughness_rate.max(1.0) * rng.range(0.7, 1.3))) as usize;
            rough_target = rng.next_f32();
        }
        rough_timer -= 1;
        rough += (rough_target - rough) * 0.01;
        let am = 1.0 - p.roughness * 0.8 * rough;

        let venv = if tv < 0.0 {
            0.0
        } else if tv < attack {
            tv / attack
        } else if tv < voiced {
            1.0 - 0.25 * u
        } else if release > 0.0 {
            let r = (1.0 - (tv - voiced) / release).max(0.0);
            0.75 * r * r
        } else {
            0.0
        };

        let gate = if p.hiccup > 0.0 {
            let d = tv - hiccup_at;
            if d < 0.0 {
                (-d / 0.01).min(1.0)
            } else if d < HICCUP_GAP {
                0.0
            } else {
                ((d - HICCUP_GAP) / 0.008).min(1.0)
            }
        } else {
            1.0
        };

        let benv = if tv < 0.0 {
            (t / 0.005).min(1.0) * (1.0 - 0.3 * t / onset.max(1e-3))
        } else if onset > 0.0 {
            0.35 * venv + 0.7 * (1.0 - tv / 0.05).max(0.0)
        } else {
            0.35 * venv
        };
        let breath = breath_bp.process(rng.bipolar()) * p.breath * benv * 2.5;

        out.push((voice * am * venv + breath) * gate * p.volume);
    }
    out
}
