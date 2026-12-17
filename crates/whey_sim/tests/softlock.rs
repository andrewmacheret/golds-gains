//! No one-way traps: wherever a hero ends up, they can get back on their own.
//!
//! A throw, a super-jump or a carry can put a hero almost anywhere open to the air. From every
//! such spot, each hero must be able to walk, jump, drop and climb back to where they started,
//! or fall into a pit (which also puts them back at the start). This is checked on a tile graph
//! with each hero's real jump height, before the room's puzzle is solved and after it.
//!
//! The model is deliberately cautious: straight-down falls only, short jumps, no standing on
//! other bodies. So a pass here is a real way home, and any trap it reports is worth a look.

use std::collections::VecDeque;

use whey_sim::heroes::{self, jump_velocity};
use whey_sim::physics::GRAVITY;
use whey_sim::room::{RoomDef, assets_dir, load_room, room_files};
use whey_sim::tiles::{Tile, TileGrid};
use whey_sim::world::World;

/// How far sideways a jump may carry a hero, in tiles.
const JUMP_REACH: i32 = 2;

struct Hero {
    name: &'static str,
    /// Rows a standing jump clears.
    rise: i32,
    holds: bool,
}

fn heroes(w: &World) -> [Hero; 4] {
    let rise = |i| {
        let v = jump_velocity(w, i) as i64;
        let px = v * v / (2 * GRAVITY as i64) / 256;
        (px / 16) as i32
    };
    [
        Hero { name: "uruk", rise: rise(heroes::URUK), holds: true },
        Hero { name: "andead", rise: rise(heroes::ANDEAD), holds: false },
        Hero { name: "felyna", rise: rise(heroes::FELYNA), holds: false },
        Hero { name: "otto", rise: rise(heroes::OTTO), holds: false },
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
        !self.g.get(x, y).blocks(false)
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
        if x < 0 || y < 0 || x >= g.w || y >= g.h || g.get(x, y).blocks(false) {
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

/// The room once everything breakable is broken and every gate is open.
fn solved(g: &TileGrid) -> TileGrid {
    let mut g = g.clone();
    for t in &mut g.cells {
        *t = match *t {
            Tile::Cracked | Tile::Web | Tile::Mirror => Tile::Empty,
            Tile::DoorClosed(i) => Tile::DoorOpen(i),
            Tile::BridgeOff(i) => Tile::BridgeOn(i),
            t => t,
        };
    }
    g
}

fn check(def: &RoomDef) -> Vec<String> {
    let w = World::new(def);
    let mut out = Vec::new();
    for (state, g) in [("unsolved", w.grid.clone()), ("solved", solved(&w.grid))] {
        for (i, hero) in heroes(&w).iter().enumerate() {
            let s = stranded(&g, hero, def.heroes[i]);
            if !s.is_empty() {
                out.push(format!("{} ({state}): {} stuck at {s:?}", def.key, hero.name));
            }
        }
    }
    out
}

#[test]
fn every_spot_has_a_way_home() {
    let keys: Vec<String> =
        room_files(&assets_dir()).iter().map(|p| p.file_stem().unwrap().to_string_lossy().into_owned()).collect();
    assert!(keys.len() >= 4);
    let traps: Vec<String> = keys.iter().flat_map(|k| check(&load_room(&assets_dir(), k).unwrap())).collect();
    assert!(traps.is_empty(), "one-way traps:\n{}", traps.join("\n"));
}

#[test]
fn the_check_finds_the_old_mirror_trap() {
    // Without the far-side ladder, anyone who got over the glass was stuck there.
    let p = assets_dir().join("rooms").join("04_mirror.ron");
    let src = std::fs::read_to_string(&p).unwrap().replace("ML", "M.");
    let def = RoomDef::parse(&src, "04_mirror").unwrap();
    let traps = check(&def);
    assert!(traps.iter().any(|t| t.contains("(unsolved): uruk stuck")), "{traps:?}");
}
