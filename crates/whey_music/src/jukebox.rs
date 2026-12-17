//! A crossfading music mixer shared between the game thread (which picks the
//! track and volume) and the audio thread (which pulls samples).

use crate::fx::soft_knee;
use crate::player::Player;
use crate::song::Song;
use std::sync::{Arc, Mutex, MutexGuard};

/// Seconds the old track takes to fade out.
const FADE_OUT: f32 = 0.8;
/// Seconds of overlap before the new track starts under the fading old one.
const GAP: f32 = 0.35;

struct Deck {
    id: String,
    player: Player,
    gain: f32,
    fade: f32,
    delay: u32,
}

struct Mix {
    sample_rate: u32,
    decks: Vec<Deck>,
    current: Option<String>,
    volume: f32,
    target: f32,
}

/// Cheap-to-clone handle to the shared mixer.
#[derive(Clone)]
pub struct Jukebox {
    inner: Arc<Mutex<Mix>>,
}

impl Jukebox {
    pub fn new(sample_rate: u32) -> Jukebox {
        let mix = Mix { sample_rate, decks: Vec::new(), current: None, volume: 1.0, target: 1.0 };
        Jukebox { inner: Arc::new(Mutex::new(mix)) }
    }

    fn lock(&self) -> MutexGuard<'_, Mix> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// The track that is playing (or about to), if any.
    pub fn current(&self) -> Option<String> {
        self.lock().current.clone()
    }

    /// Switch to `id`. Does nothing if it's already the current track, so a
    /// room restart never restarts the music. Otherwise the old track fades out
    /// while the new one starts from the top.
    pub fn play(&self, id: &str, song: Arc<Song>) {
        let sample_rate = {
            let mix = self.lock();
            if mix.current.as_deref() == Some(id) {
                return;
            }
            mix.sample_rate
        };
        // Building a player renders the drum kit, so do it outside the lock.
        let player = Player::new(song, sample_rate);
        let mut mix = self.lock();
        let fade = 1.0 / (FADE_OUT * sample_rate as f32);
        let audible = mix.decks.iter().any(|d| d.gain > 0.05);
        for d in &mut mix.decks {
            d.fade = fade;
        }
        let delay = if audible { (GAP * sample_rate as f32) as u32 } else { 0 };
        mix.decks.push(Deck { id: id.to_string(), player, gain: 1.0, fade: 0.0, delay });
        mix.current = Some(id.to_string());
        if mix.decks.len() > 3 {
            mix.decks.remove(0);
        }
    }

    /// Fade everything out.
    pub fn stop(&self) {
        let mut mix = self.lock();
        let fade = 1.0 / (FADE_OUT * mix.sample_rate as f32);
        for d in &mut mix.decks {
            d.fade = fade;
        }
        mix.current = None;
    }

    /// Output volume (linear gain, smoothed to avoid zipper noise while music plays).
    pub fn set_volume(&self, volume: f32) {
        let mut mix = self.lock();
        mix.target = volume.clamp(0.0, 1.0);
        if mix.decks.is_empty() {
            mix.volume = mix.target;
        }
    }

    /// Fill an interleaved stereo buffer with the mix.
    pub fn render(&self, out: &mut [f32]) {
        let mut mix = self.lock();
        let Mix { decks, volume, target, .. } = &mut *mix;
        for frame in out.as_chunks_mut::<2>().0 {
            *volume += (*target - *volume) * 0.0007;
            let (mut l, mut r) = (0.0, 0.0);
            for d in decks.iter_mut() {
                if d.gain <= 0.0 {
                    continue;
                }
                if d.delay > 0 {
                    d.delay -= 1;
                    continue;
                }
                let (dl, dr) = d.player.next_frame();
                l += dl * d.gain;
                r += dr * d.gain;
                d.gain = (d.gain - d.fade).max(0.0);
            }
            frame[0] = soft_knee(l * *volume);
            frame[1] = soft_knee(r * *volume);
        }
        decks.retain(|d| d.gain > 0.0);
        if let Some(cur) = &mix.current
            && !mix.decks.iter().any(|d| &d.id == cur)
        {
            mix.current = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::song::parse;

    fn song(note: &str) -> Arc<Song> {
        Arc::new(parse(&format!("bpm 120\ninst a square vol=0.5\nsection s\na {note} - - -\nloop s")).unwrap())
    }

    fn energy(buf: &[f32]) -> f32 {
        buf.iter().map(|s| s * s).sum::<f32>() / buf.len() as f32
    }

    #[test]
    fn same_track_does_not_restart() {
        let jb = Jukebox::new(8_000);
        jb.play("a", song("C4"));
        let mut buf = vec![0.0; 2000];
        jb.render(&mut buf);
        jb.play("a", song("C4"));
        assert_eq!(jb.lock().decks.len(), 1);
        jb.play("b", song("G4"));
        assert_eq!(jb.lock().decks.len(), 2);
        assert_eq!(jb.current().as_deref(), Some("b"));
    }

    #[test]
    fn crossfade_retires_old_deck_and_stop_goes_silent() {
        let jb = Jukebox::new(8_000);
        jb.play("a", song("C4"));
        jb.play("b", song("G4"));
        let mut buf = vec![0.0; 8_000 * 2 * 2];
        jb.render(&mut buf);
        assert_eq!(jb.lock().decks.len(), 1);
        assert!(energy(&buf[buf.len() - 4000..]) > 1e-4);
        jb.stop();
        jb.render(&mut buf);
        assert!(jb.current().is_none());
        assert!(energy(&buf[buf.len() - 4000..]) < 1e-9);
    }

    #[test]
    fn volume_scales_output() {
        let jb = Jukebox::new(8_000);
        jb.set_volume(0.0);
        jb.play("a", song("C4"));
        let mut buf = vec![0.0; 8_000 * 2];
        jb.render(&mut buf);
        assert!(energy(&buf[buf.len() - 2000..]) < 1e-9);
    }
}
