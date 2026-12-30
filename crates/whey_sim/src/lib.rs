//! Deterministic simulation for Golds Gains: No Whey Out.
//!
//! Pure Rust, integer fixed-point, no engine dependencies. The same inputs
//! always produce the same world, which is what lets room-solution replays
//! run headlessly in `cargo test`.

// Bodies are addressed by stable index throughout the sim, so index loops are the clearest form.
#![allow(clippy::needless_range_loop)]

pub mod ability;
pub mod bag;
pub mod barks;
pub mod body;
pub mod bouldering;
pub mod brody;
pub mod challenge;
pub mod chorus;
pub mod enemies;
pub mod fixed;
pub mod heroes;
pub mod input;
pub mod logan;
pub mod mechs;
pub mod npcs;
pub mod physics;
pub mod preview;
pub mod replay;
pub mod room;
pub mod script;
pub mod seesaw;
pub mod spotters;
pub mod squeak;
pub mod swarm;
pub mod tiles;
pub mod waiver;
pub mod world;

pub use ability::Ability;
pub use body::{Form, HeroId, Kind};
pub use input::{Buttons, TickInput};
pub use replay::{Recorder, Replay};
pub use room::{RoomDef, RoomError, assets_dir, load_room, room_files};
pub use world::{Ev, Event, World};
