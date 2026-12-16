//! Focused mechanic tests on tiny hand-built rooms.

use whey_sim::body::{self, FIRST_ENTITY, Support};
use whey_sim::fixed::*;
use whey_sim::heroes::{ANDEAD, FELYNA, OTTO, URUK};
use whey_sim::tiles::Tile;
use whey_sim::world::{Charge, Ev, PIP_MAX};
use whey_sim::*;

const N: Buttons = Buttons::NONE;

fn room(tiles: &str, entities: &str) -> World {
    room_with(tiles, entities, "")
}

/// A test room with extra RoomFile fields, e.g. `start: (felyna: 0)`.
fn room_with(tiles: &str, entities: &str, extra: &str) -> World {
    let text = format!("Room(name: \"T\", tiles: r#\"\n{tiles}\n\"#, entities: [{entities}], {extra})");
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
    assert!((118..132).contains(&h), "super jump {h} px");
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

#[test]
fn a_spent_unit_comes_back_from_the_same_snack() {
    let mut w = room_with(&FLAT.replace("F     O", "F   s O"), "Exit(at: 'e'), Snack(at: 's')", "start: (felyna: 0)");
    idle(&mut w, 20);
    assert_eq!(w.heroes[FELYNA].pips, 0);
    w.step(&inp(FELYNA, Buttons::A1));
    assert!(saw(&w, |e| matches!(e, Ev::Fizzle)), "no fizzle");
    assert!(!saw(&w, |e| matches!(e, Ev::Flame)), "flamed on empty");
    idle(&mut w, 30);
    let snack = (FIRST_ENTITY..w.bodies.len())
        .find(|&j| matches!(w.bodies[j].kind, Kind::Item(body::ItemKind::Snack)))
        .unwrap();
    for round in 0..3 {
        hold_until(&mut w, FELYNA, Buttons::RIGHT, 120, |w| w.heroes[FELYNA].pips == PIP_MAX);
        assert!(w.bodies[snack].alive, "round {round}: the beans are still there");
        hold_until(&mut w, FELYNA, Buttons::LEFT, 120, |w| !w.bodies[FELYNA].overlaps(&w.bodies[snack]));
        idle(&mut w, 30);
        tap(&mut w, FELYNA, Buttons::A1);
        assert_eq!(w.heroes[FELYNA].pips, 0, "round {round}: a spell spends the unit");
        idle(&mut w, 30);
    }
    assert_eq!(PIP_MAX, 1, "every hero holds one unit");
}

#[test]
fn outlets_and_coffee_recharge_otto_every_time() {
    let mut w = room_with(
        &FLAT.replace("O     ", "O   o ").replace("U     A", "U  k  A"),
        "Exit(at: 'e'), Outlet(at: 'o'), Coffee(at: 'k')",
        "start: (otto: 0)",
    );
    idle(&mut w, 20);
    for round in 0..2 {
        hold_until(&mut w, OTTO, Buttons::RIGHT, 120, |w| w.heroes[OTTO].pips == 1);
        run(&mut w, 40, inp(OTTO, Buttons::LEFT));
        idle(&mut w, 10);
        tap(&mut w, OTTO, Buttons::A3);
        assert!(w.bodies[body::CLIPPY].alive, "round {round}: Clippy");
        assert_eq!(w.heroes[OTTO].pips, 0);
        tap(&mut w, OTTO, Buttons::A3);
        idle(&mut w, 30);
    }
    // Uruk throws the coffee to Otto: it charges him and is still there afterwards.
    let coffee = (FIRST_ENTITY..w.bodies.len())
        .find(|&j| matches!(w.bodies[j].kind, Kind::Item(body::ItemKind::Coffee)))
        .unwrap();
    w.bodies[coffee].x = w.bodies[OTTO].x;
    w.bodies[coffee].y = w.bodies[OTTO].y - tiles(1);
    idle(&mut w, 30);
    assert_eq!(w.heroes[OTTO].pips, 1, "coffee charges him");
    assert!(w.bodies[coffee].alive, "the coffee is never used up");
}

#[test]
fn andead_gnaws_a_defeated_rat_for_rage_and_health_again_and_again() {
    let mut w =
        room_with(&FLAT.replace("A  ", "Ar "), "Exit(at: 'e'), Rat(at: 'r', asleep: true)", "start: (andead: 0)");
    idle(&mut w, 5);
    let rat = (FIRST_ENTITY..w.bodies.len()).find(|&j| w.bodies[j].is_enemy()).unwrap();
    w.bodies[ANDEAD].hp = 3;
    w.hurt(rat, 9, None);
    assert!(!w.bodies[rat].alive);
    let corpse = w.bodies.len() - 1;
    assert!(matches!(w.bodies[corpse].kind, Kind::Item(body::ItemKind::Corpse)));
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
