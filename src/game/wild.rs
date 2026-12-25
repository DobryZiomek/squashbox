//! Places that nobody built. Every seed grows its own one, and the same seed always the same.
//!
//! A place is a row of zones from left to right: hills, a lake, a gorge, a house, islands in the sky.
//! Each zone carries on with the ground where the last one left it. When all of it stands, plants
//! and odds and ends go wherever there is room.

use super::maps::Map;
use super::places::*;
use super::places2::{along, deepest, gem, gorge, rope_bridge, strip, vulture};
use super::show::{Air, AirK, Beat::*, LiveK::*, Way};
use super::{catalog, liquid};
use crate::art::scenery2::{self, Look};
use crate::art::{decor::*, decor2::*};
use crate::audio::Sfx;
use crate::gfx::dress::{Pic, CUT};
use crate::gfx::pix::pal::*;
use crate::gfx::pix::*;
use crate::gfx::terrain::Skin;
use crate::math::*;
use std::f32::consts::{PI, TAU};
use std::sync::Arc;

struct Sky {
    /// From top to horizon.
    c: [u32; 4],
    stars: bool,
    clouds: Option<(u32, u32)>,
    light: [f32; 3],
    /// Rains, or snows where it is cold.
    wet: bool,
}

static DAY: Sky = Sky { c: [0x2f74b8, 0x62a4d8, 0xb0d8e8, 0xf0f0dc], stars: false, clouds: Some((0xffffff, 0xb4c0d6)), light: [1.0, 0.98, 0.95], wet: false };
static MORNING: Sky = Sky { c: [0x4a6ab0, 0x9a9ccc, 0xf0c0b0, 0xfce6b8], stars: false, clouds: Some((0xffe8d8, 0xc8a0b4)), light: [1.0, 0.93, 0.88], wet: false };
static DUSK: Sky = Sky { c: [0x241a48, 0x5a3478, 0xc85a70, 0xf8a860], stars: true, clouds: Some((0xf8a080, 0x8a4878)), light: [0.86, 0.74, 0.8], wet: false };
static DARK: Sky = Sky { c: [0x080c22, 0x121c40, 0x22345e, 0x3c5680], stars: true, clouds: Some((0x4a5c8a, 0x2a3660)), light: [0.5, 0.54, 0.76], wet: false };
static STORM: Sky = Sky { c: [0x3a4450, 0x5c6874, 0x8a949a, 0xb4b8b4], stars: false, clouds: Some((0xa0a8ac, 0x5a646c)), light: [0.76, 0.8, 0.85], wet: true };
static SICK: Sky = Sky { c: [0x1c2a1e, 0x3c5a30, 0x86a040, 0xd0dc7a], stars: false, clouds: Some((0xb0c870, 0x5a7a3c)), light: [0.78, 0.86, 0.64], wet: false };
static EMBER: Sky = Sky { c: [0x140810, 0x3a1018, 0x8a2a1c, 0xe8702c], stars: false, clouds: Some((0x5a2a28, 0x2a1418)), light: [0.82, 0.62, 0.56], wet: false };
static DREAM: Sky = Sky { c: [0x2a1a5a, 0x7a4aa0, 0xe08ac0, 0xfcd0c8], stars: true, clouds: Some((0xffd0e8, 0xb880c8)), light: [0.92, 0.8, 0.96], wet: false };
static VOID: Sky = Sky { c: [0x04040c, 0x0a0a1c, 0x16142c, 0x2a2444], stars: true, clouds: None, light: [0.7, 0.68, 0.82], wet: false };
static FROST: Sky = Sky { c: [0x5a8ac0, 0x9cc4e0, 0xd8ecf0, 0xf8fcf8], stars: false, clouds: Some((0xffffff, 0xc8d8e8)), light: [0.9, 0.95, 1.0], wet: true };

type Grow = (f32, fn(u64) -> Sprite);

/// A kind of country.
struct Biome {
    skin: Skin,
    /// What arches, islands in lakes and stepping stones are made of, and how it is painted.
    rock: Skin,
    ramp: &'static Ramp,
    haze: u32,
    land: u32,
    kinds: &'static [u32],
    skies: &'static [&'static Sky],
    pools: &'static [u16],
    walls: &'static [Skin],
    air: Option<(AirK, f32, f32, u32)>,
    sound: Sfx,
    temp: f32,
    gravity: f32,
    rugged: f32,
    /// What grows here, and how wide it stands on the ground: things as high as a house, and small ones.
    tall: &'static [Grow],
    low: &'static [Grow],
    /// How thick it grows.
    lush: f32,
    lamps: bool,
}

const fn i(n: u64) -> i32 {
    (n % 30011) as i32
}

static BIOMES: [Biome; 12] = [
    // Meadows.
    Biome {
        skin: Skin::Soil,
        rock: Skin::Rock,
        ramp: &STONE,
        haze: 0x7ab0c0,
        land: 0x5c9a50,
        kinds: &[2, 0, 2],
        skies: &[&DAY, &MORNING, &DAY, &DUSK],
        pools: &[0, 0, 0, 1],
        walls: &[Skin::Brick, Skin::Planks, Skin::Plaster],
        air: Some((AirK::Leaves, 0.1, 24.0, 0x8cc850)),
        sound: Sfx::Birds,
        temp: 21.0,
        gravity: 1.0,
        rugged: 1.0,
        tall: &[(10.0, |n| tree(150, 172, &GREEN, n)), (10.0, |n| tree(118, 140, &GREEN, n)), (12.0, |n| tree(180, 196, &OLIVE, n))],
        low: &[(24.0, |n| bush(66, 34, &GREEN, i(n))), (16.0, |n| tufts(48, 20, &GREEN, &[0xf4f0e0, 0xf0c040, 0xe07070], i(n))), (14.0, |n| fern(44, &GREEN, i(n))), (20.0, |n| rock(52, 28, &STONE, i(n))), (16.0, |n| tufts(56, 24, &GREEN, &[0x9a7ae0, 0xf4f0e0], i(n)))],
        lush: 1.0,
        lamps: false,
    },
    // Woods in October.
    Biome {
        skin: Skin::Autumn,
        rock: Skin::Rock,
        ramp: &STONE,
        haze: 0xb08468,
        land: 0xa8623a,
        kinds: &[2, 2, 0],
        skies: &[&MORNING, &DUSK, &STORM, &DAY],
        pools: &[0, 0, 2, 11],
        walls: &[Skin::Planks, Skin::Brick, Skin::Cobble],
        air: Some((AirK::Leaves, 0.34, 34.0, 0xe88a38)),
        sound: Sfx::Birds,
        temp: 11.0,
        gravity: 1.0,
        rugged: 1.1,
        tall: &[(10.0, |n| tree(150, 172, &AUTUMN, n)), (10.0, |n| tree(128, 150, &STRAW, n)), (12.0, |n| tree(176, 190, &CRIMSON, n)), (8.0, |n| dead_tree(120, 150, n))],
        low: &[(22.0, |n| bush(62, 32, &AUTUMN, i(n))), (12.0, |n| mushroom(26 + i(n) % 16, &CRIMSON, 0)), (16.0, |n| tufts(50, 20, &AUTUMN, &[], i(n))), (20.0, |n| rock(50, 28, &STONE, i(n))), (24.0, |_| husk())],
        lush: 1.1,
        lamps: false,
    },
    // Dark pine woods.
    Biome {
        skin: Skin::Soil,
        rock: Skin::Rock,
        ramp: &COLDROCK,
        haze: 0x4a6a70,
        land: 0x3c6a58,
        kinds: &[1, 1, 4],
        skies: &[&STORM, &DAY, &DARK, &MORNING],
        pools: &[0, 0, 0, 5],
        walls: &[Skin::Planks, Skin::Planks, Skin::Cobble],
        air: Some((AirK::Fireflies, 0.1, 0.0, 0xd8f070)),
        sound: Sfx::Birds,
        temp: 9.0,
        gravity: 1.0,
        rugged: 1.5,
        tall: &[(8.0, |n| pine(150, false, i(n))), (8.0, |n| pine(196, false, i(n))), (8.0, |n| pine(230, false, i(n))), (8.0, |n| dead_tree(100, 140, n))],
        low: &[(14.0, |n| fern(50, &PINE, i(n))), (22.0, |n| rock(66, 36, &STONE, i(n))), (12.0, |n| mushroom(24 + i(n) % 14, &BROWN, 0)), (22.0, |n| bush(60, 28, &PINE, i(n)))],
        lush: 1.5,
        lamps: false,
    },
    // Deep winter.
    Biome {
        skin: Skin::Snow,
        rock: Skin::Ice,
        ramp: &COLDROCK,
        haze: 0x7a98c0,
        land: 0x8ca8c8,
        kinds: &[1, 4, 4],
        skies: &[&FROST, &DARK, &STORM],
        pools: &[0, 13, 0],
        walls: &[Skin::Planks, Skin::Ice, Skin::Brick],
        air: None,
        sound: Sfx::Wind,
        temp: -8.0,
        gravity: 1.0,
        rugged: 1.7,
        tall: &[(8.0, |n| pine(130, true, i(n))), (8.0, |n| pine(176, true, i(n))), (8.0, |n| pine(212, true, i(n)))],
        low: &[(24.0, |n| rock(64, 34, &COLDROCK, i(n))), (16.0, |_| snowman()), (18.0, |n| crystals(44, 40, &ICE, i(n), false)), (20.0, |n| rock(46, 24, &ICE, i(n)))],
        lush: 0.9,
        lamps: true,
    },
    // Dunes.
    Biome {
        skin: Skin::Dune,
        rock: Skin::Sand,
        ramp: &REDROCK,
        haze: 0xd8a070,
        land: 0xd09a60,
        kinds: &[3, 0, 3],
        skies: &[&DAY, &DUSK, &MORNING, &DARK],
        pools: &[0, 9, 0],
        walls: &[Skin::Plaster, Skin::Sand, Skin::Plaster],
        air: Some((AirK::Motes, 0.3, 60.0, 0xf8e4b0)),
        sound: Sfx::Wind,
        temp: 38.0,
        gravity: 1.0,
        rugged: 1.2,
        tall: &[(8.0, |n| cactus(110, i(n))), (8.0, |n| cactus(84, i(n))), (8.0, |n| cactus(132, i(n)))],
        low: &[(12.0, |n| tufts(44, 18, &STRAW, &[], i(n))), (24.0, |n| rock(70, 34, &SAND, i(n))), (24.0, |_| husk()), (8.0, |n| cactus(46, i(n))), (18.0, |n| rock(44, 22, &REDROCK, i(n)))],
        lush: 0.6,
        lamps: false,
    },
    // Red rock.
    Biome {
        skin: Skin::Sand,
        rock: Skin::Sand,
        ramp: &REDROCK,
        haze: 0x9a4a5a,
        land: 0xb4583c,
        kinds: &[3, 3, 4],
        skies: &[&DUSK, &DAY, &EMBER],
        pools: &[0, 9, 6],
        walls: &[Skin::Planks, Skin::Plaster, Skin::Brick],
        air: Some((AirK::Motes, 0.2, 40.0, 0xf8c890)),
        sound: Sfx::Wind,
        temp: 34.0,
        gravity: 1.0,
        rugged: 1.9,
        tall: &[(8.0, |n| cactus(120, i(n))), (8.0, |n| dead_tree(110, 130, n)), (34.0, |n| spike(80, 150, &REDROCK, i(n), false))],
        low: &[(12.0, |n| tufts(44, 18, &STRAW, &[], i(n))), (26.0, |n| rock(74, 40, &REDROCK, i(n))), (8.0, |n| cactus(50, i(n))), (22.0, |_| husk())],
        lush: 0.7,
        lamps: false,
    },
    // On top of a volcano.
    Biome {
        skin: Skin::Basalt,
        rock: Skin::Basalt,
        ramp: &DARKROCK,
        haze: 0x5a2024,
        land: 0x3a2028,
        kinds: &[4, 4, 0],
        skies: &[&EMBER, &EMBER, &DARK],
        pools: &[6, 6, 6, 10],
        walls: &[Skin::Cobble, Skin::Brick, Skin::Plate],
        air: Some((AirK::Embers, 0.4, 14.0, 0xff9a3a)),
        sound: Sfx::Furnace,
        temp: 44.0,
        gravity: 1.0,
        rugged: 1.9,
        tall: &[(8.0, |n| dead_tree(120, 150, n)), (24.0, |n| spike(56, 160, &DARKROCK, i(n), false)), (18.0, |n| spike(40, 110, &DARKROCK, i(n), false))],
        low: &[(26.0, |n| rock(72, 38, &DARKROCK, i(n))), (18.0, |n| crystals(50, 46, &CRIMSON, i(n), false)), (18.0, |n| rock(46, 24, &DARKROCK, i(n)))],
        lush: 0.9,
        lamps: false,
    },
    // The bog.
    Biome {
        skin: Skin::Swamp,
        rock: Skin::Rock,
        ramp: &DARKROCK,
        haze: 0x4a5a3a,
        land: 0x46583a,
        kinds: &[2, 1, 2],
        skies: &[&SICK, &STORM, &DARK, &SICK],
        pools: &[5, 3, 5, 0],
        walls: &[Skin::Planks, Skin::Cobble, Skin::Planks],
        air: Some((AirK::Fireflies, 0.26, 0.0, 0xa8f060)),
        sound: Sfx::Dusk,
        temp: 24.0,
        gravity: 1.0,
        rugged: 0.6,
        tall: &[(8.0, |n| dead_tree(140, 170, n)), (10.0, |n| tree(150, 160, &OLIVE, n)), (8.0, |n| dead_tree(110, 130, n))],
        low: &[(16.0, |n| reeds(40, 60, i(n))), (14.0, |n| mushroom(34 + i(n) % 26, &GREEN, 150)), (14.0, |n| fern(50, &OLIVE, i(n))), (16.0, |n| tufts(50, 26, &OLIVE, &[0xb0d060], i(n))), (12.0, |n| mushroom(28 + i(n) % 20, &PLUM, 130))],
        lush: 1.7,
        lamps: false,
    },
    // Not from around here.
    Biome {
        skin: Skin::Strange,
        rock: Skin::Crystal,
        ramp: &LILAC,
        haze: 0x5a3a90,
        land: 0x6a4a9a,
        kinds: &[4, 0, 3],
        skies: &[&DREAM, &DARK, &VOID, &DREAM],
        pools: &[3, 13, 12, 2],
        walls: &[Skin::Tiles, Skin::Plate, Skin::Crystal],
        air: Some((AirK::Motes, 0.4, 8.0, 0xc8a0ff)),
        sound: Sfx::Space,
        temp: 16.0,
        gravity: 0.62,
        rugged: 1.4,
        tall: &[(10.0, |n| tree(150, 170, &VIOLET, n)), (10.0, |n| tree(130, 156, &AQUA, n)), (18.0, |n| mushroom(110 + i(n) % 40, &MAGENTA, 120)), (34.0, |n| crystals(100, 120, &AQUA, i(n), false))],
        low: &[(18.0, |n| crystals(56, 50, &VIOLET, i(n), false)), (18.0, |n| crystals(48, 40, &MAGENTA, i(n), false)), (14.0, |n| mushroom(36 + i(n) % 30, &TEAL, 170)), (16.0, |n| tufts(50, 24, &TEAL, &[0xf0a0f0, 0xa0f0f0], i(n)))],
        lush: 1.4,
        lamps: false,
    },
    // Blossom.
    Biome {
        skin: Skin::Soil,
        rock: Skin::Plaster,
        ramp: &ROSE,
        haze: 0xe0a8b8,
        land: 0xd48aa0,
        kinds: &[2, 2, 4],
        skies: &[&MORNING, &DREAM, &DAY],
        pools: &[1, 2, 11, 0],
        walls: &[Skin::Plaster, Skin::Planks, Skin::Shingle],
        air: Some((AirK::Leaves, 0.3, 20.0, 0xf8b8d0)),
        sound: Sfx::Birds,
        temp: 18.0,
        gravity: 1.0,
        rugged: 0.9,
        tall: &[(10.0, |n| tree(150, 168, &BLOSSOM, n)), (10.0, |n| tree(120, 140, &BLOSSOM, n)), (12.0, |n| tree(176, 190, &ROSE, n))],
        low: &[(24.0, |n| bush(64, 32, &BLOSSOM, i(n))), (16.0, |n| tufts(54, 22, &GREEN, &[0xf8b8d0, 0xfcf0f4, 0xe880a8], i(n))), (22.0, |n| bush(56, 28, &GREEN, i(n))), (12.0, |n| mushroom(24 + i(n) % 12, &ROSE, 0))],
        lush: 1.3,
        lamps: false,
    },
    // What is left of a city.
    Biome {
        skin: Skin::Concrete,
        rock: Skin::Concrete,
        ramp: &CONCRETE,
        haze: 0x5a6070,
        land: 0x5a5a68,
        kinds: &[5, 5, 5],
        skies: &[&STORM, &DUSK, &DARK, &SICK],
        pools: &[5, 10, 9, 0],
        walls: &[Skin::Concrete, Skin::Brick, Skin::Plate, Skin::Brick],
        air: None,
        sound: Sfx::City,
        temp: 15.0,
        gravity: 1.0,
        rugged: 0.8,
        tall: &[(8.0, |n| dead_tree(110, 140, n)), (6.0, |n| street_lamp(120 + i(n) % 40, false)), (6.0, |n| antenna(110 + i(n) % 30))],
        low: &[(26.0, |n| rock(74, 34, &CONCRETE, i(n))), (18.0, |n| rock(48, 24, &STONE, i(n))), (30.0, |_| dumpster()), (8.0, |_| hydrant()), (12.0, |_| bin(&GREEN)), (40.0, |n| parked([&RUST, &TEAL, &BRICK][n as usize % 3]))],
        lush: 0.7,
        lamps: true,
    },
    // Some moon.
    Biome {
        skin: Skin::Moon,
        rock: Skin::Moon,
        ramp: &PLUM,
        haze: 0x2a2044,
        land: 0x4a3a6a,
        kinds: &[0, 3, 4],
        skies: &[&VOID],
        pools: &[12, 3, 13],
        walls: &[Skin::Plate, Skin::Tiles, Skin::Plate],
        air: None,
        sound: Sfx::Space,
        temp: -3.0,
        gravity: 0.26,
        rugged: 1.5,
        tall: &[(30.0, |n| crystals(90, 110, &VIOLET, i(n), false)), (24.0, |n| spike(56, 130, &PLUM, i(n), false))],
        low: &[(26.0, |n| rock(72, 38, &PLUM, i(n))), (18.0, |n| rock(46, 24, &PLUM, i(n))), (18.0, |n| crystals(50, 46, &AQUA, i(n), false))],
        lush: 0.7,
        lamps: false,
    },
];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Zone {
    Hills,
    Lake,
    Gorge,
    House,
    Tower,
    Isles,
    Camp,
    Steps,
    Arch,
    Tunnel,
    Jump,
    Bowl,
}
use Zone::*;

impl Zone {
    const ALL: [Zone; 12] = [Hills, Lake, Gorge, House, Tower, Isles, Camp, Steps, Arch, Tunnel, Jump, Bowl];

    fn wide(self) -> (f32, f32) {
        match self {
            Hills => (420.0, 760.0),
            Lake => (900.0, 1240.0),
            Gorge => (760.0, 1000.0),
            House => (640.0, 880.0),
            Tower => (420.0, 520.0),
            Isles => (860.0, 1100.0),
            Camp => (580.0, 700.0),
            Steps => (440.0, 640.0),
            Arch => (520.0, 660.0),
            Tunnel => (900.0, 1200.0),
            Jump => (820.0, 1000.0),
            Bowl => (560.0, 760.0),
        }
    }
}

/// How wide the world is, how deep, and where the ground is on average.
const WIDE: f32 = 6144.0;
const DEEP: f32 = 3072.0;
const BASE: f32 = 1900.0;

struct Gen {
    m: Map,
    b: &'static Biome,
    rng: Rng,
    seed: u64,
    /// The ground so far, and how high it ends.
    pts: Vec<(f32, f32)>,
    y: f32,
    /// Where nothing may be put any more.
    busy: Vec<(f32, f32)>,
    tall: Vec<(Pic, f32)>,
    low: Vec<(Pic, f32)>,
}

pub fn wildlands(number: u32) -> Map {
    // Neighbouring seeds should have nothing in common.
    let mut rng = Rng::new((number as u64 + 77).wrapping_mul(0x9e37_79b9_97f4_a7c5));
    for _ in 0..4 {
        rng.u32();
    }
    let b = &BIOMES[rng.below(BIOMES.len())];
    let sky = b.skies[rng.below(b.skies.len())];
    let look = Look { seed: rng.u32() as u64, sky: sky.c, stars: sky.stars, clouds: sky.clouds, land: b.land, kind: b.kinds[rng.below(b.kinds.len())], snow: b.temp < 30.0 };
    let mut m = Map::new(v2(WIDE, DEEP), BASE, V2::ZERO, scenery2::mesas);
    m.back = Arc::new(move |h| scenery2::made_up(h, look));
    (m.ambient, m.ambience, m.room, m.temp, m.gravity) = (sky.light, b.sound, 0.1, b.temp, b.gravity);
    m.ends(b.rock);
    if let Some((k, n, wind, c)) = b.air {
        m.air.push(Air { k, n, wind, c, inside: false });
    }
    if sky.wet {
        let wind = rng.range(-70.0, 70.0);
        if b.temp < 0.0 {
            m.air.push(Air { k: AirK::Snow, n: 0.5, wind: wind * 0.4, c: 0xf2f8ff, inside: false });
        } else if b.temp < 30.0 {
            m.air.push(Air { k: AirK::Rain, n: 0.2, wind, c: mix(sky.c[2], 0xffffff, 0.2), inside: false });
        }
    }
    let seed = rng.u32() as u64;
    let grow = |m: &mut Map, all: &'static [Grow]| {
        let mut out = Vec::new();
        for (i, &(half, f)) in all.iter().enumerate() {
            for k in 0..2 {
                out.push((m.set.pic(move || f(seed + i as u64 * 31 + k * 977)), half));
            }
        }
        out
    };
    let (tall, low) = (grow(&mut m, b.tall), grow(&mut m, b.low));
    let y = BASE + rng.range(-260.0, 60.0) * b.rugged.min(1.4);
    let mut g = Gen { m, b, rng, seed, pts: vec![(0.0, y), (48.0, y)], y, busy: vec![(0.0, 60.0), (WIDE - 60.0, WIDE)], tall, low };
    g.build(sky);
    g.m
}

impl Gen {
    fn to(&mut self, x: f32, y: f32) {
        self.pts.push((x, y));
        self.y = y;
    }
    fn at(&self, x: f32) -> f32 {
        along(&self.pts, x)
    }
    fn keep(&mut self, x0: f32, x1: f32) {
        self.busy.push((x0, x1));
    }
    fn free(&self, x0: f32, x1: f32) -> bool {
        !self.busy.iter().any(|b| x0 < b.1 && x1 > b.0)
    }
    fn of<T: Copy>(&mut self, all: &[T]) -> T {
        all[self.rng.below(all.len())]
    }
    /// How high the ground is where the next zone ends.
    fn level(&mut self) -> f32 {
        (self.y + self.rng.sf() * 170.0 * self.b.rugged).clamp(BASE - 480.0, BASE + 130.0)
    }

    fn build(&mut self, sky: &Sky) {
        // A shuffled deck of zones, with some water and a house early on.
        let mut deck: Vec<Zone> = Zone::ALL.to_vec();
        for i in (1..deck.len()).rev() {
            deck.swap(i, self.rng.below(i + 1));
        }
        for (i, z) in [Lake, House].into_iter().enumerate() {
            let k = deck.iter().position(|&d| d == z).unwrap_or(0);
            let to = i * 3 + self.rng.below(3);
            deck.swap(k, to);
        }
        let mut deck = deck.into_iter().cycle();
        let mid = self.rng.range(2500.0, 3400.0);
        for (x0, x1) in [(48.0, mid - 320.0), (mid + 320.0, WIDE - 48.0)] {
            let (mut row, mut sum) = (Vec::new(), 0.0);
            while sum < (x1 - x0) * 0.86 {
                let z = deck.next().unwrap_or(Hills);
                let (a, b) = z.wide();
                let w = self.rng.range(a, b);
                row.push((z, w));
                sum += w;
            }
            let k = (x1 - x0) / sum;
            let mut x = x0;
            for (i, &(z, w)) in row.iter().enumerate() {
                let to = if i + 1 == row.len() { x1 } else { x + w * k };
                self.zone(z, x, to);
                x = to;
            }
            if x0 < 100.0 {
                // Somewhere flat to begin.
                let y = self.y;
                self.to(mid + 320.0, y);
                self.m.start = v2(mid, y - 104.0);
            }
        }
        let y = self.y;
        self.to(WIDE, y);
        let pts = std::mem::take(&mut self.pts);
        self.m.ground(&pts, DEEP, self.b.skin);
        self.pts = pts;
        self.plant(mid);
        self.litter(mid);
        if self.b.lamps || (sky.light[0] < 0.7 && self.b.gravity == 1.0) {
            for x in [mid - 260.0, mid + 250.0] {
                let y = self.at(x);
                post(&mut self.m, x, y, 150);
            }
        }
        if !sky.stars && self.b.temp < 40.0 && self.b.gravity == 1.0 {
            for _ in 0..2 + self.rng.below(3) {
                let (x, up) = (self.rng.range(600.0, WIDE - 600.0), self.rng.range(460.0, 720.0));
                let p = v2(x, BASE - up);
                let (r, w, a) = (self.rng.range(70.0, 170.0), self.rng.range(0.25, 0.5), self.rng.range(0.0, TAU));
                self.m.toy(p, (0.5, 0.5), Way::Orbit(r, w, a), Steady, vulture);
            }
        }
        let folk = ["pumpkin", "butternut", "melon", "cuke", "luffa", "calabash"];
        let a = self.rng.below(6);
        let c = (a + 1 + self.rng.below(5)) % 6;
        self.m.cast = vec![(folk[a], -46.0, 0.0, false), (folk[c], 50.0, 0.0, true)];
    }

    fn zone(&mut self, z: Zone, x0: f32, x1: f32) {
        match z {
            Hills => self.hills(x0, x1, 1.0),
            Lake => self.lake(x0, x1),
            Gorge => self.gorge(x0, x1),
            House => self.house(x0, x1),
            Tower => self.tower(x0, x1),
            Isles => self.isles(x0, x1),
            Camp => self.camp(x0, x1),
            Steps => self.steps(x0, x1),
            Arch => self.arch(x0, x1),
            Tunnel => self.tunnel(x0, x1),
            Jump => self.jump(x0, x1),
            Bowl => self.bowl(x0, x1),
        }
    }

    fn hills(&mut self, x0: f32, x1: f32, much: f32) {
        let (y0, y1) = (self.y, self.level());
        let n = ((x1 - x0) / 72.0).ceil() as i32;
        let (a, f, p) = (self.b.rugged * self.rng.range(20.0, 52.0) * much, self.rng.range(1.2, 3.2), self.rng.range(0.0, TAU));
        for i in 1..=n {
            let t = i as f32 / n as f32;
            let y = lerp(y0, y1, t * t * (3.0 - 2.0 * t)) + (t * f * TAU + p).sin() * a * (t * PI).sin();
            self.to(x0 + (x1 - x0) * t, y);
        }
    }

    /// The glow, the bubbles and the steam of what lies in a hole.
    fn mood(&mut self, k: u16, x0: f32, x1: f32, top: f32) {
        let l = &liquid::liquids()[k as usize];
        if l.glow > 0.0 {
            let (r, g, b) = rgb(l.color);
            let c = [r, g, b].map(|v| v as f32 / 255.0 * (0.4 + l.glow * 0.4));
            for i in 0..3 {
                self.m.lamp(lerp(x0, x1, (i as f32 + 0.5) / 3.0), top, (x1 - x0) * 0.4, c, Pulse(5.0 + i as f32));
            }
        }
        if matches!(k, 3 | 5 | 6 | 10) {
            for _ in 0..3 {
                let x = self.rng.range(x0 + 60.0, x1 - 60.0);
                let c = lit(mix(l.color, 0xffffff, 0.3), (l.glow * 255.0) as u32);
                self.m.live(Bubbles, v2(x, top), v2(0.0, -26.0), 20.0, 2.6, c);
            }
        }
        if k == 6 {
            self.m.live(Smoke, v2((x0 + x1) * 0.5, top), v2(24.0, -240.0), 13.0, 8.0, 0x4a3c42);
        }
    }

    fn lake(&mut self, x0: f32, x1: f32) {
        let (w, y, deep) = (x1 - x0, self.y, self.rng.range(130.0, 260.0));
        let k = self.of(self.b.pools);
        let u = |t: f32| x0 + w * t;
        self.to(u(0.07), y);
        self.to(u(0.2), y + deep * 0.62);
        self.to(u(0.34), y + deep);
        let bed = y + deep * self.rng.range(0.84, 1.0);
        self.to(u(0.66), bed);
        self.to(u(0.82), y + deep * 0.56);
        self.to(u(0.93), y);
        self.to(x1, y);
        let top = y + 15.0;
        self.m.pool(u(0.07), u(0.93), top, y + deep + 4.0, k);
        self.keep(u(0.05), u(0.95));
        self.mood(k, u(0.1), u(0.9), top);
        match self.rng.below(5) {
            0 => {
                let hole = if self.rng.chance(0.6) { self.rng.range(60.0, 120.0) } else { 0.0 };
                rope_bridge(&mut self.m, v2(u(0.07), y), v2(u(0.93), y), -26.0, hole);
            }
            1 => {
                let end = u(self.rng.range(0.36, 0.5));
                self.m.block(u(0.068), y, end, y + 8.0, Skin::Planks);
                let mut x = u(0.16);
                while x < end {
                    let foot = self.at(x) + 8.0;
                    self.m.block(x, y + 8.0, x + 8.0, foot, Skin::Planks);
                    x += 96.0;
                }
                self.m.prop("barrel", end - 40.0, y);
            }
            2 => {
                let c = u(0.5);
                self.m.poly(&[(c - 120.0, y + deep), (c - 70.0, y + 10.0), (c - 20.0, y - 8.0), (c + 46.0, y + 2.0), (c + 130.0, y + deep)], self.b.rock);
                self.crown(c - 6.0, y - 4.0);
            }
            3 => {
                let n = 4 + self.rng.below(3);
                for i in 0..n {
                    let x = lerp(u(0.16), u(0.84), (i as f32 + 0.5) / n as f32);
                    let up = self.rng.range(-6.0, 14.0);
                    self.m.block(x - 17.0, y - up, x + 17.0, y + deep, self.b.rock);
                }
            }
            _ => {
                if k == 0 && self.b.temp > 0.0 {
                    self.m.prop("boat", u(0.5), top + 14.0);
                } else {
                    let what = self.of(&["barrel", "crate", "log", "tyre"]);
                    self.m.prop(what, u(0.5), top);
                }
            }
        }
    }

    fn gorge(&mut self, x0: f32, x1: f32) {
        let (w, y) = (x1 - x0, self.y);
        let (l, r) = (x0 + w * 0.15, x1 - w * 0.15);
        let deep = self.rng.range(460.0, 880.0).min(DEEP - 220.0 - y);
        let (a, c) = (self.rng.range(0.25, 0.7), self.rng.range(0.25, 0.7));
        self.to(l, y);
        for (x, dy) in [(l + 5.0, a), (l + 74.0, a), (l + 80.0, 1.0), (r - 86.0, 1.0), (r - 80.0, c), (r - 5.0, c), (r, 0.0)] {
            self.to(x, y + deep * dy);
        }
        self.to(x1, y);
        gorge(&mut self.m, l, r, y + 110.0, y + deep + 8.0, self.b.ramp, self.b.haze);
        let hole = if self.rng.chance(0.7) { self.rng.range(70.0, 130.0) } else { 0.0 };
        rope_bridge(&mut self.m, v2(l, y), v2(r, y), w * 0.045, hole);
        self.keep(l - 24.0, r + 24.0);
        let (bl, br, bed) = (l + 80.0, r - 86.0, y + deep);
        if self.rng.chance(0.65) {
            let k = self.of(self.b.pools);
            let up = self.rng.range(70.0, 130.0);
            self.m.pool(bl, br, bed - up, bed, k);
            self.mood(k, bl, br, bed - up);
            if k == 0 {
                let x = self.rng.range(bl + 40.0, br - 40.0);
                self.m.live(Fall, v2(x, y + 130.0), v2(0.0, deep - up - 130.0), 18.0, 1.0, 0x86b4d8);
            }
        } else {
            let (n, ramp) = (((br - bl) / 44.0) as i32, self.b.ramp);
            for i in 0..n {
                let (x, h) = (bl + 22.0 + i as f32 * 44.0, 40 + self.rng.below(60) as i32);
                self.m.set.draw(x as i32, bed as i32 + 4, move || spike(30, h, ramp, i, false));
            }
            self.m.set.draw(((bl + br) * 0.5) as i32, bed as i32 + 4, husk);
        }
    }

    fn house(&mut self, x0: f32, x1: f32) {
        let y = self.y;
        self.to(x1, y);
        let mid = (x0 + x1) * 0.5;
        let half = ((x1 - x0) * 0.5 - 70.0).min(if self.rng.chance(0.5) { 210.0 } else { 300.0 });
        let (l, r) = (mid - half, mid + half);
        self.keep(l - 16.0, r + 16.0);
        let floors = 1 + self.rng.below(3) as i32;
        let wall = self.of(self.b.walls);
        let style = self.rng.below(4);
        let ruin = self.rng.chance(0.45);
        let high = 122.0;
        // Where one can fall through, floor by floor.
        let mut below: Option<f32> = None;
        for n in 0..floors {
            let foot = y - n as f32 * high;
            let top = foot - high;
            let last = n == floors - 1;
            let door = if n == 0 { 90.0 } else { 0.0 };
            self.m.block(l, top, l + 14.0, foot - door, wall);
            // One side has a door, the other one a wall with a hole at times.
            let other = if n == 0 && self.rng.chance(0.6) || self.rng.chance(0.25) { 90.0 } else { 0.0 };
            self.m.block(r - 14.0, top, r, foot - other, wall);
            let hole = l + 50.0 + self.rng.f() * (half * 2.0 - 200.0);
            if !last || ruin {
                self.m.block(l + 14.0, top, hole, top + 12.0, wall).block(hole + 100.0, top, r - 14.0, top + 12.0, wall);
            } else {
                self.m.block(l + 14.0, top, r - 14.0, top + 12.0, wall);
            }
            self.interior(l + 14.0, r - 14.0, top + 12.0, foot, style, n);
            // A frame for every door.
            for (open, x) in [(door > 0.0, l), (other > 0.0, r - 14.0)] {
                if open {
                    self.m.set.paint((x as i32, foot as i32 - 90, x as i32 + 14, foot as i32), move |px, py| {
                        let (u, v) = (px - x as i32, py - (foot as i32 - 90));
                        if !(3..=10).contains(&u) || v < 4 { boards(px, py, &WOOD, 0.62, v < 4) } else { dim(BROWN[1], 0.6) }
                    });
                }
            }
            if last && ruin {
                // Rain has eaten the wallpaper.
                let (t, sd) = (top as i32 + 12, self.rng.below(999) as f32);
                self.m.set.paint((l as i32 + 14, t, r as i32 - 14, t + 84), move |x, y| if ((y - t) as f32) < (noise2(x as f32 * 0.03, sd, 3061) * 1.5 - 0.35) * 84.0 { CUT } else { 0 });
            }
            let ladder = (!last).then_some(hole + 50.0);
            if let Some(x) = ladder {
                self.m.set.draw(x as i32, foot as i32, || rungs(134));
            }
            self.furnish(l + 26.0, r - 26.0, foot, style, [ladder, below]);
            let beat = if ruin { Faulty } else { Steady };
            let mut x = mid + self.rng.sf() * 60.0;
            if (!last || ruin) && x > hole - 14.0 && x < hole + 114.0 {
                x = if hole - 40.0 > l + 40.0 { hole - 30.0 } else { hole + 130.0 };
            }
            hang(&mut self.m, x, top + 12.0, 8, [&CRIMSON, &GREEN, &BLUE, &BRASS][self.seed as usize % 4], beat);
            below = Some(hole + 50.0);
        }
        let top = y - floors as f32 * high;
        if ruin {
            return;
        }
        if self.rng.chance(0.5) {
            // A roof on top.
            let (up, e) = (half * 0.52, half + 30.0);
            for s in [-1.0, 1.0] {
                self.m.poly(&[(mid + s * e, top + 14.0), (mid + s * e, top + 2.0), (mid, top - up), (mid, top - up + 16.0)], Skin::Shingle);
            }
            let (mi, ti, w) = (mid as i32, top as i32, half);
            self.m.set.paint((l as i32, (top - up) as i32, r as i32, ti), move |x, y| if (ti - y) as f32 + 10.0 < up * (1.0 - (x - mi).abs() as f32 / (w + 30.0)) { boards(x, y, &BROWN, 0.6, true) } else { 0 });
            self.m.set.draw(mi, ti - 30, || window(32, 34, &WHITEWASH, Pane::Lit(0xffc46a), 6));
        } else {
            let (a, b) = (l as i32 + 60, r as i32 - 70);
            self.m.set.draw(a, top as i32, || antenna(60)).draw(b, top as i32, roof_tank);
        }
    }

    /// The wall one looks at.
    fn interior(&mut self, l: f32, r: f32, top: f32, foot: f32, style: usize, floor: i32) {
        let light = [0.7, 0.64, 0.6];
        let a = (l, top, r, foot);
        let rs: [&'static Ramp; 6] = [&GREEN, &BLUE, &CRIMSON, &TEAL, &STRAW, &LILAC];
        let c = rs[(self.seed as usize / 7 + floor as usize * 5) % 6];
        let kind = (self.seed as u32 / 3 + floor as u32) % 4;
        match style {
            0 => room(&mut self.m, a, light, WOOD[2], move |x, y| paper(x, y, c, kind, 0.72)),
            1 => room(&mut self.m, a, light, WOOD[1], move |x, y| boards(x, y, &TAN, 0.62, true)),
            2 => room(&mut self.m, a, light, STEEL[2], move |x, y| if y < top as i32 + 50 { plaster(x, y, &WHITEWASH, 0.66) } else { tiles(x, y, 12, c, 0.7) }),
            _ => room(&mut self.m, a, light, 0, |x, y| bricks(x, y, &BRICK, 0.56)),
        }
    }

    /// Painted furniture along a wall, and some that is real.
    fn furnish(&mut self, l: f32, r: f32, foot: f32, style: usize, gaps: [Option<f32>; 2]) {
        type Thing = fn(i32) -> Sprite;
        const HIGH: [&[Thing]; 4] = [
            &[|n| bookcase(56, 92, n), |_| wardrobe(), |n| bookcase(70, 78, n), |_| clock(false)],
            &[|n| preserves(80, 84, n), |n| stock(84, 86, n), |n| tool_wall(76, n), |n| locker(&TAN, n)],
            &[|n| rack(96, n), |n| locker(&TEAL, n), |n| specimen(96, [0x6ae08a, 0xe0a04a, 0x6ab8f0][n as usize % 3], n as u32 % 4), |n| rack(80, n)],
            &[|n| stock(84, 90, n), |n| locker(&BLUE, n), |_| vessel(60, 84, &RUST), |n| console(80, 58, n)],
        ];
        const FLAT: [&[Thing]; 4] = [
            &[|_| bed(78, &CRIMSON), |_| counter(80, &TEAL), |_| radiator(), |n| pot_plant(n), |_| television()],
            &[|_| sacks(), |_| bed(76, &OLIVE), |_| counter(80, &BRASS), |n| pot_plant(n)],
            &[|n| lab_table(84, n), |n| console(84, 52, n), |_| sink(), |_| toilet()],
            &[|_| sacks(), |n| console(84, 50, n), |_| radiator(), |_| brazier()],
        ];
        const WALL: [&[Thing]; 4] = [
            &[|n| painting(40, 30, n), |_| window(40, 44, &WHITEWASH, Pane::Sky, 3), |n| shelf(64, n), |_| clock(true)],
            &[|n| shelf(64, n), |_| window(36, 40, &WOOD, Pane::Sky, 4), poster],
            &[|n| screen(54, 34, n as u32 % 5, 0x6ae0b0, n), |n| whiteboard(66, 36, n), |_| warning(2)],
            &[poster, |_| aircon(), |_| warning(1), |_| graffiti("SEED", &STRAW, 0x2a1c24, 2)],
        ];
        const REAL: [&[&str]; 4] = [&["chair", "table", "sofa", "radio", "bathtub", "fridge", "piano", "ball"], &["crate", "barrel", "jar", "table", "hatchet", "keg", "bucket", "sandbag"], &["jar", "table", "gyro", "battery", "smallcrate", "chair", "gasbottle"], &["drum", "crate", "wrench", "motor", "tyre", "box", "safe", "sledge"]];
        let n = ((r - l) / 100.0).floor().max(1.0);
        for i in 0..n as i32 {
            let x = l + (r - l) * (i as f32 + 0.5) / n;
            if gaps.iter().flatten().any(|g| (g - x).abs() < 88.0) {
                continue;
            }
            let (sd, f) = (self.rng.below(900) as i32, foot as i32);
            if self.rng.chance(0.4) {
                let p = self.of(HIGH[style]);
                self.m.set.draw(x as i32, f, move || p(sd));
                continue;
            }
            let p = self.of(WALL[style]);
            self.m.set.draw(x as i32, f - 58, move || p(sd));
            if self.rng.chance(0.62) {
                let p = self.of(FLAT[style]);
                self.m.set.draw(x as i32, f, move || p(sd));
            } else {
                let key = self.of(REAL[style]);
                self.m.prop(key, x, foot);
            }
        }
    }

    fn tower(&mut self, x0: f32, x1: f32) {
        let y = self.y;
        self.to(x1, y);
        let (c, n) = ((x0 + x1) * 0.5, 2 + self.rng.below(2) as i32);
        self.keep(c - 110.0, c + 110.0);
        let high = n as f32 * 128.0;
        let s = &mut self.m.set;
        for x in [c - 70.0, c + 70.0] {
            s.draw(x as i32, y as i32, move || truss(13, high as i32, &WOOD));
        }
        s.draw(c as i32 + 20, y as i32, move || rungs(high as i32 + 10));
        let rail = s.pic(|| railing(184, &WOOD));
        for i in 1..=n {
            let top = y - i as f32 * 128.0;
            // Every other floor sticks out to the other side.
            let o = if i % 2 == 0 { 24.0 } else { -24.0 };
            self.m.block(c - 92.0 + o, top, c + 92.0 + o, top + 9.0, Skin::Planks);
            self.m.set.put(rail, (c + o) as i32, top as i32);
        }
        let top = y - high;
        let what = self.of(&["musket", "cannon", "lantern", "crossbow", "turret", "firework", "boulder", "bell"]);
        self.m.prop(what, c, top).prop("crate", c - 40.0, y - 128.0);
        let r: &'static Ramp = [&CRIMSON, &TEAL, &STRAW, &BLUE][self.rng.below(4)];
        self.m.toy(v2(c + 60.0, top - 34.0), (0.0, 1.0), Way::Swing(0.03, 2.2), Steady, move || banner(r));
        self.m.lamp(c, top - 40.0, 200.0, WARM, Flicker);
    }

    fn isles(&mut self, x0: f32, x1: f32) {
        self.hills(x0, x1, 0.5);
        let n = 2 + self.rng.below(2) as i32;
        let step = (x1 - x0) / n as f32;
        let mut last: Option<(f32, f32)> = None;
        for i in 0..n {
            let r = self.rng.range(90.0, 150.0).min(step * 0.42);
            let x = x0 + step * (i as f32 + 0.5) + self.rng.sf() * 30.0;
            let ground = (-3..=3).map(|k| self.at(x + k as f32 * r / 3.0)).fold(f32::MAX, f32::min);
            let y = ground - self.rng.range(240.0, 460.0);
            let skin = self.b.skin;
            self.m.poly(&[(x - r, y + 2.0), (x - r * 0.5, y - 5.0), (x + r * 0.6, y - 6.0), (x + r, y + 3.0), (x + r * 0.62, y + r * 0.36), (x + r * 0.08, y + r * 0.58), (x - r * 0.56, y + r * 0.38)], skin);
            // Roots hang down from it.
            let leaf: &'static Ramp = if self.b.lush > 0.8 { &PINE } else { self.b.ramp };
            for (k, h) in [(-0.44, 70), (0.02, 110), (0.4, 84)] {
                self.m.set.draw((x + r * k) as i32, (y + r * (0.44 - k.abs() * 0.2)) as i32 + h, move || vine(h, leaf, h + i));
            }
            let aside = self.rng.sf() * r * 0.4;
            self.crown(x + aside, y - 4.0);
            if let Some((lx, ly)) = last {
                // Boards from one to the next.
                if x - r - lx < 260.0 && (y - ly).abs() < 90.0 && self.rng.chance(0.7) {
                    strip(&mut self.m, &[(lx - 14.0, ly + 2.0), (x - r + 14.0, y + 2.0)], 6.0, Skin::Planks);
                }
            }
            if self.b.pools[0] == 0 && self.b.temp > 0.0 && self.rng.chance(0.4) {
                let (fx, foot) = (x + r * 0.8, self.at(x + r * 0.8));
                self.m.live(Fall, v2(fx, y + 6.0), v2(0.0, foot - y - 4.0), 14.0, 1.0, 0x86c4f0);
            }
            last = Some((x + r, y));
        }
    }

    /// Something that stands on top of a rock.
    fn crown(&mut self, x: f32, y: f32) {
        let (p, _) = if self.rng.chance(0.6) { self.of(&self.tall.clone()) } else { self.of(&self.low.clone()) };
        self.m.set.put(p, x as i32, y as i32 + 5);
    }

    fn camp(&mut self, x0: f32, x1: f32) {
        let y = self.y;
        self.to(x1, y);
        let (c, yi) = ((x0 + x1) * 0.5, y as i32);
        self.keep(c - 190.0, c + 284.0);
        let r: &'static Ramp = [&CRIMSON, &TEAL, &OLIVE, &BLUE][self.rng.below(4)];
        let s = &mut self.m.set;
        s.draw(c as i32 - 100, yi, move || tent(150, 112, r)).draw(c as i32 + 150, yi, sacks).draw(c as i32 + 34, yi + 2, campfire);
        self.m.live(Flame, v2(c + 34.0, y - 6.0), V2::ZERO, 8.0, 1.0, 0).live(Smoke, v2(c + 34.0, y - 26.0), v2(20.0, -130.0), 6.0, 5.0, 0x6a6470);
        self.m.lamp(c + 34.0, y - 20.0, 230.0, WARM, Flicker);
        let (a, b) = (self.of(&["crossbow", "musket", "hatchet", "pan", "machete", "harpoon", "slingshot"]), self.of(&["cart", "barrel", "crate", "keg"]));
        self.m.prop("log", c + 90.0, y).prop(a, c - 10.0, y).prop(b, c + 214.0, y).prop("lantern", c - 34.0, y);
    }

    fn steps(&mut self, x0: f32, x1: f32) {
        let n = 3 + self.rng.below(3) as i32;
        let up = if self.y < BASE - 200.0 { 1.0 } else { -1.0 } * self.rng.range(40.0, 74.0);
        for i in 0..n {
            let (y, x) = (self.y, x0 + (x1 - x0) * (i + 1) as f32 / n as f32);
            self.to(x - 6.0, y);
            self.to(x, if i + 1 < n { y + up } else { y });
        }
    }

    fn arch(&mut self, x0: f32, x1: f32) {
        let y = self.y;
        self.to(x1, y);
        let (c, w, h) = ((x0 + x1) * 0.5, (x1 - x0) * 0.36, self.rng.range(150.0, 250.0));
        self.keep(c - w - 30.0, c + w + 30.0);
        let k = self.b.rock;
        for s in [-1.0, 1.0] {
            self.m.poly(&[(c + s * w, y), (c + s * (w - 14.0), y - h), (c + s * (w - 66.0), y - h), (c + s * (w - 84.0), y)], k);
        }
        self.m.poly(&[(c - w - 8.0, y - h + 2.0), (c - w + 34.0, y - h - 50.0), (c - 60.0, y - h - 78.0), (c + 80.0, y - h - 72.0), (c + w - 28.0, y - h - 44.0), (c + w + 10.0, y - h + 2.0)], k);
        self.crown(c, y - h - 72.0);
        let leaf: &'static Ramp = if self.b.lush > 0.8 { &GREEN } else { self.b.ramp };
        for (i, d) in [-0.5, -0.1, 0.34].into_iter().enumerate() {
            let l = 60 + self.rng.below(50) as i32;
            self.m.set.draw((c + w * d) as i32, (y - h) as i32 + l, move || vine(l, leaf, i as i32));
        }
    }

    fn tunnel(&mut self, x0: f32, x1: f32) {
        let y = self.y;
        self.to(x1, y);
        self.keep(x0 + 10.0, x1 - 10.0);
        let (w, h) = (x1 - x0, self.rng.range(120.0, 300.0));
        let n = 8;
        let sd = self.rng.below(999) as f32;
        let pts: Vec<(f32, f32)> = (0..=n)
            .map(|i| {
                let t = i as f32 / n as f32;
                (x0 + 24.0 + (w - 48.0) * t, y - 150.0 - (t * PI).sin().max(0.0).powf(0.6) * h - noise2(i as f32 * 0.8, sd, 3067) * 40.0)
            })
            .collect();
        self.m.ground(&pts, y - 132.0, self.b.skin);
        let ramp = self.b.ramp;
        room(&mut self.m, (x0 + 24.0, y - 132.0, x1 - 24.0, y), [0.4, 0.38, 0.46], 0, move |x, y| rough(x, y, ramp, 0.5));
        // Trees on the hill, not in it.
        for i in 0..4 {
            let x = x0 + w * (0.2 + i as f32 * 0.2);
            self.crown(x, along(&pts, x) + 4.0);
        }
        let yi = y as i32;
        let rs: [&'static Ramp; 4] = [&AQUA, &VIOLET, &MAGENTA, &CRIMSON];
        let c = rs[self.rng.below(4)];
        let shine = self.rng.chance(0.6);
        let beam = self.m.set.pic(super::places2::mine_prop);
        let n = (w / 190.0) as i32;
        for i in 0..n {
            let x = x0 + w * (i as f32 + 0.5) / n as f32;
            self.m.set.put(beam, x as i32, yi);
            if shine {
                let (k, down) = (self.rng.below(900) as i32, self.rng.chance(0.4));
                gem(&mut self.m, (x + 92.0).min(x1 - 56.0), if down { y - 133.0 } else { y }, 46, 42, c, k, down);
            } else if i % 2 == 0 {
                cage(&mut self.m, x, y - 130.0, 190.0, WARM, Flicker);
            }
        }
        self.m.set.draw(x0 as i32 + 60, yi, || mine(120, 128));
        for i in 0..3 {
            let what = self.of(&["cart", "pickaxe", "lantern", "dynamite", "keg", "crate", "shovel", "barrel", "boulder", "gasbottle"]);
            self.m.prop(what, x0 + w * (0.3 + i as f32 * 0.2), y);
        }
    }

    fn jump(&mut self, x0: f32, x1: f32) {
        let (w, y, h) = (x1 - x0, self.y, self.rng.range(90.0, 170.0));
        for (t, up) in [(0.17, 0.0), (0.24, 0.2), (0.31, 0.6), (0.38, 1.0), (0.385, 0.1), (0.56, 0.46), (0.66, 0.4), (0.84, 0.06), (1.0, 0.0)] {
            self.to(x0 + w * t, y - h * up);
        }
        self.keep(x0, x0 + w * 0.6);
        let what = self.of(&["deck", "tyre", "bowling", "cart", "wheel_wood"]);
        self.m.prop(what, x0 + w * 0.085, y);
        self.m.set.draw((x0 + w * 0.6) as i32, (y - h * 0.42) as i32, || guidepost(&["OUCH"]));
    }

    fn bowl(&mut self, x0: f32, x1: f32) {
        let (y, w) = (self.y, x1 - x0);
        let (l, r) = (x0 + w * 0.08, x1 - w * 0.08);
        let deep = (r - l) * self.rng.range(0.22, 0.34);
        self.to(l, y);
        for i in 1..12 {
            let a = PI * i as f32 / 12.0;
            self.to((l + r) * 0.5 - a.cos() * (r - l) * 0.5, y + a.sin().powf(0.8) * deep);
        }
        self.to(r, y);
        self.to(x1, y);
        self.keep(l - 10.0, r + 10.0);
        let what = self.of(&["tyre", "bowling", "ball", "boulder", "deck"]);
        self.m.prop(what, (l + r) * 0.5, y + deep);
    }

    /// Trees and grass wherever there is room.
    fn plant(&mut self, mid: f32) {
        let pts = self.pts.clone();
        let at = move |x: f32| along(&pts, x);
        let (tall, low) = (self.tall.clone(), self.low.clone());
        let mut x = 80.0;
        while x < WIDE - 80.0 {
            x += self.rng.range(46.0, 128.0) / self.b.lush;
            let big = self.rng.chance(0.34) && (x - mid).abs() > 200.0;
            let (p, half) = if big { self.of(&tall) } else { self.of(&low) };
            if !self.free(x - half - 6.0, x + half + 6.0) {
                continue;
            }
            // Not on cliffs.
            if (at(x + half) - at(x - half)).abs() > half * 1.5 + 6.0 {
                continue;
            }
            let y = deepest(&at, x, half) as i32 + 4;
            if self.rng.chance(0.5) {
                self.m.set.put(p, x as i32, y);
            } else {
                self.m.set.flipped(p, x as i32, y);
            }
            if big {
                x += 30.0;
            }
        }
    }

    /// Things that somebody left behind.
    fn litter(&mut self, mid: f32) {
        const ALL: [&str; 30] = [
            "barrel", "crate", "box", "log", "tyre", "keg", "drum", "boulder", "cart", "hay", "ball", "gasbottle", "ladder", "plank", "cone", "bucket", "smallcrate", "wheel_wood", "sandbag", "mattress", "umbrella", "chair", "lantern", "shovel", "bowling", "bathtub", "sofa", "mallet", "spear", "anvil",
        ];
        let mut left = 9 + self.rng.below(6);
        for _ in 0..200 {
            if left == 0 {
                break;
            }
            let (x, what) = (self.rng.range(120.0, WIDE - 120.0), self.of(&ALL));
            // What has wheels, is round or stands on a narrow foot needs level ground to stay where it is.
            let (w, h) = catalog::find(what).map_or((40.0, 40.0), |i| (catalog::picture(i).w as f32, catalog::picture(i).h as f32));
            let wide = w * 0.5 + 12.0;
            let foot: Vec<f32> = (0..=4).map(|i| self.at(x + wide * (i as f32 * 0.5 - 1.0))).collect();
            let (y, low) = (foot.iter().copied().fold(f32::MAX, f32::min), foot.iter().copied().fold(f32::MIN, f32::max));
            let level = if h > w || matches!(what, "cart" | "ball" | "bowling" | "tyre" | "wheel_wood" | "boulder" | "umbrella") { 0.5 } else { 7.0 };
            if (x - mid).abs() < 170.0 || low - y > level || !self.free(x - wide, x + wide) {
                continue;
            }
            if self.rng.chance(0.5) { self.m.prop(what, x, y) } else { self.m.prop_left(what, x, y) };
            self.keep(x - wide - 10.0, x + wide + 10.0);
            left -= 1;
        }
    }
}

fn banner(r: &Ramp) -> Sprite {
    let mut p = Pix::new(40, 40, Mat::Cloth);
    p.rect(0, 0, 2, 40, WOOD[3]);
    for x in 0..34 {
        let y = ((x as f32 * 0.36).sin() * 2.4) as i32 + 3;
        let h = if x > 26 && x % 8 > 3 { 14 } else { 18 };
        p.rect(2 + x, y, 1, h, ramp(r, 0.66 + (x as f32 * 0.36).cos() * 0.22, x, 0));
    }
    p.done()
}

pub fn campfire() -> Sprite {
    let mut p = Pix::new(40, 14, Mat::Wood);
    for x in [1, 10, 19, 28] {
        p.ball(x as f32 + 5.0, 10.0, 5.0, 4.0, &STONE);
    }
    p.line(8, 9, 30, 3, WOOD[1]).line(8, 8, 30, 2, WOOD[3]).line(32, 9, 10, 3, WOOD[1]).line(32, 8, 10, 2, WOOD[2]);
    p.done()
}

