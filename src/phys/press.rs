//! Bodies in a liquid.
//!
//! All the beads around something push on it at once, and none of them knows about the others. Simply
//! adding that up would stop a rubber duck ten times over, and fling it back with a swing it never
//! had. So the liquid says how hard it pushes a body that stays where it is, and how much less that
//! gets the more it gives way. The solver works out the rest, together with joints and contacts. That
//! way something light goes along with the stream, and a raft still carries whatever is tied to it.

use super::solver::SBody;
use super::Body;
use crate::math::*;

/// What a liquid does to one body in a step: along x, along y, and turning it.
#[derive(Clone, Copy, Debug)]
pub struct Press {
    pub body: u32,
    /// The push if the body doesn't move.
    j: [f32; 3],
    /// How much of that goes away with its speed: xx, xy, yy, xw, yw, ww.
    k: [f32; 6],
    /// What it came to in the end. A good first guess for the next step.
    pub p: [f32; 3],
}

impl Press {
    /// From a push that was felt while the body moved at `v` and turned at `w`.
    pub fn new(body: u32, j: V2, turn: f32, k: [f32; 6], v: V2, w: f32, p: [f32; 3]) -> Press {
        let more = times(&k, v, w);
        Press { body, j: [j.x + more[0], j.y + more[1], turn + more[2]], k, p }
    }
}

#[cfg(test)]
impl Press {
    /// The push on something that is held in place.
    pub fn push(&self) -> V2 {
        v2(self.j[0], self.j[1])
    }
}

#[inline]
fn times(k: &[f32; 6], v: V2, w: f32) -> [f32; 3] {
    [k[0] * v.x + k[1] * v.y + k[3] * w, k[1] * v.x + k[2] * v.y + k[4] * w, k[3] * v.x + k[4] * v.y + k[5] * w]
}

/// The same, made ready for the solver.
pub(super) struct Wet {
    /// Which `Press` this is, and which body the solver knows it by.
    pub at: usize,
    slot: usize,
    mass: f32,
    inertia: f32,
    j: [f32; 3],
    k: [f32; 6],
    /// Turns what is missing into a change of speed.
    inv: [f32; 6],
    pub p: [f32; 3],
}

impl Wet {
    /// `share` is the part of a step that one round of the solver covers.
    pub fn prepare(at: usize, p: &Press, b: &Body, share: f32) -> Wet {
        let (mass, inertia) = (1.0 / b.inv_mass.max(1e-9), 1.0 / b.inv_i.max(1e-9));
        let k = p.k.map(|k| k * share);
        // The inverse of a symmetric matrix, in double precision: turning weighs far more than moving.
        let [a, b, c, d, e, f] = [k[0] + mass, k[1], k[2] + mass, k[3], k[4], k[5] + inertia].map(|x| x as f64);
        let (x, y, z) = (c * f - e * e, d * e - b * f, b * e - c * d);
        let det = 1.0 / (a * x + b * y + d * z);
        let inv = [x, y, a * f - d * d, z, b * d - a * e, a * c - b * b].map(|x| (x * det) as f32);
        Wet { at, slot: 0, mass, inertia, j: p.j.map(|j| j * share), k, inv, p: p.p }
    }

    pub fn on(mut self, slot: u32) -> Wet {
        self.slot = slot as usize;
        self
    }

    /// Start with what it came to last time.
    #[inline]
    pub fn warm(&self, b: &mut [SBody]) {
        let b = &mut b[self.slot];
        b.v += v2(self.p[0], self.p[1]) * (1.0 / self.mass);
        b.w += self.p[2] / self.inertia;
    }

    #[inline]
    pub fn solve(&mut self, b: &mut [SBody]) {
        let b = &mut b[self.slot];
        let less = times(&self.k, b.v, b.w);
        let miss = [0, 1, 2].map(|i| self.j[i] - less[i] - self.p[i]);
        let [x, y, w] = times(&self.inv, v2(miss[0], miss[1]), miss[2]);
        b.v += v2(x, y);
        b.w += w;
        self.p[0] += x * self.mass;
        self.p[1] += y * self.mass;
        self.p[2] += w * self.inertia;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn body(mass: f32, inertia: f32) -> Body {
        let mut w = crate::phys::World::new(Aabb { lo: v2(0.0, 0.0), hi: v2(100.0, 100.0) });
        let id = w.add_body(&crate::phys::BodyDef { pos: v2(50.0, 50.0), mass, inertia, ..Default::default() });
        w.bodies[id as usize].clone()
    }

    /// A stream carries something light along at its own speed, and no faster.
    #[test]
    fn a_stream_never_overtakes_itself() {
        for (mass, inertia) in [(0.05, 0.01), (3.0, 240.0), (900.0, 4.0e6)] {
            let b = body(mass, inertia);
            // Ten beads of half a kilo, all moving at 300 to the right, some off the middle.
            let mut k = [0.0f32; 6];
            for arm in [-8.0f32, -6.0, -4.0, -2.0, 0.0, 1.0, 3.0, 5.0, 7.0, 9.0] {
                for (k, x) in k.iter_mut().zip([1.0, 0.0, 0.0, arm, 0.0, arm * arm]) {
                    *k += 0.5 * x;
                }
            }
            let j = v2(k[0] * 300.0, 0.0);
            let p = Press::new(0, j, k[3] * 300.0, k, V2::ZERO, 0.0, [0.0; 3]);
            let mut s = [SBody::default(); 2];
            for _ in 0..40 {
                let mut w = Wet::prepare(0, &p, &b, 0.25).on(1);
                for _ in 0..4 {
                    w.warm(&mut s);
                    w.solve(&mut s);
                    assert!(s[1].v.x <= 300.1, "{mass} kg: faster than the stream: {:?}", s[1].v);
                    assert!(s[1].w.abs() * 9.0 < 300.0, "{mass} kg: spins at {}", s[1].w);
                }
            }
            if mass < 10.0 {
                assert!((s[1].v.x - 300.0).abs() < 3.0, "{mass} kg: left behind: {:?}", s[1].v);
            }
        }
    }

    /// Something that is held gets all of the push, however light it is.
    #[test]
    fn what_is_held_feels_all_of_it() {
        let b = body(0.5, 5.0);
        let k = [6.0, 0.0, 6.0, 0.0, 0.0, 90.0];
        let p = Press::new(0, v2(0.0, -40.0), 0.0, k, V2::ZERO, 0.0, [0.0; 3]);
        let mut s = [SBody::default(); 2];
        let mut w = Wet::prepare(0, &p, &b, 0.25).on(1);
        for _ in 0..40 {
            w.solve(&mut s);
            // Whatever holds it takes the speed away again.
            s[1] = SBody::default();
        }
        assert!((w.p[1] + 10.0).abs() < 0.05, "{:?}", w.p);
    }
}
