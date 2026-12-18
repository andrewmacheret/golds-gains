//! 3-1 · Grease Monkey: Brad naps chained to his bench, plated against darts and chalk, and the
//! exit is behind the gym mirror six tiles behind him. Only Andead's charge breaks a mirror, and
//! a dry charge stops at Brad. Uruk carries Otto up to the Proffee, Otto greases the floor
//! between Andead and Brad, Felyna's toot wakes Brad, and Andead slides right through him and on
//! into the mirror.

mod common;

use common::*;
use whey_sim::Kind;
use whey_sim::body::FIRST_ENTITY;
use whey_sim::fixed::px;
use whey_sim::heroes::{ANDEAD, OTTO, URUK};
use whey_sim::room::EntityDef;
use whey_sim::script;
use whey_sim::tiles::Tile;
use whey_sim::world::{Ev, World};

const KEY: &str = "17_grease_monkey";

/// The mirror's column; Andead's charge breaks the bottom two tiles.
const MIRROR: i32 = 32;

/// Felyna steps up and toots (panther and back): the only noise in the room.
const TOOT: &str = "as felyna\nwalk_to 22\ntap 3\nwait 20\ntap 3\n";

/// Uruk walks back towards the shelf and Andead follows him away from Brad.
const BACK_OFF: &str = "as uruk\nwalk_to 8\nwait 150\n";

/// Where a script stops ("" if it ran to the end).
fn stops(src: &str) -> String {
    match script::run(&def(KEY), src).2 {
        Ok(()) => String::new(),
        Err(e) => e.0,
    }
}

/// Uruk and Otto on the shelf, each with a pip from the Proffee.
fn ferried() -> String {
    upto(&solution(KEY), "# down, and grease")
}

/// ...and the floor greased in front of Brad.
fn greased() -> String {
    upto(&solution(KEY), "# Andead follows")
}

/// Otto greases, Andead gets into position, Felyna toots, and everyone leaves.
fn grease_on() -> String {
    from(&solution(KEY), "# down, and grease")
}

fn brad(w: &World) -> usize {
    (FIRST_ENTITY..w.bodies.len()).find(|&j| matches!(w.bodies[j].kind, Kind::Rat(_))).unwrap()
}

fn mirror_intact(w: &World) -> bool {
    (15..20).all(|ty| w.grid.get(MIRROR, ty) == Tile::Mirror)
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
    assert_eq!(signs, ["SLIPPERY WHEN SWOLE."]);
    assert_eq!(d.hints.len(), 3);
}

#[test]
fn the_slide_carries_andead_through_brad_and_the_mirror() {
    let w = World::new(&def(KEY));
    let b = brad(&w);
    assert!(w.bodies[b].asleep && w.bodies[b].is_plated() && w.bodies[b].is_chained());
    assert!(mirror_intact(&w));
    let x = w.bodies[b].x;
    let mut w = play(KEY, &upto(&solution(KEY), "# everyone out"));
    idle(&mut w, 30);
    assert!(w.bodies[b].asleep, "knocked out on the way through");
    assert_eq!(w.bodies[b].x, x, "still on his bench");
    assert!(!mirror_intact(&w), "the mirror's broken");
    assert!(w.grease.is_none(), "the slide used the grease up");
}

// --- Anti-solutions ----------------------------------------------------------------------------

#[test]
fn without_grease_the_charge_stops_at_brad() {
    // The dry charge knocks him out where he sits, chained to his bench, and the mirror behind
    // him is still in one piece.
    let s = solution(KEY).replace("tap 1\nrelease\nexpect otto pips 0", "release");
    assert!(stops(&s).contains("andead past 37"));
    let w = attempt(KEY, &s).0;
    let b = brad(&w);
    assert!(w.bodies[b].asleep, "a dry charge still knocks him out");
    assert!(w.bodies[ANDEAD].right() <= w.bodies[b].x + px(4), "Andead stopped at Brad");
    assert!(mirror_intact(&w));
}

#[test]
fn brad_is_chained_to_his_bench() {
    // Uruk can lift a sleeping rat, but not one chained to a bench, so Brad never goes to the
    // mirror. The dry charge's knockback doesn't move him either (see above).
    let src = "as uruk\nwalk_to 26\nface right\ntap I\nwait 2\n";
    assert!(stops(&format!("{src}expect carrying\n")).contains("carrying"));
    let w = play(KEY, src);
    assert!(w.bodies[URUK].carrying.is_none());
}

#[test]
fn darts_and_chalk_bounce_off_his_plate() {
    // Uruk tops up at the Station and throws chalk; Otto's Slicer fires darts. Brad sleeps on.
    let src = "as uruk\nwalk_to 13\nexpect uruk pips 1\nwalk_to 21\nface right\ntap X\nwait 60\n\
               as otto\nwalk_to 22\nface right\ntap X\nwait 120\n";
    let w = play(KEY, src);
    assert!(w.bodies[brad(&w)].asleep);
    assert_eq!(w.heroes[URUK].pips, 0, "the chalk was thrown");
    assert!(stops(&format!("{src}until enemy 0 awake within 120\n")).contains("awake"));
    let (inputs, _, _) = script::run(&def(KEY), src);
    let mut w = World::new(&def(KEY));
    let mut tinks = 0;
    for i in &inputs {
        w.step(i);
        tinks += w.events.iter().filter(|e| e.kind == Ev::Tink).count();
    }
    assert_eq!(tinks, 4, "a fistful of chalk and three darts, all off the plate");
}

#[test]
fn only_a_charge_breaks_the_mirror() {
    // Uruk hurls Otto into it and walks into it, and Felyna pounces at it as a panther.
    let src = "as uruk\nwalk_to 10\nface right\ntap I\nwalk_to 30\nface right\npower 3\ntap I\nwait 60\n\
               press R\nwait 60\nrelease\nas felyna\nwalk_to 29\ntap 3\nwait 20\nface right\ntap X\nwait 60\n";
    let w = play(KEY, src);
    assert!(w.bodies[brad(&w)].asleep);
    assert!(mirror_intact(&w));
    assert!(w.bodies.iter().take(4).all(|b| b.cx() < px(MIRROR * 16)), "nobody got past it");
}

// --- Every hero is needed ----------------------------------------------------------------------

#[test]
fn without_uruk_otto_never_reaches_the_proffee() {
    // Andead braced by the shelf is the best boost the others have, and it's 6 px short.
    let src = "bench uruk\nas andead\nwalk_to 5.5\ntap 1\nexpect andead braced\n\
               as otto\nwalk_to 7\npress L\ntap J\nwait 40\nexpect otto above 18\ntap J\nwait 60\nrelease\n";
    let w = play(KEY, src);
    assert_eq!(w.heroes[OTTO].pips, 0);
    assert!(stops(&format!("{src}expect otto pips 1\n")).contains("pips 1"));
}

#[test]
fn without_andead_the_mirror_stands() {
    let s = format!("bench andead\n{}", solution(KEY));
    assert!(stops(&s).contains("enemy 0 asleep"));
    let w = attempt(KEY, &s).0;
    assert!(mirror_intact(&w));
}

#[test]
fn without_felyna_brad_never_wakes() {
    // Nothing else in the room makes noise: no Rage for SMASH, and chalk and darts just tink.
    let s = solution(KEY);
    let src = format!("bench felyna\n{}", upto(&s, "# panther and back"));
    let src = format!(
        "{src}as uruk\nwalk_to 13\nexpect uruk pips 1\nwalk_to 21\nface right\ntap X\n\
         as otto\nwalk_to 22\nface right\ntap X\nwait 120\nuntil enemy 0 awake within 300\n"
    );
    assert!(stops(&src).contains("enemy 0 awake"));
    let w = attempt(KEY, &src).0;
    assert!(w.bodies[brad(&w)].asleep && mirror_intact(&w));
}

#[test]
fn without_otto_the_charge_stops_at_brad() {
    let s = solution(KEY);
    let src = format!("bench otto\nas uruk\nwalk_to 17\nwait 60\n{}", from(&s, "# panther and back"));
    assert!(stops(&src).contains("andead past 37"));
    let w = attempt(KEY, &src).0;
    assert!(w.bodies[brad(&w)].asleep && mirror_intact(&w));
}

// --- Recoveries --------------------------------------------------------------------------------

#[test]
fn tooted_before_the_grease_brad_naps_and_wakes_again() {
    // A dry charge knocks Brad out against the mirror. Andead follows Uruk back, Otto greases
    // and Felyna toots again.
    let src = format!(
        "{}as uruk\nwalk_to 17\nwait 60\n{TOOT}until enemy 0 awake within 30\nuntil enemy 0 asleep within 300\n\
         expect not andead past 31\n{BACK_OFF}{}",
        ferried(),
        grease_on()
    );
    assert_clears_and_keeps_refills(KEY, &src);
}

#[test]
fn the_grease_lasts_until_andead_slides_through_it() {
    // Long after Otto greased it, and with Andead walking over it, the floor's still slick.
    let s = solution(KEY);
    let src = format!(
        "{}wait 1200\nas uruk\nwalk_to 25\nwait 90\nwalk_to 12\nwait 120\n{TOOT}{}",
        greased(),
        from(&s, "until enemy 0 awake")
    );
    let w = play(KEY, &upto(&src, "as felyna"));
    assert!(w.grease.is_some());
    assert_clears_and_keeps_refills(KEY, &src);
}

#[test]
fn bitten_by_brad_and_swolled_back_up() {
    // Andead is back by the shelf when Felyna wakes Brad and walks up to him: he flattens her.
    // Uruk tops up at the Station on his way over, Andead follows him into range and slides
    // through Brad, and Uruk's Swoll Aura gets Felyna back up.
    let s = solution(KEY);
    let src = format!(
        "{}{TOOT}until enemy 0 awake within 30\nwalk_to 26\nuntil felyna downed within 200\n\
         as uruk\nwalk_to 13\nwalk_to 23\nuntil enemy 0 asleep within 300\nuntil andead past 37 within 120\n\
         walk_to 25\ntap 1\nexpect felyna up\n{}",
        greased(),
        from(&s, "# everyone out")
    );
    assert_clears_and_keeps_refills(KEY, &src);
}
