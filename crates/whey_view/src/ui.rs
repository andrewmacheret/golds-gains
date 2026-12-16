//! HUD and full-screen cards (title, banner, pause, clear, end).

use whey_art::{Art, Blit, Canvas, Rgba, font};
use whey_sim::World;
use whey_sim::body::Form;
use whey_sim::heroes::{ANDEAD, FELYNA, OTTO, URUK};
use whey_sim::room::RoomDef;
use whey_sim::world::Charge;

use crate::scene::{draw_sprite_centred, hero_base};
use crate::{H, Hud, PLAYER_COLORS, W, draw_sprite};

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

fn centred(c: &mut Canvas, y: i32, s: &str, col: Rgba, outline: Rgba) {
    let tw = whey_art::canvas::text_width(s);
    c.text_outline(W as i32 / 2 - tw / 2, y, s, col, outline);
}

fn dim(c: &mut Canvas, art: &Art, alpha: u8) {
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

/// The four hero cards across the top of the screen.
pub fn hero_cards(c: &mut Canvas, art: &Art, w: &World, hud: &Hud) {
    let ink = art.color("ink");
    let cream = art.color("cream");
    let grey = art.color("grey");
    for h in 0..4 {
        let (x, y, cw, ch) = (4 + h as i32 * 159, 2, 154, 22);
        let claimed = hud.players[h];
        c.fill_rect_a(x, y, cw, ch, ink, 190);
        let border = claimed.map(|p| PLAYER_COLORS[p as usize % 4]).unwrap_or(art.color("ink_soft"));
        c.rect(x, y, cw, ch, border);
        let portrait = format!("portrait.{}", hero_base(h));
        let o = if claimed.is_some() { Blit::default() } else { Blit { alpha: 150, ..Default::default() } };
        draw_sprite_centred(c, art, &portrait, 0, x + 11, y + 11, &o);
        let name_col = if claimed.is_some() { cream } else { grey };
        let nx = x + 22;
        let mut tx = nx + c.text(nx, y + 3, HERO_NAMES[h], name_col) + 4;
        match claimed {
            Some(p) => {
                c.text(tx, y + 3, &format!("P{}", p + 1), PLAYER_COLORS[p as usize % 4]);
            }
            None => {
                c.text(tx, y + 3, "--", art.color("ink_soft"));
            }
        }
        tx += 16;
        let b = &w.bodies[h];
        let hs = &w.heroes[h];
        let heart_end = pips(c, art, (nx, y + 13), (b.hp.max(0), b.max_hp), ("hud.heart", "hud.heart.empty"));
        let mut status = String::new();
        let mut status_col = art.color("gold");
        match h {
            URUK => {
                pips(c, art, (heart_end + 3, y + 13), (hs.charges as i32, 3), ("hud.charge", "hud.charge.empty"));
                if hs.crashed {
                    status = "CRASH".into();
                    status_col = art.color("red");
                } else if hs.haste > 0 {
                    status = format!("PRE x{}", hs.haste);
                }
            }
            ANDEAD => {
                status = if hs.charge != Charge::Idle {
                    status_col = art.color("red");
                    "CHARGE!".into()
                } else if hs.braced {
                    "BRACED".into()
                } else if claimed.is_none() && !hs.anchored {
                    "FOLLOW".into()
                } else if claimed.is_none() {
                    "STAY".into()
                } else {
                    String::new()
                };
            }
            FELYNA => {
                pips(c, art, (heart_end + 3, y + 13), (hs.gas as i32, 3), ("hud.gas", "hud.gas.empty"));
                status = match hs.form {
                    Form::Elf if hs.familiar => "JIMOTHY".into(),
                    Form::Elf => String::new(),
                    f => f.name().to_uppercase(),
                };
                status_col = art.color("gas");
            }
            OTTO => {
                if hs.fleeing {
                    status = "NOPE!".into();
                    status_col = art.color("red");
                } else if hs.frozen.is_some() {
                    status = "FROZEN".into();
                    status_col = art.color("blue");
                } else if hud.players[OTTO].is_some() {
                    status = "FORMULAS".into();
                    status_col = art.color("teal");
                }
            }
            _ => {}
        }
        if hs.downed {
            status = "DOWN".into();
            status_col = art.color("red");
        }
        if !status.is_empty() {
            let sw = whey_art::canvas::text_width(&status);
            c.text(x + cw - sw - 4, y + 13, &status, status_col);
        }
        let _ = tx;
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
    let mut status = hud.status.clone();
    if status.is_empty() && hud.players.iter().all(|p| p.is_none()) {
        status = "PRESS ANY BUTTON TO JOIN".into();
    }
    if !status.is_empty() {
        let tw = whey_art::canvas::text_width(&status);
        c.fill_rect_a(320 - tw / 2 - 3, 342, tw + 6, 11, ink, 200);
        c.text(320 - tw / 2, 344, &status, art.color("gold"));
    }
    if let Some(t) = &hud.toast {
        let tw = whey_art::canvas::text_width(t);
        c.fill_rect_a(320 - tw / 2 - 3, 40, tw + 6, 11, ink, 220);
        c.text(320 - tw / 2, 42, t, art.color("cream"));
    }
    if w.failed {
        dim(c, art, 120);
        let s = "OUCH! RESETTING...";
        big_text(c, 320 - big_width(s, 3) / 2, 160, s, 3, art.color("red"), ink);
    }
    let _ = def;
}

/// Room name card shown as a room starts.
pub fn banner(c: &mut Canvas, art: &Art, def: &RoomDef, hud: &Hud) {
    let t = hud.since_start as i32;
    let slide = if t < 20 {
        (20 - t) * 8
    } else if t > 170 {
        (t - 170) * 10
    } else {
        0
    };
    let ink = art.color("ink");
    let y = 120 - slide;
    c.fill_rect_a(0, y, W as i32, 60, ink, 210);
    c.fill_rect(0, y, W as i32, 2, art.color("gold"));
    c.fill_rect(0, y + 58, W as i32, 2, art.color("gold"));
    let label = format!("ROOM {} OF {}", hud.room_no + 1, hud.room_count.max(1));
    centred(c, y + 6, &label, art.color("grey_light"), ink);
    let name = def.name.to_uppercase();
    big_text(c, 320 - big_width(&name, 2) / 2, y + 18, &name, 2, art.color("gold"), ink);
    centred(c, y + 40, &def.subtitle, art.color("cream"), ink);
}

/// Who's on which device, for the title and pause screens.
#[derive(Clone, Debug)]
pub struct Slot {
    pub device: String,
    pub hero: Option<usize>,
}

pub fn title(c: &mut Canvas, art: &Art, frame: u32, slots: &[Slot]) {
    let ink = art.color("ink");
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
    draw_sprite(c, art, "bg.banner", frame, 60, 40, &Blit::default());
    draw_sprite(c, art, "bg.banner", frame, 548, 40, &Blit::default());
    draw_sprite(c, art, "bg.rack", 0, 40, 272, &Blit::default());
    draw_sprite(c, art, "bg.rack", 0, 552, 272, &Blit::default());
    let bob = ((frame / 20) % 2) as i32;
    big_text(c, 320 - big_width("GOLDS GAINS", 6) / 2, 44 + bob, "GOLDS GAINS", 6, art.color("gold"), ink);
    big_text(c, 320 - big_width("WHEY OUT", 4) / 2, 104, "WHEY OUT", 4, art.color("cream"), ink);
    centred(c, 140, "A CO-OP PUZZLE PLATFORMER FOR 1-4 GYM GOERS", art.color("grey_light"), ink);
    for (k, name) in ["uruk.idle", "andead.idle", "felyna.idle", "otto.idle"].iter().enumerate() {
        let x = 200 + k as i32 * 80;
        let joined = slots.iter().any(|s| s.hero == Some(k));
        let o = if joined {
            Blit::default()
        } else {
            Blit { tint: Some((art.color("bg_deep"), 90)), ..Default::default() }
        };
        draw_sprite(c, art, name, frame + k as u32 * 13, x, 295, &o);
        let tw = whey_art::canvas::text_width(HERO_NAMES[k]);
        c.text_outline(x - tw / 2, 300, HERO_NAMES[k], art.color("cream"), ink);
        if let Some(p) = slots.iter().position(|s| s.hero == Some(k)) {
            let tag = format!("P{}", p + 1);
            let tw = whey_art::canvas::text_width(&tag);
            c.text_outline(x - tw / 2, 250, &tag, PLAYER_COLORS[p % 4], ink);
        }
    }
    let mut y = 166;
    if slots.is_empty() {
        if (frame / 30).is_multiple_of(2) {
            centred(c, y, "PRESS ANY BUTTON OR KEY TO JOIN", art.color("gold"), ink);
        }
    } else {
        for (p, s) in slots.iter().enumerate() {
            let hero = s.hero.map(|h| HERO_NAMES[h]).unwrap_or("-");
            let line = format!("P{}  {}  -  {}", p + 1, s.device, hero);
            let tw = whey_art::canvas::text_width(&line);
            c.text_outline(320 - tw / 2, y, &line, PLAYER_COLORS[p % 4], ink);
            y += 11;
        }
        y += 4;
        if (frame / 30).is_multiple_of(2) {
            centred(c, y, "MORE PLAYERS: PRESS ANY BUTTON.  P1: JUMP TO START", art.color("gold"), ink);
        }
    }
    centred(c, 346, "PROTOTYPE BUILD - ESC FOR CONTROLS IN GAME", art.color("grey_light"), ink);
}

pub const CONTROLS: &[&str] = &[
    "KEYS A: WASD MOVE  SPACE JUMP  E GRAB/USE  Q ATTACK  1 2 3 ABILITY  TAB SWAP",
    "KEYS B: ARROWS  K JUMP  L GRAB/USE  J ATTACK  U I O ABILITY  P SWAP",
    "PAD: A JUMP  B GRAB/USE  X ATTACK  Y LT RT ABILITY  LB RB SWAP",
    "HOLD BACKSPACE / SELECT: RESET ROOM    ESC / START: PAUSE",
];

pub const HERO_HELP: [&str; 4] = [
    "URUK: HIGH JUMP. GRAB = PICK UP / THROW (UP/DOWN SETS POWER, GRAB WHILE RISING = APEX THROW). ATTACK CHALK. 1 SWOLL AURA HEALS/REVIVES. 2 ANDEAD HERE/HEEL/STOP. UP ON HOLDS = CLIMB. SHAKES GIVE 3 BIG JUMPS, THEN THE CRASH.",
    "ANDEAD: LIFTS ANYTHING (UP/DOWN = POWER). ATTACK SMASH: CRACKED WALLS, LEVERS, ENEMIES. 1 BRACE (BACK DAY): JUMP OFF HIS BACK FOR A SUPER JUMP. CHARGES ANY ENEMY HE SEES. FOLLOWS URUK WHEN NOBODY DRIVES.",
    "FELYNA: JUMP IN THE AIR = BUTT THRUSTER. ATTACK THUNDER BELCH (PUSHES LIGHT STUFF). 1 FARTFLAME (BURNS WEBS). 2 SLEEP GAS. 3 SHIFT: PANTHER > ARMADILLO > ELF. GRAB = JIMOTHY. TOOTS (LOUD!) WHEN SHE TURNS BACK. SNACKS REFILL GAS.",
    "OTTO: ONLY 2 HEARTS. ATTACK APPLY SLICER. HOLD 1 PROTECT SHEET / HOLD 2 FREEZE PANES, < > TO PICK, RELEASE TO CAST. 3 CLIPPY (GRAB = USE). WHILE PLAYED, SHOWS WEIGHTS. RUNS FROM RATS!",
];

pub fn pause(c: &mut Canvas, art: &Art, def: &RoomDef, hints_shown: usize) {
    let ink = art.color("ink");
    dim(c, art, 200);
    big_text(c, 320 - big_width("PAUSED", 3) / 2, 34, "PAUSED", 3, art.color("gold"), ink);
    centred(c, 62, &def.name.to_uppercase(), art.color("cream"), ink);
    let mut y = 80;
    for l in CONTROLS {
        centred(c, y, l, art.color("grey_light"), ink);
        y += 10;
    }
    y += 6;
    for (h, help) in HERO_HELP.iter().enumerate() {
        for l in whey_art::canvas::wrap(help, 600) {
            c.text_outline(20, y, &l, PLAYER_COLORS[h], ink);
            y += 10;
        }
        y += 2;
    }
    y += 6;
    if def.hints.is_empty() {
        centred(c, y, "NO HINTS FOR THIS ROOM", art.color("grey"), ink);
    } else {
        for (k, hint) in def.hints.iter().enumerate().take(hints_shown) {
            for l in whey_art::canvas::wrap(&format!("HINT {}: {hint}", k + 1), 600) {
                c.text_outline(20, y, &l, art.color("teal"), ink);
                y += 10;
            }
        }
        if hints_shown < def.hints.len() {
            centred(c, y + 2, "PRESS GRAB/USE FOR A HINT", art.color("gold"), ink);
        }
    }
    centred(c, 330, "JUMP: RESUME   ATTACK: RESTART ROOM   SWAP: SKIP ROOM", art.color("gold"), ink);
    centred(c, 342, "F9 RECORD REPLAY  F10 WATCH SOLUTION  PGUP/PGDN CHANGE ROOM", art.color("grey"), ink);
}

pub fn cleared(c: &mut Canvas, art: &Art, def: &RoomDef, ticks: u32, frame: u32) {
    let ink = art.color("ink");
    dim(c, art, 140);
    let s = "ROOM CLEAR!";
    big_text(c, 320 - big_width(s, 4) / 2, 120, s, 4, art.color("gold"), ink);
    centred(c, 160, &def.name.to_uppercase(), art.color("cream"), ink);
    let secs = ticks / 60;
    centred(c, 174, &format!("TIME {}:{:02}", secs / 60, secs % 60), art.color("grey_light"), ink);
    if (frame / 30).is_multiple_of(2) {
        centred(c, 200, "PRESS JUMP TO CONTINUE", art.color("gold"), ink);
    }
}

pub fn the_end(c: &mut Canvas, art: &Art, frame: u32) {
    let ink = art.color("ink");
    dim(c, art, 200);
    big_text(c, 320 - big_width("YOU GOT OUT!", 4) / 2, 100, "YOU GOT OUT!", 4, art.color("gold"), ink);
    centred(c, 146, "THAT'S THE WHOLE PROTOTYPE. THANKS FOR PLAYING!", art.color("cream"), ink);
    centred(c, 160, "MORE ROOMS COME IN STAGE 4.", art.color("grey_light"), ink);
    for (k, name) in ["uruk.cast", "andead.idle", "felyna.idle", "otto.idle"].iter().enumerate() {
        draw_sprite(c, art, name, frame + k as u32 * 9, 230 + k as i32 * 60, 230, &Blit::default());
    }
    if (frame / 30).is_multiple_of(2) {
        centred(c, 250, "PRESS ANY BUTTON TO PLAY AGAIN", art.color("gold"), ink);
    }
}
