//! Ringmaster Squeak (3-B), a globold sorcerer floating over his ring.
//!
//! - **Mage fists** wait over the ring's corners. Step into a fist's corner and it winds up
//!   (slow, shaking: walk out in time) and slams down, downing everyone it hits; then it rises
//!   back, slowly. Frozen (Freeze Panes) it stops dead and is a platform; thawed, it snaps home.
//! - **Split the Decision:** whenever a hero steps into the **red corner**, Squeak's whistle swaps
//!   them with whoever stands on the **blue pad**, up on his gallery. The pad only counts a
//!   heavyweight (200 lb or more).
//! - **Pocket sand:** the moment a hero stands on his gallery, he throws a cloud of sand in front
//!   of himself, and Andead can't see him through it to charge. Felyna's belch blows it away;
//!   he needs a while to dig out more.
//! - Only Andead's hit (his charge) knocks him out: chalk and darts tink, gas doesn't take, and he
//!   can't be frozen. Out, the fists and the whistle go quiet.

use serde::Serialize;

use crate::barks::Thing;
use crate::body::*;
use crate::fixed::*;
use crate::heroes::{ANDEAD, ANDEAD_HIT, OTTO, URUK};
use crate::world::{Ev, World};

/// Squeak (pixels), hovering `HOVER` px over his gallery floor.
pub const SIZE: (i32, i32) = (14, 18);
pub const WEIGHT: i32 = 500;
pub const HOVER: i32 = 4;
/// A mage fist (pixels).
pub const FIST_SIZE: (i32, i32) = (26, 16);
pub const FIST_WEIGHT: i32 = 3000;
/// Only a heavyweight (200 lb or more) counts on the blue pad.
pub const HEAVYWEIGHT: i32 = 2000;
/// Ticks a fist shakes before it commits to the punch.
pub const WINDUP: i32 = 50;
/// How fast a fist slams down and rises back (pixels per tick), and how long it stays down.
pub const SLAM_SPEED: i32 = 8;
pub const RISE_SPEED: i32 = 1;
pub const HOLD: i32 = 30;
/// Ticks Squeak needs to dig out more sand after a belch blows it away.
pub const RELOAD: i32 = 180;
/// How far the sand spreads either side of him and above him (pixels); it reaches the floor.
pub const CLOUD_W: i32 = 24;
pub const CLOUD_UP: i32 = 8;
const CHAT: i32 = 150;
/// Ticks after Squeak turns the pitch down before Uruk (done pitching) answers.
const PITCH_REPLY: i32 = 60;

type Rect = (i32, i32, i32, i32);

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SqueakAi {
    /// The red corner, the blue pad and his gallery (sub-pixel rects).
    pub red: Rect,
    pub blue: Rect,
    pub gallery: Rect,
    /// Which heroes stood in the red corner last tick (the whistle blows as they step in).
    pub in_red: [bool; 4],
    /// The pocket sand cloud is up.
    pub sand: bool,
    /// Chalk Bullets that have bounced off his top hat.
    pub hat: i32,
    /// Uruk's pitch: 0 not heard, then ticks since Squeak turned it down.
    pub pitched: i32,
    /// Ticks until he can throw more sand.
    pub reload: i32,
    /// Knocked out (he stays out: the fists and the whistle go quiet).
    pub out: bool,
    pub chat: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Punch {
    Rest,
    /// Shaking over the corner; it slams when this reaches 0.
    Windup(i32),
    Slam,
    /// Down on the floor for this many more ticks.
    Hold(i32),
    Rise,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FistAi {
    /// The corner it guards (sub-pixel rect).
    pub corner: Rect,
    /// Its top at rest, and on the floor (sub-pixels).
    pub home: i32,
    pub floor: i32,
    pub punch: Punch,
    /// It was frozen last tick (thawed, it snaps home).
    pub held: bool,
}

fn rect(t: (i32, i32, i32, i32)) -> Rect {
    (tiles(t.0), tiles(t.1), tiles(t.0 + t.2), tiles(t.1 + t.3))
}

pub fn spawn(w: &mut World, tx: i32, ty: i32, red: Rect, blue: Rect, gallery: Rect) {
    let ai = SqueakAi {
        red: rect(red),
        blue: rect(blue),
        gallery: rect(gallery),
        in_red: [false; 4],
        sand: false,
        hat: 0,
        pitched: 0,
        reload: 0,
        out: false,
        chat: 0,
    };
    let mut b = Body::new(Kind::Squeak(ai), SIZE.0, SIZE.1, 99, WEIGHT);
    b.place_on_tile(tx, ty);
    b.y -= px(HOVER);
    b.spawn = (b.x, b.y);
    b.fly = true;
    b.facing = -1;
    w.bodies.push(b);
}

/// A fist resting with its top at tile row `ty`, over the middle of `corner` (tiles).
pub fn spawn_fist(w: &mut World, ty: i32, corner: Rect) {
    let corner = rect(corner);
    let ai = FistAi { corner, home: tiles(ty), floor: corner.3 - px(FIST_SIZE.1), punch: Punch::Rest, held: false };
    let mut b = Body::new(Kind::Fist(ai), FIST_SIZE.0, FIST_SIZE.1, 99, FIST_WEIGHT);
    b.x = (corner.0 + corner.2) / 2 - px(FIST_SIZE.0) / 2;
    b.y = tiles(ty);
    b.spawn = (b.x, b.y);
    b.fly = true;
    w.bodies.push(b);
}

fn ai(b: &Body) -> Option<&SqueakAi> {
    match &b.kind {
        Kind::Squeak(a) => Some(a),
        _ => None,
    }
}

fn ai_mut(w: &mut World, i: usize) -> &mut SqueakAi {
    match &mut w.bodies[i].kind {
        Kind::Squeak(a) => a,
        _ => unreachable!(),
    }
}

pub fn find(w: &World) -> Option<usize> {
    (FIRST_ENTITY..w.bodies.len()).find(|&j| ai(&w.bodies[j]).is_some())
}

/// Hero `j` is up and on their feet (or falling) with their feet in `r`.
fn stands_in(w: &World, j: usize, r: Rect) -> bool {
    let b = &w.bodies[j];
    b.alive && !w.heroes[j].downed && !b.frozen && b.carried_by.is_none() && point_in(r, b.cx(), b.bottom() - 1)
}

/// Squeak is knocked out (`Cond::Down("squeak")`).
pub fn out(w: &World) -> bool {
    find(w).is_some_and(|s| ai(&w.bodies[s]).is_some_and(|a| a.out))
}

pub fn down(w: &World, id: &str) -> bool {
    id == "squeak" && out(w)
}

/// The pocket sand is up.
pub fn sanded(w: &World) -> bool {
    find(w).is_some_and(|s| ai(&w.bodies[s]).is_some_and(|a| a.sand))
}

/// The sand cloud in front of Squeak (sub-pixel rect), if it's up.
pub fn cloud(w: &World) -> Option<Rect> {
    let s = find(w)?;
    let b = &w.bodies[s];
    let a = ai(b)?;
    a.sand.then(|| (b.x - px(CLOUD_W), b.y - px(CLOUD_UP), b.x + px(b.w) + px(CLOUD_W), a.gallery.3))
}

/// Whether Andead can see body `j` to charge it: Squeak only from his gallery, with no sand up.
pub fn visible(w: &World, j: usize) -> bool {
    match ai(&w.bodies[j]) {
        Some(a) => !a.sand && stands_in(w, ANDEAD, a.gallery),
        None => true,
    }
}

/// Fist `n` (in room order): its top (sub-pixels) and whether it's frozen.
pub fn fist(w: &World, n: usize) -> Option<(i32, bool)> {
    w.bodies.iter().filter(|b| matches!(b.kind, Kind::Fist(_))).nth(n).map(|b| (b.y, b.frozen))
}

fn chat(w: &mut World, s: usize, text: &str) {
    if ai_mut(w, s).chat == 0 {
        ai_mut(w, s).chat = CHAT;
        w.say(s, text, 70);
    }
}

pub fn update(w: &mut World) {
    let Some(s) = find(w) else { return };
    let out = ai(&w.bodies[s]).is_some_and(|a| a.out);
    fists(w, out);
    if out {
        // A belch's noise won't bring him round.
        w.bodies[s].asleep = true;
        return;
    }
    let a = ai_mut(w, s);
    a.chat = (a.chat - 1).max(0);
    a.reload = (a.reload - 1).max(0);
    if a.pitched > 0 && a.pitched < PITCH_REPLY {
        a.pitched += 1;
    } else if a.pitched == PITCH_REPLY && !w.heroes[URUK].pitching {
        ai_mut(w, s).pitched += 1;
        w.say(URUK, "...is that a no on the triangle?", 70);
    }
    whistle(w, s);
    sand(w, s);
}

fn fists(w: &mut World, out: bool) {
    for i in FIRST_ENTITY..w.bodies.len() {
        let b = &mut w.bodies[i];
        let frozen = b.frozen;
        let Kind::Fist(f) = &mut b.kind else { continue };
        if frozen {
            f.held = true;
            continue;
        }
        if f.held {
            f.held = false;
            f.punch = Punch::Rest;
            b.y = f.home;
            continue;
        }
        let corner = f.corner;
        let punch = f.punch;
        match punch {
            Punch::Rest => {
                if !out && (0..4).any(|j| stands_in(w, j, corner)) {
                    set_punch(w, i, Punch::Windup(WINDUP));
                    w.emit_at(Ev::ChargeAlert, i);
                }
            }
            Punch::Windup(_) if out => set_punch(w, i, Punch::Rest),
            Punch::Windup(t) if t > 0 => set_punch(w, i, Punch::Windup(t - 1)),
            Punch::Windup(_) => set_punch(w, i, Punch::Slam),
            Punch::Slam | Punch::Hold(_) if out => set_punch(w, i, Punch::Rise),
            Punch::Slam => slam(w, i),
            Punch::Hold(t) if t > 0 => set_punch(w, i, Punch::Hold(t - 1)),
            Punch::Hold(_) => set_punch(w, i, Punch::Rise),
            Punch::Rise => {
                let b = &mut w.bodies[i];
                let Kind::Fist(f) = &mut b.kind else { continue };
                b.y = (b.y - px(RISE_SPEED)).max(f.home);
                if b.y == f.home {
                    f.punch = Punch::Rest;
                }
            }
        }
    }
}

fn set_punch(w: &mut World, i: usize, p: Punch) {
    if let Kind::Fist(f) = &mut w.bodies[i].kind {
        f.punch = p;
    }
}

fn slam(w: &mut World, i: usize) {
    let b = &mut w.bodies[i];
    let Kind::Fist(f) = &mut b.kind else { return };
    let corner = f.corner;
    b.y = (b.y + px(SLAM_SPEED)).min(f.floor);
    let landed = b.y == f.floor;
    if landed {
        f.punch = Punch::Hold(HOLD);
    }
    let r = w.bodies[i].rect();
    for j in 0..4 {
        if w.bodies[j].overlaps_rect(r) || (landed && stands_in(w, j, corner)) {
            w.hurt(j, 1, None);
        }
    }
    if landed {
        w.emit_at(Ev::Smash, i);
    }
}

/// Split the Decision: a hero stepping into the red corner swaps places with the heavyweight on
/// the blue pad.
fn whistle(w: &mut World, s: usize) {
    let (red, blue, was) = {
        let a = ai(&w.bodies[s]).expect("squeak");
        (a.red, a.blue, a.in_red)
    };
    let mut now = [false; 4];
    let mut entered = None;
    for (j, n) in now.iter_mut().enumerate() {
        *n = stands_in(w, j, red);
        if *n && !was[j] && entered.is_none() {
            entered = Some(j);
        }
    }
    ai_mut(w, s).in_red = now;
    let Some(e) = entered else { return };
    w.emit_at(Ev::Summon, s);
    let pad =
        (0..4).find(|&j| j != e && stands_in(w, j, blue) && w.bodies[j].grounded && w.bodies[j].weight >= HEAVYWEIGHT);
    let Some(p) = pad else {
        w.say(s, "*TWEET* Blue corner's empty! Cowards!", 80);
        return;
    };
    swap(w, e, p);
    let in_red = stands_in(w, p, red);
    let a = ai_mut(w, s);
    a.in_red[e] = false;
    a.in_red[p] = in_red;
    w.say(s, "*TWEET* SPLIT DECISION!", 80);
}

fn swap(w: &mut World, a: usize, b: usize) {
    for h in [a, b] {
        w.drop_carried(h);
        w.heroes[h].climbing = false;
        w.heroes[h].goto = None;
        w.heroes[h].aim = None;
    }
    let pa = (w.bodies[a].cx(), w.bodies[a].bottom());
    let pb = (w.bodies[b].cx(), w.bodies[b].bottom());
    place(w, a, pb);
    place(w, b, pa);
    w.emit_at(Ev::Summon, a);
    w.emit_at(Ev::Summon, b);
}

fn place(w: &mut World, i: usize, (cx, bottom): (i32, i32)) {
    let b = &mut w.bodies[i];
    b.x = cx - px(b.w) / 2;
    b.y = bottom - px(b.h);
    b.vx = 0;
    b.vy = 0;
    b.grounded = false;
    b.support = Support::None;
}

/// Pocket sand, the moment a hero stands on his gallery.
fn sand(w: &mut World, s: usize) {
    let (sand, reload, gallery) = {
        let a = ai(&w.bodies[s]).expect("squeak");
        (a.sand, a.reload, a.gallery)
    };
    if sand || reload > 0 {
        return;
    }
    let Some(j) = (0..4).find(|&j| stands_in(w, j, gallery)) else { return };
    ai_mut(w, s).sand = true;
    w.emit_at(Ev::Hurl(s as u16), s);
    w.say(s, "POCKET SAND!", 70);
    let line = if j == ANDEAD { "RRRGH?!" } else { "My eyes! MY GAINS!" };
    w.say(j, line, 60);
}

/// Felyna's belch (box `r`) blows the sand cloud away.
pub fn belch(w: &mut World, r: Rect) {
    let Some(c) = cloud(w) else { return };
    if !rects_overlap(c, r) {
        return;
    }
    let s = find(w).expect("squeak");
    let a = ai_mut(w, s);
    a.sand = false;
    a.reload = RELOAD;
    w.say(s, "MY SAND! That was VINTAGE!", 70);
}

/// A hit landing on Squeak. Only Andead's hit gets through.
pub fn hit(w: &mut World, i: usize, dmg: i32) -> bool {
    if ai(&w.bodies[i]).is_some_and(|a| a.out) {
        return false;
    }
    if dmg < ANDEAD_HIT {
        w.emit_at(Ev::Tink, i);
        chat(w, i, "Ha! Tickles! Next contender!");
        return false;
    }
    w.emit_at(Ev::Hit(i as u16), i);
    w.emit_at(Ev::Defeat(i as u16), i);
    let a = ai_mut(w, i);
    a.out = true;
    a.sand = false;
    let b = &mut w.bodies[i];
    b.asleep = true;
    b.fly = false;
    b.vx = 0;
    b.vy = 0;
    b.stun = 0;
    w.emit_at(Ev::Sleep(i as u16), i);
    w.say(i, "@_@ ...the judges... rule... zzz", 90);
    w.say(OTTO, "Ring of the Quad God? ...Nope. Put it back.", 120);
    true
}

/// The red corner, the blue pad and the sand cloud, for barks.
pub fn marks(w: &World) -> Vec<(Thing, Rect)> {
    let Some(s) = find(w) else { return Vec::new() };
    let a = ai(&w.bodies[s]).expect("squeak");
    let mut v = vec![(Thing::RedCorner, a.red), (Thing::BluePad, a.blue)];
    if let Some(c) = cloud(w) {
        v.push((Thing::Sand, c));
    }
    v
}

/// Uruk's Chalk Bullet bouncing off the top hat: a puff up top, and Uruk works it out.
pub fn chalked(w: &mut World, i: usize) {
    if ai(&w.bodies[i]).is_none_or(|a| a.out) {
        return;
    }
    let b = &w.bodies[i];
    w.emit(Ev::Tink, to_px(b.cx()), to_px(b.y));
    let a = ai_mut(w, i);
    a.hat += 1;
    if a.hat % 4 == 1 {
        w.say(URUK, "It bounced off his hat! Need something stronger.", 80);
    }
}

/// Uruk's MLM Pitch: from up on the gallery (or close by) Squeak hears it out, but he's not
/// buying, and it does nothing to him.
pub fn hear_pitch(w: &mut World, i: usize) {
    let Some(a) = ai(&w.bodies[i]) else { return };
    let (b, u) = (&w.bodies[i], &w.bodies[URUK]);
    let (dx, dy) = ((b.cx() - u.cx()) as i64, (b.cy() - u.cy()) as i64);
    let near = dx * dx + dy * dy <= (crate::heroes::PITCH_RANGE as i64).pow(2);
    if a.out || !(near || stands_in(w, URUK, a.gallery)) {
        return;
    }
    if a.pitched == 0 {
        ai_mut(w, i).pitched = 1;
        w.say(i, "A pyramid? Darling, I RUN a circus.", 160);
    } else if a.pitched > PITCH_REPLY {
        chat(w, i, "Still no, darling.");
    }
}
