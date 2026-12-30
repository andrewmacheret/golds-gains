//! Software renderer for Golds Gains: No Whey Out.
//!
//! Everything is drawn into a 640x360 RGBA [`Canvas`] on the CPU, which the game shell
//! uploads as one texture per frame. Keeping rendering engine-free means screenshots and
//! visual checks can run headlessly (see `examples/snapshot.rs`).

mod challenge;
pub mod fx;
pub mod glyph;
pub mod help;
pub mod menus;
pub mod scene;
pub mod story;
pub mod ui;

use whey_art::{Art, Blit, Canvas, Rgba};
use whey_sim::room::RoomDef;
use whey_sim::{World, heroes::OTTO};

pub use whey_art;
pub use whey_sim;

pub const W: usize = 640;
pub const H: usize = 360;
/// Rooms are 40x22 tiles (352 px) drawn below an 8 px strip.
pub const OY: i32 = 8;

/// P1..P4 tag colours: red, blue, gold, pink.
pub const PLAYER_COLORS: [Rgba; 4] =
    [[229, 82, 79, 255], [101, 148, 232, 255], [255, 210, 90, 255], [244, 163, 203, 255]];

/// Ticks the room's title card takes to slide away once dismissed.
pub const CARD_OUT_TICKS: u32 = 15;

/// The room's title card (name and subtitle).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Card {
    #[default]
    Hidden,
    /// Up for `t` ticks; `ready` once a key press will dismiss it.
    Up { t: u32, ready: bool },
    /// Dismissed `t` ticks ago.
    Leaving { t: u32 },
}

/// Everything the renderer needs that isn't in the sim.
#[derive(Clone, Debug, Default)]
pub struct Hud {
    /// Which player (0-based) controls each hero.
    pub players: [Option<u8>; 4],
    /// Progress of the hold-to-reset, 0..=255.
    pub reset_hold: u8,
    /// Short status text in the top strip (recording, replaying, ...).
    pub status: String,
    /// Host save count, or None for standalone practice.
    pub banked_silver: Option<u32>,
    pub room_no: usize,
    pub room_count: usize,
    /// The room's title card.
    pub card: Card,
    /// Transient message (e.g. "room reloaded").
    pub toast: Option<String>,
    /// The device kind of whoever controls each hero, for button glyphs.
    pub devices: [Option<glyph::DeviceKind>; 4],
    /// P1's device kind (for the corner hints); `None` when nobody has joined.
    pub device: Option<glyph::DeviceKind>,
    /// The hero this screen's own player drives, when it isn't simply P1's (online).
    pub own: Option<usize>,
    /// Barks up right now: (hero, line). Cosmetic, from `whey_sim::barks::Barker`.
    pub barks: Vec<(usize, String)>,
    /// Bodies whose line is hushed (one voice per crowd), from `whey_sim::chorus::Chorus`.
    pub hushed: Vec<usize>,
}

pub struct View {
    pub art: Art,
    pub fx: fx::Fx,
}

impl View {
    pub fn new(art: Art) -> View {
        View { art, fx: fx::Fx::default() }
    }

    pub fn reset(&mut self) {
        self.fx.clear();
    }

    /// Call once after every sim step.
    pub fn after_step(&mut self, w: &World) {
        self.fx.absorb(&self.art, w);
        self.fx.step();
    }

    /// Screen-shake offset in canvas pixels for this frame.
    pub fn shake(&self, frame: u32) -> (i32, i32) {
        if self.fx.shake <= 0 {
            return (0, 0);
        }
        let k = self.fx.shake.min(6);
        let f = frame as i32;
        let x = ((f * 7919) % (2 * k + 1)) - k;
        let y = ((f * 104_729) % (k + 1)) - k / 2;
        (x / 2, y / 2)
    }

    /// Draw a room in play.
    pub fn draw_room(&self, c: &mut Canvas, def: &RoomDef, w: &World, hud: &Hud) {
        let art = &self.art;
        self.draw_world(c, def, w, hud);
        scene::tags(c, art, w, hud);
        scene::signs(c, art, w, hud);
        scene::speech(c, art, w, &hud.barks, &hud.hushed);
        scene::offscreen(c, art, w, hud);
        ui::hero_cards(c, art, w, hud);
        ui::top_strip(c, art, def, w, hud);
        ui::play_hints(c, art, w, hud);
        ui::banner(c, art, def, hud);
    }

    /// Just the room and what's in it: no sign or speech bubbles, hints, banner or HUD.
    /// Story dialog plays over this, so nothing pokes through the dialog box.
    pub fn draw_world(&self, c: &mut Canvas, def: &RoomDef, w: &World, hud: &Hud) {
        let art = &self.art;
        let formulas = hud.players[OTTO].is_some() && !w.heroes[OTTO].downed;
        scene::background(c, art, def, w.tick);
        scene::tiles(c, art, w);
        scene::mechanisms(c, art, w, formulas);
        scene::bodies(c, art, w, &self.fx, hud);
        scene::projectiles(c, art, w);
        scene::satisfied_marks(c, art, w);
        self.fx.draw(c, art);
        scene::darkness(c, art, w);
        scene::overlays(c, art, w, hud, formulas);
    }
}

/// Blit a sprite at its origin. Returns false (drawing nothing) if the sprite is missing.
pub fn draw_sprite(c: &mut Canvas, art: &Art, name: &str, t: u32, x: i32, y: i32, o: &Blit) -> bool {
    let Some(s) = art.sprite(name) else { return false };
    c.blit(s.frame_at(t), s.origin, x, y, o);
    true
}

/// Tenths of a pound as display text: 1350 -> "135", 25 -> "2.5".
pub fn lb_text(lb10: i32) -> String {
    if lb10 % 10 == 0 { format!("{}", lb10 / 10) } else { format!("{}.{}", lb10 / 10, (lb10 % 10).abs()) }
}
