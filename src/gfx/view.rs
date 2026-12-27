//! Draws the world at one buffer pixel per world pixel, in parallel horizontal bands.
//!
//! 1. backdrop, map, sprites, particles, front grass: colour plus an id per pixel
//! 2. outlines and rim light from the ids, so edges stay crisp at every rotation
//! 3. a quarter-resolution light map, dithered up to full size
//!
//! The result is scaled to the window in [`present`].

use super::backdrop::Backdrop;
use super::canvas::Canvas;
use super::pix::*;
use super::terrain::{Terrain, CHUNK};
use crate::jobs::{par_for, Shared};
use crate::math::*;

/// Pixel ids. Bodies use `BODY` and up: twelve bits of object, four bits of part.
pub mod id {
    /// Sky: already the right brightness, ignores ambient light.
    pub const SKY: u16 = 0;
    pub const WALL: u16 = 1;
    pub const LAND: u16 = 2;
    pub const AIR: u16 = 3;
    pub const BODY: u16 = 16;
    pub fn body(object: u32, part: u32) -> u16 {
        ((1 + object % 4094) << 4 | (part & 15)) as u16
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Op<'a> {
    Spr { s: &'a Sprite, p: V2, org: V2, rot: Rot, id: u16, tint: u32, amount: u8, glow: u8 },
    Line { a: V2, b: V2, c: u32, wide: i32 },
    /// A circle filled with a dither pattern; `fill` is 0..1.
    Puff { p: V2, r: f32, c: u32, fill: f32 },
    Ring { p: V2, r: f32, thick: f32, c: u32, fill: f32 },
    /// A pool: tints what is behind it, with a moving surface. `waves` holds one height per 4 px.
    Water { x0: f32, x1: f32, top: f32, bottom: f32, waves: &'a [(f32, f32)], c: u32, look: Wet, dry: &'a [Dry] },
}

/// The inside of a hull that floats. There is no water in there.
#[derive(Clone, Debug)]
pub struct Dry {
    pub p: V2,
    pub rot: Rot,
    pub org: V2,
    /// The first of its rows, and from where to where each of them is open.
    pub rim: i32,
    pub rows: Vec<(i32, i32)>,
    /// Nothing of it is further away from `p` than this.
    pub reach: f32,
}

impl Dry {
    fn has(&self, q: V2) -> bool {
        let l = self.rot.inv_mul(q - self.p) + self.org;
        let row = l.y.floor() as i32 - self.rim;
        row >= 0 && self.rows.get(row as usize).is_some_and(|r| l.x >= r.0 as f32 && l.x < r.1 as f32)
    }
}

/// What a pool is like.
#[derive(Clone, Copy, Debug)]
pub struct Wet {
    /// Compared to the water of a pond, which is 1. More for the sea where it is warm.
    pub clear: f32,
    pub glow: u8,
    /// Covered by a crust that drifts and cracks.
    pub molten: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Dot {
    pub p: V2,
    pub size: i32,
    pub c: u32,
}

#[derive(Clone, Copy, Debug)]
pub struct Light {
    pub p: V2,
    pub r: f32,
    pub c: [f32; 3],
}

/// A bead of liquid. Close ones melt into each other.
#[derive(Clone, Copy, Debug)]
pub struct Blob {
    pub p: V2,
    /// Colour, with its own glow in the top byte.
    pub c: u32,
    /// How much shows through, and how glossy it is, 0 to 1.
    pub clear: f32,
    pub gloss: f32,
}

/// Reach of a blob in pixels, and how strong they have to be together to count as liquid.
const BLOB: f32 = 6.5;
pub const EDGE: f32 = 0.85;
/// Close to the ground less is enough, so no gap shows.
const EDGE_BY_LAND: f32 = 0.3;

/// Every pixel a blob at `p` has a say in, and how strong it is there.
#[inline(always)]
pub fn stamp(p: V2, mut f: impl FnMut(i32, i32, f32)) {
    let (x0, y0) = ((p.x - BLOB).floor() as i32, (p.y - BLOB).floor() as i32);
    const N: i32 = BLOB as i32 * 2 + 2;
    for y in y0..=y0 + N {
        let dy = (y as f32 + 0.5 - p.y) * (1.0 / BLOB);
        let k = 1.0 - dy * dy;
        if k <= 0.0 {
            continue;
        }
        for x in x0..=x0 + N {
            let dx = (x as f32 + 0.5 - p.x) * (1.0 / BLOB);
            let k = k - dx * dx;
            if k > 0.0 {
                f(x, y, k * k);
            }
        }
    }
}

/// Which parts of the view are how deep under a liquid surface, in cells of eight pixels.
pub struct Depths {
    pub w: i32,
    pub h: i32,
    pub cells: Vec<u8>,
}

/// Rows of cells above the view that count as well.
pub const ABOVE: i32 = 20;

impl Depths {
    pub fn new(blobs: &[Blob], cam: V2, w: i32, h: i32) -> Depths {
        let (w, h) = (w / 8 + 3, h / 8 + 3 + ABOVE);
        let mut cells = vec![0u8; (w * h) as usize];
        for b in blobs {
            let (x, y) = (((b.p.x - cam.x) * 0.125).floor() as i32 + 1, ((b.p.y - cam.y) * 0.125).floor() as i32 + ABOVE);
            if x >= 0 && y >= 0 && x < w && y < h {
                cells[(y * w + x) as usize] = 1;
            }
        }
        for y in 1..h {
            for x in 0..w {
                let i = (y * w + x) as usize;
                if cells[i] != 0 {
                    cells[i] = cells[i - w as usize].saturating_add(1);
                }
            }
        }
        Depths { w, h, cells }
    }

    /// Smooth depth in pixels at a pixel of the view.
    #[inline(always)]
    fn at(&self, x: i32, y: i32) -> f32 {
        let (cx, cy) = ((x >> 3) + 1, (y >> 3) + ABOVE);
        if cy >= self.h {
            return 0.0;
        }
        let side = if x & 7 < 4 { cx - 1 } else { cx + 1 };
        let row = cy * self.w;
        let a = self.cells[(row + cx) as usize] as f32;
        let b = self.cells[(row + side.clamp(0, self.w - 1)) as usize] as f32;
        let t = ((x & 7) as f32 - 3.5).abs() * 0.125;
        let d = if b > 0.0 { a + (b - a) * t } else { a };
        ((d - 1.0) * 8.0 + (y & 7) as f32).max(0.0)
    }
}

pub struct Scene<'a> {
    pub blobs: &'a [Blob],
    /// World position of the top-left pixel. Whole numbers only.
    pub cam: V2,
    pub back: &'a Backdrop,
    pub land: &'a Terrain,
    pub ops: &'a [Op<'a>],
    pub dots: &'a [Dot],
    pub lights: &'a [Light],
    pub ambient: [f32; 3],
    /// Rooms with a light of their own.
    pub rooms: &'a [(Aabb, [f32; 3])],
    /// Brightness of the sky.
    pub sky: [f32; 3],
    pub time: f32,
    /// Object number (an id without its part) to outline brightly. 0 = none.
    pub hover: u16,
}

#[derive(Default)]
pub struct View {
    pub w: i32,
    pub h: i32,
    col: Vec<u32>,
    ids: Vec<u16>,
    pub out: Vec<u32>,
    light: Vec<[f32; 3]>,
    lw: i32,
    lh: i32,
}

const BAND: i32 = 24;

struct Band<'a> {
    w: i32,
    y0: i32,
    y1: i32,
    col: &'a mut [u32],
    ids: &'a mut [u16],
}

impl Band<'_> {
    #[inline(always)]
    fn put(&mut self, x: i32, y: i32, c: u32, id: u16) {
        if x >= 0 && x < self.w && y >= self.y0 && y < self.y1 {
            let i = ((y - self.y0) * self.w + x) as usize;
            self.col[i] = c;
            self.ids[i] = id;
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn sprite(&mut self, s: &Sprite, p: V2, org: V2, mut rot: Rot, id: u16, tint: u32, amount: u8, glow: u8) {
        // Tiny tilts on resting objects look like glitches, so straighten them.
        if rot.s.abs() < 0.016 {
            rot = Rot { c: rot.c.signum(), s: 0.0 };
        } else if rot.c.abs() < 0.016 {
            rot = Rot { c: 0.0, s: rot.s.signum() };
        }
        let (w, h) = (s.w as f32, s.h as f32);
        let corners = [v2(0.0, 0.0), v2(w, 0.0), v2(0.0, h), v2(w, h)].map(|c| p + rot.mul(c - org));
        let lo = corners.iter().fold(corners[0], |a, &b| a.min(b));
        let hi = corners.iter().fold(corners[0], |a, &b| a.max(b));
        let y0 = (lo.y.floor() as i32).max(self.y0);
        let y1 = (hi.y.ceil() as i32).min(self.y1);
        if y0 >= y1 || hi.x < 0.0 || lo.x >= self.w as f32 {
            return;
        }
        let plain = amount == 0 && glow == 0;
        for y in y0..y1 {
            let fy = y as f32 + 0.5 - p.y;
            // Sprite coordinates at x = 0 along this row.
            let u0 = rot.c * (0.5 - p.x) + rot.s * fy + org.x;
            let v0 = -rot.s * (0.5 - p.x) + rot.c * fy + org.y;
            let (mut a, mut b) = (0.0f32, self.w as f32);
            for (o, d, m) in [(u0, rot.c, w), (v0, -rot.s, h)] {
                if d.abs() < 1e-6 {
                    if o < 0.0 || o >= m {
                        b = -1.0;
                    }
                } else {
                    let (t0, t1) = (-o / d, (m - o) / d);
                    a = a.max(t0.min(t1));
                    b = b.min(t0.max(t1));
                }
            }
            if a >= b {
                continue;
            }
            let (xs, xe) = (a.floor().max(0.0) as i32, (b.ceil() as i32).min(self.w));
            let mut u = ((u0 + rot.c * xs as f32) * 65536.0) as i32;
            let mut v = ((v0 - rot.s * xs as f32) * 65536.0) as i32;
            let (du, dv) = ((rot.c * 65536.0) as i32, (-rot.s * 65536.0) as i32);
            let row = ((y - self.y0) * self.w) as usize;
            let cols = &mut self.col[row + xs as usize..row + xe as usize];
            let ids = &mut self.ids[row + xs as usize..row + xe as usize];
            for (c, i) in cols.iter_mut().zip(ids) {
                let (iu, iv) = (u >> 16, v >> 16);
                u += du;
                v += dv;
                if (iu as u32) < s.w as u32 && (iv as u32) < s.h as u32 {
                    // Safety: both coordinates were just checked.
                    let px = unsafe { *s.col.get_unchecked((iv * s.w + iu) as usize) };
                    if px != 0 {
                        *c = if plain { px } else { tinted(px, tint, amount, glow) };
                        *i = id;
                    }
                }
            }
        }
    }

    fn line(&mut self, a: V2, b: V2, c: u32, wide: i32) {
        let d = b - a;
        let n = d.x.abs().max(d.y.abs()).ceil().max(1.0);
        // Only walk the part of the line inside this band.
        let (mut t0, mut t1) = (0.0f32, 1.0f32);
        let (lo, hi) = (self.y0 as f32 - wide as f32, self.y1 as f32 + wide as f32);
        if d.y.abs() > 1e-6 {
            let (p, q) = ((lo - a.y) / d.y, (hi - a.y) / d.y);
            t0 = t0.max(p.min(q));
            t1 = t1.min(p.max(q));
        } else if a.y < lo || a.y > hi {
            return;
        }
        if t0 > t1 {
            return;
        }
        for k in (t0 * n).floor() as i32..=(t1 * n).ceil() as i32 {
            let p = a + d * (k as f32 / n);
            let (x, y) = (p.x.floor() as i32, p.y.floor() as i32);
            for j in 0..wide {
                for i in 0..wide {
                    self.put(x + i - wide / 2, y + j - wide / 2, c, id::AIR);
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn water(&mut self, x0: f32, x1: f32, top: f32, bottom: f32, waves: &[(f32, f32)], c: u32, look: Wet, dry: &[Dry], cam: V2, time: f32) {
        if waves.len() < 2 || bottom < self.y0 as f32 || top - 60.0 > self.y1 as f32 {
            return;
        }
        let (xs, xe) = ((x0.floor() as i32).max(0), (x1.ceil() as i32).min(self.w));
        let shine = if look.clear > 0.9 { lit(0xd8f0f6, 50) } else { lit(mix(c, 0xffffff, 0.45), look.glow.max(50) as u32) };
        let mut near: Vec<&Dry> = Vec::new();
        for x in xs..xe {
            near.clear();
            near.extend(dry.iter().filter(|d| (d.p.x - cam.x - x as f32).abs() < d.reach));
            let u = (x as f32 - x0).max(0.0) * 0.25;
            let i = (u as usize).min(waves.len() - 2);
            let h = lerp(waves[i].0, waves[i + 1].0, u - i as f32);
            let wx = x as f32 + cam.x;
            let idle = (wx * 0.052 + time * 1.3).sin() * 0.8 + (wx * 0.021 - time * 0.8).sin();
            let s = (top + h + idle).round() as i32;
            for y in s.max(self.y0)..(bottom as i32).min(self.y1) {
                let k = ((y - self.y0) * self.w + x) as usize;
                if self.ids[k] == id::LAND || near.iter().any(|d| d.has(cam + v2(x as f32 + 0.5, y as f32 + 0.5))) {
                    continue;
                }
                let d = y - s;
                if look.molten {
                    // Slow plates of crust with fire in between.
                    let (fx, fy) = (wx + time * 5.0, y as f32 + cam.y);
                    let n = noise2(fx * 0.035, fy * 0.06 + time * 0.05, 311) * 0.7 + noise2(fx * 0.11 - time * 0.2, fy * 0.15, 313) * 0.3;
                    let heat = 1.0 - ((n - 0.5).abs() * 5.0).min(1.0) + if d < 3 { 0.35 } else { 0.0 } + (bayer(wx as i32, y + cam.y as i32) - 0.5) * 0.12;
                    let (hot, glow) = if heat > 0.9 { (0xffe07a, 255) } else if heat > 0.66 { (0xffa032, 250) } else if heat > 0.4 { (0xf0641e, 220) } else if heat > 0.16 { (0xb43418, 170) } else { (0x6a2018, 110) };
                    self.col[k] = lit(hot, glow);
                    self.ids[k] = if d == 0 { id::AIR } else { id::WALL };
                } else if d == 0 {
                    self.col[k] = shine;
                    self.ids[k] = id::AIR;
                } else {
                    let a = if d < 3 { 86 } else { (104 + d / 3).min(196) };
                    let a = (255 - ((255 - a) as f32 * look.clear) as i32).max(40);
                    self.col[k] = tinted(self.col[k], c, a as u8, look.glow);
                    if self.ids[k] == id::SKY {
                        self.ids[k] = id::WALL;
                    }
                }
            }
        }
    }

    /// Melt blobs together and paint them over what is there so far.
    fn liquid(&mut self, blobs: &[Blob], mine: &[u32], cam: V2, land: &Terrain, deep: &Depths) {
        if mine.is_empty() {
            return;
        }
        let w = self.w as usize;
        // Two more rows above and below, to see where the surface is.
        let rows = (self.y1 - self.y0 + 4) as usize;
        let y0 = self.y0 - 2;
        // Weight, red, green, blue; then see-through, glow and gloss.
        let mut sum = vec![[0.0f32; 4]; w * rows];
        let mut look = vec![[0.0f32; 4]; w * rows];
        let (mut lo, mut hi) = (self.w, 0);
        for &i in mine {
            let b = &blobs[i as usize];
            let c = [1.0, (b.c >> 16 & 255) as f32, (b.c >> 8 & 255) as f32, (b.c & 255) as f32];
            let k = [b.clear, (b.c >> 24) as f32, b.gloss, 0.0];
            stamp(b.p - cam, |x, y, f| {
                let y = y - y0;
                if x >= 0 && x < w as i32 && y >= 0 && y < rows as i32 {
                    let i = y as usize * w + x as usize;
                    for j in 0..4 {
                        sum[i][j] += c[j] * f;
                        look[i][j] += k[j] * f;
                    }
                }
            });
            let x = (b.p.x - cam.x) as i32;
            lo = lo.min(x - 8);
            hi = hi.max(x + 9);
        }
        let (lo, hi) = (lo.max(0), hi.min(self.w));
        let (cx, cy) = (cam.x as i32, cam.y as i32);
        let solid = |x: i32, y: i32| land.solid(x + cx, y + cy);
        let at = |x: i32, y: i32| sum[(y - y0) as usize * w + x.clamp(0, w as i32 - 1) as usize][0];
        let wet = |x: i32, y: i32| {
            let f = at(x, y);
            f >= EDGE || (f >= EDGE_BY_LAND && (solid(x, y + 1) || solid(x, y + 2) || solid(x - 1, y) || solid(x + 1, y) || solid(x - 2, y) || solid(x + 2, y)))
        };
        for y in self.y0..self.y1 {
            for x in lo..hi {
                let j = (y - y0) as usize * w + x as usize;
                let f = sum[j][0];
                if f < EDGE_BY_LAND {
                    continue;
                }
                let i = ((y - self.y0) * self.w + x) as usize;
                if self.ids[i] == id::LAND || !wet(x, y) {
                    continue;
                }
                let n = 1.0 / f;
                let mut c = [sum[j][1] * n, sum[j][2] * n, sum[j][3] * n];
                let [clear, glow, gloss, _] = look[j].map(|v| v * n);
                let d = deep.at(x, y);
                let (wx, wy) = (x + cx, y + cy);
                let grain = bayer(wx, wy) - 0.5;
                let top = !wet(x, y - 1) && !solid(x, y - 1);
                let mut see = clear * (1.0 - (d * 0.004).min(0.45));
                if top {
                    // The surface catches the light.
                    let k = 0.4 + gloss * 0.25;
                    c = c.map(|v| v + (255.0 - v) * k);
                    see *= 0.3;
                } else {
                    // Slope of the field: lit from the upper left where it bulges.
                    let (gx, gy) = (at(x + 1, y) - at(x - 1, y), at(x, y + 1) - at(x, y - 1));
                    let bulge = ((gx + gy * 1.4) * gloss * 0.9).clamp(-0.25, 0.4) * (1.0 - (f - EDGE) * 1.1).clamp(0.0, 1.0);
                    // Darker further down, in steps.
                    let dark = ((d * 0.0045).min(0.42) * 12.0 + grain).round().max(0.0) * (1.0 / 12.0);
                    let edge = !wet(x - 1, y) && !solid(x - 1, y) || !wet(x + 1, y) && !solid(x + 1, y) || !wet(x, y + 1) && !solid(x, y + 1);
                    let k = (1.0 - dark * (1.0 - glow * (1.0 / 255.0))) * if edge { 0.8 } else { 1.0 };
                    c = c.map(|v| v * k);
                    if bulge > 0.0 {
                        c = c.map(|v| v + (255.0 - v) * bulge);
                    } else {
                        c = c.map(|v| v * (1.0 + bulge));
                    }
                }
                let under = self.col[i];
                let mix = |s: u32, v: f32| ((v * (1.0 - see) + (under >> s & 255) as f32 * see) as u32).min(255) << s;
                self.col[i] = mix(16, c[0]) | mix(8, c[1]) | mix(0, c[2]) | (glow as u32).min(255) << 24;
                if self.ids[i] == id::SKY {
                    self.ids[i] = id::WALL;
                }
            }
        }
    }

    fn puff(&mut self, p: V2, r: f32, inner: f32, c: u32, fill: f32) {
        let y0 = ((p.y - r).floor() as i32).max(self.y0);
        let y1 = ((p.y + r).ceil() as i32).min(self.y1);
        let (r2, i2) = (r * r, inner * inner);
        let keep_id = c >> 24 > 0;
        for y in y0..y1 {
            let dy = y as f32 + 0.5 - p.y;
            let half = (r2 - dy * dy).max(0.0).sqrt();
            let (xs, xe) = (((p.x - half).floor() as i32).max(0), ((p.x + half).ceil() as i32).min(self.w));
            for x in xs..xe {
                let dx = x as f32 + 0.5 - p.x;
                let d2 = dx * dx + dy * dy;
                if d2 <= r2 && d2 >= i2 && bayer(x, y) < fill {
                    let i = ((y - self.y0) * self.w + x) as usize;
                    self.col[i] = c;
                    if !keep_id || self.ids[i] == id::SKY {
                        self.ids[i] = id::AIR;
                    }
                }
            }
        }
    }
}

#[inline]
fn tinted(px: u32, tint: u32, amount: u8, glow: u8) -> u32 {
    let a = amount as u32;
    let f = |s: u32| {
        let (x, y) = (px >> s & 255, tint >> s & 255);
        ((x * (256 - a) + y * a) >> 8) << s
    };
    f(0) | f(8) | f(16) | (px >> 24).max(glow as u32) << 24
}

impl View {
    pub fn resize(&mut self, w: i32, h: i32) {
        if (self.w, self.h) == (w, h) {
            return;
        }
        self.w = w;
        self.h = h;
        let n = (w * h) as usize;
        // Everything is painted over anyway, so keep the memory while zooming.
        self.col.resize(n, 0);
        self.ids.resize(n, 0);
        self.out.resize(n, 0);
        self.lw = w / 4 + 3;
        self.lh = h / 4 + 3;
        self.light.resize((self.lw * self.lh) as usize, [0.0; 3]);
    }

    /// What was drawn at a pixel last frame.
    pub fn id_at(&self, x: i32, y: i32) -> u16 {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            self.ids[(y * self.w + x) as usize]
        } else {
            0
        }
    }

    pub fn render(&mut self, s: &Scene) {
        let (w, h) = (self.w, self.h);
        if w <= 0 || h <= 0 {
            return;
        }
        let bands = (h + BAND - 1) / BAND;
        // Hand each particle to the bands it touches.
        let mut buckets: Vec<Vec<u32>> = vec![Vec::new(); bands as usize];
        for (i, d) in s.dots.iter().enumerate() {
            let y = (d.p.y - s.cam.y).floor() as i32;
            let x = (d.p.x - s.cam.x).floor() as i32;
            if x < -4 || x > w + 4 || y < -4 || y > h + 4 {
                continue;
            }
            let (a, b) = ((y - d.size) / BAND, (y + d.size) / BAND);
            for k in a.max(0)..=b.min(bands - 1) {
                buckets[k as usize].push(i as u32);
            }
        }

        let mut wet: Vec<Vec<u32>> = vec![Vec::new(); bands as usize];
        let deep = Depths::new(s.blobs, s.cam, if s.blobs.is_empty() { 0 } else { w }, if s.blobs.is_empty() { 0 } else { h });
        for (i, b) in s.blobs.iter().enumerate() {
            let (x, y) = (b.p.x - s.cam.x, b.p.y - s.cam.y);
            if x < -8.0 || x > w as f32 + 8.0 {
                continue;
            }
            let (a, b) = (((y - 9.0) / BAND as f32).floor() as i32, ((y + 9.0) / BAND as f32).floor() as i32);
            for k in a.max(0)..=b.min(bands - 1) {
                wet[k as usize].push(i as u32);
            }
        }

        let (col, ids) = (Shared(self.col.as_mut_ptr()), Shared(self.ids.as_mut_ptr()));
        par_for(bands as usize, &|k| {
            let (y0, y1) = (k as i32 * BAND, ((k as i32 + 1) * BAND).min(h));
            let (at, len) = ((y0 * w) as usize, ((y1 - y0) * w) as usize);
            // Safety: bands cover disjoint rows.
            let (col, ids) = unsafe { (col.slice(at, len), ids.slice(at, len)) };
            let mut b = Band { w, y0, y1, col, ids };
            for y in y0..y1 {
                let r = ((y - y0) * w) as usize..((y - y0 + 1) * w) as usize;
                s.back.row(s.cam, w, h, y, s.time, &mut b.col[r.clone()], &mut b.ids[r.clone()]);
                land_row(s.land, s.cam, y, &mut b.col[r.clone()], &mut b.ids[r.clone()], Layer::Back);
                land_row(s.land, s.cam, y, &mut b.col[r.clone()], &mut b.ids[r], Layer::Land);
            }
            b.liquid(s.blobs, &wet[k], s.cam, s.land, &deep);
            for op in s.ops {
                match *op {
                    Op::Spr { s: spr, p, org, rot, id, tint, amount, glow } => b.sprite(spr, p - s.cam, org, rot, id, tint, amount, glow),
                    Op::Line { a, b: e, c, wide } => b.line(a - s.cam, e - s.cam, c, wide),
                    Op::Puff { p, r, c, fill } => b.puff(p - s.cam, r, 0.0, c, fill),
                    Op::Ring { p, r, thick, c, fill } => b.puff(p - s.cam, r, (r - thick).max(0.0), c, fill),
                    Op::Water { x0, x1, top, bottom, waves, c, look, dry } => b.water(x0 - s.cam.x, x1 - s.cam.x, top - s.cam.y, bottom - s.cam.y, waves, c, look, dry, s.cam, s.time),
                }
            }
            for &i in &buckets[k] {
                let d = s.dots[i as usize];
                let (x, y) = ((d.p.x - s.cam.x).floor() as i32, (d.p.y - s.cam.y).floor() as i32);
                for j in 0..d.size {
                    for i in 0..d.size {
                        b.put(x + i - d.size / 2, y + j - d.size / 2, d.c, id::AIR);
                    }
                }
            }
            for y in y0..y1 {
                let r = ((y - y0) * w) as usize..((y - y0 + 1) * w) as usize;
                land_row(s.land, s.cam, y, &mut b.col[r.clone()], &mut b.ids[r], Layer::Front);
            }
        });

        self.build_light(s);
        let out = Shared(self.out.as_mut_ptr());
        let this = &*self;
        par_for(bands as usize, &|k| {
            let (y0, y1) = (k as i32 * BAND, ((k as i32 + 1) * BAND).min(h));
            let mut lr = vec![[0.0f32; 3]; w as usize + 8];
            for y in y0..y1 {
                // Safety: rows are disjoint.
                let row = unsafe { out.slice((y * w) as usize, w as usize) };
                this.finish_row(y, s, &mut lr, row);
            }
        });
    }

    fn build_light(&mut self, s: &Scene) {
        self.light.fill(s.ambient);
        for (a, c) in s.rooms {
            let (lo, hi) = ((a.lo - s.cam) * 0.25, (a.hi - s.cam) * 0.25);
            let (x0, x1) = ((lo.x.round() as i32).clamp(0, self.lw), (hi.x.round() as i32).clamp(0, self.lw));
            for y in (lo.y.round() as i32).max(0)..(hi.y.round() as i32).min(self.lh) {
                self.light[(y * self.lw + x0) as usize..(y * self.lw + x1.max(x0)) as usize].fill(*c);
            }
        }
        for l in s.lights {
            let p = (l.p - s.cam) * 0.25;
            let r = l.r * 0.25;
            if p.x + r < 0.0 || p.y + r < 0.0 || p.x - r > self.lw as f32 || p.y - r > self.lh as f32 || r <= 0.0 {
                continue;
            }
            let inv = 1.0 / (r * r);
            for y in ((p.y - r) as i32).max(0)..((p.y + r) as i32 + 2).min(self.lh) {
                let dy = y as f32 + 0.5 - p.y;
                let row = &mut self.light[(y * self.lw) as usize..((y + 1) * self.lw) as usize];
                for x in ((p.x - r) as i32).max(0)..((p.x + r) as i32 + 2).min(self.lw) {
                    let dx = x as f32 + 0.5 - p.x;
                    let f = 1.0 - (dx * dx + dy * dy) * inv;
                    if f > 0.0 {
                        let f = f * f;
                        let c = &mut row[x as usize];
                        c[0] += l.c[0] * f;
                        c[1] += l.c[1] * f;
                        c[2] += l.c[2] * f;
                    }
                }
            }
        }
    }

    fn finish_row(&self, y: i32, s: &Scene, lr: &mut [[f32; 3]], out: &mut [u32]) {
        let w = self.w as usize;
        let row = |yy: i32| {
            let yy = yy.clamp(0, self.h - 1) as usize;
            &self.ids[yy * w..(yy + 1) * w]
        };
        let (up, me, down) = (row(y - 1), row(y), row(y + 1));
        let col = &self.col[y as usize * w..(y as usize + 1) * w];

        // Smoothly stretch one row of the light map to full width.
        let fy = (y as f32 + 0.5) * 0.25 - 0.5;
        let iy = fy.floor().max(0.0);
        let ty = (fy - iy).clamp(0.0, 1.0);
        let a = &self.light[iy as usize * self.lw as usize..][..self.lw as usize];
        let b = &self.light[(iy as usize + 1) * self.lw as usize..][..self.lw as usize];
        let at = |i: usize| [0, 1, 2].map(|k| a[i][k] + (b[i][k] - a[i][k]) * ty);
        // Pixels 0 and 1 sit left of the first cell's centre.
        let mut prev = at(0);
        lr[0] = prev;
        lr[1] = prev;
        let mut x = 2;
        let mut cell = 1;
        while x < w {
            let next = at(cell);
            for k in 0..4 {
                let t = (k as f32 + 0.5) * 0.25;
                lr[x + k] = [0, 1, 2].map(|c| prev[c] + (next[c] - prev[c]) * t);
            }
            prev = next;
            x += 4;
            cell += 1;
        }

        let amb = s.ambient;
        for x in 0..w {
            let i = me[x];
            let mut c = col[x];
            let l = &lr[x];
            let left = me[x.saturating_sub(1)];
            let right = me[(x + 1).min(w - 1)];
            // Light comes in steps with a dither between them.
            let d = (bayer(x as i32 + s.cam.x as i32, y + s.cam.y as i32) - 0.5) * (1.0 / 9.0);
            if i < id::BODY {
                let near = (up[x] >= id::BODY) | (down[x] >= id::BODY) | (left >= id::BODY) | (right >= id::BODY);
                if near && i != id::AIR && c >> 24 < 64 {
                    if s.hover != 0 && [up[x], down[x], left, right].iter().any(|&n| n >> 4 == s.hover) {
                        out[x] = 0xffe9b0;
                        continue;
                    }
                    // One dark pixel around everything that moves.
                    c = pal::INK;
                    out[x] = shade(c, [0.55 + d; 3], [0.0; 3]);
                    continue;
                }
                if i == id::SKY {
                    // Air doesn't darken, but lamps leave a haze in it. Dithered in fine steps so
                    // the three channels stay in balance.
                    let b = bayer(x as i32 + s.cam.x as i32, y + s.cam.y as i32);
                    // Many lamps together saturate instead of adding up to fog.
                    let more = [0, 1, 2].map(|k| (l[k] - amb[k]).max(0.0));
                    let k = 0.2 * 36.0 / (more[0].max(more[1]).max(more[2]) + 1.1);
                    let haze = more.map(|m| (m * k + b).floor() * (1.0 / 36.0));
                    out[x] = shade(c, s.sky, haze);
                    continue;
                }
            }
            let mut k = 1.0f32;
            let mut add = 0.0f32;
            if i >= id::BODY {
                let same = |o: u16| o >> 4 == i >> 4;
                if up[x] != i {
                    if !same(up[x]) {
                        add = 0.13; // rim light from above
                    } else if up[x] > i {
                        k = 0.72;
                    }
                } else if down[x] != i && !same(down[x]) {
                    k = 0.72;
                }
                if left != i && left >= id::BODY && left > i {
                    k *= if same(left) { 0.74 } else { 0.5 };
                } else if right != i && right >= id::BODY && right > i {
                    k *= if same(right) { 0.74 } else { 0.5 };
                }
            }
            let em = (c >> 24) as f32 * (1.0 / 255.0);
            // Brightness moves in steps, but all three channels together, so the hue stays put.
            let top = l[0].max(l[1]).max(l[2]).max(0.02);
            let k = step((top + d).min(1.6)) / top * k + add;
            let q = [0, 1, 2].map(|j| l[j] * k * (1.0 - em) + em);
            let haze = [0, 1, 2].map(|j| (l[j] - amb[j]).max(0.0) * 0.05);
            out[x] = shade(c, q, haze);
        }
    }
}

/// Snap a light level to one of a few steps.
#[inline(always)]
fn step(x: f32) -> f32 {
    ((x * 9.0 + 0.5) as i32) as f32 * (1.0 / 9.0)
}

#[inline(always)]
fn shade(c: u32, l: [f32; 3], add: [f32; 3]) -> u32 {
    let f = |s: u32, k: usize| {
        let v = (c >> s & 255) as f32 * l[k] + add[k] * 255.0;
        (v as i32).min(255) as u32
    };
    f(16, 0) << 16 | f(8, 1) << 8 | f(0, 2)
}

#[derive(Clone, Copy, PartialEq)]
enum Layer {
    /// Painted walls and furniture.
    Back,
    Land,
    /// Grass, for example.
    Front,
}

/// Copy one row of a layer of the map.
fn land_row(t: &Terrain, cam: V2, y: i32, col: &mut [u32], ids: &mut [u16], layer: Layer) {
    let wy = y + cam.y as i32;
    let cy = wy.div_euclid(CHUNK);
    let ly = wy.rem_euclid(CHUNK) as usize;
    let x0 = cam.x as i32;
    let w = col.len() as i32;
    let mut cx = x0.div_euclid(CHUNK);
    loop {
        let sx = cx * CHUNK - x0;
        if sx >= w {
            break;
        }
        if let Some(ch) = t.chunk(cx, cy) {
            let (src, id) = match layer {
                Layer::Back => (&ch.back, id::WALL),
                Layer::Land => (&ch.col, id::LAND),
                Layer::Front => (&ch.front, id::AIR),
            };
            if let Some(src) = src {
                let src = &src[ly * CHUNK as usize..(ly + 1) * CHUNK as usize];
                let (a, b) = (sx.max(0), (sx + CHUNK).min(w));
                for x in a..b {
                    let c = src[(x - sx) as usize];
                    if c != 0 {
                        col[x as usize] = c;
                        ids[x as usize] = id;
                    }
                }
            }
        }
        cx += 1;
    }
}

/// Somebody else who can paint: a graphics card, for example. Gets the same scene as [`View::render`]
/// and does what [`present`] does as well.
pub trait Brush {
    /// `size` is how much of the world to paint, in pixels, and `window` how large the window is.
    fn paint(&mut self, s: &Scene, size: (i32, i32), window: (usize, usize), fit: Fit, ui: &Canvas, ui_scale: usize);
}

/// Where a picture goes.
pub enum Paper<'a> {
    Pixels(&'a mut [u32]),
    Brush(&'a mut dyn Brush),
}

/// How the world buffer maps to the window.
#[derive(Clone, Copy, Debug)]
pub struct Fit {
    /// Window pixels per world pixel.
    pub zoom: f32,
    /// Window pixels to shift left and up, for smooth scrolling between world pixels.
    pub off: V2,
}

/// Scale the world to the window and lay the interface over it.
pub fn present(dst: &mut [u32], dw: usize, dh: usize, v: &View, fit: Fit, ui: &Canvas, ui_scale: usize) {
    if dw == 0 || dh == 0 || v.w == 0 || v.h == 0 {
        return;
    }
    let inv = 1.0 / fit.zoom;
    let xmap: Vec<u32> = (0..dw).map(|x| (((x as f32 + 0.5 + fit.off.x) * inv) as i32).clamp(0, v.w - 1) as u32).collect();
    let rows_per = 32usize;
    let out = Shared(dst.as_mut_ptr());
    par_for(dh.div_ceil(rows_per), &|k| {
        let (y0, y1) = (k * rows_per, ((k + 1) * rows_per).min(dh));
        // Safety: each task writes its own rows.
        let rows = unsafe { out.slice(y0 * dw, (y1 - y0) * dw) };
        let mut last: Option<(usize, usize, usize)> = None;
        for y in y0..y1 {
            let wy = (((y as f32 + 0.5 + fit.off.y) * inv) as i32).clamp(0, v.h - 1) as usize;
            let uy = y / ui_scale;
            let at = (y - y0) * dw;
            // Most window rows repeat the one above, so just copy it.
            if let Some((lw, lu, lat)) = last {
                if lw == wy && lu == uy {
                    rows.copy_within(lat..lat + dw, at);
                    continue;
                }
            }
            last = Some((wy, uy, at));
            let src = &v.out[wy * v.w as usize..(wy + 1) * v.w as usize];
            let row = &mut rows[at..at + dw];
            for (d, &x) in row.iter_mut().zip(&xmap) {
                // Safety: xmap is clamped to the row width.
                *d = unsafe { *src.get_unchecked(x as usize) };
            }
            if uy < ui.h as usize {
                ui.overlay_row(uy, ui_scale, row);
            }
        }
    });
}
