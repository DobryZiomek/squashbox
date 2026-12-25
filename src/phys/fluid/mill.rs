//! Lets somebody else, such as a graphics card, do the hard part of a tick: how beads push each
//! other and whatever they touch. The answer has to be the same one the processor would find, give
//! or take the rounding. Everything here is laid out in plain numbers, ready to be sent somewhere.

use super::*;
use crate::jobs::now_us;
use std::sync::{Mutex, PoisonError};

/// One bead, as it goes there and as it comes back.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct Grain {
    pub p: V2,
    pub v: V2,
    pub hold: u32,
    /// The body it pushed last.
    pub met: u32,
    pub c: u32,
    pub heat: f32,
    pub k: u32,
    pub age: f32,
    pub rho: f32,
    pub near: f32,
}

pub const MOVES: u32 = 1;
pub const STATIC: u32 = 2;
pub const WADES: u32 = 4;

/// A solid shape.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Stone {
    pub v: [V2; 8],
    pub nrm: [V2; 8],
    pub bounds: Aabb,
    pub radius: f32,
    pub belt: f32,
    pub n: u32,
    pub body: u32,
    /// Its body's place in `Job::poses`.
    pub slot: u32,
    pub flags: u32,
    pub spare: [u32; 2],
}

/// Where a body is during one substep, and how fast it moves and turns.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct Stand {
    pub p: V2,
    pub q: V2,
    pub v: V2,
    pub w: f32,
    pub spare: f32,
}

/// What a single bead did to a body.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct Rub {
    pub slot: u32,
    pub n: u32,
    pub j: V2,
    pub turn: f32,
    pub aside: f32,
    pub k: [f32; 6],
    pub flow: V2,
    pub spare: [u32; 2],
}

/// A bead touched something.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct Knock {
    pub bead: u32,
    pub body: u32,
    pub v: f32,
    pub spare: u32,
}

/// Size of the cells that `Job::stones_in` is about.
pub const YARD: f32 = 32.0;
/// How far a bead gets in a substep at most, and how far it feels something solid.
const AWAY: f32 = 11.5;
/// How far it can get in a whole tick.
const TRIP: f32 = 26.0;

#[derive(Default)]
pub struct Job {
    pub grains: Vec<Grain>,
    pub run: Vec<u32>,
    pub flows: Vec<Flow>,
    /// First bead of every cell of the liquid's own grid, all rows.
    pub start: Vec<u32>,
    pub cols: i32,
    pub top: i32,
    pub end: i32,
    pub stones: Vec<Stone>,
    /// `SUB` of them for every body.
    pub poses: Vec<Stand>,
    /// For every yard where its list ends, then the lists themselves.
    pub stones_in: Vec<u32>,
    pub yards: (i32, i32),
    pub gravity: V2,
    pub h: f32,
    pub tick: u32,
}

#[derive(Default)]
pub struct Answer {
    pub grains: Vec<Grain>,
    pub rubs: Vec<Rub>,
    pub knocks: Vec<Knock>,
}

pub trait Mill: Send {
    /// Do it. False if that didn't work out, and then the processor has to.
    fn turn(&mut self, job: &Job, out: &mut Answer) -> bool;

    /// Wants all the work, even if the processor were quicker.
    fn greedy(&self) -> bool {
        false
    }
}

static MILL: Mutex<Option<Box<dyn Mill>>> = Mutex::new(None);

/// From now on ask this one whenever there is a lot to do. Or nobody.
pub fn hire(m: Option<Box<dyn Mill>>) {
    *MILL.lock().unwrap_or_else(PoisonError::into_inner) = m;
}

/// Fewer beads aren't worth the trip.
const FEW: usize = 1500;
/// How many ticks go by before the slower way gets another chance.
const AGAIN: u32 = 300;

/// Who has been how fast lately, in microseconds per bead: the processor and the mill.
#[derive(Default)]
pub(super) struct Pace {
    us: [f32; 2],
    next: u32,
}

impl Pace {
    /// Should the mill do it this time?
    fn pick(&mut self, n: usize, tick: u32) -> bool {
        let [cpu, mill] = self.us;
        if mill == 0.0 || cpu == 0.0 {
            // Learn about both while there isn't too much of it yet.
            return mill == 0.0 || n > FEW * 8;
        }
        let best = mill < cpu;
        // Things change: more beads, a warmer card, other programs. But no hiccups just to find out.
        let slow = self.us[!best as usize].max(cpu.max(mill)) * n as f32;
        if tick.wrapping_sub(self.next) < 1 << 31 && slow < 6000.0 {
            self.next = tick.wrapping_add(AGAIN);
            return !best;
        }
        best
    }

    pub(super) fn note(&mut self, mill: bool, us: f32, n: usize) {
        let (old, new) = (&mut self.us[mill as usize], us / n.max(1) as f32);
        *old = if *old == 0.0 { new } else { *old + (new - *old) * 0.3 };
    }
}

impl Fluid {
    /// Let the mill do this tick. False if the processor should.
    pub(super) fn milled(&mut self, w: &World, flows: &[Flow], dt: f32) -> bool {
        if self.run.len() < FEW {
            return false;
        }
        let mut mill = MILL.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(m) = mill.as_mut() else { return false };
        if !m.greedy() && !self.pace.pick(self.run.len(), self.tick) {
            return false;
        }
        let t = now_us();
        let (mut job, mut back) = (std::mem::take(&mut self.job), std::mem::take(&mut self.back));
        self.pack(w, flows, dt, &mut job);
        let ok = m.turn(&job, &mut back) && back.grains.len() == self.beads.len();
        if ok {
            self.unpack(&job, &back);
            self.sift_by(flows, w.gravity, |s, i, f| s.around(&job, i, f));
            self.pace.note(true, (now_us() - t) as f32, self.run.len());
        } else {
            // It won't get better.
            *mill = None;
        }
        (self.job, self.back) = (job, back);
        ok
    }

    fn pack(&mut self, w: &World, flows: &[Flow], dt: f32, job: &mut Job) {
        job.grains.clear();
        job.grains.extend(self.beads.iter().map(|b| Grain { p: b.p, v: b.v, hold: b.hold as u32, met: NONE, c: b.c, heat: b.heat, k: b.k as u32, age: b.age, rho: b.rho, near: b.near }));
        job.run.clone_from(&self.run);
        job.flows.clear();
        job.flows.extend_from_slice(flows);
        job.start.clone_from(&self.start);
        (job.cols, job.top, job.end) = (self.cols, self.top, self.end);
        (job.gravity, job.h, job.tick) = (w.gravity, dt / SUB as f32, self.tick);
        let mut area = Aabb::around(self.beads[self.run[0] as usize].p, 0.0);
        for &i in &self.run {
            let b = &self.beads[i as usize];
            area = Aabb { lo: area.lo.min(b.p), hi: area.hi.max(b.p) };
        }
        // Where they may end up counts too, or they'd find no walls there.
        let area = area.grow(TRIP);

        // Everything solid within reach, in the same order in which the processor would find it.
        job.stones.clear();
        job.poses.clear();
        let mut slots: std::collections::HashMap<u32, u32> = std::collections::HashMap::new();
        for g in [&w.rest, &w.live] {
            g.query(&area.grow(AWAY), |e| {
                let (sh, b) = (&w.shapes[e.shape as usize], &w.bodies[e.body as usize]);
                if !sh.alive || !b.alive || sh.body != e.body || b.ghost {
                    return;
                }
                let slot = *slots.entry(e.body).or_insert_with(|| {
                    for s in 0..SUB {
                        let q = if b.awake && b.movable() { pose(b, s, dt) } else { Pose { xf: b.xf(), v: V2::ZERO, w: 0.0 } };
                        job.poses.push(Stand { p: q.xf.p, q: v2(q.xf.q.c, q.xf.q.s), v: q.v, w: q.w, spare: 0.0 });
                    }
                    (job.poses.len() / SUB - 1) as u32
                });
                let flags = if b.movable() { MOVES } else { 0 } | if b.is_static { STATIC } else { 0 } | if b.wading { WADES } else { 0 };
                job.stones.push(Stone { v: sh.poly.v, nrm: sh.poly.nrm, bounds: e.b, radius: sh.poly.radius, belt: sh.belt, n: sh.poly.n as u32, body: e.body, slot, flags, spare: [0; 2] });
            });
        }
        // Count, add up, hand out.
        job.yards = ((self.cols as f32 * CELL / YARD) as i32 + 1, (self.rows as f32 * CELL / YARD) as i32 + 1);
        let (cols, rows) = job.yards;
        let yards = |s: &Stone| {
            let b = s.bounds.grow(AWAY);
            let at = |v: f32, m: i32| ((v / YARD) as i32).clamp(0, m - 1);
            // Only where there is liquid.
            let (x0, x1) = (at(b.lo.x.max(area.lo.x), cols), at(b.hi.x.min(area.hi.x), cols));
            let (y0, y1) = (at(b.lo.y.max(area.lo.y), rows), at(b.hi.y.min(area.hi.y), rows));
            (y0..=y1).flat_map(move |y| (x0..=x1).map(move |x| (y * cols + x) as usize))
        };
        let n = (cols * rows) as usize;
        job.stones_in.clear();
        job.stones_in.resize(n + 1, 0);
        for s in &job.stones {
            for y in yards(s) {
                job.stones_in[y + 1] += 1;
            }
        }
        for y in 0..n {
            job.stones_in[y + 1] += job.stones_in[y];
        }
        let mut next: Vec<u32> = job.stones_in[..n].to_vec();
        let all = job.stones_in[n] as usize;
        job.stones_in.resize(n + 1 + all, 0);
        for (i, s) in job.stones.iter().enumerate() {
            for y in yards(s) {
                job.stones_in[n + 1 + next[y] as usize] = i as u32;
                next[y] += 1;
            }
        }
    }

    /// Everybody who was near bead `i` when the tick began, in order.
    fn around(&self, job: &Job, i: usize, f: &mut dyn FnMut(usize)) {
        let p = job.grains[i].p;
        let (x, y) = self.cell_of(p);
        for y in (y - 1).max(job.top)..(y + 2).min(job.end) {
            let r = y * job.cols;
            let (a, b) = (job.start[(r + (x - 1).max(0)) as usize], job.start[(r + (x + 1).min(job.cols - 1)) as usize + 1]);
            for j in a as usize..b as usize {
                if j != i && (job.grains[j].p - p).len2() < CELL * CELL {
                    f(j);
                }
            }
        }
    }

    fn unpack(&mut self, job: &Job, back: &Answer) {
        for &i in &self.run {
            let (g, b) = (&back.grains[i as usize], &mut self.beads[i as usize]);
            (b.p, b.v, b.c, b.heat) = (g.p, g.v, g.c, g.heat);
            (b.hold, b.rho, b.near) = (g.hold.min(255) as u8, g.rho, g.near);
            if b.v.len2() > CALM * CALM && self.inside(g.p) {
                let (x, y) = self.cell_of(g.p);
                self.busy[(y * self.cols + x) as usize] = DOZE;
            }
        }
        for t in &mut self.tasks {
            t.loads.clear();
            t.touches.clear();
        }
        let mut sums = vec![Load::default(); job.poses.len() / SUB];
        for r in &back.rubs {
            let Some(l) = sums.get_mut(r.slot as usize) else { continue };
            l.j += r.j;
            l.turn += r.turn;
            l.aside += r.aside;
            for (a, b) in l.k.iter_mut().zip(r.k) {
                *a += b;
            }
            l.flow += r.flow;
            l.n += r.n;
        }
        // Even a pull of nothing counts: it says that the two are in touch.
        let mut body = vec![NONE; sums.len()];
        job.stones.iter().for_each(|s| body[s.slot as usize] = s.body);
        let mut felt = vec![false; sums.len()];
        for r in &back.rubs {
            if let Some(f) = felt.get_mut(r.slot as usize) {
                *f = true;
            }
        }
        let t = &mut self.tasks[0];
        t.loads.extend(sums.into_iter().enumerate().filter(|(i, _)| felt[*i]).map(|(i, l)| (body[i], l)));
        t.touches.extend(back.knocks.iter().map(|k| Touch { bead: k.bead, body: k.body, v: k.v }));
    }
}
