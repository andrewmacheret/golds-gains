//! Bevy keyboard/gamepad state to `FrameInput`.

use bevy::input::gamepad::{Gamepad, GamepadButton};
use bevy::prelude::*;
use whey_sim::Buttons;

use crate::game::FrameInput;
use crate::players::{Device, DeviceState, stick_dirs};

const STICK_DEADZONE: f32 = 0.5;

struct KeyMap {
    device: Device,
    buttons: &'static [(KeyCode, Buttons)],
    swap: KeyCode,
    /// Its own hold-to-reset key. Layouts A and B share Backspace instead.
    reset: Option<KeyCode>,
}

/// Four layouts on one keyboard, so up to four players share a keyboard, or a Parsec host on
/// a Mac, where every guest's keys arrive on the host's one keyboard. A and B are the couch
/// halves; C and D each pair a movement cluster with buttons for the other hand, and fit a
/// laptop keyboard without a numpad. Enter, Esc and Backspace are shared.
const KEYMAPS: [KeyMap; 4] = [
    KeyMap {
        device: Device::KeysA,
        buttons: &[
            (KeyCode::KeyA, Buttons::LEFT),
            (KeyCode::KeyD, Buttons::RIGHT),
            (KeyCode::KeyW, Buttons::UP),
            (KeyCode::KeyS, Buttons::DOWN),
            (KeyCode::Space, Buttons::JUMP),
            (KeyCode::KeyE, Buttons::INTERACT),
            (KeyCode::KeyQ, Buttons::ATTACK),
            (KeyCode::Digit1, Buttons::A1),
            (KeyCode::Digit2, Buttons::A2),
            (KeyCode::Digit3, Buttons::A3),
        ],
        swap: KeyCode::Tab,
        reset: None,
    },
    KeyMap {
        device: Device::KeysB,
        buttons: &[
            (KeyCode::ArrowLeft, Buttons::LEFT),
            (KeyCode::ArrowRight, Buttons::RIGHT),
            (KeyCode::ArrowUp, Buttons::UP),
            (KeyCode::ArrowDown, Buttons::DOWN),
            (KeyCode::KeyK, Buttons::JUMP),
            (KeyCode::KeyL, Buttons::INTERACT),
            (KeyCode::KeyJ, Buttons::ATTACK),
            (KeyCode::KeyU, Buttons::A1),
            (KeyCode::KeyI, Buttons::A2),
            (KeyCode::KeyO, Buttons::A3),
        ],
        swap: KeyCode::KeyP,
        reset: None,
    },
    // Left hand on TFGH, right hand on N M , . with the abilities on 7 8 9 above them.
    KeyMap {
        device: Device::KeysC,
        buttons: &[
            (KeyCode::KeyF, Buttons::LEFT),
            (KeyCode::KeyH, Buttons::RIGHT),
            (KeyCode::KeyT, Buttons::UP),
            (KeyCode::KeyG, Buttons::DOWN),
            (KeyCode::KeyM, Buttons::JUMP),
            (KeyCode::Comma, Buttons::INTERACT),
            (KeyCode::KeyN, Buttons::ATTACK),
            (KeyCode::Digit7, Buttons::A1),
            (KeyCode::Digit8, Buttons::A2),
            (KeyCode::Digit9, Buttons::A3),
        ],
        swap: KeyCode::Period,
        reset: Some(KeyCode::Digit0),
    },
    // Right hand on the [ ; ' / diamond (or the numpad), left hand on Z X C V and 4 5 6.
    KeyMap {
        device: Device::KeysD,
        buttons: &[
            (KeyCode::Semicolon, Buttons::LEFT),
            (KeyCode::Quote, Buttons::RIGHT),
            (KeyCode::BracketLeft, Buttons::UP),
            (KeyCode::Slash, Buttons::DOWN),
            (KeyCode::Numpad4, Buttons::LEFT),
            (KeyCode::Numpad6, Buttons::RIGHT),
            (KeyCode::Numpad8, Buttons::UP),
            (KeyCode::Numpad5, Buttons::DOWN),
            (KeyCode::Numpad2, Buttons::DOWN),
            (KeyCode::KeyX, Buttons::JUMP),
            (KeyCode::KeyC, Buttons::INTERACT),
            (KeyCode::KeyZ, Buttons::ATTACK),
            (KeyCode::Digit4, Buttons::A1),
            (KeyCode::Digit5, Buttons::A2),
            (KeyCode::Digit6, Buttons::A3),
        ],
        swap: KeyCode::KeyV,
        reset: Some(KeyCode::KeyB),
    },
];

/// Keys every keyboard player shares (`frame_input` reads them directly).
#[cfg(test)]
const SHARED_KEYS: [KeyCode; 9] = [
    KeyCode::Enter,
    KeyCode::NumpadEnter,
    KeyCode::Escape,
    KeyCode::Backspace,
    KeyCode::F1,
    KeyCode::F9,
    KeyCode::F10,
    KeyCode::PageUp,
    KeyCode::PageDown,
];

const PAD: [(GamepadButton, Buttons); 10] = [
    (GamepadButton::DPadLeft, Buttons::LEFT),
    (GamepadButton::DPadRight, Buttons::RIGHT),
    (GamepadButton::DPadUp, Buttons::UP),
    (GamepadButton::DPadDown, Buttons::DOWN),
    (GamepadButton::South, Buttons::JUMP),
    (GamepadButton::East, Buttons::INTERACT),
    (GamepadButton::West, Buttons::ATTACK),
    (GamepadButton::North, Buttons::A1),
    (GamepadButton::LeftTrigger2, Buttons::A2),
    (GamepadButton::RightTrigger2, Buttons::A3),
];

fn keyboard(keys: &ButtonInput<KeyCode>, map: &KeyMap) -> DeviceState {
    let mut st = DeviceState::default();
    for &(k, b) in map.buttons {
        if keys.pressed(k) {
            st.held = st.held.with(b);
        }
        if keys.just_pressed(k) {
            st.pressed = st.pressed.with(b);
        }
    }
    if keys.just_pressed(map.swap) {
        st.swap = 1;
    }
    st.reset_held = map.reset.is_some_and(|k| keys.pressed(k));
    st.any_pressed = !st.pressed.is_empty() || st.swap != 0;
    st
}

fn gamepad(pad: &Gamepad) -> DeviceState {
    let mut st = DeviceState::default();
    for &(g, b) in &PAD {
        if pad.pressed(g) {
            st.held = st.held.with(b);
        }
        if pad.just_pressed(g) {
            st.pressed = st.pressed.with(b);
        }
    }
    let stick = pad.left_stick();
    st.held = st.held | stick_dirs(stick.x, stick.y, STICK_DEADZONE);
    if pad.just_pressed(GamepadButton::LeftTrigger) {
        st.swap = -1;
    } else if pad.just_pressed(GamepadButton::RightTrigger) {
        st.swap = 1;
    }
    st.start = pad.just_pressed(GamepadButton::Start);
    st.reset_held = pad.pressed(GamepadButton::Select);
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

pub fn frame_input(keys: &ButtonInput<KeyCode>, pads: &[(Entity, &Gamepad)], slots: &mut PadSlots) -> FrameInput {
    slots.retain(&pads.iter().map(|p| p.0).collect::<Vec<_>>());
    let mut devices: Vec<_> = KEYMAPS.iter().map(|m| (m.device, keyboard(keys, m))).collect();
    for &(e, pad) in pads {
        devices.push((Device::Pad(slots.slot(e)), gamepad(pad)));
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
    use crate::game::{CARD_MIN_TICKS, Game, PAUSE_ITEMS, PauseItem, PauseView, RESET_HOLD_TICKS, Screen};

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

    fn map(d: Device) -> &'static KeyMap {
        KEYMAPS.iter().find(|m| m.device == d).unwrap()
    }

    /// The first (non-numpad) key bound to `b`.
    fn key(m: &KeyMap, b: Buttons) -> KeyCode {
        m.buttons.iter().find(|(_, x)| *x == b).unwrap().0
    }

    #[test]
    fn no_key_is_bound_twice_and_every_layout_has_every_action() {
        let mut seen = HashSet::new();
        for k in SHARED_KEYS {
            assert!(seen.insert(k), "{k:?} shared twice");
        }
        for m in &KEYMAPS {
            for k in m.buttons.iter().map(|b| b.0).chain([m.swap]).chain(m.reset) {
                assert!(seen.insert(k), "{k:?} ({:?}) is already bound", m.device);
            }
            for b in EVERY_BUTTON {
                assert!(m.buttons.iter().any(|(_, x)| *x == b), "{:?} has no {b:?}", m.device);
            }
        }
        assert!(map(Device::KeysC).reset.is_some() && map(Device::KeysD).reset.is_some());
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
        for m in &KEYMAPS {
            let d = m.device.kind();
            for (act, b) in acts {
                assert_eq!(label(d, act), cap(key(m, b)), "{d:?} {act:?}");
            }
            assert_eq!(label(d, Act::Swap), cap(m.swap), "{d:?} swap");
            assert_eq!(label(d, Act::Reset), cap(m.reset.unwrap_or(KeyCode::Backspace)), "{d:?} reset");
        }
    }

    struct Keys {
        g: Game,
        keys: ButtonInput<KeyCode>,
        slots: PadSlots,
        /// Connected gamepads, as Bevy's gilrs plugin would spawn them.
        pads: Vec<(Entity, Gamepad)>,
    }

    impl Keys {
        fn new() -> Keys {
            let assets = whey_sim::assets_dir();
            let art = Art::load(&assets).expect("art");
            let g = Game::new(&assets, art, None).expect("game");
            Keys { g, keys: ButtonInput::default(), slots: PadSlots::default(), pads: Vec::new() }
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
            let inp = frame_input(&self.keys, &pads, &mut self.slots);
            self.g.frame(&inp, 1);
        }

        fn plug_in(&mut self, id: u32) {
            self.pads.push((Entity::from_raw_u32(id).unwrap(), Gamepad::default()));
        }

        fn pad_tap(&mut self, pad: usize, b: GamepadButton) {
            self.frame_with_pads(&[], &[(pad, b)]);
            self.frame_with_pads(&[], &[]);
        }

        /// Wait out the room's title card, then press Enter to start the room.
        fn skip_card(&mut self) {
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
        for m in &KEYMAPS {
            let mut k = Keys::new();
            k.frame(&[]);
            for (key, _) in m.buttons.iter().filter(|(_, b)| *b != Buttons::JUMP) {
                k.frame(&[*key]);
                k.frame(&[]);
            }
            k.frame(&[m.swap]);
            k.frame(&[]);
            assert!(k.g.players.list.is_empty(), "{:?}: only Jump joins", m.device);
            k.frame(&[key(m, Buttons::JUMP)]);
            let devices: Vec<Device> = k.g.players.list.iter().map(|p| p.device).collect();
            assert_eq!(devices, [m.device]);
        }
    }

    #[test]
    fn four_keyboard_players_play_at_once() {
        let mut k = Keys::new();
        k.frame(&[]);
        let jumps: Vec<KeyCode> = KEYMAPS.iter().map(|m| key(m, Buttons::JUMP)).collect();
        k.frame(&jumps);
        k.frame(&[]);
        assert_eq!(k.g.players.list.len(), 4);
        k.frame(&[KeyCode::Enter]);
        k.frame(&[]);
        k.skip_card();

        // A and C walk right, B and D walk left, all on the same frames.
        let right = |m: &KeyMap| [Device::KeysA, Device::KeysC].contains(&m.device);
        let held: Vec<KeyCode> =
            KEYMAPS.iter().map(|m| key(m, if right(m) { Buttons::RIGHT } else { Buttons::LEFT })).collect();
        k.frame(&held);
        let heroes = k.g.players.kinds();
        let input = k.g.players.input();
        for m in &KEYMAPS {
            let p = k.g.players.list.iter().find(|p| p.device == m.device).unwrap();
            assert_eq!(heroes[p.hero], Some(m.device.kind()));
            let want = if right(m) { Buttons::RIGHT } else { Buttons::LEFT };
            assert_eq!(input[p.hero], Some(want), "{:?}", m.device);
            assert!(k.g.world.hero_claimed(p.hero));
        }
    }

    #[test]
    fn c_and_d_hold_their_own_reset_once_joined() {
        for m in KEYMAPS.iter().filter(|m| m.reset.is_some()) {
            let reset = m.reset.unwrap();
            let mut k = Keys::new();
            k.frame(&[]);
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

    /// Parsec on a Windows host hands each guest a virtual XInput pad that can appear or vanish
    /// at any moment. Four pads play at once; a guest who drops and reconnects gets the same
    /// slot back and rejoins mid-game from the pause menu's Players screen.
    #[test]
    fn four_pads_play_and_a_hot_plugged_pad_joins_mid_game() {
        let mut k = Keys::new();
        for id in 100..104 {
            k.plug_in(id);
        }
        k.frame(&[]);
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
