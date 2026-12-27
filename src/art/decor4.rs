//! Decorations for a haunted house, a castle, a temple in the jungle and a volcano, and the walls
//! that go with them.

use super::decor::*;
use super::decor2::*;
use crate::gfx::font;
use crate::gfx::pix::pal::*;
use crate::gfx::pix::*;
use crate::math::*;
use std::f32::consts::{PI, TAU};

/// Cut stone, a little warm.
pub const ASHLAR: Ramp = [0x3a363e, 0x5a5456, 0x807872, 0xa89e90, 0xcec4ae];
/// Stone that has been in the jungle for too long.
pub const MOSSY: Ramp = [0x2a3228, 0x454f3a, 0x6a7050, 0x969470, 0xc2bc94];
pub const JUNGLE: Ramp = [0x10342a, 0x1a5236, 0x2c7a3e, 0x58a848, 0xa4d860];
pub const GOLD: Ramp = [0x6a3c14, 0xa86a1c, 0xe0a02c, 0xfacc50, 0xfff2a8];
pub const OBSIDIAN: Ramp = [0x0e0c18, 0x1c182a, 0x322c44, 0x584f72, 0xa298c0];
pub const BONE: Ramp = [0x6a5c52, 0x94846e, 0xbcae90, 0xdcd0b0, 0xf4ecd4];

const FLAME: u32 = lit(0xffc64a, 255);
const FLAME_HOT: u32 = lit(0xfff4c0, 255);

// ---- walls -------------------------------------------------------------------------------

/// Large cut stones, no two rows alike.
pub fn ashlar(x: i32, y: i32, r: &Ramp, k: f32) -> u32 {
    let row = y.div_euclid(18);
    let wide = 30 + (hash2(row, 0, 2101) * 14.0) as i32;
    let sx = x + (hash2(row, 1, 2101) * 40.0) as i32;
    let (n, u, v) = (sx.div_euclid(wide), sx.rem_euclid(wide), y.rem_euclid(18));
    let mut t = 0.4 + hash2(n, row, 2103) * 0.24 + (noise2(x as f32 * 0.05, y as f32 * 0.06, 2105) - 0.5) * 0.26 + (hash2(x, y, 2107) - 0.5) * 0.08;
    if u == 0 || v == 0 {
        t -= 0.3;
    } else if u == 1 || v == 1 {
        t += 0.12;
    } else if u == wide - 1 || v == 17 {
        t -= 0.12;
    }
    dim(ramp(r, t, x, y), k)
}

/// Signs that nobody can read any more, a band of them on every third row of stones.
pub fn glyphs(x: i32, y: i32, r: &Ramp, k: f32) -> u32 {
    let (cx, cy) = (x.div_euclid(28), y.div_euclid(28));
    let (u, v) = (x.rem_euclid(28), y.rem_euclid(28));
    let mut t = 0.42 + hash2(cx, cy, 2111) * 0.16 + (noise2(x as f32 * 0.04, y as f32 * 0.05, 2113) - 0.5) * 0.34 + (hash2(x, y, 2117) - 0.5) * 0.07;
    let cut = |a: i32, b: i32| {
        let a = a.min(8 - a);
        (0..9).contains(&b) && (0..9).contains(&a) && (hash2(a + cx * 17, b + cy * 31, 2119) < 0.42 || (b == 2 && a == 2) || b == 6 && a > 1)
    };
    if u == 0 || v == 0 {
        t -= 0.26;
    } else if u == 1 || v == 1 {
        t += 0.1;
    } else if cy.rem_euclid(3) == 1 && (5..23).contains(&u) && (5..23).contains(&v) {
        let (a, b) = ((u - 5) / 2, (v - 5) / 2);
        if cut(a, b) {
            t -= 0.24;
        } else if cut(a, b - 1) {
            t += 0.14;
        }
    }
    dim(ramp(r, t, x, y), k)
}

/// The inside of a space station.
pub fn panels(x: i32, y: i32, r: &Ramp, k: f32) -> u32 {
    let (u, v) = (x.rem_euclid(72), y.rem_euclid(44));
    let n = hash2(x.div_euclid(72), y.div_euclid(44), 2121);
    let mut t = 0.62 + (n - 0.5) * 0.14 - v as f32 * 0.003;
    if u == 0 || v == 0 {
        t -= 0.38;
    } else if u == 1 || v == 1 {
        t += 0.14;
    } else if u == 71 || v == 43 {
        t -= 0.14;
    } else if matches!(u, 5 | 66) && matches!(v, 5 | 38) {
        t -= 0.32;
    } else if n > 0.72 && (22..50).contains(&u) && (13..33).contains(&v) {
        t -= if v % 4 < 2 { 0.36 } else { 0.08 };
    } else if n < 0.14 && (32..36).contains(&v) {
        return dim(ORANGE[3], k * 0.9);
    }
    dim(ramp(r, t, x, y), k)
}

// ---- after dark --------------------------------------------------------------------------

/// Four kinds: a round one, a cross, an obelisk and a broken one.
pub fn tombstone(kind: i32, seed: i32) -> Sprite {
    let mut p = pix(40, 52);
    let r: &Ramp = [&STONE, &COLDROCK, &CONCRETE][seed.rem_euclid(3) as usize];
    let t = |x: i32, y: i32| ramp(r, 0.66 - (x - 8) as f32 * 0.013 + (noise2(x as f32 * 0.2, y as f32 * 0.2, seed as u32 + 2131) - 0.5) * 0.42, x, y);
    match kind.rem_euclid(4) {
        0 => {
            p.shade_disc(20.0, 17.0, 14.0, 14.0, |_, _, (x, y)| t(x, y)).poly_shade(&[(6.0, 17.0), (34.0, 17.0), (34.0, 52.0), (6.0, 52.0)], t);
            p.rect(6, 17, 1, 35, r[4]).rect(33, 17, 1, 35, r[0]);
            write(&mut p, 12, 15, "RIP", r[0], 1);
            p.rect(11, 27, 18, 1, r[1]).rect(13, 31, 14, 1, r[1]).rect(12, 35, 16, 1, r[1]);
        }
        1 => {
            for (x, y, w, h) in [(16, 2, 9, 50), (6, 13, 29, 9)] {
                p.poly_shade(&[(x as f32, y as f32), ((x + w) as f32, y as f32), ((x + w) as f32, (y + h) as f32), (x as f32, (y + h) as f32)], t);
            }
            p.rect(16, 2, 9, 1, r[4]).rect(6, 13, 10, 1, r[4]).rect(25, 13, 10, 1, r[4]).rect(24, 22, 1, 30, r[0]).rect(10, 46, 21, 6, r[2]).rect(10, 46, 21, 1, r[4]);
        }
        2 => {
            p.poly_shade(&[(20.0, 0.0), (26.0, 8.0), (29.0, 44.0), (11.0, 44.0), (14.0, 8.0)], t).rect(7, 44, 26, 8, r[2]).rect(7, 44, 26, 1, r[4]).rect(7, 51, 26, 1, r[0]);
            p.rect(17, 22, 6, 1, r[0]).rect(16, 26, 8, 1, r[0]).rect(17, 30, 6, 1, r[0]);
        }
        _ => {
            p.poly_shade(&[(7.0, 52.0), (4.0, 21.0), (11.0, 13.0), (17.0, 23.0), (24.0, 14.0), (30.0, 21.0), (34.0, 52.0)], t).line(17, 23, 20, 38, r[0]).line(20, 38, 17, 46, r[0]);
        }
    }
    for x in 2..38 {
        let h = (hash2(x / 2, seed, 2133) * 8.0) as i32;
        for y in 52 - h..52 {
            if p.s.get(x, y) != 0 {
                p.dot(x, y, ramp(&OLIVE, 0.44 + hash2(x, y, 2137) * 0.3, x, y));
            }
        }
    }
    p.done()
}

/// A small house for people who don't need much any more.
pub fn crypt(w: i32, h: i32) -> Sprite {
    let mut p = pix(w, h);
    let (c, top) = (w / 2, h * 3 / 10);
    for y in top..h {
        for x in 8..w - 8 {
            p.dot(x, y, ashlar(x, y, &STONE, 0.8));
        }
    }
    p.poly_shade(&[(0.0, top as f32), (c as f32, 2.0), (w as f32, top as f32)], |x, y| ramp(&STONE, 0.7 - (x - c) as f32 * 0.004 - if y > top - 5 { 0.34 } else { 0.0 }, x, y));
    p.poly_shade(&[(22.0, top as f32 - 5.0), (c as f32, 11.0), (w as f32 - 22.0, top as f32 - 5.0)], |x, y| ramp(&STONE, 0.42, x, y));
    p.rect(0, top, w, 7, STONE[3]).rect(0, top, w, 1, STONE[4]).rect(0, top + 6, w, 1, STONE[0]);
    let (gw, gh) = (w / 4, (h - top) * 2 / 3);
    let y0 = h - gh;
    p.disc(c as f32, y0 as f32, gw as f32 * 0.5 + 5.0, gw as f32 * 0.5 + 5.0, STONE[3]).rect(c - gw / 2 - 5, y0, gw + 10, gh, STONE[3]);
    p.disc(c as f32, y0 as f32, gw as f32 * 0.5, gw as f32 * 0.5, 0x120e1c).rect(c - gw / 2, y0, gw, gh, 0x120e1c);
    for x in (c - gw / 2 + 2..c + gw / 2).step_by(7) {
        let d = (x - c) as f32 / (gw as f32 * 0.5);
        let up = ((1.0 - d * d).max(0.0).sqrt() * gw as f32 * 0.5) as i32;
        p.rect(x, y0 - up, 2, gh + up, IRON[3]).rect(x, y0 - up, 1, gh + up, IRON[4]);
    }
    p.rect(c - gw / 2, y0 + 4, gw, 2, IRON[3]).rect(c - gw / 2, h - 16, gw, 2, IRON[3]).rect(c - 1, y0 - 8, 2, gh + 8, IRON[2]).rect(c + 2, h - 34, 5, 7, BRASS[2]);
    for x in [12, w / 4 - 6, w * 3 / 4 - 6, w - 24] {
        p.tube(x, top + 7, 12, h - top - 13, &STONE, false).rect(x - 2, top + 7, 16, 4, STONE[3]).rect(x - 2, top + 11, 16, 1, STONE[1]).rect(x - 2, h - 7, 16, 7, STONE[2]).rect(x - 2, h - 7, 16, 1, STONE[4]);
    }
    // Somebody looks down from the gable.
    p.ball(c as f32, top as f32 * 0.62, 8.0, 7.0, &STONE).rect(c - 5, top * 6 / 10 - 2, 3, 3, STONE[0]).rect(c + 2, top * 6 / 10 - 2, 3, 3, STONE[0]).rect(c - 3, top * 6 / 10 + 3, 6, 1, STONE[0]);
    p.done()
}

/// Bars with points on top.
pub fn iron_fence(w: i32) -> Sprite {
    let mut p = pix(w, 62);
    for (i, x) in (3..w - 1).step_by(11).enumerate() {
        let y = 6 + i as i32 % 2 * 5;
        p.rect(x, y, 2, 62 - y, IRON[2]).rect(x, y, 1, 62 - y, IRON[3]).rect(x - 1, y, 4, 2, IRON[3]).rect(x, y - 4, 2, 4, IRON[3]).dot(x, y - 5, IRON[4]);
    }
    p.rect(0, 18, w, 2, IRON[2]).rect(0, 18, w, 1, IRON[4]).rect(0, 52, w, 2, IRON[2]).rect(0, 52, w, 1, IRON[4]);
    p.done()
}

/// Two posts, and a gate that somebody left open.
pub fn gate(w: i32, words: &str) -> Sprite {
    let h = 156;
    let mut p = pix(w, h);
    let (a, b) = (28, w - 28);
    for x in a..b {
        let u = (x - a) as f32 / (b - a) as f32 * 2.0 - 1.0;
        let y = 42 - ((1.0 - u * u) * 36.0) as i32;
        p.rect(x, y, 1, 2, IRON[3]).rect(x, y + 18, 1, 2, IRON[3]);
        if (x - a) % 14 == 7 {
            p.rect(x, y, 1, 19, IRON[2]).rect(x - 1, y - 4, 3, 4, IRON[3]);
        }
    }
    let l = font::width(words);
    p.rect((w - l) / 2 - 5, 10, l + 10, 13, IRON[1]);
    write(&mut p, (w - l) / 2, 13, words, 0xc8ccd6, 1);
    for (x0, x1, lean) in [(a, a + 26, 5), (b - 40, b, 0)] {
        for x in (x0..x1).step_by(8) {
            let y = 76 - (x - x0) * lean / 26;
            p.rect(x, y, 2, h - y, IRON[2]).rect(x, y, 1, h - y, IRON[3]).rect(x, y - 4, 2, 4, IRON[4]);
        }
        p.rect(x0, 86, x1 - x0, 2, IRON[3]).rect(x0, h - 14, x1 - x0, 2, IRON[3]);
    }
    for x in [2, w - 28] {
        for y in 40..h {
            for i in 0..26 {
                p.dot(x + i, y, ashlar(x + i, y, &STONE, 0.92));
            }
        }
        p.rect(x - 2, 36, 30, 5, STONE[3]).rect(x - 2, 36, 30, 1, STONE[4]).rect(x + 7, 32, 12, 4, STONE[2]).ball(x as f32 + 13.0, 24.0, 10.0, 10.0, &STONE);
        p.rect(x + 24, 41, 2, h - 41, STONE[0]);
    }
    p.done()
}

/// Upright, with or without the lid.
pub fn coffin(open: bool) -> Sprite {
    let mut p = pix(46, 88);
    let six = |g: f32| [(12.0 + g * 0.8, g), (34.0 - g * 0.8, g), (46.0 - g, 24.0), (36.0 - g, 88.0 - g), (10.0 + g, 88.0 - g), (g, 24.0)];
    p.poly_shade(&six(0.0), |x, y| boards(x, y, &WOOD, 1.0, false)).poly_shade(&six(2.6), |x, y| boards(x, y, &BROWN, 0.94, false));
    if open {
        // Quilted, and occupied.
        p.poly_shade(&six(4.6), |x, y| ramp(&CRIMSON, if (x + y) % 9 == 0 || (x - y).rem_euclid(9) == 0 { 0.6 } else { 0.32 }, x, y));
        p.poly_shade(&[(14.0, 37.0), (32.0, 37.0), (36.0, 46.0), (32.0, 82.0), (14.0, 82.0), (10.0, 46.0)], |x, y| ramp(&RUBBER, 0.44 - (x - 23).abs() as f32 * 0.02, x, y));
        p.poly(&[(19.0, 37.0), (27.0, 37.0), (23.0, 50.0)], 0xe4dcd0).poly(&[(8.0, 40.0), (17.0, 30.0), (19.0, 40.0)], CRIMSON[2]).poly(&[(38.0, 40.0), (29.0, 30.0), (27.0, 40.0)], CRIMSON[2]);
        p.ball(23.0, 25.0, 10.0, 9.0, &OLIVE).rect(21, 13, 3, 5, GREEN[1]).rect(17, 23, 4, 3, lit(0xffd040, 255)).rect(25, 23, 4, 3, lit(0xffd040, 255)).rect(18, 30, 10, 1, INK).rect(19, 31, 1, 2, WHITE).rect(26, 31, 1, 2, WHITE);
    } else {
        p.rect(21, 18, 4, 36, BRASS[2]).rect(21, 18, 1, 36, BRASS[4]).rect(14, 28, 18, 4, BRASS[2]).rect(14, 28, 18, 1, BRASS[4]);
        for y in [40, 62] {
            p.rect(5 + y / 20, y, 3, 8, BRASS[3]).rect(38 - y / 20, y, 3, 8, BRASS[3]);
        }
    }
    p.rim(0.66);
    p.done()
}

/// Pipes up to the ceiling, three rows of keys and a stool.
pub fn organ(w: i32, h: i32) -> Sprite {
    let mut p = pix(w, h);
    let c = w / 2;
    for y in 40..h {
        for x in 4..w - 4 {
            p.dot(x, y, boards(x, y, &BROWN, 0.74, false));
        }
    }
    let n = (w - 22) / 11;
    let deck = h - 74;
    for i in 0..n {
        let x = (w - n * 11) / 2 + i * 11 + 1;
        let d = (i as f32 + 0.5 - n as f32 * 0.5).abs() / (n as f32 * 0.5);
        let y = 4 + ((d * PI).sin() * 40.0) as i32;
        p.tube(x, y, 9, deck - y, &BRASS, false).rect(x, y, 9, 2, BRASS[0]).rect(x + 2, deck - 24, 5, 8, BRASS[0]).rect(x + 2, deck - 17, 5, 1, BRASS[4]);
    }
    p.rect(2, deck, w - 4, 7, BROWN[3]).rect(2, deck, w - 4, 1, WOOD[4]).rect(2, deck + 6, w - 4, 1, BROWN[0]);
    for k in 0..3 {
        let (y, half) = (deck + 13 + k * 8, 34 + k * 4);
        p.rect(c - half - 2, y - 1, half * 2 + 4, 8, BROWN[0]).rect(c - half, y, half * 2, 5, WHITE);
        for x in (c - half..c + half).step_by(4) {
            p.rect(x, y, 1, 5, 0x8a8480);
            if (x - c + half) / 4 % 7 != 2 && (x - c + half) / 4 % 7 != 6 {
                p.rect(x + 3, y, 2, 3, INK);
            }
        }
    }
    p.rect(c - 48, deck + 38, 96, 4, BROWN[3]).rect(c - 48, deck + 38, 96, 1, WOOD[4]);
    p.rect(c - 24, h - 22, 48, 6, CRIMSON[2]).rect(c - 24, h - 22, 48, 1, CRIMSON[4]).rect(c - 20, h - 16, 4, 16, BROWN[3]).rect(c + 16, h - 16, 4, 16, BROWN[3]);
    for x in [c - 58, c + 54] {
        p.rect(x, deck - 12, 4, 12, CREAM).rect(x - 3, deck - 2, 10, 2, BRASS[3]).rect(x + 1, deck - 17, 2, 5, FLAME).dot(x + 1, deck - 14, FLAME_HOT);
    }
    // Notes to play from.
    p.rect(c - 18, deck - 22, 17, 20, PAPER[4]).rect(c + 1, deck - 22, 17, 20, PAPER[4]);
    for y in 0..5 {
        p.rect(c - 16, deck - 19 + y * 3, 13, 1, PAPER[1]).rect(c + 3, deck - 19 + y * 3, 13, 1, PAPER[1]);
    }
    p.done()
}

/// Hangs from the middle of its upper edge.
pub fn chandelier(w: i32, chain: i32) -> Sprite {
    let mut p = pix(w, chain + 54);
    let c = w / 2;
    for y in (0..chain + 2).step_by(6) {
        p.rect(c - 2, y, 1, 4, BRASS[2]).rect(c + 1, y, 1, 4, BRASS[1]).rect(c - 1, y - 1, 2, 1, BRASS[3]).rect(c - 1, y + 4, 2, 1, BRASS[2]);
    }
    let base = chain + 30;
    for s in [-1, 1] {
        for k in 1..=3 {
            let far = (w / 2 - 6) * k / 3;
            for i in 0..=24 {
                let u = i as f32 / 24.0;
                let y = base as f32 + (u * PI).sin() * (6.0 + 3.0 * k as f32) - u * 4.0;
                p.rect(c + s * (far as f32 * u) as i32, y as i32, 2, 2, BRASS[if i % 6 < 3 { 3 } else { 2 }]);
            }
            let (x, y) = (c + s * far, base - 5);
            p.rect(x - 5, y, 11, 2, BRASS[3]).rect(x - 5, y, 11, 1, BRASS[4]).rect(x - 2, y - 10, 4, 10, CREAM).rect(x + 1, y - 10, 1, 10, TAN[3]);
            p.rect(x - 1, y - 16, 2, 6, FLAME).rect(x - 1, y - 13, 1, 3, FLAME_HOT);
            p.rect(x, y + 3, 1, 5, GLASS[4]).dot(x, y + 8, GLASS[3]);
        }
    }
    p.ball(c as f32, chain as f32 + 12.0, 6.0, 8.0, &BRASS).tube(c - 3, chain + 18, 6, 16, &BRASS, false).ball(c as f32, base as f32 + 8.0, 9.0, 7.0, &BRASS).rect(c, base + 14, 1, 8, GLASS[4]).rect(c - 1, base + 20, 3, 3, GLASS[3]);
    p.done()
}

/// Three candles on a stand.
pub fn candles() -> Sprite {
    let mut p = pix(34, 52);
    p.tube(15, 16, 4, 32, &BRASS, false).rect(9, 47, 16, 3, BRASS[2]).rect(7, 49, 20, 3, BRASS[3]).rect(7, 49, 20, 1, BRASS[4]);
    for i in 0..=12 {
        let y = 24 - ((i as f32 / 12.0 * PI * 0.5).sin() * 5.0) as i32 + (1.0 - i as f32 / 12.0) as i32 * 4;
        p.rect(17 - i, y, 1, 2, BRASS[3]).rect(17 + i, y, 1, 2, BRASS[2]);
    }
    for (x, y) in [(5, 18), (17, 14), (29, 18)] {
        p.rect(x - 3, y, 7, 2, BRASS[3]).rect(x - 1, y - 8, 3, 8, CREAM).rect(x + 1, y - 8, 1, 8, TAN[3]).rect(x, y - 13, 1, 5, FLAME).dot(x, y - 10, FLAME_HOT).dot(x - 1, y - 10, FLAME);
    }
    p.done()
}

/// Nobody in it. Probably.
pub fn armour() -> Sprite {
    let mut p = pix(48, 90);
    p.tube(39, 6, 3, 82, &WOOD, false).poly(&[(40.5, 0.0), (44.0, 9.0), (37.0, 9.0)], STEEL[4]).poly_shade(&[(41.0, 11.0), (48.0, 8.0), (48.0, 25.0), (41.0, 21.0)], |x, y| ramp(&STEEL, 0.9 - (x - 41) as f32 * 0.07, x, y));
    p.poly(&[(17.0, 6.0), (9.0, 0.0), (3.0, 4.0), (6.0, 13.0), (10.0, 6.0)], CRIMSON[3]).ball(18.0, 14.0, 8.0, 9.0, &STEEL).rect(12, 12, 13, 3, INK).rect(18, 15, 1, 7, STEEL[1]);
    p.ball(18.0, 34.0, 12.0, 13.0, &STEEL).rect(18, 23, 1, 22, STEEL[1]).ball(6.0, 28.0, 5.5, 5.0, &STEEL).ball(30.0, 28.0, 5.5, 5.0, &STEEL);
    p.tube(3, 32, 6, 18, &STEEL, false).ball(6.0, 51.0, 3.5, 3.5, &STEEL).poly_shade(&[(28.0, 32.0), (34.0, 31.0), (42.0, 42.0), (38.0, 47.0)], |x, y| ramp(&STEEL, 0.62, x, y)).ball(40.0, 45.0, 4.0, 3.5, &STEEL);
    p.grad(8, 45, 21, 8, &STEEL, 0.74, 0.3, false);
    for x in [10, 20] {
        p.tube(x, 53, 7, 30, &STEEL, false).ball(x as f32 + 3.5, 66.0, 4.5, 3.5, &STEEL).rect(x - 3, 83, 11, 4, STEEL[2]).rect(x - 3, 83, 11, 1, STEEL[4]);
    }
    p.rect(3, 87, 32, 3, WOOD[1]).rect(3, 87, 32, 1, WOOD[3]);
    p.rim(0.7);
    p.done()
}

pub fn bat(up: bool) -> Sprite {
    let rows: [&str; 8] = if up {
        ["d.....................d", "dd.......d...d.......dd", ".ddd.....ddddd.....ddd.", ".dddddd..drdrd..dddddd.", "..ddddddddddddddddddd..", "...ddddddddddddddddd...", "....d..d.ddddd.d..d....", "..........ddd.........."]
    } else {
        [".........d...d.........", ".........ddddd.........", ".....ddd.drdrd.ddd.....", "..ddddddddddddddddddd..", ".ddddddddddddddddddddd.", "dddd..ddddddddddd..dddd", "dd.....d..ddd..d.....dd", "d.....................d"]
    };
    pix(23, 8).art(0, 0, &[('d', 0x2a2036), ('r', lit(0xff6a4a, 200))], &rows).done()
}

/// Not quite there.
pub fn ghost(seed: i32) -> Sprite {
    let (w, h) = (46, 62);
    let mut p = pix(w, h);
    for y in 0..h {
        for x in 0..w {
            let (fx, fy) = (x as f32 + 0.5 - 23.0, y as f32 + 0.5);
            let half = if fy < 21.0 { (441.0 - (fy - 21.0).powi(2)).max(0.0).sqrt() * 0.86 } else { 18.0 + (fy - 21.0) * 0.08 };
            let hem = h as f32 - 8.0 + ((x + seed * 3) as f32 * 0.55).sin() * 5.0;
            if fx.abs() > half || fy > hem || bayer(x, y) > 0.94 - clamp01((fy - 24.0) / 34.0) * 0.66 {
                continue;
            }
            let edge = fx.abs() > half - 2.0 || fy < 2.0;
            p.dot(x, y, lit(if edge { 0x9cb8e4 } else if fx < -3.0 { 0xe8f4ff } else { 0xc4d8f4 }, 120));
        }
    }
    p.disc(16.5, 21.0, 3.2, 4.8, INK).disc(29.5, 21.0, 3.2, 4.8, INK).disc(23.0, 33.0, 3.4, 5.0, INK);
    p.done()
}

/// Somebody's great-grandfather, in oil.
pub fn portrait(seed: i32) -> Sprite {
    let mut p = pix(44, 56);
    let k = seed.rem_euclid(4);
    let r: &Ramp = [&ORANGE, &GREEN, &TAN, &OLIVE][k as usize];
    p.rect(4, 4, 36, 48, 0x2c2030).shade_disc(22.0, 30.0, 18.0, 24.0, |_, v, (x, y)| ramp(&BROWN, 0.42 - v * 0.24, x, y));
    p.shade_disc(22.0, 56.0, 15.0, 15.0, |u, _, (x, y)| ramp([&PLUM, &CRIMSON, &TEAL, &RUBBER][k as usize], 0.44 - u * 0.2, x, y)).poly(&[(17.0, 40.0), (27.0, 40.0), (22.0, 50.0)], WHITE);
    p.ball(22.0, 28.0, [11.0, 8.0, 9.0, 7.5][k as usize], [9.0, 12.0, 11.0, 12.5][k as usize], r).rect(21, 14, 3, 4, GREEN[1]);
    p.rect(17, 25, 3, 3, INK).rect(25, 25, 3, 3, INK).dot(18, 25, WHITE).dot(26, 25, WHITE);
    match k {
        0 => p.rect(15, 33, 14, 2, BROWN[0]).rect(14, 31, 2, 3, BROWN[0]).rect(28, 31, 2, 3, BROWN[0]),
        1 => p.rect(13, 14, 19, 3, INK).rect(16, 6, 13, 9, INK).rect(16, 12, 13, 2, CRIMSON[2]).rect(18, 34, 8, 1, INK),
        2 => p.disc(26.5, 26.5, 4.0, 4.0, GLASS[3]).rect(25, 25, 3, 3, INK).line(29, 30, 31, 40, BRASS[3]).rect(17, 35, 9, 1, INK),
        _ => p.shade_disc(22.0, 19.0, 11.0, 7.0, |_, v, (x, y)| if v > 0.3 { 0 } else { ramp(&WHITEWASH, 0.7 - v * 0.2, x, y) }).rect(18, 35, 8, 1, CRIMSON[1]),
    };
    for (x, y, w, h) in [(0, 0, 44, 5), (0, 51, 44, 5), (0, 0, 5, 56), (39, 0, 5, 56)] {
        p.grad(x, y, w, h, &BRASS, 0.84, 0.36, h > w);
    }
    p.rect(0, 0, 44, 1, BRASS[4]).rect(4, 4, 36, 1, BRASS[0]).rect(4, 4, 1, 48, BRASS[0]).rect(5, 51, 35, 1, BRASS[4]).rect(16, 52, 12, 3, BRASS[0]);
    p.done()
}

/// Something is cooking.
pub fn cauldron(c: u32) -> Sprite {
    let mut p = pix(64, 66);
    p.tube(8, 58, 48, 5, &BROWN, true).tube(14, 54, 36, 5, &WOOD, true);
    for (x, h) in [(16, 8), (23, 13), (31, 10), (38, 14), (46, 7)] {
        p.poly(&[(x as f32 - 4.0, 60.0), (x as f32, 60.0 - h as f32), (x as f32 + 4.0, 60.0)], FLAME).rect(x - 1, 56, 2, 4, FLAME_HOT);
    }
    p.ball(32.0, 34.0, 26.0, 20.0, &IRON).rect(6, 14, 52, 6, IRON[2]).rect(6, 14, 52, 1, IRON[4]).rect(6, 19, 52, 1, IRON[0]);
    p.rect(9, 10, 46, 4, lit(c, 220)).ball(18.0, 10.0, 5.0, 5.0, &[dim(c, 0.6), dim(c, 0.8), c, mix(c, 0xffffff, 0.3), mix(c, 0xffffff, 0.7)]).ball(38.0, 9.0, 7.0, 6.0, &[dim(c, 0.6), dim(c, 0.8), c, mix(c, 0xffffff, 0.3), mix(c, 0xffffff, 0.7)]);
    p.rect(2, 22, 5, 9, IRON[1]).rect(57, 22, 5, 9, IRON[1]).tube(12, 50, 5, 12, &IRON, false).tube(47, 50, 5, 12, &IRON, false).line(50, 12, 60, 0, WOOD[3]).line(51, 12, 61, 0, WOOD[2]);
    p.done()
}

/// Coloured glass in lead, with a point at the top.
pub fn stained(w: i32, h: i32, seed: i32) -> Sprite {
    let mut p = pix(w, h);
    let (fw, spring) = (w as f32, w as f32 * 0.87);
    let inside = |x: f32, y: f32, g: f32| {
        if y >= spring {
            x > g && x < fw - g && y < h as f32 - g
        } else {
            let dy = spring - y;
            (x - fw).span(dy) < fw - g && x.span(dy) < fw - g
        }
    };
    let hues = [0xd8483a, 0x3a78d0, 0xf0b83c, 0x3aa86a, 0xa05ac8, 0xf08038];
    for y in 0..h {
        for x in 0..w {
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            if !inside(fx, fy, 0.0) {
                continue;
            }
            if !inside(fx, fy, 5.0) {
                p.dot(x, y, ramp(&STONE, if inside(fx, fy, 1.0) { 0.62 } else { 0.9 } - if inside(fx, fy, 4.0) { 0.4 } else { 0.0 }, x, y));
                continue;
            }
            // The same on both sides.
            let u = (x - w / 2).abs();
            let round = (fx - fw * 0.5).span(fy - spring);
            let rose = fw * 0.3;
            let c = if round < rose {
                let a = ((fy - spring).atan2(fx - fw * 0.5) / TAU + 1.0) * 8.0;
                if (round - rose * 0.42).abs() < 0.8 || (rose - round) < 1.2 || a.fract() < 0.1 && round > rose * 0.42 { INK } else if round < rose * 0.42 { hues[2] } else { hues[(a as usize + seed as usize) % 2] }
            } else if (u + y).rem_euclid(13) == 0 || (u - y).rem_euclid(13) == 0 || u == 0 {
                INK
            } else {
                hues[(hash2((u + y).div_euclid(13), (u - y).div_euclid(13), seed as u32 + 2141) * 5.99) as usize]
            };
            p.dot(x, y, if c == INK { 0x1c1828 } else { lit(mix(c, 0xffffff, (hash2(x / 3, y / 3, 2143) - 0.3).max(0.0) * 0.3), 150) });
        }
    }
    p.done()
}

/// The curved lid of a tower or a gate: solid stone with a hole below it.
pub fn archway(w: i32, h: i32, r: &Ramp, dark: u32) -> Sprite {
    let mut p = pix(w, h);
    let (c, rad) = (w as f32 * 0.5, w as f32 * 0.5);
    for y in 0..h {
        for x in 0..w {
            let (fx, fy) = (x as f32 + 0.5 - c, y as f32 + 0.5);
            let d = if fy < rad { fx.span(fy - rad) } else { fx.abs() };
            if d >= rad {
                continue;
            }
            if d < rad - 11.0 {
                p.dot(x, y, dim(dark, 1.0 - (rad - 11.0 - d).min(8.0) * 0.03));
                continue;
            }
            // Wedges around the bow, blocks below it.
            let seam = if fy < rad { ((fx.atan2(rad - fy) / PI + 0.5) * w as f32 / 9.0).fract() < 0.12 } else { y % 14 == 0 };
            let t = 0.64 - if seam { 0.34 } else { 0.0 } + if d > rad - 1.2 { 0.2 } else if d < rad - 10.0 { -0.3 } else { (hash2(x / 3, y / 3, 2147) - 0.5) * 0.14 };
            p.dot(x, y, ramp(r, t, x, y));
        }
    }
    p.done()
}

// ---- knights -----------------------------------------------------------------------------

/// Hangs from its rod. 0 a pumpkin, 1 a crown, 2 a cross.
pub fn banner(h: i32, r: &Ramp, what: i32) -> Sprite {
    let w = 40;
    let mut p = pix(w, h);
    for y in 3..h {
        for x in 4..w - 4 {
            let d = (x * 2 - w + 1).abs() / 2;
            if y > h - 13 + d * 12 / 16 {
                continue;
            }
            let fold = (x as f32 * 0.52 + y as f32 * 0.02).sin() * 0.13 - (y == 5) as u32 as f32 * 0.2;
            p.dot(x, y, ramp(if x < 7 || x >= w - 7 { &GOLD } else { r }, 0.56 + fold, x, y));
        }
    }
    p.tube(0, 0, w, 4, &WOOD, true).rect(0, 0, 2, 4, BRASS[3]).rect(w - 2, 0, 2, 4, BRASS[3]);
    let (c, y) = (w / 2, h * 2 / 5);
    match what.rem_euclid(3) {
        0 => p.ball(c as f32, y as f32, 9.0, 7.5, &GOLD).rect(c - 1, y - 11, 3, 4, GOLD[1]).rect(c - 5, y - 2, 3, 2, r[0]).rect(c + 2, y - 2, 3, 2, r[0]).rect(c - 4, y + 3, 8, 1, r[0]),
        1 => p.poly(&[(c as f32 - 9.0, y as f32 + 6.0), (c as f32 - 10.0, y as f32 - 6.0), (c as f32 - 4.0, y as f32), (c as f32, y as f32 - 9.0), (c as f32 + 4.0, y as f32), (c as f32 + 10.0, y as f32 - 6.0), (c as f32 + 9.0, y as f32 + 6.0)], GOLD[3]).rect(c - 9, y + 4, 18, 3, GOLD[2]).rect(c - 1, y + 5, 2, 2, r[1]),
        _ => p.rect(c - 2, y - 12, 5, 26, GOLD[3]).rect(c - 9, y - 5, 19, 5, GOLD[3]).rect(c - 2, y - 12, 1, 26, GOLD[4]),
    };
    p.done()
}

pub fn throne() -> Sprite {
    let mut p = pix(66, 104);
    p.grad(12, 12, 42, 86, &GOLD, 0.8, 0.36, false).poly(&[(12.0, 13.0), (33.0, 0.0), (54.0, 13.0)], GOLD[3]).ball(33.0, 7.0, 5.0, 4.5, &CRIMSON);
    for x in [12, 50] {
        p.tube(x, 10, 5, 90, &GOLD, false).ball(x as f32 + 2.5, 8.0, 4.0, 4.0, &GOLD);
    }
    p.poly_shade(&[(19.0, 20.0), (47.0, 20.0), (47.0, 62.0), (19.0, 62.0)], |x, y| ramp(&CRIMSON, if (x + y) % 11 == 0 || (x - y).rem_euclid(11) == 0 { 0.3 } else { 0.6 - (x - 33).abs() as f32 * 0.012 }, x, y));
    p.grad(8, 62, 50, 9, &CRIMSON, 0.84, 0.4, false).rect(8, 70, 50, 2, CRIMSON[0]);
    for x in [2, 54] {
        p.tube(x, 50, 10, 6, &GOLD, true).tube(x + 2, 56, 6, 42, &GOLD, false).ball(x as f32 + 5.0, 52.0, 5.0, 4.5, &GOLD);
    }
    p.rect(4, 72, 58, 5, GOLD[2]).rect(4, 72, 58, 1, GOLD[4]).rect(0, 98, 66, 6, ASHLAR[2]).rect(0, 98, 66, 1, ASHLAR[4]);
    p.done()
}

/// Throws whatever one puts into the sling.
pub fn trebuchet() -> Sprite {
    let mut p = pix(250, 200);
    let beam = |p: &mut Pix, x0: f32, y0: f32, x1: f32, y1: f32, wide: f32| {
        let d = v2(x1 - x0, y1 - y0).norm();
        let n = v2(-d.y, d.x) * (wide * 0.5);
        p.poly_shade(&[(x0 + n.x, y0 + n.y), (x1 + n.x, y1 + n.y), (x1 - n.x, y1 - n.y), (x0 - n.x, y0 - n.y)], |x, y| {
            let side = ((x as f32 - x0) * n.x + (y as f32 - y0) * n.y) / (wide * 0.5 * wide * 0.5);
            ramp(&WOOD, 0.5 + side * 0.24 * -n.y.signum() + (hash2(x / 7, y / 7, 2151) - 0.5) * 0.16, x, y)
        });
    };
    // The far side, the arm, then the near side.
    beam(&mut p, 118.0, 74.0, 62.0, 190.0, 8.0);
    beam(&mut p, 118.0, 74.0, 176.0, 190.0, 8.0);
    beam(&mut p, 186.0, 34.0, 12.0, 162.0, 9.0);
    p.rect(166, 40, 44, 42, WOOD[1]).grad(168, 42, 40, 38, &WOOD, 0.7, 0.3, false).rect(166, 50, 44, 3, IRON[2]).rect(166, 70, 44, 3, IRON[2]).rect(166, 50, 44, 1, IRON[4]).rect(166, 70, 44, 1, IRON[4]);
    for (x, y) in [(174, 38), (184, 35), (194, 37), (201, 39)] {
        p.ball(x as f32, y as f32, 6.0, 5.0, &STONE);
    }
    p.line(12, 162, 30, 186, TAN[2]).line(13, 162, 46, 186, TAN[2]).ball(39.0, 185.0, 9.0, 8.0, &STONE);
    beam(&mut p, 122.0, 70.0, 74.0, 192.0, 9.0);
    beam(&mut p, 122.0, 70.0, 168.0, 192.0, 9.0);
    beam(&mut p, 90.0, 150.0, 156.0, 150.0, 7.0);
    p.disc(122.0, 72.0, 8.0, 8.0, IRON[1]).disc(122.0, 72.0, 5.0, 5.0, IRON[3]).disc(122.0, 72.0, 2.0, 2.0, IRON[1]);
    p.tube(50, 186, 150, 8, &WOOD, true);
    for x in [70, 122, 176] {
        p.disc(x as f32, 188.0, 12.0, 12.0, WOOD[0]).disc(x as f32, 188.0, 10.0, 10.0, WOOD[2]).disc(x as f32, 188.0, 3.0, 3.0, IRON[3]).rect(x - 10, 187, 20, 2, WOOD[1]).rect(x - 1, 178, 2, 20, WOOD[1]);
    }
    p.done()
}

/// The bars that come down behind one.
pub fn portcullis(w: i32, h: i32) -> Sprite {
    let mut p = pix(w, h);
    for x in (3..w - 3).step_by(14) {
        p.rect(x, 0, 5, h - 8, IRON[2]).rect(x, 0, 1, h - 8, IRON[4]).rect(x + 4, 0, 1, h - 8, IRON[0]).poly(&[(x as f32, h as f32 - 8.0), (x as f32 + 5.0, h as f32 - 8.0), (x as f32 + 2.5, h as f32)], IRON[3]);
    }
    for y in (6..h - 10).step_by(16) {
        p.rect(0, y, w, 5, IRON[2]).rect(0, y, w, 1, IRON[4]).rect(0, y + 4, w, 1, IRON[0]);
        for x in (5..w - 3).step_by(14) {
            p.dot(x, y + 2, IRON[4]);
        }
    }
    p.done()
}

/// Swords, axes and a mace, ready to go.
pub fn arms(w: i32, seed: i32) -> Sprite {
    let mut p = pix(w, 86);
    for y in [20, 58] {
        p.tube(0, y, w, 6, &WOOD, true);
    }
    p.tube(2, 8, 5, 78, &WOOD, false).tube(w - 7, 8, 5, 78, &WOOD, false);
    for (i, x) in (18..w - 10).step_by(17).enumerate() {
        match (i as i32 + seed).rem_euclid(4) {
            0 => p.rect(x - 1, 12, 4, 46, STEEL[3]).rect(x - 1, 12, 1, 46, STEEL[4]).rect(x + 1, 14, 1, 42, STEEL[1]).rect(x, 8, 2, 4, STEEL[4]).rect(x - 5, 58, 12, 3, BRASS[3]).rect(x, 61, 2, 9, BROWN[2]).rect(x - 1, 70, 4, 3, BRASS[3]),
            1 => p.tube(x, 10, 3, 66, &WOOD, false).poly_shade(&[(x as f32 - 9.0, 8.0), (x as f32, 13.0), (x as f32, 24.0), (x as f32 - 9.0, 30.0)], |a, b| ramp(&STEEL, 0.5 + (x - a) as f32 * 0.05, a, b)),
            2 => p.tube(x, 24, 3, 52, &WOOD, false).ball(x as f32 + 1.5, 18.0, 6.5, 6.5, &IRON).rect(x - 7, 17, 2, 2, IRON[4]).rect(x + 8, 17, 2, 2, IRON[3]).rect(x + 1, 9, 2, 3, IRON[4]).rect(x + 1, 24, 2, 2, IRON[3]),
            _ => p.tube(x, 6, 3, 74, &WOOD, false).poly(&[(x as f32 - 2.0, 10.0), (x as f32 + 1.5, 0.0), (x as f32 + 5.0, 10.0)], STEEL[4]),
        };
    }
    p.done()
}

/// Two swords behind a shield.
pub fn shield(r: &Ramp) -> Sprite {
    let mut p = pix(44, 44);
    for (x0, x1) in [(3, 40), (40, 3)] {
        for k in 0..3 {
            p.line(x0 + k, 2, x1 + k, 38, STEEL[4 - k as usize]);
        }
    }
    p.rect(2, 34, 9, 3, BRASS[3]).rect(33, 34, 9, 3, BRASS[3]);
    p.poly_shade(&[(9.0, 8.0), (35.0, 8.0), (35.0, 24.0), (22.0, 42.0), (9.0, 24.0)], |x, y| ramp(&STEEL, 0.8 - (x - 9) as f32 * 0.014, x, y));
    p.poly_shade(&[(12.0, 11.0), (32.0, 11.0), (32.0, 23.0), (22.0, 38.0), (12.0, 23.0)], |x, y| ramp(if (x < 22) == (y < 23) { r } else { &WHITEWASH }, 0.62 - (x - 12) as f32 * 0.01, x, y));
    p.done()
}

/// Bars from floor to ceiling, and a door in them.
pub fn cell(w: i32, h: i32) -> Sprite {
    let mut p = pix(w, h);
    for x in (2..w - 2).step_by(12) {
        p.rect(x, 0, 3, h, IRON[2]).rect(x, 0, 1, h, IRON[4]);
    }
    for y in [2, h / 2, h - 7] {
        p.rect(0, y, w, 4, IRON[2]).rect(0, y, w, 1, IRON[4]).rect(0, y + 3, w, 1, IRON[0]);
    }
    let x = w / 2 - 22;
    p.rect(x, 14, 3, h - 14, IRON[3]).rect(x + 44, 14, 3, h - 14, IRON[3]).rect(x, 12, 47, 3, IRON[3]).rect(x, 12, 47, 1, IRON[4]).rect(x + 34, h / 2 - 7, 12, 17, IRON[1]).rect(x + 34, h / 2 - 7, 12, 1, IRON[4]).rect(x + 39, h / 2 - 2, 3, 5, INK);
    p.done()
}

/// Hangs from the ceiling. Somebody has been in it for a while.
pub fn gibbet(chain: i32) -> Sprite {
    let mut p = pix(46, chain + 86);
    for y in (0..chain).step_by(6) {
        p.rect(21, y, 1, 4, IRON[3]).rect(24, y, 1, 4, IRON[2]).rect(22, y + 4, 2, 2, IRON[3]);
    }
    let t = chain;
    p.ball(23.0, t as f32 + 68.0, 8.0, 7.0, &BONE).rect(18, t + 66, 3, 3, INK).rect(24, t + 66, 3, 3, INK).rect(14, t + 74, 20, 3, BONE[2]).rect(20, t + 60, 3, 3, GREEN[0]);
    for (i, u) in [-1.0f32, -0.6, -0.2, 0.2, 0.6, 1.0].into_iter().enumerate() {
        for y in 0..80 {
            let half = if y < 22 { (y as f32 / 22.0 * PI * 0.5).sin() * 20.0 } else { 20.0 };
            p.rect((22.0 + u * half) as i32, t + y, 2, 1, IRON[if i % 2 == 0 { 3 } else { 2 }]);
        }
    }
    p.rect(2, t + 22, 42, 3, IRON[3]).rect(2, t + 48, 42, 3, IRON[3]).rect(0, t + 78, 46, 6, IRON[2]).rect(0, t + 78, 46, 1, IRON[4]);
    p.done()
}

/// For those who picked flowers in the king's garden.
pub fn pillory() -> Sprite {
    let mut p = pix(70, 80);
    p.tube(30, 18, 10, 56, &WOOD, false).rect(16, 72, 38, 8, WOOD[1]).rect(16, 72, 38, 1, WOOD[3]);
    p.grad(2, 8, 66, 20, &WOOD, 0.74, 0.36, false).rect(2, 17, 66, 2, WOOD[0]).disc(35.0, 18.0, 7.0, 6.0, INK).disc(14.0, 18.0, 4.0, 4.0, INK).disc(56.0, 18.0, 4.0, 4.0, INK).rect(0, 10, 4, 16, IRON[2]).rect(66, 10, 4, 16, IRON[2]).rect(0, 10, 4, 1, IRON[4]).rect(66, 10, 4, 1, IRON[4]);
    p.done()
}

/// On an iron arm. The flame itself is up to somebody else.
pub fn wall_torch() -> Sprite {
    let mut p = pix(16, 34);
    p.poly_shade(&[(3.0, 12.0), (13.0, 12.0), (10.0, 34.0), (6.0, 34.0)], |x, y| ramp(&WOOD, 0.6 - (x - 3) as f32 * 0.04, x, y)).rect(2, 12, 12, 3, IRON[3]).rect(3, 20, 10, 2, IRON[2]);
    p.poly(&[(3.0, 13.0), (5.0, 5.0), (8.0, 0.0), (11.0, 6.0), (13.0, 13.0)], lit(0xff8a2a, 255)).poly(&[(5.0, 13.0), (7.0, 6.0), (9.0, 5.0), (11.0, 13.0)], FLAME).rect(7, 9, 2, 4, FLAME_HOT);
    p.done()
}

/// Stones, logs and a pot over them.
pub fn campfire() -> Sprite {
    let mut p = pix(74, 66);
    p.line(10, 64, 38, 4, WOOD[2]).line(11, 64, 39, 4, WOOD[3]).line(64, 64, 36, 4, WOOD[2]).line(63, 64, 35, 4, WOOD[1]).rect(37, 6, 1, 18, IRON[3]);
    p.ball(37.0, 32.0, 11.0, 9.0, &IRON).rect(25, 23, 24, 3, IRON[3]).rect(27, 22, 20, 1, TAN[3]);
    for (x, h) in [(28, 10), (34, 17), (40, 14), (46, 9)] {
        p.poly(&[(x as f32 - 4.0, 60.0), (x as f32, 60.0 - h as f32), (x as f32 + 4.0, 60.0)], lit(0xff9a30, 255)).rect(x - 1, 55, 2, 5, FLAME_HOT);
    }
    p.tube(22, 56, 30, 5, &BROWN, true);
    for x in [16, 25, 34, 43, 52, 58] {
        p.ball(x as f32, 62.0, 5.0, 4.0, &STONE);
    }
    p.done()
}

/// A long table with far too much on it.
pub fn feast(w: i32) -> Sprite {
    let mut p = pix(w, 66);
    p.grad(0, 32, w, 6, &WOOD, 0.9, 0.5, false).rect(0, 32, w, 1, WOOD[4]);
    for x in 0..w {
        let drop = 10 + ((x as f32 * 0.22).sin() * 3.0) as i32;
        p.rect(x, 36, 1, drop, if x % 16 < 8 { WHITEWASH[3] } else { WHITEWASH[4] }).dot(x, 36 + drop, CRIMSON[3]);
    }
    for x in [10, w / 2 - 4, w - 18] {
        p.tube(x, 38, 8, 28, &WOOD, false);
    }
    for (i, x) in (14..w - 12).step_by(30).enumerate() {
        match i % 5 {
            0 => p.ball(x as f32, 25.0, 11.0, 7.0, &TAN).ball(x as f32 + 11.0, 22.0, 4.0, 3.0, &TAN).rect(x - 14, 31, 30, 2, STEEL[3]),
            1 => p.tube(x - 3, 18, 7, 14, &BRASS, false).rect(x - 5, 16, 11, 3, BRASS[3]).rect(x - 4, 15, 9, 2, CRIMSON[2]),
            2 => p.ball(x as f32 - 5.0, 28.0, 4.0, 4.0, &CRIMSON).ball(x as f32 + 4.0, 28.0, 4.0, 4.0, &GREEN).ball(x as f32, 22.0, 4.0, 4.0, &ORANGE).rect(x - 10, 31, 20, 2, BRASS[3]),
            3 => p.rect(x - 1, 14, 3, 18, CREAM).rect(x, 9, 1, 5, FLAME).rect(x - 5, 30, 11, 2, BRASS[3]),
            _ => p.poly_shade(&[(x as f32 - 11.0, 32.0), (x as f32 - 11.0, 24.0), (x as f32 + 11.0, 20.0), (x as f32 + 11.0, 32.0)], |a, b| ramp(&STRAW, 0.8 - (b - 20) as f32 * 0.03, a, b)).disc(x as f32 + 2.0, 28.0, 2.0, 2.0, STRAW[1]).disc(x as f32 - 6.0, 28.5, 1.5, 1.5, STRAW[1]),
        };
    }
    p.done()
}

// ---- the jungle --------------------------------------------------------------------------

/// Bends to one side, with fronds on top.
pub fn palm(h: i32, seed: i32) -> Sprite {
    let w = h * 9 / 10 + 40;
    let mut p = pix(w, h);
    let lean = (hash2(seed, 1, 2161) - 0.5) * h as f32 * 0.36;
    let crown = h as f32 * 0.27;
    let (cx, foot) = (w as f32 * 0.5 - lean * 0.5, h as f32);
    let at = |t: f32| v2(cx + lean * t * t, foot - (foot - crown) * t);
    for i in 0..(h - crown as i32) * 2 {
        let t = i as f32 / ((h - crown as i32) * 2) as f32;
        let q = at(t);
        let half = lerp(h as f32 * 0.04 + 1.5, h as f32 * 0.02 + 1.0, t);
        let ring = (t * h as f32 / 5.0).fract();
        for x in (q.x - half) as i32..=(q.x + half) as i32 {
            let u = (x as f32 + 0.5 - q.x) / half;
            p.dot(x, q.y as i32, ramp(&BROWN, 0.74 - (u + 0.3).abs() * 0.4 - if ring < 0.24 { 0.26 } else { 0.0 }, x, q.y as i32));
        }
    }
    let top = at(1.0);
    for k in 0..9 {
        let side = if k % 2 == 0 { 1.0 } else { -1.0 };
        let reach = h as f32 * (0.3 + 0.16 * hash2(k, seed, 2163));
        let rise = h as f32 * (0.26 - 0.055 * (k / 2) as f32) * 0.9;
        let drop = h as f32 * (0.1 + 0.06 * (k / 2) as f32);
        for i in 0..=48 {
            let t = i as f32 / 48.0;
            let q = v2(top.x + side * reach * t, top.y - rise * (t * PI * 0.5).sin() + (rise + drop) * t * t);
            // Leaflets hang down on both sides of the rib.
            let l = (h as f32 * 0.09 * (t * PI).sin().max(0.12)) as i32;
            for j in 0..=l {
                let c = ramp(&JUNGLE, 0.82 - j as f32 / (l + 1) as f32 * 0.5 - (k / 3) as f32 * 0.12, q.x as i32, q.y as i32 + j);
                if (i + j / 3) % 3 != 0 || j < 2 {
                    p.dot((q.x + side * j as f32 * 0.3) as i32, q.y as i32 + j, c);
                }
            }
            p.dot(q.x as i32, q.y as i32, JUNGLE[4]);
        }
    }
    for d in [-5.0, 1.0, 6.0] {
        p.ball(top.x + d, top.y + 5.0, 3.6, 3.8, &BROWN);
    }
    p.done()
}

/// Large leaves for the very front.
pub fn thicket(w: i32, h: i32, seed: i32) -> Sprite {
    let mut p = pix(w, h);
    for k in 0..(w / 14).max(4) {
        let x0 = w as f32 * (0.26 + 0.48 * hash2(k, seed, 2171));
        let ang = -PI * 0.5 + (x0 / w as f32 - 0.5) * 2.4 + (hash2(k, seed, 2173) - 0.5) * 0.6;
        let l = h as f32 * (0.6 + 0.36 * hash2(k, seed, 2177));
        let (d, fat) = (V2::from_ang(ang), l * 0.17);
        let side = v2(-d.y, d.x);
        let t0 = 0.36 + hash2(k, seed, 2179) * 0.3;
        for i in 0..=(l * 1.4) as i32 {
            let t = i as f32 / (l * 1.4);
            let q = v2(x0, h as f32) + d * (l * t) + v2(0.0, l * 0.24 * t * t);
            let half = (t * PI).sin().max(0.0).powf(0.8) * fat + 0.8;
            for j in -(half as i32)..=half as i32 {
                let c = q + side * j as f32;
                let rib = j == 0 || (i + j.abs() * 2) % 9 == 0;
                p.dot(c.x as i32, c.y as i32, ramp(&JUNGLE, t0 + if j < 0 { 0.14 } else { -0.08 } + if rib { 0.24 } else { 0.0 }, c.x as i32, c.y as i32));
            }
        }
    }
    p.done()
}

/// It has been looking that way for a thousand years.
pub fn stone_head(h: i32) -> Sprite {
    let w = h * 9 / 10;
    let mut p = pix(w, h);
    let f = h as f32;
    let tone = |x: i32, y: i32| (noise2(x as f32 * 0.07, y as f32 * 0.07, 2181) - 0.5) * 0.36;
    let c = w as f32 * 0.5;
    p.shade_disc(c, f * 0.5, w as f32 * 0.48, f * 0.5, |u, v, (x, y)| ramp(&MOSSY, 0.66 - u * 0.26 - v * 0.16 + tone(x, y), x, y));
    p.poly_shade(&[(w as f32 * 0.08, f * 0.62), (w as f32 * 0.92, f * 0.62), (w as f32 * 0.86, f), (w as f32 * 0.14, f)], |x, y| ramp(&MOSSY, 0.56 - (x as f32 - c) / c * 0.26 + tone(x, y), x, y));
    // A band around the forehead.
    for y in (f * 0.14) as i32..(f * 0.3) as i32 {
        for x in 0..w {
            if p.s.get(x, y) != 0 {
                let zig = ((x / 5) % 2 == 0) == ((y - (f * 0.14) as i32) / 5 % 2 == 0);
                p.dot(x, y, ramp(&MOSSY, if zig { 0.36 } else { 0.7 } + tone(x, y) * 0.5, x, y));
            }
        }
    }
    for s in [-1.0, 1.0] {
        let ex = c + s * w as f32 * 0.22;
        p.disc(ex, f * 0.43, w as f32 * 0.13, f * 0.065, MOSSY[0]).shade_disc(ex, f * 0.445, w as f32 * 0.1, f * 0.05, |_, v, (x, y)| ramp(&MOSSY, 0.62 - v * 0.2, x, y)).disc(ex, f * 0.45, w as f32 * 0.035, f * 0.035, MOSSY[0]);
        p.rect((ex - w as f32 * 0.15) as i32, (f * 0.34) as i32, (w as f32 * 0.3) as i32, (f * 0.03) as i32 + 1, MOSSY[3]);
    }
    p.poly_shade(&[(c - w as f32 * 0.05, f * 0.4), (c + w as f32 * 0.05, f * 0.4), (c + w as f32 * 0.13, f * 0.62), (c - w as f32 * 0.13, f * 0.62)], |x, y| ramp(&MOSSY, 0.76 - (x as f32 - c) / c * 0.7, x, y)).rect((c - w as f32 * 0.12) as i32, (f * 0.62) as i32, (w as f32 * 0.24) as i32, 2, MOSSY[0]);
    p.disc(c, f * 0.76, w as f32 * 0.24, f * 0.075, MOSSY[0]).rect((c - w as f32 * 0.2) as i32, (f * 0.72) as i32, (w as f32 * 0.4) as i32, (f * 0.035) as i32, MOSSY[3]);
    for i in 0..5 {
        p.rect((c - w as f32 * 0.17) as i32 + i * w * 7 / 100, (f * 0.75) as i32, w * 5 / 100, (f * 0.04) as i32, MOSSY[4]);
    }
    // Moss runs down from the top.
    for x in 0..w {
        let l = (noise2(x as f32 * 0.12, 0.0, 2183) * f * 0.3) as i32;
        for y in 0..l {
            if p.s.get(x, y) != 0 && bayer(x, y) > y as f32 / l as f32 * 0.8 {
                p.dot(x, y, ramp(&JUNGLE, 0.44 + hash2(x, y, 2187) * 0.3, x, y));
            }
        }
    }
    p.done()
}

/// Faces on top of faces.
pub fn totem(n: i32) -> Sprite {
    let mut p = pix(70, n * 46 + 14);
    for k in 0..n {
        let y = 14 + k * 46;
        let r: &Ramp = [&ORANGE, &TEAL, &CRIMSON, &STRAW][k as usize % 4];
        p.grad(16, y, 38, 45, &WOOD, 0.74, 0.34, true).grad(16, y + 2, 38, 8, r, 0.8, 0.5, true).rect(16, y + 44, 38, 2, WOOD[0]);
        for s in [0, 1] {
            let x = 21 + s * 18;
            p.disc(x as f32 + 5.0, y as f32 + 19.0, 6.0, 5.5, WHITE).disc(x as f32 + 5.0, y as f32 + 19.0, 3.0, 3.0, INK).rect(x - 1, y + 12, 12, 2, WOOD[0]);
        }
        p.poly(&[(35.0, y as f32 + 18.0), (40.0, y as f32 + 30.0), (30.0, y as f32 + 30.0)], r[3]).rect(23, y + 33, 24, 8, INK);
        for i in 0..4 {
            p.rect(24 + i * 6, y + 33, 4, 3, WHITE).rect(26 + i * 6, y + 38, 4, 3, WHITE);
        }
        if k % 2 == 0 {
            p.poly_shade(&[(16.0, y as f32 + 12.0), (16.0, y as f32 + 26.0), (0.0, y as f32 + 6.0)], |x, y| ramp(r, 0.6, x, y)).poly_shade(&[(54.0, y as f32 + 12.0), (54.0, y as f32 + 26.0), (70.0, y as f32 + 6.0)], |x, y| ramp(r, 0.4, x, y));
        }
    }
    for (i, x) in [20, 28, 35, 42, 50].into_iter().enumerate() {
        p.poly(&[(x as f32 - 4.0, 15.0), (x as f32, [5.0, 1.0, 0.0, 1.0, 5.0][i]), (x as f32 + 4.0, 15.0)], [CRIMSON[3], STRAW[3], TEAL[3], STRAW[3], CRIMSON[3]][i]);
    }
    p.done()
}

/// Do not touch.
pub fn idol() -> Sprite {
    let mut p = pix(60, 92);
    p.poly_shade(&[(8.0, 92.0), (14.0, 58.0), (46.0, 58.0), (52.0, 92.0)], |x, y| glyphs(x, y, &MOSSY, 1.1)).rect(8, 54, 44, 6, MOSSY[3]).rect(8, 54, 44, 1, MOSSY[4]).rect(8, 59, 44, 1, MOSSY[0]);
    let shine = |r: &Ramp| r.map(|c| lit(c, 90));
    let g = shine(&GOLD);
    p.ball(30.0, 40.0, 17.0, 14.0, &g).ball(30.0, 40.0, 9.0, 14.0, &g).rect(28, 18, 5, 9, g[2]).rect(28, 18, 2, 9, g[4]);
    p.poly(&[(20.0, 38.0), (24.0, 32.0), (28.0, 38.0)], INK).poly(&[(32.0, 38.0), (36.0, 32.0), (40.0, 38.0)], INK).rect(22, 43, 17, 4, INK);
    for i in 0..4 {
        p.rect(23 + i * 4, 43, 2, 2, g[4]);
    }
    for i in 0..5 {
        let a = PI * (0.16 + 0.17 * i as f32);
        p.line(30 - (a.cos() * 21.0) as i32, 38 - (a.sin() * 21.0) as i32, 30 - (a.cos() * 30.0) as i32, 38 - (a.sin() * 30.0) as i32, g[3]);
    }
    p.done()
}

/// They used to come out faster.
pub fn spikes(w: i32, h: i32) -> Sprite {
    let mut p = pix(w, h);
    for (i, x) in (0..w - 10).step_by(12).enumerate() {
        let top = (i % 2) as f32 * h as f32 * 0.2;
        p.poly_shade(&[(x as f32, h as f32), (x as f32 + 6.0, top), (x as f32 + 12.0, h as f32)], |a, b| {
            let tip = (b as f32 - top) / (h as f32 - top);
            if tip < 0.24 { ramp(&CRIMSON, 0.4, a, b) } else { ramp(&STEEL, 0.86 - (a - x) as f32 * 0.07, a, b) }
        });
    }
    p.rect(0, h - 4, w, 4, IRON[1]).rect(0, h - 4, w, 1, IRON[3]);
    p.done()
}

pub fn parrot(up: bool) -> Sprite {
    let rows: [&str; 11] = if up {
        [".....b..............", "....bb....b.........", "....ybb..bb.........", "....yrbb.bb...rr....", ".....rrbbbb..rrrrw..", ".....rrrrbbrrrrrkww.", "bb...rrrrrrrrrrrww..", ".bbyyrrrrrrrrrr.....", "...bbyrrrrrrr.......", ".....bbrrr..........", "...................."]
    } else {
        ["....................", "..............rr....", ".............rrrrw..", "bb...rrrrrrrrrrrkww.", ".bbyyrrrrrrrrrrrww..", "...bbyrrrbbbrrr.....", ".....bbrrbbbbr......", ".......yybbbb.......", ".......yrrbb........", "........yrb.........", ".........b.........."]
    };
    pix(20, 11).art(0, 0, &[('r', CRIMSON[3]), ('b', BLUE[3]), ('y', STRAW[3]), ('w', WHITE), ('k', INK)], &rows).done()
}

/// Four posts and a roof of leaves.
pub fn leaf_hut(w: i32, h: i32) -> Sprite {
    let mut p = pix(w, h);
    let eave = h * 5 / 11;
    for x in [w / 7, w / 3, w * 2 / 3 - 5, w * 6 / 7 - 5] {
        p.tube(x, eave - 6, 5, h - eave + 6, &WOOD, false);
    }
    for y in eave..h - 22 {
        for x in w / 7 + 5..w * 6 / 7 - 5 {
            if !(w / 2 - 15..w / 2 + 15).contains(&x) {
                let weave = (x / 4 + y / 4) % 2 == 0;
                p.dot(x, y, ramp(&STRAW, if weave { 0.42 } else { 0.24 } - if y < eave + 8 { 0.16 } else { 0.0 }, x, y));
            }
        }
    }
    p.tube(w / 12, h - 24, w * 5 / 6, 5, &WOOD, true);
    let c = w as f32 * 0.5;
    for y in 0..eave + 6 {
        let t = y as f32 / eave as f32;
        for x in 0..w {
            let u = (x as f32 + 0.5 - c).abs();
            let edge = c * (0.1 + 0.9 * t) + (hash2(x / 3, y / 6, 2191) - 0.5) * 7.0;
            let row = (y as f32 / 9.0).fract();
            if u < edge && y as f32 <= eave as f32 + hash2(x / 2, 0, 2193) * 6.0 {
                p.dot(x, y, ramp(&STRAW, 0.44 + row * 0.34 - (x as f32 - c) / c * 0.14 + (hash2(x / 2, y / 9, 2197) - 0.5) * 0.3, x, y));
            }
        }
    }
    p.done()
}

// ---- fire --------------------------------------------------------------------------------

/// A chimney that nature built, yellow with sulphur.
pub fn vent(w: i32, h: i32, seed: i32) -> Sprite {
    let mut p = pix(w, h);
    for y in 0..h {
        let t = y as f32 / h as f32;
        let half = w as f32 * (0.16 + 0.3 * t * t) + (noise2(y as f32 * 0.24, 0.0, seed as u32) - 0.5) * 6.0;
        for x in (w as f32 * 0.5 - half) as i32..(w as f32 * 0.5 + half) as i32 {
            let u = (x as f32 - w as f32 * 0.5) / half;
            let n = noise2(x as f32 * 0.12, y as f32 * 0.1, seed as u32 + 3);
            // Runs down from the rim in tongues.
            let run = noise2(x as f32 * 0.3, 0.0, seed as u32 + 5) * 0.8 - 0.06;
            let r: &Ramp = if t < run { &STRAW } else { &DARKROCK };
            p.dot(x, y, ramp(r, 0.56 - u * 0.26 + (n - 0.5) * 0.4, x, y));
        }
    }
    p.disc(w as f32 * 0.5, 2.5, w as f32 * 0.13, 2.5, lit(0xe8561e, 200));
    p.done()
}

/// Whoever put it here knew what was below.
pub fn drill(h: i32) -> Sprite {
    let w = h / 2;
    let mut p = pix(w, h);
    let c = w as f32 * 0.5;
    for s in [-1.0f32, 1.0] {
        for k in 0..5 {
            p.line((c + s * 6.0) as i32 + k - 2, 10, (c + s * (c - 8.0)) as i32 + k - 2, h, BRASS[1 + k as usize / 2]);
        }
    }
    let n = h / 26;
    for i in 1..n {
        let y = 10 + i * (h - 10) / n;
        let half = 6.0 + (c - 14.0) * (y - 10) as f32 / (h - 10) as f32;
        p.rect((c - half) as i32, y, (half * 2.0) as i32, 3, BRASS[2]).rect((c - half) as i32, y, (half * 2.0) as i32, 1, BRASS[4]);
        let y1 = 10 + (i + 1) * (h - 10) / n;
        let wide = 6.0 + (c - 14.0) * (y1 - 10) as f32 / (h - 10) as f32;
        p.line((c - half) as i32, y, (c + wide) as i32, y1, BRASS[1]).line((c + half) as i32, y, (c - wide) as i32, y1, BRASS[1]);
    }
    p.rect(c as i32 - 12, 4, 24, 8, IRON[2]).rect(c as i32 - 12, 4, 24, 1, IRON[4]).disc(c, 7.0, 4.0, 4.0, STEEL[3]).tube(c as i32 - 3, 12, 6, h - 12, &STEEL, false).rect(c as i32 - 9, h * 2 / 3, 18, 26, CRIMSON[2]).rect(c as i32 - 9, h * 2 / 3, 18, 1, CRIMSON[4]);
    p.done()
}

/// It is only parked here.
pub fn helicopter(r: &Ramp) -> Sprite {
    let mut p = pix(220, 88);
    p.rect(8, 6, 178, 3, IRON[3]).rect(8, 6, 178, 1, STEEL[3]).rect(88, 8, 8, 12, IRON[2]).rect(80, 18, 26, 5, IRON[1]);
    p.poly_shade(&[(120.0, 28.0), (206.0, 24.0), (208.0, 32.0), (124.0, 48.0)], |x, y| ramp(r, 0.7 - (y - 24) as f32 * 0.018, x, y)).poly_shade(&[(200.0, 30.0), (196.0, 6.0), (206.0, 6.0), (214.0, 30.0)], |x, y| ramp(r, 0.7 - (y - 6) as f32 * 0.01, x, y));
    p.disc(206.0, 22.0, 13.0, 13.0, IRON[2]).disc(206.0, 22.0, 11.0, 11.0, 0x5a6478).rect(205, 10, 2, 24, STEEL[4]).rect(194, 21, 24, 2, STEEL[3]).disc(206.0, 22.0, 2.5, 2.5, IRON[1]);
    p.shade_disc(84.0, 44.0, 50.0, 24.0, |u, v, (x, y)| ramp(r, 0.72 - v * 0.34 - u * 0.1, x, y)).rect(36, 50, 100, 4, WHITE);
    p.shade_disc(58.0, 40.0, 24.0, 16.0, |u, v, (x, y)| if u > 0.7 { 0 } else { ramp(&GLASS, 0.62 - v * 0.3 - if ((u - v) * 4.0).fract().abs() < 0.2 { -0.3 } else { 0.0 }, x, y) }).rect(74, 28, 2, 28, r[1]).rect(80, 30, 24, 16, GLASS[1]).rect(80, 30, 24, 2, GLASS[3]).rect(91, 30, 2, 16, r[1]);
    p.rect(60, 66, 3, 14, IRON[3]).rect(106, 66, 3, 14, IRON[3]).tube(34, 79, 98, 5, &STEEL, true).line(34, 80, 27, 74, STEEL[2]).line(34, 82, 27, 76, STEEL[1]);
    p.done()
}

/// Draws a line, and everyone looks at it.
pub fn seismograph() -> Sprite {
    let mut p = pix(64, 60);
    p.grad(4, 28, 56, 26, &STEEL, 0.76, 0.4, false).rect(4, 28, 56, 1, STEEL[4]).rect(6, 54, 6, 6, IRON[2]).rect(52, 54, 6, 6, IRON[2]);
    p.tube(8, 8, 48, 18, &WHITEWASH, true).rect(6, 6, 3, 22, IRON[2]).rect(55, 6, 3, 22, IRON[2]);
    let mut last = 17;
    for x in 10..54 {
        let y = 17 + (((x as f32 * 1.3).sin() + (x as f32 * 0.7).cos()) * if x > 34 { 4.0 } else { 0.8 }) as i32;
        p.rect(x, y.min(last), 1, (y - last).abs() + 1, CRIMSON[2]);
        last = y;
    }
    p.disc(16.0, 41.0, 6.0, 6.0, WHITE).line(16, 41, 19, 37, CRIMSON[2]).rect(28, 36, 8, 4, lit(0x62e08a, 200)).rect(28, 44, 8, 4, lit(0xffb545, 200)).rect(40, 36, 14, 12, INK).rect(42, 41, 10, 1, lit(0x62e08a, 220));
    p.done()
}
