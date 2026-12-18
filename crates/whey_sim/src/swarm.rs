//! The Swarm (2-4): fifty 1-HP gym rats that move as one mass. They wait down a drain until a
//! hero walks into the middle of the room, pour out, and sit there sniffing. Rats chase whatever
//! runs: once Otto flees from them they follow him along the floor, slowly, and bite anyone they
//! touch. Sleeping Gas drops them in a heap solid enough to climb; any noise wakes the heap.
//! Andead's charge (or SMASH) scatters them back down the drain; nothing smaller bothers fifty
//! rats, and they stay down while he stands in the middle. Out and awake with nobody left in the
//! middle, they drain back on their own.

use serde::Serialize;

use crate::body::*;
use crate::fixed::*;
use crate::heroes::{ANDEAD, ANDEAD_HIT};
use crate::physics::{ground_ahead, wall_ahead};
use crate::world::*;

/// Ticks of rats pouring out of the drain before the mass can move or bite.
pub const POUR: i32 = 60;
/// Half Otto's flee speed: he always gets away, if he has somewhere to go.
pub const SPEED: i32 = pxf(12);
/// How far (horizontally) they keep after a hero who ran.
pub const SIGHT: i32 = tiles(10);
/// Out and awake with nobody in the middle this long: back down the drain.
pub const DRAIN_BACK: i32 = 90;
/// After a scatter, the rats need a moment before pouring out again.
pub const REGROUP: i32 = 120;
/// The awake mass and the sleeping heap (pixels).
pub const MASS: (i32, i32) = (32, 10);
pub const HEAP: (i32, i32) = (40, 32);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum SwarmState {
    /// Down the drain (the body is hidden there).
    Drain,
    /// Pouring out of the drain.
    Pouring(i32),
    /// Out: hunting, sitting or (gassed) a heap.
    Out,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SwarmAi {
    pub state: SwarmState,
    /// Heroes inside this rect (sub-pixels) bring the rats out.
    pub zone: (i32, i32, i32, i32),
    /// The hero they're after (one who ran).
    pub target: Option<u16>,
    /// Ticks out and awake with nobody in the zone.
    pub idle: i32,
    pub regroup: i32,
    /// Asleep in a heap (heap-sized).
    pub dozing: bool,
}

fn ai(w: &World, i: usize) -> &SwarmAi {
    match &w.bodies[i].kind {
        Kind::Swarm(ai) => ai,
        _ => unreachable!(),
    }
}

fn ai_mut(w: &mut World, i: usize) -> &mut SwarmAi {
    match &mut w.bodies[i].kind {
        Kind::Swarm(ai) => ai,
        _ => unreachable!(),
    }
}

/// The drain is at tile (tx, ty); `zone` is in tiles (x, y, w, h).
pub fn spawn(w: &mut World, tx: i32, ty: i32, zone: (i32, i32, i32, i32)) {
    let (zx, zy, zw, zh) = zone;
    let ai = SwarmAi {
        state: SwarmState::Drain,
        zone: (tiles(zx), tiles(zy), tiles(zx + zw), tiles(zy + zh)),
        target: None,
        idle: 0,
        regroup: 0,
        dozing: false,
    };
    let mut b = Body::new(Kind::Swarm(ai), MASS.0, MASS.1, 99, 2500);
    b.place_on_tile(tx, ty);
    b.facing = -1;
    b.alive = false;
    w.bodies.push(b);
}

pub fn update(w: &mut World) {
    for i in FIRST_ENTITY..w.bodies.len() {
        if matches!(w.bodies[i].kind, Kind::Swarm(_)) {
            step(w, i);
        }
    }
}

fn up(w: &World, h: usize) -> bool {
    w.bodies[h].alive && !w.heroes[h].downed && !w.bodies[h].frozen
}

fn step(w: &mut World, i: usize) {
    let zone = ai(w, i).zone;
    let inside = |h: usize| up(w, h) && point_in(zone, w.bodies[h].cx(), w.bodies[h].cy());
    let someone_in = (0..4).any(inside);
    // Nobody pours out into the middle while the zombie who scattered them is standing in it.
    let andead_in = inside(ANDEAD);
    let a = ai_mut(w, i);
    a.regroup = (a.regroup - 1).max(0);
    match a.state {
        SwarmState::Drain => {
            if a.regroup == 0 && someone_in && !andead_in {
                pour(w, i);
            }
            return;
        }
        SwarmState::Pouring(_) | SwarmState::Out => {}
    }
    if w.bodies[i].frozen || w.bodies[i].carried_by.is_some() {
        return;
    }
    // The heap follows sleep (gas puts them to sleep, noise wakes them).
    let asleep = w.bodies[i].asleep;
    if asleep != ai(w, i).dozing {
        let (sw, sh) = if asleep { HEAP } else { MASS };
        w.bodies[i].resize_feet(sw, sh);
        let a = ai_mut(w, i);
        a.dozing = asleep;
        a.target = None;
    }
    if asleep {
        w.bodies[i].vx = 0;
        return;
    }
    if let SwarmState::Pouring(t) = ai(w, i).state {
        w.bodies[i].vx = 0;
        ai_mut(w, i).state = if t <= 1 { SwarmState::Out } else { SwarmState::Pouring(t - 1) };
        return;
    }
    let a = ai_mut(w, i);
    a.idle = if someone_in { 0 } else { a.idle + 1 };
    if a.idle >= DRAIN_BACK {
        hide(w, i);
        return;
    }
    bite(w, i);
    let target = ai(w, i).target.map(|t| t as usize).filter(|&h| chases(w, i, h));
    let target = target.or_else(|| (0..4).find(|&h| w.heroes[h].fleeing && chases(w, i, h)));
    ai_mut(w, i).target = target.map(|h| h as u16);
    let Some(h) = target else {
        w.bodies[i].vx = 0;
        return;
    };
    let dx = w.bodies[h].cx() - w.bodies[i].cx();
    let dir = dx.signum();
    if dx.abs() <= px(2) || !w.bodies[i].grounded {
        w.bodies[i].vx = 0;
        return;
    }
    if !ground_ahead(w, i, dir) || wall_ahead(w, i, dir) {
        w.bodies[i].vx = 0;
        w.bodies[i].facing = dir;
        return;
    }
    w.bodies[i].vx = dir * SPEED;
    w.bodies[i].facing = dir;
}

/// Whether they keep after hero `h`: up, on their floor and not too far off.
fn chases(w: &World, i: usize, h: usize) -> bool {
    let (s, b) = (&w.bodies[i], &w.bodies[h]);
    up(w, h) && (b.cx() - s.cx()).abs() <= SIGHT && (b.bottom() - s.bottom()).abs() <= px(32) && w.lit(b.cx(), b.cy())
}

/// Fifty rats, one bite each: anyone they touch goes down.
fn bite(w: &mut World, i: usize) {
    for h in 0..4 {
        if up(w, h) && w.bodies[h].overlaps(&w.bodies[i]) && w.hurt(h, 1, None) {
            w.say(i, "*CHITTERCHITTERCHITTER*", 50);
        }
    }
}

fn pour(w: &mut World, i: usize) {
    let b = &mut w.bodies[i];
    b.w = MASS.0;
    b.h = MASS.1;
    (b.x, b.y) = b.spawn;
    (b.vx, b.vy) = (0, 0);
    b.alive = true;
    b.asleep = false;
    b.frozen = false;
    b.flight = None;
    b.stun = 0;
    b.facing = -1;
    let a = ai_mut(w, i);
    a.state = SwarmState::Pouring(POUR);
    a.target = None;
    a.idle = 0;
    a.dozing = false;
    w.emit_at(Ev::Wake(i as u16), i);
    w.say(i, "*skitter skitter skitter*", 60);
}

/// Back down the drain.
fn hide(w: &mut World, i: usize) {
    let b = &mut w.bodies[i];
    b.w = MASS.0;
    b.h = MASS.1;
    (b.x, b.y) = b.spawn;
    (b.vx, b.vy) = (0, 0);
    b.alive = false;
    b.asleep = false;
    b.frozen = false;
    b.flight = None;
    b.stun = 0;
    let a = ai_mut(w, i);
    a.state = SwarmState::Drain;
    a.target = None;
    a.idle = 0;
    a.dozing = false;
    w.speech.retain(|s| s.body as usize != i);
}

/// A hit (see [`World::hurt`]). Andead's charge or SMASH scatters them down the drain; chalk,
/// pounces and thrown friends are lost in fifty rats, but they do wake the heap.
pub fn hit(w: &mut World, i: usize, dmg: i32) -> bool {
    w.emit_at(Ev::Hit(i as u16), i);
    if dmg >= ANDEAD_HIT {
        w.emit_at(Ev::Defeat(i as u16), i);
        hide(w, i);
        ai_mut(w, i).regroup = REGROUP;
        return true;
    }
    if w.bodies[i].asleep {
        crate::enemies::wake(w, i);
    }
    w.say(i, "*squeak* (there are enough rats)", 60);
    true
}

/// Whether the swarm is out of the drain (awake, pouring or a heap).
pub fn out(w: &World, i: usize) -> bool {
    matches!(&w.bodies[i].kind, Kind::Swarm(a) if a.state != SwarmState::Drain)
}
