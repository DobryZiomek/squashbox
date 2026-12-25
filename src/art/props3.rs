//! Machines, signals, building parts and furniture that came with version 0.3.

use super::props::*;
use crate::gfx::pix::pal::*;
use crate::gfx::pix::*;
use crate::math::*;

const RED_ROOF: [u32; 5] = [0x5a2526, 0x86342f, 0xb04a3a, 0xcc6648, 0xe48a62];

/// Courses of bricks, every second one shifted by half a brick.
fn brickwork(w: i32, h: i32, r: &[u32; 5], seed: i32) -> Pix {
    let mut p = Pix::new(w, h, Mat::Stone);
    for y in 0..h {
        for x in 0..w {
            let row = y / 7;
            let sx = x + if row % 2 == 0 { 0 } else { 8 };
            let (n, k) = (sx / 16, sx % 16);
            let t = 0.42 + hash2(n + row * 31, row, seed as u32) * 0.3 + (hash2(x, y, 9) - 0.5) * 0.14;
            let c = if y % 7 == 6 || k == 15 { mix(STONE[2], r[0], 0.35) } else if y % 7 == 0 { ramp(r, t + 0.2, x, y) } else { ramp(r, t, x, y) };
            p.dot(x, y, c);
        }
    }
    p
}

/// A sheet of glass: pale edges and a few streaks of light.
fn glass(p: &mut Pix, x: i32, y: i32, w: i32, h: i32) {
    p.mat(Mat::Glass);
    for j in 0..h {
        for i in 0..w {
            let streak = (i + j * 2 / 3) % 23;
            p.dot(x + i, y + j, if i == 0 || j == 0 { GLASS[4] } else if i == w - 1 || j == h - 1 { GLASS[1] } else if streak < 2 || streak == 4 { GLASS[3] } else { GLASS[2] });
        }
    }
}

pub fn draw(key: &str) -> Option<Sprite> {
    Some(match key {
        // ---- machines --------------------------------------------------------------------
        "tap" => {
            let mut p = Pix::new(28, 46, Mat::Metal);
            p.tube(6, 6, 9, 37, &BRASS, false).rect(5, 15, 11, 2, BRASS[1]).rect(5, 15, 11, 1, BRASS[4]).rect(5, 38, 11, 2, BRASS[1]).rect(0, 42, 21, 4, IRON[2]).rect(0, 42, 21, 1, IRON[4]);
            p.tube(14, 8, 12, 5, &BRASS, true).tube(22, 11, 5, 8, &BRASS, false).rect(21, 18, 7, 2, BRASS[1]).rect(21, 18, 7, 1, BRASS[4]);
            p.rect(9, 3, 3, 4, BRASS[2]).rect(3, 0, 15, 3, CRIMSON[2]).rect(3, 0, 15, 1, CRIMSON[4]).rect(3, 2, 15, 1, CRIMSON[1]);
            p.mat(Mat::Glass).rect(8, 21, 5, 14, GLASS[1]).rect(8, 21, 1, 14, GLASS[3]);
            p.done()
        }
        "drain" => {
            let mut p = Pix::new(46, 11, Mat::Metal);
            p.grad(0, 2, 46, 9, &IRON, 0.8, 0.3, false).rect(0, 2, 46, 1, IRON[4]).rect(0, 0, 4, 4, IRON[3]).rect(42, 0, 4, 4, IRON[3]).rect(0, 0, 4, 1, IRON[4]).rect(42, 0, 4, 1, IRON[4]);
            for x in (5..41).step_by(5) {
                p.rect(x, 3, 3, 5, INK).rect(x, 8, 3, 1, IRON[4]);
            }
            p.done()
        }
        "pump" => {
            let mut p = Pix::new(46, 31, Mat::Metal);
            p.rect(1, 27, 44, 4, IRON[2]).rect(1, 27, 44, 1, IRON[4]).tube(0, 18, 14, 7, &STEEL, true).rect(0, 17, 2, 9, STEEL[1]);
            p.grad(5, 6, 16, 21, &ORANGE, 0.85, 0.35, false).rect(5, 6, 16, 1, ORANGE[4]);
            for y in (9..25).step_by(3) {
                p.rect(6, y, 13, 1, ORANGE[1]);
            }
            p.tube(34, 1, 12, 6, &STEEL, true).rect(44, 0, 2, 8, STEEL[1]).ball(31.0, 15.0, 12.0, 12.0, &TEAL);
            for k in 0..8 {
                let a = V2::from_ang(k as f32 * 0.7854 + 0.4) * 9.6;
                p.dot((31.0 + a.x) as i32, (15.0 + a.y) as i32, TEAL[4]);
            }
            p.mat(Mat::Glass).disc(31.0, 15.0, 6.0, 6.0, GLASS[1]);
            p.done()
        }
        "sprinkler" => {
            let mut p = Pix::new(22, 20, Mat::Metal);
            p.rect(0, 16, 22, 4, GREEN[2]).rect(0, 16, 22, 1, GREEN[4]).rect(0, 19, 22, 1, GREEN[0]).tube(8, 6, 6, 10, &BRASS, false).rect(2, 3, 18, 3, BRASS[2]).rect(2, 3, 18, 1, BRASS[4]).rect(1, 1, 4, 3, BRASS[3]).rect(17, 1, 4, 3, BRASS[3]).rect(9, 1, 4, 3, BRASS[3]);
            p.mat(Mat::Glass).rect(9, 9, 4, 5, GLASS[1]);
            p.done()
        }
        "mixer" => {
            let mut p = Pix::new(70, 64, Mat::Metal);
            for d in 0..3 {
                p.line(20 + d, 40, 6 + d, 63, IRON[3 - d as usize]).line(40 + d, 40, 54 + d, 63, IRON[3 - d as usize]);
            }
            p.rect(9, 53, 46, 3, IRON[2]).rect(9, 53, 46, 1, IRON[4]).rect(2, 61, 12, 3, IRON[1]).rect(50, 61, 12, 3, IRON[1]);
            p.poly_shade(&[(40.0, 7.0), (63.0, 15.0), (61.0, 34.0), (38.0, 40.0)], |x, y| ramp(&ORANGE, 0.95 - (y as f32 - 6.0) * 0.022, x, y));
            p.ball(26.0, 26.0, 22.0, 20.0, &ORANGE).poly(&[(60.0, 13.0), (70.0, 14.0), (68.0, 37.0), (58.0, 35.0)], STEEL[3]).poly(&[(63.0, 16.0), (69.0, 17.0), (67.5, 34.0), (61.5, 32.0)], INK);
            p.rect(0, 22, 7, 9, IRON[2]).rect(0, 22, 7, 1, IRON[4]);
            p.done()
        }
        "servo" => {
            let mut p = metal_box(28, 28, &TEAL);
            p.disc(14.0, 14.0, 10.0, 10.0, INK).disc(14.0, 14.0, 9.0, 9.0, IRON[1]).rect(2, 2, 2, 2, STEEL[3]).rect(24, 2, 2, 2, STEEL[3]).rect(2, 24, 2, 2, STEEL[3]).rect(24, 24, 2, 2, STEEL[3]);
            for k in 0..5 {
                let a = V2::from_ang(-(k as f32) * 0.3927) * 11.4;
                p.dot((14.0 + a.x) as i32, (14.0 + a.y) as i32, BRASS[4]);
            }
            p.done()
        }
        "servo_arm" => {
            let mut p = Pix::new(66, 14, Mat::Metal);
            p.poly_shade(&[(8.0, 2.0), (64.0, 4.0), (66.0, 7.0), (64.0, 10.0), (8.0, 12.0)], |x, y| ramp(&STEEL, 0.95 - (y as f32 - 2.0) * 0.08, x, y)).ball(7.0, 7.0, 7.0, 7.0, &BRASS).disc(7.0, 7.0, 2.4, 2.4, IRON[1]).disc(60.0, 7.0, 1.6, 1.6, IRON[1]);
            p.done()
        }
        "winch" => {
            let mut p = Pix::new(40, 30, Mat::Metal);
            p.rect(0, 26, 40, 4, IRON[2]).rect(0, 26, 40, 1, IRON[4]).poly_shade(&[(3.0, 26.0), (7.0, 2.0), (12.0, 2.0), (14.0, 26.0)], |x, y| ramp(&CRIMSON, 0.85 - y as f32 * 0.018, x, y)).poly_shade(&[(26.0, 26.0), (28.0, 2.0), (33.0, 2.0), (37.0, 26.0)], |x, y| ramp(&CRIMSON, 0.75 - y as f32 * 0.018, x, y));
            p.mat(Mat::Cloth);
            for x in 11..29 {
                p.rect(x, 5, 1, 17, TAN[1 + ((x / 2) % 2) as usize * 2]);
            }
            p.rect(11, 5, 18, 1, TAN[4]).rect(11, 21, 18, 1, TAN[0]);
            p.mat(Mat::Metal).rect(33, 10, 7, 6, STEEL[2]).rect(33, 10, 7, 1, STEEL[4]);
            p.done()
        }
        "rotor" => {
            let mut p = Pix::new(100, 20, Mat::Metal);
            p.rect(0, 2, 100, 3, STEEL[2]).rect(0, 2, 100, 1, STEEL[4]).rect(0, 2, 7, 3, CRIMSON[3]).rect(93, 2, 7, 3, CRIMSON[3]).tube(46, 4, 8, 11, &IRON, false).ball(50.0, 3.5, 7.0, 3.5, &STEEL).grad(40, 14, 20, 6, &OLIVE, 0.85, 0.3, false).rect(40, 14, 20, 1, OLIVE[4]);
            p.done()
        }
        "shredder" => {
            let mut p = Pix::new(80, 46, Mat::Metal);
            p.poly_shade(&[(0.0, 0.0), (5.0, 0.0), (17.0, 19.0), (17.0, 46.0), (0.0, 46.0)], |x, y| ramp(&GREEN, 0.8 - y as f32 * 0.009 - x as f32 * 0.008, x, y)).poly_shade(&[(80.0, 0.0), (75.0, 0.0), (63.0, 19.0), (63.0, 46.0), (80.0, 46.0)], |x, y| ramp(&GREEN, 0.7 - y as f32 * 0.009, x, y));
            p.rect(15, 24, 50, 18, INK).rect(15, 40, 50, 6, GREEN[1]).rect(15, 40, 50, 1, GREEN[3]).ball(29.0, 30.0, 10.5, 8.5, &STEEL).ball(51.0, 30.0, 10.5, 8.5, &STEEL);
            for x in (2..78).step_by(6) {
                p.rect(x, 43, 3, 3, BRASS[3]);
            }
            p.rect(4, 26, 7, 5, INK).rect(5, 27, 5, 3, lit(0xff5a3a, 160));
            p.done()
        }
        "hoverpad" => {
            let mut p = Pix::new(56, 12, Mat::Metal);
            p.poly_shade(&[(4.0, 0.0), (52.0, 0.0), (56.0, 4.0), (48.0, 9.0), (8.0, 9.0), (0.0, 4.0)], |x, y| ramp(&TEAL, 0.92 - y as f32 * 0.075, x, y)).rect(5, 0, 46, 1, TEAL[4]);
            for x in [10, 23, 36] {
                p.rect(x, 9, 10, 3, STEEL[1]).rect(x + 1, 10, 8, 2, lit(0x7af0ff, 210));
            }
            p.done()
        }
        "teleporter" => {
            let mut p = Pix::new(52, 12, Mat::Metal);
            p.poly_shade(&[(3.0, 2.0), (49.0, 2.0), (52.0, 12.0), (0.0, 12.0)], |x, y| ramp(&PLUM, 0.85 - y as f32 * 0.05, x, y)).rect(5, 0, 42, 3, lit(0xd08cff, 210)).rect(5, 2, 42, 1, lit(0x8f5ad0, 150)).rect(10, 6, 32, 3, INK);
            for x in (12..40).step_by(5) {
                p.rect(x, 7, 2, 1, lit(0xd8a8ff, 230));
            }
            p.done()
        }
        "heatlamp" => {
            let mut p = Pix::new(34, 30, Mat::Metal);
            p.poly_shade(&[(9.0, 9.0), (26.0, 0.0), (31.0, 0.0), (31.0, 30.0), (26.0, 30.0), (9.0, 21.0)], |x, y| ramp(&CRIMSON, 0.95 - (y as f32) * 0.024, x, y)).tube(1, 9, 9, 12, &IRON, true).rect(0, 12, 2, 6, IRON[1]).rect(31, 2, 2, 26, STEEL[3]);
            for y in (4..27).step_by(4) {
                p.rect(28, y, 6, 2, BRASS[1]);
            }
            p.done()
        }
        "vacuum" => {
            let mut p = Pix::new(60, 32, Mat::Metal);
            p.ball(16.0, 16.0, 16.0, 15.0, &BLUE).rect(14, 15, 22, 1, BLUE[1]).tube(28, 11, 18, 10, &STEEL, true).poly_shade(&[(44.0, 11.0), (58.0, 1.0), (60.0, 1.0), (60.0, 31.0), (58.0, 31.0), (44.0, 21.0)], |x, y| ramp(&RUBBER, 0.95 - y as f32 * 0.022, x, y)).rect(57, 3, 2, 26, INK).rect(6, 6, 10, 5, INK).rect(7, 7, 8, 3, lit(0x8ff0b0, 150)).rect(8, 0, 14, 3, IRON[2]);
            p.done()
        }
        "levitator" => {
            let mut p = Pix::new(52, 15, Mat::Metal);
            p.poly_shade(&[(6.0, 3.0), (46.0, 3.0), (52.0, 15.0), (0.0, 15.0)], |x, y| ramp(&OLIVE, 0.88 - y as f32 * 0.045, x, y)).mat(Mat::Glass).poly_shade(&[(9.0, 4.0), (16.0, 0.0), (36.0, 0.0), (43.0, 4.0)], |_, y| lit(if y < 2 { 0xe4ffc0 } else { 0xa8e85a }, 200));
            p.mat(Mat::Metal).rect(4, 11, 44, 1, OLIVE[4]);
            p.done()
        }

        // ---- signals ---------------------------------------------------------------------
        "gate_or" => logic(&[".##...", "#..#..", "#..#..", "#..#..", ".##..."]),
        "gate_xor" => logic(&["#...#.", ".#.#..", "..#...", ".#.#..", "#...#."]),
        "delay" => logic(&["#####.", ".###..", "..#...", ".#.#..", "#####."]),
        "pulse" => logic(&["..##..", "..##..", "..##..", "..##..", "###.##"]),
        "radio" => {
            let mut p = Pix::new(26, 30, Mat::Metal);
            p.line(21, 0, 21, 12, STEEL[3]).line(22, 0, 22, 12, STEEL[1]).rect(20, 0, 4, 2, CRIMSON[3]).grad(0, 11, 26, 19, &PLUM, 0.82, 0.3, false).rect(0, 11, 26, 1, PLUM[4]).rect(0, 29, 26, 1, PLUM[0]).rect(3, 15, 10, 10, INK);
            for y in (16..25).step_by(2) {
                p.rect(4, y, 8, 1, STEEL[2]);
            }
            p.rect(16, 15, 7, 4, lit(0x8ff0b0, 170)).disc(19.5, 24.0, 2.6, 2.6, BRASS[3]).rect(0, 19, 1, 3, BRASS[3]).rect(25, 19, 1, 3, BRASS[3]);
            p.done()
        }
        "heateye" => art(&[
            "..kllllllllllk..",
            ".klmmmmmmmmmmlk.",
            "klmmmmmmm#####mk",
            "klmmmmmm#%%%***k",
            "klmmmmmm#%%****k",
            "klmmmmmm#%%%***k",
            "klmmmmmmm#####mk",
            ".klmmmmmmmmmmlk.",
            "..kllllllllllk..",
            "..BB.BB..BB.BB..",
        ]),
        "float" => {
            let mut p = Pix::new(20, 28, Mat::Wood);
            p.ball(10.0, 18.0, 10.0, 10.0, &ORANGE).rect(1, 16, 18, 4, CREAM).rect(0, 17, 20, 2, CREAM);
            p.rect(9, 0, 2, 9, STEEL[2]).rect(7, 0, 6, 4, BRASS[3]).rect(7, 0, 6, 1, BRASS[4]);
            // A weight at the bottom, so that it stands up straight in the water.
            p.mat(Mat::Metal).rect(3, 24, 14, 1, STEEL[4]).rect(4, 25, 12, 1, STEEL[3]).rect(5, 26, 10, 1, STEEL[2]).rect(7, 27, 6, 1, STEEL[1]);
            p.done()
        }
        "keys" => {
            let mut p = Pix::new(24, 20, Mat::Metal);
            p.grad(0, 6, 24, 14, &PLUM, 0.8, 0.25, false).rect(0, 19, 24, 1, PLUM[0]).rect(2, 0, 20, 15, PAPER[1]).rect(3, 0, 18, 12, CREAM).rect(3, 0, 18, 1, WHITE).rect(2, 12, 20, 3, PAPER[0]);
            p.done()
        }
        "chime" => {
            let mut p = Pix::new(38, 30, Mat::Wood);
            p.rect(2, 26, 34, 4, WOOD[1]).rect(2, 26, 34, 1, WOOD[4]).tube(2, 0, 4, 28, &WOOD, false).tube(32, 0, 4, 28, &WOOD, false).tube(2, 0, 34, 4, &WOOD, true);
            p.mat(Mat::Metal);
            for (i, (x, h)) in [(8, 21), (13, 18), (18, 15), (23, 12), (28, 9)].into_iter().enumerate() {
                p.tube(x, 3, 3, h, if i % 2 == 0 { &BRASS } else { &STEEL }, false);
            }
            p.done()
        }
        "dynamo" => {
            let mut p = Pix::new(28, 28, Mat::Metal);
            p.ball(14.0, 14.0, 14.0, 14.0, &IRON).disc(14.0, 14.0, 10.6, 10.6, INK);
            for k in 0..6 {
                let a = V2::from_ang(k as f32 * 1.0472) * 7.6;
                p.disc(14.0 + a.x, 14.0 + a.y, 2.9, 2.9, if k % 2 == 0 { ORANGE[2] } else { ORANGE[3] });
            }
            p.disc(14.0, 14.0, 4.0, 4.0, STEEL[3]).rect(13, 1, 2, 3, lit(0xffd75e, 200));
            p.done()
        }

        // ---- building parts --------------------------------------------------------------
        "wedge" => {
            let mut p = boards(80, 40, 8, true, &WOOD);
            for x in 0..80 {
                p.cut(x, 0, 1, 40 - (x + 1) / 2);
            }
            p.rim(0.68);
            for x in 0..80 {
                p.dot(x, 40 - (x + 1) / 2, WOOD[4]);
            }
            p.mat(Mat::Metal).rect(76, 3, 2, 2, STEEL[3]).rect(76, 36, 2, 2, STEEL[3]).rect(9, 37, 2, 2, STEEL[3]);
            p.done()
        }
        "stairs" => {
            let mut p = boards(80, 64, 8, true, &BROWN);
            for k in 0..4 {
                p.cut(k * 20, 0, 20, 48 - k * 16);
            }
            p.rim(0.66);
            for k in 0..4 {
                p.rect(k * 20, 48 - k * 16, 20, 4, WOOD[3]).rect(k * 20, 48 - k * 16, 20, 1, WOOD[4]).rect(k * 20, 51 - k * 16, 20, 1, WOOD[1]);
            }
            p.done()
        }
        "hatch" => {
            let mut p = Pix::new(70, 16, Mat::Metal);
            p.grad(0, 0, 70, 16, &IRON, 0.85, 0.3, false).rect(0, 0, 70, 1, IRON[4]).rect(0, 15, 70, 1, IRON[0]).rect(66, 0, 4, 16, STEEL[2]).rect(66, 0, 4, 1, STEEL[4]).rect(8, 5, 52, 6, INK);
            for x in (9..58).step_by(8) {
                p.poly(&[(x as f32, 11.0), (x as f32 + 4.0, 5.0), (x as f32 + 8.0, 5.0), (x as f32 + 4.0, 11.0)], BRASS[3]);
            }
            p.done()
        }
        "hatch_panel" => {
            let mut p = Pix::new(68, 8, Mat::Metal);
            p.grad(0, 0, 68, 8, &STEEL, 0.9, 0.3, false).rect(0, 0, 68, 1, STEEL[4]).rect(0, 7, 68, 1, STEEL[0]).rect(65, 0, 3, 8, RUBBER[2]);
            for x in (6..62).step_by(14) {
                p.dot(x, 3, STEEL[0]).dot(x, 4, STEEL[4]);
            }
            p.done()
        }
        "window" => {
            let mut p = Pix::new(48, 58, Mat::Wood);
            p.tube(0, 0, 48, 5, &WOOD, true).tube(0, 52, 48, 6, &WOOD, true).tube(0, 4, 5, 50, &WOOD, false).tube(43, 4, 5, 50, &WOOD, false);
            glass(&mut p, 5, 5, 38, 47);
            p.mat(Mat::Wood).tube(22, 5, 4, 47, &WOOD, false).tube(5, 26, 38, 4, &WOOD, true);
            p.done()
        }
        "ladder" => {
            let mut p = Pix::new(24, 118, Mat::Wood);
            for y in (8..116).step_by(15) {
                p.tube(3, y, 18, 4, &TAN, true);
            }
            p.tube(0, 0, 4, 118, &WOOD, false).tube(20, 0, 4, 118, &WOOD, false);
            p.done()
        }
        "brickwall" => brickwork(64, 63, &BRICK, 4).rim(0.78).done(),
        "armour" => {
            let mut p = Pix::new(14, 80, Mat::Heavy);
            p.grad(0, 0, 14, 80, &STEEL, 0.75, 0.25, true).grain(0.08).rect(0, 0, 1, 80, STEEL[4]).rect(13, 0, 1, 80, STEEL[0]).rect(0, 0, 14, 1, STEEL[4]);
            for y in [5, 28, 50, 73] {
                p.disc(4.0, y as f32 + 0.5, 1.6, 1.6, STEEL[4]).disc(10.0, y as f32 + 0.5, 1.6, 1.6, STEEL[4]).dot(4, y + 1, STEEL[1]).dot(10, y + 1, STEEL[1]);
            }
            p.done()
        }
        "glassblock" => {
            let mut p = Pix::new(32, 32, Mat::Glass);
            p.grad(0, 0, 32, 32, &GLASS, 0.75, 0.35, false).rect(0, 0, 32, 1, GLASS[4]).rect(0, 0, 1, 32, GLASS[4]).rect(31, 0, 1, 32, GLASS[0]).rect(0, 31, 32, 1, GLASS[0]);
            for y in 5..27 {
                for x in 5..27 {
                    let wave = ((x as f32 * 0.7).sin() + (y as f32 * 0.6 + x as f32 * 0.15).sin()) * 0.22;
                    p.dot(x, y, ramp(&GLASS, 0.6 + wave, x, y));
                }
            }
            p.rect(5, 4, 22, 1, GLASS[1]).rect(4, 5, 1, 22, GLASS[1]).rect(5, 27, 22, 1, GLASS[4]).rect(27, 5, 1, 22, GLASS[4]);
            p.done()
        }
        "tank" => {
            let mut p = Pix::new(92, 54, Mat::Glass);
            for (x, w) in [(0, 5), (87, 5)] {
                p.rect(x, 0, w, 54, GLASS[2]).rect(x, 0, 1, 54, GLASS[4]).rect(x + w - 1, 0, 1, 54, GLASS[1]).rect(x + 2, 8, 1, 16, GLASS[4]);
            }
            p.rect(0, 48, 92, 6, GLASS[2]).rect(5, 48, 82, 1, GLASS[4]).rect(0, 53, 92, 1, GLASS[0]).rect(0, 0, 5, 2, GLASS[4]).rect(87, 0, 5, 2, GLASS[4]);
            p.done()
        }
        "vat" => {
            let mut p = Pix::new(108, 62, Mat::Metal);
            for (x, flip) in [(0, false), (101, true)] {
                p.grad(x, 0, 7, 62, &IRON, if flip { 0.5 } else { 0.85 }, if flip { 0.2 } else { 0.45 }, true);
            }
            p.grad(0, 54, 108, 8, &IRON, 0.7, 0.15, false).rect(7, 54, 94, 1, IRON[4]).rect(0, 0, 9, 3, STEEL[3]).rect(99, 0, 9, 3, STEEL[3]).rect(0, 0, 9, 1, STEEL[4]).rect(99, 0, 9, 1, STEEL[4]);
            for y in [12, 28, 44] {
                p.dot(3, y, STEEL[4]).dot(104, y, STEEL[4]);
            }
            for x in (8..104).step_by(13) {
                p.dot(x, 58, STEEL[3]);
            }
            p.done()
        }
        "pipe" | "pipe_low" => {
            let mut p = Pix::new(100, 7, Mat::Metal);
            p.tube(0, 1, 100, 5, &STEEL, true);
            for x in [0, 94] {
                p.rect(x, 0, 6, 7, STEEL[1]).rect(x, 0, 6, 1, STEEL[4]).dot(x + 2, 3, STEEL[4]);
            }
            p.done()
        }
        "funnel" => {
            let mut p = Pix::new(38, 50, Mat::Metal);
            p.poly_shade(&[(0.0, 0.0), (6.0, 0.0), (36.0, 30.0), (36.0, 50.0), (31.0, 50.0), (31.0, 33.0), (0.0, 3.0)], |x, y| ramp(&BRASS, 0.95 - (x as f32 - y as f32 + 6.0).abs() * 0.05 - y as f32 * 0.004, x, y));
            p.rect(0, 0, 7, 2, BRASS[4]).rect(30, 47, 7, 3, BRASS[1]);
            p.done()
        }
        "fence" => {
            let mut p = Pix::new(92, 44, Mat::Wood);
            p.tube(0, 12, 92, 5, &WOOD, true).tube(0, 31, 92, 5, &WOOD, true);
            for x in [4, 27, 50, 73] {
                p.tube(x, 3, 14, 41, &TAN, false).poly_shade(&[(x as f32, 4.0), (x as f32 + 7.0, -1.0), (x as f32 + 14.0, 4.0)], |a, b| ramp(&TAN, 0.85 - (a - x) as f32 * 0.03, a, b)).dot(x + 6, 14, STEEL[1]).dot(x + 6, 33, STEEL[1]);
            }
            p.done()
        }
        "scaffold" => {
            let mut p = Pix::new(84, 84, Mat::Metal);
            p.tube(2, 5, 5, 79, &STEEL, false).tube(77, 5, 5, 79, &STEEL, false).tube(4, 50, 76, 4, &STEEL, true);
            for (x, s) in [(7, 1), (76, -1)] {
                for k in 0..14 {
                    p.rect(if s > 0 { x } else { x - (13 - k) }, 6 + k, 14 - k, 1, if k == 0 { STEEL[1] } else { STEEL[2] });
                }
            }
            p.rect(0, 82, 9, 2, IRON[2]).rect(75, 82, 9, 2, IRON[2]);
            p.mat(Mat::Wood).tube(0, 0, 84, 6, &WOOD, true).rect(27, 1, 1, 5, WOOD[1]).rect(56, 1, 1, 5, WOOD[1]);
            p.done()
        }
        "column" => {
            let mut p = Pix::new(30, 128, Mat::Stone);
            p.tube(5, 10, 20, 108, &STONE, false);
            for x in [8, 12, 16, 20] {
                p.rect(x, 14, 1, 100, STONE[1]).rect(x + 1, 14, 1, 100, STONE[4]);
            }
            p.rect(0, 0, 30, 6, STONE[3]).rect(0, 0, 30, 1, STONE[4]).rect(0, 5, 30, 1, STONE[1]).rect(2, 6, 26, 5, STONE[2]).rect(2, 10, 26, 1, STONE[1]).rect(2, 117, 26, 5, STONE[3]).rect(2, 117, 26, 1, STONE[4]).rect(0, 122, 30, 6, STONE[2]).rect(0, 122, 30, 1, STONE[4]).grain(0.08);
            p.done()
        }
        "arch" => {
            let mut p = Pix::new(112, 99, Mat::Stone);
            p.rect(0, 0, 112, 99, STONE[2]);
            for y in 0..99 {
                for x in 0..112 {
                    let (u, v) = (x as f32 + 0.5 - 56.0, y as f32 + 0.5 - 58.0);
                    let r = if v > 0.0 { u.abs() } else { u.span(v) };
                    let c = if r < 38.0 {
                        0
                    } else if r < 51.0 && v <= 0.0 {
                        // Wedge stones around the opening.
                        let a = (v.atan2(u) + std::f32::consts::PI) / std::f32::consts::PI * 9.0;
                        if a.fract() < 0.07 { STONE[0] } else { ramp(&STONE, 0.72 + hash2(a as i32, 0, 5) * 0.2 - (r - 38.0) * 0.012, x, y) }
                    } else {
                        let row = y / 9;
                        let sx = x + (row % 2) * 9;
                        if y % 9 == 8 || sx % 18 == 17 { STONE[1] } else { ramp(&STONE, 0.5 + hash2(sx / 18, row, 6) * 0.2, x, y) }
                    };
                    if c == 0 { p.cut(x, y, 1, 1) } else { p.dot(x, y, c) };
                }
            }
            p.rect(0, 0, 112, 2, STONE[4]);
            p.done()
        }
        "roof" => {
            let mut p = Pix::new(124, 46, Mat::Wood);
            p.poly_shade(&[(62.0, 6.0), (116.0, 46.0), (8.0, 46.0)], |x, y| {
                let k = x % 9;
                ramp(&WOOD, if k == 0 { 0.1 } else { 0.42 + hash2(x / 9, 0, 3) * 0.2 }, x, y)
            });
            p.mat(Mat::Stone);
            for (s, x0) in [(1.0, 62.0), (-1.0, 62.0)] {
                p.poly_shade(&[(x0, 0.0), (x0 + 62.0 * s, 45.5), (x0 + 52.0 * s, 46.0), (x0, 9.0)], |x, y| {
                    let row = y / 5;
                    if y % 5 == 4 || (x + row * 4) % 9 == 0 { RED_ROOF[0] } else { ramp(&RED_ROOF, if y % 5 == 0 { 0.95 } else { 0.55 + hash2(x / 9, row, 8) * 0.2 }, x, y) }
                });
            }
            p.rect(58, 0, 8, 4, RED_ROOF[3]).rect(58, 0, 8, 1, RED_ROOF[4]);
            p.mat(Mat::Glass).disc(62.0, 28.0, 7.0, 7.0, GLASS[2]).disc(60.0, 26.0, 2.0, 2.0, GLASS[4]);
            p.done()
        }
        "bridge" => {
            let mut p = boards(24, 8, 8, true, &WOOD);
            p.rim(0.7);
            p.mat(Mat::Cloth).rect(3, 0, 3, 8, TAN[2]).rect(18, 0, 3, 8, TAN[2]).rect(3, 0, 3, 1, TAN[4]).rect(18, 0, 3, 1, TAN[4]);
            p.done()
        }
        "chain" => art(&[
            "..dddddddddd..",
            ".dccccccccccb.",
            "dccb......cccb",
            "dcb........ccb",
            "dccb......cccb",
            ".cccccccccccb.",
            "..bbbbbbbbbb..",
        ]),
        "ring" => {
            let mut p = Pix::new(72, 72, Mat::Stone);
            p.shade_disc(36.0, 36.0, 36.0, 36.0, |u, v, (x, y)| ramp(&STONE, 0.72 - (u + v) * 0.22 + (noise2(x as f32 * 0.3, y as f32 * 0.3, 4) - 0.5) * 0.3, x, y)).disc(36.0, 36.0, 27.5, 27.5, STONE[0]);
            for y in 0..72 {
                for x in 0..72 {
                    if (x as f32 + 0.5 - 36.0).span(y as f32 + 0.5 - 36.0) < 26.5 {
                        p.cut(x, y, 1, 1);
                    }
                }
            }
            p.done()
        }
        "domino" => {
            let mut p = Pix::new(10, 40, Mat::Wood);
            p.rect(0, 0, 10, 40, 0x2b2734).rect(0, 0, 10, 1, 0x5a5468).rect(0, 0, 1, 40, 0x4a4458).rect(9, 0, 1, 40, INK).rect(1, 19, 8, 1, BRASS[3]);
            for (x, y) in [(2, 3), (6, 3), (2, 9), (6, 9), (2, 14), (6, 14), (4, 28)] {
                p.rect(x, y, 2, 2, CREAM);
            }
            p.done()
        }

        // ---- furniture and vehicles ------------------------------------------------------
        "umbrella" => {
            let mut p = Pix::new(60, 52, Mat::Cloth);
            for y in 2..22 {
                for x in 0..60 {
                    let (u, v) = ((x as f32 + 0.5 - 30.0) / 30.0, (y as f32 + 0.5 - 22.0) / 20.0);
                    // Scalloped along the lower edge.
                    let low = 0.12 + ((x as f32 + 0.5) / 12.0 * std::f32::consts::PI).sin().abs() * 0.16;
                    let r = u.span(v);
                    if r < 1.0 && r > 0.82 || (r < 1.0 && -v > low && -v > 0.55 - (1.0 - u.abs()) * 0.2) {
                        let seg = ((u + 1.0) * 2.5) as i32;
                        p.dot(x, y, if seg % 2 == 0 { ramp(&CRIMSON, 0.85 - (u + 0.2).abs() * 0.4, x, y) } else { ramp(&PAPER, 0.95 - (u + 0.2).abs() * 0.4, x, y) });
                    }
                }
            }
            p.mat(Mat::Metal).rect(29, 0, 2, 46, STEEL[2]).rect(29, 0, 1, 46, STEEL[4]);
            p.mat(Mat::Wood).rect(29, 42, 3, 8, BROWN[2]).rect(24, 49, 7, 3, BROWN[2]).rect(23, 45, 3, 6, BROWN[3]);
            p.done()
        }
        "jar" => {
            let mut p = Pix::new(20, 27, Mat::Glass);
            p.rect(1, 6, 18, 21, GLASS[2]).rect(1, 6, 1, 20, GLASS[4]).rect(18, 6, 1, 20, GLASS[1]).rect(1, 26, 18, 1, GLASS[0]).rect(3, 4, 14, 3, GLASS[3]).cut(1, 6, 1, 1).cut(18, 6, 1, 1).cut(1, 26, 1, 1).cut(18, 26, 1, 1);
            p.mat(Mat::Metal).rect(2, 0, 16, 5, CRIMSON[2]).rect(2, 0, 16, 1, CRIMSON[4]).rect(2, 4, 16, 1, CRIMSON[1]);
            p.done()
        }
        "cannonball" => {
            let mut p = Pix::new(16, 16, Mat::Heavy);
            p.ball(8.0, 8.0, 8.0, 8.0, &IRON).rect(4, 4, 3, 2, IRON[4]);
            p.done()
        }
        "wrecker" => {
            let mut p = Pix::new(42, 42, Mat::Heavy);
            p.ball(21.0, 21.0, 21.0, 21.0, &IRON).rect(1, 19, 40, 4, IRON[1]).rect(1, 19, 40, 1, IRON[4]);
            for x in [6, 14, 22, 30, 36] {
                p.dot(x, 21, STEEL[3]);
            }
            p.rect(17, 0, 8, 4, IRON[2]);
            p.done()
        }
        "streetlamp" => {
            let mut p = Pix::new(40, 142, Mat::Metal);
            p.tube(6, 8, 5, 126, &IRON, false).rect(3, 128, 11, 8, IRON[2]).rect(3, 128, 11, 1, IRON[4]).rect(0, 135, 17, 7, IRON[2]).rect(0, 135, 17, 1, IRON[4]).rect(4, 40, 9, 2, IRON[1]).rect(7, 2, 24, 4, IRON[2]).rect(7, 2, 24, 1, IRON[4]).rect(6, 3, 4, 7, IRON[2]).rect(24, 3, 16, 5, IRON[1]).rect(24, 3, 16, 1, IRON[3]);
            p.mat(Mat::Glass).rect(26, 8, 12, 4, GLASS[3]).rect(28, 12, 8, 1, GLASS[2]);
            p.done()
        }
        "piano" => {
            let mut p = Pix::new(84, 66, Mat::Wood);
            p.grad(0, 0, 84, 58, &BROWN, 0.62, 0.28, false).rect(0, 0, 84, 3, BROWN[3]).rect(0, 0, 84, 1, BROWN[4]).rect(5, 7, 74, 16, BROWN[1]).rect(6, 8, 72, 1, BROWN[0]).rect(32, 9, 20, 13, BROWN[2]).rect(5, 38, 74, 17, BROWN[1]).rect(0, 58, 9, 8, BROWN[1]).rect(75, 58, 9, 8, BROWN[1]);
            p.rect(0, 25, 84, 10, BROWN[0]);
            p.mat(Mat::Paper).rect(3, 27, 78, 6, CREAM);
            for (i, x) in (3..81).step_by(4).enumerate() {
                p.rect(x, 27, 1, 6, PAPER[1]);
                if !matches!(i % 7, 2 | 6) {
                    p.rect(x + 3, 27, 2, 3, INK);
                }
            }
            p.mat(Mat::Paper).rect(35, 10, 14, 10, WHITE).rect(37, 12, 10, 1, PAPER[0]).rect(37, 14, 10, 1, PAPER[0]).rect(37, 16, 7, 1, PAPER[0]);
            p.mat(Mat::Metal).rect(37, 55, 3, 3, BRASS[3]).rect(44, 55, 3, 3, BRASS[3]);
            p.done()
        }
        "sofa" => {
            let mut p = Pix::new(96, 46, Mat::Cloth);
            p.grad(8, 0, 80, 30, &TEAL, 0.85, 0.45, false).rect(8, 0, 80, 1, TEAL[4]).rect(47, 2, 1, 22, TEAL[1]).ball(8.0, 18.0, 8.0, 9.0, &TEAL).ball(88.0, 18.0, 8.0, 9.0, &TEAL).grad(0, 18, 14, 22, &TEAL, 0.75, 0.35, false).grad(82, 18, 14, 22, &TEAL, 0.65, 0.3, false).grad(14, 23, 33, 10, &TEAL, 0.98, 0.65, false).grad(48, 23, 34, 10, &TEAL, 0.98, 0.65, false).rect(47, 23, 1, 10, TEAL[0]).grad(14, 33, 68, 8, &TEAL, 0.5, 0.25, false);
            p.mat(Mat::Wood).rect(4, 40, 6, 6, BROWN[2]).rect(86, 40, 6, 6, BROWN[2]);
            p.done()
        }
        "fridge" => {
            let mut p = Pix::new(38, 80, Mat::Metal);
            p.grad(0, 0, 38, 78, &PAPER, 0.98, 0.72, true).rect(0, 0, 38, 1, WHITE).rect(37, 0, 1, 78, PAPER[1]).rect(0, 26, 38, 2, PAPER[0]).rect(3, 8, 3, 13, STEEL[2]).rect(3, 8, 1, 13, STEEL[4]).rect(3, 33, 3, 18, STEEL[2]).rect(3, 33, 1, 18, STEEL[4]).rect(2, 78, 6, 2, INK).rect(30, 78, 6, 2, INK).rect(24, 34, 7, 6, 0xffd75e).rect(26, 36, 3, 2, CRIMSON[2]).rect(20, 43, 9, 11, CREAM).rect(21, 45, 7, 1, PAPER[0]).rect(21, 47, 6, 1, PAPER[0]);
            p.done()
        }
        "safe" => {
            let mut p = Pix::new(48, 50, Mat::Heavy);
            p.grad(0, 0, 48, 46, &IRON, 0.8, 0.35, false).rect(0, 0, 48, 1, IRON[4]).rect(0, 45, 48, 1, IRON[0]).rect(5, 5, 38, 36, IRON[0]).grad(6, 6, 36, 34, &IRON, 0.9, 0.5, false).rect(3, 46, 9, 4, IRON[1]).rect(36, 46, 9, 4, IRON[1]).ball(28.0, 20.0, 8.0, 8.0, &STEEL).disc(28.0, 20.0, 2.0, 2.0, IRON[0]).rect(27, 13, 2, 3, CRIMSON[3]).rect(11, 18, 8, 3, BRASS[3]).rect(11, 18, 8, 1, BRASS[4]).rect(13, 15, 3, 9, BRASS[2]).rect(12, 32, 22, 3, BRASS[1]);
            p.done()
        }
        "bathtub" => {
            let mut p = Pix::new(92, 42, Mat::Heavy);
            let white = [0x8f94a8, 0xb9bfd0, 0xd6dbe6, 0xeceff5, 0xffffff];
            for y in 0..34 {
                // Two sides that lean in towards the bottom.
                let l = (y as f32 * 0.24) as i32;
                let bottom = y >= 27;
                p.rect(l, y, if bottom { 92 - l * 2 } else { 7 }, 1, if y < 2 { white[4] } else { white[if bottom { 2 } else { 3 }] });
                if !bottom {
                    p.rect(92 - l - 7, y, 7, 1, if y < 2 { white[4] } else { white[1] });
                }
            }
            p.rect(0, 0, 11, 4, white[4]).rect(81, 0, 11, 4, white[3]).rect(8, 33, 76, 1, white[0]);
            p.mat(Mat::Metal).ball(20.0, 37.5, 4.5, 4.5, &BRASS).ball(72.0, 37.5, 4.5, 4.5, &BRASS);
            p.done()
        }
        "boat" => {
            let mut p = Pix::new(140, 34, Mat::Wood);
            for y in 0..34 {
                let bow = ((33 - y) as f32 / 33.0).powf(0.8);
                let (x0, x1) = (12.0 - bow * 8.0, 118.0 + bow * 22.0);
                let bottom = y >= 25;
                let c = |x: i32| if y % 8 == 7 { BROWN[0] } else { ramp(&BROWN, 0.72 - (y % 8) as f32 * 0.05 + (noise2(x as f32 * 0.1, y as f32, 5) - 0.5) * 0.3, x, y) };
                for x in x0 as i32..x1 as i32 {
                    let side = (x as f32) < x0 + 6.0 || (x as f32) > x1 - 9.0;
                    if bottom || side {
                        p.dot(x, y, if y < 3 { WOOD[4 - y as usize] } else { c(x) });
                    }
                }
            }
            p.rect(9, 12, 26, 4, WOOD[3]).rect(9, 12, 26, 1, WOOD[4]).rect(30, 16, 4, 10, WOOD[1]);
            p.done()
        }
        "tractor" => {
            let mut p = Pix::new(118, 66, Mat::Metal);
            // Cab, bonnet, exhaust.
            p.rect(12, 0, 50, 5, CRIMSON[2]).rect(12, 0, 50, 1, CRIMSON[4]).rect(14, 5, 4, 28, CRIMSON[1]).rect(54, 5, 4, 28, CRIMSON[2]).grad(8, 30, 52, 24, &CRIMSON, 0.8, 0.35, false).grad(58, 24, 56, 26, &CRIMSON, 0.9, 0.35, false).rect(58, 24, 56, 2, CRIMSON[4]).rect(112, 26, 4, 22, IRON[1]).rect(84, 4, 4, 20, IRON[2]).rect(83, 3, 6, 3, IRON[1]);
            for x in (66..106).step_by(8) {
                p.rect(x, 31, 5, 9, CRIMSON[0]).rect(x, 31, 5, 1, CRIMSON[3]);
            }
            p.rect(114, 30, 4, 7, lit(0xffe9a8, 170)).rect(60, 44, 56, 8, IRON[2]).rect(60, 44, 56, 1, IRON[4]).rect(20, 50, 44, 6, IRON[2]).rect(28, 24, 14, 6, RUBBER[2]).rect(24, 14, 5, 16, RUBBER[2]).rect(49, 20, 2, 11, IRON[3]).rect(45, 19, 8, 2, IRON[1]);
            glass(&mut p, 18, 5, 36, 25);
            p.mat(Mat::Cloth).rect(26, 24, 15, 6, RUBBER[1]).rect(23, 13, 5, 17, RUBBER[2]);
            for x in 0..118 {
                p.cut(x, 56, 1, 10);
            }
            p.done()
        }
        "wheel_huge" => {
            let mut p = Pix::new(52, 52, Mat::Rubber);
            p.ball(26.0, 26.0, 26.0, 26.0, &RUBBER);
            for k in 0..18 {
                let a = V2::from_ang(k as f32 * 0.349);
                p.line((26.0 + a.x * 20.0) as i32, (26.0 + a.y * 20.0) as i32, (26.0 + a.x * 24.5 + a.y * 4.0) as i32, (26.0 + a.y * 24.5 - a.x * 4.0) as i32, RUBBER[0]);
            }
            p.mat(Mat::Metal).ball(26.0, 26.0, 15.0, 15.0, &STRAW);
            for k in 0..6 {
                let a = V2::from_ang(k as f32 * 1.0472) * 9.5;
                p.disc(26.0 + a.x, 26.0 + a.y, 2.2, 2.2, STRAW[0]);
            }
            p.disc(26.0, 26.0, 3.4, 3.4, IRON[2]);
            p.done()
        }

        // ---- shots -----------------------------------------------------------------------
        "shot_steel" => syringe(0xa9b4cc),
        "shot_float" => syringe(0xe6d6ff),
        _ => return None,
    })
}