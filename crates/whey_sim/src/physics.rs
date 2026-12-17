//! Tile-based kinematic movement: gravity, axis-separated sweeps, corner correction,
//! one-way platforms, standing on platform bodies, carried-body stacking.

use crate::body::*;
use crate::fixed::*;
use crate::tiles::Pass;
use crate::world::{Ev, World};

pub const GRAVITY: i32 = 64;
pub const MAX_FALL: i32 = px(6);
const STEP: i32 = px(4);

#[derive(Clone, Copy)]
pub enum PlatRef {
    Body(u16),
    Arrow(u32),
}

pub struct Plat {
    pub r: (i32, i32, i32, i32),
    pub who: PlatRef,
}

pub fn platforms(w: &World) -> Vec<Plat> {
    let mut v = Vec::new();
    for i in 0..w.bodies.len() {
        if w.is_platform_body(i) || stackable(w, i) {
            v.push(Plat { r: w.bodies[i].rect(), who: PlatRef::Body(i as u16) });
        }
    }
    for p in &w.projectiles {
        if p.alive && p.frozen {
            v.push(Plat { r: p.rect(), who: PlatRef::Arrow(p.id) });
        }
    }
    v
}

/// Plates and items rest on each other (and only on each other).
pub fn stackable(w: &World, i: usize) -> bool {
    let b = &w.bodies[i];
    b.alive && b.carried_by.is_none() && b.grounded && b.flight.is_none() && is_stack_kind(b)
}

fn is_stack_kind(b: &Body) -> bool {
    matches!(b.kind, Kind::Plate)
}

/// The gaps body `i` fits through: Clippy slips through bars, the panther through cat flaps.
pub fn pass_of(w: &World, i: usize) -> Pass {
    Pass {
        grate: matches!(w.bodies[i].kind, Kind::Clippy),
        flap: i == crate::heroes::FELYNA && w.heroes[i].form == Form::Panther,
    }
}

pub fn update(w: &mut World) {
    let plats = platforms(w);
    for i in 0..w.bodies.len() {
        let b = &w.bodies[i];
        if !b.alive || b.carried_by.is_some() || b.frozen {
            continue;
        }
        move_body(w, i, &plats);
    }
    position_carried(w);
}

/// Is `j` somewhere in `i`'s carry chain (either direction)?
fn related(w: &World, i: usize, j: usize) -> bool {
    if i == j {
        return true;
    }
    let mut c = w.bodies[i].carrying;
    while let Some(k) = c {
        if k as usize == j {
            return true;
        }
        c = w.bodies[k as usize].carrying;
    }
    let mut c = w.bodies[i].carried_by;
    while let Some(k) = c {
        if k as usize == j {
            return true;
        }
        c = w.bodies[k as usize].carried_by;
    }
    false
}

pub fn move_body(w: &mut World, i: usize, plats: &[Plat]) {
    let pg = pass_of(w, i);
    {
        let b = &mut w.bodies[i];
        if !b.fly {
            b.vy = (b.vy + GRAVITY).min(MAX_FALL);
        }
        b.wall = 0;
    }
    let was_grounded = w.bodies[i].grounded;
    let fall_speed = w.bodies[i].vy;

    // Horizontal.
    let mut remaining = w.bodies[i].vx;
    while remaining != 0 {
        let step = remaining.clamp(-STEP, STEP);
        remaining -= step;
        let b = &w.bodies[i];
        let (bw, bh) = (b.w * SUB, b.h * SUB);
        let nx = b.x + step;
        if !w.rect_blocked((nx, b.y, nx + bw, b.y + bh), pg) {
            w.bodies[i].x = nx;
            continue;
        }
        let mut fixed = None;
        'search: for off in 1..=6 {
            for sgn in [-1, 1] {
                let oy = b.y + sgn * px(off);
                if !w.rect_blocked((nx, oy, nx + bw, oy + bh), pg) && !w.rect_blocked((b.x, oy, b.x + bw, oy + bh), pg)
                {
                    fixed = Some(oy);
                    break 'search;
                }
            }
        }
        if let Some(oy) = fixed {
            w.bodies[i].x = nx;
            w.bodies[i].y = oy;
            continue;
        }
        let old = b.x;
        let snapped = if step > 0 { to_tile(nx + bw - 1) * TILE_SUB - bw } else { (to_tile(nx) + 1) * TILE_SUB };
        let b = &mut w.bodies[i];
        b.x = if step > 0 { snapped.clamp(old, nx) } else { snapped.clamp(nx, old) };
        b.wall = step.signum();
        b.vx = 0;
        break;
    }

    // Vertical.
    w.bodies[i].grounded = false;
    let mut remaining = w.bodies[i].vy;
    let drop = w.bodies[i].drop_through > 0;
    while remaining != 0 {
        let step = remaining.clamp(-STEP, STEP);
        remaining -= step;
        let b = &w.bodies[i];
        let (bw, bh) = (b.w * SUB, b.h * SUB);
        let ny = b.y + step;
        if step > 0 {
            let old_bottom = b.y + bh;
            let new_bottom = ny + bh;
            let mut best: Option<(i32, Support, bool)> = None;
            let tx0 = to_tile(b.x);
            let tx1 = to_tile(b.x + bw - 1);
            let ty0 = to_tile(old_bottom - 1).max(to_tile(b.y));
            let ty1 = to_tile(new_bottom - 1);
            let cxt = to_tile(b.cx());
            for ty in ty0..=ty1 {
                let top = ty * TILE_SUB;
                for tx in tx0..=tx1 {
                    let t = w.grid.get(tx, ty);
                    let hit = if t.blocks_for(pg) {
                        top >= old_bottom && top < new_bottom
                    } else {
                        t.is_platform_top() && !drop && old_bottom <= top && top < new_bottom
                    };
                    if hit {
                        let centre = tx == cxt;
                        let better = match best {
                            None => true,
                            Some((bt, _, bc)) => top < bt || (top == bt && centre && !bc),
                        };
                        if better {
                            best = Some((top, Support::Tile(tx, ty), centre));
                        }
                    }
                }
            }
            for p in plats {
                let j_ok = match p.who {
                    PlatRef::Body(j) => {
                        let j = j as usize;
                        !related(w, i, j) && (w.is_platform_body(j) || is_stack_kind(&w.bodies[i]))
                    }
                    PlatRef::Arrow(_) => true,
                };
                if !j_ok {
                    continue;
                }
                let top = p.r.1;
                if p.r.0 < b.x + bw && b.x < p.r.2 && old_bottom <= top && top < new_bottom {
                    let better = match best {
                        None => true,
                        Some((bt, _, _)) => top < bt,
                    };
                    if better {
                        let s = match p.who {
                            PlatRef::Body(j) => Support::Body(j),
                            PlatRef::Arrow(id) => Support::Arrow(id),
                        };
                        best = Some((top, s, false));
                    }
                }
            }
            if let Some((top, s, _)) = best {
                let b = &mut w.bodies[i];
                b.y = top - bh;
                b.vy = 0;
                b.grounded = true;
                b.support = s;
                break;
            }
            w.bodies[i].y = ny;
        } else {
            if !w.rect_blocked((b.x, ny, b.x + bw, ny + bh), pg) {
                w.bodies[i].y = ny;
                continue;
            }
            let mut fixed = None;
            'search: for off in 1..=4 {
                for sgn in [-1, 1] {
                    let ox = b.x + sgn * px(off);
                    if !w.rect_blocked((ox, ny, ox + bw, ny + bh), pg)
                        && !w.rect_blocked((ox, b.y, ox + bw, b.y + bh), pg)
                    {
                        fixed = Some(ox);
                        break 'search;
                    }
                }
            }
            if let Some(ox) = fixed {
                w.bodies[i].x = ox;
                w.bodies[i].y = ny;
                continue;
            }
            let old = b.y;
            let b = &mut w.bodies[i];
            b.y = ((to_tile(ny) + 1) * TILE_SUB).clamp(ny, old);
            b.vy = 0;
            break;
        }
    }
    if !w.bodies[i].grounded {
        w.bodies[i].support = Support::None;
    }
    if w.bodies[i].grounded && !was_grounded && fall_speed > px(2) {
        let heavy = w.bodies[i].weight >= 2000;
        w.emit_at(Ev::Land(if heavy { 1 } else { 0 }), i);
    }
}

/// Stack carried bodies on their carriers.
pub fn position_carried(w: &mut World) {
    for i in 0..w.bodies.len() {
        if w.bodies[i].carried_by.is_some() || w.bodies[i].carrying.is_none() {
            continue;
        }
        let mut c = i;
        let mut guard = 0;
        while let Some(n) = w.bodies[c].carrying {
            guard += 1;
            if guard > 8 {
                break;
            }
            let n = n as usize;
            let (cx, top, bottom, vx, vy, fam, facing) = {
                let cb = &w.bodies[c];
                (cb.cx(), cb.y, cb.bottom(), cb.vx, cb.vy, cb.is_familiar(), cb.facing)
            };
            let nb = &mut w.bodies[n];
            nb.x = cx - nb.w * SUB / 2;
            nb.y = if fam { bottom - nb.h * SUB } else { top - nb.h * SUB };
            nb.vx = vx;
            nb.vy = vy;
            nb.grounded = false;
            nb.support = Support::None;
            if !nb.is_enemy() {
                nb.facing = facing;
            }
            c = n;
        }
    }
}

/// Drop a freshly placed body onto whatever is below it.
pub fn settle(w: &mut World, i: usize) {
    let plats = platforms(w);
    for _ in 0..8 {
        w.bodies[i].vy = MAX_FALL;
        w.bodies[i].vx = 0;
        move_body(w, i, &plats);
        if w.bodies[i].grounded {
            break;
        }
    }
    let b = &mut w.bodies[i];
    b.vy = 0;
    b.spawn = (b.x, b.y);
}

/// Is there floor under the leading edge (for AI ledge checks)? Looks 1 px ahead.
pub fn ground_ahead(w: &World, i: usize, dir: i32) -> bool {
    let b = &w.bodies[i];
    let x = if dir > 0 { b.right() + px(1) } else { b.x - px(1) };
    let ty = to_tile(b.bottom() + px(2));
    let t = w.grid.get(to_tile(x), ty);
    if t.blocks(false) || t.is_platform_top() {
        return true;
    }
    for j in 0..w.bodies.len() {
        if j != i && w.is_platform_body(j) {
            let o = &w.bodies[j];
            if x >= o.x && x < o.right() && (o.y - b.bottom()).abs() <= px(2) {
                return true;
            }
        }
    }
    false
}

/// Wall directly ahead at body height?
pub fn wall_ahead(w: &World, i: usize, dir: i32) -> bool {
    let b = &w.bodies[i];
    let x = if dir > 0 { b.right() } else { b.x - px(1) };
    w.rect_blocked((x, b.y, x + px(1), b.bottom() - px(1)), pass_of(w, i))
}
