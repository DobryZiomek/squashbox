//! The gourd folk: how each species looks and how sturdy it is.

use crate::gfx::pix::*;
use crate::math::*;

/// Body parts, in the order they are stored.
pub mod part {
    pub const HEAD: usize = 0;
    pub const CHEST: usize = 1;
    pub const BELLY: usize = 2;
    pub const HIP: usize = 3;
    pub const ARM_L: usize = 4;
    pub const FORE_L: usize = 5;
    pub const ARM_R: usize = 6;
    pub const FORE_R: usize = 7;
    pub const THIGH_L: usize = 8;
    pub const SHIN_L: usize = 9;
    pub const FOOT_L: usize = 10;
    pub const THIGH_R: usize = 11;
    pub const SHIN_R: usize = 12;
    pub const FOOT_R: usize = 13;
    pub const COUNT: usize = 14;
    pub const NAMES: [&str; COUNT] = [
        "head",
        "chest",
        "belly",
        "hips",
        "far arm",
        "far hand",
        "near arm",
        "near hand",
        "far thigh",
        "far shin",
        "far foot",
        "near thigh",
        "near shin",
        "near foot",
    ];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Skin {
    Ribs,
    Stripes,
    Bumps,
    Smooth,
    Fibre,
    Shell,
    Stitched,
}

#[derive(Clone, Copy, Debug)]
pub struct Species {
    pub key: &'static str,
    pub name: &'static str,
    pub desc: &'static str,
    pub skin: Skin,
    pub rind: [u32; 5],
    pub limb: [u32; 5],
    /// Exposed pulp, dark to light.
    pub pulp: [u32; 3],
    pub juice: u32,
    pub face: usize,
    /// Head and torso width, limb length multipliers.
    pub wide: f32,
    pub tall: f32,
    /// Damage resistance, how much juice it holds, how fast it leaks.
    pub tough: f32,
    pub volume: f32,
    pub leak: f32,
    pub density: f32,
    pub fric: f32,
    /// Multiplies how easily it burns.
    pub burn: f32,
    pub voice: f32,
    /// Has a wick, a heart-seed and opinions.
    pub living: bool,
}

pub const SPECIES: [Species; 7] = [
    Species {
        key: "pumpkin",
        name: "Pumpkin",
        desc: "Your average gourd about town. Sturdy, cheerful, full of juice.",
        skin: Skin::Ribs,
        rind: pal::ORANGE,
        limb: [0x26402a, 0x3a6136, 0x57863f, 0x7fae4f, 0xb2d274],
        pulp: [0xd97a22, 0xf5a637, 0xffd073],
        juice: 0xf08a1f,
        face: 0,
        wide: 1.0,
        tall: 1.0,
        tough: 1.0,
        volume: 1.0,
        leak: 1.0,
        density: 1.0,
        fric: 0.62,
        burn: 1.0,
        voice: 1.0,
        living: true,
    },
    Species {
        key: "butternut",
        name: "Butternut",
        desc: "Tall, dense and hard to knock over. Takes a beating.",
        skin: Skin::Smooth,
        rind: pal::TAN,
        limb: pal::OLIVE,
        pulp: [0xe08a3a, 0xf5b25a, 0xffd592],
        juice: 0xe9a94a,
        face: 1,
        wide: 0.92,
        tall: 1.16,
        tough: 1.7,
        volume: 1.0,
        leak: 0.7,
        density: 1.3,
        fric: 0.7,
        burn: 0.8,
        voice: 0.72,
        living: true,
    },
    Species {
        key: "melon",
        name: "Melon",
        desc: "Very round, very juicy, very easy to pop.",
        skin: Skin::Stripes,
        rind: [0x1b3d26, 0x2c6335, 0x4d9147, 0x86bf5e, 0xbfe08c],
        limb: [0x33271f, 0x54412c, 0x7d633c, 0xa78a55, 0xccb27c],
        pulp: [0xcf3350, 0xee5566, 0xff8d8a],
        juice: 0xe83a55,
        face: 2,
        wide: 1.18,
        tall: 0.9,
        tough: 0.62,
        volume: 1.7,
        leak: 1.8,
        density: 1.05,
        fric: 0.5,
        burn: 0.55,
        voice: 1.25,
        living: true,
    },
    Species {
        key: "cuke",
        name: "Cucumber",
        desc: "Slim, light and slippery. Panics beautifully.",
        skin: Skin::Bumps,
        rind: [0x173322, 0x245233, 0x3a7a42, 0x63a659, 0x9bcf7e],
        limb: [0x4d5a2a, 0x74873a, 0xa0b552, 0xc9da7b, 0xe9f3ad],
        pulp: [0x9fcf72, 0xc4e79a, 0xe6f7c4],
        juice: 0x9fdc5c,
        face: 3,
        wide: 0.72,
        tall: 1.06,
        tough: 0.75,
        volume: 0.8,
        leak: 1.1,
        density: 0.75,
        fric: 0.2,
        burn: 0.6,
        voice: 1.45,
        living: true,
    },
    Species {
        key: "luffa",
        name: "Luffa",
        desc: "Dried out and spongy. Hardly leaks, soaks up water, burns like paper.",
        skin: Skin::Fibre,
        rind: pal::STRAW,
        limb: [0x5a4a33, 0x857049, 0xb09a66, 0xd2be88, 0xece0b4],
        pulp: [0xd2b36a, 0xe8d08c, 0xf8eabb],
        juice: 0xd8c274,
        face: 1,
        wide: 0.82,
        tall: 1.02,
        tough: 0.9,
        volume: 0.35,
        leak: 0.5,
        density: 0.45,
        fric: 0.85,
        burn: 3.0,
        voice: 1.1,
        living: true,
    },
    Species {
        key: "calabash",
        name: "Calabash",
        desc: "Hard dry shell. Bullets glance off, but hammers crack it.",
        skin: Skin::Shell,
        rind: [0x3a1f1c, 0x5f3327, 0x8c5132, 0xb97a45, 0xe0ac6c],
        limb: [0x2b2420, 0x46392f, 0x6a5846, 0x917c63, 0xb9a487],
        pulp: [0xb99a62, 0xd9bf88, 0xf1e2b8],
        juice: 0xc9824a,
        face: 0,
        wide: 1.04,
        tall: 0.96,
        tough: 2.6,
        volume: 0.7,
        leak: 0.6,
        density: 1.5,
        fric: 0.45,
        burn: 1.3,
        voice: 0.6,
        living: true,
    },
    Species {
        key: "dummy",
        name: "Straw Dummy",
        desc: "Nobody home. For target practice without the guilt.",
        skin: Skin::Stitched,
        rind: pal::CLOTH,
        limb: pal::CLOTH,
        pulp: [0xb98f45, 0xdab865, 0xf3dc97],
        juice: 0xe0c06e,
        face: 4,
        wide: 0.95,
        tall: 1.0,
        tough: 1.2,
        volume: 0.0,
        leak: 0.0,
        density: 0.5,
        fric: 0.8,
        burn: 2.6,
        voice: 1.0,
        living: false,
    },
];

/// Limb pictures plus where the joints sit, in sprite pixels.
pub struct Doll {
    pub sprites: Vec<Sprite>,
    /// Upper (towards the chest) and lower joint of each part.
    pub top: [V2; part::COUNT],
    pub bottom: [V2; part::COUNT],
    pub hip_gap: f32,
    pub shoulder: f32,
}

/// Marks pixels on a limb's inner stem, which bends and snaps like bone.
pub const CORE_ZONE: u8 = 0x40;
/// Marks pixels whose surface has been broken.
pub const SCAR: u8 = 0x80;

fn skin_tone(sp: &Species, u: f32, v: f32, x: i32, y: i32, lobes: f32) -> u32 {
    let round = (1.0 - u * u * 0.8 - v * v * 0.35).max(0.0).sqrt();
    let light = 0.24 + round * 0.46 - (u * 0.13 + v * 0.17);
    match sp.skin {
        Skin::Ribs => {
            // Lobes get narrower towards the sides, like a real pumpkin.
            let a = (u.clamp(-1.0, 1.0).asin() / std::f32::consts::PI + 0.5) * lobes;
            let f = (a.fract() - 0.5).abs() * 2.0;
            let groove = if f > 0.74 { -0.27 } else { 0.1 * (1.0 - f) };
            ramp(&sp.rind, light + groove, x, y)
        }
        Skin::Stripes => {
            let a = u.clamp(-1.0, 1.0).asin() / std::f32::consts::PI * lobes * 1.4;
            let zig = ((y as f32 * 1.1).sin() * 0.17) + hash2(x, y / 2, 5) * 0.1;
            let f = (a + zig + 0.5).rem_euclid(1.0);
            let t = if f < 0.42 { light - 0.38 } else { light + 0.06 };
            ramp(&sp.rind, t, x, y)
        }
        Skin::Bumps => {
            let h = hash2(x / 2, y / 2, 9);
            let t = if h > 0.86 { light + 0.3 } else if h < 0.12 { light - 0.24 } else { light - 0.04 };
            ramp(&sp.rind, t, x, y)
        }
        Skin::Smooth => {
            let t = light + 0.08 + if hash2(x, y, 4) > 0.94 { -0.2 } else { 0.0 };
            ramp(&sp.rind, t, x, y)
        }
        Skin::Fibre => {
            let f = noise2(x as f32 * 0.9, y as f32 * 0.24, 6);
            let ridge = ((u * lobes * 1.6).fract().abs() < 0.2) as i32 as f32;
            ramp(&sp.rind, light + (f - 0.5) * 0.55 - ridge * 0.2, x, y)
        }
        Skin::Shell => {
            let band = (v * 4.0 + 0.3).rem_euclid(2.0);
            if (0.0..0.3).contains(&band) && v.abs() < 0.75 {
                let zig = (x + (y & 1)) % 3 == 0;
                return if zig { sp.rind[4] } else { sp.rind[1] };
            }
            let shine = if u < -0.2 && u > -0.5 && v < -0.1 { 0.24 } else { 0.0 };
            ramp(&sp.rind, light + shine, x, y)
        }
        Skin::Stitched => {
            let weave = if (x + y) & 1 == 0 { 0.05 } else { -0.05 };
            ramp(&sp.rind, light + weave + (hash2(x, y, 3) - 0.5) * 0.12, x, y)
        }
    }
}

fn round_part(sp: &Species, w: i32, h: i32, lobes: f32, squash: f32) -> Sprite {
    let mut p = Pix::new(w, h, Mat::Rind);
    let (cx, cy) = (w as f32 / 2.0, h as f32 / 2.0);
    for y in 0..h {
        for x in 0..w {
            let (u, v) = ((x as f32 + 0.5 - cx) / cx, (y as f32 + 0.5 - cy) / cy);
            // A superellipse: fuller than a circle, softer than a box.
            if u.abs().powf(squash) + v.abs().powf(squash) <= 1.0 {
                p.dot(x, y, skin_tone(sp, u, v, x, y, lobes));
            }
        }
    }
    p.rim(0.72);
    p.done()
}

fn head(sp: &Species, w: i32, h: i32) -> Sprite {
    let stem = 4;
    let body = round_part(sp, w, h, 5.0, 2.3);
    let mut p = Pix::new(w, h + stem, Mat::Rind);
    let mid = w / 2;
    match sp.skin {
        Skin::Stitched => {
            // A floppy straw topknot.
            p.shades(mid - 3, 0, &pal::STRAW, &["1.3.2.1", ".23.32.", ".12321.", "..232.."]);
        }
        Skin::Smooth | Skin::Shell => {
            p.shades(mid - 2, 0, &pal::BROWN, &["..34.", ".231.", ".231.", "12321"]);
        }
        _ => {
            p.shades(mid - 2, 0, &pal::OLIVE, &["...43", "..32.", ".231.", "12321"]);
            p.shades(mid - 7, 1, &pal::GREEN, &[".343.", "23433", ".121."]);
        }
    }
    p.stamp(&body, 0, stem);
    p.done()
}

/// Arms and legs: a tapering vine with a leafy cuff.
fn limb(sp: &Species, w: i32, h: i32, cuff: bool, hand: bool) -> Sprite {
    let extra = if hand { 1 } else { 0 };
    let mut p = Pix::new(w + extra * 2, h, Mat::Rind);
    let cx = (w + extra * 2) as f32 / 2.0;
    let r = w as f32 / 2.0;
    let palm = h as f32 - 3.5;
    for y in 0..h {
        for x in 0..w + extra * 2 {
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            let yy = fy.clamp(r, h as f32 - r);
            let d = (fx - cx).span(fy - yy) / r;
            let node = (y % 5 == 3) as i32 as f32;
            if hand && fy > palm - 2.0 {
                let d = ((fx - cx) / 3.4).span((fy - palm) / 3.4);
                if d <= 1.0 {
                    p.dot(x, y, ramp(&sp.limb, 0.82 - (fx - cx) * 0.06 - (fy - palm) * 0.05, x, y));
                }
            } else if d <= 1.0 {
                let u = (fx - cx) / r;
                p.dot(x, y, ramp(&sp.limb, 0.66 - (u + 0.25).abs() * 0.42 - node * 0.16, x, y));
            }
        }
    }
    p.rim(0.74);
    if hand {
        // The gap between thumb and fingers.
        let (x, y) = (w / 2 + extra + 1, h - 2);
        p.dot(x, y + 1, sp.limb[0]).dot(x, y, sp.limb[1]);
    }
    if cuff {
        let ramp5 = if sp.skin == Skin::Stitched { &pal::STRAW } else { &pal::GREEN };
        let rows: &[&str] = if w > 5 { &[".2332.", "343433", "2.12.2"] } else { &[".232.", "34343", "2.1.2"] };
        p.shades(extra, 0, ramp5, rows);
    }
    p.done()
}

fn foot(sp: &Species) -> Sprite {
    let mut p = Pix::new(10, 5, Mat::Rind);
    let r = if sp.skin == Skin::Stitched { &pal::STRAW } else { &pal::BROWN };
    p.shades(0, 0, r, &[".1332.....", "123443321.", "1233333332", "1122222221", ".00111100."]);
    p.done()
}

fn mark_core(s: &mut Sprite, x0: f32, x1: f32, y0: f32, y1: f32) {
    for y in 0..s.h {
        for x in 0..s.w {
            let (fx, fy) = ((x as f32 + 0.5) / s.w as f32, (y as f32 + 0.5) / s.h as f32);
            let i = (y * s.w + x) as usize;
            if s.mat[i] != 0 && fx >= x0 && fx <= x1 && fy >= y0 && fy <= y1 {
                s.mat[i] |= CORE_ZONE;
            }
        }
    }
}

/// Paint every part of one species.
pub fn doll(sp: &Species) -> Doll {
    let wide = |x: f32| (x * sp.wide).round().max(5.0) as i32;
    let tall = |x: f32| (x * sp.tall).round() as i32;
    let slim = |x: f32| (x * sp.wide.clamp(0.85, 1.05)).round().max(4.0) as i32;
    let mut s: Vec<Sprite> = Vec::with_capacity(part::COUNT);
    s.push(head(sp, wide(20.0), if sp.skin == Skin::Stripes { 17 } else { 16 }));
    s.push(round_part(sp, wide(14.0), tall(12.0), 4.0, 2.6));
    s.push(round_part(sp, wide(12.0), tall(9.0), 3.0, 2.6));
    s.push(round_part(sp, wide(13.0), tall(8.0), 3.0, 2.6));
    let arm = limb(sp, slim(5.0), tall(12.0), true, false);
    let fore = limb(sp, slim(5.0), tall(13.0), false, true);
    let thigh = limb(sp, slim(6.0), tall(13.0), true, false);
    let shin = limb(sp, slim(5.0), tall(13.0), false, false);
    // The far side is painted darker, as if in the body's shadow.
    let far = |s: &Sprite| {
        let mut f = s.clone();
        for c in &mut f.col {
            if *c != 0 {
                *c = dim(mix(*c, 0x2a2040, 0.12), 0.74).max(1);
            }
        }
        f
    };
    s.push(far(&arm));
    s.push(far(&fore));
    s.push(arm);
    s.push(fore);
    let ft = foot(sp);
    s.push(far(&thigh));
    s.push(far(&shin));
    s.push(far(&ft));
    s.push(thigh);
    s.push(shin);
    s.push(ft);
    for (i, sprite) in s.iter_mut().enumerate() {
        match i {
            part::HEAD => mark_core(sprite, 0.36, 0.64, 0.42, 0.8),
            part::CHEST | part::BELLY | part::HIP => mark_core(sprite, 0.4, 0.6, 0.0, 1.0),
            part::FOOT_L | part::FOOT_R => mark_core(sprite, 0.1, 0.6, 0.3, 0.7),
            _ => mark_core(sprite, 0.38, 0.62, 0.0, 1.0),
        }
    }
    let mut top = [V2::ZERO; part::COUNT];
    let mut bottom = [V2::ZERO; part::COUNT];
    for i in 0..part::COUNT {
        let (w, h) = (s[i].w as f32, s[i].h as f32);
        (top[i], bottom[i]) = match i {
            part::HEAD => (v2(w / 2.0, 2.0), v2(w / 2.0, h - 0.5)),
            part::CHEST | part::BELLY | part::HIP => (v2(w / 2.0, 1.2), v2(w / 2.0, h - 1.2)),
            part::FOOT_L | part::FOOT_R => (v2(3.0, 1.0), v2(3.0, 5.0)),
            part::FORE_L | part::FORE_R => (v2(w / 2.0, 2.0), v2(w / 2.0, h - 3.5)),
            _ => (v2(w / 2.0, 2.0), v2(w / 2.0, h - 2.0)),
        };
    }
    Doll { sprites: s, top, bottom, hip_gap: 2.6 * sp.wide, shoulder: (6.2 * sp.wide).max(4.4) }
}

/// Where every part is on a sheet that shows them all, and how large that is.
pub fn layout(d: &Doll) -> ((i32, i32), [(i32, i32); part::COUNT]) {
    use part::*;
    // Trunk, near limbs, far limbs.
    const ROWS: [&[usize]; 3] = [&[HEAD, CHEST, BELLY, HIP], &[ARM_R, FORE_R, THIGH_R, SHIN_R, FOOT_R], &[ARM_L, FORE_L, THIGH_L, SHIN_L, FOOT_L]];
    let mut at = [(0, 0); COUNT];
    let (mut wide, mut y) = (0, 2);
    for row in ROWS {
        let (mut x, mut tall) = (2, 0);
        for &i in row {
            at[i] = (x, y);
            x += d.sprites[i].w + 3;
            tall = tall.max(d.sprites[i].h);
        }
        wide = wide.max(x - 1);
        y += tall + 3;
    }
    ((wide, y - 1), at)
}

/// All parts next to each other, as a start for somebody who wants to paint their own.
pub fn sheet(d: &Doll) -> Sprite {
    let ((w, h), at) = layout(d);
    let mut s = Sprite::new(w, h);
    for (part, (x, y)) in d.sprites.iter().zip(at) {
        for j in 0..part.h {
            for i in 0..part.w {
                if part.get(i, j) != 0 {
                    s.put(x + i, y + j, part.get(i, j), Mat::Rind);
                }
            }
        }
    }
    s
}

/// Take the pictures of all parts from such a sheet.
pub fn repaint(d: &mut Doll, s: &Sprite) {
    let (_, at) = layout(d);
    for (part, (x, y)) in d.sprites.iter_mut().zip(at) {
        let mut new = part.clone();
        for j in 0..part.h {
            for i in 0..part.w {
                let (k, c) = ((j * part.w + i) as usize, s.get(x + i, y + j));
                // The stem inside stays where it is, whatever is painted over it.
                new.mat[k] = if c == 0 { 0 } else if part.mat[k] != 0 { part.mat[k] } else { Mat::Rind as u8 };
                new.col[k] = c;
            }
        }
        // Nobody can do without a limb altogether.
        if new.count() >= 12 {
            *part = new;
        }
    }
}

/// What a face is doing right now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mood {
    Happy,
    Calm,
    Blink,
    Hurt,
    Scared,
    Asleep,
    Dead,
}

type Art = &'static [&'static str];

/// Left eye (the right one is mirrored) and mouth.
fn features(style: usize, mood: Mood) -> (Art, Art) {
    const SHUT: Art = &["...", "...", "###"];
    const WINCE: Art = &["#..", ".##", "#.."];
    const HUGE: Art = &["###", "#.#", "###"];
    const CROSS: Art = &["#.#", ".#.", "#.#"];
    const NAP: Art = &["...", "#.#", ".#."];
    let open: Art = match style {
        0 => &[".#.", "###", "###"],
        1 => &["##.", "###", ".##"],
        2 => &[".#.", "###", ".#."],
        3 => &["...", "###", ".##"],
        _ => CROSS,
    };
    let (grin, flat): (Art, Art) = match style {
        0 => (&["#.#.#.#", "#######", ".#.#.#."], &["#.....#", ".#####.", "..#.#.."]),
        1 => (&["#.....#", "##.#.##", ".#####."], &[".......", "#######", ".#...#."]),
        2 => (&[".......", "#######", ".#####."], &[".......", ".#####.", "......."]),
        3 => (&[".......", "#....#.", ".####.."], &[".......", "..####.", "......."]),
        _ => (&[".......", "#.#.#.#", "......."], &[".......", "#.#.#.#", "......."]),
    };
    const OW: Art = &[".......", ".##.##.", "#..#..#"];
    const SCREAM: Art = &["..###..", ".#####.", "..###.."];
    const SMALL: Art = &[".......", "..###..", "......."];
    match mood {
        Mood::Happy => (open, grin),
        Mood::Calm => (open, flat),
        Mood::Blink => (SHUT, flat),
        Mood::Hurt => (WINCE, OW),
        Mood::Scared => (HUGE, SCREAM),
        Mood::Asleep => (NAP, SMALL),
        Mood::Dead => (CROSS, flat),
    }
}

/// A face carved into a head sprite. `glow` is the candle inside, 0..1. Pixels are only drawn
/// where unbroken rind is left. `look` shifts the features sideways.
pub fn face(head: &Sprite, style: usize, mood: Mood, glow: f32, look: i32) -> Sprite {
    let mut f = Sprite::new(head.w, head.h);
    let (eye, mouth) = features(style, mood);
    let cx = head.w / 2 + look;
    let gap = if head.w < 15 { 1 } else { 2 };
    let ey = head.h - 12;
    let g = clamp01(glow);
    let dark = 0x2b1512;
    let hot = |deep: bool| {
        let c = if deep { pal::AMBER } else { 0xffe27a };
        mix(dark, c, g) & 0xff_ffff | ((g * 255.0) as u32) << 24
    };
    let whole = |x: i32, y: i32| {
        head.inside(x, y) && {
            let m = head.mat[(y * head.w + x) as usize];
            m != 0 && m & SCAR == 0
        }
    };
    let mut put = |x: i32, y: i32, deep: bool| {
        if whole(x, y) {
            f.put(x, y, hot(deep), Mat::Rind);
        }
    };
    for (j, row) in eye.iter().enumerate() {
        for (i, ch) in row.bytes().enumerate() {
            if ch == b'#' {
                put(cx - gap - 3 + i as i32, ey + j as i32, j == 0);
                put(cx + gap + 2 - i as i32, ey + j as i32, j == 0);
            }
        }
    }
    for (j, row) in mouth.iter().enumerate() {
        for (i, ch) in row.bytes().enumerate() {
            if ch == b'#' {
                put(cx - 4 + i as i32 + (head.w & 1), ey + 5 + j as i32, j == 2);
            }
        }
    }
    // The cut edge: a dark lip around every opening keeps faces readable on pale rinds.
    let cut = f.clone();
    for y in 0..f.h {
        for x in 0..f.w {
            if cut.get(x, y) == 0 && whole(x, y) {
                let above = cut.get(x, y + 1) != 0;
                let beside = cut.get(x - 1, y) != 0 || cut.get(x + 1, y) != 0 || cut.get(x, y - 1) != 0;
                if above || beside {
                    f.put(x, y, mix(head.get(x, y) & 0xff_ffff, 0x3a160e, if above { 0.72 } else { 0.46 }), Mat::Rind);
                }
            }
        }
    }
    f
}
