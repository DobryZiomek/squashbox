//! What places are decorated with: walls, windows, furniture and machines. All of it is only there
//! to be looked at. Things one can use are in `props`, and what grows is in `decor2`.

use crate::gfx::dress::CUT;
use crate::gfx::font;
use crate::gfx::pix::pal::*;
use crate::gfx::pix::*;
use crate::math::*;

pub type Ramp = [u32; 5];

/// Glass with no light behind it.
pub const NIGHT: Ramp = [0x171a2c, 0x222842, 0x33405e, 0x4c6080, 0x86a0b8];
pub const CONCRETE: Ramp = [0x3c3a42, 0x55535b, 0x75737a, 0x96949a, 0xb8b6ba];
pub const MINT: Ramp = [0x37564e, 0x55796a, 0x7ba48c, 0xa6c9ac, 0xd2e8cc];
pub const ROSE: Ramp = [0x5e3340, 0x86505a, 0xb27a7c, 0xd6a6a0, 0xf2d2c8];
pub const SAND: Ramp = [0x6a5038, 0x92734e, 0xbc9a6c, 0xdcc092, 0xf4e2ba];
pub const LILAC: Ramp = [0x3e365a, 0x5c5080, 0x8074a6, 0xa89cca, 0xd2c8e8];
pub const WHITEWASH: Ramp = [0x6c6a70, 0x92909a, 0xb8b6bc, 0xd8d6d8, 0xf2f0ee];

pub(super) fn pix(w: i32, h: i32) -> Pix {
    Pix::new(w, h, Mat::Wood)
}

// ---- walls: the colour of any pixel ------------------------------------------------------

/// `k` makes a wall darker, so it stays behind what stands in front of it.
pub fn bricks(x: i32, y: i32, r: &Ramp, k: f32) -> u32 {
    let row = y.div_euclid(7);
    let sx = x + if row & 1 == 0 { 0 } else { 8 };
    let (n, u, v) = (sx.div_euclid(16), sx.rem_euclid(16), y.rem_euclid(7));
    let mut t = 0.4 + hash2(n, row, 1201) * 0.26 + (hash2(x, y, 1203) - 0.5) * 0.1 + (noise2(x as f32 * 0.02, y as f32 * 0.03, 1207) - 0.5) * 0.24;
    if u == 15 || v == 6 {
        t -= 0.24;
    } else if v == 0 {
        t += 0.1;
    }
    dim(ramp(r, t, x, y), k)
}

pub fn boards(x: i32, y: i32, r: &Ramp, k: f32, lying: bool) -> u32 {
    let (a, b) = if lying { (x, y) } else { (y, x) };
    let n = b.div_euclid(13);
    let off = (hash2(n, 0, 1213) * 170.0) as i32;
    let (piece, u, v) = ((a + off).div_euclid(150), (a + off).rem_euclid(150), b.rem_euclid(13));
    let grain = noise2(a as f32 * 0.05, b as f32 * 0.9 + n as f32 * 11.0, 1217);
    let mut t = 0.36 + hash2(n, piece, 1223) * 0.2 + (grain - 0.5) * 0.36;
    if v == 0 || u == 0 {
        t -= 0.3;
    } else if v == 1 {
        t += 0.12;
    } else if v == 6 && (u == 3 || u == 147) {
        t -= 0.4;
    }
    dim(ramp(r, t, x, y), k)
}

/// Wallpaper: 0 stripes, 1 dots, 2 little flowers, 3 diamonds, 4 plain.
pub fn paper(x: i32, y: i32, r: &Ramp, kind: u32, k: f32) -> u32 {
    let mut t = 0.52 + (noise2(x as f32 * 0.03, y as f32 * 0.03, 1229) - 0.5) * 0.16;
    match kind {
        0 => t += if x.rem_euclid(14) < 6 { 0.18 } else if x.rem_euclid(14) == 6 { -0.12 } else { 0.0 },
        1 => {
            let (u, v) = ((x + y.div_euclid(10) * 5).rem_euclid(10), y.rem_euclid(10));
            t += if (4..6).contains(&u) && (4..6).contains(&v) { 0.26 } else { 0.0 };
        }
        2 => {
            let (u, v) = ((x + y.div_euclid(18) * 9).rem_euclid(18), y.rem_euclid(18));
            let d = (u - 8).abs() + (v - 7).abs();
            t += if d == 0 { -0.3 } else if d <= 2 && (u == 8 || v == 7) { 0.3 } else if u == 8 && (9..14).contains(&v) { -0.2 } else { 0.0 };
        }
        3 => {
            let (u, v) = (x.rem_euclid(20) - 10, y.rem_euclid(28) - 14);
            let d = (u.abs() * 14 + v.abs() * 10 - 140).abs();
            t += if d < 12 { 0.24 } else if u == 0 && v == 0 { 0.3 } else { 0.0 };
        }
        _ => {}
    }
    dim(ramp(r, t, x, y), k)
}

pub fn tiles(x: i32, y: i32, n: i32, r: &Ramp, k: f32) -> u32 {
    let (u, v) = (x.rem_euclid(n), y.rem_euclid(n));
    let mut t = 0.62 + hash2(x.div_euclid(n), y.div_euclid(n), 1231) * 0.12;
    if u == 0 || v == 0 {
        t -= 0.24;
    } else if u + v < n / 3 {
        t += 0.12;
    }
    dim(ramp(r, t, x, y), k)
}

pub fn plaster(x: i32, y: i32, r: &Ramp, k: f32) -> u32 {
    let (fx, fy) = (x as f32, y as f32);
    let mut t = 0.54 + (noise2(fx * 0.025, fy * 0.03, 1237) - 0.5) * 0.3 + (hash2(x, y, 1249) - 0.5) * 0.08;
    if (noise2(fx * 0.03, fy * 0.08, 1259) - 0.5).abs() < 0.006 {
        t -= 0.2;
    }
    dim(ramp(r, t, x, y), k)
}

/// Sheets of metal, 48 by 64, with bolts along the edges.
pub fn plates(x: i32, y: i32, r: &Ramp, k: f32) -> u32 {
    let (u, v) = (x.rem_euclid(48), y.rem_euclid(64));
    let mut t = 0.44 + hash2(x.div_euclid(48), y.div_euclid(64), 1277) * 0.12 + (noise2(x as f32 * 0.3, y as f32 * 0.02, 1279) - 0.5) * 0.12;
    if u == 0 || v == 0 {
        t -= 0.26;
    } else if u == 1 || v == 1 {
        t += 0.12;
    } else if (u == 4 || u == 44) && v % 12 == 4 || (v == 4 || v == 60) && u % 12 == 4 {
        t += 0.22;
    }
    dim(ramp(r, t, x, y), k)
}

/// Corrugated iron.
pub fn wavy(x: i32, y: i32, r: &Ramp, k: f32) -> u32 {
    let t = 0.44 + (x as f32 * 0.785).sin() * 0.17 + (noise2(x as f32 * 0.05, y as f32 * 0.012, 1283) - 0.5) * 0.22 - if y.rem_euclid(70) == 0 { 0.2 } else { 0.0 };
    dim(ramp(r, t, x, y), k)
}

/// Rock at the back of a cave.
pub fn rough(x: i32, y: i32, r: &Ramp, k: f32) -> u32 {
    let (fx, fy) = (x as f32, y as f32);
    let a = noise2(fx * 0.018, fy * 0.022, 1289);
    let b = noise2(fx * 0.06, fy * 0.05, 1291);
    let edge = ((a * 7.0 + b * 1.4).fract() - 0.5).abs();
    let t = 0.24 + a * 0.36 + (b - 0.5) * 0.26 - if edge < 0.05 { 0.12 } else { 0.0 } + (hash2(x, y, 1297) - 0.5) * 0.06;
    dim(ramp(r, t, x, y), k)
}

/// Darker under the ceiling and in the corners.
pub fn corners(a: (i32, i32, i32, i32)) -> impl Fn(i32, i32) -> f32 {
    move |x, y| {
        let d = (x - a.0).min(a.2 - 1 - x).min((y - a.1) / 2 + 2).clamp(0, 22) as f32;
        let k = 0.66 + d * 0.0155;
        // In a few steps rather than smoothly, like everything else here.
        ((k + (bayer(x, y) - 0.5) * 0.05) * 16.0).round() / 16.0
    }
}

// ---- letters -----------------------------------------------------------------------------

/// Write on something, each dot of the letters `k` pixels wide.
pub fn write(p: &mut Pix, x: i32, y: i32, s: &str, c: u32, k: i32) {
    let mut at = x;
    for ch in s.chars() {
        let g = font::glyph(ch);
        for (j, row) in g.rows.iter().enumerate() {
            for i in 0..g.w {
                if row >> (g.w - 1 - i) & 1 != 0 {
                    p.rect(at + i * k, y + j as i32 * k, k, k, c);
                }
            }
        }
        at += (g.w + 1) * k;
    }
}

/// Bent glass tubes that spell something, and the light around them.
pub fn neon(s: &str, c: u32, k: i32, on: bool) -> Sprite {
    let (w, h) = (font::width(s) * k + 12, 7 * k + 12);
    let mut p = pix(w, h);
    write(&mut p, 6, 6, s, if on { lit(mix(c, 0xffffff, 0.35), 255) } else { mix(c, 0x2a2434, 0.72) }, k);
    if !on {
        return p.done();
    }
    let old = p.done();
    let mut out = old.clone();
    for y in 0..h {
        for x in 0..w {
            if old.get(x, y) != 0 {
                continue;
            }
            let mut near = 99.0f32;
            for j in -4..=4 {
                for i in -4..=4 {
                    if old.get(x + i, y + j) != 0 {
                        near = near.min((i as f32).span(j as f32));
                    }
                }
            }
            if near < 1.5 {
                out.put(x, y, lit(dim(c, 0.75), 200), Mat::Wood);
            } else if near < 4.4 && bayer(x, y) < 0.62 - near * 0.12 {
                out.put(x, y, lit(dim(c, 0.5), 130), Mat::Wood);
            }
        }
    }
    out
}

/// A board with something written on it.
pub fn sign(s: &str, r: &Ramp, c: u32, k: i32) -> Sprite {
    let (w, h) = (font::width(s) * k + 10, 7 * k + 8);
    let mut p = pix(w, h);
    p.grad(0, 0, w, h, r, 0.62, 0.42, false).rect(0, 0, w, 1, r[4]).rect(0, h - 1, w, 1, r[0]).rect(0, 0, 1, h, r[3]).rect(w - 1, 0, 1, h, r[0]);
    write(&mut p, 5, 4, s, c, k);
    p.done()
}

// ---- houses ------------------------------------------------------------------------------

/// What is to be seen through a window.
#[derive(Clone, Copy, PartialEq)]
pub enum Pane {
    Dark,
    /// Somebody is at home.
    Lit(u32),
    /// Whatever is outside.
    Sky,
}

pub fn window(w: i32, h: i32, r: &Ramp, pane: Pane, seed: i32) -> Sprite {
    let mut p = pix(w + 4, h + 5);
    let rnd = |i: i32| hash2(i, seed, 1301);
    p.rect(1, 0, w + 2, h + 2, r[1]).rect(1, 0, w + 2, 1, r[3]).rect(1, 0, 1, h + 2, r[2]).rect(w + 2, 1, 1, h + 1, r[0]);
    let (gw, gh) = (w - 2, h - 2);
    for y in 0..gh {
        for x in 0..gw {
            let streak = (x * 3 + y * 2 + seed * 7).rem_euclid(47);
            let c = match pane {
                Pane::Sky => if streak < 3 { lit(0xbcd8e4, 20) } else { CUT },
                Pane::Dark => ramp(&NIGHT, 0.5 - y as f32 / gh as f32 * 0.34 + if streak < 4 { 0.3 } else if (8..10).contains(&streak) { 0.16 } else { 0.0 }, x, y),
                Pane::Lit(c) => lit(mix(c, 0x6a2c20, (y as f32 / gh as f32 * 0.5 + (bayer(x, y) - 0.5) * 0.12).max(0.0)), 190),
            };
            p.dot(3 + x, 2 + y, c);
        }
    }
    if let Pane::Lit(c) = pane {
        let shade = lit(mix(c, 0x3a1c20, 0.72), 90);
        let k = rnd(1);
        if k < 0.24 {
            // A plant on the sill.
            p.rect(3 + gw / 2 - 3, 2 + gh - 5, 7, 5, shade).disc(3.0 + gw as f32 / 2.0, gh as f32 - 7.0, 6.0, 4.5, shade);
        } else if k < 0.44 {
            // Somebody looks out.
            let x = 3.0 + gw as f32 * (0.3 + rnd(2) * 0.4);
            p.disc(x, gh as f32 - 5.0, 7.0, 6.0, shade).rect(x as i32 - 1, gh - 14, 2, 4, shade).rect(x as i32 - 4, gh - 1, 8, 3, shade);
            p.dot(x as i32 - 3, gh - 6, lit(c, 230)).dot(x as i32 + 2, gh - 6, lit(c, 230));
        } else if k < 0.58 {
            // A cat.
            let x = 5 + (rnd(3) * (gw - 14) as f32) as i32;
            p.disc(x as f32 + 5.0, gh as f32 - 1.0, 5.0, 4.0, shade).rect(x, gh - 7, 5, 5, shade).dot(x, gh - 8, shade).dot(x + 4, gh - 8, shade).line(x + 9, gh - 1, x + 11, gh - 7, shade);
        } else if k < 0.75 {
            // A lamp from the ceiling.
            let x = 3 + gw / 2;
            p.rect(x, 2, 1, gh / 4, shade).poly(&[(x as f32 - 5.0, 2.0 + gh as f32 / 4.0 + 4.0), (x as f32 - 2.0, 1.0 + gh as f32 / 4.0), (x as f32 + 3.0, 1.0 + gh as f32 / 4.0), (x as f32 + 6.0, 6.0 + gh as f32 / 4.0)], shade).rect(x - 2, 6 + gh / 4, 5, 2, lit(0xfff4d0, 255));
        }
        if rnd(4) < 0.6 {
            // Curtains.
            let cr = [&CRIMSON, &TEAL, &BLUE, &STRAW][(rnd(5) * 3.99) as usize];
            for y in 0..gh {
                let wide = gw / 4 + if y > gh * 2 / 3 { -2 } else { (y * 3 / gh.max(1)) % 2 };
                for x in 0..wide {
                    let c = lit(ramp(cr, 0.6 - (x % 3) as f32 * 0.16, x, y), 70);
                    p.dot(3 + x, 2 + y, c).dot(2 + gw - x, 2 + y, c);
                }
            }
        }
    }
    // Bars.
    p.rect(3 + gw / 2 - 1, 2, 2, gh, r[2]).rect(3, 2 + gh * 2 / 5, gw, 2, r[2]).rect(3, 2 + gh * 2 / 5, gw, 1, r[3]);
    p.rect(0, h + 1, w + 4, 3, r[3]).rect(0, h + 1, w + 4, 1, r[4]).rect(0, h + 4, w + 4, 1, r[0]);
    p.done()
}

pub fn door(w: i32, h: i32, r: &Ramp, pane: Option<u32>, seed: i32) -> Sprite {
    let mut p = pix(w + 6, h);
    p.rect(0, 0, w + 6, h, r[1]).rect(0, 0, w + 6, 1, r[3]).rect(0, 0, 1, h, r[2]);
    p.grad(3, 3, w, h - 3, r, 0.7, 0.5, false).rect(3, 3, w, 1, r[0]).rect(3, 3, 1, h - 3, r[0]);
    let half = w / 2 - 3;
    for (y, tall) in [(8, h / 3), (h / 3 + 13, h / 2 - 8)] {
        for x in [6, w / 2 + 3] {
            p.rect(x, y, half, tall, r[1]).rect(x + 1, y + 1, half - 1, tall - 1, r[2]).rect(x, y + tall - 1, half, 1, r[4]);
        }
    }
    if let Some(c) = pane {
        for y in 0..h / 3 {
            for x in 0..w - 6 {
                p.dot(6 + x, 8 + y, lit(mix(c, 0x6a2c20, y as f32 / h as f32 + bayer(x, y) * 0.1), 190));
            }
        }
        p.rect(3 + w / 2 - 1, 8, 2, h / 3, r[1]).rect(6, 8 + h / 6, w - 6, 1, r[1]);
    }
    let x = if seed & 1 == 0 { w - 1 } else { 6 };
    p.rect(x, h / 2, 2, 5, BRASS[2]).dot(x, h / 2, BRASS[4]);
    p.done()
}

/// The big window of a shop, with what it sells: 0 fruit, 1 books, 2 bottles, 3 cakes, 4 tools.
pub fn shop(w: i32, h: i32, r: &Ramp, light: u32, what: u32, seed: i32) -> Sprite {
    let mut p = pix(w, h);
    p.grad(0, 0, w, h, r, 0.5, 0.36, false).rect(0, 0, w, 1, r[4]).rect(0, 0, 2, h, r[3]).rect(w - 2, 0, 2, h, r[1]);
    let (gx, gy, gw, gh) = (5, 5, w - 10, h - 21);
    for y in 0..gh {
        for x in 0..gw {
            let d = ((x - gw / 2).abs() as f32 / gw as f32 + y as f32 / gh as f32 * 0.7) * 0.62;
            p.dot(gx + x, gy + y, lit(mix(light, 0x4a2026, (d + (bayer(x, y) - 0.5) * 0.1).clamp(0.0, 1.0)), 185));
        }
    }
    // Shelves and what stands on them.
    let rows = (gh / 22).max(1);
    for j in 0..rows {
        let y = gy + (j + 1) * gh / rows - 3;
        p.rect(gx, y, gw, 2, lit(0x6b4430, 60)).rect(gx, y, gw, 1, lit(0xb98556, 90));
        let mut x = gx + 3;
        let mut i = 0;
        while x < gx + gw - 8 {
            let (a, b) = (hash2(i, seed * 16 + j, 1303), hash2(i, seed * 16 + j, 1307));
            i += 1;
            if b < 0.12 {
                x += 6;
                continue;
            }
            let g = |c: u32| lit(c, 80);
            match what {
                0 => {
                    let c = [&ORANGE, &GREEN, &CRIMSON, &STRAW, &PLUM][(a * 4.99) as usize];
                    p.disc(x as f32 + 3.5, y as f32 - 3.5, 4.0, 3.5, g(c[2])).rect(x + 2, y - 6, 2, 2, g(c[4])).dot(x + 3, y - 8, g(GREEN[2]));
                    x += 8 + (b * 2.0) as i32;
                }
                1 => {
                    let c = [&CRIMSON, &TEAL, &BLUE, &BRASS, &PLUM, &GREEN][(a * 5.99) as usize];
                    let t = 9 + (b * 5.0) as i32;
                    p.rect(x, y - t, 4, t, g(c[2])).rect(x, y - t, 1, t, g(c[4])).rect(x + 1, y - t + 2, 2, 1, g(BRASS[4]));
                    x += 4;
                }
                2 => {
                    let c = [&GREEN, &BROWN, &BLUE, &CRIMSON, &TEAL][(a * 4.99) as usize];
                    p.rect(x, y - 9, 5, 9, g(c[2])).rect(x, y - 9, 1, 9, g(c[4])).rect(x + 1, y - 13, 3, 4, g(c[2])).rect(x + 1, y - 14, 3, 1, g(TAN[3])).rect(x + 1, y - 6, 3, 3, g(PAPER[4]));
                    x += 7;
                }
                3 => {
                    let c = [&MELON, &TAN, &PAPER, &ORANGE][(a * 3.99) as usize];
                    p.rect(x, y - 5, 10, 5, g(c[2])).rect(x, y - 6, 10, 2, g(c[4])).rect(x + 4, y - 9, 2, 3, g(CRIMSON[3])).rect(x - 1, y - 1, 12, 1, g(WHITE));
                    x += 14;
                }
                _ => {
                    let c = [&STEEL, &BRASS, &CRIMSON, &ORANGE][(a * 3.99) as usize];
                    p.rect(x + 2, y - 13, 2, 13, g(WOOD[3])).rect(x, y - 14, 7, 4, g(c[2])).rect(x, y - 14, 7, 1, g(c[4]));
                    x += 10;
                }
            }
        }
    }
    // Reflections, then the bars.
    for y in 0..gh {
        for x in 0..gw {
            let s = (x * 2 + y + seed * 13).rem_euclid(97);
            if (s < 5 || (9..11).contains(&s)) && bayer(x, y) < 0.42 {
                p.dot(gx + x, gy + y, lit(0xfff2d8, 200));
            }
        }
    }
    let n = (gw / 46).max(1);
    for i in 1..n {
        p.rect(gx + gw * i / n - 1, gy, 2, gh, r[2]).rect(gx + gw * i / n - 1, gy, 1, gh, r[3]);
    }
    p.rect(3, h - 14, w - 6, 11, r[1]).rect(3, h - 14, w - 6, 1, r[4]).rect(5, h - 11, w - 10, 6, r[2]);
    p.done()
}

pub fn awning(w: i32, r: &Ramp) -> Sprite {
    let mut p = pix(w, 21);
    for y in 0..20 {
        for x in 0..w {
            let band = x / 10;
            let scallop = y < 15 || ((x % 10) as f32 - 4.5).abs() < 5.2 - (y - 14) as f32 * 0.9;
            if scallop {
                let t = 0.86 - y as f32 * 0.03 - if y == 14 { 0.24 } else { 0.0 };
                p.dot(x, y, ramp(if band % 2 == 0 { r } else { &WHITEWASH }, t, x, y));
            }
        }
    }
    p.rect(0, 0, w, 1, r[4]);
    p.done()
}

pub fn street_lamp(h: i32, on: bool) -> Sprite {
    let mut p = pix(40, h);
    p.tube(6, 14, 4, h - 14, &IRON, false).rect(4, h - 18, 8, 18, IRON[1]).rect(4, h - 18, 8, 1, IRON[4]).rect(2, h - 4, 12, 4, IRON[1]).rect(2, h - 4, 12, 1, IRON[3]).rect(4, h / 2, 8, 2, IRON[3]);
    p.line(8, 14, 14, 6, IRON[2]).line(8, 15, 14, 7, IRON[3]).line(14, 6, 24, 4, IRON[2]).line(14, 7, 24, 5, IRON[1]);
    p.poly(&[(21.0, 8.0), (24.0, 3.0), (36.0, 3.0), (39.0, 8.0)], IRON[2]).rect(23, 3, 14, 1, IRON[4]);
    p.rect(23, 8, 14, 3, if on { lit(0xffe9b0, 255) } else { STEEL[3] }).rect(25, 11, 10, 1, if on { lit(0xffc860, 230) } else { STEEL[2] });
    p.done()
}

pub fn hydrant() -> Sprite {
    let mut p = pix(16, 24);
    p.tube(4, 6, 8, 16, &CRIMSON, false).rect(2, 21, 12, 3, CRIMSON[1]).rect(2, 21, 12, 1, CRIMSON[3]).rect(3, 5, 10, 2, CRIMSON[1]).ball(8.0, 5.0, 4.0, 3.5, &CRIMSON).rect(7, 0, 2, 2, BRASS[3]).rect(1, 11, 3, 4, BRASS[2]).rect(12, 11, 3, 4, BRASS[2]).rect(1, 11, 3, 1, BRASS[4]);
    p.done()
}

pub fn bench(w: i32) -> Sprite {
    let mut p = pix(w, 28);
    for (i, y) in [0, 5, 10].into_iter().enumerate() {
        p.rect(0, y, w, 4, WOOD[2 - (i % 2)]).rect(0, y, w, 1, WOOD[4]);
    }
    p.rect(0, 16, w, 4, WOOD[2]).rect(0, 16, w, 1, WOOD[4]);
    for x in [4, w - 7] {
        p.rect(x, 0, 3, 28, IRON[1]).rect(x, 0, 1, 28, IRON[3]).rect(x - 2, 26, 7, 2, IRON[1]);
    }
    p.done()
}

pub fn bin(r: &Ramp) -> Sprite {
    let mut p = pix(20, 30);
    p.tube(1, 5, 18, 25, r, false).rect(0, 3, 20, 3, r[3]).rect(0, 3, 20, 1, r[4]).ball(10.0, 4.0, 9.0, 4.0, r).rect(0, 4, 20, 2, r[1]);
    for x in (3..18).step_by(4) {
        p.rect(x, 9, 1, 18, r[1]);
    }
    p.done()
}

pub fn dumpster() -> Sprite {
    let mut p = pix(76, 44);
    p.poly_shade(&[(3.0, 10.0), (73.0, 10.0), (70.0, 40.0), (6.0, 40.0)], |x, y| ramp(&GREEN, 0.62 - y as f32 * 0.009 + if x % 12 == 0 { -0.2 } else { 0.0 }, x, y));
    p.poly(&[(0.0, 10.0), (4.0, 3.0), (36.0, 3.0), (37.0, 10.0)], RUBBER[2]).poly(&[(38.0, 10.0), (39.0, 1.0), (72.0, 5.0), (76.0, 10.0)], RUBBER[2]).rect(0, 9, 76, 2, RUBBER[4]);
    p.rect(8, 40, 7, 4, RUBBER[1]).rect(61, 40, 7, 4, RUBBER[1]).rect(28, 18, 20, 10, GREEN[1]);
    p.shades(33, 19, &GREEN, &["..444..", ".4...4.", "4..4..4", ".4...4.", "..444.."]);
    p.grain(0.12).done()
}

/// A picture on a wall outside. The seed picks one of a few.
pub fn poster(seed: i32) -> Sprite {
    let mut p = pix(26, 36);
    let r = [&ORANGE, &TEAL, &CRIMSON, &BLUE, &PLUM][seed.rem_euclid(5) as usize];
    p.rect(0, 0, 26, 36, PAPER[3]).rect(2, 2, 22, 25, r[1]).rect(25, 0, 1, 36, PAPER[1]).rect(0, 35, 26, 1, PAPER[1]);
    match seed.rem_euclid(5) {
        0 => {
            p.ball(13.0, 15.0, 9.0, 7.0, &ORANGE).rect(12, 5, 2, 4, GREEN[2]).rect(9, 13, 2, 2, GLOW).rect(15, 13, 2, 2, GLOW).rect(10, 18, 6, 1, GLOW);
        }
        1 => {
            p.disc(13.0, 26.0, 13.0, 9.0, TEAL[3]).disc(19.0, 8.0, 3.5, 3.5, GLOW).poly(&[(4.0, 24.0), (10.0, 10.0), (16.0, 24.0)], TEAL[0]);
        }
        2 => {
            for k in 0..8 {
                let a = V2::from_ang(k as f32 * 0.785) * 11.0;
                p.line(13, 14, 13 + a.x as i32, 14 + a.y as i32, CRIMSON[4]);
            }
            p.disc(13.0, 14.0, 5.0, 5.0, WHITE).disc(13.0, 14.0, 3.0, 3.0, CRIMSON[2]);
        }
        3 => {
            p.poly(&[(13.0, 4.0), (17.0, 12.0), (17.0, 22.0), (9.0, 22.0), (9.0, 12.0)], WHITE).disc(13.0, 13.0, 2.0, 2.0, BLUE[2]).poly(&[(10.0, 22.0), (16.0, 22.0), (13.0, 28.0)], ORANGE[3]);
        }
        _ => {
            p.disc(13.0, 14.0, 9.0, 9.0, PLUM[3]).disc(17.0, 12.0, 8.0, 8.0, PLUM[1]).dot(6, 6, WHITE).dot(20, 22, WHITE).dot(21, 5, WHITE);
        }
    }
    p.rect(4, 29, 18, 2, INK).rect(7, 32, 12, 1, PAPER[1]);
    p.done()
}

pub fn aircon() -> Sprite {
    let mut p = pix(34, 24);
    p.grad(0, 0, 34, 21, &WHITEWASH, 0.72, 0.44, false).rect(0, 0, 34, 1, WHITEWASH[4]).rect(33, 0, 1, 21, WHITEWASH[0]).disc(12.0, 11.0, 8.0, 8.0, IRON[1]).disc(12.0, 11.0, 2.0, 2.0, STEEL[3]);
    for k in 0..4 {
        let a = V2::from_ang(k as f32 * 1.57 + 0.5) * 6.5;
        p.line(12, 11, 12 + a.x as i32, 11 + a.y as i32, STEEL[2]);
    }
    for y in (5..18).step_by(3) {
        p.rect(23, y, 8, 1, WHITEWASH[1]);
    }
    p.rect(3, 21, 3, 3, IRON[2]).rect(28, 21, 3, 3, IRON[2]);
    p.done()
}

/// A wooden tank on a roof.
pub fn roof_tank() -> Sprite {
    let mut p = pix(90, 130);
    p.poly_shade(&[(45.0, 0.0), (86.0, 24.0), (4.0, 24.0)], |x, y| ramp(&IRON, 0.7 - x as f32 * 0.005 - y as f32 * 0.006, x, y));
    for x in 8..82 {
        for y in 24..86 {
            let u = (x - 45) as f32 / 37.0;
            p.dot(x, y, ramp(&WOOD, 0.62 - (u + 0.35).powi(2) * 0.42 - if x % 7 == 0 { 0.24 } else { 0.0 }, x, y));
        }
    }
    for y in [30, 48, 66, 82] {
        p.rect(7, y, 76, 2, IRON[2]).rect(7, y, 40, 1, IRON[4]);
    }
    p.rect(4, 86, 82, 5, WOOD[1]).rect(4, 86, 82, 1, WOOD[3]);
    for x in [10, 42, 74] {
        p.rect(x, 91, 5, 39, WOOD[1]).rect(x, 91, 1, 39, WOOD[3]);
    }
    p.line(14, 92, 43, 128, IRON[2]).line(44, 92, 15, 128, IRON[2]).line(46, 92, 75, 128, IRON[2]).line(76, 92, 47, 128, IRON[2]);
    p.done()
}

pub fn antenna(h: i32) -> Sprite {
    let mut p = pix(34, h);
    p.rect(16, 0, 2, h, IRON[2]).rect(16, 0, 1, h, IRON[4]);
    for (i, y) in (4..h / 2).step_by(9).enumerate() {
        let w = 30 - i as i32 * 5;
        p.rect(17 - w / 2, y, w.max(6), 1, STEEL[3]);
    }
    p.line(4, h - 1, 16, h * 2 / 3, IRON[3]).line(30, h - 1, 18, h * 2 / 3, IRON[3]);
    p.done()
}

/// A car at the kerb.
pub fn parked(r: &Ramp) -> Sprite {
    let mut p = pix(132, 46);
    p.poly_shade(&[(34.0, 18.0), (46.0, 2.0), (88.0, 2.0), (104.0, 18.0)], |x, y| ramp(r, 0.9 - y as f32 * 0.02, x, y));
    p.poly_shade(&[(2.0, 20.0), (30.0, 16.0), (106.0, 16.0), (128.0, 21.0), (131.0, 36.0), (0.0, 37.0)], |x, y| ramp(r, 0.86 - (y - 16) as f32 * 0.03, x, y));
    p.poly(&[(40.0, 16.0), (48.0, 5.0), (64.0, 5.0), (64.0, 16.0)], NIGHT[2]).poly(&[(68.0, 16.0), (68.0, 5.0), (86.0, 5.0), (97.0, 16.0)], NIGHT[2]).line(46, 14, 52, 6, NIGHT[4]).line(74, 14, 80, 6, NIGHT[4]);
    p.rect(66, 18, 1, 17, r[0]).rect(38, 18, 1, 16, r[0]).rect(58, 21, 6, 1, r[0]).rect(1, 33, 130, 3, IRON[1]).rect(125, 22, 5, 5, GLOW).rect(1, 23, 4, 5, CRIMSON[3]).rect(4, 30, 122, 1, r[4]);
    for x in [26.0, 104.0] {
        p.disc(x, 35.0, 11.0, 11.0, RUBBER[1]).disc(x, 35.0, 5.5, 5.5, STEEL[2]).disc(x, 35.0, 2.0, 2.0, STEEL[4]);
    }
    p.done()
}

/// Two carriages with lit windows, passing by.
pub fn train(w: i32) -> Sprite {
    let mut p = pix(w, 58);
    let half = w / 2;
    for x0 in [0, half + 3] {
        let l = half - 3;
        p.grad(x0, 4, l, 44, &STEEL, 0.8, 0.4, false).rect(x0 + 3, 1, l - 6, 4, STEEL[1]).rect(x0, 4, l, 1, STEEL[4]).rect(x0, 32, l, 5, CRIMSON[2]).rect(x0, 32, l, 1, CRIMSON[4]);
        for x in (x0 + 9..x0 + l - 22).step_by(27) {
            for y in 0..15 {
                p.rect(x, 12 + y, 19, 1, lit(mix(0xffe2a0, 0xa85a30, y as f32 / 22.0), 220));
            }
            if hash2(x, w, 1319) < 0.6 {
                p.disc(x as f32 + 9.0, 25.0, 5.0, 4.0, lit(0x4a2a28, 80)).rect(x + 8, 18, 2, 3, lit(0x4a2a28, 80));
            }
        }
        for x in [x0 + 18, x0 + 34, x0 + l - 36, x0 + l - 20] {
            p.disc(x as f32, 51.0, 6.5, 6.5, IRON[1]).disc(x as f32, 51.0, 3.0, 3.0, STEEL[2]);
        }
        p.rect(x0 + 8, 46, l - 16, 4, IRON[1]);
    }
    p.rect(half - 4, 40, 8, 3, IRON[2]).rect(w - 5, 36, 3, 5, lit(0xfff0c0, 255));
    p.done()
}

/// Stairs up to the right, for looking at.
pub fn stairs(w: i32, h: i32, r: &Ramp) -> Sprite {
    let mut p = pix(w, h + 34);
    let n = (h / 11).max(1);
    for i in 0..n {
        let (x, y) = (i * w / n, h + 34 - (i + 1) * h / n);
        p.rect(x, y, w / n + 5, 3, r[3]).rect(x, y, w / n + 5, 1, r[4]).rect(x + w / n, y + 3 - h / n, 2, h / n, r[1]);
        p.rect(x + w / n / 2, y - 27, 1, 27, r[2]);
    }
    let end = 34 - 28;
    for k in 0..2 {
        p.line(w / n / 2, h + 34 - h / n - 27 + k, w, end + k, r[4 - k as usize * 2]);
    }
    p.line(0, h + 33, w - 4, 37, r[1]).line(0, h + 34, w - 3, 38, r[0]);
    p.done()
}

/// A framed picture. The seed picks what it shows.
pub fn painting(w: i32, h: i32, seed: i32) -> Sprite {
    let mut p = pix(w, h);
    p.rect(0, 0, w, h, BRASS[1]).rect(0, 0, w, 1, BRASS[4]).rect(0, 0, 1, h, BRASS[3]).rect(0, h - 1, w, 1, BRASS[0]).rect(w - 1, 0, 1, h, BRASS[0]);
    let (iw, ih) = (w - 6, h - 6);
    let r = [&BLUE, &TEAL, &STRAW, &ROSE][seed.rem_euclid(4) as usize];
    p.grad(3, 3, iw, ih, r, 0.72, 0.4, false);
    match seed.rem_euclid(4) {
        0 | 2 => {
            for x in 0..iw {
                let t = noise2(x as f32 * 0.12, seed as f32, 1321) * 0.5 + 0.2;
                let top = ih - (ih as f32 * t) as i32;
                p.rect(3 + x, 3 + top, 1, ih - top, GREEN[1 + (x + top) as usize % 2]);
            }
            p.disc(w as f32 * 0.7, 8.0, 3.0, 3.0, GLOW);
        }
        _ => {
            let (x, y) = (w as f32 / 2.0, h as f32 * 0.52);
            p.ball(x, y, iw as f32 * 0.3, ih as f32 * 0.26, if seed & 4 == 0 { &ORANGE } else { &GREEN }).rect(x as i32 - 1, (y - ih as f32 * 0.4) as i32, 2, 4, GREEN[1]).dot(x as i32 - 3, y as i32, INK).dot(x as i32 + 3, y as i32, INK).poly(&[(x - 7.0, h as f32 - 3.0), (x - 3.0, y + ih as f32 * 0.24), (x + 3.0, y + ih as f32 * 0.24), (x + 7.0, h as f32 - 3.0)], INK);
        }
    }
    p.done()
}

/// A shelf on the wall with odds and ends.
pub fn shelf(w: i32, seed: i32) -> Sprite {
    let mut p = pix(w, 26);
    p.rect(0, 20, w, 3, WOOD[2]).rect(0, 20, w, 1, WOOD[4]).rect(4, 23, 2, 3, WOOD[1]).rect(w - 6, 23, 2, 3, WOOD[1]);
    let (mut x, mut i) = (3, 0);
    while x < w - 10 {
        let (a, b) = (hash2(i, seed, 1327), hash2(i, seed, 1361));
        i += 1;
        let r = [&CRIMSON, &TEAL, &BLUE, &STRAW, &PLUM, &GREEN][(b * 5.99) as usize];
        if a < 0.5 {
            let t = 10 + (b * 7.0) as i32;
            p.rect(x, 20 - t, 4, t, r[2]).rect(x, 20 - t, 1, t, r[3]).rect(x + 1, 22 - t, 2, 1, BRASS[3]);
            x += 4;
        } else if a < 0.7 {
            p.rect(x + 1, 13, 8, 7, r[2]).rect(x + 1, 13, 8, 1, r[4]).disc(x as f32 + 5.0, 9.0, 5.0, 4.0, GREEN[2]).dot(x + 3, 7, GREEN[4]).dot(x + 7, 8, GREEN[3]);
            x += 12;
        } else if a < 0.86 {
            p.ball(x as f32 + 5.0, 15.0, 5.0, 4.5, &ORANGE).rect(x + 4, 9, 2, 3, GREEN[2]);
            x += 12;
        } else {
            x += 7;
        }
    }
    p.done()
}

pub fn bookcase(w: i32, h: i32, seed: i32) -> Sprite {
    let mut p = pix(w, h);
    p.rect(0, 0, w, h, WOOD[1]).rect(0, 0, w, 2, WOOD[3]).rect(0, 0, 2, h, WOOD[3]).rect(w - 2, 0, 2, h, WOOD[0]).rect(3, 3, w - 6, h - 6, BROWN[0]);
    let rows = (h / 24).max(1);
    for j in 0..rows {
        let y = 3 + (j + 1) * (h - 6) / rows;
        p.rect(2, y - 2, w - 4, 2, WOOD[2]).rect(2, y - 2, w - 4, 1, WOOD[3]);
        let (mut x, mut i) = (4, 0);
        while x < w - 7 {
            let (a, b) = (hash2(i, seed * 9 + j, 1367), hash2(i, seed * 9 + j, 1373));
            i += 1;
            let r = [&CRIMSON, &TEAL, &BLUE, &STRAW, &PLUM, &GREEN, &BROWN][(b * 6.99) as usize];
            if a > 0.92 {
                x += 6;
                continue;
            }
            let (wide, tall) = (3 + (a * 2.4) as i32, 12 + (b * 7.0) as i32);
            p.rect(x, y - 2 - tall, wide, tall, r[2]).rect(x, y - 2 - tall, 1, tall, r[3]).rect(x + wide - 1, y - 2 - tall, 1, tall, r[1]).rect(x + 1, y - tall + 1, wide - 2, 1, BRASS[3]);
            x += wide;
        }
    }
    p.done()
}

/// Kitchen: cupboards on the wall.
pub fn cupboards(w: i32, r: &Ramp) -> Sprite {
    let mut p = pix(w, 40);
    let n = (w / 28).max(1);
    p.rect(0, 0, w, 40, r[1]).rect(0, 0, w, 2, r[4]);
    for i in 0..n {
        let (x, l) = (i * w / n, w / n);
        p.grad(x + 1, 3, l - 2, 36, r, 0.7, 0.56, false).rect(x + 4, 7, l - 8, 28, r[2]).rect(x + 4, 7, l - 8, 1, r[1]).rect(x + 4, 34, l - 8, 1, r[4]).rect(if i % 2 == 0 { x + l - 5 } else { x + 3 }, 26, 2, 5, BRASS[3]);
    }
    p.done()
}

/// Kitchen: a counter with a sink.
pub fn counter(w: i32, r: &Ramp) -> Sprite {
    let mut p = pix(w, 46);
    let n = (w / 28).max(1);
    p.rect(1, 13, w - 2, 33, r[1]);
    for i in 0..n {
        let (x, l) = (1 + i * (w - 2) / n, (w - 2) / n);
        p.grad(x + 1, 15, l - 2, 27, r, 0.66, 0.5, false).rect(x + 4, 19, l - 8, 20, r[2]).rect(x + 4, 38, l - 8, 1, r[4]).rect(if i % 2 == 0 { x + l - 5 } else { x + 3 }, 20, 2, 5, BRASS[3]);
    }
    p.rect(0, 10, w, 4, STONE[3]).rect(0, 10, w, 1, STONE[4]).rect(0, 13, w, 1, STONE[1]).rect(1, 43, w - 2, 3, INK);
    p.rect(w / 2 - 12, 9, 24, 2, STEEL[4]).rect(w / 2 + 6, 2, 2, 8, STEEL[3]).rect(w / 2, 1, 8, 2, STEEL[4]).rect(w / 2, 2, 2, 3, STEEL[3]);
    // A knife block and a jar.
    p.rect(5, 3, 7, 7, WOOD[2]).rect(6, 0, 1, 4, RUBBER[1]).rect(8, 0, 1, 4, RUBBER[1]).rect(10, 1, 1, 3, RUBBER[1]).rect(w - 12, 2, 7, 8, GLASS[2]).rect(w - 12, 1, 7, 2, CRIMSON[2]).rect(w - 12, 5, 7, 5, STRAW[3]);
    p.done()
}

pub fn stove() -> Sprite {
    let mut p = pix(38, 50);
    p.grad(1, 12, 36, 36, &WHITEWASH, 0.72, 0.5, false).rect(0, 10, 38, 3, IRON[2]).rect(0, 10, 38, 1, IRON[4]).rect(5, 23, 28, 19, IRON[1]).rect(7, 25, 24, 13, lit(0xb04a1c, 120)).rect(7, 25, 24, 4, lit(0x6a2a18, 80)).rect(6, 20, 26, 2, STEEL[3]).rect(3, 46, 4, 4, IRON[1]).rect(31, 46, 4, 4, IRON[1]);
    for x in [5, 12, 19, 26] {
        p.rect(x, 15, 4, 3, RUBBER[1]).rect(x, 15, 4, 1, RUBBER[4]);
    }
    p.rect(5, 2, 14, 8, STEEL[2]).rect(5, 2, 14, 1, STEEL[4]).rect(19, 3, 6, 2, RUBBER[1]).rect(8, 0, 8, 2, STEEL[3]);
    p.done()
}

/// The frame of a bed, for a mattress to lie on.
pub fn bed(w: i32, r: &Ramp) -> Sprite {
    let mut p = pix(w, 50);
    p.rect(0, 0, 6, 50, WOOD[2]).rect(0, 0, 6, 1, WOOD[4]).rect(0, 0, 1, 50, WOOD[3]).rect(w - 6, 18, 6, 32, WOOD[2]).rect(w - 6, 18, 6, 1, WOOD[4]).rect(6, 6, 2, 30, WOOD[1]);
    p.rect(6, 36, w - 12, 7, WOOD[2]).rect(6, 36, w - 12, 1, WOOD[4]).ball(20.0, 25.0, 13.0, 6.0, &WHITEWASH);
    p.poly_shade(&[(30.0, 24.0), (w as f32 - 6.0, 24.0), (w as f32 - 5.0, 38.0), (28.0, 38.0)], |x, y| ramp(r, 0.76 - (y - 24) as f32 * 0.03 - if (x + y / 2) % 14 == 0 { 0.2 } else { 0.0 }, x, y)).rect(29, 24, 6, 14, r[4]).rect(6, 30, 24, 6, WHITEWASH[3]);
    p.done()
}

pub fn wardrobe() -> Sprite {
    let mut p = pix(54, 86);
    p.rect(0, 0, 54, 6, WOOD[2]).rect(0, 0, 54, 1, WOOD[4]).grad(2, 6, 50, 76, &WOOD, 0.56, 0.42, false).rect(26, 7, 1, 74, WOOD[0]).rect(3, 82, 5, 4, WOOD[1]).rect(46, 82, 5, 4, WOOD[1]);
    for x in [5, 30] {
        p.rect(x, 11, 19, 30, WOOD[1]).rect(x + 1, 12, 18, 29, WOOD[2]).rect(x, 46, 19, 31, WOOD[1]).rect(x + 1, 47, 18, 30, WOOD[2]);
    }
    p.rect(23, 42, 2, 6, BRASS[3]).rect(28, 42, 2, 6, BRASS[3]);
    p.done()
}

pub fn clock(on_wall: bool) -> Sprite {
    if on_wall {
        let mut p = pix(20, 20);
        p.disc(10.0, 10.0, 10.0, 10.0, WOOD[1]).disc(10.0, 10.0, 8.0, 8.0, WHITE).line(10, 10, 10, 4, INK).line(10, 10, 14, 12, INK).dot(10, 2, INK).dot(17, 10, INK).dot(10, 17, INK).dot(2, 10, INK);
        return p.done();
    }
    let mut p = pix(26, 92);
    p.rect(1, 6, 24, 86, WOOD[2]).rect(1, 6, 1, 86, WOOD[4]).rect(24, 6, 1, 86, WOOD[0]).poly(&[(0.0, 8.0), (13.0, 0.0), (26.0, 8.0)], WOOD[3]).disc(13.0, 18.0, 9.0, 9.0, BRASS[2]).disc(13.0, 18.0, 7.0, 7.0, WHITE).line(13, 18, 13, 13, INK).line(13, 18, 17, 19, INK);
    p.rect(6, 32, 14, 40, BROWN[0]).rect(6, 32, 14, 1, WOOD[0]).rect(4, 78, 18, 10, WOOD[1]);
    p.done()
}

/// Swings in the case of a grandfather clock.
pub fn pendulum() -> Sprite {
    let mut p = pix(9, 34);
    p.rect(4, 0, 1, 28, BRASS[2]).ball(4.5, 29.0, 4.0, 4.0, &BRASS);
    p.done()
}

/// A lamp on a cord, held at the top.
pub fn hanging_lamp(cord: i32, r: &Ramp) -> Sprite {
    let mut p = pix(26, cord + 15);
    p.rect(12, 0, 2, cord, RUBBER[2]);
    let y = cord as f32;
    p.poly_shade(&[(0.0, y + 11.0), (8.0, y), (18.0, y), (26.0, y + 11.0)], |x, yy| ramp(r, 0.86 - (x as f32) * 0.018 - (yy - cord) as f32 * 0.02, x, yy)).rect(9, cord + 11, 8, 3, lit(0xfff0c0, 255)).rect(1, cord + 10, 24, 1, r[4]);
    p.done()
}

pub fn fireplace() -> Sprite {
    let mut p = pix(78, 74);
    for y in 6..74 {
        for x in 3..75 {
            p.dot(x, y, bricks(x, y, &BRICK, 0.9));
        }
    }
    p.rect(0, 0, 78, 7, STONE[2]).rect(0, 0, 78, 1, STONE[4]).rect(0, 6, 78, 1, STONE[0]);
    p.disc(39.0, 40.0, 24.0, 18.0, INK).rect(15, 40, 48, 34, INK).rect(18, 66, 42, 4, IRON[1]).rect(18, 66, 42, 1, IRON[3]);
    p.tube(20, 60, 36, 6, &BROWN, true).tube(26, 55, 26, 6, &WOOD, true).rect(24, 64, 30, 2, lit(0xe0501c, 220));
    p.done()
}

pub fn radiator() -> Sprite {
    let mut p = pix(48, 28);
    for x in (1..46).step_by(6) {
        p.tube(x, 0, 5, 25, &WHITEWASH, false);
    }
    p.rect(0, 4, 48, 2, WHITEWASH[2]).rect(0, 19, 48, 2, WHITEWASH[1]).rect(3, 25, 3, 3, WHITEWASH[0]).rect(42, 25, 3, 3, WHITEWASH[0]);
    p.done()
}

pub fn sink() -> Sprite {
    let mut p = pix(30, 76);
    p.rect(3, 0, 24, 28, STEEL[2]).rect(5, 2, 20, 24, GLASS[2]).line(8, 22, 16, 5, GLASS[4]).line(10, 23, 18, 6, GLASS[4]);
    p.rect(14, 38, 2, 5, STEEL[3]).rect(10, 37, 8, 2, STEEL[4]).poly_shade(&[(0.0, 43.0), (30.0, 43.0), (25.0, 54.0), (5.0, 54.0)], |x, y| ramp(&WHITEWASH, 0.95 - (y - 43) as f32 * 0.05, x, y)).rect(0, 43, 30, 2, WHITE).tube(11, 54, 8, 22, &WHITEWASH, false);
    p.done()
}

pub fn toilet() -> Sprite {
    let mut p = pix(34, 44);
    p.grad(0, 0, 13, 21, &WHITEWASH, 0.95, 0.7, false).rect(0, 0, 14, 3, WHITE).rect(9, 6, 5, 2, STEEL[3]).poly_shade(&[(3.0, 22.0), (34.0, 22.0), (28.0, 34.0), (12.0, 36.0)], |x, y| ramp(&WHITEWASH, 0.95 - (y - 22) as f32 * 0.035, x, y)).rect(3, 20, 31, 3, WHITE).rect(3, 23, 31, 1, WHITEWASH[1]).poly(&[(10.0, 34.0), (24.0, 34.0), (27.0, 44.0), (7.0, 44.0)], WHITEWASH[2]);
    p.done()
}

pub fn pot_plant(seed: i32) -> Sprite {
    let mut p = pix(40, 56);
    let r = [&BRICK, &TEAL, &BLUE][seed.rem_euclid(3) as usize];
    for i in 0..11 {
        let a = hash2(i, seed, 1381) * 2.6 - 1.3;
        let l = 20.0 + hash2(i, seed, 1399) * 20.0;
        let tip = v2(20.0, 38.0) + v2(a.sin(), -a.cos()) * l;
        let c = GREEN[1 + (i as usize) % 3];
        p.line(20, 40, tip.x as i32, tip.y as i32, GREEN[1]);
        for k in 0..5 {
            let q = v2(20.0, 38.0).lerp(tip, 0.55 + k as f32 * 0.11);
            p.disc(q.x, q.y, 2.6 - k as f32 * 0.4, 1.8, c);
        }
    }
    p.poly_shade(&[(9.0, 40.0), (31.0, 40.0), (27.0, 56.0), (13.0, 56.0)], |x, y| ramp(r, 0.8 - (x - 9) as f32 * 0.024, x, y)).rect(8, 38, 24, 4, r[3]).rect(8, 38, 24, 1, r[4]);
    p.done()
}

pub fn television() -> Sprite {
    let mut p = pix(50, 58);
    p.line(18, 14, 8, 0, STEEL[3]).line(24, 14, 34, 1, STEEL[3]).grad(0, 13, 50, 34, &WOOD, 0.62, 0.42, false).rect(0, 13, 50, 1, WOOD[4]).rect(4, 17, 33, 26, INK);
    for y in 0..24 {
        for x in 0..31 {
            let band = (y / 5 + x / 9) % 3;
            p.dot(5 + x, 18 + y, lit([0x7ab8c8, 0x94d0d0, 0x5a90b0][band as usize], if y % 2 == 0 { 200 } else { 150 }));
        }
    }
    p.disc(20.0, 32.0, 7.0, 6.0, lit(0xf0a040, 210)).rect(40, 19, 6, 6, BRASS[2]).rect(40, 28, 6, 6, BRASS[2]).rect(40, 38, 6, 1, INK).rect(6, 47, 3, 11, WOOD[1]).rect(41, 47, 3, 11, WOOD[1]);
    p.done()
}

/// Something to hang in a corner.
pub fn cobweb(n: i32) -> Sprite {
    let mut p = pix(n, n);
    let c = 0x9a94a8;
    for k in 0..5 {
        let a = V2::from_ang(k as f32 * 0.3927) * (n as f32 - 2.0);
        p.line(0, 0, a.x as i32, a.y as i32, c);
    }
    for j in 1..5 {
        let r = n as f32 * j as f32 * 0.21;
        for k in 0..4 {
            let (a, b) = (V2::from_ang(k as f32 * 0.3927) * r, V2::from_ang((k + 1) as f32 * 0.3927) * r);
            let m = (a + b) * 0.46;
            p.line(a.x as i32, a.y as i32, m.x as i32, m.y as i32, dim(c, 0.8)).line(m.x as i32, m.y as i32, b.x as i32, b.y as i32, dim(c, 0.8));
        }
    }
    p.done()
}

// ---- industry ----------------------------------------------------------------------------

/// A tall tank with bands and a gauge.
pub fn vessel(w: i32, h: i32, r: &Ramp) -> Sprite {
    let mut p = pix(w, h);
    let (fw, cap) = (w as f32, (w / 5).min(20));
    for y in 0..h - 8 {
        for x in 0..w {
            let u = (x as f32 + 0.5) / fw * 2.0 - 1.0;
            let top = cap as f32 * (1.0 - (1.0 - u * u).sqrt());
            if (y as f32) < top {
                continue;
            }
            let mut t = 0.7 - (u + 0.4).powi(2) * 0.42 + (noise2(x as f32 * 0.1, y as f32 * 0.03, 1409) - 0.5) * 0.12;
            if y % 46 == 40 {
                t -= 0.24;
            } else if y % 46 == 41 {
                t += 0.14;
            } else if y % 46 == 44 && x % 7 == 3 {
                t += 0.2;
            }
            p.dot(x, y, ramp(r, t, x, y));
        }
    }
    for x in [w / 8, w * 7 / 8 - 6] {
        p.rect(x, h - 8, 6, 8, IRON[1]).rect(x, h - 8, 6, 1, IRON[3]);
    }
    p.disc(fw * 0.5, h as f32 * 0.4, 8.0, 8.0, IRON[1]).disc(fw * 0.5, h as f32 * 0.4, 6.0, 6.0, WHITE).line(w / 2, h * 2 / 5, w / 2 + 4, h * 2 / 5 - 3, CRIMSON[2]);
    p.done()
}

/// Knobs, dials and small lamps.
pub fn console(w: i32, h: i32, seed: i32) -> Sprite {
    let mut p = pix(w, h);
    p.grad(0, 0, w, h, &STEEL, 0.56, 0.34, false).rect(0, 0, w, 1, STEEL[4]).rect(0, 0, 1, h, STEEL[3]).rect(w - 1, 0, 1, h, STEEL[0]).rect(0, h - 1, w, 1, STEEL[0]);
    let mut i = 0;
    for y in (4..h - 11).step_by(13) {
        let mut x = 4;
        while x < w - 11 {
            let (a, b) = (hash2(i, seed, 1423), hash2(i, seed, 1427));
            i += 1;
            if a < 0.26 {
                p.disc(x as f32 + 5.0, y as f32 + 5.0, 5.0, 5.0, IRON[1]).disc(x as f32 + 5.0, y as f32 + 5.0, 4.0, 4.0, WHITE);
                let v = V2::from_ang(-0.4 - b * 2.3) * 3.6;
                p.line(x + 5, y + 6, x + 5 + v.x as i32, y + 6 + v.y as i32, CRIMSON[2]);
                x += 12;
            } else if a < 0.5 {
                for k in 0..3 {
                    let c = [0x68e06a, 0xffb84a, 0xff5a4a, 0x6ac8ff][(hash2(i * 7 + k, seed, 1429) * 3.99) as usize];
                    let on = hash2(i * 5 + k, seed, 1433) < 0.65;
                    p.rect(x, y + k * 4, 3, 3, if on { lit(c, 230) } else { dim(c, 0.35) }).rect(x + 5, y + k * 4 + 1, 5, 1, IRON[1]);
                }
                x += 13;
            } else if a < 0.72 {
                p.rect(x, y, 18, 10, INK);
                for k in 0..16 {
                    let v = ((k as f32 * (0.4 + b)).sin() * 3.0) as i32;
                    p.dot(x + 1 + k, y + 5 + v, lit(0x7af08a, 220));
                }
                x += 21;
            } else if a < 0.88 {
                p.rect(x, y + 1, 3, 9, IRON[1]).rect(x - 1, y + 1 + (b * 6.0) as i32, 5, 3, CRIMSON[3]).rect(x + 7, y + 1, 3, 9, IRON[1]).rect(x + 6, y + 1 + ((1.0 - b) * 6.0) as i32, 5, 3, BRASS[3]);
                x += 14;
            } else {
                x += 7;
            }
        }
    }
    p.done()
}

/// Something that turns: a big fan.
pub fn fan_blades(d: i32) -> Sprite {
    let mut p = pix(d, d);
    let c = d as f32 / 2.0;
    for y in 0..d {
        for x in 0..d {
            let (u, v) = (x as f32 + 0.5 - c, y as f32 + 0.5 - c);
            let r = u.span(v);
            let a = v2(u, v).ang() + r / c * 0.7;
            let k = (a / 1.2566).rem_euclid(1.0);
            if r < c && r > c * 0.16 && k < 0.42 {
                p.dot(x, y, ramp(&STEEL, 0.28 + k * 1.2, x, y));
            }
        }
    }
    p.disc(c, c, c * 0.2, c * 0.2, IRON[2]).disc(c - 1.0, c - 1.0, c * 0.1, c * 0.1, IRON[4]);
    p.done()
}

pub fn gear(d: i32, teeth: i32, r: &Ramp) -> Sprite {
    let mut p = pix(d, d);
    let c = d as f32 / 2.0;
    for y in 0..d {
        for x in 0..d {
            let q = v2(x as f32 + 0.5 - c, y as f32 + 0.5 - c);
            let (l, a) = (q.len(), q.ang());
            let edge = if (a * teeth as f32 / std::f32::consts::TAU).rem_euclid(1.0) < 0.5 { c } else { c - (c * 0.16).max(3.0) };
            let hole = l > c * 0.3 && l < c * 0.62 && (a * 5.0 / std::f32::consts::TAU).rem_euclid(1.0) < 0.66;
            if l < edge && !hole && l > c * 0.1 {
                p.dot(x, y, ramp(r, 0.52 - (q.x + q.y) / d as f32 * 0.5 + if l > c * 0.76 { 0.1 } else { 0.0 }, x, y));
            }
        }
    }
    p.done()
}

/// Crossed bars between two rails: `w` by `h`.
pub fn truss(w: i32, h: i32, r: &Ramp) -> Sprite {
    let mut p = pix(w, h);
    let lying = w > h;
    let (l, t) = if lying { (w, h) } else { (h, w) };
    let mut set = |a: i32, b: i32, c: u32| {
        if lying {
            p.dot(a, b, c);
        } else {
            p.dot(b, a, c);
        }
    };
    let step = t.max(6);
    for a in 0..l {
        let k = a.rem_euclid(step * 2);
        let b = if k < step { k } else { step * 2 - k };
        let b = b * (t - 1) / step;
        for o in 0..2 {
            set(a, (b + o).min(t - 1), r[1 + o as usize]);
        }
        for o in 0..3 {
            set(a, o, r[3 - o as usize]);
            set(a, t - 1 - o, r[1 + (o as usize).min(1)]);
        }
        if a % step == 0 {
            for b in 0..t {
                set(a, b, r[2]);
            }
        }
    }
    p.done()
}

pub fn furnace(w: i32, h: i32) -> Sprite {
    let mut p = pix(w, h);
    for y in 0..h {
        for x in 0..w {
            p.dot(x, y, bricks(x, y, &BRICK, 0.72));
        }
    }
    p.rect(0, 0, w, 5, IRON[2]).rect(0, 0, w, 1, IRON[4]).rect(0, h - 4, w, 4, IRON[1]).rect(0, 0, 4, h, IRON[2]).rect(w - 4, 0, 4, h, IRON[1]);
    let (mx, my, mw, mh) = (w / 5, h * 2 / 5, w * 3 / 5, h * 2 / 5);
    p.rect(mx - 4, my - 4, mw + 8, mh + 8, IRON[2]).rect(mx - 4, my - 4, mw + 8, 1, IRON[4]);
    for y in 0..mh {
        for x in 0..mw {
            let n = noise2(x as f32 * 0.16, y as f32 * 0.12, w as u32) + y as f32 / mh as f32 * 0.5;
            p.dot(mx + x, my + y, if n > 1.0 { lit(0xfff0a8, 255) } else if n > 0.76 { lit(0xffb03c, 255) } else if n > 0.5 { lit(0xec641e, 240) } else { lit(0x9c2e16, 200) });
        }
    }
    for x in (mx + 5..mx + mw).step_by(9) {
        p.rect(x, my, 2, mh, IRON[1]);
    }
    p.done()
}

/// A bucket for molten metal, on a hook.
pub fn ladle(chain: i32) -> Sprite {
    let mut p = pix(56, chain + 50);
    for y in (0..chain).step_by(5) {
        p.rect(27, y, 2, 4, STEEL[2]).dot(26, y + 1, STEEL[3]).dot(29, y + 2, STEEL[1]);
    }
    p.line(28, chain, 5, chain + 14, IRON[3]).line(28, chain, 50, chain + 14, IRON[3]);
    let y = chain as f32;
    p.poly_shade(&[(2.0, y + 14.0), (54.0, y + 14.0), (45.0, y + 50.0), (11.0, y + 50.0)], |x, _| ramp(&IRON, 0.8 - (x as f32 - 16.0).abs() * 0.017, x, 0));
    p.rect(0, chain + 12, 56, 4, IRON[3]).rect(0, chain + 12, 56, 1, IRON[4]).rect(5, chain + 9, 46, 4, lit(0xffb03c, 255)).rect(10, chain + 9, 24, 2, lit(0xffe898, 255)).rect(44, chain + 14, 2, 12, lit(0xf0641e, 230));
    p.done()
}

/// Yellow and black, with a word of warning: 0 hot, 1 voltage, 2 toxic, 3 falling things.
pub fn warning(what: u32) -> Sprite {
    let mut p = pix(30, 27);
    p.poly(&[(15.0, 0.0), (30.0, 27.0), (0.0, 27.0)], INK).poly(&[(15.0, 4.0), (26.5, 25.0), (3.5, 25.0)], GLOW);
    match what {
        0 => p.poly(&[(15.0, 9.0), (20.0, 18.0), (15.0, 23.0), (10.0, 18.0)], INK).disc(15.0, 19.0, 2.0, 2.5, GLOW),
        1 => p.poly(&[(17.0, 8.0), (11.0, 17.0), (15.0, 17.0), (13.0, 24.0), (20.0, 14.0), (16.0, 14.0)], INK),
        2 => p.disc(15.0, 15.0, 4.5, 4.0, INK).rect(12, 18, 7, 4, INK).rect(13, 14, 2, 2, GLOW).rect(16, 14, 2, 2, GLOW).rect(14, 20, 1, 2, GLOW).rect(16, 20, 1, 2, GLOW),
        _ => p.disc(15.0, 13.0, 4.0, 3.5, INK).rect(14, 8, 2, 2, INK).rect(14, 18, 2, 5, INK).rect(12, 20, 6, 1, INK),
    };
    p.done()
}

pub fn locker(r: &Ramp, seed: i32) -> Sprite {
    let mut p = pix(66, 78);
    for i in 0..3 {
        let x = i * 22;
        p.grad(x, 0, 22, 75, r, 0.66, 0.46, false).rect(x, 0, 22, 1, r[4]).rect(x, 0, 1, 75, r[3]).rect(x + 21, 0, 1, 75, r[0]).rect(x + 5, 7, 12, 1, r[0]).rect(x + 5, 10, 12, 1, r[0]).rect(x + 5, 13, 12, 1, r[0]).rect(x + 16, 38, 2, 6, STEEL[3]);
        if hash2(i, seed, 1439) < 0.4 {
            p.stamp(&poster(seed + i), x - 2, 20).rect(x, 20, 1, 36, r[1]);
        }
    }
    p.rect(0, 75, 66, 3, INK);
    p.done()
}

// ---- the laboratory ----------------------------------------------------------------------

/// A glass cylinder with something in it: 0 a seedling, 1 a gourd, 2 a sprout with eyes, 3 only liquid.
pub fn specimen(h: i32, c: u32, what: u32) -> Sprite {
    let mut p = pix(52, h);
    let dark = mix(c, 0x10201c, 0.7);
    p.grad(0, h - 16, 52, 16, &STEEL, 0.6, 0.3, false).rect(0, h - 16, 52, 1, STEEL[4]).grad(2, 0, 48, 12, &STEEL, 0.72, 0.4, false).rect(2, 0, 48, 1, STEEL[4]).rect(20, h - 11, 12, 4, lit(c, 230)).rect(8, h - 10, 5, 2, INK).rect(38, h - 10, 5, 2, INK);
    for y in 12..h - 16 {
        for x in 5..47 {
            let u = (x as f32 - 25.5) / 21.0;
            let mut k = 0.62 - (u + 0.2).powi(2) * 0.5 + (y as f32 / h as f32) * 0.2;
            if x == 9 || x == 10 || x == 42 {
                k += 0.36;
            }
            p.dot(x, y, lit(mix(dark, c, (k + (bayer(x, y) - 0.5) * 0.14).clamp(0.0, 1.0)), 150));
        }
    }
    let (m, y) = (lit(mix(c, 0x0c1a18, 0.82), 60), (12 + h - 16) as f32 / 2.0);
    match what {
        0 => {
            p.line(26, y as i32 + 24, 26, y as i32 - 6, m).disc(20.0, y - 6.0, 7.0, 3.5, m).disc(32.0, y - 10.0, 7.0, 3.5, m).disc(26.0, y + 25.0, 5.0, 4.0, m).line(24, y as i32 + 28, 18, y as i32 + 36, m).line(28, y as i32 + 28, 33, y as i32 + 38, m);
        }
        1 => {
            p.disc(26.0, y - 10.0, 12.0, 10.0, m).rect(25, y as i32 - 25, 3, 7, m).disc(26.0, y + 9.0, 8.0, 11.0, m).line(19, y as i32 + 4, 12, y as i32 + 16, m).line(33, y as i32 + 4, 39, y as i32 + 14, m).rect(21, y as i32 + 18, 3, 14, m).rect(29, y as i32 + 18, 3, 14, m).rect(21, y as i32 - 12, 3, 3, lit(c, 240)).rect(29, y as i32 - 12, 3, 3, lit(c, 240));
        }
        2 => {
            for (x, l) in [(14, 30), (22, 44), (31, 36), (38, 24)] {
                let top = h - 17 - l;
                p.rect(x, top, 2, l, m).disc(x as f32 + 1.0, top as f32, 4.0, 3.5, m).rect(x, top - 1, 2, 2, lit(0xffe080, 240));
            }
        }
        _ => {}
    }
    p.done()
}

/// A screen: 0 waves, 1 lines of text, 2 a map of dots, 3 bars, 4 a slow heartbeat.
pub fn screen(w: i32, h: i32, what: u32, c: u32, seed: i32) -> Sprite {
    let mut p = pix(w, h);
    p.rect(0, 0, w, h, IRON[1]).rect(0, 0, w, 1, IRON[4]).rect(0, 0, 1, h, IRON[3]).rect(2, 2, w - 4, h - 5, lit(mix(c, 0x081018, 0.86), 60)).dot(w - 4, h - 2, lit(0x68e06a, 255));
    let (iw, ih) = (w - 8, h - 11);
    let (on, soft) = (lit(c, 235), lit(mix(c, 0x081018, 0.55), 130));
    match what {
        0 => {
            for x in 0..iw {
                let a = (x as f32 * 0.31 + seed as f32).sin() * ih as f32 * 0.32;
                let b = (x as f32 * 0.17 + seed as f32 * 2.0).sin() * ih as f32 * 0.4;
                p.dot(4 + x, 4 + ih / 2 + b as i32, soft).dot(4 + x, 4 + ih / 2 + a as i32, on);
            }
        }
        1 => {
            for (j, y) in (0..ih).step_by(4).enumerate() {
                let mut x = (hash2(j as i32, seed, 1447) * 3.0) as i32 * 4;
                let mut i = 0;
                while x < iw - 4 {
                    let l = 2 + (hash2(i, j as i32 * 7 + seed, 1451) * 9.0) as i32;
                    p.rect(4 + x, 4 + y, l.min(iw - x), 1, if hash2(i, j as i32, 1453) < 0.3 { on } else { soft });
                    x += l + 2;
                    i += 1;
                    if hash2(i, j as i32 + seed, 1459) < 0.2 {
                        break;
                    }
                }
            }
        }
        2 => {
            for y in (0..ih).step_by(3) {
                for x in (0..iw).step_by(3) {
                    if noise2(x as f32 * 0.09, y as f32 * 0.12, seed as u32 + 7) > 0.52 {
                        p.dot(4 + x, 4 + y, soft);
                    }
                }
            }
            for i in 0..4 {
                let (x, y) = ((hash2(i, seed, 1471) * (iw - 6) as f32) as i32, (hash2(i, seed, 1481) * (ih - 6) as f32) as i32);
                p.rect(5 + x, 5 + y, 3, 3, lit(0xff6a4a, 240));
            }
        }
        3 => {
            for i in 0..iw / 5 {
                let t = (hash2(i, seed, 1483) * ih as f32) as i32;
                p.rect(4 + i * 5, 4 + ih - t, 4, t, if t > ih * 3 / 4 { lit(0xff6a4a, 230) } else { on });
            }
        }
        _ => {
            for x in 0..iw {
                let k = x % 26;
                let v = match k {
                    12 => -3,
                    13 => -ih / 2 + 1,
                    14 => ih / 3,
                    15 => -2,
                    _ => 0,
                };
                p.dot(4 + x, 4 + ih / 2 + v, on);
                if (13..15).contains(&k) {
                    p.rect(4 + x, 4 + ih / 2 + v.min(0), 1, v.abs(), on);
                }
            }
        }
    }
    p.done()
}

/// A cabinet full of computers.
pub fn rack(h: i32, seed: i32) -> Sprite {
    let mut p = pix(40, h);
    p.rect(0, 0, 40, h, IRON[1]).rect(0, 0, 40, 1, IRON[4]).rect(0, 0, 1, h, IRON[3]).rect(39, 0, 1, h, IRON[0]);
    for (j, y) in (4..h - 10).step_by(9).enumerate() {
        p.rect(3, y, 34, 7, IRON[2]).rect(3, y, 34, 1, IRON[3]);
        for i in 0..5 {
            let a = hash2(i, j as i32 * 3 + seed, 1487);
            if a < 0.7 {
                p.rect(5 + i * 4, y + 3, 2, 2, lit([0x68e06a, 0x6ac8ff, 0xffb84a][(a * 4.2) as usize % 3], 240));
            }
        }
        p.rect(27, y + 2, 8, 1, IRON[0]).rect(27, y + 4, 8, 1, IRON[0]);
    }
    p.done()
}

/// A table with glassware.
pub fn lab_table(w: i32, seed: i32) -> Sprite {
    let mut p = pix(w, 62);
    p.rect(0, 30, w, 4, WHITEWASH[3]).rect(0, 30, w, 1, WHITE).rect(0, 33, w, 1, WHITEWASH[1]).rect(3, 34, 3, 28, STEEL[2]).rect(w - 6, 34, 3, 28, STEEL[2]).rect(3, 52, w - 6, 2, STEEL[1]);
    p.grad(w / 3, 36, w / 3, 22, &WHITEWASH, 0.7, 0.5, false).rect(w / 3 + 4, 42, w / 3 - 8, 1, STEEL[1]).rect(w / 3 + 4, 50, w / 3 - 8, 1, STEEL[1]);
    let (mut x, mut i) = (5, 0);
    while x < w - 18 {
        let (a, b) = (hash2(i, seed, 1489), hash2(i, seed, 1493));
        i += 1;
        let c = [0x62e08a, 0xff8a4a, 0x6ac8ff, 0xe06ad0, 0xffd75e][(b * 4.99) as usize];
        if a < 0.3 {
            p.poly(&[(x as f32 + 5.0, 12.0), (x as f32 + 9.0, 12.0), (x as f32 + 14.0, 30.0), (x as f32, 30.0)], GLASS[1]).poly(&[(x as f32 + 3.0, 21.0), (x as f32 + 11.0, 21.0), (x as f32 + 13.0, 29.0), (x as f32 + 1.0, 29.0)], lit(c, 120)).rect(x + 4, 10, 6, 2, GLASS[3]);
            x += 17;
        } else if a < 0.55 {
            for k in 0..4 {
                let c = [0x62e08a, 0xff8a4a, 0x6ac8ff, 0xe06ad0][((k as f32 + b * 4.0) as usize) % 4];
                p.rect(x + k * 5, 14, 3, 15, GLASS[1]).rect(x + k * 5, 20, 3, 9, lit(c, 130));
            }
            p.rect(x - 1, 22, 21, 3, WOOD[2]).rect(x - 1, 22, 21, 1, WOOD[4]);
            x += 24;
        } else if a < 0.72 {
            // A microscope.
            p.rect(x, 28, 14, 2, IRON[1]).rect(x + 9, 12, 3, 17, IRON[2]).line(x + 3, 10, x + 8, 20, IRON[3]).line(x + 4, 10, x + 9, 20, IRON[2]).line(x + 5, 10, x + 10, 20, IRON[1]).rect(x + 3, 24, 8, 1, STEEL[3]);
            x += 20;
        } else if a < 0.86 {
            p.stamp(&screen(26, 21, (b * 4.99) as u32, c, seed + i), x, 8).rect(x + 10, 29, 6, 1, IRON[2]);
            x += 30;
        } else {
            x += 9;
        }
    }
    p.done()
}

pub fn whiteboard(w: i32, h: i32, seed: i32) -> Sprite {
    let mut p = pix(w, h);
    p.rect(0, 0, w, h, STEEL[2]).rect(2, 2, w - 4, h - 5, WHITE).rect(6, h - 3, w - 12, 2, STEEL[4]);
    // Somebody had an idea.
    let c = [BLUE[1], CRIMSON[2], GREEN[1]];
    let y = h / 2;
    p.line(8, h - 9, 8, 7, c[0]).line(8, h - 9, w / 2 - 6, h - 9, c[0]);
    for x in 0..w / 2 - 16 {
        let t = x as f32 / (w / 2 - 16) as f32;
        p.dot(9 + x, h - 10 - ((h - 20) as f32 * t * t) as i32, c[1]);
    }
    p.disc(w as f32 * 0.72, y as f32 - 2.0, 9.0, 7.0, c[2]).disc(w as f32 * 0.72, y as f32 - 2.0, 8.0, 6.0, WHITE).line(w * 72 / 100, y - 9, w * 72 / 100 + 2, y - 13, c[2]).line(w * 72 / 100 + 10, y - 4, w - 9, y - 10, c[0]);
    for i in 0..4 {
        p.rect(w * 60 / 100, y + 9 + i * 3, 8 + (hash2(i, seed, 1499) * 14.0) as i32, 1, c[(i % 2) as usize]);
    }
    p.done()
}

/// A robot arm that hangs from a rail.
pub fn robot_arm() -> Sprite {
    let mut p = pix(46, 78);
    p.rect(10, 0, 26, 8, STEEL[2]).rect(10, 0, 26, 1, STEEL[4]).tube(18, 8, 10, 22, &ORANGE, false).ball(23.0, 32.0, 7.0, 7.0, &STEEL);
    for k in 0..6 {
        p.line(22 + k, 34, 8 + k, 56, ORANGE[1 + (k as usize) / 2]);
    }
    p.ball(12.0, 57.0, 6.0, 6.0, &STEEL).rect(10, 62, 4, 6, STEEL[2]).line(9, 68, 5, 76, STEEL[3]).line(14, 68, 18, 76, STEEL[3]).rect(11, 68, 2, 3, lit(0xff5a4a, 240));
    p.done()
}

// ---- more of the same --------------------------------------------------------------------

/// A pipe with flanges, lying or standing.
pub fn pipe(l: i32, d: i32, r: &Ramp, lying: bool) -> Sprite {
    let mut p = if lying { pix(l, d + 4) } else { pix(d + 4, l) };
    if lying {
        p.tube(0, 2, l, d, r, true);
    } else {
        p.tube(2, 0, d, l, r, false);
    }
    for a in (0..l - 20).step_by(96).chain([l - 6]) {
        if lying {
            p.grad(a, 0, 6, d + 4, r, 0.9, 0.16, false).rect(a + 5, 0, 1, d + 4, r[0]);
        } else {
            p.grad(0, a, d + 4, 6, r, 0.9, 0.16, true).rect(0, a + 5, d + 4, 1, r[0]);
        }
    }
    p.done()
}

/// The barred end of a drain.
pub fn outlet(d: i32) -> Sprite {
    let c = d as f32 / 2.0;
    let mut p = pix(d, d);
    p.shade_disc(c, c, c, c, |u, v, (x, y)| {
        let l = u.span(v);
        if l > 0.76 {
            ramp(&STONE, 0.62 - (u + v) * 0.24, x, y)
        } else if x % 7 < 2 {
            ramp(&IRON, 0.5 - u * 0.3, x, y)
        } else {
            0x0c0a10
        }
    });
    p.done()
}

/// A handrail.
pub fn railing(w: i32, r: &Ramp) -> Sprite {
    let mut p = pix(w, 34);
    for x in (0..w).step_by(26).chain([w - 2]) {
        p.rect(x, 2, 2, 32, r[2]).rect(x, 2, 1, 32, r[3]);
    }
    p.rect(0, 0, w, 3, r[2]).rect(0, 0, w, 1, r[4]).rect(0, 16, w, 2, r[1]).rect(0, 16, w, 1, r[2]);
    p.done()
}

/// The hammer of a big press.
pub fn press_head(w: i32, h: i32) -> Sprite {
    let mut p = pix(w, h);
    p.tube(w / 2 - 11, 0, 22, h - 40, &STEEL, false).grad(0, h - 46, w, 38, &IRON, 0.8, 0.4, false).rect(0, h - 46, w, 1, IRON[4]);
    for x in 0..w {
        for y in h - 30..h - 20 {
            p.dot(x, y, if (x + y).rem_euclid(18) < 9 { BRASS[3] } else { INK });
        }
    }
    p.grad(6, h - 8, w - 12, 8, &STEEL, 0.9, 0.5, false);
    p.done()
}

/// Something sprayed on a wall.
pub fn graffiti(word: &str, r: &Ramp, edge: u32, k: i32) -> Sprite {
    let (w, h) = (font::width(word) * k + 14, 9 * k + 12);
    let mut p = pix(w, h);
    for (x, y) in [(-2, 0), (2, 0), (0, -2), (0, 2), (4, 4), (3, 3), (-2, -2), (2, -2), (-2, 2)] {
        write(&mut p, 5 + x, 4 + y, word, edge, k);
    }
    let ink = 0x00ff_00fe;
    write(&mut p, 5, 4, word, ink, k);
    let mut s = p.done();
    for y in 0..h {
        for x in 0..w {
            if s.get(x, y) == ink {
                s.put(x, y, ramp(r, 1.0 - y as f32 / (7 * k) as f32 * 0.8, x, y), Mat::Wood);
            }
        }
    }
    // It ran a little.
    for i in 0..5 {
        let x = 6 + (hash2(i, w, 1753) * (w - 14) as f32) as i32;
        let l = 3 + (hash2(i, w, 1759) * 7.0) as i32;
        for y in 7 * k..(7 * k + l).min(h) {
            s.put(x, y, r[1], Mat::Wood);
        }
    }
    s
}

/// What is on at the cinema.
pub fn marquee(w: i32, a: &str, b: &str) -> Sprite {
    let mut p = pix(w, 44);
    p.rect(0, 0, w, 44, CRIMSON[1]).rect(0, 0, w, 1, CRIMSON[4]).rect(6, 6, w - 12, 32, lit(0xfff4da, 210)).rect(6, 21, w - 12, 1, lit(0xd8c4a8, 180));
    for (y, s) in [(10, a), (25, b)] {
        write(&mut p, w / 2 - font::width(s) / 2, y, s, if y == 10 { CRIMSON[1] } else { INK }, 1);
    }
    p.done()
}

/// Little bulbs all around a sign. `which` picks every third.
pub fn bulbs(w: i32, h: i32, which: i32, c: u32) -> Sprite {
    let mut p = pix(w, h);
    let mut i = 0;
    let mut one = |p: &mut Pix, x: i32, y: i32| {
        if i % 3 == which {
            p.rect(x, y, 3, 3, lit(c, 255)).dot(x + 1, y + 1, lit(0xffffff, 255));
        }
        i += 1;
    };
    for x in (0..w - 3).step_by(8) {
        one(&mut p, x, 0);
    }
    for y in (8..h - 3).step_by(8) {
        one(&mut p, w - 3, y);
    }
    for x in (0..w - 3).step_by(8).rev() {
        one(&mut p, x, h - 3);
    }
    for y in (8..h - 3).step_by(8).rev() {
        one(&mut p, 0, y);
    }
    p.done()
}

/// An old drum to keep warm at.
pub fn brazier() -> Sprite {
    let mut p = pix(24, 30);
    p.tube(1, 2, 22, 28, &RUST_DARK, false).rect(0, 1, 24, 3, RUST_DARK[3]).rect(0, 10, 24, 2, RUST_DARK[1]).rect(0, 20, 24, 2, RUST_DARK[1]);
    for (x, y) in [(5, 14), (11, 15), (17, 14), (8, 25), (15, 24)] {
        p.rect(x, y, 3, 3, lit(0xff962c, 240));
    }
    p.done()
}
pub const RUST_DARK: Ramp = [0x2a1a1c, 0x442824, 0x64382c, 0x8a5038, 0xb47850];

/// A lamp in a cage, for places that are always wet.
pub fn bulkhead(on: bool) -> Sprite {
    let mut p = pix(16, 14);
    p.rect(0, 0, 16, 3, IRON[2]).rect(0, 0, 16, 1, IRON[4]).ball(8.0, 6.0, 6.5, 7.0, &IRON).disc(8.0, 6.0, 5.0, 5.5, if on { lit(0xffe6a8, 255) } else { STEEL[1] }).rect(5, 3, 1, 10, IRON[1]).rect(10, 3, 1, 10, IRON[1]).rect(2, 7, 12, 1, IRON[1]);
    p.done()
}

/// Iron rungs in a wall.
pub fn rungs(h: i32) -> Sprite {
    let mut p = pix(22, h);
    for x in [0, 19] {
        p.rect(x, 0, 3, h, IRON[2]).rect(x, 0, 1, h, IRON[4]);
    }
    for y in (4..h).step_by(11) {
        p.rect(3, y, 16, 2, IRON[2]).rect(3, y, 16, 1, IRON[3]);
    }
    p.done()
}

pub fn rat() -> Sprite {
    let mut p = pix(20, 8);
    p.ball(11.0, 5.0, 5.0, 3.0, &IRON).ball(16.0, 5.0, 3.0, 2.2, &IRON).dot(17, 4, WHITE).rect(14, 2, 2, 2, IRON[3]).line(6, 6, 0, 3, MELON[2]).rect(9, 7, 1, 1, MELON[2]).rect(14, 7, 1, 1, MELON[2]).dot(19, 5, MELON[3]);
    p.done()
}

/// Cable drums, crates and rolls of something, for the back of a store room.
pub fn stock(w: i32, h: i32, seed: i32) -> Sprite {
    let mut p = pix(w, h);
    let rows = (h / 42).max(1);
    for x in [0, w - 4] {
        p.rect(x, 0, 4, h, IRON[2]).rect(x, 0, 1, h, IRON[4]);
    }
    for j in 0..rows {
        let y = (j + 1) * h / rows - 4;
        p.rect(0, y, w, 4, BRASS[1]).rect(0, y, w, 1, BRASS[3]);
        let (mut x, mut i) = (7, 0);
        while x < w - 34 {
            let (a, b) = (hash2(i, seed * 5 + j, 1777), hash2(i, seed * 5 + j, 1783));
            i += 1;
            let t = 16 + (b * 14.0) as i32;
            if a < 0.45 {
                let l = 22 + (b * 14.0) as i32;
                p.grad(x, y - t, l, t, &TAN, 0.74, 0.46, false).rect(x, y - t, l, 1, TAN[4]).rect(x + l / 2 - 2, y - t, 4, t, TAN[1]).rect(x + 3, y - 8, 7, 4, PAPER[4]);
                x += l + 3;
            } else if a < 0.62 {
                p.ball(x as f32 + 13.0, y as f32 - 13.0, 13.0, 13.0, &WOOD).disc(x as f32 + 13.0, y as f32 - 13.0, 5.0, 5.0, WOOD[0]);
                x += 29;
            } else if a < 0.82 {
                let r = [&TEAL, &CRIMSON, &BRASS][(b * 2.99) as usize];
                for k in 0..2 {
                    p.tube(x + k * 13, y - 20, 12, 20, r, false).rect(x + k * 13, y - 12, 12, 5, PAPER[3]);
                }
                x += 29;
            } else {
                x += 12;
            }
        }
    }
    p.done()
}