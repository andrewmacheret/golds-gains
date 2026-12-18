//! The seesaw (3-3): a plank on a pivot in the kettlebell corner, one end down on the floor and
//! the other up in the air. The up end is a pad (the seesaw's body), always something to land on.
//! Land on the pad heavier than whatever stands on the down end and the plank tips: the pad drops
//! (and you with it) and the other end flips up, launching whoever stood on it. The launch scales
//! with the weight difference and the drop height (from where the lander last stood, so a jump
//! adds nothing): a 250 lb difference throws the payload as high as the lander dropped. A
//! kettlebell is strapped under the rest end, so the moment nothing holds the other end down it
//! swings back to rest. Frozen (Freeze Panes), it holds its tilt and the pad is a plain step.

use serde::Serialize;

use crate::body::*;
use crate::fixed::*;
use crate::world::{Ev, World};

/// Tiles from one end of the plank to the other.
pub const SPAN: i32 = 3;
/// The up end (pixels): what you land on, and how far the down end flips up.
pub const PAD: i32 = 16;
pub const WEIGHT: i32 = 400;
/// The weight difference (tenths of a pound) that launches the payload as high as the lander
/// dropped.
pub const PER_DROP: i64 = 2500;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SeesawAi {
    /// The left end's tile x and the floor y (sub-pixels).
    pub base: (i32, i32),
    /// The left end is down (rest, the kettlebell end); the pad is up at the right end.
    pub low_left: bool,
    /// Where each body last stood (top y, sub-pixels), for drop heights.
    pub perch: Vec<i32>,
}

fn end_x(ai: &SeesawAi, left: bool) -> i32 {
    ai.base.0 + if left { 0 } else { tiles(SPAN) }
}

fn place(b: &mut Body) {
    let Kind::Seesaw(ai) = &b.kind else { return };
    b.x = end_x(ai, !ai.low_left);
    b.y = ai.base.1 - px(PAD);
    b.vx = 0;
    b.vy = 0;
}

/// `at` is the left end: the floor tile's row above, with the right end `SPAN` tiles over.
pub fn spawn(w: &mut World, tx: i32, ty: i32) {
    let ai = SeesawAi { base: (tiles(tx), tiles(ty + 1)), low_left: true, perch: Vec::new() };
    let mut b = Body::new(Kind::Seesaw(ai), PAD, PAD, 99, WEIGHT);
    b.fly = true;
    place(&mut b);
    b.spawn = (b.x, b.y);
    w.bodies.push(b);
}

pub fn update(w: &mut World) {
    for s in FIRST_ENTITY..w.bodies.len() {
        if matches!(w.bodies[s].kind, Kind::Seesaw(_)) {
            swing(w, s);
        }
    }
}

fn swing(w: &mut World, s: usize) {
    let Kind::Seesaw(ai) = &w.bodies[s].kind else { return };
    let (floor, low_left) = (ai.base.1, ai.low_left);
    let low = end_x(ai, low_left);
    let mut perch = ai.perch.clone();
    perch.resize(w.bodies.len(), i32::MAX);
    if !w.bodies[s].frozen {
        let free = |j: usize| {
            let b = &w.bodies[j];
            j != s && b.alive && b.grounded && !b.fly && b.carried_by.is_none()
        };
        let landers: Vec<usize> =
            (0..w.bodies.len()).filter(|&j| free(j) && w.bodies[j].support == Support::Body(s as u16)).collect();
        let payload: Vec<usize> = (0..w.bodies.len())
            .filter(|&j| {
                let b = &w.bodies[j];
                free(j) && !landers.contains(&j) && b.bottom() == floor && (low..low + tiles(1)).contains(&b.cx())
            })
            .collect();
        let heavy: i32 = landers.iter().map(|&j| w.load(j)).sum();
        let light: i32 = payload.iter().map(|&j| w.load(j)).sum();
        let tips = if landers.is_empty() {
            !low_left && light == 0 && !blocked(w, s, end_x(ai, false), floor)
        } else {
            heavy > light
        };
        if tips {
            let drop = landers.iter().map(|&j| w.bodies[j].y as i64 - perch[j] as i64).max().unwrap_or(0).max(0);
            let rise = drop * (heavy - light) as i64 / PER_DROP;
            tip(w, s, &landers, &payload, rise);
        }
    }
    for (j, p) in perch.iter_mut().enumerate() {
        let b = &w.bodies[j];
        if b.grounded && b.carried_by.is_none() {
            *p = b.y;
        }
    }
    if let Kind::Seesaw(ai) = &mut w.bodies[s].kind {
        ai.perch = perch;
    }
}

fn tip(w: &mut World, s: usize, landers: &[usize], payload: &[usize], rise: i64) {
    if let Kind::Seesaw(ai) = &mut w.bodies[s].kind {
        ai.low_left = !ai.low_left;
    }
    place(&mut w.bodies[s]);
    w.emit_at(Ev::Bonk, s);
    // The landers ride their end down to the floor.
    for &j in landers {
        let b = &mut w.bodies[j];
        b.y += px(PAD);
        b.grounded = false;
        b.support = Support::None;
        if j < 4 {
            w.heroes[j].coyote = 0;
        }
    }
    // Rising h sub-pixels under gravity takes about sqrt(2 g h) plus half a tick of gravity.
    let v = if rise > 0 {
        isqrt(rise * 2 * crate::physics::GRAVITY as i64) as i32 + crate::physics::GRAVITY / 2
    } else {
        0
    };
    for &j in payload {
        let pass = crate::physics::pass_of(w, j);
        let b = &w.bodies[j];
        let up = (b.x, b.y - px(PAD), b.right(), b.bottom() - px(PAD));
        if !w.rect_blocked(up, pass) {
            w.bodies[j].y -= px(PAD);
        }
        let b = &mut w.bodies[j];
        b.grounded = false;
        b.support = Support::None;
        b.vy = -v;
        if j < 4 {
            w.heroes[j].coyote = 0;
        }
        if v > 0 {
            w.emit_at(Ev::Throw(j as u16), j);
        }
    }
}

/// Something stands (or falls) in the way of the end at `x` swinging back up.
fn blocked(w: &World, s: usize, x: i32, floor: i32) -> bool {
    w.bodies.iter().enumerate().any(|(j, b)| {
        j != s
            && b.alive
            && !b.fly
            && (x..x + tiles(1)).contains(&b.cx())
            && b.bottom() > floor - px(PAD)
            && b.y < floor
    })
}

/// Is the (first) seesaw's left end down (at rest)?
pub fn low_left(w: &World) -> Option<bool> {
    w.bodies.iter().find_map(|b| match &b.kind {
        Kind::Seesaw(ai) => Some(ai.low_left),
        _ => None,
    })
}

pub fn frozen(w: &World) -> bool {
    w.bodies.iter().any(|b| matches!(b.kind, Kind::Seesaw(_)) && b.frozen)
}
