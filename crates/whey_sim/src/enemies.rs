//! Gym Rats, globold archers, projectiles and gas clouds.

use crate::body::*;
use crate::fixed::*;
use crate::heroes::{OTTO, dist2, freeze_body};
use crate::physics::{ground_ahead, wall_ahead};
use crate::world::*;

pub const RAT_PATROL: i32 = 154;
pub const RAT_CHASE: i32 = 307;
pub const RAT_SIGHT: i32 = tiles(8);
pub const ARROW_SPEED: i32 = px(6);
/// Ticks an archer draws before firing; thrown targets get a hasty snap shot.
pub const ARCHER_DRAW: i32 = 20;
pub const ARCHER_SNAP_DRAW: i32 = 6;

const TRASH: [&str; 8] = [
    "Do you even lift, bro?",
    "Nice form... NOT!",
    "Skipped leg day, huh?",
    "This is MY squat rack!",
    "Get swole or go home!",
    "Rerack your weights, noob!",
    "U mad, bro? U swole, bro?",
    "Cardio? In THIS economy?",
];

pub fn wake(w: &mut World, i: usize) {
    let b = &mut w.bodies[i];
    if !b.asleep {
        return;
    }
    b.asleep = false;
    if let Kind::Rat(ai) = &mut b.kind {
        ai.state = RatState::Groggy(30);
    }
    w.emit_at(Ev::Wake(i as u16), i);
    w.say(i, "Huh?!", 40);
}

pub fn put_to_sleep(w: &mut World, i: usize) {
    let b = &mut w.bodies[i];
    if b.asleep || b.is_armored() || !b.alive || b.frozen {
        return;
    }
    b.asleep = true;
    b.vx = 0;
    if let Kind::Rat(ai) = &mut b.kind {
        ai.state = RatState::Patrol;
        ai.target = None;
    }
    if let Kind::Archer(ai) = &mut b.kind {
        ai.draw = 0;
    }
    w.emit_at(Ev::Sleep(i as u16), i);
}

/// "Killing" an enemy only knocks it out: it falls asleep with its hp back, so Uruk can carry
/// and throw it like any sleeper, and noise wakes it up again like any sleeper.
pub fn knock_out(w: &mut World, i: usize) {
    let b = &mut w.bodies[i];
    b.hp = b.max_hp;
    b.stun = 0;
    put_to_sleep(w, i);
    w.say(i, "@_@ ...zzz", 60);
}

fn hero_target_ok(w: &World, j: usize) -> bool {
    j < 4 && w.bodies[j].alive && !w.heroes[j].downed && !w.bodies[j].frozen
}

pub fn update(w: &mut World) {
    for i in FIRST_ENTITY..w.bodies.len() {
        let b = &w.bodies[i];
        if !b.alive || b.frozen || b.carried_by.is_some() {
            continue;
        }
        match b.kind {
            Kind::Rat(_) => {
                rat(w, i);
                if w.bodies[i].is_chained() {
                    w.bodies[i].vx = 0;
                }
            }
            Kind::Archer(_) => archer(w, i),
            Kind::Logan(_) => crate::logan::update(w, i),
            Kind::Brody(_) => crate::brody::update(w, i),
            Kind::Crate(_) if w.heroes[crate::heroes::ANDEAD].hooked == Some(i as u16) => {}
            Kind::Dummy(_) | Kind::Plate | Kind::Crate(_) if w.bodies[i].grounded && w.bodies[i].flight.is_none() => {
                let b = &mut w.bodies[i];
                b.vx = approach(b.vx, 0, 48);
            }
            _ => {}
        }
    }
    crate::swarm::update(w);
    crate::spotters::update(w);
    crate::squeak::update(w);
}

fn rat_ai(w: &mut World, i: usize) -> &mut RatAi {
    match &mut w.bodies[i].kind {
        Kind::Rat(ai) => ai,
        _ => unreachable!(),
    }
}

fn rat_sees(w: &World, i: usize) -> Option<usize> {
    let r = &w.bodies[i];
    let mut best: Option<(i32, usize)> = None;
    for j in 0..4 {
        if !hero_target_ok(w, j) || w.bodies[j].carried_by.is_some() {
            continue;
        }
        let h = &w.bodies[j];
        let dx = (h.cx() - r.cx()).abs();
        if dx > RAT_SIGHT || (h.bottom() - r.bottom()).abs() > px(24) {
            continue;
        }
        if !w.los(r.cx(), r.y + px(4), h.cx(), h.cy()) {
            continue;
        }
        if best.is_none_or(|(d, _)| dx < d) {
            best = Some((dx, j));
        }
    }
    best.map(|(_, j)| j)
}

fn rat(w: &mut World, i: usize) {
    if w.bodies[i].asleep {
        if w.bodies[i].flight.is_none() {
            w.bodies[i].vx = approach(w.bodies[i].vx, 0, 48);
        }
        return;
    }
    if w.bodies[i].flight.is_some() || w.bodies[i].stun > 0 {
        if w.bodies[i].grounded {
            w.bodies[i].vx = approach(w.bodies[i].vx, 0, 32);
        }
        return;
    }
    {
        let ai = rat_ai(w, i);
        ai.cooldown = (ai.cooldown - 1).max(0);
    }
    let state = rat_ai(w, i).state;
    match state {
        RatState::Groggy(t) => {
            w.bodies[i].vx = 0;
            rat_ai(w, i).state = if t <= 1 { RatState::Patrol } else { RatState::Groggy(t - 1) };
        }
        RatState::Patrol => {
            if let Some(j) = rat_sees(w, i) {
                let ai = rat_ai(w, i);
                ai.state = RatState::Chase;
                ai.target = Some(j as u16);
                let line = TRASH[w.rng.below(TRASH.len() as u32) as usize];
                w.say(i, line, 90);
                w.emit_at(Ev::TrashTalk, i);
                return;
            }
            let f = w.bodies[i].facing;
            // Stranded on a one-tile perch (say, thrown onto a mirror top): hop off the way it's
            // facing rather than pacing up there forever.
            let stranded = on_perch(w, i);
            if w.bodies[i].grounded && !stranded && (!ground_ahead(w, i, f) || wall_ahead(w, i, f)) {
                w.bodies[i].facing = -f;
                w.bodies[i].vx = 0;
            } else {
                w.bodies[i].vx = f * RAT_PATROL;
            }
        }
        RatState::Chase => {
            let t = rat_ai(w, i).target.map(|t| t as usize);
            let valid = t.is_some_and(|t| {
                hero_target_ok(w, t)
                    && (w.bodies[t].cx() - w.bodies[i].cx()).abs() <= RAT_SIGHT + tiles(2)
                    && (w.bodies[t].bottom() - w.bodies[i].bottom()).abs() <= px(40)
            });
            let Some(t) = t.filter(|_| valid) else {
                let ai = rat_ai(w, i);
                ai.state = RatState::Patrol;
                ai.target = None;
                return;
            };
            let (r, h) = (&w.bodies[i], &w.bodies[t]);
            let dx = h.cx() - r.cx();
            let dir = if dx == 0 { r.facing } else { dx.signum() };
            let gap = dx.abs() - (r.w + h.w) * SUB / 2;
            let dy = (h.cy() - r.cy()).abs();
            w.bodies[i].facing = dir;
            if gap <= px(4) && dy <= px(20) {
                w.bodies[i].vx = 0;
                if rat_ai(w, i).cooldown == 0 {
                    rat_ai(w, i).state = RatState::Windup(20);
                }
                return;
            }
            if w.bodies[i].grounded && (!ground_ahead(w, i, dir) || wall_ahead(w, i, dir)) {
                w.bodies[i].vx = 0;
            } else {
                w.bodies[i].vx = approach(w.bodies[i].vx, dir * RAT_CHASE, 48);
            }
        }
        RatState::Windup(t) => {
            w.bodies[i].vx = 0;
            if t > 1 {
                rat_ai(w, i).state = RatState::Windup(t - 1);
                return;
            }
            let ai = rat_ai(w, i);
            ai.state = RatState::Chase;
            ai.cooldown = 60;
            let r = &w.bodies[i];
            let f = r.facing;
            let hit = if f > 0 {
                (r.cx(), r.y, r.right() + px(10), r.bottom())
            } else {
                (r.x - px(10), r.y, r.cx(), r.bottom())
            };
            w.emit_at(Ev::Smash, i);
            for j in 0..4 {
                if hero_target_ok(w, j) && w.bodies[j].overlaps_rect(hit) {
                    w.hurt(j, 1, Some((f * pxf(40), -pxf(40))));
                }
            }
        }
    }
}

/// Standing on a run of ground only one tile wide, with nowhere to pace.
fn on_perch(w: &World, i: usize) -> bool {
    let b = &w.bodies[i];
    let ty = to_tile(b.bottom() + px(2));
    let (l, r) = (to_tile(b.x), to_tile(b.right() - 1));
    let ground = |tx: i32| {
        let t = w.grid.get(tx, ty);
        t.blocks(false) || t.is_platform_top()
    };
    b.grounded
        && matches!(b.support, crate::body::Support::Tile(..))
        && (l - 1..=r + 1).filter(|&tx| ground(tx)).count() == 1
}

fn archer_ai(w: &mut World, i: usize) -> &mut ArcherAi {
    match &mut w.bodies[i].kind {
        Kind::Archer(ai) => ai,
        _ => unreachable!(),
    }
}

/// Things archers shoot at: heroes, familiars and anything flying through the air
/// (thrown things first). Bodies being carried are shielded by their carrier.
fn archer_target(w: &World, i: usize) -> Option<usize> {
    let a = &w.bodies[i];
    let Kind::Archer(ai) = &a.kind else { return None };
    let (ex, ey) = (a.cx(), a.y + px(4));
    let mut best: Option<(i64, usize)> = None;
    for j in 0..w.bodies.len() {
        let b = &w.bodies[j];
        if !b.alive || b.frozen || j == i || b.carried_by.is_some() {
            continue;
        }
        let ok = if j < 4 {
            !w.heroes[j].downed
        } else {
            b.is_familiar() || (b.flight.is_some_and(|f| !f.pushed) && !b.is_enemy())
        };
        if !ok || !point_in(ai.watch, b.cx(), b.cy()) {
            continue;
        }
        if !w.los(ex, ey, b.cx(), b.cy()) {
            continue;
        }
        // Thrown things are the juiciest targets.
        let thrown = b.flight.is_some_and(|f| !f.pushed);
        let d = dist2(ex, ey, b.cx(), b.cy()) + if thrown { 0 } else { 1 << 40 };
        if best.is_none_or(|(bd, _)| d < bd) {
            best = Some((d, j));
        }
    }
    best.map(|(_, j)| j)
}

fn archer(w: &mut World, i: usize) {
    if w.bodies[i].asleep {
        return;
    }
    let target = archer_target(w, i);
    let snap = target.is_some_and(|t| w.bodies[t].flight.is_some());
    let ai = archer_ai(w, i);
    ai.cooldown = (ai.cooldown - 1).max(0);
    if ai.draw > 0 {
        // Something was just thrown: abandon the slow aimed shot for a snap shot at it.
        if snap && ai.draw > ARCHER_SNAP_DRAW {
            ai.draw = ARCHER_SNAP_DRAW;
            ai.target = target.map(|t| t as u16);
        }
        ai.draw -= 1;
        if ai.draw == 0 {
            ai.cooldown = 70;
            let t = target.or(ai.target.map(|t| t as usize));
            if let Some(t) = t {
                fire_arrow(w, i, t);
            }
        }
        return;
    }
    // A freshly thrown target gets a snap shot even while reloading.
    let fresh_snap = snap && ai.target.map(|t| t as usize) != target;
    if (ai.cooldown == 0 || fresh_snap)
        && let Some(t) = target
    {
        ai.draw = if snap { ARCHER_SNAP_DRAW } else { ARCHER_DRAW };
        ai.target = Some(t as u16);
        let dir = (w.bodies[t].cx() - w.bodies[i].cx()).signum();
        if dir != 0 {
            w.bodies[i].facing = dir;
        }
    }
}

fn fire_arrow(w: &mut World, i: usize, t: usize) {
    let a = &w.bodies[i];
    let (x, y) = (a.cx() + a.facing * px(6), a.y + px(5));
    let (tx, ty) = lead(w, Target::Body(t as u16), x, y).unwrap_or((w.bodies[t].cx(), w.bodies[t].cy()));
    let (vx, vy) = aim_vec(x, y, tx, ty, ARROW_SPEED);
    let id = w.alloc_id();
    w.projectiles.push(Projectile {
        id,
        kind: ProjKind::Arrow,
        x,
        y,
        vx,
        vy,
        life: 120,
        target: Some(Target::Body(t as u16)),
        button: None,
        owner: i as u16,
        frozen: false,
        alive: true,
    });
    w.emit(Ev::ArrowShot, to_px(x), to_px(y));
}

fn aim_vec(x: i32, y: i32, tx: i32, ty: i32, speed: i32) -> (i32, i32) {
    let (dx, dy) = ((tx - x) as i64, (ty - y) as i64);
    let d = isqrt(dx * dx + dy * dy).max(1);
    ((dx * speed as i64 / d) as i32, (dy * speed as i64 / d) as i32)
}

pub fn projectiles(w: &mut World) {
    for k in 0..w.projectiles.len() {
        if !w.projectiles[k].alive || w.projectiles[k].frozen {
            continue;
        }
        let p = w.projectiles[k].clone();
        match p.kind {
            ProjKind::Arrow => arrow(w, k),
            ProjKind::Dart => dart(w, k),
            ProjKind::Chalk => chalk(w, k),
        }
        let p = &mut w.projectiles[k];
        p.life -= 1;
        if p.life <= 0 {
            p.alive = false;
        }
    }
    // Arrow frozen by Otto stays as long as it's frozen; dead projectiles go.
    let frozen_id = match w.heroes[OTTO].frozen {
        Some(Target::Arrow(id)) => Some(id),
        _ => None,
    };
    w.projectiles.retain(|p| p.alive || Some(p.id) == frozen_id && p.frozen);
    if let Some(id) = frozen_id
        && !w.projectiles.iter().any(|p| p.id == id)
    {
        w.heroes[OTTO].frozen = None;
    }
}

fn target_pos(w: &World, t: Target) -> Option<(i32, i32)> {
    match t {
        Target::Body(j) => {
            let b = &w.bodies[j as usize];
            (b.alive && !(j < 4 && w.heroes[j as usize].downed)).then(|| (b.cx(), b.cy()))
        }
        Target::Arrow(id) => w.projectiles.iter().find(|p| p.id == id).map(|p| (p.x, p.y)),
    }
}

/// Where an arrow from `(x, y)` should aim to intercept a moving target.
fn lead(w: &World, t: Target, x: i32, y: i32) -> Option<(i32, i32)> {
    let (tx, ty) = target_pos(w, t)?;
    let (vx, vy) = match t {
        Target::Body(j) => (w.bodies[j as usize].vx, w.bodies[j as usize].vy),
        Target::Arrow(_) => (0, 0),
    };
    let d = isqrt(dist2(x, y, tx, ty));
    let eta = (d / ARROW_SPEED as i64).min(30) as i32;
    Some((tx + vx * eta, ty + vy * eta))
}

fn step_proj(w: &mut World, k: usize) -> bool {
    let p = &mut w.projectiles[k];
    p.x += p.vx;
    p.y += p.vy;
    let (x, y) = (p.x, p.y);
    if w.grid.get(to_tile(x), to_tile(y)).blocks_projectile() {
        w.projectiles[k].alive = false;
        w.emit(Ev::Fizzle, to_px(x), to_px(y));
        return false;
    }
    true
}

fn arrow(w: &mut World, k: usize) {
    let (px0, py0) = (w.projectiles[k].x, w.projectiles[k].y);
    if let Some(t) = w.projectiles[k].target
        && let Some((tx, ty)) = lead(w, t, px0, py0)
    {
        let p = &w.projectiles[k];
        let (dvx, dvy) = aim_vec(p.x, p.y, tx, ty, ARROW_SPEED);
        // Arrows after something thrown chase it hard: the archer never misses a fastball.
        let thrown = matches!(t, Target::Body(j) if w.bodies[j as usize].flight.is_some_and(|f| !f.pushed));
        let (dvx, dvy) = if thrown {
            let (bx, by) = target_pos(w, t).unwrap_or((tx, ty));
            aim_vec(p.x, p.y, bx, by, ARROW_SPEED)
        } else {
            (dvx, dvy)
        };
        let k6 = if thrown { 2 } else { 6 };
        let p = &mut w.projectiles[k];
        p.vx += (dvx - p.vx) / k6;
        p.vy += (dvy - p.vy) / k6;
    }
    if !step_proj(w, k) {
        return;
    }
    let r = w.projectiles[k].rect();
    let owner = w.projectiles[k].owner as usize;
    let dir = w.projectiles[k].vx.signum();
    for j in 0..w.bodies.len() {
        let b = &w.bodies[j];
        if j == owner || !b.alive || b.frozen || b.is_enemy() || !b.overlaps_rect(r) {
            continue;
        }
        if j < 4 && w.heroes[j].downed {
            continue;
        }
        w.projectiles[k].alive = false;
        let (x, y) = (to_px(w.projectiles[k].x), to_px(w.projectiles[k].y));
        if w.bodies[j].bubble {
            w.pop_bubble(j);
            return;
        }
        w.emit(Ev::Hit(j as u16), x, y);
        let flying = w.bodies[j].flight.is_some();
        // Knocked out of the air: reversed against the direction of travel.
        let back = if w.bodies[j].vx != 0 { -w.bodies[j].vx.signum() } else { dir };
        // Arrows don't down a hero: they knock them flying, off the ledge or back toward the start.
        if j < 4 {
            w.knock_hero(j, (dir * px(3), -px(3)));
        } else if j == crate::body::JIMOTHY {
            w.knock_jimothy((dir * px(3), -px(3)));
        } else if w.bodies[j].is_familiar() {
            w.hurt(j, 1, None);
        }
        if flying && w.bodies[j].alive {
            let b = &mut w.bodies[j];
            b.vx = back * px(2);
            b.vy = b.vy.max(-px(1));
            if let Some(f) = &mut b.flight {
                f.pushed = true;
            }
        }
        return;
    }
    crate::mechs::press_targets_in(w, r, crate::room::Hit::Arrow);
}

fn dart(w: &mut World, k: usize) {
    let p = w.projectiles[k].clone();
    let goal = if let Some(t) = p.target {
        target_pos(w, t)
    } else {
        p.button.map(|b| {
            let btn = &w.buttons[b as usize];
            (tiles(btn.tx) + px(8), tiles(btn.ty) + px(8))
        })
    };
    let Some((tx, ty)) = goal else {
        w.projectiles[k].alive = false;
        w.emit(Ev::Fizzle, to_px(p.x), to_px(p.y));
        return;
    };
    let (dvx, dvy) = aim_vec(p.x, p.y, tx, ty, px(4));
    let pm = &mut w.projectiles[k];
    pm.vx += (dvx - pm.vx) / 3;
    pm.vy += (dvy - pm.vy) / 3;
    pm.x += pm.vx;
    pm.y += pm.vy;
    if dist2(pm.x, pm.y, tx, ty) <= (px(7) as i64).pow(2) {
        pm.alive = false;
        if let Some(Target::Body(j)) = p.target {
            w.hurt(j as usize, 1, None);
        } else if let Some(b) = p.button {
            crate::mechs::press_target(w, b as usize, crate::room::Hit::Dart);
        }
    }
}

fn chalk(w: &mut World, k: usize) {
    if !step_proj(w, k) {
        return;
    }
    let r = w.projectiles[k].rect();
    for j in FIRST_ENTITY..w.bodies.len() {
        let b = &w.bodies[j];
        if b.alive && (b.is_enemy() || b.is_dummy()) && b.overlaps_rect(r) {
            w.projectiles[k].alive = false;
            let dir = w.projectiles[k].vx.signum();
            // A Chalk Bullet knocks a rat out in one shot.
            if !w.hurt(j, 2, Some((dir * px(1), -px(1)))) && matches!(w.bodies[j].kind, Kind::Squeak(_)) {
                crate::squeak::chalked(w, j);
            }
            return;
        }
    }
    if crate::mechs::press_targets_in(w, r, crate::room::Hit::Chalk) {
        w.projectiles[k].alive = false;
    }
}

pub fn clouds(w: &mut World) {
    for c in &mut w.clouds {
        c.ttl -= 1;
    }
    w.clouds.retain(|c| c.ttl > 0);
    for ci in 0..w.clouds.len() {
        let r = w.clouds[ci].rect();
        for j in FIRST_ENTITY..w.bodies.len() {
            let b = &w.bodies[j];
            // Skeletons have no lungs.
            if b.is_enemy() && b.alive && !b.asleep && !b.frozen && !b.is_skeleton() && b.overlaps_rect(r) {
                if matches!(w.bodies[j].kind, Kind::Logan(_)) {
                    crate::logan::gas(w, j);
                    continue;
                }
                if crate::spotters::gas(w, j) {
                    continue;
                }
                put_to_sleep(w, j);
                w.say(j, "Zzz...", 60);
            }
        }
    }
}

/// Ignited sleeping gas.
pub fn explode(w: &mut World, x: i32, y: i32) {
    w.emit(Ev::Explode, to_px(x), to_px(y));
    let r = px(40);
    for ty in to_tile(y - r)..=to_tile(y + r) {
        for tx in to_tile(x - r)..=to_tile(x + r) {
            let (cx, cy) = (tiles(tx) + px(8), tiles(ty) + px(8));
            if dist2(x, y, cx, cy) <= (r as i64 + px(8) as i64).pow(2)
                && w.grid.get(tx, ty) == crate::tiles::Tile::Cracked
            {
                w.break_tile(tx, ty);
            }
        }
    }
    for j in 0..w.bodies.len() {
        let b = &w.bodies[j];
        if !b.alive || dist2(x, y, b.cx(), b.cy()) > (r as i64).pow(2) {
            continue;
        }
        let dir = (b.cx() - x).signum();
        // A blast throws heroes around but doesn't down them.
        if j < 4 {
            w.knock_hero(j, (dir * px(3), -px(3)));
        } else {
            w.hurt(j, 2, Some((dir * px(3), -px(3))));
        }
    }
    w.noise(x, y, 10);
}

#[allow(dead_code)]
pub fn freeze(w: &mut World, j: usize) {
    freeze_body(w, j);
}
