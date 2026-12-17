//! P1 · Check-In: Flo's buzzer behind bars, the forklift's heavy lever, the jammed revolving door
//! and the 4-tile step up into the Members' Lounge. One job per hero, and no hazards.

mod common;

use common::*;
use whey_sim::body::JIMOTHY;
use whey_sim::fixed::*;
use whey_sim::heroes::{ANDEAD, FELYNA, OTTO, URUK};
use whey_sim::room::{EntityDef, RoomDef};
use whey_sim::world::World;
use whey_sim::{Buttons, TickInput, script};

const KEY: &str = "01_check_in";

fn button(w: &World, id: &str) -> bool {
    w.buttons.iter().find(|b| b.id == id).unwrap_or_else(|| panic!("no button {id}")).pressed
}

fn lever(w: &World, id: &str) -> bool {
    w.levers.iter().find(|l| l.id == id).unwrap_or_else(|| panic!("no lever {id}")).on
}

/// The room with one target button taking any hit: the control for "only X presses it".
fn any_hit(id: &str) -> RoomDef {
    let mut d = def(KEY);
    for e in &mut d.entities {
        if let EntityDef::Button { id: b, only, .. } = e
            && b == id
        {
            *only = None;
        }
    }
    d
}

fn run(d: &RoomDef, src: &str) -> World {
    let (_, w, res) = script::run(d, src);
    res.unwrap_or_else(|e| panic!("{}", e.0));
    w
}

/// Jump towards `dir` until the hero's centre passes tile `x`, then land.
fn hop(who: &str, dir: char, x: f32) -> String {
    let until = if dir == 'R' { "past" } else { "before" };
    format!("as {who}\ntap J\npress {dir}\nuntil {who} {until} {x} within 60\nrelease\nuntil grounded within 60\n")
}

/// A running jump at the lounge step from the landing below it.
fn try_the_step(who: &str) -> String {
    format!("as {who}\nwalk_to 30\nface right\npress R\ntap J\nwait 50\nrelease\nuntil grounded within 60\n")
}

/// Stepping input for one hero.
fn hold(w: &mut World, h: usize, b: Buttons, n: u32) {
    for _ in 0..n {
        let mut t: TickInput = [Some(Buttons::NONE); 4];
        t[h] = Some(b);
        w.step(&t);
    }
}

#[test]
fn solution_clears_and_keeps_refills() {
    assert_clears_and_keeps_refills(KEY, &solution(KEY));
}

// --- Shortcut blockers -------------------------------------------------------------------------

#[test]
fn a_belch_doesnt_ring_flos_buzzer() {
    // Felyna's jumping belch reaches the buzzer through the bars (a gust button there would spin),
    // but the buzzer only answers to a hand.
    let src = solution(KEY);
    let belch =
        upto(&src, "walk_to 12") + "as felyna\nwalk_to 12\nface right\ntap J\nuntil apex within 40\ntap X\nwait 30\n";
    let w = play(KEY, &belch);
    assert_eq!(w.heroes[FELYNA].pips, 0, "she belched");
    assert!(!button(&w, "buzzer") && !w.gate_open("shutter"));
    assert!(button(&run(&any_hit("buzzer"), &belch), "buzzer"), "the belch did reach it");
}

#[test]
fn the_bars_stop_jimothy_and_he_has_no_hand_for_the_buzzer() {
    let mut w = World::new(&def(KEY));
    // Felyna summons Jimothy and steers him at the bars, at the buzzer's height.
    hold(&mut w, FELYNA, Buttons::INTERACT, 1);
    hold(&mut w, FELYNA, Buttons::NONE, 5);
    assert!(w.bodies[JIMOTHY].alive, "Jimothy is out");
    let bars = tiles(13);
    w.bodies[JIMOTHY].x = bars - px(w.bodies[JIMOTHY].w) - px(1);
    w.bodies[JIMOTHY].y = tiles(14) + px(2);
    for _ in 0..12 {
        hold(&mut w, FELYNA, Buttons::RIGHT, 1);
        assert!(w.bodies[JIMOTHY].right() <= bars, "Jimothy got into the bars");
    }
    // Even dropped right onto the buzzer, his paws can't press it.
    w.bodies[JIMOTHY].x = tiles(14) + px(3);
    w.bodies[JIMOTHY].y = tiles(15) - px(w.bodies[JIMOTHY].h);
    w.bodies[JIMOTHY].vx = 0;
    w.bodies[JIMOTHY].vy = 0;
    hold(&mut w, FELYNA, Buttons::NONE, 5);
    hold(&mut w, FELYNA, Buttons::INTERACT, 1);
    hold(&mut w, FELYNA, Buttons::NONE, 5);
    assert!(!button(&w, "buzzer") && !w.gate_open("shutter"));
}

#[test]
fn only_smash_moves_the_forklift_lever() {
    let src = solution(KEY);
    let open = through(&src, "until gate shutter open");
    // Uruk pulls, Clippy pulls, Andead pulls: nothing.
    let tries = "as uruk\nwalk_to 16\ntap I\nwait 10\nwalk_to 14\n\
                 as otto\nwalk_to 8\nwalk_to 14\ntap 3\npress R\nuntil clippy past 16 within 120\nrelease\ntap I\nwait 10\ntap 3\n\
                 as andead\nwalk_to 16\ntap I\nwait 10\n";
    let w = play(KEY, &format!("{}{tries}", without(&without(&open, "walk_to 9"), "expect andead pips 1")));
    assert!(!lever(&w, "forklift") && !w.gate_open("pallet"));
    // And Andead can't jump the gap: he lands in the pit and is back at the start.
    let w = play(
        KEY,
        &format!("{open}as andead\nwalk_to 15\npress R\nuntil past 18 within 60\ntap J\nwait 120\nrelease\n"),
    );
    assert!(w.bodies[ANDEAD].cx() < tiles(10), "Andead is back at the start");
}

#[test]
fn the_revolving_door_only_turns_in_a_gust() {
    let src = solution(KEY);
    let bridge = through(&src, "until gate pallet open");
    // Otto's dart and Uruk throwing Otto both hit the jam (any other button would press), and
    // Andead SMASHes the door: it stays jammed.
    let dart = "as otto\nwalk_to 8\nwalk_to 25\nface right\ntap X\nwait 60\n";
    let throw =
        "as otto\nwalk_to 25\nas uruk\nwalk_to 24\nface right\ntap I\nexpect carrying\npower 2\ntap I\nwait 60\n";
    for (what, tail) in [("dart", dart), ("throw", throw)] {
        let w = play(KEY, &format!("{bridge}{tail}"));
        assert!(!button(&w, "jam") && !w.gate_open("revdoor"), "{what}");
        assert!(button(&run(&any_hit("jam"), &format!("{bridge}{tail}")), "jam"), "the {what} did hit it");
    }
    let smash = "as andead\nwalk_to 9\nwalk_to 28\nface right\ntap X\nwait 40\n";
    let w = play(KEY, &format!("{bridge}{smash}"));
    assert!(!w.gate_open("revdoor"));
}

#[test]
fn nobody_but_uruk_makes_the_step() {
    let src = solution(KEY);
    let door = through(&src, "until gate revdoor open");
    // From the floor, at a run.
    for who in ["andead", "felyna", "otto"] {
        let w = play(KEY, &format!("{door}{}expect {who} below 14.5\n", try_the_step(who)));
        assert!(!w.gate_open("ladder"));
    }
    let w = play(
        KEY,
        &format!(
            "{door}as felyna\ntap 3\nwait 30\nexpect panther\n{}expect felyna below 14.5\n",
            try_the_step("felyna")
        ),
    );
    assert!(!w.gate_open("ladder"));
    // Off Andead's back, right against the step.
    let brace = "as andead\nwalk_to 32\ntap 1\nwait 10\nexpect braced\n";
    for who in ["felyna", "otto"] {
        let up = format!(
            "{door}{brace}as {who}\nwalk_to 30\n{}expect {who} on andead\nface right\npress R\ntap J\nwait 50\nrelease\nwait 30\nexpect {who} below 14.5\n",
            hop(who, 'R', 31.5)
        );
        play(KEY, &up);
    }
    // But Uruk does, from a standstill.
    play(
        KEY,
        &format!("{door}as uruk\nwalk_to 32\nface right\ntap J\npress R\nwait 40\nrelease\nexpect uruk above 14\n"),
    );
}

#[test]
fn only_uruk_has_the_muscle_for_the_ladder_lever() {
    // Felyna's Butt Thruster (or an Uruk throw) gets her up there, but the lever is rusted stiff.
    let src = solution(KEY);
    let door = through(&src, "until gate revdoor open");
    let up = format!(
        "{door}as felyna\nwalk_to 8\nexpect felyna pips 1\nwalk_to 30\nface right\npress R\ntap J\nuntil apex within 40\ntap J\nwait 60\nrelease\n\
         expect felyna above 14\nwalk_to 35\ntap I\nwait 10\n"
    );
    let w = play(KEY, &up);
    assert!(!lever(&w, "lounge") && !w.gate_open("ladder"));
}

#[test]
fn the_walls_go_all_the_way_up() {
    // A full-power jump-throw at the shutter, or at the revolving door, bounces Otto back.
    let src = solution(KEY);
    let throw = |at: f32| {
        format!("as uruk\nwalk_to {at}\nface right\ntap I\nexpect carrying\npower 3\ntap J\nwait 2\ntap I\nwait 120\n")
    };
    let w = play(KEY, &format!("as otto\nwalk_to 11\nface left\n{}", throw(10.0)));
    assert!(w.bodies[OTTO].right() <= tiles(13), "over the shutter");
    let bridge = through(&src, "until gate pallet open");
    let w = play(KEY, &format!("{bridge}as otto\nwalk_to 27\nface left\n{}", throw(26.0)));
    assert!(w.bodies[OTTO].right() <= tiles(29), "over the revolving door");
    assert!(!w.gate_open("revdoor"));
}

// --- Every hero has a job ----------------------------------------------------------------------

#[test]
fn every_hero_is_essential() {
    let src = solution(KEY);
    // No Otto: nobody rings Flo's buzzer, and the shutter stays down.
    let (w, ok) = attempt(KEY, &format!("bench otto\n{}as andead\nwalk_to 15\n", upto(&src, "as otto")));
    assert!(!ok && !w.gate_open("shutter") && w.bodies[ANDEAD].right() <= tiles(13));
    // No Andead: no pallet, and Uruk can't jump six tiles of gap (he ends up back at the start).
    let shutter = through(&src, "until gate shutter open");
    let no_andead = format!(
        "bench andead\n{}as uruk\nwalk_to 15\npress R\nuntil past 18 within 60\ntap J\nwait 120\nrelease\n",
        without(&without(&shutter, "walk_to 9"), "expect andead pips 1")
    );
    let w = play(KEY, &no_andead);
    assert!(!w.gate_open("pallet") && w.bodies[URUK].cx() < tiles(10));
    // No Felyna: the revolving door stays jammed.
    let no_felyna = strip_hero(&through(&src, "until gate pallet open"), "felyna");
    let no_felyna = format!("bench felyna\n{no_felyna}as uruk\nwalk_to 30\n");
    let (w, ok) = attempt(KEY, &no_felyna);
    assert!(!ok && !w.gate_open("revdoor") && w.bodies[URUK].right() <= tiles(29));
    // No Uruk: nobody pulls the stiff lever, so no ladder for Andead.
    let no_uruk = format!(
        "bench uruk\n{}as andead\nwalk_to 32\npress U\nwait 30\nrelease\n",
        through(&src, "until gate revdoor open")
    );
    let w = play(KEY, &no_uruk);
    assert!(!w.gate_open("ladder") && !w.heroes[ANDEAD].climbing && w.bodies[ANDEAD].bottom() == tiles(19));
}

/// The script minus every `as <who>` section.
fn strip_hero(src: &str, who: &str) -> String {
    let mut out = String::new();
    let mut mine = false;
    for l in src.lines() {
        if let Some(h) = l.trim().strip_prefix("as ") {
            mine = h.split_whitespace().next() == Some(who);
        }
        if !mine {
            out += l;
            out += "\n";
        }
    }
    out
}

// --- Botches -----------------------------------------------------------------------------------

#[test]
fn a_wasted_belch_or_battery_is_one_walk_back_to_the_cola() {
    let src = solution(KEY);
    // Otto dismisses Clippy before he rings: the battery's gone, so back to the cola.
    let otto = "as otto\nwalk_to 12\ntap 3\nwait 10\ntap 3\nexpect otto pips 0\nwalk_to 8\nexpect otto pips 1\n";
    // Felyna belches at nothing: back to the cola too.
    let felyna = "as felyna\nwalk_to 11\nface right\ntap X\nexpect felyna pips 0\nwalk_to 8\nexpect felyna pips 1\n";
    let s = after(&src, "expect andead pips 1", &format!("{otto}{felyna}"));
    assert_clears_and_keeps_refills(KEY, &s);
}

#[test]
fn a_second_smash_cant_take_the_pallet_back() {
    // SMASH toggles the lever back off, but the pallet's already down in the gap.
    let src = solution(KEY);
    let again = "walk_to 9\nexpect andead pips 1\nwalk_to 15\nface right\ntap X\nwait 40\nexpect lever forklift off\nexpect gate pallet open\n";
    assert_clears_and_keeps_refills(KEY, &after(&src, "until gate pallet open", again));
}

#[test]
fn falling_in_the_gap_just_sends_you_back_to_the_start() {
    let src = solution(KEY);
    let fall = "as felyna\nwalk_to 17\npress R\nuntil past 19 within 60\nrelease\nwait 120\nexpect felyna before 8\n";
    let s = after(&src, "until gate shutter open", fall);
    assert_clears_and_keeps_refills(KEY, &s);
}
