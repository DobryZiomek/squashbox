//! Places one can't walk to: a station in orbit, a reef, a tower, and a kitchen that belongs to giants.

use super::maps::Map;
use super::places::*;
use super::places2::*;
use super::places3::*;
use super::show::{Air, AirK, Beat::*, LiveK::*, Way};
use crate::art::{decor::*, decor2::*, decor3::*, decor4::*, decor5::*, scenery3};
use crate::audio::Sfx;
use crate::gfx::font;
use crate::gfx::pix::pal::*;
use crate::gfx::pix::*;
use crate::gfx::terrain::Skin;
use crate::math::*;
use std::f32::consts::PI;

fn pix(w: i32, h: i32) -> Pix {
    Pix::new(w, h, Mat::Metal)
}

/// A mast or an arm made of thin bars.
fn lattice(m: &mut Map, a: R, r: &'static Ramp) {
    let b = area(a);
    let (w, h) = (b.2 - b.0, b.3 - b.1);
    let n = w.min(h);
    m.set.paint(b, move |x, y| {
        let (u, v) = if h > w { (x - b.0, y - b.1) } else { (y - b.1, x - b.0) };
        let t = v.rem_euclid(n * 2);
        let slope = if t < n { t } else { 2 * n - 1 - t };
        if u < 4 || u >= n - 4 {
            ramp(r, 0.86 - u.rem_euclid(n - 4) as f32 * 0.14, x, y)
        } else if v.rem_euclid(n) < 3 {
            ramp(r, 0.56, x, y)
        } else if (u - slope).abs() < 2 {
            ramp(r, 0.4, x, y)
        } else {
            0
        }
    });
}

/// Something large and solid that looks like its picture. The shape is given in parts of the picture.
fn thing(m: &mut Map, x: i32, foot: i32, (w, h): (i32, i32), s: Skin, shape: &[(f32, f32)], pic: impl Fn() -> Sprite + Send + Sync + 'static) {
    let (x0, y0) = ((x - w / 2) as f32, (foot - h) as f32);
    let pts: Vec<(f32, f32)> = shape.iter().map(|p| (x0 + p.0 * w as f32, y0 + p.1 * h as f32)).collect();
    m.poly(&pts, s);
    m.set.draw_front(x, foot, pic);
}
const SQUARE: [(f32, f32); 4] = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];

// ---- a station in orbit ------------------------------------------------------------------

pub fn orbit() -> Map {
    let (f, c) = (1240.0, 1080.0);
    let (fi, ci) = (f as i32, c as i32);
    let mut m = Map::new(v2(6144.0, 2560.0), 1500.0, v2(1010.0, f - 84.0), scenery3::orbit);
    (m.gravity, m.ambient, m.ambience, m.room, m.temp) = (0.05, [0.78, 0.8, 0.94], Sfx::Space, 0.3, 18.0);
    let hull = Skin::Panel;
    // Whatever falls down lands on the long arm that holds everything together, sooner or later.
    m.block(0.0, 2490.0, 6144.0, 2506.0, Skin::Plate);
    lattice(&mut m, (0.0, 2506.0, 6144.0, 2560.0), &STEEL);

    // Two decks with a shaft between them, and a bay for deliveries.
    let (top, low, bt, bf) = (800.0, 1500.0, 1000.0, 1400.0);
    for (a, b) in [(684.0, 2116.0), (2484.0, 3800.0)] {
        m.block(a, f, b, f + 16.0, hull).block(a, c - 16.0, b, c, hull);
    }
    m.block(684.0, c, 700.0, f, hull).poly(&[(684.0, c - 16.0), (684.0, f + 16.0), (606.0, f - 34.0), (606.0, c + 34.0)], hull);
    m.block(2100.0, top - 16.0, 2130.0, top, hull).block(2220.0, top - 16.0, 2500.0, top, hull).block(2100.0, low, 2500.0, low + 16.0, hull);
    for x in [2100.0, 2484.0] {
        m.block(x, top, x + 16.0, c, hull).block(x, f, x + 16.0, low, hull);
    }
    for (a, b, y) in [(2116.0, 2226.0, f), (2374.0, 2484.0, f), (2116.0, 2190.0, 950.0), (2410.0, 2484.0, 950.0), (3800.0, 3930.0, f)] {
        m.block(a, y, b, y + 8.0, Skin::Plate);
    }
    for x in [1300.0, 1500.0, 3200.0] {
        m.block(x - 6.0, c, x + 6.0, f - 100.0, hull);
    }
    m.block(3784.0, bt - 16.0, 4700.0, bt, hull).block(3784.0, bf, 4700.0, bf + 16.0, hull).block(3784.0, bt, 3800.0, f - 100.0, hull).block(3784.0, f + 16.0, 3800.0, bf, hull);
    m.block(4684.0, bt, 4700.0, bt + 70.0, hull).block(4684.0, bf - 50.0, 4700.0, bf, hull).block(4700.0, bf, 5130.0, bf + 12.0, Skin::Plate);
    lattice(&mut m, (4700.0, bf + 12.0, 5130.0, bf + 44.0), &STEEL);

    let white = [0.88, 0.9, 0.98];
    room(&mut m, (700.0, c, 1300.0, f), [0.72, 0.78, 0.94], SHIP[0], |x, y| panels(x, y, &SHIP, 0.6));
    room(&mut m, (1300.0, c, 1500.0, f), white, SHIP[0], |x, y| panels(x, y, &SHIP, 0.72));
    room(&mut m, (1500.0, c, 2116.0, f), [0.94, 0.87, 0.76], ORANGE[2], |x, y| panels(x, y, &WHITEWASH, 0.78));
    room(&mut m, (2116.0, top, 2484.0, low), [0.74, 0.8, 0.92], SHIP[0], |x, y| panels(x, y, &SHIP, 0.54));
    room(&mut m, (2484.0, c, 3200.0, f), [0.86, 0.78, 0.94], GREEN[1], |x, y| panels(x, y, &ENAMEL, 0.7));
    room(&mut m, (3200.0, c, 3800.0, f), white, TEAL[1], |x, y| tiles(x, y, 16, &ENAMEL, 0.84));
    room(&mut m, (3800.0, bt, 4684.0, bf), [0.76, 0.75, 0.78], IRON[1], |x, y| plates(x, y, &STEEL, 0.56));

    // Where one looks out, and presses buttons.
    let s = &mut m.set;
    s.draw(1000, ci + 108, || panorama(500, 88)).draw(790, fi, || console(130, 58, 5)).draw(1000, fi, || console(170, 44, 8)).draw(1212, fi, || console(130, 58, 11)).draw(718, fi - 64, || screen(30, 60, 2, 0x8affc0, 3)).draw(1276, fi - 60, || screen(34, 44, 1, 0xffc46a, 4));
    s.draw(1400, fi, || airlock(&ORANGE)).draw(1332, fi, || locker(&TEAL, 3)).draw(1470, fi, || locker(&TEAL, 6)).draw(1400, ci + 46, || porthole(38));
    // Bunks, a table and what is left of the coffee.
    let pods = [s.pic(|| sleep_pod(1)), s.pic(|| sleep_pod(2)), s.pic(|| sleep_pod(3))];
    for (i, (x, y)) in [(1572, 0), (1572, 56), (1698, 0), (1698, 56)].into_iter().enumerate() {
        s.put(pods[i % 3], x, fi - y);
    }
    let port = s.pic(|| porthole(44));
    for x in [1810, 1900, 1990] {
        s.put(port, x, ci + 62);
    }
    s.draw(2046, fi, || counter(100, &SHIP)).draw(2052, fi - 84, || clock(true)).draw(1790, fi, || pot_plant(4)).draw(1636, ci + 40, || poster(6));
    // The shaft. The door at its top is open because somebody has to be last.
    s.draw(2300, 1052, || panorama(200, 90)).draw(2300, 1330, || airlock(&CRIMSON)).draw(2166, low as i32, || vessel(84, 130, &SHIP)).draw(2424, low as i32, || console(110, 60, 14)).draw(2300, fi - 40, || warning(1)).draw(2132, 942, || rungs(140)).draw(2468, 1492, || rungs(250)).draw(2430, 938, || space_suit(&BRASS)).draw(2300, 850, || pipe(360, 9, &BRASS, true)).draw(2300, 1416, || pipe(360, 11, &TEAL, true));
    m.toy(v2(2300.0, 1454.0), (0.5, 0.5), Way::Spin(2.4), Steady, || fan_blades(70));
    // Greens for the crew. They are not told where they come from.
    let s = &mut m.set;
    for (i, x) in [2590, 2760, 2930, 3100].into_iter().enumerate() {
        s.draw(x, fi, move || hydroponics(146, i as i32 + 2));
    }
    s.draw(2840, ci + 46, || panorama(620, 40));
    s.draw(3290, fi, || lab_table(130, 3)).draw(3420, fi, || specimen(104, 0x8af0a0, 1)).draw(3482, fi, || specimen(104, 0xffb060, 2)).draw(3600, fi - 62, || whiteboard(110, 54, 7)).draw(3720, fi, || rack(104, 5)).draw(3290, ci + 60, || screen(70, 40, 3, 0x7ac8ff, 6)).draw(3440, ci + 50, || porthole(36));
    s.draw(4080, bf as i32 - 150, || stencil("BAY 2", 0xe8ecf4, 5)).draw(4250, bf as i32 - 60, || warning(0)).draw(3858, bf as i32, || rungs(152)).draw(4580, bf as i32, robot_arm).draw(4400, bt as i32 + 100, || porthole(60)).draw(4300, bt as i32 + 100, || porthole(60)).draw(4240, bt as i32 + 22, || pipe(860, 12, &BRASS, true));
    m.block(3960.0, bf - 84.0, 4160.0, bf, Skin::BoxRed).block(4168.0, bf - 84.0, 4368.0, bf, Skin::BoxBlue).block(4060.0, bf - 168.0, 4260.0, bf - 84.0, Skin::BoxYellow);
    for (x, y, r, beat) in [(840.0, c, 190.0, Steady), (1160.0, c, 190.0, Steady), (1400.0, c, 150.0, Faulty), (1620.0, c, 190.0, Steady), (1900.0, c, 190.0, Steady), (3300.0, c, 190.0, Steady), (3560.0, c, 190.0, Steady), (3950.0, bt, 260.0, Steady), (4220.0, bt, 260.0, Faulty), (4500.0, bt, 260.0, Steady)] {
        cage(&mut m, x, y, r, [0.5, 0.54, 0.6], beat);
    }
    for x in [2590.0, 2760.0, 2930.0, 3100.0] {
        m.lamp(x, f - 60.0, 150.0, [0.5, 0.24, 0.56], Steady);
    }
    m.lamp(2175.0, top - 6.0, 170.0, [0.9, 0.2, 0.16], Blink(1.6)).lamp(4692.0, bt + 40.0, 160.0, [0.9, 0.2, 0.16], Blink(1.6)).lamp(4692.0, bf - 20.0, 160.0, [0.9, 0.2, 0.16], Blink(1.6));

    // On the outside: wings, dishes, and a wheel for those who miss their weight.
    m.block(1160.0, 900.0, 2100.0, 908.0, Skin::Plate).block(2500.0, 900.0, 3440.0, 908.0, Skin::Plate);
    let s = &mut m.set;
    let wing = s.pic(|| solar_wing(440, 96));
    for x in [1390, 1850, 2750, 3210] {
        s.put(wing, x, 952);
    }
    s.draw(820, ci - 16, || dish(84)).draw(930, ci - 16, || antenna(100)).draw(3400, ci - 16, || antenna(80)).draw(3560, ci - 16, || dish(64)).draw(640, fi - 60, || porthole(34));
    s.draw(4984, bf as i32, || rocket(430, &CRIMSON)).draw(5108, bf as i32, || floodlight(150));
    lattice(&mut m, (2290.0, 560.0, 2320.0, top - 16.0), &STEEL);
    m.toy(v2(2305.0, 520.0), (0.5, 0.5), Way::Spin(0.22), Steady, || station_ring(420));
    m.lamp(5104.0, bf - 140.0, 300.0, [0.6, 0.62, 0.66], Steady).lamp(4984.0, bf - 30.0, 190.0, FIRE, Pulse(4.0));
    // It came by one day and was tied up. Something in it shines.
    let r = Skin::Moon;
    m.poly(&[(5390.0, 1240.0), (5402.0, 1150.0), (5480.0, 1062.0), (5620.0, 1020.0), (5760.0, 1070.0), (5840.0, 1180.0), (5850.0, 1240.0)], r).poly(&[(5700.0, 1240.0), (5850.0, 1240.0), (5856.0, 1300.0), (5846.0, 1370.0), (5700.0, 1370.0)], r).poly(&[(5380.0, 1370.0), (5846.0, 1370.0), (5800.0, 1460.0), (5700.0, 1536.0), (5560.0, 1556.0), (5440.0, 1506.0), (5390.0, 1430.0)], r);
    room(&mut m, (5404.0, 1240.0, 5700.0, 1370.0), [0.5, 0.48, 0.62], 0, |x, y| rough(x, y, &DARKROCK, 0.6));
    gem(&mut m, 5660.0, 1374.0, 60, 74, &VIOLET, 5, false);
    gem(&mut m, 5560.0, 1376.0, 40, 46, &MAGENTA, 8, false);
    gem(&mut m, 5620.0, 1236.0, 50, 56, &VIOLET, 3, true);
    let s = &mut m.set;
    s.draw(5900, 1360, || nozzle(90, 84, false)).draw(5500, 1068, || moon_flag(&TEAL)).draw(5480, 1370, || mine_prop());
    m.block(5130.0, 1396.0, 5384.0, 1404.0, Skin::Plate);

    for (x, y, d, sd, r, w) in [(5300.0, 900.0, 54, 3, 60.0, 0.06), (5960.0, 1000.0, 40, 5, 80.0, -0.05), (5250.0, 1700.0, 70, 9, 90.0, 0.04), (400.0, 1500.0, 46, 11, 70.0, 0.05), (4600.0, 620.0, 36, 2, 50.0, -0.08)] {
        m.toy(v2(x, y), (0.5, 0.5), Way::Orbit(r, w, 0.0), Steady, move || asteroid(d, sd));
    }
    m.toy(v2(-300.0, 420.0), (0.5, 0.5), Way::Pass(v2(6900.0, 160.0), 150.0), Steady, satellite).toy(v2(6500.0, 1800.0), (0.5, 0.5), Way::Pass(v2(-7100.0, -120.0), 190.0), Steady, satellite);
    m.toy(v2(3620.0, 780.0), (0.5, 0.5), Way::Glide(v2(260.0, 60.0), 46.0), Steady, || space_suit(&ORANGE));
    m.live(Steam, v2(3420.0, f + 18.0), v2(50.0, 120.0), 7.0, 3.0, 0xe8f0ff).live(Sparks, v2(3432.0, 912.0), v2(40.0, 60.0), 2.0, 3.7, 0);

    m.prop("chair", 900.0, f).prop_left("chair", 1106.0, f).prop("radio", 1290.0, f).prop("table", 1880.0, f).prop("chair", 1826.0, f).prop_left("chair", 1934.0, f).prop("jar", 1880.0, f - 32.0).prop("ball", 1970.0, f).prop("bucket", 2846.0, f).prop("box", 3180.0, f).prop("gasbottle", 3548.0, f).prop("table", 3600.0, f).prop("magnet", 2180.0, low);
    m.prop("crate", 3900.0, bf).prop("crate", 3936.0, bf).prop("smallcrate", 3916.0, bf - 34.0).prop("drum", 4400.0, bf).prop("drum", 4428.0, bf).prop("tank", 4500.0, bf).prop("thruster", 4640.0, bf).prop("thruster", 4200.0, bf - 168.0).prop("girder", 4800.0, bf).prop("gasbottle", 4890.0, bf).prop("boulder", 5480.0, 1370.0).prop("dynamite", 5532.0, 1370.0).prop("ball", 2430.0, f);
    m.cast = vec![("luffa", -70.0, 26.0, false), ("cuke", 74.0, 0.0, true), ("ball", 14.0, 58.0, false)];
    m
}

// ---- the reef ----------------------------------------------------------------------------

/// Many small ones that agree on the way.
fn shoal(r: &Ramp, n: i32, seed: i32) -> Sprite {
    let mut p = pix(170, 80);
    for i in 0..n {
        let (x, y) = ((hash2(i, seed, 2501) * 154.0) as i32, 4 + (hash2(i, seed, 2503) * 66.0) as i32);
        p.ball(x as f32 + 5.5, y as f32 + 4.0, 5.5, 2.8, r).rect(x + 11, y + 2, 2, 4, r[2]).rect(x + 13, y, 1, 8, r[1]).dot(x + 2, y + 3, INK);
    }
    p.done()
}

pub fn reef() -> Map {
    const TONES: [&Ramp; 7] = [&CORAL, &VIOLET, &BRASS, &MAGENTA, &AQUA, &ORANGE, &MINT];
    let (w, by) = (900.0, 3072.0);
    let mut m = Map::new(v2(6144.0, by), w, v2(3860.0, 2040.0), scenery3::reef);
    (m.clear, m.ambience, m.room, m.temp) = (2.8, Sfx::Under, 0.35, 24.0);
    m.ends(Skin::Rock);
    // Less and less light on the way down.
    for i in 0..30 {
        let y = 1200.0 + i as f32 * 63.0;
        let t = ((y - 1200.0) / 1760.0).powf(1.6).min(1.0);
        m.lit_room(0.0, y, 6144.0, y + 63.0, [lerp(1.0, 0.24, t), lerp(1.0, 0.34, t), lerp(1.0, 0.54, t)]);
    }
    let island = [(48.0, w - 152.0), (420.0, w - 156.0), (560.0, w - 104.0), (700.0, w - 40.0), (860.0, w + 40.0)];
    let slope = [(860.0, w + 40.0), (1010.0, 1130.0), (1110.0, 1390.0), (1230.0, 1660.0), (1420.0, 1930.0), (1640.0, 2110.0), (1900.0, 2160.0), (2150.0, 2116.0), (2400.0, 2170.0), (2640.0, 2204.0)];
    let sand: [(f32, f32); 6] = [(2640.0, 2204.0), (3000.0, 2230.0), (3420.0, 2222.0), (3660.0, 2210.0), (4500.0, 2210.0), (4660.0, 2216.0)];
    let trench = [(4660.0, 2216.0), (4740.0, 2430.0), (4820.0, 2700.0), (4920.0, 2850.0), (5080.0, 2890.0), (5240.0, 2880.0), (5340.0, 2800.0), (5420.0, 2560.0), (5500.0, 2200.0)];
    let rock_wall = [(5500.0, 2200.0), (5560.0, 1800.0), (5630.0, 1300.0), (5690.0, 950.0), (5730.0, 850.0), (5800.0, 824.0), (6096.0, 812.0)];
    // Rock, and what has settled on it.
    for (top, thick, s) in [(&island[..], 230.0, Skin::Dune), (&slope[..], 150.0, Skin::Reef), (&sand[..], 170.0, Skin::Dune)] {
        let below: Vec<(f32, f32)> = top.iter().map(|p| (p.0, p.1 + thick)).collect();
        m.ground(&below, by, Skin::Rock);
        strip(&mut m, top, thick, s);
    }
    m.ground(&trench, by, Skin::Basalt).ground(&rock_wall, by, Skin::Rock);
    // Nothing down there ends in a straight line.
    m.poly(&[(2640.0, 2204.0), (2736.0, 2210.0), (2640.0, 2352.0)], Skin::Reef).poly(&[(4660.0, 2390.0), (4660.0, by), (4540.0, by)], Skin::Basalt).poly(&[(5500.0, 2200.0), (5600.0, by), (5500.0, by)], Skin::Basalt);
    // An arch that the sea has made.
    m.poly(&[(2170.0, 2130.0), (2196.0, 1960.0), (2224.0, 1880.0), (2280.0, 1900.0), (2286.0, 2160.0)], Skin::Reef).poly(&[(2470.0, 2190.0), (2440.0, 1920.0), (2500.0, 1880.0), (2536.0, 1990.0), (2560.0, 2200.0)], Skin::Reef).poly(&[(2224.0, 1880.0), (2262.0, 1826.0), (2360.0, 1800.0), (2456.0, 1822.0), (2500.0, 1880.0), (2440.0, 1920.0), (2280.0, 1900.0)], Skin::Reef);

    // Dry rooms on the bottom of the sea, so the water has to go around them.
    let (bf, bc) = (2130.0, 1970.0);
    let sea = 2960.0;
    for (a, b, t, z) in [(48.0, 3700.0, w, sea), (3700.0, 3884.0, w, bc - 16.0), (3884.0, 4316.0, w, 1784.0), (4316.0, 4500.0, w, bc - 16.0), (4500.0, 5760.0, w, sea), (3700.0, 4500.0, bf + 12.0, sea)] {
        m.pool(a, b, t, z, 0);
    }
    base(&mut m, bf, bc);
    galleon(&mut m);

    // The garden.
    for i in 0..34 {
        let h = |k| hash2(i, k, 2511);
        let x = 900.0 + i as f32 * 52.0 + h(1) * 30.0;
        let steep = x < 1640.0;
        let y = along(&slope, x) as i32 + if steep { 20 } else { 8 };
        let (r, sd) = (TONES[(h(2) * 6.99) as usize], i * 3 + 1);
        let k = 0.8 + h(3) * 0.7;
        let z = move |n: f32| (n * k) as i32;
        let s = &mut m.set;
        match (h(4) * 7.0) as i32 {
            0 | 1 => s.draw(x as i32, y, move || coral(z(84.0), z(74.0), r, sd)),
            2 => s.draw(x as i32, y, move || brain_coral(z(70.0), z(44.0), r, sd)),
            3 => s.draw(x as i32, y, move || sea_fan(z(74.0), z(80.0), r, sd)),
            4 => s.draw(x as i32, y, move || anemone(z(54.0), z(40.0), r, sd)),
            _ => s.draw(x as i32, y, move || kelp(z(170.0), sd)),
        };
    }
    let s = &mut m.set;
    for (x, h, sd) in [(1240, 300, 2), (1300, 220, 5), (1730, 240, 7), (2040, 320, 9), (2600, 260, 4), (2650, 180, 6), (3560, 200, 3), (3610, 280, 8), (4560, 230, 10), (4620, 160, 12)] {
        s.draw(x, along(if x < 2640 { &slope } else { &sand }, x as f32) as i32 + 8, move || kelp(h, sd));
    }
    s.draw(2362, 1810, || coral(120, 90, &MAGENTA, 21)).draw(2250, 1850, || sea_fan(60, 60, &VIOLET, 4)).draw(2470, 1846, || anemone(60, 44, &CORAL, 6)).draw(2070, 2138, || clam(&VIOLET)).draw(1820, 2152, || amphora(3)).draw(1880, 2162, || amphora(5)).draw(2360, 2166, || starfish(&ORANGE)).draw(2590, 2204, || starfish(&MAGENTA)).draw(2920, 2230, || clam(&CORAL)).draw(3600, 2216, || amphora(8)).draw(4580, 2216, || starfish(&CORAL));
    m.lamp(2070.0, 2110.0, 120.0, [0.4, 0.3, 0.56], Pulse(5.0));
    m.live(Bubbles, v2(2070.0, 2100.0), v2(0.0, -300.0), 4.0, 6.0, 0xd8f4ff).live(Bubbles, v2(1500.0, 1990.0), v2(30.0, -420.0), 5.0, 9.0, 0xd8f4ff).live(Bubbles, v2(2360.0, 1800.0), v2(-20.0, -380.0), 4.0, 7.0, 0xd8f4ff);

    // The trench, where nobody asked for light.
    let deep = |x: i32| along(&trench, x as f32) as i32;
    m.set.draw(5080, 2896, || whale_bones(380));
    for (i, (x, w, h)) in [(4900, 80, 110), (5290, 90, 140), (4985, 60, 70)].into_iter().enumerate() {
        m.set.draw(x, deep(x) + 14, move || vent(w, h, i as i32 + 4));
        m.lives.push(super::show::Live { k: Smoke, p: v2(x as f32, (deep(x) - h) as f32), go: v2(20.0, -340.0), size: 13.0, every: 7.0 + i as f32, c: 0x1c2030 });
        m.lamp(x as f32, (deep(x) - h) as f32, 190.0, LAVA, Flicker);
    }
    gem(&mut m, 4830.0, 2716.0, 60, 80, &AQUA, 4, false);
    gem(&mut m, 5380.0, 2690.0, 70, 90, &AQUA, 7, false);
    gem(&mut m, 5190.0, 2890.0, 44, 50, &VIOLET, 9, false);
    for (x, y, far, s, r, sd) in [(4860.0, 2560.0, -190.0, 23.0, &MAGENTA, 1), (5000.0, 2380.0, -150.0, 31.0, &AQUA, 2), (5150.0, 2650.0, -260.0, 27.0, &VIOLET, 3), (5290.0, 2460.0, -170.0, 35.0, &MAGENTA, 4), (5060.0, 2760.0, -120.0, 21.0, &AQUA, 5), (5230.0, 2160.0, -200.0, 38.0, &VIOLET, 6), (1960.0, 1500.0, -190.0, 40.0, &MAGENTA, 7), (2700.0, 1560.0, -160.0, 36.0, &AQUA, 8)] {
        m.toy(v2(x, y), (0.5, 0.5), Way::Glide(v2(30.0, far), s), Steady, move || jelly(r, sd));
    }
    for (x, y, c) in [(5000.0, 2300.0, [0.1, 0.34, 0.4]), (5150.0, 2520.0, [0.24, 0.14, 0.42]), (4870.0, 2470.0, [0.4, 0.12, 0.34])] {
        m.lamp(x, y, 230.0, c, Pulse(7.0));
    }
    m.toy(v2(4790.0, 1880.0), (0.5, 0.5), Way::Glide(v2(640.0, 160.0), 64.0), Steady, submarine);

    // Everybody who lives here. Things swim to where they look.
    for (y, far, t, r, n, sd) in [(1240.0, -60.0, 74.0, &AQUA, 13, 1), (1560.0, 40.0, 93.0, &ORANGE, 11, 2), (1840.0, -30.0, 82.0, &BRASS, 14, 3), (2040.0, 30.0, 110.0, &TEAL, 10, 4), (1400.0, 90.0, 121.0, &MAGENTA, 12, 5), (1700.0, -90.0, 101.0, &AQUA, 12, 6)] {
        m.toy(v2(6300.0, y), (0.5, 0.5), Way::Pass(v2(-6500.0, far), t), Steady, move || shoal(r, n, sd));
    }
    m.toy(v2(6500.0, 1360.0), (0.5, 0.5), Way::Pass(v2(-6900.0, 260.0), 88.0), Steady, shark).toy(v2(6700.0, 1760.0), (0.5, 0.5), Way::Pass(v2(-7100.0, -200.0), 131.0), Steady, shark);
    for (x, y, r, s) in [(2320.0, 2060.0, &ORANGE, 0.5), (2380.0, 2090.0, &ORANGE, -0.6), (1760.0, 2050.0, &VIOLET, 0.4), (3080.0, 2150.0, &TEAL, 0.5)] {
        m.toy(v2(x, y), (0.5, 0.5), Way::Orbit(30.0, s, 0.0), Steady, move || fish(r));
    }

    // Up there it is a nice day.
    let i0 = |x: i32| along(&island, x as f32) as i32 + 6;
    let s = &mut m.set;
    for (x, h, sd) in [(86, 170, 3), (236, 200, 1), (500, 150, 6), (640, 130, 9)] {
        s.draw(x, i0(x), move || palm(h, sd));
    }
    s.draw(306, i0(306) + 2, || leaf_hut(130, 110)).draw(560, i0(560), || thicket(90, 46, 4)).draw(420, i0(420), || thicket(110, 54, 7)).draw(696, i0(696), || guidepost(&["DOWN", "HOTEL"])).draw(790, i0(790), || starfish(&CORAL));
    s.draw(5930, 822, || lighthouse(430)).draw(5800, 832, || crate::art::decor2::rock(80, 44, &STONE, 3)).draw(6050, 820, || bush(70, 34, &GREEN, 2));
    m.lamp(5930.0, 402.0, 340.0, [0.6, 0.54, 0.36], Pulse(4.0));
    m.toy(v2(1500.0, w + 14.0), (0.5, 1.0), Way::Glide(v2(3.0, -7.0), 3.2), Steady, || buoy(&CRIMSON)).toy(v2(4100.0, w + 14.0), (0.5, 1.0), Way::Glide(v2(-3.0, -8.0), 3.7), Steady, || buoy(&BRASS));
    for (x, y, far, s, up) in [(-200.0, 520.0, 6700.0, 80.0, true), (6400.0, 440.0, -6900.0, 96.0, false)] {
        m.toy(v2(x, y), (0.5, 0.5), Way::Pass(v2(far, 40.0), s), Steady, move || gull(up));
    }
    m.toy(v2(5930.0, 330.0), (0.5, 0.5), Way::Orbit(120.0, 0.45, 0.0), Steady, || gull(true));
    m.prop("boat", 1120.0, w + 12.0).prop("chair", 200.0, along(&island, 200.0)).prop("barrel", 390.0, along(&island, 390.0)).prop("log", 130.0, along(&island, 130.0));
    m.prop("anvil", 1960.0, 2152.0).prop("cannonball", 2830.0, 2222.0).prop("safe", 3540.0, 2219.0).prop("cinder", 4620.0, 2216.0);
    m.cast = vec![("luffa", -50.0, 0.0, false), ("pumpkin", 30.0, 0.0, true)];
    m
}

/// Home of the people who study the reef. The door is a hole in the floor.
fn base(m: &mut Map, f: f32, c: f32) {
    let hull = Skin::Panel;
    let (fi, ci) = (f as i32, c as i32);
    m.block(3700.0, c - 16.0, 3716.0, f + 16.0, hull).block(4484.0, c - 16.0, 4500.0, f + 16.0, hull);
    m.block(3716.0, c - 16.0, 3960.0, c, hull).block(4050.0, c - 16.0, 4484.0, c, hull).block(3716.0, f, 4080.0, f + 16.0, hull).block(4210.0, f, 4484.0, f + 16.0, hull);
    // A room with a view on top of it.
    m.block(3884.0, 1784.0, 3900.0, c - 16.0, hull).block(4300.0, 1784.0, 4316.0, c - 16.0, hull).block(3884.0, 1784.0, 4316.0, 1800.0, hull).poly(&[(3884.0, 1784.0), (3950.0, 1744.0), (4250.0, 1744.0), (4316.0, 1784.0)], hull);
    for x in [3730.0, 3960.0, 4300.0, 4456.0] {
        m.block(x, f + 16.0, x + 14.0, 2214.0, Skin::Plate);
    }
    room(m, (3900.0, 1800.0, 4300.0, c - 16.0), [0.8, 0.84, 0.92], TEAL[1], |x, y| panels(x, y, &SHIP, 0.62));
    room(m, (3960.0, c - 16.0, 4050.0, c), [0.8, 0.82, 0.86], 0, |x, y| panels(x, y, &SHIP, 0.5));
    room(m, (3716.0, c, 4484.0, f), [0.9, 0.88, 0.84], TEAL[1], |x, y| panels(x, y, &WHITEWASH, 0.76));
    m.set.paint((4080, fi, 4210, fi + 16), |x, y| panels(x, y, &SHIP, 0.4));
    let s = &mut m.set;
    s.draw(4110, 1906, || panorama(330, 92)).draw(4240, ci - 16, || console(100, 54, 21)).draw(4090, ci - 16, || desk(4)).draw(3925, 1890, || clock(true));
    let port = s.pic(|| porthole(50));
    for x in [3850, 4145, 4420] {
        s.put(port, x, ci + 78);
    }
    s.draw(4005, fi, || rungs(330)).draw(3764, fi, || bed(84, &TEAL)).draw(3764, fi - 74, || shelf(80, 4)).draw(3930, fi, || locker(&TEAL, 3)).draw(4300, fi, || lab_table(120, 6)).draw(4390, fi, || specimen(100, 0x7af0d0, 2)).draw(4452, fi, || rack(104, 8)).draw(4236, fi, || space_suit(&BRASS)).draw(4056, fi, || space_suit(&BRASS)).draw(4290, ci + 62, || whiteboard(80, 46, 9)).draw(4145, ci + 20, || pipe(300, 8, &BRASS, true)).draw(4180, fi - 40, || warning(3));
    for (x, y) in [(3790.0, c), (4100.0, c), (4350.0, c), (4110.0, 1800.0)] {
        cage(m, x, y, 200.0, [0.5, 0.5, 0.46], Steady);
    }
    // Light for the neighbours.
    for (x, y) in [(3680.0, 2000.0), (4520.0, 2000.0), (3860.0, 1820.0), (4340.0, 1820.0), (4145.0, 2170.0)] {
        m.lamp(x, y, 260.0, [0.42, 0.5, 0.42], Steady);
    }
    m.live(Bubbles, v2(4470.0, 1950.0), v2(10.0, -420.0), 5.0, 5.0, 0xd8f4ff).live(Bubbles, v2(4120.0, 2200.0), v2(0.0, -60.0), 3.0, 2.4, 0xd8f4ff);
    m.prop("chair", 4170.0, c - 16.0).prop("table", 3860.0, f).prop("jar", 3850.0, f - 32.0).prop("lantern", 3872.0, f - 32.0).prop("harpoon", 4270.0, c - 16.0).prop("gasbottle", 3970.0, f).prop("gasbottle", 3946.0, f).prop("crate", 4345.0, f);
}

/// It had gold on board, and a captain who knew a short cut.
fn galleon(m: &mut Map) {
    let wood = Skin::Planks;
    m.poly(&[(2780.0, 2206.0), (3340.0, 2206.0), (3320.0, 2236.0), (2800.0, 2236.0)], wood);
    m.poly(&[(3324.0, 2206.0), (3340.0, 2010.0), (3450.0, 1976.0), (3420.0, 2090.0), (3364.0, 2190.0), (3340.0, 2210.0)], wood).poly(&[(2780.0, 2210.0), (2796.0, 1924.0), (2700.0, 1924.0), (2716.0, 2060.0), (2744.0, 2160.0)], wood);
    m.block(2790.0, 2104.0, 2990.0, 2112.0, wood).block(3090.0, 2104.0, 3334.0, 2112.0, wood).block(2796.0, 2006.0, 2980.0, 2016.0, wood).block(3080.0, 2006.0, 3340.0, 2016.0, wood);
    m.block(2690.0, 1914.0, 2940.0, 1924.0, wood).block(2928.0, 1924.0, 2938.0, 1950.0, wood);
    m.poly(&[(3150.0, 2006.0), (3166.0, 2006.0), (3270.0, 1720.0), (3260.0, 1716.0)], wood);
    // The planks that the worms have left.
    m.set.paint((2740, 1924, 3420, 2210), |x, y| {
        let left = 2744.0 + (2210 - y) as f32 * -0.02;
        let right = if y < 2010 { 2934.0 } else { 3336.0 };
        let hole = noise2(x as f32 * 0.024, y as f32 * 0.03, 2521) > if y < 2016 { 0.78 } else { 0.64 };
        if (x as f32) < left || x as f32 > right || hole { 0 } else { dim(boards(x, y, &BROWN, 0.5, true), 0.74) }
    });
    let s = &mut m.set;
    s.draw(3260, 2206, chest).draw(3190, 2208, || heap(80, 22, &GOLD, 3)).draw(2850, 2006, throne).draw(3130, 2206, || net(80, 50)).draw(3060, 2208, || amphora(2)).draw(2830, 2206, || stock(80, 60, 6)).draw(3470, 2228, anchor).draw(3420, 1980, || sea_fan(60, 60, &CORAL, 8)).draw(2720, 1918, || coral(60, 50, &MAGENTA, 5)).draw(3300, 2010, || anemone(44, 34, &VIOLET, 3)).draw(3246, 1790, || torn_sail(120, 130));
    s.draw_front(2752, 2030, crest).draw_front(3410, 2060, || sea_fan(40, 40, &VIOLET, 5));
    m.lamp(3250.0, 2170.0, 200.0, [0.62, 0.48, 0.2], Pulse(6.0));
    m.fixed("cannon", 3230.0, 2006.0).prop("cannonball", 3300.0, 2104.0).prop("cannonball", 3280.0, 2104.0).prop("anvil", 2900.0, 2104.0);
    m.live(Bubbles, v2(3000.0, 2190.0), v2(0.0, -380.0), 4.0, 8.0, 0xd8f4ff);
}

/// Cloth that has seen better winds.
fn torn_sail(w: i32, h: i32) -> Sprite {
    let mut p = Pix::new(w, h, Mat::Cloth);
    for y in 0..h {
        let end = h as f32 * (0.62 + 0.36 * noise2(y as f32 * 0.1, 3.0, 2541));
        for x in 0..w {
            let rag = h as f32 * (0.55 + 0.45 * noise2(x as f32 * 0.09, 1.0, 2543));
            let hole = noise2(x as f32 * 0.07, y as f32 * 0.07, 2547) > 0.7;
            if (y as f32) < rag && (x as f32) < end + 20.0 && !hole {
                p.dot(x, y, ramp(&SAND, 0.66 + (x as f32 * 0.12).sin() * 0.14 - y as f32 / h as f32 * 0.2, x, y));
            }
        }
    }
    p.tube(0, 0, w, 5, &BROWN, true);
    p.done()
}

/// What is left of somebody's crest.
fn crest() -> Sprite {
    let mut p = pix(28, 26);
    p.line(3, 22, 24, 8, BONE[2]).line(3, 21, 24, 7, BONE[3]).line(3, 8, 24, 22, BONE[2]).line(3, 7, 24, 21, BONE[3]).ball(13.5, 10.0, 7.5, 7.0, &BONE).rect(10, 15, 7, 4, BONE[3]).disc(10.5, 10.0, 2.0, 2.2, INK).disc(16.5, 10.0, 2.0, 2.2, INK).rect(12, 17, 1, 3, BONE[1]).rect(14, 17, 1, 3, BONE[1]);
    p.done()
}

// ---- the tower ---------------------------------------------------------------------------

/// How many floors have walls, and how many there are.
const DONE: i32 = 22;
const FLOORS: i32 = 32;

pub fn highrise() -> Map {
    let (g, by) = (5700.0, 6144.0);
    let gi = g as i32;
    let up = move |k: i32| g - 200.0 - (k - 1) as f32 * 132.0;
    let roof = up(FLOORS);
    let mut m = Map::new(v2(3584.0, by), g, v2(1500.0, roof - 84.0), scenery3::skyline);
    (m.ambient, m.ambience, m.room, m.temp) = ([1.0, 0.97, 0.93], Sfx::Wind, 0.12, 17.0);
    m.ends(Skin::Concrete);
    m.block(48.0, g, 3536.0, g + 26.0, Skin::Cobble).block(48.0, g + 26.0, 3536.0, by, Skin::Asphalt);
    // The neighbours have windows, too.
    for x0 in [0, 3536] {
        m.set.paint_front((x0, 0, x0 + 48, gi), |x, y| {
            let (u, v) = (x.rem_euclid(24), y.rem_euclid(44));
            if !(4..20).contains(&u) || v < 14 { 0 } else if u == 4 || v == 14 { 0x2a3040 } else { ramp(&GLASS, 0.24 + hash2(x / 24, y / 44, 2551) * 0.4 + if (x + y).rem_euclid(19) < 4 { 0.16 } else { 0.0 }, x, y) }
        });
    }

    // The lift shaft goes all the way down. The lift went first.
    let (x0, x1, a, b) = (1200.0, 2400.0, 1760.0, 1840.0);
    let light = [0.94, 0.92, 0.9];
    m.set.paint((1744, up(DONE + 1) as i32 + 12, 1856, gi), |x, y| {
        let rail = (x - 1766).abs() < 3 || (x - 1834).abs() < 3;
        if rail { ramp(&STEEL, 0.4, x, y) } else { dim(bricks(x, y, &CONCRETE, 0.5), 0.8) }
    });
    m.lit_room(1752.0, up(DONE + 1) + 12.0, 1848.0, g, [0.6, 0.6, 0.66]);
    for k in 1..=DONE {
        let (y, top) = (up(k), up(k + 1) + 12.0);
        m.block(x0 + 16.0, y, a, y + 12.0, Skin::Concrete).block(b, y, x1 - 16.0, y + 12.0, Skin::Concrete);
        m.block(x0, y - 48.0, x0 + 16.0, y + 12.0, Skin::Concrete).block(x1 - 16.0, y - 48.0, x1, y + 12.0, Skin::Concrete);
        m.block(1744.0, top, 1752.0, y - 92.0, Skin::Plaster).block(1848.0, top, 1856.0, y - 92.0, Skin::Plaster);
        m.fixed("pane", x0 + 8.0, y - 48.0).fixed("pane", x1 - 8.0, y - 48.0);
        m.set.draw(1800, y as i32, move || lift_doors(k));
        for (left, kind) in [(1216, k * 3 % 10), (1848, (k * 7 + 4) % 10)] {
            office(&mut m, (left, top, left + 536, y), kind, k * 2 + (left > 1500) as i32);
        }
    }
    // Where one comes in.
    let hall = up(1);
    m.block(x0, hall + 12.0, x0 + 16.0, g - 116.0, Skin::Concrete).block(x1 - 16.0, hall + 12.0, x1, g - 116.0, Skin::Concrete);
    for (l, r) in [(x0, 1752.0), (1848.0, x1)] {
        room(&mut m, (l, hall + 12.0, r, g), light, STONE[1], |x, y| if (g_line(y)..g_line(y) + 3).contains(&y) { BRASS[2] } else { ashlar(x, y, &WHITEWASH, 0.74) });
        crown_light(&mut m, (l + r) * 0.5, hall + 12.0);
    }
    let s = &mut m.set;
    s.draw(1800, gi, || lift_doors(0)).draw(1400, gi, || desk(3)).draw(1420, gi - 92, || sign("MARROW TOWER", &BLUE, WHITE, 2)).draw(1650, gi, || pot_plant(2)).draw(1270, gi, || pot_plant(5)).draw(1980, gi - 84, || painting(90, 60, 4)).draw(2180, gi - 84, || painting(110, 60, 7)).draw(2330, gi, || pot_plant(8)).draw(1690, gi - 40, || warning(1)).draw(1920, gi - 60, || sign("USE THE STAIRS", &CRIMSON, WHITE, 1));
    m.prop("sofa", 2090.0, g).prop("sofa", 2220.0, g).prop("mattress", 1800.0, g).prop("table", 1560.0, g);

    // From here on it is only steel. They ran out of walls.
    let mut gaps = Vec::new();
    for k in DONE + 1..=FLOORS {
        let y = up(k);
        for (l, r) in [(x0, a), (b, x1)] {
            let h = hash2(k, l as i32, 2553);
            if k > DONE + 1 && k < FLOORS && h < 0.6 {
                let (q, wide) = (lerp(l + 120.0, r - 280.0, h / 0.6).round(), 110.0 + (hash2(k, l as i32, 2557) * 60.0).round());
                m.block(l, y, q, y + 10.0, Skin::Plate).block(q + wide, y, r, y + 10.0, Skin::Plate);
                gaps.push((k, q, q + wide));
            } else {
                m.block(l, y, r, y + if k == DONE + 1 { 12.0 } else { 10.0 }, if k == DONE + 1 { Skin::Concrete } else { Skin::Plate });
            }
        }
    }
    m.set.paint((1200, roof as i32, 2400, up(DONE + 1) as i32), move |x, y| {
        let v = (y - roof as i32).rem_euclid(132);
        for (i, c) in [1200, 1386, 1572, 1746, 1840, 2026, 2212, 2386].into_iter().enumerate() {
            let u = x - c;
            if (0..14).contains(&u) {
                return ramp(&RUST, if u < 3 || u > 10 { 0.66 } else { 0.4 } + if v % 22 == 6 && u % 9 == 2 { 0.3 } else { 0.0 }, x, y);
            }
            // Some fields are braced against the wind.
            if (14..186).contains(&u) && i != 3 && i != 7 && hash2(i as i32, (y - roof as i32) / 132, 2559) < 0.4 {
                let d = (v - 10) * 172 / 122;
                if (u - 14 - d).abs() < 3 || (185 - u - d).abs() < 3 {
                    return ramp(&RUST, 0.34, x, y);
                }
            }
        }
        0
    });
    let top = roof as i32;
    let at = |k: i32| up(k) as i32;
    let s = &mut m.set;
    s.draw(1320, top, loo).draw(2060, top, || pallet(3)).draw(1660, top, || stock(100, 60, 7)).draw(2250, top, || heap(110, 34, &STONE, 4)).draw(1300, at(24), || pallet(5)).draw(2290, at(24), || pallet(8)).draw(1640, at(26), || stock(110, 70, 11)).draw(2120, at(28), || pallet(1)).draw(1280, at(29), || stock(90, 60, 13)).draw(1930, at(23), aircon).draw(2010, at(23), aircon).draw(2200, at(23), roof_tank).draw(1400, at(23), || antenna(90)).draw(1880, top - 34, || warning(3));
    for (x, k) in [(1480.0, 24), (2130.0, 25), (1300.0, 27), (2300.0, 29), (1600.0, 31), (2000.0, 32)] {
        // Not where the floor has a hole.
        let x = gaps.iter().find(|g| g.0 == k && x > g.1 - 12.0 && x < g.2 + 12.0).map_or(x, |g| g.1 - 40.0);
        cage(&mut m, x, up(k) + 10.0, 190.0, WARM, Dusk);
    }
    m.prop("cinder", 1590.0, roof).prop("cinder", 1626.0, roof).prop("bucket", 1420.0, roof).prop("mixer", 1980.0, roof).prop("cart", 2170.0, up(23)).prop("girder", 1420.0, up(25)).prop("beam", 1950.0, up(27)).prop("gasbottle", 1250.0, up(26)).prop("ladder", 1230.0, up(28)).prop("bucket", 2350.0, up(30)).prop("cone", 1880.0, roof).prop("cone", 1735.0, roof).prop("wrench", 1470.0, roof).prop("sandbag", 1330.0, up(30)).prop("winch", 1900.0, up(29));

    // The crane, and lunch.
    let jib = 1000.0;
    lattice(&mut m, (2840.0, jib, 2888.0, g), &BRASS);
    lattice(&mut m, (1560.0, jib - 30.0, 3300.0, jib), &BRASS);
    m.block(1560.0, jib, 3300.0, jib + 10.0, Skin::Plate).block(3190.0, jib + 10.0, 3290.0, jib + 84.0, Skin::Concrete).block(2790.0, g - 30.0, 2940.0, g, Skin::Concrete);
    m.set.draw(2864, jib as i32 - 30, crane_top).draw(2922, jib as i32 + 84, crane_cab);
    let girder = roof - 100.0;
    m.block(2450.0, girder, 2690.0, girder + 14.0, Skin::Plate);
    m.set.draw(2570, girder as i32, move || slings(240, (girder - jib) as i32 - 10));
    m.toy(v2(1900.0, jib + 10.0), (0.5, 0.0), Way::Swing(0.06, 6.0), Steady, || hook(150));
    // Somebody was cleaning the windows. He was not finished.
    let lift = up(17) + 40.0;
    m.block(1050.0, lift, 1180.0, lift + 8.0, Skin::Plate);
    m.set.draw(1115, lift as i32 + 8, move || window_lift(130, (lift - up(DONE + 1)) as i32)).draw(1132, up(DONE + 1) as i32, davit);
    m.prop("bucket", 1080.0, lift);

    street(&mut m, g);
    for (x, y, far, s, u) in [(-200.0, 1500.0, 4100.0, 60.0, true), (3800.0, 2300.0, -4100.0, 71.0, false), (-200.0, 3400.0, 4100.0, 83.0, true)] {
        m.toy(v2(x, y), (0.5, 0.5), Way::Pass(v2(far, -60.0), s), Steady, move || gull(u));
    }
    m.toy(v2(-400.0, 760.0), (0.5, 0.5), Way::Pass(v2(4500.0, 60.0), 120.0), Steady, blimp).toy(v2(520.0, 2900.0), (0.5, 0.5), Way::Glide(v2(260.0, -160.0), 26.0), Steady, || helicopter(&CRIMSON));
    m.cast = vec![("butternut", -84.0, 0.0, false), ("pumpkin", -22.0, 0.0, false), ("cuke", 34.0, 0.0, true), ("calabash", 86.0, 0.0, true)];
    m.card = Some(v2(2570.0, girder - 60.0));
    m
}

/// Where the brass line in the hall is.
fn g_line(y: i32) -> i32 {
    y - y.rem_euclid(66) + 40
}

/// Round lamps for a high ceiling.
fn crown_light(m: &mut Map, x: f32, y: f32) {
    m.toy(v2(x, y), (0.5, 0.0), Way::Swing(0.02, 6.0), Steady, || hanging_lamp(50, &BRASS));
    m.lamp(x, y + 66.0, 260.0, WARM, Steady);
}

/// One of ten ways to spend the day.
fn office(m: &mut Map, a: (i32, f32, i32, f32), kind: i32, seed: i32) {
    let (x, y) = (a.0, a.3 as i32);
    let at = (a.0 as f32, a.1, a.2 as f32, a.3);
    let day = [0.95, 0.92, 0.88];
    let sd = seed;
    let view = |m: &mut Map| {
        m.set.draw(x + 268, y - 42, || panorama(500, 66));
    };
    match kind {
        0 => {
            room(m, at, day, IRON[2], |x, y| plaster(x, y, &SAND, 0.84));
            view(m);
            m.set.draw(x + 90, y, move || desk(sd)).draw(x + 250, y, move || desk(sd + 1)).draw(x + 410, y, move || desk(sd + 2)).draw(x + 500, y, move || pot_plant(sd));
            m.prop("chair", x as f32 + 170.0, a.3).prop_left("chair", x as f32 + 330.0, a.3);
        }
        1 => {
            room(m, at, day, TEAL[1], |x, y| plaster(x, y, &MINT, 0.84));
            m.set.draw(x + 150, y - 40, move || whiteboard(150, 64, sd)).draw(x + 380, y - 42, || panorama(230, 66)).draw(x + 40, y, move || pot_plant(sd));
            m.prop("table", x as f32 + 170.0, a.3).prop("table", x as f32 + 244.0, a.3).prop("chair", x as f32 + 112.0, a.3).prop_left("chair", x as f32 + 304.0, a.3);
        }
        2 => {
            room(m, at, [0.98, 0.92, 0.84], WOOD[1], |x, y| tiles(x, y, 12, &WHITEWASH, 0.84));
            m.set.draw(x + 110, y, || counter(150, &ORANGE)).draw(x + 110, y - 66, || cupboards(150, &ORANGE)).draw(x + 214, y, || stove()).draw(x + 268, y, || cooler()).draw(x + 420, y - 42, || panorama(170, 66)).draw(x + 320, y - 80, || clock(true));
            m.prop("fridge", x as f32 + 316.0, a.3).prop("table", x as f32 + 420.0, a.3).prop("chair", x as f32 + 476.0, a.3).prop("jar", x as f32 + 410.0, a.3 - 32.0);
        }
        3 => {
            room(m, at, [0.5, 0.56, 0.72], IRON[1], |x, y| panels(x, y, &IRON, 0.62));
            for i in 0..6 {
                m.set.draw(x + 60 + i * 56, y, move || rack(104, sd + i));
            }
            m.set.draw(x + 440, y, move || console(120, 56, sd)).draw(x + 440, y - 64, move || screen(70, 36, 1, 0x7ac8ff, sd));
            m.lamp(x as f32 + 200.0, a.3 - 60.0, 210.0, [0.14, 0.34, 0.5], Pulse(3.0));
        }
        4 => {
            room(m, at, [0.9, 0.8, 0.66], WOOD[0], |x, y| boards(x, y, &WOOD, 0.62, false));
            m.set.draw(x + 60, y, move || bookcase(90, 96, sd)).draw(x + 200, y - 50, move || painting(90, 56, sd)).draw(x + 200, y, move || desk(sd)).draw(x + 300, y, || clock(false)).draw(x + 420, y - 42, || panorama(190, 66)).draw(x + 330, y - 40, || portrait(4));
            m.prop("sofa", x as f32 + 420.0, a.3).prop("safe", x as f32 + 500.0, a.3).prop("chair", x as f32 + 130.0, a.3);
        }
        5 => {
            room(m, at, day, CRIMSON[1], |x, y| paper(x, y, &ROSE, 1, 0.8));
            view(m);
            m.set.draw(x + 60, y, move || pot_plant(sd)).draw(x + 250, y, television).draw(x + 330, y, move || pot_plant(sd + 3)).draw(x + 470, y, || cooler());
            m.prop("sofa", x as f32 + 150.0, a.3).prop("ball", x as f32 + 380.0, a.3).prop("ball", x as f32 + 410.0, a.3);
        }
        6 => {
            room(m, at, [0.9, 0.96, 0.98], TEAL[1], |x, y| tiles(x, y, 10, &MINT, 0.86));
            for i in 0..4 {
                m.set.draw(x + 60 + i * 64, y, || toilet());
                m.set.paint((x + 88 + i * 64, y - 80, x + 93 + i * 64, y - 8), |x, y| ramp(&TEAL, 0.6, x, y));
            }
            m.set.draw(x + 350, y, || sink()).draw(x + 400, y, || sink()).draw(x + 475, y - 40, || window(50, 60, &WHITEWASH, Pane::Sky, 3));
            m.prop("bucket", x as f32 + 440.0, a.3);
        }
        7 => {
            room(m, at, [0.74, 0.7, 0.66], BROWN[1], |x, y| plaster(x, y, &STONE, 0.72));
            for i in 0..4 {
                m.set.draw(x + 70 + i * 92, y, move || bookcase(84, 100, sd * 5 + i));
            }
            m.set.draw(x + 460, y, move || stock(110, 70, sd));
            m.prop("box", x as f32 + 380.0, a.3).prop("box", x as f32 + 380.0, a.3 - 28.0);
        }
        8 => {
            room(m, at, day, BLUE[1], |x, y| plaster(x, y, &LILAC, 0.86));
            m.set.draw(x + 70, y, copier).draw(x + 140, y, copier).draw(x + 230, y, move || locker(&BLUE, sd)).draw(x + 266, y, move || locker(&BLUE, sd + 1)).draw(x + 180, y - 50, move || poster(sd)).draw(x + 400, y - 42, || panorama(210, 66)).draw(x + 400, y, move || desk(sd));
            m.prop("smallcrate", x as f32 + 310.0, a.3).prop("chair", x as f32 + 480.0, a.3);
        }
        _ => {
            room(m, at, [0.8, 0.78, 0.76], 0, |x, y| bricks(x, y, &CONCRETE, 0.76));
            m.set.draw(x + 60, y, loo).draw(x + 160, y, move || pallet(sd)).draw(x + 440, y, move || heap(110, 30, &STONE, sd)).draw(x + 330, y - 42, || window(80, 60, &WOOD, Pane::Sky, 2));
            m.prop("cinder", x as f32 + 240.0, a.3).prop("cinder", x as f32 + 280.0, a.3).prop("cinder", x as f32 + 260.0, a.3 - 17.0).prop("bucket", x as f32 + 380.0, a.3);
        }
    }
    let dead = hash2(seed, kind, 2561) < 0.24;
    for d in [140.0, 400.0] {
        cage(m, x as f32 + d, a.1, 170.0, [0.44, 0.42, 0.36], if dead { Faulty } else { Steady });
    }
}

/// What people do who are not up there.
fn street(m: &mut Map, g: f32) {
    let gi = g as i32;
    let s = &mut m.set;
    let panes = [
        s.pic(|| window(34, 44, &STONE, Pane::Sky, 1)),
        s.pic(|| window(34, 44, &STONE, Pane::Sky, 4)),
        s.pic(|| window(34, 44, &STONE, Pane::Dark, 1)),
        s.pic(|| window(34, 44, &STONE, Pane::Sky, 6)),
        s.pic(|| window(34, 44, &STONE, Pane::Lit(0xffe0a0), 3)),
    ];
    facade(m, gi, Front { x0: 110, x1: 470, high: 508, kind: 0, r: &BRICK, k: 0.86 }, &panes);
    facade(m, gi, Front { x0: 470, x1: 780, high: 372, kind: 1, r: &SAND, k: 0.92 }, &panes);
    facade(m, gi, Front { x0: 780, x1: 1060, high: 576, kind: 0, r: &STONE, k: 0.88 }, &panes);
    let s = &mut m.set;
    s.draw(290, gi, || shop(150, 96, &GREEN, 0xffe0a0, 1, 5)).draw(290, gi - 88, || awning(160, &GREEN)).draw(620, gi, || shop(150, 96, &BLUE, 0xffd080, 2, 8)).draw(620, gi - 88, || awning(160, &CRIMSON)).draw(920, gi, || door(40, 80, &WOOD, Some(0xffd080), 4)).draw(420, gi, || door(36, 76, &TEAL, None, 2)).draw(1110, gi, || street_lamp(150, false)).draw(160, gi, || street_lamp(150, false)).draw(478, gi, || parked(&CRIMSON)).draw(760, gi, hydrant).draw(1000, gi, || bin(&GREEN)).draw(850, gi, || bench(80));
    for (x, h, sd) in [(1150, 130, 3), (700, 120, 8)] {
        s.draw(x, gi + 4, move || tree(100, h, &GREEN, sd));
    }
    // The other half of the building is still in boxes.
    s.draw(2570, gi, || fence(180, &BRASS)).draw(3420, gi, || fence(200, &BRASS)).draw(3130, gi, || digger(&BRASS)).draw(2700, gi, || heap(130, 44, &SAND, 6)).draw(3330, gi, || pallet(4)).draw(3440, gi, loo).draw(2480, gi - 30, || warning(1)).draw(3010, gi, || floodlight(170));
    m.block(3220.0, g - 84.0, 3300.0, g, Skin::BoxBlue);
    m.lamp(1120.0, g - 134.0, 230.0, [0.85, 0.68, 0.42], Dusk).lamp(170.0, g - 134.0, 230.0, [0.85, 0.68, 0.42], Dusk).lamp(3010.0, g - 150.0, 280.0, [0.7, 0.7, 0.66], Dusk);
    m.prop("cone", 2440.0, g).prop("cone", 2520.0, g).prop("truck", 640.0, g).prop("cinder", 3370.0, g).prop("tyre", 3050.0, g).prop("girder", 2620.0, g);
}

/// The peak that holds both arms of a crane.
fn crane_top() -> Sprite {
    let mut p = pix(1180, 96);
    for i in 0..3 {
        p.line(590, i, 4, 88 + i, IRON[1 + i as usize]).line(590, i, 970, 88 + i, IRON[1 + i as usize]);
    }
    for y in 0..96i32 {
        let half = 6 + y * 18 / 96;
        for x in 590 - half..590 + half {
            let u = x - 590;
            if u.abs() > half - 4 || y < 8 || (u + y).rem_euclid(24) < 3 || (u - y).rem_euclid(24) < 3 {
                p.dot(x, y, ramp(&BRASS, if u.abs() > half - 4 { 0.76 } else { 0.5 }, x, y));
            }
        }
    }
    p.rect(588, 0, 5, 5, lit(0xff4030, 255));
    p.done()
}

fn crane_cab() -> Sprite {
    let mut p = pix(66, 70);
    p.grad(0, 0, 66, 70, &BRASS, 0.8, 0.5, false).rect(0, 0, 66, 3, BRASS[4]).grad(24, 10, 36, 34, &GLASS, 0.8, 0.4, false).line(30, 40, 44, 14, GLASS[4]).line(33, 40, 47, 14, GLASS[4]).rect(41, 10, 3, 34, BRASS[1]).rect(6, 14, 12, 48, BRASS[1]).rect(8, 16, 8, 22, GLASS[2]);
    write(&mut p, 26, 52, "CRANE", INK, 1);
    p.done()
}

/// Ropes from one hook to both ends of a girder.
fn slings(w: i32, h: i32) -> Sprite {
    let mut p = pix(w, h);
    let k = h / 3;
    p.rect(w / 2 - 1, 0, 3, k, IRON[2]).ball(w as f32 * 0.5, k as f32, 8.0, 8.0, &BRASS);
    for i in 0..2 {
        p.line(w / 2, k + i, 14, h - 2 + i, IRON[3 - i as usize]).line(w / 2, k + i, w - 14, h - 2 + i, IRON[3 - i as usize]);
    }
    p.done()
}

/// Holds the ropes away from the wall.
fn davit() -> Sprite {
    let mut p = pix(172, 40);
    p.tube(0, 2, 158, 5, &STEEL, true).tube(140, 2, 6, 38, &STEEL, false).line(96, 6, 140, 34, STEEL[1]).line(97, 6, 141, 34, STEEL[2]).rect(128, 34, 34, 6, IRON[2]);
    p.done()
}

/// Slow, and very proud of what is written on it.
pub fn blimp() -> Sprite {
    let mut p = pix(300, 118);
    for s in [-1.0f32, 1.0] {
        p.poly_shade(&[(14.0, 50.0 + s * 8.0), (0.0, 50.0 + s * 44.0), (30.0, 50.0 + s * 46.0), (66.0, 50.0 + s * 20.0)], |x, y| ramp(&CRIMSON, 0.6 - s * 0.16, x, y));
    }
    p.shade_disc(156.0, 50.0, 142.0, 44.0, |u, v, (x, y)| ramp(if (0.44..0.62).contains(&v) { &CRIMSON } else { &WHITEWASH }, 0.84 - v * 0.42 - if (u * 7.0).fract().abs() < 0.03 { 0.14 } else { 0.0 }, x, y));
    p.poly_shade(&[(126.0, 92.0), (206.0, 92.0), (196.0, 114.0), (134.0, 114.0)], |x, y| ramp(&BLUE, 0.6 - (y - 92) as f32 * 0.01, x, y));
    for x in [140, 156, 172, 188] {
        p.rect(x, 97, 9, 7, lit(0xffe0a0, 180));
    }
    let k = 4;
    write(&mut p, 156 - font::width("MARROW") * k / 2, 30, "MARROW", BLUE[1], k);
    p.done()
}

// ---- somebody else's kitchen -------------------------------------------------------------

const ROUND: [(f32, f32); 8] = [(0.3, 0.06), (0.7, 0.06), (0.94, 0.35), (0.97, 0.62), (0.8, 0.91), (0.2, 0.91), (0.03, 0.62), (0.06, 0.35)];
const TERRA: Ramp = [0x5a2a1c, 0x8a4428, 0xb8643a, 0xd88c5a, 0xf0b88c];

pub fn kitchen() -> Map {
    let (g, by) = (2700.0, 3072.0);
    let gi = g as i32;
    let mut m = Map::new(v2(6144.0, by), g, v2(1510.0, 1716.0), scenery3::kitchen);
    (m.ambient, m.ambience, m.room, m.temp) = ([1.0, 0.95, 0.87], Sfx::Room, 0.24, 21.0);
    // The wall on the left is where the small ones live.
    let hole = (130.0, g - 134.0, 380.0, g);
    carve(&mut m, &[(0.0, 0.0, 440.0, g)], &[hole, (380.0, g - 96.0, 440.0, g)], Skin::Plaster);
    m.block(6060.0, 0.0, 6144.0, g, Skin::Plaster).block(0.0, g, 6144.0, by, Skin::Planks);
    m.set.paint_front((0, gi, 6144, gi + 46), |x, y| {
        // Tiles as large as a garage.
        let (u, v) = (x.rem_euclid(320), y - 2700);
        if u < 8 { ramp(&STONE, 0.5 - (v < 2) as u32 as f32 * -0.2, x, y) } else { ramp(if x.div_euclid(320) % 2 == 0 { &CRIMSON } else { &SAND }, 0.76 - v as f32 * 0.008 + if v < 3 { 0.24 } else if u < 12 { 0.1 } else { 0.0 } + (noise2(x as f32 * 0.02, v as f32 * 0.1, 2571) - 0.5) * 0.1, x, y) }
    });
    m.set.paint((440, gi - 150, 6060, gi), |x, y| {
        let v = y - 2550;
        ramp(&WHITEWASH, match v {
            0..=3 => 1.0,
            4..=16 => 0.86,
            17..=22 => 0.54,
            _ => 0.78 + (noise2(x as f32 * 0.006, v as f32 * 0.2, 2573) - 0.5) * 0.08,
        }, x, y)
    });
    room(&mut m, (hole.0, hole.1, hole.2, hole.3), WARM.map(|c| c * 0.9), WOOD[1], |x, y| paper(x, y, &TEAL, 2, 0.7));
    room(&mut m, (380.0, g - 96.0, 440.0, g), [0.6, 0.54, 0.46], 0, |x, y| rough(x, y, &TAN, 0.5));
    let s = &mut m.set;
    s.draw(182, gi, || bed(84, &CRIMSON)).draw(180, gi - 66, || cheese_picture()).draw(262, gi, || bookcase(50, 84, 3)).draw(318, gi, television).draw(360, gi, || pot_plant(4)).draw(240, gi - 96, || clock(true));
    hang(&mut m, 250.0, g - 134.0, 14, &CRIMSON, Steady);
    m.set.draw_front(442, gi, || mouse_door(110));

    table(&mut m, g);
    worktop(&mut m, g);
    fridge(&mut m, g);

    // Up on the wall: the time, a way up, and the cat.
    let s = &mut m.set;
    s.draw(2080, 1000, || big_clock(440)).draw(3500, 1006, || big_window(980, 700)).draw(3760, 1002, cat);
    m.toy(v2(3760.0, 685.0), (0.5, 0.5), Way::Still, Blink(5.0), cat_eyes).toy(v2(3846.0, 990.0), (0.2, 0.0), Way::Swing(0.16, 3.4), Steady, cat_tail);
    m.block(2980.0, 1000.0, 4020.0, 1034.0, Skin::Marble);
    thing(&mut m, 3150, 1000, (150, 130), Skin::Brick, &[(0.0, 0.0), (1.0, 0.0), (1.0, 0.2), (0.84, 1.0), (0.16, 1.0), (0.0, 0.2)], || flower_pot(150, 130));
    m.set.draw(3150, 880, || bush(280, 210, &GREEN, 5));
    for (y, n) in [(1230.0, 0), (820.0, 1)] {
        m.block(2430.0, y, 2950.0, y + 26.0, Skin::Planks);
        for x in [2500, 2880] {
            m.set.draw(x, y as i32 + 96, || bracket(70));
        }
        let yi = y as i32;
        if n == 0 {
            for (i, (w, h, words, r)) in [(96, 140, "SALT", &WHITEWASH), (96, 140, "CHILI", &CRIMSON), (96, 120, "MOSS", &GREEN), (96, 150, "DUST", &TAN)].into_iter().enumerate() {
                thing(&mut m, 2496 + i as i32 * 118, yi, (w, h), Skin::Marble, &SQUARE, move || spice(w, h, words, r));
            }
        } else {
            thing(&mut m, 2530, yi, (170, 236), Skin::Planks, &SQUARE, || cookbook(170, 236, &CRIMSON, &["SOUP", "FOR", "ALL"]));
            thing(&mut m, 2712, yi, (160, 212), Skin::Planks, &SQUARE, || cookbook(160, 212, &TEAL, &["PIE", "AND", "WHY"]));
            thing(&mut m, 2876, yi, (120, 250), Skin::Planks, &SQUARE, || cookbook(120, 250, &PLUM, &["RAW"]));
        }
    }

    // The floor is lava, except that it is only the floor.
    cat_bowl(&mut m, 1500.0, g);
    m.toy(v2(400.0, g), (0.5, 1.0), Way::Glide(v2(620.0, 0.0), 9.0), Steady, rat);
    for (i, x) in [900.0, 960.0, 1010.0, 2540.0, 2590.0, 2700.0, 5050.0].into_iter().enumerate() {
        m.prop(if i % 3 == 0 { "ball" } else { "smallcrate" }, x, g);
    }
    m.prop("springpad", 610.0, g).prop("mattress", 2600.0, g).prop("ladder", 480.0, g);
    m.air.push(Air { k: AirK::Motes, n: 0.2, wind: 6.0, c: 0xfff0c8, inside: true });
    m.cast = vec![("pumpkin", -50.0, 0.0, false), ("cuke", 34.0, 0.0, true)];
    m
}

fn table(m: &mut Map, g: f32) {
    let (gi, top) = (g as i32, 1800.0);
    let ti = top as i32;
    m.block(600.0, top, 2400.0, top + 54.0, Skin::Planks);
    for x in [690.0, 2220.0] {
        m.block(x, top + 54.0, x + 90.0, g, Skin::Planks);
    }
    m.set.paint_front((600, ti, 2400, ti + 54), |x, y| ramp(&WOOD, 0.8 - (y - 1800) as f32 * 0.008 + if y < 1804 { 0.2 } else { 0.0 } + (noise2(x as f32 * 0.006, y as f32 * 0.16, 2577) - 0.5) * 0.34, x, y));
    m.set.paint((600, ti + 54, 2400, ti + 190), |x, y| {
        // A cloth hangs down on the other side.
        let end = 1950 + ((x as f32 * 0.052).sin().abs() * 30.0) as i32;
        if y > end { 0 } else { ramp(match (x.div_euclid(30) + y.div_euclid(30)) % 2 { 0 => &CRIMSON, _ => &WHITEWASH }, 0.62 + (x as f32 * 0.03).sin() * 0.1 - if y > end - 4 { 0.2 } else { 0.0 }, x, y) }
    });
    for x in [690, 2220] {
        m.set.paint_front((x, ti + 54, x + 90, gi), move |a, y| ramp(&WOOD, 0.74 - (a - x) as f32 * 0.005 + (noise2(a as f32 * 0.12, y as f32 * 0.006, 2579) - 0.5) * 0.3 - if y < 1864 { 0.3 } else { 0.0 }, a, y));
    }
    // Breakfast.
    thing(m, 790, ti, (250, 370), Skin::Planks, &SQUARE, || cereal(250, 370));
    thing(m, 1010, ti, (130, 310), Skin::Plaster, &[(0.0, 0.2), (0.3, 0.05), (0.7, 0.05), (1.0, 0.2), (1.0, 1.0), (0.0, 1.0)], || carton(130, 310, &BLUE, "MILK"));
    // A mug, sawn in half, still full.
    let (x0, x1, y0) = (1160.0, 1370.0, top - 190.0);
    m.block(x0, y0, x0 + 14.0, top, Skin::Marble).block(x1 - 14.0, y0, x1, top, Skin::Marble).block(x0 + 14.0, top - 16.0, x1 - 14.0, top, Skin::Marble);
    m.set.draw(1300, ti, || mug(280, 190, &TEAL, "MONDAY")).shade((1174, ti - 190, 1356, ti - 16), |_, _| 0.62);
    m.pool(x0 + 14.0, x1 - 14.0, y0 + 46.0, top - 16.0, 1);
    m.live(Steam, v2(1265.0, y0 + 40.0), v2(16.0, -150.0), 12.0, 5.0, 0xfff4e8);
    thing(m, 1756, ti, (280, 200), Skin::Planks, &[(0.0, 1.0), (0.0, 0.38), (0.07, 0.18), (0.3, 0.06), (0.7, 0.06), (0.93, 0.18), (1.0, 0.38), (1.0, 1.0)], || loaf(280, 200));
    thing(m, 1990, ti, (170, 84), Skin::Cheese, &[(0.0, 0.13), (1.0, 0.13), (1.0, 1.0), (0.0, 1.0)], || butter(170, 84));
    thing(m, 2146, ti, (76, 100), Skin::Plaster, &ROUND, || egg(76, 100, &SAND, true));
    thing(m, 2290, ti, (170, 390), Skin::Plaster, &[(0.145, 0.55), (0.85, 0.55), (0.85, 1.0), (0.145, 1.0)], || utensils(170, 390));
    m.prop("chair", 1448.0, top).prop("table", 1560.0, top).prop("popcorn", 1100.0, top).prop("popcorn", 1118.0, top).prop("popcorn", 1130.0, top).prop("popcorn", 940.0, top - 0.0);
    // Something to sit on, for others.
    let seat = Skin::Planks;
    m.block(2470.0, 2220.0, 2820.0, 2262.0, seat).block(2486.0, 2262.0, 2526.0, g, seat).block(2766.0, 2262.0, 2806.0, g, seat).block(2766.0, 1480.0, 2806.0, 2220.0, seat);
    for a in [(2470, 2220, 2820, 2262), (2486, 2262, 2526, gi), (2766, 2262, 2806, gi), (2766, 1480, 2806, 2220)] {
        let lying = a.2 - a.0 > a.3 - a.1;
        m.set.paint_front(a, move |x, y| ramp(&BROWN, 0.86 - if lying { (y - a.1) as f32 * 0.01 } else { (x - a.0) as f32 * 0.012 } + if lying { noise2(x as f32 * 0.01, y as f32 * 0.14, 2583) } else { noise2(x as f32 * 0.14, y as f32 * 0.01, 2587) } * 0.24 - 0.12, x, y));
    }
    m.set.draw(1500, 1330, || pendant(520));
    m.lamp(1500.0, 1360.0, 700.0, [0.34, 0.28, 0.16], Steady);
}

/// Sink, stove, and everything that is kept below.
fn worktop(m: &mut Map, g: f32) {
    let (gi, top) = (g as i32, 1600.0);
    let ti = top as i32;
    let (sink, cup, oven) = ((3260.0, top, 3700.0, 1850.0), (3050.0, 1960.0, 3800.0, g - 110.0), (4250.0, 1790.0, 4850.0, 2310.0));
    carve(m, &[(2980.0, top, 5000.0, g)], &[sink, cup, oven, (2980.0, 2300.0, 3050.0, g - 110.0)], Skin::Planks);
    m.block(2980.0, top - 24.0, 3260.0, top, Skin::Marble).block(3700.0, top - 24.0, 5000.0, top, Skin::Marble);
    // Doors and drawers, painted by somebody who liked mint.
    let holes = [area(sink), area(cup), area(oven), (2980, 2300, 3050, gi - 110)];
    m.set.paint_front((2980, ti, 5000, gi), move |x, y| {
        if holes.iter().any(|h| x >= h.0 && x < h.2 && y >= h.1 && y < h.3) {
            return 0;
        }
        // The rim of whatever is cut open.
        if holes.iter().any(|h| x >= h.0 - 10 && x < h.2 + 10 && y >= h.1 - 10 && y < h.3 + 10) {
            return ramp(&STEEL, 0.62 + (x + y) as f32 % 7.0 * 0.01, x, y);
        }
        if y > gi - 80 {
            return ramp(&IRON, 0.3, x, y);
        }
        let range = (4200..4900).contains(&x);
        // Black below the oven, so that its glow does not blind anybody.
        if (4240..4860).contains(&x) && (2320..2590).contains(&y) {
            let e = (x - 4240).min(4859 - x).min(y - 2320).min(2589 - y);
            return ramp(&IRON, if e < 3 { 0.7 } else if (2400..2412).contains(&y) && (4400..4700).contains(&x) { 0.9 } else { 0.24 + (y - 2320) as f32 * 0.0004 }, x, y);
        }
        let (l, w) = if range { (4200, 700) } else if x < 4200 { (2980 + (x - 2980) / 406 * 406, 406) } else { (4900, 100) };
        let (t, h) = if range { if y < 1750 { (1600, 150) } else { (1750, 870) } } else if y < 1900 { (1600, 300) } else { (1900, 720) };
        let (u, v) = ((x - l).min(l + w - 1 - x), (y - t).min(t + h - 1 - y));
        let e = u.min(v);
        let r = if range { &SHIP } else { &MINT };
        let up = y - t < h / 2;
        let k = match e {
            0..=2 => 0.2,
            3..=8 => if up { 0.96 } else { 0.6 },
            34..=39 if !range => if up { 0.5 } else { 0.92 },
            _ => 0.78,
        };
        ramp(r, k + (noise2(x as f32 * 0.01, y as f32 * 0.012, 2589) - 0.5) * 0.06, x, y)
    });
    let s = &mut m.set;
    for (x, y) in [(3183, 1780), (3995, 1780), (4090, 2010)] {
        s.draw_front(x, y, || knob(34));
    }
    for (i, x) in [4300, 4420, 4550, 4680, 4800].into_iter().enumerate() {
        s.draw_front(x, 1716, move || if i == 2 { screen(110, 44, 3, 0xff9a40, 4) } else { dial(56, i as i32) });
    }
    // The sink. A few ducks live here.
    m.set.paint(area(sink), |x, y| ramp(&STEEL, 0.62 - (y - 1600) as f32 * 0.0012 + if (x + y / 3).rem_euclid(70) < 6 { 0.1 } else { 0.0 }, x, y));
    m.pool(3260.0, 3700.0, 1668.0, 1850.0, 0);
    m.set.draw(3420, 1602, faucet);
    m.live(Fall, v2(3481.0, 1452.0), v2(0.0, 216.0), 16.0, 1.0, 0xc8ecf8);
    m.prop("duck", 3330.0, 1670.0).prop("duck", 3570.0, 1670.0).prop("boat", 3400.0, 1680.0);
    // Below it: pipes, a bucket for the drip, and tenants.
    room(m, cup, [0.56, 0.52, 0.5], 0, |x, y| boards(x, y, &TAN, 0.44, false));
    room(m, (2980.0, 2300.0, 3050.0, g - 110.0), [0.56, 0.52, 0.5], 0, |x, y| boards(x, y, &TAN, 0.36, false));
    m.block(3050.0, 2270.0, 3430.0, 2286.0, Skin::Planks);
    let s = &mut m.set;
    s.draw(3560, 2200, drain).draw(3130, 2270, || bottle(80, 190, &CRIMSON, "GLUE")).draw(3240, 2270, || bottle(90, 220, &TEAL, "SOAP")).draw(3360, 2270, || bottle(80, 170, &ORANGE, "OUCH")).draw(3150, gi - 110, || bed(84, &GREEN)).draw(3260, gi - 110, || wardrobe()).draw(3350, gi - 110, || lab_table(90, 4)).draw(3720, gi - 110, || cobweb(3)).draw(3760, 2060, || cobweb(1));
    m.live(Drip, v2(3560.0, 2200.0), v2(0.0, 390.0), 3.0, 1.7, 0x9ad4e8);
    m.prop("bathtub", 3560.0, g - 110.0).prop("chair", 3420.0, g - 110.0).prop("lantern", 3350.0, g - 146.0);
    m.lamp(3350.0, g - 170.0, 240.0, WARM, Flicker);
    // The stove is on.
    room(m, oven, [0.9, 0.56, 0.34], 0, |x, y| plates(x, y, &IRON, 0.5));
    m.block(4250.0, 2070.0, 4850.0, 2080.0, Skin::Plate);
    thing(m, 4550, 2070, (330, 190), Skin::Planks, &[(0.0, 1.0), (0.0, 0.38), (0.07, 0.18), (0.3, 0.06), (0.7, 0.06), (0.93, 0.18), (1.0, 0.38), (1.0, 1.0)], || loaf(330, 190));
    for x in [4330.0, 4440.0, 4550.0, 4660.0, 4770.0] {
        m.live(Flame, v2(x, 2308.0), v2(0.0, -40.0), 16.0, 0.7, lit(0xff8a30, 240));
    }
    m.lamp(4550.0, 2180.0, 280.0, [0.34, 0.17, 0.06], Flicker).lamp(4550.0, 1850.0, 260.0, [0.5, 0.3, 0.14], Steady);
    // Soup, nearly done.
    let (x0, x1, y0) = (4270.0, 4620.0, top - 290.0);
    m.set.draw(4445, ti - 24, || soup_pot(350, 266, &CRIMSON)).shade((4286, ti - 290, 4604, ti - 40), |_, _| 0.6);
    m.block(x0, y0, x0 + 16.0, top - 24.0, Skin::Plate).block(x1 - 16.0, y0, x1, top - 24.0, Skin::Plate).block(x0 + 16.0, top - 40.0, x1 - 16.0, top - 24.0, Skin::Plate);
    m.set.paint_front((4270, ti - 290, 4620, ti - 24), move |x, y| if x < 4286 || x >= 4604 || y >= 1560 { ramp(&CRIMSON, 0.8 - if y >= 1560 { 0.24 } else { 0.0 } + if x == 4270 || x == 4604 || y == 1310 { 0.2 } else { 0.0 }, x, y) } else { 0 });
    m.pool(x0 + 16.0, x1 - 16.0, y0 + 60.0, top - 40.0, 2);
    for (x, e) in [(4340.0, 5.0), (4445.0, 6.1), (4550.0, 4.4)] {
        m.live(Steam, v2(x, y0 + 50.0), v2(20.0, -230.0), 20.0, e, 0xfff4e8).live(Bubbles, v2(x + 20.0, top - 50.0), v2(0.0, -150.0), 6.0, e * 0.4, 0xffc880);
    }
    thing(m, 4760, ti - 24, (210, 230), Skin::Plate, &[(0.37, 0.36), (0.71, 0.36), (0.87, 0.66), (0.915, 0.87), (0.9, 1.0), (0.18, 1.0), (0.165, 0.87), (0.21, 0.66)], || kettle(210, 230, &TEAL));
    m.live(Steam, v2(4664.0, 1420.0), v2(-60.0, -110.0), 9.0, 2.6, 0xffffff);
    // Things that are waiting for their turn.
    thing(m, 3112, ti - 24, (230, 170), Skin::Plate, &[(0.0, 0.1), (0.04, 0.0), (0.96, 0.0), (1.0, 0.1), (1.0, 0.953), (0.0, 0.953)], || toaster(230, 170, &CRIMSON));
    m.block(3740.0, top - 44.0, 4200.0, top - 24.0, Skin::Planks);
    thing(m, 3850, ti - 44, (150, 130), Skin::Cheese, &[(0.0, 1.0), (0.0, 0.62), (1.0, 0.0), (1.0, 1.0)], || wedge(150, 130));
    thing(m, 4070, ti - 44, (250, 26), Skin::Plate, &[(0.02, 1.0), (0.0, 0.9), (0.1, 0.4), (0.24, 0.1), (0.6, 0.0), (0.6, 1.0)], || knife(250, 26));
    m.prop("hay", 3970.0, top - 44.0);
    // A hood for the smells, and two pans on hooks.
    m.poly(&[(4470.0, 0.0), (4690.0, 0.0), (4690.0, 640.0), (4470.0, 640.0)], Skin::Plate).poly(&[(4470.0, 640.0), (4690.0, 640.0), (4900.0, 850.0), (4260.0, 850.0)], Skin::Plate).block(4260.0, 850.0, 4900.0, 900.0, Skin::Plate);
    m.set.paint_front((4260, 0, 4900, 900), |x, y| {
        let half = if y < 640 { 110 } else if y < 850 { 110 + (y - 640) } else { 320 };
        let u = x - 4580;
        if u.abs() >= half { 0 } else if y == 850 || y >= 896 { STEEL[1] } else { ramp(&STEEL, 0.86 - ((u as f32 / half as f32) + 0.3).powi(2) * 0.4 + if y > 850 { 0.06 } else { 0.0 }, x, y) }
    });
    m.lamp(4440.0, 930.0, 340.0, WARM, Steady).lamp(4720.0, 930.0, 340.0, WARM, Steady);
    m.set.paint((4020, 1120, 4250, 1130), |x, y| ramp(&BRASS, 0.9 - (y - 1120) as f32 * 0.07, x, y)).draw(4080, 1360, || pan(110, 236, &IRON)).draw(4190, 1330, || pan(100, 206, &BRASS));
}

/// The door is open. That is why the light is on.
fn fridge(m: &mut Map, g: f32) {
    let gi = g as i32;
    let (x0, x1, top) = (5180.0, 5960.0, 560.0);
    let hull = Skin::Panel;
    m.block(x0, top, x1, top + 50.0, hull).block(x1 - 50.0, top + 50.0, x1, g - 60.0, hull).block(x0, g - 110.0, x1 - 50.0, g - 60.0, hull);
    for x in [5220.0, 5880.0] {
        m.block(x, g - 60.0, x + 40.0, g, Skin::Plate);
    }
    room(m, (x0, top + 50.0, x1 - 50.0, g - 110.0), [0.84, 0.98, 1.08], 0, |x, y| ramp(&ENAMEL, 0.86 - (y - 610) as f32 * 0.00005 - if (y - 610).rem_euclid(330) < 8 { 0.1 } else { 0.0 } + (noise2(x as f32 * 0.008, y as f32 * 0.01, 2593) - 0.5) * 0.06, x, y));
    // The door, seen from the side that has butter in it.
    m.set.paint((5090, 560, 5180, gi - 60), |x, y| {
        let u = x - 5090;
        let shelf = (y - 560).rem_euclid(420);
        if u < 34 { ramp(&SHIP, 0.9 - u as f32 * 0.012, x, y) } else if (330..348).contains(&shelf) { ramp(&ENAMEL, 0.94, x, y) } else if (290..330).contains(&shelf) && (u - 34) % 12 < 2 { STEEL[3] } else { 0 }
    });
    let ys = [930.0, 1330.0, 1730.0, 2130.0];
    for y in ys {
        m.block(x0, y, x1 - 50.0, y + 14.0, hull);
    }
    // Frost, and something that has been in there for a while.
    m.block(5240.0, 800.0, 5560.0, 930.0, Skin::Ice).poly(&[(5560.0, 930.0), (5560.0, 830.0), (5640.0, 860.0), (5690.0, 930.0)], Skin::Ice);
    m.set.draw(5540, 700, || icicles(700, 90, 5)).draw_front(5400, 922, frozen);
    m.block(5780.0, 818.0, 5900.0, 930.0, Skin::Cheese);
    m.set.draw_front(5840, 930, || carton(120, 112, &MINT, "PEAS"));
    // Cheese, drinks, eggs, and a cake that somebody hides from the others.
    m.poly(&[(5230.0, 1330.0), (5230.0, 1210.0), (5600.0, 1090.0), (5600.0, 1330.0)], Skin::Cheese);
    thing(m, 5700, 1330, (130, 300), Skin::Plaster, &[(0.0, 0.2), (0.3, 0.05), (0.7, 0.05), (1.0, 0.2), (1.0, 1.0), (0.0, 1.0)], || carton(130, 300, &ORANGE, "JUICE"));
    m.poly(&[(5813.0, 1000.0), (5847.0, 1000.0), (5847.0, 1100.0), (5813.0, 1100.0)], Skin::Plate).poly(&[(5812.0, 1094.0), (5848.0, 1094.0), (5866.0, 1112.0), (5880.0, 1140.0), (5880.0, 1330.0), (5780.0, 1330.0), (5780.0, 1140.0), (5794.0, 1112.0)], Skin::Plate);
    m.set.draw_front(5830, 1330, || wine(100, 330));
    for i in 0..6 {
        thing(m, 5262 + i * 84, 1730, (74, 98), Skin::Plaster, &ROUND, move || egg(74, 98, if i % 3 == 1 { &SAND } else { &WHITEWASH }, i == 4));
    }
    thing(m, 5830, 1730, (130, 190), Skin::Marble, &SQUARE, || spice(130, 190, "JAM", &CRIMSON));
    let cake = v2(5400.0, 2130.0);
    m.block(cake.x - 150.0, cake.y - 150.0, cake.x + 150.0, cake.y - 10.0, Skin::Plaster).block(cake.x - 190.0, cake.y - 10.0, cake.x + 190.0, cake.y, Skin::Marble);
    m.set.draw_front(cake.x as i32, cake.y as i32 - 10, || cream_cake(300, 210));
    thing(m, 5760, 2130, (190, 220), Skin::Marble, &SQUARE, || spice(190, 220, "PICKLE", &GREEN));
    // The drawer for vegetables. People don't talk about it.
    m.set.paint((5180, 2330, 5910, 2590), |x, y| if y < 2340 || (x - 5180).rem_euclid(243) < 6 { ramp(&ENAMEL, 0.98, x, y) } else { mix(0x9ac8c4, 0xd8f0ec, noise2(x as f32 * 0.02, y as f32 * 0.02, 2597)) });
    m.set.draw(5540, 2520, || sign("NO COMMENT", &MINT, INK, 4));
    m.lamp(5540.0, 640.0, 620.0, [0.3, 0.36, 0.4], Steady).lamp(5540.0, 2000.0, 520.0, [0.12, 0.16, 0.18], Steady);
    for (x, y) in [(5300.0, 700.0), (5700.0, 1100.0), (5400.0, 1900.0), (5240.0, 2560.0)] {
        m.live(Steam, v2(x, y), v2(-90.0, 90.0), 14.0, 9.0, 0xe8f8ff);
    }
    m.prop("sandbag", 5300.0, g - 110.0).prop("ball", 5480.0, g - 110.0).prop("bowling", 5560.0, g - 110.0).prop("ball", 5640.0, g - 110.0).prop("fridge", 5840.0, g - 110.0);
}

/// Belongs to the one on the window sill.
fn cat_bowl(m: &mut Map, x: f32, g: f32) {
    let s = Skin::Marble;
    m.poly(&[(x - 240.0, g), (x - 200.0, g - 128.0), (x - 180.0, g - 128.0), (x - 176.0, g)], s).poly(&[(x + 240.0, g), (x + 200.0, g - 128.0), (x + 180.0, g - 128.0), (x + 176.0, g)], s).block(x - 176.0, g - 56.0, x + 176.0, g, s);
    let (xi, gi) = (x as i32, g as i32);
    m.set.paint((xi - 182, gi - 128, xi + 182, gi - 56), move |a, y| ramp(&BLUE, 0.5 - (a - xi) as f32 * 0.0006, a, y));
    m.set.draw_front(xi, gi, || {
        let mut p = pix(480, 128);
        p.poly_shade(&[(0.0, 128.0), (40.0, 0.0), (60.0, 0.0), (63.0, 72.0), (417.0, 72.0), (420.0, 0.0), (440.0, 0.0), (480.0, 128.0)], |x, y| ramp(&BLUE, 0.8 - (x as f32 / 480.0 - 0.3).powi(2) * 0.8 + if y < 3 { 0.2 } else { 0.0 }, x, y));
        write(&mut p, 240 - font::width("CAT") * 3, 80, "CAT", WHITE, 6);
        p.done()
    });
    m.pool(x - 182.0, x + 182.0, g - 106.0, g - 56.0, 1);
}

pub fn cat() -> Sprite {
    const FUR: Ramp = [0x0c0a14, 0x1a1626, 0x2a243a, 0x40384e, 0x6a5e78];
    let mut p = Pix::new(320, 440, Mat::Cloth);
    let fur = |u: f32, v: f32, (x, y): (i32, i32), k: f32| ramp(&FUR, k - (u + 0.4).powi(2) * 0.24 - v * 0.2 + (hash2(x / 2, y / 6, 2601) - 0.5) * 0.18, x, y);
    p.shade_disc(160.0, 318.0, 126.0, 124.0, |u, v, q| fur(u, v, q, 0.5)).shade_disc(160.0, 230.0, 84.0, 90.0, |u, v, q| fur(u, v, q, 0.56));
    for x in [122.0, 198.0] {
        p.shade_disc(x, 370.0, 28.0, 74.0, |u, v, q| fur(u, v, q, 0.64)).shade_disc(x, 424.0, 36.0, 16.0, |u, v, q| fur(u, v, q, 0.76));
        p.rect(x as i32 - 10, 426, 2, 12, FUR[0]).rect(x as i32 + 10, 426, 2, 12, FUR[0]);
    }
    for s in [-1.0f32, 1.0] {
        let e = |a: f32| 160.0 + s * a;
        p.poly_shade(&[(e(100.0), 96.0), (e(92.0), 0.0), (e(26.0), 44.0)], |x, y| ramp(&FUR, 0.6, x, y)).poly_shade(&[(e(86.0), 70.0), (e(84.0), 24.0), (e(48.0), 48.0)], |x, y| ramp(&PLUM, 0.6, x, y));
    }
    p.shade_disc(160.0, 122.0, 108.0, 84.0, |u, v, q| fur(u, v, q, 0.64));
    // Eyes that are closed. When they are open, something else is painted over them.
    for x in [116, 204] {
        for i in -22..=22i32 {
            p.rect(x + i, 120 + 8 - i * i / 60, 1, 3, FUR[0]);
        }
    }
    p.shade_disc(144.0, 164.0, 24.0, 18.0, |u, v, q| fur(u, v, q, 0.86)).shade_disc(176.0, 164.0, 24.0, 18.0, |u, v, q| fur(u, v, q, 0.86)).poly(&[(150.0, 146.0), (170.0, 146.0), (160.0, 156.0)], 0xe08a94);
    for (i, dy) in [-10, 2, 14].into_iter().enumerate() {
        let y = 160 + i as i32 * 5;
        p.line(122, y, 40, y + dy, 0xb8b0c0).line(198, y, 280, y + dy, 0xb8b0c0);
    }
    p.rect(100, 196, 120, 12, CRIMSON[2]).rect(100, 196, 120, 2, CRIMSON[4]).ball(160.0, 214.0, 12.0, 12.0, &BRASS).rect(156, 216, 9, 2, INK);
    p.done()
}

fn cat_eyes() -> Sprite {
    let mut p = pix(134, 46);
    for x in [23.0, 111.0] {
        p.shade_disc(x, 23.0, 23.0, 21.0, |u, v, (a, b)| if u.span(v) > 0.9 { INK } else if (u * 3.4).span(v * 1.1) < 1.0 { 0x0a0a10 } else { lit(ramp(&[0x5a7a18, 0x90b428, 0xc4dc40, 0xe8f470, 0xfaffc0], 0.7 - v * 0.3, a, b), 150) }).disc(x - 8.0, 15.0, 3.5, 3.5, lit(0xffffff, 200));
    }
    p.done()
}

fn cat_tail() -> Sprite {
    let mut p = Pix::new(70, 250, Mat::Cloth);
    for i in 0..240 {
        let t = i as f32 / 240.0;
        let x = 20.0 + (t * 3.4).sin() * 22.0;
        let r = 14.0 - t * 3.0;
        for q in -(r as i32)..=r as i32 {
            p.dot((x + q as f32) as i32, i, ramp(&[0x0c0a14, 0x1a1626, 0x2a243a, 0x40384e, 0x6a5e78], 0.6 - q as f32 / r * 0.24 + (hash2(q, i / 5, 2603) - 0.5) * 0.18, q, i));
        }
    }
    p.done()
}

/// A garden for people who need no ladder to look into it.
fn big_window(w: i32, h: i32) -> Sprite {
    let mut p = pix(w, h);
    let sky: Ramp = [0x4a8cc8, 0x74b0dc, 0xa0d0ea, 0xcce8f2, 0xf4fbf8];
    for y in 0..h {
        for x in 0..w {
            let hill = h as f32 * 0.72 + (x as f32 * 0.008).sin() * 30.0 + (x as f32 * 0.021 + 1.0).sin() * 12.0;
            let near = h as f32 * 0.88 + (x as f32 * 0.013 + 2.0).sin() * 14.0;
            let cloud = noise2(x as f32 * 0.011, y as f32 * 0.026, 2607) * 0.7 + noise2(x as f32 * 0.03, y as f32 * 0.06, 2609) * 0.3;
            p.dot(x, y, if y as f32 > near { ramp(&GREEN, 0.7 + (hash2(x / 3, y / 5, 2611) - 0.5) * 0.3, x, y) } else if y as f32 > hill { ramp(&[0x4a8a6a, 0x66a47a, 0x86bc8a, 0xa8d09a, 0xcce4b0], 0.6 + (noise2(x as f32 * 0.05, y as f32 * 0.08, 2613) - 0.5) * 0.3, x, y) } else if cloud > 0.6 { ramp(&WHITEWASH, 0.8 + (cloud - 0.6) * 1.4, x, y) } else { ramp(&sky, 0.3 + y as f32 / h as f32 * 0.7, x, y) });
        }
    }
    let bar = |p: &mut Pix, a: i32, b: i32, c: i32, d: i32| {
        p.grad(a, b, c, d, &WHITEWASH, 1.0, 0.66, c < d).rect(a, b, c, 2, WHITE).rect(a, b + d - 2, c, 2, WHITEWASH[0]).rect(a, b, 2, d, WHITE).rect(a + c - 2, b, 2, d, WHITEWASH[0]);
    };
    bar(&mut p, w / 2 - 14, 30, 28, h - 60);
    bar(&mut p, 30, h * 2 / 5, w - 60, 22);
    bar(&mut p, 0, 0, w, 36);
    bar(&mut p, 0, h - 36, w, 36);
    bar(&mut p, 0, 0, 36, h);
    bar(&mut p, w - 36, 0, 36, h);
    p.done()
}

/// Hangs from a ceiling that is too far away to see.
fn pendant(w: i32) -> Sprite {
    let drop = 1330 - w * 2 / 5;
    let mut p = pix(w, 1330);
    p.rect(w / 2 - 4, 0, 8, drop, RUBBER[1]).rect(w / 2 - 4, 0, 2, drop, RUBBER[3]);
    let c = w as f32 * 0.5;
    for y in drop..1310 {
        let t = (y - drop) as f32 / (1310 - drop) as f32;
        let half = c * (0.14 + 0.86 * (t * PI * 0.5).sin().powf(1.2));
        for x in (c - half) as i32..(c + half) as i32 {
            let u = (x as f32 + 0.5 - c) / half;
            p.dot(x, y, ramp(&GREEN, if t > 0.95 { 0.98 } else { 0.72 - (u + 0.4).powi(2) * 0.4 + if (u + 0.5).abs() < 0.05 { 0.2 } else { 0.0 } }, x, y));
        }
    }
    p.disc(c, 1312.0, c * 0.3, 17.0, lit(0xfff0b8, 255));
    p.done()
}

fn faucet() -> Sprite {
    let mut p = pix(200, 270);
    p.shade_disc(96.0, 78.0, 76.0, 76.0, |u, v, (x, y)| {
        let far = u.span(v);
        if v > 0.0 || far < 0.64 { 0 } else { ramp(&STEEL, 0.96 - (far - 0.74).abs() * 2.6, x, y) }
    });
    p.tube(20, 76, 28, 194, &STEEL, false).tube(145, 76, 26, 40, &STEEL, false).rect(143, 112, 30, 9, STEEL[2]).grad(4, 236, 60, 34, &STEEL, 0.9, 0.4, false);
    p.tube(48, 170, 40, 10, &STEEL, true).ball(92.0, 175.0, 14.0, 14.0, &CRIMSON);
    p.done()
}

/// Goes down, around a corner, and drips.
fn drain() -> Sprite {
    let mut p = pix(200, 260);
    p.tube(80, 0, 40, 130, &STEEL, false).rect(74, 40, 52, 16, STEEL[2]).rect(74, 40, 52, 3, STEEL[4]);
    p.shade_disc(100.0, 170.0, 58.0, 70.0, |u, v, (x, y)| if u.span(v) < 0.36 { 0 } else { ramp(&STEEL, 0.8 - (u.span(v) - 0.6).abs() * 1.2 - v * 0.14, x, y) }).tube(150, 150, 50, 36, &STEEL, true).rect(120, 206, 20, 16, BRASS[2]);
    p.done()
}

/// With a trigger. Nobody has read the back.
fn bottle(w: i32, h: i32, r: &Ramp, words: &str) -> Sprite {
    let mut p = Pix::new(w, h, Mat::Rubber);
    let neck = h / 4;
    p.grad(w * 2 / 5, neck / 2, w / 5, neck, &WHITEWASH, 0.9, 0.5, true).grad(w / 5, 0, w * 3 / 5, neck / 2 + 4, r, 0.8, 0.4, true);
    for y in neck..h {
        let t = (y - neck) as f32 / (h - neck) as f32;
        let half = w as f32 * 0.5 * (0.44 + 0.56 * (t * 5.0).min(1.0).sqrt());
        for x in (w as f32 * 0.5 - half) as i32..(w as f32 * 0.5 + half) as i32 {
            let u = (x as f32 - w as f32 * 0.5) / half;
            p.dot(x, y, ramp(if (0.3..0.76).contains(&t) { &PAPER } else { r }, 0.8 - (u + 0.3).powi(2) * 0.5, x, y));
        }
    }
    let k = (w * 7 / 10 / font::width(words).max(1)).max(1);
    write(&mut p, (w - font::width(words) * k) / 2, neck + (h - neck) / 2 - 4 * k, words, r[1], k);
    p.done()
}

fn knob(d: i32) -> Sprite {
    let mut p = pix(d, d);
    let c = d as f32 * 0.5;
    p.ball(c, c, c, c, &BRASS).disc(c * 0.7, c * 0.62, c * 0.2, c * 0.16, BRASS[4]);
    p.done()
}

/// How hot it is going to be.
fn dial(d: i32, k: i32) -> Sprite {
    let mut p = pix(d, d);
    let c = d as f32 * 0.5;
    p.ball(c, c, c, c, &RUBBER).ball(c, c, c * 0.72, c * 0.72, &STEEL);
    let q = v2(c, c) + V2::from_ang(k as f32 * 1.3 - 2.0) * (c * 0.62);
    for i in -1..=1 {
        p.line(c as i32 + i, c as i32, q.x as i32 + i, q.y as i32, CRIMSON[2]);
    }
    p.done()
}

pub fn flower_pot(w: i32, h: i32) -> Sprite {
    let mut p = Pix::new(w, h, Mat::Stone);
    for y in 0..h {
        let t = y as f32 / h as f32;
        let half = w as f32 * if t < 0.2 { 0.5 } else { 0.46 - (t - 0.2) * 0.14 };
        for x in (w as f32 * 0.5 - half) as i32..(w as f32 * 0.5 + half) as i32 {
            let u = (x as f32 - w as f32 * 0.5) / half;
            p.dot(x, y, ramp(&TERRA, 0.8 - (u + 0.36).powi(2) * 0.42 - if (0.2..0.25).contains(&t) { 0.3 } else { 0.0 } + (noise2(x as f32 * 0.06, y as f32 * 0.1, 2617) - 0.5) * 0.12, x, y));
        }
    }
    p.done()
}

fn bracket(d: i32) -> Sprite {
    let mut p = pix(d, d);
    p.rect(0, 0, d, 7, IRON[2]).rect(0, 0, d, 1, IRON[4]).rect(0, 0, 7, d, IRON[2]);
    for i in 0..6 {
        p.line(6, d - 14 + i, d - 14 + i, 6, IRON[if i < 2 { 3 } else { 1 }]);
    }
    p.done()
}

/// The best picture in the house.
fn cheese_picture() -> Sprite {
    let mut p = pix(52, 34);
    p.grad(0, 0, 52, 34, &BRASS, 0.9, 0.5, false).rect(3, 3, 46, 28, 0x7ab0c8).poly_shade(&[(8.0, 27.0), (8.0, 19.0), (42.0, 9.0), (44.0, 27.0)], |x, y| ramp(&CHEESE, 0.7, x, y)).disc(18.0, 22.0, 3.0, 2.4, CHEESE[0]).disc(31.0, 18.0, 2.6, 2.6, CHEESE[0]).disc(35.0, 24.0, 2.0, 1.6, CHEESE[0]);
    p.done()
}

/// The way in, seen from the side: a frame that somebody small has made.
fn mouse_door(h: i32) -> Sprite {
    let mut p = Pix::new(16, h, Mat::Wood);
    p.grad(2, 0, 12, 14, &WOOD, 0.8, 0.5, false).rect(0, 0, 16, 3, WOOD[4]);
    p.done()
}

/// Cheese has two sides: this one, and the one with the holes.
fn wedge(w: i32, h: i32) -> Sprite {
    let mut p = Pix::new(w, h, Mat::Cloth);
    for y in 0..h {
        for x in 0..w {
            let top = h as f32 * 0.62 * (1.0 - x as f32 / w as f32);
            let v = y as f32 - top;
            if v < 0.0 {
                continue;
            }
            let (cx, cy) = (x / 34, y / 30);
            let q = v2(x as f32 - (cx as f32 + 0.3 + 0.4 * hash2(cx, cy, 2621)) * 34.0, y as f32 - (cy as f32 + 0.3 + 0.4 * hash2(cx, cy, 2623)) * 30.0);
            let r = 4.0 + 8.0 * hash2(cx, cy, 2627);
            let hole = q.len() < r && v > 8.0;
            p.dot(x, y, if v < 5.0 { CHEESE[4] } else if hole { ramp(&CHEESE, 0.1 + (q.y / r + 1.0) * 0.2, x, y) } else { ramp(&CHEESE, 0.74 - v / h as f32 * 0.2, x, y) });
        }
    }
    p.done()
}

pub fn cream_cake(w: i32, h: i32) -> Sprite {
    let mut p = Pix::new(w, h, Mat::Cloth);
    let body = h * 2 / 3;
    for y in h - body..h {
        for x in 0..w {
            let v = y - (h - body);
            let drip = 22 + ((x as f32 * 0.09).sin() * 12.0 + (x as f32 * 0.23).sin() * 7.0) as i32;
            let u = (x as f32 / w as f32 - 0.3).powi(2) * 0.5;
            p.dot(x, y, if v < drip { ramp(&ROSE, 0.96 - u - if v > drip - 3 { 0.2 } else { 0.0 }, x, y) } else if (v / 24) % 2 == 1 { ramp(&CRUST, 0.62 - u + (hash2(x / 3, y / 3, 2631) - 0.5) * 0.2, x, y) } else { ramp(&PAPER, 0.94 - u, x, y) });
        }
    }
    for i in 0..7 {
        let x = 24.0 + i as f32 * (w as f32 - 48.0) / 6.0;
        p.shade_disc(x, (h - body) as f32 - 6.0, 19.0, 15.0, |u, v, (a, b)| ramp(&PAPER, 0.92 - v * 0.2 - u * 0.1, a, b)).ball(x, (h - body) as f32 - 24.0, 9.0, 9.0, &CRIMSON);
    }
    p.tube(w / 2 - 4, 6, 8, h - body - 16, &BLUE, false).shade_disc(w as f32 * 0.5, 4.0, 5.0, 8.0, |_, v, _| lit(if v > 0.0 { 0xff9a30 } else { 0xffe890 }, 255));
    p.done()
}

/// Whoever that is, they went in for a snack.
fn frozen() -> Sprite {
    let mut p = pix(92, 96);
    p.shade_disc(46.0, 50.0, 38.0, 34.0, |u, v, (x, y)| lit(mix(ramp(&ORANGE, 0.66 - v * 0.24 - (u * 7.0).cos().abs() * 0.12, x, y), 0xa8dcf4, 0.62), 20)).rect(42, 8, 8, 14, mix(GREEN[2], 0xa8dcf4, 0.6));
    for x in [30.0, 58.0] {
        p.disc(x, 46.0, 6.0, 7.0, mix(INK, 0x5a90b0, 0.6)).disc(x - 2.0, 43.0, 2.0, 2.0, 0xe8f8ff);
    }
    p.shade_disc(45.0, 66.0, 10.0, 7.0, |_, _, _| mix(INK, 0x5a90b0, 0.6));
    p.done()
}
