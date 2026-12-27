//! Parallax scenery behind the map. Layers repeat sideways forever.

use super::pix::*;
use super::view::id;
use crate::math::*;

pub struct Layer {
    pub w: i32,
    pub h: i32,
    pub px: Vec<u32>,
    /// 0 = infinitely far away, 1 = moves with the map.
    pub depth: f32,
    /// The same for up and down, if it differs.
    pub rise: Option<f32>,
    /// Top edge relative to the horizon, in pixels.
    pub top: i32,
    /// Fills everything below the layer's bottom edge. 0 = nothing.
    pub under: u32,
    /// Drifts sideways by itself (pixels per second), for clouds.
    pub drift: f32,
    /// Repeats vertically too and catches lamp light, for indoor walls.
    pub wall: bool,
    /// There is only one of it, however wide the screen: this far across, from 0 to 1.
    pub once: Option<f32>,
}

pub struct Backdrop {
    /// No other backdrop has the same number.
    pub stamp: u32,
    /// Dithered sky rows, four pixels wide.
    pub sky: Vec<[u32; 4]>,
    /// Row of `sky` that sits on the horizon.
    pub sky_base: i32,
    pub horizon: f32,
    pub layers: Vec<Layer>,
}

impl Layer {
    /// How far below the middle of the view its top edge is.
    pub fn below(&self, horizon: f32, mid: f32) -> i32 {
        ((horizon - mid) * self.rise.unwrap_or(self.depth)).round() as i32 + self.top
    }
}

impl Backdrop {
    /// A vertical gradient through `stops` (position 0..1, colour), dithered.
    pub fn new(horizon: f32, height: i32, base: i32, stops: &[(f32, u32)]) -> Backdrop {
        let steps = 26.0;
        let sky = (0..height)
            .map(|y| {
                let mut row = [0; 4];
                for (x, r) in row.iter_mut().enumerate() {
                    let t = y as f32 / height as f32;
                    // Quantise, letting the dither pick between neighbouring bands.
                    let t = ((t * steps + bayer(x as i32, y) - 0.5).round() / steps).clamp(0.0, 1.0);
                    let k = stops.iter().rposition(|s| s.0 <= t).unwrap_or(0);
                    let (a, b) = (stops[k], stops[(k + 1).min(stops.len() - 1)]);
                    let f = if b.0 > a.0 { (t - a.0) / (b.0 - a.0) } else { 0.0 };
                    *r = mix(a.1, b.1, f);
                }
                row
            })
            .collect();
        Backdrop { stamp: super::next_stamp(), sky, sky_base: base, horizon, layers: Vec::new() }
    }

    pub fn row(&self, cam: V2, w: i32, h: i32, y: i32, time: f32, col: &mut [u32], ids: &mut [u16]) {
        let mid = v2(cam.x + w as f32 * 0.5, cam.y + h as f32 * 0.5);
        // The sky itself barely moves.
        let sy = y - h / 2 + ((mid.y - self.horizon) * 0.06) as i32 + self.sky_base;
        let sky = self.sky[sy.clamp(0, self.sky.len() as i32 - 1) as usize];
        for (x, c) in col.iter_mut().enumerate() {
            *c = sky[x & 3];
        }
        ids.fill(id::SKY);
        for l in &self.layers {
            let ly = y - h / 2 - l.below(self.horizon, mid.y);
            let row = if l.wall {
                ly.rem_euclid(l.h)
            } else if ly < 0 {
                continue;
            } else if ly >= l.h {
                if l.under != 0 {
                    col.fill(l.under);
                }
                continue;
            } else {
                ly
            };
            let src = &l.px[(row * l.w) as usize..((row + 1) * l.w) as usize];
            if let Some(across) = l.once {
                // Worlds are about six thousand pixels wide.
                let left = (w as f32 * across - (mid.x - 3000.0) * l.depth) as i32 - l.w / 2;
                for x in left.max(0)..(left + l.w).min(w) {
                    let p = src[(x - left) as usize];
                    if p != 0 {
                        col[x as usize] = p;
                    }
                }
                continue;
            }
            let mut sx = ((mid.x * l.depth + time * l.drift).floor() as i32 - w / 2).rem_euclid(l.w);
            for (c, i) in col.iter_mut().zip(ids.iter_mut()) {
                let p = src[sx as usize];
                if p != 0 {
                    *c = p;
                    if l.wall {
                        *i = id::WALL;
                    }
                }
                sx += 1;
                if sx == l.w {
                    sx = 0;
                }
            }
        }
    }
}

/// A paintable strip that wraps left to right.
pub struct Strip {
    pub w: i32,
    pub h: i32,
    pub px: Vec<u32>,
}

impl Strip {
    pub fn new(w: i32, h: i32) -> Strip {
        Strip { w, h, px: vec![0; (w * h) as usize] }
    }
    #[inline]
    pub fn set(&mut self, x: i32, y: i32, c: u32) {
        if y >= 0 && y < self.h {
            self.px[(y * self.w + x.rem_euclid(self.w)) as usize] = c.max(1);
        }
    }
    pub fn get(&self, x: i32, y: i32) -> u32 {
        if y >= 0 && y < self.h {
            self.px[(y * self.w + x.rem_euclid(self.w)) as usize]
        } else {
            0
        }
    }
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        for j in y..y + h {
            for i in x..x + w {
                self.set(i, j, c);
            }
        }
    }
    pub fn disc(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, f: impl Fn(f32, f32, i32, i32) -> u32) {
        for y in (cy - ry).floor() as i32..=(cy + ry).ceil() as i32 {
            for x in (cx - rx).floor() as i32..=(cx + rx).ceil() as i32 {
                let (u, v) = ((x as f32 + 0.5 - cx) / rx, (y as f32 + 0.5 - cy) / ry);
                if u * u + v * v <= 1.0 {
                    let c = f(u, v, x, y);
                    if c != 0 {
                        self.set(x, y, c);
                    }
                }
            }
        }
    }
    pub fn line(&mut self, a: V2, b: V2, wide: i32, c: u32) {
        let d = b - a;
        let n = d.x.abs().max(d.y.abs()).ceil().max(1.0);
        for k in 0..=n as i32 {
            let p = a + d * (k as f32 / n);
            for j in 0..wide {
                for i in 0..wide {
                    self.set(p.x as i32 + i - wide / 2, p.y as i32 + j - wide / 2, c);
                }
            }
        }
    }
    /// A ridge line that meets itself at the seam. Returns the height of each column.
    pub fn hills(&mut self, base: f32, waves: &[(f32, f32, f32)], shade: impl Fn(i32, i32, i32) -> u32) -> Vec<i32> {
        let tops: Vec<i32> = (0..self.w)
            .map(|x| {
                let t = x as f32 / self.w as f32 * std::f32::consts::TAU;
                (base + waves.iter().map(|&(k, a, p)| (t * k + p).sin() * a).sum::<f32>()) as i32
            })
            .collect();
        for x in 0..self.w {
            for y in tops[x as usize].max(0)..self.h {
                self.set(x, y, shade(x, y, y - tops[x as usize]));
            }
        }
        tops
    }
    /// A bare tree, grown by splitting branches.
    pub fn tree(&mut self, at: V2, len: f32, ang: f32, wide: f32, rng: &mut Rng, c: u32) {
        let tip = at + V2::from_ang(ang) * len;
        self.line(at, tip, (wide.round() as i32).max(1), c);
        if len < 4.0 {
            return;
        }
        let forks = if len > 14.0 { 3 } else { 2 };
        for i in 0..forks {
            let spread = (i as f32 - (forks - 1) as f32 * 0.5) * 0.75 + rng.sf() * 0.35;
            self.tree(tip, len * rng.range(0.58, 0.78), ang + spread, wide * 0.62, rng, c);
        }
    }
    pub fn pine(&mut self, x: i32, foot: i32, h: i32, c: u32, hi: u32) {
        for y in 0..h {
            let t = y as f32 / h as f32;
            let saw = (t * 6.0).fract();
            let half = ((0.12 + t * 0.26) * h as f32 * (0.55 + saw * 0.45)) as i32;
            for i in -half..=half {
                self.set(x + i, foot - h + y, if i < -half / 3 && saw < 0.5 { hi } else { c });
            }
        }
        self.rect(x - 1, foot, 2, 4, c);
    }
    pub fn stamp(&mut self, s: &Sprite, x: i32, y: i32) {
        for j in 0..s.h {
            for i in 0..s.w {
                let c = s.get(i, j);
                if c != 0 {
                    self.set(x + i, y + j, c);
                }
            }
        }
    }
    pub fn layer(self, depth: f32, top: i32, under: u32) -> Layer {
        Layer { w: self.w, h: self.h, px: self.px, depth, rise: None, top, under, drift: 0.0, wall: false, once: None }
    }
}
