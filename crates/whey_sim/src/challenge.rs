//! Room mechanisms for the second half of the campaign. Props that can be
//! carried, targeted or stood on use normal bodies. The rest of each puzzle's
//! state lives here so that rewind, replay and throw previews see the same room.
use crate::Buttons;
use crate::body::{Body, CLIPPY, Form, JIMOTHY, Kind, PETE, Support};
use crate::fixed::*;
use crate::heroes::{self, ANDEAD as A, FELYNA as F, OTTO as O, URUK as U};
use crate::tiles::Tile;
use crate::world::{Charge, Ev, World};
use serde::{Deserialize, Serialize};

#[path = "cardio.rs"]
mod cardio;
#[path = "storeroom.rs"]
mod storeroom;
#[path = "studio.rs"]
mod studio;
pub use cardio::{THREADS, statements, web_fire};
pub use studio::{CLASS_GATES, CLASS_GOAL, CLASS_START, class_move};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Object {
    Mill,
    Silk,
    Eggs,
    Cage,
    Twins,
    Silver,
    Dog,
    Pan,
    Ice,
    Steak,
    Watch,
    Shield,
    Bomb,
    Disc,
    Ring,
}
impl Object {
    pub fn portable(self) -> bool {
        matches!(self, Self::Silver | Self::Pan | Self::Ice | Self::Steak | Self::Bomb)
    }
    pub fn freezable(self) -> bool {
        !matches!(self, Self::Silver | Self::Pan | Self::Steak)
    }
    pub fn spawn(self, w: &mut World, x: i32, y: i32) {
        let (width, height) = match self {
            Self::Mill => (116, 14),
            Self::Silver => (12, 8),
            Self::Dog | Self::Twins => (28, 21),
            Self::Disc => (30, 8),
            _ => (16, 16),
        };
        let mut b = Body::new(Kind::Object(self), width, height, 1, 100);
        b.fly = !self.portable() || matches!(self, Self::Silver | Self::Bomb);
        b.place_on_tile(x, y);
        w.bodies.push(b);
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Challenge {
    pub puzzle: Puzzle,
    pub solved: bool,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub enum Puzzle {
    Cardio { power: u16, delivered: bool },
    Web { launched: bool, burnt: u8, regrow: u16 },
    Liars { heard: u8, pit: u16 },
    Hydra { pantry: bool, row: usize, heads: [usize; 6], cut: u16, extra: u8 },
    Class { bells: [i32; 4], hop: [u8; 4] },
    Yoga { card: Card },
    Couch { remote: Remote, channel: u8, airborne: bool },
    Dance { flames: [bool; 2], barb: i32, rogre: i32, dim: bool },
    Kitchen { ready: [bool; 3], served: [bool; 3], knife: i32, guarded: bool },
    Keycard { card: Key, alarm: u16, vent: Vent },
    Quota { reps: [i32; 3], chalk: bool, closed: bool, out: bool },
    Statues { dial: u8, weight: bool },
    Panic { pressed: bool, alarm: u16, parked: bool, broken: bool },
    Dod { stage: u8, clock: u16, claw: u16, look: u16 },
    Mil { stage: u8, gas: u16, gold: bool, vent: Vent },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Card {
    Pool,
    Surface,
    Shore,
    Toss,
    Fetch,
    Bed,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Remote {
    Potato,
    Jimothy,
    Clippy,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Vent {
    Empty,
    Launched,
    Swapped,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Key {
    Chet,
    Jimothy,
    Reader,
}

impl Challenge {
    // These are the props the room logic looks up by kind, independent of
    // entity order. Reject incomplete hot reloads before building the world.
    pub fn validate(&self, entities: &[crate::room::EntityDef]) -> Result<(), String> {
        use crate::room::EntityDef;
        use Object::*;
        use Puzzle::*;
        let props: &[Object] = match self.puzzle {
            Cardio { .. } => &[Mill],
            Web { .. } => &[Eggs, Cage, Silk],
            Hydra { .. } => &[Twins],
            Yoga { .. } => &[Dog, Silver],
            Kitchen { .. } => &studio::DISHES,
            Dod { .. } => &[Shield, Bomb, Watch],
            Mil { .. } => &[Disc, Ring],
            _ => &[],
        };
        for o in props {
            if entities.iter().filter(|e| matches!(e,EntityDef::Object{kind,..} if kind==o)).count() != 1 {
                return Err(format!("needs exactly one {o:?}"));
            }
        }
        if matches!(self.puzzle, Dance { .. } | Keycard { .. } | Quota { .. })
            && entities.iter().filter(|e| matches!(e, EntityDef::Crate { .. })).count() != 1
        {
            return Err("needs exactly one movable crate".into());
        }
        if matches!(self.puzzle, Cardio { .. } | Keycard { .. } | Panic { .. })
            && !entities.iter().any(|e| matches!(e, EntityDef::Rat { skeleton: false, .. }))
        {
            return Err("missing guard rat".into());
        }
        Ok(())
    }
    pub fn new(key: &str) -> Option<Self> {
        use Puzzle::*;
        let puzzle = match key {
            "22_treadmillipede" => Cardio { power: 0, delivered: false },
            "23_web_design" => Web { launched: false, burnt: 0, regrow: 0 },
            "24_all_liars" => Liars { heard: 0, pit: 0 },
            "25_hydra_shawn" => Hydra { pantry: false, row: 0, heads: [0; 6], cut: 0, extra: 0 },
            "26_step_class" => Class { bells: CLASS_START, hop: [0; 4] },
            "27_hot_yoga" => Yoga { card: Card::Pool },
            "28_couch_potato" => Couch { remote: Remote::Potato, channel: 0, airborne: false },
            "29_matchmaking" => Dance { flames: [true; 2], barb: centre(9), rogre: centre(32), dim: false },
            "30_rybak" => Kitchen { ready: [false; 3], served: [false; 3], knife: centre(22), guarded: false },
            "31_keycard" => Keycard { card: Key::Chet, alarm: 0, vent: Vent::Empty },
            "32_quasit_quota" => {
                Quota { reps: [centre(2), centre(29), centre(36)], chalk: false, closed: false, out: false }
            }
            "33_statue_garden" => Statues { dial: 4, weight: false },
            "34_panic_button" => Panic { pressed: false, alarm: 0, parked: false, broken: false },
            "35_dod" => Dod { stage: 0, clock: 1800, claw: 0, look: 0 },
            "36_mil" => Mil { stage: 0, gas: 0, gold: false, vent: Vent::Empty },
            _ => return None,
        };
        Some(Self { puzzle, solved: false })
    }
}

fn centre(col: i32) -> i32 {
    tiles(col) + px(8)
}
fn x(w: &World, h: usize) -> i32 {
    to_tile(w.bodies[h].cx())
}
fn standing(w: &World, h: usize) -> bool {
    let b = &w.bodies[h];
    b.alive && !b.frozen && b.carried_by.is_none() && b.grounded && (h >= 4 || !w.heroes[h].downed)
}
fn at(w: &World, h: usize, col: i32, floor: i32) -> bool {
    standing(w, h)
        && (w.bodies[h].cx() - centre(col)).abs() <= px(22)
        && (w.bodies[h].bottom() - tiles(floor)).abs() <= px(6)
}
fn close(w: &World, h: usize, col: i32, row: i32) -> bool {
    let b = &w.bodies[h];
    b.alive
        && !b.frozen
        && b.carried_by.is_none()
        && (b.cx() - centre(col)).abs() <= px(22)
        && (b.cy() - centre(row)).abs() <= px(24)
}
fn interact(w: &World, h: usize) -> bool {
    w.pressed(h, Buttons::INTERACT) && standing(w, h)
}
fn event(w: &World, ev: Ev) -> bool {
    w.events.iter().any(|e| e.kind == ev)
}
fn jet(w: &World, col: i32, floor: i32, front: bool) -> bool {
    let f = &w.bodies[F];
    let d = (centre(col) - f.cx()) * f.facing * if front { 1 } else { -1 };
    let hit = if front { w.events.iter().any(|e| matches!(e.kind, Ev::Belch(_))) } else { event(w, Ev::Flame) };
    hit && (0..=tiles(if front { 4 } else { 3 })).contains(&d) && (f.bottom() - tiles(floor)).abs() < px(22)
}
fn smash(w: &World, col: i32, floor: i32) -> bool {
    event(w, Ev::Smash) && (x(w, A) - col).abs() <= 2 && (w.bodies[A].bottom() - tiles(floor)).abs() <= px(22)
}
fn chalk(w: &World, col: i32, floor: i32) -> bool {
    w.projectiles.iter().any(|p| {
        matches!(p.kind, crate::world::ProjKind::Chalk)
            && (p.x - centre(col)).abs() <= px(10)
            && (p.y - tiles(floor)).abs() <= px(32)
    })
}
fn object(w: &World, o: Object) -> usize {
    w.bodies.iter().position(|b| b.kind == Kind::Object(o)).expect("room object")
}
fn frozen(w: &World, o: Object) -> bool {
    w.bodies[object(w, o)].frozen
}
fn place(w: &mut World, i: usize, col: i32, floor: i32) {
    let b = &mut w.bodies[i];
    b.x = centre(col) - px(b.w) / 2;
    b.y = tiles(floor) - px(b.h);
    b.vx = 0;
    b.vy = 0;
    b.grounded = false;
    b.flight = None;
    b.support = Support::None;
    if i < 4 {
        b.fly = false;
        w.heroes[i].climbing = false;
    }
}
fn bridge(w: &mut World, start: i32, end: i32, row: i32, on: bool) {
    for col in start..=end {
        w.grid.set(col, row, if on { Tile::OneWay } else { Tile::Empty });
    }
}
fn crate_x(w: &World) -> i32 {
    to_tile(w.bodies.iter().find(|b| matches!(b.kind, Kind::Crate(_))).expect("crate").cx())
}
fn charge(w: &mut World, dir: i32) {
    let a = &mut w.heroes[A];
    a.charge = Charge::Charging;
    a.goto = None;
    w.bodies[A].facing = dir;
    w.emit_at(Ev::ChargeAlert, A);
}
fn stop(w: &mut World) {
    w.heroes[A].charge = Charge::Idle;
    w.bodies[A].vx = 0;
    w.emit_at(Ev::ChargeHit, A);
}
pub fn transfixed(w: &World, h: usize) -> bool {
    let Some(c) = &w.challenge else { return false };
    if c.solved || w.heroes[h].downed || !standing(w, h) {
        return false;
    }
    match &c.puzzle {
        Puzzle::Couch { channel, .. } => (13..=21).contains(&x(w, h)) && [F, U, O].get(*channel as usize) == Some(&h),
        Puzzle::Quota { chalk: true, reps, out: false, .. } => {
            h == U && reps.iter().any(|r| (*r - w.bodies[U].cx()).abs() < px(9))
        }
        _ => false,
    }
}

pub fn update(w: &mut World) {
    let Some(mut c) = w.challenge.take() else { return };
    if !c.solved {
        c.solved = match &mut c.puzzle {
            p @ (Puzzle::Cardio { .. } | Puzzle::Web { .. } | Puzzle::Liars { .. } | Puzzle::Hydra { .. }) => {
                cardio::step(w, p)
            }
            p @ (Puzzle::Class { .. }
            | Puzzle::Yoga { .. }
            | Puzzle::Couch { .. }
            | Puzzle::Dance { .. }
            | Puzzle::Kitchen { .. }) => studio::step(w, p),
            p => storeroom::step(w, p),
        };
        if c.solved {
            w.emit(Ev::Gate(true), to_px(w.exit.0), to_px(w.exit.1));
        }
    }
    if c.solved && matches!(c.puzzle, Puzzle::Cardio { .. }) {
        for h in 0..4 {
            if standing(w, h) && x(w, h) >= 34 && w.bodies[h].bottom() == tiles(20) {
                w.bodies[h].vy = -px(8);
                w.bodies[h].grounded = false;
                w.emit_at(Ev::SuperJump(h as u16), h);
            }
        }
    }
    w.challenge = Some(c);
}

/// Interact with the panel under your feet before trying to lift a teammate
/// or summon another pet.
pub fn console(w: &World, h: usize) -> bool {
    let Some(c) = &w.challenge else {
        return false;
    };
    if c.solved {
        return false;
    }
    match &c.puzzle {
        Puzzle::Liars { .. } => h == U && [9, 18, 27].iter().any(|&col| at(w, U, col, 16)),
        Puzzle::Class { .. } => at(w, h, 7, 20),
        Puzzle::Keycard { .. } => h == F && at(w, F, 31, 13),
        Puzzle::Statues { .. } => h == F && at(w, F, 30, 20),
        Puzzle::Panic { .. } => h == F && at(w, F, 6, 20),
        Puzzle::Mil { stage: 9, .. } => at(w, h, 31, 20),
        _ => false,
    }
}
