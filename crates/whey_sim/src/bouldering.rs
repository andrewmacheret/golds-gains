//! Bouldering (4-1). The rock cycles while Uruk hangs on the high holds, so a solo
//! player can switch to Otto and take as many passes as they need. The harness
//! travels up through a one-way deck. Losing the anchor lets the riders fall safely.

use serde::Serialize;

use crate::body::{Body, Kind, Support};
use crate::fixed::*;
use crate::heroes::{self, ANDEAD, FELYNA, OTTO, URUK};
use crate::world::{Ev, Lever, World};

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Boulder {
    pub trigger: i32,
    pub floor: i32,
    pub falling: bool,
}

pub fn spawn(w: &mut World, tx: i32, ty: i32, trigger: i32, floor: i32) {
    let rock = Boulder { trigger: tiles(trigger), floor: tiles(floor), falling: false };
    let mut b = Body::new(Kind::Boulder(rock), 30, 20, 99, 5000);
    b.x = tiles(tx) + px(8) - px(b.w) / 2;
    b.y = tiles(ty);
    b.spawn = (b.x, b.y);
    b.fly = true;
    w.bodies.push(b);
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Belay {
    /// Centre of the three-tile harness, and its floor (tile coordinates).
    pub x: i32,
    pub floor: i32,
    pub lever: usize,
    pub anchor: String,
    pub riders: [bool; 4],
    /// Harness height (sub-pixel y).
    pub y: i32,
}

impl Belay {
    pub fn new(w: &mut World, x: i32, ty: i32, (wx, wy): (i32, i32), anchor: String) -> Self {
        let lever = w.levers.len();
        w.levers.push(Lever {
            id: "winch".into(),
            tx: wx,
            ty: wy,
            stiff: true,
            heavy: false,
            on: false,
            look: Some("winch".into()),
        });
        Self { x, floor: ty + 1, lever, anchor, riders: [false; 4], y: tiles(ty + 1) }
    }

    pub fn deck(&self, w: &World) -> i32 {
        tiles(w.levers[self.lever].ty + 1)
    }

    /// With both passengers safe on the deck, the counterweight can take the anchor himself.
    pub fn last_trip(&self, w: &World) -> bool {
        [FELYNA, OTTO].iter().all(|&h| w.bodies[h].alive && w.bodies[h].bottom() <= self.deck(w))
    }

    fn anchored(&self, w: &World) -> bool {
        w.buttons.iter().any(|b| b.id == self.anchor && b.pressed)
    }

    fn in_harness(&self, b: &Body) -> bool {
        b.alive
            && b.grounded
            && !b.frozen
            && b.carried_by.is_none()
            && b.carrying.is_none()
            && b.bottom() == tiles(self.floor)
            && (tiles(self.x - 1)..tiles(self.x + 2)).contains(&b.cx())
    }

    fn lift(&mut self, w: &mut World) {
        if !w.levers[self.lever].on {
            return;
        }
        if self.y == tiles(self.floor) {
            self.riders = std::array::from_fn(|h| self.in_harness(&w.bodies[h]));
        }
        let last = self.riders[ANDEAD] && self.last_trip(w);
        let trouble = if !self.riders.contains(&true) {
            Some("Somebody get in the harness!")
        } else if !last && !self.anchored(w) {
            Some("Need 300 lb on the anchor!")
        } else {
            None
        };
        if let Some(line) = trouble {
            w.say(URUK, line, 90);
            w.emit_at(Ev::Fizzle, URUK);
        } else {
            self.y = (self.y - px(2)).max(self.deck(w));
            for (h, riding) in self.riders.iter_mut().enumerate() {
                if !*riding {
                    continue;
                }
                let b = &mut w.bodies[h];
                if b.frozen || b.carried_by.is_some() || b.carrying.is_some() {
                    *riding = false;
                    continue;
                }
                b.y = self.y - px(b.h);
                b.vx = 0;
                b.vy = 0;
                b.grounded = false;
                b.support = Support::None;
                w.heroes[h].coyote = 0;
            }
            if self.y > self.deck(w) && self.riders.contains(&true) {
                return;
            }
            w.emit_at(Ev::Lever(false), URUK);
        }
        w.levers[self.lever].on = false;
        self.y = tiles(self.floor);
        self.riders = [false; 4];
    }
}

pub fn update(w: &mut World) {
    let Some(mut belay) = w.belay.take() else { return };
    let u = &w.bodies[URUK];
    let (height, climbing, landed) = (u.cy(), w.heroes[URUK].climbing, u.grounded);
    let back = landed && u.bottom() == tiles(belay.floor);
    let on_deck = landed && u.bottom() == belay.deck(w);
    if on_deck && !w.lights_on {
        w.lights_on = true;
        w.emit_at(Ev::Lights, URUK);
    }
    for i in 0..w.bodies.len() {
        let b = &mut w.bodies[i];
        let Kind::Boulder(rock) = &mut b.kind else { continue };
        if back || on_deck || b.y + px(b.h) >= rock.floor {
            rock.falling = false;
            b.y = b.spawn.1;
            if b.frozen {
                heroes::unfreeze(w);
            }
        } else if !b.frozen {
            if rock.falling {
                // Slow through the gap, then clear the route quickly for another try.
                b.y += if (rock.trigger - tiles(4)..rock.trigger).contains(&b.y) { pxf(3) } else { px(2) };
            } else if climbing && height <= rock.trigger {
                rock.falling = true;
                w.emit_at(Ev::ChargeAlert, i);
            }
        }
    }
    belay.lift(w);
    w.belay = Some(belay);
}
