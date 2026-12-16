//! Art pipeline for Golds Gains: palette-indexed text sprites compiled at load time
//! (with automatic outline and "amigurumi" stitch shading), a software canvas, bitmap
//! fonts and a tiny PNG writer.

pub mod canvas;
pub mod font;
pub mod palette;
pub mod png;
pub mod sprite;

use std::fmt;
use std::path::{Path, PathBuf};

pub use canvas::{Blit, Canvas};
pub use palette::{Palette, Rgba};
pub use sprite::{Frame, Sprite, SpriteBank};

#[derive(Debug, Clone)]
pub struct ArtError(pub String);

impl ArtError {
    pub fn new(msg: impl Into<String>) -> Self {
        ArtError(msg.into())
    }

    pub fn at(file: &str, line: usize, msg: impl Into<String>) -> Self {
        ArtError(format!("{file}:{line}: {}", msg.into()))
    }
}

impl fmt::Display for ArtError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ArtError {}

/// Palette + every compiled sprite.
#[derive(Clone, Debug, Default)]
pub struct Art {
    pub palette: Palette,
    pub sprites: SpriteBank,
    /// Files that were loaded, for hot-reload polling.
    pub files: Vec<PathBuf>,
}

impl Art {
    /// Load `<assets>/palette.txt` and every `<assets>/sprites/**/*.spr`.
    pub fn load(assets: &Path) -> Result<Art, ArtError> {
        let pal_path = assets.join("palette.txt");
        let pal_text =
            std::fs::read_to_string(&pal_path).map_err(|e| ArtError::new(format!("{}: {e}", pal_path.display())))?;
        let palette = Palette::parse(&pal_text, &pal_path.display().to_string())?;
        let mut files = vec![pal_path];
        let mut spr_files = Vec::new();
        collect_spr(&assets.join("sprites"), &mut spr_files);
        spr_files.sort();
        let mut sprites = SpriteBank::default();
        for f in &spr_files {
            let text = std::fs::read_to_string(f).map_err(|e| ArtError::new(format!("{}: {e}", f.display())))?;
            let name = f.display().to_string();
            let list = sprite::parse_sprites(&text, &name, &palette)?;
            sprites.insert_all(list, &name)?;
        }
        files.extend(spr_files);
        Ok(Art { palette, sprites, files })
    }

    pub fn sprite(&self, name: &str) -> Option<&Sprite> {
        self.sprites.get(name)
    }

    /// Palette colour by name, magenta if missing so mistakes are obvious.
    pub fn color(&self, name: &str) -> Rgba {
        self.palette.by_name(name).unwrap_or([255, 0, 255, 255])
    }
}

fn collect_spr(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            collect_spr(&p, out);
        } else if p.extension().is_some_and(|x| x == "spr") {
            out.push(p);
        }
    }
}

/// Render every sprite (up to 4 frames each) into a labelled grid for review.
pub fn contact_sheet(art: &Art, filter: Option<&str>) -> Canvas {
    let names: Vec<&str> = art.sprites.names().into_iter().filter(|n| filter.is_none_or(|f| n.contains(f))).collect();
    let cell_w = 128;
    let cols = 6;
    let mut rows_h = Vec::new();
    for chunk in names.chunks(cols) {
        let h = chunk
            .iter()
            .filter_map(|n| art.sprite(n))
            .map(|s| s.frames.iter().map(|f| f.h).max().unwrap_or(0))
            .max()
            .unwrap_or(0);
        rows_h.push(h as i32 + 14);
    }
    let total_h: i32 = rows_h.iter().sum::<i32>() + 4;
    let mut c = Canvas::new(cell_w * cols, total_h.max(16) as usize);
    c.clear(art.palette.by_name("bg_deep").unwrap_or([40, 30, 50, 255]));
    let mut y = 2;
    for (ri, chunk) in names.chunks(cols).enumerate() {
        for (ci, n) in chunk.iter().enumerate() {
            let Some(s) = art.sprite(n) else { continue };
            let x = (ci * cell_w) as i32 + 2;
            let mut fx = x;
            for f in s.frames.iter().take(4) {
                c.blit(f, (0, 0), fx, y, &Blit::default());
                fx += f.w as i32 + 2;
            }
            let label: String = n.chars().take(21).collect();
            c.text(x, y + rows_h[ri] - 10, &label, [255, 255, 255, 255]);
        }
        y += rows_h[ri];
    }
    c
}
