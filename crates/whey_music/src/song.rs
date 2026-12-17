//! The text tracker format (`assets/music/*.trk`) and its parser.
//!
//! A song is a list of instruments (each one is also a channel), reusable
//! phrases, named sections that give each channel a line of step tokens, and
//! an arrangement: `intro` plays once, then `loop` repeats forever.
//!
//! ```text
//! title  Example
//! bpm    140
//! inst   lead  pulse duty=0.25 vol=0.4 a=0.005 d=0.2 s=0.5 r=0.1
//! inst   drums kit
//! phrase hook  C5 - E5 G5 | A5~2 G5 E5
//! section a
//! lead   @hook @hook^-2
//! drums  k . h . s . h .
//! loop   a*2
//! ```
//!
//! Tokens (one step each unless `~N` stretches them): `.` rest, `-` hold,
//! `C4`/`F#3`/`Bb2` notes, `C4:maj`/`A3:m7` chords, `C4+E4+G4` explicit
//! chords, `/C5` slide into a note, suffix `!` accent / `_` ghost, `@name^N*R`
//! phrase (transpose N, repeat R), `|` bar line (ignored), `#` comment.
//! Kit channels use drum letters instead of notes (see [`Drum`]); several
//! letters in one token hit together and uppercase means accent.

use std::collections::HashMap;
use std::fmt;

/// A parse or validation error, with its 1-based line number (0 = whole file).
#[derive(Clone, Debug, PartialEq)]
pub struct ParseError {
    pub line: usize,
    pub msg: String,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.line == 0 { write!(f, "{}", self.msg) } else { write!(f, "line {}: {}", self.line, self.msg) }
    }
}

impl std::error::Error for ParseError {}

fn err<T>(line: usize, msg: impl Into<String>) -> Result<T, ParseError> {
    Err(ParseError { line, msg: msg.into() })
}

/// Oscillator family of an instrument.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wave {
    Pulse,
    Saw,
    Tri,
    Sine,
    Noise,
    /// Additive drawbar organ.
    Organ,
    /// Two-operator FM (bells, e-piano, slap bass).
    Fm,
    /// Drum machine (drum letters instead of notes).
    Kit,
}

/// One drum sound of a kit channel.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Drum {
    Kick,
    Snare,
    Hat,
    OpenHat,
    Crash,
    Ride,
    Clap,
    LowTom,
    MidTom,
    HighTom,
    Cowbell,
    Woodblock,
    Shaker,
    /// NES-style noise-channel burst.
    Chip,
}

impl Drum {
    pub const ALL: [Drum; 14] = [
        Drum::Kick,
        Drum::Snare,
        Drum::Hat,
        Drum::OpenHat,
        Drum::Crash,
        Drum::Ride,
        Drum::Clap,
        Drum::LowTom,
        Drum::MidTom,
        Drum::HighTom,
        Drum::Cowbell,
        Drum::Woodblock,
        Drum::Shaker,
        Drum::Chip,
    ];

    pub fn from_letter(c: char) -> Option<Drum> {
        Some(match c.to_ascii_lowercase() {
            'k' => Drum::Kick,
            's' => Drum::Snare,
            'h' => Drum::Hat,
            'o' => Drum::OpenHat,
            'c' => Drum::Crash,
            'r' => Drum::Ride,
            'p' => Drum::Clap,
            'l' => Drum::LowTom,
            'm' => Drum::MidTom,
            't' => Drum::HighTom,
            'b' => Drum::Cowbell,
            'w' => Drum::Woodblock,
            'z' => Drum::Shaker,
            'x' => Drum::Chip,
            _ => return None,
        })
    }

    pub fn index(self) -> usize {
        Drum::ALL.iter().position(|&d| d == self).unwrap_or(0)
    }
}

/// An instrument definition (`inst name type key=value ...`). Every
/// instrument is also exactly one channel of the song.
#[derive(Clone, Debug, PartialEq)]
pub struct Inst {
    pub name: String,
    pub wave: Wave,
    /// Channel level (0..1).
    pub vol: f32,
    /// Stereo position (-1 left .. 1 right).
    pub pan: f32,
    /// Envelope: attack, decay and release in seconds, sustain level.
    pub a: f32,
    pub d: f32,
    pub s: f32,
    pub r: f32,
    /// Pulse width (pulse wave only).
    pub duty: f32,
    /// Octave shift applied to every note.
    pub octave: i32,
    /// Fine tuning in semitones.
    pub tune: f32,
    /// Vibrato depth (semitones), rate (Hz) and onset delay (s).
    pub vib: f32,
    pub vibrate: f32,
    pub vibdelay: f32,
    /// Portamento time (s) for `/` slides.
    pub glide: f32,
    /// Low-pass cutoff (Hz; 0 = off), resonance (0..1), envelope amount (Hz) and decay (s).
    pub cut: f32,
    pub res: f32,
    pub fenv: f32,
    pub fdecay: f32,
    /// Saturation amount (0 = clean).
    pub drive: f32,
    /// Unison voices, detune (cents) and stereo spread (0..1).
    pub voices: u32,
    pub detune: f32,
    pub spread: f32,
    /// Arpeggio speed for chords in notes per step (0 = play chords together).
    pub arp: f32,
    /// Echo and reverb send levels.
    pub echo: f32,
    pub verb: f32,
    /// How much of the last step is left silent before the next note (0..1).
    pub gate: f32,
    /// Pitch drop at note start in semitones, and its decay time (s).
    pub sweep: f32,
    pub sweeptime: f32,
    /// Organ drawbars (0..8) for the 16', 5⅓', 8', 4', 2⅔', 2', 1⅗', 1⅓' and 1' pipes.
    pub bars: [f32; 9],
    /// FM modulator ratio, index and index decay (s; 0 = static).
    pub ratio: f32,
    pub index: f32,
    pub idecay: f32,
    /// Tremolo depth (0..1) and rate (Hz).
    pub trem: f32,
    pub tremrate: f32,
    /// Bit-crush the oscillator to this many bits (0 = off).
    pub bits: f32,
    /// Kit only: 0 = punchy drum machine, 1 = NES-style chip drums.
    pub chip: f32,
}

impl Inst {
    fn new(name: &str, wave: Wave) -> Inst {
        Inst {
            name: name.to_string(),
            wave,
            vol: 0.5,
            pan: 0.0,
            a: 0.004,
            d: 0.15,
            s: 0.7,
            r: 0.08,
            duty: 0.5,
            octave: 0,
            tune: 0.0,
            vib: 0.0,
            vibrate: 5.5,
            vibdelay: 0.15,
            glide: 0.06,
            cut: 0.0,
            res: 0.0,
            fenv: 0.0,
            fdecay: 0.2,
            drive: 0.0,
            voices: 1,
            detune: 10.0,
            spread: 0.5,
            arp: 0.0,
            echo: 0.0,
            verb: 0.0,
            gate: 0.15,
            sweep: 0.0,
            sweeptime: 0.03,
            bars: [0.0, 0.0, 8.0, 6.0, 0.0, 4.0, 0.0, 0.0, 0.0],
            ratio: 1.0,
            index: 1.0,
            idecay: 0.0,
            trem: 0.0,
            tremrate: 6.0,
            bits: 0.0,
            chip: 0.0,
        }
    }

    fn set(&mut self, key: &str, val: &str, line: usize) -> Result<(), ParseError> {
        if key == "bars" {
            let parts: Vec<&str> = val.split(',').collect();
            if parts.len() > 9 {
                return err(line, "bars takes at most 9 values");
            }
            self.bars = [0.0; 9];
            for (i, p) in parts.iter().enumerate() {
                self.bars[i] = num(p, line)?.clamp(0.0, 8.0);
            }
            return Ok(());
        }
        let v = num(val, line)?;
        match key {
            "vol" => self.vol = v.clamp(0.0, 2.0),
            "pan" => self.pan = v.clamp(-1.0, 1.0),
            "a" => self.a = v.max(0.0),
            "d" => self.d = v.max(0.0),
            "s" => self.s = v.clamp(0.0, 1.0),
            "r" => self.r = v.max(0.0),
            "duty" => self.duty = v.clamp(0.02, 0.98),
            "octave" => self.octave = v.round() as i32,
            "tune" => self.tune = v,
            "vib" => self.vib = v.max(0.0),
            "vibrate" => self.vibrate = v.max(0.0),
            "vibdelay" => self.vibdelay = v.max(0.0),
            "glide" => self.glide = v.max(0.0),
            "cut" => self.cut = v.max(0.0),
            "res" => self.res = v.clamp(0.0, 0.95),
            "fenv" => self.fenv = v,
            "fdecay" => self.fdecay = v.max(0.001),
            "drive" => self.drive = v.max(0.0),
            "voices" => self.voices = (v.round() as u32).clamp(1, 4),
            "detune" => self.detune = v.max(0.0),
            "spread" => self.spread = v.clamp(0.0, 1.0),
            "arp" => self.arp = v.max(0.0),
            "echo" => self.echo = v.clamp(0.0, 1.0),
            "verb" => self.verb = v.clamp(0.0, 1.0),
            "gate" => self.gate = v.clamp(0.0, 0.95),
            "sweep" => self.sweep = v,
            "sweeptime" => self.sweeptime = v.max(0.001),
            "ratio" => self.ratio = v.max(0.0),
            "index" => self.index = v.max(0.0),
            "idecay" => self.idecay = v.max(0.0),
            "trem" => self.trem = v.clamp(0.0, 1.0),
            "tremrate" => self.tremrate = v.max(0.0),
            "bits" => self.bits = v.clamp(0.0, 16.0),
            "chip" => self.chip = v.clamp(0.0, 1.0),
            _ => return err(line, format!("unknown instrument parameter `{key}`")),
        }
        Ok(())
    }
}

/// What happens on one step of a channel.
#[derive(Clone, Debug, PartialEq)]
pub enum EventKind {
    /// Start a note (or chord, or arpeggio) as MIDI numbers.
    Note { notes: Vec<i32>, vel: f32, slide: bool },
    /// Hit one or more drums, each with its velocity.
    Drums(Vec<(Drum, f32)>),
}

/// A timed event on a channel: it starts on `step` and lasts `len` steps.
#[derive(Clone, Debug, PartialEq)]
pub struct Event {
    pub step: u32,
    pub len: u32,
    pub kind: EventKind,
}

/// A fully parsed and arranged song.
#[derive(Clone, Debug, PartialEq)]
pub struct Song {
    pub title: String,
    pub bpm: f32,
    /// Steps per beat (4 = sixteenth notes).
    pub steps_per_beat: u32,
    /// Fraction of a step every odd step is pushed late (0 = straight).
    pub swing: f32,
    /// Master gain.
    pub gain: f32,
    /// Ping-pong echo time in steps and its feedback.
    pub echo_steps: f32,
    pub echo_feedback: f32,
    /// Reverb room size and damping (0..1).
    pub room: f32,
    pub damp: f32,
    pub insts: Vec<Inst>,
    /// One event list per instrument, sorted by step.
    pub tracks: Vec<Vec<Event>>,
    pub intro_steps: u32,
    pub loop_steps: u32,
}

impl Song {
    /// Seconds per step.
    pub fn step_seconds(&self) -> f64 {
        60.0 / self.bpm as f64 / self.steps_per_beat as f64
    }

    pub fn intro_seconds(&self) -> f64 {
        self.intro_steps as f64 * self.step_seconds()
    }

    pub fn loop_seconds(&self) -> f64 {
        self.loop_steps as f64 * self.step_seconds()
    }

    pub fn total_steps(&self) -> u32 {
        self.intro_steps + self.loop_steps
    }
}

/// One step cell before events are built.
#[derive(Clone, Debug, PartialEq)]
enum Cell {
    Rest,
    Hold,
    Hit(EventKind),
}

fn num(s: &str, line: usize) -> Result<f32, ParseError> {
    match s.parse::<f32>() {
        Ok(v) if v.is_finite() => Ok(v),
        _ => err(line, format!("`{s}` is not a number")),
    }
}

fn int(s: &str, line: usize) -> Result<i32, ParseError> {
    s.parse::<i32>().or_else(|_| err(line, format!("`{s}` is not a whole number")))
}

const KEYWORDS: [&str; 15] =
    ["title", "bpm", "steps", "swing", "gain", "echo", "reverb", "inst", "phrase", "section", "intro", "loop", "end", "author", "note"];

/// Chord intervals by quality name.
fn chord(quality: &str) -> Option<&'static [i32]> {
    Some(match quality {
        "maj" | "M" => &[0, 4, 7],
        "m" | "min" => &[0, 3, 7],
        "7" => &[0, 4, 7, 10],
        "maj7" | "M7" => &[0, 4, 7, 11],
        "m7" => &[0, 3, 7, 10],
        "dim" => &[0, 3, 6],
        "aug" => &[0, 4, 8],
        "sus2" => &[0, 2, 7],
        "sus4" => &[0, 5, 7],
        "5" => &[0, 7, 12],
        "6" => &[0, 4, 7, 9],
        "m6" => &[0, 3, 7, 9],
        "9" => &[0, 4, 7, 10, 14],
        "add9" => &[0, 4, 7, 14],
        "madd9" => &[0, 3, 7, 14],
        "oct" => &[0, 12],
        _ => return None,
    })
}

/// Parse a single note name like `C4`, `F#3`, `Bb2` into a MIDI number (C4 = 60).
pub fn note_number(s: &str) -> Option<i32> {
    let mut chars = s.chars();
    let pc = match chars.next()?.to_ascii_uppercase() {
        'C' => 0,
        'D' => 2,
        'E' => 4,
        'F' => 5,
        'G' => 7,
        'A' => 9,
        'B' => 11,
        _ => return None,
    };
    let rest = chars.as_str();
    let (acc, oct) = if let Some(r) = rest.strip_prefix('#') {
        (1, r)
    } else if let Some(r) = rest.strip_prefix('b') {
        (-1, r)
    } else {
        (0, rest)
    };
    if oct.is_empty() || !oct.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let oct: i32 = oct.parse().ok()?;
    if oct > 9 {
        return None;
    }
    Some(12 * (oct + 1) + pc + acc)
}

const VEL_NORMAL: f32 = 0.8;
const VEL_ACCENT: f32 = 1.0;
const VEL_GHOST: f32 = 0.45;

/// Split `core~4!` into (`core`, length, velocity marks).
fn split_suffixes(tok: &str, line: usize) -> Result<(&str, u32, Option<f32>), ParseError> {
    let mut core = tok;
    let mut len = 1;
    let mut vel = None;
    loop {
        if let Some(c) = core.strip_suffix('!') {
            vel = Some(VEL_ACCENT);
            core = c;
        } else if let Some(c) = core.strip_suffix('_') {
            vel = Some(VEL_GHOST);
            core = c;
        } else if let Some(i) = core.rfind('~') {
            let n = int(&core[i + 1..], line)?;
            if !(1..=256).contains(&n) {
                return err(line, format!("length `~{n}` must be 1..=256"));
            }
            len = n as u32;
            core = &core[..i];
        } else {
            return Ok((core, len, vel));
        }
    }
}

fn parse_drums(core: &str, vel: Option<f32>, line: usize) -> Result<EventKind, ParseError> {
    let mut hits = Vec::new();
    for c in core.chars() {
        let Some(d) = Drum::from_letter(c) else {
            return err(line, format!("`{c}` is not a drum letter (k s h o c r p l m t b w z x)"));
        };
        let v = vel.unwrap_or(if c.is_ascii_uppercase() { VEL_ACCENT } else { VEL_NORMAL });
        hits.push((d, v));
    }
    Ok(EventKind::Drums(hits))
}

fn parse_notes(core: &str, vel: Option<f32>, line: usize) -> Result<EventKind, ParseError> {
    let (slide, core) = match core.strip_prefix('/') {
        Some(c) => (true, c),
        None => (false, core),
    };
    let mut notes = Vec::new();
    for part in core.split('+') {
        let (name, qual) = match part.split_once(':') {
            Some((n, q)) => (n, Some(q)),
            None => (part, None),
        };
        let Some(root) = note_number(name) else {
            return err(line, format!("`{part}` is not a note (like C4, F#3, Bb2)"));
        };
        match qual {
            None => notes.push(root),
            Some(q) => {
                let Some(iv) = chord(q) else {
                    return err(line, format!("unknown chord quality `{q}`"));
                };
                notes.extend(iv.iter().map(|i| root + i));
            }
        }
    }
    Ok(EventKind::Note { notes, vel: vel.unwrap_or(VEL_NORMAL), slide })
}

/// Expand phrase references and parse tokens into cells.
fn cells(
    tokens: &[String],
    kit: bool,
    phrases: &HashMap<String, (usize, Vec<String>)>,
    line: usize,
    depth: u32,
) -> Result<Vec<Cell>, ParseError> {
    if depth > 8 {
        return err(line, "phrases nest too deeply (a phrase may be using itself)");
    }
    let mut out = Vec::new();
    for tok in tokens {
        let tok = tok.as_str();
        if tok == "|" {
            continue;
        }
        if let Some(r) = tok.strip_prefix('@') {
            let mut name = r;
            let mut transpose = 0;
            let mut repeat = 1;
            while let Some(i) = name.rfind(['^', '*']) {
                let n = int(&name[i + 1..], line)?;
                if name[i..].starts_with('^') {
                    transpose += n;
                } else {
                    if !(1..=64).contains(&n) {
                        return err(line, format!("repeat `*{n}` must be 1..=64"));
                    }
                    repeat *= n as usize;
                }
                name = &name[..i];
            }
            let Some((pline, body)) = phrases.get(name) else {
                return err(line, format!("unknown phrase `@{name}`"));
            };
            let inner = cells(body, kit, phrases, *pline, depth + 1).map_err(|e| ParseError {
                line,
                msg: format!("in phrase `{name}` (line {}): {}", e.line, e.msg),
            })?;
            let inner = transpose_cells(inner, transpose);
            for _ in 0..repeat {
                out.extend(inner.iter().cloned());
            }
            continue;
        }
        let (core, len, vel) = split_suffixes(tok, line)?;
        let (first, fill) = match core {
            "." => (Cell::Rest, Cell::Rest),
            "-" => (Cell::Hold, Cell::Hold),
            _ if kit => (Cell::Hit(parse_drums(core, vel, line)?), Cell::Rest),
            _ => (Cell::Hit(parse_notes(core, vel, line)?), Cell::Hold),
        };
        out.push(first);
        for _ in 1..len {
            out.push(fill.clone());
        }
    }
    Ok(out)
}

fn transpose_cells(mut cells: Vec<Cell>, by: i32) -> Vec<Cell> {
    if by != 0 {
        for c in &mut cells {
            if let Cell::Hit(EventKind::Note { notes, .. }) = c {
                for n in notes {
                    *n += by;
                }
            }
        }
    }
    cells
}

struct RawSection {
    line: usize,
    /// Channel name → (first line, tokens).
    channels: Vec<(String, usize, Vec<String>)>,
}

/// Arrangement entry: section name, transpose, repeat.
type Part = (String, i32, u32);

fn parse_parts(words: &[&str], line: usize) -> Result<Vec<Part>, ParseError> {
    let mut parts = Vec::new();
    for w in words {
        let mut name = *w;
        let mut transpose = 0;
        let mut repeat = 1u32;
        while let Some(i) = name.rfind(['^', '*']) {
            let n = int(&name[i + 1..], line)?;
            if name[i..].starts_with('^') {
                transpose += n;
            } else {
                if !(1..=64).contains(&n) {
                    return err(line, format!("repeat `*{n}` must be 1..=64"));
                }
                repeat *= n as u32;
            }
            name = &name[..i];
        }
        parts.push((name.to_string(), transpose, repeat));
    }
    Ok(parts)
}

/// Parse a `.trk` song.
pub fn parse(src: &str) -> Result<Song, ParseError> {
    let mut title = String::new();
    let mut bpm = 120.0;
    let mut steps_per_beat = 4;
    let mut swing = 0.0;
    let mut gain = 1.0;
    let mut echo_steps = 3.0;
    let mut echo_feedback = 0.35;
    let mut room = 0.6;
    let mut damp = 0.4;
    let mut insts: Vec<Inst> = Vec::new();
    let mut phrases: HashMap<String, (usize, Vec<String>)> = HashMap::new();
    let mut sections: Vec<(String, RawSection)> = Vec::new();
    let mut intro: Vec<Part> = Vec::new();
    let mut looped: Vec<Part> = Vec::new();
    let mut loop_line = 0;
    let mut current: Option<usize> = None;

    for (i, raw) in src.lines().enumerate() {
        let line = i + 1;
        let mut words: Vec<&str> = Vec::new();
        for w in raw.split_whitespace() {
            if w.starts_with('#') {
                break;
            }
            words.push(w);
        }
        let Some((&head, rest)) = words.split_first() else { continue };
        let arg = |n: usize| -> Result<&str, ParseError> {
            rest.get(n).copied().ok_or(ParseError { line, msg: format!("`{head}` needs more values") })
        };
        match head {
            "title" => title = rest.join(" "),
            "author" | "note" => {}
            "bpm" => {
                bpm = num(arg(0)?, line)?;
                if !(30.0..=300.0).contains(&bpm) {
                    return err(line, "bpm must be 30..=300");
                }
            }
            "steps" => {
                steps_per_beat = int(arg(0)?, line)?.clamp(1, 16) as u32;
            }
            "swing" => swing = num(arg(0)?, line)?.clamp(0.0, 0.5),
            "gain" => gain = num(arg(0)?, line)?.clamp(0.0, 4.0),
            "echo" => {
                echo_steps = num(arg(0)?, line)?.clamp(0.25, 16.0);
                if let Some(fb) = rest.get(1) {
                    echo_feedback = num(fb, line)?.clamp(0.0, 0.9);
                }
            }
            "reverb" => {
                room = num(arg(0)?, line)?.clamp(0.0, 1.0);
                if let Some(d) = rest.get(1) {
                    damp = num(d, line)?.clamp(0.0, 1.0);
                }
            }
            "inst" => {
                let name = arg(0)?;
                if KEYWORDS.contains(&name) {
                    return err(line, format!("`{name}` is a keyword, not an instrument name"));
                }
                if insts.iter().any(|i| i.name == name) {
                    return err(line, format!("instrument `{name}` defined twice"));
                }
                let wave = match arg(1)? {
                    "pulse" => Wave::Pulse,
                    "square" => Wave::Pulse,
                    "saw" => Wave::Saw,
                    "tri" => Wave::Tri,
                    "sine" => Wave::Sine,
                    "noise" => Wave::Noise,
                    "organ" => Wave::Organ,
                    "fm" => Wave::Fm,
                    "kit" => Wave::Kit,
                    w => return err(line, format!("unknown instrument type `{w}`")),
                };
                let mut inst = Inst::new(name, wave);
                if wave == Wave::Kit {
                    inst.vol = 0.7;
                }
                for kv in &rest[2..] {
                    let Some((k, v)) = kv.split_once('=') else {
                        return err(line, format!("expected key=value, got `{kv}`"));
                    };
                    inst.set(k, v, line)?;
                }
                insts.push(inst);
                current = None;
            }
            "phrase" => {
                let name = arg(0)?;
                let body = rest[1..].iter().map(|s| s.to_string());
                phrases.entry(name.to_string()).or_insert((line, Vec::new())).1.extend(body);
                current = None;
            }
            "section" => {
                let name = arg(0)?;
                if sections.iter().any(|(n, _)| n == name) {
                    return err(line, format!("section `{name}` defined twice"));
                }
                sections.push((name.to_string(), RawSection { line, channels: Vec::new() }));
                current = Some(sections.len() - 1);
            }
            "intro" => intro.extend(parse_parts(rest, line)?),
            "loop" => {
                loop_line = line;
                looped.extend(parse_parts(rest, line)?);
            }
            "end" => break,
            ch => {
                let Some(si) = current else {
                    return err(line, format!("unknown keyword `{ch}` (channel lines go inside a section)"));
                };
                if !insts.iter().any(|i| i.name == ch) {
                    return err(line, format!("unknown channel `{ch}` (define it with `inst`)"));
                }
                let sec = &mut sections[si].1;
                let toks = rest.iter().map(|s| s.to_string());
                match sec.channels.iter_mut().find(|(n, ..)| n == ch) {
                    Some(c) => c.2.extend(toks),
                    None => sec.channels.push((ch.to_string(), line, toks.collect())),
                }
            }
        }
    }

    if insts.is_empty() {
        return err(0, "song has no instruments");
    }
    if looped.is_empty() {
        return err(0, "song has no `loop` arrangement");
    }

    // Resolve each section into per-channel cells of equal length.
    let mut resolved: HashMap<&str, Vec<Vec<Cell>>> = HashMap::new();
    for (name, sec) in &sections {
        let mut per: Vec<Vec<Cell>> = vec![Vec::new(); insts.len()];
        let mut len = 0;
        for (ch, cline, toks) in &sec.channels {
            let idx = insts.iter().position(|i| &i.name == ch).unwrap_or(0);
            let c = cells(toks, insts[idx].wave == Wave::Kit, &phrases, *cline, 0)?;
            len = len.max(c.len());
            per[idx] = c;
        }
        if len == 0 {
            return err(sec.line, format!("section `{name}` is empty"));
        }
        for (idx, c) in per.iter_mut().enumerate() {
            if c.is_empty() {
                *c = vec![Cell::Rest; len];
            } else if len % c.len() != 0 {
                return err(
                    sec.line,
                    format!(
                        "section `{name}`: channel `{}` has {} steps, which doesn't divide the section's {len}",
                        insts[idx].name,
                        c.len()
                    ),
                );
            } else {
                let unit = c.clone();
                while c.len() < len {
                    c.extend(unit.iter().cloned());
                }
            }
        }
        resolved.insert(name.as_str(), per);
    }

    let mut timeline: Vec<Vec<Cell>> = vec![Vec::new(); insts.len()];
    let mut append = |parts: &[Part], line: usize| -> Result<u32, ParseError> {
        let mut steps = 0u32;
        for (name, transpose, repeat) in parts {
            let Some(per) = resolved.get(name.as_str()) else {
                return err(line, format!("unknown section `{name}`"));
            };
            for _ in 0..*repeat {
                for (idx, c) in per.iter().enumerate() {
                    let t = if insts[idx].wave == Wave::Kit { 0 } else { *transpose };
                    timeline[idx].extend(transpose_cells(c.clone(), t));
                }
                steps += per[0].len() as u32;
            }
        }
        Ok(steps)
    };
    let intro_steps = append(&intro, loop_line)?;
    let loop_steps = append(&looped, loop_line)?;

    let tracks = timeline
        .iter()
        .map(|cells| {
            let mut events: Vec<Event> = Vec::new();
            for (step, cell) in cells.iter().enumerate() {
                match cell {
                    Cell::Hit(kind) => events.push(Event { step: step as u32, len: 1, kind: kind.clone() }),
                    Cell::Hold => {
                        if let Some(e) = events.last_mut()
                            && matches!(e.kind, EventKind::Note { .. })
                            && e.step + e.len == step as u32
                        {
                            e.len += 1;
                        }
                    }
                    Cell::Rest => {}
                }
            }
            events
        })
        .collect();

    Ok(Song {
        title,
        bpm,
        steps_per_beat,
        swing,
        gain,
        echo_steps,
        echo_feedback,
        room,
        damp,
        insts,
        tracks,
        intro_steps,
        loop_steps,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const MINI: &str = "
title Mini
bpm 120
inst lead pulse duty=0.25 vol=0.4
inst bass tri octave=-1
inst drums kit
phrase hook C4 - E4 G4   # comment
section a
lead  @hook . /A4~2 C5:maj
bass  C3 -
drums kH . s_ .
section b
lead  @hook^2*2
loop  a b^-1*2
";

    fn notes(e: &Event) -> Vec<i32> {
        match &e.kind {
            EventKind::Note { notes, .. } => notes.clone(),
            _ => panic!("not a note"),
        }
    }

    #[test]
    fn parses_header_insts_and_arrangement() {
        let s = parse(MINI).unwrap();
        assert_eq!(s.title, "Mini");
        assert_eq!(s.bpm, 120.0);
        assert_eq!(s.insts.len(), 3);
        assert_eq!(s.insts[0].duty, 0.25);
        assert_eq!(s.insts[1].octave, -1);
        assert_eq!(s.insts[2].wave, Wave::Kit);
        assert_eq!(s.intro_steps, 0);
        // a = 8 steps, then b (8 steps) twice.
        assert_eq!(s.loop_steps, 8 + 16);
    }

    #[test]
    fn holds_slides_chords_and_lengths() {
        let s = parse(MINI).unwrap();
        let lead = &s.tracks[0];
        assert_eq!((lead[0].step, lead[0].len, notes(&lead[0])), (0, 2, vec![60]));
        assert_eq!((lead[1].step, lead[1].len), (2, 1));
        let slide = &lead[3];
        assert_eq!((slide.step, slide.len), (5, 2));
        assert!(matches!(slide.kind, EventKind::Note { slide: true, .. }));
        assert_eq!(notes(&lead[4]), vec![72, 76, 79]);
        // Section b is transposed by +2 in the phrase and -1 in the arrangement.
        assert_eq!(notes(&lead[5]), vec![61]);
    }

    #[test]
    fn short_channels_repeat_and_drums_accent() {
        let s = parse(MINI).unwrap();
        let bass = &s.tracks[1];
        assert_eq!(bass.iter().filter(|e| e.step < 8).count(), 4);
        assert_eq!(bass[1].step, 2);
        let drums = &s.tracks[2];
        assert_eq!(drums[0].kind, EventKind::Drums(vec![(Drum::Kick, VEL_NORMAL), (Drum::Hat, VEL_ACCENT)]));
        assert_eq!(drums[1].kind, EventKind::Drums(vec![(Drum::Snare, VEL_GHOST)]));
        // Bass and drums are silent in section b.
        assert!(drums.iter().all(|e| e.step < 8));
    }

    #[test]
    fn note_names() {
        assert_eq!(note_number("C4"), Some(60));
        assert_eq!(note_number("A4"), Some(69));
        assert_eq!(note_number("F#3"), Some(54));
        assert_eq!(note_number("Bb2"), Some(46));
        assert_eq!(note_number("H2"), None);
        assert_eq!(note_number("C"), None);
    }

    #[test]
    fn errors_have_line_numbers() {
        let bad = |src: &str| parse(src).unwrap_err();
        assert_eq!(bad("inst a pulse\nsection s\na C4 Q9\nloop s").line, 3);
        assert_eq!(bad("inst a pulse wobble=3\n").line, 1);
        assert!(bad("inst a pulse\ninst b tri\nsection s\na C4 C4 C4\nb C4 C4\nloop s").msg.contains("doesn't divide"));
        assert!(bad("inst a pulse\nsection s\na @nope\nloop s").msg.contains("unknown phrase"));
        assert!(bad("inst a pulse\nsection s\na C4\nloop zz").msg.contains("unknown section"));
        assert!(bad("inst a pulse\nsection s\na C4\n").msg.contains("no `loop`"));
        assert!(bad("phrase p @p\ninst a pulse\nsection s\na @p\nloop s").msg.contains("nest"));
    }
}
