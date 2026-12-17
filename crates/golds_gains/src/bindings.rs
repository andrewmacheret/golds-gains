//! Remappable controls: which keys each keyboard layout uses and which buttons every gamepad
//! uses, stored by name in the settings file. Bevy-free; `controls` turns the names into
//! `KeyCode`s and `GamepadButton`s, and `keycaps` tells the glyphs what to print.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use whey_view::glyph::{Act, DeviceKind};

/// Something a player can rebind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Bind {
    Left,
    Right,
    Up,
    Down,
    Jump,
    Interact,
    Attack,
    A1,
    A2,
    A3,
    /// Gamepad only: swap to the previous hero.
    SwapBack,
    /// Swap to the next hero.
    Swap,
    /// Hold to reset the room.
    Reset,
}

impl Bind {
    /// What a keyboard layout can rebind, in the order the remap screen lists them.
    pub const KEYS: [Bind; 12] = [
        Bind::Left,
        Bind::Right,
        Bind::Up,
        Bind::Down,
        Bind::Jump,
        Bind::Interact,
        Bind::Attack,
        Bind::A1,
        Bind::A2,
        Bind::A3,
        Bind::Swap,
        Bind::Reset,
    ];
    /// What a gamepad can rebind. The D-pad, left stick and Start stay put so a pad can
    /// always find its way back to the menus.
    pub const PAD: [Bind; 9] = [
        Bind::Jump,
        Bind::Interact,
        Bind::Attack,
        Bind::A1,
        Bind::A2,
        Bind::A3,
        Bind::SwapBack,
        Bind::Swap,
        Bind::Reset,
    ];

    pub fn for_device(d: DeviceKind) -> &'static [Bind] {
        if d == DeviceKind::Pad { &Bind::PAD } else { &Bind::KEYS }
    }

    pub fn name(self, d: DeviceKind) -> &'static str {
        match self {
            Bind::Left => "LEFT",
            Bind::Right => "RIGHT",
            Bind::Up => "UP / CLIMB / AIM",
            Bind::Down => "DOWN",
            Bind::Jump => "JUMP",
            Bind::Interact => "GRAB, THROW, USE",
            Bind::Attack => "ATTACK",
            Bind::A1 => "ABILITY 1",
            Bind::A2 => "ABILITY 2",
            Bind::A3 => "ABILITY 3",
            Bind::SwapBack => "SWAP HERO BACK",
            Bind::Swap if d == DeviceKind::Pad => "SWAP HERO NEXT",
            Bind::Swap => "SWAP HERO",
            Bind::Reset => "RESET ROOM (HOLD)",
        }
    }
}

/// One device's bindings: each action's keys or buttons, the one shown on keycaps first.
pub type Layout = BTreeMap<Bind, Vec<String>>;

/// Every device's bindings. Keys and buttons are named as Bevy prints them (`KeyA`, `Space`,
/// `South`), which the settings file stores.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Bindings {
    /// Keyboard layouts A, B, C and D.
    pub keys: [Layout; 4],
    /// Every gamepad.
    pub pad: Layout,
}

/// Bindable keyboard keys and what their keycaps say.
pub const KEY_CAPS: &[(&str, &str)] = &[
    ("KeyA", "A"),
    ("KeyB", "B"),
    ("KeyC", "C"),
    ("KeyD", "D"),
    ("KeyE", "E"),
    ("KeyF", "F"),
    ("KeyG", "G"),
    ("KeyH", "H"),
    ("KeyI", "I"),
    ("KeyJ", "J"),
    ("KeyK", "K"),
    ("KeyL", "L"),
    ("KeyM", "M"),
    ("KeyN", "N"),
    ("KeyO", "O"),
    ("KeyP", "P"),
    ("KeyQ", "Q"),
    ("KeyR", "R"),
    ("KeyS", "S"),
    ("KeyT", "T"),
    ("KeyU", "U"),
    ("KeyV", "V"),
    ("KeyW", "W"),
    ("KeyX", "X"),
    ("KeyY", "Y"),
    ("KeyZ", "Z"),
    ("Digit0", "0"),
    ("Digit1", "1"),
    ("Digit2", "2"),
    ("Digit3", "3"),
    ("Digit4", "4"),
    ("Digit5", "5"),
    ("Digit6", "6"),
    ("Digit7", "7"),
    ("Digit8", "8"),
    ("Digit9", "9"),
    ("Comma", ","),
    ("Period", "."),
    ("Semicolon", ";"),
    ("Quote", "'"),
    ("BracketLeft", "["),
    ("BracketRight", "]"),
    ("Slash", "/"),
    ("Backslash", "BSLASH"),
    ("Minus", "-"),
    ("Equal", "="),
    ("Backquote", "~"),
    ("Space", "SPACE"),
    ("Tab", "TAB"),
    ("CapsLock", "CAPS"),
    ("ShiftLeft", "LSHIFT"),
    ("ShiftRight", "RSHIFT"),
    ("ControlLeft", "LCTRL"),
    ("ControlRight", "RCTRL"),
    ("AltLeft", "LALT"),
    ("AltRight", "RALT"),
    ("ArrowLeft", "←"),
    ("ArrowRight", "→"),
    ("ArrowUp", "↑"),
    ("ArrowDown", "↓"),
    ("Home", "HOME"),
    ("End", "END"),
    ("Insert", "INS"),
    ("Delete", "DEL"),
    ("Numpad0", "NUM0"),
    ("Numpad1", "NUM1"),
    ("Numpad2", "NUM2"),
    ("Numpad3", "NUM3"),
    ("Numpad4", "NUM4"),
    ("Numpad5", "NUM5"),
    ("Numpad6", "NUM6"),
    ("Numpad7", "NUM7"),
    ("Numpad8", "NUM8"),
    ("Numpad9", "NUM9"),
    ("NumpadAdd", "NUM+"),
    ("NumpadSubtract", "NUM-"),
    ("NumpadMultiply", "NUM*"),
    ("NumpadDivide", "NUM/"),
    ("NumpadDecimal", "NUM."),
    ("F2", "F2"),
    ("F3", "F3"),
    ("F4", "F4"),
    ("F5", "F5"),
    ("F6", "F6"),
    ("F7", "F7"),
    ("F8", "F8"),
    ("F11", "F11"),
    ("F12", "F12"),
];

/// Keys every keyboard player shares (menus, reset, dev tools), which can't be rebound.
pub const RESERVED_KEYS: &[(&str, &str)] = &[
    ("Enter", "ENTER"),
    ("NumpadEnter", "ENTER"),
    ("Escape", "ESC"),
    ("Backspace", "BKSP"),
    ("F1", "F1"),
    ("F9", "F9"),
    ("F10", "F10"),
    ("PageUp", "PGUP"),
    ("PageDown", "PGDN"),
    ("SuperLeft", "CMD"),
    ("SuperRight", "CMD"),
];

/// Bindable gamepad buttons and their labels.
pub const PAD_CAPS: &[(&str, &str)] = &[
    ("South", "A"),
    ("East", "B"),
    ("West", "X"),
    ("North", "Y"),
    ("LeftTrigger", "LB"),
    ("RightTrigger", "RB"),
    ("LeftTrigger2", "LT"),
    ("RightTrigger2", "RT"),
    ("Select", "SELECT"),
    ("LeftThumb", "L3"),
    ("RightThumb", "R3"),
];

/// Buttons that always do the same thing on every pad.
pub const RESERVED_PAD: &[(&str, &str)] =
    &[("Start", "START"), ("DPadUp", "D-PAD"), ("DPadDown", "D-PAD"), ("DPadLeft", "D-PAD"), ("DPadRight", "D-PAD")];

/// Movement keycaps longer than this (a 12-letter cap fills a help-page column) say CUSTOM.
const MOVE_CAP_MAX: usize = 12;

fn lookup(table: &[(&'static str, &'static str)], name: &str) -> Option<&'static str> {
    table.iter().find(|(n, _)| *n == name).map(|(_, c)| *c)
}

/// The keycap for a key or button name (`None` if it can't be bound).
pub fn cap(pad: bool, name: &str) -> Option<&'static str> {
    lookup(if pad { PAD_CAPS } else { KEY_CAPS }, name)
}

fn layout(entries: &[(Bind, &[&str])]) -> Layout {
    entries.iter().map(|(b, keys)| (*b, keys.iter().map(|k| k.to_string()).collect())).collect()
}

impl Default for Bindings {
    /// Four layouts on one keyboard, so up to four players share a keyboard, or a Parsec host
    /// on a Mac, where every guest's keys arrive on the host's one keyboard. A and B are the
    /// couch halves; C and D each pair a movement cluster with buttons for the other hand, and
    /// fit a laptop keyboard without a numpad. A and B hold the shared Backspace to reset.
    fn default() -> Bindings {
        use Bind::*;
        Bindings {
            keys: [
                layout(&[
                    (Left, &["KeyA"]),
                    (Right, &["KeyD"]),
                    (Up, &["KeyW"]),
                    (Down, &["KeyS"]),
                    (Jump, &["Space"]),
                    (Interact, &["KeyE"]),
                    (Attack, &["KeyQ"]),
                    (A1, &["Digit1"]),
                    (A2, &["Digit2"]),
                    (A3, &["Digit3"]),
                    (Swap, &["Tab"]),
                    (Reset, &[]),
                ]),
                layout(&[
                    (Left, &["ArrowLeft"]),
                    (Right, &["ArrowRight"]),
                    (Up, &["ArrowUp"]),
                    (Down, &["ArrowDown"]),
                    (Jump, &["KeyK"]),
                    (Interact, &["KeyL"]),
                    (Attack, &["KeyJ"]),
                    (A1, &["KeyU"]),
                    (A2, &["KeyI"]),
                    (A3, &["KeyO"]),
                    (Swap, &["KeyP"]),
                    (Reset, &[]),
                ]),
                // Left hand on TFGH, right hand on N M , . with the abilities on 7 8 9 above them.
                layout(&[
                    (Left, &["KeyF"]),
                    (Right, &["KeyH"]),
                    (Up, &["KeyT"]),
                    (Down, &["KeyG"]),
                    (Jump, &["KeyM"]),
                    (Interact, &["Comma"]),
                    (Attack, &["KeyN"]),
                    (A1, &["Digit7"]),
                    (A2, &["Digit8"]),
                    (A3, &["Digit9"]),
                    (Swap, &["Period"]),
                    (Reset, &["Digit0"]),
                ]),
                // Right hand on the [ ; ' / diamond (or the numpad), left hand on Z X C V and 4 5 6.
                layout(&[
                    (Left, &["Semicolon", "Numpad4"]),
                    (Right, &["Quote", "Numpad6"]),
                    (Up, &["BracketLeft", "Numpad8"]),
                    (Down, &["Slash", "Numpad5", "Numpad2"]),
                    (Jump, &["KeyX"]),
                    (Interact, &["KeyC"]),
                    (Attack, &["KeyZ"]),
                    (A1, &["Digit4"]),
                    (A2, &["Digit5"]),
                    (A3, &["Digit6"]),
                    (Swap, &["KeyV"]),
                    (Reset, &["KeyB"]),
                ]),
            ],
            pad: layout(&[
                (Jump, &["South"]),
                (Interact, &["East"]),
                (Attack, &["West"]),
                (A1, &["North"]),
                (A2, &["LeftTrigger2"]),
                (A3, &["RightTrigger2"]),
                (SwapBack, &["LeftTrigger"]),
                (Swap, &["RightTrigger"]),
                (Reset, &["Select"]),
            ]),
        }
    }
}

const KEYBOARDS: [DeviceKind; 4] = [DeviceKind::KeysA, DeviceKind::KeysB, DeviceKind::KeysC, DeviceKind::KeysD];

impl Bindings {
    pub fn layout(&self, d: DeviceKind) -> &Layout {
        match d {
            DeviceKind::KeysA => &self.keys[0],
            DeviceKind::KeysB => &self.keys[1],
            DeviceKind::KeysC => &self.keys[2],
            DeviceKind::KeysD => &self.keys[3],
            DeviceKind::Pad => &self.pad,
        }
    }

    fn layout_mut(&mut self, d: DeviceKind) -> &mut Layout {
        match d {
            DeviceKind::KeysA => &mut self.keys[0],
            DeviceKind::KeysB => &mut self.keys[1],
            DeviceKind::KeysC => &mut self.keys[2],
            DeviceKind::KeysD => &mut self.keys[3],
            DeviceKind::Pad => &mut self.pad,
        }
    }

    /// The keys bound to `b`, the keycap one first.
    pub fn get(&self, d: DeviceKind, b: Bind) -> &[String] {
        self.layout(d).get(&b).map(Vec::as_slice).unwrap_or(&[])
    }

    /// The keycap of `b`'s first key, or `-` if nothing is bound.
    pub fn cap_of(&self, d: DeviceKind, b: Bind) -> &'static str {
        self.get(d, b).first().and_then(|k| cap(d == DeviceKind::Pad, k)).unwrap_or("-")
    }

    /// Who already uses `name`: any keyboard layout for a key, the pad layout for a button.
    pub fn owner(&self, pad: bool, name: &str) -> Option<(DeviceKind, Bind)> {
        let devices: &[DeviceKind] = if pad { &[DeviceKind::Pad] } else { &KEYBOARDS };
        devices
            .iter()
            .find_map(|&d| self.layout(d).iter().find(|(_, ks)| ks.iter().any(|k| k == name)).map(|(b, _)| (d, *b)))
    }

    /// Bind `name` to `b` on `d`, replacing its keycap key (any extra keys stay). A key that's
    /// reserved or already used elsewhere is refused with a message saying why.
    pub fn rebind(&mut self, d: DeviceKind, b: Bind, name: &str) -> Result<(), String> {
        let pad = d == DeviceKind::Pad;
        let Some(c) = cap(pad, name) else {
            let reserved = lookup(if pad { RESERVED_PAD } else { RESERVED_KEYS }, name);
            return Err(match reserved {
                Some(r) => format!("{r} IS RESERVED"),
                None if pad => "THAT BUTTON CAN'T BE USED".into(),
                None => "THAT KEY CAN'T BE USED".into(),
            });
        };
        match self.owner(pad, name) {
            Some(o) if o == (d, b) => {
                let keys = self.layout_mut(d).entry(b).or_default();
                let at = keys.iter().position(|k| k == name).unwrap_or(0);
                keys[..=at].rotate_right(1);
                Ok(())
            }
            Some((od, ob)) => {
                let who = if pad { String::new() } else { format!("{} ", od.name()) };
                Err(format!("{c} IS ALREADY {who}{}", ob.name(od)))
            }
            None => {
                let keys = self.layout_mut(d).entry(b).or_default();
                match keys.first_mut() {
                    Some(k) => *k = name.to_string(),
                    None => keys.push(name.to_string()),
                }
                Ok(())
            }
        }
    }

    /// Put one device back the way it shipped. A keyboard layout's defaults can collide with
    /// keys another layout has since taken; that layout loses them.
    pub fn reset(&mut self, d: DeviceKind) {
        let def = Bindings::default().layout(d).clone();
        if d != DeviceKind::Pad {
            let mine: Vec<&String> = def.values().flatten().collect();
            for other in KEYBOARDS.iter().filter(|o| **o != d) {
                let theirs = Bindings::default().layout(*other).clone();
                for (b, keys) in self.layout_mut(*other).iter_mut() {
                    keys.retain(|k| !mine.contains(&k));
                    if keys.is_empty() && *b != Bind::Reset {
                        keys.extend(theirs.get(b).into_iter().flatten().filter(|k| !mine.contains(k)).cloned());
                    }
                }
            }
        }
        *self.layout_mut(d) = def;
        // A chain of swaps can still leave a clash; then every keyboard starts over.
        if self.conflict().is_some() {
            self.keys = Bindings::default().keys;
        }
    }

    /// The first key bound twice, if any.
    pub fn conflict(&self) -> Option<String> {
        let mut seen = std::collections::HashSet::new();
        for d in KEYBOARDS {
            for k in self.layout(d).values().flatten() {
                if !seen.insert(k.as_str()) {
                    return Some(k.clone());
                }
            }
        }
        let mut seen = std::collections::HashSet::new();
        self.pad.values().flatten().find(|k| !seen.insert(k.as_str())).cloned()
    }

    /// Repair bindings read from a file: unknown names go, missing actions get their default,
    /// and if a key ends up bound twice the keyboards (or pads) go back to their defaults.
    pub fn sanitize(&mut self) {
        let def = Bindings::default();
        for d in DeviceKind::ALL {
            let pad = d == DeviceKind::Pad;
            let binds = Bind::for_device(d);
            let defaults = def.layout(d);
            let l = self.layout_mut(d);
            l.retain(|b, _| binds.contains(b));
            for keys in l.values_mut() {
                keys.retain(|k| cap(pad, k).is_some());
                let mut seen = std::collections::HashSet::new();
                keys.retain(|k| seen.insert(k.clone()));
            }
            for b in binds {
                let keys = l.entry(*b).or_insert_with(|| defaults[b].clone());
                if keys.is_empty() && *b != Bind::Reset {
                    keys.clone_from(&defaults[b]);
                }
            }
        }
        let key_clash = {
            let mut seen = std::collections::HashSet::new();
            KEYBOARDS.iter().flat_map(|d| self.layout(*d).values().flatten()).any(|k| !seen.insert(k.clone()))
        };
        if key_clash {
            self.keys = def.keys.clone();
        }
        if self.conflict().is_some() {
            self.pad = def.pad;
        }
    }

    /// Keycap labels that differ from the built-in ones, for `glyph::with_keycaps`.
    pub fn keycaps(&self) -> Vec<(DeviceKind, Act, String)> {
        let def = Bindings::default();
        let mut out = Vec::new();
        for d in DeviceKind::ALL {
            for a in CAPPED_ACTS {
                let (mine, stock) = (self.act_cap(d, a), def.act_cap(d, a));
                if mine != stock
                    && let Some(s) = mine
                {
                    out.push((d, a, s));
                }
            }
        }
        out
    }

    /// What `a`'s keycap says under these bindings (`None` for fixed buttons such as Esc).
    fn act_cap(&self, d: DeviceKind, a: Act) -> Option<String> {
        let c = |b: Bind| self.cap_of(d, b).to_string();
        let pad = d == DeviceKind::Pad;
        Some(match a {
            Act::Jump => c(Bind::Jump),
            Act::Interact => c(Bind::Interact),
            Act::Attack => c(Bind::Attack),
            Act::A1 => c(Bind::A1),
            Act::A2 => c(Bind::A2),
            Act::A3 => c(Bind::A3),
            Act::Swap if pad => format!("{} {}", c(Bind::SwapBack), c(Bind::Swap)),
            Act::Swap => c(Bind::Swap),
            Act::Reset if !pad && self.get(d, Bind::Reset).is_empty() => "BKSP".into(),
            Act::Reset => c(Bind::Reset),
            _ if pad => return None,
            Act::Up => c(Bind::Up),
            Act::Down => c(Bind::Down),
            Act::LeftRight => pair(&c(Bind::Left), &c(Bind::Right)),
            Act::UpDown => pair(&c(Bind::Up), &c(Bind::Down)),
            Act::Move => {
                let keys = [c(Bind::Up), c(Bind::Left), c(Bind::Down), c(Bind::Right)];
                let s = if keys.iter().all(|k| k.chars().count() == 1) { keys.concat() } else { keys.join(" ") };
                if s.chars().count() > MOVE_CAP_MAX { "CUSTOM".into() } else { s }
            }
            Act::Pause | Act::Start => return None,
        })
    }
}

/// Acts whose keycaps follow the bindings.
const CAPPED_ACTS: [Act; 13] = [
    Act::Move,
    Act::Jump,
    Act::Interact,
    Act::Attack,
    Act::A1,
    Act::A2,
    Act::A3,
    Act::Swap,
    Act::Up,
    Act::Down,
    Act::LeftRight,
    Act::UpDown,
    Act::Reset,
];

fn pair(a: &str, b: &str) -> String {
    if a.chars().count() == 1 && b.chars().count() == 1 { format!("{a}/{b}") } else { format!("{a} {b}") }
}

#[cfg(test)]
mod tests {
    use whey_view::glyph::{label, with_keycaps};

    use super::*;

    #[test]
    fn defaults_are_clean_and_match_the_built_in_keycaps() {
        let b = Bindings::default();
        assert_eq!(b.conflict(), None);
        for d in DeviceKind::ALL {
            for bind in Bind::for_device(d) {
                assert!(*bind == Bind::Reset || !b.get(d, *bind).is_empty(), "{d:?} {bind:?}");
            }
            for a in CAPPED_ACTS {
                // The hand-drawn defaults (WASD, ARROWS, LB RB...) only differ in spacing.
                if let Some(s) = b.act_cap(d, a)
                    && !matches!(a, Act::Move | Act::LeftRight | Act::UpDown)
                {
                    assert_eq!(label(d, a), s, "{d:?} {a:?}");
                }
            }
        }
        for (name, _) in RESERVED_KEYS {
            assert!(b.owner(false, name).is_none() && cap(false, name).is_none(), "{name}");
        }
    }

    #[test]
    fn every_cap_has_glyphs() {
        for (_, c) in KEY_CAPS.iter().chain(PAD_CAPS).chain(RESERVED_KEYS).chain(RESERVED_PAD) {
            for ch in c.chars() {
                assert!(whey_art::font::has_glyph(ch), "{c:?}");
            }
        }
    }

    #[test]
    fn rebinding_refuses_conflicts_and_reserved_keys() {
        let mut b = Bindings::default();
        assert_eq!(b.rebind(DeviceKind::KeysA, Bind::Jump, "KeyK"), Err("K IS ALREADY KEYBOARD B JUMP".into()));
        assert_eq!(
            b.rebind(DeviceKind::KeysA, Bind::Jump, "KeyW"),
            Err("W IS ALREADY KEYBOARD A UP / CLIMB / AIM".into())
        );
        assert_eq!(b.rebind(DeviceKind::KeysA, Bind::Jump, "Escape"), Err("ESC IS RESERVED".into()));
        assert_eq!(b.rebind(DeviceKind::KeysA, Bind::Jump, "Fn"), Err("THAT KEY CAN'T BE USED".into()));
        assert_eq!(b.rebind(DeviceKind::Pad, Bind::Jump, "East"), Err("B IS ALREADY GRAB, THROW, USE".into()));
        assert_eq!(b.rebind(DeviceKind::Pad, Bind::Jump, "Start"), Err("START IS RESERVED".into()));
        assert_eq!(b, Bindings::default(), "nothing changed");

        b.rebind(DeviceKind::KeysA, Bind::Jump, "KeyR").unwrap();
        assert_eq!(b.get(DeviceKind::KeysA, Bind::Jump), ["KeyR"]);
        b.rebind(DeviceKind::KeysA, Bind::Jump, "KeyR").unwrap();
        b.rebind(DeviceKind::KeysD, Bind::Left, "KeyY").unwrap();
        assert_eq!(b.get(DeviceKind::KeysD, Bind::Left), ["KeyY", "Numpad4"], "the numpad alternate stays");
        b.rebind(DeviceKind::KeysD, Bind::Left, "Numpad4").unwrap();
        assert_eq!(b.get(DeviceKind::KeysD, Bind::Left), ["Numpad4", "KeyY"], "an alternate becomes the keycap");
        b.rebind(DeviceKind::KeysA, Bind::Reset, "KeyZ").unwrap_err();
        b.rebind(DeviceKind::KeysA, Bind::Reset, "KeyF").unwrap_err();
        b.rebind(DeviceKind::KeysA, Bind::Reset, "Backquote").unwrap();
        b.rebind(DeviceKind::Pad, Bind::Jump, "LeftThumb").unwrap();
        assert_eq!(b.conflict(), None);
    }

    #[test]
    fn reset_restores_one_device_and_frees_its_keys() {
        let mut b = Bindings::default();
        b.rebind(DeviceKind::KeysA, Bind::Jump, "KeyR").unwrap();
        b.rebind(DeviceKind::KeysB, Bind::Jump, "Space").expect("A gave Space up");
        b.rebind(DeviceKind::KeysA, Bind::Jump, "KeyY").unwrap();
        b.rebind(DeviceKind::KeysB, Bind::Jump, "KeyR").unwrap();
        b.rebind(DeviceKind::KeysB, Bind::Attack, "Space").unwrap();
        b.reset(DeviceKind::KeysA);
        assert_eq!(b.get(DeviceKind::KeysA, Bind::Jump), ["Space"]);
        assert_eq!(b.get(DeviceKind::KeysB, Bind::Attack), ["KeyJ"], "B gives Space back and gets J again");
        assert_eq!(b.get(DeviceKind::KeysB, Bind::Jump), ["KeyR"], "B's other remaps stay");
        assert_eq!(b.conflict(), None);
        b.rebind(DeviceKind::Pad, Bind::A2, "LeftThumb").unwrap();
        b.reset(DeviceKind::Pad);
        b.reset(DeviceKind::KeysB);
        assert_eq!(b, Bindings::default());
    }

    #[test]
    fn sanitize_repairs_hand_edited_bindings() {
        let mut b = Bindings::default();
        b.keys[0].remove(&Bind::Jump);
        b.keys[1].insert(Bind::Attack, vec!["Nope".into(), "KeyJ".into(), "KeyJ".into()]);
        b.keys[2].insert(Bind::SwapBack, vec!["KeyR".into()]);
        b.pad.insert(Bind::A1, vec![]);
        b.sanitize();
        assert_eq!(b, Bindings::default());

        let mut b = Bindings::default();
        b.rebind(DeviceKind::KeysC, Bind::A3, "KeyR").unwrap();
        b.keys[0].insert(Bind::Jump, vec!["KeyR".into()]);
        b.sanitize();
        assert_eq!(b.keys, Bindings::default().keys, "a clash puts every keyboard back");
    }

    #[test]
    fn keycaps_follow_remaps() {
        let mut b = Bindings::default();
        b.rebind(DeviceKind::KeysA, Bind::Jump, "KeyR").unwrap();
        b.rebind(DeviceKind::KeysA, Bind::Up, "KeyY").unwrap();
        b.rebind(DeviceKind::KeysB, Bind::Swap, "Numpad0").unwrap();
        b.rebind(DeviceKind::KeysB, Bind::Reset, "End").unwrap();
        b.rebind(DeviceKind::KeysC, Bind::Left, "Numpad4").unwrap_err();
        b.rebind(DeviceKind::KeysC, Bind::Left, "Numpad1").unwrap();
        b.rebind(DeviceKind::Pad, Bind::Jump, "East").unwrap_err();
        b.rebind(DeviceKind::Pad, Bind::Interact, "RightThumb").unwrap();
        b.rebind(DeviceKind::Pad, Bind::Jump, "East").unwrap();
        b.rebind(DeviceKind::Pad, Bind::SwapBack, "LeftThumb").unwrap();
        let caps = b.keycaps();
        with_keycaps(&caps, || {
            assert_eq!(label(DeviceKind::KeysA, Act::Jump), "R");
            assert_eq!(label(DeviceKind::KeysA, Act::Move), "YASD");
            assert_eq!(label(DeviceKind::KeysA, Act::Up), "Y");
            assert_eq!(label(DeviceKind::KeysA, Act::UpDown), "Y/S");
            assert_eq!(label(DeviceKind::KeysA, Act::LeftRight), "A/D", "unchanged");
            assert_eq!(label(DeviceKind::KeysB, Act::Swap), "NUM0");
            assert_eq!(label(DeviceKind::KeysB, Act::Reset), "END");
            assert_eq!(label(DeviceKind::KeysB, Act::Move), "ARROWS", "unchanged");
            assert_eq!(label(DeviceKind::KeysC, Act::Move), "T NUM1 G H");
            assert_eq!(label(DeviceKind::KeysC, Act::LeftRight), "NUM1 H");
            assert_eq!(label(DeviceKind::Pad, Act::Jump), "B");
            assert_eq!(label(DeviceKind::Pad, Act::Interact), "R3");
            assert_eq!(label(DeviceKind::Pad, Act::Swap), "L3 RB");
            assert_eq!(label(DeviceKind::Pad, Act::Attack), "X", "unchanged");
        });
        assert_eq!(label(DeviceKind::KeysA, Act::Jump), "SPACE", "only while drawing");

        let mut b = Bindings::default();
        for (bind, k) in
            [(Bind::Up, "Numpad7"), (Bind::Left, "Numpad1"), (Bind::Down, "Numpad3"), (Bind::Right, "Numpad9")]
        {
            b.rebind(DeviceKind::KeysA, bind, k).unwrap();
        }
        let caps = b.keycaps();
        with_keycaps(&caps, || assert_eq!(label(DeviceKind::KeysA, Act::Move), "CUSTOM", "too long for a keycap"));
    }
}
