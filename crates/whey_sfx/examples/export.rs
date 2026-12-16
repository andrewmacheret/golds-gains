//! Render every sound to `<out_dir>/<name>.wav` and print some quick metrics.
//!
//! ```text
//! cargo run --release -p whey_sfx --example export -- <out_dir>
//! ```
//!
//! Columns: duration, peak, RMS, zero-crossing rate (crossings/2 per second, a rough
//! pitch/brightness proxy) and render time.

use std::time::{Duration, Instant};
use whey_sfx::{SAMPLE_RATE, Sfx, dsp, encode_wav, render};

fn zero_crossing_hz(s: &[f32]) -> f32 {
    let crossings = s.windows(2).filter(|w| (w[0] < 0.0) != (w[1] < 0.0)).count();
    crossings as f32 / 2.0 / dsp::seconds_of(s).max(1e-6)
}

fn main() -> std::io::Result<()> {
    let out_dir = std::env::args().nth(1).unwrap_or_else(|| "whey_sfx_out".to_owned());
    std::fs::create_dir_all(&out_dir)?;

    println!("{:<16} {:>7} {:>6} {:>6} {:>8} {:>8}", "name", "secs", "peak", "rms", "zcr_hz", "ms");
    let mut total = Duration::ZERO;
    let mut total_audio = 0.0;
    for &sfx in Sfx::ALL {
        let start = Instant::now();
        let samples = render(sfx);
        let wav = encode_wav(&samples, SAMPLE_RATE);
        let took = start.elapsed();
        total += took;
        let secs = dsp::seconds_of(&samples);
        total_audio += secs;
        println!(
            "{:<16} {:>7.3} {:>6.3} {:>6.3} {:>8.0} {:>8.2}",
            sfx.name(),
            secs,
            dsp::peak(&samples),
            dsp::rms(&samples),
            zero_crossing_hz(&samples),
            took.as_secs_f64() * 1e3
        );
        std::fs::write(format!("{out_dir}/{}.wav", sfx.name()), wav)?;
    }
    println!(
        "\n{} sounds, {total_audio:.2} s of audio, rendered + encoded in {:.1} ms",
        Sfx::ALL.len(),
        total.as_secs_f64() * 1e3
    );
    Ok(())
}
