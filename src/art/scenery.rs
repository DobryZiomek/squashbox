//! Painted backdrops, one per map.

use crate::gfx::backdrop::*;
use crate::gfx::pix::*;
use crate::math::*;

pub(super) fn stars(strip: &mut Strip, n: usize, rows: i32, rng: &mut Rng) {
    for _ in 0..n {
        let (x, y) = (rng.below(strip.w as usize) as i32, (rng.f().powf(1.6) * rows as f32) as i32);
        let c = [0x8f86b8, 0xc9c2e0, 0xffe8c2, 0x7a74a8][rng.below(4)];
        strip.set(x, y, c);
        if rng.chance(0.05) {
            for d in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                strip.set(x + d.0, y + d.1, dim(c, 0.55));
            }
        }
    }
}

/// Long flat clouds: overlapping dithered lenses.
pub(super) fn clouds(strip: &mut Strip, n: usize, rng: &mut Rng, light: u32, dark: u32) {
    for _ in 0..n {
        let (cx, cy) = (rng.f() * strip.w as f32, rng.range(12.0, strip.h as f32 - 14.0));
        for _ in 0..7 {
            let (ox, oy) = (rng.sf() * 46.0, rng.sf() * 4.0);
            let (rx, ry) = (rng.range(16.0, 44.0), rng.range(2.0, 5.5));
            strip.disc(cx + ox, cy + oy, rx, ry, |u, v, x, y| {
                let edge = 1.0 - (u * u + v * v);
                if edge * 1.6 < bayer(x, y) {
                    0
                } else if v < 0.0 {
                    light
                } else {
                    dark
                }
            });
        }
    }
}

pub(super) fn moon(strip: &mut Strip, x: f32, y: f32, r: f32, tones: [u32; 3]) {
    let craters = [(-0.35, -0.2, 0.22), (0.3, 0.25, 0.3), (0.1, -0.5, 0.14), (-0.2, 0.5, 0.17), (0.55, -0.25, 0.12)];
    strip.disc(x, y, r * 1.55, r * 1.55, |u, v, px, py| {
        let d = (u * u + v * v).sqrt();
        if (1.0 - d) * 0.42 > bayer(px, py) {
            tones[2]
        } else {
            0
        }
    });
    strip.disc(x, y, r, r, |u, v, px, py| {
        for (cx, cy, cr) in craters {
            let d = ((u - cx) as f32).span(v - cy);
            if d < cr {
                return if d > cr * 0.75 && v < cy { mix(tones[0], tones[1], 0.4) } else { tones[1] };
            }
        }
        if u + v * 0.6 > 0.62 + bayer(px, py) * 0.2 {
            tones[1]
        } else {
            tones[0]
        }
    });
}

pub(super) fn far(mut s: Strip, depth: f32, top: i32, paint: impl FnOnce(&mut Strip)) -> Layer {
    paint(&mut s);
    s.layer(depth, top, 0)
}

/// The sun or the moon: how far across the sky, how high above the horizon, and room around it.
pub(super) fn alone(across: f32, up: i32, r: f32, paint: impl FnOnce(&mut Strip, f32)) -> Layer {
    let n = (r * 2.0) as i32 + 4;
    let mut s = Strip::new(n, n);
    paint(&mut s, n as f32 * 0.5);
    let mut l = s.layer(0.02, -up - n / 2, 0);
    l.once = Some(across);
    l
}

/// Harvest dusk: hills, a barn, a windmill, rows of pumpkins.
pub fn patch(horizon: f32) -> Backdrop {
    let mut rng = Rng::new(11);
    let mut b = Backdrop::new(
        horizon,
        620,
        500,
        &[(0.0, 0x17152e), (0.3, 0x2a1f48), (0.52, 0x593761), (0.68, 0x9b4f66), (0.8, 0xd9774f), (0.9, 0xf3a95d), (1.0, 0xfad487)],
    );
    b.layers.push(far(Strip::new(1100, 380), 0.02, -470, |s| stars(s, 260, 250, &mut rng)));
    b.layers.push(alone(0.62, 262, 64.0, |s, c| moon(s, c, c, 40.0, [0xffedc4, 0xf3c98a, 0xa0596e])));
    let mut c = Strip::new(1300, 190);
    clouds(&mut c, 13, &mut rng, 0xe58a66, 0x8d4a68);
    let mut c = c.layer(0.045, -260, 0);
    c.drift = 1.6;
    b.layers.push(c);

    let mut m = Strip::new(1024, 130);
    m.hills(52.0, &[(2.0, 15.0, 0.4), (5.0, 9.0, 1.9), (11.0, 5.0, 0.2), (23.0, 2.0, 3.0)], |x, y, d| {
        if d < 3 && bayer(x, y) < 0.5 {
            0xb8617a
        } else if d as f32 / 78.0 > bayer(x, y) {
            0x8c4c6c
        } else {
            0x74416a
        }
    });
    b.layers.push(m.layer(0.09, -112, 0x8c4c6c));

    let mut m = Strip::new(1280, 150);
    let top = m.hills(64.0, &[(1.0, 14.0, 2.0), (3.0, 11.0, 0.6), (7.0, 4.0, 1.4)], |x, y, d| {
        // Ploughed stripes that follow the ground.
        let row = ((d as f32 + (x as f32 * 0.05).sin() * 2.0) * 0.17).sin();
        if d < 2 {
            0x7a4567
        } else if row > 0.55 && bayer(x, y) < 0.6 {
            0x5e3759
        } else {
            0x4d2f52
        }
    });
    let foot = |x: i32| top[(x.rem_euclid(1280)) as usize];
    for i in 0..46 {
        let x = (i * 28 + rng.below(20) as i32) % 1280;
        let r = rng.range(3.0, 7.0);
        m.disc(x as f32, foot(x) as f32 - r * 0.6, r, r * 1.1, |_, v, _, _| if v < -0.3 { 0x5e3759 } else { 0x45294c });
    }
    let (x, y) = (330, foot(330));
    barn(&mut m, x, y + 2);
    windmill(&mut m, 860, foot(860) + 2);
    b.layers.push(m.layer(0.2, -98, 0x4d2f52));

    let mut m = Strip::new(1500, 190);
    let top = m.hills(118.0, &[(1.0, 8.0, 0.9), (4.0, 6.0, 2.2), (9.0, 3.0, 0.1)], |x, y, d| {
        if d < 3 {
            0x4a3350
        } else if noise2(x as f32 * 0.08, y as f32 * 0.3, 7) > 0.62 {
            0x34233f
        } else {
            0x2c1e37
        }
    });
    let foot = |x: i32| top[(x.rem_euclid(1500)) as usize] as f32;
    for x in [140, 520, 905, 1290] {
        m.tree(v2(x as f32, foot(x) + 3.0), rng.range(20.0, 28.0), -1.57 + rng.sf() * 0.2, 5.0, &mut rng, 0x2c1e37);
    }
    for x in (0..1500).step_by(18) {
        if (260..480).contains(&x) || (1000..1220).contains(&x) {
            let y = foot(x) as i32;
            m.rect(x, y - 13, 3, 15, 0x3a2844);
            m.line(v2(x as f32, foot(x) - 10.0), v2(x as f32 + 18.0, foot(x + 18) - 10.0), 1, 0x3a2844);
            m.line(v2(x as f32, foot(x) - 5.0), v2(x as f32 + 18.0, foot(x + 18) - 5.0), 1, 0x3a2844);
        }
    }
    for i in 0..58 {
        let x = i * 26 + rng.below(18) as i32;
        let r = rng.range(3.0, 6.5);
        let y = foot(x) + rng.range(2.0, 40.0);
        let lit_face = rng.chance(0.16) && r > 4.4;
        m.disc(x as f32, y, r * 1.2, r, |u, v, _, _| {
            if lit_face && v > -0.35 && v < 0.0 && (u.abs() - 0.38).abs() < 0.16 || lit_face && v > 0.3 && v < 0.55 && u.abs() < 0.5 {
                lit(0xffb545, 255)
            } else if (u * 3.4).sin().abs() < 0.32 {
                0x5f2f35
            } else if v < -0.35 {
                0xa8553a
            } else {
                0x7d3f38
            }
        });
        m.rect(x, (y - r) as i32 - 2, 1, 3, 0x4a4a3a);
    }
    b.layers.push(m.layer(0.42, -86, 0x2c1e37));
    b
}

fn barn(m: &mut Strip, x: i32, foot: i32) {
    let (wall, roof, trim) = (0x5a2c40, 0x3a2242, 0x7d4256);
    m.rect(x - 26, foot - 30, 52, 32, wall);
    for i in 0..13 {
        let half = 30 - (i as f32 * if i < 6 { 1.4 } else { 3.2 }) as i32 + if i >= 6 { 11 } else { 0 };
        m.rect(x - half, foot - 31 - i, half * 2, 1, roof);
    }
    for i in (-24..26).step_by(6) {
        m.rect(x + i, foot - 30, 1, 32, 0x4d2439);
    }
    m.rect(x - 8, foot - 18, 16, 20, 0x351c33);
    m.line(v2(x as f32 - 8.0, foot as f32 - 18.0), v2(x as f32 + 7.0, foot as f32 + 1.0), 1, trim);
    m.line(v2(x as f32 + 7.0, foot as f32 - 18.0), v2(x as f32 - 8.0, foot as f32 + 1.0), 1, trim);
    m.rect(x - 3, foot - 37, 6, 5, lit(0xffc65a, 255));
    m.rect(x + 14, foot - 22, 5, 5, lit(0xf3a040, 255));
}

fn windmill(m: &mut Strip, x: i32, foot: i32) {
    let c = 0x42284b;
    for y in 0..46 {
        let half = 3 + y / 9;
        m.rect(x - half, foot - 46 + y, half * 2, 1, if y % 9 == 0 { 0x573460 } else { c });
    }
    m.disc(x as f32, foot as f32 - 47.0, 5.0, 5.0, |_, _, _, _| c);
    for k in 0..4 {
        let a = 0.5 + k as f32 * 1.5708;
        let hub = v2(x as f32, foot as f32 - 47.0);
        let tip = hub + V2::from_ang(a) * 27.0;
        m.line(hub, tip, 1, 0x6b4070);
        let side = V2::from_ang(a + 1.5708) * 5.0;
        for t in 3..9 {
            let p = hub + (tip - hub) * (t as f32 / 9.0);
            m.line(p, p + side, 1, 0x573460);
        }
    }
    m.rect(x - 1, foot - 24, 3, 4, lit(0xffb545, 255));
}

/// Under the farmhouse: old brick, arches, shelves of jars.
pub fn cellar(horizon: f32) -> Backdrop {
    let mut rng = Rng::new(23);
    let mut b = Backdrop::new(horizon, 8, 4, &[(0.0, 0x1b1420), (1.0, 0x1b1420)]);
    let (w, h) = (640, 320);
    let mut s = Strip::new(w, h);
    for y in 0..h {
        for x in 0..w {
            let row = y / 10;
            let bx = x + if row & 1 == 0 { 0 } else { 10 };
            let (cx, cy) = (bx.rem_euclid(20), y % 10);
            let v = hash2(bx.div_euclid(20) % 32, row, 3);
            let c = if cx == 0 || cy == 0 {
                0x2b2230
            } else {
                let t = 0.12 + v * 0.3 + noise2(x as f32 * 0.03, y as f32 * 0.04, 5) * 0.16;
                mix(ramp(&pal::BRICK, t, x, y), 0x3a2c40, 0.45)
            };
            s.set(x, y, c);
        }
    }
    // Two bricked-up arches and a run of shelving per repeat.
    for ax in [110.0f32, 430.0] {
        for y in 60..230 {
            for x in (ax as i32 - 66)..(ax as i32 + 66) {
                let dx = (x as f32 - ax) / 60.0;
                let dy = ((130.0 - y as f32) / 66.0).max(0.0);
                let d = dx.span(dy);
                if d < 0.92 {
                    let k = s.get(x, y);
                    s.set(x, y, dim(k, 0.42));
                } else if d < 1.04 {
                    let seg = if y < 130 { ((dy.atan2(dx)) * 7.0) as i32 } else { y / 12 };
                    s.set(x, y, if seg & 1 == 0 { 0x6b5a63 } else { 0x594a56 });
                }
            }
        }
    }
    for (sy, x0) in [(120, 210), (160, 210), (200, 210), (140, 540), (180, 540)] {
        let len = if x0 == 210 { 110 } else { 90 };
        s.rect(x0, sy, len, 4, 0x5a3c33);
        s.rect(x0, sy + 4, len, 1, 0x2a1b22);
        let mut x = x0 + 4;
        while x < x0 + len - 8 {
            let (jw, jh) = (5 + rng.below(4) as i32, 7 + rng.below(8) as i32);
            let c = [0xb0683a, 0x6d8a4a, 0xa84a4a, 0x8a7ab0, 0xc59a4e][rng.below(5)];
            if rng.chance(0.8) {
                s.rect(x, sy - jh, jw, jh, mix(c, 0x3a2c40, 0.35));
                s.rect(x, sy - jh, 1, jh, mix(c, 0xffffff, 0.18));
                s.rect(x, sy - jh - 2, jw, 2, 0x7a7484);
            }
            x += jw + 2 + rng.below(4) as i32;
        }
    }
    let mut l = s.layer(0.92, -250, 0);
    l.wall = true;
    b.layers.push(l);
    b
}

/// An abandoned stone pit under a cold morning sky.
pub fn quarry(horizon: f32) -> Backdrop {
    let mut rng = Rng::new(37);
    let mut b = Backdrop::new(
        horizon,
        560,
        420,
        &[(0.0, 0x2b4a63), (0.35, 0x4d7c8c), (0.65, 0x86b0ab), (0.85, 0xc3d4b8), (1.0, 0xe9e2c0)],
    );
    let mut c = Strip::new(1400, 220);
    clouds(&mut c, 18, &mut rng, 0xdfe6d2, 0x9dbdb6);
    let mut c = c.layer(0.05, -330, 0);
    c.drift = 3.0;
    b.layers.push(c);
    for (depth, base, col, hi, top, seed) in [(0.12, 70.0, 0x8faea8u32, 0xaec6b8, -120, 3u32), (0.26, 86.0, 0x64838a, 0x7f9d9c, -104, 5), (0.46, 104.0, 0x41596a, 0x587582, -92, 9)] {
        let mut m = Strip::new(1200, 210);
        // Stepped cliffs: quantise the ridge into terraces.
        let tops: Vec<i32> = (0..1200)
            .map(|x| {
                let t = x as f32 / 1200.0 * std::f32::consts::TAU;
                let r = (t * 3.0 + seed as f32).sin() * 26.0 + (t * 7.0 + seed as f32 * 2.0).sin() * 14.0;
                (base + (r / 15.0).round() * 15.0 + hash2(x / 5, 0, seed) * 3.0) as i32
            })
            .collect();
        for x in 0..1200 {
            for y in tops[x as usize].max(0)..210 {
                let d = y - tops[x as usize];
                let band = (y / 15 + seed as i32) % 3;
                let k = if d < 2 { hi } else if band == 0 && bayer(x, y) < 0.4 { mix(col, 0x2c3b4c, 0.25) } else { col };
                m.set(x, y, k);
            }
        }
        if depth > 0.2 {
            let x = if depth > 0.4 { 300 } else { 820 };
            crane(&mut m, x, tops[x as usize] + 1, mix(col, 0x20283a, 0.45));
        }
        for _ in 0..14 {
            let x = rng.below(1200) as i32;
            let h = rng.range(8.0, 16.0) as i32 + (depth * 20.0) as i32;
            m.pine(x, tops[x as usize] + 1, h, mix(col, 0x1e3a34, 0.6), mix(col, 0x3c6350, 0.5));
        }
        b.layers.push(m.layer(depth, top, col));
    }
    b
}

fn crane(m: &mut Strip, x: i32, foot: i32, c: u32) {
    let (fx, fy) = (x as f32, foot as f32);
    m.rect(x - 2, foot - 58, 4, 58, c);
    for i in 0..9 {
        let y = fy - 4.0 - i as f32 * 6.0;
        m.line(v2(fx - 4.0, y), v2(fx + 4.0, y - 6.0), 1, c);
    }
    m.line(v2(fx - 20.0, fy - 54.0), v2(fx + 54.0, fy - 60.0), 2, c);
    m.line(v2(fx, fy - 70.0), v2(fx + 52.0, fy - 60.0), 1, c);
    m.line(v2(fx, fy - 70.0), v2(fx - 19.0, fy - 54.0), 1, c);
    m.line(v2(fx, fy - 70.0), v2(fx, fy - 56.0), 2, c);
    m.line(v2(fx + 42.0, fy - 59.0), v2(fx + 42.0, fy - 34.0), 1, c);
    m.rect(x + 40, foot - 34, 5, 4, c);
    m.rect(x - 22, foot - 54, 8, 7, c);
}

/// A mill pond on a misty green morning.
pub fn pond(horizon: f32) -> Backdrop {
    let mut rng = Rng::new(51);
    let mut b = Backdrop::new(
        horizon,
        560,
        430,
        &[(0.0, 0x3b4a86), (0.35, 0x6f7fb0), (0.6, 0xa9a5c4), (0.8, 0xe3bfbf), (1.0, 0xfae3c0)],
    );
    b.layers.push(alone(0.3, 180, 62.0, |s, c| {
        s.disc(c, c, 60.0, 60.0, |u, v, x, y| if (1.0 - u.span(v)) * 0.5 > bayer(x, y) { 0xf6d3b8 } else { 0 });
        s.disc(c, c, 24.0, 24.0, |_, _, _, _| 0xfff3d2);
    }));
    let mut c = Strip::new(1300, 190);
    clouds(&mut c, 14, &mut rng, 0xfbe6d4, 0xc3aec6);
    let mut c = c.layer(0.045, -290, 0);
    c.drift = 2.2;
    b.layers.push(c);
    for (i, (depth, col, hi, n, size)) in
        [(0.1, 0xa49fbd, 0xb7b0c8, 0, 0.0), (0.22, 0x7f93a8, 0x93a6b2, 60, 16.0), (0.36, 0x527a7c, 0x6b9488, 54, 28.0), (0.55, 0x2f5556, 0x457263, 40, 46.0)].into_iter().enumerate()
    {
        let mut m = Strip::new(1200, 170);
        let k = i as f32;
        let tops = m.hills(80.0 + k * 9.0, &[(1.0 + k, 12.0 - k * 2.0, k), (3.0 + k, 7.0 - k, 1.0 + k * 2.0), (13.0, 1.5, k)], |x, y, d| {
            // Mist pools at the foot of every ridge.
            let fog = clamp01((d as f32 - 18.0) / 60.0) * 0.7;
            let c = if d < 2 { hi } else { col };
            if fog > bayer(x, y) {
                mix(c, 0xe6d6d2, 0.4)
            } else {
                c
            }
        });
        for _ in 0..n {
            let x = rng.below(1200) as i32;
            let h = (size * rng.range(0.6, 1.25)) as i32;
            m.pine(x, tops[x as usize] + 2, h, col, hi);
        }
        b.layers.push(m.layer(depth, -104, mix(col, 0xe6d6d2, 0.3)));
    }
    b
}

/// The testing shed: pegboard, windows and a measuring grid.
pub fn shed(horizon: f32) -> Backdrop {
    let mut b = Backdrop::new(horizon, 8, 4, &[(0.0, 0x4a5568), (1.0, 0x4a5568)]);
    let (w, h) = (384, 320);
    let mut s = Strip::new(w, h);
    for y in 0..h {
        for x in 0..w {
            let major = x % 64 == 0 || y % 64 == 0;
            let minor = x % 16 == 0 || y % 16 == 0;
            let hole = x % 8 == 4 && y % 8 == 4;
            let c = if major {
                0x7b8698
            } else if minor {
                0x616b7e
            } else if hole {
                0x4d5669
            } else if bayer(x, y) < 0.12 + noise2(x as f32 * 0.05, y as f32 * 0.05, 9) * 0.2 {
                0x596377
            } else {
                0x555f73
            };
            s.set(x, y, c);
        }
    }
    let mut l = s.layer(1.0, 0, 0);
    l.wall = true;
    b.layers.push(l);
    b
}

/// A greenhouse colony on a small violet moon.
pub fn moonrise(horizon: f32) -> Backdrop {
    let mut rng = Rng::new(77);
    let mut b = Backdrop::new(horizon, 500, 400, &[(0.0, 0x07060f), (0.6, 0x120e24), (0.85, 0x241a40), (1.0, 0x3a2859)]);
    b.layers.push(far(Strip::new(1400, 620), 0.02, -560, |s| stars(s, 700, 600, &mut rng)));
    // A striped gas giant with a ring.
    b.layers.push(alone(0.66, 256, 132.0, |s, c| {
        let (px, py, r) = (c, c, 74.0);
        s.disc(px, py, r, r, |u, v, x, y| {
            let band = (v * 5.0 + (u * 3.0).sin() * 0.25).sin();
            let shade = u * 0.7 + v * 0.35;
            if shade > 0.35 + bayer(x, y) * 0.35 {
                0x2d1f4a
            } else if band > 0.45 {
                0xe59b6b
            } else if band > -0.2 {
                0xc9727a
            } else {
                0x8f5287
            }
        });
        s.disc(px, py, r * 1.75, r * 0.34, |u, v, x, y| {
            let d = u.span(v);
            let behind = v < 0.0 && u.abs() * 1.75 < 0.98;
            if d > 0.74 && !behind && (d * 30.0) as i32 % 3 != 0 && bayer(x, y) < 0.86 {
                0xf0cf9a
            } else {
                0
            }
        });
    }));
    for (depth, base, col, hi, top) in [(0.1, 60.0, 0x3b2a5c, 0x57407e, -90), (0.28, 74.0, 0x2c1f49, 0x46336b, -78)] {
        let mut m = Strip::new(1100, 160);
        let tops = m.hills(base, &[(2.0, 13.0, depth * 9.0), (5.0, 8.0, 1.0), (17.0, 2.5, 0.3)], |x, y, d| {
            if d < 2 {
                hi
            } else if noise2(x as f32 * 0.05, y as f32 * 0.11, 3) > 0.63 {
                mix(col, hi, 0.4)
            } else {
                col
            }
        });
        if depth > 0.2 {
            for x in [200, 690] {
                let y = tops[x as usize] as f32 + 8.0;
                m.disc(x as f32, y, 40.0, 34.0, |u, v, px, py| {
                    let rib = ((u * 6.0).fract().abs() < 0.12) || ((v * 5.0).fract().abs() < 0.16);
                    if v > 0.0 {
                        0
                    } else if rib {
                        0x6b7ca6
                    } else if bayer(px, py) < 0.45 {
                        lit(0x7ec98a, 255)
                    } else {
                        0x3d6a74
                    }
                });
                m.rect(x - 43, y as i32 - 1, 86, 5, 0x57407e);
                m.rect(x - 43, y as i32 - 1, 86, 1, 0x8a7ab8);
                m.rect(x - 7, y as i32 - 14, 14, 13, 0x2c1f49);
            }
        }
        b.layers.push(m.layer(depth, top, col));
    }
    b
}
