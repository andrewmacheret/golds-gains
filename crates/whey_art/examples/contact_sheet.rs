//! Render all sprites to a PNG contact sheet for review:
//! `cargo run -p whey_art --example contact_sheet -- [assets_dir] [out.png] [filter] [scale]`
use std::path::PathBuf;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let assets = PathBuf::from(args.get(1).cloned().unwrap_or_else(|| "assets".into()));
    let out = PathBuf::from(args.get(2).cloned().unwrap_or_else(|| "screenshots/sprites.png".into()));
    let filter = args.get(3).filter(|s| !s.is_empty() && *s != "-").cloned();
    let scale: usize = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(3);
    let art = match whey_art::Art::load(&assets) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("art error: {e}");
            std::process::exit(1);
        }
    };
    let sheet = whey_art::contact_sheet(&art, filter.as_deref()).scaled(scale);
    if let Some(dir) = out.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    sheet.save_png(&out).expect("write png");
    println!("{} sprites -> {}", art.sprites.sprites.len(), out.display());
}
