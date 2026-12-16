//! Modification-time polling for room and art files.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

pub type Stamp = Vec<(PathBuf, Option<SystemTime>)>;

pub fn stamp(paths: &[PathBuf]) -> Stamp {
    paths.iter().map(|p| (p.clone(), std::fs::metadata(p).and_then(|m| m.modified()).ok())).collect()
}

/// Everything `Art::load` reads, rescanned so new sprite files are noticed too.
pub fn art_files(assets: &Path) -> Vec<PathBuf> {
    let mut v = vec![assets.join("palette.txt")];
    let mut spr = Vec::new();
    collect(&assets.join("sprites"), &mut spr);
    spr.sort();
    v.extend(spr);
    v
}

fn collect(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            collect(&p, out);
        } else if p.extension().is_some_and(|x| x == "spr") {
            out.push(p);
        }
    }
}

/// Remembers the last stamps and reports changes.
#[derive(Debug, Default)]
pub struct Watcher {
    room: Stamp,
    art: Stamp,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Changes {
    pub room: bool,
    pub art: bool,
}

impl Watcher {
    pub fn new(assets: &Path, room: &Path) -> Watcher {
        Watcher { room: stamp(&[room.to_path_buf()]), art: stamp(&art_files(assets)) }
    }

    /// Start watching a different room file without reporting it as changed.
    pub fn set_room(&mut self, room: &Path) {
        self.room = stamp(&[room.to_path_buf()]);
    }

    pub fn poll(&mut self, assets: &Path, room: &Path) -> Changes {
        let r = stamp(&[room.to_path_buf()]);
        let a = stamp(&art_files(assets));
        let ch = Changes { room: r != self.room, art: a != self.art };
        self.room = r;
        self.art = a;
        ch
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn art_files_match_what_art_loads() {
        let assets = whey_sim::assets_dir();
        let art = whey_art::Art::load(&assets).expect("art loads");
        assert_eq!(art_files(&assets), art.files);
    }

    #[test]
    fn unchanged_files_report_nothing() {
        let assets = whey_sim::assets_dir();
        let room = whey_sim::room_files(&assets).remove(0);
        let mut w = Watcher::new(&assets, &room);
        assert_eq!(w.poll(&assets, &room), Changes::default());
    }
}
