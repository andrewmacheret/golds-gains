//! No one-way traps: wherever a hero ends up, they can get back on their own.
//!
//! A throw, a super-jump or a carry can put a hero almost anywhere open to the air. From every
//! such spot, each hero must be able to walk, jump, drop and climb back to where they started,
//! or fall into a pit (which also puts them back at the start). This is checked on a tile graph
//! with each hero's real jump height, at every stage of solving the room's puzzle.
//!
//! The model is deliberately cautious: straight-down falls only, short jumps, no standing on
//! other bodies. So a pass here is a real way home, and any trap it reports is worth a look.

use std::collections::VecDeque;

use whey_sim::Buttons;
use whey_sim::fixed::{px, tiles};
use whey_sim::heroes::{self, ANDEAD, URUK, jump_velocity};
use whey_sim::physics::GRAVITY;
use whey_sim::room::{EntityDef, GateMode, RoomDef, assets_dir, load_room, room_files};
use whey_sim::tiles::{Pass, Tile, TileGrid};
use whey_sim::world::World;

/// How far sideways a jump may carry a hero, in tiles.
const JUMP_REACH: i32 = 2;

struct Hero {
    name: &'static str,
    /// Rows a standing jump clears.
    rise: i32,
    holds: bool,
    /// Fits cat flaps (Felyna, as the panther).
    flap: bool,
}

fn heroes() -> [Hero; 4] {
    let rise = |i| {
        let v = jump_velocity(i) as i64;
        let px = v * v / (2 * GRAVITY as i64) / 256;
        (px / 16) as i32
    };
    [
        Hero { name: "uruk", rise: rise(heroes::URUK), holds: true, flap: false },
        Hero { name: "andead", rise: rise(heroes::ANDEAD), holds: false, flap: false },
        Hero { name: "felyna", rise: rise(heroes::FELYNA), holds: false, flap: true },
        Hero { name: "otto", rise: rise(heroes::OTTO), holds: false, flap: false },
    ]
}

struct Map<'a> {
    g: &'a TileGrid,
    hero: &'a Hero,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Land {
    At(i32, i32),
    Pit,
}

impl Map<'_> {
    fn pass(&self, x: i32, y: i32) -> bool {
        !self.g.get(x, y).blocks_for(Pass { grate: false, flap: self.hero.flap })
    }

    /// A two-tile hero fits with feet in (x, y).
    fn body(&self, x: i32, y: i32) -> bool {
        self.pass(x, y) && self.pass(x, y - 1)
    }

    fn floor(&self, x: i32, y: i32) -> bool {
        let t = self.g.get(x, y + 1);
        y + 1 < self.g.h && (t.blocks(false) || t.is_platform_top())
    }

    fn climbable(&self, t: Tile) -> bool {
        t == Tile::Ladder || (self.hero.holds && t == Tile::Holds)
    }

    fn holdable(&self, x: i32, y: i32) -> bool {
        self.climbable(self.g.get(x, y)) || self.climbable(self.g.get(x, y - 1))
    }

    fn stands(&self, x: i32, y: i32) -> bool {
        self.body(x, y) && self.floor(x, y)
    }

    fn node(&self, x: i32, y: i32) -> bool {
        self.body(x, y) && (self.floor(x, y) || self.holdable(x, y))
    }

    /// Fall straight down from (x, y), grabbing the first ladder on the way.
    fn fall(&self, x: i32, mut y: i32) -> Land {
        loop {
            if y >= self.g.h + 2 {
                return Land::Pit;
            }
            if self.node(x, y) {
                return Land::At(x, y);
            }
            y += 1;
        }
    }

    /// Step sideways into (x, y): stand, hold on, or fall.
    fn step(&self, x: i32, y: i32) -> Option<Land> {
        self.body(x, y).then(|| self.fall(x, y))
    }

    fn moves(&self, x: i32, y: i32) -> Vec<Land> {
        let mut out = Vec::new();
        for d in [-1, 1] {
            out.extend(self.step(x + d, y));
        }
        if self.holdable(x, y) {
            if self.node(x, y - 1) && self.holdable(x, y - 1) {
                out.push(Land::At(x, y - 1));
            }
            if self.body(x, y + 1) {
                out.push(self.fall(x, y + 1));
            }
            // Up + a direction at the top of a ladder steps onto the ledge beside it.
            if !self.climbable(self.g.get(x, y - 1)) {
                for d in [-1, 1] {
                    if self.stands(x + d, y - 1) {
                        out.push(Land::At(x + d, y - 1));
                    }
                }
            }
        }
        if self.floor(x, y) {
            // Drop through a one-way platform.
            if self.g.get(x, y + 1).is_platform_top() && self.body(x, y + 1) {
                out.push(self.fall(x, y + 2));
            }
            // Jump: rise straight up, drift sideways at the top, come down.
            for r in 1..=self.hero.rise {
                if !self.body(x, y - r) {
                    break;
                }
                for d in [-1, 1] {
                    for k in 1..=JUMP_REACH {
                        if !self.body(x + d * k, y - r) {
                            break;
                        }
                        out.push(self.fall(x + d * k, y - r));
                    }
                }
            }
        }
        out
    }
}

/// Every cell connected to `from` through open air.
fn air(g: &TileGrid, from: (i32, i32)) -> Vec<bool> {
    let mut seen = vec![false; (g.w * g.h) as usize];
    let mut q = VecDeque::from([from]);
    while let Some((x, y)) = q.pop_front() {
        if x < 0 || y < 0 || x >= g.w || y >= g.h || g.get(x, y).blocks_for(Pass { grate: false, flap: true }) {
            continue;
        }
        let k = (y * g.w + x) as usize;
        if seen[k] {
            continue;
        }
        seen[k] = true;
        q.extend([(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]);
    }
    seen
}

/// Spots open to the air from which `hero` can't get back to `home` on their own.
fn stranded(g: &TileGrid, hero: &Hero, home: (i32, i32)) -> Vec<(i32, i32)> {
    let m = Map { g, hero };
    let idx = |x: i32, y: i32| (y * g.w + x) as usize;
    let pit = (g.w * g.h) as usize;
    let mut back: Vec<Vec<usize>> = vec![Vec::new(); pit + 1];
    for y in 0..g.h {
        for x in 0..g.w {
            if !m.node(x, y) {
                continue;
            }
            for to in m.moves(x, y) {
                let t = match to {
                    Land::At(tx, ty) => idx(tx, ty),
                    Land::Pit => pit,
                };
                back[t].push(idx(x, y));
            }
        }
    }
    // A pit puts the hero back at the start.
    let mut ok = vec![false; pit + 1];
    let mut q = VecDeque::from([idx(home.0, home.1), pit]);
    while let Some(k) = q.pop_front() {
        if std::mem::replace(&mut ok[k], true) {
            continue;
        }
        q.extend(back[k].iter().copied().filter(|&j| !ok[j]));
    }
    let open = air(g, home);
    let mut out = Vec::new();
    for y in 0..g.h {
        for x in 0..g.w {
            if m.stands(x, y) && open[idx(x, y)] && !ok[idx(x, y)] {
                out.push((x, y));
            }
        }
    }
    out
}

/// What can change in a room as it's played: each run of breakable tiles (a whole mirror, a
/// cracked wall, a cobweb) breaks as one, and each gate opens as one. A rope ladder that drops
/// from a gate is a part too, though its tiles start out as plain air.
fn parts(g: &TileGrid, def: &RoomDef) -> Vec<(Vec<usize>, Option<Tile>)> {
    let key = |t: Tile| match t {
        Tile::Cracked => Some(0),
        Tile::Web => Some(1),
        Tile::Mirror => Some(2),
        Tile::DoorClosed(i) => Some(100 + i as i32),
        Tile::BridgeOff(i) => Some(1000 + i as i32),
        _ => None,
    };
    let mut seen = vec![false; g.cells.len()];
    let mut out = Vec::new();
    for start in 0..g.cells.len() {
        let Some(k) = key(g.cells[start]) else { continue };
        if seen[start] {
            continue;
        }
        let mut part = Vec::new();
        let mut q = VecDeque::from([start]);
        while let Some(c) = q.pop_front() {
            if seen[c] || key(g.cells[c]) != Some(k) {
                continue;
            }
            seen[c] = true;
            part.push(c);
            let (x, y) = ((c as i32) % g.w, (c as i32) / g.w);
            for (nx, ny) in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                // Gates open as a whole, wherever their cells are.
                if nx >= 0 && ny >= 0 && nx < g.w && ny < g.h {
                    q.push_back((ny * g.w + nx) as usize);
                }
            }
            if k >= 100 {
                q.extend((0..g.cells.len()).filter(|&j| key(g.cells[j]) == Some(k)));
            }
        }
        out.push((part, None));
    }
    for e in &def.entities {
        if let EntityDef::Gate { at, size, mode: GateMode::Ladder, .. } = e {
            let (tx, ty) = def.anchor(*at).unwrap();
            let cells = (0..size.1).flat_map(|dy| (0..size.0).map(move |dx| ((ty + dy) * g.w + tx + dx) as usize));
            out.push((cells.collect(), Some(Tile::Ladder)));
        }
    }
    out
}

fn opened(t: Tile) -> Tile {
    match t {
        Tile::Cracked | Tile::Web | Tile::Mirror => Tile::Empty,
        Tile::DoorClosed(i) => Tile::DoorOpen(i),
        Tile::BridgeOff(i) => Tile::BridgeOn(i),
        t => t,
    }
}

/// The room at every stage of being solved: each combination of broken walls and open gates
/// (or, in a room with many parts, each part on its own), from untouched to fully solved.
fn stages(g: &TileGrid, def: &RoomDef) -> Vec<(String, TileGrid)> {
    let parts = parts(g, def);
    let n = parts.len();
    let masks: Vec<u32> = if n <= 8 {
        (0..1u32 << n).collect()
    } else {
        std::iter::once(0).chain((0..n).map(|i| 1 << i)).chain(std::iter::once((1u32 << n) - 1)).collect()
    };
    masks
        .into_iter()
        .map(|m| {
            let mut g = g.clone();
            for (i, (part, to)) in parts.iter().enumerate() {
                if m & (1 << i) != 0 {
                    for &c in part {
                        g.cells[c] = to.unwrap_or_else(|| opened(g.cells[c]));
                    }
                }
            }
            (format!("stage {m:#b}"), g)
        })
        .collect()
}

fn check(def: &RoomDef) -> Vec<String> {
    let w = World::new(def);
    let mut out = Vec::new();
    for (state, g) in stages(&w.grid, def) {
        for (i, hero) in heroes().iter().enumerate() {
            let s = stranded(&g, hero, def.heroes[i]);
            if !s.is_empty() {
                out.push(format!("{} ({state}): {} stuck at {s:?}", def.key, hero.name));
            }
        }
    }
    out
}

/// Every room key, or just the ones in `GG_ROOMS` (comma-separated) while building a room.
fn keys() -> Vec<String> {
    let keys: Vec<String> =
        room_files(&assets_dir()).iter().map(|p| p.file_stem().unwrap().to_string_lossy().into_owned()).collect();
    assert!(keys.len() >= 4);
    match std::env::var("GG_ROOMS") {
        Ok(only) => keys.into_iter().filter(|k| only.split(',').any(|o| o.trim() == k)).collect(),
        Err(_) => keys,
    }
}

#[test]
fn every_spot_has_a_way_home() {
    let keys = keys();
    let traps: Vec<String> = keys.iter().flat_map(|k| check(&load_room(&assets_dir(), k).unwrap())).collect();
    assert!(traps.is_empty(), "one-way traps:\n{}", traps.join("\n"));
}

#[test]
fn a_room_that_can_down_a_hero_can_revive_them() {
    // Only a rat's bite, a sparring dummy's bonk or Logan (a plate or a charge) downs a hero
    // (arrows and blasts knock them off ledges instead). Uruk's
    // Swoll Aura gets the others up; Uruk can't spot himself, so Andead hauls him along the
    // floor (no jumps, no ladders) onto one of his refills. Check that drag from Uruk's start.
    let mut checked = 0;
    for key in keys() {
        let def = load_room(&assets_dir(), &key).unwrap();
        if !def.entities.iter().any(|e| {
            matches!(
                e,
                EntityDef::Rat { .. } | EntityDef::Bonker { .. } | EntityDef::Logan { .. } | EntityDef::Swarm { .. }
            )
        }) {
            continue;
        }
        let refills: Vec<i32> = def
            .entities
            .iter()
            .filter_map(|e| match e {
                EntityDef::Refill { at, item } if item.charges(URUK) => def.anchor(*at),
                _ => None,
            })
            .map(|(x, _)| tiles(x) + tiles(1) / 2)
            .collect();
        assert!(!refills.is_empty(), "{key}: a hero can be downed, but nothing refills Uruk's Swoll");
        // A quiet room: nobody awake for Andead to charge at.
        let mut quiet = def.clone();
        quiet.entities.retain(|e| {
            !matches!(
                e,
                EntityDef::Rat { .. } | EntityDef::Archer { .. } | EntityDef::Logan { .. } | EntityDef::Swarm { .. }
            )
        });
        let mut w = World::new(&quiet);
        let idle = [Some(Buttons::NONE); 4];
        for _ in 0..10 {
            w.step(&idle);
        }
        heroes::down(&mut w, URUK);
        for _ in 0..5 {
            w.step(&idle);
        }
        assert!(w.heroes[URUK].downed, "{key}: Uruk mustn't start on his own refill");
        let ux = w.bodies[URUK].cx();
        let goal = *refills.iter().min_by_key(|&&x| (x - ux).abs()).unwrap();
        let (dir, b) = if goal > ux { (1, Buttons::RIGHT) } else { (-1, Buttons::LEFT) };
        let bottom = w.bodies[URUK].bottom();
        let a = &mut w.bodies[ANDEAD];
        a.x = ux - px(a.w) / 2 + dir * px(8);
        a.y = bottom - px(a.h);
        a.vx = 0;
        for _ in 0..5 {
            w.step(&idle);
        }
        let mut t = idle;
        t[ANDEAD] = Some(Buttons::INTERACT);
        w.step(&t);
        assert!(w.heroes[ANDEAD].hauling, "{key}: Andead grabs Uruk at his start");
        t[ANDEAD] = Some(b);
        let mut up = false;
        for _ in 0..1800 {
            w.step(&t);
            if !w.heroes[URUK].downed {
                up = true;
                break;
            }
        }
        assert!(up, "{key}: Andead can't haul Uruk along the floor from his start to a refill");
        checked += 1;
    }
    assert!(
        checked > 0 || std::env::var_os("GG_ROOMS").is_some(),
        "no room downs a hero? then this test is checking nothing"
    );
}

#[test]
fn the_check_finds_the_old_mirror_trap() {
    // Without the locker-room ladder, anyone who got over the second mirror (a throw, a
    // super-jump) was stuck behind it until it broke.
    let p = assets_dir().join("rooms").join("06_mirror.ron");
    let src = std::fs::read_to_string(&p).unwrap();
    assert_eq!(src.matches("ML").count(), 6);
    let def = RoomDef::parse(&src.replace("ML", "M."), "06_mirror").unwrap();
    let traps = check(&def);
    assert!(traps.iter().any(|t| t.contains("uruk stuck")), "{traps:?}");
}
