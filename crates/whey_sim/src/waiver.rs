//! Brody's waiver (2-3 Fine Print). It's signed when the four heroes are on the four numbered
//! signature plates at once, one each, in an arrangement that keeps every clause.
//!
//! A downed hero still counts: lying on a plate is being on it, and they keep their weight. That
//! is what "resting" means in the fine print. [`valid`] is the pure rule (the room's solver test
//! runs it over every arrangement); the world only works out who is on which plate.

use serde::{Deserialize, Serialize};

use crate::fixed::tiles;
use crate::heroes::{ANDEAD, URUK};
use crate::room::Cond;
use crate::world::World;

/// Two plates are next to each other when they're at most this many tiles apart both ways.
pub const NEXT_TO: i32 = 2;

/// What a clause asks of the signatories.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Term {
    /// No signatory who is standing (not downed) is on a plate next to Andead's: he's a Zombie
    /// Zealot Barbarian.
    NoneNextToZombie,
    /// Uruk, the party of the first part, is on the highest plate, strictly above all others.
    FirstPartyHighest,
    /// The lightest signatory is on a dark plate.
    LightestInDark,
    /// The signatory on plate `n` is resting (downed), and nobody else is.
    Resting(u8),
}

/// A signature plate. A hero signs standing (or lying) in tile (`tx`, `ty`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SigPlate {
    pub n: u8,
    pub tx: i32,
    pub ty: i32,
    pub dark: bool,
}

/// One clause of the fine print, written at tile (`tx`, `ty`). Only Otto reads it, up close; an
/// `ink` clause reads "[INVISIBLE INK]" until `ink` holds. It binds either way.
#[derive(Clone, Debug, PartialEq)]
pub struct Clause {
    pub n: u8,
    pub tx: i32,
    pub ty: i32,
    pub text: String,
    pub term: Term,
    pub ink: Option<Cond>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Waiver {
    pub plates: Vec<SigPlate>,
    pub clauses: Vec<Clause>,
}

/// Who is on a plate, whether they're down, and their weight (tenths of a lb).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Signer {
    pub hero: usize,
    pub downed: bool,
    pub weight: i32,
}

fn next_to(a: &SigPlate, b: &SigPlate) -> bool {
    (a.tx - b.tx).abs() <= NEXT_TO && (a.ty - b.ty).abs() <= NEXT_TO
}

fn keeps(plates: &[SigPlate], signers: &[Signer], term: Term) -> bool {
    let on = |hero: usize| signers.iter().position(|s| s.hero == hero);
    match term {
        Term::NoneNextToZombie => {
            let Some(z) = on(ANDEAD) else { return true };
            signers.iter().zip(plates).all(|(s, p)| s.hero == ANDEAD || s.downed || !next_to(p, &plates[z]))
        }
        Term::FirstPartyHighest => {
            let Some(u) = on(URUK) else { return false };
            plates.iter().enumerate().all(|(k, p)| k == u || p.ty > plates[u].ty)
        }
        Term::LightestInDark => {
            let lightest = signers.iter().zip(plates).min_by_key(|(s, _)| s.weight);
            lightest.is_some_and(|(_, p)| p.dark)
        }
        Term::Resting(n) => signers.iter().zip(plates).all(|(s, p)| s.downed == (p.n == n)),
    }
}

/// Whether `signers[k]`, on `plates[k]` for every k, keeps every term.
pub fn valid(plates: &[SigPlate], signers: &[Signer], terms: &[Term]) -> bool {
    plates.len() == signers.len() && terms.iter().all(|&t| keeps(plates, signers, t))
}

/// The heroes on plate `p`: feet (or back) on its floor, overlapping its tile.
fn on_plate(w: &World, p: &SigPlate) -> Vec<usize> {
    (0..4)
        .filter(|&i| {
            let b = &w.bodies[i];
            b.alive
                && !w.heroes[i].benched
                && b.carried_by.is_none()
                && b.bottom() == tiles(p.ty + 1)
                && b.x < tiles(p.tx + 1)
                && b.right() > tiles(p.tx)
        })
        .collect()
}

/// Exactly one hero is on plate `p`.
pub fn occupied(w: &World, p: &SigPlate) -> bool {
    on_plate(w, p).len() == 1
}

/// One hero on each plate (in plate order), if that's how it stands.
pub fn signers(w: &World) -> Option<Vec<Signer>> {
    let mut v: Vec<Signer> = Vec::new();
    for p in &w.waiver.plates {
        let [i] = on_plate(w, p)[..] else { return None };
        if v.iter().any(|s| s.hero == i) {
            return None;
        }
        v.push(Signer { hero: i, downed: w.heroes[i].downed, weight: w.bodies[i].weight });
    }
    Some(v)
}

/// The waiver is signed: everyone's on a plate, as the fine print says.
pub fn signed(w: &World) -> bool {
    let terms: Vec<Term> = w.waiver.clauses.iter().map(|c| c.term).collect();
    !w.waiver.plates.is_empty() && signers(w).is_some_and(|s| valid(&w.waiver.plates, &s, &terms))
}
