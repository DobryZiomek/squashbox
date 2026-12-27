//! Decorations for a space station, the bottom of the sea, a tower that isn't finished and a kitchen
//! that is much too large.

use super::decor::*;
use super::decor2::*;
use super::decor4::*;
use crate::gfx::dress::CUT;
use crate::gfx::font;
use crate::gfx::pix::pal::*;
use crate::gfx::pix::*;
use crate::math::*;
use std::f32::consts::{PI, TAU};

/// White paint, a little blue.
pub const SHIP: Ramp = [0x4a5268, 0x78829a, 0xa8b2c4, 0xd4dce6, 0xf8fafc];
pub const CORAL: Ramp = [0x7a2a40, 0xb8485a, 0xf0746c, 0xffa48c, 0xffd8c0];
pub const CHEESE: Ramp = [0xa8641c, 0xd8942c, 0xf4bc44, 0xffd968, 0xfff0a8];
pub const CRUST: Ramp = [0x5a3018, 0x8c4e22, 0xbc7832, 0xdca050, 0xf4cc84];
pub const ENAMEL: Ramp = [0x5c7478, 0x8aa6a6, 0xb8d0cc, 0xdcebe4, 0xfafffa];

// ---- up there ----------------------------------------------------------------------------

/// Thick glass with bolts around it. The sky shows through.
pub fn porthole(d: i32) -> Sprite {
    let c = d as f32 * 0.5;
    let mut p = pix(d, d);
    p.shade_disc(c, c, c, c, |u, v, (x, y)| {
        let far = u.span(v);
        if far < 0.76 {
            return if (u + v).abs() < 0.07 && u < 0.3 || (u + v + 0.24).abs() < 0.03 { lit(0xc4d8f0, 60) } else { CUT };
        }
        let bolt = ((v.atan2(u) / TAU + 1.0) * 10.0).fract();
        ramp(&SHIP, if far < 0.8 { 0.1 } else if (0.3..0.7).contains(&bolt) && (0.86..0.94).contains(&far) { 0.3 } else { 0.74 - (u + v) * 0.24 }, x, y)
    });
    p.done()
}

/// A long window, for looking down on everyone.
pub fn panorama(w: i32, h: i32) -> Sprite {
    let mut p = pix(w, h);
    for y in 0..h {
        for x in 0..w {
            let edge = (x.min(w - 1 - x)).min(y.min(h - 1 - y)) - (6 - (x.min(w - 1 - x) + y.min(h - 1 - y)).min(6));
            let post = (x - 4).rem_euclid((w - 8).max(1) / (w / 90).max(1)) < 4;
            let c = if edge < 0 {
                continue;
            } else if edge < 4 || post {
                ramp(&SHIP, if edge == 0 { 0.94 } else if edge == 3 { 0.16 } else { 0.62 }, x, y)
            } else if (x + y).rem_euclid(97) < 5 || (x + y).rem_euclid(97) == 8 {
                lit(0xb0c8e8, 50)
            } else {
                CUT
            };
            p.dot(x, y, c);
        }
    }
    p.done()
}

/// Turns towards the sun, more or less.
pub fn solar_wing(w: i32, h: i32) -> Sprite {
    let mut p = pix(w, h);
    for y in 0..h {
        for x in 0..w {
            let (u, v) = (x.rem_euclid(13), y.rem_euclid(11));
            let c = if x < 2 || y < 2 || x >= w - 2 || y >= h - 2 || (x - w / 2).abs() < 2 {
                ramp(&GOLD, 0.7 - y as f32 / h as f32 * 0.3, x, y)
            } else if u == 0 || v == 0 {
                0x8a98c0
            } else {
                let shine = ((x + y) as f32 * 0.02 + 0.3).sin();
                ramp(&BLUE, 0.3 + hash2(x / 13, y / 11, 2201) * 0.12 + if shine > 0.86 { 0.36 } else { 0.0 }, x, y)
            };
            p.dot(x, y, c);
        }
    }
    p.done()
}

/// Waits on its hook for somebody to go out.
pub fn space_suit(r: &Ramp) -> Sprite {
    let mut p = pix(44, 90);
    p.rect(20, 0, 3, 8, STEEL[2]).tube(8, 26, 28, 30, &SHIP, false).ball(21.0, 17.0, 13.0, 13.0, &SHIP);
    p.shade_disc(21.0, 17.0, 9.0, 8.0, |u, v, (x, y)| ramp(&GOLD, 0.72 - v * 0.3 - if (u - v - 0.2).abs() < 0.16 { -0.3 } else { 0.0 }, x, y));
    p.tube(2, 30, 8, 28, &SHIP, false).tube(33, 30, 8, 28, &SHIP, false).ball(6.0, 60.0, 4.5, 5.0, r).ball(37.0, 60.0, 4.5, 5.0, r).rect(2, 42, 8, 3, r[2]).rect(33, 42, 8, 3, r[2]);
    p.tube(9, 56, 11, 27, &SHIP, false).tube(23, 56, 11, 27, &SHIP, false).rect(9, 66, 11, 3, r[2]).rect(23, 66, 11, 3, r[2]).rect(7, 83, 14, 6, r[2]).rect(23, 83, 14, 6, r[2]).rect(7, 83, 14, 1, r[4]).rect(23, 83, 14, 1, r[4]);
    p.rect(14, 34, 15, 11, STEEL[1]).rect(16, 36, 4, 3, lit(0x62e08a, 220)).rect(22, 36, 4, 3, lit(0xff6a4a, 220)).rect(16, 41, 10, 2, STEEL[3]);
    p.rim(0.72);
    p.done()
}

/// For six hours of sleep between two sunrises.
pub fn sleep_pod(seed: i32) -> Sprite {
    let mut p = pix(116, 50);
    p.grad(0, 4, 116, 42, &SHIP, 0.84, 0.36, false).rect(0, 4, 116, 1, SHIP[4]).cut(0, 4, 3, 2).cut(113, 4, 3, 2).rect(8, 46, 14, 4, IRON[2]).rect(94, 46, 14, 4, IRON[2]);
    p.rect(8, 9, 84, 30, 0x1c2438);
    for y in 0..28 {
        for x in 0..82 {
            p.dot(9 + x, 10 + y, lit(if (x - y).rem_euclid(40) < 4 { 0x9ae0f0 } else { mix(0x2a6a8c, 0x173a58, y as f32 / 28.0) }, 90));
        }
    }
    if seed % 3 != 0 {
        let r: &Ramp = [&ORANGE, &GREEN][seed as usize % 2];
        p.ball(24.0, 27.0, 9.0, 8.0, r).rect(20, 27, 4, 1, INK).rect(26, 27, 4, 1, INK).grad(34, 24, 50, 14, &SHIP, 0.6, 0.3, false).tube(12, 34, 24, 4, &WHITEWASH, true);
    }
    p.rect(97, 12, 13, 9, INK).rect(99, 15, 9, 1, lit(0x62e08a, 220)).rect(98, 25, 4, 4, lit(0xffb545, 200)).rect(105, 25, 4, 4, lit(0x62c8f0, 200));
    p.done()
}

/// Salad for the crew, which is a delicate topic.
pub fn hydroponics(w: i32, seed: i32) -> Sprite {
    let mut p = pix(w, 104);
    for x in [0, w - 5] {
        p.tube(x, 0, 5, 104, &STEEL, false);
    }
    for k in 0..3 {
        let y = k * 34;
        for j in 0..26 {
            for x in 5..w - 5 {
                if (1.0 - j as f32 / 26.0) * 0.5 > bayer(x, y + j) {
                    p.dot(x, y + 5 + j, lit(0x7a3a9c, 80));
                }
            }
        }
        p.rect(5, y, w - 10, 4, SHIP[2]).rect(8, y + 4, w - 16, 2, lit(0xf0a0ff, 255)).grad(5, y + 27, w - 10, 7, &SHIP, 0.8, 0.4, false);
        for (i, x) in (12..w - 8).step_by(11).enumerate() {
            let h = 6 + (hash2(i as i32, seed + k, 2203) * 11.0) as i32;
            p.rect(x, y + 27 - h, 1, h, GREEN[2]);
            for j in (2..h).step_by(3) {
                let side = if j / 3 % 2 == 0 { -1 } else { 1 };
                p.disc((x + side * 3) as f32, (y + 27 - j) as f32, 3.0, 1.8, GREEN[3]).dot(x + side * 3, y + 26 - j, GREEN[4]);
            }
            if hash2(i as i32, seed + k, 2207) > 0.6 {
                p.ball(x as f32, (y + 25 - h / 2) as f32, 2.6, 2.6, &CRIMSON);
            }
        }
    }
    p.done()
}

/// Ready when you are.
pub fn rocket(h: i32, r: &Ramp) -> Sprite {
    let w = h * 2 / 5;
    let mut p = pix(w, h);
    let (c, body) = (w as f32 * 0.5, h as f32 * 0.17);
    for s in [-1.0f32, 1.0] {
        p.poly_shade(&[(c + s * w as f32 * 0.22, h as f32 * 0.62), (c + s * (c - 1.0), h as f32 * 0.86), (c + s * (c - 1.0), h as f32), (c + s * w as f32 * 0.2, h as f32 * 0.88)], |x, y| ramp(r, 0.6 - s * 0.14 - (y as f32 / h as f32 - 0.6) * 0.4, x, y));
    }
    for y in 0..h * 9 / 10 {
        let t = y as f32 / (h as f32 * 0.9);
        let half = body * (t * 1.9).min(1.0).powf(0.55) * if t > 0.8 { 1.0 - (t - 0.8) * 1.1 } else { 1.0 };
        for x in (c - half) as i32..(c + half) as i32 {
            let u = (x as f32 + 0.5 - c) / half;
            p.dot(x, y, ramp(if t < 0.2 || (0.52..0.56).contains(&t) { r } else { &SHIP }, 0.84 - (u + 0.36).powi(2) * 0.46, x, y));
        }
    }
    p.shade_disc(c, h as f32 * 0.34, body * 0.56, body * 0.56, |u, v, (x, y)| if u.span(v) > 0.72 { ramp(&BRASS, 0.6 - v * 0.3, x, y) } else { ramp(&GLASS, 0.5 - v * 0.3 + if (u - v).abs() < 0.2 { 0.3 } else { 0.0 }, x, y) });
    p.poly_shade(&[(c - body * 0.6, h as f32 * 0.9), (c + body * 0.6, h as f32 * 0.9), (c + body * 0.86, h as f32), (c - body * 0.86, h as f32)], |x, y| ramp(&IRON, 0.7 - (x as f32 - c) / body * 0.4, x, y));
    p.done()
}

pub fn satellite() -> Sprite {
    let mut p = pix(110, 40);
    p.stamp(&solar_wing(38, 22), 0, 9).stamp(&solar_wing(38, 22), 72, 9).rect(38, 19, 34, 2, STEEL[3]).grad(44, 8, 22, 24, &GOLD, 0.8, 0.3, false).rect(44, 8, 22, 1, GOLD[4]).disc(55.0, 20.0, 5.0, 5.0, IRON[1]).disc(55.0, 20.0, 3.0, 3.0, lit(0x62c8f0, 200));
    p.rect(54, 0, 1, 8, STEEL[3]).rect(52, 0, 5, 2, STEEL[4]).rect(48, 32, 14, 3, SHIP[3]).rect(51, 35, 8, 3, SHIP[2]);
    p.done()
}

/// Goes round and round, so that the coffee stays in the cups.
pub fn station_ring(d: i32) -> Sprite {
    let c = d as f32 * 0.5;
    let mut p = pix(d, d);
    for k in 0..3 {
        let a = V2::from_ang(k as f32 * PI / 3.0);
        for i in -4..=4 {
            let n = v2(-a.y, a.x) * i as f32;
            let (q, z) = (v2(c, c) - a * (c - 14.0) + n, v2(c, c) + a * (c - 14.0) + n);
            p.line(q.x as i32, q.y as i32, z.x as i32, z.y as i32, SHIP[(3 - i32::abs(i) / 2).max(1) as usize]);
        }
    }
    p.shade_disc(c, c, c, c, |u, v, (x, y)| {
        let far = u.span(v);
        let wide = 26.0 / c;
        if far < 1.0 - wide {
            return 0;
        }
        let t = (far - 1.0 + wide) / wide;
        let a = (v.atan2(u) / TAU + 1.0) * 24.0;
        if (0.36..0.64).contains(&t) && (0.3..0.7).contains(&a.fract()) {
            return if hash2(a as i32 % 24, 0, 2211) < 0.7 { lit(0xffe0a0, 230) } else { 0x26304a };
        }
        ramp(&SHIP, 0.9 - (t - 0.36).abs() * 0.9 - if a.fract() < 0.06 { 0.3 } else { 0.0 }, x, y)
    });
    p.ball(c, c, 30.0, 30.0, &SHIP).disc(c, c, 15.0, 15.0, SHIP[0]).disc(c, c, 12.0, 12.0, lit(0xffe0a0, 230)).rect(c as i32 - 1, c as i32 - 12, 2, 24, SHIP[0]).rect(c as i32 - 12, c as i32 - 1, 24, 2, SHIP[0]);
    p.done()
}

/// A round door with a wheel on it.
pub fn airlock(r: &Ramp) -> Sprite {
    let mut p = pix(92, 100);
    for y in 0..100 {
        for x in 0..92 {
            let cut = (x.min(91 - x) + y).min(200);
            if cut >= 16 {
                let edge = x < 7 || x > 84 || y < 7 || cut < 23;
                p.dot(x, y, if edge { if (x + y).rem_euclid(16) < 8 { BRASS[3] } else { IRON[1] } } else { ramp(&SHIP, 0.6 - y as f32 * 0.002, x, y) });
            }
        }
    }
    p.ball(46.0, 54.0, 32.0, 32.0, &SHIP).shade_disc(46.0, 54.0, 28.0, 28.0, |u, v, (x, y)| ramp(r, 0.66 - (u + v) * 0.24, x, y));
    p.shade_disc(46.0, 42.0, 10.0, 8.0, |_, v, (x, y)| ramp(&NIGHT, 0.5 - v * 0.3, x, y)).disc(46.0, 66.0, 9.0, 9.0, STEEL[1]).disc(46.0, 66.0, 6.5, 6.5, r[2]).rect(45, 57, 2, 18, STEEL[3]).rect(37, 65, 18, 2, STEEL[3]).disc(46.0, 66.0, 2.5, 2.5, STEEL[4]);
    p.done()
}

/// Pushes. Points to the right.
pub fn nozzle(w: i32, h: i32, on: bool) -> Sprite {
    let mut p = pix(w, h);
    for x in 0..w {
        let t = x as f32 / w as f32;
        let half = h as f32 * (0.24 + 0.26 * t.sqrt());
        for y in 0..h {
            let v = (y as f32 + 0.5 - h as f32 * 0.5) / half;
            if v.abs() < 1.0 {
                let ring = (t * 6.0).fract() < 0.16;
                p.dot(x, y, if on && t > 0.9 { lit(mix(0x9ae0ff, 0xffffff, 1.0 - v.abs()), 255) } else { ramp(&IRON, 0.8 - (v + 0.4).powi(2) * 0.42 - if ring { 0.24 } else { 0.0 }, x, y) });
            }
        }
    }
    p.done()
}

/// A lump of the early days, with holes in it.
pub fn asteroid(d: i32, seed: i32) -> Sprite {
    let mut p = pix(d, d);
    let c = d as f32 * 0.5;
    let holes: Vec<V2> = (0..6).map(|i| v2(hash2(i, seed, 2213) - 0.5, hash2(i, seed, 2217) - 0.5) * 1.3).collect();
    p.shade_disc(c, c, c, c, |u, v, (x, y)| {
        let a = v.atan2(u);
        let edge = 0.8 + 0.1 * (a * 3.0 + seed as f32).sin() + 0.06 * (a * 7.0 + seed as f32 * 2.0).sin();
        let far = u.span(v);
        if far > edge {
            return 0;
        }
        let mut t = 0.56 - (u * 0.6 + v * 0.7) * 0.4 + (noise2(x as f32 * 0.14, y as f32 * 0.14, seed as u32) - 0.5) * 0.3;
        for (i, h) in holes.iter().enumerate() {
            let q = v2(u, v) - *h;
            let r = 0.1 + 0.03 * i as f32;
            if q.len() < r {
                t += if q.x + q.y < 0.0 { -0.3 } else { 0.12 };
            }
        }
        ramp(&STONE, t, x, y)
    });
    p.done()
}

// ---- down there --------------------------------------------------------------------------

/// Branches that aren't a plant.
pub fn coral(w: i32, h: i32, r: &Ramp, seed: i32) -> Sprite {
    let mut p = pix(w, h);
    let mut rng = Rng::new(seed as u64 + 77);
    let mut all = vec![(v2(w as f32 * 0.5, h as f32), -PI * 0.5, h as f32 * 0.3, (h as f32 * 0.075).max(2.6), 0)];
    let mut twigs = Vec::new();
    while let Some((a, ang, l, wide, deep)) = all.pop() {
        let b = a + V2::from_ang(ang) * l;
        twigs.push((a, b, wide));
        if deep < 4 {
            let n = if deep == 0 { 3 } else { 2 };
            for i in 0..n {
                let s = (i as f32 - (n - 1) as f32 * 0.5) * rng.range(0.6, 0.95) + rng.sf() * 0.16;
                all.push((b, (ang + s).clamp(-PI * 0.98, -PI * 0.02), l * rng.range(0.6, 0.84), wide * 0.76, deep + 1));
            }
        }
    }
    // Fit it into its frame, whatever grew.
    let (lo, hi) = twigs.iter().fold((v2(f32::MAX, f32::MAX), v2(f32::MIN, f32::MIN)), |(lo, hi), t| (v2(lo.x.min(t.1.x), lo.y.min(t.1.y)), v2(hi.x.max(t.1.x), hi.y.max(t.1.y))));
    let (kx, ky) = ((w as f32 - 8.0) / (hi.x - lo.x).max(1.0), (h as f32 - 6.0) / (h as f32 - lo.y).max(1.0));
    let k = kx.min(ky).min(1.4);
    let mid = v2(w as f32 * 0.5, h as f32);
    let fit = |q: V2| mid + (q - mid) * k + v2(-((lo.x + hi.x) * 0.5 - mid.x) * k * ((h as f32 - q.y) / h as f32).min(1.0), 0.0);
    for (a, b, wide) in twigs {
        let (a, b) = (fit(a), fit(b));
        let n = ((b - a).len() * 1.5) as i32 + 1;
        for i in 0..=n {
            let q = a + (b - a) * (i as f32 / n as f32);
            p.shade_disc(q.x, q.y, wide, wide, |u, _, (x, y)| ramp(r, 0.6 - u * 0.24 + (1.0 - q.y / h as f32) * 0.2 - 0.1, x, y));
        }
        p.disc(b.x, b.y, wide * 0.9, wide * 0.9, r[4]);
    }
    p.done()
}

/// Looks clever, isn't.
pub fn brain_coral(w: i32, h: i32, r: &Ramp, seed: i32) -> Sprite {
    let mut p = pix(w, h);
    p.shade_disc(w as f32 * 0.5, h as f32, w as f32 * 0.5, h as f32, |u, v, (x, y)| {
        let a = noise2(x as f32 * 0.16, y as f32 * 0.16, seed as u32 + 2221);
        let groove = ((a * 6.0).fract() - 0.5).abs() < 0.17;
        ramp(r, 0.62 - u * 0.24 - (v + 0.6) * 0.3 - if groove { 0.3 } else { 0.0 }, x, y)
    });
    p.done()
}

/// Flat as a hand, and full of holes.
pub fn sea_fan(w: i32, h: i32, r: &Ramp, seed: i32) -> Sprite {
    let mut p = pix(w, h);
    let foot = v2(w as f32 * 0.5, h as f32);
    for y in 0..h {
        for x in 0..w {
            let q = v2(x as f32 + 0.5, y as f32 + 0.5) - foot;
            let (l, a) = (q.len() / h as f32, q.x.atan2(-q.y));
            let edge = 0.94 - a.abs() * 0.32 + (noise2(a * 9.0, seed as f32, 2223) - 0.5) * 0.16;
            if l > edge || a.abs() > 1.35 {
                continue;
            }
            let n = (l * 7.0).floor().exp2().clamp(4.0, 34.0);
            let spoke = ((a + (l * 5.0 + seed as f32).sin() * 0.06) * n / 1.6).rem_euclid(1.0) < 0.3;
            let ring = (l * h as f32 / 5.0 + a * 1.5).rem_euclid(1.0) < 0.24;
            if spoke || ring && l > 0.24 || l < 0.12 && a.abs() < 0.4 || l > edge - 0.03 {
                p.dot(x, y, ramp(r, 0.4 + l * 0.44 - a * 0.1, x, y));
            }
        }
    }
    p.done()
}

/// Sways, or would if it were allowed to.
pub fn kelp(h: i32, seed: i32) -> Sprite {
    let mut p = pix(44, h);
    let r: Ramp = [0x1c3a30, 0x2c5a3a, 0x4a7e3e, 0x7aa046, 0xb0c65e];
    let mid = |y: i32| 22.0 + (y as f32 * 0.035 + seed as f32 * 1.7).sin() * 8.0 * (1.0 - y as f32 / h as f32 * 0.7);
    for y in 0..h {
        p.rect(mid(y) as i32, y, 2, 1, r[1]);
    }
    for (i, y) in (6..h - 14).step_by(11).enumerate() {
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let l = 15.0 * (1.0 - (y as f32 / h as f32 - 0.4).abs() * 0.6);
        for k in 0..=(l * 1.6) as i32 {
            let t = k as f32 / (l * 1.6);
            let q = v2(mid(y) + side * l * t, y as f32 + 5.0 - 13.0 * t * (1.4 - t));
            let half = (t * PI).sin() * 3.2 + 0.4;
            for j in -(half as i32)..=half as i32 {
                p.dot(q.x as i32, q.y as i32 + j, ramp(&r, 0.62 - j as f32 * 0.12 + (hash2(i as i32, seed, 2227) - 0.5) * 0.24, q.x as i32, q.y as i32 + j));
            }
        }
        p.disc(mid(y) + side * 2.0, y as f32 + 5.0, 2.0, 2.0, r[4]);
    }
    p.done()
}

/// A bunch of soft fingers.
pub fn anemone(w: i32, h: i32, r: &Ramp, seed: i32) -> Sprite {
    let mut p = pix(w, h);
    let n = w / 5;
    for i in 0..n {
        let u = (i as f32 + 0.5) / n as f32 * 2.0 - 1.0;
        let l = h as f32 * (0.9 - u * u * 0.34) * (0.8 + 0.2 * hash2(i, seed, 2231));
        for k in 0..=(l * 1.2) as i32 {
            let t = k as f32 / (l * 1.2);
            let x = w as f32 * 0.5 + u * w as f32 * (0.26 + 0.2 * t) + (t * 5.0 + i as f32 * 1.9).sin() * 2.2 * t;
            let y = h as f32 - 3.0 - (l - 5.0) * t;
            p.rect(x as i32 - 1, y as i32, 3, 1, ramp(r, 0.3 + t * 0.5, x as i32, y as i32));
            if k == (l * 1.2) as i32 {
                p.disc(x + 0.5, y, 2.4, 2.4, lit(r[4], 70));
            }
        }
    }
    p.shade_disc(w as f32 * 0.5, h as f32, w as f32 * 0.32, 7.0, |u, _, (x, y)| ramp(r, 0.4 - u * 0.2, x, y));
    p.done()
}

/// Mostly water, a little electricity.
pub fn jelly(r: &Ramp, seed: i32) -> Sprite {
    let mut p = pix(48, 74);
    for i in 0..8 {
        let x0 = 10.0 + i as f32 * 4.0;
        let l = 26.0 + hash2(i, seed, 2237) * 20.0;
        for y in 0..l as i32 {
            let x = x0 + (y as f32 * 0.24 + i as f32 * 1.3 + seed as f32).sin() * 2.4;
            if y % 5 != 4 {
                p.dot(x as i32, 24 + y, lit(r[if i % 2 == 0 { 3 } else { 2 }], 110));
            }
        }
    }
    p.shade_disc(24.0, 24.0, 22.0, 22.0, |u, v, (x, y)| {
        if v > 0.12 + (u * 14.0).sin() * 0.05 {
            return 0;
        }
        let rib = (u * 4.0).fract().abs() < 0.16;
        if u.span(v) > 0.86 { lit(r[4], 170) } else if bayer(x, y) < 0.74 { lit(ramp(r, 0.6 - v * 0.3 + if rib { 0.2 } else { 0.0 }, x, y), 130) } else { 0 }
    });
    p.done()
}

/// Only passing through.
pub fn shark() -> Sprite {
    let r: Ramp = [0x2c4258, 0x3f5c78, 0x5a7c98, 0x86a6bc, 0xc8dce4];
    let mut p = pix(170, 66);
    p.poly_shade(&[(74.0, 22.0), (88.0, 2.0), (100.0, 0.0), (98.0, 24.0)], |x, y| ramp(&r, 0.4, x, y)).poly_shade(&[(150.0, 30.0), (170.0, 4.0), (163.0, 32.0), (168.0, 52.0), (150.0, 38.0)], |x, y| ramp(&r, 0.44, x, y));
    p.poly_shade(&[(56.0, 42.0), (84.0, 42.0), (92.0, 64.0), (84.0, 65.0)], |x, y| ramp(&r, 0.3, x, y)).poly_shade(&[(120.0, 38.0), (134.0, 38.0), (134.0, 50.0)], |x, y| ramp(&r, 0.3, x, y));
    for x in 0..154 {
        let t = x as f32 / 154.0;
        let (up, low) = ((t * 6.0).min(1.0).sqrt() * (1.0 - t).powf(0.7) * 19.0 + 2.0, (t * 7.0).min(1.0).sqrt() * (1.0 - t).powf(0.9) * 16.0 + 1.5);
        for y in (33.0 - up) as i32..(33.0 + low) as i32 {
            let v = (y as f32 - 33.0) / 18.0;
            p.dot(x, y, if v > 0.24 - t * 0.1 { ramp(&r, 0.96 - v * 0.2, x, y) } else { ramp(&r, 0.42 - v * 0.24, x, y) });
        }
    }
    p.disc(17.0, 27.0, 2.4, 2.4, INK).dot(16, 26, WHITE);
    for x in [36, 41, 46, 51] {
        p.line(x, 28, x - 2, 38, r[0]);
    }
    p.line(4, 37, 26, 41, INK);
    for x in (6..26).step_by(3) {
        p.dot(x, 38 + x / 10, WHITE).dot(x + 1, 39 + x / 10, WHITE);
    }
    p.done()
}

/// It was a big one.
pub fn whale_bones(w: i32) -> Sprite {
    let h = w * 3 / 8;
    let mut p = pix(w, h);
    let (fw, fh) = (w as f32, h as f32);
    let spine = |t: f32| fh * (0.3 - 0.16 * (t * PI).sin() + 0.5 * (t - 0.55).max(0.0));
    for i in 0..9 {
        let t = 0.3 + i as f32 * 0.052;
        let (x, y) = (fw * t, spine(t));
        let l = (fh - y) * (0.96 - (i as f32 - 3.0).abs() * 0.05);
        for k in 0..=40 {
            let a = k as f32 / 40.0;
            let q = v2(x + (a * PI).sin() * fw * 0.045 + a * 5.0, y + l * a);
            p.rect(q.x as i32, q.y as i32, 5, 3, BONE[if k % 9 == 8 { 1 } else { 3 }]).rect(q.x as i32 + 4, q.y as i32, 1, 3, BONE[1]);
        }
    }
    for i in 0..30 {
        let t = 0.24 + i as f32 * 0.025;
        let r = 6.5 - (t - 0.3).max(0.0) * 6.0;
        p.ball(fw * t, spine(t), r + 0.6, r, &BONE).rect((fw * t) as i32 - 1, (spine(t) - r * 1.7) as i32, 3, r as i32, BONE[2]);
    }
    p.poly_shade(&[(0.0, fh * 0.62), (fw * 0.1, fh * 0.32), (fw * 0.2, fh * 0.14), (fw * 0.27, fh * 0.24), (fw * 0.24, fh * 0.5), (fw * 0.08, fh * 0.7)], |x, y| ramp(&BONE, 0.86 - y as f32 / fh * 0.5, x, y));
    p.poly_shade(&[(fw * 0.02, fh * 0.86), (fw * 0.22, fh * 0.62), (fw * 0.25, fh * 0.56), (fw * 0.24, fh * 0.74), (fw * 0.05, fh * 0.97)], |x, y| ramp(&BONE, 0.62, x, y)).disc(fw * 0.185, fh * 0.4, fw * 0.022, fh * 0.06, INK);
    p.done()
}

/// Yellow, like all of them.
pub fn submarine() -> Sprite {
    let mut p = pix(190, 104);
    p.rect(176, 40, 10, 44, BRASS[1]).disc(182.0, 62.0, 7.0, 26.0, BRASS[2]).rect(168, 57, 12, 9, IRON[2]).poly_shade(&[(140.0, 42.0), (166.0, 22.0), (172.0, 52.0)], |x, y| ramp(&CHEESE, 0.5, x, y)).poly_shade(&[(140.0, 82.0), (166.0, 98.0), (172.0, 72.0)], |x, y| ramp(&CHEESE, 0.3, x, y));
    p.grad(62, 14, 46, 30, &CHEESE, 0.8, 0.5, true).rect(60, 12, 50, 4, CHEESE[1]).rect(60, 12, 50, 1, CHEESE[4]).rect(94, 0, 4, 13, IRON[2]).rect(84, 0, 14, 4, IRON[2]).rect(83, 0, 2, 4, GLASS[3]);
    p.shade_disc(88.0, 62.0, 86.0, 32.0, |u, v, (x, y)| ramp(&CHEESE, 0.74 - v * 0.4 - u * 0.06 - if (x + 7) % 44 == 0 { 0.3 } else if (x + 7) % 44 == 22 && y % 7 == 3 { 0.24 } else { 0.0 }, x, y));
    p.rect(6, 70, 160, 5, CRIMSON[2]).rect(6, 70, 160, 1, CRIMSON[3]);
    for x in [44, 84, 124] {
        p.ball(x as f32, 55.0, 13.0, 13.0, &BRASS).disc(x as f32, 55.0, 9.0, 9.0, BRASS[0]).shade_disc(x as f32, 55.0, 8.0, 8.0, |u, v, (a, b)| lit(if (u + v).abs() < 0.24 { 0xfff6d0 } else { ramp(&[0xb0702c, 0xe0a040, 0xffcc60, 0xffe08a, 0xfff2c0], 0.6 - v * 0.3, a, b) }, 190));
    }
    p.disc(5.0, 58.0, 5.0, 7.0, lit(0xfff0b0, 255));
    p.done()
}

/// Somebody lost a pearl.
pub fn clam(r: &Ramp) -> Sprite {
    let mut p = pix(64, 44);
    p.shade_disc(32.0, 24.0, 30.0, 23.0, |u, v, (x, y)| if v > 0.1 { 0 } else { ramp(r, 0.7 - v * 0.2 - if ((u * 1.4).atan2(1.2 - v) * 9.0).fract().abs() < 0.24 { 0.3 } else { 0.0 }, x, y) });
    p.shade_disc(32.0, 26.0, 25.0, 13.0, |_, _, (x, y)| ramp(&ROSE, 0.7, x, y)).ball(32.0, 24.0, 7.0, 7.0, &[0x9a90a8, 0xc8c0d0, 0xe8e0ec, 0xfaf4fa, 0xffffff]);
    p.shade_disc(32.0, 26.0, 31.0, 17.0, |u, v, (x, y)| if v < 0.1 + (u * 13.0).sin() * 0.06 { 0 } else { ramp(r, 0.66 - v * 0.4 - if (u * 6.5).fract().abs() < 0.2 { 0.24 } else { 0.0 }, x, y) });
    p.done()
}

/// Two thousand years old, and still not empty.
pub fn amphora(seed: i32) -> Sprite {
    let mut p = pix(34, 52);
    let r: &Ramp = [&RUST, &TAN, &BRICK][seed.rem_euclid(3) as usize];
    for (y, half) in [(0, 6), (2, 4), (9, 4)] {
        p.rect(17 - half, y, half * 2, 3, r[3]);
    }
    p.tube(13, 3, 8, 10, r, false);
    for y in 10..52 {
        let t = (y - 10) as f32 / 42.0;
        let half = 14.0 * (t * PI * 0.86 + 0.32).sin().max(0.12);
        for x in (17.0 - half) as i32..(17.0 + half) as i32 {
            let u = (x as f32 + 0.5 - 17.0) / half;
            let line = matches!(y, 20 | 32) || (21..32).contains(&y) && (x + y * (if x % 8 < 4 { 1 } else { -1 })).rem_euclid(8) == 0;
            p.dot(x, y, if line { INK } else { ramp(r, 0.76 - (u + 0.3).powi(2) * 0.46, x, y) });
        }
    }
    p.line(12, 4, 5, 10, r[2]).line(5, 10, 6, 18, r[2]).line(21, 4, 28, 10, r[1]).line(28, 10, 27, 18, r[1]);
    p.done()
}

pub fn starfish(r: &Ramp) -> Sprite {
    let mut p = pix(26, 22);
    p.shade_disc(13.0, 12.0, 13.0, 13.0, |u, v, (x, y)| {
        let a = (u.atan2(-v) / TAU * 5.0).rem_euclid(1.0);
        let edge = 0.36 + 0.6 * ((a - 0.5).abs() * 2.0).powf(1.8);
        if u.span(v) > edge { 0 } else { ramp(r, 0.76 - u.span(v) * 0.4 + if (x + y) % 4 == 0 { 0.2 } else { 0.0 }, x, y) }
    });
    p.done()
}

// ---- high up -----------------------------------------------------------------------------

/// Where numbers get moved from one place to another.
pub fn desk(seed: i32) -> Sprite {
    let mut p = pix(120, 76);
    let r: &Ramp = [&BLUE, &TEAL, &PLUM][seed.rem_euclid(3) as usize];
    // The chair, the table and what is on it.
    p.grad(6, 24, 22, 22, r, 0.7, 0.4, false).rect(6, 24, 22, 1, r[4]).tube(8, 48, 24, 5, r, true).rect(18, 53, 3, 14, IRON[2]).rect(8, 67, 23, 3, IRON[2]).disc(10.0, 72.0, 2.5, 2.5, IRON[1]).disc(29.0, 72.0, 2.5, 2.5, IRON[1]);
    p.rect(34, 40, 84, 4, WOOD[3]).rect(34, 40, 84, 1, WOOD[4]).rect(38, 44, 3, 32, STEEL[2]).grad(88, 44, 28, 32, &STEEL, 0.7, 0.4, false).rect(90, 48, 24, 1, STEEL[0]).rect(90, 60, 24, 1, STEEL[0]).rect(98, 52, 8, 2, STEEL[4]).rect(98, 64, 8, 2, STEEL[4]);
    p.rect(50, 14, 34, 22, RUBBER[1]).rect(52, 16, 30, 18, lit([0x3a78c0, 0x2c8a6a, 0x503a90][seed.rem_euclid(3) as usize], 150)).rect(64, 36, 6, 4, RUBBER[2]);
    for i in 0..5 {
        let l = 6 + (hash2(i, seed, 2241) * 18.0) as i32;
        p.rect(54, 18 + i * 3, l, 1, lit(0xe0f0ff, 200));
    }
    p.rect(44, 38, 18, 2, RUBBER[3]).rect(92, 32, 8, 8, [CRIMSON[2], STRAW[3], WHITE][seed.rem_euclid(3) as usize]).rect(100, 34, 2, 4, WHITE);
    for i in 0..4 + seed.rem_euclid(3) {
        p.rect(104 - i % 2, 38 - i * 2, 13, 2, if i % 2 == 0 { WHITE } else { PAPER[3] });
    }
    p.done()
}

pub fn cooler() -> Sprite {
    let mut p = pix(24, 68);
    p.shade_disc(12.0, 12.0, 9.0, 12.0, |u, v, (x, y)| ramp(&GLASS, 0.6 - u * 0.24 + if v > -0.2 { -0.14 } else { 0.1 }, x, y)).rect(9, 0, 6, 3, BLUE[3]);
    p.grad(2, 24, 20, 44, &WHITEWASH, 0.92, 0.5, true).rect(2, 24, 20, 2, WHITEWASH[1]).rect(5, 32, 14, 11, WHITEWASH[0]).rect(7, 33, 3, 4, BLUE[3]).rect(14, 33, 3, 4, CRIMSON[3]).rect(5, 42, 14, 2, STEEL[3]);
    p.done()
}

pub fn copier() -> Sprite {
    let mut p = pix(58, 56);
    p.grad(2, 14, 54, 40, &WHITEWASH, 0.86, 0.5, false).rect(0, 10, 58, 5, CONCRETE[3]).rect(0, 10, 58, 1, WHITE).rect(4, 6, 40, 4, CONCRETE[1]).rect(6, 24, 46, 1, CONCRETE[0]).rect(6, 38, 46, 1, CONCRETE[0]).rect(24, 28, 12, 2, CONCRETE[1]).rect(24, 42, 12, 2, CONCRETE[1]);
    p.rect(46, 16, 8, 5, lit(0x62e08a, 170)).rect(6, 17, 34, 2, INK).poly(&[(8.0, 18.0), (30.0, 18.0), (26.0, 26.0), (4.0, 26.0)], WHITE).rect(6, 54, 6, 2, INK).rect(46, 54, 6, 2, INK);
    p.done()
}

/// Two doors, and how far one could fall.
pub fn lift_doors(number: i32) -> Sprite {
    let mut p = pix(78, 104);
    p.grad(0, 12, 78, 92, &STEEL, 0.5, 0.3, false).rect(0, 12, 78, 1, STEEL[4]);
    for x in [7, 39] {
        p.grad(x, 19, 32, 85, &STEEL, 0.94, 0.62, true).rect(x, 19, 1, 85, STEEL[4]);
    }
    p.rect(38, 19, 2, 85, STEEL[0]).rect(72, 54, 4, 10, IRON[1]).rect(73, 56, 2, 2, lit(0xffb545, 230)).rect(73, 60, 2, 2, IRON[3]);
    p.rect(26, 0, 26, 11, INK);
    let words = number.to_string();
    write(&mut p, 39 - font::width(&words) / 2, 2, &words, lit(0xff6a3a, 240), 1);
    p.done()
}

/// Every building site has one, and nobody wants to.
pub fn loo() -> Sprite {
    let mut p = pix(48, 92);
    p.grad(2, 8, 44, 82, &BLUE, 0.7, 0.44, true).poly_shade(&[(0.0, 9.0), (6.0, 1.0), (42.0, 1.0), (48.0, 9.0)], |x, y| ramp(&WHITEWASH, 0.86 - y as f32 * 0.03, x, y)).rect(7, 16, 34, 70, BLUE[1]).grad(8, 17, 32, 68, &BLUE, 0.82, 0.6, true);
    for y in (20..30).step_by(3) {
        p.rect(13, y, 22, 1, BLUE[0]);
    }
    p.rect(33, 48, 4, 8, STEEL[3]).rect(33, 45, 4, 2, CRIMSON[3]).disc(24.0, 40.0, 6.0, 6.0, WHITE).ball(24.0, 41.0, 3.4, 3.0, &ORANGE).rect(23, 36, 2, 2, GREEN[1]).rect(0, 88, 48, 4, IRON[2]);
    p.done()
}

/// Bricks as they come from the shop.
pub fn pallet(seed: i32) -> Sprite {
    let mut p = pix(84, 60);
    for y in 0..46 {
        for x in 4..80 {
            let (row, u, v) = (y / 9, (x + y / 9 % 2 * 7) % 14, y % 9);
            if row == 0 && hash2((x + y / 9 % 2 * 7) / 14, seed, 2243) < 0.4 {
                continue;
            }
            p.dot(x, y, if u == 0 || v == 0 { BRICK[0] } else { ramp(&BRICK, 0.5 + (hash2((x + row % 2 * 7) / 14, row, 2245) - 0.5) * 0.4 + if v == 1 { 0.16 } else { 0.0 }, x, y) });
        }
    }
    p.rect(22, 9, 3, 37, IRON[3]).rect(58, 9, 3, 37, IRON[3]).tube(0, 46, 84, 4, &WOOD, true).tube(0, 56, 84, 4, &WOOD, true).rect(2, 50, 9, 6, WOOD[1]).rect(37, 50, 9, 6, WOOD[1]).rect(72, 50, 9, 6, WOOD[1]);
    p.done()
}

/// Two men on two ropes used to stand here.
pub fn window_lift(w: i32, rope: i32) -> Sprite {
    let mut p = pix(w, rope + 44);
    for x in [8, w - 10] {
        p.rect(x, 0, 2, rope + 10, IRON[2]).rect(x - 3, rope + 4, 8, 8, IRON[3]);
    }
    for y in [rope + 10, rope + 24] {
        p.tube(2, y, w - 4, 3, &BRASS, true);
    }
    for x in (2..w - 2).step_by(((w - 6) / 4).max(6) as usize) {
        p.rect(x, rope + 10, 3, 28, BRASS[2]);
    }
    p.grad(0, rope + 36, w, 8, &STEEL, 0.8, 0.3, false).rect(0, rope + 36, w, 1, STEEL[4]).ball(w as f32 * 0.7, rope as f32 + 32.0, 6.0, 5.0, &CRIMSON).rect(w * 7 / 10 - 6, rope + 28, 12, 3, GLASS[3]);
    p.done()
}

// ---- in the kitchen ----------------------------------------------------------------------

/// A mug one could go swimming in.
pub fn mug(w: i32, h: i32, r: &Ramp, words: &str) -> Sprite {
    let mut p = pix(w, h);
    let body = w * 3 / 4;
    p.shade_disc(body as f32, h as f32 * 0.52, w as f32 * 0.24, h as f32 * 0.32, |u, v, (x, y)| if u.span(v) < 0.6 { 0 } else { ramp(r, 0.56 - v * 0.24, x, y) });
    for y in 0..h {
        let inset = if y > h - h / 10 { (y - h + h / 10) / 2 } else { 0 };
        for x in inset..body - inset {
            let u = x as f32 / body as f32;
            p.dot(x, y, ramp(r, 0.94 - (u - 0.3).powi(2) * 1.3 - if y < 4 { -0.2 } else if y == 4 { 0.3 } else { 0.0 }, x, y));
        }
    }
    let k = (body - 20) / font::width(words).max(1);
    write(&mut p, (body - font::width(words) * k) / 2, h / 2 - 4 * k, words, r[0], k);
    p.rect(body / 9, h / 7, body / 22 + 1, h * 3 / 5, r[4]);
    p.done()
}

/// Spoons and more, in a jar.
pub fn utensils(w: i32, h: i32) -> Sprite {
    let mut p = pix(w, h);
    let jar = h * 5 / 11;
    let (fw, fh) = (w as f32, h as f32);
    let stick = |p: &mut Pix, x: f32, lean: f32, top: f32, wide: i32, r: &Ramp| {
        for y in top as i32..h - jar / 2 {
            let q = x + lean * (h as f32 - jar as f32 - y as f32) / fh;
            for i in 0..wide {
                p.dot(q as i32 + i, y, ramp(r, 0.86 - i as f32 / wide as f32 * 0.5, q as i32 + i, y));
            }
        }
    };
    stick(&mut p, fw * 0.3, -fw * 0.3, fh * 0.2, 11, &WOOD);
    p.shade_disc(fw * 0.19, fh * 0.13, fw * 0.12, fh * 0.12, |u, v, (x, y)| ramp(&WOOD, if u.span(v) < 0.7 { 0.36 + u * 0.2 } else { 0.7 - u * 0.24 }, x, y));
    stick(&mut p, fw * 0.48, 0.0, fh * 0.3, 9, &STEEL);
    for i in -3..=3 {
        for k in 0..60 {
            let a = k as f32 / 60.0 * PI;
            let q = v2(fw * 0.5 + i as f32 / 3.0 * a.sin() * fw * 0.11, fh * 0.3 - k as f32 / 60.0 * fh * 0.28);
            p.rect(q.x as i32, q.y as i32, 3, (fh * 0.28 / 60.0) as i32 + 2, STEEL[if i < 0 { 4 } else { 2 }]);
        }
    }
    stick(&mut p, fw * 0.66, fw * 0.3, fh * 0.26, 11, &IRON);
    p.poly_shade(&[(fw * 0.7, fh * 0.03), (fw * 0.93, fh * 0.07), (fw * 0.86, fh * 0.3), (fw * 0.7, fh * 0.27)], |x, y| if (x + y / 6) % 17 < 5 && (fh * 0.08..fh * 0.24).contains(&(y as f32)) { 0x40404c } else { ramp(&IRON, 0.72 - (x as f32 - fw * 0.7) / fw, x, y) });
    for y in h - jar..h {
        for x in w / 7..w * 6 / 7 {
            let u = (x - w / 7) as f32 / (w * 5 / 7) as f32;
            let v = (y - h + jar) as f32 / jar as f32;
            let band = (0.3..0.36).contains(&v) || (0.7..0.76).contains(&v);
            p.dot(x, y, ramp(if band { &BLUE } else { &ENAMEL }, 0.94 - (u - 0.3).powi(2) * 1.2 - if v < 0.03 { -0.1 } else if v < 0.05 { 0.3 } else { 0.0 }, x, y));
        }
    }
    p.done()
}

/// A glass jar with a label and a lid.
pub fn spice(w: i32, h: i32, words: &str, r: &Ramp) -> Sprite {
    let mut p = pix(w, h);
    let lid = h / 5;
    for y in lid..h {
        for x in 2..w - 2 {
            let u = (x - 2) as f32 / (w - 4) as f32;
            let full = y > lid + h / 9 + ((x as f32 * 0.09).sin() * 4.0) as i32;
            let grain = (hash2(x / 3, y / 3, 2251) - 0.5) * 0.4;
            p.dot(x, y, if u < 0.05 || u > 0.95 || y > h - 5 { GLASS[2] } else if (0.12..0.17).contains(&u) { GLASS[4] } else if full { ramp(r, 0.56 + grain - u * 0.14, x, y) } else { GLASS[1] });
        }
    }
    p.grad(0, 0, w, lid, &STEEL, 0.9, 0.4, true).rect(0, 0, w, 3, STEEL[4]).rect(0, lid - 3, w, 3, STEEL[1]);
    for x in (4..w - 2).step_by(7) {
        p.rect(x, 5, 2, lid - 9, STEEL[1]);
    }
    let (y0, th) = (h * 45 / 100, h * 3 / 10);
    p.rect(w / 10, y0, w * 8 / 10, th, PAPER[4]).rect(w / 10 + 3, y0 + 3, w * 8 / 10 - 6, 2, CRIMSON[2]).rect(w / 10 + 3, y0 + th - 5, w * 8 / 10 - 6, 2, CRIMSON[2]);
    let k = ((w * 7 / 10) / font::width(words).max(1)).max(1);
    write(&mut p, (w - font::width(words) * k) / 2, y0 + th / 2 - 4 * k + k, words, 0x4a2a28, k);
    p.done()
}

/// Whistles when it is done.
pub fn kettle(w: i32, h: i32, r: &Ramp) -> Sprite {
    let mut p = pix(w, h);
    let (fw, fh) = (w as f32, h as f32);
    p.shade_disc(fw * 0.52, fh * 0.42, fw * 0.3, fh * 0.42, |u, v, (x, y)| if u.span(v) < 0.84 || v > 0.1 { 0 } else { ramp(&RUBBER, 0.7 - v * 0.2, x, y) });
    p.poly_shade(&[(fw * 0.24, fh * 0.74), (fw * 0.2, fh * 0.6), (0.0, fh * 0.32), (fw * 0.09, fh * 0.3), (fw * 0.3, fh * 0.52)], |x, y| ramp(r, 0.76 - x as f32 / fw, x, y));
    for y in (fh * 0.36) as i32..h {
        let t = (y as f32 - fh * 0.36) / (fh * 0.64);
        let half = fw * 0.38 * (0.46 + 0.54 * (t * PI * 0.62).sin()).min(1.0);
        for x in (fw * 0.54 - half) as i32..(fw * 0.54 + half) as i32 {
            let u = (x as f32 - fw * 0.54) / half;
            let shine = (u + 0.52).abs() < 0.07 && (0.2..0.8).contains(&t);
            p.dot(x, y, if shine { WHITE } else { ramp(r, 0.8 - (u + 0.4).powi(2) * 0.4 - if t > 0.94 { 0.4 } else { 0.0 }, x, y) });
        }
    }
    p.shade_disc(fw * 0.54, fh * 0.38, fw * 0.2, fh * 0.07, |_, v, (x, y)| ramp(r, 0.7 - v * 0.3, x, y)).ball(fw * 0.54, fh * 0.28, fw * 0.045, fh * 0.05, &RUBBER);
    p.done()
}

/// Two handles, and the edge that one falls over.
pub fn soup_pot(w: i32, h: i32, r: &Ramp) -> Sprite {
    let mut p = pix(w + 60, h);
    for x in [0, w + 32] {
        p.shade_disc(x as f32 + 14.0, h as f32 * 0.3, 14.0, 22.0, |u, v, (a, b)| if u.span(v) < 0.56 { 0 } else { ramp(&RUBBER, 0.7 - v * 0.3, a, b) });
    }
    for y in 0..h {
        for x in 0..w {
            let u = x as f32 / w as f32;
            let t = 0.96 - (u - 0.26).powi(2) * 1.1 - if y < 5 { -0.1 } else if y < 8 { 0.4 } else if y > h - 9 { 0.3 } else { 0.0 };
            p.dot(x + 30, y, ramp(r, t, x, y));
        }
    }
    p.rect(30 + w / 12, h / 7, w / 40, h * 2 / 3, r[4]);
    p.done()
}

/// A litre, or a swimming pool, depending on who asks.
pub fn carton(w: i32, h: i32, r: &Ramp, words: &str) -> Sprite {
    let mut p = pix(w, h);
    let roof = h / 5;
    p.grad(0, roof, w, h - roof, &WHITEWASH, 1.0, 0.72, true).rect(w * 3 / 10, 0, w * 4 / 10, h / 22, WHITEWASH[3]);
    p.poly_shade(&[(0.0, roof as f32), (w as f32 * 0.3, h as f32 / 24.0), (w as f32 * 0.7, h as f32 / 24.0), (w as f32, roof as f32)], |x, y| ramp(&WHITEWASH, 0.92 - y as f32 / roof as f32 * 0.24, x, y)).rect(0, roof, w, 2, WHITEWASH[1]);
    p.rect(w * 3 / 10, 0, w * 4 / 10, 2, WHITE).ball(w as f32 * 0.5, h as f32 * 0.12, w as f32 * 0.09, w as f32 * 0.08, r);
    for y in h * 11 / 20..h {
        for x in 0..w {
            let wave = h as f32 * 0.6 + (x as f32 / w as f32 * TAU).sin() * h as f32 * 0.03;
            if y as f32 > wave {
                p.dot(x, y, ramp(r, 0.62 - x as f32 / w as f32 * 0.2, x, y));
            }
        }
    }
    let k = (w * 8 / 10) / font::width(words).max(1);
    write(&mut p, (w - font::width(words) * k) / 2 + k / 2, h * 3 / 10 + k / 2, words, r[4], k);
    write(&mut p, (w - font::width(words) * k) / 2, h * 3 / 10, words, r[1], k);
    p.rect(0, roof, 1, h - roof, WHITE).rect(w - 2, roof, 2, h - roof, WHITEWASH[1]);
    p.done()
}

/// Breakfast, with something inside that rattles.
pub fn cereal(w: i32, h: i32) -> Sprite {
    let mut p = pix(w, h);
    p.grad(0, 0, w, h, &ORANGE, 0.84, 0.56, true).rect(0, 0, w, 4, ORANGE[4]).rect(w - 3, 0, 3, h, ORANGE[1]);
    let (fw, fh) = (w as f32, h as f32);
    p.shade_disc(fw * 0.5, fh * 0.24, fw * 0.45, fh * 0.13, |u, v, (x, y)| ramp(&STRAW, 0.9 - (u + v) * 0.1, x, y));
    for (i, s) in ["SQUASH", "PUFFS"].into_iter().enumerate() {
        let k = (w * 7 / 10) / font::width("SQUASH");
        let (x, y) = ((w - font::width(s) * k) / 2, h * 15 / 100 + i as i32 * 9 * k);
        write(&mut p, x + k, y + k, s, CRIMSON[0], k);
        write(&mut p, x, y, s, CRIMSON[2], k);
    }
    // The bowl, and somebody who is happy about it.
    p.ball(fw * 0.5, fh * 0.58, fw * 0.25, fh * 0.11, &ORANGE).rect(w / 2 - 4, h * 45 / 100, 9, 12, GREEN[2]).disc(fw * 0.41, fh * 0.56, fw * 0.035, fh * 0.022, INK).disc(fw * 0.59, fh * 0.56, fw * 0.035, fh * 0.022, INK).shade_disc(fw * 0.5, fh * 0.61, fw * 0.1, fh * 0.03, |_, v, _| if v > 0.0 { INK } else { 0 });
    p.shade_disc(fw * 0.5, fh * 0.74, fw * 0.4, fh * 0.16, |u, v, (x, y)| if v < 0.0 { 0 } else { ramp(&BLUE, 0.76 - u * 0.24 - v * 0.2, x, y) }).rect((fw * 0.1) as i32, (fh * 0.72) as i32, (fw * 0.8) as i32, (fh * 0.025) as i32, WHITE);
    for i in 0..13 {
        p.ball(fw * (0.16 + 0.057 * i as f32), fh * (0.715 - 0.012 * (i % 3) as f32), fw * 0.036, fw * 0.034, &CRUST);
    }
    p.done()
}

/// Bread, cut open, so that one sees the holes.
pub fn loaf(w: i32, h: i32) -> Sprite {
    let mut p = pix(w, h);
    for y in 0..h {
        for x in 0..w {
            let (u, v) = (x as f32 / w as f32 * 2.0 - 1.0, y as f32 / h as f32);
            let top = 0.34 * (1.0 - (1.0 - u * u).max(0.0).powf(0.36)) + 0.03 * (u * 9.0).sin().abs();
            if v < top || (v > 0.96 && u.abs() > 0.98) {
                continue;
            }
            let rim = (v - top).min((1.0 - u.abs()) * w as f32 / h as f32 * 0.5).min(1.0 - v);
            let hole = noise2(x as f32 * 0.09, y as f32 * 0.14, 2261);
            p.dot(x, y, if rim < 0.05 { ramp(&CRUST, 0.2 + v * 0.2 + (hash2(x / 2, y / 2, 2263) - 0.5) * 0.2, x, y) } else if rim < 0.08 { CRUST[2] } else { ramp(&STRAW, 0.92 - if hole > 0.7 { 0.34 } else { 0.0 } + (hash2(x / 2, y / 2, 2267) - 0.5) * 0.1, x, y) });
        }
    }
    p.done()
}

/// Two slices go in here. Or two of whoever is closest.
pub fn toaster(w: i32, h: i32, r: &Ramp) -> Sprite {
    let mut p = pix(w, h);
    let round = 16.0;
    for y in 0..h - 8 {
        for x in 0..w {
            let (fx, fy) = ((x as f32 + 0.5).min(w as f32 - x as f32 - 0.5), y as f32 + 0.5);
            if fx < round && fy < round && (round - fx).span(round - fy) > round {
                continue;
            }
            let u = x as f32 / w as f32;
            let shine = ((u + y as f32 / h as f32 * 0.2) * 5.0).fract();
            p.dot(x, y, ramp(if y > h - 26 { &RUBBER } else { r }, if y < 3 { 1.0 } else { 0.74 - y as f32 / h as f32 * 0.3 + if (0.1..0.2).contains(&shine) { 0.24 } else { 0.0 } }, x, y));
        }
    }
    p.rect(w - 15, h / 4, 5, h / 2, INK).grad(w - 22, h * 2 / 5, 19, 13, &RUBBER, 0.8, 0.3, false).disc(w as f32 - 13.0, h as f32 * 0.82, 7.0, 7.0, STEEL[3]).rect(w - 14, h * 82 / 100 - 6, 2, 6, INK);
    p.rect(12, h - 8, 26, 8, RUBBER[1]).rect(w - 38, h - 8, 26, 8, RUBBER[1]);
    p.done()
}

pub fn egg(w: i32, h: i32, r: &Ramp, face: bool) -> Sprite {
    let mut p = pix(w, h);
    let (c, f) = (w as f32 * 0.5, h as f32);
    p.shade_disc(c, f * 0.58, c, f * 0.42, |u, v, (x, y)| if v < 0.0 { 0 } else { ramp(r, 0.88 - (u + 0.3).span(v + 0.3) * 0.4, x, y) }).shade_disc(c, f * 0.58, c, f * 0.58, |u, v, (x, y)| if v > 0.0 { 0 } else { ramp(r, 0.88 - (u + 0.3).span(v * 0.72 + 0.3) * 0.4, x, y) });
    if face {
        p.disc(c - c * 0.3, f * 0.5, c * 0.1, f * 0.05, INK).disc(c + c * 0.3, f * 0.5, c * 0.1, f * 0.05, INK).disc(c, f * 0.64, c * 0.13, f * 0.05, INK);
    }
    p.done()
}

/// Half a pound in its paper, already started.
pub fn butter(w: i32, h: i32) -> Sprite {
    let mut p = pix(w, h);
    p.grad(0, h / 8, w * 3 / 5, h * 7 / 8, &CHEESE, 1.0, 0.74, false).rect(0, h / 8, w * 3 / 5, 3, CHEESE[4]);
    for k in 1..4 {
        p.line(k * 9, h / 8 + 4, k * 9 - 4, h - 4, CHEESE[2]);
    }
    p.poly_shade(&[(w as f32 * 0.5, h as f32 * 0.02), (w as f32, h as f32 * 0.06), (w as f32, h as f32), (w as f32 * 0.46, h as f32), (w as f32 * 0.55, h as f32 * 0.72), (w as f32 * 0.47, h as f32 * 0.5), (w as f32 * 0.56, h as f32 * 0.26)], |x, y| ramp(&SHIP, 0.9 - y as f32 / h as f32 * 0.3 + if (x * 2 + y) % 31 < 2 { 0.2 } else { 0.0 }, x, y));
    let k = (w * 3 / 8) / font::width("BUTTER");
    write(&mut p, w * 58 / 100, h / 2 - 4 * k, "BUTTER", BLUE[2], k.max(1));
    p.done()
}

/// Lies there, and is very sharp. The handle is on the right.
pub fn knife(l: i32, h: i32) -> Sprite {
    let mut p = pix(l, h);
    let blade = l * 3 / 5;
    p.poly_shade(&[(0.0, h as f32 * 0.9), (l as f32 * 0.1, h as f32 * 0.4), (l as f32 * 0.24, h as f32 * 0.1), (blade as f32, 0.0), (blade as f32, h as f32), (6.0, h as f32)], |x, y| ramp(&STEEL, if y > h - h / 5 { 0.98 } else { 0.66 - y as f32 / h as f32 * 0.16 + if (x / 3 + y).rem_euclid(46) < 5 { 0.2 } else { 0.0 } }, x, y));
    p.grad(blade, h / 8, 14, h * 3 / 4, &STEEL, 0.9, 0.3, false).tube(blade + 14, h / 6, l - blade - 14, h * 6 / 11, &RUBBER, true);
    for k in 0..3 {
        p.ball((blade + 40 + k * (l - blade - 70) / 2) as f32, h as f32 * 0.43, 4.5, 4.5, &BRASS);
    }
    p.done()
}

/// Shows the time to people who are too small to be late.
pub fn big_clock(d: i32) -> Sprite {
    let c = d as f32 * 0.5;
    let mut p = pix(d, d);
    p.shade_disc(c, c, c, c, |u, v, (x, y)| {
        let far = u.span(v);
        if far > 0.86 { ramp(&CRIMSON, 0.7 - (u + v) * 0.24, x, y) } else if far > 0.83 { CRIMSON[0] } else { ramp(&WHITEWASH, 0.94 - v * 0.08, x, y) }
    });
    for k in 0..60 {
        let a = V2::from_ang(k as f32 / 60.0 * TAU);
        let (q, z) = (v2(c, c) + a * (c * if k % 5 == 0 { 0.68 } else { 0.76 }), v2(c, c) + a * (c * 0.8));
        for w in 0..if k % 5 == 0 { 4 } else { 1 } {
            p.line(q.x as i32 + w - 2, q.y as i32, z.x as i32 + w - 2, z.y as i32, INK);
        }
    }
    for (ang, l, wide) in [(-2.2f32, 0.42, 5), (0.35, 0.64, 3)] {
        let z = v2(c, c) + V2::from_ang(ang) * c * l;
        for w in 0..wide {
            p.line(c as i32 + w - wide / 2, c as i32, z.x as i32 + w - wide / 2, z.y as i32, INK).line(c as i32, c as i32 + w - wide / 2, z.x as i32, z.y as i32 + w - wide / 2, INK);
        }
    }
    p.disc(c, c, c * 0.05, c * 0.05, CRIMSON[2]);
    p.done()
}

/// Cook this. Not me.
pub fn cookbook(w: i32, h: i32, r: &Ramp, words: &[&str]) -> Sprite {
    let mut p = pix(w, h);
    p.grad(0, 0, w, h, r, 0.72, 0.5, true).rect(0, 0, w / 9, h, r[1]).rect(w / 9, 0, 2, h, r[0]).rect(w - 5, 4, 5, h - 8, PAPER[4]);
    for y in (6..h - 6).step_by(3) {
        p.rect(w - 5, y, 5, 1, PAPER[2]);
    }
    p.rect(w / 6, h / 14, w * 7 / 10, 3, GOLD[3]).rect(w / 6, h - h / 14, w * 7 / 10, 3, GOLD[3]);
    let long = words.iter().map(|s| font::width(s)).max().unwrap_or(1).max(1);
    let k = ((w * 13 / 20) / long).max(1);
    for (i, s) in words.iter().enumerate() {
        write(&mut p, w / 6 + (w * 7 / 10 - font::width(s) * k) / 2, h / 7 + i as i32 * 10 * k, s, GOLD[4], k);
    }
    p.ball(w as f32 * 0.52, h as f32 * 0.74, w as f32 * 0.19, h as f32 * 0.12, &ORANGE).rect(w * 52 / 100 - 3, h * 59 / 100, 7, h / 24 + 3, GREEN[2]);
    p.done()
}

/// The mouse isn't in.
pub fn mouse_hole(w: i32, h: i32) -> Sprite {
    let mut p = pix(w, h);
    let c = w as f32 * 0.5;
    for y in 0..h {
        for x in 0..w {
            let (fx, fy) = (x as f32 + 0.5 - c, y as f32 + 0.5);
            let d = if fy < c { fx.span(fy - c) } else { fx.abs() };
            if d < c - 7.0 {
                p.dot(x, y, 0x1a1218);
            } else if d < c {
                p.dot(x, y, ramp(&WHITEWASH, 0.4 + (hash2(x / 4, y / 4, 2271) - 0.5) * 0.3, x, y));
            }
        }
    }
    p.done()
}

/// Upright, with a hole that one looks into.
pub fn wine(w: i32, h: i32) -> Sprite {
    let mut p = pix(w, h);
    let r: Ramp = [0x12261c, 0x1c3c28, 0x2e5c38, 0x4e8650, 0x9cc88c];
    for y in 0..h {
        let t = y as f32 / h as f32;
        let half = w as f32 * 0.5 * if t < 0.3 { 0.34 } else if t < 0.44 { 0.34 + 0.66 * ((t - 0.3) / 0.14 * PI * 0.5).sin() } else { 1.0 };
        for x in (w as f32 * 0.5 - half) as i32..(w as f32 * 0.5 + half) as i32 {
            let u = (x as f32 + 0.5 - w as f32 * 0.5) / half;
            p.dot(x, y, if t < 0.16 { ramp(&CRIMSON, 0.6 - u * 0.3, x, y) } else if (0.55..0.82).contains(&t) { ramp(&PAPER, 0.94 - u * u * 0.3, x, y) } else if (u + 0.6).abs() < 0.08 { r[4] } else { ramp(&r, 0.5 - u * 0.3, x, y) });
        }
    }
    let k = (w * 8 / 10 / font::width("1987")).max(1);
    write(&mut p, (w - font::width("1987") * k) / 2, h * 64 / 100, "1987", CRIMSON[1], k);
    p.done()
}

/// Hangs over the stove, full of dents.
pub fn pan(w: i32, h: i32, r: &Ramp) -> Sprite {
    let mut p = pix(w, h);
    let c = w as f32 * 0.5;
    p.tube(w / 2 - 6, 0, 12, h - w, &RUBBER, false).disc(c, 7.0, 3.0, 3.0, INK);
    p.shade_disc(c, h as f32 - c, c, c, |u, v, (x, y)| {
        let far = u.span(v);
        ramp(r, if far > 0.9 { 0.84 - (u + v) * 0.2 } else { 0.5 - (u + v) * 0.2 + if (far * 9.0).fract() < 0.14 { 0.1 } else { 0.0 } }, x, y)
    });
    p.done()
}
