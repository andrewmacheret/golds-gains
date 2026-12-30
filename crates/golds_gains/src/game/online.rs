//! Online play: everybody runs the whole game, the host decides what's on screen, and only
//! inputs cross the network (see [`whey_net::rollback`]).
//!
//! The host's game is the ordinary couch game with its guests' button presses fed in as extra
//! devices, so cards, scenes, swaps and room changes work the way they always have. Guests copy
//! the host's screen. Pausing, options and help belong to one player's own screen (the
//! `overlay`); the room waits for everyone while anybody has one open.

use std::borrow::Cow;
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use whey_net::code::{Code, is_code_char};
use whey_net::iroh_link::IrohLink;
use whey_net::link::{HOST, Lane, Link, LinkEvent, Peer};
use whey_net::rollback::{CHANNELS, DELAY, MAP, Packet, Remote, Rollback, Rows, SEATS, pack_map};

use super::*;

/// Bump when the messages or the rollback change.
const PROTOCOL: u32 = 2;
/// A hero taken over mid-room starts listening this many ticks from now, which gives its new
/// player time to catch up.
const SEAT_LEAD: u32 = 60;
/// Say who we're waiting for after this many frames.
const WAIT_NOTICE: u32 = 30;
/// A guest that has gone silent and is blocking the room gets three seconds to recover.
/// Transport keepalives can continue even when the game itself has stopped responding.
const SILENT_TICKS: u32 = 3 * 60;
/// Jump forward instead of playing through when this far behind.
const FAR_BEHIND: u32 = 30;
/// How long a goodbye gets to go out.
const CLOSING_TICKS: u32 = 30;
/// After putting a drifted guest right, don't check them again for this long.
const RESYNC_TICKS: u32 = 300;
/// Send inputs every so many ticks through a relay, which are shared and slow down anyone who
/// sends too much.
const RELAY_EVERY: u32 = 2;
/// Corrections longer than two tiles jump: that's a respawn or a pounce, not a stumble.
const SLIDE_MAX: i32 = whey_sim::fixed::tiles(2);

#[derive(Clone, Debug, Serialize, Deserialize)]
enum Msg {
    /// Guest: who I am and what I'm running.
    Hello {
        protocol: u32,
        version: String,
        /// Of the rules and the rooms.
        fingerprint: u64,
        token: u64,
    },
    /// Host: you can't come in, and why.
    Refused(String),
    Welcome {
        seat: u8,
    },
    /// Host: a fresh start in this room, or everything that's happened in it so far.
    Round {
        id: u32,
        room: String,
        history: Vec<Rows>,
    },
    Flow(Flow),
    Press(Press),
    /// Guest: my own menu is up.
    Menu(bool),
    Ask(Ask),
    Roll(Packet),
    /// Leaving on purpose.
    Bye,
}

/// What the host has on screen.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Flow {
    banked_silver: Option<u32>,
    screen: Shared,
    heroes: [Option<u8>; SEATS],
    /// Whose menu is holding things up.
    paused: Option<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
enum Shared {
    Lobby,
    Card,
    Play,
    Cleared,
    RestDay(u8),
    End,
    Scene { id: String, line: u16, typed: bool },
    Credits,
}

/// A guest's button presses for the host's menus, cards and scenes.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
struct Press {
    nav: u16,
    swap: i8,
    start: bool,
    any: bool,
}

/// Something only the host can do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Ask {
    Restart,
    Skip,
}

/// Opens a (new) connection.
pub type Dial = Box<dyn Fn() -> Box<dyn Link> + Send + Sync>;

struct Guest {
    seat: usize,
    remote: Remote,
    token: u64,
    silent: u32,
    /// Don't check them for drift until this runs out.
    trust: u32,
}

struct Host {
    guests: BTreeMap<Peer, Guest>,
    /// Which seats have a menu open.
    menus: [bool; SEATS],
    sent: Option<Flow>,
    round: u32,
    /// Heroes of players who dropped out, for when they come back.
    left: BTreeMap<u64, usize>,
    /// Friends can reach us.
    reachable: bool,
}

struct Client {
    banked_silver: Option<u32>,
    host: Remote,
    /// The host let us in at least once.
    been_in: bool,
    /// Told the host our menu is open.
    menu: bool,
    paused: Option<u8>,
    token: u64,
}

enum Role {
    Host(Host),
    Guest(Client),
}

pub struct Online {
    link: Box<dyn Link>,
    dial: Dial,
    code: String,
    me: usize,
    role: Role,
    roll: Option<Rollback>,
    overlay: Option<Screen>,
    asked: Vec<Ask>,
    /// Frames spent waiting for someone's inputs.
    waiting: u32,
    /// Ticks since inputs were last sent.
    quiet: u32,
    /// How far from its real place each body is drawn, in sub-pixels: a corrected guess slides
    /// over instead of jumping.
    slide: Vec<(i32, i32)>,
}

/// A connection being let go of once its goodbye has had time to arrive.
pub struct Closing {
    link: Box<dyn Link>,
    ticks: u32,
    quit: bool,
}

impl Online {
    fn send(&mut self, to: Peer, msg: &Msg) {
        let lane = if matches!(msg, Msg::Roll(_)) { Lane::Fast } else { Lane::Sure };
        if let Ok(bytes) = postcard::to_allocvec(msg) {
            self.link.send(to, lane, bytes);
        }
    }

    fn send_all(&mut self, msg: &Msg) {
        let to: Vec<Peer> = match &self.role {
            Role::Host(h) => h.guests.keys().copied().collect(),
            Role::Guest(_) => vec![HOST],
        };
        for p in to {
            self.send(p, msg);
        }
    }

    fn is_host(&self) -> bool {
        matches!(self.role, Role::Host(_))
    }

    /// Only report links this machine can measure. Two guests have no link to each other.
    fn paths(&self) -> [Option<(u32, bool)>; SEATS] {
        let mut paths = [None; SEATS];
        match &self.role {
            Role::Host(h) => {
                for (&peer, g) in &h.guests {
                    paths[g.seat] = self.link.path(peer);
                }
            }
            Role::Guest(_) => paths[0] = self.link.path(HOST),
        }
        paths
    }

    fn paused(&self) -> Option<u8> {
        match &self.role {
            Role::Host(h) => h.menus.iter().position(|m| *m).map(|s| s as u8),
            Role::Guest(g) => g.paused,
        }
    }

    /// Send everything about the current room to one guest.
    fn send_round(&mut self, to: Peer, room: &str) {
        let Some(roll) = &self.roll else { return };
        let msg = Msg::Round { id: roll.round, room: room.to_string(), history: roll.history() };
        if let Role::Host(h) = &mut self.role
            && let Some(g) = h.guests.get_mut(&to)
        {
            roll.sent_history(&mut g.remote);
            g.trust = RESYNC_TICKS;
        }
        self.send(to, &msg);
    }
}

fn random() -> u64 {
    use std::hash::{BuildHasher, Hasher};
    std::collections::hash_map::RandomState::new().build_hasher().finish()
}

/// Which game this is, for making sure everyone plays the same one.
fn version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

/// Keep drawing everything where it `was`, unless it's gone too far to pretend.
fn slide(slides: &mut Vec<(i32, i32)>, was: &[(i32, i32)], now: &World) {
    slides.resize(now.bodies.len(), (0, 0));
    for ((s, b), w) in slides.iter_mut().zip(&now.bodies).zip(was) {
        let to = (s.0 + w.0 - b.x, s.1 + w.1 - b.y);
        *s = if to.0.abs().max(to.1.abs()) > SLIDE_MAX { (0, 0) } else { to };
    }
}

fn at_seat(seat: usize) -> Device {
    Device::Online(seat as u8)
}

impl Game {
    /// Open the current lobby to friends under a new room code.
    pub fn host_online(&mut self) {
        let code = Code::random();
        let shown = code.to_string();
        self.host_with(shown, Box::new(move || Box::new(IrohLink::host(&code))));
    }

    pub fn host_with(&mut self, code: String, dial: Dial) {
        self.closing = None;
        self.players.list.clear();
        let _ = self.players.join(at_seat(0), &DeviceState::default());
        self.online = Some(Box::new(Online {
            link: dial(),
            dial,
            code,
            me: 0,
            role: Role::Host(Host {
                guests: BTreeMap::new(),
                menus: [false; SEATS],
                sent: None,
                round: 0,
                left: BTreeMap::new(),
                reachable: false,
            }),
            roll: None,
            overlay: None,
            asked: Vec::new(),
            waiting: 0,
            quiet: 0,
            slide: Vec::new(),
        }));
        self.screen = Screen::TITLE;
        self.reset_room();
    }

    /// Join a friend's room. Returns false if that can't be a room code.
    pub fn join_online(&mut self, code: &str) -> bool {
        let Some(code) = Code::parse(code) else { return false };
        self.code_entry = code.to_string().replace('-', "");
        let shown = code.to_string();
        self.join_with(shown, Box::new(move || Box::new(IrohLink::join(&code))));
        true
    }

    pub fn join_with(&mut self, code: String, dial: Dial) {
        self.closing = None;
        self.players.list.clear();
        self.slot = None;
        let host = Remote::default();
        self.online = Some(Box::new(Online {
            link: dial(),
            dial,
            code,
            me: 1,
            role: Role::Guest(Client {
                banked_silver: None,
                host,
                been_in: false,
                menu: false,
                paused: None,
                token: random(),
            }),
            roll: None,
            overlay: None,
            asked: Vec::new(),
            waiting: 0,
            quiet: 0,
            slide: Vec::new(),
        }));
        self.screen = Screen::Connecting;
    }

    /// Leave (or close) the online game and go back to the title menu.
    fn hang_up(&mut self, why: &str, quit: bool) {
        let Some(mut o) = self.online.take() else { return };
        o.send_all(&Msg::Bye);
        if !o.is_host() {
            self.slot = None;
        }
        self.closing = Some(Closing { link: o.link, ticks: CLOSING_TICKS, quit });
        self.players.list.clear();
        self.story = None;
        self.reset_room();
        self.back_to_menu();
        if !why.is_empty() {
            self.toast(why);
        }
    }

    pub(super) fn finish_closing(&mut self, steps: u32) {
        let Some(c) = &mut self.closing else { return };
        c.link.poll();
        c.ticks = c.ticks.saturating_sub(steps);
        if c.ticks == 0 {
            self.quit |= c.quit;
            self.closing = None;
        }
    }

    pub fn online_code(&self) -> &str {
        self.online.as_ref().map_or("", |o| &o.code)
    }

    /// The screen to draw: our own menu if it's open, else what everyone sees.
    pub(super) fn showing(&self) -> Screen {
        self.online.as_ref().and_then(|o| o.overlay).unwrap_or(self.screen)
    }

    // Campaign progress belongs to the host. Drawing it separately keeps
    // skipped rooms from granting phantom Silver or changing replay hashes.
    pub(super) fn banked_silver(&self) -> Option<u32> {
        match self.online.as_ref().map(|o| &o.role) {
            Some(Role::Guest(g)) => g.banked_silver,
            _ => self.slot.map(|_| self.progress.silver_total()),
        }
    }

    /// The room as drawn: like it is, but with corrections still sliding into place.
    pub(super) fn drawn(&self) -> Cow<'_, World> {
        let slides = self.online.as_ref().map_or(&[][..], |o| &o.slide);
        if slides.iter().all(|s| *s == (0, 0)) {
            return Cow::Borrowed(&self.world);
        }
        let mut w = self.world.clone();
        for (b, s) in w.bodies.iter_mut().zip(slides) {
            b.x += s.0;
            b.y += s.1;
        }
        Cow::Owned(w)
    }

    /// The hero this machine's player drives, when playing online.
    pub(super) fn own_hero(&self) -> Option<usize> {
        let me = self.online.as_ref()?.me;
        self.players.find(at_seat(me)).map(|p| self.players.list[p].hero)
    }

    /// Whose buttons dialog prompts show.
    pub(super) fn prompt_device(&self) -> DeviceKind {
        match self.players.list.first() {
            Some(p) if self.online.is_none() => p.device.kind(),
            _ => self.menu_device,
        }
    }

    /// Why nothing is moving, for the bottom of the screen.
    pub(super) fn online_status(&self) -> Option<String> {
        let o = self.online.as_ref()?;
        if !matches!(self.screen, Screen::Play | Screen::Card { .. }) || o.overlay.is_some() {
            return None;
        }
        if let Some(s) = o.paused()
            && s as usize != o.me
        {
            return Some(format!("PLAYER {} HAS A MENU OPEN", s + 1));
        }
        if o.waiting < WAIT_NOTICE {
            return None;
        }
        let on = o.roll.as_ref()?.waiting_for();
        Some(match on.iter().find(|&&c| c != o.me) {
            Some(&c) if o.is_host() || !on.contains(&MAP) => format!("WAITING FOR PLAYER {}", c + 1),
            _ => "WAITING FOR THE HOST".into(),
        })
    }

    /// The host's room just started over: everyone starts it together from tick 0.
    pub(super) fn new_round(&mut self) {
        let Some(o) = &mut self.online else { return };
        let Role::Host(h) = &mut o.role else { return };
        h.round += 1;
        o.roll = Some(Rollback::new(h.round, &self.def, &[]));
        o.slide.clear();
        o.waiting = 0;
        let to: Vec<Peer> = h.guests.keys().copied().collect();
        for p in to {
            o.send_round(p, &self.def.key);
        }
    }

    /// Restart or skip, for everybody. It happens once this frame's menus are done.
    pub(super) fn ask(&mut self, ask: Ask) {
        if let Some(o) = &mut self.online {
            o.asked.push(ask);
        }
    }

    /// The pause menu's items that work differently online. Returns true if this was one.
    pub(super) fn online_pause_item(&mut self, item: PauseItem) -> bool {
        match item {
            PauseItem::Restart => {
                self.ask(Ask::Restart);
                self.resume();
            }
            PauseItem::Skip => {
                self.ask(Ask::Skip);
                self.resume();
            }
            PauseItem::Title => self.hang_up("", false),
            PauseItem::Quit => self.hang_up("", true),
            _ => return false,
        }
        true
    }

    /// What's running, hashed, so mismatched copies refuse each other instead of drifting.
    fn fingerprint(&self) -> u64 {
        let mut all = env!("GG_SIM_HASH").as_bytes().to_vec();
        for p in whey_sim::room_files(&self.assets) {
            all.extend(p.file_name().and_then(|s| s.to_str()).unwrap_or("").bytes());
            all.extend(std::fs::read(&p).unwrap_or_default().into_iter().filter(|b| *b != b'\r'));
        }
        whey_sim::fixed::fnv1a(&all)
    }

    // ---- one frame ----

    pub(super) fn online_frame(&mut self, inp: &FrameInput, steps: u32) {
        let presses = self.receive(steps);
        let Some(o) = &self.online else { return };
        let (me, host) = (o.me, o.is_host());

        // The keyboard and every pad are all this machine's one player.
        let mut st = DeviceState::default();
        for (d, s) in &inp.devices {
            if !matches!(d, Device::KeysA | Device::Pad(_)) {
                continue;
            }
            if s.any_pressed || !s.held.is_empty() || s.start || s.swap != 0 {
                self.menu_device = d.kind();
            }
            st.held = st.held.with(s.held);
            st.pressed = st.pressed.with(s.pressed);
            st.swap = if s.swap != 0 { s.swap } else { st.swap };
            st.start |= s.start;
            st.reset_held |= s.reset_held;
            st.any_pressed |= s.any_pressed;
        }
        let mine = at_seat(me);
        self.players.update(mine, &st);
        let local = FrameInput { devices: vec![(mine, st)], record: false, watch: false, room_delta: 0, ..inp.clone() };
        self.read_nav(&local);
        self.prev_held = vec![(mine, st.held)];
        let nav = std::mem::take(&mut self.nav);

        if self.screen == Screen::Connecting {
            if inp.pause || st.start || nav.iter().any(|n| n.1.has(Buttons::INTERACT)) {
                self.hang_up("", false);
            }
            return;
        }

        let playing = matches!(self.screen, Screen::Card { .. } | Screen::Play);
        let lobby = matches!(self.screen, Screen::Title { .. });
        if lobby && inp.pause && self.online.as_ref().is_some_and(|o| o.overlay.is_none()) {
            return self.hang_up("", false);
        }
        let Some(o) = &mut self.online else { return };
        let mut opened = false;
        if o.overlay.is_none() {
            if playing && (inp.pause || st.start) {
                o.overlay = Some(Screen::pause(PauseView::Menu));
                opened = true;
            } else if lobby && nav.iter().any(|n| n.1.has(Buttons::INTERACT)) {
                o.overlay = Some(Screen::Title { help: true });
                opened = true;
            }
            if opened {
                self.sounds.push(Sfx::Blip);
            }
        } else if !playing && !lobby {
            // Everyone else moved on to a scene or a new room.
            o.overlay = None;
        }
        let busy = o.overlay.is_some();

        if host {
            let mut shared =
                if busy { FrameInput::default() } else { FrameInput { room_delta: inp.room_delta, ..local.clone() } };
            for (seat, p) in presses {
                let b = Buttons(p.nav);
                let st = DeviceState {
                    pressed: b,
                    swap: p.swap,
                    start: p.start && !playing,
                    any_pressed: p.any,
                    ..DeviceState::default()
                };
                shared.devices.push((at_seat(seat), st));
                self.nav.push((at_seat(seat), b));
            }
            if !busy {
                self.nav.extend(nav.iter().copied());
            }
            self.host_screen(&shared, steps);
        } else {
            let pressed = nav.iter().fold(Buttons::NONE, |b, n| b.with(n.1));
            let start = st.start || inp.pause;
            let any = st.any_pressed || inp.any_key || inp.enter;
            let wanted = if self.screen == Screen::Play { st.swap != 0 } else { any || start || !pressed.is_empty() };
            if !busy && wanted {
                let ok = if inp.enter { Buttons::JUMP } else { Buttons::NONE };
                let p = Press { nav: pressed.with(ok).0, swap: st.swap, start, any };
                if let Some(o) = &mut self.online {
                    o.send(HOST, &Msg::Press(p));
                }
                if self.screen == Screen::Play {
                    self.players.mask_all();
                }
            }
            self.guest_screen(steps);
        }
        if self.screen == Screen::Play && !busy {
            self.reset_hold_frame(&local, steps);
        }

        // Our own menu, on top.
        let overlay = self.online.as_ref().and_then(|o| o.overlay);
        if let Some(over) = overlay.filter(|_| !opened) {
            let under = std::mem::replace(&mut self.screen, over);
            self.nav = nav;
            match over {
                Screen::Pause { sel, view, hints } => self.pause_frame(&local, sel, view, hints),
                Screen::Options { sel, from } => self.options_frame(&local, sel, from),
                Screen::Remap { device, sel, capture, from } => self.remap_frame(&local, device, sel, capture, from),
                _ => self.title_frame(&local, true),
            }
            // It may have been LEAVE.
            let Some(o) = &mut self.online else { return };
            let now = std::mem::replace(&mut self.screen, under);
            let open = matches!(
                now,
                Screen::Pause { .. } | Screen::Options { .. } | Screen::Remap { .. } | Screen::Title { help: true }
            );
            o.overlay = open.then_some(now);
        }
        self.settle_asks();
        self.send_state(steps);
    }

    /// Do what was asked for (host) or pass it on (guest).
    fn settle_asks(&mut self) {
        let Some(o) = &mut self.online else { return };
        let asked = std::mem::take(&mut o.asked);
        for a in asked {
            let Some(o) = &mut self.online else { return };
            if !o.is_host() {
                o.send(HOST, &Msg::Ask(a));
            } else if matches!(self.screen, Screen::Card { .. } | Screen::Play) {
                match a {
                    Ask::Restart => {
                        self.screen = Screen::Play;
                        self.reset_room();
                        self.sounds.push(Sfx::Reset);
                        self.players.mask_all();
                    }
                    Ask::Skip => {
                        self.record_skip();
                        self.next_room();
                    }
                }
            }
        }
    }

    fn send_state(&mut self, steps: u32) {
        let screen = match self.screen {
            Screen::Card { .. } => Shared::Card,
            Screen::Play => Shared::Play,
            Screen::Cleared { .. } => Shared::Cleared,
            Screen::RestDay { sel } => Shared::RestDay(sel as u8),
            Screen::End => Shared::End,
            Screen::Credits { .. } => Shared::Credits,
            Screen::Scene { .. } => match self.story_at() {
                Some((id, line, typed)) => Shared::Scene { id, line: line as u16, typed },
                None => Shared::Card,
            },
            _ => Shared::Lobby,
        };
        let heroes = self.seats().map(|h| h.map(|h| h as u8));
        let Some(o) = &mut self.online else { return };
        let menu = matches!(o.overlay, Some(s) if s != Screen::Title { help: true });
        match &mut o.role {
            Role::Host(h) => {
                h.menus[0] = menu;
                let paused = h.menus.iter().position(|m| *m).map(|s| s as u8);
                let flow =
                    Flow { screen, heroes, paused, banked_silver: self.slot.map(|_| self.progress.silver_total()) };
                if h.sent.as_ref() != Some(&flow) {
                    h.sent = Some(flow.clone());
                    o.send_all(&Msg::Flow(flow));
                }
            }
            Role::Guest(g) => {
                if g.menu != menu {
                    g.menu = menu;
                    o.send(HOST, &Msg::Menu(menu));
                }
            }
        }
        o.quiet += steps;
        let relayed = o.paths().into_iter().flatten().any(|(_, direct)| !direct);
        let every = match self.screen {
            Screen::Play if !relayed => 1,
            Screen::Play => RELAY_EVERY,
            _ => 30,
        };
        if o.quiet < every {
            return;
        }
        o.quiet = 0;
        let Some(roll) = &o.roll else { return };
        let out: Vec<(Peer, Packet)> = match &o.role {
            Role::Host(h) => {
                h.guests.iter().map(|(p, g)| (*p, roll.packet(&g.remote, 0..CHANNELS, Some(g.seat)))).collect()
            }
            Role::Guest(g) => vec![(HOST, roll.packet(&g.host, o.me..o.me + 1, None))],
        };
        for (to, p) in out {
            o.send(to, &Msg::Roll(p));
        }
    }

    /// Each seat's hero.
    fn seats(&self) -> [Option<usize>; SEATS] {
        std::array::from_fn(|s| self.players.find(at_seat(s)).map(|p| self.players.list[p].hero))
    }

    // ---- what the room does ----

    /// The host's game: the couch game, with friends as devices.
    fn host_screen(&mut self, inp: &FrameInput, steps: u32) {
        match self.screen {
            Screen::Card { t } => {
                // The card waits while somebody reads their menu.
                if self.online.as_ref().is_some_and(|o| o.paused().is_none()) {
                    self.card_frame(inp, t.saturating_add(steps));
                }
            }
            Screen::Play => {
                if self.globals(inp) {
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
                self.play_online(steps);
            }
            Screen::Cleared { t } => self.cleared_frame(inp, t + steps),
            Screen::RestDay { sel } => self.rest_day_frame(inp, sel),
            Screen::End => self.end_frame(inp),
            Screen::Scene { .. } => self.scene_frame(inp, steps),
            Screen::Credits { t } => self.credits_frame(inp, t, steps),
            _ => self.lobby_frame(inp),
        }
    }

    /// Everyone picks a hero; the host picks the room and starts.
    fn lobby_frame(&mut self, inp: &FrameInput) {
        let mut start = inp.enter;
        let mut room = 0;
        for (d, st) in &inp.devices {
            let nav = self.nav_of(*d);
            let Some(p) = self.players.find(*d) else { continue };
            let host = *d == at_seat(0);
            if nav.any(Buttons::LEFT | Buttons::RIGHT) || st.swap != 0 {
                let dir = if nav.has(Buttons::LEFT) || st.swap < 0 { -1 } else { 1 };
                if self.players.swap(p, dir) {
                    self.sounds.push(Sfx::Swap);
                }
            } else if host && nav.any(Buttons::UP | Buttons::DOWN) {
                room = if nav.has(Buttons::UP) { -1 } else { 1 };
            }
            start |= host && (nav.has(Buttons::JUMP) || st.start);
        }
        if inp.room_delta != 0 {
            self.change_room(inp.room_delta);
        } else if room != 0 {
            self.pick_reached_room(room);
        } else if start {
            self.sounds.push(Sfx::Blip);
            self.start_playing(at_seat(0));
            self.play_room_scenes();
            self.players.mask_all();
        }
    }

    /// A guest's copy of the host's screen: clocks tick, but the host decides what's next.
    fn guest_screen(&mut self, steps: u32) {
        match &mut self.screen {
            Screen::Card { t } | Screen::Cleared { t } | Screen::Credits { t } => *t = t.saturating_add(steps),
            Screen::Scene { .. } => self.tick_story(steps),
            Screen::Play => self.play_online(steps),
            _ => {}
        }
    }

    /// Run the room.
    fn play_online(&mut self, steps: u32) {
        self.card_out = self.card_out.saturating_add(steps);
        let own = self.own_hero();
        let seats = self.seats();
        let Some(o) = &mut self.online else { return };
        if o.paused().is_some() || o.overlay.is_some() {
            return;
        }
        let steps = match &mut o.role {
            Role::Guest(g) => g.host.pace(steps),
            Role::Host(_) => steps,
        };
        for _ in 0..steps {
            let Some(o) = &mut self.online else { return };
            let (me, host) = (o.me, o.is_host());
            let Some(roll) = &mut o.roll else { return };
            if roll.wants(me) {
                let input = self.players.input();
                roll.write(me, own.and_then(|h| input[h]).unwrap_or_default().0);
            }
            if host {
                roll.write(MAP, pack_map(seats));
                for (s, _) in seats.iter().enumerate().filter(|(_, h)| h.is_none()) {
                    roll.write(s, 0);
                }
            }
            if !roll.advance(&mut self.world) {
                o.waiting += 1;
                break;
            }
            o.waiting = 0;
            self.show_step();
        }
        self.judge();
    }

    /// The host decides the room is over, from what really happened rather than from guesses.
    fn judge(&mut self) {
        let Some(o) = &self.online else { return };
        let Some(roll) = o.roll.as_ref().filter(|_| o.is_host()) else { return };
        let (cleared, rest) = (roll.confirmed().cleared, roll.confirmed().rest_day());
        if cleared {
            self.record_clear(false);
            self.screen = Screen::Cleared { t: 0 };
        } else if !rest {
            self.rest_day_dismissed = false;
        } else if !self.rest_day_dismissed {
            self.screen = Screen::RestDay { sel: 0 };
            self.sounds.push(Sfx::Blip);
        }
    }

    // ---- messages ----

    /// Handle everything that's arrived. Returns the guests' button presses.
    fn receive(&mut self, steps: u32) -> Vec<(usize, Press)> {
        let mut presses: Vec<(usize, Press)> = Vec::new();
        let Some(o) = &mut self.online else { return presses };
        if let Role::Host(h) = &mut o.role {
            for g in h.guests.values_mut() {
                g.trust = g.trust.saturating_sub(steps);
                g.silent = g.silent.saturating_add(steps);
            }
        }
        for e in o.link.poll() {
            let Some(o) = &self.online else { break };
            if o.is_host() {
                self.host_event(e, &mut presses);
            } else {
                self.guest_event(e);
            }
        }
        if let Some(o) = &mut self.online
            && let Some(roll) = &mut o.roll
        {
            if roll.behind() > FAR_BEHIND {
                roll.catch_up(&mut self.world, u32::MAX);
                self.view.reset();
                o.slide.clear();
            } else {
                let was: Vec<(i32, i32)> = self.world.bodies.iter().map(|b| (b.x, b.y)).collect();
                if roll.reconcile(&mut self.world) {
                    slide(&mut o.slide, &was, &self.world);
                }
            }
            for s in &mut o.slide {
                *s = (0..steps).fold(*s, |(x, y), _| (x * 4 / 5, y * 4 / 5));
            }
        }
        // Check after polling so a packet received this frame wins over the timeout.
        if let Some(o) = &self.online
            && let Role::Host(h) = &o.role
            && let Some(roll) = &o.roll
            && matches!(self.screen, Screen::Play | Screen::Card { .. })
        {
            let mut gone = Vec::new();
            for (&peer, g) in &h.guests {
                if g.silent >= SILENT_TICKS
                    && (h.menus[g.seat] || (roll.stalled() && roll.waiting_for().contains(&g.seat)))
                {
                    gone.push(peer);
                }
            }
            for peer in gone {
                self.unseat(peer);
            }
        }
        presses
    }

    fn host_event(&mut self, e: LinkEvent, presses: &mut Vec<(usize, Press)>) {
        let Some(o) = &mut self.online else { return };
        let Role::Host(h) = &mut o.role else { return };
        let (from, bytes) = match e {
            LinkEvent::Online => {
                h.reachable = true;
                return;
            }
            LinkEvent::Joined(_) => return,
            LinkEvent::Left(p) => return self.unseat(p),
            LinkEvent::Failed(why) => {
                if h.guests.is_empty() {
                    self.hang_up(&why.to_uppercase(), false);
                } else {
                    self.toast(why.to_uppercase());
                }
                return;
            }
            LinkEvent::Data(from, bytes) => (from, bytes),
        };
        let Ok(msg) = postcard::from_bytes::<Msg>(&bytes) else { return };
        if let Msg::Hello { protocol, version: theirs, fingerprint, token } = msg {
            let mine = version();
            let refuse = if protocol != PROTOCOL || theirs != mine {
                Some(format!("DIFFERENT VERSIONS: THE HOST HAS {mine}, YOU HAVE {theirs}"))
            } else if fingerprint != self.fingerprint() {
                Some("YOUR COPY OF THE GAME DOESN'T MATCH THE HOST'S. GET THE SAME ONE.".to_string())
            } else {
                None
            };
            return self.seat(from, token, refuse);
        }
        let Some(g) = h.guests.get_mut(&from) else { return };
        g.silent = 0;
        let seat = g.seat;
        match msg {
            Msg::Roll(p) => {
                let Some(roll) = &mut o.roll else { return };
                let agrees = roll.receive(&p, &mut g.remote, |c| c == seat);
                if !agrees && g.trust == 0 {
                    eprintln!(
                        "golds-gains: player {} drifted at round {}; sending them the room again",
                        seat + 1,
                        p.round
                    );
                    let room = self.def.key.clone();
                    o.send_round(from, &room);
                }
            }
            Msg::Press(p) => match presses.iter_mut().find(|(s, _)| *s == seat) {
                Some((_, q)) => {
                    q.nav |= p.nav;
                    q.swap = if p.swap != 0 { p.swap } else { q.swap };
                    q.start |= p.start;
                    q.any |= p.any;
                }
                None => presses.push((seat, p)),
            },
            Msg::Menu(open) => h.menus[seat] = open,
            Msg::Ask(a) => o.asked.push(a),
            Msg::Bye => self.unseat(from),
            _ => {}
        }
    }

    /// Someone wants in.
    fn seat(&mut self, peer: Peer, token: u64, refuse: Option<String>) {
        // They may be back before we noticed they'd gone.
        let ghost = self.online.as_ref().and_then(|o| match &o.role {
            Role::Host(h) => h.guests.iter().find(|(_, g)| g.token == token).map(|(p, _)| *p),
            Role::Guest(_) => None,
        });
        if let Some(p) = ghost {
            self.unseat(p);
        }
        let seat = (1..SEATS).find(|&s| self.players.find(at_seat(s)).is_none());
        let Some(o) = &mut self.online else { return };
        let why = refuse.or_else(|| seat.is_none().then(|| "THAT ROOM ALREADY HAS FOUR PLAYERS".to_string()));
        if let Some(why) = why {
            return o.send(peer, &Msg::Refused(why));
        }
        let (Some(seat), Role::Host(h)) = (seat, &mut o.role) else { return };
        let _ = self.players.join(at_seat(seat), &DeviceState::default());
        if let Some(old) = h.left.remove(&token).filter(|&h| !self.players.claimed(h))
            && let Some(p) = self.players.find(at_seat(seat))
        {
            self.players.list[p].hero = old;
        }
        h.guests.insert(peer, Guest { seat, remote: Remote::default(), token, silent: 0, trust: 0 });
        h.menus[seat] = false;
        h.sent = None;
        if let Some(roll) = &mut o.roll
            && roll.tick() > 0
        {
            let from = roll.tick() + DELAY + SEAT_LEAD;
            roll.fill(seat, from);
        }
        o.send(peer, &Msg::Welcome { seat: seat as u8 });
        o.send_round(peer, &self.def.key);
        self.sounds.push(Sfx::Join);
        self.toast(format!("PLAYER {} JOINED", seat + 1));
    }

    /// Someone's gone: their hero is free for anybody to swap to.
    fn unseat(&mut self, peer: Peer) {
        let Some(o) = &mut self.online else { return };
        let Role::Host(h) = &mut o.role else { return };
        let Some(g) = h.guests.remove(&peer) else { return };
        h.menus[g.seat] = false;
        o.link.drop_peer(peer);
        if let Some(p) = self.players.find(at_seat(g.seat)) {
            h.left.insert(g.token, self.players.list[p].hero);
            self.players.leave(p);
        }
        self.toast(format!("PLAYER {} LEFT", g.seat + 1));
    }

    fn guest_event(&mut self, e: LinkEvent) {
        let hash = matches!(e, LinkEvent::Joined(_)).then(|| self.fingerprint());
        let Some(o) = &mut self.online else { return };
        let Role::Guest(g) = &mut o.role else { return };
        let bytes = match e {
            LinkEvent::Joined(_) => {
                let hello = Msg::Hello {
                    protocol: PROTOCOL,
                    version: version(),
                    fingerprint: hash.unwrap_or_default(),
                    token: g.token,
                };
                return o.send(HOST, &hello);
            }
            LinkEvent::Left(_) if g.been_in && self.screen != Screen::Connecting => {
                // Try the same code again; the host may only have blinked.
                g.host = Remote::default();
                (g.menu, g.paused) = (false, None);
                o.overlay = None;
                o.roll = None;
                o.link = (o.dial)();
                self.story = None;
                self.screen = Screen::Connecting;
                return;
            }
            LinkEvent::Left(_) => return self.hang_up("LOST THE CONNECTION TO THE HOST", false),
            LinkEvent::Failed(why) => {
                let why = if g.been_in { "LOST THE CONNECTION TO THE HOST".into() } else { why.to_uppercase() };
                return self.hang_up(&why, false);
            }
            LinkEvent::Data(_, bytes) => bytes,
            LinkEvent::Online => return,
        };
        let Ok(msg) = postcard::from_bytes::<Msg>(&bytes) else { return };
        match msg {
            Msg::Refused(why) => self.hang_up(&why, false),
            Msg::Welcome { seat } => {
                g.been_in = true;
                o.me = (seat as usize).min(SEATS - 1);
                self.sounds.push(Sfx::Join);
            }
            Msg::Round { id, room, history } => self.follow_round(id, &room, &history),
            Msg::Flow(f) => self.follow(f),
            Msg::Roll(p) => {
                let me = o.me;
                if let Some(roll) = &mut o.roll {
                    // If we've drifted, the host notices too and sends the room again.
                    roll.receive(&p, &mut g.host, |c| c != me);
                }
            }
            Msg::Bye => self.hang_up("THE HOST CLOSED THE ROOM", false),
            _ => {}
        }
    }

    fn follow_round(&mut self, id: u32, room: &str, history: &[Rows]) {
        if self.def.key != room {
            let stem = |p: &PathBuf| p.file_stem().and_then(|s| s.to_str()) == Some(room);
            let found = self.rooms.iter().position(stem);
            if !found.is_some_and(|i| self.load_room(i)) {
                return self.hang_up(&format!("THIS COPY HAS NO ROOM CALLED {room}"), false);
            }
        } else {
            self.reset_room();
        }
        if self.screen == Screen::Play && history.iter().all(|r| r.is_empty()) {
            self.sounds.push(Sfx::Reset);
        }
        let Some(o) = &mut self.online else { return };
        let mut roll = Rollback::new(id, &self.def, history);
        if let Role::Guest(g) = &mut o.role {
            roll.sent_history(&mut g.host);
        }
        if let Some(old) = &o.roll {
            roll.keep(o.me, old);
        }
        roll.catch_up(&mut self.world, u32::MAX);
        o.roll = Some(roll);
        o.slide.clear();
        o.waiting = 0;
    }

    /// Show what the host shows.
    fn follow(&mut self, f: Flow) {
        let Some(o) = &mut self.online else { return };
        let me = o.me;
        if let Role::Guest(g) = &mut o.role {
            g.paused = f.paused;
            g.banked_silver = f.banked_silver;
        }
        let before = self.seats();
        for (s, hero) in f.heroes.iter().enumerate() {
            let hero = hero.map(|h| h as usize % 4);
            match (self.players.find(at_seat(s)), hero) {
                (Some(p), Some(h)) => self.players.list[p].hero = h,
                (Some(p), None) => {
                    self.players.leave(p);
                    self.toast(format!("PLAYER {} LEFT", s + 1));
                }
                (None, Some(h)) => {
                    self.players.seat(at_seat(s), h);
                    // Not for the ones who were here before us.
                    if s != me && before[me].is_some() {
                        self.sounds.push(Sfx::Join);
                        self.toast(format!("PLAYER {} JOINED", s + 1));
                    }
                }
                (None, None) => {}
            }
        }
        let after = self.seats();
        if (0..SEATS).any(|s| before[s].is_some() && after[s].is_some() && before[s] != after[s]) {
            self.sounds.push(Sfx::Swap);
        }
        let was = self.screen;
        match f.screen {
            Shared::Lobby => self.screen = Screen::TITLE,
            Shared::Card if matches!(was, Screen::Card { .. }) => {}
            Shared::Card => self.show_card(),
            Shared::Play => {
                self.screen = Screen::Play;
                if matches!(was, Screen::Card { .. }) {
                    self.card_out = 0;
                    self.players.mask_everything();
                } else if was != Screen::Play {
                    self.players.mask_all();
                }
            }
            Shared::Cleared if matches!(was, Screen::Cleared { .. }) => {}
            Shared::Cleared => self.screen = Screen::Cleared { t: 0 },
            Shared::RestDay(sel) => self.screen = Screen::RestDay { sel: sel as usize },
            Shared::End => self.screen = Screen::End,
            Shared::Scene { id, line, typed } => self.mirror_story(&id, line as usize, typed),
            Shared::Credits if matches!(was, Screen::Credits { .. }) => {}
            Shared::Credits => self.screen = Screen::Credits { t: 0 },
        }
        if !matches!(self.screen, Screen::Scene { .. }) {
            self.story = None;
        }
        if std::mem::discriminant(&was) != std::mem::discriminant(&self.screen) {
            self.sounds.push(Sfx::Blip);
        }
    }

    // ---- joining and drawing ----

    /// Typing a room code. Letters are letters here, whatever they're bound to; pads spin
    /// through them with Up/Down.
    pub(super) fn join_code_frame(&mut self, inp: &FrameInput) {
        const LETTERS: &str = "34679CDFGHJKMNPQRTVWXY";
        let mut code = std::mem::take(&mut self.code_entry);
        let before = code.clone();
        for k in &inp.raw_keys {
            if k == "Backspace" {
                code.pop();
            }
            let typed = ["Key", "Digit", "Numpad"].iter().find_map(|p| k.strip_prefix(p));
            if let Some(c) = typed.filter(|t| t.len() == 1).and_then(|t| t.chars().next()).filter(|c| is_code_char(*c))
                && code.len() < whey_net::code::LEN
            {
                code.push(c);
            }
        }
        let pads = self.nav.iter().filter(|n| matches!(n.0, Device::Pad(_)));
        let pad = pads.fold(Buttons::NONE, |b, n| b.with(n.1));
        if pad.any(Buttons::UP | Buttons::DOWN) {
            let n = LETTERS.len();
            let at = code.pop().and_then(|c| LETTERS.find(c)).unwrap_or(n - 1);
            let at = if pad.has(Buttons::UP) { at + n - 1 } else { at + 1 } % n;
            code.extend(LETTERS[at..].chars().next());
        } else if pad.has(Buttons::RIGHT) && code.len() < whey_net::code::LEN {
            code.push('3');
        } else if pad.has(Buttons::LEFT) {
            code.pop();
        }
        if code != before {
            self.sounds.push(Sfx::Blip);
        }
        self.code_entry = code;
        if inp.pause || pad.has(Buttons::INTERACT) {
            return self.open_menu_at(menus::MenuItem::JoinOnline);
        }
        let start = inp.devices.iter().any(|(_, s)| s.start);
        if inp.enter || start || pad.has(Buttons::JUMP) {
            let code = self.code_entry.clone();
            if !self.join_online(&code) {
                self.toast("A ROOM CODE IS 8 LETTERS AND NUMBERS");
            }
            self.sounds.push(Sfx::Blip);
        }
    }

    pub(super) fn draw_joining(&self, c: &mut Canvas) {
        let back = self.online.as_ref().is_some_and(|o| matches!(&o.role, Role::Guest(g) if g.been_in));
        let waiting = match self.screen {
            Screen::Connecting if back => Some("LOST THE HOST - TRYING AGAIN"),
            Screen::Connecting => Some("LOOKING FOR THE HOST"),
            _ => None,
        };
        let code = match &self.online {
            Some(o) => o.code.replace('-', ""),
            None => self.code_entry.clone(),
        };
        whey_view::menus::join_online(c, &self.view.art, self.frame, &code, waiting, self.menu_device);
        draw_toast(c, &self.view.art, &self.hud(), 330);
    }

    pub(super) fn draw_online_lobby(&self, c: &mut Canvas, paused: bool) {
        let Some(o) = &self.online else { return };
        let seats = self.seats();
        let note = match &o.role {
            Role::Host(h) if !h.reachable => "GOING ONLINE...",
            _ if seats.iter().all(|s| s.is_some()) => "EVERYBODY'S HERE",
            _ => "FRIENDS PICK JOIN ONLINE AND TYPE THIS IN, NOW OR MID-GAME",
        };
        let room = format!("ROOM {}: {}", self.room_idx + 1, self.def.name.to_uppercase());
        let l = whey_view::menus::OnlineLobby {
            code: &o.code,
            note,
            seats,
            me: o.me,
            room: &room,
            paths: o.paths(),
            paused,
        };
        whey_view::menus::online_lobby(c, &self.view.art, self.frame, &l, self.menu_device);
        draw_toast(c, &self.view.art, &self.hud(), 330);
    }
}

#[cfg(test)]
mod tests;
