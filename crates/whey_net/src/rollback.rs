//! Rollback for one attempt at a room.
//!
//! Every machine runs the room itself and only inputs cross the network. A tick's inputs are one
//! row of [`CHANNELS`] numbers: each seat's buttons, plus which hero each seat drives. Rows we
//! don't have yet are guessed (whatever that seat did last), and when the real ones turn out
//! different the room is wound back to the last tick everybody agrees on and played forward again.

use std::collections::{BTreeMap, VecDeque};

use serde::{Deserialize, Serialize};
use whey_sim::world::{Ev, Event};
use whey_sim::{Buttons, RoomDef, TickInput, World};

pub const SEATS: usize = 4;
/// Four seats' buttons, then the hero map.
pub const CHANNELS: usize = SEATS + 1;
/// The channel saying which hero each seat drives. Only the host writes it.
pub const MAP: usize = SEATS;
/// Your own presses reach your hero this many ticks later, which hides some of the trip to
/// everyone else.
pub const DELAY: u32 = 2;
/// Stop and wait rather than guess further ahead than this (0.4 s).
pub const MAX_AHEAD: u32 = 24;
/// Compare notes on the room this often.
const HASH_EVERY: u32 = 120;
/// An effect that comes back within this many ticks of where we first guessed it is the same one.
const SAME_EVENT: u32 = 10;
/// Most rows of one channel in a packet. Someone catching up gets them over several packets.
const PACKET_ROWS: usize = 240;

/// `heroes[seat]` packed into a row value: a nibble per seat, 15 for nobody.
pub fn pack_map(heroes: [Option<usize>; SEATS]) -> u16 {
    heroes.iter().enumerate().fold(0, |m, (s, h)| m | (h.map_or(15, |h| h as u16 & 15) << (4 * s)))
}

fn row_input(row: &[u16; CHANNELS]) -> TickInput {
    let mut out: TickInput = [None; 4];
    for (seat, &b) in row[..SEATS].iter().enumerate() {
        let hero = (row[MAP] >> (4 * seat)) & 15;
        if let Some(slot) = out.get_mut(hero as usize) {
            *slot = Some(Buttons(b));
        }
    }
    out
}

/// Consecutive rows of one channel, run-length encoded.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rows {
    pub chan: u8,
    pub start: u32,
    runs: Vec<(u16, u32)>,
}

impl Rows {
    fn new(chan: usize, start: usize, rows: &[u16]) -> Rows {
        let mut runs: Vec<(u16, u32)> = Vec::new();
        for &r in rows {
            match runs.last_mut() {
                Some((v, n)) if *v == r => *n += 1,
                _ => runs.push((r, 1)),
            }
        }
        Rows { chan: chan as u8, start: start as u32, runs }
    }

    pub fn is_empty(&self) -> bool {
        self.runs.is_empty()
    }

    fn iter(&self) -> impl Iterator<Item = u16> + '_ {
        self.runs.iter().flat_map(|&(v, n)| std::iter::repeat_n(v, n as usize))
    }
}

/// What a machine sends every frame. Anything lost is simply in the next one too.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Packet {
    pub round: u32,
    /// The sender's current tick.
    tick: u32,
    /// How far the sender is ahead of the newest tick it has heard of from the receiver.
    lead: i32,
    /// How many rows of each channel the sender has.
    have: [u32; CHANNELS],
    rows: Vec<Rows>,
    hash: Option<(u32, u64)>,
}

/// What we know about a machine at the other end of a link.
#[derive(Clone, Debug, Default)]
pub struct Remote {
    round: u32,
    have: [u32; CHANNELS],
    tick: u32,
    /// Smoothed estimate, in 1/16 ticks, of how far ahead of them we are.
    ahead: i32,
    heard: bool,
}

pub struct Rollback {
    pub round: u32,
    log: [Vec<u16>; CHANNELS],
    /// The room as of the last tick with nothing guessed.
    confirmed: World,
    /// The rows used for the guessed ticks after `confirmed`.
    used: VecDeque<[u16; CHANNELS]>,
    /// Effects already shown for recent ticks; `true` once the current history accounts for them.
    played: VecDeque<(u32, Ev, bool)>,
    fresh: Vec<Event>,
    hashes: BTreeMap<u32, u64>,
    /// Ticks wound back and replayed, for the tests and the status line.
    pub replayed: u64,
    pub rollbacks: u64,
}

impl Rollback {
    /// Start a room. `log` is what already happened in it, for someone joining late.
    pub fn new(round: u32, def: &RoomDef, log: &[Rows]) -> Rollback {
        let mut r = Rollback {
            round,
            log: Default::default(),
            confirmed: World::new(def),
            used: VecDeque::new(),
            played: VecDeque::new(),
            fresh: Vec::new(),
            hashes: BTreeMap::new(),
            replayed: 0,
            rollbacks: 0,
        };
        for rows in log {
            r.add_rows(rows);
        }
        r
    }

    /// Everything so far, for someone joining now.
    pub fn history(&self) -> Vec<Rows> {
        self.log.iter().enumerate().map(|(c, l)| Rows::new(c, 0, l)).collect()
    }

    fn add_rows(&mut self, rows: &Rows) {
        let Some(log) = self.log.get_mut(rows.chan as usize) else { return };
        let Some(skip) = log.len().checked_sub(rows.start as usize) else { return };
        // A nonsense run length must not eat all the memory.
        let room = (1usize << 24).saturating_sub(log.len());
        log.extend(rows.iter().skip(skip).take(room));
    }

    /// Ticks for which every row is known.
    fn known(&self) -> u32 {
        self.log.iter().map(Vec::len).min().unwrap_or(0) as u32
    }

    /// The tick on screen.
    pub fn tick(&self) -> u32 {
        self.confirmed.tick + self.used.len() as u32
    }

    pub fn confirmed(&self) -> &World {
        &self.confirmed
    }

    /// The room's hash at tick `t`, if it was a recent one that got hashed.
    pub fn hash_at(&self, t: u32) -> Option<u64> {
        self.hashes.get(&t).copied()
    }

    pub fn value(&self, chan: usize, t: u32) -> u16 {
        self.log[chan].get(t as usize).copied().unwrap_or(0)
    }

    /// Rows of `chan` we have.
    pub fn len(&self, chan: usize) -> u32 {
        self.log[chan].len() as u32
    }

    /// The seats (as channels) whose inputs are holding everyone up.
    pub fn waiting_for(&self) -> Vec<usize> {
        let known = self.known();
        (0..CHANNELS).filter(|&c| self.len(c) == known).collect()
    }

    pub fn stalled(&self) -> bool {
        self.used.len() as u32 >= MAX_AHEAD && self.known() <= self.confirmed.tick
    }

    /// Fill `chan` with nothing up to tick `to` (an empty seat, or one about to be taken).
    pub fn fill(&mut self, chan: usize, to: u32) {
        let log = &mut self.log[chan];
        if log.len() < to as usize {
            log.resize(to as usize, 0);
        }
    }

    /// Record what `chan` does [`DELAY`] ticks from now.
    pub fn write(&mut self, chan: usize, value: u16) {
        let at = self.tick() + DELAY;
        if self.len(chan) <= at {
            self.fill(chan, at);
            self.log[chan].push(value);
        }
    }

    /// Carry over what `chan` already did in an older copy of this round. Those rows may be on
    /// their way to the host, so they can't be decided again.
    pub fn keep(&mut self, chan: usize, old: &Rollback) {
        let n = self.log[chan].len();
        if old.round == self.round && old.log[chan].len() > n {
            self.log[chan].extend_from_slice(&old.log[chan][n..]);
        }
    }

    /// Does [`Rollback::write`] still need a value from `chan`? (Not while everyone waits.)
    pub fn wants(&self, chan: usize) -> bool {
        self.len(chan) <= self.tick() + DELAY
    }

    /// Treat `to` as having everything so far: they were just sent [`Rollback::history`].
    pub fn sent_history(&self, to: &mut Remote) {
        *to = Remote { round: self.round, have: std::array::from_fn(|c| self.len(c)), ..Remote::default() };
    }

    /// The rows for tick `t` (the step from `t` to `t + 1`), guessing what's missing.
    fn row(&self, t: u32) -> [u16; CHANNELS] {
        std::array::from_fn(|c| {
            let log = &self.log[c];
            log.get(t as usize).or(log.last()).copied().unwrap_or(if c == MAP { u16::MAX } else { 0 })
        })
    }

    fn play_events(&mut self, tick: u32, events: &[Event]) {
        for e in events {
            let seen = self.played.iter_mut().find(|(t, k, ok)| !ok && *k == e.kind && t.abs_diff(tick) <= SAME_EVENT);
            if let Some(p) = seen {
                p.2 = true;
            } else {
                self.played.push_back((tick, e.kind.clone(), true));
                self.fresh.push(e.clone());
            }
        }
    }

    fn confirm_one(&mut self) {
        let row = self.row(self.confirmed.tick);
        self.confirmed.step(&row_input(&row));
        self.used.pop_front();
        let t = self.confirmed.tick;
        if t.is_multiple_of(HASH_EVERY) {
            self.hashes.insert(t, self.confirmed.hash());
            self.hashes.retain(|&k, _| k + 20 * HASH_EVERY > t);
        }
    }

    /// Take in the rows that have arrived, winding `shown` back if a guess was wrong. Returns
    /// true if it was.
    pub fn reconcile(&mut self, shown: &mut World) -> bool {
        let now = self.tick();
        let base = self.confirmed.tick;
        let wrong = (base..now).any(|t| self.row(t) != self.used[(t - base) as usize]);
        if wrong {
            for p in &mut self.played {
                if p.0 > base {
                    p.2 = false;
                }
            }
        }
        while self.confirmed.tick < self.known().min(now) {
            self.confirm_one();
            if wrong {
                let events = std::mem::take(&mut self.confirmed.events);
                self.play_events(self.confirmed.tick, &events);
            }
        }
        if wrong {
            shown.clone_from(&self.confirmed);
            self.used.clear();
            self.rollbacks += 1;
            while self.tick() < now {
                self.step_shown(shown);
                self.replayed += 1;
            }
        }
        while self.played.front().is_some_and(|p| p.0 + 2 * SAME_EVENT + MAX_AHEAD < now) {
            self.played.pop_front();
        }
        wrong
    }

    fn step_shown(&mut self, shown: &mut World) {
        let row = self.row(self.tick());
        shown.step(&row_input(&row));
        self.used.push_back(row);
        self.play_events(shown.tick, &shown.events);
    }

    /// Step the room once, unless we're too far ahead of what's known. Afterwards
    /// `shown.events` holds only effects that haven't been shown yet.
    pub fn advance(&mut self, shown: &mut World) -> bool {
        if self.stalled() {
            return false;
        }
        self.step_shown(shown);
        shown.events = std::mem::take(&mut self.fresh);
        true
    }

    /// How many known ticks we haven't played yet.
    pub fn behind(&self) -> u32 {
        self.known().saturating_sub(self.tick())
    }

    /// Someone who just joined: play up to `max` known ticks without showing them.
    pub fn catch_up(&mut self, shown: &mut World, max: u32) {
        self.reconcile(shown);
        let to = self.known().min(self.confirmed.tick.saturating_add(max));
        if to <= self.tick() {
            return;
        }
        while self.confirmed.tick < to {
            self.confirm_one();
        }
        self.fresh.clear();
        shown.clone_from(&self.confirmed);
        shown.events.clear();
    }

    /// The next packet for `to`. `skip` is the receiver's own seat, whose rows come from them.
    pub fn packet(&self, to: &Remote, chans: std::ops::Range<usize>, skip: Option<usize>) -> Packet {
        let have = if to.round == self.round { to.have } else { [0; CHANNELS] };
        let rows = chans
            .filter(|c| Some(*c) != skip)
            .filter_map(|c| {
                let log = &self.log[c];
                let start = (have[c] as usize).min(log.len());
                let end = (start + PACKET_ROWS).min(log.len());
                (start < end).then(|| Rows::new(c, start, &log[start..end]))
            })
            .collect();
        let theirs = if to.round == self.round { to.tick } else { 0 };
        Packet {
            round: self.round,
            tick: self.tick(),
            lead: self.tick() as i32 - theirs as i32,
            have: std::array::from_fn(|c| self.len(c)),
            rows,
            hash: self.hashes.last_key_value().map(|(t, h)| (*t, *h)),
        }
    }

    /// Take in a packet. `chans` are the channels the sender may write. Returns false if the
    /// sender's room has drifted from ours.
    pub fn receive(&mut self, p: &Packet, from: &mut Remote, chans: impl Fn(usize) -> bool) -> bool {
        if p.round != self.round {
            return true;
        }
        if from.round != self.round {
            *from = Remote { round: self.round, ..Remote::default() };
        }
        for (mine, theirs) in from.have.iter_mut().zip(p.have) {
            *mine = theirs.max(*mine);
        }
        if p.tick >= from.tick {
            from.tick = p.tick;
            // Both leads are off by the same trip time, so half the difference is the real gap.
            let gap = (self.tick() as i32 - p.tick as i32 - p.lead) * 16 / 2;
            from.ahead = if from.heard { from.ahead + (gap - from.ahead) / 8 } else { gap };
            from.heard = true;
        }
        for r in &p.rows {
            if chans(r.chan as usize) {
                self.add_rows(r);
            }
        }
        match p.hash {
            Some((t, h)) => self.hashes.get(&t).is_none_or(|mine| *mine == h),
            None => true,
        }
    }
}

impl Remote {
    /// How many ticks to run this frame instead of `steps`, to drift towards the other machine's
    /// clock: one more if we've fallen behind, one fewer if we're running ahead.
    pub fn pace(&mut self, steps: u32) -> u32 {
        let nudge = |r: &mut Remote, by: i32| r.ahead += by * 16;
        if steps == 0 {
            0
        } else if self.ahead > 20 {
            nudge(self, -1);
            steps - 1
        } else if self.ahead < -20 {
            nudge(self, 1);
            steps + 1
        } else {
            steps
        }
    }
}
