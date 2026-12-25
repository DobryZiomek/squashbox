//! Drawings of everything that grows. Each function returns a picture and the point it grows from.

use crate::gfx::pix::pal::*;
use crate::gfx::pix::*;
use crate::math::*;
use std::f32::consts::{PI, TAU};

pub type Piece = (Sprite, V2);

pub const LEAF: [u32; 5] = [0x1f4a2c, 0x2f6b36, 0x4a8f3e, 0x74b04a, 0xa6d268];
const STEM: [u32; 5] = [0x24502c, 0x3a6e34, 0x588f40, 0x7fb352, 0xaed674];
const PETAL: [u32; 5] = [0x9a5a14, 0xd08a1c, 0xf0b428, 0xffd75e, 0xfff0a0];
const BARK: [u32; 5] = [0x35231f, 0x523429, 0x6f4a35, 0x8f6446, 0xb08660];
const OAKLEAF: [u32; 5] = [0x23492a, 0x356a30, 0x558c38, 0x82ae48, 0xb4d168];
const THORN: [u32; 5] = [0x1d4a3a, 0x2c6b4c, 0x43905c, 0x6db476, 0xa5d79a];
const MAW: [u32; 5] = [0x4a1c3c, 0x7a2c58, 0xa84274, 0xd0689a, 0xf0a0c4];
const PALE: [u32; 5] = [0x7a6f66, 0xa3978a, 0xc9beae, 0xe6decf, 0xfaf5e8];

/// A length of stalk, standing up. `bend` pixels to the side in the middle, straight again on top.
pub fn stalk(long: i32, low: f32, high: f32, bend: f32, r: &[u32; 5], m: Mat) -> Piece {
    let w = ((low.max(high) * 0.5 + bend.abs()).ceil() as i32) * 2 + 2;
    let mut p = Pix::new(w, long, m);
    let cx = w as f32 * 0.5;
    for y in 0..long {
        let t = 1.0 - (y as f32 + 0.5) / long as f32;
        let (mid, half) = (cx + bend * (t * PI).sin(), lerp(low, high, t) * 0.5);
        for x in 0..w {
            let u = (x as f32 + 0.5 - mid) / half.max(0.5);
            if u.abs() <= 1.0 {
                let ring = if (y + 3) % 9 == 0 { -0.16 } else { 0.0 };
                p.dot(x, y, ramp(r, (0.58 - u * 0.34 + ring).clamp(0.0, 1.0), x, y));
            }
        }
    }
    (p.done(), v2(cx, long as f32 - 0.5))
}

/// A leaf lying down, growing from its left end.
pub fn leaf(long: i32, wide: i32, r: &[u32; 5]) -> Piece {
    let mut p = Pix::new(long, wide + 1, Mat::Straw);
    let mid = (wide / 2) as f32 + 0.5;
    for x in 0..long {
        let u = (x as f32 + 0.5) / long as f32;
        let half = (wide as f32 * 0.5 * (u.powf(0.75) * PI).sin()).max(0.6);
        for y in 0..=wide {
            let d = y as f32 + 0.5 - mid;
            if d.abs() <= half {
                let vein = d.abs() < 0.6;
                let rib = (x + y) % 4 == 0 && d.abs() < half - 1.0;
                let t = if vein { 0.86 } else { 0.62 - d * 0.09 + if rib { -0.14 } else { 0.0 } };
                p.dot(x, y, ramp(r, t.clamp(0.0, 1.0), x, y));
            }
        }
    }
    (p.done(), v2(0.5, mid))
}

/// The head of a sunflower, seen from the front. Hangs from its bottom.
pub fn sunflower() -> Piece {
    let d = 27;
    let c = d as f32 * 0.5;
    let mut p = Pix::new(d, d, Mat::Straw);
    for y in 0..d {
        for x in 0..d {
            let q = v2(x as f32 + 0.5 - c, y as f32 + 0.5 - c);
            let (l, a) = (q.len(), q.ang());
            let k = (a * 15.0 / TAU).rem_euclid(1.0);
            let petal = 1.0 - (k - 0.5).abs() * 2.0;
            if l < 6.6 {
                p.mat(Mat::Wood);
                let seeds = (x * 3 + y * 5) % 4 < 2;
                p.dot(x, y, ramp(&BROWN, 0.5 - q.y * 0.04 - q.x * 0.03 + if seeds { 0.14 } else { -0.1 }, x, y));
            } else if l < 8.6 + petal.sqrt() * 5.0 {
                p.mat(Mat::Straw);
                p.dot(x, y, ramp(&PETAL, 0.86 - (l - 6.6) * 0.05 - (1.0 - petal) * 0.36 - q.y * 0.012, x, y));
            }
        }
    }
    (p.done(), v2(c, d as f32 - 5.0))
}

/// The trunk of a tree, spreading out where it meets the ground.
pub fn trunk(long: i32, low: f32, high: f32, seed: u32) -> Piece {
    let w = low as i32 + 14;
    let cx = w as f32 * 0.5;
    let mut p = Pix::new(w, long, Mat::Wood);
    for y in 0..long {
        let t = 1.0 - (y as f32 + 0.5) / long as f32;
        let flare = (1.0 - t * 7.0).max(0.0).powi(2) * 6.5;
        let half = lerp(low, high, t.powf(0.8)) * 0.5 + flare;
        let mid = cx + (t * 5.0 + seed as f32).sin() * 1.4 * t;
        for x in 0..w {
            let u = (x as f32 + 0.5 - mid) / half;
            if u.abs() <= 1.0 {
                let g = noise2(x as f32 * 0.55, y as f32 * 0.13, seed) - 0.5;
                let crack = noise2(x as f32 * 0.8 + 40.0, y as f32 * 0.09, seed + 7) > 0.76;
                p.dot(x, y, ramp(&BARK, (0.56 - u * 0.36 + g * 0.5 - if crack { 0.28 } else { 0.0 }).clamp(0.0, 1.0), x, y));
            }
        }
    }
    // A knothole.
    if long > 60 {
        let y = long / 2 + (seed % 9) as i32;
        p.disc(cx - 1.0, y as f32, 3.4, 4.2, BARK[0]).disc(cx - 0.6, y as f32 + 0.4, 2.0, 2.8, 0x1c1216);
    }
    (p.done(), v2(cx, long as f32 - 0.5))
}

/// A mass of leaves. Grows from the middle of its lower edge.
pub fn crown(w: i32, h: i32, seed: u32, r: &[u32; 5]) -> Piece {
    let mut p = Pix::new(w, h, Mat::Straw);
    let (cx, cy) = (w as f32 * 0.5, h as f32 * 0.5);
    // Round tufts around the edge make the outline.
    let tufts: Vec<(V2, f32)> = (0..11)
        .map(|i| {
            let a = i as f32 / 11.0 * TAU + hash2(i, 1, seed) * 0.4;
            let q = v2(a.cos() * (cx - h as f32 * 0.24), a.sin() * (cy - h as f32 * 0.22));
            (v2(cx, cy) + q, h as f32 * (0.18 + 0.07 * hash2(i, 2, seed)))
        })
        .chain([(v2(cx, cy), h as f32 * 0.32), (v2(cx - w as f32 * 0.16, cy), h as f32 * 0.3), (v2(cx + w as f32 * 0.16, cy), h as f32 * 0.3)])
        .collect();
    for y in 0..h {
        for x in 0..w {
            let q = v2(x as f32 + 0.5, y as f32 + 0.5);
            // The tuft in front decides the shade.
            let mut best = (f32::MAX, 0.0);
            for &(c, rad) in &tufts {
                let d = (q - c) * (1.0 / rad);
                if d.len2() < 1.0 && d.len2() < best.0 {
                    best = (d.len2(), -d.y * 0.62 - d.x * 0.3);
                }
            }
            if best.0 == f32::MAX {
                continue;
            }
            let g = noise2(q.x * 0.42, q.y * 0.42, seed + 3) - 0.5;
            let leafy = if (x * 7 + y * 3 + (x / 3) * 5) % 11 < 2 { 0.16 } else { 0.0 };
            let deep = (q.y / h as f32 - 0.5) * 0.36;
            p.dot(x, y, ramp(r, (0.5 + best.1 * 0.42 + g * 0.5 + leafy - deep).clamp(0.0, 1.0), x, y));
        }
    }
    (p.done(), v2(cx, h as f32 - h as f32 * 0.16))
}

pub fn oak_crown(w: i32, h: i32, seed: u32) -> Piece {
    crown(w, h, seed, &OAKLEAF)
}

/// A low bush with berries that are up to no good.
pub fn bush() -> Piece {
    let (s, _) = crown(46, 32, 12, &PINE);
    let mut p = Pix::new(46, 36, Mat::Wood);
    p.tube(19, 26, 8, 10, &BARK, false);
    p.stamp(&s, 0, 0);
    for (x, y) in [(9, 12), (17, 7), (30, 9), (37, 16), (24, 18), (13, 21), (33, 22)] {
        p.mat(Mat::Rind).rect(x, y, 2, 2, CRIMSON[2]).dot(x, y, CRIMSON[4]);
    }
    (p.done(), v2(23.0, 35.5))
}

/// The green pillar of a cactus, all spines.
pub fn cactus(w: i32, h: i32, bloom: bool) -> Piece {
    let top = if bloom { 6 } else { 0 };
    let mut p = Pix::new(w + 4, h + top, Mat::Rind);
    let (cx, half) = (w as f32 * 0.5 + 2.0, w as f32 * 0.5);
    for y in 0..h {
        // A round top, and a little narrower at the foot.
        let up = (half - y as f32 - 0.5).max(0.0);
        let mut wide = (half * half - up * up).max(0.0).sqrt();
        wide -= ((y - h + 8) as f32).max(0.0) * 0.16;
        for x in 0..w + 4 {
            let u = (x as f32 + 0.5 - cx) / wide.max(0.1);
            if u.abs() <= 1.0 {
                let rib = ((u.asin() / PI + 0.5) * 5.0).fract();
                let t = 0.62 - u * 0.3 + (0.5 - (rib - 0.5).abs()) * 0.5 - 0.14;
                p.dot(x, y + top, ramp(&THORN, t.clamp(0.0, 1.0), x, y));
            }
        }
    }
    // Spines: light dots on the ribs and sticking out of the sides.
    p.mat(Mat::Wood);
    for y in (4..h - 3).step_by(5) {
        let k = (y / 5) % 2;
        for i in 0..3 {
            let x = 2 + w * (2 * i + 1 + k) / 7;
            p.dot(x, y + top, PALE[4]);
        }
        p.dot(1, y + top + k * 2, PALE[3]).dot(w + 2, y + top + 2 - k * 2, PALE[3]);
        p.dot(2, y + top + k * 2, PALE[2]).dot(w + 1, y + top + 2 - k * 2, PALE[2]);
    }
    if bloom {
        p.mat(Mat::Straw).disc(cx, 4.5, 5.0, 3.4, MAW[3]).disc(cx, 4.0, 3.0, 2.0, MAW[4]).rect(cx as i32 - 1, 3, 2, 2, GLOW);
    }
    (p.done(), v2(cx, (h + top) as f32 - 0.5))
}

/// An arm of a cactus: out to the right, then up.
pub fn cactus_arm() -> Piece {
    let mut p = Pix::new(22, 30, Mat::Rind);
    p.tube(0, 19, 16, 9, &THORN, true).ball(15.0, 22.5, 6.0, 6.0, &THORN).tube(10, 6, 11, 18, &THORN, false).ball(15.5, 6.0, 5.5, 5.5, &THORN);
    p.mat(Mat::Wood);
    for (x, y) in [(13, 5), (18, 9), (13, 14), (18, 18), (6, 21), (10, 25), (3, 25)] {
        p.dot(x, y, PALE[4]);
    }
    for y in [4, 11, 18] {
        p.dot(21, y, PALE[3]).dot(9, y + 1, PALE[2]);
    }
    (p.done(), v2(0.5, 23.5))
}

/// The head of a snapper, looking right, with its jaws open or shut.
pub fn snapper(open: bool) -> Piece {
    let (w, h) = (34, 30);
    let mut p = Pix::new(w, h, Mat::Rind);
    let neck = v2(3.5, 15.0);
    for y in 0..h {
        for x in 0..w {
            let q = v2(x as f32 + 0.5, y as f32 + 0.5);
            // Two halves of an egg, turned apart around the neck.
            let half = |up: f32| -> Option<(u32, Mat)> {
                let a = if open { 0.46 * up } else { 0.02 * up };
                let d = Rot::new(a).mul(q - neck) - v2(14.5, 0.0);
                let e = v2(d.x / 14.5, d.y / 10.5);
                let side = -d.y * up;
                let jag = if (d.x + 20.0) as i32 % 5 < 2 { 0.0 } else { 0.8 };
                if e.len2() > 1.0 || side < -jag {
                    return None;
                }
                Some(if side < 1.6 {
                    (ramp(&MAW, 0.85, x, y), Mat::Flesh)
                } else {
                    let spot = noise2(q.x * 0.4, q.y * 0.4, 4) > 0.66;
                    (if spot { ramp(&MAW, 0.45, x, y) } else { ramp(&LEAF, (0.55 - e.y * 0.4 - e.x * 0.16).clamp(0.0, 1.0), x, y) }, Mat::Rind)
                })
            };
            if let Some((c, m)) = half(1.0).or_else(|| half(-1.0)) {
                p.mat(m).dot(x, y, c);
            }
        }
    }
    // Teeth along both jaws.
    p.mat(Mat::Wood);
    for i in 0..5 {
        let along = 9.0 + i as f32 * 4.4;
        for up in [1.0f32, -1.0] {
            let a = if open { -0.46 * up } else { 0.0 };
            let shift = if up > 0.0 { 0.0 } else { 2.2 };
            let q = neck + Rot::new(a).mul(v2(along + shift, 0.0));
            let (x, y) = (q.x as i32, q.y as i32);
            let way = up as i32;
            if open {
                p.rect(x, y.min(y + way), 2, 2, WHITE).dot(x, y + way * 2, PALE[3]);
            } else {
                p.rect(x, y.min(y + way), 2, 2, WHITE);
            }
        }
    }
    p.mat(Mat::Rind).ball(neck.x, neck.y, 3.6, 4.4, &STEM);
    (p.done(), neck)
}

/// A mushroom that glows by itself.
pub fn glowcap(high: i32, wide: i32) -> Piece {
    let mut p = Pix::new(wide, high, Mat::Rind);
    let (cx, cap) = (wide as f32 * 0.5, (wide as f32 * 0.52) as i32);
    let foot = (wide as f32 * 0.26).max(3.0);
    for y in cap - 2..high {
        let t = (y - cap) as f32 / (high - cap) as f32;
        let half = foot * 0.5 * (0.86 + t * t * 0.5);
        for x in 0..wide {
            let u = (x as f32 + 0.5 - cx) / half;
            if u.abs() <= 1.0 {
                p.dot(x, y, ramp(&PALE, (0.6 - u * 0.3 - (0.3 - t).max(0.0)).clamp(0.0, 1.0), x, y));
            }
        }
    }
    const GILL: u32 = 0x2f9c8e;
    for y in 0..cap {
        for x in 0..wide {
            let q = v2((x as f32 + 0.5 - cx) / cx, (cap as f32 - y as f32 - 0.5) / cap as f32);
            if q.len2() <= 1.0 {
                let t = 0.4 + q.y * 0.42 - q.x * 0.16;
                let spot = noise2(x as f32 * 0.36 + 9.0, y as f32 * 0.42, 8) > 0.7 && q.y > 0.2;
                let c = if q.y < 0.14 { GILL } else if spot { 0xd8fff0 } else { mix(0x1f8f8a, 0x7df2dc, t.clamp(0.0, 1.0)) };
                p.dot(x, y, lit(c, if spot { 170 } else { 90 }));
            }
        }
    }
    (p.done(), v2(cx, high as f32 - 0.5))
}

pub fn green_stalk(long: i32, low: f32, high: f32, bend: f32) -> Piece {
    stalk(long, low, high, bend, &STEM, Mat::Rind)
}

pub fn branch(long: i32, low: f32, high: f32, bend: f32) -> Piece {
    stalk(long, low, high, bend, &BARK, Mat::Wood)
}

/// Seeds, drawn a good deal bigger than life.
pub fn seed(n: usize) -> Sprite {
    let drop = |r: &[u32; 5], m: Mat, w: i32, h: i32| {
        // Pointed at the top.
        let mut p = Pix::new(w, h, m);
        for y in 0..h {
            let t = (y as f32 + 0.5) / h as f32;
            let half = w as f32 * 0.5 * (t.powf(0.62) * PI * 0.94).sin().max(0.12);
            for x in 0..w {
                let u = (x as f32 + 0.5 - w as f32 * 0.5) / half;
                if u.abs() <= 1.0 {
                    p.dot(x, y, ramp(r, (0.7 - u * 0.24 - t * 0.2).clamp(0.0, 1.0), x, y));
                }
            }
        }
        p
    };
    match n {
        0 => drop(&PALE, Mat::Wood, 9, 12).rim(0.8).done(),
        1 => drop(&TAN, Mat::Wood, 8, 12).rim(0.8).done(),
        2 => {
            let mut p = drop(&[0x141018, 0x2a2029, 0x43343c, 0x65505a, 0x9a8590], Mat::Wood, 8, 11);
            p.dot(3, 4, 0xc8b8c0);
            p.done()
        }
        3 => drop(&[0xa08e62, 0xc6b686, 0xe2d6ac, 0xf4ecd0, 0xffffff], Mat::Wood, 6, 12).done(),
        4 => drop(&[0x2c231f, 0x4a3b32, 0x6a574a, 0x8c7766, 0xb09a86], Mat::Wood, 9, 10).grain(0.2).done(),
        5 => {
            let mut p = drop(&BROWN, Mat::Wood, 9, 13);
            p.rect(3, 1, 3, 2, TAN[3]).rim(0.8);
            p.done()
        }
        6 => {
            let mut p = drop(&[0x1a161c, 0x332c34, 0x4b434c, 0x6d646e, 0x968c98], Mat::Wood, 8, 13);
            for y in 2..12 {
                p.dot(2, y, PALE[3]).dot(5, y, PALE[3]);
            }
            p.done()
        }
        7 => {
            // A bean with a dimple.
            let mut p = Pix::new(13, 9, Mat::Wood);
            p.ball(4.5, 4.5, 4.5, 4.5, &CRIMSON).ball(8.5, 4.5, 4.5, 4.5, &CRIMSON).rect(4, 1, 5, 6, CRIMSON[2]).rect(4, 1, 5, 1, CRIMSON[4]).cut(6, 8, 2, 1).rect(5, 6, 4, 2, PALE[3]);
            p.done()
        }
        8 => {
            let mut p = Pix::new(11, 14, Mat::Wood);
            p.ball(5.5, 8.0, 4.5, 5.5, &TAN).ball(5.5, 4.0, 5.5, 3.5, &BROWN).rect(5, 0, 1, 2, BROWN[2]).grain(0.12);
            p.done()
        }
        9 => {
            let mut p = Pix::new(11, 11, Mat::Wood);
            p.ball(5.5, 5.5, 4.0, 4.0, &THORN);
            for (x, y) in [(5, 0), (5, 10), (0, 5), (10, 5), (2, 2), (8, 2), (2, 8), (8, 8), (5, 1), (5, 9), (1, 5), (9, 5)] {
                p.dot(x, y, PALE[4]);
            }
            p.done()
        }
        10 => {
            let mut p = Pix::new(12, 11, Mat::Wood);
            p.ball(6.0, 5.5, 6.0, 5.5, &MAW);
            for x in 0..5 {
                p.dot(2 + x * 2, 5, WHITE).dot(1 + x * 2, 6, WHITE);
            }
            p.done()
        }
        11 => {
            let mut p = Pix::new(10, 13, Mat::Wood);
            p.ball(5.0, 8.0, 5.0, 5.0, &BROWN);
            for y in 0..5 {
                for x in 0..5 {
                    p.dot(1 + x * 2 + y % 2, 4 + y * 2, BROWN[0]);
                }
            }
            p.mat(Mat::Cloth).line(5, 0, 5, 3, CLOTH[3]).dot(5, 0, lit(ORANGE[3], 255)).dot(6, 0, lit(GLOW, 255));
            p.done()
        }
        _ => {
            let mut p = Pix::new(10, 10, Mat::Wood);
            p.shade_disc(5.0, 5.0, 5.0, 5.0, |u, v, _| lit(mix(0x1f8f8a, 0xa8ffea, (0.5 - u * 0.3 - v * 0.4).clamp(0.0, 1.0)), 170));
            p.done()
        }
    }
}
