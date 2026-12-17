//! Procedural sound effects for *Golds Gains: No Whey Out*.
//!
//! Everything is synthesised at runtime from code (no audio assets, no dependencies):
//! an sfxr-style chiptune voice ([`sfxr`]) for the general game sounds plus dedicated
//! body-noise synths ([`fart`], [`belch`]) for Felyna's gas magic and Andead's grunts.
//! Output is mono at [`SAMPLE_RATE`], fully deterministic, and can be encoded straight
//! to 16-bit PCM WAV bytes with [`render_wav`]. Character voices (babble, grunts and
//! recorded overrides) live in [`voice`].

mod body_noises;
pub mod dsp;
pub mod presets;
pub mod rng;
mod sfxr;
pub mod voice;
mod wav;

pub use body_noises::{BelchParams, FartParams, belch, fart};
pub use rng::Rng;
pub use sfxr::{SfxrParams, Waveform, sfxr};
pub use voice::{Recordings, Speaker, babble, grunt};
pub use wav::{decode_wav, encode_wav};

pub const SAMPLE_RATE: u32 = 44_100;

/// Peak level every rendered sound is normalised to.
const TARGET_PEAK: f32 = 0.85;

/// Every sound effect in the game.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Sfx {
    JumpUruk,
    JumpAndead,
    JumpFelyna,
    JumpOtto,
    /// Jimothy the raccoon / any tiny hop.
    JumpSmall,
    /// Launched off Andead's back: big rising whoosh/boing.
    SuperJump,
    Land,
    /// Andead landing (thud).
    HeavyLand,
    /// Lift an ally/object.
    Pickup,
    Throw,
    Hurt,
    /// Otto's high "eep".
    HurtOtto,
    /// Hero knocked out.
    Downed,
    /// Uruk's Swoll Aura.
    Heal,
    Lever,
    Door,
    /// Andead's overhead swing impact.
    Smash,
    /// Cracked wall / mirror shattering.
    Break,
    /// Andead's "HRRNGH".
    Grunt,
    /// Andead spots an enemy: "!" brass stab.
    ChargeAlert,
    /// Andead's stampede charge.
    Charge,
    Arrow,
    ArrowHit,
    /// Otto's Protect Sheet.
    BubbleCast,
    BubblePop,
    /// Freeze Panes.
    Freeze,
    Unfreeze,
    /// Apply Slicer magic dart.
    Dart,
    ClippySummon,
    ClippyDismiss,
    /// Shapeshift puff.
    Poof,
    /// Gym rat squeak.
    Squeak,
    RatHit,
    /// Room cleared jingle.
    Clear,
    /// UI cursor blip.
    Blip,
    /// Player joined.
    Join,
    /// Swap hero.
    Swap,
    /// Fart variant `0..Sfx::TOOT_VARIANTS` (larger values wrap): 0 classic, 1 squeaker,
    /// 2 long rumble, 3 staccato brap, 4 wet, 5 trumpet, 6 motor-boat flutter, 7 tiny pfft.
    Toot(u8),
    /// Belch variant `0..Sfx::BELCH_VARIANTS` (larger values wrap): 0 standard, 1 short urp,
    /// 2 epic rolling, 3 hiccup-burp, 4 high elf brrp, 5 thunderous low.
    Belch(u8),
    /// Fartflame-thrower.
    Flame,
    /// Sleeping Gas: quiet "silent but deadly" hiss.
    GasHiss,
    /// Butt Thruster turbo boost.
    Thruster,
    /// Uruk gulps a supplement shake.
    Drink,
    /// Sugar crash "wah-wah".
    Crash,
    /// Projectile bounces off armour.
    Tink,
    Snack,
    /// Room reset rewind.
    Reset,
    /// Otto's "nope nope" squeaks.
    Panic,
    Chalk,
    Explosion,
    /// Sleeping rat snore (quiet).
    Snore,
    /// Andead eats at a food refill: big wet crunches.
    Chomp,
    /// Otto's laptop recharging: a rising electric arpeggio.
    PowerUp,
}

impl Sfx {
    pub const TOOT_VARIANTS: u8 = 8;
    pub const BELCH_VARIANTS: u8 = 6;

    /// Every sound, including all `Toot(0..=7)` and `Belch(0..=5)` variants, in a stable order.
    pub const ALL: &'static [Sfx] = &[
        Sfx::JumpUruk,
        Sfx::JumpAndead,
        Sfx::JumpFelyna,
        Sfx::JumpOtto,
        Sfx::JumpSmall,
        Sfx::SuperJump,
        Sfx::Land,
        Sfx::HeavyLand,
        Sfx::Pickup,
        Sfx::Throw,
        Sfx::Hurt,
        Sfx::HurtOtto,
        Sfx::Downed,
        Sfx::Heal,
        Sfx::Lever,
        Sfx::Door,
        Sfx::Smash,
        Sfx::Break,
        Sfx::Grunt,
        Sfx::ChargeAlert,
        Sfx::Charge,
        Sfx::Arrow,
        Sfx::ArrowHit,
        Sfx::BubbleCast,
        Sfx::BubblePop,
        Sfx::Freeze,
        Sfx::Unfreeze,
        Sfx::Dart,
        Sfx::ClippySummon,
        Sfx::ClippyDismiss,
        Sfx::Poof,
        Sfx::Squeak,
        Sfx::RatHit,
        Sfx::Clear,
        Sfx::Blip,
        Sfx::Join,
        Sfx::Swap,
        Sfx::Toot(0),
        Sfx::Toot(1),
        Sfx::Toot(2),
        Sfx::Toot(3),
        Sfx::Toot(4),
        Sfx::Toot(5),
        Sfx::Toot(6),
        Sfx::Toot(7),
        Sfx::Belch(0),
        Sfx::Belch(1),
        Sfx::Belch(2),
        Sfx::Belch(3),
        Sfx::Belch(4),
        Sfx::Belch(5),
        Sfx::Flame,
        Sfx::GasHiss,
        Sfx::Thruster,
        Sfx::Drink,
        Sfx::Crash,
        Sfx::Tink,
        Sfx::Snack,
        Sfx::Reset,
        Sfx::Panic,
        Sfx::Chalk,
        Sfx::Explosion,
        Sfx::Snore,
        Sfx::Chomp,
        Sfx::PowerUp,
    ];

    /// Stable snake_case file-ish name, e.g. `"jump_uruk"`, `"toot_3"`, `"belch_0"`.
    /// Variant numbers are reported after wrapping, so names map 1:1 to rendered audio.
    pub fn name(self) -> String {
        let s = match self {
            Sfx::Toot(v) => return format!("toot_{}", v % Self::TOOT_VARIANTS),
            Sfx::Belch(v) => return format!("belch_{}", v % Self::BELCH_VARIANTS),
            Sfx::JumpUruk => "jump_uruk",
            Sfx::JumpAndead => "jump_andead",
            Sfx::JumpFelyna => "jump_felyna",
            Sfx::JumpOtto => "jump_otto",
            Sfx::JumpSmall => "jump_small",
            Sfx::SuperJump => "super_jump",
            Sfx::Land => "land",
            Sfx::HeavyLand => "heavy_land",
            Sfx::Pickup => "pickup",
            Sfx::Throw => "throw",
            Sfx::Hurt => "hurt",
            Sfx::HurtOtto => "hurt_otto",
            Sfx::Downed => "downed",
            Sfx::Heal => "heal",
            Sfx::Lever => "lever",
            Sfx::Door => "door",
            Sfx::Smash => "smash",
            Sfx::Break => "break",
            Sfx::Grunt => "grunt",
            Sfx::ChargeAlert => "charge_alert",
            Sfx::Charge => "charge",
            Sfx::Arrow => "arrow",
            Sfx::ArrowHit => "arrow_hit",
            Sfx::BubbleCast => "bubble_cast",
            Sfx::BubblePop => "bubble_pop",
            Sfx::Freeze => "freeze",
            Sfx::Unfreeze => "unfreeze",
            Sfx::Dart => "dart",
            Sfx::ClippySummon => "clippy_summon",
            Sfx::ClippyDismiss => "clippy_dismiss",
            Sfx::Poof => "poof",
            Sfx::Squeak => "squeak",
            Sfx::RatHit => "rat_hit",
            Sfx::Clear => "clear",
            Sfx::Blip => "blip",
            Sfx::Join => "join",
            Sfx::Swap => "swap",
            Sfx::Flame => "flame",
            Sfx::GasHiss => "gas_hiss",
            Sfx::Thruster => "thruster",
            Sfx::Drink => "drink",
            Sfx::Crash => "crash",
            Sfx::Tink => "tink",
            Sfx::Snack => "snack",
            Sfx::Reset => "reset",
            Sfx::Panic => "panic",
            Sfx::Chalk => "chalk",
            Sfx::Explosion => "explosion",
            Sfx::Snore => "snore",
            Sfx::Chomp => "chomp",
            Sfx::PowerUp => "power_up",
        };
        s.to_owned()
    }

    /// Suggested playback gain (0..=1) so quiet ambience sits under the mix.
    pub fn gain(self) -> f32 {
        match self {
            Sfx::Toot(_) | Sfx::Belch(_) | Sfx::Explosion => 1.0,
            Sfx::Smash => 0.9,
            Sfx::Break | Sfx::Thruster | Sfx::HeavyLand | Sfx::Grunt | Sfx::Chomp => 0.8,
            Sfx::SuperJump
            | Sfx::Hurt
            | Sfx::Downed
            | Sfx::Charge
            | Sfx::Flame
            | Sfx::Clear
            | Sfx::Door
            | Sfx::ChargeAlert
            | Sfx::HurtOtto => 0.7,
            Sfx::Crash | Sfx::Lever => 0.65,
            Sfx::Squeak | Sfx::Tink => 0.45,
            Sfx::Blip => 0.4,
            Sfx::GasHiss => 0.35,
            Sfx::Snore => 0.3,
            Sfx::Land | Sfx::Dart | Sfx::Swap | Sfx::Chalk => 0.5,
            Sfx::Pickup | Sfx::BubblePop | Sfx::ClippyDismiss | Sfx::Snack => 0.55,
            _ => 0.6,
        }
    }
}

/// Render to mono f32 samples in `[-1, 1]` at [`SAMPLE_RATE`]. Fully deterministic.
pub fn render(sfx: Sfx) -> Vec<f32> {
    finish(presets::raw(sfx))
}

/// Render and encode as a complete RIFF/WAVE file: PCM, 1 channel, 16-bit, [`SAMPLE_RATE`].
pub fn render_wav(sfx: Sfx) -> Vec<u8> {
    encode_wav(&render(sfx), SAMPLE_RATE)
}

/// Shared mastering: sanitise, remove DC/rumble, trim silence, normalise, de-click.
fn finish(mut s: Vec<f32>) -> Vec<f32> {
    for x in &mut s {
        if !x.is_finite() {
            *x = 0.0;
        }
    }
    dsp::highpass(&mut s, 30.0);
    let threshold = dsp::peak(&s) * 1e-3;
    dsp::trim_end(&mut s, threshold);
    dsp::fade_edges(&mut s, 0.002, 0.006);
    dsp::normalize(&mut s, TARGET_PEAK);
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn every_sound_renders_sane_audio() {
        for &sfx in Sfx::ALL {
            let s = render(sfx);
            let secs = dsp::seconds_of(&s);
            assert!((0.03..2.0).contains(&secs), "{sfx:?} lasts {secs}s");
            assert!(s.iter().all(|x| x.is_finite()), "{sfx:?} has NaN/inf");
            let peak = dsp::peak(&s);
            assert!(peak > 0.05 && peak <= 1.0, "{sfx:?} peak {peak}");
            let mean = s.iter().sum::<f32>() / s.len() as f32;
            assert!(mean.abs() < 0.02, "{sfx:?} DC offset {mean}");
            assert!((0.0..=1.0).contains(&sfx.gain()));
        }
    }

    #[test]
    fn render_is_deterministic() {
        for &sfx in Sfx::ALL {
            assert_eq!(render(sfx), render(sfx), "{sfx:?}");
        }
    }

    #[test]
    fn variants_are_distinct() {
        let toots: Vec<_> = (0..Sfx::TOOT_VARIANTS).map(|v| render(Sfx::Toot(v))).collect();
        let belches: Vec<_> = (0..Sfx::BELCH_VARIANTS).map(|v| render(Sfx::Belch(v))).collect();
        for group in [&toots, &belches] {
            for (i, a) in group.iter().enumerate() {
                for b in &group[i + 1..] {
                    assert_ne!(a, b);
                }
            }
        }
    }

    #[test]
    fn all_lists_every_variant_with_unique_names() {
        let toots = Sfx::ALL.iter().filter(|s| matches!(s, Sfx::Toot(_))).count();
        let belches = Sfx::ALL.iter().filter(|s| matches!(s, Sfx::Belch(_))).count();
        assert_eq!((toots, belches), (8, 6));
        let names: HashSet<_> = Sfx::ALL.iter().map(|s| s.name()).collect();
        assert_eq!(names.len(), Sfx::ALL.len());
        assert!(names.contains("jump_uruk") && names.contains("toot_3"));
        assert!(names.contains("belch_0"));
        assert_eq!(Sfx::Toot(11).name(), "toot_3");
    }

    #[test]
    fn wav_header_and_clamping() {
        let samples = render(Sfx::Blip);
        let wav = render_wav(Sfx::Blip);
        let u16_at = |i: usize| u16::from_le_bytes([wav[i], wav[i + 1]]);
        let u32_at = |i: usize| u32::from_le_bytes(wav[i..i + 4].try_into().unwrap());
        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(u32_at(4) as usize, wav.len() - 8);
        assert_eq!(&wav[8..16], b"WAVEfmt ");
        assert_eq!(u32_at(16), 16);
        assert_eq!((u16_at(20), u16_at(22)), (1, 1)); // PCM, mono
        assert_eq!(u32_at(24), SAMPLE_RATE);
        assert_eq!(u32_at(28), SAMPLE_RATE * 2);
        assert_eq!((u16_at(32), u16_at(34)), (2, 16));
        assert_eq!(&wav[36..40], b"data");
        assert_eq!(u32_at(40) as usize, 2 * samples.len());
        assert_eq!(wav.len(), 44 + 2 * samples.len());

        let clamped = encode_wav(&[2.0, -2.0, f32::NAN, 0.5], SAMPLE_RATE);
        let pcm: Vec<i16> = clamped[44..].as_chunks::<2>().0.iter().map(|&b| i16::from_le_bytes(b)).collect();
        assert_eq!(pcm, [32767, -32767, 0, 16384]);
    }
}
