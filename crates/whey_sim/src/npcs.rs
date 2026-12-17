//! Friendly NPCs. Flo, DOD and Trent just watch. Salmonela and Leena follow simple rules
//! (`docs/PUZZLES.md` §5, 1-5): Salmonela follows Jimothy, Leena backs away from Andead, and the
//! two fuse into Salmonleena on the Hug Pad.

use crate::body::*;
use crate::fixed::*;
use crate::heroes::ANDEAD;
use crate::world::*;

/// Salmonela follows Jimothy while he's this close.
pub const FOLLOW_RANGE: i32 = tiles(4);
/// Leena keeps at least this far from Andead.
pub const FEAR_RANGE: i32 = tiles(4);
pub const NPC_SPEED: i32 = 900;

pub fn update(w: &mut World) {
    for i in FIRST_ENTITY..w.bodies.len() {
        let b = &w.bodies[i];
        let Some(n) = b.npc() else { continue };
        if !b.alive || b.carried_by.is_some() || b.flight.is_some() {
            continue;
        }
        let dir = match n {
            Npc::Salmonela => {
                let j = &w.bodies[JIMOTHY];
                let (dx, dy) = ((j.cx() - b.cx()) as i64, (j.cy() - b.cy()) as i64);
                let near = j.alive && dx * dx + dy * dy <= (FOLLOW_RANGE as i64).pow(2);
                if near && dx.abs() > px(6) as i64 { dx.signum() as i32 } else { 0 }
            }
            Npc::Leena => {
                let a = &w.bodies[ANDEAD];
                let dx = b.cx() - a.cx();
                let near = a.alive && dx.abs() < FEAR_RANGE && (a.bottom() - b.bottom()).abs() <= tiles(4);
                if near { if dx == 0 { -a.facing } else { dx.signum() } } else { 0 }
            }
            _ => 0,
        };
        let b = &mut w.bodies[i];
        b.vx = dir * NPC_SPEED;
        if dir != 0 {
            b.facing = dir;
        } else if matches!(n, Npc::Flo | Npc::Dod | Npc::Trent) {
            // Scenery keeps an eye on the heroes.
            let cx = b.cx();
            let near = (0..4).min_by_key(|&h| (w.bodies[h].cx() - cx).abs()).unwrap_or(0);
            let d = (w.bodies[near].cx() - cx).signum();
            if d != 0 {
                w.bodies[i].facing = d;
            }
        }
    }
    hug(w);
}

/// Salmonela and Leena both on a Hug Pad: *fusion*.
fn hug(w: &mut World) {
    if w.fused {
        return;
    }
    let find = |w: &World, who: Npc| {
        (FIRST_ENTITY..w.bodies.len()).find(|&i| w.bodies[i].alive && w.bodies[i].npc() == Some(who))
    };
    let (Some(s), Some(l)) = (find(w, Npc::Salmonela), find(w, Npc::Leena)) else { return };
    let on_pad = |b: &Body| {
        b.grounded
            && w.hug_pads.iter().any(|&(tx, ty)| {
                rects_overlap(b.rect(), (tiles(tx) - px(8), tiles(ty), tiles(tx + 1) + px(8), tiles(ty + 1)))
            })
    };
    if !on_pad(&w.bodies[s]) || !on_pad(&w.bodies[l]) {
        return;
    }
    w.fused = true;
    w.bodies[l].alive = false;
    w.bodies[s].kind = Kind::Npc(Npc::Salmonleena);
    let (nw, nh) = Npc::Salmonleena.size();
    let b = &w.bodies[s];
    let r = (b.cx() - nw * SUB / 2, b.bottom() - nh * SUB, b.cx() + nw * SUB / 2, b.bottom());
    if !w.rect_blocked(r, false) {
        w.bodies[s].resize_feet(nw, nh);
    }
    w.emit_at(Ev::Fuse, s);
    w.say(s, "SALMONLEENA! I LOVE a frozen header row!", 120);
}
