//! Room files (`assets/rooms/*.ron`): an ASCII tile layer, an optional background decor
//! layer and a list of entities placed at single-character anchors in the tile layer.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::tiles::{Tile, TileGrid};

#[derive(Debug, Clone)]
pub struct RoomError(pub String);

impl std::fmt::Display for RoomError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for RoomError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Facing {
    Left,
    #[default]
    Right,
}

impl Facing {
    pub fn dir(self) -> i32 {
        match self {
            Facing::Left => -1,
            Facing::Right => 1,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GateMode {
    /// Solid while closed, open when the condition holds.
    Door,
    /// A one-way bridge that appears when the condition holds.
    Bridge,
    /// A ladder (or rope ladder) that unrolls when the condition holds.
    Ladder,
    /// A gym mirror that rolls into place when the condition holds. Shattered, it rolls back
    /// in whole the next time the condition turns on.
    Mirror,
    /// Salt that lies there until the condition holds (the shower runs), then washes away.
    Salt,
}

/// What can press a target button.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Hit {
    /// A thrown body.
    Body,
    /// Otto's Apply Slicer darts (a blade: cuts ropes).
    Dart,
    /// Uruk's Chalk Bullet.
    Chalk,
    /// A globold arrow.
    Arrow,
    /// A belch: the gust spins revolving doors.
    Gust,
    /// Clippy's remote hand pressing it on purpose.
    Hand,
}

/// Mechanism condition. Weights are in pounds in files, tenths of a pound in the sim.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Cond {
    Lever(String),
    Button(String),
    ScaleExact(String, f32),
    All(Vec<Cond>),
    Any(Vec<Cond>),
    Not(Box<Cond>),
    /// The costumed exam dummy with this id has been flattened.
    Down(String),
    /// Salmonela and Leena have fused on the Hug Pad.
    Fused,
    /// Brody's waiver is signed (see [`crate::waiver`]).
    Signed,
}

fn default_one() -> f32 {
    1.0
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum EntityDef {
    Object {
        at: char,
        kind: crate::challenge::Object,
    },
    Lever {
        at: char,
        id: String,
        /// Only Andead's SMASH moves it.
        #[serde(default)]
        heavy: bool,
        /// Rusted stiff: only Uruk or Andead have the muscle to pull it.
        #[serde(default)]
        stiff: bool,
        /// Sprite override (view only), e.g. `"pin"`.
        #[serde(default)]
        look: Option<String>,
    },
    /// Floor pressure plate (pressed by at least `lb` of load) or, with `target: true`,
    /// a wall target pressed by thrown bodies and projectiles.
    Button {
        at: char,
        id: String,
        #[serde(default = "default_one")]
        lb: f32,
        #[serde(default)]
        latch: bool,
        #[serde(default)]
        target: bool,
        /// Target buttons: only this kind of hit presses it (default: anything).
        #[serde(default)]
        only: Option<Hit>,
        /// A latched button that resets when Andead climbs back out of a pit (the exam
        /// curtain falls back down).
        #[serde(default)]
        rehang: bool,
        /// Sprite override (view only), e.g. `"buzzer"`, `"bell"`, `"curtain_rope"`.
        #[serde(default)]
        look: Option<String>,
    },
    /// Weighing pan `width` tiles wide; its tiles become solid.
    Scale {
        at: char,
        id: String,
        width: i32,
    },
    Gate {
        at: char,
        id: String,
        size: (i32, i32),
        mode: GateMode,
        cond: Cond,
        #[serde(default)]
        latch: bool,
        /// Sprite override (view only): `"shutter"`, `"curtain"`, `"revdoor"` or `"pallet"`.
        #[serde(default)]
        look: Option<String>,
    },
    /// Set dressing (view only): `sprite`, or `alt` while `when` holds. Anchor is the tile the
    /// sprite stands on top of... i.e. its feet are at the bottom of `at`.
    Prop {
        at: char,
        sprite: String,
        #[serde(default)]
        alt: Option<String>,
        #[serde(default)]
        when: Option<Cond>,
    },
    /// Anchor is the bottom-left tile of the exit doorway.
    Exit {
        at: char,
        #[serde(default)]
        size: Option<(i32, i32)>,
    },
    Sign {
        at: char,
        text: String,
    },
    Plate {
        at: char,
        lb: f32,
    },
    Rat {
        at: char,
        #[serde(default)]
        name: Option<String>,
        #[serde(default)]
        asleep: bool,
        #[serde(default)]
        facing: Facing,
        /// A Bro Rat with a front plate: only Andead's charge or SMASH knocks it out.
        #[serde(default)]
        plated: bool,
        /// A skeleton rat: gas does nothing; knocked out it's a bone pile that noise reassembles.
        #[serde(default)]
        skeleton: bool,
        /// Chained to his bench: he never leaves his spot, and nobody can carry him off.
        #[serde(default)]
        chained: bool,
    },
    /// Something over 150 lb that only Andead's Meathooks move: dragged or pushed along the
    /// floor, never up a ladder. In a pit it's a bridge. `look` picks the sprite (`"crate"`).
    Crate {
        at: char,
        #[serde(default)]
        look: Option<String>,
    },
    Archer {
        at: char,
        #[serde(default)]
        facing: Facing,
        /// Watched area in tiles: (x, y, w, h).
        #[serde(default)]
        watch: Option<(i32, i32, i32, i32)>,
        #[serde(default)]
        armored: bool,
    },
    /// A training dummy. Exam dummies have an `id` (a number they wear), weigh `lb`, and can't be
    /// lifted; `hung` hangs one from the rope tile above it; `costume` puts it in a rat suit.
    Dummy {
        at: char,
        #[serde(default)]
        id: Option<String>,
        #[serde(default)]
        lb: f32,
        #[serde(default)]
        hung: bool,
        #[serde(default)]
        costume: bool,
    },
    /// DOD's spring-loaded sparring dummy: bonks (downs) whoever stands on `button` the moment
    /// that plate goes down.
    Bonker {
        at: char,
        button: String,
    },
    /// A friendly NPC.
    Npc {
        at: char,
        who: crate::body::Npc,
        #[serde(default)]
        facing: Facing,
    },
    /// Salmonela and Leena fuse when both stand here.
    HugPad {
        at: char,
    },
    /// A fixed refill: charges every hero it names who touches it, and never runs out.
    Refill {
        at: char,
        item: Refill,
    },
    /// Uplink pre-workout dispenser: Uruk can't resist it.
    Shake {
        at: char,
    },
    Fountain {
        at: char,
    },
    /// Logan the Broserker, chained here. He throws at heroes inside `zone` (tiles x, y, w, h),
    /// `lift` (a button id) springs his chain, and he keeps the heavy lever `lock` shut while
    /// he's awake.
    Logan {
        at: char,
        lift: String,
        lock: String,
        zone: (i32, i32, i32, i32),
    },
    /// The Swarm's drain: fifty rats pour out of it when a hero walks into `zone` (tiles x, y,
    /// w, h). See [`crate::swarm`].
    Swarm {
        at: char,
        zone: (i32, i32, i32, i32),
    },
    /// A heavy bag swinging slowly over a drop; `at` is the floor tile in the middle of the
    /// drop. See [`crate::bag`].
    Bag {
        at: char,
    },
    /// Brody the Necrotrainer, sitting at `at` behind his desk. See [`crate::brody`].
    Brody {
        at: char,
    },
    /// Signature plate `n` for Brody's waiver: a hero signs standing (or lying) in tile `at`.
    /// See [`crate::waiver`].
    SigPlate {
        at: char,
        n: u8,
        #[serde(default)]
        dark: bool,
    },
    /// A clause of the waiver's fine print, written at `at`: Show Formulas reads it, and an
    /// `ink` clause only once `ink` holds. It binds either way.
    Clause {
        at: char,
        n: u8,
        text: String,
        term: crate::waiver::Term,
        #[serde(default)]
        ink: Option<Cond>,
    },
    /// Ringmaster Squeak, floating over his gallery at `at`. Stepping into `red` swaps you with
    /// the heavyweight on `blue`; standing in `gallery` gets you sanded (tile rects x, y, w, h).
    /// See [`crate::squeak`].
    Squeak {
        at: char,
        red: (i32, i32, i32, i32),
        blue: (i32, i32, i32, i32),
        gallery: (i32, i32, i32, i32),
    },
    /// A mage fist resting with its top at `at`, over the corner it punches (tile rect).
    Fist {
        at: char,
        corner: (i32, i32, i32, i32),
    },
    /// Top of the falling rock, and the rows that trigger it and catch it.
    Boulder {
        at: char,
        trigger: i32,
        floor: i32,
    },
    /// The harness at the bottom, the winch tile on the deck and its pressure plate.
    Belay {
        at: char,
        winch: (i32, i32),
        anchor: String,
    },
    /// A globold spotter called `id`, keeping its beam on `spots`; `bench: true` is T-Bone,
    /// benching (he gets spotted). See [`crate::spotters`].
    Spotter {
        at: char,
        id: String,
        #[serde(default)]
        spots: Option<String>,
        #[serde(default)]
        bench: bool,
        #[serde(default)]
        facing: Facing,
        /// Hits short of Andead's tink off his plate carrier; the MLM Pitch still gets through.
        #[serde(default)]
        plated: bool,
    },
    /// A seesaw whose left end (down at rest) stands on the floor at `at`; the right end is
    /// three tiles over. See [`crate::seesaw`].
    Seesaw {
        at: char,
    },
}

/// Refills are fixed in place and never used up. Each one charges exactly the heroes it names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Refill {
    /// Uplink protein station: Uruk.
    Station,
    /// A turkey leg: Andead.
    Drumstick,
    /// A bowl of beans: Felyna.
    Beans,
    /// A wall outlet: Otto.
    Outlet,
    /// A bean burrito: Felyna and Andead.
    Burrito,
    /// Proffee, protein coffee: Uruk and Otto.
    Proffee,
    /// A can of Gassy Cola: bubbles for Felyna, caffeine for Otto.
    Cola,
    /// An Uplink Gainz Bar: Uruk and Andead.
    GainzBar,
    /// The cheat day platter: everyone.
    Platter,
}

impl Refill {
    pub const ALL: [Refill; 9] = [
        Refill::Station,
        Refill::Drumstick,
        Refill::Beans,
        Refill::Outlet,
        Refill::Burrito,
        Refill::Proffee,
        Refill::Cola,
        Refill::GainzBar,
        Refill::Platter,
    ];

    /// The heroes (by index) this refill charges.
    pub fn heroes(self) -> &'static [usize] {
        use crate::heroes::{ANDEAD, FELYNA, OTTO, URUK};
        match self {
            Refill::Station => &[URUK],
            Refill::Drumstick => &[ANDEAD],
            Refill::Beans => &[FELYNA],
            Refill::Outlet => &[OTTO],
            Refill::Burrito => &[ANDEAD, FELYNA],
            Refill::Proffee => &[URUK, OTTO],
            Refill::Cola => &[FELYNA, OTTO],
            Refill::GainzBar => &[URUK, ANDEAD],
            Refill::Platter => &[URUK, ANDEAD, FELYNA, OTTO],
        }
    }

    pub fn charges(self, hero: usize) -> bool {
        self.heroes().contains(&hero)
    }

    pub fn name(self) -> &'static str {
        match self {
            Refill::Station => "PROTEIN STATION",
            Refill::Drumstick => "TURKEY LEG",
            Refill::Beans => "BOWL OF BEANS",
            Refill::Outlet => "WALL OUTLET",
            Refill::Burrito => "BEAN BURRITO",
            Refill::Proffee => "PROFFEE",
            Refill::Cola => "GASSY COLA",
            Refill::GainzBar => "UPLINK GAINZ BAR",
            Refill::Platter => "CHEAT DAY PLATTER",
        }
    }

    /// Sprite name in the art atlas.
    pub fn sprite(self) -> &'static str {
        match self {
            Refill::Station => "protein_station",
            Refill::Drumstick => "drumstick",
            Refill::Beans => "beans",
            Refill::Outlet => "outlet",
            Refill::Burrito => "burrito",
            Refill::Proffee => "proffee",
            Refill::Cola => "cola",
            Refill::GainzBar => "gainz_bar",
            Refill::Platter => "platter",
        }
    }
}

impl EntityDef {
    pub fn at(&self) -> char {
        match self {
            EntityDef::Object { at, .. }
            | EntityDef::Lever { at, .. }
            | EntityDef::Button { at, .. }
            | EntityDef::Scale { at, .. }
            | EntityDef::Gate { at, .. }
            | EntityDef::Exit { at, .. }
            | EntityDef::Sign { at, .. }
            | EntityDef::Plate { at, .. }
            | EntityDef::Rat { at, .. }
            | EntityDef::Archer { at, .. }
            | EntityDef::Dummy { at, .. }
            | EntityDef::Bonker { at, .. }
            | EntityDef::Npc { at, .. }
            | EntityDef::HugPad { at }
            | EntityDef::Prop { at, .. }
            | EntityDef::Refill { at, .. }
            | EntityDef::Shake { at }
            | EntityDef::Fountain { at }
            | EntityDef::Crate { at, .. }
            | EntityDef::Logan { at, .. }
            | EntityDef::Swarm { at, .. }
            | EntityDef::Bag { at }
            | EntityDef::Brody { at }
            | EntityDef::SigPlate { at, .. }
            | EntityDef::Clause { at, .. }
            | EntityDef::Squeak { at, .. }
            | EntityDef::Fist { at, .. }
            | EntityDef::Boulder { at, .. }
            | EntityDef::Belay { at, .. }
            | EntityDef::Spotter { at, .. }
            | EntityDef::Seesaw { at } => *at,
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename = "Room")]
struct RoomFile {
    name: String,
    #[serde(default)]
    subtitle: String,
    #[serde(default)]
    hints: Vec<String>,
    tiles: String,
    #[serde(default)]
    bg: String,
    #[serde(default)]
    entities: Vec<EntityDef>,
    /// Music track id (`assets/music/<id>.trk`); by default the room's zone picks it.
    #[serde(default)]
    music: Option<String>,
    /// Pitch dark until `lights` holds (if ever): only Sweet Pete's glow shows anything.
    #[serde(default)]
    dark: bool,
    /// Limit the darkness to this many columns from the left wall.
    #[serde(default)]
    dark_width: Option<i32>,
    #[serde(default)]
    lights: Option<Cond>,
}

/// A parsed room, ready to build a `World` from.
#[derive(Clone, Debug)]
pub struct RoomDef {
    /// File stem, e.g. `05_rerack`.
    pub key: String,
    pub name: String,
    pub subtitle: String,
    pub hints: Vec<String>,
    pub grid: TileGrid,
    /// Decor characters (same size as the grid), `' '` for none.
    pub bg: Vec<Vec<char>>,
    /// Hero spawn tiles (Uruk, Andead, Felyna, Otto).
    pub heroes: [(i32, i32); 4],
    pub anchors: Vec<(char, i32, i32)>,
    pub entities: Vec<EntityDef>,
    /// Music track override (cosmetic: the sim never reads it).
    pub music: Option<String>,
    /// Dark until `lights` holds (see [`crate::world::World::lit`]).
    pub dark: bool,
    pub dark_width: Option<i32>,
    pub lights: Option<Cond>,
}

impl RoomDef {
    pub fn anchor(&self, c: char) -> Option<(i32, i32)> {
        self.anchors.iter().find(|(k, _, _)| *k == c).map(|(_, x, y)| (*x, *y))
    }

    pub fn parse(text: &str, key: &str) -> Result<RoomDef, RoomError> {
        let file: RoomFile = ron::from_str(text).map_err(|e| RoomError(format!("{key}: RON error: {e}")))?;
        let rows = layer_rows(&file.tiles);
        if rows.is_empty() {
            return Err(RoomError(format!("{key}: empty tile layer")));
        }
        let h = rows.len() as i32;
        let w = rows.iter().map(|r| r.len()).max().unwrap_or(0) as i32;
        if let Some((y, r)) = rows.iter().enumerate().find(|(_, r)| r.len() as i32 != w) {
            return Err(RoomError(format!("{key}: tile row {y} is {} wide, the room is {w}", r.len())));
        }
        let mut grid = TileGrid::new(w, h);
        let mut heroes = [None; 4];
        let mut anchors = Vec::new();
        for (y, row) in rows.iter().enumerate() {
            for (x, &c) in row.iter().enumerate() {
                let (x, y) = (x as i32, y as i32);
                if let Some(t) = Tile::from_char(c) {
                    grid.set(x, y, t);
                    continue;
                }
                let hero = match c {
                    'U' => Some(0),
                    'A' => Some(1),
                    'F' => Some(2),
                    'O' => Some(3),
                    _ => None,
                };
                if let Some(i) = hero {
                    if heroes[i].is_some() {
                        return Err(RoomError(format!("{key}: hero {c} placed twice")));
                    }
                    heroes[i] = Some((x, y));
                } else if c.is_ascii_lowercase() || c.is_ascii_digit() {
                    if anchors.iter().any(|(k, _, _)| *k == c) {
                        return Err(RoomError(format!("{key}: anchor {c:?} used twice")));
                    }
                    anchors.push((c, x, y));
                } else {
                    return Err(RoomError(format!("{key}: unknown tile {c:?} at row {}, column {}", y + 1, x + 1)));
                }
            }
        }
        let mut hero_tiles = [(0, 0); 4];
        for (i, h) in heroes.iter().enumerate() {
            hero_tiles[i] =
                h.ok_or_else(|| RoomError(format!("{key}: missing hero marker {}", ['U', 'A', 'F', 'O'][i])))?;
        }
        let mut bg = vec![vec![' '; w as usize]; h as usize];
        for (y, row) in layer_rows(&file.bg).iter().enumerate().take(h as usize) {
            for (x, &c) in row.iter().enumerate().take(w as usize) {
                bg[y][x] = if c == '.' { ' ' } else { c };
            }
        }
        for e in &file.entities {
            if !anchors.iter().any(|(k, _, _)| *k == e.at()) {
                return Err(RoomError(format!("{key}: entity anchor {:?} not in tile layer", e.at())));
            }
        }
        let mut exits = 0;
        for (si, e) in file.entities.iter().enumerate() {
            match e {
                EntityDef::Exit { .. } => exits += 1,
                EntityDef::Scale { at, width, .. } => {
                    let (x, y) = anchors.iter().find(|(k, _, _)| k == at).map(|a| (a.1, a.2)).unwrap();
                    let idx = file.entities.iter().take(si).filter(|e| matches!(e, EntityDef::Scale { .. })).count();
                    for dx in 0..*width {
                        grid.set(x + dx, y, Tile::Scale(idx as u8));
                    }
                }
                _ => {}
            }
        }
        if exits != 1 {
            return Err(RoomError(format!("{key}: needs exactly one Exit, found {exits}")));
        }
        if let Some(challenge) = crate::challenge::Challenge::new(key) {
            challenge.validate(&file.entities).map_err(|reason| RoomError(format!("{key}: {reason}")))?;
        }
        Ok(RoomDef {
            key: key.to_string(),
            name: file.name,
            subtitle: file.subtitle,
            hints: file.hints,
            grid,
            bg,
            heroes: hero_tiles,
            anchors,
            entities: file.entities,
            music: file.music,
            dark: file.dark,
            dark_width: file.dark_width.map(|n| n.clamp(0, w)),
            lights: file.lights,
        })
    }

    pub fn load(path: &Path) -> Result<RoomDef, RoomError> {
        let text = std::fs::read_to_string(path).map_err(|e| RoomError(format!("{}: {e}", path.display())))?;
        let key = path.file_stem().and_then(|s| s.to_str()).unwrap_or("room");
        RoomDef::parse(&text, key)
    }
}

fn layer_rows(s: &str) -> Vec<Vec<char>> {
    let mut lines: Vec<&str> = s.lines().collect();
    while lines.first().is_some_and(|l| l.trim().is_empty()) {
        lines.remove(0);
    }
    while lines.last().is_some_and(|l| l.trim().is_empty()) {
        lines.pop();
    }
    lines.iter().map(|l| l.trim_end().chars().collect()).collect()
}

/// Asset root: `$GOLDS_GAINS_ASSETS`, else `assets/` next to the executable (a packaged
/// build), else the repo's `assets/` (dev builds), else `./assets`.
pub fn assets_dir() -> PathBuf {
    if let Ok(p) = std::env::var("GOLDS_GAINS_ASSETS") {
        return PathBuf::from(p);
    }
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
        && dir.join("assets/rooms").is_dir()
    {
        return dir.join("assets");
    }
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    if repo.join("rooms").is_dir() {
        return repo;
    }
    PathBuf::from("assets")
}

/// Room files in play order (sorted by file name).
pub fn room_files(assets: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(assets.join("rooms"))
        .map(|rd| rd.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "ron")).collect())
        .unwrap_or_default();
    v.sort();
    v
}

pub fn load_room(assets: &Path, key: &str) -> Result<RoomDef, RoomError> {
    RoomDef::load(&assets.join("rooms").join(format!("{key}.ron")))
}

/// Pounds (as authored) to the sim's tenths of a pound.
pub fn lb10(lb: f32) -> i32 {
    (lb * 10.0).round() as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROOM: &str = r##"Room(
        name: "Test",
        tiles: r#"
#########
#U A F O#
#  a  e #
#########
"#,
        entities: [
            Plate(at: 'a', lb: 2.5),
            Exit(at: 'e'),
            Gate(at: 'a', id: "g", size: (1, 2), mode: Door, cond: All([Lever("l"), ScaleExact("s", 135.0)]), latch: true),
        ],
    )"##;

    #[test]
    fn parses_tiles_heroes_and_entities() {
        let r = RoomDef::parse(ROOM, "t").unwrap();
        assert_eq!((r.grid.w, r.grid.h), (9, 4));
        assert_eq!(r.heroes[3], (7, 1));
        assert_eq!(r.anchor('e'), Some((6, 2)));
        assert_eq!(r.grid.get(3, 2), Tile::Empty);
        assert_eq!(r.entities.len(), 3);
        assert_eq!(lb10(2.5), 25);
    }

    #[test]
    fn missing_anchor_is_an_error() {
        let bad = ROOM.replace("Exit(at: 'e')", "Exit(at: 'q')");
        assert!(RoomDef::parse(&bad, "t").unwrap_err().0.contains("'q'"));
    }
}
