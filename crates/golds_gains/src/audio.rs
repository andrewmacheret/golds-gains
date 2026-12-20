//! The Bevy side of the soundtrack and the voices: a streaming music source fed by the
//! [`Jukebox`], the volume settings, F8 mute, and voice playback. Everything here only
//! reads the game after it has stepped, so sound never touches the sim.

use std::collections::HashMap;
use std::num::NonZero;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use bevy::audio::{ChannelCount, Decodable, SampleRate, Source, Volume};
use bevy::prelude::*;
use whey_music::{Jukebox, Song};
use whey_sfx::voice::{self, Recordings, Speaker};

use crate::game::Game;
use crate::voices::{self, Line, SpeechWatch};
use crate::{Shell, music};

/// Stereo frames rendered per refill of the music stream (about 23 ms).
const BLOCK_FRAMES: usize = 1024;
/// Music level while the pause menu is up.
const PAUSED: f32 = 0.4;
/// Synthesized takes of each kind of grunt.
const GRUNT_TAKES: u32 = 4;

/// An endless music stream: whatever the jukebox is playing.
#[derive(Asset, TypePath)]
pub struct MusicStream {
    jukebox: Jukebox,
}

pub struct MusicDecoder {
    jukebox: Jukebox,
    buf: Vec<f32>,
    pos: usize,
}

impl Iterator for MusicDecoder {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        if self.pos >= self.buf.len() {
            self.jukebox.render(&mut self.buf);
            self.pos = 0;
        }
        self.pos += 1;
        Some(self.buf[self.pos - 1])
    }
}

impl Source for MusicDecoder {
    fn current_span_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> ChannelCount {
        NonZero::new(2).expect("stereo")
    }

    fn sample_rate(&self) -> SampleRate {
        NonZero::new(whey_music::SAMPLE_RATE).expect("sample rate")
    }

    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

impl Decodable for MusicStream {
    type Decoder = MusicDecoder;

    fn decoder(&self) -> MusicDecoder {
        let buf = vec![0.0; BLOCK_FRAMES * 2];
        MusicDecoder { jukebox: self.jukebox.clone(), pos: buf.len(), buf }
    }
}

/// Music, voices and the mute toggle.
#[derive(Resource)]
pub struct Sound {
    /// False under `--mute`: nothing plays at all.
    enabled: bool,
    /// Play music (not during `--shot` runs).
    music: bool,
    /// F8.
    pub muted: bool,
    jukebox: Jukebox,
    songs: HashMap<&'static str, Arc<Song>>,
    recordings: HashMap<Speaker, Recordings>,
    speech: SpeechWatch,
    /// Rendered voice clips, by speaker and what they said.
    clips: HashMap<(Speaker, String), Handle<AudioSource>>,
    /// Each speaker's current voice, cut off when they start a new line.
    speaking: HashMap<Speaker, Entity>,
    takes: usize,
}

impl Sound {
    /// Load the soundtrack and any recorded voices from `assets`. Problems are reported on
    /// stderr and only cost that track or clip.
    pub fn new(assets: &Path, mute: bool, music: bool) -> Sound {
        let mut songs = HashMap::new();
        let mut recordings = HashMap::new();
        if !mute {
            for (id, song) in whey_music::load_all(&assets.join("music")) {
                match song {
                    Ok(s) => {
                        songs.insert(id, s);
                    }
                    Err(e) => eprintln!("golds-gains: music: {e}"),
                }
            }
            for &sp in Speaker::ALL {
                let (rec, errors) = Recordings::load(&voice_dir(assets, sp));
                for e in errors {
                    eprintln!("golds-gains: voice recording skipped: {e}");
                }
                if !rec.is_empty() {
                    recordings.insert(sp, rec);
                }
            }
        }
        Sound {
            enabled: !mute,
            music: !mute && music,
            muted: false,
            jukebox: Jukebox::new(whey_music::SAMPLE_RATE),
            songs,
            recordings,
            speech: SpeechWatch::default(),
            clips: HashMap::new(),
            speaking: HashMap::new(),
            takes: 0,
        }
    }

    /// Linear gain for a 0..=10 volume setting, after mute.
    fn gain(&self, level: u8) -> f32 {
        if self.muted { 0.0 } else { music::gain(level) }
    }

    pub fn sfx_gain(&self, game: &Game) -> f32 {
        self.gain(game.settings.sfx_volume)
    }

    /// Voice this frame's new barks and speech bubbles.
    pub fn speak(&mut self, commands: &mut Commands, game: &mut Game, clips: &mut Assets<AudioSource>) {
        let barks = std::mem::take(&mut game.voices);
        let said = std::mem::take(&mut game.said);
        let speech = self.speech.update(&game.world, &game.chorus.hushed());
        let gain = self.gain(game.settings.voice_volume);
        if !self.enabled || gain <= 0.0 {
            return;
        }
        let mut lines: Vec<Line> = barks
            .into_iter()
            .filter_map(|b| {
                let text = game.bark_line(b)?;
                let ticks = whey_sim::barks::bark_ticks(text) * game.settings.text_speed.hold_percent() / 100;
                Line::new(voices::hero_speaker(b.hero), text, ticks)
            })
            .collect();
        lines.extend(speech);
        lines.extend(said);
        for line in lines {
            let Some(handle) = self.clip(&line, clips) else { continue };
            if let Some(old) = self.speaking.remove(&line.speaker) {
                commands.entity(old).try_despawn();
            }
            let settings = PlaybackSettings::DESPAWN.with_volume(Volume::Linear(line.speaker.gain() * gain));
            let e = commands.spawn((AudioPlayer::new(handle), settings)).id();
            self.speaking.insert(line.speaker, e);
            self.takes += 1;
        }
    }

    /// The clip for a line: a recording if there are any for the speaker, else a grunt or
    /// a babble. Rendered once and cached.
    fn clip(&mut self, line: &Line, assets: &mut Assets<AudioSource>) -> Option<Handle<AudioSource>> {
        let excited = voice::is_excited(&line.text);
        let rec = self.recordings.get(&line.speaker).and_then(|r| r.pick(excited, self.takes));
        let take = self.takes as u32 % GRUNT_TAKES;
        let key = match rec {
            Some(r) => format!("rec:{}", r.name),
            None if line.speaker.grunts() => format!("grunt:{excited}:{take}"),
            None => format!("say:{:.2}:{}", line.secs, line.text),
        };
        if let Some(h) = self.clips.get(&(line.speaker, key.clone())) {
            return Some(h.clone());
        }
        let wav = match rec {
            Some(r) => r.wav.clone(),
            None => {
                let samples = if line.speaker.grunts() {
                    voice::grunt(excited, take)
                } else {
                    voice::babble(line.speaker, &line.text, line.secs, 0)
                };
                if samples.is_empty() {
                    return None;
                }
                whey_sfx::encode_wav(&samples, whey_sfx::SAMPLE_RATE)
            }
        };
        let h = assets.add(AudioSource { bytes: Arc::from(wav) });
        self.clips.insert((line.speaker, key), h.clone());
        Some(h)
    }
}

/// Where recordings for `speaker` go: `assets/voices/<speaker>/`.
pub fn voice_dir(assets: &Path, speaker: Speaker) -> std::path::PathBuf {
    assets.join("voices").join(speaker.name())
}

/// `--check`: every recording in `assets/voices` decodes.
pub fn check_recordings(assets: &Path) -> Result<usize, String> {
    let mut n = 0;
    for &sp in Speaker::ALL {
        let (rec, errors) = Recordings::load(&voice_dir(assets, sp));
        if let Some(e) = errors.first() {
            return Err(format!("voice recording: {e}"));
        }
        n += rec.plain.len() + rec.excited.len();
    }
    Ok(n)
}

/// Start the endless music stream.
pub fn start_music(mut commands: Commands, sound: Res<Sound>, mut streams: ResMut<Assets<MusicStream>>) {
    if sound.music {
        let h = streams.add(MusicStream { jukebox: sound.jukebox.clone() });
        commands.spawn((AudioPlayer(h), PlaybackSettings::ONCE));
    }
}

/// Pick the track for the screen and room, and set the music volume.
pub fn update_music(shell: Res<Shell>, sound: Res<Sound>) {
    if !sound.music {
        return;
    }
    let game = &shell.game;
    let id = music::cue(game.screen, &game.def);
    if sound.jukebox.current().as_deref() != Some(id)
        && let Some(song) = sound.songs.get(id)
    {
        sound.jukebox.play(id, song.clone());
    }
    let duck = if music::ducked(game.screen) { PAUSED } else { 1.0 };
    sound.jukebox.set_volume(sound.gain(game.settings.music_volume) * duck);
}

/// F8 mutes and unmutes everything.
pub fn toggle_mute(keys: Res<ButtonInput<KeyCode>>, mut sound: ResMut<Sound>, mut shell: ResMut<Shell>) {
    if keys.just_pressed(KeyCode::F8) && sound.enabled {
        sound.muted = !sound.muted;
        shell.game.toast(if sound.muted { "Sound off (F8)" } else { "Sound on (F8)" });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn music_stream_plays_the_jukebox() {
        let dir = whey_sim::assets_dir().join("music");
        let jukebox = Jukebox::new(whey_music::SAMPLE_RATE);
        jukebox.play(music::TITLE, Arc::new(whey_music::load_track(&dir, music::TITLE).unwrap()));
        let d = MusicStream { jukebox }.decoder();
        assert_eq!((d.channels().get(), d.sample_rate().get()), (2, whey_music::SAMPLE_RATE));
        let s: Vec<f32> = d.take(whey_music::SAMPLE_RATE as usize * 4).collect();
        assert!(s.iter().any(|x| x.abs() > 0.05), "silent");
        assert!(s.iter().all(|x| x.abs() <= 1.0), "clips");
    }
}
