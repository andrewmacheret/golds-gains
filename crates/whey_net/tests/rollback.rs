//! Rollback over a bad network: everybody ends up with the same room.

use whey_net::fake::{FakeLink, FakeNet, Weather};
use whey_net::link::{HOST, Lane, Link, LinkEvent};
use whey_net::rollback::{CHANNELS, MAP, Packet, Remote, Rollback, pack_map};
use whey_sim::fixed::Rng;
use whey_sim::{Buttons, RoomDef, TickInput, World};

struct Machine {
    seat: usize,
    link: FakeLink,
    roll: Rollback,
    shown: World,
    remotes: Vec<Remote>,
    rng: Rng,
    held: u16,
    effects: usize,
    worst: u32,
    stalls: u32,
    moved: u32,
}

impl Machine {
    fn new(seat: usize, link: FakeLink, def: &RoomDef, peers: usize) -> Machine {
        Machine {
            seat,
            link,
            roll: Rollback::new(1, def, &[]),
            shown: World::new(def),
            remotes: vec![Remote::default(); peers],
            rng: Rng(seat as u64 * 77 + 5),
            held: 0,
            effects: 0,
            worst: 0,
            stalls: 0,
            moved: 0,
        }
    }

    fn frame(&mut self) {
        let host = self.seat == 0;
        for e in self.link.poll() {
            let LinkEvent::Data(from, bytes) = e else { continue };
            let p: Packet = postcard::from_bytes(&bytes).unwrap();
            // Guest `n` sits in seat `n + 1`.
            let ok = if host {
                self.roll.receive(&p, &mut self.remotes[from as usize], |c| c == from as usize + 1)
            } else {
                let me = self.seat;
                self.roll.receive(&p, &mut self.remotes[HOST as usize], |c| c != me)
            };
            assert!(ok, "seat {} drifted", self.seat);
        }
        self.roll.reconcile(&mut self.shown);
        let steps = if host { 1 } else { self.remotes[0].pace(1) };
        for _ in 0..steps {
            if self.rng.below(12) == 0 {
                self.held = (self.rng.next_u32() & self.rng.next_u32()) as u16 & 0x3ff;
            }
            self.roll.write(self.seat, self.held);
            if host {
                self.roll.write(MAP, pack_map([Some(0), Some(1), Some(2), Some(3)]));
            }
            if self.roll.advance(&mut self.shown) {
                self.moved += 1;
                self.effects += self.shown.events.len();
            } else {
                self.stalls += 1;
            }
        }
        self.worst = self.worst.max(self.roll.tick() - self.roll.confirmed().tick);
        for (i, r) in self.remotes.iter().enumerate() {
            let p = if host {
                self.roll.packet(r, 0..CHANNELS, Some(i + 1))
            } else {
                self.roll.packet(r, self.seat..self.seat + 1, None)
            };
            self.link.send(i as u32, Lane::Fast, postcard::to_allocvec(&p).unwrap());
        }
    }
}

fn play(def: &RoomDef, weathers: [Weather; 3], ticks: u32) -> Vec<Machine> {
    let net = FakeNet::new(9);
    let mut all = vec![Machine::new(0, net.host(), def, 3)];
    for (i, w) in weathers.into_iter().enumerate() {
        all.push(Machine::new(i + 1, net.join(w), def, 1));
    }
    for t in 0..ticks {
        net.pass(if t % 3 == 0 { 16 } else { 17 });
        for m in &mut all {
            m.frame();
        }
    }
    // Everyone agrees with each other, and with a plain local run of the same inputs.
    let upto = all.iter().map(|m| m.roll.confirmed().tick).min().unwrap();
    let last = upto / 120 * 120;
    assert!(last > 0);
    for m in &all {
        assert_eq!(m.roll.hash_at(last), all[0].roll.hash_at(last), "seat {}", m.seat);
    }
    let mut plain = Rollback::new(1, def, &all[0].roll.history());
    let mut shown = World::new(def);
    plain.catch_up(&mut shown, last);
    assert_eq!(Some(shown.hash()), all[1].roll.hash_at(last), "a late joiner sees the same room");
    for m in &all {
        println!(
            "seat {}: agreed {}, {} rollbacks, {} replayed, worst guess {} ticks, {} stalls, {} moved",
            m.seat,
            m.roll.confirmed().tick,
            m.roll.rollbacks,
            m.roll.replayed,
            m.worst,
            m.stalls,
            m.moved
        );
    }
    all
}

/// How many effects really happened.
fn truth(m: &Machine, def: &RoomDef) -> usize {
    let mut w = World::new(def);
    (0..m.roll.confirmed().tick)
        .map(|t| {
            let input: TickInput = std::array::from_fn(|h| Some(Buttons(m.roll.value(h, t))));
            w.step(&input);
            w.events.len()
        })
        .sum()
}

fn room() -> RoomDef {
    whey_sim::load_room(&whey_sim::assets_dir(), "05_rerack").unwrap()
}

#[test]
fn four_players_agree_at_100ms() {
    let def = room();
    let far = Weather { latency: 50, jitter: 15, loss: 3 };
    let near = Weather { latency: 15, jitter: 5, loss: 0 };
    let all = play(&def, [far, far, near], 3000);
    let real = truth(&all[1], &def);
    for m in &all {
        assert_eq!(m.stalls, 0, "seat {} had to wait", m.seat);
        assert!(m.moved > 2980, "seat {} only ran {} ticks", m.seat, m.moved);
        assert!(m.roll.confirmed().tick > 2960);
        // Effects are shown once each, give or take a few wrong guesses.
        println!("seat {}: {} effects shown, {real} real", m.seat, m.effects);
        assert!(m.effects + 40 >= real && m.effects < real * 5 / 4 + 20);
    }
}

#[test]
fn everyone_still_agrees_on_an_awful_connection() {
    let awful = Weather { latency: 160, jitter: 120, loss: 20 };
    play(&room(), [awful, Weather::default(), awful], 2000);
}
