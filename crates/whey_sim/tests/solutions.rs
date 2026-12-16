//! Every room must be solvable, deterministically, and only the intended way.
//!
//! * Each `assets/rooms/<key>.ron` has a walkthrough script `assets/solutions/<key>.script`
//!   that must clear the room.
//! * The inputs the script produces are pinned in a golden `assets/solutions/<key>.replay`
//!   (raw per-tick inputs plus state hashes), which must still verify. After an intended sim
//!   change, regenerate them with `UPDATE_REPLAYS=1 cargo test -p whey_sim --test solutions`.
//! * Anti-solutions: tempting shortcuts that must fail.

use std::path::PathBuf;

use whey_sim::fixed::*;
use whey_sim::replay::{self, Replay};
use whey_sim::room::{assets_dir, load_room, room_files};
use whey_sim::script;
use whey_sim::tiles::Tile;
use whey_sim::*;

fn keys() -> Vec<String> {
    let keys: Vec<String> =
        room_files(&assets_dir()).iter().map(|p| p.file_stem().unwrap().to_string_lossy().into_owned()).collect();
    assert!(keys.len() >= 4, "expected the prototype's rooms, found {keys:?}");
    keys
}

fn solution_path(key: &str, ext: &str) -> PathBuf {
    assets_dir().join("solutions").join(format!("{key}.{ext}"))
}

fn solution(key: &str) -> String {
    let p = solution_path(key, "script");
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

fn def(key: &str) -> RoomDef {
    load_room(&assets_dir(), key).unwrap()
}

/// Run a script that must execute without errors; returns the final world.
fn play(key: &str, src: &str) -> World {
    match script::compile(&def(key), src) {
        Ok((_, w)) => w,
        Err(e) => panic!("{}", e.0),
    }
}

/// The solution's lines before the first line containing `marker`.
fn upto(src: &str, marker: &str) -> String {
    let n = src.lines().position(|l| l.contains(marker)).unwrap_or_else(|| panic!("no {marker:?}"));
    src.lines().take(n).collect::<Vec<_>>().join("\n") + "\n"
}

fn without(src: &str, line: &str) -> String {
    assert!(src.lines().any(|l| l.trim_start().starts_with(line)), "no line {line:?}");
    src.lines().filter(|l| !l.trim_start().starts_with(line)).collect::<Vec<_>>().join("\n") + "\n"
}

fn hero_y_tile(w: &World, h: usize) -> i32 {
    to_tile(w.bodies[h].bottom() - 1)
}

#[test]
fn every_room_has_a_solution_that_clears_it() {
    for key in keys() {
        let w = play(&key, &solution(&key));
        assert!(w.cleared, "{key}: solution script ran but the room isn't cleared");
        assert!(!w.failed, "{key}: room failed");
    }
}

#[test]
fn golden_replays_verify() {
    let update = std::env::var_os("UPDATE_REPLAYS").is_some();
    for key in keys() {
        let d = def(&key);
        let (inputs, _) = script::compile(&d, &solution(&key)).map_err(|e| e.0).unwrap();
        let (fresh, w) = Replay::record(&d, &inputs);
        assert!(w.cleared, "{key}: recording doesn't clear");
        let path = solution_path(&key, "replay");
        if update {
            std::fs::write(&path, fresh.to_text()).unwrap();
            continue;
        }
        let text = std::fs::read_to_string(&path)
            .unwrap_or_else(|_| panic!("{}: missing; run with UPDATE_REPLAYS=1 to create it", path.display()));
        let golden = Replay::parse(&text).unwrap();
        let (v, _) = replay::verify(&d, &golden);
        assert!(
            v.cleared && v.hash_ok && v.diverged_at.is_none(),
            "{key}: golden replay no longer verifies ({v:?}). If the sim change was intended, \
             re-run with UPDATE_REPLAYS=1."
        );
        assert_eq!(golden, fresh, "{key}: the solution script now produces different inputs");
    }
}

#[test]
fn replays_are_deterministic() {
    for key in keys() {
        let d = def(&key);
        let (inputs, _) = script::compile(&d, &solution(&key)).map_err(|e| e.0).unwrap();
        let (a, wa) = Replay::record(&d, &inputs);
        let (b, wb) = Replay::record(&d, &inputs);
        assert_eq!(a, b, "{key}");
        assert_eq!(wa.hash(), wb.hash(), "{key}");
        // Text round trip and verification of a fresh recording.
        let (v, _) = replay::verify(&d, &Replay::parse(&a.to_text()).unwrap());
        assert!(v.cleared && v.hash_ok, "{key}: {v:?}");
    }
}

// --- DOD's Workshop ---------------------------------------------------------------------

#[test]
fn workshop_smash_needs_rage_from_the_drumstick() {
    let src = upto(&solution("01_workshop"), "walk_to 16.5")
        + "walk_to 18\nface right\ntap X\nwait 40\nexpect andead pips 0\n";
    let w = play("01_workshop", &src);
    assert_eq!(w.grid.get(20, 17), Tile::Cracked, "Andead smashed with no Rage");
}

// --- Always Rerack Your Weights ---------------------------------------------------------

#[test]
fn rerack_clippy_needs_the_coffee() {
    let w = play("02_rerack", "as otto\ntap 3\nwait 10\nexpect otto pips 0\n");
    assert!(!w.bodies[whey_sim::body::CLIPPY].alive, "Clippy summoned on a dead battery");
}

#[test]
fn rerack_wrong_weight_keeps_the_door_shut() {
    let sol = solution("02_rerack");
    // Everything but the armadillo: 125 lb on the pan.
    let mut src = upto(&sol, "as felyna");
    src += "wait 120\nexpect not gate door open\n";
    play("02_rerack", &src);
    // An elf (140 lb) instead of the armadillo (10 lb).
    let mut src = upto(&sol, "as felyna");
    src += "as felyna\nwalk_to 24.5\nwait 120\nexpect elf\nexpect not gate door open\n";
    play("02_rerack", &src);
}

// --- Fastball Special -------------------------------------------------------------------

/// Fastball up to Uruk's apex throw, with `edit` applied, then watch what happens.
fn fastball_throw(edit: impl Fn(String) -> String) -> World {
    let sol = solution("03_fastball");
    let src = edit(upto(&sol, "expect felyna bubbled")) + "wait 150\n";
    play("03_fastball", &src)
}

fn on_shelf(w: &World) -> bool {
    hero_y_tile(w, heroes::FELYNA) <= 5 && w.bodies[heroes::FELYNA].grounded
}

#[test]
fn fastball_solution_lands_on_the_shelf() {
    let w = fastball_throw(|s| s);
    assert!(on_shelf(&w), "felyna at {:?}", (to_px(w.bodies[2].x), to_px(w.bodies[2].y)));
}

#[test]
fn fastball_without_the_protect_sheet_is_shot_down() {
    let w = fastball_throw(|s| without(&s, "cast bubble").replace("expect otto pips 0\n", ""));
    assert!(!on_shelf(&w));
    // Even drifting the super-jump for extra distance.
    let w = fastball_throw(|s| {
        without(&s, "cast bubble")
            .replace("expect otto pips 0\n", "")
            .replace("tap J                      # super-jump", "press R\ntap J")
    });
    assert!(!on_shelf(&w));
}

#[test]
fn fastball_elf_cannot_reach_the_lever() {
    // No shape-shifting: Felyna is thrown as an elf, with or without the bubble and drift.
    for bubble in [false, true] {
        let w = fastball_throw(|s| {
            let s = s
                .replace("tap 3                      # panther\nwait 6\ntap 3                      # armadillo\nexpect armadillo\n", "")
                .replace("tap J                      # super-jump", "press R\ntap J");
            if bubble { s } else { without(&s, "cast bubble").replace("expect otto pips 0\n", "") }
        });
        let f = &w.bodies[heroes::FELYNA];
        assert!(f.cx() < tiles(27), "an elf got past the mousehole to x={}", to_px(f.cx()));
    }
}

#[test]
fn fastball_otto_has_one_battery_for_the_protect_sheet() {
    // Spend the only Battery cell on Uruk and Felyna can't be protected.
    let sol = solution("03_fastball");
    let src = upto(&sol, "cast bubble felyna") + "cast bubble uruk\nexpect otto pips 0\ncast bubble felyna\n";
    let (_, w, res) = script::run(&def("03_fastball"), &src);
    assert!(res.is_err(), "Otto cast a second Protect Sheet");
    assert!(!w.bodies[whey_sim::heroes::FELYNA].bubble);
}

// --- Mirror, Mirror ---------------------------------------------------------------------

#[test]
fn mirror_heave_needs_rage() {
    // No Devour: Andead can't wind up a full-power heave, and power 2 falls short of the gap.
    let base = "as andead\nwalk_to 11\nface right\ntap I\nexpect carrying\n";
    let (_, _, res) = script::run(&def("04_mirror"), &format!("{base}power 3\n"));
    assert!(res.is_err(), "power 3 without Rage");
    let src = format!("{base}power 2\nwalk_to 21.75\nface right\ntap I\nwait 120\nexpect andead pips 0\n");
    let w = play("04_mirror", &src);
    let kyle = w.bodies.iter().find(|b| b.is_enemy()).unwrap();
    assert!(kyle.cx() < tiles(26), "a power-2 heave cleared the mirror (x={})", to_px(kyle.cx()));
}

#[test]
fn mirror_waking_kyle_on_this_side_wastes_him() {
    let src = "as uruk\nwalk_to 9\nas felyna\nwalk_to 10\ntap 3\nwait 6\ntap D3\n\
               until enemy 0 awake within 5\nuntil enemy 0 dead within 200\nwait 60\n";
    let w = play("04_mirror", src);
    assert_eq!(w.grid.get(26, 17), Tile::Mirror, "the mirror broke without a rat behind it");
}

#[test]
fn mirror_needs_an_awake_rat_behind_the_glass() {
    // Kyle thrown into the locker room but left asleep: Andead just stands there.
    let sol = solution("04_mirror");
    let src = upto(&sol, "as felyna") + "wait 300\nexpect enemy 0 asleep\n";
    let w = play("04_mirror", &src);
    assert_eq!(w.grid.get(26, 17), Tile::Mirror);
}
