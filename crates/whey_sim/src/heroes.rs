//! The four heroes, their familiars, abilities and flaws.

use crate::ability::Ability;
use crate::body::*;
use crate::fixed::*;
use crate::input::Buttons;
use crate::physics::{self, ground_ahead, wall_ahead};
use crate::world::*;

pub const URUK: usize = 0;
pub const ANDEAD: usize = 1;
pub const FELYNA: usize = 2;
pub const OTTO: usize = 3;

pub const SUPER_JUMP: i32 = 2304;
pub const AURA_RANGE: i32 = tiles(4);
/// How far Uruk's MLM Pitch carries, and how long a listener stays stunned after he stops.
pub const PITCH_RANGE: i32 = tiles(6);
pub const PITCH_HOLD: i32 = 20;
pub const CLIPPY_TETHER: i32 = tiles(10);
pub const AIM_RANGE: i32 = tiles(12);
pub const DART_RANGE: i32 = tiles(14);
pub const CHARGE_RANGE: i32 = tiles(14);
pub const CHARGE_SPEED: i32 = px(4);
/// Damage from Andead's charge or SMASH: the only hits that get past a Bro Rat's plate or knock
/// a costumed dummy flat.
pub const ANDEAD_HIT: i32 = 3;
pub const FLEE_TRIGGER: i32 = px(56);
pub const FLEE_SAFE: i32 = px(96);
pub const ANDEAD_H: i32 = 28;
pub const ANDEAD_BRACED_H: i32 = 18;

/// Throw presets in 1/16 px per tick (forward, up).
const URUK_THROWS: [(i32, i32); 4] = [(0, 0), (32, -48), (48, -64), (56, -88)];

fn speed(w: &World, i: usize) -> i32 {
    match i {
        URUK => pxf(24),
        ANDEAD if w.heroes[ANDEAD].hauling || w.heroes[ANDEAD].hooked.is_some() => pxf(12),
        ANDEAD => pxf(18),
        FELYNA => match w.heroes[FELYNA].form {
            Form::Elf => pxf(22),
            Form::Panther => pxf(38),
        },
        OTTO => pxf(20),
        JIMOTHY => pxf(26),
        CLIPPY => px(2),
        PETE => px(1),
        _ => pxf(10),
    }
}

fn accel(w: &World, i: usize) -> i32 {
    let g = w.bodies[i].grounded;
    let base = match i {
        ANDEAD => 20,
        FELYNA if w.heroes[FELYNA].form == Form::Panther => 96,
        _ => 64,
    };
    if g { base } else { base * 2 / 3 }
}

pub fn jump_velocity(i: usize) -> i32 {
    match i {
        URUK => 1536,
        ANDEAD => 1160,
        FELYNA => 1173,
        OTTO => 1145,
        JIMOTHY => 886,
        _ => 0,
    }
}

/// Uruk is the only hero who lifts: up to 150 lb (plus Andead with the Belt), every
/// plate, Jimothy, the Dummy and any napping or stunned enemy without armor.
fn lift_limit(i: usize) -> Option<i32> {
    match i {
        URUK => Some(1500),
        JIMOTHY | CLIPPY => Some(50),
        _ => None,
    }
}

/// Super Clippy (after Squeak's Ring of Mage Fist) carries plates up to 25 lb and pulls stiff
/// levers.
pub const SUPER_CLIPPY_LIFT: i32 = 250;

pub fn can_lift(w: &World, carrier: usize, j: usize) -> bool {
    let Some(limit) = lift_limit(carrier) else { return false };
    let o = &w.bodies[j];
    if j == carrier || !o.alive || o.frozen || o.carried_by.is_some() || o.fly {
        return false;
    }
    let fam = carrier == JIMOTHY || carrier == CLIPPY;
    let ok_kind = match &o.kind {
        Kind::Object(o) => carrier == URUK && o.portable(),
        Kind::Plate => {
            o.weight
                <= if carrier == CLIPPY && w.knows(Ability::SuperClippy) {
                    SUPER_CLIPPY_LIFT
                } else if fam {
                    50
                } else {
                    limit
                }
        }
        Kind::Hero(_) | Kind::Jimothy => !fam && carrier < 4,
        Kind::Rat(_) | Kind::Archer(_) => {
            carrier == URUK && !o.is_armored() && !o.is_chained() && (o.asleep || o.stun > 0)
        }
        // Exam dummies are bolted to their props.
        Kind::Dummy(d) => carrier == URUK && d.id.is_empty(),
        // A raised skeleton: Uruk can carry it to where it should march.
        Kind::Minion(_) => carrier == URUK,
        Kind::Npc(_)
        | Kind::Clippy
        | Kind::Pete
        | Kind::Crate(_)
        | Kind::Logan(_)
        | Kind::Swarm(_)
        | Kind::Bag(_)
        | Kind::Squeak(_)
        | Kind::Fist(_)
        | Kind::Boulder(_)
        | Kind::Brody(_)
        | Kind::Spotter(_)
        | Kind::Seesaw(_) => false,
    };
    if !ok_kind {
        return false;
    }
    // The belt adds one exception. It cannot lift a whole stack or a hooked crate.
    if j == ANDEAD && carrier == URUK && w.knows(Ability::Belt) {
        let a = &w.heroes[ANDEAD];
        return !a.braced && !a.hauling && a.hooked.is_none() && a.charge == Charge::Idle && w.load(j) == o.weight;
    }
    if carrier == URUK && w.load(j) > limit {
        return false;
    }
    // No cycles.
    let mut c = w.bodies[carrier].carried_by;
    while let Some(k) = c {
        if k as usize == j {
            return false;
        }
        c = w.bodies[k as usize].carried_by;
    }
    true
}

fn find_liftable(w: &World, carrier: usize) -> Option<usize> {
    let b = &w.bodies[carrier];
    let reach = px(8);
    let (front, back) = (reach, px(3));
    let r = if b.facing > 0 {
        (b.x - back, b.y - px(4), b.right() + front, b.bottom() + px(2))
    } else {
        (b.x - front, b.y - px(4), b.right() + back, b.bottom() + px(2))
    };
    let mut best: Option<(i32, usize)> = None;
    for j in 0..w.bodies.len() {
        if !w.bodies[j].overlaps_rect(r) || !can_lift(w, carrier, j) {
            continue;
        }
        // Don't grab what's standing on you or what you're standing on, unless it's all there is.
        // Prefer what's in front of you over what's behind you.
        let dx = w.bodies[j].cx() - b.cx();
        let d = dx.abs()
            + if dx * b.facing < 0 { px(32) } else { 0 }
            + if w.bodies[j].support == Support::Body(carrier as u16) { px(64) } else { 0 };
        if best.is_none_or(|(bd, _)| d < bd) {
            best = Some((d, j));
        }
    }
    best.map(|(_, j)| j)
}

fn pick_up(w: &mut World, carrier: usize, j: usize) {
    w.bodies[carrier].carrying = Some(j as u16);
    let o = &mut w.bodies[j];
    o.carried_by = Some(carrier as u16);
    o.flight = None;
    o.vx = 0;
    o.vy = 0;
    if j < 4 {
        w.heroes[j].climbing = false;
        w.bodies[j].fly = false;
    }
    w.emit_at(Ev::Pickup(j as u16), carrier);
    physics::position_carried(w);
}

/// The throw power a release would use. Plates are always set down, never thrown: always
/// rerack your weights. That also keeps every 45 on the floor, where Uruk can reach it.
pub fn release_power(w: &World, carrier: usize) -> u8 {
    let plate = w.bodies[carrier].carrying.is_some_and(|c| matches!(w.bodies[c as usize].kind, Kind::Plate));
    if carrier >= 4 || plate { 0 } else { w.heroes[carrier].power }
}

/// Let go of the carried body: power 0 sets it down in front, 1..=3 throws it.
pub fn throw(w: &mut World, carrier: usize) {
    let Some(c) = w.bodies[carrier].carrying else { return };
    let c = c as usize;
    let power = release_power(w, carrier) as usize;
    w.bodies[carrier].carrying = None;
    w.bodies[c].carried_by = None;
    if carrier < 4 {
        w.heroes[carrier].auto_release = false;
    }
    let (cb_x, cb_y, cb_r, cb_b, cb_vx, facing) = {
        let cb = &w.bodies[carrier];
        (cb.x, cb.y, cb.right(), cb.bottom(), cb.vx, cb.facing)
    };
    let pg = physics::pass_of(w, c);
    let (ow, oh) = (w.bodies[c].w * SUB, w.bodies[c].h * SUB);
    let centre_x = (cb_x + cb_r) / 2 - ow / 2;
    if power == 0 {
        let fx = if facing > 0 { cb_r } else { cb_x - ow };
        let candidates = [(fx, cb_b - oh), (centre_x, cb_b - oh), (centre_x, cb_y - oh)];
        let mut spot = candidates
            .iter()
            .find(|(x, y)| !w.rect_blocked((*x, *y, x + ow, y + oh), pg))
            .copied()
            .unwrap_or((centre_x, cb_y - oh));
        // Pile plates on top of whatever is already there.
        for _ in 0..8 {
            let r = (spot.0, spot.1, spot.0 + ow, spot.1 + oh);
            let top = (0..w.bodies.len())
                .filter(|&j| j != c && physics::stackable(w, j) && w.bodies[j].overlaps_rect(r))
                .map(|j| w.bodies[j].y)
                .min();
            match top {
                Some(t) if matches!(w.bodies[c].kind, Kind::Plate) => {
                    let up = (spot.0, t - oh);
                    if w.rect_blocked((up.0, up.1, up.0 + ow, up.1 + oh), pg) {
                        break;
                    }
                    spot = up;
                }
                _ => break,
            }
        }
        let o = &mut w.bodies[c];
        o.x = spot.0;
        o.y = spot.1;
        o.vx = 0;
        o.vy = 0;
        w.emit_at(Ev::Pickup(c as u16), carrier);
        return;
    }
    let (fx, fy) = URUK_THROWS[power.min(3)];
    let load = w.load(c);
    let pct = if load <= 250 {
        100
    } else if load <= 1500 {
        85
    } else {
        75
    };
    let vx = facing * fx * 16 * pct / 100 + cb_vx;
    let vy = fy * 16 * pct / 100;
    let o = &mut w.bodies[c];
    if w_rect_blocked_body(o, &w.grid, pg) {
        o.x = centre_x;
        o.y = cb_b - oh;
    }
    let o = &mut w.bodies[c];
    o.vx = vx;
    o.vy = vy;
    o.facing = facing;
    o.flight = Some(Flight { thrower: Some(carrier as u16), t: 0, pushed: false });
    if c < 4 {
        w.heroes[c].auto_release = false;
    }
    w.emit_at(Ev::Throw(c as u16), carrier);
}

fn w_rect_blocked_body(b: &Body, grid: &crate::tiles::TileGrid, pg: crate::tiles::Pass) -> bool {
    let r = b.rect();
    let (tx0, ty0) = (to_tile(r.0), to_tile(r.1));
    let (tx1, ty1) = (to_tile(r.2 - 1), to_tile(r.3 - 1));
    (ty0..=ty1).any(|ty| (tx0..=tx1).any(|tx| grid.get(tx, ty).blocks_for(pg)))
}

/// The lever body `i` can reach. Heavy levers only answer to SMASH.
fn lever_at(w: &World, i: usize) -> Option<usize> {
    let b = &w.bodies[i];
    w.levers.iter().position(|l| {
        !l.heavy && b.overlaps_rect((tiles(l.tx) - px(2), tiles(l.ty), tiles(l.tx + 1) + px(2), tiles(l.ty + 1)))
    })
}

/// Pull a lever. A stiff one is rusted solid: only Uruk or Andead have the muscle.
fn pull(w: &mut World, i: usize, li: usize) {
    if let Some(belay) = w.belay.as_ref().filter(|b| b.lever == li) {
        if i != URUK || !w.bodies[i].grounded || w.bodies[i].bottom() != belay.deck(w) {
            match i {
                URUK => w.say(i, "Feet on the deck first.", 80),
                ANDEAD => w.say(i, "(grunt)", 80),
                FELYNA | OTTO => w.say(i, "That's Uruk's job.", 80),
                _ => {}
            }
            w.emit_at(Ev::Fizzle, i);
            return;
        }
        if w.levers[li].on {
            return;
        }
    }
    let super_clippy = i == CLIPPY && w.knows(Ability::SuperClippy);
    if w.levers[li].stiff && i != URUK && i != ANDEAD && !super_clippy {
        let line = match i {
            CLIPPY => "It looks like you're pulling a lever. It's too stiff!",
            JIMOTHY => "*mrrp?* (too stiff)",
            FELYNA => "Ugh! It's rusted stuck.",
            _ => "I'd pull it, but I bruise easily.",
        };
        w.say(i, line, 70);
        w.emit_at(Ev::Fizzle, i);
        return;
    }
    toggle_lever(w, li);
}

fn toggle_lever(w: &mut World, li: usize) {
    w.levers[li].on = !w.levers[li].on;
    let (on, x, y) = (w.levers[li].on, w.levers[li].tx * 16 + 8, w.levers[li].ty * 16 + 8);
    w.emit(Ev::Lever(on), x, y);
}

/// Knock a hero down. Nobody gets up on their own. Uruk's Swoll Aura gets the others up on the
/// spot; Uruk can't spot himself, so Andead hauls him to a refill that charges him. Nothing is
/// lost: pips and progress stay.
pub fn down(w: &mut World, hi: usize) {
    w.heroes[hi].downed = true;
    w.heroes[hi].tap_out = 0;
    if hi == URUK || hi == ANDEAD {
        w.heroes[ANDEAD].hauling = false;
    }
    w.heroes[hi].climbing = false;
    w.heroes[hi].aim = None;
    w.heroes[hi].charge = Charge::Idle;
    w.heroes[hi].fleeing = false;
    w.heroes[hi].auto_release = false;
    w.bodies[hi].fly = false;
    w.drop_carried(hi);
    if hi == ANDEAD && w.heroes[ANDEAD].braced {
        w.heroes[ANDEAD].braced = false;
        if !resize_andead(w, 16, ANDEAD_H) {
            w.bodies[ANDEAD].resize_feet(16, ANDEAD_H);
        }
    }
    if hi == ANDEAD {
        unhook(w);
    }
    if hi == FELYNA && w.heroes[FELYNA].familiar {
        dismiss_familiar(w, JIMOTHY);
    }
    if hi == FELYNA && w.bodies[PETE].alive {
        dismiss_familiar(w, PETE);
    }
    if hi == OTTO && w.bodies[CLIPPY].alive {
        dismiss_familiar(w, CLIPPY);
    }
    w.emit_at(Ev::Down(hi as u16), hi);
    let line = match hi {
        URUK => "Tell my gains... I loved them",
        ANDEAD => "hrrrnnngh...",
        FELYNA => "Ugh. Nature.",
        _ => "Ctrl+Z! CTRL+Z!",
    };
    w.say(hi, line, 120);
}

pub fn dismiss_familiar(w: &mut World, i: usize) {
    if !w.bodies[i].alive {
        return;
    }
    w.drop_carried(i);
    if let Some(c) = w.bodies[i].carried_by {
        w.bodies[c as usize].carrying = None;
        w.bodies[i].carried_by = None;
    }
    w.emit_at(Ev::Dismiss, i);
    w.bodies[i].alive = false;
    if i == PETE {
        w.pete_dir = (0, 0);
    }
    if w.bodies[i].bubble {
        w.pop_bubble(i);
    }
    if i == JIMOTHY {
        w.heroes[FELYNA].familiar = false;
    }
    if w.heroes[OTTO].frozen == Some(Target::Body(i as u16)) {
        w.heroes[OTTO].frozen = None;
    }
    w.bodies[i].frozen = false;
    w.bodies[i].carrying = None;
}

fn summon(w: &mut World, fam: usize, owner: usize) {
    let (cx, y, facing) = {
        let o = &w.bodies[owner];
        let y = match fam {
            CLIPPY => o.y - px(12),
            PETE => o.bottom() - px(6),
            _ => o.bottom() - px(10),
        };
        (o.cx(), y, o.facing)
    };
    let half = w.bodies[fam].w * SUB / 2;
    let b = &mut w.bodies[fam];
    b.alive = true;
    b.x = cx - half;
    b.y = y;
    b.vx = 0;
    b.vy = 0;
    b.facing = facing;
    b.flight = None;
    b.frozen = false;
    b.carried_by = None;
    b.carrying = None;
    b.bubble = false;
    b.stun = 0;
    b.hp = 1;
    if fam == CLIPPY && w.rect_blocked(w.bodies[fam].rect(), true) {
        let oy = w.bodies[owner].y;
        w.bodies[fam].y = oy;
    }
    if fam == JIMOTHY {
        w.heroes[FELYNA].familiar = true;
    }
    if fam == PETE {
        w.pete_dir = (0, 0);
    }
    w.emit_at(Ev::Summon, fam);
}

fn walk(w: &mut World, i: usize, dx: i32) {
    let target = dx * speed(w, i);
    let a = accel(w, i);
    let b = &mut w.bodies[i];
    b.vx = approach(b.vx, target, a);
    if dx != 0 {
        b.facing = dx;
    }
}

fn brake(w: &mut World, i: usize) {
    let a = if w.bodies[i].grounded { 48 } else { 16 };
    let b = &mut w.bodies[i];
    b.vx = approach(b.vx, 0, a);
}

/// Timers and per-tick bookkeeping.
fn tick_timers(w: &mut World) {
    for h in w.heroes.iter_mut() {
        h.cooldown = (h.cooldown - 1).max(0);
        h.invuln = (h.invuln - 1).max(0);
        h.calm = (h.calm - 1).max(0);
        h.jump_buffer = (h.jump_buffer - 1).max(0);
        h.action = (h.action - 1).max(0);
    }
    for b in w.bodies.iter_mut() {
        b.stun = (b.stun - 1).max(0);
        b.drop_through = (b.drop_through - 1).max(0);
        b.anim = b.anim.wrapping_add(1);
    }
    for i in 0..4 {
        if w.bodies[i].grounded {
            w.heroes[i].coyote = 6;
            w.heroes[i].boosted = false;
        } else {
            w.heroes[i].coyote = (w.heroes[i].coyote - 1).max(0);
        }
    }
}

/// Back on your feet where you lie: Swoll Aura, or Uruk hauled onto one of his refills.
pub(crate) fn revive(w: &mut World, i: usize) {
    if let Some(c) = w.bodies[i].carried_by {
        w.drop_carried(c as usize);
    }
    if i == URUK {
        w.heroes[ANDEAD].hauling = false;
    }
    let h = &mut w.heroes[i];
    h.downed = false;
    h.tap_out = 0;
    h.invuln = 60;
}

/// Andead can drag a downed Uruk he's standing next to (and nothing else, ever).
pub fn can_haul(w: &World) -> bool {
    let (a, u) = (&w.bodies[ANDEAD], &w.bodies[URUK]);
    let ah = &w.heroes[ANDEAD];
    w.heroes[URUK].downed
        && !ah.downed
        && !ah.hauling
        && !ah.braced
        && !ah.climbing
        && ah.charge == Charge::Idle
        && a.grounded
        && !a.frozen
        && !u.frozen
        && a.carried_by.is_none()
        && u.carried_by.is_none()
        && (u.cx() - a.cx()).abs() <= px(20)
        && (u.bottom() - a.bottom()).abs() <= px(8)
}

pub fn stop_haul(w: &mut World, line: Option<&str>) {
    if !w.heroes[ANDEAD].hauling {
        return;
    }
    w.heroes[ANDEAD].hauling = false;
    w.bodies[URUK].vx = 0;
    w.emit_at(Ev::Land(URUK as u16), URUK);
    if let Some(l) = line {
        w.say(ANDEAD, l, 50);
    }
}

/// Haul: Uruk slides along the floor at Andead's pace. Too far apart (a wall caught Uruk, a
/// long drop) and Andead loses his grip.
fn haul(w: &mut World) {
    if !w.heroes[ANDEAD].hauling {
        return;
    }
    let (a, u) = (&w.bodies[ANDEAD], &w.bodies[URUK]);
    let ok = w.heroes[URUK].downed
        && !w.heroes[ANDEAD].downed
        && !a.frozen
        && !u.frozen
        && a.carried_by.is_none()
        && u.carried_by.is_none()
        && a.flight.is_none()
        && (u.cx() - a.cx()).abs() <= tiles(2)
        && (u.bottom() - a.bottom()).abs() <= tiles(4);
    if !ok {
        stop_haul(w, Some("...slipped."));
        return;
    }
    w.bodies[URUK].vx = w.bodies[ANDEAD].vx;
}

/// Tapping out: a downed hero is helped back to where they started the room, still down, to
/// wait for a spot. Felyna comes back as an elf.
fn tap_out(w: &mut World, i: usize) {
    if let Some(c) = w.bodies[i].carried_by {
        w.drop_carried(c as usize);
    }
    if w.heroes[OTTO].frozen == Some(Target::Body(i as u16)) {
        unfreeze(w);
    }
    if i == FELYNA && w.heroes[FELYNA].form != Form::Elf {
        let (nw, nh) = Form::Elf.size();
        w.heroes[FELYNA].form = Form::Elf;
        w.bodies[FELYNA].resize_feet(nw, nh);
        w.bodies[FELYNA].weight = Form::Elf.weight();
    }
    let b = &mut w.bodies[i];
    (b.x, b.y) = b.spawn;
    b.vx = 0;
    b.vy = 0;
    b.flight = None;
    b.primed = false;
    b.stun = 0;
    let h = &mut w.heroes[i];
    h.tap_out = 0;
    if i == ANDEAD {
        h.charge = Charge::Idle;
        h.goto = None;
    }
    if i == URUK || i == ANDEAD {
        w.heroes[ANDEAD].hauling = false;
    }
    w.emit_at(Ev::GetUp(i as u16), i);
    w.say(i, "(helped back to the start)", 90);
}

pub fn update(w: &mut World) {
    tick_timers(w);
    // The sling holds its passengers in place until they land or the anchor lets go.
    let riders = w.belay.as_ref().map_or([false; 4], |b| b.riders);
    for (i, riding) in riders.into_iter().enumerate() {
        if !riding {
            control(w, i);
        }
    }
    if w.bodies[JIMOTHY].alive && w.heroes[FELYNA].familiar {
        familiar(w, JIMOTHY, FELYNA);
    }
    if w.bodies[CLIPPY].alive {
        familiar(w, CLIPPY, OTTO);
    }
    if w.bodies[PETE].alive {
        familiar(w, PETE, FELYNA);
    }
    if !riders[ANDEAD] {
        andead_ai(w);
    }
    haul(w);
    hook(w);
    minions(w);
    otto_flee(w);
    darts(w);
}

fn control(w: &mut World, i: usize) {
    if i == URUK {
        // Swap away mid-pitch and Uruk just keeps talking, until somebody takes him back.
        let u = &w.bodies[URUK];
        let keep = w.heroes[URUK].pitching
            && !w.heroes[URUK].claimed
            && !w.heroes[URUK].downed
            && u.grounded
            && !u.frozen
            && u.carried_by.is_none()
            && u.flight.is_none()
            && u.stun == 0;
        if keep {
            brake(w, URUK);
            mlm_pitch(w);
            return;
        }
        w.heroes[URUK].pitching = false;
    }
    if crate::challenge::transfixed(w, i) {
        brake(w, i);
        return;
    }
    if w.heroes[i].downed {
        brake(w, i);
        if w.heroes[i].claimed && w.held(i, Buttons::JUMP) && !w.bodies[i].frozen {
            w.heroes[i].tap_out += 1;
            if w.heroes[i].tap_out >= TAP_OUT_TICKS {
                tap_out(w, i);
            }
        } else {
            w.heroes[i].tap_out = 0;
        }
        return;
    }
    let b = &w.bodies[i];
    if b.frozen {
        // Otto suspends Andead at the golem's head. The enchanted hammer can
        // strike while its wielder stays frozen.
        if i == ANDEAD && w.knows(Ability::Hammer) && w.pressed(i, Buttons::ATTACK) && spend(w, i) {
            smash(w);
        }
        return;
    }
    let carried = b.carried_by.is_some();
    let flying = b.flight.is_some();
    if (carried || flying) && w.heroes[i].claimed {
        // Passengers: hop off, Uruk can still throw, Otto can still cast.
        if carried && w.pressed(i, Buttons::JUMP) {
            let c = w.bodies[i].carried_by.unwrap() as usize;
            w.bodies[c].carrying = None;
            w.bodies[i].carried_by = None;
            w.bodies[i].vy = -jump_velocity(i) * 3 / 4;
            w.emit_at(Ev::Jump(i as u16), i);
            return;
        }
        throw_power(w, i);
        if i == URUK && w.pressed(i, Buttons::INTERACT) && w.bodies[URUK].carrying.is_some() {
            interact_carry(w, i);
        }
        if i == OTTO {
            otto_actions(w);
        }
        return;
    }
    if carried || flying || w.bodies[i].stun > 0 {
        return;
    }
    if i == ANDEAD && (w.heroes[ANDEAD].charge != Charge::Idle || w.heroes[ANDEAD].goto.is_some()) {
        return;
    }
    if i == OTTO && w.heroes[OTTO].fleeing {
        return;
    }
    if !w.heroes[i].claimed {
        if i != ANDEAD {
            brake(w, i);
        }
        if w.heroes[i].climbing {
            w.bodies[i].vx = 0;
            w.bodies[i].vy = 0;
        }
        return;
    }
    // Channeling a familiar: the hero stands still, the familiar gets the input.
    if (i == FELYNA && (w.heroes[FELYNA].familiar || w.bodies[PETE].alive)) || (i == OTTO && w.bodies[CLIPPY].alive) {
        brake(w, i);
        if i == FELYNA && w.heroes[i].familiar && w.knows(Ability::Telefart) && w.pressed(i, Buttons::A2) {
            telefart(w);
        } else if w.pressed(i, Buttons::A3) {
            let fam = match i {
                OTTO => CLIPPY,
                _ if w.bodies[PETE].alive => PETE,
                _ => JIMOTHY,
            };
            dismiss_familiar(w, fam);
        }
        return;
    }
    if i == OTTO && w.heroes[OTTO].aim.is_some() {
        brake(w, i);
        otto_actions(w);
        return;
    }
    if i == ANDEAD && w.heroes[ANDEAD].braced {
        w.bodies[ANDEAD].vx = 0;
        if w.pressed(i, Buttons::A1) {
            toggle_brace(w);
        }
        return;
    }
    if w.heroes[i].climbing {
        climb(w, i);
        return;
    }
    if i == URUK
        && w.held(URUK, Buttons::A3)
        && w.knows(Ability::MlmPitch)
        && w.bodies[URUK].grounded
        && w.bodies[URUK].carrying.is_none()
    {
        brake(w, URUK);
        mlm_pitch(w);
        return;
    }
    let hauling = i == ANDEAD && (w.heroes[ANDEAD].hauling || w.heroes[ANDEAD].hooked.is_some());
    if w.held(i, Buttons::UP) && w.bodies[i].carrying.is_none() && !hauling && can_climb_here(w, i) {
        w.heroes[i].climbing = true;
        w.bodies[i].fly = true;
        w.bodies[i].vx = 0;
        w.bodies[i].vy = 0;
        return;
    }
    if i == FELYNA && w.heroes[FELYNA].action > 0 && w.heroes[FELYNA].form == Form::Panther {
        return;
    }
    let dx = w.cur[i].dx();
    walk(w, i, dx);
    throw_power(w, i);
    jump(w, i);
    if w.pressed(i, Buttons::INTERACT) && crate::challenge::console(w, i) {
        return;
    }
    match i {
        URUK => uruk_actions(w),
        ANDEAD => andead_actions(w),
        FELYNA => felyna_actions(w),
        _ => otto_actions(w),
    }
}

fn throw_power(w: &mut World, i: usize) {
    if w.bodies[i].carrying.is_none() || i != URUK {
        return;
    }
    if w.pressed(i, Buttons::UP) {
        w.heroes[i].power = (w.heroes[i].power + 1).min(3);
    }
    if w.pressed(i, Buttons::DOWN) {
        w.heroes[i].power = w.heroes[i].power.saturating_sub(1);
    }
}

fn on_one_way(w: &World, i: usize) -> bool {
    match w.bodies[i].support {
        Support::Tile(tx, ty) => w.grid.get(tx, ty).is_platform_top(),
        _ => false,
    }
}

fn jump(w: &mut World, i: usize) {
    let pressed = w.pressed(i, Buttons::JUMP);
    if pressed {
        w.heroes[i].jump_buffer = 6;
    }
    let carrying_down = w.bodies[i].carrying.is_some() && i == URUK;
    if w.heroes[i].jump_buffer > 0 && w.heroes[i].coyote > 0 {
        if w.held(i, Buttons::DOWN) && !carrying_down && on_one_way(w, i) {
            w.heroes[i].jump_buffer = 0;
            w.heroes[i].coyote = 0;
            w.bodies[i].drop_through = 10;
            w.bodies[i].y += px(2);
            return;
        }
        let mut v = jump_velocity(i);
        if v == 0 || (i == ANDEAD && (w.heroes[ANDEAD].hauling || w.heroes[ANDEAD].hooked.is_some())) {
            w.heroes[i].jump_buffer = 0;
            return;
        }
        if i == URUK && w.heroes[URUK].crashed {
            if pressed {
                w.say(URUK, "*crash* ...need water", 60);
            }
            w.heroes[i].jump_buffer = 0;
            return;
        }
        // Back Day: only Uruk has the legs to spring off a braced Andead.
        let on_andead = i == URUK && w.bodies[i].support == Support::Body(ANDEAD as u16) && w.heroes[ANDEAD].braced;
        if on_andead {
            v = SUPER_JUMP;
            w.emit_at(Ev::SuperJump(i as u16), ANDEAD);
            w.say(ANDEAD, "HRRNGH!", 40);
        } else {
            w.emit_at(Ev::Jump(i as u16), i);
        }
        if i == URUK && w.heroes[URUK].haste > 0 {
            v = v * 181 / 128;
            w.heroes[URUK].haste -= 1;
            if w.heroes[URUK].haste == 0 {
                w.heroes[URUK].crashed = true;
                w.emit_at(Ev::Crash, URUK);
                w.say(URUK, "Oh no. The crash.", 90);
            }
        }
        if i == FELYNA && w.heroes[FELYNA].form == Form::Panther {
            let f = w.bodies[i].facing;
            if w.cur[i].dx() != 0 {
                w.bodies[i].vx = f * px(3);
            }
        }
        w.bodies[i].vy = -v;
        w.bodies[i].grounded = false;
        w.heroes[i].jump_buffer = 0;
        w.heroes[i].coyote = 0;
    } else if pressed
        && i == FELYNA
        && !w.bodies[i].grounded
        && w.heroes[FELYNA].form == Form::Elf
        && !w.heroes[FELYNA].boosted
    {
        w.heroes[FELYNA].jump_buffer = 0;
        if !spend(w, FELYNA) {
            return;
        }
        w.heroes[FELYNA].boosted = true;
        let dx = w.cur[i].dx();
        let b = &mut w.bodies[FELYNA];
        b.vy = -pxf(72);
        b.vx += dx * pxf(24);
        let (x, y) = (b.cx() - b.facing * px(6), b.bottom());
        w.emit_at(Ev::ButtThrust, FELYNA);
        w.noise(x, y, 2);
    }
}

fn climb(w: &mut World, i: usize) {
    let input = w.cur[i];
    if w.pressed(i, Buttons::JUMP) {
        w.heroes[i].climbing = false;
        w.bodies[i].fly = false;
        w.bodies[i].vy = -1200;
        w.bodies[i].vx = input.dx() * pxf(24);
        w.emit_at(Ev::Jump(i as u16), i);
        return;
    }
    // On the bouldering route, wait at the last lit grip for Pete or a jump.
    // Holding Up while changing heroes shouldn't send Uruk off the wall.
    let b = &w.bodies[i];
    let stop = w.belay.is_some()
        && i == URUK
        && input.dy() < 0
        && (!w.lit(b.cx(), b.cy() - px(1))
            || w.grid.get(to_tile(b.cx()), to_tile(b.cy() - px(1))) != crate::tiles::Tile::Holds);
    let b = &mut w.bodies[i];
    b.vx = input.dx() * px(1);
    b.vy = if stop { 0 } else { input.dy() * px(1) };
    if input.dx() != 0 {
        b.facing = input.dx();
    }
}

/// Ladders are for everyone with hands (not the panther); climbing holds are
/// Uruk's alone.
fn climbable(w: &World, i: usize, t: crate::tiles::Tile) -> bool {
    use crate::tiles::Tile;
    match t {
        Tile::Ladder => {
            !(i == FELYNA && w.heroes[FELYNA].form != Form::Elf) && !(i == ANDEAD && w.heroes[ANDEAD].braced)
        }
        // Nobody climbs holds they can't see.
        Tile::Holds => i == URUK && w.lit(w.bodies[i].cx(), w.bodies[i].cy()),
        _ => false,
    }
}

fn can_climb_here(w: &World, i: usize) -> bool {
    let b = &w.bodies[i];
    let (cx, cy) = (b.cx(), b.cy());
    climbable(w, i, w.grid.get(to_tile(cx), to_tile(cy)))
        || climbable(w, i, w.grid.get(to_tile(cx), to_tile(b.y + px(2))))
}

fn interact_carry(w: &mut World, i: usize) {
    if w.bodies[i].carrying.is_some() {
        let power = release_power(w, i);
        if i == URUK && !w.bodies[i].grounded && w.bodies[i].vy < 0 && power > 0 {
            w.heroes[i].auto_release = true;
        } else {
            throw(w, i);
        }
        return;
    }
    if let Some(l) = lever_at(w, i) {
        pull(w, i, l);
        return;
    }
    if let Some(j) = find_liftable(w, i) {
        pick_up(w, i, j);
    }
}

fn uruk_actions(w: &mut World) {
    if w.pressed(URUK, Buttons::INTERACT) {
        interact_carry(w, URUK);
    }
    // Chalk Bullet: a fistful of chalk, thrown hard. Knocks a rat out cold; costs 1 Swoll.
    if w.pressed(URUK, Buttons::ATTACK)
        && w.knows(Ability::ChalkBullet)
        && w.heroes[URUK].cooldown == 0
        && spend(w, URUK)
    {
        w.heroes[URUK].cooldown = 20;
        let b = &w.bodies[URUK];
        let (x, y, f) = (b.cx() + b.facing * px(8), b.y + px(8), b.facing);
        let id = w.alloc_id();
        w.projectiles.push(Projectile {
            id,
            kind: ProjKind::Chalk,
            x,
            y,
            vx: f * px(4),
            vy: 0,
            life: 40,
            target: None,
            button: None,
            owner: URUK as u16,
            frozen: false,
            alive: true,
        });
        w.emit_at(Ev::Chalk, URUK);
    }
    if w.pressed(URUK, Buttons::A1) {
        swoll_aura(w);
    }
    if w.pressed(URUK, Buttons::A2) {
        command(w);
    }
}

/// Swoll Aura: every downed hero in range gets up on the spot, for 1 Swoll.
fn swoll_aura(w: &mut World) {
    let (ux, uy) = (w.bodies[URUK].cx(), w.bodies[URUK].cy());
    let in_range: Vec<usize> = (0..4)
        .filter(|&h| {
            let b = &w.bodies[h];
            let (dx, dy) = ((b.cx() - ux) as i64, (b.cy() - uy) as i64);
            w.heroes[h].downed && !b.frozen && dx * dx + dy * dy <= (AURA_RANGE as i64).pow(2)
        })
        .collect();
    if in_range.is_empty() {
        w.say(URUK, "Nobody needs a spot.", 60);
        return;
    }
    if !spend(w, URUK) {
        return;
    }
    for h in in_range {
        revive(w, h);
        w.emit_at(Ev::Revive(h as u16), h);
    }
    w.emit_at(Ev::Heal, URUK);
    w.say(URUK, "FEEL THE SWOLL!", 60);
}

/// MLM Pitch, while {A3} is held: Uruk stands still and pitches, and every awake gym rat (and
/// Logan) in earshot stops to listen, stunned, until a moment after he stops. Free.
fn mlm_pitch(w: &mut World) {
    const LINES: [&str; 4] = [
        "Have you heard about UPLINK?",
        "Be your own boss, bro!",
        "It's not a pyramid. It's a triangle.",
        "Sign up two friends...",
    ];
    let started = !w.heroes[URUK].pitching;
    w.heroes[URUK].pitching = true;
    if started || w.tick.is_multiple_of(120) {
        let line = LINES[(w.tick / 120) as usize % LINES.len()];
        // While you hold the pitch yourself, every tick counts as `started` and re-says the
        // line (which keeps its bubble up); only a new line gets a sound, or it echoes.
        let new = !w.speech.iter().any(|s| s.body as usize == URUK && s.text == line);
        w.say(URUK, line, 100);
        if new {
            w.emit_at(Ev::Pitch, URUK);
        }
    }
    let (ux, uy) = (w.bodies[URUK].cx(), w.bodies[URUK].cy());
    for j in FIRST_ENTITY..w.bodies.len() {
        let b = &w.bodies[j];
        if matches!(b.kind, Kind::Squeak(_)) {
            crate::squeak::hear_pitch(w, j);
            continue;
        }
        if matches!(b.kind, Kind::Spotter(_)) {
            let (dx, dy) = ((b.cx() - ux) as i64, (b.cy() - uy) as i64);
            if dx * dx + dy * dy <= (PITCH_RANGE as i64).pow(2) && w.los(ux, uy, b.cx(), b.cy()) {
                crate::spotters::hear_pitch(w, j);
            }
            continue;
        }
        if !b.is_awake_enemy() || !b.hears_pitches() || b.flight.is_some() {
            continue;
        }
        let (dx, dy) = ((b.cx() - ux) as i64, (b.cy() - uy) as i64);
        if dx * dx + dy * dy > (PITCH_RANGE as i64).pow(2) {
            continue;
        }
        let fresh = w.bodies[j].stun == 0;
        w.bodies[j].stun = w.bodies[j].stun.max(PITCH_HOLD);
        w.bodies[j].vx = 0;
        if fresh {
            w.say(j, "...go on.", 60);
        }
    }
}

/// "ANDEAD! STOP! / HERE! / HEEL!" Free: Uruk just yells.
fn command(w: &mut World) {
    w.emit_at(Ev::Command, URUK);
    let a = &mut w.heroes[ANDEAD];
    if a.charge != Charge::Idle {
        a.charge = Charge::Idle;
        a.calm = 180;
        w.bodies[ANDEAD].vx = 0;
        w.say(URUK, "ANDEAD! STOP!", 60);
        w.say(ANDEAD, "...hrrm.", 40);
        return;
    }
    if a.goto.is_none() && !a.anchored {
        a.goto = Some(w.bodies[URUK].cx());
        w.say(URUK, "ANDEAD! HERE!", 60);
    } else {
        a.goto = None;
        a.anchored = false;
        w.say(URUK, "ANDEAD! HEEL!", 60);
    }
    if w.heroes[ANDEAD].braced {
        toggle_brace(w);
    }
}

/// Resize Andead around his feet, sliding up to half a tile sideways if a wall is in the way.
/// Returns false (and leaves him alone) if there's no room at all, e.g. under a low ceiling.
fn resize_andead(w: &mut World, width: i32, height: i32) -> bool {
    let b = &w.bodies[ANDEAD];
    let (cx, bottom) = (b.cx(), b.bottom());
    for nudge in [0, 1, -1, 2, -2, 3, -3, 4, -4, 5, -5, 6, -6, 7, -7, 8, -8] {
        let x = cx - width * SUB / 2 + px(nudge);
        if !w.rect_blocked((x, bottom - px(height), x + px(width), bottom), false) {
            let b = &mut w.bodies[ANDEAD];
            b.resize_feet(width, height);
            b.x = x;
            return true;
        }
    }
    false
}

pub(crate) fn toggle_brace(w: &mut World) {
    let braced = w.heroes[ANDEAD].braced;
    if braced {
        if !resize_andead(w, 16, ANDEAD_H) {
            return;
        }
    } else {
        if !resize_andead(w, 18, ANDEAD_BRACED_H) {
            return;
        }
        w.bodies[ANDEAD].vx = 0;
        w.say(ANDEAD, "(back day)", 40);
    }
    w.heroes[ANDEAD].braced = !braced;
    w.emit_at(Ev::Pickup(ANDEAD as u16), ANDEAD);
}

/// Andead doesn't lift or throw (Uruk does): his {INTERACT} pulls levers, stiff ones too, and
/// hauls a downed Uruk. Rage powers SMASH.
fn andead_actions(w: &mut World) {
    if w.pressed(ANDEAD, Buttons::INTERACT) {
        if w.heroes[ANDEAD].hauling {
            stop_haul(w, None);
            return;
        }
        if w.heroes[ANDEAD].hooked.is_some() {
            unhook(w);
            return;
        }
        if can_haul(w) {
            w.heroes[ANDEAD].hauling = true;
            w.emit_at(Ev::Pickup(ANDEAD as u16), URUK);
            w.say(ANDEAD, "hrrng. GAINS.", 50);
            return;
        }
        if let Some(c) = hookable(w) {
            let dx = w.bodies[c].x - w.bodies[ANDEAD].x;
            w.heroes[ANDEAD].hooked = Some(c as u16);
            w.heroes[ANDEAD].hook_dx = dx;
            w.emit_at(Ev::Pickup(c as u16), ANDEAD);
            w.say(ANDEAD, "HOOKS.", 40);
            return;
        }
        if let Some(l) = lever_at(w, ANDEAD) {
            pull(w, ANDEAD, l);
        }
    }
    if w.heroes[ANDEAD].hauling || w.heroes[ANDEAD].hooked.is_some() {
        return;
    }
    if w.pressed(ANDEAD, Buttons::A1) && w.bodies[ANDEAD].grounded {
        toggle_brace(w);
        return;
    }
    if w.pressed(ANDEAD, Buttons::ATTACK) && w.heroes[ANDEAD].cooldown == 0 && spend(w, ANDEAD) {
        w.heroes[ANDEAD].cooldown = 34;
        w.heroes[ANDEAD].action = 12;
        w.say(ANDEAD, "SMASH!", 30);
    }
    if w.heroes[ANDEAD].action == 1 {
        smash(w);
    }
    if w.heroes[ANDEAD].action > 0 {
        w.bodies[ANDEAD].vx = 0;
    }
}

/// Logan's Meathooks: a heavy thing right in front of Andead, on the same floor.
pub fn hookable(w: &World) -> Option<usize> {
    if !w.knows(Ability::Meathooks) {
        return None;
    }
    let a = &w.bodies[ANDEAD];
    let ah = &w.heroes[ANDEAD];
    if !a.grounded || ah.braced || ah.climbing || ah.hauling || ah.charge != Charge::Idle || a.frozen {
        return None;
    }
    let r = if a.facing > 0 {
        (a.right(), a.y, a.right() + px(6), a.bottom())
    } else {
        (a.x - px(6), a.y, a.x, a.bottom())
    };
    (FIRST_ENTITY..w.bodies.len()).find(|&j| {
        let c = &w.bodies[j];
        matches!(c.kind, Kind::Crate(_))
            && c.alive
            && c.grounded
            && !c.frozen
            && c.overlaps_rect(r)
            && (c.bottom() - a.bottom()).abs() <= px(4)
    })
}

pub fn unhook(w: &mut World) {
    if let Some(c) = w.heroes[ANDEAD].hooked.take() {
        w.bodies[c as usize].vx = 0;
    }
}

/// Hooked: the crate moves at Andead's pace, dragged or pushed.
fn hook(w: &mut World) {
    let Some(c) = w.heroes[ANDEAD].hooked else { return };
    let c = c as usize;
    let (a, b) = (&w.bodies[ANDEAD], &w.bodies[c]);
    let ok = !w.heroes[ANDEAD].downed
        && !a.frozen
        && !b.frozen
        && a.carried_by.is_none()
        && a.flight.is_none()
        && b.alive
        && (b.x - a.x - w.heroes[ANDEAD].hook_dx).abs() <= px(6)
        && (b.bottom() - a.bottom()).abs() <= px(4);
    if !ok {
        unhook(w);
        return;
    }
    w.bodies[c].vx = w.bodies[ANDEAD].vx;
}

/// The Staff of the Necrotrainer: an asleep skeleton rat (a bone pile) right in front of Otto.
pub fn bone_pile(w: &World) -> Option<usize> {
    let o = &w.bodies[OTTO];
    let r = if o.facing > 0 {
        (o.cx(), o.y - px(4), o.right() + tiles(1), o.bottom() + px(2))
    } else {
        (o.x - tiles(1), o.y - px(4), o.cx(), o.bottom() + px(2))
    };
    (FIRST_ENTITY..w.bodies.len()).find(|&j| {
        let b = &w.bodies[j];
        b.alive && b.is_skeleton() && b.asleep && b.carried_by.is_none() && b.flight.is_none() && b.overlaps_rect(r)
    })
}

const MINION_NAMES: [&str; 5] = ["Sklevis Pressley", "Skelly Clarkson", "Bone Jovi", "Bonald McBonald", "Lady Jawjaw"];
pub const MINION_WEIGHT: i32 = 600;
const MINION_SPEED: i32 = 128;

fn raise(w: &mut World, j: usize) {
    for k in FIRST_ENTITY..w.bodies.len() {
        if matches!(w.bodies[k].kind, Kind::Minion(_)) {
            crumble(w, k);
        }
    }
    let Kind::Rat(r) = &w.bodies[j].kind else { return };
    let rat = r.name.clone();
    let name = MINION_NAMES[w.rng.below(MINION_NAMES.len() as u32) as usize].to_string();
    let f = w.bodies[OTTO].facing;
    let b = &mut w.bodies[j];
    b.kind = Kind::Minion(MinionAi { name: name.clone(), rat, marching: true });
    b.asleep = false;
    b.facing = f;
    b.hp = 1;
    b.max_hp = 1;
    b.weight = MINION_WEIGHT;
    b.stun = 0;
    w.emit_at(Ev::Raise(j as u16), j);
    w.say(j, &format!("{name}, reporting!"), 60);
    w.say(OTTO, "RISE! (please?)", 50);
}

/// A minion takes one hit, then it's a bone pile again.
pub fn crumble(w: &mut World, i: usize) {
    let Kind::Minion(m) = &w.bodies[i].kind else { return };
    let ai = RatAi {
        state: RatState::Patrol,
        cooldown: 0,
        name: m.rat.clone(),
        target: None,
        plated: false,
        skeleton: true,
        chained: false,
    };
    w.drop_carried(i);
    if let Some(c) = w.bodies[i].carried_by {
        w.drop_carried(c as usize);
    }
    let b = &mut w.bodies[i];
    b.kind = Kind::Rat(ai);
    b.hp = 2;
    b.max_hp = 2;
    b.weight = crate::world::RAT_WEIGHT;
    b.vx = 0;
    b.asleep = false;
    crate::enemies::put_to_sleep(w, i);
    w.emit_at(Ev::Crumble(i as u16), i);
}

/// Raised skeletons march straight ahead until something stops them.
fn minions(w: &mut World) {
    for i in FIRST_ENTITY..w.bodies.len() {
        let b = &w.bodies[i];
        let Kind::Minion(m) = &b.kind else { continue };
        if !b.alive || b.frozen {
            continue;
        }
        if b.carried_by.is_some() {
            if let Kind::Minion(m) = &mut w.bodies[i].kind {
                m.marching = true;
            }
            continue;
        }
        if b.flight.is_some() || !b.grounded || b.stun > 0 {
            continue;
        }
        let marching = m.marching;
        let b = &mut w.bodies[i];
        b.vx = if marching { b.facing * MINION_SPEED } else { approach(b.vx, 0, 48) };
    }
}

fn smash(w: &mut World) {
    if w.knows(Ability::Hammer) {
        let a = &w.bodies[ANDEAD];
        let (x, y) = (a.cx(), a.bottom());
        for b in &mut w.bodies[FIRST_ENTITY..] {
            if b.alive
                && !b.frozen
                && b.carried_by.is_none()
                && matches!(b.kind, Kind::Plate | Kind::Crate(_))
                && (b.cx() - x).abs() <= tiles(4)
                && (b.bottom() - y).abs() <= tiles(1)
            {
                b.vy = -px(4);
                b.vx = (b.cx() - x).signum() * px(2);
                b.facing = -b.facing;
            }
        }
    }
    let b = &w.bodies[ANDEAD];
    let r = if b.facing > 0 {
        (b.right() - px(4), b.y - px(4), b.right() + px(18), b.bottom())
    } else {
        (b.x - px(18), b.y - px(4), b.x + px(4), b.bottom())
    };
    let (f, cx, cy) = (b.facing, b.cx(), b.cy());
    w.emit(Ev::Smash, to_px((r.0 + r.2) / 2), to_px(r.3) - 6);
    for ty in to_tile(r.1)..=to_tile(r.3 - 1) {
        for tx in to_tile(r.0)..=to_tile(r.2 - 1) {
            if w.grid.get(tx, ty) == crate::tiles::Tile::Cracked {
                w.break_tile(tx, ty);
            }
        }
    }
    for li in 0..w.levers.len() {
        let l = &w.levers[li];
        if w.belay.as_ref().is_some_and(|b| b.lever == li) {
            continue;
        }
        if crate::body::rects_overlap(r, (tiles(l.tx), tiles(l.ty), tiles(l.tx + 1), tiles(l.ty + 1))) {
            toggle_lever(w, li);
        }
    }
    for j in FIRST_ENTITY..w.bodies.len() {
        if w.bodies[j].alive && (w.bodies[j].is_enemy() || w.bodies[j].is_dummy()) && w.bodies[j].overlaps_rect(r) {
            w.hurt(j, ANDEAD_HIT, Some((f * px(3), -px(2))));
            w.bodies[j].stun = 60;
        }
    }
    w.noise(cx, cy, 4);
}

/// Exchange feet, keeping held items and pressure-plate weight at the new positions.
/// A failed swap (including a mousehole too small for the elf) costs nothing.
fn telefart(w: &mut World) {
    let (f, j) = (&w.bodies[FELYNA], &w.bodies[JIMOTHY]);
    let ready = |b: &Body| b.alive && b.grounded && !b.frozen && b.flight.is_none() && b.carried_by.is_none();
    let fits = |a: &Body, b: &Body| {
        let x = b.cx() - px(a.w) / 2;
        !w.rect_blocked((x, b.bottom() - px(a.h), x + px(a.w), b.bottom()), false)
    };
    if !ready(f) || !ready(j) || !fits(f, j) || !fits(j, f) {
        w.say(FELYNA, "Pfft. Both feet down. Room for an elf!", 75);
        w.emit_at(Ev::Fizzle, FELYNA);
        return;
    }
    let ends = [(f.cx(), f.bottom()), (j.cx(), j.bottom())];
    if !spend(w, FELYNA) {
        return;
    }
    for (i, (x, y)) in [JIMOTHY, FELYNA].into_iter().zip(ends) {
        let b = &mut w.bodies[i];
        b.x = x - px(b.w) / 2;
        b.y = y - px(b.h);
        b.vx = 0;
        b.vy = 0;
        b.support = Support::None;
        w.emit_at(Ev::Toot(0), i);
        w.noise(x, y - px(6), 7);
    }
    w.heroes[FELYNA].familiar = false;
    w.say(FELYNA, "PFFRT!", 42);
}

fn felyna_actions(w: &mut World) {
    let form = w.heroes[FELYNA].form;
    if w.pressed(FELYNA, Buttons::A3) {
        shift(w);
        return;
    }
    match form {
        Form::Elf => {
            if w.pressed(FELYNA, Buttons::INTERACT) {
                if let Some(l) = lever_at(w, FELYNA) {
                    pull(w, FELYNA, l);
                } else if w.bodies[FELYNA].grounded && w.held(FELYNA, Buttons::DOWN) && w.knows(Ability::Pete) {
                    summon(w, PETE, FELYNA);
                    w.say(FELYNA, "Sweet Pete! Glow, baby.", 50);
                } else if w.bodies[FELYNA].grounded {
                    if w.bodies[JIMOTHY].alive {
                        dismiss_familiar(w, JIMOTHY);
                    }
                    summon(w, JIMOTHY, FELYNA);
                    w.say(FELYNA, "Jimothy! Go!", 40);
                }
            }
            if w.pressed(FELYNA, Buttons::ATTACK) {
                spell(w, belch);
            }
            if w.pressed(FELYNA, Buttons::A1) {
                spell(w, fartflame);
            }
            if w.pressed(FELYNA, Buttons::A2) && w.knows(Ability::SleepingGas) {
                spell(w, sleep_gas);
            }
        }
        Form::Panther => {
            if w.pressed(FELYNA, Buttons::INTERACT)
                && let Some(l) = lever_at(w, FELYNA)
            {
                pull(w, FELYNA, l);
            }
            if w.pressed(FELYNA, Buttons::ATTACK) && w.bodies[FELYNA].grounded && w.heroes[FELYNA].cooldown == 0 {
                let f = w.bodies[FELYNA].facing;
                w.bodies[FELYNA].vx = f * px(4);
                w.bodies[FELYNA].vy = -pxf(40);
                w.heroes[FELYNA].action = 24;
                w.heroes[FELYNA].cooldown = 30;
                w.emit_at(Ev::Jump(FELYNA as u16), FELYNA);
            }
        }
    }
}

fn spell(w: &mut World, f: fn(&mut World)) {
    if spend(w, FELYNA) {
        f(w);
    }
}

/// Spend one resource pip, or grumble and fizzle when there are none left.
fn spend(w: &mut World, h: usize) -> bool {
    if w.heroes[h].pips > 0 {
        w.heroes[h].pips -= 1;
        return true;
    }
    out_of_pips(w, h);
    false
}

fn out_of_pips(w: &mut World, h: usize) {
    let line = match h {
        URUK => "Out of Swoll! Need protein.",
        ANDEAD => "...hrrm. HUNGRY. (no Rage)",
        FELYNA => "*squeak* (out of gas)",
        _ => "Battery's dead! Outlet? Coffee?",
    };
    w.say(h, line, 70);
    w.emit_at(Ev::Fizzle, h);
}

fn front_box(b: &Body, w: i32, h: i32) -> (i32, i32, i32, i32) {
    let cy = b.cy();
    if b.facing > 0 {
        (b.cx(), cy - h / 2, b.cx() + w, cy + h / 2)
    } else {
        (b.cx() - w, cy - h / 2, b.cx(), cy + h / 2)
    }
}

/// Farts come out of her back: a box behind her, at seat height.
fn rear_box(b: &Body, w: i32, h: i32) -> (i32, i32, i32, i32) {
    let y = b.bottom() - px(8);
    if b.facing > 0 { (b.cx() - w, y - h / 2, b.cx(), y + h / 2) } else { (b.cx(), y - h / 2, b.cx() + w, y + h / 2) }
}

/// Belches come out of the front.
fn belch(w: &mut World) {
    let v = w.rng.below(6) as u8;
    let b = &w.bodies[FELYNA];
    let (r, f, cx, cy) = (front_box(b, px(64), px(48)), b.facing, b.cx(), b.cy());
    w.emit_at(Ev::Belch(v), FELYNA);
    w.noise(cx, cy, 6);
    for j in 0..w.bodies.len() {
        if j == FELYNA {
            continue;
        }
        let o = &w.bodies[j];
        if !o.alive || o.frozen || o.carried_by.is_some() || !o.overlaps_rect(r) {
            continue;
        }
        let light = matches!(o.kind, Kind::Plate) && o.weight <= 250;
        let rat = matches!(o.kind, Kind::Rat(_));
        if light || rat {
            let o = &mut w.bodies[j];
            o.vx = f * px(3);
            o.vy = -px(2);
            o.flight = Some(Flight { thrower: None, t: 0, pushed: true });
            // A Bro Rat's plate takes the sting: shoved, but not dazed enough for Uruk to grab.
            if rat && !o.is_plated() {
                o.stun = 30;
            }
        }
    }
    crate::spotters::belch(w, r, f);
    crate::squeak::belch(w, r);
    crate::mechs::press_targets_in(w, r, crate::room::Hit::Gust);
}

/// A fart lit on the way out: it burns what's behind her.
fn fartflame(w: &mut World) {
    let b = &w.bodies[FELYNA];
    let (r, cx, cy) = (rear_box(b, px(48), px(24)), b.cx() - b.facing * px(24), b.bottom() - px(8));
    w.emit_at(Ev::Flame, FELYNA);
    w.noise(cx, cy, 3);
    for ty in to_tile(r.1)..=to_tile(r.3 - 1) {
        for tx in to_tile(r.0)..=to_tile(r.2 - 1) {
            match w.grid.get(tx, ty) {
                crate::tiles::Tile::Web => {
                    w.grid.set(tx, ty, crate::tiles::Tile::Empty);
                    w.emit(Ev::Break, tx * 16 + 8, ty * 16 + 8);
                }
                crate::tiles::Tile::Rope => burn_rope(w, tx, ty),
                _ => {}
            }
        }
    }
    let ignite: Vec<usize> = (0..w.clouds.len()).filter(|&c| rects_overlap(w.clouds[c].rect(), r)).collect();
    for &c in ignite.iter().rev() {
        let (x, y) = (w.clouds[c].x, w.clouds[c].y);
        w.clouds.remove(c);
        crate::enemies::explode(w, x, y);
    }
    for j in FIRST_ENTITY..w.bodies.len() {
        if w.bodies[j].alive
            && (w.bodies[j].is_enemy() || w.bodies[j].is_dummy())
            && w.bodies[j].overlaps_rect(r)
            && !w.hurt(j, 1, None)
        {
            crate::spotters::flame_fizzled(w, j);
        }
    }
}

/// Fire runs up and down a rope: the whole connected run burns away.
fn burn_rope(w: &mut World, tx: i32, ty: i32) {
    let mut todo = vec![(tx, ty)];
    while let Some((x, y)) = todo.pop() {
        if w.grid.get(x, y) != crate::tiles::Tile::Rope {
            continue;
        }
        w.grid.set(x, y, crate::tiles::Tile::Empty);
        w.emit(Ev::RopeBurn, x * 16 + 8, y * 16 + 8);
        todo.extend([(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]);
    }
}

/// A slow, sleepy fart: the cloud hangs behind her.
fn sleep_gas(w: &mut World) {
    let b = &w.bodies[FELYNA];
    let (x, y) = (b.cx() - b.facing * px(32), b.cy());
    w.clouds.push(Cloud { x, y, ttl: 360 });
    w.emit(Ev::SleepGas, to_px(x), to_px(y));
}

fn shift(w: &mut World) {
    let b = &w.bodies[FELYNA];
    if !b.grounded {
        return;
    }
    let cur = w.heroes[FELYNA].form;
    let next = if w.held(FELYNA, Buttons::DOWN) {
        Form::Elf
    } else {
        match cur {
            Form::Elf => Form::Panther,
            Form::Panther => Form::Elf,
        }
    };
    if next == cur {
        return;
    }
    let (nw, nh) = next.size();
    let r = (b.cx() - nw * SUB / 2, b.bottom() - nh * SUB, b.cx() + nw * SUB / 2, b.bottom());
    if w.rect_blocked(r, false) {
        w.say(FELYNA, "No room to shift!", 50);
        w.emit_at(Ev::ShiftFail, FELYNA);
        return;
    }
    w.heroes[FELYNA].form = next;
    w.bodies[FELYNA].resize_feet(nw, nh);
    w.bodies[FELYNA].weight = next.weight();
    w.emit_at(Ev::Shift(next as u8), FELYNA);
    if next == Form::Elf {
        let v = w.rng.below(8) as u8;
        let b = &w.bodies[FELYNA];
        let (x, y) = (b.cx() - b.facing * px(6), b.bottom());
        w.emit_at(Ev::Toot(v), FELYNA);
        w.say(FELYNA, "*TOOT* ...sorry. Nature.", 70);
        w.noise(x, y, 7);
    }
}

pub fn freeze_candidates(w: &World) -> Vec<Target> {
    let o = &w.bodies[OTTO];
    let (ox, oy) = (o.cx(), o.cy());
    let mut v: Vec<(i64, Target)> = Vec::new();
    for j in 0..w.bodies.len() {
        let b = &w.bodies[j];
        if j == OTTO || !b.alive || b.is_armored() || matches!(b.kind, Kind::Clippy) {
            continue;
        }
        if matches!(b.kind,Kind::Object(o) if !o.freezable()) {
            continue;
        }
        if matches!(&b.kind, Kind::Boulder(r) if !r.falling) {
            continue;
        }
        let d = dist2(ox, oy, b.cx(), b.cy());
        if d <= (AIM_RANGE as i64).pow(2) {
            v.push((d, Target::Body(j as u16)));
        }
    }
    for p in &w.projectiles {
        if p.alive && p.kind == ProjKind::Arrow {
            let d = dist2(ox, oy, p.x, p.y);
            if d <= (AIM_RANGE as i64).pow(2) {
                v.push((d, Target::Arrow(p.id)));
            }
        }
    }
    v.sort_by_key(|(d, t)| (*d, target_key(*t)));
    v.into_iter().map(|(_, t)| t).collect()
}

pub fn bubble_candidates(w: &World) -> Vec<Target> {
    let o = &w.bodies[OTTO];
    let (ox, oy) = (o.cx(), o.cy());
    // Any hero who's up, and Jimothy when he's out (a sheeted raccoon makes a fine fastball).
    let jim = w.bodies[JIMOTHY].alive.then_some(JIMOTHY);
    let mut v: Vec<(i64, Target)> = (0..4)
        .filter(|&h| !w.heroes[h].downed)
        .chain(jim)
        .map(|h| {
            let b = &w.bodies[h];
            // Prefer others over self by default.
            let d = if h == OTTO { i64::MAX / 2 } else { dist2(ox, oy, b.cx(), b.cy()) };
            (d, Target::Body(h as u16))
        })
        .collect();
    v.sort_by_key(|(d, t)| (*d, target_key(*t)));
    v.into_iter().map(|(_, t)| t).collect()
}

fn target_key(t: Target) -> u64 {
    match t {
        Target::Body(b) => b as u64,
        Target::Arrow(a) => (1 << 32) | a as u64,
    }
}

pub fn dist2(x0: i32, y0: i32, x1: i32, y1: i32) -> i64 {
    let (dx, dy) = ((x1 - x0) as i64, (y1 - y0) as i64);
    dx * dx + dy * dy
}

fn otto_actions(w: &mut World) {
    // Aiming (hold A1 = Protect Sheet, hold A2 = Freeze Panes, release to cast).
    if let Some(aim) = w.heroes[OTTO].aim {
        let (btn, list) = match aim.kind {
            AimKind::Bubble => (Buttons::A1, bubble_candidates(w)),
            AimKind::Freeze => (Buttons::A2, freeze_candidates(w)),
        };
        let mut idx = aim.target.and_then(|t| list.iter().position(|x| *x == t));
        if idx.is_none() && !list.is_empty() {
            idx = Some(0);
        }
        if let Some(k) = idx
            && !list.is_empty()
        {
            let n = list.len();
            let k = if w.pressed(OTTO, Buttons::RIGHT) {
                (k + 1) % n
            } else if w.pressed(OTTO, Buttons::LEFT) {
                (k + n - 1) % n
            } else {
                k
            };
            idx = Some(k);
        }
        let target = idx.map(|k| list[k]);
        w.heroes[OTTO].aim = Some(Aim { kind: aim.kind, target });
        if !w.held(OTTO, btn) {
            w.heroes[OTTO].aim = None;
            if let Some(t) = target {
                match aim.kind {
                    AimKind::Bubble => cast_bubble(w, t),
                    AimKind::Freeze => cast_freeze(w, t),
                }
            }
        }
        return;
    }
    if w.pressed(OTTO, Buttons::A1) && w.held(OTTO, Buttons::DOWN) && w.bodies[OTTO].grounded && w.knows(Ability::Slide)
    {
        slide(w);
        return;
    }
    if w.pressed(OTTO, Buttons::A1) && w.knows(Ability::ProtectSheet) {
        if w.heroes[OTTO].pips == 0 {
            out_of_pips(w, OTTO);
            return;
        }
        let t = bubble_candidates(w).first().copied();
        w.heroes[OTTO].aim = Some(Aim { kind: AimKind::Bubble, target: t });
        return;
    }
    if w.pressed(OTTO, Buttons::A2) && w.knows(Ability::FreezePanes) {
        if w.heroes[OTTO].pips == 0 && w.heroes[OTTO].frozen.is_none() {
            out_of_pips(w, OTTO);
            return;
        }
        let list = freeze_candidates(w);
        let t = w.heroes[OTTO].frozen.filter(|f| list.contains(f)).or(list.first().copied());
        w.heroes[OTTO].aim = Some(Aim { kind: AimKind::Freeze, target: t });
        return;
    }
    if w.bodies[OTTO].carried_by.is_some() || w.bodies[OTTO].flight.is_some() {
        if w.pressed(OTTO, Buttons::ATTACK) {
            slicer(w);
        }
        return;
    }
    if w.pressed(OTTO, Buttons::A3)
        && w.bodies[OTTO].grounded
        && w.held(OTTO, Buttons::DOWN)
        && w.knows(Ability::Staff)
        && let Some(j) = bone_pile(w)
    {
        if spend(w, OTTO) {
            raise(w, j);
        }
        return;
    }
    if w.pressed(OTTO, Buttons::A3) && w.bodies[OTTO].grounded {
        if !spend(w, OTTO) {
            return;
        }
        summon(w, CLIPPY, OTTO);
        w.say(OTTO, "I summon CLIPPY!", 50);
        return;
    }
    if w.pressed(OTTO, Buttons::INTERACT)
        && let Some(l) = lever_at(w, OTTO)
    {
        pull(w, OTTO, l);
    }
    if w.pressed(OTTO, Buttons::ATTACK) {
        slicer(w);
    }
}

/// Tiles of floor a PowerPoint Slide greases: Otto's own and this many more ahead.
pub const GREASE_AHEAD: i32 = 4;

/// The floor patch Otto would grease from where he stands: the row under his feet, from his
/// tile forward while there's open floor.
pub fn grease_patch(w: &World) -> Option<crate::world::Grease> {
    let o = &w.bodies[OTTO];
    let ty = to_tile(o.bottom());
    let f = if o.facing < 0 { -1 } else { 1 };
    let x = to_tile(o.cx());
    let floor = |x: i32| w.grid.get(x, ty).blocks(false) && !w.grid.get(x, ty - 1).blocks(false);
    if !floor(x) {
        return None;
    }
    let mut end = x;
    while (end - x).abs() < GREASE_AHEAD && floor(end + f) {
        end += f;
    }
    Some(crate::world::Grease { ty, x0: x.min(end), x1: x.max(end) })
}

/// PowerPoint Slide: grease the floor ahead (1 Battery, one patch at a time). Only Andead's
/// charge cares: on grease it slides right through whatever it hits.
fn slide(w: &mut World) {
    let Some(g) = grease_patch(w) else {
        w.say(OTTO, "Nothing here to grease.", 50);
        w.emit_at(Ev::Fizzle, OTTO);
        return;
    };
    if !spend(w, OTTO) {
        return;
    }
    w.grease = Some(g);
    w.emit(Ev::Grease, (g.x0 + g.x1 + 1) * 8, g.ty * 16);
    w.say(OTTO, "Next slide!", 40);
}

fn cast_bubble(w: &mut World, t: Target) {
    let Target::Body(j) = t else { return };
    let j = j as usize;
    if w.bodies[j].bubble {
        w.say(OTTO, "Already protected.", 40);
        return;
    }
    if !spend(w, OTTO) {
        return;
    }
    if let Some(old) = w.heroes[OTTO].bubble_on {
        w.bodies[old as usize].bubble = false;
    }
    w.bodies[j].bubble = true;
    w.heroes[OTTO].bubble_on = Some(j as u16);
    w.emit_at(Ev::Bubble(j as u16), j);
    w.say(OTTO, "Protect Sheet!", 40);
}

pub fn unfreeze(w: &mut World) {
    match w.heroes[OTTO].frozen.take() {
        Some(Target::Body(j)) => {
            let b = &mut w.bodies[j as usize];
            b.frozen = false;
            b.primed = false;
            b.vx = 0;
            b.vy = 0;
            w.emit_at(Ev::Unfreeze, j as usize);
        }
        Some(Target::Arrow(id)) => {
            if let Some(p) = w.projectiles.iter_mut().find(|p| p.id == id) {
                p.frozen = false;
                let (x, y) = (to_px(p.x), to_px(p.y));
                w.emit(Ev::Unfreeze, x, y);
            }
        }
        None => {}
    }
}

fn cast_freeze(w: &mut World, t: Target) {
    if w.heroes[OTTO].frozen == Some(t) {
        unfreeze(w);
        w.say(OTTO, "Unfreeze Panes.", 40);
        return;
    }
    if !spend(w, OTTO) {
        return;
    }
    unfreeze(w);
    w.heroes[OTTO].frozen = Some(t);
    w.say(OTTO, "Freeze Panes!", 40);
    match t {
        Target::Body(j) => {
            let j = j as usize;
            if w.bodies[j].carried_by.is_some() {
                w.bodies[j].primed = true;
                w.emit_at(Ev::Freeze, j);
                return;
            }
            freeze_body(w, j);
        }
        Target::Arrow(id) => {
            if let Some(p) = w.projectiles.iter_mut().find(|p| p.id == id) {
                p.frozen = true;
                let (x, y) = (to_px(p.x), to_px(p.y));
                w.emit(Ev::Freeze, x, y);
            }
        }
    }
}

pub fn freeze_body(w: &mut World, j: usize) {
    w.drop_carried(j);
    let b = &mut w.bodies[j];
    b.frozen = true;
    b.primed = false;
    b.vx = 0;
    b.vy = 0;
    b.flight = None;
    b.grounded = false;
    b.support = Support::None;
    if j < 4 {
        w.heroes[j].climbing = false;
        w.heroes[j].aim = None;
        w.heroes[j].auto_release = false;
        if j == ANDEAD {
            w.heroes[ANDEAD].charge = Charge::Idle;
        }
    }
    if j == JIMOTHY || j == CLIPPY {
        // Frozen familiars release their owner.
        if j == JIMOTHY {
            w.heroes[FELYNA].familiar = false;
        }
    }
    w.emit_at(Ev::Freeze, j);
}

pub fn dart_candidates(w: &World) -> Vec<(Option<u16>, Option<u16>)> {
    let o = &w.bodies[OTTO];
    let (ox, oy) = (o.cx(), o.cy());
    let mut v: Vec<(i64, Option<u16>, Option<u16>)> = Vec::new();
    for j in FIRST_ENTITY..w.bodies.len() {
        let b = &w.bodies[j];
        if !b.alive || !(b.is_enemy() || b.is_practice_dummy()) {
            continue;
        }
        let d = dist2(ox, oy, b.cx(), b.cy());
        if d <= (DART_RANGE as i64).pow(2) && w.los(ox, oy, b.cx(), b.cy()) {
            v.push((d, Some(j as u16), None));
        }
    }
    for (k, btn) in w.buttons.iter().enumerate() {
        if !btn.accepts(crate::room::Hit::Dart) || btn.pressed {
            continue;
        }
        let (bx, by) = (tiles(btn.tx) + px(8), tiles(btn.ty) + px(8));
        let d = dist2(ox, oy, bx, by);
        if d <= (DART_RANGE as i64).pow(2) && w.los(ox, oy, bx, by) {
            v.push((d + (1 << 40), None, Some(k as u16)));
        }
    }
    v.sort();
    v.into_iter().map(|(_, a, b)| (a, b)).collect()
}

fn slicer(w: &mut World) {
    if w.heroes[OTTO].cooldown > 0 {
        return;
    }
    if dart_candidates(w).is_empty() {
        w.say(OTTO, "No cells selected.", 40);
        w.emit_at(Ev::Fizzle, OTTO);
        return;
    }
    w.heroes[OTTO].cooldown = 40;
    w.heroes[OTTO].darts = (0, 3);
    w.say(OTTO, "Apply Slicer!", 40);
}

fn darts(w: &mut World) {
    let (t, n) = w.heroes[OTTO].darts;
    if n == 0 {
        return;
    }
    if t > 0 {
        w.heroes[OTTO].darts.0 = t - 1;
        return;
    }
    w.heroes[OTTO].darts = (6, n - 1);
    if w.heroes[OTTO].downed {
        return;
    }
    let Some(&(body, button)) = dart_candidates(w).first() else { return };
    let o = &w.bodies[OTTO];
    let (x, y, f) = (o.cx(), o.y + px(4), o.facing);
    let id = w.alloc_id();
    w.projectiles.push(Projectile {
        id,
        kind: ProjKind::Dart,
        x,
        y,
        vx: f * px(2),
        vy: -px(2),
        life: 240,
        target: body.map(Target::Body),
        button,
        owner: OTTO as u16,
        frozen: false,
        alive: true,
    });
    w.emit_at(Ev::Dart, OTTO);
}

fn familiar(w: &mut World, i: usize, owner: usize) {
    let fam = &w.bodies[i];
    if fam.frozen || fam.carried_by.is_some() {
        return;
    }
    let input = if w.heroes[owner].claimed { w.cur[owner] } else { Buttons::NONE };
    if i == PETE {
        crawl(w, input);
        return;
    }
    if i == CLIPPY {
        let s = speed(w, i);
        let b = &mut w.bodies[i];
        b.vx = approach(b.vx, input.dx() * s, 96);
        b.vy = approach(b.vy, input.dy() * s, 96);
        if input.dx() != 0 {
            b.facing = input.dx();
        }
    } else {
        if fam.flight.is_some() {
            return;
        }
        walk(w, i, input.dx());
        let b = &w.bodies[i];
        if w.pressed(owner, Buttons::JUMP) && b.grounded {
            w.bodies[i].vy = -jump_velocity(i);
            w.emit_at(Ev::Jump(i as u16), i);
        }
    }
    if w.pressed(owner, Buttons::INTERACT) {
        if w.bodies[i].carrying.is_some() {
            throw(w, i);
        } else if let Some(l) = lever_at(w, i) {
            pull(w, i, l);
        } else if i == CLIPPY && crate::mechs::press_targets_in(w, w.bodies[i].rect(), crate::room::Hit::Hand) {
        } else if let Some(j) = find_liftable(w, i) {
            pick_up(w, i, j);
        }
    }
}

/// Sweet Pete crawls over any surface (floors, walls, ceilings) but can't let go of it. He goes
/// the way along his surface that best matches the stick; into a wall he climbs it, off an edge he
/// wraps round it, and while the input doesn't change he keeps following the surface that way.
fn crawl(w: &mut World, input: Buttons) {
    const SIDES: [(i32, i32); 4] = [(0, 1), (0, -1), (-1, 0), (1, 0)];
    let s = speed(w, PETE);
    let b = &w.bodies[PETE];
    let (x, y, bw, bh) = (b.x, b.y, b.w * SUB, b.h * SUB);
    let rect = |x: i32, y: i32| (x, y, x + bw, y + bh);
    let blocked = |x: i32, y: i32| w.rect_blocked(rect(x, y), false);
    // A surface on side `n` (pointing from Pete to it), within a pixel.
    let side = |x: i32, y: i32, n: (i32, i32)| {
        let (x0, y0, x1, y1) = rect(x, y);
        let p = px(1);
        let q = match n {
            (0, 1) => (x0, y1, x1, y1 + p),
            (0, -1) => (x0, y0 - p, x1, y0),
            (-1, 0) => (x0 - p, y0, x0, y1),
            _ => (x1, y0, x1 + p, y1),
        };
        w.rect_blocked(q, false)
    };
    let stuck = |x: i32, y: i32| SIDES.iter().any(|&n| side(x, y, n));
    let i = (input.dx(), input.dy());
    let last = w.pete_dir;
    let same = w.heroes[FELYNA].claimed && w.cur[FELYNA] == w.prev[FELYNA];
    let tangents: Vec<(i32, i32)> =
        SIDES.iter().filter(|&&n| side(x, y, n)).flat_map(|&(nx, ny)| [(ny, nx), (-ny, -nx)]).collect();
    let dot = |t: (i32, i32)| t.0 * i.0 + t.1 * i.1;
    let dir = if i == (0, 0) {
        None
    } else if same && last != (0, 0) && tangents.contains(&last) {
        Some(last)
    } else {
        let best = tangents.iter().map(|&t| dot(t)).max().unwrap_or(0);
        if best <= 0 {
            // Pushing into his surface near its edge rolls him over the edge.
            SIDES
                .into_iter()
                .filter(|&n| side(x, y, n) && n.0 * i.0 + n.1 * i.1 > 0)
                .flat_map(|(nx, ny)| [(ny, nx), (-ny, -nx)])
                .find(|t| {
                    let (qx, qy) = (x + t.0 * px(4), y + t.1 * px(4));
                    !blocked(qx, qy) && !stuck(qx, qy)
                })
        } else if dot(last) == best && tangents.contains(&last) {
            Some(last)
        } else {
            tangents.into_iter().find(|&t| dot(t) == best)
        }
    };
    let mut to = (x, y);
    let mut went = (0, 0);
    if let Some(d) = dir {
        // The surface he's crawling along (perpendicular to `d`).
        let a = SIDES.into_iter().find(|&n| n.0 * d.0 + n.1 * d.1 == 0 && side(x, y, n)).unwrap_or((0, 1));
        let at = |m: i32| (x + d.0 * m, y + d.1 * m);
        let (tx, ty) = at(s);
        // Largest m in [lo, hi) for which `f` holds, given f(lo) and !f(hi).
        let search = |f: &dyn Fn(i32) -> bool| {
            let (mut lo, mut hi) = (0, s);
            while hi - lo > 1 {
                let mid = (lo + hi) / 2;
                if f(mid) {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            lo
        };
        if blocked(tx, ty) {
            // Inner corner: up to the obstacle, then away from the surface he was on.
            let m = search(&|m| {
                let (qx, qy) = at(m);
                !blocked(qx, qy)
            });
            let (mx, my) = at(m);
            let turn = (-a.0, -a.1);
            let (nx, ny) = (mx + turn.0 * (s - m), my + turn.1 * (s - m));
            if !blocked(nx, ny) {
                to = (nx, ny);
                went = turn;
            } else if m > 0 {
                to = (mx, my);
                went = d;
            }
        } else if !stuck(tx, ty) {
            // Outer corner: just past the edge, then round it onto the face below.
            let m = search(&|m| {
                let (qx, qy) = at(m);
                stuck(qx, qy)
            }) + 1;
            let (mx, my) = at(m);
            let r = (s - m).max(1);
            let (nx, ny) = (mx + a.0 * r, my + a.1 * r);
            if !blocked(nx, ny) && stuck(nx, ny) {
                to = (nx, ny);
                went = a;
            }
        } else {
            to = (tx, ty);
            went = d;
        }
    }
    // Head first: the sprite turns to lie belly-down on whatever he's stuck to (floor first, as
    // the view picks it).
    let on = SIDES.into_iter().find(|&n| side(to.0, to.1, n));
    w.pete_dir = went;
    let b = &mut w.bodies[PETE];
    b.x = to.0;
    b.y = to.1;
    b.vx = 0;
    b.vy = 0;
    let f = match on {
        Some((0, 1)) => went.0,
        Some((0, -1)) => -went.0,
        Some((-1, 0)) => went.1,
        Some(_) => -went.1,
        None => 0,
    };
    if f != 0 {
        w.bodies[PETE].facing = f;
    }
}

fn andead_ai(w: &mut World) {
    let a = ANDEAD;
    if w.heroes[a].slick && w.heroes[a].charge != Charge::Charging {
        // The slide's over, and so is the grease.
        w.heroes[a].slick = false;
        w.grease = None;
    }
    let b = &w.bodies[a];
    if w.heroes[a].downed || b.frozen || b.carried_by.is_some() || b.flight.is_some() {
        w.heroes[a].charge = Charge::Idle;
        return;
    }
    match w.heroes[a].charge {
        Charge::Idle => {
            if w.heroes[a].calm == 0
                && w.bodies[a].stun == 0
                && let Some(e) = charge_target(w)
            {
                if w.heroes[a].braced {
                    toggle_brace(w);
                    if w.heroes[a].braced {
                        // No headroom to stand up: he stays put, seething.
                        return;
                    }
                }
                let dir = (w.bodies[e].cx() - w.bodies[a].cx()).signum();
                w.heroes[a].charge = Charge::Windup(40);
                w.heroes[a].goto = None;
                w.heroes[a].anchored = false;
                w.bodies[a].facing = if dir == 0 { w.bodies[a].facing } else { dir };
                w.drop_carried(a);
                // Mid-haul he drops Uruk like a bad habit (and the hooks).
                stop_haul(w, None);
                unhook(w);
                w.emit_at(Ev::ChargeAlert, a);
                w.say(a, "!", 40);
                return;
            }
        }
        Charge::Windup(t) => {
            w.bodies[a].vx = 0;
            w.heroes[a].charge = if t <= 1 { Charge::Charging } else { Charge::Windup(t - 1) };
            return;
        }
        Charge::Charging => {
            if !w.heroes[a].slick && w.on_grease(a) {
                w.heroes[a].slick = true;
                w.emit_at(Ev::Slick, a);
                w.say(a, "WHOA-OA-OA!", 50);
            }
            let f = w.bodies[a].facing;
            w.bodies[a].vx = f * CHARGE_SPEED;
            // Crash through breakables ahead.
            let b = &w.bodies[a];
            let lead = if f > 0 { b.right() + CHARGE_SPEED } else { b.x - CHARGE_SPEED };
            let tx = to_tile(lead);
            for ty in to_tile(b.y)..=to_tile(b.bottom() - px(3)) {
                let t = w.grid.get(tx, ty);
                if matches!(t, crate::tiles::Tile::Cracked | crate::tiles::Tile::Mirror) {
                    w.break_tile(tx, ty);
                }
            }
            return;
        }
    }
    // Commanded "HERE!": walk to the spot regardless of who's driving.
    if let Some(gx) = w.heroes[a].goto {
        let dx = gx - w.bodies[a].cx();
        if dx.abs() <= px(3) || (w.bodies[a].wall != 0 && w.bodies[a].wall == dx.signum()) {
            w.heroes[a].goto = None;
            w.heroes[a].anchored = true;
            w.bodies[a].vx = 0;
        } else {
            let dir = dx.signum();
            if w.bodies[a].grounded && !ground_ahead(w, a, dir) {
                w.heroes[a].goto = None;
                w.heroes[a].anchored = true;
                w.bodies[a].vx = 0;
            } else {
                walk(w, a, dir);
            }
        }
        return;
    }
    if w.heroes[a].claimed || w.heroes[a].braced || w.heroes[a].anchored || w.heroes[URUK].downed {
        if !w.heroes[a].claimed {
            brake(w, a);
        }
        return;
    }
    // Loyal (dead) dog: follow Uruk.
    let dx = w.bodies[URUK].cx() - w.bodies[a].cx();
    if dx.abs() > tiles(2) {
        let dir = dx.signum();
        if w.bodies[a].grounded && !ground_ahead(w, a, dir) {
            brake(w, a);
            return;
        }
        walk(w, a, dir);
        if w.bodies[a].grounded && wall_ahead(w, a, dir) {
            w.bodies[a].vy = -jump_velocity(a);
            w.emit_at(Ev::Jump(a as u16), a);
        }
    } else {
        brake(w, a);
    }
}

pub fn charge_target(w: &World) -> Option<usize> {
    let a = &w.bodies[ANDEAD];
    let (ax, ay) = (a.cx(), a.bottom() - px(10));
    let mut best: Option<(i32, usize)> = None;
    for j in FIRST_ENTITY..w.bodies.len() {
        let e = &w.bodies[j];
        if !e.is_awake_enemy() || e.carried_by.is_some() || !w.lit(e.cx(), e.cy()) || !crate::squeak::visible(w, j) {
            continue;
        }
        let dx = (e.cx() - ax).abs();
        if dx > CHARGE_RANGE || (e.bottom() - a.bottom()).abs() > px(8) {
            continue;
        }
        if !w.los(ax, ay, e.cx(), e.bottom() - px(8)) {
            continue;
        }
        if best.is_none_or(|(d, _)| dx < d) {
            best = Some((dx, j));
        }
    }
    best.map(|(_, j)| j)
}

fn otto_flee(w: &mut World) {
    let o = &w.bodies[OTTO];
    if w.heroes[OTTO].downed || o.frozen || o.carried_by.is_some() || o.flight.is_some() {
        w.heroes[OTTO].fleeing = false;
        return;
    }
    let mut near: Option<(i32, usize)> = None;
    for j in FIRST_ENTITY..w.bodies.len() {
        let e = &w.bodies[j];
        let rat = matches!(e.kind, Kind::Rat(_) | Kind::Swarm(_)) || e.is_costume_up();
        if !rat || !e.is_awake_enemy() || e.carried_by.is_some() || !w.lit(e.cx(), e.cy()) {
            continue;
        }
        let dx = (e.cx() - o.cx()).abs();
        if (e.cy() - o.cy()).abs() > px(32) {
            continue;
        }
        if near.is_none_or(|(d, _)| dx < d) {
            near = Some((dx, j));
        }
    }
    let fleeing = w.heroes[OTTO].fleeing;
    match near {
        Some((d, j)) if d <= FLEE_TRIGGER || (fleeing && d <= FLEE_SAFE) => {
            if !fleeing {
                w.heroes[OTTO].fleeing = true;
                w.heroes[OTTO].aim = None;
                if w.bodies[CLIPPY].alive {
                    dismiss_familiar(w, CLIPPY);
                }
                w.emit_at(Ev::Flee, OTTO);
                w.say(OTTO, "NOPE NOPE NOPE", 60);
            }
            let dir = (w.bodies[OTTO].cx() - w.bodies[j].cx()).signum();
            let dir = if dir == 0 { -w.bodies[j].facing } else { dir };
            if !w.bodies[OTTO].grounded {
                return;
            }
            if !ground_ahead(w, OTTO, dir) || wall_ahead(w, OTTO, dir) {
                w.bodies[OTTO].vx = 0;
                w.bodies[OTTO].facing = -dir;
                return;
            }
            w.bodies[OTTO].vx = dir * pxf(24);
            w.bodies[OTTO].facing = dir;
        }
        _ => {
            if fleeing {
                w.heroes[OTTO].fleeing = false;
                w.bodies[OTTO].vx = 0;
            }
        }
    }
}

/// After movement: flights, apex releases, primed freezes, pits, charge impacts, tethers.
pub fn post_physics(w: &mut World) {
    // Auto-release at the apex of Uruk's jump.
    if w.heroes[URUK].auto_release {
        let b = &w.bodies[URUK];
        if b.carrying.is_none() {
            w.heroes[URUK].auto_release = false;
        } else if b.vy >= 0 || b.grounded {
            throw(w, URUK);
        }
    }
    for i in 0..w.bodies.len() {
        let b = &w.bodies[i];
        if !b.alive {
            continue;
        }
        if b.primed && b.flight.is_some() && b.vy >= 0 {
            freeze_body(w, i);
            continue;
        }
        if let Some(mut f) = w.bodies[i].flight {
            f.t += 1;
            let b = &mut w.bodies[i];
            if b.grounded {
                b.flight = None;
                b.vx = 0;
            } else {
                b.flight = Some(f);
            }
        }
        // Pits.
        if w.bodies[i].y > tiles(w.grid.h) + px(24) && w.bodies[i].carried_by.is_none() {
            pit(w, i);
        }
    }
    // Climbing ends at the top or bottom of the ladder (or the holds), with a little hop up.
    for i in 0..4 {
        if w.heroes[i].climbing && !can_climb_here(w, i) {
            w.heroes[i].climbing = false;
            w.bodies[i].fly = false;
            if w.bodies[i].vy < 0 {
                // Climbing holds stop a row below the one-way deck.
                // Give Uruk enough lift to clear it without a timed jump.
                let deck = i == URUK
                    && matches!(w.challenge.as_ref().map(|c| &c.puzzle), Some(crate::challenge::Puzzle::Cardio { .. }));
                w.bodies[i].vy = if deck { -jump_velocity(URUK) } else { -px(3) };
            }
        }
    }
    // Andead's charge ends at the first thing he hits. On grease he slides through it instead,
    // flattening anything awake on the way, until a wall stops him.
    if w.heroes[ANDEAD].charge == Charge::Charging {
        let a = &w.bodies[ANDEAD];
        let f = a.facing;
        let slick = w.heroes[ANDEAD].slick;
        let hit = (FIRST_ENTITY..w.bodies.len()).find(|&j| {
            let e = &w.bodies[j];
            (e.alive && e.is_enemy() || e.is_costume_up())
                && e.carried_by.is_none()
                && e.overlaps(a)
                && (!slick || e.is_awake_enemy() || e.is_costume_up())
        });
        if let Some(j) = hit
            && matches!(w.bodies[j].kind, Kind::Logan(_))
        {
            crate::logan::charge_bounce(w, j);
        } else if let Some(j) = hit
            && slick
        {
            w.hurt(j, ANDEAD_HIT, None);
            w.emit_at(Ev::ChargeHit, ANDEAD);
            w.say(ANDEAD, "WHEEEE!", 40);
        } else if let Some(j) = hit {
            w.hurt(j, ANDEAD_HIT, Some((f * px(4), -px(3))));
            if w.bodies[j].alive && !w.bodies[j].is_armored() {
                w.bodies[j].flight = Some(Flight { thrower: None, t: 0, pushed: true });
                w.bodies[j].stun = 60;
            }
            w.heroes[ANDEAD].charge = Charge::Idle;
            w.bodies[ANDEAD].vx = 0;
            w.bodies[ANDEAD].stun = 30;
            w.emit_at(Ev::ChargeHit, ANDEAD);
            w.say(ANDEAD, "HRAAAGH!", 40);
        } else if w.bodies[ANDEAD].wall != 0 {
            w.heroes[ANDEAD].charge = Charge::Idle;
            w.bodies[ANDEAD].stun = 60;
            w.bodies[ANDEAD].vx = 0;
            w.emit_at(Ev::ChargeBonk, ANDEAD);
            w.say(ANDEAD, "@#%!", 50);
        }
    }
    // Clippy's tether.
    if w.bodies[CLIPPY].alive {
        let (ox, oy) = (w.bodies[OTTO].cx(), w.bodies[OTTO].cy());
        let c = &w.bodies[CLIPPY];
        let (dx, dy) = ((c.cx() - ox) as i64, (c.cy() - oy) as i64);
        let d = isqrt(dx * dx + dy * dy);
        if d > CLIPPY_TETHER as i64 {
            let nx = ox as i64 + dx * CLIPPY_TETHER as i64 / d;
            let ny = oy as i64 + dy * CLIPPY_TETHER as i64 / d;
            let c = &mut w.bodies[CLIPPY];
            let (hw, hh) = (c.w * SUB / 2, c.h * SUB / 2);
            let (x, y) = (nx as i32 - hw, ny as i32 - hh);
            let r = (x, y, x + hw * 2, y + hh * 2);
            if !w.rect_blocked(r, true) {
                let c = &mut w.bodies[CLIPPY];
                c.x = x;
                c.y = y;
            }
            let c = &mut w.bodies[CLIPPY];
            c.vx = 0;
            c.vy = 0;
        }
    }
    // Familiars vanish if their owner can't channel.
    if w.bodies[JIMOTHY].alive
        && (w.heroes[FELYNA].downed
            || w.bodies[FELYNA].carried_by.is_some()
            || w.bodies[FELYNA].frozen
            || w.heroes[FELYNA].form != Form::Elf)
    {
        dismiss_familiar(w, JIMOTHY);
    }
    if w.bodies[CLIPPY].alive && (w.heroes[OTTO].downed || w.bodies[OTTO].frozen) {
        dismiss_familiar(w, CLIPPY);
    }
    if w.bodies[PETE].alive
        && (w.heroes[FELYNA].downed
            || w.bodies[FELYNA].carried_by.is_some()
            || w.bodies[FELYNA].frozen
            || w.heroes[FELYNA].form != Form::Elf)
    {
        dismiss_familiar(w, PETE);
    }
    // Salt shrivels Pete straight back to Felyna.
    if w.bodies[PETE].alive && touches(w, PETE, crate::tiles::Tile::Salt) {
        w.say(PETE, "*sizzle*", 40);
        dismiss_familiar(w, PETE);
    }
    // Meathooks: whichever of the two hit a wall holds the other back.
    if let Some(c) = w.heroes[ANDEAD].hooked {
        let c = c as usize;
        let dx = w.heroes[ANDEAD].hook_dx;
        if w.bodies[c].wall != 0 && !w.rect_blocked(moved(&w.bodies[ANDEAD], w.bodies[c].x - dx), false) {
            w.bodies[ANDEAD].x = w.bodies[c].x - dx;
        } else if w.bodies[ANDEAD].wall != 0 && !w.rect_blocked(moved(&w.bodies[c], w.bodies[ANDEAD].x + dx), false) {
            w.bodies[c].x = w.bodies[ANDEAD].x + dx;
        }
        if !w.bodies[c].grounded {
            unhook(w);
        }
    }
    // A crate whose middle passes over a gap drops straight into it, lined up to bridge it.
    for i in FIRST_ENTITY..w.bodies.len() {
        let b = &w.bodies[i];
        if !matches!(b.kind, Kind::Crate(_)) || !b.alive || !b.grounded || b.carried_by.is_some() || b.frozen {
            continue;
        }
        let tx = to_tile(b.cx());
        let x = tiles(tx);
        let below = (x, b.bottom(), x + tiles(1), b.bottom() + px(1));
        let gap = !w.rect_blocked(below, false)
            && !w
                .bodies
                .iter()
                .enumerate()
                .any(|(j, o)| j != i && o.alive && w.is_platform_body(j) && o.overlaps_rect(below));
        if gap && x != b.x && !w.rect_blocked(moved(b, x), false) {
            if w.heroes[ANDEAD].hooked == Some(i as u16) {
                unhook(w);
            }
            let b = &mut w.bodies[i];
            b.x = x;
            b.vx = 0;
            b.grounded = false;
        }
    }
    // A minion that walks into something stops there for good.
    for i in FIRST_ENTITY..w.bodies.len() {
        let wall = w.bodies[i].wall;
        if wall != 0
            && w.bodies[i].flight.is_none()
            && let Kind::Minion(m) = &mut w.bodies[i].kind
            && m.marching
        {
            m.marching = false;
            w.bodies[i].vx = 0;
        }
    }
    // Panther pounce hits.
    if w.heroes[FELYNA].form == Form::Panther && w.heroes[FELYNA].action > 0 {
        let f = w.bodies[FELYNA].facing;
        let hit = (FIRST_ENTITY..w.bodies.len()).find(|&j| {
            let e = &w.bodies[j];
            e.alive && (e.is_enemy() || e.is_dummy()) && e.overlaps(&w.bodies[FELYNA])
        });
        if let Some(j) = hit {
            w.hurt(j, 1, Some((f * px(3), -px(2))));
            w.heroes[FELYNA].action = 0;
            w.bodies[FELYNA].vx = -f * px(1);
        }
        if w.bodies[FELYNA].grounded && w.heroes[FELYNA].action < 18 {
            w.heroes[FELYNA].action = 0;
        }
    }
}

fn moved(b: &Body, x: i32) -> (i32, i32, i32, i32) {
    (x, b.y, x + b.w * SUB, b.bottom())
}

/// Whether body `i` overlaps any tile of type `t`.
fn touches(w: &World, i: usize, t: crate::tiles::Tile) -> bool {
    let r = w.bodies[i].rect();
    (to_tile(r.1)..=to_tile(r.3 - 1)).any(|ty| (to_tile(r.0)..=to_tile(r.2 - 1)).any(|tx| w.grid.get(tx, ty) == t))
}

/// Fell off the bottom of the room. Heroes, plates and the rest go back to where they started
/// the room, unhurt; enemies come back there asleep. Familiars just vanish.
pub fn pit(w: &mut World, i: usize) {
    let (x, y) = (to_px(w.bodies[i].cx()), tiles(w.grid.h) / SUB - 8);
    w.emit(Ev::Pit(i as u16), x, y);
    w.drop_carried(i);
    if w.bodies[i].is_familiar() {
        dismiss_familiar(w, i);
        return;
    }
    if Some(i as u16) == w.heroes[ANDEAD].hooked {
        unhook(w);
    }
    let b = &mut w.bodies[i];
    (b.x, b.y) = b.spawn;
    b.vx = 0;
    b.vy = 0;
    b.flight = None;
    b.primed = false;
    if w.heroes[OTTO].frozen == Some(Target::Body(i as u16)) {
        w.heroes[OTTO].frozen = None;
    }
    if i < 4 {
        w.heroes[i].climbing = false;
        w.bodies[i].fly = false;
        if i == ANDEAD {
            w.heroes[ANDEAD].charge = Charge::Idle;
            w.heroes[ANDEAD].goto = None;
            // The exam curtain falls back down: close the trapdoor and try again.
            for b in w.buttons.iter_mut().filter(|b| b.rehang) {
                b.pressed = false;
                b.timer = 0;
            }
        }
    } else if w.bodies[i].is_enemy() {
        w.bodies[i].hp = w.bodies[i].max_hp;
        crate::enemies::put_to_sleep(w, i);
    } else if matches!(w.bodies[i].kind, Kind::Minion(_)) {
        crumble(w, i);
    }
}
