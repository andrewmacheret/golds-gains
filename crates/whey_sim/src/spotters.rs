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
use crate::heroes::{ANDEAD, ANDEAD_HIT, FELYNA};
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
/// How long a spotter has to listen to the MLM Pitch before it signs up.
pub const HOOKED: i32 = 75;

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
    /// Safety gear: chalked head to toe (hits short of Andead's tink off, fire included) and a
    /// nose clip (gas won't take). A belch still shoves it, and the MLM Pitch still gets through.
    pub plated: bool,
    /// The greeting with Felyna: 0 not yet, then ticks since it started.
    pub greet: i32,
    /// Ticks in a row it has listened to Uruk's pitch (it signs up at [`HOOKED`]).
    pub hooked: i32,
    /// The tick it last heard the pitch.
    pub heard: u32,
    /// Signed up: sitting down with the brochure, not spotting anybody (it's asleep to the sim).
    pub recruited: bool,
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

#[allow(clippy::too_many_arguments)]
pub fn spawn(w: &mut World, tx: i32, ty: i32, id: &str, spots: Option<&str>, bench: bool, facing: i32, plated: bool) {
    let ai = SpotterAi {
        id: id.to_string(),
        spots: spots.map(str::to_string),
        bench,
        spotted: false,
        chat: 0,
        plated,
        greet: 0,
        hooked: 0,
        heard: 0,
        recruited: false,
    };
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
        let awake = !w.bodies[i].asleep;
        let tick = w.tick;
        let a = ai_mut(w, i);
        a.spotted = s;
        a.chat = (a.chat - 1).max(0);
        if awake {
            a.recruited = false;
        }
        if tick.wrapping_sub(a.heard) > 2 {
            a.hooked = 0;
        }
        greet(w, i);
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
    if ai(&w.bodies[i]).is_some_and(|a| a.plated) && dmg < ANDEAD_HIT && !w.bodies[i].asleep {
        w.emit_at(Ev::Tink, i);
        chat(w, i, "Chalked head to toe, bro. Safety first.");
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

/// Uruk's MLM Pitch reaching spotter `i` this tick (in earshot and in sight). Nobody being spotted
/// has time for an opportunity; anybody else listens, and after [`HOOKED`] ticks signs up, sits
/// down with the brochure and stops spotting.
pub fn hear_pitch(w: &mut World, i: usize) {
    let b = &w.bodies[i];
    if is_bench(w, i) || !b.alive || b.asleep || b.frozen || b.flight.is_some() {
        return;
    }
    if spotted(w, i) {
        ai_mut(w, i).hooked = 0;
        chat(w, i, "Not now, bro. Mid-set.");
        return;
    }
    let tick = w.tick;
    let a = ai_mut(w, i);
    a.heard = tick;
    a.hooked += 1;
    let n = a.hooked;
    w.bodies[i].vx = 0;
    if n == 20 {
        w.say(i, "A triangle? ...go on.", 60);
    } else if n >= HOOKED {
        crate::enemies::put_to_sleep(w, i);
        if w.bodies[i].asleep {
            ai_mut(w, i).recruited = true;
            w.say(i, "My own boss? I'm IN, bro!", 90);
        }
    }
}

/// Is `i` an unspotted spotter in safety gear (where Felyna's flame and gas give out)?
pub fn geared(w: &World, i: usize) -> bool {
    ai(&w.bodies[i]).is_some_and(|a| a.plated && !a.bench) && !spotted(w, i)
}

/// Felyna's Sleeping Gas reaching spotter `i`: the nose clip keeps it out. Returns whether the
/// gas was turned away (so the caller skips it).
pub fn gas(w: &mut World, i: usize) -> bool {
    if !geared(w, i) {
        return false;
    }
    if ai(&w.bodies[i]).is_some_and(|a| a.chat == 0) {
        chat(w, i, "*honk* Nose clip, sis.");
        felyna_says(w, "A NOSE CLIP?! Who brings a nose clip?");
    }
    true
}

/// Felyna's Fartflame bouncing off spotter `i` (the hit already tinked).
pub fn flame_fizzled(w: &mut World, i: usize) {
    if geared(w, i) {
        felyna_says(w, "Chalked to the eyebrows. He's fireproof!");
    }
}

fn felyna_says(w: &mut World, text: &str) {
    if !w.speech.iter().any(|s| s.body as usize == FELYNA && s.text == text) {
        w.say(FELYNA, text, 80);
    }
}

/// A geared spotter sizes Felyna up the first time she comes close as an elf.
fn greet(w: &mut World, i: usize) {
    let Some(a) = ai(&w.bodies[i]) else { return };
    if !a.plated || a.bench {
        return;
    }
    let t = a.greet;
    if t == 0 {
        let (b, f) = (&w.bodies[i], &w.bodies[FELYNA]);
        let near = (b.cx() - f.cx()).abs() <= px(5 * 16) && (b.cy() - f.cy()).abs() <= px(32);
        let elf = w.heroes[FELYNA].form == Form::Elf && !w.heroes[FELYNA].downed;
        if !(near && elf && !b.asleep && f.alive && w.los(b.cx(), b.cy(), f.cx(), f.cy())) {
            return;
        }
        w.say(i, "Nose clip in, chalked to the eyebrows. Gas and fire can't touch a spotter, sis.", 110);
    } else if t == 90 {
        felyna_says(w, "Ugh. Then we do this the old-fashioned way.");
    } else if t > 90 {
        return;
    }
    ai_mut(w, i).greet = t + 1;
}
