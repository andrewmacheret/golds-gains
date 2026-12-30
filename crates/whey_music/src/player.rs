//! The streaming song player: a step sequencer driving a small polyphonic
//! synth per channel, plus the master effects.

use crate::Rng;
use crate::drums::{DrumBank, drum_pan};
use crate::fx::{DcBlock, Echo, Limiter, Reverb};
use crate::song::{Drum, EventKind, Inst, Song, Wave};
use std::f32::consts::{PI, TAU};
use std::sync::Arc;

const POOL: usize = 8;
const MAX_HITS: usize = 24;
/// Pitch, vibrato and filter coefficients update every this many samples.
const CONTROL: u32 = 16;
const ORGAN_HARMONICS: [f32; 9] = [1.0, 3.0, 2.0, 4.0, 6.0, 8.0, 10.0, 12.0, 16.0];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage {
    Attack,
    Decay,
    Release,
}

#[derive(Clone)]
struct Voice {
    active: bool,
    born: u64,
    pitch: f32,
    target: f32,
    glide: f32,
    notes: [f32; 6],
    note_count: usize,
    arp_phase: f32,
    vel: f32,
    gate: i64,
    env: f32,
    stage: Stage,
    fenv: f32,
    age: u32,
    phases: [f32; 4],
    incs: [f32; 4],
    mod_phase: f32,
    noise: f32,
    noise_acc: f32,
    ic: [[f32; 2]; 2],
    a1: f32,
    a2: f32,
    a3: f32,
    k: f32,
}

impl Voice {
    fn idle() -> Voice {
        Voice {
            active: false,
            born: 0,
            pitch: 60.0,
            target: 60.0,
            glide: 0.0,
            notes: [0.0; 6],
            note_count: 0,
            arp_phase: 0.0,
            vel: 0.0,
            gate: 0,
            env: 0.0,
            stage: Stage::Release,
            fenv: 0.0,
            age: 0,
            phases: [0.0; 4],
            incs: [0.0; 4],
            mod_phase: 0.0,
            noise: 0.0,
            noise_acc: 0.0,
            ic: [[0.0; 2]; 2],
            a1: 0.0,
            a2: 0.0,
            a3: 0.0,
            k: 2.0,
        }
    }
}

/// Per-instrument constants derived once.
struct Consts {
    att: f32,
    dec: f32,
    rel: f32,
    fdec: f32,
    pans: [(f32, f32); 4],
    ratios: [f32; 4],
    uni_gain: f32,
    drive_norm: f32,
    organ_norm: f32,
    arp_rate: f32,
    crush: f32,
}

impl Consts {
    fn new(inst: &Inst, sr: f32, step_len: f32) -> Consts {
        let coef = |t: f32| 1.0 - (-4.6 / (t * sr)).exp();
        let n = inst.voices as usize;
        let mut pans = [(0.0, 0.0); 4];
        let mut ratios = [1.0; 4];
        for i in 0..n {
            let spread = if n == 1 { 0.0 } else { i as f32 / (n - 1) as f32 * 2.0 - 1.0 };
            ratios[i] = (spread * inst.detune * 0.5 / 100.0 / 12.0).exp2();
            let pan = (inst.pan + spread * inst.spread).clamp(-1.0, 1.0);
            let angle = (pan + 1.0) * PI / 4.0;
            pans[i] = (angle.cos() * std::f32::consts::SQRT_2, angle.sin() * std::f32::consts::SQRT_2);
        }
        let bars: f32 = inst.bars.iter().sum::<f32>() / 8.0;
        Consts {
            att: 1.0 / (inst.a.max(0.002) * sr),
            dec: coef(inst.d.max(0.001)),
            rel: coef(inst.r.max(0.004)),
            fdec: (-1.0 / (inst.fdecay * sr)).exp(),
            pans,
            ratios,
            uni_gain: 1.0 / (n as f32).sqrt(),
            drive_norm: if inst.drive > 0.0 { 1.0 / (1.0 + inst.drive).tanh() } else { 1.0 },
            organ_norm: 1.0 / (bars * 0.75).max(1.0),
            arp_rate: inst.arp / step_len,
            crush: if inst.bits > 0.0 { 2f32.powf(inst.bits - 1.0) } else { 0.0 },
        }
    }
}

struct Hit {
    drum: Drum,
    pos: usize,
    gl: f32,
    gr: f32,
    fade: f32,
}

#[inline]
fn poly_blep(t: f32, dt: f32) -> f32 {
    if t < dt {
        let t = t / dt;
        t + t - t * t - 1.0
    } else if t > 1.0 - dt {
        let t = (t - 1.0) / dt;
        t * t + t + t + 1.0
    } else {
        0.0
    }
}

/// Streams a [`Song`] as interleaved stereo: intro once, then the loop forever.
pub struct Player {
    song: Arc<Song>,
    sr: f32,
    step_len: f64,
    pos: u64,
    loop_start: u64,
    loop_end: u64,
    next: Vec<usize>,
    next_at: Vec<u64>,
    first_loop_event: Vec<usize>,
    voices: Vec<Vec<Voice>>,
    consts: Vec<Consts>,
    banks: Vec<Option<DrumBank>>,
    hits: Vec<Vec<Hit>>,
    echo: Echo,
    reverb: Reverb,
    dc: [DcBlock; 2],
    limiter: Limiter,
    rng: Rng,
    loops: u32,
    clock: u64,
}

impl Player {
    pub fn new(song: Arc<Song>, sample_rate: u32) -> Player {
        let sr = sample_rate as f32;
        let step_len = song.step_seconds() * sample_rate as f64;
        let n = song.insts.len();
        let consts = song.insts.iter().map(|i| Consts::new(i, sr, step_len as f32)).collect();
        let banks =
            song.insts.iter().map(|i| (i.wave == Wave::Kit).then(|| DrumBank::new(i.chip >= 0.5, sr))).collect();
        let first_loop_event =
            song.tracks.iter().map(|t| t.iter().position(|e| e.step >= song.intro_steps).unwrap_or(t.len())).collect();
        let mut p = Player {
            loop_start: (song.intro_steps as f64 * step_len).round() as u64,
            loop_end: (song.total_steps() as f64 * step_len).round() as u64,
            echo: Echo::new((song.echo_steps as f64 * step_len) as usize, song.echo_feedback),
            reverb: Reverb::new(sr, song.room, song.damp),
            song,
            sr,
            step_len,
            pos: 0,
            next: vec![0; n],
            next_at: vec![0; n],
            first_loop_event,
            voices: (0..n).map(|_| vec![Voice::idle(); POOL]).collect(),
            consts,
            banks,
            hits: (0..n).map(|_| Vec::new()).collect(),
            dc: [DcBlock::default(), DcBlock::default()],
            limiter: Limiter::new(sr),
            rng: Rng::new(0x5eed_0f9a_1d00),
            loops: 0,
            clock: 0,
        };
        for t in 0..n {
            p.next_at[t] = p.event_sample(t, 0);
        }
        p
    }

    pub fn song(&self) -> &Song {
        &self.song
    }

    /// How many times the loop has wrapped back to its start.
    /// The master limiter, for level statistics.
    pub fn limiter(&self) -> &Limiter {
        &self.limiter
    }

    pub fn loops(&self) -> u32 {
        self.loops
    }

    /// Sample at which a step starts (odd steps are pushed late by the swing).
    fn step_sample(&self, step: u32) -> u64 {
        let swing = if step % 2 == 1 { self.song.swing as f64 * self.step_len } else { 0.0 };
        (step as f64 * self.step_len + swing).round() as u64
    }

    fn event_sample(&self, track: usize, idx: usize) -> u64 {
        match self.song.tracks[track].get(idx) {
            Some(e) => self.step_sample(e.step),
            None => u64::MAX,
        }
    }

    fn fire(&mut self) {
        for t in 0..self.song.tracks.len() {
            while self.next_at[t] <= self.pos {
                let song = Arc::clone(&self.song);
                let ev = &song.tracks[t][self.next[t]];
                let len = (self.step_sample(ev.step + ev.len) - self.step_sample(ev.step)) as f32;
                match &ev.kind {
                    EventKind::Drums(hits) => self.hit(t, hits),
                    EventKind::Note { notes, vel, slide } => self.note(t, notes, *vel, *slide, len),
                }
                self.next[t] += 1;
                self.next_at[t] = self.event_sample(t, self.next[t]);
            }
        }
    }

    fn hit(&mut self, t: usize, drums: &[(Drum, f32)]) {
        let inst = &self.song.insts[t];
        let hits = &mut self.hits[t];
        for &(drum, vel) in drums {
            if drum == Drum::Hat {
                for h in hits.iter_mut().filter(|h| h.drum == Drum::OpenHat) {
                    h.fade = h.fade.min(0.999);
                }
            }
            if hits.len() >= MAX_HITS {
                hits.remove(0);
            }
            let pan = (inst.pan + drum_pan(drum)).clamp(-1.0, 1.0);
            let angle = (pan + 1.0) * PI / 4.0;
            let g = inst.vol * vel * std::f32::consts::SQRT_2;
            hits.push(Hit { drum, pos: 0, gl: angle.cos() * g, gr: angle.sin() * g, fade: 1.0 });
        }
    }

    fn note(&mut self, t: usize, notes: &[i32], vel: f32, slide: bool, len: f32) {
        let inst = &self.song.insts[t];
        let gate = (len - inst.gate * self.step_len as f32).max(self.step_len as f32 * 0.25) as i64;
        let shift = inst.octave as f32 * 12.0 + inst.tune;
        let voices = &mut self.voices[t];
        let held: Vec<f32> = notes.iter().take(6).map(|&n| n as f32 + shift).collect();
        if slide && let Some(v) = voices.iter_mut().filter(|v| v.active).max_by_key(|v| v.born) {
            if v.stage == Stage::Release {
                v.stage = Stage::Decay;
            }
            v.target = held[0];
            v.glide = (v.target - v.pitch).abs() / (inst.glide.max(0.001) * self.sr);
            v.gate = gate;
            v.notes[..held.len()].copy_from_slice(&held);
            v.note_count = held.len();
            return;
        }
        for v in voices.iter_mut().filter(|v| v.active && v.stage != Stage::Release) {
            v.stage = Stage::Release;
        }
        let parts: Vec<Vec<f32>> = if inst.arp > 0.0 { vec![held] } else { held.iter().map(|&n| vec![n]).collect() };
        let chord_gain = 1.0 / (parts.len() as f32).sqrt();
        for part in parts {
            let slot = match voices.iter().position(|v| !v.active) {
                Some(i) => i,
                None => {
                    let quiet = voices.iter().enumerate().filter(|(_, v)| v.stage == Stage::Release);
                    match quiet.min_by(|a, b| a.1.env.total_cmp(&b.1.env)) {
                        Some((i, _)) => i,
                        None => voices.iter().enumerate().min_by_key(|(_, v)| v.born).map(|(i, _)| i).unwrap_or(0),
                    }
                }
            };
            let v = &mut voices[slot];
            let keep_phase = v.active;
            *v = Voice {
                active: true,
                born: self.clock,
                pitch: part[0],
                target: part[0],
                vel: vel * chord_gain,
                gate,
                stage: Stage::Attack,
                env: if keep_phase { v.env } else { 0.0 },
                fenv: 1.0,
                phases: if keep_phase { v.phases } else { [0.0, 0.25, 0.5, 0.75] },
                ic: v.ic,
                ..Voice::idle()
            };
            v.notes[..part.len()].copy_from_slice(&part);
            v.note_count = part.len();
            self.clock += 1;
        }
    }

    /// Render the next stereo frame.
    pub fn next_frame(&mut self) -> (f32, f32) {
        self.fire();
        let song = &*self.song;
        let sr = self.sr;
        let (mut l, mut r) = (0.0f32, 0.0f32);
        let (mut echo_in, mut verb_in) = (0.0f32, 0.0f32);
        for (t, inst) in song.insts.iter().enumerate() {
            let (tl, tr) = if inst.wave == Wave::Kit {
                let mut out = (0.0, 0.0);
                if let Some(bank) = &self.banks[t] {
                    for h in &mut self.hits[t] {
                        let s = bank.samples[h.drum.index()].get(h.pos).copied().unwrap_or(0.0) * h.fade;
                        out.0 += s * h.gl;
                        out.1 += s * h.gr;
                        h.pos += 1;
                        if h.fade < 1.0 {
                            h.fade *= 0.997;
                        }
                    }
                    self.hits[t].retain(|h| h.pos < bank.samples[h.drum.index()].len() && h.fade > 1e-3);
                }
                out
            } else {
                let c = &self.consts[t];
                let mut out = (0.0, 0.0);
                for v in self.voices[t].iter_mut().filter(|v| v.active) {
                    let (vl, vr) = voice_sample(v, inst, c, sr, &mut self.rng);
                    out.0 += vl;
                    out.1 += vr;
                }
                out
            };
            l += tl;
            r += tr;
            let mono = (tl + tr) * 0.5;
            echo_in += mono * inst.echo;
            verb_in += mono * inst.verb;
        }
        let (el, er) = self.echo.run(echo_in);
        let (rl, rr) = self.reverb.run(verb_in);
        let l = self.dc[0].run((l + el + rl) * song.gain);
        let r = self.dc[1].run((r + er + rr) * song.gain);
        self.pos += 1;
        if self.pos >= self.loop_end {
            self.pos = self.loop_start;
            self.loops += 1;
            for t in 0..self.next.len() {
                self.next[t] = self.first_loop_event[t];
                self.next_at[t] = self.event_sample(t, self.next[t]);
            }
        }
        self.limiter.run(l, r)
    }

    /// Fill an interleaved stereo buffer.
    pub fn render(&mut self, out: &mut [f32]) {
        for frame in out.as_chunks_mut::<2>().0 {
            let (l, r) = self.next_frame();
            frame[0] = l;
            frame[1] = r;
        }
    }
}

fn voice_sample(v: &mut Voice, inst: &Inst, c: &Consts, sr: f32, rng: &mut Rng) -> (f32, f32) {
    // Envelope.
    match v.stage {
        Stage::Attack => {
            v.env += c.att;
            if v.env >= 1.0 {
                v.env = 1.0;
                v.stage = Stage::Decay;
            }
        }
        Stage::Decay => v.env += (inst.s - v.env) * c.dec,
        Stage::Release => {
            v.env -= v.env * c.rel;
            if v.env < 1e-4 {
                v.active = false;
                return (0.0, 0.0);
            }
        }
    }
    v.gate -= 1;
    if v.gate == 0 && v.stage != Stage::Release {
        v.stage = Stage::Release;
    }
    v.fenv *= c.fdec;

    // Control-rate updates: pitch (glide, arp, vibrato, sweep) and filter.
    if v.age.is_multiple_of(CONTROL) {
        let secs = v.age as f32 / sr;
        if v.pitch != v.target {
            let step = v.glide * CONTROL as f32;
            v.pitch =
                if (v.target - v.pitch).abs() <= step { v.target } else { v.pitch + step.copysign(v.target - v.pitch) };
        }
        let mut pitch = v.pitch;
        if v.note_count > 1 && c.arp_rate > 0.0 {
            let idx = (v.arp_phase as usize) % v.note_count;
            pitch += v.notes[idx] - v.notes[0];
        }
        if inst.vib > 0.0 {
            let fade = ((secs - inst.vibdelay) / 0.15).clamp(0.0, 1.0);
            pitch += inst.vib * fade * (TAU * inst.vibrate * secs).sin();
        }
        if inst.sweep != 0.0 {
            pitch += inst.sweep * (-secs / inst.sweeptime).exp();
        }
        let hz = 440.0 * ((pitch - 69.0) / 12.0).exp2();
        for i in 0..inst.voices as usize {
            v.incs[i] = (hz * c.ratios[i] / sr).min(0.45);
        }
        if inst.cut > 0.0 {
            let fc = (inst.cut + inst.fenv * v.fenv * v.vel).clamp(30.0, sr * 0.42);
            let g = (PI * fc / sr).tan();
            v.k = 2.0 - 2.0 * inst.res;
            v.a1 = 1.0 / (1.0 + g * (g + v.k));
            v.a2 = g * v.a1;
            v.a3 = g * v.a2;
        }
    }
    v.age += 1;
    v.arp_phase += c.arp_rate;

    // Oscillators.
    let n = inst.voices as usize;
    let mut out = [0.0f32; 4];
    let idx = inst.index * if inst.idecay > 0.0 { (-(v.age as f32) / (inst.idecay * sr)).exp() } else { 1.0 };
    for (i, sample) in out[..n].iter_mut().enumerate() {
        let p = v.phases[i];
        let dt = v.incs[i];
        let s = match inst.wave {
            Wave::Pulse => {
                let d = inst.duty;
                let naive = if p < d { 1.0 } else { -1.0 };
                naive + poly_blep(p, dt) - poly_blep((p + 1.0 - d).fract(), dt)
            }
            Wave::Saw => 2.0 * p - 1.0 - poly_blep(p, dt),
            Wave::Tri => 1.0 - 4.0 * (p - 0.5).abs(),
            Wave::Sine => (TAU * p).sin(),
            Wave::Noise => {
                v.noise_acc += dt * 8.0;
                if v.noise_acc >= 1.0 {
                    v.noise_acc -= v.noise_acc.floor();
                    v.noise = rng.bipolar();
                }
                v.noise
            }
            Wave::Organ => {
                let mut acc = 0.0;
                for (h, &bar) in ORGAN_HARMONICS.iter().zip(&inst.bars) {
                    if bar > 0.0 {
                        acc += bar / 8.0 * (TAU * (p * h).fract()).sin();
                    }
                }
                acc * c.organ_norm
            }
            Wave::Fm => {
                let m = (TAU * v.mod_phase).sin();
                (TAU * p + idx * m).sin()
            }
            Wave::Kit => 0.0,
        };
        let step = if inst.wave == Wave::Organ { dt * 0.5 } else { dt };
        v.phases[i] = (p + step).fract();
        *sample = s;
    }
    if inst.wave == Wave::Fm {
        v.mod_phase = (v.mod_phase + v.incs[0] * inst.ratio).fract();
    }

    // Mix unison voices, then filter / drive / crush as one mono signal per side.
    let mut l = 0.0;
    let mut r = 0.0;
    for (&sample, &(left, right)) in out[..n].iter().zip(&c.pans) {
        l += sample * left;
        r += sample * right;
    }
    let mut amp = inst.vol * v.vel * v.env * c.uni_gain;
    if inst.trem > 0.0 {
        amp *= 1.0 - inst.trem * (0.5 + 0.5 * (TAU * inst.tremrate * v.age as f32 / sr).sin());
    }
    let shape = |x: f32, side: usize, v: &mut Voice| {
        let mut x = x;
        if inst.cut > 0.0 {
            // Topology-preserving state-variable low-pass.
            let [ic1, ic2] = &mut v.ic[side];
            let v3 = x - *ic2;
            let v1 = v.a1 * *ic1 + v.a2 * v3;
            let v2 = *ic2 + v.a2 * *ic1 + v.a3 * v3;
            *ic1 = 2.0 * v1 - *ic1;
            *ic2 = 2.0 * v2 - *ic2;
            x = v2;
        }
        if inst.drive > 0.0 {
            x = (x * (1.0 + inst.drive)).tanh() * c.drive_norm;
        }
        if c.crush > 0.0 {
            x = (x * c.crush).round() / c.crush;
        }
        x
    };
    if n == 1 {
        let s = shape(out[0], 0, v);
        (s * c.pans[0].0 * amp, s * c.pans[0].1 * amp)
    } else {
        (shape(l, 0, v) * amp, shape(r, 1, v) * amp)
    }
}
