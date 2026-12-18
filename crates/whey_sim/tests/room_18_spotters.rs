//! 3-2 · Spotters: three globold spotters beam a chain, A → B → C → T-Bone, and nothing being
//! spotted can be knocked out. Otto darts A through the cage bars, Uruk climbs to the loft and
//! chalks B, Felyna slips through the cat flap and belches C into the pit, and with nobody
//! spotting him Andead charges T-Bone off the ladder. Noise wakes a spotter, an awake spotter
//! wakes its buddy, and the refills are close: it's never a restart.

mod common;

use common::*;
use whey_sim::enemies;
use whey_sim::heroes::{ANDEAD, OTTO};
use whey_sim::room::EntityDef;
use whey_sim::script;
use whey_sim::spotters;
use whey_sim::world::{Charge, World};

const KEY: &str = "18_spotters";

const OTTO_DARTS: &str = "as otto                    # under the cage";
const URUK_CLIMBS: &str = "as uruk                    # up the holds";
const CHALK: &str = "# Chalk Bullet";
const B_DOWN: &str = "until enemy 1 asleep";
const C_DOWN: &str = "until enemy 2 asleep";
const T_DOWN: &str = "until enemy 3 asleep";

fn id(w: &World, name: &str) -> usize {
    spotters::find(w, name).unwrap()
}

fn chain(w: &World) -> [usize; 4] {
    ["a", "b", "c", "tbone"].map(|n| id(w, n))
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
    assert_eq!(signs, ["NO SPOT, NO GLORY."]);
    assert_eq!(d.hints.len(), 3);
}

#[test]
fn the_beams_run_down_the_chain() {
    let mut w = World::new(&def(KEY));
    idle(&mut w, 1);
    let [a, b, c, t] = chain(&w);
    assert_eq!(spotters::beams(&w), [(a, b), (b, c), (c, t)]);
    assert!(!spotters::spotted(&w, a), "nobody spots the top of the chain");
    assert!([b, c, t].iter().all(|&j| spotters::spotted(&w, j) && w.bodies[j].is_armored()));
}

/// Out of order, it all tinks: B while A spots it, C while B does, T-Bone while C does.
#[test]
fn chalk_tinks_while_a_spots_b() {
    let src = solution(KEY);
    let uruk = through(&from(&src, URUK_CLIMBS), CHALK);
    play(KEY, &format!("{uruk}wait 60\nexpect enemy 1 awake\n"));
}

#[test]
fn belch_tinks_while_b_spots_c() {
    let src = solution(KEY);
    play(KEY, &format!("{}as felyna\ntap X\nwait 60\nexpect enemy 2 awake\n", upto(&src, URUK_CLIMBS)));
}

#[test]
fn charge_tinks_while_c_spots_tbone() {
    let src = format!(
        "{}as andead\nwalk_to 28\npress U\nwait 300\nrelease\nexpect enemy 3 awake\nexpect not andead in_exit\n",
        through(&solution(KEY), B_DOWN)
    );
    let d = def(KEY);
    let (inputs, _) = script::compile(&d, &src).unwrap_or_else(|e| panic!("{}", e.0));
    let mut w = World::new(&d);
    let mut charged = false;
    for t in &inputs {
        w.step(t);
        charged |= w.heroes[ANDEAD].charge == Charge::Charging;
    }
    assert!(charged, "Andead saw T-Bone and charged");
}

/// Otto's darts can't reach anything but A, and T-Bone shrugs off anything lighter than
/// Andead even unspotted: no gas, no chalk, no darts.
#[test]
fn only_andead_puts_tbone_down() {
    let mut w = play(KEY, &through(&solution(KEY), C_DOWN));
    let t = id(&w, "tbone");
    assert!(spotters::beams(&w).is_empty());
    assert!(!w.hurt(t, 2, None), "chalk");
    assert!(!w.hurt(t, 1, None), "a dart");
    enemies::put_to_sleep(&mut w, t);
    assert!(!w.bodies[t].asleep, "gas");
    assert!(w.hurt(t, 3, None), "a charge");
    assert!(w.bodies[t].asleep);
}

#[test]
fn awake_tbone_lets_nobody_past() {
    let src = format!(
        "{}as otto\nwalk_to 28\npress U\nuntil otto above 11 within 300\nrelease\npress R\nwait 300\nrelease\n",
        upto(&solution(KEY), OTTO_DARTS)
    );
    let w = play(KEY, &src);
    let t = id(&w, "tbone");
    assert!(w.bodies[OTTO].right() <= w.bodies[t].x, "Otto squeezed past T-Bone");
}

/// The beans are noise: C wakes and spots T-Bone again. Belch it again; it's never a restart.
#[test]
fn noise_wakes_a_spotter_and_it_goes_down_again() {
    let oops =
        "as felyna\nwalk_to 31\nwait 10\nexpect enemy 2 awake\nwalk_to 33\ntap X\nuntil enemy 2 asleep within 300\n";
    assert_clears_and_keeps_refills(KEY, &after(&solution(KEY), C_DOWN, oops));
}

/// An awake spotter won't let its buddy nap: wake A and every beam comes back down the chain.
#[test]
fn a_waking_spotter_wakes_the_chain() {
    let mut w = play(KEY, &through(&solution(KEY), T_DOWN));
    let [a, b, c, t] = chain(&w);
    assert!(spotters::beams(&w).is_empty());
    enemies::wake(&mut w, a);
    idle(&mut w, 4);
    assert!([a, b, c, t].iter().all(|&j| !w.bodies[j].asleep));
    assert_eq!(spotters::beams(&w).len(), 3);
    assert!(!w.hurt(t, 3, None), "T-Bone's spotted again");
}

#[test]
fn every_hero_is_needed() {
    let src = solution(KEY);
    for who in ["uruk", "andead", "felyna", "otto"] {
        let body: String = strip_hero(&src, who)
            .lines()
            .filter(|l| {
                let l = l.trim_start();
                !l.starts_with("until enemy") && !l.starts_with("expect") && !l.starts_with("until cleared")
            })
            .map(|l| format!("{l}\n"))
            .collect();
        let (mut w, _) = attempt(KEY, &format!("bench {who}\n{body}"));
        idle(&mut w, 300);
        assert!(!w.cleared, "cleared without {who}");
        assert!(!w.bodies[id(&w, "tbone")].asleep, "T-Bone went down without {who}");
    }
}
