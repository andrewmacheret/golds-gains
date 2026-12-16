//! Levers, buttons, scales, gates and pickups.

use crate::body::*;
use crate::fixed::*;
use crate::heroes::{FELYNA, OTTO, URUK};
use crate::room::{Cond, GateMode, lb10};
use crate::tiles::Tile;
use crate::world::*;

pub const TARGET_TIME: i32 = 180;

fn tile_rect(tx: i32, ty: i32) -> (i32, i32, i32, i32) {
    (tiles(tx), tiles(ty), tiles(tx + 1), tiles(ty + 1))
}

pub fn static_rect(s: &Static) -> (i32, i32, i32, i32) {
    (tiles(s.tx), tiles(s.ty - 1), tiles(s.tx + 1), tiles(s.ty + 1))
}

/// Press a target button (hit by a projectile, thrown body, belch or Clippy).
pub fn press_target(w: &mut World, b: usize) {
    let was = w.buttons[b].pressed;
    w.buttons[b].pressed = true;
    w.buttons[b].timer = TARGET_TIME;
    if !was {
        let (tx, ty) = (w.buttons[b].tx, w.buttons[b].ty);
        w.emit(Ev::Button(true), tx * 16 + 8, ty * 16 + 8);
    }
}

/// Press every target button overlapping `r` (sub-pixels). Returns true if any.
pub fn press_targets_in(w: &mut World, r: (i32, i32, i32, i32)) -> bool {
    let hits: Vec<usize> = (0..w.buttons.len())
        .filter(|&b| w.buttons[b].target && rects_overlap(tile_rect(w.buttons[b].tx, w.buttons[b].ty), r))
        .collect();
    for &b in &hits {
        press_target(w, b);
    }
    !hits.is_empty()
}

/// Root bodies standing on the top of tile row `top_ty` within columns `tx0..tx1`.
fn standing_on(w: &World, tx0: i32, tx1: i32, top_ty: i32, f: impl Fn(Tile) -> bool) -> i32 {
    let mut total = 0;
    for (i, b) in w.bodies.iter().enumerate() {
        if !b.alive || b.carried_by.is_some() || b.frozen {
            continue;
        }
        let Support::Tile(sx, sy) = b.support else { continue };
        if sy != top_ty || !b.grounded || b.bottom() != tiles(top_ty) {
            continue;
        }
        let on = (tx0..tx1)
            .any(|tx| (tx == sx || (b.x < tiles(tx + 1) && b.right() > tiles(tx))) && f(w.grid.get(tx, top_ty)));
        if on {
            total += w.load(i);
        }
    }
    total
}

pub fn eval(w: &World, c: &Cond) -> bool {
    match c {
        Cond::Lever(id) => w.lever_on(id),
        Cond::Button(id) => w.buttons.iter().any(|b| &b.id == id && b.pressed),
        Cond::ScaleExact(id, lb) => w.scale_reading(id) == Some(lb10(*lb)),
        Cond::All(v) => v.iter().all(|c| eval(w, c)),
        Cond::Any(v) => v.iter().any(|c| eval(w, c)),
        Cond::Not(c) => !eval(w, c),
    }
}

pub fn update(w: &mut World) {
    // Buttons.
    for b in 0..w.buttons.len() {
        let btn = &w.buttons[b];
        let (tx, ty, latch) = (btn.tx, btn.ty, btn.latch);
        let was = btn.pressed;
        let now = if btn.target {
            let t = (btn.timer - 1).max(0);
            w.buttons[b].timer = t;
            t > 0 || (latch && was)
        } else {
            let load = standing_on(w, tx, tx + 1, ty + 1, |_| true);
            w.buttons[b].load = load;
            load >= w.buttons[b].threshold || (w.buttons[b].latch && was)
        };
        w.buttons[b].pressed = now;
        if now != was {
            w.emit(Ev::Button(now), tx * 16 + 8, ty * 16 + 8);
        }
    }
    // Scales.
    for s in 0..w.scales.len() {
        let (tx, ty, wd) = (w.scales[s].tx, w.scales[s].ty, w.scales[s].width);
        let idx = s as u8;
        w.scales[s].reading = standing_on(w, tx, tx + wd, ty, |t| t == Tile::Scale(idx));
    }
    // Gates.
    for g in 0..w.gates.len() {
        let gate = &w.gates[g];
        let was = gate.open;
        let mut now = eval(w, &gate.cond) || (gate.latch && was);
        let r = (tiles(gate.tx), tiles(gate.ty), tiles(gate.tx + gate.w), tiles(gate.ty + gate.h));
        if was && !now && gate.mode == GateMode::Door {
            // Doors never close on someone.
            if w.bodies.iter().any(|b| b.alive && b.overlaps_rect(r)) {
                now = true;
            }
        }
        if now == was {
            continue;
        }
        let gate = &mut w.gates[g];
        gate.open = now;
        let idx = g as u8;
        let tile = match (gate.mode, now) {
            (GateMode::Door, true) => Tile::DoorOpen(idx),
            (GateMode::Door, false) => Tile::DoorClosed(idx),
            (GateMode::Bridge, true) => Tile::BridgeOn(idx),
            (GateMode::Bridge, false) => Tile::BridgeOff(idx),
        };
        let (tx, ty, gw, gh) = (gate.tx, gate.ty, gate.w, gate.h);
        for dy in 0..gh {
            for dx in 0..gw {
                w.grid.set(tx + dx, ty + dy, tile);
            }
        }
        w.emit(Ev::Gate(now), (tx * 16) + gw * 8, (ty * 16) + gh * 8);
    }
}

/// A pickup is used up: take it out of whoever is holding it.
fn consume(w: &mut World, i: usize) {
    if let Some(c) = w.bodies[i].carried_by {
        w.bodies[c as usize].carrying = None;
    }
    w.bodies[i].alive = false;
    w.bodies[i].carried_by = None;
}

pub fn contacts(w: &mut World) {
    // Pickups.
    for i in FIRST_ENTITY..w.bodies.len() {
        let Kind::Item(kind) = w.bodies[i].kind else { continue };
        if !w.bodies[i].alive {
            continue;
        }
        match kind {
            ItemKind::Shake => {
                if !w.heroes[URUK].downed && w.bodies[URUK].overlaps(&w.bodies[i]) {
                    consume(w, i);
                    let h = &mut w.heroes[URUK];
                    h.haste = 3;
                    h.crashed = false;
                    w.emit_at(Ev::Slurp, URUK);
                    w.say(URUK, "PRE-WORKOUT! GAINZ!", 70);
                }
            }
            ItemKind::Snack => {
                if !w.heroes[FELYNA].downed
                    && w.heroes[FELYNA].pips < PIP_MAX
                    && w.bodies[FELYNA].overlaps(&w.bodies[i])
                {
                    consume(w, i);
                    w.heroes[FELYNA].pips = PIP_MAX;
                    w.emit_at(Ev::Snack, FELYNA);
                    let v = w.rng.below(6) as u8;
                    w.emit_at(Ev::Belch(v), FELYNA);
                    w.say(FELYNA, "Mmm, bean burrito.", 60);
                    let (x, y) = (w.bodies[FELYNA].cx(), w.bodies[FELYNA].cy());
                    w.noise(x, y, 6);
                }
            }
            ItemKind::Coffee => {
                if !w.heroes[OTTO].downed && w.heroes[OTTO].pips < PIP_MAX && w.bodies[OTTO].overlaps(&w.bodies[i]) {
                    consume(w, i);
                    w.heroes[OTTO].pips = PIP_MAX;
                    w.emit_at(Ev::Coffee, OTTO);
                    w.say(OTTO, "Coffee. Battery at 100%.", 60);
                }
            }
            ItemKind::Food | ItemKind::Corpse => {}
        }
    }
    // Fountains, supplement stations and outlets.
    for s in 0..w.statics.len() {
        let r = static_rect(&w.statics[s]);
        let st = w.statics[s].clone();
        let h = if st.kind == StaticKind::Outlet { OTTO } else { URUK };
        if w.heroes[h].downed || !w.bodies[h].overlaps_rect(r) {
            continue;
        }
        match st.kind {
            StaticKind::Fountain => {
                if w.heroes[URUK].crashed || w.heroes[URUK].haste > 0 {
                    w.heroes[URUK].crashed = false;
                    w.heroes[URUK].haste = 0;
                    w.emit_at(Ev::Drink, URUK);
                    w.say(URUK, "Hydrate or diedrate.", 60);
                }
            }
            StaticKind::Station => {
                if !st.used && w.heroes[URUK].pips < PIP_MAX {
                    w.heroes[URUK].pips = PIP_MAX;
                    w.statics[s].used = true;
                    w.emit_at(Ev::Station, URUK);
                    w.say(URUK, "Swoll recharged!", 60);
                }
            }
            StaticKind::Outlet => {
                if !st.used && w.heroes[OTTO].pips < PIP_MAX {
                    w.heroes[OTTO].pips = PIP_MAX;
                    w.statics[s].used = true;
                    w.emit_at(Ev::Plug, OTTO);
                    w.say(OTTO, "Charging... 100%.", 60);
                }
            }
        }
    }
    // Thrown bodies hit targets and enemies.
    for i in 0..w.bodies.len() {
        let b = &w.bodies[i];
        let Some(f) = b.flight else { continue };
        if f.pushed || !b.alive || b.carried_by.is_some() || b.frozen {
            continue;
        }
        let r = b.rect();
        press_targets_in(w, r);
        let thrower = f.thrower.map(|t| t as usize);
        let victim = (FIRST_ENTITY..w.bodies.len()).find(|&j| {
            j != i && Some(j) != thrower && w.bodies[j].is_awake_enemy() && rects_overlap(w.bodies[j].rect(), r)
        });
        if let Some(j) = victim {
            let dir = w.bodies[i].vx.signum();
            w.hurt(j, 1, Some((dir * px(2), -px(2))));
            let b = &mut w.bodies[i];
            b.vx = -b.vx / 4;
            if let Some(f) = &mut b.flight {
                f.pushed = true;
            }
        }
    }
}
