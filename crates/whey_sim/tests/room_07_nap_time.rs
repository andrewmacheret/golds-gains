//! 1-3 · Nap Time: three plated Bro Rats (Chad, Todd and Blake) pace the middle tier, and the exit
//! ledge is three naps up. Andead braces by the wall so Uruk can super-jump (carrying a friend) onto
//! the step beside the bros. Felyna turns her back on them and gasses them to sleep, Otto tiptoes
//! past to the outlet and sends Clippy through the bars to pull the ladder's pin, and Uruk stacks
//! the sleepers into a stair, climbs to the exit ledge and pulls the stiff lever that lowers the
//! rope ladder for everyone else.

mod common;

use common::*;
use whey_sim::Kind;
use whey_sim::body::FIRST_ENTITY;
use whey_sim::fixed::{tiles, to_px};
use whey_sim::heroes::{ANDEAD, FELYNA, OTTO, URUK};
use whey_sim::room::{EntityDef, RoomDef};
use whey_sim::script;
use whey_sim::world::{Charge, World};

const KEY: &str = "07_nap_time";

/// Andead braces by the step: the launch pad.
const BRACE: &str = "as andead\nwalk_to 14\ntap 1\nexpect andead braced\n";

/// Uruk (carrying or not) hops onto Andead's braced back and super-jumps onto the step.
const LAUNCH: &str = "walk_to 12.5\nface right\npress R\ntap J\nuntil grounded within 60\nrelease\n\
                      expect uruk on andead\npress R\ntap J\nuntil grounded within 120\nrelease\n";

/// Uruk picks Felyna up by the beans and launches her onto the step.
const FERRY_FELYNA: &str = "as uruk\nwalk_to 6\nface left\ntap I\nexpect carrying\n";

/// Set the carried hero down where Uruk stands.
const SET_DOWN: &str = "power 0\ntap I\nexpect not carrying\n";

/// Felyna eats.
const BEANS: &str = "as felyna\nwalk_to 5\nexpect felyna pips 1\n";

/// The bros, in the order the room lists them.
fn rats(w: &World) -> Vec<usize> {
    (FIRST_ENTITY..w.bodies.len()).filter(|&i| matches!(w.bodies[i].kind, Kind::Rat(_))).collect()
}

fn asleep(w: &World) -> usize {
    rats(w).into_iter().filter(|&i| w.bodies[i].asleep).count()
}

fn lever(w: &World, id: &str) -> bool {
    w.levers.iter().find(|l| l.id == id).unwrap_or_else(|| panic!("no lever {id}")).on
}

fn state(w: &World) -> String {
    let mut s = format!("tick {}:", w.tick);
    for (h, n) in ["uruk", "andead", "felyna", "otto"].iter().enumerate() {
        let b = &w.bodies[h];
        s += &format!(" {n} x {} bottom {} downed {};", to_px(b.x), to_px(b.bottom()), w.heroes[h].downed);
    }
    for i in rats(w) {
        let b = &w.bodies[i];
        s += &format!(" rat x {} bottom {} asleep {};", to_px(b.x), to_px(b.bottom()), b.asleep);
    }
    s
}

/// The same room with the bros' plates off: the control for "the plate stops it".
fn unplated() -> RoomDef {
    let mut d = def(KEY);
    for e in &mut d.entities {
        if let EntityDef::Rat { plated, .. } = e {
            *plated = false;
        }
    }
    d
}

fn run(d: &RoomDef, src: &str) -> (World, bool) {
    let (_, w, res) = script::run(d, src);
    (w, res.is_ok())
}

/// Replay a script tick by tick and check that Andead never so much as winds up a charge.
fn assert_andead_never_charges(src: &str) {
    let d = def(KEY);
    let (inputs, _, res) = script::run(&d, src);
    res.unwrap_or_else(|e| panic!("{}", e.0));
    let mut w = World::new(&d);
    for t in &inputs {
        w.step(t);
        assert_eq!(w.heroes[ANDEAD].charge, Charge::Idle, "Andead saw a bro: {}", state(&w));
    }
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

/// The walkthrough up to (not including) Felyna's gas: she stands on the step with a full belly.
fn up_with_gas() -> String {
    upto(&solution(KEY), "face left                  # back to the bros")
}

/// Felyna, set down on the step with her gas, turns her back on the bros and gasses them.
fn gas() -> String {
    let src = solution(KEY);
    format!("as felyna\nuntil grounded within 30\n{}", from(&upto(&src, "# back down for Otto"), "walk_to 18.25"))
}

#[test]
fn solution_clears_and_keeps_refills() {
    assert_clears_and_keeps_refills(KEY, &solution(KEY));
}

// --- Shortcut blockers -------------------------------------------------------------------------

#[test]
fn chalk_tinks_off_the_bros_plates() {
    // Uruk tops up at the Station, launches onto the step, drops onto the bros' floor and lets fly.
    // Bare-chested bros get knocked out cold; plated ones don't even notice.
    let src = format!(
        "as uruk\nwalk_to 3\nexpect uruk pips 1\n{BRACE}as uruk\n{LAUNCH}walk_to 20.5\nuntil grounded within 30\n\
         face right\ntap X\nwait 40\n"
    );
    let (w, _) = run(&unplated(), &src);
    assert_eq!(asleep(&w), 1, "control: the chalk reaches a bro ({})", state(&w));
    let (w, _) = run(&def(KEY), &src);
    assert_eq!(asleep(&w), 0, "{}", state(&w));
    assert_eq!(w.heroes[URUK].pips, 0, "he threw it");
}

#[test]
fn darts_tink_off_the_bros_plates() {
    // Set down on the step, Otto would bolt from the bros, but up on Uruk's shoulders he holds
    // his nerve and has a clear view down onto their floor: he Applies Slicer.
    let src = format!(
        "{BRACE}as otto\nwalk_to 10\nas uruk\nwalk_to 11.2\nface left\ntap I\nexpect carrying\n{LAUNCH}face right\n\
         as otto\nface right\ntap X\nwait 120\n"
    );
    let hit = |w: &World| rats(w).into_iter().filter(|&i| w.bodies[i].hp < w.bodies[i].max_hp).count();
    let (w, _) = run(&unplated(), &src);
    assert!(hit(&w) >= 1, "control: the darts reach a bro ({})", state(&w));
    let (w, ok) = run(&def(KEY), &src);
    assert!(ok && w.heroes[OTTO].darts.1 == 0, "all three darts flew");
    assert!(hit(&w) == 0 && asleep(&w) == 0, "{}", state(&w));
}

/// Uruk, launched onto the step, waits at its lip for Chad to come right up to the wall below:
/// in reach of his arms, just out of reach of Chad's teeth. Then he tries to pick Chad up.
const GRAB_CHAD: &str = "walk_to 18.75\nface right\nuntil enemy 0 before 20.1 within 900\ntap I\n";

/// Uruk is up, and Chad is right under his hands.
fn chad_in_reach(w: &World) -> bool {
    let (u, chad) = (&w.bodies[URUK], &w.bodies[rats(w)[0]]);
    !w.heroes[URUK].downed && chad.x >= u.right() && to_px(chad.x - u.right()) <= 8
}

#[test]
fn awake_bros_cant_be_picked_up() {
    let w = play(KEY, &format!("{BRACE}as uruk\n{LAUNCH}{GRAB_CHAD}"));
    assert!(chad_in_reach(&w) && w.bodies[URUK].carrying.is_none(), "{}", state(&w));
}

#[test]
fn a_belch_shoves_a_bro_but_doesnt_daze_him() {
    // Uruk hops over the bros onto their floor and Felyna belches them into his arms. A belch
    // dazes a bare rat long enough for Uruk to grab him. A plated bro just gets shoved.
    let src = format!(
        "{}as felyna\nuntil grounded within 30\nwalk_to 18.5\nface right\n\
         as uruk\nwalk_to 19\nface right\npress R\ntap J\nuntil grounded within 90\nrelease\nface left\n\
         as felyna\ntap X\nas uruk\nuntil enemy 1 past 22.5 within 30\ntap I\n",
        through(&solution(KEY), "# set her down")
    );
    let (w, _) = run(&unplated(), &format!("{src}expect carrying\n"));
    assert!(w.bodies[URUK].carrying.is_some(), "control: {}", state(&w));
    let (w, ok) = attempt(KEY, &format!("{src}expect carrying\n"));
    assert!(!ok && w.bodies[URUK].carrying.is_none(), "{}", state(&w));
}

#[test]
fn the_bros_never_set_andead_off() {
    // Andead sees red at any awake rat on his own level. The bros pace a tier he can't see from
    // the floor: not during the walkthrough, and not while he strolls the floor end to end.
    assert_andead_never_charges(&solution(KEY));
    let stroll = "as andead\nwalk_to 1\nwalk_to 14\nwalk_to 1\nwalk_to 14\nwalk_to 1\nwalk_to 14\n";
    assert_andead_never_charges(stroll);
    let w = play(KEY, stroll);
    assert!(w.tick > 900, "a long stroll");
}

#[test]
fn otto_wont_tiptoe_past_awake_bros() {
    let src = format!(
        "{BRACE}as otto\nwalk_to 10\nas uruk\nwalk_to 11.2\nface left\ntap I\nexpect carrying\n{LAUNCH}{SET_DOWN}\
         as otto\nuntil grounded within 30\nwalk_to 31\n"
    );
    let (w, ok) = attempt(KEY, &src);
    assert!(!ok, "Otto walked to the outlet");
    assert!(w.heroes[OTTO].pips == 0 && !lever(&w, "bolt"), "{}", state(&w));
}

#[test]
fn two_naps_are_a_step_short() {
    // With two sleepers stacked, Uruk can stand on top, but no jump from there makes the ledge.
    // The same jumps from three sleepers do.
    let climb = "as uruk\nwalk_to 16\ntap J\nuntil apex within 60\npress L\nuntil grounded within 60\nrelease\n";
    let sweep = |stair: &str| {
        let mut made = 0;
        for x in ["14.8", "15.0", "15.2", "15.4", "15.6", "15.8"] {
            for delay in [0, 2, 4, 6, 8, 10, 12, 14, 16, 20] {
                let src = format!(
                    "{stair}{climb}walk_to {x}\ntap J\nwait {delay}\npress L\nuntil grounded within 120\nrelease\n"
                );
                let (w, _) = attempt(KEY, &src);
                made += (w.bodies[URUK].bottom() <= tiles(4)) as usize;
            }
        }
        made
    };
    let two = upto(&solution(KEY), "# the third sleeper");
    let w = play(KEY, &format!("{two}{climb}"));
    assert_eq!(to_px(w.bodies[URUK].bottom()), 176 - 2 * 18, "on top of two naps: {}", state(&w));
    assert_eq!(sweep(&two), 0);
    let three = upto(&solution(KEY), "# climb the nap pile");
    assert!(sweep(&three) > 0, "control: three naps make the ledge");
}

#[test]
fn the_ladder_lever_is_too_stiff_for_clippy() {
    // Otto hops back onto the step and sends Clippy up past the exit ledge to the lowering lever.
    let src = format!(
        "{}as otto\nwalk_to 20.5\npress L\ntap J\nuntil grounded within 60\nrelease\nwalk_to 15.6\n\
         expect otto pips 1\ntap 3\npress U\nuntil clippy above 2.6 within 120\nrelease\n\
         press L\nuntil clippy before 9.2 within 120\nrelease\nwait 6\ntap I\nwait 10\n",
        through(&solution(KEY), "# dismiss Clippy")
    );
    // The control: the same lever, loosened, and Clippy pulls it.
    let mut loose = def(KEY);
    for e in &mut loose.entities {
        if let EntityDef::Lever { id, stiff, .. } = e
            && id == "lower"
        {
            *stiff = false;
        }
    }
    let (w, ok) = run(&loose, &src);
    assert!(ok && lever(&w, "lower"), "control: Clippy reaches the lever ({})", state(&w));
    let w = play(KEY, &src);
    assert!(!lever(&w, "lower"), "{}", state(&w));
    assert!(w.gates.iter().all(|g| !g.open));
}

// --- Leave one out -----------------------------------------------------------------------------

#[test]
fn without_uruk_nobody_gets_off_the_floor() {
    // Felyna eats and tries to jump from Andead's braced back: the step is far above her.
    let src = format!(
        "bench uruk\n{BEANS}{BRACE}as felyna\nwalk_to 12.5\nface right\npress R\ntap J\nuntil grounded within 60\nrelease\n\
         expect felyna on andead\npress R\ntap J\nuntil apex within 60\ntap J\nuntil grounded within 120\nrelease\n"
    );
    let w = play(KEY, &src);
    assert!(w.bodies[FELYNA].bottom() > tiles(12), "{}", state(&w));
    assert_eq!(asleep(&w), 0);
}

#[test]
fn without_andead_uruk_cant_reach_the_step() {
    // No braced back to launch off: Uruk's best jump at the step falls far short.
    let src = format!(
        "bench andead\n{BEANS}as uruk\nwalk_to 13\nface right\npress R\ntap J\nuntil grounded within 60\nrelease\n"
    );
    let w = play(KEY, &src);
    assert!(w.bodies[URUK].bottom() > tiles(12), "{}", state(&w));
    // Even carrying Felyna and throwing her from the top of the jump: she falls short too.
    let src = format!(
        "bench andead\n{BEANS}{FERRY_FELYNA}walk_to 13\nface right\npower 3\ntap J\nuntil apex within 60\ntap I\n\
         as felyna\nuntil grounded within 120\n"
    );
    let w = play(KEY, &src);
    assert!(w.bodies[FELYNA].bottom() > tiles(12), "{}", state(&w));
}

#[test]
fn without_felyna_the_bros_stay_awake() {
    // Uruk launches onto the step, but there's no gas: the bros won't be picked up.
    let src = format!("bench felyna\n{BRACE}as uruk\n{LAUNCH}{GRAB_CHAD}expect carrying\n");
    let (w, ok) = attempt(KEY, &src);
    assert!(!ok && chad_in_reach(&w) && asleep(&w) == 0, "{}", state(&w));
}

#[test]
fn without_otto_the_ladder_stays_bolted() {
    // Everything else goes to plan, and Uruk pulls the stiff lever, but the pin is still in.
    let src = strip_hero(&upto(&solution(KEY), "# Otto climbs"), "otto");
    let src = src.replace("expect otto pips 1\n", "");
    let src = upto(&src, "until gate ladder open");
    let w = play(KEY, &format!("bench otto\n{}wait 30\n", strip_ferry_otto(&src)));
    assert!(lever(&w, "lower") && !lever(&w, "bolt"), "{}", state(&w));
    assert!(w.gates.iter().all(|g| !g.open) && !w.cleared);
}

/// Uruk's trip back down for Otto, and the ferry, are pointless without him.
fn strip_ferry_otto(src: &str) -> String {
    let head = upto(src, "# back down for Otto");
    let tail = from(src, "# stack the sleepers");
    format!("{head}{tail}")
}

// --- Recovery ----------------------------------------------------------------------------------

#[test]
fn a_cloud_blown_the_wrong_way_is_refilled_at_the_beans() {
    // Felyna faces the bros, so the gas goes the other way. She hops down for more beans and
    // Uruk launches her up again.
    let src = format!(
        "{}face right\ntap 2\nwait 120\nexpect felyna pips 0\nwalk_to 13\n{BEANS}{FERRY_FELYNA}{LAUNCH}{SET_DOWN}{}{}",
        up_with_gas(),
        gas(),
        from(&solution(KEY), "# back down for Otto")
    );
    assert_eq!(asleep(&play(KEY, &upto(&src, "walk_to 13"))), 0);
    assert_clears_and_keeps_refills(KEY, &src);
}

/// Felyna goes panther on the step after the stair is built and shifts back right beside it.
fn toot() -> String {
    format!("{}as felyna\ntap 3\nwalk_to 16.5\ntap 3\n", upto(&solution(KEY), "# climb the nap pile"))
}

#[test]
fn a_panther_shifting_back_beside_the_stair_wakes_it() {
    let w = play(KEY, &format!("{}wait 1\n", toot()));
    assert_eq!(asleep(&w), 0, "the toot wakes all three: {}", state(&w));
    // Elf to panther is silent.
    let w = play(
        KEY,
        &format!("{}as felyna\ntap 3\nwalk_to 16.5\nwait 30\n", upto(&solution(KEY), "# climb the nap pile")),
    );
    assert_eq!(asleep(&w), 3, "{}", state(&w));
}

#[test]
fn a_woken_stair_can_be_gassed_and_stacked_again() {
    // The toot wakes the stair. Felyna bolts down off the step; Uruk is bitten, taps out, and
    // Andead hauls him to the Station. Felyna eats again, Uruk throws her over the bros onto
    // their old floor, she gasses them where they stand, and Uruk launches up and restacks.
    let src = format!(
        "{}walk_to 13\nas uruk\npress L\nuntil uruk downed within 120\nrelease\npress J\nwait 61\nrelease\n\
         as andead\ntap 1\nwalk_to 10.5\ntap I\nwalk_to 3\nuntil uruk up within 200\n\
         {BEANS}{BRACE}{FERRY_FELYNA}walk_to 12.5\nface right\npress R\ntap J\nuntil grounded within 60\nrelease\n\
         expect uruk on andead\npower 3\ntap J\nuntil apex within 60\ntap I\n\
         as felyna\nuntil grounded within 120\nwalk_to 21.5\nface right\ntap 2\n\
         until enemy 0 asleep within 600\nuntil enemy 1 asleep within 600\nuntil enemy 2 asleep within 600\n\
         as uruk\n{LAUNCH}{RESTACK}as felyna\npress L\ntap J\nuntil grounded within 60\nrelease\n{}",
        toot(),
        from(&solution(KEY), "# climb the nap pile")
    );
    assert_andead_never_charges(&src);
    assert_clears_and_keeps_refills(KEY, &src);
}

/// Uruk, on the step, stacks three sleepers lying just to his right against the left edge.
const RESTACK: &str = "walk_to 16.5\nface right\ntap I\nexpect carrying\npower 0\nwalk_to 15.9\nface left\ntap I\n\
                       expect not carrying\n\
                       walk_to 16.5\nface right\ntap I\nexpect carrying\npower 0\nwalk_to 16\nface left\ntap J\n\
                       until apex within 40\ntap I\nexpect not carrying\nuntil grounded within 60\nwait 20\n\
                       walk_to 16.5\nface right\ntap I\nexpect carrying\npower 0\nwalk_to 16\nface left\ntap J\n\
                       until apex within 40\ntap I\nexpect not carrying\nuntil grounded within 60\nwait 20\n";

#[test]
fn a_bitten_felyna_is_spotted_back_up() {
    // Set down on the step, Felyna wanders to the lip and a bro bites her. She taps out, Uruk
    // hops down, fills up at the Station and gets her up with Swoll Aura; Uruk launches her again.
    let src = format!(
        "{}as felyna\nuntil grounded within 30\npress R\nuntil felyna downed within 600\nrelease\npress J\nwait 61\nrelease\n\
         as uruk\nwalk_to 3\nexpect uruk pips 1\nwalk_to 9.5\ntap 1\nexpect uruk pips 0\n\
         {BEANS}{FERRY_FELYNA}{LAUNCH}{SET_DOWN}{}{}",
        through(&solution(KEY), "# set her down"),
        gas(),
        from(&solution(KEY), "# back down for Otto")
    );
    assert_clears_and_keeps_refills(KEY, &src);
}

#[test]
fn uruk_who_bonks_the_ledge_launches_again() {
    // Jumping from the stair's very edge, Uruk bonks his head on the exit ledge and falls to the
    // floor. Andead's still braced: launch, climb the stair again.
    let src = solution(KEY);
    let climb = from(&src, "# climb the nap pile");
    let src = format!(
        "{}as uruk\nwalk_to 17.5\nuntil grounded within 30\npress L\ntap J\nuntil grounded within 60\nrelease\n\
         walk_to 14.6\npress L\ntap J\nuntil grounded within 120\nrelease\nexpect uruk below 15\n{LAUNCH}{}",
        upto(&src, "# climb the nap pile"),
        climb
    );
    assert_clears_and_keeps_refills(KEY, &src);
}
