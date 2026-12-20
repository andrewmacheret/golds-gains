//! 2-1 · Lights Out: pitch dark until the breaker's back on, and only Sweet Pete gives light.
//! Felyna crawls Pete up to the locker-room mirror so Andead can see the skeleton rat pressed
//! against it: he charges straight through the glass and knocks it into a bone pile. Otto
//! charges up at the outlet past it and sends Clippy through the pipe grate to turn the shower
//! valve, washing the salt off the step and the top ledge. Pete lights the lower holds, Uruk
//! climbs to the step, Pete crosses the washed step to light the top holds, and Uruk climbs
//! the rest of the way and pulls the stiff breaker. Lights on, exit door open.

mod common;

use common::*;
use whey_sim::Buttons;
use whey_sim::body::{CLIPPY, FIRST_ENTITY, PETE};
use whey_sim::heroes::{ANDEAD, FELYNA, OTTO, URUK};
use whey_sim::room::EntityDef;
use whey_sim::tiles::Tile;
use whey_sim::world::World;

const KEY: &str = "12_lights_out";
const RAT: usize = FIRST_ENTITY;

const VALVE: &str = "as otto                    # through";
const SHOWER: &str = "as felyna                  # Pete into the shower";
const STEP: &str = "as uruk                    # up the lit holds";
const ACROSS: &str = "as felyna                  # Pete across";
const TOP: &str = "as uruk                    # to the top";

/// Pete into the shower and up the lower pillar, stopped just short of its corner (any higher and
/// he crawls over onto the salt).
const PETE_TO_THE_CORNER: &str = "as felyna\nwalk_to 26\ntap DI\npress R\nuntil pete past 32 within 600\nwait 6\nrelease\n\
                                  press U\nuntil pete above 12 within 300\nwait 9\nrelease\nexpect pete alive\n";

/// Uruk, on the step, climbs the top holds as far as they're lit and jumps for the ledge.
const FOR_THE_LEDGE: &str = "as uruk\npress U\nuntil uruk climbing within 30\nwait 200\npress R\ntap J\nwait 10\nrelease\n\
                             until uruk grounded within 120\n";

/// The rat section: lit through the glass, charged, a bone pile.
fn rat() -> String {
    upto(&solution(KEY), VALVE)
}

fn between(src: &str, a: &str, b: &str) -> String {
    upto(&from(src, a), b)
}

fn mirror_intact(w: &World) -> bool {
    (14..20).all(|ty| w.grid.get(13, ty) == Tile::Mirror)
}

/// One tick with only `hero` at the controls.
fn step_as(w: &mut World, hero: usize, b: Buttons) {
    let mut t = [None; 4];
    t[hero] = Some(b);
    w.step(&t);
}

fn walk(w: &mut World, hero: usize, tx: i32) {
    let x = (tx * 16 + 8) * 256;
    for _ in 0..1200 {
        let d = x - w.bodies[hero].cx();
        if d.abs() < 2 * 256 {
            break;
        }
        step_as(w, hero, if d > 0 { Buttons::RIGHT } else { Buttons::LEFT });
    }
    for _ in 0..20 {
        step_as(w, hero, Buttons::NONE);
    }
}

/// Felyna summons Pete and crawls him right until Andead has charged the rat flat again.
fn light_it_up(w: &mut World) {
    step_as(w, FELYNA, Buttons::DOWN | Buttons::INTERACT);
    step_as(w, FELYNA, Buttons::NONE);
    assert!(w.bodies[PETE].alive);
    for _ in 0..600 {
        if w.bodies[RAT].asleep {
            break;
        }
        step_as(w, FELYNA, Buttons::RIGHT);
    }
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
    assert_eq!(signs, ["SHOWERS ARE NOT A SALT FLAT. STOP TAKING THE SALT."]);
    assert_eq!(d.hints.len(), 3);
}

#[test]
fn the_charge_breaks_the_mirror_and_the_bone_pile_stays_down() {
    let w = play(KEY, &rat());
    assert!((14..20).all(|ty| w.grid.get(13, ty) == Tile::Empty), "the whole mirror's gone");
    assert!(w.bodies[RAT].asleep && w.bodies[RAT].is_skeleton());
    // Nothing in the room makes noise (no beans, no Rage), so it stays a bone pile.
    let w = play(KEY, &solution(KEY));
    assert!(w.bodies[RAT].asleep && w.cleared);
}

// ---- Shortcut blockers ----

#[test]
fn unlit_holds_cant_be_grabbed() {
    let s = format!(
        "{}as uruk\nwalk_to 32\npress U\ntap J\nwait 60\nexpect not uruk climbing\nrelease\nexpect uruk below 18\n",
        upto(&solution(KEY), SHOWER)
    );
    play(KEY, &s);
}

#[test]
fn only_clippys_hand_turns_the_valve() {
    // Andead (who'd smash it) and Uruk can't reach the valve box: only Clippy fits through the
    // grate.
    let mut s = rat();
    for h in ["andead", "uruk"] {
        s += &format!("as {h}\nwalk_to 25\ntap J\nwait 6\ntap I\nuntil {h} grounded within 60\nwait 10\n");
    }
    s += "expect not gate salt_step open\nexpect not gate salt_ledge open\n";
    play(KEY, &s);
}

#[test]
fn pete_shrivels_on_the_step_salt_before_the_valve() {
    let s = format!("{}{PETE_TO_THE_CORNER}press R\nuntil not pete alive within 60\nrelease\n", rat());
    let w = play(KEY, &s);
    assert!(!w.heroes[FELYNA].downed, "unharmed");
}

#[test]
fn pete_at_the_lower_corner_cant_light_the_way_to_the_ledge() {
    // Before the valve the best Pete can do is the corner of the step, and from there his glow
    // stops well short of the top of the holds: Uruk's last jump falls back to the step.
    let s = format!("{}{PETE_TO_THE_CORNER}{}{FOR_THE_LEDGE}", rat(), between(&solution(KEY), STEP, ACROSS));
    let w = play(KEY, &s);
    assert!(w.bodies[URUK].bottom() > 64 * 256, "not on the ledge");
    assert!(!w.lever_on("breaker"));
}

// ---- Everyone's needed ----

#[test]
fn without_felyna_andead_never_sees_the_rat() {
    let s = "bench felyna\nas otto\nwalk_to 11\nuntil enemy 0 before 14 within 300\nwait 300\nexpect enemy 0 awake\n\
             press R\nwait 60\nrelease\nexpect otto before 13\nexpect andead before 8\n";
    let w = play(KEY, s);
    assert!(mirror_intact(&w));
}

#[test]
fn without_andead_the_mirror_holds() {
    // Pete lights the rat, but nobody else gets through the glass: Uruk's chalk stops at it.
    let s = "bench andead\nas felyna\nwalk_to 11\nuntil enemy 0 before 14 within 300\ntap DI\npress R\nwait 60\nrelease\n\
             as uruk\nwalk_to 4\nexpect uruk pips 1\nwalk_to 10\nface right\ntap X\nwait 60\nexpect enemy 0 awake\n\
             as otto\npress R\nwait 120\nrelease\nexpect otto before 13\n";
    let w = play(KEY, s);
    assert!(mirror_intact(&w));
}

#[test]
fn without_otto_the_salt_stays_and_the_top_holds_stay_dark() {
    let s =
        format!("bench otto\n{}{PETE_TO_THE_CORNER}{}{FOR_THE_LEDGE}", rat(), between(&solution(KEY), STEP, ACROSS));
    let w = play(KEY, &s);
    assert!(!w.gate_open("salt_step") && w.bodies[URUK].bottom() > 64 * 256 && !w.lever_on("breaker"));
}

#[test]
fn without_uruk_nobody_pulls_the_breaker() {
    // Andead can't climb holds, and Pete can crawl right up to the breaker, but it's stiff.
    let src = solution(KEY);
    let s = format!(
        "bench uruk\n{}as andead\nwalk_to 32\npress U\ntap J\nwait 30\nexpect not andead climbing\nrelease\n\
         {}press U\nuntil pete above 4 within 300\nwait 12\nrelease\npress R\nuntil pete past 35.5 within 120\nrelease\n\
         tap I\nwait 10\nexpect pete alive\n",
        upto(&src, STEP),
        between(&src, ACROSS, TOP)
    );
    let w = play(KEY, &s);
    assert!(!w.lever_on("breaker") && !w.gate_open("exit_door"));
}

// ---- If it goes wrong ----

#[test]
fn a_salted_pete_just_reappears() {
    let botch = format!("{PETE_TO_THE_CORNER}press R\nuntil not pete alive within 60\nrelease\n");
    assert_clears_and_keeps_refills(KEY, &format!("{}{botch}{}", rat(), from(&solution(KEY), VALVE)));
}

#[test]
fn a_reassembled_skeleton_is_charged_again() {
    // Nothing here makes a noise, but if the bone pile ever pulls itself together, Pete lights
    // it and Andead flattens it again.
    let mut w = play(KEY, &rat());
    w.noise(w.bodies[RAT].cx(), w.bodies[RAT].cy(), 4);
    assert!(!w.bodies[RAT].asleep, "rattle rattle");
    light_it_up(&mut w);
    assert!(w.bodies[RAT].asleep, "a bone pile again");
}

#[test]
fn a_bitten_hero_is_spotted_back_up_with_protein_from_the_station() {
    // The bone pile pulls itself together right next to Otto and bites him; Pete lights it,
    // Andead flattens it again, and Uruk fetches Protein from the Station and spots Otto.
    let mut w = play(KEY, &format!("{}as otto\nwalk_to 18\n", rat()));
    w.noise(w.bodies[RAT].cx(), w.bodies[RAT].cy(), 4);
    for _ in 0..300 {
        if w.heroes[OTTO].downed {
            break;
        }
        step_as(&mut w, OTTO, Buttons::NONE);
    }
    assert!(w.heroes[OTTO].downed, "bitten");
    light_it_up(&mut w);
    assert!(w.bodies[RAT].asleep && !w.heroes[ANDEAD].downed);
    walk(&mut w, URUK, 4);
    assert_eq!(w.heroes[URUK].pips, 1);
    walk(&mut w, URUK, 17);
    step_as(&mut w, URUK, Buttons::A1);
    step_as(&mut w, URUK, Buttons::NONE);
    assert!(!w.heroes[OTTO].downed, "FEEL THE SWOLL");
    assert!(!w.bodies[CLIPPY].alive);
}
