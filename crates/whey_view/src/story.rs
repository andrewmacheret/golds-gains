//! Story scenes: the dialog box with portraits, Andead's pictograms and the storyboard
//! panels, in the same ink-and-gold style as the menus.

use whey_art::canvas::{text_width, wrap};
use whey_art::{Art, Blit, Canvas};

use crate::glyph::{Act, DeviceKind};
use crate::scene::draw_sprite_centred;
use crate::ui::{big_text, big_width, hint_centred};
use crate::{W, draw_sprite};

/// Storyboard panels scenes can show (`panel: "..."` in assets/scenes.ron).
pub const PANELS: &[&str] = &["table", "roll", "whisk", "lobby", "stairs", "home"];

/// Width of the dialog text, for wrapping.
pub const TEXT_W: i32 = 500;
const TEXT_X: i32 = 100;
const BOX: (i32, i32, i32, i32) = (24, 266, 592, 74);
/// Ticks between pictograms popping up.
pub const PICTO_TICKS: u32 = 10;

/// One line of dialog, as far as it has typed.
pub struct Dialog<'a> {
    /// The name tag; empty for the narrator.
    pub name: &'a str,
    pub portrait: &'a str,
    pub text: &'a str,
    /// Shown instead of the text (Andead).
    pub pictos: &'a [String],
    /// Characters of `text` typed so far.
    pub shown: usize,
    /// Ticks since the line started.
    pub t: u32,
    pub device: DeviceKind,
}

/// The dialog box along the bottom of the screen.
pub fn dialog(c: &mut Canvas, art: &Art, frame: u32, d: &Dialog) {
    let (ink, gold, cream) = (art.color("ink"), art.color("gold"), art.color("cream"));
    let grey = art.color("grey_light");
    let (bx, by, bw, bh) = BOX;
    c.fill_rect_a(bx, by, bw, bh, ink, 235);
    c.rect(bx, by, bw, bh, art.color("gold_dark"));
    c.rect(bx + 1, by + 1, bw - 2, bh - 2, ink);
    let narrator = d.name.is_empty();
    let text_x = if narrator { bx + 20 } else { TEXT_X };
    if !narrator {
        let (fx, fy) = (bx + 10, by + 13);
        c.panel(fx, fy, 50, 50, art.color("bg_mid"), gold);
        // Busts draw at 2x; full-body sprites (bosses' idles) shrink to fit the frame.
        let big = art.sprite(d.portrait).map_or(0, |s| s.frames.iter().map(|f| f.w.max(f.h)).max().unwrap_or(0));
        let scale = if big <= 23 { 200 } else { (4600 / big.max(1)).min(100) as i32 };
        draw_sprite_centred(
            c,
            art,
            d.portrait,
            frame,
            fx + 25,
            fy + 25,
            &Blit { sx: scale, sy: scale, ..Blit::default() },
        );
        let tw = text_width(d.name);
        c.panel(bx + 8, by - 9, tw + 10, 12, gold, ink);
        c.text(bx + 13, by - 7, d.name, ink);
    }
    let done = if d.pictos.is_empty() {
        let mut left = d.shown;
        let col = if narrator { grey } else { cream };
        for (k, line) in wrap(d.text, TEXT_W).iter().take(5).enumerate() {
            let n = line.chars().count().min(left);
            left -= n;
            let part: String = line.chars().take(n).collect();
            c.text(text_x, by + 10 + k as i32 * 12, &part, col);
        }
        d.shown >= d.text.chars().count()
    } else {
        pictos(c, art, d.pictos, d.t, (text_x, by + 14));
        d.t >= d.pictos.len() as u32 * PICTO_TICKS
    };
    if done && (frame / 16).is_multiple_of(2) {
        let (x, y) = (bx + bw - 16, by + bh - 11);
        for k in 0..4 {
            c.fill_rect(x + k, y + k, 7 - 2 * k, 1, gold);
        }
    }
    hint_centred(c, art, 346, &[(Act::Jump, "NEXT"), (Act::Pause, "SKIP SCENE")], d.device, gold);
}

/// Andead's pictograms on a cream card, popping up one by one.
fn pictos(c: &mut Canvas, art: &Art, names: &[String], t: u32, (x, y): (i32, i32)) {
    let (ink, cream) = (art.color("ink"), art.color("cream"));
    let shown = (t / PICTO_TICKS + 1).min(names.len() as u32) as usize;
    let w = names.len() as i32 * 40 + 8;
    c.panel(x, y, w, 46, cream, ink);
    for (k, name) in names.iter().take(shown).enumerate() {
        let age = t.saturating_sub(k as u32 * PICTO_TICKS);
        let pop = if age < 4 { 400 } else { 300 };
        let cx = x + 24 + k as i32 * 40;
        let o = Blit { sx: pop, sy: pop, ..Blit::default() };
        draw_sprite_centred(c, art, &format!("picto.{name}"), 0, cx, y + 23, &o);
    }
}

/// Where panels go on screen, and their size before doubling.
const PANEL_AT: (i32, i32) = (80, 22);
const PANEL_SIZE: (usize, usize) = (240, 114);

/// A storyboard panel, `t` ticks after it came up: drawn at 1x, then doubled into a frame.
pub fn panel(c: &mut Canvas, art: &Art, name: &str, t: u32) {
    c.clear(art.color("bg_deep"));
    let mut p = Canvas::new(PANEL_SIZE.0, PANEL_SIZE.1);
    match name {
        "table" => table(&mut p, art, t),
        "roll" => roll(&mut p, art, t),
        "whisk" => whisk(&mut p, art, t),
        "lobby" => lobby(&mut p, art, t),
        "stairs" => stairs(&mut p, art, t),
        "home" => home(&mut p, art, t),
        _ => p.clear(art.color("bg_mid")),
    }
    let big = p.scaled(2);
    let (ox, oy) = PANEL_AT;
    for y in 0..big.h {
        for x in 0..big.w {
            c.put(ox + x as i32, oy + y as i32, big.px[y * big.w + x]);
        }
    }
    let (w, h) = (big.w as i32, big.h as i32);
    c.rect(ox - 2, oy - 2, w + 4, h + 4, art.color("ink"));
    c.rect(ox - 3, oy - 3, w + 6, h + 6, art.color("gold_dark"));
    overlay(c, art, name, t);
}

/// Big lettering drawn over the doubled panel, so it stays crisp.
fn overlay(c: &mut Canvas, art: &Art, name: &str, t: u32) {
    let (ink, gold) = (art.color("ink"), art.color("gold"));
    let oy = PANEL_AT.1;
    match name {
        "roll" if t >= ROLL_TICKS => {
            let s = "NAT 20!";
            let k = if t < ROLL_TICKS + 6 { 5 } else { 4 };
            big_text(c, W as i32 / 2 - big_width(s, k) / 2, oy + 12, s, k, gold, ink);
        }
        "lobby" => {
            let s = "GOLDS GAINS GYM";
            let lit = t < 20 && (t / 3) % 2 == 1;
            let col = if lit { art.color("ink_soft") } else { gold };
            let (sw, x) = (big_width(s, 2) + 16, W as i32 / 2 - big_width(s, 2) / 2);
            c.panel(x - 8, oy + 8, sw, 24, ink, art.color("pink"));
            big_text(c, x, oy + 13, s, 2, col, ink);
        }
        _ => {}
    }
}

fn floor(p: &mut Canvas, art: &Art, y: i32) {
    for tx in 0..16 {
        draw_sprite(p, art, "tile.top", 0, tx * 16, y, &Blit::default());
        draw_sprite(p, art, "tile.fill", 0, tx * 16, y + 16, &Blit::default());
    }
}

const FRIENDS: [&str; 4] = ["cut.friend.a", "cut.friend.b", "cut.friend.c", "cut.friend.d"];

/// Friday night: four friends at the kitchen table.
fn table(p: &mut Canvas, art: &Art, t: u32) {
    kitchen(p, art, t, false);
}

/// The kitchen table, at night or (`dawn`) the morning after.
fn kitchen(p: &mut Canvas, art: &Art, t: u32, dawn: bool) {
    let (ink, cream) = (art.color("ink"), art.color("cream"));
    p.clear(art.color("bg_mid"));
    // A window with the moon, or the sun coming up.
    if dawn {
        p.panel(14, 12, 34, 30, art.color("pink"), art.color("brown"));
        p.disc(24, 40, 8, art.color("gold"), 255);
    } else {
        p.panel(14, 12, 34, 30, art.color("bg_deep"), art.color("brown"));
        p.disc(38, 22, 5, cream, 255);
    }
    p.fill_rect(31, 12, 1, 30, art.color("brown"));
    // The lamp and its pool of light.
    p.line(120, 0, 120, 14, ink);
    p.disc(120, 60, 64, art.color("gold"), 40);
    p.fill_rect(110, 14, 21, 6, art.color("teal"));
    p.disc(120, 21, 3, cream, 255);
    for (k, name) in FRIENDS.iter().enumerate() {
        let bob = ((t / 24 + k as u32) % 2) as i32;
        let big = Blit { sx: 200, sy: 200, ..Blit::default() };
        draw_sprite(p, art, name, 0, 46 + k as i32 * 48, 96 - bob, &big);
    }
    // The DM screen in front of Andrew.
    p.panel(176, 80, 30, 10, art.color("purple"), ink);
    p.text(184, 81, "DM", art.color("gold"));
    // The table and its snacks.
    p.fill_rect(0, 88, 240, 26, art.color("brown"));
    p.fill_rect(0, 88, 240, 2, art.color("orange"));
    p.fill_rect(0, 111, 240, 3, ink);
    for (k, x) in [34, 80, 126].iter().enumerate() {
        p.panel(*x, 93, 18, 11, cream, ink);
        p.fill_rect(x + 3, 96, 10 - k as i32 * 2, 1, ink);
        p.fill_rect(x + 3, 99, 8, 1, ink);
    }
    draw_sprite(p, art, "cola", 0, 66, 104, &Blit::default());
    draw_sprite(p, art, "cut.pizza", 0, 160, 106, &Blit::default());
    draw_sprite(p, art, "drumstick", 0, 214, 106, &Blit::default());
    for (k, col) in ["red", "teal", "purple", "gold"].iter().enumerate() {
        p.panel(106 + k as i32 * 6, 104, 4, 4, art.color(col), ink);
    }
}

/// Ticks the dice tumble before they land.
pub const ROLL_TICKS: u32 = 50;

/// Four d20s clatter across the table and all land on 20.
fn roll(p: &mut Canvas, art: &Art, t: u32) {
    let ink = art.color("ink");
    p.clear(art.color("brown"));
    for k in 0..6 {
        p.fill_rect(0, 18 + k * 18, 240, 1, art.color("orange"));
    }
    let landed = t >= ROLL_TICKS;
    if landed && t < ROLL_TICKS + 8 {
        p.fill_rect_a(0, 0, 240, 114, art.color("cream"), 160);
    }
    for k in 0..4i32 {
        let end_x = 48 + k * 48;
        let (x, y, rot) = if landed {
            (end_x, 72, 0)
        } else {
            let f = t as i32;
            let x = end_x - (ROLL_TICKS as i32 - f) * (2 + k % 2);
            let bounce = ((f * 9 + k * 40) % 60 - 30).abs() / 2;
            (x, 72 - 15 + bounce, f * (17 + k * 5))
        };
        let o = Blit { rot, ..Blit::default() };
        draw_sprite_centred(p, art, "cut.d20", 0, x, y, &o);
        if landed {
            p.text(x - 5, y - 3, "20", ink);
        }
    }
}

/// The table tilts and everything spins into a gold whirl.
fn whisk(p: &mut Canvas, art: &Art, t: u32) {
    p.clear(art.color("bg_deep"));
    let (cx, cy) = (120, 57);
    for k in 0..8 {
        let r = ((k * 12 + t as i32 * 2) % 96) + 2;
        let col = if k % 2 == 0 { art.color("gold") } else { art.color("purple") };
        p.ring(cx, cy, r, col, 200);
    }
    for (k, name) in FRIENDS.iter().enumerate() {
        let a = (t as f32 * 0.08) + k as f32 * std::f32::consts::FRAC_PI_2;
        let r = (60.0 - t as f32 * 0.5).max(4.0);
        let (x, y) = (cx + (a.cos() * r) as i32, cy + (a.sin() * r * 0.6) as i32);
        let s = (100 - t as i32).clamp(30, 100);
        let o = Blit { rot: t as i32 * 12 + k as i32 * 90, sx: s, sy: s, ..Blit::default() };
        draw_sprite_centred(p, art, name, 0, x, y, &o);
    }
    for k in 0..4u32 {
        let o = Blit { rot: (t * 7 + k * 90) as i32, ..Blit::default() };
        draw_sprite_centred(p, art, "cut.d20", 0, cx, cy, &o);
    }
    let flash = (t.saturating_sub(40) * 6).min(230) as u8;
    p.fill_rect_a(0, 0, 240, 114, art.color("cream"), flash);
}

/// They wake on the gym lobby floor; Flo waits behind the desk.
fn lobby(p: &mut Canvas, art: &Art, t: u32) {
    p.clear(art.color("bg_deep"));
    for ty in 0..6 {
        for tx in 0..15 {
            draw_sprite(p, art, "bg.wall", 0, tx * 16, ty * 16, &Blit::default());
        }
    }
    draw_sprite(p, art, "bg.banner", t, 12, 16, &Blit::default());
    // Above Flo's desk, in what she insists is paint.
    draw_sprite(p, art, "bg.climb_or_die", t, 85, 17, &Blit::default());
    draw_sprite(p, art, "bg.rack", 0, 222, 96, &Blit::default());
    floor(p, art, 96);
    draw_sprite(p, art, "flo.idle", t, 190, 95, &Blit::flip(true));
    let awake = t >= 30;
    for (k, hero) in ["uruk", "andead", "felyna", "otto"].iter().enumerate() {
        let pose = if awake || k == 1 { "idle" } else { "down" };
        draw_sprite(p, art, &format!("{hero}.{pose}"), t + k as u32 * 11, 30 + k as i32 * 34, 95, &Blit::default());
    }
    if t < 12 {
        p.fill_rect_a(0, 0, 240, 114, art.color("cream"), (230 - t * 19) as u8);
    }
}

/// The fallen minions wave the heroes off as they climb the stairs to a glowing exit.
fn stairs(p: &mut Canvas, art: &Art, t: u32) {
    p.clear(art.color("bg_deep"));
    for ty in 0..6 {
        for tx in 0..15 {
            draw_sprite(p, art, "bg.wall", 0, tx * 16, ty * 16, &Blit::default());
        }
    }
    floor(p, art, 96);
    // Five steps up to the door.
    for k in 0..5 {
        let (x, y) = (100 + k * 26, 96 - (k + 1) * 13);
        p.fill_rect(x, y, 240 - x, 96 - y, art.color("brown_dark"));
        p.fill_rect(x, y, 240 - x, 2, art.color("orange"));
    }
    p.disc(220, 18, 30, art.color("gold"), 50);
    p.panel(206, 3, 28, 28, art.color("cream"), art.color("gold_dark"));
    p.text(211, 13, "EXIT", art.color("ink"));
    for (k, who) in ["rat.idle", "skel.idle", "salmonleena.idle"].iter().enumerate() {
        let wave = ((t / 10 + k as u32) % 2) as i32;
        draw_sprite(p, art, who, t, 14 + k as i32 * 24, 95 - wave, &Blit::default());
    }
    for (k, hero) in ["uruk", "andead", "felyna", "otto"].iter().enumerate() {
        let x = 86 + (t as i32 * 2 / 3 - k as i32 * 18).max(0);
        if x >= 194 {
            continue; // through the door
        }
        let y = if x < 100 { 95 } else { 95 - ((x - 100) / 26 + 1).min(5) * 13 };
        draw_sprite(p, art, &format!("{hero}.idle"), t + k as u32 * 7, x, y, &Blit::default());
    }
}

/// Back at the kitchen table, as the sun comes up, four d20s still showing 20.
fn home(p: &mut Canvas, art: &Art, t: u32) {
    kitchen(p, art, t, true);
    if t < 12 {
        p.fill_rect_a(0, 0, 240, 114, art.color("cream"), (230 - t * 19) as u8);
    }
}

/// Ticks per pixel the credits scroll.
const CREDITS_SPEED: u32 = 2;

fn credit_height(line: &str) -> i32 {
    match line {
        "" => 10,
        l if l.starts_with("# ") => 26,
        _ => 13,
    }
}

/// Ticks until the credits have rolled up to their last line.
pub fn credits_len(lines: &[String]) -> u32 {
    let h: i32 = lines.iter().map(|l| credit_height(l)).sum();
    (h + crate::H as i32 / 2) as u32 * CREDITS_SPEED
}

/// The credits roll, `t` ticks in: `# ` lines are gold headings, the rest cream, and an
/// empty line is a gap. Holds on the last line once it reaches the middle of the screen.
pub fn credits(c: &mut Canvas, art: &Art, lines: &[String], t: u32, device: DeviceKind) {
    let (ink, gold, cream) = (art.color("ink"), art.color("gold"), art.color("cream"));
    c.clear(art.color("bg_deep"));
    let scroll = (t.min(credits_len(lines)) / CREDITS_SPEED) as i32;
    let mut y = crate::H as i32 - scroll;
    for line in lines {
        let h = credit_height(line);
        if y > -h && y < crate::H as i32 {
            if let Some(head) = line.strip_prefix("# ") {
                big_text(c, W as i32 / 2 - big_width(head, 2) / 2, y + 6, head, 2, gold, ink);
            } else {
                c.text(W as i32 / 2 - text_width(line) / 2, y, line, cream);
            }
        }
        y += h;
    }
    let done = t >= credits_len(lines);
    let hints: &[(Act, &str)] = if done { &[(Act::Jump, "TITLE")] } else { &[(Act::Pause, "SKIP")] };
    c.fill_rect_a(0, 340, W as i32, 20, ink, 220);
    hint_centred(c, art, 346, hints, device, gold);
}
