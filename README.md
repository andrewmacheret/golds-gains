# Golds Gains: No Whey Out

[![CI](https://github.com/andrewmacheret/golds-gains/actions/workflows/ci.yml/badge.svg)](https://github.com/andrewmacheret/golds-gains/actions/workflows/ci.yml) [![License](https://img.shields.io/badge/license-MIT-lightgray.svg)](https://github.com/andrewmacheret/golds-gains/blob/main/LICENSE.md)

A cute, pixely, 1–4 player co-op puzzle platformer in Rust, for the couch or online. Four mismatched gym-bro
adventurers (an athlete with a supplement habit, a dim undead strongman, a gassy shape-shifter
and a fragile spreadsheet sorcerer) combine their abilities, and their flaws, to escape a
dungeon gym. Think *Lost Vikings* or *Trine*: the puzzles are hard and clever, but the controls
ask for very little dexterity.

**Status:** Play all 36 rooms from Check-In through MIL, on one computer or online with a room code.
[`docs/HANDOFF.md`](docs/HANDOFF.md) lists what's unfinished and what to do next.
See [`docs/GDD.md`](docs/GDD.md) for the full design and [`docs/PUZZLES.md`](docs/PUZZLES.md) for
every room's puzzle.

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
cargo run --release -- --room 36         # jump straight to a room (number or name)
cargo run --release -- --check           # verify the assets and every room's solution, then exit
cargo run --release -- --room 3 --watch  # watch the room's solution play itself
cargo run --release -- --help            # every flag
```

## Players and controls

**Title menu.** The game opens on **Continue**, **New game**, **Load game**, **Host online**,
**Join online**, **Room select**, **Scenes**,
**Options**, **Help & Controls** and **Quit**. Every keyboard layout and gamepad can drive it:
Up / Down choose, **Jump** (or Enter) picks, and **Interact**, Esc or Start goes back. New game
and Load show the three save slots; Continue picks up the slot you played last.

**Joining.** Picking a slot or a room opens the lobby. Each player presses **Jump** on their own
keyboard layout or gamepad to join, and appears in the list with their hero. **Attack** leaves,
**Left / Right** picks a hero, **Up / Down** picks the starting room from the ones the slot has
reached, and **Interact** opens help. Press **Jump** again (or Enter) to start. Nothing else
joins, so a stray key can't add a player. With nobody joined, Esc or Interact returns to the menu.
The device that picks from the menu joins straight away if it used Jump or Start.

**Playing alone** is fully supported: join once and you control all four heroes, pressing
**Swap** to switch between them. With two or three players, Swap moves you to the next free
hero. Heroes nobody controls stay put, except Andead, who lumbers after Uruk. All four must
reach the exit.

| | Keyboard A | Keyboard B | Keyboard C | Keyboard D | Gamepad |
|---|---|---|---|---|---|
| Move / aim | WASD | Arrows | T F G H | `[` up, `;` left, `/` down, `'` right (or numpad 8 4 5 6) | Stick / D-pad |
| Jump (join, OK) | Space | K | M | X | A |
| Grab, throw, use | E | L | `,` | C | B |
| Attack (leave) | Q | J | N | Z | X |
| Ability 1 / 2 / 3 | 1 / 2 / 3 | U / I / O | 7 / 8 / 9 | 4 / 5 / 6 | Y / LT / RT |
| Swap hero | Tab | P | `.` | V | LB / RB |
| Menu and help | Esc | Esc | Esc | Esc | Start |
| Reset room (hold) | Backspace | Backspace | 0 | B | Select |

These are the defaults; **Options → Controls** remaps them (see [Options](#options)).
Keyboards A and B are the two halves of a couch keyboard. **Keyboards C and D** let up to four
people share one keyboard. (Online, everyone has a keyboard to themselves; see
[Playing online](#playing-online).) C puts movement under the left hand and its buttons under the
right; D is the other way round, so each also works alone on a laptop keyboard without a numpad.
Backspace resets the room for any keyboard player; C's 0 and D's B only count once that layout
has joined.

**Title card.** Each new room opens on its title card (name and subtitle). The room waits
behind it for 3 seconds, then until a player presses any key or button. Restarts and F10 watch
skip the card.

**Menu.** Esc or Start pauses. The menu shows the room's name and subtitle above **Resume**,
**Help & Controls**, **Show hint**, **Restart room**, **Skip room**, **Players** (join, drop
out or change hero mid-game), **Options**, **Return to title** and **Quit game**.

**Help.** The help screen has a controls page plus one page per hero listing every ability with
its button (for the reader's own device), its pip cost and what it does. Page with Left /
Right. The game remembers the last page you looked at in a small settings file:
`~/Library/Application Support/golds-gains/settings.ron` on macOS, `%APPDATA%\golds-gains` on
Windows, `~/.config/golds-gains` on Linux.

**Saves.** There are three save slots. Each one remembers the furthest room reached, which
rooms have been cleared and the Silver cards earned, and saves itself whenever a room is
cleared. *Skip room* and watching a solution (F10) open the next room but don't count as a
clear. Earn one Silver card each from Brody, Hot Yoga, Rybak and DOD. If you skipped a card,
entering MIL sends you to the first missing one. Once you have all four, use Room select to
return to MIL and trade them for Gold. In online play the host's slot holds the cards.
**Room select** lists only the rooms the slot has reached, marking the cleared ones.
Slots live next to the settings file as `slot1.ron` to `slot3.ron`. A damaged slot is set aside
as `slotN.damaged.ron` the next time that slot is saved, and the game never crashes over a bad
file. Starting a new game on a used slot asks first.

**Story scenes.** A new game opens on *Session Zero*: four friends at a D&D table, four natural
twenties, and a gym that's too real to be fake. Scenes are dialog boxes with portraits (Andead
answers in pictograms) and storyboard panels. Any joined player's button types out a line, then
moves on; Esc or Start skips the scene. Each scene plays once per save slot (only when playing
a slot, so `--room` and PgUp/PgDn skip them). Scenes live in `assets/scenes.ron`, triggered by
`new_game`, a zone (`zone:1`) or a room code (`room:1-B1`); `--check` validates them. Every
zone opens with a short scene and every boss gets a line or two first. Clearing the finale (MIL)
in a slot plays the ending, then the credits roll (Esc or Start skips). **Scenes** on the title
menu replays any scene the Continue slot has seen, in story order; a replay changes nothing saved.

### Options

Options opens from the title menu and the pause menu, and every change is saved at once.

- **Music, sound effects and voice volume**, 0 to 10.
- **Screen shake** on or off.
- **Text speed** (slow, normal, fast): how long the heroes' speech bubbles stay up.
- **Window size** (1x to 4x the 640×360 canvas) and **fullscreen**.
- **Controls** for keyboards A to D and the gamepad. Pick an action, then press the new key or
  button; Esc (or Start) cancels. A key that another action or keyboard already uses is refused,
  so no key is ever bound twice. **Reset to defaults** restores the table above. The help
  pages, the HUD and room hints all show your remapped keys. Enter, Esc and Backspace are shared
  by every keyboard, and a gamepad's stick, D-pad and Start always stay the same.

There's no Story mode (no enemy damage): some puzzles use a downed hero as a tool.

**HUD.** Each hero's card along the top shows who plays them, their pip and a status word
(DOWN, BRACED, PANTHER...). The bottom row shows the menu and swap buttons, then a short list of
what your current hero can do right now, with your own device's buttons. Moves that cost a pip
carry its icon.

Other keys: **F10** watches the room's solution, **F1** shows the next hint while paused,
**F9** records your attempt to `recordings/`, **F8** mutes all sound until you press it again,
**PageUp / PageDown** change room (to any room, for testing), and **Cmd+Q** quits. `--room N`
also skips the menu and opens any room; with no slot picked, nothing is saved.

### The heroes

Every hero holds at most one unit of a special resource, shown as a single pip on their card at
the top of the screen, and **everyone starts every room empty**. A special move uses the unit;
walking, jumping, grabbing and basic attacks are free.

| Hero | Resource | Spent by |
|---|---|---|
| Uruk | Swoll | Chalk Bullet, Swoll Aura (only if it revives someone) |
| Andead | Rage | SMASH |
| Felyna | Gas | Butt Thruster, Thunderous Belch, Fartflame, Sleeping Gas, Telefart |
| Otto | Battery | Protect Sheet, Freeze Panes, Clippy |

Refills are bolted in place: nobody can pick them up, carry or throw them. Touching one charges
every hero it names, every time, and it never runs out. A hero who has used their move walks back
to a refill and goes again, so running out never forces a restart.

| Refill | Charges |
|---|---|
| Protein Station | Uruk |
| Turkey Leg | Andead |
| Bowl of Beans | Felyna |
| Wall Outlet | Otto |
| Bean Burrito | Felyna and Andead |
| Proffee | Uruk and Otto |
| Gassy Cola | Felyna and Otto |
| Uplink Gainz Bar | Uruk and Andead |
| Cheat Day Platter | everyone |

The help menu's REFILLS page lists all of this.

**Only Uruk lifts and throws.** He carries friends, Jimothy, weight plates
and napping enemies, up to 150 lb. While he's carrying, Up and Down set the throw power, and an
arc shows where it will land. Weight plates are the exception: always rerack your weights, so a
plate is only ever set down in front of you, never thrown. The Belt of Hydra Ron from room 25 lets
Uruk lift and throw Andead too, once Andead stands up and lets go of his hooks.

**Getting hit.** Heroes have no health. Only a rat's bite, a bonk from DOD's sparring dummy or one
of Logan's plates knocks a hero down, and only where Uruk can get to them. Arrows and blasts
just knock heroes flying: off a ledge, into the chasm, or back toward the start. Falling into a
pit puts a hero back at the start. A downed hero still weighs what they weigh, so they keep a
pressure plate down.

- A downed friend stays down (DOWN on their card) until Uruk's Swoll Aura stands them back up on
  the spot, for 1 Swoll. Pips and progress are kept.
- Nobody gets up on their own. Uruk can't spot himself, so **Andead hauls him**: stand Andead
  next to a downed Uruk and press Grab, then drag him along the floor (no jumping or ladders)
  onto any refill that charges Uruk. He gets up the moment he touches it. Grab again lets go.
- Andead is still Andead: if he sees an awake enemy mid-haul, he drops Uruk and charges.
- Down somewhere awkward? Hold Jump for a second to be helped back to your room-start spot,
  still down, where Uruk (or Andead, for Uruk) can get to you. Felyna comes back as an elf.
- If Uruk and Andead are both down, nobody is left to help, so the game asks "Rest day? Restart
  room". Cancel leaves everything as it is.

Any room that can down a hero also has a Swoll refill that Andead can drag Uruk to from Uruk's
start.

**Enemies** are never killed, only knocked out: a beaten rat or archer falls asleep. Uruk can
carry and throw a sleeper like any napping enemy, and noise (a SMASH, Felyna's toot) wakes them
up again.

**Friendly faces.** Not everyone in the gym is an enemy. Flo runs the front desk, DOD sets the
exam, and Trent judges his own meet. Some NPCs follow simple rules you can use: in Salmonleena,
Salmonela follows Jimothy and Leena backs away from Andead.

**Climbing.** Hold Up on a ladder or chain to climb, and step off at the top with Left or Right.
Rooms have return paths, so nobody gets stranded on the wrong side of a wall.

**Who fits where:**

| Gap | Who fits |
|---|---|
| Bars or grate | Clippy |
| Vent or mousehole (1 tile) | Jimothy (walking in, or thrown by Uruk) |
| Cat flap | Felyna as a panther |
| Climbing holds | Uruk |
| Ladders, chains, rope ladders | everyone |

**New moves.** Some moves are learned along the way, and the help page shows a locked move
greyed out with where it's learned. When you earn one, a reward card announces it on the
room-clear screen.

| Learned in | Move |
|---|---|
| DOD's Final Exam | Uruk's Chalk Bullet, Felyna's Sleeping Gas, Otto's Protect Sheet |
| Salmonleena | Otto's Freeze Panes |
| Trent's Totally Legit Meet | Uruk's MLM Pitch |
| Logan the Broserker | Andead's Meathooks (announced now; first used in Zone 2) |

- **Uruk**, the athlete: high jump, climbs holds (Up).
  - Grab: Spot Me! The only lifter: picks up and throws friends, Jimothy, plates and napping
    enemies, up to 150 lb. Throwing during a jump releases at the apex.
  - Attack: Chalk Bullet (1 Swoll) knocks out a rat and hits target buttons.
  - 1: Swoll Aura (1 Swoll) stands every downed friend nearby back up. Free if nobody's down.
  - 2: commands Andead (stop a charge, come here, or heel). Free.
  - Hold 3: MLM Pitch. He stands still and pitches Uplink, and every gym rat in earshot stops
    to listen, stunned, until a moment after he stops. Free.
  - Jumping off a braced Andead's back is a super-jump. Only Uruk has the legs for it.
  - Rusted, stiff levers need Uruk or Andead. Familiars (Clippy, Jimothy) can't budge them.
  - *Flaw:* pre-workout gives 3 big jumps, then the crash.
- **Andead**, the strongman (320 lb): braces, smashes and charges, but never lifts or throws
  (hauling a downed Uruk is the one exception).
  - Grab pulls levers, even rusted stiff ones, and hauls a downed Uruk along the floor.
  - Attack: SMASH (1 Rage) knocks enemies out, flips levers (the heavy ones need it) and breaks
    cracked walls. After DOD, the Hammer of Measure Twice lets Andead strike even when
    frozen in midair, and the shockwave launches nearby crates and plates.
  - 1: Back Day. He braces so others can stand on him, and Uruk super-jumps off his back.
    Press 1 again to stand up.
  - *Flaw:* he charges any awake enemy he can see, even through glass, and only Uruk can call
    him off. Only his charge breaks a mirror. Unclaimed, he follows Uruk.
- **Felyna**, the gassy shape-shifter:
  - Farts come out of her back and belches out of her front, so aim accordingly.
  - Jump in mid-air: Butt Thruster.
  - Attack: Thunderous Belch, out the front, which pushes things and stuns rats.
  - 1: Fartflame, out the back: face away from a web to burn it. 2: Sleeping Gas, a cloud
    behind her.
  - 3: shift between elf (140 lb) and panther (95 lb, pounces). Only the panther fits a cat
    flap.
  - Grab as an elf: summons Jimothy the raccoon (10 lb). He fits through vents and mouseholes,
    pulls normal levers, carries one small item, counts on scales and plates, and Uruk can throw
    him. 3 calls him back.
  - After Rybak, use 2 while steering Jimothy to **Telefart**. Felyna and Jimothy trade
    places and make noise at both ends. Both need their feet down and room to land. A failed
    swap costs no Gas.
  - *Flaw:* changing back to elf always toots, and the noise wakes nearby sleepers.
- **Otto**, the spreadsheet sorcerer.
  - Attack: Apply Slicer.
  - Hold 1 (Protect Sheet) or hold 2 (Freeze Panes): aim with Left/Right, release to cast.
    Unfreezing is free.
  - 3: Clippy, a remote hand that grabs and carries things.
  - While Otto is in play, Show Formulas labels every weight and door requirement.
  - *Flaw:* he flees from nearby awake enemies.

## Playing online

Up to four players can play over the internet with a **room code**. There's nothing to sign up
for. Everyone runs their own copy, with their own sound, their own controls and their own hero's
keys along the bottom of the screen.

1. **Everyone gets the same version of the game**, either by building the same commit or by
   using the same CI run. Each run on the
   [Actions tab](https://github.com/andrewmacheret/golds-gains/actions/workflows/ci.yml) has a
   Windows zip and macOS and Linux tarballs under Artifacts. Copies that don't match turn each
   other away and say so.
2. **One person hosts:** pick **Host online** in the title menu. It opens the slot you played
   last and shows a code like `K7QX-M3FD`. Send it to your friends.
3. **Friends join:** pick **Join online**, type the code and press Enter. On a gamepad, Up / Down
   changes a letter, Right adds one, Left removes one and A joins. This works mid-game too.
4. **Pick heroes** with Left / Right. The host picks the room with Up / Down and starts with Jump.

Good to know:

- **Controls:** use the Keyboard A layout or any gamepad, with your own remapping. Layouts B, C
  and D are only for sharing a keyboard on the couch.
- **Saves:** progress goes to the host's save slot. Guests' saves aren't touched.
- **Menus** hold the game for everyone. Any player can restart or skip the room. If a guest's
  game stops responding and blocks play, the host frees their hero after about three seconds.
  Taking your time in a menu with a working connection is fine.
- **If someone drops out,** the others can swap to their hero. They get back in with the same
  code while the host is still running, and a brief loss of connection reconnects by itself. If
  the host quits, the game ends for everyone.
- **Lag:** your own hero answers within about three frames whatever the connection. Friends'
  moves are guessed for a moment and corrected.
- **Checking a connection:** the lobby and **Pause → Room Code** show DIRECT or RELAY and
  round-trip time in milliseconds. The host sees each guest's link. Guests see their link to
  the host. The title menu shows the version, but two builds with the same version can still
  differ, so use the same download run.
- **Connections** go straight between players where their routers allow it, and otherwise through
  [iroh](https://www.iroh.computer)'s free public relays. Anyone with the code can join, so only
  give it to friends.

To try it with two copies on one computer, put the windows side by side. Only the focused window
gets the keyboard.

```sh
cargo build --release
target/release/golds-gains --host --room 1          # prints the room code
target/release/golds-gains --join K7QX-M3FD --mute  # use the code it printed
```

If room codes don't work on your network, [`docs/PARSEC.md`](docs/PARSEC.md) covers streaming
the couch game with Parsec instead.

## The rooms

Room select lists the rooms your save slot has reached. Use `--room` to jump straight to
any room by number or name.

**Prologue: the lobby and DOD's workshop**

1. **Check-In**: get through the Golds Gains lobby. Clippy hits Flo's buzzer through the bars,
   Andead SMASHes the forklift's heavy lever so a pallet bridges the gap, Felyna belches the
   revolving door round, and Uruk jumps up to the lounge to drop a rope ladder.
2. **DOD's Workshop**: Felyna burns the web facing away from it, Andead smashes the cracked wall,
   Clippy goes through the bars, and the shelf lever is so high that only Uruk can reach it,
   super-jumping off Andead's Back Day.
3. **Rest Day**: the exit only stays open while someone heavy enough stands on the plate in
   DOD's sparring cubby, and the sparring dummy bonks whoever does. Downed heroes still weigh
   what they weigh, and Uruk's Swoll Aura works through walls.
4. **DOD's Final Exam** (boss): three training dummies, three "questions" on gravity, leverage
   and self-control. Pass and DOD's voucher buys Chalk Bullet, Sleeping Gas and Protect Sheet
   from the vending machine.

**Zone 1: the gym floor**

5. **Always Rerack Your Weights**: put exactly 135 lb on the scale. Uruk sets plates down, never
   throws them, and the only way to make 135 is 125 lb of plates plus Jimothy, with Felyna
   steering him from off the scale.
6. **Mirror, Mirror**: two gym mirrors, a napping rat named Kyle, and Andead, who charges
   anything he sees, even through glass. Otto wakes Kyle through the first mirror, a napping
   Kyle becomes a step stool to Andead's turkey leg, Felyna burns the cobweb, and Uruk
   jump-throws Kyle over the second mirror so Andead charges through it. A ladder behind the
   second mirror brings back anyone who hops it.
7. **Nap Time**: three plated Bro Rats that darts and chalk can't touch, and a belch only
   shoves. Felyna gasses them from Andead's launch, Otto's Clippy pulls the ladder pin, and
   Uruk stacks the sleepers into a stair to the stiff lever, as long as nobody makes a noise.
8. **Fastball Special**: Back Day, an apex throw and a Protect Sheet send Jimothy over a chasm
   and past an archer, and he pulls the bridge lever himself. The far ledge is long, so any
   medium or full throw lands, and an arrow only knocks him back into the chasm.
9. **Salmonleena**: two globolds who want to hug it out. Salmonela follows Jimothy, Leena backs
   away from Andead, and both on the Hug Pad fuse them. Salmonleena pays in Freeze Panes.
10. **Trent's Totally Legit Meet** (boss): three podiums, three exact target weights, one 25 lb
    plate, and exactly one way to make them all read true before Trent rings the bell. Trent
    pays in MLM Pitch.
11. **Logan the Broserker** (boss): Logan hurls 45 lb plates from his squat cage. Freeze one
    mid-air as a step, roll a mirror in front of him so the ricochets fill his lift and snap his
    chain, pitch him Uplink, gas him while he listens, and SMASH the cage lock.

**Zone 2: the locker room and office**

12. **Lights Out**: Sweet Pete lights a path past a skeleton rat to the showers. Uruk climbs to
    the breaker to turn the lights back on.
13. **Pre-Workout**: Uplink gives Uruk three jumps before the Crash. The others have to clear
    the way so he can spend all three climbing to the rope.
14. **Fine Print**: four heroes, four signature plates and one waiver. Otto reads the contract
    and Uruk's chalk reveals the clause in invisible ink.
15. **The Swarm**: lure fifty rats into a pile, put them to sleep and use the pile to give
    Andead's Back Day enough height to launch Uruk to the chain.
16. **Brody the Necrotrainer** (boss): put Brody to sleep so Jimothy can steal his Staff.
    Otto raises just enough skeleton to balance the exit scale.

**Zone 3: the boxing ring**

17. **Grease Monkey**: Otto greases the floor so Andead's charge slides right through Brad
    and smashes the mirror behind him.
18. **Spotters**: take three globold spotters off duty so Andead can charge T-Bone.
19. **Seesaw Session**: drop Uruk onto the seesaw to launch Jimothy into a high mousehole.
    Otto freezes the seesaw into a step for the others.
20. **Ringmaster Squeak** (boss): freeze a giant fist, swap corners at the whistle and clear
    the pocket sand so Andead can see who to charge.

**Zone 4: climbing wall and cardio**

21. **Bouldering**: Pete lights the holds and Otto freezes a falling rock so Uruk can reach
    the winch. Andead anchors the lift, then rides up alone.
22. **Treadmillipede**. Freeze a moving bridge and turn Andead's charge into electricity.
23. **Web Design**. Trace the strands and save the bridge while the cage and eggs fall.
24. **All Liars**. Help three listeners reach the snakes, then have Uruk pick a door.
25. **Hydra-Shawn**. Line up the necks and burn the stumps before noise brings them back.

**Zone 5 — Studio, spa and kitchen**

26. **Step Class**. Four lanes of dumbbells move when their owners jump. Ring the bell to reset.
27. **Hot Yoga**. Dive for Silver and play fetch with Upward Dog and Downward Dog.
28. **Couch Potato**. Steal the remote, tune in to wrestling and send Andead over the pit.
29. **Matchmaking**. Clear the dance floor and get Barbarella and Rogre moving.
30. **Rybak's Kitchen**. Prepare three orders and protect the carrier on the way to the pass.

**Zone 6 — Server room and storeroom**

31. **Keycard**. Block the camera and get someone with thumbs to the reader.
32. **Quasit Quota**. Lure three invisible sales reps into the cancellation booth.
33. **Statue Garden**. Answer two riddles with a weight and a dial.
34. **Panic Button**. Set up the charge before waking the guard.
35. **DOD**. Pick a pocket, dismantle the shields and put the bomb in the Mimic-rowave.

**Finale**

36. **MIL**. Face the returning bosses, topple the cake towers, light up the ghoulash and
    crack the almond golem. Trade the four Silver cards for Gold at the vending machine.

Each room has one sign, and it's only there for flavor. Stuck? Open the menu and choose **Show
hint** (or press F1 while paused) for the next hint, or press F10 to watch the solution. Both are
opt-in.

The first time a hero gets near something you can interact with, they say a short line about it
(once per room), so you know what it is and who might handle it. Nobody talks about what they
can't see (a dark corner) or what's already done its job (a pulled lever), and nobody mentions
a snack or refill until they've had one themselves. Every line is in
[`docs/BARKS.md`](docs/BARKS.md).

## Music and voices

The soundtrack is 13 original chiptune tracks. Each loops seamlessly and crossfades into the next
when you change zones; restarting a room never restarts the music.

| Track | Plays |
|---|---|
| No Whey Out (Main Theme) | title screen |
| DOD's Workshop | Prologue |
| Free Weights Pump-Up | Zone 1, Trent's meet |
| Brody's Spooky Office | Zone 2, Brody |
| Squeak's Circus Ring | Zone 3, Ringmaster Squeak |
| The Climb | Zone 4 |
| Barbarella's Jazzercise | Zone 5 |
| Feel the Burn (Barbarella x Rogre) | 5-S Matchmaking |
| Server Room | Zone 6 |
| Max Effort (Boss Battle) | DOD's Final Exam, Logan, Hydra-Shawn, Rybak |
| DOD Unleashed | 6-B DOD |
| MIL: Final Set | the MIL finale |
| Cool Down (Credits) | end screen |

Speech bubbles and barks play Animal-Crossing-style babble in each character's own voice, cut
to the bubble's length. Andead only grunts.

**Volume.** Set music, sound effects and voice volume in **Options** (0 is off, 10 is full,
default 8). **F8** mutes everything until you press it again, and `--mute` starts with no audio
at all.

**Record Andead's grunts.** Drop WAV files into `assets/voices/andead/` and restart the game:
they replace his synthesized grunts. No rebuild is needed.

- Files named `excited*.wav` play for `(grunt!)` (something he can SMASH, lift or eat); any
  other name plays for `(grunt)`. If you only record one kind, it plays for both.
- Any WAV works: 8/16/24/32-bit PCM or float, mono or stereo, any sample rate.
- Keep each one about 0.3–1 s (anything past 2 s is cut). Silence is trimmed and the level is
  normalized for you.
- Record 3–6 of each kind; they take turns.
- `cargo run --release -- --check` reports any file that won't load.

Every other character works the same way. Recordings in `assets/voices/<name>/` (`uruk`,
`felyna`, `otto`, `clippy`, `flo`, `dod`, `trent`, `salmonela`, `leena`, `logan`, `globold`,
`rat`) replace that character's babble.

**Write music.** Tracks are text tracker files in `assets/music/*.trk`. The format is described
at the top of [`crates/whey_music/src/song.rs`](crates/whey_music/src/song.rs). It has
instruments, phrases, sections, and an `intro` that plays once before the `loop` repeats. A room
can pick its own track with `music: "<track id>"` in its `.ron`; otherwise its zone decides
(`crates/golds_gains/src/music.rs`). To listen without the game, or to catch clashing notes:

```sh
cargo run --release -p whey_music --example render -- out/      # every track to out/*.wav
cargo run --release -p whey_music --example render -- out/ climbing --secs 30
cargo run --release -p whey_music --example lint                # flag semitone clashes
cargo run --release -p whey_sfx --example voices -- out/        # every character's babble
```

## Development

```sh
cargo test --workspace                              # unit tests + every room's solution replay
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all
cargo run --features dev                            # dynamic linking for quick rebuilds
```

The workspace has seven crates:

- **`whey_sim`**: the whole game rules. It is pure, deterministic Rust using integer
  fixed-point math at 60 Hz, with no engine.
- **`whey_art`**: compiles the palette-indexed text sprites in `assets/sprites/` into atlases.
- **`whey_sfx`**: procedural sound effects, including the fart and belch synth, plus the
  characters' babble voices and Andead's grunts.
- **`whey_music`**: the text tracker format, the music synth and the crossfading jukebox.
- **`whey_view`**: draws the 640×360 frame on the CPU.
- **`whey_net`**: online play. Room codes, connections over [iroh](https://www.iroh.computer),
  rollback, and a fake bad network for the tests.
- **`golds_gains`**: a thin [Bevy](https://bevyengine.org) shell for the window, input, audio
  and scaling.

Rooms are text: an ASCII tile grid plus an entity list in `assets/rooms/*.ron`. Saving a room or
sprite file while the game runs reloads it. Each room has a walkthrough script in
`assets/solutions/<room>.script`. Tests replay it and compare it with the pinned
`<room>.replay` inputs and state hashes. They also check that the obvious wrong answers fail
and that likely mistakes can be recovered from. `tests/softlock.rs` walks every room's tile grid
for each hero (walking, jumping, ladders, one-way drops) and fails if any reachable spot has no
way back to the start, before or after the puzzle is solved.
After an intended rules change, regenerate the pinned replays:

```sh
UPDATE_REPLAYS=1 cargo test -p whey_sim --test solutions
```

Barks (heroes' one-liners about objects) live in `assets/barks.ron`. After editing them,
regenerate the review table in `docs/BARKS.md`:

```sh
UPDATE_BARKS_DOC=1 cargo test -p whey_sim --test barks
```

To inspect a room headlessly (it prints state and writes PNGs to `screenshots/`):

```sh
cargo run -p whey_view --example snapshot -- 08_fastball 08_fastball 0 600 end
```

## License

[MIT](LICENSE.md)
