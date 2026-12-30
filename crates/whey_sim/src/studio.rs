//! Studio, spa and kitchen, rooms 26–30.
use super::*;
pub const CLASS_START: [i32; 4] = [1, 3, 1, 3];
pub const CLASS_GOAL: [i32; 4] = [3, 1, 3, 1];
/// Two gates per lane. Each opens while another bell rests on its sensor.
/// The renderer and solver read this same wiring.
pub const CLASS_GATES: [[(usize, i32); 2]; 4] =
    [[(A, 4), (A, 3)], [(F, 2), (U, 3)], [(A, 2), (O, 1)], [(A, 2), (A, 0)]];
pub fn class_move(bells: [i32; 4], hero: usize, dir: i32) -> Option<[i32; 4]> {
    let mut next = bells;
    next[hero] += dir;
    if !(0..=4).contains(&next[hero]) {
        return None;
    }
    let edge = next[hero].min(bells[hero]);
    if (1..=2).contains(&edge) {
        let (other, slot) = CLASS_GATES[hero][edge as usize - 1];
        if bells[other] != slot {
            return None;
        }
    }
    Some(next)
}

pub const DISHES: [Object; 3] = [Object::Pan, Object::Ice, Object::Steak];

fn yoga(w: &mut World, card: &mut Card) -> bool {
    let s = object(w, Object::Silver);
    let d = object(w, Object::Dog);
    let cat = w.heroes[F].form == Form::Panther && standing(w, F) && x(w, F) >= 28;
    // Keep a walkable surface across the ladder mouth, even for a hero
    // dropping through on purpose. Only Andead is dense enough to dive.
    for h in [U, F, O] {
        if (8..15).contains(&x(w, h)) && w.bodies[h].bottom() > tiles(16) && w.bodies[h].carried_by.is_none() {
            let b = &mut w.bodies[h];
            b.y = tiles(16) - px(b.h);
            b.vy = 0;
            b.grounded = true;
        }
    }
    match *card {
        Card::Pool => {
            if at(w, A, 11, 21) {
                *card = Card::Surface;
                w.bodies[s].fly = true;
                w.emit_at(Ev::Pickup(s as u16), A);
            }
        }
        Card::Surface => {
            let b = &mut w.bodies[s];
            b.y = approach(b.y, tiles(16) - px(b.h), px(2));
            if b.bottom() == tiles(16) {
                b.x = approach(b.x, centre(15) - px(b.w) / 2, px(2));
                if b.cx() == centre(15) {
                    b.fly = false;
                    *card = Card::Shore;
                }
            }
        }
        Card::Shore => {
            if event(w, Ev::Throw(s as u16)) {
                *card = Card::Toss;
            } else if w.bodies[s].carried_by.is_none() && w.bodies[s].bottom() > tiles(17) {
                place(w, s, 11, 21);
                w.bodies[s].fly = true;
                *card = Card::Pool;
            }
        }
        Card::Toss => {
            let b = &w.bodies[s];
            if b.flight.is_none() {
                if (17..23).contains(&x(w, s)) && cat && !w.bodies[d].frozen {
                    *card = Card::Fetch;
                    w.bodies[s].fly = true;
                    w.bodies[s].vx = 0;
                    w.bodies[s].vy = 0;
                    w.emit_at(Ev::Chomp, d);
                } else {
                    place(w, s, 11, 21);
                    w.bodies[s].fly = true;
                    *card = Card::Pool;
                    w.say(d, "Downward Dog!", 75);
                }
            }
        }
        Card::Fetch => {
            if !w.bodies[d].frozen {
                w.bodies[d].y -= px(1);
                if w.bodies[d].bottom() <= tiles(9) {
                    *card = Card::Bed;
                }
            }
            w.bodies[s].x = w.bodies[d].cx() - px(15);
            w.bodies[s].y = w.bodies[d].y;
        }
        Card::Bed => {
            if close(w, CLIPPY, 23, 8) && w.pressed(O, Buttons::INTERACT) {
                if w.bodies[d].frozen {
                    w.bodies[s].alive = false;
                    w.emit_at(Ev::Steal(s as u16), CLIPPY);
                    return true;
                }
                w.say(d, "GRRR!", 70);
                place(w, d, 23, 16);
                place(w, s, 11, 21);
                w.bodies[s].fly = true;
                *card = Card::Pool;
            }
        }
    }
    false
}

fn couch(w: &mut World, remote: &mut Remote, channel: &mut u8, airborne: &mut bool) -> bool {
    match *remote {
        Remote::Potato if at(w, JIMOTHY, 16, 20) && w.pressed(F, Buttons::INTERACT) => {
            *remote = Remote::Jimothy;
            w.emit_at(Ev::Pickup(JIMOTHY as u16), JIMOTHY);
        }
        Remote::Jimothy => {
            if !w.bodies[JIMOTHY].alive {
                *remote = Remote::Potato;
            } else if at(w, JIMOTHY, 17, 20) && close(w, CLIPPY, 18, 19) && w.pressed(O, Buttons::INTERACT) {
                *remote = Remote::Clippy;
                w.say(O, "I've got the remote!", 75);
            }
        }
        Remote::Clippy if w.pressed(O, Buttons::INTERACT) && (!(13..=21).contains(&x(w, O)) || *channel == 2) => {
            *channel = (*channel + 1) % 4;
            w.emit_at(Ev::Lever(true), O);
        }
        _ => {}
    }
    if event(w, Ev::Throw(A as u16)) {
        *airborne = *channel == 3;
    }
    if event(w, Ev::Pit(A as u16)) {
        *airborne = false;
    }
    if *channel == 3
        && standing(w, A)
        && !w.heroes[A].braced
        && w.heroes[A].charge == Charge::Idle
        && (*airborne && x(w, A) >= 27 || (19..22).contains(&x(w, A)))
    {
        charge(w, 1);
    }
    if w.heroes[A].charge == Charge::Charging && x(w, A) >= 31 && *airborne {
        stop(w);
        bridge(w, 22, 26, 20, true);
        w.emit_at(Ev::Break, A);
        return true;
    }
    false
}

fn kitchen(w: &mut World, ready: &mut [bool; 3], served: &mut [bool; 3], knife: &mut i32, guarded: &mut bool) -> bool {
    if w.bodies[PETE].alive {
        heroes::dismiss_familiar(w, PETE);
        w.say(F, "Too salty for Pete!", 70);
    }
    let ice = frozen(w, Object::Ice);
    if ice {
        heroes::unfreeze(w);
    }
    let prep = [jet(w, 10, 20, false), ice, smash(w, 20, 20)];
    for (i, o) in DISHES.into_iter().enumerate() {
        let d = object(w, o);
        if served[i] {
            continue;
        }
        if w.bodies[d].carried_by.is_some() && event(w, Ev::Pickup(d as u16)) {
            *guarded = false;
        }
        if prep[i] && !ready[i] {
            ready[i] = true;
            w.emit_at(Ev::Snack, d);
        }
        let b = &w.bodies[d];
        if b.carried_by.is_none() && b.grounded && b.flight.is_none() && (b.x, b.y) != b.spawn {
            if ready[i] && *guarded && at(w, d, 31, 16) {
                served[i] = true;
                w.bodies[d].alive = false;
                w.emit_at(Ev::Button(true), U);
                w.say(U, ["Flambe up!", "Dessert up!", "Steak up!"][i], 70);
            } else {
                let b = &mut w.bodies[d];
                (b.x, b.y) = b.spawn;
                b.vx = 0;
                b.vy = 0;
                w.say(U, "Back to the station.", 65);
            }
        }
    }
    // The chef throws down the pass at each new order. A guarded crossing is
    // safe at any speed. Once through, the carrier can bring the plate up.
    if *knife > centre(22) {
        *knife -= px(3);
        for h in 0..4 {
            let b = &w.bodies[h];
            if b.alive && (b.cx() - *knife).abs() <= px(9) && b.carried_by.is_none() && !w.heroes[h].downed {
                if h == U && b.carrying.is_some() {
                    *guarded = b.bubble;
                }
                w.knock_hero(h, (-px(5), -px(2)));
                *knife = centre(22);
                break;
            }
        }
    } else if !*guarded && w.bodies[U].carrying.is_some() && (22..=23).contains(&x(w, U)) && w.heroes[U].invuln == 0 {
        *knife = centre(30);
        w.emit_at(Ev::ArrowShot, U);
    }
    served.iter().all(|s| *s)
}

pub(super) fn step(w: &mut World, p: &mut Puzzle) -> bool {
    match p {
        Puzzle::Class { bells, hop } => {
            for h in 0..4 {
                hop[h] = hop[h].saturating_sub(1);
                if at(w, h, 7, 20) && interact(w, h) {
                    *bells = CLASS_START;
                    *hop = [0; 4];
                    w.say(h, "From the top!", 70);
                    w.emit_at(Ev::Lever(false), h);
                    return false;
                }
                if event(w, Ev::Jump(h as u16)) || event(w, Ev::SuperJump(h as u16)) {
                    if let Some(next) = class_move(*bells, h, w.bodies[h].facing) {
                        *bells = next;
                        hop[h] = 20;
                        w.emit_at(Ev::Button(true), h);
                    } else {
                        w.emit_at(Ev::Tink, h);
                    }
                }
            }
            return *bells == CLASS_GOAL;
        }
        Puzzle::Yoga { card } => return yoga(w, card),
        Puzzle::Couch { remote, channel, airborne } => return couch(w, remote, channel, airborne),
        Puzzle::Dance { flames, barb, rogre, dim } => {
            for (i, col) in [14, 22].into_iter().enumerate() {
                if flames[i] && jet(w, col, 20, true) {
                    flames[i] = false;
                    w.emit_at(Ev::Break, F);
                }
            }
            let box_x = crate_x(w);
            let limit = if flames[0] {
                12
            } else if flames[1] {
                19
            } else {
                36
            };
            *barb = approach(*barb, centre((box_x - 1).min(limit)), pxf(14));
            if w.heroes[U].crashed {
                *rogre = approach(*rogre, w.bodies[U].cx() + tiles(1), pxf(16));
            }
            if close(w, CLIPPY, 27, 12) && w.pressed(O, Buttons::INTERACT) {
                *dim = !*dim;
                w.emit_at(Ev::Lever(*dim), CLIPPY);
            }
            let dancing = |n: i32| (19..=23).contains(&to_tile(n));
            if !flames.contains(&true) && *dim && dancing(*barb) && dancing(*rogre) {
                w.emit_at(Ev::Fuse, U);
                return true;
            }
        }
        Puzzle::Kitchen { ready, served, knife, guarded } => return kitchen(w, ready, served, knife, guarded),
        _ => unreachable!(),
    }
    false
}
