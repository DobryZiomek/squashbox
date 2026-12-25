//! Still water. What floats has to lie as deep as it really would, what is under water has to weigh
//! less there, and water has to get in under a crate that lies flat on the ground. Beads are too
//! coarse for that: they leave gaps, don't get in everywhere and press harder here than there. So
//! as soon as things are calm, this finds out how high the liquid stands next to a body, and lifts
//! it by what the liquid in its place would weigh.

use super::*;

/// The area one bead takes up.
const ROOM: f32 = 16.8;
/// Width of the strips next to a body in which to look for the surface, and how high one step is.
const STRIP: f32 = 14.0;
const STEP: f32 = 8.0;
const STEPS: usize = 32;
/// A liquid this stiff holds things up by itself.
const STIFF: f32 = 0.01;
/// Beads that fall past don't press.
const FALLS: f32 = 90.0;
/// How quickly still water slows down what moves in it: the share it takes away in a second.
const DRAG: f32 = 2.0;
/// How much of the push of the beads gets into its average in a tick. The slow part of it makes way
/// for what is right. Everything quick stays between the body and the beads, so that neither gets
/// more than the other gives.
const MEND: f32 = 0.06;

/// What there is beside a body.
enum Side {
    /// Liquid, up to here, how fast it flows, how heavy and how stiff it is.
    Wet(f32, V2, f32, f32),
    Dry,
    /// Something solid, so there is no telling. A wall, or only something that floats there, too?
    Full(bool),
}

/// How a body lies in the liquid around it.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Lies {
    /// How high the surface is, averaged a little: every wave less is one tremble less.
    level: f32,
    /// Whether it is as high on both sides.
    even: f32,
    /// How fast it flows by, how heavy and how stiff it is.
    flow: V2,
    mass: f32,
    stiff: f32,
    /// 1 if things are calm and the rest is known, 0 if only the beads can tell.
    calm: f32,
    /// How many beads touch it, averaged over a while: the odd drop doesn't make anything wet.
    seen: f32,
    /// How the beads push it on average, and as of which tick.
    push: V2,
    stir: f32,
    tick: u32,
    /// How fast it goes up or down, on average.
    drift: f32,
}

/// The corners of something, with room for the most a body can have.
type Corners = Ring<128>;

/// A few points, without having to ask for memory.
struct Ring<const N: usize> {
    p: [V2; N],
    n: usize,
}

impl<const N: usize> Ring<N> {
    fn new() -> Ring<N> {
        Ring { p: [V2::ZERO; N], n: 0 }
    }
    #[inline]
    fn push(&mut self, p: V2) {
        if self.n < N {
            self.p[self.n] = p;
            self.n += 1;
        }
    }
    fn get(&self) -> &[V2] {
        &self.p[..self.n]
    }
    /// The corners of a shape, and eight for each of them where it is round.
    fn outline(&mut self, s: &Poly, xf: Xf) {
        for v in &s.v[..s.n] {
            let p = xf.at(*v);
            if s.radius > 0.0 {
                // A bit further out, as the corners of something round are cut off here.
                for (x, y) in [(1.0, 0.0), (0.707, 0.707), (0.0, 1.0), (-0.707, 0.707), (-1.0, 0.0), (-0.707, -0.707), (0.0, -1.0), (0.707, -0.707)] {
                    self.push(p + v2(x, y) * (s.radius * 1.05));
                }
            } else {
                self.push(p);
            }
        }
    }
}

impl Fluid {
    /// Make the push of the beads what it should be, for all bodies that get wet.
    pub(super) fn still(&mut self, w: &World, flows: &[Flow], all: &mut [(u32, Load)], dt: f32) {
        /// Bodies per task.
        const SOME: usize = 12;
        let n = all.len();
        let mut lies = std::mem::take(&mut self.lies);
        let (list, out, this) = (Shared(all.as_mut_ptr()), Shared(lies.as_mut_ptr()), &*self);
        par_for(n.div_ceil(SOME), &|k| {
            // Safety: the tasks share out the list, and every body is in it only once.
            for (id, l) in unsafe { list.slice(k * SOME, SOME.min(n - k * SOME)) } {
                let lies = &mut unsafe { out.slice(*id as usize, 1) }[0];
                this.lift(w, flows, *id, l, lies, dt);
            }
        });
        self.lies = lies;
    }

    /// Find out how a body lies.
    fn look(&self, w: &World, flows: &[Flow], id: u32, l: &mut Lies) {
        let b = &w.bodies[id as usize];
        let calm = (1.5 - (b.vel.len() + b.w.abs() * b.reach * 0.5) / 100.0).clamp(0.0, 1.0);
        l.calm = 0.0;
        if calm == 0.0 || w.gravity.y < 5.0 || w.gravity.x.abs() > w.gravity.y * 0.1 {
            return;
        }
        let bb = w.body_aabb(id);
        let (level, even, flow, mass, stiff) = match (self.beside(w, flows, &bb, -1.0), self.beside(w, flows, &bb, 1.0)) {
            // What is held up by one side only isn't afloat, so the lower side counts. Except for ripples.
            (Side::Wet(a, u, m, s), Side::Wet(b, v, n, t)) => {
                let d = (a - b).abs();
                (a.max(b) - (d * 0.5).min(3.0), (1.0 - d / 12.0).max(0.0), (u + v) * 0.5, (m + n) * 0.5, (s + t) * 0.5)
            }
            (Side::Wet(a, v, m, s), Side::Full(_)) | (Side::Full(_), Side::Wet(a, v, m, s)) => (a, 1.0, v, m, s),
            _ => return,
        };
        let level = if (l.level - level).abs() > 10.0 { level } else { lerp(l.level, level, 0.25) };
        *l = Lies { level, even, flow, mass, stiff, calm, ..*l };
    }

    /// Whether to expect that a body is still wet, even if no bead happens to touch it right now.
    pub(super) fn was_wet(&self, id: u32) -> bool {
        self.lies.get(id as usize).is_some_and(|l| l.seen > 0.5 && l.tick + 1 == self.tick)
    }

    /// The same for one of them.
    fn lift(&self, w: &World, flows: &[Flow], id: u32, l: &mut Load, lies: &mut Lies, dt: f32) {
        let b = &w.bodies[id as usize];
        self.look(w, flows, id, lies);
        if lies.tick + 1 < self.tick && b.awake {
            (lies.push, lies.stir, lies.seen, lies.drift) = (V2::ZERO, 0.0, 0.0, 0.0);
        }
        lies.tick = self.tick;
        if b.awake {
            lies.seen = lerp(lies.seen, l.n as f32, 0.1);
        }
        let mend = if b.awake { MEND } else { 1.0 };
        // Up and down it all counts, as even what bounces about under it holds it up.
        lies.push = lies.push.lerp(v2(l.aside, l.j.y), mend);
        lies.stir = lerp(lies.stir, l.turn, mend);
        let Lies { level, even, flow, mass, stiff, seen, calm, push, stir, .. } = *lies;
        let size = w.body_aabb(id).size();
        let edge = size.x + 2.0 * (w.body_aabb(id).hi.y - level).clamp(0.0, size.y);
        let calm = calm * (seen * GAP / (edge * SUB as f32) * 5.0 - 0.2).clamp(0.0, 1.0);
        lies.calm = calm;
        if calm == 0.0 {
            return;
        }
        let (area, mid) = self.displaced(w, id, level);
        let mass = area * (WEIGHT / ROOM) * mass;
        let lift = mass * w.gravity.y * dt;
        let arm = mid - b.pos;
        // Something stiff may well push harder than that, but never less.
        let soft = (1.0 - stiff / STIFF).max(0.0);
        let up = -lift - push.y;
        let up = up * if up > 0.0 { soft } else { 1.0 };
        let even = even * soft;
        l.j += v2(-push.x * even, up) * calm;
        l.turn += lerp(arm.cross(v2(0.0, up)), arm.cross(v2(0.0, -lift)) - stir, even) * calm;
        // Water that has to make way takes the swing out of everything.
        let slow = mass * DRAG * dt * calm;
        let heavy = slow * size.len2() / 12.0;
        let p = if b.awake { self.poses[id as usize] } else { Pose::default() };
        l.j += (flow - p.v) * slow;
        l.turn -= p.w * heavy;
        l.k[0] += slow;
        l.k[2] += slow;
        l.k[5] += heavy;
    }

    /// How much of all that is known about a body, from 0 to 1.
    pub(super) fn calm(&self, id: u32) -> f32 {
        self.lies[id as usize].calm
    }

    /// Whether a body is slowly on its way up or down, and doesn't just tremble. `pull` is what is
    /// left of its weight.
    pub(super) fn drifts(&mut self, b: &Body, id: u32, pull: f32) -> bool {
        let l = &mut self.lies[id as usize];
        l.drift = lerp(l.drift, b.vel.y, 0.1);
        l.drift * pull > 0.0 && l.drift.abs() > 0.6 && pull.abs() > b.mass * 0.2
    }

    /// How high the liquid stands on one side of a body. Whatever else floats there is in the way.
    fn beside(&self, w: &World, flows: &[Flow], bb: &Aabb, side: f32) -> Side {
        let edge = if side < 0.0 { bb.lo.x } else { bb.hi.x };
        for k in 0..8 {
            match self.stand(w, flows, edge + side * (STRIP * (k as f32 + 0.5) + 1.0), bb) {
                Side::Full(false) => {}
                found => return found,
            }
        }
        Side::Full(false)
    }

    /// How high it stands in a strip around `x`, from the underside of a body up.
    fn stand(&self, w: &World, flows: &[Flow], x: f32, bb: &Aabb) -> Side {
        // A bit further down, or there would be next to nothing beside something flat.
        let low = bb.hi.y + 3.0;
        let high = bb.size().y + 16.0;
        let step = STEP.max(high / STEPS as f32);
        let (mut count, mut top) = ([0u32; STEPS], [f32::MAX; STEPS]);
        let (mut flow, mut mass, mut stiff, mut all) = (V2::ZERO, 0.0, 0.0, 0.0);
        let (a, b) = (self.cell_of(v2(x - STRIP * 0.5 - 2.0, low - high - 2.0)), self.cell_of(v2(x + STRIP * 0.5 + 2.0, low + 2.0)));
        for y in a.1.max(self.top)..(b.1 + 1).min(self.end) {
            let r = (y * self.cols) as usize;
            for o in &self.beads[self.start[r + a.0 as usize] as usize..self.start[r + b.0 as usize + 1] as usize] {
                let k = (low - o.p.y) / step;
                if (o.p.x - x).abs() < STRIP * 0.5 && k >= 0.0 && k < STEPS as f32 && o.v.len2() < FALLS * FALLS && o.k != GONE {
                    count[k as usize] += 1;
                    top[k as usize] = top[k as usize].min(o.p.y);
                    let f = &flows[o.k as usize];
                    flow += o.v;
                    mass += f.mass;
                    stiff += f.stiff + f.stiffen * o.age;
                    all += 1.0;
                }
            }
        }
        let need = STRIP * step / ROOM * 0.35;
        let mut level = None;
        for k in 0..STEPS {
            if count[k] as f32 >= need {
                level = Some(top[k]);
            } else if k > 0 {
                // The last few on top count as well, but not a drop that jumps.
                level = level.map(|y: f32| if top[k] > y - 5.0 { y.min(top[k]) } else { y });
                break;
            }
        }
        // A wall, or something that can move?
        let by = |y: f32| w.solid_by(v2(x, y)).map(|id| !w.bodies[id as usize].movable());
        match level {
            Some(y) => match if y > bb.lo.y { by(y - RAD - 3.0) } else { None } {
                // It only ends there because something lies on it.
                Some(wall) => Side::Full(wall),
                None => Side::Wet(y - RAD, flow * (1.0 / all), mass / all, stiff / all),
            },
            None => {
                let all = [0.1, 0.5, 0.9].map(|t| by(lerp(bb.hi.y, bb.lo.y, t)));
                if all.iter().flatten().count() > 1 { Side::Full(all.contains(&Some(true))) } else { Side::Dry }
            }
        }
    }

    /// How much liquid a body keeps away from where it would stand otherwise, and the middle of that.
    /// Hollows count as well, except for what has got into them.
    fn displaced(&self, w: &World, id: u32, level: f32) -> (f32, V2) {
        let bb = w.body_aabb(id);
        if bb.hi.y <= level {
            return (0.0, w.bodies[id as usize].pos);
        }
        let xf = w.bodies[id as usize].xf();
        let mut pts = Corners::new();
        let mut solid = 0.0;
        for s in w.body_shapes(id) {
            solid += s.poly.mass(1.0).mass;
            pts.outline(&s.poly, xf);
        }
        let ring = around(&mut pts);
        let ring = ring.get();
        let whole = below(ring, f32::MIN).0;
        let (mut area, mut sum) = below(ring, level);
        if whole > solid * 1.12 + 20.0 {
            // Not full to the brim with itself. What is in there?
            let (a, b) = (self.cell_of(bb.lo - v2(2.0, 2.0)), self.cell_of(bb.hi + v2(2.0, 2.0)));
            for y in a.1.max(self.top)..(b.1 + 1).min(self.end) {
                let r = (y * self.cols) as usize;
                for o in &self.beads[self.start[r + a.0 as usize] as usize..self.start[r + b.0 as usize + 1] as usize] {
                    if o.p.y > level && o.k != GONE && inside(ring, o.p) {
                        area -= ROOM;
                        sum -= o.p * ROOM;
                    }
                }
            }
        }
        if area < 1.0 {
            return (0.0, w.bodies[id as usize].pos);
        }
        // The middle can't be anywhere else than in there.
        (area, (sum * (1.0 / area)).max(bb.lo).min(bb.hi))
    }
}

impl World {
    /// How much of a body is further down than `level`, from 0 to 1, and the middle of that part.
    pub fn below(&self, id: u32, level: f32) -> (f32, V2) {
        let xf = self.bodies[id as usize].xf();
        let (mut whole, mut area, mut sum) = (0.0, 0.0, V2::ZERO);
        for s in self.body_shapes(id) {
            let mut pts = Corners::new();
            pts.outline(&s.poly, xf);
            let ring = around(&mut pts);
            whole += below(ring.get(), f32::MIN).0;
            let (a, m) = below(ring.get(), level);
            (area, sum) = (area + a, sum + m);
        }
        if area < 1e-3 {
            return (0.0, self.bodies[id as usize].pos);
        }
        (area / whole, sum * (1.0 / area))
    }
}

/// The convex outline around some points.
fn around(pts: &mut Corners) -> Corners {
    let pts = &mut pts.p[..pts.n];
    pts.sort_unstable_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    let mut h = Corners::new();
    let mut lay = |p: V2, from: usize| {
        while h.n >= from + 2 && (h.p[h.n - 1] - h.p[h.n - 2]).cross(p - h.p[h.n - 1]) <= 1e-5 {
            h.n -= 1;
        }
        h.push(p);
        h.n
    };
    let mut n = 0;
    for &p in pts.iter() {
        n = lay(p, 0);
    }
    let from = n - 1;
    for &p in pts.iter().rev().skip(1) {
        lay(p, from);
    }
    h.n -= 1;
    h
}

fn inside(ring: &[V2], p: V2) -> bool {
    (0..ring.len()).all(|i| (ring[(i + 1) % ring.len()] - ring[i]).cross(p - ring[i]) >= 0.0)
}

/// The area of the part of an outline that lies further down than `level`, and its middle times that.
fn below(ring: &[V2], level: f32) -> (f32, V2) {
    let mut cut = Ring::<132>::new();
    for (i, &a) in ring.iter().enumerate() {
        let b = ring[(i + 1) % ring.len()];
        if a.y >= level {
            cut.push(a);
        }
        if (a.y >= level) != (b.y >= level) {
            cut.push(a.lerp(b, (level - a.y) / (b.y - a.y)));
        }
    }
    let cut = cut.get();
    let (mut area, mut sum) = (0.0, V2::ZERO);
    for k in 1..cut.len().max(2) - 1 {
        let t = (cut[k] - cut[0]).cross(cut[k + 1] - cut[0]) * 0.5;
        area += t;
        sum += (cut[0] + cut[k] + cut[k + 1]) * (t / 3.0);
    }
    (area, sum)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn half_a_box_is_half_a_box() {
        let mut pts = Corners::new();
        for (x, y) in [(10.0, 20.0), (30.0, 20.0), (30.0, 60.0), (10.0, 60.0), (20.0, 30.0), (10.0, 40.0)] {
            pts.push(v2(x, y));
        }
        let ring = around(&mut pts);
        let ring = ring.get();
        assert_eq!(ring.len(), 4, "{ring:?}");
        for (level, area, mid) in [(0.0, 800.0, 40.0), (40.0, 400.0, 50.0), (50.0, 200.0, 55.0)] {
            let (a, m) = below(ring, level);
            assert!((a - area).abs() < 0.1 && (m * (1.0 / a) - v2(20.0, mid)).len() < 0.01, "below {level}: {a}, {:?}", m * (1.0 / a));
        }
        assert_eq!(below(ring, 70.0).0, 0.0);
        assert!(inside(ring, v2(11.0, 59.0)) && !inside(ring, v2(31.0, 40.0)) && !inside(ring, v2(20.0, 19.0)));
    }
}
