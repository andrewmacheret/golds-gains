//! Every room must be solvable, deterministically, and only the intended way.
//!
//! * Each `assets/rooms/<key>.ron` has a walkthrough script `assets/solutions/<key>.script`
//!   that must clear the room.
//! * `GG_ROOMS=07_nap_time,08_fastball` limits the all-rooms tests to those keys (handy while
//!   building one room; CI runs them all).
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
    match std::env::var("GG_ROOMS") {
        Ok(only) => keys.into_iter().filter(|k| only.split(',').any(|o| o.trim() == k)).collect(),
        Err(_) => keys,
    }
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

/// The solution's lines up to and including the first line containing `marker`.
fn through(src: &str, marker: &str) -> String {
    let n = src.lines().position(|l| l.contains(marker)).unwrap_or_else(|| panic!("no {marker:?}"));
    src.lines().take(n + 1).collect::<Vec<_>>().join("\n") + "\n"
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
    let mut w = World::new(&def("02_workshop"));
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
    let sol = solution("02_workshop");
    let src = upto(&sol, "as uruk")
        + "as otto\nwalk_to 24\nexpect otto pips 1\nwalk_to 25\ntap 3\npress U\n\
           until clippy above 9 within 120\nrelease\nwait 10\npress R\nuntil clippy past 27.6 within 120\n\
           release\nwait 10\ntap I\nwait 30\n";
    let w = play("02_workshop", &src);
    let shelf = w.levers.iter().position(|l| l.id == "shelf").unwrap();
    assert!(!w.levers[shelf].on, "Clippy pulled the stiff lever");
    assert!(w.speech.iter().any(|s| s.text.contains("stiff")), "Clippy should say it's too stiff");
}

#[test]
fn workshop_wasted_units_come_back_from_the_same_refills() {
    let sol = solution("02_workshop");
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
    assert_clears_and_keeps_refills("02_workshop", &sol);
}

// --- Always Rerack Your Weights ---------------------------------------------------------

#[test]
fn rerack_clippy_needs_a_charge() {
    let w = play("05_rerack", "as otto\ntap 3\nwait 10\nexpect otto pips 0\n");
    assert!(!w.bodies[whey_sim::body::CLIPPY].alive, "Clippy summoned on a dead battery");
}

#[test]
fn rerack_otto_cant_reach_the_proffee_on_his_own() {
    for col in [13.5, 14.5, 16.0, 18.0, 19.0, 19.5] {
        let w = play(
            "05_rerack",
            &format!(
                "as otto\nwalk_to {col}\nface right\ntap J\nwait 40\nface left\ntap J\nwait 40\nexpect otto pips 0\n"
            ),
        );
        assert!(hero_y_tile(&w, heroes::OTTO) == 18, "otto climbed somewhere from {col}");
    }
}

#[test]
fn rerack_only_jimothy_makes_135() {
    // Every way to load the pan, in tenths of a pound: any set of plates, any of the other three
    // heroes, and Felyna as elf (with or without Jimothy beside her), panther, or just Jimothy on
    // his own while she channels him from off the pan. Jimothy only exists while she is an elf.
    // The one answer is the intended one: Jimothy (10 lb) and 125 lb of plates.
    use whey_sim::body::Form;
    use whey_sim::room::EntityDef;
    use whey_sim::world::{HERO_WEIGHTS, JIMOTHY_WEIGHT};
    let plates: Vec<i32> = def("05_rerack")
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
    assert!(!hits.is_empty() && hits.iter().all(|&h| h == ("jimothy", 1250, 0)), "{hits:?}");
}

#[test]
fn rerack_a_45_is_never_thrown() {
    // Plates are always set down in front, never thrown, even at full power. So a 45 can't be
    // flung onto a ledge or into the corner.
    for face in ["left", "right"] {
        let w = play(
            "05_rerack",
            &format!(
                "as uruk\nwalk_to 12\nface right\ntap I\nexpect carrying\n\
                 power 3\nwalk_to 13.5\nface {face}\ntap I\nwait 60\nexpect not carrying\n"
            ),
        );
        let mut on_floor = 0;
        for b in w.bodies.iter().filter(|b| matches!(b.kind, Kind::Plate) && b.weight == 450) {
            assert_eq!(to_px(b.bottom()) / 16, 19, "a 45 is off the floor at x={}", to_px(b.cx()) / 16);
            let near = (to_px(b.cx()) - to_px(w.bodies[heroes::URUK].cx())).abs() < 16;
            on_floor += near as i32;
        }
        assert_eq!(on_floor, 1, "{face}: set down right beside him");
    }
}

#[test]
fn rerack_wrong_weight_keeps_the_door_shut() {
    let sol = solution("05_rerack");
    // Everything but Jimothy: 125 lb on the pan.
    let mut src = upto(&sol, "as felyna");
    src += "wait 120\nexpect not gate door open\n";
    play("05_rerack", &src);
    // Felyna herself (an elf, 140 lb) instead of Jimothy (10 lb).
    let mut src = upto(&sol, "as felyna");
    src += "as felyna\nwalk_to 24.5\nwait 120\nexpect elf\nexpect not gate door open\n";
    play("05_rerack", &src);
    // A panther is lighter than the elf, but 95 lb is still far too much.
    let mut src = upto(&sol, "as felyna");
    src += "as felyna\nwalk_to 22\ntap 3\nexpect panther\nwalk_to 24.5\nwait 120\nexpect not gate door open\n";
    play("05_rerack", &src);
}

#[test]
fn rerack_wasted_units_come_back_from_the_same_refills() {
    let sol = solution("05_rerack");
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
    assert_clears_and_keeps_refills("05_rerack", &sol);
}

// --- Fastball Special -------------------------------------------------------------------

/// Fastball up to Uruk's apex throw, with `edit` applied, then watch what happens.
fn fastball_throw(edit: impl Fn(String) -> String) -> World {
    let sol = solution("08_fastball");
    let src = edit(upto(&sol, "expect jimothy bubbled")) + "release\nwait 240\n";
    play("08_fastball", &src)
}

const FASTBALL_SUMMON: &str = "tap I                      # summon Jimothy (10 lb of raccoon)\nexpect jimothy alive\n\
                               press R\nuntil jimothy past 13.2 within 60\nrelease\n";
const FASTBALL_SUPER_JUMP: &str = "tap J                      # super-jump\n";

/// The solution's throw, but with Andead braced at `brace`, a different power and drift.
fn fastball_variant(s: String, brace: i32, power: u8, drift: &str) -> String {
    s.replace("as andead\nwalk_to 16\n", &format!("as andead\nwalk_to {brace}\n"))
        .replace(
            "walk_to 15\ntap J\nwait 14\npress R\nuntil past 15.9\n",
            &format!("walk_to {}\ntap J\nwait 14\npress R\nuntil past {}.9\n", brace - 1, brace - 1),
        )
        .replace("power 2\n", &format!("power {power}\n"))
        .replace(FASTBALL_SUPER_JUMP, &format!("{drift}{FASTBALL_SUPER_JUMP}"))
}

/// The same throw, but Uruk throws Felyna herself (an elf) instead of Jimothy.
fn throw_felyna(s: String) -> String {
    assert!(s.contains(FASTBALL_SUMMON));
    s.replace(FASTBALL_SUMMON, "walk_to 13.5\n").replace("cast bubble jimothy", "cast bubble felyna")
}

fn spot(w: &World, i: usize) -> (f32, i32) {
    let b = &w.bodies[i];
    (to_px(b.cx()) as f32 / 16.0, to_px(b.bottom()) / 16)
}

/// Grounded on the long ledge (the lever is past the mousehole at its far end).
fn on_ledge(w: &World, i: usize) -> bool {
    let (x, row) = spot(w, i);
    w.bodies[i].alive && w.bodies[i].grounded && row == 6 && (19.0..=31.0).contains(&x)
}

/// The rest of the solution once Jimothy is up on the ledge.
fn fastball_finish(sol: &str) -> String {
    "as felyna\n".to_string() + &from(sol, "press R                    # Jimothy scurries")
}

#[test]
fn fastball_solution_lands_jimothy_on_the_ledge() {
    let w = fastball_throw(|s| s);
    assert!(on_ledge(&w, body::JIMOTHY), "jimothy at {:?}", spot(&w, body::JIMOTHY));
}

#[test]
fn fastball_without_the_protect_sheet_is_shot_down() {
    let no_sheet = |s: String| without(&s, "cast bubble").replace("expect otto pips 0\n", "");
    for felyna in [false, true] {
        for brace in 13..=17 {
            for power in 1..=3 {
                for drift in ["", "press R\n", "press L\n"] {
                    let w = fastball_throw(|s| {
                        let s = fastball_variant(no_sheet(s), brace, power, drift);
                        if felyna { throw_felyna(s) } else { s }
                    });
                    let who = if felyna { heroes::FELYNA } else { body::JIMOTHY };
                    assert!(
                        !on_ledge(&w, who),
                        "felyna {felyna} brace {brace} power {power} drift {drift:?} got past the archer"
                    );
                }
            }
        }
    }
}

#[test]
fn fastball_without_back_day_nobody_reaches_the_ledge() {
    // Uruk alone, carrying Jimothy and throwing from the top of an ordinary jump.
    for col in [13.5, 15.0, 16.5, 17.0] {
        for power in 1..=3 {
            let src = format!(
                "as felyna\nwalk_to 11\nface right\n{FASTBALL_SUMMON}\
                 as uruk\nwalk_to 12.5\nface right\ntap I\nexpect carrying\npower {power}\nwalk_to {col}\n\
                 tap J\nuntil apex within 60\ntap I\nwait 240\n"
            );
            let w = play("08_fastball", &src);
            assert!(!on_ledge(&w, body::JIMOTHY), "from {col} at power {power}");
        }
    }
}

#[test]
fn fastball_only_jimothy_fits_the_mousehole() {
    // Felyna (elf or panther) dropped on the ledge can't squeeze through to the lever; Jimothy can.
    let def = moved_heroes("08_fastball", 5, &[('F', 21)]);
    let (_, w) = script::compile(&def, "as felyna\nuntil grounded within 60\npress R\nwait 200\nrelease\n")
        .map_err(|e| e.0)
        .unwrap();
    assert!(spot(&w, heroes::FELYNA).0 < 25.0, "an elf fit through at {:?}", spot(&w, heroes::FELYNA));
    let (_, w) = script::compile(
        &def,
        "as felyna\nuntil grounded within 60\ntap 3\nexpect panther\npress R\nwait 200\nrelease\n",
    )
    .map_err(|e| e.0)
    .unwrap();
    assert!(spot(&w, heroes::FELYNA).0 < 25.0, "a panther fit through at {:?}", spot(&w, heroes::FELYNA));
    let (_, w) = script::compile(
        &def,
        "as felyna\nuntil grounded within 60\nface right\ntap I\nexpect jimothy alive\n\
         press R\nuntil jimothy past 29.6 within 200\nrelease\ntap I\nexpect gate bridge open\n",
    )
    .map_err(|e| e.0)
    .unwrap();
    assert!(w.gates[0].open);
}

#[test]
fn fastball_a_shoved_jimothy_is_never_stranded() {
    // The archer shoves Jimothy like any hero: off the ledge, back toward the start or into the
    // chasm (home to Felyna). Either way Felyna just calls him again.
    let def = moved_heroes("08_fastball", 5, &[('F', 22)]);
    let src = "as felyna\nuntil grounded within 60\nface left\ntap I\nexpect jimothy alive\n\
               press L\nuntil jimothy before 19.5 within 120\nrelease\n";
    let (_, mut w) = script::compile(&def, src).map_err(|e| e.0).unwrap();
    let mut shot = false;
    for _ in 0..240 {
        w.step(&[Some(Buttons::NONE); 4]);
        shot |= w.events.iter().any(|e| matches!(e.kind, Ev::Hit(j) if j as usize == body::JIMOTHY));
    }
    assert!(shot, "the archer should shoot jimothy at the near end of the ledge");
    let (x, row) = spot(&w, body::JIMOTHY);
    let alive = w.bodies[body::JIMOTHY].alive;
    assert!(!alive || (row == 19 && x < 18.0), "jimothy stranded at {:?}", (x, row));
    assert!(on_ledge(&w, heroes::FELYNA), "felyna stays put: {:?}", spot(&w, heroes::FELYNA));
    let again = if alive { "tap 3\nwait 10\n" } else { "" };
    let retry = format!(
        "{src}wait 240\n{again}face right\ntap I\nexpect jimothy alive\n\
                 press R\nuntil jimothy past 29.6 within 200\nrelease\ntap I\nexpect gate bridge open\n"
    );
    script::compile(&def, &retry).map_err(|e| e.0).unwrap();
}

#[test]
fn fastball_a_misaimed_throw_never_strands_anyone() {
    // Wherever a sheeted throw goes, Jimothy ends up on the long ledge, back on the start floor,
    // or in the chasm and home to Felyna. An arrow never strands him: it shoves him off. There
    // is no far floor to strand anyone on: the whole right side is chasm until the bridge comes
    // out. A thrown Felyna is never downed either. A wild full-power throw can land Jimothy on
    // the archer's perch, but he just hops off it onto the ledge.
    for felyna in [false, true] {
        for brace in 13..=17 {
            for power in 1..=3 {
                for drift in ["", "press R\n", "press L\n"] {
                    let w = fastball_throw(|s| {
                        let s = fastball_variant(s, brace, power, drift);
                        if felyna { throw_felyna(s) } else { s }
                    });
                    let who = if felyna { heroes::FELYNA } else { body::JIMOTHY };
                    let (x, row) = spot(&w, who);
                    let home = row >= 17 && x < 18.0 && w.bodies[who].grounded;
                    let gone = !w.bodies[who].alive;
                    let perch = row == 3 && (23.0..=25.0).contains(&x);
                    if perch {
                        let sol = solution("08_fastball");
                        let src = fastball_variant(upto(&sol, "expect jimothy bubbled"), brace, power, drift)
                            + "release\nwait 240\nas felyna\npress L\nwait 20\nrelease\nuntil jimothy still within 120\n";
                        let w = play("08_fastball", &(src.clone() + "expect jimothy above 6\n"));
                        assert!(on_ledge(&w, body::JIMOTHY), "off the perch: {:?}", spot(&w, body::JIMOTHY));
                        assert_clears_and_keeps_refills(
                            "08_fastball",
                            &(src + &from(&sol, "press R                    # Jimothy")),
                        );
                    }
                    assert!(!w.heroes[heroes::FELYNA].downed, "an arrow never downs");
                    assert!(
                        home || gone || perch || on_ledge(&w, who),
                        "felyna {felyna} brace {brace} power {power} drift {drift:?}: stuck at {:?}",
                        (x, row)
                    );
                }
            }
        }
    }
}

#[test]
fn fastball_any_straight_sheeted_throw_reaches_the_lever() {
    // The long ledge is forgiving: braced anywhere from 14 to 17, a medium or full-power throw
    // with no drift lands Jimothy on it, out of the archer's sight, and he walks to the lever.
    let sol = solution("08_fastball");
    for brace in 14..=17 {
        for power in 2..=3 {
            let src = fastball_variant(upto(&sol, "expect jimothy bubbled"), brace, power, "")
                + "release\nuntil jimothy still within 240\nwait 120\nexpect jimothy above 6\n"
                + &fastball_finish(&sol);
            assert_clears_and_keeps_refills("08_fastball", &src);
        }
    }
}

#[test]
fn fastball_a_botched_throw_can_be_retried() {
    // A weak throw drops Jimothy into the chasm: he's back with Felyna, who calls him again. Otto
    // recharges and they go again. No reset.
    let sol = solution("08_fastball");
    for (brace, power) in [(13, 1), (13, 2), (16, 1)] {
        let botch = fastball_variant(upto(&sol, "expect jimothy bubbled"), brace, power, "")
            + "release\nwait 300\nexpect not jimothy bubbled\n";
        let w = play("08_fastball", &botch);
        assert!(!on_ledge(&w, body::JIMOTHY), "brace {brace} power {power} wasn't a botch");
        let fetch = if w.bodies[body::JIMOTHY].alive {
            // Shoved back to the start floor: walk him over.
            "as felyna\npress R\nuntil jimothy past 13.2 within 200\nrelease\npress L\nuntil jimothy before 13.4 within 200\nrelease\n"
                .to_string()
        } else {
            format!("as felyna\nwalk_to 11\nface right\n{FASTBALL_SUMMON}")
        };
        let recharge = if w.heroes[heroes::OTTO].pips == 0 {
            "as otto\nwalk_to 1.5\nexpect otto pips 1\nwalk_to 10\n"
        } else {
            "as otto\nwalk_to 10\n"
        };
        let retry = format!(
            "{fetch}{recharge}cast bubble jimothy\nexpect otto pips 0\n\
             as andead\ntap 1\nwait 10\nwalk_to 16\nface right\ntap 1\nwait 10\n"
        );
        assert_clears_and_keeps_refills("08_fastball", &(botch + &retry + &from(&sol, "as uruk")));
    }
}

#[test]
fn fastball_a_sheet_on_the_wrong_hero_is_one_walk_away() {
    let sol = solution("08_fastball");
    let sol = sol.replace(
        "cast bubble jimothy\n",
        "cast bubble uruk\nexpect otto pips 0\nwalk_to 1.5\nexpect otto pips 1\nwalk_to 10\ncast bubble jimothy\n",
    );
    assert_clears_and_keeps_refills("08_fastball", &sol);
}

// --- Mirror, Mirror ---------------------------------------------------------------------

/// The first mirror (full height) and the second (open above, ladder on the far side).
const M1: i32 = 13;
const M2: i32 = 29;

fn kyle(w: &World) -> &whey_sim::body::Body {
    w.bodies.iter().find(|b| b.is_enemy()).unwrap()
}

/// Kyle's column, in `walk_to` units.
fn kyle_x(w: &World) -> f32 {
    to_px(kyle(w).cx()) as f32 / 16.0 - 0.5
}

/// Uruk walks up to the napping Kyle from the left and picks him up.
fn uruk_picks_up_kyle(w: &World) -> String {
    let k = kyle(w);
    assert!(k.alive && k.asleep, "Kyle should be napping");
    format!("as uruk\nwalk_to {}\nface right\ntap I\nexpect carrying\n", kyle_x(w) - 1.0)
}

#[test]
fn mirror_only_otto_wakes_kyle_through_the_first_mirror() {
    // Everything else the heroes have on this side of the glass: Felyna's toot (from as
    // close as she gets), spells with no Gas, Uruk's Chalk Bullet (glass stops chalk),
    // and a SMASH with no Rage. Kyle sleeps on and the mirror stays whole.
    let tries = [
        "as felyna\nwalk_to 12\npress R\nwait 20\nrelease\ntap 3\nwait 20\ntap 3\nwait 20\ntap 3\nwait 20\ntap 3\n",
        "as felyna\nwalk_to 12\npress R\nwait 20\nrelease\ntap X\nwait 10\ntap 1\nwait 10\ntap 2\n",
        "as uruk\nwalk_to 10\nexpect uruk pips 1\nwalk_to 12\npress R\nwait 20\nrelease\ntap X\nexpect uruk pips 0\n",
        "as andead\nwalk_to 12\npress R\nwait 20\nrelease\ntap X\n",
    ];
    for src in tries {
        let w = play("06_mirror", &format!("{src}wait 200\n"));
        assert!(kyle(&w).asleep, "{src:?} woke Kyle");
        assert_eq!(w.grid.get(M1, 17), Tile::Mirror, "{src:?} broke the first mirror");
    }
}

#[test]
fn mirror_the_turkey_leg_needs_kyle_as_a_step_stool() {
    // With the first mirror down and Kyle napping far from the hook, no jump from the floor
    // reaches the leg.
    let base = upto(&solution("06_mirror"), "as felyna");
    for x in ["14", "15", "16", "16.5", "17", "17.5", "18", "19"] {
        for run in ["", "press R\n", "press L\n"] {
            let src = format!("{base}as andead\nwalk_to {x}\n{run}tap J\nwait 12\nrelease\nuntil grounded\nwait 4\n");
            assert_eq!(play("06_mirror", &src).heroes[heroes::ANDEAD].pips, 0, "floor jump at {x} {run:?}");
        }
    }
}

#[test]
fn mirror_no_floor_throw_clears_the_second_mirror() {
    // From the floor, even a full-power throw drops Kyle back on this side.
    let base = upto(&solution("06_mirror"), "power 3");
    for power in 1..=3 {
        for x in (36..=54).map(|t| t as f32 / 2.0) {
            let src = format!("{base}power {power}\nwalk_to {x}\nface right\ntap I\nwait 150\n");
            let w = play("06_mirror", &src);
            let k = kyle(&w);
            assert!(
                k.cx() < tiles(M2) && k.bottom() == tiles(19),
                "power {power} from {x}: Kyle at ({}, {})",
                to_px(k.cx()),
                to_px(k.bottom())
            );
        }
    }
}

#[test]
fn mirror_the_cobweb_hides_kyle_from_andead() {
    let sol = solution("06_mirror");
    // Kyle napping in the locker room: nothing happens.
    let w =
        play("06_mirror", &(through(&sol, "# a jump-throw clears") + "until enemy 0 past 30 within 120\nwait 300\n"));
    assert!(kyle(&w).asleep);
    assert_eq!(w.grid.get(M2, 17), Tile::Mirror);
    // Kyle awake in the locker room, but the web still up: Andead never sees him.
    let s = without(&without(&sol, "tap 1"), "expect felyna pips 0");
    // (Otto's darts don't fly through cobwebs either, so Felyna toots from on top of it.)
    let wake = "walk_to 24\nas felyna\nwalk_to 27\npress R\ntap J\nuntil grounded within 60\nrelease\n\
                walk_to 27.8\ntap 3\nwait 20\ntap 3\nuntil enemy 0 awake within 60\nwait 300\n";
    let w = play("06_mirror", &(upto(&s, "walk_to 24") + wake));
    assert!(!kyle(&w).asleep && kyle(&w).cx() > tiles(M2 + 1), "Kyle is up in the locker room");
    assert_eq!(w.grid.get(M2, 17), Tile::Mirror, "Andead charged through the web");
    assert_eq!(w.grid.get(28, 18), Tile::Web);
}

#[test]
fn mirror_the_locker_lever_needs_rage() {
    // Skip the turkey leg: Andead gets into the locker room, but SMASH fizzles, and nobody's
    // INTERACT moves a heavy lever.
    let sol = solution("06_mirror");
    let s = without(&without(&sol, "tap J                      # and reach the turkey leg"), "expect andead pips 1");
    let src = through(&s, "# SMASH the heavy")
        + "wait 40\ntap I\nwait 10\nas uruk\nwalk_to 29.5\nface right\ntap I\nwait 10\n";
    let w = play("06_mirror", &src);
    assert!(!w.levers[0].on, "the locker lever moved without Rage");
    assert!(!w.gates[0].open);
}

#[test]
fn mirror_waking_kyle_early_only_knocks_him_out() {
    // Otto darts the napping Kyle while he's still under the hook: Andead flattens him again
    // somewhere on this side. Uruk carries him back and the plan carries on.
    let sol = solution("06_mirror");
    let early = upto(&sol, "expect andead pips 0")
        + "as otto\nwalk_to 13\nface right\ntap X\nuntil enemy 0 awake within 120\n\
           until enemy 0 asleep within 300\nwait 200\n";
    let w = play("06_mirror", &early);
    assert_eq!(w.grid.get(M2, 17), Tile::Mirror);
    let retry = uruk_picks_up_kyle(&w) + "power 0\nwalk_to 17\nface right\n";
    assert_clears_and_keeps_refills("06_mirror", &(early + &retry + &from(&sol, "# set him down under the meat hook")));
}

#[test]
fn mirror_kyle_landing_on_top_of_the_mirror_still_works() {
    // A short throw drops Kyle on the second mirror's top edge. Woken, he hops down into the
    // locker room and Andead charges through the glass after him.
    let sol = solution("06_mirror");
    for (power, x) in [(2, 25), (2, 24), (1, 26), (1, 27)] {
        let s = sol.replacen("power 3\nwalk_to 26\n", &format!("power {power}\nwalk_to {x}\n"), 1).replacen(
            "until enemy 0 past 30 within 120\n",
            "wait 120\n",
            1,
        );
        let w = play("06_mirror", &(through(&s, "# a jump-throw clears") + "wait 120\n"));
        assert_eq!(kyle(&w).bottom(), tiles(13), "power {power} from {x}: Kyle lands on the mirror");
        let woken = through(&s, "# wake Kyle in the locker room") + "until enemy 0 awake within 120\nwait 400\n";
        let w = play("06_mirror", &woken);
        assert_ne!(w.grid.get(M2, 17), Tile::Mirror, "power {power} from {x}: Andead charged through");
        assert!(kyle(&w).cx() > tiles(M2 + 1), "power {power} from {x}: Kyle is in the locker room");
        assert_clears_and_keeps_refills("06_mirror", &(woken + "as andead\n" + &from(&s, "walk_to 29.5")));
    }
}

#[test]
fn mirror_a_botched_throw_can_be_retried() {
    // A floor throw lands Kyle back this side, still napping. Uruk picks him up and jumps.
    let sol = solution("06_mirror");
    let botch = upto(&sol, "power 3") + "power 3\nwalk_to 22\nface right\ntap I\nwait 150\n";
    let w = play("06_mirror", &botch);
    assert!(kyle(&w).cx() < tiles(M2));
    assert_clears_and_keeps_refills("06_mirror", &(botch + &uruk_picks_up_kyle(&w) + &from(&sol, "power 3")));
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
fn mirror_anyone_over_the_second_mirror_can_climb_back() {
    // However they got over (a super-jump, a throw), the locker-room ladder takes them up
    // onto the mirror's top edge and they drop home again.
    for (hero, m) in [("uruk", 'U'), ("andead", 'A'), ("felyna", 'F'), ("otto", 'O')] {
        let def = moved_heroes("06_mirror", 18, &[(m, 33)]);
        let src = format!(
            "as {hero}\nwalk_to 30\nhold U 150\npress L\nhold U 40\nrelease\nuntil grounded\nwalk_to 20\nexpect before 21\n"
        );
        if let Err(e) = script::compile(&def, &src) {
            panic!("{hero}: {}", e.0);
        }
    }
}

#[test]
fn mirror_uruk_can_reach_a_hero_down_in_the_locker_room() {
    // Kyle can only bite where Uruk can follow: Back Day launches him over the second mirror,
    // Swoll and all, before it breaks.
    let sol = solution("06_mirror");
    let src = upto(&sol, "as felyna")
        + "as andead\nwalk_to 26.5\nface right\ntap 1\nwait 10\n\
           as uruk\nwalk_to 25.5\nface right\ntap J\nwait 14\npress R\nuntil past 26.4\nrelease\nuntil grounded\n\
           expect on andead\npress R\ntap J\nwait 4\nuntil grounded within 120\nrelease\nexpect uruk past 30\n\
           expect uruk pips 1\n";
    play("06_mirror", &src);
}
