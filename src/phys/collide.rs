//! Narrowphase: where exactly do two convex shapes touch?
//!
//! Separating-axis test plus edge clipping, done in shape A's local frame.

use super::shape::{Poly, MAXV};
use crate::math::*;

/// One contact point. `ra` and `rb` are offsets from each body's centre, in world axes.
#[derive(Clone, Copy, Debug, Default)]
pub struct ManifoldPoint {
    pub ra: V2,
    pub rb: V2,
    pub sep: f32,
    pub id: u16,
}

/// Up to two contact points sharing one normal that points from A to B.
#[derive(Clone, Copy, Debug, Default)]
pub struct Manifold {
    pub n: V2,
    pub count: usize,
    pub p: [ManifoldPoint; 2],
}

const TINY: f32 = 0.016;

#[inline(always)]
fn feature(a: usize, b: usize) -> u16 {
    ((a as u16) << 8) | b as u16
}

/// Collide two shapes. Points further apart than `spec` are not reported.
pub fn collide(a: &Poly, xa: Xf, b: &Poly, xb: Xf, spec: f32) -> Manifold {
    match (a.n, b.n) {
        (1, 1) => circle_circle(a, xa, b, xb, spec),
        (_, 1) => poly_circle(a, xa, b, xb, spec),
        (1, _) => {
            let mut m = poly_circle(b, xb, a, xa, spec);
            m.n = -m.n;
            for p in &mut m.p {
                std::mem::swap(&mut p.ra, &mut p.rb);
            }
            m
        }
        _ => poly_poly(a, xa, b, xb, spec),
    }
}

fn single(n: V2, at: V2, sep: f32, id: u16, xa: Xf, xb: Xf) -> Manifold {
    let mut m = Manifold { n, count: 1, ..Default::default() };
    m.p[0] = ManifoldPoint { ra: at - xa.p, rb: at - xb.p, sep, id };
    m
}

fn circle_circle(a: &Poly, xa: Xf, b: &Poly, xb: Xf, spec: f32) -> Manifold {
    let (pa, pb) = (xa.at(a.v[0]), xb.at(b.v[0]));
    let (mut n, dist) = (pb - pa).norm_len();
    if dist == 0.0 {
        n = v2(0.0, -1.0);
    }
    let sep = dist - a.radius - b.radius;
    if sep > spec {
        return Manifold::default();
    }
    let at = (pa + n * a.radius + pb - n * b.radius) * 0.5;
    single(n, at, sep, 0, xa, xb)
}

fn poly_circle(a: &Poly, xa: Xf, b: &Poly, xb: Xf, spec: f32) -> Manifold {
    let c = xa.inv(xb.at(b.v[0]));
    let radius = a.radius + b.radius;
    let (mut best, mut idx) = (f32::MIN, 0);
    for i in 0..a.n {
        let s = a.nrm[i].dot(c - a.v[i]);
        if s > best {
            best = s;
            idx = i;
        }
    }
    if best - radius > spec {
        return Manifold::default();
    }
    let (p1, p2) = (a.v[idx], a.v[(idx + 1) % a.n]);
    let corner = if (c - p1).dot(p2 - p1) < 0.0 && best > TINY {
        Some(p1)
    } else if (c - p2).dot(p1 - p2) < 0.0 && best > TINY {
        Some(p2)
    } else {
        None
    };
    let (n, sep, ca) = match corner {
        Some(p) => {
            let (n, d) = (c - p).norm_len();
            (n, d - radius, p + n * a.radius)
        }
        None => {
            let n = a.nrm[idx];
            (n, best - radius, c + n * (a.radius - best))
        }
    };
    if sep > spec {
        return Manifold::default();
    }
    let at = (ca + c - n * b.radius) * 0.5;
    single(xa.q.mul(n), xa.at(at), sep, idx as u16, xa, xb)
}

/// The edge of `a` that separates it best from `b`.
#[inline]
fn max_separation(a: &Poly, b: &Poly) -> (f32, usize) {
    let (mut best, mut idx) = (f32::MIN, 0);
    for i in 0..a.n {
        let (n, v) = (a.nrm[i], a.v[i]);
        let mut s = f32::MAX;
        for j in 0..b.n {
            let d = n.dot(b.v[j] - v);
            if d < s {
                s = d;
            }
        }
        if s > best {
            best = s;
            idx = i;
        }
    }
    (best, idx)
}

/// The edge of `p` facing most directly against `dir`.
#[inline]
fn opposing_edge(p: &Poly, dir: V2) -> usize {
    let (mut best, mut idx) = (f32::MAX, 0);
    for i in 0..p.n {
        let d = dir.dot(p.nrm[i]);
        if d < best {
            best = d;
            idx = i;
        }
    }
    idx
}

fn poly_poly(a: &Poly, xa: Xf, b: &Poly, xb: Xf, spec: f32) -> Manifold {
    // Work relative to A's first corner to keep the numbers small and precise.
    let origin = a.v[0];
    let frame = Xf { p: xa.at(origin), q: xa.q };
    let q = xa.q.to(xb.q);
    let p = frame.inv(xb.p);

    let mut la = *a;
    for i in 0..a.n {
        la.v[i] = a.v[i] - origin;
    }
    let mut lb = Poly { n: b.n, radius: b.radius, v: [V2::ZERO; MAXV], nrm: [V2::ZERO; MAXV] };
    for i in 0..b.n {
        lb.v[i] = q.mul(b.v[i]) + p;
        lb.nrm[i] = q.mul(b.nrm[i]);
    }

    let radius = a.radius + b.radius;
    let (sa, mut ea) = max_separation(&la, &lb);
    if sa > spec + radius {
        return Manifold::default();
    }
    let (sb, mut eb) = max_separation(&lb, &la);
    if sb > spec + radius {
        return Manifold::default();
    }

    let flip = sb > sa + TINY;
    if flip {
        ea = opposing_edge(&la, lb.nrm[eb]);
    } else {
        eb = opposing_edge(&lb, la.nrm[ea]);
    }

    let mut m = Manifold::default();
    if sa.max(sb) > TINY {
        // Disjoint. If the closest features are two corners, use a corner-corner normal.
        let (i1, i2) = (ea, (ea + 1) % la.n);
        let (j1, j2) = (eb, (eb + 1) % lb.n);
        let (f1, f2, d2) = segment_distance(la.v[i1], la.v[i2], lb.v[j1], lb.v[j2]);
        let corner = |f: f32| f == 0.0 || f == 1.0;
        if corner(f1) && corner(f2) {
            let i = if f1 == 0.0 { i1 } else { i2 };
            let j = if f2 == 0.0 { j1 } else { j2 };
            let dist = d2.sqrt();
            if dist > spec + radius {
                return m;
            }
            let n = (lb.v[j] - la.v[i]).norm();
            let at = (la.v[i] + n * la.radius + lb.v[j] - n * lb.radius) * 0.5;
            m.n = n;
            m.count = 1;
            m.p[0] = ManifoldPoint { ra: at, rb: V2::ZERO, sep: dist - radius, id: feature(i, j) };
        } else {
            clip(&la, &lb, ea, eb, flip, spec, &mut m);
        }
    } else {
        clip(&la, &lb, ea, eb, flip, spec, &mut m);
    }

    m.n = xa.q.mul(m.n);
    let shift = xa.p - xb.p;
    for p in &mut m.p[..m.count] {
        p.ra = xa.q.mul(p.ra + origin);
        p.rb = p.ra + shift;
    }
    m
}

fn clip(la: &Poly, lb: &Poly, ea: usize, eb: usize, flip: bool, spec: f32, m: &mut Manifold) {
    // p1 owns the reference edge, p2 the incident edge.
    let (p1, e1, p2, e2) = if flip { (lb, eb, la, ea) } else { (la, ea, lb, eb) };
    let (i11, i12) = (e1, (e1 + 1) % p1.n);
    let (i21, i22) = (e2, (e2 + 1) % p2.n);
    let n = p1.nrm[i11];
    let (v11, v12, v21, v22) = (p1.v[i11], p1.v[i12], p2.v[i21], p2.v[i22]);
    let t = n.perp();
    let upper1 = (v12 - v11).dot(t);
    // The incident edge runs the other way round.
    let (upper2, lower2) = ((v21 - v11).dot(t), (v22 - v11).dot(t));
    let span = upper2 - lower2;
    let mut lo = if lower2 < 0.0 && span > 1e-6 { v22.lerp(v21, -lower2 / span) } else { v22 };
    let mut hi = if upper2 > upper1 && span > 1e-6 { v22.lerp(v21, (upper1 - lower2) / span) } else { v21 };
    let (sl, su) = ((lo - v11).dot(n), (hi - v11).dot(n));
    lo += n * (0.5 * (p1.radius - p2.radius - sl));
    hi += n * (0.5 * (p1.radius - p2.radius - su));
    let radius = p1.radius + p2.radius;

    let mut push = |at: V2, sep: f32, id: u16| {
        if sep <= spec {
            m.p[m.count] = ManifoldPoint { ra: at, rb: V2::ZERO, sep, id };
            m.count += 1;
        }
    };
    if !flip {
        push(lo, sl - radius, feature(i11, i22));
        push(hi, su - radius, feature(i12, i21));
        m.n = n;
    } else {
        push(hi, su - radius, feature(i21, i12));
        push(lo, sl - radius, feature(i22, i11));
        m.n = -n;
    }
}

/// Closest points of two segments as fractions along each, plus squared distance.
fn segment_distance(p1: V2, q1: V2, p2: V2, q2: V2) -> (f32, f32, f32) {
    let (d1, d2, r) = (q1 - p1, q2 - p2, p1 - p2);
    let (dd1, dd2, rd1, rd2) = (d1.len2(), d2.len2(), r.dot(d1), r.dot(d2));
    if dd1 < 1e-9 || dd2 < 1e-9 {
        return (0.0, 0.0, r.len2());
    }
    let d12 = d1.dot(d2);
    let den = dd1 * dd2 - d12 * d12;
    let mut f1 = if den > 1e-9 { ((d12 * rd2 - rd1 * dd2) / den).clamp(0.0, 1.0) } else { 0.0 };
    let mut f2 = (d12 * f1 + rd2) / dd2;
    if f2 < 0.0 {
        f2 = 0.0;
        f1 = (-rd1 / dd1).clamp(0.0, 1.0);
    } else if f2 > 1.0 {
        f2 = 1.0;
        f1 = ((d12 - rd1) / dd1).clamp(0.0, 1.0);
    }
    let gap = (p1 + d1 * f1) - (p2 + d2 * f2);
    (f1, f2, gap.len2())
}
