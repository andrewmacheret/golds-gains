//! Render preview WAVs of the soundtrack and print level stats.
//!
//! ```text
//! cargo run -p whey_music --example render -- <out_dir> [track_id ...] [--secs N]
//! ```
//!
//! Each preview is the intro, one full loop and a few seconds past the loop
//! point (so the seam can be heard), unless `--secs` caps it.

use std::path::PathBuf;
use std::sync::Arc;
use whey_music::{Player, SAMPLE_RATE, TRACKS, encode_wav_stereo, load_track, repo_music_dir};

fn main() {
    let mut args = std::env::args().skip(1);
    let mut out_dir = None;
    let mut ids = Vec::new();
    let mut cap = None;
    while let Some(a) = args.next() {
        if a == "--secs" {
            cap = args.next().and_then(|s| s.parse::<f64>().ok());
        } else if out_dir.is_none() {
            out_dir = Some(PathBuf::from(a));
        } else {
            ids.push(a);
        }
    }
    let Some(out_dir) = out_dir else {
        eprintln!("usage: render <out_dir> [track_id ...] [--secs N]");
        std::process::exit(2);
    };
    if ids.is_empty() {
        ids = TRACKS.iter().map(|t| t.id.to_string()).collect();
    }
    std::fs::create_dir_all(&out_dir).expect("create output dir");
    let dir = repo_music_dir();
    let jobs: Vec<_> = ids
        .into_iter()
        .map(|id| {
            let dir = dir.clone();
            let out_dir = out_dir.clone();
            std::thread::spawn(move || {
                let song = match load_track(&dir, &id) {
                    Ok(s) => Arc::new(s),
                    Err(e) => return format!("{id}: ERROR {e}"),
                };
                let full = song.intro_seconds() + song.loop_seconds() + 4.0;
                let secs = cap.map_or(full, |c| c.min(full));
                let mut buf = vec![0.0; (secs * SAMPLE_RATE as f64) as usize * 2];
                let mut player = Player::new(Arc::clone(&song), SAMPLE_RATE);
                player.render(&mut buf);
                let lim = player.limiter();
                let squash = lim.squashed as f64 / (buf.len() / 2) as f64 * 100.0;
                let min_db = 20.0 * lim.min_gain.log10();
                let peak = buf.iter().fold(0.0f32, |m, x| m.max(x.abs()));
                let rms = (buf.iter().map(|x| x * x).sum::<f32>() / buf.len() as f32).sqrt();
                let hot = buf.iter().filter(|x| x.abs() > 0.9).count() as f32 / buf.len() as f32 * 100.0;
                let n = TRACKS.iter().position(|t| t.id == id).map_or(0, |i| i + 1);
                let name = format!("{n:02}_{id}.wav");
                std::fs::write(out_dir.join(&name), encode_wav_stereo(&buf, SAMPLE_RATE)).expect("write wav");
                format!(
                    "{name:<24} {secs:>5.1}s (intro {:>4.1}s, loop {:>5.1}s)  peak {peak:.3}  rms {rms:.3}  >0.9 {hot:.3}%  limited {squash:>4.1}% (max {min_db:.1} dB)",
                    song.intro_seconds(),
                    song.loop_seconds()
                )
            })
        })
        .collect();
    for j in jobs {
        println!("{}", j.join().unwrap());
    }
}
