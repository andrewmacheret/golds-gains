//! Devices, players and hero claims. Pure logic, no Bevy types.

use whey_sim::{Buttons, TickInput};
use whey_view::glyph::DeviceKind;
use whey_view::ui::Slot;

pub const MAX_PLAYERS: usize = 4;

/// Movement keeps flowing across a swap/join; everything else waits for a release.
const MASKABLE: Buttons = Buttons(!(Buttons::LEFT.0 | Buttons::RIGHT.0));

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Device {
    KeysA,
    KeysB,
    KeysC,
    KeysD,
    /// Gamepad by connection slot (0-based).
    Pad(u8),
    /// Whoever sits in this seat of an online game (0 is the host).
    Online(u8),
}

impl Device {
    pub fn label(self) -> String {
        match self {
            Device::KeysA => "KEYBOARD A".into(),
            Device::KeysB => "KEYBOARD B".into(),
            Device::KeysC => "KEYBOARD C".into(),
            Device::KeysD => "KEYBOARD D".into(),
            Device::Pad(n) => format!("GAMEPAD {}", n + 1),
            Device::Online(n) => format!("PLAYER {}", n + 1),
        }
    }

    /// Which button glyphs to show for this device.
    pub fn kind(self) -> DeviceKind {
        match self {
            Device::KeysA | Device::Online(_) => DeviceKind::KeysA,
            Device::KeysB => DeviceKind::KeysB,
            Device::KeysC => DeviceKind::KeysC,
            Device::KeysD => DeviceKind::KeysD,
            Device::Pad(_) => DeviceKind::Pad,
        }
    }
}

/// One device's state for a frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DeviceState {
    /// Game buttons currently down.
    pub held: Buttons,
    /// Game buttons that went down this frame (may already be released again).
    pub pressed: Buttons,
    /// Swap pressed this frame: -1 previous, 1 next, 0 none.
    pub swap: i8,
    /// Pad Start pressed this frame.
    pub start: bool,
    /// Pad Select/Back, or keyboard C/D's own reset key, held.
    pub reset_held: bool,
    /// Any of this device's buttons went down this frame.
    pub any_pressed: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Player {
    pub device: Device,
    pub hero: usize,
    /// Buttons ignored until released.
    mask: Buttons,
    held: Buttons,
    pressed: Buttons,
    /// Presses waiting to reach the sim, so a tap shorter than a tick still registers.
    latched: Buttons,
}

impl Player {
    fn new(device: Device, hero: usize) -> Player {
        Player {
            device,
            hero,
            mask: Buttons::NONE,
            held: Buttons::NONE,
            pressed: Buttons::NONE,
            latched: Buttons::NONE,
        }
    }

    fn mask_current(&mut self) {
        self.mask = Buttons((self.held.0 | self.pressed.0) & MASKABLE.0);
        self.latched = Buttons::NONE;
    }
}

#[derive(Clone, Debug, Default)]
pub struct Players {
    pub list: Vec<Player>,
}

impl Players {
    pub fn find(&self, d: Device) -> Option<usize> {
        self.list.iter().position(|p| p.device == d)
    }

    pub fn claimed(&self, hero: usize) -> bool {
        self.list.iter().any(|p| p.hero == hero)
    }

    /// Add a player for `d` on the first unclaimed hero. Returns the player index, or `None`
    /// if the device already plays or every hero is taken.
    pub fn join(&mut self, d: Device, st: &DeviceState) -> Option<usize> {
        if self.find(d).is_some() || self.list.len() >= MAX_PLAYERS {
            return None;
        }
        let hero = (0..4).find(|&h| !self.claimed(h))?;
        let mut p = Player::new(d, hero);
        p.held = st.held;
        p.pressed = st.pressed;
        p.mask_current();
        self.list.push(p);
        Some(self.list.len() - 1)
    }

    /// Put a player on a particular hero (whoever hands them out has checked it's free).
    pub fn seat(&mut self, d: Device, hero: usize) {
        self.list.push(Player::new(d, hero));
    }

    /// Remove player `p`; later players move up one slot. Returns false if `p` doesn't exist.
    pub fn leave(&mut self, p: usize) -> bool {
        if p >= self.list.len() {
            return false;
        }
        self.list.remove(p);
        true
    }

    /// Drop players whose pad went away. Keyboards never leave.
    pub fn retain_devices(&mut self, present: &[Device]) {
        self.list.retain(|p| !matches!(p.device, Device::Pad(_)) || present.contains(&p.device));
    }

    /// Move player `p` to the next (`dir` > 0) or previous unclaimed hero. Returns false when
    /// every other hero is taken.
    pub fn swap(&mut self, p: usize, dir: i8) -> bool {
        let Some(cur) = self.list.get(p).map(|pl| pl.hero) else {
            return false;
        };
        let step = if dir < 0 { 3 } else { 1 };
        let next = (1..4).map(|k| (cur + k * step) % 4).find(|&h| !self.claimed(h));
        let Some(h) = next else { return false };
        let pl = &mut self.list[p];
        pl.hero = h;
        pl.mask_current();
        true
    }

    /// Feed this frame's device state to its player (if any).
    pub fn update(&mut self, d: Device, st: &DeviceState) {
        let Some(i) = self.find(d) else { return };
        let p = &mut self.list[i];
        p.mask = Buttons(p.mask.0 & st.held.0);
        p.held = st.held;
        p.pressed = st.pressed;
        p.latched = Buttons(p.latched.0 | (st.pressed.0 & !p.mask.0));
    }

    /// Ignore everything currently held, e.g. after a menu button press resumed play.
    pub fn mask_all(&mut self) {
        for p in &mut self.list {
            p.mask_current();
        }
    }

    /// Like [`Players::mask_all`] but movement too: a press that dismissed a card stays out
    /// of the sim until it's released.
    pub fn mask_everything(&mut self) {
        for p in &mut self.list {
            p.mask = Buttons(p.held.0 | p.pressed.0);
            p.latched = Buttons::NONE;
        }
    }

    /// Input for the next sim tick. Consumes latched taps.
    pub fn input(&mut self) -> TickInput {
        let mut out: TickInput = [None; 4];
        for p in &mut self.list {
            out[p.hero] = Some(Buttons((p.held.0 | p.latched.0) & !p.mask.0));
            p.latched = Buttons::NONE;
        }
        out
    }

    /// The device kind driving each hero, for `Hud::devices`.
    pub fn kinds(&self) -> [Option<DeviceKind>; 4] {
        let mut out = [None; 4];
        for p in &self.list {
            out[p.hero] = Some(p.device.kind());
        }
        out
    }

    /// `Hud::players`: which player drives each hero.
    pub fn hud(&self) -> [Option<u8>; 4] {
        let mut out = [None; 4];
        for (i, p) in self.list.iter().enumerate() {
            // Online, a player keeps their number (and colour) when someone else leaves.
            out[p.hero] = Some(if let Device::Online(seat) = p.device { seat } else { i as u8 });
        }
        out
    }

    pub fn slots(&self) -> Vec<Slot> {
        self.list.iter().map(|p| Slot { device: p.device.label(), kind: p.device.kind(), hero: Some(p.hero) }).collect()
    }
}

/// Analog stick to direction buttons. `y` points up.
pub fn stick_dirs(x: f32, y: f32, dead: f32) -> Buttons {
    let mut b = Buttons::NONE;
    if x <= -dead {
        b = b.with(Buttons::LEFT);
    }
    if x >= dead {
        b = b.with(Buttons::RIGHT);
    }
    if y >= dead {
        b = b.with(Buttons::UP);
    }
    if y <= -dead {
        b = b.with(Buttons::DOWN);
    }
    b
}

#[cfg(test)]
mod tests {
    use super::*;

    fn st(held: Buttons, pressed: Buttons) -> DeviceState {
        DeviceState { held, pressed, any_pressed: !pressed.is_empty(), ..Default::default() }
    }

    fn idle() -> DeviceState {
        DeviceState::default()
    }

    #[test]
    fn joins_claim_heroes_in_order() {
        let mut ps = Players::default();
        assert_eq!(ps.join(Device::KeysA, &idle()), Some(0));
        assert_eq!(ps.join(Device::Pad(0), &idle()), Some(1));
        assert_eq!(ps.join(Device::KeysA, &idle()), None, "already playing");
        assert_eq!(ps.hud(), [Some(0), Some(1), None, None]);
        ps.join(Device::KeysB, &idle());
        ps.join(Device::Pad(1), &idle());
        assert_eq!(ps.join(Device::Pad(2), &idle()), None, "all four heroes taken");
        assert_eq!(ps.list.iter().map(|p| p.hero).collect::<Vec<_>>(), vec![0, 1, 2, 3]);
    }

    #[test]
    fn join_takes_first_free_hero_after_a_leave() {
        let mut ps = Players::default();
        ps.join(Device::Pad(0), &idle());
        ps.join(Device::Pad(1), &idle());
        ps.retain_devices(&[Device::Pad(1)]);
        ps.join(Device::KeysA, &idle());
        assert_eq!(ps.hud(), [Some(1), Some(0), None, None]);
    }

    #[test]
    fn swap_skips_claimed_heroes_both_ways() {
        let mut ps = Players::default();
        ps.join(Device::KeysA, &idle()); // Uruk
        ps.join(Device::KeysB, &idle()); // Andead
        assert!(ps.swap(0, 1));
        assert_eq!(ps.list[0].hero, 2, "skips Andead");
        assert!(ps.swap(0, 1));
        assert_eq!(ps.list[0].hero, 3);
        assert!(ps.swap(0, 1));
        assert_eq!(ps.list[0].hero, 0, "wraps to Uruk");
        assert!(ps.swap(0, -1));
        assert_eq!(ps.list[0].hero, 3, "previous wraps backwards");
        assert!(ps.swap(1, -1));
        assert_eq!(ps.list[1].hero, 0);
    }

    #[test]
    fn swap_does_nothing_when_all_claimed() {
        let mut ps = Players::default();
        for d in [Device::KeysA, Device::KeysB, Device::Pad(0), Device::Pad(1)] {
            ps.join(d, &idle());
        }
        assert!(!ps.swap(2, 1));
        assert!(!ps.swap(2, -1));
        assert_eq!(ps.list[2].hero, 2);
    }

    #[test]
    fn unclaimed_heroes_get_none() {
        let mut ps = Players::default();
        ps.join(Device::Pad(0), &idle());
        ps.swap(0, 1);
        assert_eq!(ps.input(), [None, Some(Buttons::NONE), None, None]);
    }

    #[test]
    fn held_buttons_are_masked_after_swap_until_released() {
        let mut ps = Players::default();
        ps.join(Device::KeysA, &idle());
        let jump_right = Buttons::JUMP | Buttons::RIGHT;
        ps.update(Device::KeysA, &st(jump_right, Buttons::NONE));
        assert_eq!(ps.input()[0], Some(jump_right));
        ps.swap(0, 1);
        ps.update(Device::KeysA, &st(jump_right, Buttons::NONE));
        assert_eq!(ps.input()[1], Some(Buttons::RIGHT), "jump masked, walking continues");
        ps.update(Device::KeysA, &st(Buttons::RIGHT, Buttons::NONE));
        ps.update(Device::KeysA, &st(jump_right, Buttons::JUMP));
        assert_eq!(ps.input()[1], Some(jump_right), "re-pressed jump goes through");
    }

    #[test]
    fn joining_press_is_masked() {
        let mut ps = Players::default();
        let s = st(Buttons::A1, Buttons::A1);
        ps.join(Device::Pad(3), &s);
        ps.update(Device::Pad(3), &s);
        assert_eq!(ps.input()[0], Some(Buttons::NONE));
        ps.update(Device::Pad(3), &idle());
        ps.update(Device::Pad(3), &st(Buttons::A1, Buttons::A1));
        assert_eq!(ps.input()[0], Some(Buttons::A1));
    }

    #[test]
    fn short_taps_reach_one_tick() {
        let mut ps = Players::default();
        ps.join(Device::KeysA, &idle());
        ps.update(Device::KeysA, &st(Buttons::NONE, Buttons::JUMP));
        assert_eq!(ps.input()[0], Some(Buttons::JUMP));
        assert_eq!(ps.input()[0], Some(Buttons::NONE));
    }

    #[test]
    fn mask_all_blocks_the_menu_press() {
        let mut ps = Players::default();
        ps.join(Device::KeysA, &idle());
        ps.update(Device::KeysA, &st(Buttons::JUMP, Buttons::JUMP));
        ps.mask_all();
        assert_eq!(ps.input()[0], Some(Buttons::NONE));
    }

    #[test]
    fn slots_and_labels() {
        let mut ps = Players::default();
        ps.join(Device::Pad(1), &idle());
        let s = ps.slots();
        assert_eq!(s[0].device, "GAMEPAD 2");
        assert_eq!(s[0].kind, DeviceKind::Pad);
        assert_eq!(s[0].hero, Some(0));
    }

    #[test]
    fn leave_frees_the_hero_and_shifts_later_players() {
        let mut ps = Players::default();
        ps.join(Device::KeysA, &idle());
        ps.join(Device::KeysB, &idle());
        ps.join(Device::Pad(0), &idle());
        assert!(ps.leave(1));
        assert!(!ps.leave(5));
        assert_eq!(ps.hud(), [Some(0), None, Some(1), None]);
        assert_eq!(ps.kinds(), [Some(DeviceKind::KeysA), None, Some(DeviceKind::Pad), None]);
        assert_eq!(ps.join(Device::KeysB, &idle()), Some(2));
        assert_eq!(ps.list[2].hero, 1, "rejoining takes the freed hero");
    }

    #[test]
    fn stick_deadzone() {
        assert_eq!(stick_dirs(0.3, -0.3, 0.5), Buttons::NONE);
        assert_eq!(stick_dirs(0.8, 0.0, 0.5), Buttons::RIGHT);
        assert_eq!(stick_dirs(-0.6, 0.9, 0.5), Buttons::LEFT | Buttons::UP);
        assert_eq!(stick_dirs(0.0, -1.0, 0.5), Buttons::DOWN);
    }
}
