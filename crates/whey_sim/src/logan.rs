//! Logan the Broserker (1-B2). Chained to a post in the middle of his squat cage, he hurls 45 lb
//! plates in slow, telegraphed arcs at the nearest hero in his zone. Freeze Panes stops a plate
//! mid-air (a step up to the gallery); a gym mirror rolled in front of him makes him hurl at his
//! own reflection, and the plates bounce onto a counterweight lift. At 180 lb the lift springs
//! his chain: he charges. An MLM Pitch stops him to listen, sleeping gas only works while he
//! listens, and only a napping Logan lets anyone SMASH the cage lock.

use serde::Serialize;

use crate::body::*;
use crate::fixed::*;
use crate::heroes::{self, ANDEAD, PITCH_RANGE, URUK};
use crate::physics::{self, MAX_FALL};
use crate::room::{Cond, GateMode};
use crate::tiles::Tile;
use crate::world::*;

/// The "!" telegraph before every hurl at a hero: two whole seconds, long enough to walk across
/// his cage before the plate leaves his hands.
pub const WINDUP: i32 = 120;
pub const COOLDOWN: i32 = 108;
/// Hurls at his reflection come quicker: he really wants to win that one.
pub const MIRROR_WINDUP: i32 = 60;
pub const MIRROR_COOLDOWN: i32 = 30;
pub const CHARGE_WINDUP: i32 = 45;
pub const CHARGE_SPEED: i32 = pxf(20);
pub const RECOVER: i32 = 60;
/// Plates fly in slow, floaty arcs (a quarter of normal gravity).
pub const PLATE_G: i32 = 16;
/// How high above the higher end an arc peaks.
pub const ARC: i32 = px(10);
/// A loose plate lying around this long goes back on his rack.
pub const REST: i32 = 150;
/// How long he keeps listening after the pitch stops.
pub const LISTEN: i32 = 300;
/// The plates on his rack.
pub const POOL: usize = 8;
/// Andead, bounced off Logan's chest, needs a moment.
pub const BOUNCE_CALM: i32 = 240;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum LoganState {
    Idle,
    /// Plate overhead, about to hurl.
    Windup(i32),
    Cooldown(i32),
    /// Unchained: pawing the floor before a charge.
    ChargeWindup(i32),
    /// Charging in this direction.
    Charging(i32),
    Recover(i32),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct LoganAi {
    pub state: LoganState,
    pub chained: bool,
    /// The chain post: centre x and floor y, sub-pixels.
    pub post: (i32, i32),
    /// Where he throws and charges (sub-pixel rect).
    pub zone: (i32, i32, i32, i32),
    /// The counterweight lift (a button id) that springs his chain.
    pub lift: String,
    /// The cage lock (a heavy lever id) he won't let anyone open while he's awake.
    pub lock: String,
    /// His rack of 45s (body indices), with how long each has lain loose and whether it bounced
    /// off his reflection (only those count on the lift).
    pub pool: Vec<u16>,
    pub rest: Vec<i32>,
    pub bounced: Vec<bool>,
    /// The throw's aim point, or where the charge was aimed (sub-pixels).
    pub aim: (i32, i32),
    pub target: Option<u16>,
    /// Listening to an MLM pitch: stunned, and gas will get him.
    pub listen: i32,
    /// Gassed to sleep (shrunk to his napping size).
    pub dozing: bool,
    pub lock_was: bool,
}

enum Aim {
    Mirror(usize),
    Hero(usize),
}

fn ai(w: &World, i: usize) -> &LoganAi {
    match &w.bodies[i].kind {
        Kind::Logan(ai) => ai,
        _ => unreachable!(),
    }
}

fn ai_mut(w: &mut World, i: usize) -> &mut LoganAi {
    match &mut w.bodies[i].kind {
        Kind::Logan(ai) => ai,
        _ => unreachable!(),
    }
}

pub fn spawn(w: &mut World, tx: i32, ty: i32, lift: &str, lock: &str, zone: (i32, i32, i32, i32)) {
    let (zx, zy, zw, zh) = zone;
    let ai = LoganAi {
        state: LoganState::Idle,
        chained: true,
        post: (0, 0),
        zone: (tiles(zx), tiles(zy), tiles(zx + zw), tiles(zy + zh)),
        lift: lift.to_string(),
        lock: lock.to_string(),
        pool: Vec::new(),
        rest: vec![0; POOL],
        bounced: vec![false; POOL],
        aim: (0, 0),
        target: None,
        listen: 0,
        dozing: false,
        lock_was: false,
    };
    let mut b = Body::new(Kind::Logan(ai), 24, 32, 99, 3000);
    b.place_on_tile(tx, ty);
    b.facing = -1;
    let post = (b.cx(), b.bottom());
    let me = w.bodies.len();
    w.bodies.push(b);
    let mut pool = Vec::new();
    for _ in 0..POOL {
        let mut p = Body::new(Kind::Plate, 14, 14, 1, 450);
        p.alive = false;
        p.x = -tiles(40);
        p.y = -tiles(40);
        p.spawn = (p.x, p.y);
        pool.push(w.bodies.len() as u16);
        w.bodies.push(p);
    }
    let ai = ai_mut(w, me);
    ai.post = post;
    ai.pool = pool;
}

/// Say a line unless he's already saying it.
fn shout(w: &mut World, i: usize, text: &str, ttl: i32) {
    if !w.speech.iter().any(|s| s.body as usize == i && s.text == text) {
        w.say(i, text, ttl);
    }
}

pub fn update(w: &mut World, i: usize) {
    w.bodies[i].stun = 0;
    plates(w, i);
    plate_hits(w, i);
    reroll(w);
    lock_guard(w, i);
    brace_guard(w, i);
    if ai(w, i).dozing && !w.bodies[i].asleep {
        // Woken up: back on his feet and furious.
        w.bodies[i].resize_feet(24, 32);
        let a = ai_mut(w, i);
        a.dozing = false;
        a.state = LoganState::Recover(RECOVER);
        w.say(i, "WHO SKIPPED LEG DAY?!", 60);
    }
    if w.bodies[i].asleep {
        w.bodies[i].vx = 0;
        return;
    }
    if ai(w, i).chained && w.buttons.iter().any(|b| b.id == ai(w, i).lift && b.pressed) {
        snap(w, i);
    }
    pitch(w, i);
    if ai(w, i).listen > 0 {
        let a = ai_mut(w, i);
        a.listen -= 1;
        a.state = LoganState::Idle;
        w.bodies[i].vx = 0;
        return;
    }
    if ai(w, i).chained {
        chained(w, i);
    } else {
        unchained(w, i);
    }
}

fn kill_plate(w: &mut World, p: usize) {
    let b = &mut w.bodies[p];
    b.alive = false;
    b.x = -tiles(40);
    b.y = -tiles(40);
    b.vx = 0;
    b.vy = 0;
    b.flight = None;
    b.fly = false;
    b.grounded = false;
    b.support = Support::None;
    b.primed = false;
}

/// Plate upkeep: slow arcs, ricochets off the mirror, and loose plates back to the rack.
fn plates(w: &mut World, i: usize) {
    let lifted = lift_stack(w, i);
    let me = Some(i as u16);
    for k in 0..ai(w, i).pool.len() {
        let p = ai(w, i).pool[k] as usize;
        let b = &w.bodies[p];
        if !b.alive || b.x < 0 {
            // Off his rack, or fell in the pit (pit() sends it "home", off the map).
            if b.alive {
                kill_plate(w, p);
            }
            let a = ai_mut(w, i);
            a.rest[k] = 0;
            a.bounced[k] = false;
            continue;
        }
        if b.frozen || b.carried_by.is_some() {
            let a = ai_mut(w, i);
            a.rest[k] = 0;
            a.bounced[k] = false;
            continue;
        }
        let ours = b.flight.is_some_and(|f| f.thrower == me);
        let b = &mut w.bodies[p];
        b.fly = ours;
        if ours {
            b.vy = (b.vy + PLATE_G).min(MAX_FALL);
        }
        // Ricochet: a hurled plate that hit a mirror bounces back off it.
        if let Some(f) = b.flight
            && f.thrower == me
            && !f.pushed
            && b.wall != 0
        {
            let x = if b.wall > 0 { b.right() } else { b.x - 1 };
            let wall = b.wall;
            if w.grid.get(to_tile(x), to_tile(b.cy())) == Tile::Mirror {
                let b = &mut w.bodies[p];
                b.vx = -wall * pxf(2);
                b.flight = Some(Flight { thrower: me, t: f.t, pushed: true });
                ai_mut(w, i).bounced[k] = true;
                w.emit_at(Ev::Tink, p);
            }
        }
        // Only plates off the mirror stay on the lift; any other plate there goes back too.
        let held = lifted.contains(&p) && ai(w, i).bounced[k];
        let b = &w.bodies[p];
        let loose = b.grounded && b.flight.is_none() && !held;
        let a = ai_mut(w, i);
        a.rest[k] = if loose { a.rest[k] + 1 } else { 0 };
        if a.rest[k] >= REST {
            a.rest[k] = 0;
            a.bounced[k] = false;
            kill_plate(w, p);
        }
    }
}

fn hero_ok(w: &World, h: usize) -> bool {
    let b = &w.bodies[h];
    b.alive && !w.heroes[h].downed && !b.frozen && b.carried_by.is_none()
}

/// A hurled plate that hits a hero: on the cage floor it downs them, up high it shoves them
/// (off the gallery edge, into the pit).
fn plate_hits(w: &mut World, i: usize) {
    let floor = ai(w, i).post.1;
    for k in 0..ai(w, i).pool.len() {
        let p = ai(w, i).pool[k] as usize;
        let b = &w.bodies[p];
        let live = b.alive && !b.frozen && b.carried_by.is_none();
        if !live || !b.flight.is_some_and(|f| f.thrower == Some(i as u16) && !f.pushed) {
            continue;
        }
        let Some(h) = (0..4).find(|&h| hero_ok(w, h) && w.bodies[h].overlaps(&w.bodies[p])) else { continue };
        let dir = if w.bodies[p].vx != 0 { w.bodies[p].vx.signum() } else { w.bodies[i].facing };
        if w.bodies[h].bottom() >= floor - px(8) {
            w.hurt(h, 1, Some((dir * px(2), -px(2))));
        } else {
            w.knock_hero(h, (dir * px(3), -px(2)));
        }
        let b = &mut w.bodies[p];
        b.vx = -b.vx / 4;
        b.flight = Some(Flight { thrower: Some(i as u16), t: 0, pushed: true });
    }
}

fn mirror_intact(w: &World, g: usize) -> bool {
    let gate = &w.gates[g];
    (0..gate.h).all(|dy| (0..gate.w).all(|dx| w.grid.get(gate.tx + dx, gate.ty + dy) == Tile::Mirror))
}

fn levers_in(c: &Cond, out: &mut Vec<String>) {
    match c {
        Cond::Lever(id) => out.push(id.clone()),
        Cond::All(v) | Cond::Any(v) => v.iter().for_each(|c| levers_in(c, out)),
        Cond::Not(c) => levers_in(c, out),
        _ => {}
    }
}

/// A shattered mirror cart rolls back to its alcove: its lever resets, and pulling it again rolls
/// in a fresh mirror.
fn reroll(w: &mut World) {
    for g in 0..w.gates.len() {
        if w.gates[g].mode != GateMode::Mirror || !w.gates[g].open || mirror_intact(w, g) {
            continue;
        }
        let gate = &mut w.gates[g];
        gate.open = false;
        let (tx, ty, gw, gh) = (gate.tx, gate.ty, gate.w, gate.h);
        let mut ids = Vec::new();
        levers_in(&gate.cond, &mut ids);
        for dy in 0..gh {
            for dx in 0..gw {
                w.grid.set(tx + dx, ty + dy, crate::mechs::gate_tile(GateMode::Mirror, false, g as u8));
            }
        }
        for l in 0..w.levers.len() {
            if w.levers[l].on && ids.contains(&w.levers[l].id) {
                w.levers[l].on = false;
                let (lx, ly) = (w.levers[l].tx, w.levers[l].ty);
                w.emit(Ev::Lever(false), lx * 16 + 8, ly * 16 + 8);
            }
        }
        w.emit(Ev::Gate(false), tx * 16 + gw * 8, ty * 16 + gh * 8);
    }
}

/// Nobody opens his cage while he's awake: he slams the lock shut again.
fn lock_guard(w: &mut World, i: usize) {
    let lock = ai(w, i).lock.clone();
    let mut on = w.lever_on(&lock);
    if on && !ai(w, i).lock_was && !ai(w, i).dozing {
        for l in w.levers.iter_mut().filter(|l| l.id == lock) {
            l.on = false;
        }
        if let Some(l) = w.levers.iter().find(|l| l.id == lock) {
            let (lx, ly) = (l.tx, l.ty);
            w.emit(Ev::Lever(false), lx * 16 + 8, ly * 16 + 8);
        }
        w.say(i, "NOBODY LEAVES MY CAGE, BRO!", 70);
        on = false;
    }
    ai_mut(w, i).lock_was = on;
}

/// No Back Day in his cage while he's awake (no super-jumping past his plates to the gallery).
fn brace_guard(w: &mut World, i: usize) {
    if !w.heroes[ANDEAD].braced || w.heroes[ANDEAD].downed || w.bodies[i].asleep {
        return;
    }
    let z = ai(w, i).zone;
    let a = &w.bodies[ANDEAD];
    if !point_in(z, a.cx(), a.cy()) {
        return;
    }
    heroes::toggle_brace(w);
    shout(w, i, "NO BACK DAY IN MY CAGE!", 60);
}

fn snap(w: &mut World, i: usize) {
    if let Some(p) = w.bodies[i].carrying {
        // The plate overhead just drops.
        let p = p as usize;
        w.drop_carried(i);
        w.bodies[p].flight = Some(Flight { thrower: Some(i as u16), t: 0, pushed: true });
    }
    let a = ai_mut(w, i);
    a.chained = false;
    a.state = LoganState::Recover(RECOVER);
    a.target = None;
    w.emit_at(Ev::ChainSnap(i as u16), i);
    w.emit_at(Ev::Break, i);
    w.say(i, "UNCHAINED!!", 80);
}

/// The pitch only gets through to an unchained Logan: chained, he's mid-set.
fn pitch(w: &mut World, i: usize) {
    if !w.heroes[URUK].pitching {
        return;
    }
    let (u, b) = (&w.bodies[URUK], &w.bodies[i]);
    let (dx, dy) = ((b.cx() - u.cx()) as i64, (b.cy() - u.cy()) as i64);
    if dx * dx + dy * dy > (PITCH_RANGE as i64).pow(2) {
        return;
    }
    if ai(w, i).chained {
        shout(w, i, "NO TALKING DURING MY SET!", 60);
        return;
    }
    if ai(w, i).listen == 0 {
        w.say(i, "...go on.", 60);
    }
    ai_mut(w, i).listen = LISTEN;
    w.bodies[i].vx = 0;
}

fn in_zone(w: &World, i: usize, h: usize) -> bool {
    let b = &w.bodies[h];
    point_in(ai(w, i).zone, b.cx(), b.cy())
}

fn nearest_hero(w: &World, i: usize, floor_only: bool) -> Option<usize> {
    let (lx, ly) = (w.bodies[i].cx(), w.bodies[i].cy());
    let floor = ai(w, i).post.1;
    (0..4)
        .filter(|&h| hero_ok(w, h) && in_zone(w, i, h))
        .filter(|&h| !floor_only || (w.bodies[h].bottom() - floor).abs() <= px(8))
        .min_by_key(|&h| (heroes::dist2(lx, ly, w.bodies[h].cx(), w.bodies[h].cy()), h))
}

/// A mirror rolled up in front of him (and still in one piece) beats any hero.
fn pick(w: &World, i: usize) -> Option<Aim> {
    let z = ai(w, i).zone;
    let mirror = (0..w.gates.len()).find(|&g| {
        let gate = &w.gates[g];
        let cx = tiles(gate.tx) + tiles(gate.w) / 2;
        gate.mode == GateMode::Mirror && gate.open && cx >= z.0 && cx < z.2 && mirror_intact(w, g)
    });
    match mirror {
        Some(g) => Some(Aim::Mirror(g)),
        None => nearest_hero(w, i, false).map(Aim::Hero),
    }
}

fn aim_point(w: &World, i: usize, aim: &Aim) -> (i32, i32) {
    match *aim {
        Aim::Hero(h) => (w.bodies[h].cx(), w.bodies[h].cy()),
        Aim::Mirror(g) => {
            let gate = &w.gates[g];
            let y = tiles(gate.ty) + px(14);
            if tiles(gate.tx) < w.bodies[i].cx() {
                (tiles(gate.tx + gate.w) + px(7), y)
            } else {
                (tiles(gate.tx) - px(7), y)
            }
        }
    }
}

fn take_plate(w: &mut World, i: usize) -> Option<usize> {
    let k = (0..ai(w, i).pool.len()).find(|&k| !w.bodies[ai(w, i).pool[k] as usize].alive)?;
    let p = ai(w, i).pool[k] as usize;
    let a = ai_mut(w, i);
    a.rest[k] = 0;
    a.bounced[k] = false;
    let (cx, top) = (w.bodies[i].cx(), w.bodies[i].y);
    let b = &mut w.bodies[p];
    b.alive = true;
    b.frozen = false;
    b.primed = false;
    b.flight = None;
    b.fly = false;
    b.vx = 0;
    b.vy = 0;
    b.grounded = false;
    b.support = Support::None;
    b.x = cx - b.w * SUB / 2;
    b.y = top - b.h * SUB;
    b.carried_by = Some(i as u16);
    w.bodies[i].carrying = Some(p as u16);
    Some(p)
}

/// Velocity for a slow arc from (x0, y0) that peaks [`ARC`] above the higher end and comes down
/// through (x1, y1).
pub fn arc(x0: i32, y0: i32, x1: i32, y1: i32) -> (i32, i32) {
    let g = PLATE_G as i64;
    let apex = y0.min(y1) - ARC;
    let vy0 = isqrt(2 * g * (y0 - apex) as i64);
    let t_up = vy0 / g;
    let t_down = isqrt(2 * (y1 - apex) as i64 / g);
    let t = (t_up + t_down).max(1);
    (((x1 - x0) as i64 / t) as i32, -vy0 as i32)
}

fn chained(w: &mut World, i: usize) {
    let post = ai(w, i).post;
    let b = &mut w.bodies[i];
    b.vx = 0;
    if b.grounded {
        b.x = post.0 - b.w * SUB / 2;
    }
    let target = pick(w, i);
    if let Some(t) = &target {
        let (ax, ay) = aim_point(w, i, t);
        let f = (ax - w.bodies[i].cx()).signum();
        if f != 0 {
            w.bodies[i].facing = f;
        }
        let a = ai_mut(w, i);
        a.aim = (ax, ay);
        a.target = match t {
            Aim::Hero(h) => Some(*h as u16),
            Aim::Mirror(_) => None,
        };
    }
    let state = ai(w, i).state;
    let next = match state {
        LoganState::Idle if target.is_some() => {
            if take_plate(w, i).is_some() {
                let t = if matches!(target, Some(Aim::Mirror(_))) { MIRROR_WINDUP } else { WINDUP };
                w.emit_at(Ev::ChargeAlert, i);
                w.say(i, "!", t);
                LoganState::Windup(t)
            } else {
                LoganState::Idle
            }
        }
        LoganState::Windup(t) if t > 1 => LoganState::Windup(t - 1),
        LoganState::Windup(_) => {
            let mirror = matches!(target, Some(Aim::Mirror(_)));
            hurl(w, i);
            LoganState::Cooldown(if mirror { MIRROR_COOLDOWN } else { COOLDOWN })
        }
        LoganState::Cooldown(t) if t > 1 => LoganState::Cooldown(t - 1),
        _ => LoganState::Idle,
    };
    ai_mut(w, i).state = next;
}

/// Wound up, he always throws: at the mirror if it's up, else at the hero (or where they were).
fn hurl(w: &mut World, i: usize) {
    let Some(p) = w.bodies[i].carrying else { return };
    let p = p as usize;
    w.bodies[i].carrying = None;
    let (ax, ay) = ai(w, i).aim;
    let b = &mut w.bodies[p];
    b.carried_by = None;
    let (vx, vy) = arc(b.cx(), b.cy(), ax, ay);
    b.vx = vx;
    b.vy = vy;
    b.fly = true;
    b.grounded = false;
    b.support = Support::None;
    b.flight = Some(Flight { thrower: Some(i as u16), t: 0, pushed: false });
    w.emit_at(Ev::Hurl(i as u16), i);
    w.say(i, "CATCH, BRO!", 40);
}

fn unchained(w: &mut World, i: usize) {
    let state = ai(w, i).state;
    let next = match state {
        LoganState::Idle | LoganState::Windup(_) | LoganState::Cooldown(_) => {
            w.bodies[i].vx = 0;
            match nearest_hero(w, i, true) {
                Some(h) => {
                    let hx = w.bodies[h].cx();
                    let f = (hx - w.bodies[i].cx()).signum();
                    w.bodies[i].facing = if f != 0 { f } else { w.bodies[i].facing };
                    let a = ai_mut(w, i);
                    a.target = Some(h as u16);
                    a.aim = (hx, 0);
                    w.emit_at(Ev::ChargeAlert, i);
                    w.say(i, "!", CHARGE_WINDUP);
                    LoganState::ChargeWindup(CHARGE_WINDUP)
                }
                None => LoganState::Idle,
            }
        }
        LoganState::ChargeWindup(t) if t > 1 => {
            w.bodies[i].vx = 0;
            LoganState::ChargeWindup(t - 1)
        }
        LoganState::ChargeWindup(_) => {
            w.say(i, "BROOOOO!", 50);
            LoganState::Charging(w.bodies[i].facing)
        }
        LoganState::Charging(dir) => charge(w, i, dir),
        LoganState::Recover(t) => {
            w.bodies[i].vx = 0;
            if t > 1 { LoganState::Recover(t - 1) } else { LoganState::Idle }
        }
    };
    ai_mut(w, i).state = next;
}

fn charge(w: &mut World, i: usize, dir: i32) -> LoganState {
    let z = ai(w, i).zone;
    let aim = ai(w, i).aim.0;
    let b = &w.bodies[i];
    let edge = if dir > 0 { b.right() + CHARGE_SPEED > z.2 } else { b.x - CHARGE_SPEED < z.0 };
    let past = (b.cx() - aim) * dir >= px(16);
    if b.wall != 0 || edge || past || !physics::ground_ahead(w, i, dir) {
        w.bodies[i].vx = 0;
        return LoganState::Recover(RECOVER);
    }
    if let Some(h) = (0..4).find(|&h| hero_ok(w, h) && w.bodies[h].overlaps(&w.bodies[i])) {
        w.hurt(h, 1, Some((dir * px(3), -px(3))));
        w.bodies[i].vx = 0;
        return LoganState::Recover(RECOVER);
    }
    w.bodies[i].vx = dir * CHARGE_SPEED;
    w.bodies[i].facing = dir;
    LoganState::Charging(dir)
}

/// Sleeping gas: only gets him while he's listening to a pitch.
pub fn gas(w: &mut World, i: usize) {
    if ai(w, i).listen == 0 || w.bodies[i].asleep {
        return;
    }
    let b = &mut w.bodies[i];
    b.asleep = true;
    b.vx = 0;
    b.resize_feet(34, 16);
    let a = ai_mut(w, i);
    a.dozing = true;
    a.listen = 0;
    a.state = LoganState::Idle;
    a.target = None;
    w.emit_at(Ev::Sleep(i as u16), i);
    w.say(i, "...so it's like... a triangle... Zzz...", 90);
}

/// Andead's charge bounces off Logan's chest: no damage either way.
pub fn charge_bounce(w: &mut World, i: usize) {
    let f = w.bodies[ANDEAD].facing;
    let a = &mut w.bodies[ANDEAD];
    a.vx = -f * px(3);
    a.vy = -px(2);
    a.grounded = false;
    a.stun = 30;
    w.heroes[ANDEAD].charge = Charge::Idle;
    w.heroes[ANDEAD].calm = BOUNCE_CALM;
    w.emit_at(Ev::ChargeBonk, ANDEAD);
    w.emit_at(Ev::Tink, i);
    w.say(ANDEAD, "@#%!", 50);
    if !w.bodies[i].asleep {
        w.say(i, "CUTE, BRO.", 50);
    }
}

/// Plates stacked on Logan's lift (body indices), bottom up.
fn lift_stack(w: &World, i: usize) -> Vec<usize> {
    let lift = &ai(w, i).lift;
    let Some(btn) = w.buttons.iter().find(|b| &b.id == lift) else { return Vec::new() };
    let (tx, ty) = (btn.tx, btn.ty);
    let (x0, x1) = (tiles(tx) - px(8), tiles(tx + 1) + px(8));
    let resting = |b: &Body| b.alive && b.carried_by.is_none() && !b.frozen && b.grounded && b.kind == Kind::Plate;
    let mut stack: Vec<usize> = (0..w.bodies.len())
        .filter(|&j| {
            let b = &w.bodies[j];
            resting(b)
                && matches!(b.support, Support::Tile(_, sy) if sy == ty + 1)
                && b.bottom() == tiles(ty + 1)
                && b.x < x1
                && b.right() > x0
        })
        .collect();
    let mut k = 0;
    while k < stack.len() && stack.len() < 64 {
        let s = stack[k] as u16;
        for j in 0..w.bodies.len() {
            if resting(&w.bodies[j]) && w.bodies[j].support == Support::Body(s) && !stack.contains(&j) {
                stack.push(j);
            }
        }
        k += 1;
    }
    stack
}

/// The lift's load for button `b`, if it is a Logan lift: only plates that bounced off his
/// reflection count (and nothing else weighs it down).
pub fn lift_load(w: &World, b: usize) -> Option<i32> {
    let id = &w.buttons[b].id;
    let i = (FIRST_ENTITY..w.bodies.len()).find(|&j| matches!(&w.bodies[j].kind, Kind::Logan(a) if &a.lift == id))?;
    let a = ai(w, i);
    let load = lift_stack(w, i)
        .into_iter()
        .filter_map(|j| a.pool.iter().position(|&p| p as usize == j))
        .filter(|&k| a.bounced[k])
        .map(|k| w.bodies[a.pool[k] as usize].weight)
        .sum();
    Some(load)
}
