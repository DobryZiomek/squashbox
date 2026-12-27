//! More backdrops: a city at night, a foundry, farmland, caves, canyons, mountains, the sea, a fair,
//! and one that is made up from a number.

use super::scenery::{alone, clouds, far, moon, stars};
use crate::gfx::backdrop::*;
use crate::gfx::pix::*;
use crate::math::*;
use std::f32::consts::TAU;

// ---- parts -------------------------------------------------------------------------------

/// Fat clouds with flat feet: lit, middle and shaded colour.
pub(super) fn cumulus(s: &mut Strip, n: usize, rng: &mut Rng, size: f32, c: [u32; 3]) {
    for _ in 0..n {
        let k = size * rng.range(0.6, 1.25);
        let (cx, cy) = (rng.f() * s.w as f32, rng.range(k * 1.1, s.h as f32 - 4.0));
        for i in 0..11 {
            let t = i as f32 / 5.0 - 1.0;
            let r = k * (0.62 - 0.4 * t.abs()) * rng.range(0.75, 1.2);
            let (x, y) = (cx + t * k * 1.8, cy - r * 0.5);
            s.disc(x, y, r, r, |u, v, px, py| {
                let foot = cy + ((px as f32 * 0.21).sin() * 1.4).round();
                if py as f32 > foot {
                    return 0;
                }
                let t = v * 0.72 + u * 0.36 + bayer(px, py) * 0.4 + if foot - (py as f32) < k * 0.16 { 0.5 } else { 0.0 };
                if t < 0.06 {
                    c[0]
                } else if t < 0.62 {
                    c[1]
                } else {
                    c[2]
                }
            });
        }
    }
}

/// Sharp mountains, lit from the left, with snow on top if there are colours for it.
pub(super) fn peaks(s: &mut Strip, n: usize, base: f32, high: f32, rng: &mut Rng, sun: u32, dark: u32, snow: Option<(u32, u32)>) {
    let w = s.w as f32;
    let mut all: Vec<(f32, f32, f32)> = (0..n).map(|i| ((i as f32 + rng.range(0.1, 0.9)) / n as f32 * w, high * rng.range(0.5, 1.0), rng.range(0.5, 0.9))).collect();
    // The low ones stand in front.
    all.sort_by(|a, b| a.1.total_cmp(&b.1));
    let seed = rng.below(9999) as u32;
    for x in 0..s.w {
        let fx = x as f32;
        let t = fx / w * TAU;
        let rough = (t * 23.0).sin() * 2.2 + (t * 61.0 + 1.0).sin() * 1.5 + (t * 131.0).sin() * 0.8;
        let here: Vec<(f32, f32, f32)> = all
            .iter()
            .map(|&(px, h, steep)| {
                let mut d = fx - px;
                d -= (d / w).round() * w;
                (base - h + d.abs() * steep + rough * (d.abs() / 14.0).min(1.0), d, h)
            })
            .collect();
        let first = here.iter().map(|m| m.0).fold(base + 10.0 + rough, f32::min);
        for y in (first as i32).max(0)..s.h {
            let Some(&best) = here.iter().find(|m| y as f32 >= m.0.floor()) else {
                s.set(x, y, dark);
                continue;
            };
            let down = y as f32 - (base - best.2);
            let fold = (noise2(y as f32 * 0.06, best.2, seed) - 0.5) * down * 0.8 + (noise2(best.1 * 0.05, y as f32 * 0.04, seed + 1) - 0.5) * down * 0.5;
            let sunny = best.1 + fold < 0.0;
            let line = high * 0.36 + (hash2(x / 3, 0, seed) - 0.5) * 16.0 + (noise2(fx * 0.05, 0.0, seed) - 0.5) * 30.0;
            let c = match snow {
                Some((a, b)) if down < line => if sunny { a } else { b },
                _ => if sunny { sun } else { dark },
            };
            let near = d_edge(y, best.0);
            // Mist at the foot, so that no edge shows where the picture ends.
            let mist = (y as f32 - base + 44.0) / (s.h as f32 - base + 40.0);
            s.set(x, y, if near { mix(c, 0xffffff, 0.12) } else if mist > bayer(x, y) { dark } else if bayer(x, y) < 0.16 { mix(c, dark, 0.4) } else { c });
        }
    }
}

fn d_edge(y: i32, top: f32) -> bool {
    y - (top as i32) < 1
}

/// Noise that repeats after `nx` by `ny` cells.
pub(super) fn tnoise(x: f32, y: f32, nx: i32, ny: i32, seed: u32) -> f32 {
    let (ix, iy) = (x.floor() as i32, y.floor() as i32);
    let s = |t: f32| t * t * (3.0 - 2.0 * t);
    let (u, v) = (s(x - ix as f32), s(y - iy as f32));
    let h = |i: i32, j: i32| hash2(i.rem_euclid(nx), j.rem_euclid(ny), seed);
    lerp(lerp(h(ix, iy), h(ix + 1, iy), u), lerp(h(ix, iy + 1), h(ix + 1, iy + 1), u), v)
}

/// The sun and the light around it.
pub(super) fn sun(across: f32, up: i32, r: f32, core: u32, halo: u32) -> Layer {
    alone(across, up, r * 2.8, |s, c| {
        s.disc(c, c, r * 2.8, r * 2.8, |u, v, px, py| if (1.0 - u.span(v)) * 0.55 > bayer(px, py) { halo } else { 0 });
        s.disc(c, c, r, r, |_, _, _, _| core);
    })
}

// ---- the city ----------------------------------------------------------------------------

fn tower(s: &mut Strip, x: i32, w: i32, h: i32, c: u32, near: bool, glow: f32, rng: &mut Rng) {
    let (foot, top) = (s.h, s.h - h);
    let (hi, lo) = (mix(c, 0xb8a0e0, 0.16), dim(c, 0.8));
    s.rect(x, top, w, h, c);
    s.rect(x, top, 2, h, hi);
    s.rect(x + w - 3, top, 3, h, lo);
    match rng.below(6) {
        0 => {
            s.rect(x + w / 5, top - 9, w * 3 / 5, 9, c);
            s.rect(x + w / 5, top - 9, 1, 9, hi);
            s.rect(x + w * 2 / 5, top - 17, w / 5, 8, c);
        }
        1 => {
            s.rect(x + w / 2, top - 30, 1, 30, hi);
            s.rect(x + w / 2 - 2, top - 18, 5, 1, hi);
            s.rect(x + w / 2, top - 31, 1, 2, lit(0xff5a4a, 255));
        }
        2 => {
            s.rect(x + 6, top - 13, 12, 9, lo);
            s.line(v2(x as f32 + 5.0, top as f32 - 13.0), v2(x as f32 + 11.0, top as f32 - 18.0), 1, lo);
            s.line(v2(x as f32 + 12.0, top as f32 - 18.0), v2(x as f32 + 18.0, top as f32 - 13.0), 1, lo);
            s.rect(x + 7, top - 4, 1, 4, lo);
            s.rect(x + 16, top - 4, 1, 4, lo);
        }
        3 => {
            for i in 0..w / 2 {
                s.rect(x + i * 2, top - i / 2, 2, i / 2 + 1, c);
            }
        }
        4 => s.rect(x + w - 14, top - 6, 10, 6, lo),
        _ => {}
    }
    let (dx, dy, ww, wh) = if near { (7, 9, 3, 5) } else { (4, 6, 2, 2) };
    let mut y = top + 6;
    while y < foot - 4 {
        // Whole floors that are lit, sometimes.
        let floor = rng.chance(0.07);
        let mut i = x + 5;
        while i < x + w - 4 - ww {
            if floor || rng.chance(glow) {
                let k = [0xffd58a, 0xffb860, 0xffe9b8, 0x9ad0e8, 0xffc46a][rng.below(5)];
                s.rect(i, y, ww, wh, lit(if near { dim(k, 0.92) } else { mix(k, c, 0.3) }, 210));
            } else if near {
                s.rect(i, y, ww, wh, mix(c, 0x0a0a1c, 0.35));
            }
            i += dx;
        }
        y += dy;
    }
}

/// Rooftops and lit windows under a violet night.
pub fn city(horizon: f32) -> Backdrop {
    let mut rng = Rng::new(301);
    let mut b = Backdrop::new(horizon, 640, 500, &[(0.0, 0x0a0c20), (0.4, 0x17183a), (0.66, 0x33275a), (0.84, 0x63386a), (0.95, 0x9c4f6a), (1.0, 0xc56e62)]);
    b.layers.push(far(Strip::new(1200, 420), 0.02, -520, |s| stars(s, 210, 300, &mut rng)));
    b.layers.push(alone(0.72, 300, 48.0, |s, c| moon(s, c, c, 30.0, [0xf4ead2, 0xcfc0c0, 0x4a4078])));
    let mut c = Strip::new(1300, 200);
    clouds(&mut c, 14, &mut rng, 0x6a4a78, 0x2e2952);
    let mut c = c.layer(0.045, -330, 0);
    c.drift = 2.4;
    b.layers.push(c);
    for (i, (depth, col, tall, wide, glow)) in [(0.08, 0x4a3868, 190.0, 26.0, 0.12), (0.17, 0x33295a, 230.0, 36.0, 0.16), (0.32, 0x211c42, 210.0, 58.0, 0.2)].into_iter().enumerate() {
        let mut s = Strip::new(1200, 300);
        let mut x = 0;
        while x < 1200 {
            let w = (wide * rng.range(0.7, 1.4)) as i32;
            let h = (tall * (0.34 + 0.66 * rng.f().powf(1.7))) as i32 + 30;
            tower(&mut s, x, w.min(1200 - x + 8), h, mix(col, 0x141230, rng.f() * 0.3), i == 2, glow, &mut rng);
            x += w + if rng.chance(0.3) { rng.below(14) as i32 } else { 0 };
        }
        b.layers.push(s.layer(depth, -264 + i as i32 * 6, col));
    }
    b
}

// ---- halls -------------------------------------------------------------------------------

/// Soot-black brick, steel columns, and tall windows with the last light behind them.
pub fn works(horizon: f32) -> Backdrop {
    let mut b = Backdrop::new(horizon, 8, 4, &[(0.0, 0x1c161c), (1.0, 0x1c161c)]);
    let (w, h) = (512, 440);
    let mut s = Strip::new(w, h);
    for y in 0..h {
        for x in 0..w {
            let row = y / 8;
            let bx = (x + (row & 1) * 8).rem_euclid(w);
            let mut t = 0.2 + hash2(bx / 16, row, 61) * 0.22 + tnoise(x as f32 / 64.0, y as f32 / 55.0, 8, 8, 62) * 0.2;
            if bx % 16 == 0 || y % 8 == 0 {
                t -= 0.16;
            }
            s.set(x, y, mix(ramp(&pal::BRICK, t, x, y), 0x241c28, 0.52));
        }
    }
    for x0 in [70, 326] {
        for y in 60..330 {
            for x in x0..x0 + 116 {
                let u = (x - x0 - 58) as f32 / 58.0;
                let arch = 60.0 + 44.0 * (1.0 - (1.0 - u * u).max(0.0).sqrt());
                if (y as f32) < arch {
                    continue;
                }
                let frame = (y as f32) < arch + 4.0 || x < x0 + 4 || x >= x0 + 112 || y >= 325;
                let bar = (x - x0) % 28 < 2 || (y - 60) % 36 < 2;
                let glow = 1.0 - (y - 60) as f32 / 330.0;
                let c = if frame {
                    0x3c3440
                } else if bar {
                    0x2c2632
                } else if hash2((x - x0) / 28 + x0, (y - 60) / 36, 63) < 0.12 {
                    0x181420
                } else {
                    lit(mix(0xe07a44, 0x6a3448, (glow + (bayer(x, y) - 0.5) * 0.16).clamp(0.0, 1.0)), 90)
                };
                s.set(x, y, c);
            }
        }
    }
    for x0 in [6, 262] {
        for y in 0..h {
            for (i, k) in [0.26, 0.5, 0.42, 0.36, 0.3, 0.22, 0.16].into_iter().enumerate() {
                for j in 0..3 {
                    s.set(x0 + i as i32 * 3 + j, y, mix(ramp(&pal::IRON, k + if y % 40 < 2 { 0.2 } else { 0.0 }, x0 + j, y), 0x241c28, 0.3));
                }
            }
        }
    }
    s.rect(0, 26, w, 14, 0x2e2a36);
    s.rect(0, 26, w, 2, 0x4c4654);
    for x in (0..w).step_by(16) {
        s.rect(x, 32, 2, 2, 0x5c5664);
    }
    let mut l = s.layer(0.9, -330, 0);
    l.wall = true;
    b.layers.push(l);
    b
}

/// Bare concrete with cable ducts.
pub fn bunker(horizon: f32) -> Backdrop {
    let mut b = Backdrop::new(horizon, 8, 4, &[(0.0, 0x20242e), (1.0, 0x20242e)]);
    let (w, h) = (480, 320);
    let mut s = Strip::new(w, h);
    for y in 0..h {
        for x in 0..w {
            let mut t = 0.34 + tnoise(x as f32 / 40.0, y as f32 / 40.0, 12, 8, 71) * 0.24 + hash2(x / 80, y / 64, 73) * 0.1;
            if x % 80 == 0 || y % 64 == 0 {
                t -= 0.2;
            }
            if (x % 80 == 10 || x % 80 == 70) && (y % 64 == 10 || y % 64 == 54) {
                t -= 0.3;
            }
            s.set(x, y, mix(ramp(&[0x2a2e38, 0x3c424e, 0x545c68, 0x707884, 0x909aa4], t, x, y), 0x20242e, 0.35));
        }
    }
    for (y, c) in [(20, 0x5a3a34), (28, 0x34505a), (34, 0x4e4a34)] {
        s.rect(0, y, w, 4, c);
        s.rect(0, y, w, 1, mix(c, 0xffffff, 0.2));
        for x in (30..w).step_by(120) {
            s.rect(x, y - 1, 5, 6, 0x2a2e38);
        }
    }
    let mut l = s.layer(0.9, 0, 0);
    l.wall = true;
    b.layers.push(l);
    b
}

/// The far wall of a cave, with things that glow in its cracks.
pub fn cavern(horizon: f32) -> Backdrop {
    let mut rng = Rng::new(431);
    let mut b = Backdrop::new(horizon, 8, 4, &[(0.0, 0x0d0b16), (1.0, 0x0d0b16)]);
    let rock: [u32; 5] = [0x14101f, 0x1e1930, 0x2c2444, 0x3c325c, 0x524678];
    let (w, h) = (640, 480);
    let mut s = Strip::new(w, h);
    for y in 0..h {
        for x in 0..w {
            let (fx, fy) = (x as f32, y as f32);
            let a = tnoise(fx / 80.0, fy / 60.0, 8, 8, 81);
            let c = tnoise(fx / 20.0, fy / 16.0, 32, 30, 83);
            let ridge = ((a * 6.0 + c * 0.9).fract() - 0.5).abs();
            let t = 0.12 + a * 0.44 + (c - 0.5) * 0.3 - if ridge < 0.05 { 0.14 } else { 0.0 };
            s.set(x, y, ramp(&rock, t, x, y));
        }
    }
    for _ in 0..46 {
        let (x, y) = (rng.below(w as usize) as i32, rng.below(h as usize) as i32);
        let c = [0x3aa8d8, 0x8a5ae0, 0x3ad0b0, 0xd05ab0][rng.below(4)];
        let r = rng.range(1.5, 5.0);
        s.disc(x as f32, y as f32, r * 2.6, r * 2.6, |u, v, px, py| if (1.0 - u.span(v)) * 0.3 > bayer(px, py) { lit(dim(c, 0.45), 60) } else { 0 });
        for i in 0..3 {
            let a = v2(rng.sf() * r, -rng.range(r, r * 2.4));
            s.line(v2(x as f32, y as f32), v2(x as f32, y as f32) + a, 1, lit(if i == 0 { mix(c, 0xffffff, 0.4) } else { c }, 200));
        }
    }
    let mut l = s.layer(0.34, 0, 0);
    l.wall = true;
    b.layers.push(l);
    // Pillars of stone nearer by, with nothing in between.
    let mut s = Strip::new(900, 512);
    for (x0, wide) in [(90.0, 52.0), (330.0, 84.0), (610.0, 40.0), (770.0, 66.0)] {
        for y in 0..512 {
            let t = y as f32 / 512.0 * TAU;
            let half = wide * (0.62 + 0.24 * (t * 2.0 + x0).sin() + 0.1 * (t * 5.0).sin()) + tnoise(y as f32 / 16.0, 0.5, 32, 1, 91) * 9.0;
            let c = x0 + (t + x0).sin() * 12.0;
            for x in (c - half) as i32..(c + half) as i32 {
                let u = (x as f32 - c) / half;
                let k = 0.3 - u * 0.22 + (tnoise(x as f32 / 15.0, y as f32 / 16.0, 60, 32, 93) - 0.5) * 0.34;
                s.set(x, y, dim(ramp(&rock, k, x, y), 0.86));
            }
        }
    }
    let mut l = s.layer(0.55, 40, 0);
    l.wall = true;
    b.layers.push(l);
    b
}

// ---- the country -------------------------------------------------------------------------

/// Fields, hedges and fat clouds on a summer day.
pub fn farmland(horizon: f32) -> Backdrop {
    let mut rng = Rng::new(511);
    let mut b = Backdrop::new(horizon, 600, 470, &[(0.0, 0x2a74bc), (0.4, 0x58a6dc), (0.76, 0xa2d8ec), (0.94, 0xdcf0e0), (1.0, 0xf4f4d4)]);
    let mut c = Strip::new(1500, 260);
    cumulus(&mut c, 9, &mut rng, 34.0, [0xffffff, 0xe4eef4, 0xb4cce0]);
    let mut c = c.layer(0.04, -400, 0);
    c.drift = 3.0;
    b.layers.push(c);
    let mut c = Strip::new(1300, 120);
    cumulus(&mut c, 13, &mut rng, 15.0, [0xfafcfc, 0xdceaf0, 0xc0d8e6]);
    let mut c = c.layer(0.025, -210, 0);
    c.drift = 1.2;
    b.layers.push(c);
    let mut m = Strip::new(1100, 130);
    m.hills(46.0, &[(2.0, 14.0, 0.4), (5.0, 8.0, 1.9), (13.0, 2.0, 0.2)], |x, y, d| if d < 2 { 0x9cc6c0 } else if d as f32 / 90.0 > bayer(x, y) { 0x9ccab4 } else { 0x84b4b4 });
    b.layers.push(m.layer(0.08, -110, 0x9ccab4));
    // A quilt of fields.
    let mut m = Strip::new(1280, 170);
    let tops = m.hills(58.0, &[(1.0, 15.0, 2.0), (3.0, 10.0, 0.6), (7.0, 3.0, 1.4)], |x, y, d| {
        let lane = (x as f32 + d as f32 * 1.6 + (d as f32 * 0.09).sin() * 18.0).rem_euclid(1280.0);
        let (n, u) = ((lane / 106.6) as i32, lane % 106.6);
        let field = [0x86b85c, 0xc8c060, 0x6ea854, 0xa8c46c, 0xd8b860, 0x78b06a][(hash2(n, d / 34, 101) * 5.99) as usize];
        if d < 1 {
            0xa8cc84
        } else if u < 3.0 || d % 34 == 0 {
            0x4c8048
        } else if (u + d as f32 * 0.4) as i32 % 6 < 2 && bayer(x, y) < 0.6 {
            dim(field, 0.9)
        } else {
            field
        }
    });
    for i in 0..60 {
        let x = i * 21 + rng.below(16) as i32;
        let (r, y) = (rng.range(3.0, 7.5), tops[(x.rem_euclid(1280)) as usize] as f32 + rng.below(70) as f32);
        m.disc(x as f32, y - r * 0.6, r, r, |u, v, px, py| if u + v < bayer(px, py) * 0.6 - 0.2 { 0x6aa454 } else { 0x47793f });
    }
    // A village with a church.
    for (i, x) in [520, 541, 566, 590, 618, 642].into_iter().enumerate() {
        let (y, w) = (tops[x as usize] + 9, 13 + (i as i32 % 3) * 3);
        m.rect(x, y - 9, w, 9, [0xf0e0c4, 0xe4c8a8, 0xf4ecd8][i % 3]);
        for k in 0..6 {
            m.rect(x - 1 + k, y - 9 - k, w + 2 - k * 2, 1, [0xb85c44, 0xa04c3c][i % 2]);
        }
        m.rect(x + 3, y - 6, 2, 3, 0x6a5a58);
    }
    let y = tops[604] + 8;
    m.rect(602, y - 30, 9, 30, 0xf0e4cc);
    for k in 0..14 {
        m.rect(602 + k / 3, y - 31 - k, 9 - k * 2 / 3, 1, 0x7c4a48);
    }
    b.layers.push(m.layer(0.2, -100, 0x78b06a));
    let mut m = Strip::new(1500, 150);
    let tops = m.hills(80.0, &[(1.0, 7.0, 0.9), (4.0, 6.0, 2.2), (9.0, 2.0, 0.1)], |x, y, d| {
        if d < 2 {
            0x8cc060
        } else if noise2(x as f32 * 0.5, y as f32 * 0.2, 17) > 0.62 {
            0x5e9c4a
        } else {
            0x6cae52
        }
    });
    for i in 0..15 {
        let x = i * 100 + rng.below(70) as i32;
        let (y, r) = (tops[(x % 1500) as usize] as f32 + 3.0, rng.range(9.0, 17.0));
        m.rect(x - 1, (y - r * 1.4) as i32, 3, (r * 1.4) as i32, 0x5c4636);
        for (ox, oy, k) in [(-0.55, -1.5, 0.66), (0.55, -1.6, 0.7), (0.0, -2.0, 0.9)] {
            m.disc(x as f32 + ox * r, y + oy * r, r * k, r * k, |u, v, px, py| if u + v * 1.2 < bayer(px, py) * 0.7 - 0.5 { 0x7cb850 } else if u + v < 0.5 { 0x4e8c42 } else { 0x386c3a });
        }
    }
    b.layers.push(m.layer(0.42, -62, 0x6cae52));
    b
}

/// Table mountains at sundown.
pub fn mesas(horizon: f32) -> Backdrop {
    let mut rng = Rng::new(613);
    let mut b = Backdrop::new(horizon, 620, 460, &[(0.0, 0x243872), (0.32, 0x6a5698), (0.58, 0xcc7078), (0.8, 0xf2a064), (1.0, 0xfde2a6)]);
    b.layers.push(sun(0.64, 96, 27.0, 0xfff6d2, 0xf8c480));
    let mut c = Strip::new(1300, 190);
    clouds(&mut c, 12, &mut rng, 0xf8b48c, 0xb0688c);
    let mut c = c.layer(0.04, -330, 0);
    c.drift = 1.4;
    b.layers.push(c);
    for (i, (depth, col, hi, tall)) in [(0.09, 0xc87468u32, 0xe89878u32, 74.0f32), (0.2, 0xa4505a, 0xcc7058, 92.0), (0.38, 0x71344c, 0x9a4a4a, 84.0)].into_iter().enumerate() {
        let mut m = Strip::new(1200, 200);
        let base = 118.0 + i as f32 * 8.0;
        let all: Vec<(f32, f32, f32)> = (0..7 - i).map(|k| ((k as f32 + rng.range(0.15, 0.85)) * 1200.0 / (7 - i) as f32, rng.range(24.0, 82.0), tall * rng.range(0.45, 1.0))).collect();
        for x in 0..1200 {
            let t = x as f32 / 1200.0 * TAU;
            let mut top = base + (t * 3.0 + i as f32).sin() * 6.0 + (t * 11.0).sin() * 2.0;
            for &(cx, half, h) in &all {
                let mut d = x as f32 - cx;
                d -= (d / 1200.0).round() * 1200.0;
                let d = d.abs();
                // Steep walls, then a skirt of rubble.
                let y = if d < half { base - h } else { base - h * 0.62 + (d - half - 3.0).max(-3.0) * 0.8 - if d < half + 4.0 { (half + 4.0 - d) * h * 0.08 } else { 0.0 } };
                top = top.min(y);
            }
            let top = top + (hash2(x / 4, i as i32, 103) - 0.5) * 3.0;
            for y in top as i32..200 {
                let d = y - top as i32;
                let band = ((y as f32 + (t * 5.0).sin() * 3.0) / 9.0) as i32;
                let c = if d < 2 { mix(hi, 0xffe0a8, 0.35) } else if hash2(band, i as i32, 107) < 0.36 { hi } else if hash2(x / 6, i as i32, 109) < 0.22 && d > 6 { dim(col, 0.86) } else { col };
                m.set(x, y, if bayer(x, y) < 0.12 { mix(c, col, 0.5) } else { c });
            }
        }
        if i == 2 {
            for _ in 0..12 {
                let (x, h) = (rng.below(1200) as i32, 10 + rng.below(10) as i32);
                let y = (0..200).find(|&y| m.get(x, y) != 0).unwrap_or(120) + 3;
                m.rect(x, y - h, 3, h, 0x54283e);
                m.rect(x - 4, y - h * 2 / 3, 4, 2, 0x54283e);
                m.rect(x - 4, y - h + 1, 2, h / 3, 0x54283e);
                m.rect(x + 3, y - h / 2, 4, 2, 0x54283e);
                m.rect(x + 5, y - h + 3, 2, h / 3, 0x54283e);
            }
        }
        b.layers.push(m.layer(depth, -112, col));
    }
    b
}

/// Snowy peaks under northern lights.
pub fn summits(horizon: f32) -> Backdrop {
    let mut rng = Rng::new(717);
    let mut b = Backdrop::new(horizon, 640, 480, &[(0.0, 0x0a1130), (0.4, 0x1b2c5c), (0.7, 0x3d5f92), (0.88, 0x86adc8), (1.0, 0xd4e2e4)]);
    b.layers.push(far(Strip::new(1200, 420), 0.02, -500, |s| {
        stars(s, 300, 330, &mut rng);
        // Curtains of light: columns that fade out upwards.
        for x in 0..1200 {
            let t = x as f32 / 1200.0 * TAU;
            for (k, c, y0) in [(0.0, [0x4af0a8, 0x2a9a98], 200.0), (2.4, [0x58d8e0, 0x4a6ac0], 120.0)] {
                let foot = y0 + (t * 2.0 + k).sin() * 46.0 + (t * 5.0 + k * 2.0).sin() * 14.0;
                let much = 0.5 + 0.5 * (t * 3.0 + k * 3.0).sin();
                let l = 40.0 + 70.0 * tnoise(x as f32 / 6.0, k, 200, 1, 111);
                for y in (foot - l) as i32..foot as i32 {
                    let u = (foot - y as f32) / l;
                    if (1.0 - u) * much * 0.72 > bayer(x, y) {
                        s.set(x, y, if u < 0.45 { mix(c[0], 0x1b2c5c, 0.35) } else { mix(c[1], 0x1b2c5c, 0.4) });
                    }
                }
            }
        }
    }));
    for (depth, n, high, col, dark, snow, top) in [(0.06, 6, 170.0, 0x7f9cc0, 0x5e7ca8, (0xe6f0f8, 0xa8c2de), -190), (0.14, 5, 150.0, 0x5a7aa4, 0x40608c, (0xf4faff, 0x8cacd0), -160)] {
        let mut s = Strip::new(1300, 250);
        peaks(&mut s, n, 200.0, high, &mut rng, col, dark, Some(snow));
        b.layers.push(s.layer(depth, top, dark));
    }
    for (depth, col, hi, n, size, top) in [(0.26, 0x4c6c92u32, 0xc8dcec, 90, 20.0, -90), (0.46, 0x2a4468, 0xb4cee6, 60, 38.0, -84)] {
        let mut m = Strip::new(1200, 170);
        let tops = m.hills(86.0, &[(2.0, 9.0, depth * 9.0), (5.0, 5.0, 1.0), (17.0, 1.5, 0.3)], |x, y, d| if d < 9 + (x / 7 % 3) { hi } else if d as f32 / 90.0 > bayer(x, y) { mix(col, hi, 0.55) } else { mix(col, hi, 0.72) });
        for _ in 0..n {
            let x = rng.below(1200) as i32;
            m.pine(x, tops[x as usize] + 6, (size * rng.range(0.6, 1.25)) as i32, col, mix(col, hi, 0.75));
        }
        b.layers.push(m.layer(depth, top, mix(col, hi, 0.55)));
    }
    b
}

/// Open sea on a bright morning.
pub fn sea(horizon: f32) -> Backdrop {
    let mut rng = Rng::new(811);
    let mut b = Backdrop::new(horizon, 600, 470, &[(0.0, 0x3a72b0), (0.4, 0x76a8d0), (0.7, 0xb4d0d8), (0.88, 0xf0dec4), (1.0, 0xfceed0)]);
    b.layers.push(sun(0.34, 140, 22.0, 0xfffbe6, 0xfce4bc));
    let mut c = Strip::new(1500, 240);
    cumulus(&mut c, 10, &mut rng, 27.0, [0xffffff, 0xf0e6dc, 0xc2c8d6]);
    let mut c = c.layer(0.035, -330, 0);
    c.drift = 3.4;
    b.layers.push(c);
    // Islands far out.
    let mut m = Strip::new(1400, 80);
    for (cx, wide, h) in [(240.0, 120.0, 34.0), (330.0, 70.0, 20.0), (980.0, 160.0, 28.0)] {
        for x in (cx - wide) as i32..(cx + wide) as i32 {
            let u = (x as f32 - cx) / wide;
            let top = 62.0 - h * (1.0 - u * u) * (0.8 + 0.3 * noise2(x as f32 * 0.07, 0.0, 113));
            for y in top as i32..62 {
                m.set(x, y, if y as f32 - top < 2.0 { 0x9cb8c0 } else { 0x86a6b6 });
            }
        }
    }
    b.layers.push(m.layer(0.05, -62, 0));
    let mut m = Strip::new(1200, 220);
    for y in 0..220 {
        for x in 0..1200 {
            let deep = y as f32 / 90.0;
            // Waves get longer towards us, and always fit around.
            let n = 1200 / (10 + y / 20 * 4);
            let wave = tnoise(x as f32 * n as f32 / 1200.0, y as f32 * (0.55 - deep * 0.12).max(0.3), n, 999, 117 + y as u32 / 20);
            let c = if y == 0 { 0xd8e6dc } else if wave > 0.84 - deep * 0.04 && y < 70 { 0xf4eed4 } else if wave > 0.62 + (deep - 0.8).max(0.0) * 0.5 { 0x6cb0c0 } else if deep > bayer(x, y) { 0x3a8096 } else { 0x4c98ac };
            m.set(x, y, c);
        }
    }
    b.layers.push(m.layer(0.05, 0, 0x3a8096));
    // The way the sun paints.
    b.layers.push(alone(0.34, -56, 56.0, |s, c| {
        for y in 1..90 {
            let half = 14.0 + y as f32 * 0.46;
            for x in (c - half) as i32..(c + half) as i32 {
                if hash2(x / 5, y, 119) < 0.42 {
                    s.set(x, y, 0xfdf2d0);
                }
            }
        }
    }));
    let mut m = Strip::new(1300, 90);
    for (x, k) in [(140, 1.0), (520, 0.6), (900, 1.3), (1120, 0.7)] {
        let (fx, h) = (x as f32, 40.0 * k);
        for y in 0..h as i32 {
            let half = (y as f32 / h * 15.0 * k) as i32;
            m.rect(x - half, 78 - h as i32 + y - 5, half, 1, 0xfcf8ec);
            m.rect(x + 2, 78 - h as i32 + y - 5 + 3, half * 2 / 3, 1, 0xe08a6a);
        }
        m.rect(x, 78 - h as i32 - 8, 1, h as i32 + 6, 0x6a4a44);
        for i in 0..5 {
            m.line(v2(fx - 14.0 * k + i as f32, 74.0 + i as f32), v2(fx + 16.0 * k - i as f32, 74.0 + i as f32), 1, if i == 0 { 0xf4f0e4 } else { 0x7c4644 });
        }
    }
    let mut l = m.layer(0.08, -70, 0);
    l.drift = 4.0;
    b.layers.push(l);
    b
}

/// The lights of a fair on a warm evening.
pub fn fairground(horizon: f32) -> Backdrop {
    let mut rng = Rng::new(907);
    let mut b = Backdrop::new(horizon, 620, 480, &[(0.0, 0x1a1542), (0.35, 0x41286e), (0.6, 0x8c3e80), (0.8, 0xdc6674), (0.93, 0xf6a470), (1.0, 0xfcd49c)]);
    b.layers.push(far(Strip::new(1200, 400), 0.02, -480, |s| stars(s, 240, 230, &mut rng)));
    b.layers.push(alone(0.24, 262, 40.0, |s, c| moon(s, c, c, 24.0, [0xfff0d8, 0xe8c4b0, 0x6a3a7c])));
    let mut c = Strip::new(1300, 190);
    clouds(&mut c, 13, &mut rng, 0xe88088, 0x7c3c78);
    let mut c = c.layer(0.045, -290, 0);
    c.drift = 1.8;
    b.layers.push(c);
    let mut m = Strip::new(1100, 130);
    m.hills(56.0, &[(2.0, 13.0, 0.4), (5.0, 7.0, 1.9), (11.0, 3.0, 0.2)], |x, y, d| if d < 2 { 0xb45a84 } else if d as f32 / 80.0 > bayer(x, y) { 0x7a3a70 } else { 0x643068 });
    b.layers.push(m.layer(0.09, -108, 0x7a3a70));
    for (depth, col, k, top) in [(0.18, 0x4e285eu32, 0.8f32, -150), (0.36, 0x341c4a, 1.2, -138)] {
        let mut m = Strip::new(1300, 210);
        let tops = m.hills(150.0, &[(2.0, 5.0, depth * 7.0), (5.0, 3.0, 1.0)], |_, _, d| if d < 2 { mix(col, 0xe08080, 0.3) } else { col });
        let foot = |x: i32| tops[x.rem_euclid(1300) as usize] as f32 + 2.0;
        let bulbs = [0xffe08a, 0xff9a7a, 0x9ae0ff, 0xffb0e0];
        // A wheel, a tower, some tents and a roller coaster.
        let (x, r) = (210.0, 52.0 * k);
        let hub = v2(x, foot(210) - r - 10.0 * k);
        for i in 0..60 {
            let (a, c) = (V2::from_ang(i as f32 / 60.0 * TAU) * r, V2::from_ang((i + 1) as f32 / 60.0 * TAU) * r);
            m.line(hub + a, hub + c, 2, mix(col, 0xd06a8a, 0.4));
            if i % 5 == 0 {
                m.line(hub, hub + a, 1, mix(col, 0xd06a8a, 0.25));
                m.rect((hub.x + a.x) as i32 - 1, (hub.y + a.y) as i32 - 1, 3, 3, lit(bulbs[i as usize / 5 % 4], 255));
            }
        }
        for s in [-1.0, 1.0] {
            m.line(hub, v2(x + s * r * 0.6, foot(210)), 2, mix(col, 0xd06a8a, 0.3));
        }
        for (i, x) in [420, 520, 1130].into_iter().enumerate() {
            let (w, h) = (36.0 * k, 44.0 * k);
            for y in 0..h as i32 {
                let u = y as f32 / h;
                let half = if u < 0.5 { w * (u * 2.0).powf(1.3) } else { w * 0.94 };
                for px in (x as f32 - half) as i32..(x as f32 + half) as i32 {
                    let band = ((px as f32 - x as f32) / half.max(1.0) * 4.0 + 8.0) as i32 % 2;
                    m.set(px, (foot(x) - h) as i32 + y, if band == 0 { mix(col, [0xe05a5a, 0x5a9ae0, 0xe0b04a][i], 0.42) } else { mix(col, 0xf0d8d0, 0.34) });
                }
            }
            m.rect(x, (foot(x) - h) as i32 - 9, 1, 9, mix(col, 0xffffff, 0.3));
            m.rect(x + 1, (foot(x) - h) as i32 - 9, 6, 4, mix(col, 0xffc06a, 0.7));
        }
        let mut last = V2::ZERO;
        for i in 0..=60 {
            let x = 640.0 + i as f32 * 6.4;
            let y = foot(x as i32) - (34.0 + 26.0 * (i as f32 * 0.23).sin() + 12.0 * (i as f32 * 0.51).cos()) * k;
            let p = v2(x, y);
            if i > 0 {
                m.line(last, p, 2, mix(col, 0xe89a8a, 0.5));
            }
            if i % 3 == 0 {
                m.line(p, v2(x, foot(x as i32)), 1, mix(col, 0xd06a8a, 0.25));
                m.set(x as i32, y as i32 - 2, lit(bulbs[(i / 3) as usize % 4], 255));
            }
            last = p;
        }
        for i in 0..40 {
            let x = i * 33 + rng.below(20) as i32;
            m.rect(x, foot(x) as i32 + 4 + rng.below(14) as i32, 2, 2, lit(bulbs[rng.below(4)], 230));
        }
        b.layers.push(m.layer(depth, top, col));
    }
    b
}

// ---- made up -----------------------------------------------------------------------------

/// How a made-up place looks from afar.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    pub seed: u64,
    /// The sky from top to horizon.
    pub sky: [u32; 4],
    pub stars: bool,
    pub clouds: Option<(u32, u32)>,
    /// The nearest hills; the ones behind fade towards the sky.
    pub land: u32,
    /// 0 bare hills, 1 pines, 2 leaf trees, 3 table mountains, 4 sharp peaks, 5 towers.
    pub kind: u32,
    /// Snow on the peaks.
    pub snow: bool,
}

pub fn made_up(horizon: f32, k: Look) -> Backdrop {
    let mut rng = Rng::new(k.seed);
    let mut b = Backdrop::new(horizon, 600, 470, &[(0.0, k.sky[0]), (0.4, k.sky[1]), (0.75, k.sky[2]), (1.0, k.sky[3])]);
    let (across, up, r) = (rng.range(0.15, 0.85), rng.range(120.0, 290.0) as i32, rng.range(16.0, 42.0));
    if k.stars {
        b.layers.push(far(Strip::new(1200, 400), 0.02, -470, |s| stars(s, 320, 320, &mut rng)));
        b.layers.push(alone(across, up, r * 1.6, |s, c| moon(s, c, c, r, [mix(k.sky[3], 0xffffff, 0.7), mix(k.sky[2], 0xffffff, 0.45), k.sky[1]])));
    } else {
        b.layers.push(sun(across, up, r, mix(k.sky[3], 0xffffff, 0.75), mix(k.sky[2], 0xffffff, 0.4)));
    }
    if let Some((light, dark)) = k.clouds {
        let mut c = Strip::new(1400, 230);
        if rng.chance(0.5) {
            cumulus(&mut c, 9, &mut rng, 28.0, [light, mix(light, dark, 0.45), dark]);
        } else {
            clouds(&mut c, 15, &mut rng, light, dark);
        }
        let mut c = c.layer(0.04, -340, 0);
        c.drift = rng.range(1.0, 5.0);
        b.layers.push(c);
    }
    for i in 0..3 {
        let depth = [0.09, 0.2, 0.4][i];
        let col = mix(k.land, k.sky[3], [0.62, 0.38, 0.12][i]);
        let hi = mix(col, k.sky[3], 0.3);
        let mut m = Strip::new(1200, 220);
        let f = rng.range(0.0, 6.0);
        if k.kind == 4 && i < 2 {
            peaks(&mut m, 6 - i, 170.0, 120.0, &mut rng, hi, col, k.snow.then_some((mix(hi, 0xffffff, 0.7), mix(col, 0xffffff, 0.4))));
            b.layers.push(m.layer(depth, -150, col));
            continue;
        }
        let tops = m.hills(130.0, &[(1.0 + i as f32, 18.0, f), (3.0 + i as f32, 10.0, f * 1.7), (11.0, 2.0, f)], |x, y, d| {
            // Bright along the top, then patches of meadow or scree that fade out below.
            let (fd, wx) = (d as f32, x as f32 + d as f32 * 1.4);
            let patch = tnoise(wx * 24.0 / 1200.0, y as f32 * 0.09, 24, 999, k.seed as u32) + tnoise(wx * 90.0 / 1200.0, y as f32 * 0.24, 90, 999, k.seed as u32 + 1) * 0.36;
            if d < 2 {
                mix(hi, 0xffffff, 0.14)
            } else if patch > 0.82 + fd * 0.006 {
                if patch > 0.9 + fd * 0.006 { dim(col, 0.88) } else { dim(col, 0.94) }
            } else if fd / (26.0 + i as f32 * 12.0) < bayer(x, y) {
                mix(col, hi, 0.55)
            } else {
                col
            }
        });
        let foot = |x: i32| tops[x.rem_euclid(1200) as usize];
        match k.kind {
            1 => {
                for _ in 0..40 + i * 12 {
                    let x = rng.below(1200) as i32;
                    m.pine(x, foot(x) + 3, (rng.range(14.0, 26.0) * (1.0 + i as f32 * 0.6)) as i32, dim(col, 0.84), hi);
                }
            }
            2 => {
                for _ in 0..16 + i * 5 {
                    let x = rng.below(1200) as i32;
                    let r = rng.range(6.0, 10.0) * (1.0 + i as f32 * 0.5);
                    let y = foot(x) as f32 + 2.0;
                    m.rect(x - 1, (y - r * 1.6) as i32, 2 + i as i32, (r * 1.6) as i32, dim(col, 0.7));
                    m.disc(x as f32, y - r * 2.0, r, r * 0.9, |u, v, px, py| if u + v < bayer(px, py) * 0.6 - 0.4 { hi } else { dim(col, 0.88) });
                }
            }
            3 => {
                for _ in 0..4 {
                    let (x, half, h) = (rng.below(1200) as i32, 20 + rng.below(50) as i32, 30 + rng.below(50) as i32);
                    let y = foot(x) + 8;
                    for j in 0..h {
                        let k2 = if j * 3 > h * 2 { j * 3 - h * 2 } else { 0 };
                        m.rect(x - half - k2, y - h + j, (half + k2) * 2, 1, if j < 2 { hi } else if j / 6 % 3 == 1 { dim(col, 0.9) } else { col });
                    }
                }
            }
            5 => {
                for _ in 0..14 {
                    let (x, w, h) = (rng.below(1200) as i32, 14 + rng.below(26) as i32, 40 + rng.below(90) as i32);
                    let y = foot(x) + 4;
                    m.rect(x, y - h, w, h, dim(col, 0.86));
                    m.rect(x, y - h, 2, h, hi);
                    for j in (4..h - 4).step_by(7) {
                        for q in (4..w - 3).step_by(5) {
                            if rng.chance(0.24) {
                                m.rect(x + q, y - h + j, 2, 3, lit(0xffd890, 180));
                            }
                        }
                    }
                }
            }
            _ => {}
        }
        b.layers.push(m.layer(depth, -118, col));
    }
    b
}
