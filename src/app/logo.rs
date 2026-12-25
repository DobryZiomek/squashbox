//! The game's name in fat, squashy letters.

use crate::gfx::canvas::{alpha, solid, Canvas};
use crate::gfx::pix::*;
use crate::math::*;
use std::sync::OnceLock;

type Path = Vec<(f32, f32)>;

/// An arc in degrees: 0 is right, 90 is down.
fn arc(cx: f32, cy: f32, rx: f32, ry: f32, a0: f32, a1: f32) -> Path {
    (0..=16)
        .map(|i| {
            let a = (a0 + (a1 - a0) * i as f32 / 16.0).to_radians();
            (cx + rx * a.cos(), cy + ry * a.sin())
        })
        .collect()
}

/// Letters as brush strokes in a unit box, and how wide each one is compared to its height.
fn strokes(ch: char) -> (f32, Vec<Path>) {
    match ch {
        'S' => (0.6, vec![arc(0.5, 0.26, 0.46, 0.26, -28.0, -270.0), arc(0.5, 0.75, 0.46, 0.25, -90.0, 150.0)]),
        'Q' => (0.74, vec![arc(0.5, 0.5, 0.5, 0.5, 0.0, 360.0), vec![(0.6, 0.68), (1.0, 1.06)]]),
        'U' => {
            let mut u = vec![(0.0, 0.0)];
            u.extend(arc(0.5, 0.62, 0.5, 0.38, 180.0, 0.0));
            u.push((1.0, 0.0));
            (0.66, vec![u])
        }
        'A' => (0.72, vec![vec![(0.0, 1.0), (0.42, 0.0), (0.58, 0.0), (1.0, 1.0)], vec![(0.2, 0.64), (0.8, 0.64)]]),
        'H' => (0.64, vec![vec![(0.0, 0.0), (0.0, 1.0)], vec![(1.0, 0.0), (1.0, 1.0)], vec![(0.0, 0.5), (1.0, 0.5)]]),
        'B' => {
            let mut top = vec![(0.0, 0.0)];
            top.extend(arc(0.46, 0.24, 0.42, 0.24, -90.0, 90.0));
            top.push((0.0, 0.48));
            let mut low = vec![(0.0, 0.48)];
            low.extend(arc(0.5, 0.74, 0.5, 0.26, -90.0, 90.0));
            low.push((0.0, 1.0));
            (0.6, vec![vec![(0.0, 0.0), (0.0, 1.0)], top, low])
        }
        _ => (0.64, vec![vec![(0.0, 0.0), (1.0, 1.0)], vec![(1.0, 0.0), (0.0, 1.0)]]),
    }
}

const TALL: f32 = 32.0;
const FAT: f32 = 5.4;
const EDGE: f32 = 2.0;

fn letter(ch: char) -> Sprite {
    let (wide, paths) = strokes(ch);
    let pad = FAT + EDGE + 1.0;
    let (sx, sy) = (TALL * wide, TALL);
    let segs: Vec<(V2, V2)> = paths
        .iter()
        .flat_map(|p| p.windows(2).map(|w| (v2(w[0].0 * sx + pad, w[0].1 * sy + pad), v2(w[1].0 * sx + pad, w[1].1 * sy + pad))).collect::<Vec<_>>())
        .collect();
    let dist = |p: V2| {
        segs.iter()
            .map(|&(a, b)| {
                let d = b - a;
                let t = clamp01((p - a).dot(d) / d.len2().max(1e-6));
                (p - a - d * t).len()
            })
            .fold(f32::MAX, f32::min)
    };
    let extra = if ch == 'Q' { 3.0 } else { 0.0 };
    let mut s = Sprite::new((sx + pad * 2.0) as i32, (sy + pad * 2.0 + extra) as i32);
    for y in 0..s.h {
        for x in 0..s.w {
            let p = v2(x as f32 + 0.5, y as f32 + 0.5);
            let d = dist(p);
            if d < FAT {
                // Rounded like a balloon, lit from the upper left.
                let n = v2(dist(p + v2(1.0, 0.0)) - dist(p - v2(1.0, 0.0)), dist(p + v2(0.0, 1.0)) - dist(p - v2(0.0, 1.0))) * 0.5;
                let bulge = d / FAT;
                let face = -(n.x * 0.55 + n.y * 0.83) * bulge;
                let t = 0.6 + face * 0.52 - (y as f32 / s.h as f32 - 0.5) * 0.3;
                s.put(x, y, ramp(&pal::ORANGE, t, x, y), Mat::Rind);
            } else if d < FAT + EDGE {
                s.put(x, y, 0x3a1420, Mat::Rind);
            }
        }
    }
    s
}

/// The O: a lantern pumpkin, a little bigger than the letters.
fn pumpkin(blink: bool) -> Sprite {
    let mut p = Pix::new(50, 52, Mat::Rind);
    let (cx, cy, rx, ry) = (25.0, 29.0, 22.0, 19.5);
    p.disc(cx, cy, rx + 2.0, ry + 2.0, 0x3a1420);
    p.shade_disc(cx, cy, rx, ry, |u, v, (x, y)| {
        // Ribs bulge towards the viewer and get narrower at the sides.
        let across = u / (1.0 - v * v * 0.85).max(0.05).sqrt();
        let rib = (across.clamp(-1.0, 1.0).asin() * 3.4).cos().abs();
        let round = -(u * 0.5 + v * 0.8);
        ramp(&pal::ORANGE, 0.42 + round * 0.4 + rib * 0.22, x, y)
    });
    // Stem.
    p.poly(&[(20.0, 12.0), (23.0, 1.0), (33.0, 0.0), (32.0, 5.0), (29.0, 6.0), (30.0, 12.0)], 0x1b2a20);
    p.poly(&[(22.0, 11.0), (24.5, 2.5), (31.0, 1.5), (30.5, 4.0), (27.0, 5.0), (28.0, 11.0)], pal::GREEN[2]);
    p.line(24, 9, 25, 4, pal::GREEN[4]);
    // Face.
    let (dark, glow) = (0x5a1c12, lit(pal::GLOW, 255));
    if blink {
        for x in [12, 29] {
            p.rect(x, 27, 9, 2, dark);
        }
    } else {
        for (a, b, c) in [((11.0, 30.0), (17.0, 19.0), (22.0, 30.0)), ((28.0, 30.0), (33.0, 19.0), (39.0, 30.0))] {
            p.poly(&[a, b, c], dark);
        }
        for (a, b, c) in [((13.0, 30.0), (17.5, 22.0), (22.0, 30.0)), ((28.0, 30.0), (33.0, 22.0), (37.5, 30.0))] {
            p.poly(&[a, b, c], glow);
        }
    }
    p.poly(&[(9.0, 33.5), (16.0, 37.0), (34.0, 37.0), (41.0, 33.5), (36.0, 43.0), (29.0, 46.0), (21.0, 46.0), (14.0, 43.0)], dark);
    p.poly(&[(11.0, 35.5), (17.0, 38.5), (33.0, 38.5), (39.0, 35.5), (35.0, 42.0), (29.0, 45.0), (21.0, 45.0), (15.0, 42.0)], glow);
    // Two teeth.
    p.rect(20, 38, 4, 3, pal::ORANGE[2]);
    p.rect(27, 41, 4, 4, pal::ORANGE[2]);
    p.done()
}

struct Set {
    letters: Vec<Sprite>,
    open: Sprite,
    shut: Sprite,
}

const NAME: &str = "SQUASHB*X";

fn set() -> &'static Set {
    static S: OnceLock<Set> = OnceLock::new();
    S.get_or_init(|| Set { letters: NAME.chars().map(|c| if c == '*' { Sprite::default() } else { letter(c) }).collect(), open: pumpkin(false), shut: pumpkin(true) })
}

/// Draw stretched, with the middle of the bottom edge at (x, y).
fn stretched(c: &mut Canvas, s: &Sprite, x: f32, y: f32, sx: f32, sy: f32, flat: Option<u32>) {
    let (w, h) = ((s.w as f32 * sx).round().max(1.0) as i32, (s.h as f32 * sy).round().max(1.0) as i32);
    let (ox, oy) = ((x - w as f32 * 0.5).round() as i32, (y - h as f32).round() as i32);
    for j in 0..h {
        let v = ((j as f32 + 0.5) / sy) as i32;
        for i in 0..w {
            let u = ((i as f32 + 0.5) / sx) as i32;
            let p = s.get(u.min(s.w - 1), v.min(s.h - 1));
            if p != 0 {
                c.dot(ox + i, oy + j, flat.unwrap_or(solid(p)));
            }
        }
    }
}

pub const HIGH: i32 = 56;

/// The whole logo, `t` seconds after it was first shown. `y` is the ground the letters stand on.
pub fn draw(c: &mut Canvas, cx: i32, y: i32, t: f32) {
    let set = set();
    let gap = 10.0;
    let wide = |i: usize| if set.letters[i].w == 0 { set.open.w as f32 - 2.0 } else { set.letters[i].w as f32 };
    let total: f32 = (0..NAME.len()).map(|i| wide(i) - gap).sum::<f32>() + gap;
    for shadow in [true, false] {
        let mut x = cx as f32 - total * 0.5;
        for i in 0..NAME.len() {
            let w = wide(i);
            // Letters drop in one after another, squash as they land, and later take turns hopping.
            let s = t - 0.25 - i as f32 * 0.085;
            let fall = 0.42;
            let (up, squash) = if s < 0.0 {
                (240.0, 0.0)
            } else if s < fall {
                let k = 1.0 - (s / fall) * (s / fall);
                (k * 240.0, -0.12)
            } else {
                let r = s - fall;
                let ring = 0.34 * (-r * 5.5).exp() * (r * 21.0).cos();
                let beat = (t * 0.45 - i as f32 * 0.055).rem_euclid(2.6);
                let hop = if r > 2.0 && beat < 0.32 { (beat / 0.32 * std::f32::consts::PI).sin() } else { 0.0 };
                let land = if r > 2.0 && (0.32..0.62).contains(&beat) { (1.0 - (beat - 0.32) / 0.3) * 0.12 } else { 0.0 };
                (hop * 7.0, ring + land - hop * 0.05)
            };
            let (sx, sy) = (1.0 + squash * 0.6, 1.0 - squash);
            let big = set.letters[i].w == 0;
            let spr = if !big {
                &set.letters[i]
            } else if (t * 0.31).fract() > 0.965 {
                &set.shut
            } else {
                &set.open
            };
            let mid = x + w * 0.5 - gap * 0.5 + gap * 0.5;
            let foot = y as f32 + if big { 2.0 } else { 0.0 };
            if shadow {
                stretched(c, spr, mid + 2.0, foot + 4.0 - up, sx, sy, Some(alpha(0x120a18, 120)));
            } else {
                stretched(c, spr, mid, foot - up, sx, sy, None);
            }
            x += w - gap;
        }
    }
}

/// The icon as a file of the kind that the end of its name asks for: `.icns` for macOS, `.png` for a
/// plain picture, else what gets built into the Windows program.
pub fn icon_file(name: &str) -> Vec<u8> {
    use crate::gfx::png;
    if name.ends_with(".png") {
        return png::cutout(&icon(256));
    }
    if name.ends_with(".icns") {
        // Some sizes go in twice, because sharp screens ask for them under another name.
        let all: [(&[u8; 4], i32); 8] = [(b"ic11", 32), (b"ic12", 64), (b"ic07", 128), (b"ic13", 256), (b"ic08", 256), (b"ic14", 512), (b"ic09", 512), (b"ic10", 1024)];
        return png::icns(&all.map(|(name, n)| (name, icon(n))));
    }
    png::icon(&[16, 24, 32, 48, 64, 256].map(icon))
}

/// A square program icon of any size, made from the O.
pub fn icon(size: i32) -> Sprite {
    let p = pumpkin(false);
    let mut s = Sprite::new(size, size);
    let k = 52.0 / size as f32;
    for y in 0..size {
        for x in 0..size {
            let (u, v) = (((x as f32 + 0.5) * k - 1.0) as i32, ((y as f32 + 0.5) * k) as i32);
            let c = p.get(u, v);
            if c != 0 {
                s.put(x, y, c, Mat::Rind);
            }
        }
    }
    s
}
