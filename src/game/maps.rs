//! The places to play in: what one is made of, and the list of all there are.

use super::show::{Air, Beat, Lamp, Live, LiveK, Toy, Way};
use super::{details, places, places2, places3, places4, wild};
use crate::art::scenery;
use crate::audio::Sfx;
use crate::gfx::backdrop::Backdrop;
use crate::gfx::dress::Set;
use crate::gfx::pix::Sprite;
use crate::gfx::terrain::{Block, Skin, Skin::*, Terrain};
use crate::math::*;
use std::sync::atomic::{AtomicPtr, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

#[derive(Clone, Debug)]
pub struct Pool {
    pub x0: f32,
    pub x1: f32,
    pub top: f32,
    pub bottom: f32,
    /// Number of the liquid.
    pub k: u16,
}

/// A piece of furniture: a real thing that stands around when one gets there.
#[derive(Clone, Copy, Debug)]
pub struct Prop {
    pub key: &'static str,
    /// The middle of its foot.
    pub p: V2,
    pub flip: bool,
    /// Held in place until somebody lets it go.
    pub fixed: bool,
}

#[derive(Clone)]
pub struct Map {
    pub key: &'static str,
    pub name: &'static str,
    pub desc: &'static str,
    pub bounds: V2,
    pub blocks: Vec<Block>,
    pub pools: Vec<Pool>,
    pub gravity: f32,
    /// How far one sees in water. A pond is 1.
    pub clear: f32,
    pub ambient: [f32; 3],
    pub back: Arc<dyn Fn(f32) -> Backdrop + Send + Sync>,
    /// Ground height the backdrop lines up with.
    pub horizon: f32,
    /// Where the camera starts.
    pub start: V2,
    pub lamps: Vec<Lamp>,
    /// Areas with their own light, where no weather gets in.
    pub rooms: Vec<(Aabb, [f32; 3])>,
    /// What is painted behind and in front of everything.
    pub set: Set,
    pub toys: Vec<Toy>,
    pub lives: Vec<Live>,
    pub air: Vec<Air>,
    pub props: Vec<Prop>,
    /// More of it, arranged by hand and packed up like a saved world.
    pub stuff: Option<Arc<Vec<u8>>>,
    /// Who is in the picture of the place: what, how far from the middle, how high up, facing left.
    pub cast: Vec<(&'static str, f32, f32, bool)>,
    /// Where that picture is taken, if not at the start.
    pub card: Option<V2>,
    /// Degrees C.
    pub temp: f32,
    /// Echo, 0..1, and the sound of the place.
    pub room: f32,
    pub ambience: Sfx,
    /// Which one this is, for places that get made up from a number.
    pub number: u32,
}

/// An entry in the list of places.
#[derive(Clone)]
pub struct Place {
    pub key: &'static str,
    pub name: &'static str,
    pub desc: &'static str,
    /// Different for every number.
    pub wild: bool,
    pub make: Arc<dyn Fn(u32) -> Map + Send + Sync>,
}

fn own_places() -> Vec<Place> {
    let one = |key, name, desc, make: fn() -> Map| Place { key, name, desc, wild: false, make: Arc::new(move |_| make()) };
    vec![
        one("patch", "The Patch", "Home turf at dusk. Lots of flat ground and a few soft hills.", patch),
        one("shed", "Testing Shed", "Bright, bare and measured out in metres. For science.", shed),
        one("cellar", "Root Cellar", "Three dim vaults underground. Bring a lantern.", cellar),
        one("quarry", "The Quarry", "Forty-seven metres from the top edge to the bottom. Mind the gap.", quarry),
        one("pond", "Mill Pond", "Deep, cool water. Terrible news for anyone with a candle for a mind.", pond),
        one("moon", "Moon Garden", "A sixth of the weight, none of the weather. Things fly for ages.", moon),
        one("downtown", "Downtown", "Neon, rain, a house without a front, a building site, and whatever flows below.", places::downtown),
        one("foundry", "The Foundry", "A river of molten iron with a catwalk over it. The gaps are on purpose.", places::foundry),
        one("lab", "Laboratory", "Two floors of white tiles and bad ideas. Please do not feed the pit.", places::laboratory),
        one("farm", "Farmhouse", "Four walls minus one, from the cellar to the attic. And a barn full of hay.", places::farmhouse),
        one("cave", "Crystal Cave", "It hums. A lake, a waterfall and crystals the size of a truck.", places2::crystal_cave),
        one("canyon", "Dry Gulch", "A ghost town, a mine, and a bridge with some of its boards. It is a long way down.", places2::canyon),
        one("frost", "Frostpeak", "Nine below zero. A ski jump, a frozen lake and a warm hut. Water turns to ice here.", places2::frostpeak),
        one("harbour", "The Harbour", "A ship sawn in half, still afloat. Do not ask how.", places2::harbour),
        one("fair", "Squash Fair", "A roller coaster, a pit to race in, and ducks to hook. Every ride is unsafe.", places2::fair),
        one("manor", "Hollow Hill", "A manor without a front, a graveyard without a fence worth the name, and a grave that goes on.", places3::manor),
        one("castle", "Old Castle", "Besieged since forever. Holes above the gate, and a hatch in front of the throne.", places3::castle),
        one("temple", "Lost Temple", "Whoever built it did not like guests. The big ball is only waiting for you to let it go.", places3::temple),
        one("volcano", "Mount Mash", "A lake of lava at the top, more of it inside, and a camp for people who take notes.", places3::volcano),
        one("orbit", "Station Six", "Home is four hundred kilometres down, and almost nothing weighs anything. Mind the open door.", places4::orbit),
        one("reef", "The Reef", "Start in the dry, forty metres below the waves. The pool in the floor is the front door.", places4::reef),
        one("highrise", "Marrow Tower", "Thirty-two floors, one lift shaft and no lift. Lunch is served on the girder.", places4::highrise),
        one("kitchen", "Giant Kitchen", "Somebody much larger lives here, and so does the cat. The soup is nearly ready.", places4::kitchen),
        Place { key: "wild", name: "Wildlands", desc: "Every seed grows another place, and the same seed always the same one. Tell a friend yours.", wild: true, make: Arc::new(wild::wildlands) },
    ]
}

static ATLAS: AtomicPtr<Vec<Place>> = AtomicPtr::new(std::ptr::null_mut());

/// All places there are, the game's own ones first and always in the same order.
pub fn places() -> &'static [Place] {
    let p = ATLAS.load(Ordering::Acquire);
    if !p.is_null() {
        // Safety: lists are leaked on purpose, see `install`.
        return unsafe { &*p };
    }
    static OWN: OnceLock<Vec<Place>> = OnceLock::new();
    OWN.get_or_init(own_places)
}

/// Add the places that mods bring along. Lists are never thrown away, so what they lend out stays good.
pub fn install(more: Vec<Place>) {
    let mut all = own_places();
    all.extend(more);
    ATLAS.store(Box::into_raw(Box::new(all)), Ordering::Release);
    ROUND.fetch_add(1, Ordering::Release);
}

/// How often the places of mods have changed.
static ROUND: AtomicU32 = AtomicU32::new(0);

/// Somebody is changing a place, so whatever was painted of it lately is worth nothing.
pub fn changed() {
    ROUND.fetch_add(1, Ordering::Release);
}

/// The ground of a place that was painted lately. Being there again soon costs next to nothing.
struct Painted {
    key: &'static str,
    number: u32,
    round: u32,
    blocks: Vec<Block>,
    pictures: usize,
    land: Terrain,
}

/// The painted ground of a whole map.
pub fn land(m: &mut Map) -> Terrain {
    static LATELY: Mutex<Vec<Painted>> = Mutex::new(Vec::new());
    // One is enough to load the same place again. Tests are in many places at once.
    const KEEP: usize = if cfg!(test) { 24 } else { 1 };
    let set = std::mem::take(&mut m.set);
    let round = if m.key.contains('/') { ROUND.load(Ordering::Acquire) } else { 0 };
    let same = |p: &Painted| (p.key, p.number, p.round, p.pictures) == (m.key, m.number, round, set.count()) && p.blocks == m.blocks;
    let mut all = LATELY.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(p) = all.iter().find(|p| same(p)) {
        return p.land.clone();
    }
    // Others needn't wait for this one.
    drop(all);
    let (pictures, land) = (set.count(), Terrain::build(m.bounds, &m.blocks, set, None));
    all = LATELY.lock().unwrap_or_else(PoisonError::into_inner);
    all.insert(0, Painted { key: m.key, number: m.number, round, blocks: m.blocks.clone(), pictures, land: land.clone() });
    let n = all.len().min(KEEP);
    let old = all.split_off(n);
    drop(all);
    drop(old);
    land
}

/// How many places there are.
pub fn count() -> usize {
    places().len()
}

/// How many of them are the game's own.
pub fn own() -> usize {
    static N: OnceLock<usize> = OnceLock::new();
    *N.get_or_init(|| own_places().len())
}

/// A place by its name in saved files.
pub fn find(key: &str) -> Option<usize> {
    places().iter().position(|p| p.key == key)
}

/// The number only matters to places that are made up from one.
pub fn map_no(i: usize, number: u32) -> Map {
    let all = places();
    let p = &all[i.min(all.len() - 1)];
    let mut m = (p.make)(number);
    (m.key, m.name, m.desc) = (p.key, p.name, p.desc);
    m.number = if p.wild { number } else { 0 };
    m
}

pub fn map(i: usize) -> Map {
    map_no(i, 1)
}

impl Map {
    /// An empty place to build on.
    pub fn new(bounds: V2, horizon: f32, start: V2, back: fn(f32) -> Backdrop) -> Map {
        Map {
            key: "",
            name: "",
            desc: "",
            bounds,
            blocks: vec![],
            pools: vec![],
            gravity: 1.0,
            clear: 1.0,
            ambient: [1.0; 3],
            back: Arc::new(back),
            horizon,
            start,
            lamps: vec![],
            rooms: vec![],
            set: Set::default(),
            toys: vec![],
            lives: vec![],
            air: vec![],
            props: vec![],
            stuff: None,
            cast: vec![("pumpkin", -40.0, 0.0, false), ("butternut", 60.0, 0.0, true)],
            card: None,
            temp: 20.0,
            room: 0.0,
            ambience: Sfx::Room,
            number: 0,
        }
    }

    /// Its name, and the number that makes it special.
    pub fn title(&self) -> String {
        if self.number > 0 { format!("{} {}", self.name, self.number) } else { self.name.to_string() }
    }

    /// Bare ground and nothing else, for trying things out.
    pub fn bare(mut self) -> Map {
        self.pools.clear();
        self.lamps.clear();
        self.rooms.clear();
        self.set = Set::default();
        self.toys.clear();
        self.lives.clear();
        self.air.clear();
        self.props.clear();
        self.stuff = None;
        self.temp = 20.0;
        self
    }

    pub fn block(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, s: Skin) -> &mut Map {
        self.blocks.push(Block::rect(x0, y0, x1, y1, s));
        self
    }
    pub fn poly(&mut self, pts: &[(f32, f32)], s: Skin) -> &mut Map {
        self.blocks.push(Block::poly(pts, s));
        self
    }
    /// Solid ground from a height profile, cut into convex slabs.
    pub fn ground(&mut self, pts: &[(f32, f32)], bottom: f32, s: Skin) -> &mut Map {
        for w in pts.windows(2) {
            let ((x0, y0), (x1, y1)) = (w[0], w[1]);
            self.poly(&[(x0, y0), (x1, y1), (x1, bottom), (x0, bottom)], s);
        }
        self
    }
    /// Walls at both ends of the world.
    pub fn ends(&mut self, s: Skin) -> &mut Map {
        let b = self.bounds;
        self.block(0.0, 0.0, 48.0, b.y, s).block(b.x - 48.0, 0.0, b.x, b.y, s)
    }
    pub fn pool(&mut self, x0: f32, x1: f32, top: f32, bottom: f32, k: u16) -> &mut Map {
        self.pools.push(Pool { x0, x1, top, bottom, k });
        self
    }
    pub fn lamp(&mut self, x: f32, y: f32, r: f32, c: [f32; 3], beat: Beat) -> &mut Map {
        self.lamps.push(Lamp { p: v2(x, y), r, c, beat });
        self
    }
    pub fn lit_room(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, light: [f32; 3]) -> &mut Map {
        self.rooms.push((Aabb::new(x0, y0, x1, y1), light));
        self
    }
    pub fn live(&mut self, k: LiveK, p: V2, go: V2, size: f32, every: f32, c: u32) -> &mut Map {
        self.lives.push(Live { k, p, go, size, every, c });
        self
    }
    pub fn toy(&mut self, p: V2, hold: (f32, f32), way: Way, beat: Beat, pic: impl Fn() -> Sprite + Send + Sync + 'static) -> &mut Map {
        self.toys.push(Toy { pic: Arc::new(pic), p, hold, way, beat });
        self
    }
    /// Something to use, standing on the ground there.
    pub fn prop(&mut self, key: &'static str, x: f32, y: f32) -> &mut Map {
        self.props.push(Prop { key, p: v2(x, y), flip: false, fixed: false });
        self
    }
    /// The same, facing left.
    pub fn prop_left(&mut self, key: &'static str, x: f32, y: f32) -> &mut Map {
        self.props.push(Prop { key, p: v2(x, y), flip: true, fixed: false });
        self
    }
    /// Something that stays where it is put.
    pub fn fixed(&mut self, key: &'static str, x: f32, y: f32) -> &mut Map {
        self.props.push(Prop { key, p: v2(x, y), flip: false, fixed: true });
        self
    }
}

fn block(x0: f32, y0: f32, x1: f32, y1: f32, s: Skin) -> Block {
    Block::rect(x0, y0, x1, y1, s)
}

/// Solid ground from a height profile, cut into convex slabs.
fn ground(pts: &[(f32, f32)], bottom: f32, s: Skin, out: &mut Vec<Block>) {
    for w in pts.windows(2) {
        let ((x0, y0), (x1, y1)) = (w[0], w[1]);
        out.push(Block::poly(&[(x0, y0), (x1, y1), (x1, bottom), (x0, bottom)], s));
    }
}

/// Walls at both ends of the world.
fn ends(b: V2, s: Skin, out: &mut Vec<Block>) {
    out.push(block(0.0, 0.0, 48.0, b.y, s));
    out.push(block(b.x - 48.0, 0.0, b.x, b.y, s));
}

/// Nothing at all. Used off-screen, to take pictures of contraptions.
pub fn blank() -> Map {
    Map { key: "blank", name: "Nowhere", ..Map::new(v2(1024.0, 1024.0), 512.0, v2(512.0, 512.0), |h| Backdrop::new(h, 8, 0, &[(0.0, 0x2c203c), (1.0, 0x2c203c)])) }
}
fn patch() -> Map {
    let bounds = v2(6144.0, 2560.0);
    let g = 2000.0;
    let mut b = Vec::new();
    ends(bounds, Rock, &mut b);
    let hills = [
        (48.0, g - 420.0),
        (380.0, g - 400.0),
        (760.0, g - 250.0),
        (1180.0, g - 210.0),
        (1500.0, g - 60.0),
        (1760.0, g),
        (4260.0, g),
        (4420.0, g - 24.0),
        (4640.0, g - 130.0),
        (5000.0, g - 150.0),
        (5200.0, g - 270.0),
        (5700.0, g - 330.0),
        (6096.0, g - 460.0),
    ];
    ground(&hills, bounds.y, Soil, &mut b);
    // A little wooden stage on the left, a stone wall on the right.
    b.push(block(1860.0, g - 96.0, 2080.0, g - 84.0, Planks));
    b.push(block(1872.0, g - 84.0, 1882.0, g, Planks));
    b.push(block(2058.0, g - 84.0, 2068.0, g, Planks));
    b.push(block(4020.0, g - 120.0, 4052.0, g, Brick));
    let mut m = Map {
        blocks: b,
        ambient: [0.86, 0.78, 0.84],
        room: 0.05,
        ambience: Sfx::Dusk,
        cast: vec![("pumpkin", -40.0, 0.0, false), ("butternut", 60.0, 0.0, true), ("hay", 150.0, 0.0, false), ("lantern", 14.0, 0.0, false)],
        ..Map::new(bounds, g, v2(3000.0, g - 90.0), scenery::patch)
    };
    details::patch(&mut m, g, &hills);
    m
}

fn shed() -> Map {
    let bounds = v2(4096.0, 2048.0);
    let g = 1700.0;
    let mut b = vec![
        block(0.0, g, bounds.x, bounds.y, Tiles),
        block(0.0, 0.0, 96.0, g, Tiles),
        block(bounds.x - 96.0, 0.0, bounds.x, g, Tiles),
        block(96.0, 0.0, bounds.x - 96.0, 96.0, Tiles),
    ];
    // Shelves for dropping things from.
    b.push(block(96.0, g - 320.0, 480.0, g - 288.0, Tiles));
    b.push(block(96.0, g - 704.0, 480.0, g - 672.0, Tiles));
    b.push(block(bounds.x - 480.0, g - 320.0, bounds.x - 96.0, g - 288.0, Tiles));
    b.push(Block::poly(&[(3100.0, g), (3420.0, g - 160.0), (3420.0, g)], Tiles));
    let mut m = Map {
        blocks: b,
        ambient: [1.0, 1.0, 1.0],
        room: 0.35,
        ambience: Sfx::Room,
        cast: vec![("dummy", -30.0, 0.0, false), ("crate", 90.0, 0.0, false), ("crate", 126.0, 0.0, false), ("smallcrate", 106.0, 40.0, false), ("motor", -140.0, 0.0, false)],
        ..Map::new(bounds, g, v2(1700.0, g - 90.0), scenery::shed)
    };
    details::shed(&mut m, g, bounds.x);
    m
}

fn cellar() -> Map {
    let bounds = v2(3584.0, 1792.0);
    let g = 1400.0;
    let mut b = vec![
        block(0.0, g, bounds.x, bounds.y, Brick),
        block(0.0, 0.0, 200.0, g, Brick),
        block(bounds.x - 200.0, 0.0, bounds.x, g, Brick),
        block(200.0, 0.0, bounds.x - 200.0, 820.0, Brick),
    ];
    // Two dividing walls with doorways, a gallery and some pillars.
    for x in [1180.0, 2360.0] {
        b.push(block(x, 820.0, x + 48.0, g - 128.0, Brick));
    }
    b.push(block(1500.0, g - 250.0, 2080.0, g - 238.0, Planks));
    b.push(block(1506.0, g - 238.0, 1518.0, g, Planks));
    b.push(block(2062.0, g - 238.0, 2074.0, g, Planks));
    b.push(block(200.0, g - 96.0, 420.0, g, Brick));
    b.push(block(420.0, g - 48.0, 500.0, g, Brick));
    let lamp = |x, y, r| Lamp { p: v2(x, y), r, c: [0.85, 0.55, 0.26], beat: Beat::Flicker };
    let mut m = Map {
        blocks: b,
        ambient: [0.36, 0.31, 0.42],
        lamps: vec![lamp(700.0, g - 330.0, 330.0), lamp(1790.0, g - 420.0, 380.0), lamp(2880.0, g - 330.0, 330.0)],
        room: 0.8,
        ambience: Sfx::Cave,
        cast: vec![("calabash", 60.0, 0.0, true), ("barrel", -90.0, 0.0, false), ("lantern", 16.0, 0.0, false)],
        ..Map::new(bounds, g, v2(1780.0, g - 100.0), scenery::cellar)
    };
    details::cellar(&mut m, g, 820.0);
    m
}

fn quarry() -> Map {
    let bounds = v2(5120.0, 4096.0);
    let g = 3500.0;
    let mut b = Vec::new();
    ends(bounds, Rock, &mut b);
    // Terraces stepping down to the pit floor from both sides.
    b.push(block(0.0, g, bounds.x, bounds.y, Rock));
    for (i, x) in [460.0, 860.0, 1200.0, 1480.0].into_iter().enumerate() {
        let top = g - 1500.0 + i as f32 * 380.0;
        b.push(block(48.0, top, x, g, Rock));
    }
    for (i, x) in [4500.0, 4060.0, 3700.0].into_iter().enumerate() {
        let top = g - 1500.0 + i as f32 * 500.0;
        b.push(block(x, top, bounds.x - 48.0, g, Rock));
    }
    b.push(Block::poly(&[(1480.0, g - 190.0), (1860.0, g), (1480.0, g)], Rock));
    // An old crane arm over the drop.
    b.push(block(460.0, g - 1512.0, 900.0, g - 1500.0, Planks));
    let mut m = Map {
        blocks: b,
        ambient: [0.95, 0.97, 1.0],
        room: 0.3,
        ambience: Sfx::Wind,
        cast: vec![("truck", 0.0, 0.0, false), ("cuke", -130.0, 0.0, false), ("boulder", 150.0, 0.0, false)],
        ..Map::new(bounds, g, v2(2700.0, g - 90.0), scenery::quarry)
    };
    details::quarry(&mut m, g);
    m
}

fn pond() -> Map {
    let bounds = v2(5120.0, 2560.0);
    let g = 1900.0;
    let mut b = Vec::new();
    ends(bounds, Rock, &mut b);
    let bank = [
        (48.0, g - 260.0),
        (500.0, g - 200.0),
        (900.0, g - 40.0),
        (1200.0, g),
        (1900.0, g),
        (2060.0, g + 60.0),
        (2240.0, g + 250.0),
        (2460.0, g + 330.0),
        (3080.0, g + 330.0),
        (3260.0, g + 240.0),
        (3400.0, g + 60.0),
        (3520.0, g),
        (4200.0, g),
        (4600.0, g - 90.0),
        (5072.0, g - 240.0),
    ];
    ground(&bank, bounds.y, Soil, &mut b);
    // The jetty.
    b.push(block(1880.0, g - 14.0, 2420.0, g - 2.0, Planks));
    for x in [2130.0, 2270.0, 2404.0] {
        b.push(block(x, g - 2.0, x + 10.0, g + 336.0, Planks));
    }
    let mut m = Map {
        blocks: b,
        pools: vec![Pool { x0: 1900.0, x1: 3524.0, top: g + 26.0, bottom: g + 340.0, k: 0 }],
        ambient: [0.94, 0.9, 0.95],
        room: 0.08,
        ambience: Sfx::Birds,
        cast: vec![("melon", 60.0, 0.0, false), ("duck", 110.0, 0.0, false), ("cart", -60.0, 0.0, false)],
        ..Map::new(bounds, g, v2(1700.0, g - 60.0), scenery::pond)
    };
    details::pond(&mut m, g, &bank);
    m
}

fn moon() -> Map {
    let bounds = v2(6144.0, 3072.0);
    let g = 2500.0;
    let mut b = Vec::new();
    ends(bounds, Moon, &mut b);
    let mut pts = vec![(48.0, g - 300.0), (520.0, g - 260.0), (900.0, g - 60.0), (1300.0, g)];
    // Craters.
    for (x, w, d) in [(1700.0, 170.0, 70.0), (3900.0, 260.0, 120.0)] {
        pts.extend([(x - w, g), (x - w * 0.86, g - 18.0), (x - w * 0.6, g + d * 0.6), (x, g + d), (x + w * 0.6, g + d * 0.6), (x + w * 0.86, g - 18.0), (x + w, g)]);
    }
    pts.extend([(4900.0, g), (5300.0, g - 120.0), (6096.0, g - 340.0)]);
    ground(&pts, bounds.y, Moon, &mut b);
    // A flat-topped rock to jump from, and a stone arch.
    b.push(Block::poly(&[(2230.0, g), (2300.0, g - 300.0), (2520.0, g - 300.0), (2560.0, g)], Moon));
    b.push(block(3160.0, g - 150.0, 3480.0, g - 128.0, Moon));
    b.push(block(3176.0, g - 128.0, 3204.0, g, Moon));
    b.push(block(3436.0, g - 128.0, 3464.0, g, Moon));
    let mut m = Map {
        blocks: b,
        gravity: 0.17,
        ambient: [0.66, 0.6, 0.86],
        room: 0.15,
        ambience: Sfx::Space,
        cast: vec![("luffa", -60.0, 26.0, false), ("cuke", 90.0, 0.0, true), ("ball", 20.0, 50.0, false)],
        ..Map::new(bounds, g, v2(2900.0, g - 90.0), scenery::moonrise)
    };
    details::moon(&mut m, g, &pts);
    m
}
