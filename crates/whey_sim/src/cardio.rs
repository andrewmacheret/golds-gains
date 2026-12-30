//! The climbing wall and cardio floor, rooms 22–25.
use super::*;

/// A says "B is truthful or A is safe", B says "C is truthful or C is safe",
/// C says "A tells the truth AND I lie". Test fixed points, not just all-liars.
pub fn statements(door: usize, truth: [bool; 3]) -> [bool; 3] {
    [truth[1] || door == 0, truth[2] || door == 2, truth[0] && !truth[2]]
}

/// Fire follows the threads from the high knot (bit 0) through the two
/// hanging loads and the bridge fuse. Ice cuts the graph at one vertex.
pub const THREADS: [(usize, usize); 5] = [(0, 1), (0, 2), (1, 2), (2, 3), (3, 4)];
pub fn web_fire(ice: u8) -> u8 {
    let mut fire = 1;
    loop {
        let prev = fire;
        for (a, b) in THREADS {
            let ends = (1 << a) | (1 << b);
            if fire & ends != 0 {
                fire |= ends & !ice;
            }
        }
        if prev == fire {
            return fire;
        }
    }
}

pub(super) fn step(w: &mut World, p: &mut Puzzle) -> bool {
    match p {
        Puzzle::Cardio { power, delivered } => {
            let m = object(w, Object::Mill);
            if !w.bodies[m].frozen {
                let b = &mut w.bodies[m];
                let t = (w.tick % 320) as i32;
                b.x = b.spawn.0 + pxf(4) * (80 - (t - 160).abs());
                // The unfrozen conveyor dumps anyone trying to walk across.
                for h in 0..4 {
                    if w.bodies[h].support == Support::Body(m as u16) {
                        w.bodies[h].vx = -px(3);
                    }
                }
            }
            let Some(r) = w.bodies.iter().position(|b| matches!(b.kind, Kind::Rat(_))) else {
                return false;
            };
            let rat = &w.bodies[r];
            let booth = rat.carried_by.is_none() && (x(w, r) - 27).abs() <= 1 && rat.bottom() == tiles(20);
            if rat.carried_by == Some(U as u16) && w.bodies[m].frozen {
                *delivered = true;
            }
            if booth
                && !rat.asleep
                && !w.events.iter().any(|e| matches!(e.kind, Ev::Toot(_)))
                && event(w, Ev::Wake(r as u16))
            {
                crate::enemies::put_to_sleep(w, r);
            }
            if !w.bodies[r].asleep && booth && *delivered && w.bodies[m].frozen {
                w.bodies[r].vx = 0;
                w.bodies[r].x = centre(27) - px(w.bodies[r].w) / 2;
                if w.heroes[A].charge == Charge::Charging && (18..=24).contains(&x(w, A)) && w.bodies[A].facing > 0 {
                    w.bodies[A].x -= heroes::CHARGE_SPEED;
                    *power += 1;
                    if *power >= 90 {
                        stop(w);
                        crate::enemies::put_to_sleep(w, r);
                        w.emit_at(Ev::Lights, A);
                        bridge(w, 9, 15, 20, true);
                        return true;
                    }
                }
            } else {
                *power = 0;
                if !w.bodies[r].asleep && !booth && w.bodies[r].carried_by.is_none() {
                    crate::enemies::put_to_sleep(w, r);
                }
            }
        }
        Puzzle::Web { launched, burnt, regrow } => {
            if event(w, Ev::Throw(F as u16)) {
                *launched = true;
            }
            if at(w, F, x(w, F), 20) {
                *launched = false;
            }
            if *regrow > 0 {
                *regrow -= 1;
                if *regrow == 0 {
                    *burnt = 0;
                    bridge(w, 21, 26, 20, true);
                }
            } else if *launched && *burnt == 0 && jet(w, 13, 13, false) {
                let mut ice = 0;
                for (i, o) in [Object::Eggs, Object::Cage, Object::Silk].into_iter().enumerate() {
                    if frozen(w, o) {
                        ice |= 2 << i;
                    }
                }
                *burnt = web_fire(ice);
                if *burnt != 7 {
                    if *burnt & 16 != 0 {
                        bridge(w, 21, 26, 20, false);
                    }
                    *regrow = 120;
                    w.say(F, "Oops. Mother's reweaving it.", 90);
                } else {
                    let eggs = object(w, Object::Eggs);
                    w.bodies[eggs].fly = false;
                    let cage = object(w, Object::Cage);
                    w.bodies[cage].alive = false;
                    w.emit_at(Ev::Break, cage);
                }
            }
            if *burnt == 7 {
                let eggs = object(w, Object::Eggs);
                for h in [A, F] {
                    if w.bodies[h].overlaps(&w.bodies[eggs]) && w.heroes[h].pips == 0 {
                        w.heroes[h].pips = 1;
                        w.emit_at(Ev::Snack, h);
                    }
                }
                if w.grid.get(30, 19) == Tile::Empty {
                    return true;
                }
            }
        }
        Puzzle::Liars { heard, pit } => {
            *pit = pit.saturating_sub(1);
            for (i, h) in [O, F, A].into_iter().enumerate() {
                let col = 9 + i as i32 * 9;
                // A teammate works the foot pump to send the listener up.
                if *heard & (1 << i) == 0
                    && at(w, h, col, 16)
                    && (0..4).any(|other| other != h && at(w, other, col - 3, 16))
                {
                    w.bodies[h].vy = -px(7);
                    w.bodies[h].grounded = false;
                    w.emit_at(Ev::SuperJump(h as u16), h);
                }
                if at(w, h, col, 11) && (0..4).any(|other| other != h && at(w, other, col - 3, 16)) {
                    *heard |= 1 << i;
                }
                if at(w, U, col, 16) && interact(w, U) && !event(w, Ev::Pickup(h as u16)) {
                    if *heard != 7 {
                        w.say(U, "Hear all three first.", 70);
                    } else if i == 1 {
                        return true;
                    } else {
                        place(w, U, 3, 21);
                        *pit = 150;
                        w.say(U, "RATS. Literally.", 90);
                    }
                }
            }
        }
        Puzzle::Hydra { pantry, row, heads, cut, extra } => {
            let pair = object(w, Object::Twins);
            if !*pantry && frozen(w, Object::Twins) && at(w, JIMOTHY, 3, 20) {
                *pantry = true;
                for y in 13..19 {
                    w.grid.set(6, y, Tile::Empty);
                }
                heroes::unfreeze(w);
                w.bodies[pair].alive = false;
                w.emit_at(Ev::Gate(true), F);
            }
            for (i, who) in heads.iter_mut().enumerate() {
                let root = centre(17 + (i / 3) as i32 * 10 + i as i32 % 3);
                *who = (0..4)
                    .filter(|&h| w.bodies[h].alive)
                    .min_by_key(|&h| heroes::dist2(w.bodies[h].cx(), w.bodies[h].cy(), root, tiles(18)))
                    .unwrap_or(U);
            }
            if !*pantry {
                return false;
            }
            let col = 17 + *row as i32 * 10;
            if *cut > 0 {
                if jet(w, col + 1, 20, false) {
                    *row += 1;
                    *cut = 0;
                    *extra = 0;
                    w.emit_at(Ev::Break, F);
                    return *row == 2;
                }
                *cut -= 1;
                if *cut == 0 || w.events.iter().any(|e| matches!(e.kind, Ev::Noise(_))) {
                    *cut = 0;
                    *extra = (*extra + 2).min(3);
                    w.emit_at(Ev::ChargeAlert, F);
                }
            } else {
                let aligned = at(w, F, col + 3, 20)
                    && w.heroes[F].form == Form::Panther
                    && heads[*row * 3..*row * 3 + 3] == [F; 3];
                if aligned && at(w, A, col - 5, 20) && event(w, Ev::Command) && !w.heroes[A].braced {
                    charge(w, 1);
                    w.heroes[A].charge = Charge::Windup(120);
                }
                if w.heroes[A].charge == Charge::Charging && x(w, A) >= col + 2 {
                    stop(w);
                    if at(w, F, col + 3, 20) {
                        *cut = 480;
                        w.say(U, "Burn them! Quietly!", 75);
                    }
                }
            }
        }
        _ => unreachable!(),
    }
    false
}
