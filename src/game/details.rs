//! Paint, light and odds and ends for the six oldest places. Their ground stays what it always was, so
//! that saved scenes still fit.

use super::maps::Map;
use super::places::*;
use super::places2::{along, deepest, fishing_rod, gorge, vulture};
use super::show::{Air, AirK, Beat::*, LiveK::*, Way};
use crate::art::{decor::*, decor2::*, decor3::*};
use crate::gfx::pix::pal::*;
use crate::gfx::pix::*;
use crate::math::*;

/// Puts a picture on uneven ground.
fn plant(m: &mut Map, pts: &[(f32, f32)], x: f32, half: f32, f: impl Fn() -> Sprite + Send + Sync + 'static) {
    let y = deepest(&|x| along(pts, x), x, half);
    m.set.draw(x as i32, y as i32 + 4, f);
}

pub fn patch(m: &mut Map, g: f32, hills: &[(f32, f32)]) {
    let gi = g as i32;
    for (i, x) in [150.0, 330.0, 640.0, 980.0, 1370.0, 4480.0, 4900.0, 5330.0, 5620.0, 5900.0].into_iter().enumerate() {
        let (s, r) = (i as u64 * 7 + 3, [&AUTUMN, &STRAW, &AUTUMN, &CRIMSON][i % 4]);
        if i % 3 == 2 {
            plant(m, hills, x, 8.0, move || dead_tree(130, 150, s));
        } else {
            plant(m, hills, x, 10.0, move || tree(146 + (s % 3) as i32 * 14, 164 + (s % 4) as i32 * 10, r, s));
        }
    }
    for (i, x) in [230.0, 520.0, 860.0, 1180.0, 1540.0, 4380.0, 4720.0, 5120.0, 5480.0, 5800.0].into_iter().enumerate() {
        let n = i as i32;
        match i % 4 {
            0 => plant(m, hills, x, 26.0, move || bush(64, 34, &AUTUMN, n)),
            1 => plant(m, hills, x, 46.0, hay_stack),
            2 => plant(m, hills, x, 24.0, move || rock(56, 30, &STONE, n)),
            _ => plant(m, hills, x, 8.0, scarecrow),
        }
    }
    // The stage gets a curtain and an audience.
    let s = &mut m.set;
    s.draw(1970, gi - 96, || curtain(196, 118, &CRIMSON)).draw(1970, gi - 214, || sign("HARVEST SHOW", &CRIMSON, 0xffe9a0, 1));
    s.draw(1868, gi - 96, || pipe(130, 5, &WOOD, false)).draw(2072, gi - 96, || pipe(130, 5, &WOOD, false)).draw(1970, gi - 66, || bunting(196));
    s.draw(1920, gi, || stock(60, 62, 5)).draw(2020, gi, sacks).draw(2140, gi, || jack(38, 0)).draw(2182, gi, || jack(26, 1));
    // A row to pick from, and who watches over it.
    let p = [s.pic(|| fence(200, &WOOD)), s.pic(|| fence(200, &WOOD))];
    s.put(p[0], 2380, gi).put(p[1], 2580, gi).draw(2480, gi, scarecrow).draw(2250, gi, || guidepost(&["SHOW", "PATCH"]));
    for (i, (x, d)) in [(2330, 30), (2424, 24), (2540, 34), (2620, 26), (2664, 20), (3270, 22), (3330, 34), (3382, 26), (3660, 24)].into_iter().enumerate() {
        s.draw(x, gi, move || jack(d, i as i32));
    }
    s.draw(3500, gi, || stall(130, &ORANGE, 0)).draw(3500, gi - 104, || sign("PICK YOUR OWN", &WOOD, 0xffe9a0, 1)).draw(3760, gi, well).draw(3880, gi, hay_stack).draw(3950, gi, || bush(70, 38, &AUTUMN, 21));
    // Ivy on the wall, and a tree with a swing behind it.
    s.draw_front(4028, gi - 50, || vine(74, &GREEN, 3)).draw_front(4046, gi - 22, || vine(98, &GREEN, 4)).draw(4180, gi + 3, || tree(200, 214, &AUTUMN, 12));
    m.toy(v2(4222.0, g - 104.0), (0.5, 0.0), Way::Swing(0.2, 3.4), Steady, || tyre_swing(56));
    for (x, r) in [(2140.0, 90.0), (2540.0, 100.0), (3330.0, 100.0), (3500.0, 170.0)] {
        m.lamp(x, g - 24.0, r, [0.5, 0.3, 0.1], Flicker);
    }
    m.lamp(1970.0, g - 170.0, 190.0, [0.62, 0.46, 0.26], Steady);
    m.air.push(Air { k: AirK::Leaves, n: 0.12, wind: 26.0, c: 0xe88a38, inside: false });
    m.air.push(Air { k: AirK::Fireflies, n: 0.08, wind: 0.0, c: 0xf0f080, inside: false });
    m.prop("hay", 3990.0, g).prop("barrel", 3600.0, g).prop("ladder", 4090.0, g).prop("shovel", 2720.0, g).prop("radio", 1900.0, g - 96.0);
}

pub fn shed(m: &mut Map, g: f32, wide: f32) {
    let (gi, w) = (g as i32, wide as i32);
    let ink = 0x9fb0c4;
    let s = &mut m.set;
    // Everything here gets measured.
    for x in [640, 1160, 2240, 2860] {
        s.draw(x, gi, move || scale(12, ink));
    }
    for (i, x) in (736..w - 700).step_by(320).enumerate() {
        s.draw(x, gi - 6, move || stencil(&format!("{} M", i * 10), ink, 1));
    }
    s.draw(1700, gi - 236, || stencil("TEST SHED No. 4", 0xc8d4e0, 3)).draw(1700, gi - 214, move || stencil("NOTHING IS WASTED", ink, 1));
    s.draw(2540, gi - 180, || booth(300, 88)).draw(2540, gi - 162, move || stencil("PLEASE DO NOT WAVE", ink, 1));
    s.draw(960, gi - 200, || whiteboard(112, 62, 4)).draw(960, gi - 276, || clock(true)).draw(820, gi, || locker(&TEAL, 3)).draw(780, gi, || bin(&GREEN));
    s.draw(3690, gi, || target(64)).draw(3790, gi, || target(46)).draw(3880, gi, || target(34));
    for (x, up) in [(1380, 420), (2100, 420), (3040, 380)] {
        s.draw(x, gi - up, camera);
    }
    for (x, up, k) in [(470, 380, 3), (3632, 380, 3), (3060, 60, 3), (440, 760, 1)] {
        s.draw(x, gi - up, move || warning(k));
    }
    // Pipes and fans under the roof.
    let p = s.pic(|| pipe(256, 16, &STEEL, true));
    let q = s.pic(|| pipe(256, 9, &TEAL, true));
    for x in (224..w - 96).step_by(256) {
        s.put(p, x, gi - 560).put(q, x, gi - 590);
    }
    let o = s.pic(|| outlet(108));
    for x in [900, 1900, 2900] {
        s.put(o, x, gi - 640);
    }
    for x in [900.0, 1900.0, 2900.0] {
        m.toy(v2(x, g - 694.0), (0.5, 0.5), Way::Spin(1.6), Steady, || fan_blades(88));
    }
}

pub fn cellar(m: &mut Map, g: f32, roof: f32) {
    let (gi, ri) = (g as i32, roof as i32);
    // What the light comes from.
    for l in m.lamps.clone() {
        let cord = (l.p.y - roof) as i32 - 6;
        m.set.draw(l.p.x as i32, l.p.y as i32 + 8, move || hanging_lamp(cord, &CRIMSON));
    }
    let s = &mut m.set;
    let p = s.pic(|| pipe(256, 14, &RUST, true));
    let q = s.pic(|| pipe(256, 8, &STEEL, true));
    for x in (328..3384).step_by(256) {
        s.put(p, x, ri + 34).put(q, x, ri + 48);
    }
    // The boiler room.
    s.draw(310, gi - 96, || vessel(92, 124, &RUST)).draw(310, gi - 216, || pipe(178, 16, &RUST, false)).draw(560, gi, || furnace(96, 104)).draw(660, gi, sacks).draw(760, gi, || tool_wall(110, 3)).draw(760, gi, || counter(110, &BROWN));
    s.draw(960, gi, || barrel_rack(3, 3)).draw(1112, gi, || barrel_rack(2, 2));
    m.live(Flame, v2(560.0, g - 16.0), V2::ZERO, 9.0, 1.0, 0).live(Steam, v2(356.0, g - 190.0), v2(26.0, -30.0), 4.0, 3.4, 0xb8b0b4);
    m.lamp(560.0, g - 24.0, 200.0, [0.7, 0.34, 0.12], Flicker);
    // Where somebody seems to live.
    let s = &mut m.set;
    s.draw(1560, gi - 250, || bed(76, &CRIMSON)).draw(1640, gi - 250, || bookcase(60, 90, 4)).draw(1712, gi - 250, || clock(false)).draw(1880, gi - 250, || bookcase(76, 84, 9)).draw(1960, gi - 250, || cupboards(80, &TEAL)).draw(2040, gi - 250, || pot_plant(5));
    s.draw(1556, gi - 322, || painting(46, 34, 6)).draw(1980, gi - 330, || painting(40, 30, 11)).draw(2100, gi, || rungs(258));
    s.draw(1300, gi, || preserves(116, 104, 5)).draw(1420, gi, wardrobe).draw(1580, gi, || stock(90, 96, 7)).draw(1970, gi, || barrel_rack(3, 2)).draw(2190, gi, || shelf(80, 3)).draw(2300, gi, || locker(&OLIVE, 6));
    // The cold end.
    s.draw(2480, gi, || preserves(120, 104, 8)).draw(2650, gi, || barrel_rack(4, 3)).draw(2560, gi - 176, || graffiti("COLD", &TEAL, 0x18222c, 2)).draw(2800, gi - 90, || warning(2)).draw(3000, gi, || stock(100, 100, 12)).draw(3110, gi, sacks).draw(3270, gi, || stairs(200, 172, &STONE));
    for (x, n) in [(1232, 46), (2412, 54), (204, 60)] {
        s.draw(x + n / 2, ri + n, move || cobweb(n));
    }
    let c = s.pic(|| cobweb(50));
    s.flipped(c, 1180 - 25, ri + 50).flipped(c, 2360 - 25, ri + 50).flipped(c, 3384 - 25, ri + 50);
    // Rats keep to themselves.
    m.toy(v2(860.0, g), (0.5, 1.0), Way::Glide(v2(250.0, 0.0), 9.0), Steady, rat).toy(v2(2700.0, g), (0.5, 1.0), Way::Glide(v2(420.0, 0.0), 13.0), Steady, rat);
    for x in [1436.0, 2250.0, 2540.0, 3060.0] {
        m.live(Drip, v2(x, roof + 40.0), v2(0.0, g - roof - 40.0), 2.0, 2.6 + x % 7.0 * 0.3, 0x7aa0b8);
    }
    m.air.push(Air { k: AirK::Motes, n: 0.2, wind: 3.0, c: 0xf0c890, inside: true });
    m.prop("barrel", 860.0, g).prop("crate", 700.0, g).prop("chair", 1836.0, g - 250.0).prop("piano", 2260.0, g).prop("bathtub", 2880.0, g).prop("keg", 1060.0, g).prop("shovel", 480.0, g - 48.0);
}

pub fn quarry(m: &mut Map, g: f32) {
    let gi = g as i32;
    // The far side of the pit, and what is left of the machines.
    gorge(m, 1480.0, 3700.0, g - 520.0, g, &STONE, 0x42586c);
    let s = &mut m.set;
    s.tone(0x42586c, 0.4).draw(2360, gi - 470, || pine(90, false, 3)).draw(2440, gi - 476, || pine(70, false, 4)).draw(3140, gi - 480, || pine(96, false, 5)).draw(1900, gi - 474, || pine(80, false, 6)).tone(0x42586c, 0.24);
    s.draw(3010, gi, || heap(420, 130, &STONE, 3)).draw(2260, gi, || heap(300, 90, &STONE, 5)).tone(0, 0.0);
    s.draw(3250, gi, || belt_tower(330, 210, &STRAW)).draw(3440, gi, || heap(130, 60, &STONE, 8));
    s.draw(2140, gi, || digger(&STRAW)).draw(3590, gi, || hut(190, &TEAL, 2)).draw(1940, gi, || floodlight(170)).draw(3356, gi, || floodlight(190));
    s.draw(2380, gi, || heap(120, 40, &STONE, 11)).draw(3590, gi - 96, || sign("NO HATS, NO BOOTS, NO PROBLEM", &STRAW, INK, 1)).draw(2890, gi, || rock(70, 34, &STONE, 4)).draw(3080, gi, || rock(96, 50, &STONE, 9));
    let r = s.pic(|| rails(220));
    for x in [2520, 2740, 2960, 3180] {
        s.put(r, x, gi + 1);
    }
    for (x, up, h) in [(868, 1120, 380), (1208, 740, 380), (1488, 360, 188), (4492, 1500, 500), (4052, 1000, 500), (3692, 500, 500)] {
        s.draw(x, gi - up + h, move || rungs(h + 8));
    }
    // Along the ledges.
    for (x, up, w) in [(420, 1500, 70), (800, 1120, 110), (1150, 740, 90), (1430, 360, 90), (4550, 1500, 90), (4120, 1000, 110), (3760, 500, 110)] {
        s.draw(x, gi - up, move || railing(w, &STRAW));
    }
    for (i, (x, up)) in [(110, 1500), (210, 1500), (300, 1500), (560, 1120), (700, 1120), (930, 740), (4700, 1500), (4800, 1500), (4980, 1500), (4300, 1000), (4400, 1000)].into_iter().enumerate() {
        let k = i as i32;
        s.draw(x, gi - up + 3, move || pine(110 + k * 23 % 70, false, k + 11));
    }
    for (i, (x, up)) in [(380, 1500), (640, 1120), (1040, 740), (1300, 360), (4620, 1500), (4200, 1000), (3860, 500), (3980, 500)].into_iter().enumerate() {
        let k = i as i32;
        s.draw(x, gi - up + 3, move || if k % 2 == 0 { rock(60 + k * 5, 32, &STONE, k + 40) } else { tufts(60, 20, &OLIVE, &[0xe8d070], k) });
    }
    // The old arm still has its hook.
    s.draw(680, gi - 1512, || truss(440, 18, &RUST)).draw(520, gi - 1512, || truss(18, 90, &RUST)).draw(4880, gi - 1500, || hut(150, &RUST, 5));
    m.toy(v2(880.0, g - 1500.0), (0.5, 0.0), Way::Swing(0.05, 6.0), Steady, || hook(520));
    m.lamp(1940.0, g - 150.0, 330.0, [0.5, 0.48, 0.42], Steady).lamp(3356.0, g - 170.0, 340.0, [0.5, 0.48, 0.42], Steady).lamp(3590.0, g - 50.0, 130.0, WARM, Steady);
    for (x, up, r, w) in [(1300.0, 1700.0, 150.0, 0.32), (3300.0, 1500.0, 190.0, -0.26)] {
        m.toy(v2(x, g - up), (0.5, 0.5), Way::Orbit(r, w, 0.0), Steady, vulture);
    }
    m.air.push(Air { k: AirK::Motes, n: 0.14, wind: 26.0, c: 0xd8dcd0, inside: false });
    m.prop("cart", 2590.0, g).prop("boulder", 2430.0, g).prop("dynamite", 2670.0, g).prop("pickaxe", 2490.0, g).prop("truck", 3160.0, g).prop("drum", 3470.0, g).prop("cone", 2270.0, g).prop("cone", 2310.0, g).prop("barrel", 3690.0 - 220.0, g - 0.0).prop("wrecker", 1010.0, g - 740.0).prop("keg", 620.0, g - 1120.0).prop("sledge", 4160.0, g - 1000.0);
}

pub fn pond(m: &mut Map, g: f32, bank: &[(f32, f32)]) {
    let gi = g as i32;
    let top = gi + 26;
    for (i, x) in [130.0, 300.0, 700.0, 1040.0, 3820.0, 4260.0, 4480.0, 4860.0].into_iter().enumerate() {
        let s = i as i32;
        if i % 2 == 0 {
            plant(m, bank, x, 8.0, move || pine(150 + s * 11 % 60, false, s + 3));
        } else {
            plant(m, bank, x, 10.0, move || tree(140 + s * 9 % 40, 164, &GREEN, s as u64 + 5));
        }
    }
    for (i, x) in [210.0, 440.0, 860.0, 1180.0, 1330.0, 3600.0, 4130.0, 4380.0, 4680.0, 4960.0].into_iter().enumerate() {
        let n = i as i32;
        match i % 4 {
            0 => plant(m, bank, x, 26.0, move || bush(64, 32, &GREEN, n)),
            1 => plant(m, bank, x, 14.0, move || tufts(56, 24, &GREEN, &[0xf4f0e0, 0xf0c040, 0xe07070], n)),
            2 => plant(m, bank, x, 22.0, move || rock(58, 32, &STONE, n)),
            _ => plant(m, bank, x, 14.0, move || fern(48, &GREEN, n)),
        }
    }
    // Reeds along both shores, and weeds on the ground.
    for (i, x) in [1950.0, 2010.0, 2070.0, 3350.0, 3410.0, 3460.0, 3505.0].into_iter().enumerate() {
        plant(m, bank, x, 8.0, move || reeds(46, 74 + i as i32 * 5 % 20, i as i32));
    }
    for (i, x) in [2300.0, 2480.0, 2620.0, 2820.0, 2990.0, 3120.0].into_iter().enumerate() {
        plant(m, bank, x, 8.0, move || reeds(34, 70 + i as i32 * 37 % 60, i as i32 + 20));
        plant(m, bank, x + 44.0, 20.0, move || rock(40 + i as i32 * 7 % 30, 20, &STONE, i as i32 + 50));
    }
    let s = &mut m.set;
    s.draw(2740, gi + 333, chest).draw(3060, gi + 333, anchor);
    s.draw_front(2560, top + 5, || lilies(130, 3)).draw_front(3010, top + 5, || lilies(170, 5)).draw_front(3260, top + 5, || lilies(110, 8));
    // The jetty.
    for (x, h) in [(1896, 60), (2130, 60), (2404, 60)] {
        s.draw(x, gi - 14, move || pipe(h, 5, &WOOD, false));
    }
    s.draw(2013, gi - 44, || rope(232)).draw(2267, gi - 44, || rope(272)).draw(2230, gi - 14, || bench(80)).draw(2372, gi - 14, fishing_rod).draw(2404, gi - 72, || bulkhead(true)).draw(1896, gi - 72, || bulkhead(true)).draw(1880, gi, || guidepost(&["POND", "CAMP"]));
    m.lamp(1896.0, g - 78.0, 130.0, WARM, Steady).lamp(2404.0, g - 78.0, 150.0, WARM, Steady).lamp(2740.0, g + 310.0, 90.0, [0.4, 0.34, 0.12], Pulse(3.0));
    // Somebody camps here.
    s_camp(m, 3980.0, g);
    m.live(Bubbles, v2(2740.0, g + 296.0), v2(0.0, -260.0), 5.0, 5.0, 0xb8dcec).live(Bubbles, v2(3090.0, g + 320.0), v2(0.0, -280.0), 4.0, 6.0, 0xb8dcec);
    for (x, dy, far, s, r) in [(2420.0, 150.0, 460.0, 14.0, &ORANGE), (3140.0, 210.0, -520.0, 17.0, &STEEL), (2560.0, 270.0, 380.0, 12.0, &TEAL), (2900.0, 110.0, -300.0, 11.0, &BRASS)] {
        m.toy(v2(x, g + dy), (0.5, 0.5), Way::Glide(v2(far, 0.0), s), Steady, move || fish(r));
    }
    m.air.push(Air { k: AirK::Leaves, n: 0.06, wind: 18.0, c: 0x8cc850, inside: false });
    m.prop("boat", 2660.0, g + 46.0).prop("bucket", 2310.0, g - 14.0).prop("log", 3890.0, g).prop("log", 4090.0, g).prop("lantern", 3950.0, g).prop("hatchet", 4130.0, g - 0.0).prop("crate", 1420.0, g).prop("ball", 1560.0, g);
}

fn s_camp(m: &mut Map, x: f32, g: f32) {
    let (xi, gi) = (x as i32, g as i32);
    m.set.draw(xi - 170, gi, || tent(156, 116, &TEAL)).draw(xi, gi + 2, super::wild::campfire).draw(xi + 170, gi, sacks);
    m.live(Flame, v2(x, g - 6.0), V2::ZERO, 8.0, 1.0, 0).live(Smoke, v2(x, g - 26.0), v2(20.0, -130.0), 6.0, 5.0, 0x8a8490).lamp(x, g - 20.0, 220.0, WARM, Flicker);
}

/// A slack rope from one post to the next.
fn rope(w: i32) -> Sprite {
    let mut p = Pix::new(w, 26, Mat::Wood);
    for x in 0..w {
        let u = x as f32 / w as f32 * 2.0 - 1.0;
        let y = (12.0 * (1.0 - u * u)) as i32 + 4;
        p.dot(x, y, TAN[3]).dot(x, y + 1, TAN[1]);
    }
    p.done()
}

pub fn moon(m: &mut Map, g: f32, land: &[(f32, f32)]) {
    let gi = g as i32;
    for (i, x) in [200.0, 420.0, 760.0, 1120.0, 1430.0, 2120.0, 3560.0, 4220.0, 4980.0, 5260.0, 5600.0, 5880.0].into_iter().enumerate() {
        let n = i as i32;
        let r = [&VIOLET, &AQUA, &MAGENTA][i % 3];
        match i % 3 {
            0 => plant(m, land, x, 24.0, move || rock(66 + n * 5 % 30, 38, &PLUM, n)),
            1 => plant(m, land, x, 18.0, move || crystals(60, 56, r, n, false)),
            _ => plant(m, land, x, 20.0, move || spike(44, 90 + n * 13 % 60, &PLUM, n, false)),
        }
    }
    for (i, x) in [1180.0, 4250.0, 5640.0].into_iter().enumerate() {
        m.lamp(x, along(land, x) - 26.0, 130.0, [[0.2, 0.44, 0.6], [0.44, 0.24, 0.62], [0.2, 0.44, 0.6]][i], Pulse(5.0));
    }
    let s = &mut m.set;
    s.draw(2690, gi, lander).draw(2790, gi, || moon_flag(&BLUE)).draw(3060, gi, || guidepost(&["HOME 400000 KM", "CRATER"]));
    s.draw(2400, gi - 300, || antenna(96)).draw(2470, gi - 300, || solar(84)).draw(3320, gi - 150, || dish(76)).draw(3230, gi, || stock(70, 70, 3)).draw(3400, gi, || locker(&STEEL, 2));
    // The base.
    s.draw(4560, gi, || dome(300, 170)).draw(4760, gi, || solar(96)).draw(4850, gi, || solar(96)).draw(4350, gi, || dish(104)).draw(4678, gi - 64, || bulkhead(true));
    m.lamp(4530.0, g - 80.0, 260.0, [0.44, 0.6, 0.5], Steady).lamp(4694.0, g - 40.0, 120.0, WARM, Steady).lamp(2400.0, g - 396.0, 90.0, [0.7, 0.16, 0.12], Blink(1.6)).lamp(2700.0, g - 100.0, 70.0, [0.6, 0.2, 0.14], Blink(2.2));
    // Somebody else had less luck.
    s_wreck(m, 3900.0, g + 122.0);
    m.toy(v2(-200.0, g - 620.0), (0.5, 0.5), Way::Pass(v2(6600.0, -160.0), 46.0), Steady, saucer);
    m.prop("deck", 3010.0, g).prop("crate", 3286.0, g).prop("gasbottle", 4470.0 - 60.0, g).prop("ball", 2620.0, g).prop("boulder", 2060.0, g).prop("umbrella", 4640.0, g).prop("radio", 2340.0, g - 300.0);
}

fn s_wreck(m: &mut Map, x: f32, g: f32) {
    let (xi, gi) = (x as i32, g as i32);
    m.set.draw(xi, gi + 4, || wreck(&CRIMSON)).draw(xi - 110, gi - 40, || rock(50, 26, &PLUM, 61)).draw(xi + 120, gi - 44, || rock(40, 22, &PLUM, 62));
    m.live(Smoke, v2(x + 26.0, g - 96.0), v2(14.0, -170.0), 8.0, 7.0, 0x4a4458).live(Sparks, v2(x + 4.0, g - 50.0), v2(30.0, -30.0), 4.0, 3.2, 0xffd060);
}
