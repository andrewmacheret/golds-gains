//! The paged help screen: a general controls page, one page per hero, then the refills.

use whey_art::canvas::text_width;
use whey_art::{Art, Blit, Canvas, Rgba};

use crate::glyph::{self, Act, DeviceKind, keycap, keycap_width, rich_outline, rich_wrap};
use crate::scene::draw_sprite_centred;
use crate::ui::{HERO_NAMES, big_text, big_width};
use crate::{W, draw_sprite};
use whey_sim::ability::Known;
use whey_sim::world::Refill;

pub const PAGES: usize = 6;
pub const PAGE_NAMES: [&str; PAGES] = ["CONTROLS", "URUK", "ANDEAD", "FELYNA", "OTTO", "REFILLS"];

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
    /// Learned partway through the campaign; until then the row is greyed out.
    pub learn: Option<whey_sim::Ability>,
}

pub struct HeroHelp {
    pub role: &'static str,
    pub colour: &'static str,
    pub resource: &'static str,
    pub icon: &'static str,
    /// Another way to charge, besides the refills that name this hero.
    pub refill_extra: &'static str,
    pub flaw: &'static str,
    pub forms: &'static [&'static str],
    pub abilities: &'static [Ability],
}

const fn ab(keys: &'static [Act], name: &'static str, cost: Cost, desc: &'static str) -> Ability {
    Ability { keys, name, cost, desc, learn: None }
}

/// An ability the campaign teaches partway through.
const fn learned(
    keys: &'static [Act],
    name: &'static str,
    cost: Cost,
    desc: &'static str,
    learn: whey_sim::Ability,
) -> Ability {
    Ability { keys, name, cost, desc, learn: Some(learn) }
}

use Cost::{Free, Pip};

pub const HEROES: [HeroHelp; 4] = [
    HeroHelp {
        role: "THE LEADER: JUMPS HIGH, LIFTS, THROWS, REVIVES",
        colour: "orc",
        resource: "SWOLL",
        icon: "hud.charge",
        refill_extra: "",
        flaw: "SUPPLEMENTS! PRE-WORKOUT GIVES 3 HUGE JUMPS, THEN HE CRASHES. A WATER FOUNTAIN CURES IT.",
        forms: &["uruk.idle"],
        abilities: &[
            ab(
                &[Act::Jump],
                "HIGH JUMP",
                Free,
                "THE HIGHEST JUMPER. ONLY URUK CLIMBS COLOURED HOLDS ({UP}), IF HE CAN SEE THEM.",
            ),
            ab(&[Act::Jump], "SUPER-JUMP", Free, "JUMP OFF A BRACED ANDEAD'S BACK. ONLY URUK HAS THE LEGS FOR IT."),
            ab(
                &[Act::Interact],
                "SPOT ME",
                Free,
                "THE ONLY LIFTER: FRIENDS, PLATES, NAPPING ENEMIES, UP TO 150 LB. AGAIN TO THROW.",
            ),
            ab(
                &[Act::UpDown],
                "THROW POWER",
                Free,
                "WHILE CARRYING: SETS THE ARC. POWER 0 SETS IT DOWN. PLATES ARE NEVER THROWN.",
            ),
            ab(
                &[Act::Jump, Act::Interact],
                "APEX THROW",
                Free,
                "THROW WHILE RISING: HE LETS GO AT THE TOP OF THE JUMP, FOR EXTRA HEIGHT.",
            ),
            learned(
                &[Act::Attack],
                "CHALK BULLET",
                Pip,
                "A FASTBALL OF CHALK: KNOCKS A RAT OUT COLD AND HITS TARGET BUTTONS.",
                whey_sim::Ability::ChalkBullet,
            ),
            ab(
                &[Act::A1],
                "SWOLL AURA",
                Pip,
                "DOWNED FRIENDS WITHIN 4 TILES GET UP, EVEN THROUGH WALLS. FREE IF NOBODY IS DOWN.",
            ),
            learned(
                &[Act::Interact],
                "HYDRA BELT",
                Free,
                "LIFT AND THROW ANDEAD TOO. HE MUST STAND UP AND LET GO OF HIS HOOKS.",
                whey_sim::Ability::Belt,
            ),
            ab(&[Act::A2], "COMMAND", Free, "SHOUT AT ANDEAD: COME HERE, HEEL, OR STOP CHARGING."),
            learned(
                &[Act::A3],
                "MLM PITCH",
                Free,
                "HOLD: HE PITCHES UPLINK AND NEARBY GYM RATS STOP TO LISTEN. SWAP AWAY: HE KEEPS GOING.",
                whey_sim::Ability::MlmPitch,
            ),
        ],
    },
    HeroHelp {
        role: "THE MUSCLE: BRACES, SMASHES AND CHARGES",
        colour: "zombie",
        resource: "RAGE",
        icon: "hud.rage",
        refill_extra: "",
        flaw: "CHARGES AT ANY AWAKE ENEMY HE SEES, EVEN THROUGH GLASS (ONLY A CHARGE BREAKS A MIRROR). WHEN NOBODY DRIVES HIM, HE FOLLOWS URUK.",
        forms: &["andead.idle"],
        abilities: &[
            ab(&[Act::Attack], "SMASH", Pip, "BREAKS CRACKED WALLS, FLIPS LEVERS AND KNOCKS ENEMIES OUT."),
            ab(&[Act::A1], "BACK DAY", Free, "BRACE, AND URUK CAN SUPER-JUMP OFF HIS BACK. {A1} AGAIN TO STAND UP."),
            ab(&[Act::Interact], "PULL", Free, "PULLS LEVERS, EVEN RUSTED STIFF ONES. FAMILIARS CAN'T BUDGE THOSE."),
            ab(
                &[Act::Interact],
                "HAUL URUK",
                Free,
                "DRAGS A DOWNED URUK ALONG THE FLOOR. ONTO ONE OF URUK'S REFILLS, AND URUK IS UP.",
            ),
            learned(
                &[Act::Interact],
                "MEATHOOKS",
                Free,
                "HOOK A 200 LB CRATE BESIDE HIM; {LR} DRAGS OR PUSHES IT. OVER A GAP IT DROPS IN AS A BRIDGE.",
                whey_sim::Ability::Meathooks,
            ),
            learned(
                &[Act::Attack],
                "HAMMER",
                Pip,
                "SMASH LAUNCHES NEARBY OBJECTS. CAN STRIKE EVEN WHILE FROZEN.",
                whey_sim::Ability::Hammer,
            ),
        ],
    },
    HeroHelp {
        role: "THE SHAPESHIFTER: GAS MAGIC AND ANIMAL FORMS",
        colour: "purple",
        resource: "GAS",
        icon: "hud.gas",
        refill_extra: "",
        flaw: "TURNING BACK INTO AN ELF LETS OUT A LOUD TOOT. IT WAKES UP SLEEPERS.",
        forms: &["felyna.idle", "panther.idle", "jimothy.idle"],
        abilities: &[
            ab(&[Act::Jump], "BUTT THRUSTER", Pip, "A FART OUT THE BACK: JUMP AGAIN IN MID-AIR (ELF ONLY)."),
            ab(&[Act::Attack], "THUNDER BELCH", Pip, "OUT THE FRONT: SHOVES LIGHT THINGS AND STUNS ENEMIES."),
            ab(&[Act::A1], "FARTFLAME", Pip, "OUT THE BACK: BURNS WEBS AND SINGES ENEMIES. FACE AWAY TO AIM."),
            learned(
                &[Act::A2],
                "SLEEPING GAS",
                Pip,
                "OUT THE BACK: A CLOUD BEHIND HER PUTS ENEMIES TO SLEEP.",
                whey_sim::Ability::SleepingGas,
            ),
            ab(&[Act::A3], "SHAPESHIFT", Free, "ELF (140 LB) <> PANTHER (95 LB, POUNCE: {ATTACK}). BACK TO ELF TOOTS."),
            ab(&[], "CAT FLAPS", Free, "ONLY THE PANTHER FITS THROUGH A CAT FLAP."),
            ab(
                &[Act::Interact],
                "JIMOTHY",
                Free,
                "AS AN ELF: 10 LB RACCOON. FITS VENTS, PULLS LEVERS, URUK CAN THROW HIM. {A3} RECALLS.",
            ),
            learned(
                &[Act::Down, Act::Interact],
                "SWEET PETE",
                Free,
                "AS AN ELF: A GLOWING SLUG. HOLD A WAY: HE FOLLOWS FLOORS, WALLS AND CEILINGS ROUND CORNERS AND LIGHTS THE DARK. SALT SENDS HIM HOME.",
                whey_sim::Ability::Pete,
            ),
            learned(
                &[Act::A2],
                "TELEFART",
                Pip,
                "WHILE STEERING JIMOTHY, SWAP PLACES. BOTH NEED FOOTING AND SPACE. LOUD!",
                whey_sim::Ability::Telefart,
            ),
        ],
    },
    HeroHelp {
        role: "THE GLASS CANNON: SPREADSHEET SORCERY",
        colour: "blue",
        resource: "BATTERY",
        icon: "hud.battery",
        refill_extra: "",
        flaw: "A WEAKLING WHO PANICS AND RUNS FROM ANY AWAKE RAT THAT GETS CLOSE.",
        forms: &["otto.idle"],
        abilities: &[
            ab(&[Act::Attack], "APPLY SLICER", Free, "DARTS FLY TO NEARBY ENEMIES AND TARGET BUTTONS."),
            learned(
                &[Act::A1],
                "PROTECT SHEET",
                Pip,
                "HOLD, PICK A FRIEND WITH {LR}, LET GO: A BUBBLE BLOCKS 1 HIT.",
                whey_sim::Ability::ProtectSheet,
            ),
            learned(
                &[Act::A2],
                "FREEZE PANES",
                Pip,
                "HOLD, PICK WITH {LR}, LET GO: FREEZES IT IN PLACE. UNFREEZE FREE.",
                whey_sim::Ability::FreezePanes,
            ),
            ab(&[Act::A3], "CLIPPY", Pip, "A FLYING HAND THAT FITS THROUGH BARS. {INTERACT} USES THINGS."),
            learned(
                &[Act::Down, Act::A3],
                "THE STAFF",
                Pip,
                "FACING A BONE PILE: RAISES ONE SKELETON THAT MARCHES ON, STOPS AT WALLS, CRUMBLES IF HIT.",
                whey_sim::Ability::Staff,
            ),
            learned(
                &[Act::Down, Act::A1],
                "PPT SLIDE",
                Pip,
                "GREASES THE FLOOR AHEAD. A CHARGING ANDEAD SLIDES THROUGH EVERYONE TO THE WALL.",
                whey_sim::Ability::Slide,
            ),
            learned(
                &[],
                "SUPER CLIPPY",
                Free,
                "CLIPPY PULLS STIFF LEVERS AND CARRIES UP TO 25 LB.",
                whey_sim::Ability::SuperClippy,
            ),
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

/// One line each on the controls page (`RULE_W` wide).
pub const RULES: [&str; 7] = [
    "GET ALL FOUR TO THE EXIT. PLAYING SOLO? {SWAP} SWAPS HERO; ANDEAD FOLLOWS URUK.",
    "{INTERACT} PULLS LEVERS. URUK LIFTS AND THROWS: {UD} SETS THE POWER, 0 SETS IT DOWN.",
    "EVERYONE STARTS EMPTY AND HOLDS ONE CHARGE. REFILLS NEVER RUN OUT: WALK BACK TO ONE.",
    "A BITE OR A BONK DOWNS YOU UNTIL URUK'S AURA. ARROWS AND BLASTS JUST KNOCK YOU FLYING.",
    "URUK DOWN? ANDEAD HAULS HIM ONTO HIS REFILL. HOLD {JUMP} WHILE DOWN: BACK TO THE START.",
    "KNOCKED-OUT ENEMIES JUST NAP. DOWNED HEROES STILL WEIGH ON PLATES. {UP} CLIMBS LADDERS.",
    "THE BOTTOM ROW SHOWS YOUR HERO'S BUTTONS. STUCK? HOLD {RESET}, OR GET A HINT IN THE MENU.",
];
const RULE_W: i32 = 560;

const DESC_X: i32 = 236;
pub const DESC_W: i32 = 640 - DESC_X - 14;

fn ink(art: &Art) -> Rgba {
    art.color("ink")
}

/// One line of flavor per refill, for the REFILLS page.
pub fn refill_blurb(r: Refill) -> &'static str {
    match r {
        Refill::Station => "UPLINK BRANDED. FIRST SCOOP FREE, THE NEXT FORTY ON AUTO-SHIP.",
        Refill::Drumstick => "NOBODY KNOWS WHERE IT CAME FROM. ANDEAD DIDN'T ASK.",
        Refill::Beans => "THE MAGICAL FRUIT. FELYNA CALLS THEM SPELL COMPONENTS.",
        Refill::Outlet => "OTTO'S LAPTOP HAS BEEN ON 2% SINCE THE Q3 REVIEW.",
        Refill::Burrito => "FELYNA WANTS THE BEANS. ANDEAD WANTS THE REST, WRAPPER INCLUDED.",
        Refill::Proffee => "PROTEIN PLUS COFFEE. GAINS FOR URUK, A CLEAN INBOX FOR OTTO.",
        Refill::Cola => "BUBBLES FOR FELYNA, CAFFEINE FOR OTTO. DO NOT SHAKE.",
        Refill::GainzBar => "37 G PROTEIN, 0 G FLAVOR. SIGN UP TWO FRIENDS FOR A FREE BOX!",
        Refill::Platter => "CHEAT DAY! ZERO CALORIES IF NOBODY LOGS IT IN A SPREADSHEET.",
    }
}

/// Every refill that charges hero `h`, by name.
pub fn refills_for(h: usize) -> Vec<&'static str> {
    Refill::ALL.iter().filter(|r| r.charges(h)).map(|r| r.name()).collect()
}

/// Draw help page `page` (0 = controls) for a reader on `d`. The caller dims the backdrop.
/// Abilities not in `known` yet are greyed out with where they're learned.
pub fn draw(c: &mut Canvas, art: &Art, page: usize, d: DeviceKind, frame: u32, known: Known) {
    let page = page.min(PAGES - 1);
    tabs(c, art, page, d);
    match page {
        0 => controls_page(c, art, d),
        p if p <= HEROES.len() => hero_page(c, art, p - 1, d, frame, known),
        _ => refills_page(c, art, d, frame),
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
    let col_w = 84;
    let cols: [i32; 5] = std::array::from_fn(|k| 196 + k as i32 * col_w);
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
            c.fill_rect_a(60, y - 4, 560, 15, ink(art), 90);
        }
        c.text_outline(70, y, name, cream, ink(art));
        for (k, dk) in DeviceKind::ALL.iter().enumerate() {
            let kw = keycap_width(*dk, *act);
            keycap(c, art, cols[k] + col_w / 2 - kw / 2, y, *dk, *act);
        }
    }
    let mut y = top + 30 + CONTROL_ROWS.len() as i32 * 15;
    for rule in RULES {
        for (k, line) in rich_wrap(rule, RULE_W, d).iter().enumerate() {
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

fn hero_page(c: &mut Canvas, art: &Art, h: usize, d: DeviceKind, frame: u32, known: Known) {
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
    // The resource.
    let y = 62;
    let mut x = 130;
    x += c.text_outline(x, y, help.resource, colour, ink(art)) + 6;
    for _ in 0..whey_sim::world::PIP_MAX {
        draw_sprite_centred(c, art, help.icon, 0, x + 3, y + 3, &Blit::default());
        x += 8;
    }
    let mut y = 76;
    let x = 130 + c.text_outline(130, y, "REFILLS:", grey, ink(art)) + 6;
    let mut refill = refills_for(h).join(", ");
    if !help.refill_extra.is_empty() {
        refill = format!("{refill}, OR {}", help.refill_extra);
    }
    for line in rich_wrap(&refill, 620 - x, d) {
        rich_outline(c, art, (x, y), &line, d, cream);
        y += 10;
    }
    let flaw_y = y + 6;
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
    // Rows shrink a little when a hero has more than eight, so the last stays above the footer.
    let row_h = 26.min(208 / help.abilities.len().max(1) as i32);
    for (r, a) in help.abilities.iter().enumerate() {
        let y = top + 18 + r as i32 * row_h;
        let locked = a.learn.is_some_and(|l| !known.has(l));
        let (gold, cream) = if locked { (art.color("grey"), art.color("grey")) } else { (gold, cream) };
        c.fill_rect_a(16, y - 6, 608, row_h - 2, ink(art), if r % 2 == 0 { 140 } else { 80 });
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
        let taught;
        let desc = match a.learn {
            Some(l) if locked => {
                taught = format!("NOT LEARNED YET. COMES FROM {}.", l.taught_at());
                taught.as_str()
            }
            _ => a.desc,
        };
        let lines = rich_wrap(desc, DESC_W, d);
        let dy = if lines.len() > 1 { -5 } else { 0 };
        for (k, line) in lines.iter().enumerate().take(2) {
            rich_outline(c, art, (DESC_X, y + dy + k as i32 * 11), line, d, cream);
        }
    }
}

fn refills_page(c: &mut Canvas, art: &Art, d: DeviceKind, frame: u32) {
    let (cream, grey, gold) = (art.color("cream"), art.color("grey_light"), art.color("gold"));
    let intro = [
        "EVERYONE STARTS A ROOM EMPTY. TOUCH A REFILL TO CHARGE EVERY HERO IT NAMES.",
        "REFILLS ARE BOLTED DOWN AND NEVER RUN OUT. USED YOUR CHARGE? WALK BACK FOR ANOTHER.",
    ];
    for (k, line) in intro.iter().enumerate() {
        let w = glyph::rich_width(line, d);
        rich_outline(c, art, (W as i32 / 2 - w / 2, 28 + k as i32 * 11), line, d, cream);
    }
    let (card_w, card_h, gap) = (200, 88, 6);
    let x0 = W as i32 / 2 - (3 * card_w + 2 * gap) / 2;
    let top = 56;
    for (k, r) in Refill::ALL.iter().enumerate() {
        let x = x0 + (k as i32 % 3) * (card_w + gap);
        let y = top + (k as i32 / 3) * (card_h + gap);
        c.fill_rect_a(x, y, card_w, card_h, ink(art), 150);
        c.rect(x, y, card_w, card_h, art.color("ink_soft"));
        draw_sprite_centred(c, art, r.sprite(), frame, x + 22, y + card_h / 2, &Blit::default());
        let tx = x + 46;
        c.text_outline(tx, y + 8, r.name(), gold, ink(art));
        // Who it charges: each hero's resource icon and name, in their colour.
        let heroes = r.heroes();
        let mut hx = tx;
        let hy = y + 22;
        if heroes.len() == HEROES.len() {
            for help in &HEROES {
                draw_sprite_centred(c, art, help.icon, 0, hx + 3, hy + 3, &Blit::default());
                hx += 9;
            }
            c.text_outline(hx + 2, hy, "EVERYONE", cream, ink(art));
        } else {
            for (n, &h) in heroes.iter().enumerate() {
                if n > 0 {
                    hx += c.text_outline(hx, hy, "+", grey, ink(art)) + 4;
                }
                draw_sprite_centred(c, art, HEROES[h].icon, 0, hx + 3, hy + 3, &Blit::default());
                hx += 9;
                hx += c.text_outline(hx, hy, HERO_NAMES[h], art.color(HEROES[h].colour), ink(art)) + 4;
            }
        }
        for (n, line) in whey_art::canvas::wrap(refill_blurb(*r), card_w - 52).iter().enumerate().take(4) {
            c.text_outline(tx, y + 38 + n as i32 * 10, line, grey, ink(art));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rules_fit_one_line_on_every_device() {
        for d in DeviceKind::ALL {
            for r in RULES {
                assert_eq!(rich_wrap(r, RULE_W, d).len(), 1, "{r} on {d:?}");
            }
        }
    }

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
        assert_eq!(PAGE_NAMES[1..=HEROES.len()], HERO_NAMES);
    }

    #[test]
    fn every_hero_has_a_refill_and_every_blurb_fits() {
        for (h, name) in HERO_NAMES.iter().enumerate().take(HEROES.len()) {
            assert!(!refills_for(h).is_empty(), "{name} has no refill");
        }
        for r in Refill::ALL {
            let n = whey_art::canvas::wrap(refill_blurb(r), 148).len();
            assert!(n <= 4, "{} blurb wraps to {n} lines", r.name());
        }
    }
}
