//! Sound designs for every [`Sfx`], built from the public synth blocks.

use crate::body_noises::{BelchParams, FartParams, belch, fart};
use crate::dsp::{Biquad, fade_edges, mix_into, note_hz, peak, samples_for, seconds_of, soft_clip};
use crate::rng::Rng;
use crate::sfxr::{SfxrParams, Waveform, sfxr};
use crate::{SAMPLE_RATE, Sfx};
use std::f32::consts::TAU;

const SR: f32 = SAMPLE_RATE as f32;
const D: SfxrParams = SfxrParams::DEFAULT;
const F: FartParams = FartParams::DEFAULT;
const B: BelchParams = BelchParams::DEFAULT;

/// Fart designs for `Sfx::Toot(variant)`; `variant` wraps modulo 8.
///
/// 0 classic toot, 1 squeaker, 2 long low rumble, 3 staccato brap-brap-brap, 4 wet,
/// 5 trumpet, 6 motor-boat flutter, 7 tiny pfft.
pub fn toot_params(variant: u8) -> FartParams {
    match variant % Sfx::TOOT_VARIANTS {
        0 => F,
        1 => FartParams {
            duration: 0.34,
            tail: 0.05,
            body_decay: 0.15,
            pitch: [205.0, 255.0, 330.0],
            droop: 1.1,
            jitter: 0.12,
            duty: 0.15,
            brightness: 0.2,
            flutter_rate: 42.0,
            flutter_depth: 0.25,
            cutoff: 1900.0,
            resonance: 4.5,
            wetness: 0.04,
            noise_freq: 2200.0,
            sputter: 0.0,
            ..F
        },
        2 => FartParams {
            duration: 1.05,
            attack: 0.03,
            tail: 0.15,
            body_decay: 0.2,
            pitch: [72.0, 62.0, 55.0],
            jitter: 0.35,
            duty: 0.5,
            brightness: 0.65,
            flutter_rate: 18.0,
            flutter_depth: 0.55,
            flutter_jitter: 0.5,
            cutoff: 850.0,
            resonance: 2.5,
            wetness: 0.15,
            noise_freq: 500.0,
            sputter: 0.2,
            ..F
        },
        3 => FartParams {
            duration: 0.62,
            tail: 0.04,
            body_decay: 0.25,
            pitch: [155.0, 135.0, 100.0],
            jitter: 0.3,
            brightness: 0.4,
            flutter_rate: 32.0,
            flutter_depth: 0.5,
            cutoff: 1250.0,
            resonance: 2.5,
            bursts: 4,
            burst_gap: 0.35,
            ..F
        },
        4 => FartParams {
            duration: 0.6,
            tail: 0.1,
            pitch: [95.0, 110.0, 80.0],
            jitter: 0.5,
            duty: 0.45,
            flutter_rate: 24.0,
            flutter_depth: 0.6,
            flutter_jitter: 0.6,
            cutoff: 900.0,
            resonance: 1.2,
            wetness: 0.7,
            noise_freq: 700.0,
            sputter: 0.6,
            bubbles: 18.0,
            ..F
        },
        5 => FartParams {
            duration: 0.62,
            attack: 0.015,
            tail: 0.1,
            body_decay: 0.1,
            pitch: [165.0, 196.0, 147.0],
            droop: 0.9,
            jitter: 0.04,
            duty: 0.25,
            brightness: 0.65,
            flutter_rate: 30.0,
            flutter_depth: 0.08,
            flutter_jitter: 0.1,
            vibrato_rate: 6.0,
            vibrato_depth: 0.035,
            cutoff: 1700.0,
            resonance: 3.0,
            wetness: 0.02,
            sputter: 0.0,
            ..F
        },
        6 => FartParams {
            duration: 0.72,
            tail: 0.08,
            body_decay: 0.2,
            pitch: [100.0, 106.0, 88.0],
            jitter: 0.2,
            duty: 0.4,
            brightness: 0.6,
            flutter_rate: 46.0,
            flutter_depth: 0.95,
            flutter_jitter: 0.1,
            cutoff: 1300.0,
            resonance: 2.0,
            wetness: 0.08,
            sputter: 0.05,
            ..F
        },
        _ => FartParams {
            duration: 0.11,
            attack: 0.004,
            tail: 0.04,
            body_decay: 0.4,
            pitch: [190.0, 165.0, 120.0],
            jitter: 0.3,
            duty: 0.3,
            flutter_rate: 35.0,
            flutter_depth: 0.3,
            cutoff: 1500.0,
            resonance: 1.5,
            wetness: 0.8,
            noise_freq: 1500.0,
            sputter: 0.2,
            ..F
        },
    }
}

/// Belch designs for `Sfx::Belch(variant)`; `variant` wraps modulo 6.
///
/// 0 standard BUUURP, 1 short urp, 2 epic rolling BWAAAAARP, 3 hiccup-burp,
/// 4 high-pitched elf brrp, 5 thunderous low.
pub fn belch_params(variant: u8) -> BelchParams {
    match variant % Sfx::BELCH_VARIANTS {
        0 => B,
        1 => BelchParams {
            duration: 0.22,
            attack: 0.01,
            release: 0.06,
            pitch: [110.0, 102.0, 86.0],
            creak: 0.3,
            f1: [600.0, 500.0],
            f2: [1200.0, 950.0],
            ..B
        },
        2 => BelchParams {
            duration: 1.2,
            attack: 0.03,
            release: 0.2,
            pitch: [122.0, 95.0, 64.0],
            jitter: 0.25,
            creak: 0.5,
            roughness: 0.6,
            roughness_rate: 25.0,
            f1: [480.0, 760.0],
            f2: [880.0, 1300.0],
            formant_q: 4.5,
            chest: 0.45,
            ..B
        },
        3 => BelchParams {
            duration: 0.6,
            attack: 0.006,
            release: 0.1,
            pitch: [150.0, 102.0, 82.0],
            creak: 0.35,
            f1: [650.0, 540.0],
            f2: [1250.0, 1000.0],
            hiccup: 0.17,
            ..B
        },
        4 => BelchParams {
            duration: 0.33,
            attack: 0.01,
            release: 0.07,
            pitch: [205.0, 232.0, 180.0],
            jitter: 0.15,
            creak: 0.35,
            open_quotient: 0.4,
            roughness: 0.7,
            roughness_rate: 45.0,
            f1: [720.0, 620.0],
            f2: [1450.0, 1250.0],
            formant_q: 3.5,
            chest: 0.15,
            ..B
        },
        _ => BelchParams {
            duration: 0.85,
            attack: 0.025,
            release: 0.16,
            pitch: [70.0, 62.0, 52.0],
            jitter: 0.3,
            creak: 0.6,
            open_quotient: 0.55,
            roughness: 0.6,
            roughness_rate: 22.0,
            f1: [520.0, 600.0],
            f2: [880.0, 1000.0],
            chest: 0.6,
            breath: 0.15,
            ..B
        },
    }
}

/// Andead's "HRRNGH": breathy onset, low creaky voice, "uh" closing toward "ng".
pub fn grunt_params() -> BelchParams {
    BelchParams {
        duration: 0.32,
        attack: 0.015,
        release: 0.07,
        pitch: [80.0, 90.0, 72.0],
        jitter: 0.25,
        creak: 0.3,
        open_quotient: 0.55,
        roughness: 0.45,
        roughness_rate: 35.0,
        f1: [640.0, 380.0],
        f2: [1150.0, 950.0],
        formant_q: 4.0,
        chest: 0.5,
        breath: 0.35,
        breath_onset: 0.07,
        ..B
    }
}

/// Raw (un-normalised) rendering of `sfx`; `render` post-processes this.
pub(crate) fn raw(sfx: Sfx) -> Vec<f32> {
    match sfx {
        Sfx::JumpUruk => jump_uruk(),
        Sfx::JumpAndead => jump_andead(),
        Sfx::JumpFelyna => jump_felyna(),
        Sfx::JumpOtto => jump_otto(),
        Sfx::JumpSmall => jump_small(),
        Sfx::SuperJump => super_jump(),
        Sfx::Land => land(),
        Sfx::HeavyLand => heavy_land(),
        Sfx::Pickup => pickup(),
        Sfx::Throw => whoosh(0.28, 450.0, 2800.0, 2.0, 0.4, 116),
        Sfx::Hurt => hurt(),
        Sfx::HurtOtto => hurt_otto(),
        Sfx::Downed => downed(),
        Sfx::Heal => heal(),
        Sfx::Lever => lever(),
        Sfx::Door => door(),
        Sfx::Smash => smash(),
        Sfx::Break => shatter(),
        Sfx::Grunt => belch(&grunt_params(), 170),
        Sfx::ChargeAlert => charge_alert(),
        Sfx::Charge => charge(),
        Sfx::Arrow => arrow(),
        Sfx::ArrowHit => arrow_hit(),
        Sfx::BubbleCast => bubble_cast(),
        Sfx::BubblePop => bubble_pop(),
        Sfx::Freeze => freeze_core(),
        Sfx::Unfreeze => unfreeze(),
        Sfx::Dart => dart(),
        Sfx::ClippySummon => clippy_summon(),
        Sfx::ClippyDismiss => clippy_dismiss(),
        Sfx::Poof => poof(),
        Sfx::Squeak => squeak(),
        Sfx::RatHit => rat_hit(),
        Sfx::Clear => clear(),
        Sfx::Blip => blip(),
        Sfx::Join => join(),
        Sfx::Swap => swap(),
        Sfx::Toot(v) => {
            let v = v % Sfx::TOOT_VARIANTS;
            fart(&toot_params(v), 0xF0A7_0000 + u64::from(v))
        }
        Sfx::Belch(v) => belch_sound(v % Sfx::BELCH_VARIANTS),
        Sfx::Flame => flame(),
        Sfx::GasHiss => gas_hiss(),
        Sfx::Thruster => thruster(),
        Sfx::Drink => drink(),
        Sfx::Crash => crash(),
        Sfx::Tink => tink(),
        Sfx::Snack => snack(),
        Sfx::Reset => reset(),
        Sfx::Panic => panic_squeaks(),
        Sfx::Chalk => chalk(),
        Sfx::Explosion => explosion(),
        Sfx::Bounce => bounce(),
        Sfx::Snore => snore(),
        Sfx::Chomp => chomp(),
        Sfx::PowerUp => power_up(),
    }
}

// ---------------------------------------------------------------------------
// Building blocks
// ---------------------------------------------------------------------------

/// Mix `src` into `out` at `at` seconds, scaled so its own peak equals `level`.
fn layer(out: &mut Vec<f32>, src: Vec<f32>, at: f32, level: f32) {
    let p = peak(&src);
    if p > 1e-9 {
        mix_into(out, &src, at, level / p);
    }
}

/// Band-passed noise sweeping from `f0` to `f1`, loudest at `peak_at` (0..1 of `dur`).
fn whoosh(dur: f32, f0: f32, f1: f32, q: f32, peak_at: f32, seed: u64) -> Vec<f32> {
    let n = samples_for(dur).max(1);
    let peak_at = peak_at.clamp(0.02, 0.98);
    let ratio = f1 / f0;
    let mut rng = Rng::new(seed);
    let mut bp = Biquad::bandpass(f0, q);
    (0..n)
        .map(|i| {
            let u = i as f32 / n as f32;
            if i % 32 == 0 {
                bp.set_bandpass(f0 * ratio.powf(u), q);
            }
            let e = if u < peak_at { u / peak_at } else { (1.0 - u) / (1.0 - peak_at) };
            bp.process(rng.bipolar()) * e * e * (3.0 - 2.0 * e)
        })
        .collect()
}

/// Sine body with an exponential pitch drop and decay plus a noise click: impacts.
fn thump(dur: f32, f0: f32, f1: f32, click: f32, seed: u64) -> Vec<f32> {
    let n = samples_for(dur).max(1);
    let mut rng = Rng::new(seed);
    let mut lp = Biquad::lowpass(3500.0, 0.7);
    let mut phase = 0.0f32;
    (0..n)
        .map(|i| {
            let t = i as f32 / SR;
            let u = i as f32 / n as f32;
            let f = f1 + (f0 - f1) * (-t / (dur * 0.2)).exp();
            phase = (phase + f / SR).fract();
            let body = (TAU * phase).sin() * (-t / (dur * 0.35)).exp() * (1.0 - u);
            body + lp.process(rng.bipolar()) * (-t / 0.004).exp() * click
        })
        .collect()
}

/// Sparse random clicks (fire crackle, debris, crunch). `density` clicks/second at the
/// start, fading toward zero by the end as `fade` goes 0 → 1.
fn crackle(dur: f32, density: f32, fade: f32, hp: f32, seed: u64) -> Vec<f32> {
    let n = samples_for(dur).max(1);
    let mut rng = Rng::new(seed);
    let mut hpf = Biquad::highpass(hp, 0.7);
    let mut amp = 0.0f32;
    let mut k = 0.0f32;
    (0..n)
        .map(|i| {
            let u = i as f32 / n as f32;
            if rng.chance(density * (1.0 - fade * u) / SR) {
                amp = rng.range(0.3, 1.0);
                k = (-1.0 / (rng.range(0.0008, 0.004) * SR)).exp();
            }
            let s = rng.bipolar() * amp;
            amp *= k;
            hpf.process(s)
        })
        .collect()
}

/// Additive bell/metal tone; `partials` are (frequency ratio, amplitude, decay seconds).
fn chime(freq: f32, partials: &[(f32, f32, f32)], dur: f32) -> Vec<f32> {
    let n = samples_for(dur).max(1);
    let mut out = vec![0.0f32; n];
    for &(ratio, amp, tau) in partials {
        let f = freq * ratio;
        if f >= SR * 0.45 {
            continue;
        }
        let k = (-1.0 / (tau * SR)).exp();
        let mut a = amp;
        let mut phase = 0.0f32;
        for o in out.iter_mut() {
            phase = (phase + f / SR).fract();
            *o += (TAU * phase).sin() * a;
            a *= k;
        }
    }
    fade_edges(&mut out, 0.0015, 0.004);
    out
}

/// Cartoon spring: a twangy tone whose pitch wobbles with decaying depth while sliding.
fn boing(dur: f32, base: f32, rate: f32, depth: f32, slide: f32) -> Vec<f32> {
    let n = samples_for(dur).max(1);
    let mut phase = 0.0f32;
    (0..n)
        .map(|i| {
            let t = i as f32 / SR;
            let u = i as f32 / n as f32;
            let wobble = 1.0 + depth * (-t / (dur * 0.3)).exp() * (TAU * rate * t).sin();
            let f = base * (slide * t).exp2() * wobble;
            phase = (phase + f / SR).fract();
            let s = (TAU * phase).sin();
            let twang = (2.5 * s).tanh() * 0.6 + 0.3 * (2.0 * TAU * phase).sin();
            let env = (t / 0.003).min(1.0) * (-t / (dur * 0.45)).exp() * (1.0 - u);
            twang * env
        })
        .collect()
}

/// Low-passed noise burst with a falling cutoff (smoke, chalk, air puffs).
fn puff(dur: f32, cut0: f32, cut1: f32, attack: f32, seed: u64) -> Vec<f32> {
    let n = samples_for(dur).max(1);
    let attack = attack.max(1e-4);
    let ratio = cut1 / cut0;
    let mut rng = Rng::new(seed);
    let mut lp = Biquad::lowpass(cut0, 0.8);
    (0..n)
        .map(|i| {
            let t = i as f32 / SR;
            let u = i as f32 / n as f32;
            if i % 32 == 0 {
                lp.set_lowpass(cut0 * ratio.powf(u), 0.8);
            }
            let env = if t < attack {
                t / attack
            } else {
                let r = 1.0 - u;
                r * r
            };
            lp.process(rng.bipolar()) * env
        })
        .collect()
}

fn note(wave: Waveform, midi: f32, sustain: f32, decay: f32, punch: f32) -> SfxrParams {
    SfxrParams { wave, freq: note_hz(midi), sustain, decay, punch, ..D }
}

// ---------------------------------------------------------------------------
// Movement
// ---------------------------------------------------------------------------

fn jump_uruk() -> Vec<f32> {
    let p = SfxrParams {
        freq: 262.0,
        slide: 2.6,
        duty: 0.45,
        duty_sweep: -0.8,
        sustain: 0.05,
        punch: 0.4,
        decay: 0.17,
        lpf_cutoff: 5200.0,
        ..D
    };
    sfxr(&p, 101)
}

fn jump_andead() -> Vec<f32> {
    let mut out = Vec::new();
    let body = SfxrParams {
        wave: Waveform::Saw,
        freq: 92.0,
        slide: 2.0,
        sustain: 0.07,
        punch: 0.5,
        decay: 0.2,
        lpf_cutoff: 1300.0,
        lpf_resonance: 1.8,
        ..D
    };
    layer(&mut out, sfxr(&body, 102), 0.0, 1.0);
    let hup = BelchParams {
        duration: 0.1,
        attack: 0.01,
        release: 0.05,
        pitch: [98.0, 110.0, 95.0],
        f1: [620.0, 520.0],
        f2: [1100.0, 1000.0],
        breath: 0.4,
        breath_onset: 0.025,
        creak: 0.3,
        ..B
    };
    layer(&mut out, belch(&hup, 103), 0.0, 0.55);
    out
}

fn jump_felyna() -> Vec<f32> {
    let mut out = Vec::new();
    let p = SfxrParams {
        wave: Waveform::Triangle,
        freq: 520.0,
        slide: 2.8,
        vibrato_depth: 0.03,
        vibrato_rate: 14.0,
        sustain: 0.04,
        decay: 0.16,
        ..D
    };
    layer(&mut out, sfxr(&p, 104), 0.0, 1.0);
    layer(&mut out, whoosh(0.2, 1800.0, 5500.0, 1.5, 0.3, 105), 0.0, 0.35);
    out
}

fn jump_otto() -> Vec<f32> {
    let p = SfxrParams { freq: 640.0, slide: 3.6, duty: 0.125, sustain: 0.03, decay: 0.12, hpf_cutoff: 350.0, ..D };
    sfxr(&p, 106)
}

fn jump_small() -> Vec<f32> {
    let p = SfxrParams { freq: 880.0, slide: 4.5, duty: 0.25, sustain: 0.02, decay: 0.065, ..D };
    sfxr(&p, 107)
}

fn super_jump() -> Vec<f32> {
    let mut out = Vec::new();
    layer(&mut out, boing(0.3, 130.0, 16.0, 0.3, 1.5), 0.0, 0.6);
    let rise = SfxrParams {
        freq: 200.0,
        slide: 2.2,
        delta_slide: 2.0,
        duty: 0.3,
        duty_sweep: 0.5,
        vibrato_depth: 0.06,
        vibrato_rate: 10.0,
        sustain: 0.22,
        punch: 0.3,
        decay: 0.33,
        lpf_cutoff: 6000.0,
        ..D
    };
    layer(&mut out, sfxr(&rise, 108), 0.02, 0.8);
    layer(&mut out, whoosh(0.6, 400.0, 4500.0, 1.2, 0.6, 109), 0.0, 0.5);
    out
}

fn land() -> Vec<f32> {
    let mut out = Vec::new();
    layer(&mut out, thump(0.13, 170.0, 70.0, 0.4, 110), 0.0, 1.0);
    layer(&mut out, puff(0.1, 1800.0, 500.0, 0.003, 111), 0.0, 0.5);
    out
}

fn heavy_land() -> Vec<f32> {
    let mut out = Vec::new();
    layer(&mut out, thump(0.32, 110.0, 38.0, 0.6, 112), 0.0, 1.0);
    layer(&mut out, puff(0.3, 700.0, 150.0, 0.004, 113), 0.0, 0.6);
    layer(&mut out, crackle(0.15, 300.0, 1.0, 800.0, 114), 0.0, 0.25);
    soft_clip(&mut out, 1.8);
    out
}

fn pickup() -> Vec<f32> {
    let p = SfxrParams {
        freq: 330.0,
        slide: 1.2,
        duty: 0.25,
        arp_mult: 1.5,
        arp_time: 0.05,
        sustain: 0.08,
        punch: 0.2,
        decay: 0.09,
        ..D
    };
    sfxr(&p, 115)
}

// ---------------------------------------------------------------------------
// Combat / status
// ---------------------------------------------------------------------------

fn hurt() -> Vec<f32> {
    let mut out = Vec::new();
    let tone = SfxrParams {
        wave: Waveform::Saw,
        freq: 520.0,
        slide: -3.2,
        sustain: 0.04,
        punch: 0.6,
        decay: 0.2,
        lpf_cutoff: 3800.0,
        ..D
    };
    layer(&mut out, sfxr(&tone, 117), 0.0, 1.0);
    let crunch =
        SfxrParams { wave: Waveform::Noise, freq: 900.0, slide: -2.0, sustain: 0.02, punch: 0.5, decay: 0.08, ..D };
    layer(&mut out, sfxr(&crunch, 118), 0.0, 0.5);
    out
}

fn hurt_otto() -> Vec<f32> {
    let p = SfxrParams {
        freq: 1050.0,
        slide: 5.0,
        delta_slide: -40.0,
        duty: 0.2,
        vibrato_depth: 0.05,
        vibrato_rate: 30.0,
        attack: 0.008,
        sustain: 0.11,
        punch: 0.3,
        decay: 0.12,
        ..D
    };
    sfxr(&p, 119)
}

fn downed() -> Vec<f32> {
    let mut out = Vec::new();
    let tri = Waveform::Triangle;
    layer(&mut out, sfxr(&note(tri, 67.0, 0.1, 0.08, 0.2), 120), 0.0, 0.9);
    layer(&mut out, sfxr(&note(tri, 63.0, 0.1, 0.08, 0.2), 121), 0.19, 0.9);
    let last = SfxrParams { slide: -0.7, vibrato_depth: 0.025, vibrato_rate: 6.0, ..note(tri, 60.0, 0.25, 0.32, 0.2) };
    layer(&mut out, sfxr(&last, 122), 0.38, 1.0);
    out
}

fn heal() -> Vec<f32> {
    let mut out = Vec::new();
    for (k, m) in [79.0, 83.0, 86.0, 91.0, 95.0, 98.0].into_iter().enumerate() {
        let p = SfxrParams { vibrato_depth: 0.01, vibrato_rate: 8.0, ..note(Waveform::Triangle, m, 0.03, 0.22, 0.3) };
        layer(&mut out, sfxr(&p, 130 + k as u64), k as f32 * 0.055, 0.8 - k as f32 * 0.06);
    }
    let sparkle = [(1.0, 1.0, 0.12), (2.0, 0.4, 0.06), (3.0, 0.2, 0.03)];
    layer(&mut out, chime(note_hz(98.0), &sparkle, 0.3), 0.3, 0.35);
    layer(&mut out, crackle(0.55, 90.0, 0.7, 6500.0, 137), 0.05, 0.2);
    out
}

fn smash() -> Vec<f32> {
    let mut out = Vec::new();
    layer(&mut out, thump(0.38, 150.0, 34.0, 1.0, 150), 0.0, 1.0);
    let crunch = SfxrParams {
        wave: Waveform::Noise,
        freq: 320.0,
        slide: -1.5,
        sustain: 0.03,
        punch: 0.8,
        decay: 0.26,
        lpf_cutoff: 3000.0,
        lpf_sweep: -3.0,
        ..D
    };
    layer(&mut out, sfxr(&crunch, 151), 0.0, 0.75);
    layer(&mut out, crackle(0.28, 500.0, 1.0, 1200.0, 152), 0.005, 0.4);
    soft_clip(&mut out, 2.2);
    out
}

fn shatter() -> Vec<f32> {
    let mut out = Vec::new();
    let burst = SfxrParams {
        wave: Waveform::Noise,
        freq: 2200.0,
        sustain: 0.02,
        punch: 0.9,
        decay: 0.22,
        hpf_cutoff: 900.0,
        ..D
    };
    layer(&mut out, sfxr(&burst, 160), 0.0, 0.9);
    layer(&mut out, thump(0.18, 200.0, 70.0, 0.5, 161), 0.0, 0.5);
    layer(&mut out, crackle(0.7, 260.0, 1.0, 1500.0, 162), 0.01, 0.6);
    let glass = [(1.0, 1.0, 0.03), (1.83, 0.5, 0.02), (2.71, 0.3, 0.012)];
    let mut rng = Rng::new(163);
    let mut t = 0.03;
    while t < 0.65 {
        let ping = chime(rng.range(2600.0, 6200.0), &glass, 0.09);
        let level = rng.range(0.3, 0.6) * (1.0 - t);
        layer(&mut out, ping, t, level);
        t += rng.range(0.02, 0.07) * (1.0 + 2.0 * t);
    }
    soft_clip(&mut out, 2.0);
    out
}

fn charge_alert() -> Vec<f32> {
    let brass = |midi: f32, sustain: f32, decay: f32, seed: u64| {
        let p = SfxrParams {
            wave: Waveform::Saw,
            freq: note_hz(midi),
            attack: 0.006,
            sustain,
            punch: 0.7,
            decay,
            vibrato_depth: 0.006,
            vibrato_rate: 7.0,
            lpf_cutoff: 3500.0,
            lpf_sweep: -4.5,
            lpf_resonance: 1.5,
            ..D
        };
        sfxr(&p, seed)
    };
    let mut out = Vec::new();
    layer(&mut out, brass(65.0, 0.02, 0.03, 175), 0.0, 0.5);
    layer(&mut out, brass(67.0, 0.09, 0.17, 176), 0.055, 1.0);
    layer(&mut out, brass(74.0, 0.09, 0.17, 177), 0.055, 0.7);
    layer(&mut out, brass(79.0, 0.09, 0.15, 178), 0.055, 0.5);
    soft_clip(&mut out, 1.4);
    out
}

fn charge() -> Vec<f32> {
    let mut out = Vec::new();
    let mut rng = Rng::new(180);
    let mut t = 0.0f32;
    let mut k = 0;
    while t < 0.55 {
        let level = (0.55 + 0.45 * (t / 0.2).min(1.0)) * (1.0 - t * 0.6);
        let hoof = thump(0.09, rng.range(120.0, 150.0), 50.0, 0.7, 181 + k);
        layer(&mut out, hoof, t, level);
        t += rng.range(0.055, 0.075);
        k += 1;
    }
    let rumble = SfxrParams {
        wave: Waveform::Noise,
        freq: 60.0,
        attack: 0.05,
        sustain: 0.35,
        decay: 0.25,
        lpf_cutoff: 600.0,
        ..D
    };
    layer(&mut out, sfxr(&rumble, 199), 0.0, 0.6);
    layer(&mut out, whoosh(0.6, 300.0, 900.0, 0.8, 0.5, 198), 0.0, 0.35);
    soft_clip(&mut out, 1.5);
    out
}

fn arrow() -> Vec<f32> {
    let mut out = Vec::new();
    let twang = SfxrParams {
        wave: Waveform::Saw,
        freq: 300.0,
        slide: -0.8,
        vibrato_depth: 0.03,
        vibrato_rate: 25.0,
        sustain: 0.01,
        punch: 0.8,
        decay: 0.24,
        lpf_cutoff: 2600.0,
        lpf_sweep: -4.0,
        lpf_resonance: 2.5,
        ..D
    };
    layer(&mut out, sfxr(&twang, 200), 0.0, 1.0);
    layer(&mut out, whoosh(0.26, 3200.0, 900.0, 2.5, 0.25, 201), 0.03, 0.55);
    out
}

fn arrow_hit() -> Vec<f32> {
    let mut out = Vec::new();
    layer(&mut out, thump(0.16, 280.0, 95.0, 0.9, 210), 0.0, 1.0);
    let wood = [(1.0, 1.0, 0.03), (2.4, 0.5, 0.015)];
    layer(&mut out, chime(420.0, &wood, 0.12), 0.0, 0.35);
    out
}

fn tink() -> Vec<f32> {
    let mut out = Vec::new();
    let metal = [(1.0, 1.0, 0.12), (2.71, 0.6, 0.08), (5.15, 0.35, 0.05), (8.3, 0.2, 0.03)];
    layer(&mut out, chime(2200.0, &metal, 0.28), 0.0, 1.0);
    layer(&mut out, puff(0.01, 9000.0, 4000.0, 0.0005, 455), 0.0, 0.5);
    out
}

// ---------------------------------------------------------------------------
// Environment
// ---------------------------------------------------------------------------

fn lever() -> Vec<f32> {
    let mut out = Vec::new();
    let ratchet = [(1.0, 1.0, 0.012), (1.57, 0.6, 0.008), (2.9, 0.4, 0.005)];
    layer(&mut out, chime(1900.0, &ratchet, 0.05), 0.0, 0.6);
    layer(&mut out, puff(0.02, 6000.0, 2000.0, 0.0005, 140), 0.0, 0.7);
    layer(&mut out, thump(0.09, 320.0, 140.0, 0.8, 141), 0.075, 1.0);
    let clack = [(1.0, 1.0, 0.02), (2.3, 0.5, 0.012)];
    layer(&mut out, chime(1200.0, &clack, 0.06), 0.075, 0.5);
    out
}

fn door() -> Vec<f32> {
    let mut out = Vec::new();
    let rumble = SfxrParams {
        wave: Waveform::Noise,
        freq: 45.0,
        attack: 0.12,
        sustain: 0.55,
        decay: 0.3,
        lpf_cutoff: 450.0,
        ..D
    };
    layer(&mut out, sfxr(&rumble, 142), 0.0, 0.8);
    let grind = SfxrParams {
        wave: Waveform::Saw,
        freq: 48.0,
        slide: 0.15,
        vibrato_depth: 0.08,
        vibrato_rate: 5.0,
        attack: 0.1,
        sustain: 0.55,
        decay: 0.3,
        lpf_cutoff: 260.0,
        lpf_resonance: 2.0,
        ..D
    };
    layer(&mut out, sfxr(&grind, 143), 0.0, 0.6);
    let creak = SfxrParams {
        wave: Waveform::Saw,
        freq: 210.0,
        slide: -0.3,
        vibrato_depth: 0.12,
        vibrato_rate: 9.0,
        attack: 0.15,
        sustain: 0.25,
        decay: 0.2,
        lpf_cutoff: 1500.0,
        lpf_resonance: 4.0,
        hpf_cutoff: 300.0,
        ..D
    };
    layer(&mut out, sfxr(&creak, 144), 0.12, 0.3);
    layer(&mut out, thump(0.25, 120.0, 40.0, 0.7, 145), 0.85, 1.0);
    out
}

fn reset() -> Vec<f32> {
    let mut out = Vec::new();
    layer(&mut out, whoosh(0.45, 300.0, 5000.0, 1.5, 0.8, 470), 0.0, 0.8);
    let rewind = SfxrParams {
        freq: 400.0,
        slide: 12.0,
        duty: 0.25,
        repeat: 0.05,
        attack: 0.05,
        sustain: 0.3,
        decay: 0.08,
        lpf_cutoff: 3000.0,
        ..D
    };
    layer(&mut out, sfxr(&rewind, 471), 0.0, 0.5);
    out
}

fn explosion() -> Vec<f32> {
    let mut out = Vec::new();
    let blast = SfxrParams {
        wave: Waveform::Noise,
        freq: 80.0,
        slide: -0.5,
        sustain: 0.08,
        punch: 0.8,
        decay: 0.75,
        lpf_cutoff: 2000.0,
        lpf_sweep: -2.0,
        ..D
    };
    layer(&mut out, sfxr(&blast, 520), 0.0, 1.0);
    layer(&mut out, thump(0.6, 80.0, 28.0, 0.8, 521), 0.0, 0.9);
    layer(&mut out, crackle(0.55, 220.0, 1.0, 900.0, 522), 0.02, 0.35);
    soft_clip(&mut out, 2.0);
    out
}

// ---------------------------------------------------------------------------
// Magic
// ---------------------------------------------------------------------------

fn bubble_cast() -> Vec<f32> {
    let mut out = Vec::new();
    let bloop = |wave, freq, seed| {
        let p = SfxrParams {
            wave,
            freq,
            slide: 3.4,
            vibrato_depth: 0.05,
            vibrato_rate: 9.0,
            attack: 0.02,
            sustain: 0.12,
            decay: 0.2,
            ..D
        };
        sfxr(&p, seed)
    };
    layer(&mut out, bloop(Waveform::Sine, 260.0, 220), 0.0, 1.0);
    layer(&mut out, bloop(Waveform::Triangle, 520.0, 221), 0.0, 0.3);
    let ping = [(1.0, 1.0, 0.06), (2.0, 0.3, 0.03)];
    for (k, m) in [96.0, 100.0, 103.0].into_iter().enumerate() {
        layer(&mut out, chime(note_hz(m), &ping, 0.12), 0.15 + k as f32 * 0.05, 0.15);
    }
    out
}

fn bubble_pop() -> Vec<f32> {
    let mut out = Vec::new();
    let pop = SfxrParams { wave: Waveform::Sine, freq: 520.0, slide: 28.0, sustain: 0.012, decay: 0.035, ..D };
    layer(&mut out, sfxr(&pop, 230), 0.0, 1.0);
    layer(&mut out, puff(0.012, 8000.0, 3000.0, 0.0005, 231), 0.0, 0.5);
    layer(&mut out, chime(note_hz(100.0), &[(1.0, 1.0, 0.02)], 0.05), 0.03, 0.15);
    out
}

const ICE: [(f32, f32, f32); 4] = [(1.0, 1.0, 0.45), (2.32, 0.45, 0.25), (4.25, 0.25, 0.12), (6.63, 0.12, 0.06)];

fn freeze_core() -> Vec<f32> {
    let mut out = Vec::new();
    for (k, m) in [88.0, 95.0, 91.0, 100.0].into_iter().enumerate() {
        let level = 0.8 - 0.1 * k as f32;
        layer(&mut out, chime(note_hz(m), &ICE, 0.55), k as f32 * 0.06, level);
    }
    layer(&mut out, whoosh(0.5, 9000.0, 5000.0, 1.0, 0.1, 241), 0.0, 0.25);
    layer(&mut out, crackle(0.4, 120.0, 0.8, 5000.0, 242), 0.02, 0.2);
    out
}

fn unfreeze() -> Vec<f32> {
    let mut core = freeze_core();
    core.truncate(samples_for(0.45));
    core.reverse();
    let mut out = Vec::new();
    layer(&mut out, core, 0.0, 1.0);
    let at = seconds_of(&out) - 0.02;
    let crack = SfxrParams { wave: Waveform::Noise, freq: 2500.0, sustain: 0.01, punch: 1.0, decay: 0.08, ..D };
    layer(&mut out, sfxr(&crack, 250), at, 0.8);
    layer(&mut out, thump(0.1, 300.0, 120.0, 0.6, 251), at, 0.6);
    layer(&mut out, crackle(0.2, 400.0, 1.0, 3000.0, 252), at, 0.5);
    soft_clip(&mut out, 1.5);
    out
}

fn dart() -> Vec<f32> {
    let p = SfxrParams {
        freq: 1500.0,
        slide: -7.0,
        duty: 0.3,
        duty_sweep: 1.5,
        sustain: 0.03,
        punch: 0.4,
        decay: 0.09,
        hpf_cutoff: 200.0,
        ..D
    };
    sfxr(&p, 255)
}

fn clippy_summon() -> Vec<f32> {
    let mut out = Vec::new();
    layer(&mut out, boing(0.45, 210.0, 13.0, 0.35, 0.8), 0.0, 1.0);
    layer(&mut out, puff(0.05, 5000.0, 1500.0, 0.002, 260), 0.0, 0.3);
    out
}

fn clippy_dismiss() -> Vec<f32> {
    let mut b = boing(0.25, 240.0, 16.0, 0.3, -1.5);
    b.reverse();
    fade_edges(&mut b, 0.0, 0.02);
    let mut out = Vec::new();
    layer(&mut out, b, 0.0, 1.0);
    layer(&mut out, whoosh(0.12, 3000.0, 800.0, 1.5, 0.3, 261), 0.18, 0.4);
    out
}

fn poof() -> Vec<f32> {
    let mut out = Vec::new();
    layer(&mut out, puff(0.38, 2400.0, 300.0, 0.012, 270), 0.0, 1.0);
    layer(&mut out, thump(0.07, 140.0, 80.0, 0.0, 271), 0.0, 0.4);
    layer(&mut out, crackle(0.3, 60.0, 1.0, 7000.0, 272), 0.05, 0.2);
    out
}

fn chalk() -> Vec<f32> {
    let mut out = Vec::new();
    layer(&mut out, puff(0.28, 5000.0, 900.0, 0.004, 500), 0.0, 1.0);
    layer(&mut out, whoosh(0.18, 1500.0, 4000.0, 1.0, 0.2, 501), 0.0, 0.45);
    layer(&mut out, thump(0.05, 220.0, 120.0, 0.6, 502), 0.0, 0.35);
    out
}

// ---------------------------------------------------------------------------
// Critters
// ---------------------------------------------------------------------------

fn squeak_voice(freq: f32, dur: f32, seed: u64) -> Vec<f32> {
    let p = SfxrParams {
        wave: Waveform::Triangle,
        freq,
        slide: 4.0,
        delta_slide: -60.0,
        vibrato_depth: 0.035,
        vibrato_rate: 38.0,
        attack: 0.008,
        sustain: dur * 0.45,
        decay: dur * 0.55,
        ..D
    };
    sfxr(&p, seed)
}

fn squeak() -> Vec<f32> {
    let mut out = Vec::new();
    layer(&mut out, squeak_voice(2500.0, 0.12, 280), 0.0, 1.0);
    layer(&mut out, squeak_voice(2900.0, 0.07, 281), 0.13, 0.6);
    out
}

fn rat_hit() -> Vec<f32> {
    let mut out = Vec::new();
    let yelp = SfxrParams {
        wave: Waveform::Triangle,
        freq: 3000.0,
        slide: -3.5,
        vibrato_depth: 0.05,
        vibrato_rate: 40.0,
        attack: 0.004,
        sustain: 0.05,
        punch: 0.5,
        decay: 0.1,
        ..D
    };
    layer(&mut out, sfxr(&yelp, 290), 0.0, 0.8);
    layer(&mut out, thump(0.13, 210.0, 80.0, 0.8, 291), 0.0, 1.0);
    out
}

fn panic_squeaks() -> Vec<f32> {
    let mut out = Vec::new();
    for k in 0..4u64 {
        let p = SfxrParams {
            freq: if k % 2 == 0 { 1250.0 } else { 1050.0 },
            slide: -2.5,
            duty: 0.2,
            vibrato_depth: 0.05,
            vibrato_rate: 32.0,
            attack: 0.005,
            sustain: 0.04,
            punch: 0.3,
            decay: 0.05,
            ..D
        };
        layer(&mut out, sfxr(&p, 480 + k), k as f32 * 0.11, 1.0 - k as f32 * 0.08);
    }
    out
}

fn bounce() -> Vec<f32> {
    let mut out = Vec::new();
    layer(&mut out, boing(0.3, 180.0, 18.0, 0.25, -0.5), 0.0, 1.0);
    layer(&mut out, thump(0.12, 180.0, 70.0, 0.6, 530), 0.0, 0.8);
    out
}

fn snore() -> Vec<f32> {
    let mut out = Vec::new();
    let buzz = FartParams {
        duration: 0.5,
        attack: 0.25,
        tail: 0.2,
        body_decay: 0.1,
        pitch: [70.0, 78.0, 64.0],
        droop: 0.9,
        jitter: 0.2,
        duty: 0.5,
        brightness: 0.5,
        flutter_rate: 25.0,
        flutter_depth: 0.7,
        cutoff: 700.0,
        resonance: 2.0,
        wetness: 0.3,
        noise_freq: 400.0,
        sputter: 0.0,
        ..F
    };
    layer(&mut out, fart(&buzz, 540), 0.0, 1.0);
    let whistle =
        SfxrParams { wave: Waveform::Sine, freq: 950.0, slide: -1.2, attack: 0.06, sustain: 0.08, decay: 0.16, ..D };
    layer(&mut out, sfxr(&whistle, 541), 0.55, 0.25);
    layer(&mut out, whoosh(0.28, 700.0, 1400.0, 1.0, 0.3, 542), 0.52, 0.35);
    out
}

// ---------------------------------------------------------------------------
// UI / jingles
// ---------------------------------------------------------------------------

fn clear() -> Vec<f32> {
    let mut out = Vec::new();
    let sq = Waveform::Square;
    for (k, m) in [72.0, 76.0, 79.0, 84.0].into_iter().enumerate() {
        let p = SfxrParams { duty: 0.25, ..note(sq, m, 0.05, 0.06, 0.3) };
        layer(&mut out, sfxr(&p, 300 + k as u64), k as f32 * 0.085, 0.7);
    }
    layer(&mut out, sfxr(&note(sq, 83.0, 0.05, 0.04, 0.3), 310), 0.40, 0.65);
    let tada =
        SfxrParams { duty_sweep: -0.3, vibrato_depth: 0.012, vibrato_rate: 6.5, ..note(sq, 84.0, 0.28, 0.32, 0.4) };
    layer(&mut out, sfxr(&tada, 311), 0.50, 0.7);
    let harmony = SfxrParams { duty: 0.125, ..note(sq, 79.0, 0.28, 0.32, 0.3) };
    layer(&mut out, sfxr(&harmony, 312), 0.50, 0.35);
    let tri = Waveform::Triangle;
    layer(&mut out, sfxr(&note(tri, 48.0, 0.15, 0.08, 0.0), 313), 0.0, 0.5);
    layer(&mut out, sfxr(&note(tri, 55.0, 0.1, 0.06, 0.0), 314), 0.25, 0.5);
    layer(&mut out, sfxr(&note(tri, 60.0, 0.3, 0.3, 0.0), 315), 0.50, 0.55);
    out
}

fn blip() -> Vec<f32> {
    sfxr(&note(Waveform::Square, 84.0, 0.025, 0.03, 0.2), 320)
}

fn join() -> Vec<f32> {
    let mut out = Vec::new();
    let p1 = SfxrParams { duty: 0.25, ..note(Waveform::Square, 79.0, 0.05, 0.03, 0.3) };
    let p2 = SfxrParams { duty: 0.25, ..note(Waveform::Square, 84.0, 0.06, 0.12, 0.3) };
    layer(&mut out, sfxr(&p1, 330), 0.0, 0.9);
    layer(&mut out, sfxr(&p2, 331), 0.085, 1.0);
    out
}

fn swap() -> Vec<f32> {
    let mut out = Vec::new();
    let up = SfxrParams { freq: 880.0, slide: 6.0, duty: 0.4, sustain: 0.03, decay: 0.025, ..D };
    let down = SfxrParams { freq: 660.0, slide: 5.0, duty: 0.4, sustain: 0.03, decay: 0.05, ..D };
    layer(&mut out, sfxr(&up, 340), 0.0, 0.9);
    layer(&mut out, sfxr(&down, 341), 0.06, 1.0);
    out
}

// ---------------------------------------------------------------------------
// Felyna's gas magic & Uruk's snacks
// ---------------------------------------------------------------------------

fn belch_sound(v: u8) -> Vec<f32> {
    let mut out = belch(&belch_params(v), 0xB31C_0000 + u64::from(v));
    // Gentle saturation tames the glottal spikes so belches sit as loud as the toots.
    soft_clip(&mut out, if v == 5 { 2.2 } else { 1.8 });
    out
}

fn flame() -> Vec<f32> {
    let mut out = Vec::new();
    let ignition = FartParams {
        duration: 0.14,
        attack: 0.005,
        tail: 0.05,
        pitch: [110.0, 95.0, 80.0],
        wetness: 0.4,
        noise_freq: 1200.0,
        ..F
    };
    layer(&mut out, fart(&ignition, 400), 0.0, 0.6);
    layer(&mut out, whoosh(0.5, 400.0, 1800.0, 0.8, 0.3, 401), 0.05, 1.0);
    let roar = SfxrParams {
        wave: Waveform::Noise,
        freq: 120.0,
        attack: 0.05,
        sustain: 0.2,
        decay: 0.25,
        lpf_cutoff: 900.0,
        ..D
    };
    layer(&mut out, sfxr(&roar, 402), 0.05, 0.5);
    layer(&mut out, crackle(0.5, 70.0, 0.3, 1500.0, 403), 0.07, 0.45);
    out
}

fn gas_hiss() -> Vec<f32> {
    let mut out = Vec::new();
    layer(&mut out, thump(0.03, 160.0, 100.0, 0.3, 410), 0.0, 0.35);
    let n = samples_for(0.8);
    let mut rng = Rng::new(411);
    let mut hp = Biquad::highpass(1500.0, 0.7);
    let mut lp = Biquad::lowpass(6000.0, 0.7);
    let hiss: Vec<f32> = (0..n)
        .map(|i| {
            let t = i as f32 / SR;
            let env = (t / 0.08).min(1.0) * if t < 0.5 { 1.0 } else { 1.0 - (t - 0.5) / 0.3 };
            let wobble = 1.0 - 0.25 * (0.5 + 0.5 * (TAU * 7.0 * t).sin());
            lp.process(hp.process(rng.bipolar())) * env * wobble
        })
        .collect();
    layer(&mut out, hiss, 0.01, 1.0);
    let squeal = FartParams {
        duration: 0.45,
        attack: 0.08,
        tail: 0.15,
        pitch: [240.0, 260.0, 220.0],
        duty: 0.12,
        flutter_depth: 0.2,
        cutoff: 1600.0,
        resonance: 3.0,
        wetness: 0.0,
        sputter: 0.0,
        ..F
    };
    layer(&mut out, fart(&squeal, 412), 0.05, 0.12);
    out
}

fn thruster() -> Vec<f32> {
    let mut out = Vec::new();
    let burst = FartParams {
        duration: 0.28,
        attack: 0.005,
        tail: 0.06,
        body_decay: 0.15,
        pitch: [90.0, 160.0, 240.0],
        droop: 1.1,
        duty: 0.4,
        brightness: 0.6,
        flutter_rate: 38.0,
        flutter_depth: 0.5,
        cutoff: 1500.0,
        resonance: 2.0,
        wetness: 0.3,
        noise_freq: 1200.0,
        ..F
    };
    layer(&mut out, fart(&burst, 420), 0.0, 1.0);
    layer(&mut out, whoosh(0.32, 600.0, 3000.0, 1.2, 0.5, 421), 0.0, 0.5);
    soft_clip(&mut out, 1.5);
    out
}

fn drink() -> Vec<f32> {
    let mut out = Vec::new();
    for k in 0..3u64 {
        let gulp = SfxrParams {
            wave: Waveform::Sine,
            freq: 150.0 + 12.0 * k as f32,
            slide: 9.0,
            sustain: 0.02,
            decay: 0.07,
            lpf_cutoff: 1200.0,
            ..D
        };
        let at = k as f32 * 0.21;
        layer(&mut out, sfxr(&gulp, 430 + k), at, 1.0);
        layer(&mut out, thump(0.05, 140.0, 90.0, 0.2, 440 + k), at, 0.4);
    }
    out
}

fn crash() -> Vec<f32> {
    let mut out = Vec::new();
    for (k, m) in [58.0, 57.0, 56.0].into_iter().enumerate() {
        let wah = SfxrParams {
            lpf_cutoff: 330.0,
            lpf_sweep: 7.0,
            lpf_resonance: 2.5,
            attack: 0.02,
            ..note(Waveform::Saw, m, 0.12, 0.08, 0.1)
        };
        layer(&mut out, sfxr(&wah, 450 + k as u64), k as f32 * 0.24, 0.9);
    }
    let last = SfxrParams {
        slide: -0.25,
        vibrato_depth: 0.03,
        vibrato_rate: 5.0,
        lpf_cutoff: 300.0,
        lpf_sweep: 3.0,
        lpf_resonance: 2.5,
        attack: 0.03,
        ..note(Waveform::Saw, 55.0, 0.4, 0.25, 0.1)
    };
    layer(&mut out, sfxr(&last, 453), 0.72, 1.0);
    out
}

fn chomp() -> Vec<f32> {
    let mut out = Vec::new();
    for k in 0..3u64 {
        let at = k as f32 * 0.17;
        layer(&mut out, thump(0.08, 120.0, 55.0, 0.6, 470 + k), at, 0.9);
        layer(&mut out, crackle(0.1, 300.0, 0.8, 1400.0, 473 + k), at + 0.01, 0.7);
    }
    layer(&mut out, belch(&grunt_params(), 476), 0.52, 0.8);
    soft_clip(&mut out, 1.8);
    out
}

fn power_up() -> Vec<f32> {
    let mut out = Vec::new();
    for (k, m) in [72.0, 76.0, 79.0, 84.0, 88.0].into_iter().enumerate() {
        let p = SfxrParams { duty: 0.3, ..note(Waveform::Square, m, 0.02, 0.05, 0.25) };
        layer(&mut out, sfxr(&p, 480 + k as u64), k as f32 * 0.045, 0.6 + k as f32 * 0.08);
    }
    let buzz = SfxrParams { wave: Waveform::Noise, freq: 2400.0, sustain: 0.18, decay: 0.08, hpf_cutoff: 1800.0, ..D };
    layer(&mut out, sfxr(&buzz, 486), 0.0, 0.2);
    out
}

fn snack() -> Vec<f32> {
    let mut out = Vec::new();
    for k in 0..3u64 {
        let at = k as f32 * 0.13;
        layer(&mut out, crackle(0.07, 450.0, 0.6, 2000.0, 460 + k), at, 0.8);
        layer(&mut out, puff(0.06, 3500.0, 1200.0, 0.002, 463 + k), at, 0.6);
        layer(&mut out, thump(0.045, 190.0, 110.0, 0.3, 466 + k), at, 0.5);
    }
    out
}
