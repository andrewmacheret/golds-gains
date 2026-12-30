//! Server room, storeroom and MIL. The high vent is a one-tile mouth
//! followed by a full-height landing. A failed swipe gets a fresh attempt.
use super::*;

fn open(w: &mut World, col: i32, floor: i32) {
    for y in floor - 3..floor {
        w.grid.set(col, y, Tile::Empty);
    }
    w.emit(Ev::Gate(true), col * 16 + 8, floor * 16);
}
fn swap(w: &World) -> bool {
    w.events.iter().filter(|e| matches!(e.kind, Ev::Toot(_))).count() == 2
}
// The return hatch is a one-way platform. A super-jump through it cannot
// replace the high throw through the duct followed by the swap.
fn vent_trip(w: &World, vent: &mut Vent) {
    if event(w, Ev::Throw(JIMOTHY as u16)) {
        *vent = Vent::Launched;
    }
    match vent {
        Vent::Launched if swap(w) && w.bodies[F].bottom() == tiles(13) && x(w, F) >= 23 => *vent = Vent::Swapped,
        Vent::Launched if !w.bodies[JIMOTHY].alive || at(w, JIMOTHY, x(w, JIMOTHY), 20) => *vent = Vent::Empty,
        Vent::Swapped if w.bodies[F].bottom() > tiles(14) => *vent = Vent::Empty,
        _ => {}
    }
}
fn skeleton(w: &World, col: i32) -> bool {
    w.bodies.iter().enumerate().any(|(i, b)| matches!(b.kind, Kind::Minion(_)) && at(w, i, col, 20))
}
fn swipe(w: &mut World, card: &mut Key, alarm: &mut u16, vent: &mut Vent) -> bool {
    vent_trip(w, vent);
    *alarm = alarm.saturating_sub(1);
    let Some(r) = w.bodies.iter().position(|b| matches!(b.kind, Kind::Rat(_))) else {
        return false;
    };
    let blocked = (15..=18).contains(&crate_x(w));
    if !w.bodies[r].asleep && !w.bodies[r].frozen {
        *card = Key::Chet;
        crate::enemies::put_to_sleep(w, r);
        w.say(r, "My card! ...zzz", 75);
    }
    if !w.bodies[JIMOTHY].alive && *card == Key::Jimothy {
        *card = Key::Chet;
    }
    if w.pressed(F, Buttons::INTERACT) && w.heroes[F].familiar {
        if at(w, JIMOTHY, 26, 13) && *card == Key::Chet {
            *card = Key::Jimothy;
            w.emit_at(Ev::Steal(r as u16), JIMOTHY);
        } else if at(w, JIMOTHY, 31, 13) {
            if *card == Key::Jimothy {
                *card = Key::Reader;
            }
            w.say(JIMOTHY, "NOT PERSONNEL", 70);
        }
    }
    if at(w, F, 31, 13) || swap(w) && w.bodies[F].bottom() == tiles(13) {
        if !blocked || !w.bodies[r].frozen || *card != Key::Reader || *vent != Vent::Swapped {
            *alarm = 120;
            *card = Key::Chet;
            place(w, F, 15, 20);
            w.say(F, if !blocked { "Camera saw me!" } else { "Chet took it back!" }, 90);
        } else if !w.heroes[F].familiar && interact(w, F) && at(w, F, 31, 13) {
            for col in 30..=32 {
                w.grid.set(col, 13, Tile::OneWay);
            }
            return true;
        }
    }
    false
}

fn quota(w: &mut World, reps: &mut [i32; 3], revealed: &mut bool, closed: &mut bool, out: &mut bool) -> bool {
    let u = w.bodies[U].cx();
    if event(w, Ev::Chalk) {
        *revealed = true;
    }
    let fees = w.heroes[O].claimed && at(w, O, 24, 20);
    if !*closed {
        for (i, r) in reps.iter_mut().enumerate() {
            let target = if fees || !*revealed { centre([2, 29, 36][i]) } else { u };
            *r = approach(*r, target, pxf(11 + i as i32 * 2));
        }
        if *revealed
            && at(w, U, 20, 20)
            && reps.iter().all(|r| (*r - u).abs() <= px(10))
            && (16..=18).contains(&crate_x(w))
        {
            *closed = true;
            w.emit_at(Ev::Lever(true), A);
        } else if *revealed && !at(w, U, 20, 20) && reps.iter().any(|r| (*r - u).abs() <= px(10)) {
            *revealed = false;
            w.say(U, "Wrong booth. Chalk me in again!", 90);
        }
    }
    if *closed && !*out && jet(w, 20, 20, true) && w.bodies[F].facing > 0 {
        *out = true;
        place(w, U, 26, 20);
        w.say(U, "CANCEL MY MEMBERSHIP!", 65);
    }
    *out && fees
}

fn panic(w: &mut World, pressed: &mut bool, alarm: &mut u16, parked: &mut bool, broken: &mut bool) -> bool {
    if event(w, Ev::Command) {
        *parked = at(w, U, 14, 20) && w.heroes[A].goto.is_some();
    }
    let Some(r) = w.bodies.iter().position(|b| matches!(&b.kind,Kind::Rat(ai) if !ai.skeleton)) else {
        return false;
    };
    if !w.bodies[r].asleep && *alarm == 0 {
        *alarm = 480;
    }
    if *alarm > 0 {
        *alarm -= 1;
        if w.grid.get(24, 19) == Tile::Empty && *parked && w.heroes[A].slick {
            *broken = true;
        }
        if !w.heroes[F].familiar && at(w, F, 6, 20) && interact(w, F) {
            *pressed = true;
            w.emit_at(Ev::Button(true), F);
        }
        if *broken && skeleton(w, 10) && *pressed {
            open(w, 9, 20);
            return true;
        }
        if *alarm == 0 {
            if w.bodies[r].frozen {
                heroes::unfreeze(w);
            }
            crate::enemies::put_to_sleep(w, r);
            *broken = false;
            *pressed = false;
            *parked = false;
            w.heroes[A].charge = Charge::Idle;
            w.heroes[A].anchored = false;
            w.heroes[A].goto = None;
            for h in 0..4 {
                if (x(w, h) >= 23 || x(w, h) < 9) && w.bodies[h].carried_by.is_none() {
                    place(w, h, 12, 20);
                }
            }
            for y in 16..20 {
                w.grid.set(24, y, Tile::Mirror);
            }
            w.say(U, "Alarm reset. Try again.", 85);
        }
    }
    false
}

fn dod(w: &mut World, stage: &mut u8, clock: &mut u16, claw: &mut u16, look: &mut u16) -> bool {
    *look = look.saturating_sub(1);
    if *stage == 0 && w.events.iter().any(|e| matches!(e.kind, Ev::Noise(_))) {
        *look = 180;
    }
    if (1..=4).contains(stage) {
        *claw = claw.saturating_sub(1);
        if *claw == 0
            && let Some(h) = (0..4).find(|&h| at(w, h, 12, 20))
        {
            place(w, h, 10, 12);
            w.emit_at(Ev::Pickup(h as u16), h);
            w.say(h, "Lost & Found!", 80);
            *claw = 420;
        }
    }
    let bomb = object(w, Object::Bomb);
    let advance = match *stage {
        0 => w.heroes[F].familiar && *look == 0 && at(w, JIMOTHY, 30, 20) && w.pressed(F, Buttons::INTERACT),
        1 => jet(w, 28, 20, false) && at(w, F, 30, 20),
        2 => frozen(w, Object::Shield),
        3 => chalk(w, 19, 20),
        4 => smash(w, 22, 20),
        5 => {
            if frozen(w, Object::Watch) {
                true
            } else {
                *clock -= 1;
                if *clock == 0 {
                    *clock = 1800;
                    w.emit_at(Ev::Explode, bomb);
                    w.say(U, "It's on a loop!", 90);
                }
                false
            }
        }
        6 => smash(w, 23, 20),
        7 => at(w, bomb, 23, 20),
        8 => at(w, A, 22, 20) && interact(w, A) && at(w, bomb, 23, 20),
        _ => false,
    };
    if advance {
        *stage += 1;
        w.emit_at(Ev::Button(true), bomb);
        match *stage {
            1 => *claw = 150,
            2 => open(w, 26, 20),
            3 => {
                heroes::unfreeze(w);
                let shield = object(w, Object::Shield);
                w.bodies[shield].alive = false;
            }
            6 => {
                heroes::unfreeze(w);
                let watch = object(w, Object::Watch);
                w.bodies[watch].alive = false;
            }
            7 => w.bodies[bomb].fly = false,
            9 => {
                w.bodies[bomb].alive = false;
                open(w, 34, 20);
                w.emit_at(Ev::Explode, bomb);
                return true;
            }
            _ => {}
        }
    }
    if *stage == 8 && !at(w, bomb, 23, 20) {
        *stage = 7;
    }
    false
}

fn mil(w: &mut World, stage: &mut u8, gas: &mut u16, gold: &mut bool, vent: &mut Vent) -> bool {
    vent_trip(w, vent);
    let disc = object(w, Object::Disc);
    let ring = object(w, Object::Ring);
    if *stage == 0 && !w.bodies[disc].frozen {
        let t = (w.tick % 480) as i32;
        w.bodies[disc].x = w.bodies[disc].spawn.0 + pxf(4) * (120 - (t - 240).abs());
    }
    let advance = match *stage {
        0 => {
            w.bodies[disc].frozen
                && w.bodies[U].support == Support::Body(disc as u16)
                && w.heroes[U].pitching
                && w.clouds.iter().any(|c| (c.x - centre(14)).abs() <= tiles(2))
        }
        1 => *vent == Vent::Swapped && jet(w, 28, 13, false) && w.bodies[F].bottom() == tiles(13),
        2 => w.bodies[ring].frozen,
        3 => chalk(w, 19, 20),
        4 => smash(w, 24, 20),
        5 => close(w, PETE, 15, 19),
        6 => {
            *gas = gas.saturating_sub(1);
            if w.clouds.iter().any(|c| (c.x - centre(15)).abs() <= tiles(2)) {
                *gas = 360;
            }
            *gas > 0 && w.events.iter().any(|e| e.kind == Ev::Explode && (e.x - 15 * 16).abs() < 64)
        }
        7 => w.bodies[A].frozen && smash(w, 18, 12),
        8 => jet(w, 18, 20, false),
        9 => w.silver == 4 && (0..4).any(|h| at(w, h, 31, 20) && interact(w, h)),
        _ => false,
    };
    if advance {
        *stage += 1;
        w.emit_at(Ev::Button(true), U);
        match *stage {
            1 => {
                heroes::unfreeze(w);
                w.bodies[disc].alive = false;
            }
            2 => {
                for col in 29..=31 {
                    w.grid.set(col, 13, Tile::OneWay);
                }
            }
            3 => {
                heroes::unfreeze(w);
                w.bodies[ring].alive = false;
            }
            5 => {
                w.dark = true;
                w.lights_on = false;
            }
            6 => {
                w.lights_on = true;
                w.emit_at(Ev::Lights, F);
                w.say(F, "There! Ghoulash!", 80);
            }
            7 => {
                w.bodies[O].vx = px(3);
                w.bodies[O].stun = 30;
                w.say(O, "I slipped in the SOUP!", 90);
            }
            8 => heroes::unfreeze(w),
            10 => {
                *gold = true;
                w.silver = 0;
                w.say(U, "Four Silver for GOLD!", 100);
                return true;
            }
            _ => {}
        }
    }
    false
}

pub(super) fn step(w: &mut World, p: &mut Puzzle) -> bool {
    match p {
        Puzzle::Keycard { card, alarm, vent } => swipe(w, card, alarm, vent),
        Puzzle::Quota { reps, chalk, closed, out } => quota(w, reps, chalk, closed, out),
        Puzzle::Statues { dial, weight } => {
            if !w.heroes[F].familiar && at(w, F, 30, 20) && interact(w, F) {
                *dial = (*dial + 1) % 6;
                w.emit_at(Ev::Lever(*dial == 1), F);
                if *dial != 1 {
                    w.say(F, "Nope. Flex again.", 55);
                }
            }
            *weight = w.bodies.iter().enumerate().any(|(i, b)| matches!(b.kind, Kind::Plate) && at(w, i, 17, 11));
            if *weight && *dial == 1 && skeleton(w, 1) {
                open(w, 26, 20);
                open(w, 34, 20);
                true
            } else {
                false
            }
        }
        Puzzle::Panic { pressed, alarm, parked, broken } => panic(w, pressed, alarm, parked, broken),
        Puzzle::Dod { stage, clock, claw, look } => dod(w, stage, clock, claw, look),
        Puzzle::Mil { stage, gas, gold, vent } => mil(w, stage, gas, gold, vent),
        _ => unreachable!(),
    }
}
