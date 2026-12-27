//! The sandbox itself: every object in it, how they are made, broken and removed, and the order
//! in which things happen each tick.

pub mod catalog;
pub mod draw;
pub mod events;
pub mod folk;
pub mod fx;
pub mod gear;
pub mod gear2;
pub mod harm;
pub mod heat;
pub mod liquid;
pub mod maps;
pub mod plant;
pub mod save;
pub(crate) mod places;
mod places2;
mod places3;
pub(crate) mod places4;
mod details;
mod wild;
pub mod show;
pub mod solid;
pub mod tools;

use crate::audio::Sfx;
use crate::gfx::pix::*;
use crate::gfx::terrain::Terrain;
use crate::math::*;
use crate::phys::*;
use catalog::*;
use fx::*;
use std::sync::Arc;

/// Seconds per tick.
pub const DT: f32 = 1.0 / 60.0;
/// Objects share their number with their physics body.
pub type Id = u32;

/// Joint tags.
pub const TAG_LIMB: u32 = 1;
pub const TAG_GEAR: u32 = 2;
pub const TAG_LINK: u32 = 3;
/// Holds a limb of a plant.
pub const TAG_STEM: u32 = 4;
/// Holds what a mod fastened to one of its items.
pub const TAG_PART: u32 = 5;

/// An object that may have gone away in the meantime.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ref {
    pub id: Id,
    pub gen: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Gone,
    Land,
    Item(u16),
    /// A piece of a gourd person.
    Part,
    /// Broken-off bits.
    Scrap,
}

#[derive(Clone, Debug)]
pub struct Obj {
    pub kind: Kind,
    pub spr: Arc<Sprite>,
    /// Centre of mass in sprite pixels.
    pub org: V2,
    pub flip: bool,
    pub main: Mat,
    /// Pixels when whole, and pixels left.
    pub full: u32,
    pub count: u32,
    /// Drawing order.
    pub z: u32,
    /// Things spawned as one share a set.
    pub set: u32,
    pub folk: u32,
    pub part: u8,
    pub temp: f32,
    pub wet: f32,
    pub oil: f32,
    pub fire: f32,
    pub frost: f32,
    pub volt: f32,
    pub on: bool,
    pub input: bool,
    pub was: bool,
    pub out: bool,
    pub t: f32,
    pub cool: f32,
    /// Player setting: strength or speed.
    pub dial: f32,
    /// Seconds until debris disappears.
    pub life: f32,
    pub hush: f32,
    pub crush: f32,
    /// Seconds a severed piece keeps dripping, and what.
    pub drip: f32,
    pub sap: u32,
    pub hit: f32,
    /// Mass multiplier on top of what the materials weigh.
    pub heft: f32,
    /// Takes part in signals this tick; wires coming in, and how many of those are on.
    pub wired: bool,
    pub ins: u8,
    pub hot: u8,
    /// Pixels lost since the collision shape was last updated.
    pub worn: u32,
    /// Can't be damaged at all.
    pub proof: bool,
    /// Glue on it, 1 = dripping with it.
    pub tacky: f32,
    /// The player took its weight away.
    pub weightless: bool,
    /// Which liquid the player filled it with, [`DEFAULT_FILL`] for its usual one.
    pub fill: u16,
    /// Seconds until power comes back after a blackout.
    pub dead: f32,
    /// Seconds until it can be teleported again.
    pub port: f32,
    /// What a delay has heard lately, newest first.
    pub past: u128,
    /// What it remembers, if it has rules to follow.
    pub mind: Option<Box<events::Mind>>,
    stale: bool,
}

/// See [`Obj::fill`].
pub const DEFAULT_FILL: u16 = u16::MAX;

impl Obj {
    fn new(kind: Kind, spr: Arc<Sprite>) -> Obj {
        Obj {
            kind,
            spr,
            org: V2::ZERO,
            flip: false,
            main: Mat::None,
            full: 0,
            count: 0,
            z: 0,
            set: 0,
            folk: NONE,
            part: 0,
            temp: ROOM_TEMP,
            wet: 0.0,
            oil: 0.0,
            fire: 0.0,
            frost: 0.0,
            volt: 0.0,
            on: false,
            input: false,
            was: false,
            out: false,
            t: 0.0,
            cool: 0.0,
            dial: 1.0,
            life: f32::INFINITY,
            hush: 0.0,
            crush: 0.0,
            drip: 0.0,
            sap: 0xf08a1f,
            hit: 0.0,
            heft: 1.0,
            wired: false,
            ins: 0,
            hot: 0,
            worn: 0,
            proof: false,
            tacky: 0.0,
            weightless: false,
            fill: DEFAULT_FILL,
            dead: 0.0,
            port: 0.0,
            past: 0,
            mind: None,
            stale: false,
        }
    }
    pub fn real(&self) -> bool {
        !matches!(self.kind, Kind::Gone | Kind::Land)
    }
    pub fn item(&self) -> Option<&'static Item> {
        match self.kind {
            Kind::Item(i) => Some(&items()[i as usize]),
            _ => None,
        }
    }
    pub fn act(&self) -> Act {
        self.item().map_or(Act::Plain, |i| i.act)
    }
    pub fn key(&self) -> &'static str {
        self.item().map_or("", |i| i.key)
    }
    /// Key of the item whose ways it has, see [`Item::kin`].
    pub fn kin(&self) -> &'static str {
        self.item().map_or("", |i| i.kin())
    }
    pub fn fit(&self) -> (f32, f32) {
        self.item().map_or((1.0, 1.0), |i| i.fit())
    }
    /// Running, by hand or by wire.
    pub fn live(&self) -> bool {
        self.on != self.input && self.dead <= 0.0
    }
    /// The liquid it holds or gives, for things that can be filled.
    pub fn holds(&self) -> Option<u16> {
        let usual = self.item()?.holds()?;
        Some(if (self.fill as usize) < liquid::liquids().len() { self.fill } else { usual })
    }
    /// A catalogue point (facing right) in this object's own sprite.
    pub fn pt(&self, p: (f32, f32)) -> V2 {
        let (x, y) = self.fit();
        flip_pt((p.0 * x, p.1 * y), self.spr.w, self.flip)
    }
    /// A catalogue direction, mirrored if the object is.
    pub fn dir(&self, d: (f32, f32)) -> V2 {
        v2(if self.flip { -d.0 } else { d.0 }, d.1).norm()
    }
}

pub const ROOM_TEMP: f32 = 20.0;

/// How two things are connected.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tie {
    Rope,
    Rod,
    Spring,
    Weld,
    Hinge,
    Wire,
    /// A hand holding something.
    Grip,
    /// A blade stuck in something: `a` is the victim, `b` the blade.
    Stab,
    /// Glued on, or set in cement.
    Bond,
}

#[derive(Clone, Debug)]
pub struct Link {
    pub tie: Tie,
    /// `a` may be [`NONE`]: tied to the world, `la` is then a world position.
    pub a: Id,
    pub b: Id,
    /// Relative to each body's centre of mass.
    pub la: V2,
    pub lb: V2,
    pub joint: u32,
    pub jgen: u32,
    /// Stabs: deepest point so far.
    pub depth: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rules {
    pub juice: bool,
    /// Seconds small debris lasts.
    pub debris: f32,
    pub wander: bool,
    pub unbreakable: bool,
    pub gravity: f32,
    pub shake: bool,
    /// 1 = the map's own light, 0 = the middle of the night.
    pub day: f32,
}

impl Default for Rules {
    fn default() -> Self {
        Rules { juice: true, debris: 30.0, wander: false, unbreakable: false, gravity: 1.0, shake: true, day: 1.0 }
    }
}

pub struct Game {
    pub phys: World,
    pub objs: Vec<Obj>,
    pub folks: Vec<folk::Folk>,
    pub links: Vec<Link>,
    pub land: Terrain,
    pub map: maps::Map,
    /// Pictures of the moving things the place is decorated with, in the same order.
    pub toys: Vec<Sprite>,
    pub bits: Vec<Bit>,
    pub shots: Vec<harm::Shot>,
    pub flashes: Vec<Flash>,
    pub rings: Vec<Ring>,
    pub zaps: Vec<Zap>,
    pub beams: Vec<Beam>,
    pub noises: Vec<Noise>,
    pub hums: Vec<Hum>,
    pub booms: Vec<harm::Pending>,
    pub rng: Rng,
    pub tick: u64,
    pub time: f32,
    pub shake: f32,
    pub rules: Rules,
    pub grab: Option<tools::Grab>,
    /// Where the player's cursor is, for things that look at or aim at it.
    pub cursor: V2,
    /// Water surface per pool: height offset and speed per column.
    pub waves: Vec<Vec<(f32, f32)>>,
    pub fluid: fluid::Fluid,
    pub plants: Vec<plant::Plant>,
    /// Things in saved data that this game has never heard of, most likely from a mod.
    pub lost: u32,
    /// Keys the player is holding down, one bit for each of [`gear2::KEYS`].
    pub keys: u8,
    /// Radio channels that carry a signal, this tick and the last one.
    pub air: [u16; 2],
    /// What things from mods are saying.
    pub words: Vec<events::Word>,
    /// What has happened to things with rules, and what those rules still have to do.
    news: Vec<events::News>,
    later: Vec<events::Later>,
    births: usize,
    /// How deep the thing being made is inside others that have it as a part.
    nest: u8,
    dirty: Vec<Ref>,
    order: u32,
    next: u32,
    pub cost: Cost,
}

/// Microseconds spent in the last tick.
#[derive(Clone, Copy, Debug, Default)]
pub struct Cost {
    pub phys: f32,
    pub total: f32,
    /// Microseconds spent in each part of the step.
    pub parts: [f32; PARTS.len()],
}

pub const PARTS: [&str; 13] = ["gear", "folk", "shots", "water", "physics", "hits", "booms", "heat", "bits", "tidy", "liquids", "plants", "rules"];

impl Game {
    pub fn new(map: maps::Map) -> Game {
        Game::part_of(map, None)
    }

    /// With `only`, no more of the place gets painted than that. Good enough for taking a picture.
    pub fn part_of(mut map: maps::Map, only: Option<Aabb>) -> Game {
        let b = map.bounds;
        let area = Aabb::new(0.0, 0.0, b.x, b.y);
        let mut phys = World::new(area);
        phys.gravity = v2(0.0, 9.81 * M * map.gravity);
        let land = match only {
            None => maps::land(&mut map),
            _ => Terrain::build(b, &map.blocks, std::mem::take(&mut map.set), only),
        };
        let toys = map.toys.iter().map(|t| (t.pic)()).collect();
        let waves = map.pools.iter().map(|p| vec![(0.0, 0.0); ((p.x1 - p.x0) / 4.0) as usize + 2]).collect();
        let mut g = Game {
            phys,
            objs: Vec::new(),
            folks: Vec::new(),
            links: Vec::new(),
            land,
            map,
            toys,
            bits: Vec::new(),
            shots: Vec::new(),
            flashes: Vec::new(),
            rings: Vec::new(),
            zaps: Vec::new(),
            beams: Vec::new(),
            noises: Vec::new(),
            hums: Vec::new(),
            booms: Vec::new(),
            rng: Rng::new(2024),
            tick: 0,
            time: 0.0,
            shake: 0.0,
            rules: Rules::default(),
            grab: None,
            cursor: V2::ZERO,
            waves,
            fluid: fluid::Fluid::new(area),
            plants: Vec::new(),
            lost: 0,
            keys: 0,
            air: [0; 2],
            words: Vec::new(),
            news: Vec::new(),
            later: Vec::new(),
            births: 0,
            nest: 0,
            dirty: Vec::new(),
            order: 1,
            next: 1,
            cost: Cost::default(),
        };
        for blk in g.map.blocks.clone() {
            let mid = blk.aabb().center();
            let pts: Vec<V2> = blk.pts.iter().map(|&p| p - mid).collect();
            let Some(poly) = Poly::from_ring(&pts) else { continue };
            let mut o = Obj::new(Kind::Land, Arc::default());
            // Land remembers what it is made of, see `ground`.
            o.part = blk.skin as u8;
            g.add(o, &BodyDef { pos: mid, polys: &[poly], fric: blk.skin.fric(), is_static: true, ..Default::default() });
        }
        g
    }

    /// Put up the furniture the place comes with. Only for somebody who really goes there: tests and
    /// saved worlds start out empty.
    pub fn furnish(&mut self) {
        if let Some(all) = self.map.stuff.take() {
            self.restore(&all);
        }
        for p in std::mem::take(&mut self.map.props) {
            let Some(i) = find(p.key) else { continue };
            let made = self.spawn(i, p.p - v2(0.0, picture(i).h as f32 * 0.5), p.flip);
            // Wheels hang out below the picture, soles don't reach its edge: stand it on what it really
            // touches the ground with.
            let foot = made.iter().map(|&id| self.phys.body_aabb(id).hi.y).fold(f32::MIN, f32::max);
            for &id in &made {
                let b = &self.phys.bodies[id as usize];
                let (at, ang) = (b.pos + v2(0.0, p.p.y - foot), b.ang);
                self.phys.place(id, at, ang);
            }
            if p.fixed {
                for id in made {
                    self.freeze(id, true);
                }
            }
        }
    }

    /// Put an object and its body into the world.
    fn add(&mut self, mut o: Obj, d: &BodyDef) -> Id {
        let id = self.phys.add_body(d);
        if o.z == 0 {
            self.order += 1;
            o.z = self.order << 4;
        }
        if id as usize == self.objs.len() {
            self.objs.push(o);
        } else {
            self.objs[id as usize] = o;
        }
        id
    }

    pub fn fresh(&mut self) -> u32 {
        self.next += 1;
        self.next
    }

    pub fn handle(&self, id: Id) -> Ref {
        Ref { id, gen: self.phys.bodies[id as usize].gen }
    }
    pub fn get(&self, r: Ref) -> Option<Id> {
        let b = self.phys.bodies.get(r.id as usize)?;
        (b.alive && b.gen == r.gen && self.objs[r.id as usize].real()).then_some(r.id)
    }
    /// Everything that isn't part of the map.
    pub fn ids(&self) -> impl Iterator<Item = Id> + '_ {
        self.objs.iter().enumerate().filter(|(_, o)| o.real()).map(|(i, _)| i as Id)
    }

    // ---- making things ------------------------------------------------------------------

    /// Make a single body from a picture. `pos` is where the sprite's middle goes.
    pub fn make(&mut self, kind: Kind, spr: Arc<Sprite>, flip: bool, pos: V2, ang: f32) -> Option<Id> {
        let s = solid::solid(&spr)?;
        let info = s.main.info();
        let mid = v2(spr.w as f32, spr.h as f32) * 0.5;
        let mut o = Obj::new(kind, spr);
        o.org = s.org;
        o.flip = flip;
        o.main = s.main;
        o.full = s.count;
        o.count = s.count;
        o.proof = o.item().is_some_and(|i| i.extra.map_or(matches!(i.key, "girder" | "vat"), |e| e.proof));
        o.mind = o.item().filter(|i| !i.rules().is_empty()).map(|_| Box::default());
        let at = pos + Rot::new(ang).mul(s.org - mid);
        Some(self.add(o, &BodyDef { pos: at, ang, mass: s.mass, inertia: s.inertia, polys: &s.polys, fric: info.fric, rest: info.rest, ..Default::default() }))
    }

    fn make_item(&mut self, key: &str, flip: bool, pos: V2) -> Option<Id> {
        let i = find(key)?;
        let spr = if flip { picture_flipped(i) } else { picture(i) }.clone();
        let id = self.make(Kind::Item(i), spr, flip, pos, 0.0)?;
        self.objs[id as usize].heft = items()[i as usize].extra.map_or_else(|| heft(key), |e| e.heft);
        self.weigh(id);
        Some(id)
    }

    /// Spawn a catalogue item centred on `pos`. Returns every body it consists of, main one first.
    pub fn spawn(&mut self, item: u16, pos: V2, flip: bool) -> Vec<Id> {
        let it = &items()[item as usize];
        match it.act {
            Act::Folk(s) => return self.spawn_folk(s, pos, flip),
            Act::Liquid(k) => {
                self.pour(k, pos, V2::ZERO, 14.0, 40, 0);
                return Vec::new();
            }
            _ => {}
        }
        let Some(id) = self.make_item(it.key, flip, pos) else { return Vec::new() };
        let set = self.fresh();
        let mut all = vec![id];
        let side = if flip { -1.0 } else { 1.0 };
        let (w, h) = (self.objs[id as usize].spr.w as f32, self.objs[id as usize].spr.h as f32);
        // Points in the main sprite, measured from its middle and mirrored with it.
        let (fx, fy) = it.fit();
        let at = |x: f32, y: f32| pos + v2((x * fx - w * 0.5) * side, y * fy - h * 0.5);
        match it.act {
            Act::Truck | Act::Cart | Act::Deck if it.extra.is_some_and(|e| e.wheels) => {}
            Act::Truck if it.kin() == "tractor" => {
                all.extend(self.axle(id, "wheel_huge", at(32.0, 42.0), 6.0, 0.8));
                all.extend(self.axle(id, "wheel_big", at(98.0, 53.0), 6.0, 0.8));
            }
            Act::Truck => {
                for x in [28.0, 122.0] {
                    all.extend(self.axle(id, "wheel_big", at(x, 47.0), 5.5, 0.75));
                }
            }
            Act::Cart => {
                for x in [20.0, 72.0] {
                    all.extend(self.axle(id, "wheel_wood", at(x, 25.0), 0.0, 1.0));
                }
            }
            Act::Deck => {
                for x in [12.0, 44.0] {
                    all.extend(self.axle(id, "wheel_small", at(x, 10.0), 0.0, 1.0));
                }
            }
            Act::Piston => {
                if let Some(head) = self.make_item("piston_head", flip, at(11.0, -2.0)) {
                    let mut j = Joint::new(JKind::Slide, id, head);
                    let p = at(11.0, 13.0);
                    j.la = self.phys.to_local(id, p);
                    j.lb = self.phys.to_local(head, p);
                    j.axis = v2(0.0, -1.0);
                    j.lock = true;
                    j.limit = Some((0.0, 30.0));
                    j.tag = TAG_GEAR;
                    self.phys.add_joint(j);
                    self.objs[head as usize].z = self.objs[id as usize].z - 1;
                    all.push(head);
                }
            }
            Act::Press => {
                if let Some(plate) = self.make_item("press_plate", flip, at(44.0, 22.0)) {
                    let mut j = Joint::new(JKind::Slide, id, plate);
                    let p = at(44.0, 22.0);
                    j.la = self.phys.to_local(id, p);
                    j.lb = self.phys.to_local(plate, p);
                    j.axis = v2(0.0, 1.0);
                    j.lock = true;
                    j.limit = Some((0.0, 52.0));
                    j.motor = Some((0.0, 4.0e6));
                    j.tag = TAG_GEAR;
                    self.phys.add_joint(j);
                    self.objs[plate as usize].z = self.objs[id as usize].z - 1;
                    all.push(plate);
                }
            }
            Act::Blender => {
                if let Some(b) = self.make_item("blender_blade", flip, at(38.0, 68.0)) {
                    let mut j = self.phys.pin_at(id, b, at(38.0, 68.0));
                    j.tag = TAG_GEAR;
                    self.phys.add_joint(j);
                    self.objs[b as usize].z = self.objs[id as usize].z - 1;
                    all.push(b);
                }
            }
            Act::Balloon => {
                self.phys.bodies[id as usize].lin_damp = 0.9;
                self.phys.bodies[id as usize].ang_damp = 2.0;
            }
            Act::Lantern | Act::Torch | Act::Drain | Act::Teleport => self.objs[id as usize].on = true,
            Act::Lamp if it.kin() == "streetlamp" => self.objs[id as usize].on = true,
            _ => self.compose(it.kin(), id, pos, flip, &mut all),
        }
        if let Some(e) = it.extra {
            self.attach(id, &e.parts, pos, flip, &mut all);
        }
        if all.len() > 1 {
            let group = self.fresh();
            for &b in &all {
                self.phys.bodies[b as usize].group = group;
            }
        }
        for &b in &all {
            self.objs[b as usize].set = set;
        }
        all
    }

    /// Fasten what a mod wants to come along with one of its items.
    fn attach(&mut self, id: Id, parts: &[Joined], pos: V2, flip: bool, all: &mut Vec<Id>) {
        let side = if flip { -1.0 } else { 1.0 };
        let spr = self.objs[id as usize].spr.clone();
        let half = v2(spr.w as f32, spr.h as f32) * 0.5;
        for p in parts {
            // Parts can have parts, but not without end.
            if all.len() > 60 || self.nest > 2 {
                break;
            }
            let Some(item) = find(p.key) else { continue };
            let hangs = matches!(p.how, Fix::Rope | Fix::Spring);
            // Ropes can end somewhere else than they begin.
            let end = p.by.filter(|_| hangs).unwrap_or(p.at);
            let at = pos + v2((end.0 - half.x) * side, end.1 - half.y);
            if p.how == Fix::Wheel {
                // Large wheels are sprung, small ones sit on a plain axle.
                let hz = if picture(item).w >= 24 { 5.5 } else { 0.0 };
                if let Some(w) = self.axle(id, p.key, at, hz, 0.75) {
                    if p.behind {
                        self.objs[w as usize].z = self.objs[id as usize].z - 1;
                    }
                    all.push(w);
                }
                continue;
            }
            let pic = picture(item);
            let size = v2(pic.w as f32, pic.h as f32) * 0.5;
            let by = match p.by {
                // By the middle of its top, or of its bottom if it is above whatever it is tied to.
                _ if hangs && end.1 < p.at.1 => v2(size.x, (0..pic.h).rfind(|&y| pic.get(pic.w / 2, y) != 0).unwrap_or(pic.h - 1) as f32),
                _ if hangs => v2(size.x, (0..pic.h).find(|&y| pic.get(pic.w / 2, y) != 0).unwrap_or(0) as f32 + 1.0),
                Some(b) => v2(b.0, b.1),
                None => size,
            };
            let mid = at - v2((by.x - size.x) * side, by.y - size.y);
            self.nest += 1;
            let made = self.spawn(item, mid, flip);
            self.nest -= 1;
            let Some(&other) = made.first() else { continue };
            match p.how {
                Fix::Rope | Fix::Spring => {
                    // From the nearest bit of the thing it hangs on.
                    let q = v2(if flip { half.x * 2.0 - p.at.0 } else { p.at.0 }, p.at.1);
                    let near = (0..spr.h).flat_map(|y| (0..spr.w).map(move |x| (x, y))).filter(|&(x, y)| spr.get(x, y) != 0).map(|(x, y)| v2(x as f32 + 0.5, y as f32 + 0.5)).min_by(|a, b| (*a - q).len2().total_cmp(&(*b - q).len2()));
                    let from = near.map_or(at, |n| pos + n - half);
                    self.tie(if p.how == Fix::Rope { Tie::Rope } else { Tie::Spring }, id, other, from, at, true);
                }
                _ => {
                    let mut j = self.phys.pin_at(id, other, at);
                    j.lock = p.how == Fix::Weld;
                    j.tag = TAG_PART;
                    j.break_force = 9.0e6;
                    self.phys.add_joint(j);
                }
            }
            let z = self.objs[id as usize].z;
            for &m in &made {
                let o = &mut self.objs[m as usize];
                o.z = if p.behind { z - 1 } else { z + 1 + all.len() as u32 % 6 };
            }
            all.extend(made);
        }
    }

    /// Hang a wheel under a vehicle. `hz` = 0 gives a rigid axle.
    fn axle(&mut self, body: Id, wheel: &str, at: V2, hz: f32, zeta: f32) -> Option<Id> {
        let w = self.make_item(wheel, false, at)?;
        self.objs[w as usize].z = self.objs[body as usize].z + 1;
        let mut j;
        if hz > 0.0 {
            j = Joint::new(JKind::Slide, body, w);
            j.la = self.phys.to_local(body, at);
            j.axis = v2(0.0, 1.0);
            j.limit = Some((-5.0, 5.0));
            j.spring = Some(Spring { hz, zeta, target: 1.5, max: f32::INFINITY });
        } else {
            j = self.phys.pin_at(body, w, at);
        }
        j.break_force = 9.0e6;
        j.tag = TAG_GEAR;
        self.phys.add_joint(j);
        Some(w)
    }

    // ---- removing things ----------------------------------------------------------------

    /// Take one object out of the world.
    pub fn kill(&mut self, id: Id) {
        if !self.objs[id as usize].real() {
            return;
        }
        if self.grab.as_ref().is_some_and(|g| g.body == id) {
            self.let_go();
        }
        self.links.retain(|l| l.a != id && l.b != id);
        let f = self.objs[id as usize].folk;
        self.phys.remove_body(id);
        self.objs[id as usize] = Obj::new(Kind::Gone, Arc::default());
        if f != NONE {
            self.folk_lost(f, id);
        }
    }

    /// Remove an object together with whatever it was spawned with.
    pub fn kill_set(&mut self, id: Id) {
        let o = &self.objs[id as usize];
        if !o.real() {
            return;
        }
        let (set, folk) = (o.set, o.folk);
        let all: Vec<Id> = self.ids().filter(|&i| i == id || (set != 0 && self.objs[i as usize].set == set) || (folk != NONE && self.objs[i as usize].folk == folk)).collect();
        for i in all {
            self.kill(i);
        }
    }

    pub fn clear(&mut self) {
        for i in self.ids().collect::<Vec<_>>() {
            self.kill(i);
        }
        self.folks.clear();
        self.links.clear();
        self.bits.clear();
        self.shots.clear();
        self.booms.clear();
        self.flashes.clear();
        self.fluid.clear();
        self.plants.clear();
        self.words.clear();
        self.news.clear();
        self.later.clear();
    }

    /// Turn what is left of an object into dust.
    pub fn dust(&mut self, id: Id) {
        self.broke(id);
        let (xf, spr, org) = {
            let (b, o) = (&self.phys.bodies[id as usize], &self.objs[id as usize]);
            (b.xf(), o.spr.clone(), o.org)
        };
        let v = self.phys.bodies[id as usize].vel;
        let step = (spr.w * spr.h / 220 + 1).max(1);
        for (k, &c) in spr.col.iter().enumerate() {
            if c != 0 && k as i32 % step == 0 {
                let p = xf.at(v2((k as i32 % spr.w) as f32 + 0.5, (k as i32 / spr.w) as f32 + 0.5) - org);
                let kick = self.rng.in_disc() * 60.0;
                self.bit(BitK::Chip, p, v + kick, c, 1.0, 0.8);
            }
        }
        self.kill(id);
    }

    // ---- pixels -------------------------------------------------------------------------

    /// World point to sprite pixels.
    pub fn to_px(&self, id: Id, p: V2) -> V2 {
        self.phys.to_local(id, p) + self.objs[id as usize].org
    }
    pub fn from_px(&self, id: Id, p: V2) -> V2 {
        self.phys.to_world(id, p - self.objs[id as usize].org)
    }

    /// Colours seen inside a broken pixel.
    pub fn inner(&self, id: Id, m: u8) -> [u32; 3] {
        let o = &self.objs[id as usize];
        let mat = Mat::from_u8(m);
        if o.folk != NONE || mat.is_gourd() {
            if m & crate::art::folk::CORE_ZONE != 0 {
                return Mat::Core.info().inside;
            }
            if let Some(f) = self.folks.get(o.folk as usize) {
                return f.species().pulp;
            }
            return [dim(o.sap, 0.8), o.sap, mix(o.sap, 0xffffff, 0.35)];
        }
        mat.info().inside
    }

    /// Mark an object for new collision shapes at the end of the tick.
    pub fn touch_up(&mut self, id: Id) {
        if !self.objs[id as usize].stale {
            self.objs[id as usize].stale = true;
            let r = self.handle(id);
            self.dirty.push(r);
        }
    }

    /// Friction and bounciness of an object's surface.
    pub(self) fn surface(&self, id: Id) -> (f32, f32) {
        let o = &self.objs[id as usize];
        if o.kind == Kind::Part && o.folk != NONE {
            (self.folks[o.folk as usize].species().fric, 0.05)
        } else {
            let i = o.main.info();
            let e = o.item().and_then(|i| i.extra);
            (e.and_then(|e| e.fric).unwrap_or(i.fric), e.and_then(|e| e.rest).unwrap_or(i.rest))
        }
    }

    /// Break the surface of one pixel without removing it.
    pub fn scar(&mut self, id: Id, x: i32, y: i32) {
        let o = &self.objs[id as usize];
        if !o.spr.inside(x, y) {
            return;
        }
        let i = (y * o.spr.w + x) as usize;
        let m = o.spr.mat[i];
        if m == 0 || m & crate::art::folk::SCAR != 0 {
            return;
        }
        let tones = self.inner(id, m);
        let c = tones[(hash2(x, y, 77) * 2.99) as usize];
        let s = Arc::make_mut(&mut self.objs[id as usize].spr);
        s.col[i] = c;
        s.mat[i] = m | crate::art::folk::SCAR;
    }

    /// Knock a rough hole into an object at a sprite position. Returns the pixels removed.
    pub fn carve(&mut self, id: Id, at: V2, r: f32, spray: V2) -> u32 {
        if self.rules.unbreakable || self.objs[id as usize].proof {
            return 0;
        }
        let xf = self.phys.bodies[id as usize].xf();
        let (org, vel) = (self.objs[id as usize].org, self.phys.bodies[id as usize].vel);
        let (w, h) = (self.objs[id as usize].spr.w, self.objs[id as usize].spr.h);
        let reach = (r + 2.0).ceil() as i32;
        let (cx, cy) = (at.x.floor() as i32, at.y.floor() as i32);
        let mut gone = 0;
        for y in (cy - reach).max(0)..(cy + reach + 1).min(h) {
            for x in (cx - reach).max(0)..(cx + reach + 1).min(w) {
                let i = (y * w + x) as usize;
                if self.objs[id as usize].spr.mat[i] == 0 {
                    continue;
                }
                let d = (x as f32 + 0.5 - at.x).span(y as f32 + 0.5 - at.y);
                let edge = r * (0.75 + 0.45 * hash2(x, y, self.tick as u32));
                if d < edge {
                    let c = self.objs[id as usize].spr.col[i];
                    let s = Arc::make_mut(&mut self.objs[id as usize].spr);
                    s.col[i] = 0;
                    s.mat[i] = 0;
                    gone += 1;
                    if gone % 3 == 1 || gone < 6 {
                        let p = xf.at(v2(x as f32 + 0.5, y as f32 + 0.5) - org);
                        let v = vel + spray * self.rng.range(0.4, 1.1) + self.rng.in_disc() * 45.0;
                        self.bit(BitK::Chip, p, v, c, 1.0, 1.4);
                    }
                } else if d < edge + 1.7 {
                    self.scar(id, x, y);
                }
            }
        }
        if gone > 0 {
            self.touch_up(id);
        }
        gone
    }

    /// Cut along a segment given in sprite pixels.
    pub fn cut_line(&mut self, id: Id, a: V2, b: V2, wide: f32) -> u32 {
        if self.rules.unbreakable || self.objs[id as usize].proof {
            return 0;
        }
        let d = b - a;
        let l2 = d.len2().max(1e-6);
        let (w, h) = (self.objs[id as usize].spr.w, self.objs[id as usize].spr.h);
        let lo = a.min(b) - v2(3.0, 3.0);
        let hi = a.max(b) + v2(3.0, 3.0);
        let mut gone = 0;
        for y in (lo.y as i32).max(0)..(hi.y as i32 + 1).min(h) {
            for x in (lo.x as i32).max(0)..(hi.x as i32 + 1).min(w) {
                let i = (y * w + x) as usize;
                if self.objs[id as usize].spr.mat[i] == 0 {
                    continue;
                }
                let p = v2(x as f32 + 0.5, y as f32 + 0.5);
                let t = clamp01((p - a).dot(d) / l2);
                let dist = (p - a - d * t).len();
                // A little over half a pixel each way, so diagonal cuts leave no bridges.
                if dist < wide.max(0.75) {
                    let s = Arc::make_mut(&mut self.objs[id as usize].spr);
                    s.col[i] = 0;
                    s.mat[i] = 0;
                    gone += 1;
                } else if dist < wide.max(0.75) + 1.3 {
                    self.scar(id, x, y);
                }
            }
        }
        if gone > 0 {
            self.touch_up(id);
        }
        gone
    }

    /// Give changed objects new shapes, and turn loose pieces into objects of their own.
    pub fn settle(&mut self) {
        let mut rounds = 0;
        while !self.dirty.is_empty() && rounds < 4 {
            rounds += 1;
            for r in std::mem::take(&mut self.dirty) {
                if let Some(id) = self.get(r) {
                    self.objs[id as usize].stale = false;
                    self.reshape(id);
                }
            }
        }
    }

    fn reshape(&mut self, id: Id) {
        let spr = self.objs[id as usize].spr.clone();
        let (lab, sizes) = solid::pieces(&spr);
        if sizes.iter().all(|&n| n < 5) {
            return self.dust(id);
        }
        // Anything full of air or water doesn't survive a hole.
        let o = &self.objs[id as usize];
        if matches!(o.act(), Act::Balloon | Act::WaterBomb | Act::Flask(_)) && sizes.iter().sum::<u32>() + 6 < o.full {
            return self.pop(id);
        }
        let old = self.objs[id as usize].org;
        let (xf, vel, w) = {
            let b = &self.phys.bodies[id as usize];
            (b.xf(), b.vel, b.w)
        };
        let nearest = |p: V2, reach: i32| -> u16 {
            let (cx, cy) = (p.x.floor() as i32, p.y.floor() as i32);
            let mut best = (f32::MAX, 0);
            for y in cy - reach..=cy + reach {
                for x in cx - reach..=cx + reach {
                    if spr.inside(x, y) {
                        let l = lab[(y * spr.w + x) as usize];
                        let d = (v2(x as f32 + 0.5, y as f32 + 0.5) - p).len2();
                        if l != 0 && d < best.0 {
                            best = (d, l);
                        }
                    }
                }
            }
            best.1
        };

        // Which piece keeps being "the" object: for limbs the one still attached, else the biggest.
        let mut keep = (0..sizes.len()).max_by_key(|&i| sizes[i]).unwrap_or(0) as u16 + 1;
        let o = &self.objs[id as usize];
        if o.kind == Kind::Part && o.folk != NONE {
            if let Some(p) = self.folks[o.folk as usize].socket(o.part as usize) {
                let l = nearest(p, 3);
                if l != 0 && sizes[l as usize - 1] >= 5 {
                    keep = l;
                }
            }
        }

        // Find out which piece every joint and link hangs on.
        let joints = self.phys.bodies[id as usize].joints.clone();
        let ends: Vec<(u32, V2, u16)> = joints
            .iter()
            .map(|&j| {
                let jt = &self.phys.joints[j as usize];
                let p = if jt.a == id { jt.la } else { jt.lb } + old;
                (j, p, if jt.kind == JKind::Mouse { nearest(p, 8) } else { nearest(p, 4) })
            })
            .collect();
        let ties: Vec<(usize, V2, u16)> = self
            .links
            .iter()
            .enumerate()
            .filter(|(_, l)| l.a == id || l.b == id)
            .map(|(k, l)| {
                let p = if l.a == id { l.la } else { l.lb } + old;
                // A link never parts ways with its own joint.
                let with = ends.iter().find(|e| e.0 == l.joint && self.phys.joints[e.0 as usize].gen == l.jgen);
                (k, p, with.map_or_else(|| nearest(p, 4), |e| e.2))
            })
            .collect();

        let was = self.objs[id as usize].clone();
        let mut fresh: Vec<(u16, Id)> = Vec::new();
        if sizes.len() > 1 {
            for (k, &n) in sizes.iter().enumerate() {
                let l = k as u16 + 1;
                if l == keep {
                    continue;
                }
                let (sub, ox, oy) = solid::extract(&spr, &lab, l);
                let o = v2(ox as f32, oy as f32);
                if n < 5 {
                    for (i, &c) in sub.col.iter().enumerate() {
                        if c != 0 {
                            let p = xf.at(o + v2((i as i32 % sub.w) as f32 + 0.5, (i as i32 / sub.w) as f32 + 0.5) - old);
                            let kick = self.rng.in_disc() * 40.0;
                            self.bit(BitK::Chip, p, vel + kick, c, 1.0, 2.0);
                        }
                    }
                    continue;
                }
                let mid = v2(sub.w as f32, sub.h as f32) * 0.5;
                let pos = xf.at(o + mid - old);
                let ang = self.phys.bodies[id as usize].ang;
                let kind = if was.kind == Kind::Part { Kind::Part } else { Kind::Scrap };
                let Some(new) = self.make(kind, Arc::new(sub), was.flip, pos, ang) else { continue };
                let ghost = self.phys.bodies[id as usize].ghost;
                let b = &mut self.phys.bodies[new as usize];
                b.ghost = ghost;
                b.vel = vel + (b.pos - xf.p).perp() * w;
                b.w = w;
                b.group = 0;
                let small = n < 70;
                let q = &mut self.objs[new as usize];
                let z = q.z;
                *q = Obj { spr: q.spr.clone(), org: q.org, main: q.main, full: q.full, count: q.count, kind, mind: None, ..was.clone() };
                q.z = z;
                q.on = false;
                q.input = false;
                q.set = 0;
                q.crush = 0.0;
                q.life = if small { self.rules.debris * (0.7 + 0.6 * hash2(new as i32, n as i32, 3)) } else { f32::INFINITY };
                q.stale = false;
                q.worn = 0;
                if was.kind == Kind::Part {
                    q.drip = 2.5;
                    self.phys.bodies[new as usize].ang_damp = 0.5;
                }
                if was.weightless {
                    self.lighten(new, true);
                }
                self.weigh(new);
                fresh.push((l, new));
            }
        }

        // Hang links and joints on the right pieces. Links come first: losing a joint also takes
        // links off the list, and these are known by their place in it.
        let mut lost = Vec::new();
        for (k, p, l) in ties {
            if l == keep {
                continue;
            }
            if let Some(&(_, to)) = fresh.iter().find(|f| f.0 == l) {
                let local = self.phys.to_local(to, xf.at(p - old));
                let x = &mut self.links[k];
                if x.a == id {
                    x.a = to;
                    x.la = local;
                } else if x.b == id {
                    x.b = to;
                    x.lb = local;
                }
            } else if self.links[k].joint == NONE {
                lost.push(k);
            }
        }
        for k in lost.into_iter().rev() {
            self.links.remove(k);
        }
        for (j, p, l) in ends {
            if l == keep {
                continue;
            }
            match fresh.iter().find(|f| f.0 == l) {
                Some(&(_, to)) => {
                    let local = self.phys.to_local(to, xf.at(p - old));
                    self.phys.move_joint(j, id, to, local);
                    // A stump stays in the ground.
                    if self.phys.joints[j as usize].tag == TAG_STEM && self.phys.joints[j as usize].a == NONE {
                        self.phys.bodies[to as usize].rooted = true;
                        self.phys.bodies[id as usize].rooted = false;
                    }
                    if let Some(g) = &mut self.grab {
                        if g.joint == j {
                            g.body = to;
                            // The piece that isn't in hand is free to tumble.
                            self.phys.bodies[id as usize].drive = Drive::default();
                        }
                    }
                }
                None => {
                    let jt = self.phys.joints[j as usize].clone();
                    self.phys.remove_joint(j);
                    self.links.retain(|x| x.joint != j || x.tie == Tie::Wire);
                    if let Some(g) = self.grab.take_if(|g| g.joint == j) {
                        self.relax(g);
                    }
                    if jt.tag == TAG_LIMB {
                        self.limb_off(&jt);
                    }
                }
            }
        }

        // The remaining piece keeps its slot and canvas, but gets a new balance point.
        if sizes.len() > 1 {
            let s = Arc::make_mut(&mut self.objs[id as usize].spr);
            for (i, &l) in lab.iter().enumerate() {
                if l != 0 && l != keep {
                    s.col[i] = 0;
                    s.mat[i] = 0;
                }
            }
        }
        let spr = self.objs[id as usize].spr.clone();
        let Some(s) = solid::solid(&spr) else { return self.dust(id) };
        let info = s.main.info();
        let d = s.org - old;
        let o = &mut self.objs[id as usize];
        o.org = s.org;
        o.main = s.main;
        o.count = s.count;
        // Broken machines stop working.
        if matches!(o.kind, Kind::Item(_)) && (s.count as f32) < o.full as f32 * 0.6 {
            self.broke(id);
            let o = &mut self.objs[id as usize];
            o.kind = Kind::Scrap;
            o.on = false;
            if s.count < 70 {
                o.life = self.rules.debris;
            }
            self.phys.bodies[id as usize].drive = Drive::default();
            for j in self.phys.bodies[id as usize].joints.clone() {
                let j = &mut self.phys.joints[j as usize];
                if j.tag == TAG_GEAR && j.a == id {
                    j.motor = j.motor.map(|_| (0.0, 2.0e4));
                }
            }
        }
        let shove = xf.q.mul(d);
        let b = &mut self.phys.bodies[id as usize];
        b.pos += shove;
        b.pos0 += shove;
        b.vel += shove.perp() * w;
        self.phys.set_mass(id, s.mass, s.inertia);
        self.phys.set_shapes(id, &s.polys, info.fric, info.rest);
        self.weigh(id);
        for j in self.phys.bodies[id as usize].joints.clone() {
            let j = &mut self.phys.joints[j as usize];
            if j.a == id {
                j.la -= d;
            }
            if j.b == id {
                j.lb -= d;
            }
        }
        for l in &mut self.links {
            if l.a == id {
                l.la -= d;
            }
            if l.b == id {
                l.lb -= d;
            }
        }
        self.phys.wake(id);
        self.phys.wake_touching(id);
        let f = self.objs[id as usize].folk;
        if f != NONE {
            if !fresh.is_empty() {
                self.regroup(f);
            }
            self.folk_checkup(f);
        }
    }

    /// Apply an object's own weight and surface on top of its material's.
    fn weigh(&mut self, id: Id) {
        let k = self.objs[id as usize].heft;
        let (m, i) = (self.phys.bodies[id as usize].mass * k, self.phys.bodies[id as usize].inertia * k);
        self.phys.set_mass(id, m, i);
        let (fric, rest) = self.surface(id);
        self.phys.set_surface(id, fric, rest);
    }

    // ---- one tick -----------------------------------------------------------------------

    pub fn step(&mut self) {
        let t0 = crate::jobs::now_us();
        self.tick += 1;
        self.time += DT;
        self.hums.clear();
        self.beams.clear();
        self.phys.gravity = v2(0.0, 9.81 * M * self.map.gravity * self.rules.gravity);
        let mut mark = t0;
        macro_rules! part {
            ($i:expr, $($run:expr),*) => {{
                $($run;)*
                let t = crate::jobs::now_us();
                self.cost.parts[$i] = (t - mark) as f32;
                mark = t;
            }};
        }
        part!(0, self.run_signals(), self.run_gear());
        part!(1, self.run_folk());
        part!(2, self.run_shots());
        part!(3, self.run_water(), self.run_grab());
        part!(4, self.phys.step(DT));
        part!(10, self.run_liquid());
        part!(5, self.run_snapped(), self.run_stabs(), self.run_hits());
        part!(6, self.run_booms());
        part!(7, self.run_heat());
        part!(12, self.run_rules());
        part!(8, self.run_bits());
        part!(11, self.run_plants());
        part!(9, self.settle(), self.tidy());
        self.cost.phys = self.phys.stats.total_us;
        self.cost.total = (mark - t0) as f32;
    }

    /// Links whose joint broke, and folk who lost a limb.
    fn run_snapped(&mut self) {
        for j in std::mem::take(&mut self.phys.broken) {
            let at = self.phys.to_world(j.b, j.lb);
            match j.tag {
                TAG_LIMB => self.limb_off(&j),
                TAG_LINK => {
                    let Some(k) = self.links.iter().position(|l| l.jgen == j.gen) else { continue };
                    let l = self.links.swap_remove(k);
                    let tie = l.tie;
                    if tie == Tie::Grip {
                        self.released(l.b);
                    }
                    let s = match tie {
                        Tie::Rope | Tie::Spring => Sfx::Bow,
                        Tie::Weld | Tie::Rod | Tie::Hinge => Sfx::Metal,
                        Tie::Bond => Sfx::Squish,
                        _ => Sfx::Snap,
                    };
                    self.noise(s, at, 0.6, 0.8);
                    if tie != Tie::Bond {
                        self.spray(BitK::Spark, at, V2::ZERO, 120.0, 6, lit(0xffd75e, 255), 0.4);
                    }
                }
                TAG_STEM => {
                    self.noise(Sfx::Snap, at, 0.6, 0.9);
                    self.spray(BitK::Chip, at, V2::ZERO, 80.0, 5, 0x588f40, 1.2);
                }
                TAG_GEAR | TAG_PART => {
                    self.noise(Sfx::Heavy, at, 0.6, 1.2);
                    self.spray(BitK::Spark, at, V2::ZERO, 160.0, 10, lit(0xffd75e, 255), 0.5);
                }
                _ => {}
            }
        }
    }

    /// Remove what fell out of the world or outlived its welcome.
    fn tidy(&mut self) {
        let lim = self.map.bounds;
        let mut gone = Vec::new();
        let mut scraps = 0;
        for (i, o) in self.objs.iter_mut().enumerate() {
            if !o.real() {
                continue;
            }
            o.hush -= DT;
            o.port = (o.port - DT).max(0.0);
            o.hit = (o.hit - DT * 4.0).max(0.0);
            if o.life < f32::INFINITY {
                o.life -= DT;
                scraps += 1;
                if o.life <= 0.0 {
                    gone.push(i as Id);
                    continue;
                }
            }
            let p = self.phys.bodies[i].pos;
            if p.y > lim.y + 200.0 || p.x < -200.0 || p.x > lim.x + 200.0 || p.y < -4000.0 {
                gone.push(i as Id);
            }
        }
        // Too many crumbs: age the oldest ones quickly.
        if scraps > 900 {
            let mut old: Vec<(u32, usize)> = self.objs.iter().enumerate().filter(|(_, o)| o.real() && o.life < f32::INFINITY).map(|(i, o)| (o.z, i)).collect();
            old.sort_unstable();
            for &(_, i) in old.iter().take(scraps - 900) {
                self.objs[i].life = self.objs[i].life.min(0.3);
            }
        }
        for id in gone {
            self.kill(id);
        }
        self.shake = (self.shake - DT * (2.0 + self.shake * 5.0)).max(0.0);
    }
}

#[cfg(test)]
pub(crate) mod tests;
