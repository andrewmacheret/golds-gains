//! P3 · Rest Day: DOD's sparring cubby. Only the panther fits its cat flaps, only an elf weighs
//! enough for the plate inside, DOD's dummy downs whoever presses it, and only Uruk's Swoll Aura,
//! from the high shelf that Andead's back reaches, gets her up again.

mod common;

use common::*;
use whey_sim::Buttons;
use whey_sim::body::JIMOTHY;
use whey_sim::fixed::*;
use whey_sim::heroes::{ANDEAD, FELYNA, OTTO, URUK};
use whey_sim::world::World;

const KEY: &str = "03_rest_day";
/// Tile columns: the cubby's latch door, its near cat flap, DOD's plate, the exit door up in the
/// passage.
const LATCH: i32 = 18;
const NEAR_FLAP: i32 = 19;
const PLATE: i32 = 24;
const DOOR: i32 = 30;
/// Floor tops (tile rows): the start and the cubby, the passage, the far side.
const START_FLOOR: i32 = 11;
const PASSAGE_FLOOR: i32 = 6;
const FAR_FLOOR: i32 = 20;

fn button(w: &World, id: &str) -> bool {
    w.buttons.iter().find(|b| b.id == id).unwrap_or_else(|| panic!("no button {id}")).pressed
}

fn lever(w: &World, id: &str) -> bool {
    w.levers.iter().find(|l| l.id == id).unwrap_or_else(|| panic!("no lever {id}")).on
}

fn in_cubby(w: &World, h: usize) -> bool {
    let b = &w.bodies[h];
    b.cx() > tiles(NEAR_FLAP) && b.cx() < tiles(PLATE + 1) && b.bottom() > tiles(8) && b.bottom() <= tiles(START_FLOOR)
}

/// Up the ladder and along the passage to tile `x` (through the door and down the chute, if it's
/// open and `x` is past it).
fn up_and_along(who: &str, x: f32) -> String {
    format!(
        "as {who}\nwalk_to 16\npress U\nuntil climbing within 10\nuntil not climbing within 200\nrelease\nwalk_to {x}\nuntil grounded within 120\n"
    )
}

/// The lines from the first one containing `a` through the next one containing `b`.
fn span(src: &str, a: &str, b: &str) -> String {
    let lines: Vec<&str> = src.lines().collect();
    let i = lines.iter().position(|l| l.contains(a)).unwrap_or_else(|| panic!("no {a:?}"));
    let j = i + lines[i..].iter().position(|l| l.contains(b)).unwrap_or_else(|| panic!("no {b:?}"));
    lines[i..=j].join("\n") + "\n"
}

fn hold(w: &mut World, h: usize, b: Buttons, n: u32) {
    for _ in 0..n {
        let mut t = [Some(Buttons::NONE); 4];
        t[h] = Some(b);
        w.step(&t);
    }
}

/// Felyna summons Jimothy (she has to be an elf) and he's dropped at (`x`, `y`) in pixels.
fn jimothy_at(w: &mut World, x: i32, y: i32) {
    hold(w, FELYNA, Buttons::INTERACT, 1);
    hold(w, FELYNA, Buttons::NONE, 5);
    assert!(w.bodies[JIMOTHY].alive, "Jimothy is out");
    let j = &mut w.bodies[JIMOTHY];
    (j.x, j.y, j.vx, j.vy) = (x, y, 0, 0);
}

#[test]
fn solution_clears_and_keeps_refills() {
    assert_clears_and_keeps_refills(KEY, &solution(KEY));
}

// --- Shortcut blockers -------------------------------------------------------------------------

#[test]
fn only_the_panther_fits_a_cat_flap() {
    let src = solution(KEY);
    let open = through(&src, "until gate cubby open");
    // Everybody else (Felyna too, as an elf) walks into the flap and stops there.
    for (who, h) in [("uruk", URUK), ("andead", ANDEAD), ("felyna", FELYNA), ("otto", OTTO)] {
        let w = play(KEY, &format!("{open}as {who}\nwalk_to 15\npress R\nwait 90\nrelease\n"));
        assert_eq!(w.bodies[h].right(), tiles(NEAR_FLAP), "{who} at the flap");
    }
    // Uruk throws Otto at it, flat and jumping, at full power: he bounces off.
    for jump in ["", "tap J\nwait 2\n"] {
        let throw = format!(
            "as otto\nwalk_to 14\nas uruk\nwalk_to 13\nface right\ntap I\nexpect carrying\npower 3\n{jump}tap I\nwait 120\n"
        );
        let w = play(KEY, &format!("{open}{throw}"));
        assert!(w.bodies[OTTO].carried_by.is_none() && !in_cubby(&w, OTTO), "thrown {jump:?}");
    }
    // Jimothy steered at it: no.
    let mut w = play(KEY, &open);
    jimothy_at(&mut w, tiles(NEAR_FLAP) - px(12), tiles(START_FLOOR) - px(20));
    hold(&mut w, FELYNA, Buttons::RIGHT, 40);
    assert_eq!(w.bodies[JIMOTHY].right(), tiles(NEAR_FLAP), "Jimothy at the flap");
}

#[test]
fn the_plate_wants_an_elfs_weight() {
    // The panther (95 lb) stands on it and nothing happens.
    let src = solution(KEY);
    let mut w = play(KEY, &through(&src, "expect gate door closed"));
    idle(&mut w, 60);
    assert!(!button(&w, "p") && !w.gate_open("door") && !w.heroes[FELYNA].downed);
    // Nor for Jimothy (10 lb), dropped right on it.
    let mut w = World::new(&def(KEY));
    jimothy_at(&mut w, tiles(PLATE) + px(3), tiles(START_FLOOR) - px(16));
    idle(&mut w, 30);
    let j = &w.bodies[JIMOTHY];
    assert!(j.alive && j.grounded && j.x < tiles(PLATE + 1) && j.right() > tiles(PLATE), "Jimothy sits on the plate");
    assert!(!button(&w, "p") && !w.gate_open("door"));
}

#[test]
fn only_clippy_gets_at_the_latch() {
    // Everybody jumps at the bars and grabs.
    for (who, h) in [("uruk", URUK), ("andead", ANDEAD), ("felyna", FELYNA), ("otto", OTTO)] {
        let w = play(
            KEY,
            &format!("as {who}\nwalk_to 17\npress R\ntap J\nuntil apex within 40\ntap I\nwait 40\nrelease\n"),
        );
        assert!(w.bodies[h].right() <= tiles(LATCH), "{who}");
        assert!(!lever(&w, "latch") && !w.gate_open("cubby"), "{who}");
    }
    // Jimothy, steered at the bars at the lever's height, doesn't get through either.
    let mut w = World::new(&def(KEY));
    jimothy_at(&mut w, tiles(LATCH) - px(12), tiles(7) + px(2));
    for _ in 0..20 {
        hold(&mut w, FELYNA, Buttons::RIGHT | Buttons::INTERACT, 1);
        assert!(w.bodies[JIMOTHY].right() <= tiles(LATCH), "Jimothy got into the bars");
    }
    assert!(!lever(&w, "latch"));
}

#[test]
fn uruk_cant_reach_the_shelf_without_andeads_back() {
    let src = solution(KEY);
    let down = through(&src, "until gate door open");
    // A standing jump against it, a running jump at it, and a hop off Andead standing up.
    let tries = [
        "walk_to 29.5\npress L\ntap J\nwait 60\nrelease\nuntil grounded within 60\n",
        "walk_to 34\npress L\nwait 20\ntap J\nwait 60\nrelease\nuntil grounded within 60\n",
        "as andead\nwalk_to 29\nas uruk\nwalk_to 31\nface left\ntap J\nwait 8\npress L\nwait 60\nrelease\nuntil grounded within 60\ntap J\nwait 60\nuntil grounded within 60\n",
    ];
    for (k, t) in tries.iter().enumerate() {
        let andead = if k == 2 { up_and_along("andead", 35.0) } else { String::new() };
        let w = play(KEY, &format!("{down}{andead}{}{t}", up_and_along("uruk", 35.0)));
        assert_eq!(w.bodies[URUK].bottom(), tiles(FAR_FLOOR), "try {k}: Uruk's still on the floor");
    }
}

#[test]
fn the_aura_only_reaches_her_from_the_shelf() {
    let src = solution(KEY);
    let down = format!("{}as uruk\nwalk_to 2\nexpect uruk pips 1\n", through(&src, "until gate door open"));
    // Right up against the near flap, on the passage floor above her, at the foot of the shelf
    // and at the top of a jump there: "Nobody needs a spot."
    let near = "walk_to 17\npress R\nwait 40\nrelease\ntap 1\nwait 5\n".to_string();
    let above = format!("{}tap 1\nwait 5\n", up_and_along("uruk", PLATE as f32));
    let below = format!(
        "{}walk_to 29.5\npress L\nwait 20\ntap 1\nwait 5\ntap J\nuntil apex within 40\ntap 1\nwait 5\nrelease\n",
        up_and_along("uruk", 35.0)
    );
    for (what, t) in [("near", near), ("above", above), ("below", below)] {
        let w = play(KEY, &format!("{down}{t}"));
        assert!(w.heroes[FELYNA].downed && w.heroes[URUK].pips == 1, "{what}");
    }
    let w = play(KEY, &format!("{down}walk_to 17\npress R\nwait 40\nrelease\n"));
    assert_eq!(w.bodies[URUK].right(), tiles(NEAR_FLAP), "as close as he gets from the start side");
    let w = play(KEY, &format!("{down}{}", up_and_along("uruk", PLATE as f32)));
    assert_eq!(w.bodies[URUK].bottom(), tiles(PASSAGE_FLOOR), "right above her");
}

#[test]
fn the_door_never_shuts_on_anyone() {
    // Otto's standing in the doorway when Felyna taps out: the door waits for him.
    let src = solution(KEY);
    let s = format!(
        "{}{}as felyna\npress J\nuntil felyna before 10 within 120\nrelease\nexpect felyna downed\nexpect button p up\nwait 30\n",
        through(&src, "until gate door open"),
        up_and_along("otto", DOOR as f32)
    );
    let mut w = play(KEY, &s);
    assert!(w.gate_open("door"), "held open for Otto");
    w = play(KEY, &format!("{s}as otto\nwalk_to 33\nuntil gate door closed within 30\n"));
    assert!(w.bodies[OTTO].x > tiles(DOOR + 1) && w.bodies[OTTO].bottom() == tiles(PASSAGE_FLOOR));
}

// --- Every hero has a job ----------------------------------------------------------------------

#[test]
fn every_hero_is_essential() {
    let src = solution(KEY);
    // No Otto: no Clippy for the latch, so the panther can't get into the cubby.
    let w = play(KEY, "bench otto\nas felyna\nwalk_to 15\ntap 3\nexpect panther\npress R\nwait 120\nrelease\n");
    assert!(w.bodies[FELYNA].right() <= tiles(LATCH) && !w.gate_open("cubby") && !w.gate_open("door"));
    // No Felyna: nobody presses the plate, and the door stays shut.
    let climb = "as uruk\nwalk_to 16\npress U\nuntil climbing within 10\nuntil not climbing within 200\nrelease\npress R\nwait 300\nrelease\n";
    let w = play(KEY, &format!("bench felyna\n{}{climb}", through(&src, "until gate cubby open")));
    assert!(
        !w.gate_open("door")
            && w.bodies[URUK].right() == tiles(DOOR)
            && w.bodies[URUK].bottom() == tiles(PASSAGE_FLOOR)
    );
    // No Andead: Uruk can't get up on the shelf, and from the floor his aura doesn't reach her.
    let no_andead = format!(
        "bench andead\n{}as uruk\nwalk_to 2\n{}walk_to 29.5\npress L\ntap J\nwait 60\nrelease\nuntil grounded within 60\ntap 1\nwait 5\n",
        through(&src, "until gate door open"),
        up_and_along("uruk", 35.0)
    );
    let w = play(KEY, &no_andead);
    assert!(w.bodies[URUK].bottom() == tiles(FAR_FLOOR) && w.heroes[FELYNA].downed && w.heroes[URUK].pips == 1);
    // No Uruk: the others get through, but nobody gets Felyna up again.
    let no_uruk = format!(
        "bench uruk\n{}{}{}wait 600\n",
        through(&src, "until gate door open"),
        up_and_along("otto", 37.5),
        up_and_along("andead", 35.0)
    );
    let w = play(KEY, &no_uruk);
    assert!(w.heroes[FELYNA].downed && !w.cleared);
}

// --- Botches -----------------------------------------------------------------------------------

#[test]
fn a_downed_felyna_can_wait_as_long_as_it_takes() {
    let src = solution(KEY);
    let s = after(&src, "until gate door open", "wait 3000\nexpect felyna downed\nexpect gate door open\n");
    assert_clears_and_keeps_refills(KEY, &s);
}

#[test]
fn getting_up_early_costs_a_trip_round_not_a_restart() {
    // Felyna taps out after Uruk's through, and the door shuts behind him. He drops through the
    // trapdoor back to the start, fills up at the Proffee, spots her there, and they go again.
    let src = solution(KEY);
    let tap_out = "as felyna\npress J\nuntil felyna before 10 within 120\nrelease\nexpect felyna downed\nuntil gate door closed within 60\n";
    let back = "as uruk\nwalk_to 34.5\ntap DJ\nuntil uruk before 10 within 120\nuntil grounded within 60\nwalk_to 2\nexpect uruk pips 1\nwalk_to 8\ntap 1\nuntil felyna up within 10\n";
    let s = format!(
        "{}until grounded within 120\n{tap_out}{back}as felyna\nwalk_to 15\n{}as uruk\n{}",
        through(&src, "# Uruk: through the door"),
        span(&src, "# the panther: the only one", "until gate door open"),
        from(&src, "# (the Proffee would fill him")
    );
    assert_clears_and_keeps_refills(KEY, &s);
}

#[test]
fn a_missed_super_jump_is_tried_again() {
    let src = solution(KEY);
    let miss = "tap J\npress R\nwait 30\nrelease\nuntil grounded within 150\nexpect uruk below 18\n";
    let hop = span(&src, "# hop onto Andead's back", "expect on andead");
    assert_clears_and_keeps_refills(
        KEY,
        &after(&src, "expect on andead", &format!("{miss}walk_to 31\nface left\n{hop}")),
    );
}

#[test]
fn the_cubby_trapdoor_drops_you_back_at_the_start() {
    // Felyna (as an elf: the panther's too wide) drops through the trapdoor in the cubby floor
    // and is back at the start to try again.
    let src = solution(KEY);
    let drop = "walk_to 21\ntap 3\nexpect felyna elf\ntap DJ\nuntil felyna before 10 within 120\nuntil grounded within 60\nwalk_to 15\ntap 3\nexpect felyna panther\n";
    assert_clears_and_keeps_refills(KEY, &after(&src, "expect felyna panther", drop));
}

#[test]
fn a_wasted_battery_is_one_walk_back_to_the_proffee() {
    let src = solution(KEY);
    let waste = "walk_to 15\ntap 3\nwait 10\ntap 3\nexpect otto pips 0\nwalk_to 2\nexpect otto pips 1\n";
    assert_clears_and_keeps_refills(KEY, &after(&src, "expect otto pips 1", waste));
}

#[test]
fn bonked_twice_the_shelf_station_has_another_spot() {
    // Up again (and past the moment's grace after a spot), Felyna fumbles the shift, back to an
    // elf on the plate, and the dummy gets her again. The station's right there on the shelf.
    let src = solution(KEY);
    let again = "as felyna\nwait 70\ntap 3\nexpect felyna panther\ntap 3\nuntil felyna downed within 30\nuntil gate door open within 60\n\
                 as uruk\nexpect uruk pips 0\nwalk_to 27\nexpect uruk pips 1\nwalk_to 26\ntap 1\nuntil felyna up within 10\n";
    assert_clears_and_keeps_refills(KEY, &after(&src, "until felyna up within 10", again));
}
