//! Classic sfxr-style chiptune voice, with parameters in physical units.

use crate::SAMPLE_RATE;
use crate::dsp::{Biquad, samples_for};
use crate::rng::Rng;
use std::f32::consts::TAU;

const SR: f32 = SAMPLE_RATE as f32;
/// Filter coefficients are refreshed this often (samples) while sweeping.
const FILTER_STRIDE: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Waveform {
    /// Pulse wave; see [`SfxrParams::duty`].
    Square,
    Saw,
    Sine,
    Triangle,
    /// sfxr-style sample-and-hold noise: 32 random values per oscillator period,
    /// so `freq` sets the colour (low = rumble, high = hiss).
    Noise,
}

/// Parameters for [`sfxr`]. Times are seconds, frequencies Hz, slides octaves/second.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SfxrParams {
    pub wave: Waveform,
    /// Linear rise time.
    pub attack: f32,
    pub sustain: f32,
    /// Extra level at the start of the sustain, fading out over it (0 = none, 1 = double).
    pub punch: f32,
    /// Linear fall to silence.
    pub decay: f32,
    /// Start frequency.
    pub freq: f32,
    /// The sound ends early once the slide drops the frequency below this (0 = never).
    pub min_freq: f32,
    pub slide: f32,
    /// Change of `slide` per second (octaves/second²).
    pub delta_slide: f32,
    /// Vibrato depth as a fraction of the frequency.
    pub vibrato_depth: f32,
    pub vibrato_rate: f32,
    /// Frequency multiplier applied once at `arp_time` (1 = off).
    pub arp_mult: f32,
    pub arp_time: f32,
    /// Square-wave duty cycle (0..1).
    pub duty: f32,
    /// Duty change per second.
    pub duty_sweep: f32,
    /// Restart pitch, slide, duty and arpeggio every `repeat` seconds (0 = off).
    pub repeat: f32,
    /// Resonant low-pass cutoff (0 = off).
    pub lpf_cutoff: f32,
    /// Low-pass cutoff sweep (octaves/second).
    pub lpf_sweep: f32,
    /// Low-pass Q (0.707 = no resonance).
    pub lpf_resonance: f32,
    /// High-pass cutoff (0 = off).
    pub hpf_cutoff: f32,
    /// High-pass cutoff sweep (octaves/second).
    pub hpf_sweep: f32,
    pub volume: f32,
}

impl SfxrParams {
    pub const DEFAULT: SfxrParams = SfxrParams {
        wave: Waveform::Square,
        attack: 0.0,
        sustain: 0.1,
        punch: 0.0,
        decay: 0.1,
        freq: 440.0,
        min_freq: 0.0,
        slide: 0.0,
        delta_slide: 0.0,
        vibrato_depth: 0.0,
        vibrato_rate: 0.0,
        arp_mult: 1.0,
        arp_time: 0.0,
        duty: 0.5,
        duty_sweep: 0.0,
        repeat: 0.0,
        lpf_cutoff: 0.0,
        lpf_sweep: 0.0,
        lpf_resonance: std::f32::consts::FRAC_1_SQRT_2,
        hpf_cutoff: 0.0,
        hpf_sweep: 0.0,
        volume: 0.5,
    };

    /// Envelope length in seconds (the sound may end earlier because of `min_freq`).
    pub fn duration(&self) -> f32 {
        self.attack.max(0.0) + self.sustain.max(0.0) + self.decay.max(0.0)
    }
}

impl Default for SfxrParams {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// PolyBLEP correction for a unit step at phase 0 (reduces aliasing of square/saw).
#[inline]
fn poly_blep(t: f32, dt: f32) -> f32 {
    if t < dt {
        let x = t / dt;
        x + x - x * x - 1.0
    } else if t > 1.0 - dt {
        let x = (t - 1.0) / dt;
        x * x + x + x + 1.0
    } else {
        0.0
    }
}

/// Render an sfxr-style voice. `seed` only affects the noise waveform.
pub fn sfxr(p: &SfxrParams, seed: u64) -> Vec<f32> {
    let attack = p.attack.max(0.0);
    let sustain = p.sustain.max(0.0);
    let decay = p.decay.max(0.0);
    let n = samples_for(p.duration());
    let dt = 1.0 / SR;
    let mut rng = Rng::new(seed);
    let mut out = Vec::with_capacity(n);

    let mut freq = p.freq.max(1.0);
    let mut slide = p.slide;
    let mut duty = p.duty;
    let mut arp_done = p.arp_mult == 1.0;
    let mut rep_t = 0.0f32;
    let mut phase = 0.0f32;
    let mut noise_idx = 0usize;
    let mut noise_val = rng.bipolar();

    let mut lpf_cut = p.lpf_cutoff;
    let mut hpf_cut = p.hpf_cutoff;
    let lpf_on = p.lpf_cutoff > 0.0;
    let hpf_on = p.hpf_cutoff > 0.0;
    let mut lpf = Biquad::lowpass(lpf_cut.max(1.0), p.lpf_resonance);
    let mut hpf = Biquad::highpass(hpf_cut.max(1.0), std::f32::consts::FRAC_1_SQRT_2);
    let lpf_step = (p.lpf_sweep * dt * FILTER_STRIDE as f32).exp2();
    let hpf_step = (p.hpf_sweep * dt * FILTER_STRIDE as f32).exp2();

    for i in 0..n {
        let t = i as f32 * dt;

        if p.repeat > 0.0 && rep_t >= p.repeat {
            rep_t -= p.repeat;
            freq = p.freq.max(1.0);
            slide = p.slide;
            duty = p.duty;
            arp_done = p.arp_mult == 1.0;
        }
        if !arp_done && rep_t >= p.arp_time {
            freq *= p.arp_mult;
            arp_done = true;
        }
        rep_t += dt;

        slide += p.delta_slide * dt;
        if slide != 0.0 {
            freq *= (slide * dt).exp2();
        }
        if freq < p.min_freq {
            break;
        }
        freq = freq.min(SR * 0.45);

        let mut f = freq;
        if p.vibrato_depth != 0.0 {
            f *= 1.0 + p.vibrato_depth * (TAU * p.vibrato_rate * t).sin();
        }
        let inc = (f * dt).clamp(0.0, 0.5);
        duty = (duty + p.duty_sweep * dt).clamp(0.02, 0.98);

        phase += inc;
        if phase >= 1.0 {
            phase -= phase.floor();
        }

        let s = match p.wave {
            Waveform::Square => {
                let naive = if phase < duty { 1.0 } else { -1.0 };
                let shifted = (phase + 1.0 - duty).fract();
                naive + poly_blep(phase, inc) - poly_blep(shifted, inc)
            }
            Waveform::Saw => 2.0 * phase - 1.0 - poly_blep(phase, inc),
            Waveform::Sine => (TAU * phase).sin(),
            Waveform::Triangle => 4.0 * (phase - 0.5).abs() - 1.0,
            Waveform::Noise => {
                let idx = (phase * 32.0) as usize;
                if idx != noise_idx || inc * 32.0 >= 1.0 {
                    noise_idx = idx;
                    noise_val = rng.bipolar();
                }
                noise_val
            }
        };

        let env = if t < attack {
            t / attack
        } else if t < attack + sustain {
            1.0 + p.punch * (1.0 - (t - attack) / sustain)
        } else if decay > 0.0 {
            (1.0 - (t - attack - sustain) / decay).max(0.0)
        } else {
            0.0
        };

        let mut y = s;
        if i % FILTER_STRIDE == 0 {
            if lpf_on && p.lpf_sweep != 0.0 {
                lpf_cut = (lpf_cut * lpf_step).clamp(20.0, SR * 0.45);
                lpf.set_lowpass(lpf_cut, p.lpf_resonance);
            }
            if hpf_on && p.hpf_sweep != 0.0 {
                hpf_cut = (hpf_cut * hpf_step).clamp(5.0, SR * 0.45);
                hpf.set_highpass(hpf_cut, std::f32::consts::FRAC_1_SQRT_2);
            }
        }
        if lpf_on {
            y = lpf.process(y);
        }
        if hpf_on {
            y = hpf.process(y);
        }
        out.push(y * env * p.volume);
    }
    out
}
