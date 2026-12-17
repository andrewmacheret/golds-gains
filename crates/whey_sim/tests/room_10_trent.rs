//! 1-B1 · Trent's Totally Legit Meet: Gold 345, Silver 270, Bronze 150, then the bell.

mod common;

use std::collections::HashSet;

use common::*;
use whey_sim::Form;
use whey_sim::heroes::{ANDEAD, FELYNA, OTTO, URUK};
use whey_sim::room::{Cond, EntityDef, Hit};
use whey_sim::world::{HERO_WEIGHTS, JIMOTHY_WEIGHT, World};

const KEY: &str = "10_trent";
const PODIUMS: [&str; 3] = ["gold", "silver", "bronze"];
const NAMES: [&str; 4] = ["uruk", "andead", "felyna", "otto"];

/// The three podium targets in tenths of a pound, straight from the exit door's condition.
fn targets() -> [i32; 3] {
    let w = World::new(&def(KEY));
    let door = w.gates.iter().find(|g| g.id == "door").expect("door");
    let Cond::All(conds) = &door.cond else { panic!("door: {:?}", door.cond) };
    assert!(conds.contains(&Cond::Button("bell".into())), "the door waits for the bell");
    PODIUMS.map(|id| {
        conds
            .iter()
            .find_map(|c| match c {
                Cond::ScaleExact(s, lb) if s == id => Some((lb * 10.0).round() as i32),
                _ => None,
            })
            .unwrap_or_else(|| panic!("no target for {id}"))
    })
}

/// The room's one plate, in tenths of a pound.
fn plate() -> i32 {
    let plates: Vec<i32> = def(KEY)
        .entities
        .iter()
        .filter_map(|e| match e {
            EntityDef::Plate { lb, .. } => Some((lb * 10.0).round() as i32),
            _ => None,
        })
        .collect();
    assert_eq!(plates.len(), 1, "{plates:?}");
    plates[0]
}

/// Every way to make the podiums read `targets`: each hero who isn't `benched` (Felyna as elf or
/// panther), Jimothy (only while Felyna is an elf, wherever she stands) and the plate, each on a
/// podium or off them all. Carrying, riding or standing on a braced Andead puts a weight on the
/// same podium as whoever holds it up, and a frozen body counts as off, so this covers those too.
fn answers(plate: i32, targets: [i32; 3], benched: Option<usize>) -> Vec<String> {
    let forms = if benched == Some(FELYNA) { vec![None] } else { vec![Some(Form::Elf), Some(Form::Panther)] };
    let mut hits = Vec::new();
    for form in forms {
        for jimothy in [false, true] {
            if jimothy && form != Some(Form::Elf) {
                continue;
            }
            let mut pieces: Vec<(String, i32)> = [URUK, ANDEAD, OTTO]
                .into_iter()
                .filter(|&h| benched != Some(h))
                .map(|h| (NAMES[h].to_string(), HERO_WEIGHTS[h]))
                .collect();
            if let Some(f) = form {
                pieces.push((format!("felyna ({f:?})").to_lowercase(), f.weight()));
            }
            if jimothy {
                pieces.push(("jimothy".into(), JIMOTHY_WEIGHT));
            }
            pieces.push(("plate".into(), plate));
            for code in 0..4usize.pow(pieces.len() as u32) {
                let spot = |k: usize| code / 4usize.pow(k as u32) % 4;
                let mut sum = [0; 3];
                for (k, (_, lb)) in pieces.iter().enumerate() {
                    if spot(k) < 3 {
                        sum[spot(k)] += lb;
                    }
                }
                if sum == targets {
                    let on = |s: usize| {
                        let names: Vec<&str> =
                            (0..pieces.len()).filter(|&k| spot(k) == s).map(|k| pieces[k].0.as_str()).collect();
                        names.join(" + ")
                    };
                    hits.push(format!("gold: {}, silver: {}, bronze: {}, off: {}", on(0), on(1), on(2), on(3)));
                }
            }
        }
    }
    hits
}

#[test]
fn only_one_way_onto_the_podiums() {
    // Podiums sharing a row are far enough apart that nobody can stand on two at once.
    let w = World::new(&def(KEY));
    for a in &w.scales {
        for b in w.scales.iter().filter(|b| b.ty == a.ty && b.tx > a.tx) {
            assert!(b.tx - (a.tx + a.width) >= 2, "{} and {} are too close", a.id, b.id);
        }
    }
    assert_eq!(
        answers(plate(), targets(), None),
        ["gold: andead + plate, silver: uruk + jimothy, bronze: otto, off: felyna (elf)"]
    );
}

#[test]
fn a_10_lb_plate_would_allow_a_second_answer() {
    // With a 10 lb plate (Gold = Andead + 10), the plate and Jimothy could swap podiums.
    let [_, silver, bronze] = targets();
    let ten = 100;
    let gold = HERO_WEIGHTS[ANDEAD] + ten;
    assert_eq!(answers(ten, [gold, silver, bronze], None).len(), 2);
    assert_eq!(answers(plate(), [HERO_WEIGHTS[ANDEAD] + plate(), silver, bronze], None).len(), 1);
}

#[test]
fn every_hero_is_essential_on_paper() {
    for h in [URUK, ANDEAD, FELYNA, OTTO] {
        assert_eq!(answers(plate(), targets(), Some(h)), Vec::<String>::new(), "without {}", NAMES[h]);
    }
}

#[test]
fn every_hero_is_essential_in_the_room() {
    // The walkthrough minus the benched hero's part: the door stays shut.
    let src = solution(KEY);
    let andead = upto(&src, "as uruk");
    let uruk = from(&upto(&src, "as felyna"), "as uruk");
    let felyna = upto(&from(&src, "as felyna"), "as otto");
    let otto = through(&from(&src, "as otto"), "# DING");
    let shut = |gold: u32, silver: u32, bronze: u32| {
        format!(
            "wait 30\nexpect gate door closed\nexpect scale gold {gold}\nexpect scale silver {silver}\n\
             expect scale bronze {bronze}\n"
        )
    };
    let cases = [
        // No Andead: Gold is just the plate.
        ("andead", uruk.clone() + &felyna + &otto, shut(25, 270, 150)),
        // No Uruk: the plate stays on the floor and Jimothy is alone on Silver.
        ("uruk", andead.clone() + &felyna + &otto, shut(320, 10, 150)),
        // No Felyna: no Jimothy.
        ("felyna", andead.clone() + &uruk + &otto, shut(345, 260, 150)),
        // No Otto: nobody for Bronze, and no Clippy for the bell.
        ("otto", andead + &uruk + &felyna, shut(345, 270, 0)),
    ];
    for (who, body, end) in cases {
        let body = without(&body, "expect scale");
        let w = play(KEY, &format!("bench {who}\n{body}{end}"));
        assert!(!w.cleared, "{who}");
    }
}

#[test]
fn solution_clears_and_keeps_refills() {
    assert_clears_and_keeps_refills(KEY, &solution(KEY));
}

/// Jump towards `dir` until the hero's centre passes tile `x`, then land.
fn hop(who: &str, dir: char, x: f32) -> String {
    let until = if dir == 'R' { "past" } else { "before" };
    format!("tap J\npress {dir}\nuntil {who} {until} {x} within 60\nrelease\nuntil grounded within 60\n")
}

/// Clippy (Otto stands still) flies up into the booth's doorway height and rings the bell.
const RING: &str = "tap 3\npress U\nuntil clippy above 12.2 within 120\nrelease\nwait 6\npress R\n\
                    until clippy past 28.4 within 120\nrelease\nwait 6\ntap I\nwait 10\n\
                    expect button bell pressed\n";

#[test]
fn an_early_bell_is_forgotten_and_otto_can_recharge() {
    // Otto rings from the floor beside Bronze. Three seconds later the judges have forgotten, so
    // stepping up onto Bronze afterwards opens nothing. Recharge and ring again from Bronze.
    let src = solution(KEY);
    let early = format!(
        "expect otto pips 1\nwalk_to 24\n{RING}expect gate door closed\ntap 3\nexpect otto pips 0\n\
         until button bell up within 200\nwalk_to 23\n{}walk_to 21\nexpect scale gold 345\n\
         expect scale silver 270\nexpect scale bronze 150\nwait 60\nexpect gate door closed\nwalk_to 30\n\
         expect otto pips 1\n",
        hop("otto", 'L', 21.5)
    );
    let script = through(&src, "the outlet by the booth") + &early + &from(&src, "walk_to 23");
    assert!(play(KEY, &script).cleared);
}

#[test]
fn felyna_and_jimothy_on_bronze_is_a_trap() {
    // Felyna 140 + Jimothy 10 make Bronze's 150 as well, but then nothing makes Silver's 270.
    // Step off and try again: Felyna back to the floor, Jimothy to Silver, Otto to Bronze.
    let src = solution(KEY);
    let wrong = format!(
        "as felyna\nwalk_to 13\n{}walk_to 16\n{}walk_to 21\ntap I\nwait 30\nexpect scale bronze 150\n\
         as otto\nwalk_to 13\n{}walk_to 16\n{}walk_to 30\nexpect otto pips 1\nwalk_to 24\n{RING}\
         expect gate door closed\nexpect scale gold 345\nexpect scale silver 260\ntap 3\n",
        hop("felyna", 'R', 14.5),
        hop("felyna", 'R', 17.5),
        hop("otto", 'R', 14.5),
        hop("otto", 'R', 17.5),
    );
    let redo = format!(
        "as felyna\ntap 3\nexpect not jimothy alive\n{}{}as otto\nwalk_to 30\nexpect otto pips 1\n",
        hop("felyna", 'L', 18.5),
        upto(&from(&src, "walk_to 12"), "as otto"),
    );
    let script = upto(&src, "as felyna") + &wrong + &redo + &from(&src, "walk_to 23");
    assert!(play(KEY, &script).cleared);
}

#[test]
fn the_plate_on_silver_can_be_fetched_back() {
    // Uruk sets the 25 down on Silver by mistake: 285 there, 320 on Gold. He picks it back up.
    let src = solution(KEY);
    let slip = format!(
        "as uruk\nwalk_to 9\nface right\ntap I\nexpect carrying\nwalk_to 13\n{}walk_to 15\nface right\ntap I\n\
         wait 10\nexpect not carrying\nexpect scale silver 285\nexpect scale gold 320\ntap I\nexpect carrying\n\
         walk_to 16\n{}",
        hop("uruk", 'R', 14.5),
        hop("uruk", 'R', 17.5),
    );
    let script = upto(&src, "as uruk") + &slip + &from(&src, "walk_to 18");
    assert!(play(KEY, &script).cleared);
}

#[test]
fn clippy_reaches_the_bell_from_all_of_bronze() {
    let src = solution(KEY);
    assert!(src.contains("walk_to 21\n"));
    for x in ["20.2", "21", "22.6"] {
        let w = play(KEY, &src.replace("walk_to 21\n", &format!("walk_to {x}\n")));
        assert!(w.cleared, "Otto at {x}");
    }
}

#[test]
fn only_clippy_gets_into_the_judges_booth() {
    let w = World::new(&def(KEY));
    let bell = w.buttons.iter().find(|b| b.id == "bell").expect("bell");
    assert!(bell.target && bell.only == Some(Hit::Hand) && !bell.latch);
    // Everything that isn't a wall (or, for Clippy, bars) that connects to the bell.
    let booth = |grate: bool| {
        let mut seen = HashSet::new();
        let mut todo = vec![(bell.tx, bell.ty)];
        while let Some((x, y)) = todo.pop() {
            if w.grid.get(x, y).blocks(grate) || !seen.insert((x, y)) {
                continue;
            }
            todo.extend([(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]);
        }
        seen
    };
    let tile = |i: usize| (w.bodies[i].cx() / 4096, (w.bodies[i].bottom() - 1) / 4096);
    let trent = (0..w.bodies.len()).find(|&i| matches!(w.bodies[i].kind, whey_sim::Kind::Npc(_))).unwrap();
    let (heroes, clippy) = (booth(false), booth(true));
    assert!(heroes.contains(&tile(trent)), "Trent judges from inside the booth");
    for h in [URUK, ANDEAD, FELYNA, OTTO] {
        assert!(!heroes.contains(&tile(h)), "{} can walk up to the bell", NAMES[h]);
        assert!(clippy.contains(&tile(h)), "Clippy can't fly in from {}", NAMES[h]);
    }
    // Nothing here for Andead to charge: Trent is a peaceful judge.
    assert!(w.bodies.iter().all(|b| !b.is_enemy()));
}
