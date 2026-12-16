//! Game flow: screens, room loading, fixed-step sim driving, watch/record, hot reload.
//! Bevy-free so it can be tested and driven headlessly.

use std::path::{Path, PathBuf};

use whey_art::{Art, Canvas};
use whey_sfx::Sfx;
use whey_sim::heroes::ANDEAD;
use whey_sim::world::Charge;
use whey_sim::{Buttons, Recorder, RoomDef, TickInput, World};
use whey_view::{Hud, View, ui};

use crate::hotreload::Watcher;
use crate::players::{Device, DeviceState, Players};
use crate::sfx::sfx_for;

/// All timers count 60 Hz ticks.
const CLEARED_TICKS: u32 = 180;
const CLEARED_MIN_TICKS: u32 = 30;
const FAIL_TICKS: u32 = 60;
pub const RESET_HOLD_TICKS: u32 = 36;
const TOAST_TICKS: u32 = 180;
const ERROR_TOAST_TICKS: u32 = 480;
const POLL_TICKS: u32 = 30;
const HERO_NAMES: [&str; 4] = ["URUK", "ANDEAD", "FELYNA", "OTTO"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Title,
    Play,
    Pause { hints: usize },
    Cleared { t: u32 },
    End,
}

/// One frame of input: per-device state plus the global keys.
#[derive(Clone, Debug, Default)]
pub struct FrameInput {
    pub devices: Vec<(Device, DeviceState)>,
    /// Enter.
    pub enter: bool,
    /// Esc.
    pub pause: bool,
    /// Backspace held.
    pub reset_held: bool,
    /// F9.
    pub record: bool,
    /// F10.
    pub watch: bool,
    /// PageUp = -1, PageDown = 1.
    pub room_delta: i32,
    /// H (pause screen hint).
    pub hint: bool,
    /// Any key or pad button went down.
    pub any_key: bool,
}

impl FrameInput {
    fn any_pressed(&self, b: Buttons) -> bool {
        self.devices.iter().any(|(_, s)| s.pressed.any(b))
    }

    fn any_swap(&self) -> bool {
        self.devices.iter().any(|(_, s)| s.swap != 0)
    }
}

struct Watch {
    inputs: Vec<TickInput>,
    pos: usize,
}

pub struct Game {
    pub assets: PathBuf,
    rooms: Vec<PathBuf>,
    room_idx: usize,
    room_path: PathBuf,
    pub def: RoomDef,
    pub world: World,
    pub view: View,
    pub players: Players,
    pub screen: Screen,
    /// Sounds triggered this frame; the shell drains them.
    pub sounds: Vec<Sfx>,
    /// UI animation clock in ticks.
    pub frame: u32,
    /// Where F9 recordings go.
    pub record_dir: PathBuf,
    watch: Option<Watch>,
    recording: bool,
    recorder: Option<Recorder>,
    toast: Option<(String, u32)>,
    reset_hold: u32,
    reset_armed: bool,
    fail_t: u32,
    since_start: u32,
    charging: bool,
    watcher: Watcher,
    poll_t: u32,
}

/// Find a room by number (`2` matches `02_rerack`, else the 2nd file), file key, or part of the key.
pub fn find_room(rooms: &[PathBuf], q: &str) -> Option<usize> {
    let stems: Vec<String> =
        rooms.iter().map(|p| p.file_stem().and_then(|s| s.to_str()).unwrap_or("").to_lowercase()).collect();
    let q = q.trim().to_lowercase();
    if let Ok(n) = q.parse::<usize>() {
        let by_prefix = stems.iter().position(|s| s.split('_').next().and_then(|p| p.parse::<usize>().ok()) == Some(n));
        return by_prefix.or_else(|| (1..=rooms.len()).contains(&n).then(|| n - 1));
    }
    stems.iter().position(|s| *s == q).or_else(|| stems.iter().position(|s| s.contains(&q)))
}

fn clip(s: &str, n: usize) -> String {
    let flat = s.replace('\n', " ");
    if flat.chars().count() <= n {
        return flat;
    }
    let mut out: String = flat.chars().take(n - 3).collect();
    out.push_str("...");
    out
}

impl Game {
    pub fn new(assets: &Path, art: Art, room: Option<&str>) -> Result<Game, String> {
        let rooms = whey_sim::room_files(assets);
        if rooms.is_empty() {
            return Err(format!("no rooms in {}", assets.join("rooms").display()));
        }
        let room_idx = match room {
            Some(q) => find_room(&rooms, q).ok_or_else(|| format!("no room matches {q:?}"))?,
            None => 0,
        };
        let room_path = rooms[room_idx].clone();
        let def = RoomDef::load(&room_path).map_err(|e| e.to_string())?;
        Ok(Game {
            assets: assets.to_path_buf(),
            world: World::new(&def),
            watcher: Watcher::new(assets, &room_path),
            rooms,
            room_idx,
            room_path,
            def,
            view: View::new(art),
            players: Players::default(),
            screen: Screen::Title,
            sounds: Vec::new(),
            frame: 0,
            record_dir: PathBuf::from("recordings"),
            watch: None,
            recording: false,
            recorder: None,
            toast: None,
            reset_hold: 0,
            reset_armed: true,
            fail_t: 0,
            since_start: 0,
            charging: false,
            poll_t: 0,
        })
    }

    pub fn watching(&self) -> bool {
        self.watch.is_some()
    }

    pub fn toast(&mut self, s: impl Into<String>) {
        self.toast = Some((clip(&s.into(), 100), TOAST_TICKS));
    }

    fn toast_err(&mut self, s: impl Into<String>) {
        let s = s.into();
        eprintln!("golds-gains: {s}");
        self.toast = Some((clip(&s, 100), ERROR_TOAST_TICKS));
    }

    /// Skip the title: join `d` (if nobody has) and start playing.
    pub fn start_playing(&mut self, d: Device) {
        if self.players.list.is_empty() {
            self.players.join(d, &DeviceState::default());
        }
        self.screen = Screen::Play;
        self.reset_room();
    }

    /// Fresh world for the current room; players keep their heroes.
    pub fn reset_room(&mut self) {
        self.save_recording();
        self.world = World::new(&self.def);
        self.view.reset();
        self.fail_t = 0;
        self.since_start = 0;
        self.charging = false;
        if self.recording {
            self.recorder = Some(Recorder::new(&self.def.key));
        }
    }

    fn load_room(&mut self, idx: usize) -> bool {
        self.rooms = whey_sim::room_files(&self.assets);
        let Some(path) = self.rooms.get(idx).cloned() else {
            return false;
        };
        match RoomDef::load(&path) {
            Ok(def) => {
                self.save_recording();
                self.def = def;
                self.room_idx = idx;
                self.watcher.set_room(&path);
                self.room_path = path;
                self.watch = None;
                self.reset_room();
                true
            }
            Err(e) => {
                self.toast_err(e.to_string());
                false
            }
        }
    }

    fn change_room(&mut self, delta: i32) {
        let n = self.rooms.len().max(1) as i32;
        let idx = (self.room_idx as i32 + delta).rem_euclid(n) as usize;
        if self.load_room(idx) {
            self.toast(format!("ROOM {}: {}", idx + 1, self.def.name));
            self.sounds.push(Sfx::Blip);
        }
    }

    fn next_room(&mut self) {
        self.rooms = whey_sim::room_files(&self.assets);
        if self.room_idx + 1 < self.rooms.len() && self.load_room(self.room_idx + 1) {
            self.screen = Screen::Play;
        } else {
            self.save_recording();
            self.screen = Screen::End;
        }
        self.players.mask_all();
    }

    pub fn start_watch(&mut self) {
        let path = self.assets.join("solutions").join(format!("{}.script", self.def.key));
        let src = match std::fs::read_to_string(&path) {
            Ok(s) => s,
            Err(_) => return self.toast_err(format!("NO SOLUTION FOR {}", self.def.key)),
        };
        let (inputs, _, res) = whey_sim::script::run(&self.def, &src);
        if let Err(e) = res {
            self.toast_err(e.to_string());
        }
        if inputs.is_empty() {
            return;
        }
        self.stop_recording();
        self.watch = Some(Watch { inputs, pos: 0 });
        self.screen = Screen::Play;
        self.reset_room();
    }

    fn stop_watch(&mut self) {
        self.watch = None;
        self.players.mask_all();
        self.reset_room();
        self.toast("STOPPED WATCHING");
    }

    fn toggle_record(&mut self) {
        if self.recording {
            self.stop_recording();
            return;
        }
        if self.watch.take().is_some() {
            self.players.mask_all();
        }
        self.recording = true;
        self.reset_room();
        self.toast("RECORDING - F9 TO STOP");
    }

    fn stop_recording(&mut self) {
        self.recording = false;
        if !self.save_recording() {
            self.recorder = None;
        }
    }

    /// Write the current attempt (if any ticks were recorded). Returns true if a file was written.
    fn save_recording(&mut self) -> bool {
        let Some(rec) = self.recorder.take() else {
            return false;
        };
        if rec.ticks() == 0 {
            return false;
        }
        let replay = rec.finish(&self.world);
        let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        let dir = self.record_dir.clone();
        let mut path = dir.join(format!("{}-{secs}.replay", replay.room));
        let mut n = 2;
        while path.exists() {
            path = dir.join(format!("{}-{secs}-{n}.replay", replay.room));
            n += 1;
        }
        let res = std::fs::create_dir_all(&dir).and_then(|_| std::fs::write(&path, replay.to_text()));
        match res {
            Ok(()) => {
                self.toast(format!("SAVED {}", path.display()));
                true
            }
            Err(e) => {
                self.toast_err(format!("{}: {e}", path.display()));
                false
            }
        }
    }

    pub fn hud(&self) -> Hud {
        let players = match &self.watch {
            Some(wt) => {
                let cur = wt.inputs.get(wt.pos.saturating_sub(1)).or(wt.inputs.first());
                let mut p = [None; 4];
                for (h, slot) in p.iter_mut().enumerate() {
                    if cur.is_some_and(|i| i[h].is_some()) {
                        *slot = Some(0);
                    }
                }
                p
            }
            None => self.players.hud(),
        };
        let status = if self.watching() {
            "WATCHING SOLUTION - ANY KEY TO STOP".to_string()
        } else if let Some(r) = &self.recorder {
            let s = r.ticks() / 60;
            format!("REC {}:{:02} - F9 TO STOP", s / 60, s % 60)
        } else {
            String::new()
        };
        Hud {
            players,
            reset_hold: (self.reset_hold * 255 / RESET_HOLD_TICKS).min(255) as u8,
            status,
            room_no: self.room_idx,
            room_count: self.rooms.len(),
            since_start: self.since_start,
            toast: self.toast.as_ref().map(|t| t.0.clone()),
        }
    }

    /// Advance one real frame: `steps` is how many 60 Hz ticks elapsed.
    pub fn frame(&mut self, inp: &FrameInput, steps: u32) {
        self.frame = self.frame.wrapping_add(steps);
        if let Some((_, ttl)) = &mut self.toast {
            *ttl = ttl.saturating_sub(steps);
            if *ttl == 0 {
                self.toast = None;
            }
        }
        let present: Vec<Device> = inp.devices.iter().map(|d| d.0).collect();
        self.players.retain_devices(&present);
        for (d, st) in &inp.devices {
            self.players.update(*d, st);
        }
        match self.screen {
            Screen::Title => self.title_frame(inp),
            Screen::Play => self.play_frame(inp, steps),
            Screen::Pause { hints } => self.pause_frame(inp, hints),
            Screen::Cleared { t } => self.cleared_frame(inp, t + steps),
            Screen::End => self.end_frame(inp),
        }
        self.poll_t += steps;
        if self.poll_t >= POLL_TICKS {
            self.poll_t = 0;
            self.poll_files();
        }
    }

    fn join(&mut self, d: Device, st: &DeviceState) {
        match self.players.join(d, st) {
            Some(p) => {
                let hero = HERO_NAMES[self.players.list[p].hero];
                self.toast(format!("P{} ({}) JOINS AS {hero}", p + 1, d.label()));
                self.sounds.push(Sfx::Join);
            }
            None => self.toast("ALL FOUR HEROES ARE TAKEN"),
        }
    }

    fn title_frame(&mut self, inp: &FrameInput) {
        if inp.watch {
            return self.start_watch();
        }
        if inp.room_delta != 0 {
            self.change_room(inp.room_delta);
        }
        let mut start = inp.enter;
        for (d, st) in &inp.devices {
            if self.players.find(*d).is_none() {
                if st.any_pressed {
                    self.join(*d, st);
                    start |= st.start;
                }
            } else if st.pressed.has(Buttons::JUMP) || st.start {
                start = true;
            }
        }
        if start {
            self.sounds.push(Sfx::Blip);
            self.start_playing(Device::KeysA);
            self.players.mask_all();
        }
    }

    /// F9 / F10 / PgUp / PgDn. Returns true if one of them took this frame.
    fn globals(&mut self, inp: &FrameInput) -> bool {
        if inp.watch {
            if self.watch.is_some() {
                self.stop_watch();
            } else {
                self.start_watch();
            }
        } else if inp.record {
            self.toggle_record();
        } else if inp.room_delta != 0 {
            self.change_room(inp.room_delta);
        } else {
            return false;
        }
        self.screen = Screen::Play;
        self.players.mask_all();
        true
    }

    fn play_frame(&mut self, inp: &FrameInput, steps: u32) {
        if self.globals(inp) {
        } else if self.watch.is_some() {
            if inp.any_key {
                self.stop_watch();
            }
        } else {
            let pad_start = inp.devices.iter().any(|(d, s)| s.start && self.players.find(*d).is_some());
            if inp.pause || pad_start {
                self.screen = Screen::Pause { hints: 0 };
                self.sounds.push(Sfx::Blip);
                return;
            }
            for (d, st) in &inp.devices {
                let player = self.players.find(*d);
                if player.is_none() && st.any_pressed {
                    self.join(*d, st);
                } else if let Some(p) = player
                    && st.swap != 0
                    && self.players.swap(p, st.swap)
                {
                    self.sounds.push(Sfx::Swap);
                }
            }
        }
        self.reset_hold_frame(inp, steps);
        for _ in 0..steps {
            if self.screen != Screen::Play {
                break;
            }
            self.step_once();
        }
        self.since_start = self.since_start.saturating_add(steps);
    }

    fn reset_hold_frame(&mut self, inp: &FrameInput, steps: u32) {
        let held = inp.reset_held || inp.devices.iter().any(|(_, s)| s.reset_held);
        if !held {
            self.reset_hold = 0;
            self.reset_armed = true;
            return;
        }
        if !self.reset_armed {
            return;
        }
        self.reset_hold += steps;
        if self.reset_hold >= RESET_HOLD_TICKS {
            self.reset_hold = 0;
            self.reset_armed = false;
            if self.watch.take().is_some() {
                self.players.mask_all();
            }
            self.reset_room();
            self.sounds.push(Sfx::Reset);
        }
    }

    fn step_once(&mut self) {
        let input = match &mut self.watch {
            Some(wt) if wt.pos < wt.inputs.len() => {
                wt.pos += 1;
                wt.inputs[wt.pos - 1]
            }
            Some(_) => {
                self.watch = None;
                self.players.mask_all();
                self.toast("SOLUTION ENDED - YOUR TURN");
                self.players.input()
            }
            None => self.players.input(),
        };
        if let Some(r) = &mut self.recorder {
            r.push(&input);
        }
        self.world.step(&input);
        if let Some(r) = &mut self.recorder {
            r.after_step(&self.world);
        }
        self.view.after_step(&self.world);
        for e in &self.world.events {
            if let Some(s) = sfx_for(e, &self.world) {
                self.sounds.push(s);
            }
        }
        let charging = self.world.heroes[ANDEAD].charge == Charge::Charging;
        if charging && !self.charging {
            self.sounds.push(Sfx::Charge);
        }
        self.charging = charging;
        if self.world.cleared {
            self.save_recording();
            self.watch = None;
            self.screen = Screen::Cleared { t: 0 };
        } else if self.world.failed {
            self.fail_t += 1;
            if self.fail_t >= FAIL_TICKS {
                if self.watch.take().is_some() {
                    self.players.mask_all();
                }
                self.reset_room();
                self.sounds.push(Sfx::Reset);
            }
        }
    }

    fn pause_frame(&mut self, inp: &FrameInput, hints: usize) {
        if self.globals(inp) {
            return;
        }
        let pad_start = inp.devices.iter().any(|(_, s)| s.start);
        if inp.pause || pad_start || inp.any_pressed(Buttons::JUMP) {
            self.screen = Screen::Play;
        } else if inp.any_pressed(Buttons::ATTACK) {
            self.screen = Screen::Play;
            self.reset_room();
            self.sounds.push(Sfx::Reset);
        } else if inp.any_swap() {
            self.next_room();
        } else if inp.hint || inp.any_pressed(Buttons::INTERACT | Buttons::UP | Buttons::DOWN) {
            if hints < self.def.hints.len() {
                self.screen = Screen::Pause { hints: hints + 1 };
                self.sounds.push(Sfx::Blip);
            }
            return;
        } else {
            return;
        }
        self.sounds.push(Sfx::Blip);
        self.players.mask_all();
    }

    fn cleared_frame(&mut self, inp: &FrameInput, t: u32) {
        if self.globals(inp) {
            return;
        }
        let skip = t >= CLEARED_MIN_TICKS && (inp.enter || inp.any_pressed(Buttons::JUMP | Buttons::INTERACT));
        if t >= CLEARED_TICKS || skip {
            self.next_room();
        } else {
            self.screen = Screen::Cleared { t };
        }
    }

    fn end_frame(&mut self, inp: &FrameInput) {
        if inp.enter || inp.devices.iter().any(|(_, s)| s.any_pressed) {
            self.load_room(0);
            self.screen = Screen::Title;
            self.sounds.push(Sfx::Blip);
            self.players.mask_all();
        }
    }

    fn poll_files(&mut self) {
        self.rooms = whey_sim::room_files(&self.assets);
        if let Some(i) = self.rooms.iter().position(|p| *p == self.room_path) {
            self.room_idx = i;
        }
        let changes = self.watcher.poll(&self.assets, &self.room_path);
        if changes.room && self.room_path.exists() {
            match RoomDef::load(&self.room_path) {
                Ok(def) => {
                    self.def = def;
                    if self.watch.take().is_some() {
                        self.players.mask_all();
                    }
                    self.reset_room();
                    self.toast("ROOM RELOADED");
                }
                Err(e) => self.toast_err(e.to_string()),
            }
        }
        if changes.art {
            match Art::load(&self.assets) {
                Ok(art) => {
                    self.view.art = art;
                    self.toast("ART RELOADED");
                }
                Err(e) => self.toast_err(e.to_string()),
            }
        }
    }

    pub fn draw(&self, c: &mut Canvas) {
        let art = &self.view.art;
        let hud = self.hud();
        match self.screen {
            Screen::Title => {
                ui::title(c, art, self.frame, &self.players.slots());
                draw_toast(c, art, &hud);
            }
            Screen::Play => self.view.draw_room(c, &self.def, &self.world, &hud),
            Screen::Pause { hints } => {
                self.view.draw_room(c, &self.def, &self.world, &hud);
                ui::pause(c, art, &self.def, hints);
            }
            Screen::Cleared { .. } => {
                self.view.draw_room(c, &self.def, &self.world, &hud);
                ui::cleared(c, art, &self.def, self.world.tick, self.frame);
            }
            Screen::End => {
                self.view.draw_room(c, &self.def, &self.world, &Hud { toast: None, ..hud.clone() });
                ui::the_end(c, art, self.frame);
                draw_toast(c, art, &hud);
            }
        }
    }
}

/// `draw_room` shows toasts itself; the title and end screens need this.
fn draw_toast(c: &mut Canvas, art: &Art, hud: &Hud) {
    let Some(t) = &hud.toast else { return };
    let ink = art.color("ink");
    let tw = whey_art::canvas::text_width(t);
    c.fill_rect_a(320 - tw / 2 - 3, 40, tw + 6, 11, ink, 220);
    c.text(320 - tw / 2, 42, t, art.color("cream"));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game(room: Option<&str>) -> Game {
        let assets = whey_sim::assets_dir();
        let art = Art::load(&assets).expect("art");
        let mut g = Game::new(&assets, art, room).expect("game");
        g.record_dir = std::env::current_exe().unwrap().with_file_name("gg-test-recordings");
        g
    }

    fn press(d: Device, b: Buttons) -> FrameInput {
        let st = DeviceState { held: b, pressed: b, any_pressed: true, ..Default::default() };
        FrameInput { devices: vec![(d, st)], any_key: true, ..Default::default() }
    }

    fn idle() -> FrameInput {
        FrameInput { devices: vec![(Device::KeysA, DeviceState::default())], ..Default::default() }
    }

    #[test]
    fn finds_rooms_by_number_key_or_name() {
        let rooms: Vec<PathBuf> =
            ["01_workshop.ron", "02_rerack.ron", "07_spa.ron"].iter().map(PathBuf::from).collect();
        assert_eq!(find_room(&rooms, "2"), Some(1));
        assert_eq!(find_room(&rooms, "7"), Some(2), "number prefix beats position");
        assert_eq!(find_room(&rooms, "3"), Some(2), "falls back to position");
        assert_eq!(find_room(&rooms, "02_rerack"), Some(1));
        assert_eq!(find_room(&rooms, "Work"), Some(0));
        assert_eq!(find_room(&rooms, "9"), None);
        assert_eq!(find_room(&rooms, "pool"), None);
    }

    #[test]
    fn title_join_then_jump_starts() {
        let mut g = game(None);
        g.frame(&press(Device::Pad(0), Buttons::A1), 1);
        assert_eq!(g.screen, Screen::Title, "joining press doesn't start");
        assert_eq!(g.players.hud()[0], Some(0));
        let mut inp = press(Device::Pad(0), Buttons::JUMP);
        inp.devices.push((Device::KeysA, DeviceState::default()));
        g.frame(&inp, 1);
        assert_eq!(g.screen, Screen::Play);
    }

    #[test]
    fn reset_keeps_claims() {
        let mut g = game(Some("1"));
        g.start_playing(Device::KeysA);
        g.frame(&press(Device::KeysB, Buttons::JUMP), 1);
        let swap = DeviceState { swap: 1, any_pressed: true, ..Default::default() };
        g.frame(&FrameInput { devices: vec![(Device::KeysB, swap)], ..Default::default() }, 1);
        assert_eq!(g.players.hud(), [Some(0), None, Some(1), None]);
        for _ in 0..RESET_HOLD_TICKS {
            g.frame(&FrameInput { reset_held: true, ..idle() }, 1);
        }
        assert_eq!(g.world.tick, 1, "room was reset");
        g.frame(&idle(), 1);
        let claimed: Vec<bool> = g.world.heroes.iter().map(|h| h.claimed).collect();
        assert_eq!(claimed, vec![true, false, true, false]);
    }

    #[test]
    fn pause_reveals_hints_and_resumes() {
        let mut g = game(Some("1"));
        g.start_playing(Device::KeysA);
        g.frame(&FrameInput { pause: true, ..idle() }, 1);
        assert_eq!(g.screen, Screen::Pause { hints: 0 });
        let tick = g.world.tick;
        g.frame(&press(Device::KeysA, Buttons::INTERACT), 1);
        let want = 1.min(g.def.hints.len());
        assert_eq!(g.screen, Screen::Pause { hints: want });
        assert_eq!(g.world.tick, tick, "paused");
        g.frame(&FrameInput { pause: true, ..idle() }, 1);
        assert_eq!(g.screen, Screen::Play);
    }

    #[test]
    fn watching_the_solution_clears_the_room() {
        let mut g = game(Some("01_workshop"));
        g.start_watch();
        assert!(g.watching());
        for _ in 0..20_000 {
            g.frame(&FrameInput::default(), 1);
            if g.screen != Screen::Play {
                break;
            }
        }
        assert_eq!(g.screen, Screen::Cleared { t: 0 });
        assert!(g.sounds.contains(&Sfx::Clear));
    }

    #[test]
    fn any_key_stops_watching() {
        let mut g = game(Some("1"));
        g.start_watch();
        g.frame(&FrameInput::default(), 3);
        g.frame(&press(Device::KeysA, Buttons::LEFT), 1);
        assert!(!g.watching());
        assert_eq!(g.world.tick, 1);
    }

    #[test]
    fn recording_writes_a_replay_that_verifies() {
        let mut g = game(Some("1"));
        let _ = std::fs::remove_dir_all(&g.record_dir);
        g.start_playing(Device::KeysA);
        g.frame(&FrameInput { record: true, ..idle() }, 1);
        for _ in 0..30 {
            g.frame(&press(Device::KeysA, Buttons::RIGHT), 1);
        }
        g.frame(&FrameInput { record: true, ..idle() }, 1);
        let files: Vec<PathBuf> = std::fs::read_dir(&g.record_dir).unwrap().flatten().map(|e| e.path()).collect();
        assert_eq!(files.len(), 1);
        let r = whey_sim::Replay::parse(&std::fs::read_to_string(&files[0]).unwrap()).unwrap();
        assert_eq!(r.room, g.def.key);
        assert!(r.ticks >= 30);
        let (verdict, _) = whey_sim::replay::verify(&g.def, &r);
        assert!(verdict.hash_ok && verdict.diverged_at.is_none(), "{verdict:?}");
    }

    #[test]
    fn draws_every_screen() {
        let mut g = game(Some("1"));
        let mut c = Canvas::new(whey_view::W, whey_view::H);
        for s in [Screen::Title, Screen::Play, Screen::Pause { hints: 1 }, Screen::Cleared { t: 0 }, Screen::End] {
            g.screen = s;
            g.draw(&mut c);
        }
    }
}
