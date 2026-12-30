use whey_net::fake::{FakeNet, Weather};

use super::*;

/// About 100ms there and back, with some jitter and loss.
const FAR: Weather = Weather { latency: 50, jitter: 15, loss: 3 };

/// A host and some friends over a bad connection, one game each.
struct Party {
    net: FakeNet,
    games: Vec<Game>,
    held: Vec<Buttons>,
    ms: u32,
}

fn new_game() -> Game {
    let assets = whey_sim::assets_dir();
    let mut g = Game::new(&assets, Art::load(&assets).expect("art"), Some("1")).expect("game");
    g.record_dir = std::env::current_exe().unwrap().with_file_name("gg-test-recordings");
    g
}

impl Party {
    fn new(guests: usize) -> Party {
        let mut p = Party { net: FakeNet::new(7), games: vec![new_game()], held: vec![Buttons::NONE], ms: 0 };
        let net = p.net.clone();
        p.games[0].host_with("TEST".into(), Box::new(move || Box::new(net.host())));
        for _ in 0..guests {
            p.add();
            p.run(60);
        }
        p
    }

    fn add(&mut self) {
        let mut g = new_game();
        let net = self.net.clone();
        g.join_with("TEST".into(), Box::new(move || Box::new(net.join(FAR))));
        self.games.push(g);
        self.held.push(Buttons::NONE);
    }

    /// One frame everywhere, with `who` doing `st` on top of what's held.
    fn frame(&mut self, who: usize, st: DeviceState) {
        self.ms += 1;
        self.net.pass(if self.ms.is_multiple_of(3) { 16 } else { 17 });
        for (i, g) in self.games.iter_mut().enumerate() {
            let mut st = if i == who { st } else { DeviceState::default() };
            st.held = st.held.with(self.held[i]);
            g.frame(&FrameInput { devices: vec![(Device::KeysA, st)], ..Default::default() }, 1);
        }
    }

    fn run(&mut self, frames: u32) {
        for _ in 0..frames {
            self.frame(0, DeviceState::default());
        }
    }

    fn tap(&mut self, who: usize, b: Buttons) {
        self.frame(who, DeviceState { held: b, pressed: b, any_pressed: true, ..Default::default() });
        self.run(20);
    }

    fn key(&mut self, who: usize, st: DeviceState) {
        self.frame(who, st);
        self.run(20);
    }

    /// From the lobby through the card and into the room.
    fn start(&mut self) {
        self.tap(0, Buttons::JUMP);
        self.reach_play();
    }

    /// Get through scenes and cards, a guest doing the pressing.
    fn reach_play(&mut self) {
        for _ in 0..200 {
            if self.games.iter().all(|g| g.screen == Screen::Play) {
                return;
            }
            self.tap(1.min(self.games.len() - 1), Buttons::JUMP);
        }
        panic!("never started: {:?}", self.screens());
    }

    fn screens(&self) -> Vec<Screen> {
        self.games.iter().map(|g| g.screen).collect()
    }

    fn roll(&self, i: usize) -> &Rollback {
        self.games[i].online.as_ref().expect("online").roll.as_ref().expect("round")
    }

    /// Everyone lived through exactly the same inputs, and is playing the same room.
    fn assert_agree(&mut self) {
        self.held.fill(Buttons::NONE);
        self.run(60);
        let host = self.roll(0);
        for i in 1..self.games.len() {
            let r = self.roll(i);
            assert_eq!(r.round, host.round, "round of {i}");
            assert_eq!(self.games[i].def.key, self.games[0].def.key);
            assert_eq!(self.games[i].seats(), self.games[0].seats());
            let to = r.confirmed().tick.min(host.confirmed().tick);
            assert!(host.tick().abs_diff(r.tick()) < 20, "{} vs {}", host.tick(), r.tick());
            let same = (0..to).all(|t| (0..CHANNELS).all(|c| r.value(c, t) == host.value(c, t)));
            assert!(same, "player {i} saw different inputs");
            let t = to / 120 * 120;
            assert_eq!(r.hash_at(t), host.hash_at(t), "player {i} drifted by {t}");
        }
    }

    fn x(&self, on: usize, hero: usize) -> i32 {
        self.games[on].world.bodies[hero].x
    }
}

fn swap(dir: i8) -> DeviceState {
    DeviceState { swap: dir, any_pressed: true, ..Default::default() }
}

fn pause() -> DeviceState {
    DeviceState { start: true, any_pressed: true, ..Default::default() }
}

fn choose(p: &mut Party, who: usize, item: PauseItem) {
    p.key(who, pause());
    let Some(Screen::Pause { sel, .. }) = p.games[who].online.as_ref().and_then(|o| o.overlay) else {
        panic!("no menu");
    };
    let want = PAUSE_ITEMS.iter().position(|&i| i == item).unwrap();
    for _ in 0..(want + PAUSE_ITEMS.len() - sel) % PAUSE_ITEMS.len() {
        p.tap(who, Buttons::DOWN);
    }
    p.tap(who, Buttons::JUMP);
}

#[test]
fn two_players_far_apart_play_one_room() {
    let mut p = Party::new(1);
    assert_eq!(p.games[1].screen, Screen::TITLE, "in the lobby together");
    assert_eq!(p.games[1].seats(), p.games[0].seats());
    p.start();
    let (h, g) = (p.games[0].own_hero().unwrap(), p.games[1].own_hero().unwrap());
    assert_ne!(h, g);
    let before = (p.x(0, h), p.x(0, g));
    p.held = vec![Buttons::RIGHT, Buttons::RIGHT];
    p.run(3);
    assert!(p.x(1, g) > before.1, "your own hero answers within three frames");
    p.run(20);
    p.assert_agree();
    assert!(p.x(0, h) > before.0 && p.x(0, g) > before.1, "both moved on the host");
    assert_eq!((p.x(0, h), p.x(0, g)), (p.x(1, h), p.x(1, g)));
}

/// Another guest is two trips away, so their jumps are the worst guesses there are; they
/// shouldn't teleport.
#[test]
fn corrections_slide_instead_of_jumping() {
    let mut p = Party::new(2);
    p.start();
    let g = p.games[2].own_hero().unwrap();
    let (mut real, mut drawn) = (0, 0);
    let mut at = (p.games[1].world.bodies[g].y, p.games[1].world.bodies[g].y);
    for n in 0..240 {
        p.held[2] = if n % 60 < 20 { Buttons::JUMP } else { Buttons::NONE };
        let b = if n % 60 == 0 { Buttons::JUMP } else { Buttons::NONE };
        p.frame(2, DeviceState { pressed: b, ..Default::default() });
        let now = (p.games[1].world.bodies[g].y, p.games[1].drawn().bodies[g].y);
        (real, drawn) = (real.max((now.0 - at.0).abs()), drawn.max((now.1 - at.1).abs()));
        at = now;
    }
    println!("biggest move in a frame: {real} for real, {drawn} drawn");
    assert!(real > drawn * 3 / 2, "{real} vs {drawn}");
    p.assert_agree();
    assert!(matches!(p.games[1].drawn(), Cow::Borrowed(_)), "settled");
}

#[test]
fn a_menu_holds_the_room_and_closes_again() {
    let mut p = Party::new(1);
    p.start();
    p.key(1, pause());
    assert!(matches!(p.games[1].showing(), Screen::Pause { .. }));
    assert_eq!(p.games[0].showing(), Screen::Play);
    assert!(p.games[0].online_status().is_some_and(|s| s.contains("PLAYER 2")));
    let at = p.roll(0).tick();
    p.run(60);
    assert_eq!(p.roll(0).tick(), at, "nobody plays on");
    p.key(1, pause());
    p.run(60);
    assert!(p.roll(0).tick() > at + 30);
    p.assert_agree();
}

#[test]
fn room_code_shows_only_local_links_and_leaves_seats_alone() {
    let mut p = Party::new(2);
    let path = Some((100, true));
    assert_eq!(p.games[0].online.as_ref().unwrap().paths(), [None, path, path, None]);
    assert_eq!(p.games[2].online.as_ref().unwrap().paths(), [path, None, None, None]);
    p.start();
    let seats = p.games[0].seats();
    choose(&mut p, 2, PauseItem::Players);
    assert!(matches!(p.games[2].showing(), Screen::Pause { view: PauseView::Players, .. }));
    if let Some(dir) = std::env::var_os("GG_SHOTS") {
        let mut c = Canvas::new(whey_view::W, whey_view::H);
        p.games[2].draw(&mut c);
        c.save_png(&PathBuf::from(dir).join("online_players.png")).unwrap();
    }
    let at = p.roll(0).tick();
    p.tap(2, Buttons::RIGHT);
    p.tap(2, Buttons::ATTACK);
    p.run(SILENT_TICKS);
    assert_eq!(p.roll(0).tick(), at);
    assert_eq!(p.games[2].seats(), seats);
    p.key(2, pause());
    assert!(matches!(p.games[2].showing(), Screen::Pause { view: PauseView::Menu, .. }));
    p.key(2, pause());
    p.assert_agree();
    assert!(p.roll(0).tick() > at);
}

#[test]
fn a_frozen_guest_cannot_hold_the_room_forever() {
    for paused in [false, true] {
        let mut p = Party::new(2);
        p.start();
        if paused {
            p.key(2, pause());
        }
        // Stop running their game but leave the link up. The other guest is still playing.
        let frozen = p.games.pop().unwrap();
        let hero = frozen.own_hero();
        p.run(90);
        assert_eq!(p.games[0].seats()[2], hero, "allow a short hiccup");
        let at = p.roll(0).tick();
        p.run(SILENT_TICKS);
        assert_eq!(p.games[0].seats()[2], None);
        assert!(p.roll(0).tick() > at + 30, "room resumed");
        p.assert_agree();
        p.games.push(frozen);
        p.run(200);
        assert_eq!(p.games[2].own_hero(), hero);
        p.assert_agree();
    }
}

#[test]
fn four_players_swap_restart_and_change_rooms() {
    let mut p = Party::new(3);
    assert!(p.games.iter().all(|g| g.seats().iter().all(|s| s.is_some())), "a full house");
    p.start();
    p.held = vec![Buttons::RIGHT, Buttons::LEFT, Buttons::JUMP, Buttons::RIGHT];
    p.run(90);
    if let Some(dir) = std::env::var_os("GG_SHOTS") {
        let mut c = Canvas::new(whey_view::W, whey_view::H);
        p.games[2].draw(&mut c);
        c.save_png(&PathBuf::from(dir).join("online_play.png")).unwrap();
    }
    p.assert_agree();

    // A guest restarts the room for everyone.
    let round = p.roll(0).round;
    choose(&mut p, 2, PauseItem::Restart);
    assert_eq!(p.roll(0).round, round + 1);
    p.assert_agree();

    // And another skips it.
    let room = p.games[0].room_idx;
    choose(&mut p, 3, PauseItem::Skip);
    p.run(30);
    assert_ne!(p.games[0].room_idx, room);
    p.reach_play();
    p.assert_agree();

    // One leaves: their hero can be swapped to, and they can come straight back.
    let gone = p.games[3].own_hero().unwrap();
    choose(&mut p, 3, PauseItem::Title);
    assert!(p.games[3].online.is_none());
    p.games.pop();
    p.held.pop();
    p.run(30);
    assert!(p.games.iter().all(|g| g.seats()[3].is_none()));
    p.key(1, swap(1));
    assert_eq!(p.games[0].seats()[1], Some(gone));
    p.assert_agree();
    p.add();
    p.run(150);
    assert_eq!(p.games[3].screen, Screen::Play, "back in the middle of the room");
    let g = p.games[3].own_hero().unwrap();
    let x = p.x(0, g);
    p.held[3] = Buttons::RIGHT;
    p.run(40);
    p.held[3] = Buttons::LEFT;
    let moved = p.x(0, g) != x;
    p.assert_agree();
    assert!(moved, "and in control");
}

#[test]
fn a_dropped_player_gets_their_hero_back() {
    let mut p = Party::new(2);
    p.start();
    let hero = p.games[2].own_hero();
    p.held = vec![Buttons::RIGHT; 3];
    p.run(40);
    p.net.cut(1);
    p.run(6);
    assert_eq!(p.games[0].seats()[2], None);
    p.run(200);
    assert_eq!(p.games[2].screen, Screen::Play, "rejoined by itself");
    assert_eq!(p.games[2].own_hero(), hero);
    p.assert_agree();
}

#[test]
fn the_host_closing_up_sends_everyone_home() {
    let mut p = Party::new(1);
    p.start();
    choose(&mut p, 0, PauseItem::Title);
    p.run(60);
    assert!(p.games.iter().all(|g| g.online.is_none() && matches!(g.screen, Screen::Menu { .. })), "{:?}", p.screens());
    assert!(p.games[1].toast.is_some(), "and says why");
}

#[test]
fn a_drifted_guest_is_put_right() {
    let mut p = Party::new(1);
    p.start();
    // Break the guest's copy behind its back.
    let g = &mut p.games[1];
    let wrong = RoomDef::load(&g.rooms[3]).unwrap();
    let roll = &mut g.online.as_mut().unwrap().roll;
    let old = roll.take().unwrap();
    *roll = Some(Rollback::new(old.round, &wrong, &old.history()));
    p.held = vec![Buttons::RIGHT; 2];
    p.run(400);
    p.assert_agree();
    assert_eq!(
        p.games[0].world.bodies[..4].iter().map(|b| b.x).collect::<Vec<_>>(),
        p.games[1].world.bodies[..4].iter().map(|b| b.x).collect::<Vec<_>>()
    );
}

/// Four players who can only reach each other through the public relays, in real time.
#[test]
#[ignore = "needs the internet"]
fn four_players_through_a_relay() {
    let code = Code::random();
    let mut games: Vec<Game> = (0..4).map(|_| new_game()).collect();
    for (i, g) in games.iter_mut().enumerate() {
        let c = code.clone();
        let dial: Dial = Box::new(move || Box::new(IrohLink::relay_only(&c, i == 0)));
        if i == 0 { g.host_with(code.to_string(), dial) } else { g.join_with(code.to_string(), dial) }
    }
    let began = std::time::Instant::now();
    let mut next = began;
    let (mut playing, mut stalls, mut worst) = (0u32, 0, 0);
    while playing < 1800 {
        let n = (began.elapsed().as_millis() / 16) as u32;
        let ready = games[0].seats().iter().all(|s| s.is_some());
        let play = games.iter().all(|g| g.screen == Screen::Play);
        for (i, g) in games.iter_mut().enumerate() {
            let mut st = DeviceState::default();
            if play {
                st.held = if (n / 40 + i as u32).is_multiple_of(2) { Buttons::RIGHT } else { Buttons::LEFT };
            } else if ready && n.is_multiple_of(20) {
                st = DeviceState { held: Buttons::JUMP, pressed: Buttons::JUMP, any_pressed: true, ..st };
            }
            g.frame(&FrameInput { devices: vec![(Device::KeysA, st)], ..Default::default() }, 1);
            if play {
                let o = g.online.as_ref().unwrap();
                stalls += (o.waiting > 0) as u32;
                let r = o.roll.as_ref().unwrap();
                worst = worst.max(r.tick() - r.confirmed().tick);
            }
        }
        playing += play as u32;
        assert!(began.elapsed().as_secs() < 120, "too slow");
        next += std::time::Duration::from_micros(16_667);
        std::thread::sleep(next.saturating_duration_since(std::time::Instant::now()));
    }
    println!("30s of play: {stalls} stalled frames, at worst {worst} ticks of guessing");
    let roll = |i: usize| games[i].online.as_ref().unwrap().roll.as_ref().unwrap();
    let t = (0..4).map(|i| roll(i).confirmed().tick).min().unwrap() / 120 * 120;
    assert!((1..4).all(|i| roll(i).hash_at(t) == roll(0).hash_at(t)));
}

/// Needs the internet: `cargo test -p golds_gains over_the_real_network -- --ignored`
#[test]
#[ignore = "needs the internet"]
fn over_the_real_network() {
    fn frames(games: &mut [Game; 2], n: u32, held: Buttons, pressed: Buttons) {
        for _ in 0..n {
            for g in games.iter_mut() {
                let st = DeviceState { held, pressed, any_pressed: !pressed.is_empty(), ..Default::default() };
                g.frame(&FrameInput { devices: vec![(Device::KeysA, st)], ..Default::default() }, 1);
            }
            std::thread::sleep(std::time::Duration::from_millis(16));
        }
    }
    let mut games = [new_game(), new_game()];
    games[0].host_online();
    let code = games[0].online_code().to_string();
    assert!(games[1].join_online(&code));
    let began = std::time::Instant::now();
    while games[1].screen != Screen::TITLE {
        frames(&mut games, 1, Buttons::NONE, Buttons::NONE);
        assert!(began.elapsed().as_secs() < 60, "never got in");
    }
    println!("in the lobby after {:?}", began.elapsed());
    while !games.iter().all(|g| g.screen == Screen::Play) {
        frames(&mut games, 1, Buttons::JUMP, Buttons::JUMP);
        frames(&mut games, 20, Buttons::NONE, Buttons::NONE);
        assert!(began.elapsed().as_secs() < 90, "never started");
    }
    frames(&mut games, 120, Buttons::RIGHT, Buttons::NONE);
    frames(&mut games, 120, Buttons::NONE, Buttons::NONE);
    let at = |g: &Game| g.online.as_ref().unwrap().roll.as_ref().unwrap().hash_at(120);
    assert!(at(&games[0]).is_some());
    assert_eq!(at(&games[0]), at(&games[1]));

    // Quit without a word, start again and use the same code.
    games[1] = new_game();
    let gone = std::time::Instant::now();
    while games[0].seats()[1].is_some() {
        frames(&mut games, 1, Buttons::NONE, Buttons::NONE);
        assert!(gone.elapsed().as_secs() < 20, "never noticed");
    }
    println!("noticed they'd gone after {:?}", gone.elapsed());
    let back = std::time::Instant::now();
    assert!(games[1].join_online(&code));
    while games[1].screen != Screen::Play {
        frames(&mut games, 1, Buttons::NONE, Buttons::NONE);
        assert!(back.elapsed().as_secs() < 60, "never got back in");
    }
    println!("back in the room after {:?}", back.elapsed());
    frames(&mut games, 300, Buttons::LEFT, Buttons::NONE);
    let roll = |i: usize| games[i].online.as_ref().unwrap().roll.as_ref().unwrap();
    let t = roll(0).confirmed().tick.min(roll(1).confirmed().tick) / 120 * 120;
    assert_eq!(roll(0).hash_at(t), roll(1).hash_at(t));

    // The host vanishing ends it for everyone.
    let host = std::mem::replace(&mut games[0], new_game());
    drop(host);
    let gone = std::time::Instant::now();
    while games[1].online.is_some() {
        frames(&mut games, 1, Buttons::NONE, Buttons::NONE);
        assert!(gone.elapsed().as_secs() < 90, "waited forever");
    }
    println!("gave up on the host after {:?}: {:?}", gone.elapsed(), games[1].toast);
}

#[test]
fn a_different_version_is_turned_away() {
    let net = FakeNet::new(1);
    let mut p = Party { net: net.clone(), games: vec![new_game()], held: vec![Buttons::NONE], ms: 0 };
    p.games[0].host_with("TEST".into(), Box::new(move || Box::new(net.host())));
    let mut old = p.net.join(FAR);
    let mut said = None;
    for _ in 0..60 {
        p.run(1);
        for e in old.poll() {
            match e {
                LinkEvent::Joined(_) => {
                    let hello =
                        Msg::Hello { protocol: PROTOCOL + 1, version: "0.0.1".into(), fingerprint: 0, token: 1 };
                    old.send(HOST, Lane::Sure, postcard::to_allocvec(&hello).unwrap());
                }
                LinkEvent::Data(_, b) => said = said.or(postcard::from_bytes::<Msg>(&b).ok()),
                _ => {}
            }
        }
    }
    assert!(matches!(said, Some(Msg::Refused(why)) if why.contains("0.0.1")));
    assert_eq!(p.games[0].seats()[1], None);
}

#[test]
fn four_players_clear_bouldering_online() {
    let mut p = Party::new(3);
    assert!(p.games[0].load_room(20));
    p.start();
    p.assert_agree();
    let host = &p.games[0];
    assert_eq!(host.def.key, "21_bouldering");
    // Send each hero's part of the walk-through over their own connection.
    // Brace Andead at spawn so the solo script doesn't have him follow Uruk
    // while his online player is standing still.
    let src = std::fs::read_to_string(host.assets.join("solutions/21_bouldering.script")).unwrap();
    let src = format!("as andead\ntap 1\n{}", src.replace("walk_to 15", "tap 1\nwalk_to 15"));
    clear_with_party(p, &src);
}

#[test]
fn four_players_trade_for_gold_online() {
    let mut p = Party::new(3);
    assert!(p.games[0].load_room(35));
    p.start();
    p.assert_agree();
    let src = std::fs::read_to_string(p.games[0].assets.join("solutions/36_mil.script")).unwrap();
    clear_with_party(p, &src);
}

fn clear_with_party(mut p: Party, src: &str) {
    let host = &p.games[0];
    let (frames, _) = whey_sim::script::compile(&host.def, src).unwrap();
    let seats = host.seats();
    for input in frames {
        for (seat, hero) in seats.iter().enumerate() {
            // Solo Uruk keeps pitching while the player switches to Felyna.
            // In co-op his player keeps holding the pitch button.
            let h = hero.unwrap();
            if h == whey_sim::heroes::URUK && input[h].is_none() && p.held[seat] == Buttons::A3 {
                continue;
            }
            p.held[seat] = input[h].unwrap_or_default();
        }
        p.run(1);
    }
    p.held.fill(Buttons::NONE);
    p.run(90);
    assert!(p.games.iter().all(|g| matches!(g.screen, Screen::Cleared { .. })), "{:?}", p.screens());
}

#[test]
fn the_party_sees_only_the_hosts_earned_silver() {
    let mut party = Party::new(1);
    let host = &mut party.games[0];
    host.slot = Some(0);
    host.progress.clear(&host.rooms, 15, 1);
    host.progress.reach(&host.rooms, 34);
    assert!(host.load_room(34));
    party.start();
    party.assert_agree();
    for g in &party.games {
        assert_eq!(g.hud().banked_silver, Some(1));
    }
}
