//! The solid parts of a map: textured in 64x64 chunks, paintable, and quick to query.

use super::dress::Set;
use super::pix::*;
use crate::jobs;
use crate::math::*;
use std::sync::Arc;

pub const CHUNK: i32 = 64;
const N: usize = (CHUNK * CHUNK) as usize;
/// How far a chunk looks past its own border.
const PAD: i32 = 16;

/// What a piece of the map is made of. New ones go to the end, the ground remembers its number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Skin {
    Soil,
    Rock,
    Brick,
    Planks,
    Tiles,
    Moon,
    Asphalt,
    Concrete,
    /// Steel plates with rivets.
    Plate,
    Snow,
    /// Red sandstone in layers.
    Sand,
    Cobble,
    /// Roofs.
    Shingle,
    Ice,
    /// Shines by itself.
    Crystal,
    Basalt,
    Plaster,
    /// The side of a ship.
    Hull,
    BoxRed,
    BoxBlue,
    BoxYellow,
    /// Soil under brown and orange grass.
    Autumn,
    /// Black, wet earth.
    Swamp,
    /// Yellow sand.
    Dune,
    /// Purple earth and blue grass. Not from around here.
    Strange,
    /// Large cut stones, like castles are made of.
    Ashlar,
    /// Carved stones that the jungle wants back.
    Ruin,
    /// Red earth under very green grass.
    Jungle,
    /// Pink, and full of holes that something lives in.
    Reef,
    /// The white hull of a space station.
    Panel,
    /// Polished, with veins in it.
    Marble,
    /// A red carpet, and stone below it.
    Carpet,
    /// Black crust that glows in its cracks.
    Ember,
    /// It is cheese.
    Cheese,
}

/// The grass, the earth and the pebbles of a kind of soil.
fn turf(s: Skin) -> Option<[&'static [u32; 5]; 3]> {
    Some(match s {
        Skin::Soil => [&pal::GREEN, &pal::BROWN, &pal::STONE],
        Skin::Autumn => [&[0x5c3018, 0x8c4c20, 0xbc7830, 0xdca048, 0xf4cc78], &[0x2a1a1a, 0x46302a, 0x64463a, 0x86624c, 0xa88468], &pal::STONE],
        Skin::Swamp => [&[0x1e2a1a, 0x34442a, 0x54663a, 0x7c8e4c, 0xaaba6c], &[0x12121a, 0x1e2026, 0x2e3232, 0x424840, 0x5e6654], &[0x26282c, 0x3c4040, 0x565c56, 0x747c70, 0x98a08c]],
        Skin::Strange => [&[0x16405a, 0x1e6c80, 0x30a0a4, 0x66d0c0, 0xb4f4dc], &[0x1c1434, 0x30204e, 0x48306c, 0x66488e, 0x8a68b0], &[0x3a2a64, 0x5a3e90, 0x8460bc, 0xb088e0, 0xdcc0fa]],
        Skin::Jungle => [&[0x10342a, 0x1a5236, 0x2c7a3e, 0x58a848, 0xa4d860], &[0x321a1c, 0x542a26, 0x7c4030, 0xa45e40, 0xc88a5c], &pal::STONE],
        _ => return None,
    })
}

/// What a skin sounds like when something lands on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Voice {
    Soft,
    Wood,
    Stone,
    Metal,
    Ice,
}

impl Skin {
    pub const ALL: [Skin; 34] = [
        Skin::Soil,
        Skin::Rock,
        Skin::Brick,
        Skin::Planks,
        Skin::Tiles,
        Skin::Moon,
        Skin::Asphalt,
        Skin::Concrete,
        Skin::Plate,
        Skin::Snow,
        Skin::Sand,
        Skin::Cobble,
        Skin::Shingle,
        Skin::Ice,
        Skin::Crystal,
        Skin::Basalt,
        Skin::Plaster,
        Skin::Hull,
        Skin::BoxRed,
        Skin::BoxBlue,
        Skin::BoxYellow,
        Skin::Autumn,
        Skin::Swamp,
        Skin::Dune,
        Skin::Strange,
        Skin::Ashlar,
        Skin::Ruin,
        Skin::Jungle,
        Skin::Reef,
        Skin::Panel,
        Skin::Marble,
        Skin::Carpet,
        Skin::Ember,
        Skin::Cheese,
    ];

    pub fn from_u8(x: u8) -> Skin {
        Skin::ALL.get(x as usize).copied().unwrap_or(Skin::Soil)
    }
    /// For the files of mods.
    pub fn name(self) -> &'static str {
        const N: [&str; 34] = [
            "soil", "rock", "brick", "planks", "tiles", "moon", "asphalt", "concrete", "plate", "snow", "sand", "cobble", "shingle", "ice", "crystal", "basalt", "plaster", "hull", "boxred", "boxblue", "boxyellow", "autumn", "swamp", "dune", "strange", "ashlar", "ruin", "jungle",
            "reef", "panel", "marble", "carpet", "ember", "cheese",
        ];
        N[self as usize]
    }

    pub fn fric(self) -> f32 {
        match self {
            Skin::Tiles => 0.6,
            Skin::Ice => 0.03,
            Skin::Snow => 0.16,
            Skin::Plate | Skin::Hull | Skin::BoxRed | Skin::BoxBlue | Skin::BoxYellow | Skin::Panel => 0.55,
            Skin::Crystal | Skin::Marble => 0.4,
            _ => 0.8,
        }
    }
    /// Colour of the dust it gives off.
    pub fn dust(self) -> u32 {
        match self {
            Skin::Soil => 0x8a6a4a,
            Skin::Rock => 0x9a969e,
            Skin::Brick => 0x9c6a5a,
            Skin::Planks => 0xb08a5a,
            Skin::Tiles => 0xaab4c4,
            Skin::Moon => 0x9a86b0,
            Skin::Asphalt => 0x6a6874,
            Skin::Concrete => 0xaaa6a8,
            Skin::Plate | Skin::Hull => 0x9aa1b3,
            Skin::Snow | Skin::Ice => 0xeef6fc,
            Skin::Sand => 0xd49a6a,
            Skin::Cobble => 0x9a9288,
            Skin::Shingle => 0x9a5a4a,
            Skin::Crystal => 0xb8d8f0,
            Skin::Basalt => 0x5a5460,
            Skin::Plaster => 0xe0d4bc,
            Skin::BoxRed => 0xb06050,
            Skin::BoxBlue => 0x5a7ab0,
            Skin::BoxYellow => 0xd0a850,
            Skin::Autumn => 0x9a6a4a,
            Skin::Swamp => 0x4a4c42,
            Skin::Dune => 0xe0c088,
            Skin::Strange => 0x7a5aa0,
            Skin::Ashlar | Skin::Carpet => 0xa89e90,
            Skin::Ruin => 0x8a8a68,
            Skin::Jungle => 0x8a4c38,
            Skin::Reef => 0xd8b09c,
            Skin::Panel => 0xc4ccd8,
            Skin::Marble => 0xe6e4e8,
            Skin::Ember => 0x50424c,
            Skin::Cheese => 0xf4bc44,
        }
    }
    pub fn voice(self) -> Voice {
        match self {
            Skin::Soil | Skin::Snow | Skin::Autumn | Skin::Swamp | Skin::Dune | Skin::Strange | Skin::Jungle | Skin::Carpet | Skin::Cheese => Voice::Soft,
            Skin::Planks | Skin::Shingle => Voice::Wood,
            Skin::Plate | Skin::Hull | Skin::BoxRed | Skin::BoxBlue | Skin::BoxYellow | Skin::Panel => Voice::Metal,
            Skin::Ice | Skin::Crystal => Voice::Ice,
            _ => Voice::Stone,
        }
    }
    /// Do bullets bounce off it?
    pub fn hard(self) -> bool {
        self.voice() != Voice::Soft && !matches!(self, Skin::Planks | Skin::Moon | Skin::Shingle | Skin::Plaster)
    }
}

/// A solid convex piece of the map, corners in world pixels.
#[derive(Clone, Debug, PartialEq)]
pub struct Block {
    pub pts: Vec<V2>,
    pub skin: Skin,
}

impl Block {
    pub fn rect(x0: f32, y0: f32, x1: f32, y1: f32, skin: Skin) -> Block {
        Block { pts: vec![v2(x0, y0), v2(x1, y0), v2(x1, y1), v2(x0, y1)], skin }
    }
    /// The corners may go around either way.
    pub fn poly(pts: &[(f32, f32)], skin: Skin) -> Block {
        let mut pts: Vec<V2> = pts.iter().map(|p| v2(p.0, p.1)).collect();
        let n = pts.len();
        if (0..n).map(|i| pts[i].cross(pts[(i + 1) % n])).sum::<f32>() < 0.0 {
            pts.reverse();
        }
        Block { pts, skin }
    }
    pub fn has(&self, p: V2) -> bool {
        let n = self.pts.len();
        (0..n).all(|i| (self.pts[(i + 1) % n] - self.pts[i]).cross(p - self.pts[i]) >= 0.0)
    }
    pub fn aabb(&self) -> Aabb {
        self.pts.iter().fold(Aabb { lo: self.pts[0], hi: self.pts[0] }, |a, &p| Aabb { lo: a.lo.min(p), hi: a.hi.max(p) })
    }
}

#[derive(Clone)]
pub struct Chunk {
    /// Painted walls and furniture behind everything.
    pub back: Option<Box<[u32]>>,
    pub col: Option<Box<[u32]>>,
    /// Grass and the like that hangs over whatever stands behind it.
    pub front: Option<Box<[u32]>>,
    pub solid: [u64; CHUNK as usize],
    /// Changes whenever the pixels do. Squares with the same number look the same.
    pub stamp: u32,
}

/// Copies share their squares until one of them gets stained.
#[derive(Clone, Default)]
pub struct Terrain {
    cols: i32,
    rows: i32,
    chunks: Vec<Option<Arc<Chunk>>>,
}

impl Terrain {
    /// Paint all of it, or `only` the squares that touch one part of the map.
    pub fn build(bounds: V2, blocks: &[Block], set: Set, only: Option<Aabb>) -> Terrain {
        let (cols, rows) = ((bounds.x / CHUNK as f32).ceil() as i32, (bounds.y / CHUNK as f32).ceil() as i32);
        let n = (cols * rows) as usize;
        let boxes: Vec<Aabb> = blocks.iter().map(|b| b.aabb()).collect();
        let dressed = set.done(only);
        let parts = jobs::map_ranges(n, 32, |r| {
            r.map(|i| {
                let (cx, cy) = (i as i32 % cols, i as i32 / cols);
                let o = v2((cx * CHUNK) as f32, (cy * CHUNK) as f32);
                // Look a little past the edges so grass and shading line up between chunks.
                let area = Aabb { lo: o, hi: o + v2(CHUNK as f32, CHUNK as f32) }.grow(18.0);
                if only.is_some_and(|a| !a.hits(&area)) {
                    return None;
                }
                let near: Vec<&Block> = blocks.iter().zip(&boxes).filter(|(_, b)| b.hits(&area)).map(|(b, _)| b).collect();
                let (x, y) = (cx * CHUNK, cy * CHUNK);
                let front = dressed.layer(x, y, CHUNK, true);
                let mut c = Chunk::paint(x, y, &near, front);
                // What is behind solid ground needn't be painted.
                if c.as_ref().is_none_or(|c| c.solid.iter().any(|&r| r != u64::MAX)) {
                    if let Some(back) = dressed.layer(x, y, CHUNK, false) {
                        c.get_or_insert_with(Chunk::empty).back = Some(back);
                    }
                }
                c.map(Arc::new)
            })
            .collect::<Vec<_>>()
        });
        Terrain { cols, rows, chunks: parts.into_iter().flatten().collect() }
    }

    #[inline(always)]
    pub fn chunk(&self, cx: i32, cy: i32) -> Option<&Chunk> {
        if cx < 0 || cy < 0 || cx >= self.cols || cy >= self.rows {
            return None;
        }
        self.chunks[(cy * self.cols + cx) as usize].as_deref()
    }

    #[inline(always)]
    pub fn solid(&self, x: i32, y: i32) -> bool {
        match self.chunk(x.div_euclid(CHUNK), y.div_euclid(CHUNK)) {
            Some(c) => c.solid[y.rem_euclid(CHUNK) as usize] >> x.rem_euclid(CHUNK) & 1 != 0,
            None => false,
        }
    }

    /// Soak a pixel of the surface in a colour.
    pub fn stain(&mut self, x: i32, y: i32, c: u32, t: f32) {
        let (cx, cy) = (x.div_euclid(CHUNK), y.div_euclid(CHUNK));
        if cx < 0 || cy < 0 || cx >= self.cols || cy >= self.rows {
            return;
        }
        if let Some(ch) = &mut self.chunks[(cy * self.cols + cx) as usize] {
            let i = (y.rem_euclid(CHUNK) * CHUNK + x.rem_euclid(CHUNK)) as usize;
            if ch.col.as_ref().is_none_or(|c| c[i] == 0) {
                return;
            }
            let ch = Arc::make_mut(ch);
            if let Some(p) = ch.col.as_mut().map(|c| &mut c[i]).filter(|p| **p != 0) {
                *p = mix(*p, c, t) & 0xff_ffff | 1;
                ch.stamp = super::next_stamp();
            }
        }
    }
}

impl Chunk {
    fn empty() -> Chunk {
        Chunk { back: None, col: None, front: None, solid: [0; CHUNK as usize], stamp: super::next_stamp() }
    }

    fn paint(x0: i32, y0: i32, blocks: &[&Block], front: Option<Box<[u32]>>) -> Option<Chunk> {
        const W: i32 = CHUNK + PAD * 2;
        // Which block covers each pixel, including a border.
        let mut own = vec![0u8; (W * W) as usize];
        let mut any = false;
        for (k, b) in blocks.iter().enumerate() {
            let bb = b.aabb();
            let xs = ((bb.lo.x - 1.0) as i32 - x0 + PAD).clamp(0, W);
            let xe = ((bb.hi.x + 1.0) as i32 - x0 + PAD).clamp(0, W);
            let ys = ((bb.lo.y - 1.0) as i32 - y0 + PAD).clamp(0, W);
            let ye = ((bb.hi.y + 1.0) as i32 - y0 + PAD).clamp(0, W);
            for y in ys..ye {
                for x in xs..xe {
                    if b.has(v2((x0 - PAD + x) as f32 + 0.5, (y0 - PAD + y) as f32 + 0.5)) {
                        own[(y * W + x) as usize] = k as u8 + 1;
                        any = true;
                    }
                }
            }
        }
        if !any {
            return front.map(|f| Chunk { front: Some(f), ..Chunk::empty() });
        }
        let at = |x: i32, y: i32| -> u8 {
            if x < -PAD || y < -PAD || x >= CHUNK + PAD || y >= CHUNK + PAD {
                0
            } else {
                own[((y + PAD) * W + x + PAD) as usize]
            }
        };
        let mut c = Chunk { front, ..Chunk::empty() };
        let mut col = vec![0; N].into_boxed_slice();
        for y in 0..CHUNK {
            for x in 0..CHUNK {
                let k = at(x, y);
                if k == 0 {
                    continue;
                }
                c.solid[y as usize] |= 1 << x;
                let skin = blocks[k as usize - 1].skin;
                // Distance to open air above, below and to the sides, up to the border size.
                let reach = |dx: i32, dy: i32| (1..PAD).find(|&d| at(x + dx * d, y + dy * d) == 0).unwrap_or(PAD);
                let edge = [reach(0, -1), reach(0, 1), reach(-1, 0), reach(1, 0)];
                col[(y * CHUNK + x) as usize] = texture(skin, x0 + x, y0 + y, edge) | 1;
            }
        }
        // Blades of grass along soil tops, some in front of everything.
        for y in 0..CHUNK {
            for x in 0..CHUNK {
                if at(x, y) != 0 {
                    continue;
                }
                for d in 1..8 {
                    let k = at(x, y + d);
                    if k == 0 {
                        continue;
                    }
                    let Some([grass, ..]) = turf(blocks[k as usize - 1].skin) else {
                        break;
                    };
                    let wx = x0 + x;
                    let tuft = noise2(wx as f32 * 0.07, 3.0, 91);
                    let tall = (hash2(wx, 0, 17) * 3.4 + tuft * 4.2 - 1.6) as i32;
                    if d <= tall {
                        let blade = grass[if d >= tall - 1 { 3 } else { 2 }];
                        let i = (y * CHUNK + x) as usize;
                        if hash2(wx, 5, 23) < 0.55 {
                            c.front.get_or_insert_with(|| vec![0; N].into_boxed_slice())[i] = dim(blade, 0.86);
                        } else {
                            col[i] = dim(blade, 0.7);
                        }
                    }
                    break;
                }
            }
        }
        if col.iter().any(|&c| c != 0) {
            c.col = Some(col);
        }
        Some(c)
    }
}

/// A square piece of some ground to show around, with open air above it or without.
pub fn patch(skin: Skin, n: i32, top: bool) -> Sprite {
    let mut s = Sprite::new(n, n);
    for y in 0..n {
        for x in 0..n {
            let up = if top { y + 1 } else { 60 + y };
            s.put(x, y, texture(skin, x + 7, y + 100, [up, 99, 99, 99]), Mat::Stone);
        }
    }
    s
}

/// Colour of one map pixel. `edge` is the distance to open air: up, down, left, right.
fn texture(skin: Skin, x: i32, y: i32, edge: [i32; 4]) -> u32 {
    let (fx, fy) = (x as f32, y as f32);
    let [up, down, left, right] = edge;
    let rough = hash2(x, y, 5);
    match skin {
        Skin::Soil | Skin::Autumn | Skin::Swamp | Skin::Strange | Skin::Jungle => {
            let [grass, earth, stones] = turf(skin).unwrap_or([&pal::GREEN, &pal::BROWN, &pal::STONE]);
            let lip = 3 + (noise2(fx * 0.21, 0.0, 8) * 4.0) as i32;
            if up <= lip {
                let t = 0.8 - up as f32 * 0.13 + (rough - 0.5) * 0.18;
                return ramp(grass, t, x, y);
            }
            let deep = noise2(fx * 0.045, fy * 0.06, 31);
            let mut t = 0.5 - (up.min(15) as f32) * 0.012 + (deep - 0.5) * 0.36 + (rough - 0.5) * 0.1;
            // Bare cliffs and overhangs get a rough dark edge.
            let side = left.min(right).min(down);
            if side <= 2 + (noise2(fx * 0.3, fy * 0.3, 33) * 2.0) as i32 {
                t -= 0.2;
            }
            // Pebbles, scattered on a jittered grid.
            let (gx, gy) = (x.div_euclid(23), y.div_euclid(17));
            let (hx, hy) = (hash2(gx, gy, 41), hash2(gx, gy, 43));
            let (px, py) = (gx as f32 * 23.0 + 4.0 + hx * 14.0, gy as f32 * 17.0 + 4.0 + hy * 9.0);
            let r = 1.2 + hash2(gx, gy, 47) * 2.6;
            let d = ((fx - px) / 1.4).span(fy - py);
            if hash2(gx, gy, 53) < 0.55 && d < r {
                return ramp(stones, 0.62 - (fy - py + fx - px) * 0.06, x, y);
            }
            // A few pale roots wandering down.
            let wob = (fy * 0.09).sin() * 5.0 + noise2(fy * 0.08, 1.0, 61) * 9.0;
            let col = x.div_euclid(97);
            if hash2(col, 2, 67) < 0.5 && up <= 15 && ((x.rem_euclid(97)) as f32 - 40.0 - wob).abs() < 0.8 {
                t += 0.34;
            }
            ramp(earth, t, x, y)
        }
        Skin::Dune => {
            let bend = noise2(fx * 0.01, fy * 0.006, 283) * 60.0 + (fx * 0.02).sin() * 9.0;
            let h = fy * 1.1 + fx * 0.12 + bend;
            let layer = (h / 13.0).floor() as i32;
            let mut t = 0.5 + (hash2(layer, 0, 293) - 0.5) * 0.18 + (rough - 0.5) * 0.12 - up.min(15) as f32 * 0.008;
            // Ripples that the wind left near the top.
            if up <= 11 && (fx * 0.42 + (fy * 0.7).sin() + noise2(fx * 0.05, 0.0, 307) * 6.0).sin() > 0.72 {
                t -= 0.13;
            }
            if up <= 2 {
                t += 0.3 - up as f32 * 0.06;
            } else if left <= 1 || right <= 1 || down <= 1 {
                t -= 0.16;
            }
            // Shells and small stones.
            let (gx, gy) = (x.div_euclid(37), y.div_euclid(29));
            let (px, py) = (gx as f32 * 37.0 + 5.0 + hash2(gx, gy, 311) * 26.0, gy as f32 * 29.0 + 5.0 + hash2(gx, gy, 313) * 18.0);
            if hash2(gx, gy, 317) < 0.4 && ((fx - px) / 1.5).span(fy - py) < 1.8 {
                return ramp(&pal::PAPER, 0.62 - (fy - py) * 0.1, x, y);
            }
            ramp(&[0x7a5638, 0xa67e4c, 0xcca468, 0xe8c88c, 0xfae6b8], t, x, y)
        }
        Skin::Rock => {
            let bend = noise2(fx * 0.02, 0.0, 71) * 26.0;
            let layer = ((fy + bend) / 13.0).floor() as i32;
            let within = (fy + bend).rem_euclid(13.0);
            let mut t = 0.3 + hash2(layer, 0, 73) * 0.32 + (rough - 0.5) * 0.12;
            if within < 1.0 {
                t -= 0.24;
            }
            let crack = noise2(fx * 0.12, fy * 0.03, 79);
            if (crack - 0.5).abs() < 0.018 {
                t -= 0.3;
            }
            if up <= 2 {
                t += 0.4 - up as f32 * 0.1;
            } else if left <= 1 || right <= 1 || down <= 1 {
                t -= 0.12;
            }
            ramp(&pal::STONE, t, x, y)
        }
        Skin::Brick => {
            let row = y.div_euclid(8);
            let bx = x + if row & 1 == 0 { 0 } else { 8 };
            let (cx, cy) = (bx.rem_euclid(16), y.rem_euclid(8));
            if cx == 0 || cy == 0 {
                return ramp(&pal::STONE, 0.12 + rough * 0.14, x, y);
            }
            let b = hash2(bx.div_euclid(16), row, 83);
            let mut t = 0.26 + b * 0.36 + (rough - 0.5) * 0.14;
            if cy == 1 {
                t += 0.14;
            }
            if cx == 15 || cy == 7 {
                t -= 0.12;
            }
            if up <= 1 {
                t += 0.25;
            }
            let damp = noise2(fx * 0.05, fy * 0.07, 89);
            if damp > 0.74 && up < 14 {
                return ramp(&pal::GREEN, t * 0.7, x, y);
            }
            ramp(&pal::BRICK, t, x, y)
        }
        Skin::Planks => {
            let row = y.div_euclid(6);
            let bx = x + (hash2(row, 0, 97) * 60.0) as i32;
            let (cx, cy) = (bx.rem_euclid(48), y.rem_euclid(6));
            if cy == 5 || cx == 0 {
                return pal::WOOD[0];
            }
            let g = noise2(fx * 0.13, row as f32 * 7.0 + fy * 0.6, 101);
            let mut t = 0.34 + hash2(bx.div_euclid(48), row, 103) * 0.22 + (g - 0.5) * 0.36;
            if up <= 1 {
                t += 0.22;
            }
            if (cx == 3 || cx == 45) && cy == 2 {
                return pal::STEEL[1];
            }
            ramp(&pal::WOOD, t, x, y)
        }
        Skin::Tiles => {
            let (cx, cy) = (x.rem_euclid(32), y.rem_euclid(32));
            if cx == 0 || cy == 0 {
                return 0x3d4456;
            }
            // A ruler along every surface: long ticks each metre.
            if up <= 6 && (cx == 16 && up <= 3) {
                return pal::AMBER;
            }
            let mut t = 0.5 + (rough - 0.5) * 0.05;
            if cx == 1 || cy == 1 {
                t += 0.16;
            }
            if up <= 1 {
                t = 0.98;
            }
            ramp(&pal::STEEL, t, x, y)
        }
        Skin::Moon => {
            let d = noise2(fx * 0.04, fy * 0.05, 107);
            let mut t = 0.42 + (d - 0.5) * 0.4 + (rough - 0.5) * 0.16 - up.min(15) as f32 * 0.012;
            if up <= 2 {
                t += 0.34;
            }
            ramp(&pal::PLUM, t, x, y)
        }
        Skin::Asphalt => {
            if up <= 12 {
                // A worn crust with tar in the cracks.
                let crack = noise2(fx * 0.05, fy * 0.2, 113);
                let mut t = 0.34 + (rough - 0.5) * 0.3 - up as f32 * 0.008;
                if up <= 1 {
                    t += 0.24;
                }
                if (crack - 0.5).abs() < 0.012 {
                    t -= 0.3;
                }
                return ramp(&pal::IRON, t, x, y);
            }
            // Rubble, and clay under it.
            let (gx, gy) = (x.div_euclid(9), y.div_euclid(7));
            let (hx, hy) = (hash2(gx, gy, 127), hash2(gx, gy, 131));
            let d = ((fx - gx as f32 * 9.0 - 2.0 - hx * 5.0) / 1.3).span(fy - gy as f32 * 7.0 - 2.0 - hy * 3.0);
            if d < 1.0 + hx * 2.0 {
                return ramp(&pal::STONE, 0.5 - (fy - gy as f32 * 7.0 - 3.0) * 0.07, x, y);
            }
            ramp(&pal::BROWN, 0.3 + (noise2(fx * 0.04, fy * 0.06, 137) - 0.5) * 0.3 + (rough - 0.5) * 0.1, x, y)
        }
        Skin::Concrete => {
            let (cx, cy) = (x.rem_euclid(96), y.rem_euclid(48));
            let stain = noise2(fx * 0.02, fy * 0.09, 139);
            let mut t = 0.56 + (rough - 0.5) * 0.1 + (stain - 0.5) * 0.34;
            if cx == 0 || cy == 0 {
                t -= 0.22;
            } else if cx == 1 || cy == 1 {
                t += 0.12;
            }
            // Holes left by the boards it was cast in.
            if matches!(cx, 12 | 13 | 83 | 84) && matches!(cy, 12 | 13 | 35 | 36) {
                t -= 0.32;
            }
            if up <= 1 {
                t += 0.24;
            } else if down <= 1 || right <= 1 {
                t -= 0.16;
            }
            ramp(&pal::STONE, t, x, y)
        }
        Skin::Plate => {
            let row = y.div_euclid(32);
            let bx = x + if row & 1 == 0 { 0 } else { 32 };
            let (cx, cy) = (bx.rem_euclid(64), y.rem_euclid(32));
            let mut t = 0.42 + hash2(bx.div_euclid(64), row, 149) * 0.12 + (rough - 0.5) * 0.07 - cy as f32 * 0.004;
            if cx == 0 || cy == 0 {
                t = 0.08;
            } else if cx == 1 || cy == 1 {
                t += 0.16;
            } else if matches!(cx, 4 | 59) && cy % 8 == 4 {
                t += 0.34;
            } else if matches!(cx, 5 | 60) && cy % 8 == 5 {
                t -= 0.2;
            }
            if up <= 1 {
                t = 0.9;
            } else if up == 3 && (x + 1).rem_euclid(6) < 3 {
                t += 0.2;
            } else if down <= 1 {
                t -= 0.2;
            }
            let rust = noise2(fx * 0.05, fy * 0.03, 151);
            if rust > 0.72 && rough < (rust - 0.7) * 6.0 {
                return ramp(&pal::BROWN, t + 0.1, x, y);
            }
            ramp(&pal::IRON, t, x, y)
        }
        Skin::Snow => {
            let deep = 9 + (noise2(fx * 0.06, 0.0, 157) * 7.0) as i32;
            if up <= deep {
                let t = 0.98 - up as f32 * 0.028 + (noise2(fx * 0.05, fy * 0.2, 163) - 0.5) * 0.3;
                return ramp(&[0x7f9cc4, 0xa3bddb, 0xc6dbee, 0xe2effa, 0xfafdff], t, x, y);
            }
            let bend = noise2(fx * 0.03, fy * 0.012, 167) * 30.0;
            let layer = ((fx * 0.35 + fy + bend) / 11.0).floor() as i32;
            let mut t = 0.24 + hash2(layer, 1, 173) * 0.3 + (rough - 0.5) * 0.12;
            // Distances end at the border size, so only a real edge counts.
            if up == deep + 1 && up < PAD {
                t -= 0.2;
            }
            if left <= 1 || right <= 1 || down <= 1 {
                t += 0.16;
            }
            ramp(&[0x232a44, 0x37415f, 0x505c7e, 0x74809f, 0xa3adc6], t, x, y)
        }
        Skin::Sand => {
            let bend = noise2(fx * 0.012, 0.0, 179) * 34.0 + noise2(fx * 0.07, 2.0, 181) * 5.0;
            let h = fy + bend;
            let layer = (h / 9.0).floor() as i32;
            let wide = (h / 63.0).floor() as i32;
            let mut t = 0.38 + hash2(layer, 0, 191) * 0.24 + (hash2(wide, 0, 193) - 0.5) * 0.26 + (rough - 0.5) * 0.1;
            if h.rem_euclid(9.0) < 1.0 {
                t -= 0.14;
            }
            if (noise2(fx * 0.09, fy * 0.02, 197) - 0.5).abs() < 0.014 {
                t -= 0.24;
            }
            if up <= 3 {
                t += 0.4 - up as f32 * 0.07;
            } else if left <= 2 {
                t += 0.14;
            } else if right <= 2 || down <= 2 {
                t -= 0.16;
            }
            ramp(&[0x5c2430, 0x8e3c34, 0xc06340, 0xe0905a, 0xf4c088], t, x, y)
        }
        Skin::Cobble => {
            let row = y.div_euclid(9);
            let bx = x + if row & 1 == 0 { 0 } else { 6 };
            let n = bx.div_euclid(12);
            let (cx, cy) = (bx.rem_euclid(12) as f32 - 5.5, y.rem_euclid(9) as f32 - 4.0);
            let d = (cx / 6.4).powi(4) + (cy / 4.9).powi(4);
            if d > 0.62 {
                return ramp(&pal::BROWN, 0.12 + rough * 0.14, x, y);
            }
            let mut t = 0.36 + hash2(n, row, 199) * 0.3 - cy * 0.05 - cx * 0.02 + (rough - 0.5) * 0.08;
            if up <= 2 {
                t += 0.2;
            }
            let moss = noise2(fx * 0.04, fy * 0.06, 211);
            if moss > 0.72 && up < 14 {
                return ramp(&pal::OLIVE, t, x, y);
            }
            ramp(&[0x3a3438, 0x5a5254, 0x7e746e, 0xa3988a, 0xc8bda8], t, x, y)
        }
        Skin::Shingle => {
            let row = y.div_euclid(7);
            let bx = x + row * 5;
            let (cx, cy) = (bx.rem_euclid(10), y.rem_euclid(7));
            let mut t = 0.3 + hash2(bx.div_euclid(10), row, 223) * 0.34 + cy as f32 * 0.05;
            if cx == 0 {
                t -= 0.24;
            }
            if cy == 0 {
                t -= 0.3;
            }
            if up <= 1 {
                t += 0.3;
            }
            ramp(&pal::BRICK, t, x, y)
        }
        Skin::Ice => {
            let streak = noise2(fx * 0.018 + fy * 0.05, fy * 0.012, 227);
            let mut t = 0.52 + (streak - 0.5) * 0.7 - up.min(15) as f32 * 0.014 + (rough - 0.5) * 0.05;
            let crack = noise2(fx * 0.045, fy * 0.045, 229);
            if (crack - 0.5).abs() < 0.008 {
                t += 0.36;
            }
            if up <= 2 {
                t = 0.96;
            }
            ramp(&pal::ICE, t, x, y)
        }
        Skin::Crystal => {
            // Flat facets that shine, each a little different.
            let a = ((fx * 0.8 + fy) / 13.0).floor() as i32;
            let b = ((fx * 0.8 - fy) / 21.0).floor() as i32;
            // The colour changes from facet to facet, never within one.
            let hue = hash2((((a as f32 * 13.0 + b as f32 * 21.0) / 1.6) / 260.0).floor() as i32, 0, 233);
            let r: [u32; 5] = if hue < 0.36 {
                [0x1c4a7a, 0x2a7ab0, 0x42b4dc, 0x86e2f4, 0xe0fcff]
            } else if hue < 0.7 {
                [0x4a2a86, 0x7440bc, 0xa468e4, 0xd0a0fa, 0xf6e6ff]
            } else {
                [0x7a2068, 0xb03a90, 0xe060b4, 0xf89ad4, 0xffe4f6]
            };
            let mut t = 0.26 + hash2(a, b, 239) * 0.4;
            if up <= 1 || left <= 1 {
                t += 0.36;
            } else if right <= 1 || down <= 1 {
                t -= 0.14;
            }
            lit(ramp(&r, t, x, y), 120)
        }
        Skin::Basalt => {
            // Upright pillars.
            let n = ((fx + noise2(0.0, fy * 0.01, 241) * 12.0) / 15.0).floor();
            let within = (fx + noise2(0.0, fy * 0.01, 241) * 12.0).rem_euclid(15.0);
            let cut = (fy + hash2(n as i32, 0, 251) * 70.0).rem_euclid(64.0 + hash2(n as i32, 1, 251) * 40.0);
            let mut t = 0.26 + hash2(n as i32, 2, 251) * 0.16 + (rough - 0.5) * 0.12;
            if within < 1.0 || cut < 1.0 {
                t -= 0.2;
            } else if within < 3.0 {
                t += 0.16;
            }
            if up <= 2 {
                t += 0.3;
            }
            ramp(&[0x16121e, 0x26202e, 0x3a3240, 0x544a58, 0x766a78], t, x, y)
        }
        Skin::Plaster => {
            let mut t = 0.66 + (noise2(fx * 0.05, fy * 0.05, 257) - 0.5) * 0.26 + (rough - 0.5) * 0.08;
            if up <= 1 {
                t += 0.2;
            } else if left <= 1 {
                t += 0.1;
            } else if right <= 1 || down <= 1 {
                t -= 0.24;
            }
            if (noise2(fx * 0.03, fy * 0.09, 263) - 0.5).abs() < 0.006 {
                t -= 0.24;
            }
            ramp(&[0x6a5a52, 0x92806e, 0xbca88c, 0xdccbaa, 0xf2e6c8], t, x, y)
        }
        Skin::Hull => {
            let (cx, cy) = ((x + y.div_euclid(40) * 50).rem_euclid(150), y.rem_euclid(40));
            // Red below the water line, dark above, with a white stripe in between.
            let line = y - HULL_LINE;
            let r = if line < -6 { pal::BLUE } else if line < 0 { pal::CLOTH } else { pal::CRIMSON };
            let mut t = if line < -6 { 0.16 } else if line < 0 { 0.8 } else { 0.34 } + (noise2(fx * 0.02, fy * 0.02, 269) - 0.5) * 0.12 + (rough - 0.5) * 0.05;
            if cx == 0 || cy == 0 {
                t -= 0.14;
            } else if cx == 1 || cy == 1 {
                t += 0.12;
            } else if (cy == 4 || cy == 36) && cx % 8 == 4 {
                t += 0.2;
            }
            let rust = noise2(fx * 0.08, fy * 0.013, 271);
            if rust > 0.7 && rough < (rust - 0.68) * 4.0 {
                return ramp(&pal::BROWN, 0.5 + (rough - 0.5) * 0.3, x, y);
            }
            if up <= 2 {
                t += 0.4;
            }
            ramp(&r, t, x, y)
        }
        Skin::BoxRed | Skin::BoxBlue | Skin::BoxYellow => {
            let r = match skin {
                Skin::BoxRed => &pal::CRIMSON,
                Skin::BoxBlue => &pal::BLUE,
                _ => &pal::BRASS,
            };
            let mut t = match x.rem_euclid(12) {
                0 | 1 => 0.26,
                2..=5 => 0.5,
                6 | 7 => 0.66,
                _ => 0.44,
            } + (rough - 0.5) * 0.06 + (noise2(fx * 0.03, fy * 0.03, 277) - 0.5) * 0.16;
            // The frame around it.
            if up <= 5 || down <= 5 || left <= 5 || right <= 5 {
                let seam = up == 5 || down == 5 || left == 5 || right == 5;
                t = if up <= 1 || left <= 1 { 0.86 } else if down <= 1 || right <= 1 || seam { 0.14 } else { 0.6 };
            }
            let rust = noise2(fx * 0.07, fy * 0.02, 281);
            if rust > 0.74 && rough < (rust - 0.72) * 5.0 {
                return ramp(&pal::BROWN, 0.5, x, y);
            }
            ramp(r, t, x, y)
        }
        Skin::Ashlar => {
            let row = y.div_euclid(16);
            let wide = 26 + (hash2(row, 0, 331) * 14.0) as i32;
            let bx = x + (hash2(row, 1, 331) * 40.0) as i32;
            let (cx, cy) = (bx.rem_euclid(wide), y.rem_euclid(16));
            let mut t = 0.46 + hash2(bx.div_euclid(wide), row, 337) * 0.22 + (noise2(fx * 0.07, fy * 0.08, 347) - 0.5) * 0.24 + (rough - 0.5) * 0.08;
            if cx == 0 || cy == 0 {
                t -= 0.34;
            } else if cx == 1 || cy == 1 {
                t += 0.14;
            } else if cx == wide - 1 || cy == 15 {
                t -= 0.12;
            }
            if up <= 2 {
                t += 0.24;
            } else if left <= 1 {
                t += 0.1;
            } else if right <= 1 || down <= 1 {
                t -= 0.16;
            }
            ramp(&[0x3a363e, 0x5a5456, 0x807872, 0xa89e90, 0xcec4ae], t, x, y)
        }
        Skin::Carpet => {
            if up <= 7 {
                let gold = up == 2 || up == 7 || up == 4 && x.rem_euclid(14) < 5;
                let t = if up <= 1 { 0.86 } else { 0.52 } + (rough - 0.5) * 0.16;
                return ramp(if gold { &pal::BRASS } else { &pal::CRIMSON }, t + if gold { 0.16 } else { 0.0 }, x, y);
            }
            texture(Skin::Ashlar, x, y, [up.max(3), down, left, right])
        }
        Skin::Ruin => {
            let (cx, cy) = (x.rem_euclid(32), y.rem_euclid(32));
            let (nx, ny) = (x.div_euclid(32), y.div_euclid(32));
            let mut t = 0.46 + hash2(nx, ny, 349) * 0.18 + (noise2(fx * 0.05, fy * 0.06, 351) - 0.5) * 0.32 + (rough - 0.5) * 0.1;
            // Squares within squares, on some of them.
            let d = (cx - 16).abs().max((cy - 16).abs());
            if cx == 0 || cy == 0 {
                t -= 0.34;
            } else if cx == 1 || cy == 1 {
                t += 0.14;
            } else if hash2(nx, ny, 353) < 0.4 && (matches!(d, 9 | 10) || matches!(d, 5 | 6) && cx > 11 || d <= 1) {
                t -= 0.22;
            }
            let damp = noise2(fx * 0.05, fy * 0.05, 359);
            let lip = 2 + (noise2(fx * 0.2, 0.0, 367) * 5.0) as i32;
            if up <= lip || damp > 0.74 {
                return ramp(&[0x1e4028, 0x2c6034, 0x46843c, 0x72ac48, 0xaad468], t + if up <= 1 { 0.34 } else { 0.06 }, x, y);
            }
            if left <= 1 || right <= 1 || down <= 1 {
                t -= 0.16;
            }
            ramp(&[0x2a3228, 0x454f3a, 0x6a7050, 0x969470, 0xc2bc94], t, x, y)
        }
        Skin::Reef => {
            let mut t = 0.54 + (noise2(fx * 0.05, fy * 0.06, 373) - 0.5) * 0.44 + (rough - 0.5) * 0.12 - up.min(15) as f32 * 0.014;
            let (gx, gy) = (x.div_euclid(15), y.div_euclid(12));
            let (px, py) = (gx as f32 * 15.0 + 4.0 + hash2(gx, gy, 379) * 7.0, gy as f32 * 12.0 + 3.5 + hash2(gx, gy, 383) * 5.0);
            let (r, d) = (1.0 + hash2(gx, gy, 389) * 2.4, (fx - px).span(fy - py));
            if hash2(gx, gy, 397) < 0.62 && d < r + 1.0 {
                t += if d < r { -0.4 } else { 0.14 };
            }
            // Whatever has settled on top.
            let crust = 2 + (noise2(fx * 0.11, 0.0, 401) * 6.0) as i32;
            if up <= crust {
                let r = [&[0x7a2a40, 0xb8485a, 0xf0746c, 0xffa48c, 0xffd8c0], &[0x4a2a86, 0x7440bc, 0xa468e4, 0xd0a0fa, 0xf6e6ff], &[0x7a5a1c, 0xb48a2c, 0xe4bc48, 0xf8dc7c, 0xfff4c0], &[0x1c5a5a, 0x2c8a80, 0x50bca0, 0x90e0c0, 0xd8fae4]][(noise2(fx * 0.035, 1.0, 409) * 3.99) as usize];
                return ramp(r, 0.74 - up as f32 * 0.08 + (rough - 0.5) * 0.3, x, y);
            }
            if left <= 1 || right <= 1 || down <= 1 {
                t -= 0.18;
            }
            ramp(&[0x43304c, 0x6e4c62, 0xa0747a, 0xcfa494, 0xf0d6bc], t, x, y)
        }
        Skin::Panel => {
            let (cx, cy) = (x.rem_euclid(48), y.rem_euclid(24));
            let n = hash2(x.div_euclid(48), y.div_euclid(24), 419);
            let mut t = 0.72 + (n - 0.5) * 0.14 + (rough - 0.5) * 0.04;
            if cx == 0 || cy == 0 {
                t = 0.24;
            } else if cx == 1 || cy == 1 {
                t += 0.14;
            } else if matches!(cx, 4 | 44) && matches!(cy, 4 | 20) {
                t -= 0.34;
            } else if n > 0.76 && (12..36).contains(&cx) && (8..17).contains(&cy) {
                t -= if cy % 3 == 0 { 0.46 } else { 0.14 };
            }
            if up == 4 || up == 5 {
                return ramp(&pal::ORANGE, 0.6, x, y);
            }
            if up <= 1 {
                t = 1.0;
            } else if up == 6 || down <= 1 || right <= 1 {
                t -= 0.3;
            }
            ramp(&[0x4a5268, 0x78829a, 0xa8b2c4, 0xd4dce6, 0xf8fafc], t, x, y)
        }
        Skin::Marble => {
            // Clouds in the stone, and a few veins that come and go.
            let v = noise2(fx * 0.013 + fy * 0.007, fy * 0.021, 421);
            let slant = fx * 0.011 + fy * 0.019 + noise2(fx * 0.03, fy * 0.03, 431) * 0.9;
            let vein = ((slant.fract() - 0.5).abs() - 0.0) * 50.0;
            let there = noise2(fx * 0.02 + 9.0, fy * 0.02, 437);
            let mut t = 0.86 + (rough - 0.5) * 0.05 + (v - 0.5) * 0.3;
            if vein < (there - 0.4) * 5.0 {
                t -= 0.44;
            } else if vein < (there - 0.3) * 9.0 {
                t -= 0.16;
            }
            if up <= 2 {
                t = 1.0;
            } else if up == 3 {
                t -= 0.24;
            } else if down <= 1 || right <= 1 {
                t -= 0.36;
            }
            ramp(&[0x6a6878, 0x9a98a6, 0xc4c2cc, 0xe6e4e8, 0xfcfaf8], t, x, y)
        }
        Skin::Ember => {
            // Plates that float next to each other: how much closer is the nearest one than the next?
            let b = noise2(fx * 0.14, fy * 0.15, 439);
            let q = v2(fx + (b - 0.5) * 9.0, fy + (noise2(fx * 0.13, fy * 0.12, 433) - 0.5) * 9.0);
            let (gx, gy) = ((q.x / 34.0).floor() as i32, (q.y / 26.0).floor() as i32);
            let (mut near, mut next, mut who) = (f32::MAX, f32::MAX, 0.0);
            for j in gy - 1..=gy + 1 {
                for i in gx - 1..=gx + 1 {
                    let c = v2((i as f32 + 0.16 + 0.68 * hash2(i, j, 471)) * 34.0, (j as f32 + 0.16 + 0.68 * hash2(i, j, 473)) * 26.0);
                    let d = (q - c).len();
                    if d < near {
                        (near, next, who) = (d, near, hash2(i, j, 477));
                    } else {
                        next = next.min(d);
                    }
                }
            }
            let (crack, hot) = (next - near, noise2(fx * 0.011, fy * 0.015, 443));
            if up > 2 && crack < hot * 5.0 - 0.9 {
                return lit(ramp(&[0x8a2410, 0xd0441a, 0xff7a24, 0xffb040, 0xffe890], 0.1 + hot * 0.9 - crack * 0.16, x, y), 220);
            }
            let mut t = 0.32 + who * 0.2 + (b - 0.5) * 0.3 + (rough - 0.5) * 0.14 + if up <= 2 { 0.3 } else { 0.0 };
            if crack < 4.0 {
                t -= 0.18;
            }
            ramp(&[0x18121a, 0x281e28, 0x3c303a, 0x564650, 0x78666e], t, x, y)
        }
        Skin::Cheese => {
            let mut t = 0.66 + (noise2(fx * 0.04, fy * 0.04, 449) - 0.5) * 0.18 + (rough - 0.5) * 0.05;
            let (gx, gy) = (x.div_euclid(46), y.div_euclid(36));
            let r = 4.0 + hash2(gx, gy, 457) * 9.0;
            let (px, py) = (gx as f32 * 46.0 + 14.0 + hash2(gx, gy, 461) * 18.0, gy as f32 * 36.0 + 14.0 + hash2(gx, gy, 463) * 8.0);
            let d = (fx - px).span((fy - py) * 1.15);
            if hash2(gx, gy, 467) < 0.7 && d < r {
                t = 0.24 + (fy - py) / r * 0.2 + if d > r - 1.0 && fy > py { 0.4 } else { 0.0 };
            }
            if up <= 3 || left <= 3 || right <= 3 || down <= 3 {
                t = if up <= 1 { 0.98 } else if up <= 3 { 0.8 } else { 0.34 };
            }
            ramp(&[0xa8641c, 0xd8942c, 0xf4bc44, 0xffd968, 0xfff0a8], t, x, y)
        }
    }
}

/// Where the red paint of a ship begins.
pub const HULL_LINE: i32 = 1880;
