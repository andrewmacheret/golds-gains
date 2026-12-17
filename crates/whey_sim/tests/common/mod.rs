//! Helpers shared by the per-room test files (`tests/room_<key>.rs`).
//!
//! Each room's walkthrough lives in `assets/solutions/<key>.script`. Room tests splice that
//! script (`upto`, `through`, `from`, `without`, `after`) into tempting wrong attempts and check
//! that they fail, or into botched attempts and check that they recover.

#![allow(dead_code)]

use whey_sim::room::{RoomDef, assets_dir, load_room};
use whey_sim::script;
use whey_sim::world::World;
use whey_sim::{Buttons, TickInput};

pub fn def(key: &str) -> RoomDef {
    load_room(&assets_dir(), key).unwrap()
}

pub fn solution(key: &str) -> String {
    let p = assets_dir().join("solutions").join(format!("{key}.script"));
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

/// Run a script that must execute without errors; returns the final world.
pub fn play(key: &str, src: &str) -> World {
    match script::compile(&def(key), src) {
        Ok((_, w)) => w,
        Err(e) => panic!("{}", e.0),
    }
}

/// Run a script that may fail part-way (an `expect` or `until` that doesn't hold); returns the
/// world at that point and whether every command succeeded.
pub fn attempt(key: &str, src: &str) -> (World, bool) {
    let (_, w, res) = script::run(&def(key), src);
    (w, res.is_ok())
}

/// The lines before the first line containing `marker`.
pub fn upto(src: &str, marker: &str) -> String {
    let n = src.lines().position(|l| l.contains(marker)).unwrap_or_else(|| panic!("no {marker:?}"));
    src.lines().take(n).collect::<Vec<_>>().join("\n") + "\n"
}

/// The lines up to and including the first line containing `marker`.
pub fn through(src: &str, marker: &str) -> String {
    let n = src.lines().position(|l| l.contains(marker)).unwrap_or_else(|| panic!("no {marker:?}"));
    src.lines().take(n + 1).collect::<Vec<_>>().join("\n") + "\n"
}

/// The lines from the first line containing `marker` on.
pub fn from(src: &str, marker: &str) -> String {
    let n = src.lines().position(|l| l.contains(marker)).unwrap_or_else(|| panic!("no {marker:?}"));
    src.lines().skip(n).collect::<Vec<_>>().join("\n") + "\n"
}

/// Every line that starts with `line` removed.
pub fn without(src: &str, line: &str) -> String {
    assert!(src.lines().any(|l| l.trim_start().starts_with(line)), "no line {line:?}");
    src.lines().filter(|l| !l.trim_start().starts_with(line)).collect::<Vec<_>>().join("\n") + "\n"
}

/// `insert` spliced in right after the first line containing `marker`.
pub fn after(src: &str, marker: &str, insert: &str) -> String {
    let n = src.lines().position(|l| l.contains(marker)).unwrap_or_else(|| panic!("no {marker:?}"));
    let head = src.lines().take(n + 1).collect::<Vec<_>>().join("\n");
    let tail = src.lines().skip(n + 1).collect::<Vec<_>>().join("\n");
    format!("{head}\n{insert}{tail}\n")
}

pub fn idle(w: &mut World, n: u32) {
    let none: TickInput = [Some(Buttons::NONE); 4];
    for _ in 0..n {
        w.step(&none);
    }
}

/// The solution still clears, and every refill is still there afterwards.
pub fn assert_clears_and_keeps_refills(key: &str, src: &str) {
    let start = World::new(&def(key)).statics.len();
    let w = play(key, src);
    assert!(w.cleared, "{key}: didn't clear");
    assert_eq!(w.statics.len(), start, "{key}: a refill was used up");
}
