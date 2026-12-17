//! Input recordings: compact run-length text files that replay a room exactly.
//!
//! ```text
//! room: 05_rerack
//! ticks: 1834
//! hash: 9f1c0d2e3a4b5c6d
//! check: 600 0123456789abcdef
//! ---
//! 0 U R
//! 41 U .
//! 41 A ~
//! ```
//! Each body line is `<tick> <hero> <buttons>`: from that tick on, the hero's input is
//! the given buttons (`.` = claimed but idle, `~` = unclaimed). Every hero starts unclaimed.

use crate::body::HeroId;
use crate::input::{Buttons, TickInput};
use crate::room::RoomDef;
use crate::world::World;

pub const CHECK_EVERY: u32 = 600;

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Replay {
    pub room: String,
    pub ticks: u32,
    pub hash: u64,
    pub checks: Vec<(u32, u64)>,
    pub changes: Vec<(u32, usize, Option<Buttons>)>,
}

fn input_str(b: Option<Buttons>) -> String {
    match b {
        None => "~".into(),
        Some(b) => b.to_letters(),
    }
}

impl Replay {
    pub fn parse(text: &str) -> Result<Replay, String> {
        let mut r = Replay::default();
        let mut body = false;
        for (n, line) in text.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let err = |m: &str| format!("line {}: {m}: {line:?}", n + 1);
            if line == "---" {
                body = true;
                continue;
            }
            if !body {
                let (k, v) = line.split_once(':').ok_or_else(|| err("expected key: value"))?;
                let v = v.trim();
                match k.trim() {
                    "room" => r.room = v.to_string(),
                    "ticks" => r.ticks = v.parse().map_err(|_| err("bad tick count"))?,
                    "hash" => r.hash = u64::from_str_radix(v, 16).map_err(|_| err("bad hash"))?,
                    "check" => {
                        let (t, h) = v.split_once(' ').ok_or_else(|| err("bad check"))?;
                        let t = t.parse().map_err(|_| err("bad check tick"))?;
                        let h = u64::from_str_radix(h.trim(), 16).map_err(|_| err("bad check hash"))?;
                        r.checks.push((t, h));
                    }
                    _ => return Err(err("unknown header")),
                }
                continue;
            }
            let mut it = line.split_whitespace();
            let (Some(t), Some(h), Some(b), None) = (it.next(), it.next(), it.next(), it.next()) else {
                return Err(err("expected <tick> <hero> <buttons>"));
            };
            let t: u32 = t.parse().map_err(|_| err("bad tick"))?;
            let h = HeroId::parse(h).ok_or_else(|| err("bad hero"))?.index();
            let b = if b == "~" { None } else { Some(Buttons::from_letters(b).ok_or_else(|| err("bad buttons"))?) };
            if r.changes.last().is_some_and(|&(lt, _, _)| lt > t) {
                return Err(err("ticks must not go backwards"));
            }
            r.changes.push((t, h, b));
        }
        if r.room.is_empty() {
            return Err("missing room header".into());
        }
        Ok(r)
    }

    pub fn to_text(&self) -> String {
        let mut s = format!("room: {}\nticks: {}\nhash: {:016x}\n", self.room, self.ticks, self.hash);
        for (t, h) in &self.checks {
            s += &format!("check: {t} {h:016x}\n");
        }
        s += "---\n";
        for &(t, h, b) in &self.changes {
            s += &format!("{t} {} {}\n", HeroId::from_index(h).letter(), input_str(b));
        }
        s
    }

    /// Expand into one input per tick.
    pub fn inputs(&self) -> Vec<TickInput> {
        let mut cur: TickInput = [None; 4];
        let mut out = Vec::with_capacity(self.ticks as usize);
        let mut k = 0;
        for t in 0..self.ticks {
            while k < self.changes.len() && self.changes[k].0 <= t {
                let (_, h, b) = self.changes[k];
                cur[h] = b;
                k += 1;
            }
            out.push(cur);
        }
        out
    }

    /// Record a replay by running `inputs` on a fresh world. Returns the final world too.
    pub fn record(def: &RoomDef, inputs: &[TickInput]) -> (Replay, World) {
        let mut w = World::new(def);
        let mut rec = Recorder::new(&def.key);
        for i in inputs {
            rec.push(i);
            w.step(i);
            rec.after_step(&w);
        }
        (rec.finish(&w), w)
    }
}

/// Builds a replay incrementally while the game runs (F9 in the shell).
#[derive(Clone, Debug)]
pub struct Recorder {
    replay: Replay,
    last: TickInput,
    tick: u32,
}

impl Recorder {
    pub fn new(room: &str) -> Recorder {
        Recorder { replay: Replay { room: room.to_string(), ..Default::default() }, last: [None; 4], tick: 0 }
    }

    /// Call with the input for the next tick, before stepping the world.
    pub fn push(&mut self, input: &TickInput) {
        for h in 0..4 {
            if input[h] != self.last[h] {
                self.replay.changes.push((self.tick, h, input[h]));
            }
        }
        self.last = *input;
        self.tick += 1;
    }

    /// Call after stepping, to record checkpoint hashes.
    pub fn after_step(&mut self, w: &World) {
        if w.tick.is_multiple_of(CHECK_EVERY) {
            self.replay.checks.push((w.tick, w.hash()));
        }
    }

    pub fn ticks(&self) -> u32 {
        self.tick
    }

    pub fn finish(mut self, w: &World) -> Replay {
        self.replay.ticks = self.tick;
        self.replay.hash = w.hash();
        self.replay
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Verdict {
    pub cleared: bool,
    pub hash_ok: bool,
    /// First checkpoint whose hash differed.
    pub diverged_at: Option<u32>,
    pub final_tick: u32,
}

/// Run a replay headlessly and compare against its recorded hashes.
pub fn verify(def: &RoomDef, r: &Replay) -> (Verdict, World) {
    let mut w = World::new(def);
    let mut diverged = None;
    let mut checks = r.checks.iter().peekable();
    for i in r.inputs() {
        w.step(&i);
        if let Some(&&(t, h)) = checks.peek()
            && t == w.tick
        {
            checks.next();
            if h != w.hash() && diverged.is_none() {
                diverged = Some(t);
            }
        }
    }
    let v = Verdict { cleared: w.cleared, hash_ok: w.hash() == r.hash, diverged_at: diverged, final_tick: w.tick };
    (v, w)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_round_trip() {
        let r = Replay {
            room: "x".into(),
            ticks: 50,
            hash: 0xdead_beef,
            checks: vec![(600, 7)],
            changes: vec![
                (0, 0, Some(Buttons::RIGHT)),
                (10, 0, Some(Buttons::NONE)),
                (10, 2, Some(Buttons::JUMP | Buttons::DOWN)),
                (20, 2, None),
            ],
        };
        let t = r.to_text();
        assert_eq!(Replay::parse(&t).unwrap(), r);
        let inp = r.inputs();
        assert_eq!(inp.len(), 50);
        assert_eq!(inp[0][0], Some(Buttons::RIGHT));
        assert_eq!(inp[9][0], Some(Buttons::RIGHT));
        assert_eq!(inp[10][0], Some(Buttons::NONE));
        assert_eq!(inp[15][2], Some(Buttons::JUMP | Buttons::DOWN));
        assert_eq!(inp[25][2], None);
        assert_eq!(inp[25][1], None);
    }
}
