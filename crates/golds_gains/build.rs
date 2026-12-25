//! Fingerprints the code that has to be identical for two copies to play online together, so
//! different builds turn each other away instead of drifting apart.

use std::path::Path;

fn main() {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for dir in ["../whey_sim/src", "../whey_net/src"] {
        println!("cargo::rerun-if-changed={dir}");
        let mut files: Vec<_> = std::fs::read_dir(Path::new(dir))
            .expect("source folder")
            .filter_map(|e| Some(e.ok()?.path()))
            .filter(|p| p.extension().is_some_and(|e| e == "rs"))
            .collect();
        files.sort_by_key(|p| p.file_name().map(|n| n.to_owned()));
        for f in files {
            // Checkouts on Windows may have CRLF line endings.
            for b in std::fs::read(&f).expect("source file").into_iter().filter(|b| *b != b'\r') {
                hash = (hash ^ b as u64).wrapping_mul(0x100_0000_01b3);
            }
        }
    }
    println!("cargo::rustc-env=GG_SIM_HASH={hash:016x}");
}
