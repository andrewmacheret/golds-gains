//! 3-B · Ringmaster Squeak: a mage fist punches whoever steps into the red corner, and the
//! whistle swaps whoever steps in with the heavyweight on the blue pad up on Squeak's gallery.
//! Otto baits the fist and freezes it on the way back up, Uruk climbs the holds and hops off it
//! to the pad, Andead steps into the red corner and swaps up, Felyna belches the pocket sand
//! away through the bars, and Andead charges. Punched heroes are revived from outside the
//! corner, the sand comes back for another belch, and a wrong swap is a climb, not a restart.

mod common;

use common::*;
use whey_sim::enemies;
use whey_sim::fixed::{px, tiles};
use whey_sim::heroes::{ANDEAD, FELYNA, URUK};
use whey_sim::room::EntityDef;
use whey_sim::script;
use whey_sim::squeak;
use whey_sim::world::{Charge, World};
use whey_sim::{Buttons, TickInput};

const KEY: &str = "20_squeak";

const URUK_CLIMBS: &str = "as uruk                    # Swoll";
const ANDEAD_SWAPS: &str = "as andead                  # into the red corner";
const FELYNA_BELCHES: &str = "as felyna                  # up the ladder";
const KO: &str = "until squeak out";
const EXIT: &str = "as andead                  # down off the gallery";

/// The gallery floor (sub-pixels): standing at this height or higher is Squeak's level.
const GALLERY: i32 = tiles(7);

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

/// Replays as much of `src` as runs: the highest hero `h` ever stood (smallest bottom), and
/// whether Andead ever charged.
fn trace(src: &str, h: usize) -> (i32, bool) {
    let d = def(KEY);
    let (inputs, _, _) = script::run(&d, src);
    let mut w = World::new(&d);
    let (mut top, mut charged) = (i32::MAX, false);
    for t in &inputs {
        w.step(t);
        top = top.min(w.bodies[h].bottom());
        charged |= w.heroes[ANDEAD].charge != Charge::Idle;
    }
    (top, charged)
}

fn squeak_id(w: &World) -> usize {
    squeak::find(w).unwrap()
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
    assert_eq!(signs, ["TONIGHT: RINGMASTER SQUEAK VS. ANYONE. PAY-PER-VIEW: YOUR DIGNITY."]);
    assert_eq!(d.hints.len(), 3);
}

/// The holds alone leave Uruk short of the gallery: without the frozen fist he never gets up.
#[test]
fn uruk_needs_the_frozen_fist() {
    let src = upto(&solution(KEY), ANDEAD_SWAPS);
    let no_freeze = without(&without(&src, "cast freeze fist"), "expect");
    let (top, _) = trace(&no_freeze, URUK);
    assert!(top > GALLERY, "Uruk reached the gallery off the holds");
    assert!(trace(&src, URUK).0 <= GALLERY, "with the fist he does");
}

/// Back Day doesn't get him up there either: a super jump off a braced Andead in the column
/// falls short.
#[test]
fn back_day_falls_short_of_the_gallery() {
    let src = "as uruk\nwalk_to 3.1\nas andead\nwalk_to 3.1\ntap 1\nexpect andead braced\n\
               as uruk\ntap J\nuntil uruk on andead within 90\ntap J\nuntil uruk apex within 60\n\
               press R\nuntil uruk grounded within 120\nrelease\n";
    play(KEY, src);
    let top = trace(src, URUK).0;
    assert!(top < tiles(10) && top > GALLERY, "Uruk super-jumped to the gallery");
}

/// Andead can't get up to Squeak's level himself (he doesn't fit up the ladder hole either),
/// and even level with him behind the bars he only charges him from the gallery.
#[test]
fn andead_wont_charge_through_the_bars() {
    let mut w = World::new(&def(KEY));
    let b = &mut w.bodies[ANDEAD];
    (b.x, b.y) = (tiles(20), GALLERY - px(b.h));
    b.facing = -1;
    w.heroes[ANDEAD].anchored = true;
    let mut charged = false;
    for _ in 0..300 {
        idle(&mut w, 1);
        charged |= w.heroes[ANDEAD].charge != Charge::Idle;
    }
    assert_eq!(w.bodies[ANDEAD].bottom(), GALLERY, "he stayed in the cubby");
    assert!((w.bodies[squeak_id(&w)].bottom() - GALLERY).abs() <= px(8), "level with Squeak");
    assert!(!charged, "he charged at the bars");
    assert!(!squeak::out(&w));
}

/// Swapped up, Andead is sanded blind and doesn't charge until Felyna belches.
#[test]
fn sanded_andead_does_not_charge() {
    let src = format!("{}wait 400\n", upto(&solution(KEY), FELYNA_BELCHES));
    let (top, charged) = trace(&src, ANDEAD);
    assert_eq!(top, GALLERY, "the whistle swapped him up");
    assert!(!charged);
    let w = play(KEY, &src);
    assert!(squeak::sanded(&w) && !squeak::out(&w));
}

/// Nothing lighter than Andead's charge gets through: chalk and darts tink, gas doesn't take.
#[test]
fn only_andead_knocks_squeak_out() {
    let mut w = play(KEY, &upto(&solution(KEY), ANDEAD_SWAPS));
    let s = squeak_id(&w);
    assert!(!w.hurt(s, 2, None), "chalk");
    assert!(!w.hurt(s, 1, None), "a dart");
    enemies::put_to_sleep(&mut w, s);
    assert!(!w.bodies[s].asleep, "gas");
    assert!(!squeak::out(&w));
    assert!(w.hurt(s, 3, None), "a charge");
    assert!(squeak::out(&w));
}

/// The blue pad only counts a heavyweight: Felyna on it doesn't swap.
#[test]
fn a_lightweight_on_the_blue_pad_swaps_nobody() {
    let mut w = World::new(&def(KEY));
    let b = &mut w.bodies[FELYNA];
    (b.x, b.y) = (tiles(4) + px(8), tiles(7) - px(b.h));
    idle(&mut w, 10);
    assert_eq!(w.bodies[FELYNA].bottom(), GALLERY);
    let mut input: TickInput = [Some(Buttons::NONE); 4];
    input[ANDEAD] = Some(Buttons::LEFT);
    for _ in 0..200 {
        w.step(&input);
    }
    assert_eq!(w.bodies[ANDEAD].bottom(), tiles(20), "Andead swapped up");
    assert_eq!(w.bodies[FELYNA].bottom(), GALLERY, "Felyna swapped down");
}

#[test]
fn every_hero_is_needed() {
    let src = solution(KEY);
    for who in [None, Some("uruk"), Some("andead"), Some("felyna"), Some("otto")] {
        let mut body: String = who.map_or(src.clone(), |h| strip_hero(&src, h));
        body = body
            .lines()
            .filter(|l| {
                let l = l.trim_start();
                !l.starts_with("expect") && !l.starts_with(KO) && !l.starts_with("until cleared")
            })
            .map(|l| format!("{l}\n"))
            .collect();
        let bench = who.map_or(String::new(), |h| format!("bench {h}\n"));
        let (mut w, _) = attempt(KEY, &format!("{bench}{body}"));
        idle(&mut w, 300);
        if who.is_none() {
            assert!(squeak::out(&w), "the filtered script still works with everyone");
            continue;
        }
        assert!(!w.cleared, "cleared without {who:?}");
        assert!(!squeak::out(&w), "Squeak went down without {who:?}");
    }
}

/// Otto dawdles in the red corner and the fist downs him: Uruk revives him from outside the
/// corner, the fist goes home, and Otto baits it again.
#[test]
fn a_punched_hero_is_revived_from_outside_the_corner() {
    let oops = "as uruk\nwalk_to 10\nwalk_to 4\n\
                as otto\nwalk_to 10\nwalk_to 1.5\nuntil otto downed within 200\n\
                as uruk\ntap 1\nexpect otto up\n\
                as otto\nwalk_to 6\nuntil fist 0 above 1.5 within 600\n";
    assert_clears_and_keeps_refills(KEY, &format!("{oops}{}", solution(KEY)));
}

/// Felyna belches before the swap: the sand comes back while Uruk stands up there, Andead is
/// blinded after all, and she tops up on beans and belches again.
#[test]
fn the_sand_comes_back_and_another_belch_clears_it() {
    let src = solution(KEY);
    let early = through(&from(&src, FELYNA_BELCHES), "tap X");
    let swap = through(&from(&src, ANDEAD_SWAPS), "release");
    let again = "as felyna\nwalk_to 22.5\nwalk_to 20.5\nface left\ntap X\nuntil squeak out within 300\n";
    let script = format!(
        "{}{early}until not squeak sanded within 60\nuntil squeak sanded within 400\n{swap}expect squeak sanded\n{again}{}",
        upto(&src, ANDEAD_SWAPS),
        from(&src, EXIT)
    );
    assert_clears_and_keeps_refills(KEY, &script);
}

/// Otto steps into the red corner instead and swaps up with Uruk: Uruk climbs back up off the
/// still-frozen fist, and Otto hops down after the knockout.
#[test]
fn a_wrong_swap_is_a_climb_not_a_restart() {
    let src = solution(KEY);
    let climb = from(&through(&from(&src, URUK_CLIMBS), "walk_to 4.5"), "walk_to 3");
    let oops = format!("as otto\npress L\nuntil otto above 7 within 300\nrelease\nas uruk\n{climb}");
    let fixed = format!("{}{oops}{}", upto(&src, ANDEAD_SWAPS), from(&src, ANDEAD_SWAPS));
    let script = after(&fixed, KO, "as otto\nwalk_to 2\nuntil otto grounded within 200\n");
    assert_clears_and_keeps_refills(KEY, &script);
}

/// Everything said while playing `src`.
fn said(src: &str) -> (World, Vec<String>) {
    let d = def(KEY);
    let (inputs, _) = script::compile(&d, src).unwrap_or_else(|e| panic!("{}", e.0));
    let mut w = World::new(&d);
    let mut out: Vec<String> = Vec::new();
    for t in &inputs {
        w.step(t);
        for s in &w.speech {
            if !out.contains(&s.text) {
                out.push(s.text.clone());
            }
        }
    }
    (w, out)
}

/// Up on the gallery, Uruk's Chalk Bullet bounces off the top hat, and he says so.
#[test]
fn chalk_bounces_off_the_hat() {
    let d = def(KEY);
    let src = format!("{}as uruk\nwalk_to 12\nface right\ntap X\nwait 60\n", upto(&solution(KEY), ANDEAD_SWAPS));
    let (inputs, _) = script::compile(&d, &src).unwrap_or_else(|e| panic!("{}", e.0));
    let mut w = World::new(&d);
    let mut lines: Vec<String> = Vec::new();
    for (n, t) in inputs.iter().enumerate() {
        if n + 62 == inputs.len() {
            w.heroes[URUK].pips = 3;
        }
        w.step(t);
        for s in &w.speech {
            if !lines.contains(&s.text) {
                lines.push(s.text.clone());
            }
        }
    }
    assert!(lines.iter().any(|l| l.contains("bounced off his hat")), "{lines:?}");
    assert!(!squeak::out(&w));
}

/// Squeak hears the pitch out and turns it down; Uruk answers when he's done. No effect.
#[test]
fn squeak_turns_the_pitch_down() {
    let src = format!("{}as uruk\nhold 3 60\nwait 120\n", upto(&solution(KEY), ANDEAD_SWAPS));
    let (w, lines) = said(&src);
    assert!(lines.iter().any(|l| l.contains("I RUN a circus")), "{lines:?}");
    assert!(lines.iter().any(|l| l.contains("no on the triangle")), "{lines:?}");
    let s = squeak_id(&w);
    assert!(!squeak::out(&w) && !w.bodies[s].asleep && w.bodies[s].stun == 0);
}
