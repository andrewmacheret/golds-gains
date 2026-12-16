# Golds Gains: Whey Out

A cute, pixely, 1–4 player couch co-op puzzle platformer in Rust. Four mismatched gym-bro
adventurers (an athlete with a supplement habit, a dim undead strongman, a gassy shape-shifter
and a fragile spreadsheet sorcerer) combine their abilities, and their flaws, to escape a
dungeon gym. Think *Lost Vikings* or *Trine*: the puzzles are hard and clever, but the controls
ask for very little dexterity.

**Status: Stage 3 prototype.** This is a playable vertical slice with four rooms. See
[`docs/GDD.md`](docs/GDD.md) for the full design.

## Setup

You need **Rust stable 1.97 or newer** from [rustup](https://rustup.rs). The game uses
[Bevy](https://bevyengine.org) 0.20.1, which Cargo downloads on the first build.

- **macOS:** install the Xcode command line tools (`xcode-select --install`), then rustup:
  `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`
- **Windows:** install the "Desktop development with C++" workload from the
  [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/),
  then run [`rustup-init.exe`](https://rustup.rs).
- **Linux / Steam Deck:** install rustup, then the audio, gamepad and windowing headers. On Debian or
  Ubuntu that's `sudo apt install pkg-config libasound2-dev libudev-dev libwayland-dev libxkbcommon-dev`.

## Run

```sh
git clone https://github.com/andrewmacheret/golds-gains
cd golds-gains
cargo run --release
```

The first build takes a few minutes; later builds are fast. Useful flags:

```sh
cargo run --release -- --room 3          # jump straight to a room (number or name)
cargo run --release -- --room 3 --watch  # watch the room's solution play itself
cargo run --release -- --help            # every flag
```

## Players and controls

**Joining.** The title screen is a lobby. Each player presses **Jump** on their own keyboard
half or gamepad to join, and appears in the list with their hero. **Attack** leaves, **Left /
Right** picks a hero, **Up / Down** picks the starting room, and **Interact** opens help. Press
**Jump** again (or Enter) to start. Nothing else joins, so a stray key can't add a player.

**Playing alone** is fully supported: join once and you control all four heroes, pressing
**Swap** to switch between them. With two or three players, Swap moves you to the next free
hero. Heroes nobody controls stay put, except Andead, who lumbers after Uruk. All four must
reach the exit.

| | Keyboard A | Keyboard B | Gamepad |
|---|---|---|---|
| Move / aim | WASD | Arrows | Stick / D-pad |
| Jump (join, OK) | Space | K | A |
| Grab, throw, use | E | L | B |
| Attack (leave) | Q | J | X |
| Ability 1 / 2 / 3 | 1 / 2 / 3 | U / I / O | Y / LT / RT |
| Swap hero | Tab | P | LB / RB |
| Menu and help | Esc | Esc | Start |
| Reset room (hold) | Backspace | Backspace | Select |

**Menu.** Esc or Start pauses: **Resume**, **Help & Controls**, **Show hint**, **Restart
room**, **Skip room**, **Players** (join, drop out or change hero mid-game), **Return to
title** and **Quit game**.

**Help.** The help screen has a controls page plus one page per hero listing every ability with
its button (for the reader's own device), its pip cost and what it does. Page with Left /
Right. The game remembers the last page you looked at in a small settings file:
`~/Library/Application Support/golds-gains/settings.ron` on macOS, `%APPDATA%\golds-gains` on
Windows, `~/.config/golds-gains` on Linux.

Other keys: **F10** watches the room's solution, **F9** records your attempt to
`recordings/`, **PageUp / PageDown** change room, and **Cmd+Q** quits.

### The heroes

Every hero holds one unit of a special resource, shown as a single pip on their card at the top
of the screen. A special move uses it; walking, jumping, grabbing and basic attacks are free.
Refills never run out: protein stations, snacks, coffee, outlets and food stay put, so a hero who
has used their move walks back to a refill and goes again. Running out never forces a restart.

| Hero | Resource | Spent by | Refilled by |
|---|---|---|---|
| Uruk | Swoll | Swoll Aura (only if it heals someone), Command | Protein stations |
| Andead | Rage | SMASH, a full-power (3) Heave throw | Devouring food or a defeated enemy (also +2 hearts); the meal stays |
| Felyna | Gas | Butt Thruster, Thunderous Belch, Fartflame, Sleeping Gas | Snacks and beans |
| Otto | Battery | Protect Sheet, Freeze Panes, Clippy | Coffee (even carried or thrown to him) or a wall outlet |

When carrying something, Up and Down set the throw power, and an arc shows where it will land.

- **Uruk**, the athlete: high jump, climbs holds (Up).
  - Grab: picks up and throws allies and light objects (Spot Me!). Throwing during a jump
    releases at the apex.
  - Attack: chalk.
  - 1: Swoll Aura heals and revives nearby friends.
  - 2: commands Andead (stop a charge, come here, or heel).
  - *Flaw:* protein shakes give 3 big jumps, then the crash.
- **Andead**, the strongman: heaves heavy things, enemies and allies.
  - Attack: SMASH hits enemies and levers and breaks cracked walls.
  - 1: Back Day. He braces so others can stand on him, and a jump off his back launches
    them high.
  - 2: Devour food or a defeated enemy.
  - *Flaw:* he charges any awake enemy he can see, and only Uruk can call him off.
- **Felyna**, the gassy shape-shifter:
  - Jump in mid-air: Butt Thruster.
  - Attack: Thunderous Belch, which pushes things and stuns rats.
  - 1: Fartflame burns webs. 2: Sleeping Gas.
  - 3: shift elf, then panther, then armadillo (throwable, fits through mouseholes), then
    back to elf.
  - Grab as an elf: sends Jimothy the raccoon through vents (3 calls him back).
  - *Flaw:* changing back to elf always toots, and the noise wakes nearby sleepers.
- **Otto**, the spreadsheet sorcerer: 2 hearts.
  - Attack: Apply Slicer.
  - Hold 1 (Protect Sheet) or hold 2 (Freeze Panes): aim with Left/Right, release to cast.
    Unfreezing is free.
  - 3: Clippy, a remote hand that grabs and carries things.
  - While Otto is in play, Show Formulas labels every weight and door requirement.
  - *Flaw:* he flees from nearby awake enemies.

## The prototype's rooms

1. **DOD's Workshop**: a tutorial covering every hero's basics.
2. **Always Rerack Your Weights**: put exactly the right weight on the scale.
3. **Fastball Special**: Back Day, an apex throw, an armadillo and a Protect Sheet, against an
   archer.
4. **Mirror, Mirror**: Andead hates what he sees.

Each room has one sign, and it's only there for flavor. Stuck? Open the menu for hints, or press
F10 to watch the solution. Both are opt-in.

## Development

```sh
cargo test --workspace                              # unit tests + every room's solution replay
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all
cargo run --features dev                            # dynamic linking for quick rebuilds
```

The workspace has five crates:

- **`whey_sim`**: the whole game rules. It is pure, deterministic Rust using integer
  fixed-point math at 60 Hz, with no engine.
- **`whey_art`**: compiles the palette-indexed text sprites in `assets/sprites/` into atlases.
- **`whey_sfx`**: procedural sound effects, including the fart and belch synth.
- **`whey_view`**: draws the 640×360 frame on the CPU.
- **`golds_gains`**: a thin [Bevy](https://bevyengine.org) shell for the window, input, audio
  and scaling.

Rooms are text: an ASCII tile grid plus an entity list in `assets/rooms/*.ron`. Saving a room or
sprite file while the game runs reloads it. Each room has a walkthrough script in
`assets/solutions/<room>.script`. Tests replay it and compare it with the pinned
`<room>.replay` inputs and state hashes. They also check that the obvious wrong answers fail.
After an intended rules change, regenerate the pinned replays:

```sh
UPDATE_REPLAYS=1 cargo test -p whey_sim --test solutions
```

To inspect a room headlessly (it prints state and writes PNGs to `screenshots/`):

```sh
cargo run -p whey_view --example snapshot -- 03_fastball 03_fastball 0 600 end
```

## License

[MIT](LICENSE.md)
