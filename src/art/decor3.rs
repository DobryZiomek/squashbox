//! Still more to look at: what stands around in the patch, the shed, the cellar and the quarry, at the
//! pond and on the moon.

use super::decor::*;
use super::decor2::*;
use crate::gfx::font;
use crate::gfx::pix::pal::*;
use crate::gfx::pix::*;
use crate::math::*;

// ---- the patch ---------------------------------------------------------------------------

/// A carved pumpkin with a candle in it.
pub fn jack(d: i32, seed: i32) -> Sprite {
    let mut p = pix(d, d * 5 / 6 + 4);
    let (c, h) = (d as f32 / 2.0, d as f32 * 0.4);
    let cy = p.s.h as f32 - h;
    p.shade_disc(c, cy, c, h, |u, v, (x, y)| {
        let rib = (u * 4.2).fract().abs();
        ramp(&ORANGE, 0.72 - v * 0.3 - u * 0.12 - if rib < 0.16 { 0.24 } else { 0.0 }, x, y)
    });
    p.rect(c as i32 - 1, 0, 3, (cy - h) as i32 + 2, GREEN[2]);
    let glow = lit(0xffd060, 235);
    let (cx, y) = (c as i32, cy as i32);
    let k = (d / 9).max(2);
    for s in [-1, 1] {
        for j in 0..k {
            p.rect(cx + s * d / 5 - j / 2, y - k + j, j + 1, 1, glow);
        }
    }
    for x in -d / 4..=d / 4 {
        let up = if seed % 2 == 0 { x.abs() / 3 } else { -(x.abs() / 4) };
        if (x + 40) % 4 != 0 {
            p.rect(cx + x, y + d / 8 - up, 1, 2 + (x + seed).rem_euclid(3) / 2, glow);
        }
    }
    p.done()
}

/// Red cloth to hang behind a stage.
pub fn curtain(w: i32, h: i32, r: &Ramp) -> Sprite {
    let mut p = pix(w, h);
    for x in 0..w {
        let u = x as f32 / w as f32;
        // Drawn to both sides, held by a cord.
        let open = (u - 0.5).abs() * 2.0;
        for y in 8..h {
            let t = (y - 8) as f32 / (h - 8) as f32;
            let edge = if t < 0.62 { (t / 0.62).powf(0.55) * 0.7 - 0.06 } else { 0.64 - (t - 0.62) * 0.6 };
            if open < edge {
                p.dot(x, y, if (edge - open) * w as f32 > 5.0 { boards(x, y, &PLUM, 0.34 + t * 0.12, false) } else { r[0] });
                continue;
            }
            let fold = (x as f32 * 0.42 + (t * 3.0).sin() * 1.4).sin();
            p.dot(x, y, ramp(r, 0.56 + fold * 0.26 - t * 0.12, x, y));
        }
        let swag = 12 + ((x % 40) as f32 / 40.0 * std::f32::consts::PI).sin().abs() as i32 + ((x % 40 - 20).pow(2) - 400).abs() / 40;
        for y in 6..6 + swag {
            p.dot(x, y, ramp(r, 0.74 - (y - 6) as f32 * 0.02 + (x as f32 * 0.3).sin() * 0.1, x, y));
        }
        p.dot(x, 6 + swag, BRASS[3]);
    }
    p.rect(0, 2, w, 5, WOOD[2]).rect(0, 2, w, 1, WOOD[4]).ball(3.0, 4.0, 4.0, 4.0, &BRASS).ball(w as f32 - 3.0, 4.0, 4.0, 4.0, &BRASS);
    p.done()
}

/// Little flags on a string.
pub fn bunting(w: i32) -> Sprite {
    let mut p = pix(w, 26);
    let sag = |x: i32| (12.0 * (x as f32 / w as f32 * std::f32::consts::PI).sin()) as i32;
    for x in 0..w {
        p.dot(x, sag(x), CLOTH[1]);
    }
    let all = [&CRIMSON, &STRAW, &TEAL, &ORANGE, &PLUM];
    for (i, x0) in (4..w - 10).step_by(14).enumerate() {
        for x in 0..9 {
            let l = 10 - (x - 4i32).abs() * 2;
            let y = sag(x0 + x) + 1;
            for j in 0..l {
                p.dot(x0 + x, y + j, all[i % 5][if x < 4 { 3 } else { 2 }]);
            }
        }
    }
    p.done()
}

/// An old tyre on a rope, hanging from its top.
pub fn tyre_swing(rope: i32) -> Sprite {
    let mut p = pix(30, rope + 28);
    p.rect(14, 0, 2, rope + 4, TAN[2]).rect(14, 0, 1, rope + 4, TAN[3]);
    p.shade_disc(15.0, rope as f32 + 14.0, 13.5, 13.5, |u, v, (x, y)| {
        let r = u.span(v);
        if r < 0.5 { 0 } else { ramp(&RUBBER, 0.6 - (u + v) * 0.2 - (r - 0.75).abs(), x, y) }
    });
    p.done()
}

// ---- the shed ----------------------------------------------------------------------------

/// Heights in metres up a wall.
pub fn scale(metres: i32, c: u32) -> Sprite {
    let h = metres * 32 + 6;
    let mut p = pix(40, h);
    p.rect(16, 0, 2, h, c);
    for i in 0..=metres * 4 {
        let y = h - 1 - i * 8;
        p.rect(18, y, if i % 4 == 0 { 14 } else if i % 2 == 0 { 8 } else { 5 }, 1, c);
        if i % 4 == 0 && i > 0 {
            write(&mut p, 4, y - 4, &(i / 4).to_string(), c, 1);
        }
    }
    p.done()
}

/// Big letters sprayed through a stencil, a little worn.
pub fn stencil(words: &str, c: u32, k: i32) -> Sprite {
    let mut p = pix(font::width(words) * k + 2, 10 * k);
    write(&mut p, 1, 0, words, c, k);
    // Small print stays readable.
    if k > 1 {
        for y in 0..p.s.h {
            for x in 0..p.s.w {
                if p.s.get(x, y) != 0 && (hash2(x, y, 1801) < 0.05 || noise2(x as f32 * 0.13, y as f32 * 0.2, 1811) > 0.86) {
                    p.dot(x, y, dim(c, 0.62));
                }
            }
        }
    }
    p.done()
}

/// Rings to aim at, on legs.
pub fn target(d: i32) -> Sprite {
    let mut p = pix(d, d + 28);
    let c = d as f32 / 2.0;
    p.line(d / 3, d - 6, d / 5, d + 27, WOOD[2]).line(d / 3 + 1, d - 6, d / 5 + 1, d + 27, WOOD[3]).line(d * 2 / 3, d - 6, d * 4 / 5, d + 27, WOOD[1]).line(d * 2 / 3 + 1, d - 6, d * 4 / 5 + 1, d + 27, WOOD[2]);
    p.shade_disc(c, c, c, c, |u, v, (x, y)| ramp(if (u.span(v) * 5.0) as i32 % 2 == 0 { &CRIMSON } else { &WHITEWASH }, 0.78 - (u + v) * 0.1, x, y));
    for i in 0..7 {
        p.dot((c + (hash2(i, 0, 1823) - 0.5) * c * 1.2) as i32, (c + (hash2(i, 1, 1823) - 0.5) * c * 1.2) as i32, INK);
    }
    p.done()
}

/// A long window behind which somebody takes notes.
pub fn booth(w: i32, h: i32) -> Sprite {
    let mut p = pix(w, h);
    p.grad(0, 0, w, h, &STEEL, 0.8, 0.5, false).rect(0, 0, w, 1, STEEL[4]).rect(5, 5, w - 10, h - 16, INK);
    for y in 6..h - 12 {
        for x in 6..w - 6 {
            p.dot(x, y, ramp(&TEAL, 0.34 - (y as f32 / h as f32 - 0.4).abs() * 0.4, x, y));
        }
    }
    // Screens glow at the back, heads stand in front of them.
    for (i, x) in (18..w - 30).step_by(46).enumerate() {
        p.rect(x, 18, 24, 15, IRON[1]).rect(x + 1, 19, 22, 13, lit(0x2c7a68, 150));
        for k in 0..20 {
            p.dot(x + 2 + k, 25 + ((k as f32 * (0.7 + i as f32 * 0.2)).sin() * 4.0) as i32, lit(0x9af0c8, 220));
        }
    }
    for (i, x) in (38..w - 24).step_by(58).enumerate() {
        let (fx, y) = (x as f32, h as f32 - 34.0 - (i % 3) as f32 * 4.0);
        p.disc(fx, y, 10.0, 8.0, INK).rect(x - 1, y as i32 - 11, 3, 5, INK).rect(x - 5, y as i32 + 6, 10, h - 18 - y as i32, INK).disc(fx, h as f32 - 12.0, 13.0, 9.0, INK);
        p.rect(x + 7, h - 24, 9, 11, dim(WHITEWASH[2], 0.7));
    }
    p.rect(0, h - 12, w, 12, STEEL[2]).rect(0, h - 12, w, 1, STEEL[4]);
    for x in (w / 4..w - 8).step_by((w / 4) as usize) {
        p.rect(x, 5, 3, h - 17, STEEL[2]).rect(x, 5, 1, h - 17, STEEL[3]);
    }
    for i in 0..3 {
        p.line(16 + i * 5, h - 18, 34 + i * 5, 8, mix(TEAL[2], WHITE, 0.24));
    }
    p.done()
}

/// Watches everything.
pub fn camera() -> Sprite {
    let mut p = pix(26, 22);
    p.rect(2, 0, 3, 9, IRON[2]).rect(2, 8, 9, 3, IRON[2]).grad(8, 5, 14, 9, &WHITEWASH, 0.8, 0.5, false).rect(21, 6, 4, 7, IRON[1]).rect(24, 8, 1, 3, lit(0xff4a3a, 255)).dot(10, 7, lit(0x6af08a, 240));
    p.done()
}

// ---- the cellar --------------------------------------------------------------------------

/// Barrels lying in a rack, seen from the end.
pub fn barrel_rack(n: i32, rows: i32) -> Sprite {
    let d = 42;
    let (w, h) = (n * (d + 4) + 8, rows * (d + 9) + 6);
    let mut p = pix(w, h);
    for j in 0..rows {
        let y = h - (j + 1) * (d + 9);
        for i in 0..n {
            let (cx, cy) = ((6 + i * (d + 4) + d / 2) as f32, (y + d / 2 + 2) as f32);
            p.shade_disc(cx, cy, 20.5, 20.5, |u, v, (x, y)| {
                let r = u.span(v);
                if r > 0.93 {
                    WOOD[0]
                } else if r > 0.8 {
                    ramp(&IRON, 0.66 - (u + v) * 0.24, x, y)
                } else {
                    dim(boards(x + i * 5, y, &WOOD, 0.62 - (u + v) * 0.1, false), 0.9)
                }
            });
            let (x, y) = (cx as i32, cy as i32);
            p.rect(x - 1, y + 7, 4, 3, BRASS[2]).rect(x, y + 10, 2, 5, BRASS[3]).rect(x - 2, y + 6, 6, 1, BRASS[4]);
            write(&mut p, x - 8, y - 9, &format!("{:02}", 11 + (i * 17 + j * 29) % 88), CREAM, 1);
        }
        p.rect(0, y + d + 3, w, 6, WOOD[1]).rect(0, y + d + 3, w, 1, WOOD[3]);
    }
    p.rect(0, 0, 4, h, WOOD[1]).rect(0, 0, 1, h, WOOD[3]).rect(w - 4, 0, 4, h, WOOD[0]).rect(w - 4, 0, 1, h, WOOD[2]);
    p.done()
}

// ---- the quarry --------------------------------------------------------------------------

/// A digger that nobody drives any more.
pub fn digger(r: &Ramp) -> Sprite {
    let mut p = pix(220, 132);
    // Tracks.
    p.disc(20.0, 118.0, 13.0, 13.0, RUBBER[1]).disc(112.0, 118.0, 13.0, 13.0, RUBBER[1]).rect(20, 105, 92, 26, RUBBER[1]);
    for x in (10..122).step_by(7) {
        p.rect(x, 105, 4, 2, RUBBER[3]).rect(x, 129, 4, 2, RUBBER[2]);
    }
    for x in (20..114).step_by(18) {
        p.ball(x as f32, 118.0, 8.0, 8.0, &IRON).rect(x - 1, 117, 3, 3, IRON[4]);
    }
    p.rect(50, 98, 30, 8, IRON[1]).rect(50, 98, 30, 1, IRON[3]);
    // Body, with a heavy tail.
    p.poly_shade(&[(4.0, 70.0), (14.0, 60.0), (106.0, 60.0), (110.0, 70.0), (110.0, 98.0), (8.0, 98.0)], |x, y| ramp(r, 0.84 - (y - 60) as f32 * 0.011, x, y));
    p.rect(14, 60, 92, 1, r[4]);
    for y in (70..90).step_by(4) {
        p.rect(14, y, 26, 2, r[0]);
    }
    p.rect(20, 44, 4, 16, IRON[2]).rect(19, 43, 6, 2, IRON[4]);
    // Where somebody would sit.
    p.poly_shade(&[(62.0, 24.0), (98.0, 24.0), (104.0, 44.0), (104.0, 62.0), (60.0, 62.0)], |x, y| ramp(r, 0.88 - (x - 60) as f32 * 0.006, x, y));
    p.poly_shade(&[(67.0, 29.0), (94.0, 29.0), (99.0, 44.0), (99.0, 55.0), (67.0, 55.0)], |x, y| ramp(&GLASS, 0.3 + (y - x) as f32 * 0.008, x, y));
    p.line(72, 53, 86, 30, GLASS[3]).line(73, 53, 87, 30, GLASS[3]).rect(82, 29, 2, 26, r[1]);
    // The arm.
    p.poly_shade(&[(94.0, 78.0), (100.0, 62.0), (152.0, 8.0), (164.0, 14.0), (160.0, 24.0), (112.0, 84.0)], |x, y| ramp(r, 0.9 - (x + y - 160) as f32 * 0.008, x, y));
    p.line(100, 66, 152, 12, r[4]);
    p.poly_shade(&[(150.0, 10.0), (164.0, 8.0), (196.0, 78.0), (184.0, 86.0)], |x, y| ramp(r, 0.8 - (y as f32 - 10.0) * 0.004, x, y));
    for k in 0..3 {
        p.line(118 + k, 50, 146 + k, 40, STEEL[(4 - k) as usize]).line(166, 12 + k, 184, 44 + k, STEEL[(4 - k) as usize]);
    }
    p.ball(156.0, 14.0, 6.0, 6.0, &IRON).ball(188.0, 80.0, 6.0, 6.0, &IRON).ball(104.0, 76.0, 6.0, 6.0, &IRON);
    // The bucket.
    p.poly_shade(&[(176.0, 82.0), (200.0, 76.0), (214.0, 96.0), (204.0, 114.0), (170.0, 110.0)], |x, y| ramp(&IRON, 0.8 - (x - 170) as f32 * 0.012, x, y));
    for x in (168..204).step_by(9) {
        p.poly(&[(x as f32, 109.0), (x as f32 + 6.0, 110.0), (x as f32 + 1.0, 119.0)], STEEL[3]);
    }
    rusty(&mut p, 0.09, 1831);
    p.done()
}

/// Rust here and there.
fn rusty(p: &mut Pix, much: f32, seed: u32) {
    for y in 0..p.s.h {
        for x in 0..p.s.w {
            let c = p.s.get(x, y);
            if c != 0 && noise2(x as f32 * 0.09, y as f32 * 0.12, seed) > 1.0 - much * 3.0 && hash2(x, y, seed) < 0.6 {
                p.dot(x, y, mix(c, RUST[1], 0.55));
            }
        }
    }
}

/// An office in a steel box.
pub fn hut(w: i32, r: &Ramp, seed: i32) -> Sprite {
    let mut p = pix(w, 96);
    for y in 4..90 {
        for x in 0..w {
            p.dot(x, y, wavy(x, y, r, 0.72));
        }
    }
    p.rect(0, 2, w, 4, r[4]).rect(0, 88, w, 4, r[0]).rect(6, 90, 14, 6, STONE[1]).rect(w - 20, 90, 14, 6, STONE[1]);
    p.stamp(&door(32, 72, &WHITEWASH, Some(0xffd890), seed), 12, 16).rect(8, 88, 40, 3, IRON[3]);
    for (i, x) in (60..w - 40).step_by(54).enumerate() {
        p.stamp(&window(38, 34, &WHITEWASH, if (i as i32 + seed) % 2 == 0 { Pane::Lit(0xffd890) } else { Pane::Dark }, seed + i as i32), x, 26);
    }
    p.stamp(&sign("OFFICE", &STEEL, WHITE, 1), w - 52, 8);
    rusty(&mut p, 0.08, 1847 + seed as u32);
    p.done()
}

/// A pile of gravel.
pub fn heap(w: i32, h: i32, r: &Ramp, seed: i32) -> Sprite {
    let mut p = pix(w, h);
    for x in 0..w {
        let u = (x as f32 + 0.5) / w as f32 * 2.0 - 1.0;
        let top = (h as f32 * (u.abs().powf(1.25) + (noise2(x as f32 * 0.2, seed as f32, 1861) - 0.5) * 0.08)).max(0.0) as i32;
        for y in top..h {
            let n = hash2(x / 3, (y + x / 3 % 2) / 3, 1867 + seed as u32);
            p.dot(x, y, ramp(r, 0.62 - u * 0.26 + (n - 0.5) * 0.5 - if y == top { 0.0 } else { 0.06 }, x, y));
        }
    }
    p.done()
}

/// Four lamps on a mast.
pub fn floodlight(h: i32) -> Sprite {
    let mut p = pix(44, h);
    p.rect(20, 26, 4, h - 30, IRON[3]).rect(20, 26, 1, h - 30, IRON[4]).rect(8, h - 5, 28, 5, IRON[2]).line(22, h - 30, 8, h - 5, IRON[2]).line(22, h - 30, 36, h - 5, IRON[2]);
    for (x, y) in [(2, 0), (23, 0), (2, 14), (23, 14)] {
        p.rect(x, y, 19, 12, IRON[2]).rect(x + 1, y + 1, 17, 10, lit(0xfff4d8, 255)).rect(x + 1, y + 1, 17, 2, lit(0xffffff, 255));
    }
    p.done()
}

/// A belt that carries stones up to where they fall.
pub fn belt_tower(w: i32, h: i32, r: &Ramp) -> Sprite {
    let mut p = pix(w, h);
    for x in 0..w {
        let y = h - 14 - (x as f32 / w as f32 * (h - 34) as f32) as i32;
        p.rect(x, y, 1, 9, r[2]).rect(x, y, 1, 1, RUBBER[3]).rect(x, y + 1, 1, 2, RUBBER[1]).rect(x, y + 9, 1, 1, r[0]);
        if x % 16 < 1 {
            p.rect(x, y + 3, 1, 6, r[0]);
        }
        if x % 23 < 7 && x < w - 8 {
            p.rect(x, y - 2 - (x % 23 % 3), 1, 3, STONE[(x % 3 + 1) as usize]);
        }
    }
    for x in [w / 3, w * 2 / 3, w - 16] {
        let y = h - 5 - (x as f32 / w as f32 * (h - 34) as f32) as i32;
        p.rect(x, y, 4, h - y, r[1]).rect(x, y, 1, h - y, r[3]);
    }
    p.ball(w as f32 - 7.0, 20.0, 6.0, 6.0, &IRON).ball(7.0, h as f32 - 10.0, 6.0, 6.0, &IRON);
    rusty(&mut p, 0.08, 1871);
    p.done()
}

// ---- the pond ----------------------------------------------------------------------------

/// Lily pads, floating.
pub fn lilies(w: i32, seed: i32) -> Sprite {
    let mut p = pix(w, 16);
    for i in 0..w / 18 {
        let (x, r) = (9.0 + i as f32 * 18.0 + (hash2(i, seed, 1873) - 0.5) * 8.0, 8.0 + hash2(i, seed, 1877) * 5.0);
        p.shade_disc(x, 12.5, r, 2.6, |u, v, (x, y)| if u > 0.3 && v < -0.1 && u < 0.6 { 0 } else { ramp(&GREEN, 0.66 - v * 0.3 - u * 0.1, x, y) });
        if hash2(i, seed, 1879) < 0.4 {
            let q = x as i32;
            p.poly(&[(x - 5.0, 7.0), (x, 12.0), (x + 5.0, 7.0), (x + 2.0, 9.0), (x, 4.0), (x - 2.0, 9.0)], BLOSSOM[4]).dot(q, 9, GLOW).dot(q, 10, GLOW).dot(q - 3, 9, BLOSSOM[3]).dot(q + 3, 9, BLOSSOM[3]);
        }
    }
    p.done()
}

pub fn fish(r: &Ramp) -> Sprite {
    let mut p = pix(24, 12);
    p.ball(10.0, 6.0, 9.0, 4.6, r).poly(&[(17.0, 6.0), (23.5, 1.0), (22.0, 6.0), (23.5, 11.0)], r[2]).poly(&[(8.0, 2.0), (13.0, 0.0), (14.0, 3.0)], r[1]).dot(4, 5, INK).dot(4, 4, WHITE).line(8, 4, 8, 8, r[1]);
    p.done()
}

/// Somebody hid this well.
pub fn chest() -> Sprite {
    let mut p = pix(56, 42);
    p.poly_shade(&[(4.0, 20.0), (10.0, 4.0), (46.0, 0.0), (54.0, 14.0)], |x, y| dim(boards(x, y, &WOOD, 0.6, true), 0.8));
    for x in 8..48 {
        let h = 5 + (hash2(x / 2, 0, 1889) * 7.0) as i32;
        for y in 0..h {
            p.dot(x, 24 - y, if hash2(x, y, 1901) < 0.3 { lit(0xfff0a0, 200) } else { ramp(&BRASS, 0.5 + hash2(x, y, 1907) * 0.5, x, y) });
        }
    }
    for y in 22..42 {
        for x in 2..54 {
            p.dot(x, y, boards(x, y, &WOOD, 0.66 - (y - 22) as f32 * 0.01, true));
        }
    }
    for x in [2, 14, 38, 50] {
        p.rect(x, 22, 4, 20, BRASS[2]).rect(x, 22, 1, 20, BRASS[4]);
    }
    p.rect(2, 22, 52, 2, BRASS[3]).rect(25, 25, 7, 8, BRASS[3]).rect(28, 28, 1, 3, INK);
    p.done()
}

// ---- the moon ----------------------------------------------------------------------------

/// The one that came here first.
pub fn lander() -> Sprite {
    let mut p = pix(124, 116);
    for s in [0, 1] {
        let f = |x: i32| if s == 0 { x } else { 123 - x };
        p.line(f(36), 72, f(10), 110, STEEL[3]).line(f(37), 72, f(11), 110, STEEL[2]).line(f(30), 86, f(12), 108, STEEL[1]).rect(f(9) - 8, 111, 17, 4, STEEL[3]).rect(f(9) - 8, 114, 17, 1, STEEL[1]);
    }
    // The lower half is wrapped in foil.
    p.poly_shade(&[(30.0, 60.0), (94.0, 60.0), (102.0, 72.0), (96.0, 88.0), (28.0, 88.0), (22.0, 72.0)], |x, y| ramp(&BRASS, 0.34 + noise2(x as f32 * 0.24, y as f32 * 0.3, 1913) * 0.72 - (x - 30) as f32 * 0.003, x, y));
    p.poly_shade(&[(52.0, 88.0), (72.0, 88.0), (80.0, 104.0), (44.0, 104.0)], |x, y| ramp(&IRON, 0.7 - (x - 44) as f32 * 0.012, x, y));
    p.poly_shade(&[(38.0, 26.0), (86.0, 26.0), (98.0, 42.0), (90.0, 61.0), (34.0, 61.0), (26.0, 42.0)], |x, y| ramp(&WHITEWASH, 0.86 - (x - 26) as f32 * 0.007 - if y == 42 { 0.2 } else { 0.0 }, x, y));
    p.poly(&[(38.0, 33.0), (54.0, 33.0), (46.0, 46.0)], NIGHT[1]).line(41, 35, 46, 43, NIGHT[4]).poly(&[(70.0, 33.0), (86.0, 33.0), (78.0, 46.0)], NIGHT[1]).line(73, 35, 78, 43, NIGHT[4]);
    p.rect(55, 44, 14, 17, IRON[2]).rect(56, 45, 12, 15, IRON[1]).rect(65, 52, 2, 2, BRASS[3]);
    for y in (64..108).step_by(6) {
        p.rect(57, y, 11, 1, STEEL[4]);
    }
    p.rect(57, 62, 1, 46, STEEL[3]).rect(67, 62, 1, 46, STEEL[3]);
    p.rect(61, 14, 2, 12, STEEL[3]).shade_disc(62.0, 10.0, 13.0, 5.0, |u, v, (x, y)| ramp(&WHITEWASH, 0.7 - v * 0.3 - u * 0.2, x, y)).rect(61, 1, 2, 6, STEEL[4]).rect(88, 12, 1, 15, STEEL[3]).rect(87, 10, 3, 3, lit(0xff5a4a, 255));
    p.done()
}

/// Plants under glass, with a lock to go in and out.
pub fn dome(w: i32, h: i32) -> Sprite {
    let mut p = pix(w, h);
    let foot = h - 9;
    let (rx, ry) = (w as f32 * 0.42, foot as f32 - 2.0);
    let cx = rx + 2.0;
    p.shade_disc(cx, foot as f32, rx, ry, |_, v, (x, y)| if v > 0.0 { 0 } else { ramp(&TEAL, 0.16 - v * 0.12, x, y) });
    let inside = |p: &mut Pix, s: &Sprite, x: i32| {
        p.stamp(s, x - s.w / 2, foot - s.h);
    };
    let k = h as f32 / 150.0;
    inside(&mut p, &tree((92.0 * k) as i32, (104.0 * k) as i32, &GREEN, 41), cx as i32 - 6);
    inside(&mut p, &bush((60.0 * k) as i32, (28.0 * k) as i32, &OLIVE, 5), (cx - rx * 0.62) as i32);
    inside(&mut p, &tufts((70.0 * k) as i32, 22, &GREEN, &[0xe04a3a, 0xf0b040], 7), (cx + rx * 0.45) as i32);
    inside(&mut p, &pot_plant(3), (cx + rx * 0.68) as i32);
    // Glass over it, with ribs and a shine.
    for y in 0..foot {
        for x in 0..(cx + rx) as i32 + 2 {
            let (u, v) = ((x as f32 + 0.5 - cx) / rx, (foot as f32 - y as f32) / ry);
            let r = u.span(v);
            if r > 1.0 {
                continue;
            }
            let wide = (1.0 - v * v).max(0.0).sqrt().max(0.01);
            let a = (u / wide).clamp(-1.0, 1.0).asin() * 2.6;
            let rib = (a - a.round()).abs() * wide * rx / 2.6 < 0.9 || [0.36, 0.7].iter().any(|l| (v - l).abs() * ry < 0.8);
            if r > 0.975 || rib {
                p.dot(x, y, ramp(&WHITEWASH, 0.7 - u * 0.3, x, y));
            } else if (0.78..0.86).contains(&r) && u < -0.2 && v > 0.3 && bayer(x, y) < 0.6 {
                p.dot(x, y, GLASS[4]);
            } else if bayer(x, y) < 0.13 {
                p.dot(x, y, lit(GLASS[3], 60));
            }
        }
    }
    // The lock.
    let x0 = (cx + rx) as i32 - 10;
    p.grad(x0, foot - 58, w - x0 - 2, 58, &WHITEWASH, 0.86, 0.56, false).rect(x0, foot - 58, w - x0 - 2, 2, WHITEWASH[4]).rect(x0 + 8, foot - 50, w - x0 - 18, 50, IRON[2]).rect(x0 + 10, foot - 48, w - x0 - 22, 48, STEEL[2]).rect(x0 + 13, foot - 42, w - x0 - 28, 12, NIGHT[1]).rect(w - 9, foot - 34, 3, 5, lit(0x6af08a, 255));
    p.grad(0, foot, w, 9, &STEEL, 0.76, 0.36, false).rect(0, foot, w, 1, STEEL[4]);
    for x in (6..w - 4).step_by(18) {
        p.rect(x, foot + 4, 4, 2, lit(0xffd890, 230));
    }
    p.done()
}

/// Drinks sunlight.
pub fn solar(w: i32) -> Sprite {
    let h = w * 5 / 8;
    let mut p = pix(w, h);
    p.rect(w / 2 - 2, h / 3, 4, h * 2 / 3, STEEL[2]).rect(w / 2 - 2, h / 3, 1, h * 2 / 3, STEEL[4]).rect(w / 2 - 12, h - 3, 24, 3, STEEL[1]);
    let (fw, fh) = (w as f32, h as f32);
    p.poly_shade(&[(fw * 0.16, 0.0), (fw, fh * 0.1), (fw * 0.84, fh * 0.62), (0.0, fh * 0.5)], |x, y| {
        let lean = x as f32 + y as f32 * 0.32;
        let row = y as f32 - x as f32 * 0.12;
        if lean.rem_euclid(11.0) < 1.0 || row.rem_euclid(9.0) < 1.0 { STEEL[3] } else { ramp(&BLUE, 0.26 + ((lean * 0.04).sin() + 1.0) * 0.18, x, y) }
    });
    p.done()
}

/// Listens to the sky.
pub fn dish(d: i32) -> Sprite {
    let mut p = pix(d, d + d / 3);
    let c = d as f32 / 2.0;
    p.poly_shade(&[(c - 4.0, c), (c + 4.0, c), (c + 14.0, (d + d / 3) as f32), (c - 14.0, (d + d / 3) as f32)], |x, y| ramp(&STEEL, 0.7 - (x as f32 - c) * 0.03, x, y));
    // A bowl that looks up to the right.
    p.shade_disc(c, c * 0.92, c, c, |u, v, (x, y)| {
        let along = (u + v) * std::f32::consts::FRAC_1_SQRT_2;
        let across = (u - v) * std::f32::consts::FRAC_1_SQRT_2;
        if across > 0.24 - along * along * 0.3 {
            return 0;
        }
        if across > 0.14 - along * along * 0.3 { WHITEWASH[4] } else { ramp(&WHITEWASH, 0.62 + across * 0.4 - along * 0.2, x, y) }
    });
    let (hx, hy) = ((c * 1.62) as i32, (c * 0.3) as i32);
    p.line(c as i32, (c * 0.92) as i32, hx, hy, STEEL[3]).line((c * 1.6) as i32, (c * 1.42) as i32, hx, hy, STEEL[2]).ball(hx as f32, hy as f32, 4.0, 4.0, &CRIMSON).dot(hx, hy, lit(0xff8a7a, 255));
    p.done()
}

/// A flag that nothing moves.
pub fn moon_flag(r: &Ramp) -> Sprite {
    let mut p = pix(52, 76);
    p.rect(2, 0, 2, 76, STEEL[4]).rect(3, 0, 1, 76, STEEL[2]).rect(2, 2, 48, 1, STEEL[3]);
    for x in 4..50 {
        for y in 3..31 {
            p.dot(x, y, ramp(r, 0.66 + (x as f32 * 0.35).sin() * 0.14, x, y));
        }
    }
    p.stamp(&jack(20, 0), 17, 7);
    p.done()
}

/// It did not land well. Its nose is somewhere below.
pub fn wreck(r: &Ramp) -> Sprite {
    let mut p = pix(120, 116);
    // Along a leaning axis, from the ground up to the tail.
    let (a, b) = (v2(34.0, 118.0), v2(84.0, 22.0));
    let axis = (b - a).norm();
    let len = (b - a).len();
    for y in 0..116 {
        for x in 0..120 {
            let q = v2(x as f32 + 0.5, y as f32 + 0.5) - a;
            let (s, t) = (q.dot(axis), q.dot(axis.perp()));
            let half = 17.0 - ((s - len * 0.5) / len).powi(2) * 14.0;
            if s < 0.0 || s > len || t.abs() > half {
                continue;
            }
            let band = (s / len * 6.0) as i32;
            let c = if band == 1 || band == 4 { r } else { &WHITEWASH };
            p.dot(x, y, ramp(c, 0.68 + t / half * 0.3 - if (s / 9.0).fract() < 0.1 { 0.12 } else { 0.0 }, x, y));
        }
    }
    let at = |s: f32, t: f32| a + axis * s + axis.perp() * t;
    for s in [-1.0, 1.0] {
        let q = [at(len * 0.74, 12.0 * s), at(len + 16.0, 34.0 * s), at(len + 4.0, 30.0 * s), at(len * 0.98, 12.0 * s)];
        p.poly_shade(&q.map(|v| (v.x, v.y)), |x, y| ramp(r, 0.66 - s * 0.12, x, y));
    }
    let q = [at(len, -10.0), at(len + 12.0, -14.0), at(len + 12.0, 14.0), at(len, 10.0)];
    p.poly_shade(&q.map(|v| (v.x, v.y)), |x, y| ramp(&IRON, 0.5, x, y));
    let w = at(len * 0.46, 0.0);
    p.disc(w.x, w.y, 9.0, 9.0, BRASS[2]).disc(w.x, w.y, 7.0, 7.0, NIGHT[1]).line(w.x as i32 - 4, w.y as i32 + 2, w.x as i32 + 2, w.y as i32 - 5, NIGHT[4]);
    // Holes and soot.
    for y in 0..116 {
        for x in 0..120 {
            if p.s.get(x, y) != 0 && noise2(x as f32 * 0.08, y as f32 * 0.08, 1931) > 0.68 && hash2(x, y, 1933) < 0.7 {
                let c = p.s.get(x, y);
                p.dot(x, y, mix(c, INK, 0.6));
            }
        }
    }
    p.done()
}

/// Nobody knows what it wants.
pub fn saucer() -> Sprite {
    let mut p = pix(74, 32);
    p.shade_disc(37.0, 13.0, 15.0, 12.0, |u, v, (x, y)| if v > 0.2 { 0 } else { lit(ramp(&AQUA, 0.6 - u * 0.3 - v * 0.2, x, y), 120) }).ball(37.0, 9.0, 5.0, 5.0, &GREEN).dot(35, 8, INK).dot(39, 8, INK);
    p.shade_disc(37.0, 19.0, 36.0, 8.0, |u, v, (x, y)| ramp(&STEEL, 0.72 - v * 0.4 - u * 0.16, x, y));
    for i in 0..7 {
        p.rect(8 + i * 9, 19, 4, 2, lit([0xffd060, 0xff7a9a, 0x7af0d0][(i % 3) as usize], 255));
    }
    p.rect(28, 27, 18, 2, lit(0xa8f0ff, 220));
    p.done()
}
