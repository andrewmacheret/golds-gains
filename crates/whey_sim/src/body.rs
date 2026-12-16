//! Bodies: everything that moves, can be carried, thrown, frozen or stood on.

use serde::Serialize;

use crate::fixed::{SUB, px};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum HeroId {
    Uruk = 0,
    Andead = 1,
    Felyna = 2,
    Otto = 3,
}

impl HeroId {
    pub const ALL: [HeroId; 4] = [HeroId::Uruk, HeroId::Andead, HeroId::Felyna, HeroId::Otto];

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn from_index(i: usize) -> HeroId {
        HeroId::ALL[i % 4]
    }

    pub fn name(self) -> &'static str {
        match self {
            HeroId::Uruk => "Uruk",
            HeroId::Andead => "Andead",
            HeroId::Felyna => "Felyna",
            HeroId::Otto => "Otto",
        }
    }

    pub fn parse(s: &str) -> Option<HeroId> {
        match s.to_ascii_lowercase().as_str() {
            "uruk" | "u" => Some(HeroId::Uruk),
            "andead" | "a" => Some(HeroId::Andead),
            "felyna" | "f" => Some(HeroId::Felyna),
            "otto" | "o" => Some(HeroId::Otto),
            _ => None,
        }
    }

    pub fn letter(self) -> char {
        ['U', 'A', 'F', 'O'][self as usize]
    }

    pub fn max_hp(self) -> i32 {
        match self {
            HeroId::Uruk => 6,
            HeroId::Andead => 8,
            HeroId::Felyna => 4,
            HeroId::Otto => 2,
        }
    }
}

/// Fixed body slots: heroes 0..4, then the two familiars.
pub const JIMOTHY: usize = 4;
pub const CLIPPY: usize = 5;
pub const FIRST_ENTITY: usize = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Form {
    Elf,
    Panther,
    Armadillo,
}

impl Form {
    pub fn size(self) -> (i32, i32) {
        match self {
            Form::Elf => (10, 22),
            Form::Panther => (20, 17),
            Form::Armadillo => (12, 12),
        }
    }

    pub fn weight(self) -> i32 {
        match self {
            Form::Elf => 1400,
            Form::Panther => 1800,
            Form::Armadillo => 100,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Form::Elf => "elf",
            Form::Panther => "panther",
            Form::Armadillo => "armadillo",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum ItemKind {
    /// Beans: refill Felyna's Gas on touch.
    Snack,
    /// Uplink EnerGainZ: Uruk can't resist.
    Shake,
    /// Coffee: recharges Otto's Battery on touch.
    Coffee,
    /// A drumstick: Andead Devours it for Rage.
    Food,
    /// What's left of a defeated enemy. Andead Devours it for Rage.
    Corpse,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum RatState {
    Patrol,
    Chase,
    /// Winding up a punch (ticks left).
    Windup(i32),
    /// Just woke up, dazed (ticks left).
    Groggy(i32),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RatAi {
    pub state: RatState,
    pub cooldown: i32,
    pub name: String,
    pub target: Option<u16>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ArcherAi {
    pub armored: bool,
    /// Watched rectangle in sub-pixels (x0, y0, x1, y1).
    pub watch: (i32, i32, i32, i32),
    pub draw: i32,
    pub cooldown: i32,
    pub target: Option<u16>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub enum Kind {
    Hero(HeroId),
    Jimothy,
    Clippy,
    Plate,
    Item(ItemKind),
    Rat(RatAi),
    Archer(ArcherAi),
    Dummy,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Support {
    None,
    Tile(i32, i32),
    Body(u16),
    Arrow(u32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Flight {
    pub thrower: Option<u16>,
    pub t: i32,
    /// Rolls and bounces (the armadillo ball).
    pub ball: bool,
    /// Shoved (belch / knockback) rather than thrown: doesn't press targets.
    pub pushed: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Body {
    pub kind: Kind,
    pub alive: bool,
    /// Top-left corner in sub-pixels.
    pub x: i32,
    pub y: i32,
    pub vx: i32,
    pub vy: i32,
    /// Size in pixels.
    pub w: i32,
    pub h: i32,
    pub facing: i32,
    pub grounded: bool,
    pub support: Support,
    pub hp: i32,
    pub max_hp: i32,
    /// Tenths of a pound.
    pub weight: i32,
    pub carried_by: Option<u16>,
    pub carrying: Option<u16>,
    pub flight: Option<Flight>,
    pub frozen: bool,
    /// Freeze at the apex of the next flight (Freeze Panes cast on a carried body).
    pub primed: bool,
    pub bubble: bool,
    pub asleep: bool,
    /// No gravity (Clippy, climbing Uruk).
    pub fly: bool,
    pub stun: i32,
    pub hurt: i32,
    pub drop_through: i32,
    /// Wall touched this tick (-1, 0, 1).
    pub wall: i32,
    pub spawn: (i32, i32),
    pub safe: (i32, i32),
    pub anim: u32,
}

impl Body {
    pub fn new(kind: Kind, w: i32, h: i32, hp: i32, weight: i32) -> Body {
        Body {
            kind,
            alive: true,
            x: 0,
            y: 0,
            vx: 0,
            vy: 0,
            w,
            h,
            facing: 1,
            grounded: false,
            support: Support::None,
            hp,
            max_hp: hp,
            weight,
            carried_by: None,
            carrying: None,
            flight: None,
            frozen: false,
            primed: false,
            bubble: false,
            asleep: false,
            fly: false,
            stun: 0,
            hurt: 0,
            drop_through: 0,
            wall: 0,
            spawn: (0, 0),
            safe: (0, 0),
            anim: 0,
        }
    }

    /// Place so that the feet are at the bottom of tile (tx, ty), centred.
    pub fn place_on_tile(&mut self, tx: i32, ty: i32) {
        self.x = px(tx * 16 + 8) - self.w * SUB / 2;
        self.y = px((ty + 1) * 16) - self.h * SUB;
        self.spawn = (self.x, self.y);
        self.safe = (self.x, self.y);
    }

    pub fn cx(&self) -> i32 {
        self.x + self.w * SUB / 2
    }

    pub fn cy(&self) -> i32 {
        self.y + self.h * SUB / 2
    }

    pub fn bottom(&self) -> i32 {
        self.y + self.h * SUB
    }

    pub fn right(&self) -> i32 {
        self.x + self.w * SUB
    }

    pub fn rect(&self) -> (i32, i32, i32, i32) {
        (self.x, self.y, self.right(), self.bottom())
    }

    pub fn overlaps(&self, o: &Body) -> bool {
        rects_overlap(self.rect(), o.rect())
    }

    pub fn overlaps_rect(&self, r: (i32, i32, i32, i32)) -> bool {
        rects_overlap(self.rect(), r)
    }

    pub fn hero(&self) -> Option<HeroId> {
        match self.kind {
            Kind::Hero(h) => Some(h),
            _ => None,
        }
    }

    pub fn is_enemy(&self) -> bool {
        matches!(self.kind, Kind::Rat(_) | Kind::Archer(_))
    }

    pub fn is_armored(&self) -> bool {
        matches!(&self.kind, Kind::Archer(a) if a.armored)
    }

    pub fn is_familiar(&self) -> bool {
        matches!(self.kind, Kind::Jimothy | Kind::Clippy)
    }

    /// An awake, active enemy (triggers flaws, attacks).
    pub fn is_awake_enemy(&self) -> bool {
        self.alive && self.is_enemy() && !self.asleep && !self.frozen
    }

    /// Resize keeping the feet and horizontal centre in place.
    pub fn resize_feet(&mut self, w: i32, h: i32) {
        let cx = self.cx();
        let bottom = self.bottom();
        self.w = w;
        self.h = h;
        self.x = cx - w * SUB / 2;
        self.y = bottom - h * SUB;
    }
}

pub fn rects_overlap(a: (i32, i32, i32, i32), b: (i32, i32, i32, i32)) -> bool {
    a.0 < b.2 && b.0 < a.2 && a.1 < b.3 && b.1 < a.3
}

pub fn point_in(r: (i32, i32, i32, i32), x: i32, y: i32) -> bool {
    x >= r.0 && x < r.2 && y >= r.1 && y < r.3
}

pub fn plate_size(lb10: i32) -> i32 {
    match lb10 {
        450.. => 14,
        250.. => 12,
        100.. => 10,
        50.. => 8,
        _ => 6,
    }
}
