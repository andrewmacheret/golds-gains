//! Sim events to sound effects.

use whey_sfx::Sfx;
use whey_sim::body::{CLIPPY, JIMOTHY};
use whey_sim::fixed::to_px;
use whey_sim::heroes::OTTO;
use whey_sim::{Ev, Event, Kind, World};

const HERO_JUMPS: [Sfx; 4] = [Sfx::JumpUruk, Sfx::JumpAndead, Sfx::JumpFelyna, Sfx::JumpOtto];

/// The sound for one sim event, if it has one.
pub fn sfx_for(ev: &Event, w: &World) -> Option<Sfx> {
    Some(match ev.kind {
        Ev::Jump(i) => HERO_JUMPS.get(i as usize).copied().unwrap_or(Sfx::JumpSmall),
        Ev::SuperJump(_) => Sfx::SuperJump,
        Ev::Land(heavy) => {
            if heavy != 0 {
                Sfx::HeavyLand
            } else {
                Sfx::Land
            }
        }
        Ev::Pickup(_) | Ev::Steal(_) => Sfx::Pickup,
        Ev::Throw(_) => Sfx::Throw,
        Ev::Toot(v) => Sfx::Toot(v % Sfx::TOOT_VARIANTS),
        Ev::Belch(v) => Sfx::Belch(v % Sfx::BELCH_VARIANTS),
        Ev::ButtThrust => Sfx::Thruster,
        Ev::Flame => Sfx::Flame,
        Ev::SleepGas => Sfx::GasHiss,
        Ev::Snack => Sfx::Snack,
        Ev::Chomp => Sfx::Chomp,
        Ev::Coffee | Ev::Plug => Sfx::PowerUp,
        Ev::Slurp | Ev::Drink => Sfx::Drink,
        Ev::Crash => Sfx::Crash,
        Ev::Station | Ev::Heal | Ev::Revive(_) => Sfx::Heal,
        Ev::Smash => Sfx::Smash,
        Ev::Break | Ev::Crumble(_) => Sfx::Break,
        Ev::ChargeAlert => Sfx::ChargeAlert,
        Ev::ChargeBonk => Sfx::HeavyLand,
        Ev::ChargeHit | Ev::Command | Ev::Pitch => Sfx::Grunt,
        Ev::Hit(j) => match w.bodies.get(j as usize).map(|b| &b.kind) {
            Some(Kind::Rat(_) | Kind::Archer(_)) => Sfx::RatHit,
            Some(Kind::Hero(_)) | None => return None,
            Some(_) => Sfx::ArrowHit,
        },
        Ev::Hurt(i) => {
            if i as usize == OTTO {
                Sfx::HurtOtto
            } else {
                Sfx::Hurt
            }
        }
        Ev::Tink | Ev::ShiftFail => Sfx::Tink,
        Ev::Down(_) => Sfx::Downed,
        Ev::Fizzle | Ev::Defeat(_) | Ev::Shift(_) | Ev::GetUp(_) | Ev::Raise(_) => Sfx::Poof,
        Ev::Wake(_) | Ev::TrashTalk => Sfx::Squeak,
        Ev::Sleep(_) => Sfx::Snore,
        Ev::Explode => Sfx::Explosion,
        Ev::Pit(_) | Ev::Noise(_) | Ev::Button(false) => return None,
        Ev::Bubble(_) => Sfx::BubbleCast,
        Ev::Pop(_) => Sfx::BubblePop,
        Ev::Freeze => Sfx::Freeze,
        Ev::Unfreeze => Sfx::Unfreeze,
        Ev::Summon | Ev::Dismiss => {
            let clippy = nearest_is_clippy(ev, w);
            match (&ev.kind, clippy) {
                (Ev::Summon, true) => Sfx::ClippySummon,
                (Ev::Dismiss, true) => Sfx::ClippyDismiss,
                _ => Sfx::Poof,
            }
        }
        Ev::Lever(_) | Ev::Button(true) | Ev::Lights => Sfx::Lever,
        Ev::Gate(_) => Sfx::Door,
        Ev::ArrowShot => Sfx::Arrow,
        Ev::Dart => Sfx::Dart,
        Ev::Chalk => Sfx::Chalk,
        Ev::Flee => Sfx::Panic,
        Ev::Bonk => Sfx::Smash,
        Ev::RopeBurn => Sfx::Flame,
        Ev::Fuse => Sfx::Heal,
        Ev::Hurl(_) => Sfx::Throw,
        Ev::ChainSnap(_) => Sfx::Break,
        Ev::Grease => Sfx::GasHiss,
        Ev::Slick => Sfx::Thruster,
        Ev::Clear => Sfx::Clear,
    })
}

/// Familiar events don't say which familiar; the body sitting at the event wins.
fn nearest_is_clippy(ev: &Event, w: &World) -> bool {
    let dist = |i: usize| {
        let b = &w.bodies[i];
        let (dx, dy) = (to_px(b.cx()) - ev.x, to_px(b.y) - ev.y);
        dx as i64 * dx as i64 + dy as i64 * dy as i64
    };
    w.bodies.len() > CLIPPY && dist(CLIPPY) <= dist(JIMOTHY)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world() -> World {
        let assets = whey_sim::assets_dir();
        let path = whey_sim::room_files(&assets).into_iter().next().expect("a room");
        World::new(&whey_sim::RoomDef::load(&path).expect("room loads"))
    }

    fn ev(kind: Ev) -> Event {
        Event { kind, x: 0, y: 0 }
    }

    #[test]
    fn hero_specific_sounds() {
        let w = world();
        assert_eq!(sfx_for(&ev(Ev::Jump(0)), &w), Some(Sfx::JumpUruk));
        assert_eq!(sfx_for(&ev(Ev::Jump(3)), &w), Some(Sfx::JumpOtto));
        assert_eq!(sfx_for(&ev(Ev::Jump(JIMOTHY as u16)), &w), Some(Sfx::JumpSmall));
        assert_eq!(sfx_for(&ev(Ev::Hurt(3)), &w), Some(Sfx::HurtOtto));
        assert_eq!(sfx_for(&ev(Ev::Hurt(0)), &w), Some(Sfx::Hurt));
        assert_eq!(sfx_for(&ev(Ev::Land(1)), &w), Some(Sfx::HeavyLand));
        assert_eq!(sfx_for(&ev(Ev::Land(0)), &w), Some(Sfx::Land));
    }

    #[test]
    fn variants_wrap_into_rendered_range() {
        let w = world();
        assert_eq!(sfx_for(&ev(Ev::Toot(9)), &w), Some(Sfx::Toot(1)));
        assert_eq!(sfx_for(&ev(Ev::Belch(2)), &w), Some(Sfx::Belch(2)));
        assert!(Sfx::ALL.contains(&Sfx::Toot(7)) && Sfx::ALL.contains(&Sfx::Belch(5)));
    }

    #[test]
    fn familiar_sound_follows_the_body_at_the_event() {
        let w = world();
        let at = |i: usize| (to_px(w.bodies[i].cx()), to_px(w.bodies[i].y));
        let (cx, cy) = at(CLIPPY);
        let (jx, jy) = at(JIMOTHY);
        if (cx, cy) != (jx, jy) {
            let e = Event { kind: Ev::Summon, x: cx, y: cy };
            assert_eq!(sfx_for(&e, &w), Some(Sfx::ClippySummon));
            let e = Event { kind: Ev::Dismiss, x: jx, y: jy };
            assert_eq!(sfx_for(&e, &w), Some(Sfx::Poof));
        }
    }

    #[test]
    fn silent_events() {
        let w = world();
        assert_eq!(sfx_for(&ev(Ev::Hit(0)), &w), None, "heroes have their own Hurt");
        assert_eq!(sfx_for(&ev(Ev::Noise(5)), &w), None);
        assert_eq!(sfx_for(&ev(Ev::Button(false)), &w), None);
    }
}
