//! Abilities learned along the campaign (docs/PUZZLES.md §2).
//!
//! Everything not listed here is known from the start. A learned ability is known in every
//! room after the one that teaches it, by room number (the `NN_` prefix of the room key).
//! A few arrive at the start of a room instead (Sweet Pete from the Lost & Found, the
//! PowerPoint Slide from a vending machine): they're known from that room on.
//! Rooms without a number (tests, sandboxes) know everything.

use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
pub enum Ability {
    ChalkBullet,
    SleepingGas,
    ProtectSheet,
    FreezePanes,
    MlmPitch,
    /// Andead hooks a heavy crate and drags or pushes it.
    Meathooks,
    /// Felyna's glowing ceiling slug (Zone 2 Lost & Found).
    Pete,
    /// Otto raises a bone pile as a marching minion (Brody).
    Staff,
    /// Otto greases a patch of floor (Zone 3 vending machine).
    Slide,
    /// Clippy can carry things and press stiff things (Squeak).
    SuperClippy,
    /// Uruk can lift and throw Andead (Hydra-Shawn).
    Belt,
    /// Felyna swaps places with Jimothy (Rybak).
    Telefart,
    /// Andead's SMASH breaks reinforced things (DOD).
    Hammer,
}

impl Ability {
    pub const ALL: [Ability; 13] = [
        Ability::ChalkBullet,
        Ability::SleepingGas,
        Ability::ProtectSheet,
        Ability::FreezePanes,
        Ability::MlmPitch,
        Ability::Meathooks,
        Ability::Pete,
        Ability::Staff,
        Ability::Slide,
        Ability::SuperClippy,
        Ability::Belt,
        Ability::Telefart,
        Ability::Hammer,
    ];

    /// Number of the room whose clear teaches it (for arrivals: the room before the one it
    /// arrives in).
    pub fn taught_by(self) -> u32 {
        match self {
            Ability::ChalkBullet | Ability::SleepingGas | Ability::ProtectSheet => 4,
            Ability::FreezePanes => 9,
            Ability::MlmPitch => 10,
            Ability::Meathooks | Ability::Pete => 11,
            Ability::Staff => 16,
            Ability::Slide => 16,
            Ability::SuperClippy => 20,
            Ability::Belt => 25,
            Ability::Telefart => 30,
            Ability::Hammer => 35,
        }
    }

    /// Picked up at the start of the next room rather than handed out on a clear.
    pub fn arrives(self) -> bool {
        matches!(self, Ability::Pete | Ability::Slide)
    }

    pub fn name(self) -> &'static str {
        match self {
            Ability::ChalkBullet => "CHALK BULLET",
            Ability::SleepingGas => "SLEEPING GAS",
            Ability::ProtectSheet => "PROTECT SHEET",
            Ability::FreezePanes => "FREEZE PANES",
            Ability::MlmPitch => "MLM PITCH",
            Ability::Meathooks => "LOGAN'S MEATHOOKS",
            Ability::Pete => "SWEET PETE",
            Ability::Staff => "STAFF OF THE NECROTRAINER",
            Ability::Slide => "POWERPOINT SLIDE",
            Ability::SuperClippy => "SUPER CLIPPY",
            Ability::Belt => "BELT OF HYDRA RON",
            Ability::Telefart => "TELEFART",
            Ability::Hammer => "HAMMER OF MEASURE TWICE",
        }
    }

    /// Who learns it (hero index: Uruk, Andead, Felyna, Otto).
    pub fn hero(self) -> usize {
        match self {
            Ability::ChalkBullet | Ability::MlmPitch | Ability::Belt => 0,
            Ability::Meathooks | Ability::Hammer => 1,
            Ability::SleepingGas | Ability::Pete | Ability::Telefart => 2,
            Ability::ProtectSheet | Ability::FreezePanes | Ability::Staff | Ability::Slide | Ability::SuperClippy => 3,
        }
    }

    /// Where the campaign teaches it, for a locked row on the help page.
    pub fn taught_at(self) -> &'static str {
        match self {
            Ability::ChalkBullet | Ability::SleepingGas | Ability::ProtectSheet => "DOD'S FINAL EXAM",
            Ability::FreezePanes => "SALMONLEENA",
            Ability::MlmPitch => "TRENT'S MEET",
            Ability::Meathooks => "LOGAN THE BROSERKER",
            Ability::Pete => "THE LOCKER ROOM LOST & FOUND",
            Ability::Staff => "BRODY THE NECROTRAINER",
            Ability::Slide => "THE BOXING RING VENDING MACHINE",
            Ability::SuperClippy => "RINGMASTER SQUEAK",
            Ability::Belt => "HYDRA-SHAWN",
            Ability::Telefart => "RYBAK",
            Ability::Hammer => "DOD",
        }
    }

    /// The reward card's line.
    pub fn blurb(self) -> &'static str {
        match self {
            Ability::ChalkBullet => "URUK: A FASTBALL OF CHALK. KNOCKS A RAT OUT COLD. 1 SWOLL.",
            Ability::SleepingGas => "FELYNA: OUT THE BACK. A CLOUD THAT PUTS ENEMIES TO SLEEP. 1 GAS.",
            Ability::ProtectSheet => "OTTO: A BUBBLE ON A FRIEND THAT BLOCKS ONE HIT. 1 BATTERY.",
            Ability::FreezePanes => "OTTO: FREEZES A THING IN PLACE, EVEN MID-AIR. 1 BATTERY.",
            Ability::MlmPitch => "URUK, HOLD: \"HAVE YOU HEARD ABOUT UPLINK?\" GYM RATS STOP TO LISTEN.",
            Ability::Meathooks => "ANDEAD: HOOK A HEAVY CRATE, THEN DRAG OR PUSH IT. FREE.",
            Ability::Pete => "FELYNA: A GLOWING SLUG WHO CRAWLS ON CEILINGS. LIGHTS UP THE DARK.",
            Ability::Staff => "OTTO: RAISE A BONE PILE AS A SKELETON THAT MARCHES ON. 1 BATTERY.",
            Ability::Slide => "OTTO: GREASE THE FLOOR. A CHARGE SLIDES RIGHT THROUGH. 1 BATTERY.",
            Ability::SuperClippy => "OTTO: CLIPPY CARRIES SMALL THINGS AND PRESSES STIFF BUTTONS.",
            Ability::Belt => "URUK: LIFT AND THROW ANDEAD. NOBODY ELSE CAN.",
            Ability::Telefart => "FELYNA: SWAP PLACES WITH JIMOTHY. LOUD AT BOTH ENDS. 1 GAS.",
            Ability::Hammer => "ANDEAD: SMASH BREAKS REINFORCED THINGS TOO.",
        }
    }

    fn bit(self) -> u32 {
        1 << self as u32
    }
}

/// The `NN` of a room key like `04_exam`.
pub fn room_number(key: &str) -> Option<u32> {
    let digits: String = key.chars().take_while(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() || !key[digits.len()..].starts_with('_') {
        return None;
    }
    digits.parse().ok()
}

/// Bitmask of the learned abilities known in room `key`.
pub fn known_in(key: &str) -> Known {
    match room_number(key) {
        None => Known::ALL,
        Some(n) => Known(Ability::ALL.iter().filter(|a| a.taught_by() < n).fold(0, |m, a| m | a.bit())),
    }
}

/// What clearing room `key` teaches.
pub fn rewards(key: &str) -> Vec<Ability> {
    let n = room_number(key);
    Ability::ALL.iter().copied().filter(|a| !a.arrives() && Some(a.taught_by()) == n).collect()
}

/// What the heroes pick up on arriving in room `key` (shown on its title card).
pub fn arrivals(key: &str) -> Vec<Ability> {
    let n = room_number(key);
    Ability::ALL.iter().copied().filter(|a| a.arrives() && Some(a.taught_by() + 1) == n).collect()
}

/// Silver cards: Brody, Hot Yoga, Rybak and DOD each hand one over. Four trade for the Gold.
pub const SILVER_ROOMS: [u32; 4] = [16, 27, 30, 35];

/// Silver cards held on entering room `key` (all four in unnumbered rooms).
pub fn silver_in(key: &str) -> u8 {
    match room_number(key) {
        None => SILVER_ROOMS.len() as u8,
        Some(n) => SILVER_ROOMS.iter().filter(|&&r| r < n).count() as u8,
    }
}

/// Whether clearing room `key` hands over a Silver card.
pub fn silver_reward(key: &str) -> bool {
    room_number(key).is_some_and(|n| SILVER_ROOMS.contains(&n))
}

/// Who hands out room `key`'s rewards, for the top of the reward card.
pub fn reward_intro(key: &str) -> &'static str {
    match room_number(key) {
        Some(4) => "DOD'S VOUCHER WORKS! THE VENDING MACHINE DISPENSES:",
        Some(9) => "SALMONLEENA HANDS OTTO A SCROLL: \"I LOVE A FROZEN HEADER ROW.\"",
        Some(10) => "TRENT AWARDS EVERYBODY GOLD, AND URUK A STARTER KIT:",
        Some(11) => "LOGAN, NAPPING AND REDEEMED, LETS ANDEAD KEEP HIS MEATHOOKS.",
        Some(12) => "THE LOST & FOUND HAS A SLUG IN IT. HE'S SWEET. HE'S PETE.",
        Some(16) => "BRODY SNORES ON. JIMOTHY HAS LIBERATED:",
        Some(17) => "THE VENDING MACHINE TAKES OTTO'S EXPENSE CARD AND DISPENSES:",
        Some(20) => "SQUEAK'S BIG GLOVES FIT CLIPPY JUST FINE.",
        Some(25) => "HYDRA-SHAWN WEARS A BELT. WORE. URUK WEARS IT NOW.",
        Some(27) => "ANDEAD SURFACES FROM THE YOGURT WITH:",
        Some(30) => "RYBAK TIPS HIS TOQUE AND HANDS OVER:",
        Some(35) => "DOD SIGNS EVERYTHING OVER. \"MEASURE TWICE, KIDS.\"",
        _ => "NEW ABILITY:",
    }
}

/// A set of learned abilities.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Known(pub u32);

impl Known {
    pub const ALL: Known = Known(u32::MAX);

    pub fn has(self, a: Ability) -> bool {
        self.0 & a.bit() != 0
    }

    /// Learned mid-room (2-B: Jimothy steals the Staff).
    pub fn insert(&mut self, a: Ability) {
        self.0 |= a.bit();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn abilities_unlock_after_the_room_that_teaches_them() {
        assert!(!known_in("02_workshop").has(Ability::ChalkBullet));
        assert!(!known_in("04_exam").has(Ability::ProtectSheet), "learned by clearing it");
        assert!(known_in("05_rerack").has(Ability::ProtectSheet));
        assert!(!known_in("08_fastball").has(Ability::FreezePanes));
        assert!(known_in("10_trent").has(Ability::FreezePanes));
        assert!(!known_in("10_trent").has(Ability::MlmPitch));
        assert!(known_in("11_logan").has(Ability::MlmPitch));
        assert!(known_in("sandbox").has(Ability::MlmPitch), "unnumbered rooms know everything");
        assert_eq!(rewards("04_exam"), [Ability::ChalkBullet, Ability::SleepingGas, Ability::ProtectSheet]);
        assert_eq!(rewards("11_logan"), [Ability::Meathooks]);
        assert!(rewards("05_rerack").is_empty());
    }

    #[test]
    fn pete_and_the_slide_arrive_with_the_room() {
        assert!(!known_in("11_logan").has(Ability::Pete));
        assert!(known_in("12_lights_out").has(Ability::Pete));
        assert_eq!(arrivals("12_lights_out"), [Ability::Pete]);
        assert_eq!(arrivals("17_grease_monkey"), [Ability::Slide]);
        assert!(known_in("17_grease_monkey").has(Ability::Slide));
        assert!(!known_in("16_brody").has(Ability::Slide));
        assert_eq!(rewards("16_brody"), [Ability::Staff], "the Slide arrives next room");
        assert!(arrivals("13_pre_workout").is_empty());
    }

    #[test]
    fn four_silver_cards_along_the_way() {
        assert_eq!(silver_in("16_brody"), 0);
        assert_eq!(silver_in("17_grease_monkey"), 1);
        assert_eq!(silver_in("36_mil"), 4);
        assert!(silver_reward("27_hot_yoga") && !silver_reward("26_step_class"));
    }
}
