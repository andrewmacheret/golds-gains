//! Focused mechanic tests on tiny hand-built rooms.

use whey_sim::body::{self, FIRST_ENTITY, Support};
use whey_sim::fixed::*;
use whey_sim::heroes::{ANDEAD, FELYNA, OTTO, URUK};
use whey_sim::tiles::Tile;
use whey_sim::world::{Charge, Ev, PIP_MAX, Refill};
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
fn walking_into_a_pit_respawns_with_damage() {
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
    assert_eq!(w.bodies[URUK].hp, 5);
    assert!(w.bodies[URUK].grounded);
    assert!(w.bodies[URUK].right() <= tiles(7));
}

#[test]
fn andead_carries_and_throws_a_plate() {
    let tiles_ = "\
########################################
#                                      #
#                                      #
#                                      #
#                                      #
#  U     Ap        F     O          e  #
########################################";
    let mut w = room(tiles_, "Exit(at: 'e'), Plate(at: 'p', lb: 45)");
    idle(&mut w, 5);
    let plate = FIRST_ENTITY;
    assert_eq!(w.bodies[plate].weight, 450);
    let x0 = w.bodies[plate].x;
    tap(&mut w, ANDEAD, Buttons::INTERACT);
    assert_eq!(w.bodies[ANDEAD].carrying, Some(plate as u16));
    idle(&mut w, 2);
    assert!(w.bodies[plate].bottom() <= w.bodies[ANDEAD].y + px(1));
    tap(&mut w, ANDEAD, Buttons::INTERACT);
    assert_eq!(w.bodies[ANDEAD].carrying, None);
    idle(&mut w, 120);
    assert!(w.bodies[plate].grounded);
    assert!(w.bodies[plate].x > x0 + tiles(3), "thrown {} px", to_px(w.bodies[plate].x - x0));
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
    assert!(!w.bodies[rat].alive, "rat flattened");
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
    assert!(!w.failed, "losing Otto alone doesn't fail the room");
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
fn andead_gnaws_a_defeated_rat_for_rage_and_health_again_and_again() {
    let mut w = empty_room(&FLAT.replace("A  ", "Ar "), "Exit(at: 'e'), Rat(at: 'r', asleep: true)");
    idle(&mut w, 5);
    let rat = (FIRST_ENTITY..w.bodies.len()).find(|&j| w.bodies[j].is_enemy()).unwrap();
    w.bodies[ANDEAD].hp = 3;
    w.hurt(rat, 9, None);
    assert!(!w.bodies[rat].alive);
    let corpse = w.bodies.len() - 1;
    assert!(matches!(w.bodies[corpse].kind, Kind::Corpse));
    assert_eq!(w.bodies[corpse].weight, 0, "remains never weigh down a plate");
    idle(&mut w, 20);
    tap(&mut w, ANDEAD, Buttons::ATTACK);
    assert_eq!(w.heroes[ANDEAD].pips, 0);
    for round in 0..2 {
        tap(&mut w, ANDEAD, Buttons::A2);
        assert!(w.bodies[corpse].alive, "round {round}: the corpse stays put");
        assert_eq!(w.heroes[ANDEAD].pips, 1);
        idle(&mut w, 70);
        tap(&mut w, ANDEAD, Buttons::ATTACK);
        assert_eq!(w.heroes[ANDEAD].pips, 0, "round {round}: SMASH spends the Rage");
        idle(&mut w, 70);
    }
    assert_eq!(w.bodies[ANDEAD].hp, 7);
}

#[test]
fn nobody_can_move_a_corpse() {
    let mut w = room(&FLAT.replace("A  ", "Ar "), "Exit(at: 'e'), Rat(at: 'r', asleep: true)");
    idle(&mut w, 5);
    let rat = (FIRST_ENTITY..w.bodies.len()).find(|&j| w.bodies[j].is_enemy()).unwrap();
    w.hurt(rat, 9, None);
    let corpse = w.bodies.len() - 1;
    idle(&mut w, 20);
    let at = (w.bodies[corpse].x, w.bodies[corpse].y);
    for h in [URUK, ANDEAD] {
        w.bodies[h].x = w.bodies[corpse].x;
        idle(&mut w, 2);
        tap(&mut w, h, Buttons::INTERACT);
        idle(&mut w, 5);
        assert_ne!(w.bodies[h].carrying, Some(corpse as u16), "hero {h} can't lift the remains");
    }
    // Felyna belches right at it.
    w.bodies[FELYNA].x = w.bodies[corpse].x - tiles(2);
    w.bodies[FELYNA].facing = 1;
    idle(&mut w, 2);
    tap(&mut w, FELYNA, Buttons::ATTACK);
    idle(&mut w, 30);
    assert_eq!((w.bodies[corpse].x, w.bodies[corpse].y), at, "the remains stay where they fell");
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
