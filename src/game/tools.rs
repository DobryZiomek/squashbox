//! What the player's hand can do: grab, turn, freeze, tie together, flip, slice and hand over.

use super::*;
use crate::art::folk::part::*;

#[derive(Clone, Debug)]
pub struct Grab {
    pub body: Id,
    pub joint: u32,
    pub target: V2,
    /// Where on the object it is held.
    pub local: V2,
    /// How fast the player is turning it, in radians a second. Clockwise is positive.
    pub turn: f32,
    /// Angle being held, once the player has turned it.
    pub hold: Option<f32>,
    /// Everything that turns along, with its angle as seen from the thing in hand. Wheels have none,
    /// they may spin.
    pub pose: Vec<(Ref, Option<f32>)>,
    /// Pull at full stretch.
    pub pull: f32,
    /// Set while it is being offered to somebody and doesn't bump into them: the thing itself, and
    /// the collision group it gets back afterwards.
    pub lent: Option<(Ref, u32)>,
}

/// How fast a thing in hand turns once the key has been down for some seconds: a tap nudges it a
/// little, a key that stays down turns it quickly.
pub fn turning(down: f32) -> f32 {
    lerp(1.1, 4.4, clamp01((down - 0.12) / 0.4))
}

impl Game {
    /// Topmost object under a point. Forgives being off by up to `slack` pixels.
    pub fn pick(&self, p: V2, slack: f32) -> Option<Id> {
        self.pick_if(p, slack, |_| true)
    }

    /// The same, looking only at objects that pass a test.
    pub fn pick_if(&self, p: V2, slack: f32, ok: impl Fn(Id) -> bool) -> Option<Id> {
        let near = self.phys.bodies_in(Aabb::around(p, slack + 2.0));
        let mut best: Option<(i32, u32, Id)> = None;
        for id in near {
            let o = &self.objs[id as usize];
            if !o.real() || !ok(id) {
                continue;
            }
            let q = self.to_px(id, p);
            let (x, y) = (q.x.floor() as i32, q.y.floor() as i32);
            let r = slack as i32;
            let miss = (0..=r).find(|&k| (-k..=k).any(|dy| (-k..=k).any(|dx| (dx.abs() == k || dy.abs() == k) && o.spr.get(x + dx, y + dy) != 0)));
            let Some(miss) = miss else { continue };
            if best.is_none_or(|b| (miss, u32::MAX - o.z) < (b.0, u32::MAX - b.1)) {
                best = Some((miss, o.z, id));
            }
        }
        best.map(|b| b.2)
    }

    /// Take hold of an object at a world point.
    pub fn grab_at(&mut self, id: Id, p: V2) {
        self.let_go();
        if !self.phys.bodies[id as usize].movable() {
            if !self.phys.bodies[id as usize].pinned {
                return;
            }
            // Grabbing something frozen thaws it for as long as it is held.
            self.phys.set_pinned(id, false);
        }
        if self.objs[id as usize].kin() == "putty" {
            while let Some(k) = self.links.iter().position(|l| l.tie == Tie::Weld && (l.a == id || l.b == id)) {
                self.untie(k);
            }
        }
        let mass: f32 = self.phys.cluster(id).iter().map(|&b| self.phys.bodies[b as usize].mass).sum();
        let mut j = Joint::new(JKind::Mouse, NONE, id);
        j.lb = self.phys.to_local(id, p);
        j.target = p;
        let pull = mass * 9000.0 + 60_000.0;
        j.spring = Some(Spring { hz: 5.0, zeta: 0.85, target: 0.0, max: pull });
        let local = j.lb;
        let joint = self.phys.add_joint(j);
        self.grab = Some(Grab { body: id, joint, target: p, local, turn: 0.0, hold: None, pose: Vec::new(), pull, lent: None });
    }

    pub fn let_go(&mut self) {
        let Some(g) = self.grab.take() else { return };
        self.phys.remove_joint(g.joint);
        if g.hold.is_some() && g.turn != 0.0 && self.phys.bodies[g.body as usize].alive {
            // Let go in the middle of a turn: it flies on, but it doesn't go on spinning.
            let all = self.piece(g.body);
            let sum = all.iter().map(|p| &self.phys.bodies[p.0 as usize]).fold((V2::ZERO, 0.0), |s, b| (s.0 + b.vel * b.mass, s.1 + b.mass));
            for (i, _) in all {
                let b = &mut self.phys.bodies[i as usize];
                (b.vel, b.w) = (sum.0 * (1.0 / sum.1.max(1e-3)), 0.0);
            }
        }
        self.relax(g);
    }

    /// Nobody keeps the angle of this any longer, and it bumps into everybody again.
    pub(super) fn relax(&mut self, mut g: Grab) {
        for p in &g.pose {
            if let Some(i) = self.get(p.0) {
                self.phys.bodies[i as usize].drive = Drive::default();
            }
        }
        self.withdraw(&mut g);
    }

    /// Something with a handle that comes slowly towards a free hand is an offer and not a blow, so
    /// it doesn't shove whoever it is for.
    fn offer(&mut self, g: &mut Grab) {
        let id = g.body;
        if g.lent.is_some_and(|l| self.get(l.0) != Some(id)) {
            // It broke, and another piece is in hand now.
            self.withdraw(g);
        }
        let (o, b) = (&self.objs[id as usize], &self.phys.bodies[id as usize]);
        let hand = folk::grip_of(o).filter(|_| g.lent.is_some() || !self.in_somebody(id)).and_then(|(x, y, _)| {
            let reach = if g.lent.is_some() { 30.0 } else { 26.0 };
            self.hand_near(self.from_px(id, o.pt((x, y))), reach).or_else(|| self.hand_near(g.target, reach))
        });
        match hand.filter(|&h| (b.vel - self.phys.bodies[h as usize].vel).len() < 200.0).and_then(|h| self.limb(h)) {
            Some((f, _)) => {
                if g.lent.is_none() {
                    g.lent = Some((self.handle(id), b.group));
                }
                self.phys.bodies[id as usize].group = self.folks[f].group;
            }
            // Pulled back, it passes through them until it is clear, so that nobody gets shoved.
            None if g.lent.is_some() && !self.amid(id) => self.withdraw(g),
            None => {}
        }
    }

    /// Does it overlap somebody without bumping into them?
    fn amid(&self, id: Id) -> bool {
        let (group, area) = (self.phys.bodies[id as usize].group, self.phys.body_aabb(id));
        let near = |p: Id| p != NONE && self.phys.body_aabb(p).hits(&area);
        self.folks.iter().any(|k| k.here && k.group == group && k.part.iter().any(|&p| near(p)))
    }

    /// It is no longer on offer.
    fn withdraw(&mut self, g: &mut Grab) {
        let Some((r, group)) = g.lent.take() else { return };
        // What is stuck in somebody by now gets its own group back when it comes out.
        if let Some(i) = self.get(r).filter(|&i| !self.in_somebody(i)) {
            self.phys.bodies[i as usize].group = group;
        }
    }

    /// Is it in a hand, or stuck in something?
    fn in_somebody(&self, id: Id) -> bool {
        self.links.iter().any(|l| l.b == id && matches!(l.tie, Tie::Stab | Tie::Grip))
    }

    /// From now on, whatever is in hand keeps its angle, along with everything that belongs to it.
    pub fn brace(&mut self) {
        if let Some(g) = &mut self.grab {
            g.hold = Some(self.phys.bodies[g.body as usize].ang);
            g.pose.clear();
        }
    }

    /// Everything that moves as one with an object: limbs, whatever they hold, wheels, and things
    /// welded on. The flag marks parts that turn freely, like wheels.
    fn piece(&self, id: Id) -> Vec<(Id, bool)> {
        let mut all = vec![(id, false)];
        let mut i = 0;
        while i < all.len() {
            let me = all[i].0;
            for &j in &self.phys.bodies[me as usize].joints {
                let j = &self.phys.joints[j as usize];
                let o = j.other(me);
                let firm = matches!(j.tag, TAG_LIMB | TAG_GEAR | TAG_STEM | TAG_PART) || (j.kind == JKind::Pin && j.lock);
                if firm && o != NONE && self.phys.bodies[o as usize].movable() && !all.iter().any(|a| a.0 == o) {
                    all.push((o, j.tag == TAG_GEAR && !j.lock && j.a == me));
                }
            }
            i += 1;
        }
        all
    }

    /// Carry all of it at the angle it was turned to, as if the hand had hold of every bit at once.
    /// Hanging it from a single point would leave the weakest link to keep everything straight.
    fn steady(&mut self, g: &mut Grab, a: f32) {
        /// How quickly it follows the pointer and gets back to its angle, per second.
        const EASE: f32 = 20.0;
        /// The same in seconds, for the bumps within one tick.
        const LAG: f32 = 0.04;
        /// Held up by more than this, the hand gives way instead of winding up.
        const SLIP: f32 = 0.2;
        // Angles as seen from the thing in hand. Whatever joins in later is held the way it came,
        // and whatever has come off is on its own again.
        let all = self.piece(g.body);
        let was = std::mem::take(&mut g.pose);
        for &(i, free) in &all {
            let r = self.handle(i);
            let off = was.iter().find(|p| p.0 == r).map_or_else(|| (!free).then(|| wrap_ang(self.phys.bodies[i as usize].ang - a)), |p| p.1);
            g.pose.push((r, off));
        }
        for (r, _) in was {
            if let Some(i) = self.get(r).filter(|i| !all.iter().any(|p| p.0 == *i)) {
                self.phys.bodies[i as usize].drive = Drive::default();
            }
        }

        let hand = self.phys.bodies[g.body as usize].xf().at(g.local);

        // All of it as a single body: weight, middle, speed, spin, and how far its angle is off.
        let part = |k: usize| (&self.phys.bodies[all[k].0 as usize], g.pose[k].1);
        let (mut m, mut c, mut v) = (0.0, V2::ZERO, V2::ZERO);
        for (b, _) in (0..all.len()).map(part) {
            m += b.mass;
            c += b.pos * b.mass;
            v += b.vel * b.mass;
        }
        let (c, v) = (c * (1.0 / m), v * (1.0 / m));
        let (mut i, mut l, mut lean) = (0.0, 0.0, 0.0);
        for (b, off) in (0..all.len()).map(part) {
            let r = b.pos - c;
            i += b.mass * r.len2();
            l += b.mass * r.cross(b.vel - v);
            if let Some(off) = off {
                i += b.inertia;
                l += b.inertia * b.w;
                lean += b.mass * wrap_ang(a + off - b.ang);
            }
        }
        let (w, lean) = (l / i, lean / m);
        let a = a - (lean - lean.clamp(-SLIP, SLIP));
        let lean = lean.clamp(-SLIP, SLIP);
        g.hold = Some(a + g.turn * DT);

        // A turn stops at once. Anything else is a steady push, since jumps in speed would hammer away
        // at whatever is in the way, and no stronger than a few times the thing's own weight, so that
        // nothing gets crushed against the floor.
        let more = g.turn + lean * EASE - w;
        let less = if more * w < 0.0 { more.clamp(-w.abs(), w.abs()) } else { 0.0 };
        let w = w + less;
        // Something heavy on a rope pulls at it all the time.
        let mut tow = 0.0;
        for l in self.links.iter().filter(|l| l.tie == Tie::Rope && l.b != NONE && l.a != NONE) {
            let on = |id: Id| all.iter().any(|p| p.0 == id);
            let other = if on(l.a) { l.b } else if on(l.b) { l.a } else { continue };
            tow += self.phys.bodies[other as usize].mass.min(60.0);
        }
        let twist = (4.0 * 9.81 * M + 20_000.0 / m) / (i / m).sqrt().max(4.0) * (1.0 + 8.0 * tow / m).min(60.0);
        let spin = ((more - less) * (1.0 / DT)).clamp(-twist, twist);
        let far = g.target - hand;
        let pull = g.pull * (0.12 + far.len() / 100.0).min(1.6) / m;
        let push = ((far * EASE - (hand - c).perp() * (w + spin * DT) - v) * (1.0 / DT)).clamp_len(pull);
        for (&(id, _), &(_, off)) in all.iter().zip(&g.pose) {
            let b = &mut self.phys.bodies[id as usize];
            let r = b.pos - c;
            b.vel = v + r.perp() * w;
            b.force += (push + r.perp() * spin - r * (w * w)) * b.mass;
            if let Some(off) = off {
                let e = (wrap_ang(a + off - b.ang) - lean) * EASE;
                b.w = w;
                b.torque += b.inertia * (spin + e * (1.0 / DT));
                let k = b.inertia * 40_000.0;
                b.drive = Drive { k, d: k * LAG, max: (b.inertia * i).sqrt() * twist, target: a + off + g.turn * LAG };
            }
        }
    }

    pub(super) fn run_grab(&mut self) {
        let Some(mut g) = self.grab.take() else { return };
        let id = g.body;
        if !self.phys.bodies[id as usize].alive || !self.phys.joints[g.joint as usize].alive {
            return self.relax(g);
        }
        let b = &self.phys.bodies[id as usize];
        if g.turn != 0.0 && g.hold.is_none() {
            g.hold = Some(b.ang);
        }
        let far = (g.target - b.xf().at(g.local)).len();
        let j = &mut self.phys.joints[g.joint as usize];
        j.target = g.target;
        if let Some(s) = &mut j.spring {
            // Gentle up close, strong enough to tear things apart when yanked.
            s.max = if g.hold.is_some() { 0.0 } else { g.pull * (0.35 + far / 100.0).min(1.6) };
        }
        if let Some(a) = g.hold {
            self.steady(&mut g, a);
        } else if self.limb(id).is_none() {
            // Hangs from the hand, and soon hangs still.
            self.phys.bodies[id as usize].w *= 0.96;
        }
        self.offer(&mut g);
        self.phys.wake(id);
        self.grab = Some(g);
    }

    // ---- connections --------------------------------------------------------------------

    /// Connect two things. Points are in the world; `a` may be the map.
    pub fn tie(&mut self, tie: Tie, a: Id, b: Id, pa: V2, pb: V2, quiet: bool) -> bool {
        let solid = |g: &Game, id: Id| id != NONE && g.objs[id as usize].real();
        let (mut a, mut b, mut pa, mut pb) = (a, b, pa, pb);
        if !solid(self, b) {
            std::mem::swap(&mut a, &mut b);
            std::mem::swap(&mut pa, &mut pb);
        }
        if !solid(self, b) || a == b {
            return false;
        }
        if !solid(self, a) {
            a = NONE;
        }
        if tie == Tie::Wire {
            if a == NONE || !wirable(&self.objs[a as usize].act()) || !wirable(&self.objs[b as usize].act()) {
                return false;
            }
            if is_source(&self.objs[b as usize].act()) || self.links.iter().any(|l| l.tie == Tie::Wire && l.a == a && l.b == b) {
                return false;
            }
        }
        let long = (pb - pa).len();
        let mass = |g: &Game, id: Id| if id == NONE { 1e9 } else { g.rig_mass(id) };
        let mut strong = 700_000.0 + mass(self, a).min(mass(self, b)) * 26_000.0;
        if tie == Tie::Bond {
            // A good yank gets it off again.
            strong = 160_000.0 + mass(self, a).min(mass(self, b)) * 9_000.0;
        }
        let mut j = match tie {
            Tie::Wire => {
                let (la, lb) = (self.phys.to_local(a, pa), self.phys.to_local(b, pb));
                self.links.push(Link { tie, a, b, la, lb, joint: NONE, jgen: 0, depth: long });
                self.objs[a as usize].wired = true;
                self.objs[b as usize].wired = true;
                if !quiet {
                    self.noise(Sfx::Connect, pb, 0.6, 1.2);
                }
                return true;
            }
            Tie::Rope | Tie::Rod | Tie::Spring => {
                let mut j = Joint::new(JKind::Dist, a, b);
                j.la = self.phys.to_local(a, pa);
                j.lb = self.phys.to_local(b, pb);
                j.collide = true;
                match tie {
                    Tie::Rope => j.len = (0.0, long.max(4.0)),
                    Tie::Rod => j.len = (long, long),
                    _ => {
                        j.len = (0.0, long * 4.0 + 60.0);
                        j.spring = Some(Spring { hz: 2.6, zeta: 0.12, target: long, max: 2.0e6 });
                    }
                }
                j
            }
            _ => {
                let mut j = self.phys.pin_at(a, b, pb);
                j.lock = tie != Tie::Hinge;
                j.break_torque = if tie == Tie::Hinge { f32::INFINITY } else { strong * 60.0 };
                j
            }
        };
        j.break_force = strong;
        j.tag = TAG_LINK;
        let (la, lb) = (j.la, j.lb);
        let joint = self.phys.add_joint(j);
        let jgen = self.phys.joints[joint as usize].gen;
        self.links.push(Link { tie, a, b, la, lb, joint, jgen, depth: long });
        if !quiet {
            let s = match tie {
                Tie::Weld | Tie::Rod => Sfx::Clunk,
                _ => Sfx::Connect,
            };
            self.noise(s, pb, 0.6, 1.0);
        }
        true
    }

    /// The weight of a thing with all its wheels, links and other pieces. Folk count limb by limb.
    fn rig_mass(&self, id: Id) -> f32 {
        let mut all = vec![id];
        let mut k = 0;
        while k < all.len() && self.objs[id as usize].folk == NONE {
            for &j in &self.phys.bodies[all[k] as usize].joints {
                let j = &self.phys.joints[j as usize];
                let o = j.other(all[k]);
                if matches!(j.tag, TAG_GEAR | TAG_PART) && o != NONE && !all.contains(&o) {
                    all.push(o);
                }
            }
            k += 1;
        }
        all.iter().map(|&i| self.phys.bodies[i as usize].mass).sum()
    }

    /// Undo one connection.
    pub fn untie(&mut self, k: usize) {
        if k >= self.links.len() {
            return;
        }
        let l = self.links.swap_remove(k);
        if l.joint != NONE && self.phys.joints[l.joint as usize].gen == l.jgen {
            self.phys.remove_joint(l.joint);
        }
        if l.tie == Tie::Grip {
            self.released(l.b);
        }
    }

    /// An item left somebody's hand.
    pub(super) fn released(&mut self, item: Id) {
        let b = &mut self.phys.bodies[item as usize];
        if b.alive {
            b.group = 0;
            b.drive = Drive::default();
            self.phys.wake(item);
        }
    }

    pub fn untie_all(&mut self, id: Id) -> usize {
        let mut n = 0;
        while let Some(k) = self.links.iter().position(|l| l.a == id || l.b == id) {
            self.untie(k);
            n += 1;
        }
        n
    }

    /// Both ends of a connection in the world.
    pub fn ends(&self, l: &Link) -> (V2, V2) {
        (self.phys.to_world(l.a, l.la), self.phys.to_world(l.b, l.lb))
    }

    /// The connection closest to a point, within reach.
    pub fn link_at(&self, p: V2, reach: f32) -> Option<usize> {
        let mut best = (reach, None);
        for (k, l) in self.links.iter().enumerate() {
            if matches!(l.tie, Tie::Stab | Tie::Grip) {
                continue;
            }
            let (a, b) = self.ends(l);
            let d = b - a;
            let t = clamp01((p - a).dot(d) / d.len2().max(1e-3));
            let far = (p - a - d * t).len();
            if far < best.0 {
                best = (far, Some(k));
            }
        }
        best.1
    }

    // ---- turning around -----------------------------------------------------------------

    /// Everything that belongs together with an object: a whole folk, a truck with its wheels.
    pub fn unit(&self, id: Id) -> Vec<Id> {
        let mut seen = vec![id];
        let mut i = 0;
        while i < seen.len() {
            let me = seen[i];
            for &j in &self.phys.bodies[me as usize].joints {
                let j = &self.phys.joints[j as usize];
                let o = j.other(me);
                if matches!(j.tag, TAG_LIMB | TAG_GEAR | TAG_STEM | TAG_PART) && o != NONE && !seen.contains(&o) {
                    seen.push(o);
                }
            }
            for l in &self.links {
                if matches!(l.tie, Tie::Grip | Tie::Stab) && (l.a == me || l.b == me) {
                    let o = if l.a == me { l.b } else { l.a };
                    if o != NONE && self.objs[o as usize].real() && !seen.contains(&o) {
                        seen.push(o);
                    }
                }
            }
            i += 1;
        }
        seen
    }

    /// Switch collisions off or on for a thing and all that belongs to it. Without them it passes
    /// through everything but the ground, and everything passes through it.
    pub fn set_ghost(&mut self, id: Id, on: bool) {
        for i in self.unit(id) {
            self.phys.set_ghost(i, on);
        }
    }

    /// Take the weight off a thing and all that belongs to it, or put it back.
    pub fn set_weightless(&mut self, id: Id, on: bool) {
        for i in self.unit(id) {
            if self.objs[i as usize].weightless != on {
                self.objs[i as usize].weightless = on;
                self.lighten(i, on);
            }
        }
    }

    /// What weightlessness does to a body: nothing pulls it down, and it soon stops drifting.
    pub(super) fn lighten(&mut self, id: Id, on: bool) {
        let rooted = self.plant_at(id).is_some();
        let b = &mut self.phys.bodies[id as usize];
        let k = if on { 1.0 } else { -1.0 };
        b.grav = if on || rooted { 0.0 } else { 1.0 };
        b.lin_damp = (b.lin_damp + 0.3 * k).max(0.0);
        b.ang_damp = (b.ang_damp + 0.4 * k).max(0.0);
        self.phys.wake(id);
    }

    /// Flip an object (or a whole folk) left to right on the spot.
    pub fn flip(&mut self, id: Id) {
        let all = self.unit(id);
        let x = match self.limb(id) {
            _ if self.plant_at(id).is_some() => self.root_of(id).unwrap_or(self.phys.bodies[id as usize].pos).x,
            Some((f, _)) if self.folks[f].part[CHEST] != NONE => self.phys.bodies[self.folks[f].part[CHEST] as usize].pos.x,
            _ => self.phys.bodies[id as usize].pos.x,
        };
        self.mirror(&all, x);
        self.noise(Sfx::Tap, self.phys.bodies[id as usize].pos, 0.5, 1.2);
    }

    /// Mirror a group of objects about a vertical line, joints and all.
    pub fn mirror(&mut self, ids: &[Id], cx: f32) {
        for &id in ids {
            let i = id as usize;
            let o = &mut self.objs[i];
            let whole = match o.kind {
                Kind::Item(k) => {
                    let (now, then) = (picture(k), picture_flipped(k));
                    if Arc::ptr_eq(&o.spr, now) {
                        Some(then.clone())
                    } else if Arc::ptr_eq(&o.spr, then) {
                        Some(now.clone())
                    } else {
                        None
                    }
                }
                _ => None,
            };
            o.spr = whole.unwrap_or_else(|| Arc::new(o.spr.mirrored()));
            o.flip = !o.flip;
            o.org.x = o.spr.w as f32 - o.org.x;
            let shapes: Vec<Poly> = self.phys.body_shapes(id).map(|s| s.poly.mirrored()).collect();
            let (fric, rest) = self.surface(id);
            self.phys.set_shapes(id, &shapes, fric, rest);
            let b = &mut self.phys.bodies[i];
            let (p, a, w) = (v2(2.0 * cx - b.pos.x, b.pos.y), -b.ang, -b.w);
            b.drive.target = -b.drive.target;
            self.phys.place(id, p, a);
            self.phys.bodies[i].w = w;
        }
        let mut joints: Vec<u32> = ids.iter().flat_map(|&i| self.phys.bodies[i as usize].joints.clone()).collect();
        joints.sort_unstable();
        joints.dedup();
        for j in joints {
            let j = &mut self.phys.joints[j as usize];
            let (ina, inb) = (ids.contains(&j.a), ids.contains(&j.b));
            if ina {
                j.la.x = -j.la.x;
                j.axis.x = -j.axis.x;
            }
            if inb {
                j.lb.x = -j.lb.x;
            }
            if inb && j.a == NONE && j.tag == TAG_STEM {
                // Roots move along with the plant.
                j.la.x = 2.0 * cx - j.la.x;
                j.ref_ang = -j.ref_ang;
                continue;
            }
            if ina && inb {
                j.ref_ang = -j.ref_ang;
                if j.kind == JKind::Pin {
                    j.limit = j.limit.map(|(lo, hi)| (-hi, -lo));
                }
                if j.kind == JKind::Pin || !j.lock {
                    j.motor = j.motor.map(|(s, m)| (-s, m));
                }
            } else if j.kind == JKind::Pin && j.lock {
                // Half of a weld turned: hold the new angle instead of springing back.
                j.ref_ang = self.phys.bodies[j.b as usize].ang - if j.a == NONE { 0.0 } else { self.phys.bodies[j.a as usize].ang };
            }
        }
        let mut plants = std::mem::take(&mut self.plants);
        for p in &mut plants {
            if p.slots[0].who.and_then(|r| self.get(r)).is_some_and(|i| ids.contains(&i)) {
                p.turn();
            }
        }
        self.plants = plants;        for l in &mut self.links {
            if ids.contains(&l.a) {
                l.la.x = -l.la.x;
            }
            if ids.contains(&l.b) {
                l.lb.x = -l.lb.x;
            }
        }
        for f in 0..self.folks.len() {
            let k = &mut self.folks[f];
            if !k.here || k.part[CHEST] == NONE || !ids.contains(&k.part[CHEST]) {
                continue;
            }
            k.flip = !k.flip;
            for p in 0..COUNT {
                k.wound[p].x = -k.wound[p].x;
                if k.part[p] != NONE {
                    k.socket[p].x = self.objs[k.part[p] as usize].spr.w as f32 - k.socket[p].x;
                }
            }
        }
        if let Some(g) = &mut self.grab {
            if ids.contains(&g.body) {
                g.local.x = -g.local.x;
                g.hold = g.hold.map(|a| -a);
                g.pose.iter_mut().for_each(|p| p.1 = p.1.map(|a| -a));
            }
        }
    }

    /// Hold an object still in mid-air, or let it move again.
    pub fn freeze(&mut self, id: Id, on: bool) {
        self.phys.set_pinned(id, on);
        let p = self.phys.bodies[id as usize].pos;
        self.noise(Sfx::Pin, p, 0.6, if on { 1.0 } else { 0.8 });
    }

    /// Cut everything along a line drawn by the player.
    pub fn slice(&mut self, a: V2, b: V2) -> usize {
        let mut rays = Vec::new();
        self.phys.raycast_all(a, b, &mut rays);
        let mut done: Vec<Id> = Vec::new();
        for h in rays {
            let id = h.body;
            if done.contains(&id) || !self.objs[id as usize].real() {
                continue;
            }
            done.push(id);
            let (p, q) = (self.to_px(id, a), self.to_px(id, b));
            let gone = self.cut_line(id, p, q, 0.6);
            if gone == 0 {
                continue;
            }
            let at = a.lerp(b, h.t);
            if let Some((f, _)) = self.limb(id) {
                let sp = self.folks[f].species();
                self.hurt(id, 0.25, at, true);
                self.gush(at, V2::ZERO, 90.0, 18, sp.juice, sp.living);
            } else {
                let c = self.inner(id, self.objs[id as usize].main as u8)[1];
                self.spray(BitK::Chip, at, V2::ZERO, 70.0, 8, c, 1.0);
            }
        }
        if !done.is_empty() {
            self.noise(Sfx::Slice, a.lerp(b, 0.5), 0.8, 1.0);
        }
        // Ropes and wires too.
        let mut k = 0;
        while k < self.links.len() {
            let (p, q) = self.ends(&self.links[k]);
            if !matches!(self.links[k].tie, Tie::Grip | Tie::Stab | Tie::Weld | Tie::Hinge) && crosses(a, b, p, q) {
                self.untie(k);
            } else {
                k += 1;
            }
        }
        done.len()
    }

    /// What disappears together when the player deletes something: a lone piece by itself, a whole
    /// folk or machine as one.
    pub fn family(&self, id: Id) -> Vec<Id> {
        let o = &self.objs[id as usize];
        if let Some((f, part)) = self.limb(id) {
            if !self.folks[f].has(part) {
                // Cut off: only what still hangs together goes.
                return self.unit(id).into_iter().filter(|&i| self.objs[i as usize].folk == o.folk).collect();
            }
            return self.ids().filter(|&i| self.limb(i).is_some_and(|(g, p)| g == f && self.folks[f].has(p))).collect();
        }
        self.ids().filter(|&i| i == id || (o.set != 0 && self.objs[i as usize].set == o.set)).collect()
    }

    // ---- fingertip magic ----------------------------------------------------------------

    /// A lit match at a point.
    pub fn kindle(&mut self, p: V2) {
        let v = v2(self.rng.sf() * 9.0, -26.0);
        let size = self.rng.range(1.6, 3.0);
        self.bit(BitK::Flame, p, v, lit(0xffb84a, 255), size, 0.4);
        self.flash(p, 90.0, [0.7, 0.42, 0.16], 0.05);
        for n in self.phys.bodies_in(Aabb::around(p, 5.0)) {
            if self.objs[n as usize].real() {
                self.warm(n, 30.0, 750.0);
                self.phys.wake(n);
            }
        }
        let mut wet = Vec::new();
        self.fluid.near(p, 8.0, |i, _| wet.push(i));
        for i in wet {
            let b = &mut self.fluid.beads[i];
            let l = &liquid::liquids()[b.k as usize];
            if l.burns() || l.brew == Brew::Nitro {
                b.heat += 45.0;
            } else if b.heat < 104.0 {
                b.heat += 1.5;
            }
        }
    }

    /// Lightning from a fingertip. Fizzles if there is nothing to hit.
    pub fn spark(&mut self, p: V2) {
        if self.arc(p, V2::ZERO, 120.0, &[]).is_empty() {
            let q = p + self.rng.in_disc() * 26.0;
            self.zap_line(p, q);
            self.noise(Sfx::Zap, p, 0.2, 1.5);
        }
        self.flash(p, 110.0, [0.4, 0.55, 0.9], 0.08);
    }

    /// Patch a folk up as far as that is possible with what is left of them.
    pub fn mend(&mut self, f: usize) {
        let k = &mut self.folks[f];
        for p in 0..COUNT {
            if k.part[p] != NONE {
                k.hp[p] = 1.0;
                k.leak[p] = 0.0;
            }
        }
        k.sap = 1.0;
        k.seed = k.seed.max(1.0);
        [k.pain, k.fear, k.stun, k.jolt, k.nap, k.acid, k.fizz] = [0.0; 7];
        k.graft = k.graft.max(1.0);
        for p in k.part {
            if p != NONE {
                let o = &mut self.objs[p as usize];
                o.fire = 0.0;
                o.frost = 0.0;
                o.temp = ROOM_TEMP;
            }
        }
        self.relight(f);
    }

    // ---- hands --------------------------------------------------------------------------

    /// The free hand closest to a point.
    pub fn hand_near(&self, p: V2, reach: f32) -> Option<Id> {
        let mut best = (reach, None);
        for k in &self.folks {
            if !k.here {
                continue;
            }
            for h in [FORE_R, FORE_L] {
                let id = k.part[h];
                if id == NONE {
                    continue;
                }
                let d = (self.palm(id) - p).len();
                if d < best.0 && !self.links.iter().any(|l| l.tie == Tie::Grip && l.a == id) {
                    best = (d, Some(id));
                }
            }
        }
        best.1
    }

    fn palm(&self, hand: Id) -> V2 {
        let o = &self.objs[hand as usize];
        self.from_px(hand, v2(o.spr.w as f32 * 0.5, o.spr.h as f32 - 3.5))
    }

    /// Put an item into a folk's hand.
    pub fn give(&mut self, item: Id, hand: Id) -> bool {
        let Some((gx, gy, aimed)) = folk::grip_of(&self.objs[item as usize]) else { return false };
        let Some((f, _)) = self.limb(hand) else { return false };
        if self.links.iter().any(|l| l.tie == Tie::Grip && (l.b == item || l.a == hand)) {
            return false;
        }
        if self.grab.as_ref().is_some_and(|g| g.body == item) {
            self.let_go();
        }
        let flip = self.folks[f].flip;
        if self.objs[item as usize].flip != flip {
            let x = self.phys.bodies[item as usize].pos.x;
            self.mirror(&[item], x);
        }
        let side = if flip { -1.0 } else { 1.0 };
        let ang = self.phys.bodies[hand as usize].ang + if aimed { side * std::f32::consts::FRAC_PI_2 } else { 0.0 };
        let palm = self.palm(hand);
        let o = &self.objs[item as usize];
        let hold = o.pt((gx, gy)) - o.org;
        self.phys.place(item, palm - Rot::new(ang).mul(hold), ang);
        let v = self.phys.bodies[hand as usize].vel;
        self.phys.bodies[item as usize].vel = v;
        self.phys.bodies[item as usize].group = self.folks[f].group;
        let mut j = self.phys.pin_at(hand, item, palm);
        j.lock = true;
        j.break_force = 600_000.0 + self.phys.bodies[item as usize].mass * 20_000.0;
        j.tag = TAG_LINK;
        let (la, lb) = (j.la, j.lb);
        let joint = self.phys.add_joint(j);
        let jgen = self.phys.joints[joint as usize].gen;
        self.links.push(Link { tie: Tie::Grip, a: hand, b: item, la, lb, joint, jgen, depth: 0.0 });
        self.objs[item as usize].z = self.objs[hand as usize].z.saturating_sub(1);
        self.noise(Sfx::Connect, palm, 0.6, 0.9);
        true
    }

    /// Make a folk let go of everything.
    pub fn drop_held(&mut self, f: usize) -> bool {
        let k = &self.folks[f];
        let hands = [k.part[FORE_L], k.part[FORE_R]];
        let mut any = false;
        while let Some(k) = self.links.iter().position(|l| l.tie == Tie::Grip && hands.contains(&l.a)) {
            self.untie(k);
            any = true;
        }
        any
    }

    /// Is this item in somebody's hand?
    pub fn holder(&self, item: Id) -> Option<Id> {
        self.links.iter().find(|l| l.tie == Tie::Grip && l.b == item).map(|l| l.a)
    }
}

/// Do two segments cross?
fn crosses(a: V2, b: V2, p: V2, q: V2) -> bool {
    let (d, e) = (b - a, q - p);
    let den = d.cross(e);
    if den.abs() < 1e-6 {
        return false;
    }
    let t = (p - a).cross(e) / den;
    let u = (p - a).cross(d) / den;
    (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u)
}
