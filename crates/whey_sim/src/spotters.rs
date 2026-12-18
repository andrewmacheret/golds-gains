//! Globold spotters (3-2). Each spotter keeps a beam on one buddy, and nothing being spotted can
//! be knocked out: hits tink off, gas won't take, a belch won't budge it. In Spotters the chain
//! runs A → B → C → T-Bone, the gym rat benching in front of the exit, so they go down in order.
//!
//! A spotter is tiny: one hit of anything (even one of Otto's darts) knocks it out. T-Bone is
//! benching heavy and gas-proof (he's breathing too hard to nap): only Andead's charge or SMASH
//! puts him down, and awake he lets nobody past him to the exit. A spotter that wakes up (any
//! noise) sees its buddy napping and wakes it too, so the beams come back down the chain.

use serde::Serialize;

use crate::body::*;
use crate::fixed::*;
use crate::heroes::{ANDEAD, ANDEAD_HIT};
use crate::world::{Charge, Ev, World};

/// A globold spotter (pixels).
pub const SIZE: (i32, i32) = (14, 24);
pub const WEIGHT: i32 = 400;
/// T-Bone, flat on his bench (pixels).
pub const BENCH_SIZE: (i32, i32) = (24, 14);
pub const BENCH_WEIGHT: i32 = 2400;
/// How high above his bench T-Bone keeps the way past him shut.
pub const BLOCK_H: i32 = tiles(4);
/// Ticks between T-Bone's complaints.
const CHAT: i32 = 120;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SpotterAi {
    pub id: String,
    /// The id of the buddy it spots.
    pub spots: Option<String>,
    /// T-Bone, benching: he gets spotted, he doesn't spot.
    pub bench: bool,
    /// Someone awake has a beam on it (refreshed every tick): gas and pits can't put it down.
    pub spotted: bool,
    /// Ticks until it'll say something again.
    pub chat: i32,
}

fn ai(b: &Body) -> Option<&SpotterAi> {
    match &b.kind {
        Kind::Spotter(a) => Some(a),
        _ => None,
    }
}

fn ai_mut(w: &mut World, i: usize) -> &mut SpotterAi {
    match &mut w.bodies[i].kind {
        Kind::Spotter(a) => a,
        _ => unreachable!(),
    }
}

pub fn spawn(w: &mut World, tx: i32, ty: i32, id: &str, spots: Option<&str>, bench: bool, facing: i32) {
    let ai = SpotterAi { id: id.to_string(), spots: spots.map(str::to_string), bench, spotted: false, chat: 0 };
    let ((sw, sh), weight) = if bench { (BENCH_SIZE, BENCH_WEIGHT) } else { (SIZE, WEIGHT) };
    let mut b = Body::new(Kind::Spotter(ai), sw, sh, 1, weight);
    b.facing = facing;
    b.place_on_tile(tx, ty);
    w.bodies.push(b);
}

/// The spotter (or T-Bone) called `id`.
pub fn find(w: &World, id: &str) -> Option<usize> {
    (FIRST_ENTITY..w.bodies.len()).find(|&j| ai(&w.bodies[j]).is_some_and(|a| a.id == id))
}

/// The awake spotter with its beam on body `i`, if any.
pub fn spotter_of(w: &World, i: usize) -> Option<usize> {
    let id = ai(&w.bodies[i])?.id.as_str();
    (FIRST_ENTITY..w.bodies.len()).find(|&j| {
        let b = &w.bodies[j];
        b.alive && !b.asleep && ai(b).is_some_and(|a| a.spots.as_deref() == Some(id))
    })
}

pub fn spotted(w: &World, i: usize) -> bool {
    spotter_of(w, i).is_some()
}

/// Every live beam, spotter → spotted (for Show Formulas: draw them as trace-precedent arrows).
pub fn beams(w: &World) -> Vec<(usize, usize)> {
    (FIRST_ENTITY..w.bodies.len())
        .filter_map(|j| {
            let b = &w.bodies[j];
            let a = ai(b)?;
            if !b.alive || b.asleep {
                return None;
            }
            Some((j, find(w, a.spots.as_deref()?)?))
        })
        .collect()
}

fn is_bench(w: &World, i: usize) -> bool {
    ai(&w.bodies[i]).is_some_and(|a| a.bench)
}

fn chat(w: &mut World, i: usize, text: &str) {
    if ai_mut(w, i).chat == 0 {
        ai_mut(w, i).chat = CHAT;
        w.say(i, text, 60);
    }
}

pub fn update(w: &mut World) {
    let all: Vec<usize> =
        (FIRST_ENTITY..w.bodies.len()).filter(|&j| matches!(w.bodies[j].kind, Kind::Spotter(_))).collect();
    for &i in &all {
        let s = spotted(w, i);
        let a = ai_mut(w, i);
        a.spotted = s;
        a.chat = (a.chat - 1).max(0);
    }
    // An awake spotter won't let its buddy nap.
    for (j, t) in beams(w) {
        let b = &w.bodies[t];
        if b.alive && b.asleep && !b.frozen && b.carried_by.is_none() {
            crate::enemies::wake(w, t);
            w.say(j, "UP! I got you, bro!", 50);
        }
    }
    for &i in &all {
        let b = &mut w.bodies[i];
        if b.grounded && b.flight.is_none() {
            b.vx = 0;
        }
        if is_bench(w, i) {
            tbone(w, i);
        }
    }
}

/// T-Bone stays under the bar, and while he's awake nobody gets past him.
fn tbone(w: &mut World, i: usize) {
    let b = &mut w.bodies[i];
    b.vx = 0;
    b.flight = None;
    if !b.alive || b.asleep {
        return;
    }
    let zone = (b.x, b.bottom() - BLOCK_H, tiles(w.grid.w), b.bottom());
    for h in 0..4 {
        if h == ANDEAD && w.heroes[ANDEAD].charge == Charge::Charging {
            continue;
        }
        let hb = &mut w.bodies[h];
        if !hb.alive || hb.carried_by.is_some() || !hb.overlaps_rect(zone) {
            continue;
        }
        hb.x = zone.0 - hb.w * SUB;
        hb.vx = hb.vx.min(0);
        let line = if spotted(w, i) { "Wait your turn, bro. I got a spotter." } else { "Workin' in? Nah." };
        chat(w, i, line);
    }
}

/// A hit landing on spotter (or T-Bone) `i`. Returns whether it got through.
pub fn hit(w: &mut World, i: usize, dmg: i32) -> bool {
    if let Some(j) = spotter_of(w, i) {
        w.emit_at(Ev::Tink, i);
        w.say(j, "I GOT YOU, BRO!", 50);
        return false;
    }
    let bench = is_bench(w, i);
    if bench && dmg < ANDEAD_HIT {
        w.emit_at(Ev::Tink, i);
        chat(w, i, "Light weight, baby!");
        return false;
    }
    if w.bodies[i].asleep {
        return true;
    }
    w.emit_at(Ev::Hit(i as u16), i);
    w.emit_at(Ev::Defeat(i as u16), i);
    w.drop_carried(i);
    ai_mut(w, i).spotted = false;
    if bench {
        // He's gas-proof (armored to put_to_sleep), so he goes down by hand.
        let b = &mut w.bodies[i];
        b.asleep = true;
        b.stun = 0;
        w.emit_at(Ev::Sleep(i as u16), i);
        w.say(i, "@_@ ...the bar... zzz", 60);
    } else {
        crate::enemies::knock_out(w, i);
    }
    true
}

/// Felyna's belch (box `r`, facing `f`) shoves any spotter nobody's spotting.
pub fn belch(w: &mut World, r: (i32, i32, i32, i32), f: i32) {
    for j in FIRST_ENTITY..w.bodies.len() {
        let b = &w.bodies[j];
        if !ai(b).is_some_and(|a| !a.bench) || !b.alive || b.frozen || b.carried_by.is_some() || !b.overlaps_rect(r) {
            continue;
        }
        if let Some(s) = spotter_of(w, j) {
            w.emit_at(Ev::Tink, j);
            w.say(s, "I GOT YOU, BRO!", 50);
            continue;
        }
        let b = &mut w.bodies[j];
        b.vx = f * px(3);
        b.vy = -px(2);
        b.flight = Some(Flight { thrower: None, t: 0, pushed: true });
        if !b.asleep {
            w.say(j, "WHOA-", 40);
        }
    }
}
