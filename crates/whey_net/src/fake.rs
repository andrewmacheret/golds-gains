//! A pretend network for tests: a star of links with latency, jitter and loss, driven by a
//! clock the test turns.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

use whey_sim::fixed::Rng;

use crate::link::{HOST, Lane, Link, LinkEvent, Peer};

/// How bad the network is. Times are one way, in ms.
#[derive(Clone, Copy, Debug, Default)]
pub struct Weather {
    pub latency: u32,
    pub jitter: u32,
    /// Percent of fast messages that never arrive.
    pub loss: u32,
}

/// One end of a link: the guest's number, and whether it's the host's end.
type End = (Peer, bool);

struct Net {
    now: u32,
    weather: HashMap<Peer, Weather>,
    /// (arrival time, sequence, to, event)
    flying: Vec<(u32, u64, End, LinkEvent)>,
    /// When the last reliable message to each end lands: later ones can't overtake it.
    sure: HashMap<End, u32>,
    cut: HashSet<Peer>,
    seq: u64,
    next: Peer,
    rng: Rng,
}

impl Net {
    fn send(&mut self, to: End, lane: Lane, e: LinkEvent) {
        if self.cut.contains(&to.0) {
            return;
        }
        let w = self.weather.get(&to.0).copied().unwrap_or_default();
        let mut roll = |n: u32| if n == 0 { 0 } else { self.rng.next_u32() % n };
        if lane == Lane::Fast && roll(100) < w.loss {
            return;
        }
        let mut at = self.now + w.latency + roll(w.jitter + 1);
        if lane == Lane::Sure {
            at = at.max(self.sure.get(&to).copied().unwrap_or(0));
            self.sure.insert(to, at);
        }
        self.seq += 1;
        self.flying.push((at, self.seq, to, e));
    }

    fn cut(&mut self, guest: Peer) {
        if self.cut.contains(&guest) {
            return;
        }
        for end in [(guest, true), (guest, false)] {
            let peer = if end.1 { guest } else { HOST };
            self.send(end, Lane::Sure, LinkEvent::Left(peer));
        }
        self.cut.insert(guest);
    }
}

#[derive(Clone)]
pub struct FakeNet(Arc<Mutex<Net>>);

impl FakeNet {
    pub fn new(seed: u64) -> FakeNet {
        FakeNet(Arc::new(Mutex::new(Net {
            now: 0,
            weather: HashMap::new(),
            flying: Vec::new(),
            sure: HashMap::new(),
            cut: HashSet::new(),
            seq: 0,
            next: 0,
            rng: Rng(seed | 1),
        })))
    }

    fn net(&self) -> std::sync::MutexGuard<'_, Net> {
        self.0.lock().expect("fake net")
    }

    pub fn pass(&self, ms: u32) {
        self.net().now += ms;
    }

    pub fn host(&self) -> FakeLink {
        FakeLink { net: self.clone(), guest: None }
    }

    /// A new guest, already connected to the host.
    pub fn join(&self, weather: Weather) -> FakeLink {
        let mut n = self.net();
        let id = n.next;
        n.next += 1;
        n.weather.insert(id, weather);
        n.send((id, true), Lane::Sure, LinkEvent::Joined(id));
        n.send((id, false), Lane::Sure, LinkEvent::Joined(HOST));
        FakeLink { net: self.clone(), guest: Some(id) }
    }

    /// Guest number `guest` drops off the network.
    pub fn cut(&self, guest: Peer) {
        self.net().cut(guest);
    }
}

pub struct FakeLink {
    net: FakeNet,
    guest: Option<Peer>,
}

impl Link for FakeLink {
    fn send(&mut self, to: Peer, lane: Lane, bytes: Vec<u8>) {
        let (end, from) = match self.guest {
            None => ((to, false), HOST),
            Some(me) => ((me, true), me),
        };
        self.net.net().send(end, lane, LinkEvent::Data(from, bytes));
    }

    fn poll(&mut self) -> Vec<LinkEvent> {
        let mut n = self.net.net();
        let now = n.now;
        let mine = |to: &End| match self.guest {
            None => to.1,
            Some(me) => *to == (me, false),
        };
        let (mut here, rest): (Vec<_>, Vec<_>) =
            std::mem::take(&mut n.flying).into_iter().partition(|(at, _, to, _)| *at <= now && mine(to));
        n.flying = rest;
        here.sort_by_key(|m| (m.0, m.1));
        here.into_iter().map(|m| m.3).collect()
    }

    fn drop_peer(&mut self, peer: Peer) {
        self.net.cut(self.guest.unwrap_or(peer));
    }

    fn path(&self, peer: Peer) -> Option<(u32, bool)> {
        let guest = self.guest.unwrap_or(peer);
        let n = self.net.net();
        if n.cut.contains(&guest) {
            return None;
        }
        n.weather.get(&guest).map(|w| (w.latency * 2, true))
    }
}

impl Drop for FakeLink {
    fn drop(&mut self) {
        if let Some(me) = self.guest {
            self.net.cut(me);
        }
    }
}
