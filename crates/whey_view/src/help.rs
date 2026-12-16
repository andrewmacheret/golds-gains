//! The paged help screen: one general controls page, then one page per hero.

use whey_art::canvas::text_width;
use whey_art::{Art, Blit, Canvas, Rgba};

use crate::glyph::{self, Act, DeviceKind, keycap, keycap_width, rich_outline, rich_wrap};
use crate::scene::draw_sprite_centred;
use crate::ui::{HERO_NAMES, big_text, big_width};
use crate::{W, draw_sprite};

pub const PAGES: usize = 5;
pub const PAGE_NAMES: [&str; PAGES] = ["CONTROLS", "URUK", "ANDEAD", "FELYNA", "OTTO"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cost {
    Free,
    /// One pip of the hero's resource.
    Pip,
}

pub struct Ability {
    /// Buttons, drawn joined with `+`. Empty for passives.
    pub keys: &'static [Act],
    pub name: &'static str,
    pub cost: Cost,
    /// One line; `{TOKEN}`s become the reader's buttons.
    pub desc: &'static str,
}

pub struct HeroHelp {
    pub role: &'static str,
    pub colour: &'static str,
    pub hp: i32,
    pub resource: &'static str,
    pub icon: &'static str,
    pub refill: &'static str,
    pub refill_sprites: &'static [&'static str],
    pub flaw: &'static str,
    pub forms: &'static [&'static str],
    pub abilities: &'static [Ability],
}

const fn ab(keys: &'static [Act], name: &'static str, cost: Cost, desc: &'static str) -> Ability {
    Ability { keys, name, cost, desc }
}

use Cost::{Free, Pip};

pub const HEROES: [HeroHelp; 4] = [
    HeroHelp {
        role: "THE LEADER: JUMPS HIGH, THROWS FRIENDS, HEALS",
        colour: "orc",
        hp: 6,
        resource: "SWOLL",
        icon: "hud.charge",
        refill: "A PROTEIN STATION. IT NEVER RUNS OUT.",
        refill_sprites: &["protein_station"],
        flaw: "SUPPLEMENTS! A SHAKE GIVES 3 HUGE JUMPS, THEN HE CRASHES. THE FOUNTAIN CURES IT.",
        forms: &["uruk.idle"],
        abilities: &[
            ab(&[Act::Jump], "HIGH JUMP", Free, "THE HIGHEST JUMPER. HOLD {UP} ON CLIMBING HOLDS TO CLIMB."),
            ab(&[Act::Interact], "SPOT ME", Free, "PICK UP A FRIEND OR A WEIGHT UP TO 25 LB. PRESS AGAIN TO THROW."),
            ab(&[Act::UpDown], "THROW POWER", Free, "WHILE CARRYING: SETS THE ARC. POWER 0 SETS IT DOWN."),
            ab(
                &[Act::Jump, Act::Interact],
                "APEX THROW",
                Free,
                "THROW WHILE RISING: HE LETS GO AT THE TOP OF THE JUMP, FOR EXTRA HEIGHT.",
            ),
            ab(&[Act::Attack], "CHALK", Free, "TOSS CHALK. HITS ENEMIES AND TARGET BUTTONS."),
            ab(&[Act::A1], "SWOLL AURA", Pip, "HEALS AND REVIVES FRIENDS NEARBY. FREE IF NOBODY NEEDED IT."),
            ab(&[Act::A2], "COMMAND", Pip, "SHOUT AT ANDEAD: COME HERE, HEEL, OR STOP CHARGING."),
        ],
    },
    HeroHelp {
        role: "THE MUSCLE: LIFTS, THROWS AND SMASHES ANYTHING",
        colour: "zombie",
        hp: 8,
        resource: "RAGE",
        icon: "hud.rage",
        refill: "DEVOUR FOOD OR A DEFEATED ENEMY, AS OFTEN AS YOU LIKE.",
        refill_sprites: &["food", "corpse"],
        flaw: "CHARGES AT ANY AWAKE ENEMY HE SEES, EVEN THROUGH GLASS (ONLY A CHARGE BREAKS A MIRROR). WHEN NOBODY DRIVES HIM, HE FOLLOWS URUK.",
        forms: &["andead.idle"],
        abilities: &[
            ab(&[Act::Interact], "HEAVE", Free, "LIFT ANYTHING, EVEN 45S AND FRIENDS. PRESS AGAIN TO THROW."),
            ab(&[Act::UpDown], "THROW POWER", Free, "WHILE CARRYING: SETS THE ARC. POWER 0 SETS IT DOWN."),
            ab(&[Act::UpDown], "BIG HEAVE", Pip, "POWER 3 USES HIS RAGE. WITHOUT RAGE HE TOPS OUT AT 2."),
            ab(&[Act::Attack], "SMASH", Pip, "BREAKS CRACKED WALLS, HITS LEVERS AND ENEMIES."),
            ab(&[Act::A1], "BACK DAY", Free, "BRACE. A FRIEND WHO JUMPS OFF HIS BACK SUPER-JUMPS."),
            ab(
                &[Act::A2],
                "DEVOUR",
                Free,
                "EAT FOOD OR A DEFEATED ENEMY: RAGE AND +2 HEARTS. THE MEAL STAYS FOR SECONDS.",
            ),
        ],
    },
    HeroHelp {
        role: "THE SHAPESHIFTER: GAS MAGIC AND ANIMAL FORMS",
        colour: "purple",
        hp: 4,
        resource: "GAS",
        icon: "hud.gas",
        refill: "SNACKS AND BEANS. THEY NEVER RUN OUT.",
        refill_sprites: &["snack"],
        flaw: "TURNING BACK INTO AN ELF LETS OUT A LOUD TOOT. IT WAKES UP SLEEPERS.",
        forms: &["felyna.idle", "panther.idle", "armadillo.idle"],
        abilities: &[
            ab(&[Act::Jump], "BUTT THRUSTER", Pip, "JUMP AGAIN IN MID-AIR (ELF ONLY)."),
            ab(&[Act::Attack], "THUNDER BELCH", Pip, "SHOVES LIGHT THINGS AND STUNS ENEMIES."),
            ab(&[Act::A1], "FARTFLAME", Pip, "BURNS WEBS AND SINGES ENEMIES."),
            ab(&[Act::A2], "SLEEPING GAS", Pip, "A CLOUD THAT PUTS ENEMIES TO SLEEP."),
            ab(&[Act::A3], "SHAPESHIFT", Free, "ELF > PANTHER (POUNCE: {ATTACK}) > ARMADILLO (THROWABLE)."),
            ab(&[Act::Interact], "JIMOTHY", Free, "AS AN ELF, SEND HER RACCOON INTO VENTS. {A3} CALLS HIM BACK."),
        ],
    },
    HeroHelp {
        role: "THE GLASS CANNON: SPREADSHEET SORCERY",
        colour: "blue",
        hp: 2,
        resource: "BATTERY",
        icon: "hud.battery",
        refill: "COFFEE OR A WALL OUTLET. NEITHER RUNS OUT.",
        refill_sprites: &["coffee", "outlet"],
        flaw: "ONLY 2 HEARTS, AND HE RUNS AWAY FROM RATS.",
        forms: &["otto.idle"],
        abilities: &[
            ab(&[Act::Attack], "APPLY SLICER", Free, "DARTS FLY TO NEARBY ENEMIES AND TARGET BUTTONS."),
            ab(&[Act::A1], "PROTECT SHEET", Pip, "HOLD, PICK A FRIEND WITH {LR}, LET GO: A BUBBLE BLOCKS 1 HIT."),
            ab(&[Act::A2], "FREEZE PANES", Pip, "HOLD, PICK WITH {LR}, LET GO: FREEZES IT IN PLACE. UNFREEZE FREE."),
            ab(&[Act::A3], "CLIPPY", Pip, "A FLYING HAND THAT FITS THROUGH BARS. {INTERACT} USES THINGS."),
            ab(&[], "SHOW FORMULAS", Free, "WHILE SOMEONE PLAYS OTTO, EVERY WEIGHT SHOWS ITS POUNDS."),
        ],
    },
];

/// The general page's button table.
pub const CONTROL_ROWS: [(Act, &str); 10] = [
    (Act::Move, "MOVE / AIM"),
    (Act::Jump, "JUMP"),
    (Act::Interact, "GRAB, THROW, USE"),
    (Act::Attack, "ATTACK"),
    (Act::A1, "ABILITY 1"),
    (Act::A2, "ABILITY 2"),
    (Act::A3, "ABILITY 3"),
    (Act::Swap, "SWAP HERO"),
    (Act::Pause, "MENU AND HELP"),
    (Act::Reset, "RESET ROOM (HOLD)"),
];

pub const RULES: [&str; 5] = [
    "GET ALL FOUR HEROES TO THE EXIT DOOR.",
    "PLAYING ALONE? YOU CONTROL ALL FOUR. {SWAP} SWITCHES HERO; THE REST WAIT (ANDEAD FOLLOWS URUK).",
    "{INTERACT} PULLS LEVERS AND PICKS THINGS UP. WHILE CARRYING, {UD} SETS THROW POWER (0 SETS IT DOWN).",
    "EACH HERO HOLDS ONE SPECIAL MOVE. USED IT? WALK BACK TO A REFILL: REFILLS NEVER RUN OUT.",
    "STUCK? HOLD {RESET} TO RESET THE ROOM, OR ASK FOR A HINT IN THE MENU.",
];

const DESC_X: i32 = 236;
pub const DESC_W: i32 = 640 - DESC_X - 14;

fn ink(art: &Art) -> Rgba {
    art.color("ink")
}

/// Draw help page `page` (0 = controls) for a reader on `d`. The caller dims the backdrop.
pub fn draw(c: &mut Canvas, art: &Art, page: usize, d: DeviceKind, frame: u32) {
    let page = page.min(PAGES - 1);
    tabs(c, art, page, d);
    if page == 0 {
        controls_page(c, art, d);
    } else {
        hero_page(c, art, page - 1, d, frame);
    }
    let footer = [(Act::LeftRight, "PAGE"), (Act::Pause, "BACK")];
    let fw = glyph::hint_row_width(&footer, d);
    glyph::hint_row(c, art, (W as i32 / 2 - fw / 2, 346), &footer, d, art.color("gold"));
}

fn tabs(c: &mut Canvas, art: &Art, page: usize, d: DeviceKind) {
    let tab_w = 78;
    let gap = 4;
    let total = PAGES as i32 * tab_w + (PAGES as i32 - 1) * gap;
    let x0 = W as i32 / 2 - total / 2;
    for (k, name) in PAGE_NAMES.iter().enumerate() {
        let x = x0 + k as i32 * (tab_w + gap);
        let on = k == page;
        let (fill, border, col) = if on {
            (art.color("gold"), ink(art), ink(art))
        } else {
            (art.color("ink_soft"), ink(art), art.color("grey_light"))
        };
        c.panel(x, 6, tab_w, 15, fill, border);
        let tw = text_width(name);
        c.text(x + tab_w / 2 - tw / 2, 10, name, col);
    }
    // Which way to page, in the reader's own buttons.
    let lr = keycap_width(d, Act::LeftRight);
    keycap(c, art, x0 - lr - 8, 10, d, Act::LeftRight);
}

fn controls_page(c: &mut Canvas, art: &Art, d: DeviceKind) {
    let (cream, grey, gold) = (art.color("cream"), art.color("grey_light"), art.color("gold"));
    let cols = [210, 330, 450];
    let col_w = 110;
    let top = 34;
    for (k, dk) in DeviceKind::ALL.iter().enumerate() {
        let cx = cols[k] + col_w / 2;
        if *dk == d {
            c.fill_rect_a(cols[k], top - 3, col_w, 20 + CONTROL_ROWS.len() as i32 * 15, art.color("gold"), 40);
            c.rect(cols[k], top - 3, col_w, 20 + CONTROL_ROWS.len() as i32 * 15, art.color("gold_dark"));
        }
        let name = dk.name();
        let col = if *dk == d { gold } else { grey };
        c.text_outline(cx - text_width(name) / 2, top, name, col, ink(art));
        if *dk == d {
            let you = "(YOU)";
            c.text_outline(cx - text_width(you) / 2, top - 12, you, gold, ink(art));
        }
    }
    for (r, (act, name)) in CONTROL_ROWS.iter().enumerate() {
        let y = top + 17 + r as i32 * 15;
        if r % 2 == 0 {
            c.fill_rect_a(60, y - 4, 500, 15, ink(art), 90);
        }
        c.text_outline(70, y, name, cream, ink(art));
        for (k, dk) in DeviceKind::ALL.iter().enumerate() {
            let kw = keycap_width(*dk, *act);
            keycap(c, art, cols[k] + col_w / 2 - kw / 2, y, *dk, *act);
        }
    }
    let mut y = top + 30 + CONTROL_ROWS.len() as i32 * 15;
    for rule in RULES {
        for (k, line) in rich_wrap(rule, 540, d).iter().enumerate() {
            if k == 0 {
                c.fill_rect(56, y + 2, 3, 3, gold);
            }
            rich_outline(c, art, (66, y), line, d, cream);
            y += 12;
        }
        y += 2;
    }
    // Each hero's resource, as a legend.
    y += 4;
    let mut x = 66;
    for (h, help) in HEROES.iter().enumerate() {
        draw_sprite_centred(c, art, help.icon, 0, x + 3, y + 3, &Blit::default());
        x += 10;
        x += c.text_outline(x, y, &format!("{} {}", HERO_NAMES[h], help.resource), grey, ink(art)) + 18;
    }
}

fn hero_page(c: &mut Canvas, art: &Art, h: usize, d: DeviceKind, frame: u32) {
    let help = &HEROES[h];
    let (cream, grey, gold) = (art.color("cream"), art.color("grey_light"), art.color("gold"));
    let colour = art.color(help.colour);
    // Portrait strip: the hero (and Felyna's forms) standing on a little shelf.
    let shelf_y = 80;
    c.fill_rect_a(20, shelf_y, 96, 3, art.color("brown"), 255);
    let n = help.forms.len() as i32;
    for (k, s) in help.forms.iter().enumerate() {
        let x = 68 + (k as i32 * 2 - (n - 1)) * 16;
        draw_sprite(c, art, s, frame + k as u32 * 11, x, shelf_y, &Blit::default());
    }
    let name = HERO_NAMES[h];
    big_text(c, 130, 32, name, 3, colour, ink(art));
    c.text_outline(130 + big_width(name, 3) + 12, 40, help.role, cream, ink(art));
    // Hearts and the resource.
    let y = 62;
    let mut x = 130;
    x += c.text_outline(x, y, "HEARTS", grey, ink(art)) + 6;
    for _ in 0..help.hp {
        draw_sprite_centred(c, art, "hud.heart", 0, x + 3, y + 3, &Blit::default());
        x += 8;
    }
    x += 14;
    x += c.text_outline(x, y, help.resource, colour, ink(art)) + 6;
    for _ in 0..whey_sim::world::PIP_MAX {
        draw_sprite_centred(c, art, help.icon, 0, x + 3, y + 3, &Blit::default());
        x += 8;
    }
    let y = 76;
    let mut x = 130 + c.text_outline(130, y, "REFILL:", grey, ink(art)) + 6;
    x += c.text_outline(x, y, help.refill, cream, ink(art)) + 8;
    for s in help.refill_sprites {
        if let Some(sp) = art.sprite(s) {
            let f = sp.frame_at(frame);
            c.blit(f, (0, f.h as i32 / 2), x, y + 3, &Blit::default());
            x += f.w as i32 + 4;
        }
    }
    let flaw_y = 92;
    let flaw_x = 130 + c.text_outline(130, flaw_y, "FLAW:", art.color("red"), ink(art)) + 6;
    for (k, line) in whey_art::canvas::wrap(help.flaw, 620 - flaw_x).iter().enumerate() {
        c.text_outline(flaw_x, flaw_y + k as i32 * 10, line, art.color("orange"), ink(art));
    }
    // Ability table.
    let top = 122;
    c.text_outline(24, top, "BUTTON", grey, ink(art));
    c.text_outline(96, top, "ABILITY", grey, ink(art));
    c.text_outline(196, top, "COST", grey, ink(art));
    c.text_outline(DESC_X, top, "WHAT IT DOES", grey, ink(art));
    for (r, a) in help.abilities.iter().enumerate() {
        let y = top + 18 + r as i32 * 26;
        c.fill_rect_a(16, y - 6, 608, 24, ink(art), if r % 2 == 0 { 140 } else { 80 });
        let mut kx = 24;
        if a.keys.is_empty() {
            c.text_outline(kx, y, "ALWAYS", grey, ink(art));
        }
        for (k, act) in a.keys.iter().enumerate() {
            if k > 0 {
                kx += c.text_outline(kx, y, "+", grey, ink(art)) + 2;
            }
            kx += keycap(c, art, kx, y, d, *act) + 2;
        }
        c.text_outline(96, y, a.name, gold, ink(art));
        match a.cost {
            Cost::Free => {
                c.text_outline(196, y, "FREE", art.color("grey"), ink(art));
            }
            Cost::Pip => {
                draw_sprite_centred(c, art, help.icon, 0, 199, y + 3, &Blit::default());
                c.text_outline(206, y, "1", cream, ink(art));
            }
        }
        let lines = rich_wrap(a.desc, DESC_W, d);
        let dy = if lines.len() > 1 { -5 } else { 0 };
        for (k, line) in lines.iter().enumerate().take(2) {
            rich_outline(c, art, (DESC_X, y + dy + k as i32 * 11), line, d, cream);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn descriptions_fit_two_lines_on_every_device() {
        for d in DeviceKind::ALL {
            for h in &HEROES {
                for a in h.abilities {
                    let n = rich_wrap(a.desc, DESC_W, d).len();
                    assert!(n <= 2, "{} on {d:?} wraps to {n} lines", a.name);
                }
            }
        }
    }

    #[test]
    fn every_hero_has_a_page() {
        assert_eq!(PAGE_NAMES[1..], HERO_NAMES);
    }
}
