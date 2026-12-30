//! Barks: the first time a hero comes near a kind of object, they say a very short line about
//! it, so players can tell what the thing is and (often) who has the know-how to use it.
//!
//! Lines live in `assets/barks.ron`, one per [`Thing`] per hero. Pets never speak, and Andead
//! only grunts: `(grunt!)` for things he can act on ([`andead_acts_on`]), `(grunt)` otherwise.
//!
//! Barks are cosmetic. [`Barker`] only ever reads the [`World`], so it can't change a hash, a
//! replay, a solution script or F10 watch. It is stepped by the shell after each sim tick.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::body::{Body, FIRST_ENTITY, Kind};
use crate::fixed::{px, tiles, to_tile};
use crate::heroes::{ANDEAD, FELYNA, OTTO, URUK};
use crate::mechs;
use crate::room::{GateMode, Hit, Refill};
use crate::tiles::{Pass, Tile, TileGrid};
use crate::world::{Ev, StaticKind, World};

/// Every kind of object a hero can bark about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Thing {
    // Levers.
    Lever,
    StiffLever,
    HeavyLever,
    Pin,
    Padlock,
    Breaker,
    // Buttons and targets.
    PressurePlate,
    Lift,
    Buzzer,
    Bell,
    CurtainRope,
    Target,
    Valve,
    // Scales.
    Scale,
    Podium,
    // Gates.
    Door,
    Hatch,
    Shutter,
    Curtain,
    RevolvingDoor,
    Bridge,
    Shelf,
    Forklift,
    RopeLadder,
    // Tiles.
    CrackedWall,
    Mirror,
    Cobweb,
    Bars,
    Holds,
    Ladder,
    CatFlap,
    Rope,
    Mousehole,
    Salt,
    // Refills and supplements.
    Station,
    Drumstick,
    Beans,
    Outlet,
    Burrito,
    Proffee,
    Cola,
    GainzBar,
    Platter,
    Shake,
    Fountain,
    // Things that move.
    WeightPlate,
    Dummy,
    ExamDummy,
    CostumeDummy,
    SparringDummy,
    HugPad,
    Crate,
    BonePile,
    RatHeap,
    HeavyBag,
    Fan,
    // Brody's waiver.
    SigPlate,
    Waiver,
    /// Brody the Necrotrainer, behind his desk (2-B).
    Brody,
    /// Ringmaster Squeak, his mage fists, the red corner, the blue pad and his pocket sand (3-B).
    Squeak,
    Fist,
    RedCorner,
    BluePad,
    Sand,
    /// A globold spotter, or T-Bone benching under its beam (3-2).
    Spotter,
    /// The seesaw in the kettlebell corner (3-3).
    Seesaw,
    Boulder,
    Winch,
    Harness,
    BeltRun,
    WebKnot,
    SnakeDoor,
    HydraHead,
    Cowbell,
    YogurtPool,
    Potato,
    Elemental,
    KitchenPass,
    Camera,
    Booth,
    Statue,
    Alarm,
    Snoopy,
    Cake,
}

impl Thing {
    pub const ALL: [Thing; 84] = [
        Thing::Lever,
        Thing::StiffLever,
        Thing::HeavyLever,
        Thing::Pin,
        Thing::Padlock,
        Thing::Breaker,
        Thing::PressurePlate,
        Thing::Lift,
        Thing::Buzzer,
        Thing::Bell,
        Thing::CurtainRope,
        Thing::Target,
        Thing::Valve,
        Thing::Scale,
        Thing::Podium,
        Thing::Door,
        Thing::Hatch,
        Thing::Shutter,
        Thing::Curtain,
        Thing::RevolvingDoor,
        Thing::Bridge,
        Thing::Shelf,
        Thing::Forklift,
        Thing::RopeLadder,
        Thing::CrackedWall,
        Thing::Mirror,
        Thing::Cobweb,
        Thing::Bars,
        Thing::Holds,
        Thing::Ladder,
        Thing::CatFlap,
        Thing::Rope,
        Thing::Mousehole,
        Thing::Salt,
        Thing::Station,
        Thing::Drumstick,
        Thing::Beans,
        Thing::Outlet,
        Thing::Burrito,
        Thing::Proffee,
        Thing::Cola,
        Thing::GainzBar,
        Thing::Platter,
        Thing::Shake,
        Thing::Fountain,
        Thing::WeightPlate,
        Thing::Dummy,
        Thing::ExamDummy,
        Thing::CostumeDummy,
        Thing::SparringDummy,
        Thing::HugPad,
        Thing::Crate,
        Thing::BonePile,
        Thing::RatHeap,
        Thing::HeavyBag,
        Thing::Fan,
        Thing::SigPlate,
        Thing::Waiver,
        Thing::Brody,
        Thing::Squeak,
        Thing::Fist,
        Thing::RedCorner,
        Thing::BluePad,
        Thing::Sand,
        Thing::Spotter,
        Thing::Seesaw,
        Thing::Boulder,
        Thing::Winch,
        Thing::Harness,
        Thing::BeltRun,
        Thing::WebKnot,
        Thing::SnakeDoor,
        Thing::HydraHead,
        Thing::Cowbell,
        Thing::YogurtPool,
        Thing::Potato,
        Thing::Elemental,
        Thing::KitchenPass,
        Thing::Camera,
        Thing::Booth,
        Thing::Statue,
        Thing::Alarm,
        Thing::Snoopy,
        Thing::Cake,
    ];

    /// What the object is, for `docs/BARKS.md`.
    pub fn name(self) -> &'static str {
        match self {
            Thing::Lever => "Lever",
            Thing::StiffLever => "Stiff (rusted) lever",
            Thing::HeavyLever => "Heavy lever",
            Thing::Pin => "Pin lever",
            Thing::Padlock => "Padlock",
            Thing::Breaker => "Breaker (stiff lever: the lights)",
            Thing::PressurePlate => "Pressure plate",
            Thing::Lift => "Lift",
            Thing::Buzzer => "Buzzer",
            Thing::Bell => "Bell",
            Thing::CurtainRope => "Curtain rope",
            Thing::Target => "Target",
            Thing::Valve => "Shower valve (a hand turns it)",
            Thing::Scale => "Scale",
            Thing::Podium => "Podium scale",
            Thing::Door => "Door",
            Thing::Hatch => "Hatch (1-tile door)",
            Thing::Shutter => "Shutter",
            Thing::Curtain => "Curtain",
            Thing::RevolvingDoor => "Revolving door",
            Thing::Bridge => "Bridge (not there yet)",
            Thing::Shelf => "Drop shelf",
            Thing::Forklift => "Forklift",
            Thing::RopeLadder => "Rolled-up rope ladder",
            Thing::CrackedWall => "Cracked wall",
            Thing::Mirror => "Mirror",
            Thing::Cobweb => "Cobweb",
            Thing::Bars => "Bars",
            Thing::Holds => "Climbing holds",
            Thing::Ladder => "Ladder or chain",
            Thing::CatFlap => "Cat flap",
            Thing::Rope => "Hanging rope",
            Thing::Mousehole => "Vent or mousehole",
            Thing::Salt => "Salt on the floor",
            Thing::Station => "Protein station (Uruk)",
            Thing::Drumstick => "Turkey leg (Andead)",
            Thing::Beans => "Bowl of beans (Felyna)",
            Thing::Outlet => "Outlet (Otto)",
            Thing::Burrito => "Burrito (Andead, Felyna)",
            Thing::Proffee => "Proffee (Uruk, Otto)",
            Thing::Cola => "Gassy Cola (Felyna, Otto)",
            Thing::GainzBar => "Gainz Bar (Uruk, Andead)",
            Thing::Platter => "Cheat day platter (everyone)",
            Thing::Shake => "Pre-workout shake",
            Thing::Fountain => "Water fountain",
            Thing::WeightPlate => "Weight plate",
            Thing::Dummy => "Practice dummy",
            Thing::ExamDummy => "Exam dummy",
            Thing::CostumeDummy => "Rat-costume dummy",
            Thing::SparringDummy => "DOD's sparring dummy",
            Thing::HugPad => "Hug Pad",
            Thing::Crate => "Heavy crate (Meathooks)",
            Thing::BonePile => "Bone pile (skeleton rat, knocked out)",
            Thing::RatHeap => "Sleeping rat swarm (a heap you can climb)",
            Thing::HeavyBag => "Heavy bag (swinging; freeze it to stand on it)",
            Thing::Fan => "Fan (a belch spins it)",
            Thing::SigPlate => "Signature plate (Brody's waiver)",
            Thing::Waiver => "Brody's waiver (the fine print is on the wall)",
            Thing::Brody => "Brody the Necrotrainer (noise raises his bone piles)",
            Thing::Squeak => "Ringmaster Squeak (only Andead's charge knocks him out)",
            Thing::Fist => "Mage fist (punches its corner; frozen, it's a platform)",
            Thing::RedCorner => "Red corner (the whistle swaps you with the blue pad)",
            Thing::BluePad => "Blue pad (up by Squeak; only a heavyweight counts)",
            Thing::Sand => "Pocket sand (Andead can't see through it; a belch clears it)",
            Thing::Spotter => "Globold spotter (nothing it spots can be knocked out)",
            Thing::Boulder => "Falling boulder (freeze it for a foothold)",
            Thing::Winch => "Belay winch (Uruk cranks it from the deck)",
            Thing::BeltRun => "Generator treadmill",
            Thing::WebKnot => "Web junction",
            Thing::SnakeDoor => "Bisnakeles door",
            Thing::HydraHead => "Hydra necks",
            Thing::Cowbell => "Class reset bell",
            Thing::YogurtPool => "Yogurt pool",
            Thing::Potato => "Couch Potato",
            Thing::Elemental => "Flame elemental",
            Thing::KitchenPass => "Kitchen counter",
            Thing::Camera => "Security camera",
            Thing::Booth => "Cancellation booth",
            Thing::Statue => "Muscle statue",
            Thing::Alarm => "Emergency button",
            Thing::Snoopy => "Mechanical shield",
            Thing::Cake => "Kransekake tower",
            Thing::Harness => "Harness (Andead anchors it, then rides last)",
            Thing::Seesaw => "Seesaw (drop onto the up end to launch the down end; frozen, it's a step)",
        }
    }

    /// Refills and supplements: a hero only mentions these once they've had one themselves.
    pub fn power_up(self) -> bool {
        matches!(
            self,
            Thing::Station
                | Thing::Drumstick
                | Thing::Beans
                | Thing::Outlet
                | Thing::Burrito
                | Thing::Proffee
                | Thing::Cola
                | Thing::GainzBar
                | Thing::Platter
                | Thing::Shake
                | Thing::Fountain
        )
    }
}

/// Whether Andead can do something with this kind of object (pull, SMASH, charge, climb, stand
/// on and weigh down, eat). His line is `(grunt!)` for these and `(grunt)` for everything else.
pub fn andead_acts_on(t: Thing) -> bool {
    match t {
        Thing::Lever
        | Thing::StiffLever
        | Thing::HeavyLever
        | Thing::Pin
        | Thing::Padlock
        | Thing::Breaker
        | Thing::PressurePlate
        | Thing::Lift
        | Thing::Scale
        | Thing::Podium
        | Thing::CrackedWall
        | Thing::Mirror
        | Thing::Ladder
        | Thing::Drumstick
        | Thing::Burrito
        | Thing::GainzBar
        | Thing::Platter
        | Thing::Dummy
        | Thing::ExamDummy
        | Thing::CostumeDummy
        | Thing::Crate
        | Thing::RatHeap
        | Thing::SigPlate
        | Thing::Squeak
        | Thing::RedCorner
        | Thing::BluePad
        | Thing::Spotter
        | Thing::Harness
        | Thing::BeltRun
        | Thing::SnakeDoor
        | Thing::HydraHead
        | Thing::Cowbell
        | Thing::YogurtPool
        | Thing::Camera
        | Thing::Booth
        | Thing::Statue
        | Thing::Snoopy
        | Thing::Cake
        | Thing::Seesaw => true,
        Thing::Buzzer
        | Thing::Bell
        | Thing::CurtainRope
        | Thing::Target
        | Thing::Valve
        | Thing::Door
        | Thing::Hatch
        | Thing::Shutter
        | Thing::Curtain
        | Thing::RevolvingDoor
        | Thing::Bridge
        | Thing::Shelf
        | Thing::Forklift
        | Thing::RopeLadder
        | Thing::Cobweb
        | Thing::Bars
        | Thing::Holds
        | Thing::CatFlap
        | Thing::Rope
        | Thing::Mousehole
        | Thing::Station
        | Thing::Beans
        | Thing::Outlet
        | Thing::Proffee
        | Thing::Cola
        | Thing::Shake
        | Thing::Fountain
        | Thing::WeightPlate
        | Thing::SparringDummy
        | Thing::HugPad
        | Thing::Salt
        | Thing::BonePile
        | Thing::HeavyBag
        | Thing::Fan
        | Thing::Waiver
        | Thing::Boulder
        | Thing::Winch
        | Thing::WebKnot
        | Thing::Potato
        | Thing::Elemental
        | Thing::KitchenPass
        | Thing::Alarm
        | Thing::Fist
        | Thing::Sand
        | Thing::Brody => false,
    }
}

/// One line per hero (pets never speak).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lines {
    pub uruk: String,
    pub andead: String,
    pub felyna: String,
    pub otto: String,
}

impl Lines {
    pub fn get(&self, hero: usize) -> &str {
        match hero {
            0 => &self.uruk,
            1 => &self.andead,
            2 => &self.felyna,
            _ => &self.otto,
        }
    }
}

/// Every hero's line for every [`Thing`], from `assets/barks.ron`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Barks {
    pub lines: BTreeMap<Thing, Lines>,
}

pub const BARKS_FILE: &str = "barks.ron";

impl Barks {
    pub fn parse(text: &str) -> Result<Barks, String> {
        let lines = ron::from_str(text).map_err(|e| format!("{BARKS_FILE}: {e}"))?;
        Ok(Barks { lines })
    }

    pub fn load(assets: &Path) -> Result<Barks, String> {
        let path = assets.join(BARKS_FILE);
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Barks::parse(&text)
    }

    /// The hero's line about `thing`, if there is one. Pets (and anything past the four heroes)
    /// have none.
    pub fn line(&self, hero: usize, thing: Thing) -> Option<&str> {
        if hero >= 4 {
            return None;
        }
        self.lines.get(&thing).map(|l| l.get(hero)).filter(|s| !s.trim().is_empty())
    }

    /// The review table in `docs/BARKS.md`. `rooms` is (number, name) for each room, and `seen`
    /// lists the room numbers each thing turns up in.
    pub fn markdown(&self, rooms: &[(String, String)], seen: &BTreeMap<Thing, BTreeSet<String>>) -> String {
        let mut s = String::from(
            "# Barks\n\n\
             The first time a hero comes near a kind of object in a room, they say one short line \
             about it. Lines say what the thing is, and often who has the know-how to use it, \
             without giving away a solution.\n\n\
             - Each hero says each line once per room, and never repeats it for a second \
             identical object in the same room. Restarting the room doesn't replay lines.\n\
             - Nobody barks at what they can't see (a wall in the way, or the dark outside Sweet \
             Pete's glow), or at something that has done its job (a pulled lever, a pressed \
             button, a dropped ladder, a forklift that has moved).\n\
             - Refills, the shake and the fountain: a hero only barks about one once they've had \
             one themselves, so nobody comments on another hero's snack.\n\
             - Pets (Jimothy, Sweet Pete, Clippy) never speak.\n\
             - Andead only grunts: `(grunt!)` for things he can do something to, `(grunt)` \
             otherwise.\n\
             - Felyna says the same line as an elf or a panther.\n\n\
             Edit the lines in `assets/barks.ron`, then regenerate this file with \
             `UPDATE_BARKS_DOC=1 cargo test -p whey_sim --test barks`.\n\n",
        );
        let legend: Vec<String> = rooms.iter().map(|(n, name)| format!("{n} {name}")).collect();
        s += &format!("Rooms: {}.\n\n", legend.join(" · "));
        s += "| Object | Rooms | Uruk | Andead | Felyna | Otto |\n|---|---|---|---|---|---|\n";
        for t in Thing::ALL {
            let rooms = seen.get(&t).map(|r| r.iter().cloned().collect::<Vec<_>>().join(", "));
            let rooms = rooms.filter(|r| !r.is_empty()).unwrap_or_else(|| "–".into());
            let cell = |h: usize| self.line(h, t).unwrap_or("").replace('|', "&#124;");
            s += &format!("| {} | {rooms} | {} | {} | {} | {} |\n", t.name(), cell(0), cell(1), cell(2), cell(3));
        }
        s
    }
}

/// An object in the world, with its rectangle in sub-pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spot {
    pub thing: Thing,
    pub rect: (i32, i32, i32, i32),
}

fn tile_rect(tx: i32, ty: i32, w: i32, h: i32) -> (i32, i32, i32, i32) {
    (tiles(tx), tiles(ty), tiles(tx + w), tiles(ty + h))
}

fn tile_thing(t: Tile) -> Option<Thing> {
    match t {
        Tile::Cracked => Some(Thing::CrackedWall),
        Tile::Mirror => Some(Thing::Mirror),
        Tile::Web => Some(Thing::Cobweb),
        Tile::Grate => Some(Thing::Bars),
        Tile::Holds => Some(Thing::Holds),
        Tile::Ladder => Some(Thing::Ladder),
        Tile::CatFlap => Some(Thing::CatFlap),
        Tile::Rope => Some(Thing::Rope),
        Tile::Salt => Some(Thing::Salt),
        // Gates are classified from `World::gates`, scale pans from `World::scales`.
        Tile::Empty
        | Tile::Solid
        | Tile::OneWay
        | Tile::Scale(_)
        | Tile::DoorClosed(_)
        | Tile::DoorOpen(_)
        | Tile::BridgeOn(_)
        | Tile::BridgeOff(_) => None,
    }
}

fn lever_thing(heavy: bool, stiff: bool, look: Option<&str>) -> Thing {
    match look {
        Some("winch") => Thing::Winch,
        Some("pin") => Thing::Pin,
        Some("padlock") => Thing::Padlock,
        Some("breaker") => Thing::Breaker,
        _ if heavy => Thing::HeavyLever,
        _ if stiff => Thing::StiffLever,
        _ => Thing::Lever,
    }
}

fn button_thing(target: bool, only: Option<Hit>, look: Option<&str>) -> Option<Thing> {
    match (target, look) {
        (true, Some("buzzer")) => Some(Thing::Buzzer),
        (true, Some("bell")) => Some(Thing::Bell),
        (true, Some("valve")) => Some(Thing::Valve),
        (true, Some("curtain_rope")) => Some(Thing::CurtainRope),
        (true, Some("fan")) => Some(Thing::Fan),
        // Invisible ink: nobody notices it (that's the point).
        (true, Some("ink")) => None,
        // A gust target is the revolving door's jam: the door itself barks.
        (true, None) if only == Some(Hit::Gust) => None,
        (true, _) => Some(Thing::Target),
        (false, Some("lift")) => Some(Thing::Lift),
        (false, _) => Some(Thing::PressurePlate),
    }
}

fn gate_thing(mode: GateMode, open: bool, w: i32, h: i32, look: Option<&str>) -> Option<Thing> {
    match mode {
        // Open doors are just doorways.
        GateMode::Door if open => None,
        GateMode::Door => Some(match look {
            Some("shutter") => Thing::Shutter,
            Some("curtain") => Thing::Curtain,
            Some("revdoor") => Thing::RevolvingDoor,
            _ if h == 1 => Thing::Hatch,
            _ => Thing::Door,
        }),
        // The pallet is the forklift's: the forklift barks.
        GateMode::Bridge if look == Some("pallet") => None,
        GateMode::Bridge if w == 1 && h == 1 => Some(Thing::Shelf),
        GateMode::Bridge if open => None,
        GateMode::Bridge => Some(Thing::Bridge),
        // Open, these are ladder and mirror tiles; closed, the rolled-up ladder prop barks.
        GateMode::Ladder | GateMode::Mirror => None,
        // Salt is classified from its tiles.
        GateMode::Salt => None,
    }
}

/// Prop sprites that bark, and the props that are only set dressing.
pub fn prop_thing(sprite: &str) -> Option<Thing> {
    match sprite {
        "forklift" => Some(Thing::Forklift),
        "rope_ladder.rolled" => Some(Thing::RopeLadder),
        "waiver" => Some(Thing::Waiver),
        s if s.starts_with("podium.") => Some(Thing::Podium),
        _ => None,
    }
}

/// Prop sprites that are set dressing only (see [`prop_thing`]). A test makes sure every prop in
/// the rooms is one or the other.
pub const DECOR_PROPS: &[&str] = &["desk", "vending_machine", "trent_cousin.judge", "crate.not_tnt"];

/// Every look a room may give a lever, button or gate, and so a bark (see the classifiers above).
pub const KNOWN_LOOKS: &[&str] = &[
    "winch",
    "pin",
    "padlock",
    "buzzer",
    "bell",
    "curtain_rope",
    "lift",
    "shutter",
    "curtain",
    "revdoor",
    "pallet",
    "breaker",
    "valve",
    "fan",
    "ink",
];

fn refill_thing(r: Refill) -> Thing {
    match r {
        Refill::Station => Thing::Station,
        Refill::Drumstick => Thing::Drumstick,
        Refill::Beans => Thing::Beans,
        Refill::Outlet => Thing::Outlet,
        Refill::Burrito => Thing::Burrito,
        Refill::Proffee => Thing::Proffee,
        Refill::Cola => Thing::Cola,
        Refill::GainzBar => Thing::GainzBar,
        Refill::Platter => Thing::Platter,
    }
}

fn static_thing(k: StaticKind) -> Thing {
    match k {
        StaticKind::Fountain => Thing::Fountain,
        StaticKind::Shake => Thing::Shake,
        StaticKind::Refill(r) => refill_thing(r),
    }
}

/// Whether hero `h` gets anything from this refill, shake or fountain.
fn serves(k: StaticKind, h: usize) -> bool {
    match k {
        StaticKind::Refill(r) => r.charges(h),
        StaticKind::Fountain | StaticKind::Shake => h == URUK,
    }
}

/// The hero a pickup sound belongs to (see `mechs::charged` and `mechs::contacts`).
fn pickup_hero(ev: &Ev) -> Option<usize> {
    match ev {
        Ev::Station | Ev::Drink | Ev::Slurp => Some(URUK),
        Ev::Chomp => Some(ANDEAD),
        Ev::Snack => Some(FELYNA),
        Ev::Plug | Ev::Coffee => Some(OTTO),
        _ => None,
    }
}

/// The power-ups picked up this tick: (hero, kind).
pub fn pickups(w: &World) -> Vec<(usize, Thing)> {
    let mut v = Vec::new();
    for h in w.events.iter().filter_map(|e| pickup_hero(&e.kind)) {
        let me = &w.bodies[h];
        for s in w.statics.iter().filter(|s| serves(s.kind, h) && me.overlaps_rect(mechs::static_rect(s))) {
            let p = (h, static_thing(s.kind));
            if !v.contains(&p) {
                v.push(p);
            }
        }
    }
    v
}

fn body_thing(b: &Body) -> Option<Thing> {
    match &b.kind {
        Kind::Object(_) => None,
        Kind::Plate => Some(Thing::WeightPlate),
        Kind::Dummy(d) if d.costume => Some(Thing::CostumeDummy),
        Kind::Dummy(d) if !d.id.is_empty() => Some(Thing::ExamDummy),
        Kind::Dummy(_) => Some(Thing::Dummy),
        Kind::Crate(_) => Some(Thing::Crate),
        Kind::Rat(r) if r.skeleton && b.asleep => Some(Thing::BonePile),
        Kind::Swarm(_) if b.asleep && b.alive => Some(Thing::RatHeap),
        Kind::Bag(_) => Some(Thing::HeavyBag),
        Kind::Brody(_) => Some(Thing::Brody),
        Kind::Spotter(_) => Some(Thing::Spotter),
        Kind::Squeak(_) => Some(Thing::Squeak),
        Kind::Boulder(r) => (r.falling && !b.frozen).then_some(Thing::Boulder),
        Kind::Fist(_) => Some(Thing::Fist),
        Kind::Seesaw(_) => Some(Thing::Seesaw),
        Kind::Hero(_)
        | Kind::Jimothy
        | Kind::Clippy
        | Kind::Pete
        | Kind::Minion(_)
        | Kind::Rat(_)
        | Kind::Archer(_)
        | Kind::Npc(_)
        | Kind::Logan(_)
        | Kind::Swarm(_) => None,
    }
}

fn blocks(t: Tile) -> bool {
    t.blocks_for(Pass::default())
}

/// A one-tile-high crawlspace: open, with something solid above and a floor below.
fn crawlspace(g: &TileGrid, x: i32, y: i32) -> bool {
    g.get(x, y) == Tile::Empty
        && blocks(g.get(x, y - 1))
        && (blocks(g.get(x, y + 1)) || g.get(x, y + 1).is_platform_top())
}

/// The mouths of vents and mouseholes: crawlspace tiles that open onto a roomier space.
pub fn mouseholes(g: &TileGrid) -> Vec<(i32, i32)> {
    let mut v = Vec::new();
    for y in 0..g.h {
        for x in 0..g.w {
            if crawlspace(g, x, y)
                && [x - 1, x + 1].iter().any(|&n| n >= 0 && n < g.w && !blocks(g.get(n, y)) && !crawlspace(g, n, y))
            {
                v.push((x, y));
            }
        }
    }
    v
}

/// Every object in the room a hero could bark about right now: not the ones that have already
/// done their job (a pulled lever, a pressed button, a forklift that has moved its pallet).
/// Open doors, opened bridges, broken walls and burned cobwebs are gone from the room already.
pub fn spots(w: &World) -> Vec<Spot> {
    let mut v = Vec::new();
    let g = &w.grid;
    for y in 0..g.h {
        for x in 0..g.w {
            if let Some(thing) = tile_thing(g.get(x, y)) {
                v.push(Spot { thing, rect: tile_rect(x, y, 1, 1) });
            }
        }
    }
    for (x, y) in mouseholes(g) {
        v.push(Spot { thing: Thing::Mousehole, rect: tile_rect(x, y, 1, 1) });
    }
    let needs_lift = w.belay.as_ref().is_some_and(|b| w.bodies[..4].iter().any(|h| h.bottom() > b.deck(w)));
    for l in w.levers.iter().filter(|l| !l.on) {
        if l.look.as_deref() == Some("winch") && !needs_lift {
            continue;
        }
        v.push(Spot { thing: lever_thing(l.heavy, l.stiff, l.look.as_deref()), rect: tile_rect(l.tx, l.ty, 1, 1) });
    }
    for b in w.buttons.iter().filter(|b| !b.pressed) {
        if w.belay.as_ref().is_some_and(|lift| lift.anchor == b.id && lift.last_trip(w)) {
            continue;
        }
        if let Some(thing) = button_thing(b.target, b.only, b.look.as_deref()) {
            v.push(Spot { thing, rect: tile_rect(b.tx, b.ty, 1, 1) });
        }
    }
    let podiums: Vec<(i32, i32)> =
        w.props.iter().filter(|p| prop_thing(&p.sprite) == Some(Thing::Podium)).map(|p| (p.tx, p.ty)).collect();
    for s in &w.scales {
        // A scale dressed as a podium: the prop stands on or beside the pan.
        let podium =
            podiums.iter().any(|&(px, py)| px >= s.tx - 2 && px < s.tx + s.width + 2 && (py - s.ty).abs() <= 2);
        let thing = if podium { Thing::Podium } else { Thing::Scale };
        v.push(Spot { thing, rect: tile_rect(s.tx, s.ty - 1, s.width, 2) });
    }
    for gate in &w.gates {
        if let Some(thing) = gate_thing(gate.mode, gate.open, gate.w, gate.h, gate.look.as_deref()) {
            v.push(Spot { thing, rect: tile_rect(gate.tx, gate.ty, gate.w, gate.h) });
        }
    }
    for p in &w.props {
        // Showing its other sprite, the prop has done its job: the ladder is down, the forklift
        // has moved.
        let done = p.alt.is_some() && p.when.as_ref().is_some_and(|c| mechs::eval(w, c));
        match prop_thing(&p.sprite) {
            _ if done => {}
            Some(Thing::Forklift) => v.push(Spot { thing: Thing::Forklift, rect: tile_rect(p.tx - 1, p.ty - 1, 3, 2) }),
            Some(thing @ Thing::RopeLadder) => v.push(Spot { thing, rect: tile_rect(p.tx, p.ty, 1, 1) }),
            Some(Thing::Waiver) => v.push(Spot { thing: Thing::Waiver, rect: tile_rect(p.tx, p.ty - 1, 2, 2) }),
            _ => {}
        }
    }
    for s in &w.statics {
        v.push(Spot { thing: static_thing(s.kind), rect: mechs::static_rect(s) });
    }
    for b in w.bodies.iter().skip(FIRST_ENTITY).filter(|b| b.alive) {
        if let Some(thing) = body_thing(b) {
            v.push(Spot { thing, rect: b.rect() });
        }
    }
    for k in &w.bonkers {
        v.push(Spot { thing: Thing::SparringDummy, rect: tile_rect(k.tx, k.ty - 1, 1, 2) });
    }
    for &(x, y) in &w.hug_pads {
        v.push(Spot { thing: Thing::HugPad, rect: tile_rect(x, y, 1, 1) });
    }
    for p in &w.waiver.plates {
        v.push(Spot { thing: Thing::SigPlate, rect: tile_rect(p.tx, p.ty, 1, 1) });
    }
    if let Some(b) = &w.belay
        && !w.levers[b.lever].on
        && needs_lift
    {
        v.push(Spot { thing: Thing::Harness, rect: tile_rect(b.x - 1, b.floor - 2, 3, 2) });
    }
    if let Some(c) = &w.challenge
        && !c.solved
    {
        use crate::challenge::Puzzle::*;
        let mut spot = |thing, x, y| v.push(Spot { thing, rect: tile_rect(x, y, 1, 1) });
        match &c.puzzle {
            Cardio { power: 0, .. } => spot(Thing::BeltRun, 20, 19),
            Web { burnt: 0, .. } => spot(Thing::WebKnot, 13, 12),
            Liars { heard, .. } => {
                for i in 0..3 {
                    if heard & (1 << i) == 0 {
                        spot(Thing::SnakeDoor, 9 + 9 * i, 15);
                    }
                }
            }
            Hydra { row, cut: 0, .. } => spot(Thing::HydraHead, 18 + 10 * (*row as i32), 18),
            Class { .. } => spot(Thing::Cowbell, 7, 19),
            Yoga { card: crate::challenge::Card::Pool } => spot(Thing::YogurtPool, 11, 16),
            Couch { remote: crate::challenge::Remote::Potato, .. } => spot(Thing::Potato, 15, 17),
            Dance { flames, .. } => {
                for (i, col) in [14, 22].into_iter().enumerate() {
                    if flames[i] {
                        spot(Thing::Elemental, col, 19);
                    }
                }
            }
            Kitchen { .. } => spot(Thing::KitchenPass, 23, 19),
            Keycard { .. } => spot(Thing::Camera, 13, 18),
            Quota { out: false, .. } => spot(Thing::Booth, 20, 18),
            Statues { dial, .. } if *dial != 1 => spot(Thing::Statue, 30, 19),
            Panic { .. } => spot(Thing::Alarm, 6, 19),
            Dod { stage: 1..=4, .. } => spot(Thing::Snoopy, 21, 18),
            Mil { stage: 1..=4, .. } => spot(Thing::Cake, 19, 18),
            _ => {}
        }
    }
    for (thing, rect) in crate::squeak::marks(w) {
        v.push(Spot { thing, rect });
    }
    v
}

/// How close a hero must be to notice something (gap between the rectangles).
pub const NOTICE_DX: i32 = px(32);
pub const NOTICE_DY: i32 = px(64);

fn gap(a: (i32, i32, i32, i32), b: (i32, i32, i32, i32)) -> (i32, i32) {
    let dx = (b.0 - a.2).max(a.0 - b.2).max(0);
    let dy = (b.1 - a.3).max(a.1 - b.3).max(0);
    (dx, dy)
}

fn near(hero: &Body, s: &Spot) -> bool {
    let (dx, dy) = gap(hero.rect(), s.rect);
    dx <= NOTICE_DX && dy <= NOTICE_DY
}

/// Line of sight from (x0, y0) to (x1, y1), ignoring the object's own tiles (a cat flap or a
/// cracked wall is opaque itself).
fn clear(g: &TileGrid, (x0, y0): (i32, i32), (x1, y1): (i32, i32), skip: (i32, i32, i32, i32)) -> bool {
    let (dx, dy) = ((x1 - x0) as i64, (y1 - y0) as i64);
    let steps = (crate::fixed::isqrt(dx * dx + dy * dy) / px(4) as i64).max(1);
    (1..steps).all(|s| {
        let x = x0 + (dx * s / steps) as i32;
        let y = y0 + (dy * s / steps) as i32;
        let (tx, ty) = (to_tile(x), to_tile(y));
        let own = tx >= skip.0 && tx < skip.2 && ty >= skip.1 && ty < skip.3;
        own || !g.get(tx, ty).opaque()
    })
}

/// In a dark room, how far a hero sees without Sweet Pete: the faint halo the view draws.
pub const HALO: i32 = px(14);

fn lit_for(w: &World, hero: &Body, (x, y): (i32, i32)) -> bool {
    w.lit(x, y) || crate::heroes::dist2(x, y, hero.cx(), hero.cy()) <= (HALO as i64).pow(2)
}

/// Whether the hero can see the object from where they stand: a clear line to it, and (in a
/// dark room) light on it.
pub fn sees(w: &World, hero: &Body, s: &Spot) -> bool {
    let (x0, y0, x1, y1) = s.rect;
    let skip = (to_tile(x0), to_tile(y0), to_tile(x1 - 1) + 1, to_tile(y1 - 1) + 1);
    let inset = px(2);
    let points = [
        ((x0 + x1) / 2, (y0 + y1) / 2),
        (x0 + inset, y0 + inset),
        (x1 - inset, y0 + inset),
        (x0 + inset, y1 - inset),
        (x1 - inset, y1 - inset),
    ];
    let eyes = [(hero.cx(), hero.y + px(4)), (hero.cx(), hero.cy())];
    eyes.iter().any(|&e| points.iter().any(|&p| lit_for(w, hero, p) && clear(&w.grid, e, p, skip)))
}

/// A bark being said.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bark {
    pub thing: Thing,
    pub text: String,
    pub ttl: i32,
    /// Ticks shown so far.
    pub up: i32,
}

/// A hero started a bark this tick: the hook for voices (grunts, babble) later on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BarkStart {
    pub hero: usize,
    pub thing: Thing,
}

/// Ticks a bark stays up: about 2.5 s for a typical line.
pub fn bark_ticks(text: &str) -> i32 {
    (90 + 2 * text.chars().count() as i32).clamp(110, 180)
}

/// Quiet ticks between one hero's barks.
pub const BARK_REST: i32 = 20;
/// Once a hero has walked on past what they're talking about, a bark this old gives way to
/// the next thing they've reached.
pub const BARK_MIN_UP: i32 = 30;
/// Another bubble this close (centre to centre) holds a bark back, so heroes standing together
/// take turns. Further apart, both talk and the view stacks the bubbles so they never overlap.
pub const CROWD_DX: i32 = px(48);
pub const CROWD_DY: i32 = px(48);

/// Who has said what in this room, who is waiting to speak and who is speaking.
#[derive(Clone, Debug, Default)]
pub struct Barker {
    said: [BTreeSet<Thing>; 4],
    queue: VecDeque<(usize, Thing)>,
    active: [Option<Bark>; 4],
    rest: [i32; 4],
    /// Power-ups each hero has picked up in this room: they only bark about these.
    had: [BTreeSet<Thing>; 4],
    /// How long bubbles stay up, as a percentage of normal (the text speed option).
    hold: Option<i32>,
}

fn can_bark(w: &World, i: usize) -> bool {
    w.bodies[i].alive && !w.heroes[i].benched && !w.heroes[i].downed
}

fn sim_speaking(w: &World, i: usize) -> bool {
    w.speech.iter().any(|s| s.body as usize == i)
}

impl Barker {
    pub fn new() -> Barker {
        Barker::default()
    }

    /// Bubbles stay up `percent` of their normal time (100 is normal).
    pub fn set_hold(&mut self, percent: i32) {
        self.hold = Some(percent.clamp(25, 400));
    }

    /// Room restart: stop talking, but remember what was said.
    pub fn hush(&mut self) {
        self.queue.clear();
        self.active = Default::default();
        self.rest = [0; 4];
    }

    /// New room: everything is new again.
    pub fn forget(&mut self) {
        self.hush();
        self.said = Default::default();
        self.had = Default::default();
    }

    pub fn said(&self, hero: usize, thing: Thing) -> bool {
        self.said.get(hero).is_some_and(|s| s.contains(&thing))
    }

    /// Barks on screen: (hero, text). A hero's sim speech (refill lines, SMASH!) takes priority
    /// and hides their bark until it's done.
    pub fn showing<'a>(&'a self, w: &World) -> Vec<(usize, &'a str)> {
        (0..4)
            .filter(|&i| !sim_speaking(w, i))
            .filter_map(|i| self.active[i].as_ref().map(|b| (i, b.text.as_str())))
            .collect()
    }

    /// Call once after every sim step. Returns the barks that started this tick.
    pub fn update(&mut self, w: &World, barks: &Barks) -> Vec<BarkStart> {
        for i in 0..4 {
            if !can_bark(w, i) {
                self.active[i] = None;
                self.queue.retain(|&(h, _)| h != i);
            }
            if let Some(b) = &mut self.active[i] {
                if !sim_speaking(w, i) {
                    b.ttl -= 1;
                    b.up += 1;
                }
                if b.ttl <= 0 {
                    self.active[i] = None;
                    self.rest[i] = BARK_REST;
                }
            } else if self.rest[i] > 0 {
                self.rest[i] -= 1;
            }
        }

        for (h, thing) in pickups(w) {
            self.had[h].insert(thing);
        }
        let spots = spots(w);
        // Forget waiting barks once the hero walks away; they'll come up again next visit.
        self.queue.retain(|&(h, t)| spots.iter().any(|s| s.thing == t && near(&w.bodies[h], s)));
        for i in (0..4).filter(|&i| can_bark(w, i)) {
            let hero = &w.bodies[i];
            for s in &spots {
                let fresh = !self.said[i].contains(&s.thing) && !self.queue.contains(&(i, s.thing));
                let known = !s.thing.power_up() || self.had[i].contains(&s.thing);
                if fresh && known && barks.line(i, s.thing).is_some() && near(hero, s) && sees(w, hero, s) {
                    self.queue.push_back((i, s.thing));
                }
            }
        }

        let mut started = Vec::new();
        let mut k = 0;
        while k < self.queue.len() {
            let (i, thing) = self.queue[k];
            let free = match &self.active[i] {
                None => self.rest[i] == 0,
                Some(b) => b.up >= BARK_MIN_UP && !spots.iter().any(|s| s.thing == b.thing && near(&w.bodies[i], s)),
            };
            if free && !sim_speaking(w, i) && !self.crowded(w, i) {
                self.queue.remove(k);
                let text = barks.line(i, thing).unwrap_or_default().to_string();
                self.active[i] =
                    Some(Bark { thing, ttl: bark_ticks(&text) * self.hold.unwrap_or(100) / 100, text, up: 0 });
                self.said[i].insert(thing);
                started.push(BarkStart { hero: i, thing });
            } else {
                k += 1;
            }
        }
        started
    }

    /// Another bubble (a bark or sim speech) is up close to this hero.
    fn crowded(&self, w: &World, i: usize) -> bool {
        let me = &w.bodies[i];
        let close = |b: &Body| (b.cx() - me.cx()).abs() < CROWD_DX && (b.cy() - me.cy()).abs() < CROWD_DY;
        let barking = (0..4).filter(|&j| j != i && self.active[j].is_some()).map(|j| &w.bodies[j]);
        let speaking = w.speech.iter().filter(|s| s.body as usize != i).map(|s| &w.bodies[s.body as usize]);
        barking.chain(speaking).any(close)
    }
}
