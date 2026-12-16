//! Text sprite format (`*.spr`). One file holds any number of sprites:
//!
//! ```text
//! # comment lines start with '#'
//! sprite uruk.idle        # name used by the game
//! origin 8 30             # anchor pixel (default: bottom-centre), before fx growth
//! outline k               # 1px outline in palette key k (default k) around opaque pixels
//! stitch                  # amigurumi knit texture using each colour's `shade=`
//! rim                     # shade the bottom rim of every colour blob (plush volume)
//! frame 8                 # frame (optional duration in ticks, default 8)
//! ..kkkk..
//! .kggggk.
//! end
//! frame
//! ...
//! end
//! ```
//!
//! `.` and space are always transparent. Rows may be ragged (padded with transparent).

use std::collections::HashMap;

use crate::ArtError;
use crate::palette::{Palette, Rgba, TRANSPARENT};

#[derive(Clone, Debug)]
pub struct Frame {
    pub w: usize,
    pub h: usize,
    pub px: Vec<Rgba>,
    pub ticks: u32,
}

impl Frame {
    pub fn get(&self, x: usize, y: usize) -> Rgba {
        self.px[y * self.w + x]
    }
}

#[derive(Clone, Debug)]
pub struct Sprite {
    pub name: String,
    pub origin: (i32, i32),
    pub frames: Vec<Frame>,
}

impl Sprite {
    /// Frame for an animation clock measured in ticks (loops).
    pub fn frame_at(&self, tick: u32) -> &Frame {
        let total: u32 = self.frames.iter().map(|f| f.ticks.max(1)).sum();
        let mut t = tick % total.max(1);
        for f in &self.frames {
            let d = f.ticks.max(1);
            if t < d {
                return f;
            }
            t -= d;
        }
        &self.frames[0]
    }

    pub fn frame(&self, i: usize) -> &Frame {
        &self.frames[i % self.frames.len()]
    }

    pub fn w(&self) -> usize {
        self.frames[0].w
    }

    pub fn h(&self) -> usize {
        self.frames[0].h
    }
}

#[derive(Default)]
struct RawSprite {
    name: String,
    line: usize,
    origin: Option<(i32, i32)>,
    outline: Option<char>,
    stitch: bool,
    rim: bool,
    frames: Vec<(u32, Vec<Vec<char>>)>,
}

pub fn parse_sprites(text: &str, file: &str, palette: &Palette) -> Result<Vec<Sprite>, ArtError> {
    let mut raws: Vec<RawSprite> = Vec::new();
    let mut in_frame = false;
    for (i, raw_line) in text.lines().enumerate() {
        let ln = i + 1;
        let err = |m: String| ArtError::at(file, ln, m);
        if in_frame {
            if raw_line.trim() == "end" {
                in_frame = false;
                continue;
            }
            let cur = raws.last_mut().expect("frame without sprite");
            let rows = &mut cur.frames.last_mut().expect("frame").1;
            let row: Vec<char> = raw_line.trim_end().chars().collect();
            for &c in &row {
                if c != '.' && c != ' ' && palette.get(c).is_none() {
                    return Err(err(format!("unknown palette key {c:?} in sprite {}", cur.name)));
                }
            }
            rows.push(row);
            continue;
        }
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut words = line.split_whitespace();
        let kw = words.next().unwrap_or_default();
        let args: Vec<&str> = words.take_while(|w| !w.starts_with('#')).collect();
        if kw == "sprite" {
            let name = args.first().ok_or_else(|| err("sprite needs a name".into()))?;
            raws.push(RawSprite { name: name.to_string(), line: ln, ..Default::default() });
            continue;
        }
        let cur = raws.last_mut().ok_or_else(|| err(format!("{kw:?} before any `sprite` line")))?;
        match kw {
            "origin" => {
                let p = |s: Option<&&str>| s.and_then(|v| v.parse::<i32>().ok());
                match (p(args.first()), p(args.get(1))) {
                    (Some(x), Some(y)) => cur.origin = Some((x, y)),
                    _ => return Err(err("origin needs two integers".into())),
                }
            }
            "outline" => {
                let key = args.first().and_then(|s| s.chars().next()).unwrap_or('k');
                if palette.get(key).is_none() {
                    return Err(err(format!("outline key {key:?} not in palette")));
                }
                cur.outline = Some(key);
            }
            "stitch" => cur.stitch = true,
            "rim" => cur.rim = true,
            "frame" => {
                let ticks = match args.first() {
                    Some(t) => t.parse().map_err(|_| err(format!("bad frame ticks {t:?}")))?,
                    None => 8,
                };
                cur.frames.push((ticks, Vec::new()));
                in_frame = true;
            }
            other => return Err(err(format!("unknown directive {other:?}"))),
        }
    }
    if in_frame {
        return Err(ArtError::new(format!("{file}: unterminated frame (missing `end`)")));
    }
    raws.into_iter().map(|r| compile(r, file, palette)).collect()
}

fn compile(raw: RawSprite, file: &str, palette: &Palette) -> Result<Sprite, ArtError> {
    if raw.frames.is_empty() {
        return Err(ArtError::at(file, raw.line, format!("sprite {} has no frames", raw.name)));
    }
    let mut frames = Vec::new();
    let mut first_size = None;
    for (ticks, rows) in &raw.frames {
        let h = rows.len();
        let w = rows.iter().map(|r| r.len()).max().unwrap_or(0);
        if w == 0 || h == 0 {
            return Err(ArtError::at(file, raw.line, format!("sprite {} has an empty frame", raw.name)));
        }
        first_size.get_or_insert((w, h));
        let mut keys = vec!['.'; w * h];
        for (y, row) in rows.iter().enumerate() {
            for (x, &c) in row.iter().enumerate() {
                keys[y * w + x] = if c == ' ' { '.' } else { c };
            }
        }
        frames.push(compile_frame(&keys, w, h, *ticks, &raw, palette));
    }
    let (w0, h0) = first_size.unwrap_or((1, 1));
    let mut origin = raw.origin.unwrap_or((w0 as i32 / 2, h0 as i32 - 1));
    if raw.outline.is_some() {
        origin.0 += 1;
        origin.1 += 1;
    }
    Ok(Sprite { name: raw.name, origin, frames })
}

fn compile_frame(keys: &[char], w: usize, h: usize, ticks: u32, raw: &RawSprite, palette: &Palette) -> Frame {
    let opaque = |k: char| k != '.' && palette.rgba(k).is_some_and(|c| c[3] > 0);
    let key_at = |x: i32, y: i32| -> char {
        if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 { '.' } else { keys[y as usize * w + x as usize] }
    };
    let mut out_keys = keys.to_vec();
    let outline_key = raw.outline;
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            let k = key_at(x, y);
            if !opaque(k) || Some(k) == outline_key {
                continue;
            }
            let Some(shade) = palette.get(k).and_then(|s| s.shade) else {
                continue;
            };
            let below = key_at(x, y + 1);
            let interior = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().all(|(dx, dy)| key_at(x + dx, y + dy) == k);
            let mut shaded = raw.rim && below != k && below != shade;
            // Knit rows: little dots on alternating offsets every other row.
            if raw.stitch && interior && y % 2 == 1 && (x + (y / 2) % 2 * 2) % 4 == 0 {
                shaded = true;
            }
            if shaded {
                out_keys[y as usize * w + x as usize] = shade;
            }
        }
    }
    let (ow, oh, pad) = if outline_key.is_some() { (w + 2, h + 2, 1) } else { (w, h, 0) };
    let mut px = vec![TRANSPARENT; ow * oh];
    for y in 0..h {
        for x in 0..w {
            let k = out_keys[y * w + x];
            if k != '.' {
                px[(y + pad) * ow + x + pad] = palette.rgba(k).unwrap_or(TRANSPARENT);
            }
        }
    }
    if let Some(ok) = outline_key {
        let oc = palette.rgba(ok).unwrap_or([0, 0, 0, 255]);
        let snapshot = px.clone();
        let solid = |x: i32, y: i32| {
            x >= 0 && y >= 0 && x < ow as i32 && y < oh as i32 && snapshot[y as usize * ow + x as usize][3] > 0
        };
        for y in 0..oh as i32 {
            for x in 0..ow as i32 {
                if solid(x, y) {
                    continue;
                }
                if solid(x + 1, y) || solid(x - 1, y) || solid(x, y + 1) || solid(x, y - 1) {
                    px[y as usize * ow + x as usize] = oc;
                }
            }
        }
    }
    Frame { w: ow, h: oh, px, ticks }
}

/// All compiled sprites by name.
#[derive(Clone, Debug, Default)]
pub struct SpriteBank {
    pub sprites: HashMap<String, Sprite>,
}

impl SpriteBank {
    pub fn get(&self, name: &str) -> Option<&Sprite> {
        self.sprites.get(name)
    }

    pub fn insert_all(&mut self, list: Vec<Sprite>, file: &str) -> Result<(), ArtError> {
        for s in list {
            if self.sprites.contains_key(&s.name) {
                return Err(ArtError::new(format!("{file}: duplicate sprite name {}", s.name)));
            }
            self.sprites.insert(s.name.clone(), s);
        }
        Ok(())
    }

    pub fn names(&self) -> Vec<&str> {
        let mut v: Vec<&str> = self.sprites.keys().map(|s| s.as_str()).collect();
        v.sort();
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pal() -> Palette {
        Palette::parse(". none t\nk 000000 ink\ng ffcc00 gold shade=G\nG 886600 dark\n", "p").unwrap()
    }

    #[test]
    fn parses_frames_and_outline_grows_bounds() {
        let src = "sprite a\noutline k\nframe 4\ngg\ngg\nend\nframe\ng\nend\n";
        let s = parse_sprites(src, "t", &pal()).unwrap().remove(0);
        assert_eq!(s.frames.len(), 2);
        assert_eq!((s.w(), s.h()), (4, 4));
        assert_eq!(s.frames[0].ticks, 4);
        assert_eq!(s.frames[1].ticks, 8);
        // Default origin is bottom centre, shifted by the outline.
        assert_eq!(s.origin, (2, 2));
        assert_eq!(s.frames[0].get(0, 0), TRANSPARENT);
        assert_eq!(s.frames[0].get(1, 0), [0, 0, 0, 255]);
        assert_eq!(s.frames[0].get(1, 1), [0xff, 0xcc, 0, 255]);
        // Second frame is ragged-padded to its own width.
        assert_eq!(s.frame_at(4).w, 3);
    }

    #[test]
    fn rim_shades_bottom_row() {
        let src = "sprite a\nrim\nframe\ngg\ngg\nend\n";
        let s = parse_sprites(src, "t", &pal()).unwrap().remove(0);
        assert_eq!(s.frames[0].get(0, 0), [0xff, 0xcc, 0, 255]);
        assert_eq!(s.frames[0].get(0, 1), [0x88, 0x66, 0, 255]);
    }

    #[test]
    fn unknown_key_reports_line() {
        let e = parse_sprites("sprite a\nframe\ngz\nend\n", "f.spr", &pal()).unwrap_err();
        assert!(e.to_string().contains("f.spr:3"), "{e}");
    }
}
