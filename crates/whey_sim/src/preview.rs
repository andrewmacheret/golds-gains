//! Throw-arc preview: simulate a copy of the world forward to see where a throw lands.
//!
//! Because the copy runs the real sim, the dots are exactly where the body will go
//! (if nobody changes their input), including Uruk's apex auto-release.

use crate::heroes::URUK;
use crate::input::{Buttons, TickInput};
use crate::world::World;

pub const MAX_TICKS: u32 = 150;

/// Pixel-space centre points of the carried body's flight, one every `every` ticks.
/// Empty when `carrier` isn't carrying anything or would set it down (power 0, or a plate).
pub fn throw_arc(w: &World, carrier: usize, every: u32) -> Vec<(i32, i32)> {
    let Some(c) = w.bodies[carrier].carrying else { return Vec::new() };
    if crate::heroes::release_power(w, carrier) == 0 {
        return Vec::new();
    }
    let c = c as usize;
    let mut sim = w.clone();
    sim.events.clear();
    let mut input: TickInput = [None; 4];
    for h in 0..4 {
        if sim.heroes[h].claimed {
            input[h] = Some(Buttons::NONE);
        }
    }
    let b = &sim.bodies[carrier];
    let mut pts = Vec::new();
    if carrier == URUK && !b.grounded && b.vy < 0 {
        sim.heroes[URUK].auto_release = true;
        for _ in 0..90 {
            if sim.bodies[carrier].carrying.is_none() {
                break;
            }
            sim.step(&input);
            let o = &sim.bodies[c];
            pts.push((crate::fixed::to_px(o.cx()), crate::fixed::to_px(o.cy())));
        }
        if sim.bodies[carrier].carrying.is_some() {
            return Vec::new();
        }
        pts.retain({
            let mut n = 0;
            move |_| {
                n += 1;
                n % every.max(1) == 0
            }
        });
    } else {
        crate::heroes::throw(&mut sim, carrier);
    }
    for t in 0..MAX_TICKS {
        sim.step(&input);
        let o = &sim.bodies[c];
        if !o.alive || o.carried_by.is_some() {
            break;
        }
        if t % every.max(1) == 0 {
            pts.push((crate::fixed::to_px(o.cx()), crate::fixed::to_px(o.cy())));
        }
        if o.flight.is_none() {
            pts.push((crate::fixed::to_px(o.cx()), crate::fixed::to_px(o.cy())));
            break;
        }
        sim.events.clear();
    }
    pts
}
