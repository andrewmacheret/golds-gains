//! Save slots: progress through the campaign, written next to the settings file after every
//! room clear. Bevy-free.
//!
//! Rooms are recorded by file key (`04_exam`), not number, so a slot survives rooms being
//! added or renumbered; a key that's gone is matched by its name part (`exam`).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

pub const SLOTS: usize = 3;
/// Bump when the format changes, and teach [`Save::migrate`] the old one.
pub const VERSION: u32 = 1;

/// One slot's progress.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Save {
    pub version: u32,
    /// The furthest room reached: the next one to play once the rest are cleared.
    pub furthest: String,
    /// Rooms cleared (Skip room doesn't count).
    pub cleared: BTreeSet<String>,
    /// Silver cards from Brody, best count per room.
    pub silver: BTreeMap<String, u32>,
    /// Collectibles picked up, by id.
    pub collectibles: BTreeSet<String>,
    /// Story scenes already played (ids from assets/scenes.ron).
    pub scenes: BTreeSet<String>,
}

/// What's in a slot file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Slot {
    Empty,
    Saved(Box<Save>),
    /// Unreadable; kept as-is until the slot is overwritten.
    Damaged(String),
}

impl Slot {
    pub fn save(&self) -> Option<&Save> {
        match self {
            Slot::Saved(s) => Some(s),
            _ => None,
        }
    }
}

/// `slot1.ron` .. `slot3.ron` in `dir`.
pub fn slot_path(dir: &Path, n: usize) -> PathBuf {
    dir.join(format!("slot{}.ron", n + 1))
}

/// Read slot `n`. Never fails: a missing file is empty and anything unreadable is damaged.
pub fn load(dir: &Path, n: usize) -> Slot {
    let path = slot_path(dir, n);
    let text = match std::fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Slot::Empty,
        Err(e) => return Slot::Damaged(e.to_string()),
    };
    match ron::from_str::<Save>(&text) {
        Ok(mut s) => {
            s.migrate();
            Slot::Saved(Box::new(s))
        }
        Err(e) => Slot::Damaged(e.to_string()),
    }
}

pub fn load_all(dir: &Path) -> [Slot; SLOTS] {
    std::array::from_fn(|n| load(dir, n))
}

/// Write slot `n` via a temporary file, so a crash mid-write can't eat the old save. A
/// damaged file being replaced is kept as `slotN.damaged.ron`.
pub fn write(dir: &Path, n: usize, save: &Save) -> Result<(), String> {
    let path = slot_path(dir, n);
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    if matches!(load(dir, n), Slot::Damaged(_)) {
        let _ = std::fs::rename(&path, dir.join(format!("slot{}.damaged.ron", n + 1)));
    }
    let save = Save { version: VERSION, ..save.clone() };
    let text = ron::ser::to_string_pretty(&save, ron::ser::PrettyConfig::default()).map_err(|e| e.to_string())?;
    let tmp = path.with_extension("ron.tmp");
    std::fs::write(&tmp, text + "\n").map_err(|e| format!("{}: {e}", tmp.display()))?;
    std::fs::rename(&tmp, &path).map_err(|e| format!("{}: {e}", path.display()))
}

fn stem(p: &Path) -> &str {
    p.file_stem().and_then(|s| s.to_str()).unwrap_or("")
}

/// The name part of a room key: `exam` for `04_exam`.
fn name_part(key: &str) -> &str {
    key.split_once('_').map(|(_, n)| n).unwrap_or(key)
}

/// Where room `key` sits in `rooms`, by exact key, else by name if it's been renumbered.
pub fn room_index(rooms: &[PathBuf], key: &str) -> Option<usize> {
    if key.is_empty() {
        return None;
    }
    rooms
        .iter()
        .position(|p| stem(p) == key)
        .or_else(|| rooms.iter().position(|p| name_part(stem(p)) == name_part(key)))
}

impl Save {
    /// Bring an older (or newer) file's data up to this version. Version 0 is a file written
    /// before versioning or with the field missing; serde already gave its missing fields
    /// their defaults. A newer file keeps what this build understands.
    pub fn migrate(&mut self) {
        self.version = VERSION;
        self.silver.retain(|_, n| *n > 0);
    }

    /// Index of the furthest room reached in `rooms`. Falls back to just after the last room
    /// cleared if that room has gone, and to the first room for a fresh save.
    pub fn reached(&self, rooms: &[PathBuf]) -> usize {
        let last = rooms.len().saturating_sub(1);
        let by_clears = self.cleared.iter().filter_map(|k| room_index(rooms, k)).max().map(|i| i + 1);
        let i = room_index(rooms, &self.furthest).into_iter().chain(by_clears).max().unwrap_or(0);
        i.min(last)
    }

    /// Mark `rooms[idx]` reached (never moving backwards).
    pub fn reach(&mut self, rooms: &[PathBuf], idx: usize) {
        let idx = idx.min(rooms.len().saturating_sub(1));
        if let Some(p) = rooms.get(idx)
            && (self.furthest.is_empty() || idx > self.reached(rooms))
        {
            self.furthest = stem(p).to_string();
        }
    }

    /// Room `idx` was cleared with `silver` Silver cards: record it and unlock the next one.
    pub fn clear(&mut self, rooms: &[PathBuf], idx: usize, silver: u32) {
        let Some(key) = rooms.get(idx).map(|p| stem(p).to_string()) else { return };
        if silver > 0 {
            let best = self.silver.entry(key.clone()).or_default();
            *best = (*best).max(silver);
        }
        self.cleared.insert(key);
        self.reach(rooms, idx + 1);
    }

    /// Rooms cleared that still exist.
    pub fn cleared_count(&self, rooms: &[PathBuf]) -> usize {
        rooms.iter().filter(|p| self.cleared.contains(stem(p))).count()
    }

    /// A skipped Silver room is still playable. Route the party there before
    /// entering MIL, so every copy (including guests) can start with four cards.
    pub fn missing_silver(&self, rooms: &[PathBuf]) -> Option<usize> {
        rooms.iter().enumerate().position(|(i, path)| {
            whey_sim::ability::silver_reward(stem(path))
                && !self.silver.iter().any(|(key, n)| *n > 0 && room_index(rooms, key) == Some(i))
        })
    }

    pub fn silver_total(&self) -> u32 {
        self.silver.values().sum()
    }

    /// Every room still in the game has been cleared.
    pub fn complete(&self, rooms: &[PathBuf]) -> bool {
        !rooms.is_empty() && self.cleared_count(rooms) == rooms.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rooms(keys: &[&str]) -> Vec<PathBuf> {
        keys.iter().map(|k| PathBuf::from(format!("rooms/{k}.ron"))).collect()
    }

    fn dir(name: &str) -> PathBuf {
        let d = std::env::current_exe().unwrap().with_file_name(name);
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn round_trips_and_survives_bad_files() {
        let d = dir("gg-test-saves");
        assert_eq!(load_all(&d), [Slot::Empty, Slot::Empty, Slot::Empty], "no folder yet");
        let rs = rooms(&["01_a", "02_b", "03_c"]);
        let mut s = Save::default();
        s.clear(&rs, 0, 2);
        s.collectibles.insert("protein_bar_1".into());
        write(&d, 1, &s).unwrap();
        let back = load(&d, 1);
        assert_eq!(back.save().map(|b| (b.version, &b.furthest, b.silver_total())), Some((VERSION, &"02_b".into(), 2)));
        assert_eq!(back.save().unwrap().collectibles, s.collectibles);
        assert_eq!(load(&d, 0), Slot::Empty);

        std::fs::write(slot_path(&d, 2), "(furthest: \"02_b\", cleared: [oops").unwrap();
        assert!(matches!(load(&d, 2), Slot::Damaged(_)), "truncated file");
        write(&d, 2, &s).unwrap();
        assert!(load(&d, 2).save().is_some(), "overwriting a damaged slot works");
        assert!(d.join("slot3.damaged.ron").exists(), "and keeps the damaged file aside");

        std::fs::write(slot_path(&d, 0), [0xff, 0xfe, 0x00]).unwrap();
        assert!(matches!(load(&d, 0), Slot::Damaged(_)), "binary junk");
        std::fs::remove_file(slot_path(&d, 0)).unwrap();
        assert_eq!(load(&d, 0), Slot::Empty);
    }

    #[test]
    fn older_and_newer_versions_load() {
        let d = dir("gg-test-save-versions");
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(slot_path(&d, 0), "(furthest: \"02_b\", cleared: [\"01_a\"])").unwrap();
        let old = load(&d, 0);
        let s = old.save().expect("a file without a version is version 0");
        assert_eq!((s.version, s.furthest.as_str(), s.silver_total()), (VERSION, "02_b", 0));
        std::fs::write(
            slot_path(&d, 1),
            "(version: 99, furthest: \"03_c\", silver: {\"02_b\": 3}, hats: [\"crown\"], cleared: [])",
        )
        .unwrap();
        let s = load(&d, 1).save().cloned().expect("a newer file keeps what we understand");
        assert_eq!((s.furthest.as_str(), s.silver_total()), ("03_c", 3));
    }

    #[test]
    fn progress_unlocks_rooms_in_order_and_follows_renames() {
        let rs = rooms(&["01_a", "02_b", "03_c", "04_d"]);
        let mut s = Save::default();
        assert_eq!(s.reached(&rs), 0);
        s.clear(&rs, 0, 0);
        assert_eq!((s.reached(&rs), s.cleared_count(&rs)), (1, 1));
        s.reach(&rs, 2);
        assert_eq!((s.reached(&rs), s.cleared_count(&rs)), (2, 1), "a skip reaches without clearing");
        s.clear(&rs, 0, 0);
        assert_eq!(s.reached(&rs), 2, "replaying an early room never moves progress back");
        s.clear(&rs, 3, 1);
        s.clear(&rs, 3, 0);
        assert_eq!((s.reached(&rs), s.silver_total()), (3, 1), "the last room stays reachable; best Silver kept");
        assert!(!s.complete(&rs));

        // Another session adds a room in the middle and renumbers the rest.
        let more = rooms(&["01_a", "02_b", "03_new", "04_c", "05_d"]);
        assert_eq!(s.reached(&more), 4, "04_d is now 05_d");
        assert_eq!(s.cleared_count(&more), 1, "cleared keys that moved aren't counted twice");
        let mut s = Save { furthest: "gone".into(), ..Save::default() };
        s.cleared.insert("02_b".into());
        assert_eq!(s.reached(&rs), 2, "a vanished room falls back to after the last clear");
    }
}
