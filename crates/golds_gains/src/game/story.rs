//! Story scenes between rooms: who's talking, how far the line has typed, and what comes
//! after. Scenes never touch the room's world, so replays and determinism don't notice them.

use whey_art::Canvas;
use whey_sfx::Sfx;
use whey_view::story::{self, Dialog, PICTO_TICKS};

use super::{FrameInput, Game, Screen};
use crate::voices;
use crate::{music, scenes};

/// A press only counts once a line has been up this long, so one press can't eat two lines.
const LINE_MIN_TICKS: u32 = 8;
/// Where `t` jumps to when a press finishes typing a line.
const TYPED: u32 = 100_000;

/// What happens once the queued scenes are done.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum After {
    /// The room's title card.
    Card,
    /// The credits roll (after the ending).
    Credits,
    /// Back to the title menu's Scenes list, on this row.
    Scenes(usize),
}

pub(super) struct Story {
    /// Scene indices still to play; the first is playing.
    queue: Vec<usize>,
    line: usize,
    /// Ticks since the line started.
    t: u32,
    /// The storyboard panel up, and for how long.
    panel: Option<(String, u32)>,
    after: After,
    /// Replayed from the title menu: nothing is marked seen.
    replay: bool,
}

impl Game {
    /// Each room's code on the campaign list, for scene triggers.
    pub(super) fn room_codes(&self) -> Vec<Option<&'static str>> {
        self.rooms
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let key = p.file_stem().and_then(|s| s.to_str()).unwrap_or("");
                music::room_code(key, self.room_names.get(i).map(String::as_str).unwrap_or(""))
            })
            .collect()
    }

    /// Play the current room's unseen scenes before its title card. Only when playing a save
    /// slot, so `--room`, PgUp/PgDn and the tests go straight to the room.
    pub(super) fn play_room_scenes(&mut self) -> bool {
        if self.slot.is_none() {
            return false;
        }
        self.refresh_slots();
        let codes = self.room_codes();
        let queue: Vec<usize> = self
            .scenes
            .before_room(&codes, self.room_idx)
            .into_iter()
            .filter(|&i| !self.progress.scenes.contains(&self.scenes.scenes[i].id))
            .collect();
        self.start_story(queue, After::Card, false)
    }

    /// Start playing `queue`. Returns false (and does nothing) if it's empty.
    pub(super) fn start_story(&mut self, queue: Vec<usize>, after: After, replay: bool) -> bool {
        if queue.is_empty() {
            return false;
        }
        self.story = Some(Story { queue, line: 0, t: 0, panel: None, after, replay });
        self.begin_line();
        true
    }

    fn scene_line(&self) -> Option<(&crate::scenes::Scene, &crate::scenes::SceneLine)> {
        let s = self.story.as_ref()?;
        let scene = self.scenes.scenes.get(*s.queue.first()?)?;
        Some((scene, scene.lines.get(s.line)?))
    }

    /// A new line: its panel comes up and its voice starts.
    fn begin_line(&mut self) {
        let Some((scene, line)) = self.scene_line() else { return };
        let music = scene.music.as_deref().and_then(whey_music::track).map(|t| t.id);
        let panel = line.panel.clone();
        let voice = self.scenes.speaker(&line.who).and_then(|sp| {
            let chars = line.text.chars().count().max(line.picto.len() * 8) as u32;
            voices::Line::new(sp, &line.text, (self.type_ticks(chars) + 60) as i32)
        });
        self.said.extend(voice);
        if let Some(s) = &mut self.story {
            s.t = 0;
            if let Some(p) = panel
                && s.panel.as_ref().is_none_or(|(old, _)| *old != p)
            {
                s.panel = Some((p, 0));
            }
        }
        self.screen = Screen::Scene { music };
    }

    /// Ticks to type `chars` characters at the chosen text speed.
    fn type_ticks(&self, chars: u32) -> u32 {
        chars * 3 * self.settings.text_speed.hold_percent() as u32 / 200
    }

    /// Characters typed after `t` ticks.
    fn typed(&self, t: u32) -> usize {
        let hold = self.settings.text_speed.hold_percent().max(1) as u32;
        (t.min(TYPED) * 200 / (3 * hold)) as usize
    }

    /// Has the current line finished typing (or popping up its pictograms)?
    pub(super) fn line_done(&self) -> bool {
        let (Some(s), Some((_, line))) = (&self.story, self.scene_line()) else { return true };
        if line.picto.is_empty() {
            self.typed(s.t) >= line.text.chars().count()
        } else {
            s.t >= line.picto.len() as u32 * PICTO_TICKS
        }
    }

    /// Any joined player's press types out the line, then moves on; Esc or Start skips.
    pub(super) fn scene_frame(&mut self, inp: &FrameInput, steps: u32) {
        let Some(s) = &mut self.story else {
            self.screen = Screen::Play;
            return;
        };
        s.t = s.t.saturating_add(steps);
        if let Some((_, t)) = &mut s.panel {
            *t = t.saturating_add(steps);
        }
        let (t, replay) = (s.t, s.replay);
        if inp.pause || inp.devices.iter().any(|(_, st)| st.start) {
            self.sounds.push(Sfx::Blip);
            return self.end_story();
        }
        // A replay from the title menu answers to whoever drives the menu.
        let menu = replay || self.players.list.is_empty();
        let press = if menu { self.menu_keys(inp).ok } else { self.card_key(inp) };
        if !press || t < LINE_MIN_TICKS {
            return;
        }
        if !self.line_done() {
            if let Some(s) = &mut self.story {
                s.t = TYPED;
            }
            return;
        }
        self.sounds.push(Sfx::Blip);
        self.next_line();
    }

    /// Which scene is up, which line, and whether it has finished typing, for online guests.
    pub(super) fn story_at(&self) -> Option<(String, usize, bool)> {
        let (scene, _) = self.scene_line()?;
        let s = self.story.as_ref()?;
        Some((scene.id.clone(), s.line, s.t >= TYPED))
    }

    /// Follow the host's story.
    pub(super) fn mirror_story(&mut self, id: &str, line: usize, typed: bool) {
        let Some(i) = self.scenes.scenes.iter().position(|s| s.id == id) else { return };
        let same_scene = self.story.as_ref().is_some_and(|s| s.queue.first() == Some(&i));
        if !same_scene {
            self.story = Some(Story { queue: vec![i], line, t: 0, panel: None, after: After::Card, replay: true });
            self.begin_line();
        } else if let Some(s) = &mut self.story
            && s.line != line
        {
            s.line = line;
            self.begin_line();
        }
        if typed && let Some(s) = &mut self.story {
            s.t = s.t.max(TYPED);
        }
    }

    /// Let the line type itself out without listening to anybody.
    pub(super) fn tick_story(&mut self, steps: u32) {
        let Some(s) = &mut self.story else { return };
        s.t = s.t.saturating_add(steps);
        if let Some((_, t)) = &mut s.panel {
            *t = t.saturating_add(steps);
        }
    }

    fn next_line(&mut self) {
        let Some(s) = &mut self.story else { return };
        s.line += 1;
        let done = self.scenes.scenes.get(s.queue[0]).is_none_or(|sc| s.line >= sc.lines.len());
        if done {
            let id = s.queue.remove(0);
            s.line = 0;
            s.panel = None;
            self.mark_seen(&[id]);
            if self.story.as_ref().is_some_and(|s| s.queue.is_empty()) {
                return self.end_story();
            }
        }
        self.begin_line();
    }

    fn mark_seen(&mut self, ids: &[usize]) {
        if self.story.as_ref().is_none_or(|s| s.replay) {
            return;
        }
        let mut changed = false;
        for &i in ids {
            if let Some(sc) = self.scenes.scenes.get(i) {
                changed |= self.progress.scenes.insert(sc.id.clone());
            }
        }
        if changed {
            self.autosave();
        }
    }

    /// Skip whatever's left (it counts as seen) and carry on.
    fn end_story(&mut self) {
        let left = self.story.as_ref().map(|s| s.queue.clone()).unwrap_or_default();
        self.mark_seen(&left);
        let after = self.story.take().map_or(After::Card, |s| s.after);
        match after {
            After::Card => self.show_card(),
            After::Credits => self.screen = Screen::Credits { t: 0 },
            After::Scenes(sel) => self.screen = Screen::SceneList { sel },
        }
        self.players.mask_all();
    }

    /// After the finale's clear, in a save slot: the ending (once per slot), then the
    /// credits. Returns false elsewhere, so the plain end screen shows.
    pub(super) fn play_ending(&mut self) -> bool {
        if self.slot.is_none()
            || !self.progress.cleared.contains(&self.def.key)
            || self.progress.missing_silver(&self.rooms).is_some()
            || self.room_codes().get(self.room_idx).copied().flatten() != Some(scenes::FINALE)
        {
            return false;
        }
        let queue: Vec<usize> = self
            .scenes
            .ending()
            .into_iter()
            .filter(|&i| !self.progress.scenes.contains(&self.scenes.scenes[i].id))
            .collect();
        if !self.start_story(queue, After::Credits, false) {
            self.screen = Screen::Credits { t: 0 };
        }
        true
    }

    /// The credits roll: Esc or Start skips; once it has rolled, any press goes to the title.
    pub(super) fn credits_frame(&mut self, inp: &FrameInput, t: u32, steps: u32) {
        let t = t.saturating_add(steps);
        self.screen = Screen::Credits { t };
        let k = self.menu_keys(inp);
        let skip = inp.pause || k.back || inp.devices.iter().any(|(_, st)| st.start);
        let done = t >= story::credits_len(&self.scenes.credits);
        if skip || (done && (k.ok || self.card_key(inp))) {
            self.sounds.push(Sfx::Blip);
            self.load_room(0);
            self.return_to_title();
        }
    }

    pub(super) fn draw_credits(&self, c: &mut Canvas, t: u32) {
        let device = self.prompt_device();
        story::credits(c, &self.view.art, &self.scenes.credits, t, device);
    }

    /// The scene playing and its line, for tests.
    #[cfg(test)]
    pub(super) fn scene_at(&self) -> Option<(String, usize)> {
        let s = self.story.as_ref()?;
        Some((self.scenes.scenes.get(*s.queue.first()?)?.id.clone(), s.line))
    }

    pub(super) fn draw_scene(&self, c: &mut Canvas) {
        let art = &self.view.art;
        let (Some(s), Some((_, line))) = (&self.story, self.scene_line()) else { return };
        match &s.panel {
            Some((name, t)) => story::panel(c, art, name, *t),
            None => {
                self.view.draw_world(c, &self.def, &self.world, &self.hud());
                c.fill_rect_a(0, 0, c.w as i32, c.h as i32, art.color("bg_deep"), 150);
            }
        }
        let cast = self.scenes.cast(&line.who);
        let device = self.prompt_device();
        let d = Dialog {
            name: cast.map_or("", |c| c.name.as_str()),
            portrait: cast.map_or("", |c| c.portrait.as_str()),
            text: &line.text,
            pictos: &line.picto,
            shown: self.typed(s.t),
            t: s.t,
            device,
        };
        story::dialog(c, art, self.frame, &d);
    }
}
