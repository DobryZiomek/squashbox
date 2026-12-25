//! The constraint solver: soft constraints with sub-stepping ("TGS soft").
//!
//! Contacts are graph-coloured so that no two in a batch touch the same body. That lets us solve
//! eight at a time with SIMD and no write conflicts.

use super::joint::{Cx, SJoint};
use super::press::{Press, Wet};
use super::wide::{Arr, Wide};
use super::{Body, Contact, Joint, NONE};
use crate::math::*;

/// Hot per-body solver state. Exactly one AVX register wide.
#[derive(Clone, Copy, Debug, Default)]
#[repr(C, align(32))]
pub struct SBody {
    pub v: V2,
    pub w: f32,
    pad: f32,
    /// Movement since the start of the step.
    pub dp: V2,
    pub dq: Rot,
}

/// Per-body data only needed when integrating.
#[derive(Clone, Copy, Default)]
struct SExt {
    acc: V2,
    aw: f32,
    lin: f32,
    ang: f32,
    k: f32,
    d: f32,
    tmax: f32,
    err: f32,
    turned: f32,
}

/// Constraint softness: behaves like a spring with this frequency, but never blows up.
#[derive(Clone, Copy, Debug)]
pub struct Soft {
    pub rate: f32,
    pub mass: f32,
    pub imp: f32,
}

impl Soft {
    pub fn new(hz: f32, zeta: f32, h: f32) -> Soft {
        if hz <= 0.0 {
            return Soft { rate: 0.0, mass: 1.0, imp: 0.0 };
        }
        let omega = std::f32::consts::TAU * hz;
        let a1 = 2.0 * zeta + h * omega;
        let a2 = h * omega * a1;
        let a3 = 1.0 / (1.0 + a2);
        Soft { rate: omega / a1, mass: a2 * a3, imp: a3 }
    }
}

type L = [f32; 8];
const Z: L = [0.0; 8];

#[derive(Clone, Copy)]
#[repr(C, align(32))]
struct PointW {
    rax: L,
    ray: L,
    rbx: L,
    rby: L,
    sep: L,
    nm: L,
    tm: L,
    pn: L,
    pt: L,
    top: L,
    tot: L,
    vn0: L,
}

/// Eight contacts solved side by side.
#[derive(Clone, Copy)]
#[repr(C, align(32))]
struct ContactW {
    ia: [u32; 8],
    ib: [u32; 8],
    ma: L,
    mb: L,
    ja: L,
    jb: L,
    nx: L,
    ny: L,
    fric: L,
    tsp: L,
    rest: L,
    rate: L,
    mass: L,
    imp: L,
    p: [PointW; 2],
}

const P0: PointW =
    PointW { rax: Z, ray: Z, rbx: Z, rby: Z, sep: Z, nm: Z, tm: Z, pn: Z, pt: Z, top: Z, tot: Z, vn0: Z };
const C0: ContactW = ContactW {
    ia: [0; 8],
    ib: [0; 8],
    ma: Z,
    mb: Z,
    ja: Z,
    jb: Z,
    nx: Z,
    ny: Z,
    fric: Z,
    tsp: Z,
    rest: Z,
    rate: Z,
    mass: Z,
    imp: Z,
    p: [P0; 2],
};

/// Colours 0..DYN are for dynamic pairs, the rest for contacts with immovable things. Solving
/// those last keeps piles from sinking into the floor.
const COLORS: usize = 32;
const DYN: u32 = 22;
pub const SUBSTEPS: usize = 4;
/// Overlap is pushed out no faster than this (pixels per second).
const MAX_PUSH: f32 = 3.0 * M;
const RESTITUTION_SPEED: f32 = 1.0 * M;
/// Nothing turns further than this in one substep. Beyond it joints and contacts push the wrong way,
/// and every correction makes it worse: tangled parts of a big explosion would spin up forever.
const MAX_TURN: f32 = 0.25 * std::f32::consts::PI;
/// Speed limit in pixels per second. Faster things would only jump through walls.
const MAX_SPEED: f32 = 250.0 * M;

#[derive(Default)]
pub struct Solver {
    pub b: Vec<SBody>,
    ext: Vec<SExt>,
    wide: Vec<ContactW>,
    /// Which contact sits in each lane of `wide`.
    lanes: Vec<u32>,
    lists: Vec<Vec<u32>>,
    masks: Vec<u32>,
    joints: Vec<SJoint>,
    wets: Vec<Wet>,
}

#[derive(Clone, Copy)]
struct Pass {
    inv_h: f32,
    bias_on: bool,
}

#[inline(always)]
unsafe fn warm_lanes<W: Wide>(cs: &[ContactW], b: *mut SBody) {
    for c in cs {
        let mut o = 0;
        while o < 8 {
            macro_rules! ld {
                ($e:expr) => {
                    W::load($e.as_ptr().add(o))
                };
            }
            let (ia, ib) = (c.ia.as_ptr().add(o), c.ib.as_ptr().add(o));
            let [mut avx, mut avy, mut aw, ..] = W::gather(b, ia);
            let [mut bvx, mut bvy, mut bw, ..] = W::gather(b, ib);
            let (nx, ny) = (ld!(c.nx), ld!(c.ny));
            let (ma, mb, ja, jb) = (ld!(c.ma), ld!(c.mb), ld!(c.ja), ld!(c.jb));
            for p in &c.p {
                let (pn, pt) = (ld!(p.pn), ld!(p.pt));
                // Tangent is the normal turned a quarter: (-ny, nx).
                let px = ny.fnma(pt, nx.mul(pn));
                let py = nx.fma(pt, ny.mul(pn));
                let (rax, ray, rbx, rby) = (ld!(p.rax), ld!(p.ray), ld!(p.rbx), ld!(p.rby));
                avx = ma.fnma(px, avx);
                avy = ma.fnma(py, avy);
                aw = ja.fnma(ray.fnma(px, rax.mul(py)), aw);
                bvx = mb.fma(px, bvx);
                bvy = mb.fma(py, bvy);
                bw = jb.fma(rby.fnma(px, rbx.mul(py)), bw);
            }
            W::scatter(b, ia, avx, avy, aw);
            W::scatter(b, ib, bvx, bvy, bw);
            o += W::N;
        }
    }
}

#[inline(always)]
unsafe fn solve_lanes<W: Wide>(cs: &mut [ContactW], b: *mut SBody, pass: Pass) {
    let zero = W::splat(0.0);
    let one = W::splat(1.0);
    let inv_h = W::splat(pass.inv_h);
    let max_push = W::splat(-MAX_PUSH);
    for c in cs {
        let mut o = 0;
        while o < 8 {
            macro_rules! ld {
                ($e:expr) => {
                    W::load($e.as_ptr().add(o))
                };
            }
            let (ia, ib) = (c.ia.as_ptr().add(o), c.ib.as_ptr().add(o));
            let [mut avx, mut avy, mut aw, _, adx, ady, ac, asn] = W::gather(b, ia);
            let [mut bvx, mut bvy, mut bw, _, bdx, bdy, bc, bsn] = W::gather(b, ib);
            let (nx, ny) = (ld!(c.nx), ld!(c.ny));
            let (ma, mb, ja, jb) = (ld!(c.ma), ld!(c.mb), ld!(c.ja), ld!(c.jb));
            let (dpx, dpy) = (bdx.sub(adx), bdy.sub(ady));
            let (rate, mass, imp) = if pass.bias_on { (ld!(c.rate), ld!(c.mass), ld!(c.imp)) } else { (zero, one, zero) };

            // Keep apart.
            for p in &mut c.p {
                let (rax, ray, rbx, rby) = (ld!(p.rax), ld!(p.ray), ld!(p.rbx), ld!(p.rby));
                // Current separation, with the anchors turned along with their bodies.
                let gx = dpx.add(bsn.fnma(rby, bc.mul(rbx))).sub(asn.fnma(ray, ac.mul(rax)));
                let gy = dpy.add(bsn.fma(rbx, bc.mul(rby))).sub(asn.fma(rax, ac.mul(ray)));
                let s = gx.fma(nx, gy.fma(ny, ld!(p.sep)));
                let bias = s.pos(s.mul(inv_h), rate.mul(s).max(max_push));
                let ms = s.pos(one, mass);
                let is = s.pos(zero, imp);
                let dvx = bw.fnma(rby, bvx).sub(aw.fnma(ray, avx));
                let dvy = bw.fma(rbx, bvy).sub(aw.fma(rax, avy));
                let vn = dvx.fma(nx, dvy.mul(ny));
                let pn = ld!(p.pn);
                let raw = ld!(p.nm).mul(ms).fnma(vn.add(bias), is.fnma(pn, pn));
                let new = raw.max(zero);
                let d = new.sub(pn);
                new.store(p.pn.as_mut_ptr().add(o));
                ld!(p.top).max(new).store(p.top.as_mut_ptr().add(o));
                if !pass.bias_on {
                    ld!(p.tot).add(new).store(p.tot.as_mut_ptr().add(o));
                }
                let (px, py) = (d.mul(nx), d.mul(ny));
                avx = ma.fnma(px, avx);
                avy = ma.fnma(py, avy);
                aw = ja.fnma(ray.fnma(px, rax.mul(py)), aw);
                bvx = mb.fma(px, bvx);
                bvy = mb.fma(py, bvy);
                bw = jb.fma(rby.fnma(px, rbx.mul(py)), bw);
            }

            // Friction, plus the belt speed of conveyors.
            let (fric, tsp) = (ld!(c.fric), ld!(c.tsp));
            for p in &mut c.p {
                let (rax, ray, rbx, rby) = (ld!(p.rax), ld!(p.ray), ld!(p.rbx), ld!(p.rby));
                let dvx = bw.fnma(rby, bvx).sub(aw.fnma(ray, avx));
                let dvy = bw.fma(rbx, bvy).sub(aw.fma(rax, avy));
                let vt = nx.fma(dvy, zero.sub(ny.mul(dvx))).sub(tsp);
                let pt = ld!(p.pt);
                let lim = fric.mul(ld!(p.pn));
                let new = ld!(p.tm).fnma(vt, pt).min(lim).max(zero.sub(lim));
                let d = new.sub(pt);
                new.store(p.pt.as_mut_ptr().add(o));
                let (px, py) = (zero.sub(d.mul(ny)), d.mul(nx));
                avx = ma.fnma(px, avx);
                avy = ma.fnma(py, avy);
                aw = ja.fnma(ray.fnma(px, rax.mul(py)), aw);
                bvx = mb.fma(px, bvx);
                bvy = mb.fma(py, bvy);
                bw = jb.fma(rby.fnma(px, rbx.mul(py)), bw);
            }
            W::scatter(b, ia, avx, avy, aw);
            W::scatter(b, ib, bvx, bvy, bw);
            o += W::N;
        }
    }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,fma")]
unsafe fn warm_avx2(cs: &[ContactW], b: *mut SBody) {
    warm_lanes::<super::wide::x86::Avx>(cs, b)
}
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,fma")]
unsafe fn solve_avx2(cs: &mut [ContactW], b: *mut SBody, pass: Pass) {
    solve_lanes::<super::wide::x86::Avx>(cs, b, pass)
}

/// Which SIMD path is in use, for the performance overlay.
pub fn simd_name() -> &'static str {
    match simd_level() {
        2 => "AVX2",
        1 => "SSE2",
        _ => "portable",
    }
}

fn simd_level() -> u8 {
    #[cfg(target_arch = "x86_64")]
    {
        // `is_x86_feature_detected!` caches its answer, so this is just a load.
        if is_x86_feature_detected!("avx2") && is_x86_feature_detected!("fma") {
            return 2;
        }
        return 1;
    }
    #[allow(unreachable_code)]
    0
}

fn warm(cs: &[ContactW], b: &mut [SBody], level: u8) {
    // Safety: every index in `cs` was produced from `b` in `prepare`, and `level` was detected.
    unsafe {
        match level {
            #[cfg(target_arch = "x86_64")]
            2 => warm_avx2(cs, b.as_mut_ptr()),
            #[cfg(target_arch = "x86_64")]
            1 => warm_lanes::<super::wide::x86::Sse>(cs, b.as_mut_ptr()),
            _ => warm_lanes::<Arr>(cs, b.as_mut_ptr()),
        }
    }
}

fn solve(cs: &mut [ContactW], b: &mut [SBody], pass: Pass, level: u8) {
    // Safety: as in `warm`.
    unsafe {
        match level {
            #[cfg(target_arch = "x86_64")]
            2 => solve_avx2(cs, b.as_mut_ptr(), pass),
            #[cfg(target_arch = "x86_64")]
            1 => solve_lanes::<super::wide::x86::Sse>(cs, b.as_mut_ptr(), pass),
            _ => solve_lanes::<Arr>(cs, b.as_mut_ptr(), pass),
        }
    }
}

impl Solver {
    /// Advance every awake body by `dt`. `awake[k]` uses solver slot `k + 1`; slot 0 is the
    /// immovable world.
    #[allow(clippy::too_many_arguments)]
    pub fn run(&mut self, bodies: &mut [Body], awake: &[u32], contacts: &mut [Contact], joints: &mut [Joint], press: &mut [Press], gravity: V2, dt: f32) {
        let h = dt / SUBSTEPS as f32;
        let inv_h = 1.0 / h;
        let level = simd_level();
        self.gather_bodies(bodies, awake, gravity);
        self.prepare_contacts(bodies, contacts, h);

        let contact_hz = (0.25 * inv_h).min(30.0);
        let cx = Cx { h, inv_h, soft: Soft::new(2.0 * contact_hz, 2.0, h) };
        self.joints.clear();
        for (id, j) in joints.iter().enumerate() {
            if !j.alive {
                continue;
            }
            let live = |s: u32| s != NONE && bodies[s as usize].si > 0;
            if live(j.a) || live(j.b) {
                self.joints.push(SJoint::prepare(id as u32, j, bodies, h));
            }
        }
        self.wets.clear();
        for (at, p) in press.iter().enumerate() {
            let b = &bodies[p.body as usize];
            if b.si > 0 {
                self.wets.push(Wet::prepare(at, p, b, 1.0 / SUBSTEPS as f32).on(b.si));
            }
        }

        for _ in 0..SUBSTEPS {
            self.integrate_velocities(h);
            for w in &self.wets {
                w.warm(&mut self.b);
            }
            for j in &self.joints {
                j.warm(&mut self.b);
            }
            warm(&self.wide, &mut self.b, level);
            for w in &mut self.wets {
                w.solve(&mut self.b);
            }
            for j in &mut self.joints {
                j.solve(&mut self.b, &cx, true);
            }
            solve(&mut self.wide, &mut self.b, Pass { inv_h, bias_on: true }, level);
            self.integrate_positions(h);
            // Second pass without push-out: removes the energy the first one added.
            for w in &mut self.wets {
                w.solve(&mut self.b);
            }
            for j in &mut self.joints {
                j.solve(&mut self.b, &cx, false);
            }
            solve(&mut self.wide, &mut self.b, Pass { inv_h, bias_on: false }, level);
        }
        self.restitution();

        // Hand results back.
        for (w, lanes) in self.wide.iter().zip(self.lanes.chunks_exact(8)) {
            for (l, &ci) in lanes.iter().enumerate() {
                if ci == NONE {
                    continue;
                }
                let c = &mut contacts[ci as usize];
                for k in 0..c.count {
                    let (src, p) = (&w.p[k], &mut c.p[k]);
                    p.pn = src.pn[l];
                    p.pt = src.pt[l];
                    p.tot = src.tot[l];
                    p.vn0 = src.vn0[l];
                }
            }
        }
        for w in &self.wets {
            press[w.at].p = w.p;
        }
        for s in &self.joints {
            let j = &mut joints[s.id as usize];
            j.p = s.p;
            j.pm = s.pm;
            j.ps = s.ps;
            j.pl = s.pl;
            j.pu = s.pu;
            (j.force, j.torque) = s.load(inv_h);
        }
        for (k, &bi) in awake.iter().enumerate() {
            let s = &self.b[k + 1];
            let b = &mut bodies[bi as usize];
            // Contacts may have put a little on top.
            b.vel = s.v.clamp_len(MAX_SPEED);
            b.w = s.w.clamp(-MAX_TURN * inv_h, MAX_TURN * inv_h);
            b.pos += s.dp;
            b.ang += self.ext[k + 1].turned;
        }
    }

    fn gather_bodies(&mut self, bodies: &[Body], awake: &[u32], gravity: V2) {
        self.b.clear();
        self.ext.clear();
        self.b.push(SBody::default());
        self.ext.push(SExt::default());
        for &bi in awake {
            let b = &bodies[bi as usize];
            self.b.push(SBody { v: b.vel, w: b.w, ..Default::default() });
            self.ext.push(SExt {
                acc: gravity * b.grav + b.force * b.inv_mass,
                aw: b.torque * b.inv_i,
                lin: b.lin_damp,
                ang: b.ang_damp,
                k: b.drive.k * b.inv_i,
                d: b.drive.d * b.inv_i,
                tmax: b.drive.max * b.inv_i,
                err: if b.drive.k > 0.0 { wrap_ang(b.ang - b.drive.target) } else { 0.0 },
                turned: 0.0,
            });
        }
    }

    fn integrate_velocities(&mut self, h: f32) {
        let most = MAX_TURN / h;
        for (b, e) in self.b.iter_mut().zip(&self.ext).skip(1) {
            b.v = ((b.v + e.acc * h) * (1.0 / (1.0 + h * e.lin))).clamp_len(MAX_SPEED);
            b.w = ((b.w + e.aw * h) * (1.0 / (1.0 + h * e.ang))).clamp(-most, most);
            if e.k > 0.0 {
                // Muscle: an implicit angular spring to a world angle. Stable at any stiffness.
                let w = (b.w - h * e.k * (e.err + e.turned)) / (1.0 + h * e.d + h * h * e.k);
                b.w += (w - b.w).clamp(-h * e.tmax, h * e.tmax);
            }
        }
    }

    fn integrate_positions(&mut self, h: f32) {
        for (b, e) in self.b.iter_mut().zip(&mut self.ext).skip(1) {
            b.dp += b.v * h;
            let d = (b.w * h).clamp(-MAX_TURN, MAX_TURN);
            e.turned += d;
            let (c, s) = (b.dq.c - d * b.dq.s, b.dq.s + d * b.dq.c);
            let inv = 1.0 / (c * c + s * s).sqrt();
            b.dq = Rot { c: c * inv, s: s * inv };
        }
    }

    fn prepare_contacts(&mut self, bodies: &[Body], contacts: &[Contact], h: f32) {
        if self.lists.is_empty() {
            self.lists = vec![Vec::new(); COLORS];
        }
        self.masks.clear();
        self.masks.resize(self.b.len(), 0);
        for l in &mut self.lists {
            l.clear();
        }
        self.wide.clear();
        self.lanes.clear();
        let mut overflow: Vec<u32> = Vec::new();
        for (ci, c) in contacts.iter().enumerate() {
            let (ia, ib) = (bodies[c.ba as usize].si as usize, bodies[c.bb as usize].si as usize);
            let used = self.masks[ia] | self.masks[ib];
            let fixed = ia == 0 || ib == 0;
            let color = if fixed { DYN + (!(used >> DYN)).trailing_zeros() } else { (!used).trailing_zeros() };
            if color >= COLORS as u32 || (!fixed && color >= DYN) {
                overflow.push(ci as u32);
                continue;
            }
            let bit = 1u32 << color;
            if ia > 0 {
                self.masks[ia] |= bit;
            }
            if ib > 0 {
                self.masks[ib] |= bit;
            }
            self.lists[color as usize].push(ci as u32);
        }

        let hz = (0.25 / h).min(30.0);
        let soft = Soft::new(hz, 10.0, h);
        let hard = Soft::new(2.0 * hz, 10.0, h);
        let lists = std::mem::take(&mut self.lists);
        // Contacts that found no free colour each get a batch to themselves.
        let singles = overflow.chunks(1);
        for chunk in singles.chain(lists.iter().flat_map(|l| l.chunks(8))) {
            let mut w = C0;
            for (l, &ci) in chunk.iter().enumerate() {
                let c = &contacts[ci as usize];
                let (a, b) = (&bodies[c.ba as usize], &bodies[c.bb as usize]);
                w.ia[l] = a.si;
                w.ib[l] = b.si;
                let (ma, ja) = if a.si > 0 { (a.inv_mass, a.inv_i) } else { (0.0, 0.0) };
                let (mb, jb) = if b.si > 0 { (b.inv_mass, b.inv_i) } else { (0.0, 0.0) };
                let (va, wa) = if a.si > 0 { (a.vel, a.w) } else { (V2::ZERO, 0.0) };
                let (vb, wb) = if b.si > 0 { (b.vel, b.w) } else { (V2::ZERO, 0.0) };
                w.ma[l] = ma;
                w.mb[l] = mb;
                w.ja[l] = ja;
                w.jb[l] = jb;
                w.nx[l] = c.n.x;
                w.ny[l] = c.n.y;
                w.fric[l] = c.fric;
                w.tsp[l] = c.belt;
                w.rest[l] = c.rest;
                let s = if a.si == 0 || b.si == 0 { hard } else { soft };
                w.rate[l] = s.rate;
                w.mass[l] = s.mass;
                w.imp[l] = s.imp;
                let t = c.n.perp();
                for (k, p) in c.p[..c.count].iter().enumerate() {
                    let q = &mut w.p[k];
                    q.rax[l] = p.ra.x;
                    q.ray[l] = p.ra.y;
                    q.rbx[l] = p.rb.x;
                    q.rby[l] = p.rb.y;
                    q.sep[l] = p.sep - (p.rb - p.ra).dot(c.n);
                    let (na, nb) = (p.ra.cross(c.n), p.rb.cross(c.n));
                    let kn = ma + mb + ja * na * na + jb * nb * nb;
                    q.nm[l] = if kn > 0.0 { 1.0 / kn } else { 0.0 };
                    let (ta, tb) = (p.ra.cross(t), p.rb.cross(t));
                    let kt = ma + mb + ja * ta * ta + jb * tb * tb;
                    q.tm[l] = if kt > 0.0 { 1.0 / kt } else { 0.0 };
                    q.pn[l] = p.pn;
                    q.pt[l] = p.pt;
                    q.vn0[l] = (vb + p.rb.perp() * wb - va - p.ra.perp() * wa).dot(c.n);
                }
            }
            self.wide.push(w);
            for l in 0..8 {
                self.lanes.push(chunk.get(l).copied().unwrap_or(NONE));
            }
        }
        self.lists = lists;
    }

    /// Bounce. Applied once at the end so sub-stepping doesn't eat it.
    fn restitution(&mut self) {
        for c in &mut self.wide {
            for l in 0..8 {
                if c.rest[l] <= 0.0 {
                    continue;
                }
                let n = v2(c.nx[l], c.ny[l]);
                let (ia, ib) = (c.ia[l] as usize, c.ib[l] as usize);
                for p in &mut c.p {
                    if p.vn0[l] > -RESTITUTION_SPEED || p.top[l] == 0.0 {
                        continue;
                    }
                    let (ra, rb) = (v2(p.rax[l], p.ray[l]), v2(p.rbx[l], p.rby[l]));
                    let (a, b) = (self.b[ia], self.b[ib]);
                    let vn = (b.v + rb.perp() * b.w - a.v - ra.perp() * a.w).dot(n);
                    let new = (p.pn[l] - p.nm[l] * (vn + c.rest[l] * p.vn0[l])).max(0.0);
                    let d = n * (new - p.pn[l]);
                    p.tot[l] += new - p.pn[l];
                    p.pn[l] = new;
                    self.b[ia].v -= d * c.ma[l];
                    self.b[ia].w -= c.ja[l] * ra.cross(d);
                    self.b[ib].v += d * c.mb[l];
                    self.b[ib].w += c.jb[l] * rb.cross(d);
                }
            }
        }
    }
}
