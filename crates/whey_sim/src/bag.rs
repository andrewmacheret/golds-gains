//! The heavy bag (2-2): a punching bag swinging slowly on its chain over a drop. It sags a few
//! pixels below the floor at the bottom of each swing and rides up past floor level towards
//! either end. Nothing stops it but Otto's Freeze Panes; frozen, it's a platform like anything
//! frozen, so frozen at the bottom of its swing it's a floor Uruk walks across. Frozen anywhere
//! else it's too high to step onto.

use serde::Serialize;

use crate::body::*;
use crate::fixed::*;
use crate::world::World;

/// Ticks for one full swing, there and back.
pub const PERIOD: i32 = 240;
/// The bag (pixels).
pub const SIZE: (i32, i32) = (32, 16);
/// Sideways sway either side of the middle (pixels).
pub const SWAY: i32 = 8;
/// How far it rides up at either end of a swing (pixels).
pub const RISE: i32 = 16;
/// At the bottom of its swing its top sits this far below the floor (pixels).
pub const SAG: i32 = 4;
/// Within this of the bottom of its swing (pixels), it's low enough to walk onto.
pub const LOW: i32 = 2;
pub const WEIGHT: i32 = 700;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct BagAi {
    /// Bottom of the swing: centre x and top y (sub-pixels).
    pub home: (i32, i32),
    /// Ticks into the swing; it holds still while frozen.
    pub t: i32,
}

/// sin(2π t / PERIOD) × 1024 (Bhaskara's approximation, integers only).
pub fn wave(t: i32) -> i32 {
    let a = t.rem_euclid(PERIOD) as i64 * 720 / PERIOD as i64;
    let (a, sign) = if a < 360 { (a, 1) } else { (a - 360, -1) };
    let p = a * (360 - a);
    (sign * 4 * p * 1024 / (162_000 - p)) as i32
}

/// How far above the bottom of its swing the bag is at `t` (sub-pixels).
pub fn rise(t: i32) -> i32 {
    let s = wave(t) as i64;
    (px(RISE) as i64 * s * s / (1024 * 1024)) as i32
}

fn place(b: &mut Body) {
    let Kind::Bag(ai) = &b.kind else { return };
    let dx = (px(SWAY) as i64 * wave(ai.t) as i64 / 1024) as i32;
    let (x, y) = (ai.home.0 + dx - px(SIZE.0) / 2, ai.home.1 - rise(ai.t));
    b.x = x;
    b.y = y;
    b.vx = 0;
    b.vy = 0;
}

/// `at` is the floor tile in the middle of the drop: the bag swings through its top.
pub fn spawn(w: &mut World, tx: i32, ty: i32) {
    let ai = BagAi { home: (tiles(tx) + px(8), tiles(ty) + px(SAG)), t: 0 };
    let mut b = Body::new(Kind::Bag(ai), SIZE.0, SIZE.1, 99, WEIGHT);
    b.fly = true;
    place(&mut b);
    b.spawn = (b.x, b.y);
    w.bodies.push(b);
}

pub fn update(w: &mut World) {
    for i in FIRST_ENTITY..w.bodies.len() {
        let b = &mut w.bodies[i];
        if b.frozen {
            continue;
        }
        let Kind::Bag(ai) = &mut b.kind else { continue };
        ai.t = (ai.t + 1) % PERIOD;
        place(b);
    }
}

/// Is the (first) bag near the bottom of its swing, low enough to walk onto if frozen now?
pub fn low(w: &World) -> Option<bool> {
    w.bodies.iter().find_map(|b| match &b.kind {
        Kind::Bag(ai) => Some(ai.home.1 - b.y <= px(LOW)),
        _ => None,
    })
}
