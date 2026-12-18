//! 2-2 · Pre-Workout: Uruk can't get past the Uplink dispenser without a drink, which gives him
//! three hasted jumps and then the Crash (no jumping until the fountain back at the start).
//! Climbing the three floors to the rope lever takes all three jumps, so each obstacle on the way
//! needs a helper. Andead's Meathooks push a crate into the pit, Otto freezes the swinging heavy
//! bag level with the floor, and Felyna belches the fan that brings up the lift. Uruk walks
//! across all three, jumps floor to floor and pulls the stiff lever, and the rope ladders drop.

mod common;

use common::*;
use whey_sim::Kind;
use whey_sim::bag;
use whey_sim::body::FIRST_ENTITY;
use whey_sim::fixed::tiles;
use whey_sim::heroes::{ANDEAD, FELYNA, URUK};
use whey_sim::room::EntityDef;
use whey_sim::world::World;

const KEY: &str = "13_pre_workout";

/// Everything before Uruk sets off: the crate, the bag and the lift.
fn helpers() -> String {
    upto(&solution(KEY), "as uruk")
}

/// Felyna eats the beans.
fn feed() -> String {
    upto(&solution(KEY), "as andead")
}

/// Andead pushes the crate into the pit.
fn crate_in() -> String {
    upto(&from(&solution(KEY), "as andead"), "as otto")
}

/// Otto charges and freezes the bag at the bottom of its swing.
fn freeze_bag() -> String {
    upto(&from(&solution(KEY), "as otto"), "as felyna")
}

/// Felyna belches the fan from the near side of the last gap.
fn belch() -> String {
    format!("as felyna\n{}", upto(&from(&solution(KEY), "walk_to 25"), "as uruk"))
}

/// Uruk, already as Uruk: over to the bottom floor, three jumps, the lever, the exit.
fn uruk_run() -> String {
    upto(&from(&from(&solution(KEY), "as uruk"), "walk_to 37.5"), "as felyna")
}

/// Everyone else climbs the rope ladders to the exit.
fn climbs() -> String {
    from(&from(&solution(KEY), "walk_to 34"), "as felyna")
}

/// A running jump over the gap whose near edge is tile `edge`.
fn hop(edge: f32) -> String {
    format!(
        "walk_to {}\npress R\nuntil past {} within 90\ntap J\nuntil grounded within 120\nrelease\n",
        edge - 2.0,
        edge
    )
}

fn bag_body(w: &World) -> usize {
    (FIRST_ENTITY..w.bodies.len()).find(|&j| matches!(w.bodies[j].kind, Kind::Bag(_))).expect("no bag")
}

/// Uruk is on the second floor, crashed, and the rope never came down.
fn one_floor_short(w: &World, ok: bool) {
    assert!(!ok, "cleared anyway");
    assert!(w.heroes[URUK].crashed, "jumps left");
    assert_eq!(w.bodies[URUK].bottom(), tiles(10), "not on the second floor");
    assert!(!w.lever_on("rope"));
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
    assert_eq!(signs, ["UPLINK ENERGAINZ: NOW WITH 400% OF YOUR DAILY VALUE OF YES."]);
    assert_eq!(d.hints.len(), 3);
}

#[test]
fn the_climb_takes_exactly_three_jumps() {
    let w = play(KEY, &format!("{}as uruk\nwalk_to 37.5 900\n", helpers()));
    assert_eq!((w.heroes[URUK].haste, w.heroes[URUK].crashed), (3, false), "all three left at the bottom");
    let w = play(KEY, &format!("{}as uruk\n{}", helpers(), uruk_run()));
    assert!(w.heroes[URUK].crashed && w.lever_on("rope"));
    assert_eq!(w.bodies[URUK].bottom(), tiles(5), "on the top floor");
}

// --- Anti-solutions ----------------------------------------------------------------------------

#[test]
fn the_dispenser_cant_be_dodged() {
    // Through the tunnel at a run, jumping: it's too low to clear the dispenser.
    let w = play(KEY, "as uruk\npress R\nwait 20\ntap J\nwait 10\ntap J\nuntil uruk past 12 within 300\nrelease\n");
    assert_eq!(w.heroes[URUK].haste, 3);
}

#[test]
fn without_andead_uruk_jumps_the_pit_and_comes_up_a_floor_short() {
    let otto = format!("as otto\n{}{}", hop(12.0), from(&freeze_bag(), "walk_to 17"));
    let felyna = format!("as felyna\n{}{}", hop(12.0), from(&belch(), "walk_to 25"));
    let src = format!("bench andead\n{}{otto}{felyna}as uruk\n{}{}", feed(), hop(12.0), uruk_run());
    let (w, ok) = attempt(KEY, &src);
    one_floor_short(&w, ok);
}

#[test]
fn without_otto_uruk_jumps_the_bag_and_comes_up_a_floor_short() {
    let felyna = format!("as felyna\n{}{}", hop(19.0), from(&belch(), "walk_to 25"));
    let src = format!("bench otto\n{}{}{felyna}as uruk\n{}{}", feed(), crate_in(), hop(19.0), uruk_run());
    let (w, ok) = attempt(KEY, &src);
    one_floor_short(&w, ok);
}

#[test]
fn without_felyna_uruk_jumps_the_lift_shaft_and_comes_up_a_floor_short() {
    let src = format!("bench felyna\n{}{}as uruk\n{}{}", crate_in(), freeze_bag(), hop(25.0), uruk_run());
    let (w, ok) = attempt(KEY, &src);
    assert!(!w.gate_open("lift"));
    one_floor_short(&w, ok);
}

#[test]
fn without_uruk_nobody_reaches_the_first_floor() {
    // The best boost the others have: Felyna (the best jumper) off Andead's back under the hole.
    let boost = format!(
        "bench uruk\n{}as andead\nwalk_to 37.5 900\ntap 1\nexpect andead braced\n\
         as felyna\nwalk_to 36\npress R\ntap J\nuntil grounded within 90\nrelease\nwalk_to 37.5\n\
         expect felyna on andead\n",
        helpers()
    );
    let w = play(KEY, &format!("{boost}tap J\nuntil apex within 60\n"));
    assert!(w.bodies[FELYNA].bottom() > tiles(15), "her feet never get up to the first floor");
    assert!(!w.lever_on("rope"));
}

#[test]
fn a_super_jump_off_andead_only_reaches_the_next_floor() {
    // Getting onto his back takes a jump, and the floor above stops the super jump: two jumps
    // for one floor.
    let src = format!(
        "{}as andead\nwalk_to 37.5 900\ntap 1\nexpect andead braced\n\
         as uruk\nwalk_to 36 900\npress R\ntap J\nuntil grounded within 90\nrelease\nwalk_to 37.5\n\
         expect uruk on andead\ntap J\nwait 12\npress L\nuntil grounded within 120\nrelease\n",
        helpers()
    );
    let w = play(KEY, &src);
    assert_eq!(w.bodies[URUK].bottom(), tiles(15), "first floor");
    assert_eq!(w.heroes[URUK].haste, 1);
}

#[test]
fn a_bag_frozen_mid_swing_is_too_high_to_step_onto() {
    let late = upto(&after(&helpers(), "until bag low", "wait 50\n"), "walk_to 25");
    let w = play(KEY, &late);
    let b = &w.bodies[bag_body(&w)];
    assert!(b.frozen && b.y < tiles(20), "frozen above the floor");
    let (w, ok) = attempt(KEY, &format!("{late}as uruk\npress R\nuntil uruk past 23 within 600\n"));
    assert!(!ok, "Uruk got across");
    assert_eq!(w.heroes[URUK].haste, 3, "he walks into the bag and drops out: back home, jumps intact");
}

#[test]
fn only_the_crate_fills_the_pit() {
    // Andead standing (or braced) in the pit sticks up out of it: Uruk can't walk over him.
    let src = format!("{}as andead\nwalk_to 13\nwait 30\ntap 1\nwait 30\n", feed());
    let w = play(KEY, &src);
    assert!(w.bodies[ANDEAD].y < tiles(20), "pokes out of the pit");
    let (w, ok) = attempt(KEY, &format!("{src}as uruk\npress R\nuntil uruk past 15.5 within 400\n"));
    assert!(!ok, "Uruk got across");
    assert_eq!(w.heroes[URUK].haste, 3);
}

#[test]
fn nobody_can_hook_the_bag() {
    let w = play(KEY, &format!("{}{}as andead\nwalk_to 19\nface right\ntap I\nwait 5\n", feed(), crate_in()));
    assert_eq!(w.heroes[ANDEAD].hooked, None);
    let b = &w.bodies[bag_body(&w)];
    assert!(!b.frozen);
}

// --- Recovery ----------------------------------------------------------------------------------

#[test]
fn a_crashed_uruk_walks_back_to_the_fountain() {
    // Two wasted hops in the corridor and the climb stalls on the first floor. Back down, back
    // over everything to the fountain, and the dispenser hands out three new jumps.
    let waste = "as uruk\nwalk_to 17 900\ntap J\nuntil grounded within 90\ntap J\nuntil grounded within 90\n";
    let stuck = format!("{}{waste}{}", helpers(), upto(&uruk_run(), "walk_to 30.5"));
    let w = play(KEY, &stuck);
    assert!(w.heroes[URUK].crashed);
    assert_eq!(w.bodies[URUK].bottom(), tiles(15), "stuck on the first floor");
    // Walking back left over the pit, he drops in beside the crate; one step right is the drain,
    // which drops him out of the room and back at the start.
    let home = format!(
        "{stuck}walk_to 37.5\nuntil grounded within 120\nwalk_to 16 900\npress L\nuntil uruk before 13.5 within 120\n\
         wait 30\nrelease\nexpect uruk below 19.5\npress R\nuntil uruk before 6 within 120\nrelease\nwalk_to 2\n"
    );
    let w = play(KEY, &home);
    assert!(!w.heroes[URUK].crashed && w.heroes[URUK].haste == 0, "the fountain cures the Crash");
    assert_clears_and_keeps_refills(KEY, &format!("{home}{}{}", uruk_run(), climbs()));
}

#[test]
fn a_mistimed_freeze_is_undone_and_redone() {
    let late = after(&helpers(), "until bag low", "wait 50\n");
    let redo = "cast freeze bag\nexpect not bag frozen\nwalk_to 17\nexpect otto pips 1\nwalk_to 19\n\
                until bag low within 300\ncast freeze bag\nexpect bag frozen\n";
    let src = after(&late, "expect bag frozen", redo);
    let src = format!("{src}{}", from(&solution(KEY), "as uruk"));
    assert_clears_and_keeps_refills(KEY, &src);
}

#[test]
fn uruk_who_walks_into_a_gap_starts_over_with_his_jumps() {
    // Off he goes before the bag's frozen: into the drop, and back at the start.
    let early = format!("{}{}as uruk\nwalk_to 21 900\nuntil uruk before 8 within 200\n", feed(), crate_in());
    let w = play(KEY, &early);
    assert_eq!((w.heroes[URUK].haste, w.heroes[URUK].crashed), (3, false));
    let src = format!("{early}{}{}{}", freeze_bag(), belch(), from(&solution(KEY), "as uruk"));
    assert_clears_and_keeps_refills(KEY, &src);
}

#[test]
fn the_bag_swings_through_the_floor_and_back() {
    let mut w = World::new(&def(KEY));
    let i = bag_body(&w);
    let (mut lo, mut hi) = (i32::MAX, i32::MIN);
    for _ in 0..bag::PERIOD {
        idle(&mut w, 1);
        lo = lo.min(w.bodies[i].y);
        hi = hi.max(w.bodies[i].y);
    }
    assert_eq!(hi, tiles(20) + bag::SAG * 256, "sags below the floor at the bottom");
    assert_eq!(lo, hi - bag::RISE * 256, "rides well above it at the ends");
}
