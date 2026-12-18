//! 2-B · Brody the Necrotrainer: he sits in his office with the Staff, and any noise while he's
//! awake gets every bone pile back up. Uruk pitches (the skeletons and Brody stop to listen),
//! Andead knocks the stunned skeletons down quietly, Felyna gasses Brody while he listens and
//! Jimothy slips through the vent under the desk to lift the Staff. Otto raises a bone pile with
//! it, and the minion marches left onto the pan by the wall: exactly 60 lb opens the exit door.

mod common;

use common::*;
use whey_sim::Kind;
use whey_sim::ability::Ability;
use whey_sim::body::{CLIPPY, FIRST_ENTITY, Form, JIMOTHY, PETE};
use whey_sim::brody;
use whey_sim::room::EntityDef;
use whey_sim::script;
use whey_sim::world::World;

const KEY: &str = "16_brody";

/// Felyna steps back from the desk (room to shift) and toots (panther and back): noise.
const TOOT: &str = "as felyna\nwalk_to 30\ntap 3\nwait 20\ntap 3\nwait 2\n";

/// Sleeping Gas hangs for six seconds; in it, a listening Brody nods straight back off.
const GAS_CLEARS: &str = "wait 360\n";

/// Andead knocks all three down again.
const KNOCKDOWNS: &str =
    "until enemy 0 asleep within 600\nuntil enemy 1 asleep within 600\nuntil enemy 2 asleep within 600\n";

/// Back over the wall to the refills, and back over again.
const WEST: &str = "walk_to 14\npress L\ntap J\nuntil grounded within 90\nrelease\n";
const EAST: &str = "walk_to 12\npress R\ntap J\nuntil grounded within 90\nrelease\n";

/// Felyna's gas at the desk.
const GAS: &str = "walk_to 32\nface left\ntap 2\n";

/// Where a script stops ("" if it ran to the end).
fn stops(src: &str) -> String {
    match script::run(&def(KEY), src).2 {
        Ok(()) => String::new(),
        Err(e) => e.0,
    }
}

/// The skeletons pitched still and knocked down into piles.
fn piles() -> String {
    upto(&solution(KEY), "# up to the desk")
}

/// ...and Brody gassed while he listens.
fn gassed() -> String {
    through(&solution(KEY), "until brody asleep")
}

/// ...and robbed (Jimothy back with Felyna).
fn robbed() -> String {
    through(&solution(KEY), "until brody robbed") + "release\ntap 3\n"
}

/// Otto's part and everyone home.
fn otto() -> String {
    from(&solution(KEY), "# a Battery")
}

fn skeletons(w: &World) -> Vec<usize> {
    (FIRST_ENTITY..w.bodies.len())
        .filter(|&j| w.bodies[j].alive && matches!(&w.bodies[j].kind, Kind::Rat(r) if r.skeleton))
        .collect()
}

fn standing(w: &World) -> usize {
    skeletons(w).into_iter().filter(|&j| !w.bodies[j].asleep).count()
}

fn minions(w: &World) -> usize {
    (FIRST_ENTITY..w.bodies.len()).filter(|&j| w.bodies[j].alive && matches!(w.bodies[j].kind, Kind::Minion(_))).count()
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
    assert_eq!(signs, ["BRODY'S OFFICE. NECROTRAINING BY APPOINTMENT. NO REFUNDS. NO PULSE REQUIRED."]);
    assert_eq!(d.hints.len(), 3);
}

#[test]
fn the_steal_hands_otto_the_staff_mid_room() {
    let w = World::new(&def(KEY));
    assert!(!w.known.has(Ability::Staff), "the Staff is Brody's to begin with");
    let w = play(KEY, &piles());
    assert_eq!((skeletons(&w).len(), standing(&w)), (3, 0), "three bone piles");
    assert!(w.heroes.iter().all(|h| !h.downed), "nobody got bitten");
    let w = play(KEY, &robbed());
    assert!(brody::robbed(&w) && brody::asleep(&w));
    assert!(w.known.has(Ability::Staff));
    assert!(!w.bodies[JIMOTHY].alive, "Jimothy's back with Felyna");
}

// --- Anti-solutions ----------------------------------------------------------------------------

#[test]
fn not_listening_he_holds_his_breath() {
    // The pitch reaches the skeletons, not the office: Brody isn't listening, and the gas does
    // nothing to him.
    let src = format!("{}as felyna\n{EAST}{GAS}wait 120\n", piles());
    let w = play(KEY, &src);
    assert!(!brody::listening(&w) && !brody::asleep(&w));
}

#[test]
fn awake_he_shoos_jimothy() {
    // Listening isn't sleeping: Jimothy through the vent gets thrown out, Staff and all.
    let s = solution(KEY);
    let src = format!("{}as felyna\n{EAST}walk_to 32\ntap I\npress R\nwait 240\nrelease\n", upto(&s, "as felyna  "));
    let w = play(KEY, &src);
    assert!(brody::listening(&w), "still listening");
    assert!(!brody::robbed(&w) && !w.known.has(Ability::Staff));
    assert!(!w.bodies[JIMOTHY].alive, "shooed");
}

#[test]
fn nothing_but_a_minion_weighs_60_lb() {
    // Every hero (the panther too) weighs more than 60 lb, all the familiars together less, and
    // a necrotrained bone pile 200 lb.
    let w = play(KEY, &piles());
    assert!((0..4).all(|i| w.bodies[i].weight > 600) && Form::Panther.weight() > 600);
    assert!(w.bodies[JIMOTHY].weight + w.bodies[CLIPPY].weight + w.bodies[PETE].weight < 600);
    assert!(skeletons(&w).iter().all(|&j| w.bodies[j].weight == brody::SKELETON_WEIGHT));
    let src = format!("{}as otto\n{EAST}walk_to 14.5\nwait 30\n", piles());
    let w = play(KEY, &format!("{src}expect scale pan 150\n"));
    assert_eq!(minions(&w), 0);
    assert!(stops(&format!("{src}expect gate door open\n")).contains("door open"));
}

#[test]
fn no_staff_no_raise() {
    // Skip the steal: Otto's DOWN+A3 at the pile does nothing.
    let s = solution(KEY);
    let src = upto(&s, "tap I") + &otto();
    assert!(stops(&src).contains("gate door open"));
    let w = attempt(KEY, &src).0;
    assert_eq!(minions(&w), 0);
}

// --- Every hero is needed ----------------------------------------------------------------------

#[test]
fn without_the_pitch_nothing_works() {
    assert!(!stops(&without(&solution(KEY), "hold 3")).is_empty());
}

#[test]
fn without_the_gas_or_jimothy_brody_keeps_the_staff() {
    let s = solution(KEY);
    assert!(stops(&without(&s, "tap 2")).contains("brody asleep"));
    assert!(stops(&without(&s, "tap I")).contains("brody robbed"));
}

#[test]
fn without_andead_the_skeletons_stay_up() {
    // Nobody else knocks a plated skeleton down (and Otto has no pile to raise).
    let s = solution(KEY);
    let src = upto(&s, "as andead") + &from(&s, "# up to the desk");
    let (w, ok) = attempt(KEY, &src);
    assert!(!ok && !w.cleared);
    assert_eq!(standing(&w), 3);
}

#[test]
fn without_otto_the_door_stays_shut() {
    let s = solution(KEY).replace("press D\ntap 3\nrelease\n", "");
    assert!(stops(&s).contains("gate door open"));
}

// --- Recoveries --------------------------------------------------------------------------------

#[test]
fn a_toot_wakes_him_and_he_raises_the_piles_but_the_beans_never_run_out() {
    let s = solution(KEY);
    let w = play(KEY, &format!("{}{GAS_CLEARS}{TOOT}", gassed()));
    assert!(!brody::asleep(&w), "awake");
    assert_eq!(standing(&w), 3, "every pile back up");
    // Uruk's still pitching: the skeletons stand there listening while Andead knocks them down
    // again, and Felyna fetches more beans and gasses him again.
    let src = format!(
        "{}{GAS_CLEARS}{TOOT}{WEST}walk_to 11\nexpect felyna pips 1\n{EAST}{GAS}until brody asleep within 120\n\
         {KNOCKDOWNS}{}",
        gassed(),
        from(&s, "tap I").replace("walk_to 29.3", "walk_to 23")
    );
    assert_clears_and_keeps_refills(KEY, &src);
}

#[test]
fn woken_after_the_steal_he_still_raises_the_piles() {
    // Andead flings them on towards the office, so Otto raises the pile left behind further back.
    let src = format!(
        "{}{GAS_CLEARS}{TOOT}until enemy 0 awake within 5\n{KNOCKDOWNS}{}",
        robbed(),
        otto().replace("walk_to 29.3", "walk_to 23")
    );
    assert_clears_and_keeps_refills(KEY, &src);
}

#[test]
fn jimothy_sent_too_early_goes_again() {
    let s = solution(KEY);
    let src = format!(
        "{}as felyna\n{EAST}walk_to 32\ntap I\npress R\nwait 240\nrelease\n{}",
        upto(&s, "as felyna  "),
        from(&s, "face left")
    );
    assert_clears_and_keeps_refills(KEY, &src);
}

#[test]
fn a_minion_marching_the_wrong_way_is_replaced() {
    // Raised facing right, it marches into the office wall and stays there. Otto fetches another
    // Battery and raises a second pile the right way (the first crumbles).
    let s = solution(KEY);
    let wrong = format!("{}as otto\n{EAST}walk_to 26.5\nface right\npress D\ntap 3\nrelease\nwait 600\n", robbed());
    let w = play(KEY, &format!("{wrong}expect gate door closed\n"));
    assert_eq!(minions(&w), 1);
    let src = format!("{wrong}{WEST}walk_to 9\nexpect otto pips 1\n{EAST}{}", from(&s, "walk_to 29.3"));
    assert_clears_and_keeps_refills(KEY, &src);
}

#[test]
fn andead_over_the_wall_before_the_pitch_is_bitten_but_it_all_comes_back() {
    // Unpitched, the skeletons get Andead first. Uruk follows him over, pitches, revives him
    // with Swoll Aura (from the Proffee on the way) and Andead knocks them down. Uruk, bitten
    // while he wasn't pitching, taps out, and Andead hauls him to the Proffee to get him up.
    let s = solution(KEY);
    let src = format!(
        "{}as andead\nwalk_to 12\npress R\ntap J\nuntil grounded within 90\nuntil andead downed within 600\nrelease\n\
         as uruk\n{EAST}expect uruk pips 1\nhold 3 10\ntap 1\nexpect andead up\nhold 3 10\n{KNOCKDOWNS}\
         press J\nwait 61\nrelease\nas andead\n{WEST}walk_to 6\ntap I\nwalk_to 10\nuntil uruk up within 200\n\
         as uruk\n{EAST}{}",
        upto(&s, "as uruk  "),
        from(&s, "walk_to 29.5").replace("walk_to 29.3", "walk_to 23")
    );
    assert_clears_and_keeps_refills(KEY, &src);
}
