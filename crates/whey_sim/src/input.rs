//! Per-tick hero input. Only button *state* is fed in; the sim derives press edges.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Buttons(pub u16);

impl Buttons {
    pub const NONE: Buttons = Buttons(0);
    pub const LEFT: Buttons = Buttons(1);
    pub const RIGHT: Buttons = Buttons(1 << 1);
    pub const UP: Buttons = Buttons(1 << 2);
    pub const DOWN: Buttons = Buttons(1 << 3);
    pub const JUMP: Buttons = Buttons(1 << 4);
    pub const INTERACT: Buttons = Buttons(1 << 5);
    pub const ATTACK: Buttons = Buttons(1 << 6);
    pub const A1: Buttons = Buttons(1 << 7);
    pub const A2: Buttons = Buttons(1 << 8);
    pub const A3: Buttons = Buttons(1 << 9);

    /// Letters used in replay/script files, in bit order.
    pub const LETTERS: [(char, Buttons); 10] = [
        ('L', Buttons::LEFT),
        ('R', Buttons::RIGHT),
        ('U', Buttons::UP),
        ('D', Buttons::DOWN),
        ('J', Buttons::JUMP),
        ('I', Buttons::INTERACT),
        ('X', Buttons::ATTACK),
        ('1', Buttons::A1),
        ('2', Buttons::A2),
        ('3', Buttons::A3),
    ];

    pub fn has(self, b: Buttons) -> bool {
        self.0 & b.0 == b.0 && b.0 != 0
    }

    pub fn any(self, b: Buttons) -> bool {
        self.0 & b.0 != 0
    }

    pub fn with(self, b: Buttons) -> Buttons {
        Buttons(self.0 | b.0)
    }

    pub fn without(self, b: Buttons) -> Buttons {
        Buttons(self.0 & !b.0)
    }

    pub fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// Horizontal direction: -1, 0 or 1.
    pub fn dx(self) -> i32 {
        (self.has(Buttons::RIGHT) as i32) - (self.has(Buttons::LEFT) as i32)
    }

    pub fn dy(self) -> i32 {
        (self.has(Buttons::DOWN) as i32) - (self.has(Buttons::UP) as i32)
    }

    pub fn to_letters(self) -> String {
        if self.is_empty() {
            return ".".into();
        }
        Buttons::LETTERS.iter().filter(|(_, b)| self.has(*b)).map(|(c, _)| *c).collect()
    }

    pub fn from_letters(s: &str) -> Option<Buttons> {
        if s == "." {
            return Some(Buttons::NONE);
        }
        let mut b = Buttons::NONE;
        for ch in s.chars() {
            let (_, bit) = Buttons::LETTERS.iter().find(|(c, _)| *c == ch.to_ascii_uppercase())?;
            b = b.with(*bit);
        }
        Some(b)
    }
}

impl std::ops::BitOr for Buttons {
    type Output = Buttons;
    fn bitor(self, rhs: Buttons) -> Buttons {
        self.with(rhs)
    }
}

/// Inputs for one tick: `None` means the hero is unclaimed (AI / stands still).
pub type TickInput = [Option<Buttons>; 4];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_round_trip() {
        let b = Buttons::LEFT | Buttons::JUMP | Buttons::A3;
        assert_eq!(b.to_letters(), "LJ3");
        assert_eq!(Buttons::from_letters("LJ3"), Some(b));
        assert_eq!(Buttons::from_letters("."), Some(Buttons::NONE));
        assert_eq!(Buttons::from_letters("Q"), None);
    }
}
