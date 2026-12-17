//! Render a sample line in every character's voice to `<out_dir>/voice_<speaker>.wav`, plus
//! Andead's grunts, and one `voices_all.wav` with everyone in turn.
//!
//! ```text
//! cargo run --release -p whey_sfx --example voices -- <out_dir>
//! ```

use whey_sfx::voice::{Speaker, babble, grunt};
use whey_sfx::{SAMPLE_RATE, dsp, encode_wav};

fn line(s: Speaker) -> &'static str {
    match s {
        Speaker::Uruk => "PROTEIN! I LIVE! ...thanks, buddy.",
        Speaker::Felyna => "Ugh. Nature. Mmm, bean burrito.",
        Speaker::Otto => "Ctrl+Z! CTRL+Z! Battery at 100%.",
        Speaker::Clippy => "It looks like you're pulling a lever. It's too stiff!",
        Speaker::Flo => "Sign in here. There is no signing out.",
        Speaker::Dod => "Welcome to my workshop, heroes! Mind the wires?",
        Speaker::Trent => "Have you considered our premium membership tier?",
        Speaker::Salmonela => "SALMONLEENA! I LOVE a frozen header row!",
        Speaker::Leena => "Please don't come any closer...",
        Speaker::Logan => "WHO SKIPPED LEG DAY?! BROOOOO!",
        Speaker::Globold => "Get 'em! Get the big green one!",
        Speaker::Rat => "Huh?! Squeak off, gym rat!",
        Speaker::Andead | Speaker::Other => "Hello there, how are you?",
    }
}

fn main() -> std::io::Result<()> {
    let out = std::env::args().nth(1).unwrap_or_else(|| "whey_voices_out".to_owned());
    std::fs::create_dir_all(&out)?;
    let mut all = Vec::new();
    let gap = vec![0.0; dsp::samples_for(0.4)];
    for &sp in Speaker::ALL {
        let s = if sp.grunts() {
            let mut g = Vec::new();
            for v in 0..3 {
                g.extend(grunt(false, v));
                g.extend(&gap);
                g.extend(grunt(true, v));
                g.extend(&gap);
            }
            g
        } else {
            babble(sp, line(sp), 3.0, 0)
        };
        println!("{:<10} {:>5.2}s  peak {:.2}  rms {:.3}", sp.name(), dsp::seconds_of(&s), dsp::peak(&s), dsp::rms(&s));
        std::fs::write(format!("{out}/voice_{}.wav", sp.name()), encode_wav(&s, SAMPLE_RATE))?;
        all.extend(s.iter().map(|x| x * sp.gain() / 0.5 * 0.8));
        all.extend(&gap);
    }
    std::fs::write(format!("{out}/voices_all.wav"), encode_wav(&all, SAMPLE_RATE))?;
    Ok(())
}
