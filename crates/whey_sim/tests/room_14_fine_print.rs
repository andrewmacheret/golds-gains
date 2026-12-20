//! 2-3 · Fine Print: Brody's waiver is signed when the four heroes lie or stand on the four
//! signature plates at once, as the fine print says. Otto reads three clauses up close; the fourth
//! is in invisible ink until Uruk's Chalk Bullet dusts it, but it binds either way and the door
//! only checks the signing. Uruk signs on the high ledge, Felyna's panther in the dark cubby behind the cat flap,
//! Andead (the zombie) is parked on the rim with HERE, and Otto lets the skeleton rat down him on
//! plate 2 beside it. Then Uruk chalks the rat to bones and gets Otto up, and everyone leaves.

mod common;

use std::collections::HashSet;

use common::*;
use whey_sim::Form;
use whey_sim::heroes::{ANDEAD, FELYNA, OTTO, URUK};
use whey_sim::room::{Cond, EntityDef};
use whey_sim::waiver::{self, Signer, Term};
use whey_sim::world::{HERO_WEIGHTS, World};

const KEY: &str = "14_fine_print";
const NAMES: [&str; 4] = ["uruk", "andead", "felyna", "otto"];

/// Who's on plates 1 to 4, and who of them is lying down.
type Arrangement = ([usize; 4], Vec<usize>);

fn ink(w: &World) -> bool {
    w.buttons.iter().any(|b| b.id == "ink" && b.pressed)
}

fn perms() -> Vec<[usize; 4]> {
    let mut v = Vec::new();
    for a in 0..4 {
        for b in (0..4).filter(|&b| b != a) {
            for c in (0..4).filter(|&c| c != a && c != b) {
                v.push([a, b, c, 6 - a - b - c]);
            }
        }
    }
    v
}

fn signers(perm: [usize; 4], downed: u8, felyna: i32) -> Vec<Signer> {
    perm.iter()
        .map(|&hero| Signer {
            hero,
            downed: downed >> hero & 1 == 1,
            weight: if hero == FELYNA { felyna } else { HERO_WEIGHTS[hero] },
        })
        .collect()
}

/// Every way to put the four heroes on the four plates (Felyna as elf or panther), each standing
/// or downed, that keeps `terms`.
fn arrangements(terms: &[Term]) -> HashSet<Arrangement> {
    let w = World::new(&def(KEY));
    let mut hits = HashSet::new();
    for felyna in [Form::Elf.weight(), Form::Panther.weight()] {
        for perm in perms() {
            for downed in 0..16u8 {
                if waiver::valid(&w.waiver.plates, &signers(perm, downed, felyna), terms) {
                    hits.insert((perm, (0..4).filter(|h| downed >> h & 1 == 1).collect()));
                }
            }
        }
    }
    hits
}

fn terms(w: &World, with_ink: bool) -> Vec<Term> {
    w.waiver.clauses.iter().filter(|c| with_ink || c.ink.is_none()).map(|c| c.term).collect()
}

/// Uruk climbs to the high ledge and chalks the invisible ink.
const CHALK_FROM_LEDGE: &str = "tap J\nwait 6\npress R\nuntil grounded within 90\nrelease\nwalk_to 19\nface right\ntap X\nuntil button ink pressed within 40\n";

/// The solution with every block played as `hero` taken out.
fn skip(src: &str, hero: &str) -> String {
    let mut out = String::new();
    let mut on = true;
    for l in src.lines() {
        if l.starts_with("as ") {
            on = l.trim() != format!("as {hero}");
        }
        if on {
            out.push_str(l);
            out.push('\n');
        }
    }
    out
}

#[test]
fn solution_clears_and_keeps_refills() {
    assert_clears_and_keeps_refills(KEY, &solution(KEY));
}

#[test]
fn one_sign_and_three_hints() {
    let d = def(KEY);
    let signs: Vec<&str> = d
        .entities
        .iter()
        .filter_map(|e| match e {
            EntityDef::Sign { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(signs, ["BY ENTERING THIS ROOM YOU AGREE TO THE TERMS. THE TERMS ARE ALSO IN THIS ROOM."]);
    assert_eq!(d.hints.len(), 3);
}

#[test]
fn the_fine_print_allows_exactly_one_signing() {
    let w = World::new(&def(KEY));
    assert_eq!(w.waiver.plates.iter().map(|p| p.n).collect::<Vec<_>>(), [1, 2, 3, 4]);
    let inked: Vec<_> = w.waiver.clauses.iter().filter_map(|c| c.ink.clone()).collect();
    assert_eq!(inked, [Cond::Button("ink".into())], "one clause in invisible ink");
    let hits = arrangements(&terms(&w, true));
    let only: Arrangement = ([URUK, OTTO, ANDEAD, FELYNA], vec![OTTO]);
    assert_eq!(hits, HashSet::from([only]), "Uruk high, Otto resting on 2, Andead on the rim, Felyna in the dark");
}

#[test]
fn without_the_invisible_clause_otto_and_andead_could_swap() {
    let w = World::new(&def(KEY));
    let hits = arrangements(&terms(&w, false));
    let perms: HashSet<[usize; 4]> = hits.iter().map(|(p, _)| *p).collect();
    assert_eq!(perms, HashSet::from([[URUK, OTTO, ANDEAD, FELYNA], [URUK, ANDEAD, OTTO, FELYNA]]));
    assert!(hits.iter().all(|(_, downed)| downed.contains(&OTTO)), "whoever's next to Andead lies down");
}

#[test]
fn the_sim_agrees_with_the_fine_print() {
    let base = World::new(&def(KEY));
    let all = terms(&base, true);
    let mut yes = 0;
    for felyna in [Form::Elf.weight(), Form::Panther.weight()] {
        for perm in perms() {
            for downed in 0..16u8 {
                let mut w = base.clone();
                w.bodies[FELYNA].weight = felyna;
                for (k, &h) in perm.iter().enumerate() {
                    let p = w.waiver.plates[k];
                    w.bodies[h].place_on_tile(p.tx, p.ty);
                    w.heroes[h].downed = downed >> h & 1 == 1;
                }
                let s = signers(perm, downed, felyna);
                assert_eq!(waiver::signers(&w), Some(s.clone()), "{perm:?}");
                let ok = waiver::valid(&w.waiver.plates, &s, &all);
                assert_eq!(waiver::signed(&w), ok, "{perm:?} downed {downed:04b}");
                yes += ok as u32;
            }
        }
    }
    assert_eq!(yes, 2, "the one signing, with Felyna in either form");
}

#[test]
fn two_on_a_plate_or_one_off_signs_nothing() {
    let base = World::new(&def(KEY));
    let p = base.waiver.plates.clone();
    let mut w = base.clone();
    for (h, k) in [(URUK, 0), (OTTO, 1), (ANDEAD, 2), (FELYNA, 3)] {
        w.bodies[h].place_on_tile(p[k].tx, p[k].ty);
    }
    w.heroes[OTTO].downed = true;
    w.bodies[FELYNA].weight = Form::Panther.weight();
    assert!(waiver::signed(&w));
    let mut doubled = w.clone();
    doubled.bodies[OTTO].place_on_tile(p[2].tx, p[2].ty);
    assert_eq!(waiver::signers(&doubled), None, "Otto and Andead both on the rim");
    let mut off = w.clone();
    off.bodies[OTTO].place_on_tile(p[1].tx - 2, p[1].ty);
    assert_eq!(waiver::signers(&off), None, "plate 2 empty");
}

#[test]
fn the_ink_is_optional_reading() {
    let w = play(KEY, &format!("{}wait 30\n", through(&solution(KEY), "until gate door open")));
    assert!(waiver::signed(&w), "everyone's where the fine print wants them");
    assert!(!ink(&w), "nobody chalked clause 4");
    assert!(w.gate_open("door"), "the door checks the signing, not the reading");
}

#[test]
fn the_ink_alone_opens_nothing() {
    let src = solution(KEY);
    let early = format!(
        "{}as uruk\nwalk_to 17\nexpect uruk pips 1\nuntil andead still within 200\n{}wait 30\n",
        upto(&src, "as uruk"),
        CHALK_FROM_LEDGE
    );
    let (w, ok) = attempt(KEY, &early);
    assert!(ok);
    assert!(ink(&w), "clause 4 dusted");
    assert_eq!(waiver::signers(&w), None, "Andead tagged along instead of signing on the rim");
    assert!(!w.gate_open("door"));
}

#[test]
fn every_hero_signs() {
    let src = through(&solution(KEY), "until gate door open");
    for (h, name) in NAMES.iter().enumerate() {
        let (mut w, _) = attempt(KEY, &format!("bench {name}\n{}", skip(&src, name)));
        idle(&mut w, 120);
        assert_eq!(waiver::signers(&w), None, "without {name}");
        assert!(!w.gate_open("door"), "without {name}: the door opened");
        assert!(w.heroes[h].benched);
    }
}

#[test]
fn andead_left_off_the_rim_is_parked_and_the_waiver_signed() {
    let src = solution(KEY);
    let early = format!(
        "{}as uruk\nwalk_to 17\nexpect uruk pips 1\nuntil andead still within 200\n{}",
        upto(&src, "as uruk"),
        CHALK_FROM_LEDGE
    );
    assert_clears_and_keeps_refills(KEY, &format!("{early}{}", from(&src, "as uruk")));
}

#[test]
fn a_wasted_chalk_costs_nothing() {
    let src = solution(KEY);
    let wasted = after(
        &src,
        "expect uruk pips 1",
        "walk_to 15\nface right\ntap X\nwait 45\nexpect uruk pips 0\nwalk_to 17\nexpect uruk pips 1\n",
    );
    assert_clears_and_keeps_refills(KEY, &wasted);
}
