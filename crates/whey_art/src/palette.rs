use crate::ArtError;

pub type Rgba = [u8; 4];

pub const TRANSPARENT: Rgba = [0, 0, 0, 0];

/// One palette entry, addressed by a single ASCII character in sprite files.
#[derive(Clone, Debug)]
pub struct Swatch {
    pub key: char,
    pub name: String,
    pub rgba: Rgba,
    /// Darker companion used by the `stitch` effect.
    pub shade: Option<char>,
}

/// Shared ~32 colour palette. Format of `palette.txt` (one entry per line, `#` starts a
/// comment line, so `#` can't be a key):
///
/// ```text
/// # key  hex       name          [shade=<key>]
/// .      none      transparent
/// k      1b1424    ink
/// g      f2b731    sweaty_gold   shade=G
/// ```
#[derive(Clone, Debug, Default)]
pub struct Palette {
    swatches: Vec<Swatch>,
}

impl Palette {
    pub fn parse(text: &str, file: &str) -> Result<Self, ArtError> {
        let mut swatches: Vec<Swatch> = Vec::new();
        for (i, raw) in text.lines().enumerate() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let err = |msg: String| ArtError::at(file, i + 1, msg);
            let mut parts = line.split_whitespace();
            let key_tok = parts.next().unwrap_or_default();
            let mut chars = key_tok.chars();
            let key = chars.next().ok_or_else(|| err("missing key".into()))?;
            if chars.next().is_some() {
                return Err(err(format!("palette key must be one character, got {key_tok:?}")));
            }
            let hex = parts.next().ok_or_else(|| err("missing colour".into()))?;
            let rgba = if hex == "none" {
                TRANSPARENT
            } else {
                parse_hex(hex).ok_or_else(|| err(format!("bad hex colour {hex:?}")))?
            };
            let name = parts.next().unwrap_or("unnamed").to_string();
            let mut shade = None;
            for opt in parts {
                if let Some(v) = opt.strip_prefix("shade=") {
                    shade = v.chars().next();
                } else {
                    return Err(err(format!("unknown palette option {opt:?}")));
                }
            }
            if swatches.iter().any(|s| s.key == key) {
                return Err(err(format!("duplicate palette key {key:?}")));
            }
            swatches.push(Swatch { key, name, rgba, shade });
        }
        for s in &swatches {
            if let Some(sh) = s.shade
                && !swatches.iter().any(|o| o.key == sh)
            {
                return Err(ArtError::new(format!("{file}: shade {sh:?} of {:?} is not in the palette", s.key)));
            }
        }
        Ok(Palette { swatches })
    }

    pub fn get(&self, key: char) -> Option<&Swatch> {
        self.swatches.iter().find(|s| s.key == key)
    }

    pub fn rgba(&self, key: char) -> Option<Rgba> {
        self.get(key).map(|s| s.rgba)
    }

    pub fn by_name(&self, name: &str) -> Option<Rgba> {
        self.swatches.iter().find(|s| s.name == name).map(|s| s.rgba)
    }

    pub fn swatches(&self) -> &[Swatch] {
        &self.swatches
    }
}

pub fn parse_hex(hex: &str) -> Option<Rgba> {
    let h = hex.trim_start_matches('#');
    if h.len() != 6 && h.len() != 8 {
        return None;
    }
    let byte = |i: usize| u8::from_str_radix(h.get(i..i + 2)?, 16).ok();
    Some([byte(0)?, byte(2)?, byte(4)?, if h.len() == 8 { byte(6)? } else { 255 }])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_entries_and_shades() {
        let p = Palette::parse(
            "# comment\n. none transparent\nk 1b1424 ink\ng f2b731 gold shade=G\nG a8701c gold_dark\n",
            "t",
        )
        .unwrap();
        assert_eq!(p.rgba('k'), Some([0x1b, 0x14, 0x24, 255]));
        assert_eq!(p.rgba('.'), Some(TRANSPARENT));
        assert_eq!(p.get('g').unwrap().shade, Some('G'));
        assert_eq!(p.by_name("gold_dark"), Some([0xa8, 0x70, 0x1c, 255]));
    }

    #[test]
    fn rejects_unknown_shade() {
        assert!(Palette::parse("g f2b731 gold shade=Z\n", "t").is_err());
    }
}
