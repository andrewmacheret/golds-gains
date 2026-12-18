//! Story scenes: dialog lines with portraits, storyboard panels and the credits, read from
//! `assets/scenes.ron`. Bevy-free. Scenes play between rooms, outside the room sim, so they
//! can't touch replays, solution scripts or determinism.
//!
//! A scene says when it plays with `at`:
//! - `new_game`: before the campaign's first room, in a fresh slot;
//! - `zone:<P|1..6|F>`: before the first room of that zone;
//! - `room:<code>`: before that room (boss lines), by its code in [`music::ROOMS`];
//! - `ending`: after the finale (`F`), before the credits.
//!
//! Rooms are matched to codes the way music is ([`music::room_code`]), so scenes for rooms
//! that don't exist yet attach as soon as the rooms land.

use std::collections::HashSet;
use std::path::Path;

use serde::Deserialize;
use whey_sfx::voice::Speaker;

use crate::music;

/// Every zone, in story order.
pub const ZONES: [&str; 8] = ["P", "1", "2", "3", "4", "5", "6", "F"];
/// The last room's code: clearing it plays the ending and the credits.
pub const FINALE: &str = "F";

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Scenes {
    pub cast: Vec<Cast>,
    pub scenes: Vec<Scene>,
    /// The credits roll, one line each; `# ` starts a heading, an empty line is a gap.
    pub credits: Vec<String>,
}

/// Someone who speaks in scenes.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Cast {
    pub id: String,
    /// Shown on the name tag.
    pub name: String,
    /// A voice from `whey_sfx` (`uruk`, `flo`, ...). Anything else babbles as `other`.
    pub voice: String,
    /// The sprite in the portrait frame.
    pub portrait: String,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Scene {
    pub id: String,
    /// Shown in the Scenes list on the title menu.
    pub title: String,
    pub at: String,
    /// A music track id; the room's own track if unset.
    pub music: Option<String>,
    pub lines: Vec<SceneLine>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct SceneLine {
    /// A cast id; empty for the narrator.
    pub who: String,
    /// What's said. For lines with `picto`, only the voice hears it (Andead grunts).
    pub text: String,
    /// Pictograms (`picto.<name>` sprites) shown instead of the text.
    pub picto: Vec<String>,
    /// A storyboard panel to show from this line on; scenes without one play over the room.
    pub panel: Option<String>,
}

/// When a scene plays.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Trigger {
    NewGame,
    Zone(String),
    Room(String),
    Ending,
}

impl Trigger {
    pub fn parse(at: &str) -> Option<Trigger> {
        match at.split_once(':') {
            None if at == "new_game" => Some(Trigger::NewGame),
            None if at == "ending" => Some(Trigger::Ending),
            Some(("zone", z)) if ZONES.contains(&z) => Some(Trigger::Zone(z.to_string())),
            Some(("room", c)) if music::ROOMS.iter().any(|r| r.0 == c) => Some(Trigger::Room(c.to_string())),
            _ => None,
        }
    }
}

/// The zone a room code belongs to: `P` for the prologue (`P1`, `PB`), `F` for the finale,
/// else the number before the dash (`1` for `1-B2`).
pub fn zone_of(code: &str) -> &str {
    if code.starts_with('P') { "P" } else { code.split('-').next().unwrap_or(code) }
}

impl Scenes {
    /// Read `assets/scenes.ron`. A missing file means no scenes.
    pub fn load(assets: &Path) -> Result<Scenes, String> {
        let path = assets.join("scenes.ron");
        match std::fs::read_to_string(&path) {
            Ok(text) => Scenes::parse(&text).map_err(|e| format!("{}: {e}", path.display())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Scenes::default()),
            Err(e) => Err(format!("{}: {e}", path.display())),
        }
    }

    pub fn parse(text: &str) -> Result<Scenes, String> {
        ron::Options::default()
            .with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME)
            .from_str(text)
            .map_err(|e| e.to_string())
    }

    pub fn cast(&self, id: &str) -> Option<&Cast> {
        self.cast.iter().find(|c| c.id == id)
    }

    /// The voice for a line's speaker; the narrator has none.
    pub fn speaker(&self, who: &str) -> Option<Speaker> {
        let voice = &self.cast(who)?.voice;
        Some(Speaker::ALL.iter().copied().find(|s| s.name() == voice).unwrap_or(Speaker::Other))
    }

    fn at(&self, t: &Trigger) -> impl Iterator<Item = usize> + '_ {
        let t = t.clone();
        (0..self.scenes.len()).filter(move |&i| Trigger::parse(&self.scenes[i].at).as_ref() == Some(&t))
    }

    /// The scenes (indices) that play after the finale, before the credits.
    pub fn ending(&self) -> Vec<usize> {
        self.at(&Trigger::Ending).collect()
    }

    /// The scenes (indices) that play before room `idx`, given every room's code (`None` for
    /// rooms off the campaign list): the intro before the first room, a zone's intro before
    /// its first room, then the room's own lines.
    pub fn before_room(&self, codes: &[Option<&str>], idx: usize) -> Vec<usize> {
        let mut out = Vec::new();
        if idx == 0 {
            out.extend(self.at(&Trigger::NewGame));
        }
        let Some(code) = codes.get(idx).copied().flatten() else { return out };
        let zone = zone_of(code);
        let prev = codes[..idx.min(codes.len())].iter().rev().find_map(|c| *c).map(zone_of);
        if prev != Some(zone) {
            out.extend(self.at(&Trigger::Zone(zone.to_string())));
        }
        out.extend(self.at(&Trigger::Room(code.to_string())));
        out
    }

    /// `--check`: ids are unique, and every trigger, speaker, voice, portrait, pictogram,
    /// panel and track exists.
    pub fn check(&self, has_sprite: impl Fn(&str) -> bool, panels: &[&str]) -> Result<(), String> {
        let mut ids = HashSet::new();
        for c in &self.cast {
            if !ids.insert(c.id.as_str()) || c.id.is_empty() {
                return Err(format!("cast {:?}: empty or listed twice", c.id));
            }
            if !c.voice.is_empty() && !Speaker::ALL.iter().any(|s| s.name() == c.voice) {
                return Err(format!("cast {}: no voice {:?}", c.id, c.voice));
            }
            if !has_sprite(&c.portrait) {
                return Err(format!("cast {}: no portrait sprite {:?}", c.id, c.portrait));
            }
        }
        let mut ids = HashSet::new();
        for s in &self.scenes {
            let err = |m: String| Err(format!("scene {:?}: {m}", s.id));
            if s.id.is_empty() || !ids.insert(s.id.as_str()) {
                return err("empty or used twice".into());
            }
            if Trigger::parse(&s.at).is_none() {
                return err(format!("unknown `at` {:?}", s.at));
            }
            if let Some(m) = &s.music
                && whey_music::track(m).is_none()
            {
                return err(format!("no music track {m:?}"));
            }
            if s.lines.is_empty() {
                return err("no lines".into());
            }
            for (n, l) in s.lines.iter().enumerate() {
                let n = n + 1;
                if !l.who.is_empty() && self.cast(&l.who).is_none() {
                    return err(format!("line {n}: {:?} isn't in the cast", l.who));
                }
                if l.text.trim().is_empty() && l.picto.is_empty() {
                    return err(format!("line {n}: says nothing"));
                }
                if let Some(p) = l.picto.iter().find(|p| !has_sprite(&format!("picto.{p}"))) {
                    return err(format!("line {n}: no pictogram sprite picto.{p}"));
                }
                if let Some(p) = l.panel.as_deref().filter(|p| !panels.contains(p)) {
                    return err(format!("line {n}: no panel {p:?} (known: {})", panels.join(", ")));
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scenes() -> Scenes {
        Scenes::load(&whey_sim::assets_dir()).unwrap()
    }

    #[test]
    fn the_scenes_file_checks_out() {
        let assets = whey_sim::assets_dir();
        let art = whey_art::Art::load(&assets).unwrap();
        let s = scenes();
        assert!(!s.scenes.is_empty());
        s.check(|n| art.sprite(n).is_some(), whey_view::story::PANELS).unwrap();
        assert!(s.scenes.iter().any(|s| s.at == "new_game"), "the intro");
    }

    #[test]
    fn every_zone_has_an_intro_and_every_boss_a_line() {
        let s = scenes();
        let has = |at: String| s.scenes.iter().any(|sc| sc.at == at);
        for z in ZONES {
            assert!(has(format!("zone:{z}")), "zone {z}");
        }
        for (code, name, _) in music::ROOMS {
            if code.contains('B') || *code == "F" {
                assert!(has(format!("room:{code}")), "boss {code} {name}");
            }
        }
    }

    #[test]
    fn triggers_follow_room_codes() {
        let s = Scenes::parse(
            r#"(
                cast: [(id: "uruk", name: "URUK", voice: "uruk", portrait: "portrait.uruk"),
                       (id: "boss", name: "BOSS", voice: "nobody", portrait: "")],
                scenes: [
                    (id: "intro", at: "new_game", lines: [(text: "hi")]),
                    (id: "p", at: "zone:P", lines: [(text: "lobby")]),
                    (id: "z1", at: "zone:1", lines: [(text: "weights")]),
                    (id: "trent", at: "room:1-B1", music: "max_effort", lines: [(who: "boss", text: "lift!")]),
                    (id: "end", at: "ending", lines: [(text: "home")]),
                ],
            )"#,
        )
        .unwrap();
        let codes = [Some("P1"), Some("P2"), Some("1-1"), None, Some("1-B1")];
        let ids = |v: Vec<usize>| v.into_iter().map(|i| s.scenes[i].id.as_str()).collect::<Vec<_>>();
        assert_eq!(ids(s.before_room(&codes, 0)), ["intro", "p"]);
        assert!(s.before_room(&codes, 1).is_empty());
        assert_eq!(ids(s.before_room(&codes, 2)), ["z1"]);
        assert!(s.before_room(&codes, 3).is_empty(), "a room off the list");
        assert_eq!(ids(s.before_room(&codes, 4)), ["trent"], "zones look past unlisted rooms");
        assert_eq!(s.speaker("uruk"), Some(Speaker::Uruk));
        assert_eq!(s.speaker("boss"), Some(Speaker::Other), "unknown voices babble");
        assert_eq!(s.speaker(""), None, "the narrator is silent");
        assert_eq!(zone_of("PB"), "P");
        assert_eq!(zone_of("1-B2"), "1");
        assert_eq!(zone_of("F"), "F");
        assert!(Trigger::parse("room:9-9").is_none() && Trigger::parse("zone:7").is_none());
        assert!(s.check(|_| true, &[]).is_err(), "boss has an unknown voice");
    }
}
