//! Barks: every object kind has a short line for each hero, heroes say each line once per room,
//! and barks never touch the simulation.
//!
//! `docs/BARKS.md` is generated from `assets/barks.ron`; after editing the lines, regenerate it
//! with `UPDATE_BARKS_DOC=1 cargo test -p whey_sim --test barks`.

use std::collections::{BTreeMap, BTreeSet};

use whey_sim::barks::{self, BarkStart, Barker, Barks, Thing, andead_acts_on};
use whey_sim::body::{CLIPPY, FIRST_ENTITY, JIMOTHY, PETE};
use whey_sim::heroes::{ANDEAD, FELYNA, OTTO, URUK};
use whey_sim::room::{RoomDef, assets_dir, load_room, room_files};
use whey_sim::world::World;
use whey_sim::{Buttons, Replay};

/// Lines are kept to about 40 characters; only the user's own cat flap line runs longer.
const MAX_LEN: usize = 44;
const CANON_LONG: &str = "I'm too big and Clippy is too weak to fit through that.";

fn table() -> Barks {
    Barks::load(&assets_dir()).expect("assets/barks.ron loads")
}

fn keys() -> Vec<String> {
    room_files(&assets_dir()).iter().map(|p| p.file_stem().unwrap().to_string_lossy().into_owned()).collect()
}

fn def(key: &str) -> RoomDef {
    load_room(&assets_dir(), key).unwrap()
}

fn replay(key: &str) -> Replay {
    let p = assets_dir().join("solutions").join(format!("{key}.replay"));
    Replay::parse(&std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))).unwrap()
}

/// A room's golden replay, with a barker listening along.
struct Run {
    world: World,
    starts: Vec<(u32, BarkStart)>,
    seen: BTreeSet<Thing>,
}

fn run(key: &str, barks: &Barks) -> Run {
    let r = replay(key);
    let mut w = World::new(&def(key));
    let mut barker = Barker::new();
    let mut starts = Vec::new();
    let mut seen: BTreeSet<Thing> = barks::spots(&w).iter().map(|s| s.thing).collect();
    for i in r.inputs() {
        w.step(&i);
        for s in barker.update(&w, barks) {
            starts.push((w.tick, s));
        }
        seen.extend(barks::spots(&w).iter().map(|s| s.thing));
    }
    Run { world: w, starts, seen }
}

#[test]
fn every_thing_has_a_line_for_every_hero() {
    let t = table();
    for thing in Thing::ALL {
        let lines = t.lines.get(&thing).unwrap_or_else(|| panic!("{thing:?}: no lines in assets/barks.ron"));
        for h in 0..4 {
            assert!(!lines.get(h).trim().is_empty(), "{thing:?}: hero {h} has no line");
        }
    }
    assert_eq!(t.lines.len(), Thing::ALL.len(), "Thing::ALL is missing a variant");
}

#[test]
fn lines_are_short() {
    for (thing, lines) in &table().lines {
        for h in 0..4 {
            let l = lines.get(h);
            let n = l.chars().count();
            assert!(n <= MAX_LEN || l == CANON_LONG, "{thing:?} hero {h}: {n} chars: {l:?}");
        }
    }
}

#[test]
fn andead_only_grunts_and_means_it() {
    for (thing, lines) in &table().lines {
        let want = if andead_acts_on(*thing) { "(grunt!)" } else { "(grunt)" };
        assert_eq!(lines.andead, want, "{thing:?}");
    }
}

#[test]
fn the_cat_flap_lines_are_the_users() {
    let t = table();
    let l = &t.lines[&Thing::CatFlap];
    assert_eq!(l.uruk, "What is this, a door for cats?");
    assert_eq!(l.andead, "(grunt)");
    assert_eq!(l.felyna, "If I sits, I could fits.");
    assert_eq!(l.otto, CANON_LONG);
}

#[test]
fn pets_have_no_lines() {
    let t = table();
    for thing in Thing::ALL {
        for pet in [JIMOTHY, CLIPPY, PETE, FIRST_ENTITY] {
            assert_eq!(t.line(pet, thing), None, "{thing:?}");
        }
    }
}

#[test]
fn unknown_objects_dont_parse() {
    let err = Barks::parse("{ Toaster: (uruk: \"a\", andead: \"b\", felyna: \"c\", otto: \"d\") }");
    assert!(err.is_err());
    let err = Barks::parse("{ Lever: (uruk: \"a\", andead: \"b\", felyna: \"c\", otto: \"d\", jimothy: \"e\") }");
    assert!(err.is_err(), "pets don't get lines");
}

/// New looks and props must be classified (a bark, or deliberately set dressing).
#[test]
fn every_look_and_prop_in_the_rooms_is_classified() {
    for key in keys() {
        let w = World::new(&def(&key));
        let looks = w
            .levers
            .iter()
            .filter_map(|l| l.look.clone())
            .chain(w.buttons.iter().filter_map(|b| b.look.clone()))
            .chain(w.gates.iter().filter_map(|g| g.look.clone()));
        for look in looks {
            assert!(barks::KNOWN_LOOKS.contains(&look.as_str()), "{key}: look {look:?}: add it to barks.rs");
        }
        for p in &w.props {
            let known = barks::prop_thing(&p.sprite).is_some() || barks::DECOR_PROPS.contains(&p.sprite.as_str());
            assert!(known, "{key}: prop {:?}: give it a bark or list it in DECOR_PROPS", p.sprite);
        }
    }
}

/// Barks only read the world: every golden replay still verifies with a barker listening, and
/// heroes really do talk along the way.
#[test]
fn barks_are_cosmetic_and_once_per_room() {
    let t = table();
    let mut heroes = BTreeSet::new();
    for key in keys() {
        let r = replay(&key);
        let run = run(&key, &t);
        assert!(run.world.cleared, "{key}: replay no longer clears");
        assert_eq!(run.world.hash(), r.hash, "{key}: barks changed the world");

        let mut said = BTreeSet::new();
        for (tick, s) in &run.starts {
            assert!(s.hero < 4, "{key}: pet {} barked", s.hero);
            assert!(said.insert((s.hero, s.thing)), "{key}: hero {} said {:?} twice (tick {tick})", s.hero, s.thing);
        }
        let heard: Vec<String> =
            run.starts.iter().map(|(t, s)| format!("{t}:{}{:?}", "UAFO".as_bytes()[s.hero] as char, s.thing)).collect();
        println!("{key}: {}", heard.join(" "));
        println!("{key}: mouseholes {:?}", barks::mouseholes(&run.world.grid));
        assert!(!run.starts.is_empty(), "{key}: nobody barked");
        heroes.extend(run.starts.iter().map(|(_, s)| s.hero));
    }
    assert_eq!(heroes.len(), 4, "some hero never barks: {heroes:?}");
}

#[test]
fn fastball_has_a_mousehole() {
    let w = World::new(&def("08_fastball"));
    assert!(!barks::mouseholes(&w.grid).is_empty());
}

fn stand(w: &mut World, hero: usize, tx: i32, ty: i32) {
    w.bodies[hero].place_on_tile(tx, ty);
}

fn listen(barker: &mut Barker, w: &World, t: &Barks, ticks: u32) -> Vec<BarkStart> {
    (0..ticks).flat_map(|_| barker.update(w, t)).collect()
}

fn rest_day() -> (World, Barks) {
    let mut w = World::new(&def("03_rest_day"));
    // Everyone else well away from the cat flaps, at the room's left wall.
    for h in 0..4 {
        stand(&mut w, h, 1 + h as i32, 10);
    }
    (w, table())
}

/// Let the heroes at the left wall say their piece first.
fn settled() -> (World, Barks, Barker) {
    let (w, t) = rest_day();
    let mut barker = Barker::new();
    listen(&mut barker, &w, &t, 3000);
    assert!(barker.showing(&w).is_empty());
    (w, t, barker)
}

/// Rest Day has two cat flaps (x = 19 and x = 25) on the same floor, four tiles apart.
#[test]
fn a_second_identical_object_gets_no_repeat() {
    let (mut w, t, mut barker) = settled();
    stand(&mut w, FELYNA, 20, 10);
    let first = listen(&mut barker, &w, &t, 400);
    assert!(first.contains(&BarkStart { hero: FELYNA, thing: Thing::CatFlap }), "{first:?}");
    stand(&mut w, FELYNA, 24, 10);
    let second = listen(&mut barker, &w, &t, 400);
    assert!(!second.iter().any(|s| s.hero == FELYNA && s.thing == Thing::CatFlap), "{second:?}");
}

#[test]
fn restart_keeps_what_was_said_and_a_new_room_forgets() {
    let (mut w, t, mut barker) = settled();
    stand(&mut w, URUK, 20, 10);
    let heard = listen(&mut barker, &w, &t, 400);
    assert!(heard.contains(&BarkStart { hero: URUK, thing: Thing::CatFlap }), "{heard:?}");

    barker.hush();
    assert!(barker.showing(&w).is_empty());
    let again = listen(&mut barker, &w, &t, 400);
    assert!(!again.iter().any(|s| s.thing == Thing::CatFlap && s.hero == URUK), "{again:?}");

    barker.forget();
    let fresh = listen(&mut barker, &w, &t, 400);
    assert!(fresh.contains(&BarkStart { hero: URUK, thing: Thing::CatFlap }), "{fresh:?}");
}

#[test]
fn walls_block_the_view() {
    let (mut w, t, mut barker) = settled();
    // Down the shaft under the floor: close to the first flap, but the floor is in the way.
    stand(&mut w, OTTO, 21, 13);
    let heard = listen(&mut barker, &w, &t, 400);
    assert!(!heard.iter().any(|s| s.thing == Thing::CatFlap), "{heard:?}");
}

#[test]
fn bubbles_take_turns_and_stay_up_for_a_while() {
    let (mut w, t, mut barker) = settled();
    stand(&mut w, URUK, 20, 10);
    stand(&mut w, OTTO, 21, 10);
    let first = listen(&mut barker, &w, &t, 1);
    assert_eq!(first.len(), 1, "one at a time: {first:?}");
    let showing = barker.showing(&w);
    assert_eq!(showing.len(), 1);
    let up = barks::bark_ticks(showing[0].1);
    assert!(up >= 110, "{up}");
    assert!(listen(&mut barker, &w, &t, (up - 2) as u32).is_empty(), "the other waits its turn");
    let next = listen(&mut barker, &w, &t, 400);
    assert!(!next.is_empty());
}

/// Walking on past one thing to the next: the old line gives way rather than holding up the new.
#[test]
fn the_next_thing_cuts_in_once_you_walk_on() {
    let (mut w, t, mut barker) = settled();
    stand(&mut w, FELYNA, 15, 10);
    let heard = listen(&mut barker, &w, &t, 1);
    assert_eq!(heard, vec![BarkStart { hero: FELYNA, thing: Thing::Ladder }]);
    stand(&mut w, FELYNA, 24, 10);
    let early = listen(&mut barker, &w, &t, (barks::BARK_MIN_UP - 1) as u32);
    assert!(early.is_empty(), "{early:?}");
    let next = listen(&mut barker, &w, &t, 2);
    assert_eq!(next, vec![BarkStart { hero: FELYNA, thing: Thing::CatFlap }]);
}

#[test]
fn downed_heroes_dont_bark() {
    let (mut w, t, mut barker) = settled();
    w.heroes[URUK].downed = true;
    stand(&mut w, URUK, 20, 10);
    let heard = listen(&mut barker, &w, &t, 400);
    assert!(!heard.iter().any(|s| s.hero == URUK), "{heard:?}");
}

#[test]
fn barks_doc_is_current() {
    let t = table();
    let mut rooms = Vec::new();
    let mut seen: BTreeMap<Thing, BTreeSet<String>> = BTreeMap::new();
    for key in keys() {
        let n = key.split('_').next().unwrap_or(&key).to_string();
        rooms.push((n.clone(), def(&key).name));
        for thing in run(&key, &t).seen {
            seen.entry(thing).or_default().insert(n.clone());
        }
    }
    let doc = t.markdown(&rooms, &seen);
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/BARKS.md");
    if std::env::var_os("UPDATE_BARKS_DOC").is_some() {
        std::fs::write(&path, &doc).unwrap();
    }
    let on_disk = std::fs::read_to_string(&path).unwrap_or_default();
    assert!(
        on_disk == doc,
        "{} is stale: regenerate it with UPDATE_BARKS_DOC=1 cargo test -p whey_sim --test barks",
        path.display()
    );
}

/// Check-In, everyone settled at the left wall, then Andead walks up to the forklift's heavy
/// lever, pulled or not.
fn forklift_lever(pulled: bool) -> Vec<BarkStart> {
    let t = table();
    let mut w = World::new(&def("01_check_in"));
    for h in 0..4 {
        stand(&mut w, h, 1 + h as i32, 18);
    }
    let mut barker = Barker::new();
    listen(&mut barker, &w, &t, 3000);
    w.levers.iter_mut().find(|l| l.id == "forklift").unwrap().on = pulled;
    stand(&mut w, ANDEAD, 17, 18);
    listen(&mut barker, &w, &t, 400)
}

#[test]
fn done_things_get_no_barks() {
    let fresh = forklift_lever(false);
    assert!(fresh.contains(&BarkStart { hero: ANDEAD, thing: Thing::HeavyLever }), "{fresh:?}");
    let done = forklift_lever(true);
    let late = done.iter().filter(|s| matches!(s.thing, Thing::HeavyLever | Thing::Forklift)).collect::<Vec<_>>();
    assert!(late.is_empty(), "a pulled lever and a moved forklift are done: {late:?}");
}

/// Lights Out, Uruk a couple of tiles short of the lower holds, Sweet Pete not around.
fn holds_in_the_dark(lights: bool) -> Vec<BarkStart> {
    let t = table();
    let mut w = World::new(&def("12_lights_out"));
    for h in 0..4 {
        stand(&mut w, h, 5 + h as i32, 19);
    }
    w.bodies[PETE].alive = false;
    let mut barker = Barker::new();
    listen(&mut barker, &w, &t, 3000);
    w.lights_on = lights;
    stand(&mut w, URUK, 30, 19);
    listen(&mut barker, &w, &t, 400)
}

#[test]
fn nobody_barks_at_what_the_dark_hides() {
    let dark = holds_in_the_dark(false);
    assert!(!dark.iter().any(|s| s.thing == Thing::Holds), "{dark:?}");
    let lit = holds_in_the_dark(true);
    assert!(lit.contains(&BarkStart { hero: URUK, thing: Thing::Holds }), "{lit:?}");
}

/// Rest Day's protein station is Uruk's. Nobody mentions it until they've had some
/// themselves: Uruk speaks up after his pickup, and Otto (it isn't his) never does.
#[test]
fn power_ups_wait_for_your_own_pickup() {
    let (mut w, t, mut barker) = settled();
    stand(&mut w, URUK, 27, 10);
    stand(&mut w, OTTO, 26, 10);
    let before = listen(&mut barker, &w, &t, 400);
    assert!(!before.iter().any(|s| s.thing == Thing::Station), "{before:?}");

    w.heroes[URUK].pips = 0;
    let mut after = Vec::new();
    for _ in 0..400 {
        w.step(&[Some(Buttons::NONE); 4]);
        after.extend(barker.update(&w, &t));
    }
    assert!(w.heroes[URUK].pips > 0, "Uruk refilled");
    assert!(after.contains(&BarkStart { hero: URUK, thing: Thing::Station }), "{after:?}");
    assert!(!after.iter().any(|s| s.hero == OTTO && s.thing == Thing::Station), "{after:?}");
}
