//! Game flow: screens, room loading, fixed-step sim driving, watch/record, hot reload.
//! Bevy-free so it can be tested and driven headlessly.

use std::path::{Path, PathBuf};

use whey_art::{Art, Canvas};
use whey_sfx::Sfx;
use whey_sim::barks::{BarkStart, Barker, Barks};
use whey_sim::chorus::Chorus;
use whey_sim::heroes::ANDEAD;
use whey_sim::world::Charge;
use whey_sim::{Buttons, Recorder, RoomDef, TickInput, World};
use whey_view::glyph::DeviceKind;
use whey_view::{CARD_OUT_TICKS, Card, Hud, View, help, ui};

pub use self::menus::Origin;
#[cfg(test)]
pub use self::menus::{MENU_ITEMS, MenuItem, OPTION_ITEMS, OptionItem};
use crate::hotreload::Watcher;
use crate::players::{Device, DeviceState, Players};
use crate::saves::{SLOTS, Save, Slot};
use crate::scenes::Scenes;
use crate::settings::Settings;
use crate::sfx::sfx_for;

mod menus;
pub mod online;
mod story;

/// All timers count 60 Hz ticks.
const CLEARED_TICKS: u32 = 180;
const CLEARED_MIN_TICKS: u32 = 30;
pub const RESET_HOLD_TICKS: u32 = 36;
const TOAST_TICKS: u32 = 180;
const ERROR_TOAST_TICKS: u32 = 480;
const POLL_TICKS: u32 = 30;
/// The room's title card stays up at least this long, then until a player presses something.
pub const CARD_MIN_TICKS: u32 = 180;

/// What the pause screen is showing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PauseView {
    Menu,
    Help,
    Players,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PauseItem {
    Resume,
    Help,
    Hint,
    Restart,
    Skip,
    Players,
    Options,
    Title,
    Quit,
}

pub const PAUSE_ITEMS: [PauseItem; 9] = [
    PauseItem::Resume,
    PauseItem::Help,
    PauseItem::Hint,
    PauseItem::Restart,
    PauseItem::Skip,
    PauseItem::Players,
    PauseItem::Options,
    PauseItem::Title,
    PauseItem::Quit,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    /// The title menu; `sel` indexes [`MENU_ITEMS`].
    Menu {
        sel: usize,
    },
    /// The help pages, opened from the title menu.
    MenuHelp,
    /// Pick a save slot to load (`load`) or start a new game in. `confirm` is the cursor of
    /// the "overwrite this slot?" prompt while it's up.
    Slots {
        sel: usize,
        load: bool,
        confirm: Option<usize>,
    },
    /// Pick one of the rooms the slot has reached.
    RoomSelect {
        sel: usize,
    },
    /// Replay one of the story scenes the slot has seen.
    SceneList {
        sel: usize,
    },
    /// `sel` indexes [`OPTION_ITEMS`].
    Options {
        sel: usize,
        from: Origin,
    },
    /// Rebind one device's controls. `sel` indexes its binds, then RESET and BACK;
    /// `capture` is waiting for the new key.
    Remap {
        device: DeviceKind,
        sel: usize,
        capture: bool,
        from: Origin,
    },
    /// The join lobby, or the help pages opened from it.
    Title {
        help: bool,
    },
    /// The room's title card, up for `t` ticks. The room waits behind it.
    Card {
        t: u32,
    },
    Play,
    /// `sel` indexes [`PAUSE_ITEMS`]; `hints` is how many of the room's hints are revealed.
    Pause {
        sel: usize,
        view: PauseView,
        hints: usize,
    },
    Cleared {
        t: u32,
    },
    /// Uruk and Andead are both down: restart (`sel` 0) or cancel (1).
    RestDay {
        sel: usize,
    },
    End,
    /// A story scene's dialog (see [`story`]); `music` is the scene's own track, if it has one.
    Scene {
        music: Option<&'static str>,
    },
    /// The credits roll after the ending, `t` ticks in.
    Credits {
        t: u32,
    },
    /// Typing in a friend's room code.
    JoinCode,
    /// Looking for the host, for the first time or after losing them.
    Connecting,
}

impl Screen {
    pub const TITLE: Screen = Screen::Title { help: false };

    fn pause(view: PauseView) -> Screen {
        Screen::Pause { sel: 0, view, hints: 0 }
    }
}

/// Menu navigation merged over every device for one frame.
#[derive(Clone, Copy, Debug, Default)]
struct MenuKeys {
    up: bool,
    down: bool,
    left: bool,
    right: bool,
    ok: bool,
    back: bool,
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
    /// F1 (pause screen hint; H belongs to keyboard C).
    pub hint: bool,
    /// Any key or pad button went down.
    pub any_key: bool,
    /// Keys that went down this frame, by name (`KeyA`), for rebinding.
    pub raw_keys: Vec<String>,
    /// Pad buttons that went down this frame, by name (`South`), for rebinding.
    pub raw_pads: Vec<(Device, String)>,
    /// Some key or button is still held.
    pub any_held: bool,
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
    /// Barks started this frame, the hook for hero voices (grunts, babble); the shell drains them.
    pub voices: Vec<BarkStart>,
    barks: Barks,
    /// Who has said what about the room's objects. Cosmetic: it only reads the world.
    barker: Barker,
    /// One voice per crowd of enemies. Cosmetic too.
    pub chorus: Chorus,
    /// UI animation clock in ticks.
    pub frame: u32,
    /// Where F9 recordings go.
    pub record_dir: PathBuf,
    watch: Option<Watch>,
    recording: bool,
    recorder: Option<Recorder>,
    pub toast: Option<(String, u32)>,
    reset_hold: u32,
    reset_armed: bool,
    /// Ticks since the title card was dismissed, for its slide-out.
    card_out: u32,
    charging: bool,
    watcher: Watcher,
    poll_t: u32,
    /// Each device's buttons held last frame, so stick pushes count as menu presses.
    prev_held: Vec<(Device, Buttons)>,
    /// This frame's menu presses per device (`pressed` plus new stick directions).
    nav: Vec<(Device, Buttons)>,
    /// Button glyphs for menus: the device that last used one.
    pub menu_device: DeviceKind,
    pub settings: Settings,
    settings_path: Option<PathBuf>,
    /// Set by the pause menu's QUIT GAME; the shell exits.
    pub quit: bool,
    /// The rest-day prompt was cancelled; it stays away until someone gets up again.
    rest_day_dismissed: bool,
    /// Where save slots live (next to the settings file); `None` keeps them in memory.
    save_dir: Option<PathBuf>,
    /// Every slot, as last read or written.
    pub slots: [Slot; SLOTS],
    /// The slot being played. `--room` and the tests can play without one.
    pub slot: Option<usize>,
    /// The progress being played (written to `slot` after every clear).
    pub progress: Save,
    /// Each room's display name, for the slot and room-select screens.
    room_names: Vec<String>,
    /// Bumped whenever the bindings change, so the shell rebuilds its key maps.
    pub controls_gen: u32,
    /// Keycap labels for remapped controls.
    keycaps: Vec<(DeviceKind, whey_view::glyph::Act, String)>,
    /// Menus ignore input until every key is let go (after rebinding a key that's still down).
    input_lock: bool,
    scenes: Scenes,
    /// The scene playing, if any.
    story: Option<story::Story>,
    /// Scene lines started this frame, for their voices; the shell drains them.
    pub said: Vec<crate::voices::Line>,
    /// The online game we're hosting or in, if any.
    online: Option<Box<online::Online>>,
    /// A connection saying goodbye.
    closing: Option<online::Closing>,
    /// The room code typed so far.
    pub code_entry: String,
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
        let barks = Barks::load(assets)?;
        let scenes = Scenes::load(assets)?;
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
            screen: Screen::Menu { sel: 0 },
            sounds: Vec::new(),
            voices: Vec::new(),
            barks,
            barker: Barker::new(),
            chorus: Chorus::default(),
            frame: 0,
            record_dir: PathBuf::from("recordings"),
            watch: None,
            recording: false,
            recorder: None,
            toast: None,
            reset_hold: 0,
            reset_armed: true,
            card_out: CARD_OUT_TICKS,
            charging: false,
            poll_t: 0,
            prev_held: Vec::new(),
            nav: Vec::new(),
            menu_device: DeviceKind::KeysA,
            settings: Settings::default(),
            settings_path: None,
            quit: false,
            rest_day_dismissed: false,
            save_dir: None,
            slots: std::array::from_fn(|_| Slot::Empty),
            slot: None,
            progress: Save::default(),
            room_names: Vec::new(),
            controls_gen: 0,
            keycaps: Vec::new(),
            input_lock: false,
            scenes,
            story: None,
            said: Vec::new(),
            online: None,
            closing: None,
            code_entry: String::new(),
        })
        .map(|mut g| {
            g.refresh_slots();
            g.screen = Screen::Menu { sel: g.menu_start() };
            g
        })
    }

    /// Load settings from `path` and save changes back there. Save slots live beside it.
    pub fn use_settings(&mut self, path: Option<PathBuf>) {
        self.settings = path.as_deref().map(Settings::load).unwrap_or_default();
        self.settings.help_page = self.settings.help_page.min(help::PAGES - 1);
        self.save_dir = path.as_deref().and_then(Path::parent).map(Path::to_path_buf);
        self.settings_path = path;
        self.settings_changed();
        self.controls_changed();
        self.refresh_slots();
        if let Screen::Menu { .. } = self.screen {
            self.screen = Screen::Menu { sel: self.menu_start() };
        }
    }

    fn save_settings(&mut self) {
        if let Some(path) = &self.settings_path
            && let Err(e) = self.settings.save(path)
        {
            eprintln!("golds-gains: can't save settings: {e}");
        }
    }

    fn turn_help_page(&mut self, dir: i32) {
        let n = help::PAGES as i32;
        self.settings.help_page = (self.settings.help_page as i32 + dir).rem_euclid(n) as usize;
        self.sounds.push(Sfx::Blip);
        self.save_settings();
    }

    pub fn watching(&self) -> bool {
        self.watch.is_some()
    }

    /// What a bark says, for its voice.
    pub fn bark_line(&self, b: BarkStart) -> Option<&str> {
        self.barks.line(b.hero, b.thing)
    }

    pub fn toast(&mut self, s: impl Into<String>) {
        self.toast = Some((clip(&s.into(), 100), TOAST_TICKS));
    }

    fn toast_err(&mut self, s: impl Into<String>) {
        let s = s.into();
        eprintln!("golds-gains: {s}");
        self.toast = Some((clip(&s, 100), ERROR_TOAST_TICKS));
    }

    /// Skip the title: join `d` (if nobody has) and start the room behind its title card.
    pub fn start_playing(&mut self, d: Device) {
        if self.players.list.is_empty() {
            self.players.join(d, &DeviceState::default());
        }
        self.reset_room();
        self.show_card();
    }

    /// Hold the room behind its title card until it's been read.
    fn show_card(&mut self) {
        self.screen = Screen::Card { t: 0 };
        self.card_out = CARD_OUT_TICKS;
        self.reset_hold = 0;
    }

    /// Fresh world for the current room; players keep their heroes, and heroes don't repeat what
    /// they've already said about the room.
    pub fn reset_room(&mut self) {
        self.save_recording();
        self.world = World::new(&self.def);
        self.view.reset();
        self.barker.hush();
        self.chorus = Chorus::default();
        self.card_out = CARD_OUT_TICKS;
        self.charging = false;
        self.rest_day_dismissed = false;
        if self.recording {
            self.recorder = Some(Recorder::new(&self.def.key));
        }
        self.new_round();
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
                self.barker.forget();
                self.reset_room();
                true
            }
            Err(e) => {
                self.toast_err(e.to_string());
                false
            }
        }
    }

    fn change_room(&mut self, delta: i32) -> bool {
        let n = self.rooms.len().max(1) as i32;
        let idx = (self.room_idx as i32 + delta).rem_euclid(n) as usize;
        if !self.load_room(idx) {
            return false;
        }
        self.toast(format!("ROOM {}: {}", idx + 1, self.def.name));
        self.sounds.push(Sfx::Blip);
        true
    }

    fn next_room(&mut self) {
        self.rooms = whey_sim::room_files(&self.assets);
        let requested = self.room_idx + 1;
        let next = if self.slot.is_some() { self.campaign_room(&self.progress, requested) } else { requested };
        if requested < self.rooms.len() {
            if !self.load_room(next) {
                return;
            }
            self.show_card();
            self.play_room_scenes();
            if next != requested {
                self.toast(format!("MIL NEEDS FOUR SILVER. GET ONE IN ROOM {}", next + 1));
            }
        } else {
            self.save_recording();
            if !self.play_ending() {
                self.screen = Screen::End;
            }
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
            self.online_status().unwrap_or_default()
        };
        let own = self.own_hero();
        let mut devices = if self.watching() { [None; 4] } else { self.players.kinds() };
        let mut device = self.players.list.first().map(|p| p.device.kind());
        if self.online.is_some() {
            devices = std::array::from_fn(|h| (Some(h) == own).then_some(self.menu_device));
            device = Some(self.menu_device);
        }
        Hud {
            players,
            reset_hold: (self.reset_hold * 255 / RESET_HOLD_TICKS).min(255) as u8,
            status,
            banked_silver: self.banked_silver(),
            room_no: self.room_idx,
            room_count: self.rooms.len(),
            card: match self.showing() {
                Screen::Card { t } => Card::Up { t, ready: t >= CARD_MIN_TICKS },
                Screen::Play if self.card_out < CARD_OUT_TICKS => Card::Leaving { t: self.card_out },
                _ => Card::Hidden,
            },
            toast: self.toast.as_ref().map(|t| t.0.clone()),
            devices,
            device,
            own,
            barks: self.barker.showing(&self.world).into_iter().map(|(h, t)| (h, t.to_string())).collect(),
            hushed: self.chorus.hushed(),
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
        self.finish_closing(steps);
        if self.online.is_some() {
            return self.online_frame(inp, steps);
        }
        let present: Vec<Device> = inp.devices.iter().map(|d| d.0).collect();
        self.players.retain_devices(&present);
        for (d, st) in &inp.devices {
            self.players.update(*d, st);
        }
        self.read_nav(inp);
        match self.screen {
            Screen::Menu { sel } => self.menu_frame(inp, sel),
            Screen::MenuHelp => self.menu_help_frame(inp),
            Screen::Slots { sel, load, confirm } => self.slots_frame(inp, sel, load, confirm),
            Screen::RoomSelect { sel } => self.room_select_frame(inp, sel),
            Screen::SceneList { sel } => self.scene_list_frame(inp, sel),
            Screen::Options { sel, from } => self.options_frame(inp, sel, from),
            Screen::Remap { device, sel, capture, from } => self.remap_frame(inp, device, sel, capture, from),
            Screen::Title { help } => self.title_frame(inp, help),
            Screen::Card { t } => self.card_frame(inp, t.saturating_add(steps)),
            Screen::Play => self.play_frame(inp, steps),
            Screen::Pause { sel, view, hints } => self.pause_frame(inp, sel, view, hints),
            Screen::Cleared { t } => self.cleared_frame(inp, t + steps),
            Screen::RestDay { sel } => self.rest_day_frame(inp, sel),
            Screen::End => self.end_frame(inp),
            Screen::Scene { .. } => self.scene_frame(inp, steps),
            Screen::Credits { t } => self.credits_frame(inp, t, steps),
            Screen::JoinCode => self.join_code_frame(inp),
            Screen::Connecting => self.back_to_menu(),
        }
        self.prev_held = inp.devices.iter().map(|(d, st)| (*d, st.held)).collect();
        self.poll_t += steps;
        if self.poll_t >= POLL_TICKS {
            self.poll_t = 0;
            self.poll_files();
        }
    }

    /// Work out this frame's menu presses and which device's glyphs menus should show.
    fn read_nav(&mut self, inp: &FrameInput) {
        self.nav.clear();
        for (d, st) in &inp.devices {
            let before = self.prev_held.iter().find(|p| p.0 == *d).map(|p| p.1).unwrap_or(Buttons::NONE);
            let b = Buttons(st.pressed.0 | (st.held.0 & !before.0));
            self.nav.push((*d, b));
            if !matches!(d, Device::Online(_)) && (!b.is_empty() || st.start || st.swap != 0) {
                self.menu_device = d.kind();
            }
        }
        if inp.pause || inp.enter {
            self.menu_device = self.keyboard_kind();
        }
    }

    /// Glyphs for the shared keyboard keys (Esc, Enter): the first keyboard player's half.
    fn keyboard_kind(&self) -> DeviceKind {
        self.players.list.iter().map(|p| p.device.kind()).find(|k| *k != DeviceKind::Pad).unwrap_or(DeviceKind::KeysA)
    }

    fn nav_of(&self, d: Device) -> Buttons {
        self.nav.iter().find(|p| p.0 == d).map(|p| p.1).unwrap_or(Buttons::NONE)
    }

    fn menu_keys(&self, inp: &FrameInput) -> MenuKeys {
        let any = |b: Buttons| self.nav.iter().any(|p| p.1.any(b));
        MenuKeys {
            up: any(Buttons::UP),
            down: any(Buttons::DOWN),
            left: any(Buttons::LEFT),
            right: any(Buttons::RIGHT),
            ok: inp.enter || any(Buttons::JUMP),
            back: inp.pause || inp.devices.iter().any(|(_, s)| s.start) || any(Buttons::INTERACT),
        }
    }

    /// Page through help. Returns true when the reader backs out.
    fn help_keys(&mut self, inp: &FrameInput) -> bool {
        let k = self.menu_keys(inp);
        if k.left != k.right {
            self.turn_help_page(if k.left { -1 } else { 1 });
        }
        let attack = self.nav.iter().any(|p| p.1.has(Buttons::ATTACK));
        k.back || k.ok || attack
    }

    fn join(&mut self, d: Device, st: &DeviceState) -> bool {
        if self.players.join(d, st).is_some() {
            self.sounds.push(Sfx::Join);
            true
        } else {
            self.toast("ALL FOUR HEROES ARE TAKEN");
            false
        }
    }

    /// The join lobby: Jump joins, Attack leaves, Left/Right picks a hero, Up/Down picks the
    /// room, Interact opens help, and Jump again (or Enter/Start) starts.
    fn title_frame(&mut self, inp: &FrameInput, help: bool) {
        if help {
            if self.help_keys(inp) {
                self.screen = Screen::TITLE;
                self.sounds.push(Sfx::Blip);
                self.players.mask_all();
            }
            return;
        }
        if inp.watch {
            return self.start_watch();
        }
        let nobody = self.players.list.is_empty();
        if inp.pause || (nobody && self.nav.iter().any(|p| p.1.has(Buttons::INTERACT))) {
            return self.back_to_menu();
        }
        let mut room_delta = 0;
        let mut start = false;
        for (d, st) in &inp.devices {
            let nav = self.nav_of(*d);
            let Some(p) = self.players.find(*d) else {
                if nav.has(Buttons::JUMP) || st.start {
                    let joined = self.join(*d, st);
                    start |= joined && st.start;
                }
                continue;
            };
            if nav.has(Buttons::JUMP) || st.start {
                start = true;
            } else if nav.has(Buttons::ATTACK) {
                self.players.leave(p);
                self.sounds.push(Sfx::Blip);
            } else if nav.has(Buttons::INTERACT) {
                self.screen = Screen::Title { help: true };
                self.sounds.push(Sfx::Blip);
                return;
            } else if nav.any(Buttons::LEFT | Buttons::RIGHT) || st.swap != 0 {
                let dir = if nav.has(Buttons::LEFT) || st.swap < 0 { -1 } else { 1 };
                if self.players.swap(p, dir) {
                    self.sounds.push(Sfx::Swap);
                }
            } else if nav.has(Buttons::UP) {
                room_delta = -1;
            } else if nav.has(Buttons::DOWN) {
                room_delta = 1;
            }
        }
        if inp.room_delta != 0 {
            self.change_room(inp.room_delta);
        } else if room_delta != 0 {
            self.pick_reached_room(room_delta);
        }
        if inp.enter {
            if self.players.list.is_empty() {
                self.join(Device::KeysA, &DeviceState::default());
            }
            start = true;
        }
        if start && !self.players.list.is_empty() {
            self.sounds.push(Sfx::Blip);
            self.start_playing(Device::KeysA);
            self.play_room_scenes();
            self.players.mask_all();
        }
    }

    /// F9 / F10 / PgUp / PgDn. Returns true if one of them took this frame. A title card stays
    /// up (or comes up for a new room) unless a solution starts playing.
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
            if self.change_room(inp.room_delta) {
                self.show_card();
            }
        } else {
            return false;
        }
        if self.watching() || !matches!(self.screen, Screen::Card { .. }) {
            self.screen = Screen::Play;
        }
        self.players.mask_all();
        true
    }

    /// The room's title card. Nothing moves behind it; once it's been up
    /// [`CARD_MIN_TICKS`], any joined player's key or button (or Enter) starts the room.
    fn card_frame(&mut self, inp: &FrameInput, t: u32) {
        if self.globals(inp) {
            return;
        }
        if self.players.list.is_empty() {
            self.screen = Screen::pause(PauseView::Players);
            self.toast("NOBODY'S PLAYING - PRESS JUMP TO JOIN");
            return;
        }
        if inp.pause || inp.devices.iter().any(|(_, s)| s.start) {
            self.screen = Screen::pause(PauseView::Menu);
            self.sounds.push(Sfx::Blip);
            return;
        }
        if t >= CARD_MIN_TICKS && self.card_key(inp) {
            self.screen = Screen::Play;
            self.card_out = 0;
            self.sounds.push(Sfx::Blip);
            self.players.mask_everything();
        } else {
            self.screen = Screen::Card { t };
        }
    }

    /// A joined player pressed something. Keyboard keys outside the game's bindings count
    /// too (as long as someone plays on the keyboard), but a pad nobody joined with doesn't.
    fn card_key(&self, inp: &FrameInput) -> bool {
        let joined_press =
            inp.devices.iter().any(|(d, s)| self.players.find(*d).is_some() && (s.any_pressed || s.swap != 0));
        let on_keyboard = self.players.list.iter().any(|p| !matches!(p.device, Device::Pad(_)));
        let pad_press = inp.devices.iter().any(|(d, s)| matches!(d, Device::Pad(_)) && s.any_pressed);
        inp.enter || joined_press || (on_keyboard && inp.any_key && !pad_press)
    }

    fn play_frame(&mut self, inp: &FrameInput, steps: u32) {
        if self.globals(inp) {
        } else if self.watch.is_some() {
            if inp.any_key {
                self.stop_watch();
            }
        } else {
            if self.players.list.is_empty() {
                self.screen = Screen::pause(PauseView::Players);
                self.toast("NOBODY'S PLAYING - PRESS JUMP TO JOIN");
                return;
            }
            if inp.pause || inp.devices.iter().any(|(_, s)| s.start) {
                self.screen = Screen::pause(PauseView::Menu);
                self.sounds.push(Sfx::Blip);
                return;
            }
            for (d, st) in &inp.devices {
                if let Some(p) = self.players.find(*d)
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
        self.card_out = self.card_out.saturating_add(steps);
    }

    fn reset_hold_frame(&mut self, inp: &FrameInput, steps: u32) {
        // Backspace is everyone's; a pad's Select or keyboard C/D's own key only counts once
        // that device has joined, so a stray key from an empty layout can't wipe the room.
        let own = inp.devices.iter().any(|(d, s)| s.reset_held && self.players.find(*d).is_some());
        let held = inp.reset_held || own;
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
            if self.online.is_some() {
                return self.ask(online::Ask::Restart);
            }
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
        self.show_step();
        if self.world.cleared {
            self.save_recording();
            let watched = self.watch.take().is_some();
            self.record_clear(watched);
            self.screen = Screen::Cleared { t: 0 };
            return;
        }
        if !self.world.rest_day() {
            self.rest_day_dismissed = false;
        } else if !self.rest_day_dismissed && self.watch.is_none() {
            self.screen = Screen::RestDay { sel: 0 };
            self.sounds.push(Sfx::Blip);
        }
    }

    /// Effects, barks and sounds for the tick the world just took.
    fn show_step(&mut self) {
        self.view.after_step(&self.world);
        self.voices.extend(self.barker.update(&self.world, &self.barks));
        self.chorus.update(&self.world);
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
    }

    /// "Rest day? Restart room": Restart resets, Cancel leaves everything as it lies.
    fn rest_day_frame(&mut self, inp: &FrameInput, sel: usize) {
        if self.globals(inp) {
            return;
        }
        let k = self.menu_keys(inp);
        let n = ui::REST_DAY_ITEMS.len();
        if k.back {
            return self.dismiss_rest_day();
        }
        if k.up != k.down {
            let sel = if k.up { (sel + n - 1) % n } else { (sel + 1) % n };
            self.screen = Screen::RestDay { sel };
            self.sounds.push(Sfx::Blip);
            return;
        }
        if !k.ok {
            return;
        }
        if sel == 0 {
            self.screen = Screen::Play;
            self.reset_room();
            self.sounds.push(Sfx::Reset);
            self.players.mask_all();
        } else {
            self.dismiss_rest_day();
        }
    }

    fn dismiss_rest_day(&mut self) {
        self.rest_day_dismissed = true;
        self.resume();
    }

    pub fn pause_label(&self, item: PauseItem, hints: usize) -> String {
        let n = self.def.hints.len();
        match item {
            PauseItem::Resume => "RESUME".into(),
            PauseItem::Help => "HELP & CONTROLS".into(),
            PauseItem::Hint if n == 0 => "NO HINTS HERE".into(),
            PauseItem::Hint if hints >= n => "NO MORE HINTS".into(),
            PauseItem::Hint => format!("SHOW HINT {} OF {n}", hints + 1),
            PauseItem::Restart => "RESTART ROOM".into(),
            PauseItem::Skip => "SKIP ROOM".into(),
            PauseItem::Players if self.online.is_some() => format!("ROOM CODE {}", self.online_code()),
            PauseItem::Title if self.online.is_some() => "LEAVE THE ONLINE GAME".into(),
            PauseItem::Players => "PLAYERS".into(),
            PauseItem::Options => "OPTIONS".into(),
            PauseItem::Title => "RETURN TO TITLE".into(),
            PauseItem::Quit => "QUIT GAME".into(),
        }
    }

    fn resume(&mut self) {
        self.screen = Screen::Play;
        self.sounds.push(Sfx::Blip);
        self.players.mask_all();
    }

    fn pause_frame(&mut self, inp: &FrameInput, sel: usize, view: PauseView, hints: usize) {
        if self.globals(inp) {
            return;
        }
        match view {
            PauseView::Menu => self.pause_menu_frame(inp, sel, hints),
            PauseView::Help => {
                if self.help_keys(inp) {
                    self.screen = Screen::Pause { sel, view: PauseView::Menu, hints };
                    self.sounds.push(Sfx::Blip);
                }
            }
            PauseView::Players if self.online.is_some() => {
                let k = self.menu_keys(inp);
                if k.back || k.ok {
                    self.screen = Screen::Pause { sel, view: PauseView::Menu, hints };
                    self.sounds.push(Sfx::Blip);
                }
            }
            PauseView::Players => self.players_frame(inp, sel, hints),
        }
    }

    fn pause_menu_frame(&mut self, inp: &FrameInput, sel: usize, hints: usize) {
        let k = self.menu_keys(inp);
        let n = PAUSE_ITEMS.len();
        let reveal = |g: &mut Game, hints: usize| {
            if hints < g.def.hints.len() {
                g.sounds.push(Sfx::Blip);
                hints + 1
            } else {
                hints
            }
        };
        if k.back {
            return self.resume();
        }
        if inp.hint {
            let hints = reveal(self, hints);
            self.screen = Screen::Pause { sel, view: PauseView::Menu, hints };
            return;
        }
        if k.up != k.down {
            let sel = if k.up { (sel + n - 1) % n } else { (sel + 1) % n };
            self.screen = Screen::Pause { sel, view: PauseView::Menu, hints };
            self.sounds.push(Sfx::Blip);
            return;
        }
        if !k.ok {
            return;
        }
        let at = |view| Screen::Pause { sel, view, hints };
        let item = PAUSE_ITEMS[sel.min(n - 1)];
        if self.online.is_some() && self.online_pause_item(item) {
            return;
        }
        match item {
            PauseItem::Resume => self.resume(),
            PauseItem::Help => {
                self.screen = at(PauseView::Help);
                self.sounds.push(Sfx::Blip);
            }
            PauseItem::Hint => {
                let hints = reveal(self, hints);
                self.screen = Screen::Pause { sel, view: PauseView::Menu, hints };
            }
            PauseItem::Restart => {
                self.screen = Screen::Play;
                if self.watch.take().is_some() {
                    self.toast("STOPPED WATCHING");
                }
                self.reset_room();
                self.sounds.push(Sfx::Reset);
                self.players.mask_all();
            }
            PauseItem::Skip => {
                self.sounds.push(Sfx::Blip);
                self.record_skip();
                self.next_room();
            }
            PauseItem::Players => {
                self.screen = at(PauseView::Players);
                self.sounds.push(Sfx::Blip);
            }
            PauseItem::Options => {
                self.screen = Screen::Options { sel: 0, from: Origin::Pause { sel, hints } };
                self.sounds.push(Sfx::Blip);
            }
            PauseItem::Title => self.return_to_title(),
            PauseItem::Quit => self.quit = true,
        }
    }

    /// Mid-game join / drop out / change hero.
    fn players_frame(&mut self, inp: &FrameInput, sel: usize, hints: usize) {
        for (d, st) in &inp.devices {
            let nav = self.nav_of(*d);
            match self.players.find(*d) {
                None => {
                    if nav.has(Buttons::JUMP) || st.start {
                        self.join(*d, st);
                        return;
                    }
                }
                Some(p) if nav.has(Buttons::ATTACK) => {
                    if self.players.list.len() > 1 {
                        self.players.leave(p);
                        self.sounds.push(Sfx::Blip);
                    } else {
                        self.toast("THE LAST PLAYER CAN'T DROP OUT");
                    }
                    return;
                }
                Some(p) if nav.any(Buttons::LEFT | Buttons::RIGHT) || st.swap != 0 => {
                    let dir = if nav.has(Buttons::LEFT) || st.swap < 0 { -1 } else { 1 };
                    if self.players.swap(p, dir) {
                        self.sounds.push(Sfx::Swap);
                    }
                }
                Some(_) => {}
            }
        }
        let k = self.menu_keys(inp);
        if (k.back || k.ok) && !self.players.list.is_empty() {
            self.screen = Screen::Pause { sel, view: PauseView::Menu, hints };
            self.sounds.push(Sfx::Blip);
        }
    }

    /// Back to the title menu with the same players and room, freshly reset.
    pub fn return_to_title(&mut self) {
        self.stop_recording();
        self.watch = None;
        self.reset_room();
        self.back_to_menu();
    }

    fn cleared_frame(&mut self, inp: &FrameInput, t: u32) {
        if self.globals(inp) {
            return;
        }
        let k = self.menu_keys(inp);
        let skip = t >= CLEARED_MIN_TICKS && (k.ok || k.back);
        // A reward card waits for a button: nobody should miss what they just learned.
        let key = &self.def.key;
        let card = !whey_sim::ability::rewards(key).is_empty() || whey_sim::ability::silver_reward(key);
        let auto = !card && t >= CLEARED_TICKS;
        if auto || skip {
            self.next_room();
        } else {
            self.screen = Screen::Cleared { t };
        }
    }

    fn end_frame(&mut self, inp: &FrameInput) {
        let k = self.menu_keys(inp);
        if k.ok || k.back {
            self.load_room(0);
            self.return_to_title();
        }
    }

    fn poll_files(&mut self) {
        if self.online.is_some() {
            return;
        }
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

    /// Draw the current screen, with keycaps showing the remapped controls.
    pub fn draw(&self, c: &mut Canvas) {
        whey_view::glyph::with_keycaps(&self.keycaps, || {
            if !self.draw_menus(c) {
                self.draw_screen(c);
            }
        });
    }

    fn draw_screen(&self, c: &mut Canvas) {
        let art = &self.view.art;
        let hud = self.hud();
        let md = self.menu_device;
        let slots = self.players.slots();
        match self.showing() {
            Screen::Title { help: false } if self.online.is_some() => self.draw_online_lobby(c, false),
            Screen::Pause { view: PauseView::Players, .. } if self.online.is_some() => self.draw_online_lobby(c, true),
            Screen::JoinCode | Screen::Connecting => self.draw_joining(c),
            Screen::Title { help: false } => {
                let lobby = ui::Lobby {
                    slots: &slots,
                    room_no: self.room_idx,
                    room_count: self.rooms.len(),
                    room_name: &self.def.name,
                };
                ui::title(c, art, self.frame, &lobby);
                draw_toast(c, art, &hud, 330);
            }
            Screen::Title { help: true } => ui::title_help(c, art, self.frame, self.settings.help_page, md),
            Screen::Card { .. } | Screen::Play => self.view.draw_room(c, &self.def, &self.drawn(), &hud),
            Screen::Pause { sel, view, hints } => {
                let quiet = Hud { toast: None, device: None, ..hud.clone() };
                self.view.draw_room(c, &self.def, &self.drawn(), &quiet);
                match view {
                    PauseView::Menu => {
                        let items: Vec<String> = PAUSE_ITEMS.iter().map(|&i| self.pause_label(i, hints)).collect();
                        let shown = &self.def.hints[..hints.min(self.def.hints.len())];
                        ui::pause(c, art, &self.def, &ui::PauseMenu { items: &items, sel, hints: shown, device: md });
                    }
                    PauseView::Help => ui::help_overlay(c, art, self.frame, self.settings.help_page, md, &self.world),
                    PauseView::Players => ui::players_menu(c, art, &slots, md),
                }
                draw_toast(c, art, &hud, 330);
            }
            Screen::RestDay { sel } => {
                self.view.draw_room(c, &self.def, &self.drawn(), &Hud { toast: None, device: None, ..hud.clone() });
                ui::rest_day(c, art, sel, md);
            }
            Screen::Cleared { .. } => {
                self.view.draw_room(c, &self.def, &self.drawn(), &Hud { device: None, ..hud.clone() });
                ui::cleared(c, art, &self.def, self.world.tick, self.frame, hud.device.unwrap_or(md));
            }
            Screen::End => {
                self.view.draw_room(c, &self.def, &self.drawn(), &Hud { toast: None, device: None, ..hud.clone() });
                ui::the_end(c, art, self.frame, hud.device.unwrap_or(md));
                draw_toast(c, art, &hud, 330);
            }
            Screen::Scene { .. } => self.draw_scene(c),
            Screen::Credits { t } => self.draw_credits(c, t),
            Screen::Menu { .. }
            | Screen::MenuHelp
            | Screen::Slots { .. }
            | Screen::RoomSelect { .. }
            | Screen::SceneList { .. }
            | Screen::Options { .. }
            | Screen::Remap { .. } => {}
        }
    }
}

/// `draw_room` shows toasts itself; menus that cover it draw them again lower down.
fn draw_toast(c: &mut Canvas, art: &Art, hud: &Hud, y: i32) {
    let Some(t) = &hud.toast else { return };
    let ink = art.color("ink");
    let tw = whey_art::canvas::text_width(t);
    c.fill_rect_a(320 - tw / 2 - 3, y - 2, tw + 6, 11, ink, 220);
    c.text(320 - tw / 2, y, t, art.color("cream"));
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

    /// A game in the join lobby, as if New game had been picked without a save folder.
    fn lobby() -> Game {
        let mut g = game(None);
        g.screen = Screen::TITLE;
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

    fn both_keyboards(a: DeviceState, b: DeviceState) -> FrameInput {
        FrameInput { devices: vec![(Device::KeysA, a), (Device::KeysB, b)], any_key: true, ..Default::default() }
    }

    fn tap(b: Buttons) -> DeviceState {
        DeviceState { held: b, pressed: b, any_pressed: true, ..Default::default() }
    }

    /// Press then release, so the next press of the same button is a fresh edge.
    fn click(g: &mut Game, inp: FrameInput) {
        g.frame(&inp, 1);
        g.frame(&idle(), 1);
    }

    fn in_menu(g: &Game) -> (usize, PauseView, usize) {
        match g.screen {
            Screen::Pause { sel, view, hints } => (sel, view, hints),
            s => panic!("not paused: {s:?}"),
        }
    }

    /// Move the pause cursor to `item` and confirm it.
    fn choose(g: &mut Game, item: PauseItem) {
        let want = PAUSE_ITEMS.iter().position(|&i| i == item).unwrap();
        while in_menu(g).0 != want {
            click(g, press(Device::KeysA, Buttons::DOWN));
        }
        click(g, press(Device::KeysA, Buttons::JUMP));
    }

    /// Sit through the room's title card, then press Enter to start the room.
    fn skip_card(g: &mut Game) {
        assert!(matches!(g.screen, Screen::Card { .. }), "no title card: {:?}", g.screen);
        for _ in 0..CARD_MIN_TICKS {
            g.frame(&idle(), 1);
        }
        click(g, FrameInput { enter: true, ..idle() });
        assert_eq!(g.screen, Screen::Play);
    }

    #[test]
    fn title_join_then_jump_starts() {
        let mut g = lobby();
        g.frame(&press(Device::Pad(0), Buttons::A1), 1);
        assert!(g.players.list.is_empty(), "only the join button joins");
        g.frame(&idle(), 1);
        g.frame(&press(Device::Pad(0), Buttons::JUMP), 1);
        assert_eq!(g.screen, Screen::TITLE, "joining press doesn't start");
        assert_eq!(g.players.hud()[0], Some(0));
        g.frame(&FrameInput { devices: vec![(Device::Pad(0), DeviceState::default())], ..Default::default() }, 1);
        let mut inp = press(Device::Pad(0), Buttons::JUMP);
        inp.devices.push((Device::KeysA, DeviceState::default()));
        g.frame(&inp, 1);
        assert_eq!(g.screen, Screen::Card { t: 0 }, "the room opens on its title card");
        assert_eq!(g.players.list.len(), 1, "keyboard A didn't sneak in");
    }

    #[test]
    fn stray_keys_never_join() {
        let mut g = lobby();
        for b in [Buttons::LEFT, Buttons::ATTACK, Buttons::A2, Buttons::A3] {
            click(&mut g, both_keyboards(DeviceState::default(), tap(b)));
        }
        assert!(g.players.list.is_empty());
        click(&mut g, FrameInput { enter: true, ..idle() });
        assert!(matches!(g.screen, Screen::Card { .. }), "Enter with nobody joined starts solo on keyboard A");
        assert_eq!(g.players.list.len(), 1);
        skip_card(&mut g);
        for b in [Buttons::JUMP, Buttons::RIGHT, Buttons::A1] {
            click(&mut g, both_keyboards(DeviceState::default(), tap(b)));
        }
        assert_eq!(g.players.list.len(), 1, "keyboard B can't join mid-room by accident");
    }

    #[test]
    fn lobby_join_leave_pick_hero_and_room() {
        let mut g = lobby();
        click(&mut g, press(Device::KeysA, Buttons::JUMP));
        click(&mut g, both_keyboards(DeviceState::default(), tap(Buttons::JUMP)));
        assert_eq!(g.players.hud(), [Some(0), Some(1), None, None]);
        click(&mut g, both_keyboards(DeviceState::default(), tap(Buttons::ATTACK)));
        assert_eq!(g.players.list.len(), 1, "keyboard B left");
        click(&mut g, press(Device::KeysA, Buttons::RIGHT));
        assert_eq!(g.players.list[0].hero, 1, "picked Andead");
        click(&mut g, press(Device::KeysA, Buttons::DOWN));
        assert_eq!(g.room_idx, 1, "next room");
        click(&mut g, press(Device::KeysA, Buttons::JUMP));
        assert!(matches!(g.screen, Screen::Card { .. }));
        assert_eq!(g.players.hud(), [None, Some(0), None, None]);
    }

    #[test]
    fn solo_player_swaps_through_all_four() {
        let mut g = game(Some("1"));
        g.start_playing(Device::KeysA);
        skip_card(&mut g);
        let mut seen = vec![g.players.list[0].hero];
        for _ in 0..4 {
            let swap = DeviceState { swap: 1, any_pressed: true, ..Default::default() };
            click(&mut g, FrameInput { devices: vec![(Device::KeysA, swap)], ..Default::default() });
            seen.push(g.players.list[0].hero);
        }
        assert_eq!(seen, vec![0, 1, 2, 3, 0]);
    }

    #[test]
    fn reset_keeps_claims() {
        let mut g = game(Some("1"));
        g.start_playing(Device::KeysA);
        skip_card(&mut g);
        g.players.join(Device::KeysB, &DeviceState::default());
        let swap = DeviceState { swap: 1, any_pressed: true, ..Default::default() };
        g.frame(
            &FrameInput {
                devices: vec![(Device::KeysA, DeviceState::default()), (Device::KeysB, swap)],
                ..Default::default()
            },
            1,
        );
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
    fn pause_menu_hints_restart_title_and_quit() {
        let mut g = game(Some("1"));
        g.start_playing(Device::KeysA);
        for _ in 0..10 {
            g.frame(&idle(), 1);
        }
        click(&mut g, FrameInput { pause: true, ..idle() });
        assert_eq!(in_menu(&g), (0, PauseView::Menu, 0));
        let tick = g.world.tick;
        choose(&mut g, PauseItem::Hint);
        assert_eq!(in_menu(&g).2, 1.min(g.def.hints.len()));
        assert_eq!(g.world.tick, tick, "paused");
        choose(&mut g, PauseItem::Restart);
        assert_eq!(g.screen, Screen::Play);
        assert!(g.world.tick <= 1, "restarted");
        click(&mut g, FrameInput { pause: true, ..idle() });
        choose(&mut g, PauseItem::Title);
        assert!(matches!(g.screen, Screen::Menu { .. }), "back to the title menu");
        assert_eq!(g.players.list.len(), 1, "players stay joined");
        // New game, slot 1, then Jump in the lobby starts.
        g.screen = Screen::Menu { sel: MENU_ITEMS.iter().position(|i| *i == MenuItem::NewGame).unwrap() };
        click(&mut g, press(Device::KeysA, Buttons::JUMP));
        click(&mut g, press(Device::KeysA, Buttons::JUMP));
        assert_eq!(g.screen, Screen::TITLE);
        click(&mut g, press(Device::KeysA, Buttons::JUMP));
        assert!(matches!(g.screen, Screen::Scene { .. }), "a new game opens on the intro");
        click(&mut g, FrameInput { pause: true, ..idle() });
        assert!(matches!(g.screen, Screen::Card { .. }), "Esc skips it");
        click(&mut g, FrameInput { pause: true, ..idle() });
        choose(&mut g, PauseItem::Quit);
        assert!(g.quit);
    }

    #[test]
    fn title_card_waits_a_minimum_then_for_a_joined_player() {
        use whey_sim::heroes::URUK;
        let mut g = game(Some("1"));
        g.start_playing(Device::KeysA);
        assert_eq!(g.screen, Screen::Card { t: 0 });
        for _ in 0..CARD_MIN_TICKS / 2 - 1 {
            click(&mut g, press(Device::KeysA, Buttons::JUMP));
        }
        assert_eq!(g.screen, Screen::Card { t: CARD_MIN_TICKS - 2 }, "too early: presses are ignored");
        g.frame(&idle(), 1);
        g.frame(&idle(), 1);
        assert_eq!(g.screen, Screen::Card { t: CARD_MIN_TICKS }, "then it waits for a press");
        g.frame(&press(Device::Pad(0), Buttons::JUMP), 1);
        assert!(matches!(g.screen, Screen::Card { .. }), "a pad nobody joined with doesn't count");
        assert_eq!(g.world.tick, 0, "nothing moves behind the card");
        assert_eq!(g.hud().card, Card::Up { t: CARD_MIN_TICKS + 1, ready: true });

        let (x, y) = (g.world.bodies[URUK].x, g.world.bodies[URUK].y);
        let jump_right = Buttons::JUMP | Buttons::RIGHT;
        g.frame(&press(Device::KeysA, jump_right), 1);
        assert_eq!(g.screen, Screen::Play);
        assert_eq!(g.hud().card, Card::Leaving { t: 0 });
        let hold = DeviceState { held: jump_right, ..Default::default() };
        for _ in 0..CARD_OUT_TICKS {
            g.frame(&FrameInput { devices: vec![(Device::KeysA, hold)], ..Default::default() }, 1);
        }
        assert_eq!(g.world.tick, CARD_OUT_TICKS);
        assert_eq!((g.world.bodies[URUK].x, g.world.bodies[URUK].y), (x, y), "the dismissing press is eaten");
        assert_eq!(g.hud().card, Card::Hidden, "and the card has slid away");
        g.frame(&idle(), 1);
        for _ in 0..10 {
            g.frame(&press(Device::KeysA, Buttons::RIGHT), 1);
        }
        assert!(g.world.bodies[URUK].x > x, "a fresh press walks");

        let mut g = game(Some("1"));
        g.start_playing(Device::KeysA);
        for _ in 0..CARD_MIN_TICKS {
            g.frame(&idle(), 1);
        }
        g.frame(&FrameInput { any_key: true, ..idle() }, 1);
        assert_eq!(g.screen, Screen::Play, "any key on a keyboard someone plays on");
    }

    #[test]
    fn new_rooms_open_on_their_card_but_restarts_and_watching_dont() {
        let mut g = game(Some("1"));
        g.start_playing(Device::KeysA);
        skip_card(&mut g);
        g.frame(&FrameInput { room_delta: 1, ..idle() }, 1);
        assert_eq!((g.room_idx, g.screen), (1, Screen::Card { t: 0 }), "PgDn");
        click(&mut g, FrameInput { pause: true, ..idle() });
        choose(&mut g, PauseItem::Skip);
        assert_eq!(g.room_idx, 2);
        skip_card(&mut g);
        click(&mut g, FrameInput { pause: true, ..idle() });
        choose(&mut g, PauseItem::Restart);
        assert_eq!(g.screen, Screen::Play);
        g.frame(&FrameInput { watch: true, ..idle() }, 1);
        assert!(g.watching());
        assert_eq!(g.screen, Screen::Play);
    }

    #[test]
    fn pause_menu_shows_the_rooms_title_and_subtitle() {
        let mut g = game(Some("1"));
        g.start_playing(Device::KeysA);
        click(&mut g, FrameInput { pause: true, ..idle() });
        assert_eq!(in_menu(&g).1, PauseView::Menu, "Esc opens the menu over the title card");
        let mut c = Canvas::new(whey_view::W, whey_view::H);
        let mut rows = |g: &Game, ys: std::ops::Range<usize>| {
            g.draw(&mut c);
            c.px[ys.start * c.w..ys.end * c.w].to_vec()
        };
        let (title_rows, subtitle_rows) = (36..48, 48..60);
        let full = (rows(&g, title_rows.clone()), rows(&g, subtitle_rows.clone()));
        let name = std::mem::take(&mut g.def.name);
        assert_ne!(rows(&g, title_rows.clone()), full.0, "title");
        assert_eq!(rows(&g, subtitle_rows.clone()), full.1);
        g.def.name = name;
        g.def.subtitle.clear();
        assert_eq!(rows(&g, title_rows), full.0);
        assert_ne!(rows(&g, subtitle_rows), full.1, "subtitle");
        click(&mut g, FrameInput { pause: true, ..idle() });
        assert_eq!(g.screen, Screen::Play, "resuming starts the room");
    }

    #[test]
    fn rest_day_prompt_when_uruk_and_andead_are_both_down() {
        use whey_sim::heroes::{ANDEAD, URUK, down};
        let mut g = game(Some("1"));
        g.start_playing(Device::KeysA);
        skip_card(&mut g);
        for _ in 0..10 {
            g.frame(&idle(), 1);
        }
        down(&mut g.world, URUK);
        g.frame(&idle(), 1);
        assert_eq!(g.screen, Screen::Play, "Andead can still haul him");
        down(&mut g.world, ANDEAD);
        g.frame(&idle(), 1);
        assert_eq!(g.screen, Screen::RestDay { sel: 0 });
        let tick = g.world.tick;
        click(&mut g, press(Device::KeysA, Buttons::DOWN));
        click(&mut g, press(Device::KeysA, Buttons::JUMP));
        assert_eq!(g.screen, Screen::Play, "cancel");
        for _ in 0..30 {
            g.frame(&idle(), 1);
        }
        assert!(g.world.tick > tick && g.world.rest_day(), "everything stays as it lies");
        assert_eq!(g.screen, Screen::Play, "and the prompt stays away");
        g.world.heroes[ANDEAD].downed = false;
        g.frame(&idle(), 1);
        down(&mut g.world, ANDEAD);
        g.frame(&idle(), 1);
        assert_eq!(g.screen, Screen::RestDay { sel: 0 }, "back once both are down again");
        click(&mut g, FrameInput { pause: true, ..idle() });
        assert_eq!(g.screen, Screen::Play, "Esc cancels too");
        g.world.heroes[URUK].downed = false;
        g.frame(&idle(), 1);
        down(&mut g.world, URUK);
        g.frame(&idle(), 1);
        click(&mut g, press(Device::KeysA, Buttons::JUMP));
        assert_eq!(g.screen, Screen::Play);
        assert!(g.world.tick <= 1 && !g.world.rest_day(), "restarted");
    }

    #[test]
    fn pause_resumes_on_escape_and_a_pad_stick_moves_the_cursor() {
        let mut g = game(Some("1"));
        g.start_playing(Device::Pad(0));
        let pad = |held: Buttons| FrameInput {
            devices: vec![(Device::Pad(0), DeviceState { held, ..Default::default() })],
            ..Default::default()
        };
        click(
            &mut g,
            FrameInput {
                devices: vec![(Device::Pad(0), DeviceState { start: true, ..Default::default() })],
                ..Default::default()
            },
        );
        assert_eq!(g.menu_device, DeviceKind::Pad);
        g.frame(&pad(Buttons::DOWN), 1);
        g.frame(&pad(Buttons::DOWN), 1);
        assert_eq!(in_menu(&g).0, 1, "a held stick moves once");
        g.frame(&FrameInput { pause: true, ..pad(Buttons::NONE) }, 1);
        assert_eq!(g.screen, Screen::Play);
    }

    #[test]
    fn players_menu_join_and_drop_out() {
        let mut g = game(Some("1"));
        g.start_playing(Device::KeysA);
        click(&mut g, FrameInput { pause: true, ..idle() });
        choose(&mut g, PauseItem::Players);
        assert_eq!(in_menu(&g).1, PauseView::Players);
        click(&mut g, press(Device::KeysA, Buttons::ATTACK));
        assert_eq!(g.players.list.len(), 1, "the last player can't drop out");
        click(&mut g, both_keyboards(DeviceState::default(), tap(Buttons::JUMP)));
        assert_eq!(g.players.list.len(), 2, "keyboard B joined");
        click(&mut g, press(Device::KeysA, Buttons::ATTACK));
        assert_eq!(g.players.list.len(), 1);
        assert_eq!(g.players.list[0].device, Device::KeysB);
        click(&mut g, FrameInput { pause: true, ..idle() });
        assert_eq!(in_menu(&g).1, PauseView::Menu);
    }

    #[test]
    fn losing_every_player_opens_the_players_menu() {
        let mut g = game(Some("1"));
        g.start_playing(Device::Pad(0));
        g.frame(&idle(), 1);
        assert_eq!(in_menu(&g).1, PauseView::Players, "pad unplugged");
        click(&mut g, press(Device::KeysA, Buttons::JUMP));
        click(&mut g, FrameInput { pause: true, ..idle() });
        click(&mut g, FrameInput { pause: true, ..idle() });
        assert_eq!(g.screen, Screen::Play);
    }

    #[test]
    fn help_page_is_remembered_across_restarts() {
        let dir = std::env::current_exe().unwrap().with_file_name("gg-test-help-page");
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("settings.ron");
        let mut g = lobby();
        g.use_settings(Some(path.clone()));
        click(&mut g, press(Device::KeysA, Buttons::JUMP));
        click(&mut g, press(Device::KeysA, Buttons::INTERACT));
        assert_eq!(g.screen, Screen::Title { help: true });
        click(&mut g, press(Device::KeysA, Buttons::RIGHT));
        click(&mut g, press(Device::KeysA, Buttons::RIGHT));
        assert_eq!(g.settings.help_page, 2);
        click(&mut g, press(Device::KeysA, Buttons::LEFT));
        click(&mut g, FrameInput { pause: true, ..idle() });
        assert_eq!(g.screen, Screen::TITLE);

        let mut g = game(Some("1"));
        g.use_settings(Some(path));
        assert_eq!(g.settings.help_page, 1, "loaded from disk");
        g.start_playing(Device::KeysA);
        click(&mut g, FrameInput { pause: true, ..idle() });
        choose(&mut g, PauseItem::Help);
        assert_eq!(in_menu(&g).1, PauseView::Help);
        click(&mut g, press(Device::KeysA, Buttons::LEFT));
        click(&mut g, press(Device::KeysA, Buttons::LEFT));
        assert_eq!(g.settings.help_page, help::PAGES - 1, "wraps around");
        click(&mut g, press(Device::KeysA, Buttons::INTERACT));
        assert_eq!(in_menu(&g).1, PauseView::Menu);
    }

    #[test]
    fn watching_the_solution_clears_the_room() {
        let mut g = game(Some("02_workshop"));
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
        skip_card(&mut g);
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

    /// Heroes talk about what's near them once per visit: a restart doesn't replay it, coming
    /// back to the room does.
    #[test]
    fn barks_once_per_visit() {
        use whey_sim::barks::Thing;
        use whey_sim::heroes::URUK;
        let mut g = game(Some("4"));
        g.start_playing(Device::KeysA);
        skip_card(&mut g);
        let bars = BarkStart { hero: URUK, thing: Thing::Bars };
        for _ in 0..30 {
            g.frame(&idle(), 1);
        }
        assert!(g.voices.contains(&bars), "{:?}", g.voices);
        assert!(g.hud().barks.iter().any(|(h, _)| *h == URUK));

        g.voices.clear();
        g.reset_room();
        assert!(g.hud().barks.is_empty());
        for _ in 0..300 {
            g.frame(&idle(), 1);
        }
        assert!(!g.voices.contains(&bars), "a restart doesn't replay lines: {:?}", g.voices);

        assert!(g.load_room(g.room_idx));
        for _ in 0..30 {
            g.frame(&idle(), 1);
        }
        assert!(g.voices.contains(&bars), "a new visit does: {:?}", g.voices);
    }

    /// A lobby playing save slot 1, with nobody joined yet.
    fn slot_lobby() -> Game {
        let mut g = lobby();
        g.slot = Some(0);
        g.progress = Save::default();
        g
    }

    /// Press `inp` (resting on `rest` in between) until the scene moves on. Returns the
    /// presses it took.
    fn next_line_with(g: &mut Game, inp: &FrameInput, rest: &FrameInput) -> usize {
        let at = g.scene_at();
        for n in 1..10 {
            for _ in 0..12 {
                g.frame(rest, 1);
            }
            g.frame(inp, 1);
            g.frame(rest, 1);
            if g.scene_at() != at {
                return n;
            }
        }
        panic!("stuck on {at:?}")
    }

    fn next_line(g: &mut Game, inp: &FrameInput) -> usize {
        next_line_with(g, inp, &idle())
    }

    #[test]
    fn the_intro_plays_once_per_slot_on_a_joined_players_presses() {
        let mut g = slot_lobby();
        let rest = FrameInput { devices: vec![(Device::Pad(0), DeviceState::default())], ..idle() };
        let pad = |b: Buttons| {
            let mut inp = press(Device::Pad(0), b);
            inp.devices.push((Device::KeysA, DeviceState::default()));
            inp
        };
        for _ in 0..2 {
            g.frame(&pad(Buttons::JUMP), 1);
            g.frame(&rest, 1);
        }
        assert_eq!(g.screen, Screen::Scene { music: Some("main_theme") });
        assert_eq!(g.scene_at(), Some(("intro".into(), 0)));
        // Only the joined pad moves it on: a keyboard nobody plays on doesn't.
        for _ in 0..200 {
            g.frame(&rest, 1);
        }
        let mut stray = press(Device::KeysB, Buttons::JUMP);
        stray.devices.push((Device::Pad(0), DeviceState::default()));
        g.frame(&stray, 1);
        g.frame(&rest, 1);
        assert_eq!(g.scene_at(), Some(("intro".into(), 0)));
        assert_eq!(next_line_with(&mut g, &pad(Buttons::A1), &rest), 1, "typed out already");
        assert_eq!(g.scene_at(), Some(("intro".into(), 1)));
        assert!(g.said.iter().any(|l| l.speaker == whey_sfx::voice::Speaker::Other), "the DM speaks up");
        assert_eq!(next_line_with(&mut g, &pad(Buttons::A1), &rest), 2, "one press types it out, the next moves on");
        while matches!(g.screen, Screen::Scene { .. }) {
            next_line_with(&mut g, &pad(Buttons::A1), &rest);
        }
        assert!(matches!(g.screen, Screen::Card { .. }), "then the room's card");
        assert!(g.progress.scenes.contains("intro"));
        assert!(g.slots[0].save().is_some_and(|s| s.scenes.contains("intro")), "saved with the slot");
        // Back to the title and in again: straight to the card.
        g.return_to_title();
        g.screen = Screen::TITLE;
        g.frame(&pad(Buttons::JUMP), 1);
        assert!(matches!(g.screen, Screen::Card { .. }), "seen already: {:?}", g.screen);
    }

    #[test]
    fn the_ending_plays_then_the_credits_roll_back_to_the_title() {
        let shots = std::env::var_os("GG_SHOTS").map(PathBuf::from);
        let shoot = |g: &Game, name: String| {
            let mut c = Canvas::new(whey_view::W, whey_view::H);
            g.draw(&mut c);
            if let Some(dir) = &shots {
                std::fs::create_dir_all(dir).unwrap();
                c.save_png(&dir.join(format!("{name}.png"))).unwrap();
            }
        };
        let enter = || FrameInput { enter: true, ..idle() };
        let mut g = slot_lobby();
        click(&mut g, enter());
        click(&mut g, FrameInput { pause: true, ..idle() });
        assert!(matches!(g.screen, Screen::Card { .. }));
        assert!(!g.play_ending(), "only after the finale");
        assert!(g.start_story(g.scenes.ending(), story::After::Credits, false));
        while let Some((id, line)) = g.scene_at() {
            for _ in 0..45 {
                g.frame(&idle(), 1);
            }
            shoot(&g, format!("scene-{id}-{line:02}"));
            next_line(&mut g, &enter());
        }
        assert!(matches!(g.screen, Screen::Credits { .. }), "{:?}", g.screen);
        assert!(g.progress.scenes.contains("ending"));
        assert_eq!(crate::music::cue(g.screen, &g.def), crate::music::CREDITS);
        click(&mut g, enter());
        assert!(matches!(g.screen, Screen::Credits { .. }), "Jump can't cut the roll short");
        let len = whey_view::story::credits_len(&g.scenes.credits);
        for _ in 0..len / 2 {
            g.frame(&idle(), 1);
        }
        shoot(&g, "credits-mid".into());
        for _ in 0..len {
            g.frame(&idle(), 1);
        }
        shoot(&g, "credits-end".into());
        click(&mut g, enter());
        assert!(matches!(g.screen, Screen::Menu { .. }), "{:?}", g.screen);
        // Esc skips the roll.
        g.screen = Screen::Credits { t: 0 };
        click(&mut g, FrameInput { pause: true, ..idle() });
        assert!(matches!(g.screen, Screen::Menu { .. }));
    }

    #[test]
    fn the_finale_needs_four_earned_cards_and_a_real_clear() {
        let mut g = slot_lobby();
        g.progress.reach(&g.rooms, 35);
        for i in [15, 26, 29, 34] {
            assert_eq!(g.campaign_room(&g.progress, 35), i);
            g.progress.clear(&g.rooms, i, 1);
        }
        assert_eq!(g.campaign_room(&g.progress, 35), 35);
        assert!(g.load_room(35));
        assert!(!g.play_ending(), "skipping MIL isn't a win");
        g.progress.clear(&g.rooms, 35, 0);
        assert!(g.play_ending());
        assert_eq!(g.scene_at().unwrap().0, "ending");
    }

    #[test]
    fn scenes_skip_on_esc_or_start_and_need_a_slot() {
        for skip in [
            FrameInput { pause: true, ..idle() },
            FrameInput { devices: vec![(Device::KeysA, DeviceState { start: true, ..Default::default() })], ..idle() },
        ] {
            let mut g = slot_lobby();
            click(&mut g, FrameInput { enter: true, ..idle() });
            assert!(matches!(g.screen, Screen::Scene { .. }));
            next_line(&mut g, &FrameInput { enter: true, ..idle() });
            click(&mut g, skip);
            assert!(matches!(g.screen, Screen::Card { .. }));
            assert!(g.progress.scenes.contains("intro"), "skipped counts as seen");
        }
        let mut g = lobby();
        click(&mut g, FrameInput { enter: true, ..idle() });
        assert!(matches!(g.screen, Screen::Card { .. }), "no slot, no scenes");
    }

    #[test]
    fn draws_story_scenes() {
        let shots = std::env::var_os("GG_SHOTS").map(PathBuf::from);
        let mut g = slot_lobby();
        let mut c = Canvas::new(whey_view::W, whey_view::H);
        click(&mut g, FrameInput { enter: true, ..idle() });
        let mut n = 0;
        while let Some((id, line)) = g.scene_at() {
            for _ in 0..45 {
                g.frame(&idle(), 1);
            }
            if !g.line_done() {
                click(&mut g, FrameInput { enter: true, ..idle() });
            }
            g.draw(&mut c);
            if let Some(dir) = &shots {
                std::fs::create_dir_all(dir).unwrap();
                c.save_png(&dir.join(format!("scene-{id}-{line:02}.png"))).unwrap();
            }
            click(&mut g, FrameInput { enter: true, ..idle() });
            n += 1;
            assert!(n < 100);
        }
        assert!(n >= 10);
        // Bosses get a line over their dimmed room.
        for id in ["boss_pb", "boss_1b1", "boss_1b2"] {
            let i = g.scenes.scenes.iter().position(|s| s.id == id).unwrap();
            let code = g.scenes.scenes[i].at.trim_start_matches("room:").to_string();
            let room = g.room_codes().iter().position(|c| *c == Some(code.as_str())).unwrap();
            assert!(g.load_room(room));
            assert!(g.start_story(vec![i], story::After::Card, true));
            for _ in 0..200 {
                g.frame(&idle(), 1);
            }
            assert_eq!(g.scene_at(), Some((id.to_string(), 0)));
            g.draw(&mut c);
            if let Some(dir) = &shots {
                c.save_png(&dir.join(format!("scene-{id}.png"))).unwrap();
            }
            // The room's sign and speech bubbles stay out of the dialog's way: what they say
            // doesn't change the picture.
            let (signs, speech) = (g.world.signs.clone(), g.world.speech.clone());
            for s in &mut g.world.signs {
                s.text = "A DIFFERENT SIGN".into();
            }
            for s in &mut g.world.speech {
                s.text = "SOMETHING ELSE".into();
            }
            let mut other = Canvas::new(whey_view::W, whey_view::H);
            g.draw(&mut other);
            assert!(c.px == other.px, "{id}: room bubbles show behind the dialog");
            (g.world.signs, g.world.speech) = (signs, speech);
        }
    }

    #[test]
    fn draws_every_screen() {
        // `GG_SHOTS=dir cargo test -p golds_gains draws_every_screen` saves each screen as a PNG.
        let shots = std::env::var_os("GG_SHOTS").map(PathBuf::from);
        let mut g = game(Some("1"));
        let mut c = Canvas::new(whey_view::W, whey_view::H);
        let mut shoot = |g: &Game, name: &str| {
            g.draw(&mut c);
            if let Some(dir) = &shots {
                std::fs::create_dir_all(dir).unwrap();
                c.save_png(&dir.join(format!("{name}.png"))).unwrap();
            }
        };
        g.screen = Screen::TITLE;
        shoot(&g, "title-empty");
        g.players.join(Device::KeysA, &DeviceState::default());
        shoot(&g, "title-solo");
        g.players.join(Device::Pad(0), &DeviceState::default());
        g.players.join(Device::KeysB, &DeviceState::default());
        shoot(&g, "title-three");
        g.players.leave(2);
        g.players.leave(1);
        for d in [Device::KeysB, Device::KeysC, Device::KeysD] {
            g.players.join(d, &DeviceState::default());
        }
        shoot(&g, "title-four-keyboards");
        g.players.list.truncate(1);
        for page in 0..help::PAGES {
            g.settings.help_page = page;
            g.screen = Screen::Title { help: true };
            shoot(&g, &format!("help-{page}"));
        }
        for (d, page) in [(DeviceKind::KeysC, 0), (DeviceKind::KeysD, 3)] {
            g.menu_device = d;
            g.settings.help_page = page;
            shoot(&g, &format!("help-{page}-{}", d.name().to_lowercase().replace(' ', "-")));
        }
        g.menu_device = DeviceKind::KeysA;
        g.start_playing(Device::KeysA);
        shoot(&g, "card-in");
        for _ in 0..CARD_MIN_TICKS + 20 {
            g.frame(&idle(), 1);
        }
        shoot(&g, "card");
        click(&mut g, FrameInput { enter: true, ..idle() });
        shoot(&g, "card-out");
        for _ in 0..240 {
            g.frame(&idle(), 1);
        }
        shoot(&g, "play");
        g.players.swap(0, 1);
        g.players.swap(0, 1);
        g.players.list[0].device = Device::Pad(0);
        shoot(&g, "play-pad-felyna");
        g.players.list[0].device = Device::KeysC;
        shoot(&g, "play-keyboard-c-felyna");
        g.players.list[0].device = Device::KeysD;
        shoot(&g, "play-keyboard-d-felyna");
        g.players.list[0].device = Device::KeysA;
        g.players.swap(0, -1);
        g.players.swap(0, -1);
        g.screen = Screen::Pause { sel: 3, view: PauseView::Menu, hints: 1 };
        shoot(&g, "pause");
        g.screen = Screen::pause(PauseView::Players);
        shoot(&g, "players");
        g.menu_device = DeviceKind::Pad;
        g.settings.help_page = 4;
        g.screen = Screen::pause(PauseView::Help);
        shoot(&g, "help-pad-otto");
        g.screen = Screen::RestDay { sel: 0 };
        shoot(&g, "rest-day");
        g.menu_device = DeviceKind::KeysA;
        g.screen = Screen::Play;
        whey_sim::heroes::down(&mut g.world, whey_sim::heroes::URUK);
        let u = g.world.bodies[whey_sim::heroes::URUK].x;
        g.world.bodies[whey_sim::heroes::ANDEAD].x = u + whey_sim::fixed::px(8);
        g.players.swap(0, 1);
        shoot(&g, "play-haul-prompt");
        g.players.swap(0, -1);
        g.screen = Screen::Cleared { t: 0 };
        shoot(&g, "cleared");
        g.screen = Screen::End;
        shoot(&g, "end");
    }

    /// A game whose settings and saves live in a fresh test folder.
    fn with_saves(name: &str) -> (Game, PathBuf) {
        let dir = std::env::current_exe().unwrap().with_file_name(name);
        let _ = std::fs::remove_dir_all(&dir);
        let mut g = game(None);
        g.use_settings(Some(dir.join("settings.ron")));
        (g, dir)
    }

    fn ok() -> FrameInput {
        FrameInput { enter: true, ..idle() }
    }

    fn back() -> FrameInput {
        FrameInput { pause: true, ..idle() }
    }

    fn down() -> FrameInput {
        press(Device::KeysA, Buttons::DOWN)
    }

    fn menu_at(item: MenuItem) -> Screen {
        Screen::Menu { sel: MENU_ITEMS.iter().position(|i| *i == item).unwrap() }
    }

    fn slot_on_disk(dir: &Path, n: usize) -> Save {
        crate::saves::load(dir, n).save().cloned().expect("a saved slot")
    }

    fn key_of(g: &Game, idx: usize) -> String {
        g.rooms[idx].file_stem().unwrap().to_string_lossy().into_owned()
    }

    /// New game writes the slot at once; clears and skips save as they happen; Continue picks
    /// up where the slot got to.
    #[test]
    fn slots_save_on_new_game_clears_and_skips() {
        let (mut g, dir) = with_saves("gg-test-slots-flow");
        assert_eq!(g.screen, menu_at(MenuItem::NewGame), "no saves yet");
        click(&mut g, ok());
        assert_eq!(g.screen, Screen::Slots { sel: 0, load: false, confirm: None });
        click(&mut g, down());
        click(&mut g, press(Device::KeysA, Buttons::JUMP));
        assert_eq!(g.screen, Screen::TITLE);
        assert_eq!(g.players.list[0].device, Device::KeysA, "Jump on the slot joins");
        assert_eq!((g.slot, g.room_idx), (Some(1), 0));
        assert_eq!(slot_on_disk(&dir, 1).furthest, key_of(&g, 0));
        assert_eq!(g.settings.last_slot, Some(1));

        // A real clear counts; Skip room and watching the solution only open the next room.
        g.record_clear(false);
        let s = slot_on_disk(&dir, 1);
        assert_eq!((s.reached(&g.rooms), s.cleared_count(&g.rooms)), (1, 1));
        assert!(g.load_room(1));
        g.start_playing(Device::KeysA);
        skip_card(&mut g);
        click(&mut g, back());
        choose(&mut g, PauseItem::Skip);
        assert_eq!(g.room_idx, 2);
        let s = slot_on_disk(&dir, 1);
        assert_eq!((s.reached(&g.rooms), s.cleared_count(&g.rooms)), (2, 1), "skipping doesn't clear");

        g.start_watch();
        for _ in 0..20_000 {
            g.frame(&FrameInput::default(), 1);
            if g.screen != Screen::Play {
                break;
            }
        }
        assert_eq!(g.screen, Screen::Cleared { t: 0 });
        let s = slot_on_disk(&dir, 1);
        assert_eq!((s.reached(&g.rooms), s.cleared_count(&g.rooms)), (3, 1), "watching doesn't clear");

        // A fresh start lands on Continue, which opens the furthest room.
        let mut g = game(None);
        g.use_settings(Some(dir.join("settings.ron")));
        assert_eq!(g.screen, menu_at(MenuItem::Continue));
        assert_eq!(g.continue_slot(), Some(1));
        click(&mut g, ok());
        assert_eq!((g.screen, g.slot, g.room_idx), (Screen::TITLE, Some(1), 3));
        assert!(g.players.list.is_empty(), "Enter doesn't join anyone");
    }

    /// Room select and the lobby's Up/Down only reach rooms the slot has got to.
    #[test]
    fn rooms_open_up_as_the_slot_progresses() {
        let (mut g, dir) = with_saves("gg-test-slots-gating");
        let mut s = Save::default();
        s.clear(&g.rooms, 0, 2);
        crate::saves::write(&dir, 2, &s).unwrap();
        g.use_settings(Some(dir.join("settings.ron")));
        assert_eq!(g.screen, menu_at(MenuItem::Continue));
        for _ in 0..5 {
            click(&mut g, down());
        }
        assert_eq!(g.screen, menu_at(MenuItem::RoomSelect));
        click(&mut g, ok());
        assert_eq!(g.screen, Screen::RoomSelect { sel: 1 }, "starts on the furthest room");
        assert_eq!(g.room_rows(2).len(), 2, "only rooms 1 and 2 are listed");
        click(&mut g, down());
        assert_eq!(g.screen, Screen::RoomSelect { sel: 0 }, "wraps within the reached rooms");
        click(&mut g, ok());
        assert_eq!((g.screen, g.slot, g.room_idx), (Screen::TITLE, Some(2), 0));

        click(&mut g, press(Device::KeysA, Buttons::JUMP));
        click(&mut g, down());
        assert_eq!(g.room_idx, 1);
        click(&mut g, down());
        assert_eq!(g.room_idx, 0, "room 3 is still locked");
        click(&mut g, press(Device::KeysA, Buttons::UP));
        assert_eq!(g.room_idx, 1);
        click(&mut g, FrameInput { room_delta: 1, ..idle() });
        assert_eq!(g.room_idx, 2, "PgDn is a dev key and skips the lock");

        // Esc leaves the lobby; with nobody joined, Interact does too.
        click(&mut g, back());
        assert_eq!(g.screen, menu_at(MenuItem::Continue));
        g.players.list.clear();
        g.screen = Screen::TITLE;
        click(&mut g, press(Device::KeysC, Buttons::INTERACT));
        assert!(matches!(g.screen, Screen::Menu { .. }));
    }

    /// The title's Scenes list holds just what the slot has seen, in story order; a replay
    /// (on any device's press) comes back to the list and saves nothing.
    #[test]
    fn the_scenes_list_replays_what_the_slot_has_seen() {
        let (mut g, dir) = with_saves("gg-test-scene-list");
        let mut s = Save { version: crate::saves::VERSION, ..Save::default() };
        s.reach(&g.rooms, 0);
        crate::saves::write(&dir, 1, &s).unwrap();
        g.use_settings(Some(dir.join("settings.ron")));
        for _ in 0..6 {
            click(&mut g, down());
        }
        assert_eq!(g.screen, menu_at(MenuItem::Options), "nothing seen yet: Scenes is skipped");

        s.scenes = ["boss_pb", "intro", "no_such_scene"].map(String::from).into();
        crate::saves::write(&dir, 1, &s).unwrap();
        g.back_to_menu();
        for _ in 0..6 {
            click(&mut g, down());
        }
        let shots = std::env::var_os("GG_SHOTS").map(PathBuf::from);
        let shoot = |g: &Game, name: &str| {
            if let Some(dir) = &shots {
                let mut c = Canvas::new(whey_view::W, whey_view::H);
                g.draw(&mut c);
                c.save_png(&dir.join(format!("{name}.png"))).unwrap();
            }
        };
        assert_eq!(g.screen, menu_at(MenuItem::Scenes));
        shoot(&g, "title-scenes");
        click(&mut g, ok());
        assert_eq!(g.screen, Screen::SceneList { sel: 0 });
        let ids: Vec<&str> = g.seen_scenes(1).iter().map(|&(i, _)| g.scenes.scenes[i].id.as_str()).collect();
        assert_eq!(ids, ["intro", "boss_pb"]);
        shoot(&g, "scenes-list");

        click(&mut g, down());
        let pad = |b: Buttons| press(Device::Pad(0), b);
        click(&mut g, pad(Buttons::JUMP));
        assert_eq!(g.scene_at(), Some(("boss_pb".into(), 0)));
        let boss = g.seen_scenes(1)[1].1.unwrap();
        assert_eq!(g.room_idx, boss, "the boss's room is behind the dialog");
        click(&mut g, back());
        assert_eq!(g.screen, Screen::SceneList { sel: 1 }, "Esc skips back to the list");

        click(&mut g, press(Device::KeysC, Buttons::JUMP));
        while g.scene_at().is_some() {
            next_line(&mut g, &pad(Buttons::JUMP));
        }
        assert_eq!(g.screen, Screen::SceneList { sel: 1 }, "played out, back to the list");
        assert_eq!(crate::music::cue(g.screen, &g.def), crate::music::TITLE);
        assert_eq!(crate::saves::load_all(&dir)[1].save(), Some(&s), "a replay saves nothing");
        click(&mut g, back());
        assert_eq!(g.screen, menu_at(MenuItem::Scenes));

        if shots.is_some() {
            let mut all = s.clone();
            all.scenes = g.scenes.scenes.iter().map(|sc| sc.id.clone()).collect();
            crate::saves::write(&dir, 1, &all).unwrap();
            g.refresh_slots();
            g.screen = Screen::SceneList { sel: 3 };
            shoot(&g, "scenes-list-all");
            g.screen = Screen::SceneList { sel: 18 };
            shoot(&g, "scenes-list-all-end");
        }
    }

    /// A slot file that can't be read shows as damaged and never crashes; New game over a used
    /// slot asks first, with the cursor on Cancel.
    #[test]
    fn damaged_and_used_slots_ask_before_starting_over() {
        let (mut g, dir) = with_saves("gg-test-slots-damaged");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(crate::saves::slot_path(&dir, 0), "(furthest: 12, oops").unwrap();
        let mut s = Save::default();
        s.reach(&g.rooms, 3);
        crate::saves::write(&dir, 1, &s).unwrap();
        g.use_settings(Some(dir.join("settings.ron")));
        assert!(matches!(g.slots[0], Slot::Damaged(_)));
        assert_eq!(g.continue_slot(), Some(1));

        g.screen = menu_at(MenuItem::Load);
        click(&mut g, ok());
        assert_eq!(g.screen, Screen::Slots { sel: 1, load: true, confirm: None });
        click(&mut g, press(Device::KeysA, Buttons::UP));
        click(&mut g, ok());
        assert!(g.toast.as_ref().is_some_and(|t| t.0.contains("CAN'T BE READ")));
        click(&mut g, back());
        assert_eq!(g.screen, menu_at(MenuItem::Load));

        g.screen = menu_at(MenuItem::NewGame);
        click(&mut g, ok());
        assert_eq!(g.screen, Screen::Slots { sel: 2, load: false, confirm: None }, "the first empty slot");
        click(&mut g, down());
        click(&mut g, ok());
        assert_eq!(g.screen, Screen::Slots { sel: 0, load: false, confirm: Some(1) });
        click(&mut g, ok());
        assert_eq!(g.screen, Screen::Slots { sel: 0, load: false, confirm: None }, "Cancel");
        click(&mut g, ok());
        click(&mut g, press(Device::KeysA, Buttons::UP));
        click(&mut g, ok());
        assert_eq!((g.screen, g.slot), (Screen::TITLE, Some(0)));
        assert_eq!(slot_on_disk(&dir, 0).reached(&g.rooms), 0);
        assert!(dir.join("slot1.damaged.ron").exists(), "the damaged file is kept aside");
        assert_eq!(slot_on_disk(&dir, 1).reached(&g.rooms), 3, "slot 2 untouched");
    }

    /// Options change settings at once and save them; Back returns where it came from.
    #[test]
    fn options_persist_and_return_to_where_they_were_opened() {
        let (mut g, dir) = with_saves("gg-test-options");
        let row = |item| OPTION_ITEMS.iter().position(|i| *i == item).unwrap();
        g.screen = menu_at(MenuItem::Options);
        click(&mut g, ok());
        assert_eq!(g.screen, Screen::Options { sel: 0, from: Origin::Title });
        click(&mut g, press(Device::KeysA, Buttons::LEFT));
        click(&mut g, press(Device::KeysA, Buttons::LEFT));
        click(&mut g, down());
        for _ in 0..12 {
            click(&mut g, press(Device::KeysA, Buttons::RIGHT));
        }
        g.screen = Screen::Options { sel: row(OptionItem::Shake), from: Origin::Title };
        click(&mut g, ok());
        click(&mut g, down());
        click(&mut g, press(Device::KeysA, Buttons::RIGHT));
        click(&mut g, down());
        click(&mut g, ok());
        click(&mut g, down());
        click(&mut g, ok());
        let s = g.settings.clone();
        assert_eq!((s.music_volume, s.sfx_volume, s.voice_volume), (6, crate::settings::VOLUME_MAX, 8));
        assert!(!s.screen_shake && s.fullscreen);
        assert_eq!((s.text_speed, s.window_scale), (crate::settings::TextSpeed::Fast, 3));
        click(&mut g, back());
        assert_eq!(g.screen, menu_at(MenuItem::Options));

        let mut g = game(Some("1"));
        g.use_settings(Some(dir.join("settings.ron")));
        assert_eq!(g.settings, s, "saved to disk");
        g.start_playing(Device::KeysA);
        skip_card(&mut g);
        click(&mut g, back());
        choose(&mut g, PauseItem::Options);
        let sel = PAUSE_ITEMS.iter().position(|i| *i == PauseItem::Options).unwrap();
        assert!(matches!(g.screen, Screen::Options { sel: 0, from: Origin::Pause { sel: s, .. } } if s == sel));
        let tick = g.world.tick;
        g.screen = Screen::Options { sel: row(OptionItem::Back), from: Origin::Pause { sel, hints: 0 } };
        click(&mut g, ok());
        assert_eq!(in_menu(&g), (sel, PauseView::Menu, 0));
        assert_eq!(g.world.tick, tick, "the room stays paused");
    }

    /// Help pages and hint keycaps draw the remapped keys, and Reset to defaults puts them back.
    #[test]
    fn keycaps_follow_remaps_on_screen() {
        let mut g = lobby();
        g.settings.help_page = 0;
        g.screen = Screen::Title { help: true };
        let mut c = Canvas::new(whey_view::W, whey_view::H);
        let mut draw = |g: &Game| {
            g.draw(&mut c);
            c.to_bytes()
        };
        let stock = draw(&g);
        g.settings.controls.rebind(DeviceKind::KeysA, crate::bindings::Bind::Jump, "KeyR").unwrap();
        g.controls_changed();
        assert!(g.keycaps.contains(&(DeviceKind::KeysA, whey_view::glyph::Act::Jump, "R".into())));
        assert_ne!(draw(&g), stock, "the help page shows R for Jump");

        g.screen = Screen::Remap { device: DeviceKind::KeysA, sel: 0, capture: false, from: Origin::Title };
        let reset = crate::bindings::Bind::KEYS.len();
        g.screen = Screen::Remap { device: DeviceKind::KeysA, sel: reset, capture: false, from: Origin::Title };
        click(&mut g, ok());
        assert_eq!(g.settings.controls, crate::bindings::Bindings::default());
        assert!(g.keycaps.is_empty());
        g.screen = Screen::Title { help: true };
        assert_eq!(draw(&g), stock);
    }

    #[test]
    fn draws_every_menu_screen() {
        // `GG_SHOTS=dir cargo test -p golds_gains draws_every_menu_screen` saves them as PNGs.
        let shots = std::env::var_os("GG_SHOTS").map(PathBuf::from);
        let mut g = game(None);
        let mut c = Canvas::new(whey_view::W, whey_view::H);
        let mut shoot = |g: &Game, name: &str| {
            g.draw(&mut c);
            if let Some(dir) = &shots {
                std::fs::create_dir_all(dir).unwrap();
                c.save_png(&dir.join(format!("{name}.png"))).unwrap();
            }
        };
        shoot(&g, "menu-first-run");
        let mut a = Save::default();
        for i in 0..5 {
            a.clear(&g.rooms, i, if i == 3 { 2 } else { 0 });
        }
        a.reach(&g.rooms, 6);
        let mut b = Save::default();
        b.clear(&g.rooms, 0, 0);
        g.slots = [Slot::Saved(Box::new(a)), Slot::Damaged("bad".into()), Slot::Saved(Box::new(b))];
        g.screen = Screen::Menu { sel: 0 };
        shoot(&g, "menu");
        g.screen = Screen::Slots { sel: 0, load: true, confirm: None };
        shoot(&g, "slots-load");
        g.screen = Screen::Slots { sel: 2, load: false, confirm: None };
        shoot(&g, "slots-new");
        g.screen = Screen::Slots { sel: 0, load: false, confirm: Some(1) };
        shoot(&g, "slots-confirm");
        g.screen = Screen::RoomSelect { sel: 6 };
        shoot(&g, "room-select");
        g.screen = Screen::MenuHelp;
        shoot(&g, "menu-help");
        g.screen = Screen::Options { sel: 1, from: Origin::Title };
        shoot(&g, "options");
        g.settings.controls.rebind(DeviceKind::KeysA, crate::bindings::Bind::Jump, "KeyR").unwrap();
        g.controls_changed();
        g.screen = Screen::Remap { device: DeviceKind::KeysA, sel: 4, capture: false, from: Origin::Title };
        shoot(&g, "remap-keyboard-a");
        g.screen = Screen::Remap { device: DeviceKind::KeysD, sel: 3, capture: true, from: Origin::Title };
        shoot(&g, "remap-capture");
        g.menu_device = DeviceKind::Pad;
        g.screen = Screen::Remap { device: DeviceKind::Pad, sel: 0, capture: false, from: Origin::Title };
        shoot(&g, "remap-pad");
        g.menu_device = DeviceKind::KeysA;
        g.start_playing(Device::KeysA);
        for _ in 0..CARD_MIN_TICKS + 20 {
            g.frame(&idle(), 1);
        }
        click(&mut g, ok());
        for _ in 0..120 {
            g.frame(&idle(), 1);
        }
        g.screen = Screen::Pause { sel: 6, view: PauseView::Menu, hints: 0 };
        shoot(&g, "pause-with-options");
        g.screen = Screen::Options { sel: 4, from: Origin::Pause { sel: 6, hints: 0 } };
        shoot(&g, "options-from-pause");
        g.settings.help_page = 0;
        g.screen = Screen::pause(PauseView::Help);
        shoot(&g, "help-remapped");
    }
}
