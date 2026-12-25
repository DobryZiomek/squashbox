//! More to look at: what grows, rocks and crystals, and the odds and ends of farms, harbours,
//! mountains and fairs.

use super::decor::*;
use crate::gfx::pix::pal::*;
use crate::gfx::pix::*;
use crate::math::*;

pub const AUTUMN: Ramp = [0x5a2418, 0x8e3c1e, 0xc4642a, 0xe89440, 0xf8c870];
pub const BLOSSOM: Ramp = [0x6a3a5a, 0x9c5a7c, 0xd088a0, 0xf0b4c0, 0xfce0e0];
pub const RUST: Ramp = [0x4a2018, 0x743420, 0xa0502c, 0xc4744a, 0xe0a078];
pub const REDROCK: Ramp = [0x5c2430, 0x8e3c34, 0xc06340, 0xe0905a, 0xf4c088];
pub const COLDROCK: Ramp = [0x232a44, 0x37415f, 0x505c7e, 0x74809f, 0xa3adc6];
pub const DARKROCK: Ramp = [0x14121f, 0x211d30, 0x322c44, 0x483f5c, 0x655a78];
pub const AQUA: Ramp = [0x1c4a7a, 0x2a7ab0, 0x42b4dc, 0x86e2f4, 0xe0fcff];
pub const VIOLET: Ramp = [0x4a2a86, 0x7440bc, 0xa468e4, 0xd0a0fa, 0xf6e6ff];
pub const MAGENTA: Ramp = [0x7a2068, 0xb03a90, 0xe060b4, 0xf89ad4, 0xffe4f6];

// ---- plants ------------------------------------------------------------------------------

/// A line that is `a` pixels thick at one end and `b` at the other.
fn limb(p: &mut Pix, from: V2, to: V2, a: f32, b: f32, r: &Ramp) {
    let n = (to - from).len().ceil().max(1.0) as i32;
    for i in 0..=n {
        let t = i as f32 / n as f32;
        let (q, w) = (from.lerp(to, t), lerp(a, b, t).max(1.0));
        let x0 = (q.x - w * 0.5).round() as i32;
        for x in 0..w.round() as i32 {
            let u = (x as f32 + 0.5) / w;
            let bark = noise2((x0 + x) as f32 * 0.7, q.y * 0.12, 1511);
            p.dot(x0 + x, q.y as i32, ramp(r, 0.66 - u * 0.44 + (bark - 0.5) * 0.36, x0 + x, q.y as i32));
        }
    }
}

#[derive(Default)]
struct Wood {
    /// From, to, and how thick.
    twigs: Vec<(V2, V2, f32)>,
    tips: Vec<V2>,
}

impl Wood {
    fn grow(&mut self, at: V2, len: f32, ang: f32, wide: f32, order: u32, rng: &mut Rng) {
        let to = at + v2(ang.sin(), -ang.cos()) * len;
        self.twigs.push((at, to, wide));
        if len < 13.0 || wide < 1.3 {
            self.tips.push(to);
            return;
        }
        let n = 2 + rng.chance(0.4) as usize;
        for k in 0..n {
            let side = k as f32 - (n - 1) as f32 * 0.5;
            self.grow(to, len * rng.range(0.62, 0.82), ang + side * rng.range(0.5, 0.9) + rng.sf() * 0.16, wide * 0.68, order + 1, rng);
        }
        if order > 1 {
            self.tips.push(to);
        }
    }

    /// A whole tree that just fits a picture, with `room` left for leaves.
    fn fit(w: i32, h: i32, room: f32, lean: f32, wide: f32, rng: &mut Rng) -> Wood {
        let mut t = Wood::default();
        t.grow(V2::ZERO, h as f32 * 0.31, lean, wide, 0, rng);
        let (side, up) = t.tips.iter().fold((1.0f32, 1.0f32), |a, p| (a.0.max(p.x.abs()), a.1.max(-p.y)));
        let foot = v2(w as f32 * 0.5, h as f32);
        let k = v2((foot.x - room) / side, (foot.y - room) / up);
        let at = |p: V2| foot + v2(p.x * k.x, p.y * k.y);
        t.twigs.iter_mut().for_each(|s| (s.0, s.1) = (at(s.0), at(s.1)));
        t.tips.iter_mut().for_each(|p| *p = at(*p));
        t
    }
}

/// Leaves around a point, bright towards the upper left.
fn leaves(p: &mut Pix, c: V2, r: f32, leaf: &Ramp, light: V2, seed: u32) {
    let n = r.ceil() as i32 + 2;
    for y in -n..=n {
        for x in -n..=n {
            let q = v2(x as f32, y as f32);
            let (px, py) = ((c.x + q.x) as i32, (c.y + q.y) as i32);
            let ragged = noise2(px as f32 * 0.42, py as f32 * 0.42, seed) * 0.5;
            let d = q.len() / r;
            if d < 0.72 + ragged {
                let g = noise2(px as f32 * 0.3, py as f32 * 0.36, seed.wrapping_add(3));
                let t = 0.44 - (c + q - light).dot(v2(0.55, 0.83)) * 0.0052 - (q.y / r) * 0.16 + (g - 0.5) * 0.62;
                p.dot(px, py, ramp(leaf, t.clamp(0.02, 0.98), px, py));
            }
        }
    }
}

pub fn tree(w: i32, h: i32, leaf: &Ramp, seed: u64) -> Sprite {
    let mut p = pix(w, h);
    let mut rng = Rng::new(seed);
    let foot = v2(w as f32 * 0.5, h as f32);
    let wide = (h as f32 * 0.062).clamp(4.0, 15.0);
    // A few roots first.
    for s in [-1.0, 1.0, -0.4] {
        limb(&mut p, foot - v2(0.0, wide * 1.4), foot + v2(s * wide * 1.6, 0.0), wide * 0.6, 1.5, &BROWN);
    }
    let r = (h as f32 * 0.1).clamp(8.0, 24.0);
    let lean = rng.sf() * 0.08;
    let mut wood = Wood::fit(w, h, r * 1.36, lean, wide, &mut rng);
    for s in &wood.twigs {
        limb(&mut p, s.0, s.1, s.2, s.2 * 0.7, &BROWN);
    }
    let mid = wood.tips.iter().fold(V2::ZERO, |a, &t| a + t) * (1.0 / wood.tips.len().max(1) as f32);
    wood.tips.sort_by(|a, b| b.y.total_cmp(&a.y));
    for (i, t) in wood.tips.iter().enumerate() {
        leaves(&mut p, *t, r * rng.range(0.75, 1.2), leaf, mid, (seed as u32).wrapping_mul(7).wrapping_add(i as u32 % 5));
    }
    p.done()
}

pub fn dead_tree(w: i32, h: i32, seed: u64) -> Sprite {
    let mut p = pix(w, h);
    let mut rng = Rng::new(seed);
    let lean = rng.sf() * 0.12;
    for s in &Wood::fit(w, h, 2.0, lean, (h as f32 * 0.07).clamp(4.0, 13.0), &mut rng).twigs {
        limb(&mut p, s.0, s.1, s.2, s.2 * 0.7, &[0x2a2228, 0x43363a, 0x64534e, 0x8a7668, 0xb09c88]);
    }
    p.done()
}

pub fn pine(h: i32, snow: bool, seed: i32) -> Sprite {
    let w = h * 9 / 16;
    let mut p = pix(w, h);
    let c = w as f32 / 2.0;
    p.tube(w / 2 - 3, h - h / 8, 6, h / 8, &BROWN, false);
    let rows = (h / 17).max(4);
    for i in (0..rows).rev() {
        let t = (i + 1) as f32 / rows as f32;
        let (y0, y1) = ((h as f32 * 0.93 * (i as f32 / rows as f32) - 4.0).max(0.0), h as f32 * 0.93 * t + 3.0);
        for y in y0 as i32..y1 as i32 {
            let u = (y as f32 - y0) / (y1 - y0);
            let half = c * (0.16 + 0.84 * t) * (0.18 + 0.82 * u);
            for x in (c - half) as i32..=(c + half) as i32 {
                let jag = hash2(x / 2, i, seed as u32) * 5.0;
                if y as f32 > y1 - jag {
                    continue;
                }
                let v = (x as f32 - c) / half.max(1.0);
                let k = 0.52 - v * 0.2 - u * 0.3 + (hash2(x, y, 1523) - 0.5) * 0.24;
                let snowy = snow && u < 0.5 - v * 0.14 + (hash2(x / 3, i, 1531) - 0.5) * 0.34 && v.abs() > 0.06;
                p.dot(x, y, if snowy { ramp(&[0x7f9cc4, 0xa3bddb, 0xc6dbee, 0xe2effa, 0xfafdff], 0.86 - v * 0.3 - u * 0.4, x, y) } else { ramp(&PINE, k, x, y) });
            }
        }
    }
    p.done()
}

pub fn bush(w: i32, h: i32, leaf: &Ramp, seed: i32) -> Sprite {
    let mut p = pix(w, h);
    let mid = v2(w as f32 * 0.5, h as f32 * 0.6);
    for i in 0..7 {
        let x = w as f32 * (0.16 + 0.68 * hash2(i, seed, 1543));
        let r = h as f32 * (0.26 + 0.16 * hash2(i, seed, 1549));
        let y = h as f32 - r * (0.8 + 0.9 * hash2(i, seed, 1553));
        leaves(&mut p, v2(x, y.max(r * 0.9)), r, leaf, mid, seed as u32 + i as u32 % 3);
    }
    p.done()
}

/// Blades of something, some of them with a flower on top.
pub fn tufts(w: i32, h: i32, r: &Ramp, bloom: &[u32], seed: i32) -> Sprite {
    let mut p = pix(w, h);
    let mut x = 1;
    let mut i = 0;
    while x < w - 1 {
        let (a, b) = (hash2(i, seed, 1559), hash2(i, seed, 1567));
        i += 1;
        let l = (h as f32 * (0.35 + 0.6 * a)) as i32;
        let lean = ((b - 0.5) * h as f32 * 0.5) as i32;
        let top = (x + lean, h - l);
        p.line(x, h, x + lean / 3, h - l / 2, r[1 + (i as usize) % 2]).line(x + lean / 3, h - l / 2, top.0, top.1, r[2 + (i as usize) % 2]);
        if !bloom.is_empty() && a > 0.55 {
            let c = bloom[(b * bloom.len() as f32) as usize % bloom.len()];
            p.rect(top.0 - 1, top.1, 3, 1, c).rect(top.0, top.1 - 1, 1, 3, c).dot(top.0, top.1, GLOW);
        }
        x += 1 + (b * 3.0) as i32;
    }
    p.done()
}

pub fn reeds(w: i32, h: i32, seed: i32) -> Sprite {
    let mut p = pix(w, h);
    for i in 0..w / 4 {
        let (a, b) = (hash2(i, seed, 1571), hash2(i, seed, 1579));
        let x = i * 4 + (b * 3.0) as i32;
        let l = (h as f32 * (0.5 + 0.48 * a)) as i32;
        let lean = ((b - 0.4) * 12.0) as i32;
        p.line(x, h, x + lean, h - l, GREEN[1 + (i as usize % 3)]);
        if a > 0.5 {
            p.rect(x + lean - 1, h - l, 3, 9, BROWN[2]).rect(x + lean - 1, h - l, 1, 9, BROWN[4]);
        }
    }
    p.done()
}

pub fn fern(w: i32, leaf: &Ramp, seed: i32) -> Sprite {
    let h = w * 2 / 3;
    let mut p = pix(w, h);
    let foot = v2(w as f32 / 2.0, h as f32);
    for i in 0..7 {
        let a = -1.25 + i as f32 * 0.42 + (hash2(i, seed, 1583) - 0.5) * 0.2;
        let l = w as f32 * (0.42 + 0.14 * hash2(i, seed, 1597));
        let mut q = foot;
        for k in 0..14 {
            let t = k as f32 / 14.0;
            let dir = v2((a * (1.0 + t * 0.7)).sin(), -(a * (1.0 + t * 0.7)).cos() + t * t * 0.9).norm();
            let to = q + dir * (l / 14.0);
            p.line(q.x as i32, q.y as i32, to.x as i32, to.y as i32, leaf[1]);
            let s = dir.perp() * ((1.0 - t) * 5.5 + 1.0);
            for (s, c) in [(s, leaf[2]), (s * -1.0, leaf[3])] {
                let e = q + s + dir * 2.0;
                p.line(q.x as i32, q.y as i32, e.x as i32, e.y as i32, c);
            }
            q = to;
        }
    }
    p.done()
}

pub fn cactus(h: i32, seed: i32) -> Sprite {
    let w = h * 3 / 4;
    let mut p = pix(w, h);
    let d = (h / 7).max(6);
    let body = |p: &mut Pix, x: i32, y0: i32, y1: i32, d: i32| {
        for y in y0..y1 {
            let cap = d as f32 / 2.0;
            let k = ((cap - (y - y0) as f32).max(0.0) / cap).powi(2);
            let half = cap * (1.0 - k).max(0.0).sqrt();
            for i in 0..d {
                let u = i as f32 + 0.5 - cap;
                if u.abs() <= half {
                    p.dot(x + i, y, ramp(&PINE, 0.72 - u / d as f32 * 0.7 - if i % 3 == 0 { 0.2 } else { 0.0 }, x + i, y));
                    if i % 3 == 0 && y % 5 == 0 {
                        p.dot(x + i, y, STRAW[4]);
                    }
                }
            }
        }
    };
    body(&mut p, w / 2 - d / 2, 0, h, d);
    for (side, k) in [(-1, 0.52 + 0.1 * hash2(1, seed, 1601)), (1, 0.4 + 0.12 * hash2(2, seed, 1601))] {
        let (y, s) = ((h as f32 * k) as i32, d * 3 / 4);
        let x = if side < 0 { w / 2 - d / 2 - d } else { w / 2 + d / 2 };
        p.tube(x, y, d, s, &PINE, true);
        let ax = if side < 0 { x - s / 2 } else { x + d - s / 2 };
        body(&mut p, ax, y - h / 5 - (hash2(side, seed, 1607) * h as f32 * 0.1) as i32, y + s, s);
    }
    if seed & 1 == 0 {
        p.rect(w / 2 - 2, 0, 5, 2, MELON[3]).rect(w / 2 - 1, 0, 3, 1, GLOW);
    }
    p.done()
}

/// Hangs down from its top edge.
pub fn vine(h: i32, leaf: &Ramp, seed: i32) -> Sprite {
    let mut p = pix(18, h);
    let x = |y: i32| 9.0 + (y as f32 * 0.07 + seed as f32).sin() * 3.6 * (y as f32 / h as f32 + 0.2);
    for y in 0..h {
        p.dot(x(y) as i32, y, leaf[1]);
        if (y + seed).rem_euclid(6) == 0 {
            let side = if (y / 6) % 2 == 0 { 1.0 } else { -1.0 };
            let c = leaf[2 + (hash2(y, seed, 1609) * 1.99) as usize];
            p.disc(x(y) + side * 3.4, y as f32 + 1.5, 2.6, 1.8, c).dot((x(y) + side * 3.0) as i32, y, leaf[4]);
        }
    }
    p.done()
}

pub fn mushroom(h: i32, cap: &Ramp, glow: u32) -> Sprite {
    let w = h * 5 / 4 + 2;
    let mut p = pix(w, h);
    let c = w as f32 / 2.0;
    p.poly_shade(&[(c - h as f32 * 0.1, h as f32 * 0.4), (c + h as f32 * 0.1, h as f32 * 0.4), (c + h as f32 * 0.15, h as f32), (c - h as f32 * 0.15, h as f32)], |x, y| ramp(&PAPER, 0.86 - (x as f32 - c) * 0.05 - y as f32 / h as f32 * 0.3, x, y));
    for y in 0..h * 11 / 20 {
        for x in 0..w {
            let (u, v) = ((x as f32 + 0.5 - c) / c, 1.0 - (y as f32 + 0.5) / (h as f32 * 0.55));
            if u * u + v * v < 1.0 && y as f32 + 1.0 < h as f32 * 0.55 - (1.0 - u * u) * 2.0 + 2.0 {
                let spot = noise2(x as f32 * 0.34, y as f32 * 0.42, h as u32) > 0.72;
                let c = if spot { WHITE } else { ramp(cap, 0.42 + v * 0.42 - u * 0.24, x, y) };
                p.dot(x, y, lit(c, glow));
            }
        }
    }
    p.done()
}

// ---- stone -------------------------------------------------------------------------------

pub fn rock(w: i32, h: i32, r: &Ramp, seed: i32) -> Sprite {
    let mut p = pix(w, h);
    for x in 0..w {
        let u = (x as f32 + 0.5) / w as f32 * 2.0 - 1.0;
        let lump = noise2(x as f32 * 0.09, seed as f32 * 3.7, 1613) * 0.34 + noise2(x as f32 * 0.3, seed as f32, 1619) * 0.1;
        let top = h as f32 * (1.0 - (1.0 - u.abs().powi(3)).max(0.0) * (0.66 + lump));
        for y in top as i32..h {
            let d = y as f32 - top;
            let facet = noise2(x as f32 * 0.11, y as f32 * 0.14 + seed as f32, 1621);
            let t = 0.52 - u * 0.2 - d / h as f32 * 0.42 + (facet - 0.5) * 0.4 + if d < 2.0 { 0.24 } else { 0.0 };
            p.dot(x, y, ramp(r, t, x, y));
        }
    }
    p.done()
}

/// Prisms that shine by themselves.
pub fn crystals(w: i32, h: i32, r: &Ramp, seed: i32, down: bool) -> Sprite {
    let mut p = pix(w, h);
    let n = 5 + (w / 18).min(5);
    let mut all: Vec<(f32, f32, f32, f32)> = (0..n)
        .map(|i| {
            let k = (i as f32 + 0.5) / n as f32 * 2.0 - 1.0;
            let l = (1.0 - k * k * 0.62) * (0.62 + 0.38 * hash2(i, seed, 1627));
            (w as f32 * (0.5 + k * 0.3), k * 0.62 + (hash2(i, seed, 1637) - 0.5) * 0.24, h as f32 * l, (w as f32 * (0.055 + 0.05 * hash2(i, seed, 1657))).max(3.0))
        })
        .collect();
    // The long ones stand at the back.
    all.sort_by(|a, b| b.2.total_cmp(&a.2));
    for (x, a, l, half) in all {
        let (up, side) = (v2(a.sin(), -a.cos()), v2(a.cos(), a.sin()));
        let foot = v2(x, h as f32 + 2.0);
        let l = l.min((h as f32 - 1.0) / a.cos().max(0.5));
        let (s, t) = (foot + up * (l - half * 1.6), foot + up * l);
        let tone = 0.3 + 0.2 * (0.5 - a * 0.6);
        let f = |t: f32, glow: u32| move |x: i32, y: i32| lit(ramp(r, t + (noise2(x as f32 * 0.2, y as f32 * 0.2, 1663) - 0.5) * 0.12, x, y), glow);
        let q = |v: V2| (v.x, v.y);
        p.poly_shade(&[q(foot - side * half), q(s - side * half), q(t), q(s - side * half * 0.1), q(foot - side * half * 0.1)], f(tone + 0.34, 150));
        p.poly_shade(&[q(foot - side * half * 0.1), q(s - side * half * 0.1), q(t), q(s + side * half), q(foot + side * half)], f(tone, 120));
        let (a, b) = (s - side * half * 0.1, foot - side * half * 0.1);
        p.line(a.x as i32, a.y as i32, b.x as i32, b.y as i32, lit(r[4], 170)).line(t.x as i32, t.y as i32, a.x as i32, a.y as i32, lit(r[4], 200));
    }
    let s = p.done();
    if down { upside_down(&s) } else { s }
}

pub fn upside_down(s: &Sprite) -> Sprite {
    let mut o = Sprite::new(s.w, s.h);
    for y in 0..s.h {
        for x in 0..s.w {
            let c = s.get(x, y);
            if c != 0 {
                o.put(x, s.h - 1 - y, c, s.mat_at(x, y));
            }
        }
    }
    o
}

/// Grows from the floor of a cave, or from its ceiling.
pub fn spike(w: i32, h: i32, r: &Ramp, seed: i32, down: bool) -> Sprite {
    let mut p = pix(w, h);
    for y in 0..h {
        let t = (y as f32 + 1.0) / h as f32;
        let ring = (y as f32 * 0.33 + noise2(0.0, y as f32 * 0.1, seed as u32) * 5.0).sin() * 0.05;
        let half = w as f32 * 0.5 * (t.powf(1.5) * 0.86 + 0.1 * t + ring * t).max(0.02);
        let c = w as f32 * 0.5 + (noise2(3.0, y as f32 * 0.05, seed as u32 + 1) - 0.5) * 4.0 * (1.0 - t);
        for x in (c - half) as i32..=(c + half) as i32 {
            let u = (x as f32 + 0.5 - c) / half.max(0.6);
            p.dot(x, y, ramp(r, 0.52 - u * 0.3 + ring * 2.4 - t * 0.12, x, y));
        }
    }
    let s = p.done();
    if down { upside_down(&s) } else { s }
}

pub fn icicles(w: i32, h: i32, seed: i32) -> Sprite {
    let mut p = pix(w, h);
    let mut x = 0;
    let mut i = 0;
    while x < w - 4 {
        let (a, b) = (hash2(i, seed, 1667), hash2(i, seed, 1669));
        i += 1;
        let (wide, l) = (3 + (b * 4.0) as i32, (h as f32 * (0.25 + 0.75 * a * a)) as i32);
        for y in 0..l {
            let half = wide as f32 * 0.5 * (1.0 - y as f32 / l as f32);
            for k in 0..wide {
                let u = k as f32 + 0.5 - wide as f32 * 0.5;
                if u.abs() <= half.max(0.5) {
                    p.dot(x + k, y, ramp(&ICE, 0.72 - u * 0.16, x + k, y));
                }
            }
        }
        x += wide + (b * 3.0) as i32;
    }
    p.done()
}

/// What is left of somebody big: a hollow gourd, half buried.
pub fn husk() -> Sprite {
    let mut p = pix(74, 44);
    p.ball(37.0, 34.0, 36.0, 32.0, &PAPER);
    for k in [-22, -9, 9, 22] {
        for y in 6..44 {
            let x = 37.0 + k as f32 * (1.0 - ((y as f32 - 34.0) / 34.0).powi(2)).max(0.0).sqrt() * 1.3;
            p.dot(x as i32, y, PAPER[1]);
        }
    }
    p.poly(&[(16.0, 24.0), (28.0, 18.0), (30.0, 30.0)], BROWN[0]).poly(&[(46.0, 18.0), (58.0, 24.0), (44.0, 30.0)], BROWN[0]).poly(&[(37.0, 28.0), (41.0, 34.0), (33.0, 34.0)], BROWN[0]).rect(35, 0, 5, 5, BROWN[2]);
    p.rect(14, 38, 46, 6, BROWN[0]);
    for x in [18, 28, 41, 52] {
        p.rect(x, 38, 5, 4, PAPER[2]);
    }
    p.done()
}

// ---- farm --------------------------------------------------------------------------------

pub fn fence(w: i32, r: &Ramp) -> Sprite {
    let mut p = pix(w, 38);
    for (y, seed) in [(10, 1), (23, 2)] {
        for x in 0..w {
            let sag = ((x % 60) as f32 / 60.0 * std::f32::consts::PI).sin() * 1.6;
            p.rect(x, y + sag as i32, 1, 5, r[2]).dot(x, y + sag as i32, r[4]).dot(x, y + 4 + sag as i32, r[1]);
            if hash2(x / 5, seed, 1693) < 0.2 {
                p.dot(x, y + 2 + sag as i32, r[1]);
            }
        }
    }
    for x in (2..w).step_by(60) {
        p.tube(x, 2, 7, 36, r, false).rect(x, 1, 7, 2, r[4]);
    }
    p.done()
}

/// White pickets in front of a garden.
pub fn pickets(w: i32) -> Sprite {
    let mut p = pix(w, 30);
    p.rect(0, 10, w, 3, WHITEWASH[2]).rect(0, 21, w, 3, WHITEWASH[2]);
    for x in (1..w - 5).step_by(8) {
        p.rect(x, 3, 5, 27, WHITEWASH[3]).rect(x, 3, 1, 27, WHITEWASH[4]).rect(x + 4, 3, 1, 27, WHITEWASH[1]).rect(x + 1, 1, 3, 2, WHITEWASH[3]).dot(x + 2, 0, WHITEWASH[4]);
    }
    p.done()
}

pub fn scarecrow() -> Sprite {
    let mut p = pix(74, 96);
    p.rect(35, 20, 4, 76, WOOD[1]).rect(35, 20, 1, 76, WOOD[3]).rect(4, 38, 66, 4, WOOD[1]).rect(4, 38, 66, 1, WOOD[3]);
    p.poly_shade(&[(12.0, 34.0), (62.0, 34.0), (64.0, 46.0), (50.0, 46.0), (52.0, 74.0), (22.0, 74.0), (24.0, 46.0), (10.0, 46.0)], |x, y| ramp(&PLUM, 0.62 - (x - 12) as f32 * 0.006 + if (x / 5 + y / 5) % 2 == 0 { 0.1 } else { -0.06 }, x, y));
    for i in 0..9 {
        let y = 36 + (hash2(i, 0, 1697) * 9.0) as i32;
        p.line(10, y, 2, y + 3 - i % 6, STRAW[3]).line(64, y, 72, y + 3 - i % 6, STRAW[3]).line(24 + i * 3, 73, 23 + i * 3, 80, STRAW[2 + i as usize % 2]);
    }
    p.ball(37.0, 24.0, 12.0, 10.0, &TAN).dot(32, 23, INK).dot(33, 23, INK).dot(41, 23, INK).dot(42, 23, INK).line(32, 28, 42, 28, INK).dot(34, 29, INK).dot(37, 29, INK).dot(40, 29, INK);
    p.rect(20, 14, 34, 3, BROWN[2]).rect(20, 14, 34, 1, BROWN[4]).poly_shade(&[(26.0, 14.0), (30.0, 2.0), (43.0, 1.0), (48.0, 14.0)], |x, y| ramp(&BROWN, 0.72 - (x - 26) as f32 * 0.02, x, y)).rect(27, 11, 21, 3, CRIMSON[2]);
    p.done()
}

pub fn well() -> Sprite {
    let mut p = pix(66, 78);
    for y in 48..78 {
        for x in 4..62 {
            p.dot(x, y, ramp(&STONE, 0.4 + hash2((x + (y / 7) * 6) / 11, y / 7, 1699) * 0.36 - if y % 7 == 0 || (x + (y / 7) * 6) % 11 == 0 { 0.24 } else { 0.0 }, x, y));
        }
    }
    p.rect(2, 46, 62, 4, STONE[3]).rect(2, 46, 62, 1, STONE[4]).rect(9, 14, 4, 33, WOOD[2]).rect(53, 14, 4, 33, WOOD[2]).rect(9, 14, 1, 33, WOOD[4]).tube(12, 22, 42, 5, &WOOD, true).rect(57, 22, 6, 2, IRON[3]).rect(61, 22, 2, 7, IRON[3]).rect(32, 27, 1, 14, CLOTH[3]).rect(28, 38, 9, 8, WOOD[2]).rect(28, 38, 9, 1, WOOD[4]);
    p.poly_shade(&[(33.0, 0.0), (66.0, 16.0), (0.0, 16.0)], |x, y| ramp(&BRICK, 0.7 - x as f32 * 0.005 - if y % 4 == 0 { 0.2 } else { 0.0 }, x, y));
    p.done()
}

pub fn silo(w: i32, h: i32) -> Sprite {
    let mut p = pix(w, h);
    let c = w as f32 / 2.0;
    for y in 0..h {
        for x in 0..w {
            let u = (x as f32 + 0.5 - c) / c;
            let dome = c * (1.0 - (1.0 - u * u).sqrt());
            if (y as f32) < dome {
                continue;
            }
            let roof = (y as f32) < c;
            let mut t = 0.72 - (u + 0.36).powi(2) * 0.4;
            if roof {
                t -= if (x * 7 / w) % 2 == 0 { 0.1 } else { 0.0 };
            } else if (y - c as i32) % 22 < 2 {
                t -= 0.24;
            } else if x % 9 == 0 {
                t -= 0.1;
            }
            p.dot(x, y, ramp(if roof { &STEEL } else { &CLOTH }, t, x, y));
        }
    }
    p.rect(w / 2 - 5, h * 2 / 5, 10, 14, WOOD[1]).rect(w / 2 - 5, h * 2 / 5, 10, 1, WOOD[3]);
    for y in (c as i32 + 4..h).step_by(6) {
        p.rect(w - 14, y, 8, 1, IRON[2]);
    }
    p.rect(w - 14, c as i32, 1, h, IRON[2]).rect(w - 7, c as i32, 1, h, IRON[2]);
    p.done()
}

/// Tools on hooks.
pub fn tool_wall(w: i32, seed: i32) -> Sprite {
    let mut p = pix(w, 50);
    p.rect(0, 3, w, 4, WOOD[1]).rect(0, 3, w, 1, WOOD[3]);
    let (mut x, mut i) = (5, seed);
    while x < w - 12 {
        p.dot(x + 4, 2, IRON[4]);
        match i.rem_euclid(5) {
            0 => p.rect(x + 3, 7, 2, 28, WOOD[3]).rect(x, 34, 8, 12, STEEL[2]).rect(x, 34, 8, 1, STEEL[4]),
            1 => p.rect(x + 3, 7, 2, 30, WOOD[3]).rect(x, 37, 9, 1, IRON[3]).rect(x, 37, 1, 9, IRON[3]).rect(x + 4, 37, 1, 9, IRON[3]).rect(x + 8, 37, 1, 9, IRON[3]),
            2 => p.rect(x + 3, 14, 3, 22, WOOD[3]).rect(x - 1, 8, 11, 6, IRON[2]).rect(x - 1, 8, 11, 1, IRON[4]),
            3 => p.disc(x as f32 + 5.0, 18.0, 8.0, 10.0, TAN[1]).disc(x as f32 + 5.0, 18.0, 5.0, 7.0, WOOD[0]),
            _ => p.poly(&[(x as f32, 12.0), (x as f32 + 10.0, 9.0), (x as f32 + 9.0, 14.0), (x as f32 + 1.0, 34.0)], STEEL[3]).rect(x + 1, 8, 7, 6, WOOD[2]),
        };
        x += 19;
        i += 1;
    }
    p.done()
}

/// Shelves full of jars.
pub fn preserves(w: i32, h: i32, seed: i32) -> Sprite {
    let mut p = pix(w, h);
    let rows = (h / 22).max(1);
    p.rect(0, 0, 3, h, WOOD[1]).rect(w - 3, 0, 3, h, WOOD[1]).rect(0, 0, 1, h, WOOD[3]);
    for j in 0..rows {
        let y = (j + 1) * h / rows - 3;
        p.rect(0, y, w, 3, WOOD[2]).rect(0, y, w, 1, WOOD[4]);
        let mut x = 5;
        let mut i = 0;
        while x < w - 11 {
            let (a, b) = (hash2(i, seed * 7 + j, 1709), hash2(i, seed * 7 + j, 1721));
            i += 1;
            if a > 0.88 {
                x += 7;
                continue;
            }
            let r = [&ORANGE, &CRIMSON, &GREEN, &STRAW, &PLUM][(b * 4.99) as usize];
            let t = 9 + (a * 5.0) as i32;
            p.rect(x, y - t, 8, t, r[2]).rect(x, y - t, 1, t, r[4]).rect(x + 7, y - t, 1, t, r[1]).rect(x + 2, y - t + 3, 4, 4, PAPER[4]).rect(x + 1, y - t - 2, 6, 2, STEEL[3]);
            x += 9;
        }
    }
    p.done()
}

pub fn sacks() -> Sprite {
    let mut p = pix(62, 40);
    p.ball(16.0, 27.0, 15.0, 13.0, &TAN).ball(45.0, 27.0, 16.0, 13.0, &TAN).ball(31.0, 13.0, 15.0, 11.0, &TAN);
    for (x, y) in [(14, 14), (43, 14), (29, 2)] {
        p.rect(x, y, 5, 3, TAN[1]).rect(x - 1, y - 2, 7, 2, TAN[3]);
    }
    p.shades(27, 11, &BROWN, &[".222.", "22222", "22222", ".222."]);
    p.done()
}

pub fn hay_stack() -> Sprite {
    let mut p = pix(110, 74);
    for y in 0..74 {
        for x in 0..110 {
            let u = (x as f32 + 0.5) / 55.0 - 1.0;
            let top = 74.0 * (1.0 - (1.0 - u.abs().powf(2.4)).max(0.0).powf(0.7)) + hash2(x / 2, 0, 1723) * 4.0;
            if y as f32 >= top {
                let g = noise2(x as f32 * 0.5 + y as f32 * 0.3, y as f32 * 0.9, 1733);
                p.dot(x, y, ramp(&STRAW, 0.62 - u * 0.22 - (y as f32 - top) / 150.0 + (g - 0.5) * 0.5, x, y));
            }
        }
    }
    p.rect(54, 0, 3, 12, WOOD[2]);
    p.done()
}

/// Turns on a roof.
pub fn vane() -> Sprite {
    let mut p = pix(40, 34);
    p.shades(4, 0, &IRON, &[
        "...........11.......", "..........1111..1...", "..11.....11111.11...", ".1111...1111111111..", "11111..11111111111..", ".11111111111111111..", "..1111111111111111..", "...11111111111111...", "....111111111111....", "......11111111......", "........1..1........", "........1..1........",
    ]);
    p.rect(19, 12, 2, 22, IRON[2]).rect(4, 20, 32, 1, IRON[3]).poly(&[(36.0, 17.0), (40.0, 20.5), (36.0, 24.0)], IRON[3]).rect(2, 18, 4, 5, IRON[2]);
    p.done()
}

// ---- harbour -----------------------------------------------------------------------------

pub fn buoy(r: &Ramp) -> Sprite {
    let mut p = pix(30, 48);
    p.rect(14, 0, 2, 12, IRON[2]).rect(12, 0, 6, 5, lit(0xff6a4a, 240)).line(15, 10, 6, 30, IRON[3]).line(15, 10, 24, 30, IRON[3]).rect(9, 20, 13, 2, IRON[2]).ball(15.0, 36.0, 15.0, 11.0, r).rect(1, 34, 28, 4, WHITE);
    p.done()
}

pub fn lifebuoy() -> Sprite {
    let mut p = pix(26, 26);
    p.shade_disc(13.0, 13.0, 13.0, 13.0, |u, v, (x, y)| {
        if u.span(v) < 0.52 {
            return 0;
        }
        let a = (v2(u, v).ang() / 1.5708 + 0.25).rem_euclid(1.0);
        ramp(if a < 0.5 { &CRIMSON } else { &WHITEWASH }, 0.72 - (u + v) * 0.2, x, y)
    });
    p.done()
}

pub fn anchor() -> Sprite {
    let mut p = pix(40, 56);
    p.shade_disc(20.0, 6.0, 6.0, 6.0, |u, v, _| if u.span(v) > 0.5 { IRON[3] } else { 0 }).tube(17, 11, 6, 40, &IRON, false).rect(8, 16, 24, 4, IRON[2]).rect(8, 16, 24, 1, IRON[4]);
    for k in 0..34 {
        let a = 0.25 + k as f32 * 0.08;
        let q = v2(20.0, 32.0) + V2::from_ang(a) * 19.0;
        p.disc(q.x, q.y, 2.6, 2.6, IRON[2]).dot(q.x as i32, q.y as i32 - 1, IRON[4]);
    }
    p.poly(&[(0.0, 40.0), (3.0, 26.0), (9.0, 38.0)], IRON[2]).poly(&[(40.0, 40.0), (37.0, 26.0), (31.0, 38.0)], IRON[2]);
    p.done()
}

/// A net hung up to dry, with floats.
pub fn net(w: i32, h: i32) -> Sprite {
    let mut p = pix(w, h);
    for x in 0..w {
        let sag = ((x as f32 / w as f32) * std::f32::consts::PI).sin() * h as f32 * 0.22;
        let low = h as f32 * 0.66 + (x as f32 * 0.09).sin() * 5.0 + sag;
        for y in sag as i32..low.min(h as f32) as i32 {
            let v = y - sag as i32;
            if (x + v).rem_euclid(9) == 0 || (x - v).rem_euclid(9) == 0 {
                p.dot(x, y, TEAL[2]);
            }
        }
        if x % 22 < 5 {
            p.rect(x, sag as i32, 1, 4, ORANGE[3 - (x % 22 > 2) as usize]);
        } else {
            p.dot(x, sag as i32 + 1, TAN[3]);
        }
    }
    p.done()
}

pub fn gull(up: bool) -> Sprite {
    let mut p = pix(23, 11);
    if up {
        p.art(0, 0, &[('w', WHITE), ('g', 0xa8b0c0), ('k', 0x3a3a48), ('o', 0xf0a040)], &["k.....................k", ".gk.................kg.", "..ggw.............wgg..", "...ggww...........gg...", "....gwww..www....gg....", ".....wwwwwwwwwwwgg.....", ".......wwwwwwwwwoo.....", ".........wwwww.........", ".......................", "......................."]);
    } else {
        p.art(0, 2, &[('w', WHITE), ('g', 0xa8b0c0), ('k', 0x3a3a48), ('o', 0xf0a040)], &["..........www..........", "....wwwwwwwwwwwwoo.....", "..gggwwwwwwwwwwggg.....", ".gg.....wwww.....gg....", "gk.................gk..", "k...................k.."]);
    }
    p.done()
}

pub fn lighthouse(h: i32) -> Sprite {
    let w = h / 4;
    let mut p = pix(w, h);
    let c = w as f32 / 2.0;
    let head = h / 6;
    for y in head..h {
        let t = (y - head) as f32 / (h - head) as f32;
        let half = c * (0.56 + 0.4 * t);
        for x in (c - half) as i32..(c + half) as i32 {
            let u = (x as f32 + 0.5 - c) / half;
            let band = (t * 5.0) as i32 % 2 == 0;
            p.dot(x, y, ramp(if band { &WHITEWASH } else { &CRIMSON }, 0.78 - (u + 0.4).powi(2) * 0.42, x, y));
        }
    }
    let (cx, d) = (w / 2, w * 5 / 16);
    p.rect(cx - d - 6, head - 2, d * 2 + 12, 5, IRON[2]).rect(cx - d - 6, head - 2, d * 2 + 12, 1, IRON[4]);
    for x in (cx - d - 5..cx + d + 6).step_by(6) {
        p.rect(x, head - 12, 1, 10, IRON[3]);
    }
    p.rect(cx - d - 6, head - 12, d * 2 + 12, 1, IRON[3]);
    p.rect(cx - d, head - 26, d * 2, 24, lit(0xffe9a8, 255)).rect(cx - 1, head - 26, 2, 24, IRON[2]).rect(cx - d, head - 26, 1, 24, IRON[2]).rect(cx + d - 1, head - 26, 1, 24, IRON[2]);
    p.poly_shade(&[(cx as f32 - d as f32 - 4.0, head as f32 - 25.0), (cx as f32, 0.0), (cx as f32 + d as f32 + 4.0, head as f32 - 25.0)], |x, y| ramp(&CRIMSON, 0.7 - (x - cx) as f32 * 0.02, x, y));
    for k in 0..3 {
        p.rect(cx - 4, head + 30 + k * h / 4, 8, 12, IRON[1]).rect(cx - 3, head + 31 + k * h / 4, 6, 10, lit(0xffc860, 170));
    }
    p.done()
}

/// The arm of a harbour crane, from its left edge out.
pub fn crane(w: i32, h: i32, r: &Ramp) -> Sprite {
    let mut p = pix(w, h);
    let leg = w / 3;
    p.stamp(&truss(14, h - 40, r), leg - 40, 40).stamp(&truss(14, h - 40, r), leg + 26, 40);
    for y in (90..h - 30).step_by(90) {
        p.stamp(&truss(54, 10, r), leg - 27, y);
    }
    p.stamp(&truss(w, 16, r), 0, 30).line(leg, 2, 6, 30, IRON[3]).line(leg + 1, 2, w - 6, 30, IRON[3]).line(leg, 2, leg, 30, r[3]).line(leg + 1, 2, leg + 1, 30, r[1]);
    p.grad(leg - 12, 44, 40, 30, r, 0.8, 0.5, false).rect(leg - 12, 44, 40, 1, r[4]).rect(leg - 8, 50, 14, 14, NIGHT[3]).rect(leg + 9, 50, 14, 14, NIGHT[3]).line(leg - 7, 62, leg + 3, 51, NIGHT[4]);
    p.done()
}

/// Hook and cable, held at the top.
pub fn hook(l: i32) -> Sprite {
    let mut p = pix(20, l + 26);
    p.rect(8, 0, 1, l, IRON[3]).rect(11, 0, 1, l, IRON[3]).grad(4, l, 12, 9, &BRASS, 0.8, 0.4, false).rect(9, l + 9, 2, 5, IRON[3]);
    p.shade_disc(9.0, l as f32 + 18.0, 7.0, 7.0, |u, v, _| if u.span(v) > 0.56 && !(u < 0.0 && v < 0.2) { IRON[3] } else { 0 });
    p.done()
}

/// The white part of a ship: decks, windows and a funnel.
pub fn bridge(w: i32, h: i32, r: &Ramp) -> Sprite {
    let mut p = pix(w, h);
    let deck = 44;
    p.poly_shade(&[(w as f32 * 0.2, 6.0), (w as f32 * 0.42, 6.0), (w as f32 * 0.44, h as f32 * 0.5), (w as f32 * 0.16, h as f32 * 0.5)], |x, y| ramp(if (24..40).contains(&y) { &WHITEWASH } else { r }, 0.76 - (x as f32 / w as f32 - 0.2) * 1.6, x, y));
    p.rect(w / 5 - 2, 4, w * 11 / 50 + 4, 5, IRON[1]);
    let decks = ((h - 40) / deck).max(1);
    for i in 0..decks {
        let y = h - (i + 1) * deck;
        let (x0, x1) = (6 + i * 14, w - 6 - i * 26);
        p.grad(x0, y, x1 - x0, deck, &WHITEWASH, 0.86, 0.62, false).rect(x0 - 4, y - 2, x1 - x0 + 8, 4, WHITEWASH[4]).rect(x0 - 4, y + 2, x1 - x0 + 8, 1, WHITEWASH[1]);
        for (k, x) in (x0 + 10..x1 - 14).step_by(24).enumerate() {
            if i == decks - 1 {
                p.rect(x, y + 11, 19, 14, NIGHT[1]).rect(x + 1, y + 12, 17, 12, lit(0xffd890, 190)).line(x + 3, y + 22, x + 10, y + 13, lit(0xfff4d8, 220));
            } else {
                p.disc(x as f32 + 7.0, y as f32 + 20.0, 6.0, 6.0, BRASS[2]).disc(x as f32 + 7.0, y as f32 + 20.0, 4.5, 4.5, if (k * 7 + i as usize) % 3 == 0 { NIGHT[2] } else { lit(0xffd890, 190) });
            }
        }
        for x in (x0 - 3..x1 + 4).step_by(9) {
            p.rect(x, y - 12, 1, 10, WHITEWASH[2]);
        }
        p.rect(x0 - 3, y - 12, x1 - x0 + 6, 1, WHITEWASH[3]);
    }
    p.done()
}

// ---- mountains and canyons ---------------------------------------------------------------

/// Timber around a dark hole.
pub fn mine(w: i32, h: i32) -> Sprite {
    let mut p = pix(w, h);
    for y in 10..h {
        for x in 8..w - 8 {
            let d = ((x - w / 2).abs() as f32 / (w / 2) as f32).max(1.0 - (y - 10) as f32 / 26.0);
            p.dot(x, y, if d > 0.74 && bayer(x, y) < (d - 0.7) * 3.0 { 0x2a1a22 } else { 0x120c16 });
        }
    }
    for x in [2, w - 13] {
        p.tube(x, 8, 11, h - 8, &WOOD, false);
        for y in (16..h).step_by(23) {
            p.rect(x, y, 11, 1, WOOD[0]);
        }
    }
    p.tube(0, 0, w, 12, &WOOD, true).line(13, 26, 28, 12, WOOD[2]).line(14, 27, 29, 13, WOOD[1]).line(w - 14, 26, w - 29, 12, WOOD[2]).line(w - 15, 27, w - 30, 13, WOOD[1]);
    p.rect(w / 2 - 1, 12, 2, 7, IRON[2]).rect(w / 2 - 4, 19, 8, 9, IRON[2]).rect(w / 2 - 3, 20, 6, 6, lit(0xffd060, 255));
    p.done()
}

pub fn rails(w: i32) -> Sprite {
    let mut p = pix(w, 7);
    for x in (3..w).step_by(18) {
        p.rect(x, 4, 9, 3, WOOD[1]).rect(x, 4, 9, 1, WOOD[3]);
    }
    p.rect(0, 0, w, 3, STEEL[2]).rect(0, 0, w, 1, STEEL[4]);
    p.done()
}

/// A post with boards that point somewhere.
pub fn guidepost(words: &[&str]) -> Sprite {
    let boards: Vec<Sprite> = words.iter().map(|w| sign(w, &WOOD, CREAM, 1)).collect();
    let w = boards.iter().map(|b| b.w).max().unwrap_or(10) + 22;
    let h = words.len() as i32 * 18 + 40;
    let mut p = pix(w, h);
    p.tube(w / 2 - 3, 0, 6, h, &WOOD, false);
    for (i, b) in boards.iter().enumerate() {
        let (x, y) = (if i % 2 == 0 { w - b.w - 4 } else { 4 }, 5 + i as i32 * 18);
        p.stamp(b, x, y);
        for k in 0..b.h {
            let l = 4 - (k - b.h / 2).abs() / 2;
            if i % 2 == 0 {
                p.rect(x + b.w, y + k, l.max(0), 1, WOOD[2]);
            } else {
                p.rect(x - l.max(0), y + k, l.max(0), 1, WOOD[2]);
            }
        }
    }
    p.done()
}

pub fn snowman() -> Sprite {
    let snow: Ramp = [0x7f9cc4, 0xa3bddb, 0xc6dbee, 0xe2effa, 0xfafdff];
    let mut p = pix(46, 74);
    p.ball(23.0, 58.0, 19.0, 16.0, &snow).ball(23.0, 36.0, 14.0, 12.0, &snow).line(10, 34, 1, 24, BROWN[2]).line(36, 34, 45, 22, BROWN[2]).rect(22, 32, 2, 2, INK).rect(22, 38, 2, 2, INK);
    p.ball(23.0, 18.0, 11.0, 9.0, &ORANGE).rect(18, 15, 3, 4, INK).rect(26, 15, 3, 4, INK).rect(18, 22, 11, 2, INK).rect(21, 21, 2, 1, ORANGE[3]).rect(26, 21, 2, 1, ORANGE[3]).rect(22, 6, 3, 4, GREEN[2]);
    p.rect(12, 27, 22, 4, CRIMSON[2]).rect(12, 27, 22, 1, CRIMSON[4]).rect(28, 30, 5, 11, CRIMSON[2]).rect(28, 30, 1, 11, CRIMSON[4]);
    p.done()
}

/// Skis and poles against a wall.
pub fn skis() -> Sprite {
    let mut p = pix(30, 82);
    for (x, r) in [(6, &CRIMSON), (13, &CRIMSON)] {
        p.tube(x, 5, 5, 77, r, false).rect(x + 1, 1, 3, 4, r[3]).rect(x, 40, 5, 8, IRON[2]);
    }
    p.line(24, 6, 21, 80, STEEL[3]).line(27, 6, 28, 80, STEEL[3]).rect(18, 72, 7, 2, IRON[2]).rect(25, 72, 5, 2, IRON[2]);
    p.done()
}

// ---- the fair ----------------------------------------------------------------------------

/// The big wheel, without its cabins.
pub fn big_wheel(d: i32) -> Sprite {
    let mut p = pix(d, d);
    let c = d as f32 / 2.0;
    for y in 0..d {
        for x in 0..d {
            let q = v2(x as f32 + 0.5 - c, y as f32 + 0.5 - c);
            let l = q.len();
            let rim = (l > c - 6.0 && l < c - 3.0) || (l > c - 20.0 && l < c - 17.5);
            if rim {
                p.dot(x, y, if (l as i32) < d / 2 - 10 { CRIMSON[2] } else { CRIMSON[3] });
            }
        }
    }
    for k in 0..16 {
        let a = V2::from_ang(k as f32 * std::f32::consts::TAU / 16.0);
        let (from, to) = (v2(c, c), v2(c, c) + a * (c - 4.0));
        p.line(from.x as i32, from.y as i32, to.x as i32, to.y as i32, if k % 2 == 0 { WHITEWASH[3] } else { STEEL[2] });
        let b = V2::from_ang((k as f32 + 0.5) * std::f32::consts::TAU / 16.0);
        for (q, colour) in [(a, 0xffd860), (b, 0xff8a6a)] {
            for (r, size) in [(c - 4.0, 2), (c * 0.6, 2)] {
                let at = v2(c, c) + q * r;
                p.rect(at.x as i32 - 1, at.y as i32 - 1, size, size, lit(colour, 255));
            }
        }
    }
    p.disc(c, c, 11.0, 11.0, CRIMSON[2]).disc(c, c, 8.0, 8.0, BRASS[3]).disc(c, c, 3.0, 3.0, lit(0xfff0b0, 255));
    p.done()
}

pub fn cabin(r: &Ramp) -> Sprite {
    let mut p = pix(28, 34);
    p.rect(13, 0, 2, 6, IRON[3]).poly_shade(&[(14.0, 3.0), (27.0, 12.0), (1.0, 12.0)], |x, y| ramp(r, 0.86 - x as f32 * 0.014, x, y)).rect(3, 12, 1, 9, IRON[3]).rect(24, 12, 1, 9, IRON[3]).poly_shade(&[(1.0, 20.0), (27.0, 20.0), (23.0, 33.0), (5.0, 33.0)], |x, y| ramp(r, 0.76 - (x + y) as f32 * 0.01, x, y)).rect(1, 20, 26, 2, r[4]).rect(12, 11, 4, 2, lit(0xffe9a0, 255));
    p.done()
}

pub fn tent(w: i32, h: i32, r: &Ramp) -> Sprite {
    let mut p = pix(w, h);
    let c = w as f32 / 2.0;
    let eave = h as f32 * 0.52;
    for y in 14..h {
        let fy = y as f32;
        let half = if fy < eave { c * ((fy - 14.0) / (eave - 14.0)).powf(1.35) } else { c * 0.93 };
        for x in (c - half) as i32..(c + half) as i32 {
            let u = (x as f32 + 0.5 - c) / half.max(1.0);
            let band = ((u + 1.0) * 5.5) as i32 % 2 == 0;
            let mut t = 0.72 - u * 0.2 - if fy >= eave { 0.16 } else { 0.0 };
            if (fy - eave).abs() < 1.0 {
                t -= 0.3;
            }
            p.dot(x, y, ramp(if band { r } else { &WHITEWASH }, t, x, y));
        }
    }
    // Scallops, an opening and a flag.
    for x in 0..w {
        let k = 5.0 - ((x % 14) as f32 - 6.5).abs();
        p.rect(x, eave as i32, 1, k.max(0.0) as i32 + 3, if x / 14 % 2 == 0 { r[3] } else { WHITEWASH[3] });
    }
    p.poly(&[(c, eave + 14.0), (c + w as f32 * 0.13, h as f32), (c - w as f32 * 0.13, h as f32)], 0x2a1824).rect(c as i32 - 1, 0, 2, 16, WOOD[3]).poly(&[(c + 1.0, 0.0), (c + 18.0, 4.0), (c + 1.0, 9.0)], r[3]);
    p.done()
}

/// A stall with prizes.
pub fn stall(w: i32, r: &Ramp, seed: i32) -> Sprite {
    let mut p = pix(w, 104);
    p.rect(3, 18, w - 6, 60, 0x2c1a28).stamp(&shop(w - 8, 66, &BROWN, 0xffcf80, (seed % 5) as u32, seed), 4, 12).rect(0, 18, 4, 86, WOOD[2]).rect(w - 4, 18, 4, 86, WOOD[2]);
    p.grad(0, 72, w, 32, r, 0.7, 0.44, false).rect(0, 70, w, 4, WOOD[3]).rect(0, 70, w, 1, WOOD[4]);
    for x in (6..w - 10).step_by(16) {
        p.rect(x, 80, 8, 18, WHITEWASH[3]).rect(x, 80, 1, 18, WHITEWASH[4]);
    }
    p.stamp(&awning(w, r), 0, 0);
    p.done()
}

pub fn balloons(seed: i32) -> Sprite {
    let mut p = pix(56, 92);
    let all = [&CRIMSON, &BLUE, &STRAW, &TEAL, &PLUM, &ORANGE];
    for i in 0..7 {
        let (x, y) = (10.0 + hash2(i, seed, 1741) * 36.0, 11.0 + hash2(i, seed, 1747) * 34.0);
        p.line(x as i32, y as i32 + 10, 28, 91, CLOTH[3]).ball(x, y, 8.0, 10.0, all[((i + seed) % 6) as usize]).dot(x as i32 - 3, y as i32 - 4, WHITE);
    }
    p.done()
}

/// A roundabout with ducks and snails to ride on.
pub fn carousel(w: i32, h: i32) -> Sprite {
    let mut p = pix(w, h);
    let c = w as f32 / 2.0;
    let top = h as f32 * 0.36;
    p.poly_shade(&[(c, 0.0), (w as f32, top), (0.0, top)], |x, y| {
        let u = (x as f32 - c) / (y as f32 / top * c).max(1.0);
        ramp(if ((u + 1.0) * 4.5) as i32 % 2 == 0 { &CRIMSON } else { &WHITEWASH }, 0.78 - u * 0.2, x, y)
    });
    p.rect(0, top as i32, w, 9, BRASS[2]).rect(0, top as i32, w, 1, BRASS[4]).rect(0, top as i32 + 8, w, 1, BRASS[0]);
    for x in (4..w - 3).step_by(9) {
        p.rect(x, top as i32 + 3, 3, 3, lit(if x / 9 % 2 == 0 { 0xffe9a0 } else { 0xff9a7a }, 255));
    }
    p.rect(w / 2 - 14, top as i32 + 9, 28, h - top as i32 - 18, PLUM[2]).rect(w / 2 - 14, top as i32 + 9, 28, 2, PLUM[0]);
    for y in (top as i32 + 16..h - 16).step_by(12) {
        p.rect(w / 2 - 8, y, 16, 6, lit(0xffd890, 160));
    }
    for (i, x) in (18..w - 14).step_by(36).enumerate() {
        let y = (h as f32 * 0.68) as i32 + if i % 2 == 0 { -7 } else { 5 };
        p.rect(x, top as i32 + 9, 2, h - top as i32 - 18, BRASS[3]);
        if i % 2 == 0 {
            p.ball(x as f32, y as f32, 13.0, 8.0, &STRAW).ball(x as f32 + 10.0, y as f32 - 10.0, 6.0, 6.0, &STRAW).rect(x + 15, y - 10, 5, 3, ORANGE[3]).dot(x + 12, y - 12, INK);
        } else {
            p.ball(x as f32 - 2.0, y as f32 - 3.0, 10.0, 10.0, &TEAL).disc(x as f32 - 2.0, y as f32 - 3.0, 5.0, 5.0, TEAL[1]).rect(x - 12, y + 5, 27, 5, TAN[3]).rect(x + 11, y - 4, 4, 9, TAN[3]).dot(x + 13, y - 4, INK);
        }
    }
    p.grad(0, h - 10, w, 10, &WOOD, 0.8, 0.4, false).rect(0, h - 10, w, 1, WOOD[4]);
    p.done()
}
