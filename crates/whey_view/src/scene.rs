//! Drawing the room: background, tiles, mechanisms, bodies, projectiles and overlays.

use whey_art::{Art, Blit, Canvas, Rgba};
use whey_sim::body::{Body, CLIPPY, FIRST_ENTITY, Form, JIMOTHY, Kind, Npc, PETE, RatState};
use whey_sim::fixed::{TILE, to_px};
use whey_sim::heroes::{ANDEAD, FELYNA, OTTO, URUK};
use whey_sim::room::{Cond, GateMode, RoomDef};
use whey_sim::tiles::Tile;
use whey_sim::world::{AimKind, Charge, StaticKind, Target};
use whey_sim::{World, preview};

use crate::fx::Fx;
use crate::glyph::{self, DeviceKind};
use crate::{Hud, OY, PLAYER_COLORS, draw_sprite, lb_text};

fn hash(x: i32, y: i32) -> u32 {
    let mut h = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77);
    h ^= h >> 15;
    h.wrapping_mul(0xC2B2_AE3D)
}

pub fn background(c: &mut Canvas, art: &Art, def: &RoomDef, tick: u32) {
    c.clear(art.color("bg_deep"));
    let gw = def.grid.w;
    let gh = def.grid.h;
    for ty in 0..gh {
        for tx in 0..gw {
            draw_sprite(c, art, "bg.wall", 0, tx * TILE, ty * TILE + OY, &Blit::default());
        }
    }
    for (ty, row) in def.bg.iter().enumerate() {
        for (tx, ch) in row.iter().enumerate() {
            let name = match ch {
                'W' => "bg.window",
                'P' => "bg.poster",
                'R' => "bg.rack",
                'M' => "bg.mirror",
                'B' => "bg.banner",
                'b' => "bg.bench",
                'p' => "bg.blueprint",
                't' => "bg.torch",
                'c' => "bg.chain",
                'h' => "bg.hook",
                'v' => "tile.vent",
                '!' => "bg.climb_or_die",
                _ => continue,
            };
            draw_sprite(c, art, name, tick, tx as i32 * TILE, ty as i32 * TILE + OY, &Blit::default());
        }
    }
}

fn solid_like(t: Tile) -> bool {
    matches!(t, Tile::Solid | Tile::Cracked)
}

pub fn tiles(c: &mut Canvas, art: &Art, w: &World) {
    let g = &w.grid;
    for ty in 0..g.h {
        for tx in 0..g.w {
            let t = g.get(tx, ty);
            let (x, y) = (tx * TILE, ty * TILE + OY);
            let o = Blit::default();
            match t {
                Tile::Empty => {}
                Tile::Solid => {
                    let above = ty > 0 && solid_like(g.get(tx, ty - 1));
                    let name = if !above && ty > 0 {
                        "tile.top"
                    } else if hash(tx, ty).is_multiple_of(6) {
                        "tile.fill.alt"
                    } else {
                        "tile.fill"
                    };
                    draw_sprite(c, art, name, 0, x, y, &o);
                }
                Tile::OneWay => {
                    draw_sprite(c, art, "tile.oneway", 0, x, y, &o);
                }
                Tile::Cracked => {
                    draw_sprite(c, art, "tile.cracked", 0, x, y, &o);
                }
                Tile::Mirror => {
                    // One tall panel: rails on the ends, the reflected flexer in the middle.
                    let is_m = |yy: i32| g.get(tx, yy) == Tile::Mirror;
                    let above = ty > 0 && is_m(ty - 1);
                    let below = is_m(ty + 1);
                    let depth = (0..ty).rev().take_while(|&yy| is_m(yy)).count();
                    let (name, frame) = match (above, below) {
                        (false, false) => ("tile.mirror", 0),
                        (false, true) => ("tile.mirror.top", 0),
                        (true, false) => ("tile.mirror.bot", 0),
                        (true, true) => ("tile.mirror.mid", (depth as u32 + 2) % 3),
                    };
                    // Frames are 8 ticks long: pick the still by its start tick.
                    draw_sprite(c, art, name, frame * 8, x, y, &o);
                }
                Tile::Web => {
                    draw_sprite(c, art, "tile.web", 0, x, y, &o);
                }
                Tile::Grate => {
                    draw_sprite(c, art, "tile.grate", 0, x, y, &o);
                }
                Tile::Holds => {
                    draw_sprite(c, art, "tile.holds", 0, x, y, &o);
                }
                Tile::Salt => {
                    draw_sprite(c, art, "tile.salt", 0, x, y, &o);
                }
                Tile::Ladder => {
                    draw_sprite(c, art, "tile.ladder", 0, x, y, &o);
                }
                Tile::Scale(_) => {
                    c.fill_rect(x, y, TILE, TILE, art.color("grey_dark"));
                    c.fill_rect(x, y, TILE, 3, art.color("grey_light"));
                    c.fill_rect(x, y + 3, TILE, 1, art.color("grey"));
                    c.fill_rect(x, y + TILE - 2, TILE, 2, art.color("ink"));
                }
                Tile::DoorClosed(g) | Tile::DoorOpen(g) => {
                    let open = matches!(t, Tile::DoorOpen(_));
                    let gate = w.gates.get(g as usize);
                    match gate.and_then(|g| g.look.as_deref()) {
                        Some("revdoor") => {
                            // One 3-tile sprite from the gate's top-left tile.
                            if let Some(g) = gate.filter(|g| (g.tx, g.ty) == (tx, ty)) {
                                let name = if g.open { "revdoor.open" } else { "revdoor.closed" };
                                draw_sprite(c, art, name, 0, x, y, &o);
                            }
                        }
                        look => {
                            let name = look.map_or("gate.door".to_string(), |l| format!("tile.{l}"));
                            let o = Blit { alpha: if open { 40 } else { 255 }, ..Default::default() };
                            draw_sprite(c, art, &name, 0, x, y, &o);
                        }
                    }
                }
                Tile::BridgeOn(g) => {
                    let look = w.gates.get(g as usize).and_then(|g| g.look.as_deref());
                    let name = look.map_or("gate.bridge".to_string(), |l| format!("tile.{l}"));
                    draw_sprite(c, art, &name, 0, x, y, &o);
                }
                Tile::CatFlap => {
                    let top = ty == 0 || g.get(tx, ty - 1) != Tile::CatFlap;
                    draw_sprite(c, art, if top { "tile.catflap.top" } else { "tile.catflap" }, 0, x, y, &o);
                }
                Tile::Rope => {
                    draw_sprite(c, art, "tile.rope", 0, x, y, &o);
                }
                Tile::BridgeOff(_) => {
                    let col = art.color("gold_dark");
                    for k in (0..TILE).step_by(4) {
                        c.put_a(x + k, y, col, 160);
                        c.put_a(x + k, y + 5, col, 160);
                    }
                }
            }
        }
    }
}

/// Short Formulas label for a gate condition, e.g. "1/2", "NEEDS 135", "LEVER".
fn cond_text(w: &World, cond: &Cond) -> String {
    match cond {
        Cond::Lever(_) => "LEVER".into(),
        Cond::Button(_) => "BUTTON".into(),
        Cond::ScaleExact(_, lb) => format!("NEEDS {}", lb_text((*lb * 10.0).round() as i32)),
        Cond::All(v) | Cond::Any(v) if v.len() > 1 => {
            let sat = v.iter().filter(|c| whey_sim::mechs::eval(w, c)).count();
            let need = if matches!(cond, Cond::All(_)) { v.len() } else { 1 };
            format!("{sat}/{need}")
        }
        Cond::All(v) | Cond::Any(v) => v.first().map(|c| cond_text(w, c)).unwrap_or_default(),
        Cond::Not(c) => format!("NOT {}", cond_text(w, c)),
        Cond::Down(_) => "KNOCK IT DOWN".into(),
        Cond::Fused => "HUG IT OUT".into(),
        Cond::Signed => "SIGN IT".into(),
    }
}

/// The exact reading (in tenths of a lb) `cond` asks of scale `id`, if any.
fn scale_target(cond: &Cond, id: &str) -> Option<i32> {
    match cond {
        Cond::ScaleExact(s, lb) if s == id => Some((*lb * 10.0).round() as i32),
        Cond::All(v) | Cond::Any(v) => v.iter().find_map(|c| scale_target(c, id)),
        Cond::Not(c) => scale_target(c, id),
        _ => None,
    }
}

/// Levers, buttons, scales, statics, signs and the exit.
/// Otto (and only Otto) reads fine print up close: anywhere under the line of text, or within a
/// few tiles of either end and looking its way. `x0..x1` is the text's span in pixels.
fn reads_up_close(w: &World, x0: i32, x1: i32, ty: i32) -> bool {
    let o = &w.bodies[OTTO];
    if !o.alive || w.heroes[OTTO].downed {
        return false;
    }
    let (fx, fy) = (to_px(o.cx()), to_px(o.cy()));
    let dy = ty * TILE + 8 - fy;
    let dx = if fx < x0 {
        x0 - fx
    } else if fx > x1 {
        x1 - fx
    } else {
        0
    };
    dy.abs() <= 10 * TILE && dx.abs() <= 4 * TILE && (dx == 0 || dx.signum() == o.facing.signum())
}

/// A tick on everything that's satisfied, drawn over whoever's standing there: a pressed plate
/// or button, a scale at the weight a gate wants, a signature plate with someone on it (gold, then
/// teal once the waiver's signed).
/// Ticks sit at a plate's right edge, clear of the weight read-out at the feet of whoever's on it.
const SIDE: i32 = 20;

pub fn satisfied_marks(c: &mut Canvas, art: &Art, w: &World) {
    let teal = art.color("teal");
    for b in &w.buttons {
        if b.pressed && (b.look.is_none() || !b.target) {
            if b.target {
                satisfied(c, art, b.tx * TILE + 8, b.ty * TILE + OY - 1, teal);
            } else {
                satisfied(c, art, b.tx * TILE + SIDE, (b.ty + 1) * TILE + OY - 3, teal);
            }
        }
    }
    for s in &w.scales {
        if w.gates.iter().filter_map(|g| scale_target(&g.cond, &s.id)).any(|lb| lb == s.reading) {
            satisfied(c, art, (s.tx + s.width) * TILE - 4, (s.ty + 1) * TILE + OY - 3, teal);
        }
    }
    let signed = whey_sim::waiver::signed(w);
    for p in &w.waiver.plates {
        if signed {
            satisfied(c, art, p.tx * TILE + SIDE, (p.ty + 1) * TILE + OY - 3, teal);
        } else if whey_sim::waiver::occupied(w, p) {
            // Somebody's on it, but a tick means the door's happy: until then, a plain dot.
            c.fill_rect_a(p.tx * TILE + SIDE - 1, (p.ty + 1) * TILE + OY - 7, 3, 3, art.color("grey_light"), 220);
        }
    }
}

fn satisfied(c: &mut Canvas, art: &Art, x: i32, bottom: i32, col: Rgba) {
    const TICK: [(i32, i32); 6] = [(-3, -2), (-2, -1), (-1, 0), (0, -1), (1, -2), (2, -3)];
    let ink = art.color("ink");
    for &(dx, dy) in &TICK {
        for (ox, oy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
            c.put_a(x + dx + ox, bottom + dy + oy, ink, 255);
        }
    }
    for &(dx, dy) in &TICK {
        c.put_a(x + dx, bottom + dy, col, 255);
    }
}

/// The cable runs from the crank over a pulley to the three-tile sling.
fn draw_belay(c: &mut Canvas, art: &Art, w: &World, lift: &whey_sim::bouldering::Belay) {
    let (ink, gold, teal) = (art.color("ink"), art.color("gold"), art.color("teal"));
    let lever = &w.levers[lift.lever];
    let (crank, deck) = (lever.tx * TILE + 8, to_px(lift.deck(w)) + OY);
    let (x, y) = (lift.x * TILE + 8, to_px(lift.y) + OY);
    let pulley = deck - 46;
    let anchor = w.buttons.iter().find(|b| b.id == lift.anchor);
    let last = lift.last_trip(w);
    let line = if last || anchor.is_some_and(|a| a.pressed) { teal } else { gold };
    c.line(crank, deck - 10, x, pulley, ink);
    c.line(crank, deck - 11, x, pulley - 1, line);
    c.fill_rect(x - 1, pulley, 3, y - 28 - pulley, ink);
    c.line(x, pulley, x, y - 28, line);
    c.panel(x - 5, pulley - 5, 11, 11, art.color("grey"), ink);
    c.panel(x - 2, pulley - 2, 5, 5, gold, ink);
    for side in [-1, 1] {
        let edge = x + side * 23;
        c.line(x, y - 28, edge, y - 14, line);
        c.fill_rect(edge - 1, y - 14, 3, 14, ink);
        c.line(edge, y - 14, edge, y - 2, line);
    }
    c.panel(x - 24, y - 5, 49, 5, line, ink);
    for i in -2..=2 {
        c.fill_rect(x + i * 9 - 1, y - 4, 3, 3, ink);
    }
    draw_sprite(c, art, "winch", 0, crank, deck - 1, &Blit::default());
    let (dx, dy) = if lever.on { [(9, 0), (0, 9), (-9, 0), (0, -9)][(w.tick / 5 % 4) as usize] } else { (-7, -7) };
    c.line(crank, deck - 11, crank + dx, deck - 11 + dy, gold);
    c.panel(crank + dx - 2, deck - 13 + dy, 5, 5, gold, ink);
    if let Some(a) = anchor {
        let label = if last { "SOLO" } else { "300 LB" };
        c.text_outline(
            a.tx * TILE + 8 - whey_art::canvas::text_width(label) / 2,
            a.ty * TILE + OY - 29,
            label,
            line,
            ink,
        );
    }
}

pub fn mechanisms(c: &mut Canvas, art: &Art, w: &World, formulas: bool) {
    let ink = art.color("ink");
    let teal = art.color("teal");
    let cream = art.color("cream");
    // Exit.
    let (ex0, ey0, ex1, ey1) = w.exit;
    let inside = (0..4).filter(|&h| w.bodies[h].overlaps_rect(w.exit) && !w.heroes[h].downed).count();
    let locked = w.challenge.as_ref().is_some_and(|c| !c.solved);
    let exit_spr = if !locked && (inside > 0 || w.cleared) { "exit.open" } else { "exit.closed" };
    let ecx = to_px(ex0 + ex1) / 2;
    draw_sprite(c, art, exit_spr, w.tick, ecx, to_px(ey1) + OY - 1, &Blit::default());
    // Squeak's red corner and blue pad: coloured mats on the floor.
    for (thing, (x0, _, x1, y1)) in whey_sim::squeak::marks(w) {
        let col = match thing {
            whey_sim::barks::Thing::RedCorner => art.color("red"),
            whey_sim::barks::Thing::BluePad => art.color("blue"),
            _ => continue,
        };
        let (x0, x1, y1) = (to_px(x0), to_px(x1), to_px(y1) + OY);
        c.fill_rect_a(x0, y1 - 3, x1 - x0, 3, col, 200);
        c.fill_rect_a(x0, y1 - 12, x1 - x0, 9, col, 40);
    }
    let label = if locked { "LOCKED".into() } else { format!("{inside}/4") };
    crate::challenge::draw(c, art, w, formulas);
    let lw = whey_art::canvas::text_width(&label);
    c.text_outline(ecx - lw / 2, to_px(ey0) + OY - 10, &label, if inside == 4 { teal } else { cream }, ink);

    for b in &w.bodies {
        let Kind::Boulder(rock) = &b.kind else { continue };
        let (x, y) = (to_px(b.cx()), to_px(b.spawn.1) + b.h + OY);
        // Split cradle and a chalk mark on each side of the catch zone.
        for side in [-1, 1] {
            let edge = x + side * 18;
            c.panel(edge - 2, y - 6, 5, 10, art.color("grey"), ink);
            if !rock.falling {
                c.line(edge, y, x + side * 4, y, art.color("gold_dark"));
            }
            for above in [3, 2] {
                let y = to_px(rock.trigger) - above * TILE + OY;
                c.line(edge - 3, y, edge + 3, y, cream);
                c.line(edge - 2, y + 1, edge + 1, y + 1, art.color("grey"));
            }
        }
    }
    if let Some(lift) = &w.belay {
        draw_belay(c, art, w, lift);
    }
    for (i, l) in w.levers.iter().enumerate() {
        if w.belay.as_ref().is_some_and(|b| b.lever == i) {
            continue;
        }
        let kind = if l.heavy {
            "heavy."
        } else if l.stiff {
            "stiff."
        } else {
            ""
        };
        let name = match &l.look {
            Some(look) => look.clone(),
            None => format!("lever.{kind}{}", if l.on { "on" } else { "off" }),
        };
        // A pulled pin slides out to the right.
        let dx = if l.look.is_some() && l.on { 6 } else { 0 };
        draw_sprite(c, art, &name, 0, l.tx * TILE + 8 + dx, (l.ty + 1) * TILE + OY - 1, &Blit::default());
    }
    for p in &w.props {
        let alt = p.alt.as_ref().filter(|_| p.when.as_ref().is_some_and(|c| whey_sim::mechs::eval(w, c)));
        let name = alt.unwrap_or(&p.sprite);
        draw_sprite(c, art, name, w.tick, p.tx * TILE + 8, (p.ty + 1) * TILE + OY - 1, &Blit::default());
    }
    // Brody's waiver (2-3): numbered signature plates, a dark cubby, and the fine print.
    for p in &w.waiver.plates {
        let (x, bottom) = (p.tx * TILE + 8, (p.ty + 1) * TILE + OY - 1);
        if p.dark {
            c.fill_rect_a(p.tx * TILE - 12, p.ty * TILE + OY - 16, 40, 32, ink, 120);
        }
        draw_sprite(c, art, "sig_plate", w.tick, x, bottom, &Blit::default());
        let n = p.n.to_string();
        c.tiny_outline(x - whey_art::canvas::tiny_width(&n) / 2, bottom - 14, &n, art.color("gold"), ink);
    }
    for k in &w.waiver.clauses {
        // Invisible ink reads as such until the chalk dusts it. The term binds either way.
        let dusted = k.ink.as_ref().is_none_or(|c| whey_sim::mechs::eval(w, c));
        let s = if dusted { format!("{}. {}", k.n, k.text) } else { format!("{}. [INVISIBLE INK]", k.n) };
        let tw = whey_art::canvas::text_width(&s);
        let x0 = (k.tx * TILE).min(638 - tw);
        if !dusted && (w.tick / 6 + k.n as u32).is_multiple_of(5) {
            c.fill_rect_a(x0 + (w.tick as i32 * 3) % 28, k.ty * TILE + OY + 6, 2, 2, cream, 140);
        }
        if !reads_up_close(w, x0, x0 + tw, k.ty) {
            // Too small to read from here: a scribble of fine print on the wall.
            let (x, y) = (k.tx * TILE, k.ty * TILE + OY + 7);
            let col = if k.ink.is_some() { cream } else { art.color("grey") };
            for (i, len) in [5, 3, 6, 4, 2].into_iter().enumerate() {
                let x0 = x + [0, 6, 10, 17, 22][i];
                c.fill_rect_a(x0, y, len, 1, col, 110);
            }
            continue;
        }
        let col = if k.ink.is_some() { cream } else { teal };
        c.text_outline(x0, k.ty * TILE + OY + 4, &s, col, ink);
    }
    for &(tx, ty) in &w.hug_pads {
        draw_sprite(c, art, "hug_pad", w.tick, tx * TILE + 8, (ty + 1) * TILE + OY - 1, &Blit::default());
    }
    for k in &w.bonkers {
        let name = if k.swing > 0 { "bonker.bonk" } else { "bonker.idle" };
        draw_sprite(c, art, name, w.tick, k.tx * TILE + 8, (k.ty + 1) * TILE + OY - 1, &Blit::default());
    }
    for b in &w.buttons {
        if b.target {
            let name = match (b.look.as_deref(), b.pressed) {
                (Some("bell"), true) => "bell.ring".to_string(),
                (Some("bell"), false) => "bell.idle".to_string(),
                (Some(l), _) => l.to_string(),
                (None, true) => "button.target.on".to_string(),
                (None, false) => "button.target.off".to_string(),
            };
            if b.look.as_deref() == Some("ink") {
                // Invisible ink: a faint smudge until the chalk dusts it, then a white wash.
                let a = if b.pressed { 70 } else { 28 };
                c.fill_rect_a(b.tx * TILE - 4, b.ty * TILE + OY + 2, 24, 12, cream, a);
            } else if b.look.is_some() {
                let squash = if b.pressed && b.look.as_deref() != Some("bell") { 2 } else { 0 };
                draw_sprite(
                    c,
                    art,
                    &name,
                    w.tick,
                    b.tx * TILE + 8,
                    (b.ty + 1) * TILE + OY - 1 + squash,
                    &Blit::default(),
                );
            } else {
                draw_sprite(c, art, &name, w.tick, b.tx * TILE + 8, b.ty * TILE + 8 + OY, &Blit::default());
            }
            if b.pressed && !b.latch && b.timer > 0 {
                // Countdown pips.
                let n = (b.timer + 59) / 60;
                for k in 0..n {
                    c.fill_rect(b.tx * TILE + 3 + k * 4, b.ty * TILE + OY - 3, 3, 2, teal);
                }
            }
        } else if let Some(look) = b.look.as_deref() {
            // A custom weight plate, e.g. Logan's counterweight lift (it raises the cage key).
            let squash = if b.pressed { 2 } else { 0 };
            let base = (b.ty + 1) * TILE + OY - 1;
            draw_sprite(c, art, look, 0, b.tx * TILE + 8, base + squash, &Blit::default());
            if look == "lift" {
                let ky = if b.pressed { base - 40 } else { base - 14 };
                c.line(b.tx * TILE + 8, ky - 7, b.tx * TILE + 8, base - 48, art.color("grey"));
                draw_sprite(c, art, "cage_key", w.tick, b.tx * TILE + 8, ky, &Blit::default());
            }
            if formulas {
                let s = format!("{}/{}", lb_text(b.load), lb_text(b.threshold));
                let sw = whey_art::canvas::tiny_width(&s);
                c.tiny_outline(b.tx * TILE + 8 - sw / 2, (b.ty + 1) * TILE + OY - 12, &s, teal, ink);
            }
        } else {
            let name = if b.pressed { "button.down" } else { "button.up" };
            draw_sprite(c, art, name, 0, b.tx * TILE + 8, (b.ty + 1) * TILE + OY - 1, &Blit::default());
            if formulas {
                let s = format!("{}/{}", lb_text(b.load), lb_text(b.threshold));
                let sw = whey_art::canvas::tiny_width(&s);
                c.tiny_outline(b.tx * TILE + 8 - sw / 2, (b.ty + 1) * TILE + OY - 12, &s, teal, ink);
            }
        }
    }
    for s in &w.scales {
        let x0 = s.tx * TILE;
        let wpx = s.width * TILE;
        let cx = x0 + wpx / 2;
        let y = s.ty * TILE + OY;
        draw_sprite(c, art, "scale.readout", 0, cx, y + TILE + 9, &Blit::default());
        let txt = lb_text(s.reading);
        let tw = whey_art::canvas::tiny_width(&txt);
        c.tiny(cx - tw / 2, y + TILE + 2, &txt, ink);
        if formulas {
            // The weight some gate wants on this scale, e.g. "320/345".
            if let Some(lb) = w.gates.iter().find_map(|g| scale_target(&g.cond, &s.id)) {
                let goal = format!("{}/{}", txt, lb_text(lb));
                let gw = whey_art::canvas::tiny_width(&goal);
                let col = if s.reading == lb { teal } else { art.color("gold") };
                c.tiny_outline(cx - gw / 2, y + TILE + 12, &goal, col, ink);
            }
        }
    }
    for g in &w.gates {
        if formulas && !g.open {
            let s = cond_text(w, &g.cond);
            let x = g.tx * TILE + g.w * 8;
            let tw = whey_art::canvas::text_width(&s);
            let y = if g.mode == GateMode::Door { g.ty * TILE + OY - 10 } else { g.ty * TILE + OY - 11 };
            c.text_outline((x - tw / 2).clamp(1, 639 - tw), y, &s, art.color("gold"), ink);
        }
    }
    for s in &w.statics {
        let name = match s.kind {
            StaticKind::Fountain => "fountain",
            StaticKind::Shake => "shake",
            StaticKind::Refill(r) => r.sprite(),
        };
        let (x, bottom) = (s.tx * TILE + 8, (s.ty + 1) * TILE + OY - 1);
        draw_sprite(c, art, name, w.tick, x, bottom, &Blit::default());
        if let StaticKind::Refill(r) = s.kind {
            // Who it charges: one resource icon per hero, floating above it.
            let top = art.sprite(name).map_or(bottom - 16, |sp| bottom - sp.origin.1);
            let heroes = r.heroes();
            let x0 = x - (heroes.len() as i32 * 8 - 1) / 2 + 3;
            for (k, &h) in heroes.iter().enumerate() {
                let bob = if (w.tick / 30 + k as u32).is_multiple_of(2) { 0 } else { -1 };
                draw_sprite_centred(
                    c,
                    art,
                    crate::ui::PIP_ICONS[h],
                    0,
                    x0 + k as i32 * 8,
                    top - 6 + bob,
                    &Blit::default(),
                );
            }
        }
    }
    for s in &w.signs {
        draw_sprite(c, art, "sign", 0, s.tx * TILE + 8, (s.ty + 1) * TILE + OY - 1, &Blit::default());
    }
}

/// Sprite name for a body in its current state.
fn body_sprite(w: &World, i: usize, fx: &Fx) -> (String, u32, i32) {
    let b = &w.bodies[i];
    let moving = b.vx.abs() > 32;
    let air = !b.grounded && b.carried_by.is_none();
    let rising = b.vy < 0;
    let anim = b.anim;
    let s = |n: &str| n.to_string();
    let pick = |base: &str| -> String {
        if air {
            format!("{base}.{}", if rising { "jump" } else { "fall" })
        } else if moving {
            format!("{base}.walk")
        } else {
            format!("{base}.idle")
        }
    };
    match &b.kind {
        Kind::Hero(_) if i < 4 && w.heroes[i].downed => (format!("{}.down", hero_base(i)), anim, 0),
        Kind::Hero(_) => {
            let h = &w.heroes[i];
            let name = match i {
                URUK => {
                    if h.climbing {
                        s("uruk.climb")
                    } else if fx.throw_pose[URUK] > 0 {
                        s("uruk.throw")
                    } else if b.carrying.is_some() {
                        s("uruk.carry")
                    } else if h.cooldown > 20 && !air {
                        s("uruk.cast")
                    } else if h.crashed && !moving && !air {
                        s("uruk.crash")
                    } else {
                        pick("uruk")
                    }
                }
                ANDEAD => {
                    if h.braced {
                        s("andead.brace")
                    } else if h.charge != Charge::Idle {
                        s("andead.charge")
                    } else if h.action > 0 {
                        s("andead.smash")
                    } else if b.stun > 0 {
                        s("andead.stunned")
                    } else if b.carrying.is_some() {
                        s("andead.carry")
                    } else if air {
                        s("andead.jump")
                    } else {
                        pick("andead")
                    }
                }
                FELYNA => match h.form {
                    Form::Panther => {
                        if h.action > 0 {
                            s("panther.pounce")
                        } else if air {
                            s("panther.jump")
                        } else {
                            pick("panther")
                        }
                    }
                    Form::Elf => {
                        if h.familiar || w.bodies[PETE].alive {
                            s("felyna.channel")
                        } else if h.cooldown > 10 {
                            s("felyna.cast")
                        } else {
                            pick("felyna")
                        }
                    }
                },
                _ => {
                    if h.fleeing {
                        s("otto.flee")
                    } else if h.aim.is_some() || h.cooldown > 10 {
                        s("otto.cast")
                    } else {
                        pick("otto")
                    }
                }
            };
            (name, anim, 0)
        }
        Kind::Jimothy => (s(if moving { "jimothy.walk" } else { "jimothy.idle" }), anim, 0),
        Kind::Clippy => (s("clippy.idle"), anim, 0),
        Kind::Pete => (s(if w.pete_dir != (0, 0) { "pete.crawl" } else { "pete.idle" }), anim, pete_turn(w, b)),
        Kind::Crate(look) => (if look.is_empty() { s("crate") } else { format!("crate.{look}") }, 0, 0),
        Kind::Swarm(ai) if ai.dozing => (s("swarm.heap"), 0, 0),
        Kind::Swarm(_) => (s("swarm.walk"), anim, 0),
        // The heavy bag swings lying on its side, so it reads as the step it becomes when frozen.
        Kind::Bag(_) => (s(if b.frozen { "punching_bag.frozen" } else { "punching_bag" }), 0, 90),
        Kind::Brody(_) => (format!("brody.{}", whey_sim::brody::pose(w, i)), anim, 0),
        Kind::Seesaw(ai) => (s(if ai.low_left { "seesaw.left" } else { "seesaw.right" }), 0, 0),
        Kind::Squeak(ai) => (s("squeak.idle"), if ai.out { 0 } else { anim }, if ai.out { 90 } else { 0 }),
        Kind::Boulder(_) => (s("boulder"), 0, 0),
        Kind::Object(o) => (s(crate::challenge::sprite(*o, w)), anim, 0),
        Kind::Fist(f) => {
            use whey_sim::squeak::Punch;
            let punching = matches!(f.punch, Punch::Slam | Punch::Hold(_)) || b.frozen;
            (s(if punching { "fist.punch" } else { "fist.idle" }), anim, 0)
        }
        Kind::Spotter(ai) if ai.bench => (s(if b.asleep { "rat.sleep" } else { "rat.idle" }), anim, 0),
        // Signed up: still upright, nose in the brochure.
        Kind::Spotter(ai) if ai.recruited => (s("spotter"), 0, 0),
        Kind::Spotter(_) => (s("spotter"), if b.asleep { 0 } else { anim }, if b.asleep { 90 } else { 0 }),
        Kind::Minion(m) => (s(if m.marching && moving { "skel.march" } else { "skel.idle" }), anim, 0),
        Kind::Plate => {
            let n = match b.weight {
                450.. => "plate.45",
                250.. => "plate.25",
                50.. => "plate.5",
                _ => "plate.2_5",
            };
            (s(n), 0, 0)
        }
        Kind::Rat(ai) if ai.skeleton => {
            let name = if b.asleep || b.frozen && b.stun > 0 {
                return (s("skel.bones"), 0, 0);
            } else if b.hurt > 0 {
                s("skel.hurt")
            } else if matches!(ai.state, RatState::Windup(_)) || ai.cooldown > 48 {
                s("skel.attack")
            } else if moving {
                s("skel.walk")
            } else {
                s("skel.idle")
            };
            (name, anim, 0)
        }
        Kind::Rat(ai) => {
            let name = if b.asleep || b.frozen && b.stun > 0 {
                s("rat.sleep")
            } else if b.hurt > 0 {
                s("rat.hurt")
            } else if let RatState::Windup(_) = ai.state {
                return (s("rat.attack"), 0, 0);
            } else if ai.cooldown > 48 {
                return (s("rat.attack"), 8, 0);
            } else if moving {
                s("rat.walk")
            } else {
                match hash(ai.name.len() as i32, ai.name.as_bytes()[0] as i32) % 3 {
                    1 => s("rat.gold.idle"),
                    2 => s("rat.ref.idle"),
                    _ => s("rat.idle"),
                }
            };
            (name, anim, 0)
        }
        Kind::Archer(ai) => {
            let base = if ai.armored { "archer.armored" } else { "archer" };
            let st = if ai.draw > 0 { "draw" } else { "idle" };
            (format!("{base}.{st}"), anim, 0)
        }
        Kind::Dummy(d) if d.costume => (s("dummy.rat"), 0, if d.down { 90 } else { 0 }),
        Kind::Dummy(_) => (s("dummy"), 0, 0),
        Kind::Npc(n) => {
            let base = match n {
                Npc::Flo => "flo",
                Npc::Dod => "dod",
                Npc::Trent => "trent",
                Npc::Salmonela => "salmonela",
                Npc::Leena => "leena",
                Npc::Salmonleena => "salmonleena",
            };
            let walk = moving && matches!(n, Npc::Salmonela | Npc::Leena);
            (format!("{base}.{}", if walk { "walk" } else { "idle" }), anim, 0)
        }
        Kind::Logan(ai) => {
            use whey_sim::logan::LoganState;
            let name = if b.asleep {
                "logan.sleep"
            } else if ai.listen > 0 {
                "logan.stunned"
            } else {
                match ai.state {
                    LoganState::Windup(_) => "logan.hurl",
                    LoganState::ChargeWindup(_) | LoganState::Charging(_) => "logan.charge",
                    _ => "logan.idle",
                }
            };
            (s(name), anim, 0)
        }
    }
}

/// Sweet Pete is drawn floor-side down: turn him to whatever surface he's stuck to.
pub(crate) fn pete_turn(w: &World, b: &Body) -> i32 {
    let (x0, y0, x1, y1) = b.rect();
    let p = whey_sim::fixed::px(1);
    let touching = |r| w.rect_blocked(r, false);
    if touching((x0, y1, x1, y1 + p)) {
        0
    } else if touching((x0, y0 - p, x1, y0)) {
        180
    } else if touching((x0 - p, y0, x0, y1)) {
        90
    } else if touching((x1, y0, x1 + p, y1)) {
        -90
    } else {
        0
    }
}

pub fn hero_base(i: usize) -> &'static str {
    ["uruk", "andead", "felyna", "otto"][i.min(3)]
}

fn draw_body(c: &mut Canvas, art: &Art, w: &World, i: usize, fx: &Fx) {
    let b = &w.bodies[i];
    let (name, t, rot) = body_sprite(w, i, fx);
    let (mut cx, mut bottom) = (to_px(b.cx()), to_px(b.bottom()));
    let mut o = Blit { flip_x: b.facing < 0, rot, ..Default::default() };
    match &b.kind {
        // The body is just the up-end pad: draw the whole plank from its pivot base.
        Kind::Seesaw(ai) => {
            cx = to_px(ai.base.0) + (whey_sim::seesaw::SPAN * TILE + whey_sim::seesaw::PAD) / 2;
            bottom = to_px(ai.base.1);
            o.flip_x = false;
        }
        // A fist winding up shakes over its corner.
        Kind::Fist(f) if matches!(f.punch, whey_sim::squeak::Punch::Windup(_)) && !b.frozen => {
            cx += if (w.tick / 2).is_multiple_of(2) { 1 } else { -1 };
        }
        _ => {}
    }
    if matches!(b.kind, Kind::Bag(_)) {
        // Its chain runs up to the ceiling.
        let (tx, mut ty) = (cx.div_euclid(TILE), to_px(b.y).div_euclid(TILE));
        while ty > 0 && !w.grid.get(tx, ty - 1).blocks(false) {
            ty -= 1;
        }
        c.line(cx, ty * TILE + OY, cx, to_px(b.y) + OY, art.color("grey"));
    }
    if b.hurt > 0 && (b.hurt / 3) % 2 == 0 {
        o.tint = Some(([255, 255, 255, 255], 200));
    }
    if i < 4 && w.heroes[i].invuln > 0 && (w.tick / 4).is_multiple_of(2) && !w.heroes[i].downed {
        o.alpha = 120;
    }
    if b.frozen {
        o.tint = Some((art.color("blue"), 110));
    }
    let (cx, y) = match (matches!(b.kind, Kind::Pete), rot) {
        // Sprites turn about their bottom-centre: put Pete's belly on the surface he's stuck to.
        (true, 180) => (cx, to_px(b.y)),
        (true, 90) => (to_px(b.x), to_px(b.cy())),
        (true, -90) => (to_px(b.x) + b.w, to_px(b.cy())),
        (false, 90) if matches!(b.kind, Kind::Bag(_)) => (to_px(b.x), to_px(b.cy())),
        (_, 0) => (cx, bottom),
        _ => (cx, to_px(b.cy())),
    };
    if !draw_sprite(c, art, &name, t, cx, y + OY, &o) {
        let col: Rgba = match b.kind {
            Kind::Hero(_) => {
                [[127, 191, 90, 255], [168, 200, 176, 255], [176, 131, 227, 255], [79, 214, 200, 255]][i.min(3)]
            }
            _ => art.color("pink"),
        };
        c.fill_rect(to_px(b.x), to_px(b.y) + OY, b.w, b.h, col);
    }
    if b.is_plated() && b.alive {
        draw_sprite(c, art, "rat.plate", 0, cx, y + OY, &o);
    }
    if b.frozen {
        draw_sprite(c, art, "fx.ice", 0, cx, bottom + OY, &Blit { alpha: 200, ..Default::default() });
    }
    if b.bubble {
        let r = (b.w.max(b.h) / 2 + 5) + ((w.tick / 8) % 2) as i32;
        c.disc(cx, to_px(b.cy()) + OY, r, art.color("teal"), 50);
        c.ring(cx, to_px(b.cy()) + OY, r, art.color("teal"), 200);
        c.put(cx - r / 2, to_px(b.cy()) + OY - r / 2, art.color("cream"));
    }
    if b.asleep && b.alive && !b.is_skeleton() && (w.tick / 30).is_multiple_of(2) {
        draw_sprite(c, art, "fx.zzz", w.tick, cx + 6, to_px(b.y) + OY - 2, &Blit::default());
    }
    if b.stun > 0 && !b.asleep && !matches!(b.kind, Kind::Rat(_)) {
        draw_sprite(c, art, "fx.stars", w.tick, cx, to_px(b.y) + OY - 2, &Blit::default());
    }
    // Enemy hit points.
    if b.is_enemy() && b.alive && !b.is_armored() && b.hp < b.max_hp {
        for k in 0..b.max_hp {
            let col = if k < b.hp { art.color("red") } else { art.color("ink_soft") };
            c.fill_rect(cx - b.max_hp * 2 + k * 4, to_px(b.y) + OY - 4, 3, 2, col);
        }
    }
}

pub fn bodies(c: &mut Canvas, art: &Art, w: &World, fx: &Fx, hud: &Hud) {
    // Back to front: entities, unclaimed heroes, claimed heroes, familiars, then carried bodies on top.
    let mut order: Vec<usize> = (FIRST_ENTITY..w.bodies.len()).collect();
    order.extend((0..4).rev());
    order.extend([JIMOTHY, CLIPPY, PETE]);
    order.sort_by_key(|&i| {
        let b = &w.bodies[i];
        (b.carried_by.is_some() as u8, (i < 4 && hud.players[i].is_some()) as u8)
    });
    for i in order {
        let b = &w.bodies[i];
        if !b.alive {
            if b.is_enemy() || matches!(b.kind, Kind::Dummy(_) | Kind::Npc(_)) {
                continue;
            }
            if i >= 4 {
                continue;
            }
        }
        if let Kind::Logan(ai) = &b.kind {
            logan_chain(c, art, b, ai);
        }
        draw_body(c, art, w, i, fx);
    }
}

/// Player tags over claimed heroes. Drawn after the darkness, so you can always find yourself.
pub fn tags(c: &mut Canvas, art: &Art, w: &World, hud: &Hud) {
    for (i, b) in w.bodies[..4].iter().enumerate() {
        let Some(p) = hud.players[i] else { continue };
        let col = PLAYER_COLORS[p as usize % 4];
        let tag = format!("P{}", p + 1);
        let tw = whey_art::canvas::text_width(&tag);
        let ty = to_px(b.y) + OY - 11 - if b.carrying.is_some() { 16 } else { 0 };
        c.text_outline(to_px(b.cx()) - tw / 2, ty, &tag, col, art.color("ink"));
    }
}

/// A dark room with the lights off: near pitch black, but for Sweet Pete's glow and a dim halo
/// right around each hero. Things you can use catch a faint glint so you know where to grope.
pub fn darkness(c: &mut Canvas, art: &Art, w: &World) {
    if !w.dark || w.lights_on {
        return;
    }
    let ink = art.color("ink");
    let mut lights: Vec<(i32, i32, i32)> = Vec::new();
    let p = &w.bodies[PETE];
    if p.alive {
        let r = whey_sim::world::PETE_GLOW * 16;
        lights.push((to_px(p.cx()), to_px(p.cy()) + OY, r));
    }
    for b in &w.bodies[..4] {
        lights.push((to_px(b.cx()), to_px(b.cy()) + OY, -HALO));
    }
    let (y0, y1) = (OY, OY + w.grid.h * TILE);
    let width = w.dark_width.unwrap_or(w.grid.w) * TILE;
    for y in y0..y1 {
        for x in 0..width {
            let mut a: i32 = DARK;
            for &(lx, ly, r) in &lights {
                let d2 = (x - lx).pow(2) + (y - ly).pow(2);
                let (r, floor, fall) = if r < 0 { (-r, HALO_FLOOR, 8) } else { (r, 0, 12) };
                if d2 >= r * r {
                    continue;
                }
                let d = (d2 as f32).sqrt() as i32;
                // Full light inside, a dithered falloff over the last few px.
                let edge = (r - d).min(fall);
                let v = DARK - (DARK - floor) * edge / fall;
                let v = if (x + y) % 2 == 0 { v } else { (v + 12).min(DARK) };
                a = a.min(v);
            }
            if a > 0 {
                c.put_a(x, y, ink, a as u8);
            }
        }
    }
    for (k, &(x, y, wd, ht)) in glint_spots(w).iter().enumerate() {
        if x < width {
            glint(c, art, w.tick, k as u32, x, y, wd, ht);
        }
    }
}

/// How dark the dark is (alpha of ink), and each hero's own little halo.
const DARK: i32 = 250;
const HALO: i32 = 12;
const HALO_FLOOR: i32 = 196;

/// The things worth finding in the dark (px rects): levers, buttons and valves, refills, doors
/// that are still shut, and the exit.
fn glint_spots(w: &World) -> Vec<(i32, i32, i32, i32)> {
    let mut v = Vec::new();
    if matches!(w.challenge.as_ref().map(|c| &c.puzzle), Some(whey_sim::challenge::Puzzle::Mil { stage: 5, .. })) {
        v.push((14 * TILE, 18 * TILE + OY, 3 * TILE, 2 * TILE));
    }
    for l in &w.levers {
        v.push((l.tx * TILE, l.ty * TILE + OY, TILE, TILE));
    }
    for b in &w.buttons {
        v.push((b.tx * TILE, b.ty * TILE + OY, TILE, TILE));
    }
    for s in &w.statics {
        if matches!(s.kind, StaticKind::Refill(_)) {
            v.push((s.tx * TILE, s.ty * TILE + OY, TILE, TILE));
        }
    }
    for g in &w.gates {
        if !g.open && matches!(g.mode, GateMode::Door) {
            v.push((g.tx * TILE, g.ty * TILE + OY, g.w * TILE, g.h * TILE));
        }
    }
    let (x0, y0, x1, y1) = w.exit;
    v.push((to_px(x0), to_px(y0) + OY, to_px(x1 - x0), to_px(y1 - y0)));
    v
}

/// A faint corner outline, plus a slow twinkle (staggered per thing) at its top corner.
#[allow(clippy::too_many_arguments)]
fn glint(c: &mut Canvas, art: &Art, tick: u32, k: u32, x: i32, y: i32, wd: i32, ht: i32) {
    let cream = art.color("cream");
    let (x1, y1) = (x + wd - 1, y + ht - 1);
    for (cx, cy, sx, sy) in [(x, y, 1, 1), (x1, y, -1, 1), (x, y1, 1, -1), (x1, y1, -1, -1)] {
        for d in 0..3 {
            c.put_a(cx + sx * d, cy, cream, 70);
            if d > 0 {
                c.put_a(cx, cy + sy * d, cream, 70);
            }
        }
    }
    let phase = (tick + k * 37) % 120;
    if phase < 18 {
        let a = if (6..12).contains(&phase) { 220 } else { 120 };
        let (gx, gy) = (x1 - 1, y + 1);
        c.put_a(gx, gy, cream, a);
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            c.put_a(gx + dx, gy + dy, cream, a / 2);
        }
    }
}

/// Logan's chain: from a stake in the floor behind his post to his ankle, or a broken stub.
fn logan_chain(c: &mut Canvas, art: &Art, b: &whey_sim::body::Body, ai: &whey_sim::logan::LoganAi) {
    let (sx, sy) = (to_px(ai.post.0) + 14, to_px(ai.post.1) + OY);
    c.fill_rect(sx - 1, sy - 5, 3, 5, art.color("grey_dark"));
    if ai.chained {
        let (ex, ey) = (to_px(b.cx()), to_px(b.bottom()) + OY - 3);
        c.line(sx, sy - 4, ex, ey, art.color("grey"));
        c.line(sx, sy - 3, ex, ey + 1, art.color("grey_dark"));
    } else {
        c.line(sx, sy - 4, sx - 7, sy - 1, art.color("grey"));
    }
}

pub fn projectiles(c: &mut Canvas, art: &Art, w: &World) {
    for p in &w.projectiles {
        if !p.alive {
            continue;
        }
        let (x, y) = (to_px(p.x), to_px(p.y) + OY);
        let deg = (p.vy as f32).atan2(p.vx as f32).to_degrees() as i32;
        let name = match p.kind {
            whey_sim::world::ProjKind::Arrow => "arrow",
            whey_sim::world::ProjKind::Dart => "fx.dart",
            whey_sim::world::ProjKind::Chalk => "fx.chalk",
        };
        let mut o =
            Blit { rot: if p.kind == whey_sim::world::ProjKind::Chalk { 0 } else { deg }, ..Default::default() };
        if p.frozen {
            o.tint = Some((art.color("blue"), 120));
        }
        if !draw_sprite_centred(c, art, name, w.tick, x, y, &o) {
            c.fill_rect(x - 2, y - 1, 5, 3, art.color("cream"));
        }
        if p.frozen {
            c.ring(x, y, 6, art.color("blue"), 160);
        }
    }
    for cl in &w.clouds {
        let (x, y) = (to_px(cl.x), to_px(cl.y) + OY);
        let a = (cl.ttl * 4).clamp(40, 170) as u8;
        for k in 0..6 {
            let dx = [-18, -6, 6, 18, -10, 10][k];
            let dy = [2, -6, -4, 2, 8, 8][k];
            let o = Blit { alpha: a, ..Default::default() };
            draw_sprite(c, art, "fx.sleepgas", w.tick + k as u32 * 7, x + dx, y + dy + 6, &o);
        }
    }
}

/// Throw arcs, aim reticles and Show Formulas weights.
pub fn overlays(c: &mut Canvas, art: &Art, w: &World, hud: &Hud, formulas: bool) {
    let ink = art.color("ink");
    let cream = art.color("cream");
    for h in [URUK, ANDEAD] {
        if hud.players[h].is_none() || w.bodies[h].carrying.is_none() {
            continue;
        }
        let pts = preview::throw_arc(w, h, 3);
        for (k, (x, y)) in pts.iter().enumerate() {
            let col = if k % 2 == 0 { cream } else { art.color("gold") };
            c.fill_rect(x - 1, y + OY - 1, 2, 2, col);
        }
        if let Some(&(x, y)) = pts.last() {
            c.ring(x, y + OY, 3, art.color("gold"), 220);
        }
        let b = &w.bodies[h];
        let p = whey_sim::heroes::release_power(w, h);
        let label = if p == 0 { "SET DOWN".to_string() } else { format!("POWER {p}") };
        let tw = whey_art::canvas::text_width(&label);
        c.text_outline(to_px(b.cx()) - tw / 2, to_px(b.bottom()) + OY + 2, &label, cream, ink);
    }
    if let Some(aim) = w.heroes[OTTO].aim {
        let col = match aim.kind {
            AimKind::Bubble => art.color("teal"),
            AimKind::Freeze => art.color("blue"),
        };
        if let Some(t) = aim.target {
            let r = match t {
                Target::Body(j) => {
                    let b = &w.bodies[j as usize];
                    (to_px(b.x), to_px(b.y), to_px(b.right()), to_px(b.bottom()))
                }
                Target::Arrow(id) => match w.projectiles.iter().find(|p| p.id == id) {
                    Some(p) => (to_px(p.x) - 6, to_px(p.y) - 4, to_px(p.x) + 6, to_px(p.y) + 4),
                    None => (0, 0, 0, 0),
                },
            };
            let pulse = ((w.tick / 6) % 2) as i32;
            let (x0, y0, x1, y1) = (r.0 - 3 - pulse, r.1 - 3 - pulse + OY, r.2 + 2 + pulse, r.3 + 2 + pulse + OY);
            for (cx, cy, dx, dy) in [(x0, y0, 1, 1), (x1, y0, -1, 1), (x0, y1, 1, -1), (x1, y1, -1, -1)] {
                c.line(cx, cy, cx + dx * 4, cy, col);
                c.line(cx, cy, cx, cy + dy * 4, col);
            }
            let o = &w.bodies[OTTO];
            let (ox, oy) = (to_px(o.cx()), to_px(o.cy()) + OY);
            let (tx, ty) = ((x0 + x1) / 2, (y0 + y1) / 2);
            let n = ((tx - ox).abs().max((ty - oy).abs()) / 6).max(1);
            for k in 1..n {
                c.put_a(ox + (tx - ox) * k / n, oy + (ty - oy) * k / n, col, 160);
            }
        }
        let hint = match aim.kind {
            AimKind::Bubble => "PROTECT SHEET: <> PICK, RELEASE",
            AimKind::Freeze => "FREEZE PANES: <> PICK, RELEASE",
        };
        let o = &w.bodies[OTTO];
        let tw = whey_art::canvas::text_width(hint);
        c.text_outline((to_px(o.cx()) - tw / 2).clamp(2, 638 - tw), to_px(o.bottom()) + OY + 3, hint, col, ink);
    }
    // Squeak's pocket sand: a drifting cloud of grit.
    if let Some((x0, y0, x1, y1)) = whey_sim::squeak::cloud(w) {
        let (x0, y0, x1, y1) = (to_px(x0), to_px(y0) + OY, to_px(x1), to_px(y1) + OY);
        let (gold, dark) = (art.color("gold"), art.color("gold_dark"));
        c.fill_rect_a(x0, y0, x1 - x0, y1 - y0, art.color("cream_dark"), 70);
        let mut seed = 0x9e37u32 ^ (w.tick / 3);
        for _ in 0..((x1 - x0) * (y1 - y0) / 14).max(1) {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            let (px, py) =
                (x0 + (seed % (x1 - x0).max(1) as u32) as i32, y0 + ((seed >> 12) % (y1 - y0).max(1) as u32) as i32);
            c.put_a(px, py, if seed & 1 == 0 { gold } else { dark }, 200);
        }
    }
    // Spotter beams: a faint dotted line always, a trace-precedent arrow under Show Formulas.
    for (a, t) in whey_sim::spotters::beams(w) {
        let (sa, st) = (&w.bodies[a], &w.bodies[t]);
        let (x0, y0) = (to_px(sa.cx()), to_px(sa.cy()) + OY);
        let (x1, y1) = (to_px(st.cx()), to_px(st.y) + OY + 2);
        let n = ((x1 - x0).abs().max((y1 - y0).abs()) / 3).max(1);
        let col = if formulas { art.color("blue") } else { art.color("red") };
        for k in 0..=n {
            if formulas || (k + (w.tick / 4) as i32) % 3 == 0 {
                c.put_a(x0 + (x1 - x0) * k / n, y0 + (y1 - y0) * k / n, col, if formulas { 230 } else { 120 });
            }
        }
        if formulas {
            c.fill_rect(x1 - 1, y1 - 1, 3, 3, col);
            c.fill_rect(x0 - 1, y0 - 1, 3, 3, col);
        }
    }
    if formulas {
        let teal = art.color("teal");
        for (i, b) in w.bodies.iter().enumerate() {
            if !b.alive || b.carried_by.is_some() || matches!(b.kind, Kind::Clippy) || b.weight <= 0 {
                continue;
            }
            if i < 4 && w.heroes[i].downed {
                continue;
            }
            let s = lb_text(b.weight);
            let tw = whey_art::canvas::tiny_width(&s);
            let y = if i < 4 { to_px(b.bottom()) + OY + 2 } else { to_px(b.y) + OY - 7 };
            c.tiny_outline(to_px(b.cx()) - tw / 2, y, &s, teal, ink);
        }
    }
}

/// A speech bubble, laid out: panel at (x, y, w, h), its tail pointing down at the speaker's `cx`
/// and ending at `tip` (a stem runs down to it when the bubble had to stack above another).
#[derive(Clone, Debug, PartialEq)]
pub struct Bubble {
    pub lines: Vec<String>,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub cx: i32,
    pub tip: i32,
}

impl Bubble {
    /// Overlaps `o`, counting the tail below and a pixel's gap either side.
    fn hits(&self, o: &Bubble) -> bool {
        self.x - 1 < o.x + o.w && o.x - 1 < self.x + self.w && self.y < o.y + o.h + 3 && o.y < self.y + self.h + 3
    }

    /// The tail can still reach the speaker from the panel's bottom edge.
    fn over_speaker(&self) -> bool {
        self.x + 3 <= self.cx && self.cx <= self.x + self.w - 4 && self.x >= 1 && self.x + self.w <= 639
    }
}

/// The top of the play view a bubble may use: below the hero cards.
pub const BUBBLE_TOP: i32 = 26;

/// Lay out speech bubbles: what the sim says, then barks from heroes who aren't already talking.
/// A bubble that would overlap one already placed slides sideways while it still sits over its
/// speaker, or else stacks above, so every line stays readable.
pub fn bubbles(w: &World, barks: &[(usize, String)], hushed: &[usize]) -> Vec<Bubble> {
    let talking = |h: usize| w.speech.iter().any(|s| s.body as usize == h);
    let said = w.speech.iter().map(|s| (s.body as usize, s.text.as_str())).filter(|(b, _)| !hushed.contains(b));
    let barked = barks.iter().filter(|(h, _)| *h < w.bodies.len() && !talking(*h)).map(|(h, t)| (*h, t.as_str()));
    let mut out: Vec<Bubble> = Vec::new();
    for (body, text) in said.chain(barked) {
        let b = &w.bodies[body];
        let lines = whey_art::canvas::wrap(text, 150);
        let tw = lines.iter().map(|l| whey_art::canvas::text_width(l)).max().unwrap_or(0);
        let (bw, h) = (tw + 6, lines.len() as i32 * 9 + 4);
        let cx = to_px(b.cx());
        let lift = if b.carrying.is_some() { 18 } else { 0 };
        let y = (to_px(b.y) + OY - h - 14 - lift).max(BUBBLE_TOP);
        let mut bub = Bubble { lines, x: (cx - tw / 2 - 3).clamp(1, 639 - bw), y, w: bw, h, cx, tip: y + h + 2 };
        let in_the_way: Vec<&Bubble> = out.iter().filter(|o| bub.hits(o)).collect();
        if !in_the_way.is_empty() {
            let slid = in_the_way
                .iter()
                .flat_map(|o| [o.x + o.w + 1, o.x - bw - 1])
                .map(|x| Bubble { x, ..bub.clone() })
                .filter(|c| c.over_speaker() && !out.iter().any(|o| c.hits(o)))
                .min_by_key(|c| (c.x - bub.x).abs());
            match slid {
                Some(c) => bub = c,
                None => {
                    let mut up = bub.clone();
                    while let Some(top) = out.iter().filter(|o| up.hits(o)).map(|o| o.y).min() {
                        up.y = top - h - 4;
                    }
                    // No room above (up by the hero cards): sit beside the others instead.
                    let beside = || {
                        out.iter()
                            .flat_map(|o| [o.x + o.w + 1, o.x - bw - 1])
                            .map(|x| Bubble { x, ..bub.clone() })
                            .filter(|c| c.x >= 1 && c.x + bw <= 639 && !out.iter().any(|o| c.hits(o)))
                            .min_by_key(|c| (c.x - bub.x).abs())
                    };
                    bub = match (up.y >= BUBBLE_TOP, beside()) {
                        (false, Some(c)) => c,
                        _ => Bubble { y: up.y.max(BUBBLE_TOP), ..up },
                    };
                }
            }
        }
        out.push(bub);
    }
    out
}

pub fn speech(c: &mut Canvas, art: &Art, w: &World, barks: &[(usize, String)], hushed: &[usize]) {
    let ink = art.color("ink");
    let cream = art.color("cream");
    let all = bubbles(w, barks, hushed);
    let tail_x = |b: &Bubble| b.cx.clamp(b.x + 3, b.x + b.w - 4);
    // Stems first, so they run behind any bubble they pass.
    for b in all.iter().filter(|b| b.tip > b.y + b.h + 2) {
        let (x, top, len) = (tail_x(b), b.y + b.h + 2, b.tip - b.y - b.h - 1);
        c.fill_rect(x - 1, top, 3, len, ink);
        c.fill_rect(x, top, 1, len - 1, cream);
    }
    for b in &all {
        let (x, y, h) = (b.x, b.y, b.h);
        c.panel(x, y, b.w, h, cream, ink);
        // Tail.
        let tx = tail_x(b);
        c.fill_rect(tx - 1, y + h - 1, 3, 2, cream);
        c.put(tx - 2, y + h, ink);
        c.put(tx + 2, y + h, ink);
        c.put(tx, y + h + 2, ink);
        c.fill_rect(tx - 1, y + h + 1, 2, 1, cream);
        for (k, l) in b.lines.iter().enumerate() {
            c.text(x + 3, y + 2 + k as i32 * 9, l, ink);
        }
    }
}

/// Sign text when a hero stands at a sign.
pub fn signs(c: &mut Canvas, art: &Art, w: &World, hud: &Hud) {
    // One bubble at a time: the sign nearest a claimed hero (any hero if nobody plays).
    let readers: Vec<usize> = if (0..4).any(|h| w.heroes[h].claimed) {
        (0..4).filter(|&h| w.heroes[h].claimed).collect()
    } else {
        (0..4).collect()
    };
    let near = w
        .signs
        .iter()
        .filter_map(|s| {
            let r = (
                s.tx * TILE * 256 - 4 * 256,
                s.ty * TILE * 256 - 16 * 256,
                (s.tx + 1) * TILE * 256 + 4 * 256,
                (s.ty + 1) * TILE * 256,
            );
            let mid = (s.tx * TILE + 8) * 256;
            readers
                .iter()
                .filter(|&&h| w.bodies[h].overlaps_rect(r))
                .map(|&h| ((w.bodies[h].cx() - mid).abs(), h))
                .min()
                .map(|(d, h)| (d, h, s))
        })
        .min_by_key(|(d, _, _)| *d);
    if let Some((_, h, s)) = near {
        // Button tokens use the reading hero's device (or P1's when nobody has that hero).
        let d = hud.devices[h].or(hud.device).unwrap_or(DeviceKind::KeysA);
        let lines = glyph::rich_wrap(&s.text, 230, d);
        let lh = if glyph::has_tokens(&s.text) { 12 } else { 9 };
        let tw = lines.iter().map(|l| glyph::rich_width(l, d)).max().unwrap_or(0);
        let h = lines.len() as i32 * lh + 6 + (lh - 9);
        let x = (s.tx * TILE + 8 - tw / 2 - 4).clamp(2, 636 - tw - 8);
        let y = (s.ty * TILE + OY - h - 20).max(26);
        c.panel(x, y, tw + 8, h, art.color("brown"), art.color("ink"));
        for (k, l) in lines.iter().enumerate() {
            let ly = y + 3 + (lh - 9) + k as i32 * lh;
            glyph::rich_text(c, art, (x + 4, ly), l, d, art.color("cream"), Some(art.color("brown_dark")));
        }
    }
}

/// Arrows at the screen edge for heroes outside the room view.
pub fn offscreen(c: &mut Canvas, art: &Art, w: &World, hud: &Hud) {
    for h in 0..4 {
        let b = &w.bodies[h];
        let (x, y) = (to_px(b.cx()), to_px(b.cy()) + OY);
        if (0..640).contains(&x) && (OY..360).contains(&y) {
            continue;
        }
        let col = hud.players[h].map(|p| PLAYER_COLORS[p as usize % 4]).unwrap_or(art.color("cream"));
        let (ax, ay) = (x.clamp(8, 632), y.clamp(30, 352));
        let deg = ((y - ay) as f32).atan2((x - ax) as f32).to_degrees() as i32;
        let o = Blit { rot: deg, tint: Some((col, 160)), ..Default::default() };
        draw_sprite_centred(c, art, "hud.arrow", 0, ax, ay, &o);
        c.text_outline(ax - 2, ay + 5, &hero_base(h)[..1].to_uppercase(), col, art.color("ink"));
    }
}

/// Draw a sprite centred on (x, y) regardless of its origin.
pub fn draw_sprite_centred(c: &mut Canvas, art: &Art, name: &str, t: u32, x: i32, y: i32, o: &Blit) -> bool {
    let Some(s) = art.sprite(name) else { return false };
    let f = s.frame_at(t);
    c.blit(f, (f.w as i32 / 2, f.h as i32 / 2), x, y, o);
    true
}

pub fn body_screen_rect(b: &Body) -> (i32, i32, i32, i32) {
    (to_px(b.x), to_px(b.y) + OY, b.w, b.h)
}

#[cfg(test)]
mod tests {
    use super::*;
    use whey_sim::room::{assets_dir, load_room};

    fn rest_day() -> World {
        World::new(&load_room(&assets_dir(), "03_rest_day").unwrap())
    }

    fn apart(a: &Bubble, b: &Bubble) -> bool {
        a.x + a.w <= b.x || b.x + b.w <= a.x || a.y + a.h + 3 <= b.y || b.y + b.h + 3 <= a.y
    }

    /// Each tail still points at its speaker, from the panel or down a stem.
    fn points_at(b: &Bubble, w: &World, who: usize) -> bool {
        let head = to_px(w.bodies[who].y) + OY;
        b.cx == to_px(w.bodies[who].cx()) && b.x + 3 <= b.cx && b.cx <= b.x + b.w - 4 && b.tip == head - 12
    }

    #[test]
    fn bubbles_side_by_side_stack_instead_of_overlapping() {
        let mut w = rest_day();
        w.bodies[URUK].place_on_tile(20, 10);
        w.bodies[OTTO].place_on_tile(21, 10);
        w.bodies[FELYNA].place_on_tile(22, 10);
        w.say(OTTO, "I summon CLIPPY!", 60);
        let barks =
            [(URUK, "What is this, a door for cats?".to_string()), (FELYNA, "If I sits, I could fits.".to_string())];
        let b = bubbles(&w, &barks, &[]);
        assert_eq!(b.len(), 3);
        for (i, who) in [OTTO, URUK, FELYNA].into_iter().enumerate() {
            assert!(b[i].y >= 1);
            assert!(points_at(&b[i], &w, who), "{:?}", b[i]);
            for j in 0..i {
                assert!(apart(&b[i], &b[j]), "{:?} overlaps {:?}", b[i], b[j]);
            }
        }
        assert!(b.iter().any(|b| b.tip > b.y + b.h + 2), "three abreast: one has to stack");
    }

    #[test]
    fn a_bubble_slides_aside_when_it_can() {
        let mut w = rest_day();
        w.bodies[URUK].place_on_tile(20, 10);
        w.bodies[OTTO].place_on_tile(25, 10);
        let barks = [(URUK, "What is this, a door for cats?".to_string()), (OTTO, "Bars.".to_string())];
        let alone = bubbles(&w, &barks[1..], &[]);
        let b = bubbles(&w, &barks, &[]);
        assert!(!apart(&b[0], &alone[0]), "centred over Otto, the bubbles would collide");
        assert!(apart(&b[0], &b[1]));
        assert!(b.iter().all(|b| b.tip == b.y + b.h + 2), "side by side, not stacked");
        assert!(points_at(&b[0], &w, URUK) && points_at(&b[1], &w, OTTO));
    }

    /// Up at the ceiling or in a corner, a bubble stays on screen and below the hero cards.
    #[test]
    fn a_bubble_by_the_ceiling_stays_in_view() {
        let mut w = rest_day();
        w.bodies[URUK].place_on_tile(0, 1);
        w.say(URUK, "Have you heard about UPLINK? It's not a pyramid. It's a triangle.", 60);
        let b = bubbles(&w, &[], &[]);
        assert!(b[0].y >= BUBBLE_TOP && b[0].x >= 1 && b[0].x + b[0].w <= 639, "{:?}", b[0]);
    }

    #[test]
    fn what_the_sim_says_wins_over_a_bark() {
        let mut w = rest_day();
        w.say(FELYNA, "Rawr.", 60);
        let b = bubbles(&w, &[(FELYNA, "If I sits, I could fits.".to_string())], &[]);
        assert_eq!(b.len(), 1);
        assert_eq!(b[0].lines, vec!["Rawr.".to_string()]);
    }
}
