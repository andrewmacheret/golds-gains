//! World state, room construction and the fixed-step update.

use serde::Serialize;

use crate::body::*;
use crate::fixed::*;
use crate::input::{Buttons, TickInput};
pub use crate::room::Refill;
use crate::room::{Cond, EntityDef, Facing, GateMode, Hit, RoomDef, lb10};
use crate::tiles::{Tile, TileGrid};
use crate::{enemies, heroes, mechs, npcs, physics};

/// Something that happened this tick, for audio and visual effects. Positions in pixels.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event {
    pub kind: Ev,
    pub x: i32,
    pub y: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ev {
    Jump(u16),
    SuperJump(u16),
    Land(u16),
    Pickup(u16),
    Throw(u16),
    Toot(u8),
    Belch(u8),
    ButtThrust,
    Flame,
    SleepGas,
    Snack,
    Slurp,
    Crash,
    Drink,
    Station,
    Coffee,
    Plug,
    Chomp,
    Smash,
    Break,
    ChargeAlert,
    ChargeBonk,
    ChargeHit,
    Hit(u16),
    Hurt(u16),
    Tink,
    Down(u16),
    Revive(u16),
    /// A downed hero finished resting and got up at the room start.
    GetUp(u16),
    Heal,
    Fizzle,
    Wake(u16),
    Sleep(u16),
    Explode,
    Pit(u16),
    Defeat(u16),
    Bubble(u16),
    Pop(u16),
    Freeze,
    Unfreeze,
    Summon,
    Dismiss,
    Lever(bool),
    Button(bool),
    Gate(bool),
    ArrowShot,
    Dart,
    Chalk,
    Command,
    Flee,
    TrashTalk,
    Pitch,
    Shift(u8),
    ShiftFail,
    Noise(i32),
    /// DOD's sparring dummy swings.
    Bonk,
    /// A rope burns through.
    RopeBurn,
    /// Salmonela and Leena fuse.
    Fuse,
    /// Logan hurls a plate.
    Hurl(u16),
    /// Logan snaps his chain.
    ChainSnap(u16),
    /// The lights come on (a dark room's breaker).
    Lights,
    /// Otto raises a skeleton from a bone pile.
    Raise(u16),
    /// Otto's PowerPoint Slide greases the floor.
    Grease,
    /// Andead hits grease mid-charge and goes sliding.
    Slick,
    /// A raised skeleton falls back into its pile.
    Crumble(u16),
    /// Jimothy lifts the Staff (and Silver #1) off a sleeping Brody.
    Steal(u16),
    Clear,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Speech {
    pub body: u16,
    pub text: String,
    pub ttl: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Charge {
    Idle,
    Windup(i32),
    Charging,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Target {
    Body(u16),
    Arrow(u32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum AimKind {
    Bubble,
    Freeze,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Aim {
    pub kind: AimKind,
    pub target: Option<Target>,
}

/// Every hero holds one unit of their resource. Refill sources are never used up, so a hero
/// who runs dry can always walk back for more.
pub const PIP_MAX: u8 = 1;

/// Holding Jump this long while downed taps out: the hero is helped back to the room start,
/// still down, to wait for a spot there. Never needed in a clean run.
pub const TAP_OUT_TICKS: i32 = 60;

/// Per-hero state beyond the body. Fields unused by a hero stay at defaults.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct HeroState {
    pub claimed: bool,
    /// Left out of the room entirely (tests: "can it be solved without this hero?").
    pub benched: bool,
    pub downed: bool,
    /// Ticks Jump has been held while downed (see [`TAP_OUT_TICKS`]).
    pub tap_out: i32,
    pub cooldown: i32,
    pub invuln: i32,
    pub coyote: i32,
    pub jump_buffer: i32,
    pub boosted: bool,
    /// Throw preset 0..=3 (0 = set down).
    pub power: u8,
    pub auto_release: bool,
    /// Generic action timer (SMASH wind-up, pounce).
    pub action: i32,
    /// The hero's ability resource: Uruk's Swoll, Andead's Rage, Felyna's Gas, Otto's Battery.
    pub pips: u8,
    // Uruk
    pub haste: u8,
    pub crashed: bool,
    pub climbing: bool,
    /// Holding forth about UPLINK: gym rats in earshot stand there, stunned.
    pub pitching: bool,
    // Andead
    pub braced: bool,
    /// Dragging a downed Uruk along the floor.
    pub hauling: bool,
    /// Logan's Meathooks: the heavy thing he's dragging or pushing, and where it sits relative
    /// to him (x offset in sub-pixels).
    pub hooked: Option<u16>,
    pub hook_dx: i32,
    pub charge: Charge,
    pub calm: i32,
    /// "ANDEAD! HERE!" destination (x in sub-pixels).
    pub goto: Option<i32>,
    /// Stay put when unclaimed (after HERE), otherwise follow Uruk.
    pub anchored: bool,
    // Felyna
    pub form: Form,
    pub familiar: bool,
    // Otto
    pub aim: Option<Aim>,
    pub bubble_on: Option<u16>,
    pub frozen: Option<Target>,
    pub fleeing: bool,
    /// Pending Apply Slicer darts: ticks until next launch, darts left.
    pub darts: (i32, u8),
    /// Andead's charge hit grease: he slides through whatever he hits until a wall stops him.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub slick: bool,
}

impl HeroState {
    fn new() -> Self {
        HeroState {
            claimed: false,
            benched: false,
            downed: false,
            tap_out: 0,
            cooldown: 0,
            invuln: 0,
            coyote: 0,
            jump_buffer: 0,
            boosted: false,
            power: 2,
            auto_release: false,
            action: 0,
            pips: PIP_MAX,
            haste: 0,
            crashed: false,
            climbing: false,
            pitching: false,
            braced: false,
            hauling: false,
            hooked: None,
            hook_dx: 0,
            charge: Charge::Idle,
            calm: 0,
            goto: None,
            anchored: false,
            form: Form::Elf,
            familiar: false,
            aim: None,
            bubble_on: None,
            frozen: None,
            fleeing: false,
            darts: (0, 0),
            slick: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Lever {
    pub id: String,
    pub tx: i32,
    pub ty: i32,
    pub heavy: bool,
    /// Familiars can't pull it.
    pub stiff: bool,
    pub on: bool,
    #[serde(skip)]
    pub look: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Button {
    pub id: String,
    pub tx: i32,
    pub ty: i32,
    pub threshold: i32,
    pub latch: bool,
    pub target: bool,
    /// Only this kind of hit presses it.
    pub only: Option<Hit>,
    /// Unlatches when Andead climbs out of a pit.
    pub rehang: bool,
    pub pressed: bool,
    /// Target buttons stay pressed for this many ticks.
    pub timer: i32,
    pub load: i32,
    #[serde(skip)]
    pub look: Option<String>,
}

impl Button {
    pub fn accepts(&self, hit: Hit) -> bool {
        self.target && self.only.is_none_or(|o| o == hit)
    }
}

/// DOD's sparring dummy: bonks whoever is on its plate when the plate goes down.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Bonker {
    pub tx: i32,
    pub ty: i32,
    pub button: String,
    pub was: bool,
    /// Ticks left on the swing animation.
    pub swing: i32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Scale {
    pub id: String,
    pub tx: i32,
    pub ty: i32,
    pub width: i32,
    pub reading: i32,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Gate {
    pub id: String,
    pub tx: i32,
    pub ty: i32,
    pub w: i32,
    pub h: i32,
    pub mode: GateMode,
    pub cond: Cond,
    pub latch: bool,
    pub open: bool,
    #[serde(skip)]
    pub look: Option<String>,
}

/// Set dressing; see [`EntityDef::Prop`].
#[derive(Clone, Debug, PartialEq)]
pub struct Prop {
    pub tx: i32,
    pub ty: i32,
    pub sprite: String,
    pub alt: Option<String>,
    pub when: Option<Cond>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum StaticKind {
    /// Cures Uruk's pre-workout crash.
    Fountain,
    /// Uplink pre-workout dispenser: three huge jumps, then Uruk crashes.
    Shake,
    /// Charges the heroes it names, every time.
    Refill(Refill),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Static {
    pub kind: StaticKind,
    pub tx: i32,
    pub ty: i32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Sign {
    pub tx: i32,
    pub ty: i32,
    pub text: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum ProjKind {
    Chalk,
    Dart,
    Arrow,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Projectile {
    pub id: u32,
    pub kind: ProjKind,
    /// Centre, sub-pixels.
    pub x: i32,
    pub y: i32,
    pub vx: i32,
    pub vy: i32,
    pub life: i32,
    pub target: Option<Target>,
    /// Homing towards a button index (darts).
    pub button: Option<u16>,
    pub owner: u16,
    pub frozen: bool,
    pub alive: bool,
}

impl Projectile {
    pub fn rect(&self) -> (i32, i32, i32, i32) {
        let (hw, hh) = match self.kind {
            ProjKind::Arrow => (px(5), px(2)),
            _ => (px(3), px(3)),
        };
        (self.x - hw, self.y - hh, self.x + hw, self.y + hh)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Cloud {
    pub x: i32,
    pub y: i32,
    pub ttl: i32,
}

impl Cloud {
    pub fn rect(&self) -> (i32, i32, i32, i32) {
        (self.x - px(28), self.y - px(20), self.x + px(28), self.y + px(20))
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct World {
    pub room: String,
    pub tick: u32,
    pub grid: TileGrid,
    pub bodies: Vec<Body>,
    pub heroes: [HeroState; 4],
    pub levers: Vec<Lever>,
    pub buttons: Vec<Button>,
    pub scales: Vec<Scale>,
    pub gates: Vec<Gate>,
    pub statics: Vec<Static>,
    pub signs: Vec<Sign>,
    pub bonkers: Vec<Bonker>,
    /// Hug Pad tiles (x, y): Salmonela and Leena fuse when both stand on one.
    pub hug_pads: Vec<(i32, i32)>,
    #[serde(skip)]
    pub props: Vec<Prop>,
    pub fused: bool,
    /// Exit rectangle in sub-pixels.
    pub exit: (i32, i32, i32, i32),
    pub projectiles: Vec<Projectile>,
    pub clouds: Vec<Cloud>,
    pub speech: Vec<Speech>,
    pub rng: Rng,
    pub next_id: u32,
    pub cur: [Buttons; 4],
    pub prev: [Buttons; 4],
    pub cleared: bool,
    /// Learned abilities usable in this room (see [`crate::ability`]).
    pub known: crate::ability::Known,
    /// Silver cards in the party's pocket (see [`crate::ability::SILVER_ROOMS`]). Four trade for
    /// the Gold card that opens the last door.
    pub silver: u8,
    /// Pitch dark until `lights` holds (see [`World::lit`]).
    pub dark: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dark_width: Option<i32>,
    pub lights: Option<crate::room::Cond>,
    pub lights_on: bool,
    /// Otto's PowerPoint Slide: one greased floor patch at a time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grease: Option<Grease>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub belay: Option<crate::bouldering::Belay>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub challenge: Option<crate::challenge::Challenge>,
    /// The way Sweet Pete crawled last tick (a unit step), so a held input follows him round corners.
    #[serde(skip_serializing_if = "is_still")]
    pub pete_dir: (i32, i32),
    /// Brody's waiver: its signature plates and fine print (static, so not hashed).
    #[serde(skip)]
    pub waiver: crate::waiver::Waiver,
    #[serde(skip)]
    pub events: Vec<Event>,
}

fn is_still(d: &(i32, i32)) -> bool {
    *d == (0, 0)
}

/// A greased floor patch: the floor's tile row and its tile columns (inclusive).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Grease {
    pub ty: i32,
    pub x0: i32,
    pub x1: i32,
}

pub const HERO_SIZES: [(i32, i32); 4] = [(12, 26), (16, 28), (10, 22), (10, 20)];
pub const HERO_WEIGHTS: [i32; 4] = [2600, 3200, 1400, 1500];
/// Jimothy the raccoon familiar weighs 10 lb: he counts on scales and pressure plates, and Uruk
/// can carry and throw him like any light object. He lifts one small item (5 lb or less).
pub const JIMOTHY_WEIGHT: i32 = 100;
/// A gym rat (or skeleton rat): 60 lb.
pub const RAT_WEIGHT: i32 = 600;
/// A heavy crate (or rack, or booth door): 200 lb, too much for Uruk, a job for the Meathooks.
pub const CRATE_WEIGHT: i32 = 2000;
/// Sweet Pete's glow, in tiles.
pub const PETE_GLOW: i32 = 4;

impl World {
    pub fn new(room: &RoomDef) -> World {
        let mut w = World {
            room: room.key.clone(),
            tick: 0,
            grid: room.grid.clone(),
            bodies: Vec::new(),
            // Every hero starts every room with an empty power: go find a refill.
            heroes: std::array::from_fn(|_| HeroState { pips: 0, ..HeroState::new() }),
            levers: Vec::new(),
            buttons: Vec::new(),
            scales: Vec::new(),
            gates: Vec::new(),
            statics: Vec::new(),
            signs: Vec::new(),
            bonkers: Vec::new(),
            hug_pads: Vec::new(),
            props: Vec::new(),
            fused: false,
            exit: (0, 0, 0, 0),
            projectiles: Vec::new(),
            clouds: Vec::new(),
            speech: Vec::new(),
            rng: Rng(0x9e37_79b9_7f4a_7c15 ^ fnv1a(room.key.as_bytes())),
            next_id: 1,
            cur: [Buttons::NONE; 4],
            prev: [Buttons::NONE; 4],
            cleared: false,
            known: crate::ability::known_in(&room.key),
            silver: crate::ability::silver_in(&room.key),
            dark: room.dark,
            dark_width: room.dark_width,
            lights: room.lights.clone(),
            lights_on: false,
            grease: None,
            belay: None,
            challenge: crate::challenge::Challenge::new(&room.key),
            pete_dir: (0, 0),
            waiver: Default::default(),
            events: Vec::new(),
        };
        for (i, h) in HeroId::ALL.iter().enumerate() {
            let (bw, bh) = HERO_SIZES[i];
            let mut b = Body::new(Kind::Hero(*h), bw, bh, 1, HERO_WEIGHTS[i]);
            let (tx, ty) = room.heroes[i];
            b.place_on_tile(tx, ty);
            w.bodies.push(b);
        }
        let mut jim = Body::new(Kind::Jimothy, 10, 10, 1, JIMOTHY_WEIGHT);
        jim.alive = false;
        w.bodies.push(jim);
        let mut clippy = Body::new(Kind::Clippy, 10, 10, 1, 0);
        clippy.alive = false;
        clippy.fly = true;
        w.bodies.push(clippy);
        let mut pete = Body::new(Kind::Pete, 8, 6, 1, 0);
        pete.alive = false;
        pete.fly = true;
        w.bodies.push(pete);

        for e in &room.entities {
            let (tx, ty) = room.anchor(e.at()).expect("validated anchor");
            match e {
                EntityDef::Object { kind, .. } => kind.spawn(&mut w, tx, ty),
                EntityDef::Lever { id, heavy, stiff, look, .. } => w.levers.push(Lever {
                    id: id.clone(),
                    tx,
                    ty,
                    heavy: *heavy,
                    stiff: *stiff,
                    on: false,
                    look: look.clone(),
                }),
                EntityDef::Prop { sprite, alt, when, .. } => {
                    w.props.push(Prop { tx, ty, sprite: sprite.clone(), alt: alt.clone(), when: when.clone() })
                }
                EntityDef::Button { id, lb, latch, target, only, rehang, look, .. } => w.buttons.push(Button {
                    id: id.clone(),
                    tx,
                    ty,
                    threshold: lb10(*lb),
                    latch: *latch,
                    target: *target,
                    only: *only,
                    rehang: *rehang,
                    pressed: false,
                    timer: 0,
                    load: 0,
                    look: look.clone(),
                }),
                EntityDef::Scale { id, width, .. } => {
                    w.scales.push(Scale { id: id.clone(), tx, ty, width: *width, reading: 0 })
                }
                EntityDef::Gate { id, size, mode, cond, latch, look, .. } => {
                    let idx = w.gates.len() as u8;
                    w.gates.push(Gate {
                        id: id.clone(),
                        tx,
                        ty,
                        w: size.0,
                        h: size.1,
                        mode: *mode,
                        cond: cond.clone(),
                        latch: *latch,
                        open: false,
                        look: look.clone(),
                    });
                    let tile = mechs::gate_tile(*mode, false, idx);
                    for dy in 0..size.1 {
                        for dx in 0..size.0 {
                            w.grid.set(tx + dx, ty + dy, tile);
                        }
                    }
                }
                EntityDef::Exit { size, .. } => {
                    let (ew, eh) = size.unwrap_or((2, 3));
                    w.exit = (tiles(tx), tiles(ty + 1 - eh), tiles(tx + ew), tiles(ty + 1));
                }
                EntityDef::Sign { text, .. } => w.signs.push(Sign { tx, ty, text: text.clone() }),
                EntityDef::Plate { lb, .. } => {
                    let wt = lb10(*lb);
                    let s = plate_size(wt);
                    let mut b = Body::new(Kind::Plate, s, s, 1, wt);
                    b.place_on_tile(tx, ty);
                    w.bodies.push(b);
                }
                EntityDef::Rat { name, asleep, facing, plated, skeleton, chained, .. } => {
                    let names: &[&str] = if *skeleton {
                        &["Ribs", "Tibia", "Femurt", "Patella", "Mandy Bull", "Coccyx"]
                    } else {
                        &["Jake", "Blake", "Chad", "Todd", "Kyle", "Spike"]
                    };
                    let name = name.clone().unwrap_or_else(|| {
                        let n = w
                            .bodies
                            .iter()
                            .filter(|b| b.is_skeleton() == *skeleton && matches!(b.kind, Kind::Rat(_)))
                            .count();
                        names[n % names.len()].to_string()
                    });
                    let ai = RatAi {
                        state: RatState::Patrol,
                        cooldown: 0,
                        name,
                        target: None,
                        plated: *plated,
                        skeleton: *skeleton,
                        chained: *chained,
                    };
                    let mut b = Body::new(Kind::Rat(ai), 14, 18, 2, RAT_WEIGHT);
                    b.place_on_tile(tx, ty);
                    b.asleep = *asleep;
                    b.facing = facing.dir();
                    w.bodies.push(b);
                }
                EntityDef::Archer { facing, watch, armored, .. } => {
                    let f = facing.dir();
                    let watch = match watch {
                        Some((x, y, ww, wh)) => (tiles(*x), tiles(*y), tiles(x + ww), tiles(y + wh)),
                        None if *facing == Facing::Right => {
                            (tiles(tx + 1), tiles(ty - 4), tiles(tx + 13), tiles(ty + 2))
                        }
                        None => (tiles(tx - 12), tiles(ty - 4), tiles(tx), tiles(ty + 2)),
                    };
                    let mut b = Body::new(
                        Kind::Archer(ArcherAi { armored: *armored, watch, draw: 0, cooldown: 0, target: None }),
                        12,
                        16,
                        if *armored { 99 } else { 2 },
                        400,
                    );
                    b.place_on_tile(tx, ty);
                    b.facing = f;
                    w.bodies.push(b);
                }
                EntityDef::Dummy { id, lb, hung, costume, .. } => {
                    // A hung dummy dangles from the rope tile just above its head.
                    let hang = hung.then_some((tx, ty - 2));
                    let ai = DummyAi { id: id.clone().unwrap_or_default(), costume: *costume, down: false, hang };
                    let mut b = Body::new(Kind::Dummy(ai), 12, 24, 99, lb10(*lb));
                    b.place_on_tile(tx, ty);
                    b.fly = *hung;
                    w.bodies.push(b);
                }
                EntityDef::Bonker { button, .. } => {
                    w.bonkers.push(Bonker { tx, ty, button: button.clone(), was: false, swing: 0 })
                }
                EntityDef::Npc { who, facing, .. } => {
                    let (nw, nh) = who.size();
                    let mut b = Body::new(Kind::Npc(*who), nw, nh, 1, 0);
                    b.place_on_tile(tx, ty);
                    b.facing = facing.dir();
                    w.bodies.push(b);
                }
                EntityDef::HugPad { .. } => w.hug_pads.push((tx, ty)),
                EntityDef::Crate { look, .. } => {
                    let mut b = Body::new(Kind::Crate(look.clone().unwrap_or_default()), 16, 16, 99, CRATE_WEIGHT);
                    b.place_on_tile(tx, ty);
                    w.bodies.push(b);
                }
                EntityDef::Refill { item, .. } => w.statics.push(Static { kind: StaticKind::Refill(*item), tx, ty }),
                EntityDef::Shake { .. } => w.statics.push(Static { kind: StaticKind::Shake, tx, ty }),
                EntityDef::Fountain { .. } => w.statics.push(Static { kind: StaticKind::Fountain, tx, ty }),
                EntityDef::Logan { lift, lock, zone, .. } => crate::logan::spawn(&mut w, tx, ty, lift, lock, *zone),
                EntityDef::Swarm { zone, .. } => crate::swarm::spawn(&mut w, tx, ty, *zone),
                EntityDef::Bag { .. } => crate::bag::spawn(&mut w, tx, ty),
                EntityDef::Brody { .. } => crate::brody::spawn(&mut w, tx, ty),
                EntityDef::SigPlate { n, dark, .. } => {
                    w.waiver.plates.push(crate::waiver::SigPlate { n: *n, tx, ty, dark: *dark })
                }
                EntityDef::Clause { n, text, term, ink, .. } => w.waiver.clauses.push(crate::waiver::Clause {
                    n: *n,
                    tx,
                    ty,
                    text: text.clone(),
                    term: *term,
                    ink: ink.clone(),
                }),
                EntityDef::Squeak { red, blue, gallery, .. } => {
                    crate::squeak::spawn(&mut w, tx, ty, *red, *blue, *gallery)
                }
                EntityDef::Boulder { trigger, floor, .. } => crate::bouldering::spawn(&mut w, tx, ty, *trigger, *floor),
                EntityDef::Belay { winch, anchor, .. } => {
                    w.belay = Some(crate::bouldering::Belay::new(&mut w, tx, ty, *winch, anchor.clone()));
                }
                EntityDef::Fist { corner, .. } => crate::squeak::spawn_fist(&mut w, ty, *corner),
                EntityDef::Spotter { id, spots, bench, facing, plated, .. } => {
                    crate::spotters::spawn(&mut w, tx, ty, id, spots.as_deref(), *bench, facing.dir(), *plated)
                }
                EntityDef::Seesaw { .. } => crate::seesaw::spawn(&mut w, tx, ty),
            }
        }
        // Gates first (a `Not(..)` bridge starts out), then settle everything onto the floor so
        // the first tick is stable.
        mechs::update(&mut w);
        for i in 0..w.bodies.len() {
            if w.bodies[i].alive && !w.bodies[i].fly {
                physics::settle(&mut w, i);
            }
        }
        mechs::update(&mut w);
        w.events.clear();
        w
    }

    /// Advance one fixed 1/60 s tick.
    pub fn step(&mut self, input: &TickInput) {
        self.events.clear();
        self.tick += 1;
        for i in 0..4 {
            self.heroes[i].claimed = input[i].is_some();
            self.prev[i] = self.cur[i];
            self.cur[i] = input[i].unwrap_or(Buttons::NONE);
        }
        heroes::update(self);
        enemies::update(self);
        npcs::update(self);
        crate::bag::update(self);
        physics::update(self);
        crate::seesaw::update(self);
        heroes::post_physics(self);
        enemies::projectiles(self);
        enemies::clouds(self);
        mechs::contacts(self);
        mechs::update(self);
        crate::bouldering::update(self);
        crate::challenge::update(self);
        self.check_end();
        for s in &mut self.speech {
            s.ttl -= 1;
        }
        self.speech.retain(|s| s.ttl > 0);
    }

    /// The room is cleared once every hero stands in the exit. There's no fail state; the one
    /// dead end is [`World::rest_day`].
    fn check_end(&mut self) {
        if self.cleared || self.challenge.as_ref().is_some_and(|c| !c.solved) {
            return;
        }
        let all_in = (0..4).all(|i| {
            let b = &self.bodies[i];
            self.heroes[i].benched || (!self.heroes[i].downed && point_in(self.exit, b.cx(), b.cy()))
        });
        if all_in {
            self.cleared = true;
            let (x, y) = (to_px(self.exit.0), to_px(self.exit.1));
            self.emit(Ev::Clear, x, y);
        }
    }

    /// Take hero `h` out of the room (for leave-one-out tests): parked off the map, frozen in
    /// place, and not needed at the exit.
    pub fn bench(&mut self, h: usize) {
        self.heroes[h].benched = true;
        let b = &mut self.bodies[h];
        (b.x, b.y) = (-tiles(50), -tiles(50));
        b.spawn = (b.x, b.y);
        b.fly = true;
        b.frozen = true;
        b.alive = false;
    }

    /// Visibility at (x, y) in sub-pixels. In dark columns, Sweet Pete's glow is the only
    /// light until the room lights come on.
    pub fn lit(&self, x: i32, y: i32) -> bool {
        if !self.dark || self.lights_on || self.dark_width.is_some_and(|n| x >= tiles(n)) {
            return true;
        }
        let p = &self.bodies[PETE];
        p.alive && heroes::dist2(x, y, p.cx(), p.cy()) <= (tiles(PETE_GLOW) as i64).pow(2)
    }

    /// Whether a learned ability is usable in this room.
    pub fn knows(&self, a: crate::ability::Ability) -> bool {
        self.known.has(a)
    }

    /// Uruk and Andead are both down. Uruk is the only one who revives anyone else, and only
    /// Andead can haul Uruk to a refill, so nobody is left to get anyone up: time to restart.
    pub fn rest_day(&self) -> bool {
        self.heroes[heroes::URUK].downed && self.heroes[heroes::ANDEAD].downed
    }

    /// Body `i` is standing on Otto's grease.
    pub fn on_grease(&self, i: usize) -> bool {
        let (Some(g), b) = (self.grease, &self.bodies[i]) else { return false };
        let x = to_tile(b.cx());
        b.grounded && to_tile(b.bottom()) == g.ty && (g.x0..=g.x1).contains(&x)
    }

    pub fn hash(&self) -> u64 {
        let s = ron::to_string(self).expect("world serializes");
        fnv1a(s.as_bytes())
    }

    pub fn pressed(&self, hero: usize, b: Buttons) -> bool {
        self.cur[hero].has(b) && !self.prev[hero].has(b)
    }

    pub fn released(&self, hero: usize, b: Buttons) -> bool {
        !self.cur[hero].has(b) && self.prev[hero].has(b)
    }

    pub fn held(&self, hero: usize, b: Buttons) -> bool {
        self.cur[hero].has(b)
    }

    pub fn emit(&mut self, kind: Ev, x: i32, y: i32) {
        self.events.push(Event { kind, x, y });
    }

    pub fn emit_at(&mut self, kind: Ev, body: usize) {
        let b = &self.bodies[body];
        let (x, y) = (to_px(b.cx()), to_px(b.y));
        self.emit(kind, x, y);
    }

    pub fn say(&mut self, body: usize, text: &str, ttl: i32) {
        self.speech.retain(|s| s.body as usize != body);
        self.speech.push(Speech { body: body as u16, text: text.to_string(), ttl });
    }

    pub fn alloc_id(&mut self) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    pub fn hero(&self, h: HeroId) -> &Body {
        &self.bodies[h.index()]
    }

    /// Wake sleeping enemies within `radius` tiles of (x, y) (sub-pixels).
    pub fn noise(&mut self, x: i32, y: i32, radius: i32) {
        self.emit(Ev::Noise(radius), to_px(x), to_px(y));
        let r = tiles(radius) as i64;
        for i in FIRST_ENTITY..self.bodies.len() {
            let b = &self.bodies[i];
            if !b.alive || !b.asleep || b.frozen {
                continue;
            }
            let dx = (b.cx() - x) as i64;
            let dy = (b.cy() - y) as i64;
            if dx * dx + dy * dy <= r * r {
                enemies::wake(self, i);
            }
        }
        crate::brody::noise(self);
    }

    /// Line of sight between two points (sub-pixels), sampling every 4 px.
    pub fn los(&self, x0: i32, y0: i32, x1: i32, y1: i32) -> bool {
        let dx = (x1 - x0) as i64;
        let dy = (y1 - y0) as i64;
        let dist = isqrt(dx * dx + dy * dy);
        let steps = (dist / px(4) as i64).max(1);
        for s in 1..steps {
            let x = x0 + (dx * s / steps) as i32;
            let y = y0 + (dy * s / steps) as i32;
            if self.grid.get(to_tile(x), to_tile(y)).opaque() {
                return false;
            }
        }
        true
    }

    /// Total load a body puts on whatever supports it.
    pub fn load(&self, i: usize) -> i32 {
        let mut total = 0;
        let mut stack = vec![i];
        let mut guard = 0;
        while let Some(j) = stack.pop() {
            guard += 1;
            if guard > 64 {
                break;
            }
            let b = &self.bodies[j];
            if !b.alive {
                continue;
            }
            total += b.weight;
            if let Some(c) = b.carrying {
                stack.push(c as usize);
            }
            for (k, o) in self.bodies.iter().enumerate() {
                if o.alive && !o.frozen && o.carried_by.is_none() && o.grounded && o.support == Support::Body(j as u16)
                {
                    stack.push(k);
                }
            }
        }
        total
    }

    /// Bodies that others can stand on.
    pub fn is_platform_body(&self, i: usize) -> bool {
        let b = &self.bodies[i];
        if !b.alive || b.carried_by.is_some() {
            return false;
        }
        if b.frozen {
            return true;
        }
        if b.is_enemy() && b.asleep && b.flight.is_none() {
            return true;
        }
        if matches!(b.kind, Kind::Crate(_) | Kind::Seesaw(_) | Kind::Object(crate::challenge::Object::Mill)) {
            return true;
        }
        i == HeroId::Andead.index() && self.heroes[1].braced && !self.heroes[1].downed
    }

    pub fn drop_carried(&mut self, carrier: usize) {
        if let Some(c) = self.bodies[carrier].carrying.take() {
            let c = c as usize;
            self.bodies[c].carried_by = None;
            self.bodies[c].vx = 0;
            self.bodies[c].vy = 0;
        }
    }

    /// Arrows and blasts don't down a hero: they send them flying, off a ledge, into a pit or
    /// back toward the start. A Protect Sheet still soaks the hit. Returns true if it landed.
    pub fn knock_hero(&mut self, i: usize, (kx, ky): (i32, i32)) -> bool {
        let b = &self.bodies[i];
        if !b.alive || b.frozen || self.heroes[i].downed || self.heroes[i].invuln > 0 {
            return false;
        }
        if b.bubble {
            self.pop_bubble(i);
            self.heroes[i].invuln = 30;
            return false;
        }
        self.emit_at(Ev::Hurt(i as u16), i);
        if let Some(c) = self.bodies[i].carried_by {
            self.drop_carried(c as usize);
        }
        self.drop_carried(i);
        self.heroes[i].climbing = false;
        self.heroes[i].auto_release = false;
        self.heroes[i].aim = None;
        self.heroes[i].invuln = 30;
        // Back Day: a braced Andead doesn't budge.
        if self.heroes[i].braced {
            return true;
        }
        let b = &mut self.bodies[i];
        b.fly = false;
        b.vx = kx;
        b.vy = ky;
        b.grounded = false;
        b.stun = 30;
        true
    }

    /// Shove Jimothy like an arrow shoves a hero: he lets go of what he carries (and whoever
    /// carries him lets go), then flies. Off a ledge he falls; into a pit he goes back to Felyna.
    pub fn knock_jimothy(&mut self, (kx, ky): (i32, i32)) {
        let j = JIMOTHY;
        if let Some(c) = self.bodies[j].carried_by {
            self.drop_carried(c as usize);
        }
        self.drop_carried(j);
        self.emit_at(Ev::Hurt(j as u16), j);
        let b = &mut self.bodies[j];
        b.vx = kx;
        b.vy = ky;
        b.grounded = false;
        b.flight = Some(Flight { thrower: None, t: 0, pushed: true });
    }

    /// Hit a body. Heroes have no health: a bite that gets past a Protect Sheet downs them.
    /// Enemies lose `dmg` hp and are knocked out (asleep, hp refilled) at 0. Returns true if the
    /// hit landed (not blocked or immune).
    pub fn hurt(&mut self, i: usize, dmg: i32, knock: Option<(i32, i32)>) -> bool {
        let b = &self.bodies[i];
        if !b.alive || b.frozen {
            return false;
        }
        if let Some(h) = b.hero() {
            let hi = h.index();
            if self.heroes[hi].downed || self.heroes[hi].invuln > 0 {
                return false;
            }
            if self.bodies[i].bubble {
                self.pop_bubble(i);
                self.heroes[hi].invuln = 30;
                return false;
            }
            self.emit_at(Ev::Hurt(i as u16), i);
            if let Some((kx, ky)) = knock
                && self.bodies[i].carried_by.is_none()
            {
                self.bodies[i].vx = kx;
                self.bodies[i].vy = ky;
                self.bodies[i].stun = 14;
            }
            heroes::down(self, hi);
            return true;
        }
        match &self.bodies[i].kind {
            Kind::Jimothy | Kind::Clippy | Kind::Pete => {
                heroes::dismiss_familiar(self, i);
                true
            }
            Kind::Minion(_) => {
                self.emit_at(Ev::Hit(i as u16), i);
                heroes::crumble(self, i);
                true
            }
            Kind::Dummy(d) => {
                let flatten = d.costume && !d.down && dmg >= heroes::ANDEAD_HIT;
                self.emit_at(Ev::Hit(i as u16), i);
                self.bodies[i].stun = 20;
                if flatten {
                    if let Kind::Dummy(d) = &mut self.bodies[i].kind {
                        d.down = true;
                    }
                    self.emit_at(Ev::Defeat(i as u16), i);
                    self.say(i, "*squeak* (it was a costume)", 70);
                }
                true
            }
            Kind::Npc(_) => false,
            Kind::Swarm(_) => crate::swarm::hit(self, i, dmg),
            Kind::Brody(_) => crate::brody::hit(self, i),
            Kind::Spotter(_) => crate::spotters::hit(self, i, dmg),
            Kind::Squeak(_) => crate::squeak::hit(self, i, dmg),
            Kind::Rat(_) | Kind::Archer(_) | Kind::Logan(_) => {
                if self.bodies[i].is_armored() || (self.bodies[i].is_plated() && dmg < heroes::ANDEAD_HIT) {
                    self.emit_at(Ev::Tink, i);
                    return false;
                }
                self.bodies[i].hp -= dmg;
                self.emit_at(Ev::Hit(i as u16), i);
                let ko = self.bodies[i].hp <= 0;
                if ko {
                    self.emit_at(Ev::Defeat(i as u16), i);
                    self.drop_carried(i);
                    enemies::knock_out(self, i);
                } else if self.bodies[i].asleep {
                    enemies::wake(self, i);
                }
                if let Some((kx, ky)) = knock
                    && matches!(self.bodies[i].kind, Kind::Rat(_))
                {
                    self.bodies[i].vx = kx;
                    self.bodies[i].vy = ky;
                }
                if !ko {
                    self.bodies[i].stun = self.bodies[i].stun.max(20);
                }
                true
            }
            _ => false,
        }
    }

    pub fn pop_bubble(&mut self, i: usize) {
        self.bodies[i].bubble = false;
        self.heroes[3].bubble_on = None;
        self.emit_at(Ev::Pop(i as u16), i);
    }

    /// True if the rect (sub-pixels) overlaps any blocking tile.
    pub fn rect_blocked(&self, r: (i32, i32, i32, i32), pass: impl Into<crate::tiles::Pass>) -> bool {
        let pass = pass.into();
        let (tx0, ty0) = (to_tile(r.0), to_tile(r.1));
        let (tx1, ty1) = (to_tile(r.2 - 1), to_tile(r.3 - 1));
        for ty in ty0..=ty1 {
            for tx in tx0..=tx1 {
                if self.grid.get(tx, ty).blocks_for(pass) {
                    return true;
                }
            }
        }
        false
    }

    pub fn break_tile(&mut self, tx: i32, ty: i32) -> bool {
        match self.grid.get(tx, ty) {
            Tile::Cracked => {
                self.grid.set(tx, ty, Tile::Empty);
                self.emit(Ev::Break, tx * 16 + 8, ty * 16 + 8);
                true
            }
            Tile::Mirror => {
                // A mirror shatters along its whole vertical run.
                let mut y0 = ty;
                while self.grid.get(tx, y0 - 1) == Tile::Mirror {
                    y0 -= 1;
                }
                let mut y = y0;
                while self.grid.get(tx, y) == Tile::Mirror {
                    self.grid.set(tx, y, Tile::Empty);
                    self.emit(Ev::Break, tx * 16 + 8, y * 16 + 8);
                    y += 1;
                }
                true
            }
            _ => false,
        }
    }

    pub fn gate_open(&self, id: &str) -> bool {
        self.gates.iter().any(|g| g.id == id && g.open)
    }

    pub fn lever_on(&self, id: &str) -> bool {
        self.levers.iter().any(|l| l.id == id && l.on)
    }

    pub fn scale_reading(&self, id: &str) -> Option<i32> {
        self.scales.iter().find(|s| s.id == id).map(|s| s.reading)
    }

    pub fn hero_claimed(&self, i: usize) -> bool {
        self.heroes[i].claimed
    }
}
