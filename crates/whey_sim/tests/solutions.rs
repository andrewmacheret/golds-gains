//! Every room must be solvable, deterministically, and only the intended way.
//!
//! * Each `assets/rooms/<key>.ron` has a walkthrough script `assets/solutions/<key>.script`
//!   that must clear the room.
//! * The inputs the script produces are pinned in a golden `assets/solutions/<key>.replay`
//!   (raw per-tick inputs plus state hashes), which must still verify. After an intended sim
//!   change, regenerate them with `UPDATE_REPLAYS=1 cargo test -p whey_sim --test solutions`.
//! * Anti-solutions: tempting shortcuts that must fail.
//! * Recovery: a hero who wastes their one unit can always walk back to a refill and still
//!   clear the room. Refills are never used up.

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

/// The solution's lines from the first line containing `marker` on.
fn from(src: &str, marker: &str) -> String {
    let n = src.lines().position(|l| l.contains(marker)).unwrap_or_else(|| panic!("no {marker:?}"));
    src.lines().skip(n).collect::<Vec<_>>().join("\n") + "\n"
}

/// `src` with `insert` spliced in right after the first line containing `marker`.
fn after(src: &str, marker: &str, insert: &str) -> String {
    let n = src.lines().position(|l| l.contains(marker)).unwrap_or_else(|| panic!("no {marker:?}"));
    let head = src.lines().take(n + 1).collect::<Vec<_>>().join("\n");
    let tail = src.lines().skip(n + 1).collect::<Vec<_>>().join("\n");
    format!("{head}\n{insert}{tail}\n")
}

/// Every refill is still in the room.
fn refills(w: &World) -> usize {
    w.statics.len()
}

fn assert_clears_and_keeps_refills(key: &str, src: &str) {
    let start = refills(&World::new(&def(key)));
    let w = play(key, src);
    assert!(w.cleared, "{key}: didn't clear after recovering");
    assert_eq!(refills(&w), start, "{key}: a refill was used up");
}

fn hero_y_tile(w: &World, h: usize) -> i32 {
    to_tile(w.bodies[h].bottom() - 1)
}

#[test]
fn every_room_has_a_solution_that_clears_it() {
    for key in keys() {
        let w = play(&key, &solution(&key));
        assert!(w.cleared, "{key}: solution script ran but the room isn't cleared");
    }
}

#[test]
fn every_room_has_exactly_one_sign() {
    for key in keys() {
        assert_eq!(World::new(&def(&key)).signs.len(), 1, "{key}: one flavor sign per room");
    }
}

#[test]
fn every_hero_starts_every_room_empty() {
    for key in keys() {
        let w = World::new(&def(&key));
        assert!(w.heroes.iter().all(|h| h.pips == 0), "{key}: a hero starts with a charge");
    }
}

#[test]
fn solutions_never_use_up_a_refill() {
    for key in keys() {
        assert_clears_and_keeps_refills(&key, &solution(&key));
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

/// The Workshop with the web and the cracked wall already gone and everyone charged.
fn open_workshop() -> World {
    let mut w = World::new(&def("01_workshop"));
    for (x, y) in [(10, 17), (10, 18), (20, 17), (20, 18)] {
        w.grid.set(x, y, Tile::Empty);
    }
    for hero in &mut w.heroes {
        hero.pips = world::PIP_MAX;
    }
    w
}

const WORKSHOP_SHELF_TOP: i32 = 9 * 16;

fn idle(w: &mut World, n: u32) {
    for _ in 0..n {
        w.step(&[Some(Buttons::NONE); 4]);
    }
}

/// Uruk jumps (holding `dir`); returns how high his feet got (px) and the row he settles in.
fn uruk_jump(w: &mut World, dir: Buttons) -> (i32, i32) {
    let mut t = [Some(Buttons::NONE); 4];
    t[heroes::URUK] = Some(Buttons::JUMP | dir);
    w.step(&t);
    t[heroes::URUK] = Some(dir);
    let mut peak = w.bodies[heroes::URUK].bottom();
    for _ in 0..90 {
        w.step(&t);
        peak = peak.min(w.bodies[heroes::URUK].bottom());
    }
    idle(w, 30);
    (to_px(peak), hero_y_tile(w, heroes::URUK))
}

#[test]
fn workshop_only_back_day_gets_uruk_onto_the_shelf() {
    // From the floor, Uruk's best jump.
    let mut w = open_workshop();
    w.bodies[heroes::ANDEAD].x = tiles(3);
    w.bodies[heroes::URUK].x = tiles(27);
    idle(&mut w, 30);
    let (floor_peak, row) = uruk_jump(&mut w, Buttons::NONE);
    assert_eq!(row, 18);
    // The best step anyone else can give him: Felyna frozen (Freeze Panes) right at the top of
    // his jump, under the shelf. He stands on her and jumps again, drifting either way.
    for dir in [Buttons::NONE, Buttons::LEFT, Buttons::RIGHT] {
        for col in 25..30 {
            let mut w = open_workshop();
            w.bodies[heroes::ANDEAD].x = tiles(3);
            let f = heroes::FELYNA;
            w.bodies[f].x = tiles(col) + px(3);
            w.bodies[f].y = px(floor_peak);
            heroes::freeze_body(&mut w, f);
            w.bodies[heroes::URUK].x = tiles(col) + px(2);
            w.bodies[heroes::URUK].y = px(floor_peak - 26 - 1);
            idle(&mut w, 20);
            assert_eq!(w.bodies[heroes::URUK].support, body::Support::Body(f as u16), "uruk on frozen felyna");
            let (peak, row) = uruk_jump(&mut w, dir);
            assert!(peak < floor_peak - 48, "col {col}: the frozen step should help ({peak})");
            assert!(peak > WORKSHOP_SHELF_TOP, "col {col}: uruk's feet reached y={peak}");
            assert!(row > 9, "col {col}: uruk got up to row {row}");
        }
    }
}

#[test]
fn workshop_familiars_cant_pull_the_stiff_shelf_lever() {
    let sol = solution("01_workshop");
    let src = upto(&sol, "as uruk")
        + "as otto\nwalk_to 24\nexpect otto pips 1\nwalk_to 25\ntap 3\npress U\n\
           until clippy above 9 within 120\nrelease\nwait 10\npress R\nuntil clippy past 27.6 within 120\n\
           release\nwait 10\ntap I\nwait 30\n";
    let w = play("01_workshop", &src);
    let shelf = w.levers.iter().position(|l| l.id == "shelf").unwrap();
    assert!(!w.levers[shelf].on, "Clippy pulled the stiff lever");
    assert!(w.speech.iter().any(|s| s.text.contains("stiff")), "Clippy should say it's too stiff");
}

#[test]
fn workshop_wasted_units_come_back_from_the_same_refills() {
    let sol = solution("01_workshop");
    // Felyna belches at nothing and goes back to the burrito.
    let sol = after(
        &sol,
        "expect felyna pips 1",
        "walk_to 5\nface left\ntap X\nwait 20\nexpect felyna pips 0\nwalk_to 8\nexpect felyna pips 1\n",
    );
    // Andead SMASHes thin air, then walks back to the same burrito.
    let sol = after(
        &sol,
        "expect andead pips 1",
        "face left\ntap X\nwait 40\nexpect andead pips 0\nwalk_to 8\nexpect andead pips 1\nwalk_to 18\n",
    );
    // Otto summons Clippy for nothing and walks back past the outlet.
    let sol = after(
        &sol,
        "expect otto pips 1",
        "walk_to 21\ntap 3\nwait 10\ntap 3\nwait 10\nexpect otto pips 0\nwalk_to 24\nexpect otto pips 1\n",
    );
    assert_clears_and_keeps_refills("01_workshop", &sol);
}

// --- Always Rerack Your Weights ---------------------------------------------------------

#[test]
fn rerack_clippy_needs_a_charge() {
    let w = play("02_rerack", "as otto\ntap 3\nwait 10\nexpect otto pips 0\n");
    assert!(!w.bodies[whey_sim::body::CLIPPY].alive, "Clippy summoned on a dead battery");
}

#[test]
fn rerack_otto_cant_reach_the_proffee_on_his_own() {
    for col in [13.5, 14.5, 16.0, 18.0, 19.0, 19.5] {
        let w = play(
            "02_rerack",
            &format!(
                "as otto\nwalk_to {col}\nface right\ntap J\nwait 40\nface left\ntap J\nwait 40\nexpect otto pips 0\n"
            ),
        );
        assert!(hero_y_tile(&w, heroes::OTTO) == 18, "otto climbed somewhere from {col}");
    }
}

#[test]
fn rerack_only_the_armadillo_makes_135() {
    // Every way to load the pan, in tenths of a pound: any set of plates, any of the other three
    // heroes, and Felyna as elf (with or without Jimothy beside her), panther, armadillo, or just
    // Jimothy on his own. Jimothy only exists while she is an elf. The one answer is the intended
    // one: the armadillo and 125 lb of plates.
    use whey_sim::body::Form;
    use whey_sim::room::EntityDef;
    use whey_sim::world::{HERO_WEIGHTS, JIMOTHY_WEIGHT};
    let plates: Vec<i32> = def("02_rerack")
        .entities
        .iter()
        .filter_map(|e| match e {
            EntityDef::Plate { lb, .. } => Some((lb * 10.0).round() as i32),
            _ => None,
        })
        .collect();
    let (elf, jim) = (Form::Elf.weight(), JIMOTHY_WEIGHT);
    let felyna = [
        ("nobody", 0),
        ("elf", elf),
        ("elf + jimothy", elf + jim),
        ("jimothy", jim),
        ("panther", Form::Panther.weight()),
        ("armadillo", Form::Armadillo.weight()),
    ];
    let others = [HERO_WEIGHTS[heroes::URUK], HERO_WEIGHTS[heroes::ANDEAD], HERO_WEIGHTS[heroes::OTTO]];
    let mut hits = Vec::new();
    for pm in 0..1u32 << plates.len() {
        let p: i32 = (0..plates.len()).filter(|k| pm >> k & 1 == 1).map(|k| plates[k]).sum();
        for om in 0..1u32 << others.len() {
            let o: i32 = (0..others.len()).filter(|k| om >> k & 1 == 1).map(|k| others[k]).sum();
            for (name, f) in felyna {
                if p + o + f == 1350 {
                    hits.push((name, p, o));
                }
            }
        }
    }
    assert!(!hits.is_empty() && hits.iter().all(|&h| h == ("armadillo", 1250, 0)), "{hits:?}");
}

#[test]
fn rerack_a_45_is_never_thrown_out_of_reach() {
    // Plates are always set down, never thrown, even at full power with Rage to spare. So a 45
    // can't end up on the ledge or the shed roof, where only Andead could lift it but never reach.
    for face in ["left", "right"] {
        let w = play(
            "02_rerack",
            &format!(
                "as andead\nwalk_to 17\nexpect andead pips 1\nwalk_to 12\nface right\ntap I\nexpect carrying\n\
                 power 3\nwalk_to 13.5\nface {face}\ntap I\nwait 60\nexpect not carrying\nexpect andead pips 1\n"
            ),
        );
        for b in w.bodies.iter().filter(|b| matches!(b.kind, Kind::Plate) && b.weight == 450) {
            assert_eq!(to_px(b.bottom()) / 16, 19, "a 45 is off the floor at x={}", to_px(b.cx()) / 16);
        }
    }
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
    // A panther is lighter than the elf, but 95 lb is still far too much.
    let mut src = upto(&sol, "as felyna");
    src += "as felyna\nwalk_to 22\ntap 3\nexpect panther\nwalk_to 24.5\nwait 120\nexpect not gate door open\n";
    play("02_rerack", &src);
}

#[test]
fn rerack_wasted_units_come_back_from_the_same_refills() {
    let sol = solution("02_rerack");
    // Andead SMASHes thin air and goes back for another turkey leg.
    let sol = after(
        &sol,
        "expect andead pips 1",
        "walk_to 15\nface left\ntap X\nwait 40\nexpect andead pips 0\nwalk_to 17\nexpect andead pips 1\n",
    );
    // Otto hops off the ledge and wastes Clippy. Uruk carries him back up to the Proffee.
    let waste = "walk_to 21\ntap 3\nwait 10\ntap 3\nwait 10\nexpect otto pips 0\n\
                 as uruk\nwalk_to 20\nface right\ntap I\nexpect carrying\nwalk_to 20.5\nface left\ntap J\npress L\n\
                 until before 18.5 within 60\nrelease\nuntil grounded within 60\nwalk_to 16.5\npower 0\nface right\n\
                 tap I\nwait 20\nas otto\nexpect otto pips 1\n";
    let sol = after(&sol, "expect otto pips 1", waste);
    assert_clears_and_keeps_refills("02_rerack", &sol);
}

// --- Fastball Special -------------------------------------------------------------------

/// Fastball up to Uruk's apex throw, with `edit` applied, then watch what happens.
fn fastball_throw(edit: impl Fn(String) -> String) -> World {
    let sol = solution("03_fastball");
    let src = edit(upto(&sol, "expect felyna bubbled")) + "release\nwait 240\n";
    play("03_fastball", &src)
}

const FASTBALL_SHIFT: &str =
    "tap 3                      # panther\nwait 6\ntap 3                      # armadillo\nexpect armadillo\n";
const FASTBALL_SUPER_JUMP: &str = "tap J                      # super-jump\n";

/// The solution's throw, but with Andead braced at `brace`, a different power and drift.
fn fastball_variant(s: String, brace: i32, power: u8, drift: &str, elf: bool) -> String {
    let s = s
        .replace("as andead\nwalk_to 16\n", &format!("as andead\nwalk_to {brace}\n"))
        .replace(
            "walk_to 15\ntap J\nwait 14\npress R\nuntil past 15.9\n",
            &format!("walk_to {}\ntap J\nwait 14\npress R\nuntil past {}.9\n", brace - 1, brace - 1),
        )
        .replace("power 2\n", &format!("power {power}\n"))
        .replace(FASTBALL_SUPER_JUMP, &format!("{drift}{FASTBALL_SUPER_JUMP}"));
    if elf { s.replace(FASTBALL_SHIFT, "") } else { s }
}

fn felyna_spot(w: &World) -> (f32, i32) {
    let f = &w.bodies[heroes::FELYNA];
    (to_px(f.cx()) as f32 / 16.0, to_px(f.bottom()) / 16)
}

/// Standing past the mousehole, where the lever is.
fn on_shelf(w: &World) -> bool {
    let (x, row) = felyna_spot(w);
    row == 6 && x >= 25.0 && w.bodies[heroes::FELYNA].grounded
}

#[test]
fn fastball_solution_lands_on_the_shelf() {
    let w = fastball_throw(|s| s);
    assert!(on_shelf(&w), "felyna at {:?}", felyna_spot(&w));
}

#[test]
fn fastball_without_the_protect_sheet_is_shot_down() {
    let no_sheet = |s: String| without(&s, "cast bubble").replace("expect otto pips 0\n", "");
    for brace in 13..=17 {
        for power in 1..=3 {
            for drift in ["", "press R\n", "press L\n"] {
                let w = fastball_throw(|s| fastball_variant(no_sheet(s), brace, power, drift, false));
                assert!(!on_shelf(&w), "brace {brace} power {power} drift {drift:?} got past the archer");
            }
        }
    }
}

#[test]
fn fastball_elf_cannot_reach_the_lever() {
    // No shape-shifting: Felyna is thrown as an elf and can't fit through the mousehole.
    for brace in 13..=17 {
        for power in 1..=3 {
            for drift in ["", "press R\n"] {
                let w = fastball_throw(|s| fastball_variant(s, brace, power, drift, true));
                let (x, _) = felyna_spot(&w);
                assert!(x < 25.0, "an elf got past the mousehole to x={x} (brace {brace} power {power})");
            }
        }
    }
}

#[test]
fn fastball_a_misaimed_throw_never_strands_felyna() {
    // Wherever a sheeted throw goes, Felyna ends up back on the start floor, on the long ledge
    // left of the mousehole (an armadillo rolls on through), past it at the lever, or downed by
    // the archer (she gets up at the start). There is no far floor to strand her on: the whole
    // right side is chasm until the bridge comes out.
    for elf in [false, true] {
        for brace in 13..=17 {
            for power in 1..=3 {
                for drift in ["", "press R\n", "press L\n"] {
                    let w = fastball_throw(|s| fastball_variant(s, brace, power, drift, elf));
                    let (x, row) = felyna_spot(&w);
                    let home = row == 19 && x < 18.0;
                    let up = row == 6 && (19.0..=31.0).contains(&x);
                    let down = w.heroes[heroes::FELYNA].downed;
                    assert!(
                        down || w.bodies[heroes::FELYNA].grounded && (home || up),
                        "elf {elf} brace {brace} power {power} drift {drift:?}: felyna stuck at {:?}",
                        (x, row)
                    );
                }
            }
        }
    }
}

#[test]
fn fastball_a_short_throw_drops_back_to_the_start() {
    // Regression: a misaimed throw used to land Felyna on a far floor with the bridge still up.
    // Now a throw that falls short either lands back on the start floor or drops into the chasm
    // and returns her there, and the retry clears without a reset.
    let sol = solution("03_fastball");
    for (brace, power, chasm) in [(12, 2, false), (13, 1, true)] {
        let botch = fastball_variant(upto(&sol, "expect felyna bubbled"), brace, power, "", false);
        let (_, mut w) = script::compile(&def("03_fastball"), &botch).map_err(|e| e.0).unwrap();
        let mut fell = false;
        for _ in 0..240 {
            w.step(&[Some(Buttons::NONE); 4]);
            fell |= w.events.iter().any(|e| matches!(e.kind, Ev::Pit(f) if f as usize == heroes::FELYNA));
        }
        assert_eq!(fell, chasm, "brace {brace} power {power}: chasm");
        let (x, row) = felyna_spot(&w);
        assert!(row == 19 && x < 18.0, "felyna should be back on the start floor, not {:?}", (x, row));
        // A throw that never reached the archer keeps its Protect Sheet; otherwise Otto recharges.
        let sheet = if w.bodies[heroes::FELYNA].bubble {
            "expect felyna bubbled\n"
        } else {
            "as otto\nwalk_to 1.5\nexpect otto pips 1\nwalk_to 10\ncast bubble felyna\nexpect otto pips 0\n"
        };
        let retry = format!(
            "release\nwait 240\n\
             as felyna\nwalk_to 13\nexpect armadillo\n\
             as andead\ntap 1\nwait 10\nwalk_to 16\nface right\ntap 1\nwait 10\n{sheet}"
        );
        assert_clears_and_keeps_refills("03_fastball", &(botch + &retry + &from(&sol, "as uruk")));
    }
}

#[test]
fn fastball_a_shelf_stub_landing_still_reaches_the_lever() {
    // A full-power throw lands on the stub left of the mousehole. Felyna rolls on through.
    let w = fastball_throw(|s| fastball_variant(s, 16, 3, "", false));
    let (x, row) = felyna_spot(&w);
    assert!(row == 6 && x < 25.0, "expected the stub, got {:?}", (x, row));
    let sol = solution("03_fastball");
    let src = fastball_variant(upto(&sol, "expect felyna bubbled"), 16, 3, "", false)
        + "release\nuntil felyna still within 240\n"
        + "as felyna\n"
        + &from(&sol, "# roll out of the mousehole");
    assert_clears_and_keeps_refills("03_fastball", &src);
}

#[test]
fn fastball_any_straight_sheeted_throw_reaches_the_lever() {
    // The long ledge is forgiving: braced anywhere from 13 to 17, a medium or full-power throw
    // with no drift lands Felyna on it, and she rolls on through the mousehole to the lever.
    let sol = solution("03_fastball");
    for brace in 13..=17 {
        for power in 2..=3 {
            let src = fastball_variant(upto(&sol, "expect felyna bubbled"), brace, power, "", false)
                + "release\nuntil felyna still within 240\nexpect felyna above 6\nas felyna\n"
                + &from(&sol, "# roll out of the mousehole");
            assert_clears_and_keeps_refills("03_fastball", &src);
        }
    }
}

#[test]
fn fastball_a_botched_throw_can_be_retried() {
    // A weak throw lands on the near end of the ledge with the Protect Sheet already popped. The
    // archer downs her there and she gets up back at the start. Otto recharges and they go again.
    let sol = solution("03_fastball");
    let botch = upto(&sol, "expect felyna bubbled").replace("power 2\n", "power 1\n")
        + "release\nuntil felyna downed within 300\nexpect not felyna bubbled\nexpect otto pips 0\n\
           until felyna up within 400\nwait 30\n";
    let w = play("03_fastball", &botch);
    assert!(!on_shelf(&w) && felyna_spot(&w).1 == 19, "felyna should be back on the floor");
    let retry = format!(
        "as felyna\nwalk_to 13\n{FASTBALL_SHIFT}\
         as otto\nwalk_to 1.5\nexpect otto pips 1\nwalk_to 10\ncast bubble felyna\nexpect otto pips 0\n"
    );
    assert_clears_and_keeps_refills("03_fastball", &(botch + &retry + &from(&sol, "as uruk")));
}

#[test]
fn fastball_a_sheet_on_the_wrong_hero_is_one_walk_away() {
    let sol = solution("03_fastball");
    let sol = sol.replace(
        "cast bubble felyna\n",
        "cast bubble uruk\nexpect otto pips 0\nwalk_to 1.5\nexpect otto pips 1\nwalk_to 10\ncast bubble felyna\n",
    );
    assert_clears_and_keeps_refills("03_fastball", &sol);
}

// --- Mirror, Mirror ---------------------------------------------------------------------

/// Andead's steps from "Kyle is set down under the hook" to "Rage from the turkey leg".
const MIRROR_STOOL: &str = "walk_to 16\npress R\ntap J\nwait 12\nrelease\nuntil grounded\nwait 4\ntap J\nwait 50\n\
                            expect andead pips 1\n";

#[test]
fn mirror_the_turkey_leg_is_out_of_reach_from_the_floor() {
    for x in ["14", "15", "16", "16.5", "17", "17.5", "18", "19"] {
        for run in ["", "press R\n", "press L\n"] {
            let src = format!("as andead\nwalk_to {x}\n{run}tap J\nwait 12\nrelease\nuntil grounded\nwait 4\n");
            assert_eq!(
                play("04_mirror", &src).heroes[heroes::ANDEAD].pips,
                0,
                "floor jump at {x} {run:?} reached the hook"
            );
        }
    }
}

#[test]
fn mirror_heave_needs_rage() {
    // Straight to the heave, skipping the turkey leg: no full-power wind-up, and power 2
    // falls short of the glass.
    let base = "as andead\nwalk_to 11\nface right\ntap I\nexpect carrying\n";
    let (_, _, res) = script::run(&def("04_mirror"), &format!("{base}power 3\n"));
    assert!(res.is_err(), "power 3 without Rage");
    let src = format!("{base}power 2\nwalk_to 21.75\nface right\ntap I\nwait 120\nexpect andead pips 0\n");
    let w = play("04_mirror", &src);
    let kyle = w.bodies.iter().find(|b| b.is_enemy()).unwrap();
    assert!(kyle.cx() < tiles(26), "a power-2 heave cleared the mirror (x={})", to_px(kyle.cx()));
}

#[test]
fn mirror_waking_kyle_on_this_side_only_knocks_him_out() {
    // Andead flattens an awake Kyle on this side: the mirror stays whole, Kyle naps where he
    // fell, and the plan simply starts over with the same rat.
    let wake = "as uruk\nwalk_to 9\nas felyna\nwalk_to 10\ntap 3\nwait 6\ntap D3\n\
                until enemy 0 awake within 5\nuntil enemy 0 asleep within 200\nwait 60\n";
    let w = play("04_mirror", wake);
    assert_eq!(w.grid.get(26, 17), Tile::Mirror, "the mirror broke without a rat behind it");
    let kyle = w.bodies.iter().find(|b| b.is_enemy()).unwrap();
    assert!(kyle.alive && kyle.asleep && kyle.cx() < tiles(26), "Kyle is knocked out on this side");
    let kx = to_px(kyle.cx()) as f32 / 16.0 - 0.5;
    let ax = to_px(w.bodies[heroes::ANDEAD].cx()) as f32 / 16.0 - 0.5;
    let (stand, face) = if ax < kx { (kx - 1.0, "right") } else { (kx + 1.0, "left") };
    let sol = solution("04_mirror");
    let retry = format!(
        "as uruk\nwalk_to 20\nas andead\nwait 60\nwalk_to {stand}\nface {face}\ntap I\nexpect carrying\npower 0\n\
         walk_to 16\nface right\n"
    );
    assert_clears_and_keeps_refills(
        "04_mirror",
        &(wake.to_string() + &retry + &from(&sol, "# set him down under the hook")),
    );
}

#[test]
fn mirror_no_throw_without_rage_gets_kyle_past_the_glass() {
    // Andead can't jump while carrying, there's nothing to stand on but Kyle himself, and a
    // power 1 or 2 heave from anywhere on this side lands Kyle back on the floor this side.
    for power in [1, 2] {
        for x in (30..=50).map(|t| t as f32 / 2.0) {
            for jump in ["", "tap J\n"] {
                let src = format!(
                    "as uruk\nwalk_to 4\nas andead\nwalk_to 11\nface right\ntap I\nexpect carrying\npower {power}\n\
                     walk_to {x}\nface right\n{jump}tap I\nwait 150\n"
                );
                let w = play("04_mirror", &src);
                let kyle = w.bodies.iter().find(|b| b.is_enemy()).unwrap();
                assert!(
                    kyle.cx() < tiles(26) && kyle.bottom() == tiles(19),
                    "power {power} from {x} {jump:?}: Kyle at ({}, {})",
                    to_px(kyle.cx()),
                    to_px(kyle.bottom())
                );
            }
        }
    }
}

/// A room's text with every hero marker moved: `moves` is (marker, new column), all on `row`.
fn moved_heroes(key: &str, row: usize, moves: &[(char, usize)]) -> RoomDef {
    let path = assets_dir().join("rooms").join(format!("{key}.ron"));
    let text = std::fs::read_to_string(path).unwrap();
    let start = text.find("tiles: r#\"\n").unwrap() + "tiles: r#\"\n".len();
    let mut lines: Vec<String> = text[start..].lines().map(String::from).collect();
    for (m, _) in moves {
        for l in lines.iter_mut().take(30) {
            *l = l.replace(*m, ".");
        }
    }
    let mut chars: Vec<char> = lines[row].chars().collect();
    for &(m, col) in moves {
        assert_eq!(chars[col], '.', "column {col} on row {row} isn't free");
        chars[col] = m;
    }
    lines[row] = chars.into_iter().collect();
    RoomDef::parse(&(text[..start].to_string() + &lines.join("\n")), key).unwrap()
}

#[test]
fn mirror_anyone_over_the_glass_can_climb_back() {
    // However they got over (a hop off Kyle, a super-jump, a throw), the locker-room ladder
    // takes them up onto the mirror's top edge and they drop home again.
    let def = moved_heroes("04_mirror", 18, &[('U', 29), ('A', 30), ('F', 31), ('O', 32)]);
    for hero in ["uruk", "andead", "felyna", "otto"] {
        let src = format!(
            "as {hero}\nwalk_to 27\nhold U 150\npress L\nhold U 40\nrelease\nuntil grounded\nwalk_to 20\nexpect before 21\n"
        );
        if let Err(e) = script::compile(&def, &src) {
            panic!("{hero}: {}", e.0);
        }
    }
}

#[test]
fn mirror_needs_an_awake_rat_behind_the_glass() {
    // Kyle thrown into the locker room but left asleep: Andead just stands there.
    let sol = solution("04_mirror");
    let src = upto(&sol, "as felyna") + "wait 300\nexpect enemy 0 asleep\n";
    let w = play("04_mirror", &src);
    assert_eq!(w.grid.get(26, 17), Tile::Mirror);
}

#[test]
fn mirror_kyle_landing_on_top_of_the_mirror_still_works() {
    // A heave from a little short of the mark drops Kyle on the mirror's top edge. Once
    // awake he hops down into the locker room instead of pacing up there forever.
    let sol = solution("04_mirror");
    for x in ["19", "20", "21"] {
        let src = sol
            .replacen("walk_to 21.75", &format!("walk_to {x}"), 1)
            .replace("until enemy 0 past 27 within 90\n", "wait 90\n")
            .replace("asleep within 150", "asleep within 400");
        assert_clears_and_keeps_refills("04_mirror", &src);
    }
}

#[test]
fn mirror_a_botched_heave_can_be_retried() {
    // A full-power heave from too far back spends the Rage and lands Kyle short of the glass,
    // still asleep. Andead carries him back under the hook and goes again.
    let sol = solution("04_mirror");
    let botch = upto(&sol, "walk_to 21.75") + "walk_to 17\nface right\ntap I\nwait 120\nexpect andead pips 0\n";
    let w = play("04_mirror", &botch);
    let kyle = w.bodies.iter().find(|b| b.is_enemy()).unwrap();
    assert!(kyle.alive && kyle.asleep && kyle.cx() < tiles(26), "Kyle should be napping on this side");
    let retry = format!(
        "walk_to 24\nface right\ntap I\nexpect carrying\npower 0\nwalk_to 16.5\nface right\ntap I\nwait 10\n\
         {MIRROR_STOOL}walk_to 15\nuntil grounded\nwalk_to 16\nface right\ntap I\nexpect carrying\n"
    );
    assert_clears_and_keeps_refills("04_mirror", &(botch + &retry + &from(&sol, "power 3")));
}
