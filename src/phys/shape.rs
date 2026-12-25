//! Convex collision shapes. Circles, capsules and polygons are all "a few points plus a radius".

use crate::math::*;

pub const MAXV: usize = 8;

#[derive(Clone, Copy, Debug)]
pub struct Poly {
    pub n: usize,
    pub radius: f32,
    pub v: [V2; MAXV],
    pub nrm: [V2; MAXV],
}

/// Mass, centre and rotational inertia about that centre.
#[derive(Clone, Copy, Debug, Default)]
pub struct MassProps {
    pub mass: f32,
    pub center: V2,
    pub inertia: f32,
}

impl Poly {
    fn blank(n: usize, radius: f32) -> Poly {
        Poly { n, radius, v: [V2::ZERO; MAXV], nrm: [V2::ZERO; MAXV] }
    }

    pub fn circle(c: V2, r: f32) -> Poly {
        let mut p = Poly::blank(1, r);
        p.v[0] = c;
        p
    }

    pub fn capsule(a: V2, b: V2, r: f32) -> Poly {
        let d = (b - a).norm();
        let mut p = Poly::blank(2, r);
        p.v[0] = a;
        p.v[1] = b;
        p.nrm[0] = v2(d.y, -d.x);
        p.nrm[1] = v2(-d.y, d.x);
        p
    }

    pub fn rect(x0: f32, y0: f32, x1: f32, y1: f32) -> Poly {
        Poly::from_ring(&[v2(x0, y0), v2(x1, y0), v2(x1, y1), v2(x0, y1)]).unwrap()
    }

    /// Build from points already in convex order (positive signed area).
    pub fn from_ring(pts: &[V2]) -> Option<Poly> {
        if pts.len() < 3 || pts.len() > MAXV {
            return None;
        }
        let mut p = Poly::blank(pts.len(), 0.0);
        for i in 0..pts.len() {
            let a = pts[i];
            let b = pts[(i + 1) % pts.len()];
            let (d, l) = (b - a).norm_len();
            if l < 1e-4 {
                return None;
            }
            p.v[i] = a;
            p.nrm[i] = v2(d.y, -d.x);
        }
        Some(p)
    }

    /// Convex hull of a point cloud, simplified to at most eight corners.
    pub fn hull(pts: &mut Vec<V2>) -> Option<Poly> {
        pts.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
        pts.dedup();
        if pts.len() < 3 {
            return None;
        }
        let mut h: Vec<V2> = Vec::with_capacity(pts.len() + 2);
        let turn = |h: &Vec<V2>, p: V2| {
            let k = h.len();
            (h[k - 1] - h[k - 2]).cross(p - h[k - 1])
        };
        for &p in pts.iter() {
            while h.len() >= 2 && turn(&h, p) <= 1e-5 {
                h.pop();
            }
            h.push(p);
        }
        let base = h.len() + 1;
        for &p in pts.iter().rev().skip(1) {
            while h.len() >= base && turn(&h, p) <= 1e-5 {
                h.pop();
            }
            h.push(p);
        }
        h.pop();
        // Drop the corner that matters least until the hull is small enough.
        while h.len() > 3 {
            let k = h.len();
            let (mut best, mut at) = (f32::MAX, 0);
            for i in 0..k {
                let a = h[(i + k - 1) % k];
                let c = h[(i + 1) % k];
                let area = (h[i] - a).cross(c - h[i]).abs() * 0.5;
                if area < best {
                    best = area;
                    at = i;
                }
            }
            if k > MAXV || best < 0.12 {
                h.remove(at);
            } else {
                break;
            }
        }
        Poly::from_ring(&h)
    }

    pub fn shift(&mut self, d: V2) {
        for v in &mut self.v[..self.n] {
            *v += d;
        }
    }

    /// The same shape flipped left to right. Reversing the order keeps the winding.
    pub fn mirrored(&self) -> Poly {
        let mut p = Poly::blank(self.n, self.radius);
        let flip = |q: V2| v2(-q.x, q.y);
        for i in 0..self.n {
            p.v[i] = flip(self.v[self.n - 1 - i]);
            p.nrm[i] = flip(self.nrm[(2 * self.n - 2 - i) % self.n]);
        }
        p
    }

    #[inline]
    pub fn aabb(&self, xf: Xf) -> Aabb {
        let p = xf.at(self.v[0]);
        let mut b = Aabb { lo: p, hi: p };
        for i in 1..self.n {
            let p = xf.at(self.v[i]);
            b.lo = b.lo.min(p);
            b.hi = b.hi.max(p);
        }
        b.grow(self.radius)
    }

    pub fn mass(&self, density: f32) -> MassProps {
        if self.n == 1 {
            let m = density * std::f32::consts::PI * self.radius * self.radius;
            return MassProps { mass: m, center: self.v[0], inertia: 0.5 * m * self.radius * self.radius };
        }
        if self.n == 2 {
            let len = (self.v[1] - self.v[0]).len();
            let w = self.radius * 2.0;
            let m = density * (len * w + std::f32::consts::PI * self.radius * self.radius);
            let l = len + self.radius;
            return MassProps { mass: m, center: (self.v[0] + self.v[1]) * 0.5, inertia: m * (l * l + w * w) / 12.0 };
        }
        let o = self.v[0];
        let (mut area, mut c, mut i) = (0.0, V2::ZERO, 0.0);
        for k in 1..self.n - 1 {
            let e1 = self.v[k] - o;
            let e2 = self.v[k + 1] - o;
            let d = e1.cross(e2);
            let tri = 0.5 * d;
            area += tri;
            c += (e1 + e2) * (tri / 3.0);
            let ix = e1.x * e1.x + e2.x * e1.x + e2.x * e2.x;
            let iy = e1.y * e1.y + e2.y * e1.y + e2.y * e2.y;
            i += (d / 12.0) * (ix + iy);
        }
        let mass = area * density;
        c *= 1.0 / area;
        MassProps { mass, center: c + o, inertia: density * i - mass * c.len2() }
    }

    /// Is a local point inside?
    pub fn has(&self, p: V2) -> bool {
        if self.n == 1 {
            return (p - self.v[0]).len2() <= self.radius * self.radius;
        }
        (0..self.n).all(|i| self.nrm[i].dot(p - self.v[i]) <= self.radius)
    }

    /// Local ray `o + d * t` for `t` in 0..1. Returns the entry fraction and normal.
    pub fn ray(&self, o: V2, d: V2) -> Option<(f32, V2)> {
        if self.n == 1 {
            let s = o - self.v[0];
            let (b, c) = (s.dot(d), s.len2() - self.radius * self.radius);
            if c <= 0.0 {
                return Some((0.0, -d.norm()));
            }
            let a = d.len2();
            let disc = b * b - a * c;
            if disc < 0.0 || a < 1e-12 {
                return None;
            }
            let t = (-b - disc.sqrt()) / a;
            return if (0.0..=1.0).contains(&t) { Some((t, (s + d * t).norm())) } else { None };
        }
        let (mut lo, mut hi, mut idx) = (0.0f32, 1.0f32, usize::MAX);
        for i in 0..self.n {
            let num = self.nrm[i].dot(self.v[i] - o) + self.radius;
            let den = self.nrm[i].dot(d);
            if den == 0.0 {
                if num < 0.0 {
                    return None;
                }
            } else if den < 0.0 && num < lo * den {
                lo = num / den;
                idx = i;
            } else if den > 0.0 && num < hi * den {
                hi = num / den;
            }
            if hi < lo {
                return None;
            }
        }
        if idx == usize::MAX {
            Some((0.0, -d.norm()))
        } else {
            Some((lo, self.nrm[idx]))
        }
    }
}
