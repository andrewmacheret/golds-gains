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
}

/// Fixed body slots: heroes 0..4, then the familiars.
pub const JIMOTHY: usize = 4;
pub const CLIPPY: usize = 5;
/// Sweet Pete, Felyna's glowing slug.
pub const PETE: usize = 6;
pub const FIRST_ENTITY: usize = 7;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Form {
    Elf,
    Panther,
}

impl Form {
    pub fn size(self) -> (i32, i32) {
        match self {
            Form::Elf => (10, 22),
            Form::Panther => (20, 17),
        }
    }

    pub fn weight(self) -> i32 {
        match self {
            Form::Elf => 1400,
            // Lean and mean: a panther is lighter than the elf who becomes one.
            Form::Panther => 950,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Form::Elf => "elf",
            Form::Panther => "panther",
        }
    }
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
    /// A Bro Rat's front plate: darts, chalk and thrown things tink off. Only Andead's charge or
    /// SMASH knocks one out.
    pub plated: bool,
    /// A skeleton rat: no lungs, so gas does nothing. Knocked out, it's a bone pile that noise
    /// reassembles and Otto's Staff can raise.
    pub skeleton: bool,
    /// Chained to his bench (3-1's Brad): never moves off his spot and can't be carried.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub chained: bool,
}

/// A training dummy. Exam dummies wear a number (`id`) and are bolted to their props.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DummyAi {
    pub id: String,
    /// Wears a rat costume: counts as an awake enemy until Andead's charge flattens it.
    pub costume: bool,
    /// Flattened (costume dummies only), for good.
    pub down: bool,
    /// Hangs from the rope tile at (tx, ty) until the rope burns.
    pub hang: Option<(i32, i32)>,
}

/// Friendly NPCs. Flo, DOD and Trent are scenery; Salmonela and Leena follow rules.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, serde::Deserialize)]
pub enum Npc {
    Flo,
    Dod,
    Trent,
    /// Follows Jimothy when he's within 4 tiles.
    Salmonela,
    /// Backs away from Andead.
    Leena,
    /// Salmonela and Leena, fused on the Hug Pad.
    Salmonleena,
}

impl Npc {
    pub fn size(self) -> (i32, i32) {
        match self {
            Npc::Salmonela | Npc::Leena => (12, 14),
            Npc::Salmonleena => (16, 22),
            Npc::Flo => (14, 24),
            Npc::Dod => (16, 26),
            Npc::Trent => (16, 28),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Npc::Flo => "Flo",
            Npc::Dod => "DOD",
            Npc::Trent => "Trent",
            Npc::Salmonela => "Salmonela",
            Npc::Leena => "Leena",
            Npc::Salmonleena => "Salmonleena",
        }
    }
}

/// A raised skeleton (Staff of the Necrotrainer).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MinionAi {
    pub name: String,
    /// The skeleton rat it was, for when it crumbles back into a bone pile.
    pub rat: String,
    /// Still marching (stops for good once blocked).
    pub marching: bool,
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
    Object(crate::challenge::Object),
    Rat(RatAi),
    Archer(ArcherAi),
    Dummy(DummyAi),
    Npc(Npc),
    /// Logan the Broserker (boss 1-B2), see [`crate::logan`].
    Logan(crate::logan::LoganAi),
    Pete,
    /// Something heavy (over 150 lb) that only Andead's Meathooks move; the string is its look.
    Crate(String),
    /// A skeleton Otto raised from a bone pile: marches on until blocked.
    Minion(MinionAi),
    /// Fifty rats as one mass (2-4), see [`crate::swarm`].
    Swarm(crate::swarm::SwarmAi),
    /// A heavy bag swinging on its chain (2-2), see [`crate::bag`].
    Bag(crate::bag::BagAi),
    /// Brody the Necrotrainer behind his desk (boss 2-B), see [`crate::brody`].
    Brody(crate::brody::BrodyAi),
    /// A globold spotter, or T-Bone on his bench (3-2), see [`crate::spotters`].
    Spotter(crate::spotters::SpotterAi),
    /// Ringmaster Squeak (3-B), see [`crate::squeak`].
    Squeak(crate::squeak::SqueakAi),
    /// One of Squeak's mage fists.
    Fist(crate::squeak::FistAi),
    Boulder(crate::bouldering::Boulder),
    /// The seesaw's up end (3-3), see [`crate::seesaw`].
    Seesaw(crate::seesaw::SeesawAi),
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
    /// Enemy toughness: at 0 an enemy is knocked out (asleep) and its hp refills. Heroes have
    /// no health; any hit that gets through downs them.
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
    /// Where the body started the room. Heroes get up here; things that fall in pits return here.
    pub spawn: (i32, i32),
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
            anim: 0,
        }
    }

    /// Place so that the feet are at the bottom of tile (tx, ty), centred.
    pub fn place_on_tile(&mut self, tx: i32, ty: i32) {
        self.x = px(tx * 16 + 8) - self.w * SUB / 2;
        self.y = px((ty + 1) * 16) - self.h * SUB;
        self.spawn = (self.x, self.y);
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
        matches!(
            self.kind,
            Kind::Rat(_) | Kind::Archer(_) | Kind::Logan(_) | Kind::Swarm(_) | Kind::Spotter(_) | Kind::Squeak(_)
        )
    }

    pub fn is_armored(&self) -> bool {
        matches!(&self.kind, Kind::Archer(a) if a.armored)
            || matches!(self.kind, Kind::Logan(_))
            || matches!(&self.kind, Kind::Spotter(s) if s.bench || s.spotted)
            || matches!(self.kind, Kind::Squeak(_))
    }

    /// A skeleton rat (awake or a bone pile).
    pub fn is_skeleton(&self) -> bool {
        matches!(&self.kind, Kind::Rat(r) if r.skeleton)
    }

    /// Darts, chalk and thrown things tink off.
    pub fn is_plated(&self) -> bool {
        matches!(&self.kind, Kind::Rat(r) if r.plated)
    }

    /// A rat chained to his spot.
    pub fn is_chained(&self) -> bool {
        matches!(&self.kind, Kind::Rat(r) if r.chained)
    }

    pub fn is_dummy(&self) -> bool {
        matches!(self.kind, Kind::Dummy(_))
    }

    /// The workshop's practice dummy: fair game for darts and pounces. Exam dummies wear numbers.
    pub fn is_practice_dummy(&self) -> bool {
        matches!(&self.kind, Kind::Dummy(d) if d.id.is_empty())
    }

    /// A costumed dummy still standing: Andead can't tell it from a rat.
    pub fn is_costume_up(&self) -> bool {
        self.alive && matches!(&self.kind, Kind::Dummy(d) if d.costume && !d.down)
    }

    pub fn npc(&self) -> Option<Npc> {
        match self.kind {
            Kind::Npc(n) => Some(n),
            _ => None,
        }
    }

    /// Gym rats (and Logan) stop to listen to an MLM pitch. Globolds have heard it all before.
    pub fn hears_pitches(&self) -> bool {
        matches!(self.kind, Kind::Rat(_))
    }

    pub fn is_familiar(&self) -> bool {
        matches!(self.kind, Kind::Jimothy | Kind::Clippy | Kind::Pete)
    }

    /// An awake, active enemy (triggers flaws, attacks).
    pub fn is_awake_enemy(&self) -> bool {
        (self.alive && self.is_enemy() && !self.asleep && !self.frozen) || self.is_costume_up()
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
