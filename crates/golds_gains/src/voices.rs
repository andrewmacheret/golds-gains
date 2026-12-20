//! Who says what this frame, for the voices. Bevy-free and read-only: it only looks at
//! the world after the sim has stepped, so voices can't touch determinism.

use whey_sfx::voice::{self, Speaker};
use whey_sim::body::Npc;
use whey_sim::{HeroId, Kind, World};

/// Longest a babble runs, however long the line.
const MAX_BABBLE_SECS: f32 = 2.4;

/// A line to voice.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub speaker: Speaker,
    pub text: String,
    /// How long its bubble stays up; the babble stops by then.
    pub secs: f32,
}

impl Line {
    pub fn new(speaker: Speaker, text: &str, ticks: i32) -> Option<Line> {
        let voiced = if speaker.grunts() { !text.trim().is_empty() } else { voice::has_words(text) };
        voiced.then(|| Line { speaker, text: text.to_string(), secs: (ticks as f32 / 60.0).min(MAX_BABBLE_SECS) })
    }
}

pub fn hero_speaker(hero: usize) -> Speaker {
    match HeroId::from_index(hero) {
        HeroId::Uruk => Speaker::Uruk,
        HeroId::Andead => Speaker::Andead,
        HeroId::Felyna => Speaker::Felyna,
        HeroId::Otto => Speaker::Otto,
    }
}

/// The voice of a body, or `None` for things that never talk (pets, plates).
pub fn speaker(world: &World, body: usize) -> Option<Speaker> {
    #[allow(unreachable_patterns)]
    let s = match &world.bodies.get(body)?.kind {
        Kind::Hero(h) => hero_speaker(*h as usize),
        Kind::Jimothy | Kind::Plate => return None,
        Kind::Clippy => Speaker::Clippy,
        Kind::Rat(_) => Speaker::Rat,
        Kind::Archer(_) => Speaker::Globold,
        Kind::Logan(_) => Speaker::Logan,
        Kind::Npc(n) => match n {
            Npc::Flo => Speaker::Flo,
            Npc::Dod => Speaker::Dod,
            Npc::Trent => Speaker::Trent,
            Npc::Salmonela | Npc::Salmonleena => Speaker::Salmonela,
            Npc::Leena => Speaker::Leena,
            _ => Speaker::Other,
        },
        _ => Speaker::Other,
    };
    Some(s)
}

/// Spots speech bubbles that appeared since the last look.
#[derive(Debug, Default)]
pub struct SpeechWatch {
    seen: Vec<(u16, String, i32)>,
}

impl SpeechWatch {
    /// New lines since the last call. A line counts as new when its bubble wasn't up
    /// before, or was re-said (its timer went back up). `hushed` bodies (see
    /// `whey_sim::chorus`) stay quiet.
    pub fn update(&mut self, world: &World, hushed: &[usize]) -> Vec<Line> {
        let mut out = Vec::new();
        for s in &world.speech {
            let again = self.seen.iter().any(|(b, t, ttl)| *b == s.body && *t == s.text && s.ttl <= *ttl);
            if !again
                && !hushed.contains(&(s.body as usize))
                && let Some(sp) = speaker(world, s.body as usize)
                && let Some(line) = Line::new(sp, &s.text, s.ttl)
            {
                out.push(line);
            }
        }
        self.seen = world.speech.iter().map(|s| (s.body, s.text.clone(), s.ttl)).collect();
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use whey_sim::heroes::{ANDEAD, OTTO, URUK};

    fn world() -> World {
        let assets = whey_sim::assets_dir();
        World::new(&whey_sim::load_room(&assets, "01_check_in").unwrap())
    }

    #[test]
    fn new_and_repeated_speech_is_voiced_once() {
        let mut w = world();
        let mut watch = SpeechWatch::default();
        assert!(watch.update(&w, &[]).is_empty());
        w.say(URUK, "Hydrate or diedrate.", 60);
        let lines = watch.update(&w, &[]);
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].speaker, Speaker::Uruk);
        assert!((lines[0].secs - 1.0).abs() < 1e-6);
        w.speech[0].ttl -= 5;
        assert!(watch.update(&w, &[]).is_empty(), "same bubble, counting down");
        w.say(URUK, "Hydrate or diedrate.", 60);
        assert_eq!(watch.update(&w, &[]).len(), 1, "said again");
        w.say(OTTO, "*fizz*", 60);
        assert!(watch.update(&w, &[]).is_empty(), "stage directions only");
        w.say(ANDEAD, "NOM. RAGE!", 50);
        assert_eq!(watch.update(&w, &[])[0].speaker, Speaker::Andead);
    }

    #[test]
    fn hushed_lines_are_not_voiced() {
        let mut w = world();
        let mut watch = SpeechWatch::default();
        w.say(URUK, "Hydrate or diedrate.", 60);
        w.say(OTTO, "Per my last email.", 60);
        let lines = watch.update(&w, &[URUK]);
        assert_eq!(lines.iter().map(|l| l.speaker).collect::<Vec<_>>(), vec![Speaker::Otto]);
    }

    #[test]
    fn who_speaks() {
        let w = world();
        assert_eq!(speaker(&w, URUK), Some(Speaker::Uruk));
        assert_eq!(speaker(&w, OTTO), Some(Speaker::Otto));
        assert_eq!(speaker(&w, 9999), None);
        let flo = w.bodies.iter().position(|b| matches!(b.kind, Kind::Npc(Npc::Flo)));
        assert_eq!(flo.and_then(|i| speaker(&w, i)), Some(Speaker::Flo));
        assert!(Line::new(Speaker::Andead, "(grunt)", 120).is_some(), "Andead grunts stage directions");
        assert!(Line::new(Speaker::Uruk, "(grunt)", 120).is_none());
        assert!(Line::new(Speaker::Rat, "Zzz...", 60).is_none());
        assert_eq!(Line::new(Speaker::Uruk, "Long line", 600).unwrap().secs, MAX_BABBLE_SECS);
    }
}
