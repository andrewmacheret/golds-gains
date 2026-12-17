//! Flag minor-second clashes between channels (a composing aid).
//!
//! ```text
//! cargo run -p whey_music --example lint -- [track_id ...]
//! ```
//!
//! Prints every run of at least two steps where notes on two different
//! channels sit a semitone (or major seventh) apart. Some are intended
//! (passing tones, maj7 colour); the rest are usually typos.

use whey_music::song::{EventKind, Wave};
use whey_music::{TRACKS, load_track, repo_music_dir};

fn main() {
    let mut ids: Vec<String> = std::env::args().skip(1).collect();
    if ids.is_empty() {
        ids = TRACKS.iter().map(|t| t.id.to_string()).collect();
    }
    let dir = repo_music_dir();
    for id in ids {
        let song = match load_track(&dir, &id) {
            Ok(s) => s,
            Err(e) => {
                println!("{id}: ERROR {e}");
                continue;
            }
        };
        let total = song.total_steps() as usize;
        let bar = song.steps_per_beat as usize * 4;
        let sounding: Vec<Vec<Vec<i32>>> = song
            .tracks
            .iter()
            .zip(&song.insts)
            .map(|(t, inst)| {
                let mut at = vec![Vec::new(); total];
                if inst.wave == Wave::Noise {
                    return at;
                }
                for e in t {
                    if let EventKind::Note { notes, .. } = &e.kind {
                        let end = ((e.step + e.len) as usize).min(total);
                        for slot in at.iter_mut().take(end).skip(e.step as usize) {
                            *slot = notes.clone();
                        }
                    }
                }
                at
            })
            .collect();
        println!("{id}:");
        let n = sounding.len();
        for a in 0..n {
            for b in a + 1..n {
                let mut run: Option<(usize, i32, i32)> = None;
                for s in 0..=total {
                    let hit = (s < total)
                        .then(|| {
                            sounding[a][s].iter().find_map(|&pa| {
                                sounding[b][s]
                                    .iter()
                                    .find(|&&pb| matches!((pa - pb).rem_euclid(12), 1 | 11))
                                    .map(|&pb| (pa, pb))
                            })
                        })
                        .flatten();
                    match (hit, run) {
                        (Some((pa, pb)), None) => run = Some((s, pa, pb)),
                        (Some((pa, pb)), Some((_, ra, rb))) if (pa, pb) == (ra, rb) => {}
                        (h, Some((start, pa, pb))) => {
                            if s - start >= 2 {
                                println!(
                                    "  bar {:>3} step {:>2}: {} {} vs {} {} ({} steps)",
                                    start / bar + 1,
                                    start % bar,
                                    song.insts[a].name,
                                    name(pa),
                                    song.insts[b].name,
                                    name(pb),
                                    s - start
                                );
                            }
                            run = h.map(|(pa, pb)| (s, pa, pb));
                        }
                        (None, None) => {}
                    }
                }
            }
        }
    }
}

fn name(midi: i32) -> String {
    const N: [&str; 12] = ["C", "C#", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B"];
    format!("{}{}", N[midi.rem_euclid(12) as usize], midi.div_euclid(12) - 1)
}
