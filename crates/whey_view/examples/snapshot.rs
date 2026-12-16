//! Render a room (optionally after running a solution script) to PNGs, headlessly.
//!
//! ```text
//! cargo run -p whey_view --example snapshot -- <room_key> [script|-] [tick ...|end]
//! ```
//! Writes `screenshots/<room_key>_<tick>.png` (2x) and prints hero states at each tick.

use std::path::PathBuf;

use whey_art::{Art, Canvas};
use whey_sim::{World, assets_dir, load_room, script};
use whey_view::{H, Hud, View, W};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(key) = args.first() else {
        eprintln!("usage: snapshot <room_key> [script|-] [tick ...|end]");
        std::process::exit(2);
    };
    let assets = assets_dir();
    let art = Art::load(&assets).unwrap_or_else(|e| panic!("art: {e}"));
    let def = load_room(&assets, key).unwrap_or_else(|e| panic!("{e}"));
    let inputs = match args.get(1).map(String::as_str) {
        None | Some("-") => Vec::new(),
        Some(path) => {
            let path = if std::path::Path::new(path).exists() {
                PathBuf::from(path)
            } else {
                assets.join("solutions").join(format!("{path}.script"))
            };
            let src = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            let (inputs, w, res) = script::run(&def, &src);
            match res {
                Ok(()) => println!("script ok: {} ticks, cleared={}", w.tick, w.cleared),
                Err(e) => println!("SCRIPT FAILED: {e}"),
            }
            inputs
        }
    };
    let mut ticks: Vec<u32> = args
        .iter()
        .skip(2)
        .filter_map(|a| if a == "end" { Some(inputs.len() as u32) } else { a.parse().ok() })
        .collect();
    if ticks.is_empty() {
        ticks.push(inputs.len() as u32);
    }
    ticks.sort();
    std::fs::create_dir_all("screenshots").unwrap();
    let mut view = View::new(art);
    let mut w = World::new(&def);
    let mut k = 0usize;
    for &t in &ticks {
        while (w.tick as usize) < (t as usize).min(inputs.len()) {
            w.step(&inputs[k]);
            view.after_step(&w);
            k += 1;
        }
        let mut hud = Hud { room_no: 0, room_count: 4, since_start: 999, ..Default::default() };
        let mut p = 0u8;
        for h in 0..4 {
            if w.heroes[h].claimed || inputs.is_empty() {
                hud.players[h] = Some(p);
                p += 1;
            }
        }
        let mut c = Canvas::new(W, H);
        view.draw_room(&mut c, &def, &w, &hud);
        let out = PathBuf::from(format!("screenshots/{key}_{:05}.png", w.tick));
        c.scaled(2).save_png(&out).unwrap();
        println!("tick {} -> {}", w.tick, out.display());
        summary(&w);
    }
}

fn summary(w: &World) {
    use whey_sim::fixed::to_px;
    let names = ["uruk", "andead", "felyna", "otto"];
    for (i, n) in names.iter().enumerate() {
        let b = &w.bodies[i];
        let h = &w.heroes[i];
        println!(
            "  {n:7} px=({:4},{:4}) tile=({:2},{:2}) v=({:5},{:5}) gnd={} hp={} down={} carry={:?} by={:?}",
            to_px(b.x),
            to_px(b.y),
            to_px(b.cx()) / 16,
            to_px(b.bottom() - 1) / 16,
            b.vx,
            b.vy,
            b.grounded as u8,
            b.hp,
            h.downed as u8,
            b.carrying,
            b.carried_by
        );
    }
    for (j, b) in w.bodies.iter().enumerate().skip(4) {
        if b.alive {
            println!(
                "  #{j:<2} {:?} px=({},{}) asleep={} frozen={}",
                b.kind,
                to_px(b.x),
                to_px(b.y),
                b.asleep as u8,
                b.frozen as u8
            );
        }
    }
    for p in w.projectiles.iter().filter(|p| p.alive) {
        println!("  proj {:?} px=({},{}) v=({},{}) target={:?}", p.kind, p.x / 256, p.y / 256, p.vx, p.vy, p.target);
    }
    let gates: Vec<String> = w.gates.iter().map(|g| format!("{}={}", g.id, g.open as u8)).collect();
    let scales: Vec<String> = w.scales.iter().map(|s| format!("{}={}", s.id, s.reading as f32 / 10.0)).collect();
    println!("  gates [{}] scales [{}] cleared={} failed={}", gates.join(" "), scales.join(" "), w.cleared, w.failed);
}
