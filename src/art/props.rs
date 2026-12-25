//! Every object in the shed, drawn in code. Things that have a front face right.

use crate::gfx::pix::pal::*;
use crate::gfx::pix::*;
use crate::math::*;

/// One letter = one painted material, so small things can be typed as text.
fn ink(ch: u8) -> Option<(u32, Mat)> {
    let r = |base: u8, ramp: &[u32; 5], m: Mat| Some((ramp[(ch - base) as usize], m));
    match ch {
        b'a'..=b'e' => r(b'a', &STEEL, Mat::Metal),
        b'f'..=b'j' => r(b'f', &WOOD, Mat::Wood),
        b'k'..=b'o' => r(b'k', &IRON, Mat::Metal),
        b'p'..=b't' => r(b'p', &BRASS, Mat::Metal),
        b'u'..=b'y' => r(b'u', &RUBBER, Mat::Rubber),
        b'A'..=b'E' => r(b'A', &CRIMSON, Mat::Metal),
        b'F'..=b'J' => r(b'F', &GREEN, Mat::Metal),
        b'K'..=b'O' => r(b'K', &CLOTH, Mat::Cloth),
        b'P'..=b'T' => r(b'P', &TEAL, Mat::Metal),
        b'U'..=b'Y' => r(b'U', &PLUM, Mat::Cloth),
        b'0'..=b'4' => r(b'0', &STONE, Mat::Stone),
        b'5'..=b'9' => r(b'5', &GLASS, Mat::Glass),
        b'*' => Some((lit(GLOW, 255), Mat::Metal)),
        b'!' => Some((lit(0xff4a3a, 255), Mat::Metal)),
        b'~' => Some((lit(0x7af0e0, 255), Mat::Metal)),
        b'+' => Some((WHITE, Mat::Paper)),
        b'#' => Some((INK, Mat::Metal)),
        b'$' => Some((ORANGE[2], Mat::Metal)),
        b'%' => Some((ORANGE[3], Mat::Metal)),
        b'&' => Some((ORANGE[1], Mat::Metal)),
        _ => None,
    }
}

pub(super) fn art(rows: &[&str]) -> Sprite {
    let w = rows.iter().map(|r| r.len()).max().unwrap_or(1) as i32;
    let mut s = Sprite::new(w, rows.len() as i32);
    for (y, r) in rows.iter().enumerate() {
        for (x, ch) in r.bytes().enumerate() {
            if let Some((c, m)) = ink(ch) {
                s.put(x as i32, y as i32, c, m);
            }
        }
    }
    s
}

/// Text art borrows its colours from metal and wood. This is for things made of something else.
pub(super) fn made_of(m: Mat, mut s: Sprite) -> Sprite {
    s.mat.iter_mut().filter(|x| **x != 0).for_each(|x| *x = m as u8);
    s
}

/// Boards with grain. `lying` boards run left to right.
pub(super) fn boards(w: i32, h: i32, size: i32, lying: bool, r: &[u32; 5]) -> Pix {
    let mut p = Pix::new(w, h, Mat::Wood);
    for y in 0..h {
        for x in 0..w {
            let (along, across) = if lying { (x, y) } else { (y, x) };
            let (n, k) = (across / size, across % size);
            let g = noise2(along as f32 * 0.16 + n as f32 * 9.0, across as f32 * 0.8, 3);
            let mut t = 0.46 + hash2(n, 0, 7) * 0.16 + (g - 0.5) * 0.4;
            if k == 0 {
                t += 0.14;
            }
            if k == size - 1 && size > 1 {
                t = 0.08;
            }
            p.dot(x, y, ramp(r, t, x, y));
        }
    }
    p
}

pub(super) fn metal_box(w: i32, h: i32, r: &[u32; 5]) -> Pix {
    let mut p = Pix::new(w, h, Mat::Metal);
    p.grad(0, 0, w, h, r, 0.72, 0.38, false).grain(0.06);
    p.rect(0, 0, w, 1, r[4]).rect(0, h - 1, w, 1, r[0]).rect(0, 1, 1, h - 2, r[3]).rect(w - 1, 1, 1, h - 2, r[1]);
    p
}

pub(super) fn wheel(d: i32, tyre: i32, hub: &[u32; 5]) -> Sprite {
    let mut p = Pix::new(d, d, Mat::Rubber);
    let c = d as f32 / 2.0;
    p.ball(c, c, c, c, &RUBBER);
    p.mat(Mat::Metal).ball(c, c, c - tyre as f32, c - tyre as f32, hub);
    // Spokes make rotation easy to read.
    for k in 0..5 {
        let a = V2::from_ang(k as f32 * 1.2566) * (c - tyre as f32 - 1.0);
        p.line(c as i32, c as i32, (c + a.x) as i32, (c + a.y) as i32, hub[1]);
    }
    p.disc(c, c, 2.0, 2.0, hub[4]);
    p.mat(Mat::Rubber).rim(0.6);
    for k in 0..12 {
        let a = V2::from_ang(k as f32 * 0.5236) * (c - 0.6);
        p.dot((c + a.x) as i32, (c + a.y) as i32, RUBBER[3]);
    }
    p.done()
}

pub(super) fn syringe(c: u32) -> Sprite {
    let mut s = art(&[
        "c...6666666666........",
        "c..67777777777dc......",
        "ccc78888888888edccdddd",
        "c..67777777777dc......",
        "b...6666666666........",
    ]);
    for x in 6..13 {
        for y in 1..4 {
            s.put(x, y, mix(c, 0xffffff, if y == 1 { 0.35 } else { 0.0 }) & 0xff_ffff | 90 << 24, Mat::Glass);
        }
    }
    s
}

pub(super) fn logic(label: &[&str]) -> Sprite {
    let mut p = metal_box(15, 13, &PLUM);
    p.rect(2, 2, 11, 9, 0x1d1730);
    p.art(4, 3, &[('#', lit(0x8ff0b0, 200))], label);
    p.rect(0, 5, 1, 3, BRASS[3]).rect(14, 5, 1, 3, BRASS[3]);
    p.done()
}

pub fn draw(key: &str) -> Sprite {
    match key {
        // ---- sharp and blunt -------------------------------------------------------------
        "knife" => art(&[
            ".......ddddddddddddd..",
            "gggggkeeeeeeeeeeeeeeed",
            "hihihkddddddddddddddd.",
            "ffffgkccccccccccccc...",
            "......bbbbbbbbbb......",
        ]),
        "machete" => {
            let mut p = Pix::new(38, 9, Mat::Metal);
            p.poly_shade(&[(9.0, 2.0), (31.0, 0.0), (37.5, 3.0), (34.0, 8.5), (9.0, 6.0)], |x, y| if y < 2 { STEEL[4] } else { ramp(&STEEL, 0.75 - y as f32 * 0.06, x, y) });
            p.line(9, 6, 34, 8, STEEL[4]);
            p.mat(Mat::Wood).tube(0, 2, 10, 5, &WOOD, true).dot(3, 4, BRASS[3]).dot(7, 4, BRASS[3]);
            p.done()
        }
        "sickle" => {
            let mut p = Pix::new(26, 26, Mat::Metal);
            for y in 0..26 {
                for x in 0..26 {
                    let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
                    // A crescent that grows out of the handle and thins towards its point.
                    let (dx, dy) = (fx - 14.0, fy - 10.5);
                    let (r, a) = (dx.span(dy), dy.atan2(dx));
                    let along = (0.75 - a).rem_euclid(std::f32::consts::TAU) / 4.9;
                    let thick = 0.9 + (along.min(1.0) * std::f32::consts::PI).sin() * 2.4;
                    if along <= 1.0 && r < 10.5 && r > 10.5 - thick {
                        p.dot(x, y, if r < 11.3 - thick { STEEL[4] } else { STEEL[2] });
                    }
                }
            }
            p.mat(Mat::Wood);
            for k in 0..9 {
                p.rect(k, 25 - k, 3, 1, WOOD[2 + (k & 1) as usize]).rect(k + 1, 24 - k, 2, 1, WOOD[1]);
            }
            p.done()
        }
        "pitchfork" => {
            let mut p = Pix::new(62, 13, Mat::Wood);
            p.tube(0, 5, 42, 3, &WOOD, true);
            p.mat(Mat::Metal).rect(41, 4, 5, 5, STEEL[1]).rect(45, 0, 2, 13, STEEL[2]);
            for y in [0, 4, 8, 12] {
                p.rect(46, y, 14, 1, STEEL[3]).rect(60, y, 2, 1, STEEL[4]);
            }
            p.done()
        }
        "stake" => {
            let mut p = Pix::new(54, 5, Mat::Wood);
            p.tube(0, 0, 46, 5, &WOOD, true).poly_shade(&[(46.0, 0.0), (54.0, 2.5), (46.0, 5.0)], |_, y| WOOD[4 - (y as usize) / 2]);
            for x in [9, 21, 34] {
                p.dot(x, 1, WOOD[0]).dot(x + 1, 2, WOOD[0]);
            }
            p.done()
        }
        "hatchet" => {
            let mut p = Pix::new(26, 14, Mat::Wood);
            p.tube(0, 3, 25, 3, &WOOD, true);
            p.mat(Mat::Metal).poly_shade(&[(17.0, 1.0), (24.0, 1.0), (24.5, 7.0), (26.0, 13.5), (14.0, 13.5), (17.0, 7.0)], |x, y| if y >= 12 { STEEL[4] } else { ramp(&STEEL, 0.62 - y as f32 * 0.03, x, y) });
            p.done()
        }
        "scythe" => {
            let mut p = Pix::new(60, 26, Mat::Wood);
            p.tube(0, 3, 54, 3, &WOOD, true).rect(16, 6, 2, 5, WOOD[2]).rect(30, 6, 2, 5, WOOD[2]);
            p.mat(Mat::Metal);
            for x in 22..58 {
                let t = (x - 22) as f32 / 36.0;
                let y = 25.0 - (t * 1.5708).sin() * 21.0;
                let thick = (t * 6.0) as i32 + 1;
                for j in 0..thick {
                    p.dot(x, y as i32 + j, if j == thick - 1 { STEEL[4] } else { STEEL[2] });
                }
            }
            p.rect(53, 1, 5, 7, IRON[2]);
            p.done()
        }
        "rake" => {
            let mut p = Pix::new(60, 12, Mat::Wood);
            p.tube(0, 9, 56, 3, &WOOD, true);
            p.mat(Mat::Metal).rect(56, 8, 4, 4, CRIMSON[2]);
            p.rect(57, 0, 3, 9, STEEL[2]).rect(57, 0, 1, 9, STEEL[3]).dot(58, 0, STEEL[4]);
            p.done()
        }
        "shovel" => {
            let mut p = Pix::new(60, 11, Mat::Wood);
            p.tube(4, 4, 40, 3, &WOOD, true).rect(0, 2, 4, 7, WOOD[1]).rect(1, 4, 2, 3, WOOD[3]);
            p.mat(Mat::Metal).poly_shade(&[(42.0, 1.0), (54.0, 0.5), (60.0, 5.5), (54.0, 10.5), (42.0, 10.0)], |x, y| ramp(&STEEL, 0.85 - (y as f32 - 3.0).abs() * 0.09, x, y));
            p.done()
        }
        "mallet" => {
            let mut p = Pix::new(42, 17, Mat::Wood);
            p.tube(0, 7, 34, 3, &WOOD, true).tube(32, 0, 10, 17, &WOOD, false).rect(32, 2, 10, 2, CRIMSON[2]).rect(32, 13, 10, 2, CRIMSON[2]).rim(0.75);
            p.done()
        }
        "sledge" => {
            let mut p = Pix::new(46, 20, Mat::Wood);
            p.tube(0, 8, 36, 4, &WOOD, true);
            p.mat(Mat::Heavy).tube(34, 0, 12, 20, &IRON, false).rect(34, 0, 12, 1, IRON[4]).rect(34, 19, 12, 1, IRON[0]).rect(34, 3, 12, 1, IRON[1]).rect(34, 16, 12, 1, IRON[1]);
            p.done()
        }
        "bat" => {
            let mut p = Pix::new(40, 7, Mat::Wood);
            p.poly_shade(&[(0.0, 2.0), (14.0, 2.0), (26.0, 0.0), (39.0, 0.0), (40.0, 3.5), (39.0, 7.0), (26.0, 7.0), (14.0, 5.0), (0.0, 5.0)], |x, y| ramp(&TAN, 0.95 - (y as f32 - 2.0).abs() * 0.14, x, y));
            for x in (2..12).step_by(2) {
                p.rect(x, 2, 1, 3, PLUM[1]);
            }
            p.rect(0, 1, 1, 5, WOOD[1]);
            p.done()
        }
        "pan" => {
            let mut p = Pix::new(36, 7, Mat::Heavy);
            p.poly_shade(&[(15.0, 0.0), (36.0, 0.0), (34.0, 7.0), (17.0, 7.0)], |x, y| if y == 0 { IRON[4] } else { ramp(&IRON, 0.55 - y as f32 * 0.05, x, y) });
            p.mat(Mat::Wood).tube(0, 0, 16, 3, &WOOD, true).dot(1, 1, INK);
            p.done()
        }
        "chainsaw" => {
            let mut p = Pix::new(50, 17, Mat::Metal);
            p.tube(20, 6, 29, 7, &STEEL, true).rect(21, 9, 27, 1, STEEL[1]);
            for x in 20..49 {
                let c = if x % 3 == 0 { STEEL[4] } else { IRON[1] };
                p.dot(x, 5, c).dot(x, 13, c);
            }
            p.rect(48, 6, 2, 7, IRON[2]);
            p.mat(Mat::Metal).grad(4, 3, 18, 12, &ORANGE, 0.95, 0.4, false).rect(6, 11, 14, 2, RUBBER[1]).rect(15, 5, 4, 3, CREAM);
            p.mat(Mat::Rubber).rect(0, 5, 5, 2, RUBBER[2]).rect(0, 7, 2, 6, RUBBER[1]).rect(0, 12, 5, 2, RUBBER[2]).rect(9, 0, 12, 2, RUBBER[3]).rect(9, 2, 2, 2, RUBBER[1]).rect(19, 2, 2, 2, RUBBER[1]);
            p.done()
        }

        // ---- guns ------------------------------------------------------------------------
        "pistol" => art(&[
            ".cddddddddddddd.",
            ".cccccccccccccck",
            ".cbbbccccccccckk",
            ".kkkkkkkkkkkkkk.",
            ".ghhgk..k.......",
            ".ghigk..k.......",
            ".ghhgkkk........",
            "ghigg...........",
            "ghhg............",
            "ffff............",
        ]),
        "revolver" => art(&[
            "..................c..",
            "..kk..ddddddddddddd..",
            ".kccckdccccccccccccc.",
            ".kbcckcbcbcccccccccb.",
            "kkkcckdcdcdbbbbbbbb..",
            ".ggkkkcbcbc..........",
            ".ghgkkkkkkk..........",
            "ghig.k..k............",
            "ghig.kkk.............",
            "ghhg.................",
            "ffgg.................",
        ]),
        "smg" => art(&[
            "......kk..........k.....",
            "...PQRRRRRRRRRRQ.kk.....",
            "lllQRSSSSSSSSSSRlmmmmmm.",
            "l..QRRRRRRRRRRRQlkkkkkk.",
            "l..PQQQQQQQQQQQPk.......",
            "l...vwv.k.k.cbc.........",
            "l...vwv.kkk.cbc.........",
            "l..vwv......cbc.........",
            "...vvv......cbc.........",
            "............bbb.........",
            "............bbb.........",
        ]),
        "shotgun" => {
            let mut p = Pix::new(42, 11, Mat::Metal);
            p.rect(14, 1, 27, 2, STEEL[3]).rect(14, 3, 27, 2, STEEL[1]).rect(14, 2, 27, 1, STEEL[2]).rect(40, 1, 2, 4, IRON[1]).rect(11, 1, 6, 5, BRASS[2]).rect(11, 1, 6, 1, BRASS[4]);
            p.mat(Mat::Wood).poly_shade(&[(12.0, 1.0), (12.0, 6.0), (7.0, 7.0), (0.0, 11.0), (0.0, 4.0), (7.0, 1.5)], |x, y| ramp(&WOOD, 0.8 - (y as f32 - x as f32 * -0.3 - 4.0).abs() * 0.08, x, y)).tube(19, 5, 13, 3, &WOOD, true);
            p.mat(Mat::Metal).rect(12, 6, 1, 3, IRON[1]).rect(13, 8, 3, 1, IRON[1]).rect(16, 6, 1, 3, IRON[1]);
            p.done()
        }
        "rifle" => {
            let mut p = Pix::new(56, 13, Mat::Metal);
            p.rect(24, 4, 31, 2, STEEL[2]).rect(24, 4, 31, 1, STEEL[3]).rect(54, 3, 2, 4, IRON[1]).rect(17, 4, 9, 3, STEEL[1]).rect(20, 7, 1, 2, STEEL[3]);
            p.tube(16, 0, 14, 3, &IRON, true).rect(15, 0, 1, 3, GLASS[3]).rect(30, 0, 1, 3, GLASS[2]).rect(18, 3, 1, 1, IRON[1]).rect(27, 3, 1, 1, IRON[1]);
            p.mat(Mat::Wood).poly_shade(&[(42.0, 6.0), (42.0, 8.0), (17.0, 9.0), (10.0, 9.0), (0.0, 13.0), (0.0, 5.5), (10.0, 5.0), (18.0, 6.5)], |x, y| ramp(&BROWN, 0.85 - y as f32 * 0.045, x, y));
            p.mat(Mat::Metal).rect(17, 9, 1, 2, IRON[1]).rect(17, 11, 4, 1, IRON[1]).rect(21, 9, 1, 2, IRON[1]);
            p.done()
        }
        "harvester" => {
            let mut p = Pix::new(48, 15, Mat::Metal);
            p.grad(14, 3, 20, 6, &GREEN, 0.75, 0.3, false).rect(14, 3, 20, 1, GREEN[4]).rect(34, 4, 13, 2, IRON[3]).rect(34, 6, 8, 2, IRON[1]).rect(45, 3, 2, 4, IRON[1]).rect(18, 1, 12, 1, IRON[2]).rect(19, 2, 1, 1, IRON[1]).rect(28, 2, 1, 1, IRON[1]);
            p.poly(&[(25.0, 9.0), (30.0, 9.0), (33.0, 15.0), (28.0, 15.0)], STRAW[2]).poly(&[(25.0, 9.0), (27.0, 9.0), (30.0, 15.0), (28.0, 15.0)], STRAW[3]);
            p.mat(Mat::Rubber).poly(&[(14.0, 4.0), (14.0, 8.0), (2.0, 11.0), (0.0, 11.0), (0.0, 4.0)], RUBBER[2]).rect(0, 4, 1, 7, RUBBER[1]).poly(&[(17.0, 9.0), (21.0, 9.0), (19.0, 15.0), (15.0, 15.0)], RUBBER[1]);
            p.done()
        }
        "thresher" => {
            let mut p = Pix::new(54, 20, Mat::Metal);
            for (i, y) in [5, 8, 11, 14].into_iter().enumerate() {
                p.rect(22, y, 31, 2, STEEL[[3, 4, 2, 1][i]]).rect(22, y + 1, 31, 1, STEEL[[2, 2, 1, 0][i]]);
            }
            p.rect(30, 4, 3, 13, IRON[2]).rect(46, 4, 3, 13, IRON[2]).rect(30, 4, 3, 1, IRON[4]).rect(46, 4, 3, 1, IRON[4]);
            p.grad(5, 3, 18, 15, &CRIMSON, 0.85, 0.3, false).rect(5, 3, 18, 1, CRIMSON[4]).rect(8, 7, 11, 6, IRON[1]).rect(9, 8, 9, 1, BRASS[3]).rect(9, 10, 9, 1, BRASS[2]).rect(9, 12, 9, 1, BRASS[3]);
            p.mat(Mat::Rubber).rect(0, 7, 5, 3, RUBBER[2]).rect(0, 7, 2, 9, RUBBER[1]).rect(12, 0, 10, 2, RUBBER[3]).rect(13, 2, 1, 2, RUBBER[1]).rect(20, 2, 1, 2, RUBBER[1]);
            p.done()
        }
        "nailer" => art(&[
            "...&$%%%%%%$.....",
            "..&$%%%%%%%%$dd..",
            "..&$$$$$$$$$$cccc",
            "..&&&&&&&&&&&dd..",
            "...vwv.k.k.lmn...",
            "...vwv.kkk.lmn...",
            "...vwv.....lmn...",
            "..vwv......lmn...",
            "..vwvvvvvvvlmn...",
            "..cddddddddccc...",
            "..bccccccccbbb...",
        ]),
        "crossbow" => {
            let mut p = Pix::new(40, 19, Mat::Wood);
            p.poly_shade(&[(0.0, 8.0), (10.0, 7.0), (36.0, 7.0), (36.0, 11.0), (12.0, 11.0), (0.0, 15.0)], |x, y| ramp(&WOOD, 0.9 - (y as f32 - 7.0) * 0.12, x, y));
            p.mat(Mat::Metal);
            for y in 0..19 {
                let b = ((y as f32 - 9.0) / 9.0).powi(2) * 7.0;
                p.rect(35 - b as i32, y, 2, 1, STEEL[if y % 2 == 0 { 3 } else { 2 }]);
            }
            p.mat(Mat::Cloth).line(29, 0, 16, 8, CREAM).line(29, 18, 16, 10, CREAM);
            p.mat(Mat::Metal).rect(14, 11, 1, 4, IRON[2]).rect(17, 6, 20, 1, STEEL[4]);
            p.done()
        }
        "bolt" => art(&[
            "DED..................d..",
            "DDhihihihihihihihihicddd",
            "DED..................d..",
        ]),
        "cobshell" => {
            let mut p = Pix::new(16, 7, Mat::Powder);
            p.shade_disc(8.0, 3.5, 8.0, 3.5, |_, _, (x, y)| if (x + y) & 1 == 0 { 0xffd75e } else { 0xe0a02e });
            p.mat(Mat::Paper).rect(0, 1, 5, 2, GREEN[3]).rect(0, 4, 6, 2, GREEN[2]).rect(0, 3, 4, 1, GREEN[1]);
            p.done()
        }
        "burner" => {
            let mut p = Pix::new(46, 18, Mat::Metal);
            p.tube(2, 5, 17, 12, &CRIMSON, true).rect(4, 5, 1, 12, CRIMSON[0]).rect(16, 5, 1, 12, CRIMSON[0]).rect(19, 8, 5, 3, BRASS[2]);
            p.tube(22, 6, 19, 5, &IRON, true).rect(39, 4, 7, 9, IRON[1]).rect(40, 5, 5, 1, IRON[3]).rect(44, 6, 2, 5, lit(0xff8a2a, 255));
            p.mat(Mat::Rubber).rect(26, 11, 4, 7, RUBBER[2]).rect(8, 1, 10, 2, RUBBER[3]).rect(8, 3, 1, 2, RUBBER[1]).rect(17, 3, 1, 2, RUBBER[1]);
            p.done()
        }
        "cob" => {
            let mut p = Pix::new(52, 16, Mat::Metal);
            p.tube(4, 1, 40, 9, &OLIVE, true).rect(4, 1, 2, 9, OLIVE[0]).rect(14, 1, 1, 9, OLIVE[0]).rect(33, 1, 1, 9, OLIVE[0]).poly(&[(44.0, 1.0), (47.0, -0.5), (47.0, 11.5), (44.0, 10.0)], OLIVE[1]);
            p.poly(&[(4.0, 1.0), (0.0, -0.5), (0.0, 11.5), (4.0, 10.0)], OLIVE[1]);
            // The business end: a corn cob.
            for y in 2..9 {
                for x in 46..52 {
                    if ((x - 45) as f32 / 6.5).span((y as f32 - 5.0) / 3.6) < 1.0 {
                        p.dot(x, y, if (x + y) & 1 == 0 { 0xffd75e } else { 0xe0a02e });
                    }
                }
            }
            p.mat(Mat::Rubber).rect(18, 10, 4, 6, RUBBER[2]).rect(28, 10, 3, 5, RUBBER[1]).rect(20, 0, 5, 1, RUBBER[1]);
            p.done()
        }
        "eel" => {
            let mut p = Pix::new(40, 15, Mat::Metal);
            p.grad(3, 3, 20, 7, &TEAL, 0.85, 0.35, false).rect(3, 3, 20, 1, TEAL[4]);
            for (i, x) in [24, 28, 32].into_iter().enumerate() {
                let r = 5 - i as i32;
                p.rect(x, 6 - r, 2, r * 2 + 1, BRASS[3]).rect(x + 1, 6 - r, 1, r * 2 + 1, BRASS[1]);
            }
            p.rect(23, 5, 13, 3, IRON[2]).rect(36, 4, 4, 5, lit(0x8ff5ff, 255)).rect(6, 5, 9, 3, lit(0x39c7d6, 180));
            p.mat(Mat::Rubber).poly(&[(6.0, 10.0), (11.0, 10.0), (9.0, 15.0), (4.0, 15.0)], RUBBER[2]);
            p.done()
        }
        "sunbeam" => {
            let mut p = Pix::new(42, 14, Mat::Metal);
            p.grad(2, 2, 22, 7, &STEEL, 0.98, 0.55, false).rect(2, 8, 22, 1, STEEL[1]).rect(24, 3, 14, 5, STEEL[2]).rect(24, 3, 14, 1, STEEL[4]).rect(26, 5, 11, 1, lit(0xff5a3a, 255)).rect(38, 4, 4, 3, CRIMSON[2]).rect(41, 5, 1, 1, lit(0xffd0a0, 255)).rect(5, 4, 5, 3, lit(0xff5a3a, 200)).rect(12, 4, 8, 1, STEEL[1]).rect(12, 6, 8, 1, STEEL[1]);
            p.mat(Mat::Rubber).poly(&[(7.0, 9.0), (12.0, 9.0), (10.0, 14.0), (5.0, 14.0)], RUBBER[2]);
            p.done()
        }
        "frostbiter" => {
            let mut p = Pix::new(38, 15, Mat::Metal);
            p.grad(3, 3, 18, 7, &BLUE, 0.95, 0.45, false).rect(3, 3, 18, 1, BLUE[4]).tube(8, 0, 12, 4, &ICE, true).poly(&[(21.0, 4.0), (34.0, 1.0), (34.0, 12.0), (21.0, 9.0)], STEEL[2]).rect(34, 1, 3, 11, ICE[3]).rect(36, 2, 1, 9, lit(0xc8f6ff, 220));
            p.mat(Mat::Rubber).poly(&[(6.0, 10.0), (11.0, 10.0), (9.0, 15.0), (4.0, 15.0)], RUBBER[2]);
            p.done()
        }

        // ---- things that go bang ---------------------------------------------------------
        "pinecone" => {
            let mut p = Pix::new(11, 14, Mat::Powder);
            p.shade_disc(5.5, 8.0, 5.5, 6.0, |_, _, (x, y)| {
                let k = (x + if y / 2 % 2 == 0 { 0 } else { 2 }) % 4;
                BROWN[if y % 2 == 0 && k == 0 { 4 } else if k < 2 { 3 } else { 1 }]
            });
            p.mat(Mat::Metal).rect(4, 0, 3, 3, STEEL[2]).rect(7, 0, 3, 1, STEEL[3]).rect(9, 1, 1, 4, STEEL[2]);
            p.done()
        }
        "dynamite" => {
            let mut p = Pix::new(24, 11, Mat::Powder);
            for y in [1, 4, 7] {
                p.tube(0, y, 18, 4, &CRIMSON, true).rect(0, y, 1, 4, CRIMSON[4]).rect(17, y, 1, 4, STRAW[3]);
            }
            p.rect(5, 1, 2, 10, BRASS[2]).rect(12, 1, 2, 10, BRASS[2]);
            p.mat(Mat::Cloth).line(18, 5, 20, 3, CLOTH[4]).line(20, 3, 23, 4, CLOTH[4]).dot(23, 5, lit(0xffd75e, 255));
            p.done()
        }
        "keg" => {
            let mut p = Pix::new(26, 30, Mat::Wood);
            for y in 0..30 {
                let bulge = (1.0 - ((y as f32 - 14.5) / 15.0).powi(2)) * 3.0;
                let (x0, w) = (3 - bulge as i32, 20 + bulge as i32 * 2);
                p.tube(x0, y, w, 1, &WOOD, false);
            }
            for x in [6, 10, 15, 19] {
                p.rect(x, 0, 1, 30, WOOD[0]);
            }
            p.mat(Mat::Metal).rect(1, 4, 24, 2, IRON[2]).rect(1, 24, 24, 2, IRON[2]).rect(1, 4, 24, 1, IRON[4]);
            p.mat(Mat::Paper).rect(7, 10, 12, 10, CREAM).art(8, 11, &[('#', INK)], &[".########.", ".#.####.#.", "..######..", "...#..#...", "..######..", "...####..."]);
            p.done()
        }
        "drum" => {
            let mut p = Pix::new(24, 34, Mat::Metal);
            p.tube(0, 0, 24, 34, &CRIMSON, false).rect(0, 0, 24, 2, CRIMSON[1]).rect(0, 10, 24, 1, CRIMSON[1]).rect(0, 11, 24, 1, CRIMSON[4]).rect(0, 22, 24, 1, CRIMSON[1]).rect(0, 23, 24, 1, CRIMSON[4]).rect(0, 32, 24, 2, CRIMSON[1]).grain(0.12);
            p.poly(&[(12.0, 12.5), (17.0, 21.5), (7.0, 21.5)], BRASS[3]).rect(11, 15, 2, 4, INK).rect(11, 20, 2, 1, INK);
            p.done()
        }
        "mine" => art(&[
            "........A!!A........",
            "....FGGHHHHHHGGF....",
            "..GHIIIIIIIIIIIIHG..",
            ".FGHHHHHHHHHHHHHHGF.",
            "FFGGGGGGGGGGGGGGGGFF",
            "kkkkkkkkkkkkkkkkkkkk",
        ]),
        "putty" => {
            let mut p = Pix::new(16, 9, Mat::Powder);
            p.grad(0, 2, 16, 7, &PAPER, 0.9, 0.35, false).rect(0, 2, 16, 1, PAPER[4]);
            p.mat(Mat::Metal).rect(4, 0, 8, 4, IRON[1]).rect(5, 1, 3, 2, lit(0xff4a3a, 255)).rect(9, 1, 2, 1, IRON[4]).line(3, 3, 3, 8, CRIMSON[2]).line(12, 3, 12, 8, BLUE[3]);
            p.done()
        }
        "firework" => {
            let mut p = Pix::new(13, 40, Mat::Paper);
            p.poly_shade(&[(6.5, 0.0), (12.0, 8.0), (1.0, 8.0)], |x, _| if x < 6 { CRIMSON[3] } else { CRIMSON[2] });
            for y in 8..22 {
                p.rect(2, y, 9, 1, if (y / 2) & 1 == 0 { BLUE[3] } else { CREAM });
                p.rect(9, y, 2, 1, if (y / 2) & 1 == 0 { BLUE[1] } else { PAPER[3] });
            }
            p.rect(3, 22, 7, 2, IRON[1]);
            p.mat(Mat::Wood).rect(6, 24, 1, 16, WOOD[3]);
            p.done()
        }
        "turnip" => {
            // The biggest bang in the box, shaped like a prize-winning turnip.
            let mut p = Pix::new(46, 66, Mat::Metal);
            p.shade_disc(23.0, 36.0, 22.0, 21.0, |u, v, (x, y)| {
                let t = 0.92 - ((u + 0.3).span(v + 0.35)) * 0.5;
                if v < -0.12 + (u * 9.0).sin() * 0.05 { ramp(&PLUM, t + 0.12, x, y) } else { ramp(&PAPER, t + 0.1, x, y) }
            });
            p.poly_shade(&[(15.0, 54.0), (31.0, 54.0), (24.0, 66.0), (22.0, 66.0)], |x, y| ramp(&PAPER, 0.7 - (x as f32 - 20.0) * 0.05, x, y));
            for (x0, y0, x1, y1) in [(23, 15, 12, 1), (23, 15, 23, 0), (23, 15, 34, 2), (23, 15, 6, 8), (23, 15, 41, 9)] {
                p.line(x0, y0, x1, y1, GREEN[3]).line(x0 + 1, y0, x1 + 1, y1 + 1, GREEN[2]).disc(x1 as f32 + 0.5, y1 as f32 + 2.0, 4.0, 3.0, GREEN[3]);
            }
            p.rect(3, 40, 40, 1, STEEL[1]).rect(16, 42, 14, 9, INK).art(17, 43, &[('#', lit(0xff5a3a, 255))], &["#.#.###.##..", "#.#.#.#..#..", "###.#.#..#..", "..#.#.#..#..", "..#.###.###."]);
            for x in [6, 12, 34, 40] {
                p.dot(x, 40, STEEL[4]);
            }
            p.done()
        }
        "imploder" => {
            let mut p = Pix::new(18, 24, Mat::Glass);
            p.shade_disc(9.0, 14.5, 9.0, 9.0, |u, v, (x, y)| {
                let d = u.span(v);
                let swirl = ((v.atan2(u) + d * 5.0) * 3.0).sin();
                if d > 0.86 { GLASS[3] } else if d < 0.3 { 0x05030a } else if swirl > 0.2 { lit(mix(0x7a3fd0, 0xe07af0, d), 160) } else { ramp(&PLUM, 0.2, x, y) }
            });
            p.mat(Mat::Metal).rect(5, 1, 8, 5, BRASS[2]).rect(5, 1, 8, 1, BRASS[4]).rect(7, 0, 4, 1, BRASS[1]);
            p.done()
        }
        "coldsnap" => {
            let mut p = Pix::new(16, 20, Mat::Metal);
            p.tube(1, 4, 14, 16, &BLUE, false).rect(1, 4, 14, 1, BLUE[4]).rect(1, 18, 14, 2, BLUE[0]).rect(5, 0, 6, 4, STEEL[2]).rect(5, 0, 6, 1, STEEL[4]);
            p.art(4, 7, &[('#', lit(0xe8fbff, 200))], &["#..#..#.", ".#.#.#..", "..###...", "#######.", "..###...", ".#.#.#..", "#..#..#."]);
            p.done()
        }

        // ---- machines --------------------------------------------------------------------
        "motor" => {
            let mut s = Pix::new(32, 32, Mat::Metal);
            s.ball(16.0, 16.0, 16.0, 16.0, &STEEL).disc(16.0, 16.0, 11.5, 11.5, STEEL[1]).ball(16.0, 16.0, 10.0, 10.0, &ORANGE);
            for k in 0..6 {
                let a = V2::from_ang(k as f32 * 1.0472) * 13.4;
                s.disc(16.0 + a.x, 16.0 + a.y, 1.2, 1.2, STEEL[4]);
            }
            s.poly(&[(16.0, 8.0), (20.0, 14.0), (12.0, 14.0)], CREAM).rect(15, 14, 2, 8, CREAM).disc(16.0, 16.0, 2.0, 2.0, IRON[1]).rim(0.6);
            s.done()
        }
        "piston" => {
            let mut p = metal_box(22, 26, &STEEL);
            p.rect(2, 3, 18, 3, BRASS[2]).rect(2, 20, 18, 3, BRASS[2]).rect(2, 3, 18, 1, BRASS[4]).rect(2, 20, 18, 1, BRASS[4]).rect(5, 9, 12, 8, IRON[1]).rect(6, 10, 10, 2, IRON[3]);
            p.done()
        }
        "piston_head" => {
            let mut p = Pix::new(26, 34, Mat::Metal);
            p.grad(0, 0, 26, 7, &IRON, 0.95, 0.4, false).rect(0, 0, 26, 1, IRON[4]).tube(9, 7, 8, 27, &STEEL, false);
            for x in (1..25).step_by(4) {
                p.rect(x, 2, 2, 3, BRASS[3]);
            }
            p.done()
        }
        "conveyor" => {
            let mut p = Pix::new(112, 18, Mat::Rubber);
            p.rect(4, 0, 104, 18, RUBBER[1]).disc(9.0, 9.0, 9.0, 9.0, RUBBER[1]).disc(103.0, 9.0, 9.0, 9.0, RUBBER[1]).rect(8, 0, 96, 2, RUBBER[3]).rect(8, 16, 96, 2, RUBBER[2]);
            p.mat(Mat::Metal).rect(10, 5, 92, 8, STEEL[1]).rect(10, 5, 92, 1, STEEL[3]);
            for x in (9..108).step_by(19) {
                p.ball(x as f32, 9.0, 5.5, 5.5, &STEEL).disc(x as f32, 9.0, 1.2, 1.2, IRON[0]);
            }
            for x in (22..100).step_by(19) {
                p.art(x - 4, 7, &[('#', BRASS[3])], &["#..#..", ".#..#.", "#..#.."]);
            }
            p.done()
        }
        "blower" => {
            let mut p = Pix::new(26, 38, Mat::Metal);
            p.grad(4, 0, 18, 34, &TEAL, 0.9, 0.3, true).rect(4, 0, 18, 1, TEAL[4]).rect(0, 34, 26, 4, IRON[2]).rect(0, 34, 26, 1, IRON[4]).rect(22, 2, 4, 30, STEEL[2]);
            for y in (3..32).step_by(3) {
                p.rect(22, y, 4, 1, STEEL[4]);
            }
            p.disc(12.0, 17.0, 6.0, 6.0, TEAL[1]).art(8, 13, &[('#', CREAM)], &["....#....", "....##...", "#######..", "########.", "#######..", "....##...", "....#...."]);
            p.done()
        }
        "thruster" => {
            let mut p = Pix::new(34, 22, Mat::Metal);
            p.grad(10, 2, 20, 18, &STEEL, 0.95, 0.3, false).rect(16, 2, 3, 18, CRIMSON[2]).rect(24, 2, 1, 18, STEEL[1]).rect(30, 5, 4, 12, STEEL[1]).rect(30, 5, 4, 1, STEEL[3]);
            p.poly_shade(&[(10.0, 5.0), (0.0, 0.0), (0.0, 22.0), (10.0, 17.0)], |x, y| ramp(&IRON, 0.8 - y as f32 * 0.03, x, y)).rect(0, 2, 2, 18, 0x2b1410);
            p.done()
        }
        "saw" => {
            let mut p = Pix::new(42, 42, Mat::Metal);
            for y in 0..42 {
                for x in 0..42 {
                    let (dx, dy) = (x as f32 + 0.5 - 21.0, y as f32 + 0.5 - 21.0);
                    let (r, a) = (dx.span(dy), dy.atan2(dx));
                    let tooth = (a / std::f32::consts::TAU * 16.0).rem_euclid(1.0);
                    if r < 17.0 + tooth * 4.0 {
                        p.dot(x, y, if r > 16.0 { STEEL[4] } else { ramp(&STEEL, 0.72 - ((a * 2.0).sin()) * 0.16, x, y) });
                    }
                }
            }
            for k in 0..4 {
                let a = V2::from_ang(0.6 + k as f32 * 1.5708) * 9.5;
                p.disc(21.0 + a.x, 21.0 + a.y, 2.2, 2.2, STEEL[1]);
            }
            p.disc(21.0, 21.0, 5.0, 5.0, CRIMSON[2]).disc(21.0, 21.0, 2.0, 2.0, IRON[1]);
            p.done()
        }
        "magnet" => {
            let mut p = Pix::new(34, 28, Mat::Metal);
            for y in 0..28 {
                for x in 0..34 {
                    let (dx, dy) = (x as f32 + 0.5 - 15.0, y as f32 + 0.5 - 14.0);
                    let ring = dx < 0.0 && dx.span(dy) < 14.0 && dx.span(dy) > 6.0;
                    let arm = dx >= 0.0 && dy.abs() < 14.0 && dy.abs() > 6.0;
                    if ring || arm {
                        p.dot(x, y, if x >= 27 { ramp(&STEEL, 0.85 - (dy.abs() - 6.0) * 0.05, x, y) } else { ramp(&CRIMSON, 0.85 - (dy.abs() - 6.0) * 0.03 - y as f32 * 0.012, x, y) });
                    }
                }
            }
            p.rim(0.75);
            p.done()
        }
        "springpad" => {
            let mut p = Pix::new(38, 14, Mat::Metal);
            p.rect(0, 11, 38, 3, IRON[2]).rect(0, 11, 38, 1, IRON[4]);
            for x in (4..34).step_by(8) {
                p.line(x, 10, x + 5, 8, STEEL[3]).line(x + 5, 8, x, 6, STEEL[2]).line(x, 6, x + 5, 4, STEEL[3]);
            }
            p.mat(Mat::Rubber).rect(0, 0, 38, 4, CRIMSON[2]).rect(0, 0, 38, 1, CRIMSON[4]);
            p.done()
        }
        "hotplate" => {
            let mut p = metal_box(46, 12, &IRON);
            p.rect(2, 0, 42, 3, CRIMSON[1]).rect(2, 0, 42, 1, CRIMSON[2]).rect(4, 6, 5, 4, BRASS[3]).rect(38, 7, 3, 2, lit(0xff4a3a, 220));
            for x in (5..43).step_by(6) {
                p.rect(x, 1, 3, 1, ORANGE[3]);
            }
            p.done()
        }
        "coldplate" => {
            let mut p = metal_box(46, 12, &BLUE);
            p.mat(Mat::Metal).rect(2, 0, 42, 3, ICE[2]).rect(2, 0, 42, 1, ICE[4]).rect(4, 6, 5, 4, STEEL[4]).rect(38, 7, 3, 2, lit(0x9af0ff, 220));
            for x in (6..42).step_by(5) {
                p.rect(x, 3, 1, 1 + (hash2(x, 0, 2) * 4.0) as i32, ICE[3]);
            }
            p.done()
        }
        "press" => {
            // Frame of the juice press: top beam, two posts, a base with a spout.
            let mut p = Pix::new(88, 112, Mat::Heavy);
            p.grad(0, 0, 88, 16, &GREEN, 0.75, 0.25, false).rect(0, 0, 88, 1, GREEN[4]).tube(2, 16, 9, 80, &STEEL, false).tube(77, 16, 9, 80, &STEEL, false).grad(0, 94, 88, 18, &GREEN, 0.8, 0.2, false).rect(0, 94, 88, 2, STEEL[3]);
            p.rect(34, 3, 20, 10, IRON[1]).rect(36, 5, 16, 6, BRASS[2]).rect(38, 6, 12, 1, BRASS[4]);
            p.art(28, 100, &[('#', CREAM)], &["..##.#.#.#..##.####", "...#.#.#.#.#...#...", "...#.#.#.#.#...###.", ".#.#.#.#.#.#...#...", "..#...#..#..##.####"]);
            for x in [4, 80] {
                p.rect(x, 4, 4, 4, STEEL[3]).rect(x, 102, 4, 4, STEEL[3]);
            }
            p.done()
        }
        "press_plate" => {
            let mut p = Pix::new(62, 40, Mat::Heavy);
            p.tube(24, 0, 14, 30, &STEEL, false).rect(24, 8, 14, 1, STEEL[1]).rect(24, 16, 14, 1, STEEL[1]).grad(0, 28, 62, 12, &IRON, 0.95, 0.3, false).rect(0, 28, 62, 1, IRON[4]);
            for x in (2..62).step_by(6) {
                p.rect(x, 37, 3, 3, IRON[4]);
            }
            p.done()
        }
        "blender" => {
            // Glass jar with an open top, standing on its motor block.
            let mut p = Pix::new(76, 104, Mat::Glass);
            for y in 0..76 {
                let lean = y as f32 * 0.09;
                let (a, b) = ((lean) as i32, 76 - (lean) as i32);
                p.rect(a, y, 4, 1, GLASS[2]).rect(a, y, 1, 1, GLASS[4]).rect(b - 4, y, 4, 1, GLASS[1]).rect(b - 1, y, 1, 1, GLASS[3]);
                if y % 12 == 6 {
                    p.rect(a, y, 6, 1, WHITE);
                }
            }
            p.rect(7, 76, 62, 5, GLASS[2]).rect(7, 76, 62, 1, GLASS[4]);
            p.mat(Mat::Heavy).poly_shade(&[(8.0, 81.0), (68.0, 81.0), (75.0, 104.0), (1.0, 104.0)], |x, y| ramp(&CRIMSON, 0.9 - (y as f32 - 81.0) * 0.022, x, y)).rect(24, 87, 28, 10, IRON[1]);
            for (i, x) in [27, 34, 41, 48].into_iter().enumerate() {
                p.rect(x, 90, 4, 4, if i == 0 { lit(0xffd75e, 220) } else { STEEL[2] });
            }
            p.done()
        }
        "blender_blade" => art(&[
            ".............................kk.............................",
            "eeed.........................mm.........................deee",
            "..ddeeeeeeeeed..............knmk..............deeeeeeeeedd..",
            "....ccddddddddddddddddddddddknmkddddddddddddddddddddddcc....",
            "...........bbbbccccccccccccccnmccccccccccccccbbbb...........",
            "............................kkkk............................",
        ]),
        "gyro" => {
            let mut p = Pix::new(24, 24, Mat::Metal);
            p.ball(12.0, 12.0, 12.0, 12.0, &STEEL).disc(12.0, 12.0, 8.5, 8.5, INK).rect(4, 11, 16, 3, BRASS[3]).rect(4, 13, 16, 1, BRASS[1]).ball(12.0, 12.0, 4.5, 4.5, &TEAL).rect(11, 2, 2, 3, lit(0x8ff0b0, 220));
            p.done()
        }
        "balloon" => {
            let mut p = Pix::new(24, 31, Mat::Rubber);
            p.ball(12.0, 13.0, 12.0, 13.0, &CRIMSON).rect(6, 6, 2, 5, CRIMSON[4]).dot(8, 5, WHITE).poly(&[(12.0, 25.0), (15.0, 30.0), (9.0, 30.0)], CRIMSON[1]);
            p.done()
        }

        // ---- power and signals -----------------------------------------------------------
        "battery" => art(&[
            "....BCB..........cdc....",
            "..kkCDCkkkkkkkkkkdedkk..",
            "kllllllllllllllllllllllk",
            "lmmmmmmmmmmmmmmmmmmmmmml",
            "lnnnnnnnnnnnnnnnnnnnnnml",
            "lSSSSSSSSSSSSSSSSSSSSSSl",
            "lSSS#SSSSS*SSSSSSSSSSSSl",
            "lSS###SSS**SSSSSS####SSl",
            "lSSS#SSS*****SSSSSSSSSSl",
            "lSSSSSSSSS**SSSSSSSSSSSl",
            "lSSSSSSSSS*SSSSSSSSSSSSl",
            "lQQQQQQQQQQQQQQQQQQQQQQl",
            "lmmmmmmmmmmmmmmmmmmmmmml",
            "kllllllllllllllllllllllk",
            "kkkkkkkkkkkkkkkkkkkkkkkk",
        ]),
        "button" => art(&[
            ".....BCDDDDCB.....",
            "....BCDDEEDDCB....",
            "....BBCCCCCCBB....",
            ".kmmmmmmmmmmmmmmk.",
            "klnnnnnnnnnnnnnnlk",
            "kllllllllllllllllk",
            "kkkkkkkkkkkkkkkkkk",
        ]),
        "lever" => {
            let mut p = metal_box(20, 24, &IRON);
            p.rect(4, 3, 12, 18, INK).rect(9, 4, 2, 16, IRON[2]);
            p.done()
        }
        "bulb" => {
            let mut p = Pix::new(14, 20, Mat::Glass);
            p.ball(7.0, 7.0, 7.0, 7.0, &GLASS).rect(4, 12, 6, 2, GLASS[2]).line(5, 7, 7, 9, BRASS[2]).line(7, 9, 9, 7, BRASS[2]);
            p.mat(Mat::Metal).rect(4, 14, 6, 1, BRASS[3]).rect(4, 15, 6, 1, BRASS[1]).rect(4, 16, 6, 1, BRASS[3]).rect(4, 17, 6, 1, BRASS[1]).rect(5, 18, 4, 2, IRON[2]);
            p.done()
        }
        "lantern" => art(&[
            "......kkkk......",
            "....kk....kk....",
            "...k........k...",
            "...kllmmmmllk...",
            "..klmmmmmmmmlk..",
            "...kkkkkkkkkk...",
            "...k6777&778k...",
            "...k677$%778k...",
            "...k67$%*%78k...",
            "...k67%***%8k...",
            "...k67%***%8k...",
            "...k677%*%78k...",
            "...kkkkkkkkkk...",
            "..klmmmmmmmmlk..",
            ".kllllllllllllk.",
            ".kkkkkkkkkkkkkk.",
        ]),
        "siren" => {
            let mut p = Pix::new(18, 18, Mat::Glass);
            p.ball(9.0, 9.0, 7.0, 8.0, &CRIMSON).cut(0, 12, 18, 6);
            p.mat(Mat::Metal).grad(0, 12, 18, 6, &IRON, 0.8, 0.2, false).rect(0, 12, 18, 1, IRON[4]);
            p.done()
        }
        "coil" => {
            let mut p = Pix::new(28, 56, Mat::Metal);
            p.ball(14.0, 7.0, 14.0, 7.0, &STEEL).tube(9, 13, 10, 32, &BRASS, false);
            for y in (14..45).step_by(2) {
                p.rect(9, y, 10, 1, BRASS[0]);
            }
            p.grad(2, 44, 24, 12, &PLUM, 0.8, 0.25, false).rect(2, 44, 24, 1, PLUM[4]).rect(8, 48, 12, 3, lit(0xc79aff, 200));
            p.done()
        }
        "ticker" => {
            let mut p = metal_box(18, 18, &BRASS);
            p.disc(9.0, 9.0, 7.0, 7.0, CREAM).rect(9, 4, 1, 6, INK).rect(9, 9, 4, 1, CRIMSON[2]);
            for (x, y) in [(9, 2), (9, 15), (2, 9), (15, 9)] {
                p.dot(x, y, INK);
            }
            p.done()
        }
        "eye" => art(&[
            "..kllllllllllk..",
            ".klmmmmmmmmmmlk.",
            "klmmmmmmm#####mk",
            "klmmmmmm#@@@!!#k",
            "klmmmmmm#@@!!!#k",
            "klmmmmmm#@@@!!#k",
            "klmmmmmmm#####mk",
            ".klmmmmmmmmmmlk.",
            "..kllllllllllk..",
            "...kk......kk...",
        ]),
        "plate" => art(&[
            "...BCCCCCCCCCCCCCCCCCCCCCCCCCCCCB...",
            "..kDDDDDDDDDDDDDDDDDDDDDDDDDDDDDDk..",
            "kmnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnmk",
            "klllllllllllllllllllllllllllllllllkk",
            "kkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkk",
        ]),
        "gate_not" => logic(&["#...#.", "##..#.", "#.#.#.", "#..##.", "#...#."]),
        "gate_and" => logic(&[".##...", "#..#..", ".##...", "#..##.", ".##.#."]),
        "latch" => logic(&[".####.", ".#..#.", "######", "######", "######"]),
        "horn" => {
            let mut p = Pix::new(38, 40, Mat::Metal);
            p.poly_shade(&[(14.0, 26.0), (18.0, 16.0), (26.0, 4.0), (38.0, 0.0), (38.0, 18.0), (28.0, 18.0), (20.0, 24.0), (17.0, 28.0)], |x, y| ramp(&BRASS, 0.95 - ((x as f32 - 20.0) * 0.4 + y as f32 - 8.0).abs() * 0.035, x, y)).rect(36, 1, 2, 17, BRASS[1]);
            p.mat(Mat::Rubber).rect(4, 27, 22, 2, RUBBER[1]).rect(4, 27, 22, 1, RUBBER[4]);
            p.mat(Mat::Wood).grad(2, 29, 28, 11, &WOOD, 0.85, 0.3, false).rect(2, 29, 28, 1, WOOD[4]).rect(5, 33, 22, 3, WOOD[1]).rect(12, 33, 8, 3, BRASS[3]);
            p.done()
        }
        "bell" => {
            let mut p = Pix::new(22, 24, Mat::Heavy);
            p.poly_shade(&[(8.0, 3.0), (14.0, 3.0), (17.0, 12.0), (22.0, 19.0), (0.0, 19.0), (5.0, 12.0)], |x, y| ramp(&BRASS, 0.95 - (x as f32 - 7.0).abs() * 0.07, x, y)).rect(0, 18, 22, 2, BRASS[1]).rect(9, 0, 4, 3, BRASS[2]).disc(11.0, 21.5, 2.4, 2.4, BRASS[3]);
            p.done()
        }

        // ---- liquids ---------------------------------------------------------------------
        "shot_juice" => syringe(0xf08a1f),
        "shot_zest" => syringe(0xffe03a),
        "shot_acid" => syringe(0x8aff3a),
        "shot_frost" => syringe(0x9ae6ff),
        "shot_fizz" => syringe(0xff7ad0),
        "shot_graft" => syringe(0x4fd08a),
        "shot_nap" => syringe(0x9a7af0),
        "wateringcan" => {
            let mut p = Pix::new(36, 24, Mat::Metal);
            p.tube(6, 8, 18, 15, &TEAL, false).rect(6, 8, 18, 1, TEAL[4]).rect(6, 22, 18, 1, TEAL[0]);
            p.line(23, 19, 32, 8, TEAL[2]).line(23, 20, 33, 8, TEAL[2]).line(23, 21, 33, 9, TEAL[1]).poly(&[(30.0, 4.0), (36.0, 9.0), (34.0, 11.0), (28.0, 6.0)], TEAL[3]);
            p.line(0, 14, 2, 6, TEAL[2]).line(2, 6, 8, 2, TEAL[2]).line(8, 2, 14, 4, TEAL[2]).line(0, 14, 6, 19, TEAL[1]).line(1, 14, 3, 7, TEAL[3]);
            p.done()
        }
        "fuelcan" => art(&[
            "......kkkk......mm..",
            "....kkBBBBkkk..mnm..",
            "...kBk....kBBBkmm...",
            "..ABBBBBBBBBBBBB....",
            ".ABCCCCCCCCCCCCCA...",
            "ABCDDDDDDDDDDDDCBA..",
            "ABCDCCCCCCCCCCDCBA..",
            "ABCCBCCCCCCCCBCCBA..",
            "ABCCCBCCCCCCBCCCBA..",
            "ABCCCCBCCCCBCCCCBA..",
            "ABCCCCCBBBBCCCCCBA..",
            "ABCCCCCBAABCCCCCBA..",
            "ABCCCCBCCCCBCCCCBA..",
            "ABCCCBCCCCCCBCCCBA..",
            "ABCCBCCCCCCCCBCCBA..",
            "ABCBCCCCCCCCCCBCBA..",
            "ABBBBBBBBBBBBBBBBA..",
            ".AAAAAAAAAAAAAAAA...",
        ]),
        "waterbomb" => {
            let mut p = Pix::new(18, 21, Mat::Rubber);
            p.ball(9.0, 12.0, 9.0, 9.0, &BLUE).rect(4, 7, 2, 3, BLUE[4]).rect(7, 0, 4, 3, BLUE[2]).rect(6, 0, 6, 1, BLUE[3]);
            p.done()
        }
        "torch" => {
            let mut p = Pix::new(32, 7, Mat::Wood);
            p.tube(0, 2, 24, 3, &WOOD, true);
            p.mat(Mat::Cloth).rect(22, 0, 9, 7, CLOTH[1]).rect(23, 1, 7, 1, CLOTH[3]).rect(23, 4, 7, 1, CLOTH[2]).rect(30, 1, 2, 5, BROWN[0]);
            p.done()
        }
        "lighter" => art(&["..de..", ".dccd.", ".cbbc.", "pqrsrq", "qrsssr", "qrsssr", "qrsssr", "qrsssr", "qrrrrr", "pqqqqq"]),
        "bandage" => {
            let mut p = Pix::new(14, 14, Mat::Cloth);
            p.ball(7.0, 7.0, 7.0, 7.0, &[0x8f8a7c, 0xb8b2a0, 0xdad4c0, 0xf0ebd8, 0xffffff]).disc(7.0, 7.0, 2.4, 2.4, CLOTH[1]).rect(5, 1, 4, 3, RED).rect(6, 0, 2, 5, RED);
            p.done()
        }

        // ---- building blocks -------------------------------------------------------------
        "crate" | "smallcrate" => {
            let n = if key == "crate" { 34 } else { 20 };
            let mut p = boards(n, n, if n > 30 { 7 } else { 5 }, true, &WOOD);
            let b = if n > 30 { 5 } else { 3 };
            p.tube(0, 0, n, b, &WOOD, true).tube(0, n - b, n, b, &WOOD, true).tube(0, 0, b, n, &WOOD, false).tube(n - b, 0, b, n, &WOOD, false);
            for i in b..n - b {
                for k in 0..b - 1 {
                    let c = if k == 0 { WOOD[4] } else if k == b - 2 { WOOD[1] } else { WOOD[3] };
                    p.dot(i + k - (b - 1) / 2, i, c);
                }
            }
            p.rim(0.62);
            p.mat(Mat::Metal);
            for (x, y) in [(1, 1), (n - 2, 1), (1, n - 2), (n - 2, n - 2)] {
                p.dot(x, y, STEEL[3]);
            }
            p.done()
        }
        "plank" => boards(72, 7, 7, true, &WOOD).rim(0.7).rect(3, 3, 1, 1, STEEL[2]).rect(68, 3, 1, 1, STEEL[2]).done(),
        "beam" => boards(128, 12, 12, true, &BROWN).rim(0.68).done(),
        "post" => boards(10, 72, 10, false, &WOOD).rim(0.68).done(),
        "log" => {
            let mut p = Pix::new(76, 18, Mat::Wood);
            p.tube(4, 0, 68, 18, &BROWN, true).disc(4.5, 9.0, 4.5, 9.0, BROWN[2]);
            for x in 0..72 {
                for y in 1..17 {
                    if noise2(x as f32 * 0.09, y as f32 * 0.8, 12) > 0.66 {
                        p.dot(x + 2, y, BROWN[1]);
                    }
                }
            }
            p.shade_disc(71.5, 9.0, 4.5, 9.0, |u, v, _| if (u.span(v) * 3.4) as i32 % 2 == 0 { TAN[3] } else { TAN[2] });
            p.rim(0.7);
            p.done()
        }
        "brick" => {
            let mut p = Pix::new(18, 9, Mat::Stone);
            p.grad(0, 0, 18, 9, &BRICK, 0.75, 0.35, false).grain(0.14).rect(0, 0, 18, 1, BRICK[4]).rect(0, 8, 18, 1, BRICK[0]);
            p.done()
        }
        "cinder" => {
            let mut p = Pix::new(34, 17, Mat::Stone);
            p.grad(0, 0, 34, 17, &STONE, 0.78, 0.45, false).grain(0.13).rect(5, 4, 9, 9, STONE[0]).rect(20, 4, 9, 9, STONE[0]).rect(5, 12, 9, 1, STONE[1]).rect(20, 12, 9, 1, STONE[1]).rim(0.72);
            p.done()
        }
        "slab" => {
            let mut p = Pix::new(112, 18, Mat::Stone);
            p.grad(0, 0, 112, 18, &STONE, 0.75, 0.4, false).grain(0.1).rect(0, 0, 112, 1, STONE[4]).rim(0.75);
            p.done()
        }
        "sheet" => {
            let mut p = Pix::new(64, 5, Mat::Metal);
            p.grad(0, 0, 64, 5, &STEEL, 0.95, 0.25, false);
            for x in (3..64).step_by(12) {
                p.dot(x, 2, STEEL[0]);
            }
            p.done()
        }
        "girder" => {
            let mut p = Pix::new(144, 18, Mat::Metal);
            p.rect(0, 0, 144, 4, CRIMSON[2]).rect(0, 0, 144, 1, CRIMSON[4]).rect(0, 14, 144, 4, CRIMSON[1]).rect(0, 14, 144, 1, CRIMSON[3]).grad(0, 4, 144, 10, &CRIMSON, 0.42, 0.28, false);
            for x in (6..144).step_by(22) {
                p.disc(x as f32 + 5.0, 9.0, 3.6, 3.6, CRIMSON[0]).dot(x - 3, 2, CRIMSON[4]).dot(x - 3, 16, CRIMSON[4]);
            }
            p.done()
        }
        "pane" => {
            let mut p = Pix::new(6, 72, Mat::Glass);
            p.rect(0, 0, 6, 72, GLASS[2]).rect(0, 0, 1, 72, GLASS[4]).rect(5, 0, 1, 72, GLASS[1]).rect(2, 8, 1, 22, GLASS[4]).rect(3, 34, 1, 9, GLASS[3]);
            p.done()
        }
        "ice" => {
            let mut p = Pix::new(32, 32, Mat::Ice);
            p.grad(0, 0, 32, 32, &ICE, 0.85, 0.35, false).line(5, 24, 14, 8, ICE[4]).line(6, 25, 15, 9, ICE[4]).line(20, 26, 26, 15, ICE[4]).rect(0, 0, 32, 1, ICE[4]).rect(0, 0, 1, 32, ICE[4]).rect(31, 0, 1, 32, ICE[1]).rect(0, 31, 32, 1, ICE[0]);
            p.done()
        }
        "ball" => {
            let mut p = Pix::new(22, 22, Mat::Rubber);
            p.ball(11.0, 11.0, 11.0, 11.0, &CRIMSON);
            for x in 0..22 {
                let y = 11.0 + ((x as f32 - 11.0) * 0.28).sin() * 2.4;
                p.dot(x, y as i32, CREAM).dot(x, y as i32 + 1, CREAM);
            }
            let ring = p.s.clone();
            p.s = Sprite::new(22, 22);
            p.shade_disc(11.0, 11.0, 11.0, 11.0, |_, _, (x, y)| ring.get(x, y)).rim(0.7);
            p.done()
        }
        "bowling" => {
            let mut p = Pix::new(18, 18, Mat::Heavy);
            p.ball(9.0, 9.0, 9.0, 9.0, &PLUM).rect(9, 4, 1, 2, INK).rect(12, 5, 1, 2, INK).rect(10, 8, 1, 2, INK).rect(4, 4, 2, 2, PLUM[4]);
            p.done()
        }
        "boulder" => {
            let mut p = Pix::new(50, 50, Mat::Stone);
            p.shade_disc(25.0, 25.0, 25.0, 25.0, |u, v, (x, y)| {
                let n = fbm(x as f32 * 0.12, y as f32 * 0.12, 3, 8);
                ramp(&STONE, 0.88 - (u + 0.3).span(v + 0.35) * 0.45 + (n - 0.5) * 0.6, x, y)
            });
            p.rim(0.7);
            p.done()
        }
        "hay" => {
            let mut p = Pix::new(54, 32, Mat::Straw);
            for y in 0..32 {
                for x in 0..54 {
                    let t = 0.55 + (noise2(x as f32 * 0.24, y as f32 * 1.1, 14) - 0.5) * 0.9 - y as f32 * 0.006;
                    p.dot(x, y, ramp(&STRAW, t, x, y));
                }
            }
            p.rect(13, 0, 2, 32, CRIMSON[1]).rect(39, 0, 2, 32, CRIMSON[1]).rim(0.7);
            p.done()
        }
        "sandbag" => {
            let mut p = Pix::new(38, 16, Mat::Cloth);
            for y in 0..16 {
                for x in 0..38 {
                    let (u, v) = ((x as f32 + 0.5 - 19.0) / 19.0, (y as f32 + 0.5 - 8.0) / 8.0);
                    if u.abs().powf(4.0) + v.abs().powf(2.6) < 1.0 {
                        let weave = if (x + y) % 2 == 0 { 0.06 } else { -0.05 };
                        p.dot(x, y, ramp(&CLOTH, 0.72 - v * 0.24 + weave, x, y));
                    }
                }
            }
            p.rect(3, 7, 32, 1, CLOTH[1]).rim(0.7);
            p.done()
        }
        "mattress" => {
            let mut p = Pix::new(84, 18, Mat::Cloth);
            for x in 0..84 {
                let c = if (x / 6) % 2 == 0 { [0xd9d3e6, 0xb9b0cc] } else { [0x9a86b8, 0x7d6a9c] };
                p.rect(x, 0, 1, 11, c[0]).rect(x, 11, 1, 7, c[1]);
            }
            p.rect(0, 0, 84, 1, WHITE).rect(0, 16, 84, 2, PLUM[1]).rect(0, 10, 84, 1, PLUM[2]).cut(0, 0, 1, 1).cut(83, 0, 1, 1).cut(0, 17, 1, 1).cut(83, 17, 1, 1);
            p.done()
        }
        "barrel" => {
            let mut p = Pix::new(28, 38, Mat::Wood);
            for y in 0..38 {
                let b = ((1.0 - ((y as f32 - 18.5) / 19.0).powi(2)) * 3.4) as i32;
                p.tube(3 - b.min(3), y, 22 + b.min(3) * 2, 1, &BROWN, false);
            }
            for x in [6, 11, 16, 21] {
                p.rect(x, 1, 1, 36, BROWN[0]);
            }
            p.mat(Mat::Metal);
            for y in [4, 17, 32] {
                p.rect(1, y, 26, 3, IRON[2]).rect(1, y, 26, 1, IRON[4]);
            }
            p.done()
        }
        "anvil" => {
            let mut p = Pix::new(42, 24, Mat::Heavy);
            p.poly_shade(&[(0.0, 2.0), (12.0, 0.0), (42.0, 0.0), (42.0, 8.0), (29.0, 10.0), (28.0, 17.0), (36.0, 24.0), (8.0, 24.0), (16.0, 17.0), (15.0, 10.0), (6.0, 7.0)], |x, y| if y == 0 { IRON[4] } else { ramp(&IRON, 0.72 - y as f32 * 0.022, x, y) });
            p.done()
        }
        "box" => {
            let mut p = Pix::new(34, 28, Mat::Paper);
            p.grad(0, 0, 34, 28, &PAPER, 0.75, 0.45, false).rect(14, 0, 6, 28, PAPER[4]).rect(0, 0, 34, 1, PAPER[4]).rect(0, 27, 34, 1, PAPER[0]).rim(0.78);
            p.art(23, 17, &[('#', PAPER[0])], &["..#...#..", ".###.###.", "..#...#..", "..#...#..", "#########"]);
            p.done()
        }
        "tyre" => {
            let mut p = Pix::new(32, 32, Mat::Rubber);
            p.ball(16.0, 16.0, 16.0, 16.0, &RUBBER);
            for k in 0..18 {
                let a = V2::from_ang(k as f32 * 0.349) * 15.0;
                p.disc(16.0 + a.x, 16.0 + a.y, 1.2, 1.2, RUBBER[0]);
            }
            p.disc(16.0, 16.0, 8.5, 8.5, RUBBER[4]).disc(16.0, 16.0, 7.5, 7.5, 0x100e16);
            p.done()
        }
        "cone" => {
            let mut p = Pix::new(22, 26, Mat::Rubber);
            p.poly_shade(&[(9.5, 0.0), (12.5, 0.0), (18.0, 23.0), (4.0, 23.0)], |x, y| if (8..13).contains(&y) { WHITE } else { ramp(&ORANGE, 0.9 - (x as f32 - 8.0) * 0.07, x, y) }).rect(0, 23, 22, 3, ORANGE[1]).rect(0, 23, 22, 1, ORANGE[3]);
            p.done()
        }
        "chair" => {
            let mut p = Pix::new(22, 38, Mat::Wood);
            p.tube(0, 0, 3, 38, &WOOD, false).tube(19, 20, 3, 18, &WOOD, false).tube(0, 18, 22, 4, &WOOD, true).rect(3, 3, 2, 14, WOOD[2]).rect(3, 4, 1, 3, WOOD[4]).rect(3, 28, 16, 2, WOOD[1]);
            p.done()
        }
        "table" => {
            let mut p = Pix::new(72, 32, Mat::Wood);
            p.tube(0, 0, 72, 5, &WOOD, true).tube(5, 5, 4, 27, &WOOD, false).tube(63, 5, 4, 27, &WOOD, false).rect(9, 7, 54, 2, WOOD[1]);
            p.done()
        }
        "duck" => made_of(Mat::Rubber, art(&[
            "......rsst......",
            ".....rstttt.....",
            ".....st#tts%%...",
            ".....stttts$....",
            "r....rstts......",
            "rs..rssstss.....",
            "rssssstttttss...",
            "rsstttttsstts...",
            ".rsssttttttss...",
            "..rrsssssssr....",
            "....rrrrrr......",
        ])),
        "bucket" => {
            let mut p = Pix::new(26, 24, Mat::Metal);
            for y in 2..24 {
                let l = (y as f32 * 0.16) as i32;
                p.rect(l, y, 3, 1, STEEL[3]).rect(l, y, 1, 1, STEEL[4]).rect(23 - l, y, 3, 1, STEEL[1]);
            }
            p.rect(3, 21, 20, 3, STEEL[2]).rect(0, 0, 4, 2, STEEL[4]).rect(22, 0, 4, 2, STEEL[2]);
            p.done()
        }

        // ---- wheels and what sits on them ------------------------------------------------
        "wheel_big" => wheel(30, 5, &STEEL),
        "wheel_wood" => {
            let mut p = Pix::new(26, 26, Mat::Wood);
            p.ball(13.0, 13.0, 13.0, 13.0, &WOOD).disc(13.0, 13.0, 9.5, 9.5, WOOD[0]);
            for k in 0..4 {
                let a = V2::from_ang(k as f32 * 0.7854) * 10.0;
                p.line((13.0 - a.x) as i32, (13.0 - a.y) as i32, (13.0 + a.x) as i32, (13.0 + a.y) as i32, WOOD[3]);
            }
            p.disc(13.0, 13.0, 3.0, 3.0, IRON[3]);
            p.done()
        }
        "wheel_small" => wheel(11, 2, &BRASS),
        "truck" => {
            let mut p = Pix::new(150, 54, Mat::Metal);
            // Bed, cab, bonnet.
            p.grad(0, 22, 72, 22, &RUST, 0.75, 0.4, false).rect(0, 22, 72, 2, RUST[4]).grad(72, 2, 34, 42, &RUST, 0.9, 0.42, false).grad(106, 18, 42, 26, &RUST, 0.85, 0.4, false).rect(106, 18, 42, 2, RUST[4]);
            p.cut(72, 0, 3, 3).poly(&[(100.0, 2.0), (106.0, 2.0), (106.0, 18.0)], 0);
            for y in 0..18 {
                for x in 98..108 {
                    if x as f32 > 97.0 + (y as f32) * 0.55 {
                        p.cut(x, y, 1, 1);
                    }
                }
            }
            for x in (6..70).step_by(12) {
                p.rect(x, 25, 1, 16, RUST[1]);
            }
            p.mat(Mat::Glass).poly_shade(&[(78.0, 6.0), (96.0, 6.0), (102.0, 19.0), (78.0, 19.0)], |x, y| if (x + y) % 11 < 2 { GLASS[4] } else { GLASS[2] });
            p.mat(Mat::Metal).rect(88, 23, 7, 2, STEEL[3]).rect(75, 21, 1, 22, RUST[1]).rect(104, 20, 1, 24, RUST[1]).rect(144, 23, 6, 7, lit(0xffe9a8, 160)).rect(0, 27, 3, 6, lit(0xd9413f, 140)).rect(140, 38, 10, 5, STEEL[2]).rect(140, 38, 10, 1, STEEL[4]);
            // Wheel arches.
            for cx in [28.0, 122.0] {
                p.disc(cx, 47.0, 18.0, 18.0, INK);
            }
            for y in 44..54 {
                for x in 0..150 {
                    p.s.clear(x, y);
                }
            }
            p.grain(0.14);
            p.done()
        }
        "cart" => {
            let mut p = boards(92, 22, 7, true, &WOOD);
            p.rect(0, 0, 4, 22, WOOD[1]).rect(88, 0, 4, 22, WOOD[1]).rect(44, 0, 4, 22, WOOD[1]).rim(0.7);
            let bed = p.done();
            let mut p = Pix::new(118, 22, Mat::Wood);
            p.stamp(&bed, 0, 0).tube(92, 12, 26, 3, &WOOD, true);
            p.done()
        }
        "deck" => {
            let mut p = Pix::new(56, 7, Mat::Wood);
            p.poly_shade(&[(0.0, 0.0), (5.0, 2.0), (51.0, 2.0), (56.0, 0.0), (56.0, 2.5), (51.0, 6.0), (5.0, 6.0), (0.0, 2.5)], |x, y| if y <= 2 { RUBBER[3] } else { ramp(&TEAL, 0.8, x, y) });
            p.done()
        }
        _ => super::props2::draw(key).unwrap_or_else(|| {
            // Loud on purpose: a missing drawing should be noticed.
            let mut p = Pix::new(16, 16, Mat::Metal);
            p.rect(0, 0, 16, 16, 0xff00ff).rect(0, 0, 8, 8, 0x101010).rect(8, 8, 8, 8, 0x101010);
            p.done()
        }),
    }
}

const RUST: [u32; 5] = [0x4a2420, 0x7c3b28, 0xa95833, 0xc97a48, 0xe3a673];
