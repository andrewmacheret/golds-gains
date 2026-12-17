//! Music for *Golds Gains: No Whey Out*.
//!
//! Songs are plain-text tracker files (`assets/music/<id>.trk`, format in
//! [`song`]) rendered live by a small dependency-free synth: PolyBLEP
//! pulse/saw, triangle, sine, drawbar organ, 2-op FM and noise voices with
//! envelopes, filters, vibrato, slides and arpeggios; a drum machine; and a
//! ping-pong echo plus reverb. [`Player`] streams one song (intro once, then a
//! seamless loop); [`Jukebox`] crossfades between songs for the game.
//! Output is stereo, deterministic, and never exceeds [`fx::CEILING`].

mod drums;
pub mod fx;
mod jukebox;
mod player;
pub mod song;

use std::path::Path;
use std::sync::Arc;

pub use jukebox::Jukebox;
pub use player::Player;
pub use song::{ParseError, Song, parse};

pub const SAMPLE_RATE: u32 = 44_100;

/// A track of the soundtrack. Its file is `assets/music/<id>.trk`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Track {
    pub id: &'static str,
    pub title: &'static str,
    /// Where it plays.
    pub plays: &'static str,
}

/// Every track, in soundtrack order.
pub const TRACKS: [Track; 13] = [
    Track { id: "main_theme", title: "No Whey Out (Main Theme)", plays: "title screen" },
    Track { id: "dods_workshop", title: "DOD's Workshop", plays: "Prologue" },
    Track { id: "free_weights", title: "Free Weights Pump-Up", plays: "Zone 1 and Trent's meet" },
    Track { id: "brodys_office", title: "Brody's Spooky Office", plays: "Zone 2 and Brody" },
    Track { id: "squeaks_ring", title: "Squeak's Circus Ring", plays: "Zone 3 and Squeak" },
    Track { id: "climbing", title: "The Climb", plays: "Zone 4" },
    Track { id: "jazzercise", title: "Barbarella's Jazzercise", plays: "Zone 5" },
    Track { id: "power_ballad", title: "Feel the Burn (Barbarella x Rogre)", plays: "5-S Matchmaking" },
    Track { id: "server_room", title: "Server Room", plays: "Zone 6" },
    Track { id: "max_effort", title: "Max Effort (Boss Battle)", plays: "DOD's exam, Logan, Hydra-Shawn, Rybak" },
    Track { id: "dod_boss", title: "DOD Unleashed", plays: "6-B DOD" },
    Track { id: "mil_finale", title: "MIL: Final Set", plays: "the MIL finale" },
    Track { id: "credits", title: "Cool Down (Credits)", plays: "end screen" },
];

/// Look up a track by id.
pub fn track(id: &str) -> Option<&'static Track> {
    TRACKS.iter().find(|t| t.id == id)
}

/// Read and parse one track from a music directory.
pub fn load_track(dir: &Path, id: &str) -> Result<Song, String> {
    let path = dir.join(format!("{id}.trk"));
    let src = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    parse(&src).map_err(|e| format!("{}: {e}", path.display()))
}

/// Load every track in [`TRACKS`]; errors are returned per track.
pub fn load_all(dir: &Path) -> Vec<(&'static str, Result<Arc<Song>, String>)> {
    TRACKS.iter().map(|t| (t.id, load_track(dir, t.id).map(Arc::new))).collect()
}

/// Render `seconds` of a song from the top as interleaved stereo.
pub fn render(song: &Arc<Song>, seconds: f64) -> Vec<f32> {
    let frames = (seconds * SAMPLE_RATE as f64) as usize;
    let mut out = vec![0.0; frames * 2];
    Player::new(Arc::clone(song), SAMPLE_RATE).render(&mut out);
    out
}

/// Encode interleaved stereo samples as a 16-bit PCM WAV file.
pub fn encode_wav_stereo(samples: &[f32], sample_rate: u32) -> Vec<u8> {
    let data_len = (samples.len() * 2).min(u32::MAX as usize - 36) as u32;
    let mut out = Vec::with_capacity(44 + data_len as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&sample_rate.to_le_bytes());
    out.extend_from_slice(&(sample_rate * 4).to_le_bytes());
    out.extend_from_slice(&4u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for &s in &samples[..data_len as usize / 2] {
        let v = if s.is_nan() { 0.0 } else { s.clamp(-1.0, 1.0) };
        out.extend_from_slice(&((v * 32767.0).round() as i16).to_le_bytes());
    }
    out
}

/// Tiny deterministic SplitMix64 generator for noise.
pub(crate) struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed)
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// Uniform in [-1, 1).
    pub fn bipolar(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 23) as f32 - 1.0
    }
}

/// The repo's `assets/music` directory (for tests and tools).
pub fn repo_music_dir() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/music")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    fn all() -> Vec<(&'static str, Arc<Song>)> {
        load_all(&repo_music_dir()).into_iter().map(|(id, s)| (id, s.unwrap_or_else(|e| panic!("{id}: {e}")))).collect()
    }

    #[test]
    fn every_track_parses_and_has_a_sane_length() {
        for (id, s) in all() {
            assert_eq!(Some(s.title.as_str()), track(id).map(|t| t.title), "{id}: title");
            let secs = s.loop_seconds();
            assert!((20.0..=150.0).contains(&secs), "{id}: loop is {secs:.1}s");
            assert!(s.intro_seconds() <= 20.0, "{id}: intro is {:.1}s", s.intro_seconds());
            assert!(s.tracks.iter().any(|t| !t.is_empty()), "{id} is silent");
        }
        let ids: Vec<_> = TRACKS.iter().map(|t| t.id).collect();
        let mut dedup = ids.clone();
        dedup.dedup();
        assert_eq!(ids, dedup);
    }

    #[test]
    fn synth_is_deterministic() {
        for (id, s) in all().into_iter().take(4) {
            let a = render(&s, 1.5);
            let b = render(&s, 1.5);
            assert!(a == b, "{id} rendered differently twice");
        }
    }

    /// Render every song's whole intro + loop plus the seam (in parallel) and
    /// check it never clips, isn't squashed by the limiter, and isn't silent.
    #[test]
    fn songs_never_clip_and_loop_cleanly() {
        let handles: Vec<_> = all()
            .into_iter()
            .map(|(id, s)| {
                thread::spawn(move || {
                    let secs = s.intro_seconds() + s.loop_seconds() + 2.0;
                    let buf = render(&s, secs);
                    let peak = buf.iter().fold(0.0f32, |m, x| m.max(x.abs()));
                    let hot = buf.iter().filter(|x| x.abs() > 0.9).count() as f32 / buf.len() as f32;
                    let rms = (buf.iter().map(|x| x * x).sum::<f32>() / buf.len() as f32).sqrt();
                    // Around the seam, no sample-to-sample jump should be bigger than
                    // anything inside the song.
                    let seam = ((s.intro_seconds() + s.loop_seconds()) * SAMPLE_RATE as f64) as usize * 2;
                    let jump =
                        |a: usize, b: usize| buf[a..b].windows(3).map(|w| (w[2] - w[0]).abs()).fold(0.0f32, f32::max);
                    let seam_jump = jump(seam - 400, seam + 400);
                    let max_jump = jump(0, seam - 400).max(jump(seam + 400, buf.len()));
                    (id, peak, hot, rms, seam_jump, max_jump)
                })
            })
            .collect();
        for h in handles {
            let (id, peak, hot, rms, seam_jump, max_jump) = h.join().unwrap();
            assert!(peak <= fx::CEILING, "{id}: peak {peak}");
            assert!(hot < 0.002, "{id}: {:.3}% of samples are above 0.9 (too hot)", hot * 100.0);
            assert!(rms > 0.05, "{id}: rms {rms} is too quiet");
            assert!(seam_jump <= max_jump, "{id}: loop seam clicks");
        }
    }

    #[test]
    fn stereo_wav_header() {
        let wav = encode_wav_stereo(&[0.0, 0.5, -1.0, 2.0], 44_100);
        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(u16::from_le_bytes([wav[22], wav[23]]), 2);
        assert_eq!(wav.len(), 44 + 8);
        assert_eq!(i16::from_le_bytes([wav[50], wav[51]]), 32767);
    }
}
