//! Button glyphs ("keycaps") for each kind of device, and rich text where `{TOKEN}`
//! placeholders such as `{SWAP}` or `{A1}` become the reader's own button.

use std::borrow::Cow;
use std::cell::RefCell;

use whey_art::canvas::text_width;
use whey_art::{Art, Canvas, Rgba};

/// What kind of device a player is on. The four keyboard layouts share one keyboard (or one
/// Parsec host) and have different keys; every pad shares one layout.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DeviceKind {
    #[default]
    KeysA,
    KeysB,
    KeysC,
    KeysD,
    Pad,
}

impl DeviceKind {
    pub const ALL: [DeviceKind; 5] =
        [DeviceKind::KeysA, DeviceKind::KeysB, DeviceKind::KeysC, DeviceKind::KeysD, DeviceKind::Pad];

    pub fn name(self) -> &'static str {
        match self {
            DeviceKind::KeysA => "KEYBOARD A",
            DeviceKind::KeysB => "KEYBOARD B",
            DeviceKind::KeysC => "KEYBOARD C",
            DeviceKind::KeysD => "KEYBOARD D",
            DeviceKind::Pad => "GAMEPAD",
        }
    }
}

/// Something a player can press.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Move,
    Jump,
    Interact,
    Attack,
    A1,
    A2,
    A3,
    Swap,
    Up,
    Down,
    LeftRight,
    UpDown,
    /// Open the menu / go back out of it.
    Pause,
    /// Hold to reset the room.
    Reset,
    /// Enter / Start.
    Start,
}

/// Keycap labels that replace the built-in ones, e.g. for remapped controls.
pub type Keycaps = [(DeviceKind, Act, String)];

thread_local! {
    static KEYCAPS: RefCell<Vec<(DeviceKind, Act, String)>> = const { RefCell::new(Vec::new()) };
}

/// Run `f` with `caps` replacing the built-in labels (the shell sets this around drawing).
pub fn with_keycaps<R>(caps: &Keycaps, f: impl FnOnce() -> R) -> R {
    struct Restore(Vec<(DeviceKind, Act, String)>);
    impl Drop for Restore {
        fn drop(&mut self) {
            let old = std::mem::take(&mut self.0);
            KEYCAPS.with(|k| *k.borrow_mut() = old);
        }
    }
    let _restore = Restore(KEYCAPS.with(|k| std::mem::replace(&mut *k.borrow_mut(), caps.to_vec())));
    f()
}

/// What `a`'s keycap says on `d`: the remapped key if there is one, else the default.
pub fn label(d: DeviceKind, a: Act) -> Cow<'static, str> {
    let custom = KEYCAPS.with(|k| k.borrow().iter().find(|(kd, ka, _)| *kd == d && *ka == a).map(|c| c.2.clone()));
    match custom {
        Some(s) => Cow::Owned(s),
        None => Cow::Borrowed(stock_label(d, a)),
    }
}

/// The keycaps for the default bindings.
pub fn stock_label(d: DeviceKind, a: Act) -> &'static str {
    use Act::*;
    use DeviceKind::*;
    match (d, a) {
        (KeysA, Move) => "WASD",
        (KeysA, Jump) => "SPACE",
        (KeysA, Interact) => "E",
        (KeysA, Attack) => "Q",
        (KeysA, A1) => "1",
        (KeysA, A2) => "2",
        (KeysA, A3) => "3",
        (KeysA, Swap) => "TAB",
        (KeysA, Up) => "W",
        (KeysA, Down) => "S",
        (KeysA, LeftRight) => "A/D",
        (KeysA, UpDown) => "W/S",
        (KeysB, Move) => "ARROWS",
        (KeysB, Jump) => "K",
        (KeysB, Interact) => "L",
        (KeysB, Attack) => "J",
        (KeysB, A1) => "U",
        (KeysB, A2) => "I",
        (KeysB, A3) => "O",
        (KeysB, Swap) => "P",
        (KeysB | Pad, Up) => "↑",
        (KeysB | Pad, Down) => "↓",
        (KeysB | Pad, LeftRight) => "← →",
        (KeysB | Pad, UpDown) => "↑ ↓",
        (KeysC, Move) => "TFGH",
        (KeysC, Jump) => "M",
        (KeysC, Interact) => ",",
        (KeysC, Attack) => "N",
        (KeysC, A1) => "7",
        (KeysC, A2) => "8",
        (KeysC, A3) => "9",
        (KeysC, Swap) => ".",
        (KeysC, Up) => "T",
        (KeysC, Down) => "G",
        (KeysC, LeftRight) => "F/H",
        (KeysC, UpDown) => "T/G",
        (KeysC, Reset) => "0",
        (KeysD, Move) => "[ ; ' /",
        (KeysD, Jump) => "X",
        (KeysD, Interact) => "C",
        (KeysD, Attack) => "Z",
        (KeysD, A1) => "4",
        (KeysD, A2) => "5",
        (KeysD, A3) => "6",
        (KeysD, Swap) => "V",
        (KeysD, Up) => "[",
        (KeysD, Down) => "/",
        (KeysD, LeftRight) => "; '",
        (KeysD, UpDown) => "[ /",
        (KeysD, Reset) => "B",
        (KeysA | KeysB, Reset) => "BKSP",
        (KeysA | KeysB | KeysC | KeysD, Pause) => "ESC",
        (KeysA | KeysB | KeysC | KeysD, Start) => "ENTER",
        (Pad, Move) => "STICK",
        (Pad, Jump) => "A",
        (Pad, Interact) => "B",
        (Pad, Attack) => "X",
        (Pad, A1) => "Y",
        (Pad, A2) => "LT",
        (Pad, A3) => "RT",
        (Pad, Swap) => "LB RB",
        (Pad, Pause | Start) => "START",
        (Pad, Reset) => "SELECT",
    }
}

/// `{NAME}` tokens usable in signs and help text.
pub fn token(name: &str) -> Option<Act> {
    Some(match name {
        "MOVE" => Act::Move,
        "JUMP" => Act::Jump,
        "INTERACT" | "GRAB" => Act::Interact,
        "ATTACK" => Act::Attack,
        "A1" => Act::A1,
        "A2" => Act::A2,
        "A3" => Act::A3,
        "SWAP" => Act::Swap,
        "UP" => Act::Up,
        "DOWN" => Act::Down,
        "LR" => Act::LeftRight,
        "UD" => Act::UpDown,
        "PAUSE" | "MENU" => Act::Pause,
        "RESET" => Act::Reset,
        "START" => Act::Start,
        _ => return None,
    })
}

/// Pad face buttons in their usual colours, whichever action they're bound to.
fn face_colour(art: &Art, d: DeviceKind, s: &str) -> Option<Rgba> {
    if d != DeviceKind::Pad {
        return None;
    }
    Some(match s {
        "A" => art.color("orc"),
        "B" => art.color("red"),
        "X" => art.color("blue"),
        "Y" => art.color("gold"),
        _ => return None,
    })
}

fn is_face(d: DeviceKind, s: &str) -> bool {
    d == DeviceKind::Pad && matches!(s, "A" | "B" | "X" | "Y")
}

/// Advance width of a keycap (without the gap after it).
pub fn keycap_width(d: DeviceKind, a: Act) -> i32 {
    keycap_text_width(d, &label(d, a))
}

pub fn keycap_text_width(d: DeviceKind, s: &str) -> i32 {
    if is_face(d, s) { 11 } else { text_width(s) + 6 }
}

/// Draw a keycap whose label sits on text row `y` (the cap spans y-2..=y+8). Returns its width.
pub fn keycap(c: &mut Canvas, art: &Art, x: i32, y: i32, d: DeviceKind, a: Act) -> i32 {
    let s = label(d, a);
    keycap_text(c, art, x, y, d, &s)
}

/// A keycap with any label, e.g. a key on the remap screen. Returns its width.
pub fn keycap_text(c: &mut Canvas, art: &Art, x: i32, y: i32, d: DeviceKind, s: &str) -> i32 {
    let ink = art.color("ink");
    if let Some(col) = face_colour(art, d, s) {
        c.disc(x + 5, y + 3, 5, ink, 255);
        c.disc(x + 5, y + 3, 4, col, 255);
        c.text(x + 3, y, s, ink);
        return 11;
    }
    let w = keycap_text_width(d, s);
    let (fill, shade) = if d == DeviceKind::Pad {
        (art.color("grey_light"), art.color("grey"))
    } else {
        (art.color("cream"), art.color("cream_dark"))
    };
    c.panel(x, y - 2, w, 11, fill, ink);
    c.fill_rect(x + 1, y + 7, w - 2, 1, shade);
    c.text(x + 3, y, s, ink);
    w
}

enum Piece<'a> {
    Text(&'a str),
    Key(Act),
}

fn pieces(s: &str) -> Vec<Piece<'_>> {
    let mut out = Vec::new();
    let mut rest = s;
    while let Some(open) = rest.find('{') {
        let Some(len) = rest[open..].find('}') else { break };
        match token(&rest[open + 1..open + len]) {
            Some(a) => {
                if open > 0 {
                    out.push(Piece::Text(&rest[..open]));
                }
                out.push(Piece::Key(a));
            }
            None => out.push(Piece::Text(&rest[..open + len + 1])),
        }
        rest = &rest[open + len + 1..];
    }
    if !rest.is_empty() {
        out.push(Piece::Text(rest));
    }
    out
}

const KEY_GAP: i32 = 2;

fn piece_advance(p: &Piece, d: DeviceKind) -> i32 {
    match p {
        Piece::Text(t) => t.chars().count() as i32 * whey_art::font::ADVANCE,
        Piece::Key(a) => keycap_width(d, *a) + KEY_GAP,
    }
}

/// Pixel width of rich text.
pub fn rich_width(s: &str, d: DeviceKind) -> i32 {
    let ps = pieces(s);
    let w: i32 = ps.iter().map(|p| piece_advance(p, d)).sum();
    let trim = match ps.last() {
        Some(Piece::Key(_)) => KEY_GAP,
        Some(Piece::Text(_)) => 1,
        None => 0,
    };
    (w - trim).max(0)
}

pub fn has_tokens(s: &str) -> bool {
    pieces(s).iter().any(|p| matches!(p, Piece::Key(_)))
}

/// Draw rich text; `shadow` draws a 1px drop shadow under the plain text. Returns the width.
pub fn rich_text(
    c: &mut Canvas,
    art: &Art,
    (x, y): (i32, i32),
    s: &str,
    d: DeviceKind,
    col: Rgba,
    shadow: Option<Rgba>,
) -> i32 {
    let mut cx = x;
    for p in pieces(s) {
        match p {
            Piece::Text(t) => {
                match shadow {
                    Some(sh) => c.text_shadow(cx, y, t, col, sh),
                    None => c.text(cx, y, t, col),
                };
            }
            Piece::Key(a) => {
                keycap(c, art, cx, y, d, a);
            }
        }
        cx += piece_advance(&p, d);
    }
    rich_width(s, d)
}

/// Rich text with an ink outline, for text drawn straight over the scene.
pub fn rich_outline(c: &mut Canvas, art: &Art, (x, y): (i32, i32), s: &str, d: DeviceKind, col: Rgba) -> i32 {
    let ink = art.color("ink");
    let mut cx = x;
    for p in pieces(s) {
        match p {
            Piece::Text(t) => {
                c.text_outline(cx, y, t, col, ink);
            }
            Piece::Key(a) => {
                keycap(c, art, cx, y, d, a);
            }
        }
        cx += piece_advance(&p, d);
    }
    rich_width(s, d)
}

/// Greedy word wrap that measures keycaps at their real width.
pub fn rich_wrap(s: &str, max_px: i32, d: DeviceKind) -> Vec<String> {
    let space = whey_art::font::ADVANCE;
    let mut lines = Vec::new();
    for para in s.split('\n') {
        let mut cur = String::new();
        let mut cur_w = 0;
        for word in para.split_whitespace() {
            let ww = rich_width(word, d);
            if !cur.is_empty() && cur_w + space + ww > max_px {
                lines.push(std::mem::take(&mut cur));
                cur_w = 0;
            }
            if !cur.is_empty() {
                cur.push(' ');
                cur_w += space;
            }
            cur.push_str(word);
            cur_w += ww;
        }
        lines.push(cur);
    }
    lines
}

/// A row of `[key] label` pairs, e.g. the footer of a menu. Returns the width.
pub fn hint_row(c: &mut Canvas, art: &Art, (x, y): (i32, i32), items: &[(Act, &str)], d: DeviceKind, col: Rgba) -> i32 {
    let mut cx = x;
    for (k, (a, text)) in items.iter().enumerate() {
        if k > 0 {
            cx += 12;
        }
        cx += keycap(c, art, cx, y, d, *a) + 3;
        cx += c.text_outline(cx, y, text, col, art.color("ink"));
    }
    cx - x
}

pub fn hint_row_width(items: &[(Act, &str)], d: DeviceKind) -> i32 {
    let mut w = 0;
    for (k, (a, text)) in items.iter().enumerate() {
        if k > 0 {
            w += 12;
        }
        w += keycap_width(d, *a) + 3 + text_width(text);
    }
    w
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_become_keys_and_unknown_braces_stay_text() {
        let d = DeviceKind::KeysA;
        assert_eq!(rich_width("AB", d), text_width("AB"));
        assert_eq!(rich_width("{SWAP}", d), keycap_width(d, Act::Swap));
        assert_eq!(rich_width("{NOPE}", d), text_width("{NOPE}"));
        assert!(has_tokens("PRESS {A1} NOW"));
        assert!(!has_tokens("PRESS {X} NOW"));
    }

    #[test]
    fn wrap_measures_keycaps() {
        let s = "{SWAP} {SWAP} {SWAP} {SWAP}";
        let pad = rich_wrap(s, 80, DeviceKind::Pad);
        let keys = rich_wrap(s, 80, DeviceKind::KeysB);
        assert!(pad.len() > keys.len(), "LB RB caps are wider than P: {pad:?} vs {keys:?}");
        for l in &pad {
            assert!(rich_width(l, DeviceKind::Pad) <= 80, "{l}");
        }
    }

    #[test]
    fn every_label_has_glyphs() {
        let acts = [
            Act::Move,
            Act::Jump,
            Act::Interact,
            Act::Attack,
            Act::A1,
            Act::A2,
            Act::A3,
            Act::Swap,
            Act::Up,
            Act::Down,
            Act::LeftRight,
            Act::UpDown,
            Act::Pause,
            Act::Reset,
            Act::Start,
        ];
        for d in DeviceKind::ALL {
            for a in acts {
                for ch in label(d, a).chars() {
                    assert!(ch == ' ' || whey_art::font::has_glyph(ch), "{d:?} {a:?} {ch:?}");
                }
            }
        }
    }
}
