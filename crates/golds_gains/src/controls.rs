//! Bevy keyboard/gamepad state to `FrameInput`.

use bevy::input::gamepad::{Gamepad, GamepadButton};
use bevy::prelude::*;
use whey_sim::Buttons;

use crate::game::FrameInput;
use crate::players::{Device, DeviceState, stick_dirs};

const STICK_DEADZONE: f32 = 0.5;

struct KeyMap {
    buttons: [(KeyCode, Buttons); 10],
    swap: KeyCode,
}

const KEYS_A: KeyMap = KeyMap {
    buttons: [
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
};

const KEYS_B: KeyMap = KeyMap {
    buttons: [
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
};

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
    for &(k, b) in &map.buttons {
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
    let mut devices = vec![(Device::KeysA, keyboard(keys, &KEYS_A)), (Device::KeysB, keyboard(keys, &KEYS_B))];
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
        hint: keys.just_pressed(KeyCode::KeyH),
        any_key: any_device || keys.get_just_pressed().next().is_some(),
    }
}

pub fn quit_pressed(keys: &ButtonInput<KeyCode>) -> bool {
    keys.any_pressed([KeyCode::SuperLeft, KeyCode::SuperRight]) && keys.just_pressed(KeyCode::KeyQ)
}
