//! World state, room construction and the fixed-step update.

use serde::Serialize;

use crate::body::*;
use crate::fixed::*;
use crate::input::{Buttons, TickInput};
use crate::room::{Cond, EntityDef, Facing, GateMode, RoomDef, lb10};
use crate::tiles::{Tile, TileGrid};
use crate::{enemies, heroes, mechs, physics};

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
    Devour,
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
    Shift(u8),
    ShiftFail,
    Noise(i32),
    Clear,
    Fail,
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

/// Every hero's resource holds this many pips; refills top it up to full.
pub const PIP_MAX: u8 = 3;

/// Per-hero state beyond the body. Fields unused by a hero stay at defaults.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct HeroState {
    pub claimed: bool,
    pub downed: bool,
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
    // Andead
    pub braced: bool,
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
}

impl HeroState {
    fn new() -> Self {
        HeroState {
            claimed: false,
            downed: false,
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
            braced: false,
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
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Lever {
    pub id: String,
    pub tx: i32,
    pub ty: i32,
    pub heavy: bool,
    pub on: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Button {
    pub id: String,
    pub tx: i32,
    pub ty: i32,
    pub threshold: i32,
    pub latch: bool,
    pub target: bool,
    pub pressed: bool,
    /// Target buttons stay pressed for this many ticks.
    pub timer: i32,
    pub load: i32,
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
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum StaticKind {
    Fountain,
    /// Uplink protein station: refills Uruk's Swoll once.
    Station,
    /// Wall outlet: recharges Otto's Battery once.
    Outlet,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Static {
    pub kind: StaticKind,
    pub tx: i32,
    pub ty: i32,
    pub used: bool,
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
    pub failed: bool,
    #[serde(skip)]
    pub events: Vec<Event>,
}

pub const HERO_SIZES: [(i32, i32); 4] = [(12, 26), (16, 28), (10, 22), (10, 20)];
pub const HERO_WEIGHTS: [i32; 4] = [2600, 3200, 1400, 1500];

impl World {
    pub fn new(room: &RoomDef) -> World {
        let mut w = World {
            room: room.key.clone(),
            tick: 0,
            grid: room.grid.clone(),
            bodies: Vec::new(),
            heroes: std::array::from_fn(|h| HeroState { pips: room.pips[h].min(PIP_MAX), ..HeroState::new() }),
            levers: Vec::new(),
            buttons: Vec::new(),
            scales: Vec::new(),
            gates: Vec::new(),
            statics: Vec::new(),
            signs: Vec::new(),
            exit: (0, 0, 0, 0),
            projectiles: Vec::new(),
            clouds: Vec::new(),
            speech: Vec::new(),
            rng: Rng(0x9e37_79b9_7f4a_7c15 ^ fnv1a(room.key.as_bytes())),
            next_id: 1,
            cur: [Buttons::NONE; 4],
            prev: [Buttons::NONE; 4],
            cleared: false,
            failed: false,
            events: Vec::new(),
        };
        for (i, h) in HeroId::ALL.iter().enumerate() {
            let (bw, bh) = HERO_SIZES[i];
            let mut b = Body::new(Kind::Hero(*h), bw, bh, h.max_hp(), HERO_WEIGHTS[i]);
            let (tx, ty) = room.heroes[i];
            b.place_on_tile(tx, ty);
            w.bodies.push(b);
        }
        let mut jim = Body::new(Kind::Jimothy, 10, 10, 1, 0);
        jim.alive = false;
        w.bodies.push(jim);
        let mut clippy = Body::new(Kind::Clippy, 10, 10, 1, 0);
        clippy.alive = false;
        clippy.fly = true;
        w.bodies.push(clippy);

        for e in &room.entities {
            let (tx, ty) = room.anchor(e.at()).expect("validated anchor");
            match e {
                EntityDef::Lever { id, heavy, .. } => {
                    w.levers.push(Lever { id: id.clone(), tx, ty, heavy: *heavy, on: false })
                }
                EntityDef::Button { id, lb, latch, target, .. } => w.buttons.push(Button {
                    id: id.clone(),
                    tx,
                    ty,
                    threshold: lb10(*lb),
                    latch: *latch,
                    target: *target,
                    pressed: false,
                    timer: 0,
                    load: 0,
                }),
                EntityDef::Scale { id, width, .. } => {
                    w.scales.push(Scale { id: id.clone(), tx, ty, width: *width, reading: 0 })
                }
                EntityDef::Gate { id, size, mode, cond, latch, .. } => {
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
                    });
                    let tile = match mode {
                        GateMode::Door => Tile::DoorClosed(idx),
                        GateMode::Bridge => Tile::BridgeOff(idx),
                    };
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
                EntityDef::Rat { name, asleep, facing, .. } => {
                    let names = ["Jake", "Blake", "Chad", "Todd", "Kyle", "Spike"];
                    let name = name.clone().unwrap_or_else(|| {
                        let n = w.bodies.iter().filter(|b| matches!(b.kind, Kind::Rat(_))).count();
                        names[n % names.len()].to_string()
                    });
                    let mut b = Body::new(
                        Kind::Rat(RatAi { state: RatState::Patrol, cooldown: 0, name, target: None }),
                        14,
                        18,
                        2,
                        600,
                    );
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
                EntityDef::Dummy { .. } => {
                    let mut b = Body::new(Kind::Dummy, 12, 24, 99, 0);
                    b.place_on_tile(tx, ty);
                    w.bodies.push(b);
                }
                EntityDef::Snack { .. }
                | EntityDef::Shake { .. }
                | EntityDef::Coffee { .. }
                | EntityDef::Food { .. } => {
                    let k = match e {
                        EntityDef::Snack { .. } => ItemKind::Snack,
                        EntityDef::Shake { .. } => ItemKind::Shake,
                        EntityDef::Coffee { .. } => ItemKind::Coffee,
                        _ => ItemKind::Food,
                    };
                    let mut b = Body::new(Kind::Item(k), 8, 10, 1, 0);
                    b.place_on_tile(tx, ty);
                    w.bodies.push(b);
                }
                EntityDef::Fountain { .. } => {
                    w.statics.push(Static { kind: StaticKind::Fountain, tx, ty, used: false })
                }
                EntityDef::Station { .. } => w.statics.push(Static { kind: StaticKind::Station, tx, ty, used: false }),
                EntityDef::Outlet { .. } => w.statics.push(Static { kind: StaticKind::Outlet, tx, ty, used: false }),
            }
        }
        // Settle everything onto the floor so the first tick is stable.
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
        physics::update(self);
        heroes::post_physics(self);
        enemies::projectiles(self);
        enemies::clouds(self);
        mechs::contacts(self);
        mechs::update(self);
        self.check_end();
        for s in &mut self.speech {
            s.ttl -= 1;
        }
        self.speech.retain(|s| s.ttl > 0);
    }

    fn check_end(&mut self) {
        if self.cleared || self.failed {
            return;
        }
        let all_in = (0..4).all(|i| {
            let b = &self.bodies[i];
            !self.heroes[i].downed && point_in(self.exit, b.cx(), b.cy())
        });
        if all_in {
            self.cleared = true;
            let (x, y) = (to_px(self.exit.0), to_px(self.exit.1));
            self.emit(Ev::Clear, x, y);
            return;
        }
        let any_claimed = self.heroes.iter().any(|h| h.claimed);
        let uruk_down = self.heroes[0].downed;
        let claimed_all_down = any_claimed && self.heroes.iter().filter(|h| h.claimed).all(|h| h.downed);
        if uruk_down || claimed_all_down {
            self.failed = true;
            let b = &self.bodies[0];
            let (x, y) = (to_px(b.cx()), to_px(b.y));
            self.emit(Ev::Fail, x, y);
        }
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

    /// Damage a body. Returns true if it took the hit (not blocked or immune).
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
            self.heroes[hi].invuln = 60;
            self.bodies[i].hp -= dmg;
            self.emit_at(Ev::Hurt(i as u16), i);
            if let Some((kx, ky)) = knock
                && self.bodies[i].carried_by.is_none()
            {
                self.bodies[i].vx = kx;
                self.bodies[i].vy = ky;
                self.bodies[i].stun = 14;
            }
            if self.bodies[i].hp <= 0 {
                self.bodies[i].hp = 0;
                heroes::down(self, hi);
            }
            return true;
        }
        match &self.bodies[i].kind {
            Kind::Jimothy | Kind::Clippy => {
                heroes::dismiss_familiar(self, i);
                true
            }
            Kind::Dummy => {
                self.emit_at(Ev::Hit(i as u16), i);
                self.bodies[i].stun = 20;
                true
            }
            Kind::Rat(_) | Kind::Archer(_) => {
                if self.bodies[i].is_armored() {
                    self.emit_at(Ev::Tink, i);
                    return false;
                }
                self.bodies[i].hp -= dmg;
                self.emit_at(Ev::Hit(i as u16), i);
                if self.bodies[i].asleep {
                    enemies::wake(self, i);
                }
                if let Some((kx, ky)) = knock
                    && matches!(self.bodies[i].kind, Kind::Rat(_))
                {
                    self.bodies[i].vx = kx;
                    self.bodies[i].vy = ky;
                }
                self.bodies[i].stun = self.bodies[i].stun.max(20);
                if self.bodies[i].hp <= 0 {
                    self.bodies[i].alive = false;
                    self.emit_at(Ev::Defeat(i as u16), i);
                    self.drop_carried(i);
                    self.leave_corpse(i);
                }
                true
            }
            _ => false,
        }
    }

    /// A defeated enemy leaves a body behind: something heavy to carry, or a snack for Andead.
    fn leave_corpse(&mut self, i: usize) {
        let (cx, bottom, facing) = (self.bodies[i].cx(), self.bodies[i].bottom(), self.bodies[i].facing);
        let mut c = Body::new(Kind::Item(ItemKind::Corpse), 14, 8, 1, self.bodies[i].weight);
        c.x = cx - px(7);
        c.y = bottom - px(8);
        c.facing = facing;
        if self.rect_blocked(c.rect(), false) {
            c.y = self.bodies[i].y;
        }
        self.bodies.push(c);
    }

    pub fn pop_bubble(&mut self, i: usize) {
        self.bodies[i].bubble = false;
        self.heroes[3].bubble_on = None;
        self.emit_at(Ev::Pop(i as u16), i);
    }

    /// True if the rect (sub-pixels) overlaps any blocking tile.
    pub fn rect_blocked(&self, r: (i32, i32, i32, i32), passes_grate: bool) -> bool {
        let (tx0, ty0) = (to_tile(r.0), to_tile(r.1));
        let (tx1, ty1) = (to_tile(r.2 - 1), to_tile(r.3 - 1));
        for ty in ty0..=ty1 {
            for tx in tx0..=tx1 {
                if self.grid.get(tx, ty).blocks(passes_grate) {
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
