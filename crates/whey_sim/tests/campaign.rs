//! Cross-room contracts for the second half of the campaign.
mod common;
use common::*;
use std::collections::{HashMap, VecDeque};
use whey_sim::ability::Ability;
use whey_sim::challenge::*;
use whey_sim::heroes::{ANDEAD, FELYNA, URUK};
use whey_sim::{Buttons, World, ability, body::JIMOTHY, fixed::tiles, heroes, script, world::Ev};

#[test]
fn benching_any_hero_breaks_each_solution() {
    let mut checked = 0;
    let mut shortcuts = vec![];
    for path in whey_sim::room_files(&whey_sim::assets_dir()) {
        let key = path.file_stem().unwrap().to_str().unwrap();
        let Some(22..=36) = ability::room_number(key) else { continue };
        let d = def(key);
        let (frames, _) = script::compile(&d, &solution(key)).unwrap();
        for h in 0..4 {
            let mut w = World::new(&d);
            w.bench(h);
            for mut input in frames.iter().copied() {
                input[h] = None;
                w.step(&input);
            }
            if w.challenge.as_ref().unwrap().solved {
                shortcuts.push((key.to_owned(), h));
            }
            checked += 1;
        }
    }
    assert_eq!(checked, 60);
    assert!(shortcuts.is_empty(), "{shortcuts:?}");
}

#[test]
fn only_one_freeze_saves_both_loads_and_the_bridge() {
    let good: Vec<_> = [0, 2, 4, 8].into_iter().filter(|&ice| web_fire(ice) == 7).collect();
    assert_eq!(good, [8]);
    let key = "23_web_design";
    let fire = through(&solution(key), "tap 1");
    let mut w = play(key, &without(&fire, "cast freeze"));
    assert!(matches!(w.challenge.as_ref().unwrap().puzzle, Puzzle::Web { burnt: 31, .. }));
    idle(&mut w, 125);
    assert!(matches!(w.challenge.unwrap().puzzle, Puzzle::Web { burnt: 0, regrow: 0, .. }));
}

#[test]
fn one_consistent_door_even_if_you_dont_assume_the_snakes_lie() {
    let mut answers = vec![];
    for door in 0..3 {
        for mask in 0..8 {
            let truth = [1, 2, 4].map(|bit| mask & bit != 0);
            if statements(door, truth) == truth {
                answers.push((door, truth));
            }
        }
    }
    assert_eq!(answers, [(1, [false; 3])]);
    let key = "24_all_liars";
    let wrong = solution(key).replace("as uruk\nwalk_to 18\ntap I", "as uruk\nwalk_to 9\ntap I");
    let w = play(key, &upto(&wrong, "expect solved"));
    assert!(matches!(w.challenge.unwrap().puzzle, Puzzle::Liars { heard: 7, pit: 1.. }));
}

#[test]
fn step_class_has_one_shortest_routine() {
    let mut queue = VecDeque::from([CLASS_START]);
    let mut seen = HashMap::from([(CLASS_START, (0, 1_u64))]);
    while let Some(state) = queue.pop_front() {
        let (depth, ways) = seen[&state];
        for h in 0..4 {
            for dir in [-1, 1] {
                let Some(next) = class_move(state, h, dir) else { continue };
                let entry = seen.entry(next).or_insert_with(|| {
                    queue.push_back(next);
                    (depth + 1, 0)
                });
                if entry.0 == depth + 1 {
                    entry.1 += ways;
                }
            }
        }
    }
    assert_eq!(seen[&CLASS_GOAL], (14, 1));
    let w = play("26_step_class", "as uruk\nwalk_to 7\nas andead\nface right\ntap J\nwait 90\nas uruk\ntap I");
    assert!(matches!(w.challenge.unwrap().puzzle, Puzzle::Class { bells: CLASS_START, .. }));
}

#[test]
fn the_belt_cant_move_a_braced_teammate() {
    let mut w = World::new(&def("25_hydra_shawn"));
    assert!(!heroes::can_lift(&w, URUK, ANDEAD));
    w.known = ability::known_in("26_step_class");
    assert!(heroes::can_lift(&w, URUK, ANDEAD));
    w.heroes[ANDEAD].braced = true;
    assert!(!heroes::can_lift(&w, URUK, ANDEAD));
}

fn swap(w: &mut World) {
    let mut input = [Some(Buttons::NONE); 4];
    input[FELYNA] = Some(Buttons::A2);
    w.step(&input);
}
#[test]
fn telefart_needs_room_costs_gas_and_makes_noise_at_both_ends() {
    let key = "31_keycard";
    let mut w = play(key, &upto(&solution(key), "tap 2"));
    let from = w.bodies[FELYNA].cx();
    let to = w.bodies[JIMOTHY].cx();
    let gas = w.heroes[FELYNA].pips;
    assert!(to > from + tiles(10));
    let mut failed = w.clone();
    failed.bodies[JIMOTHY].grounded = false;
    swap(&mut failed);
    assert_eq!(failed.heroes[FELYNA].pips, gas);
    assert!(failed.heroes[FELYNA].familiar);
    let mut tight = w.clone();
    tight.grid.set(31, 11, whey_sim::tiles::Tile::Solid);
    swap(&mut tight);
    assert_eq!(tight.heroes[FELYNA].pips, gas);
    assert_eq!(tight.bodies[FELYNA].cx(), from);
    assert!(!ability::known_in("30_rybak").has(Ability::Telefart));
    swap(&mut w);
    assert_eq!(w.heroes[FELYNA].pips, gas - 1);
    assert!(!w.heroes[FELYNA].familiar);
    assert_eq!(w.bodies[JIMOTHY].cx(), from);
    assert_eq!(w.bodies[FELYNA].cx(), to);
    assert_eq!(w.events.iter().filter(|e| matches!(e.kind, Ev::Noise(7))).count(), 2);
}

#[test]
fn an_unshielded_dish_goes_back_to_its_station() {
    let key = "30_rybak";
    let first = upto(&solution(key), "# Plate up from station 15");
    let (w, _) = attempt(key, &without(&first, "cast bubble"));
    assert!(matches!(w.challenge.unwrap().puzzle, Puzzle::Kitchen { served: [false, false, false], .. }));
}

#[test]
fn the_finale_requires_the_hammer_and_four_silver() {
    let key = "36_mil";
    let d = def(key);
    let (frames, w) = script::compile(&d, &solution(key)).unwrap();
    assert!(w.cleared);
    assert_eq!(w.silver, 0);
    for hammer in [false, true] {
        let mut w = World::new(&d);
        if hammer {
            w.silver = 3;
        } else {
            w.known = ability::known_in("35_dod");
        }
        for input in &frames {
            w.step(input);
        }
        assert!(!w.cleared);
        let Puzzle::Mil { stage, gold, .. } = w.challenge.unwrap().puzzle else { unreachable!() };
        assert!(!gold);
        assert_eq!(stage, if hammer { 9 } else { 7 });
    }
}

#[test]
fn a_missed_burn_regrows_the_row_then_the_same_setup_works() {
    let k = "25_hydra_shawn";
    let src = solution(k);
    let mut w = play(k, &through(&src, "wait 165"));
    idle(&mut w, 500);
    assert!(matches!(w.challenge.unwrap().puzzle, Puzzle::Hydra { row: 0, cut: 0, extra: 1.., .. }));
    let retry = after(
        &src,
        "wait 165",
        "wait 500\nas andead\nwalk_to 12\ntap 1\nas felyna\ntap 3\nas uruk\ntap 2\nas felyna\ntap 3\nwait 165\n",
    );
    assert_clears_and_keeps_refills(k, &retry);
}

#[test]
fn a_bad_fetch_sends_the_card_back_for_another_dive() {
    let k = "27_hot_yoga";
    let src = through(&solution(k), "wait 200");
    let w = play(k, &without(&src, "tap 3"));
    assert!(matches!(w.challenge.unwrap().puzzle, Puzzle::Yoga { card: Card::Pool }));
}

#[test]
fn the_tv_needs_wrestling_and_both_pets() {
    let k = "28_couch_potato";
    let src = upto(&solution(k), "until solved");
    for wrong in [src.replace("tap I 3", "tap I 2"), src.replacen("tap I\nas otto", "wait 1\nas otto", 1)] {
        let (mut w, _) = attempt(k, &wrong);
        idle(&mut w, 240);
        assert!(!w.challenge.unwrap().solved);
    }
}

#[test]
fn a_tripped_camera_returns_the_card_and_the_elf() {
    let k = "31_keycard";
    let src = through(&solution(k), "tap 2");
    let w = play(k, &from(&src, "as otto"));
    assert!(matches!(w.challenge.unwrap().puzzle, Puzzle::Keycard { card: Key::Chet, alarm: 1.., .. }));
    assert_eq!(w.bodies[FELYNA].bottom(), tiles(20));
}

#[test]
fn a_missed_alarm_restores_the_mirror_and_releases_the_party() {
    let k = "34_panic_button";
    let mut w = play(k, &through(&solution(k), "wait 130"));
    idle(&mut w, 520);
    assert!(matches!(w.challenge.unwrap().puzzle, Puzzle::Panic { alarm: 0, pressed: false, broken: false, .. }));
    assert_eq!(w.grid.get(24, 19), whey_sim::tiles::Tile::Mirror);
    assert!((0..4).all(|i| (tiles(10)..tiles(24)).contains(&w.bodies[i].cx())));
}

#[test]
fn the_clock_can_expire_without_losing_the_shields() {
    let k = "35_dod";
    let src = after(&solution(k), "wait 45", "wait 1810\n");
    assert_clears_and_keeps_refills(k, &src);
}
