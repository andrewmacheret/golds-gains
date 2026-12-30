//! The second half of the gym. All lights and readouts follow simulation
//! state, including when watching a replay or rewinding online.
use crate::{OY, draw_sprite};
use whey_art::{Art, Blit, Canvas, Rgba, canvas::text_width};
use whey_sim::{Kind, World, challenge::*, fixed::to_px};

pub fn sprite(o: Object, w: &World) -> &'static str {
    match o {
        Object::Mill => "mill.head",
        Object::Silk => "silk",
        Object::Eggs => "eggs",
        Object::Cage => "cage_key",
        Object::Twins => "hydra.twins",
        Object::Dog if lured(w) => "dog",
        Object::Dog => "dog.pair",
        Object::Silver => "silver_card",
        Object::Pan => "pan",
        Object::Ice => "ice",
        Object::Steak => "steak",
        Object::Watch => "clockwork",
        Object::Shield => "dog",
        Object::Bomb => "crate.not_tnt",
        Object::Disc => "plate.45",
        Object::Ring => "ringcake",
    }
}
fn lured(w: &World) -> bool {
    w.heroes[2].form == whey_sim::Form::Panther && to_px(w.bodies[2].cx()) >= 448
}
fn cx(x: i32) -> i32 {
    x * 16 + 8
}
fn floor(y: i32) -> i32 {
    y * 16 + OY
}
struct Room<'a> {
    c: &'a mut Canvas,
    art: &'a Art,
    w: &'a World,
    ink: Rgba,
    light: Rgba,
    gold: Rgba,
    teal: Rgba,
    red: Rgba,
    metal: Rgba,
}
impl Room<'_> {
    fn label(&mut self, x: i32, y: i32, s: &str, col: Rgba) {
        let left = (x - text_width(s) / 2).clamp(2, 638 - text_width(s));
        self.c.text_outline(left, y, s, col, self.ink);
    }
    fn prop(&mut self, name: &str, x: i32, y: i32) {
        draw_sprite(self.c, self.art, name, self.w.tick, x, y, &Blit::default());
    }
    fn board(&mut self, title: &str, detail: &str) {
        let wd = (text_width(title).max(text_width(detail)) + 32).max(138);
        let x = 320 - wd / 2;
        for i in [x + 8, x + wd - 8] {
            self.c.fill_rect(i, 21, 2, 16, self.metal);
        }
        self.c.panel(x, 35, wd, 31, self.ink, self.metal);
        self.c.fill_rect(x + 3, 38, 2, 25, self.gold);
        self.c.fill_rect(x + wd - 5, 38, 2, 25, self.gold);
        self.label(320, 41, title, self.gold);
        self.label(320, 53, detail, self.light);
    }
    fn mark(&mut self, col: i32, row: i32, name: &str, color: Rgba) {
        let x = cx(col);
        let y = floor(row);
        self.c.fill_rect_a(x - 16, y - 14, 32, 14, color, 45);
        self.c.fill_rect(x - 16, y - 3, 32, 3, color);
        for i in -2..=2 {
            self.c.line(x + i * 6 - 2, y - 2, x + i * 6, y - 4, self.ink);
        }
        self.label(x, y - 49, name, color);
    }
    fn meter(&mut self, x: i32, y: i32, n: i32, full: i32) {
        self.c.panel(x - 35, y, 70, 7, self.ink, self.metal);
        self.c.fill_rect(x - 33, y + 2, 66 * n / full, 3, self.teal);
    }
    fn cardio(&mut self, p: &Puzzle, formulas: bool, done: bool) {
        let w = self.w;
        match p {
            Puzzle::Cardio { power, .. } => {
                self.board("TREADMILL GENERATOR", if done { "LIFT ONLINE" } else { "POWER THE LIFT" });
                let bug = w.bodies.iter().find(|b| matches!(b.kind, Kind::Object(Object::Mill))).unwrap();
                let x = to_px(bug.cx());
                let color = if bug.frozen { self.art.color("blue") } else { self.art.color("orc") };
                for i in -5..=5 {
                    self.c.disc(x + i * 10, 337, 7, color, 255);
                    self.c.line(x + i * 10, 339, x + i * 10 - 4, 345 + (i & 1) * 3, self.light);
                }
                for (x, y, len, frozen) in [(x - 58, 329, 116, bug.frozen), (288, 321, 112, *power == 0)] {
                    self.c.panel(x, y, len, 8, self.metal, self.ink);
                    let phase = if frozen { 0 } else { (w.tick / 2 % 8) as i32 };
                    for k in 0..len / 8 - 1 {
                        self.c.line(x + 3 + k * 8 + phase, y + 1, x + k * 8 + phase, y + 6, self.ink);
                    }
                }
                self.label(344, 256, "SPRINT", self.gold);
                self.meter(344, 269, *power as i32, 90);
                self.c.fill_rect_a(416, 285, 48, 43, self.teal, 38);
                self.c.rect(416, 285, 48, 43, self.teal);
                self.c.line(420, 298, 428, 290, self.light);
                self.label(440, 273, "SPIKE", self.teal);
                self.mark(36, 20, "LIFT", if done { self.teal } else { self.metal });
            }
            Puzzle::Web { burnt, regrow, .. } => {
                self.board(
                    "TRACE DEPENDENTS",
                    if *regrow > 0 {
                        "REWEAVING..."
                    } else if *burnt == 7 {
                        "EGGS DOWN   /   CAGE OPEN"
                    } else {
                        "CLUTCH  +  CAGE  +  CROSSING"
                    },
                );
                let nodes = [(13, 12), (17, 15), (21, 12), (24, 15), (24, 19)];
                for (a, b) in THREADS {
                    if *burnt & (1 << a) != 0 || *burnt & (1 << b) != 0 {
                        continue;
                    }
                    let (x, y) = nodes[a];
                    let (xx, yy) = nodes[b];
                    let col = if formulas { self.teal } else { self.metal };
                    self.c.line(cx(x), floor(y) + 7, cx(xx), floor(yy) + 7, col);
                    if formulas {
                        self.label((cx(x) + cx(xx)) / 2, (floor(y) + floor(yy)) / 2 - 5, ">", self.gold);
                    }
                }
                if *burnt == 0 {
                    self.prop("silk", cx(13), floor(13));
                    self.label(cx(13), 171, "FUSE", self.gold);
                }
                if *burnt != 7 {
                    for i in 0..4 {
                        self.c.fill_rect(478 + i * 7, 275, 3, 53, self.metal);
                    }
                    self.prop("padlock", 489, 310);
                }
                self.mark(10, 20, "THROW", self.gold);
            }
            Puzzle::Liars { heard, pit } => {
                self.board("THE BISNAKELES", "ONE SAFE DOOR   /   WHO TELLS THE TRUTH?");
                for (i, (letter, who, line)) in [
                    ("A", "OTTO", "=OR(B TRUE, EXIT A)"),
                    ("B", "FELYNA", "C TRUTHFUL OR EXIT C"),
                    ("C", "ANDEAD", "A TRUE  +  C FALSE"),
                ]
                .iter()
                .enumerate()
                {
                    let col = 9 + i as i32 * 9;
                    let x = cx(col);
                    let lit = heard & (1 << i) != 0;
                    let color = if lit { self.teal } else { self.gold };
                    self.c.panel(x - 18, 211, 36, 53, self.art.color("brown_dark"), self.ink);
                    self.c.rect(x - 14, 215, 28, 45, color);
                    self.label(x, 222, letter, color);
                    self.c.disc(x + 9, 241, 2, self.gold, 255);
                    self.prop("snake", x, 181);
                    self.c.panel(x - 66, 93, 132, 40, self.ink, color);
                    self.label(x, 101, who, color);
                    if lit && i == 2 {
                        self.label(x, 116, "A     +   C    ", self.light);
                        self.c.line(x - 29, 119, x - 26, 122, self.teal);
                        self.c.line(x - 26, 122, x - 21, 115, self.teal);
                        for dy in [-4, 4] {
                            self.c.line(x + 29, 119 - dy, x + 37, 119 + dy, self.red);
                        }
                    } else {
                        self.label(x, 116, if lit { line } else { "..." }, self.light);
                    }
                    self.mark(col - 3, 16, "PUMP", color);
                }
                self.prop("rat.idle", 27, 344);
                if *pit > 0 {
                    self.prop("rat.attack", 59, 344);
                }
            }
            Puzzle::Hydra { pantry, row, heads, cut, extra } => {
                self.board(
                    "HYDRA-SHAWN",
                    if done {
                        "ALL SIX DOWN"
                    } else if !pantry {
                        "TWO GUARDS   /   ONE COLLAR"
                    } else if *cut > 0 {
                        "STUMPS EXPOSED"
                    } else {
                        "EYES ON THE NEAREST HERO"
                    },
                );
                for (i, name) in ["SHAWN", "JON", "XIAN", "RON", "TRON", "VAUGHN"].iter().enumerate() {
                    if i / 3 < *row {
                        continue;
                    }
                    let col = 17 + (i / 3) as i32 * 10;
                    let x = cx(col + (i % 3) as i32);
                    let head = x + ((i % 3) as i32 - 1) * 28;
                    let y = 118 + (i % 2) as i32 * 34 + ((w.tick / 15 + i as u32) % 3) as i32;
                    let target = to_px(w.bodies[heads[i]].cx());
                    let neck = if heads[i] == 2 { self.art.color("orc") } else { self.art.color("orc_dark") };
                    let severed = *cut > 0 && i / 3 == *row;
                    self.c.panel(x - 5, 303, 11, 25, neck, self.ink);
                    if severed {
                        self.c.disc(x, 303, 5, self.red, 255);
                        continue;
                    }
                    for k in -4..=4 {
                        self.c.line(x + k, 305, head + k, y, if k == 3 { self.art.color("gas") } else { neck });
                    }
                    self.prop("hydra", head, y);
                    if *extra > 0 && i / 3 == *row && (i % 3) < *extra as usize {
                        self.prop("hydra", head + 12, y + 13);
                    }
                    self.label(head, y - 30, name, self.light);
                    self.c.disc(head + 4 * (target - head).signum(), y - 9, 2, self.gold, 255);
                }
                if !done {
                    let col = 17 + *row as i32 * 10;
                    self.mark(col - 5, 20, "START", self.gold);
                    self.mark(col + 3, 20, "PAW", self.teal);
                    if *cut > 0 {
                        self.meter(cx(col + 1), 260, *cut as i32, 480);
                    }
                }
                if !pantry {
                    self.label(cx(6), 235, "PANTRY", self.gold);
                }
            }
            _ => {}
        }
    }
    fn studio(&mut self, p: &Puzzle, done: bool) {
        let w = self.w;
        match p {
            Puzzle::Class { bells, hop } => {
                self.board("BARBARELLA'S STEP CLASS", "JUMP TO MOVE    /    MATCH THE STRIPES");
                let colors = ["orc", "zombie", "purple", "blue"].map(|s| self.art.color(s));
                for (j, name) in ["URUK", "ANDEAD", "FELYNA", "OTTO"].iter().enumerate() {
                    let y = 112 + j as i32 * 42;
                    self.c.panel(127, y - 23, 388, 38, self.ink, self.metal);
                    self.label(165, y - 7, name, colors[j]);
                    for slot in 0..5 {
                        let x = 218 + slot * 66;
                        self.c.fill_rect(x - 22, y + 3, 44, 3, self.metal);
                        if slot == CLASS_GOAL[j] {
                            for i in -3..=3 {
                                self.c.line(x + i * 5, y + 6, x + i * 5 + 3, y + 1, colors[j]);
                            }
                        }
                        self.label(x, y - 19, &slot.to_string(), self.light);
                    }
                    for (k, &(who, slot)) in CLASS_GATES[j].iter().enumerate() {
                        let x = 317 + k as i32 * 66;
                        let open = bells[who] == slot;
                        if !open {
                            self.c.fill_rect(x - 1, y - 4, 3, 12, self.red);
                        }
                        self.label(
                            x,
                            y - 15,
                            &format!("{}{}", ["U", "A", "F", "O"][who], slot),
                            if open { self.teal } else { self.gold },
                        );
                    }
                    let x = 218 + bells[j] * 66;
                    let t = if done { 0 } else { hop[j] as i32 };
                    let y = y - t * (20 - t) / 12;
                    self.c.fill_rect(x - 11, y - 4, 22, 3, self.light);
                    for dx in [-9, 9] {
                        self.c.panel(x + dx - 3, y - 9, 7, 13, colors[j], self.metal);
                    }
                }
                self.prop("bell.idle", cx(7), 326);
                self.label(cx(7), 271, "RESET", self.gold);
            }
            Puzzle::Yoga { card } => {
                self.board(
                    "HOT YOGA",
                    match card {
                        Card::Pool => "SILVER IN THE DEEP END",
                        Card::Surface => "UP IT COMES!",
                        Card::Shore | Card::Toss => "LEFT GOES UP   /   RIGHT GOES DOWN",
                        Card::Fetch => "UPWARD DOG",
                        Card::Bed => "TOP SHELF",
                    },
                );
                self.c.fill_rect_a(128, 264, 112, 80, self.art.color("pink"), 135);
                for i in 0..14 {
                    self.c.disc(132 + i * 8, 265, 5, self.light, 180);
                }
                self.label(cx(11), 303, "YOGURT", self.light);
                self.mark(30, 16, "PAW", self.teal);
                self.label(cx(23), 106, "BED", self.light);
                self.c.panel(cx(23) - 24, 144, 48, 8, self.red, self.ink);
                self.label(cx(19), 200, "UP", self.gold);
                self.label(cx(26), 222, "DOWN", self.gold);
                if lured(w) {
                    self.prop("dog", cx(28), 263);
                }
            }
            Puzzle::Couch { remote, channel, .. } => {
                let show = ["NATURE", "UPLINK TV", "SPREADSHEETS", "WRESTLING"][*channel as usize];
                self.board(
                    show,
                    match remote {
                        Remote::Potato => "POTATO HAS THE REMOTE",
                        Remote::Jimothy => "JIMOTHY HAS THE REMOTE",
                        Remote::Clippy => "OTTO HAS THE REMOTE",
                    },
                );
                if !done {
                    self.c.fill_rect_a(208, 216, 144, 112, self.art.color("purple"), 31);
                    for i in 0..3 {
                        self.c.panel(209 + i * 30, 266, 30, 30, self.art.color("red_dark"), self.ink);
                    }
                    self.c.panel(207, 287, 94, 10, self.red, self.ink);
                    self.c.disc(252, 276, 11, self.art.color("brown"), 255);
                    for x in [249, 255] {
                        self.c.disc(x, 274, 1, self.ink, 255);
                    }
                    self.c.panel(465, 269, 77, 51, self.metal, self.ink);
                    self.c.panel(469, 273, 69, 39, self.ink, self.light);
                    self.label(504, 279, show, self.teal);
                    self.prop(["panther.idle", "shake", "clippy.idle", "andead.charge"][*channel as usize], 504, 310);
                    for i in [-1, 1] {
                        self.c.line(504, 269, 504 + i * 14, 255, self.light);
                    }
                    self.mark(21, 20, "THROW", self.gold);
                    if *remote == Remote::Potato {
                        self.c.panel(cx(16) - 5, 319, 12, 8, self.ink, self.teal);
                    }
                    for h in 0..4 {
                        if whey_sim::challenge::transfixed(w, h) {
                            self.label(to_px(w.bodies[h].cx()), 242, "GLUED", self.gold);
                        }
                    }
                }
            }
            Puzzle::Dance { flames, barb, rogre, dim } => {
                self.board(
                    "BARBARELLA  +  ROGRE",
                    if done {
                        "TOGETHER AT LAST"
                    } else if *dim {
                        "LIGHTS LOW"
                    } else {
                        "FULL BEAM"
                    },
                );
                self.c.line(340, 67, 340, 102, self.light);
                self.c.disc(340, 123, 22, self.metal, 255);
                for i in -3..=3 {
                    for j in -3..=3 {
                        if i * i + j * j <= 11 {
                            let col = [self.teal, self.light, self.art.color("pink")]
                                [((i + j + 10 + w.tick as i32 / 9) % 3) as usize];
                            self.c.fill_rect(337 + i * 6, 120 + j * 6, 5, 5, col);
                        }
                    }
                }
                for i in 0..5 {
                    let col = [self.teal, self.art.color("pink")][(i + w.tick as i32 / 16) as usize % 2];
                    self.c.fill_rect_a(304 + i * 16, 165, 16, 163, col, if *dim { 65 } else { 28 });
                }
                self.prop(if *dim { "lever.stiff.on" } else { "lever.stiff.off" }, cx(27), floor(13));
                self.label(cx(27), 175, "DIM", self.light);
                for (i, x) in [14, 22].into_iter().enumerate() {
                    if flames[i] {
                        for j in 0..5 {
                            self.c.disc(
                                cx(x) + j * 4 - 8,
                                318 - j * 4 + (w.tick / 5 % 4) as i32,
                                8 - j,
                                self.art.color("orange"),
                                220,
                            );
                        }
                        self.c.disc(cx(x), 318, 6, self.gold, 255);
                        for dx in [-3, 3] {
                            self.c.disc(cx(x) + dx, 316, 1, self.ink, 255);
                        }
                    }
                }
                let beat = if done { (w.tick / 9 % 2) as i32 * 4 } else { 0 };
                let sway = if done { (w.tick / 18 % 2) as i32 * 6 - 3 } else { 0 };
                // Keep the dancers visible above the party once they meet.
                let (left, right, feet) = if done {
                    self.c.panel(301, 256, 78, 6, self.art.color("purple"), self.ink);
                    (327, 353, 256)
                } else {
                    (to_px(*barb), to_px(*rogre), 327)
                };
                self.prop("barbarella", left + sway, feet - beat);
                self.prop("rogre", right + sway, feet - 4 + beat);
                if done {
                    self.prop("hud.heart", 340, 215 - (w.tick / 3 % 24) as i32);
                } else {
                    self.label(left - 16, 259, "BARB", self.gold);
                    self.label(right + 16, 242, "ROGRE", self.light);
                }
                if let Some(b) = w.bodies.iter().find(|b| matches!(b.kind, Kind::Crate(_))) {
                    self.label(to_px(b.cx()), 284, "BEAT", self.teal);
                }
            }
            Puzzle::Kitchen { ready, served, knife, .. } => {
                self.board(
                    "RYBAK'S KITCHEN",
                    if done { "SERVICE COMPLETE" } else { "CHEF SUE   /   THREE DISHES TO THE PASS" },
                );
                for (i, dish) in ["FLAMBE", "FREEZE", "TENDERIZE"].iter().enumerate() {
                    let x = cx(10 + i as i32 * 5);
                    self.c.panel(x - 37, 101, 74, 44, self.light, self.ink);
                    self.c.fill_rect(x - 6, 99, 12, 6, self.metal);
                    self.c.text(x - text_width(dish) / 2, 111, dish, self.ink);
                    self.label(
                        x,
                        127,
                        if served[i] {
                            "SERVED"
                        } else if ready[i] {
                            "PLATE UP"
                        } else {
                            "PREP"
                        },
                        if ready[i] { self.art.color("teal_dark") } else { self.art.color("red_dark") },
                    );
                    self.c.line(x, 146, x, 262, self.metal);
                    self.c.disc(x, 262, 3, if ready[i] { self.teal } else { self.gold }, 255);
                }
                self.mark(31, 16, "PASS", self.teal);
                self.c.panel(cx(34) - 19, 177, 38, 6, self.metal, self.ink);
                self.prop("chef", cx(34), 177);
                self.label(cx(34), 138, "RYBAK", self.light);
                self.c.fill_rect_a(352, 267, 112, 60, self.red, 40);
                self.label(cx(25), 248, "KNIVES", self.red);
                if *knife > cx(22) * 256 {
                    let x = to_px(*knife);
                    self.c.panel(x - 9, 306, 14, 6, self.light, self.ink);
                    self.c.fill_rect(x + 5, 307, 6, 3, self.red);
                }
            }
            _ => {}
        }
    }
    fn vent(&mut self) {
        self.mark(14, 20, "LAUNCH", self.gold);
        self.c.line(cx(14), 268, cx(16), 230, self.gold);
        self.c.line(cx(16), 230, cx(16) - 8, 234, self.gold);
        self.c.line(cx(16), 230, cx(16) + 1, 238, self.gold);
        self.label(cx(21), 180, "VENT", self.teal);
        self.label(cx(24), 219, "DROP", self.metal);
    }
    fn storeroom(&mut self, p: &Puzzle, done: bool) {
        let w = self.w;
        match p {
            Puzzle::Keycard { card, alarm, .. } => {
                let blocked = w
                    .bodies
                    .iter()
                    .any(|b| matches!(b.kind, Kind::Crate(_)) && (15..=18).contains(&whey_sim::fixed::to_tile(b.cx())));
                self.board(
                    "SECURITY",
                    if *alarm > 0 {
                        "ALARM!"
                    } else if done {
                        "ACCESS GRANTED"
                    } else if blocked {
                        "CAMERA BLOCKED"
                    } else {
                        "CAMERA ONLINE"
                    },
                );
                self.vent();
                self.c.panel(cx(17) - 12, 227, 23, 13, self.metal, self.ink);
                for i in -1..=1 {
                    self.c.line(
                        cx(17),
                        240,
                        cx(17) + i * 22,
                        if blocked { 300 } else { 327 },
                        if blocked { self.teal } else { self.red },
                    );
                }
                self.c.fill_rect(cx(15) - 8, 325, 64, 3, if blocked { self.teal } else { self.gold });
                self.mark(31, 13, "SWIPE", self.teal);
                self.c.panel(cx(31) - 8, 189, 16, 27, self.ink, self.metal);
                self.c.fill_rect(cx(31) - 5, 194, 10, 3, if done { self.teal } else { self.red });
                let j = &w.bodies[whey_sim::body::JIMOTHY];
                let (x, y) = match card {
                    Key::Chet => (cx(26), 182),
                    Key::Jimothy => (to_px(j.cx()), to_px(j.y) + OY - 3),
                    Key::Reader => (cx(31), 203),
                };
                self.prop("silver_card", x, y);
            }
            Puzzle::Quota { reps, chalk, closed, out } => {
                self.board(
                    "MEMBERSHIP SERVICES",
                    if *out {
                        "FINE PRINT"
                    } else if *closed {
                        "CANCELLATIONS CLOSED"
                    } else if *chalk {
                        "THREE REPS TO GO"
                    } else {
                        "INVISIBLE SALES TEAM"
                    },
                );
                self.c.panel(288, 242, 80, 86, self.art.color("bg_deep"), self.metal);
                self.label(cx(20), 252, "CANCEL", self.light);
                self.mark(17, 20, "DOOR", self.gold);
                self.mark(24, 20, "FEES", self.teal);
                if *closed {
                    for i in 0..5 {
                        self.c.fill_rect(290, 266 + i * 12, 76, 4, self.metal);
                    }
                }
                for (i, r) in reps.iter().enumerate() {
                    let x = to_px(*r);
                    let y = 317 - 18 * i as i32 - (w.tick / 12 % 3) as i32;
                    if *chalk {
                        self.prop("quasit", x, y);
                    } else {
                        for dx in [-3, 3] {
                            self.c.disc(x + dx, y - 9, 1, self.gold, 220);
                        }
                    }
                }
            }
            Puzzle::Statues { dial, weight } => {
                self.board("STATUE GARDEN", "TWO RIDDLES   /   ONE WAY OUT");
                self.mark(1, 20, "BONES", self.teal);
                self.prop("portrait.uruk", cx(17), 136);
                self.label(cx(17), 90, "WHAT DO YOU LIFT BUT NEVER TAKE HOME?", self.light);
                self.mark(17, 11, "", if *weight { self.teal } else { self.gold });
                self.prop("portrait.andead", cx(30), 155);
                for (i, line) in ["1 M TABLE", "ANTS AT 1 M/S", "TURN ON CONTACT", "LAST ANT OFF?"].iter().enumerate() {
                    self.label(cx(30), 163 + i as i32 * 12, line, self.light);
                }
                self.label(cx(30), 245, &format!("{} SEC", dial), self.gold);
                self.mark(30, 20, "SET", self.gold);
            }
            Puzzle::Panic { alarm, parked, broken, pressed } => {
                self.board(
                    "PANIC BUTTON",
                    if done {
                        "OVERRIDE ACCEPTED"
                    } else if *alarm > 0 {
                        "INTRUDER!"
                    } else {
                        "QUIET PLEASE"
                    },
                );
                self.c.panel(cx(6) - 14, 280, 28, 48, self.metal, self.ink);
                self.c.disc(cx(6), 296, 10, if done || *pressed { self.teal } else { self.red }, 255);
                self.label(cx(6), 265, "PANIC", self.red);
                self.mark(10, 20, "BONES", self.metal);
                self.mark(14, 20, "", if *parked { self.teal } else { self.gold });
                self.label(cx(13), 251, "HERE", if *parked { self.teal } else { self.gold });
                self.label(cx(20), 245, "GUARD", self.light);
                self.label(cx(16), 257, "SLIDE", self.teal);
                if *alarm > 0 {
                    self.label(320, 91, &format!("{} SEC", alarm.div_ceil(60)), self.red);
                    self.meter(320, 106, *alarm as i32, 480);
                }
                if *broken {
                    self.label(cx(24), 252, "CLEAR", self.teal);
                }
            }
            Puzzle::Dod { stage, clock, claw, look } => {
                let lines = [
                    "SWAP THE CARD",
                    "FIRE",
                    "ICE",
                    "CHALK",
                    "SMASH",
                    "FREEZE TIME",
                    "MIMIC-ROWAVE",
                    "SPECIAL DELIVERY",
                    "SLAM IT SHUT",
                    "UNDOD",
                ];
                self.board("DOD'S LOST AND FOUND", lines[*stage as usize]);
                self.prop("lost_and_found", cx(9), floor(12));
                if *stage < 5 {
                    self.prop("dod.idle", cx(30), floor(20));
                    self.label(
                        cx(30),
                        249,
                        if *look > 0 {
                            "WATCHING"
                        } else if *stage == 0 {
                            "POCKET"
                        } else {
                            "PAPER"
                        },
                        self.gold,
                    );
                    if *stage == 0 {
                        self.prop("silver_card", cx(30) + 12, 299);
                    }
                    for (i, (x, name, col)) in [
                        (28, "FIRE", self.red),
                        (14, "ICE", self.teal),
                        (19, "CHALK", self.light),
                        (22, "SMASH", self.gold),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        if i + 1 < *stage as usize {
                            continue;
                        }
                        self.label(cx(x), 227, name, col);
                        if i != 1 {
                            self.prop("dog", cx(x), 262);
                        }
                        self.c.ring(cx(x), if i == 1 { 269 } else { 251 }, 16, col, 220);
                    }
                    if *stage > 0 {
                        let y = if *claw == 0 { 292 } else { 150 };
                        self.c.line(cx(12), 72, cx(12), y, self.metal);
                        for dx in [-10, 10] {
                            self.c.line(cx(12), y, cx(12) + dx, y + 11, self.gold);
                        }
                    }
                } else {
                    self.c.panel(350, 282, 52, 46, self.metal, self.ink);
                    self.c.panel(353, 288, 42, 32, self.ink, self.gold);
                    self.label(cx(23), 268, "MIMIC", self.gold);
                    if *stage == 5 {
                        self.label(cx(12), 221, &format!("{} SEC", clock.div_ceil(60)), self.red);
                    }
                }
            }
            Puzzle::Mil { stage, gold, .. } => {
                let phase = [
                    "PITCH  +  GAS",
                    "HOLLOW RINGS",
                    "FREEZE",
                    "CHALK",
                    "HAMMER",
                    "FIND THE SOUP",
                    "GAS  +  FIRE",
                    "CRACK THE GOLEM",
                    "BURN THE SEAMS",
                    "TRADE 4 SILVER",
                    "GOLD!",
                ];
                self.board("MIL", phase[*stage as usize]);
                if !done {
                    self.prop("portrait.mil", cx(35), 131);
                }
                match *stage {
                    0 => {
                        self.prop("brody.idle", cx(13), 328);
                        self.prop("logan.idle", cx(15), 328);
                        self.label(cx(11), 244, "PITCH", self.gold);
                    }
                    1..=4 => {
                        for (i, (x, row, name)) in
                            [(28, 13, "FIRE"), (16, 20, "ICE"), (19, 20, "CHALK"), (24, 20, "HAMMER")]
                                .into_iter()
                                .enumerate()
                        {
                            if i + 1 < *stage as usize {
                                continue;
                            }
                            let y = floor(row);
                            for k in 0..4 {
                                if i != 1 || k != 3 {
                                    self.prop("ringcake", cx(x), y - 13 * k);
                                }
                            }
                            self.label(
                                cx(x),
                                y - 73,
                                name,
                                if i + 1 == *stage as usize { self.gold } else { self.metal },
                            );
                        }
                        if *stage == 1 {
                            self.vent();
                        }
                    }
                    5 | 6 => {
                        self.c.disc(cx(15), 312, 21, self.art.color("orange"), 195);
                        self.c.panel(cx(15) - 24, 309, 48, 19, self.metal, self.ink);
                        self.label(cx(15), 264, "GHOULASH", self.gold);
                    }
                    7 | 8 => {
                        self.mark(15, 20, "LAUNCH", self.gold);
                        let almond = self.art.color("brown");
                        for side in [-1, 1] {
                            for (j, dx) in [26, 36, 39, 40].into_iter().enumerate() {
                                let x = cx(18) + side * dx;
                                let y = 224 + j as i32 * 13 + (w.tick / 18 % 3) as i32 * side;
                                self.c.disc(x, y, 12, self.ink, 255);
                                self.c.disc(x, y, 10, almond, 255);
                                self.c.disc(x - 3, y - 4, 4, self.light, 210);
                            }
                        }
                        for i in 0..7 {
                            let y = 326 - i * 17;
                            let radius = [23, 18, 15, 16, 19, 23, 22][i as usize];
                            self.c.panel(cx(18) - radius, y - 16, 2 * radius, 18, almond, self.ink);
                            self.c.fill_rect(cx(18) - radius + 2, y - 15, 2 * radius - 4, 3, self.light);
                            self.c.line(
                                cx(18) - 13,
                                y - 3,
                                cx(18) + 11,
                                y - 14,
                                if *stage == 8 { self.red } else { self.metal },
                            );
                        }
                        self.prop("almond", cx(18), 210);
                        self.label(cx(18), 148, "GOLEM", self.gold);
                    }
                    _ => {
                        self.prop("vending_machine", cx(31), 328);
                        self.label(cx(31), 249, if *gold { "GOLD" } else { "4 SILVER" }, self.gold);
                    }
                }
            }
            _ => {}
        }
    }
}
pub fn draw(c: &mut Canvas, art: &Art, w: &World, formulas: bool) {
    let Some(ch) = &w.challenge else {
        return;
    };
    let mut room = Room {
        c,
        art,
        w,
        ink: art.color("ink"),
        light: art.color("cream"),
        gold: art.color("gold"),
        red: art.color("red"),
        teal: art.color("teal"),
        metal: art.color("grey"),
    };
    room.cardio(&ch.puzzle, formulas, ch.solved);
    room.studio(&ch.puzzle, ch.solved);
    room.storeroom(&ch.puzzle, ch.solved);
}
