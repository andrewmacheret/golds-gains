//! Command-line flags.

pub const HELP: &str = "\
Golds Gains: No Whey Out

USAGE: golds-gains [OPTIONS]

OPTIONS:
  --room <KEY|N>     Start in a room (file key like 05_rerack, its number, or part of
                     its name), skipping the title. Keyboard A joins as Uruk.
                     Nothing is saved to a slot.
  --host             Start in an online lobby and print its room code (add --room to pick
                     the room). Nothing is saved to a slot.
  --join <CODE>      Join a friend's online room.
  --watch            Play the room's solution script (assets/solutions/<key>.script).
  --shot <FILE.png>  Render --frames frames, save the 640x360 canvas at 2x, then exit.
  --frames <N>       Frames to render before --shot is saved (default 120).
  --mute             No sound.
  --check            Load the assets, verify every room's solution replay, and exit
                     (0 when all pass). Prints where the assets were found.
  -h, --help         Show this help.

KEYS:
  Keyboard A  WASD move, Space jump, E grab/use, Q attack, 1 2 3 abilities, Tab swap
  Keyboard B  arrows move, K jump, L grab/use, J attack, U I O abilities, P swap
  Keyboard C  T F G H move, M jump, , grab/use, N attack, 7 8 9 abilities, . swap,
              hold 0 reset
  Keyboard D  [ ; ' / move (or numpad 8 4 5 6), X jump, C grab/use, Z attack,
              4 5 6 abilities, V swap, hold B reset
  Gamepad     stick/D-pad, A jump, B grab/use, X attack, Y LT RT abilities, LB/RB swap,
              Start menu, hold Select reset
  These are the defaults; Options > Controls remaps them. Pick New game, Continue or
  a slot from the title menu, then press Jump on your device to join (Attack leaves),
  and Jump again or Enter to start. One player can control all four heroes with Swap.
  Online (Host online / Join online in the title menu) the whole keyboard is yours, laid
  out like Keyboard A, and any gamepad works too.
  Esc menu and help, F1 hint (in the menu), Backspace (hold) reset room, F8 mute,
  F9 record replay, F10 watch solution, PageUp/PageDown change room
";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Opts {
    pub room: Option<String>,
    pub host: bool,
    pub join: Option<String>,
    pub watch: bool,
    pub shot: Option<String>,
    pub frames: u32,
    pub mute: bool,
    pub check: bool,
    pub help: bool,
}

pub fn parse(args: impl IntoIterator<Item = String>) -> Result<Opts, String> {
    let mut o = Opts { frames: 120, ..Default::default() };
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        let mut value = |name: &str| it.next().ok_or_else(|| format!("{name} needs a value"));
        match a.as_str() {
            "--room" => o.room = Some(value("--room")?),
            "--host" => o.host = true,
            "--join" => o.join = Some(value("--join")?),
            "--watch" => o.watch = true,
            "--shot" => o.shot = Some(value("--shot")?),
            "--frames" => {
                let v = value("--frames")?;
                o.frames = v.parse().map_err(|_| format!("--frames: not a number: {v}"))?;
            }
            "--mute" => o.mute = true,
            "--check" => o.check = true,
            "-h" | "--help" => o.help = true,
            _ => return Err(format!("unknown argument {a:?} (try --help)")),
        }
    }
    Ok(o)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(s: &str) -> Result<Opts, String> {
        parse(s.split_whitespace().map(String::from))
    }

    #[test]
    fn parses_all_flags() {
        let o = p("--room 2 --watch --shot out.png --frames 600 --mute --check").unwrap();
        assert_eq!(o.room.as_deref(), Some("2"));
        assert!(o.watch && o.mute && o.check && !o.help);
        assert_eq!(o.shot.as_deref(), Some("out.png"));
        assert_eq!(o.frames, 600);
        assert!(p("--host").unwrap().host);
        assert_eq!(p("--join K7QX-M3FD").unwrap().join.as_deref(), Some("K7QX-M3FD"));
        assert!(p("--join").is_err());
    }

    #[test]
    fn defaults_and_errors() {
        assert_eq!(p("").unwrap().frames, 120);
        assert!(p("--help").unwrap().help);
        assert!(p("--room").is_err());
        assert!(p("--frames lots").is_err());
        assert!(p("--bogus").is_err());
    }
}
