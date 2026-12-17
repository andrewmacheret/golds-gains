//! 1-5 · Salmonleena: Clippy opens the crawlway through the bars, Uruk's stiff lever drops
//! Leena's shelf, Andead herds her into the crawlway from the far side of the pit, and Jimothy
//! leads Salmonela in after her. Both on the Hug Pad: fusion, and the exit opens.

mod common;

use common::*;
use whey_sim::Buttons;
use whey_sim::TickInput;
use whey_sim::body::{Body, FIRST_ENTITY, JIMOTHY, Npc};
use whey_sim::fixed::*;
use whey_sim::heroes::{ANDEAD, FELYNA, OTTO, URUK};
use whey_sim::world::{Ev, World};

const KEY: &str = "09_salmonleena";

fn npc(w: &World, who: Npc) -> Option<usize> {
    (FIRST_ENTITY..w.bodies.len()).find(|&i| w.bodies[i].alive && w.bodies[i].npc() == Some(who))
}

fn leena(w: &World) -> &Body {
    &w.bodies[npc(w, Npc::Leena).expect("Leena")]
}

fn salmonela(w: &World) -> &Body {
    &w.bodies[npc(w, Npc::Salmonela).expect("Salmonela")]
}

fn lever(w: &World, id: &str) -> bool {
    w.levers.iter().find(|l| l.id == id).unwrap_or_else(|| panic!("no lever {id}")).on
}

fn at_spawn(b: &Body) -> bool {
    b.grounded && (b.x, b.y) == b.spawn
}

/// On the floor strip under the shelf, between the crawlway mouth and the pit.
fn on_the_strip(b: &Body) -> bool {
    b.grounded && b.bottom() == tiles(19) && b.x >= tiles(17) && b.right() <= tiles(19)
}

/// In the chamber at the end of the crawlway, down the step a globold can't climb back up.
fn in_the_crawlway(b: &Body) -> bool {
    b.grounded && b.bottom() == tiles(20) && b.right() <= tiles(16)
}

/// Up on the gym floor, left of the strip.
fn on_the_gym_floor(b: &Body) -> bool {
    b.grounded && b.bottom() == tiles(17) && b.x < tiles(17)
}

/// Over the pit on the far side.
fn on_the_far_side(b: &Body) -> bool {
    b.grounded && b.bottom() == tiles(18) && b.right() > tiles(21)
}

/// Standing on the perch by the shelf lever.
fn on_the_perch(b: &Body) -> bool {
    b.grounded && b.bottom() == tiles(13) && b.right() > tiles(18)
}

/// The shelf comes down with Andead still on the near side: left to himself he tags along
/// after Uruk to the edge of the block, right above where Leena lands.
fn trap(src: &str) -> String {
    upto(src, "as andead") + &through(&from(src, "as uruk"), "expect lever shelf on")
}

/// Step with every hero left to themselves; returns how many times Leena fell in the pit.
fn leena_pits(w: &mut World, ticks: u32) -> usize {
    let li = npc(w, Npc::Leena).unwrap();
    let mut n = 0;
    for _ in 0..ticks {
        w.step(&[None; 4]);
        n += w.events.iter().filter(|e| e.kind == Ev::Pit(li as u16)).count();
    }
    n
}

/// Stepping input for one hero.
fn hold(w: &mut World, h: usize, b: Buttons, n: u32) {
    for _ in 0..n {
        let mut t: TickInput = [Some(Buttons::NONE); 4];
        t[h] = Some(b);
        w.step(&t);
    }
}

/// Put a body on the perch, right at the shelf lever.
fn at_the_lever(w: &mut World, i: usize) {
    let b = &mut w.bodies[i];
    b.x = tiles(19) + px(8) - b.w * SUB / 2;
    b.y = tiles(13) - px(b.h);
    b.vx = 0;
    b.vy = 0;
}

/// Jump towards `dir` until the hero's centre passes tile `x`, then land.
fn hop(who: &str, dir: char, x: f32) -> String {
    let until = if dir == 'R' { "past" } else { "before" };
    format!("as {who}\ntap J\npress {dir}\nuntil {who} {until} {x} within 60\nrelease\nuntil grounded within 60\n")
}

/// Jump at the perch (to the right), holding right until they land somewhere.
fn leap(who: &str) -> String {
    format!("face right\npress R\nuntil {who} past 16.3 within 90\ntap J\nuntil {who} grounded within 120\nrelease\n")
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
fn they_fuse_on_the_hug_pad_and_that_opens_the_exit() {
    let src = solution(KEY);
    // Herded in: Leena's down in the crawlway, Salmonela hasn't budged, and the exit's shut.
    let w = play(KEY, &upto(&src, "Jimothy! Go!"));
    assert!(in_the_crawlway(leena(&w)) && at_spawn(salmonela(&w)));
    assert!(!w.fused && !w.gate_open("exit"));
    // Jimothy brings Salmonela in after her: one hobglobold, standing tall in the chamber.
    let w = play(KEY, &through(&src, "until gate exit open"));
    assert!(w.fused && npc(&w, Npc::Leena).is_none() && npc(&w, Npc::Salmonela).is_none());
    let s = &w.bodies[npc(&w, Npc::Salmonleena).expect("Salmonleena")];
    assert!(in_the_crawlway(s) && (s.w, s.h) == Npc::Salmonleena.size());
}

// --- Shortcut blockers -------------------------------------------------------------------------

#[test]
fn dropping_the_shelf_with_andead_nearby_runs_leena_into_the_pit() {
    let src = solution(KEY);
    let mut w = play(KEY, &trap(&src));
    let a = &w.bodies[ANDEAD];
    assert!(a.grounded && a.bottom() == tiles(17) && a.right() > tiles(16), "Andead's at the edge of the block");
    // She lands right under him and bolts the wrong way, into the pit. Back on her spot with no
    // shelf under it, she drops, sees him, and bolts again.
    let pits = leena_pits(&mut w, 600);
    assert!(pits >= 3, "Leena fell in {pits} times");
    assert!(!w.fused && !w.gate_open("exit") && leena(&w).x >= tiles(17));
}

#[test]
fn only_globolds_and_jimothy_fit_the_crawlway() {
    // The mouth is one tile high. Every hero (and the panther) walks down to it and pushes in;
    // the solution shows Jimothy and both globolds going through.
    let src = solution(KEY);
    let open = through(&src, "Clippy goes home");
    let panther = "tap 3\nwait 30\nexpect panther\n";
    for (who, h, form) in [
        ("uruk", URUK, ""),
        ("andead", ANDEAD, ""),
        ("otto", OTTO, ""),
        ("felyna", FELYNA, ""),
        ("felyna", FELYNA, panther),
    ] {
        let w = play(KEY, &format!("{open}as {who}\n{form}walk_to 17.5\npress L\nwait 40\nrelease\n"));
        let b = &w.bodies[h];
        assert!(w.gate_open("crawl") && b.grounded && b.bottom() == tiles(19) && b.x >= tiles(17), "{who} {form}");
    }
}

#[test]
fn only_uruk_jumps_up_to_the_shelf_lever() {
    // Andead has the muscle for the stiff lever but not the jump. Running jumps from along the
    // block, and Otto and Felyna off Andead's braced back too.
    for (who, h) in [("andead", ANDEAD), ("felyna", FELYNA), ("otto", OTTO)] {
        for run in [12.0, 14.5, 16.0] {
            let w = play(KEY, &format!("as {who}\nwalk_to {run}\n{}", leap(who)));
            assert!(!on_the_perch(&w.bodies[h]), "{who} from {run}");
        }
    }
    let w = play(KEY, &format!("as felyna\ntap 3\nwait 30\nexpect panther\nwalk_to 14\n{}", leap("felyna")));
    assert!(!on_the_perch(&w.bodies[FELYNA]), "the panther");
    let brace = "as andead\nwalk_to 16\ntap 1\nwait 10\nexpect braced\n";
    for (who, h) in [("felyna", FELYNA), ("otto", OTTO)] {
        let up = format!(
            "{brace}as {who}\nwalk_to 14.5\n{}expect {who} on andead\nface right\ntap J\npress R\nuntil grounded within 120\nrelease\n",
            hop(who, 'R', 16.0)
        );
        assert!(!on_the_perch(&play(KEY, &up).bodies[h]), "{who} off Andead");
    }
    // Uruk makes it from a standstill.
    let w = play(KEY, "as uruk\nwalk_to 16\nface right\ntap J\npress R\nuntil grounded within 90\nrelease\n");
    assert!(on_the_perch(&w.bodies[URUK]));
}

#[test]
fn the_shelf_lever_is_rusted_stiff() {
    // Right at the lever, only Uruk and Andead budge it (which is why the perch is out of
    // Andead's reach).
    for (h, budges) in [(OTTO, false), (FELYNA, false), (ANDEAD, true), (URUK, true)] {
        let mut w = World::new(&def(KEY));
        at_the_lever(&mut w, h);
        hold(&mut w, h, Buttons::NONE, 10);
        assert!(on_the_perch(&w.bodies[h]), "hero {h} on the perch");
        hold(&mut w, h, Buttons::INTERACT, 1);
        hold(&mut w, h, Buttons::NONE, 10);
        assert_eq!(lever(&w, "shelf"), budges, "hero {h}");
    }
    // Clippy flies up to it: too stiff.
    play(
        KEY,
        "as otto\nwalk_to 6\nwalk_to 16\ntap 3\npress R\nuntil clippy past 19 within 200\nrelease\npress U\n\
         until clippy above 12.2 within 120\nrelease\ntap I\nwait 10\nexpect lever shelf off\n",
    );
    // So is Jimothy, set down right beside it.
    let mut w = World::new(&def(KEY));
    hold(&mut w, FELYNA, Buttons::INTERACT, 1);
    hold(&mut w, FELYNA, Buttons::NONE, 5);
    assert!(w.bodies[JIMOTHY].alive, "Jimothy is out");
    at_the_lever(&mut w, JIMOTHY);
    hold(&mut w, FELYNA, Buttons::NONE, 10);
    assert!(on_the_perch(&w.bodies[JIMOTHY]));
    hold(&mut w, FELYNA, Buttons::INTERACT, 1);
    hold(&mut w, FELYNA, Buttons::NONE, 10);
    assert!(!lever(&w, "shelf"));
}

#[test]
fn the_bars_keep_jimothy_from_the_crawlway_lever() {
    // He runs at the bars and leaps, from every spot along the run-up: he bounces off them (and
    // down the drain in front), never through.
    for k in 0..40 {
        let mut w = World::new(&def(KEY));
        hold(&mut w, FELYNA, Buttons::INTERACT, 1);
        hold(&mut w, FELYNA, Buttons::NONE, 5);
        assert!(w.bodies[JIMOTHY].alive, "Jimothy is out");
        for t in 0..120 {
            let b = if t == k { Buttons::LEFT | Buttons::JUMP } else { Buttons::LEFT };
            hold(&mut w, FELYNA, b, 1);
            let j = &w.bodies[JIMOTHY];
            assert!(!j.alive || j.x >= tiles(5) || j.y >= tiles(17), "Jimothy got through the bars (jump at {k})");
        }
        hold(&mut w, FELYNA, Buttons::INTERACT, 1);
        hold(&mut w, FELYNA, Buttons::NONE, 10);
        assert!(!lever(&w, "crawl") && !w.gate_open("crawl"));
    }
}

#[test]
fn only_andead_scares_leena_and_only_jimothy_leads_salmonela() {
    let src = solution(KEY);
    let dropped = through(&src, "expect lever shelf on") + "wait 40\n";
    let w = play(KEY, &dropped);
    let spot = (leena(&w).x, leena(&w).y);
    assert!(on_the_strip(leena(&w)), "Leena's down on the floor");
    assert!(at_spawn(salmonela(&w)), "four heroes walked past Salmonela");
    // Uruk drops down beside Leena, Otto and the panther crowd her too, and nobody moves.
    let crowd = "as uruk\nwalk_to 17\nuntil uruk grounded within 60\nwait 30\nas otto\nwalk_to 17.5\nwait 30\n\
                 as felyna\ntap 3\nwait 30\nexpect panther\nwalk_to 17.5\npress L\nwait 30\nrelease\n";
    let w = play(KEY, &format!("{dropped}{crowd}"));
    assert!(on_the_strip(leena(&w)) && (leena(&w).x, leena(&w).y) == spot);
    assert!(at_spawn(salmonela(&w)) && !w.fused);
}

// --- Every hero has a job ----------------------------------------------------------------------

#[test]
fn every_hero_is_essential() {
    let src = solution(KEY);
    // No Otto: no charge, no Clippy through the bars, so the crawlway stays shut. Andead pins
    // Leena against the gate, and Jimothy can't get in either.
    let (w, ok) = attempt(KEY, &format!("bench otto\n{}", strip_hero(&src, "otto")));
    assert!(!ok && !w.gate_open("crawl") && !w.fused);
    assert!(on_the_strip(leena(&w)) && leena(&w).x == tiles(17), "Leena's backed up against the gate");
    // No Uruk: nobody gets up to the stiff lever, so Leena never leaves her shelf.
    let (w, ok) = attempt(KEY, &format!("bench uruk\n{}", strip_hero(&src, "uruk")));
    assert!(!ok && !lever(&w, "shelf") && !w.fused);
    assert!(at_spawn(leena(&w)) && in_the_crawlway(salmonela(&w)));
    // No Andead: Leena sits on the floor where she lands, Salmonela waits alone on the pad.
    let (w, ok) = attempt(KEY, &format!("bench andead\n{}", strip_hero(&src, "andead")));
    assert!(!ok && lever(&w, "shelf") && !w.fused);
    assert!(on_the_strip(leena(&w)) && in_the_crawlway(salmonela(&w)));
    // No Felyna: no Jimothy, and Salmonela never leaves her spot.
    let (w, ok) = attempt(KEY, &format!("bench felyna\n{}", strip_hero(&src, "felyna")));
    assert!(!ok && !w.fused && !w.gate_open("exit"));
    assert!(in_the_crawlway(leena(&w)) && at_spawn(salmonela(&w)));
}

// --- Botches -----------------------------------------------------------------------------------

#[test]
fn the_shelf_lever_puts_the_shelf_back_for_another_go() {
    // After the trap, Uruk pulls the lever back: Leena's next trip out of the pit lands her on
    // her shelf. Then the usual way: Andead to the far side, shelf down, herd her in.
    let src = solution(KEY);
    let raise = trap(&src) + "as uruk\ntap I\nexpect lever shelf off\nwait 200\n";
    let w = play(KEY, &raise);
    assert!(at_spawn(leena(&w)), "Leena's back on her shelf");
    let again = format!(
        "{raise}{}as uruk\ntap I\nexpect lever shelf on\nwait 40\nas andead\n{}",
        through(&from(&src, "as andead"), "expect braced"),
        from(&src, "back up")
    );
    assert_clears_and_keeps_refills(KEY, &again);
}

#[test]
fn walking_andead_away_ends_the_pit_loop_and_the_drain_sends_leena_home() {
    // Or take Andead off to the far side. She stops bolting, but his trip over the pit sends her
    // last bolt left, up onto the gym floor. Uruk puts the shelf back, Andead chases her down
    // the drain by the bars, and she pops back up on her shelf for another go.
    let src = solution(KEY);
    let away = trap(&src) + &through(&from(&src, "as andead"), "expect braced") + "wait 50\n";
    let w = play(KEY, &away);
    let spot = (leena(&w).x, leena(&w).y);
    assert!(on_the_gym_floor(leena(&w)), "Leena's up on the gym floor");
    let w = play(KEY, &format!("{away}wait 200\n"));
    assert_eq!((leena(&w).x, leena(&w).y), spot, "and stays put");
    let home = format!(
        "{away}as uruk\ntap I\nexpect lever shelf off\nas andead\ntap 1\npress L\nuntil before 20.6 within 200\n\
         tap J\nuntil grounded within 90\nrelease\ntap J\npress L\nuntil grounded within 90\nrelease\nwalk_to 8\nwait 60\n"
    );
    assert!(at_spawn(leena(&play(KEY, &home))), "Leena's back on her shelf");
    let again = format!(
        "{home}{}as uruk\ntap I\nexpect lever shelf on\nwait 40\nas andead\n{}",
        through(&from(&src, "as andead"), "expect braced"),
        from(&src, "back up")
    );
    assert_clears_and_keeps_refills(KEY, &again);
}

#[test]
fn leena_bolting_onto_the_far_side_gets_walked_back_round() {
    // Andead hops at the edge just as she pops back up: she sails over the pit and sits on the
    // far side. Shelf back up; Andead crosses, corners her at the exit step, hops up past her,
    // and walks her back off the edge into the pit and home.
    let src = solution(KEY);
    let bolt = trap(&src) + "as andead\ntap J\nwait 100\n";
    assert!(on_the_far_side(leena(&play(KEY, &bolt))), "Leena's on the far side");
    let corner = format!(
        "{bolt}as uruk\ntap I\nexpect lever shelf off\nas andead\nwalk_to 17\npress R\nuntil past 18.2 within 60\n\
         tap J\nuntil grounded within 90\nrelease\nwalk_to 29.4\n"
    );
    let w = play(KEY, &corner);
    assert!(on_the_far_side(leena(&w)) && leena(&w).right() == tiles(31), "backed up against the step");
    let home = format!("{corner}press R\ntap J\nuntil grounded within 60\nrelease\nwalk_to 22\nwait 60\n");
    assert!(at_spawn(leena(&play(KEY, &home))), "Leena's back on her shelf");
    let again = format!(
        "{home}walk_to 26\ntap 1\nexpect braced\nas uruk\ntap I\nexpect lever shelf on\nwait 40\nas andead\n{}",
        from(&src, "back up")
    );
    assert_clears_and_keeps_refills(KEY, &again);
}

#[test]
fn salmonela_led_into_the_pit_comes_back_to_her_spot() {
    // Jimothy runs on past the crawlway and over the edge; Salmonela follows him in. She's back
    // where she started, so Felyna summons him again and has another go.
    let src = solution(KEY);
    let botch = "press R\nuntil jimothy past 19.5 within 60\nrelease\nwait 150\n";
    let w = play(KEY, &(through(&src, "until jimothy grounded") + botch));
    assert!(at_spawn(salmonela(&w)) && !w.bodies[JIMOTHY].alive);
    let retry = format!(
        "{botch}tap I\npress R\nuntil jimothy below 16.5 within 200\nrelease\nuntil jimothy grounded within 60\n"
    );
    assert_clears_and_keeps_refills(KEY, &after(&src, "until jimothy grounded", &retry));
}

#[test]
fn sending_jimothy_home_early_means_fetching_salmonela_again() {
    // Jimothy goes home halfway. Salmonela stops where she is; Felyna walks over, summons him
    // again beside her, and he leads her in.
    let src = solution(KEY);
    let early = "tap 3\nwait 30\nwalk_to 15\ntap I\npress R\nuntil jimothy below 16.5 within 200\nrelease\n\
                 until jimothy grounded within 60\n";
    assert_clears_and_keeps_refills(KEY, &after(&src, "until jimothy grounded", early));
}

#[test]
fn herding_leena_before_the_gate_opens_pins_her_until_it_does() {
    // Andead herds Leena before Otto's opened the crawlway: she backs up against the gate and
    // waits there. Clippy opens it, and in she goes.
    let src = solution(KEY);
    let otto = from(&upto(&src, "as andead"), "as otto");
    let herd = through(&from(&src, "as andead"), "wait 60");
    let w = play(KEY, &herd);
    assert!(!w.gate_open("crawl") && on_the_strip(leena(&w)) && leena(&w).x == tiles(17));
    assert_clears_and_keeps_refills(KEY, &format!("{herd}{otto}{}", from(&src, "as felyna")));
}

#[test]
fn jimothy_and_salmonela_can_go_in_first() {
    // Salmonela waits on the pad with Jimothy until Andead herds Leena in to join her.
    let src = solution(KEY);
    let otto = upto(&src, "as andead");
    let andead = through(&from(&src, "as andead"), "expect braced");
    let felyna =
        format!("as felyna\n{}release\nwait 30\n", through(&from(&src, "Jimothy! Go!"), "until jimothy before 14"));
    let uruk = through(&from(&src, "as uruk"), "wait 40");
    let herd = format!("as andead\n{}", through(&from(&src, "back up"), "wait 60"));
    let w = play(KEY, &format!("{otto}{andead}{felyna}"));
    assert!(in_the_crawlway(salmonela(&w)) && !w.fused);
    let rest = format!("as felyna\n{}", from(&src, "until gate exit open"));
    assert_clears_and_keeps_refills(KEY, &format!("{otto}{andead}{felyna}{uruk}{herd}{rest}"));
}
