//! Focused mechanic tests on tiny hand-built rooms.

use whey_sim::body::{self, FIRST_ENTITY, Form, Support};
use whey_sim::enemies;
use whey_sim::fixed::*;
use whey_sim::heroes::{ANDEAD, FELYNA, OTTO, URUK};
use whey_sim::tiles::Tile;
use whey_sim::world::{Charge, Ev, PIP_MAX, Refill, Target};
use whey_sim::*;

const N: Buttons = Buttons::NONE;

/// A test room with every hero already charged, so mechanic tests can cast straight away.
fn room(tiles: &str, entities: &str) -> World {
    let mut w = empty_room(tiles, entities);
    for hero in &mut w.heroes {
        hero.pips = PIP_MAX;
    }
    w
}

/// A test room as the game loads it: every hero starts empty.
fn empty_room(tiles: &str, entities: &str) -> World {
    let text = format!("Room(name: \"T\", tiles: r#\"\n{tiles}\n\"#, entities: [{entities}])");
    World::new(&RoomDef::parse(&text, "t").unwrap())
}

/// Everyone claimed and idle, except `hero` who holds `b`.
fn inp(hero: usize, b: Buttons) -> TickInput {
    let mut t = [Some(N); 4];
    t[hero] = Some(b);
    t
}

fn run(w: &mut World, n: u32, t: TickInput) {
    for _ in 0..n {
        w.step(&t);
    }
}

fn tap(w: &mut World, hero: usize, b: Buttons) {
    w.step(&inp(hero, b));
    w.step(&inp(hero, N));
}

fn idle(w: &mut World, n: u32) {
    run(w, n, [Some(N); 4]);
}

fn saw(w: &World, f: impl Fn(&Ev) -> bool) -> bool {
    w.events.iter().any(|e| f(&e.kind))
}

const FLAT: &str = "\
########################################
#                                      #
#                                      #
#                                      #
#                                      #
#                                      #
#                                      #
#                                      #
#                                      #
#  U     A     F     O              e  #
########################################";

#[test]
fn heroes_settle_on_the_floor() {
    let mut w = room(FLAT, "Exit(at: 'e')");
    idle(&mut w, 20);
    for (i, b) in w.bodies.iter().take(4).enumerate() {
        assert!(b.grounded, "hero {i} grounded");
        assert_eq!(b.bottom(), tiles(10), "hero {i} feet on row 10");
        assert!(matches!(b.support, Support::Tile(..)));
    }
}

#[test]
fn jump_heights_match_the_design() {
    let mut w = room(FLAT, "Exit(at: 'e')");
    idle(&mut w, 5);
    for i in 0..4 {
        let y0 = w.bodies[i].y;
        let mut top = y0;
        w.step(&inp(i, Buttons::JUMP));
        for _ in 0..90 {
            w.step(&inp(i, N));
            top = top.min(w.bodies[i].y);
        }
        let peak = to_px(y0 - top);
        assert!(w.bodies[i].grounded);
        // Uruk clears 4 tiles; everyone else clears 2 but not 3.
        if i == URUK {
            assert!((64..80).contains(&peak), "uruk {peak}");
        } else {
            assert!((34..48).contains(&peak), "hero {i} {peak}");
        }
    }
}

#[test]
fn walking_into_a_pit_returns_a_hero_to_the_start_unhurt() {
    let tiles_ = "\
##############
#           e#
#            #
#UAFO        #
#######  #####";
    let mut w = room(tiles_, "Exit(at: 'e')");
    idle(&mut w, 5);
    let mut fell = false;
    for _ in 0..200 {
        w.step(&inp(URUK, Buttons::RIGHT));
        if saw(&w, |e| matches!(e, Ev::Pit(0))) {
            fell = true;
            break;
        }
    }
    assert!(fell);
    idle(&mut w, 30);
    assert!(!w.heroes[URUK].downed, "a pit isn't a hit");
    assert!(w.bodies[URUK].grounded);
    assert_eq!(w.bodies[URUK].x, w.bodies[URUK].spawn.0, "back where he started");
}

#[test]
fn uruk_carries_a_45_and_always_sets_it_down() {
    let tiles_ = "\
########################################
#                                      #
#                                      #
#                                      #
#                                      #
#  Up    A         F     O          e  #
########################################";
    let mut w = room(tiles_, "Exit(at: 'e'), Plate(at: 'p', lb: 45)");
    idle(&mut w, 5);
    let plate = FIRST_ENTITY;
    assert_eq!(w.bodies[plate].weight, 450);
    let x0 = w.bodies[plate].x;
    w.bodies[URUK].facing = 1;
    tap(&mut w, URUK, Buttons::INTERACT);
    assert_eq!(w.bodies[URUK].carrying, Some(plate as u16), "45 lb is nothing to Uruk");
    idle(&mut w, 2);
    assert!(w.bodies[plate].bottom() <= w.bodies[URUK].y + px(1));
    // Always rerack your weights: even a full-power throw just sets the plate down in front.
    w.heroes[URUK].power = 3;
    tap(&mut w, URUK, Buttons::INTERACT);
    assert_eq!(w.bodies[URUK].carrying, None);
    idle(&mut w, 120);
    assert!(w.bodies[plate].grounded && w.bodies[plate].bottom() == w.bodies[URUK].bottom());
    let gap = w.bodies[plate].x - w.bodies[URUK].right();
    assert!(gap.abs() <= px(1), "set down {} px from his front", to_px(gap));
    assert!((w.bodies[plate].x - x0).abs() < tiles(1));
}

#[test]
fn andead_never_lifts_and_nobody_lifts_andead() {
    let tiles_ = "\
########################################
#                                      #
#                                      #
#                                      #
#                                      #
#  UA  pF              O            e  #
########################################";
    let mut w = room(tiles_, "Exit(at: 'e'), Plate(at: 'p', lb: 5)");
    idle(&mut w, 5);
    w.bodies[URUK].facing = 1;
    tap(&mut w, URUK, Buttons::INTERACT);
    assert_eq!(w.bodies[URUK].carrying, None, "320 lb is too much even for Uruk");
    for target in [FIRST_ENTITY, FELYNA] {
        let x = w.bodies[target].x - tiles(1);
        w.bodies[ANDEAD].x = x;
        w.bodies[ANDEAD].facing = 1;
        idle(&mut w, 2);
        tap(&mut w, ANDEAD, Buttons::INTERACT);
        idle(&mut w, 2);
        assert_eq!(w.bodies[ANDEAD].carrying, None, "Andead doesn't lift ({target})");
        assert!(w.bodies[target].carried_by.is_none());
    }
}

const SCALE_ROOM: &str = "\
########################################
#                         ##           #
#                         ##           #
#    pq                   d            #
#    s      U  A  F  O              e  #
########################################";

fn scale_room(plates: &str) -> World {
    room(
        SCALE_ROOM,
        &format!(
            "Exit(at: 'e'), Scale(at: 's', id: \"s\", width: 2), {plates}, \
             Gate(at: 'd', id: \"door\", size: (2, 2), mode: Door, cond: ScaleExact(\"s\", 70.0))"
        ),
    )
}

#[test]
fn scale_reads_stacked_weight_and_opens_an_exact_door() {
    let mut w = scale_room("Plate(at: 'p', lb: 45), Plate(at: 'q', lb: 25)");
    idle(&mut w, 30);
    assert_eq!(w.scale_reading("s"), Some(700));
    assert!(w.gate_open("door"));
    assert!(matches!(w.grid.get(26, 3), Tile::DoorOpen(_)));
}

#[test]
fn wrong_weight_keeps_the_door_shut() {
    let mut w = scale_room("Plate(at: 'p', lb: 45)");
    idle(&mut w, 30);
    assert_eq!(w.scale_reading("s"), Some(450));
    assert!(!w.gate_open("door"));
    assert!(matches!(w.grid.get(26, 3), Tile::DoorClosed(_)));
}

#[test]
fn super_jump_off_braced_andead() {
    let tiles_ = "\
####################
#                  #
#                  #
#                  #
#                  #
#                  #
#                  #
#                  #
#                  #
#                  #
#                  #
#                  #
#                  #
#                  #
#                  #
#   UA   F  O   e  #
####################";
    let mut w = room(tiles_, "Exit(at: 'e')");
    idle(&mut w, 5);
    tap(&mut w, ANDEAD, Buttons::A1);
    assert!(w.heroes[ANDEAD].braced);
    // Uruk hops onto Andead's back.
    w.step(&inp(URUK, Buttons::JUMP | Buttons::RIGHT));
    run(&mut w, 8, inp(URUK, Buttons::RIGHT));
    idle(&mut w, 60);
    assert_eq!(w.bodies[URUK].support, Support::Body(ANDEAD as u16), "uruk stands on andead");
    let y0 = w.bodies[URUK].y;
    let mut top = y0;
    w.step(&inp(URUK, Buttons::JUMP));
    assert!(saw(&w, |e| matches!(e, Ev::SuperJump(_))));
    for _ in 0..40 {
        w.step(&inp(URUK, N));
        top = top.min(w.bodies[URUK].y);
    }
    let h = to_px(y0 - top);
    assert!((152..170).contains(&h), "super jump {h} px");
}

#[test]
fn only_uruk_can_super_jump_off_andeads_back() {
    let tiles_ = "\
####################
#                  #
#                  #
#                  #
#                  #
#                  #
#                  #
#                  #
#                  #
#                  #
#                  #
#    A   F  O U e  #
####################";
    for h in [FELYNA, OTTO] {
        let mut w = room(tiles_, "Exit(at: 'e')");
        idle(&mut w, 5);
        tap(&mut w, ANDEAD, Buttons::A1);
        assert!(w.heroes[ANDEAD].braced);
        let a = w.bodies[ANDEAD].clone();
        w.bodies[h].x = a.x + a.w * 128 - w.bodies[h].w * 128;
        w.bodies[h].y = a.y - w.bodies[h].h * 256 - px(2);
        idle(&mut w, 30);
        assert_eq!(w.bodies[h].support, Support::Body(ANDEAD as u16), "hero {h} stands on Andead");
        w.events.clear();
        let y0 = w.bodies[h].y;
        let mut top = y0;
        w.step(&inp(h, Buttons::JUMP));
        for _ in 0..40 {
            w.step(&inp(h, N));
            top = top.min(w.bodies[h].y);
        }
        assert!(!saw(&w, |e| matches!(e, Ev::SuperJump(_))), "hero {h} got a super-jump");
        assert!(to_px(y0 - top) < 50, "hero {h} jumped {} px", to_px(y0 - top));
    }
}

#[test]
fn fartflame_burns_the_web_behind_her_not_in_front() {
    let tiles_ = "\
########################################
#                                      #
#                                      #
#                                      #
#                                      #
#                                      #
#                                      #
#                                      #
#                                      #
#  U  A     w F w     O             e  #
########################################";
    let web = |w: &World, tx| w.grid.get(tx, 9) == Tile::Web;
    let mut w = room(tiles_, "Exit(at: 'e')");
    idle(&mut w, 5);
    w.bodies[FELYNA].facing = 1;
    tap(&mut w, FELYNA, Buttons::A1);
    idle(&mut w, 5);
    assert!(!web(&w, 12), "the web behind her burns");
    assert!(web(&w, 16), "the web in front survives");
    w.heroes[FELYNA].pips = PIP_MAX;
    w.bodies[FELYNA].facing = -1;
    idle(&mut w, 30);
    tap(&mut w, FELYNA, Buttons::A1);
    idle(&mut w, 5);
    assert!(!web(&w, 16), "facing the other way burns the other web");
}

#[test]
fn sleeping_gas_hangs_behind_her() {
    let mut w = room(FLAT, "Exit(at: 'e')");
    idle(&mut w, 5);
    w.bodies[FELYNA].facing = 1;
    let cx = w.bodies[FELYNA].cx();
    tap(&mut w, FELYNA, Buttons::A2);
    assert!(w.clouds.iter().all(|c| c.x < cx), "the cloud is behind her");
}

#[test]
fn reverting_to_elf_toots_and_wakes_a_sleeping_rat() {
    let tiles_ = "\
########################################
#                                      #
#                                      #
#                                      #
#  U  A  F    r                   O e  #
########################################";
    let mut w = room(tiles_, "Exit(at: 'e'), Rat(at: 'r', asleep: true)");
    idle(&mut w, 5);
    let rat = FIRST_ENTITY;
    assert!(w.bodies[rat].asleep);
    tap(&mut w, FELYNA, Buttons::A3);
    assert_eq!(w.heroes[FELYNA].form, Form::Panther);
    idle(&mut w, 5);
    assert!(w.bodies[rat].asleep, "shifting into an animal is quiet");
    w.step(&inp(FELYNA, Buttons::A3 | Buttons::DOWN));
    assert_eq!(w.heroes[FELYNA].form, Form::Elf);
    assert!(saw(&w, |e| matches!(e, Ev::Toot(_))));
    assert!(!w.bodies[rat].asleep, "the toot wakes the rat");
}

#[test]
fn andead_charges_an_awake_rat_through_a_mirror() {
    let tiles_ = "\
########################################
#                                      #
#                                      #
#              M                  #    #
#  U  A        M   r              # FOe#
########################################";
    let mut w = room(tiles_, "Exit(at: 'e'), Rat(at: 'r', facing: Left)");
    let rat = FIRST_ENTITY;
    idle(&mut w, 2);
    assert!(matches!(w.heroes[ANDEAD].charge, Charge::Windup(_)));
    idle(&mut w, 120);
    assert_eq!(w.grid.get(15, 3), Tile::Empty, "mirror shattered");
    assert_eq!(w.grid.get(15, 4), Tile::Empty);
    assert!(w.bodies[rat].alive && w.bodies[rat].asleep, "rat knocked out cold");
    assert_eq!(w.heroes[ANDEAD].charge, Charge::Idle);
}

#[test]
fn otto_flees_from_a_rat() {
    let tiles_ = "\
########################################
#                                      #
#  U  A  F         #      O   r      e #
########################################";
    let mut w = room(tiles_, "Exit(at: 'e'), Rat(at: 'r', facing: Left)");
    let x0 = w.bodies[OTTO].x;
    let mut fled = false;
    for _ in 0..120 {
        idle(&mut w, 1);
        fled |= w.heroes[OTTO].fleeing;
    }
    assert!(fled);
    assert!(w.bodies[OTTO].x < x0 - tiles(1), "otto ran away");
}

#[test]
fn a_cornered_otto_goes_down_to_one_punch() {
    let tiles_ = "\
########################################
#        #                             #
#O   r   #  U  A  F                 e  #
########################################";
    let mut w = room(tiles_, "Exit(at: 'e'), Rat(at: 'r', facing: Left)");
    let mut downed = false;
    for _ in 0..240 {
        idle(&mut w, 1);
        downed |= w.heroes[OTTO].downed;
    }
    assert!(downed);
}

#[test]
fn same_inputs_same_world() {
    let script: Vec<TickInput> = (0..600u32)
        .map(|t| {
            let mut i = [Some(N); 4];
            i[URUK] = Some(if t % 90 < 40 { Buttons::RIGHT } else { Buttons::LEFT | Buttons::JUMP });
            i[FELYNA] = Some(if t % 200 == 50 { Buttons::ATTACK } else { Buttons::LEFT });
            i
        })
        .collect();
    let tiles_ = "\
########################################
#                                      #
#                                      #
#        =====                         #
#  U  A  F    p   r         O      e   #
########################################";
    let ents = "Exit(at: 'e'), Plate(at: 'p', lb: 5), Rat(at: 'r')";
    let mut a = room(tiles_, ents);
    let mut b = room(tiles_, ents);
    for t in &script {
        a.step(t);
        b.step(t);
    }
    assert_eq!(a.hash(), b.hash());
    assert_eq!(a.tick, 600);
}

// --- Resources -------------------------------------------------------------------------

/// Hold `b` for `hero` until `done` (or panic after `max` ticks).
fn hold_until(w: &mut World, hero: usize, b: Buttons, max: u32, done: impl Fn(&World) -> bool) {
    for _ in 0..max {
        if done(w) {
            return;
        }
        w.step(&inp(hero, b));
    }
    panic!("gave up after {max} ticks");
}

/// Stand `hero` on the static refill at tile column `tx`.
fn stand_on(w: &mut World, hero: usize, tx: i32) {
    let b = &mut w.bodies[hero];
    b.x = tiles(tx) + tiles(1) / 2 - b.w * 128;
    b.vx = 0;
}

#[test]
fn a_spent_unit_comes_back_from_the_same_beans() {
    let mut w = empty_room(&FLAT.replace("F     O", "F   s O"), "Exit(at: 'e'), Refill(at: 's', item: Beans)");
    idle(&mut w, 20);
    assert_eq!(w.heroes[FELYNA].pips, 0, "she starts the room empty");
    w.step(&inp(FELYNA, Buttons::A1));
    assert!(saw(&w, |e| matches!(e, Ev::Fizzle)), "no fizzle");
    assert!(!saw(&w, |e| matches!(e, Ev::Flame)), "flamed on empty");
    idle(&mut w, 30);
    for round in 0..3 {
        hold_until(&mut w, FELYNA, Buttons::RIGHT, 120, |w| w.heroes[FELYNA].pips == PIP_MAX);
        assert!(saw(&w, |e| matches!(e, Ev::Belch(_))), "round {round}: she belches as she eats");
        hold_until(&mut w, FELYNA, Buttons::LEFT, 120, |w| w.bodies[FELYNA].cx() < tiles(17));
        idle(&mut w, 30);
        tap(&mut w, FELYNA, Buttons::A1);
        assert_eq!(w.heroes[FELYNA].pips, 0, "round {round}: a spell spends the unit");
        idle(&mut w, 30);
    }
    assert_eq!(w.statics.len(), 1, "the beans are still there");
    assert_eq!(PIP_MAX, 1, "every hero holds one unit");
}

#[test]
fn every_refill_charges_exactly_the_heroes_it_names_every_time() {
    let tiles_ = FLAT.replace("O              e", "O     r        e");
    for item in Refill::ALL {
        let mut w = empty_room(&tiles_, &format!("Exit(at: 'e'), Refill(at: 'r', item: {item:?})"));
        idle(&mut w, 10);
        for round in 0..3 {
            for h in 0..4 {
                stand_on(&mut w, h, 27);
            }
            idle(&mut w, 2);
            for (h, hero) in w.heroes.iter().enumerate() {
                let want = if item.charges(h) { PIP_MAX } else { 0 };
                assert_eq!(hero.pips, want, "{item:?} round {round}: hero {h}");
            }
            for h in 0..4 {
                w.heroes[h].pips = 0;
                w.bodies[h].x = tiles(3 + h as i32 * 4);
            }
            idle(&mut w, 30);
        }
        assert_eq!(w.statics.len(), 1, "{item:?} is never used up");
    }
    assert!(Refill::Burrito.charges(FELYNA) && Refill::Burrito.charges(ANDEAD));
    assert!(!Refill::Burrito.charges(OTTO) && !Refill::Burrito.charges(URUK));
    assert!(Refill::ALL.iter().all(|r| !r.heroes().is_empty()));
}

#[test]
fn nobody_can_pick_up_a_refill() {
    let mut w = room(&FLAT.replace("U     A", "U k   A"), "Exit(at: 'e'), Refill(at: 'k', item: Proffee)");
    idle(&mut w, 10);
    stand_on(&mut w, URUK, 5);
    idle(&mut w, 5);
    tap(&mut w, URUK, Buttons::INTERACT);
    idle(&mut w, 5);
    assert_eq!(w.bodies[URUK].carrying, None, "Uruk can't carry the Proffee");
    assert_eq!(w.bodies.len(), FIRST_ENTITY, "refills aren't bodies at all");
}

#[test]
fn outlets_recharge_otto_every_time() {
    let mut w = empty_room(&FLAT.replace("O     ", "O   o "), "Exit(at: 'e'), Refill(at: 'o', item: Outlet)");
    idle(&mut w, 20);
    for round in 0..3 {
        hold_until(&mut w, OTTO, Buttons::RIGHT, 120, |w| w.heroes[OTTO].pips == 1);
        run(&mut w, 40, inp(OTTO, Buttons::LEFT));
        idle(&mut w, 10);
        tap(&mut w, OTTO, Buttons::A3);
        assert!(w.bodies[body::CLIPPY].alive, "round {round}: Clippy");
        assert_eq!(w.heroes[OTTO].pips, 0);
        tap(&mut w, OTTO, Buttons::A3);
        idle(&mut w, 30);
    }
}

#[test]
fn a_knocked_out_rat_naps_can_be_carried_and_wakes_on_noise() {
    let mut w = room(&FLAT.replace("A  ", "Ar "), "Exit(at: 'e'), Rat(at: 'r', asleep: true)");
    idle(&mut w, 5);
    let rat = (FIRST_ENTITY..w.bodies.len()).find(|&j| w.bodies[j].is_enemy()).unwrap();
    w.bodies[rat].asleep = false;
    w.hurt(rat, 9, None);
    assert!(saw(&w, |e| matches!(e, Ev::Defeat(_))));
    let r = &w.bodies[rat];
    assert!(r.alive && r.asleep, "knocked out, not killed");
    assert_eq!(r.hp, r.max_hp, "and fully rested for next time");
    idle(&mut w, 20);
    w.bodies[URUK].x = w.bodies[rat].x - tiles(1);
    w.bodies[URUK].facing = 1;
    idle(&mut w, 2);
    tap(&mut w, URUK, Buttons::INTERACT);
    assert_eq!(w.bodies[URUK].carrying, Some(rat as u16), "Uruk hoists the napping rat");
    w.noise(w.bodies[rat].cx(), w.bodies[rat].cy(), 4);
    idle(&mut w, 2);
    assert!(!w.bodies[rat].asleep, "a toot wakes a knocked-out rat like any sleeper");
}

#[test]
fn only_uruk_and_andead_can_pull_a_stiff_lever() {
    let tiles_ = FLAT.replace("O     ", "O   l ");
    let mut w = room(&tiles_, "Exit(at: 'e'), Lever(at: 'l', id: \"s\", stiff: true)");
    idle(&mut w, 10);
    tap(&mut w, OTTO, Buttons::A3);
    assert!(w.bodies[body::CLIPPY].alive);
    w.bodies[body::CLIPPY].x = tiles(25);
    w.bodies[body::CLIPPY].y = tiles(9);
    idle(&mut w, 2);
    tap(&mut w, OTTO, Buttons::INTERACT);
    idle(&mut w, 5);
    assert!(!w.levers[0].on, "Clippy can't budge it");
    assert!(w.speech.iter().any(|s| s.body as usize == body::CLIPPY && s.text.contains("stiff")), "Clippy tried");
    tap(&mut w, OTTO, Buttons::A3);
    idle(&mut w, 10);
    for h in [OTTO, FELYNA, URUK, ANDEAD] {
        stand_on(&mut w, h, 25);
        idle(&mut w, 5);
        let was = w.levers[0].on;
        tap(&mut w, h, Buttons::INTERACT);
        idle(&mut w, 5);
        let strong = h == URUK || h == ANDEAD;
        assert_eq!(w.levers[0].on != was, strong, "hero {h}");
        w.bodies[h].x = tiles(3 + h as i32 * 4);
        idle(&mut w, 30);
    }
}

#[test]
fn andead_can_unbrace_with_his_back_to_a_wall() {
    for (dir, name) in [(Buttons::LEFT, "left"), (Buttons::RIGHT, "right")] {
        let mut w = room(FLAT, "Exit(at: 'e')");
        idle(&mut w, 5);
        run(&mut w, 240, inp(ANDEAD, dir));
        idle(&mut w, 5);
        tap(&mut w, ANDEAD, Buttons::A1);
        idle(&mut w, 5);
        assert!(w.heroes[ANDEAD].braced, "{name}: braced against the wall");
        tap(&mut w, ANDEAD, Buttons::A1);
        idle(&mut w, 5);
        assert!(!w.heroes[ANDEAD].braced, "{name}: stands back up next to the wall");
        assert!(!w.rect_blocked(w.bodies[ANDEAD].rect(), false), "{name}: not stuck in the wall");
    }
}

// --- Downing, reviving, Uruk -------------------------------------------------------------

#[test]
fn a_bite_downs_a_hero_who_stays_down_for_good() {
    let mut w = empty_room(FLAT, "Exit(at: 'e')");
    idle(&mut w, 10);
    for h in 0..4 {
        w.bodies[h].x += tiles(2);
        w.hurt(h, 1, None);
        assert!(w.heroes[h].downed, "hero {h}: one bite is enough");
    }
    let at: Vec<i32> = (0..4).map(|h| w.bodies[h].x).collect();
    idle(&mut w, 1800);
    for h in 0..4 {
        assert!(w.heroes[h].downed, "hero {h}: nobody gets up on their own, Uruk included");
        assert_eq!(w.bodies[h].x, at[h]);
    }
    assert!(w.rest_day(), "Uruk and Andead both down: nobody left to get anyone up");
    assert!(!w.cleared);
}

const HAUL: &str = "\
########################################
#                                      #
#                                      #
#                                      #
#                                      #
#                                      #
#                                      #
#                                      #
#                                      #
#  UA F  Ok  s                   r  e  #
########################################";

#[test]
fn andead_hauls_a_downed_uruk_along_the_floor_onto_his_refill() {
    let mut w = empty_room(
        HAUL,
        "Exit(at: 'e'), Refill(at: 's', item: Station), Refill(at: 'k', item: Outlet), Rat(at: 'r', asleep: true)",
    );
    idle(&mut w, 10);
    w.hurt(URUK, 1, None);
    assert!(w.heroes[URUK].downed && !w.rest_day(), "Andead is still up");
    assert!(whey_sim::heroes::can_haul(&w));
    tap(&mut w, ANDEAD, Buttons::INTERACT);
    assert!(w.heroes[ANDEAD].hauling, "Andead grabs Uruk by the ankle");
    // No jumping or climbing mid-haul, and letting go is the same button.
    let y = w.bodies[ANDEAD].y;
    tap(&mut w, ANDEAD, Buttons::JUMP);
    idle(&mut w, 5);
    assert_eq!(w.bodies[ANDEAD].y, y, "no jumping with Uruk in tow");
    tap(&mut w, ANDEAD, Buttons::INTERACT);
    assert!(!w.heroes[ANDEAD].hauling, "let go");
    tap(&mut w, ANDEAD, Buttons::INTERACT);
    assert!(w.heroes[ANDEAD].hauling, "and grab again");
    let (u0, a0) = (w.bodies[URUK].x, w.bodies[ANDEAD].x);
    run(&mut w, 30, inp(ANDEAD, Buttons::RIGHT));
    let (du, da) = (w.bodies[URUK].x - u0, w.bodies[ANDEAD].x - a0);
    assert!(du > tiles(1) && du == da, "Uruk slides along at Andead's pace ({du} vs {da})");
    let mut up = false;
    for _ in 0..600 {
        w.step(&inp(ANDEAD, Buttons::RIGHT));
        if !w.heroes[URUK].downed {
            up = true;
            break;
        }
    }
    assert!(up, "dragged onto the protein station, Uruk gets up");
    assert!(saw(&w, |e| matches!(e, Ev::Revive(0))));
    assert!(!w.heroes[ANDEAD].hauling);
    idle(&mut w, 2);
    assert_eq!(w.heroes[URUK].pips, PIP_MAX, "and the station charges him too");
}

#[test]
fn mid_haul_andead_drops_uruk_to_charge_an_awake_enemy() {
    let mut w = empty_room(
        HAUL,
        "Exit(at: 'e'), Refill(at: 's', item: Station), Refill(at: 'k', item: Outlet), Rat(at: 'r', asleep: true)",
    );
    idle(&mut w, 10);
    w.hurt(URUK, 1, None);
    tap(&mut w, ANDEAD, Buttons::INTERACT);
    run(&mut w, 20, inp(ANDEAD, Buttons::RIGHT));
    assert!(w.heroes[ANDEAD].hauling);
    let rat = FIRST_ENTITY;
    // Move the rat into view and wake it up.
    w.bodies[rat].x = w.bodies[ANDEAD].x + tiles(10);
    enemies::wake(&mut w, rat);
    idle(&mut w, 2);
    assert!(!w.heroes[ANDEAD].hauling, "he drops Uruk like a bad habit");
    assert!(matches!(w.heroes[ANDEAD].charge, Charge::Windup(_) | Charge::Charging), "and charges");
    assert!(w.heroes[URUK].downed, "Uruk stays where he was dropped");
}

#[test]
fn a_downed_uruk_dropped_on_his_refill_gets_up_but_other_refills_do_nothing() {
    let mut w = empty_room(HAUL, "Exit(at: 'e'), Refill(at: 's', item: Beans), Refill(at: 'k', item: Proffee)");
    idle(&mut w, 10);
    w.hurt(URUK, 1, None);
    w.bodies[URUK].x = tiles(13);
    idle(&mut w, 30);
    assert!(w.heroes[URUK].downed, "beans don't charge Uruk, so they don't get him up");
    w.bodies[URUK].x = tiles(10);
    idle(&mut w, 2);
    assert!(!w.heroes[URUK].downed, "Proffee charges Uruk: up he gets");
}

#[test]
fn a_downed_hero_can_tap_out_back_to_the_start_still_down() {
    let mut w = empty_room(FLAT, "Exit(at: 'e')");
    idle(&mut w, 10);
    w.bodies[FELYNA].x += tiles(6);
    idle(&mut w, 5);
    w.hurt(FELYNA, 1, None);
    run(&mut w, world::TAP_OUT_TICKS as u32 - 10, inp(FELYNA, Buttons::JUMP));
    idle(&mut w, 1);
    run(&mut w, world::TAP_OUT_TICKS as u32 - 10, inp(FELYNA, Buttons::JUMP));
    assert_ne!(w.bodies[FELYNA].x, w.bodies[FELYNA].spawn.0, "letting go starts the count over");
    run(&mut w, world::TAP_OUT_TICKS as u32 + 1, inp(FELYNA, Buttons::JUMP));
    idle(&mut w, 5);
    assert_eq!(w.bodies[FELYNA].x, w.bodies[FELYNA].spawn.0, "helped back to the start");
    assert!(w.heroes[FELYNA].downed, "still waiting for a spot");
    w.bodies[URUK].x = w.bodies[FELYNA].spawn.0 - tiles(2);
    w.heroes[URUK].pips = 1;
    idle(&mut w, 2);
    tap(&mut w, URUK, Buttons::A1);
    assert!(!w.heroes[FELYNA].downed, "one aura at the start and she's up");
}

#[test]
fn blasts_knock_heroes_flying_without_downing_them() {
    let mut w = empty_room(FLAT, "Exit(at: 'e')");
    idle(&mut w, 10);
    let (x, y) = (w.bodies[ANDEAD].cx() - px(20), w.bodies[ANDEAD].cy());
    w.bodies[FELYNA].x = w.bodies[ANDEAD].x - px(30);
    idle(&mut w, 2);
    enemies::explode(&mut w, x, y);
    assert!(w.heroes.iter().all(|h| !h.downed), "a blast never downs");
    assert!(w.bodies[ANDEAD].vx > 0 && w.bodies[FELYNA].vx < 0, "thrown away from the blast");
    assert!(saw(&w, |e| matches!(e, Ev::Hurt(_))));
}

#[test]
fn swoll_aura_revives_on_the_spot_for_one_swoll() {
    let mut w = empty_room(&FLAT.replace("U     A     F", "U F   A      "), "Exit(at: 'e')");
    idle(&mut w, 10);
    tap(&mut w, URUK, Buttons::A1);
    assert_eq!(w.heroes[URUK].pips, 0);
    assert!(!saw(&w, |e| matches!(e, Ev::Heal)), "nothing to do, nothing spent");
    w.heroes[URUK].pips = 1;
    tap(&mut w, URUK, Buttons::A1);
    assert_eq!(w.heroes[URUK].pips, 1, "nobody is down: the Swoll is kept");
    w.hurt(FELYNA, 1, None);
    let at = w.bodies[FELYNA].x;
    w.heroes[URUK].pips = 0;
    tap(&mut w, URUK, Buttons::A1);
    assert!(w.heroes[FELYNA].downed, "no Swoll, no revive");
    w.heroes[URUK].pips = 1;
    tap(&mut w, URUK, Buttons::A1);
    assert!(!w.heroes[FELYNA].downed, "up on the spot");
    assert_eq!(w.bodies[FELYNA].x, at);
    assert_eq!(w.heroes[URUK].pips, 0);
}

#[test]
fn commanding_andead_is_free() {
    let mut w = empty_room(FLAT, "Exit(at: 'e')");
    idle(&mut w, 10);
    w.step(&inp(URUK, Buttons::A2));
    assert!(saw(&w, |e| matches!(e, Ev::Command)));
    assert!(w.heroes[ANDEAD].goto.is_some(), "ANDEAD! HERE!");
    assert_eq!(w.heroes[URUK].pips, 0);
}

#[test]
fn the_chalk_bullet_costs_swoll_and_knocks_out_a_rat() {
    let mut w = empty_room(&FLAT.replace("U     A", "U   r A"), "Exit(at: 'e'), Rat(at: 'r', asleep: true)");
    idle(&mut w, 10);
    let rat = (FIRST_ENTITY..w.bodies.len()).find(|&j| w.bodies[j].is_enemy()).unwrap();
    w.bodies[URUK].facing = 1;
    tap(&mut w, URUK, Buttons::ATTACK);
    assert!(!saw(&w, |e| matches!(e, Ev::Chalk)), "no Swoll, no bullet");
    w.heroes[URUK].pips = 1;
    let mut ko = false;
    w.step(&inp(URUK, Buttons::ATTACK));
    assert!(saw(&w, |e| matches!(e, Ev::Chalk)));
    assert_eq!(w.heroes[URUK].pips, 0);
    for _ in 0..30 {
        idle(&mut w, 1);
        ko |= saw(&w, |e| matches!(e, Ev::Defeat(_)));
    }
    assert!(ko, "one bullet is enough");
    assert!(w.bodies[rat].alive && w.bodies[rat].asleep);
}

#[test]
fn an_mlm_pitch_holds_rats_in_earshot_while_uruk_stands_still() {
    // A full-height wall keeps Andead from seeing (and charging) the awake rat.
    let tiles_ = FLAT
        .lines()
        .enumerate()
        .map(|(r, l)| if (1..9).contains(&r) { format!("{}#{}", &l[..16], &l[17..]) } else { l.to_string() })
        .collect::<Vec<_>>()
        .join("\n")
        .replace("U     A     F     O ", "U    r       #A F O ");
    let mut w = empty_room(&tiles_, "Exit(at: 'e'), Rat(at: 'r')");
    let rat = FIRST_ENTITY;
    idle(&mut w, 2);
    let x = w.bodies[rat].x;
    let ux = w.bodies[URUK].x;
    for _ in 0..240 {
        w.step(&inp(URUK, Buttons::A3 | Buttons::RIGHT));
        assert!(w.heroes[URUK].pitching, "he keeps talking");
        assert!(!w.heroes[URUK].downed, "nobody bites a man mid-pitch");
    }
    assert_eq!(w.bodies[rat].x, x, "the rat stands there listening");
    assert_eq!(w.bodies[URUK].x, ux, "Uruk can't walk and pitch");
    assert_eq!(w.heroes[URUK].pips, 0, "pitching is free");
    idle(&mut w, world_pitch_hold() + 1);
    assert!(!w.heroes[URUK].pitching);
    assert!(w.bodies[rat].stun == 0, "and snaps out of it once he stops");

    // Not learned yet: before Trent's meet the button does nothing.
    let text = format!("Room(name: \"T\", tiles: r#\"\n{tiles_}\n\"#, entities: [Exit(at: 'e'), Rat(at: 'r')])");
    let mut w = World::new(&RoomDef::parse(&text, "07_t").unwrap());
    idle(&mut w, 2);
    run(&mut w, 30, inp(URUK, Buttons::A3));
    assert!(!w.heroes[URUK].pitching, "no MLM Pitch before Trent teaches it");
}

fn world_pitch_hold() -> u32 {
    whey_sim::heroes::PITCH_HOLD as u32
}

#[test]
fn uruk_can_tap_out_too_and_be_hauled_from_the_start() {
    let mut w = empty_room(HAUL, "Exit(at: 'e'), Refill(at: 's', item: Station), Refill(at: 'k', item: Outlet)");
    idle(&mut w, 10);
    w.bodies[URUK].x += tiles(20);
    idle(&mut w, 5);
    w.hurt(URUK, 1, None);
    run(&mut w, world::TAP_OUT_TICKS as u32 + 1, inp(URUK, Buttons::JUMP));
    idle(&mut w, 5);
    assert_eq!(w.bodies[URUK].x, w.bodies[URUK].spawn.0, "helped back to the start");
    assert!(w.heroes[URUK].downed, "still down");
    tap(&mut w, ANDEAD, Buttons::INTERACT);
    run(&mut w, 600, inp(ANDEAD, Buttons::RIGHT));
    assert!(!w.heroes[URUK].downed, "hauled from his start to the station");
}

const LADDER: &str = "\
############
#          #
#          #
#          #
#   L====e #
#   L      #
#   L      #
#   L      #
#UAFO      #
############";

/// Climb the ladder at column 4 and step right onto the ledge.
fn climb_up(w: &mut World, h: usize) {
    stand_on(w, h, 4);
    idle(w, 5);
    run(w, 150, inp(h, Buttons::UP));
    run(w, 30, inp(h, Buttons::UP | Buttons::RIGHT));
    idle(w, 30);
}

#[test]
fn everyone_with_hands_climbs_a_ladder() {
    for h in 0..4 {
        let mut w = room(LADDER, "Exit(at: 'e')");
        idle(&mut w, 10);
        climb_up(&mut w, h);
        let b = &w.bodies[h];
        assert!(b.grounded && b.bottom() == tiles(4), "hero {h} made it up (feet at {})", to_px(b.bottom()));
    }
}

#[test]
fn a_panther_cant_climb_a_ladder() {
    let mut w = room(LADDER, "Exit(at: 'e')");
    idle(&mut w, 10);
    tap(&mut w, FELYNA, Buttons::A3);
    idle(&mut w, 10);
    assert_eq!(w.heroes[FELYNA].form, Form::Panther);
    climb_up(&mut w, FELYNA);
    assert_eq!(w.bodies[FELYNA].bottom(), tiles(9), "a panther stays on the floor");
}

#[test]
fn felyna_has_two_forms_and_turning_back_toots() {
    let mut w = room(FLAT, "Exit(at: 'e')");
    idle(&mut w, 10);
    tap(&mut w, FELYNA, Buttons::A3);
    idle(&mut w, 10);
    assert_eq!(w.heroes[FELYNA].form, Form::Panther);
    w.step(&inp(FELYNA, Buttons::A3));
    assert_eq!(w.heroes[FELYNA].form, Form::Elf, "elf, panther, elf: no third form");
    assert!(saw(&w, |e| matches!(e, Ev::Toot(_))), "turning back into an elf toots");
}

/// Felyna summons Jimothy and he's set down at tile column `col`.
fn jimothy_at(w: &mut World, col: i32) {
    tap(w, FELYNA, Buttons::INTERACT);
    assert!(w.bodies[body::JIMOTHY].alive, "summoned");
    w.bodies[body::JIMOTHY].x = tiles(col) + px(3);
    idle(w, 20);
    assert!(w.bodies[body::JIMOTHY].grounded);
}

#[test]
fn jimothy_pulls_a_normal_lever_but_not_a_stiff_one() {
    for stiff in [false, true] {
        let tiles_ = FLAT.replace("O     ", "O   l ");
        let mut w = room(&tiles_, &format!("Exit(at: 'e'), Lever(at: 'l', id: \"s\", stiff: {stiff})"));
        idle(&mut w, 10);
        jimothy_at(&mut w, 25);
        tap(&mut w, FELYNA, Buttons::INTERACT);
        idle(&mut w, 5);
        assert_eq!(w.levers[0].on, !stiff, "stiff {stiff}");
    }
}

#[test]
fn uruk_carries_and_throws_jimothy_like_any_light_thing() {
    let mut w = room(FLAT, "Exit(at: 'e')");
    idle(&mut w, 10);
    jimothy_at(&mut w, 5);
    w.bodies[URUK].x = w.bodies[body::JIMOTHY].x - w.bodies[URUK].w - px(2);
    w.bodies[URUK].facing = 1;
    idle(&mut w, 2);
    tap(&mut w, URUK, Buttons::INTERACT);
    assert_eq!(w.bodies[URUK].carrying, Some(body::JIMOTHY as u16), "Uruk scoops him up");
    tap(&mut w, URUK, Buttons::UP);
    tap(&mut w, URUK, Buttons::UP);
    let x0 = w.bodies[body::JIMOTHY].cx();
    tap(&mut w, URUK, Buttons::INTERACT);
    assert!(w.bodies[body::JIMOTHY].flight.is_some(), "thrown, not set down");
    idle(&mut w, 120);
    assert!(w.bodies[body::JIMOTHY].alive && w.bodies[body::JIMOTHY].grounded);
    assert!(w.bodies[body::JIMOTHY].cx() - x0 > tiles(3), "a proper throw");
    assert!(w.bodies[FELYNA].carrying.is_none() && w.heroes[FELYNA].familiar, "still hers");
}

#[test]
fn jimothy_counts_on_a_scale_and_can_take_a_protect_sheet() {
    let mut w = room(
        SCALE_ROOM,
        "Exit(at: 'e'), Scale(at: 's', id: \"s\", width: 2), \
         Gate(at: 'd', id: \"door\", size: (2, 2), mode: Door, cond: ScaleExact(\"s\", 10.0))",
    );
    idle(&mut w, 10);
    jimothy_at(&mut w, 12);
    w.bodies[body::JIMOTHY].x = tiles(5) + px(3);
    w.bodies[body::JIMOTHY].y = tiles(4) - w.bodies[body::JIMOTHY].h * SUB;
    idle(&mut w, 10);
    assert_eq!(w.scale_reading("s"), Some(world::JIMOTHY_WEIGHT));
    assert!(w.gate_open("door"), "10 lb of raccoon on the pan");
    assert!(heroes::bubble_candidates(&w).contains(&Target::Body(body::JIMOTHY as u16)));
}

#[test]
fn jimothy_weighs_something_and_the_panther_less_than_the_elf() {
    let mut w = room(FLAT, "Exit(at: 'e')");
    idle(&mut w, 10);
    let elf = w.bodies[FELYNA].weight;
    tap(&mut w, FELYNA, Buttons::A3);
    idle(&mut w, 10);
    assert_eq!(w.heroes[FELYNA].form, Form::Panther);
    assert!(w.bodies[FELYNA].weight < elf, "panther {} vs elf {elf}", w.bodies[FELYNA].weight);
    assert_eq!(w.bodies[body::JIMOTHY].weight, world::JIMOTHY_WEIGHT);
    assert!(w.bodies[body::JIMOTHY].weight > 0);
}

// --- Stage 4 mechanics ------------------------------------------------------------------

/// `FLAT` with a full-height wall in column 25: solid above, `door` (two tiles) at the bottom.
fn walled(door: char) -> String {
    FLAT.lines()
        .enumerate()
        .map(|(r, l)| match r {
            1..=7 => format!("{}#{}", &l[..25], &l[26..]),
            8 | 9 => format!("{}{door}{}", &l[..25], &l[26..]),
            _ => l.to_string(),
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn only_the_panther_fits_through_a_cat_flap() {
    for h in [URUK, ANDEAD, FELYNA, OTTO] {
        let mut w = room(&walled('C'), "Exit(at: 'e')");
        idle(&mut w, 5);
        run(&mut w, 300, inp(h, Buttons::RIGHT));
        assert!(w.bodies[h].x + w.bodies[h].w * SUB <= tiles(25), "hero {h} stays out");
    }
    let mut w = room(&walled('C'), "Exit(at: 'e')");
    idle(&mut w, 5);
    tap(&mut w, FELYNA, Buttons::A3);
    assert_eq!(w.heroes[FELYNA].form, Form::Panther);
    run(&mut w, 300, inp(FELYNA, Buttons::RIGHT));
    assert!(w.bodies[FELYNA].x > tiles(26), "the panther slips through");
    // Jimothy fits a vent, not a cat flap.
    let mut w = room(&walled('C'), "Exit(at: 'e')");
    idle(&mut w, 5);
    jimothy_at(&mut w, 23);
    w.bodies[body::JIMOTHY].facing = 1;
    run(&mut w, 200, inp(FELYNA, Buttons::RIGHT));
    assert!(w.bodies[body::JIMOTHY].x < tiles(25), "Jimothy can't open a cat flap");
}

#[test]
fn fartflame_burns_a_whole_rope_and_drops_the_hung_dummy() {
    let tiles_ = "\
########################################
#                                      #
#                                      #
#         RRRRR                        #
#         R                            #
#         R   d                        #
#         R                            #
#         R                            #
#         R                            #
#  U  A   R F                 O     e  #
########################################";
    let mut w = room(tiles_, "Exit(at: 'e'), Dummy(at: 'd', id: Some(\"q1\"), lb: 40.0, hung: true)");
    let d = FIRST_ENTITY;
    idle(&mut w, 30);
    let y0 = w.bodies[d].y;
    assert_eq!(w.bodies[d].y, y0, "it hangs");
    assert!(!heroes::can_lift(&w, URUK, d), "exam dummies are not for carrying");
    w.bodies[FELYNA].facing = -1;
    tap(&mut w, FELYNA, Buttons::A1);
    idle(&mut w, 2);
    assert!(w.bodies[d].y == y0, "facing the rope, the fart goes the other way");
    w.heroes[FELYNA].pips = PIP_MAX;
    w.bodies[FELYNA].facing = 1;
    idle(&mut w, 30);
    w.step(&inp(FELYNA, Buttons::A1));
    assert!(saw(&w, |e| matches!(e, Ev::RopeBurn)));
    idle(&mut w, 60);
    assert!((0..40).all(|x| (0..11).all(|y| w.grid.get(x, y) != Tile::Rope)), "the whole rope burns");
    assert!(w.bodies[d].grounded && w.bodies[d].bottom() == tiles(10), "the dummy drops");
}

#[test]
fn target_buttons_only_take_their_kind_of_hit() {
    let tiles_ = FLAT.replace("F     O", "F g h O");
    let ents = "Exit(at: 'e'), Button(at: 'g', id: \"gust\", target: true, only: Some(Gust)), \
                Button(at: 'h', id: \"hand\", target: true, only: Some(Hand))";
    let mut w = room(&tiles_, ents);
    idle(&mut w, 5);
    assert!(heroes::dart_candidates(&w).iter().all(|(_, b)| b.is_none()), "nothing for a dart");
    w.bodies[FELYNA].facing = 1;
    tap(&mut w, FELYNA, Buttons::ATTACK);
    assert!(w.buttons[0].pressed, "the belch turns the revolving door");
    assert!(!w.buttons[1].pressed, "a belch doesn't push a buzzer");
    tap(&mut w, OTTO, Buttons::A3);
    w.bodies[body::CLIPPY].x = tiles(19);
    w.bodies[body::CLIPPY].y = tiles(9);
    idle(&mut w, 2);
    tap(&mut w, OTTO, Buttons::INTERACT);
    assert!(w.buttons[1].pressed, "Clippy presses the buzzer");
}

#[test]
fn the_sparring_dummy_bonks_once_and_leaves_the_fallen_alone() {
    let tiles_ = FLAT.replace("O     ", "O  pk ");
    let ents = "Exit(at: 'e'), Button(at: 'p', id: \"p\", lb: 140.0), Bonker(at: 'k', button: \"p\")";
    let mut w = empty_room(&tiles_, ents);
    idle(&mut w, 10);
    stand_on(&mut w, FELYNA, 24);
    idle(&mut w, 3);
    assert!(w.buttons[0].pressed);
    assert!(w.heroes[FELYNA].downed, "BONK");
    w.bodies[URUK].x = tiles(22);
    w.heroes[URUK].pips = 1;
    idle(&mut w, 5);
    tap(&mut w, URUK, Buttons::A1);
    assert!(!w.heroes[FELYNA].downed, "revived");
    idle(&mut w, 120);
    assert!(!w.heroes[FELYNA].downed, "lying on the plate, it doesn't swing again");
    w.heroes[FELYNA].pips = 1;
    tap(&mut w, FELYNA, Buttons::A3);
    idle(&mut w, 3);
    assert!(!w.buttons[0].pressed, "a 95 lb panther doesn't press 140");
    w.step(&inp(FELYNA, Buttons::A3));
    idle(&mut w, 3);
    assert!(w.heroes[FELYNA].downed, "back to 140 lb: BONK again");
}

#[test]
fn a_downed_hero_keeps_their_weight_on_a_plate() {
    let tiles_ = FLAT.replace("O     ", "O  p  ");
    let ents = "Exit(at: 'e'), Button(at: 'p', id: \"p\", lb: 140.0)";
    let mut w = empty_room(&tiles_, ents);
    idle(&mut w, 10);
    stand_on(&mut w, FELYNA, 24);
    idle(&mut w, 3);
    w.hurt(FELYNA, 1, None);
    idle(&mut w, 30);
    assert!(w.heroes[FELYNA].downed && w.buttons[0].pressed);
}

#[test]
fn plated_rats_shrug_off_darts_and_chalk_but_not_andead() {
    let tiles_ = FLAT.replace("U     A", "U  r  A");
    let mut w = room(&tiles_, "Exit(at: 'e'), Rat(at: 'r', asleep: true, plated: true)");
    idle(&mut w, 5);
    let rat = FIRST_ENTITY;
    let hp = w.bodies[rat].hp;
    assert!(!w.hurt(rat, 1, None), "a dart or chalk tinks off");
    assert_eq!(w.bodies[rat].hp, hp);
    assert!(w.hurt(rat, heroes::ANDEAD_HIT, None), "Andead dents the plate");
    assert!(w.bodies[rat].asleep, "out cold");
}

#[test]
fn andead_flattens_the_costume_dummy_and_its_gate_opens() {
    let tiles_ = FLAT
        .replace("A     F     O", "A        r FO")
        .replace("#                                      #\n#  U", "#                                  d   #\n#  U");
    let ents = "Exit(at: 'e'), Dummy(at: 'r', id: Some(\"rat\"), lb: 30.0, costume: true), \
                Gate(at: 'd', id: \"g\", size: (1, 2), mode: Door, cond: Down(\"rat\"))";
    let mut w = room(&tiles_, ents);
    let d = FIRST_ENTITY;
    assert!(w.bodies[d].is_awake_enemy(), "it looks like a rat to Andead");
    let mut fled = false;
    for _ in 0..300 {
        idle(&mut w, 1);
        fled |= w.heroes[OTTO].fleeing;
    }
    assert!(fled, "and to Otto");
    assert!(!w.bodies[d].is_awake_enemy(), "flattened");
    assert!(w.gate_open("g"));
}

#[test]
fn salmonela_follows_jimothy_and_leena_backs_away_from_andead() {
    let tiles_ = FLAT.replace("F     O", "F  s lO");
    let ents = "Exit(at: 'e'), Npc(at: 's', who: Salmonela), Npc(at: 'l', who: Leena)";
    let mut w = room(&tiles_, ents);
    let (s, l) = (FIRST_ENTITY, FIRST_ENTITY + 1);
    idle(&mut w, 10);
    let (sx, lx) = (w.bodies[s].x, w.bodies[l].x);
    idle(&mut w, 60);
    assert_eq!((w.bodies[s].x, w.bodies[l].x), (sx, lx), "nobody near: they stay put");
    jimothy_at(&mut w, 15);
    idle(&mut w, 120);
    assert!(w.bodies[s].x < sx - tiles(2), "Salmonela goes to Jimothy");
    assert!((w.bodies[s].cx() - w.bodies[body::JIMOTHY].cx()).abs() <= px(8));
    w.bodies[ANDEAD].x = w.bodies[l].x + tiles(2);
    idle(&mut w, 60);
    assert!(w.bodies[l].x < lx - tiles(1), "Leena keeps away from Andead");
    assert!((w.bodies[l].cx() - w.bodies[ANDEAD].cx()).abs() >= tiles(4) - px(2));
}

#[test]
fn both_on_the_hug_pad_fuse_into_salmonleena() {
    let tiles_ = FLAT
        .replace("F     O", "Fs h lO")
        .replace("#                                      #\n#  U", "#                                  d   #\n#  U");
    let ents = "Exit(at: 'e'), Npc(at: 's', who: Salmonela), Npc(at: 'l', who: Leena), HugPad(at: 'h'), \
                Gate(at: 'd', id: \"g\", size: (1, 2), mode: Door, cond: Fused)";
    let mut w = room(&tiles_, ents);
    idle(&mut w, 10);
    assert!(!w.fused);
    let (s, l) = (FIRST_ENTITY, FIRST_ENTITY + 1);
    w.bodies[s].x = tiles(17) + px(4);
    w.bodies[l].x = tiles(19);
    idle(&mut w, 5);
    assert!(w.fused);
    assert_eq!(w.bodies[s].npc(), Some(body::Npc::Salmonleena));
    assert!(!w.bodies[l].alive);
    assert!(w.gate_open("g"));
}

#[test]
fn ladder_and_mirror_gates_appear_when_open_and_never_close_on_a_body() {
    let above = |r: usize, col: usize, c: char| {
        move |s: String| {
            s.lines()
                .enumerate()
                .map(|(i, l)| if i == r { format!("{}{c}{}", &l[..col], &l[col + 1..]) } else { l.to_string() })
                .collect::<Vec<_>>()
                .join("\n")
        }
    };
    let tiles_ = above(7, 24, 'm')(FLAT.replace("O     ", "O    l"));
    let ents = "Exit(at: 'e'), Lever(at: 'l', id: \"l\"), \
                Gate(at: 'm', id: \"m\", size: (1, 3), mode: Mirror, cond: Not(Lever(\"l\")))";
    let mut w = room(&tiles_, ents);
    idle(&mut w, 5);
    assert_eq!(w.grid.get(24, 9), Tile::Mirror, "the mirror starts in place");
    stand_on(&mut w, OTTO, 26);
    tap(&mut w, OTTO, Buttons::INTERACT);
    idle(&mut w, 5);
    assert_eq!(w.grid.get(24, 9), Tile::Empty, "wheeled away");
    stand_on(&mut w, FELYNA, 24);
    idle(&mut w, 3);
    tap(&mut w, OTTO, Buttons::INTERACT);
    idle(&mut w, 30);
    assert_eq!(w.grid.get(24, 9), Tile::Empty, "it won't roll over Felyna");
    w.bodies[FELYNA].x = tiles(15);
    idle(&mut w, 3);
    assert_eq!(w.grid.get(24, 9), Tile::Mirror, "back once she moves");

    let tiles_ = above(7, 24, 'm')(FLAT.replace("O     ", "O    l"));
    let ents = "Exit(at: 'e'), Lever(at: 'l', id: \"l\"), \
                Gate(at: 'm', id: \"m\", size: (1, 3), mode: Ladder, cond: Lever(\"l\"))";
    let mut w = room(&tiles_, ents);
    idle(&mut w, 5);
    assert_eq!(w.grid.get(24, 8), Tile::Empty, "rolled up");
    stand_on(&mut w, OTTO, 26);
    tap(&mut w, OTTO, Buttons::INTERACT);
    idle(&mut w, 5);
    assert_eq!(w.grid.get(24, 8), Tile::Ladder, "the rope ladder drops");
}

#[test]
fn a_rehang_curtain_drops_again_when_andead_climbs_out_of_the_pit() {
    let text = format!(
        "Room(name: \"T\", tiles: r#\"\n{}\n\"#, entities: [Exit(at: 'e'), \
         Button(at: 'c', id: \"c\", target: true, latch: true, rehang: true)])",
        FLAT.replace("O     ", "O   c ")
    );
    let mut w = World::new(&RoomDef::parse(&text, "t").unwrap());
    idle(&mut w, 5);
    whey_sim::mechs::press_target(&mut w, 0, whey_sim::room::Hit::Dart);
    idle(&mut w, 300);
    assert!(w.buttons[0].pressed, "latched");
    w.bodies[ANDEAD].y = tiles(13);
    idle(&mut w, 5);
    assert!(!w.buttons[0].pressed, "Andead fell in: the curtain is back down");
}
