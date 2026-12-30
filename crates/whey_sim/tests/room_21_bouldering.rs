//! 4-1. The dark wall, the frozen rock, and both settings of the belay.
mod common;
use common::*;
use whey_sim::body::{Kind, PETE};
use whey_sim::fixed::{px, tiles};
use whey_sim::heroes::{ANDEAD, FELYNA, OTTO, URUK};
use whey_sim::{Buttons, World};

const KEY: &str = "21_bouldering";
const ROCK: &str = "as otto                    # a stepping stone";
const JUMP: &str = "as uruk                    # two jumps";
const ANCHOR: &str = "as andead                  # belay";
const CRANK: &str = "as uruk                    # up together";
const LAST: &str = "as andead                  # last one";
const DECK: i32 = tiles(6);
const FLOOR: i32 = tiles(20);

#[test]
fn solution_includes_both_trips_and_one_sign() {
    let src = solution(KEY);
    assert_clears_and_keeps_refills(KEY, &src);
    let mut w = play(KEY, &upto(&src, LAST));
    idle(&mut w, 2);
    assert_eq!(w.signs.len(), 1);
    assert_eq!(def(KEY).hints.len(), 3);
    assert!(w.lights_on);
    assert_eq!(w.bodies[ANDEAD].bottom(), FLOOR);
    assert!(w.belay.as_ref().unwrap().last_trip(&w));
    assert!([URUK, FELYNA, OTTO].iter().all(|&h| w.bodies[h].bottom() == DECK));
}

#[test]
fn the_wall_needs_pete_and_uruk() {
    let dark = play(KEY, "as uruk\nwalk_to 2\nhold U 200");
    assert!(!dark.heroes[URUK].climbing);
    assert_eq!(dark.bodies[URUK].bottom(), FLOOR);
    assert!(dark.lit(tiles(5), tiles(19)), "the outlet is outside the dark");
    let lower = upto(&solution(KEY), "as uruk");
    for who in ["otto", "andead"] {
        let w = play(KEY, &format!("{lower}as {who}\nwalk_to 2\nhold U 200"));
        assert!(w.bodies[..4].iter().all(|b| b.bottom() == FLOOR));
    }
    let mut w = play(KEY, &format!("{lower}as uruk\nwalk_to 2\nhold U 300"));
    assert!(w.heroes[URUK].climbing);
    assert!(w.bodies[URUK].cy() > tiles(12), "the lower glow stops short");
    w.bodies[PETE].alive = false;
    idle(&mut w, 100);
    assert_eq!(w.bodies[URUK].bottom(), FLOOR, "losing the light lets go");
}

#[test]
fn neither_a_jump_off_the_wall_nor_back_day_reaches_the_deck() {
    let w = play(KEY, &format!("{}as uruk\npress R\ntap J\nwait 120", upto(&solution(KEY), ROCK)));
    assert!(!w.lights_on);
    assert_eq!(w.bodies[URUK].bottom(), FLOOR);
    let w = play(
        KEY,
        "as andead\nwalk_to 12\ntap 1\nas uruk\nwalk_to 12\ntap J\nuntil on andead within 90\ntap J\nuntil apex within 90",
    );
    assert!(w.bodies[URUK].bottom() > DECK && w.bodies[URUK].bottom() < tiles(10));
}

#[test]
fn both_chalk_marks_work_even_after_missing_a_pass() {
    let src = solution(KEY).replace("until uruk above 10 within 120", "wait 160");
    for row in ["9", "10"] {
        let miss = format!(
            "until boulder below 14 within 500\nuntil not boulder below 8 within 120\nuntil boulder below {row} within 400"
        );
        let retry = src.replace("until boulder below 9.4 within 400", &miss);
        assert_clears_and_keeps_refills(KEY, &retry);
    }
}

#[test]
fn falling_resets_the_rock_and_otto_can_freeze_it_again() {
    let src = solution(KEY);
    let fall = format!("{}as uruk\npress R\nuntil grounded within 150\nrelease\n", upto(&src, JUMP));
    let w = play(KEY, &fall);
    assert_eq!(w.bodies[URUK].bottom(), FLOOR);
    let b = w.bodies.iter().find(|b| matches!(b.kind, Kind::Boulder(_))).unwrap();
    assert_eq!(b.y, b.spawn.1);
    assert!(!b.frozen && w.heroes[OTTO].frozen.is_none());
    assert_clears_and_keeps_refills(KEY, &format!("{fall}as felyna\ntap 3\n{src}"));
}

#[test]
fn a_light_anchor_or_andead_trying_to_ride_first_wont_work() {
    let src = upto(&solution(KEY), ANCHOR);
    let w = play(
        KEY,
        &format!(
            "{src}as felyna\ntap 3\nwalk_to 15\nas otto\nwalk_to 15\nas andead\nwalk_to 22\ntap 1\nas uruk\ntap I\nwait 140"
        ),
    );
    assert_eq!(w.buttons[0].load, 2900);
    assert!(!w.buttons[0].pressed);
    assert_eq!(w.bodies[ANDEAD].bottom(), FLOOR);
    assert!(!w.lever_on("winch"));
}

#[test]
fn losing_the_anchor_mid_lift_drops_the_passengers_and_they_can_retry() {
    let src = solution(KEY);
    let start = upto(&src, CRANK);
    let drop = "as uruk\ntap I\nwait 35\nexpect otto above 16\nas andead\ntap 1\nwalk_to 12\nwait 120\nexpect lever winch off\n";
    let w = play(KEY, &format!("{start}{drop}"));
    for h in [FELYNA, OTTO] {
        assert_eq!(w.bodies[h].bottom(), FLOOR);
        assert!(!w.heroes[h].downed);
    }
    let retry = format!("{start}{drop}walk_to 15\ntap 1\n{}", from(&src, CRANK));
    assert_clears_and_keeps_refills(KEY, &retry);
}

#[test]
fn only_uruk_can_crank_and_empty_trips_reset() {
    let mut w = play(KEY, &upto(&solution(KEY), ANCHOR));
    let tap = |w: &mut World, h| {
        let mut input = [Some(Buttons::NONE); 4];
        input[h] = Some(Buttons::INTERACT);
        w.step(&input);
        idle(w, 2);
    };
    tap(&mut w, URUK);
    assert!(!w.lever_on("winch"));
    for (h, x, y) in [(ANDEAD, 15, FLOOR), (OTTO, 22, FLOOR), (FELYNA, 18, DECK)] {
        let b = &mut w.bodies[h];
        b.x = tiles(x) + px(8) - px(b.w) / 2;
        b.y = y - px(b.h);
    }
    idle(&mut w, 2);
    assert!(w.buttons[0].pressed);
    tap(&mut w, FELYNA);
    assert!(!w.lever_on("winch"));
    tap(&mut w, URUK);
    assert!(w.lever_on("winch"));
}

#[test]
fn split_trips_keep_the_anchor_until_both_riders_are_up() {
    let src = solution(KEY);
    let first = format!("{}as uruk\ntap I\nuntil lever winch off within 180\n", upto(&src, "walk_to 23"));
    let w = play(KEY, &first);
    assert_eq!(w.bodies[FELYNA].bottom(), DECK);
    assert_eq!(w.bodies[OTTO].bottom(), FLOOR);
    assert!(!w.belay.as_ref().unwrap().last_trip(&w));
    let second = format!("{first}as otto\nwalk_to 23\n{}", from(&src, CRANK));
    assert_clears_and_keeps_refills(KEY, &second);
}

#[test]
fn riders_stay_in_the_sling_even_when_steering_apart() {
    let mut w = play(KEY, &through(&solution(KEY), "expect lever winch on"));
    let before = [FELYNA, OTTO].map(|h| w.bodies[h].x);
    let mut input = [Some(Buttons::NONE); 4];
    input[FELYNA] = Some(Buttons::LEFT);
    input[OTTO] = Some(Buttons::RIGHT);
    for _ in 0..180 {
        if !w.lever_on("winch") {
            break;
        }
        w.step(&input);
        assert_eq!([FELYNA, OTTO].map(|h| w.bodies[h].x), before);
    }
    assert!(!w.lever_on("winch"));
    assert!(w.belay.as_ref().unwrap().last_trip(&w));
    idle(&mut w, 2);
    assert!([FELYNA, OTTO].iter().all(|&h| w.bodies[h].bottom() == DECK));
}
