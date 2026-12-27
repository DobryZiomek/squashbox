//! The places with walls to look through: a street in the city, a foundry, a laboratory, a farm.

use super::maps::Map;
use super::show::{Air, AirK, Beat, Beat::*, LiveK::*, Way};
use crate::art::{decor::*, decor2::*, scenery2};
use crate::audio::Sfx;
use crate::gfx::dress::{Area, Pic, CUT};
use crate::gfx::pix::pal::*;
use crate::gfx::pix::*;
use crate::gfx::terrain::Skin;
use crate::math::*;

pub const WARM: [f32; 3] = [0.85, 0.64, 0.36];
/// Light that comes through lamp shades and old glass.
const GOLD: u32 = 0xffc46a;

pub type R = (f32, f32, f32, f32);

pub fn area(a: R) -> Area {
    (a.0 as i32, a.1 as i32, a.2 as i32, a.3 as i32)
}

/// A room one looks into: a wall with a skirting board, darker in the corners, with its own light.
pub fn room(m: &mut Map, a: R, light: [f32; 3], skirt: u32, wall: impl Fn(i32, i32) -> u32 + Send + Sync + 'static) {
    let b = area(a);
    let dark = corners(b);
    m.set.paint(b, move |x, y| {
        let up = b.3 - 1 - y;
        let c = match up {
            _ if skirt == 0 => wall(x, y),
            0 => dim(skirt, 0.6),
            1..=5 => skirt,
            6 => mix(skirt, 0xffffff, 0.22),
            _ if y < b.1 + 3 => dim(skirt, 0.9),
            _ => wall(x, y),
        };
        dim(c, dark(x, y))
    });
    m.lit_room(a.0, a.1, a.2, a.3, light);
}

/// A lamp on a cord that sways a little.
pub fn hang(m: &mut Map, x: f32, y: f32, cord: i32, r: &'static Ramp, beat: Beat) {
    m.toy(v2(x, y), (0.5, 0.0), Way::Swing(0.05, 4.0), Steady, move || hanging_lamp(cord, r));
    m.lamp(x, y + cord as f32 + 16.0, 190.0, WARM, beat);
}

/// A lamp in a cage on the ceiling.
pub fn cage(m: &mut Map, x: f32, y: f32, r: f32, c: [f32; 3], beat: Beat) {
    m.set.draw(x as i32, y as i32 + 14, || bulkhead(true));
    m.lamp(x, y + 14.0, r, c, beat);
}

/// A post by the road, with its light.
pub fn post(m: &mut Map, x: f32, g: f32, h: i32) {
    m.set.draw(x as i32, g as i32, move || street_lamp(h, true));
    m.lamp(x + 10.0, g - h as f32 + 16.0, 230.0, [0.85, 0.68, 0.42], Steady);
}

/// Letters made of light. They glow on what is around them, too.
pub fn neon_sign(m: &mut Map, x: f32, y: f32, words: &'static str, c: u32, k: i32, beat: Beat) {
    m.set.draw(x as i32, y as i32, move || neon(words, c, k, false));
    m.toy(v2(x, y), (0.5, 1.0), Way::Still, beat, move || neon(words, c, k, true));
    let (r, g, b) = rgb(c);
    let wide = (words.len() as i32 * k * 6) as f32;
    m.lamp(x, y - 6.0 * k as f32, 70.0 + wide * 0.8, [r, g, b].map(|v| v as f32 / 255.0 * 0.62), beat);
}

/// The front of a house on the other side of the street.
pub struct Front {
    pub x0: i32,
    pub x1: i32,
    pub high: i32,
    /// 0 brick, 1 plaster, 2 boards.
    pub kind: u32,
    pub r: &'static Ramp,
    pub k: f32,
}

pub fn facade(m: &mut Map, g: i32, f: Front, panes: &[Pic]) {
    let (top, kind, r, k) = (g - f.high, f.kind, f.r, f.k);
    m.set.paint((f.x0, top, f.x1, g), move |x, y| {
        let up = g - y;
        // A stone foot, and a ledge above the shops.
        if up < 12 {
            return dim(bricks(x, y * 2, &STONE, 0.8), k);
        }
        if (104..110).contains(&up) {
            return dim(ramp(&STONE, 0.9 - (up == 104) as u32 as f32 * 0.6, x, y), k);
        }
        let c = match kind {
            0 => bricks(x, y, r, k),
            1 => plaster(x, y, r, k),
            _ => boards(x, y, r, k, true),
        };
        // Soot under the ledges.
        dim(c, if (96..104).contains(&up) { 0.8 } else { 1.0 })
    });
    let (x0, x1) = (f.x0, f.x1);
    m.set.paint((x0 - 5, top - 9, x1 + 5, top), move |x, y| {
        let t = [0.95, 0.8, 0.66, 0.5, 0.5, 0.34, 0.6, 0.44, 0.24][(y - top + 9) as usize];
        dim(ramp(&STONE, t - if y > top - 5 && x % 9 < 4 { 0.2 } else { 0.0 }, x, y), k)
    });
    let w = x1 - x0;
    let n = (w / 62).max(1);
    let mut y = top + 20;
    while y + 50 < g - 112 {
        for i in 0..n {
            let x = x0 + (2 * i + 1) * w / (2 * n);
            let h = hash2(x, y, 2003);
            // Most of them are dark at this time.
            let i = if h < 0.52 { (h * 11.0) as usize % 2 } else { 2 + ((h - 0.52) / 0.48 * (panes.len() - 2) as f32) as usize };
            m.set.put(panes[i.min(panes.len() - 1)], x, y + 47);
        }
        y += 68;
    }
}

// ---- downtown ----------------------------------------------------------------------------

pub fn downtown() -> Map {
    let (g, by) = (1900.0, 2560.0);
    let gi = g as i32;
    let mut m = Map::new(v2(6144.0, by), g, v2(2790.0, g - 100.0), scenery2::city);
    (m.ambient, m.ambience, m.room) = ([0.56, 0.52, 0.7], Sfx::City, 0.2);
    m.ends(Skin::Concrete);
    // The street, with a sewer below that can be reached through two shafts.
    m.block(48.0, g, 1080.0, by, Skin::Soil).block(1080.0, g, 2100.0, by, Skin::Concrete);
    m.block(2164.0, g, 3566.0, g + 44.0, Skin::Asphalt);
    m.block(2100.0, g + 230.0, 2420.0, by, Skin::Brick).block(2420.0, g + 300.0, 3310.0, by, Skin::Brick).block(3310.0, g + 230.0, 3630.0, by, Skin::Brick);
    m.block(3630.0, g, 4330.0, by, Skin::Asphalt).block(4330.0, g, 5540.0, by, Skin::Concrete).block(5540.0, g, 6096.0, by, Skin::Soil);

    let s = &mut m.set;
    let panes = [
        s.pic(|| window(34, 44, &STONE, Pane::Dark, 1)),
        s.pic(|| window(34, 44, &STONE, Pane::Dark, 4)),
        s.pic(|| window(34, 44, &STONE, Pane::Lit(GOLD), 1)),
        s.pic(|| window(34, 44, &STONE, Pane::Lit(0xffe0a0), 3)),
        s.pic(|| window(34, 44, &STONE, Pane::Lit(GOLD), 6)),
        s.pic(|| window(34, 44, &STONE, Pane::Lit(0xffb050), 9)),
        s.pic(|| window(34, 44, &STONE, Pane::Lit(0x9ad0f0), 12)),
        s.pic(|| window(34, 44, &STONE, Pane::Lit(GOLD), 15)),
    ];
    for f in [
        Front { x0: 2080, x1: 2420, high: 398, kind: 0, r: &BRICK, k: 0.72 },
        Front { x0: 2420, x1: 2690, high: 304, kind: 1, r: &TEAL, k: 0.66 },
        Front { x0: 2690, x1: 3160, high: 440, kind: 1, r: &PLUM, k: 0.8 },
        Front { x0: 3160, x1: 3420, high: 336, kind: 0, r: &STONE, k: 0.7 },
        Front { x0: 3420, x1: 3700, high: 292, kind: 1, r: &ROSE, k: 0.6 },
    ] {
        facade(&mut m, gi, f, &panes);
    }
    let s = &mut m.set;
    s.draw(2200, gi, || shop(150, 72, &GREEN, GOLD, 0, 1)).draw(2200, gi - 62, || awning(164, &GREEN)).draw(2200, gi - 84, || sign("FRESH MARROWS", &GREEN, CREAM, 1)).draw(2342, gi, || door(34, 74, &GREEN, Some(GOLD), 1));
    s.draw(2606, gi, || shop(112, 64, &PLUM, 0xff9a8a, 2, 3)).draw(2490, gi, || door(34, 74, &CRIMSON, Some(0xff9a6a), 2));
    s.draw(2925, gi - 80, || marquee(262, "NOW SHOWING", "ATTACK OF THE VINE")).draw(2885, gi, || door(36, 76, &CRIMSON, Some(GOLD), 1)).draw(2965, gi, || door(36, 76, &CRIMSON, Some(GOLD), 2));
    for (i, x) in [2740, 2784, 3066, 3110].into_iter().enumerate() {
        s.draw(x, gi - 24, move || poster(i as i32));
    }
    s.draw(3250, gi, || shop(118, 68, &CRIMSON, GOLD, 1, 2)).draw(3250, gi - 58, || awning(130, &CRIMSON)).draw(3250, gi - 82, || sign("PULP BOOKS", &CRIMSON, CREAM, 1)).draw(3360, gi, || door(34, 74, &BROWN, None, 1));
    s.draw(3520, gi, || shop(130, 70, &TEAL, 0xffd890, 3, 4)).draw(3520, gi - 60, || awning(142, &TEAL)).draw(3520, gi - 84, || sign("PIE HOUSE", &TEAL, CREAM, 1)).draw(3640, gi, || door(34, 74, &TEAL, Some(GOLD), 2));
    s.draw(2150, gi - 398 - 9, || roof_tank()).draw(2360, gi - 407, || antenna(56)).draw(3380, gi - 345, || antenna(44)).draw(3480, gi - 301, aircon).draw(2470, gi - 313, aircon).draw(2650, gi - 313, || antenna(50));
    s.draw(3158, gi, hydrant).draw(3414, gi, || bin(&GREEN));
    neon_sign(&mut m, 2596.0, g - 82.0, "SEEDY BAR", 0xff5a8a, 2, Faulty);
    neon_sign(&mut m, 2925.0, g - 140.0, "RIND", 0xffb83a, 5, Steady);
    for i in 0..3 {
        m.toy(v2(2925.0, g - 77.0 + i as f32 * 0.001), (0.5, 1.0), Way::Still, Blink(0.9 + i as f32 * 0.14), move || bulbs(268, 50, i, 0xffd860));
    }
    for (x, r) in [(2200.0, 170.0), (2606.0, 130.0), (2925.0, 220.0), (3250.0, 150.0), (3520.0, 160.0)] {
        m.lamp(x, g - 40.0, r, [0.7, 0.5, 0.28], Steady);
    }
    for x in [2450.0, 2690.0, 3160.0, 3690.0] {
        post(&mut m, x, g, 156);
    }
    m.live(Steam, v2(2800.0, g), v2(8.0, -74.0), 6.0, 3.4, 0xb4b4cc);
    m.prop("truck", 2420.0, g).prop("table", 2560.0, g).prop("chair", 2510.0, g).prop_left("chair", 2614.0, g).prop("bucket", 3320.0, g).prop("plank", 2132.0, g).prop("plank", 3598.0, g);

    sewer(&mut m, g);
    open_house(&mut m, g);

    // The alley between the house and the shops.
    let s = &mut m.set;
    s.paint((1930, gi - 236, 2080, gi), |x, y| bricks(x, y, &BRICK, 0.5));
    s.draw(2036, gi, dumpster).draw(1964, gi - 28, || poster(4)).draw(2050, gi - 70, aircon).draw(2010, gi - 150, aircon).draw(1985, gi, brazier).draw(1970, gi - 122, || rungs(122)).draw(1970, gi, || rungs(116));
    m.live(Flame, v2(1985.0, g - 32.0), V2::ZERO, 7.0, 1.0, 0);
    m.prop("tyre", 1946.0, g).prop("box", 2076.0, g);

    site(&mut m, g);
    station(&mut m, g);
    m.air.push(Air { k: AirK::Rain, n: 0.16, wind: -70.0, c: 0x6c7cac, inside: false });
    m.cast = vec![("pumpkin", -64.0, 0.0, false), ("butternut", 40.0, 0.0, true), ("radio", 96.0, 0.0, false)];
    m.card = Some(v2(2700.0, g - 96.0));
    m
}

fn sewer(m: &mut Map, g: f32) {
    let gi = g as i32;
    let wall = move |x: i32, y: i32| {
        let up = gi + 300 - y;
        // Rounded like a barrel, wet towards the bottom.
        let arch = ((x - 2100) % 306 - 153).abs() as f32 / 153.0;
        let k = 0.5 - (arch.powi(6)) * 0.2 - ((y - gi - 44) as f32 / 300.0) * 0.1;
        let c = bricks(x, y, &BRICK, k);
        let slime = noise2(x as f32 * 0.09, 0.0, 2011) * 60.0 + 60.0;
        if (up as f32) < slime + bayer(x, y) * 26.0 { mix(c, 0x35563a, 0.5) } else { c }
    };
    let light = [0.42, 0.5, 0.46];
    room(m, (2100.0, g + 44.0, 3630.0, g + 300.0), light, 0, wall);
    for x in [2100.0, 3566.0] {
        room(m, (x, g, x + 64.0, g + 44.0), light, 0, wall);
    }
    m.pool(2420.0, 3310.0, g + 240.0, g + 300.0, 5);
    let s = &mut m.set;
    let p = s.pic(|| pipe(480, 12, &RUST, true));
    s.put(p, 2420, gi + 74).put(p, 2896, gi + 74).put(p, 3370, gi + 74);
    let o = s.pic(|| outlet(40));
    s.put(o, 2520, gi + 150).put(o, 2960, gi + 160).put(o, 3230, gi + 146);
    s.draw(2132, gi + 230, || rungs(226)).draw(3598, gi + 230, || rungs(226));
    s.draw(2300, gi + 190, || graffiti("SEEDS", &TEAL, INK, 3)).draw(3440, gi + 200, || warning(2));
    // Holes for somebody small.
    s.paint((3330, gi + 216, 3348, gi + 230), move |x, y| if (x - 3339).pow(2) + (y - gi - 230).pow(2) < 81 { 0x0c0a10 } else { 0 });
    s.paint((3540, gi + 216, 3558, gi + 230), move |x, y| if (x - 3549).pow(2) + (y - gi - 230).pow(2) < 81 { 0x0c0a10 } else { 0 });
    m.toy(v2(3329.0, g + 230.0), (0.0, 1.0), Way::Pass(v2(200.0, 0.0), 5.0), Steady, rat);
    m.live(Fall, v2(2960.0, g + 148.0), v2(0.0, 94.0), 16.0, 1.0, 0x86c86a);
    for (x, every) in [(2560.0, 2.9), (2770.0, 3.7), (3130.0, 2.3), (3260.0, 4.4)] {
        m.live(Drip, v2(x, g + 76.0), v2(0.0, 164.0), 1.0, every, 0x9ad890);
    }
    for (x, beat) in [(2240.0, Steady), (2700.0, Faulty), (3090.0, Steady), (3480.0, Faulty)] {
        cage(m, x, g + 44.0, 190.0, [0.7, 0.66, 0.42], beat);
    }
    m.prop("barrel", 2220.0, g + 230.0).prop("crate", 2360.0, g + 230.0).prop("lantern", 3400.0, g + 230.0);
}

/// Three floors, a roof and a fire escape. The front wall is missing, so that one can look in.
fn open_house(m: &mut Map, g: f32) {
    let gi = g as i32;
    let (f1, f2, roof) = (g - 122.0, g - 244.0, g - 366.0);
    m.block(1180.0, roof - 26.0, 1196.0, g, Skin::Brick);
    m.block(1914.0, g - 110.0, 1930.0, g - 84.0, Skin::Brick).block(1914.0, f1 - 110.0, 1930.0, f1 - 82.0, Skin::Brick).block(1914.0, roof - 26.0, 1930.0, f2 + 12.0, Skin::Brick);
    for y in [f1, f2, roof] {
        m.block(1196.0, y, 1914.0, y + 12.0, Skin::Planks);
    }
    m.block(1548.0, f1 - 110.0, 1556.0, f1 - 84.0, Skin::Plaster).block(1590.0, f2 - 110.0, 1598.0, f2 - 84.0, Skin::Plaster);
    m.block(1930.0, f1, 2010.0, f1 + 6.0, Skin::Plate).block(1930.0, f2, 2010.0, f2 + 6.0, Skin::Plate);

    let lamp = [0.62, 0.56, 0.52];
    // The shop.
    room(m, (1196.0, g - 110.0, 1914.0, g), lamp, WOOD[1], move |x, y| if y > gi - 42 { boards(x, y, &WOOD, 0.62, false) } else if y > gi - 45 { dim(WOOD[4], 0.6) } else { paper(x, y, &MINT, 0, 0.72) });
    let s = &mut m.set;
    s.tone(0x3a2c38, 0.16);
    s.draw(1282, gi, || preserves(140, 88, 3)).draw(1500, gi, || counter(120, &WOOD)).draw(1500, gi - 58, || shelf(90, 5)).draw(1392, gi, sacks).draw(1500, gi - 88, || sign("SQUASH & SONS", &WOOD, CREAM, 1)).draw(1690, gi, || stairs(116, 76, &WOOD)).draw(1868, gi, || stock(80, 84, 2)).draw(1600, gi - 34, || clock(true));
    for x in [1340.0, 1590.0, 1800.0] {
        hang(m, x, g - 110.0, 10, &GREEN, Steady);
    }
    m.prop("barrel", 1580.0, g).prop("crate", 1780.0, g).prop("box", 1780.0, g - 34.0).prop("safe", 1446.0, g);

    // Living room and kitchen.
    let y = f1 as i32;
    room(m, (1196.0, f1 - 110.0, 1556.0, f1), lamp, WHITEWASH[2], |x, y| paper(x, y, &ROSE, 0, 0.74));
    room(m, (1556.0, f1 - 110.0, 1914.0, f1), [0.7, 0.68, 0.6], STONE[2], move |x, yy| if yy > y - 50 { tiles(x, yy, 9, &WHITEWASH, 0.76) } else { plaster(x, yy, &STRAW, 0.8) });
    let s = &mut m.set;
    s.draw(1238, y - 36, || window(40, 50, &WHITEWASH, Pane::Sky, 3)).draw(1330, y - 58, || painting(46, 34, 0)).draw(1420, y - 60, || painting(28, 38, 1)).draw(1518, y, || bookcase(50, 86, 1)).draw(1470, y, || clock(false)).draw(1228, y, || pot_plant(1));
    s.draw(1672, y - 60, || cupboards(120, &TEAL)).draw(1672, y, || counter(120, &TEAL)).draw(1758, y, stove).draw(1836, y - 40, || window(48, 44, &WHITEWASH, Pane::Sky, 5));
    m.toy(v2(1470.0, f1 - 58.0), (0.5, 0.0), Way::Swing(0.2, 1.6), Steady, pendulum);
    hang(m, 1376.0, f1 - 110.0, 16, &CRIMSON, Steady);
    hang(m, 1800.0, f1 - 110.0, 14, &TEAL, Steady);
    m.live(Steam, v2(1752.0, f1 - 52.0), v2(4.0, -34.0), 3.0, 2.6, 0xe8e4e0);
    m.prop("sofa", 1330.0, f1).prop("piano", 1428.0, f1).prop("fridge", 1584.0, f1).prop("table", 1836.0, f1).prop("chair", 1786.0, f1).prop("pan", 1826.0, f1 - 32.0).prop("cleaver", 1854.0, f1 - 32.0);

    // Bedroom and bathroom.
    let y = f2 as i32;
    room(m, (1196.0, f2 - 110.0, 1598.0, f2), [0.5, 0.48, 0.58], WHITEWASH[1], |x, y| paper(x, y, &BLUE, 2, 0.7));
    room(m, (1598.0, f2 - 110.0, 1914.0, f2), [0.72, 0.74, 0.76], STEEL[2], |x, y| tiles(x, y, 10, &GLASS, if y % 60 < 10 { 0.66 } else { 0.8 }));
    let s = &mut m.set;
    s.draw(1268, y, || bed(118, &CRIMSON)).draw(1268, y - 62, || painting(40, 30, 6)).draw(1376, y, wardrobe).draw(1452, y - 34, || window(44, 52, &WHITEWASH, Pane::Sky, 7)).draw(1452, y, radiator).draw(1530, y - 50, || shelf(60, 9));
    s.draw(1634, y, sink).draw(1688, y, toilet).draw(1740, y - 30, || window(28, 34, &WHITEWASH, Pane::Dark, 2));
    hang(m, 1410.0, f2 - 110.0, 12, &BLUE, Steady);
    hang(m, 1770.0, f2 - 110.0, 8, &GLASS, Faulty);
    m.prop("chair", 1540.0, f2).prop("ball", 1500.0, f2).prop("bathtub", 1838.0, f2).prop("duck", 1880.0, f2 - 42.0);

    // The roof.
    let y = roof as i32;
    let s = &mut m.set;
    s.tone(0, 0.0);
    s.paint((1850, y - 62, 1886, y), |x, y| bricks(x, y, &BRICK, 0.8)).fill((1846, y - 68, 1890, y - 62), STONE[2]);
    s.draw(1286, y, || roof_tank()).draw(1420, y, || antenna(70)).draw(1470, y, aircon);
    s.draw(1650, y, || truss(180, 12, &IRON));
    neon_sign(m, 1650.0, roof - 10.0, "GOURD HOTEL", 0xff6a4a, 2, Steady);
    m.live(Smoke, v2(1868.0, roof - 70.0), v2(30.0, -110.0), 9.0, 7.0, 0x6a6478);
    m.prop("chair", 1540.0, roof).prop("umbrella", 1780.0, roof);
}

fn site(m: &mut Map, g: f32) {
    let gi = g as i32;
    for x in [230.0, 450.0, 670.0, 890.0] {
        m.block(x, g - 390.0, x + 12.0, g, Skin::Plate);
    }
    m.block(230.0, g - 128.0, 682.0, g - 118.0, Skin::Plate).block(450.0, g - 256.0, 902.0, g - 246.0, Skin::Plate).block(230.0, g - 390.0, 682.0, g - 380.0, Skin::Plate);
    let s = &mut m.set;
    s.draw(540, gi, || crane(640, 640, &BRASS));
    s.paint((48, gi - 62, 1080, gi), |x, y| boards(x, y, &TAN, if (y + 62).rem_euclid(1900) < 6 { 0.4 } else { 0.5 }, false));
    for (i, x) in [130, 166, 560, 780, 990].into_iter().enumerate() {
        s.draw(x, gi - 14, move || poster(i as i32 * 3 + 1));
    }
    s.draw(334, gi - 14, || warning(3)).draw(970, gi - 66, || sign("DANGER - DIG HERE", &BRASS, INK, 1));
    m.toy(v2(860.0, g - 594.0), (0.5, 0.0), Way::Swing(0.1, 5.2), Steady, || hook(190));
    m.lamp(456.0, g - 150.0, 260.0, [0.85, 0.8, 0.66], Steady).lamp(896.0, g - 270.0, 260.0, [0.85, 0.8, 0.66], Steady).lamp(240.0, g - 60.0, 200.0, [0.8, 0.7, 0.5], Faulty);
    m.prop("mixer", 1000.0, g).prop("cart", 780.0, g).prop("girder", 340.0, g - 128.0).prop("girder", 340.0, g - 146.0).prop("beam", 780.0, g - 256.0).prop("pane", 610.0, g - 128.0);
    m.prop("cinder", 560.0, g).prop("cinder", 596.0, g).prop("cinder", 578.0, g - 17.0).prop("scaffold", 130.0, g).prop("barrel", 330.0, g).prop("bucket", 370.0, g).prop("sandbag", 420.0, g).prop("ladder", 700.0, g);
    m.prop("shovel", 940.0, g).prop("pickaxe", 520.0, g - 128.0).prop("sledge", 640.0, g - 256.0);
}

fn station(m: &mut Map, g: f32) {
    let (gi, deck) = (g as i32, g - 250.0);
    let d = deck as i32;
    m.block(3700.0, deck, 6096.0, deck + 14.0, Skin::Concrete).block(3730.0, deck - 116.0, 4240.0, deck - 108.0, Skin::Plate);
    // A long row of arches.
    m.set.paint((3700, d + 14, 6096, gi), move |x, y| {
        let u = ((x - 3700).rem_euclid(342) - 171) as f32;
        let r = 142.0f32;
        let far = if y < gi - 64 { u.span((gi - 64 - y) as f32) } else { u.abs() };
        if far < r {
            // The dark side of the arch.
            if u > r - 16.0 - (gi - y) as f32 * 0.02 && far > r - 14.0 { bricks(x, y, &BRICK, 0.34) } else { 0 }
        } else if far < r + 9.0 {
            let a = if y < gi - 64 { (((gi - 64 - y) as f32).atan2(u) * 11.0) as i32 } else { y / 11 };
            dim(if a & 1 == 0 { STONE[3] } else { STONE[2] }, 0.62)
        } else {
            bricks(x, y, &BRICK, 0.54)
        }
    });
    let s = &mut m.set;
    s.paint((3740, d - 108, 4230, d), move |x, y| if y > d - 34 { tiles(x, y, 9, &WHITEWASH, 0.6) } else { boards(x, y, &TEAL, 0.56, false) });
    let w = s.pic(|| window(50, 44, &WHITEWASH, Pane::Lit(GOLD), 3));
    for x in [3790, 3860, 4110, 4180] {
        s.put(w, x, d - 38);
    }
    s.draw(3985, d - 78, || sign("CENTRAL", &BLUE, WHITE, 2)).draw(3985, d - 50, || clock(true)).draw(3985, d, || bench(90));
    for x in [3736, 4234] {
        s.draw(x, d, || pipe(108, 6, &IRON, false));
    }
    s.draw(3846, gi, || stairs(236, 216, &STEEL)).draw(4060, gi, || parked(&STRAW));
    s.draw(4214, gi, || stall(130, &CRIMSON, 0)).draw(4556, gi, || stall(120, &BLUE, 2));
    m.toy(v2(6700.0, deck), (0.0, 1.0), Way::Glide(v2(-2900.0, 0.0), 46.0), Steady, || train(560));
    for x in [3800.0, 3985.0, 4170.0] {
        m.lamp(x, deck - 60.0, 170.0, WARM, Steady);
    }
    m.lamp(4214.0, g - 60.0, 160.0, WARM, Steady).lamp(4556.0, g - 60.0, 160.0, WARM, Steady);
    // Something to ride on.
    m.ground(&[(4700.0, g - 88.0), (4712.0, g - 54.0), (4736.0, g - 26.0), (4772.0, g - 8.0), (4820.0, g)], g + 2.0, Skin::Concrete);
    m.ground(&[(5380.0, g), (5428.0, g - 8.0), (5464.0, g - 26.0), (5488.0, g - 54.0), (5500.0, g - 88.0)], g + 2.0, Skin::Concrete);
    m.poly(&[(5040.0, g + 1.0), (5092.0, g - 34.0), (5176.0, g - 34.0), (5228.0, g + 1.0)], Skin::Concrete);
    let s = &mut m.set;
    s.paint((4730, gi - 130, 5480, gi), |x, y| plaster(x, y, &CONCRETE, 0.62));
    s.draw(4850, gi - 34, || graffiti("GOURD", &MAGENTA, INK, 5)).draw(5030, gi - 48, || graffiti("RIPE", &AQUA, 0x1c2450, 5)).draw(5190, gi - 40, || graffiti("PULP", &STRAW, 0x7a2030, 5)).draw(5370, gi - 40, || graffiti("SEED", &GREEN, INK, 5));
    post(m, 4700.0, g, 150);
    post(m, 5520.0, g, 150);
    m.prop("deck", 4950.0, g).prop("tyre", 5262.0, g).prop("cone", 5304.0, g).prop("cone", 5340.0, g);
    // The park.
    let s = &mut m.set;
    s.draw(5640, gi + 3, || tree(170, 196, &GREEN, 5)).draw(5960, gi + 3, || tree(190, 206, &GREEN, 8)).draw(5800, gi, || bench(80)).draw(5720, gi + 2, || bush(64, 34, &GREEN, 3)).draw(5880, gi + 2, || bush(54, 28, &GREEN, 4)).draw(5850, gi, || bin(&TEAL));
    post(m, 5762.0, g, 140);
}

// ---- the foundry -------------------------------------------------------------------------

pub fn foundry() -> Map {
    let (g, by) = (1500.0, 2048.0);
    let gi = g as i32;
    let top = g - 640.0;
    let mut m = Map::new(v2(5120.0, by), g, v2(1560.0, g - 100.0), scenery2::works);
    (m.ambient, m.ambience, m.room, m.temp) = ([0.6, 0.5, 0.48], Sfx::Furnace, 0.55, 34.0);
    m.block(0.0, 0.0, 96.0, by, Skin::Plate).block(5024.0, 0.0, 5120.0, by, Skin::Plate).block(96.0, 0.0, 5024.0, top, Skin::Plate);
    m.block(96.0, g, 1840.0, by, Skin::Concrete).block(2740.0, g, 5024.0, by, Skin::Concrete);
    // A river of molten iron.
    m.ground(&[(1840.0, g), (1900.0, g), (1950.0, g + 96.0), (2030.0, g + 150.0), (2550.0, g + 150.0), (2630.0, g + 96.0), (2680.0, g), (2740.0, g)], by, Skin::Basalt);
    m.pool(1900.0, 2680.0, g + 26.0, g + 150.0, 6);
    // A catwalk over it, with two places to mind.
    m.poly(&[(1560.0, g), (1770.0, g - 150.0), (1770.0, g - 142.0), (1572.0, g)], Skin::Plate).poly(&[(3010.0, g), (2800.0, g - 150.0), (2800.0, g - 142.0), (2998.0, g)], Skin::Plate);
    for (a, b) in [(1770.0, 2060.0), (2140.0, 2420.0), (2500.0, 2800.0)] {
        m.block(a, g - 150.0, b, g - 142.0, Skin::Plate);
        m.set.draw(((a + b) * 0.5) as i32, gi - 150, move || railing((b - a) as i32, &BRASS));
        for x in [a + 20.0, b - 20.0] {
            m.set.fill((x as i32, top as i32, x as i32 + 2, gi - 182), IRON[2]);
        }
    }
    // Furnaces along the wall, and what comes out of them.
    let s = &mut m.set;
    let f = s.pic(|| furnace(210, 190));
    let p = s.pic(|| pipe(450, 34, &IRON, false));
    for x in [420, 740, 1060] {
        s.put(p, x, gi - 190).put(f, x, gi);
    }
    s.draw(740, gi - 214, || sign("NO CANDLES", &BRASS, INK, 2)).draw(1230, gi - 40, || warning(0)).draw(1330, gi, || console(120, 60, 3)).draw(1330, gi - 84, || warning(1)).draw(1470, gi, || vessel(90, 170, &RUST));
    for x in [420.0, 740.0, 1060.0] {
        m.lamp(x, g - 60.0, 260.0, [0.95, 0.5, 0.18], Flicker);
        m.live(Sparks, v2(x + 70.0, g - 60.0), v2(130.0, -150.0), 1.0, 2.6, 0);
    }
    // The ladles run along a rail under the roof.
    let y = top + 60.0;
    let t = m.set.pic(|| truss(512, 22, &BRASS));
    for i in 0..10 {
        m.set.put(t, 96 + 256 + i * 512, y as i32);
    }
    m.toy(v2(980.0, y), (0.5, 0.0), Way::Glide(v2(1400.0, 0.0), 44.0), Steady, || ladle(190));
    m.toy(v2(2900.0, y), (0.5, 0.0), Way::Glide(v2(1500.0, 0.0), 58.0), Steady, || ladle(120));
    m.live(Fall, v2(2290.0, top + 150.0), v2(0.0, g + 26.0 - top - 150.0), 16.0, 1.0, lit(0xffa83a, 255));
    m.set.draw(2290, top as i32 + 170, || pipe(170, 30, &IRON, false));
    m.live(Smoke, v2(2100.0, g + 20.0), v2(20.0, -260.0), 14.0, 7.0, 0x4a3c42).live(Smoke, v2(2500.0, g + 20.0), v2(-20.0, -260.0), 14.0, 8.0, 0x4a3c42);
    // The stamping hall: gears that have turned for a hundred years.
    m.toy(v2(3270.0, g - 330.0), (0.5, 0.5), Way::Spin(0.5), Steady, || gear(180, 24, &BRASS));
    m.toy(v2(3398.0, g - 270.0), (0.5, 0.5), Way::Spin(-0.9), Steady, || gear(100, 14, &IRON));
    m.toy(v2(3470.0, g - 334.0), (0.5, 0.5), Way::Spin(1.1), Steady, || gear(86, 12, &STEEL));
    m.toy(v2(3200.0, g - 150.0), (0.5, 1.0), Way::Glide(v2(0.0, 98.0), 2.4), Steady, || press_head(110, 330));
    m.block(3130.0, g - 40.0, 3270.0, g, Skin::Plate);
    m.live(Sparks, v2(3200.0, g - 44.0), v2(160.0, -120.0), 1.0, 2.4, 0).live(Steam, v2(3140.0, g - 60.0), v2(-40.0, -90.0), 9.0, 2.4, 0xd8d0cc);
    m.lamp(3200.0, g - 70.0, 200.0, [0.9, 0.55, 0.25], Flicker);
    m.set.draw(3420, gi - 30, || warning(3)).draw(3370, gi, || lab_bench_steel(150));

    // The control room stands on legs.
    let f = g - 230.0;
    m.block(3700.0, f, 4400.0, f + 10.0, Skin::Plate).block(3700.0, f - 126.0, 4400.0, f - 116.0, Skin::Plate).block(4392.0, f - 116.0, 4400.0, f, Skin::Plate);
    m.poly(&[(3400.0, g), (3700.0, f), (3700.0, f + 10.0), (3414.0, g)], Skin::Plate);
    room(&mut m, (3700.0, f - 116.0, 4392.0, f), [0.62, 0.66, 0.72], IRON[1], |x, y| plates(x, y, &STEEL, 0.62));
    let (s, y) = (&mut m.set, f as i32);
    s.draw(3830, y, || console(150, 54, 7)).draw(3990, y, || console(130, 54, 9)).draw(3800, y - 62, || screen(64, 40, 3, 0xffb84a, 1)).draw(3876, y - 62, || screen(64, 40, 0, 0x7af08a, 2)).draw(3990, y - 60, || window(110, 44, &STEEL, Pane::Sky, 4)).draw(4120, y, || locker(&RUST, 2)).draw(4230, y, || locker(&TEAL, 5)).draw(4330, y - 40, || clock(true));
    hang(&mut m, 3850.0, f - 116.0, 8, &STEEL, Steady);
    hang(&mut m, 4180.0, f - 116.0, 8, &STEEL, Faulty);
    m.set.draw(3560, gi, || railing_slope(300, 230, &BRASS));
    // Below it, the store.
    let s = &mut m.set;
    s.paint((3700, gi - 220, 4392, gi), |x, y| bricks(x, y, &BRICK, 0.44));
    s.draw(3800, gi, || stock(170, 170, 1)).draw(4000, gi, || stock(170, 130, 4)).draw(4270, gi, || vessel(110, 190, &STEEL));
    for x in [3712, 4384] {
        s.draw(x, gi, || pipe(220, 10, &IRON, false));
    }
    cage(&mut m, 3900.0, g - 220.0, 210.0, WARM, Steady);
    cage(&mut m, 4150.0, g - 220.0, 210.0, WARM, Faulty);
    // Scrap and coal at both ends.
    m.poly(&[(96.0, g), (96.0, g - 130.0), (150.0, g - 120.0), (250.0, g - 40.0), (300.0, g)], Skin::Basalt).poly(&[(4760.0, g), (4860.0, g - 90.0), (4960.0, g - 150.0), (5024.0, g - 160.0), (5024.0, g)], Skin::Basalt);
    m.set.draw(4560, gi, || vessel(120, 230, &RUST)).draw(4690, gi, || pipe(420, 22, &RUST, false));
    m.live(Steam, v2(4690.0, g - 210.0), v2(60.0, -40.0), 8.0, 2.0, 0xe0dcd8);
    for x in [600.0, 1400.0, 3000.0, 4600.0] {
        m.lamp(x, top + 130.0, 420.0, [0.42, 0.3, 0.2], Steady);
    }
    m.prop("anvil", 1650.0, g).prop("sledge", 1720.0, g).prop("cart", 900.0, g).prop("girder", 560.0, g).prop("girder", 560.0, g - 18.0).prop("barrel", 1190.0, g).prop("hotplate", 3040.0, g).prop("cannonball", 1260.0, g).prop("cannonball", 1280.0, g).prop("cannonball", 1270.0, g - 16.0);
    m.prop("gasbottle", 4080.0, g).prop("gasbottle", 4104.0, g).prop("crate", 4180.0, g).prop("crate", 4180.0, g - 34.0).prop("chair", 3910.0, f).prop("table", 4060.0, f).prop("wrench", 4060.0, f - 32.0).prop("motor", 4480.0, g).prop("wheel_big", 2900.0, g);
    m.air.push(Air { k: AirK::Embers, n: 0.3, wind: 8.0, c: 0xff9a3a, inside: true });
    m.cast = vec![("calabash", 40.0, 0.0, false), ("cuke", -40.0, 0.0, false), ("mallet", -6.0, 0.0, false)];
    m.card = Some(v2(1800.0, g - 90.0));
    m
}

/// A steel table with clamps.
fn lab_bench_steel(w: i32) -> Sprite {
    let mut p = pix(w, 40);
    p.rect(0, 0, w, 6, STEEL[2]).rect(0, 0, w, 1, STEEL[4]).rect(6, 6, 6, 34, IRON[2]).rect(w - 12, 6, 6, 34, IRON[2]).rect(6, 26, w - 12, 4, IRON[1]);
    p.done()
}

/// The handrail of a ramp that goes up to the right.
fn railing_slope(w: i32, h: i32, r: &Ramp) -> Sprite {
    let mut p = pix(w, h + 34);
    for x in 0..w {
        let y = h - x * h / w;
        p.rect(x, y, 1, 3, r[2]).dot(x, y, r[4]).rect(x, y + 16, 1, 2, r[1]);
        if x % 26 < 2 {
            p.rect(x, y, 1, 34, r[2 + (x % 26 == 0) as usize]);
        }
    }
    p.done()
}

// ---- the laboratory ----------------------------------------------------------------------

pub fn laboratory() -> Map {
    let (g, by) = (1500.0, 2048.0);
    let (gi, f) = (g as i32, g - 340.0);
    let fi = f as i32;
    let up = f - 140.0;
    let mut m = Map::new(v2(5120.0, by), g, v2(2040.0, g - 110.0), scenery2::bunker);
    (m.ambient, m.ambience, m.room) = ([0.8, 0.84, 0.9], Sfx::Room, 0.45);
    m.block(0.0, 0.0, 300.0, by, Skin::Concrete).block(4820.0, 0.0, 5120.0, by, Skin::Concrete).block(300.0, 0.0, 4820.0, up, Skin::Concrete);
    m.block(300.0, g, 2160.0, by, Skin::Tiles).block(2620.0, g, 4820.0, by, Skin::Tiles).block(2160.0, g + 170.0, 2620.0, by, Skin::Plate);
    m.block(300.0, f, 1600.0, f + 14.0, Skin::Plate).block(3000.0, f, 4820.0, f + 14.0, Skin::Plate);
    // Two balconies in the big hall, and a narrow bridge between them.
    m.block(1600.0, f, 1860.0, f + 10.0, Skin::Plate).block(2740.0, f, 3000.0, f + 10.0, Skin::Plate).block(1960.0, f, 2640.0, f + 8.0, Skin::Plate);
    // Walls with doorways.
    let door = 92.0;
    for (x, y0, y1) in [(900.0, up, f), (1600.0, up, f), (1600.0, f + 14.0, g), (3000.0, up, f), (3000.0, f + 14.0, g), (3780.0, up, f), (3960.0, f + 14.0, g), (900.0, f + 14.0, g)] {
        m.block(x - 8.0, y0, x + 8.0, y1 - door, Skin::Plaster);
    }
    m.pool(2160.0, 2620.0, g + 24.0, g + 170.0, 5);

    let cold = [0.76, 0.82, 0.88];
    let clean = |x: i32, y: i32| tiles(x, y, 16, &WHITEWASH, 0.78);
    // Upstairs: lockers, watch room, servers, greenhouse.
    room(&mut m, (300.0, up, 900.0, f), cold, STEEL[2], move |x, y| if (fi - 56..fi - 48).contains(&y) { dim(TEAL[3], 0.8) } else { plaster(x, y, &WHITEWASH, 0.78) });
    room(&mut m, (900.0, up, 1600.0, f), [0.5, 0.58, 0.7], IRON[1], |x, y| plates(x, y, &STEEL, 0.6));
    room(&mut m, (3000.0, up, 3780.0, f), [0.36, 0.44, 0.6], IRON[1], |x, y| plates(x, y, &IRON, 0.8));
    room(&mut m, (3780.0, up, 4820.0, f), [0.58, 0.5, 0.64], STEEL[2], clean);
    // Downstairs: test chamber, store, hall, reactor, quarantine.
    room(&mut m, (300.0, f + 14.0, 900.0, g), [0.6, 0.62, 0.64], CONCRETE[1], |x, y| plaster(x, y, &CONCRETE, 0.7));
    room(&mut m, (900.0, f + 14.0, 1600.0, g), [0.98, 0.98, 0.98], 0, move |x, y| {
        // A measuring wall, in half metres.
        let (u, v) = ((x - 900).rem_euclid(32), (gi - y).rem_euclid(32));
        let c = tiles(x, gi - y, 16, &WHITEWASH, 0.84);
        if u == 0 || v == 0 { mix(c, 0x3a6a9a, 0.55) } else if (x - 900).div_euclid(32) + (gi - y).div_euclid(32) & 1 == 0 { dim(c, 0.95) } else { c }
    });
    let hall = |x: i32, y: i32| if y % 128 < 12 { plates(x, y, &IRON, 0.8) } else { plates(x, y, &STEEL, 0.62) };
    room(&mut m, (1600.0, up, 3000.0, g), [0.74, 0.84, 0.88], 0, hall);
    room(&mut m, (2160.0, g, 2620.0, g + 170.0), [0.62, 0.72, 0.76], 0, hall);
    room(&mut m, (3000.0, f + 14.0, 3960.0, g), [0.42, 0.5, 0.66], IRON[1], |x, y| plates(x, y, &LILAC, 0.5));
    room(&mut m, (3960.0, f + 14.0, 4820.0, g), [0.7, 0.62, 0.5], IRON[1], |x, y| if y.rem_euclid(24) < 12 && x.rem_euclid(24) < 12 { tiles(x, y, 12, &STRAW, 0.62) } else { tiles(x, y, 12, &STRAW, 0.56) });

    let s = &mut m.set;
    s.draw(390, fi, || locker(&TEAL, 3)).draw(458, fi, || locker(&TEAL, 6)).draw(560, fi, || bench(80)).draw(560, fi - 60, || sign("WASH YOUR STEMS", &TEAL, WHITE, 1)).draw(680, fi, sink).draw(730, fi, sink).draw(840, fi - 34, || warning(2)).draw(790, fi - 76, || clock(true));
    // The watch room.
    for (i, x) in [980, 1050, 1120, 1190, 1260].into_iter().enumerate() {
        s.draw(x, fi - 88, move || screen(64, 42, i as u32, [0x7af08a, 0x6ac8ff, 0xffc84a, 0x7af08a, 0x6ac8ff][i], i as i32 + 1)).draw(x, fi - 44, move || screen(64, 42, (i as u32 + 2) % 5, [0x6ac8ff, 0x7af08a, 0x7af08a, 0xff8a6a, 0xffc84a][i], i as i32 + 11));
    }
    s.draw(1050, fi, || console(130, 38, 21)).draw(1190, fi, || console(130, 38, 22)).draw(1360, fi - 30, || whiteboard(110, 60, 1)).draw(1470, fi, || rack(100, 5)).draw(1514, fi, || rack(100, 6));
    // Servers.
    let r = [s.pic(|| rack(112, 1)), s.pic(|| rack(112, 2)), s.pic(|| rack(112, 3))];
    for i in 0..14 {
        s.put(r[(i * 5 % 3) as usize], 3060 + i * 44 + (i / 4) * 40, fi);
    }
    // The greenhouse.
    let (a, b) = (s.pic(|| pot_plant(1)), s.pic(|| pot_plant(5)));
    let t = s.pic(|| lab_table(170, 4));
    s.put(t, 3900, fi).put(t, 4500, fi);
    for i in 0..6 {
        s.put(if i % 2 == 0 { a } else { b }, 4040 + i * 58, fi);
    }
    s.draw(4640, fi - 30, || whiteboard(90, 56, 7)).draw(4740, fi, || specimen(120, 0x8ae06a, 0));
    s.draw(4190, fi - 62, || shelf(180, 11));
    for x in [3900.0, 4100.0, 4300.0, 4500.0, 4700.0] {
        m.lamp(x, up + 20.0, 170.0, [0.42, 0.2, 0.52], Steady);
        m.set.fill((x as i32 - 36, up as i32 + 4, x as i32 + 36, up as i32 + 9), lit(0xf0b0ff, 255));
    }
    for x in [420.0, 620.0, 800.0] {
        m.lamp(x, up + 16.0, 190.0, [0.24, 0.27, 0.3], Steady);
        m.set.fill((x as i32 - 34, up as i32 + 3, x as i32 + 34, up as i32 + 8), lit(0xf4fcff, 255));
    }

    // The big hall: what they grow down here.
    let s = &mut m.set;
    for (i, x) in [1690, 1760, 1830, 1900, 2720, 2790, 2860, 2930].into_iter().enumerate() {
        let c = [0x62e08a, 0xffa04a, 0x6ac8ff, 0x62e08a, 0xc07aff, 0x6ac8ff, 0xffa04a, 0x62e08a][i];
        s.draw(x, gi, move || specimen(180, c, [1, 0, 2, 3, 1, 2, 1, 0][i]));
        let (r, gr, b) = rgb(c);
        m.lamps.push(super::show::Lamp { p: v2(x as f32, g - 90.0), r: 130.0, c: [r, gr, b].map(|v| v as f32 / 255.0 * 0.4), beat: Pulse(5.0) });
        m.lives.push(super::show::Live { k: Bubbles, p: v2(x as f32, g - 22.0), go: v2(0.0, -138.0), size: 15.0, every: 4.6, c: lit(mix(c, 0xffffff, 0.5), 200) });
    }
    let s = &mut m.set;
    s.draw(2300, gi - 60, || console(160, 74, 31)).draw(2300, gi - 146, || screen(150, 78, 2, 0x62e08a, 4)).draw(2480, gi - 96, || warning(2)).draw(1790, gi - 210, || sign("SPECIMENS A - D", &STEEL, INK, 1)).draw(2825, gi - 210, || sign("SPECIMENS E - H", &STEEL, INK, 1));
    let rail = s.pic(|| railing(260, &BRASS));
    s.put(rail, 1730, fi).put(rail, 2870, fi);
    s.draw(2300, fi, || railing(680, &STEEL)).draw(2300, up as i32 + 34, || truss(1300, 18, &STEEL));
    m.toy(v2(2000.0, up + 32.0), (0.5, 0.0), Way::Glide(v2(560.0, 0.0), 17.0), Steady, robot_arm);
    for x in [1700.0, 2100.0, 2500.0, 2900.0] {
        m.lamp(x, up + 40.0, 300.0, [0.44, 0.5, 0.54], Steady);
    }
    m.lamp(2390.0, g + 40.0, 260.0, [0.3, 0.7, 0.26], Pulse(4.0));

    // The reactor.
    m.set.draw(3480, gi, || vessel(150, 90, &STEEL)).draw(3240, gi, || console(140, 60, 41)).draw(3240, gi - 76, || screen(110, 60, 4, 0xff7a6a, 3)).draw(3760, gi, || console(140, 60, 43)).draw(3760, gi - 76, || screen(110, 60, 0, 0x6ac8ff, 8)).draw(3860, gi - 90, || warning(1)).draw(3120, gi - 90, || warning(1));
    m.toy(v2(3480.0, g - 190.0), (0.5, 0.5), Way::Spin(0.8), Steady, || halo(210, 0x6ac8ff, 9)).toy(v2(3480.0, g - 190.0), (0.5, 0.5), Way::Spin(-1.3), Steady, || halo(150, 0xb07aff, 7));
    m.toy(v2(3480.0, g - 190.0), (0.5, 0.5), Way::Spin(2.4), Steady, || halo(84, 0xffffff, 3));
    m.lamp(3480.0, g - 190.0, 330.0, [0.36, 0.56, 0.95], Pulse(2.2));
    m.live(Sparks, v2(3480.0, g - 100.0), v2(120.0, -120.0), 1.0, 3.4, 0);

    // Somebody got out of quarantine.
    let s = &mut m.set;
    s.draw(4150, gi, || specimen(170, 0x9ae04a, 3)).draw(4270, gi, || lab_table(150, 9)).draw(4420, gi - 60, || graffiti("RUN", &CRIMSON, 0x3a1018, 5)).draw(4600, gi, || rack(100, 9)).draw(4660, gi, || locker(&STEEL, 8)).draw(4740, gi - 60, || warning(2));
    m.live(Drip, v2(4160.0, f + 16.0), v2(0.0, 324.0), 1.0, 3.1, 0x9ae04a);
    for (x, beat) in [(4100.0, Faulty), (4400.0, Faulty), (4700.0, Steady)] {
        cage(&mut m, x, f + 14.0, 260.0, [0.7, 0.56, 0.34], beat);
    }
    // The store and the test chamber.
    let s = &mut m.set;
    s.draw(430, gi, || stock(190, 210, 3)).draw(700, gi, || stock(190, 170, 6)).draw(1250, f as i32 + 74, || sign("TEST CHAMBER 1", &BLUE, WHITE, 2));
    for x in [440.0, 740.0] {
        cage(&mut m, x, f + 14.0, 260.0, [0.62, 0.62, 0.58], Steady);
    }
    m.prop("crate", 560.0, g).prop("crate", 596.0, g).prop("crate", 578.0, g - 34.0).prop("drum", 820.0, g).prop("drum", 846.0, g).prop("levitator", 1080.0, g).prop("hoverpad", 1420.0, g).prop("smallcrate", 1240.0, g).prop("coil", 3080.0, g).prop("battery", 3130.0, g);
    m.prop("chair", 1050.0, f).prop("chair", 1190.0, f).prop("table", 1410.0, f).prop("magnet", 3900.0, g).prop("vat", 2010.0, g).prop("teleporter", 1700.0, f).prop("teleporter", 2900.0, f).prop("chair", 4360.0, g).prop("jar", 4500.0, g);
    m.cast = vec![("luffa", -70.0, 0.0, false), ("melon", 70.0, 0.0, true), ("coldsnap", 110.0, 0.0, false)];
    m.card = Some(v2(1880.0, g - 100.0));
    m
}

/// A broken ring of light.
fn halo(d: i32, c: u32, gaps: i32) -> Sprite {
    let mut p = pix(d, d);
    let r = d as f32 / 2.0;
    p.shade_disc(r, r, r, r, |u, v, (x, y)| {
        let l = u.span(v) * r;
        let a = v2(u, v).ang() / std::f32::consts::TAU + 0.5;
        let on = (a * gaps as f32).fract() < 0.72;
        if l > r - 4.0 {
            STEEL[2]
        } else if l > r - 9.0 && on {
            lit(mix(c, 0xffffff, if l > r - 7.0 { 0.55 } else { 0.1 }), 255)
        } else if l > r - 13.0 && on && bayer(x, y) < 0.5 {
            lit(dim(c, 0.6), 160)
        } else {
            0
        }
    });
    p.done()
}

// ---- the farm ----------------------------------------------------------------------------

pub fn farmhouse() -> Map {
    let (g, by) = (1700.0, 2304.0);
    let gi = g as i32;
    let mut m = Map::new(v2(5888.0, by), g, v2(2960.0, g - 100.0), scenery2::farmland);
    (m.ambient, m.ambience, m.room) = ([1.0, 0.98, 0.94], Sfx::Birds, 0.06);
    m.ends(Skin::Rock);
    // Orchard, a small pond, the house with its cellar, the yard, the barn and a field.
    m.ground(&[(48.0, g - 160.0), (360.0, g - 120.0), (640.0, g - 20.0), (720.0, g), (900.0, g), (980.0, g + 60.0), (1080.0, g + 84.0), (1240.0, g + 84.0), (1330.0, g + 56.0), (1400.0, g), (1930.0, g)], by, Skin::Soil);
    m.pool(900.0, 1402.0, g + 14.0, g + 90.0, 0);
    m.block(1930.0, g + 134.0, 2560.0, by, Skin::Cobble).block(2620.0, g, 4400.0, by, Skin::Soil).block(2560.0, g + 134.0, 2620.0, by, Skin::Soil);
    m.block(1930.0, g, 2490.0, g + 12.0, Skin::Planks).block(2560.0, g, 2620.0, g + 134.0, Skin::Cobble);
    m.ground(&[(4400.0, g), (4700.0, g + 6.0), (5200.0, g - 6.0), (5480.0, g - 40.0), (5840.0, g - 130.0)], by, Skin::Soil);
    house(&mut m, g);

    // The yard.
    let s = &mut m.set;
    s.draw(3050, gi, well).draw(1690, gi + 3, || tree(260, 300, &GREEN, 11)).draw(1560, gi, || pickets(240)).draw(3210, gi + 2, || fence(188, &WOOD)).draw(2940, gi + 2, || bush(70, 36, &GREEN, 2)).draw(1800, gi + 2, || bush(80, 42, &GREEN, 7)).draw(2920, gi, || guidepost(&["BARN", "POND"]));
    m.toy(v2(1772.0, g - 156.0), (0.5, 0.0), Way::Swing(0.2, 3.4), Steady, tyre_swing);
    for (x, y, sd) in [(150, 138, 21), (330, 118, 22), (520, 56, 23), (700, 0, 24)] {
        m.set.draw(x, gi - y + 4, move || apples(150, 160, sd));
    }
    let s = &mut m.set;
    let (a, b) = (s.pic(|| tufts(70, 18, &GREEN, &[0xf07c8c, 0xf4f1e4, 0xffd75e], 1)), s.pic(|| tufts(60, 14, &GREEN, &[], 2)));
    for (i, x) in [100, 420, 780, 850, 1450, 1500, 1600, 1720, 1800, 2930, 3000, 3130, 3300, 4330, 5560, 5700].into_iter().enumerate() {
        let y = height(&m, x as f32, g) as i32 + 2;
        m.set.put(if i % 3 == 0 { a } else { b }, x, y);
        if i % 4 == 1 {
            m.set.front(b, x + 34, height(&m, x as f32 + 34.0, g) as i32 + 1);
        }
    }
    m.set.draw(930, gi + 40, || reeds(44, 60, 1)).draw(1370, gi + 44, || reeds(50, 64, 2)).draw(1335, gi + 60, || reeds(36, 60, 3));
    barn(&mut m, g);

    // The field.
    let s = &mut m.set;
    let corn = [s.pic(|| maize(26, 84, 1)), s.pic(|| maize(26, 78, 2)), s.pic(|| maize(26, 90, 3))];
    for i in 0..34 {
        let x = 4720 + i * 22;
        let y = height(&m, x as f32, g) as i32 + 3;
        m.set.put(corn[(i * 7 % 3) as usize], x, y);
    }
    let y = height(&m, 4620.0, g) as i32 + 2;
    m.set.draw(4620, y, scarecrow);
    let v = [m.set.pic(|| patch_plant(44, 1)), m.set.pic(|| patch_plant(50, 2))];
    for i in 0..5 {
        let x = 5500 + i * 58;
        let y = height(&m, x as f32, g) as i32 + 3;
        m.set.put(v[(i % 2) as usize], x, y);
    }
    let gull = || {
        let mut p = pix(11, 6);
        p.line(0, 1, 4, 4, INK).line(5, 4, 10, 0, INK).rect(4, 4, 3, 2, INK);
        p.done()
    };
    m.toy(v2(4620.0, g - 330.0), (0.5, 0.5), Way::Orbit(80.0, 0.5, 0.0), Steady, gull).toy(v2(4560.0, g - 300.0), (0.5, 0.5), Way::Orbit(110.0, -0.4, 2.0), Steady, gull);
    m.prop("cart", 3400.0, g).prop("bucket", 3010.0, g).prop("tractor", 4500.0, g).prop("shovel", 4400.0, g).prop("wateringcan", 2900.0, g).prop("log", 1460.0, g);
    m.air.push(Air { k: AirK::Leaves, n: 0.12, wind: 26.0, c: 0x7cb850, inside: false });
    m.cast = vec![("pumpkin", -46.0, 0.0, false), ("hay", 120.0, 0.0, false), ("butternut", 50.0, 0.0, true)];
    m.card = Some(v2(2860.0, g - 104.0));
    m
}

/// Height of the ground there, looking down from the sky.
pub fn height(m: &Map, x: f32, fallback: f32) -> f32 {
    let mut best = f32::MAX;
    for b in &m.blocks {
        let n = b.pts.len();
        for i in 0..n {
            let (p, q) = (b.pts[i], b.pts[(i + 1) % n]);
            let (l, r) = if p.x < q.x { (p, q) } else { (q, p) };
            if x >= l.x && x <= r.x && r.x - l.x > 0.01 {
                best = best.min(l.y + (r.y - l.y) * (x - l.x) / (r.x - l.x));
            }
        }
    }
    // Where the world is closed at the top, that is no ground.
    if best > 1.0 && best < f32::MAX { best } else { fallback }
}

fn tyre_swing() -> Sprite {
    let mut p = pix(30, 128);
    p.rect(14, 0, 2, 100, TAN[2]).rect(14, 0, 1, 100, TAN[4]);
    p.shade_disc(15.0, 113.0, 14.0, 14.0, |u, v, (x, y)| if u.span(v) < 0.5 { 0 } else { ramp(&RUBBER, 0.6 - (u + v) * 0.3, x, y) });
    p.done()
}

fn apples(w: i32, h: i32, seed: u64) -> Sprite {
    let mut s = tree(w, h, &GREEN, seed);
    let mut rng = Rng::new(seed + 5);
    for _ in 0..60 {
        let (x, y) = (rng.below(w as usize) as i32, rng.below(h as usize * 2 / 3) as i32);
        if s.get(x, y) != 0 && s.get(x + 2, y + 2) != 0 {
            for (i, j, c) in [(0, 0, CRIMSON[3]), (1, 0, CRIMSON[2]), (0, 1, CRIMSON[2]), (1, 1, CRIMSON[1]), (0, -1, BROWN[1])] {
                s.put(x + i, y + j, c, Mat::Wood);
            }
        }
    }
    s
}

fn maize(w: i32, h: i32, seed: i32) -> Sprite {
    let mut p = pix(w, h);
    let c = w / 2;
    p.rect(c - 1, 8, 2, h - 8, GREEN[1]).rect(c - 1, 8, 1, h - 8, GREEN[3]);
    for i in 0..7 {
        let y = 14 + i * (h - 18) / 7;
        let side = if (i + seed) % 2 == 0 { 1 } else { -1 };
        for k in 0..12 {
            let dy = (k * k) / 14 - k / 2;
            p.rect(c + side * k, y + dy, 1, if k < 8 { 2 } else { 1 }, GREEN[2 + (k < 5) as usize]);
        }
    }
    for (dx, y) in [(-3, h / 3), (2, h / 2 + 4)] {
        p.tube(c + dx - 1, y, 4, 12, &STRAW, false).rect(c + dx - 1, y + 8, 4, 5, GREEN[2]);
    }
    for k in -3..4 {
        p.line(c, 10, c + k * 2, (k.abs() + seed % 2) * 2, STRAW[3]);
    }
    p.done()
}

/// Pumpkins between big leaves.
fn patch_plant(w: i32, seed: i32) -> Sprite {
    let mut p = pix(w, 26);
    for i in 0..6 {
        let x = 5.0 + hash2(i, seed, 2017) * (w - 10) as f32;
        p.disc(x, 12.0 + hash2(i, seed, 2027) * 8.0, 7.0, 4.5, GREEN[1 + (i as usize % 2)]).line(x as i32, 14, x as i32 - 4, 11, GREEN[3]);
    }
    p.ball(w as f32 * 0.42, 17.0, 11.0, 9.0, &ORANGE).rect((w as f32 * 0.42) as i32 - 1, 6, 3, 4, GREEN[1]);
    for k in [-5, 5] {
        p.line((w as f32 * 0.42) as i32 + k, 11, (w as f32 * 0.42) as i32 + k, 24, ORANGE[1]);
    }
    p.ball(w as f32 * 0.8, 20.0, 6.0, 5.0, &ORANGE);
    p.done()
}

fn house(m: &mut Map, g: f32) {
    let gi = g as i32;
    let (x0, x1) = (1918.0, 2700.0);
    let (c0, f1, f2) = (g - 114.0, g - 126.0, g - 252.0);
    // Outer walls with a door on either side, two floors, and a roof with a deep eave.
    m.block(x0, f2, x0 + 12.0, g - 86.0, Skin::Planks).block(x1 - 12.0, f2, x1, g - 86.0, Skin::Planks);
    m.block(x0 + 12.0, f1, x1 - 12.0, c0, Skin::Planks).block(x0, f2, x1, f2 + 12.0, Skin::Planks);
    m.poly(&[(x0 - 44.0, f2 + 10.0), (2309.0, f2 - 168.0), (2309.0, f2 - 150.0), (x0 - 24.0, f2 + 16.0)], Skin::Shingle).poly(&[(x1 + 44.0, f2 + 10.0), (2309.0, f2 - 168.0), (2309.0, f2 - 150.0), (x1 + 24.0, f2 + 16.0)], Skin::Shingle);
    m.block(2300.0, c0, 2308.0, g - 84.0, Skin::Plaster).block(2270.0, f2 + 12.0, 2278.0, f1 - 84.0, Skin::Plaster).block(2480.0, f2 + 12.0, 2488.0, f1 - 84.0, Skin::Plaster);
    // The porch.
    m.block(x1, g - 8.0, 2862.0, g, Skin::Planks).poly(&[(x1, g - 124.0), (2884.0, g - 96.0), (2884.0, g - 88.0), (x1, g - 114.0)], Skin::Shingle);

    let day = [0.78, 0.74, 0.7];
    // Attic: painted to the slope of the roof.
    let (ax, ay) = (2309, (f2 - 154.0) as i32);
    let f2i = f2 as i32;
    m.set.paint((x0 as i32 - 20, ay, x1 as i32 + 20, f2i), move |x, y| {
        let d = (x - ax).abs();
        if (y - ay) * 435 > d * 168 + 1600 { dim(boards(x, y, &BROWN, 0.6, true), if (y - ay) * 435 < d * 168 + 5200 { 0.7 } else { 1.0 }) } else { 0 }
    });
    m.lit_room(2040.0, f2 - 100.0, 2580.0, f2, [0.5, 0.46, 0.46]);
    let s = &mut m.set;
    s.draw(ax, f2i - 50, || round_window(46)).draw(2180, f2i, || stock(110, 42, 8)).draw(2100, f2i, sacks).draw(2470, f2i, || preserves(80, 44, 4)).draw(2540, f2i, || painting(34, 30, 3)).draw(2230, f2i - 76, || cobweb(30));
    m.prop("box", 2290.0, f2).prop("ball", 2340.0, f2).prop("lantern", 2390.0, f2).prop("chair", 2420.0, f2);

    // Upstairs.
    let y = f1 as i32;
    room(m, (x0 + 12.0, f2 + 12.0, 2278.0, f1), day, WHITEWASH[2], |x, y| paper(x, y, &STRAW, 2, 0.82));
    room(m, (2278.0, f2 + 12.0, 2488.0, f1), [0.86, 0.9, 0.92], STEEL[3], move |x, yy| if yy > y - 58 { tiles(x, yy, 9, &TEAL, 0.8) } else { plaster(x, yy, &WHITEWASH, 0.86) });
    room(m, (2488.0, f2 + 12.0, x1 - 12.0, f1), day, WHITEWASH[2], |x, y| paper(x, y, &BLUE, 1, 0.84));
    let s = &mut m.set;
    s.draw(2004, y, || bed(116, &GREEN)).draw(2004, y - 60, || painting(46, 32, 2)).draw(2100, y - 34, || window(42, 50, &WHITEWASH, Pane::Sky, 3)).draw(2170, y, wardrobe).draw(2236, y - 48, || shelf(48, 3));
    s.draw(2306, y, sink).draw(2352, y, toilet);
    s.draw(2530, y, || bed(80, &CRIMSON)).draw(2600, y - 36, || window(38, 48, &WHITEWASH, Pane::Sky, 6)).draw(2658, y, || bookcase(46, 70, 6)).draw(2530, y - 56, || poster(3));
    m.prop("bathtub", 2430.0, f1).prop("duck", 2394.0, f1 - 42.0).prop("ball", 2624.0, f1).prop("chair", 2120.0, f1);

    // Kitchen and parlour.
    room(m, (x0 + 12.0, c0, 2308.0, g), day, WOOD[2], move |x, y| if y > gi - 46 { boards(x, y, &WHITEWASH, 0.74, false) } else { plaster(x, y, &MINT, 0.86) });
    room(m, (2308.0, c0, x1 - 12.0, g), [0.72, 0.66, 0.6], WOOD[1], move |x, y| if y > gi - 40 { boards(x, y, &WOOD, 0.66, false) } else { paper(x, y, &CRIMSON, 3, 0.62) });
    let s = &mut m.set;
    s.draw(2060, gi - 62, || cupboards(112, &STRAW)).draw(2060, gi, || counter(112, &STRAW)).draw(2140, gi, stove).draw(2204, gi - 38, || window(44, 46, &WHITEWASH, Pane::Sky, 4)).draw(2282, gi - 40, || shelf(34, 2)).draw(1964, gi - 66, || sign("PIE", &WOOD, CREAM, 1));
    s.draw(2440, gi, fireplace).draw(2440, gi - 76, || painting(40, 30, 4)).draw(2360, gi, || bookcase(56, 86, 5)).draw(2524, gi, || clock(false)).draw(2650, gi - 38, || window(40, 46, &WHITEWASH, Pane::Sky, 8)).draw(2650, gi, radiator);
    m.toy(v2(2524.0, g - 58.0), (0.5, 0.0), Way::Swing(0.2, 1.7), Steady, pendulum);
    m.live(Flame, v2(2440.0, g - 12.0), V2::ZERO, 9.0, 1.0, 0).live(Steam, v2(2134.0, g - 52.0), v2(5.0, -36.0), 3.0, 2.8, 0xf0ece8);
    hang(m, 2160.0, c0, 12, &STRAW, Steady);
    hang(m, 2584.0, c0, 14, &CRIMSON, Steady);
    m.prop("fridge", 2242.0, g).prop("table", 2190.0, g).prop("rollingpin", 2180.0, g - 32.0).prop("sofa", 2596.0, g).prop("radio", 2656.0, g);


    // The cellar.
    room(m, (1930.0, g + 12.0, 2560.0, g + 134.0), [0.5, 0.44, 0.44], 0, |x, y| bricks(x, y, &STONE, 0.6));
    room(m, (2490.0, g, 2560.0, g + 12.0), [0.5, 0.44, 0.44], 0, |x, y| bricks(x, y, &STONE, 0.6));
    let (s, y) = (&mut m.set, gi + 134);
    s.draw(2010, y, || preserves(130, 100, 7)).draw(2160, y, || preserves(130, 100, 9)).draw(2276, y, sacks).draw(2400, y, || cask(60)).draw(2464, y, || cask(60)).draw(2432, y - 46, || cask(60)).draw(2525, y, || rungs(130)).draw(1946, gi + 42, || cobweb(28));
    m.lamp(2320.0, g + 40.0, 230.0, [0.8, 0.56, 0.3], Flicker);
    m.set.draw(2320, gi + 26, || bulkhead(true));
    m.prop("barrel", 2330.0, g + 134.0).prop("jar", 2100.0, g + 134.0).prop("crate", 2230.0, g + 134.0);

    // Smoke from the chimney, a weathercock, and the porch.
    let s = &mut m.set;
    s.paint((2424, f2i - 178, 2458, f2i - 70), |x, y| bricks(x, y, &BRICK, 0.9)).fill((2420, f2i - 184, 2462, f2i - 178), STONE[3]);
    s.draw(2309, f2i - 166, vane);
    for x in [2712, 2856] {
        s.draw(x, gi - 8, || pipe(94, 5, &WHITEWASH, false));
    }
    s.draw(2784, gi - 8, || railing(140, &WHITEWASH)).draw(2740, gi - 8, || pot_plant(3));
    m.live(Smoke, v2(2441.0, f2 - 186.0), v2(46.0, -130.0), 9.0, 8.0, 0xb8b4bc);
    m.prop("chair", 2800.0, g - 8.0);
}

fn round_window(d: i32) -> Sprite {
    let c = d as f32 / 2.0;
    let mut p = pix(d, d);
    p.shade_disc(c, c, c, c, |u, v, (x, y)| {
        if u.span(v) > 0.8 {
            ramp(&WHITEWASH, 0.8 - (u + v) * 0.2, x, y)
        } else if (x - d / 2).abs() < 1 || (y - d / 2).abs() < 1 {
            WHITEWASH[2]
        } else {
            CUT
        }
    });
    p.done()
}

fn cask(d: i32) -> Sprite {
    let mut p = pix(d, d * 5 / 6);
    let (rx, ry) = (d as f32 / 2.0, d as f32 * 5.0 / 12.0);
    p.shade_disc(rx, ry, rx, ry, |u, v, (x, y)| {
        let l = u.span(v);
        if l > 0.86 { ramp(&IRON, 0.7 - v * 0.3, x, y) } else if l > 0.76 { WOOD[1] } else { ramp(&WOOD, 0.62 - v * 0.2 - if x % 8 == 0 { 0.26 } else { 0.0 }, x, y) }
    });
    p.rect(d / 2 - 2, d * 3 / 5, 5, 4, BRASS[3]).rect(d / 2 - 1, d * 3 / 5 + 4, 2, 4, BRASS[2]);
    p.done()
}

fn barn(m: &mut Map, g: f32) {
    let gi = g as i32;
    let (x0, x1, eave) = (3520.0, 4230.0, g - 210.0);
    m.block(x0, eave, x0 + 14.0, g - 130.0, Skin::Planks).block(x1 - 14.0, eave, x1, g - 130.0, Skin::Planks);
    // A roof with a kink, and a hay loft.
    let mid = (x0 + x1) * 0.5;
    for s in [-1.0, 1.0] {
        let e = |x: f32| mid + s * x;
        m.poly(&[(e(385.0), eave + 14.0), (e(385.0), eave + 2.0), (e(230.0), eave - 128.0), (e(222.0), eave - 114.0)], Skin::Shingle);
        m.poly(&[(e(230.0), eave - 128.0), (e(0.0), eave - 200.0), (e(0.0), eave - 186.0), (e(222.0), eave - 114.0)], Skin::Shingle);
    }
    m.block(x0 + 14.0, eave + 20.0, x0 + 300.0, eave + 30.0, Skin::Planks);
    let (l, r, top, mi) = (x0 as i32 + 14, x1 as i32 - 14, eave as i32 - 192, mid as i32);
    let ev = eave as i32;
    m.set.paint((l - 14, top, r + 14, gi), move |x, y| {
        let d = (x - mi).abs() as f32;
        let roof = if d < 226.0 { ev as f32 - 192.0 + d * 0.313 } else { ev as f32 - 120.0 + (d - 226.0) * 0.84 };
        if (y as f32) < roof || y >= ev && (x < l || x >= r) {
            return 0;
        }
        let beam = (x - mi).rem_euclid(116) < 7 || (y - ev).rem_euclid(104) < 7;
        let c = if beam { boards(x, y, &WOOD, 0.5, false) } else { boards(x, y, &CRIMSON, 0.44, false) };
        // Light falls in between the boards.
        if !beam && x % 13 == 0 && hash2(x, y / 60, 2029) < 0.3 { lit(mix(c, 0xffe8b0, 0.6), 60) } else { dim(c, if (y as f32) < roof + 16.0 { 0.7 } else { 1.0 }) }
    });
    m.lit_room(x0 + 14.0, eave, x1 - 14.0, g, [0.66, 0.58, 0.54]);
    m.lit_room(x0 + 130.0, eave - 120.0, x1 - 130.0, eave, [0.6, 0.52, 0.5]);
    let s = &mut m.set;
    s.draw(3900, gi - 60, || tool_wall(150, 0)).draw(3640, gi, || stock(140, 88, 11)).draw(4130, gi, hay_stack).draw(3760, gi, || rungs(180)).draw(4060, gi - 62, || tool_wall(90, 2)).draw(3650, ev + 20, hay_stack).draw(mi, ev - 60, || round_window(54)).draw(mi, ev - 200, vane);
    s.draw(4330, gi + 2, || silo(110, 360));
    m.toy(v2(4000.0, eave - 120.0), (0.5, 0.0), Way::Swing(0.08, 4.4), Steady, || hook(120));
    m.lamp(3880.0, g - 150.0, 260.0, WARM, Flicker).lamp(3660.0, eave - 20.0, 180.0, WARM, Flicker);
    m.prop("hay", 3562.0, eave + 20.0).prop("hay", 3780.0, eave + 20.0).prop("hay", 4020.0, g).prop("hay", 4080.0, g).prop("hay", 4050.0, g - 32.0).prop("pitchfork", 3960.0, g).prop("barrel", 3720.0, g).prop("ladder", 3860.0, g).prop("wheel_wood", 3920.0, g);
}

fn pix(w: i32, h: i32) -> Pix {
    Pix::new(w, h, Mat::Wood)
}
