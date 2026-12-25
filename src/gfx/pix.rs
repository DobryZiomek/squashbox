//! Sprites and the little paint program that draws all of them.
//!
//! A pixel is `0xEERRGGBB`: colour plus how strongly it glows in the dark. `0` is see-through.
//! Every pixel also knows what it is made of, which is what bullets, saws and fire care about.

use crate::math::*;

/// Shared colours. Everything in the game is drawn from these ramps.
pub mod pal {
    pub const INK: u32 = 0x1a1423;
    pub const WHITE: u32 = 0xf4f1e4;
    pub const CREAM: u32 = 0xffe8c2;
    pub const AMBER: u32 = 0xffb545;
    pub const GLOW: u32 = 0xffd75e;
    pub const RED: u32 = 0xd9413f;
    pub const PINK: u32 = 0xf07c8c;
    pub const SKY: u32 = 0x6fa8dc;
    // Dark to light.
    pub const ORANGE: [u32; 5] = [0x7a2a1c, 0xb0451a, 0xdd6a22, 0xf59038, 0xffbe62];
    pub const TAN: [u32; 5] = [0x7a4a2a, 0xa8713c, 0xcf9a58, 0xe8bd7c, 0xf8dfac];
    pub const GREEN: [u32; 5] = [0x1f3b2a, 0x2f5a34, 0x4a7f3b, 0x74a748, 0xacd06a];
    pub const PINE: [u32; 5] = [0x142a28, 0x1e4038, 0x2c5b48, 0x46805a, 0x72aa74];
    pub const OLIVE: [u32; 5] = [0x34331c, 0x555226, 0x7c7836, 0xa49f50, 0xccc67e];
    pub const STRAW: [u32; 5] = [0x6b4f2a, 0x977239, 0xc19a4e, 0xe0c06e, 0xf6e2a2];
    pub const BROWN: [u32; 5] = [0x2f1d1a, 0x4a2f27, 0x6f4a35, 0x96694a, 0xbd9068];
    pub const WOOD: [u32; 5] = [0x43291f, 0x6b4430, 0x946340, 0xb98556, 0xd9ab78];
    pub const STEEL: [u32; 5] = [0x2b2d3d, 0x474c60, 0x6d7489, 0x9aa1b3, 0xccd1da];
    pub const IRON: [u32; 5] = [0x1c1b26, 0x2e2f3d, 0x454858, 0x646979, 0x8b909d];
    pub const BRASS: [u32; 5] = [0x5a3a1c, 0x8c5f24, 0xbf8b34, 0xe4b955, 0xfae497];
    pub const STONE: [u32; 5] = [0x33313d, 0x4f4d59, 0x716f79, 0x95929a, 0xbab7ba];
    pub const BRICK: [u32; 5] = [0x4a1f22, 0x742f2b, 0x9c4636, 0xbf6549, 0xda8c68];
    pub const GLASS: [u32; 5] = [0x3d6a78, 0x5d96a0, 0x86bfc2, 0xb5e0dc, 0xe6fbf4];
    pub const ICE: [u32; 5] = [0x4a7ba6, 0x6ea6cc, 0x98cbe4, 0xc4e8f4, 0xf0fdff];
    pub const RUBBER: [u32; 5] = [0x17161e, 0x25242e, 0x373642, 0x4f4e5c, 0x6d6c79];
    pub const CLOTH: [u32; 5] = [0x4b4436, 0x6d6450, 0x92876c, 0xb6ab8c, 0xd6cdae];
    pub const PLUM: [u32; 5] = [0x2a1f38, 0x43305a, 0x634a7e, 0x8a6da6, 0xb79acb];
    pub const CRIMSON: [u32; 5] = [0x571f26, 0x8a2a2e, 0xb93a36, 0xdd5c48, 0xf58f70];
    pub const TEAL: [u32; 5] = [0x173a42, 0x22575c, 0x34807d, 0x58aba0, 0x93d3c2];
    pub const BLUE: [u32; 5] = [0x232a57, 0x33458a, 0x4a6cb8, 0x7299da, 0xa8c8f2];
    pub const PAPER: [u32; 5] = [0x7d5f43, 0xa38059, 0xc6a274, 0xdfc192, 0xf2deb7];
    pub const FLESH: [u32; 5] = [0xb5621f, 0xe08a2c, 0xf8b347, 0xffd073, 0xffe9a8];
    pub const MELON: [u32; 5] = [0x9c2140, 0xcf3350, 0xee5566, 0xfb8585, 0xffbdb0];
}

/// What a pixel is made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
#[repr(u8)]
pub enum Mat {
    #[default]
    None = 0,
    Rind,
    Flesh,
    Core,
    Straw,
    Wood,
    Metal,
    Stone,
    Glass,
    Rubber,
    Cloth,
    Ice,
    Paper,
    Powder,
    Char,
    Heavy,
}

/// Physical character of a material.
#[derive(Clone, Copy, Debug)]
pub struct MatInfo {
    pub name: &'static str,
    /// Mass per pixel.
    pub density: f32,
    pub fric: f32,
    pub rest: f32,
    /// Bullet energy used up per pixel.
    pub hard: f32,
    /// Impact strength before it cracks. Infinite = never.
    pub tough: f32,
    /// Degrees C at which it catches fire. Infinite = won't burn.
    pub ignite: f32,
    /// How quickly heat moves through contact, 0..1.
    pub heat: f32,
    /// Carries electricity.
    pub conducts: bool,
    /// Colours exposed when the surface is broken.
    pub inside: [u32; 3],
}

const NEVER: f32 = f32::INFINITY;

impl Mat {
    pub const ALL: [Mat; 16] = [
        Mat::None,
        Mat::Rind,
        Mat::Flesh,
        Mat::Core,
        Mat::Straw,
        Mat::Wood,
        Mat::Metal,
        Mat::Stone,
        Mat::Glass,
        Mat::Rubber,
        Mat::Cloth,
        Mat::Ice,
        Mat::Paper,
        Mat::Powder,
        Mat::Char,
        Mat::Heavy,
    ];

    #[inline(always)]
    pub fn from_u8(x: u8) -> Mat {
        Mat::ALL[(x & 15) as usize]
    }

    #[inline]
    pub fn info(self) -> &'static MatInfo {
        const fn m(
            name: &'static str,
            density: f32,
            fric: f32,
            rest: f32,
            hard: f32,
            tough: f32,
            ignite: f32,
            heat: f32,
            conducts: bool,
            inside: [u32; 3],
        ) -> MatInfo {
            MatInfo { name, density, fric, rest, hard, tough, ignite, heat, conducts, inside }
        }
        static INFO: [MatInfo; 16] = [
            m("nothing", 0.0, 0.5, 0.0, 0.0, NEVER, NEVER, 0.0, false, [0, 0, 0]),
            m("rind", 0.036, 0.62, 0.08, 9.0, 60.0, 330.0, 0.18, true, [0xe08a2c, 0xf8b347, 0xffd073]),
            m("pulp", 0.036, 0.7, 0.02, 6.0, 60.0, 360.0, 0.2, true, [0xb5621f, 0xe08a2c, 0xf8b347]),
            m("vine core", 0.045, 0.6, 0.05, 26.0, 90.0, 400.0, 0.15, true, [0xd8cf9a, 0xeee7bd, 0xf9f5dc]),
            m("straw", 0.012, 0.8, 0.02, 2.5, 80.0, 190.0, 0.08, false, [0xc19a4e, 0xe0c06e, 0xf6e2a2]),
            m("wood", 0.022, 0.62, 0.08, 13.0, 105.0, 300.0, 0.1, false, [0xb98556, 0xd9ab78, 0xe8c898]),
            m("metal", 0.085, 0.45, 0.12, 60.0, NEVER, NEVER, 0.75, true, [0x9aa1b3, 0xccd1da, 0xeceff2]),
            m("stone", 0.075, 0.75, 0.04, 48.0, 190.0, NEVER, 0.25, false, [0x95929a, 0xaeabb0, 0xc8c5c6]),
            m("glass", 0.055, 0.35, 0.05, 5.0, 26.0, NEVER, 0.3, false, [0xb5e0dc, 0xd5f2ec, 0xf0fffa]),
            m("rubber", 0.03, 1.0, 0.72, 9.0, NEVER, 420.0, 0.1, false, [0x373642, 0x4f4e5c, 0x6d6c79]),
            m("cloth", 0.012, 0.85, 0.02, 3.0, NEVER, 240.0, 0.08, false, [0x92876c, 0xb6ab8c, 0xd6cdae]),
            m("ice", 0.028, 0.04, 0.03, 9.0, 60.0, NEVER, 0.5, false, [0xc4e8f4, 0xdcf4fa, 0xf0fdff]),
            m("paper", 0.008, 0.6, 0.02, 1.8, 70.0, 200.0, 0.08, false, [0xc6a274, 0xdfc192, 0xf2deb7]),
            m("powder", 0.04, 0.6, 0.05, 9.0, NEVER, 170.0, 0.2, false, [0x454858, 0x646979, 0x8b909d]),
            m("char", 0.014, 0.7, 0.0, 3.0, 30.0, NEVER, 0.1, false, [0x2a2226, 0x332a2c, 0x40343a]),
            m("solid iron", 0.17, 0.5, 0.05, 90.0, NEVER, NEVER, 0.6, true, [0x646979, 0x8b909d, 0xccd1da]),
        ];
        &INFO[self as usize & 15]
    }

    /// Part of a living gourd?
    pub fn is_gourd(self) -> bool {
        matches!(self, Mat::Rind | Mat::Flesh | Mat::Core)
    }
}

#[inline(always)]
pub fn rgb(c: u32) -> (i32, i32, i32) {
    ((c >> 16 & 255) as i32, (c >> 8 & 255) as i32, (c & 255) as i32)
}
#[inline(always)]
pub fn pack(r: i32, g: i32, b: i32) -> u32 {
    ((r.clamp(0, 255) as u32) << 16) | ((g.clamp(0, 255) as u32) << 8) | b.clamp(0, 255) as u32
}
/// Blend two colours, `t` from 0 to 1. Keeps the stronger glow.
#[inline]
pub fn mix(a: u32, b: u32, t: f32) -> u32 {
    let ((ar, ag, ab), (br, bg, bb)) = (rgb(a), rgb(b));
    let f = |x: i32, y: i32| x + ((y - x) as f32 * t) as i32;
    pack(f(ar, br), f(ag, bg), f(ab, bb)) | (a >> 24).max(b >> 24) << 24
}
/// Multiply brightness.
#[inline]
pub fn dim(c: u32, k: f32) -> u32 {
    let (r, g, b) = rgb(c);
    pack((r as f32 * k) as i32, (g as f32 * k) as i32, (b as f32 * k) as i32) | c & 0xff00_0000
}
/// Give a colour its own light.
pub const fn lit(c: u32, glow: u32) -> u32 {
    c & 0xff_ffff | glow << 24
}

/// 4x4 ordered dither thresholds, 0..1.
#[inline(always)]
pub fn bayer(x: i32, y: i32) -> f32 {
    const B: [u8; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
    (B[((y & 3) * 4 + (x & 3)) as usize] as f32 + 0.5) / 16.0
}

/// Pick from a dark-to-light ramp with dithering between steps. `t` is 0..1.
#[inline]
pub fn ramp(r: &[u32; 5], t: f32, x: i32, y: i32) -> u32 {
    let v = clamp01(t) * 4.0;
    let i = (v + (bayer(x, y) - 0.5) * 0.9).round().clamp(0.0, 4.0) as usize;
    r[i]
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sprite {
    pub w: i32,
    pub h: i32,
    pub col: Vec<u32>,
    pub mat: Vec<u8>,
}

impl Sprite {
    pub fn new(w: i32, h: i32) -> Sprite {
        let n = (w * h) as usize;
        Sprite { w, h, col: vec![0; n], mat: vec![0; n] }
    }
    #[inline(always)]
    pub fn inside(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && x < self.w && y < self.h
    }
    #[inline(always)]
    pub fn get(&self, x: i32, y: i32) -> u32 {
        if self.inside(x, y) {
            self.col[(y * self.w + x) as usize]
        } else {
            0
        }
    }
    #[inline(always)]
    pub fn mat_at(&self, x: i32, y: i32) -> Mat {
        if self.inside(x, y) {
            Mat::from_u8(self.mat[(y * self.w + x) as usize])
        } else {
            Mat::None
        }
    }
    #[inline]
    pub fn put(&mut self, x: i32, y: i32, c: u32, m: Mat) {
        if self.inside(x, y) {
            let i = (y * self.w + x) as usize;
            // Pure black would read as "empty".
            self.col[i] = if c == 0 { 0x010101 } else { c };
            self.mat[i] = m as u8;
        }
    }
    #[inline]
    pub fn clear(&mut self, x: i32, y: i32) {
        if self.inside(x, y) {
            let i = (y * self.w + x) as usize;
            self.col[i] = 0;
            self.mat[i] = 0;
        }
    }
    pub fn count(&self) -> usize {
        self.mat.iter().filter(|&&m| m != 0).count()
    }
    pub fn mirrored(&self) -> Sprite {
        let mut s = Sprite::new(self.w, self.h);
        for y in 0..self.h {
            for x in 0..self.w {
                let (a, b) = ((y * self.w + x) as usize, (y * self.w + self.w - 1 - x) as usize);
                s.col[b] = self.col[a];
                s.mat[b] = self.mat[a];
            }
        }
        s
    }
}

/// A sprite being painted. Methods chain so drawings read like a list of brush strokes.
pub struct Pix {
    pub s: Sprite,
    pub m: Mat,
    pub seed: u32,
}

impl Pix {
    pub fn new(w: i32, h: i32, m: Mat) -> Pix {
        Pix { s: Sprite::new(w, h), m, seed: (w * 31 + h * 17) as u32 }
    }
    pub fn mat(&mut self, m: Mat) -> &mut Self {
        self.m = m;
        self
    }
    pub fn dot(&mut self, x: i32, y: i32, c: u32) -> &mut Self {
        self.s.put(x, y, c, self.m);
        self
    }
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) -> &mut Self {
        for j in y..y + h {
            for i in x..x + w {
                self.s.put(i, j, c, self.m);
            }
        }
        self
    }
    /// Filled rectangle shaded along y (or x) from ramp position `a` to `b`.
    pub fn grad(&mut self, x: i32, y: i32, w: i32, h: i32, r: &[u32; 5], a: f32, b: f32, along_x: bool) -> &mut Self {
        for j in 0..h {
            for i in 0..w {
                let t = if along_x { (i as f32 + 0.5) / w as f32 } else { (j as f32 + 0.5) / h as f32 };
                self.s.put(x + i, y + j, ramp(r, lerp(a, b, t), x + i, y + j), self.m);
            }
        }
        self
    }
    /// A bar that is bright in the middle and dark at both long edges, like a lit cylinder.
    pub fn tube(&mut self, x: i32, y: i32, w: i32, h: i32, r: &[u32; 5], lying: bool) -> &mut Self {
        for j in 0..h {
            for i in 0..w {
                let t = if lying { (j as f32 + 0.5) / h as f32 } else { (i as f32 + 0.5) / w as f32 };
                let v = 1.0 - ((t - 0.38) * 1.75).powi(2).min(1.0);
                self.s.put(x + i, y + j, ramp(r, 0.12 + v * 0.72, x + i, y + j), self.m);
            }
        }
        self
    }
    pub fn line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, c: u32) -> &mut Self {
        let n = (x1 - x0).abs().max((y1 - y0).abs()).max(1);
        for i in 0..=n {
            let x = x0 as f32 + (x1 - x0) as f32 * i as f32 / n as f32;
            let y = y0 as f32 + (y1 - y0) as f32 * i as f32 / n as f32;
            self.s.put(x.round() as i32, y.round() as i32, c, self.m);
        }
        self
    }
    /// Ellipse with centre and radii in half-pixel-friendly floats.
    pub fn disc(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, c: u32) -> &mut Self {
        self.shade_disc(cx, cy, rx, ry, |_, _, _| c)
    }
    /// Ellipse coloured by a function of position (-1..1 each way) and pixel hash.
    pub fn shade_disc(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, f: impl Fn(f32, f32, (i32, i32)) -> u32) -> &mut Self {
        for y in (cy - ry).floor() as i32..=(cy + ry).ceil() as i32 {
            for x in (cx - rx).floor() as i32..=(cx + rx).ceil() as i32 {
                let (u, v) = ((x as f32 + 0.5 - cx) / rx, (y as f32 + 0.5 - cy) / ry);
                if u * u + v * v <= 1.0 {
                    let c = f(u, v, (x, y));
                    if c != 0 {
                        self.s.put(x, y, c, self.m);
                    }
                }
            }
        }
        self
    }
    /// A round thing lit from the upper left.
    pub fn ball(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, r: &[u32; 5]) -> &mut Self {
        let r = *r;
        self.shade_disc(cx, cy, rx, ry, move |u, v, (x, y)| {
            let d = ((u + 0.32).powi(2) + (v + 0.36).powi(2)).sqrt();
            ramp(&r, 0.98 - d * 0.62, x, y)
        })
    }
    /// Filled polygon.
    pub fn poly(&mut self, pts: &[(f32, f32)], c: u32) -> &mut Self {
        self.poly_shade(pts, |_, _| c)
    }
    pub fn poly_shade(&mut self, pts: &[(f32, f32)], f: impl Fn(i32, i32) -> u32) -> &mut Self {
        let span = |f: fn(&(f32, f32)) -> f32, most: i32| {
            let (lo, hi) = pts.iter().map(f).fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(v), b.max(v)));
            (lo.floor() as i32 - 1).clamp(0, most)..(hi.ceil() as i32 + 1).clamp(0, most)
        };
        let (xs, ys) = (span(|p| p.0, self.s.w), span(|p| p.1, self.s.h));
        for y in ys {
            let py = y as f32 + 0.5;
            for x in xs.clone() {
                let px = x as f32 + 0.5;
                let mut odd = false;
                let mut j = pts.len() - 1;
                for i in 0..pts.len() {
                    let ((xi, yi), (xj, yj)) = (pts[i], pts[j]);
                    if (yi > py) != (yj > py) && px < (xj - xi) * (py - yi) / (yj - yi) + xi {
                        odd = !odd;
                    }
                    j = i;
                }
                if odd {
                    self.s.put(x, y, f(x, y), self.m);
                }
            }
        }
        self
    }
    /// Text art: each character looks up a colour, space or `.` is skipped.
    pub fn art(&mut self, x: i32, y: i32, key: &[(char, u32)], rows: &[&str]) -> &mut Self {
        for (j, row) in rows.iter().enumerate() {
            for (i, ch) in row.chars().enumerate() {
                if let Some(&(_, c)) = key.iter().find(|k| k.0 == ch) {
                    self.s.put(x + i as i32, y + j as i32, c, self.m);
                }
            }
        }
        self
    }
    /// Text art over a ramp: `0`..`4` pick a shade.
    pub fn shades(&mut self, x: i32, y: i32, r: &[u32; 5], rows: &[&str]) -> &mut Self {
        for (j, row) in rows.iter().enumerate() {
            for (i, ch) in row.bytes().enumerate() {
                if (b'0'..=b'4').contains(&ch) {
                    self.s.put(x + i as i32, y + j as i32, r[(ch - b'0') as usize], self.m);
                }
            }
        }
        self
    }
    /// Roughen existing pixels a little so big areas don't look flat.
    pub fn grain(&mut self, amount: f32) -> &mut Self {
        for y in 0..self.s.h {
            for x in 0..self.s.w {
                let i = (y * self.s.w + x) as usize;
                if self.s.col[i] != 0 {
                    let k = hash2(x, y, self.seed);
                    let f = if k < 0.14 { 1.0 - amount } else if k > 0.9 { 1.0 + amount } else { 1.0 };
                    self.s.col[i] = dim(self.s.col[i], f).max(1);
                }
            }
        }
        self
    }
    /// Darken the outermost pixels so shapes hold together at any angle.
    pub fn rim(&mut self, k: f32) -> &mut Self {
        let old = self.s.clone();
        for y in 0..old.h {
            for x in 0..old.w {
                if old.get(x, y) != 0 && [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|d| old.get(x + d.0, y + d.1) == 0) {
                    let i = (y * old.w + x) as usize;
                    self.s.col[i] = dim(old.col[i], k).max(1);
                }
            }
        }
        self
    }
    /// Stamp another sprite on top.
    pub fn stamp(&mut self, o: &Sprite, x: i32, y: i32) -> &mut Self {
        for j in 0..o.h {
            for i in 0..o.w {
                let c = o.get(i, j);
                if c != 0 {
                    self.s.put(x + i, y + j, c, o.mat_at(i, j));
                }
            }
        }
        self
    }
    pub fn cut(&mut self, x: i32, y: i32, w: i32, h: i32) -> &mut Self {
        for j in y..y + h {
            for i in x..x + w {
                self.s.clear(i, j);
            }
        }
        self
    }
    /// Copy the left half onto the right.
    pub fn mirror(&mut self) -> &mut Self {
        for y in 0..self.s.h {
            for x in 0..self.s.w / 2 {
                let (a, b) = ((y * self.s.w + x) as usize, (y * self.s.w + self.s.w - 1 - x) as usize);
                self.s.col[b] = self.s.col[a];
                self.s.mat[b] = self.s.mat[a];
            }
        }
        self
    }
    pub fn done(&mut self) -> Sprite {
        std::mem::take(&mut self.s)
    }
}
