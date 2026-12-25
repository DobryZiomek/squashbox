//! Liquids: thousands of small beads that push each other apart and drag each other along.
//!
//! This is "double density relaxation" (Clavet, Beaudoin and Poulin, 2005), changed so that every
//! bead only adds up what its neighbours do to it. That way all of them can move at the same time,
//! on as many threads as there are. Bodies feel the beads that press on them, which is why wood
//! floats and iron sinks without anybody having to say so. Beads that have come to rest cost
//! nothing until something stirs them.

use super::*;
use crate::jobs::{par_for, Shared};

pub mod mill;
mod still;

/// How far beads feel each other, how far apart they settle, and how close they get to surfaces.
pub const REACH: f32 = 9.0;
pub const GAP: f32 = 4.4;
pub const RAD: f32 = 2.0;
/// Mass of one bead of water: what the pixels it takes up would weigh.
pub const WEIGHT: f32 = 0.6;
/// Marks beads that are to be taken out before the next step.
pub const GONE: u16 = u16::MAX;
/// Beads that hit anything harder than this are always reported, even against the ground.
pub const HARD: f32 = 150.0;
/// Still water doesn't press all the time. This close is as good as touching.
const CLOSE: f32 = 0.8;

/// A bit more than the reach, so that one list of neighbours lasts a whole tick.
const CELL: f32 = 11.5;
const SUB: usize = 3;
/// Beads per parallel task.
const CHUNK: usize = 256;
/// Density at which beads neither push nor pull.
const REST: f32 = 1.48;
/// Pixels of push per unit of density too much, and per unit of crowding close by.
const PUSH: f32 = 1.5;
const CROWD: f32 = 0.3;
/// Beads don't quite reach into every corner around a thing, which costs lift. This makes up for it.
const LIFT: f32 = 1.3;
/// How much less somebody's legs feel of a liquid they wade through.
const WADE: f32 = 0.85;
/// Beads that come no faster than this, in pixels a second, only tremble.
const SLOW: f32 = 20.0;
/// Speed limit. Faster beads could jump through thin walls.
const FAST: f32 = 1300.0;
/// Below this speed for this many ticks, a neighbourhood falls asleep.
const CALM: f32 = 5.0;
const DOZE: u8 = 45;
/// Links to something solid that a stiff liquid can hold itself up by.
const CHAIN: u8 = 60;

/// How a liquid moves. What it does to things is up to the game.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Flow {
    /// Compared to water.
    pub mass: f32,
    /// How much neighbours drag each other along, 0 to 1.
    pub thick: f32,
    /// Pixels a bead can be pushed per substep before it gives way. Keeps heaps from running flat.
    pub stiff: f32,
    /// How much of that is added per second of age.
    pub stiffen: f32,
    /// Friction on surfaces, 0 to 1.
    pub grip: f32,
    /// Pixels per substep it is drawn towards surfaces.
    pub cling: f32,
    /// How strongly it holds together at its surface.
    pub pull: f32,
    /// How fast colours run into each other.
    pub blend: f32,
    /// Report contact with the ground as well, for liquids that hold on to things.
    pub sticky: bool,
}

/// Where a body is at the end of substep `s`.
fn pose(b: &Body, s: usize, dt: f32) -> Pose {
    let t = (s + 1) as f32 / SUB as f32;
    let q = Rot::new(lerp(b.ang0, b.ang, t));
    Pose { xf: Xf { p: b.pos0.lerp(b.pos, t), q }, v: (b.pos - b.pos0) * (1.0 / dt), w: (b.ang - b.ang0) / dt }
}

#[derive(Clone, Copy, Debug)]
pub struct Bead {
    pub p: V2,
    pub v: V2,
    /// Which liquid.
    pub k: u16,
    hold: u8,
    pub c: u32,
    /// The game's business: how hot, how far set.
    pub heat: f32,
    pub age: f32,
    /// Which pour it came from.
    pub pour: u32,
    /// Density, and density close by.
    rho: f32,
    near: f32,
}

impl Bead {
    pub fn new(p: V2, v: V2, k: u16, c: u32) -> Bead {
        Bead { p, v, k, hold: u8::MAX, c, heat: 0.0, age: 0.0, pour: 0, rho: 0.0, near: 0.0 }
    }
    /// How closely packed it is: 0 for a lone drop, about 1 inside a liquid.
    pub fn crowd(&self) -> f32 {
        self.rho * (1.0 / REST)
    }
}

/// A bead lies against a body.
#[derive(Clone, Copy, Debug)]
pub struct Touch {
    pub bead: u32,
    pub body: u32,
    /// Closing speed.
    pub v: f32,
}

/// What all beads together did to one body during a tick.
#[derive(Clone, Copy, Debug, Default)]
struct Load {
    j: V2,
    turn: f32,
    /// How much of that goes away for every bit of speed the body picks up: see `Press`.
    k: [f32; 6],
    /// The sum of the beads' own velocities.
    flow: V2,
    n: u32,
    /// The part of `j.x` that only comes from the beads being crowded.
    aside: f32,
}

impl Load {
    /// A mass `m` stands in the way in direction `d`, at `arm` from the centre.
    #[inline]
    fn block(&mut self, d: V2, arm: V2, m: f32) {
        let t = arm.cross(d);
        for (k, x) in self.k.iter_mut().zip([d.x * d.x, d.x * d.y, d.y * d.y, d.x * t, d.y * t, t * t]) {
            *k += x * m;
        }
    }
}

/// Where a moving body is during the current substep, and how fast.
#[derive(Clone, Copy, Default)]
struct Pose {
    xf: Xf,
    v: V2,
    w: f32,
}

/// Work space of one parallel task.
#[derive(Default)]
struct Task {
    near: Vec<u32>,
    /// Where each bead's neighbours end in `near`.
    ends: Vec<u32>,
    loads: Vec<(u32, Load)>,
    touches: Vec<Touch>,
}

impl Task {
    #[inline]
    fn load(&mut self, body: u32) -> &mut Load {
        let k = self.loads.iter().position(|l| l.0 == body).unwrap_or_else(|| {
            self.loads.push((body, Load::default()));
            self.loads.len() - 1
        });
        &mut self.loads[k].1
    }
}

#[derive(Default)]
pub struct Fluid {
    /// Sorted by cell, except for those added since the last step at the end.
    pub beads: Vec<Bead>,
    spare: Vec<Bead>,
    sorted: usize,
    cols: i32,
    rows: i32,
    /// First bead of each cell, for the rows from `top` to `end`.
    start: Vec<u32>,
    top: i32,
    end: i32,
    cell: Vec<u32>,
    /// Ticks until the beads in a cell may rest.
    busy: Vec<u8>,
    run: Vec<u32>,
    now: Vec<V2>,
    vel: Vec<V2>,
    to: Vec<V2>,
    out: Vec<(V2, V2, u8, u32)>,
    rho: Vec<[f32; 2]>,
    kind: Vec<u16>,
    hold: Vec<u8>,
    /// The body each bead pushed in the last substep.
    met: Vec<u32>,
    poses: Vec<Pose>,
    wet: Vec<u32>,
    tasks: Vec<Task>,
    pub touches: Vec<Touch>,
    /// The usual push on each body, to notice when it changes under a sleeping one.
    usual: Vec<V2>,
    /// What the solver made of the last push, per body. Empty most of the time.
    last: Vec<[f32; 3]>,
    /// How each body lies in the liquid around it.
    lies: Vec<still::Lies>,
    /// Bodies held up by liquid.
    afloat: Vec<u32>,
    pace: mill::Pace,
    job: mill::Job,
    back: mill::Answer,
    tick: u32,
    pub awake: usize,
}

impl Fluid {
    pub fn new(bounds: Aabb) -> Fluid {
        let (cols, rows) = ((bounds.hi.x / CELL) as i32 + 1, (bounds.hi.y / CELL) as i32 + 1);
        let n = (cols * rows) as usize;
        Fluid { cols, rows, start: vec![0; n + 1], busy: vec![0; n], ..Default::default() }
    }

    pub fn is_empty(&self) -> bool {
        self.beads.is_empty()
    }

    /// No liquid, and nothing that has yet to notice that it is gone.
    pub fn idle(&self) -> bool {
        self.beads.is_empty() && self.afloat.is_empty()
    }

    pub fn add(&mut self, b: Bead) {
        if self.inside(b.p) && b.v.is_finite() {
            self.beads.push(b);
        }
    }

    fn inside(&self, p: V2) -> bool {
        p.x > 0.0 && p.y > 0.0 && p.x < self.cols as f32 * CELL - 0.1 && p.y < self.rows as f32 * CELL - 0.1
    }

    fn cell_of(&self, p: V2) -> (i32, i32) {
        (((p.x / CELL) as i32).clamp(0, self.cols - 1), ((p.y / CELL) as i32).clamp(0, self.rows - 1))
    }

    /// Keep the beads in an area moving.
    pub fn stir(&mut self, area: Aabb) {
        if self.beads.is_empty() {
            return;
        }
        let (a, b) = (self.cell_of(area.lo), self.cell_of(area.hi));
        for y in a.1..=b.1 {
            let row = (y * self.cols) as usize;
            self.busy[row + a.0 as usize..=row + b.0 as usize].fill(DOZE);
        }
    }

    pub fn stir_all(&mut self) {
        self.busy.fill(DOZE);
    }

    /// Beads that may lie within `area`, as ranges of their numbers. They have moved a little since
    /// they were sorted, so look at each one's position before relying on it.
    pub fn ranges(&self, area: &Aabb) -> impl Iterator<Item = std::ops::Range<usize>> + '_ {
        // Nothing moves further than this in a tick.
        const LATE: f32 = FAST / 60.0;
        let (a, b) = (self.cell_of(area.lo - v2(LATE, LATE)), self.cell_of(area.hi + v2(LATE, LATE)));
        let rows = a.1.max(self.top)..(b.1 + 1).min(self.end);
        let tail = self.sorted..self.beads.len();
        rows.map(move |y| {
            let r = (y * self.cols) as usize;
            self.start[r + a.0 as usize] as usize..self.start[r + b.0 as usize + 1] as usize
        })
        .chain(std::iter::once(tail))
    }

    /// Call `f` for every bead closer to `p` than `r`.
    pub fn near(&self, p: V2, r: f32, mut f: impl FnMut(usize, &Bead)) {
        for range in self.ranges(&Aabb::around(p, r)) {
            for i in range {
                let b = &self.beads[i];
                if b.k != GONE && (b.p - p).len2() < r * r {
                    f(i, b);
                }
            }
        }
    }

    /// The bead closest to a point, if the point is wet at all. Quick to say no.
    pub fn at(&self, p: V2) -> Option<usize> {
        if self.beads.is_empty() || !self.inside(p) {
            return None;
        }
        let mut best = (4.4 * 4.4, None);
        self.near(p, 4.4, |i, b| {
            let d = (b.p - p).len2();
            if d < best.0 {
                best = (d, Some(i));
            }
        });
        best.1
    }

    /// Take a bead out. Its number stays valid until the next step.
    pub fn remove(&mut self, i: usize) {
        let p = self.beads[i].p;
        self.beads[i].k = GONE;
        self.stir(Aabb::around(p, REACH));
    }

    pub fn clear(&mut self) {
        self.touches.clear();
        self.beads.clear();
        self.sorted = 0;
        (self.top, self.end) = (0, 0);
        self.busy.fill(0);
    }

    // ---- one tick -----------------------------------------------------------------------

    /// Put the beads in order of their cells, leaving out the ones that are gone.
    fn sort(&mut self, dt: f32) {
        let fresh = self.sorted;
        for i in fresh..self.beads.len() {
            if self.beads[i].k != GONE {
                self.stir(Aabb::around(self.beads[i].p, REACH));
            }
        }
        let (mut top, mut end) = (i32::MAX, 0);
        self.cell.clear();
        for b in &self.beads {
            if b.k == GONE || !self.inside(b.p) || !b.v.is_finite() {
                self.cell.push(u32::MAX);
                continue;
            }
            let (x, y) = ((b.p.x / CELL) as i32, (b.p.y / CELL) as i32);
            top = top.min(y);
            end = end.max(y + 1);
            self.cell.push((y * self.cols + x) as u32);
        }
        if top > end {
            return self.clear();
        }
        // Count, add up, hand out: every bead moves exactly once.
        let (lo, hi) = ((top * self.cols) as usize, (end * self.cols) as usize);
        self.start[lo..=hi].fill(0);
        for &c in &self.cell {
            if c != u32::MAX {
                self.start[c as usize + 1] += 1;
            }
        }
        let mut sum = 0;
        for s in &mut self.start[lo..=hi] {
            sum += *s;
            *s = sum;
        }
        let n = sum as usize;
        self.spare.clear();
        self.spare.resize(n, Bead::new(V2::ZERO, V2::ZERO, 0, 0));
        for (b, &c) in self.beads.iter().zip(&self.cell) {
            if c != u32::MAX {
                let s = &mut self.start[c as usize];
                self.spare[*s as usize] = Bead { age: b.age + dt, ..*b };
                *s += 1;
            }
        }
        // Handing out moved every mark to the start of the next cell. Move them back.
        self.start.copy_within(lo..hi, lo + 1);
        self.start[lo] = 0;
        std::mem::swap(&mut self.beads, &mut self.spare);
        self.sorted = n;
        (self.top, self.end) = (top, end);
    }

    /// Whatever moves near a bead keeps it awake. Also lists the moving bodies that matter.
    fn rouse(&mut self, w: &World) {
        self.wet.clear();
        let (top, end) = (self.top, self.end);
        for &id in &w.awake {
            let b = &w.bodies[id as usize];
            let area = Aabb::around(b.pos, b.reach + REACH);
            let (lo, hi) = (self.cell_of(area.lo), self.cell_of(area.hi));
            if hi.1 < top || lo.1 >= end || !b.alive {
                continue;
            }
            let wet = (lo.1.max(top)..=hi.1.min(end - 1)).any(|y| {
                let r = (y * self.cols) as usize;
                self.start[r + lo.0 as usize] < self.start[r + hi.0 as usize + 1]
            });
            if wet {
                self.wet.push(id);
                if b.vel.len() + b.w.abs() * b.reach > SLEEP_SPEED {
                    self.stir(area);
                }
            }
        }
    }

    pub fn step(&mut self, w: &mut World, flows: &[Flow], dt: f32) {
        self.touches.clear();
        self.awake = 0;
        if self.beads.is_empty() {
            w.press.clear();
        }
        self.tick = self.tick.wrapping_add(1);
        if !self.beads.is_empty() {
            self.sort(dt);
        }
        let n = self.beads.len();
        if n == 0 {
            // Nothing left to float on.
            for id in std::mem::take(&mut self.afloat) {
                if w.bodies[id as usize].alive {
                    w.wake(id);
                }
            }
            return;
        }
        self.rouse(w);

        // Who takes part?
        self.run.clear();
        let mut last = (u32::MAX, false);
        for (i, b) in self.beads.iter().enumerate() {
            let c = (b.p.y / CELL) as i32 * self.cols + (b.p.x / CELL) as i32;
            if c as u32 != last.0 {
                let (x, y) = (c % self.cols, c / self.cols);
                let up = (y - 1).max(0)..=(y + 1).min(self.rows - 1);
                let on = up.into_iter().any(|y| {
                    let r = (y * self.cols) as usize;
                    self.busy[r + (x - 1).max(0) as usize..=r + (x + 1).min(self.cols - 1) as usize].iter().any(|&t| t > 0)
                });
                last = (c as u32, on);
            }
            if last.1 {
                self.run.push(i as u32);
            }
        }
        let (a, b) = ((self.top - 1).max(0), (self.end + 1).min(self.rows));
        for t in &mut self.busy[(a * self.cols) as usize..(b * self.cols) as usize] {
            *t = t.saturating_sub(1);
        }
        self.awake = self.run.len();
        if self.run.is_empty() {
            w.press.clear();
            return;
        }

        let mut tasks = self.run.len().div_ceil(CHUNK);
        if self.tasks.len() < tasks {
            self.tasks.resize_with(tasks, Task::default);
        }
        self.poses.resize(w.bodies.len(), Pose::default());
        if self.lies.len() < w.bodies.len() {
            self.lies.resize(w.bodies.len(), still::Lies::default());
        }
        if self.milled(w, flows, dt) {
            for &id in &self.wet {
                self.poses[id as usize] = pose(&w.bodies[id as usize], SUB - 1, dt);
            }
            tasks = 1;
        } else {
            let t = crate::jobs::now_us();
            self.grind(w, flows, dt);
            self.pace.note(false, (crate::jobs::now_us() - t) as f32, self.run.len());
        }
        self.press(w, flows, tasks, dt);
    }

    /// The hard part, on the processor.
    fn grind(&mut self, w: &World, flows: &[Flow], dt: f32) {
        self.now.clear();
        self.vel.clear();
        self.rho.clear();
        self.kind.clear();
        self.hold.clear();
        for b in &self.beads {
            self.now.push(b.p);
            self.vel.push(b.v);
            self.rho.push([b.rho, b.near]);
            self.kind.push(b.k);
            self.hold.push(b.hold);
        }
        let n = self.beads.len();
        self.to.clone_from(&self.now);
        self.out.resize(n, (V2::ZERO, V2::ZERO, 0, NONE));
        self.met.clear();
        self.met.resize(n, NONE);
        self.meet();
        let h = dt / SUB as f32;
        for s in 0..SUB {
            for &id in &self.wet {
                self.poses[id as usize] = pose(&w.bodies[id as usize], s, dt);
            }
            self.drift(flows, w.gravity * h, h);
            self.crowd();
            self.shove(w, flows, h, s + 1 == SUB);
        }
        self.blend(flows);

        // Back into the list, and note where things still move.
        for &i in &self.run {
            let i = i as usize;
            let b = &mut self.beads[i];
            b.p = self.now[i];
            b.v = self.vel[i];
            b.hold = self.hold[i];
            [b.rho, b.near] = self.rho[i];
            if b.v.len2() > CALM * CALM && self.inside(self.now[i]) {
                let (x, y) = self.cell_of(self.now[i]);
                self.busy[(y * self.cols + x) as usize] = DOZE;
            }
        }
        let mut place = vec![0; self.beads.len()];
        self.run.iter().enumerate().for_each(|(m, &i)| place[i as usize] = m);
        self.sift_by(flows, w.gravity, |s, i, f| {
            let m = place[i];
            let (t, m) = (&s.tasks[m / CHUNK], m % CHUNK);
            let near = if m == 0 { 0 } else { t.ends[m - 1] as usize }..t.ends[m] as usize;
            t.near[near].iter().for_each(|&j| f(j as usize));
        });
    }

    /// Two beads change places.
    fn trade(&mut self, i: usize, j: usize) {
        let (a, b) = (self.beads[i], self.beads[j]);
        self.beads[i] = Bead { p: a.p, hold: a.hold, rho: a.rho, near: a.near, ..b };
        self.beads[j] = Bead { p: b.p, hold: b.hold, rho: b.rho, near: b.near, ..a };
        let (x, y) = self.cell_of(a.p);
        self.busy[(y * self.cols + x) as usize] = DOZE;
    }

    /// Beads can get stuck in a layer, like marbles in a box. So a heavy one now and then trades
    /// places with a lighter one below it. `near` goes through the neighbours of a bead.
    fn sift_by(&mut self, flows: &[Flow], pull: V2, near: impl Fn(&Fluid, usize, &mut dyn FnMut(usize))) {
        let (mut lo, mut hi) = (f32::MAX, 0.0f32);
        for &i in &self.run {
            let m = flows[self.beads[i as usize].k as usize].mass;
            (lo, hi) = (lo.min(m), hi.max(m));
        }
        let (down, g) = pull.norm_len();
        if hi - lo < 0.02 || g < 5.0 {
            return;
        }
        for m in 0..self.run.len() {
            let i = self.run[m] as usize;
            if hash2(i as i32, self.tick as i32, 11) > 0.16 {
                continue;
            }
            let (p, mass) = (self.beads[i].p, flows[self.beads[i].k as usize].mass);
            if mass - 0.01 <= lo {
                // Nothing is lighter.
                continue;
            }
            let mut best = (1.5, usize::MAX);
            near(self, i, &mut |j| {
                let o = &self.beads[j];
                let d = o.p - p;
                let low = d.dot(down);
                if low > best.0 && d.len2() < 42.0 && flows[o.k as usize].mass < mass - 0.01 {
                    best = (low, j);
                }
            });
            if best.1 != usize::MAX {
                self.trade(i, best.1);
            }
        }
    }
    /// List every running bead's neighbours for the rest of the tick.
    fn meet(&mut self) {
        let (tasks, this) = (Shared(self.tasks.as_mut_ptr()), &*self);
        par_for(self.run.len().div_ceil(CHUNK), &|k| {
            // Safety: every task only touches its own work space.
            let t = &mut unsafe { tasks.slice(k, 1) }[0];
            t.near.clear();
            t.ends.clear();
            t.loads.clear();
            t.touches.clear();
            for &i in &this.run[k * CHUNK..((k + 1) * CHUNK).min(this.run.len())] {
                let p = this.now[i as usize];
                let (x, y) = this.cell_of(p);
                for y in (y - 1).max(this.top)..(y + 2).min(this.end) {
                    let r = (y * this.cols) as usize;
                    let (a, b) = (this.start[r + (x - 1).max(0) as usize], this.start[r + (x + 1).min(this.cols - 1) as usize + 1]);
                    for j in a..b {
                        if j != i && (this.now[j as usize] - p).len2() < CELL * CELL {
                            t.near.push(j);
                        }
                    }
                }
                t.ends.push(t.near.len() as u32);
            }
        });
    }

    /// Run `f(bead, its neighbours)` for all running beads, on all threads.
    fn each(&self, f: impl Fn(usize, &[u32]) + Sync) {
        par_for(self.run.len().div_ceil(CHUNK), &|k| {
            let t = &self.tasks[k];
            let mut a = 0;
            for (&i, &b) in self.run[k * CHUNK..].iter().zip(&t.ends) {
                f(i as usize, &t.near[a..b as usize]);
                a = b as usize;
            }
        });
    }

    /// Gravity and thickness, then move ahead.
    fn drift(&mut self, flows: &[Flow], pull: V2, h: f32) {
        let out = Shared(self.out.as_mut_ptr());
        self.each(|i, near| {
            let (p, v0, f) = (self.now[i], self.vel[i], &flows[self.kind[i] as usize]);
            let (mut dv, mut sum, mut all) = (V2::ZERO, 0.0, 0.0);
            for &j in near {
                let j = j as usize;
                let d2 = (self.now[j] - p).len2();
                if d2 < REACH * REACH {
                    let q = 1.0 - d2.sqrt() * (1.0 / REACH);
                    let m = q * flows[self.kind[j] as usize].mass;
                    dv += (self.vel[j] - v0) * m;
                    sum += m;
                    all += q;
                }
            }
            let mut v = v0 + pull;
            if sum > 0.0 {
                // Among heavier beads it is lifted, among lighter ones it sinks.
                // Shaking drags more than flowing does, or deep pools would come to a boil.
                let dv = dv * (1.0 / sum);
                let thick = (f.thick + dv.len() * 0.003).min(f.thick.max(0.6));
                v += dv * thick + pull * (1.0 - sum / (all * f.mass)).clamp(-2.0, 0.7);
            }
            let v = v.clamp_len(FAST);
            // Safety: every bead is only written by its own turn.
            unsafe { out.slice(i, 1)[0] = (p + v * h, v, 0, NONE) };
        });
        for &i in &self.run {
            self.to[i as usize] = self.out[i as usize].0;
        }
    }

    /// How crowded is it around every bead?
    fn crowd(&mut self) {
        let rho = Shared(self.rho.as_mut_ptr());
        self.each(|i, near| {
            let p = self.to[i];
            let (mut a, mut b) = (0.0, 0.0);
            for &j in near {
                let d2 = (self.to[j as usize] - p).len2();
                if d2 < REACH * REACH {
                    let q = 1.0 - d2.sqrt() * (1.0 / REACH);
                    a += q * q;
                    b += q * q * q;
                }
            }
            // Safety: as above.
            unsafe { rho.slice(i, 1)[0] = [a, b] };
        });
    }

    /// Push crowded beads apart, pull loose ones together, and keep all of them out of solid things.
    fn shove(&mut self, w: &World, flows: &[Flow], h: f32, last: bool) {
        let out = Shared(self.out.as_mut_ptr());
        let tasks = Shared(self.tasks.as_mut_ptr());
        let this = &*self;
        par_for(self.run.len().div_ceil(CHUNK), &|k| {
            // Safety: every task only touches its own work space and beads.
            let t = &mut unsafe { tasks.slice(k, 1) }[0];
            let mut a = 0;
            for m in 0..t.ends.len() {
                let i = this.run[k * CHUNK + m] as usize;
                let near = a..t.ends[m] as usize;
                a = near.end;
                let f = &flows[this.kind[i] as usize];
                let stiff = if f.stiffen > 0.0 { f.stiff + f.stiffen * this.beads[i].age } else { f.stiff };
                let p = this.to[i];
                let [rho, crowd] = this.rho[i];
                let press = |r: f32, f: &Flow| (PUSH * (r - REST)).max(-f.pull);
                let (mine, close) = (press(rho, f), CROWD * crowd);
                let mut d = V2::ZERO;
                let (mut hold, mut flow, mut sum) = (CHAIN, V2::ZERO, 0.0);
                for &j in &t.near[near] {
                    let j = j as usize;
                    let e = p - this.to[j];
                    let d2 = e.len2();
                    if d2 >= REACH * REACH {
                        continue;
                    }
                    let o = &flows[this.kind[j] as usize];
                    let l = d2.sqrt();
                    let q = 1.0 - l * (1.0 / REACH);
                    let dir = if l > 1e-3 { e * (1.0 / l) } else { V2::from_ang(hash2(i as i32, j as i32, 7) * 6.283) };
                    let [r, c] = this.rho[j];
                    let push = (mine + press(r, o)) * 0.5 * q + (close + CROWD * c) * 0.5 * q * q;
                    // Whatever is lighter moves more, so oil ends up on top.
                    d += dir * (push * 2.0 * o.mass / (f.mass + o.mass));
                    if stiff > 0.0 && this.hold[j] < CHAIN && o.stiff > 0.0 {
                        hold = hold.min(this.hold[j]);
                        if this.hold[j] <= this.hold[i] {
                            flow += this.vel[j] * q;
                            sum += q;
                        }
                    }
                }
                let mut from = this.now[i];
                let mut q = p + d.clamp_len(1.2);
                let (solid, met) = this.collide(w, i, f, &mut from, &mut q, h, t, last);
                let mut hold = hold.saturating_add(1);
                if let Some(u) = solid {
                    hold = 1;
                    flow = u;
                    sum = 1.0;
                }
                if stiff > 0.0 && hold < CHAIN && sum > 0.0 {
                    // Held up by something: stays put unless pushed hard enough.
                    let go = flow * (h / sum);
                    if (q - from - go).len2() < stiff * stiff {
                        q = from + go;
                    }
                }
                let v = ((q - from) * (1.0 / h)).clamp_len(FAST);
                unsafe { out.slice(i, 1)[0] = (q, v, hold, met) };
            }
        });
        for &i in &self.run {
            let i = i as usize;
            (self.now[i], self.vel[i], self.hold[i], self.met[i]) = self.out[i];
        }
    }

    /// Keep one bead out of everything solid. Returns the speed of the surface it lies on, and the
    /// last body it pushed.
    #[allow(clippy::too_many_arguments)]
    fn collide(&self, w: &World, i: usize, f: &Flow, from: &mut V2, q: &mut V2, h: f32, t: &mut Task, last: bool) -> (Option<V2>, u32) {
        const FELT: f32 = RAD + CLOSE;
        let (mut on, mut met) = (None, NONE);
        // Where being crowded and its own weight take it.
        let crowd = *q - self.to[i] + w.gravity * (h * h);
        // Fast ones could skip a thin wall, so look at the whole way.
        let fast = (*q - *from).len2() > 4.0;
        let mut area = Aabb::around(*q, FELT);
        if fast {
            area = area.union(&Aabb::around(*from, 0.1));
        }
        for g in [&w.rest, &w.live] {
            g.query(&area, |e| {
                if !fast && (q.x < e.b.lo.x - FELT || q.x > e.b.hi.x + FELT || q.y < e.b.lo.y - FELT || q.y > e.b.hi.y + FELT) {
                    return;
                }
                let (sh, b) = (&w.shapes[e.shape as usize], &w.bodies[e.body as usize]);
                if !sh.alive || !b.alive || sh.body != e.body || b.ghost {
                    return;
                }
                let moving = b.awake && b.movable();
                let pose = if moving { self.poses[e.body as usize] } else { Pose { xf: b.xf(), v: V2::ZERO, w: 0.0 } };
                let l = pose.xf.inv(*q);
                let (mut gap, mut n) = sh.poly.gap(l);
                if gap >= FELT || (fast && gap > 0.0) {
                    let a = pose.xf.inv(*from);
                    match if fast { sh.poly.ray(a, l - a) } else { None } {
                        // Right through and out on the other side.
                        Some((t, m)) if (l - a).dot(m) < 0.0 => {
                            n = m;
                            gap = ((l - a) * (1.0 - t)).dot(m);
                        }
                        _ if gap >= FELT => return,
                        _ => {}
                    }
                } else if gap < 0.0 && sh.poly.n > 2 {
                    // It got inside. Send it back out where it came in, even if the other side is closer.
                    let a = pose.xf.inv(*from);
                    if sh.poly.gap(a).0 > 0.0 {
                        if let Some((_, m)) = sh.poly.ray(a, l - a) {
                            gap = (0..sh.poly.n).map(|k| if sh.poly.nrm[k].dot(m) > 0.999 { m.dot(l - sh.poly.v[k]) } else { f32::MIN }).fold(f32::MIN, f32::max).max(-14.0);
                            n = m;
                        }
                    }
                }
                let n = pose.xf.q.mul(n);
                let m = f.mass * WEIGHT * LIFT;
                if gap > RAD {
                    let near = (gap - RAD).min(f.cling);
                    *q -= n * near;
                    if near > 0.0 && b.movable() {
                        // It pulls at the body just as much. Otherwise a drop of glue on somebody's
                        // back would push them along for ever.
                        let j = n * (near * m / h);
                        let load = t.load(e.body);
                        load.j += j;
                        load.turn += (*q - pose.xf.p).cross(j);
                    }
                    if last && gap < RAD + CLOSE && (!b.is_static || f.sticky) {
                        t.touches.push(Touch { bead: i as u32, body: e.body, v: 0.0 });
                    }
                    return;
                }
                let u = pose.v + (*q - pose.xf.p).perp() * pose.w + n.perp() * sh.belt;
                let push = RAD - gap;
                // The part that comes from the two moving towards each other costs momentum. The
                // rest is only a matter of tidying up.
                let closing = (((u * h) - (*q - *from)).dot(n)).clamp(0.0, push);
                *q += n * push;
                *from += n * (push - closing);
                let slip = *q - *from - u * h;
                let slip = slip - n * slip.dot(n);
                *q -= slip * f.grip;
                on = Some(u);
                if last && (!b.is_static || f.sticky) || closing > HARD * h {
                    t.touches.push(Touch { bead: i as u32, body: e.body, v: closing / h });
                }
                if !b.movable() {
                    return;
                }
                // Around a leg that walks, most of it flows past.
                let (m, rub) = if b.wading { (m * (1.0 - WADE * n.x * n.x), m * f.grip * (1.0 - WADE * n.y * n.y)) } else { (m, m * f.grip) };
                let j = (slip * rub - n * (closing * m)) * (1.0 / h);
                let load = t.load(e.body);
                let arm = *q - n * RAD - pose.xf.p;
                load.j += j;
                load.turn += arm.cross(j);
                let slow = (SLOW * h - crowd.dot(n)).clamp(0.0, closing);
                load.aside -= n.x * slow * (m / h);
                // Beads that move along already aren't in the way a second time.
                let again = self.met[i] == e.body;
                if closing > 0.0 && !again {
                    load.block(n, arm, m);
                }
                load.block(n.perp(), arm, rub * if again { 1.0 - f.grip } else { 1.0 });
                met = e.body;
                load.flow += self.vel[i];
                load.n += 1;
            });
        }
        (on, met)
    }

    /// Colours run into each other, and warmth evens out within a liquid.
    fn blend(&mut self, flows: &[Flow]) {
        if self.tick % 2 == 1 {
            return;
        }
        let beads = Shared(self.spare.as_mut_ptr());
        self.each(|i, near| {
            let b = &self.beads[i];
            let f = &flows[b.k as usize];
            let (mut c, mut sum, mut heat, mut same) = ([0.0f32; 3], 0.0f32, 0.0, 0.0);
            for &j in near {
                let o = &self.beads[j as usize];
                if (o.p - b.p).len2() > REACH * REACH {
                    continue;
                }
                let k = flows[o.k as usize].blend;
                if k > 0.0 {
                    for (s, sh) in c.iter_mut().zip([16, 8, 0]) {
                        *s += (o.c >> sh & 255) as f32 * k;
                    }
                    sum += k;
                }
                if o.k == b.k {
                    heat += o.heat;
                    same += 1.0;
                }
            }
            let mut n = *b;
            if sum > 0.0 && f.blend > 0.0 {
                let mut out = 0;
                for (s, sh) in c.iter().zip([16, 8, 0]) {
                    let was = (b.c >> sh & 255) as f32;
                    // Rounded up or down at random, or slow changes would never happen.
                    let dice = hash2(i as i32, (self.tick * 3 + sh) as i32, 5);
                    out |= ((was + (s / sum - was) * f.blend + dice) as u32).min(255) << sh;
                }
                n.c = out;
            }
            if same > 0.0 {
                n.heat += (heat / same - n.heat) * 0.06;
            }
            // Safety: `spare` is as long as `beads`, and every bead is only written by its own turn.
            unsafe { beads.slice(i, 1)[0] = n };
        });
        for &i in &self.run {
            let (b, n) = (&mut self.beads[i as usize], &self.spare[i as usize]);
            b.c = n.c;
            b.heat = n.heat;
        }
    }

    /// Hand the bodies what the beads did to them.
    fn press(&mut self, w: &mut World, flows: &[Flow], tasks: usize, dt: f32) {
        let mut all: Vec<(u32, Load)> = Vec::new();
        for t in &mut self.tasks[..tasks] {
            self.touches.append(&mut t.touches);
            for &(id, l) in &t.loads {
                match all.iter_mut().find(|a| a.0 == id) {
                    Some((_, a)) => {
                        a.j += l.j;
                        a.turn += l.turn;
                        for (a, l) in a.k.iter_mut().zip(l.k) {
                            *a += l;
                        }
                        a.aside += l.aside;
                        a.flow += l.flow;
                        a.n += l.n;
                    }
                    None => all.push((id, l)),
                }
            }
        }
        // One entry per pair, with the hardest knock.
        self.touches.sort_unstable_by(|a, b| (a.bead, a.body).cmp(&(b.bead, b.body)).then(b.v.total_cmp(&a.v)));
        self.touches.dedup_by_key(|t| (t.bead, t.body));
        if self.usual.len() < w.bodies.len() {
            self.usual.resize(w.bodies.len(), V2::ZERO);
            self.last.resize(w.bodies.len(), [0.0; 3]);
        }
        // Asleep on a liquid that runs away from under it: time to fall.
        let mut afloat = std::mem::take(&mut self.afloat);
        afloat.retain(|&id| {
            let b = &w.bodies[id as usize];
            if !b.alive || b.awake || b.is_static || b.pinned {
                return b.alive && b.awake && all.iter().any(|a| a.0 == id);
            }
            if all.iter().any(|a| a.0 == id) {
                return true;
            }
            let area = Aabb::around(b.pos, b.reach + REACH);
            let (lo, hi) = (self.cell_of(area.lo), self.cell_of(area.hi));
            let stirred = (lo.1..=hi.1).any(|y| (lo.0..=hi.0).any(|x| self.busy[(y * self.cols + x) as usize] > 0));
            if stirred {
                w.wake(id);
            }
            !stirred
        });
        self.afloat = afloat;
        for p in &w.press {
            self.last[p.body as usize] = p.p;
        }
        for &id in &self.wet {
            if self.was_wet(id) && !all.iter().any(|a| a.0 == id) {
                all.push((id, Load::default()));
            }
        }
        let old = std::mem::take(&mut w.press);
        self.still(w, flows, &mut all, dt);
        for (id, l) in all {
            let b = &w.bodies[id as usize];
            // The solver shares it out. What it came to last time is a good first guess.
            let (v, turn) = if b.awake { let p = self.poses[id as usize]; (p.v, p.w) } else { (V2::ZERO, 0.0) };
            w.press.push(Press::new(id, l.j, l.turn, l.k, v, turn, self.last[id as usize]));
            let b = &w.bodies[id as usize];
            let weight = b.mass * w.gravity.y.abs().max(60.0) * dt;
            let usual = &mut self.usual[id as usize];
            if !b.awake {
                // Lying still in still water. Only a real change is worth waking up for.
                if (l.j - *usual).len() > weight * 0.4 {
                    w.wake(id);
                }
                continue;
            }
            *usual = usual.lerp(l.j, 0.1);
            if usual.y * w.gravity.y < 0.0 && usual.len() > weight * 0.2 && !self.afloat.contains(&id) {
                self.afloat.push(id);
            }
            let pull = usual.y + b.mass * b.grav * w.gravity.y * dt;
            let drifts = self.drifts(b, id, pull);
            // Drag. Relative to how much of the outline is wet. Still water has its own.
            let around = (b.reach * 4.0 / GAP).max(3.0) * SUB as f32;
            let wet = (l.n as f32 / around).min(1.0);
            let flow = l.flow * (1.0 / l.n.max(1) as f32);
            let slow = 0.05 * wet * (1.0 - self.calm(id));
            let b = &mut w.bodies[id as usize];
            b.vel += (flow - b.vel) * slow;
            b.w *= 1.0 - slow;
            // The last bit of trembling would keep it from ever falling asleep.
            if drifts {
                b.sleep_t = 0.0;
            } else if b.vel.len2() < 36.0 && b.w.abs() < 0.3 {
                b.vel *= 0.9;
                b.w *= 0.9;
            }
        }
        for p in old {
            self.last[p.body as usize] = [0.0; 3];
        }
    }
}

impl Poly {
    /// Signed distance from a local point to the outline (negative inside) and the way out.
    pub fn gap(&self, p: V2) -> (f32, V2) {
        if self.n == 1 {
            let (d, l) = (p - self.v[0]).norm_len();
            return (l - self.radius, if l > 0.0 { d } else { v2(0.0, -1.0) });
        }
        let (mut best, mut at) = (f32::MIN, 0);
        for i in 0..self.n {
            let s = self.nrm[i].dot(p - self.v[i]);
            if s > best {
                best = s;
                at = i;
            }
        }
        if best > 0.0 {
            let (a, b) = (self.v[at], self.v[(at + 1) % self.n]);
            let e = b - a;
            let t = (p - a).dot(e);
            if t < 0.0 || t > e.len2() {
                let (d, l) = (p - if t < 0.0 { a } else { b }).norm_len();
                return (l - self.radius, d);
            }
        }
        (best - self.radius, self.nrm[at])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;
    const WATER: Flow = Flow { mass: 1.0, thick: 0.08, stiff: 0.0, stiffen: 0.0, grip: 0.02, cling: 0.0, pull: 0.02, blend: 0.1, sticky: false };
    const OIL: Flow = Flow { mass: 0.75, ..WATER };
    const PASTE: Flow = Flow { mass: 2.0, thick: 0.5, stiff: 0.09, stiffen: 0.0, grip: 0.9, cling: 0.02, pull: 0.2, blend: 0.0, sticky: false };

    fn solid(w: &mut World, x0: f32, y0: f32, x1: f32, y1: f32) {
        let (c, s) = (v2((x0 + x1) * 0.5, (y0 + y1) * 0.5), v2((x1 - x0) * 0.5, (y1 - y0) * 0.5));
        w.add_body(&BodyDef { pos: c, polys: &[Poly::rect(-s.x, -s.y, s.x, s.y)], is_static: true, ..Default::default() });
    }

    /// A basin 200 wide whose floor is at 400.
    fn basin() -> (World, Fluid) {
        let b = Aabb::new(0.0, 0.0, 1000.0, 600.0);
        let mut w = World::new(b);
        solid(&mut w, 0.0, 400.0, 1000.0, 500.0);
        solid(&mut w, 280.0, 100.0, 300.0, 400.0);
        solid(&mut w, 500.0, 100.0, 520.0, 400.0);
        (w, Fluid::new(b))
    }

    fn fill(f: &mut Fluid, k: u16, x0: f32, y0: f32, x1: f32, y1: f32) -> usize {
        let mut n = 0;
        let mut y = y0;
        while y < y1 {
            let mut x = x0;
            while x < x1 {
                f.add(Bead::new(v2(x + hash2(n, 1, 1), y), V2::ZERO, k, 0x808080));
                x += GAP;
                n += 1;
            }
            y += GAP * 0.87;
        }
        n as usize
    }

    fn crate_at(w: &mut World, x: f32, y: f32, s: f32, density: f32) -> u32 {
        let m = s * s * density;
        w.add_body(&BodyDef { pos: v2(x, y), mass: m, inertia: m * s * s / 6.0, polys: &[Poly::rect(-s * 0.5, -s * 0.5, s * 0.5, s * 0.5)], ..Default::default() })
    }

    fn run(w: &mut World, f: &mut Fluid, flows: &[Flow], secs: f32) {
        for _ in 0..(secs * 60.0) as usize {
            w.step(DT);
            f.step(w, flows, DT);
        }
    }

    fn fastest(f: &Fluid) -> f32 {
        f.beads.iter().map(|b| b.v.len()).fold(0.0, f32::max)
    }

    #[test]
    fn a_basin_holds_its_water() {
        let (mut w, mut f) = basin();
        let n = fill(&mut f, 0, 305.0, 280.0, 495.0, 395.0);
        for s in 0..10 {
            run(&mut w, &mut f, &[WATER], 1.0);
            let mut v: Vec<f32> = f.beads.iter().map(|b| b.v.len()).collect();
            v.sort_by(f32::total_cmp);
            println!("{} s: median {:.1}, 90% under {:.1}, 99% under {:.1}, fastest {:.1}, {} awake", s + 1, v[n / 2], v[n * 9 / 10], v[n * 99 / 100], v[n - 1], f.awake);
        }
        let mut ys: Vec<f32> = f.beads.iter().map(|b| b.p.y).collect();
        ys.sort_by(f32::total_cmp);
        let top = ys[n / 50];
        let mid = (400.0 - ys[n / 2]) * 2.0;
        println!("{n} beads, {} left, top at {top:.0}, twice the mean depth {mid:.0}, fastest {:.1}, {} awake", f.beads.len(), fastest(&f), f.awake);
        assert_eq!(f.beads.len(), n, "some leaked");
        assert!(f.beads.iter().all(|b| b.p.x > 299.0 && b.p.x < 501.0 && b.p.y < 400.5));
        // As much water as was put in, neither squashed nor swollen.
        let want = n as f32 * GAP * GAP * 0.866 / 200.0;
        assert!((mid / want - 1.0).abs() < 0.2, "{mid} px deep, should be {want}");
        assert_eq!(f.awake, 0, "still sloshing at {:.1}", fastest(&f));
    }

    #[test]
    fn wood_floats_and_iron_sinks() {
        let mut bad = Vec::new();
        for (density, sink) in [(0.004f32, 0.11f32), (0.012, 0.33), (0.022, 0.61), (0.03, 0.83), (0.085, 2.0)] {
            let (mut w, mut f) = basin();
            fill(&mut f, 0, 305.0, 280.0, 495.0, 395.0);
            run(&mut w, &mut f, &[WATER], 2.0);
            let id = crate_at(&mut w, 400.0, 200.0, 32.0, density);
            for s in 0..if density > 0.04 { 16 } else { 9 } {
                run(&mut w, &mut f, &[WATER], 1.0);
                let b = &w.bodies[id as usize];
                println!("  {} s: at {:.1}, speed {:.1}, push {:.0} of {:.0}", s + 1, b.pos.y, b.vel.y, -f.usual[id as usize].y, b.mass * 5.23);
            }
            let b = &w.bodies[id as usize];
            // The surface, away from the crate, and how much of the crate is below that.
            let tops: Vec<f32> = (0..18)
                .map(|k| 307.0 + k as f32 * 10.5)
                .filter(|x| (x - b.pos.x).abs() > 30.0)
                .map(|x| f.beads.iter().filter(|q| (q.p.x - x).abs() < 5.3).map(|q| q.p.y).fold(400.0, f32::min) - RAD)
                .collect();
            let top = tops.iter().sum::<f32>() / tops.len() as f32;
            let points = (0..1024).map(|k| b.xf().at(v2((k % 32) as f32 - 15.5, (k / 32) as f32 - 15.5)));
            let under = points.filter(|p| p.y > top).count() as f32 / 1024.0;
            println!("density {density}: {:.0}% under (should be {:.0}%), at {:.0}, speed {:.2}, awake {} and {} beads, tilt {:.2}", under * 100.0, sink * 100.0, b.pos.y, b.vel.len(), b.awake, f.awake, b.ang);
            if sink > 1.0 {
                bad.extend((b.pos.y < 370.0).then(|| "iron should lie on the ground".to_string()));
            } else {
                bad.extend(((under - sink).abs() > 0.08).then(|| format!("{density} floats with {under} of it under water")));
                bad.extend((b.vel.len() > 4.0).then(|| format!("{density} still moves at {:?}", b.vel)));
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }

    #[test]
    fn oil_rises_through_water() {
        let (mut w, mut f) = basin();
        fill(&mut f, 1, 305.0, 350.0, 495.0, 395.0);
        fill(&mut f, 0, 305.0, 300.0, 495.0, 345.0);
        run(&mut w, &mut f, &[WATER, OIL], 25.0);
        let mean = |k: u16| {
            let v: Vec<f32> = f.beads.iter().filter(|b| b.k == k).map(|b| b.p.y).collect();
            v.iter().sum::<f32>() / v.len() as f32
        };
        println!("oil at {:.0}, water at {:.0}", mean(1), mean(0));
        assert!(mean(1) + 14.0 < mean(0), "oil at {}, water at {}", mean(1), mean(0));
    }

    #[test]
    fn paste_piles_up_and_water_runs_off() {
        let wide = |flow: Flow| {
            let b = Aabb::new(0.0, 0.0, 2000.0, 600.0);
            let (mut w, mut f) = (World::new(b), Fluid::new(b));
            solid(&mut w, 0.0, 400.0, 2000.0, 500.0);
            for i in 0..150 {
                for k in 0..2 {
                    f.add(Bead::new(v2(1000.0 + hash2(i, k, 1) * 9.0, 340.0 + k as f32 * 4.0), v2(0.0, 60.0), 0, 0));
                }
                run(&mut w, &mut f, &[flow], 0.034);
            }
            run(&mut w, &mut f, &[flow], 4.0);
            let mut xs: Vec<f32> = f.beads.iter().map(|b| b.p.x).collect();
            xs.sort_by(f32::total_cmp);
            let high = 400.0 - f.beads.iter().map(|b| b.p.y).fold(f32::MAX, f32::min);
            println!("{} beads spread over {:.0} px, {high:.0} high, fastest {:.1}", xs.len(), xs[xs.len() - 5] - xs[4], fastest(&f));
            (xs[xs.len() - 5] - xs[4], high)
        };
        let (water, paste) = (wide(WATER), wide(PASTE));
        assert!(water.0 > paste.0 * 2.0 && paste.1 > water.1 + 8.0, "water {water:?}, paste {paste:?}");
    }

    #[test]
    fn a_jet_pushes_and_nothing_goes_astray() {
        let (mut w, mut f) = basin();
        let id = crate_at(&mut w, 420.0, 383.0, 32.0, 0.012);
        let mut far = 0.0f32;
        for i in 0..240 {
            for k in 0..3 {
                f.add(Bead::new(v2(310.0, 372.0 + k as f32 * 4.4 + hash2(i, k, 3)), v2(420.0, 0.0), 0, 0));
            }
            run(&mut w, &mut f, &[WATER], 0.017);
            far = far.max(w.bodies[id as usize].pos.x);
        }
        assert!(far > 480.0, "the box only got from 420 to {far}");
        assert!(f.beads.iter().all(|b| b.p.is_finite() && b.p.y < 401.0));
    }

    #[test]
    fn what_floats_falls_when_the_water_goes() {
        let (mut w, mut f) = basin();
        fill(&mut f, 0, 305.0, 280.0, 495.0, 395.0);
        run(&mut w, &mut f, &[WATER], 2.0);
        let id = crate_at(&mut w, 400.0, 250.0, 32.0, 0.012);
        run(&mut w, &mut f, &[WATER], 8.0);
        assert!(!w.bodies[id as usize].awake && w.bodies[id as usize].pos.y < 300.0, "should float and sleep by now");
        for i in 0..f.beads.len() {
            f.remove(i);
        }
        run(&mut w, &mut f, &[WATER], 3.0);
        assert!(w.bodies[id as usize].pos.y > 380.0, "hangs in the air at {}", w.bodies[id as usize].pos.y);
    }

    /// Archimedes was right, whatever the size, however deep, and also flat on the ground, against a
    /// wall and in a corner, where the beads can't get in.
    #[test]
    fn water_lifts_what_it_should() {
        let mut bad = Vec::new();
        // How big, how deep the basin is, how far up and how far from the middle.
        for (size, deep, up, side) in [
            (32.0f32, 88.0f32, 0.0f32, 0.0f32),
            (32.0, 148.0, 0.0, 0.0),
            (32.0, 148.0, 40.0, 0.0),
            (32.0, 148.0, 2.0, 0.0),
            (32.0, 148.0, 40.0, 84.0),
            (32.0, 148.0, 0.0, 84.0),
            (16.0, 148.0, 0.0, 0.0),
            (16.0, 148.0, 40.0, 0.0),
            (60.0, 148.0, 0.0, 0.0),
            (60.0, 148.0, 40.0, 0.0),
            (-12.0, 148.0, 0.0, 0.0),
            (-12.0, 148.0, 40.0, 0.0),
        ] {
            let (mut w, mut f) = basin();
            fill(&mut f, 0, 305.0, 400.0 - deep, 495.0, 395.0);
            let half = if size > 0.0 { size * 0.5 } else { -size };
            let at = v2(400.0 + side, 400.0 - half - up);
            let id = if size > 0.0 {
                crate_at(&mut w, at.x, at.y, size, 1.0)
            } else {
                // Something round.
                let ring: Vec<V2> = (0..8).map(|i| V2::from_ang(i as f32 * std::f32::consts::FRAC_PI_4) * half).collect();
                let p = Poly::from_ring(&ring).unwrap();
                let m = p.mass(1.0);
                w.add_body(&BodyDef { pos: at, polys: &[p], mass: m.mass, inertia: m.inertia, ..Default::default() })
            };
            // It was there first.
            f.beads.retain(|b| (b.p.x - at.x).abs() > half + 2.0 || (b.p.y - at.y).abs() > half + 2.0);
            let (mut push, mut n) = (V2::ZERO, 0.0);
            for t in 0..260 {
                f.stir(Aabb { lo: v2(300.0, 0.0), hi: v2(500.0, 400.0) });
                w.place(id, at, 0.0);
                (w.bodies[id as usize].vel, w.bodies[id as usize].w) = (V2::ZERO, 0.0);
                run(&mut w, &mut f, &[WATER], DT);
                if t >= 140 {
                    let p = w.press.iter().find(|p| p.body == id).expect("it is under water");
                    (push, n) = (push + p.push(), n + 1.0);
                }
            }
            let push = push * (1.0 / n);
            let area = if size > 0.0 { size * size } else { 2.0 * std::f32::consts::SQRT_2 * half * half };
            let right = area / 16.8 * WEIGHT * 5.23;
            println!("size {size} in {deep}, {up} up, {side} aside: {:.0} {:.0}, should be 0 {right:.0}", push.x, -push.y);
            // One bead more or less at either side makes a difference down there.
            // And they wedge themselves in under something round.
            let more = if size < 0.0 && up == 0.0 { f32::INFINITY } else { right * 0.25 + 30.0 };
            if -push.y < right * 0.75 - 30.0 || -push.y > right + more || push.x.abs() > right * 0.25 + 30.0 {
                bad.push(format!("size {size} in {deep}, {up} up, {side} aside: {push:?} instead of {right:.0}"));
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }
    /// The same for what only lies in it: how deep something goes in has to be right, too.
    #[test]
    fn what_floats_lies_as_deep_as_it_should() {
        let mut bad = Vec::new();
        for size in [20.0f32, 32.0, 64.0, 96.0] {
            for draft in [6.0f32, 14.0, 30.0, 45.0] {
                let b = Aabb::new(0.0, 0.0, 1200.0, 1000.0);
                let (mut w, mut f) = (World::new(b), Fluid::new(b));
                let half = size * 0.5 + 60.0;
                solid(&mut w, 200.0, 400.0, 900.0, 450.0);
                solid(&mut w, 380.0 - half, 100.0, 400.0 - half, 400.0);
                solid(&mut w, 400.0 + half, 100.0, 420.0 + half, 400.0);
                fill(&mut f, 0, 405.0 - half, 300.0, 395.0 + half, 395.0);
                run(&mut w, &mut f, &[WATER], 1.0);
                // Where the surface is, on average.
                let level = |f: &Fluid| {
                    let ys = (0..8).map(|k| {
                        let x = 400.0 + (size * 0.5 + 18.0 + (k / 2) as f32 * 10.0) * if k % 2 == 0 { -1.0 } else { 1.0 };
                        f.beads.iter().filter(|b| (b.p.x - x).abs() < 5.0).map(|b| b.p.y).fold(400.0, f32::min)
                    });
                    ys.sum::<f32>() / 8.0 - RAD
                };
                let p = Poly::rect(-size * 0.5, -120.0, size * 0.5, 0.0);
                let m = p.mass(1.0);
                let id = w.add_body(&BodyDef { pos: v2(400.0, 280.0), polys: &[p], mass: m.mass, inertia: m.inertia, ..Default::default() });
                // Or it would fall a bit in every tick before it is put back.
                w.bodies[id as usize].grav = 0.0;
                let (mut push, mut n, mut deep, mut y) = (V2::ZERO, 0.0, 0.0, 280.0);
                for t in 0..500 {
                    f.stir(Aabb { lo: v2(200.0, 0.0), hi: v2(900.0, 400.0) });
                    // Down to where it belongs, slowly.
                    y += (level(&f) + draft - y).clamp(-0.5, 0.5);
                    let c = w.bodies[id as usize].pos - w.bodies[id as usize].xf().at(V2::ZERO);
                    w.place(id, v2(400.0, y) + c, 0.0);
                    (w.bodies[id as usize].vel, w.bodies[id as usize].w) = (V2::ZERO, 0.0);
                    run(&mut w, &mut f, &[WATER], DT);
                    if t >= 300 {
                        push += w.press.iter().find(|p| p.body == id).map_or(V2::ZERO, |p| p.push());
                        deep += y - level(&f);
                        n += 1.0;
                    }
                }
                let (push, deep) = (push * (1.0 / n), deep / n);
                let right = size * deep / 16.8 * WEIGHT * 5.23;
                println!("{size} wide, {deep:.0} deep: lift {:.0}, should be {right:.0}, that is {:.2} times as much", -push.y, -push.y / right);
                if (-push.y - right).abs() > right * 0.25 + 12.0 || push.x.abs() > right * 0.15 + 12.0 {
                    bad.push(format!("{size} wide, {deep:.0} deep: {push:?} instead of {right:.0}"));
                }
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }
    #[test]
    fn thin_walls_hold() {
        let b = Aabb::new(0.0, 0.0, 1000.0, 1000.0);
        let (mut w, mut f) = (World::new(b), Fluid::new(b));
        solid(&mut w, 0.0, 900.0, 1000.0, 950.0);
        // A sheet of glass one pixel thick, resting on two posts, with water falling on it from high up.
        solid(&mut w, 300.0, 700.0, 500.0, 701.0);
        solid(&mut w, 298.0, 600.0, 299.0, 701.0);
        solid(&mut w, 501.0, 600.0, 502.0, 701.0);
        for i in 0..120 {
            for k in 0..3 {
                f.add(Bead::new(v2(400.0 + k as f32 * 5.0, 30.0 + hash2(i, k, 2) * 4.0), v2(0.0, 900.0), 0, 0));
            }
            run(&mut w, &mut f, &[WATER], 0.017);
        }
        run(&mut w, &mut f, &[WATER], 1.0);
        let through = f.beads.iter().filter(|b| b.p.y > 702.0 && b.p.x > 303.0 && b.p.x < 497.0).count();
        println!("{} beads, {through} below the sheet", f.beads.len());
        assert!(through == 0);
    }

    #[test]
    fn deep_water_does_not_boil() {
        let b = Aabb::new(0.0, 0.0, 2000.0, 2000.0);
        let (mut w, mut f) = (World::new(b), Fluid::new(b));
        solid(&mut w, 0.0, 1800.0, 2000.0, 1900.0);
        solid(&mut w, 980.0, 1000.0, 1000.0, 1800.0);
        solid(&mut w, 1300.0, 1000.0, 1320.0, 1800.0);
        let n = fill(&mut f, 0, 1005.0, 1500.0, 1295.0, 1755.0);
        run(&mut w, &mut f, &[WATER], 6.0);
        let mut v: Vec<f32> = f.beads.iter().map(|b| b.v.len()).collect();
        v.sort_by(f32::total_cmp);
        let deep = (1800.0 - f.beads.iter().map(|b| b.p.y).sum::<f32>() / n as f32) * 2.0;
        println!("{n} beads, {} left, {deep:.0} deep, median {:.1}, most {:.1}", f.beads.len(), v[n / 2], v[n - 1]);
        assert!(f.beads.len() == n && v[n / 2] < 8.0 && v[n - 1] < 90.0);
        assert!((deep - 255.0).abs() < 15.0, "{deep} px deep instead of 255");
    }
    #[test]
    #[ignore = "a measurement"]
    fn how_fast_is_it() {
        let b = Aabb::new(0.0, 0.0, 6000.0, 2000.0);
        let (mut w, mut f) = (World::new(b), Fluid::new(b));
        solid(&mut w, 0.0, 1800.0, 6000.0, 1900.0);
        solid(&mut w, 980.0, 1000.0, 1000.0, 1800.0);
        solid(&mut w, 1800.0, 1000.0, 1820.0, 1800.0);
        let n = fill(&mut f, 0, 1005.0, 1500.0, 1795.0, 1755.0);
        for part in 0..4 {
            let (mut awake, mut time) = (0, 0.0);
            for _ in 0..120 {
                w.step(DT);
                f.stir_all();
                let t = crate::jobs::now_us();
                f.step(&mut w, &[WATER], DT);
                time += crate::jobs::now_us() - t;
                awake += f.awake;
            }
            println!("part {part}: {n} beads, {} left, {} awake, {:.2} ms a tick, fastest {:.0}", f.beads.len(), awake / 120, time / 120_000.0, fastest(&f));
        }
    }
}
