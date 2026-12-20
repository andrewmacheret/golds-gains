//! One voice per crowd. When several enemies of the same kind talk at once (three rats spotting
//! you together, a pack waking up), only the first gets a bubble and a voice; the rest are
//! hushed until their line is over. Cosmetic: it only reads the world, like barks.

use crate::World;
use crate::body::{Body, Kind};

/// The crowd an enemy talks for, or `None` for anyone who always gets a say (heroes, NPCs,
/// bosses, T-Bone).
fn crowd(b: &Body) -> Option<u8> {
    match &b.kind {
        Kind::Rat(_) => Some(0),
        Kind::Archer(_) => Some(1),
        Kind::Spotter(a) if !a.bench => Some(2),
        _ => None,
    }
}

/// A line that's up: who says it, what, their crowd, and whether it got the floor.
#[derive(Clone, Debug, PartialEq)]
struct Up {
    body: u16,
    text: String,
    crowd: u8,
    heard: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Chorus {
    up: Vec<Up>,
}

impl Chorus {
    /// Call after every sim step. A line keeps the verdict it got when it came up, so a hushed
    /// rat doesn't pop up mid-line once the first one is done.
    pub fn update(&mut self, w: &World) {
        let lines: Vec<(&crate::world::Speech, u8)> =
            w.speech.iter().filter_map(|s| Some((s, crowd(w.bodies.get(s.body as usize)?)?))).collect();
        let was = |body: u16, text: &str| self.up.iter().find(|u| u.body == body && u.text == text);
        let mut next: Vec<Up> = lines.iter().filter_map(|(s, _)| was(s.body, &s.text)).cloned().collect();
        for (s, crowd) in lines {
            if was(s.body, &s.text).is_none() {
                let heard = !next.iter().any(|u| u.crowd == crowd && u.heard);
                next.push(Up { body: s.body, text: s.text.clone(), crowd, heard });
            }
        }
        self.up = next;
    }

    /// Bodies whose line is hushed right now: no bubble, no voice.
    pub fn hushed(&self) -> Vec<usize> {
        self.up.iter().filter(|u| !u.heard).map(|u| u.body as usize).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::FIRST_ENTITY;

    fn nap_time() -> (World, Vec<usize>) {
        let w = World::new(&crate::load_room(&crate::assets_dir(), "07_nap_time").unwrap());
        let rats = (FIRST_ENTITY..w.bodies.len()).filter(|&i| matches!(w.bodies[i].kind, Kind::Rat(_))).collect();
        (w, rats)
    }

    #[test]
    fn a_pack_of_rats_gets_one_voice() {
        let (mut w, rats) = nap_time();
        assert!(rats.len() >= 3);
        let mut c = Chorus::default();
        for &r in &rats {
            w.say(r, "Huh?!", 40);
        }
        w.say(0, "Uh oh.", 40);
        c.update(&w);
        assert_eq!(c.hushed(), rats[1..].to_vec(), "the first rat speaks for the pack; Uruk still talks");
    }

    #[test]
    fn a_hushed_line_stays_hushed_and_the_next_line_is_free() {
        let (mut w, rats) = nap_time();
        let mut c = Chorus::default();
        w.say(rats[0], "Get 'em!", 30);
        c.update(&w);
        w.say(rats[1], "Huh?!", 60);
        c.update(&w);
        assert_eq!(c.hushed(), vec![rats[1]], "a rat is already talking");
        w.speech.retain(|s| s.body as usize != rats[0]);
        c.update(&w);
        assert_eq!(c.hushed(), vec![rats[1]], "no popping up halfway through");
        w.speech.clear();
        c.update(&w);
        w.say(rats[1], "Zzz...", 60);
        c.update(&w);
        assert!(c.hushed().is_empty(), "a fresh line, nobody else talking");
    }

    #[test]
    fn a_newcomer_listed_first_doesnt_take_the_floor() {
        let (mut w, rats) = nap_time();
        let mut c = Chorus::default();
        w.say(rats[1], "Get 'em!", 60);
        c.update(&w);
        w.speech.insert(0, crate::world::Speech { body: rats[0] as u16, text: "Huh?!".into(), ttl: 40 });
        c.update(&w);
        assert_eq!(c.hushed(), vec![rats[0]]);
    }
}
