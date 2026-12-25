//! More things from the shed: liquids, seeds, and everything that came with version 0.3.

use super::props::*;
use crate::game::liquid::{lava_color, Liquid};
use crate::gfx::pix::pal::*;
use crate::gfx::pix::*;
use crate::math::*;

/// Picture of a liquid for the stall: a fat drop of it.
pub fn drop_of(l: &Liquid) -> Sprite {
    let (w, h) = (15, 20);
    let mut p = Pix::new(w, h, Mat::Glass);
    let base = if l.key == "lava" { lava_color(1000.0) & 0xff_ffff } else { l.color };
    let glow = (l.glow * 220.0) as u32;
    for y in 0..h {
        for x in 0..w {
            let (fx, fy) = (x as f32 + 0.5 - w as f32 * 0.5, y as f32 + 0.5);
            // A ball at the bottom, drawn out to a point at the top.
            let (cy, r) = (12.6, 7.0);
            let d = if fy > cy - 3.0 { fx.span(fy - cy) - r } else { fx.abs() - (fy / (cy - 3.0)).powf(1.35) * 6.3 };
            if d > 0.0 {
                continue;
            }
            let t = 0.62 - (fx * 0.05 + (fy - cy) * 0.055) + if d > -1.2 { -0.26 } else { 0.0 };
            let t = t + (bayer(x, y) - 0.5) * 0.12;
            let c = if t > 0.5 { mix(base, 0xffffff, ((t - 0.5) * 0.9).min(0.6)) } else { mix(dim(base, 0.5), base, (t * 2.0).max(0.0)) };
            p.dot(x, y, if glow > 0 { lit(c, glow) } else { c });
        }
    }
    // A glint, and one more on the far side.
    let shine = mix(base, 0xffffff, 0.85);
    p.rect(4, 9, 2, 3, shine).dot(5, 8, shine).dot(4, 12, shine).dot(10, 16, mix(base, 0xffffff, 0.45)).dot(9, 17, mix(base, 0xffffff, 0.3));
    p.done()
}

/// A rough lump of something, with its darkest and brightest shades in it.
fn lump(m: Mat, r: &[u32; 5], seed: u32) -> Sprite {
    let mut p = Pix::new(22, 16, m);
    p.shade_disc(11.0, 8.0, 11.0, 8.0, |u, v, (x, y)| {
        let g = noise2(x as f32 * 0.4, y as f32 * 0.4, seed);
        ramp(r, (0.62 - v * 0.3 - u * 0.12 + (g - 0.5) * 0.7).clamp(0.0, 1.0), x, y)
    });
    p.done()
}

/// Paint what can be seen through that window in a colour of its own.
pub fn fill_window(s: &mut Sprite, window: Option<(i32, i32, i32, i32)>, flip: bool, color: u32, glow: f32) {
    let Some((x, y, w, h)) = window else { return };
    let glow = (glow * 255.0) as u32;
    for j in 0..h {
        for i in 0..w {
            let px = if flip { s.w - 1 - (x + i) } else { x + i };
            if !s.inside(px, y + j) {
                continue;
            }
            let at = ((y + j) * s.w + px) as usize;
            if s.mat[at] == 0 {
                continue;
            }
            let c = if i == 0 || j == 0 {
                mix(color, 0xffffff, 0.4)
            } else if i == w - 1 || j == h - 1 {
                mix(color, 0x1a1426, 0.3)
            } else {
                color
            };
            s.col[at] = lit(c.max(1), glow);
        }
    }
}

/// Which corner of a picture shows what is inside, for things that hold a liquid of the player's
/// choice: left, top, width, height.
pub fn window_of(key: &str) -> Option<(i32, i32, i32, i32)> {
    Some(match key {
        "soaker" => (9, 1, 18, 5),
        "jar" => (2, 8, 16, 18),
        "tap" => (9, 22, 4, 12),
        "sprinkler" => (9, 9, 4, 5),
        "pump" => (27, 11, 8, 8),
        _ => return None,
    })
}

pub fn draw(key: &str) -> Option<Sprite> {
    Some(match key {
        "cement" => lump(Mat::Stone, &[0x5e5c66, 0x7c7a83, 0x96949c, 0xaeacb2, 0xc6c4c8], 5),
        "basalt" => lump(Mat::Stone, &[0x231f28, 0x322d38, 0x433c48, 0x564d5a, 0x6d6270], 8),
        "icelump" => lump(Mat::Ice, &ICE, 3),

        // ---- sharp and blunt -------------------------------------------------------------
        "cleaver" => {
            let mut p = Pix::new(28, 13, Mat::Metal);
            p.poly_shade(&[(9.0, 0.5), (27.0, 0.0), (28.0, 13.0), (10.0, 13.0)], |x, y| if y >= 11 { STEEL[4] } else { ramp(&STEEL, 0.7 - y as f32 * 0.03, x, y) });
            p.rect(9, 0, 18, 1, STEEL[3]).cut(23, 3, 2, 2);
            p.mat(Mat::Wood).tube(0, 1, 11, 4, &BROWN, true).dot(3, 2, BRASS[3]).dot(7, 2, BRASS[3]);
            p.done()
        }
        "sabre" => {
            let mut p = Pix::new(52, 13, Mat::Metal);
            for x in 10..52 {
                let t = (x - 10) as f32 / 42.0;
                let (y, thick) = ((7.4 - t * t * 7.0) as i32, ((1.0 - t).powf(0.55) * 3.6) as i32 + 1);
                for j in 0..thick {
                    p.dot(x, y + j, if j == thick - 1 { STEEL[4] } else if j == 0 { STEEL[1] } else { STEEL[3] });
                }
            }
            p.mat(Mat::Wood).tube(0, 7, 10, 3, &BROWN, true);
            p.mat(Mat::Metal).rect(9, 4, 2, 9, BRASS[3]).rect(9, 4, 1, 9, BRASS[4]).rect(1, 11, 9, 2, BRASS[2]).rect(0, 8, 1, 4, BRASS[2]);
            p.done()
        }
        "battleaxe" => {
            let mut p = Pix::new(54, 27, Mat::Wood);
            p.tube(0, 12, 52, 3, &BROWN, true);
            for x in (3..16).step_by(3) {
                p.rect(x, 12, 2, 3, PLUM[1]);
            }
            p.mat(Mat::Metal);
            for (s, y0) in [(1.0, 13.5), (-1.0, 13.5)] {
                p.poly_shade(&[(38.0, y0), (40.0, y0 + 6.0 * s), (33.0, y0 + 11.5 * s), (43.0, y0 + 13.5 * s), (53.0, y0 + 11.5 * s), (46.0, y0 + 6.0 * s), (48.0, y0)], |x, y| if (y as f32 + 0.5 - 13.5).abs() > 11.0 { STEEL[4] } else { ramp(&STEEL, 0.66 - (y as f32 - 6.0) * 0.012, x, y) });
            }
            p.rect(39, 11, 8, 5, IRON[2]).rect(39, 11, 8, 1, IRON[4]).dot(42, 13, BRASS[4]).dot(44, 13, BRASS[4]);
            p.done()
        }
        "pickaxe" => {
            let mut p = Pix::new(48, 30, Mat::Wood);
            p.tube(0, 13, 44, 4, &WOOD, true);
            p.mat(Mat::Heavy);
            for y in 0..30 {
                let u = (y as f32 + 0.5 - 15.0) / 15.0;
                let (x, w) = (45.0 - u * u * 9.0, 1.6 + (1.0 - u.abs()) * 4.0);
                let x0 = (x - w) as i32;
                p.rect(x0, y, w as i32 + 1, 1, IRON[3]).dot(x0, y, IRON[1]).dot(x0 + w as i32, y, STEEL[3]);
            }
            p.rect(39, 12, 7, 6, IRON[2]).rect(39, 12, 7, 1, IRON[4]);
            p.done()
        }
        "crowbar" => {
            let mut p = Pix::new(46, 11, Mat::Heavy);
            p.rect(3, 6, 36, 3, CRIMSON[2]).rect(3, 6, 36, 1, CRIMSON[4]).rect(3, 8, 36, 1, CRIMSON[1]).rect(0, 7, 4, 3, STEEL[2]).rect(0, 9, 3, 2, STEEL[3]);
            p.rect(38, 3, 3, 5, CRIMSON[2]).rect(39, 1, 4, 3, CRIMSON[3]).rect(42, 0, 4, 2, STEEL[3]).rect(44, 1, 2, 2, STEEL[2]).rim(0.75);
            p.done()
        }
        "spikebat" => {
            let mut p = Pix::new(42, 13, Mat::Wood);
            p.poly_shade(&[(0.0, 5.0), (14.0, 5.0), (26.0, 3.0), (41.0, 3.0), (42.0, 6.5), (41.0, 10.0), (26.0, 10.0), (14.0, 8.0), (0.0, 8.0)], |x, y| ramp(&BROWN, 0.95 - (y as f32 - 5.0).abs() * 0.14, x, y));
            for x in (2..12).step_by(2) {
                p.rect(x, 5, 1, 3, CLOTH[3]);
            }
            p.rect(0, 4, 1, 5, WOOD[0]);
            p.mat(Mat::Metal);
            for (x, up) in [(24, true), (27, false), (30, true), (33, false), (36, true), (39, false)] {
                if up { p.rect(x, 0, 1, 4, STEEL[4]).rect(x, 3, 1, 1, STEEL[1]) } else { p.rect(x, 9, 1, 4, STEEL[3]).rect(x, 9, 1, 1, STEEL[1]) };
            }
            p.done()
        }
        "flail" => {
            let mut p = Pix::new(30, 5, Mat::Wood);
            p.tube(0, 1, 26, 3, &BROWN, true);
            for x in (2..11).step_by(2) {
                p.rect(x, 1, 1, 3, PLUM[1]);
            }
            p.mat(Mat::Metal).rect(23, 0, 4, 5, IRON[2]).rect(23, 0, 4, 1, IRON[4]).rect(27, 1, 3, 3, STEEL[2]).cut(28, 2, 1, 1);
            p.done()
        }
        "flail_ball" => {
            let mut p = Pix::new(19, 19, Mat::Heavy);
            for k in 0..8 {
                let a = V2::from_ang(k as f32 * 0.7854 + 0.39);
                let (m, s) = (v2(9.5, 9.5), a.perp() * 1.9);
                p.poly(&[((m + s + a * 5.0).x, (m + s + a * 5.0).y), ((m + a * 9.9).x, (m + a * 9.9).y), ((m - s + a * 5.0).x, (m - s + a * 5.0).y)], STEEL[3]);
            }
            p.ball(9.5, 9.5, 6.6, 6.6, &IRON);
            p.done()
        }
        "star" => {
            let mut p = Pix::new(17, 17, Mat::Metal);
            p.poly_shade(&[(8.5, 0.0), (11.0, 6.0), (17.0, 8.5), (11.0, 11.0), (8.5, 17.0), (6.0, 11.0), (0.0, 8.5), (6.0, 6.0)], |x, y| {
                let (u, v) = (x as f32 + 0.5 - 8.5, y as f32 + 0.5 - 8.5);
                if (u > 0.0) == (v > 0.0) { STEEL[4] } else { STEEL[2] }
            });
            p.disc(8.5, 8.5, 2.2, 2.2, STEEL[1]).cut(8, 8, 1, 1);
            p.done()
        }
        "rollingpin" => {
            let mut p = Pix::new(50, 9, Mat::Wood);
            p.tube(0, 3, 9, 3, &BROWN, true).tube(41, 3, 9, 3, &BROWN, true).rect(0, 2, 2, 5, BROWN[2]).rect(48, 2, 2, 5, BROWN[2]).tube(7, 0, 36, 9, &TAN, true).grain(0.08);
            p.done()
        }
        "wrench" => {
            let mut p = Pix::new(38, 13, Mat::Heavy);
            p.rect(7, 4, 22, 4, STEEL[2]).rect(7, 4, 22, 1, STEEL[4]).rect(7, 7, 22, 1, STEEL[1]).rect(11, 5, 13, 1, STEEL[1]);
            p.ball(5.5, 6.0, 5.5, 5.5, &STEEL).disc(5.5, 6.0, 2.4, 2.4, 0).cut(4, 5, 3, 3);
            p.ball(31.0, 6.5, 7.0, 6.5, &STEEL).cut(32, 4, 6, 5);
            p.done()
        }
        "spear" => {
            let mut p = Pix::new(80, 8, Mat::Wood);
            p.tube(0, 3, 66, 3, &WOOD, true);
            p.mat(Mat::Cloth).rect(60, 1, 2, 6, CRIMSON[3]).rect(62, 2, 1, 6, CRIMSON[2]);
            p.mat(Mat::Metal).poly_shade(&[(63.0, 2.5), (70.0, 0.0), (80.0, 4.0), (80.0, 5.0), (70.0, 8.0), (63.0, 6.0)], |_, y| if y < 4 { STEEL[4] } else { STEEL[2] });
            p.done()
        }
        "drill" => {
            let mut p = Pix::new(50, 18, Mat::Metal);
            p.grad(4, 1, 21, 9, &TEAL, 0.9, 0.35, false).rect(4, 1, 21, 1, TEAL[4]).rect(2, 3, 2, 5, TEAL[1]).rect(8, 3, 9, 1, TEAL[1]).rect(8, 5, 9, 1, TEAL[1]).rect(8, 7, 9, 1, TEAL[1]).rect(20, 3, 3, 4, BRASS[3]);
            p.rect(25, 2, 5, 7, IRON[2]).rect(25, 2, 5, 1, IRON[4]);
            for x in 30..48 {
                let k = (x - 30) % 4;
                p.rect(x, 4, 1, 3, STEEL[[4, 3, 2, 1][k as usize]]).dot(x, [3, 4, 6, 7][k as usize], STEEL[3]);
            }
            p.rect(48, 5, 2, 1, STEEL[4]);
            p.mat(Mat::Rubber).poly(&[(6.0, 10.0), (12.0, 10.0), (11.0, 18.0), (4.0, 18.0)], RUBBER[2]).rect(12, 11, 2, 3, RUBBER[1]);
            p.done()
        }
        "zapstick" => {
            let mut p = Pix::new(44, 7, Mat::Rubber);
            p.tube(0, 1, 17, 5, &RUBBER, true).rect(3, 1, 1, 5, RUBBER[0]).rect(6, 1, 1, 5, RUBBER[0]).rect(9, 1, 1, 5, RUBBER[0]).rect(12, 0, 3, 1, CRIMSON[3]);
            p.mat(Mat::Metal).rect(17, 1, 3, 5, BRASS[3]).tube(20, 2, 15, 3, &STEEL, true).rect(35, 0, 2, 7, BRASS[2]).rect(37, 0, 7, 2, STEEL[3]).rect(37, 5, 7, 2, STEEL[3]).rect(43, 0, 1, 2, lit(0x9af4ff, 200)).rect(43, 5, 1, 2, lit(0x9af4ff, 200));
            p.done()
        }
        "brand" => {
            let mut p = Pix::new(50, 13, Mat::Wood);
            p.tube(0, 4, 13, 5, &BROWN, true).rect(2, 4, 1, 5, BROWN[0]).rect(10, 4, 1, 5, BRASS[2]);
            p.mat(Mat::Metal).rect(13, 5, 32, 3, IRON[2]).rect(13, 5, 32, 1, IRON[4]).rect(13, 7, 32, 1, IRON[1]).rect(44, 0, 3, 13, IRON[2]).rect(47, 0, 3, 2, IRON[3]).rect(47, 5, 3, 3, IRON[3]).rect(47, 11, 3, 2, IRON[3]);
            p.done()
        }
        "boomerang" => {
            let mut p = Pix::new(30, 17, Mat::Wood);
            p.poly_shade(&[(0.0, 13.0), (13.0, 0.0), (17.0, 0.0), (30.0, 13.0), (26.0, 17.0), (15.0, 6.5), (4.0, 17.0)], |x, y| {
                let k = (x as f32 - 14.5).abs();
                if (8.0..10.0).contains(&k) { CRIMSON[2] } else if (10.0..11.0).contains(&k) { CREAM } else { ramp(&TAN, 0.86 - (y as f32 - k * 0.9).abs() * 0.05, x, y) }
            });
            p.rim(0.75);
            p.done()
        }

        // ---- guns ------------------------------------------------------------------------
        "pocket" => art(&[
            ".kk.........",
            ".cddddddddd.",
            ".cccccccccck",
            ".kbbbbbbbbb.",
            ".ghgk.k.....",
            "ghig.kk.....",
            "ghhg........",
            ".ff.........",
        ]),
        "handcannon" => art(&[
            "..kk..........................",
            ".cddddddddddddddddddddddddddd.",
            ".cccccccccccccccccccccccccccck",
            ".cbcbcbccccccccccccccccccccckk",
            ".cbcbcbcccccccccccccccccccccck",
            ".kkkkkkkkkkbbbbbbbbbbbbbbbbbb.",
            ".qrrqk...k....................",
            ".qrsqk...k....................",
            ".qrrqkkkkk....................",
            "qrssq.........................",
            "qrsrq.........................",
            "qrrrq.........................",
            "qqrrq.........................",
            "ppppp.........................",
        ]),
        "autopistol" => art(&[
            ".cdddddddddddd......",
            ".ccccccccccccckkkkkk",
            ".cbbbbcccccccckbbbb.",
            ".kkkkkkkkkkkkkk.....",
            ".vwvk..k............",
            ".vwvk..k............",
            ".vwvkkkk............",
            ".vwv................",
            ".vwv................",
            ".bcb................",
            ".bcb................",
            ".bcb................",
            ".aba................",
        ]),
        "chopper" => {
            let mut p = Pix::new(48, 17, Mat::Metal);
            p.tube(31, 4, 15, 3, &STEEL, true).rect(46, 3, 2, 5, IRON[1]).grad(13, 3, 19, 6, &IRON, 0.85, 0.35, false).rect(13, 3, 19, 1, IRON[4]).rect(20, 2, 3, 1, IRON[2]);
            for x in (33..43).step_by(2) {
                p.rect(x, 3, 1, 5, STEEL[1]);
            }
            p.ball(24.5, 11.5, 5.5, 5.5, &STEEL).disc(24.5, 11.5, 3.0, 3.0, STEEL[1]).disc(24.5, 11.5, 1.2, 1.2, STEEL[4]);
            p.mat(Mat::Wood).poly_shade(&[(13.0, 4.0), (13.0, 8.0), (0.0, 13.0), (0.0, 5.0)], |x, y| ramp(&WOOD, 0.85 - y as f32 * 0.05, x, y)).poly(&[(14.0, 9.0), (18.0, 9.0), (16.0, 16.0), (12.0, 16.0)], WOOD[1]).tube(33, 8, 7, 3, &WOOD, true).rect(35, 11, 3, 4, WOOD[1]);
            p.done()
        }
        "burst" => {
            let mut p = Pix::new(50, 16, Mat::Metal);
            p.rect(36, 5, 13, 2, IRON[3]).rect(47, 4, 3, 4, IRON[1]).grad(14, 4, 22, 6, &OLIVE, 0.85, 0.35, false).rect(14, 4, 22, 1, OLIVE[4]).rect(18, 0, 13, 2, IRON[2]).rect(19, 2, 2, 2, IRON[1]).rect(28, 2, 2, 2, IRON[1]);
            for x in [18, 22, 26] {
                p.disc(x as f32 + 1.5, 7.5, 1.6, 1.6, GREEN[4]);
            }
            p.poly(&[(27.0, 10.0), (32.0, 10.0), (34.0, 16.0), (29.0, 16.0)], IRON[1]);
            p.mat(Mat::Rubber).poly(&[(14.0, 5.0), (14.0, 9.0), (3.0, 12.0), (0.0, 12.0), (0.0, 5.0)], RUBBER[2]).rect(0, 5, 1, 7, RUBBER[1]).poly(&[(17.0, 10.0), (21.0, 10.0), (19.0, 16.0), (15.0, 16.0)], RUBBER[1]);
            p.done()
        }
        "musket" => {
            let mut p = Pix::new(76, 13, Mat::Wood);
            p.poly_shade(&[(66.0, 5.0), (66.0, 7.0), (24.0, 8.0), (14.0, 9.0), (0.0, 13.0), (0.0, 6.0), (13.0, 4.5), (24.0, 4.0)], |x, y| ramp(&BROWN, 0.9 - y as f32 * 0.055, x, y));
            p.mat(Mat::Metal).tube(22, 2, 54, 3, &STEEL, true);
            for x in [36, 52, 65] {
                p.rect(x, 1, 2, 7, BRASS[3]).rect(x, 1, 2, 1, BRASS[4]);
            }
            p.rect(20, 3, 7, 4, BRASS[2]).line(19, 3, 21, 0, IRON[3]).line(20, 3, 22, 0, IRON[2]).rect(16, 9, 1, 2, BRASS[2]).rect(16, 11, 5, 1, BRASS[2]).rect(20, 8, 1, 3, BRASS[2]);
            p.done()
        }
        "sawnoff" => {
            let mut p = Pix::new(30, 12, Mat::Metal);
            p.rect(11, 1, 18, 2, STEEL[3]).rect(11, 3, 18, 2, STEEL[1]).rect(11, 2, 18, 1, STEEL[2]).rect(28, 1, 2, 4, IRON[1]).rect(8, 1, 6, 5, BRASS[2]).rect(8, 1, 6, 1, BRASS[4]);
            p.mat(Mat::Wood).poly_shade(&[(9.0, 1.5), (9.0, 6.0), (6.0, 7.0), (4.0, 12.0), (0.0, 12.0), (2.0, 5.0), (5.0, 2.0)], |x, y| ramp(&WOOD, 0.82 - (y as f32 - 4.0).abs() * 0.05, x, y)).tube(16, 5, 9, 3, &WOOD, true);
            p.mat(Mat::Metal).rect(9, 6, 1, 3, IRON[1]).rect(9, 8, 4, 1, IRON[1]).rect(13, 6, 1, 3, IRON[1]);
            p.done()
        }
        "combine" => {
            let mut p = Pix::new(52, 18, Mat::Metal);
            p.tube(33, 3, 18, 3, &STEEL, true).tube(33, 6, 15, 3, &IRON, true).rect(49, 2, 3, 5, IRON[1]).grad(13, 2, 21, 8, &GREEN, 0.85, 0.3, false).rect(13, 2, 21, 1, GREEN[4]).rect(13, 5, 21, 2, STRAW[3]).rect(17, 0, 11, 1, IRON[2]).rect(18, 1, 1, 1, IRON[1]).rect(26, 1, 1, 1, IRON[1]);
            p.ball(27.0, 12.5, 5.5, 5.5, &CRIMSON);
            for k in 0..6 {
                let a = V2::from_ang(k as f32 * 1.047) * 3.4;
                p.disc(27.0 + a.x, 12.5 + a.y, 0.9, 0.9, BRASS[4]);
            }
            p.mat(Mat::Rubber).poly(&[(13.0, 3.0), (13.0, 8.0), (2.0, 12.0), (0.0, 12.0), (0.0, 4.0)], RUBBER[2]).poly(&[(16.0, 10.0), (20.0, 10.0), (18.0, 17.0), (14.0, 17.0)], RUBBER[1]).rect(38, 9, 6, 2, RUBBER[1]);
            p.done()
        }
        "bigcrow" => {
            let mut p = Pix::new(94, 21, Mat::Metal);
            p.tube(38, 7, 50, 4, &IRON, true).rect(86, 5, 8, 8, IRON[1]).rect(87, 6, 1, 6, IRON[3]).rect(90, 6, 1, 6, IRON[3]).grad(18, 5, 22, 8, &STEEL, 0.6, 0.2, false).rect(18, 5, 22, 1, STEEL[3]);
            p.tube(19, 0, 19, 4, &IRON, true).rect(18, 0, 1, 4, GLASS[3]).rect(38, 0, 1, 4, GLASS[2]).rect(22, 4, 2, 1, IRON[1]).rect(33, 4, 2, 1, IRON[1]).rect(28, 13, 7, 5, IRON[1]).rect(28, 13, 7, 1, IRON[3]);
            p.line(62, 11, 55, 20, STEEL[2]).line(63, 11, 56, 20, STEEL[1]).line(62, 11, 69, 20, STEEL[3]).line(63, 11, 70, 20, STEEL[1]);
            p.mat(Mat::Rubber).poly(&[(18.0, 6.0), (18.0, 11.0), (12.0, 12.0), (4.0, 16.0), (0.0, 16.0), (0.0, 6.0)], RUBBER[2]).rect(0, 6, 2, 10, RUBBER[1]).rect(8, 4, 9, 2, RUBBER[3]).poly(&[(20.0, 13.0), (25.0, 13.0), (23.0, 20.0), (18.0, 20.0)], RUBBER[1]);
            p.done()
        }
        "railgun" => {
            let mut p = Pix::new(72, 20, Mat::Metal);
            p.rect(28, 3, 43, 3, STEEL[3]).rect(28, 3, 43, 1, STEEL[4]).rect(28, 10, 43, 3, STEEL[2]).rect(28, 12, 43, 1, STEEL[1]).rect(28, 6, 6, 4, PLUM[1]);
            for x in [36, 46, 56, 66] {
                p.rect(x, 2, 3, 12, PLUM[2]).rect(x, 2, 3, 1, PLUM[4]).rect(x + 1, 6, 1, 4, lit(0xb58cff, 170));
            }
            p.grad(4, 2, 25, 12, &PLUM, 0.8, 0.25, false).rect(4, 2, 25, 1, PLUM[4]).rect(8, 5, 14, 5, INK).rect(9, 6, 12, 3, lit(0x8f6af0, 190)).rect(24, 5, 3, 5, BRASS[3]).rect(1, 4, 3, 8, IRON[2]).rect(10, 0, 12, 2, IRON[1]);
            p.mat(Mat::Rubber).poly(&[(8.0, 14.0), (13.0, 14.0), (11.0, 20.0), (6.0, 20.0)], RUBBER[2]).rect(32, 13, 8, 3, RUBBER[1]);
            p.done()
        }
        "slingshot" => {
            let mut p = Pix::new(17, 23, Mat::Wood);
            p.poly(&[(6.0, 11.0), (11.0, 11.0), (10.5, 23.0), (6.5, 23.0)], WOOD[2]).poly(&[(6.0, 13.0), (0.0, 3.0), (0.0, 0.0), (4.0, 0.0), (4.0, 3.0), (9.0, 10.0)], WOOD[3]).poly(&[(11.0, 13.0), (17.0, 3.0), (17.0, 0.0), (13.0, 0.0), (13.0, 3.0), (8.0, 10.0)], WOOD[2]).rect(6, 11, 1, 11, WOOD[4]);
            p.mat(Mat::Rubber).rect(3, 2, 11, 1, CRIMSON[2]).rect(6, 1, 5, 3, BROWN[2]).rect(0, 1, 4, 1, CRIMSON[1]).rect(13, 1, 4, 1, CRIMSON[1]);
            p.done()
        }
        "popper" => {
            let mut p = Pix::new(50, 24, Mat::Metal);
            for x in 8..28 {
                let c = if (x / 4) % 2 == 0 { CRIMSON[3] } else { CREAM };
                let l = ((x - 8).min(27 - x) < 2) as i32;
                p.rect(x, l * 3, 1, 12 - l * 3, if x > 23 { dim(c, 0.8) } else { c });
            }
            p.grad(6, 11, 26, 7, &CRIMSON, 0.85, 0.35, false).rect(6, 11, 26, 1, CRIMSON[4]).tube(32, 12, 12, 4, &BRASS, true).poly_shade(&[(43.0, 12.0), (50.0, 9.0), (50.0, 19.0), (43.0, 16.0)], |x, y| ramp(&BRASS, 0.9 - (y as f32 - 9.0) * 0.07, x, y));
            for (x, y) in [(10, 1), (13, 0), (17, 1), (21, 0), (24, 1), (15, 2), (19, 2)] {
                p.disc(x as f32 + 1.0, y as f32 + 1.2, 1.9, 1.4, 0xfff6dc);
            }
            p.rect(2, 13, 4, 3, IRON[2]);
            p.mat(Mat::Rubber).poly(&[(10.0, 18.0), (15.0, 18.0), (13.0, 24.0), (8.0, 24.0)], RUBBER[2]);
            p.done()
        }
        "popcorn" => {
            let mut p = Pix::new(6, 6, Mat::Paper);
            p.disc(2.0, 2.2, 2.0, 1.9, 0xfff6dc).disc(4.0, 2.0, 1.9, 1.8, 0xf6e6b8).disc(2.6, 4.0, 2.2, 1.9, 0xf0dca0).disc(4.2, 4.0, 1.6, 1.6, 0xfff2cc).dot(3, 3, 0xc98a3a);
            p.done()
        }
        "pebble" => {
            let mut p = Pix::new(6, 5, Mat::Stone);
            p.ball(3.0, 2.5, 3.0, 2.5, &STONE);
            p.done()
        }
        "pinelauncher" => {
            let mut p = Pix::new(50, 20, Mat::Metal);
            p.tube(28, 3, 20, 9, &OLIVE, true).rect(46, 2, 4, 11, OLIVE[1]).rect(46, 2, 4, 1, OLIVE[4]).rect(30, 3, 1, 9, OLIVE[0]).ball(21.0, 9.0, 8.5, 8.5, &IRON);
            for k in 0..5 {
                let a = V2::from_ang(k as f32 * 1.2566 + 0.3) * 4.9;
                p.disc(21.0 + a.x, 9.0 + a.y, 2.2, 2.2, BROWN[2]).dot((21.0 + a.x) as i32, (9.0 + a.y) as i32 - 1, BROWN[4]);
            }
            p.disc(21.0, 9.0, 1.4, 1.4, STEEL[4]);
            p.mat(Mat::Wood).poly_shade(&[(14.0, 5.0), (14.0, 11.0), (0.0, 15.0), (0.0, 7.0)], |x, y| ramp(&WOOD, 0.9 - y as f32 * 0.05, x, y)).tube(33, 12, 9, 3, &WOOD, true);
            p.mat(Mat::Rubber).poly(&[(12.0, 11.0), (17.0, 13.0), (14.0, 20.0), (9.0, 20.0)], RUBBER[1]);
            p.done()
        }
        "flaregun" => art(&[
            "...&$$$$$$$$$$$$$$$.",
            "..&$%%%%%%%%%%%%%%$k",
            "..&$%%%%%%%%%%%%%%$k",
            "..&$$$$$$$$$$$$$$$$k",
            "..&&&&&&&&&&&&&&&&&.",
            "..vwvk...k..........",
            "..vwvk...k..........",
            "..vwvkkkkk..........",
            ".vwwv...............",
            ".vwv................",
            ".vwv................",
            ".uuu................",
        ]),
        "flareshell" => {
            let mut p = Pix::new(9, 5, Mat::Powder);
            p.tube(0, 0, 7, 5, &CRIMSON, true).rect(7, 1, 2, 3, lit(0xffe0a0, 255)).rect(5, 0, 1, 5, STEEL[3]);
            p.done()
        }
        "harpoon" => {
            let mut p = Pix::new(62, 18, Mat::Metal);
            p.tube(12, 4, 34, 5, &TEAL, true).rect(12, 4, 2, 5, TEAL[0]).rect(44, 3, 3, 7, IRON[2]).rect(46, 5, 8, 2, STEEL[3]).poly(&[(53.0, 3.0), (62.0, 6.0), (53.0, 9.0), (55.0, 6.0)], STEEL[4]).rect(24, 2, 6, 2, IRON[2]);
            p.mat(Mat::Cloth).ball(30.0, 12.0, 5.8, 5.8, &TAN).disc(30.0, 12.0, 2.0, 2.0, BROWN[1]);
            p.mat(Mat::Rubber).poly(&[(12.0, 4.0), (12.0, 9.0), (0.0, 12.0), (0.0, 5.0)], RUBBER[2]).poly(&[(14.0, 9.0), (19.0, 9.0), (17.0, 17.0), (12.0, 17.0)], RUBBER[1]);
            p.done()
        }
        "harpoon_bolt" => art(&[
            "........................d....",
            "cd......................edd..",
            "dcccccccccccccccccccccccddeee",
            "bc......................edd..",
            "........................d....",
        ]),
        "soaker" => {
            let mut p = Pix::new(50, 21, Mat::Rubber);
            p.grad(4, 7, 30, 7, &TEAL, 0.95, 0.45, false).rect(4, 7, 30, 1, TEAL[4]).rect(8, 9, 14, 2, ORANGE[3]).tube(34, 8, 12, 4, &ORANGE, true).rect(46, 7, 3, 6, ORANGE[1]).rect(49, 9, 1, 2, ORANGE[3]).rect(36, 12, 8, 4, ORANGE[2]).rect(36, 12, 8, 1, ORANGE[4]).rect(1, 8, 3, 5, TEAL[1]);
            p.poly(&[(9.0, 14.0), (14.0, 14.0), (12.0, 21.0), (7.0, 21.0)], TEAL[1]).rect(15, 14, 1, 3, TEAL[0]).rect(10, 16, 6, 1, TEAL[0]);
            p.mat(Mat::Glass).ball(18.0, 3.5, 10.5, 3.5, &GLASS).rect(26, 5, 3, 2, GLASS[1]);
            p.done()
        }
        "aircannon" => {
            let mut p = Pix::new(50, 24, Mat::Metal);
            p.tube(4, 4, 24, 12, &BLUE, true).rect(4, 4, 1, 12, BLUE[4]).rect(10, 4, 1, 12, BLUE[0]).rect(22, 4, 1, 12, BLUE[0]).poly_shade(&[(28.0, 6.0), (50.0, 0.0), (50.0, 20.0), (28.0, 14.0)], |x, y| ramp(&STEEL, 0.95 - y as f32 * 0.04, x, y)).rect(47, 0, 3, 20, STEEL[1]).rect(48, 1, 2, 18, INK).rect(0, 7, 4, 6, IRON[2]).ball(16.0, 3.5, 3.5, 3.5, &PAPER).line(16, 3, 18, 2, CRIMSON[2]);
            p.mat(Mat::Rubber).poly(&[(10.0, 16.0), (15.0, 16.0), (13.0, 24.0), (8.0, 24.0)], RUBBER[2]);
            p.done()
        }
        "cannon" => {
            let mut p = Pix::new(88, 36, Mat::Wood);
            p.poly_shade(&[(30.0, 14.0), (52.0, 14.0), (52.0, 22.0), (38.0, 24.0), (10.0, 36.0), (0.0, 36.0), (0.0, 32.0)], |x, y| ramp(&BROWN, 0.75 - ((y + x / 3) % 9) as f32 * 0.03, x, y)).rect(0, 33, 8, 3, IRON[2]);
            p.mat(Mat::Heavy).poly_shade(&[(12.0, 6.0), (16.0, 2.0), (40.0, 2.0), (80.0, 4.5), (80.0, 13.5), (40.0, 17.0), (16.0, 17.0), (12.0, 13.0)], |x, y| ramp(&BRASS, 0.95 - (y as f32 - 5.0).abs() * 0.075, x, y)).disc(10.5, 9.5, 3.5, 3.5, BRASS[2]);
            for x in [20, 40, 58] {
                p.rect(x, 2, 3, 15, BRASS[1]).rect(x, 2, 3, 1, BRASS[4]);
            }
            p.rect(80, 3, 6, 12, BRASS[2]).rect(80, 3, 6, 2, BRASS[4]).rect(86, 5, 2, 8, INK).rect(24, 0, 2, 2, IRON[2]).ball(44.0, 17.0, 3.5, 3.5, &IRON);
            p.done()
        }
        "turret" => {
            let mut p = Pix::new(40, 30, Mat::Metal);
            p.line(20, 10, 2, 27, STEEL[3]).line(21, 10, 3, 27, STEEL[2]).line(20, 11, 3, 28, STEEL[1]).line(19, 10, 37, 27, STEEL[2]).line(20, 10, 38, 27, STEEL[1]).line(19, 11, 36, 27, STEEL[1]).rect(0, 27, 8, 3, IRON[2]).rect(32, 27, 8, 3, IRON[2]).rect(17, 6, 7, 24, STEEL[2]).rect(17, 6, 2, 24, STEEL[4]).rect(22, 6, 2, 24, STEEL[1]).rect(14, 27, 13, 3, IRON[2]).grad(13, 0, 15, 8, &OLIVE, 0.85, 0.35, false).rect(13, 0, 15, 1, OLIVE[4]);
            p.done()
        }
        "turret_head" => {
            let mut p = Pix::new(46, 17, Mat::Metal);
            p.grad(2, 3, 25, 11, &OLIVE, 0.9, 0.35, false).rect(2, 3, 25, 1, OLIVE[4]).rect(27, 6, 17, 2, STEEL[3]).rect(27, 10, 17, 2, STEEL[2]).rect(43, 5, 3, 8, IRON[1]).rect(31, 5, 2, 8, IRON[2]).rect(18, 0, 7, 3, IRON[2]).rect(22, 1, 3, 1, lit(0xff4a3a, 230)).rect(0, 5, 2, 7, IRON[1]).rect(7, 14, 10, 3, IRON[1]).rect(6, 7, 9, 3, BRASS[3]);
            p.done()
        }

        // ---- things that go bang ---------------------------------------------------------
        "nitrobottle" => {
            let mut p = Pix::new(13, 21, Mat::Glass);
            p.rect(4, 2, 5, 6, GLASS[2]).rect(4, 2, 1, 6, GLASS[4]).ball(6.5, 13.5, 6.5, 7.5, &GLASS);
            p.disc(6.5, 14.8, 5.0, 5.6, lit(0xf0dc6a, 60)).rect(2, 11, 1, 5, 0xfff6c0).dot(3, 10, 0xfff6c0);
            p.mat(Mat::Paper).rect(3, 13, 7, 5, CREAM).rect(4, 14, 5, 1, CRIMSON[2]).rect(5, 15, 3, 1, CRIMSON[2]).rect(6, 16, 1, 1, CRIMSON[2]);
            p.mat(Mat::Wood).rect(4, 0, 5, 3, TAN[2]).rect(4, 0, 5, 1, TAN[4]);
            p.done()
        }
        "firebottle" => {
            let mut p = Pix::new(11, 26, Mat::Glass);
            p.tube(3, 6, 5, 7, &GREEN, false).tube(0, 13, 11, 13, &GREEN, false).rect(2, 11, 7, 2, GREEN[2]).rect(1, 14, 1, 10, GREEN[4]).rect(1, 25, 9, 1, GREEN[0]);
            p.mat(Mat::Paper).rect(2, 16, 7, 6, STRAW[3]).rect(3, 17, 5, 1, STRAW[1]).rect(3, 19, 5, 1, STRAW[1]);
            p.mat(Mat::Cloth).rect(4, 1, 3, 7, CLOTH[4]).rect(6, 0, 3, 3, CLOTH[3]).rect(5, 2, 1, 5, CLOTH[2]);
            p.done()
        }
        "pomegranate" => {
            let mut p = Pix::new(18, 21, Mat::Powder);
            p.ball(9.0, 12.5, 9.0, 8.5, &CRIMSON).poly(&[(5.0, 5.0), (4.0, 0.0), (7.0, 2.0), (9.0, 0.0), (11.0, 2.0), (14.0, 0.0), (13.0, 5.0)], CRIMSON[2]).rect(5, 1, 1, 3, CRIMSON[4]);
            for (x, y) in [(10, 11), (12, 12), (11, 13), (13, 10), (13, 14), (11, 15), (9, 13)] {
                p.dot(x, y, lit(0xff8a9a, 140)).dot(x + 1, y, CRIMSON[0]);
            }
            p.done()
        }
        "pomseed" => {
            let mut p = Pix::new(6, 6, Mat::Powder);
            p.ball(3.0, 3.0, 3.0, 3.0, &CRIMSON).dot(2, 2, lit(0xffc0c8, 220)).dot(3, 2, lit(0xff7a8a, 200));
            p.done()
        }
        "smokepot" => {
            let mut p = Pix::new(16, 20, Mat::Metal);
            p.tube(1, 4, 14, 16, &IRON, false).rect(1, 4, 14, 1, IRON[4]).rect(1, 9, 14, 4, 0xb8b4c0).rect(1, 9, 14, 1, 0xdedae4).rect(1, 18, 14, 2, IRON[0]).rect(5, 1, 6, 3, STEEL[2]).rect(5, 1, 6, 1, STEEL[4]).rect(10, 0, 5, 1, STEEL[3]).rect(14, 1, 1, 6, STEEL[2]);
            for x in [3, 7, 11] {
                p.rect(x, 6, 2, 1, INK).rect(x, 15, 2, 1, INK);
            }
            p.done()
        }
        "sticky" => {
            let mut p = Pix::new(17, 17, Mat::Powder);
            for k in 0..8 {
                let a = V2::from_ang(k as f32 * 0.7854) * 7.0;
                p.disc(8.5 + a.x, 8.5 + a.y, 1.6, 1.6, OLIVE[1]);
            }
            p.ball(8.5, 8.5, 6.8, 6.8, &OLIVE).rect(6, 7, 5, 3, INK).rect(7, 8, 3, 1, lit(0xff4a3a, 230));
            p.done()
        }
        "gasbottle" => {
            let mut p = Pix::new(18, 46, Mat::Metal);
            p.tube(0, 9, 18, 37, &TEAL, false).poly(&[(0.0, 11.0), (3.0, 7.0), (15.0, 7.0), (18.0, 11.0)], TEAL[3]).rect(0, 20, 18, 5, CREAM).rect(0, 44, 18, 2, TEAL[0]).rect(6, 3, 6, 5, BRASS[2]).rect(6, 3, 6, 1, BRASS[4]).rect(3, 0, 12, 3, CRIMSON[2]).rect(3, 0, 12, 1, CRIMSON[4]);
            p.art(5, 28, &[('#', CREAM)], &["...#....", "..##....", "..###.#.", ".#####..", ".######.", "##.####.", "##..###.", ".##.##..", "..###..."]);
            p.done()
        }
        "blackout" => {
            let mut p = Pix::new(24, 21, Mat::Metal);
            p.grad(1, 7, 22, 14, &PLUM, 0.8, 0.2, false).rect(1, 7, 22, 1, PLUM[4]).rect(1, 19, 22, 2, PLUM[0]).rect(4, 0, 1, 7, STEEL[3]).rect(3, 0, 3, 1, STEEL[4]).rect(19, 2, 1, 5, STEEL[3]).disc(12.0, 13.5, 4.6, 4.6, INK).art(9, 10, &[('#', lit(0xc79aff, 220))], &["...#..", "..##..", ".####.", "..##..", "..#...", ".#...."]);
            p.ball(12.0, 5.0, 4.0, 3.0, &BRASS);
            p.done()
        }
        "lavabomb" => {
            let mut p = Pix::new(20, 19, Mat::Stone);
            p.shade_disc(10.0, 9.5, 10.0, 9.5, |u, v, (x, y)| {
                let n = (noise2(x as f32 * 0.34, y as f32 * 0.34, 21) - 0.5).abs();
                if n < 0.05 && u.span(v) < 0.93 { lit(if n < 0.025 { 0xffd45a } else { 0xff7a1e }, 230) } else { ramp(&[0x231f28, 0x322d38, 0x433c48, 0x564d5a, 0x6d6270], 0.75 - (u + v) * 0.3, x, y) }
            });
            p.done()
        }
        "gluebomb" => {
            let mut p = Pix::new(16, 22, Mat::Rubber);
            p.tube(1, 7, 14, 15, &PAPER, false).rect(1, 7, 14, 1, WHITE).poly(&[(4.0, 7.0), (6.0, 2.0), (10.0, 2.0), (12.0, 7.0)], ORANGE[2]).rect(7, 0, 2, 3, ORANGE[3]).rect(1, 11, 14, 6, TEAL[2]).rect(3, 13, 10, 2, CREAM).rect(1, 20, 14, 2, PAPER[1]);
            p.done()
        }
        _ => return super::props3::draw(key),
    })
}