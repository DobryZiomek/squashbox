//! Joints: pins, welds, ropes, springs, sliders, wheels and the mouse grab.

use super::solver::{SBody, Soft};
use super::{Body, NONE};
use crate::math::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JKind {
    /// Two bodies share a point. With `lock` they also share an angle, which makes a weld.
    Pin,
    /// Keeps a distance between two points: rope, rod or spring.
    Dist,
    /// Travel along an axis. With `lock` it is a piston, without it is a wheel on suspension.
    Slide,
    /// Pulls body `b` towards the world point `target`.
    Mouse,
}

/// Pulls a joint towards `target` like a damped spring. `max` caps torque (Pin) or force.
#[derive(Clone, Copy, Debug)]
pub struct Spring {
    pub hz: f32,
    pub zeta: f32,
    pub target: f32,
    pub max: f32,
}

#[derive(Clone, Debug)]
pub struct Joint {
    pub kind: JKind,
    pub alive: bool,
    pub gen: u32,
    /// Body slots. `a` may be [`NONE`], meaning "the world".
    pub a: u32,
    pub b: u32,
    /// Anchors in each body's frame (a world position when the body is the world).
    pub la: V2,
    pub lb: V2,
    pub ref_ang: f32,
    pub lock: bool,
    pub limit: Option<(f32, f32)>,
    /// Target speed and the most torque or force it may use to get there.
    pub motor: Option<(f32, f32)>,
    pub spring: Option<Spring>,
    /// Shortest and longest allowed length for `Dist`.
    pub len: (f32, f32),
    /// Slide direction in `a`'s frame.
    pub axis: V2,
    /// World target for `Mouse`.
    pub target: V2,
    pub break_force: f32,
    pub break_torque: f32,
    /// Do the two bodies still collide with each other?
    pub collide: bool,
    /// Load carried during the last step.
    pub force: f32,
    pub torque: f32,
    /// Free for the game to use.
    pub tag: u32,
    pub(super) p: V2,
    pub(super) pm: f32,
    pub(super) ps: f32,
    pub(super) pl: f32,
    pub(super) pu: f32,
}

impl Joint {
    pub fn new(kind: JKind, a: u32, b: u32) -> Joint {
        Joint {
            kind,
            alive: true,
            gen: 0,
            a,
            b,
            la: V2::ZERO,
            lb: V2::ZERO,
            ref_ang: 0.0,
            lock: false,
            limit: None,
            motor: None,
            spring: None,
            len: (0.0, 0.0),
            axis: v2(1.0, 0.0),
            target: V2::ZERO,
            break_force: f32::INFINITY,
            break_torque: f32::INFINITY,
            collide: false,
            force: 0.0,
            torque: 0.0,
            tag: 0,
            p: V2::ZERO,
            pm: 0.0,
            ps: 0.0,
            pl: 0.0,
            pu: 0.0,
        }
    }

    pub fn other(&self, body: u32) -> u32 {
        if self.a == body {
            self.b
        } else {
            self.a
        }
    }
}

/// Everything the solver needs from a joint, laid out flat.
pub(super) struct SJoint {
    pub id: u32,
    kind: JKind,
    pub ia: u32,
    pub ib: u32,
    ma: f32,
    mb: f32,
    ja: f32,
    jb: f32,
    ra: V2,
    rb: V2,
    /// Centre of B minus centre of A, and relative angle, both at the start of the step.
    dc: V2,
    da: f32,
    axis: V2,
    axial: f32,
    lock: bool,
    limit: Option<(f32, f32)>,
    motor: Option<(f32, f32)>,
    spring: Option<(Soft, f32, f32)>,
    len: (f32, f32),
    pub p: V2,
    pub pm: f32,
    pub ps: f32,
    pub pl: f32,
    pub pu: f32,
}

pub(super) struct Cx {
    pub h: f32,
    pub inv_h: f32,
    pub soft: Soft,
}

/// Solve the 2x2 symmetric system [a b; b c] x = r.
#[inline(always)]
fn solve22(a: f32, b: f32, c: f32, r: V2) -> V2 {
    let det = a * c - b * b;
    let inv = if det.abs() > 1e-20 { 1.0 / det } else { 0.0 };
    v2((c * r.x - b * r.y) * inv, (a * r.y - b * r.x) * inv)
}

#[inline(always)]
fn rel_angle(a: Rot, b: Rot) -> f32 {
    let r = a.to(b);
    if r.c > 0.85 {
        // Plenty accurate for the small turns that happen within one step.
        let s2 = r.s * r.s;
        r.s * (1.0 + s2 * (1.0 / 6.0 + s2 * 0.075))
    } else {
        r.s.atan2(r.c)
    }
}

impl SJoint {
    pub fn prepare(id: u32, j: &Joint, bodies: &[Body], h: f32) -> SJoint {
        let side = |slot: u32, local: V2| -> (u32, f32, f32, V2, V2, f32, Rot) {
            if slot == NONE {
                return (0, 0.0, 0.0, V2::ZERO, local, 0.0, Rot::ID);
            }
            let b = &bodies[slot as usize];
            let (m, i) = if b.si > 0 { (b.inv_mass, b.inv_i) } else { (0.0, 0.0) };
            (b.si, m, i, b.rot.mul(local), b.pos, b.ang, b.rot)
        };
        let (ia, ma, ja, ra, ca, aa, qa) = side(j.a, j.la);
        let (ib, mb, jb, rb, cb, ab, _) = side(j.b, j.lb);
        let axial = if ja + jb > 0.0 { 1.0 / (ja + jb) } else { 0.0 };
        let mut s = SJoint {
            id,
            kind: j.kind,
            ia,
            ib,
            ma,
            mb,
            ja,
            jb,
            ra,
            rb,
            dc: if j.kind == JKind::Mouse { cb - j.target } else { cb - ca },
            da: ab - aa - j.ref_ang,
            axis: qa.mul(j.axis),
            axial,
            lock: j.lock,
            limit: j.limit,
            motor: j.motor,
            spring: j.spring.map(|s| (Soft::new(s.hz, s.zeta, h), s.target, s.max)),
            len: j.len,
            p: j.p,
            pm: if j.motor.is_some() { j.pm } else { 0.0 },
            ps: if j.spring.is_some() { j.ps } else { 0.0 },
            pl: j.pl,
            pu: j.pu,
        };
        // A welded pin stores its angle impulse in `pl`, so only clear what is truly unused.
        if j.kind != JKind::Dist && j.limit.is_none() && !(j.kind == JKind::Pin && j.lock) {
            s.pl = 0.0;
            s.pu = 0.0;
        }
        s
    }

    #[inline(always)]
    fn kick(&self, b: &mut [SBody], p: V2, la: f32, lb: f32) {
        let a = &mut b[self.ia as usize];
        a.v -= p * self.ma;
        a.w -= self.ja * la;
        let bb = &mut b[self.ib as usize];
        bb.v += p * self.mb;
        bb.w += self.jb * lb;
    }

    pub fn warm(&self, b: &mut [SBody]) {
        let (qa, qb) = (b[self.ia as usize].dq, b[self.ib as usize].dq);
        let (ra, rb) = (qa.mul(self.ra), qb.mul(self.rb));
        match self.kind {
            JKind::Pin | JKind::Mouse => {
                let l = self.pm + self.ps + self.pl - self.pu;
                self.kick(b, self.p, ra.cross(self.p) + l, rb.cross(self.p) + l);
            }
            JKind::Dist => {
                let n = self.dist_axis(b, ra, rb).0;
                let p = n * (self.p.x + self.ps + self.pl - self.pu);
                self.kick(b, p, ra.cross(p), rb.cross(p));
            }
            JKind::Slide => {
                let (d, ax) = self.slide_frame(b, ra, rb);
                let perp = ax.perp();
                let axial = self.ps + self.pl - self.pu + if self.lock { self.pm } else { 0.0 };
                let p = ax * axial + perp * self.p.x;
                let l = self.p.y + if self.lock { 0.0 } else { self.pm };
                self.kick(b, p, (d + ra).cross(p) + l, rb.cross(p) + l);
            }
        }
    }

    #[inline(always)]
    fn gap(&self, b: &[SBody], ra: V2, rb: V2) -> V2 {
        b[self.ib as usize].dp - b[self.ia as usize].dp + rb - ra + self.dc
    }

    #[inline(always)]
    fn dist_axis(&self, b: &[SBody], ra: V2, rb: V2) -> (V2, f32) {
        self.gap(b, ra, rb).norm_len()
    }

    #[inline(always)]
    fn slide_frame(&self, b: &[SBody], ra: V2, rb: V2) -> (V2, V2) {
        (self.gap(b, ra, rb), b[self.ia as usize].dq.mul(self.axis))
    }

    /// One-sided constraint on an angle or length: keep `c` at or above zero.
    #[inline(always)]
    fn one_sided(c: f32, speed: f32, mass: f32, acc: &mut f32, cx: &Cx, bias_on: bool) -> f32 {
        let (bias, ms, is) = if c > 0.0 {
            (c * cx.inv_h, 1.0, 0.0)
        } else if bias_on {
            (cx.soft.rate * c, cx.soft.mass, cx.soft.imp)
        } else {
            (0.0, 1.0, 0.0)
        };
        let new = (*acc - mass * ms * (speed + bias) - is * *acc).max(0.0);
        let d = new - *acc;
        *acc = new;
        d
    }

    pub fn solve(&mut self, b: &mut [SBody], cx: &Cx, bias_on: bool) {
        match self.kind {
            JKind::Pin => self.solve_pin(b, cx, bias_on),
            JKind::Dist => self.solve_dist(b, cx, bias_on),
            JKind::Slide => self.solve_slide(b, cx, bias_on),
            JKind::Mouse => self.solve_mouse(b, cx),
        }
    }

    /// Angular spring, motor, limits and lock shared by pins and wheels.
    fn solve_angular(&mut self, b: &mut [SBody], cx: &Cx, bias_on: bool) {
        if self.axial == 0.0 {
            return;
        }
        let (a, bb) = (b[self.ia as usize], b[self.ib as usize]);
        let (mut wa, mut wb) = (a.w, bb.w);
        let needs_angle = self.spring.is_some() || self.limit.is_some() || self.lock;
        let ang = if needs_angle { self.da + rel_angle(a.dq, bb.dq) } else { 0.0 };
        if let Some((s, target, max)) = self.spring {
            let d = -self.axial * s.mass * (wb - wa + s.rate * (ang - target)) - s.imp * self.ps;
            let lim = max * cx.h;
            let new = (self.ps + d).clamp(-lim, lim);
            let d = new - self.ps;
            self.ps = new;
            wa -= self.ja * d;
            wb += self.jb * d;
        }
        if let Some((speed, max)) = self.motor {
            let lim = max * cx.h;
            let new = (self.pm - self.axial * (wb - wa - speed)).clamp(-lim, lim);
            let d = new - self.pm;
            self.pm = new;
            wa -= self.ja * d;
            wb += self.jb * d;
        }
        if self.lock {
            let (bias, ms, is) = if bias_on { (cx.soft.rate * ang, cx.soft.mass, cx.soft.imp) } else { (0.0, 1.0, 0.0) };
            let d = -self.axial * ms * (wb - wa + bias) - is * self.pl;
            self.pl += d;
            wa -= self.ja * d;
            wb += self.jb * d;
        } else if let Some((lo, hi)) = self.limit {
            let d = Self::one_sided(ang - lo, wb - wa, self.axial, &mut self.pl, cx, bias_on);
            wa -= self.ja * d;
            wb += self.jb * d;
            let d = Self::one_sided(hi - ang, wa - wb, self.axial, &mut self.pu, cx, bias_on);
            wa += self.ja * d;
            wb -= self.jb * d;
        }
        b[self.ia as usize].w = wa;
        b[self.ib as usize].w = wb;
    }

    fn solve_pin(&mut self, b: &mut [SBody], cx: &Cx, bias_on: bool) {
        self.solve_angular(b, cx, bias_on);
        let (mut a, mut c) = (b[self.ia as usize], b[self.ib as usize]);
        let (ra, rb) = (a.dq.mul(self.ra), c.dq.mul(self.rb));
        let cdot = c.v + rb.perp() * c.w - a.v - ra.perp() * a.w;
        let (bias, ms, is) = if bias_on {
            ((c.dp - a.dp + rb - ra + self.dc) * cx.soft.rate, cx.soft.mass, cx.soft.imp)
        } else {
            (V2::ZERO, 1.0, 0.0)
        };
        let m = self.ma + self.mb;
        let k11 = m + ra.y * ra.y * self.ja + rb.y * rb.y * self.jb;
        let k12 = -ra.x * ra.y * self.ja - rb.x * rb.y * self.jb;
        let k22 = m + ra.x * ra.x * self.ja + rb.x * rb.x * self.jb;
        let p = -(solve22(k11, k12, k22, cdot + bias) * ms) - self.p * is;
        self.p += p;
        a.v -= p * self.ma;
        a.w -= self.ja * ra.cross(p);
        c.v += p * self.mb;
        c.w += self.jb * rb.cross(p);
        b[self.ia as usize] = a;
        b[self.ib as usize] = c;
    }

    fn solve_dist(&mut self, b: &mut [SBody], cx: &Cx, bias_on: bool) {
        let (mut a, mut c) = (b[self.ia as usize], b[self.ib as usize]);
        let (ra, rb) = (a.dq.mul(self.ra), c.dq.mul(self.rb));
        let (n, l) = self.dist_axis(b, ra, rb);
        if l == 0.0 {
            return;
        }
        let (ca, cb) = (ra.cross(n), rb.cross(n));
        let k = self.ma + self.mb + self.ja * ca * ca + self.jb * cb * cb;
        if k <= 0.0 {
            return;
        }
        let mass = 1.0 / k;
        let mut speed = (c.v + rb.perp() * c.w - a.v - ra.perp() * a.w).dot(n);
        let mut total = 0.0;
        let (lo, hi) = self.len;
        if let Some((s, target, max)) = self.spring {
            let d = -mass * s.mass * (speed + s.rate * (l - target)) - s.imp * self.ps;
            let lim = max * cx.h;
            let new = (self.ps + d).clamp(-lim, lim);
            total += new - self.ps;
            speed += k * (new - self.ps);
            self.ps = new;
        }
        if hi - lo < 1e-3 {
            let (bias, ms, is) = if bias_on { (cx.soft.rate * (l - lo), cx.soft.mass, cx.soft.imp) } else { (0.0, 1.0, 0.0) };
            let d = -mass * ms * (speed + bias) - is * self.p.x;
            self.p.x += d;
            total += d;
        } else {
            let d = Self::one_sided(l - lo, speed, mass, &mut self.pl, cx, bias_on);
            total += d;
            speed += k * d;
            let d = Self::one_sided(hi - l, -speed, mass, &mut self.pu, cx, bias_on);
            total -= d;
        }
        let p = n * total;
        a.v -= p * self.ma;
        a.w -= self.ja * ca * total;
        c.v += p * self.mb;
        c.w += self.jb * cb * total;
        b[self.ia as usize] = a;
        b[self.ib as usize] = c;
    }

    fn solve_slide(&mut self, b: &mut [SBody], cx: &Cx, bias_on: bool) {
        if !self.lock {
            // A wheel: the motor turns it, the spring is suspension along the axis.
            if let (Some((speed, max)), true) = (self.motor, self.axial > 0.0) {
                let (wa, wb) = (b[self.ia as usize].w, b[self.ib as usize].w);
                let lim = max * cx.h;
                let new = (self.pm - self.axial * (wb - wa - speed)).clamp(-lim, lim);
                let d = new - self.pm;
                self.pm = new;
                b[self.ia as usize].w -= self.ja * d;
                b[self.ib as usize].w += self.jb * d;
            }
        }
        let (mut a, mut c) = (b[self.ia as usize], b[self.ib as usize]);
        let (ra, rb) = (a.dq.mul(self.ra), c.dq.mul(self.rb));
        let (d, ax) = self.slide_frame(b, ra, rb);
        let travel = ax.dot(d);
        let (a1, a2) = ((d + ra).cross(ax), rb.cross(ax));
        let k = self.ma + self.mb + self.ja * a1 * a1 + self.jb * a2 * a2;
        let mass = if k > 0.0 { 1.0 / k } else { 0.0 };
        let apply = |a: &mut SBody, c: &mut SBody, i: f32| {
            a.v -= ax * (i * self.ma);
            a.w -= self.ja * i * a1;
            c.v += ax * (i * self.mb);
            c.w += self.jb * i * a2;
        };
        let speed = |a: &SBody, c: &SBody| ax.dot(c.v - a.v) + a2 * c.w - a1 * a.w;
        if let Some((s, target, max)) = self.spring {
            let i = -mass * s.mass * (speed(&a, &c) + s.rate * (travel - target)) - s.imp * self.ps;
            let lim = max * cx.h;
            let new = (self.ps + i).clamp(-lim, lim);
            apply(&mut a, &mut c, new - self.ps);
            self.ps = new;
        }
        if let (Some((want, max)), true) = (self.motor, self.lock) {
            let lim = max * cx.h;
            let new = (self.pm - mass * (speed(&a, &c) - want)).clamp(-lim, lim);
            apply(&mut a, &mut c, new - self.pm);
            self.pm = new;
        }
        if let Some((lo, hi)) = self.limit {
            let i = Self::one_sided(travel - lo, speed(&a, &c), mass, &mut self.pl, cx, bias_on);
            apply(&mut a, &mut c, i);
            let i = Self::one_sided(hi - travel, -speed(&a, &c), mass, &mut self.pu, cx, bias_on);
            apply(&mut a, &mut c, -i);
        }
        // Stay on the rail, and keep the angle too when locked.
        let perp = ax.perp();
        let (s1, s2) = ((d + ra).cross(perp), rb.cross(perp));
        let cx_lin = perp.dot(c.v - a.v) + s2 * c.w - s1 * a.w;
        let k11 = self.ma + self.mb + self.ja * s1 * s1 + self.jb * s2 * s2;
        let (ms, is) = if bias_on { (cx.soft.mass, cx.soft.imp) } else { (1.0, 0.0) };
        let i = if self.lock {
            let k12 = self.ja * s1 + self.jb * s2;
            let k22 = if self.ja + self.jb > 0.0 { self.ja + self.jb } else { 1.0 };
            let bias = if bias_on { v2(perp.dot(d), self.da + rel_angle(a.dq, c.dq)) * cx.soft.rate } else { V2::ZERO };
            -(solve22(k11, k12, k22, v2(cx_lin, c.w - a.w) + bias) * ms) - self.p * is
        } else {
            let bias = if bias_on { perp.dot(d) * cx.soft.rate } else { 0.0 };
            v2(if k11 > 0.0 { -(cx_lin + bias) * ms / k11 - self.p.x * is } else { 0.0 }, 0.0)
        };
        self.p += i;
        a.v -= perp * (i.x * self.ma);
        a.w -= self.ja * (i.x * s1 + i.y);
        c.v += perp * (i.x * self.mb);
        c.w += self.jb * (i.x * s2 + i.y);
        b[self.ia as usize] = a;
        b[self.ib as usize] = c;
    }

    fn solve_mouse(&mut self, b: &mut [SBody], cx: &Cx) {
        let Some((s, _, max)) = self.spring else { return };
        let mut c = b[self.ib as usize];
        let rb = c.dq.mul(self.rb);
        let err = c.dp + rb + self.dc;
        let cdot = c.v + rb.perp() * c.w;
        let k11 = self.mb + self.jb * rb.y * rb.y;
        let k12 = -self.jb * rb.x * rb.y;
        let k22 = self.mb + self.jb * rb.x * rb.x;
        let p = -(solve22(k11, k12, k22, cdot + err * s.rate) * s.mass) - self.p * s.imp;
        let new = (self.p + p).clamp_len(max * cx.h);
        let p = new - self.p;
        self.p = new;
        c.v += p * self.mb;
        c.w += self.jb * rb.cross(p);
        b[self.ib as usize] = c;
    }

    /// Force and torque carried, from the impulses of the final substep.
    pub fn load(&self, inv_h: f32) -> (f32, f32) {
        match self.kind {
            JKind::Pin => (self.p.len() * inv_h, (self.pl - self.pu + self.ps).abs() * inv_h),
            JKind::Dist => ((self.p.x + self.ps + self.pl - self.pu).abs() * inv_h, 0.0),
            JKind::Slide => (self.p.x.abs().max((self.pl - self.pu + self.ps).abs()) * inv_h, self.p.y.abs() * inv_h),
            JKind::Mouse => (self.p.len() * inv_h, 0.0),
        }
    }
}
