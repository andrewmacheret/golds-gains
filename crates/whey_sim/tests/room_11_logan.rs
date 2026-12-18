//! 1-B2 · Logan the Broserker: chained in the middle of his squat cage, Logan winds up and hurls
//! 45s in slow arcs at the nearest hero in his cage. Otto freezes a plate mid-air and Uruk climbs
//! it to the gallery, where the stiff lever rolls a gym mirror in front of Logan. He hurls at his
//! reflection and the plates ricochet onto a counterweight lift; four of them (180 lb) raise the
//! cage key and Logan snaps his chain. Uruk's MLM Pitch stops him to listen, Felyna's gas only
//! gets him while he listens, and only with Logan napping does Andead, kept out of sight behind
//! the rack the whole time (the mirror's no match for his charge), SMASH the cage's padlock.

mod common;

use common::*;
use whey_sim::Kind;
use whey_sim::body::{FIRST_ENTITY, Support};
use whey_sim::fixed::{SUB, px, tiles, to_px};
use whey_sim::heroes::{ANDEAD, FELYNA, OTTO, URUK};
use whey_sim::input::Buttons;
use whey_sim::logan::{LoganAi, LoganState, MIRROR_WINDUP, POOL, REST, WINDUP};
use whey_sim::room::EntityDef;
use whey_sim::script;
use whey_sim::world::{Charge, Ev, World};

const KEY: &str = "11_logan";

/// The cage floor (the top of row 19), and the gallery's (row 12).
const FLOOR: i32 = tiles(19);
const GALLERY: i32 = tiles(12);

/// Hop the rack from behind it into the cage (Felyna and Andead have the legs; Uruk too).
const OVER_THE_RACK: &str = "walk_to 10\npress R\ntap J\nuntil grounded within 80\nrelease\n";

/// Off the rack onto the cage floor, where Andead sees Logan and charges.
const INTO_THE_CAGE: &str = "press R\nuntil andead charging within 60\nrelease\n";

/// Andead's charge bounces off Logan's chest and knocks him back: wait until he's landed.
const AFTER_THE_BONK: &str = "until grounded within 30\nuntil andead airborne within 90\nuntil grounded within 60\n";

/// And back out again.
const BACK_OVER_THE_RACK: &str = "walk_to 13.5\npress L\ntap J\nuntil grounded within 80\nrelease\n";

fn logan(w: &World) -> usize {
    (FIRST_ENTITY..w.bodies.len()).find(|&j| matches!(w.bodies[j].kind, Kind::Logan(_))).expect("no Logan")
}

fn ai(w: &World) -> &LoganAi {
    match &w.bodies[logan(w)].kind {
        Kind::Logan(ai) => ai,
        _ => unreachable!(),
    }
}

fn lever(w: &World, id: &str) -> bool {
    w.levers.iter().find(|l| l.id == id).unwrap_or_else(|| panic!("no lever {id}")).on
}

fn gate(w: &World, id: &str) -> bool {
    w.gates.iter().find(|g| g.id == id).unwrap_or_else(|| panic!("no gate {id}")).open
}

/// The lift: its load (tenths of a pound) and whether it has latched.
fn lift(w: &World) -> (i32, bool) {
    let b = w.buttons.iter().find(|b| b.id == "lift").expect("no lift");
    (b.load, b.pressed)
}

/// Is `who` saying `text` right now?
fn says(w: &World, who: usize, text: &str) -> bool {
    w.speech.iter().any(|s| s.body as usize == who && s.text == text)
}

fn hurled(w: &World) -> bool {
    let li = logan(w) as u16;
    w.events.iter().any(|e| e.kind == Ev::Hurl(li))
}

/// The plates out of his rack right now (body indices).
fn plates_out(w: &World) -> Vec<usize> {
    ai(w).pool.iter().map(|&p| p as usize).filter(|&p| w.bodies[p].alive).collect()
}

fn frozen_plate(w: &World) -> Option<usize> {
    plates_out(w).into_iter().find(|&p| w.bodies[p].frozen)
}

fn state(w: &World) -> String {
    let mut s = format!("tick {}:", w.tick);
    for (h, n) in ["uruk", "andead", "felyna", "otto"].iter().enumerate() {
        let b = &w.bodies[h];
        s += &format!(" {n} x {} bottom {} downed {};", to_px(b.x), to_px(b.bottom()), w.heroes[h].downed);
    }
    let (li, a) = (logan(w), ai(w));
    let b = &w.bodies[li];
    s += &format!(
        " logan {:?} chained {} listen {} asleep {} x {};",
        a.state,
        a.chained,
        a.listen,
        b.asleep,
        to_px(b.x)
    );
    for p in plates_out(w) {
        let b = &w.bodies[p];
        s += &format!(" plate x {} bottom {} frozen {};", to_px(b.x), to_px(b.bottom()), b.frozen);
    }
    s += &format!(
        " lift {:?} mirror {} lock {} bridge {}",
        lift(w),
        gate(w, "mirror"),
        lever(w, "lock"),
        gate(w, "bridge")
    );
    s
}

/// Replay a script that must run cleanly, tick by tick, calling `f` after every tick.
fn replay(src: &str, f: impl FnMut(&World)) -> World {
    let (w, ok) = trace(src, f);
    assert!(ok, "script failed: {}", state(&w));
    w
}

/// Like `replay`, but the script may fail; returns whether it ran to the end.
fn trace(src: &str, mut f: impl FnMut(&World)) -> (World, bool) {
    let d = def(KEY);
    let (inputs, _, res) = script::run(&d, src);
    let mut w = World::new(&d);
    for l in src.lines() {
        if let Some(h) = l.trim().strip_prefix("bench ") {
            w.bench(["uruk", "andead", "felyna", "otto"].iter().position(|n| *n == h.trim()).unwrap());
        }
    }
    for t in &inputs {
        w.step(t);
        f(&w);
    }
    (w, res.is_ok())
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

/// Stand hero `h` at tile column `tx` with their feet at `bottom` (sub-pixels).
fn put(w: &mut World, h: usize, tx: f32, bottom: i32) {
    let b = &mut w.bodies[h];
    b.x = px((tx * 16.0) as i32 + 8) - b.w * SUB / 2;
    b.y = bottom - b.h * SUB;
    b.vx = 0;
    b.vy = 0;
}

/// Step with nobody touching anything until `cond` holds; panics after `n` ticks.
fn idle_until(w: &mut World, n: u32, what: &str, cond: impl Fn(&World) -> bool) {
    for _ in 0..n {
        if cond(w) {
            return;
        }
        idle(w, 1);
    }
    panic!("never {what}: {}", state(w));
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
    assert_eq!(signs, ["DO NOT FEED THE BROSERKER."]);
    assert_eq!(d.hints.len(), 3);
}

// --- Logan's arm ---------------------------------------------------------------------------------

#[test]
fn every_hurl_is_telegraphed() {
    // Through the whole walkthrough: every plate leaves his hands at least a full second after a
    // "!" (two at a hero), and he only ever hurls while chained.
    let (mut alert, mut at_heroes, mut at_mirror) = (None, 0, 0);
    replay(&solution(KEY), |w| {
        let li = logan(w);
        if w.events.iter().any(|e| e.kind == Ev::ChargeAlert) && says(w, li, "!") && ai(w).chained {
            assert!(alert.is_none(), "a second \"!\" before the hurl: {}", state(w));
            alert = Some(w.tick);
        }
        if hurled(w) {
            let t = alert.take().unwrap_or_else(|| panic!("a hurl without a \"!\": {}", state(w)));
            let (wait, n) =
                if ai(w).target.is_some() { (WINDUP, &mut at_heroes) } else { (MIRROR_WINDUP, &mut at_mirror) };
            assert!(w.tick - t >= wait as u32, "only {} ticks of windup: {}", w.tick - t, state(w));
            *n += 1;
        }
    });
    assert!(at_heroes >= 1 && at_mirror >= 4, "{at_heroes} at heroes, {at_mirror} at the mirror");
}

#[test]
fn he_ignores_heroes_outside_his_cage() {
    // Gearing up behind the rack and standing on it, nobody's in his cage: he never so much as
    // picks up a plate.
    let src = format!("{}wait 600\n", upto(&solution(KEY), "# over the rack"));
    let w = replay(&src, |w| assert!(ai(w).state == LoganState::Idle && plates_out(w).is_empty(), "{}", state(w)));
    assert!(w.bodies[OTTO].bottom() < FLOOR && w.bodies[URUK].bottom() == FLOOR, "{}", state(&w));
}

#[test]
fn he_hurls_at_the_nearest_hero_and_downs_them() {
    let mut w = World::new(&def(KEY));
    put(&mut w, URUK, 15.0, FLOOR);
    put(&mut w, FELYNA, 23.0, FLOOR);
    idle(&mut w, 2);
    assert!(matches!(ai(&w).state, LoganState::Windup(_)), "{}", state(&w));
    assert_eq!(ai(&w).target, Some(FELYNA as u16), "{}", state(&w));
    // Uruk steps closer: the plate overhead is his now.
    put(&mut w, URUK, 18.0, FLOOR);
    idle(&mut w, 2);
    assert_eq!(ai(&w).target, Some(URUK as u16), "{}", state(&w));
    idle_until(&mut w, WINDUP as u32, "hurled", hurled);
    // On the cage floor, a 45 downs you.
    idle_until(&mut w, 120, "downed Uruk", |w| w.heroes[URUK].downed);
    assert!(!w.heroes[FELYNA].downed, "{}", state(&w));
    // The plate lands, lies there a while, and goes back on his rack.
    idle(&mut w, REST as u32 + 120);
    assert!(w.heroes[FELYNA].downed || plates_out(&w).len() <= 1, "{}", state(&w));
}

#[test]
fn a_frozen_plate_is_a_step() {
    let w = play(KEY, &through(&solution(KEY), "# standing on the frozen 45"));
    let p = frozen_plate(&w).unwrap_or_else(|| panic!("no frozen plate: {}", state(&w)));
    assert_eq!(w.bodies[URUK].support, Support::Body(p as u16), "{}", state(&w));
    assert!(w.bodies[URUK].bottom() < FLOOR - px(40));
}

#[test]
fn the_mirror_draws_his_fire_onto_the_lift() {
    // Once the cart's in, every plate goes at the mirror, ricochets, and stacks on the lift, 45 lb
    // at a time, until the cage key comes up and the chain goes.
    let src = through(&solution(KEY), "expect gate mirror open");
    let mut w = play(KEY, &src);
    assert_eq!(lift(&w), (0, false));
    let mut loads = Vec::new();
    let mut hurls = 0;
    for _ in 0..900 {
        idle(&mut w, 1);
        if hurled(&w) {
            assert_eq!(ai(&w).target, None, "a hurl at a hero: {}", state(&w));
            hurls += 1;
        }
        let (load, pressed) = lift(&w);
        if loads.last() != Some(&load) && load > 0 {
            loads.push(load);
        }
        if pressed {
            break;
        }
    }
    assert_eq!(loads, [450, 900, 1350, 1800], "{}", state(&w));
    assert_eq!(hurls, 4);
    idle_until(&mut w, 3, "snapped his chain", |w| !ai(w).chained);
    assert!(w.events.iter().any(|e| matches!(e.kind, Ev::ChainSnap(_))), "{}", state(&w));
    assert!(says(&w, logan(&w), "UNCHAINED!!"));
    assert!(!gate(&w, "mirror"), "the cart rolls away");
    assert!(!w.heroes[URUK].downed);
}

#[test]
fn only_plates_off_the_mirror_weigh_on_the_lift() {
    // Four plates set on the lift by hand, and Andead standing on it too: not an ounce. Then the
    // plates go back on Logan's rack.
    let mut w = World::new(&def(KEY));
    let pool = ai(&w).pool.clone();
    for (k, &p) in pool.iter().take(4).enumerate() {
        let b = &mut w.bodies[p as usize];
        b.alive = true;
        b.x = px(16 * 16 + 1);
        b.y = FLOOR - px(16 * (k as i32 + 1));
    }
    put(&mut w, ANDEAD, 16.0, FLOOR);
    idle(&mut w, 30);
    assert!(pool.iter().take(4).all(|&p| w.bodies[p as usize].grounded), "{}", state(&w));
    assert_eq!(lift(&w), (0, false), "{}", state(&w));
    assert!(ai(&w).chained);
    // Andead steps out of the cage (Logan still throws the plate he picked up for him).
    put(&mut w, ANDEAD, 3.0, FLOOR);
    // One at a time, from the bottom of the stack up.
    idle_until(&mut w, 5 * (REST as u32 + 40), "put them all back", |w| plates_out(w).is_empty());
}

#[test]
fn plates_in_the_pit_go_back_on_his_rack() {
    let mut w = World::new(&def(KEY));
    let p = ai(&w).pool[0] as usize;
    let b = &mut w.bodies[p];
    b.alive = true;
    b.x = tiles(31);
    b.y = tiles(17);
    idle(&mut w, 120);
    assert!(plates_out(&w).is_empty(), "{}", state(&w));
    // And off it again: his rack never runs dry.
    put(&mut w, URUK, 18.0, FLOOR);
    idle_until(&mut w, 30, "took a plate", |w| plates_out(w).len() == 1);
    assert_eq!(ai(&w).pool.len(), POOL);
}

#[test]
fn the_pitch_doesnt_reach_him_while_chained() {
    // Uruk walks into the cage and pitches his heart out: Logan's mid-set.
    let src = format!("as uruk\n{OVER_THE_RACK}walk_to 17\nhold 3 60\n");
    let mut heard = false;
    let w = replay(&src, |w| {
        heard |= says(w, logan(w), "NO TALKING DURING MY SET!");
        assert_eq!(ai(w).listen, 0, "{}", state(w));
    });
    assert!(heard && w.heroes[URUK].pitching, "{}", state(&w));
    assert!(matches!(ai(&w).state, LoganState::Windup(_)), "still winding up: {}", state(&w));
}

#[test]
fn unchained_he_stops_to_listen() {
    let w = play(KEY, &through(&solution(KEY), "# MLM Pitch"));
    let li = logan(&w);
    assert!(!ai(&w).chained && ai(&w).listen > 0 && ai(&w).state == LoganState::Idle, "{}", state(&w));
    assert_eq!(w.bodies[li].vx, 0);
    assert!(!w.heroes[URUK].downed);
}

#[test]
fn gas_without_a_pitch_does_nothing() {
    // Unchained but not listening: Felyna's cloud washes right over him.
    let src = without(&solution(KEY), "hold 3 60");
    let (w, ok) = attempt(KEY, &through(&src, "until enemy 0 asleep"));
    assert!(!ok && !w.bodies[logan(&w)].asleep, "{}", state(&w));
    assert_eq!(w.heroes[FELYNA].pips, 0, "she did gas him: {}", state(&w));
    // Chained, the same: Felyna walks in at the start and gasses him before his first plate.
    let src = "as felyna\nwalk_to 8\nexpect felyna pips 1\nwalk_to 10\npress R\ntap J\nuntil grounded within 80\nrelease\n\
               walk_to 18\nface left\ntap 2\nwait 30\n";
    let w = play(KEY, src);
    assert!(!w.bodies[logan(&w)].asleep && w.heroes[FELYNA].pips == 0, "{}", state(&w));
}

#[test]
fn andeads_charge_bounces_off_him() {
    // Andead hops into the cage at the start: he sees Logan and charges, and bounces right off.
    let src = format!("as andead\nwalk_to 7\n{OVER_THE_RACK}{INTO_THE_CAGE}wait 120\n");
    let mut bonked = false;
    replay(&src, |w| {
        if !bonked && w.events.iter().any(|e| e.kind == Ev::ChargeBonk) {
            bonked = true;
            let li = logan(w);
            assert_eq!(w.bodies[li].hp, w.bodies[li].max_hp, "{}", state(w));
            assert!(!w.bodies[li].asleep && ai(w).chained && says(w, li, "CUTE, BRO."), "{}", state(w));
            assert!(!w.heroes[ANDEAD].downed, "{}", state(w));
        }
    });
    assert!(bonked);
}

#[test]
fn andead_never_charges_in_the_walkthrough() {
    // Behind the rack he can't see Logan, and by the time he hops in, Logan's napping.
    replay(&solution(KEY), |w| assert_eq!(w.heroes[ANDEAD].charge, Charge::Idle, "{}", state(w)));
}

// --- Shortcut blockers -------------------------------------------------------------------------

#[test]
fn no_gallery_without_a_frozen_plate() {
    // Without Otto's freeze there's nothing to stand on under the gallery.
    let src = without(&solution(KEY), "cast freeze plate");
    let (w, ok) = attempt(KEY, &through(&src, "# standing on the frozen 45"));
    assert!(!ok && !lever(&w, "cart"), "{}", state(&w));
    // And no jump from the cage floor gets anywhere near it.
    for (x, dir) in [("22.5", "R"), ("23.5", "R"), ("28.5", "L")] {
        let src =
            format!("as uruk\n{OVER_THE_RACK}walk_to {x}\npress {dir}\ntap J\nuntil grounded within 120\nrelease\n");
        replay(&src, |w| assert!(w.bodies[URUK].bottom() > GALLERY + px(30), "{}", state(w)));
    }
}

#[test]
fn the_gallery_is_caged_off_from_the_exit() {
    // Up on the gallery, Uruk's best running jump at the exit hits the cage bars and drops him in
    // the pit: back to the start.
    let up = upto(&solution(KEY), "walk_to 26");
    for x in ["27.5", "28.6"] {
        let src = format!("{up}walk_to {x}\npress R\ntap J\nuntil grounded within 160\nrelease\n");
        let w = replay(&src, |w| assert!(w.bodies[URUK].cx() < tiles(35), "{}", state(w)));
        assert!(w.bodies[URUK].cx() < tiles(4) && !w.cleared, "{}", state(&w));
    }
}

#[test]
fn andead_in_sight_shatters_the_mirror() {
    let w = play(KEY, &shatter());
    assert!(!lever(&w, "cart") && lift(&w).0 < 1800, "the cart rolled back to its alcove: {}", state(&w));
}

/// The walkthrough until the mirror's in, then Andead hops into the cage: he sees Logan through
/// the glass and charges right through it.
fn shatter() -> String {
    format!(
        "{}as andead\n{OVER_THE_RACK}wait 40\n{INTO_THE_CAGE}until gate mirror closed within 60\n{AFTER_THE_BONK}",
        through(&solution(KEY), "expect gate mirror open")
    )
}

#[test]
fn the_padlock_wont_budge_while_hes_awake() {
    // Andead, full of turkey and still sulking from bouncing off Logan's chest, SMASHes the
    // padlock while Logan's awake: Logan slams it shut again.
    let mut w = play(KEY, "as andead\nwalk_to 7\nexpect andead pips 1\n");
    put(&mut w, ANDEAD, 27.0, FLOOR);
    w.bodies[ANDEAD].facing = 1;
    w.heroes[ANDEAD].calm = 60;
    idle(&mut w, 2);
    let none = Some(Buttons::NONE);
    w.step(&[none, Buttons::from_letters("X"), none, none]);
    idle_until(&mut w, 15, "SMASHed", |w| w.events.iter().any(|e| e.kind == Ev::Smash));
    idle(&mut w, 2);
    assert!(says(&w, logan(&w), "NOBODY LEAVES MY CAGE, BRO!"), "{}", state(&w));
    assert!(!lever(&w, "lock") && !gate(&w, "bridge"), "{}", state(&w));
}

#[test]
fn no_back_day_in_his_cage() {
    // Behind the rack, Andead braces fine...
    let w = play(KEY, "as andead\nwalk_to 9\ntap 1\nexpect andead braced\n");
    assert!(w.heroes[ANDEAD].braced);
    // ...but not in Logan's cage (no super-jumping up past his plates).
    let src = format!("as andead\n{OVER_THE_RACK}{INTO_THE_CAGE}{AFTER_THE_BONK}walk_to 17\ntap 1\nwait 2\n");
    let w = play(KEY, &src);
    assert!(!w.heroes[ANDEAD].braced && says(&w, logan(&w), "NO BACK DAY IN MY CAGE!"), "{}", state(&w));
}

// --- Leave one out -----------------------------------------------------------------------------

#[test]
fn without_otto_nobody_reaches_the_gallery() {
    let src = format!("bench otto\n{}", strip_hero(&solution(KEY), "otto"));
    let (w, ok) = attempt(KEY, &src);
    assert!(!ok && !w.cleared && !lever(&w, "cart"), "{}", state(&w));
    assert!(w.bodies[URUK].bottom() > GALLERY + px(30), "{}", state(&w));
}

#[test]
fn without_uruk_the_frozen_plate_is_out_of_reach() {
    // Felyna's the bait and Otto freezes the plate, but nobody else jumps half as high as Uruk:
    // the frozen 45 stays out of reach (and the cart's lever is too stiff for her anyway).
    let base = format!(
        "bench uruk\nas otto\n{}as felyna\n{OVER_THE_RACK}walk_to 18\nas otto\ncast freeze plate\nas felyna\nwait 150\n",
        through(&from(&solution(KEY), "# Proffee"), "walk_to 12")
    );
    let w = play(KEY, &base);
    let p = frozen_plate(&w).unwrap_or_else(|| panic!("no frozen plate: {}", state(&w)));
    let x = to_px(w.bodies[p].cx()) as f32 / 16.0 - 0.5;
    for dx in [-0.5, -0.25, 0.0, 0.25, 0.5] {
        let src = format!("{base}walk_to {}\ntap J\nuntil grounded within 60\n", x + dx);
        let w = replay(&src, |w| assert_ne!(w.bodies[FELYNA].support, Support::Body(p as u16), "{}", state(w)));
        assert!(w.bodies[FELYNA].bottom() == FLOOR, "{}", state(&w));
    }
}

#[test]
fn without_felyna_logan_never_naps() {
    // Uruk pitches on and on, but without Felyna's gas Logan never nods off, so Andead can't get
    // near the padlock (he bounces off Logan's chest) and the cage stays shut.
    let src = strip_hero(&solution(KEY), "felyna");
    let src = format!("bench felyna\n{}hold 3 600\n{}", through(&src, "hold 3 60"), from(&src, "as andead"));
    let (w, ok) =
        trace(&src, |w| assert!(!w.bodies[logan(w)].asleep && !lever(w, "lock") && !gate(w, "bridge"), "{}", state(w)));
    assert!(!ok && !w.cleared, "{}", state(&w));
}

#[test]
fn without_andead_the_padlock_holds() {
    // Logan naps, but nobody else can open the heavy padlock, and the pit's too wide to jump,
    // even for a panther.
    let src = strip_hero(&solution(KEY), "andead").replace("tap 2                      # ANDEAD! HERE!", "#");
    let src = format!(
        "bench andead\n{}as uruk\nwalk_to 27\nface right\ntap I\ntap X\nwait 30\n\
         as felyna\ntap 3\nwalk_to 27.5\npress R\ntap J\nuntil grounded within 160\nrelease\nwait 10\n",
        through(&src, "until enemy 0 asleep")
    );
    let w = replay(&src, |w| assert!(w.bodies[FELYNA].cx() < tiles(35), "{}", state(w)));
    assert!(w.bodies[logan(&w)].asleep, "{}", state(&w));
    assert!(!lever(&w, "lock") && !gate(&w, "bridge") && !w.cleared, "{}", state(&w));
}

// --- Recovery ----------------------------------------------------------------------------------

/// Uruk calls Andead over behind the rack first, so he doesn't wander into the cage after him.
const HERE: &str = "as uruk\nwalk_to 6\ntap 2\nwait 20\n";

/// The walkthrough, with Andead already waiting behind the rack (a second "HERE!" would be "HEEL!").
fn already_here() -> String {
    let src = solution(KEY);
    let here = src.lines().find(|l| l.contains("# ANDEAD! HERE!")).unwrap();
    src.replacen(here, "", 1)
}

#[test]
fn a_plated_hero_taps_out_and_uruk_spots_them() {
    // Felyna wanders into the cage and takes a 45. She taps out, Uruk tops up at the Proffee and
    // gets her up with Swoll Aura, and they start over.
    let src = format!(
        "{HERE}as felyna\n{OVER_THE_RACK}walk_to 17\nuntil felyna downed within 400\npress J\nwait 61\nrelease\n\
         as uruk\nwalk_to 9\nexpect uruk pips 1\nwalk_to 4.5\ntap 1\nexpect felyna up\n{}",
        already_here()
    );
    assert_clears_and_keeps_refills(KEY, &src);
}

#[test]
fn a_plated_uruk_is_hauled_to_the_proffee() {
    // Uruk takes a 45 in the cage and taps out; Andead drags him to the Proffee to get him up.
    let src = format!(
        "{HERE}{OVER_THE_RACK}walk_to 17\nuntil uruk downed within 400\npress J\nwait 61\nrelease\n\
         as andead\nwalk_to 3\ntap I\nwalk_to 10\nuntil uruk up within 200\n{}",
        already_here()
    );
    assert_clears_and_keeps_refills(KEY, &src);
}

#[test]
fn shoved_off_the_gallery_uruk_climbs_back_up() {
    // Uruk dawdles on the gallery and the next plate shoves him off into the pit. The frozen
    // plate's still there: back over the rack, dodge a plate, and up again.
    let src = solution(KEY);
    let src = format!(
        "{}walk_to 27.5\nuntil uruk below 13 within 300\nuntil grounded within 120\nexpect uruk before 3\n\
         {OVER_THE_RACK}walk_to 23.5\nwalk_to 21\ntap J\nuntil grounded within 60\nexpect above 15\n\
         press R\ntap J\nuntil grounded within 80\nrelease\n{}",
        upto(&src, "walk_to 26"),
        from(&src, "walk_to 26")
    );
    assert_clears_and_keeps_refills(KEY, &src);
}

#[test]
fn a_shattered_mirror_rolls_back_in() {
    // Andead hops back out behind the rack, Uruk calls him to stay there ("HERE!": he stops at the
    // rack) and pulls the lever again: a fresh mirror.
    let src = solution(KEY);
    let src = format!(
        "{}{BACK_OVER_THE_RACK}walk_to 9\nas uruk\ntap 2\ntap I\nexpect gate mirror open\nas felyna\npress R\n{}",
        shatter(),
        from(&src, "# up onto the rack with Otto")
    );
    assert_clears_and_keeps_refills(KEY, &src);
}

#[test]
fn a_woken_logan_is_pitched_and_gassed_again() {
    // Uruk wraps up his pitch (taking him back ends it). Felyna goes panther and back right next
    // to the napping Logan: the toot wakes him. Uruk pitches again while she runs back over the
    // rack for more beans, and she gasses him again.
    let src = solution(KEY);
    let src = format!(
        "{}as uruk\nwait 1\nas felyna\ntap 3\nwait 10\ntap 3\nuntil enemy 0 awake within 10\n\
         as uruk\nhold 3 30\n\
         as felyna\n{BACK_OVER_THE_RACK}walk_to 8\nexpect felyna pips 1\n\
         as uruk\nhold 3 30\n\
         as felyna\n{OVER_THE_RACK}walk_to 18\nface left\ntap 2\nuntil enemy 0 asleep within 30\n{}",
        through(&src, "until enemy 0 asleep"),
        from(&from(&src, "until enemy 0 asleep"), "as andead")
    );
    assert_clears_and_keeps_refills(KEY, &src);
}
