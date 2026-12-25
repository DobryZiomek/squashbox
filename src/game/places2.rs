//! The places out of doors: a crystal cave, a canyon, a snowy mountain, a harbour and a fair.

use super::maps::Map;
use super::places::*;
use super::show::{Air, AirK, Beat::*, LiveK::*, Way};
use crate::art::{decor::*, decor2::*, scenery2};
use crate::audio::Sfx;
use crate::gfx::pix::pal::*;
use crate::gfx::pix::*;
use crate::gfx::terrain::Skin;
use crate::math::*;
use std::f32::consts::TAU;

fn pix(w: i32, h: i32) -> Pix {
    Pix::new(w, h, Mat::Wood)
}

/// How high a profile is at `x`.
pub fn along(pts: &[(f32, f32)], x: f32) -> f32 {
    for w in pts.windows(2) {
        if x >= w[0].0 && x <= w[1].0 && w[1].0 > w[0].0 {
            return lerp(w[0].1, w[1].1, (x - w[0].0) / (w[1].0 - w[0].0));
        }
    }
    if x < pts[0].0 { pts[0].1 } else { pts[pts.len() - 1].1 }
}

/// The deepest point of a profile around `x`, so that nothing hangs in the air on a slope.
pub fn deepest(f: &impl Fn(f32) -> f32, x: f32, half: f32) -> f32 {
    (-2..=2).map(|i| f(x + i as f32 * half * 0.5)).fold(f32::MIN, f32::max)
}

/// Boards on ropes from one cliff to the other, with a hole in the middle.
pub fn rope_bridge(m: &mut Map, a: V2, b: V2, sag: f32, hole: f32) {
    let mid = (a.x + b.x) * 0.5;
    let deck = move |x: f32| {
        let t = clamp01((x - a.x) / (b.x - a.x));
        lerp(a.y, b.y, t) + sag * 4.0 * t * (1.0 - t)
    };
    for (l, r) in [(a.x, mid - hole * 0.5), (mid + hole * 0.5, b.x)] {
        let pts: Vec<(f32, f32)> = (0..=4).map(|i| lerp(l, r, i as f32 / 4.0)).map(|x| (x, deck(x))).collect();
        strip(m, &pts, 7.0, Skin::Planks);
    }
    let (hi, lo) = (a.y.min(b.y) as i32 - 50, (a.y.max(b.y) + sag) as i32 + 12);
    m.set.paint((a.x as i32 - 10, hi, b.x as i32 + 10, lo), move |x, y| {
        // Two ropes and the strings that hold the boards.
        let (fy, d) = (y as f32, deck(x as f32));
        let gone = (x as f32 - mid).abs() < hole * 0.5;
        for up in [44.0, 24.0] {
            let d = fy - (d - up);
            if !(gone && up < 30.0) && (0.0..2.0).contains(&d) {
                return if d < 1.0 { TAN[3] } else { TAN[1] };
            }
        }
        if !gone && x % 24 == 0 && fy > d - 44.0 && fy < d { TAN[1] } else { 0 }
    });
    let p = m.set.pic(|| pipe(64, 7, &WOOD, false));
    m.set.put(p, a.x as i32 - 8, a.y as i32).put(p, b.x as i32 + 8, b.y as i32);
}

/// The far side of a gorge: bands of rock that get darker further down.
pub fn gorge(m: &mut Map, x0: f32, x1: f32, top: f32, bottom: f32, r: &'static Ramp, haze: u32) {
    m.set.paint((x0 as i32, top as i32 - 60, x1 as i32, bottom as i32), move |x, y| {
        let (fx, fy) = (x as f32, y as f32);
        // Table tops with steep sides.
        let a = noise2(fx * 0.0085, 1.0, 3041) * 3.4;
        let edge = top + 34.0 - (a.floor() + clamp01((a.fract() - 0.72) / 0.28)) * 27.0 + (hash2(x / 6, 0, 3042) - 0.5) * 6.0;
        if fy < edge {
            return 0;
        }
        let bend = noise2(fx * 0.009, 0.0, 3043) * 44.0;
        // Ledges stick out and throw a shadow.
        let step = (fy + bend) / 58.0;
        let (n, u) = (step.floor() as i32, step.fract());
        let layer = ((fy + bend) / 8.0).floor() as i32;
        let mut t = 0.5 + hash2(layer, 0, 3044) * 0.22 + (hash2(n, 1, 3045) - 0.5) * 0.2;
        if u < 0.05 {
            t += 0.3;
        } else if u > 0.86 {
            t -= 0.16;
        }
        // Chimneys that the rain has washed out.
        let gully = noise2(fx * 0.045, n as f32 * 0.7 + fy * 0.004, 3046);
        if gully < 0.24 {
            t -= 0.22;
        } else if gully < 0.27 {
            t += 0.12;
        }
        if fy < edge + 3.0 {
            t = 0.86;
        }
        let deep = clamp01((fy - top) / (bottom - top));
        dim(mix(ramp(r, t, x, y), haze, 0.5), 0.92 - deep * 0.42)
    });
}

/// A thin layer that follows a profile: bridges, tracks, planking.
pub fn strip(m: &mut Map, pts: &[(f32, f32)], thick: f32, s: Skin) {
    for w in pts.windows(2) {
        let ((x0, y0), (x1, y1)) = (w[0], w[1]);
        m.poly(&[(x0, y0), (x1, y1), (x1, y1 + thick), (x0, y0 + thick)], s);
    }
}

/// Solid from the top of the world down to a profile.
pub fn ceiling(m: &mut Map, pts: &[(f32, f32)], s: Skin) {
    for w in pts.windows(2) {
        m.poly(&[(w[0].0, 0.0), (w[1].0, 0.0), w[1], w[0]], s);
    }
}

/// A cluster of crystals and the light it gives.
pub fn gem(m: &mut Map, x: f32, y: f32, w: i32, h: i32, r: &'static Ramp, seed: i32, down: bool) {
    let foot = if down { y as i32 + h - 5 } else { y as i32 + 5 };
    m.set.draw(x as i32, foot, move || crystals(w, h, r, seed, down));
    let (a, b, c) = rgb(r[2]);
    let mid = v2(x, foot as f32 - h as f32 * 0.5);
    m.lamp(mid.x, mid.y, 90.0 + w as f32 * 1.3, [a, b, c].map(|v| v as f32 / 255.0 * 0.62), Pulse(4.0 + (seed % 4) as f32));
}

// ---- the cave ----------------------------------------------------------------------------

pub fn crystal_cave() -> Map {
    let (g, by) = (1900.0, 2816.0);
    let mut m = Map::new(v2(5632.0, by), g, v2(1560.0, g - 110.0), scenery2::cavern);
    (m.ambient, m.ambience, m.room, m.temp) = ([0.56, 0.52, 0.74], Sfx::Cave, 0.85, 14.0);
    let floor = [
        (0.0, g - 520.0),
        (300.0, g - 440.0),
        (520.0, g - 130.0),
        (700.0, g - 40.0),
        (900.0, g),
        (1920.0, g),
        (2060.0, g + 60.0),
        (2200.0, g + 230.0),
        (2420.0, g + 300.0),
        (3000.0, g + 320.0),
        (3240.0, g + 240.0),
        (3380.0, g + 60.0),
        (3480.0, g),
        (3900.0, g),
        (4060.0, g - 60.0),
        (4300.0, g - 80.0),
        (4760.0, g - 80.0),
        (5040.0, g - 270.0),
        (5632.0, g - 420.0),
    ];
    let roof = [(0.0, g - 860.0), (400.0, g - 760.0), (900.0, g - 540.0), (1400.0, g - 600.0), (1840.0, g - 450.0), (2200.0, g - 740.0), (2900.0, g - 800.0), (3400.0, g - 620.0), (3800.0, g - 410.0), (4200.0, g - 450.0), (4800.0, g - 640.0), (5632.0, g - 700.0)];
    m.ground(&floor, by, Skin::Rock);
    ceiling(&mut m, &roof, Skin::Rock);
    let (low, high) = (move |x: f32| along(&floor, x), move |x: f32| along(&roof, x));
    m.pool(1980.0, 3440.0, g + 42.0, g + 330.0, 0);
    // An island, ledges, and a bridge that nobody built.
    m.poly(&[(2600.0, g + 316.0), (2670.0, g + 22.0), (2790.0, g + 6.0), (2870.0, g + 28.0), (2950.0, g + 316.0)], Skin::Rock);
    m.poly(&[(500.0, g - 300.0), (620.0, g - 334.0), (1090.0, g - 340.0), (1150.0, g - 318.0), (960.0, g - 286.0), (560.0, g - 262.0)], Skin::Rock);
    m.poly(&[(2070.0, g - 236.0), (2130.0, g - 276.0), (2420.0, g - 300.0), (2420.0, g - 268.0), (2160.0, g - 226.0)], Skin::Rock).poly(&[(2420.0, g - 300.0), (2700.0, g - 292.0), (2760.0, g - 262.0), (2680.0, g - 246.0), (2420.0, g - 268.0)], Skin::Rock);
    m.poly(&[(3230.0, g - 366.0), (3330.0, g - 400.0), (3640.0, g - 404.0), (3700.0, g - 380.0), (3560.0, g - 330.0), (3290.0, g - 330.0)], Skin::Rock);
    // Crystals big enough to climb.
    for pts in [[(1236.0, g), (1206.0, g - 122.0), (1238.0, g - 160.0), (1272.0, g)], [(1262.0, g), (1290.0, g - 84.0), (1322.0, g - 96.0), (1306.0, g)], [(4420.0, g - 78.0), (4392.0, g - 226.0), (4430.0, g - 262.0), (4470.0, g - 78.0)], [(4462.0, g - 78.0), (4500.0, g - 180.0), (4540.0, g - 190.0), (4512.0, g - 78.0)]] {
        m.poly(&pts, Skin::Crystal);
    }
    for (x, y) in [(1250.0, g - 70.0), (4440.0, g - 160.0)] {
        m.lamp(x, y, 260.0, [0.3, 0.6, 0.72], Pulse(5.0));
    }

    let near = &DARKROCK;
    let s = &mut m.set;
    s.tone(0x1a1428, 0.12);
    let (a, b, c) = (s.pic(move || spike(40, 110, near, 1, false)), s.pic(move || spike(30, 70, near, 2, false)), s.pic(move || spike(56, 160, near, 5, false)));
    for (i, x) in [420, 640, 760, 1010, 1130, 1480, 1790, 1890, 3520, 3610, 3790, 3960, 4180, 4300, 4640, 4730, 4950, 5200, 5330].into_iter().enumerate() {
        s.put([a, b, c][i * 5 % 3], x, deepest(&low, x as f32, 16.0) as i32 + 6);
    }
    let (a, b, c) = (s.pic(move || spike(36, 120, near, 3, true)), s.pic(move || spike(26, 66, near, 4, true)), s.pic(move || spike(60, 190, near, 7, true)));
    for i in 0..42 {
        let x = 330 + i * 122 + (hash2(i, 0, 3001) * 80.0) as i32;
        let (p, h) = [(a, 120), (b, 66), (c, 190)][(hash2(i, 1, 3001) * 2.99) as usize];
        s.put(p, x, -deepest(&|x| -high(x), x as f32, 16.0) as i32 + h - 6);
    }
    let v = [s.pic(|| vine(130, &PINE, 1)), s.pic(|| vine(84, &PINE, 4))];
    for (i, x) in [560, 640, 980, 1070, 2180, 2560, 2690, 3370, 3480, 3600].into_iter().enumerate() {
        let y = if x < 1200 { g - 292.0 } else if x < 2800 { g - 262.0 } else { g - 334.0 };
        s.put(v[i % 2], x, y as i32 + [130, 84][i % 2] - 4);
    }
    s.tone(0, 0.0);
    // Everything that shines.
    for (x, w, h, r, sd) in [
        (460.0, 110, 120, &AQUA, 1),
        (820.0, 60, 54, &VIOLET, 2),
        (1390.0, 70, 60, &AQUA, 3),
        (1860.0, 84, 92, &VIOLET, 4),
        (2560.0, 90, 80, &AQUA, 5),
        (2740.0, 64, 62, &MAGENTA, 6),
        (3080.0, 96, 90, &VIOLET, 7),
        (3860.0, 90, 100, &MAGENTA, 8),
        (4110.0, 64, 56, &AQUA, 9),
        (4580.0, 120, 130, &VIOLET, 10),
        (4860.0, 100, 96, &AQUA, 11),
        (5260.0, 120, 140, &MAGENTA, 12),
    ] {
        let y = if x == 2740.0 { g + 14.0 } else { deepest(&low, x, w as f32 * 0.42) };
        gem(&mut m, x, y, w, h, r, sd, false);
    }
    for (x, w, h, r, sd) in [(900.0, 80, 70, &MAGENTA, 21), (1620.0, 90, 84, &AQUA, 22), (2360.0, 110, 120, &VIOLET, 23), (3010.0, 100, 96, &AQUA, 24), (4000.0, 90, 80, &VIOLET, 25), (4980.0, 100, 90, &AQUA, 26)] {
        gem(&mut m, x, -deepest(&|x| -high(x), x, w as f32 * 0.42), w, h, r, sd, true);
    }
    gem(&mut m, 800.0, g - 338.0, 70, 64, &AQUA, 31, false);
    gem(&mut m, 2520.0, g - 296.0, 54, 46, &MAGENTA, 32, false);
    for (x, h, sd) in [(730, 40, 0), (770, 26, 1), (3540, 52, 2), (3590, 30, 3), (3660, 44, 4), (3700, 24, 5), (4240, 34, 6)] {
        let y = low(x as f32);
        m.set.draw(x, y as i32 + 3, move || mushroom(h, if sd % 2 == 0 { &TEAL } else { &VIOLET }, 170));
        m.lamp(x as f32, y - h as f32 * 0.7, 60.0 + h as f32, if sd % 2 == 0 { [0.2, 0.5, 0.42] } else { [0.4, 0.26, 0.6] }, Pulse(6.0));
    }
    m.set.draw(3760, g as i32 + 4, husk).draw(980, g as i32, || guidepost(&["DEEPER", "OUT"])).draw(1040, g as i32 + 1, || rails(220)).draw(1260, g as i32 + 1, || rails(220)).draw(1480, g as i32 + 1, || rails(220)).draw(1700, g as i32 + 1, || rails(220));
    m.live(Fall, v2(3262.0, g - 378.0), v2(0.0, 420.0), 40.0, 1.0, 0x74b8e0);
    m.lamp(3262.0, g - 100.0, 220.0, [0.2, 0.34, 0.44], Steady);
    for (x, every) in [(700.0, 3.1), (1180.0, 2.2), (1700.0, 4.0), (2300.0, 2.7), (2860.0, 3.6), (3700.0, 2.4), (4240.0, 3.3), (4700.0, 2.9)] {
        let (a, b) = (high(x) + 4.0, if x > 1980.0 && x < 3440.0 { g + 42.0 } else { low(x) });
        m.live(Drip, v2(x, a), v2(0.0, b - a), 1.0, every, 0x9ad0ec);
    }
    m.prop("cart", 1640.0, g).prop("lantern", 1470.0, g).prop("pickaxe", 1360.0, g).prop("barrel", 1100.0, g).prop("crate", 1140.0, g).prop("boat", 2360.0, g + 58.0).prop("lantern", 3600.0, g).prop("boulder", 3770.0, g).prop("torch", 1540.0, g).prop("keg", 4700.0, g - 80.0);
    m.air.push(Air { k: AirK::Motes, n: 0.3, wind: 4.0, c: 0x9ad4f0, inside: true });
    m.air.push(Air { k: AirK::Fireflies, n: 0.12, wind: 0.0, c: 0x6af0d0, inside: true });
    m.cast = vec![("cuke", -56.0, 0.0, false), ("lantern", -20.0, 0.0, false), ("calabash", 50.0, 0.0, true)];
    m.card = Some(v2(1420.0, g - 104.0));
    m
}

// ---- the canyon --------------------------------------------------------------------------

pub fn canyon() -> Map {
    let (g, by) = (1800.0, 3200.0);
    let gi = g as i32;
    let mut m = Map::new(v2(6144.0, by), g, v2(2080.0, g - 104.0), scenery2::mesas);
    (m.ambient, m.ambience, m.room, m.temp) = ([1.0, 0.9, 0.84], Sfx::Wind, 0.16, 33.0);
    m.ends(Skin::Sand);
    let west = [(48.0, g - 560.0), (380.0, g - 540.0), (440.0, g - 330.0), (820.0, g - 310.0), (890.0, g - 90.0), (1120.0, g - 22.0), (1300.0, g), (2560.0, g)];
    m.ground(&west, by, Skin::Sand);
    // Down in steps to the river.
    m.block(2560.0, g + 300.0, 2690.0, by, Skin::Sand).block(2690.0, g + 640.0, 2830.0, by, Skin::Sand).block(2830.0, g + 1000.0, 3400.0, by, Skin::Sand).block(3400.0, g + 440.0, 3560.0, by, Skin::Sand);
    m.pool(2830.0, 3400.0, g + 860.0, g + 1000.0, 0);
    m.block(3560.0, g, 5900.0, by, Skin::Sand).block(5900.0, g - 130.0, 6096.0, by, Skin::Sand);
    gorge(&mut m, 2560.0, 3560.0, g + 230.0, g + 1000.0, &REDROCK, 0x6a3458);
    let s = &mut m.set;
    s.tone(0x6a3458, 0.5).draw(3050, gi + 250, || cactus(60, 11)).draw(3240, gi + 246, || cactus(44, 12)).draw(2900, gi + 262, || rock(60, 30, &REDROCK, 13)).tone(0, 0.0);
    m.live(Fall, v2(3190.0, g + 246.0), v2(0.0, 614.0), 16.0, 1.0, 0x86a8c8);
    // A rope bridge that has seen better days.
    rope_bridge(&mut m, v2(2560.0, g), v2(3560.0, g), 47.0, 92.0);
    town(&mut m, g);
    // A natural arch.
    m.poly(&[(3800.0, g), (3816.0, g - 192.0), (3872.0, g - 192.0), (3888.0, g)], Skin::Sand).poly(&[(4176.0, g), (4192.0, g - 192.0), (4250.0, g - 192.0), (4270.0, g)], Skin::Sand).poly(&[(3794.0, g - 190.0), (3830.0, g - 238.0), (3980.0, g - 264.0), (4120.0, g - 258.0), (4244.0, g - 230.0), (4276.0, g - 190.0)], Skin::Sand);
    // The mine goes into the mountain on the right.
    m.ground(&[(4640.0, g - 330.0), (4760.0, g - 420.0), (5300.0, g - 450.0), (6096.0, g - 620.0)], g - 130.0, Skin::Sand);
    room(&mut m, (4640.0, g - 130.0, 5900.0, g), [0.42, 0.34, 0.38], 0, |x, y| rough(x, y, &REDROCK, 0.52));
    let s = &mut m.set;
    s.draw(4656, gi, || mine(120, 128)).draw(4600, gi - 150, || sign("LUCKY SEED MINE", &WOOD, CREAM, 1));
    let (beam, rail) = (s.pic(mine_prop), s.pic(|| rails(216)));
    for i in 0..6 {
        s.put(beam, 4830 + i * 190, gi);
    }
    for i in 0..8 {
        s.put(rail, 4300 + i * 216, gi + 1);
    }
    for (x, y, w, sd) in [(4920, 40, 30, 41), (5080, 90, 24, 42), (5330, 30, 40, 43), (5560, 84, 28, 44), (5800, 50, 50, 45)] {
        let r: &'static Ramp = [&AQUA, &VIOLET][sd as usize % 2];
        s.draw(x, gi - y, move || crystals(w, w, r, sd, false));
    }
    for (x, b) in [(4930.0, Flicker), (5310.0, Flicker), (5690.0, Faulty)] {
        m.set.draw(x as i32, gi - 116, || bulkhead(true));
        m.lamp(x, g - 112.0, 210.0, WARM, b);
    }
    m.prop("cart", 5010.0, g).prop("pickaxe", 5130.0, g).prop("lantern", 5200.0, g).prop("crate", 5480.0, g).prop("dynamite", 5600.0, g).prop("dynamite", 5630.0, g).prop("keg", 5720.0, g).prop("keg", 5748.0, g).prop("shovel", 5380.0, g).prop("boulder", 4500.0, g);
    // Things that live on nothing.
    let s = &mut m.set;
    let c = [s.pic(|| cactus(90, 2)), s.pic(|| cactus(64, 3)), s.pic(|| cactus(110, 5))];
    let (t, q, k) = (s.pic(|| tufts(40, 16, &STRAW, &[], 5)), s.pic(|| rock(70, 34, &REDROCK, 3)), s.pic(|| rock(40, 22, &REDROCK, 6)));
    for (i, x) in [140, 300, 560, 720, 980, 1180, 2440, 3640, 3730, 4080, 4390].into_iter().enumerate() {
        let y = if x < 2560 { along(&west, x as f32) } else { g } as i32 + 3;
        s.put(c[i % 3], x, y);
        s.put(t, x + 44, y).put(if i % 2 == 0 { q } else { k }, x - 50, y);
    }
    s.draw(4060, gi + 2, husk).draw(2500, gi, || guidepost(&["TOWN", "MINE", "DOWN"])).draw(2620, gi + 300, || cactus(56, 7)).draw(3480, gi + 440, || cactus(70, 4)).draw(2760, gi + 642, || tufts(60, 20, &STRAW, &[], 9));
    s.draw(2860, gi + 1002, || reeds(40, 170, 1)).draw(3376, gi + 1002, || reeds(40, 174, 2));
    for (x, y, r, w) in [(3000.0, 420.0, 130.0, 0.4), (2700.0, 380.0, 90.0, -0.5), (1200.0, 520.0, 160.0, 0.3)] {
        m.toy(v2(x, g - y), (0.5, 0.5), Way::Orbit(r, w, 0.0), Steady, vulture);
    }
    m.air.push(Air { k: AirK::Motes, n: 0.24, wind: 46.0, c: 0xf8dca8, inside: false });
    m.cast = vec![("calabash", -50.0, 0.0, false), ("barrel", 120.0, 0.0, false), ("luffa", 46.0, 0.0, true)];
    m.card = Some(v2(1800.0, g - 100.0));
    m
}

pub fn mine_prop() -> Sprite {
    let mut p = pix(100, 130);
    p.tube(6, 8, 9, 122, &WOOD, false).tube(85, 8, 9, 122, &WOOD, false).tube(0, 0, 100, 10, &WOOD, true).line(15, 26, 30, 10, WOOD[2]).line(16, 27, 31, 11, WOOD[1]).line(84, 26, 69, 10, WOOD[2]).line(83, 27, 68, 11, WOOD[1]);
    p.done()
}

pub fn vulture() -> Sprite {
    let mut p = pix(25, 10);
    for k in 0..12 {
        let y = 5 - (k * (12 - k)) / 8;
        p.rect(12 - k, y + 1, 1, 3 - k / 6, 0x3a2430).rect(12 + k, y + 1, 1, 3 - k / 6, 0x3a2430);
    }
    p.rect(10, 5, 5, 3, 0x3a2430).rect(15, 6, 2, 1, 0xe0a080);
    p.done()
}

/// One street, no law.
fn town(m: &mut Map, g: f32) {
    let gi = g as i32;
    // False fronts: x, width, height, colours, what it says.
    let all: [(i32, i32, i32, &'static Ramp, &'static str); 3] = [(1500, 260, 214, &TAN, "SALOON"), (1790, 180, 180, &WOOD, "BANK"), (2010, 220, 200, &BROWN, "GENERAL STORE")];
    for (x, w, h, r, words) in all {
        m.set.paint((x - w / 2, gi - h, x + w / 2, gi), move |px, y| {
            let u = px - (x - w / 2);
            // A stepped top.
            let up = gi - y;
            if up > h - 26 && !(w / 5..w - w / 5).contains(&u) {
                return 0;
            }
            if up == h || up == h - 1 || up == h - 26 { dim(r[4], 0.8) } else { boards(px, y, r, 0.72, up < 96) }
        });
        let s = &mut m.set;
        s.draw(x, gi - h + 38, move || sign(words, &BRICK, CREAM, if words.len() < 8 { 2 } else { 1 }));
        let pane = s.pic(|| window(34, 42, &WOOD, Pane::Lit(0xffc46a), 6));
        s.put(pane, x - w / 3, gi - 24).put(pane, x + w / 3, gi - 24);
        s.draw(x, gi, move || if words == "SALOON" { swing_doors() } else { door(34, 74, &WOOD, None, 1) });
        s.fill((x - w / 2 - 8, gi - 94, x + w / 2 + 8, gi - 90), WOOD[3]).fill((x - w / 2 - 8, gi - 90, x + w / 2 + 8, gi - 88), WOOD[0]);
        for px in [x - w / 2 - 4, x + w / 2 + 4] {
            s.draw(px, gi, || pipe(90, 4, &WOOD, false));
        }
        m.lamp(x as f32, g - 60.0, 130.0, [0.5, 0.36, 0.2], Dusk);
    }
    m.set.draw(2230, gi, roof_tank).draw(1370, gi, || fence(128, &WOOD)).draw(2370, gi, || fence(128, &WOOD)).draw(1360, gi, sacks);
    m.prop("barrel", 1620.0, g).prop("barrel", 1652.0, g).prop("barrel", 1636.0, g - 38.0).prop("piano", 1424.0, g).prop("table", 1900.0, g).prop("chair", 1856.0, g).prop("wheel_wood", 2130.0, g).prop("crate", 2170.0, g).prop("cart", 2290.0, g).prop("safe", 1760.0, g).prop("revolver", 1890.0, g - 32.0);
}

fn swing_doors() -> Sprite {
    let mut p = pix(44, 76);
    p.rect(0, 0, 44, 76, WOOD[1]).rect(3, 3, 38, 73, 0x24161c).rect(3, 3, 38, 8, lit(0x8a4a24, 120));
    for x in [4, 23] {
        p.grad(x, 22, 17, 34, &BRICK, 0.8, 0.5, false).rect(x, 22, 17, 1, BRICK[4]);
        for y in (27..52).step_by(4) {
            p.rect(x + 3, y, 11, 1, BRICK[1]);
        }
    }
    p.done()
}

// ---- the mountain ------------------------------------------------------------------------

pub fn frostpeak() -> Map {
    let (g, by) = (2200.0, 3072.0);
    let gi = g as i32;
    let mut m = Map::new(v2(6144.0, by), g, v2(4680.0, g - 104.0), scenery2::summits);
    (m.ambient, m.ambience, m.room, m.temp) = ([0.74, 0.8, 1.0], Sfx::Wind, 0.12, -9.0);
    m.ends(Skin::Rock);
    // A long run, a jump, and somewhere to land.
    let run = [(48.0, g - 1096.0), (440.0, g - 1096.0), (700.0, g - 980.0), (1100.0, g - 720.0), (1500.0, g - 490.0), (1780.0, g - 372.0), (1920.0, g - 346.0), (2000.0, g - 354.0), (2060.0, g - 376.0)];
    let land = [(2060.0, g - 230.0), (2300.0, g - 180.0), (2700.0, g - 40.0), (2960.0, g), (3500.0, g)];
    m.ground(&run, by, Skin::Snow).ground(&land, by, Skin::Snow);
    m.ground(&[(3500.0, g), (3560.0, g + 70.0), (3700.0, g + 230.0), (4300.0, g + 240.0), (4440.0, g + 70.0), (4500.0, g)], by, Skin::Rock);
    m.ground(&[(4500.0, g), (5520.0, g), (5760.0, g - 40.0), (6096.0, g - 190.0)], by, Skin::Snow);
    m.pool(3500.0, 4500.0, g + 12.0, g + 240.0, 0);
    // Ice on the lake, with a hole for fishing.
    m.block(3506.0, g + 2.0, 3990.0, g + 20.0, Skin::Ice).block(4080.0, g + 2.0, 4494.0, g + 20.0, Skin::Ice);
    let ground = move |x: f32| if x < 2060.0 { along(&run, x) } else if x < 3500.0 { along(&land, x) } else if x > 5520.0 { along(&[(5520.0, g), (5760.0, g - 40.0), (6096.0, g - 190.0)], x) } else { g };
    let s = &mut m.set;
    let p = [s.pic(|| pine(130, true, 1)), s.pic(|| pine(170, true, 2)), s.pic(|| pine(96, true, 3)), s.pic(|| pine(210, true, 4))];
    for (i, x) in [90, 180, 560, 640, 860, 1010, 1240, 1420, 1610, 2240, 2360, 2480, 2640, 2790, 2920, 3060, 3240, 3330, 3440, 4540, 4640, 5560, 5650, 5760, 5880, 5990].into_iter().enumerate() {
        let k = (hash2(i as i32, 0, 3011) * 3.99) as usize;
        s.put(p[k], x, ground(x as f32) as i32 + 8);
    }
    let (r, q) = (s.pic(|| rock(80, 40, &COLDROCK, 4)), s.pic(|| rock(50, 30, &COLDROCK, 9)));
    for (i, x) in [330, 980, 1700, 2560, 3130, 4600, 5700].into_iter().enumerate() {
        s.put([r, q][i % 2], x, deepest(&ground, x as f32, 34.0) as i32 + 4);
    }
    // The cable car, from the lake to the top.
    let (a, b) = (v2(470.0, g - 1270.0), v2(3400.0, g - 210.0));
    m.set.paint((470, gi - 1272, 3402, gi - 206), move |x, y| {
        let d = y as f32 - (a.y + (x as f32 - a.x) * (b.y - a.y) / (b.x - a.x));
        if (0.0..1.6).contains(&d) { IRON[2] } else { 0 }
    });
    for (x, y) in [(470.0, ground(470.0)), (1300.0, ground(1300.0)), (2200.0, ground(2200.0)), (3400.0, g)] {
        let top = a.y + (x - a.x) * (b.y - a.y) / (b.x - a.x);
        let h = (y - top) as i32 + 6;
        m.set.draw(x as i32, y as i32 + 6, move || mast(h));
    }
    m.toy(a + v2(20.0, 8.0), (0.5, 0.0), Way::Glide(b - a - v2(40.0, 14.5), 52.0), Steady, gondola);
    cabin_in_the_snow(&mut m, g);
    let s = &mut m.set;
    s.draw(4700, gi + 2, snowman).draw(4760, gi, || guidepost(&["LAKE", "PEAK"])).draw(3920, gi + 2, fishing_rod).draw(300, gi - 1094, || guidepost(&["DOWN"])).draw(230, gi - 1096, || bench(70)).draw(2030, gi - 362, || flag(&CRIMSON)).draw(1900, gi - 344, || flag(&BLUE));
    post(&mut m, 4830.0, g, 140);
    post(&mut m, 5590.0, g - 12.0, 140);
    post(&mut m, 3350.0, g, 140);
    m.prop("sheet", 340.0, g - 1096.0).prop("tyre", 400.0, g - 1096.0).prop("sheet", 170.0, g - 1096.0).prop("bucket", 3880.0, g + 2.0).prop("log", 5500.0, g).prop("hatchet", 5500.0, g - 18.0).prop("barrel", 4860.0, g).prop("ice", 4200.0, g + 2.0);
    m.air.push(Air { k: AirK::Snow, n: 0.42, wind: -16.0, c: 0xf2f8ff, inside: false });
    m.air.push(Air { k: AirK::Snow, n: 0.2, wind: -30.0, c: 0xc8dcf0, inside: false });
    m.cast = vec![("melon", -40.0, 0.0, false), ("pumpkin", 44.0, 0.0, true)];
    m.card = Some(v2(4900.0, g - 104.0));
    m
}

fn mast(h: i32) -> Sprite {
    let mut p = pix(50, h);
    p.rect(2, 0, 46, 4, IRON[2]).rect(2, 0, 46, 1, IRON[4]).disc(6.0, 5.0, 4.0, 4.0, STEEL[2]).disc(44.0, 5.0, 4.0, 4.0, STEEL[2]).stamp(&truss(16, h - 4, &IRON), 17, 4);
    p.done()
}

fn gondola() -> Sprite {
    let mut p = pix(64, 84);
    p.disc(32.0, 3.0, 3.0, 3.0, STEEL[3]).rect(31, 3, 3, 28, IRON[2]).grad(4, 30, 56, 50, &CRIMSON, 0.86, 0.5, false).rect(4, 30, 56, 2, CRIMSON[4]).rect(4, 62, 56, 3, WHITE).rect(2, 28, 60, 3, IRON[2]);
    for x in [9, 27, 45] {
        for y in 0..20 {
            p.rect(x, 37 + y, 13, 1, lit(mix(0xffe6a8, 0xb06a3a, y as f32 / 26.0), 210));
        }
    }
    p.disc(33.0, 52.0, 5.0, 4.5, lit(0x4a2a28, 90)).rect(32, 45, 2, 3, lit(0x4a2a28, 90)).rect(6, 80, 52, 3, IRON[1]);
    p.done()
}

fn flag(r: &Ramp) -> Sprite {
    let mut p = pix(26, 52);
    p.rect(2, 0, 2, 52, STEEL[2]).rect(2, 0, 1, 52, STEEL[4]);
    for x in 0..22 {
        let y = ((x as f32 * 0.4).sin() * 2.0) as i32 + 3;
        p.rect(4 + x, y, 1, 13 - x / 5, ramp(r, 0.7 + (x as f32 * 0.4).cos() * 0.2, x, 0));
    }
    p.done()
}

pub fn fishing_rod() -> Sprite {
    let mut p = pix(140, 60);
    p.rect(10, 34, 22, 3, WOOD[2]).line(14, 37, 10, 58, WOOD[1]).line(28, 37, 32, 58, WOOD[1]).line(34, 44, 112, 8, BROWN[2]).line(34, 45, 112, 9, BROWN[3]).line(112, 8, 114, 59, 0xc8d4e0).rect(24, 24, 8, 4, IRON[2]);
    p.done()
}

fn cabin_in_the_snow(m: &mut Map, g: f32) {
    let gi = g as i32;
    let (x0, x1, c) = (4960.0, 5440.0, g - 134.0);
    m.block(x0, c, x0 + 14.0, g - 90.0, Skin::Planks).block(x1 - 14.0, c, x1, g - 90.0, Skin::Planks).block(x0 + 14.0, g - 2.0, x1 - 14.0, g, Skin::Planks);
    let mid = (x0 + x1) * 0.5;
    for s in [-1.0, 1.0] {
        let e = |x: f32| mid + s * x;
        m.poly(&[(e(290.0), c + 24.0), (e(0.0), c - 116.0), (e(0.0), c - 98.0), (e(262.0), c + 26.0)], Skin::Planks);
        // Snow lies on the roof.
        m.poly(&[(e(300.0), c + 22.0), (e(294.0), c + 10.0), (e(0.0), c - 134.0), (e(0.0), c - 116.0), (e(290.0), c + 24.0)], Skin::Snow);
    }
    m.block(x0 + 14.0, c, x1 - 14.0, c + 8.0, Skin::Planks);
    let (mi, ci) = (mid as i32, c as i32);
    m.set.paint((x0 as i32, ci - 112, x1 as i32, ci), move |x, y| if ((x - mi).abs() as f32) < (y - ci + 104) as f32 * 2.1 { boards(x, y, &BROWN, 0.62, true) } else { 0 });
    room(m, (x0 + 14.0, c + 8.0, x1 - 14.0, g - 2.0), [0.66, 0.54, 0.46], WOOD[1], |x, y| boards(x, y, &TAN, 0.6, true));
    let s = &mut m.set;
    s.draw(5300, gi - 2, fireplace).draw(5300, gi - 80, || painting(40, 30, 0)).draw(5060, gi - 2, || bed(100, &CRIMSON)).draw(5130, gi - 44, || window(42, 44, &WHITEWASH, Pane::Sky, 3)).draw(5052, gi - 58, || shelf(70, 4)).draw(5374, gi - 2, || stock(66, 84, 3)).draw(5196, gi - 60, || clock(true)).draw(mi, ci - 30, || window(30, 30, &WHITEWASH, Pane::Lit(0xffc46a), 6));
    s.draw(4948, gi, skis).draw(4932, ci + 46, || icicles(52, 24, 1)).draw(5468, ci + 46, || icicles(52, 22, 4));
    s.paint((5336, ci - 126, 5366, ci - 60), |x, y| bricks(x, y, &STONE, 0.8)).fill((5332, ci - 130, 5370, ci - 124), 0xf4faff);
    m.live(Flame, v2(5300.0, g - 14.0), V2::ZERO, 9.0, 1.0, 0).live(Smoke, v2(5351.0, c - 130.0), v2(-50.0, -120.0), 9.0, 7.0, 0x9aa4b8);
    hang(m, 5190.0, c + 8.0, 12, &CRIMSON, Flicker);
    m.lamp(mid, c - 44.0, 110.0, WARM, Steady);
    m.prop("table", 5190.0, g - 2.0).prop("chair", 5146.0, g - 2.0).prop("jar", 5200.0, g - 34.0).prop("radio", 5240.0, g - 2.0);
}

// ---- the harbour -------------------------------------------------------------------------

pub fn harbour() -> Map {
    let (g, by) = (1800.0, 2432.0);
    let gi = g as i32;
    let mut m = Map::new(v2(6144.0, by), g + 40.0, v2(2300.0, g - 90.0), scenery2::sea);
    (m.ambient, m.ambience, m.room) = ([1.0, 0.97, 0.95], Sfx::Sea, 0.12);
    m.ends(Skin::Concrete);
    m.block(48.0, g, 2500.0, g + 26.0, Skin::Cobble).block(48.0, g + 26.0, 2500.0, by, Skin::Concrete);
    m.ground(&[(2500.0, g + 430.0), (3200.0, g + 480.0), (4700.0, g + 480.0), (5260.0, g + 390.0), (5440.0, g + 140.0), (5520.0, g + 10.0), (5640.0, g - 40.0), (6096.0, g - 56.0)], by, Skin::Rock);
    // The sea leaves room for the ship.
    let top = g + 64.0;
    m.pool(2500.0, 2968.0, top, g + 490.0, 0).pool(4768.0, 5560.0, top, g + 490.0, 0).pool(2968.0, 4768.0, g + 240.0, g + 490.0, 0);
    m.block(2500.0, g, 2800.0, g + 12.0, Skin::Planks);
    for x in [2590.0, 2690.0, 2788.0] {
        m.block(x, g + 12.0, x + 9.0, g + 450.0, Skin::Planks);
    }
    ship(&mut m, g);
    warehouse(&mut m, g);
    // Boxes from all over the world.
    m.block(1420.0, g - 84.0, 1620.0, g, Skin::BoxRed).block(1626.0, g - 84.0, 1826.0, g, Skin::BoxBlue).block(1520.0, g - 168.0, 1720.0, g - 84.0, Skin::BoxYellow).block(2060.0, g - 84.0, 2140.0, g, Skin::BoxBlue);
    let s = &mut m.set;
    s.draw(2370, gi, || crane(860, 620, &BRASS));
    let b = s.pic(bollard);
    for x in [1900, 2010, 2240, 2360, 2480] {
        s.put(b, x, gi);
    }
    s.draw(1960, gi, || net(110, 60)).draw(2180, gi, anchor).draw(2292, gi, || stock(80, 44, 5));
    s.draw(5880, gi - 48, || lighthouse(420)).draw(5700, gi - 36, || rock(90, 46, &STONE, 3)).draw(5580, gi - 10, || rock(60, 34, &STONE, 5)).draw(6020, gi - 50, || bush(70, 34, &GREEN, 2));
    m.toy(v2(2654.0, g - 574.0), (0.5, 0.0), Way::Swing(0.05, 6.0), Steady, || hook(330));
    m.lamp(5880.0, g - 446.0, 340.0, [0.6, 0.54, 0.36], Pulse(4.0));
    m.toy(v2(5060.0, top + 14.0), (0.5, 1.0), Way::Glide(v2(3.0, -7.0), 3.2), Steady, || buoy(&CRIMSON)).toy(v2(5330.0, top + 14.0), (0.5, 1.0), Way::Glide(v2(-3.0, -8.0), 3.7), Steady, || buoy(&GREEN)).toy(v2(2880.0, top + 14.0), (0.5, 1.0), Way::Glide(v2(2.0, -6.0), 2.9), Steady, || buoy(&BRASS));
    for (x, y, far, s, up) in [(-200.0, 330.0, 6700.0, 74.0, true), (6400.0, 250.0, -6900.0, 90.0, false), (-400.0, 420.0, 7000.0, 61.0, true)] {
        m.toy(v2(x, g - y), (0.5, 0.5), Way::Pass(v2(far, -40.0), s), Steady, move || gull(up));
    }
    m.toy(v2(5880.0, g - 520.0), (0.5, 0.5), Way::Orbit(120.0, 0.45, 0.0), Steady, || gull(true)).toy(v2(3300.0, g - 380.0), (0.5, 0.5), Way::Orbit(90.0, -0.5, 1.0), Steady, || gull(false));
    m.prop("boat", 5200.0, top + 12.0).prop("barrel", 2240.0, g).prop("crate", 1870.0, g).prop("crate", 1870.0, g - 34.0).prop("crate", 1300.0, g).prop("cone", 2420.0, g).prop("cart", 1980.0, g).prop("barrel", 1340.0, g).prop("harpoon", 2700.0, g).prop("tyre", 2560.0, g);
    m.cast = vec![("cuke", -30.0, 0.0, false), ("butternut", 50.0, 0.0, true)];
    m.card = Some(v2(1850.0, g - 100.0));
    m
}

fn bollard() -> Sprite {
    let mut p = pix(18, 20);
    p.tube(4, 6, 10, 14, &IRON, false).ball(9.0, 5.0, 9.0, 5.0, &IRON).rect(2, 17, 14, 3, IRON[1]).rect(3, 11, 12, 3, TAN[2]).rect(3, 11, 12, 1, TAN[4]);
    p.done()
}

/// A freighter, sawn in half lengthwise so that one can look into it.
fn ship(m: &mut Map, g: f32) {
    let gi = g as i32;
    let hull = Skin::Hull;
    m.block(2960.0, g - 74.0, 2976.0, g + 246.0, hull).block(4760.0, g - 110.0, 4776.0, g + 246.0, hull).block(2976.0, g + 230.0, 4760.0, g + 246.0, hull);
    // Stern and bow.
    m.poly(&[(2960.0, g - 74.0), (2896.0, g - 74.0), (2920.0, g + 90.0), (2960.0, g + 170.0)], hull).poly(&[(4776.0, g - 110.0), (4980.0, g - 110.0), (4880.0, g + 90.0), (4776.0, g + 246.0)], hull);
    // Decks, and an open hold between two walls.
    m.block(2976.0, g - 20.0, 3500.0, g - 8.0, Skin::Planks).block(4200.0, g - 20.0, 4760.0, g - 8.0, Skin::Planks);
    m.block(3488.0, g - 8.0, 3500.0, g + 140.0, hull).block(4200.0, g - 8.0, 4212.0, g + 140.0, hull);
    m.block(2976.0, g + 106.0, 3488.0, g + 114.0, Skin::Plate).block(4212.0, g + 106.0, 4760.0, g + 114.0, Skin::Plate);
    let inside = [0.6, 0.58, 0.6];
    room(m, (2976.0, g - 8.0, 3488.0, g + 106.0), [0.7, 0.66, 0.62], WOOD[1], |x, y| boards(x, y, &WHITEWASH, 0.66, false));
    room(m, (2976.0, g + 114.0, 3500.0, g + 230.0), inside, IRON[1], |x, y| plates(x, y, &IRON, 0.8));
    room(m, (4200.0, g - 8.0, 4760.0, g + 106.0), [0.7, 0.66, 0.62], WOOD[1], |x, y| boards(x, y, &TEAL, 0.6, false));
    room(m, (4200.0, g + 114.0, 4760.0, g + 230.0), inside, IRON[1], |x, y| plates(x, y, &IRON, 0.8));
    room(m, (3500.0, g - 20.0, 4200.0, g + 230.0), [0.84, 0.82, 0.82], IRON[1], |x, y| plates(x, y, &RUST, 0.52));
    let s = &mut m.set;
    // Quarters aft, engine below; galley and bunks at the front.
    let port = s.pic(|| porthole(30));
    for x in [3020, 3120, 3220, 3320, 3420, 4420, 4580, 4680] {
        s.put(port, x, gi + 40);
    }
    s.draw(3060, gi + 106, || bed(84, &BLUE)).draw(3170, gi + 106, wardrobe).draw(3270, gi + 106, || bed(84, &GREEN)).draw(3376, gi + 106, || bookcase(50, 62, 4)).draw(3450, gi + 60, lifebuoy);
    s.draw(3080, gi + 230, || vessel(90, 100, &RUST)).draw(3200, gi + 230, || console(110, 60, 51)).draw(3400, gi + 230, || vessel(120, 96, &STEEL)).draw(3230, gi + 134, || pipe(480, 10, &BRASS, true)).draw(3300, gi + 200, || warning(0));
    m.toy(v2(3300.0, g + 188.0), (0.5, 0.5), Way::Spin(1.6), Steady, || gear(64, 12, &BRASS));
    let s = &mut m.set;
    s.draw(4300, gi + 106, || counter(120, &TEAL)).draw(4300, gi + 34, || cupboards(120, &TEAL)).draw(4390, gi + 106, stove).draw(4520, gi + 66, || painting(46, 34, 3)).draw(4640, gi + 106, || preserves(100, 60, 5));
    s.draw(4290, gi + 230, || stock(130, 84, 9)).draw(4440, gi + 230, sacks).draw(4600, gi + 230, || stock(150, 84, 12)).draw(4720, gi + 200, || net(70, 60));
    // What stands on deck.
    s.draw(3230, gi - 20, || bridge(440, 230, &CRIMSON)).draw(4480, gi - 20, || cargo_mast(230)).draw(4700, gi - 20, || railing(110, &WHITEWASH)).draw(3476, gi - 20, || railing(40, &WHITEWASH)).draw(4240, gi - 20, || railing(60, &WHITEWASH)).draw_front(4846, gi - 52, || lettering("S.S. MARROW")).draw_front(4858, gi + 40, anchor).draw(3522, gi + 230, || rungs(238)).draw(4178, gi + 230, || rungs(238));
    m.live(Smoke, v2(3174.0, g - 256.0), v2(-70.0, -140.0), 13.0, 8.0, 0x8a8a96);
    for (x, y) in [(3150.0, 6.0), (3340.0, 6.0), (4340.0, 6.0), (4600.0, 6.0), (3130.0, 128.0), (3420.0, 128.0), (4340.0, 128.0), (4620.0, 128.0)] {
        m.set.draw(x as i32, gi + y as i32 + 2, || bulkhead(true));
        m.lamp(x, g + y, 170.0, [0.62, 0.48, 0.28], Steady);
    }
    // Cargo.
    m.block(3540.0, g + 146.0, 3740.0, g + 230.0, Skin::BoxYellow).block(3980.0, g + 146.0, 4060.0, g + 230.0, Skin::BoxRed);
    m.prop("crate", 3790.0, g + 230.0).prop("crate", 3826.0, g + 230.0).prop("crate", 3808.0, g + 196.0).prop("drum", 3900.0, g + 230.0).prop("drum", 3926.0, g + 230.0).prop("barrel", 4120.0, g + 230.0).prop("barrel", 3400.0, g - 20.0).prop("table", 4470.0, g + 106.0).prop("chair", 4520.0, g + 106.0).prop("wrench", 3260.0, g + 230.0).prop("motor", 3350.0, g + 230.0);
}

/// White letters on a dark hull.
fn lettering(words: &str) -> Sprite {
    let mut p = pix(crate::gfx::font::width(words) * 2 + 4, 24);
    write(&mut p, 2, 2, words, 0xe8e4dc, 2);
    p.done()
}

fn porthole(d: i32) -> Sprite {
    let c = d as f32 / 2.0;
    let mut p = pix(d, d);
    p.shade_disc(c, c, c, c, |u, v, (x, y)| {
        if u.span(v) > 0.7 { ramp(&BRASS, 0.7 - (u + v) * 0.24, x, y) } else if (u + v).abs() < 0.12 { 0xf0f8fc } else { ramp(&SKY_RAMP, 0.72 - v * 0.3, x, y) }
    });
    p.done()
}
const SKY_RAMP: Ramp = [0x3a72b0, 0x5a94c4, 0x86b8d4, 0xb4d8e4, 0xe8f4f0];

fn cargo_mast(h: i32) -> Sprite {
    let mut p = pix(260, h);
    p.tube(126, 0, 8, h, &BRASS, false).line(130, h - 50, 20, 40, BRASS[2]).line(130, h - 49, 20, 41, BRASS[1]).line(130, h - 50, 240, 40, BRASS[2]).line(130, h - 49, 240, 41, BRASS[1]).line(130, 6, 20, 40, IRON[3]).line(130, 6, 240, 40, IRON[3]).line(20, 40, 20, 130, IRON[3]).line(240, 40, 240, 110, IRON[3]).rect(17, 130, 7, 9, IRON[2]).rect(237, 110, 7, 9, IRON[2]).rect(112, 24, 36, 4, BRASS[3]);
    p.done()
}

fn warehouse(m: &mut Map, g: f32) {
    let gi = g as i32;
    let (x0, x1, c) = (240.0, 1180.0, g - 236.0);
    m.block(x0, c, x0 + 16.0, g - 100.0, Skin::Brick).block(x1 - 16.0, c, x1, g - 100.0, Skin::Brick);
    // A saw-tooth roof.
    for i in 0..4 {
        let x = x0 + i as f32 * 235.0;
        m.poly(&[(x, c), (x, c - 74.0), (x + 12.0, c - 74.0), (x + 235.0, c - 8.0), (x + 235.0, c)], Skin::Shingle);
    }
    m.block(x0 + 16.0, g - 124.0, x0 + 330.0, g - 114.0, Skin::Planks);
    let light = [0.62, 0.6, 0.6];
    room(m, (x0 + 16.0, c, x1 - 16.0, g), light, 0, |x, y| bricks(x, y, &BRICK, 0.54));
    let s = &mut m.set;
    let w = s.pic(|| window(70, 60, &IRON, Pane::Sky, 3));
    for x in [680, 800, 920, 1040] {
        s.put(w, x, gi - 130);
    }
    s.draw(400, gi, || stock(200, 100, 21)).draw(420, gi - 124, || stock(230, 92, 22)).draw(700, gi, || stock(170, 90, 23)).draw(900, gi, sacks).draw(1080, gi, || locker(&BLUE, 4)).draw(560, gi, || rungs(120)).draw(860, gi - 66, || sign("PIER 9", &BLUE, WHITE, 2));
    for x in [380.0, 620.0, 860.0, 1090.0] {
        hang(m, x, if x < 580.0 { g - 114.0 } else { c }, if x < 580.0 { 8 } else { 40 }, &GREEN, Steady);
    }
    m.prop("crate", 780.0, g).prop("crate", 816.0, g).prop("box", 790.0, g - 34.0).prop("barrel", 960.0, g).prop("ladder", 610.0, g).prop("sandbag", 1010.0, g).prop("crate", 330.0, g - 124.0);
}

// ---- the fair ----------------------------------------------------------------------------

pub fn fair() -> Map {
    let (g, by) = (1900.0, 2560.0);
    let gi = g as i32;
    let mut m = Map::new(v2(6144.0, by), g, v2(2560.0, g - 110.0), scenery2::fairground);
    (m.ambient, m.ambience, m.room) = ([0.8, 0.66, 0.84], Sfx::Dusk, 0.08);
    m.ends(Skin::Rock);
    // The bowl: a wooden pit to race around in.
    let bowl = [(900.0, g), (910.0, g + 90.0), (946.0, g + 172.0), (1016.0, g + 240.0), (1120.0, g + 282.0), (1260.0, g + 296.0), (1540.0, g + 296.0), (1680.0, g + 282.0), (1784.0, g + 240.0), (1854.0, g + 172.0), (1890.0, g + 90.0), (1900.0, g)];
    m.block(48.0, g, 900.0, by, Skin::Soil).block(1900.0, g, 6096.0, by, Skin::Soil);
    let under: Vec<(f32, f32)> = bowl.iter().map(|p| (p.0, p.1 + 12.0)).collect();
    m.ground(&under, by, Skin::Soil);
    strip(&mut m, &bowl, 13.0, Skin::Planks);
    m.set.paint((900, gi + 2, 1900, gi + 300), move |x, y| boards(x, y, &BRICK, 0.5, true));
    for (i, x) in [1090, 1400, 1710].into_iter().enumerate() {
        m.set.draw(x, gi + 150, move || graffiti(["WALL", "OF", "MOULD"][i], &STRAW, 0x3a1420, 5));
        m.lamp(x as f32, g + 60.0, 240.0, WARM, Steady);
    }
    coaster(&mut m, g);

    // The big wheel. Its cabins hang from the rim and stay upright.
    let hub = v2(2960.0, g - 262.0);
    m.set.draw(hub.x as i32, gi, || wheel_stand(270));
    let w = 0.11;
    m.toy(hub, (0.5, 0.5), Way::Spin(w), Steady, || big_wheel(440));
    for i in 0..8 {
        let r: &'static Ramp = [&CRIMSON, &TEAL, &STRAW, &BLUE][i % 4];
        m.toy(hub, (0.5, 0.05), Way::Orbit(214.0, w, i as f32 * TAU / 8.0), Steady, move || cabin(r));
    }
    m.lamp(hub.x, hub.y, 330.0, [0.56, 0.34, 0.24], Pulse(3.0));
    let s = &mut m.set;
    s.draw(430, gi, || tent(330, 236, &CRIMSON)).draw(190, gi, || tent(170, 130, &BLUE)).draw(3520, gi, || tent(210, 160, &TEAL)).draw(2290, gi, || carousel(230, 172));
    s.draw(2060, gi, || stall(120, &CRIMSON, 0)).draw(2500, gi, || stall(120, &STRAW, 3)).draw(3260, gi, || stall(116, &BLUE, 2)).draw(2130, gi - 26, || balloons(1)).draw(3330, gi - 26, || balloons(3)).draw(640, gi - 10, || balloons(5)).draw(2600, gi, || strength(190)).draw(2690, gi, || bin(&GREEN)).draw(3400, gi, || bench(76));
    s.draw(720, gi, || guidepost(&["TENTS", "RIDES", "EXIT"]));
    s.draw(2420, gi - 212, || truss(200, 10, &IRON)).draw(2330, gi - 170, || pipe(52, 5, &IRON, false)).draw(2510, gi - 170, || pipe(52, 5, &IRON, false));
    for x in [3684, 3816] {
        s.draw(x, gi - 32, || pipe(64, 4, &WOOD, false));
    }
    neon_sign(&mut m, 2420.0, g - 222.0, "SQUASH FAIR", 0xffc84a, 3, Steady);
    neon_sign(&mut m, 430.0, g - 250.0, "CIRCUS", 0xff6a8a, 2, Blink(2.4));
    // Bulbs on strings, from pole to pole.
    let (x0, x1, gap) = (1960, 3800, 184);
    m.set.paint((x0, gi - 176, x1, gi - 120), move |x, y| {
        let u = ((x - x0) % gap) as f32 / gap as f32;
        let sag = 4.0 * u * (1.0 - u) * 26.0;
        let d = y as f32 - (g - 170.0 + sag);
        let k = (x - x0) % 23;
        if (0.0..1.0).contains(&d) {
            0x3a2a3a
        } else if (9..13).contains(&k) && (1.0..6.0).contains(&d) {
            if d < 2.0 { 0x3a2a3a } else { lit([0xffd860, 0xff8a6a, 0x8ad8ff, 0xc8f07a][((x - x0) / 23 % 4) as usize], 255) }
        } else {
            0
        }
    });
    let pole = m.set.pic(|| pipe(172, 5, &WOOD, false));
    for i in 0..=(x1 - x0) / gap {
        let x = x0 + i * gap;
        m.set.put(pole, x, gi);
        m.lamp(x as f32 + gap as f32 * 0.5, g - 140.0, 190.0, [0.6, 0.44, 0.28], Steady);
    }
    // Hook a duck.
    m.block(3660.0, g - 32.0, 3670.0, g, Skin::Planks).block(3830.0, g - 32.0, 3840.0, g, Skin::Planks).pool(3670.0, 3830.0, g - 25.0, g, 0);
    for (x, up) in [(3690.0, 26.0), (3730.0, 26.0), (3770.0, 26.0), (3806.0, 26.0)] {
        m.prop("duck", x, g - up);
    }
    m.set.draw(3750, gi - 70, || sign("HOOK A DUCK", &BLUE, WHITE, 1)).draw(3750, gi - 86, || awning(150, &BLUE));
    for (x, y) in [(1500.0, 560.0), (2700.0, 640.0), (3900.0, 600.0)] {
        m.live(Sparks, v2(x, g - y), v2(0.0, -120.0), 1.0, 3.6 + x * 0.0004, 0);
    }
    m.prop("cannon", 690.0, g).prop("hay", 1960.0, g).prop("hay", 1960.0, g - 32.0).prop("mallet", 2600.0, g).prop("deck", 1400.0, g + 296.0).prop("ball", 2720.0, g).prop("box", 2160.0, g).prop("bowling", 3360.0, g).prop("tyre", 1300.0, g + 296.0).prop("firework", 3580.0, g).prop("firework", 3600.0, g);
    m.air.push(Air { k: AirK::Fireflies, n: 0.1, wind: 0.0, c: 0xffd070, inside: false });
    m.cast = vec![("pumpkin", -70.0, 0.0, false), ("melon", 10.0, 0.0, true), ("balloon", 40.0, 40.0, false)];
    m.card = Some(v2(2330.0, g - 100.0));
    m
}

fn wheel_stand(h: i32) -> Sprite {
    let w = h + 40;
    let mut p = pix(w, h);
    let c = w / 2;
    for k in 0..7 {
        p.line(c - 3 + k, 6, 4 + k, h, CRIMSON[1 + k as usize / 3]).line(c - 3 + k, 6, w - 10 + k, h, CRIMSON[1 + k as usize / 3]);
    }
    for y in [h / 3, h * 2 / 3] {
        p.rect(c - y / 2, y, y, 4, CRIMSON[2]).rect(c - y / 2, y, y, 1, CRIMSON[4]);
    }
    p.done()
}

/// A bell at the top and a pad at the bottom.
fn strength(h: i32) -> Sprite {
    let mut p = pix(48, h);
    p.grad(14, 18, 20, h - 30, &WHITEWASH, 0.9, 0.6, false).rect(14, 18, 2, h - 30, CRIMSON[2]).rect(32, 18, 2, h - 30, CRIMSON[2]).ball(24.0, 10.0, 10.0, 10.0, &BRASS).rect(4, h - 12, 40, 12, CRIMSON[2]).rect(4, h - 12, 40, 1, CRIMSON[4]).rect(16, h - 16, 16, 4, RUBBER[2]);
    for (i, y) in (28..h - 24).step_by(14).enumerate() {
        p.rect(18, y, 12, 7, lit([0xff5a4a, 0xff8a4a, 0xffc84a, 0xd8e05a, 0x8ae06a][(i * 5 / ((h as usize - 52) / 14 + 1)).min(4)], 200));
    }
    p.done()
}

fn coaster(m: &mut Map, g: f32) {
    let gi = g as i32;
    let y = move |x: f32| {
        let t = (x - 4020.0) / 1700.0;
        let low = 26.0 + 330.0 * (1.0 - t).max(0.0).powf(1.5);
        let hump = (((x - 4020.0) / 340.0 * TAU).cos() * 0.5 + 0.5) * (1.0 - t * 0.72);
        // The first drop is the big one.
        g - 24.0 - (low * 0.44 + 170.0 * hump * (1.0 - t * 0.3)).max(0.0)
    };
    let mut pts = vec![(3930.0, y(4020.0)), (4020.0, y(4020.0))];
    pts.extend((1..=50).map(|i| 4020.0 + i as f32 * 34.0).map(|x| (x, y(x))));
    pts.extend([(5800.0, g - 30.0), (5860.0, g - 60.0), (5890.0, g - 110.0), (5900.0, g - 170.0)]);
    strip(m, &pts, 9.0, Skin::Planks);
    let track = pts.clone();
    let top = (g - 400.0) as i32;
    m.set.paint((3930, top, 5900, gi), move |x, y| {
        let t = along(&track, x as f32) + 9.0;
        if (y as f32) < t {
            // The rail on top.
            return if y as f32 > t - 14.0 && y as f32 <= t - 12.0 { CRIMSON[3] } else { 0 };
        }
        let (u, v) = ((x - 3930).rem_euclid(64), (gi - y).rem_euclid(64));
        if u < 5 {
            ramp(&WHITEWASH, 0.62 - u as f32 * 0.1, x, y)
        } else if v < 3 {
            WHITEWASH[1]
        } else if (u - v).abs() < 2 || (u + v - 64).abs() < 2 {
            WHITEWASH[0]
        } else {
            0
        }
    });
    let top = y(4020.0) as i32;
    m.set.draw(3950, top, || pipe(66, 4, &IRON, false)).draw(4000, top, || pipe(66, 4, &IRON, false)).draw(3975, top - 56, || sign("THE GRATER", &CRIMSON, WHITE, 1)).draw(3916, gi, move || rungs(gi - top));
    for i in 0..9 {
        m.lamp(4000.0 + i as f32 * 220.0, y(4000.0 + i as f32 * 220.0) - 30.0, 170.0, [0.5, 0.34, 0.24], Steady);
    }
    m.fixed("deck", 3978.0, y(4020.0) - 1.0);
}
