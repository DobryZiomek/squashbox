//! Eight more backdrops: a graveyard at night, a kingdom, a jungle, a volcano, a planet from above,
//! the sea from below, a city from high up, and the wall of a very large kitchen.

use super::scenery::{alone, clouds, far, moon, stars};
use super::scenery2::{cumulus, peaks, sun, tnoise};
use crate::gfx::backdrop::*;
use crate::gfx::pix::*;
use crate::jobs::map_ranges;
use crate::math::*;
use std::f32::consts::{PI, TAU};

// ---- parts -------------------------------------------------------------------------------

/// A band of haze that is thickest in its middle.
fn haze(w: i32, h: i32, much: f32, c: u32, seed: u32) -> Strip {
    let mut s = Strip::new(w, h);
    for y in 0..h {
        for x in 0..w {
            let v = 1.0 - (y as f32 / h as f32 * 2.0 - 1.0).abs();
            if v * much * (0.4 + tnoise(x as f32 / 100.0, y as f32 / 24.0, w / 100, 99, seed)) > bayer(x, y) {
                s.set(x, y, c);
            }
        }
    }
    s
}

/// Treetops, one next to the other, and darkness below.
fn canopy(s: &mut Strip, base: f32, size: f32, n: usize, rng: &mut Rng, c: [u32; 3]) {
    for x in 0..s.w {
        for y in base as i32..s.h {
            s.set(x, y, if hash2(x / 7, 0, 2303) < 0.16 { dim(c[0], 0.86) } else { c[0] });
        }
    }
    for i in 0..n {
        let x = (i as f32 + rng.f()) / n as f32 * s.w as f32;
        let r = size * rng.range(0.6, 1.3);
        let y = base + rng.sf() * size * 0.55;
        s.disc(x, y, r, r * 0.62, |u, v, px, py| {
            let t = -v * 0.8 - u * 0.4 + (bayer(px, py) - 0.5) * 0.4 + (hash2(px / 3, py / 3, 2301) - 0.5) * 0.7;
            if t > 0.55 {
                c[2]
            } else if t > -0.05 {
                c[1]
            } else {
                c[0]
            }
        });
    }
}

/// Towers with pointed roofs, a long way off.
fn far_castle(s: &mut Strip, x: i32, foot: i32, k: f32, c: u32, roof: u32) {
    for (dx, w, h) in [(-34.0, 13.0, 40.0), (-18.0, 30.0, 26.0), (-8.0, 12.0, 64.0), (10.0, 14.0, 48.0), (24.0, 26.0, 24.0), (44.0, 11.0, 36.0)] {
        let (x0, w, h) = (x + (dx * k) as i32, (w * k) as i32, (h * k) as i32);
        for y in 0..h + 30 {
            for i in 0..w {
                s.set(x0 + i, foot - h + y, if i < w / 3 { mix(c, 0xffffff, 0.2) } else { c });
            }
        }
        if h > (30.0 * k) as i32 {
            let r = w * 3 / 2;
            for y in 0..r {
                let half = (y * (w / 2 + 2)) / r;
                s.rect(x0 + w / 2 - half, foot - h - r + y, half * 2 + 1, 1, roof);
            }
        } else {
            for i in (0..w).step_by(4) {
                s.rect(x0 + i, foot - h - 2, 2, 2, c);
            }
        }
    }
}

// ---- after dark --------------------------------------------------------------------------

/// A large moon over hills with bare trees.
pub fn haunted(horizon: f32) -> Backdrop {
    let mut rng = Rng::new(1013);
    let mut b = Backdrop::new(horizon, 620, 480, &[(0.0, 0x0a0a1c), (0.35, 0x151a3a), (0.62, 0x28345a), (0.82, 0x465676), (0.94, 0x76868e), (1.0, 0xa0a898)]);
    b.layers.push(far(Strip::new(1200, 400), 0.02, -480, |s| stars(s, 220, 260, &mut rng)));
    b.layers.push(alone(0.7, 216, 118.0, |s, c| moon(s, c, c, 74.0, [0xf2f0d8, 0xcfd0bc, 0x465680])));
    let mut c = Strip::new(1300, 210);
    clouds(&mut c, 17, &mut rng, 0x5a6a8a, 0x1a2242);
    let mut c = c.layer(0.045, -330, 0);
    c.drift = 5.0;
    b.layers.push(c);
    let col = 0x2e3c58;
    let mut m = Strip::new(1200, 200);
    let tops = m.hills(104.0, &[(2.0, 17.0, 0.6), (5.0, 8.0, 2.0), (13.0, 2.0, 0.4)], |_, _, d| if d < 2 { 0x5c6e84 } else { col });
    // A chapel, and nobody has rung its bell for years.
    let (x, y) = (330, tops[330] + 4);
    let hill = col;
    let col = 0x1e2742;
    m.rect(x, y - 24, 42, 26, col);
    for i in 0..15 {
        m.rect(x - 2 + i, y - 25 - i, 46 - i * 2, 1, if i < 2 { 0x5c6e84 } else { 0x171e36 });
    }
    m.rect(x - 13, y - 46, 14, 48, col);
    for i in 0..26 {
        m.rect(x - 6 - i * 8 / 26, y - 72 + i, i * 16 / 26 + 1, 1, 0x171e36);
    }
    m.rect(x - 6, y - 82, 1, 10, 0x171e36);
    m.rect(x - 8, y - 79, 5, 1, 0x171e36);
    for i in [8, 18, 28] {
        m.rect(x + i, y - 17, 4, 9, 0xf0c060);
    }
    m.rect(x - 8, y - 36, 4, 7, 0xf0c060);
    let col = hill;
    for _ in 0..26 {
        let x = rng.below(1200) as i32;
        m.tree(v2(x as f32, tops[x as usize] as f32 + 3.0), rng.range(9.0, 17.0), -PI * 0.5 + rng.sf() * 0.2, 2.0, &mut rng, col);
    }
    b.layers.push(m.layer(0.1, -112, col));
    let mut f = haze(1200, 80, 0.86, 0x7a8c98, 2311).layer(0.13, -52, 0);
    f.drift = 6.0;
    b.layers.push(f);
    let col = 0x141a30;
    let mut m = Strip::new(1200, 230);
    let tops = m.hills(130.0, &[(2.0, 12.0, 2.6), (7.0, 6.0, 0.4), (19.0, 1.6, 1.0)], |_, _, d| if d < 2 { 0x34425c } else { col });
    for i in 0..9 {
        let x = i * 133 + rng.below(70) as i32;
        m.tree(v2(x as f32, tops[x as usize % 1200] as f32 + 4.0), rng.range(22.0, 32.0), -PI * 0.5 + rng.sf() * 0.24, 6.0, &mut rng, col);
    }
    for _ in 0..34 {
        let (x, h) = (rng.below(1200) as i32, 7 + rng.below(8) as i32);
        let y = tops[x as usize] + 2;
        if rng.chance(0.4) {
            m.rect(x, y - h, 2, h, col);
            m.rect(x - 3, y - h + 3, 8, 2, col);
        } else {
            m.rect(x, y - h + 1, 7, h, col);
            m.rect(x + 1, y - h, 5, 1, 0x34425c);
        }
    }
    b.layers.push(m.layer(0.3, -122, col));
    let mut f = haze(1200, 70, 0.6, 0x5a6c80, 2317).layer(0.36, 10, 0);
    f.drift = -9.0;
    b.layers.push(f);
    b
}

// ---- once upon a time --------------------------------------------------------------------

/// Forests, snowy mountains, and other people's castles.
pub fn kingdom(horizon: f32) -> Backdrop {
    let mut rng = Rng::new(1103);
    let mut b = Backdrop::new(horizon, 620, 480, &[(0.0, 0x2c68b0), (0.4, 0x5ca0da), (0.74, 0xa6d4ec), (0.93, 0xe2eedc), (1.0, 0xf6eecc)]);
    let mut c = Strip::new(1500, 260);
    cumulus(&mut c, 8, &mut rng, 36.0, [0xffffff, 0xe6eef4, 0xb8cce0]);
    let mut c = c.layer(0.04, -420, 0);
    c.drift = 2.6;
    b.layers.push(c);
    let mut s = Strip::new(1300, 230);
    peaks(&mut s, 7, 190.0, 160.0, &mut rng, 0x9ab8d4, 0x7c9cc0, Some((0xf6fafc, 0xc4d8ea)));
    b.layers.push(s.layer(0.05, -186, 0x7c9cc0));
    let mut m = Strip::new(1200, 170);
    let tops = m.hills(76.0, &[(2.0, 18.0, 0.9), (5.0, 9.0, 2.2), (13.0, 2.0, 0.6)], |x, y, d| if d < 2 { 0xb0d4a8 } else if d as f32 / 100.0 > bayer(x, y) { 0x98c49c } else { 0x84b098 });
    far_castle(&mut m, 260, tops[260] + 6, 1.0, 0x9aaabc, 0x7a6a92);
    far_castle(&mut m, 900, tops[900] + 6, 0.7, 0xa0b0c0, 0x9a6a74);
    b.layers.push(m.layer(0.1, -104, 0x98c49c));
    for (depth, n, size, c, hi, top) in [(0.2, 130, 19.0, 0x4c8468u32, 0x74a878u32, -72), (0.36, 80, 36.0, 0x2e6248, 0x5a9458, -70)] {
        let mut m = Strip::new(1200, 170);
        let tops = m.hills(74.0, &[(2.0, 9.0, depth * 11.0), (5.0, 6.0, 1.3), (17.0, 1.5, 0.3)], |x, y, d| if d < 2 { mix(hi, 0xf0f0b0, 0.3) } else if d as f32 / 80.0 > bayer(x, y) { mix(c, hi, 0.5) } else { hi });
        for i in 0..n {
            // They stand in groups, with meadows in between.
            let x = (i * 1200 / n + rng.below(20)) % 1200;
            if noise2(x as f32 * 0.012, depth * 50.0, 2321) > 0.44 {
                m.pine(x as i32, tops[x] + 5, (size * rng.range(0.6, 1.2)) as i32, c, mix(c, hi, 0.7));
            }
        }
        b.layers.push(m.layer(depth, top, mix(c, hi, 0.5)));
    }
    b
}

// ---- the jungle --------------------------------------------------------------------------

/// Steam rises between the trees, and something very old looks out.
pub fn jungle(horizon: f32) -> Backdrop {
    let mut rng = Rng::new(1201);
    let mut b = Backdrop::new(horizon, 620, 480, &[(0.0, 0x2f7488), (0.4, 0x6cb09e), (0.72, 0xb8d8a2), (0.92, 0xeeeab2), (1.0, 0xfaf4cc)]);
    b.layers.push(sun(0.3, 210, 26.0, 0xfffce4, 0xf0f0b8));
    // Steep hills, as if somebody had dropped them there.
    let mut m = Strip::new(1300, 240);
    for (i, c) in [(0, 0xb0d4b0u32), (1, 0x9cc6a4)] {
        for k in 0..9 {
            let (cx, half, h) = ((k as f32 + rng.f()) * 1300.0 / 9.0, rng.range(26.0, 60.0), rng.range(60.0, 170.0) - i as f32 * 26.0);
            for x in (cx - half) as i32..(cx + half) as i32 {
                let u = (x as f32 - cx) / half;
                let top = 236.0 - h * (1.0 - u.abs().powf(3.4)) + (hash2(x / 3, k, 2331) - 0.5) * 5.0;
                for y in top as i32..240 {
                    m.set(x, y, if (y as f32) < top + 3.0 || u < -0.5 && bayer(x, y) < 0.5 { mix(c, 0xf4f4cc, 0.4) } else { c });
                }
            }
        }
    }
    b.layers.push(m.layer(0.05, -230, 0x9cc6a4));
    b.layers.push(haze(1200, 90, 0.9, 0xd8e8b8, 2333).layer(0.06, -60, 0));
    // The tops of two temples.
    let mut m = Strip::new(1300, 200);
    for (cx, n) in [(330, 7), (980, 5)] {
        for k in 0..n {
            let (half, y) = (14 + k * 15, 172 - n * 17 + k * 17);
            for x in cx - half..cx + half {
                for j in 0..17 {
                    m.set(x, y + j, if j < 2 { 0xb4c49c } else if x > cx + half / 3 { 0x6c9080 } else if (x - cx).abs() < 7 && j % 3 == 0 { 0x5c8074 } else { 0x86a88c });
                }
            }
        }
        m.rect(cx - 10, 172 - n * 17 - 14, 20, 14, 0x86a88c);
        m.rect(cx - 4, 172 - n * 17 - 10, 8, 10, 0x3c6058);
    }
    canopy(&mut m, 172.0, 20.0, 90, &mut rng, [0x64987c, 0x78ac84, 0x98c490]);
    b.layers.push(m.layer(0.1, -164, 0x64987c));
    b.layers.push(haze(1200, 70, 0.7, 0xb8d8a8, 2337).layer(0.13, -34, 0));
    for (depth, size, n, c, top) in [(0.2, 30.0, 64, [0x2f6e58u32, 0x3f8860, 0x68ac68], -88), (0.36, 46.0, 40, [0x1c4a40, 0x286448, 0x4a8a50], -84)] {
        let mut m = Strip::new(1200, 220);
        canopy(&mut m, 84.0, size, n, &mut rng, c);
        for _ in 0..n / 3 {
            // Palms look over the others.
            let (x, y) = (rng.f() * 1200.0, 84.0 - size * rng.range(0.6, 1.1));
            m.line(v2(x + rng.sf() * 8.0, 100.0), v2(x, y), 2, c[0]);
            for i in 0..7 {
                let a = PI * (1.08 + 0.14 * i as f32);
                let d = V2::from_ang(a) * size * 0.55;
                m.line(v2(x, y), v2(x, y) + d, 2, c[1]);
                m.line(v2(x, y) + d, v2(x, y) + d * 1.3 + v2(0.0, size * 0.3), 2, c[1]);
            }
        }
        b.layers.push(m.layer(depth, top, c[0]));
    }
    b
}

// ---- fire --------------------------------------------------------------------------------

/// This one isn't the only one around here.
pub fn volcano(horizon: f32) -> Backdrop {
    let mut rng = Rng::new(1301);
    let mut b = Backdrop::new(horizon, 620, 470, &[(0.0, 0x140a16), (0.35, 0x321420), (0.6, 0x6a2422), (0.8, 0xb04826), (0.94, 0xe4863c), (1.0, 0xf6b862)]);
    b.layers.push(far(Strip::new(1500, 460), 0.05, -360, |s| {
        for (cx, h, wide) in [(420.0, 230.0, 250.0), (1120.0, 150.0, 190.0)] {
            // Smoke that leans with the wind.
            for i in 0..60 {
                let t = i as f32 / 60.0;
                let r = 12.0 + t * h * 0.36;
                let (x, y) = (cx + t * t * h * 1.0 + rng.sf() * r * 0.5, 400.0 - h - t * h * 0.86 + rng.sf() * r * 0.4);
                let c = mix(0x7a2c20, 0x241420, t.powf(0.6));
                s.disc(x, y, r, r * 0.8, |u, v, px, py| if u.span(v) > 0.7 + bayer(px, py) * 0.3 { 0 } else if u * 0.5 - v > 0.4 - t * 0.4 { mix(c, 0xe0683a, 0.34 * (1.0 - t)) } else { c });
            }
            for x in (cx - wide * 1.4) as i32..(cx + wide * 1.4) as i32 {
                let u = ((x as f32 - cx) / wide).abs();
                // The foot runs out into the plain.
                let foot = clamp01((u - 0.5) / 0.9).powf(1.4) * 60.0;
                let top = 400.0 + foot - h * (1.0 - u).max(0.0).powf(1.5) * if u < 0.07 { 0.94 } else { 1.0 } + (hash2(x / 4, 0, 2341) - 0.5) * 4.0;
                let top = top.max(400.0 - h * 0.9);
                for y in top as i32..460 {
                    // Streams that find their way down.
                    let d = y as f32 - top;
                    let run = (x as f32 - cx) / (12.0 + (y as f32 - 400.0 + h) * 0.5);
                    let hot = [-0.62f32, -0.1, 0.44].iter().any(|k| (run - k + (y as f32 * 0.06).sin() * 0.05).abs() < 0.05) && (y as f32) < 400.0 - h * 0.2;
                    s.set(x, y, if hot { if bayer(x, y) < 0.4 { 0xffc050 } else { 0xf06a26 } } else if d < 2.0 && u < 0.1 { 0xffb048 } else if x as f32 > cx { 0x3a1a26 } else { 0x54242a });
                }
            }
        }
    }));
    let mut c = Strip::new(1300, 220);
    clouds(&mut c, 22, &mut rng, 0x74382e, 0x28141c);
    let mut c = c.layer(0.045, -430, 0);
    c.drift = 6.0;
    b.layers.push(c);
    for (depth, n, high, col, dark, top) in [(0.14, 9, 90.0, 0x4a2028u32, 0x32161f, -120), (0.3, 8, 120.0, 0x2c1620, 0x1c0e18, -126)] {
        let mut s = Strip::new(1200, 230);
        peaks(&mut s, n, 160.0, high, &mut rng, col, dark, None);
        // Pools of light between the rocks.
        for _ in 0..12 {
            let (x, y) = (rng.f() * 1200.0, rng.range(166.0, 200.0));
            s.disc(x, y, rng.range(16.0, 60.0), rng.range(2.0, 5.0), |u, v, px, py| if 1.0 - u.span(v) > bayer(px, py) * 0.7 { 0xffa03c } else { 0xd4501f });
        }
        b.layers.push(s.layer(depth, top, dark));
    }
    b.layers.push(haze(1200, 80, 0.5, 0x8a3424, 2347).layer(0.2, -40, 0));
    b
}

// ---- all the way up ----------------------------------------------------------------------

/// Home, from four hundred kilometres above.
pub fn orbit(horizon: f32) -> Backdrop {
    let mut rng = Rng::new(1409);
    let mut b = Backdrop::new(horizon, 500, 400, &[(0.0, 0x020208), (0.7, 0x05060f), (1.0, 0x080a18)]);
    b.layers.push(far(Strip::new(1400, 1100), 0.01, -720, |s| {
        // Our own galaxy from the inside.
        for _ in 0..26000 {
            let x = rng.f() * 1400.0;
            let y = 380.0 + (x / 1400.0 * TAU).sin() * 130.0 + (rng.sf() + rng.sf() + rng.sf()) * 62.0;
            s.set(x as i32, y as i32, [0x0e1022, 0x15162c, 0x1c1a36, 0x241e3c][rng.below(4)]);
        }
        for _ in 0..1300 {
            let (x, y) = (rng.below(1400) as i32, rng.below(1100) as i32);
            let c = [0x5a5e80, 0x8f94b8, 0xc9cfe8, 0xffe8c2, 0xa8c8ff][rng.below(5)];
            s.set(x, y, c);
            if rng.chance(0.06) {
                for d in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    s.set(x + d.0, y + d.1, dim(c, 0.5));
                }
            }
        }
    }));
    b.layers.push(alone(0.2, 226, 96.0, |s, c| {
        s.disc(c, c, 92.0, 92.0, |u, v, px, py| {
            let ray = ((v.atan2(u) * 6.0).cos().abs()).powf(6.0) * 0.4;
            if (1.0 - u.span(v)).powf(1.7) * (0.6 + ray) > bayer(px, py) { 0xfff0c4 } else { 0 }
        });
        s.disc(c, c, 25.0, 25.0, |_, _, _, _| 0xfffdf0);
    }));
    let (w, h, r) = (2600, 900, 1500.0f32);
    let ground = map_ranges((w * h) as usize, w as usize * 8, |some| {
        let mut row = Vec::with_capacity(some.len());
        for i in some {
            let (x, y) = (i as i32 % w, i as i32 / w);
            // In the middle of the view, wherever one is.
            let far = (x - 92 + w / 2).rem_euclid(w) - w / 2;
            let q = v2(far as f32 + 0.5, y as f32 + 0.5 - 60.0 - r);
            let d = q.len();
            // Day on the left, night on the right.
            let day = clamp01(0.62 - q.x / 700.0);
            if d > r {
                let t = (d - r) / 40.0;
                row.push(if t < 1.0 && (1.0 - t).powi(2) * (0.3 + day * 0.8) > bayer(x, y) { mix(0xb4ecff, 0x2a62c0, t.powf(0.5)) } else { 0 });
                continue;
            }
            let deep = r - d;
            // Everything gets flat towards the edge.
            let v = deep.sqrt() * 0.52;
            let u = q.x / (46.0 + deep * 0.34);
            let land = fbm(u * 0.62 + 7.0, v * 0.5, 3, 2351);
            let cloud = fbm(u * 0.9 + 30.0, v * 1.1, 3, 2357);
            let grain = (bayer(x, y) - 0.5) * 0.05;
            let mut c = if land + grain > 0.55 {
                if land > 0.64 { 0xb09a68 } else { 0x5a9a56 }
            } else if land + grain > 0.52 {
                0x4ab0bc
            } else if land + grain > 0.42 {
                0x2a72c0
            } else {
                0x1c54a0
            };
            if cloud + grain > 0.58 {
                c = if cloud > 0.63 { 0xffffff } else { 0xc8dcf0 };
            }
            c = mix(c, 0x9ad4ff, (1.0 - deep / 60.0).max(0.0) * 0.6);
            let dark = 1.0 - day;
            if dark > 0.3 + (bayer(x, y) - 0.5) * 0.24 {
                c = mix(c, 0x060a1c, clamp01((dark - 0.2) * 1.3).min(0.92));
                // People down there have left the light on.
                if dark > 0.55 && land > 0.55 && cloud < 0.6 && hash2(x / 2, y / 2, 2361) > 0.93 {
                    c = 0xffc870;
                }
            }
            row.push(c);
        }
        row
    });
    b.layers.push(Strip { w, h, px: ground.concat() }.layer(0.03, 26, 0x081430));
    b
}

// ---- all the way down --------------------------------------------------------------------

/// Fair weather above the water, and what one sees below it.
pub fn reef(horizon: f32) -> Backdrop {
    let mut rng = Rng::new(1511);
    let mut b = Backdrop::new(horizon, 600, 480, &[(0.0, 0x2e7ec4), (0.5, 0x7ac0e4), (0.9, 0xd0ecec), (1.0, 0xf0f4e0)]);
    let mut c = Strip::new(1500, 240);
    cumulus(&mut c, 9, &mut rng, 30.0, [0xffffff, 0xe8f2f4, 0xb8d4e2]);
    let mut c = c.layer(0.035, -330, 0);
    c.drift = 3.0;
    b.layers.push(c);
    let tones = [0x8ae4e0, 0x44b4cc, 0x2482b0, 0x17568c, 0x0e3462, 0x081c40, 0x050f28];
    // The water begins where it really begins, so its layer goes up and down with the world.
    let (w, h) = (900, 2100);
    let mut s = Strip::new(w, h);
    for y in 0..h {
        for x in 0..w {
            let t = y as f32 / h as f32;
            // Light comes down in shafts, and not very far.
            let shaft = tnoise((x as f32 + y as f32 * 0.35) / 50.0, 0.5, w / 50, 1, 2371);
            let shine = ((shaft - 0.62) * 4.0).clamp(0.0, 1.0) * (1.0 - t * 1.6).max(0.0) * 1.1;
            let k = ((t * 6.0 - shine + (bayer(x, y) - 0.5) * 0.5) * 2.0).round().clamp(0.0, 12.0) as usize;
            s.set(x, y, if y < 2 { 0xe8fcf4 } else { mix(tones[k / 2], tones[(k + 1) / 2], 0.5) });
        }
    }
    let mut l = s.layer(0.3, 0, tones[6]);
    l.rise = Some(1.0);
    b.layers.push(l);
    // Other reefs, blue with distance.
    for (depth, c, hi) in [(0.42f32, 0x16508a, 0x2468a4), (0.6, 0x103a6c, 0x1c5488)] {
        let mut m = Strip::new(1200, 360);
        let tops = m.hills(150.0, &[(2.0, 34.0, depth * 13.0), (3.0, 22.0, 0.7), (7.0, 9.0, 2.0), (17.0, 3.0, 1.0)], |x, y, d| if d < 4 && bayer(x, y) < 0.7 { hi } else { c });
        for _ in 0..70 {
            let x = rng.below(1200) as i32;
            let (y, k) = (tops[x as usize] as f32 + 4.0, rng.range(0.6, 1.4) * (0.6 + depth));
            match rng.below(3) {
                0 => {
                    for i in 0..5 {
                        let a = -PI * 0.5 + (i as f32 - 2.0) * 0.4;
                        m.line(v2(x as f32, y), v2(x as f32, y) + V2::from_ang(a) * 26.0 * k, 3, c);
                    }
                }
                1 => m.disc(x as f32, y, 20.0 * k, 15.0 * k, |_, v, px, py| if v < -0.7 && bayer(px, py) < 0.6 { hi } else { c }),
                _ => {
                    for i in 0..(70.0 * k) as i32 {
                        let q = x as f32 + (i as f32 * 0.09 + x as f32).sin() * 5.0;
                        m.rect(q as i32, y as i32 - i, if i % 9 < 5 { 4 } else { 2 }, 1, c);
                    }
                }
            }
        }
        b.layers.push(m.layer(depth, (1400.0 * depth) as i32 - 96, c));
    }
    b
}

// ---- from up here ------------------------------------------------------------------------

/// The whole city, with its feet in the haze.
pub fn skyline(horizon: f32) -> Backdrop {
    let mut rng = Rng::new(1601);
    // One gets very high here, so there is more sky than elsewhere.
    let mut b = Backdrop::new(horizon, 1040, 900, &[(0.0, 0x16407e), (0.34, 0x2f6cb4), (0.62, 0x72a8dc), (0.8, 0xb8cfe4), (0.9, 0xf2d6c4), (1.0, 0xfde8c6)]);
    b.layers.push(sun(0.74, 196, 25.0, 0xfffbe6, 0xfde4b8));
    for (depth, top, size, n) in [(0.05, -560, 40.0, 8), (0.09, -340, 26.0, 11)] {
        let mut c = Strip::new(1500, 280);
        cumulus(&mut c, n, &mut rng, size, [0xffffff, 0xf0ecec, 0xc4cfe2]);
        let mut c = c.layer(depth, top, 0);
        c.drift = 40.0 * depth;
        b.layers.push(c);
    }
    for (depth, c, wide, tall, top) in [(0.06, 0xb4bcd4u32, 24.0, 210.0, -230), (0.1, 0x8c9cc0, 34.0, 250.0, -240), (0.17, 0x6478a4, 52.0, 260.0, -236), (0.3, 0x54648c, 66.0, 150.0, -140)] {
        let mut s = Strip::new(1300, 420);
        let mut x = 0;
        while x < 1300 {
            let w = ((wide * rng.range(0.7, 1.5)) as i32).min(1300 - x);
            let h = (tall * (0.24 + 0.76 * rng.f().powf(1.8))) as i32 + 24;
            let (y0, col) = (270 - h, mix(c, 0xe8d8d0, rng.f() * 0.24));
            let step = 4 + rng.below(3) as i32;
            for y in y0..270 {
                for i in 0..w {
                    // Sunlit on one side, rows of glass everywhere.
                    let side = if i > w * 2 / 3 { mix(col, 0xfff0d4, 0.4) } else { col };
                    let glass = (y - y0) % step == 2 && i % 4 != 0 && y > y0 + 3 && i > 1 && i < w - 2;
                    s.set(x + i, y, if y == y0 { mix(col, 0xffffff, 0.5) } else if glass { if hash2(x + i / 4, y, 2381) > 0.93 { 0xfff0c0 } else { dim(side, 0.84) } } else { side });
                }
            }
            if h > tall as i32 * 6 / 10 && w > 14 {
                s.rect(x + w / 3, y0 - 9, w / 3, 9, col);
                s.rect(x + w / 2, y0 - 28, 1, 20, col);
            }
            x += w + if rng.chance(0.24) { rng.below(12) as i32 } else { 0 };
        }
        // The streets lie in the haze.
        for y in 200..420 {
            for x in 0..1300 {
                if (y as f32 - 200.0) / 80.0 > bayer(x, y) {
                    s.set(x, y, mix(c, 0xf2dccc, 0.6));
                }
            }
        }
        b.layers.push(s.layer(depth, top, mix(c, 0xf2dccc, 0.6)));
    }
    b
}

// ---- at home -----------------------------------------------------------------------------

/// Wallpaper, seen by somebody who is very small.
pub fn kitchen(horizon: f32) -> Backdrop {
    let mut b = Backdrop::new(horizon, 8, 4, &[(0.0, 0xd8c49c), (1.0, 0xd8c49c)]);
    let (w, h) = (576, 384);
    let mut s = Strip::new(w, h);
    let paper: [u32; 5] = [0xa8906c, 0xc4ac84, 0xdcc69e, 0xeedcb8, 0xfaf0d4];
    for y in 0..h {
        for x in 0..w {
            let stripe = x.rem_euclid(96) < 48;
            let t = if stripe { 0.7 } else { 0.56 } + (tnoise(x as f32 / 24.0, y as f32 / 24.0, 24, 16, 2391) - 0.5) * 0.12 - if x.rem_euclid(48) < 2 { 0.16 } else { 0.0 };
            s.set(x, y, ramp(&paper, t, x, y));
        }
    }
    for i in 0..6 {
        for k in 0..4 {
            let (x, y) = ((i * 96 + 24 + (k % 2) * 48) as f32, (k * 96 + 48) as f32);
            if k % 2 == 0 {
                s.disc(x, y, 14.0, 11.0, |u, v, px, py| ramp(&[0xb0683c, 0xcc8850, 0xe0a468, 0xecba84, 0xf6d0a0], 0.7 - (u + v) * 0.24 - if (u * 3.0).fract().abs() < 0.12 { 0.2 } else { 0.0 }, px, py));
                s.rect(x as i32 - 1, y as i32 - 16, 3, 6, 0x9aa470);
            } else {
                for (dx, dy, a) in [(-7.0, 2.0, 0.6f32), (7.0, 2.0, -0.6), (0.0, -7.0, 1.57)] {
                    s.disc(x + dx, y + dy, 7.0, 7.0, |u, v, _, _| {
                        let (c, d) = (a.cos(), a.sin());
                        if (u * c + v * d).abs() < 0.36 { 0xa8b47c } else { 0 }
                    });
                }
            }
        }
    }
    // Things hang on it, so it stays with them.
    let mut l = s.layer(1.0, 0, 0);
    l.wall = true;
    b.layers.push(l);
    b
}
