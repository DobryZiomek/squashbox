//! Impacts, breakage, blades, bullets and explosions.

use super::*;
use crate::art::folk::{part::*, Skin as Hide, CORE_ZONE};
use crate::gfx::terrain::{Skin, Voice};

#[derive(Clone, Copy, Debug)]
pub struct Shot {
    pub p: V2,
    pub v: V2,
    /// Energy left, and at the muzzle.
    pub e: f32,
    pub full: f32,
    pub push: f32,
    pub ammo: Ammo,
    /// The gun. Its own bullets ignore it.
    pub from: Id,
    pub age: f32,
    /// Where the visible streak begins.
    pub tail: V2,
}

/// An explosion about to happen.
#[derive(Clone, Copy, Debug)]
pub struct Pending {
    pub at: V2,
    pub bomb: Bomb,
    pub wait: f32,
    /// Seconds of dragging things inwards first.
    pub pull: f32,
    /// How many little bombs come flying out of it.
    pub seeds: u8,
    /// Stays unharmed, because it made it happen.
    pub spare: Option<Ref>,
}

enum Fate {
    Through,
    Stopped,
    Bounced(V2),
}

/// How much of a blow a surface passes on.
fn harshness(m: Mat) -> f32 {
    match m {
        Mat::Straw => 0.28,
        Mat::Cloth => 0.2,
        Mat::Rubber => 0.4,
        Mat::Paper => 0.35,
        Mat::Rind | Mat::Flesh => 0.62,
        Mat::Wood => 0.92,
        _ => 1.0,
    }
}

/// Speed a point needs to go in, in px/s. `None` = it won't.
fn pierce_speed(m: Mat) -> Option<f32> {
    match m {
        Mat::Rind => Some(95.0),
        Mat::Flesh | Mat::Core => Some(70.0),
        Mat::Straw | Mat::Cloth | Mat::Char => Some(60.0),
        Mat::Paper => Some(50.0),
        Mat::Rubber | Mat::Powder => Some(170.0),
        Mat::Wood => Some(300.0),
        _ => None,
    }
}

/// How hard it is to slice.
fn slice_resist(m: Mat) -> Option<f32> {
    match m {
        Mat::Rind | Mat::Flesh | Mat::Core => Some(1.0),
        Mat::Straw | Mat::Char => Some(0.7),
        Mat::Cloth => Some(0.6),
        Mat::Paper => Some(0.5),
        Mat::Wood => Some(3.4),
        Mat::Ice | Mat::Rubber => Some(2.6),
        _ => None,
    }
}

impl Game {
    /// What the map is covered with here.
    pub fn ground(&self, id: Id) -> Option<Skin> {
        let o = &self.objs[id as usize];
        (o.kind == Kind::Land).then(|| Skin::from_u8(o.part))
    }

    // ---- impacts ------------------------------------------------------------------------

    pub(super) fn run_hits(&mut self) {
        let hits = std::mem::take(&mut self.phys.hits);
        let mut budget = 14;
        for h in &hits {
            if !self.phys.bodies[h.a as usize].alive || !self.phys.bodies[h.b as usize].alive {
                continue;
            }
            self.thud(h);
            for (me, by) in [(h.a, h.b), (h.b, h.a)] {
                if self.objs[me as usize].real() && self.phys.bodies[me as usize].alive {
                    self.tell(me, events::What::Hit(h.v), by);
                    self.strike(me, by, h, &mut budget);
                }
            }
        }
        self.phys.hits = hits;
    }

    /// The noise and dust of two things meeting.
    fn thud(&mut self, h: &Hit) {
        let (a, b) = (&self.objs[h.a as usize], &self.objs[h.b as usize]);
        if h.v < 42.0 || (a.hush > 0.0 && b.hush > 0.0) || (a.real() && a.hush > 0.0) || (b.real() && b.hush > 0.0) {
            return;
        }
        let voice = |o: &Obj| match o.kind {
            Kind::Land => match Skin::from_u8(o.part).voice() {
                Voice::Soft => (Sfx::Soft, 0.5),
                Voice::Wood => (Sfx::Wood, 0.6),
                Voice::Metal => (Sfx::Heavy, 0.4),
                Voice::Ice => (Sfx::Ice, 0.4),
                Voice::Stone => (Sfx::Stone, 0.5),
            },
            _ => {
                let s = match o.main {
                    Mat::Rind | Mat::Flesh | Mat::Core => Sfx::Rind,
                    Mat::Wood => Sfx::Wood,
                    Mat::Metal => Sfx::Metal,
                    Mat::Heavy => Sfx::Heavy,
                    Mat::Stone => Sfx::Stone,
                    Mat::Glass => Sfx::Glass,
                    Mat::Ice => Sfx::Ice,
                    Mat::Rubber => Sfx::Rubber,
                    Mat::Paper => Sfx::Paper,
                    _ => Sfx::Soft,
                };
                (s, 1.0)
            }
        };
        let m = match (a.real(), b.real()) {
            (true, true) => self.phys.bodies[h.a as usize].mass.min(self.phys.bodies[h.b as usize].mass),
            (true, false) => self.phys.bodies[h.a as usize].mass,
            _ => self.phys.bodies[h.b as usize].mass,
        };
        let loud = (((h.v - 42.0) / 420.0).min(1.0) * (m / 22.0).sqrt().clamp(0.12, 1.3)).min(1.0);
        let small = (1.25 - (m / 60.0).min(0.5)).max(0.7);
        let (va, vb) = (voice(a), voice(b));
        let keys = [a.kin(), b.kin()];
        for k in keys {
            let s = match k {
                "bell" => Sfx::Bell,
                "duck" => Sfx::Squeak,
                "ball" => Sfx::Boing,
                "piano" => {
                    // Everything at once.
                    for _ in 0..4 {
                        let p = 0.4 + self.rng.f() * 1.3;
                        self.noise(Sfx::Piano, h.p, (loud * 2.0).min(0.9), p);
                    }
                    continue;
                }
                "chime" => Sfx::Chime,
                _ => continue,
            };
            self.noise(s, h.p, (loud * 2.5).min(0.9), if k == "duck" { 1.0 + self.time.sin() * 0.05 } else { 1.0 });
        }
        for id in [h.a, h.b] {
            self.objs[id as usize].hush = 0.09;
        }
        if loud > 0.03 {
            self.noise(va.0, h.p, loud * va.1, small);
            if vb.0 != va.0 {
                self.noise(vb.0, h.p, loud * vb.1, small);
            }
        }
        if loud > 0.22 {
            // Kick up some of whatever was hit.
            let land = if self.objs[h.a as usize].kind == Kind::Land { h.a } else { h.b };
            if let Some(skin) = self.ground(land) {
                let c = skin.dust();
                let n = (loud * 9.0) as usize;
                for _ in 0..n {
                    let v = v2(self.rng.sf() * 70.0, -self.rng.f() * 34.0) * (0.5 + loud);
                    self.bit(BitK::Dust, h.p, v, c, if loud > 0.6 { 2.0 } else { 1.0 }, 0.8);
                }
            }
            if m > 60.0 && loud > 0.5 {
                self.jolt(loud * (m / 120.0).min(3.0));
            }
        }
        let hot = [h.a, h.b].iter().all(|&i| matches!(self.objs[i as usize].main, Mat::Metal | Mat::Heavy | Mat::Stone) || self.objs[i as usize].kind == Kind::Land);
        let metal = [h.a, h.b].iter().any(|&i| matches!(self.objs[i as usize].main, Mat::Metal | Mat::Heavy));
        if hot && metal && h.v > 230.0 {
            self.spray(BitK::Spark, h.p, V2::ZERO, 110.0, 5, lit(0xffd75e, 255), 0.35);
        }
    }

    fn strike(&mut self, me: Id, by: Id, h: &Hit, budget: &mut i32) {
        let i = me as usize;
        // Weapons with an edge cut instead of bruising.
        if h.v > 60.0 && self.slash(me, by, h) {
            return;
        }
        if self.tool_hit(me, by, h) {
            return;
        }
        if h.v > 140.0 {
            self.smash_panes(me, Some(h.p));
        }
        let o = &self.objs[i];
        let careful = self.grab.as_ref().is_some_and(|g| g.body == me && g.hold.is_some());
        // Touchy things go off.
        match o.act() {
            Act::Bomb(b) if h.v > b.touchy * 12.0 => return self.set_off(me, 0.0),
            Act::WaterBomb if h.v > 190.0 => return self.burst_water(me),
            // Whoever is holding one takes some care.
            Act::Flask(_) if h.v > if careful { 600.0 } else { 170.0 } => return self.spill(me, h.v),
            Act::Lantern if h.v > 190.0 && o.on => {
                self.objs[i].on = false;
                self.noise(Sfx::Quench, h.p, 0.5, 1.2);
                self.smoke(h.p, 3, 3.0, 2.0, 0x8a8494);
            }
            _ => {}
        }
        if self.objs[i].kin() == "rake" && self.rake(me, by, h.p) {
            return;
        }
        let by_mat = match self.ground(by).map(Skin::voice) {
            Some(Voice::Soft) => Mat::Rubber,
            Some(_) => Mat::Stone,
            None => self.objs[by as usize].main,
        };
        let harsh = match self.ground(by) {
            // A soft landing.
            Some(Skin::Snow) => 0.5,
            Some(Skin::Dune | Skin::Swamp) => 0.66,
            Some(s) if s.voice() == Voice::Soft => 0.8,
            _ => harshness(by_mat),
        };
        let m = self.phys.bodies[i].mass;
        let g = self.phys.gravity.y.abs().max(60.0);
        if let Some((f, p)) = self.limb(me) {
            if self.objs[by as usize].kin() == "pebble" {
                // Hurts more than it harms.
                if h.v > 120.0 {
                    self.hurt(me, 0.05, h.p, false);
                    self.bruise(me, h.p, 3);
                    self.folks[f].fear = (self.folks[f].fear + 0.2).min(1.0);
                    self.cry(f, Sfx::Ouch, 0.7);
                }
                return;
            }
            let total = self.folks[f].mass;
            let swung = self.objs[by as usize].kin() == "rake" && self.objs[by as usize].cool > 0.9;
            if swung && !matches!(p, FOOT_L | FOOT_R | SHIN_L | SHIN_R | THIGH_L | THIGH_R) {
                self.objs[by as usize].cool = 0.9;
                self.hurt(me, 0.16, h.p, false);
                self.folks[f].stun = self.folks[f].stun.max(0.8);
                self.bruise(me, h.p, 4);
                return self.noise(Sfx::Wood, h.p, 0.9, 1.2);
            }
            // Hands and feet are used to a few knocks.
            let used_to = match p {
                HEAD | CHEST | BELLY | HIP => 115.0,
                FOOT_L | FOOT_R | SHIN_L | SHIN_R => 235.0,
                _ => 185.0,
            };
            let blow = (h.j / m.max(total * 0.05)).min(h.v * 1.25) * harsh;
            let brittle = self.objs[i].frost > 0.6;
            if brittle && blow > 130.0 && *budget > 0 {
                *budget -= 1;
                return self.shatter(me, h.p, h.n, 1.5);
            }
            if blow > used_to {
                let dmg = ((blow - used_to) / 430.0).powf(1.3);
                let sp = self.folks[f].species();
                self.hurt(me, dmg, h.p, false);
                let real = dmg / sp.tough;
                if real > 0.06 {
                    self.bruise(me, h.p, (3.0 + real * 26.0) as usize);
                }
                if real > 0.3 {
                    self.noise(Sfx::Crunch, h.p, (0.3 + real * 0.5).min(1.0), 1.0);
                    self.gush(h.p, V2::ZERO, 70.0 + real * 90.0, (real * 26.0) as usize, sp.juice, sp.living);
                }
                if real > 1.15 && *budget > 0 {
                    *budget -= 1;
                    self.burst(me, h.p);
                }
            }
            // Being squeezed is another matter: slow, but there is no way out.
            let squeeze = h.j / DT / (total.max(8.0) * g);
            if squeeze > 7.0 && h.v < 90.0 {
                let c = (squeeze - 7.0).min(60.0) * 0.0032;
                let o = &mut self.objs[i];
                o.crush += c / self.folks[f].species().tough;
                let full = o.crush;
                self.hurt(me, c * 0.6, h.p, false);
                if self.rng.chance(c * 8.0) {
                    self.bruise(me, h.p, 3);
                    let sp = self.folks[f].species();
                    self.gush(h.p, V2::ZERO, 60.0, 3, sp.juice, sp.living);
                }
                if full > 1.0 && *budget > 0 {
                    *budget -= 1;
                    self.objs[i].crush = 0.4;
                    self.burst(me, h.p);
                }
            }
            return;
        }
        let o = &self.objs[i];
        let info = o.main.info();
        if !info.tough.is_finite() || o.count < 26 || o.proof {
            return;
        }
        // Plants give way under a load.
        let green = matches!(o.act(), Act::Plant(_));
        let blow = (h.j / m).min(h.v * 1.6) * harsh;
        let thick = (0.7 + self.phys.bodies[i].thin * 0.035).clamp(0.7, 1.5);
        let mut limit = info.tough * 4.0 * thick;
        if o.frost > 0.6 && o.main != Mat::Ice {
            limit *= 0.4;
        }

        // A wheel is made to carry its cart.
        let joints = &self.phys.bodies[i].joints;
        let rides: f32 = joints.iter().map(|&j| &self.phys.joints[j as usize]).filter(|j| j.tag == TAG_GEAR && !j.lock && j.b == me).map(|j| self.phys.bodies[j.a as usize].mass * 0.5).sum();
        let load = if green { 0.0 } else { h.j / DT / ((m + rides) * g) };
        // Glass in a steady hand can be put down without a chip.
        let limit = if careful { limit * 2.5 } else { limit };
        if (blow > limit || (load > info.tough * 0.9 && !careful)) && *budget > 0 {
            *budget -= 1;
            self.shatter(me, h.p, h.n, (blow / limit).max(0.6));
        } else if blow > limit * 0.5 && self.rng.chance(0.5) {
            self.bruise(me, h.p, 4);
        }
    }

    /// What some tools do on top of the knock. True = and nothing else.
    fn tool_hit(&mut self, me: Id, by: Id, h: &Hit) -> bool {
        if self.objs[by as usize].cool > 0.0 {
            return false;
        }
        match self.objs[by as usize].kin() {
            "crowbar" if h.v > 120.0 => {
                let mut n = 0;
                for k in (0..self.links.len()).rev() {
                    let l = &self.links[k];
                    if (l.a == me || l.b == me) && l.a != by && l.b != by && !matches!(l.tie, Tie::Wire | Tie::Grip | Tie::Stab) {
                        self.untie(k);
                        n += 1;
                    }
                }
                if n > 0 {
                    self.objs[by as usize].cool = 0.3;
                    self.objs[me as usize].tacky = 0.0;
                    self.noise(Sfx::Clunk, h.p, 0.9, 1.2);
                    self.spray(BitK::Spark, h.p, V2::ZERO, 120.0, 10, lit(0xffd75e, 255), 0.4);
                }
            }
            // All of it in one small spot.
            "pickaxe" if h.v > 140.0 && matches!(self.objs[me as usize].main, Mat::Stone | Mat::Ice) => {
                if self.objs[me as usize].proof || self.rules.unbreakable {
                    return false;
                }
                self.objs[by as usize].cool = 0.2;
                let q = self.to_px(me, h.p);
                self.carve(me, q, (1.6 + h.v / 160.0).min(5.0), v2(0.0, -60.0));
                self.spray(BitK::Spark, h.p, V2::ZERO, 120.0, 8, lit(0xffd75e, 255), 0.35);
                self.noise(Sfx::StoneBreak, h.p, 0.5, 1.4);
                let m = self.phys.bodies[me as usize].mass;
                let o = &mut self.objs[me as usize];
                o.crush += h.v / 520.0 * (120.0 / m).sqrt().clamp(0.6, 1.6);
                if o.crush > 0.8 {
                    o.crush = 0.0;
                    self.shatter(me, h.p, h.n, 1.2);
                }
                return true;
            }
            // Small and hard, right in the middle of the pane.
            "pebble" if h.v > 260.0 && self.objs[me as usize].main == Mat::Glass && self.objs[me as usize].kin() != "glassblock" => {
                self.shatter(me, h.p, h.n, 1.0);
                return true;
            }
            "wrench" if h.v > 90.0 => {
                let act = self.objs[me as usize].act();
                let machine = usable(&act) && wirable(&act) && !matches!(act, Act::Gun(_) | Act::Bomb(_) | Act::Mine | Act::Smoke | Act::Gas);
                if machine {
                    self.objs[by as usize].cool = 0.5;
                    self.activate(me, true);
                    self.noise(Sfx::Clunk, h.p, 0.8, 1.4);
                    self.spray(BitK::Spark, h.p, V2::ZERO, 90.0, 6, lit(0xffd75e, 255), 0.3);
                    return true;
                }
            }
            "spikebat" | "flail_ball" if h.v > 110.0 => {
                let Some((f, p)) = self.limb(me) else { return false };
                if self.steely(me) {
                    return false;
                }
                self.objs[by as usize].cool = 0.15;
                let hard = ((h.v - 90.0) / 500.0).min(1.0);
                self.hurt(me, 0.1 + 0.35 * hard, h.p, true);
                let k = &mut self.folks[f];
                k.leak[p] = (k.leak[p] + 0.03 + 0.05 * hard).min(0.35);
                let sp = self.folks[f].species();
                self.bruise(me, h.p, 6 + (hard * 14.0) as usize);
                self.gush(h.p, h.n * 30.0, 90.0, 6 + (hard * 18.0) as usize, sp.juice, sp.living);
                self.noise(Sfx::Stab, h.p, 0.6, 0.9);
            }
            _ => {}
        }
        false
    }

    /// Knock the glass out of its frame: the pane next to a point, or all of them.
    pub fn smash_panes(&mut self, id: Id, near: Option<V2>) -> bool {
        let o = &self.objs[id as usize];
        if o.proof || self.rules.unbreakable || o.main == Mat::Glass || !matches!(o.act(), Act::Plain | Act::Truck | Act::Smart { .. }) || !matches!(o.kind, Kind::Item(_)) {
            return false;
        }
        let spr = o.spr.clone();
        let glass = |x: i32, y: i32| spr.inside(x, y) && Mat::from_u8(spr.mat[(y * spr.w + x) as usize]) == Mat::Glass && spr.mat[(y * spr.w + x) as usize] != 0;
        let mut todo: Vec<(i32, i32)> = Vec::new();
        match near {
            Some(p) => {
                let q = self.to_px(id, p);
                let (cx, cy) = (q.x.floor() as i32, q.y.floor() as i32);
                let spots = (-9..=9).flat_map(|y| (-9..=9).map(move |x| (x, y)));
                todo.extend(spots.filter(|&(x, y)| glass(cx + x, cy + y)).min_by_key(|&(x, y)| x * x + y * y).map(|(x, y)| (cx + x, cy + y)));
            }
            None => todo.extend((0..spr.h).flat_map(|y| (0..spr.w).map(move |x| (x, y))).filter(|&(x, y)| glass(x, y))),
        }
        let mut gone = vec![false; spr.mat.len()];
        let mut n = 0;
        while let Some((x, y)) = todo.pop() {
            let i = (y * spr.w + x) as usize;
            if !gone[i] {
                gone[i] = true;
                n += 1;
                todo.extend([(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)].into_iter().filter(|&(x, y)| glass(x, y)));
            }
        }
        // A glint on a lamp is no window.
        if n < 12 {
            return false;
        }
        let vel = self.phys.bodies[id as usize].vel;
        let mut mid = V2::ZERO;
        for (i, _) in gone.iter().enumerate().filter(|g| *g.1) {
            let p = self.from_px(id, v2((i as i32 % spr.w) as f32 + 0.5, (i as i32 / spr.w) as f32 + 0.5));
            mid += p * (1.0 / n as f32);
            if i % 3 == 0 || n < 40 {
                let v = vel * 0.6 + self.rng.in_disc() * 80.0;
                self.bit(BitK::Chip, p, v, spr.col[i], 1.0, 1.6);
            }
            let s = Arc::make_mut(&mut self.objs[id as usize].spr);
            (s.col[i], s.mat[i]) = (0, 0);
        }
        self.noise(Sfx::GlassBreak, mid, (n as f32 / 400.0).sqrt().clamp(0.35, 0.9), 1.1);
        self.touch_up(id);
        true
    }

    /// Somebody with steel for skin.
    pub fn steely(&self, id: Id) -> bool {
        self.limb(id).is_some_and(|(f, _)| self.folks[f].steel > 0.0)
    }

    /// The oldest joke in the garden: tread on the prongs and the handle comes up to say hello.
    fn rake(&mut self, id: Id, by: Id, at: V2) -> bool {
        let Some((_, FOOT_L | FOOT_R | SHIN_L | SHIN_R)) = self.limb(by) else { return false };
        let (o, b) = (&self.objs[id as usize], &self.phys.bodies[id as usize]);
        let prongs = self.from_px(id, o.pt((58.5, 6.0)));
        let end = self.from_px(id, o.pt((0.0, 10.5)));
        let flat = b.rot.mul(v2(0.0, -1.0)).y < -0.9;
        if !flat || o.cool > 0.0 || !b.movable() || self.holder(id).is_some() || (at - prongs).len() > 11.0 {
            return false;
        }
        let w = if end.x > prongs.x { -12.0 } else { 12.0 };
        let r = b.pos - prongs;
        let b = &mut self.phys.bodies[id as usize];
        b.w = w;
        b.vel = v2(-w * r.y, w * r.x - 50.0);
        self.objs[id as usize].cool = 1.5;
        self.phys.wake(id);
        self.noise(Sfx::Boing, prongs, 0.6, 1.3);
        true
    }

    /// Mark the surface around a point without removing anything.
    pub fn bruise(&mut self, id: Id, at: V2, n: usize) {
        let mut p = self.to_px(id, at);
        let mid = v2(self.objs[id as usize].spr.w as f32, self.objs[id as usize].spr.h as f32) * 0.5;
        let mut dir = (mid - p).norm();
        for _ in 0..n.min(40) {
            let t = self.rng.sf() * 0.9;
            dir = Rot::new(t).mul(dir);
            p += dir;
            self.scar(id, p.x.floor() as i32, p.y.floor() as i32);
        }
    }

    /// A jagged cut from a point to the edge of the sprite.
    fn crack(&mut self, id: Id, from: V2, dir: V2, jag: f32) {
        let (w, h) = (self.objs[id as usize].spr.w as f32, self.objs[id as usize].spr.h as f32);
        let mut p = from;
        for _ in 0..60 {
            let q = p + Rot::new(self.rng.sf() * jag).mul(dir) * self.rng.range(3.0, 7.0);
            self.cut_line(id, p, q, 0.5);
            p = q;
            if p.x < -2.0 || p.y < -2.0 || p.x > w + 2.0 || p.y > h + 2.0 {
                break;
            }
        }
    }

    /// Break something the way its material breaks.
    pub fn shatter(&mut self, id: Id, at: V2, n: V2, power: f32) {
        if self.rules.unbreakable || self.objs[id as usize].proof {
            return;
        }
        let o = &self.objs[id as usize];
        let main = if o.frost > 0.6 { Mat::Ice } else { o.main };
        let (w, h, count) = (o.spr.w as f32, o.spr.h as f32, o.count as f32);
        let mut c = self.to_px(id, at);
        c = v2(c.x.clamp(0.0, w), c.y.clamp(0.0, h));
        let mid = v2(w, h) * 0.5;
        let (s, inside) = match main {
            Mat::Glass => (Sfx::GlassBreak, 0xd5f2ec),
            Mat::Ice => (Sfx::IceBreak, 0xdcf4fa),
            Mat::Wood | Mat::Straw | Mat::Paper | Mat::Cloth => (Sfx::WoodBreak, 0xd9ab78),
            Mat::Rind | Mat::Flesh | Mat::Core => (Sfx::Crunch, 0xf8b347),
            Mat::Char => (Sfx::Soft, 0x332a2c),
            _ => (Sfx::StoneBreak, 0xaeabb0),
        };
        self.noise(s, at, (count / 700.0).sqrt().clamp(0.35, 1.0), 1.0);
        match main {
            Mat::Glass | Mat::Ice => {
                let k = ((count / 90.0) as usize).clamp(3, 9);
                let turn = self.rng.f() * 6.28;
                let start = c.lerp(mid, 0.25);
                for i in 0..k {
                    let a = turn + i as f32 * std::f32::consts::TAU / k as f32 + self.rng.sf() * 0.3;
                    self.crack(id, start, V2::from_ang(a), 0.35);
                }
                // Long panes also break across.
                let long = (w.max(h) / 26.0) as i32;
                for _ in 0..long {
                    let p = v2(self.rng.f() * w, self.rng.f() * h);
                    let a = V2::from_ang(self.rng.f() * 6.28);
                    self.crack(id, p, a, 0.4);
                    self.crack(id, p, -a, 0.4);
                }
                self.spray(BitK::Chip, at, V2::ZERO, 150.0, 14, inside, 1.4);
            }
            Mat::Wood | Mat::Straw | Mat::Paper | Mat::Cloth => {
                // Across the grain, at the point of impact.
                let long = if w > h * 1.6 {
                    v2(0.0, 1.0)
                } else if h > w * 1.6 {
                    v2(1.0, 0.0)
                } else {
                    let d = self.phys.bodies[id as usize].rot.inv_mul(n);
                    if d.x.abs() > d.y.abs() { v2(1.0, 0.0) } else { v2(0.0, 1.0) }
                };
                let cuts = if power > 2.2 { 3 } else if power > 1.3 { 2 } else { 1 };
                for i in 0..cuts {
                    let off = if i == 0 { V2::ZERO } else { v2(self.rng.sf() * w * 0.4, self.rng.sf() * h * 0.4) };
                    let p = c + off;
                    let d = if i == 1 && w < h * 1.6 && h < w * 1.6 { long.perp() } else { long };
                    self.crack(id, p, d, 0.7);
                    self.crack(id, p, -d, 0.7);
                }
                self.spray(BitK::Chip, at, V2::ZERO, 120.0, 12, inside, 1.6);
            }
            _ => {
                let k = if power > 1.8 { 4 } else { 3 };
                let turn = self.rng.f() * 6.28;
                for i in 0..k {
                    let a = turn + i as f32 * std::f32::consts::TAU / k as f32 + self.rng.sf() * 0.5;
                    self.crack(id, c.lerp(mid, 0.5), V2::from_ang(a), 0.5);
                }
                self.spray(BitK::Dust, at, V2::ZERO, 60.0, 10, inside, 1.0);
            }
        }
    }

    /// Too much for a body part: it comes apart.
    pub fn burst(&mut self, id: Id, at: V2) {
        let Some((f, p)) = self.limb(id) else { return };
        if self.rules.unbreakable {
            return;
        }
        let sp = self.folks[f].species();
        let o = &self.objs[id as usize];
        let (w, h) = (o.spr.w as f32, o.spr.h as f32);
        let gone = (o.count as f32) < o.full as f32 * 0.5;
        let pos = self.phys.bodies[id as usize].pos;
        self.noise(Sfx::Splat, pos, 0.9, 1.0);
        self.noise(Sfx::Squish, pos, 0.8, 1.0);
        self.gush(pos, v2(0.0, -40.0), 200.0, (w * h * 0.16) as usize, sp.juice, sp.living);
        self.folks[f].hp[p] = 0.0;
        if p == HEAD {
            self.snuff(f);
        }
        if p == CHEST {
            self.folks[f].seed = (self.folks[f].seed - 0.7).max(0.0);
        }
        self.folks[f].leak[p] = (self.folks[f].leak[p] + 0.16).min(0.4);
        self.folks[f].wound[p] = V2::ZERO;
        let c = self.to_px(id, at);
        let r = w.min(h) * 0.42;
        self.carve(id, c.lerp(v2(w, h) * 0.5, 0.5), r, v2(0.0, -30.0));
        for _ in 0..3 {
            let q = v2(self.rng.f() * w, self.rng.f() * h);
            self.carve(id, q, r * 0.45, V2::ZERO);
        }
        let j = self.folks[f].joint[p];
        if j != NONE && (gone || self.rng.chance(0.4)) {
            let jt = self.phys.joints[j as usize].clone();
            self.phys.remove_joint(j);
            self.limb_off(&jt);
        }
    }

    // ---- blades -------------------------------------------------------------------------

    /// Try to cut `me` with the edge of `by`.
    fn slash(&mut self, me: Id, by: Id, h: &Hit) -> bool {
        let Kind::Item(k) = self.objs[by as usize].kind else { return false };
        let Some(bl) = blade_of(k) else { return false };
        if bl.edge <= 0.0 || self.rules.unbreakable {
            return false;
        }
        if self.links.iter().any(|l| matches!(l.tie, Tie::Stab | Tie::Grip) && ((l.a == me && l.b == by) || (l.b == me && l.a == by))) {
            return false;
        }
        // Only the metal part cuts.
        let q = self.to_px(by, h.p);
        let s = &self.objs[by as usize].spr;
        let sharp = (-3..=3).any(|dy| (-3..=3).any(|dx| {
            let (x, y) = (q.x as i32 + dx, q.y as i32 + dy);
            s.inside(x, y) && matches!(Mat::from_u8(s.mat[(y * s.w + x) as usize]), Mat::Metal | Mat::Heavy)
        }));
        let Some(mut resist) = slice_resist(self.objs[me as usize].main) else { return false };
        if !sharp {
            return false;
        }
        if self.objs[by as usize].cool > 0.0 {
            return true;
        }
        if self.steely(me) {
            self.objs[by as usize].cool = 0.1;
            self.noise(Sfx::Metal, h.p, 0.6, 1.2);
            self.spray(BitK::Spark, h.p, V2::ZERO, 110.0, 7, lit(0xffe08a, 255), 0.3);
            return false;
        }
        if let Some((f, _)) = self.limb(me) {
            resist *= self.folks[f].species().tough.sqrt();
        }
        let v = self.phys.bodies[by as usize].vel0_at(h.p) - self.phys.bodies[me as usize].vel0_at(h.p);
        let (d, speed) = v.norm_len();
        let boost = (self.phys.bodies[by as usize].mass / 7.0).sqrt().clamp(0.7, 2.0);
        let depth = bl.edge * (speed - 105.0) / 44.0 / resist * boost;
        if depth < 1.2 {
            return false;
        }
        let c = self.to_px(me, h.p);
        let dir = self.phys.bodies[me as usize].rot.inv_mul(d);
        // Fast blades are noticed a little early, so measure the depth from the surface.
        let s = &self.objs[me as usize].spr;
        let skin = (0..24).find(|&k| s.get((c.x + dir.x * k as f32).floor() as i32, (c.y + dir.y * k as f32).floor() as i32) != 0).unwrap_or(0);
        let gone = self.cut_line(me, c - dir * 3.0, c + dir * (skin as f32 + depth.min(90.0)), 0.6);
        if gone == 0 {
            return false;
        }
        self.objs[by as usize].cool = 0.05;
        self.noise(Sfx::Slice, h.p, (0.3 + speed / 900.0).min(1.0), 1.0);
        if let Some((f, _)) = self.limb(me) {
            let sp = self.folks[f].species();
            self.hurt(me, 0.1 + gone as f32 * 0.035, h.p, true);
            self.gush(h.p, d * 60.0, 70.0, (gone as usize * 2).min(40), sp.juice, sp.living);
            self.noise(Sfx::Squish, h.p, 0.5, 1.0);
        } else {
            let c = self.inner(me, self.objs[me as usize].main as u8)[1];
            self.spray(BitK::Chip, h.p, d * 40.0, 70.0, gone.min(12) as usize, c, 1.2);
        }
        // The blade carries on through.
        let b = &mut self.phys.bodies[by as usize];
        b.vel = b.vel.lerp(b.vel0, 0.72);
        b.w = lerp(b.w, b.w0, 0.72);
        true
    }

    /// Points going into things, further in, and out again.
    pub(super) fn run_stabs(&mut self) {
        let mut rays = Vec::new();
        for k in 0..self.phys.awake.len() {
            let id = self.phys.awake[k];
            let o = &self.objs[id as usize];
            let Kind::Item(i) = o.kind else { continue };
            let Some(bl) = blade_of(i) else { continue };
            if bl.len <= 0.0 || !self.phys.bodies[id as usize].movable() {
                continue;
            }
            let b = &self.phys.bodies[id as usize];
            let tip_px = o.pt(bl.tip);
            let mut tip = self.from_px(id, tip_px);
            // A star has points all around: the one in front counts.
            let dir = if bl.dir == (0.0, 0.0) { b.vel.norm() } else { b.rot.mul(o.dir(bl.dir)) };
            if bl.dir == (0.0, 0.0) {
                tip += dir * (o.spr.w as f32 * 0.5 - 0.5);
            }
            let v = if bl.dir == (0.0, 0.0) { b.vel } else { b.vel_at(tip) };
            let go = v.dot(dir);
            if go < 45.0 {
                continue;
            }
            // Snapped off?
            let near = (-2..=2).any(|y| (-2..=2).any(|x| o.spr.get(tip_px.x as i32 + x, tip_px.y as i32 + y) != 0));
            if !near {
                continue;
            }
            self.phys.raycast_all(tip - dir * 2.0, tip + dir * (go * DT * 1.7 + 2.5), &mut rays);
            for h in &rays {
                if h.body == id || self.links.iter().any(|l| (l.a == h.body && l.b == id) || (l.a == id && l.b == h.body)) {
                    continue;
                }
                let v_obj = &self.objs[h.body as usize];
                // A bolt that already went through somebody still has to reach the wall behind.
                let bolt = matches!(o.kin(), "bolt" | "harpoon_bolt");
                let need = match self.ground(h.body) {
                    Some(s) if s.voice() == Voice::Soft => Some(if bolt { 90.0 } else { 230.0 }),
                    Some(Skin::Planks | Skin::Shingle | Skin::Plaster) => Some(if bolt { 120.0 } else { 320.0 }),
                    Some(_) => bolt.then_some(700.0),
                    None => pierce_speed(v_obj.main),
                };
                let Some(mut need) = need else { break };
                if v_obj.frost > 0.6 || (self.steely(h.body) && !matches!(o.act(), Act::Inject(_))) {
                    break;
                }
                if let Some((f, _)) = self.limb(h.body) {
                    need *= self.folks[f].species().tough.powf(0.4);
                }
                if matches!(o.act(), Act::Inject(_)) {
                    need *= 0.6;
                }
                let rel = (v - self.phys.bodies[h.body as usize].vel_at(tip)).dot(dir);
                if rel < need || -h.n.dot(dir) < 0.25 {
                    break;
                }
                let len = (go * DT * 1.7 + 4.5).max(0.1);
                let at = tip - dir * 2.0 + dir * (len * h.t);
                self.stick(h.body, id, at, tip, dir, bl);
                break;
            }
        }

        let mut k = 0;
        while k < self.links.len() {
            if self.links[k].tie != Tie::Stab {
                k += 1;
                continue;
            }
            let l = self.links[k].clone();
            let j = &self.phys.joints[l.joint as usize];
            if !j.alive || j.gen != l.jgen {
                self.links.swap_remove(k);
                self.unstick(&l);
                continue;
            }
            let entry = self.phys.to_world(l.a, j.la);
            let tip = self.phys.to_world(l.b, j.lb);
            let q = if l.a == NONE { Rot::ID } else { self.phys.bodies[l.a as usize].rot };
            let dir = q.mul(j.axis);
            let deep = (tip - entry).dot(dir);
            // A fresh stab starts just outside the skin; only what has been in can come out.
            if deep < if l.depth >= 0.0 { -1.5 } else { -45.0 } {
                self.phys.remove_joint(l.joint);
                self.links.swap_remove(k);
                self.unstick(&l);
                continue;
            }
            if deep > l.depth + 1.0 {
                self.links[k].depth = deep;
                self.deeper(&l, entry, dir, deep);
            }
            k += 1;
        }
    }

    fn stick(&mut self, victim: Id, blade: Id, at: V2, tip: V2, dir: V2, bl: &Blade) {
        let land = self.objs[victim as usize].kind == Kind::Land;
        let mut j = Joint::new(JKind::Slide, victim, blade);
        j.la = self.phys.to_local(victim, at);
        j.lb = self.phys.to_local(blade, tip);
        j.axis = self.phys.bodies[victim as usize].rot.inv_mul(dir);
        j.ref_ang = self.phys.ang_of(blade) - self.phys.ang_of(victim);
        j.lock = true;
        j.limit = Some((-60.0, if land { bl.len * 0.45 } else { bl.len }));
        let grip = match self.objs[victim as usize].main {
            _ if land => 16_000.0,
            Mat::Wood => 15_000.0,
            // Barbs.
            _ if self.objs[blade as usize].kin() == "harpoon_bolt" => 60_000.0,
            Mat::Rind | Mat::Flesh | Mat::Core => 1_500.0,
            _ => 1_200.0,
        };
        j.motor = Some((0.0, self.phys.bodies[blade as usize].mass.max(3.0) * grip));
        j.tag = TAG_LINK;
        let (la, lb) = (j.la, j.lb);
        let joint = self.phys.add_joint(j);
        let jgen = self.phys.joints[joint as usize].gen;
        self.links.push(Link { tie: Tie::Stab, a: victim, b: blade, la, lb, joint, jgen, depth: -1.0 });
        self.noise(Sfx::Stab, at, 0.7, 1.0);
        if land {
            return;
        }
        // Slide in behind the victim, and stop bumping into the rest of it.
        self.objs[blade as usize].z = self.objs[victim as usize].z.saturating_sub(1);
        if let Some((f, _)) = self.limb(victim) {
            if self.phys.bodies[blade as usize].group == 0 {
                self.phys.bodies[blade as usize].group = self.folks[f].group;
            }
            let sp = self.folks[f].species();
            self.gush(at, dir * -30.0, 60.0, 8, sp.juice, sp.living);
        }
    }

    /// The blade is out: let it collide normally again, and let the wound run.
    fn unstick(&mut self, l: &Link) {
        if self.phys.bodies[l.b as usize].alive && self.objs[l.b as usize].set_group() {
            let still = self.links.iter().any(|x| x.b == l.b && matches!(x.tie, Tie::Stab | Tie::Grip));
            if !still {
                self.phys.bodies[l.b as usize].group = 0;
            }
        }
        if l.a == NONE || !self.phys.bodies[l.a as usize].alive || l.depth < 0.0 {
            return;
        }
        if let Some((f, p)) = self.limb(l.a) {
            let sp = self.folks[f].species();
            if sp.living {
                self.folks[f].leak[p] = (self.folks[f].leak[p] + 0.012 + l.depth * 0.004).min(0.35);
                self.folks[f].wound[p] = l.la;
            }
            let at = self.phys.to_world(l.a, l.la);
            self.gush(at, V2::ZERO, 80.0, 12, sp.juice, sp.living);
            self.noise(Sfx::Squirt, at, 0.6, 1.0);
        }
    }

    /// A blade went further in.
    fn deeper(&mut self, l: &Link, entry: V2, dir: V2, deep: f32) {
        if self.objs[l.a as usize].kind == Kind::Land {
            return;
        }
        let mut core = 0;
        let mut d = l.depth.max(0.0);
        while d <= deep {
            let p = self.to_px(l.a, entry + dir * d);
            let (x, y) = (p.x.floor() as i32, p.y.floor() as i32);
            let s = &self.objs[l.a as usize].spr;
            if s.inside(x, y) && s.mat[(y * s.w + x) as usize] & CORE_ZONE != 0 {
                core += 1;
            }
            self.scar(l.a, x, y);
            d += 1.0;
        }
        if let Act::Inject(b) = self.objs[l.b as usize].act() {
            if deep > 1.2 && !self.objs[l.b as usize].on {
                self.objs[l.b as usize].on = true;
                self.noise(Sfx::Inject, entry, 0.8, 1.0);
                self.inject(l.a, b);
            }
            return self.hurt(l.a, 0.01, entry, false);
        }
        self.hurt(l.a, (deep - l.depth.max(0.0)) * 0.028, entry, true);
        self.core_hit(l.a, core as f32 * 0.6);
    }

    /// Damage to the middle of a part, where the important things are.
    fn core_hit(&mut self, id: Id, n: f32) {
        if n <= 0.0 {
            return;
        }
        if let Some((f, p)) = self.limb(id) {
            let k = &mut self.folks[f];
            match p {
                HEAD => k.wick -= n * 0.13,
                CHEST => k.seed = (k.seed - n * 0.1).max(0.0),
                _ => {}
            }
        }
    }

    // ---- bullets ------------------------------------------------------------------------

    pub(super) fn run_shots(&mut self) {
        let mut shots = std::mem::take(&mut self.shots);
        let mut rays = Vec::new();
        let mut done: Vec<Id> = Vec::new();
        for s in &mut shots {
            s.age += DT;
            s.tail = s.p;
            let from = s.p;
            let mut left = DT;
            let mut hops = 0;
            while left > 1e-5 && s.e > 0.0 && hops < 5 {
                hops += 1;
                let to = s.p + s.v * left;
                self.phys.raycast_all(s.p, to, &mut rays);
                let d = to - s.p;
                let mut turned = false;
                done.clear();
                for h in &rays {
                    if h.body == s.from || done.contains(&h.body) || !self.phys.bodies[h.body as usize].alive {
                        continue;
                    }
                    done.push(h.body);
                    let at = s.p + d * h.t;
                    let fate = if self.objs[h.body as usize].real() { self.bore(s, h.body, at, h.n) } else { self.hit_ground(s, h.body, at, h.n) };
                    match fate {
                        Fate::Through => {}
                        Fate::Stopped => {
                            s.e = 0.0;
                            s.p = at;
                            break;
                        }
                        Fate::Bounced(v) => {
                            left *= 1.0 - h.t;
                            s.p = at + h.n * 0.8;
                            s.v = v;
                            s.e *= 0.5;
                            s.from = NONE;
                            turned = true;
                            break;
                        }
                    }
                }
                if s.e <= 0.0 {
                    break;
                }
                if !turned {
                    s.p = to;
                    left = 0.0;
                }
            }
            self.shot_meets_liquid(s, from);
            if s.ammo == Ammo::Rail {
                // The whole way at once, and the air glows where it went.
                let lim = self.map.bounds;
                let (d, l) = (s.p - from).norm_len();
                let mut x = 0.0;
                while x < l.min(4200.0) {
                    let p = from + d * x;
                    if p.x > 0.0 && p.x < lim.x && p.y > -200.0 {
                        let c = if self.rng.chance(0.4) { 0xffffff } else { 0x7ae8ff };
                        let v = self.rng.in_disc() * 9.0;
                        self.bit(BitK::Star, p, v, lit(c, 255), 1.0, 0.7);
                    }
                    x += 7.0;
                }
                self.beams.push(Beam { a: from, b: s.p, c: 0xc8f8ff, wide: 3 });
            }
            if let Some(q) = self.in_water(s.p) {
                s.v *= 0.72;
                s.e *= 0.8;
                if self.in_water(s.tail).is_none() {
                    self.ripple(q, s.p.x, 60.0);
                    let top = self.map.pools[q].top;
                    let (drop, c) = self.pool_drop(q);
                    self.spray(drop, v2(s.p.x, top - 2.0), v2(0.0, -90.0), 60.0, 10, c, 1.0);
                }
                if s.v.len2() < 200.0 * 200.0 {
                    s.e = 0.0;
                }
            }
        }
        let lim = self.map.bounds;
        shots.retain(|s| s.e > 0.0 && s.age < 2.0 && s.p.x > -50.0 && s.p.x < lim.x + 50.0 && s.p.y > -3000.0 && s.p.y < lim.y + 50.0);
        shots.append(&mut self.shots);
        self.shots = shots;
    }

    fn hit_ground(&mut self, s: &Shot, id: Id, at: V2, n: V2) -> Fate {
        let skin = self.ground(id).unwrap_or(Skin::Soil);
        let dir = s.v.norm();
        let head_on = -dir.dot(n);
        let c = skin.dust();
        self.spray(BitK::Dust, at, n * 40.0, 50.0, 5, c, 0.7);
        let hard = skin.hard();
        if s.ammo == Ammo::Rail {
            for y in -6i32..=6 {
                for x in -6i32..=6 {
                    let k = 1.0 - (x as f32).span(y as f32) / 7.0;
                    if k > 0.0 {
                        self.land.stain(at.x as i32 + x, at.y as i32 + y, 0x15101c, k);
                    }
                }
            }
            self.spray(BitK::Dust, at, n * 120.0, 160.0, 26, c, 1.2);
            self.spray(BitK::Spark, at, n * 160.0, 200.0, 22, lit(0x8af0ff, 255), 0.6);
            self.flash(at, 150.0, [0.6, 1.2, 1.6], 0.15);
            self.noise(Sfx::StoneBreak, at, 0.9, 0.8);
            self.jolt(2.5);
            return Fate::Stopped;
        }
        let into = at + dir * 1.5;
        for (dx, dy) in [(0, 0), (1, 0), (0, 1), (-1, 0), (0, -1)] {
            self.land.stain(into.x as i32 + dx, into.y as i32 + dy, 0x15101c, if dx == 0 && dy == 0 { 0.75 } else { 0.35 });
        }
        if hard {
            self.spray(BitK::Spark, at, n * 60.0, 90.0, 4, lit(0xffd75e, 255), 0.3);
            if head_on < 0.45 && self.rng.chance(0.6) {
                self.noise(Sfx::Ricochet, at, 0.5, 1.0);
                return Fate::Bounced(self.deflect(s.v, n));
            }
        }
        if s.ammo == Ammo::Nail {
            self.noise(Sfx::Wood, at, 0.3, 1.6);
        } else {
            self.noise(if hard { Sfx::Stone } else { Sfx::Soft }, at, 0.3, 1.4);
        }
        Fate::Stopped
    }

    fn deflect(&mut self, v: V2, n: V2) -> V2 {
        let r = v - n * (2.0 * v.dot(n));
        Rot::new(self.rng.sf() * 0.12).mul(r) * 0.62
    }

    /// Send a bullet through an object, pixel by pixel.
    fn bore(&mut self, s: &mut Shot, id: Id, at: V2, n: V2) -> Fate {
        let dir = s.v.norm();
        let q = self.phys.bodies[id as usize].rot;
        let d = q.inv_mul(dir);
        let spr = self.objs[id as usize].spr.clone();
        let limb = self.limb(id);
        let steel = self.steely(id) && s.full < 1500.0;
        let shell = steel || limb.is_some_and(|(f, _)| self.folks[f].species().skin == Hide::Shell);
        let frozen = self.objs[id as usize].frost > 0.6;
        let sand = self.objs[id as usize].kin() == "sandbag";
        let mut p = self.to_px(id, at) - d * 1.5;
        let start = s.e;
        let mut cells: Vec<(i32, i32)> = Vec::new();
        let mut core = 0.0;
        let mut stopped = false;
        for _ in 0..(spr.w + spr.h + 6) {
            let (x, y) = (p.x.floor() as i32, p.y.floor() as i32);
            if spr.inside(x, y) {
                let m = spr.mat[(y * spr.w + x) as usize];
                if m != 0 {
                    let mat = Mat::from_u8(m);
                    let mut hard = mat.info().hard;
                    if shell && m & CORE_ZONE == 0 {
                        hard = 24.0;
                    }
                    if steel {
                        hard = 1000.0;
                    }
                    if sand {
                        hard = 39.0;
                    }
                    if s.ammo == Ammo::Rail {
                        hard = hard.min(25.0);
                    }
                    if cells.is_empty() && (hard >= 40.0 || shell) && !matches!(s.ammo, Ammo::Nail | Ammo::Rail) {
                        let head_on = -dir.dot(n);
                        let glance = head_on < if shell { 0.8 } else { 0.55 };
                        // Metal turns anything a small gun fires, unless there is powder behind it.
                        let bomb = matches!(self.objs[id as usize].act(), Act::Bomb(_) | Act::Mine | Act::Gas);
                        let plate = if mat == Mat::Metal && !bomb { 260.0 } else { hard * 1.6 };
                        if (glance && self.rng.chance(0.75)) || (hard >= 40.0 && s.e < plate) || mat == Mat::Heavy {
                            self.phys.impulse(id, dir * s.push * 0.8, at);
                            self.scar(id, x, y);
                            self.spray(BitK::Spark, at, n * 80.0, 110.0, 6, lit(0xffe08a, 255), 0.3);
                            self.noise(Sfx::Ricochet, at, 0.6, 1.0);
                            if shell {
                                self.bruise(id, at, 5);
                                self.hurt(id, 0.06, at, false);
                            }
                            self.tell(id, events::What::Shot, s.from);
                            if head_on > 0.9 && self.rng.chance(0.5) {
                                return Fate::Stopped;
                            }
                            return Fate::Bounced(self.deflect(s.v, n));
                        }
                    }
                    s.e -= hard * if frozen { 0.6 } else { 1.0 };
                    core += (m & CORE_ZONE != 0) as i32 as f32;
                    cells.push((x, y));
                    if s.e <= 0.0 {
                        stopped = true;
                        break;
                    }
                }
            }
            p += d;
        }
        if cells.is_empty() {
            return Fate::Through;
        }
        self.tell(id, events::What::Shot, s.from);
        let spent = start - s.e.max(0.0);
        if s.ammo == Ammo::Nail {
            self.nail(id, at, dir);
            return Fate::Stopped;
        }
        let share = (spent / s.full).min(1.0);
        self.phys.impulse(id, dir * s.push * (0.35 + 0.65 * share), at);

        // Things that go bang or pop.
        match self.objs[id as usize].act() {
            Act::Bomb(_) | Act::Mine if spent > 40.0 && self.rng.chance(0.75) => {
                let wait = self.rng.range(0.02, 0.12);
                self.set_off(id, wait);
                return if stopped { Fate::Stopped } else { Fate::Through };
            }
            Act::WaterBomb => {
                self.burst_water(id);
                return Fate::Through;
            }
            Act::Flask(_) => {
                self.spill(id, 999.0);
                return Fate::Through;
            }
            Act::Gas => {
                let hole = self.to_px(id, at);
                let o = &mut self.objs[id as usize];
                if !o.on && o.fill != gear2::EMPTY {
                    o.on = true;
                    o.past = gear2::hole(hole);
                    self.phys.wake(id);
                }
            }
            _ => {}
        }
        let main = self.objs[id as usize].main;
        if matches!(main, Mat::Glass | Mat::Ice) || frozen {
            self.shatter(id, at, n, 1.0);
            return if stopped { Fate::Stopped } else { Fate::Through };
        }

        if let Some(&(x, y)) = cells.iter().find(|&&(x, y)| Mat::from_u8(spr.mat[(y * spr.w + x) as usize]) == Mat::Glass) {
            let p = self.from_px(id, v2(x as f32 + 0.5, y as f32 + 0.5));
            self.smash_panes(id, Some(p));
        }
        // Tear out some of the pixels on the way and rough up the rest.
        let bite = clamp01(0.18 + s.full / 1300.0);
        let last = cells.len() - 1;
        for (i, &(x, y)) in cells.iter().enumerate() {
            let rim = i < 2 || (!stopped && i + 1 >= last);
            if self.rng.chance(if rim { bite + 0.25 } else { bite }) {
                self.pick_out(id, x, y, if i * 2 < last { -dir * 70.0 } else { dir * 110.0 });
            } else {
                self.scar(id, x, y);
            }
            if s.full > 500.0 || (rim && s.full > 250.0) {
                let side = d.perp();
                for k in [-1.0, 1.0] {
                    let q = v2(x as f32 + 0.5, y as f32 + 0.5) + side * k;
                    if self.rng.chance(bite * 0.6) {
                        self.pick_out(id, q.x.floor() as i32, q.y.floor() as i32, dir * 90.0);
                    } else {
                        self.scar(id, q.x.floor() as i32, q.y.floor() as i32);
                    }
                }
            }
        }
        if let Some((f, _)) = limb {
            let sp = self.folks[f].species();
            self.hurt(id, (0.1 + spent / 210.0 + s.full / 1500.0).min(4.0), at, true);
            self.core_hit(id, core);
            let k = (5.0 + spent * 0.07) as usize;
            self.gush(at, -dir * 40.0, 60.0, k / 2, sp.juice, sp.living);
            if !stopped {
                let out = at + dir * cells.len() as f32;
                self.gush(out, dir * 150.0, 80.0, k, sp.juice, sp.living);
            }
            self.noise(Sfx::Squish, at, 0.5, 1.1);
        } else {
            let c = main.info().inside[1];
            self.spray(BitK::Chip, at, -dir * 50.0, 60.0, 4, c, 1.0);
            let s = match main {
                Mat::Wood => Sfx::Wood,
                Mat::Metal | Mat::Heavy => Sfx::Metal,
                Mat::Stone => Sfx::Stone,
                _ => Sfx::Soft,
            };
            self.noise(s, at, 0.4, 1.3);
        }
        if stopped {
            Fate::Stopped
        } else {
            Fate::Through
        }
    }

    /// Remove a single pixel and send it flying.
    pub fn pick_out(&mut self, id: Id, x: i32, y: i32, v: V2) -> bool {
        let o = &self.objs[id as usize];
        if o.proof || self.rules.unbreakable || !o.spr.inside(x, y) {
            return false;
        }
        let i = (y * o.spr.w + x) as usize;
        let c = o.spr.col[i];
        if o.spr.mat[i] == 0 {
            return false;
        }
        let p = self.from_px(id, v2(x as f32 + 0.5, y as f32 + 0.5));
        let s = Arc::make_mut(&mut self.objs[id as usize].spr);
        s.col[i] = 0;
        s.mat[i] = 0;
        let kick = self.rng.in_disc() * 50.0;
        let base = self.phys.bodies[id as usize].vel;
        self.bit(BitK::Chip, p, base + v + kick, c, 1.0, 1.4);
        self.touch_up(id);
        true
    }

    /// Fasten something to whatever is behind it.
    fn nail(&mut self, id: Id, at: V2, dir: V2) {
        let mut rays = Vec::new();
        self.phys.raycast_all(at, at + dir * 34.0, &mut rays);
        let folk = self.objs[id as usize].folk;
        let back = rays.iter().find(|h| h.body != id && (folk == NONE || self.objs[h.body as usize].folk != folk || !self.adjacent(id, h.body)));
        let p = self.to_px(id, at + dir * 0.8);
        self.scar(id, p.x.floor() as i32, p.y.floor() as i32);
        self.noise(Sfx::Clunk, at, 0.5, 1.5);
        if let Some(h) = back {
            let to = h.body;
            self.tie(Tie::Weld, to, id, at, at, true);
        }
        if let Some((f, _)) = self.limb(id) {
            let sp = self.folks[f].species();
            self.hurt(id, 0.14, at, true);
            self.gush(at, -dir * 30.0, 50.0, 6, sp.juice, sp.living);
        }
    }

    fn adjacent(&self, a: Id, b: Id) -> bool {
        self.phys.bodies[a as usize].joints.iter().any(|&j| self.phys.joints[j as usize].other(a) == b)
    }

    // ---- explosions ---------------------------------------------------------------------

    /// Make a bomb go off after `wait` seconds.
    pub fn set_off(&mut self, id: Id, wait: f32) {
        let o = &self.objs[id as usize];
        let b = match o.act() {
            Act::Bomb(b) => b,
            Act::Mine => MINE,
            Act::Gas if o.fill != gear2::EMPTY => GAS,
            _ => return,
        };
        let seeds = if o.kin() == "pomegranate" { 8 } else { 0 };
        let at = self.phys.bodies[id as usize].pos;
        self.broke(id);
        self.kill_set(id);
        self.booms.push(Pending { at, bomb: b, wait, pull: if b.kind == Blast::Pull { 1.1 } else { 0.0 }, seeds, spare: None });
        if b.kind == Blast::Pull {
            self.noise(Sfx::Implode, at, 1.0, 1.0);
        }
    }

    pub(super) fn run_booms(&mut self) {
        if self.booms.is_empty() {
            return;
        }
        let mut now = Vec::new();
        let mut list = std::mem::take(&mut self.booms);
        list.retain_mut(|p| {
            if p.wait > 0.0 {
                p.wait -= DT;
                return true;
            }
            if p.pull > 0.0 {
                p.pull -= DT;
                self.suck(p);
                return true;
            }
            now.push(*p);
            false
        });
        list.append(&mut self.booms);
        self.booms = list;
        for p in now.iter().take(12) {
            self.go_bang(p.at, &p.bomb, p.spare.and_then(|r| self.get(r)));
            for i in 0..p.seeds {
                let a = i as f32 * std::f32::consts::TAU / p.seeds as f32 + self.rng.sf() * 0.3;
                let d = V2::from_ang(a);
                let Some(n) = self.make_item("pomseed", false, p.at + d * 9.0) else { continue };
                let speed = self.rng.range(170.0, 330.0);
                self.phys.bodies[n as usize].vel = d * speed + v2(0.0, -110.0);
                self.phys.bodies[n as usize].w = self.rng.sf() * 12.0;
                let t = self.rng.range(0.6, 1.4);
                let o = &mut self.objs[n as usize];
                (o.on, o.t) = (true, t);
            }
        }
        // A great many at once: spread the rest over the next ticks.
        self.booms.extend(now.iter().skip(12));
    }

    fn suck(&mut self, p: &Pending) {
        let r = p.bomb.radius;
        for id in self.phys.solid_in(Aabb::around(p.at, r)) {
            if !self.phys.bodies[id as usize].movable() {
                continue;
            }
            let b = &self.phys.bodies[id as usize];
            let (d, l) = (p.at - b.pos).norm_len();
            if l > r {
                continue;
            }
            let f = (1.0 - l / r) * 2600.0 + 900.0;
            let force = (d * f + d.perp() * f * 0.35 - b.vel * 2.5) * b.mass;
            self.phys.force(id, force, self.phys.bodies[id as usize].pos);
        }
        for _ in 0..5 {
            let o = self.rng.in_disc().norm() * r * self.rng.range(0.4, 1.0);
            self.bit(BitK::Spark, p.at + o, -o * 3.0, lit(0xb58cff, 255), 1.0, 0.3);
        }
        self.flash(p.at, r * 0.7, [0.35, 0.2, 0.6], 0.06);
        self.hum(Sfx::Air, 900_000, p.at, 0.8, 0.6);
    }

    pub fn explode(&mut self, at: V2, b: &Bomb) {
        self.go_bang(at, b, None);
    }

    fn go_bang(&mut self, at: V2, b: &Bomb, spare: Option<Id>) {
        if b.kind == Blast::Dark {
            return self.black_out(at, b.radius);
        }
        let (r, pow) = (b.radius, b.power);
        let mut near: Vec<(f32, Id)> = Vec::new();
        for id in self.phys.solid_in(Aabb::around(at, r)) {
            if !self.objs[id as usize].real() || spare == Some(id) {
                continue;
            }
            let bb = self.phys.body_aabb(id);
            let q = v2(at.x.clamp(bb.lo.x, bb.hi.x), at.y.clamp(bb.lo.y, bb.hi.y));
            let d = (q - at).len();
            if d < r {
                near.push((d, id));
            }
        }
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        let harsh = matches!(b.kind, Blast::Fire | Blast::Doom | Blast::Pull);
        let (mut bites, mut breaks) = (70, 26);
        // Work out cover first, so the first crate to go doesn't unshield the rest.
        let cover: Vec<f32> = near
            .iter()
            .map(|&(_, id)| {
                let c = self.phys.bodies[id as usize].pos;
                let wall = self.phys.raycast(at, c, |o| {
                    let w = &self.phys.bodies[o as usize];
                    o != id && (w.is_static || w.pinned || w.mass > 240.0)
                });
                if wall.is_some() { 0.2 } else { 1.0 }
            })
            .collect();
        for (&(d, id), cover) in near.iter().zip(cover) {
            let bd = &self.phys.bodies[id as usize];
            if !bd.alive || !self.objs[id as usize].real() {
                continue;
            }
            let f = (1.0 - d / r) * cover;
            let (c, mass, reach) = (bd.pos, bd.mass, bd.reach);
            let out = ((c - at).norm() + v2(0.0, -0.3)).norm();
            // What splashes only has to get its lid off.
            let gentle = if matches!(b.kind, Blast::Splash(_)) { 0.2 } else { 1.0 };
            let v = pow * f * 2.7 * (16.0 / (mass + 16.0)).powf(0.4) * gentle;
            let spin = self.rng.in_disc() * reach * 0.5;
            self.phys.impulse(id, out * (v * mass), c + spin);
            let o = &self.objs[id as usize];
            let (main, act) = (o.main, o.act());
            // Chain reaction.
            if (matches!(act, Act::Bomb(_) | Act::Mine) || (matches!(act, Act::Gas) && o.fill != gear2::EMPTY)) && harsh && f > 0.12 {
                let wait = 0.05 + d / 1500.0 + self.rng.f() * 0.12;
                self.set_off(id, wait);
                continue;
            }
            if matches!(act, Act::Flask(_)) && f > 0.15 {
                self.objs[id as usize].on |= harsh;
                self.spill(id, 999.0);
                continue;
            }
            if matches!(act, Act::WaterBomb | Act::Balloon) && f > 0.2 {
                self.pop(id);
                continue;
            }
            match b.kind {
                Blast::Cold => {
                    self.chill(id, f * 1.7);
                    continue;
                }
                Blast::Sparkle => {
                    self.warm(id, 160.0 * f, 420.0);
                }
                // Only a bang to get the lid off.
                Blast::Splash(_) => continue,
                _ => self.warm(id, 520.0 * f * f, 900.0),
            }
            // Windows are the first to go.
            if harsh && f > 0.06 {
                self.smash_panes(id, None);
            }
            let limb = self.limb(id);
            let steel = self.steely(id);
            if let Some((k, p)) = limb {
                let hit = (f * pow / 430.0).powf(1.6);
                self.hurt(id, hit, c, false);
                // Limbs come off close to the centre.
                let odds = (f * pow - 170.0) / 420.0;
                let j = self.folks[k].joint[p];
                if j != NONE && harsh && !steel && self.rng.chance(odds / self.folks[k].species().tough) {
                    let jt = self.phys.joints[j as usize].clone();
                    self.phys.remove_joint(j);
                    self.limb_off(&jt);
                }
            }
            if harsh && f > 0.42 && bites > 0 && !steel {
                let soak = match main {
                    Mat::Metal => 0.22,
                    Mat::Heavy => 0.0,
                    Mat::Stone => 0.6,
                    Mat::Rubber => 0.5,
                    Mat::Rind | Mat::Flesh | Mat::Core => limb.map_or(0.9, |(k, _)| 0.85 / self.folks[k].species().tough),
                    _ => 1.0,
                };
                let bite = (pow * (f - 0.38) * 0.034 * soak).min(30.0);
                if bite > 1.0 {
                    bites -= 1;
                    let bb = self.phys.body_aabb(id);
                    let q = v2(at.x.clamp(bb.lo.x, bb.hi.x), at.y.clamp(bb.lo.y, bb.hi.y));
                    let px = self.to_px(id, q.lerp(c, 0.12));
                    self.carve(id, px, bite, out * 170.0);
                    if let Some((k, _)) = self.limb(id) {
                        let sp = self.folks[k].species();
                        self.gush(q, out * 120.0, 160.0, (bite * 3.0) as usize, sp.juice, sp.living);
                    }
                }
            }
            if limb.is_none() && main.info().tough.is_finite() && breaks > 0 && v * 0.62 > main.info().tough * 4.0 {
                breaks -= 1;
                let n = -out;
                self.shatter(id, at.lerp(c, 0.8), n, 1.5);
            }
        }
        for q in 0..self.map.pools.len() {
            let pool = self.map.pools[q].clone();
            let (drop, c) = self.pool_drop(q);
            if at.x > pool.x0 - r && at.x < pool.x1 + r && (at.y - pool.top).abs() < r {
                let n = (r / 4.0) as i32;
                for i in -n..=n {
                    let f = 1.0 - (i as f32 / n as f32).abs();
                    self.ripple(q, at.x + i as f32 * 4.0, pow * 0.45 * f);
                }
                for _ in 0..(r * 0.6) as usize {
                    let x = at.x + self.rng.sf() * r * 0.5;
                    if x > pool.x0 && x < pool.x1 {
                        let v = v2(self.rng.sf() * 90.0, -self.rng.range(0.3, 1.0) * pow * 0.9);
                        self.bit(drop, v2(x, pool.top - 2.0), v, c, 2.0, 2.0);
                    }
                }
            }
        }
        self.blast_liquid(at, b);
        if let Blast::Splash(k) = b.kind {
            return self.splash_out(at, k, pow);
        }
        self.show_blast(at, b);
    }

    /// A shell full of liquid bursts.
    fn splash_out(&mut self, at: V2, k: u16, pow: f32) {
        let Some(l) = liquid::liquids().get(k as usize) else { return };
        let c = l.color;
        // Spread out from the start, or thick liquids would hold each other back.
        for i in 0..56 {
            let d = V2::from_ang(i as f32 * 2.4);
            let far = (i as f32 / 56.0).sqrt();
            self.pour(k, at + d * (far * 38.0), d * (pow * (0.25 + 1.15 * far)) + v2(0.0, -pow * 0.45), 2.0, 1, 0);
        }
        self.flash(at, 110.0, if l.glow > 0.0 { [1.3, 0.7, 0.3] } else { [0.4, 0.4, 0.4] }, 0.15);
        self.ring(at, 6.0, 150.0, c, 0.25);
        self.noise(Sfx::Splat, at, 0.9, 0.8);
        self.noise(Sfx::Pop, at, 0.9, 0.7);
        self.jolt(1.5);
    }

    /// Everything with a plug goes dead for a while.
    fn black_out(&mut self, at: V2, r: f32) {
        for id in self.phys.solid_in(Aabb::around(at, r)) {
            let o = &mut self.objs[id as usize];
            let p = self.phys.bodies[id as usize].pos;
            if o.real() && (p - at).len() < r && electric(&o.act()) {
                o.dead = 10.0;
                self.spray(BitK::Spark, p, V2::ZERO, 70.0, 6, lit(0x9ab8ff, 255), 0.4);
            }
        }
        self.flash(at, r * 1.3, [0.5, 0.7, 1.5], 0.35);
        self.ring(at, 10.0, r * 2.6, 0x8ab0ff, 0.4);
        self.ring(at, 4.0, r * 1.3, 0xd0e0ff, 0.6);
        for _ in 0..9 {
            let d = self.rng.in_disc().norm() * r * self.rng.range(0.15, 0.5);
            self.zap_line(at, at + d);
        }
        self.noise(Sfx::Dark, at, 1.0, 1.0);
        self.jolt(1.0);
    }

    fn show_blast(&mut self, at: V2, b: &Bomb) {
        let (r, pow) = (b.radius, b.power);
        let big = (r / 170.0).min(3.0);
        match b.kind {
            Blast::Cold => {
                self.flash(at, r * 1.6, [0.4, 0.9, 1.2], 0.5);
                self.ring(at, 8.0, r * 3.2, 0xbdf0ff, 0.45);
                self.spray(BitK::Cold, at, V2::ZERO, r * 1.6, 90, 0xd6f6ff, 1.0);
                self.spray(BitK::Star, at, V2::ZERO, r * 1.3, 50, lit(0xe8fbff, 120), 1.0);
                self.noise(Sfx::Freeze, at, 1.0, 1.0);
                self.noise(Sfx::Pop, at, 0.7, 0.6);
                return self.jolt(1.5);
            }
            Blast::Sparkle => {
                let hues = [0xff5a7a, 0xffd75e, 0x6fe0ff, 0x9dff7a, 0xd08cff];
                let main = hues[self.rng.below(5)];
                for i in 0..130 {
                    let c = if i % 3 == 0 { 0xfff3c4 } else { main };
                    let v = V2::from_ang(i as f32 * 0.6180 * 6.283) * self.rng.range(60.0, 260.0);
                    self.bit(BitK::Star, at, v, lit(c, 255), if i % 4 == 0 { 2.0 } else { 1.0 }, 1.5);
                }
                let (cr, cg, cb) = rgb(main);
                self.flash(at, r * 3.0, [cr as f32 / 190.0, cg as f32 / 190.0, cb as f32 / 190.0], 0.7);
                self.noise(Sfx::Boom, at, 0.8, 1.5);
                return;
            }
            _ => {}
        }
        let doom = b.kind == Blast::Doom;
        self.flash(at, r * 2.4, [2.2, 1.5, 0.8], if doom { 1.6 } else { 0.38 });
        self.ring(at, 10.0, r * 3.6, 0xfff0c8, 0.32);
        if doom {
            self.ring(at, 30.0, r * 2.4, 0xffd08a, 0.9);
            self.ring(at, 60.0, r * 1.7, 0xffa85a, 1.3);
        }
        let k = big * if doom { 2.2 } else { 1.0 };
        self.spray(BitK::Spark, at, v2(0.0, -60.0), pow * 1.1, (50.0 * k) as usize, lit(0xffe08a, 255), 0.7);
        self.spray(BitK::Ember, at, v2(0.0, -50.0), pow * 0.6, (34.0 * k) as usize, lit(0xff8a3a, 255), 1.8);
        for _ in 0..(26.0 * k) as usize {
            let o = self.rng.in_disc() * r * 0.24;
            let size = self.rng.range(4.0, 10.0) * big.sqrt();
            self.bit(BitK::Flame, at + o, o * 4.0, lit(0xffb84a, 255), size, 0.45);
        }
        for _ in 0..(20.0 * k) as usize {
            let o = self.rng.in_disc() * r * 0.3;
            let size = self.rng.range(4.0, 11.0) * big.sqrt();
            self.bit(BitK::Smoke, at + o, o * 1.8 + v2(0.0, -30.0), 0x4a4350, size, 1.9);
        }
        if doom {
            // A tall, slow column with a cap.
            for i in 0..220 {
                let up = i as f32 / 220.0;
                let wide = if up > 0.7 { 150.0 } else { 34.0 + 30.0 * up };
                let p = at + v2(self.rng.sf() * wide, -up * 420.0 + self.rng.sf() * 24.0);
                let hot = self.rng.chance(0.35 * (1.0 - up * 0.5));
                let size = self.rng.range(9.0, 20.0);
                let drift = self.rng.sf() * 12.0;
                self.bit(if hot { BitK::Flame } else { BitK::Smoke }, p, v2(drift, -46.0 - 30.0 * up), if hot { lit(0xff9a3a, 255) } else { 0x5a4c5c }, size, 3.4);
            }
        }
        // Scorch whatever ground is close.
        let s = (r * 0.2).min(90.0) as i32;
        let mut dirt = 0;
        for y in -s..=s {
            for x in -s..=s {
                let d = (x as f32).span(y as f32) / s as f32;
                if d < 1.0 {
                    let (px, py) = (at.x as i32 + x, at.y as i32 + y);
                    if self.land.solid(px, py) {
                        dirt += 1;
                        let t = (1.0 - d) * 0.9;
                        if hash2(px, py, 12) < t + 0.25 {
                            self.land.stain(px, py, 0x1a141c, t * 0.85);
                        }
                    }
                }
            }
        }
        if dirt > 20 {
            let c = self.land_color(at);
            for _ in 0..(26.0 * k) as usize {
                let v = v2(self.rng.sf() * pow * 0.6, -self.rng.range(0.2, 1.1) * pow * 0.9);
                let size = if self.rng.chance(0.3) { 2.0 } else { 1.0 };
                self.bit(BitK::Chip, at, v, c, size, 1.8);
            }
        }
        let (s, vol) = if doom { (Sfx::Doom, 1.0) } else if r > 190.0 { (Sfx::BigBoom, 1.0) } else { (Sfx::Boom, 1.0) };
        self.noise(s, at, vol, 1.0);
        self.jolt(if doom { 14.0 } else { pow / 85.0 });
    }

    pub(super) fn ring(&mut self, p: V2, r: f32, grow: f32, c: u32, life: f32) {
        self.rings.push(Ring { p, r, grow, c: lit(c, 255), life, max: life });
    }

    /// Colour of the nearest ground below a point.
    fn land_color(&self, p: V2) -> u32 {
        self.phys.raycast(p, p + v2(0.0, 80.0), |o| self.phys.bodies[o as usize].is_static).and_then(|h| self.ground(h.body)).map_or(0x6a5a4a, Skin::dust)
    }

    /// Balloons and water bombs.
    pub fn pop(&mut self, id: Id) {
        let at = self.phys.bodies[id as usize].pos;
        match self.objs[id as usize].act() {
            Act::WaterBomb => self.burst_water(id),
            Act::Flask(_) => self.spill(id, 999.0),
            Act::Balloon => {
                self.noise(Sfx::Pop, at, 0.9, 1.0);
                let spr = self.objs[id as usize].spr.clone();
                let c = spr.col[spr.col.len() / 2 - spr.w as usize / 2] & 0xff_ffff;
                self.spray(BitK::Chip, at, V2::ZERO, 190.0, 18, if c == 0 { 0xe0506a } else { c }, 0.9);
                self.broke(id);
                self.kill(id);
            }
            _ => {}
        }
    }

    pub fn burst_water(&mut self, id: Id) {
        let at = self.phys.bodies[id as usize].pos;
        let v = self.phys.bodies[id as usize].vel * 0.25;
        self.broke(id);
        self.kill(id);
        self.noise(Sfx::Splash, at, 0.9, 1.1);
        for _ in 0..38 {
            let k = self.rng.in_disc() * 150.0 + v2(0.0, -30.0);
            self.pour(liquid::K_WATER, at, v + k, 13.0, 1, 0);
        }
        for _ in 0..50 {
            let k = self.rng.in_disc() * 190.0 + v2(0.0, -50.0);
            let size = if self.rng.chance(0.5) { 2.0 } else { 1.0 };
            let c = if self.rng.chance(0.3) { 0xc8e6f8 } else { 0x6fb4e8 };
            self.bit(BitK::Drop(Brew::Water), at, v + k, c, size, 2.0);
        }
    }
}

pub const MINE: Bomb = Bomb { kind: Blast::Fire, fuse: 0.0, radius: 170.0, power: 460.0, touchy: 1e9 };
const GAS: Bomb = Bomb { kind: Blast::Fire, fuse: 0.0, radius: 200.0, power: 500.0, touchy: 1e9 };


impl Obj {
    /// Can its collision group be reset freely? Not if it came as part of a set.
    fn set_group(&self) -> bool {
        matches!(self.kind, Kind::Item(i) if blade_of(i).is_some())
    }
}
