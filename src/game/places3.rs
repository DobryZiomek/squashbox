//! Places with a past: a haunted manor, a castle under siege, a temple in the jungle and a volcano.

use super::maps::Map;
use super::places::*;
use super::places2::*;
use super::show::{Air, AirK, Beat::*, LiveK::*, Way};
use crate::art::{decor::*, decor2::*, decor3::*, decor4::*, scenery3};
use crate::audio::Sfx;
use crate::gfx::pix::pal::*;
use crate::gfx::pix::*;
use crate::gfx::terrain::Skin;
use crate::math::*;

pub const FIRE: [f32; 3] = [0.92, 0.58, 0.28];
pub const LAVA: [f32; 3] = [0.95, 0.42, 0.14];

/// Fills areas with stone and leaves the rooms in them empty.
pub fn carve(m: &mut Map, areas: &[R], rooms: &[R], s: Skin) {
    for &(x0, y0, x1, y1) in areas {
        let near: Vec<R> = rooms.iter().copied().filter(|r| r.0 < x1 && r.2 > x0 && r.1 < y1 && r.3 > y0).collect();
        let mut cuts: Vec<f32> = near.iter().flat_map(|r| [r.1, r.3]).chain([y0, y1]).filter(|y| (y0..=y1).contains(y)).collect();
        cuts.sort_by(f32::total_cmp);
        cuts.dedup();
        for w in cuts.windows(2) {
            let mut gaps: Vec<(f32, f32)> = near.iter().filter(|r| r.1 <= w[0] && r.3 >= w[1]).map(|r| (r.0, r.2)).collect();
            gaps.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut x = x0;
            for (l, r) in gaps {
                if l > x {
                    m.block(x, w[0], l, w[1], s);
                }
                x = x.max(r);
            }
            if x < x1 {
                m.block(x, w[0], x1, w[1], s);
            }
        }
    }
}

/// A torch on the wall and the light around it.
pub fn torch(m: &mut Map, x: f32, y: f32) {
    m.set.draw(x as i32, y as i32, wall_torch);
    m.lamp(x, y - 26.0, 220.0, FIRE, Flicker);
}

/// Three candles on a stand.
fn candle(m: &mut Map, x: f32, y: f32) {
    m.set.draw(x as i32, y as i32, candles);
    m.lamp(x, y - 48.0, 150.0, FIRE, Flicker);
}

/// Many candles on chains. It has fallen down before.
fn crown(m: &mut Map, x: f32, y: f32, w: i32, chain: i32) {
    m.toy(v2(x, y), (0.5, 0.0), Way::Swing(0.03, 5.0), Steady, move || chandelier(w, chain));
    m.lamp(x, y + chain as f32 + 20.0, 190.0 + w as f32, FIRE, Flicker);
}

/// A pumpkin with a light in it.
fn lit_jack(m: &mut Map, x: f32, y: f32, d: i32, seed: i32) {
    m.set.draw(x as i32, y as i32, move || jack(d, seed));
    m.lamp(x, y - d as f32 * 0.4, 70.0 + d as f32, [0.8, 0.44, 0.14], Flicker);
}

/// Teeth on top of a wall. Only those at the ends are in the way, the others stand further back.
fn battlements(m: &mut Map, x0: f32, x1: f32, y: f32, s: Skin) {
    m.block(x0, y - 24.0, x0 + 20.0, y, s).block(x1 - 20.0, y - 24.0, x1, y, s);
    let (a, b, yi) = (x0 as i32, x1 as i32, y as i32);
    let n = ((b - a + 20) / 46).max(2);
    m.set.paint((a, yi - 26, b, yi), move |x, y| {
        let u = (x - a) * (n * 2 - 1) / (b - a);
        if y < yi - 8 && u % 2 == 1 { 0 } else if y < yi - 24 || y >= yi - 8 && y < yi - 6 && u % 2 == 1 { ASHLAR[4] } else { ashlar(x, y, &ASHLAR, 0.72) }
    });
}

/// A flag on a pole, seen from the side.
fn pennant(r: &Ramp) -> Sprite {
    let mut p = Pix::new(66, 96, Mat::Wood);
    p.tube(0, 0, 4, 96, &WOOD, false);
    for x in 0..60 {
        let wave = ((x as f32 * 0.16).sin() * 3.0 * x as f32 / 60.0) as i32;
        let half = 17 - x / 4;
        for y in -half..=half {
            p.dot(4 + x, 20 + y + wave, ramp(r, 0.62 + (x as f32 * 0.16).cos() * 0.24, x, y));
        }
    }
    p.ball(2.0, 2.0, 3.0, 3.0, &BRASS);
    p.done()
}

fn flag(m: &mut Map, x: f32, y: f32, r: &'static Ramp) {
    m.toy(v2(x, y), (0.03, 1.0), Way::Swing(0.02, 2.6), Steady, move || pennant(r));
}

// ---- the manor ---------------------------------------------------------------------------

pub fn manor() -> Map {
    let (g, by) = (1800.0, 2496.0);
    let gi = g as i32;
    let mut m = Map::new(v2(5888.0, by), g, v2(1690.0, g - 100.0), scenery3::haunted);
    (m.ambient, m.ambience, m.room, m.temp) = ([0.56, 0.6, 0.82], Sfx::Dusk, 0.22, 8.0);
    m.ends(Skin::Rock);
    let west = [(48.0, g - 300.0), (190.0, g - 276.0), (330.0, g - 70.0), (470.0, g)];
    m.ground(&west, by, Skin::Swamp);
    // Old passages lead from the crypt and from an open grave to the cellar of the house.
    let low = g + 184.0;
    carve(&mut m, &[(470.0, g, 3488.0, low)], &[(470.0, g, 540.0, g + 64.0), (1030.0, g, 1122.0, g + 64.0), (470.0, g + 64.0, 2272.0, low), (2272.0, g, 3488.0, low)], Skin::Swamp);
    m.block(470.0, low, 3488.0, low + 26.0, Skin::Cobble).block(470.0, low + 26.0, 3488.0, by, Skin::Swamp);
    let east = [(3488.0, g), (4150.0, g), (4230.0, g + 44.0), (4360.0, g + 112.0), (4760.0, g + 126.0), (4920.0, g + 60.0), (5000.0, g), (5380.0, g - 14.0), (5560.0, g - 110.0), (5840.0, g - 270.0)];
    m.ground(&east, by, Skin::Swamp);
    m.pool(4152.0, 4998.0, g + 22.0, g + 130.0, 3);
    let far = move |x: f32| along(&east, x);

    // Who lies here can't sleep.
    let s = &mut m.set;
    s.draw(505, gi + 2, || crypt(170, 150)).draw(1560, gi, || gate(190, "HOLLOW HILL"));
    for (i, x) in [636, 700, 772, 846, 930, 1210, 1280, 1356].into_iter().enumerate() {
        s.draw(x, gi + 2, move || tombstone(i as i32 * 3 % 4, i as i32));
    }
    let bars = s.pic(|| iron_fence(120));
    for x in [1410, 1716, 1836, 1956, 2076, 3580, 3700, 4040] {
        s.put(bars, x, gi + 2);
    }
    s.draw(1168, gi + 3, || heap(80, 30, &BROWN, 2)).draw(980, gi, || coffin(false));
    for (x, w, h, sd) in [(250, 130, 160, 4), (808, 150, 190, 1), (1452, 120, 150, 6), (2130, 150, 180, 3), (3860, 190, 220, 9), (5110, 150, 190, 5), (5460, 140, 170, 8), (5700, 120, 140, 2)] {
        let y = if x < 470 { along(&west, x as f32) } else { far(x as f32) } as i32;
        s.draw(x, y + 5, move || dead_tree(w, h, sd));
    }
    // Nobody sits on it, and there is no wind.
    m.toy(v2(3908.0, g - 128.0), (0.5, 0.0), Way::Swing(0.34, 3.0), Steady, || tyre_swing(84));
    catacombs(&mut m, g, low);
    mansion(&mut m, g, low);

    // The bog, and whoever cooks there.
    let s = &mut m.set;
    for (i, x) in [4120, 4180, 4920, 5030].into_iter().enumerate() {
        s.draw(x, far(x as f32) as i32 + 4, move || reeds(44, 56 + i as i32 * 5, i as i32));
    }
    s.draw(5230, gi - 4, hag_hut).draw(5060, gi, || cauldron(0x8af060)).draw(3620, gi, well).draw(4000, gi, || guidepost(&["BOG", "NO WAY OUT"])).draw(5362, gi - 10, || preserves(70, 60, 3));
    m.lamp(5060.0, g - 60.0, 230.0, [0.4, 0.85, 0.3], Pulse(3.0)).lamp(5226.0, g - 92.0, 170.0, FIRE, Flicker);
    m.live(Smoke, v2(5270.0, g - 196.0), v2(40.0, -120.0), 7.0, 6.0, 0x6a6a78);
    m.live(Bubbles, v2(5060.0, g - 56.0), v2(6.0, -90.0), 5.0, 3.4, 0x9af070).live(Steam, v2(5062.0, g - 62.0), v2(16.0, -110.0), 6.0, 4.0, 0x9ad890);
    for (i, x) in [4300.0, 4460.0, 4590.0, 4730.0, 4860.0].into_iter().enumerate() {
        m.live(Bubbles, v2(x, g + 100.0), v2(0.0, -80.0), 5.0, 3.0 + i as f32 * 0.7, 0xb8f090);
    }
    for (x, h, i) in [(4080.0, 34, 0), (4104.0, 22, 1), (4968.0, 30, 2), (5150.0, 26, 3), (5400.0, 38, 4), (5426.0, 24, 5)] {
        m.set.draw(x as i32, far(x) as i32 + 4, move || mushroom(h, if i % 2 == 0 { &TEAL } else { &VIOLET }, 170));
        m.lamp(x, far(x) - h as f32 * 0.7, 60.0 + h as f32, if i % 2 == 0 { [0.2, 0.5, 0.42] } else { [0.4, 0.26, 0.6] }, Pulse(6.0));
    }
    for (i, (x, d)) in [(604.0, 26), (890.0, 22), (1486.0, 34), (1634.0, 34), (1900.0, 26), (2196.0, 38), (3560.0, 38), (3780.0, 24), (4968.0, 28), (5300.0, 34)].into_iter().enumerate() {
        lit_jack(&mut m, x, far(x.max(3488.0)) + 1.0, d, i as i32 % 7);
    }
    post(&mut m, 1790.0, g, 132);
    post(&mut m, 2030.0, g, 132);
    m.lamp(505.0, g - 50.0, 150.0, [0.3, 0.5, 0.75], Pulse(5.0));

    // Company.
    for (x, y, go, s, n) in [(700.0, 90.0, v2(520.0, -40.0), 17.0, 0), (1900.0, 130.0, v2(-330.0, 50.0), 13.0, 1), (4240.0, 100.0, v2(640.0, -30.0), 19.0, 2)] {
        m.toy(v2(x, g - y), (0.5, 0.5), Way::Glide(go, s), Steady, move || ghost(n));
    }
    for (x, y, r, w, up) in [(2856.0, 760.0, 150.0, 0.9, true), (2856.0, 700.0, 210.0, -0.7, false), (2900.0, 660.0, 260.0, 0.6, true), (560.0, 250.0, 120.0, -0.9, true), (3900.0, 330.0, 170.0, 0.8, false)] {
        m.toy(v2(x, g - y), (0.5, 0.5), Way::Orbit(r, w, y * 0.01), Steady, move || bat(up));
    }
    m.prop("shovel", 1210.0, g).prop("lantern", 960.0, g).prop("scythe", 1350.0, g).prop("cart", 2040.0, g).prop("log", 4060.0, g).prop("bucket", 3660.0, g).prop("crate", 5130.0, g).prop("pitchfork", 3770.0, g);
    m.air.push(Air { k: AirK::Fireflies, n: 0.14, wind: 0.0, c: 0xa0f08a, inside: false });
    m.air.push(Air { k: AirK::Leaves, n: 0.14, wind: 60.0, c: 0x8a5a34, inside: false });
    m.cast = vec![("pumpkin", -64.0, 0.0, false), ("lantern", -22.0, 0.0, false), ("cuke", 52.0, 0.0, true)];
    m.card = Some(v2(1560.0, g - 100.0));
    m
}

fn catacombs(m: &mut Map, g: f32, low: f32) {
    let (gi, y) = (g as i32, low as i32);
    let wall = move |x: i32, y: i32| {
        // Niches with those who have been here longest.
        let (u, v) = ((x - 560).rem_euclid(150), y - gi - 92);
        if x >= 560 && x < 2200 && (0..64).contains(&u) && (0..58).contains(&v) {
            return if v > 54 || u < 2 { ASHLAR[1] } else { dim(ashlar(x, y, &DARKROCK, 0.5), 0.5 + v as f32 * 0.004) };
        }
        ashlar(x, y, &ASHLAR, 0.44 - noise2(x as f32 * 0.02, y as f32 * 0.03, 2503) * 0.16)
    };
    let light = [0.34, 0.36, 0.46];
    room(m, (470.0, g + 64.0, 2272.0, low), light, 0, wall);
    for (x0, x1) in [(470.0, 540.0), (1030.0, 1122.0)] {
        room(m, (x0, g, x1, g + 64.0), light, 0, |x, y| rough(x, y, &BROWN, 0.5));
    }
    let s = &mut m.set;
    s.draw(505, y, || rungs(180)).draw(1290, y, || coffin(true)).draw(1660, y, || tombstone(3, 5)).draw(2010, y, || coffin(false)).draw(2060, y, || coffin(false)).draw(486, gi + 92, || cobweb(26)).draw(2256, gi + 92, || cobweb(26)).draw(1790, y, || gibbet(20));
    for i in 0..11 {
        // Somebody has put them in order.
        let x = 592 + i * 150;
        if i % 3 != 1 {
            s.draw(x, gi + 148, move || skull(i));
        }
    }
    for x in [660.0, 960.0, 1410.0, 1710.0, 2160.0] {
        torch(m, x, g + 130.0);
    }
    m.toy(v2(1500.0, low - 40.0), (0.5, 0.5), Way::Glide(v2(-420.0, 0.0), 15.0), Blink(8.0), || ghost(3));
    m.toy(v2(700.0, low), (0.5, 1.0), Way::Glide(v2(260.0, 0.0), 6.0), Steady, rat);
    for (x, e) in [(800.0, 2.6), (1240.0, 3.4), (1580.0, 2.9), (1920.0, 3.8)] {
        m.live(Drip, v2(x, g + 66.0), v2(0.0, low - g - 66.0), 1.0, e, 0x7a92a8);
    }
    m.prop("lantern", 1080.0, low).prop("barrel", 1860.0, low).prop("pickaxe", 900.0, low);
}

/// It can walk away whenever it wants to.
fn hag_hut() -> Sprite {
    let mut p = Pix::new(170, 196, Mat::Wood);
    // Two legs with claws.
    for x in [54, 104] {
        p.line(x, 136, x - 8, 164, STRAW[1]).line(x + 1, 136, x - 7, 164, STRAW[2]).line(x + 2, 136, x - 6, 164, STRAW[3]).line(x - 8, 164, x, 190, STRAW[1]).line(x - 7, 164, x + 1, 190, STRAW[2]).line(x - 6, 164, x + 2, 190, STRAW[3]);
        for d in [-11, 0, 12] {
            p.line(x, 188, x + d, 195, STRAW[2]).line(x + 1, 188, x + d + 1, 195, STRAW[1]);
        }
    }
    p.poly_shade(&[(34.0, 74.0), (138.0, 68.0), (132.0, 138.0), (42.0, 140.0)], |x, y| boards(x, y, &BROWN, 0.72, true));
    p.poly_shade(&[(8.0, 86.0), (30.0, 56.0), (70.0, 8.0), (88.0, 0.0), (112.0, 34.0), (164.0, 80.0), (138.0, 78.0), (40.0, 84.0)], |x, y| {
        let row = (y + x / 12) / 7;
        ramp(&PLUM, 0.62 - (y + x / 12).rem_euclid(7) as f32 * 0.06 + (hash2((x + row * 5) / 9, row, 2527) - 0.5) * 0.3, x, y)
    });
    // A crooked chimney, a lit window and a door that is a little too low.
    p.poly_shade(&[(116.0, 10.0), (132.0, 6.0), (136.0, 54.0), (118.0, 40.0)], |x, y| bricks(x, y, &STONE, 0.8));
    p.disc(60.0, 104.0, 15.0, 15.0, WOOD[1]).disc(60.0, 104.0, 12.0, 12.0, lit(0xffc46a, 230)).rect(59, 92, 2, 24, WOOD[1]).rect(48, 103, 24, 2, WOOD[1]);
    p.poly_shade(&[(90.0, 100.0), (100.0, 92.0), (112.0, 98.0), (114.0, 138.0), (92.0, 139.0)], |x, y| boards(x, y, &WOOD, 0.46, false)).rect(108, 118, 3, 3, BRASS[3]);
    p.done()
}

/// What is left of a clever head.
fn skull(n: i32) -> Sprite {
    let mut p = Pix::new(20, 18, Mat::Wood);
    p.ball(10.0, 9.0, 9.5, 8.5, &BONE).disc(6.5, 9.0, 2.2, 2.6, INK).disc(13.5, 9.0, 2.2, 2.6, INK).rect(9, 12, 2, 2, BONE[0]);
    for x in (5..16).step_by(2 + n as usize % 2) {
        p.rect(x, 15, 1, 2, BONE[0]);
    }
    p.rect(9, 0, 2, 3, BONE[1]);
    p.done()
}

/// The house on the hill, without its front.
fn mansion(m: &mut Map, g: f32, low: f32) {
    let (gi, li) = (g as i32, low as i32);
    let (x0, x1) = (2240.0, 3520.0);
    let (f1, f2, t1) = (g - 156.0, g - 312.0, g - 476.0);
    let wall = Skin::Ashlar;
    m.block(x0, f2 + 2.0, x0 + 32.0, g - 92.0, wall).block(x1 - 32.0, f2 + 2.0, x1, g - 92.0, wall);
    m.block(2272.0, g, 2612.0, g + 16.0, Skin::Planks).block(2612.0, g, 3096.0, g + 16.0, Skin::Carpet).block(3096.0, g, 3390.0, g + 16.0, Skin::Planks).block(3458.0, g, 3488.0, g + 16.0, Skin::Planks);
    m.block(2272.0, f1, 2612.0, f1 + 14.0, Skin::Planks).block(3096.0, f1, 3488.0, f1 + 14.0, Skin::Planks);
    m.block(2272.0, f2, 3398.0, f2 + 14.0, Skin::Planks).block(3462.0, f2, 3488.0, f2 + 14.0, Skin::Planks);
    for (l, r) in [(2598.0, 2612.0), (3096.0, 3110.0)] {
        m.block(l, f2 + 14.0, r, f1 - 88.0, Skin::Planks).block(l, f1 + 14.0, r, g - 88.0, Skin::Planks);
    }
    // Two steep roofs, and a tower between them.
    let mid = 2856.0;
    m.block(2690.0, g - 640.0, 2708.0, f2 - 84.0, wall).block(3004.0, g - 640.0, 3022.0, f2 - 84.0, wall);
    m.block(2708.0, t1, 2920.0, t1 + 12.0, Skin::Planks).block(2984.0, t1, 3004.0, t1 + 12.0, Skin::Planks);
    for k in [-1.0, 1.0] {
        let e = |x: f32| mid + k * x;
        m.poly(&[(e(700.0), f2 + 4.0), (e(152.0), f2 - 208.0), (e(152.0), f2 - 184.0), (e(672.0), f2 + 16.0)], Skin::Shingle);
        m.poly(&[(e(192.0), g - 632.0), (e(0.0), g - 868.0), (e(0.0), g - 840.0), (e(168.0), g - 632.0)], Skin::Shingle);
    }
    let (mi, a, t) = (mid as i32, f2 as i32, (g - 840.0) as i32);
    m.set.paint((2230, a - 196, 2708, a), move |x, y| if (y - a + 196) * 520 > (2704 - x) * 200 { boards(x, y, &BROWN, 0.44, true) } else { 0 });
    m.set.paint((3004, a - 196, 3482, a), move |x, y| if (y - a + 196) * 520 > (x - 3008) * 200 { boards(x, y, &BROWN, 0.44, true) } else { 0 });
    m.set.paint((2690, t, 3022, gi - 640), move |x, y| if (x - mi).abs() * 208 < (y - t) * 168 { boards(x, y, &DARKROCK, 0.7, false) } else { 0 });
    let dusk = [0.4, 0.38, 0.5];
    m.lit_room(2330.0, f2 - 130.0, 2700.0, f2, dusk).lit_room(3012.0, f2 - 130.0, 3390.0, f2, dusk);
    room(m, (2708.0, g - 640.0, 3004.0, f2), dusk, 0, |x, y| ashlar(x, y, &DARKROCK, 0.72));

    // The great hall.
    let light = [0.5, 0.42, 0.46];
    room(m, (2598.0, f2 + 14.0, 3110.0, g), light, WOOD[1], move |x, y| if y > gi - 70 { boards(x, y, &WOOD, 0.5, false) } else if y > gi - 74 { WOOD[3] } else { paper(x, y, &PLUM, 2, 0.5) });
    let s = &mut m.set;
    s.draw(2760, gi, || organ(200, 190)).draw(2990, gi, fireplace).draw(2634, gi, armour).draw(3072, gi, armour).draw(2896, gi, || clock(false));
    for (i, (x, y)) in [(2650, 210), (2900, 170), (2960, 200), (3030, 160), (3064, 230)].into_iter().enumerate() {
        s.draw(x, gi - y + 28, move || portrait(i as i32));
    }
    s.draw(2990, gi - 76, || painting(46, 34, 6));
    m.toy(v2(2896.0, g - 58.0), (0.5, 0.0), Way::Swing(0.2, 1.8), Steady, pendulum);
    crown(m, 2866.0, f2 + 14.0, 190, 44);
    m.live(Flame, v2(2990.0, g - 12.0), V2::ZERO, 9.0, 1.0, 0);
    m.lamp(2990.0, g - 26.0, 190.0, FIRE, Flicker);
    m.prop("sofa", 2940.0, g).prop("chair", 2820.0, g);

    // The library, and a bedroom that has been empty for a hundred years.
    room(m, (2272.0, f1 + 14.0, 2598.0, g), light, WOOD[1], |x, y| paper(x, y, &GREEN, 3, 0.42));
    room(m, (2272.0, f2 + 14.0, 2598.0, f1), dusk, WOOD[1], |x, y| paper(x, y, &BLUE, 1, 0.5));
    let (s, y) = (&mut m.set, f1 as i32);
    s.draw(2312, gi, || bookcase(66, 116, 3)).draw(2386, gi, || bookcase(66, 116, 8)).draw(2572, gi, || bookcase(46, 116, 5)).draw(2490, gi - 56, || window(44, 60, &WOOD, Pane::Lit(0x8aa4d8), 4));
    s.draw(2350, y, || bed(124, &PLUM)).draw(2350, y - 66, || portrait(7)).draw(2452, y - 34, || window(48, 62, &WOOD, Pane::Lit(0x8aa4d8), 7)).draw(2536, y, wardrobe).draw(2288, y - 102, || cobweb(34)).draw(2576, y - 104, || cobweb(26));
    candle(m, 2434.0, g);
    m.toy(v2(2420.0, f1 - 46.0), (0.5, 0.5), Way::Glide(v2(110.0, -8.0), 9.0), Blink(11.0), || ghost(5));
    m.prop("table", 2494.0, g).prop("chair", 2540.0, g).prop("jar", 2480.0, g - 32.0).prop("chair", 2492.0, f1);

    // Dinner has been ready since 1862. The owner sleeps upstairs, by day.
    room(m, (3110.0, f1 + 14.0, 3488.0, g), light, WOOD[1], move |x, y| if y > gi - 44 { boards(x, y, &WOOD, 0.5, false) } else { paper(x, y, &CRIMSON, 2, 0.46) });
    room(m, (3110.0, f2 + 14.0, 3488.0, f1), dusk, 0, |x, y| ashlar(x, y, &DARKROCK, 0.8));
    let s = &mut m.set;
    s.draw(3250, gi, || feast(210)).draw(3190, gi - 78, || portrait(9)).draw(3310, gi - 78, || portrait(10)).draw(3470, gi, || pot_plant(2));
    s.draw(3160, y, || coffin(true)).draw(3240, y, || coffin(false)).draw(3420, y, || organ(100, 110)).draw(3330, y - 20, || stained(54, 96, 3)).draw(3126, y - 102, || cobweb(30));
    crown(m, 3250.0, f1 + 14.0, 110, 6);
    candle(m, 3290.0, f1);
    candle(m, 3200.0, f1);
    m.prop("chair", 3130.0, g).prop_left("chair", 3370.0, g);

    // Under the roof.
    let s = &mut m.set;
    s.draw(2450, a, || stock(120, 46, 4)).draw(2560, a, || shelf(60, 3)).draw(2640, a, || jack(36, 2)).draw(3080, a, || stock(90, 60, 7)).draw(3180, a, || portrait(12)).draw(3260, a, sacks).draw(2724, a - 124, || cobweb(34));
    s.draw(mi, gi - 520, || crate::art::decor5::big_clock(96)).draw(mi, gi - 860, vane).draw(2752, t1 as i32, bells);
    m.lamp(mid, g - 566.0, 210.0, [0.75, 0.6, 0.36], Steady).lamp(2600.0, f2 - 40.0, 150.0, FIRE, Flicker).lamp(3130.0, f2 - 40.0, 150.0, FIRE, Flicker);
    m.prop("box", 2400.0, f2).prop("chair", 2520.0, f2).prop("ball", 3230.0, f2).prop("bell", 2820.0, t1).prop("mattress", 3330.0, f2).prop("lantern", 2752.0, f2);

    // The cellar.
    room(m, (2272.0, g + 16.0, 3488.0, low), [0.42, 0.4, 0.44], 0, |x, y| ashlar(x, y, &ASHLAR, 0.5));
    room(m, (3390.0, g, 3458.0, g + 16.0), [0.42, 0.4, 0.44], 0, |x, y| ashlar(x, y, &ASHLAR, 0.5));
    let s = &mut m.set;
    s.draw(2290, li, || archway(70, 124, &ASHLAR, 0x1a1620)).draw(2420, li, || barrel_rack(3, 2)).draw(2600, li, || preserves(130, 100, 7)).draw(2760, li, || lab_table(150, 3)).draw(2760, li - 70, || shelf(110, 6)).draw(2900, li, || cauldron(0xc070f0)).draw(3010, li, || specimen(118, 0x6ae08a, 1)).draw(3070, li, || specimen(118, 0xe0a04a, 2)).draw(3210, li, || preserves(130, 100, 9)).draw(3424, li, || rungs(168)).draw(2680, gi + 46, || cobweb(30)).draw(3472, gi + 46, || cobweb(26));
    m.lamp(2900.0, low - 60.0, 210.0, [0.62, 0.32, 0.82], Pulse(2.6)).lamp(3040.0, low - 60.0, 170.0, [0.36, 0.6, 0.34], Pulse(4.0));
    m.live(Bubbles, v2(2900.0, low - 56.0), v2(-4.0, -70.0), 4.0, 3.0, 0xd8a0f8);
    for x in [2500.0, 2690.0, 3130.0, 3330.0] {
        torch(m, x, g + 86.0);
    }
    m.prop("barrel", 2520.0, low).prop("keg", 2560.0, low).prop("crate", 3320.0, low).prop("coil", 2834.0, low);
}

/// Bells in a frame.
fn bells() -> Sprite {
    let mut p = Pix::new(72, 96, Mat::Metal);
    p.tube(2, 6, 6, 90, &WOOD, false).tube(64, 6, 6, 90, &WOOD, false).tube(0, 0, 72, 8, &WOOD, true);
    for (x, y, r) in [(24, 8, 13), (48, 8, 10)] {
        for k in 0..r * 2 {
            let half = 3 + (k * k) * (r - 3) / (4 * r * r);
            p.grad(x - half, y + k, half * 2, 1, &BRASS, 0.9, 0.3, false);
        }
        p.rect(x - r, y + r * 2, r * 2, 3, BRASS[1]).ball(x as f32, (y + r * 2 + 4) as f32, 3.0, 3.0, &IRON);
    }
    p.done()
}

// ---- the castle --------------------------------------------------------------------------

pub fn castle() -> Map {
    let (g, by) = (1900.0, 2688.0);
    let gi = g as i32;
    let mut m = Map::new(v2(6144.0, by), g, v2(2480.0, g - 100.0), scenery3::kingdom);
    (m.ambient, m.ambience, m.room, m.temp) = ([1.0, 0.98, 0.95], Sfx::Birds, 0.1, 17.0);
    m.ends(Skin::Rock);
    let west = [(48.0, g - 190.0), (260.0, g - 160.0), (480.0, g - 24.0), (620.0, g), (1560.0, g)];
    m.ground(&west, by, Skin::Soil);
    m.block(1560.0, g + 250.0, 1960.0, by, Skin::Rock).pool(1560.0, 1960.0, g + 40.0, g + 250.0, 0);
    // A drawbridge that somebody has thrown stones at.
    m.block(1560.0, g, 1714.0, g + 10.0, Skin::Planks).block(1788.0, g, 1960.0, g + 10.0, Skin::Planks);
    let deep = g + 236.0;
    let trap = (3289.0, g, 3430.0, g + 70.0);
    let cells = [(2560.0, g, 2630.0, g + 70.0), trap, (2300.0, g + 70.0, 3640.0, deep)];
    carve(&mut m, &[(2220.0, g, 2860.0, g + 26.0)], &cells, Skin::Cobble);
    carve(&mut m, &[(2892.0, g, 3728.0, g + 26.0)], &cells, Skin::Carpet);
    carve(&mut m, &[(1960.0, g, 2220.0, g + 26.0), (2860.0, g, 2892.0, g + 26.0), (3728.0, g, 4160.0, g + 26.0), (1960.0, g + 26.0, 4160.0, by)], &cells, Skin::Ashlar);
    m.block(4160.0, g + 280.0, 4860.0, by, Skin::Rock).pool(4160.0, 4860.0, g + 40.0, g + 280.0, 0);
    let east = [(4860.0, g), (5480.0, g), (5680.0, g - 50.0), (5880.0, g - 170.0), (6096.0, g - 210.0)];
    m.ground(&east, by, Skin::Soil);

    camp(&mut m, g);
    gatehouse(&mut m, g);
    keep(&mut m, g);
    dungeon(&mut m, g, deep, trap);

    // Where the knights practise.
    let s = &mut m.set;
    let far = |x: i32| along(&east, x as f32) as i32 + 3;
    for (i, x) in [4950, 5310, 5790, 6010].into_iter().enumerate() {
        s.draw(x, far(x) + 2, move || tree(170 + i as i32 * 12, 190 + i as i32 * 10, &GREEN, i as u64 + 31));
    }
    s.draw(5090, gi, || tent(200, 150, &BLUE)).draw(5210, gi, || arms(90, 4)).draw(5420, gi, || target(62)).draw(5500, gi, || target(62)).draw(5580, far(5580) - 2, || hay_stack()).draw(5160, gi - 110, || bunting(196)).draw(4900, gi + 2, || reeds(40, 60, 3)).draw(5700, far(5700) + 3, || fence(160, &WOOD));
    s.draw(4300, gi + 46, || lilies(130, 1)).draw(4640, gi + 46, || lilies(150, 2)).draw(1600, gi + 252, || reeds(40, 150, 5)).draw(4200, gi + 282, || reeds(44, 170, 6)).draw(4810, gi + 282, || reeds(44, 150, 7));
    for (x, y, go, s) in [(4300.0, 150.0, v2(420.0, 30.0), 21.0), (4700.0, 210.0, v2(-460.0, -20.0), 26.0), (1640.0, 150.0, v2(240.0, 40.0), 15.0)] {
        m.toy(v2(x, g + y), (0.5, 0.5), Way::Glide(go, s), Steady, || fish(&ORANGE));
    }
    m.prop("duck", 4420.0, g + 44.0).prop("duck", 4470.0, g + 44.0).prop("boat", 4700.0, g + 52.0).prop("hay", 5360.0, g).prop("hay", 5360.0, g - 32.0).prop("spear", 5240.0, g).prop("crossbow", 5140.0, g).prop("scythe", 5650.0, g - 32.0);
    let s = &mut m.set;
    let (a, b) = (s.pic(|| tufts(70, 18, &GREEN, &[0xf07c8c, 0xf4f1e4, 0xffd75e], 1)), s.pic(|| tufts(60, 14, &GREEN, &[], 2)));
    for (i, x) in [90, 330, 560, 700, 1010, 1290, 1490, 4960, 5280, 5400, 5640, 5820, 5960].into_iter().enumerate() {
        let y = if x < 1560 { along(&west, x as f32) } else { along(&east, x as f32) } as i32;
        s.put(if i % 2 == 0 { a } else { b }, x, y + 3);
        if i % 3 == 0 {
            s.front(b, x + 40, if x < 1560 { along(&west, x as f32 + 40.0) } else { along(&east, x as f32 + 40.0) } as i32 + 2);
        }
    }
    for (x, y, r, w) in [(3990.0, 900.0, 160.0, 0.5), (3990.0, 960.0, 230.0, -0.4), (1200.0, 480.0, 130.0, 0.6)] {
        m.toy(v2(x, g - y), (0.5, 0.5), Way::Orbit(r, w, 0.0), Steady, || gull(true));
    }
    m.cast = vec![("melon", -66.0, 0.0, false), ("luffa", 54.0, 0.0, true), ("barrel", 106.0, 0.0, false)];
    m.card = Some(v2(2400.0, g - 110.0));
    m
}

/// They have been waiting outside for quite a while.
fn camp(m: &mut Map, g: f32) {
    let gi = g as i32;
    let s = &mut m.set;
    s.draw(90, gi - 176, || tree(170, 200, &GREEN, 21)).draw(330, gi - 92, || tree(190, 220, &GREEN, 22));
    s.draw(560, gi - 4, || tent(190, 140, &CRIMSON)).draw(740, gi, || tent(150, 116, &STRAW)).draw(860, gi, campfire).draw(964, gi, || arms(100, 1)).draw(1180, gi, trebuchet).draw(1040, gi, || heap(70, 34, &STONE, 3)).draw(1500, gi, || pickets(110)).draw(660, gi - 40, || shield(&CRIMSON)).draw(450, gi - 30, || guidepost(&["CASTLE", "HOME"]));
    m.live(Flame, v2(860.0, g - 16.0), V2::ZERO, 9.0, 1.0, 0).live(Smoke, v2(862.0, g - 60.0), v2(40.0, -170.0), 9.0, 7.0, 0x9a98a0);
    m.lamp(860.0, g - 24.0, 190.0, FIRE, Flicker);
    flag(m, 640.0, g, &CRIMSON);
    flag(m, 1420.0, g, &CRIMSON);
    m.prop("cannon", 1380.0, g).prop("cannonball", 1322.0, g).prop("cannonball", 1304.0, g).prop("cannonball", 1313.0, g - 15.0).prop("keg", 1450.0, g).prop("barrel", 806.0, g).prop("log", 910.0, g).prop("spear", 1020.0, g).prop("crate", 700.0, g).prop("ladder", 1536.0, g);
}

/// Whoever comes in passes below three holes in the ceiling.
fn gatehouse(m: &mut Map, g: f32) {
    let gi = g as i32;
    let (x0, x1, up, top) = (1960.0, 2220.0, g - 176.0, g - 470.0);
    let gate = (x0, g - 150.0, x1, g);
    let chamber = (2000.0, g - 320.0, 2180.0, up);
    let mut holes = vec![gate, chamber, (2180.0, up - 88.0, x1, up), (2000.0, g - 450.0, 2180.0, g - 340.0), (2130.0, g - 340.0, 2180.0, g - 320.0), (2004.0, top, 2060.0, g - 450.0)];
    for x in [2024.0, 2078.0] {
        holes.push((x, up, x + 26.0, g - 150.0));
    }
    carve(m, &[(x0, top, x1, g)], &holes, Skin::Ashlar);
    battlements(m, x0 - 12.0, x1 + 12.0, top, Skin::Ashlar);
    m.block(x0 - 12.0, top, x0, top + 14.0, Skin::Ashlar).block(x1, top, x1 + 12.0, top + 14.0, Skin::Ashlar);
    let stone = |x: i32, y: i32| ashlar(x, y, &ASHLAR, 0.56);
    let light = [0.6, 0.56, 0.54];
    room(m, gate, [0.66, 0.62, 0.6], 0, stone);
    for h in &holes[1..] {
        room(m, *h, light, 0, stone);
    }
    let (s, u) = (&mut m.set, up as i32);
    s.draw(2090, gi, || archway(110, 136, &ASHLAR, 0x2a2430)).draw(2090, gi - 66, || portcullis(82, 50)).draw(2160, u, || rungs(186)).draw(2126, u, || arms(44, 2)).draw(2090, u - 62, || banner(70, &CRIMSON, 1)).draw(2024, u - 40, || window(26, 54, &STONE, Pane::Sky, 2)).draw(2084, gi - 340, || stock(80, 50, 3)).draw(2090, gi - 392, || shield(&BLUE));
    torch(m, 1996.0, g - 80.0);
    torch(m, 2188.0, g - 80.0);
    torch(m, 2120.0, up - 62.0);
    flag(m, 2090.0, top, &CRIMSON);
    // A walk of wood along the inside of the wall.
    m.block(x1, up, 2420.0, up + 10.0, Skin::Planks);
    for x in [2300, 2408] {
        m.set.draw(x, gi, || pipe(166, 8, &WOOD, false));
    }
    m.set.draw(2380, gi, || crate::art::decor::rungs(166)).draw(2320, u, || railing(190, &WOOD));
    m.prop("firebottle", 2064.0, up).prop("lavabomb", 2118.0, up).prop("jar", 2160.0, up).prop("cannonball", 2240.0, up).prop("crossbow", 2350.0, up).prop("cannon", 2140.0, top);
}

fn keep(m: &mut Map, g: f32) {
    let gi = g as i32;
    let s = &mut m.set;
    // The yard.
    s.draw(2720, gi, well).draw(2470, gi, || stall(120, &BLUE, 0)).draw(2800, gi, pillory).draw(2664, gi, || hay_stack()).draw(2380, gi, sacks).draw(2841, gi - 108, || banner(100, &BLUE, 1)).draw(2595, gi + 70, || rungs(104));
    m.prop("barrel", 2264.0, g).prop("barrel", 2296.0, g).prop("barrel", 2280.0, g - 38.0).prop("bucket", 2680.0, g).prop("hay", 2524.0, g).prop("mallet", 2430.0, g);

    let (x0, x1, top) = (2860.0, 3760.0, g - 470.0);
    let (up, roof) = (g - 306.0, g - 450.0);
    let hall = (2892.0, g - 290.0, 3728.0, g);
    let (left, right) = ((2892.0, roof, 3290.0, up), (3310.0, roof, 3728.0, up));
    let holes = [hall, left, right, (x0, g - 104.0, 2892.0, g), (3728.0, g - 104.0, x1, g), (2900.0, up, 2964.0, g - 290.0), (3290.0, up - 92.0, 3310.0, up), (3728.0, up - 92.0, x1, up), (3656.0, top, 3720.0, roof)];
    carve(m, &[(x0, top, x1, g)], &holes, Skin::Ashlar);
    battlements(m, x0 - 14.0, x1 + 14.0, top, Skin::Ashlar);
    m.block(x0 - 14.0, top, x0, top + 16.0, Skin::Ashlar).block(x1, top, x1 + 14.0, top + 16.0, Skin::Ashlar);

    // The throne, and a hatch in front of it for bad news.
    m.block(3480.0, g - 12.0, 3700.0, g, Skin::Carpet).block(3506.0, g - 24.0, 3674.0, g - 12.0, Skin::Carpet);
    room(m, hall, [0.66, 0.6, 0.58], 0, move |x, y| {
        let up = gi - y;
        // Pillars that carry a vault.
        let u = (x - 2892).rem_euclid(209);
        let arch = (u as f32 / 104.5 - 1.0).abs();
        let c = ashlar(x, y, &ASHLAR, if (up as f32) > 276.0 - arch.powi(3) * 70.0 { 0.5 } else { 0.7 });
        if u < 15 { dim(ramp(&ASHLAR, 0.86 - (u - 6).abs() as f32 * 0.05, x, y), 0.86) } else { c }
    });
    for h in &holes[1..] {
        room(m, *h, [0.62, 0.56, 0.54], 0, |x, y| ashlar(x, y, &ASHLAR, 0.6));
    }
    let s = &mut m.set;
    for (i, x) in [2996, 3205, 3414].into_iter().enumerate() {
        s.draw(x, gi - 96, move || stained(64, 150, i as i32 + 1));
    }
    s.draw(3590, gi - 24, throne);
    for (x, r, k) in [(2920, &CRIMSON, 0), (3110, &BLUE, 1), (3300, &CRIMSON, 0), (3530, &CRIMSON, 1), (3650, &CRIMSON, 1)] {
        s.draw(x, gi - 130, move || banner(110, r, k));
    }
    s.draw(3120, gi, || feast(250)).draw(3454, gi, armour).draw(3690, gi - 12, armour).draw(2936, gi, || stairs(70, 60, &STONE));
    crown(m, 3100.0, g - 290.0, 170, 40);
    crown(m, 3310.0, g - 290.0, 170, 40);
    for x in [3506.0, 3676.0] {
        torch(m, x, g - 92.0);
    }
    for (x, c) in [(2996.0, [0.6, 0.3, 0.5]), (3205.0, [0.3, 0.5, 0.6]), (3414.0, [0.6, 0.5, 0.26])] {
        m.lamp(x, g - 150.0, 150.0, c, Steady);
    }
    m.prop("chair", 2990.0, g).prop_left("chair", 3260.0, g);

    // Weapons for everybody, and a bed for one.
    let (s, y) = (&mut m.set, up as i32);
    s.draw(3040, y, || arms(120, 0)).draw(3180, y, || arms(110, 3)).draw(3256, y, armour).draw(2920, y - 96, || shield(&BLUE)).draw(3110, y - 92, || shield(&CRIMSON)).draw(3250, y - 96, || shield(&GREEN));
    s.draw(3420, y, || bed(140, &CRIMSON)).draw(3420, y - 64, || portrait(4)).draw(3526, y - 36, || window(44, 70, &STONE, Pane::Sky, 4)).draw(3600, y, chest).draw(3640, y - 60, || painting(46, 34, 2)).draw(3688, y, || rungs(150));
    torch(m, 2980.0, up - 60.0);
    torch(m, 3340.0, up - 70.0);
    m.lamp(3526.0, up - 60.0, 160.0, [0.7, 0.7, 0.66], Steady);
    m.prop("sabre", 3000.0, up).prop("battleaxe", 3080.0, up).prop("flail", 3150.0, up).prop("spear", 3170.0, up - 14.0).prop("crossbow", 3230.0, up).prop("chair", 3560.0, up);
    flag(m, 3310.0, top, &BLUE);
    m.prop("cannon", 3240.0, top).prop("cannonball", 3166.0, top).prop("keg", 3120.0, top).prop("sandbag", 3420.0, top);

    // The great tower. A bridge leads across to it, and holes in its floors lead down again.
    let (x0, x1, top) = (3860.0, 4160.0, g - 780.0);
    m.block(3760.0, up, 3860.0, up + 10.0, Skin::Planks);
    let floors = [(3900.0, g - 290.0, 4120.0, g), (3900.0, g - 440.0, 4120.0, up), (3900.0, g - 594.0, 4120.0, g - 460.0), (3900.0, g - 750.0, 4120.0, g - 614.0)];
    let mut holes = floors.to_vec();
    holes.extend([(x0, g - 104.0, 3900.0, g), (x0, up - 92.0, 3900.0, up), (4120.0, g - 690.0, x1, g - 634.0), (4044.0, up, 4112.0, g - 290.0), (3908.0, g - 460.0, 3976.0, g - 440.0), (4044.0, g - 614.0, 4112.0, g - 594.0), (3908.0, top, 3976.0, g - 750.0)]);
    carve(m, &[(x0, top, x1, g)], &holes, Skin::Ashlar);
    battlements(m, x0 - 14.0, x1 + 14.0, top, Skin::Ashlar);
    m.block(x0 - 14.0, top, x0, top + 16.0, Skin::Ashlar).block(x1, top, x1 + 14.0, top + 16.0, Skin::Ashlar);
    for h in &holes {
        room(m, *h, [0.6, 0.56, 0.54], 0, |x, y| ashlar(x, y, &ASHLAR, 0.58));
    }
    let s = &mut m.set;
    s.draw(4000, gi, || stock(130, 100, 6)).draw(3960, gi - 130, || banner(110, &BLUE, 1)).draw(4078, gi, || rungs(290)).draw(3980, y, || bookcase(70, 100, 2)).draw(3942, y, || rungs(140)).draw(4070, gi - 460, || lab_table(100, 6)).draw(4078, gi - 460, || rungs(140)).draw(3950, gi - 500, || window(28, 58, &STONE, Pane::Sky, 1)).draw(3942, gi - 614, || rungs(140)).draw(4040, gi - 614, || bed(90, &BLUE));
    for (x, y) in [(4010.0, 140.0), (4090.0, 380.0), (4020.0, 540.0), (4000.0, 694.0)] {
        torch(m, x, g - y + 20.0);
    }
    flag(m, 4010.0, top, &BLUE);
    m.prop("crate", 3940.0, g).prop("keg", 4000.0, up).prop("table", 4010.0, g - 460.0).prop("jar", 4010.0, g - 492.0).prop("chair", 3990.0, g - 614.0).prop("boulder", 4060.0, top).prop("barrel", 3812.0, g);
}

fn dungeon(m: &mut Map, g: f32, deep: f32, trap: R) {
    let (gi, y) = (g as i32, deep as i32);
    let light = [0.4, 0.4, 0.44];
    let wall = move |x: i32, y: i32| {
        let damp = noise2(x as f32 * 0.05, 0.0, 2521) * 50.0 + 20.0;
        let c = ashlar(x, y, &ASHLAR, 0.42);
        if gi as f32 + 236.0 - (y as f32) < damp + bayer(x, y) * 20.0 { mix(c, 0x35563a, 0.4) } else { c }
    };
    room(m, (2300.0, g + 70.0, 3640.0, deep), light, 0, wall);
    room(m, (2560.0, g, 2630.0, g + 70.0), light, 0, wall);
    room(m, trap, light, 0, wall);
    // It opens for whoever knows how.
    m.fixed("hatch", trap.0 + 36.0, g + 16.0);
    let s = &mut m.set;
    s.draw(2595, y, || rungs(170)).draw(2376, y, || barrel_rack(3, 1)).draw(2480, y, sacks).draw(2750, y, pillory).draw(3388, y + 2, || spikes(100, 30)).draw(3180, gi + 176, || gibbet(20)).draw(3240, gi + 196, || gibbet(40)).draw(3560, y, || arms(110, 5)).draw(2316, gi + 100, || cobweb(28)).draw(3624, gi + 100, || cobweb(28));
    s.draw(2880, y, || bed(80, &TAN)).draw(3050, y, toilet);
    s.draw_front(2900, y, || cell(150, 116)).draw_front(3056, y, || cell(150, 116));
    for x in [2440.0, 2690.0, 2976.0, 3300.0, 3480.0] {
        torch(m, x, g + 146.0);
    }
    m.toy(v2(2660.0, deep), (0.5, 1.0), Way::Glide(v2(180.0, 0.0), 4.4), Steady, rat).toy(v2(3480.0, deep), (0.5, 1.0), Way::Glide(v2(-60.0, 0.0), 3.1), Steady, rat);
    m.live(Drip, v2(2820.0, g + 72.0), v2(0.0, 164.0), 1.0, 2.8, 0x7a92a8).live(Drip, v2(3130.0, g + 72.0), v2(0.0, 164.0), 1.0, 3.7, 0x7a92a8);
    m.prop("barrel", 2540.0, deep).prop("chair", 3500.0, deep).prop("bucket", 3010.0, deep).prop("bowling", 2700.0, deep);
}

// ---- the temple --------------------------------------------------------------------------

pub fn temple() -> Map {
    let (g, by) = (2100.0, 3072.0);
    let gi = g as i32;
    let mut m = Map::new(v2(6144.0, by), g, v2(2300.0, g - 104.0), scenery3::jungle);
    (m.ambient, m.ambience, m.room, m.temp) = ([0.94, 1.0, 0.88], Sfx::Birds, 0.14, 31.0);
    m.ends(Skin::Rock);
    let west = [(48.0, g - 130.0), (260.0, g - 110.0), (420.0, g - 10.0), (520.0, g), (1300.0, g)];
    m.ground(&west, by, Skin::Jungle);
    // Down to the river in steps.
    m.block(1300.0, g + 640.0, 1960.0, by, Skin::Rock).block(1300.0, g + 250.0, 1396.0, g + 640.0, Skin::Jungle).block(1870.0, g + 380.0, 1960.0, g + 640.0, Skin::Jungle);
    gorge(&mut m, 1300.0, 1960.0, g + 150.0, g + 640.0, &MOSSY, 0x2c6450);
    m.pool(1396.0, 1870.0, g + 530.0, g + 640.0, 0);
    m.live(Fall, v2(1780.0, g + 172.0), v2(0.0, 360.0), 30.0, 1.0, 0x9adcd8);
    m.block(1960.0, g, 2560.0, by, Skin::Jungle);
    pyramid(&mut m, g, by);
    m.block(4160.0, g, 4640.0, g + 190.0, Skin::Jungle).block(4160.0, g + 300.0, 4640.0, by, Skin::Rock);
    // A hole full of water, as deep as a church is high.
    let blue = g + 236.0;
    m.block(4640.0, g + 640.0, 5300.0, by, Skin::Rock).block(4640.0, g + 420.0, 4740.0, g + 640.0, Skin::Rock).block(5180.0, g + 330.0, 5300.0, g + 640.0, Skin::Rock);
    m.pool(3040.0, 4640.0, blue, g + 302.0, 0).pool(4640.0, 5300.0, blue, g + 640.0, 0);
    let east = [(5300.0, g - 20.0), (5420.0, g - 54.0), (5560.0, g - 210.0), (5760.0, g - 330.0), (6096.0, g - 390.0)];
    m.ground(&east, by, Skin::Jungle);
    gorge(&mut m, 4640.0, 5300.0, g + 130.0, g + 640.0, &MOSSY, 0x2c6450);
    room(&mut m, (4160.0, g + 190.0, 4640.0, g + 300.0), [0.5, 0.56, 0.52], 0, |x, y| rough(x, y, &MOSSY, 0.44));
    m.live(Fall, v2(5262.0, g - 16.0), v2(0.0, 252.0), 44.0, 1.0, 0x9adcd8).live(Fall, v2(4700.0, g + 150.0), v2(0.0, 86.0), 14.0, 1.0, 0x9adcd8);
    rope_bridge(&mut m, v2(1300.0, g), v2(1960.0, g), 40.0, 84.0);

    // The village.
    let s = &mut m.set;
    s.draw(610, gi, || leaf_hut(180, 134)).draw(860, gi, || leaf_hut(150, 118)).draw(1130, gi, || leaf_hut(170, 128)).draw(738, gi, campfire).draw(980, gi, || totem(3)).draw(480, gi, || totem(2)).draw(1250, gi, || guidepost(&["TEMPLE", "NO REFUNDS"])).draw(1020, gi - 58, || shield(&BRASS));
    m.live(Flame, v2(738.0, g - 16.0), V2::ZERO, 9.0, 1.0, 0).live(Smoke, v2(740.0, g - 60.0), v2(20.0, -190.0), 8.0, 7.0, 0xb0b8a8);
    m.lamp(738.0, g - 24.0, 190.0, FIRE, Flicker);
    // What is left of the city around it.
    m.block(2050.0, g - 96.0, 2084.0, g, Skin::Ruin).poly(&[(2050.0, g - 96.0), (2058.0, g - 124.0), (2084.0, g - 108.0), (2084.0, g - 96.0)], Skin::Ruin).block(2420.0, g - 130.0, 2454.0, g, Skin::Ruin).block(2520.0, g - 130.0, 2554.0, g, Skin::Ruin).block(2404.0, g - 156.0, 2560.0, g - 130.0, Skin::Ruin);
    m.poly(&[(4260.0, g), (4266.0, g - 38.0), (4410.0, g - 52.0), (4418.0, g - 20.0), (4400.0, g)], Skin::Ruin);
    let s = &mut m.set;
    s.draw(2190, gi + 6, || stone_head(170)).draw(4540, gi + 4, || stone_head(130)).draw(4210, gi, || totem(3));
    let down = |x: i32| if x < 1300 { along(&west, x as f32) } else if x >= 5300 { along(&east, x as f32) } else { g } as i32;
    let palms = [s.pic(|| palm(210, 1)), s.pic(|| palm(170, 4)), s.pic(|| palm(240, 7))];
    for (i, x) in [130, 340, 700, 1050, 1220, 2010, 2340, 2470, 4180, 4350, 4480, 4600, 5380, 5640, 5900, 6040].into_iter().enumerate() {
        s.put(palms[i % 3], x, down(x) + 5);
    }
    let (a, b, c) = (s.pic(|| fern(64, &JUNGLE, 1)), s.pic(|| fern(48, &GREEN, 5)), s.pic(|| bush(84, 44, &JUNGLE, 3)));
    for (i, x) in [90, 210, 400, 560, 790, 930, 1200, 2000, 2110, 2280, 2390, 4190, 4300, 4440, 4620, 5340, 5480, 5720, 5840, 5980].into_iter().enumerate() {
        s.put([a, b, c][i % 3], x, down(x) + 4);
    }
    // Leaves right in front of one's nose.
    let near = [s.pic(|| thicket(170, 70, 1)), s.pic(|| thicket(130, 54, 2))];
    for (i, x) in [180, 660, 1170, 2130, 2480, 4240, 4560, 5700, 5990].into_iter().enumerate() {
        s.front(near[i % 2], x, down(x) + 12);
    }
    let v = [s.pic(|| vine(150, &JUNGLE, 1)), s.pic(|| vine(100, &JUNGLE, 4))];
    for (x, y, k) in [(1310, 150, 0), (1350, 96, 1), (1940, 146, 0), (1912, 100, 1), (4656, 150, 0), (4690, 100, 1), (5290, 126, 0), (2470, -32, 1), (2508, -32, 1)] {
        s.put(v[k], x, gi + y);
    }
    s.draw(4900, blue as i32 + 8, || lilies(150, 3)).draw(5090, blue as i32 + 8, || lilies(120, 5)).draw(1560, gi + 536, || lilies(110, 4)).draw(1420, gi + 642, || reeds(40, 120, 2)).draw(1850, gi + 642, || reeds(40, 116, 6));
    for (x, y, go, t) in [(4760.0, 360.0, v2(300.0, 60.0), 17.0), (5140.0, 480.0, v2(-340.0, -30.0), 22.0), (4800.0, 560.0, v2(260.0, 10.0), 19.0)] {
        m.toy(v2(x, g + y), (0.5, 0.5), Way::Glide(go, t), Steady, || fish(&TEAL));
    }
    for (x, y, far, t, up) in [(-100.0, 330.0, 6500.0, 58.0, true), (6300.0, 430.0, -6600.0, 71.0, false)] {
        m.toy(v2(x, g - y), (0.5, 0.5), Way::Pass(v2(far, 60.0), t), Steady, move || parrot(up));
    }
    m.toy(v2(3360.0, g - 760.0), (0.5, 0.5), Way::Orbit(170.0, 0.6, 0.0), Steady, || parrot(true)).toy(v2(1100.0, g - 260.0), (0.5, 0.5), Way::Orbit(90.0, -0.8, 1.0), Steady, || parrot(false));
    m.prop("log", 800.0, g).prop("spear", 540.0, g).prop("barrel", 960.0, g).prop("crate", 1210.0, g).prop("crate", 1210.0, g - 34.0).prop("machete", 1080.0, g).prop("log", 4500.0, g).prop("boat", 5000.0, blue + 12.0).prop("lantern", 2320.0, g).prop("umbrella", 1090.0, g);
    m.air.push(Air { k: AirK::Leaves, n: 0.16, wind: 18.0, c: 0x8ac850, inside: false });
    m.air.push(Air { k: AirK::Motes, n: 0.2, wind: 6.0, c: 0xf0f0b8, inside: true });
    m.cast = vec![("calabash", -60.0, 0.0, false), ("pumpkin", 60.0, 0.0, true)];
    m.card = Some(v2(2250.0, g - 104.0));
    m
}

/// Every room in it wants to get rid of its visitors.
fn pyramid(m: &mut Map, g: f32, by: f32) {
    let gi = g as i32;
    let (x0, x1, high, wide) = (2560.0, 4160.0, 66.0, 80.0);
    let way = (x0, g - 104.0, 3040.0, g);
    let pit = (3040.0, g - 104.0, 3160.0, g + 160.0);
    let hall = (3160.0, g - 360.0, 3700.0, g);
    let shaft = (3300.0, g - 8.0 * high, 3364.0, g - 360.0);
    let lair = (3700.0, g - 262.0, 3868.0, g - 60.0);
    let crypt = (3040.0, g + 160.0, 3960.0, g + 302.0);
    let out = (3960.0, g + 190.0, x1, g + 302.0);
    let rooms = [way, pit, hall, shaft, lair, crypt, out];
    let steps: Vec<R> = (0..8).map(|i| i as f32).map(|i| (x0 + wide * i, g - high * (i + 1.0), x1 - wide * i, g - high * i)).collect();
    carve(m, &steps, &rooms, Skin::Ruin);
    carve(m, &[(x0, g, x1, by)], &rooms, Skin::Ruin);
    // The ball lies at the top of its slope, and has all the time in the world.
    m.poly(&[(3700.0, g - 60.0), (3868.0, g - 158.0), (3868.0, g - 60.0)], Skin::Ruin);
    m.fixed("boulder", 3836.0, g - 144.0);
    // A little house on top.
    let top = g - 8.0 * high;
    m.block(3214.0, top - 112.0, 3246.0, top, Skin::Ruin).block(3474.0, top - 112.0, 3506.0, top, Skin::Ruin).block(3196.0, top - 138.0, 3524.0, top - 112.0, Skin::Ruin).poly(&[(3230.0, top - 138.0), (3262.0, top - 186.0), (3458.0, top - 186.0), (3490.0, top - 138.0)], Skin::Ruin);
    let light = [0.46, 0.45, 0.42];
    let wall = move |x: i32, y: i32| if (y - gi).rem_euclid(120) > 86 { glyphs(x, y, &MOSSY, 0.62) } else { ashlar(x, y, &MOSSY, 0.5) };
    for r in rooms.into_iter().filter(|r| *r != lair) {
        room(m, r, light, 0, wall);
    }
    // Its slope is part of the walls, and no darker than they are.
    let (b, dark) = (area(lair), corners(area(lair)));
    m.set.paint(b, move |x, y| dim(wall(x, y), dark(x, y)));
    for i in 0..14 {
        let x = lair.0 + i as f32 * 12.0;
        m.lit_room(x, lair.1, x + 12.0, lair.3 - (i as f32 + 0.5) * 7.0, light);
    }
    room(m, (3246.0, top - 112.0, 3474.0, top), [0.8, 0.8, 0.7], 0, move |x, y| glyphs(x, y, &MOSSY, 0.8));
    let (s, ti) = (&mut m.set, top as i32);
    s.draw(3420, ti, idol).draw(3332, ti + 170, || rungs(160)).draw(3100, gi + 304, || spikes(116, 40)).draw(3430, gi, idol).draw(3240, gi, || totem(2)).draw(3620, gi, || totem(2)).draw(3340, gi, chest).draw(3530, gi, chest).draw(3430, gi - 130, || stone_head(150)).draw(2620, gi, || tombstone(2, 3)).draw(2800, gi, || amphorae(3)).draw(2960, gi - 30, || warning(1));
    s.draw(3560, gi, || heap(90, 26, &GOLD, 4)).draw(3300, gi, || heap(70, 20, &GOLD, 6));
    for (x, r, h) in [(3180, 356, 120), (3260, 356, 80), (3560, 356, 140), (3670, 356, 90), (2740, 100, 60), (2900, 100, 50)] {
        s.draw(x, gi - r + h, move || vine(h, &JUNGLE, h));
    }
    for (x, y) in [(3240, 0), (3400, 0), (3560, 0), (3720, 0), (3860, 0)] {
        s.draw(x, gi + 302 + y, move || coffin(x == 3560));
    }
    for (x, y) in [(2660.0, 40.0), (2860.0, 40.0), (3010.0, 40.0), (3210.0, 60.0), (3660.0, 60.0)] {
        torch(m, x, g - y);
    }
    torch(m, 3480.0, g + 214.0);
    torch(m, 3780.0, g + 214.0);
    m.lamp(3430.0, g - 70.0, 240.0, [0.9, 0.72, 0.3], Pulse(4.0)).lamp(3420.0, top - 60.0, 200.0, [0.9, 0.76, 0.4], Pulse(4.0)).lamp(3332.0, g - 300.0, 160.0, [0.6, 0.7, 0.5], Steady).lamp(4300.0, g + 246.0, 260.0, [0.2, 0.5, 0.5], Pulse(6.0));
    m.prop("jar", 2700.0, g).prop("crate", 3380.0, top).prop("lantern", 2920.0, g).prop("bowling", 3200.0, g).prop("barrel", 3650.0, g).prop("sabre", 3480.0, g);
}

fn amphorae(n: i32) -> Sprite {
    let a = crate::art::decor5::amphora(0);
    let mut p = Pix::new(a.w * n - 6, a.h, Mat::Stone);
    for i in 0..n {
        let s = crate::art::decor5::amphora(i);
        for y in 0..s.h {
            for x in 0..s.w {
                if s.get(x, y) != 0 {
                    p.dot(i * (s.w - 3) + x, y, s.get(x, y));
                }
            }
        }
    }
    p.done()
}

// ---- the volcano -------------------------------------------------------------------------

pub fn volcano() -> Map {
    let (g, by) = (2600.0, 3328.0);
    let gi = g as i32;
    let mut m = Map::new(v2(6144.0, by), g, v2(1470.0, g - 100.0), scenery3::volcano);
    (m.ambient, m.ambience, m.room, m.temp) = ([0.8, 0.6, 0.56], Sfx::Furnace, 0.18, 46.0);
    m.ends(Skin::Basalt);
    let west = [(48.0, g - 190.0), (280.0, g - 170.0), (450.0, g - 24.0), (560.0, g), (1360.0, g)];
    m.ground(&west, by, Skin::Basalt).poly(&[(1360.0, g), (1760.0, g), (1360.0, by)], Skin::Basalt).poly(&[(1760.0, g), (2300.0, g), (2300.0, by), (1360.0, by)], Skin::Ember);
    // The mountain: a tunnel at its foot on either side, the magma in the middle, a lake at the top.
    let peak = [
        (1760.0, g - 180.0),
        (1960.0, g - 330.0),
        (2160.0, g - 540.0),
        (2300.0, g - 760.0),
        (2480.0, g - 1070.0),
        (2620.0, g - 1250.0),
        (2700.0, g - 1262.0),
        (2770.0, g - 1160.0),
        (2850.0, g - 930.0),
        (2960.0, g - 830.0),
        (3360.0, g - 830.0),
        (3470.0, g - 930.0),
        (3560.0, g - 1180.0),
        (3620.0, g - 1300.0),
        (3700.0, g - 1286.0),
        (3860.0, g - 1030.0),
        (4000.0, g - 810.0),
        (4180.0, g - 590.0),
        (4400.0, g - 380.0),
        (4640.0, g - 186.0),
    ];
    let at = |x: f32| peak.iter().position(|p| p.0 == x).unwrap();
    let (l, r) = (at(2300.0), at(4000.0));
    m.ground(&peak[..=l], g - 124.0, Skin::Ember).ground(&peak[l..=r], g - 430.0, Skin::Ember).ground(&peak[r..], g - 124.0, Skin::Ember);
    m.pool(2790.0, 3540.0, g - 960.0, g - 820.0, 6);
    let bed = g + 270.0;
    m.block(2300.0, bed, 4000.0, by, Skin::Ember).block(4000.0, g, 5240.0, by, Skin::Ember);
    m.pool(2300.0, 4000.0, g + 110.0, bed, 6);
    // Uneven ceilings, and rocks that stick out of the magma.
    m.poly(&[(2300.0, g - 430.0), (2620.0, g - 430.0), (2520.0, g - 330.0), (2360.0, g - 250.0), (2300.0, g - 230.0)], Skin::Ember).poly(&[(3700.0, g - 430.0), (4000.0, g - 430.0), (4000.0, g - 220.0), (3920.0, g - 250.0), (3780.0, g - 350.0)], Skin::Ember).poly(&[(2960.0, g - 430.0), (3260.0, g - 430.0), (3190.0, g - 340.0), (3110.0, g - 300.0), (3040.0, g - 350.0)], Skin::Ember);
    for (x, w, h) in [(2620.0, 90.0, 60.0), (3110.0, 210.0, 116.0), (3640.0, 100.0, 40.0)] {
        m.poly(&[(x - w, bed), (x - w * 0.7, g + 110.0 - h * 0.5), (x - w * 0.5, g + 110.0 - h), (x + w * 0.5, g + 110.0 - h), (x + w * 0.74, g + 110.0 - h * 0.4), (x + w, bed)], Skin::Ember);
    }
    // Catwalks. The heat has been hard on them.
    for (a, b) in [(2300.0, 2560.0), (2640.0, 3010.0), (3210.0, 3560.0), (3660.0, 4000.0)] {
        m.block(a, g, b, g + 10.0, Skin::Plate);
        let w = (b - a) as i32 - 8;
        m.set.draw(((a + b) * 0.5) as i32, gi, move || railing(w, &IRON)).draw(((a + b) * 0.5) as i32, gi + 24, move || truss(w, 14, &RUST));
    }
    let light = [0.62, 0.4, 0.34];
    let rock = move |x: i32, y: i32| {
        let c = rough(x, y, &DARKROCK, 0.6);
        // Everything is red further down.
        mix(c, 0x9a3a20, clamp01((y - gi + 330) as f32 / 520.0) * 0.5)
    };
    room(&mut m, (2300.0, g - 430.0, 4000.0, bed), light, 0, rock);
    room(&mut m, (1760.0, g - 124.0, 2300.0, g), light, 0, move |x, y| rough(x, y, &DARKROCK, 0.6));
    room(&mut m, (4000.0, g - 124.0, 4640.0, g), light, 0, move |x, y| rough(x, y, &DARKROCK, 0.6));
    for (i, x) in [2420.0, 2620.0, 2820.0, 3020.0, 3220.0, 3420.0, 3620.0, 3820.0].into_iter().enumerate() {
        m.lamp(x, g + 100.0, 330.0, LAVA, Pulse(5.0 + i as f32 * 0.3));
        m.live(Bubbles, v2(x + 40.0, g + 150.0), v2(0.0, -44.0), 7.0, 4.0 + i as f32 * 0.37, 0xffb04a);
    }
    for x in [2860.0, 3060.0, 3260.0, 3450.0] {
        m.lamp(x, g - 970.0, 360.0, LAVA, Pulse(5.0));
    }
    for (x, y, h) in [(2700.0, 430.0, 540.0), (3400.0, 430.0, 540.0), (3560.0, 430.0, 540.0)] {
        m.live(Fall, v2(x, g - y), v2(0.0, h), if x > 3500.0 { 9.0 } else { 24.0 }, 1.0, lit(0xff8a2a, 230));
        m.lamp(x, g - 160.0, 240.0, LAVA, Flicker);
    }
    let s = &mut m.set;
    let spikes = [s.pic(|| spike(40, 120, &DARKROCK, 3, true)), s.pic(|| spike(30, 74, &DARKROCK, 4, true)), s.pic(|| spike(60, 170, &DARKROCK, 7, true))];
    for (i, (x, y)) in [(2460, 290), (2700, 430), (2790, 430), (2900, 430), (3330, 430), (3480, 430), (3620, 430), (3740, 390), (1880, 124), (2060, 124), (2210, 124), (4120, 124), (4330, 124), (4520, 124)].into_iter().enumerate() {
        let (p, h) = if y < 200 { (spikes[1], 74) } else { ([spikes[0], spikes[1], spikes[2]][i % 3], [120, 74, 170][i % 3]) };
        s.put(p, x, gi - y + h - 8);
    }
    s.draw(1790, gi, || mine(124, 132)).draw(4616, gi, || mine(124, 132)).draw(1900, gi + 1, || rails(216)).draw(2116, gi + 1, || rails(216)).draw(2260, gi - 30, || warning(2)).draw(3110, gi - 6, || console(130, 60, 5)).draw(3300, gi, || crate::art::decor::rack(104, 3)).draw(3880, gi - 30, || warning(0));
    for x in [1880.0, 2100.0, 4150.0, 4400.0] {
        cage(&mut m, x, g - 124.0, 210.0, WARM, Faulty);
    }
    m.prop("cart", 1990.0, g).prop("pickaxe", 2080.0, g).prop("keg", 2200.0, g).prop("gasbottle", 2750.0, g).prop("crate", 2860.0, g).prop("ladder", 3480.0, g).prop("girder", 3800.0, g).prop("barrel", 4260.0, g).prop("dynamite", 4330.0, g).prop("dynamite", 4360.0, g);

    // The camp of the people who study all this, from a distance.
    m.block(620.0, g - 84.0, 820.0, g, Skin::BoxYellow).block(700.0, g - 168.0, 860.0, g - 84.0, Skin::BoxBlue).block(820.0, g - 84.0, 830.0, g, Skin::Plate);
    let s = &mut m.set;
    s.draw(1020, gi, || helicopter(&CRIMSON)).draw(1320, gi, || drill(250)).draw(1190, gi, seismograph).draw(1580, gi, || tent(170, 120, &TEAL)).draw(560, gi - 2, || floodlight(170)).draw(1440, gi, || floodlight(150)).draw(1700, gi, || guidepost(&["CORE", "EXIT"])).draw(900, gi, || crate::art::decor::rack(104, 6)).draw(760, gi - 168, || dish(80)).draw(1250, gi - 40, || crate::art::decor::warning(1));
    m.lamp(560.0, g - 150.0, 260.0, [0.8, 0.8, 0.7], Steady).lamp(1440.0, g - 130.0, 260.0, [0.8, 0.8, 0.7], Steady).lamp(1580.0, g - 40.0, 150.0, WARM, Steady);
    m.prop("drum", 870.0, g).prop("drum", 1130.0, g).prop("table", 1500.0, g).prop("chair", 1452.0, g).prop("jar", 1500.0, g - 32.0).prop("crate", 1640.0, g).prop("box", 1640.0, g - 34.0).prop("gasbottle", 1250.0, g).prop("shovel", 1390.0, g).prop("firebottle", 1520.0, g - 32.0);

    // The other side is still being made.
    m.ground(&[(5240.0, g), (5290.0, g + 60.0), (5360.0, g + 90.0), (5480.0, g + 90.0), (5560.0, g + 50.0), (5600.0, g), (5720.0, g - 20.0), (5900.0, g - 150.0), (6096.0, g - 230.0)], by, Skin::Ember);
    m.pool(5242.0, 5598.0, g + 26.0, g + 96.0, 6);
    let s = &mut m.set;
    for (i, (x, w, h)) in [(4760, 90, 70), (4960, 70, 100), (5130, 110, 60), (5670, 80, 90)].into_iter().enumerate() {
        s.draw(x, gi + 4 - if x > 5600 { 8 } else { 0 }, move || vent(w, h, i as i32));
        m.lives.push(super::show::Live { k: Steam, p: v2(x as f32, g - h as f32), go: v2(14.0, -260.0), size: 13.0, every: 5.0 + i as f32, c: 0xd8c8c0 });
    }
    for (x, w, h, sd, y) in [(4700, 44, 90, 1, 0), (4870, 36, 70, 2, 0), (5210, 50, 120, 5, 0), (5790, 50, 110, 7, -66), (5960, 40, 90, 3, -170), (380, 50, 110, 4, -80), (160, 44, 90, 9, -176)] {
        s.draw(x, gi + y + 14, move || spike(w, h, &OBSIDIAN, sd, false));
    }
    s.draw(5060, gi, || wreck(&TEAL)).draw(4700, gi - 2, || dead_tree(110, 130, 4)).draw(5740, gi - 14, || dead_tree(100, 120, 7));
    for x in [5320.0, 5430.0, 5540.0] {
        m.lamp(x, g + 20.0, 280.0, LAVA, Pulse(4.0));
    }
    m.prop("boulder", 4830.0, g).prop("log", 5170.0, g);
    m.live(Smoke, v2(3160.0, g - 980.0), v2(320.0, -560.0), 46.0, 15.0, 0x5a3a3e).live(Smoke, v2(3300.0, g - 980.0), v2(380.0, -520.0), 40.0, 13.0, 0x4a3038).live(Sparks, v2(3010.0, g - 960.0), v2(-60.0, -260.0), 2.0, 3.1, 0).live(Sparks, v2(3380.0, g - 960.0), v2(80.0, -230.0), 2.0, 3.9, 0);
    m.air.push(Air { k: AirK::Embers, n: 0.4, wind: 30.0, c: 0xff8a3a, inside: true });
    m.cast = vec![("butternut", -60.0, 0.0, false), ("gasbottle", 0.0, 0.0, false), ("pumpkin", 60.0, 0.0, true)];
    m.card = Some(v2(1190.0, g - 104.0));
    m
}
