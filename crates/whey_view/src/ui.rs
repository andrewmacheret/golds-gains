//! HUD and full-screen cards (title, banner, pause, clear, end).

use whey_art::{Art, Blit, Canvas, Rgba, font};
use whey_sim::body::{CLIPPY, Form, Kind, PETE};
use whey_sim::heroes::{ANDEAD, FELYNA, OTTO, URUK};
use whey_sim::room::RoomDef;
use whey_sim::world::Charge;
use whey_sim::{Ability, World};

use crate::glyph::{self, Act, DeviceKind};
use crate::scene::{draw_sprite_centred, hero_base};
use crate::{CARD_OUT_TICKS, Card, H, Hud, PLAYER_COLORS, W, draw_sprite, help};

pub const HERO_NAMES: [&str; 4] = ["URUK", "ANDEAD", "FELYNA", "OTTO"];

/// Text scaled up `k` times, with a 1-step ink outline.
pub fn big_text(c: &mut Canvas, x: i32, y: i32, s: &str, k: i32, col: Rgba, outline: Rgba) {
    for pass in 0..2 {
        let mut cx = x;
        for ch in s.chars() {
            let g = font::glyph(ch);
            for (row, bits) in g.iter().enumerate() {
                for colm in 0..font::GLYPH_W {
                    if bits & (1 << (font::GLYPH_W - 1 - colm)) == 0 {
                        continue;
                    }
                    let (px, py) = (cx + colm as i32 * k, y + row as i32 * k);
                    if pass == 0 {
                        c.fill_rect(px - k / 2, py - k / 2, k + k, k + k, outline);
                    } else {
                        c.fill_rect(px, py, k, k, col);
                    }
                }
            }
            cx += font::ADVANCE * k;
        }
    }
}

pub fn big_width(s: &str, k: i32) -> i32 {
    s.chars().count() as i32 * font::ADVANCE * k - k
}

pub(crate) fn centred(c: &mut Canvas, y: i32, s: &str, col: Rgba, outline: Rgba) {
    let tw = whey_art::canvas::text_width(s);
    c.text_outline(W as i32 / 2 - tw / 2, y, s, col, outline);
}

pub(crate) fn dim(c: &mut Canvas, art: &Art, alpha: u8) {
    c.fill_rect_a(0, 0, W as i32, H as i32, art.color("bg_deep"), alpha);
}

fn pips(c: &mut Canvas, art: &Art, (x, y): (i32, i32), (have, max): (i32, i32), (full, empty): (&str, &str)) -> i32 {
    let mut cx = x;
    for k in 0..max {
        let name = if k < have { full } else { empty };
        if !draw_sprite_centred(c, art, name, 0, cx + 3, y + 3, &Blit::default()) {
            let col = if k < have { art.color("red") } else { art.color("ink_soft") };
            c.fill_rect(cx, y, 6, 6, col);
        }
        cx += 8;
    }
    cx
}

/// Each hero's resource pip icon.
pub const PIP_ICONS: [&str; 4] = ["hud.charge", "hud.rage", "hud.gas", "hud.battery"];

/// The four hero cards across the top of the screen: name, who plays them and a status
/// word on top; the resource pip below.
pub fn hero_cards(c: &mut Canvas, art: &Art, w: &World, hud: &Hud) {
    let ink = art.color("ink");
    for h in 0..4 {
        let (x, y, cw, ch) = (4 + h as i32 * 159, 2, 154, 22);
        let claimed = hud.players[h];
        c.fill_rect_a(x, y, cw, ch, ink, 190);
        let border = claimed.map(|p| PLAYER_COLORS[p as usize % 4]).unwrap_or(art.color("ink_soft"));
        c.rect(x, y, cw, ch, border);
        let portrait = format!("portrait.{}", hero_base(h));
        let o = if claimed.is_some() { Blit::default() } else { Blit { alpha: 150, ..Default::default() } };
        draw_sprite_centred(c, art, &portrait, 0, x + 11, y + 11, &o);
        let name_col = if claimed.is_some() { art.color("cream") } else { art.color("grey") };
        let nx = x + 22;
        let name_end = nx + c.text(nx, y + 3, HERO_NAMES[h], name_col);
        if let Some(p) = claimed {
            let tag = format!("P{}", p + 1);
            let tw = whey_art::canvas::text_width(&tag);
            let col = PLAYER_COLORS[p as usize % 4];
            c.panel(x + cw - tw - 8, y + 2, tw + 6, 10, col, ink);
            c.text(x + cw - tw - 5, y + 3, &tag, ink);
        }
        let hs = &w.heroes[h];
        let icon = PIP_ICONS[h];
        pips(c, art, (nx, y + 13), (hs.pips as i32, whey_sim::world::PIP_MAX as i32), (icon, &format!("{icon}.empty")));
        let (status, col) = hero_status(art, w, h, claimed.is_some());
        if !status.is_empty() {
            c.text(name_end + 5, y + 3, &status, col);
        }
    }
}

fn hero_status(art: &Art, w: &World, h: usize, claimed: bool) -> (String, Rgba) {
    let hs = &w.heroes[h];
    if hs.downed {
        return ("DOWN".into(), art.color("red"));
    }
    match h {
        URUK if hs.crashed => ("CRASH".into(), art.color("red")),
        URUK if hs.haste > 0 => (format!("PRE x{}", hs.haste), art.color("gold")),
        ANDEAD if hs.charge != Charge::Idle => ("CHARGE!".into(), art.color("red")),
        ANDEAD if hs.hauling => ("HAULING".into(), art.color("gold")),
        ANDEAD if hs.hooked.is_some() => ("HOOKED".into(), art.color("gold")),
        ANDEAD if hs.braced => ("BRACED".into(), art.color("gold")),
        ANDEAD if !claimed && !hs.anchored => ("FOLLOW".into(), art.color("grey_light")),
        FELYNA if hs.familiar => ("JIMOTHY".into(), art.color("gas")),
        FELYNA if w.bodies[PETE].alive => ("PETE".into(), art.color("gas")),
        FELYNA if hs.form != Form::Elf => (hs.form.name().to_uppercase(), art.color("gas")),
        OTTO if hs.fleeing => ("NOPE!".into(), art.color("red")),
        OTTO if hs.frozen.is_some() => ("FROZEN".into(), art.color("blue")),
        _ => (String::new(), art.color("cream")),
    }
}

/// A bottom-row entry: button, short name, and whether it costs the hero's pip.
pub type Key = (Act, &'static str, bool);

mod keys {
    use super::Key;
    use crate::glyph::Act::*;
    pub const SET_DOWN: &[Key] = &[(Interact, "SET DOWN", false)];
    pub const CARRY: &[Key] = &[(Interact, "THROW", false), (UpDown, "POWER", false)];
    pub const CLIMB: &[Key] = &[(UpDown, "CLIMB", false), (LeftRight, "STEP OFF", false)];
    pub const URUK: &[Key] = &[
        (Attack, "CHALK", true),
        (A1, "AURA", true),
        (A2, "COMMAND", false),
        (A3, "PITCH", false),
        (Interact, "SPOT ME", false),
    ];
    pub const BRACED: &[Key] = &[(A1, "STAND UP", false)];
    pub const ANDEAD: &[Key] = &[(Attack, "SMASH", true), (A1, "BACK DAY", false), (Interact, "LEVER", false)];
    pub const HOOK: &[Key] = &[(Interact, "HOOK CRATE", false), (Attack, "SMASH", true), (A1, "BACK DAY", false)];
    pub const HOOKED: &[Key] = &[(LeftRight, "DRAG / PUSH", false), (Interact, "LET GO", false)];
    pub const HAUL: &[Key] = &[(Interact, "HAUL URUK", false), (Attack, "SMASH", true), (A1, "BACK DAY", false)];
    pub const HAULING: &[Key] = &[(LeftRight, "DRAG TO HIS REFILL", false), (Interact, "LET GO", false)];
    pub const DOWNED: &[Key] = &[(Jump, "HOLD: BACK TO START", false)];
    pub const SWAP_JIM: &[Key] =
        &[(Move, "JIMOTHY", false), (Interact, "USE", false), (A2, "TELEFART", true), (A3, "RECALL", false)];
    pub const JIMOTHY: &[Key] = &[(Move, "JIMOTHY", false), (Interact, "USE", false), (A3, "RECALL", false)];
    pub const ELF: &[Key] = &[
        (Attack, "BELCH", true),
        (A1, "FARTFLAME", true),
        (A2, "SLEEP GAS", true),
        (A3, "PANTHER", false),
        (Interact, "JIMOTHY", false),
    ];
    /// Felyna once she has Sweet Pete: DOWN + INTERACT calls him ("+" joins two keycaps).
    pub const ELF_PETE: &[Key] = &[
        (Attack, "BELCH", true),
        (A1, "FLAME", true),
        (A2, "SLEEP", true),
        (A3, "PANTHER", false),
        (Interact, "JIMOTHY", false),
        (Down, "+", false),
        (Interact, "PETE", false),
    ];
    pub const PETE: &[Key] = &[(Move, "STEER PETE", false), (A3, "RECALL", false)];
    pub const PANTHER: &[Key] = &[(Attack, "POUNCE", false), (A3, "ELF (TOOT!)", false)];
    pub const CLIPPY: &[Key] = &[(Move, "CLIPPY", false), (Interact, "USE", false), (A3, "RECALL", false)];
    pub const AIM: &[Key] = &[(LeftRight, "PICK A FRIEND, LET GO TO CAST", false)];
    pub const OTTO: &[Key] =
        &[(Attack, "SLICER", false), (A1, "SHEET", true), (A2, "FREEZE", true), (A3, "CLIPPY", true)];
    /// Otto facing a bone pile with the Staff: DOWN + A3 raises it.
    pub const STAFF: &[Key] = &[
        (Attack, "SLICER", false),
        (A1, "SHEET", true),
        (A2, "FREEZE", true),
        (A3, "CLIPPY", true),
        (Down, "+", false),
        (A3, "RAISE", true),
    ];
    #[cfg(test)]
    pub const ALL: [&[Key]; 22] = [
        SET_DOWN,
        CARRY,
        CLIMB,
        URUK,
        BRACED,
        ANDEAD,
        HAUL,
        HAULING,
        DOWNED,
        JIMOTHY,
        SWAP_JIM,
        ELF,
        PANTHER,
        CLIPPY,
        AIM,
        OTTO,
        ELF_PETE,
        PETE,
        HOOK,
        HOOKED,
        STAFF,
        &[],
    ];
}

/// The ability a bottom-row entry needs, if the campaign teaches it partway through.
fn needs(name: &str) -> Option<Ability> {
    Some(match name {
        "CHALK" => Ability::ChalkBullet,
        "SLEEP GAS" | "SLEEP" => Ability::SleepingGas,
        "SHEET" => Ability::ProtectSheet,
        "FREEZE" => Ability::FreezePanes,
        "PITCH" => Ability::MlmPitch,
        _ => return None,
    })
}

/// What a hero can do right now, for the bottom row, leaving out anything not learned yet.
pub fn hero_keys(w: &World, h: usize) -> Vec<Key> {
    let all = state_keys(w, h);
    all.iter().copied().filter(|(_, name, _)| needs(name).is_none_or(|a| w.knows(a))).collect()
}

/// Follows the hero's state: carrying, climbing, braced, hauling, Felyna's form, a familiar
/// out, or Otto aiming.
fn state_keys(w: &World, h: usize) -> &'static [Key] {
    let (hs, b) = (&w.heroes[h], &w.bodies[h]);
    if hs.downed && b.carried_by.is_none() {
        return keys::DOWNED;
    }
    if hs.downed || b.carried_by.is_some() {
        return &[];
    }
    if let Some(c) = b.carrying {
        return match w.bodies[c as usize].kind {
            Kind::Plate => keys::SET_DOWN,
            _ => keys::CARRY,
        };
    }
    if hs.climbing {
        return keys::CLIMB;
    }
    match h {
        URUK => keys::URUK,
        ANDEAD if hs.braced => keys::BRACED,
        ANDEAD if hs.hauling => keys::HAULING,
        ANDEAD if hs.hooked.is_some() => keys::HOOKED,
        ANDEAD if whey_sim::heroes::can_haul(w) => keys::HAUL,
        ANDEAD if w.knows(Ability::Meathooks) && whey_sim::heroes::hookable(w).is_some() => keys::HOOK,
        ANDEAD => keys::ANDEAD,
        FELYNA if hs.familiar && w.knows(Ability::Telefart) => keys::SWAP_JIM,
        FELYNA if hs.familiar => keys::JIMOTHY,
        FELYNA if w.bodies[PETE].alive => keys::PETE,
        FELYNA => match hs.form {
            Form::Elf if w.knows(Ability::Pete) => keys::ELF_PETE,
            Form::Elf => keys::ELF,
            Form::Panther => keys::PANTHER,
        },
        _ if w.bodies[CLIPPY].alive => keys::CLIPPY,
        _ if hs.aim.is_some() => keys::AIM,
        _ if w.knows(Ability::Staff) && whey_sim::heroes::bone_pile(w).is_some() => keys::STAFF,
        _ => keys::OTTO,
    }
}

fn menu_pills(hud: &Hud) -> Vec<(Act, &'static str)> {
    let mut items = vec![(Act::Pause, "MENU / HELP")];
    let playing = hud.players.iter().filter(|p| p.is_some()).count();
    if playing > 0 && playing < 4 {
        items.push((Act::Swap, "SWAP HERO"));
    }
    items
}

/// Width of the bottom row's contents.
/// How far `play_hints` advances along the row. Drawn text advances one column past
/// `text_width` (the trailing gap), so each label counts one extra pixel.
fn hints_width(pills: &[(Act, &str)], keys: &[Key], d: DeviceKind) -> i32 {
    let mut wpx = glyph::hint_row_width(pills, d) + pills.len() as i32;
    for (k, (a, name, cost)) in keys.iter().enumerate() {
        wpx += gap_before(keys, k) + glyph::keycap_width(d, *a);
        wpx += if *name == "+" {
            2 + whey_art::canvas::text_width("+") + 1
        } else {
            3 + whey_art::canvas::text_width(name) + 1
        };
        wpx += if *cost { 9 } else { 0 };
    }
    wpx
}

/// Space before bottom-row entry `k`: wide between entries, tight after a "+" combo joiner.
fn gap_before(keys: &[Key], k: usize) -> i32 {
    match k {
        0 => 15,
        _ if keys[k - 1].1 == "+" => 2,
        _ => 10,
    }
}

/// The bottom row while playing: menu and swap pills, then your hero's own buttons (P1's when
/// everyone shares the screen).
pub fn play_hints(c: &mut Canvas, art: &Art, w: &World, hud: &Hud) {
    let Some(d) = hud.device else { return };
    if !hud.status.is_empty() {
        return;
    }
    let items = menu_pills(hud);
    let hero = hud.own.or_else(|| (0..4).find(|&h| hud.players[h] == Some(0)));
    let keys = hero.map(|h| hero_keys(w, h)).unwrap_or_default();
    c.fill_rect_a(2, 344, hints_width(&items, &keys, d) + 12, 15, art.color("ink"), 170);
    let cream = art.color("cream");
    let mut x = 6 + glyph::hint_row(c, art, (6, 348), &items, d, cream);
    if let Some(h) = hero.filter(|_| !keys.is_empty()) {
        c.fill_rect(x + 6, 346, 2, 11, PLAYER_COLORS[hud.players[h].unwrap_or(0) as usize % 4]);
        x += 15;
        for (k, (a, name, cost)) in keys.iter().enumerate() {
            if k > 0 {
                x += gap_before(&keys, k);
            }
            x += glyph::keycap(c, art, x, 348, d, *a);
            x += if *name == "+" { 2 } else { 3 };
            x += c.text_outline(x, 348, name, cream, art.color("ink"));
            if *cost {
                draw_sprite_centred(c, art, PIP_ICONS[h], 0, x + 5, 351, &Blit::default());
                x += 9;
            }
        }
    }
}

pub fn top_strip(c: &mut Canvas, art: &Art, def: &RoomDef, w: &World, hud: &Hud) {
    let ink = art.color("ink");
    if hud.reset_hold > 0 {
        let wpx = hud.reset_hold as i32 * 200 / 255;
        c.fill_rect(220, 28, 200, 9, ink);
        c.fill_rect(220, 28, wpx, 9, art.color("red"));
        let s = "HOLD TO RESET";
        let tw = whey_art::canvas::text_width(s);
        c.text(320 - tw / 2, 29, s, art.color("cream"));
    }
    if !hud.status.is_empty() {
        let tw = whey_art::canvas::text_width(&hud.status);
        c.fill_rect_a(320 - tw / 2 - 3, 342, tw + 6, 11, ink, 200);
        c.text(320 - tw / 2, 344, &hud.status, art.color("gold"));
    }
    if let Some(t) = &hud.toast {
        let tw = whey_art::canvas::text_width(t);
        c.fill_rect_a(320 - tw / 2 - 3, 40, tw + 6, 11, ink, 220);
        c.text(320 - tw / 2, 42, t, art.color("cream"));
    }
    if matches!(w.challenge.as_ref().map(|c| &c.puzzle), Some(whey_sim::challenge::Puzzle::Mil { gold: true, .. })) {
        draw_sprite_centred(c, art, "gold_card", 0, 627, 32, &Blit::default());
    } else if let silver @ 1..=u32::MAX = hud.banked_silver.unwrap_or(u32::from(w.silver)) {
        let s = format!("x{silver}");
        let tw = whey_art::canvas::text_width(&s);
        c.fill_rect_a(618 - tw, 26, tw + 20, 13, ink, 170);
        draw_sprite_centred(c, art, "silver_card", 0, 627, 32, &Blit::default());
        c.text(620 - tw, 29, &s, art.color("grey_light"));
    }
    let _ = def;
}

/// The room's title card: number, name and subtitle, and once a key will start the room, a
/// prompt saying so.
pub fn banner(c: &mut Canvas, art: &Art, def: &RoomDef, hud: &Hud) {
    let (slide, prompt) = match hud.card {
        Card::Hidden => return,
        Card::Up { t, ready } => ((20 - t.min(20) as i32) * 8, ready && (t / 30).is_multiple_of(2)),
        Card::Leaving { t } if t < CARD_OUT_TICKS => ((t as i32 + 1) * 13, false),
        Card::Leaving { .. } => return,
    };
    let ink = art.color("ink");
    let y = 120 - slide;
    c.fill_rect_a(0, y, W as i32, 72, ink, 210);
    c.fill_rect(0, y, W as i32, 2, art.color("gold"));
    c.fill_rect(0, y + 70, W as i32, 2, art.color("gold"));
    let label = format!("ROOM {} OF {}", hud.room_no + 1, hud.room_count.max(1));
    centred(c, y + 6, &label, art.color("grey_light"), ink);
    let name = def.name.to_uppercase();
    big_text(c, 320 - big_width(&name, 2) / 2, y + 18, &name, 2, art.color("gold"), ink);
    centred(c, y + 40, &def.subtitle, art.color("cream"), ink);
    let arrivals = whey_sim::ability::arrivals(&def.key);
    if !arrivals.is_empty() {
        let t = if let Card::Up { t, .. } = hud.card { t } else { 0 };
        reward_panel(c, art, y + 80, &def.key, &arrivals, false, t);
    }
    if prompt {
        let s = if hud.device == Some(DeviceKind::Pad) { "PRESS ANY BUTTON" } else { "PRESS ANY KEY" };
        centred(c, y + 56, s, art.color("teal"), ink);
    }
}

/// Who's on which device, for the lobby and the players menu.
#[derive(Clone, Debug)]
pub struct Slot {
    pub device: String,
    pub kind: DeviceKind,
    pub hero: Option<usize>,
}

/// The title screen's join lobby.
pub struct Lobby<'a> {
    pub slots: &'a [Slot],
    pub room_no: usize,
    pub room_count: usize,
    pub room_name: &'a str,
}

pub(crate) fn title_backdrop(c: &mut Canvas, art: &Art, frame: u32) {
    c.clear(art.color("bg_deep"));
    for ty in 0..23 {
        for tx in 0..40 {
            draw_sprite(c, art, "bg.wall", 0, tx * 16, ty * 16, &Blit::default());
        }
    }
    for tx in 0..40 {
        draw_sprite(c, art, "tile.top", 0, tx * 16, 296, &Blit::default());
        draw_sprite(c, art, "tile.fill", 0, tx * 16, 312, &Blit::default());
        draw_sprite(c, art, "tile.fill", 0, tx * 16, 328, &Blit::default());
        draw_sprite(c, art, "tile.fill", 0, tx * 16, 344, &Blit::default());
    }
    draw_sprite(c, art, "bg.banner", frame, 40, 30, &Blit::default());
    draw_sprite(c, art, "bg.banner", frame, 568, 30, &Blit::default());
    draw_sprite(c, art, "bg.rack", 0, 40, 272, &Blit::default());
    draw_sprite(c, art, "bg.rack", 0, 552, 272, &Blit::default());
}

/// A centred line of rich text with an ink outline.
pub(crate) fn rich_centred(c: &mut Canvas, art: &Art, y: i32, s: &str, d: DeviceKind, col: Rgba) {
    let tw = glyph::rich_width(s, d);
    glyph::rich_outline(c, art, (W as i32 / 2 - tw / 2, y), s, d, col);
}

pub(crate) fn hint_centred(c: &mut Canvas, art: &Art, y: i32, items: &[(Act, &str)], d: DeviceKind, col: Rgba) {
    let tw = glyph::hint_row_width(items, d);
    glyph::hint_row(c, art, (W as i32 / 2 - tw / 2, y), items, d, col);
}

/// One row per player: tag, device, hero picker and the leave button.
fn player_rows(c: &mut Canvas, art: &Art, slots: &[Slot], y0: i32, leave: &str) -> i32 {
    let ink = art.color("ink");
    let mut y = y0;
    for (p, s) in slots.iter().enumerate() {
        let col = PLAYER_COLORS[p % 4];
        c.panel(150, y - 2, 20, 11, col, ink);
        c.text(154, y, &format!("P{}", p + 1), ink);
        c.text_outline(178, y, &s.device, art.color("grey_light"), ink);
        let hero = s.hero.map(|h| HERO_NAMES[h]).unwrap_or("-");
        let mut x = 268;
        x += glyph::keycap(c, art, x, y, s.kind, Act::LeftRight) + 5;
        c.text_outline(x, y, hero, art.color("cream"), ink);
        if !leave.is_empty() {
            glyph::hint_row(c, art, (392, y), &[(Act::Attack, leave)], s.kind, art.color("grey_light"));
        }
        y += 15;
    }
    y
}

pub fn title(c: &mut Canvas, art: &Art, frame: u32, lobby: &Lobby) {
    let ink = art.color("ink");
    let (gold, cream, grey) = (art.color("gold"), art.color("cream"), art.color("grey_light"));
    title_backdrop(c, art, frame);
    let bob = ((frame / 20) % 2) as i32;
    big_text(c, 320 - big_width("GOLDS GAINS", 5) / 2, 14 + bob, "GOLDS GAINS", 5, gold, ink);
    big_text(c, 320 - big_width("NO WHEY OUT", 3) / 2, 56, "NO WHEY OUT", 3, cream, ink);
    centred(c, 82, "A CO-OP PUZZLE PLATFORMER FOR 1-4 GYM GOERS", grey, ink);

    let (px, py, pw, ph) = (130, 98, 380, 146);
    c.fill_rect_a(px, py, pw, ph, ink, 200);
    c.rect(px, py, pw, ph, art.color("gold_dark"));
    let blink = (frame / 30).is_multiple_of(2);
    let slots = lobby.slots;
    if slots.is_empty() {
        centred(c, 106, "WHO'S PLAYING?", gold, ink);
        if blink {
            centred(c, 126, "PRESS JUMP TO JOIN", cream, ink);
        }
        for (row, kinds) in DeviceKind::ALL.chunks(3).enumerate() {
            let y = 144 + row as i32 * 14;
            let w: i32 = kinds.iter().map(|&d| join_width(d)).sum::<i32>() + 22 * (kinds.len() as i32 - 1);
            let mut x = 320 - w / 2;
            for &d in kinds {
                glyph::keycap(c, art, x, y, d, Act::Jump);
                c.text_outline(x + glyph::keycap_width(d, Act::Jump) + 4, y, d.name(), grey, ink);
                x += join_width(d) + 22;
            }
        }
        centred(c, 182, "ONE PLAYER? JOIN ALONE AND CONTROL ALL FOUR", gold, ink);
        centred(c, 194, "HEROES, SWAPPING BETWEEN THEM WHENEVER YOU LIKE.", gold, ink);
        centred(c, 214, "FRIENDS JOIN ON THEIR OWN DEVICES (UP TO 4).", grey, ink);
    } else {
        let d = slots[0].kind;
        centred(c, 104, if slots.len() == 1 { "1 PLAYER" } else { "PLAYERS" }, gold, ink);
        let y = player_rows(c, art, slots, 120, "LEAVE");
        let mut y = y.max(150) + 2;
        if slots.len() == 1 {
            rich_centred(c, art, y, "SOLO: YOU CONTROL ALL FOUR. {SWAP} SWITCHES HERO.", d, gold);
            y += 14;
        }
        if slots.len() < 4 && blink {
            centred(c, y, "MORE PLAYERS? PRESS JUMP ON ANOTHER DEVICE.", grey, ink);
        }
        let room =
            format!("ROOM {} OF {}: {}", lobby.room_no + 1, lobby.room_count.max(1), lobby.room_name.to_uppercase());
        let rw = whey_art::canvas::text_width(&room) + 8 + glyph::keycap_width(d, Act::UpDown);
        let rx = 320 - rw / 2;
        let kx = rx + whey_art::canvas::text_width(&room) + 8;
        c.text_outline(rx, 208, &room, cream, ink);
        glyph::keycap(c, art, kx, 208, d, Act::UpDown);
        hint_centred(c, art, 226, &[(Act::Jump, "START"), (Act::Interact, "HELP AND CONTROLS")], d, gold);
    }

    for (k, name) in ["uruk.idle", "andead.idle", "felyna.idle", "otto.idle"].iter().enumerate() {
        let x = 200 + k as i32 * 80;
        let joined = slots.iter().any(|s| s.hero == Some(k));
        let solo = slots.len() == 1;
        let o = if joined || solo {
            Blit::default()
        } else {
            Blit { tint: Some((art.color("bg_deep"), 90)), ..Default::default() }
        };
        draw_sprite(c, art, name, frame + k as u32 * 13, x, 295, &o);
        let tw = whey_art::canvas::text_width(HERO_NAMES[k]);
        c.text_outline(x - tw / 2, 300, HERO_NAMES[k], cream, ink);
        if let Some(p) = slots.iter().position(|s| s.hero == Some(k)) {
            let tag = format!("P{}", p + 1);
            let tw = whey_art::canvas::text_width(&tag);
            c.panel(x - tw / 2 - 3, 252, tw + 6, 11, PLAYER_COLORS[p % 4], ink);
            c.text(x - tw / 2, 254, &tag, ink);
        }
    }
    centred(c, 346, "PROTOTYPE BUILD - F10 WATCHES THE ROOM'S SOLUTION", grey, ink);
}

/// The help pages over the title backdrop.
pub fn title_help(c: &mut Canvas, art: &Art, frame: u32, page: usize, d: DeviceKind) {
    title_backdrop(c, art, frame);
    dim(c, art, 215);
    help::draw(c, art, page, d, frame, whey_sim::ability::Known::ALL);
}

/// The help pages over a paused room, greying out what this room doesn't know yet.
pub fn help_overlay(c: &mut Canvas, art: &Art, frame: u32, page: usize, d: DeviceKind, w: &World) {
    dim(c, art, 225);
    help::draw(c, art, page, d, frame, w.known);
}

pub struct PauseMenu<'a> {
    pub items: &'a [String],
    pub sel: usize,
    /// Hints revealed so far.
    pub hints: &'a [String],
    pub device: DeviceKind,
}

pub fn pause(c: &mut Canvas, art: &Art, def: &RoomDef, m: &PauseMenu) {
    let ink = art.color("ink");
    let (gold, cream) = (art.color("gold"), art.color("cream"));
    dim(c, art, 200);
    big_text(c, 320 - big_width("PAUSED", 3) / 2, 12, "PAUSED", 3, gold, ink);
    centred(c, 39, &def.name.to_uppercase(), gold, ink);
    centred(c, 50, &def.subtitle, cream, ink);
    let (mx, mw, row) = (230, 180, 16);
    let my = 66;
    c.fill_rect_a(mx, my, mw, m.items.len() as i32 * row + 8, ink, 220);
    c.rect(mx, my, mw, m.items.len() as i32 * row + 8, art.color("gold_dark"));
    for (k, item) in m.items.iter().enumerate() {
        let y = my + 4 + k as i32 * row;
        let tw = whey_art::canvas::text_width(item);
        if k == m.sel {
            c.panel(mx + 6, y, mw - 12, row - 2, gold, ink);
            c.text(320 - tw / 2, y + 3, item, ink);
            c.text(mx + 12, y + 3, ">", ink);
        } else {
            c.text(320 - tw / 2, y + 3, item, cream);
        }
    }
    let mut y = my + m.items.len() as i32 * row + 20;
    for (k, hint) in m.hints.iter().enumerate() {
        let text = format!("HINT {}: {hint}", k + 1);
        let lh = if glyph::has_tokens(&text) { 12 } else { 10 };
        for l in glyph::rich_wrap(&text, 560, m.device) {
            rich_centred(c, art, y, &l, m.device, art.color("teal"));
            y += lh;
        }
        y += 3;
    }
    hint_centred(c, art, 346, &[(Act::UpDown, "CHOOSE"), (Act::Jump, "OK"), (Act::Pause, "RESUME")], m.device, gold);
}

pub const REST_DAY_ITEMS: [&str; 2] = ["RESTART ROOM", "CANCEL"];

/// Uruk and Andead are both down: nobody is left to get anyone up.
pub fn rest_day(c: &mut Canvas, art: &Art, sel: usize, device: DeviceKind) {
    let ink = art.color("ink");
    let (gold, cream, grey) = (art.color("gold"), art.color("cream"), art.color("grey_light"));
    let (mx, my, mw, mh) = (150, 104, 340, 112);
    c.fill_rect_a(mx, my, mw, mh, ink, 225);
    c.rect(mx, my, mw, mh, art.color("gold_dark"));
    big_text(c, 320 - big_width("REST DAY?", 2) / 2, my + 8, "REST DAY?", 2, gold, ink);
    centred(c, my + 30, "URUK AND ANDEAD ARE BOTH DOWN.", cream, ink);
    centred(c, my + 41, "NOBODY'S LEFT TO GET ANYONE UP.", grey, ink);
    let (row, iw) = (16, 150);
    for (k, item) in REST_DAY_ITEMS.iter().enumerate() {
        let y = my + 58 + k as i32 * row;
        let tw = whey_art::canvas::text_width(item);
        if k == sel {
            c.panel(320 - iw / 2, y, iw, row - 2, gold, ink);
            c.text(320 - tw / 2, y + 3, item, ink);
        } else {
            c.text(320 - tw / 2, y + 3, item, cream);
        }
    }
    hint_centred(c, art, 346, &[(Act::UpDown, "CHOOSE"), (Act::Jump, "OK"), (Act::Pause, "CANCEL")], device, gold);
}

/// Join or drop out mid-game.
pub fn players_menu(c: &mut Canvas, art: &Art, slots: &[Slot], device: DeviceKind) {
    let ink = art.color("ink");
    let (gold, grey) = (art.color("gold"), art.color("grey_light"));
    dim(c, art, 210);
    big_text(c, 320 - big_width("PLAYERS", 3) / 2, 22, "PLAYERS", 3, gold, ink);
    let (px, pw) = (130, 380);
    c.fill_rect_a(px, 62, pw, 82, ink, 210);
    c.rect(px, 62, pw, 82, art.color("gold_dark"));
    let leave = if slots.len() > 1 { "DROP OUT" } else { "" };
    player_rows(c, art, slots, 70, leave);
    let mut y = 156;
    if slots.len() < 4 {
        centred(c, y, "NEW PLAYER? PRESS JUMP ON YOUR DEVICE TO JOIN.", gold, ink);
        y += 14;
    }
    if slots.len() == 1 {
        rich_centred(c, art, y, "PLAYING SOLO: {SWAP} SWITCHES BETWEEN ALL FOUR HEROES.", slots[0].kind, grey);
    } else {
        centred(c, y, "THE LAST PLAYER CAN'T DROP OUT.", grey, ink);
    }
    hint_centred(c, art, 346, &[(Act::LeftRight, "CHANGE HERO"), (Act::Pause, "BACK")], device, gold);
}

/// The Silver card a room hands over, as a reward-card row: its number and a line about it.
fn silver_row(key: &str) -> Option<(String, &'static str)> {
    let n = whey_sim::ability::room_number(key)?;
    let i = whey_sim::ability::SILVER_ROOMS.iter().position(|&r| r == n)?;
    let blurb = match i {
        3 => "THAT'S ALL FOUR. THE VENDING MACHINE BY THE EXIT TAKES SILVER.",
        _ => "COLLECT ALL FOUR. THE VENDING MACHINE BY THE EXIT TAKES SILVER.",
    };
    Some((format!("SILVER CARD #{}", i + 1), blurb))
}

/// A reward panel at `y`: the intro line, one row per ability, and the room's Silver card
/// if `silver`. Returns its height.
fn reward_panel(c: &mut Canvas, art: &Art, y: i32, key: &str, abilities: &[Ability], silver: bool, frame: u32) -> i32 {
    let ink = art.color("ink");
    let silver = silver.then(|| silver_row(key)).flatten();
    let rows = abilities.len() as i32 + silver.is_some() as i32;
    let h = 26 + rows * 30;
    c.panel(60, y, 520, h, art.color("ink_soft"), art.color("gold"));
    centred(c, y + 8, whey_sim::ability::reward_intro(key), art.color("gold"), ink);
    for (k, a) in abilities.iter().enumerate() {
        let ry = y + 26 + k as i32 * 30;
        let help = &help::HEROES[a.hero()];
        draw_sprite_centred(c, art, help.forms[0], frame, 86, ry + 14, &Blit::default());
        c.text_outline(110, ry + 2, a.name(), art.color(help.colour), ink);
        c.text_outline(110, ry + 13, a.blurb(), art.color("cream"), ink);
    }
    if let Some((name, blurb)) = silver {
        let ry = y + 26 + abilities.len() as i32 * 30;
        draw_sprite_centred(c, art, "silver_card", frame, 86, ry + 14, &Blit::default());
        c.text_outline(110, ry + 2, &name, art.color("grey_light"), ink);
        c.text_outline(110, ry + 13, blurb, art.color("cream"), ink);
    }
    h
}

/// The room-clear card, with a reward card under it when the room teaches something or hands
/// over a Silver card.
pub fn cleared(c: &mut Canvas, art: &Art, def: &RoomDef, ticks: u32, frame: u32, d: DeviceKind) {
    let ink = art.color("ink");
    let rewards = whey_sim::ability::rewards(&def.key);
    let silver = whey_sim::ability::silver_reward(&def.key);
    let card = !rewards.is_empty() || silver;
    dim(c, art, if card { 190 } else { 140 });
    let top = if card { 60 } else { 120 };
    let s = "ROOM CLEAR!";
    big_text(c, 320 - big_width(s, 4) / 2, top, s, 4, art.color("gold"), ink);
    centred(c, top + 40, &def.name.to_uppercase(), art.color("cream"), ink);
    let secs = ticks / 60;
    centred(c, top + 54, &format!("TIME {}:{:02}", secs / 60, secs % 60), art.color("grey_light"), ink);
    let mut y = top + 80;
    if card {
        y += reward_panel(c, art, y, &def.key, &rewards, silver, frame) + 14;
    }
    if (frame / 30).is_multiple_of(2) {
        hint_centred(c, art, y, &[(Act::Jump, "CONTINUE")], d, art.color("gold"));
    }
}

pub fn the_end(c: &mut Canvas, art: &Art, frame: u32, d: DeviceKind) {
    let ink = art.color("ink");
    dim(c, art, 200);
    big_text(c, 320 - big_width("YOU GOT OUT!", 4) / 2, 100, "YOU GOT OUT!", 4, art.color("gold"), ink);
    centred(c, 146, "THAT'S THE PROLOGUE AND ZONE 1. THANKS FOR PLAYING!", art.color("cream"), ink);
    centred(c, 160, "THE LOCKER ROOM AND THE OFFICE ARE NEXT.", art.color("grey_light"), ink);
    for (k, name) in ["uruk.cast", "andead.idle", "felyna.idle", "otto.idle"].iter().enumerate() {
        draw_sprite(c, art, name, frame + k as u32 * 9, 230 + k as i32 * 60, 230, &Blit::default());
    }
    if (frame / 30).is_multiple_of(2) {
        hint_centred(c, art, 250, &[(Act::Jump, "BACK TO THE TITLE")], d, art.color("gold"));
    }
}

/// One "[jump] KEYBOARD A" entry in the lobby's join list.
fn join_width(d: DeviceKind) -> i32 {
    glyph::keycap_width(d, Act::Jump) + 4 + whey_art::canvas::text_width(d.name())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_hero_row_fits_on_screen() {
        let hud = Hud { players: [Some(0), None, None, None], ..Default::default() };
        for d in DeviceKind::ALL {
            for keys in keys::ALL {
                let w = hints_width(&menu_pills(&hud), keys, d) + 12;
                assert!(w <= W as i32, "{d:?} {keys:?}: {w} px");
            }
        }
    }

    #[test]
    fn every_reward_card_line_fits_its_panel() {
        for a in Ability::ALL {
            let w = whey_art::canvas::text_width(a.blurb());
            assert!(110 + w <= 574, "{a:?}: {w} px");
        }
        for n in [4, 9, 10, 11, 12, 16, 17, 20, 25, 27, 30, 35] {
            let key = format!("{n:02}_x");
            let s = whey_sim::ability::reward_intro(&key);
            assert!(whey_art::canvas::text_width(s) <= 510, "{s}");
            if let Some((name, blurb)) = silver_row(&key) {
                assert!(
                    110 + whey_art::canvas::text_width(&name).max(whey_art::canvas::text_width(blurb)) <= 574,
                    "{blurb}"
                );
            }
        }
    }
}
