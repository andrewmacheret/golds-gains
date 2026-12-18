//! Brody the Necrotrainer (boss 2-B). He sits behind his desk with the Staff and coaches his
//! skeleton rats: any noise while he's awake, anywhere in the room, and every bone pile pulls
//! itself back together. His skeletons are necrotrained (plated, and 200 lb of bone density, too
//! heavy for Uruk to lift) for as long as he's around to coach them.
//!
//! He's a gym rat at heart, so Uruk's MLM Pitch stops him; while he listens, slack-jawed, he
//! hears nothing else, and breathes in Felyna's Sleeping Gas and nods off (not listening, he
//! holds his breath). Asleep,
//! he can be robbed: Jimothy, small enough for the desk vent, lifts the Staff, and Otto can use
//! it at once. Awake (even listening), Brody shoos Jimothy off. Noise that wakes him (or a hit)
//! and he raises the piles again. Knocking a skeleton down is quiet.

use serde::Serialize;

use crate::ability::Ability;
use crate::body::*;
use crate::heroes::{self, PITCH_RANGE, URUK};
use crate::world::{Ev, World};

/// Brody (pixels).
pub const SIZE: (i32, i32) = (20, 28);
pub const WEIGHT: i32 = 2200;
/// Ticks he keeps listening after the pitch stops reaching him.
pub const LISTEN: i32 = 60;
/// His skeleton rats' weight (tenths of a pound): too heavy for Uruk.
pub const SKELETON_WEIGHT: i32 = 2000;
/// Ticks of the raising pose after he reassembles the piles.
pub const RAISE_POSE: i32 = 60;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct BrodyAi {
    /// Ticks left listening to the pitch.
    pub listen: i32,
    /// Gassed: he's asleep (if he isn't any more, something woke him).
    pub dozing: bool,
    /// Jimothy has the Staff.
    pub robbed: bool,
    /// Ticks left of the raising pose.
    pub raise: i32,
    /// Ticks until he'll comment on the gas again.
    pub sniff: i32,
}

fn ai(w: &World, i: usize) -> &BrodyAi {
    match &w.bodies[i].kind {
        Kind::Brody(ai) => ai,
        _ => unreachable!(),
    }
}

fn ai_mut(w: &mut World, i: usize) -> &mut BrodyAi {
    match &mut w.bodies[i].kind {
        Kind::Brody(ai) => ai,
        _ => unreachable!(),
    }
}

pub fn spawn(w: &mut World, tx: i32, ty: i32) {
    let ai = BrodyAi { listen: 0, dozing: false, robbed: false, raise: 0, sniff: 0 };
    let mut b = Body::new(Kind::Brody(ai), SIZE.0, SIZE.1, 99, WEIGHT);
    b.facing = -1;
    b.place_on_tile(tx, ty);
    w.bodies.push(b);
}

/// Brody, if there is one.
pub fn find(w: &World) -> Option<usize> {
    (FIRST_ENTITY..w.bodies.len()).find(|&i| w.bodies[i].alive && matches!(w.bodies[i].kind, Kind::Brody(_)))
}

pub fn asleep(w: &World) -> bool {
    find(w).is_some_and(|i| w.bodies[i].asleep)
}

pub fn listening(w: &World) -> bool {
    find(w).is_some_and(|i| !w.bodies[i].asleep && ai(w, i).listen > 0)
}

pub fn robbed(w: &World) -> bool {
    find(w).is_some_and(|i| ai(w, i).robbed)
}

pub fn update(w: &mut World, i: usize) {
    w.bodies[i].vx = 0;
    necrotrain(w);
    let a = ai_mut(w, i);
    a.raise = (a.raise - 1).max(0);
    a.sniff = (a.sniff - 1).max(0);
    if ai(w, i).dozing && !w.bodies[i].asleep {
        woke(w, i);
    }
    if w.bodies[i].asleep {
        steal(w, i);
        return;
    }
    pitch(w, i);
    let a = ai_mut(w, i);
    a.listen = (a.listen - 1).max(0);
    gas(w, i);
    if !w.bodies[i].asleep {
        shoo(w, i);
    }
}

/// His skeleton rats are plated and heavy (a pile Otto's minion crumbles back into, too).
fn necrotrain(w: &mut World) {
    for b in &mut w.bodies[FIRST_ENTITY..] {
        if let Kind::Rat(r) = &mut b.kind
            && r.skeleton
        {
            r.plated = true;
            b.weight = SKELETON_WEIGHT;
        }
    }
}

fn pitch(w: &mut World, i: usize) {
    if !w.heroes[URUK].pitching {
        return;
    }
    let (u, b) = (&w.bodies[URUK], &w.bodies[i]);
    let (dx, dy) = ((b.cx() - u.cx()) as i64, (b.cy() - u.cy()) as i64);
    if dx * dx + dy * dy > (PITCH_RANGE as i64).pow(2) {
        return;
    }
    if ai(w, i).listen == 0 {
        w.say(i, "...go on. Passive income?", 60);
    }
    ai_mut(w, i).listen = LISTEN;
}

fn gas(w: &mut World, i: usize) {
    if !w.clouds.iter().any(|c| w.bodies[i].overlaps_rect(c.rect())) {
        return;
    }
    if ai(w, i).listen == 0 {
        if ai(w, i).sniff == 0 {
            w.say(i, "*holds breath* NICE TRY.", 60);
        }
        ai_mut(w, i).sniff = 120;
        return;
    }
    let b = &mut w.bodies[i];
    b.asleep = true;
    b.vx = 0;
    let a = ai_mut(w, i);
    a.dozing = true;
    a.listen = 0;
    w.emit_at(Ev::Sleep(i as u16), i);
    w.say(i, "...a pyramid... of gains... Zzz...", 90);
}

fn steal(w: &mut World, i: usize) {
    if ai(w, i).robbed || !jimothy_at(w, i) {
        return;
    }
    ai_mut(w, i).robbed = true;
    w.known.insert(Ability::Staff);
    w.emit_at(Ev::Steal(i as u16), i);
    w.say(JIMOTHY, "*yoink* (the Staff, and a Silver card)", 80);
    w.say(i, "Zzz... my... gains...", 80);
}

fn shoo(w: &mut World, i: usize) {
    if !jimothy_at(w, i) {
        return;
    }
    heroes::dismiss_familiar(w, JIMOTHY);
    w.say(i, "NO WALK-INS! APPOINTMENTS ONLY!", 70);
}

fn jimothy_at(w: &World, i: usize) -> bool {
    let j = &w.bodies[JIMOTHY];
    let b = &w.bodies[i];
    j.alive && j.carried_by.is_none() && j.overlaps_rect((b.x, b.y, b.right(), b.bottom()))
}

/// Something woke him: back to coaching.
fn woke(w: &mut World, i: usize) {
    ai_mut(w, i).dozing = false;
    raise_piles(w, i);
}

/// Every bone pile in the room pulls itself back together.
fn raise_piles(w: &mut World, i: usize) {
    let mut any = false;
    for j in FIRST_ENTITY..w.bodies.len() {
        let b = &w.bodies[j];
        if b.alive && b.asleep && b.is_skeleton() && !b.frozen && b.carried_by.is_none() {
            crate::enemies::wake(w, j);
            any = true;
        }
    }
    if any {
        ai_mut(w, i).raise = RAISE_POSE;
        w.say(i, "UP! NO PULSE, NO EXCUSES!", 70);
    }
}

/// Any noise, anywhere, while he's awake and not listening to the pitch (or that just woke him).
pub fn noise(w: &mut World) {
    let Some(i) = find(w) else { return };
    if w.bodies[i].asleep || w.bodies[i].frozen || ai(w, i).listen > 0 {
        return;
    }
    ai_mut(w, i).dozing = false;
    raise_piles(w, i);
}

/// Darts, chalk and thrown things bounce off his desk-job physique, and wake him.
pub fn hit(w: &mut World, i: usize) -> bool {
    w.emit_at(Ev::Tink, i);
    if w.bodies[i].asleep {
        crate::enemies::wake(w, i);
        woke(w, i);
    }
    false
}

/// The pose for the view: "sleep", "robbed" (asleep without the Staff), "raise", "stunned"
/// (listening) or "idle".
pub fn pose(w: &World, i: usize) -> &'static str {
    let (b, a) = (&w.bodies[i], ai(w, i));
    if b.asleep {
        if a.robbed { "robbed" } else { "sleep" }
    } else if a.raise > 0 {
        "raise"
    } else if a.listen > 0 {
        "stunned"
    } else {
        "idle"
    }
}
