//! 3-3 · Seesaw Session: the mousehole to the gate switch is high over the seesaw's low end, and
//! only Jimothy fits through the vent to it. Uruk, dropping from the high ledge he super-jumps to
//! off Andead's Back Day, lands on the high end and launches Jimothy up into the mousehole to stand
//! on the switch. The gate step is too high for anyone but Uruk until Otto freezes the seesaw, back
//! at rest, into a step.

mod common;

use common::*;
use whey_sim::Buttons;
use whey_sim::body::{CLIPPY, JIMOTHY};
use whey_sim::fixed::{px, tiles};
use whey_sim::heroes::{ANDEAD, FELYNA, URUK};
use whey_sim::room::EntityDef;

const KEY: &str = "19_seesaw";

/// Otto charges, and Felyna walks Jimothy through the vent onto the low end.
fn jimothy_on() -> String {
    upto(&solution(KEY), "as andead")
}

/// Andead braces under the ledge.
fn brace() -> String {
    upto(&from(&solution(KEY), "as andead"), "as uruk")
}

/// Uruk, off Andead's back, up to the high ledge.
fn climb() -> String {
    through(&from(&solution(KEY), "as uruk"), "expect uruk above 10")
}

/// Everything up to Uruk's drop: he's on the ledge over the high end.
fn on_the_ledge() -> String {
    upto(&solution(KEY), "tap DJ")
}

/// Everything up to the seesaw swinging back to rest after the gate opens.
fn gate_opened() -> String {
    through(&solution(KEY), "expect seesaw left")
}

/// A hop from the hall floor towards the gate step (the solution's Andead/Otto/Felyna move).
const HOP: &str = "walk_to 16\ntap J\nwait 4\npress R\nuntil past 16.7 within 30\nrelease\n\
                   until grounded within 60\nexpect above 18.5\ntap J\npress R\n\
                   until grounded within 60\nrelease\nexpect above 17\n";

/// `who` jumps from the hall floor onto the seesaw's high end, tipping it.
fn floor_drop(who: &str) -> String {
    format!("as {who}\nwalk_to 16\ntap J\npress R\nuntil seesaw right within 60\nrelease\n")
}

/// Jimothy never gets up out of the bottom of the pocket.
fn not_launched(src: &str) {
    let (w, ok) = attempt(KEY, &format!("{src}until jimothy above 16 within 150\n"));
    assert!(!ok, "Jimothy flew up the pocket");
    assert!(w.bodies[JIMOTHY].alive && !w.gate_open("door"));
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
    assert_eq!(signs, ["KETTLEBELLS ARE NOT TOYS. SEESAWS ARE NOT KETTLEBELLS."]);
    assert_eq!(d.hints.len(), 3);
}

// --- Anti-solutions ----------------------------------------------------------------------------

#[test]
fn andead_dropping_from_the_floor_is_too_low() {
    // The heaviest hero, but he can't get any higher than the floor.
    not_launched(&format!("{}{}", jimothy_on(), floor_drop("andead")));
}

#[test]
fn uruk_dropping_from_the_floor_is_too_low() {
    // The drop counts from where he last stood: jumping onto the high end adds nothing.
    not_launched(&format!("{}{}", jimothy_on(), floor_drop("uruk")));
}

#[test]
fn felyna_doesnt_fit_through_the_vent() {
    for form in ["", "tap 3\nexpect felyna panther\n"] {
        let (w, ok) = attempt(KEY, &format!("as felyna\n{form}press L\nuntil felyna before 15 within 400\n"));
        assert!(!ok, "Felyna got through the vent");
        assert!(w.bodies[FELYNA].x >= tiles(15) + px(16));
    }
}

#[test]
fn felyna_on_the_low_end_is_too_heavy_to_fly_up_to_the_mousehole() {
    // Even put there by hand: 140 lb against Uruk's 260 lb barely lifts her.
    let src = format!("{}{}{}walk_to 17\n", upto(&solution(KEY), "as felyna"), brace(), climb());
    let mut w = play(KEY, &src);
    let b = &mut w.bodies[FELYNA];
    b.x = tiles(14) + (tiles(1) - px(b.w)) / 2;
    b.y = tiles(20) - px(b.h);
    b.vx = 0;
    b.vy = 0;
    idle(&mut w, 10);
    assert!(w.bodies[FELYNA].grounded && w.bodies[FELYNA].bottom() == tiles(20));
    let mut input = [Some(Buttons::NONE); 4];
    input[URUK] = Some(Buttons::DOWN | Buttons::JUMP);
    w.step(&input);
    let mut peak = w.bodies[FELYNA].bottom();
    for _ in 0..120 {
        idle(&mut w, 1);
        peak = peak.min(w.bodies[FELYNA].bottom());
    }
    assert_eq!(whey_sim::seesaw::low_left(&w), Some(false), "it tipped");
    assert!(peak < tiles(20) - px(32), "she was launched");
    assert!(peak > tiles(20) - px(100), "too high: {}", (tiles(20) - peak) / px(1));
}

#[test]
fn uruk_cant_throw_jimothy_into_the_mousehole() {
    // The mousehole opens off the top of a closed shaft over the low end: no arc gets in.
    for power in 1..=3 {
        let src = format!(
            "as felyna\nwalk_to 20\ntap I\npress L\nuntil jimothy before 17.5 within 200\nrelease\n\
             as uruk\nwalk_to 18\nface left\ntap I\nexpect carrying\npower {power}\ntap I\nwait 120\n"
        );
        let w = play(KEY, &src);
        let j = &w.bodies[JIMOTHY];
        assert!(j.alive && j.x >= tiles(15), "power {power}: Jimothy got past the wall");
        assert!(!w.gate_open("door"));
    }
}

#[test]
fn clippy_cant_work_the_switch() {
    // Clippy flies (and his tether slips in a tunnel this tight), but the switch takes weight.
    let src = "as otto\nwalk_to 16\ntap 3\nexpect clippy alive\npress D\nuntil clippy below 18.8 within 120\n\
               release\npress L\nuntil clippy before 14.2 within 120\nrelease\npress U\n\
               until clippy above 11.3 within 200\nrelease\npress L\n";
    let (w, _) = attempt(KEY, &format!("{src}until clippy before 3.2 within 300\nrelease\ntap I\nwait 60\n"));
    assert!(w.bodies[CLIPPY].alive);
    assert!(!w.gate_open("door"), "Clippy opened the gate");
}

// --- Leave one out -----------------------------------------------------------------------------

#[test]
fn without_felyna_nobody_gets_to_the_switch() {
    // Uruk's drop is perfect, but there's nobody on the low end to launch.
    let src = format!(
        "bench felyna\n{}{}{}walk_to 17\ntap DJ\nuntil seesaw right within 90\nwait 120\n",
        upto(&solution(KEY), "as felyna"),
        brace(),
        climb()
    );
    let w = play(KEY, &src);
    assert!(!w.gate_open("door"));
}

#[test]
fn without_andead_uruk_cant_reach_the_ledge() {
    let src = format!("bench andead\n{}as uruk\nwalk_to 16.5\npress J\nuntil uruk apex within 60\n", jimothy_on());
    let w = play(KEY, &src);
    assert!(w.bodies[URUK].bottom() > tiles(10) + px(64), "nowhere near the ledge");
    // So his best drop is from the floor.
    not_launched(&format!("bench andead\n{}{}", jimothy_on(), floor_drop("uruk")));
}

#[test]
fn without_uruk_nobody_drops_hard_enough() {
    not_launched(&format!("bench uruk\n{}{}", jimothy_on(), floor_drop("andead")));
}

#[test]
fn without_otto_andead_cant_get_through_the_gate() {
    // Unfrozen, the high end tips under him the moment he lands on it.
    let src = format!("bench otto\n{}as andead\ntap 1\n{HOP}", from(&gate_opened(), "as felyna"));
    let (w, ok) = attempt(KEY, &src);
    assert!(!ok && !w.cleared);
    assert!(w.gate_open("door"));
    assert!(w.bodies[ANDEAD].x < tiles(18), "Andead got through");
}

// --- Recovery ----------------------------------------------------------------------------------

#[test]
fn a_launch_that_misses_rolls_back_and_goes_again() {
    // Nobody steers Jimothy into the mousehole: he falls back down, and once Uruk steps off, the
    // kettlebell swings the seesaw back with Jimothy on the low end.
    let miss = format!(
        "{}tap DJ\nuntil seesaw right within 90\nwait 120\nexpect gate door closed\n\
         walk_to 20\nuntil seesaw left within 30\nexpect jimothy at 14 19\n",
        on_the_ledge()
    );
    let src = format!("{miss}{}walk_to 17\n{}", climb(), from(&solution(KEY), "tap DJ"));
    assert_clears_and_keeps_refills(KEY, &src);
}

#[test]
fn a_drop_from_the_floor_rolls_back_too() {
    let botch = format!("{}{}walk_to 20\nuntil seesaw left within 30\n", jimothy_on(), floor_drop("uruk"));
    let src = format!("{botch}as felyna\nexpect jimothy at 14 19\n{}", from(&solution(KEY), "as andead"));
    assert_clears_and_keeps_refills(KEY, &src);
}

#[test]
fn freezing_the_seesaw_tilted_is_undone_for_free() {
    // Otto freezes it while Uruk still holds the low end down: it stays tilted, its high end over
    // the vent. Recasting unfreezes it (free), it swings back, and Otto recharges and refreezes.
    let sol = solution(KEY);
    let early = format!(
        "{}as otto\nwalk_to 16\ncast freeze seesaw\nexpect seesaw frozen\n\
         as uruk\nwalk_to 20\nwait 30\nexpect seesaw right\n\
         as otto\nexpect otto pips 0\ncast freeze seesaw\nexpect not seesaw frozen\n\
         until seesaw left within 10\nexpect otto pips 0\nwalk_to 29\nexpect otto pips 1\n",
        upto(&gate_opened(), "off the low end")
    );
    let src = format!("{early}walk_to 16\n{}", from(&sol, "cast freeze seesaw"));
    assert_clears_and_keeps_refills(KEY, &src);
}
