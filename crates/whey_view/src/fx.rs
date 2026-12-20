//! Cosmetic particles spawned from sim events. Not part of the deterministic sim.

use whey_art::{Blit, Canvas, Rgba};
use whey_sim::body::{CLIPPY, JIMOTHY, PETE};
use whey_sim::heroes::{ANDEAD, FELYNA, URUK};
use whey_sim::{Ev, World};

use crate::{OY, draw_sprite};
use whey_art::Art;

#[derive(Clone, Debug)]
pub struct Part {
    pub spr: &'static str,
    /// Position and velocity in 1/16 px.
    pub x: i32,
    pub y: i32,
    pub vx: i32,
    pub vy: i32,
    pub g: i32,
    pub t: u32,
    pub ttl: u32,
    pub flip: bool,
    pub rot: i32,
    pub vrot: i32,
    pub fade: bool,
    /// Plain coloured square when `spr` is empty.
    pub color: Rgba,
    pub size: i32,
}

impl Part {
    fn new(spr: &'static str, x: i32, y: i32, ttl: u32) -> Part {
        Part {
            spr,
            x: x * 16,
            y: y * 16,
            vx: 0,
            vy: 0,
            g: 0,
            t: 0,
            ttl,
            flip: false,
            rot: 0,
            vrot: 0,
            fade: true,
            color: [0, 0, 0, 0],
            size: 2,
        }
    }

    fn vel(mut self, vx: i32, vy: i32) -> Part {
        self.vx = vx;
        self.vy = vy;
        self
    }

    fn flip(mut self, f: bool) -> Part {
        self.flip = f;
        self
    }
}

#[derive(Clone, Debug)]
pub struct Ring {
    pub x: i32,
    pub y: i32,
    pub r0: i32,
    pub r1: i32,
    pub t: u32,
    pub ttl: u32,
    pub color: Rgba,
}

#[derive(Default)]
pub struct Fx {
    pub parts: Vec<Part>,
    pub rings: Vec<Ring>,
    pub shake: i32,
    /// Throw pose timers per hero.
    pub throw_pose: [u32; 4],
    seed: u32,
}

impl Fx {
    fn rnd(&mut self, n: i32) -> i32 {
        self.seed = self.seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        ((self.seed >> 16) % n.max(1) as u32) as i32
    }

    pub fn clear(&mut self) {
        self.parts.clear();
        self.rings.clear();
        self.shake = 0;
        self.throw_pose = [0; 4];
    }

    fn burst(&mut self, x: i32, y: i32, n: usize, color: Rgba, speed: i32, ttl: u32) {
        for _ in 0..n {
            let vx = self.rnd(speed * 2 + 1) - speed;
            let vy = -self.rnd(speed + 1) - speed / 2;
            let mut p = Part::new("", x, y, ttl + self.rnd(10) as u32).vel(vx, vy);
            p.g = 2;
            p.color = color;
            p.size = 1 + self.rnd(2);
            self.parts.push(p);
        }
    }

    fn ring(&mut self, x: i32, y: i32, r0: i32, r1: i32, ttl: u32, color: Rgba) {
        self.rings.push(Ring { x, y, r0, r1, t: 0, ttl, color });
    }

    /// Turn this tick's sim events into effects.
    pub fn absorb(&mut self, art: &Art, w: &World) {
        let cream = art.color("cream");
        let gold = art.color("gold");
        let gas = art.color("gas");
        for e in &w.events {
            let (x, y) = (e.x, e.y);
            match &e.kind {
                Ev::Jump(i) | Ev::Land(i) => {
                    let b = &w.bodies[*i as usize];
                    let (fx, fy) = (b.cx() / 256, b.bottom() / 256);
                    if *i as usize != CLIPPY {
                        self.parts.push(Part::new("fx.dust", fx, fy, 18));
                    }
                    if matches!(e.kind, Ev::Land(_)) && *i as usize == ANDEAD {
                        self.shake = self.shake.max(4);
                    }
                }
                Ev::SuperJump(i) => {
                    let b = &w.bodies[*i as usize];
                    self.parts.push(Part::new("fx.smash", b.cx() / 256, b.bottom() / 256, 18));
                    self.ring(b.cx() / 256, b.bottom() / 256, 4, 22, 16, cream);
                }
                Ev::Throw(_) => {
                    // Credit the nearest carrier for the throw pose.
                    let near = [URUK, ANDEAD]
                        .into_iter()
                        .min_by_key(|&h| {
                            let b = &w.bodies[h];
                            (b.cx() / 256 - x).abs() + (b.cy() / 256 - y).abs()
                        })
                        .unwrap_or(URUK);
                    self.throw_pose[near] = 14;
                }
                Ev::Toot(_) => {
                    let b = &w.bodies[FELYNA];
                    let back = if b.facing > 0 { b.x / 256 - 3 } else { b.right() / 256 + 3 };
                    let vx = -b.facing * 10;
                    self.parts
                        .push(Part::new("fx.toot", back, b.bottom() / 256 - 6, 30).vel(vx, -4).flip(b.facing > 0));
                }
                Ev::Belch(_) => {
                    let b = &w.bodies[FELYNA];
                    let front = if b.facing > 0 { b.right() / 256 + 6 } else { b.x / 256 - 6 };
                    for k in 0..3 {
                        let p = Part::new("fx.belch", front + b.facing * k * 8, b.y / 256 + 6, 18 + k as u32 * 4)
                            .vel(b.facing * 24, 0)
                            .flip(b.facing < 0);
                        self.parts.push(p);
                    }
                    self.shake = self.shake.max(3);
                }
                Ev::ButtThrust => {
                    // Out of her seat: below and a little behind her.
                    let b = &w.bodies[FELYNA];
                    let seat = b.cx() / 256 - b.facing * 4;
                    for k in 0..4 {
                        let mut p = Part::new("fx.gas", seat + self.rnd(7) - 3, b.bottom() / 256 + 2, 26)
                            .vel(self.rnd(7) - 3 - b.facing * 4, 6 + k * 2);
                        p.rot = self.rnd(360);
                        self.parts.push(p);
                    }
                }
                Ev::Flame => {
                    let b = &w.bodies[FELYNA];
                    let back = if b.facing > 0 { b.x / 256 - 8 } else { b.right() / 256 + 8 };
                    for k in 0..4 {
                        let p = Part::new("fx.flame", back - b.facing * k * 10, b.bottom() / 256 - 7, 20)
                            .vel(-b.facing * 20, 0)
                            .flip(b.facing > 0);
                        self.parts.push(p);
                    }
                }
                Ev::SleepGas => {
                    for _ in 0..6 {
                        let p = Part::new("fx.sleepgas", x + self.rnd(41) - 20, y + self.rnd(21) - 10, 50)
                            .vel(self.rnd(7) - 3, -self.rnd(4));
                        self.parts.push(p);
                    }
                }
                Ev::Snack | Ev::Slurp | Ev::Drink | Ev::Station => {
                    for _ in 0..5 {
                        let p = Part::new("fx.aura", x + self.rnd(17) - 8, y + self.rnd(9) - 4, 30).vel(0, -10);
                        self.parts.push(p);
                    }
                }
                Ev::Crash => self.parts.push(Part::new("fx.stars", x, y - 18, 60)),
                Ev::Smash | Ev::ChargeHit | Ev::Hit(_) => {
                    self.parts.push(Part::new("fx.smash", x, y, 15));
                    self.shake = self.shake.max(if matches!(e.kind, Ev::Hit(_)) { 2 } else { 5 });
                }
                Ev::ChargeBonk => {
                    self.parts.push(Part::new("fx.smash", x, y, 15));
                    self.parts.push(Part::new("fx.stars", x, y - 16, 70));
                    self.shake = self.shake.max(6);
                }
                Ev::Break => {
                    let c = art.color("bg_light");
                    self.burst(x, y, 16, c, 28, 40);
                    self.burst(x, y, 6, cream, 22, 30);
                    self.shake = self.shake.max(6);
                }
                Ev::ChargeAlert => self.parts.push(Part::new("fx.bang", x, y - 4, 40)),
                Ev::Wake(i) => {
                    let b = &w.bodies[*i as usize];
                    self.parts.push(Part::new("fx.bang", b.cx() / 256, b.y / 256 - 4, 40));
                }
                Ev::Sleep(i) => {
                    let b = &w.bodies[*i as usize];
                    self.parts.push(Part::new("fx.zzz", b.cx() / 256, b.y / 256 - 2, 40).vel(4, -6));
                }
                Ev::Down(_) | Ev::Defeat(_) => {
                    self.parts.push(Part::new("fx.stars", x, y - 12, 60));
                    self.burst(x, y, 8, cream, 18, 30);
                }
                Ev::Revive(_) | Ev::Heal => {
                    for _ in 0..6 {
                        let p = Part::new("fx.heal", x + self.rnd(25) - 12, y + self.rnd(13) - 6, 34).vel(0, -12);
                        self.parts.push(p);
                    }
                    self.ring(x, y, 4, 64, 24, gold);
                }
                Ev::Explode => {
                    self.parts.push(Part::new("fx.explosion", x, y, 32));
                    self.burst(x, y, 20, art.color("orange"), 40, 40);
                    self.shake = self.shake.max(10);
                }
                Ev::Pit(_) => self.burst(x, y, 10, cream, 16, 30),
                Ev::GetUp(_) => {
                    self.parts.push(Part::new("fx.dust", x, y, 24));
                    self.burst(x, y, 8, cream, 14, 24);
                }
                Ev::Bubble(i) => {
                    let b = &w.bodies[*i as usize];
                    self.ring(b.cx() / 256, b.cy() / 256, 2, 16, 14, art.color("teal"));
                }
                Ev::Pop(i) => {
                    let b = &w.bodies[*i as usize];
                    self.ring(b.cx() / 256, b.cy() / 256, 14, 26, 12, art.color("teal"));
                    self.burst(b.cx() / 256, b.cy() / 256, 8, art.color("teal"), 24, 20);
                }
                Ev::Freeze | Ev::Unfreeze => self.burst(x, y, 10, art.color("blue"), 16, 24),
                Ev::Summon | Ev::Dismiss | Ev::Shift(_) | Ev::ShiftFail => {
                    for _ in 0..5 {
                        let p = Part::new("fx.gas", x + self.rnd(17) - 8, y + self.rnd(13) - 6, 30)
                            .vel(self.rnd(9) - 4, -self.rnd(6));
                        self.parts.push(p);
                    }
                }
                Ev::Noise(r) => self.ring(x, y, 6, *r / 256, 30, gas),
                Ev::Chalk => self.parts.push(Part::new("fx.chalk", x, y, 16)),
                Ev::Tink => self.burst(x, y, 4, art.color("gold"), 14, 12),
                Ev::Gate(_) => self.burst(x, y, 6, art.color("grey_light"), 12, 20),
                Ev::Clear => {
                    let cols = ["gold", "red", "teal", "pink", "blue", "gas"];
                    for k in 0..60 {
                        let c = art.color(cols[k % cols.len()]);
                        let mut p =
                            Part::new("", self.rnd(640), -4 - self.rnd(60), 200).vel(self.rnd(9) - 4, 8 + self.rnd(10));
                        p.color = c;
                        p.size = 2;
                        p.g = 0;
                        p.fade = false;
                        self.parts.push(p);
                    }
                }
                Ev::Command => self.ring(x, y, 4, 18, 14, cream),
                _ => {}
            }
        }
        let _ = JIMOTHY;
        // Sweet Pete leaves a fleeting slime trail where his belly meets the surface.
        let p = &w.bodies[PETE];
        if p.alive && w.pete_dir != (0, 0) && w.tick.is_multiple_of(2) {
            let (x0, y0, x1, y1) = (p.x / 256, p.y / 256, p.right() / 256, p.bottom() / 256);
            let (cx, cy) = ((x0 + x1) / 2, (y0 + y1) / 2);
            let (x, y) = match crate::scene::pete_turn(w, p) {
                180 => (cx - 1, y0 - 1),
                90 => (x0 - 1, cy - 1),
                -90 => (x1 - 1, cy - 1),
                _ => (cx - 1, y1 - 1),
            };
            let mut s = Part::new("", x, y, 50 + self.rnd(16) as u32);
            s.color = if self.rnd(3) == 0 { gas } else { art.color("teal") };
            s.size = 2;
            self.parts.push(s);
        }
    }

    /// Advance effects by one tick.
    pub fn step(&mut self) {
        for p in &mut self.parts {
            p.t += 1;
            p.vy += p.g;
            p.x += p.vx;
            p.y += p.vy;
            p.rot += p.vrot;
        }
        self.parts.retain(|p| p.t < p.ttl);
        for r in &mut self.rings {
            r.t += 1;
        }
        self.rings.retain(|r| r.t < r.ttl);
        self.shake = (self.shake - 1).max(0);
        for t in &mut self.throw_pose {
            *t = t.saturating_sub(1);
        }
    }

    pub fn draw(&self, c: &mut Canvas, art: &Art) {
        for r in &self.rings {
            let k = r.t as i32 * 100 / r.ttl.max(1) as i32;
            let rad = r.r0 + (r.r1 - r.r0) * k / 100;
            let a = (255 - k * 255 / 100).clamp(0, 255) as u8;
            c.ring(r.x, r.y + OY, rad, r.color, a);
        }
        for p in &self.parts {
            let a = if p.fade && p.t * 3 > p.ttl * 2 {
                ((p.ttl - p.t) * 255 * 3 / p.ttl.max(1)).min(255) as u8
            } else {
                255
            };
            let (x, y) = (p.x / 16, p.y / 16 + OY);
            if p.spr.is_empty() {
                c.fill_rect_a(x, y, p.size, p.size, p.color, a);
                continue;
            }
            let o = Blit { flip_x: p.flip, alpha: a, rot: p.rot, ..Default::default() };
            draw_sprite(c, art, p.spr, p.t, x, y, &o);
        }
    }
}
