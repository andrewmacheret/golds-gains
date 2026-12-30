//! The title menu, save slots, room select, options and control remapping, in the same
//! ink-and-gold panels as the pause menu.

use whey_art::canvas::text_width;
use whey_art::{Art, Blit, Canvas};

use crate::glyph::{self, Act, DeviceKind};
use crate::ui::{HERO_NAMES, big_text, big_width, centred, dim, hint_centred, title_backdrop};
use crate::{PLAYER_COLORS, W, draw_sprite};

/// One line of a menu.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Row {
    pub label: String,
    pub value: Value,
    /// Greyed out (and skipped by the cursor).
    pub disabled: bool,
}

impl Row {
    pub fn new(label: impl Into<String>, value: Value) -> Row {
        Row { label: label.into(), value, disabled: false }
    }
}

/// What a menu row shows on its right.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Value {
    #[default]
    None,
    Text(String),
    /// `have` of `max` pips.
    Slider(u8, u8),
    /// Keycaps, for the remap screen.
    Keys(Vec<String>),
}

const ROW: i32 = 16;

/// A save slot on the slot screen.
#[derive(Clone, Debug, Default)]
pub struct SlotCard {
    pub title: String,
    /// Up to two lines of progress; none for an empty slot.
    pub lines: Vec<String>,
    /// Shown greyed out (empty or damaged).
    pub empty: bool,
}

pub const CONFIRM_ITEMS: [&str; 2] = ["YES, START OVER", "CANCEL"];

fn panel(c: &mut Canvas, art: &Art, (x, y, w, h): (i32, i32, i32, i32)) {
    c.fill_rect_a(x, y, w, h, art.color("ink"), 220);
    c.rect(x, y, w, h, art.color("gold_dark"));
}

/// The selected row's gold bar and cursor.
fn highlight(c: &mut Canvas, art: &Art, x: i32, y: i32, w: i32) {
    let ink = art.color("ink");
    c.panel(x + 6, y, w - 12, ROW - 2, art.color("gold"), ink);
    c.text(x + 12, y + 3, ">", ink);
}

/// A list of centred items, like the pause menu.
fn centred_list(c: &mut Canvas, art: &Art, rows: &[Row], sel: usize, (x, y, w): (i32, i32, i32)) {
    let (ink, cream, grey) = (art.color("ink"), art.color("cream"), art.color("ink_soft"));
    panel(c, art, (x, y, w, rows.len() as i32 * ROW + 8));
    for (k, r) in rows.iter().enumerate() {
        let ry = y + 4 + k as i32 * ROW;
        let tw = text_width(&r.label);
        let col = if k == sel {
            highlight(c, art, x, ry, w);
            ink
        } else if r.disabled {
            grey
        } else {
            cream
        };
        c.text(x + w / 2 - tw / 2, ry + 3, &r.label, col);
    }
}

/// Pips for a slider, right-aligned at `right`.
fn slider(c: &mut Canvas, art: &Art, right: i32, y: i32, (have, max): (u8, u8), selected: bool) {
    let (on, off) =
        if selected { (art.color("ink"), art.color("gold_dark")) } else { (art.color("gold"), art.color("ink_soft")) };
    let label = have.to_string();
    let tw = text_width(&label);
    c.text(right - tw, y + 3, &label, if selected { art.color("ink") } else { art.color("cream") });
    let mut x = right - tw - 6 - max as i32 * 6;
    for k in 0..max {
        c.fill_rect(x, y + 3, 4, 7, if k < have { on } else { off });
        x += 6;
    }
}

/// Labels on the left, values on the right.
fn value_list(c: &mut Canvas, art: &Art, rows: &[Row], sel: usize, (x, y, w): (i32, i32, i32), keys: DeviceKind) {
    let (ink, cream, teal) = (art.color("ink"), art.color("cream"), art.color("teal"));
    panel(c, art, (x, y, w, rows.len() as i32 * ROW + 8));
    let right = x + w - 12;
    for (k, r) in rows.iter().enumerate() {
        let ry = y + 4 + k as i32 * ROW;
        let selected = k == sel;
        if selected {
            highlight(c, art, x, ry, w);
        }
        let col = if selected { ink } else { cream };
        if matches!(r.value, Value::None) {
            let tw = text_width(&r.label);
            c.text(x + w / 2 - tw / 2, ry + 3, &r.label, col);
            continue;
        }
        c.text(x + 22, ry + 3, &r.label, col);
        match &r.value {
            Value::None => {}
            Value::Text(s) => {
                let tw = text_width(s);
                c.text(right - tw, ry + 3, s, if selected { ink } else { teal });
            }
            Value::Slider(have, max) => slider(c, art, right, ry, (*have, *max), selected),
            Value::Keys(caps) => {
                let w: i32 = caps.iter().map(|s| glyph::keycap_text_width(keys, s) + 3).sum::<i32>() - 3;
                let mut kx = right - w;
                for s in caps {
                    kx += glyph::keycap_text(c, art, kx, ry + 3, keys, s) + 3;
                }
            }
        }
    }
}

fn heading(c: &mut Canvas, art: &Art, y: i32, s: &str) {
    big_text(c, 320 - big_width(s, 3) / 2, y, s, 3, art.color("gold"), art.color("ink"));
}

/// The four heroes standing on the title floor.
fn heroes(c: &mut Canvas, art: &Art, frame: u32) {
    let (ink, cream) = (art.color("ink"), art.color("cream"));
    for (k, name) in ["uruk.idle", "andead.idle", "felyna.idle", "otto.idle"].iter().enumerate() {
        let x = 200 + k as i32 * 80;
        draw_sprite(c, art, name, frame + k as u32 * 13, x, 295, &Blit::default());
        let tw = text_width(HERO_NAMES[k]);
        c.text_outline(x - tw / 2, 300, HERO_NAMES[k], cream, ink);
    }
}

/// The start screen: the logo over a menu. `note` explains the selected item.
pub fn title_menu(c: &mut Canvas, art: &Art, frame: u32, rows: &[Row], sel: usize, note: &str, d: DeviceKind) {
    let ink = art.color("ink");
    let (gold, cream, grey) = (art.color("gold"), art.color("cream"), art.color("grey_light"));
    title_backdrop(c, art, frame);
    let bob = ((frame / 20) % 2) as i32;
    big_text(c, 320 - big_width("GOLDS GAINS", 5) / 2, 4 + bob, "GOLDS GAINS", 5, gold, ink);
    big_text(c, 320 - big_width("NO WHEY OUT", 3) / 2, 46, "NO WHEY OUT", 3, cream, ink);
    centred(c, 71, "A CO-OP PUZZLE PLATFORMER FOR 1-4 GYM GOERS", grey, ink);
    c.text_outline(8, 8, concat!("V", env!("CARGO_PKG_VERSION")), grey, ink);
    let my = 85;
    centred_list(c, art, rows, sel, (220, my, 200));
    if !note.is_empty() {
        centred(c, my + rows.len() as i32 * ROW + 13, note, grey, ink);
    }
    heroes(c, art, frame);
    hint_centred(c, art, 346, &[(Act::UpDown, "CHOOSE"), (Act::Jump, "OK")], d, gold);
}

/// New game / load game: the three slots, and the overwrite prompt when `confirm` is up.
#[allow(clippy::too_many_arguments)]
pub fn slots(
    c: &mut Canvas,
    art: &Art,
    frame: u32,
    title: &str,
    cards: &[SlotCard],
    sel: usize,
    confirm: Option<usize>,
    d: DeviceKind,
) {
    let ink = art.color("ink");
    let (gold, cream, grey) = (art.color("gold"), art.color("cream"), art.color("grey_light"));
    title_backdrop(c, art, frame);
    dim(c, art, 150);
    heading(c, art, 22, title);
    let (x, w, h) = (130, 380, 52);
    for (k, s) in cards.iter().enumerate() {
        let y = 62 + k as i32 * (h + 10);
        c.fill_rect_a(x, y, w, h, ink, 220);
        let selected = k == sel;
        c.rect(x, y, w, h, if selected { gold } else { art.color("gold_dark") });
        if selected {
            c.rect(x + 1, y + 1, w - 2, h - 2, gold);
            c.text(x + 8, y + 8, ">", gold);
        }
        c.text_outline(x + 18, y + 8, &s.title, if selected { gold } else { cream }, ink);
        for (l, line) in s.lines.iter().enumerate() {
            let col = if s.empty {
                art.color("ink_soft")
            } else if l == 0 {
                cream
            } else {
                grey
            };
            c.text_outline(x + 18, y + 22 + l as i32 * 12, line, col, ink);
        }
    }
    heroes(c, art, frame);
    if let Some(csel) = confirm {
        let (mx, my, mw, mh) = (170, 120, 300, 88);
        c.fill_rect_a(mx, my, mw, mh, ink, 240);
        c.rect(mx, my, mw, mh, gold);
        centred(
            c,
            my + 10,
            &format!("START OVER IN {}?", cards.get(sel).map(|s| s.title.as_str()).unwrap_or("")),
            gold,
            ink,
        );
        centred(c, my + 22, "ITS PROGRESS WILL BE LOST.", grey, ink);
        let rows: Vec<Row> = CONFIRM_ITEMS.iter().map(|s| Row::new(*s, Value::None)).collect();
        for (k, r) in rows.iter().enumerate() {
            let y = my + 40 + k as i32 * ROW;
            let tw = text_width(&r.label);
            if k == csel {
                c.panel(320 - 75, y, 150, ROW - 2, gold, ink);
                c.text(320 - tw / 2, y + 3, &r.label, ink);
            } else {
                c.text(320 - tw / 2, y + 3, &r.label, cream);
            }
        }
    }
    hint_centred(c, art, 346, &[(Act::UpDown, "CHOOSE"), (Act::Jump, "OK"), (Act::Pause, "BACK")], d, gold);
}

/// How many rooms the room list shows at once.
pub const ROOMS_SHOWN: usize = 14;

/// The rooms a slot has reached, scrolling to keep `sel` in view.
#[allow(clippy::too_many_arguments)]
pub fn pick_list(
    c: &mut Canvas,
    art: &Art,
    frame: u32,
    title: &str,
    subtitle: &str,
    rows: &[Row],
    sel: usize,
    d: DeviceKind,
) {
    let ink = art.color("ink");
    let (gold, cream) = (art.color("gold"), art.color("cream"));
    title_backdrop(c, art, frame);
    dim(c, art, 150);
    heading(c, art, 12, title);
    centred(c, 40, subtitle, cream, ink);
    let top = sel.saturating_sub(ROOMS_SHOWN / 2).min(rows.len().saturating_sub(ROOMS_SHOWN));
    let shown = &rows[top..rows.len().min(top + ROOMS_SHOWN)];
    let (x, y, w) = (140, 54, 360);
    value_list(c, art, shown, sel - top, (x, y, w), d);
    let bottom = y + shown.len() as i32 * ROW + 8;
    if top > 0 {
        for k in 0..3 {
            c.fill_rect(318 + k, y - 3 - k, 5 - 2 * k, 1, gold);
        }
    }
    if top + shown.len() < rows.len() {
        for k in 0..3 {
            c.fill_rect(318 + k, bottom + 2 + k, 5 - 2 * k, 1, gold);
        }
    }
    hint_centred(c, art, 346, &[(Act::UpDown, "CHOOSE"), (Act::Jump, "PLAY"), (Act::Pause, "BACK")], d, gold);
}

/// Where an options screen is drawn: over the title, or over the paused room.
pub fn backdrop(c: &mut Canvas, art: &Art, frame: u32, over_title: bool) {
    if over_title {
        title_backdrop(c, art, frame);
        dim(c, art, 170);
    } else {
        dim(c, art, 210);
    }
}

/// Options: volumes, accessibility, window and controls. `note` explains the selected row.
pub fn options(c: &mut Canvas, art: &Art, rows: &[Row], sel: usize, note: &str, d: DeviceKind) {
    let (ink, grey) = (art.color("ink"), art.color("grey_light"));
    heading(c, art, 12, "OPTIONS");
    let (y, w) = (44, 320);
    value_list(c, art, rows, sel, (320 - w / 2, y, w), d);
    if !note.is_empty() {
        centred(c, y + rows.len() as i32 * ROW + 13, note, grey, ink);
    }
    let pills = [(Act::UpDown, "CHOOSE"), (Act::LeftRight, "CHANGE"), (Act::Jump, "OK"), (Act::Pause, "BACK")];
    hint_centred(c, art, 346, &pills, d, art.color("gold"));
}

/// Rebinding `kind`'s controls. While `capture` is set the selected row waits for a key.
#[allow(clippy::too_many_arguments)]
pub fn remap(
    c: &mut Canvas,
    art: &Art,
    frame: u32,
    kind: DeviceKind,
    rows: &[Row],
    sel: usize,
    capture: bool,
    d: DeviceKind,
) {
    let ink = art.color("ink");
    let (gold, cream, grey) = (art.color("gold"), art.color("cream"), art.color("grey_light"));
    heading(c, art, 8, "CONTROLS");
    centred(c, 34, kind.name(), cream, ink);
    let mut rows = rows.to_vec();
    if capture && let Some(r) = rows.get_mut(sel) {
        let ask = if kind == DeviceKind::Pad { "PRESS A BUTTON" } else { "PRESS A KEY" };
        r.value = Value::Text(if (frame / 20).is_multiple_of(2) { ask.into() } else { String::new() });
    }
    let (y, w) = (46, 340);
    value_list(c, art, &rows, sel, (320 - w / 2, y, w), kind);
    let ny = y + rows.len() as i32 * ROW + 14;
    let fixed = if kind == DeviceKind::Pad {
        "THE D-PAD, LEFT STICK AND START ALWAYS STAY THE SAME."
    } else {
        "ENTER, ESC AND BACKSPACE ARE SHARED BY EVERY KEYBOARD."
    };
    centred(c, ny, fixed, grey, ink);
    if capture {
        let ask = if kind == DeviceKind::Pad { "NEW BUTTON?" } else { "NEW KEY?" };
        let cancel = if kind == DeviceKind::Pad { "CANCEL (OR START)" } else { "CANCEL" };
        let tw = text_width(ask) + 10 + glyph::hint_row_width(&[(Act::Pause, cancel)], d);
        let x = W as i32 / 2 - tw / 2;
        c.text_outline(x, 346, ask, gold, ink);
        glyph::hint_row(c, art, (x + text_width(ask) + 10, 346), &[(Act::Pause, cancel)], d, gold);
    } else {
        hint_centred(c, art, 346, &[(Act::UpDown, "CHOOSE"), (Act::Jump, "OK"), (Act::Pause, "BACK")], d, gold);
    }
}

/// The online lobby: the code to share and who's here.
pub struct OnlineLobby<'a> {
    pub code: &'a str,
    /// What's going on with the connection.
    pub note: &'a str,
    /// Each seat's hero; `None` is an empty seat.
    pub seats: [Option<usize>; 4],
    /// This screen's own seat. Seat 0 is the host.
    pub me: usize,
    pub room: &'a str,
    /// Round-trip time in ms and whether the link is direct, by seat.
    pub paths: [Option<(u32, bool)>; 4],
    pub paused: bool,
}

pub fn online_lobby(c: &mut Canvas, art: &Art, frame: u32, l: &OnlineLobby, d: DeviceKind) {
    let ink = art.color("ink");
    let (gold, cream, grey) = (art.color("gold"), art.color("cream"), art.color("grey_light"));
    title_backdrop(c, art, frame);
    heading(c, art, 10, if l.paused { "ONLINE PLAYERS" } else { "PLAY ONLINE" });
    panel(c, art, (130, 42, 380, 190));
    centred(c, 50, "ROOM CODE", grey, ink);
    big_text(c, 320 - big_width(l.code, 4) / 2, 62, l.code, 4, gold, ink);
    centred(c, 102, l.note, grey, ink);
    for (s, hero) in l.seats.iter().enumerate() {
        let y = 122 + s as i32 * 15;
        c.panel(148, y - 2, 20, 11, PLAYER_COLORS[s], ink);
        c.text(152, y, &format!("P{}", s + 1), ink);
        let Some(h) = hero else {
            c.text(176, y, "OPEN", art.color("ink_soft"));
            continue;
        };
        let who = match (s == l.me, s == 0) {
            (true, true) => "YOU (HOST)",
            (true, false) => "YOU",
            (false, true) => "HOST",
            _ => "FRIEND",
        };
        c.text_outline(176, y, who, if s == l.me { cream } else { grey }, ink);
        let mut x = 260;
        if s == l.me && !l.paused {
            x += glyph::keycap(c, art, x, y, d, Act::LeftRight) + 5;
        }
        c.text_outline(x, y, HERO_NAMES[*h], cream, ink);
        if let Some((ms, direct)) = l.paths[s] {
            let path = if direct { "DIRECT" } else { "RELAY" };
            let label = format!("{path}  {ms} MS");
            c.text_outline(492 - text_width(&label), y, &label, art.color("teal"), ink);
        }
    }
    let host = l.me == 0 && !l.paused;
    let rw = text_width(l.room) + if host { 8 + glyph::keycap_width(d, Act::UpDown) } else { 0 };
    c.text_outline(320 - rw / 2, 192, l.room, cream, ink);
    if l.paused {
        centred(c, 214, "MS IS THE ROUND TRIP BETWEEN HOST AND GUEST.", grey, ink);
    } else if host {
        glyph::keycap(c, art, 320 - rw / 2 + text_width(l.room) + 8, 192, d, Act::UpDown);
        hint_centred(c, art, 214, &[(Act::Jump, "START"), (Act::Interact, "HELP AND CONTROLS")], d, gold);
    } else {
        centred(c, 206, "THE HOST PICKS THE ROOM AND STARTS", grey, ink);
        hint_centred(c, art, 218, &[(Act::Interact, "HELP AND CONTROLS")], d, gold);
    }
    heroes(c, art, frame);
    for (s, hero) in l.seats.iter().enumerate() {
        if let Some(h) = hero {
            let x = 200 + *h as i32 * 80;
            c.panel(x - 10, 252, 20, 11, PLAYER_COLORS[s], ink);
            c.text(x - 6, 254, &format!("P{}", s + 1), ink);
        }
    }
    let back = if l.paused {
        "BACK"
    } else if host {
        "CLOSE THE ROOM"
    } else {
        "LEAVE"
    };
    hint_centred(c, art, 346, &[(Act::Pause, back)], d, gold);
}

/// Typing in a room code (`code` is what's typed so far), or waiting to get in.
pub fn join_online(c: &mut Canvas, art: &Art, frame: u32, code: &str, waiting: Option<&str>, d: DeviceKind) {
    let ink = art.color("ink");
    let (gold, cream, grey) = (art.color("gold"), art.color("cream"), art.color("grey_light"));
    title_backdrop(c, art, frame);
    heading(c, art, 30, "JOIN ONLINE");
    panel(c, art, (130, 90, 380, 110));
    centred(c, 102, "ROOM CODE", grey, ink);
    let mut shown: String = code.chars().chain(std::iter::repeat('_')).take(8).collect();
    shown.insert(4, '-');
    big_text(c, 320 - big_width(&shown, 4) / 2, 118, &shown, 4, gold, ink);
    if let Some(w) = waiting {
        let dots = ".".repeat((frame / 20 % 4) as usize);
        let x = 320 - text_width(w) / 2;
        c.text_outline(x, 172, &format!("{w}{dots}"), cream, ink);
    } else if d == DeviceKind::Pad {
        hint_centred(c, art, 172, &[(Act::UpDown, "CHANGE"), (Act::LeftRight, "BACK / NEXT")], d, cream);
    } else {
        centred(c, 166, "TYPE THE CODE YOUR FRIEND'S SCREEN SHOWS.", cream, ink);
        centred(c, 180, "BACKSPACE FIXES MISTAKES. ENTER JOINS.", grey, ink);
    }
    heroes(c, art, frame);
    let hints: &[(Act, &str)] = if waiting.is_none() && d == DeviceKind::Pad {
        &[(Act::Jump, "JOIN"), (Act::Pause, "BACK")]
    } else {
        &[(Act::Pause, "BACK")]
    };
    hint_centred(c, art, 346, hints, d, gold);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slider_and_keys_fit_beside_the_longest_labels() {
        // Options: label at x+22, slider (10 pips + number) right-aligned at x+w-12.
        let label = text_width("CONTROLS: KEYBOARD D");
        assert!(22 + label + 8 + 10 * 6 + 6 + text_width("10") <= 320 - 12);
        // Remap: the longest label beside three keycaps of the widest names.
        let label = text_width("RESET ROOM (HOLD)");
        let caps: i32 =
            ["NUM5", "NUM2", "SELECT"].iter().map(|s| glyph::keycap_text_width(DeviceKind::KeysD, s) + 3).sum();
        assert!(22 + label + 8 + caps <= 340 - 12, "{label} + {caps}");
        assert!(text_width("THE D-PAD, LEFT STICK AND START ALWAYS STAY THE SAME.") < W as i32 - 20);
    }
}
