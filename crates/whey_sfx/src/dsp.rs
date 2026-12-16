//! Small DSP building blocks shared by the synths and presets.

use crate::SAMPLE_RATE;
use std::f32::consts::PI;

const SR: f32 = SAMPLE_RATE as f32;
/// Filter cutoffs are clamped below this fraction of the sample rate to stay stable.
const MAX_CUTOFF: f32 = SR * 0.45;
const MIN_CUTOFF: f32 = 5.0;

/// Biquad filter (RBJ cookbook), transposed direct form II.
///
/// The `set_*` methods change the response while keeping the filter state, so they
/// can be called every few samples to sweep a filter without clicks.
#[derive(Clone, Copy, Debug)]
pub struct Biquad {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    z1: f32,
    z2: f32,
}

impl Default for Biquad {
    fn default() -> Self {
        Self::passthrough()
    }
}

impl Biquad {
    pub const fn passthrough() -> Self {
        Self { b0: 1.0, b1: 0.0, b2: 0.0, a1: 0.0, a2: 0.0, z1: 0.0, z2: 0.0 }
    }

    pub fn lowpass(cutoff: f32, q: f32) -> Self {
        let mut f = Self::passthrough();
        f.set_lowpass(cutoff, q);
        f
    }

    pub fn highpass(cutoff: f32, q: f32) -> Self {
        let mut f = Self::passthrough();
        f.set_highpass(cutoff, q);
        f
    }

    /// Band-pass with 0 dB gain at `center`.
    pub fn bandpass(center: f32, q: f32) -> Self {
        let mut f = Self::passthrough();
        f.set_bandpass(center, q);
        f
    }

    fn prepare(freq: f32, q: f32) -> (f32, f32) {
        let w0 = 2.0 * PI * freq.clamp(MIN_CUTOFF, MAX_CUTOFF) / SR;
        let alpha = w0.sin() / (2.0 * q.max(0.1));
        (w0.cos(), alpha)
    }

    fn set(&mut self, b: [f32; 3], a0: f32, a1: f32, a2: f32) {
        let inv = 1.0 / a0;
        self.b0 = b[0] * inv;
        self.b1 = b[1] * inv;
        self.b2 = b[2] * inv;
        self.a1 = a1 * inv;
        self.a2 = a2 * inv;
    }

    pub fn set_lowpass(&mut self, cutoff: f32, q: f32) {
        let (c, alpha) = Self::prepare(cutoff, q);
        let b = (1.0 - c) * 0.5;
        self.set([b, 1.0 - c, b], 1.0 + alpha, -2.0 * c, 1.0 - alpha);
    }

    pub fn set_highpass(&mut self, cutoff: f32, q: f32) {
        let (c, alpha) = Self::prepare(cutoff, q);
        let b = (1.0 + c) * 0.5;
        self.set([b, -(1.0 + c), b], 1.0 + alpha, -2.0 * c, 1.0 - alpha);
    }

    pub fn set_bandpass(&mut self, center: f32, q: f32) {
        let (c, alpha) = Self::prepare(center, q);
        self.set([alpha, 0.0, -alpha], 1.0 + alpha, -2.0 * c, 1.0 - alpha);
    }

    #[inline]
    pub fn process(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.z1;
        self.z1 = self.b1 * x - self.a1 * y + self.z2;
        self.z2 = self.b2 * x - self.a2 * y;
        y
    }
}

/// Frequency (Hz) of a MIDI note number (69 = A4 = 440 Hz).
pub fn note_hz(midi: f32) -> f32 {
    440.0 * ((midi - 69.0) / 12.0).exp2()
}

/// Number of samples in `seconds` at [`SAMPLE_RATE`].
pub fn samples_for(seconds: f32) -> usize {
    (seconds.max(0.0) * SR).round() as usize
}

/// Duration of `samples` in seconds at [`SAMPLE_RATE`].
pub fn seconds_of(samples: &[f32]) -> f32 {
    samples.len() as f32 / SR
}

/// Add `src * gain` into `dst` starting at `at` seconds, growing `dst` as needed.
pub fn mix_into(dst: &mut Vec<f32>, src: &[f32], at: f32, gain: f32) {
    let offset = samples_for(at);
    let end = offset + src.len();
    if dst.len() < end {
        dst.resize(end, 0.0);
    }
    for (d, s) in dst[offset..end].iter_mut().zip(src) {
        *d += s * gain;
    }
}

pub fn peak(samples: &[f32]) -> f32 {
    samples.iter().fold(0.0f32, |m, s| m.max(s.abs()))
}

pub fn rms(samples: &[f32]) -> f32 {
    if samples.is_empty() {
        return 0.0;
    }
    let sum: f64 = samples.iter().map(|&s| f64::from(s) * f64::from(s)).sum();
    (sum / samples.len() as f64).sqrt() as f32
}

/// Scale so the absolute peak equals `target` (silence is left untouched).
pub fn normalize(samples: &mut [f32], target: f32) {
    let p = peak(samples);
    if p > 1e-9 {
        let g = target / p;
        samples.iter_mut().for_each(|s| *s *= g);
    }
}

/// Linear fade-in and fade-out (seconds) to avoid clicks at the edges.
pub fn fade_edges(samples: &mut [f32], fade_in: f32, fade_out: f32) {
    let len = samples.len();
    let n_in = samples_for(fade_in).min(len);
    for (i, s) in samples[..n_in].iter_mut().enumerate() {
        *s *= i as f32 / n_in as f32;
    }
    let n_out = samples_for(fade_out).min(len);
    for (i, s) in samples[len - n_out..].iter_mut().rev().enumerate() {
        *s *= i as f32 / n_out as f32;
    }
}

/// In-place 2nd-order high-pass (DC / rumble removal).
pub fn highpass(samples: &mut [f32], cutoff: f32) {
    let mut f = Biquad::highpass(cutoff, std::f32::consts::FRAC_1_SQRT_2);
    samples.iter_mut().for_each(|s| *s = f.process(*s));
}

/// In-place 2nd-order low-pass.
pub fn lowpass(samples: &mut [f32], cutoff: f32) {
    let mut f = Biquad::lowpass(cutoff, std::f32::consts::FRAC_1_SQRT_2);
    samples.iter_mut().for_each(|s| *s = f.process(*s));
}

/// `tanh` saturation relative to the current peak: thickens impacts, keeps the peak.
pub fn soft_clip(samples: &mut [f32], drive: f32) {
    let p = peak(samples);
    if p <= 1e-9 || drive <= 0.0 {
        return;
    }
    let norm = drive.tanh();
    for s in samples.iter_mut() {
        *s = (*s / p * drive).tanh() / norm * p;
    }
}

/// Drop the trailing samples quieter than `threshold`.
pub fn trim_end(samples: &mut Vec<f32>, threshold: f32) {
    let keep = samples.iter().rposition(|s| s.abs() > threshold).map_or(0, |i| i + 1);
    samples.truncate(keep);
}

#[inline]
pub(crate) fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

#[inline]
pub(crate) fn smoothstep(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Three-point contour interpolated in log-frequency over `u` in `[0, 1]`.
#[inline]
pub(crate) fn contour(ln: &[f32; 3], u: f32) -> f32 {
    if u < 0.5 { lerp(ln[0], ln[1], u * 2.0).exp() } else { lerp(ln[1], ln[2], (u * 2.0 - 1.0).min(1.0)).exp() }
}
