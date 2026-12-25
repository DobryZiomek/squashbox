//! A small 2D rigid-body engine written for this game.
//!
//! * broadphase: two flat grids, one for moving things and one for resting things
//! * narrowphase: separating axes and clipping, on as many threads as help
//! * solver: soft constraints with four sub-steps, eight contacts at a time (AVX2 or SSE2)
//! * sleeping: anything that settles costs nothing until something disturbs it

mod collide;
pub mod fluid;
mod grid;
mod joint;
mod press;
mod shape;
mod solver;
mod wide;

pub use collide::{collide, Manifold};
pub use grid::{Entry, Grid};
pub use joint::{JKind, Joint, Spring};
pub use press::Press;
pub use shape::{MassProps, Poly};
pub use solver::{simd_name, SUBSTEPS};

use crate::jobs;
use crate::math::*;
use solver::Solver;
use std::collections::HashMap;

/// "No such slot."
pub const NONE: u32 = u32::MAX;

/// Contacts are created slightly before shapes touch; fast movers look further ahead.
const SPEC: f32 = 0.7;
const SPEC_FAST: f32 = 24.0;
const SLEEP_SPEED: f32 = 3.0;
const SLEEP_TIME: f32 = 0.5;
const WAKE_SPEED: f32 = 6.0;
const MAX_SPEED: f32 = 150.0 * M;
/// As fast as the solver lets anything turn. A blast can't do better.
const MAX_SPIN: f32 = 188.0;

/// An angular spring towards a world angle. This is what muscles are made of.
#[derive(Clone, Copy, Debug, Default)]
pub struct Drive {
    pub k: f32,
    pub d: f32,
    pub max: f32,
    pub target: f32,
}

#[derive(Clone, Debug)]
pub struct Body {
    /// Centre of mass.
    pub pos: V2,
    pub ang: f32,
    pub rot: Rot,
    pub vel: V2,
    pub w: f32,
    /// Where it was one step ago, for smooth drawing between steps.
    pub pos0: V2,
    pub ang0: f32,
    /// How fast it was moving before the last step, so impacts can be judged.
    pub vel0: V2,
    pub w0: f32,
    pub force: V2,
    pub torque: f32,
    pub mass: f32,
    pub inv_mass: f32,
    pub inertia: f32,
    pub inv_i: f32,
    pub lin_damp: f32,
    pub ang_damp: f32,
    /// Gravity multiplier.
    pub grav: f32,
    pub drive: Drive,
    pub alive: bool,
    pub is_static: bool,
    /// Frozen in place by the player.
    pub pinned: bool,
    pub awake: bool,
    pub no_sleep: bool,
    /// Touches the map but nothing else.
    pub ghost: bool,
    /// Stands in the ground: touches everything but the map.
    pub rooted: bool,
    /// One of the legs of somebody who walks. In a flat world liquids can't get around those, so
    /// they are told to be a bit more lenient.
    pub wading: bool,
    /// Listed among the strays.
    stray: bool,
    /// Bodies sharing a non-zero group never collide with each other.
    pub group: u32,
    pub gen: u32,
    pub joints: Vec<u32>,
    /// Distance from the centre to the furthest corner, and the thinnest half-width.
    pub reach: f32,
    pub thin: f32,
    first_shape: u32,
    sleep_t: f32,
    /// Slot in the solver this step, 0 when immovable.
    si: u32,
}

impl Body {
    #[inline(always)]
    pub fn xf(&self) -> Xf {
        Xf { p: self.pos, q: self.rot }
    }
    /// Velocity of a world point attached to this body.
    #[inline(always)]
    pub fn vel_at(&self, p: V2) -> V2 {
        self.vel + (p - self.pos).perp() * self.w
    }
    /// The same, as it was just before the last step.
    #[inline(always)]
    pub fn vel0_at(&self, p: V2) -> V2 {
        self.vel0 + (p - self.pos0).perp() * self.w0
    }
    /// Can it be pushed around?
    #[inline(always)]
    pub fn movable(&self) -> bool {
        self.alive && !self.is_static && !self.pinned
    }
}

#[derive(Clone, Debug)]
pub struct Shape {
    pub poly: Poly,
    pub body: u32,
    pub aabb: Aabb,
    pub fric: f32,
    pub rest: f32,
    /// Surface speed, for conveyor belts.
    pub belt: f32,
    pub alive: bool,
    next: u32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ContactPoint {
    pub ra: V2,
    pub rb: V2,
    pub sep: f32,
    pub pn: f32,
    pub pt: f32,
    /// Total push over the whole step, and approach speed at its start (negative = closing).
    pub tot: f32,
    pub vn0: f32,
    id: u16,
}

#[derive(Clone, Copy, Debug)]
pub struct Contact {
    key: u64,
    pub sa: u32,
    pub sb: u32,
    pub ba: u32,
    pub bb: u32,
    /// From `ba` to `bb`.
    pub n: V2,
    pub count: usize,
    pub p: [ContactPoint; 2],
    fric: f32,
    rest: f32,
    belt: f32,
}

/// Something was struck or squeezed.
#[derive(Clone, Copy, Debug)]
pub struct Hit {
    pub a: u32,
    pub b: u32,
    pub p: V2,
    pub n: V2,
    /// Impulse delivered this step.
    pub j: f32,
    /// Closing speed just before contact.
    pub v: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct RayHit {
    pub body: u32,
    pub shape: u32,
    pub t: f32,
    pub n: V2,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Stats {
    pub bodies: usize,
    pub awake: usize,
    pub contacts: usize,
    pub broad_us: f32,
    pub narrow_us: f32,
    pub solve_us: f32,
    pub total_us: f32,
}

pub struct BodyDef<'a> {
    pub pos: V2,
    pub ang: f32,
    pub vel: V2,
    pub w: f32,
    pub mass: f32,
    pub inertia: f32,
    pub polys: &'a [Poly],
    pub fric: f32,
    pub rest: f32,
    pub is_static: bool,
    pub group: u32,
}

impl Default for BodyDef<'_> {
    fn default() -> Self {
        BodyDef {
            pos: V2::ZERO,
            ang: 0.0,
            vel: V2::ZERO,
            w: 0.0,
            mass: 1.0,
            inertia: 1.0,
            polys: &[],
            fric: 0.6,
            rest: 0.0,
            is_static: false,
            group: 0,
        }
    }
}

/// Open-addressing map from a pair of shapes to last step's contact.
#[derive(Default)]
struct PairMap {
    keys: Vec<u64>,
    vals: Vec<u32>,
    shift: u32,
}

impl PairMap {
    fn fill(&mut self, contacts: &[Contact]) {
        let cap = (contacts.len() * 2).next_power_of_two().max(64);
        if self.keys.len() != cap {
            self.keys = vec![0; cap];
            self.vals = vec![0; cap];
        } else {
            self.keys.fill(0);
        }
        self.shift = 64 - cap.trailing_zeros();
        for (i, c) in contacts.iter().enumerate() {
            let mut h = self.slot(c.key);
            while self.keys[h] != 0 {
                h = (h + 1) & (cap - 1);
            }
            self.keys[h] = c.key;
            self.vals[h] = i as u32;
        }
    }
    #[inline(always)]
    fn slot(&self, key: u64) -> usize {
        (key.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> self.shift) as usize
    }
    #[inline(always)]
    fn get(&self, key: u64) -> Option<usize> {
        if self.keys.is_empty() {
            return None;
        }
        let mut h = self.slot(key);
        loop {
            let k = self.keys[h];
            if k == key {
                return Some(self.vals[h] as usize);
            }
            if k == 0 {
                return None;
            }
            h = (h + 1) & (self.keys.len() - 1);
        }
    }
}

pub struct World {
    pub bodies: Vec<Body>,
    pub shapes: Vec<Shape>,
    pub joints: Vec<Joint>,
    free_b: Vec<u32>,
    free_s: Vec<u32>,
    free_j: Vec<u32>,
    pub gravity: V2,
    pub contacts: Vec<Contact>,
    old: Vec<Contact>,
    map: PairMap,
    /// Contact impulses of sleeping piles, so they wake up already balanced.
    dormant: HashMap<u64, [(u16, f32, f32); 2]>,
    rest: Grid,
    live: Grid,
    rest_dirty: bool,
    /// Bodies added or moved by hand since the grids were built.
    strays: Vec<u32>,
    pub awake: Vec<u32>,
    first_awake: usize,
    entries: Vec<Entry>,
    solver: Solver,
    /// What liquids do to bodies in the next step.
    pub press: Vec<Press>,
    parent: Vec<u32>,
    pub hits: Vec<Hit>,
    /// Joints that snapped during the last step (already removed).
    pub broken: Vec<Joint>,
    pub stats: Stats,
    gen: u32,
}

impl BodyDef<'_> {
    /// How much bodies slow down by themselves.
    pub const LIN_DAMP: f32 = 0.02;
    pub const ANG_DAMP: f32 = 0.08;
}

impl World {
    pub fn new(bounds: Aabb) -> World {
        World {
            bodies: Vec::new(),
            shapes: Vec::new(),
            joints: Vec::new(),
            free_b: Vec::new(),
            free_s: Vec::new(),
            free_j: Vec::new(),
            gravity: v2(0.0, 9.81 * M),
            contacts: Vec::new(),
            old: Vec::new(),
            map: PairMap::default(),
            dormant: HashMap::new(),
            rest: Grid::new(bounds),
            live: Grid::new(bounds),
            rest_dirty: true,
            strays: Vec::new(),
            awake: Vec::new(),
            first_awake: 0,
            entries: Vec::new(),
            solver: Solver::default(),
            press: Vec::new(),
            parent: Vec::new(),
            hits: Vec::new(),
            broken: Vec::new(),
            stats: Stats::default(),
            gen: 1,
        }
    }

    // ---- bodies -------------------------------------------------------------------------

    pub fn add_body(&mut self, d: &BodyDef) -> u32 {
        self.gen += 1;
        let inv = |x: f32| if d.is_static || x <= 0.0 { 0.0 } else { 1.0 / x };
        let b = Body {
            pos: d.pos,
            ang: d.ang,
            rot: Rot::new(d.ang),
            vel: d.vel,
            w: d.w,
            pos0: d.pos,
            ang0: d.ang,
            vel0: d.vel,
            w0: d.w,
            force: V2::ZERO,
            torque: 0.0,
            mass: d.mass,
            inv_mass: inv(d.mass),
            inertia: d.inertia,
            inv_i: inv(d.inertia),
            lin_damp: BodyDef::LIN_DAMP,
            ang_damp: BodyDef::ANG_DAMP,
            grav: 1.0,
            drive: Drive::default(),
            alive: true,
            is_static: d.is_static,
            pinned: false,
            awake: !d.is_static,
            no_sleep: false,
            ghost: false,
            rooted: false,
            wading: false,
            stray: false,
            group: d.group,
            gen: self.gen,
            joints: Vec::new(),
            reach: 0.0,
            thin: 0.0,
            first_shape: NONE,
            sleep_t: 0.0,
            si: 0,
        };
        let id = match self.free_b.pop() {
            Some(i) => {
                self.bodies[i as usize] = b;
                i
            }
            None => {
                self.bodies.push(b);
                self.bodies.len() as u32 - 1
            }
        };
        self.set_shapes(id, d.polys, d.fric, d.rest);
        id
    }

    pub fn remove_body(&mut self, id: u32) {
        if !self.bodies[id as usize].alive {
            return;
        }
        self.wake_touching(id);
        for j in std::mem::take(&mut self.bodies[id as usize].joints) {
            self.remove_joint(j);
        }
        self.free_shapes(id);
        let b = &mut self.bodies[id as usize];
        b.alive = false;
        b.awake = false;
        b.si = 0;
        b.first_shape = NONE;
        self.free_b.push(id);
        self.rest_dirty = true;
        self.contacts.retain(|c| c.ba != id && c.bb != id);
        self.press.retain(|p| p.body != id);
    }

    fn free_shapes(&mut self, id: u32) {
        let mut s = self.bodies[id as usize].first_shape;
        while s != NONE {
            let sh = &mut self.shapes[s as usize];
            sh.alive = false;
            self.free_s.push(s);
            s = sh.next;
        }
    }

    /// Replace a body's collision shapes (coordinates relative to its centre of mass).
    pub fn set_shapes(&mut self, id: u32, polys: &[Poly], fric: f32, rest: f32) {
        self.free_shapes(id);
        let xf = self.bodies[id as usize].xf();
        let mut next = NONE;
        let (mut reach, mut thin) = (0.0f32, f32::MAX);
        for p in polys {
            let sh = Shape { poly: *p, body: id, aabb: p.aabb(xf), fric, rest, belt: 0.0, alive: true, next };
            for v in &p.v[..p.n] {
                reach = reach.max(v.len() + p.radius);
            }
            let s = p.aabb(Xf::default()).size();
            thin = thin.min(s.x.min(s.y) * 0.5);
            next = match self.free_s.pop() {
                Some(i) => {
                    self.shapes[i as usize] = sh;
                    i
                }
                None => {
                    self.shapes.push(sh);
                    self.shapes.len() as u32 - 1
                }
            };
        }
        let b = &mut self.bodies[id as usize];
        b.first_shape = next;
        b.reach = reach;
        b.thin = if thin == f32::MAX { 1.0 } else { thin };
        self.stray(id);
    }

    /// The grids have this body in the wrong place until the next step.
    fn stray(&mut self, id: u32) {
        self.rest_dirty = true;
        let b = &mut self.bodies[id as usize];
        if !b.stray {
            b.stray = true;
            self.strays.push(id);
        }
    }

    pub fn set_mass(&mut self, id: u32, mass: f32, inertia: f32) {
        let b = &mut self.bodies[id as usize];
        b.mass = mass;
        b.inertia = inertia;
        if !b.is_static {
            b.inv_mass = 1.0 / mass.max(1e-4);
            b.inv_i = 1.0 / inertia.max(1e-4);
        }
    }

    pub fn set_belt(&mut self, id: u32, speed: f32) {
        let mut s = self.bodies[id as usize].first_shape;
        while s != NONE {
            let sh = &mut self.shapes[s as usize];
            if sh.belt != speed {
                sh.belt = speed;
            }
            s = sh.next;
        }
    }

    /// Change friction and bounciness.
    pub fn set_surface(&mut self, id: u32, fric: f32, rest: f32) {
        let mut s = self.bodies[id as usize].first_shape;
        while s != NONE {
            let sh = &mut self.shapes[s as usize];
            sh.fric = fric;
            sh.rest = rest;
            s = sh.next;
        }
    }

    pub fn body_shapes(&self, id: u32) -> impl Iterator<Item = &Shape> + '_ {
        let mut s = self.bodies[id as usize].first_shape;
        std::iter::from_fn(move || {
            if s == NONE {
                return None;
            }
            let sh = &self.shapes[s as usize];
            s = sh.next;
            Some(sh)
        })
    }

    /// Exact bounding box right now.
    pub fn body_aabb(&self, id: u32) -> Aabb {
        let b = &self.bodies[id as usize];
        let xf = b.xf();
        let mut it = self.body_shapes(id).map(|s| s.poly.aabb(xf));
        let first = it.next().unwrap_or(Aabb::around(b.pos, 1.0));
        it.fold(first, |a, x| a.union(&x))
    }

    /// Teleport.
    pub fn place(&mut self, id: u32, pos: V2, ang: f32) {
        let b = &mut self.bodies[id as usize];
        b.pos = pos;
        b.ang = ang;
        b.rot = Rot::new(ang);
        b.pos0 = pos;
        b.ang0 = ang;
        self.stray(id);
        self.wake(id);
    }

    /// Let a body pass through everything but the map, or stop it from doing so.
    pub fn set_ghost(&mut self, id: u32, on: bool) {
        self.wake_touching(id);
        self.bodies[id as usize].ghost = on;
        self.wake(id);
    }

    pub fn set_pinned(&mut self, id: u32, on: bool) {
        self.wake_touching(id);
        let b = &mut self.bodies[id as usize];
        if b.is_static {
            return;
        }
        b.pinned = on;
        b.vel = V2::ZERO;
        b.w = 0.0;
        b.si = 0;
        self.rest_dirty = true;
        self.wake(id);
    }

    /// Wake a body and everything jointed to it.
    pub fn wake(&mut self, id: u32) {
        let mut todo = vec![id];
        while let Some(i) = todo.pop() {
            let b = &mut self.bodies[i as usize];
            b.sleep_t = 0.0;
            if b.awake && i != id {
                continue;
            }
            if !b.alive || b.is_static {
                continue;
            }
            if !b.awake {
                b.awake = true;
                self.rest_dirty = true;
            }
            for k in 0..self.bodies[i as usize].joints.len() {
                let j = self.bodies[i as usize].joints[k];
                let o = self.joints[j as usize].other(i);
                if o != NONE && !self.bodies[o as usize].awake {
                    todo.push(o);
                }
            }
        }
    }

    /// Wake whatever might have been leaning on this body.
    pub fn wake_touching(&mut self, id: u32) {
        let area = self.body_aabb(id).grow(3.0);
        for o in self.bodies_in(area) {
            if o != id {
                self.wake(o);
            }
        }
    }

    /// Every body whose box overlaps `area` (as of the last step).
    pub fn bodies_in(&self, area: Aabb) -> Vec<u32> {
        let mut out: Vec<u32> = Vec::new();
        for g in [&self.rest, &self.live] {
            g.query(&area, |e| {
                if self.bodies[e.body as usize].alive {
                    out.push(e.body);
                }
            });
        }
        // While time stands still, things can still be added and moved around.
        out.extend(self.strays.iter().filter(|&&i| self.bodies[i as usize].alive && self.body_aabb(i).hits(&area)));
        out.sort_unstable();
        out.dedup();
        out
    }

    /// The same without ghosts, for everything that pushes, burns or cuts.
    pub fn solid_in(&self, area: Aabb) -> Vec<u32> {
        let mut v = self.bodies_in(area);
        v.retain(|&i| !self.bodies[i as usize].ghost);
        v
    }

    /// Is a point inside something solid?
    pub fn solid_at(&self, p: V2) -> bool {
        self.solid_by(p).is_some()
    }

    /// The body a point is inside of.
    pub fn solid_by(&self, p: V2) -> Option<u32> {
        self.solid_in(Aabb::around(p, 0.5)).into_iter().find(|&i| {
            let q = self.bodies[i as usize].xf().inv(p);
            self.body_shapes(i).any(|s| s.poly.has(q))
        })
    }

    pub fn impulse(&mut self, id: u32, j: V2, at: V2) {
        if !self.bodies[id as usize].movable() {
            return;
        }
        self.wake(id);
        let b = &mut self.bodies[id as usize];
        b.vel = (b.vel + j * b.inv_mass).clamp_len(MAX_SPEED);
        b.w = (b.w + (at - b.pos).cross(j) * b.inv_i).clamp(-MAX_SPIN, MAX_SPIN);
    }

    /// Add a force for the coming step.
    pub fn force(&mut self, id: u32, f: V2, at: V2) {
        if !self.bodies[id as usize].movable() {
            return;
        }
        if !self.bodies[id as usize].awake {
            self.wake(id);
        }
        let b = &mut self.bodies[id as usize];
        b.force += f;
        b.torque += (at - b.pos).cross(f);
    }

    // ---- joints -------------------------------------------------------------------------

    pub fn add_joint(&mut self, mut j: Joint) -> u32 {
        self.gen += 1;
        j.gen = self.gen;
        let (a, b) = (j.a, j.b);
        let id = match self.free_j.pop() {
            Some(i) => {
                self.joints[i as usize] = j;
                i
            }
            None => {
                self.joints.push(j);
                self.joints.len() as u32 - 1
            }
        };
        for s in [a, b] {
            if s != NONE {
                self.bodies[s as usize].joints.push(id);
                self.wake(s);
            }
        }
        id
    }

    /// Pin two bodies together at a world point, remembering their current relative angle.
    pub fn pin_at(&self, a: u32, b: u32, at: V2) -> Joint {
        let mut j = Joint::new(JKind::Pin, a, b);
        j.la = self.to_local(a, at);
        j.lb = self.to_local(b, at);
        j.ref_ang = self.ang_of(b) - self.ang_of(a);
        j
    }

    pub fn to_local(&self, id: u32, p: V2) -> V2 {
        if id == NONE {
            p
        } else {
            self.bodies[id as usize].xf().inv(p)
        }
    }

    pub fn to_world(&self, id: u32, p: V2) -> V2 {
        if id == NONE {
            p
        } else {
            self.bodies[id as usize].xf().at(p)
        }
    }

    pub fn ang_of(&self, id: u32) -> f32 {
        if id == NONE {
            0.0
        } else {
            self.bodies[id as usize].ang
        }
    }

    pub fn remove_joint(&mut self, id: u32) {
        if id as usize >= self.joints.len() || !self.joints[id as usize].alive {
            return;
        }
        let j = &mut self.joints[id as usize];
        j.alive = false;
        let (a, b) = (j.a, j.b);
        for s in [a, b] {
            if s != NONE {
                self.bodies[s as usize].joints.retain(|&x| x != id);
                if self.bodies[s as usize].alive {
                    self.wake(s);
                }
            }
        }
        self.free_j.push(id);
    }

    /// Hang one end of a joint on another body instead.
    pub fn move_joint(&mut self, id: u32, from: u32, to: u32, local: V2) {
        self.bodies[from as usize].joints.retain(|&x| x != id);
        self.bodies[to as usize].joints.push(id);
        let j = &mut self.joints[id as usize];
        if j.a == from {
            j.a = to;
            j.la = local;
        } else {
            j.b = to;
            j.lb = local;
        }
        self.wake(to);
    }

    /// Are these two directly jointed (and told not to collide)?
    #[inline]
    fn jointed(&self, a: u32, b: u32) -> bool {
        let (x, y) = (&self.bodies[a as usize].joints, &self.bodies[b as usize].joints);
        if x.is_empty() || y.is_empty() {
            return false;
        }
        let (list, me, other) = if x.len() <= y.len() { (x, a, b) } else { (y, b, a) };
        list.iter().any(|&j| {
            let j = &self.joints[j as usize];
            !j.collide && j.other(me) == other
        })
    }

    #[inline]
    fn may_collide(&self, a: u32, b: u32) -> bool {
        let (x, y) = (&self.bodies[a as usize], &self.bodies[b as usize]);
        if x.group != 0 && x.group == y.group {
            return false;
        }
        if (x.ghost && !y.is_static) || (y.ghost && !x.is_static) || (x.rooted && y.is_static) || (y.rooted && x.is_static) {
            return false;
        }
        !self.jointed(a, b)
    }

    // ---- stepping -----------------------------------------------------------------------

    pub fn step(&mut self, dt: f32) {
        let t0 = jobs::now_us();
        self.hits.clear();
        self.broken.clear();
        self.begin_step(dt);
        let t1 = jobs::now_us();
        self.find_contacts(dt);
        let t2 = jobs::now_us();
        self.solver.run(&mut self.bodies, &self.awake, &mut self.contacts, &mut self.joints, &mut self.press, self.gravity, dt);
        let t3 = jobs::now_us();
        self.end_step(dt);
        let t4 = jobs::now_us();
        self.stats = Stats {
            bodies: self.bodies.len() - self.free_b.len(),
            awake: self.awake.len(),
            contacts: self.contacts.len(),
            broad_us: (t1 - t0) as f32,
            narrow_us: (t2 - t1) as f32,
            solve_us: (t3 - t2) as f32,
            total_us: (t4 - t0) as f32,
        };
    }

    fn begin_step(&mut self, dt: f32) {
        self.awake.clear();
        for (i, b) in self.bodies.iter_mut().enumerate() {
            b.si = 0;
            if b.alive && !b.is_static {
                b.pos0 = b.pos;
                b.ang0 = b.ang;
                b.vel0 = b.vel;
                b.w0 = b.w;
                if b.awake && !b.pinned {
                    self.awake.push(i as u32);
                    b.si = self.awake.len() as u32;
                }
            }
        }
        self.first_awake = self.awake.len();

        let mut entries = std::mem::take(&mut self.entries);
        if self.rest_dirty {
            self.rest_dirty = false;
            entries.clear();
            for (i, b) in self.bodies.iter().enumerate() {
                if !b.alive || b.si > 0 {
                    continue;
                }
                let xf = b.xf();
                let mut s = b.first_shape;
                while s != NONE {
                    let sh = &mut self.shapes[s as usize];
                    sh.aabb = sh.poly.aabb(xf);
                    entries.push(Entry { b: sh.aabb.grow(SPEC), shape: s, body: i as u32 });
                    s = sh.next;
                }
            }
            self.rest.rebuild(&entries);
        }
        entries.clear();
        for &i in &self.awake {
            let b = &self.bodies[i as usize];
            let xf = b.xf();
            let mv = b.vel * dt;
            let turn = (b.w * dt * b.reach).abs().min(b.reach);
            let mut s = b.first_shape;
            while s != NONE {
                let sh = &mut self.shapes[s as usize];
                let t = sh.poly.aabb(xf);
                sh.aabb = Aabb { lo: t.lo + mv.min(V2::ZERO), hi: t.hi + mv.max(V2::ZERO) }.grow(SPEC + turn * 0.5);
                entries.push(Entry { b: sh.aabb, shape: s, body: i });
                s = sh.next;
            }
        }
        self.live.rebuild(&entries);
        self.entries = entries;
        for id in self.strays.drain(..) {
            self.bodies[id as usize].stray = false;
        }
    }

    fn find_contacts(&mut self, dt: f32) {
        std::mem::swap(&mut self.contacts, &mut self.old);
        self.contacts.clear();
        self.map.fill(&self.old);
        let mut from = 0;
        // Usually one round. More when something hits a sleeping pile and wakes it mid-step.
        while from < self.awake.len() {
            let first = self.contacts.len();
            let count = self.awake.len() - from;
            if count < 192 {
                let mut out = std::mem::take(&mut self.contacts);
                self.contacts_of(from..self.awake.len(), dt, &mut out);
                self.contacts = out;
            } else {
                let this = &*self;
                let chunks = jobs::map_ranges(count, 64, |r| {
                    let mut out = Vec::with_capacity(r.len() * 4);
                    this.contacts_of(r.start + from..r.end + from, dt, &mut out);
                    out
                });
                for c in chunks {
                    self.contacts.extend_from_slice(&c);
                }
            }
            from = self.awake.len();
            for i in first..self.contacts.len() {
                let c = &self.contacts[i];
                for (x, y) in [(c.ba, c.bb), (c.bb, c.ba)] {
                    let (mover, other) = (&self.bodies[x as usize], &self.bodies[y as usize]);
                    if other.awake || !other.movable() || mover.si == 0 {
                        continue;
                    }
                    if mover.vel.len() + mover.w.abs() * mover.reach > WAKE_SPEED {
                        self.wake_now(y);
                        break;
                    }
                }
            }
        }
        if !self.dormant.is_empty() {
            self.revive_dormant();
        }
    }

    /// Wake during a step: the body joins this very step, so impacts aren't lost.
    fn wake_now(&mut self, id: u32) {
        let mut todo = vec![id];
        while let Some(i) = todo.pop() {
            let b = &mut self.bodies[i as usize];
            if b.awake || !b.movable() {
                continue;
            }
            b.awake = true;
            b.sleep_t = 0.0;
            self.awake.push(i);
            b.si = self.awake.len() as u32;
            self.rest_dirty = true;
            for k in 0..self.bodies[i as usize].joints.len() {
                let j = self.bodies[i as usize].joints[k];
                let o = self.joints[j as usize].other(i);
                if o != NONE {
                    todo.push(o);
                }
            }
        }
    }

    fn contacts_of(&self, awake: std::ops::Range<usize>, dt: f32, out: &mut Vec<Contact>) {
        for k in awake {
            self.pairs_of(k, |a, b| out.extend(self.touch(a, b, dt)));
        }
    }

    /// Find every pair of shapes worth testing that involves awake body number `k`.
    fn pairs_of(&self, k: usize, mut found: impl FnMut(u32, u32)) {
        let me = self.awake[k];
        let fresh = k >= self.first_awake;
        let mut s = self.bodies[me as usize].first_shape;
        while s != NONE {
            let bb = self.shapes[s as usize].aabb;
            if !fresh {
                self.live.query(&bb, |e| {
                    if e.shape > s && e.body != me && self.may_collide(me, e.body) {
                        found(s, e.shape);
                    }
                });
            }
            self.rest.query(&bb, |e| {
                if e.body == me {
                    return;
                }
                let o = &self.bodies[e.body as usize];
                // Two bodies woken this step see each other in the resting grid; count it once.
                if fresh && o.si > 0 && (o.si as usize) <= k {
                    return;
                }
                if o.alive && self.may_collide(me, e.body) {
                    found(s.min(e.shape), s.max(e.shape));
                }
            });
            s = self.shapes[s as usize].next;
        }
    }

    fn touch(&self, sa: u32, sb: u32, dt: f32) -> Option<Contact> {
        let (a, b) = (&self.shapes[sa as usize], &self.shapes[sb as usize]);
        let (ba, bb) = (&self.bodies[a.body as usize], &self.bodies[b.body as usize]);
        let closing = (ba.vel - bb.vel).len() * dt;
        let m = collide(&a.poly, ba.xf(), &b.poly, bb.xf(), SPEC + closing.min(SPEC_FAST));
        if m.count == 0 {
            return None;
        }
        let key = ((sa as u64 + 1) << 32) | sb as u64;
        let mut c = Contact {
            key,
            sa,
            sb,
            ba: a.body,
            bb: b.body,
            n: m.n,
            count: m.count,
            p: Default::default(),
            fric: (a.fric * b.fric).sqrt(),
            rest: a.rest.max(b.rest),
            belt: a.belt + b.belt,
        };
        let old = self.map.get(key).map(|i| &self.old[i]);
        for (p, q) in c.p.iter_mut().zip(&m.p[..m.count]) {
            *p = ContactPoint { ra: q.ra, rb: q.rb, sep: q.sep, id: q.id, ..Default::default() };
            if let Some(o) = old {
                if let Some(x) = o.p[..o.count].iter().find(|x| x.id == q.id) {
                    p.pn = x.pn;
                    p.pt = x.pt;
                }
            }
        }
        Some(c)
    }

    fn revive_dormant(&mut self) {
        for c in &mut self.contacts {
            if c.p[0].pn == 0.0 && c.p[1].pn == 0.0 {
                if let Some(saved) = self.dormant.remove(&c.key) {
                    for p in &mut c.p[..c.count] {
                        if let Some(s) = saved.iter().find(|s| s.0 == p.id) {
                            p.pn = s.1;
                            p.pt = s.2;
                        }
                    }
                }
            }
        }
        if self.dormant.len() > 40_000 {
            self.dormant.clear();
        }
    }

    fn end_step(&mut self, dt: f32) {
        // Report hits.
        for c in &self.contacts {
            let (mut j, mut v, mut at) = (0.0, 0.0f32, V2::ZERO);
            for p in &c.p[..c.count] {
                j += p.tot;
                v = v.max(-p.vn0);
                at += p.ra * p.tot;
            }
            if j <= 0.0 {
                continue;
            }
            let (a, b) = (&self.bodies[c.ba as usize], &self.bodies[c.bb as usize]);
            let light = if a.si == 0 { b.mass } else if b.si == 0 { a.mass } else { a.mass.min(b.mass) };
            if v > 24.0 || j > light * self.gravity.y.abs().max(100.0) * dt * 6.0 {
                self.hits.push(Hit { a: c.ba, b: c.bb, p: a.pos0 + at * (1.0 / j), n: c.n, j, v });
            }
        }

        // Finish moving, and stop anything fast from tunnelling out of the map.
        for k in 0..self.awake.len() {
            let i = self.awake[k] as usize;
            let b = &self.bodies[i];
            if !(b.pos.is_finite() && b.vel.is_finite() && b.w.is_finite() && b.ang.is_finite()) {
                let b = &mut self.bodies[i];
                b.pos = b.pos0;
                b.ang = b.ang0;
                b.vel = V2::ZERO;
                b.w = 0.0;
            }
            let b = &self.bodies[i];
            let (from, to, thin) = (b.pos0, b.pos, b.thin);
            let d = to - from;
            let mut stop = None;
            if d.len2() > thin * thin {
                let area = Aabb { lo: from.min(to), hi: from.max(to) };
                let mut best = 1.0;
                self.rest.walk(from, to, |e| {
                    if !e.b.hits(&area) {
                        return;
                    }
                    let o = &self.bodies[e.body as usize];
                    if !o.is_static || !o.alive {
                        return;
                    }
                    let xf = o.xf();
                    if let Some((t, _)) = self.shapes[e.shape as usize].poly.ray(xf.inv(from), xf.q.inv_mul(d)) {
                        if t > 0.0 && t < best {
                            best = t;
                        }
                    }
                });
                if best < 1.0 {
                    stop = Some(from + d * (best - (thin * 0.5 / d.len())).max(0.0));
                }
            }
            let b = &mut self.bodies[i];
            if let Some(p) = stop {
                b.pos = p;
            }
            b.vel = b.vel.clamp_len(MAX_SPEED);
            b.w = b.w.clamp(-400.0, 400.0);
            b.rot = Rot::new(b.ang);
            b.force = V2::ZERO;
            b.torque = 0.0;
        }

        // Joints under too much strain snap.
        for i in 0..self.joints.len() {
            let j = &self.joints[i];
            if j.alive && (j.force > j.break_force || j.torque > j.break_torque) {
                self.broken.push(j.clone());
                self.remove_joint(i as u32);
            }
        }
        self.fall_asleep(dt);
    }

    fn fall_asleep(&mut self, dt: f32) {
        let n = self.awake.len();
        self.parent.clear();
        self.parent.extend(0..n as u32 + 1);
        fn root(p: &mut [u32], mut i: u32) -> u32 {
            while p[i as usize] != i {
                p[i as usize] = p[p[i as usize] as usize];
                i = p[i as usize];
            }
            i
        }
        fn link(p: &mut [u32], a: u32, b: u32) {
            if a > 0 && b > 0 {
                let (a, b) = (root(p, a), root(p, b));
                p[a.max(b) as usize] = a.min(b);
            }
        }
        for c in &self.contacts {
            link(&mut self.parent, self.bodies[c.ba as usize].si, self.bodies[c.bb as usize].si);
        }
        for j in &self.joints {
            if j.alive && j.a != NONE && j.b != NONE {
                link(&mut self.parent, self.bodies[j.a as usize].si, self.bodies[j.b as usize].si);
            }
        }
        // The calmest an island can claim to be is as calm as its most restless member.
        let mut calm = vec![f32::MAX; n + 1];
        for (k, &i) in self.awake.iter().enumerate() {
            let b = &mut self.bodies[i as usize];
            if b.no_sleep || b.vel.len() + b.w.abs() * b.reach > SLEEP_SPEED {
                b.sleep_t = 0.0;
            } else {
                b.sleep_t += dt;
            }
            let r = root(&mut self.parent, k as u32 + 1) as usize;
            calm[r] = calm[r].min(b.sleep_t);
        }
        let mut any = false;
        for k in 0..n {
            let r = root(&mut self.parent, k as u32 + 1) as usize;
            if calm[r] >= SLEEP_TIME {
                let b = &mut self.bodies[self.awake[k] as usize];
                b.awake = false;
                b.vel = V2::ZERO;
                b.w = 0.0;
                any = true;
            }
        }
        if any {
            self.rest_dirty = true;
            for c in &self.contacts {
                let asleep = |i: u32| !self.bodies[i as usize].awake;
                if asleep(c.ba) && asleep(c.bb) {
                    let g = |k: usize| (c.p[k].id, c.p[k].pn, c.p[k].pt);
                    self.dormant.insert(c.key, [g(0), if c.count > 1 { g(1) } else { (u16::MAX, 0.0, 0.0) }]);
                }
            }
        }
    }

    // ---- queries ------------------------------------------------------------------------

    /// Everything a segment passes through, nearest first. Ghosts let everything pass.
    pub fn raycast_all(&self, a: V2, b: V2, out: &mut Vec<RayHit>) {
        out.clear();
        let area = Aabb { lo: a.min(b), hi: a.max(b) };
        let d = b - a;
        for g in [&self.rest, &self.live] {
            g.walk(a, b, |e| {
                if !e.b.hits(&area) || out.iter().any(|h| h.shape == e.shape) {
                    return;
                }
                let sh = &self.shapes[e.shape as usize];
                let o = &self.bodies[e.body as usize];
                if !sh.alive || !o.alive || sh.body != e.body || o.ghost {
                    return;
                }
                let xf = o.xf();
                if let Some((t, n)) = sh.poly.ray(xf.inv(a), xf.q.inv_mul(d)) {
                    out.push(RayHit { body: e.body, shape: e.shape, t, n: xf.q.mul(n) });
                }
            });
        }
        out.sort_by(|x, y| x.t.total_cmp(&y.t));
    }

    /// Nearest thing a segment hits that `ok` accepts.
    pub fn raycast(&self, a: V2, b: V2, ok: impl Fn(u32) -> bool) -> Option<RayHit> {
        let mut v = Vec::new();
        self.raycast_all(a, b, &mut v);
        v.into_iter().find(|h| ok(h.body))
    }

    /// Total mass of everything jointed to `id`, including itself.
    pub fn cluster(&self, id: u32) -> Vec<u32> {
        let mut seen = vec![id];
        let mut i = 0;
        while i < seen.len() {
            for &j in &self.bodies[seen[i] as usize].joints {
                let j = &self.joints[j as usize];
                if j.kind == JKind::Mouse {
                    continue;
                }
                let o = j.other(seen[i]);
                if o != NONE && !seen.contains(&o) {
                    seen.push(o);
                }
            }
            i += 1;
        }
        seen
    }
}

#[cfg(test)]
mod tests;
