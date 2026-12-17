//! Master effects: ping-pong echo, a small Freeverb-style reverb, DC blocker
//! and the output limiter.

/// Stereo ping-pong echo with a darkening feedback path.
pub struct Echo {
    left: Vec<f32>,
    right: Vec<f32>,
    idx: usize,
    feedback: f32,
    lp_l: f32,
    lp_r: f32,
}

impl Echo {
    pub fn new(delay_samples: usize, feedback: f32) -> Echo {
        let n = delay_samples.max(1);
        Echo { left: vec![0.0; n], right: vec![0.0; n], idx: 0, feedback, lp_l: 0.0, lp_r: 0.0 }
    }

    pub fn run(&mut self, input: f32) -> (f32, f32) {
        let ol = self.left[self.idx];
        let or = self.right[self.idx];
        self.lp_r += (or - self.lp_r) * 0.35;
        self.lp_l += (ol - self.lp_l) * 0.35;
        self.left[self.idx] = input + self.lp_r * self.feedback;
        self.right[self.idx] = self.lp_l;
        self.idx = (self.idx + 1) % self.left.len();
        (ol, or)
    }
}

struct Comb {
    buf: Vec<f32>,
    idx: usize,
    store: f32,
}

impl Comb {
    fn run(&mut self, x: f32, feedback: f32, damp: f32) -> f32 {
        let out = self.buf[self.idx];
        self.store = out * (1.0 - damp) + self.store * damp;
        self.buf[self.idx] = x + self.store * feedback;
        self.idx = (self.idx + 1) % self.buf.len();
        out
    }
}

struct Allpass {
    buf: Vec<f32>,
    idx: usize,
}

impl Allpass {
    fn run(&mut self, x: f32) -> f32 {
        let b = self.buf[self.idx];
        self.buf[self.idx] = x + b * 0.5;
        self.idx = (self.idx + 1) % self.buf.len();
        b - x
    }
}

/// Freeverb: 8 parallel combs into 4 series allpasses per side.
pub struct Reverb {
    combs: [Vec<Comb>; 2],
    allpasses: [Vec<Allpass>; 2],
    feedback: f32,
    damp: f32,
}

impl Reverb {
    pub fn new(sr: f32, room: f32, damp: f32) -> Reverb {
        const COMBS: [usize; 8] = [1116, 1188, 1277, 1356, 1422, 1491, 1557, 1617];
        const ALLPASSES: [usize; 4] = [556, 441, 341, 225];
        let scale = sr / 44_100.0;
        let side = |spread: usize| {
            let combs = COMBS
                .iter()
                .map(|&n| Comb { buf: vec![0.0; ((n + spread) as f32 * scale) as usize], idx: 0, store: 0.0 })
                .collect();
            let aps = ALLPASSES
                .iter()
                .map(|&n| Allpass { buf: vec![0.0; ((n + spread) as f32 * scale) as usize], idx: 0 })
                .collect();
            (combs, aps)
        };
        let (cl, al) = side(0);
        let (cr, ar) = side(23);
        Reverb { combs: [cl, cr], allpasses: [al, ar], feedback: 0.7 + 0.28 * room, damp: 0.2 + 0.6 * damp }
    }

    pub fn run(&mut self, input: f32) -> (f32, f32) {
        let x = input * 0.015;
        let mut out = [0.0f32; 2];
        for (side, o) in out.iter_mut().enumerate() {
            let mut acc = 0.0;
            for c in &mut self.combs[side] {
                acc += c.run(x, self.feedback, self.damp);
            }
            for a in &mut self.allpasses[side] {
                acc = a.run(acc);
            }
            *o = acc;
        }
        (out[0], out[1])
    }
}

/// One-pole DC blocker.
#[derive(Default)]
pub struct DcBlock {
    x1: f32,
    y1: f32,
}

impl DcBlock {
    pub fn run(&mut self, x: f32) -> f32 {
        let y = x - self.x1 + 0.9975 * self.y1;
        self.x1 = x;
        self.y1 = y;
        y
    }
}

/// Peak ceiling of everything the music synth outputs.
pub const CEILING: f32 = 0.98;
/// Level above which the limiter starts turning the mix down.
const THRESHOLD: f32 = 0.9;

/// A fast-attack, slow-release peak limiter followed by a soft knee that can
/// never exceed [`CEILING`].
pub struct Limiter {
    gain: f32,
    release: f32,
    /// Lowest gain applied so far (1.0 = never limited).
    pub min_gain: f32,
    /// Samples processed with more than 1 dB of gain reduction.
    pub squashed: u64,
}

impl Limiter {
    pub fn new(sr: f32) -> Limiter {
        Limiter { gain: 1.0, release: 1.0 - (-1.0 / (0.25 * sr)).exp(), min_gain: 1.0, squashed: 0 }
    }

    pub fn run(&mut self, l: f32, r: f32) -> (f32, f32) {
        let peak = l.abs().max(r.abs());
        if peak * self.gain > THRESHOLD {
            self.gain = THRESHOLD / peak;
        } else {
            self.gain += (1.0 - self.gain) * self.release;
        }
        self.min_gain = self.min_gain.min(self.gain);
        self.squashed += u64::from(self.gain < 0.89);
        (soft_knee(l * self.gain), soft_knee(r * self.gain))
    }
}

/// Identity below 0.85, then a tanh curve that approaches [`CEILING`].
pub fn soft_knee(x: f32) -> f32 {
    const KNEE: f32 = 0.85;
    let a = x.abs();
    if a <= KNEE || !a.is_finite() {
        if a.is_finite() { x } else { 0.0 }
    } else {
        let room = CEILING - KNEE;
        (KNEE + room * ((a - KNEE) / room).tanh()).copysign(x)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn soft_knee_never_exceeds_ceiling() {
        for x in [-100.0, -1.5, -0.99, -0.86, 0.0, 0.5, 0.85, 0.9, 1.0, 3.0, 1e9] {
            let y = soft_knee(x);
            assert!(y.abs() < CEILING + 1e-6, "{x} → {y}");
            assert_eq!(y.signum(), if x == 0.0 { 1.0 } else { x.signum() });
        }
        assert_eq!(soft_knee(0.5), 0.5);
        assert_eq!(soft_knee(f32::NAN), 0.0);
    }

    #[test]
    fn limiter_holds_loud_input_down() {
        let mut lim = Limiter::new(44_100.0);
        let mut peak = 0.0f32;
        for i in 0..44_100 {
            let x = 3.0 * (i as f32 * 0.05).sin();
            let (l, r) = lim.run(x, -x);
            peak = peak.max(l.abs()).max(r.abs());
        }
        assert!(peak <= CEILING);
    }
}
