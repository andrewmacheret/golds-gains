//! The title menu, save slots, room select, options and remapping: how they react to input
//! and what they hand the view to draw.

use whey_view::menus::{self as draw, Row, SlotCard, Value};

use super::*;
use crate::bindings::Bind;
use crate::saves;
use crate::settings::{TextSpeed, VOLUME_MAX, WINDOW_SCALE_MAX};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuItem {
    Continue,
    NewGame,
    Load,
    HostOnline,
    JoinOnline,
    RoomSelect,
    Scenes,
    Options,
    Help,
    Quit,
}

pub const MENU_ITEMS: [MenuItem; 10] = [
    MenuItem::Continue,
    MenuItem::NewGame,
    MenuItem::Load,
    MenuItem::HostOnline,
    MenuItem::JoinOnline,
    MenuItem::RoomSelect,
    MenuItem::Scenes,
    MenuItem::Options,
    MenuItem::Help,
    MenuItem::Quit,
];

impl MenuItem {
    fn label(self) -> &'static str {
        match self {
            MenuItem::Continue => "CONTINUE",
            MenuItem::NewGame => "NEW GAME",
            MenuItem::Load => "LOAD GAME",
            MenuItem::HostOnline => "HOST ONLINE",
            MenuItem::JoinOnline => "JOIN ONLINE",
            MenuItem::RoomSelect => "ROOM SELECT",
            MenuItem::Scenes => "SCENES",
            MenuItem::Options => "OPTIONS",
            MenuItem::Help => "HELP & CONTROLS",
            MenuItem::Quit => "QUIT",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OptionItem {
    Music,
    Sfx,
    Voice,
    Shake,
    TextSpeed,
    WindowSize,
    Fullscreen,
    Controls(DeviceKind),
    Back,
}

pub const OPTION_ITEMS: [OptionItem; 13] = [
    OptionItem::Music,
    OptionItem::Sfx,
    OptionItem::Voice,
    OptionItem::Shake,
    OptionItem::TextSpeed,
    OptionItem::WindowSize,
    OptionItem::Fullscreen,
    OptionItem::Controls(DeviceKind::KeysA),
    OptionItem::Controls(DeviceKind::KeysB),
    OptionItem::Controls(DeviceKind::KeysC),
    OptionItem::Controls(DeviceKind::KeysD),
    OptionItem::Controls(DeviceKind::Pad),
    OptionItem::Back,
];

/// Where the options screen was opened from, and so where Back goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    Title,
    Pause { sel: usize, hints: usize },
}

fn index_of<T: PartialEq>(items: &[T], item: T) -> usize {
    items.iter().position(|i| *i == item).unwrap_or(0)
}

/// Step `sel` by `dir` through `n` items, wrapping and skipping ones `ok` refuses.
fn step(sel: usize, n: usize, dir: i32, ok: impl Fn(usize) -> bool) -> usize {
    let mut i = sel;
    for _ in 0..n {
        i = (i as i32 + dir).rem_euclid(n as i32) as usize;
        if ok(i) {
            return i;
        }
    }
    sel
}

fn on_off(b: bool) -> Value {
    Value::Text(if b { "ON" } else { "OFF" }.into())
}

impl Game {
    /// Re-read the slot files and the room list (rooms come and go while the game runs).
    pub(super) fn refresh_slots(&mut self) {
        if let Some(dir) = &self.save_dir {
            self.slots = saves::load_all(dir);
        }
        self.rooms = whey_sim::room_files(&self.assets);
        if self.room_names.len() != self.rooms.len() {
            self.room_names = self
                .rooms
                .iter()
                .map(|p| match RoomDef::load(p) {
                    Ok(def) => def.name,
                    Err(_) => p.file_stem().and_then(|s| s.to_str()).unwrap_or("?").to_string(),
                })
                .collect();
        }
    }

    fn has_save(&self) -> bool {
        self.slots.iter().any(|s| s.save().is_some())
    }

    /// The slot Continue and Room select use: the last one played, else the furthest along.
    pub fn continue_slot(&self) -> Option<usize> {
        if let Some(n) = self.settings.last_slot
            && self.slots.get(n).and_then(Slot::save).is_some()
        {
            return Some(n);
        }
        (0..SLOTS)
            .filter_map(|n| self.slots[n].save().map(|s| (n, s)))
            .max_by_key(|(n, s)| (s.reached(&self.rooms), s.cleared_count(&self.rooms), std::cmp::Reverse(*n)))
            .map(|(n, _)| n)
    }

    fn menu_enabled(&self, item: MenuItem) -> bool {
        match item {
            MenuItem::Continue | MenuItem::Load | MenuItem::RoomSelect => self.has_save(),
            MenuItem::Scenes => self.continue_slot().is_some_and(|n| !self.seen_scenes(n).is_empty()),
            _ => true,
        }
    }

    /// Continue if there's anything to continue, else New game.
    pub(super) fn menu_start(&self) -> usize {
        let item = if self.has_save() { MenuItem::Continue } else { MenuItem::NewGame };
        index_of(&MENU_ITEMS, item)
    }

    /// To the title menu, keeping whoever has joined.
    pub(super) fn back_to_menu(&mut self) {
        self.refresh_slots();
        // An online game goes back to its lobby, so the group stays together.
        self.screen = if self.online.is_some() { Screen::TITLE } else { Screen::Menu { sel: self.menu_start() } };
        self.sounds.push(Sfx::Blip);
        self.players.mask_all();
    }

    pub(super) fn open_menu_at(&mut self, item: MenuItem) {
        self.screen = Screen::Menu { sel: index_of(&MENU_ITEMS, item) };
        self.sounds.push(Sfx::Blip);
    }

    pub(super) fn menu_frame(&mut self, inp: &FrameInput, sel: usize) {
        let k = self.menu_keys(inp);
        let n = MENU_ITEMS.len();
        if k.up != k.down {
            let sel = step(sel, n, if k.up { -1 } else { 1 }, |i| self.menu_enabled(MENU_ITEMS[i]));
            self.screen = Screen::Menu { sel };
            self.sounds.push(Sfx::Blip);
            return;
        }
        if !k.ok {
            return;
        }
        let item = MENU_ITEMS[sel.min(n - 1)];
        if !self.menu_enabled(item) {
            return;
        }
        self.sounds.push(Sfx::Blip);
        match item {
            MenuItem::Continue => {
                if let Some(slot) = self.continue_slot() {
                    self.open_slot(inp, slot, None);
                }
            }
            MenuItem::HostOnline => {
                // The last save played, or a new one. The lobby can pick any room it has reached.
                match self.continue_slot() {
                    Some(slot) => self.open_slot(inp, slot, None),
                    None => {
                        let empty = self.slots.iter().position(|s| *s == Slot::Empty).unwrap_or(0);
                        self.new_game(inp, empty);
                    }
                }
                if self.screen == Screen::TITLE {
                    self.host_online();
                }
            }
            MenuItem::JoinOnline => {
                self.code_entry.clear();
                self.screen = Screen::JoinCode;
            }
            MenuItem::NewGame => {
                let sel = self.slots.iter().position(|s| *s == Slot::Empty).unwrap_or(0);
                self.screen = Screen::Slots { sel, load: false, confirm: None };
            }
            MenuItem::Load => {
                let sel = self.continue_slot().unwrap_or(0);
                self.screen = Screen::Slots { sel, load: true, confirm: None };
            }
            MenuItem::RoomSelect => {
                let reached = self.progress_of(self.continue_slot()).reached(&self.rooms);
                self.screen = Screen::RoomSelect { sel: reached };
            }
            MenuItem::Scenes => self.screen = Screen::SceneList { sel: 0 },
            MenuItem::Options => self.screen = Screen::Options { sel: 0, from: Origin::Title },
            MenuItem::Help => self.screen = Screen::MenuHelp,
            MenuItem::Quit => self.quit = true,
        }
    }

    pub(super) fn menu_help_frame(&mut self, inp: &FrameInput) {
        if self.help_keys(inp) {
            self.open_menu_at(MenuItem::Help);
        }
    }

    fn progress_of(&self, slot: Option<usize>) -> Save {
        slot.and_then(|n| self.slots[n].save()).cloned().unwrap_or_default()
    }

    /// Into the join lobby. Whoever pressed Jump (or Start) to get here has joined.
    fn enter_lobby(&mut self, inp: &FrameInput) {
        if self.players.list.is_empty() {
            let presser = inp.devices.iter().find(|(d, st)| self.nav_of(*d).has(Buttons::JUMP) || st.start);
            if let Some((d, st)) = presser {
                self.join(*d, st);
            }
        }
        self.screen = Screen::TITLE;
        self.players.mask_all();
    }

    /// Only the host selects the campaign room. Keep the save out of the
    /// simulation, which also runs in guests, replays and standalone practice.
    pub(super) fn campaign_room(&self, progress: &Save, requested: usize) -> usize {
        if self.room_codes().get(requested) == Some(&Some(crate::scenes::FINALE)) {
            return progress.missing_silver(&self.rooms).unwrap_or(requested);
        }
        requested
    }

    /// Play `slot`, from `room` or wherever it got to.
    fn open_slot(&mut self, inp: &FrameInput, slot: usize, room: Option<usize>) {
        self.rooms = whey_sim::room_files(&self.assets);
        let progress = self.progress_of(Some(slot));
        let requested = room.unwrap_or_else(|| progress.reached(&self.rooms));
        let idx = self.campaign_room(&progress, requested);
        if !self.load_room(idx) {
            return;
        }
        self.slot = Some(slot);
        self.progress = progress;
        self.settings.last_slot = Some(slot);
        self.save_settings();
        self.enter_lobby(inp);
        if idx != requested {
            self.toast(format!("MIL NEEDS FOUR SILVER. GET ONE IN ROOM {}", idx + 1));
        }
    }

    /// Start `slot` over from the first room.
    fn new_game(&mut self, inp: &FrameInput, slot: usize) {
        if !self.load_room(0) {
            return;
        }
        self.slot = Some(slot);
        self.progress = Save { version: saves::VERSION, ..Save::default() };
        self.progress.reach(&self.rooms, 0);
        self.autosave();
        self.settings.last_slot = Some(slot);
        self.save_settings();
        self.enter_lobby(inp);
    }

    pub(super) fn slots_frame(&mut self, inp: &FrameInput, sel: usize, load: bool, confirm: Option<usize>) {
        let k = self.menu_keys(inp);
        if let Some(c) = confirm {
            if k.up != k.down {
                self.screen = Screen::Slots { sel, load, confirm: Some(1 - c.min(1)) };
                self.sounds.push(Sfx::Blip);
            } else if k.back || (k.ok && c == 1) {
                self.screen = Screen::Slots { sel, load, confirm: None };
                self.sounds.push(Sfx::Blip);
            } else if k.ok {
                self.sounds.push(Sfx::Blip);
                self.new_game(inp, sel);
            }
            return;
        }
        if k.back {
            return self.open_menu_at(if load { MenuItem::Load } else { MenuItem::NewGame });
        }
        if k.up != k.down {
            let sel = step(sel, SLOTS, if k.up { -1 } else { 1 }, |_| true);
            self.screen = Screen::Slots { sel, load, confirm: None };
            self.sounds.push(Sfx::Blip);
            return;
        }
        if !k.ok {
            return;
        }
        self.sounds.push(Sfx::Blip);
        match (&self.slots[sel], load) {
            (Slot::Saved(_), true) => self.open_slot(inp, sel, None),
            (Slot::Empty, true) => self.toast(format!("SLOT {} IS EMPTY", sel + 1)),
            (Slot::Damaged(_), true) => self.toast(format!("SLOT {} CAN'T BE READ", sel + 1)),
            (Slot::Empty, false) => self.new_game(inp, sel),
            (_, false) => self.screen = Screen::Slots { sel, load, confirm: Some(1) },
        }
    }

    pub(super) fn room_select_frame(&mut self, inp: &FrameInput, sel: usize) {
        let k = self.menu_keys(inp);
        let Some(slot) = self.continue_slot() else {
            return self.open_menu_at(MenuItem::RoomSelect);
        };
        if k.back {
            return self.open_menu_at(MenuItem::RoomSelect);
        }
        let n = self.progress_of(Some(slot)).reached(&self.rooms) + 1;
        let jump = if k.up != k.down {
            if k.up { -1 } else { 1 }
        } else if k.left != k.right {
            if k.left { -(draw::ROOMS_SHOWN as i32) } else { draw::ROOMS_SHOWN as i32 }
        } else {
            0
        };
        if jump.abs() == 1 {
            self.screen = Screen::RoomSelect { sel: step(sel.min(n - 1), n, jump, |_| true) };
            self.sounds.push(Sfx::Blip);
        } else if jump != 0 {
            self.screen = Screen::RoomSelect { sel: (sel as i32 + jump).clamp(0, n as i32 - 1) as usize };
            self.sounds.push(Sfx::Blip);
        } else if k.ok {
            self.sounds.push(Sfx::Blip);
            self.open_slot(inp, slot, Some(sel.min(n - 1)));
        }
    }

    pub(super) fn scene_list_frame(&mut self, inp: &FrameInput, sel: usize) {
        let k = self.menu_keys(inp);
        let seen = self.continue_slot().map(|n| self.seen_scenes(n)).unwrap_or_default();
        if k.back || seen.is_empty() {
            return self.open_menu_at(MenuItem::Scenes);
        }
        let n = seen.len();
        let sel = sel.min(n - 1);
        if k.up != k.down {
            self.screen = Screen::SceneList { sel: step(sel, n, if k.up { -1 } else { 1 }, |_| true) };
            self.sounds.push(Sfx::Blip);
        } else if k.left != k.right {
            let jump = if k.left { -(draw::ROOMS_SHOWN as i32) } else { draw::ROOMS_SHOWN as i32 };
            self.screen = Screen::SceneList { sel: (sel as i32 + jump).clamp(0, n as i32 - 1) as usize };
            self.sounds.push(Sfx::Blip);
        } else if k.ok {
            self.sounds.push(Sfx::Blip);
            let (scene, room) = seen[sel];
            // The room it plays in sits behind the dialog; the title doesn't use the room.
            if let Some(r) = room
                && r != self.room_idx
            {
                self.load_room(r);
            }
            self.start_story(vec![scene], story::After::Scenes(sel), true);
        }
    }

    /// The scenes (indices) the slot has seen, in story order, each with the room it plays
    /// before (the finale for the ending, which comes last).
    pub(super) fn seen_scenes(&self, slot: usize) -> Vec<(usize, Option<usize>)> {
        let Some(save) = self.slots.get(slot).and_then(Slot::save) else { return Vec::new() };
        let codes = self.room_codes();
        let finale = codes.iter().position(|c| *c == Some(crate::scenes::FINALE));
        let mut order: Vec<(usize, Option<usize>)> = Vec::new();
        let by_room =
            (0..codes.len()).flat_map(|r| self.scenes.before_room(&codes, r).into_iter().map(move |i| (i, Some(r))));
        let ending = self.scenes.ending();
        let rest = (0..self.scenes.scenes.len()).filter(|i| !ending.contains(i)).map(|i| (i, None));
        let last = ending.iter().map(|&i| (i, finale));
        for (i, room) in by_room.chain(rest).chain(last) {
            if !order.iter().any(|(j, _)| *j == i) {
                order.push((i, room));
            }
        }
        order.retain(|(i, _)| save.scenes.contains(&self.scenes.scenes[*i].id));
        order
    }

    /// Lobby Up/Down: only rooms the slot has reached (all of them without a slot).
    pub(super) fn pick_reached_room(&mut self, delta: i32) {
        self.rooms = whey_sim::room_files(&self.assets);
        let limit = match self.slot {
            Some(_) => self.progress.reached(&self.rooms) + 1,
            None => self.rooms.len(),
        };
        let idx = (self.room_idx as i32 + delta).rem_euclid(limit.max(1) as i32) as usize;
        if self.slot.is_some() && self.campaign_room(&self.progress, idx) != idx {
            self.toast("COLLECT ALL FOUR SILVER CARDS BEFORE MIL");
            return;
        }
        if idx == self.room_idx {
            self.toast("CLEAR THIS ROOM TO UNLOCK THE NEXT ONE");
            return;
        }
        if self.load_room(idx) {
            self.toast(format!("ROOM {}: {}", idx + 1, self.def.name));
            self.sounds.push(Sfx::Blip);
        }
    }

    /// The room was cleared: count it and unlock the next one. Watching the solution only
    /// unlocks the next room.
    pub(super) fn record_clear(&mut self, watched: bool) {
        self.rooms = whey_sim::room_files(&self.assets);
        if watched {
            self.progress.reach(&self.rooms, self.room_idx + 1);
        } else {
            // A boss that hands over a Silver card banks it for this room.
            let key = self.rooms.get(self.room_idx).and_then(|p| p.file_stem()).and_then(|s| s.to_str()).unwrap_or("");
            let silver = u32::from(whey_sim::ability::silver_reward(key));
            self.progress.clear(&self.rooms, self.room_idx, silver);
        }
        self.autosave();
    }

    /// Skip room: the next room opens, but this one doesn't count as cleared.
    pub(super) fn record_skip(&mut self) {
        self.rooms = whey_sim::room_files(&self.assets);
        self.progress.reach(&self.rooms, self.room_idx + 1);
        self.autosave();
    }

    /// Write the slot being played.
    pub(super) fn autosave(&mut self) {
        let Some(n) = self.slot else { return };
        self.slots[n] = Slot::Saved(Box::new(self.progress.clone()));
        if let Some(dir) = &self.save_dir
            && let Err(e) = saves::write(dir, n, &self.progress)
        {
            self.toast_err(format!("CAN'T SAVE: {e}"));
        }
    }

    /// Apply settings the sim side cares about.
    pub(super) fn settings_changed(&mut self) {
        self.barker.set_hold(self.settings.text_speed.hold_percent());
    }

    /// The bindings changed: rebuild the keycaps and tell the shell to rebuild its key maps.
    pub(super) fn controls_changed(&mut self) {
        self.controls_gen = self.controls_gen.wrapping_add(1);
        self.keycaps = self.settings.controls.keycaps();
    }

    fn leave_options(&mut self, from: Origin) {
        self.sounds.push(Sfx::Blip);
        match from {
            Origin::Title => self.screen = Screen::Menu { sel: index_of(&MENU_ITEMS, MenuItem::Options) },
            Origin::Pause { sel, hints } => self.screen = Screen::Pause { sel, view: PauseView::Menu, hints },
        }
    }

    pub(super) fn options_frame(&mut self, inp: &FrameInput, sel: usize, from: Origin) {
        let k = self.menu_keys(inp);
        let n = OPTION_ITEMS.len();
        if k.back {
            return self.leave_options(from);
        }
        if k.up != k.down {
            self.screen = Screen::Options { sel: step(sel, n, if k.up { -1 } else { 1 }, |_| true), from };
            self.sounds.push(Sfx::Blip);
            return;
        }
        let dir = if k.left != k.right {
            if k.left { -1 } else { 1 }
        } else if k.ok {
            1
        } else {
            return;
        };
        let item = OPTION_ITEMS[sel.min(n - 1)];
        let s = &mut self.settings;
        let nudge = |v: &mut u8, lo: u8, hi: u8, wrap: bool| {
            let next = *v as i32 + dir;
            *v = if wrap && next > hi as i32 { lo } else { next.clamp(lo as i32, hi as i32) as u8 };
        };
        match item {
            OptionItem::Music => nudge(&mut s.music_volume, 0, VOLUME_MAX, k.ok),
            OptionItem::Sfx => nudge(&mut s.sfx_volume, 0, VOLUME_MAX, k.ok),
            OptionItem::Voice => nudge(&mut s.voice_volume, 0, VOLUME_MAX, k.ok),
            OptionItem::Shake => s.screen_shake = !s.screen_shake,
            OptionItem::TextSpeed => {
                let i = index_of(&TextSpeed::ALL, s.text_speed) as i32 + dir;
                s.text_speed = TextSpeed::ALL[i.rem_euclid(TextSpeed::ALL.len() as i32) as usize];
            }
            OptionItem::WindowSize => nudge(&mut s.window_scale, 1, WINDOW_SCALE_MAX, true),
            OptionItem::Fullscreen => s.fullscreen = !s.fullscreen,
            OptionItem::Controls(device) => {
                if k.ok {
                    self.screen = Screen::Remap { device, sel: 0, capture: false, from };
                    self.sounds.push(Sfx::Blip);
                }
                return;
            }
            OptionItem::Back => {
                if k.ok {
                    self.leave_options(from);
                }
                return;
            }
        }
        self.sounds.push(Sfx::Blip);
        self.settings_changed();
        self.save_settings();
    }

    pub(super) fn remap_frame(
        &mut self,
        inp: &FrameInput,
        device: DeviceKind,
        sel: usize,
        capture: bool,
        from: Origin,
    ) {
        // A key just bound is probably still down: wait for it to come up before it navigates.
        if self.input_lock {
            self.input_lock = inp.any_held;
            return;
        }
        let binds = Bind::for_device(device);
        let n = binds.len() + 2;
        if capture {
            return self.capture_frame(inp, device, sel, from);
        }
        let k = self.menu_keys(inp);
        let back = |g: &mut Game| {
            let sel = index_of(&OPTION_ITEMS, OptionItem::Controls(device));
            g.screen = Screen::Options { sel, from };
            g.sounds.push(Sfx::Blip);
        };
        if k.back {
            return back(self);
        }
        if k.up != k.down {
            self.screen =
                Screen::Remap { device, sel: step(sel, n, if k.up { -1 } else { 1 }, |_| true), capture, from };
            self.sounds.push(Sfx::Blip);
            return;
        }
        if !k.ok {
            return;
        }
        self.sounds.push(Sfx::Blip);
        if sel < binds.len() {
            self.screen = Screen::Remap { device, sel, capture: true, from };
        } else if sel == binds.len() {
            self.settings.controls.reset(device);
            self.controls_changed();
            self.save_settings();
            self.toast(format!("{} IS BACK TO ITS DEFAULT CONTROLS", device.name()));
        } else {
            back(self);
        }
    }

    /// Waiting for the new key: Esc (or a pad's Start) cancels.
    fn capture_frame(&mut self, inp: &FrameInput, device: DeviceKind, sel: usize, from: Origin) {
        let done = Screen::Remap { device, sel, capture: false, from };
        let start = inp.devices.iter().any(|(_, st)| st.start);
        if inp.pause || (device == DeviceKind::Pad && start) {
            self.screen = done;
            self.sounds.push(Sfx::Blip);
            self.input_lock = true;
            return;
        }
        let pressed = if device == DeviceKind::Pad {
            inp.raw_pads.first().map(|(_, b)| b.clone())
        } else {
            inp.raw_keys.first().cloned()
        };
        let Some(name) = pressed else { return };
        let bind = Bind::for_device(device)[sel];
        match self.settings.controls.rebind(device, bind, &name) {
            Ok(()) => {
                self.controls_changed();
                self.save_settings();
                self.sounds.push(Sfx::Join);
            }
            Err(e) => {
                self.toast(e);
                self.sounds.push(Sfx::Blip);
            }
        }
        self.screen = done;
        self.input_lock = true;
    }

    /// The rows of the title menu, with the selected item's explanation.
    fn menu_rows(&self, sel: usize) -> (Vec<Row>, String) {
        let rows = MENU_ITEMS
            .iter()
            .map(|&i| Row { label: i.label().into(), value: Value::None, disabled: !self.menu_enabled(i) })
            .collect();
        let note = match MENU_ITEMS.get(sel) {
            Some(MenuItem::Scenes) => match self.continue_slot() {
                Some(n) => format!("SLOT {}: {} SCENES SEEN", n + 1, self.seen_scenes(n).len()),
                None => String::new(),
            },
            Some(MenuItem::JoinOnline) => "TYPE IN THE CODE YOUR FRIEND GOT FROM HOST ONLINE".into(),
            Some(MenuItem::HostOnline) if self.continue_slot().is_none() => "FRIENDS JOIN WITH A ROOM CODE".into(),
            Some(MenuItem::Continue | MenuItem::RoomSelect | MenuItem::HostOnline) => match self.continue_slot() {
                Some(n) => {
                    let r = self.progress_of(Some(n)).reached(&self.rooms);
                    format!("SLOT {}: ROOM {} - {}", n + 1, r + 1, self.room_name(r).to_uppercase())
                }
                None => String::new(),
            },
            _ => String::new(),
        };
        (rows, note)
    }

    fn room_name(&self, idx: usize) -> &str {
        self.room_names.get(idx).map(String::as_str).unwrap_or("?")
    }

    fn slot_cards(&self) -> Vec<SlotCard> {
        let total = self.rooms.len();
        (0..SLOTS)
            .map(|n| {
                let title = format!("SLOT {}", n + 1);
                match &self.slots[n] {
                    Slot::Empty => SlotCard { title, lines: vec!["EMPTY".into()], empty: true },
                    Slot::Damaged(_) => SlotCard {
                        title,
                        lines: vec!["THIS SAVE CAN'T BE READ.".into(), "A NEW GAME HERE REPLACES IT.".into()],
                        empty: true,
                    },
                    Slot::Saved(s) => {
                        let r = s.reached(&self.rooms);
                        let mut stats = format!(
                            "ROOMS CLEARED {} OF {}   SILVER CARDS {}",
                            s.cleared_count(&self.rooms),
                            total,
                            s.silver_total()
                        );
                        if !s.collectibles.is_empty() {
                            stats += &format!("   FOUND {}", s.collectibles.len());
                        }
                        let furthest = if s.complete(&self.rooms) {
                            "EVERY ROOM CLEARED!".to_string()
                        } else {
                            format!("FURTHEST: ROOM {} - {}", r + 1, self.room_name(r).to_uppercase())
                        };
                        SlotCard { title, lines: vec![furthest, stats], empty: false }
                    }
                }
            })
            .collect()
    }

    pub(super) fn room_rows(&self, slot: usize) -> Vec<Row> {
        let s = self.progress_of(Some(slot));
        (0..=s.reached(&self.rooms).min(self.rooms.len().saturating_sub(1)))
            .map(|i| {
                let key = self.rooms[i].file_stem().and_then(|s| s.to_str()).unwrap_or("");
                let mut done = if s.cleared.contains(key) { "CLEARED".to_string() } else { String::new() };
                if let Some(n) = s.silver.get(key) {
                    done = format!("{n} SILVER  {done}");
                }
                let label = clip(&format!("{:>2}  {}", i + 1, self.room_name(i).to_uppercase()), 34);
                Row::new(label, Value::Text(done))
            })
            .collect()
    }

    fn option_rows(&self) -> Vec<Row> {
        let s = &self.settings;
        OPTION_ITEMS
            .iter()
            .map(|&i| match i {
                OptionItem::Music => Row::new("MUSIC VOLUME", Value::Slider(s.music_volume, VOLUME_MAX)),
                OptionItem::Sfx => Row::new("SOUND EFFECTS VOLUME", Value::Slider(s.sfx_volume, VOLUME_MAX)),
                OptionItem::Voice => Row::new("VOICE VOLUME", Value::Slider(s.voice_volume, VOLUME_MAX)),
                OptionItem::Shake => Row::new("SCREEN SHAKE", on_off(s.screen_shake)),
                OptionItem::TextSpeed => Row::new("TEXT SPEED", Value::Text(s.text_speed.name().into())),
                OptionItem::WindowSize => Row::new("WINDOW SIZE", Value::Text(format!("{}X", s.window_scale))),
                OptionItem::Fullscreen => Row::new("FULLSCREEN", on_off(s.fullscreen)),
                OptionItem::Controls(d) => Row::new(format!("CONTROLS: {}", d.name()), Value::Text(">".into())),
                OptionItem::Back => Row::new("BACK", Value::None),
            })
            .collect()
    }

    fn option_note(&self, sel: usize) -> &'static str {
        match OPTION_ITEMS.get(sel) {
            Some(OptionItem::TextSpeed) => "HOW LONG THE HEROES' SPEECH BUBBLES STAY UP",
            Some(OptionItem::WindowSize) => "THE WINDOW IS 640 X 360 TIMES THIS",
            Some(OptionItem::Shake) => "SHAKES THE SCREEN ON BIG HITS AND HEAVY LANDINGS",
            Some(OptionItem::Controls(_)) => "REBIND KEYS AND BUTTONS",
            _ => "",
        }
    }

    fn remap_rows(&self, device: DeviceKind) -> Vec<Row> {
        let pad = device == DeviceKind::Pad;
        let mut rows: Vec<Row> = Bind::for_device(device)
            .iter()
            .map(|&b| {
                let caps: Vec<String> = self
                    .settings
                    .controls
                    .get(device, b)
                    .iter()
                    .filter_map(|k| crate::bindings::cap(pad, k))
                    .map(str::to_string)
                    .collect();
                let value = if caps.is_empty() {
                    let shared = if pad { "-" } else { "BKSP (SHARED)" };
                    Value::Text(if b == Bind::Reset { shared } else { "-" }.into())
                } else {
                    Value::Keys(caps)
                };
                Row::new(b.name(device), value)
            })
            .collect();
        rows.push(Row::new("RESET TO DEFAULTS", Value::None));
        rows.push(Row::new("BACK", Value::None));
        rows
    }

    /// Draw the menu screens; returns false for screens drawn elsewhere.
    pub(super) fn draw_menus(&self, c: &mut Canvas) -> bool {
        let art = &self.view.art;
        let md = self.menu_device;
        match self.showing() {
            Screen::Menu { sel } => {
                let (rows, note) = self.menu_rows(sel);
                draw::title_menu(c, art, self.frame, &rows, sel, &note, md);
            }
            Screen::MenuHelp => ui::title_help(c, art, self.frame, self.settings.help_page, md),
            Screen::Slots { sel, load, confirm } => {
                let title = if load { "LOAD GAME" } else { "NEW GAME" };
                draw::slots(c, art, self.frame, title, &self.slot_cards(), sel, confirm, md);
            }
            Screen::RoomSelect { sel } => {
                let slot = self.continue_slot().unwrap_or(0);
                let rows = self.room_rows(slot);
                let sub = format!("SLOT {} - {} OF {} ROOMS REACHED", slot + 1, rows.len(), self.rooms.len());
                let sel = sel.min(rows.len().saturating_sub(1));
                draw::pick_list(c, art, self.frame, "ROOM SELECT", &sub, &rows, sel, md);
            }
            Screen::SceneList { sel } => {
                let slot = self.continue_slot().unwrap_or(0);
                let rows: Vec<Row> = self
                    .seen_scenes(slot)
                    .iter()
                    .map(|&(i, _)| {
                        let sc = &self.scenes.scenes[i];
                        Row::new(clip(&sc.title, 34), Value::Text(self.scene_tag(sc)))
                    })
                    .collect();
                let sub = format!("SLOT {} - {} OF {} SCENES SEEN", slot + 1, rows.len(), self.scenes.scenes.len());
                let sel = sel.min(rows.len().saturating_sub(1));
                draw::pick_list(c, art, self.frame, "SCENES", &sub, &rows, sel, md);
            }
            Screen::Options { sel, from } => {
                self.options_backdrop(c, from);
                draw::options(c, art, &self.option_rows(), sel, self.option_note(sel), md);
            }
            Screen::Remap { device, sel, capture, from } => {
                self.options_backdrop(c, from);
                draw::remap(c, art, self.frame, device, &self.remap_rows(device), sel, capture, md);
            }
            _ => return false,
        }
        let hud = self.hud();
        draw_toast(c, art, &hud, 330);
        true
    }

    /// Where a scene plays, for its row in the Scenes list.
    fn scene_tag(&self, sc: &crate::scenes::Scene) -> String {
        use crate::scenes::Trigger;
        match Trigger::parse(&sc.at) {
            Some(Trigger::NewGame) => "NEW GAME".into(),
            Some(Trigger::Zone(z)) if z == "P" => "PROLOGUE".into(),
            Some(Trigger::Zone(z)) if z == crate::scenes::FINALE => "FINALE".into(),
            Some(Trigger::Zone(z)) => format!("ZONE {z}"),
            Some(Trigger::Room(code)) => format!("BOSS {code}"),
            Some(Trigger::Ending) => "ENDING".into(),
            None => String::new(),
        }
    }

    fn options_backdrop(&self, c: &mut Canvas, from: Origin) {
        if from == Origin::Title {
            draw::backdrop(c, &self.view.art, self.frame, true);
        } else {
            let hud = Hud { toast: None, device: None, ..self.hud() };
            self.view.draw_room(c, &self.def, &self.world, &hud);
            draw::backdrop(c, &self.view.art, self.frame, false);
        }
    }
}
