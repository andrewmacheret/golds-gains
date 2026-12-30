//! Solution scripts: a tiny command language that drives the sim to produce a replay.
//!
//! Scripts read like a walkthrough and are compiled by actually running the room, so
//! commands such as `walk_to` and `until` can react to the world. One player is
//! simulated: `as <hero>` swaps control, leaving the others unclaimed (exactly
//! like a solo player pressing swap).
//!
//! ```text
//! as uruk
//! walk_to 12          # centre of tile column 12
//! tap J               # buttons: L R U D J I X 1 2 3, combinable (DJ = down+jump)
//! hold R 20
//! until grounded
//! as otto
//! cast bubble felyna
//! expect gate door open
//! bench andead        # leave-one-out tests: Andead sits this one out
//! ```

use crate::body::{FIRST_ENTITY, HeroId, Kind};
use crate::fixed::*;
use crate::heroes::OTTO;
use crate::input::{Buttons, TickInput};
use crate::room::{RoomDef, lb10};
use crate::world::{AimKind, Target, World};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScriptError(pub String);

impl std::fmt::Display for ScriptError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ScriptError {}

pub const DEFAULT_TIMEOUT: u32 = 900;

struct Runner {
    w: World,
    inputs: Vec<TickInput>,
    cur: Option<usize>,
    also: [bool; 4],
    held: Buttons,
    line: usize,
}

type R<T> = Result<T, String>;

fn hero_arg(s: &str) -> R<usize> {
    HeroId::parse(s).map(|h| h.index()).ok_or_else(|| format!("unknown hero {s:?}"))
}

fn buttons_arg(s: &str) -> R<Buttons> {
    Buttons::from_letters(s).ok_or_else(|| format!("bad buttons {s:?} (use L R U D J I X 1 2 3)"))
}

fn subject(s: &str) -> Option<usize> {
    match s {
        "clippy" => Some(crate::body::CLIPPY),
        "jimothy" => Some(crate::body::JIMOTHY),
        "pete" => Some(crate::body::PETE),
        _ => HeroId::parse(s).map(|h| h.index()),
    }
}

fn num<T: std::str::FromStr>(s: Option<&&str>, what: &str) -> R<T> {
    s.ok_or_else(|| format!("missing {what}"))?.parse().map_err(|_| format!("bad {what}"))
}

impl Runner {
    fn tick(&mut self, b: Buttons) {
        let mut t: TickInput = [None; 4];
        for (h, slot) in t.iter_mut().enumerate() {
            if Some(h) == self.cur {
                *slot = Some(b);
            } else if self.also[h] {
                *slot = Some(Buttons::NONE);
            }
        }
        self.inputs.push(t);
        self.w.step(&t);
    }

    fn me(&self) -> R<usize> {
        self.cur.ok_or_else(|| "no hero selected (use `as <hero>`)".to_string())
    }

    fn cond(&self, args: &[&str]) -> R<bool> {
        let w = &self.w;
        let Some((&head, rest)) = args.split_first() else { return Err("missing condition".into()) };
        Ok(match head {
            "not" => !self.cond(rest)?,
            "cleared" => w.cleared,
            "solved" => w.challenge.as_ref().is_some_and(|c| c.solved),
            "tick" => w.tick >= num::<u32>(rest.first(), "tick")?,
            "bag" => match *rest.first().ok_or("bag low|frozen")? {
                "low" => crate::bag::low(w).ok_or("no bag")?,
                "frozen" => w.bodies.iter().any(|b| matches!(b.kind, Kind::Bag(_)) && b.frozen),
                s => return Err(format!("bad bag state {s:?}")),
            },
            "seesaw" => match *rest.first().ok_or("seesaw left|right|frozen")? {
                "left" => crate::seesaw::low_left(w).ok_or("no seesaw")?,
                "right" => !crate::seesaw::low_left(w).ok_or("no seesaw")?,
                "frozen" => crate::seesaw::frozen(w),
                s => return Err(format!("bad seesaw state {s:?}")),
            },
            "squeak" => match *rest.first().ok_or("squeak sanded|out")? {
                "sanded" => crate::squeak::sanded(w),
                "out" => crate::squeak::out(w),
                s => return Err(format!("bad squeak state {s:?}")),
            },
            "boulder" => {
                let b = w.bodies.iter().find(|b| matches!(b.kind, Kind::Boulder(_))).ok_or("no boulder")?;
                match *rest.first().ok_or("boulder frozen|below <row>")? {
                    "frozen" => b.frozen,
                    "below" => b.y >= px((num::<f32>(rest.get(1), "tile row")? * 16.0) as i32),
                    s => return Err(format!("bad boulder state {s:?}")),
                }
            }
            "fist" => {
                let n: usize = num(rest.first(), "fist number")?;
                let (top, frozen) = crate::squeak::fist(w, n).ok_or_else(|| format!("no fist #{n}"))?;
                match *rest.get(1).ok_or("fist frozen|above <row>")? {
                    "frozen" => frozen,
                    "above" => top < px((num::<f32>(rest.get(2), "tile row")? * 16.0) as i32),
                    s => return Err(format!("bad fist state {s:?}")),
                }
            }
            "brody" => match *rest.first().ok_or("brody asleep|listening|robbed")? {
                "asleep" => crate::brody::asleep(w),
                "listening" => crate::brody::listening(w),
                "robbed" => crate::brody::robbed(w),
                s => return Err(format!("bad brody state {s:?}")),
            },
            "gate" | "lever" | "button" => {
                let id = *rest.first().ok_or("missing id")?;
                let state = *rest.get(1).ok_or("missing state")?;
                let v = match head {
                    "gate" => w.gates.iter().find(|g| g.id == id).map(|g| g.open),
                    "lever" => w.levers.iter().find(|l| l.id == id).map(|l| l.on),
                    _ => w.buttons.iter().find(|b| b.id == id).map(|b| b.pressed),
                }
                .ok_or_else(|| format!("no {head} {id:?}"))?;
                match state {
                    "open" | "on" | "pressed" => v,
                    "closed" | "off" | "up" => !v,
                    _ => return Err(format!("bad state {state:?}")),
                }
            }
            "scale" => {
                let id = *rest.first().ok_or("missing scale id")?;
                let lb: f32 = num(rest.get(1), "weight")?;
                w.scale_reading(id).ok_or_else(|| format!("no scale {id:?}"))? == lb10(lb)
            }
            "enemy" => {
                let n: usize = num(rest.first(), "enemy number")?;
                let j = (FIRST_ENTITY..w.bodies.len())
                    .filter(|&j| w.bodies[j].is_enemy())
                    .nth(n)
                    .ok_or_else(|| format!("no enemy #{n}"))?;
                let b = &w.bodies[j];
                match *rest.get(1).ok_or("missing enemy state")? {
                    "asleep" => b.alive && b.asleep,
                    "awake" => b.alive && !b.asleep,
                    "frozen" => b.frozen,
                    "past" => b.cx() >= px((num::<f32>(rest.get(2), "tile x")? * 16.0) as i32 + 8),
                    "before" => b.cx() <= px((num::<f32>(rest.get(2), "tile x")? * 16.0) as i32 + 8),
                    s => return Err(format!("bad enemy state {s:?}")),
                }
            }
            _ => {
                // `[subject] <state> [args]`; subject is a hero, `clippy` or `jimothy`.
                let (h, state, rest) = match subject(head) {
                    Some(h) => {
                        let (&st, more) = rest.split_first().ok_or("missing state")?;
                        (h, st, more)
                    }
                    None => (self.me()?, head, rest),
                };
                let b = &w.bodies[h];
                let tile_c = |a: Option<&&str>, what: &str| -> R<i32> {
                    let t: f32 = num(a, what)?;
                    Ok(px((t * 16.0) as i32 + 8))
                };
                match state {
                    "past" => return Ok(b.cx() >= tile_c(rest.first(), "tile x")?),
                    "before" => return Ok(b.cx() <= tile_c(rest.first(), "tile x")?),
                    "above" => return Ok(b.cy() <= tile_c(rest.first(), "tile y")?),
                    "below" => return Ok(b.cy() >= tile_c(rest.first(), "tile y")?),
                    "at" => {
                        let tx: i32 = num(rest.first(), "tile x")?;
                        let ty: i32 = num(rest.get(1), "tile y")?;
                        return Ok(to_tile(b.cx()) == tx && to_tile(b.cy()) == ty);
                    }
                    "alive" => return Ok(b.alive),
                    "on" => {
                        let other = hero_arg(rest.first().ok_or("on <hero>")?)?;
                        return Ok(b.grounded && b.support == crate::body::Support::Body(other as u16));
                    }
                    "grounded" => return Ok(b.grounded),
                    "still" => return Ok(b.grounded && b.vx == 0 && b.vy == 0),
                    "airborne" => return Ok(!b.grounded),
                    "apex" => return Ok(!b.grounded && b.vy >= 0),
                    "rising" => return Ok(!b.grounded && b.vy < 0),
                    "carrying" => return Ok(b.carrying.is_some()),
                    "empty" => return Ok(b.carrying.is_none()),
                    "carried" => return Ok(b.carried_by.is_some()),
                    "flying" => return Ok(b.flight.is_some()),
                    "frozen" => return Ok(b.frozen),
                    "bubbled" => return Ok(b.bubble),
                    _ => {}
                }
                if h >= 4 {
                    return Err(format!("unknown familiar condition {state:?}"));
                }
                let hs = &w.heroes[h];
                match state {
                    "downed" => hs.downed,
                    "up" => !hs.downed,
                    "braced" => hs.braced,
                    "charging" => hs.charge != crate::world::Charge::Idle,
                    "fleeing" => hs.fleeing,
                    "climbing" => hs.climbing,
                    "elf" | "panther" => hs.form.name().eq_ignore_ascii_case(state),
                    "in_exit" => crate::body::point_in(w.exit, b.cx(), b.cy()),
                    "pips" => hs.pips == num::<u8>(rest.first(), "pip count")?,
                    _ => return Err(format!("unknown condition {state:?}")),
                }
            }
        })
    }

    fn until(&mut self, args: &[&str]) -> R<()> {
        let (cond, timeout) = match args.iter().position(|a| *a == "within") {
            Some(p) => (&args[..p], num(args.get(p + 1), "timeout")?),
            None => (args, DEFAULT_TIMEOUT),
        };
        for _ in 0..timeout {
            if self.cond(cond)? {
                return Ok(());
            }
            self.tick(self.held);
        }
        if self.cond(cond)? {
            return Ok(());
        }
        Err(format!("timed out after {timeout} ticks waiting for `{}`", cond.join(" ")))
    }

    fn walk_to(&mut self, args: &[&str]) -> R<()> {
        let me = self.me()?;
        let x: f32 = num(args.first(), "tile x")?;
        let timeout: u32 = match args.get(1) {
            Some(t) => t.parse().map_err(|_| "bad timeout")?,
            None => DEFAULT_TIMEOUT,
        };
        let target = px((x * 16.0) as i32 + 8);
        let mut stuck = 0;
        for _ in 0..timeout {
            let b = &self.w.bodies[me];
            let dx = target - b.cx();
            // Release a little early so braking lands us on target.
            let lead = b.vx.abs() * 2;
            if dx.abs() <= px(1).max(lead) && (b.vx == 0 || dx.signum() == b.vx.signum()) {
                let held = self.held;
                for _ in 0..30 {
                    if self.w.bodies[me].vx == 0 && self.w.bodies[me].grounded {
                        break;
                    }
                    self.tick(held);
                }
                return Ok(());
            }
            let before = b.x;
            let dir = if dx > 0 { Buttons::RIGHT } else { Buttons::LEFT };
            self.tick(self.held.without(Buttons::LEFT | Buttons::RIGHT) | dir);
            if self.w.bodies[me].x == before {
                stuck += 1;
                if stuck > 30 {
                    return Err(format!("walk_to {x}: stuck at tile {}", to_tile(self.w.bodies[me].cx())));
                }
            } else {
                stuck = 0;
            }
        }
        Err(format!("walk_to {x}: timed out"))
    }

    fn cast(&mut self, args: &[&str]) -> R<()> {
        if self.cur != Some(OTTO) {
            return Err("cast needs `as otto`".into());
        }
        let (kind, btn) = match *args.first().ok_or("cast bubble|freeze <target>")? {
            "bubble" => (AimKind::Bubble, Buttons::A1),
            "freeze" => (AimKind::Freeze, Buttons::A2),
            k => return Err(format!("unknown spell {k:?}")),
        };
        let spec = *args.get(1).ok_or("missing target")?;
        self.tick(self.held | btn);
        for _ in 0..16 {
            let aim = self.w.heroes[OTTO].aim.ok_or("aim was interrupted")?;
            if aim.kind == kind && aim.target.is_some_and(|t| self.matches(t, spec)) {
                self.tick(self.held);
                return Ok(());
            }
            self.tick(self.held | btn | Buttons::RIGHT);
            self.tick(self.held | btn);
        }
        self.tick(self.held);
        Err(format!("no {spec:?} among Otto's targets"))
    }

    fn matches(&self, t: Target, spec: &str) -> bool {
        match t {
            Target::Arrow(_) => spec == "arrow",
            Target::Body(j) => {
                let j = j as usize;
                if let Some(h) = HeroId::parse(spec) {
                    return h.index() == j;
                }
                if let Some(n) = spec.strip_prefix('#') {
                    return n.parse() == Ok(j);
                }
                let k = &self.w.bodies[j].kind;
                if let Kind::Object(o) = k {
                    return format!("{o:?}").eq_ignore_ascii_case(spec);
                }
                matches!(
                    (spec, k),
                    ("rat", Kind::Rat(_))
                        | ("archer", Kind::Archer(_))
                        | ("plate", Kind::Plate)
                        | ("jimothy", Kind::Jimothy)
                        | ("bag", Kind::Bag(_))
                        | ("fist", Kind::Fist(_))
                        | ("boulder", Kind::Boulder(_))
                        | ("seesaw", Kind::Seesaw(_))
                )
            }
        }
    }

    fn command(&mut self, line: &str) -> R<()> {
        let words: Vec<&str> = line.split_whitespace().collect();
        let Some((&cmd, args)) = words.split_first() else { return Ok(()) };
        match cmd {
            "as" => {
                self.cur = Some(hero_arg(args.first().ok_or("as <hero>")?)?);
                self.held = Buttons::NONE;
            }
            // Leave a hero out of the room (leave-one-out tests): parked, frozen, not needed at the exit.
            "bench" => self.w.bench(hero_arg(args.first().ok_or("bench <hero>")?)?),
            "also" => self.also[hero_arg(args.first().ok_or("also <hero>")?)?] = true,
            "drop" => self.also[hero_arg(args.first().ok_or("drop <hero>")?)?] = false,
            "wait" => {
                for _ in 0..num::<u32>(args.first(), "tick count")? {
                    self.tick(self.held);
                }
            }
            "tap" => {
                self.me()?;
                let b = buttons_arg(args.first().ok_or("tap <buttons>")?)?;
                let n: u32 = match args.get(1) {
                    Some(n) => n.parse().map_err(|_| "bad count")?,
                    None => 1,
                };
                for _ in 0..n {
                    self.tick(self.held | b);
                    self.tick(self.held);
                }
            }
            "hold" => {
                self.me()?;
                let b = buttons_arg(args.first().ok_or("hold <buttons> <ticks>")?)?;
                for _ in 0..num::<u32>(args.get(1), "tick count")? {
                    self.tick(self.held | b);
                }
            }
            "press" => self.held = self.held | buttons_arg(args.first().ok_or("press <buttons>")?)?,
            "release" => {
                self.held = match args.first() {
                    Some(b) => self.held.without(buttons_arg(b)?),
                    None => Buttons::NONE,
                }
            }
            "face" => {
                let b = match *args.first().ok_or("face left|right")? {
                    "left" => Buttons::LEFT,
                    "right" => Buttons::RIGHT,
                    d => return Err(format!("bad direction {d:?}")),
                };
                self.tick(self.held | b);
                self.tick(self.held);
            }
            "walk_to" => self.walk_to(args)?,
            "until" => self.until(args)?,
            "expect" => {
                if !self.cond(args)? {
                    return Err(format!("expectation failed: {}", args.join(" ")));
                }
            }
            "cast" => self.cast(args)?,
            "power" => {
                let me = self.me()?;
                let p: u8 = num(args.first(), "power 0-3")?;
                for _ in 0..6 {
                    let cur = self.w.heroes[me].power;
                    if cur == p {
                        return Ok(());
                    }
                    let b = if cur < p { Buttons::UP } else { Buttons::DOWN };
                    self.tick(self.held | b);
                    self.tick(self.held);
                }
                return Err("couldn't set throw power (not carrying?)".into());
            }
            _ => return Err(format!("unknown command {cmd:?}")),
        }
        Ok(())
    }
}

/// Run a script against a fresh copy of the room, returning the inputs it produced and the final world.
pub fn compile(def: &RoomDef, src: &str) -> Result<(Vec<TickInput>, World), ScriptError> {
    let (inputs, w, res) = run(def, src);
    res.map(|_| (inputs, w))
}

/// Like [`compile`], but keeps the inputs and world up to the point a command failed.
pub fn run(def: &RoomDef, src: &str) -> (Vec<TickInput>, World, Result<(), ScriptError>) {
    let mut r =
        Runner { w: World::new(def), inputs: Vec::new(), cur: None, also: [false; 4], held: Buttons::NONE, line: 0 };
    for (n, raw) in src.lines().enumerate() {
        r.line = n + 1;
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        if let Err(e) = r.command(line) {
            let err = ScriptError(format!("{}: line {} `{line}` (tick {}): {e}", def.key, r.line, r.w.tick));
            return (r.inputs, r.w, Err(err));
        }
    }
    (r.inputs, r.w, Ok(()))
}
