use crate::font;
use crate::palette::Rgba;
use crate::sprite::Frame;

/// Software RGBA framebuffer. Everything in the game is drawn here at native
/// resolution and then uploaded as one texture, which keeps pixels perfectly crisp.
#[derive(Clone, Debug)]
pub struct Canvas {
    pub w: usize,
    pub h: usize,
    pub px: Vec<Rgba>,
}

#[derive(Clone, Copy, Debug)]
pub struct Blit {
    pub flip_x: bool,
    pub flip_y: bool,
    /// Mix every opaque pixel towards a colour (amount 0..=255).
    pub tint: Option<(Rgba, u8)>,
    /// Global opacity 0..=255.
    pub alpha: u8,
    /// Scale in percent around the origin (squash & stretch).
    pub sx: i32,
    pub sy: i32,
    /// Rotation in degrees around the origin.
    pub rot: i32,
}

impl Default for Blit {
    fn default() -> Self {
        Blit { flip_x: false, flip_y: false, tint: None, alpha: 255, sx: 100, sy: 100, rot: 0 }
    }
}

impl Blit {
    pub fn flip(flip_x: bool) -> Self {
        Blit { flip_x, ..Default::default() }
    }
}

pub fn blend(dst: Rgba, src: Rgba, alpha: u8) -> Rgba {
    let a = src[3] as u32 * alpha as u32 / 255;
    if a == 0 {
        return dst;
    }
    if a >= 255 {
        return [src[0], src[1], src[2], 255];
    }
    let mix = |d: u8, s: u8| ((s as u32 * a + d as u32 * (255 - a)) / 255) as u8;
    [mix(dst[0], src[0]), mix(dst[1], src[1]), mix(dst[2], src[2]), dst[3].max(a as u8)]
}

pub fn lerp_rgb(a: Rgba, b: Rgba, t: u8) -> Rgba {
    let m = |x: u8, y: u8| ((x as u32 * (255 - t as u32) + y as u32 * t as u32) / 255) as u8;
    [m(a[0], b[0]), m(a[1], b[1]), m(a[2], b[2]), a[3]]
}

impl Canvas {
    pub fn new(w: usize, h: usize) -> Self {
        Canvas { w, h, px: vec![[0, 0, 0, 255]; w * h] }
    }

    pub fn clear(&mut self, c: Rgba) {
        self.px.fill(c);
    }

    #[inline]
    pub fn put(&mut self, x: i32, y: i32, c: Rgba) {
        self.put_a(x, y, c, 255);
    }

    #[inline]
    pub fn put_a(&mut self, x: i32, y: i32, c: Rgba, alpha: u8) {
        if x < 0 || y < 0 || x >= self.w as i32 || y >= self.h as i32 {
            return;
        }
        let i = y as usize * self.w + x as usize;
        self.px[i] = blend(self.px[i], c, alpha);
    }

    pub fn get(&self, x: i32, y: i32) -> Option<Rgba> {
        if x < 0 || y < 0 || x >= self.w as i32 || y >= self.h as i32 {
            return None;
        }
        Some(self.px[y as usize * self.w + x as usize])
    }

    pub fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgba) {
        self.fill_rect_a(x, y, w, h, c, 255);
    }

    pub fn fill_rect_a(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgba, alpha: u8) {
        let x0 = x.max(0);
        let y0 = y.max(0);
        let x1 = (x + w).min(self.w as i32);
        let y1 = (y + h).min(self.h as i32);
        for yy in y0..y1 {
            for xx in x0..x1 {
                let i = yy as usize * self.w + xx as usize;
                self.px[i] = blend(self.px[i], c, alpha);
            }
        }
    }

    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgba) {
        if w <= 0 || h <= 0 {
            return;
        }
        self.fill_rect(x, y, w, 1, c);
        self.fill_rect(x, y + h - 1, w, 1, c);
        self.fill_rect(x, y, 1, h, c);
        self.fill_rect(x + w - 1, y, 1, h, c);
    }

    /// Rounded "pillow" panel used by the HUD and speech bubbles.
    pub fn panel(&mut self, x: i32, y: i32, w: i32, h: i32, fill: Rgba, border: Rgba) {
        if w < 3 || h < 3 {
            return;
        }
        self.fill_rect(x + 1, y + 1, w - 2, h - 2, fill);
        self.fill_rect(x + 1, y, w - 2, 1, border);
        self.fill_rect(x + 1, y + h - 1, w - 2, 1, border);
        self.fill_rect(x, y + 1, 1, h - 2, border);
        self.fill_rect(x + w - 1, y + 1, 1, h - 2, border);
    }

    pub fn line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, c: Rgba) {
        let (mut x, mut y) = (x0, y0);
        let dx = (x1 - x0).abs();
        let dy = -(y1 - y0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;
        loop {
            self.put(x, y, c);
            if x == x1 && y == y1 {
                break;
            }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x += sx;
            }
            if e2 <= dx {
                err += dx;
                y += sy;
            }
        }
    }

    pub fn disc(&mut self, cx: i32, cy: i32, r: i32, c: Rgba, alpha: u8) {
        for y in -r..=r {
            for x in -r..=r {
                if x * x + y * y <= r * r + r / 2 {
                    self.put_a(cx + x, cy + y, c, alpha);
                }
            }
        }
    }

    pub fn ring(&mut self, cx: i32, cy: i32, r: i32, c: Rgba, alpha: u8) {
        let outer = r * r + r;
        let inner = (r - 1) * (r - 1) + (r - 1);
        for y in -r..=r {
            for x in -r..=r {
                let d = x * x + y * y;
                if d <= outer && d > inner {
                    self.put_a(cx + x, cy + y, c, alpha);
                }
            }
        }
    }

    /// Draw a frame so that its `origin` lands on (x, y).
    pub fn blit(&mut self, f: &Frame, origin: (i32, i32), x: i32, y: i32, o: &Blit) {
        let simple = o.sx == 100 && o.sy == 100 && o.rot == 0;
        if simple {
            for sy in 0..f.h {
                for sx in 0..f.w {
                    let mut c = f.px[sy * f.w + sx];
                    if c[3] == 0 {
                        continue;
                    }
                    if let Some((t, amt)) = o.tint {
                        c = lerp_rgb(c, t, amt);
                    }
                    let ox = sx as i32 - origin.0;
                    let oy = sy as i32 - origin.1;
                    let dx = if o.flip_x { -ox } else { ox };
                    let dy = if o.flip_y { -oy } else { oy };
                    self.put_a(x + dx, y + dy, c, o.alpha);
                }
            }
            return;
        }
        // Inverse-mapped transform (nearest neighbour). Rendering is not part of the
        // deterministic sim, so floats are fine here.
        let (s, c) = (o.rot as f32).to_radians().sin_cos();
        let kx = o.sx.max(1) as f32 / 100.0;
        let ky = o.sy.max(1) as f32 / 100.0;
        let corners = [
            (-origin.0, -origin.1),
            (f.w as i32 - origin.0, -origin.1),
            (-origin.0, f.h as i32 - origin.1),
            (f.w as i32 - origin.0, f.h as i32 - origin.1),
        ];
        let (mut minx, mut miny, mut maxx, mut maxy) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
        for (cx, cy) in corners {
            let px = cx as f32 * kx;
            let py = cy as f32 * ky;
            let rx = px * c - py * s;
            let ry = px * s + py * c;
            minx = minx.min(rx.floor() as i32);
            miny = miny.min(ry.floor() as i32);
            maxx = maxx.max(rx.ceil() as i32);
            maxy = maxy.max(ry.ceil() as i32);
        }
        for dy in miny..=maxy {
            for dx in minx..=maxx {
                let fx = dx as f32 + 0.5;
                let fy = dy as f32 + 0.5;
                // Inverse rotate then unscale.
                let ux = (fx * c + fy * s) / kx;
                let uy = (-fx * s + fy * c) / ky;
                let mut ix = ux.floor() as i32;
                let mut iy = uy.floor() as i32;
                if o.flip_x {
                    ix = -ix - 1;
                }
                if o.flip_y {
                    iy = -iy - 1;
                }
                let sx = ix + origin.0;
                let sy = iy + origin.1;
                if sx < 0 || sy < 0 || sx >= f.w as i32 || sy >= f.h as i32 {
                    continue;
                }
                let mut col = f.px[sy as usize * f.w + sx as usize];
                if col[3] == 0 {
                    continue;
                }
                if let Some((t, amt)) = o.tint {
                    col = lerp_rgb(col, t, amt);
                }
                self.put_a(x + dx, y + dy, col, o.alpha);
            }
        }
    }

    /// Draw text with the built-in 5x7 font. Returns the advance width.
    pub fn text(&mut self, x: i32, y: i32, s: &str, c: Rgba) -> i32 {
        let mut cx = x;
        for ch in s.chars() {
            if ch == '\n' {
                continue;
            }
            let g = font::glyph(ch);
            for (row, bits) in g.iter().enumerate() {
                for col in 0..font::GLYPH_W {
                    if bits & (1 << (font::GLYPH_W - 1 - col)) != 0 {
                        self.put(cx + col as i32, y + row as i32, c);
                    }
                }
            }
            cx += font::ADVANCE;
        }
        cx - x
    }

    /// Text with a 1px drop shadow / outline for readability over the scene.
    pub fn text_shadow(&mut self, x: i32, y: i32, s: &str, c: Rgba, shadow: Rgba) -> i32 {
        self.text(x + 1, y + 1, s, shadow);
        self.text(x, y + 1, s, shadow);
        self.text(x, y, s, c)
    }

    pub fn text_outline(&mut self, x: i32, y: i32, s: &str, c: Rgba, outline: Rgba) -> i32 {
        for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1), (1, 1), (-1, 1), (1, -1), (-1, -1)] {
            self.text(x + dx, y + dy, s, outline);
        }
        self.text(x, y, s, c)
    }

    /// Tiny 3x5 digits (plus `.` `-` `/` `+` `=` and `lb`) for weight readouts.
    pub fn tiny(&mut self, x: i32, y: i32, s: &str, c: Rgba) -> i32 {
        let mut cx = x;
        for ch in s.chars() {
            let g = font::tiny_glyph(ch);
            let w = font::tiny_width(ch);
            for (row, bits) in g.iter().enumerate() {
                for col in 0..w {
                    if bits & (1 << (2 - col)) != 0 {
                        self.put(cx + col as i32, y + row as i32, c);
                    }
                }
            }
            cx += w as i32 + 1;
        }
        cx - x
    }

    pub fn tiny_outline(&mut self, x: i32, y: i32, s: &str, c: Rgba, outline: Rgba) -> i32 {
        for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1), (1, 1), (-1, 1), (1, -1), (-1, -1)] {
            self.tiny(x + dx, y + dy, s, outline);
        }
        self.tiny(x, y, s, c)
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut v = Vec::with_capacity(self.w * self.h * 4);
        self.write_bytes(&mut v);
        v
    }

    pub fn write_bytes(&self, out: &mut Vec<u8>) {
        out.clear();
        for p in &self.px {
            out.extend_from_slice(&[p[0], p[1], p[2], 255]);
        }
    }

    pub fn save_png(&self, path: &std::path::Path) -> std::io::Result<()> {
        std::fs::write(path, crate::png::encode(self.w, self.h, &self.to_bytes()))
    }

    /// Integer upscale, for screenshots.
    pub fn scaled(&self, k: usize) -> Canvas {
        let mut out = Canvas::new(self.w * k, self.h * k);
        for y in 0..out.h {
            for x in 0..out.w {
                out.px[y * out.w + x] = self.px[(y / k) * self.w + x / k];
            }
        }
        out
    }
}

pub fn text_width(s: &str) -> i32 {
    s.chars().count() as i32 * font::ADVANCE - 1
}

pub fn tiny_width(s: &str) -> i32 {
    s.chars().map(|c| font::tiny_width(c) as i32 + 1).sum::<i32>() - 1
}

/// Greedy word wrap for the 5x7 font.
pub fn wrap(s: &str, max_px: i32) -> Vec<String> {
    let max_chars = (max_px / font::ADVANCE).max(1) as usize;
    let mut lines = Vec::new();
    for para in s.split('\n') {
        let mut cur = String::new();
        for word in para.split_whitespace() {
            if !cur.is_empty() && cur.chars().count() + 1 + word.chars().count() > max_chars {
                lines.push(std::mem::take(&mut cur));
            }
            if !cur.is_empty() {
                cur.push(' ');
            }
            cur.push_str(word);
        }
        lines.push(cur);
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blit_flip_mirrors_around_origin() {
        let f = Frame { w: 2, h: 1, px: vec![[255, 0, 0, 255], [0, 255, 0, 255]], ticks: 1 };
        let mut c = Canvas::new(8, 2);
        c.clear([0, 0, 0, 255]);
        c.blit(&f, (0, 0), 4, 0, &Blit::flip(true));
        assert_eq!(c.get(4, 0), Some([255, 0, 0, 255]));
        assert_eq!(c.get(3, 0), Some([0, 255, 0, 255]));
    }

    #[test]
    fn wrap_breaks_on_words() {
        let l = wrap("ALWAYS RERACK YOUR WEIGHTS", 6 * 13);
        assert_eq!(l, vec!["ALWAYS RERACK", "YOUR WEIGHTS"]);
    }
}
