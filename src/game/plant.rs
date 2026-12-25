//! Seeds, and what grows out of them.
//!
//! A plant is a tree of limbs, each an ordinary object made of pixels: it can be cut, burnt, shot or
//! pulled out. A plan says what the plant looks like once it is grown. Growing means that every limb
//! goes through smaller versions of its finished picture, while the joints between them move along.

use super::folk::Order;
use super::*;
use crate::art::folk::part::HEAD;
use crate::art::plants::{self as art, Piece};
use std::f32::consts::PI;

/// What a finished limb is there for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Job {
    Grow,
    /// Turns into one of the patchfolk.
    Folk(usize),
    /// Turns into this item, and grows again once somebody has picked it.
    Bear(&'static str),
    Bite,
}

#[derive(Clone, Debug)]
pub struct Limb {
    /// The limb it grows on, by number. The first one grows out of the ground.
    from: usize,
    /// Where on that limb's finished picture.
    at: V2,
    /// Turned against that limb, clockwise.
    ang: f32,
    spr: Arc<Sprite>,
    /// The point of its own picture that sits there.
    root: V2,
    /// When it grows, as a part of the plant's whole time.
    start: f32,
    end: f32,
    /// How springy: 0 = stiff.
    hz: f32,
    /// Size of the bud. Anything with less than two dozen pixels is too small to be a thing.
    bud: f32,
    job: Job,
}

pub struct Breed {
    /// The hidden item its limbs are.
    pub key: &'static str,
    /// Seconds until it is grown, without any water.
    pub time: f32,
    /// How well it holds on to the ground.
    hold: f32,
    plan: fn(&mut Rng, usize) -> Vec<Limb>,
}

const fn breed(key: &'static str, time: f32, hold: f32, plan: fn(&mut Rng, usize) -> Vec<Limb>) -> Breed {
    Breed { key, time, hold, plan }
}

/// Six kinds of patchfolk come first, by their number.
pub static KINDS: [Breed; 13] = [
    breed("plant_vine", 26.0, 1.7e5, vine),
    breed("plant_vine", 26.0, 1.7e5, vine),
    breed("plant_vine", 26.0, 1.7e5, vine),
    breed("plant_vine", 26.0, 1.7e5, vine),
    breed("plant_vine", 26.0, 1.7e5, vine),
    breed("plant_vine", 26.0, 1.7e5, vine),
    breed("plant_sunflower", 24.0, 1.2e5, sunflower),
    breed("plant_bean", 40.0, 9e5, beanstalk),
    breed("plant_oak", 45.0, 3e7, oak),
    breed("plant_cactus", 30.0, 1e6, cactus),
    breed("plant_snapper", 28.0, 4e5, snapper),
    breed("plant_boom", 26.0, 4e5, boombush),
    breed("plant_glow", 20.0, 1.5e5, glowcaps),
];
pub const CACTUS: u8 = 9;
pub const SNAPPER: u8 = 10;
pub const GLOW: u8 = 12;

/// How far a snapper can reach, from where it stands.
const REACH: f32 = 122.0;
/// Growing happens in jumps this often.
const EVERY: u64 = 4;

// ---- plans ------------------------------------------------------------------------------

struct Plan(Vec<Limb>);

impl Plan {
    #[allow(clippy::too_many_arguments)]
    fn add(&mut self, from: usize, at: V2, ang: f32, piece: Piece, time: (f32, f32), hz: f32, job: Job) -> usize {
        let bud = (24.0 / piece.0.count().max(1) as f32).sqrt().clamp(0.16, 0.85);
        self.0.push(Limb { from, at, ang, spr: Arc::new(piece.0), root: piece.1, start: time.0, end: time.1, hz, bud, job });
        self.0.len() - 1
    }
    fn top(&self, i: usize) -> V2 {
        v2(self.0[i].root.x, 1.0)
    }
    /// The rim of a limb at a height, 0 at the bottom.
    fn side(&self, i: usize, h: f32, right: bool) -> V2 {
        let l = &self.0[i];
        let y = (l.root.y - (l.root.y - 1.0) * h).floor();
        let row = |x: i32| l.spr.get(x, y as i32) != 0;
        let mut xs = (0..l.spr.w).filter(|&x| row(x));
        let x = if right { xs.next_back() } else { xs.next() };
        v2(x.map_or(l.root.x, |x| x as f32 + 0.5), y)
    }
}

fn vine(r: &mut Rng, who: usize) -> Vec<Limb> {
    let mut p = Plan(Vec::new());
    let mut last = 0;
    let head = doll(who).0.sprites[HEAD].clone();
    let n = 4;
    for i in 0..n {
        let t = i as f32 * 0.16;
        let bend = r.range(2.0, 4.5) * if i % 2 == 0 { 1.0 } else { -1.0 };
        let at = if i == 0 { V2::ZERO } else { p.top(last) };
        last = p.add(last, at, if i == 0 { 0.0 } else { r.range(-0.12, 0.12) }, art::green_stalk(19, 4.6 - i as f32 * 0.5, 4.0 - i as f32 * 0.5, bend), (t, t + 0.3), if i == 0 { 0.0 } else { 7.0 }, Job::Grow);
        let right = i % 2 == 0;
        let ang = r.range(-0.5, -0.1);
        let q = p.side(last, 0.6, right);
        p.add(last, q, if right { ang } else { PI - ang }, art::leaf(r.range(13.0, 18.0) as i32, 8, &art::LEAF), (t + 0.12, t + 0.42), 5.0, Job::Grow);
    }
    let root = v2(head.w as f32 * 0.5, head.h as f32 - 1.5);
    let at = p.top(last);
    p.add(last, at, 0.0, (head, root), (0.5, 0.97), 6.0, Job::Folk(who));
    p.0
}

fn sunflower(r: &mut Rng, _: usize) -> Vec<Limb> {
    let mut p = Plan(Vec::new());
    let mut last = 0;
    let n = 4 + r.below(2);
    for i in 0..n {
        let t = i as f32 * 0.13;
        let at = if i == 0 { V2::ZERO } else { p.top(last) };
        let bend = r.range(-2.0, 2.0);
        last = p.add(last, at, r.range(-0.05, 0.05), art::green_stalk(27, 5.4 - i as f32 * 0.4, 5.0 - i as f32 * 0.4, bend), (t, t + 0.3), if i == 0 { 0.0 } else { 9.0 }, Job::Grow);
        if i > 0 {
            let right = i % 2 == 0;
            let ang = r.range(-0.45, 0.05);
            let q = p.side(last, 0.35, right);
            p.add(last, q, if right { ang } else { PI - ang }, art::leaf(r.range(17.0, 24.0) as i32, 11, &art::LEAF), (t + 0.14, t + 0.5), 4.0, Job::Grow);
        }
    }
    let at = p.top(last);
    p.add(last, at, r.range(-0.2, 0.2), art::sunflower(), (0.55, 1.0), 6.0, Job::Grow);
    p.0
}

fn beanstalk(r: &mut Rng, _: usize) -> Vec<Limb> {
    let mut p = Plan(Vec::new());
    let mut last = 0;
    let n = 13 + r.below(4);
    let mut lean = 0.0f32;
    for i in 0..n {
        let k = i as f32 / n as f32;
        let t = k * 0.84;
        let at = if i == 0 { V2::ZERO } else { p.top(last) };
        // It wanders about, but always heads up again.
        let turn = if i == 0 { 0.0 } else { (r.range(-0.3, 0.3) - lean * 0.6).clamp(-0.4, 0.4) };
        lean += turn;
        let bend = r.range(1.0, 3.5) * if i % 2 == 0 { 1.0 } else { -1.0 };
        last = p.add(last, at, turn, art::green_stalk(32, 12.0 - k * 7.0, 11.5 - k * 7.0, bend), (t, t + 0.15), if i == 0 { 0.0 } else { 16.0 }, Job::Grow);
        let right = r.chance(0.5);
        let ang = r.range(-0.6, 0.1);
        let q = p.side(last, r.range(0.3, 0.8), right);
        p.add(last, q, if right { ang } else { PI - ang }, art::leaf(r.range(16.0, 30.0) as i32, r.range(9.0, 14.0) as i32, &art::LEAF), (t + 0.05, t + 0.18), 4.0, Job::Grow);
    }
    p.0
}

fn oak(r: &mut Rng, _: usize) -> Vec<Limb> {
    let mut p = Plan(Vec::new());
    let seed = r.u32() >> 8;
    let long = r.range(84.0, 104.0) as i32;
    let trunk = p.add(0, V2::ZERO, 0.0, art::trunk(long, 24.0, 15.0, seed), (0.0, 0.8), 0.0, Job::Grow);
    for (right, h, a, size) in [(false, 0.8, -0.85, 0), (true, 0.88, 0.8, 1)] {
        let mut at = p.side(trunk, h, right);
        at.x += if right { -4.0 } else { 4.0 };
        let b = p.add(trunk, at, a + r.range(-0.1, 0.1), art::branch(40, 10.0, 6.0, if right { -3.0 } else { 3.0 }), (0.3, 0.8), 0.0, Job::Grow);
        let q = p.top(b) + v2(0.0, 5.0);
        p.add(b, q, -a * 0.9, art::oak_crown(68 + size * 6, 48, seed + 11 + size as u32), (0.45, 1.0), 0.0, Job::Grow);
    }
    let at = p.top(trunk) + v2(0.0, 8.0);
    p.add(trunk, at, 0.0, art::oak_crown(92, 66, seed + 5), (0.35, 1.0), 0.0, Job::Grow);
    p.0
}

fn cactus(r: &mut Rng, _: usize) -> Vec<Limb> {
    let mut p = Plan(Vec::new());
    let body = p.add(0, V2::ZERO, 0.0, art::cactus(20, r.range(64.0, 84.0) as i32, true), (0.0, 0.8), 0.0, Job::Grow);
    for (right, h) in [(true, r.range(0.36, 0.5)), (false, r.range(0.5, 0.64))] {
        let (s, root) = art::cactus_arm();
        let piece = if right { (s, root) } else { (s.mirrored(), v2(s.w as f32 - root.x, root.y)) };
        let mut at = p.side(body, h, right);
        at.x += if right { -2.5 } else { 2.5 };
        p.add(body, at, 0.0, piece, (0.35, 1.0), 0.0, Job::Grow);
    }
    p.0
}

fn snapper(r: &mut Rng, _: usize) -> Vec<Limb> {
    let mut p = Plan(Vec::new());
    let mut last = 0;
    for i in 0..5 {
        let t = i as f32 * 0.12;
        let at = if i == 0 { V2::ZERO } else { p.top(last) };
        let bend = r.range(-1.5, 1.5);
        last = p.add(last, at, 0.0, art::green_stalk(18, 8.0 - i as f32 * 0.7, 7.6 - i as f32 * 0.7, bend), (t, t + 0.3), if i == 0 { 0.0 } else { 1.5 }, Job::Grow);
        if i < 2 {
            for right in [true, false] {
                let ang = r.range(-0.35, 0.1);
                let q = p.side(last, 0.3, right);
                p.add(last, q, if right { ang } else { PI - ang }, art::leaf(20, 10, &art::LEAF), (t + 0.2, t + 0.5), 5.0, Job::Grow);
            }
        }
    }
    let at = p.top(last);
    p.add(last, at, 0.0, art::snapper(false), (0.45, 1.0), 1.8, Job::Bite);
    p.0
}

fn boombush(r: &mut Rng, _: usize) -> Vec<Limb> {
    let mut p = Plan(Vec::new());
    let b = p.add(0, V2::ZERO, 0.0, art::bush(), (0.0, 0.8), 0.0, Job::Grow);
    let cone = picture(find("pinecone").unwrap_or(0));
    for (x, y) in [(8.0, 8.0), (24.0, 4.0), (38.0, 9.0)] {
        let piece = ((**cone).clone(), v2(cone.w as f32 * 0.5, cone.h as f32 - 2.0));
        p.add(b, v2(x + r.range(-1.0, 1.0), y), (x - 23.0) * 0.022, piece, (0.6, 1.0), 0.0, Job::Bear("pinecone"));
    }
    p.0
}

fn glowcaps(r: &mut Rng, _: usize) -> Vec<Limb> {
    let mut p = Plan(Vec::new());
    let big = p.add(0, V2::ZERO, r.range(-0.06, 0.06), art::glowcap(r.range(36.0, 46.0) as i32, 30), (0.0, 0.8), 0.0, Job::Grow);
    for (right, wide) in [(true, 18), (false, 14)] {
        let mut at = p.side(big, 0.12, right);
        at.x += if right { -1.0 } else { 1.0 };
        let a = r.range(0.3, 0.55);
        p.add(big, at, if right { a } else { -a }, art::glowcap(r.range(20.0, 27.0) as i32, wide), (0.3, 1.0), 0.0, Job::Grow);
    }
    p.0
}

/// The picture for the hidden item behind a plant's limbs.
pub fn portrait(key: &str) -> Option<Sprite> {
    Some(match key {
        "plant_vine" => art::leaf(20, 10, &art::LEAF).0,
        "plant_sunflower" => art::sunflower().0,
        "plant_bean" => art::green_stalk(32, 12.0, 11.0, 2.0).0,
        "plant_oak" => art::trunk(90, 24.0, 15.0, 3).0,
        "plant_cactus" => art::cactus(20, 64, true).0,
        "plant_snapper" => art::snapper(true).0,
        "plant_boom" => art::bush().0,
        "plant_glow" => art::glowcap(40, 30).0,
        _ => return None,
    })
}

// ---- plants in the world ----------------------------------------------------------------

/// How a limb of a living plant is doing.
#[derive(Clone, Copy, Debug, Default)]
pub struct Slot {
    pub who: Option<Ref>,
    /// Which of its sizes it has now.
    pub step: u8,
    /// Seconds since it was finished, or since it was picked.
    pub t: f32,
    /// Hurt limbs stay the size they are.
    pub stunted: bool,
    /// Cut off, burnt away or torn out.
    pub off: bool,
    /// Pixels it should have.
    pub count: u32,
    /// The ripe fruit hanging in its place.
    pub fruit: Option<Ref>,
    /// Snappers: has its mouth open, looks to the left.
    pub open: bool,
    pub left: bool,
}

#[derive(Clone)]
pub struct Plant {
    pub kind: u8,
    /// Decides what exactly it will look like.
    pub seed: u32,
    /// 0 = just sprouted, 1 = grown.
    pub g: f32,
    pub water: f32,
    /// It drank something it shouldn't have.
    pub odd: bool,
    /// Grows the other way round.
    pub flip: bool,
    pub slots: Vec<Slot>,
    /// The seed it came from, so that planting it can be undone.
    pub sown: Option<Ref>,
    plan: Arc<Vec<Limb>>,
}

impl Plant {
    pub fn new(kind: u8, seed: u32) -> Plant {
        let plan = (KINDS[kind as usize].plan)(&mut Rng::new(seed as u64 + 1), kind as usize);
        Plant { kind, seed, g: 0.0, water: 0.0, odd: false, flip: false, slots: vec![Slot::default(); plan.len()], sown: None, plan: Arc::new(plan) }
    }

    /// Grow the other way round from now on.
    pub fn turn(&mut self) {
        self.flip = !self.flip;
        let plan = Arc::make_mut(&mut self.plan);
        let wide: Vec<f32> = plan.iter().map(|l| l.spr.w as f32).collect();
        for l in plan.iter_mut() {
            l.at.x = wide[l.from] - l.at.x;
            l.root.x = l.spr.w as f32 - l.root.x;
            l.ang = -l.ang;
            l.spr = Arc::new(l.spr.mirrored());
        }
        for s in &mut self.slots {
            s.left = !s.left;
        }
    }

    /// Where a limb grows from, in the picture it has now.
    fn neck(&self, i: usize) -> V2 {
        let l = &self.plan[i];
        if self.slots[i].left == self.flip { l.root } else { v2(l.spr.w as f32 - l.root.x, l.root.y) }
    }

    /// A limb of this size, and the point it grows from.
    fn limb(&self, i: usize, step: u8) -> (Sprite, V2) {
        let (l, s) = (&self.plan[i], &self.slots[i]);
        let k = size_at(l, step);
        if l.job == Job::Bite {
            let (head, root) = art::snapper(s.open);
            let (head, root) = if s.left { (head.mirrored(), v2(head.w as f32 - root.x, root.y)) } else { (head, root) };
            return (shrink(&head, root, k, self.odd), root);
        }
        (shrink(&l.spr, l.root, k, self.odd), l.root)
    }
}

/// Sizes a limb goes through.
fn steps(l: &Limb) -> u8 {
    (l.spr.w.max(l.spr.h) / 4).clamp(5, 18) as u8
}

fn size_at(l: &Limb, step: u8) -> f32 {
    let t = step as f32 / steps(l) as f32;
    lerp(l.bud, 1.0, t * (1.5 - 0.5 * t))
}

/// A smaller version of a picture on the same canvas, shrunk towards a point.
fn shrink(s: &Sprite, root: V2, k: f32, odd: bool) -> Sprite {
    let mut o = Sprite::new(s.w, s.h);
    for y in 0..s.h {
        for x in 0..s.w {
            let q = root + (v2(x as f32 + 0.5, y as f32 + 0.5) - root) * (1.0 / k);
            let (u, v) = (q.x.floor() as i32, q.y.floor() as i32);
            if s.inside(u, v) {
                let i = (v * s.w + u) as usize;
                if s.mat[i] != 0 {
                    let c = if odd { strange(s.col[i]) } else { s.col[i] };
                    o.col[(y * s.w + x) as usize] = c;
                    o.mat[(y * s.w + x) as usize] = s.mat[i];
                }
            }
        }
    }
    // Thin bits can come apart when they shrink.
    let (lab, sizes) = solid::pieces(&o);
    if sizes.len() > 1 {
        let keep = (0..sizes.len()).max_by_key(|&i| sizes[i]).unwrap_or(0) as u16 + 1;
        for (i, &l) in lab.iter().enumerate() {
            if l != 0 && l != keep {
                o.col[i] = 0;
                o.mat[i] = 0;
            }
        }
    }
    o
}

/// What toxic waste does to a colour.
fn strange(c: u32) -> u32 {
    let (r, g, b) = (c >> 16 & 255, c >> 8 & 255, c & 255);
    let (x, y, z) = ((g * 3 + r) / 4, (b + r) / 3, (g * 3 + b) / 4 + 20);
    c & 0xff00_0000 | x.min(255) << 16 | y.min(255) << 8 | z.min(255)
}

impl Game {
    /// Everything about plants, once a tick.
    pub(super) fn run_plants(&mut self) {
        if self.tick.is_multiple_of(10) {
            self.sprout();
        }
        if self.plants.is_empty() {
            return;
        }
        let mut plants = std::mem::take(&mut self.plants);
        let mut n = 0;
        plants.retain_mut(|p| {
            n += 1;
            if (self.tick + n).is_multiple_of(EVERY) && !self.tend(p) {
                return false;
            }
            if p.kind == SNAPPER {
                self.snap(p);
            }
            true
        });
        if self.tick.is_multiple_of(6) {
            self.prick(&plants);
        }
        plants.append(&mut self.plants);
        self.plants = plants;
    }

    /// Seeds that have come to rest on something put down roots.
    fn sprout(&mut self) {
        let mut ready = Vec::new();
        for (i, o) in self.objs.iter_mut().enumerate() {
            let Kind::Item(it) = o.kind else { continue };
            let Act::Seed(k) = items()[it as usize].act else { continue };
            let b = &self.phys.bodies[i];
            if b.pinned || b.ghost || o.fire > 0.0 || b.vel.len2() > 150.0 || b.group != 0 {
                o.t = 0.0;
                continue;
            }
            o.t += 10.0 * DT;
            if o.t > 0.8 {
                ready.push((i as Id, k));
            }
        }
        for (id, k) in ready {
            let p = self.phys.bodies[id as usize].pos;
            let Some(h) = self.phys.raycast(p, p + v2(0.0, 13.0), |b| b != id) else { continue };
            let on = h.body;
            if self.grab.as_ref().is_some_and(|g| g.body == id) {
                continue;
            }
            let base = if self.objs[on as usize].real() { on } else { NONE };
            let sown = self.handle(id);
            self.kill(id);
            let at = p + v2(0.0, 13.0 * h.t);
            let seed = self.rng.u32() >> 4;
            self.plant(k, at, base, seed);
            if let Some(p) = self.plants.last_mut() {
                p.sown = Some(sown);
            }
        }
    }

    /// Put a young plant on something. `base` is [`NONE`] for the ground.
    pub fn plant(&mut self, kind: u8, at: V2, base: Id, seed: u32) {
        let mut p = Plant::new(kind, seed);
        let set = self.fresh();
        let group = self.fresh();
        if let Some(id) = self.bud(&mut p, 0, base, at, 0.0, (set, group)) {
            for _ in 0..7 {
                let v = v2(self.rng.sf() * 40.0, -self.rng.range(10.0, 50.0));
                self.bit(BitK::Dust, at, v, 0x8a6a4a, 1.0, 0.7);
            }
            self.noise(Sfx::Squeak, at, 0.25, 0.7);
            self.phys.wake(id);
            self.plants.push(p);
        }
    }

    /// The first, smallest version of a limb.
    fn bud(&mut self, p: &mut Plant, i: usize, on: Id, at: V2, ang: f32, (set, group): (u32, u32)) -> Option<Id> {
        let plan = p.plan.clone();
        let l = &plan[i];
        p.slots[i] = Slot { left: p.flip, ..Slot::default() };
        let (spr, root) = p.limb(i, 0);
        let mid = v2(spr.w as f32, spr.h as f32) * 0.5;
        let ang = ang + l.ang;
        let id = self.make(Kind::Item(find(KINDS[p.kind as usize].key)?), Arc::new(spr), false, at - Rot::new(ang).mul(root - mid), ang)?;
        let mut j = self.phys.pin_at(on, id, at);
        j.tag = TAG_STEM;
        if l.hz > 0.0 {
            j.spring = Some(Spring { hz: l.hz, zeta: 0.7, target: 0.0, max: f32::INFINITY });
            j.limit = Some((-1.5, 1.5));
        } else {
            j.lock = true;
        }
        j.break_force = if i == 0 { KINDS[p.kind as usize].hold } else { KINDS[p.kind as usize].hold * 0.6 };
        if j.lock {
            j.break_torque = j.break_force * 70.0;
        }
        self.phys.add_joint(j);
        let o = &mut self.objs[id as usize];
        o.set = set;
        o.sap = 0x9ad26a;
        let b = &mut self.phys.bodies[id as usize];
        b.group = group;
        // Rooted plants carry themselves. Cut ones fall like everything else.
        b.grav = 0.0;
        b.rooted = on == NONE;
        b.lin_damp = 0.4;
        b.ang_damp = 0.8;
        p.slots[i].count = self.objs[id as usize].count;
        p.slots[i].who = Some(self.handle(id));
        Some(id)
    }

    /// This limb doesn't belong to a living plant any longer, and falls like everything else.
    pub(super) fn wither(&mut self, id: Id) {
        self.phys.bodies[id as usize].rooted = false;
        if self.objs[id as usize].weightless {
            return;
        }
        let b = &mut self.phys.bodies[id as usize];
        b.grav = 1.0;
        (b.lin_damp, b.ang_damp) = (BodyDef::LIN_DAMP, BodyDef::ANG_DAMP);
        self.phys.wake(id);
    }

    /// Where the plant of this limb comes out of the ground.
    pub(super) fn root_of(&self, id: Id) -> Option<V2> {
        let p = self.plant_at(id)?;
        let foot = p.slots[0].who.and_then(|r| self.get(r))?;
        Some(self.from_px(foot, p.plan[0].root))
    }

    /// The joint that holds a limb.
    fn stem_of(&self, id: Id) -> Option<u32> {
        self.phys.bodies[id as usize].joints.iter().copied().find(|&j| self.phys.joints[j as usize].tag == TAG_STEM && self.phys.joints[j as usize].b == id)
    }

    /// Look after one plant. Returns whether there is still something to look after.
    fn tend(&mut self, p: &mut Plant) -> bool {
        let plan = p.plan.clone();
        let dt = EVERY as f32 * DT;
        // What has come off?
        for i in 0..plan.len() {
            if p.slots[i].off || p.slots[i].who.is_none() {
                continue;
            }
            let here = p.slots[i].who.and_then(|r| self.get(r));
            let on = p.slots[plan[i].from].who.and_then(|r| self.get(r));
            // Cutting a limb in two can leave this one hanging on the part that fell off.
            let held = here.and_then(|id| self.stem_of(id)).is_some_and(|j| i == 0 || Some(self.phys.joints[j as usize].a) == on);
            if held && (i == 0 || !p.slots[plan[i].from].off) {
                let o = &self.objs[here.unwrap_or(0) as usize];
                p.slots[i].stunted |= o.count != p.slots[i].count || o.fire > 0.15 || o.frost > 0.6;
                continue;
            }
            if matches!(plan[i].job, Job::Bear(_)) {
                p.slots[i] = Slot::default();
            } else {
                p.slots[i].off = true;
            }
            if let Some(id) = here {
                self.wither(id);
            }
        }
        if p.slots[0].off {
            // Uprooted. The rest notices, too.
            for s in &p.slots {
                if let Some(id) = s.who.and_then(|r| self.get(r)) {
                    self.wither(id);
                }
            }
            return false;
        }
        let Some(foot) = p.slots[0].who.and_then(|r| self.get(r)) else { return false };
        let root = self.from_px(foot, plan[0].root);

        // Drink whatever wets its feet.
        let busy = p.g < 1.0 || plan.iter().zip(&p.slots).any(|(l, s)| matches!(l.job, Job::Bear(_)) && !s.off && s.fruit.is_none());
        if busy && p.water < 0.9 && !self.fluid.is_empty() {
            let mut sip = None;
            self.fluid.near(root - v2(0.0, 3.0), 18.0, |i, b| {
                if liquid::liquids()[b.k as usize].good_for_plants() {
                    sip = Some(i);
                }
            });
            if let Some(i) = sip {
                p.odd |= liquid::liquids()[self.fluid.beads[i].k as usize].brew == Brew::Toxic;
                p.water = (p.water + 0.14).min(1.0);
                self.fluid.remove(i);
            }
        }
        p.water = p.water.max(self.objs[foot as usize].wet * 0.5);
        let zest = if p.water > 0.0 { 3.4 } else { 1.0 };
        p.water = (p.water - dt * 0.12).max(0.0);
        let hurry = zest * if p.odd { 1.4 } else { 1.0 };
        if p.g < 1.0 && self.objs[foot as usize].fire < 0.2 && self.objs[foot as usize].frost < 0.5 {
            p.g = (p.g + dt / KINDS[p.kind as usize].time * hurry).min(1.0);
        }

        // Grow.
        let (set, group) = (self.objs[foot as usize].set, self.phys.bodies[foot as usize].group);
        for i in 0..plan.len() {
            let l = &plan[i];
            let last = steps(l);
            let bears = matches!(l.job, Job::Bear(_));
            if let Some(f) = p.slots[i].fruit {
                // Ripe, and maybe gone by now.
                let there = self.get(f).is_some_and(|id| self.links.iter().any(|x| x.tie == Tie::Bond && x.b == id));
                p.slots[i] = Slot { fruit: there.then_some(f), ..Slot::default() };
                continue;
            }
            if p.slots[i].off {
                continue;
            }
            let along = if bears && p.g >= 1.0 {
                p.slots[i].t / 12.0
            } else {
                (p.g - l.start) / (l.end - l.start)
            };
            if along <= 0.0 && !bears {
                continue;
            }
            let from = l.from;
            if i > 0 && (p.slots[from].off || p.slots[from].who.is_none()) {
                continue;
            }
            let want = (along * last as f32).clamp(0.0, last as f32) as u8;
            match p.slots[i].who.and_then(|r| self.get(r)) {
                None => {
                    if bears && p.g < l.start {
                        continue;
                    }
                    let Some(on) = p.slots[from].who.and_then(|r| self.get(r)) else { continue };
                    let base = &plan[from];
                    let at = base.root + (l.at - base.root) * size_at(base, p.slots[from].step);
                    let (at, ang) = (self.from_px(on, at), self.phys.bodies[on as usize].ang);
                    self.bud(p, i, on, at, ang, (set, group));
                }
                Some(id) => {
                    if bears {
                        p.slots[i].t += dt * hurry;
                    }
                    if want > p.slots[i].step && !p.slots[i].stunted {
                        let step = p.slots[i].step + 1;
                        self.stretch(p, i, id, step);
                    }
                    if p.slots[i].step == last && !p.slots[i].stunted {
                        match l.job {
                            Job::Bear(what) => self.ripen(p, i, id, what),
                            Job::Folk(who) if p.g >= 1.0 => {
                                self.hatch(p, who, root);
                                return false;
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
        true
    }

    /// One size up.
    fn stretch(&mut self, p: &mut Plant, i: usize, id: Id, step: u8) {
        let plan = p.plan.clone();
        let l = &plan[i];
        let (was, now) = (size_at(l, p.slots[i].step), size_at(l, step));
        let (spr, _) = p.limb(i, step);
        let count = spr.count() as u32;
        let o = &mut self.objs[id as usize];
        o.spr = Arc::new(spr);
        o.full = count;
        self.touch_up(id);
        p.slots[i].step = step;
        p.slots[i].count = count;
        // Whatever grows on it moves along.
        for k in 0..plan.len() {
            if k == 0 || plan[k].from != i || p.slots[k].off {
                continue;
            }
            let Some(kid) = p.slots[k].who.or(p.slots[k].fruit).and_then(|r| self.get(r)) else { continue };
            if let Some(j) = self.stem_of(kid) {
                self.phys.joints[j as usize].la += (plan[k].at - l.root) * (now - was);
            }
        }
    }

    /// A fruit is done: it becomes the real thing, and hangs on until somebody picks it.
    fn ripen(&mut self, p: &mut Plant, i: usize, id: Id, what: &str) {
        let Some(it) = find(what) else { return };
        let Some(on) = p.slots[p.plan[i].from].who.and_then(|r| self.get(r)) else { return };
        let (at, ang) = (self.phys.bodies[id as usize].pos, self.phys.bodies[id as usize].ang);
        let hook = self.from_px(id, p.plan[i].root);
        self.kill(id);
        let Some(&new) = self.spawn(it, at, false).first() else { return };
        self.phys.place(new, at, ang);
        self.phys.bodies[new as usize].group = self.phys.bodies[on as usize].group;
        self.tie(Tie::Bond, on, new, hook, hook, true);
        p.slots[i] = Slot { fruit: Some(self.handle(new)), ..Slot::default() };
    }

    /// The vine has done its work, and somebody new stands in its place.
    fn hatch(&mut self, p: &Plant, who: usize, root: V2) {
        for s in &p.slots {
            if let Some(id) = s.who.and_then(|r| self.get(r)) {
                self.dust(id);
            }
        }
        let h = picture(who as u16).h as f32;
        let flip = self.rng.chance(0.5);
        let ids = self.spawn(who as u16, root - v2(0.0, h * 0.5 - 4.0), flip);
        if let Some((f, _)) = ids.first().and_then(|&i| self.limb(i)) {
            self.folks[f].order = Order::Idle;
            if p.odd {
                self.folks[f].zest = 20.0;
            }
        }
        for _ in 0..16 {
            let q = root - v2(self.rng.sf() * 12.0, self.rng.f() * h);
            let v = self.rng.in_disc() * 70.0 - v2(0.0, 30.0);
            let c = art::LEAF[1 + self.rng.below(4)];
            self.bit(BitK::Dust, q, v, c, 2.0, 1.1);
        }
        self.noise(Sfx::Pop, root, 0.8, 0.8);
        self.noise(Sfx::Sigh, root, 0.4, 1.1);
    }

    /// Hungry plants go for whoever comes too close.
    fn snap(&mut self, p: &mut Plant) {
        let plan = p.plan.clone();
        let Some(i) = plan.iter().position(|l| l.job == Job::Bite) else { return };
        let s = p.slots[i];
        let (Some(id), Some(foot)) = (s.who.and_then(|r| self.get(r)), p.slots[0].who.and_then(|r| self.get(r))) else { return };
        if s.off || p.slots[0].off || s.step + 2 < steps(&plan[i]) || self.objs[id as usize].frost > 0.5 {
            return;
        }
        let k = size_at(&plan[i], s.step);
        let side = if s.left { -1.0 } else { 1.0 };
        let mouth = self.from_px(id, p.neck(i) + v2(22.0 * side, 0.0) * k);
        let root = self.phys.bodies[foot as usize].pos;
        // The closest bit of somebody.
        let mut best = (REACH, NONE, V2::ZERO);
        for f in self.folks.iter().filter(|f| f.here) {
            for &q in &f.part {
                if q == NONE || self.phys.bodies[q as usize].ghost {
                    continue;
                }
                let at = self.phys.bodies[q as usize].pos;
                let d = (at - mouth).len() * if f.lit { 1.0 } else { 1.6 };
                if (at - root).len() < REACH && d < best.0 {
                    best = (d, q, at);
                }
            }
        }
        p.slots[i].t -= DT;
        let b = &self.phys.bodies[id as usize];
        let (vel, mass, ang) = (b.vel, b.mass, b.ang);
        let (_, prey, at) = best;
        let (mut open, mut left) = (false, s.left);
        if prey != NONE {
            let (d, far) = (at - mouth).norm_len();
            let rest = p.slots[i].t > 0.0;
            open = far < 80.0 && p.slots[i].t < 0.25;
            if (at.x - root.x).abs() > 14.0 {
                left = at.x < root.x;
            }
            let push = d * if rest { -500.0 } else { 2600.0 };
            self.phys.force(id, (push - vel * 7.0) * mass, mouth);
            // Face it.
            let want = (d * side).ang();
            let b = &mut self.phys.bodies[id as usize];
            b.torque += (wrap_ang(want - ang) * 260.0 - b.w * 22.0) * b.inertia;
            let skin = far - self.phys.bodies[prey as usize].thin;
            if !rest && skin < 10.0 * k + 3.0 {
                self.chomp(prey, mouth + d * skin.max(0.0), d);
                p.slots[i].t = 0.75;
                open = false;
            }
        } else {
            // Sway, and look around.
            let w = (self.time * 1.3 + p.seed as f32).sin();
            self.phys.force(id, (v2(w * 60.0, -30.0) - vel * 3.0) * mass, mouth);
        }
        if (open, left) != (s.open, s.left) && !s.stunted && self.objs[id as usize].count == s.count {
            // The picture turns around the neck, which stays where it is.
            let was = p.neck(i);
            (p.slots[i].open, p.slots[i].left) = (open, left);
            let (spr, now) = p.limb(i, s.step);
            let shift = self.phys.bodies[id as usize].rot.mul(now - was);
            let b = &mut self.phys.bodies[id as usize];
            b.pos -= shift;
            b.pos0 -= shift;
            if let Some(j) = self.stem_of(id) {
                self.phys.joints[j as usize].lb += now - was;
            }
            let count = spr.count() as u32;
            let o = &mut self.objs[id as usize];
            o.spr = Arc::new(spr);
            o.full = count;
            p.slots[i].count = count;
            self.touch_up(id);
        }
    }

    fn chomp(&mut self, prey: Id, at: V2, d: V2) {
        let q = self.to_px(prey, at + d * 2.0);
        self.carve(prey, q, 4.6, d * -60.0);
        self.hurt(prey, 0.42, at, true);
        let c = self.objs[prey as usize].sap;
        self.spray(BitK::Drop(Brew::Juice), at, d * -40.0, 70.0, 8, c, 1.2);
        self.noise(Sfx::Crunch, at, 0.8, 1.1);
        let m = self.phys.bodies[prey as usize].mass;
        self.phys.impulse(prey, d * (-90.0 * m), at);
    }
    /// Spines hurt.
    fn prick(&mut self, plants: &[Plant]) {
        let mut spiny: Vec<Id> = Vec::new();
        for p in plants.iter().filter(|p| p.kind == CACTUS) {
            spiny.extend(p.slots.iter().filter_map(|s| s.who.and_then(|r| self.get(r))));
        }
        if spiny.is_empty() {
            return;
        }
        let mut jobs = Vec::new();
        for c in &self.phys.contacts {
            for (me, by) in [(c.ba, c.bb), (c.bb, c.ba)] {
                if spiny.contains(&by) && self.objs[me as usize].real() && c.p[0].pn > 0.0 {
                    jobs.push((me, self.phys.bodies[c.ba as usize].pos0 + c.p[0].ra));
                }
            }
        }
        for (id, at) in jobs {
            if matches!(self.objs[id as usize].act(), Act::Balloon | Act::WaterBomb) {
                self.pop(id);
            } else if self.limb(id).is_some() {
                self.hurt(id, 0.03, at, true);
                if self.rng.chance(0.2) {
                    let p = self.to_px(id, at);
                    self.scar(id, p.x as i32, p.y as i32);
                }
            }
        }
    }

    /// What grew out of a seed that isn't there any more.
    pub fn grown_from(&self, seed: Ref) -> Vec<Id> {
        self.plants.iter().filter(|p| p.sown == Some(seed)).flat_map(|p| p.slots.iter().filter_map(|s| s.who.or(s.fruit).and_then(|r| self.get(r)))).collect()
    }

    /// For the card: what kind of plant this belongs to, how grown it is and how wet its feet are.
    pub fn plant_at(&self, id: Id) -> Option<&Plant> {
        self.plants.iter().find(|p| p.slots.iter().any(|s| s.who.and_then(|r| self.get(r)) == Some(id)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::art::folk::SPECIES;

    fn field() -> (Game, V2) {
        let m = maps::map(0).bare();
        let at = v2(m.start.x, m.horizon);
        (Game::new(m), at)
    }

    fn sow(g: &mut Game, k: u8, at: V2) {
        let key = items().iter().position(|i| matches!(i.act, Act::Seed(x) if x == k)).unwrap() as u16;
        g.spawn(key, at - v2(0.0, 8.0), false);
    }

    fn run(g: &mut Game, s: f32) {
        for _ in 0..(s * 60.0) as usize {
            g.step();
        }
    }

    #[test]
    fn everything_grows_up_whole() {
        let mut bad = Vec::new();
        for k in 0..KINDS.len() as u8 {
            let (mut g, at) = field();
            sow(&mut g, k, at);
            let mut last = None;
            for s in 0..60 {
                run(&mut g, 1.0);
                let Some(p) = g.plants.first() else { continue };
                for (i, (x, l)) in p.slots.iter().zip(p.plan.iter()).enumerate() {
                    let bear = matches!(l.job, Job::Bear(_));
                    if x.off || x.stunted || (p.g >= 1.0 && s > 55 && !bear && x.step != steps(l)) {
                        bad.push(format!("{} limb {i} at {s} s: grown {:.2}, step {} of {}, off {}, stunted {}", KINDS[k as usize].key, p.g, x.step, steps(l), x.off, x.stunted));
                    }
                }
                last = Some(p.g);
                if !bad.is_empty() {
                    break;
                }
            }
            if k < 6 {
                let ok = g.folks.iter().any(|f| f.here && f.species == k as usize && f.lit);
                bad.extend((!ok).then(|| format!("no {} came of it", SPECIES[k as usize].name)));
                bad.extend((!g.plants.is_empty()).then(|| "the vine is still there".to_string()));
            } else if last != Some(1.0) {
                bad.push(format!("{} got to {last:?}", KINDS[k as usize].key));
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }

    /// A grown one, without the waiting.
    fn grown(g: &mut Game, k: u8, at: V2) {
        g.plant(k, at, NONE, 11);
        let n = g.plants.len() - 1;
        for _ in 0..30 {
            let p = &mut g.plants[n];
            p.g = (p.g + 0.05).min(1.0);
            run(g, 0.5);
        }
    }

    #[test]
    fn water_makes_them_grow_faster() {
        let time = |k: Option<u16>| {
            let (mut g, at) = field();
            g.plant(6, at, NONE, 3);
            let mut s = 0;
            while g.plants[0].g < 1.0 && s < 60 {
                if let Some(k) = k.filter(|_| s % 3 == 0) {
                    g.pour(k, at - v2(0.0, 10.0), V2::ZERO, 8.0, 20, 0);
                }
                run(&mut g, 1.0);
                s += 1;
            }
            (s, g.plants[0].odd)
        };
        let (dry, _) = time(None);
        let (wet, odd) = time(Some(0));
        assert!((20..30).contains(&dry) && wet * 5 < dry * 2 && !odd, "dry {dry} s, watered {wet} s");
        let (wild, odd) = time(liquid::find_liquid("toxic"));
        assert!(odd && wild <= wet, "toxic waste took {wild} s, water {wet} s");
        // Nothing a plant would want to drink.
        assert!(time(liquid::find_liquid("oil")).0 >= dry - 1);
    }

    #[test]
    fn snappers_bite_and_cacti_prick() {
        let (mut g, at) = field();
        grown(&mut g, SNAPPER, at);
        let ids = g.spawn(1, at + v2(66.0, -36.0), false);
        let (f, _) = g.limb(ids[0]).unwrap();
        let whole: u32 = ids.iter().map(|&i| g.objs[i as usize].count).sum();
        run(&mut g, 4.0);
        let left: u32 = g.folks[f].part.iter().filter(|&&i| i != NONE).map(|&i| g.objs[i as usize].count).sum();
        assert!(left + 20 < whole && g.folks[f].hp.iter().any(|&h| h < 0.8), "bitten from {whole} to {left}");

        let (mut g, at) = field();
        grown(&mut g, CACTUS, at);
        let ids = g.spawn(0, at + v2(-10.0, -130.0), false);
        let (f, _) = g.limb(ids[0]).unwrap();
        let b = g.spawn(find("balloon").unwrap(), at + v2(60.0, -34.0), false)[0];
        let b = g.handle(b);
        for i in 0..240 {
            if let Some(b) = g.get(b).filter(|_| i < 60) {
                g.phys.bodies[b as usize].vel = v2(-60.0, 0.0);
            }
            g.step();
        }
        assert!(g.folks[f].hp.iter().any(|&h| h < 0.97), "sat on a cactus and never noticed");
        assert!(g.get(b).is_none(), "the balloon survived a cactus");
    }

    #[test]
    fn boom_bushes_bear_live_pinecones_again_and_again() {
        let (mut g, at) = field();
        grown(&mut g, 11, at);
        run(&mut g, 14.0);
        let cones = |g: &Game| g.ids().filter(|&i| g.objs[i as usize].key() == "pinecone").collect::<Vec<_>>();
        let ripe = cones(&g);
        assert_eq!(ripe.len(), 3);
        // Take one off.
        let k = g.links.iter().position(|l| l.b == ripe[0]).unwrap();
        g.untie(k);
        g.kill(ripe[0]);
        run(&mut g, 14.0);
        assert_eq!(cones(&g).len(), 3, "nothing grew back");
        assert!(matches!(g.objs[cones(&g)[0] as usize].act(), Act::Bomb(_)));
    }

    #[test]
    fn a_felled_oak_comes_down() {
        let (mut g, at) = field();
        grown(&mut g, 8, at);
        let trunk = g.get(g.plants[0].slots[0].who.unwrap()).unwrap();
        let crown = g.get(g.plants[0].slots[5].who.unwrap()).unwrap();
        let top = g.phys.bodies[crown as usize].pos.y;
        assert!(at.y - top > 90.0, "only {} high", at.y - top);
        run(&mut g, 3.0);
        assert!((g.phys.bodies[crown as usize].pos.y - top).abs() < 2.0, "it sags");
        let q = at - v2(0.0, 20.0);
        let (a, b) = (g.to_px(trunk, q - v2(30.0, 5.0)), g.to_px(trunk, q + v2(30.0, 5.0)));
        g.cut_line(trunk, a, b, 1.4);
        run(&mut g, 0.2);
        let c = g.phys.bodies[crown as usize].pos;
        let m = g.phys.bodies[crown as usize].mass;
        g.phys.impulse(crown, v2(m * 160.0, 0.0), c);
        run(&mut g, 5.0);
        assert!(g.plants.is_empty() && at.y - g.phys.bodies[crown as usize].pos.y < 60.0, "still up at {}", at.y - g.phys.bodies[crown as usize].pos.y);
    }
}