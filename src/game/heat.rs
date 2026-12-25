//! Fire, frost, water, electricity and what the potions do.

use super::*;
use crate::art::folk::{part::*, Skin, CORE_ZONE, SCAR};

impl Game {
    /// Heat something up by `amount` degrees, but never beyond `cap`.
    pub fn warm(&mut self, id: Id, amount: f32, cap: f32) {
        let m = self.phys.bodies[id as usize].mass;
        let o = &mut self.objs[id as usize];
        if !o.real() {
            return;
        }
        let k = (9.0 / m.max(1.0)).sqrt().clamp(0.22, 1.6);
        if o.temp < cap {
            o.temp = (o.temp + amount * k).min(cap);
        }
        o.frost = (o.frost - amount * 0.004).max(0.0);
        if o.wet > 0.0 {
            // Water has to boil off first.
            o.wet = (o.wet - amount * 0.0016).max(0.0);
            o.temp = o.temp.min(110.0 + (1.0 - o.wet) * 200.0);
        }
        if cap > 250.0 && amount > 2.0 {
            if let Some((f, HEAD)) = self.limb(id) {
                if !self.folks[f].lit {
                    self.relight(f);
                }
            }
        }
    }

    pub fn chill(&mut self, id: Id, amount: f32) {
        let m = self.phys.bodies[id as usize].mass;
        let o = &mut self.objs[id as usize];
        if !o.real() {
            return;
        }
        let k = (10.0 / m.max(1.0)).sqrt().clamp(0.3, 1.5);
        o.temp = (o.temp - amount * 90.0 * k).max(-120.0);
        o.fire = (o.fire - amount * 1.5).max(0.0);
        let before = o.frost;
        o.frost = (o.frost + amount * 0.55 * k * (1.0 + o.wet)).min(1.0);
        if before < 0.6 && o.frost >= 0.6 {
            let p = self.phys.bodies[id as usize].pos;
            self.noise(Sfx::Freeze, p, 0.35, 1.3);
        }
    }

    /// Luffas are sponges: slow to fill, slow to dry, and no good at floating once they are full.
    pub(super) fn spongy(&self, id: Id) -> bool {
        self.folks.get(self.objs[id as usize].folk as usize).is_some_and(|k| k.species().skin == Skin::Fibre)
    }

    /// Soak towards a wetness level.
    pub fn wetten(&mut self, id: Id, level: f32) {
        let slow = self.spongy(id);
        let o = &mut self.objs[id as usize];
        let gulp = if slow && o.fire <= 0.0 { 0.003 } else { 0.06 };
        o.wet = o.wet.max(level.min(o.wet + gulp));
        o.oil = (o.oil - 0.004).max(0.0);
        if o.temp > 60.0 {
            o.temp -= (o.temp - 60.0) * 0.05;
        }
        if o.fire > 0.0 && o.wet > 0.25 {
            self.douse(id);
        }
    }

    /// Put a fire out with a hiss.
    pub fn douse(&mut self, id: Id) {
        let o = &mut self.objs[id as usize];
        if o.fire <= 0.0 {
            return;
        }
        o.fire = 0.0;
        o.temp = o.temp.min(90.0);
        let p = self.phys.bodies[id as usize].pos;
        self.noise(Sfx::Quench, p, 0.6, 1.0);
        for _ in 0..8 {
            let v = v2(self.rng.sf() * 18.0, -self.rng.range(14.0, 44.0));
            self.bit(BitK::Steam, p + self.rng_disc(6.0), v, 0xdfe4ec, 3.0, 1.1);
        }
    }

    pub(super) fn rng_disc(&self, r: f32) -> V2 {
        let i = self.bits.len() as i32;
        v2(hash2(i, self.tick as i32, 1) - 0.5, hash2(i, self.tick as i32, 2) - 0.5) * (r * 2.0)
    }

    pub fn ignite(&mut self, id: Id) -> bool {
        let o = &mut self.objs[id as usize];
        let can = o.main.info().ignite.is_finite() || o.oil > 0.05;
        if !o.real() || !can || o.fire > 0.0 {
            return false;
        }
        if o.wet > 0.35 || o.frost > 0.4 {
            return false;
        }
        o.fire = 0.25;
        o.temp = o.temp.max(o.main.info().ignite.min(400.0) + 40.0);
        let p = self.phys.bodies[id as usize].pos;
        self.noise(Sfx::Ignite, p, 0.45, 1.0);
        true
    }

    /// A drop of something lands on an object.
    pub fn soak(&mut self, id: Id, brew: Brew, at: V2, size: f32, c: u32) {
        let k = size * (90.0 / self.objs[id as usize].count.max(20) as f32).clamp(0.05, 1.0);
        match brew {
            Brew::Water => {
                self.wetten(id, 1.0);
                let o = &mut self.objs[id as usize];
                o.wet = (o.wet + k * 0.05).min(1.0);
                self.phys.wake(id);
            }
            Brew::Fuel => {
                let o = &mut self.objs[id as usize];
                o.oil = (o.oil + k * 0.12).min(1.0);
                if o.fire > 0.0 {
                    o.fire = (o.fire + 0.1).min(1.4);
                }
            }
            Brew::Acid => {
                let p = self.to_px(id, at);
                if self.rng.chance(0.4) {
                    self.carve(id, p, 1.0, V2::ZERO);
                    self.hurt(id, 0.02, at, true);
                }
            }
            Brew::Juice => {
                // Stains, but only the surface, and never the glow of a face.
                let p = self.to_px(id, at);
                self.paint(id, p, c, 0.45);
                if self.objs[id as usize].fire > 0.0 {
                    self.objs[id as usize].fire -= 0.02;
                }
            }
            Brew::Frost => self.chill(id, 0.02),
            Brew::Milk => {
                self.wetten(id, 0.7);
                let p = self.to_px(id, at);
                self.paint(id, p, c, 0.12);
                if let Some((f, _)) = self.limb(id) {
                    let k = &mut self.folks[f];
                    k.acid = (k.acid - 0.01).max(0.0);
                    k.pain = (k.pain - 0.02).max(0.0);
                }
            }
            Brew::Slime | Brew::Honey => {
                self.bog(id, 0.012);
                self.wetten(id, 0.4);
                let p = self.to_px(id, at);
                self.paint(id, p, c, 0.16);
            }
            Brew::Glue => {
                let o = &mut self.objs[id as usize];
                o.tacky = (o.tacky + 0.12).min(1.0);
                self.bog(id, 0.01);
            }
            Brew::Toxic => {
                let p = self.to_px(id, at);
                self.paint(id, p, c, 0.14);
                if self.limb(id).is_some() {
                    self.hurt(id, 0.006, at, false);
                }
            }
            Brew::Lava => {
                // Even where nothing burns, it gets hot enough to eat through.
                let cap = if self.objs[id as usize].main == Mat::Stone { 480.0 } else { 1080.0 };
                self.warm(id, 60.0, cap);
                let o = &self.objs[id as usize];
                let soft = !matches!(o.main, Mat::Stone | Mat::Heavy) && !(o.main == Mat::Metal && o.temp < 900.0);
                if soft && self.rng.chance(0.3) {
                    let p = self.to_px(id, at);
                    self.carve(id, p, 1.4, V2::ZERO);
                }
                if self.limb(id).is_some() {
                    self.hurt(id, 0.05, at, true);
                }
                self.ignite(id);
            }
            Brew::Cement => {
                self.wetten(id, 0.3);
                let p = self.to_px(id, at);
                self.paint(id, p, c, 0.2);
            }
            // Potions get in through the skin, only much more slowly.
            Brew::Zest | Brew::Graft | Brew::Nap | Brew::Fizz | Brew::Steel => {
                let p = self.to_px(id, at);
                self.paint(id, p, c, 0.1);
                if self.limb(id).is_some() && self.rng.chance(0.03) {
                    self.inject(id, brew);
                }
            }
            Brew::Float => {
                if !self.objs[id as usize].weightless && self.rng.chance(0.02) {
                    self.inject(id, brew);
                }
            }
            _ => {}
        }
    }

    /// Tint a pixel of an object.
    fn paint(&mut self, id: Id, p: V2, c: u32, t: f32) {
        let (x, y) = (p.x.floor() as i32, p.y.floor() as i32);
        let s = &self.objs[id as usize].spr;
        for (dx, dy) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
            let (x, y) = (x + dx, y + dy);
            if s.inside(x, y) {
                let i = (y * s.w + x) as usize;
                if s.mat[i] != 0 && s.col[i] >> 24 == 0 {
                    let s = Arc::make_mut(&mut self.objs[id as usize].spr);
                    s.col[i] = mix(s.col[i], c, t).max(1);
                    return;
                }
            }
        }
    }

    /// Put a potion into something, usually a folk.
    pub fn inject(&mut self, id: Id, brew: Brew) {
        if self.fill_up(id, brew) {
            return;
        }
        let Some((f, _)) = self.limb(id) else {
            match brew {
                Brew::Frost => self.chill(id, 1.4),
                Brew::Acid => {
                    let s = &self.objs[id as usize].spr;
                    let c = v2(s.w as f32, s.h as f32) * 0.5;
                    self.carve(id, c, 5.0, V2::ZERO);
                }
                Brew::Float => self.set_weightless(id, true),
                _ => {}
            }
            return;
        };
        let k = &mut self.folks[f];
        match brew {
            Brew::Juice => k.sap = (k.sap + 0.55).min(1.2),
            Brew::Zest => {
                k.zest = 1.0;
                k.nap = 0.0;
                k.stun = 0.0;
                k.pain = 0.0;
                self.relight(f);
                self.folks[f].stun = 0.0;
                self.cry(f, Sfx::Hum, 0.6);
            }
            Brew::Graft => k.graft = 1.0,
            Brew::Steel => {
                k.steel = 30.0;
                let at = self.phys.bodies[id as usize].pos;
                self.noise(Sfx::Heavy, at, 0.5, 1.6);
            }
            Brew::Float => self.set_weightless(id, true),
            Brew::Nap => k.nap = 1.0,
            Brew::Acid => k.acid = 1.0,
            Brew::Fizz => k.fizz = 0.05,
            Brew::Frost => {
                for id in self.folks[f].part {
                    if id != NONE && self.folks[f].part.contains(&id) {
                        self.chill(id, 1.5);
                    }
                }
            }
            _ => {}
        }
        let c = self.folks[f].part[CHEST];
        if c != NONE {
            self.phys.wake(c);
        }
    }

    /// Liquids that are no medicine do the same from the inside as from the outside, only all at once.
    /// Returns false for the others.
    fn fill_up(&mut self, id: Id, brew: Brew) -> bool {
        use Brew::*;
        if !matches!(brew, Water | Fuel | Milk | Slime | Honey | Glue | Toxic | Mercury | Lava | Cement | Nitro) {
            return false;
        }
        let folk = self.limb(id).map(|(f, _)| f);
        let at = self.phys.bodies[id as usize].pos;
        let all: Vec<Id> = folk.map_or(vec![id], |f| self.folks[f].part.into_iter().filter(|&p| p != NONE && self.limb(p).is_some_and(|(g, _)| g == f)).collect());
        for &p in &all {
            let o = &mut self.objs[p as usize];
            match brew {
                // Not enough to put out the light in a head.
                Water => o.wet = o.wet.max(0.6),
                Fuel => o.oil = o.oil.max(0.8),
                Glue => o.tacky = 1.0,
                _ => {}
            }
            if brew == Water {
                self.douse(p);
            }
            self.phys.wake(p);
        }
        match brew {
            Nitro => {
                let bomb = Bomb { kind: Blast::Fire, fuse: 0.0, radius: 95.0, power: 260.0, touchy: 0.0 };
                self.booms.push(harm::Pending { at, bomb, wait: 0.0, pull: 0.0, seeds: 0, spare: None });
            }
            Lava => {
                self.warm(id, 900.0, 1080.0);
                self.ignite(id);
                self.hurt(id, 0.35, at, true);
            }
            Toxic | Mercury => {
                for &p in &all {
                    self.hurt(p, 0.14, at, false);
                }
                self.spray(BitK::Bubble, at, v2(0.0, -30.0), 40.0, 8, lit(0xc8f05a, 90), 0.8);
            }
            _ => {}
        }
        let Some(f) = folk.filter(|&f| self.folks[f].lit) else { return true };
        let k = &mut self.folks[f];
        match brew {
            Milk => (k.pain, k.acid, k.fear) = ((k.pain - 0.6).max(0.0), 0.0, 0.0),
            // Weak in the knees.
            Slime | Honey => k.stun = k.stun.max(2.5),
            // Hard as stone, and just as good at walking.
            Cement => (k.steel, k.stun) = (k.steel.max(8.0), k.stun.max(8.0)),
            Toxic | Mercury => (k.pain, k.stun) = (k.pain.max(1.0), k.stun.max(0.8)),
            _ => {}
        }
        if matches!(brew, Toxic | Mercury | Lava) {
            self.cry(f, Sfx::Ouch, 0.7);
        }
        true
    }

    /// A single blow of electricity: over in a moment, but nobody forgets it that soon.
    pub(super) fn shock(&mut self, id: Id, power: f32) {
        if power <= 0.0 || !self.phys.bodies[id as usize].alive || !self.objs[id as usize].real() {
            return;
        }
        self.electrify(id, power);
        let at = self.phys.bodies[id as usize].pos;
        if let Some((f, _)) = self.limb(id) {
            let k = &mut self.folks[f];
            k.jolt = k.jolt.max((0.3 + 0.4 * power).min(2.0));
            if k.lit {
                k.pain = (k.pain + 0.14 * power).min(1.2);
            }
            self.hurt(id, 0.06 * power, at, false);
        }
        self.warm(id, 12.0 * power, 340.0);
    }

    /// Send a current through something and everything conductive it touches.
    pub fn electrify(&mut self, start: Id, power: f32) {
        let mut seen = vec![start];
        let mut todo = vec![(start, power)];
        while let Some((id, p)) = todo.pop() {
            if p < 0.12 || seen.len() > 70 {
                continue;
            }
            let o = &mut self.objs[id as usize];
            o.volt = o.volt.max(p);
            let (wet, at) = (o.wet, self.phys.bodies[id as usize].pos);
            if let Some((f, part)) = self.limb(id) {
                let k = &mut self.folks[f];
                k.jolt = k.jolt.max(0.3);
                if k.lit {
                    k.pain = (k.pain + 0.012 * p).min(1.2);
                    k.fear = 1.0;
                    if part == HEAD || part == CHEST {
                        k.wick -= 0.003 * p;
                    }
                } else if part == CHEST && self.rng.chance(0.025 * p) {
                    // Sometimes a jolt is just what the doctor ordered.
                    self.relight(f);
                }
                self.phys.wake(id);
                if self.rng.chance(0.06) {
                    self.hurt(id, 0.03 * p, at, false);
                }
                self.warm(id, 2.2 * p * (1.0 + wet), 340.0);
            }
            match self.objs[id as usize].act() {
                Act::Bomb(b) if !self.objs[id as usize].on => {
                    self.objs[id as usize].on = true;
                    self.objs[id as usize].t = b.fuse.min(0.3);
                }
                _ => {}
            }
            if self.rng.chance(0.25) {
                let q = at + self.rng.in_disc() * 7.0;
                self.bit(BitK::Spark, q, self.rng_disc(70.0), lit(0xbdf6ff, 255), 1.0, 0.2);
            }
            let area = self.phys.body_aabb(id).grow(2.0);
            for n in self.phys.solid_in(area) {
                if seen.contains(&n) || !self.objs[n as usize].real() {
                    continue;
                }
                let q = &self.objs[n as usize];
                if q.main.info().conducts || q.wet > 0.35 {
                    seen.push(n);
                    todo.push((n, p * 0.9));
                }
            }
        }
    }

    pub(super) fn run_heat(&mut self) {
        for i in 0..self.objs.len() {
            let o = &self.objs[i];
            if !o.real() {
                continue;
            }
            let calm = o.fire <= 0.0 && o.wet <= 0.0 && o.frost <= 0.0 && o.volt <= 0.0 && o.drip <= 0.0 && (o.temp - self.map.temp).abs() < 1.0;
            if calm {
                continue;
            }
            let id = i as Id;
            self.weather(id);
        }
    }

    /// Everything thermal that happens to one object in a tick.
    fn weather(&mut self, id: Id) {
        let i = id as usize;
        let info = self.objs[i].main.info();
        let dry = if self.objs[i].wet > 0.0 && self.spongy(id) { 0.3 } else { 1.0 };
        let room = self.map.temp;
        let o = &mut self.objs[i];
        o.temp += (room - o.temp) * DT * if o.fire > 0.0 { 0.0 } else { 0.22 };
        o.wet = (o.wet - DT * dry * (0.03 + (o.temp - 20.0).max(0.0) * 0.0012)).max(0.0);
        o.volt = (o.volt - DT * 3.5).max(0.0);
        if o.frost > 0.0 {
            let slow = if o.main == Mat::Ice { 0.0 } else { 0.022 };
            o.frost = (o.frost - DT * (slow + (o.temp - 5.0).max(0.0) * 0.0009)).max(0.0);
        }
        let (temp, wet) = (o.temp, o.wet);
        let pos = self.phys.bodies[i].pos;
        if wet > 0.1 && temp > 85.0 && self.rng.chance(0.2) {
            self.bit(BitK::Steam, pos, v2(0.0, -30.0), 0xdfe4ec, 2.0, 0.9);
        }

        // Severed bits keep dripping for a while.
        let o = &mut self.objs[i];
        if o.drip > 0.0 {
            o.drip -= DT;
            let (c, odds) = (o.sap, (o.drip * 0.14).min(0.5));
            if self.rules.juice && self.rng.chance(odds) && o_living(&self.folks, self.objs[i].folk) {
                let v = self.phys.bodies[i].vel * 0.5 + self.rng.in_disc() * 24.0;
                self.bit(BitK::Drop(Brew::Juice), pos, v, c, 1.0, 2.0);
            }
        }

        // Ice melts.
        if self.objs[i].main == Mat::Ice && temp > 28.0 {
            let n = ((temp - 28.0) * 0.012).clamp(0.05, 4.0);
            self.objs[i].temp -= DT * 30.0;
            self.eat(id, n, |g, id, p| {
                let q = g.from_px(id, p);
                g.bit(BitK::Drop(Brew::Water), q, V2::ZERO, 0x9fd0f0, 1.0, 2.0);
            });
            return;
        }

        let o = &self.objs[i];
        let point = if o.oil > 0.05 { 150.0 } else { info.ignite * if o.folk != NONE { 1.0 / self.folks[o.folk as usize].species().burn.sqrt() } else { 1.0 } };
        if o.fire <= 0.0 {
            if temp > point && self.ignite(id) {
                // Explosives and fire don't mix.
                self.fire_near_bomb(id);
            }
            return;
        }
        self.burn(id);
    }

    fn fire_near_bomb(&mut self, id: Id) {
        if let Act::Bomb(b) = self.objs[id as usize].act() {
            if !self.objs[id as usize].on {
                self.objs[id as usize].on = true;
                self.objs[id as usize].t = b.fuse.min(0.7);
            }
        }
    }

    fn burn(&mut self, id: Id) {
        let i = id as usize;
        self.fire_near_bomb(id);
        let o = &mut self.objs[i];
        let easy = match o.main {
            Mat::Straw | Mat::Paper => 1.5,
            Mat::Cloth => 1.2,
            Mat::Wood => 0.6,
            Mat::Rind | Mat::Flesh | Mat::Core => 0.3,
            Mat::Powder => 1.0,
            _ => 0.4,
        } * if o.folk != NONE { self.folks[o.folk as usize].species().burn } else { 1.0 };
        let top = if o.oil > 0.0 { 1.3 } else { easy.clamp(0.45, 1.0) };
        o.fire = approach(o.fire, top, DT * (0.3 + easy * 0.4));
        o.oil = (o.oil - DT * 0.07).max(0.0);
        o.temp = approach(o.temp, 640.0, DT * 200.0);
        let fire = o.fire;
        let count = o.count as f32;
        if o.oil <= 0.0 && o.main != Mat::Char && !o.main.info().ignite.is_finite() {
            o.fire -= DT * 0.6;
            if o.fire <= 0.0 {
                o.fire = 0.0;
                return;
            }
        }
        let bb = self.phys.body_aabb(id);
        let vel = self.phys.bodies[i].vel;

        // Flames licking off random pixels.
        let want = (count * 0.0065 * fire).clamp(0.12, 3.5) * if self.bits.len() > 5000 { 0.3 } else { 1.0 };
        let n = want as usize + self.rng.chance(want.fract()) as usize;
        for _ in 0..n {
            let s = &self.objs[i].spr;
            let (x, y) = (self.rng.below(s.w as usize) as i32, self.rng.below(s.h as usize) as i32);
            if s.get(x, y) != 0 {
                let p = self.from_px(id, v2(x as f32 + 0.5, y as f32 + 0.5));
                let size = self.rng.range(1.4, 3.2) * (0.6 + fire * 0.7);
                let v = vel * 0.55 + v2(self.rng.sf() * 9.0, -self.rng.range(8.0, 30.0));
                self.bit(BitK::Flame, p, v, lit(0xffb84a, 255), size, 0.5);
                if self.rng.chance(0.1) {
                    self.bit(BitK::Smoke, p - v2(0.0, 6.0), v2(self.rng_disc(6.0).x, -26.0), 0x453d48, size * 1.2, 1.5);
                }
                if self.rng.chance(0.05) {
                    self.bit(BitK::Ember, p, v2(self.rng_disc(30.0).x, -40.0), lit(0xff9a3a, 255), 1.0, 1.3);
                }
            }
        }
        if (self.tick + id as u64) % 8 == 0 {
            for n in self.phys.solid_in(bb.grow(4.0)) {
                if n != id && self.objs[n as usize].real() {
                    // Fire climbs.
                    let above = self.phys.bodies[n as usize].pos.y < self.phys.bodies[i].pos.y;
                    self.warm(n, 46.0 * fire * if above { 1.4 } else { 0.8 }, 620.0);
                }
            }
        }
        if let Some((f, _)) = self.limb(id) {
            let k = &mut self.folks[f];
            k.pain = (k.pain + DT * 0.16 * fire).min(1.2);
            let p = self.objs[i].part as usize;
            k.hp[p] = (k.hp[p] - DT * 0.16 * fire).max(0.0);
            if p == HEAD && k.hp[p] < 0.05 && k.species().living {
                self.snuff(f);
            }
        }

        // Turn to charcoal, then to nothing.
        let rate = (count * 0.0028 * fire * (0.45 + easy)).clamp(0.05, 9.0);
        let n = rate as usize + self.rng.chance(rate.fract()) as usize;
        let mut ate = 0;
        for _ in 0..n * 3 {
            let s = &self.objs[i].spr;
            let k = self.rng.below(s.mat.len());
            let m = s.mat[k];
            if m == 0 {
                continue;
            }
            let mat = Mat::from_u8(m);
            if mat == Mat::Char {
                if self.rng.chance(0.62) {
                    let s = Arc::make_mut(&mut self.objs[i].spr);
                    s.mat[k] = 0;
                    s.col[k] = 0;
                    ate += 1;
                }
            } else if mat.info().ignite.is_finite() {
                let c = s.col[k];
                let s = Arc::make_mut(&mut self.objs[i].spr);
                s.mat[k] = Mat::Char as u8 | (m & (CORE_ZONE | SCAR));
                s.col[k] = mix(dim(c & 0xff_ffff, 0.4), 0x231a1e, 0.6).max(1);
            }
        }
        if ate > 0 {
            self.wear(id, ate);
        }
        let o = &mut self.objs[i];
        if o.main == Mat::Char && o.oil <= 0.0 && (o.count as f32) < o.full as f32 * if o.folk != NONE { 0.62 } else { 0.3 } {
            // Little left to burn.
            o.fire -= DT * 0.9;
            if o.fire <= 0.05 {
                o.fire = 0.0;
                o.temp = 200.0;
            }
        }
        if fire > 0.3 {
            self.hum(Sfx::Fire, 910_000 + (id & 7), self.phys.bodies[i].pos, (0.15 + count / 2600.0).min(0.8) * fire.min(1.0), 1.0);
        }
    }

    /// Count lost pixels, and only rebuild the collision shape once it is worth it.
    fn wear(&mut self, id: Id, n: u32) {
        let o = &mut self.objs[id as usize];
        o.worn += n;
        // The last few pixels always count, or crumbs would linger on unseen.
        if o.worn > 10 + o.count / 14 || o.worn + 5 > o.count {
            o.worn = 0;
            self.touch_up(id);
        }
    }

    /// Nibble pixels off the outside. `n` is how many per tick on average.
    pub(super) fn eat(&mut self, id: Id, n: f32, f: impl Fn(&mut Game, Id, V2)) {
        let k = n as usize + self.rng.chance(n.fract()) as usize;
        let mut ate = 0;
        for _ in 0..k * 6 {
            if ate >= k as u32 {
                break;
            }
            let s = &self.objs[id as usize].spr;
            let (x, y) = (self.rng.below(s.w as usize) as i32, self.rng.below(s.h as usize) as i32);
            if s.get(x, y) == 0 || (s.get(x + 1, y) != 0 && s.get(x - 1, y) != 0 && s.get(x, y + 1) != 0 && s.get(x, y - 1) != 0) {
                continue;
            }
            let i = (y * s.w + x) as usize;
            let s = Arc::make_mut(&mut self.objs[id as usize].spr);
            s.col[i] = 0;
            s.mat[i] = 0;
            ate += 1;
            f(self, id, v2(x as f32 + 0.5, y as f32 + 0.5));
        }
        if ate > 0 {
            self.wear(id, ate);
        }
    }
}

fn o_living(folks: &[folk::Folk], f: u32) -> bool {
    folks.get(f as usize).is_none_or(|k| k.species().living)
}
