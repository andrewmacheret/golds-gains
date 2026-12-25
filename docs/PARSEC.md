# Playing online with Parsec (fallback)

> **Try room codes first.** The game has its own online play now: see
> [Playing online](../README.md#playing-online). It gives everyone their own controls, key row and
> sound, which Parsec can't. Use this guide only if room codes don't work on your network, or if a
> friend can't run the game.

To stream the couch game to friends who aren't in the room, one person (the **host**) runs the game and streams it with
[Parsec](https://parsec.app). Everyone else (the **guests**) watches the stream and sends their
key presses or gamepad input back to the host's game, as if they were sitting on the couch.

Up to four people can play: the host plus three guests, or four guests if the host only
watches.

## Mac host or Windows host?

Parsec treats guest input differently depending on the host's computer
([Parsec feature matrix](https://support.parsec.app/hc/en-us/articles/32381463419924-Feature-Matrix)):

| | Mac host | Windows host |
|---|---|---|
| Guest gamepads | **No.** Guests can't use gamepads. | **Yes.** Each guest's controller shows up as its own Xbox pad. |
| Guest keyboards | Every guest's keys go into the Mac's one keyboard. | The same: every guest's keys go into one keyboard. |
| What to hand out | One keyboard layout per player: **A, B, C, D** | A gamepad per player (or a keyboard layout) |

All the keyboard layouts share a single keyboard without clashing, so on a Mac host give each
player a different layout. The layouts need no numpad, so they work on laptops:

| | Keyboard A | Keyboard B | Keyboard C | Keyboard D |
|---|---|---|---|---|
| Move | WASD | Arrows | T F G H | `[` `;` `/` `'` (or numpad 8 4 5 6) |
| Jump (join) | Space | K | M | X |
| Grab, throw, use | E | L | `,` | C |
| Attack (leave) | Q | J | N | Z |
| Abilities 1 / 2 / 3 | 1 / 2 / 3 | U / I / O | 7 / 8 / 9 | 4 / 5 / 6 |
| Swap hero | Tab | P | `.` | V |
| Reset room (hold) | Backspace | Backspace | 0 | B |

Esc opens the menu for everyone. Each player's own keys appear in the lobby, the help pages
and the bottom row of the screen, so nobody needs to memorise this table.

On a Windows host, each guest just plugs in a controller (most controllers work; Parsec
presents each one to the host as an Xbox pad) and presses **A**. Guests can mix: someone
without a pad can use a keyboard layout instead. Windows handles at most four Xbox pads at once,
counting the host's own, so if four guests use pads, the host plays on a keyboard layout or
just watches.

## 1. Everyone: install Parsec

1. Download Parsec from [parsec.app/downloads](https://parsec.app/downloads) and install it.
2. Open it and create a free account (or sign in).

That's all a guest needs.

## 2. The host: get the game

**On a Mac**, build and run it as described in the [README](../README.md#setup):

```sh
cargo run --release
```

**On Windows**, download the ready-to-run build:

1. Sign in to GitHub, open the repository's
   [Actions tab](https://github.com/andrewmacheret/golds-gains/actions/workflows/ci.yml)
   and click the latest green run.
2. Scroll down to **Artifacts** and click **golds-gains-windows** to download
   `golds-gains-windows.zip`.
3. Right-click the zip, choose **Extract All…**, and open the extracted `golds-gains` folder.
   Keep `golds-gains.exe` next to its `assets` folder: the game loads its rooms and art from
   there.
4. Double-click `golds-gains.exe`. The build isn't signed, so Windows SmartScreen may say
   "Windows protected your PC". Click **More info**, then **Run anyway**. Windows only asks
   once.

The same run also has **golds-gains-macos.tar.gz** (Apple Silicon) and
**golds-gains-linux.tar.gz** (x86-64, including Steam Deck desktop mode) builds. Double-click
to unpack them. The Mac build isn't signed either: the first time macOS refuses to open it,
go to **System Settings → Privacy & Security**, scroll down and click **Open Anyway** next to
`golds-gains`. (Or, in Terminal: `xattr -dr com.apple.quarantine golds-gains`.)

## 3. The host: turn on hosting

**Mac:**

1. In Parsec, open **Settings → Host** and make sure **Hosting Enabled** is on. If Parsec
   shows a **Setup** button there, click it and follow along.
2. macOS asks for two permissions. Open **System Settings → Privacy & Security** and turn
   Parsec on under both **Screen & System Audio Recording** (so guests can see and hear the
   game) and **Accessibility** (so guests' key presses reach the game). Quit and reopen Parsec
   after granting them.

**Windows:**

1. In Parsec, open **Settings → Host** and make sure **Hosting Enabled** is on.
2. If Parsec offers to install its virtual gamepad driver, accept. Guests' controllers need it.

## 4. Invite your friends

1. The host clicks **Share** in Parsec (on the host's own computer card) and copies the link.
2. Send the link to your friends. Each guest opens it and clicks **Connect**. If Parsec asks
   the host whether to let them in, click **Accept**.
3. When a guest connects, the host sees their avatar at the top of the screen. The host clicks
   **each guest's avatar** and turns on **Keyboard** (and **Gamepad** on Windows) so their
   input reaches the game. Guests without that permission can only watch.

## 5. Play

1. The host launches the game and clicks its window once, so it has focus. Keep it focused:
   keys and Windows gamepads only reach the window in front. Full-screen is easiest; windowed
   works too.
2. On the title screen, each player presses **Jump** on their own layout or pad (Space, K, M
   or X on a keyboard; A on a gamepad). Each one appears in the list with their hero.
   **Attack** leaves if someone joined by mistake.
3. Anyone presses **Jump** again (or Enter) to start.

Joining mid-game also works: press Esc (or Start), choose **Players**, and the newcomer presses
Jump. If a guest's connection drops, their hero simply goes idle. When they reconnect, they
rejoin the same way.

## Tips

- **Resolution:** run the game windowed or full-screen at 1080p. The game draws at 640×360
  and scales it up in whole steps, so 1080p streams crisply without wasting bandwidth.
- **Connection:** the host should use a wired (Ethernet) connection if possible. Guests can
  usually get away with good Wi-Fi.
- **Latency:** the puzzles reward thinking, not reflexes, so a little stream delay is fine.
- **Voice chat:** Parsec has no voice chat. Use Discord or a phone call alongside it.
- **Mac host reset keys:** any keyboard player can hold Backspace to reset the room. Players on
  C and D also have their own reset key (0 and B), which only counts once that layout has
  joined, so it can't be pressed by accident.
