//! 2-4 · The Swarm: fifty rats pour out of a drain when anyone walks into the middle of the
//! room, and move as one slow mass after whoever runs (Otto, who always runs). Uruk parks Andead
//! by the door with HERE first (his charge would scatter them back down the drain), Felyna eats
//! and stands under the chain with her back to the drain, and Otto walks up to the rats: he
//! bolts, they follow him into her Sleeping Gas and nap in a heap. Andead climbs the heap and
//! braces, and Uruk super-jumps off his back to the stiff chain that drops the exit ladder.

mod common;

use common::*;
use whey_sim::Kind;
use whey_sim::body::FIRST_ENTITY;
use whey_sim::room::EntityDef;
use whey_sim::script;
use whey_sim::swarm::{SwarmAi, SwarmState};
use whey_sim::world::World;

const KEY: &str = "15_swarm";

/// Uruk walks Andead to the door and tells him to stay there.
const PARK: &str = "as uruk\nwalk_to 2\ntap 2\nuntil andead still within 240\nexpect andead before 4\n";

/// Felyna, fed, takes her spot under the chain; the rats pour out.
const FELYNA_IN: &str =
    "as felyna\nwalk_to 14\nexpect felyna pips 1\nwalk_to 17\nuntil enemy 0 awake within 120\nface left\n";

/// Otto walks up to the rats until he bolts.
const BAIT: &str = "as otto\npress R\nuntil otto fleeing within 600\nrelease\n";

/// Sleeping Gas hangs for six seconds; while it does, nothing wakes them for long.
const GAS_CLEARS: &str = "wait 360\n";

/// Up onto the heap under the chain, from its left.
const ONTO_THE_HEAP: &str = "walk_to 19.5 600\npress R\ntap J\nuntil grounded within 90\nrelease\nwalk_to 22\n";

fn swarm(w: &World) -> usize {
    (FIRST_ENTITY..w.bodies.len()).find(|&j| matches!(w.bodies[j].kind, Kind::Swarm(_))).expect("no swarm")
}

fn ai(w: &World) -> &SwarmAi {
    match &w.bodies[swarm(w)].kind {
        Kind::Swarm(ai) => ai,
        _ => unreachable!(),
    }
}

fn down_the_drain(w: &World) -> bool {
    ai(w).state == SwarmState::Drain && !w.bodies[swarm(w)].alive
}

/// Where a script stops ("" if it ran to the end).
fn stops(src: &str) -> String {
    match script::run(&def(KEY), src).2 {
        Ok(()) => String::new(),
        Err(e) => e.0,
    }
}

/// Everything up to the sleeping heap under the chain.
fn heap() -> String {
    upto(&solution(KEY), "as andead")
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
    assert_eq!(signs, ["PLEASE DO NOT FEED THE RATS. THERE ARE ENOUGH RATS."]);
    assert_eq!(d.hints.len(), 3);
}

#[test]
fn the_solution_builds_the_heap_under_the_chain() {
    let w = play(KEY, &format!("{}wait 1\n", heap()));
    let s = &w.bodies[swarm(&w)];
    assert!(s.asleep && ai(&w).dozing, "a sleeping heap");
    assert_eq!(s.h, 32, "heap-sized");
    assert!((s.cx() - px_c(22)).abs() <= tiles_px(1), "under the chain: {}", s.cx() / 256);
    assert!(w.heroes.iter().all(|h| !h.downed), "nobody got bitten");
}

fn px_c(tx: i32) -> i32 {
    (tx * 16 + 8) * 256
}

fn tiles_px(n: i32) -> i32 {
    n * 16 * 256
}

// --- The swarm ---------------------------------------------------------------------------------

#[test]
fn they_stay_down_the_drain_until_someone_walks_into_the_middle() {
    let w = play(KEY, "as felyna\nwalk_to 14\nwait 300\n");
    assert!(down_the_drain(&w));
    let w = play(KEY, "as felyna\nwalk_to 16\nuntil enemy 0 awake within 5\n");
    assert!(matches!(ai(&w).state, SwarmState::Pouring(_)));
}

#[test]
fn the_rats_only_chase_a_runner() {
    // Felyna walks right up to them and nobody follows her; Otto does the same and bolts, and
    // fifty rats come after him.
    let still = "as felyna\nwalk_to 17\nuntil enemy 0 awake within 120\nwalk_to 27\nwait 300\n\
                 expect enemy 0 past 29.5\nexpect felyna up\nwalk_to 17\nwait 300\nexpect enemy 0 past 29.5\n";
    play(KEY, still);
    play(KEY, &format!("{still}{BAIT}until enemy 0 before 26 within 300\n"));
}

#[test]
fn they_bite_whoever_they_touch() {
    // Uruk walks into them: fifty bites and he's down.
    let src = format!("{PARK}{FELYNA_IN}as uruk\nwalk_to 29 900\nuntil uruk downed within 120\n");
    let w = play(KEY, &src);
    assert!(!w.bodies[swarm(&w)].asleep);
}

// --- Anti-solutions ----------------------------------------------------------------------------

#[test]
fn andead_left_at_the_door_scatters_them() {
    // Nobody parks Andead: he sees the rats coming, charges and scatters them down the drain
    // before (or right after) the gas, and the heap never stays.
    let s = solution(KEY);
    let lured = from(&upto(&s, "as andead"), "as felyna");
    let src = upto(&lured, "until enemy 0 asleep");
    let src = format!("{src}until andead charging within 300\nuntil not andead charging within 300\n");
    let w = play(KEY, &src);
    assert!(down_the_drain(&w));
    assert!(ai(&w).regroup > 0);
    assert!(!stops(&from(&s, "as felyna")).is_empty(), "the walkthrough without HERE mustn't clear");
}

#[test]
fn they_stay_down_while_andead_is_in_the_middle() {
    // After a scatter they don't come back out under Andead's nose (no endless charge loop).
    let src = "as andead\nwalk_to 20\ntap 1\nas felyna\nwalk_to 17\nwait 400\n";
    let w = play(KEY, src);
    assert!(down_the_drain(&w));
    let w = play(KEY, &format!("{src}as andead\ntap 1\nwalk_to 2\nuntil enemy 0 awake within 400\n"));
    assert_eq!(w.heroes[1].charge, whey_sim::world::Charge::Idle, "too far off to see them");
}

#[test]
fn gassed_at_the_drain_the_heap_is_too_far_from_the_chain() {
    // Without Otto's lure they sit by the drain. Gas them there and the heap's in the wrong
    // place: Uruk's super-jump off Andead on it can't reach the chain.
    let src = format!(
        "{PARK}as felyna\nwalk_to 14\nwalk_to 27\nface left\nuntil enemy 0 awake within 120\ntap 2\n\
         until enemy 0 asleep within 60\n\
         as andead\nwalk_to 27 600\npress R\ntap J\nuntil grounded within 90\nrelease\nwalk_to 30\n\
         tap 1\nexpect andead braced\n\
         as uruk\nwalk_to 27 600\npress R\ntap J\nuntil grounded within 90\nrelease\nwalk_to 30\n\
         expect uruk on andead\npress L\ntap J\nuntil apex within 60\nexpect uruk above 6.5\ntap I\nrelease\n\
         until grounded within 120\n"
    );
    play(KEY, &src);
    assert!(stops(&format!("{src}expect lever chain on\n")).contains("lever chain on"));
}

#[test]
fn back_day_on_the_floor_is_too_short() {
    // No heap: Andead braced on the floor under the chain is a step short.
    let src = "as andead\nwalk_to 22\ntap 1\nexpect andead braced\n\
         as uruk\nwalk_to 21\ntap J\npress R\nwait 6\nrelease\nuntil grounded within 90\nwalk_to 22\n\
         expect uruk on andead\ntap J\nuntil apex within 60\nexpect uruk above 8.5\ntap I\nuntil grounded within 120\n"
        .to_string();
    play(KEY, &src);
    assert!(stops(&format!("{src}expect lever chain on\n")).contains("lever chain on"));
}

#[test]
fn a_toot_wakes_the_heap() {
    // (While the gas still hangs there they nod straight back off.)
    let src = format!("{}{GAS_CLEARS}as felyna\ntap 3\nwait 20\ntap 3\nuntil enemy 0 awake within 5\nwait 1\n", heap());
    let w = play(KEY, &src);
    assert!(!ai(&w).dozing && w.bodies[swarm(&w)].h == 10, "a mass again");
}

#[test]
fn the_beans_are_far_enough_but_a_belch_wakes_the_heap() {
    let src = format!(
        "{}{GAS_CLEARS}as felyna\nwalk_to 14\nexpect felyna pips 1\nwait 30\nexpect enemy 0 asleep\n\
         walk_to 17\nface right\ntap X\nuntil enemy 0 awake within 5\n",
        heap()
    );
    play(KEY, &src);
}

#[test]
fn chalk_doesnt_bother_fifty_rats() {
    let src = format!(
        "{PARK}as uruk\nwalk_to 4\nuntil uruk pips 1 within 30\n{FELYNA_IN}\
         as uruk\nwalk_to 22 900\nface right\ntap X\nwait 60\nexpect enemy 0 awake\nexpect enemy 0 past 29\n"
    );
    let w = play(KEY, &src);
    assert!(w.heroes[0].pips == 0, "the chalk was thrown");
}

// --- Leave one out -----------------------------------------------------------------------------

#[test]
fn without_otto_nobody_runs_and_they_never_leave_the_drain() {
    // Felyna plays bait instead, walking up to them and back: they don't budge.
    let src = format!(
        "bench otto\n{PARK}{FELYNA_IN}walk_to 27\nwait 120\nwalk_to 17\nface left\nwait 300\nexpect enemy 0 past 29.5\n"
    );
    play(KEY, &src);
    let rest = from(&from(&solution(KEY), "as felyna"), "until enemy 0 before");
    assert!(stops(&format!("{src}as felyna\n{}", without(&rest, "as otto"))).contains("enemy 0 before 26"));
}

#[test]
fn without_felyna_nothing_puts_them_to_sleep() {
    let src = format!(
        "bench felyna\n{PARK}as otto\nwalk_to 17\nuntil enemy 0 awake within 120\npress R\n\
         until otto fleeing within 600\nrelease\nuntil enemy 0 asleep within 900\n"
    );
    assert!(stops(&src).contains("enemy 0 asleep"));
}

#[test]
fn without_andead_the_heap_is_too_short_for_uruk() {
    let s = solution(KEY);
    let src = format!(
        "bench andead\n{}as uruk\n{ONTO_THE_HEAP}tap J\nuntil apex within 60\ntap I\nuntil grounded within 120\n",
        from(&heap(), "as felyna")
    );
    play(KEY, &src);
    assert!(stops(&format!("{src}expect lever chain on\n")).contains("lever chain on"));
    assert!(!stops(&format!("bench andead\n{s}")).is_empty());
}

#[test]
fn without_uruk_nobody_reaches_the_chain() {
    // Andead parks himself and climbs the heap; he can't jump to the chain, and Felyna can't pull
    // a stiff one.
    let src = format!(
        "bench uruk\nas andead\nwalk_to 2\ntap 1\n{}as andead\ntap 1\n{ONTO_THE_HEAP}tap J\nuntil apex within 60\ntap I\n\
         until grounded within 120\n",
        from(&heap(), "as felyna")
    );
    play(KEY, &src);
    assert!(stops(&format!("{src}expect lever chain on\n")).contains("lever chain on"));
}

// --- Recovery ----------------------------------------------------------------------------------

#[test]
fn they_drain_back_when_the_middle_empties_and_come_out_again() {
    let s = solution(KEY);
    let src = format!("{PARK}{FELYNA_IN}walk_to 12\nuntil not enemy 0 awake within 200\n");
    let w = play(KEY, &src);
    assert!(down_the_drain(&w));
    assert_clears_and_keeps_refills(KEY, &format!("{src}{}", from(&s, "as felyna")));
}

#[test]
fn a_missed_gas_then_a_spot_and_a_second_lure() {
    // Felyna never gasses: they bite her on the way past and follow Otto to the door, where
    // Andead scatters them. Uruk eats, spots Felyna, re-parks Andead, and they lure again.
    let s = solution(KEY);
    let botch = format!(
        "{}{FELYNA_IN}{BAIT}until felyna downed within 600\nuntil andead charging within 600\n\
         until not andead charging within 300\n",
        upto(&s, "as felyna")
    );
    let w = play(KEY, &botch);
    assert!(down_the_drain(&w));
    let fix = "as uruk\nwalk_to 4\nuntil uruk pips 1 within 30\nwalk_to 16 900\ntap 1\nexpect felyna up\n\
               walk_to 2 900\ntap 2\nuntil andead still within 600\nexpect andead before 4\n\
               as felyna\nwalk_to 17\nface left\nuntil enemy 0 awake within 400\n";
    assert_clears_and_keeps_refills(KEY, &format!("{botch}{fix}{}", from(&s, "as otto")));
}

#[test]
fn a_scatter_then_park_andead_and_lure_again() {
    let s = solution(KEY);
    let botch = format!(
        "{}until andead charging within 300\nuntil not andead charging within 300\n",
        upto(&from(&s, "as felyna"), "until enemy 0 asleep")
    );
    let w = play(KEY, &botch);
    assert!(down_the_drain(&w));
    let fix = "as felyna\nwalk_to 12\nas otto\nwalk_to 12\nas uruk\nwalk_to 2 900\nuntil andead still within 900\n\
               tap 2\nuntil andead still within 240\nexpect andead before 4\n";
    assert_clears_and_keeps_refills(KEY, &format!("{botch}{fix}{}", from(&s, "as felyna")));
}

#[test]
fn a_woken_heap_drains_back_and_they_lure_again() {
    let s = solution(KEY);
    let botch = format!("{}{GAS_CLEARS}as felyna\ntap 3\nwait 20\ntap 3\nuntil enemy 0 awake within 5\n", heap());
    let fix = "as otto\nwalk_to 12\nas felyna\nwalk_to 12\nuntil not enemy 0 awake within 300\n";
    let w = play(KEY, &format!("{botch}{fix}"));
    assert!(down_the_drain(&w));
    assert_clears_and_keeps_refills(KEY, &format!("{botch}{fix}{}", from(&s, "as felyna")));
}

#[test]
fn andead_hauls_a_bitten_uruk_back_to_the_protein_station() {
    // Uruk walks into the swarm and goes down. Andead charges them off him, hauls him home to
    // the Station, and they start over.
    let s = solution(KEY);
    let botch = format!("{PARK}{FELYNA_IN}as uruk\nwalk_to 29 900\nuntil uruk downed within 120\n");
    let fix = "as andead\npress R\nuntil andead charging within 900\nrelease\nuntil not andead charging within 300\nwalk_to 28.5 300\nface right\n\
               tap I\npress L\nuntil uruk up within 1200\nrelease\n";
    let w = play(KEY, &format!("{botch}{fix}"));
    assert!(w.bodies[0].cx() < px_c(6));
    assert_clears_and_keeps_refills(KEY, &format!("{botch}{fix}{s}"));
}
