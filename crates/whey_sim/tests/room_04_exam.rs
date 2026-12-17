//! PB · DOD's Final Exam: three dummies, three questions. #1 hangs by a rope in a sealed shaft
//! (Uruk throws Felyna onto the ledge beside it, and she Fartflames the rope), #2 sits on a pinned
//! rack in a barred cage (only Clippy fits through the bars to pull the pin), and #3 wears a rat
//! costume behind a curtain past an open trapdoor (Uruk's stiff lever closes it, Otto's dart cuts
//! the curtain rope, and Andead charges). The exit opens when all three are answered.

mod common;

use common::*;
use whey_sim::body::{CLIPPY, DummyAi, JIMOTHY};
use whey_sim::fixed::*;
use whey_sim::heroes::{ANDEAD, FELYNA, OTTO, URUK};
use whey_sim::room::{EntityDef, RoomDef};
use whey_sim::world::World;
use whey_sim::{Buttons, Kind, TickInput, script};

const KEY: &str = "04_exam";

fn button(w: &World, id: &str) -> bool {
    w.buttons.iter().find(|b| b.id == id).unwrap_or_else(|| panic!("no button {id}")).pressed
}

fn lever(w: &World, id: &str) -> bool {
    w.levers.iter().find(|l| l.id == id).unwrap_or_else(|| panic!("no lever {id}")).on
}

fn dummy<'a>(w: &'a World, id: &str) -> &'a DummyAi {
    w.bodies
        .iter()
        .find_map(|b| match &b.kind {
            Kind::Dummy(d) if d.id == id => Some(d),
            _ => None,
        })
        .unwrap_or_else(|| panic!("no dummy {id}"))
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

/// Stepping input for one hero.
fn hold(w: &mut World, h: usize, b: Buttons, n: u32) {
    for _ in 0..n {
        let mut t: TickInput = [Some(Buttons::NONE); 4];
        t[h] = Some(b);
        w.step(&t);
    }
}

/// Jump towards `dir` until the hero's centre passes tile `x`, then land.
fn hop(who: &str, dir: char, x: f32) -> String {
    let until = if dir == 'R' { "past" } else { "before" };
    format!("as {who}\ntap J\npress {dir}\nuntil {who} {until} {x} within 60\nrelease\nuntil grounded within 60\n")
}

/// A jump with a Butt Thruster at the top, drifting right.
const THRUST: &str = "face right\npress R\ntap J\nuntil apex within 40\ntap J\nwait 60\nrelease\n";

/// Andead braced just left of the exit room, as a step.
const STEP: &str = "as andead\nwalk_to 28.5\ntap 1\nwait 10\nexpect braced\n";

/// Felyna fills up on beans and Butt-Thrusts off Andead's back onto the ledge.
fn felyna_up_off_andead() -> String {
    format!(
        "{STEP}as felyna\nwalk_to 27\nexpect felyna pips 1\n{}expect felyna on andead\n{THRUST}until grounded within 60\nexpect felyna above 13\n",
        hop("felyna", 'R', 28.3)
    )
}

/// Andead braced out of charging range of the rat (left alone, he follows Uruk).
const OUT_OF_RANGE: &str = "as andead\nwalk_to 22\ntap 1\nwait 10\nexpect braced\n";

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

#[test]
fn solution_clears_and_keeps_refills() {
    assert_clears_and_keeps_refills(KEY, &solution(KEY));
}

// --- Shortcut blockers -------------------------------------------------------------------------

#[test]
fn felyna_cant_bring_any_gas_up_to_the_ledge() {
    // From the floor, a Butt Thruster doesn't make the ledge.
    let src = format!("as felyna\nwalk_to 27\nexpect felyna pips 1\nwalk_to 29\n{THRUST}until grounded within 60\n");
    let w = play(KEY, &src);
    assert_eq!(w.heroes[FELYNA].pips, 0, "she thrusted");
    assert!(w.bodies[FELYNA].bottom() > tiles(13), "she's on the ledge");
    // Off Andead's back it does, but the thruster burns her only Gas: no flame left for the rope.
    let src =
        format!("{}expect felyna pips 0\nas felyna\nwalk_to 36\nface left\ntap 1\nwait 60\n", felyna_up_off_andead());
    let w = play(KEY, &src);
    assert!(dummy(&w, "1").hang.is_some() && !button(&w, "q1"));
}

#[test]
fn the_back_day_lift_still_takes_uruk() {
    // Uruk can carry Felyna (and her Gas) up instead of throwing her: a super jump off Andead's
    // braced back lands them both on the ledge. It's still Uruk's lift.
    let src = format!(
        "{STEP}as felyna\nwalk_to 27\nexpect felyna pips 1\nwalk_to 26\n\
         as uruk\nwalk_to 25\nface right\ntap I\nexpect carrying\n{}expect uruk on andead\n\
         face right\npress R\ntap J\nwait 60\nrelease\nuntil grounded within 60\nexpect uruk above 13\npower 0\ntap I\n\
         until felyna grounded within 60\nas felyna\nwalk_to 36\nface left\ntap 1\nuntil button q1 pressed within 120\n",
        hop("uruk", 'R', 28.3)
    );
    play(KEY, &src);
}

#[test]
fn only_clippy_fits_through_the_bars_to_the_pin() {
    // Everyone else jumps at the pin from under the cage and bumps the bars.
    for who in ["uruk", "andead", "felyna", "otto"] {
        let w =
            play(KEY, &format!("as {who}\nwalk_to 20\ntap J\nuntil apex within 40\ntap I\nuntil grounded within 60\n"));
        assert!(!lever(&w, "pin") && !button(&w, "q2"), "{who}");
    }
    // Jimothy too, and on top of the cage or against its side he can't squeeze through the bars.
    let mut w = World::new(&def(KEY));
    hold(&mut w, FELYNA, Buttons::INTERACT, 1);
    hold(&mut w, FELYNA, Buttons::NONE, 5);
    assert!(w.bodies[JIMOTHY].alive, "Jimothy is out");
    for _ in 0..4 {
        hold(&mut w, FELYNA, Buttons::JUMP, 1);
        hold(&mut w, FELYNA, Buttons::NONE, 15);
        hold(&mut w, FELYNA, Buttons::INTERACT, 1);
        hold(&mut w, FELYNA, Buttons::NONE, 30);
    }
    let inside = |w: &World| {
        let j = &w.bodies[JIMOTHY];
        j.right() > tiles(20) && j.x < tiles(24) && j.bottom() > tiles(9) && j.y < tiles(14)
    };
    w.bodies[JIMOTHY].x = tiles(21);
    w.bodies[JIMOTHY].y = tiles(8) - px(w.bodies[JIMOTHY].h);
    for b in [Buttons::DOWN, Buttons::LEFT, Buttons::RIGHT, Buttons::INTERACT] {
        for _ in 0..30 {
            hold(&mut w, FELYNA, b, 1);
            assert!(!inside(&w), "Jimothy got into the cage");
        }
    }
    w.bodies[JIMOTHY].x = tiles(19) - px(w.bodies[JIMOTHY].w) - px(1);
    w.bodies[JIMOTHY].y = tiles(13);
    for _ in 0..30 {
        hold(&mut w, FELYNA, Buttons::RIGHT, 1);
        assert!(!inside(&w), "Jimothy got into the cage");
    }
    assert!(!lever(&w, "pin") && !button(&w, "q2"));
}

#[test]
fn clippy_weighs_nothing_on_the_answer_plates() {
    // Thrown onto the ledge with a charge, Otto sends Clippy through the bars and down the shaft to
    // dummy #1's plate: it doesn't budge. (The plate is sealed in: nobody else gets near it.)
    let src = "as otto\nwalk_to 25\nexpect otto pips 1\nwalk_to 29\n\
               as uruk\nwalk_to 28\nface right\ntap I\nexpect carrying\npower 3\ntap J\nwait 2\ntap I\n\
               until otto grounded within 120\nexpect otto above 13\n\
               as otto\nwalk_to 36\npress R\nwait 30\nrelease\nexpect otto before 37\n\
               tap 3\npress D\nuntil clippy below 12 within 60\nrelease\npress R\nuntil clippy past 38 within 60\nrelease\npress D\nuntil clippy below 17.5 within 120\nrelease\n\
               tap I\nwait 30\n";
    let w = play(KEY, src);
    assert!(w.bodies[CLIPPY].alive && w.bodies[CLIPPY].cx() > tiles(38));
    assert!(!button(&w, "q1") && dummy(&w, "1").hang.is_some());
}

#[test]
fn andead_wont_charge_while_the_curtain_hangs() {
    let src = solution(KEY);
    let closed = through(&src, "expect gate trapdoor open");
    let w = play(
        KEY,
        &format!("{closed}as andead\nwalk_to 5\nwait 120\nexpect not andead charging\nexpect gate curtain closed\n"),
    );
    assert!(!dummy(&w, "3").down && !w.gate_open("door"));
    assert!(w.bodies[ANDEAD].x >= tiles(5), "through the curtain");
}

#[test]
fn only_a_dart_cuts_the_curtain_rope() {
    let src = solution(KEY);
    let closed = through(&src, "expect gate trapdoor open");
    // A jumping belch from the trapdoor and Clippy's hand both reach the rope (a button taking any
    // hit presses), but it only cuts on a blade.
    let belch = "as felyna\nwalk_to 27\nexpect felyna pips 1\nwalk_to 6\nface left\ntap J\nuntil apex within 40\ntap X\nwait 30\nexpect felyna pips 0\n";
    let hand = "as otto\nwalk_to 25\nexpect otto pips 1\nwalk_to 7\ntap 3\npress U\nuntil clippy above 15.5 within 60\nrelease\n\
                press L\nuntil clippy before 4.5 within 60\nrelease\ntap I\nwait 10\n";
    for (what, tail) in [("belch", belch), ("hand", hand)] {
        let s = format!("{closed}{tail}");
        let w = play(KEY, &s);
        assert!(!button(&w, "rope") && !w.gate_open("curtain"), "{what}");
        assert!(button(&run(&any_hit("rope"), &s), "rope"), "the {what} did reach it");
    }
    // The rope sits in a notch too small for a thrown hero. Jimothy fits: Uruk lobs him in, and
    // he just sits there.
    let throw = "as felyna\nwalk_to 6\nface right\ntap I\nwait 5\npress R\nuntil jimothy past 9 within 120\nrelease\nwait 5\n\
                 as uruk\nwalk_to 10\nface left\ntap I\nexpect carrying\npower 2\ntap I\nwait 60\n";
    let w = play(KEY, &format!("{closed}{throw}"));
    let j = &w.bodies[JIMOTHY];
    assert!(j.alive && j.x < tiles(5) && j.bottom() <= tiles(16), "Jimothy isn't in the notch");
    assert!(!button(&w, "rope") && !w.gate_open("curtain"));
}

#[test]
fn only_uruk_moves_the_stiff_trapdoor_lever() {
    // Andead can't get up to it, and with no Rage anywhere he can't SMASH either.
    let mut tries = String::from("as andead\n");
    for x in [12, 13, 14, 15] {
        tries +=
            &format!("walk_to {x}\ntap J\nuntil apex within 40\ntap I\nuntil grounded within 60\ntap X\nwait 10\n");
    }
    // Felyna thrusts up onto the perch, and Clippy flies to it: both too weak.
    tries += "as felyna\nwalk_to 27\nexpect felyna pips 1\nwalk_to 16\nface left\npress L\ntap J\nuntil apex within 40\ntap J\nwait 40\nrelease\n\
              until grounded within 60\nexpect felyna above 14.5\nwalk_to 13\ntap I\nwait 10\nwalk_to 16\n";
    tries += "as otto\nwalk_to 25\nexpect otto pips 1\nwalk_to 15\ntap 3\npress U\nuntil clippy above 14.3 within 60\nrelease\n\
              press L\nuntil clippy before 13.2 within 60\nrelease\ntap I\nwait 10\n";
    let w = play(KEY, &tries);
    assert!(!lever(&w, "trap") && !w.gate_open("trapdoor"));
}

#[test]
fn the_exit_stays_shut_until_all_three_are_answered() {
    let src = solution(KEY);
    let (w, ok) = attempt(KEY, &format!("{}as uruk\nwalk_to 31.5\n", upto(&src, "# Question 3")));
    assert!(!ok && !w.gate_open("door") && w.bodies[URUK].right() <= tiles(30));
    assert!(button(&w, "q1") && button(&w, "q2"));
}

// --- Every hero has a job ----------------------------------------------------------------------

#[test]
fn without_uruk_nothing_burns_and_the_trapdoor_stays_open() {
    // Felyna gets onto the ledge off Andead with no Gas left; Andead can't reach the stiff lever;
    // and when Otto cuts the curtain, Andead charges into the pit.
    let mut s = format!("bench uruk\n{}", felyna_up_off_andead());
    s += "as felyna\nwalk_to 36\nface left\ntap 1\nwait 60\nwalk_to 29\n";
    s += "as andead\ntap 1\nwait 10\nwalk_to 13\ntap J\nuntil apex within 40\ntap I\nuntil grounded within 60\nwalk_to 14\n";
    s += "as otto\nwalk_to 17\nface left\ntap X\nuntil gate curtain open within 60\nuntil andead charging within 120\n\
          until gate curtain closed within 300\nexpect andead past 16\n";
    let w = play(KEY, &s);
    assert!(!button(&w, "q1") && dummy(&w, "1").hang.is_some());
    assert!(!lever(&w, "trap") && !dummy(&w, "3").down && !w.gate_open("door"));
}

#[test]
fn without_andead_the_rat_never_goes_down() {
    // Everything else gets done, but a Fartflame and a thrown Otto only dent the costume.
    let src = solution(KEY);
    let mut s = format!("bench andead\n{}", through(&src, "expect gate trapdoor open"));
    s += "as otto\nwalk_to 17\nface left\ntap X\nuntil gate curtain open within 60\n";
    s += "as felyna\nwalk_to 27\nexpect felyna pips 1\nwalk_to 4\nface right\ntap 1\nwait 30\nexpect felyna pips 0\nwalk_to 12\n";
    let w = play(KEY, &s);
    assert!(button(&w, "q1") && button(&w, "q2") && w.gate_open("curtain"));
    assert!(!dummy(&w, "3").down && !w.gate_open("door"));
}

#[test]
fn without_felyna_dummy_one_stays_hung() {
    // Uruk throws Otto onto the ledge instead, but the rope is out of a dart's reach (and no dart
    // cuts a hanging rope). The rest of the exam goes fine; the door doesn't open.
    let src = solution(KEY);
    let otto = "as otto\nwalk_to 25\nwalk_to 29\n\
                as uruk\nwalk_to 28\nface right\ntap I\nexpect carrying\npower 3\ntap J\nwait 2\ntap I\n\
                until otto grounded within 120\nexpect otto above 13\n\
                as otto\nwalk_to 36\nface right\ntap X\nwait 60\n";
    let rest = strip_hero(&from(&src, "# Question 2"), "felyna");
    let (w, ok) = attempt(KEY, &format!("bench felyna\n{otto}{rest}"));
    assert!(!ok, "cleared without Felyna");
    assert!(button(&w, "q2") && dummy(&w, "3").down);
    assert!(!button(&w, "q1") && dummy(&w, "1").hang.is_some() && !w.gate_open("door"));
}

#[test]
fn without_otto_the_pin_and_the_curtain_stay_put() {
    // Jimothy can't get at the pin, and the curtain rope only cuts on a dart.
    let src = solution(KEY);
    let mut s = format!("bench otto\n{}", upto(&src, "# Question 2"));
    s += &from(&upto(&src, "as andead"), "# Question 3");
    s += "as felyna\nwalk_to 20\ntap I\nwait 5\ntap J\nwait 10\ntap I\nwait 40\ntap 3\nwait 5\n";
    s += "walk_to 27\nexpect felyna pips 1\nwalk_to 6\nface left\ntap J\nuntil apex within 40\ntap X\nwait 30\n";
    s += "as andead\nwalk_to 14\nwait 60\n";
    let w = play(KEY, &s);
    assert!(button(&w, "q1") && w.gate_open("trapdoor"));
    assert!(!lever(&w, "pin") && !button(&w, "q2"));
    assert!(!button(&w, "rope") && !w.gate_open("curtain") && !dummy(&w, "3").down && !w.gate_open("door"));
}

// --- Botches -----------------------------------------------------------------------------------

#[test]
fn cutting_the_curtain_with_the_trapdoor_open_just_sends_andead_back() {
    // The bible's botch: Andead charges straight into the pit and comes back unhurt at the start,
    // and the curtain falls back down. Close the trapdoor and cut it again.
    let src = solution(KEY);
    let botch = "as andead\nwalk_to 14\ntap 1\nwait 10\nexpect braced\nas otto\nwalk_to 17\nface left\ntap X\nuntil gate curtain open within 60\n\
                 until andead charging within 120\nuntil gate curtain closed within 300\nexpect andead past 16\nexpect not button rope pressed\n";
    let s = format!("{}{botch}{}", upto(&src, "# Question 3"), from(&src, "# Question 3"));
    let w = play(KEY, &format!("{}{botch}", upto(&src, "# Question 3")));
    assert!(!w.heroes[ANDEAD].downed && !dummy(&w, "3").down);
    assert_clears_and_keeps_refills(KEY, &s);
}

#[test]
fn a_fartflame_the_wrong_way_round_is_one_trip_back_to_the_beans() {
    let src = solution(KEY);
    let botch =
        "as felyna\nwalk_to 36\nface right\ntap 1\nwait 30\nexpect felyna pips 0\nexpect button q1 up\nwalk_to 29\n";
    let s = format!("{}{botch}{}", through(&src, "expect felyna above 13"), from(&src, "# Question 1"));
    assert_clears_and_keeps_refills(KEY, &s);
}

#[test]
fn a_short_throw_just_lands_felyna_on_the_floor() {
    let src = solution(KEY);
    let botch = "power 1\ntap I\nuntil felyna grounded within 120\nexpect felyna below 14\n";
    let s = format!("{}{botch}{}", upto(&src, "power 3"), from(&src, "# Question 1"));
    assert_clears_and_keeps_refills(KEY, &s);
}

#[test]
fn dismissing_clippy_early_is_one_trip_to_the_outlet() {
    let src = solution(KEY);
    let botch = "wait 10\ntap 3\nexpect otto pips 0\nwalk_to 25\nexpect otto pips 1\nwalk_to 20\n";
    let s = format!("{}{botch}{}", through(&src, "# Clippy"), from(&src, "# Clippy"));
    assert_clears_and_keeps_refills(KEY, &s);
}

#[test]
fn cutting_first_and_running_from_the_rat_is_fine() {
    // Otto cuts the curtain while Andead is out of range, walks up to the "rat" and bolts back
    // across the trapdoor (Uruk closed it), and stops once he's clear. Then Andead walks in.
    let src = solution(KEY);
    let mut s = format!("{}{OUT_OF_RANGE}", upto(&src, "# Question 3"));
    s += &through(&from(&src, "# Question 3"), "expect gate trapdoor open");
    s += "as otto\nwalk_to 17\nface left\ntap X\nuntil gate curtain open within 60\nwait 60\nexpect not andead charging\n\
          press L\nuntil otto fleeing within 300\nrelease\nuntil not otto fleeing within 120\nexpect otto past 6.5\nwalk_to 17\n\
          as andead\ntap 1\npress L\nuntil andead charging within 120\nrelease\nuntil not andead charging within 200\n";
    s += &from(&src, "expect gate door open");
    assert_clears_and_keeps_refills(KEY, &s);
}

#[test]
fn otto_cornered_by_the_rat_waits_for_the_trapdoor() {
    // With the curtain cut and the trapdoor open, Otto backs away from the rat to the edge of the
    // pit and freezes there. Uruk closing the trapdoor lets him run.
    let src = solution(KEY);
    let mut s = format!("{}{OUT_OF_RANGE}", upto(&src, "# Question 3"));
    s += "as uruk\nwalk_to 15.5\npress L\ntap J\nuntil grounded within 60\nrelease\nwalk_to 13\n";
    s += "as otto\nwalk_to 17\nface left\ntap X\nuntil gate curtain open within 60\nwalk_to 13\n";
    let mut w = play(KEY, &s);
    assert!(!w.gate_open("trapdoor") && w.gate_open("curtain"));
    w.bodies[OTTO].x = tiles(3);
    w.bodies[OTTO].y = tiles(19) - px(w.bodies[OTTO].h);
    idle(&mut w, 60);
    assert!(w.heroes[OTTO].fleeing, "Otto isn't running");
    assert!(w.bodies[OTTO].right() <= tiles(5) && w.bodies[OTTO].bottom() == tiles(19), "Otto fell in");
    hold(&mut w, URUK, Buttons::INTERACT, 1);
    assert!(w.gate_open("trapdoor"));
    idle(&mut w, 120);
    assert!(!w.heroes[OTTO].fleeing && w.bodies[OTTO].x > tiles(6), "Otto's still cornered");
}

#[test]
fn caught_behind_the_curtain_you_step_on_the_plate_and_walk_out() {
    // Say Otto ends up in the rat's nook as the curtain falls back (thrown in, just as Andead
    // charges into the pit). He bolts from the rat onto the nook's plate, the curtain lifts, and
    // he runs out over the closed trapdoor; it falls again behind him. Nobody else can get in to
    // stand on that plate.
    let src = solution(KEY);
    let mut s = format!("{}{OUT_OF_RANGE}", upto(&src, "# Question 3"));
    s += &through(&from(&src, "# Question 3"), "expect gate trapdoor open");
    let mut w = play(KEY, &s);
    assert!(!w.gate_open("curtain") && !button(&w, "nook"));
    w.bodies[OTTO].x = tiles(2);
    w.bodies[OTTO].y = tiles(19) - px(w.bodies[OTTO].h);
    let mut lifted = false;
    for _ in 0..180 {
        idle(&mut w, 1);
        lifted |= w.gate_open("curtain");
    }
    assert!(lifted, "the curtain never lifted");
    assert!(!w.heroes[OTTO].fleeing && w.bodies[OTTO].x > tiles(6), "Otto's still behind the curtain");
    assert!(!w.gate_open("curtain") && !dummy(&w, "3").down);
}

#[test]
fn falling_in_the_pit_just_sends_you_back_to_the_start() {
    let src = solution(KEY);
    let fall = "as otto\nwalk_to 11\npress L\nwait 90\nrelease\nexpect otto past 16\n";
    assert_clears_and_keeps_refills(KEY, &format!("{fall}{src}"));
}
