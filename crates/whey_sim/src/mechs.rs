//! Levers, buttons, scales, gates and pickups.

use crate::body::*;
use crate::fixed::*;
use crate::heroes::{ANDEAD, FELYNA, OTTO, URUK};
use crate::room::{Cond, GateMode, Hit, lb10};
use crate::tiles::Tile;
use crate::world::*;

pub const TARGET_TIME: i32 = 180;

fn tile_rect(tx: i32, ty: i32) -> (i32, i32, i32, i32) {
    (tiles(tx), tiles(ty), tiles(tx + 1), tiles(ty + 1))
}

pub fn static_rect(s: &Static) -> (i32, i32, i32, i32) {
    (tiles(s.tx), tiles(s.ty - 1), tiles(s.tx + 1), tiles(s.ty + 1))
}

/// Press a target button (hit by a projectile, thrown body, belch or Clippy), if it takes that
/// kind of hit.
pub fn press_target(w: &mut World, b: usize, hit: Hit) {
    if !w.buttons[b].accepts(hit) {
        return;
    }
    let was = w.buttons[b].pressed;
    w.buttons[b].pressed = true;
    w.buttons[b].timer = TARGET_TIME;
    if !was {
        let (tx, ty) = (w.buttons[b].tx, w.buttons[b].ty);
        w.emit(Ev::Button(true), tx * 16 + 8, ty * 16 + 8);
    }
}

/// Press every target button overlapping `r` (sub-pixels). Returns true if any.
pub fn press_targets_in(w: &mut World, r: (i32, i32, i32, i32), hit: Hit) -> bool {
    let hits: Vec<usize> = (0..w.buttons.len())
        .filter(|&b| w.buttons[b].accepts(hit) && rects_overlap(tile_rect(w.buttons[b].tx, w.buttons[b].ty), r))
        .collect();
    for &b in &hits {
        press_target(w, b, hit);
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
        Cond::Down(id) => {
            w.bodies.iter().any(|b| matches!(&b.kind, Kind::Dummy(d) if &d.id == id && d.down))
                || crate::squeak::down(w, id)
        }
        Cond::Fused => w.fused,
        Cond::Signed => crate::waiver::signed(w),
    }
}

/// The tile a gate's cells show.
pub fn gate_tile(mode: GateMode, open: bool, idx: u8) -> Tile {
    match (mode, open) {
        (GateMode::Door, true) => Tile::DoorOpen(idx),
        (GateMode::Door, false) => Tile::DoorClosed(idx),
        (GateMode::Bridge, true) => Tile::BridgeOn(idx),
        (GateMode::Bridge, false) => Tile::BridgeOff(idx),
        (GateMode::Ladder, true) => Tile::Ladder,
        (GateMode::Ladder, false) => Tile::Empty,
        (GateMode::Mirror, true) => Tile::Mirror,
        (GateMode::Mirror, false) => Tile::Empty,
        (GateMode::Salt, true) => Tile::Empty,
        (GateMode::Salt, false) => Tile::Salt,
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
            let load = crate::logan::lift_load(w, b).unwrap_or_else(|| standing_on(w, tx, tx + 1, ty + 1, |_| true));
            w.buttons[b].load = load;
            load >= w.buttons[b].threshold || (w.buttons[b].latch && was)
        };
        w.buttons[b].pressed = now;
        if now != was {
            w.emit(Ev::Button(now), tx * 16 + 8, ty * 16 + 8);
        }
    }
    bonkers(w);
    hung(w);
    // Scales.
    for s in 0..w.scales.len() {
        let (tx, ty, wd) = (w.scales[s].tx, w.scales[s].ty, w.scales[s].width);
        let idx = s as u8;
        w.scales[s].reading = standing_on(w, tx, tx + wd, ty, |t| t == Tile::Scale(idx));
    }
    // Lights (for good, once they're on).
    if !w.lights_on && w.lights.as_ref().is_some_and(|c| eval(w, c)) {
        w.lights_on = true;
        w.emit(Ev::Lights, w.grid.w * 8, w.grid.h * 8);
    }
    // Gates.
    for g in 0..w.gates.len() {
        let gate = &w.gates[g];
        let was = gate.open;
        let mut now = eval(w, &gate.cond) || (gate.latch && was);
        let r = (tiles(gate.tx), tiles(gate.ty), tiles(gate.tx + gate.w), tiles(gate.ty + gate.h));
        let someone = || w.bodies.iter().any(|b| b.alive && b.overlaps_rect(r));
        if was && !now && gate.mode == GateMode::Door && someone() {
            // Doors never close on someone.
            now = true;
        }
        if !was && now && gate.mode == GateMode::Mirror && someone() {
            // Nor do mirrors roll in on them.
            now = false;
        }
        if now == was {
            continue;
        }
        let gate = &mut w.gates[g];
        gate.open = now;
        let tile = gate_tile(gate.mode, now, g as u8);
        let (tx, ty, gw, gh) = (gate.tx, gate.ty, gate.w, gate.h);
        for dy in 0..gh {
            for dx in 0..gw {
                w.grid.set(tx + dx, ty + dy, tile);
            }
        }
        w.emit(Ev::Gate(now), (tx * 16) + gw * 8, (ty * 16) + gh * 8);
    }
}

/// DOD's sparring dummy bonks whoever is on its plate the moment the plate goes down. It doesn't
/// swing again until the plate comes back up, so a downed hero lying there stays safe.
fn bonkers(w: &mut World) {
    for k in 0..w.bonkers.len() {
        w.bonkers[k].swing = (w.bonkers[k].swing - 1).max(0);
        let Some(bi) = w.buttons.iter().position(|b| b.id == w.bonkers[k].button) else { continue };
        let pressed = w.buttons[bi].pressed;
        let was = std::mem::replace(&mut w.bonkers[k].was, pressed);
        if !pressed || was {
            continue;
        }
        let (tx, ty) = (w.buttons[bi].tx, w.buttons[bi].ty);
        w.bonkers[k].swing = 30;
        w.emit(Ev::Bonk, tx * 16 + 8, ty * 16);
        let r = (tiles(tx), tiles(ty - 1), tiles(tx + 1), tiles(ty + 1));
        for h in (0..4).chain([JIMOTHY]) {
            let b = &w.bodies[h];
            // No knockback: whoever it downs stays on the plate, still weighing it down.
            if b.alive && b.carried_by.is_none() && b.overlaps_rect(r) {
                w.hurt(h, 1, None);
            }
        }
    }
}

/// A hung dummy drops once its rope has burned away.
fn hung(w: &mut World) {
    for i in FIRST_ENTITY..w.bodies.len() {
        let Kind::Dummy(d) = &w.bodies[i].kind else { continue };
        let Some((tx, ty)) = d.hang else { continue };
        if w.grid.get(tx, ty) == Tile::Rope {
            continue;
        }
        if let Kind::Dummy(d) = &mut w.bodies[i].kind {
            d.hang = None;
        }
        w.bodies[i].fly = false;
    }
}

/// What a hero says, and which sound plays, when a refill charges them.
fn charged(w: &mut World, h: usize, item: Refill) {
    match h {
        URUK => {
            w.emit_at(Ev::Station, URUK);
            let line = match item {
                Refill::Station => "Swoll recharged!",
                Refill::Proffee => "PROFFEE! Gainz AND caffeine!",
                Refill::GainzBar => "Twenty grams of protein! Ask me how!",
                _ => "CHEAT DAY! Swoll recharged!",
            };
            w.say(URUK, line, 60);
        }
        ANDEAD => {
            w.emit_at(Ev::Chomp, ANDEAD);
            let line = match item {
                Refill::Drumstick => "NOM. RAGE!",
                Refill::Burrito => "BURRITO. RAGE!",
                Refill::GainzBar => "CRUNCH. RAGE!",
                _ => "FEAST. RAGE!",
            };
            w.say(ANDEAD, line, 60);
        }
        FELYNA => {
            // Everything she eats comes back up as a belch.
            w.emit_at(Ev::Snack, FELYNA);
            let v = w.rng.below(6) as u8;
            w.emit_at(Ev::Belch(v), FELYNA);
            let line = match item {
                Refill::Beans => "Mmm, beans.",
                Refill::Burrito => "Mmm, bean burrito.",
                Refill::Cola => "*fizz* ...BUUURP.",
                _ => "Cheat day! *BURP*",
            };
            w.say(FELYNA, line, 60);
            let (x, y) = (w.bodies[FELYNA].cx(), w.bodies[FELYNA].cy());
            w.noise(x, y, 6);
        }
        _ => {
            let (ev, line) = match item {
                Refill::Outlet => (Ev::Plug, "Charging... 100%."),
                Refill::Proffee => (Ev::Coffee, "Proffee. Battery at 100%."),
                Refill::Cola => (Ev::Coffee, "Gassy Cola. Battery at 100%."),
                _ => (Ev::Coffee, "Cheat day. Battery at 100%."),
            };
            w.emit_at(ev, OTTO);
            w.say(OTTO, line, 60);
        }
    }
}

pub fn contacts(w: &mut World) {
    // Refills, the fountain and the pre-workout dispenser. None of them ever run out.
    for s in 0..w.statics.len() {
        let r = static_rect(&w.statics[s]);
        match w.statics[s].kind {
            StaticKind::Refill(item) => {
                // Uruk can't spot himself: hauled (or dropped) onto one of his refills, he gets up.
                if item.charges(URUK)
                    && w.heroes[URUK].downed
                    && !w.bodies[URUK].frozen
                    && w.bodies[URUK].overlaps_rect(r)
                {
                    crate::heroes::revive(w, URUK);
                    w.emit_at(Ev::Revive(URUK as u16), URUK);
                    w.say(URUK, "PROTEIN! I LIVE! ...thanks, buddy.", 90);
                }
                for &h in item.heroes() {
                    if !w.heroes[h].downed && w.heroes[h].pips < PIP_MAX && w.bodies[h].overlaps_rect(r) {
                        w.heroes[h].pips = PIP_MAX;
                        charged(w, h, item);
                    }
                }
            }
            StaticKind::Fountain => {
                let u = &w.heroes[URUK];
                if !u.downed && (u.crashed || u.haste > 0) && w.bodies[URUK].overlaps_rect(r) {
                    w.heroes[URUK].crashed = false;
                    w.heroes[URUK].haste = 0;
                    w.emit_at(Ev::Drink, URUK);
                    w.say(URUK, "Hydrate or diedrate.", 60);
                }
            }
            StaticKind::Shake => {
                let u = &w.heroes[URUK];
                if !u.downed && u.haste == 0 && !u.crashed && w.bodies[URUK].overlaps_rect(r) {
                    w.heroes[URUK].haste = 3;
                    w.emit_at(Ev::Slurp, URUK);
                    w.say(URUK, "PRE-WORKOUT! GAINZ!", 70);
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
        press_targets_in(w, r, Hit::Body);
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
