# Handoff: unfinished work

Updated December 30, 2026. Start here, then read [`GDD.md`](GDD.md) for the
design, [`PUZZLES.md`](PUZZLES.md) for every room, and the [README](../README.md) for how to
build, test and add rooms.

## Where things stand

- **Playable:** all 36 rooms, from Check-In through MIL. Each room
  has a scripted solution, a pinned replay and tests.
- **Online play** with room codes is built, for up to four players. Everyone in the party needs
  the same build. Protocol 2 shares the host’s earned Silver count.
- **Also done:** music, synthesized voices, menus, saves, options, story scenes, credits and
  object barks.
- **Branches:** work on `main`. The old prototype branch predates Bouldering.
- **Release:** the owner requested a commit and push only. Leave the tag and release for later.

## What to do next

### 1. Prove online play between real homes (top priority)

The game's first session with its intended players, over Parsec, went well, but Parsec was a poor
fit: the controls were confusing, only one hero's keys were shown, and guests got no sound. Online
play was built to fix that, for US players about 100 ms apart. It has **not** been played by them.

- Tested: simulated ~100 ms networks with jitter and 3% loss, and real internet runs with every
  copy on one Mac, both direct and through the public relays. A four-player simulation clears
  Bouldering and MIL over the simulated network, including the final Silver trade.
- Not tested: two different homes and routers, or how it feels to real people.
- First step: a two-person trial. If a connection fails, isolate it from the game with
  `cargo run -p whey_net --example probe -- host` and `-- join CODE`.
- Two tests need the internet and are skipped by default:
  `cargo test -p golds_gains -- --ignored`.

Known limits:

- A guest who stops responding and blocks play or holds a menu open gets about 3 seconds to
  recover before the host frees their hero. The transport timeout is still 8 seconds. Check
  **Pause → Room Code** for direct vs. relay and the round-trip time of each local link.
- The public iroh relays are free and shared, with no uptime promise. They throttled us when
  inputs were sent at uncapped frame rates. Keep the cap: once per tick, or 30 a second relayed.
- A room code is an invitation, not a password. Anyone who has it can join, or pose as the host.

### 2. Publish a release with online play when requested

The only release, `v0.1.0`, predates online play. Players need identical builds, because
mismatched copies refuse to connect.

- There is no release workflow. CI uploads the three packages as artifacts, and `v0.1.0` was made
  by attaching those by hand with `gh release create`.
- `gh run download` fails on the macOS and Linux tarballs because they are uploaded unzipped.
  Fetch them with `gh api repos/OWNER/REPO/actions/artifacts/ID/zip > file.tar.gz`.
- The release tag is `v0.1.0` but `Cargo.toml` says `0.3.0`. Pick one numbering scheme first.
- The builds are unsigned, so Windows SmartScreen and macOS Gatekeeper warn players.

### 3. Revisit other feedback later

The owner expects online play to address most of the first playtest's issues and will revisit
the rest after trying it.

### 4. Campaign playtest

All rooms in §§8–11 of `PUZZLES.md` are playable. The room files, solution scripts and pinned
replays share a key. Start at `--room 22` for the second half or use `--room 36 --watch` for
the finale. Use a save slot to test the ending and credits. A save needs Silver from rooms
16, 27, 30 and 35 to enter MIL. Practice rooms assume the preceding rewards.

- `crates/whey_sim/src/challenge.rs` dispatches to `cardio.rs`, `studio.rs` and
  `storeroom.rs`. Keep them in the fingerprinted source directory. The view draws the room
  readouts from the same state. When moving a puzzle, check the tile coordinates in both.
- `cargo test -p whey_sim --test campaign` covers each solution with each hero removed,
  the snake and Step Class solvers, recovery, Telefart and the Gold trade.
- Human playtest priorities are clarity of the snake clues, the timing of the two Hydra rows,
  the throw through the server vent and the frozen Hammer strike. In co-op, Uruk's player
  keeps holding Pitch while Felyna uses gas. In solo, switching away holds it for you.

### 5. Smaller items

- **Credits:** the other three players appear as "URUK'S PLAYER", "FELYNA'S PLAYER" and "OTTO'S
  PLAYER" in `assets/scenes.ron`. Ask the owner for names, and whether they're fine being named in
  a public repo.
- **Andead's grunts:** the owner plans to record them. WAVs go in `assets/voices/andead/`; the
  README explains the names.
- **Dependabot PRs:** [#1](https://github.com/andrewmacheret/golds-gains/pull/1) (ron 0.12),
  [#2](https://github.com/andrewmacheret/golds-gains/pull/2) (actions/checkout 7) and
  [#3](https://github.com/andrewmacheret/golds-gains/pull/3) (tokio 1.55) pass CI but haven't been
  reviewed.
- **Polish not started:** a hero animation pass, a colorblind audit, and a full bug-hunting
  playthrough of all 36 rooms.
- **Slow CI:** runs since online play was added have taken about 37 to 54 minutes.

## Owner's rules for the game

- Every puzzle involves all four heroes and has one intended solution. An alternative is fine only
  if it's just as complex.
- Puzzles are hard to work out but need little dexterity. Avoid failures that force a restart.
- Downed heroes don't revive on their own; that would make Swoll Aura pointless.
- Keep text short. Characters comment only on things they can see and haven't finished with, and
  on a power-up only after picking one up themselves. In a crowd of one enemy type, one speaks.
- Commits have no Copilot co-author trailer.
- Never install software on the owner's machine. Ask, or use what's there.

## Things that will bite you

- **Keep `whey_sim` deterministic.** Replays and online play both rely on identical inputs giving
  identical worlds: integer math only, and no clocks, unseeded randomness or hash-map ordering.
- **State outside `World` matters online too.** Menus, title cards, swaps and room changes must
  agree on every copy. That code is in `crates/golds_gains/src/game/online.rs`.
- **Adding a field to `World` changes its hash.** Re-record with `UPDATE_REPLAYS=1` (see the
  README), and check that the solution scripts still make sense.
- **In `PUZZLES.md`, later notes win.** §14 is a running log, so older entries can be superseded
  by the playtest fixes at the end. If the docs and code disagree, trust the code and its tests.
- **The original campaign notes aren't in this repo.** The owner has them. Ask if a story detail
  isn't in the GDD.
