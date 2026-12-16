//! Integer fixed-point helpers. 1 pixel = 256 sub-pixels; the simulation never uses floats.

pub const SUB: i32 = 256;
pub const TILE: i32 = 16;
pub const TILE_SUB: i32 = TILE * SUB;
pub const TICKS_PER_SEC: u32 = 60;

/// Pixels to sub-pixels.
pub const fn px(v: i32) -> i32 {
    v * SUB
}

/// Fractional pixels (in 1/16 px) to sub-pixels, e.g. `pxf(24)` = 1.5 px.
pub const fn pxf(sixteenths: i32) -> i32 {
    sixteenths * SUB / 16
}

/// Tiles to sub-pixels.
pub const fn tiles(v: i32) -> i32 {
    v * TILE_SUB
}

/// Sub-pixels to whole pixels (floor).
pub const fn to_px(v: i32) -> i32 {
    v.div_euclid(SUB)
}

/// Sub-pixel coordinate to tile index (floor).
pub const fn to_tile(v: i32) -> i32 {
    v.div_euclid(TILE_SUB)
}

pub fn isqrt(n: i64) -> i64 {
    if n <= 0 {
        return 0;
    }
    let mut x = n;
    let mut y = (x + 1) / 2;
    while y < x {
        x = y;
        y = (x + n / x) / 2;
    }
    x
}

pub fn approach(v: i32, target: i32, step: i32) -> i32 {
    if v < target { (v + step).min(target) } else { (v - step).max(target) }
}

/// Deterministic xorshift64* RNG stored in world state.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Rng(pub u64);

impl Rng {
    pub fn next_u32(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        (x.wrapping_mul(0x2545_f491_4f6c_dd1d) >> 32) as u32
    }

    pub fn below(&mut self, n: u32) -> u32 {
        if n == 0 { 0 } else { self.next_u32() % n }
    }
}

/// FNV-1a 64-bit.
pub fn fnv1a(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn isqrt_exact() {
        for n in [0i64, 1, 2, 3, 4, 15, 16, 17, 1_000_000, 999_999] {
            let r = isqrt(n);
            assert!(r * r <= n && (r + 1) * (r + 1) > n, "{n}");
        }
    }

    #[test]
    fn floor_division_for_negatives() {
        assert_eq!(to_px(-1), -1);
        assert_eq!(to_tile(-1), -1);
        assert_eq!(to_tile(tiles(3)), 3);
    }
}
