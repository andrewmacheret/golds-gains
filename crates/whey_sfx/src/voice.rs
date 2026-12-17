//! Character voices: Animal-Crossing-style babble and Andead's grunts.
//!
//! [`babble`] turns a line of text into quick formant-synth syllables in a speaker's own
//! voice (pitch, vowel colour, pace, buzz). Andead never talks: [`grunt`] makes his plain
//! `(grunt)` and excited `(grunt!)`. Real recordings in `assets/voices/<speaker>/*.wav`
//! replace the synth for that speaker; see [`Recordings`].

use std::f32::consts::{PI, TAU};
use std::path::Path;

use crate::dsp::{self, Biquad};
use crate::{BelchParams, Rng, SAMPLE_RATE, belch, encode_wav, presets};

const SR: f32 = SAMPLE_RATE as f32;

/// Longest recording kept; longer clips are cut (with a fade) so a stray file can't drone on.
pub const MAX_RECORDING_SECS: f32 = 2.0;

/// Everyone who speaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Speaker {
    Uruk,
    Andead,
    Felyna,
    Otto,
    /// Otto's paperclip familiar.
    Clippy,
    Flo,
    Dod,
    Trent,
    Salmonela,
    Leena,
    Logan,
    /// Globold archers and other small henchmen.
    Globold,
    Rat,
    /// Anyone else (training dummies, future NPCs).
    Other,
}

impl Speaker {
    pub const ALL: &[Speaker] = &[
        Speaker::Uruk,
        Speaker::Andead,
        Speaker::Felyna,
        Speaker::Otto,
        Speaker::Clippy,
        Speaker::Flo,
        Speaker::Dod,
        Speaker::Trent,
        Speaker::Salmonela,
        Speaker::Leena,
        Speaker::Logan,
        Speaker::Globold,
        Speaker::Rat,
        Speaker::Other,
    ];

    /// Folder name under `assets/voices/` for recordings.
    pub fn name(self) -> &'static str {
        match self {
            Speaker::Uruk => "uruk",
            Speaker::Andead => "andead",
            Speaker::Felyna => "felyna",
            Speaker::Otto => "otto",
            Speaker::Clippy => "clippy",
            Speaker::Flo => "flo",
            Speaker::Dod => "dod",
            Speaker::Trent => "trent",
            Speaker::Salmonela => "salmonela",
            Speaker::Leena => "leena",
            Speaker::Logan => "logan",
            Speaker::Globold => "globold",
            Speaker::Rat => "rat",
            Speaker::Other => "other",
        }
    }

    /// Andead only grunts.
    pub fn grunts(self) -> bool {
        self == Speaker::Andead
    }

    /// Playback gain (0..1) relative to the other voices.
    pub fn gain(self) -> f32 {
        match self {
            Speaker::Andead | Speaker::Logan => 0.75,
            Speaker::Rat | Speaker::Clippy => 0.4,
            _ => 0.5,
        }
    }

    fn voice(self) -> Voice {
        let v = Voice::DEFAULT;
        match self {
            Speaker::Uruk => Voice { pitch: 118.0, range: 3.0, formant: 0.95, rate: 13.0, oq: 0.45, chip: 0.25, ..v },
            Speaker::Andead => Voice { pitch: 85.0, range: 2.0, formant: 0.85, rate: 10.0, oq: 0.35, ..v },
            Speaker::Felyna => {
                Voice { pitch: 238.0, range: 4.0, formant: 1.18, rate: 14.0, oq: 0.65, breath: 0.25, chip: 0.1, ..v }
            }
            Speaker::Otto => {
                Voice { pitch: 205.0, range: 5.0, formant: 1.22, rate: 16.5, oq: 0.4, chip: 0.35, nasal: 0.6, ..v }
            }
            Speaker::Clippy => Voice { pitch: 330.0, range: 1.0, formant: 1.3, rate: 15.0, chip: 0.85, ..v },
            Speaker::Flo => Voice { pitch: 185.0, range: 3.0, formant: 1.12, rate: 12.0, oq: 0.55, breath: 0.1, ..v },
            Speaker::Dod => Voice { pitch: 132.0, range: 6.0, rate: 12.0, wobble: 0.6, breath: 0.15, chip: 0.2, ..v },
            Speaker::Trent => Voice { pitch: 125.0, range: 2.0, formant: 0.98, rate: 17.5, chip: 0.3, ..v },
            Speaker::Salmonela => Voice { pitch: 262.0, range: 6.0, formant: 1.2, rate: 14.0, chip: 0.2, ..v },
            Speaker::Leena => Voice { pitch: 222.0, range: 2.0, formant: 1.15, rate: 11.0, breath: 0.22, ..v },
            Speaker::Logan => Voice { pitch: 84.0, range: 3.0, formant: 0.85, rate: 11.0, oq: 0.33, chip: 0.2, ..v },
            Speaker::Globold => Voice { pitch: 292.0, range: 7.0, formant: 1.35, rate: 18.0, chip: 0.5, ..v },
            Speaker::Rat => Voice { pitch: 560.0, range: 6.0, formant: 1.6, rate: 20.0, chip: 0.6, ..v },
            Speaker::Other => v,
        }
    }
}

/// How a speaker sounds.
#[derive(Clone, Copy, Debug)]
struct Voice {
    /// Base pitch, Hz.
    pitch: f32,
    /// Random per-syllable pitch spread, semitones.
    range: f32,
    /// Formant scale (1 = adult male, higher = smaller/cuter).
    formant: f32,
    /// Syllables per second.
    rate: f32,
    /// Glottal open quotient: lower is buzzier.
    oq: f32,
    breath: f32,
    /// Old-man vibrato depth, semitones.
    wobble: f32,
    /// Blend toward a square-wave buzz for the pixel feel.
    chip: f32,
    /// Nasal resonance level.
    nasal: f32,
}

impl Voice {
    const DEFAULT: Voice = Voice {
        pitch: 160.0,
        range: 4.0,
        formant: 1.0,
        rate: 14.0,
        oq: 0.5,
        breath: 0.05,
        wobble: 0.0,
        chip: 0.2,
        nasal: 0.0,
    };
}

/// The words of a line, without stage directions: `(grunt)` and `*fizz*` are dropped.
pub fn speakable(text: &str) -> String {
    let mut out = String::new();
    let (mut paren, mut star) = (0u32, false);
    for c in text.chars() {
        match c {
            '(' => paren += 1,
            ')' => paren = paren.saturating_sub(1),
            '*' => star = !star,
            _ if paren == 0 && !star => out.push(c),
            _ => {}
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Whether a line gets a voice at all: it has letters, and it isn't just snoring.
pub fn has_words(text: &str) -> bool {
    let words = speakable(text);
    let letters: String = words.chars().filter(|c| c.is_alphanumeric()).collect::<String>().to_lowercase();
    !letters.is_empty() && !letters.chars().all(|c| c == 'z')
}

/// Whether Andead's line is the excited `(grunt!)` kind.
pub fn is_excited(text: &str) -> bool {
    text.contains('!')
}

/// FNV-1a: a stable seed from a line's text.
pub fn text_seed(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3))
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Onset {
    None,
    /// m n l r w y: soft start from a closed vowel.
    Soft,
    /// s z c x j: a hiss.
    Hiss,
    /// f v h: a breathy puff.
    Puff,
    /// p b t d k g q: a click.
    Click,
}

#[derive(Clone, Copy, Debug)]
struct Syllable {
    onset: Onset,
    /// Formants (F1, F2) of the vowel, Hz for an adult male.
    vowel: (f32, f32),
    /// Length in syllable units.
    len: f32,
    /// Silence after, in syllable units.
    gap: f32,
    /// Pitch offset, semitones.
    lift: f32,
    loud: f32,
    /// Glide up at the end (questions).
    rise: bool,
}

fn vowel_formants(c: char) -> (f32, f32) {
    match c {
        'a' => (730.0, 1090.0),
        'e' => (530.0, 1840.0),
        'i' => (300.0, 2250.0),
        'o' => (570.0, 840.0),
        'u' => (320.0, 900.0),
        'y' => (380.0, 2000.0),
        // Digits and vowel-less words: a neutral "uh".
        _ => (600.0, 1250.0),
    }
}

fn onset_of(c: char) -> Onset {
    match c {
        'm' | 'n' | 'l' | 'r' | 'w' => Onset::Soft,
        's' | 'z' | 'c' | 'x' | 'j' => Onset::Hiss,
        'f' | 'v' | 'h' => Onset::Puff,
        'p' | 'b' | 't' | 'd' | 'k' | 'g' | 'q' => Onset::Click,
        _ => Onset::None,
    }
}

fn is_vowel(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'y')
}

/// Split a line into syllables: one per vowel group, digit, or vowel-less chunk.
fn syllables(text: &str) -> Vec<Syllable> {
    let mut out: Vec<Syllable> = Vec::new();
    for word in text.split_whitespace() {
        let letters: Vec<char> = word.chars().filter(|c| c.is_alphanumeric()).collect();
        let shout = letters.len() > 1 && letters.iter().all(|c| !c.is_alphabetic() || c.is_uppercase());
        let start = out.len();
        let lower: Vec<char> = letters.iter().flat_map(|c| c.to_lowercase()).collect();
        let mut onset = Onset::None;
        let mut run = 0usize;
        let mut i = 0;
        while i < lower.len() {
            let c = lower[i];
            if c.is_ascii_digit() {
                out.push(Syllable { onset: Onset::Click, vowel: vowel_formants('i'), ..syl() });
                onset = Onset::None;
                run = 0;
            } else if is_vowel(c) {
                let mut n = 1;
                while i + n < lower.len() && is_vowel(lower[i + n]) {
                    n += 1;
                }
                // A diphthong glides toward its last vowel; long groups ("BROOOO") hold.
                out.push(Syllable { onset, vowel: vowel_formants(c), len: 1.0 + 0.25 * (n - 1) as f32, ..syl() });
                onset = Onset::None;
                run = 0;
                i += n;
                continue;
            } else {
                let o = onset_of(c);
                if o != Onset::None {
                    onset = o;
                }
                run += 1;
                // Consonant clusters without a vowel ("hmm", "Ctrl") still get a beat.
                if run >= 3 {
                    out.push(Syllable { onset, vowel: vowel_formants('_'), len: 0.7, ..syl() });
                    onset = Onset::None;
                    run = 0;
                }
            }
            i += 1;
        }
        if run > 0 && out.len() == start {
            out.push(Syllable { onset, vowel: vowel_formants('_'), len: 0.7, ..syl() });
        }
        if out.len() == start {
            continue;
        }
        if shout {
            for s in &mut out[start..] {
                s.lift += 2.5;
                s.loud = 1.25;
            }
        }
        let tail: String = word.chars().rev().take_while(|c| !c.is_alphanumeric()).collect();
        let last = out.last_mut().expect("word has a syllable");
        last.gap = 0.35;
        if tail.contains('?') {
            last.rise = true;
            last.len += 0.4;
        }
        if tail.contains('!') {
            for s in &mut out[start..] {
                s.lift += 1.5;
                s.loud = s.loud.max(1.15);
            }
        }
        if tail.contains(['.', ',', ';', ':', '?', '!', '-']) {
            out.last_mut().expect("word has a syllable").gap = 1.2;
        }
    }
    out
}

const fn syl() -> Syllable {
    Syllable { onset: Onset::None, vowel: (600.0, 1250.0), len: 1.0, gap: 0.0, lift: 0.0, loud: 1.0, rise: false }
}

/// Rosenberg glottal flow pulse for phase in `[0, 1)`.
#[inline]
fn glottal(phase: f32, oq: f32) -> f32 {
    let rise = oq * 0.66;
    let fall = oq - rise;
    if phase < rise {
        0.5 * (1.0 - (PI * phase / rise).cos())
    } else if phase < oq {
        (std::f32::consts::FRAC_PI_2 * (phase - rise) / fall).cos()
    } else {
        0.0
    }
}

/// Babble `text` in `speaker`'s voice, at most `max_secs` long. Deterministic for a given
/// speaker, line and `seed`; empty when the line has nothing to say.
pub fn babble(speaker: Speaker, text: &str, max_secs: f32, seed: u64) -> Vec<f32> {
    let words = speakable(text);
    let syls = syllables(&words);
    if syls.is_empty() || max_secs <= 0.0 {
        return Vec::new();
    }
    let v = speaker.voice();
    let mut rng = Rng::new(seed ^ text_seed(&words) ^ (speaker as u64).wrapping_mul(0x9E37_79B9));
    let unit = 1.0 / v.rate;
    let limit = dsp::samples_for(max_secs);

    // Lay the syllables out in time, each with its own pitch.
    struct Placed {
        s: Syllable,
        start: usize,
        len: usize,
        semis: f32,
    }
    let mut placed = Vec::with_capacity(syls.len());
    let mut t = 0.0f32;
    let n = syls.len() as f32;
    for (k, s) in syls.iter().enumerate() {
        let len = s.len * unit * rng.range(0.85, 1.15);
        let start = dsp::samples_for(t);
        if start + dsp::samples_for(len) > limit {
            break;
        }
        // A gentle downward drift across the line, like a statement.
        let drift = -1.5 * k as f32 / n;
        let semis = s.lift + drift + rng.bipolar() * v.range * 0.5;
        placed.push(Placed { s: *s, start, len: dsp::samples_for(len), semis });
        t += len + s.gap * unit;
    }
    let Some(last) = placed.last() else {
        return Vec::new();
    };
    let total = (last.start + last.len + dsp::samples_for(0.03)).min(limit);

    let fs = v.formant;
    let mut f1 = Biquad::bandpass(600.0 * fs, 5.0);
    let mut f2 = Biquad::bandpass(1250.0 * fs, 6.0);
    let mut f3 = Biquad::bandpass(2600.0 * fs, 8.0);
    let mut nasal = Biquad::bandpass(1000.0 * fs, 10.0);
    let mut hiss = Biquad::highpass(4500.0, 0.9);
    let mut puff = Biquad::bandpass(1500.0, 0.7);
    let mut breath = Biquad::bandpass(1800.0 * fs, 1.2);
    let mut out = vec![0.0f32; total];
    let mut phase = 0.0f32;
    let mut g_prev = 0.0f32;
    let mut cur = (600.0f32, 1250.0f32);
    let mut idx = 0usize;
    let mut vib = 0.0f32;
    for (i, o) in out.iter_mut().enumerate() {
        while idx + 1 < placed.len() && i >= placed[idx + 1].start {
            idx += 1;
        }
        let p = &placed[idx];
        let local = i as f32 - p.start as f32;
        let u = (local / p.len as f32).clamp(0.0, 1.0);
        let inside = i >= p.start && i < p.start + p.len;

        let mut semis = p.semis;
        if p.s.rise {
            semis += 5.0 * dsp::smoothstep(u);
        }
        vib += TAU * 5.5 / SR;
        semis += v.wobble * vib.sin();
        let f = v.pitch * (semis / 12.0).exp2();
        phase += f / SR;
        if phase >= 1.0 {
            phase -= phase.floor();
        }
        let g = glottal(phase, v.oq);
        let excitation = (g - g_prev) * (SR / f) * 0.3;
        g_prev = g;
        let square = if phase < 0.5 { 0.5 } else { -0.5 };
        let source = excitation * (1.0 - v.chip) + square * v.chip;

        if i % 32 == 0 {
            // Glide into the vowel; soft onsets start from a closed "m"/"w".
            let target = p.s.vowel;
            let start = if p.s.onset == Onset::Soft { (300.0, target.1 * 0.8) } else { cur };
            let k = dsp::smoothstep((u * 4.0).min(1.0));
            let now = (start.0 + (target.0 - start.0) * k, start.1 + (target.1 - start.1) * k);
            if u >= 0.25 {
                cur = target;
            }
            f1.set_bandpass(now.0 * fs, 5.0);
            f2.set_bandpass(now.1 * fs, 6.0);
        }
        let noise = rng.bipolar();
        let voiced =
            f1.process(source) + 0.7 * f2.process(source) + 0.25 * f3.process(source) + v.nasal * nasal.process(source);
        let breathy = v.breath * 0.3 * breath.process(noise);

        // Envelope: quick attack, held, quick release: the Animalese "blip".
        let secs = local / SR;
        let rel = p.len as f32 / SR - secs;
        let env = if inside { (secs / 0.006).min(1.0) * (rel / 0.02).clamp(0.0, 1.0) } else { 0.0 };
        let mut s = (voiced + breathy) * env * p.s.loud;

        let consonant = if inside && secs < 0.04 {
            let d = 1.0 - secs / 0.04;
            match p.s.onset {
                Onset::Hiss => 0.35 * hiss.process(noise) * d,
                Onset::Puff => 0.25 * puff.process(noise) * d,
                Onset::Click if secs < 0.008 => 0.5 * noise * (1.0 - secs / 0.008),
                _ => 0.0,
            }
        } else {
            0.0
        };
        s += consonant;
        *o = s;
    }
    finish(out, 0.8)
}

/// One of Andead's grunts: `excited` for `(grunt!)`. `variant` picks one of a few takes.
pub fn grunt(excited: bool, variant: u32) -> Vec<f32> {
    let mut rng = Rng::new(0xA9D3 ^ u64::from(variant).wrapping_mul(0x2545_F491_4F6C_DD1D) ^ u64::from(excited));
    let base = presets::grunt_params();
    let k = rng.range(0.9, 1.1);
    let p = if excited {
        // "HUH!": shorter, higher, more open, punchy.
        BelchParams {
            duration: rng.range(0.16, 0.24),
            attack: 0.006,
            release: 0.05,
            pitch: [118.0 * k, 128.0 * k, 96.0 * k],
            f1: [720.0 * k, 520.0],
            f2: [1250.0, 1050.0 * k],
            breath_onset: 0.03,
            roughness: 0.55,
            volume: 0.9,
            ..base
        }
    } else {
        // "Hrmm.": lower, longer, closing to a hum.
        BelchParams {
            duration: rng.range(0.28, 0.42),
            pitch: [78.0 * k, 84.0 * k, 66.0 * k],
            f1: [560.0 * k, 320.0],
            f2: [1050.0, 850.0 * k],
            creak: 0.45,
            ..base
        }
    };
    finish(belch(&p, u64::from(variant) * 7 + 1), 0.85)
}

/// Mono samples ready to encode at [`SAMPLE_RATE`].
fn finish(mut s: Vec<f32>, target: f32) -> Vec<f32> {
    for x in &mut s {
        if !x.is_finite() {
            *x = 0.0;
        }
    }
    dsp::highpass(&mut s, 60.0);
    dsp::fade_edges(&mut s, 0.003, 0.02);
    dsp::normalize(&mut s, target);
    s
}

/// Recorded clips for one speaker, from `assets/voices/<speaker>/*.wav`: files whose names
/// start with `excited` are used for excited lines (`(grunt!)`), the rest for plain ones.
/// Either pool falls back to the other when it's empty.
#[derive(Clone, Debug, Default)]
pub struct Recordings {
    pub plain: Vec<Recording>,
    pub excited: Vec<Recording>,
}

/// A cleaned-up recording: mono 16-bit WAV bytes, trimmed and normalised.
#[derive(Clone, Debug)]
pub struct Recording {
    pub name: String,
    pub wav: Vec<u8>,
    pub secs: f32,
}

impl Recordings {
    /// Load every `*.wav` in `dir` (sorted by name). A missing folder is simply empty; files
    /// that don't decode are skipped and reported in the returned errors.
    pub fn load(dir: &Path) -> (Recordings, Vec<String>) {
        let mut rec = Recordings::default();
        let mut errors = Vec::new();
        let Ok(entries) = std::fs::read_dir(dir) else {
            return (rec, errors);
        };
        let mut files: Vec<_> = entries
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("wav")))
            .collect();
        files.sort();
        for path in files {
            let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
            let clip = std::fs::read(&path).map_err(|e| e.to_string()).and_then(|b| clean_recording(&b));
            match clip {
                Ok((wav, secs)) => {
                    let r = Recording { name: name.clone(), wav, secs };
                    if name.to_ascii_lowercase().starts_with("excited") {
                        rec.excited.push(r);
                    } else {
                        rec.plain.push(r);
                    }
                }
                Err(e) => errors.push(format!("{}: {e}", path.display())),
            }
        }
        (rec, errors)
    }

    pub fn is_empty(&self) -> bool {
        self.plain.is_empty() && self.excited.is_empty()
    }

    /// The `n`th clip (wrapping) of the right kind, falling back to the other kind.
    pub fn pick(&self, excited: bool, n: usize) -> Option<&Recording> {
        let (want, other) = if excited { (&self.excited, &self.plain) } else { (&self.plain, &self.excited) };
        let pool = if want.is_empty() { other } else { want };
        (!pool.is_empty()).then(|| &pool[n % pool.len()])
    }
}

/// Decode a WAV, mix it to mono, trim the silence at both ends, cap it at
/// [`MAX_RECORDING_SECS`], normalise, and re-encode as mono 16-bit PCM at its own rate.
pub fn clean_recording(bytes: &[u8]) -> Result<(Vec<u8>, f32), String> {
    let (mut s, rate) = crate::wav::decode_wav(bytes)?;
    let peak = dsp::peak(&s);
    if peak < 1e-4 {
        return Err("silent".into());
    }
    let threshold = peak * 0.02;
    let pad = rate as usize / 200;
    let first = s.iter().position(|x| x.abs() > threshold).unwrap_or(0).saturating_sub(pad);
    let last = s.iter().rposition(|x| x.abs() > threshold).map_or(s.len(), |i| (i + 1 + pad).min(s.len()));
    s = s[first..last].to_vec();
    s.truncate((MAX_RECORDING_SECS * rate as f32) as usize);
    let mean = s.iter().sum::<f32>() / s.len().max(1) as f32;
    s.iter_mut().for_each(|x| *x -= mean);
    let fade = |secs: f32| (secs * rate as f32) as usize;
    let (n_in, n_out) = (fade(0.003).min(s.len()), fade(0.015).min(s.len()));
    for (i, x) in s.iter_mut().take(n_in).enumerate() {
        *x *= i as f32 / n_in as f32;
    }
    for (i, x) in s.iter_mut().rev().take(n_out).enumerate() {
        *x *= i as f32 / n_out as f32;
    }
    dsp::normalize(&mut s, 0.85);
    let secs = s.len() as f32 / rate as f32;
    Ok((encode_wav(&s, rate), secs))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stage_directions_are_not_spoken() {
        assert_eq!(speakable("*fizz* ...BUUURP."), "...BUUURP.");
        assert_eq!(speakable("(grunt!)"), "");
        assert_eq!(speakable("*squeak* (it was a costume)"), "");
        assert!(!has_words("(grunt)"));
        assert!(!has_words("Zzz..."));
        assert!(!has_words("!"));
        assert!(has_words("Huh?!"));
        assert!(has_words("Ctrl+Z! CTRL+Z!"));
        assert!(is_excited("(grunt!)") && !is_excited("(grunt)"));
    }

    #[test]
    fn babble_is_deterministic_bounded_and_per_speaker() {
        let line = "Twenty grams of protein! Ask me how?";
        for &sp in Speaker::ALL {
            let a = babble(sp, line, 2.0, 1);
            assert_eq!(a, babble(sp, line, 2.0, 1), "{sp:?}");
            assert!(!a.is_empty(), "{sp:?}");
            assert!(dsp::seconds_of(&a) <= 2.0 + 1e-3, "{sp:?}");
            assert!(a.iter().all(|x| x.is_finite() && x.abs() <= 0.81), "{sp:?}");
            assert!(dsp::rms(&a) > 0.02, "{sp:?} is too quiet");
        }
        assert_ne!(babble(Speaker::Uruk, line, 2.0, 1), babble(Speaker::Felyna, line, 2.0, 1));
        assert_ne!(babble(Speaker::Uruk, line, 2.0, 1), babble(Speaker::Uruk, "Hydrate or diedrate.", 2.0, 1));
        assert!(babble(Speaker::Uruk, "(grunt)", 2.0, 1).is_empty());
        let short = babble(Speaker::Otto, &"blah ".repeat(80), 0.5, 3);
        assert!(dsp::seconds_of(&short) <= 0.5 + 1e-3);
    }

    #[test]
    fn longer_lines_babble_longer() {
        let a = babble(Speaker::Flo, "Hi.", 3.0, 0);
        let b = babble(Speaker::Flo, "Sign in here. There is no signing out.", 3.0, 0);
        assert!(b.len() > a.len() * 3, "{} vs {}", a.len(), b.len());
    }

    #[test]
    fn grunts_vary_and_stay_short() {
        for excited in [false, true] {
            for v in 0..4 {
                let g = grunt(excited, v);
                let secs = dsp::seconds_of(&g);
                assert!((0.1..0.8).contains(&secs), "{excited} {v}: {secs}");
                assert!(g.iter().all(|x| x.is_finite() && x.abs() <= 0.86));
            }
            assert_ne!(grunt(excited, 0), grunt(excited, 1));
        }
        assert!(dsp::seconds_of(&grunt(true, 0)) < dsp::seconds_of(&grunt(false, 0)));
    }

    fn temp_dir(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("whey-sfx-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// A WAV in an arbitrary format: `bits` 8/16/24/32 PCM, or 32 with `float`.
    fn wav_bytes(samples: &[f32], rate: u32, channels: u16, bits: u16, float: bool) -> Vec<u8> {
        let bytes_per = bits / 8;
        let mut data = Vec::new();
        for &s in samples {
            for _ in 0..channels {
                match (bits, float) {
                    (32, true) => data.extend_from_slice(&s.to_le_bytes()),
                    (8, _) => data.push(((s * 127.0) + 128.0) as u8),
                    (16, _) => data.extend_from_slice(&((s * 32767.0) as i16).to_le_bytes()),
                    (24, _) => data.extend_from_slice(&((s * 8_388_607.0) as i32).to_le_bytes()[..3]),
                    (32, false) => data.extend_from_slice(&((s * 2_147_483_647.0) as i32).to_le_bytes()),
                    _ => unreachable!(),
                }
            }
        }
        let mut out = Vec::new();
        out.extend_from_slice(b"RIFF");
        out.extend_from_slice(&(4 + 8 + 16 + 8 + 4 + 8 + data.len() as u32).to_le_bytes());
        out.extend_from_slice(b"WAVE");
        // An unknown chunk first, odd-sized, to exercise chunk skipping and padding.
        out.extend_from_slice(b"LIST");
        out.extend_from_slice(&3u32.to_le_bytes());
        out.extend_from_slice(&[1, 2, 3, 0]);
        out.extend_from_slice(b"fmt ");
        out.extend_from_slice(&16u32.to_le_bytes());
        out.extend_from_slice(&(if float { 3u16 } else { 1u16 }).to_le_bytes());
        out.extend_from_slice(&channels.to_le_bytes());
        out.extend_from_slice(&rate.to_le_bytes());
        out.extend_from_slice(&(rate * u32::from(channels * bytes_per)).to_le_bytes());
        out.extend_from_slice(&(channels * bytes_per).to_le_bytes());
        out.extend_from_slice(&bits.to_le_bytes());
        out.extend_from_slice(b"data");
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(&data);
        out
    }

    fn tone(secs: f32, rate: u32, amp: f32) -> Vec<f32> {
        let n = (secs * rate as f32) as usize;
        let mut v = vec![0.0; rate as usize / 10];
        v.extend((0..n).map(|i| amp * (TAU * 220.0 * i as f32 / rate as f32).sin()));
        v.extend(vec![0.0; rate as usize / 5]);
        v
    }

    #[test]
    fn recordings_override_from_a_folder() {
        let dir = temp_dir("voices");
        assert!(Recordings::load(&dir.join("missing")).0.is_empty());
        let t = tone(0.4, 22_050, 0.3);
        std::fs::write(dir.join("b_grunt.wav"), wav_bytes(&t, 22_050, 1, 16, false)).unwrap();
        std::fs::write(dir.join("a_grunt.WAV"), wav_bytes(&t, 22_050, 2, 24, false)).unwrap();
        std::fs::write(dir.join("excited1.wav"), wav_bytes(&tone(0.3, 48_000, 0.5), 48_000, 2, 32, true)).unwrap();
        std::fs::write(dir.join("eight.wav"), wav_bytes(&tone(0.4, 8_000, 0.3), 8_000, 1, 8, false)).unwrap();
        std::fs::write(dir.join("thirty_two.wav"), wav_bytes(&tone(0.4, 44_100, 0.3), 44_100, 1, 32, false)).unwrap();
        std::fs::write(dir.join("broken.wav"), b"RIFFnope").unwrap();
        std::fs::write(dir.join("notes.txt"), b"ignored").unwrap();
        let (rec, errors) = Recordings::load(&dir);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].contains("broken.wav"));
        let names: Vec<&str> = rec.plain.iter().map(|r| r.name.as_str()).collect();
        assert_eq!(names, ["a_grunt.WAV", "b_grunt.wav", "eight.wav", "thirty_two.wav"]);
        assert_eq!(rec.excited.len(), 1);
        for r in rec.plain.iter().chain(&rec.excited) {
            // Silence trimmed: the 0.1 s lead-in and 0.2 s tail are gone.
            assert!((0.25..0.45).contains(&r.secs), "{}: {}", r.name, r.secs);
            let (s, _) = crate::wav::decode_wav(&r.wav).unwrap();
            assert!((dsp::peak(&s) - 0.85).abs() < 0.01, "{} normalised", r.name);
        }
        assert_eq!(rec.pick(true, 5).unwrap().name, "excited1.wav");
        assert_eq!(rec.pick(false, 5).unwrap().name, "b_grunt.wav");
        let only_plain = Recordings { excited: Vec::new(), ..rec.clone() };
        assert_eq!(only_plain.pick(true, 0).unwrap().name, "a_grunt.WAV", "falls back to plain");
        assert!(Recordings::default().pick(false, 0).is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn long_recordings_are_capped() {
        let (wav, secs) = clean_recording(&wav_bytes(&tone(5.0, 16_000, 0.5), 16_000, 1, 16, false)).unwrap();
        assert!((secs - MAX_RECORDING_SECS).abs() < 0.01, "{secs}");
        assert!(crate::wav::decode_wav(&wav).is_ok());
        assert!(clean_recording(&wav_bytes(&[0.0; 4000], 16_000, 1, 16, false)).is_err(), "silence");
    }
}
