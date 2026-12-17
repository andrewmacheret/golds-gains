//! Tile grid. Out of bounds is solid on the left, right and top, open (a pit) below.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tile {
    Empty,
    Solid,
    /// One-way platform: solid only from above.
    OneWay,
    /// Breakable by SMASH, Andead's charge and explosions.
    Cracked,
    /// Gym mirror: see-through for line of sight, solid, only a charge breaks it.
    Mirror,
    /// Cobweb: blocks bodies until burned by Fartflame.
    Web,
    /// Bars: block bodies, but Clippy, arrows, darts and line of sight pass.
    Grate,
    /// Climbing holds (Uruk only). Not solid.
    Holds,
    /// Ladder or climbable chain: anyone with hands climbs it (Up). Not solid.
    Ladder,
    /// Scale pan (solid) belonging to scale index.
    Scale(u8),
    /// Gate cells, by gate index.
    DoorClosed(u8),
    DoorOpen(u8),
    BridgeOn(u8),
    BridgeOff(u8),
}

impl Tile {
    pub fn from_char(c: char) -> Option<Tile> {
        Some(match c {
            '.' | ' ' => Tile::Empty,
            '#' => Tile::Solid,
            '=' => Tile::OneWay,
            '%' => Tile::Cracked,
            'M' => Tile::Mirror,
            'w' => Tile::Web,
            '|' => Tile::Grate,
            'H' => Tile::Holds,
            'L' => Tile::Ladder,
            _ => return None,
        })
    }

    /// Blocks bodies moving sideways or upwards.
    pub fn blocks(self, passes_grate: bool) -> bool {
        match self {
            Tile::Solid | Tile::Cracked | Tile::Mirror | Tile::Web | Tile::Scale(_) => true,
            Tile::DoorClosed(_) => true,
            Tile::Grate => !passes_grate,
            _ => false,
        }
    }

    /// Solid only when landing from above.
    pub fn is_platform_top(self) -> bool {
        matches!(self, Tile::OneWay | Tile::BridgeOn(_))
    }

    /// Blocks line of sight (Andead's charge trigger, archer sightlines, dart targeting).
    pub fn opaque(self) -> bool {
        matches!(self, Tile::Solid | Tile::Cracked | Tile::Web | Tile::Scale(_) | Tile::DoorClosed(_))
    }

    pub fn blocks_projectile(self) -> bool {
        matches!(self, Tile::Solid | Tile::Cracked | Tile::Mirror | Tile::Web | Tile::Scale(_) | Tile::DoorClosed(_))
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TileGrid {
    pub w: i32,
    pub h: i32,
    pub cells: Vec<Tile>,
}

impl TileGrid {
    pub fn new(w: i32, h: i32) -> Self {
        TileGrid { w, h, cells: vec![Tile::Empty; (w * h) as usize] }
    }

    pub fn get(&self, tx: i32, ty: i32) -> Tile {
        if tx < 0 || tx >= self.w || ty < 0 {
            return Tile::Solid;
        }
        if ty >= self.h {
            return Tile::Empty;
        }
        self.cells[(ty * self.w + tx) as usize]
    }

    pub fn set(&mut self, tx: i32, ty: i32, t: Tile) {
        if tx >= 0 && ty >= 0 && tx < self.w && ty < self.h {
            self.cells[(ty * self.w + tx) as usize] = t;
        }
    }

    pub fn in_bounds(&self, tx: i32, ty: i32) -> bool {
        tx >= 0 && ty >= 0 && tx < self.w && ty < self.h
    }
}
