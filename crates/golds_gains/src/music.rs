//! Which track plays where. Bevy-free, so the mapping is tested headless.
//!
//! A room picks its track, in order, from its optional `music: "<track id>"` field, from
//! its name in the room list below ([`ROOMS`], from docs/PUZZLES.md §3), or from its file
//! number (`12_lights_out` is the 12th entry). New rooms therefore get their zone's
//! music without any extra work.

use whey_sim::RoomDef;

use crate::game::{Origin, Screen};
use crate::settings::VOLUME_MAX;

/// The title screen's track.
pub const TITLE: &str = "main_theme";
/// The end screen's track.
pub const CREDITS: &str = "credits";

/// Every room in the campaign, in play order: (code, name, track).
pub const ROOMS: &[(&str, &str, &str)] = &[
    ("P1", "Check-In", "dods_workshop"),
    ("P2", "DOD's Workshop", "dods_workshop"),
    ("P3", "Rest Day", "dods_workshop"),
    ("PB", "DOD's Final Exam", "max_effort"),
    ("1-1", "Always Rerack Your Weights", "free_weights"),
    ("1-2", "Mirror, Mirror", "free_weights"),
    ("1-3", "Nap Time", "free_weights"),
    ("1-4", "Fastball Special", "free_weights"),
    ("1-5", "Salmonleena", "free_weights"),
    ("1-B1", "Trent's Totally Legit Meet", "free_weights"),
    ("1-B2", "Logan the Broserker", "max_effort"),
    ("2-1", "Lights Out", "brodys_office"),
    ("2-2", "Pre-Workout", "brodys_office"),
    ("2-3", "Fine Print", "brodys_office"),
    ("2-4", "The Swarm", "brodys_office"),
    ("2-B", "Brody the Necrotrainer", "brodys_office"),
    ("3-1", "Grease Monkey", "squeaks_ring"),
    ("3-2", "Spotters", "squeaks_ring"),
    ("3-3", "Seesaw Session", "squeaks_ring"),
    ("3-B", "Ringmaster Squeak", "squeaks_ring"),
    ("4-1", "Bouldering", "climbing"),
    ("4-2", "Treadmillipede", "climbing"),
    ("4-3", "Web Design", "climbing"),
    ("4-4", "All Liars", "climbing"),
    ("4-B", "Hydra-Shawn", "max_effort"),
    ("5-1", "Step Class", "jazzercise"),
    ("5-2", "Hot Yoga", "jazzercise"),
    ("5-3", "Couch Potato", "jazzercise"),
    ("5-S", "Matchmaking", "power_ballad"),
    ("5-B", "Rybak's Kitchen", "max_effort"),
    ("6-1", "Keycard", "server_room"),
    ("6-2", "Quasit Quota", "server_room"),
    ("6-3", "Statue Garden", "server_room"),
    ("6-4", "Panic Button", "server_room"),
    ("6-B", "DOD", "dod_boss"),
    ("F", "MIL", "mil_finale"),
];

fn norm(s: &str) -> String {
    s.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

/// The room-list entry for a room: by name, else by its file number.
fn entry(key: &str, name: &str) -> Option<&'static (&'static str, &'static str, &'static str)> {
    let n = norm(name);
    if let Some(e) = ROOMS.iter().find(|(_, room, _)| norm(room) == n) {
        return Some(e);
    }
    let num: usize = key.split('_').next()?.parse().ok()?;
    ROOMS.get(num.checked_sub(1)?)
}

/// A room's code on the campaign list (`P1`, `1-B2`, `F`), if it's on it.
pub fn room_code(key: &str, name: &str) -> Option<&'static str> {
    entry(key, name).map(|e| e.0)
}

/// The track for a room.
pub fn room_track(def: &RoomDef) -> &str {
    if let Some(id) = def.music.as_deref().filter(|id| whey_music::track(id).is_some()) {
        return id;
    }
    entry(&def.key, &def.name).map_or(TITLE, |e| e.2)
}

/// The track for what's on screen.
pub fn cue(screen: Screen, def: &RoomDef) -> &str {
    match screen {
        Screen::Menu { .. }
        | Screen::MenuHelp
        | Screen::Slots { .. }
        | Screen::RoomSelect { .. }
        | Screen::SceneList { .. }
        | Screen::Title { .. }
        | Screen::JoinCode
        | Screen::Connecting
        | Screen::Options { from: Origin::Title, .. }
        | Screen::Remap { from: Origin::Title, .. } => TITLE,
        Screen::End | Screen::Credits { .. } => CREDITS,
        Screen::Scene { music: Some(id) } => id,
        _ => room_track(def),
    }
}

/// The game is paused (the pause menu or the options opened from it): the music ducks.
pub fn ducked(screen: Screen) -> bool {
    matches!(
        screen,
        Screen::Pause { .. }
            | Screen::Options { from: Origin::Pause { .. }, .. }
            | Screen::Remap { from: Origin::Pause { .. }, .. }
    )
}

/// `--check`: every track parses and every room maps to one.
pub fn check(assets: &std::path::Path, rooms: &[RoomDef]) -> Result<(), String> {
    let dir = assets.join("music");
    for (id, song) in whey_music::load_all(&dir) {
        song.map_err(|e| format!("music {id}: {e}"))?;
    }
    for def in rooms {
        if let Some(id) = &def.music
            && whey_music::track(id).is_none()
        {
            return Err(format!("{}: unknown music track {id:?}", def.key));
        }
        if def.music.is_none() && entry(&def.key, &def.name).is_none() {
            return Err(format!("{}: no music (add `music: \"<track>\"` to the room)", def.key));
        }
    }
    Ok(())
}

/// Music volume for a 0..=10 setting: a squared curve, so the low steps are usable.
pub fn gain(level: u8) -> f32 {
    let v = f32::from(level.min(VOLUME_MAX)) / f32::from(VOLUME_MAX);
    v * v
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rooms() -> Vec<RoomDef> {
        let assets = whey_sim::assets_dir();
        whey_sim::room_files(&assets).iter().map(|p| RoomDef::load(p).unwrap()).collect()
    }

    #[test]
    fn the_room_list_uses_every_track_and_only_real_ones() {
        for (code, _, track) in ROOMS {
            assert!(whey_music::track(track).is_some(), "{code}: {track}");
        }
        for t in &whey_music::TRACKS {
            let used = ROOMS.iter().any(|r| r.2 == t.id) || [TITLE, CREDITS].contains(&t.id);
            assert!(used, "{} never plays", t.id);
        }
    }

    #[test]
    fn every_room_maps_to_a_track() {
        let rooms = rooms();
        assert!(!rooms.is_empty());
        for def in &rooms {
            let by_name = ROOMS.iter().find(|r| norm(r.1) == norm(&def.name));
            assert!(
                def.music.is_some() || by_name.is_some(),
                "{} ({:?}) isn't in the room list: add it to music::ROOMS or give it a `music` field",
                def.key,
                def.name
            );
            assert!(whey_music::track(room_track(def)).is_some(), "{}", def.key);
        }
        check(&whey_sim::assets_dir(), &rooms).unwrap();
    }

    #[test]
    fn zones_bosses_and_screens() {
        let rooms = rooms();
        let by_key = |k: &str| rooms.iter().find(|d| d.key.starts_with(k)).unwrap();
        assert_eq!(room_track(by_key("01_")), "dods_workshop");
        assert_eq!(room_track(by_key("04_")), "max_effort", "DOD's exam is a boss");
        assert_eq!(room_track(by_key("05_")), "free_weights");
        assert_eq!(room_track(by_key("11_")), "max_effort", "Logan");
        let play = by_key("05_");
        assert_eq!(cue(Screen::TITLE, play), TITLE);
        assert_eq!(cue(Screen::Menu { sel: 0 }, play), TITLE);
        assert_eq!(cue(Screen::Options { sel: 0, from: Origin::Title }, play), TITLE);
        let paused_options = Screen::Options { sel: 0, from: Origin::Pause { sel: 0, hints: 0 } };
        assert_eq!(cue(paused_options, play), "free_weights", "options from the pause menu");
        assert!(ducked(paused_options) && !ducked(Screen::Play));
        assert_eq!(cue(Screen::End, play), CREDITS);
        assert_eq!(cue(Screen::Play, play), "free_weights");
        assert_eq!(cue(Screen::RestDay { sel: 0 }, play), "free_weights", "a restart keeps the track");

        let mut new_room = play.clone();
        new_room.key = "20_some_new_name".into();
        new_room.name = "Something Unlisted".into();
        assert_eq!(room_track(&new_room), "squeaks_ring", "falls back to the file number");
        new_room.name = "  hydra-SHAWN ".into();
        assert_eq!(room_track(&new_room), "max_effort", "names match loosely");
        new_room.music = Some("power_ballad".into());
        assert_eq!(room_track(&new_room), "power_ballad", "the room's own field wins");
        new_room.music = Some("no_such_track".into());
        assert!(check(&whey_sim::assets_dir(), &[new_room]).is_err());
    }

    #[test]
    fn volume_curve() {
        assert_eq!(gain(0), 0.0);
        assert_eq!(gain(10), 1.0);
        assert_eq!(gain(200), 1.0);
        assert!((gain(5) - 0.25).abs() < 1e-6);
    }
}
