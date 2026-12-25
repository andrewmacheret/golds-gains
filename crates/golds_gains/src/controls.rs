//! Bevy keyboard/gamepad state to `FrameInput`.

use bevy::input::gamepad::{Gamepad, GamepadButton};
use bevy::prelude::*;
use whey_sim::Buttons;

use whey_view::glyph::DeviceKind;

use crate::bindings::{Bind, Bindings};
use crate::game::FrameInput;
use crate::players::{Device, DeviceState, stick_dirs};

const STICK_DEADZONE: f32 = 0.5;

/// Every bindable key, to turn the names in the settings file back into key codes.
const KEY_CODES: [KeyCode; 87] = [
    KeyCode::KeyA,
    KeyCode::KeyB,
    KeyCode::KeyC,
    KeyCode::KeyD,
    KeyCode::KeyE,
    KeyCode::KeyF,
    KeyCode::KeyG,
    KeyCode::KeyH,
    KeyCode::KeyI,
    KeyCode::KeyJ,
    KeyCode::KeyK,
    KeyCode::KeyL,
    KeyCode::KeyM,
    KeyCode::KeyN,
    KeyCode::KeyO,
    KeyCode::KeyP,
    KeyCode::KeyQ,
    KeyCode::KeyR,
    KeyCode::KeyS,
    KeyCode::KeyT,
    KeyCode::KeyU,
    KeyCode::KeyV,
    KeyCode::KeyW,
    KeyCode::KeyX,
    KeyCode::KeyY,
    KeyCode::KeyZ,
    KeyCode::Digit0,
    KeyCode::Digit1,
    KeyCode::Digit2,
    KeyCode::Digit3,
    KeyCode::Digit4,
    KeyCode::Digit5,
    KeyCode::Digit6,
    KeyCode::Digit7,
    KeyCode::Digit8,
    KeyCode::Digit9,
    KeyCode::Comma,
    KeyCode::Period,
    KeyCode::Semicolon,
    KeyCode::Quote,
    KeyCode::BracketLeft,
    KeyCode::BracketRight,
    KeyCode::Slash,
    KeyCode::Backslash,
    KeyCode::Minus,
    KeyCode::Equal,
    KeyCode::Backquote,
    KeyCode::Space,
    KeyCode::Tab,
    KeyCode::CapsLock,
    KeyCode::ShiftLeft,
    KeyCode::ShiftRight,
    KeyCode::ControlLeft,
    KeyCode::ControlRight,
    KeyCode::AltLeft,
    KeyCode::AltRight,
    KeyCode::ArrowLeft,
    KeyCode::ArrowRight,
    KeyCode::ArrowUp,
    KeyCode::ArrowDown,
    KeyCode::Home,
    KeyCode::End,
    KeyCode::Insert,
    KeyCode::Delete,
    KeyCode::Numpad0,
    KeyCode::Numpad1,
    KeyCode::Numpad2,
    KeyCode::Numpad3,
    KeyCode::Numpad4,
    KeyCode::Numpad5,
    KeyCode::Numpad6,
    KeyCode::Numpad7,
    KeyCode::Numpad8,
    KeyCode::Numpad9,
    KeyCode::NumpadAdd,
    KeyCode::NumpadSubtract,
    KeyCode::NumpadMultiply,
    KeyCode::NumpadDivide,
    KeyCode::NumpadDecimal,
    KeyCode::F2,
    KeyCode::F3,
    KeyCode::F4,
    KeyCode::F5,
    KeyCode::F6,
    KeyCode::F7,
    KeyCode::F11,
    KeyCode::F12,
];

const PAD_BUTTONS: [GamepadButton; 11] = [
    GamepadButton::South,
    GamepadButton::East,
    GamepadButton::West,
    GamepadButton::North,
    GamepadButton::LeftTrigger,
    GamepadButton::RightTrigger,
    GamepadButton::LeftTrigger2,
    GamepadButton::RightTrigger2,
    GamepadButton::Select,
    GamepadButton::LeftThumb,
    GamepadButton::RightThumb,
];

/// The D-pad always moves, so a pad can always find its way round the menus.
const DPAD: [(GamepadButton, Buttons); 4] = [
    (GamepadButton::DPadLeft, Buttons::LEFT),
    (GamepadButton::DPadRight, Buttons::RIGHT),
    (GamepadButton::DPadUp, Buttons::UP),
    (GamepadButton::DPadDown, Buttons::DOWN),
];

/// Keys every keyboard player shares (`frame_input` reads them directly).
#[cfg(test)]
const SHARED_KEYS: [KeyCode; 10] = [
    KeyCode::Enter,
    KeyCode::NumpadEnter,
    KeyCode::Escape,
    KeyCode::Backspace,
    KeyCode::F1,
    KeyCode::F8,
    KeyCode::F9,
    KeyCode::F10,
    KeyCode::PageUp,
    KeyCode::PageDown,
];

fn key_code(name: &str) -> Option<KeyCode> {
    KEY_CODES.into_iter().find(|k| format!("{k:?}") == name)
}

fn pad_button(name: &str) -> Option<GamepadButton> {
    PAD_BUTTONS.into_iter().find(|b| format!("{b:?}") == name)
}

/// The sim button each bindable action presses.
fn sim_button(b: Bind) -> Option<Buttons> {
    Some(match b {
        Bind::Left => Buttons::LEFT,
        Bind::Right => Buttons::RIGHT,
        Bind::Up => Buttons::UP,
        Bind::Down => Buttons::DOWN,
        Bind::Jump => Buttons::JUMP,
        Bind::Interact => Buttons::INTERACT,
        Bind::Attack => Buttons::ATTACK,
        Bind::A1 => Buttons::A1,
        Bind::A2 => Buttons::A2,
        Bind::A3 => Buttons::A3,
        Bind::SwapBack | Bind::Swap | Bind::Reset => return None,
    })
}

/// One keyboard layout, from the player's bindings.
struct KeyMap {
    device: Device,
    buttons: Vec<(KeyCode, Buttons)>,
    swap: Vec<KeyCode>,
    /// Its own hold-to-reset keys. Backspace is shared on top.
    reset: Vec<KeyCode>,
}

#[derive(Default)]
struct PadMap {
    buttons: Vec<(GamepadButton, Buttons)>,
    back: Vec<GamepadButton>,
    next: Vec<GamepadButton>,
    reset: Vec<GamepadButton>,
}

/// The four keyboard layouts and the gamepad layout in Bevy terms, rebuilt whenever the
/// bindings change.
#[derive(Resource)]
pub struct KeyMaps {
    keys: Vec<KeyMap>,
    pad: PadMap,
    /// The `Game::controls_gen` these were built from.
    generation: u32,
}

impl Default for KeyMaps {
    fn default() -> KeyMaps {
        KeyMaps::new(&Bindings::default(), 0)
    }
}

impl KeyMaps {
    pub fn new(b: &Bindings, generation: u32) -> KeyMaps {
        let devices = [Device::KeysA, Device::KeysB, Device::KeysC, Device::KeysD];
        let keys = devices
            .into_iter()
            .map(|device| {
                let d = device.kind();
                let codes = |bind| b.get(d, bind).iter().filter_map(|k| key_code(k)).collect::<Vec<_>>();
                let buttons = Bind::KEYS
                    .iter()
                    .filter_map(|&bind| sim_button(bind).map(|sb| (bind, sb)))
                    .flat_map(|(bind, sb)| codes(bind).into_iter().map(move |k| (k, sb)))
                    .collect();
                KeyMap { device, buttons, swap: codes(Bind::Swap), reset: codes(Bind::Reset) }
            })
            .collect();
        let pb = |bind| b.get(DeviceKind::Pad, bind).iter().filter_map(|k| pad_button(k)).collect::<Vec<_>>();
        let mut pad = PadMap { back: pb(Bind::SwapBack), next: pb(Bind::Swap), reset: pb(Bind::Reset), ..default() };
        pad.buttons.extend(DPAD);
        for &bind in &Bind::PAD {
            if let Some(sb) = sim_button(bind) {
                pad.buttons.extend(pb(bind).into_iter().map(|g| (g, sb)));
            }
        }
        KeyMaps { keys, pad, generation }
    }

    /// Rebuild from `b` if the bindings have changed since `generation`.
    pub fn refresh(&mut self, b: &Bindings, generation: u32) {
        if generation != self.generation {
            *self = KeyMaps::new(b, generation);
        }
    }
}

fn keyboard(keys: &ButtonInput<KeyCode>, map: &KeyMap) -> DeviceState {
    let mut st = DeviceState::default();
    for &(k, b) in &map.buttons {
        if keys.pressed(k) {
            st.held = st.held.with(b);
        }
        if keys.just_pressed(k) {
            st.pressed = st.pressed.with(b);
        }
    }
    if keys.any_just_pressed(map.swap.iter().copied()) {
        st.swap = 1;
    }
    st.reset_held = keys.any_pressed(map.reset.iter().copied());
    st.any_pressed = !st.pressed.is_empty() || st.swap != 0;
    st
}

fn gamepad(pad: &Gamepad, map: &PadMap) -> DeviceState {
    let mut st = DeviceState::default();
    for &(g, b) in &map.buttons {
        if pad.pressed(g) {
            st.held = st.held.with(b);
        }
        if pad.just_pressed(g) {
            st.pressed = st.pressed.with(b);
        }
    }
    let stick = pad.left_stick();
    st.held = st.held | stick_dirs(stick.x, stick.y, STICK_DEADZONE);
    if map.back.iter().any(|&g| pad.just_pressed(g)) {
        st.swap = -1;
    } else if map.next.iter().any(|&g| pad.just_pressed(g)) {
        st.swap = 1;
    }
    st.start = pad.just_pressed(GamepadButton::Start);
    st.reset_held = map.reset.iter().any(|&g| pad.pressed(g));
    st.any_pressed = pad.get_just_pressed().next().is_some();
    st
}

/// Gamepad entities by stable slot, so "PAD 2" stays PAD 2 while others come and go.
#[derive(Resource, Default)]
pub struct PadSlots(Vec<Option<Entity>>);

impl PadSlots {
    fn slot(&mut self, e: Entity) -> u8 {
        if let Some(i) = self.0.iter().position(|s| *s == Some(e)) {
            return i as u8;
        }
        let i = self.0.iter().position(|s| s.is_none()).unwrap_or_else(|| {
            self.0.push(None);
            self.0.len() - 1
        });
        self.0[i] = Some(e);
        i as u8
    }

    fn retain(&mut self, live: &[Entity]) {
        for s in &mut self.0 {
            if s.is_some_and(|e| !live.contains(&e)) {
                *s = None;
            }
        }
    }
}

pub fn frame_input(
    keys: &ButtonInput<KeyCode>,
    pads: &[(Entity, &Gamepad)],
    slots: &mut PadSlots,
    maps: &KeyMaps,
) -> FrameInput {
    slots.retain(&pads.iter().map(|p| p.0).collect::<Vec<_>>());
    let mut devices: Vec<_> = maps.keys.iter().map(|m| (m.device, keyboard(keys, m))).collect();
    let mut raw_pads = Vec::new();
    let mut held = keys.get_pressed().next().is_some();
    for &(e, pad) in pads {
        let d = Device::Pad(slots.slot(e));
        devices.push((d, gamepad(pad, &maps.pad)));
        raw_pads.extend(pad.get_just_pressed().map(|b| (d, format!("{b:?}"))));
        held |= pad.get_pressed().next().is_some();
    }
    devices.sort_by_key(|d| d.0);
    let any_device = devices.iter().any(|(_, s)| s.any_pressed);
    FrameInput {
        devices,
        enter: keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter]),
        pause: keys.just_pressed(KeyCode::Escape),
        reset_held: keys.pressed(KeyCode::Backspace),
        record: keys.just_pressed(KeyCode::F9),
        watch: keys.just_pressed(KeyCode::F10),
        room_delta: keys.just_pressed(KeyCode::PageDown) as i32 - keys.just_pressed(KeyCode::PageUp) as i32,
        hint: keys.just_pressed(KeyCode::F1),
        any_key: any_device || keys.get_just_pressed().next().is_some(),
        raw_keys: keys.get_just_pressed().map(|k| format!("{k:?}")).collect(),
        raw_pads,
        any_held: held,
    }
}

pub fn quit_pressed(keys: &ButtonInput<KeyCode>) -> bool {
    keys.any_pressed([KeyCode::SuperLeft, KeyCode::SuperRight]) && keys.just_pressed(KeyCode::KeyQ)
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use whey_art::Art;
    use whey_sfx::Sfx;
    use whey_view::glyph::{Act, DeviceKind, label};

    use super::*;
    use crate::bindings::{KEY_CAPS, PAD_CAPS, RESERVED_KEYS, RESERVED_PAD};
    use crate::game::{
        CARD_MIN_TICKS, Game, MENU_ITEMS, MenuItem, OPTION_ITEMS, OptionItem, PAUSE_ITEMS, PauseItem, PauseView,
        RESET_HOLD_TICKS, Screen,
    };

    const EVERY_BUTTON: [Buttons; 10] = [
        Buttons::LEFT,
        Buttons::RIGHT,
        Buttons::UP,
        Buttons::DOWN,
        Buttons::JUMP,
        Buttons::INTERACT,
        Buttons::ATTACK,
        Buttons::A1,
        Buttons::A2,
        Buttons::A3,
    ];

    fn stock() -> KeyMaps {
        KeyMaps::default()
    }

    /// The first key bound to `b`.
    fn key(m: &KeyMap, b: Buttons) -> KeyCode {
        m.buttons.iter().find(|(_, x)| *x == b).unwrap().0
    }

    fn layout(d: Device) -> KeyMap {
        let mut maps = stock();
        let i = maps.keys.iter().position(|m| m.device == d).unwrap();
        maps.keys.swap_remove(i)
    }

    #[test]
    fn no_key_is_bound_twice_and_every_layout_has_every_action() {
        assert_eq!(Bindings::default().conflict(), None);
        let mut seen = HashSet::new();
        for k in SHARED_KEYS {
            assert!(seen.insert(k), "{k:?} shared twice");
        }
        let maps = stock();
        for m in &maps.keys {
            for &k in m.buttons.iter().map(|b| &b.0).chain(&m.swap).chain(&m.reset) {
                assert!(seen.insert(k), "{k:?} ({:?}) is already bound", m.device);
            }
            for b in EVERY_BUTTON {
                assert!(m.buttons.iter().any(|(_, x)| *x == b), "{:?} has no {b:?}", m.device);
            }
        }
        assert!(!layout(Device::KeysC).reset.is_empty() && !layout(Device::KeysD).reset.is_empty());
    }

    /// The settings file names keys the way Bevy does, and every bindable name maps back.
    #[test]
    fn bindable_names_match_bevys_key_codes() {
        let keys: Vec<&str> = KEY_CAPS.iter().map(|k| k.0).collect();
        let codes: Vec<String> = KEY_CODES.iter().map(|k| format!("{k:?}")).collect();
        assert_eq!(keys, codes, "KEY_CAPS and KEY_CODES list the same keys in the same order");
        let pads: Vec<&str> = PAD_CAPS.iter().map(|k| k.0).collect();
        let buttons: Vec<String> = PAD_BUTTONS.iter().map(|b| format!("{b:?}")).collect();
        assert_eq!(pads, buttons);
        for (name, _) in RESERVED_KEYS {
            assert!(key_code(name).is_none(), "{name} is reserved");
        }
        for (name, _) in RESERVED_PAD {
            assert!(pad_button(name).is_none(), "{name} is reserved");
        }
        for k in SHARED_KEYS {
            assert!(RESERVED_KEYS.iter().any(|r| r.0 == format!("{k:?}")), "{k:?} can't be rebound");
        }
    }

    /// What a key's cap says, as `glyph::label` should print it.
    fn cap(k: KeyCode) -> String {
        let name = format!("{k:?}");
        let s = match k {
            KeyCode::Comma => ",",
            KeyCode::Period => ".",
            KeyCode::Semicolon => ";",
            KeyCode::Quote => "'",
            KeyCode::BracketLeft => "[",
            KeyCode::Slash => "/",
            KeyCode::Space => "SPACE",
            KeyCode::Tab => "TAB",
            KeyCode::Backspace => "BKSP",
            KeyCode::ArrowUp => "↑",
            KeyCode::ArrowDown => "↓",
            _ => return name.trim_start_matches("Key").trim_start_matches("Digit").to_string(),
        };
        s.to_string()
    }

    #[test]
    fn keycaps_match_the_bindings() {
        let acts = [
            (Act::Jump, Buttons::JUMP),
            (Act::Interact, Buttons::INTERACT),
            (Act::Attack, Buttons::ATTACK),
            (Act::A1, Buttons::A1),
            (Act::A2, Buttons::A2),
            (Act::A3, Buttons::A3),
            (Act::Up, Buttons::UP),
            (Act::Down, Buttons::DOWN),
        ];
        for m in &stock().keys {
            let d = m.device.kind();
            for (act, b) in acts {
                assert_eq!(label(d, act), cap(key(m, b)), "{d:?} {act:?}");
            }
            assert_eq!(label(d, Act::Swap), cap(m.swap[0]), "{d:?} swap");
            assert_eq!(
                label(d, Act::Reset),
                cap(m.reset.first().copied().unwrap_or(KeyCode::Backspace)),
                "{d:?} reset"
            );
        }
    }

    struct Keys {
        g: Game,
        keys: ButtonInput<KeyCode>,
        slots: PadSlots,
        maps: KeyMaps,
        /// Connected gamepads, as Bevy's gilrs plugin would spawn them.
        pads: Vec<(Entity, Gamepad)>,
    }

    impl Keys {
        /// A fresh game on the title menu, with no save folder (so New game takes slot 1).
        fn new() -> Keys {
            let assets = whey_sim::assets_dir();
            let art = Art::load(&assets).expect("art");
            let g = Game::new(&assets, art, None).expect("game");
            Keys { g, keys: ButtonInput::default(), slots: PadSlots::default(), maps: stock(), pads: Vec::new() }
        }

        /// One frame with exactly `down` held.
        fn frame(&mut self, down: &[KeyCode]) {
            self.frame_with_pads(down, &[]);
        }

        /// One frame with exactly `down` held on the keyboard and `pad_down` (pad index, button)
        /// on the connected gamepads.
        fn frame_with_pads(&mut self, down: &[KeyCode], pad_down: &[(usize, GamepadButton)]) {
            fn hold<T: Copy + Eq + std::hash::Hash + Send + Sync + 'static>(i: &mut ButtonInput<T>, down: &[T]) {
                i.clear();
                let held: Vec<T> = i.get_pressed().copied().collect();
                for k in held.into_iter().filter(|k| !down.contains(k)) {
                    i.release(k);
                }
                for &k in down {
                    i.press(k);
                }
            }
            hold(&mut self.keys, down);
            for (i, (_, pad)) in self.pads.iter_mut().enumerate() {
                let mine: Vec<GamepadButton> = pad_down.iter().filter(|p| p.0 == i).map(|p| p.1).collect();
                hold(pad.digital_mut(), &mine);
            }
            let pads: Vec<(Entity, &Gamepad)> = self.pads.iter().map(|(e, p)| (*e, p)).collect();
            self.maps.refresh(&self.g.settings.controls, self.g.controls_gen);
            let inp = frame_input(&self.keys, &pads, &mut self.slots, &self.maps);
            self.g.frame(&inp, 1);
        }

        fn tap(&mut self, k: KeyCode) {
            self.frame(&[k]);
            self.frame(&[]);
        }

        fn plug_in(&mut self, id: u32) {
            self.pads.push((Entity::from_raw_u32(id).unwrap(), Gamepad::default()));
        }

        fn pad_tap(&mut self, pad: usize, b: GamepadButton) {
            self.frame_with_pads(&[], &[(pad, b)]);
            self.frame_with_pads(&[], &[]);
        }

        /// Title menu, New game, the empty first slot: into the join lobby with nobody joined.
        fn enter_lobby(&mut self) {
            assert_eq!(self.g.screen, Screen::Menu { sel: 1 }, "starts on New game");
            self.tap(KeyCode::Enter);
            assert!(matches!(self.g.screen, Screen::Slots { sel: 0, load: false, .. }));
            self.tap(KeyCode::Enter);
            assert_eq!(self.g.screen, Screen::TITLE);
            assert!(self.g.players.list.is_empty());
        }

        /// Skip any story scene (Esc), wait out the room's title card, then press Enter to
        /// start the room.
        fn skip_card(&mut self) {
            if let Screen::Scene { .. } = self.g.screen {
                self.frame(&[KeyCode::Escape]);
                self.frame(&[]);
            }
            assert!(matches!(self.g.screen, Screen::Card { .. }), "no title card: {:?}", self.g.screen);
            for _ in 0..CARD_MIN_TICKS {
                self.frame(&[]);
            }
            self.frame(&[KeyCode::Enter]);
            self.frame(&[]);
            assert_eq!(self.g.screen, Screen::Play);
        }

        fn devices(&self) -> Vec<Device> {
            self.g.players.list.iter().map(|p| p.device).collect()
        }
    }

    #[test]
    fn each_layout_joins_with_its_own_jump_and_nothing_else() {
        for m in &stock().keys {
            let mut k = Keys::new();
            k.enter_lobby();
            // Interact with nobody joined goes back to the title menu, so leave it out here.
            let others = [Buttons::JUMP, Buttons::INTERACT];
            for (key, _) in m.buttons.iter().filter(|(_, b)| !others.contains(b)) {
                k.tap(*key);
            }
            k.frame(&m.swap);
            k.frame(&[]);
            assert!(k.g.players.list.is_empty(), "{:?}: only Jump joins", m.device);
            assert_eq!(k.g.screen, Screen::TITLE);
            k.frame(&[key(m, Buttons::JUMP)]);
            assert_eq!(k.devices(), [m.device]);
        }
    }

    #[test]
    fn four_keyboard_players_play_at_once() {
        let mut k = Keys::new();
        k.enter_lobby();
        let maps = stock();
        let jumps: Vec<KeyCode> = maps.keys.iter().map(|m| key(m, Buttons::JUMP)).collect();
        k.frame(&jumps);
        k.frame(&[]);
        assert_eq!(k.g.players.list.len(), 4);
        k.tap(KeyCode::Enter);
        k.skip_card();

        // A and C walk right, B and D walk left, all on the same frames.
        let right = |m: &KeyMap| [Device::KeysA, Device::KeysC].contains(&m.device);
        let held: Vec<KeyCode> =
            maps.keys.iter().map(|m| key(m, if right(m) { Buttons::RIGHT } else { Buttons::LEFT })).collect();
        k.frame(&held);
        let heroes = k.g.players.kinds();
        let input = k.g.players.input();
        for m in &maps.keys {
            let p = k.g.players.list.iter().find(|p| p.device == m.device).unwrap();
            assert_eq!(heroes[p.hero], Some(m.device.kind()));
            let want = if right(m) { Buttons::RIGHT } else { Buttons::LEFT };
            assert_eq!(input[p.hero], Some(want), "{:?}", m.device);
            assert!(k.g.world.hero_claimed(p.hero));
        }
    }

    #[test]
    fn c_and_d_hold_their_own_reset_once_joined() {
        for m in stock().keys.iter().filter(|m| !m.reset.is_empty()) {
            let reset = m.reset[0];
            let mut k = Keys::new();
            k.enter_lobby();
            k.frame(&[KeyCode::Space]);
            k.frame(&[KeyCode::Enter]);
            k.frame(&[]);
            k.skip_card();
            k.g.sounds.clear();
            for _ in 0..RESET_HOLD_TICKS + 5 {
                k.frame(&[reset]);
            }
            assert!(!k.g.sounds.contains(&Sfx::Reset), "{:?} hasn't joined", m.device);
            k.frame(&[]);
            k.g.players.join(m.device, &DeviceState::default());
            for _ in 0..RESET_HOLD_TICKS + 5 {
                k.frame(&[reset]);
            }
            assert!(k.g.sounds.contains(&Sfx::Reset), "{:?} holds {reset:?}", m.device);
        }
    }

    /// Every keyboard layout and a gamepad can find their way round the title menu: down to
    /// New game's slots and back out again.
    #[test]
    fn every_device_works_the_menus() {
        let at = |item| MENU_ITEMS.iter().position(|i| *i == item).unwrap();
        for m in &stock().keys {
            let mut k = Keys::new();
            let start = at(MenuItem::NewGame);
            for _ in 0..3 {
                k.tap(key(m, Buttons::DOWN));
            }
            assert_eq!(
                k.g.screen,
                Screen::Menu { sel: at(MenuItem::Options) },
                "{:?} skips Load and Room select",
                m.device
            );
            for _ in 0..3 {
                k.tap(key(m, Buttons::UP));
            }
            k.tap(key(m, Buttons::JUMP));
            assert!(matches!(k.g.screen, Screen::Slots { load: false, .. }), "{:?} picks", m.device);
            k.tap(key(m, Buttons::INTERACT));
            assert_eq!(k.g.screen, Screen::Menu { sel: start }, "{:?} backs out", m.device);
            k.tap(key(m, Buttons::JUMP));
            k.tap(key(m, Buttons::JUMP));
            assert_eq!(k.g.screen, Screen::TITLE);
            assert_eq!(k.devices(), [m.device], "picking a slot with Jump joins that player");
        }

        let mut k = Keys::new();
        k.plug_in(7);
        for _ in 0..3 {
            k.pad_tap(0, GamepadButton::DPadDown);
        }
        assert_eq!(k.g.screen, Screen::Menu { sel: at(MenuItem::Options) });
        k.pad_tap(0, GamepadButton::South);
        assert!(matches!(k.g.screen, Screen::Options { sel: 0, .. }));
        k.pad_tap(0, GamepadButton::DPadRight);
        assert_eq!(k.g.settings.music_volume, 9);
        k.pad_tap(0, GamepadButton::Start);
        assert!(matches!(k.g.screen, Screen::Menu { .. }), "Start backs out");
        for _ in 0..3 {
            k.pad_tap(0, GamepadButton::DPadUp);
        }
        k.pad_tap(0, GamepadButton::South);
        k.pad_tap(0, GamepadButton::South);
        assert_eq!(k.g.screen, Screen::TITLE);
        assert_eq!(k.devices(), [Device::Pad(0)]);

        // Esc leaves the lobby, keeping whoever joined, and the menu now starts on Continue.
        k.tap(KeyCode::Escape);
        assert_eq!(k.g.screen, Screen::Menu { sel: at(MenuItem::Continue) });
        k.tap(KeyCode::Enter);
        assert_eq!(k.g.screen, Screen::TITLE);
        assert_eq!(k.devices(), [Device::Pad(0)]);
    }

    fn open_remap(k: &mut Keys, d: DeviceKind) {
        let options = MENU_ITEMS.iter().position(|i| *i == MenuItem::Options).unwrap();
        k.g.screen = Screen::Menu { sel: options };
        k.tap(KeyCode::Enter);
        let row = OPTION_ITEMS.iter().position(|i| *i == OptionItem::Controls(d)).unwrap();
        for _ in 0..row {
            k.tap(KeyCode::ArrowDown);
        }
        k.tap(KeyCode::Enter);
        assert!(matches!(k.g.screen, Screen::Remap { device, sel: 0, capture: false, .. } if device == d));
    }

    /// Remapping in the options screen: the next key pressed is bound, keys already taken are
    /// refused, and the new key works at once.
    /// Letters are letters on the code screen, even the ones that move somebody.
    #[test]
    fn a_room_code_can_be_typed_or_dialled_in() {
        let mut k = Keys::new();
        for _ in 0..2 {
            k.tap(KeyCode::KeyS);
        }
        assert_eq!(
            k.g.screen,
            Screen::Menu { sel: MENU_ITEMS.iter().position(|i| *i == MenuItem::JoinOnline).unwrap() }
        );
        k.tap(KeyCode::Space);
        assert_eq!(k.g.screen, Screen::JoinCode);
        for key in [KeyCode::KeyW, KeyCode::KeyA, KeyCode::KeyD, KeyCode::Digit7, KeyCode::KeyX, KeyCode::Backspace] {
            k.tap(key);
        }
        assert_eq!(k.g.code_entry, "WD7", "A isn't in any code");
        k.tap(KeyCode::Enter);
        assert_eq!(k.g.screen, Screen::JoinCode, "too short");
        k.plug_in(7);
        k.pad_tap(0, GamepadButton::DPadRight);
        k.pad_tap(0, GamepadButton::DPadDown);
        assert_eq!(k.g.code_entry, "WD74");
        k.pad_tap(0, GamepadButton::DPadLeft);
        assert_eq!(k.g.code_entry, "WD7");
        k.tap(KeyCode::Escape);
        assert!(matches!(k.g.screen, Screen::Menu { .. }));
    }

    #[test]
    fn remapped_keys_take_effect_at_once() {
        let mut k = Keys::new();
        open_remap(&mut k, DeviceKind::KeysA);
        // Down to Jump, then wait for a key.
        let jump = Bind::KEYS.iter().position(|b| *b == Bind::Jump).unwrap();
        for _ in 0..jump {
            k.tap(KeyCode::KeyS);
        }
        k.tap(KeyCode::Space);
        assert!(matches!(k.g.screen, Screen::Remap { capture: true, .. }));
        k.tap(KeyCode::KeyK);
        assert!(k.g.toast.as_ref().is_some_and(|t| t.0.contains("KEYBOARD B")), "K is B's Jump: {:?}", k.g.toast);
        assert_eq!(k.g.settings.controls.get(DeviceKind::KeysA, Bind::Jump), ["Space"]);
        k.tap(KeyCode::Space);
        k.frame(&[KeyCode::KeyR]);
        assert!(matches!(k.g.screen, Screen::Remap { capture: false, .. }));
        assert_eq!(k.g.settings.controls.get(DeviceKind::KeysA, Bind::Jump), ["KeyR"]);
        assert_eq!(label(DeviceKind::KeysA, Act::Jump), "SPACE", "keycaps follow only while drawing");
        // R is still down: it mustn't also press the row under the cursor.
        k.frame(&[KeyCode::KeyR]);
        k.frame(&[]);
        assert!(matches!(k.g.screen, Screen::Remap { capture: false, .. }));

        k.tap(KeyCode::Escape);
        k.tap(KeyCode::Escape);
        assert!(matches!(k.g.screen, Screen::Menu { .. }));
        k.g.screen = Screen::Menu { sel: 1 };
        k.enter_lobby();
        k.tap(KeyCode::Space);
        assert!(k.g.players.list.is_empty(), "Space no longer jumps for A");
        k.tap(KeyCode::KeyR);
        assert_eq!(k.devices(), [Device::KeysA]);
    }

    #[test]
    fn pads_remap_with_the_pad_and_start_cancels() {
        let mut k = Keys::new();
        k.plug_in(9);
        open_remap(&mut k, DeviceKind::Pad);
        k.pad_tap(0, GamepadButton::South);
        assert!(matches!(k.g.screen, Screen::Remap { capture: true, .. }));
        k.tap(KeyCode::KeyR);
        assert!(matches!(k.g.screen, Screen::Remap { capture: true, .. }), "the keyboard can't bind a pad button");
        k.pad_tap(0, GamepadButton::DPadUp);
        assert!(k.g.toast.as_ref().is_some_and(|t| t.0.contains("RESERVED")));
        k.pad_tap(0, GamepadButton::South);
        k.pad_tap(0, GamepadButton::LeftThumb);
        assert_eq!(k.g.settings.controls.get(DeviceKind::Pad, Bind::Jump), ["LeftThumb"]);
        k.pad_tap(0, GamepadButton::LeftThumb);
        assert!(matches!(k.g.screen, Screen::Remap { capture: true, .. }), "L3 is Jump now");
        k.pad_tap(0, GamepadButton::Start);
        assert!(matches!(k.g.screen, Screen::Remap { capture: false, .. }), "Start cancels");
        assert_eq!(k.g.settings.controls.get(DeviceKind::Pad, Bind::Jump), ["LeftThumb"]);
    }

    /// Parsec on a Windows host hands each guest a virtual XInput pad that can appear or vanish
    /// at any moment. Four pads play at once; a guest who drops and reconnects gets the same
    /// slot back and rejoins mid-game from the pause menu's Players screen.
    #[test]
    fn four_pads_play_and_a_hot_plugged_pad_joins_mid_game() {
        let mut k = Keys::new();
        for id in 100..104 {
            k.plug_in(id);
        }
        k.enter_lobby();
        let all_jump: Vec<(usize, GamepadButton)> = (0..4).map(|i| (i, GamepadButton::South)).collect();
        k.frame_with_pads(&[], &all_jump);
        k.frame(&[]);
        assert_eq!(k.devices(), (0..4).map(Device::Pad).collect::<Vec<_>>());
        k.pad_tap(0, GamepadButton::South);
        k.skip_card();

        let dirs =
            [GamepadButton::DPadRight, GamepadButton::DPadLeft, GamepadButton::DPadRight, GamepadButton::DPadLeft];
        let held: Vec<(usize, GamepadButton)> = dirs.iter().copied().enumerate().collect();
        k.frame_with_pads(&[], &held);
        let input = k.g.players.input();
        for (i, b) in dirs.iter().enumerate() {
            let p = k.g.players.list.iter().find(|p| p.device == Device::Pad(i as u8)).unwrap();
            let want = if *b == GamepadButton::DPadRight { Buttons::RIGHT } else { Buttons::LEFT };
            assert_eq!(input[p.hero], Some(want), "pad {i}");
        }
        k.frame(&[]);

        // Guest 2's connection drops: their pad vanishes and so does their player.
        let lost = k.g.players.list.iter().find(|p| p.device == Device::Pad(1)).unwrap().hero;
        k.pads.remove(1);
        k.frame(&[]);
        assert_eq!(k.devices(), [Device::Pad(0), Device::Pad(2), Device::Pad(3)]);
        assert!(!k.g.world.hero_claimed(lost));
        assert_eq!(k.g.screen, Screen::Play);

        // They reconnect with a brand-new virtual pad, which takes the free slot.
        k.plug_in(200);
        k.pad_tap(3, GamepadButton::Start);
        assert!(matches!(k.g.screen, Screen::Pause { .. }), "an unjoined pad can pause");
        let to_players = PAUSE_ITEMS.len() - PAUSE_ITEMS.iter().position(|i| *i == PauseItem::Players).unwrap();
        for _ in 0..to_players {
            k.pad_tap(0, GamepadButton::DPadUp);
        }
        k.pad_tap(0, GamepadButton::South);
        assert!(matches!(k.g.screen, Screen::Pause { view: PauseView::Players, .. }));
        k.pad_tap(3, GamepadButton::South);
        assert_eq!(
            k.devices(),
            [Device::Pad(0), Device::Pad(2), Device::Pad(3), Device::Pad(1)],
            "the new pad is PAD 2 again"
        );
        assert_eq!(k.g.players.kinds()[lost], Some(DeviceKind::Pad), "the rejoining guest takes the free hero");

        k.pad_tap(3, GamepadButton::Start);
        k.pad_tap(3, GamepadButton::Start);
        assert_eq!(k.g.screen, Screen::Play);
        k.frame_with_pads(&[], &[(3, GamepadButton::DPadRight)]);
        assert_eq!(k.g.players.input()[lost], Some(Buttons::RIGHT));
        assert!(k.g.world.hero_claimed(lost));
    }
}
