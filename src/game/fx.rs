//! Particles, flashes, lightning and noises.

use super::*;
use crate::gfx::view::Dry;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BitK {
    /// Light fluff that hangs in the air.
    Dust,
    /// A broken-off pixel. Bounces.
    Chip,
    /// A drop of something wet.
    Drop(Brew),
    Spark,
    Ember,
    Smoke,
    /// Decorative flame.
    Flame,
    /// Burning fuel that sets things alight.
    Fire,
    /// Freezing mist.
    Cold,
    Steam,
    Bubble,
    Star,
    Zed,
    /// From the gramophone.
    Note,
}

#[derive(Clone, Copy, Debug)]
pub struct Bit {
    pub k: BitK,
    pub p: V2,
    pub v: V2,
    pub c: u32,
    pub size: f32,
    pub life: f32,
    pub max: f32,
}

/// A short-lived light.
#[derive(Clone, Copy, Debug)]
pub struct Flash {
    pub p: V2,
    pub r: f32,
    pub c: [f32; 3],
    pub life: f32,
    pub max: f32,
}

/// An expanding shock wave.
#[derive(Clone, Copy, Debug)]
pub struct Ring {
    pub p: V2,
    pub r: f32,
    pub grow: f32,
    pub c: u32,
    pub life: f32,
    pub max: f32,
}

/// A crooked line of lightning.
#[derive(Clone, Debug)]
pub struct Zap {
    pub pts: Vec<V2>,
    pub life: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Beam {
    pub a: V2,
    pub b: V2,
    pub c: u32,
    pub wide: i32,
}

#[derive(Clone, Copy, Debug)]
pub struct Noise {
    pub s: Sfx,
    pub p: V2,
    pub vol: f32,
    pub pitch: f32,
}

/// A continuous sound, listed again every tick while it lasts.
#[derive(Clone, Copy, Debug)]
pub struct Hum {
    pub s: Sfx,
    pub key: u32,
    pub p: V2,
    pub vol: f32,
    pub pitch: f32,
}

const MOST: usize = 14_000;

impl Game {
    pub fn bit(&mut self, k: BitK, p: V2, v: V2, c: u32, size: f32, life: f32) {
        if self.bits.len() < MOST {
            let life = life * self.rng.range(0.6, 1.25);
            self.bits.push(Bit { k, p, v, c, size, life, max: life });
        }
    }

    /// `n` particles flying off in all directions, plus a common direction.
    #[allow(clippy::too_many_arguments)]
    pub fn spray(&mut self, k: BitK, p: V2, dir: V2, speed: f32, n: usize, c: u32, life: f32) {
        for _ in 0..n.min(MOST - self.bits.len().min(MOST)) {
            let v = dir + self.rng.in_disc() * speed;
            let o = self.rng.in_disc() * 1.5;
            let size = if matches!(k, BitK::Drop(_)) && self.rng.chance(0.4) { 2.0 } else { 1.0 };
            self.bit(k, p + o, v, c, size, life);
        }
    }

    pub fn smoke(&mut self, p: V2, n: usize, spread: f32, size: f32, c: u32) {
        for _ in 0..n.min(MOST - self.bits.len().min(MOST)) {
            let o = self.rng.in_disc() * spread;
            let v = v2(self.rng.sf() * 14.0, self.rng.range(-34.0, -8.0)) + o * 0.8;
            let s = size * self.rng.range(0.6, 1.2);
            self.bit(BitK::Smoke, p + o, v, c, s, 1.6);
        }
    }

    pub fn noise(&mut self, s: Sfx, p: V2, vol: f32, pitch: f32) {
        if self.noises.len() < 40 && vol > 0.02 {
            self.noises.push(Noise { s, p, vol, pitch });
        }
    }
    pub fn hum(&mut self, s: Sfx, key: u32, p: V2, vol: f32, pitch: f32) {
        self.hums.push(Hum { s, key, p, vol, pitch });
    }
    pub fn flash(&mut self, p: V2, r: f32, c: [f32; 3], life: f32) {
        if self.flashes.len() < 60 {
            self.flashes.push(Flash { p, r, c, life, max: life });
        }
    }
    pub fn jolt(&mut self, amount: f32) {
        if self.rules.shake {
            self.shake = (self.shake + amount).min(14.0);
        }
    }

    /// Draw lightning between two points.
    pub fn zap_line(&mut self, a: V2, b: V2) {
        let n = ((b - a).len() / 9.0).ceil().clamp(2.0, 40.0) as usize;
        let side = (b - a).norm().perp();
        let mut pts = vec![a];
        for i in 1..n {
            let t = i as f32 / n as f32;
            pts.push(a.lerp(b, t) + side * self.rng.sf() * 6.0);
        }
        pts.push(b);
        self.zaps.push(Zap { pts, life: 0.09 });
        self.flash(a.lerp(b, 0.5), 60.0 + (b - a).len() * 0.5, [0.35, 0.7, 0.9], 0.09);
        self.flash(b, 50.0, [0.5, 0.9, 1.0], 0.1);
    }

    /// Is this point under a pool's surface? Returns the pool.
    pub fn in_water(&self, p: V2) -> Option<usize> {
        self.map.pools.iter().position(|q| p.x > q.x0 && p.x < q.x1 && p.y > q.top && p.y < q.bottom)
    }

    pub fn run_bits(&mut self) {
        let grav = self.phys.gravity.y * DT;
        let mut bits = std::mem::take(&mut self.bits);
        let mut wet: Vec<(usize, Brew)> = Vec::new();
        let tick = self.tick as usize;
        let mut extra: Vec<Bit> = Vec::new();
        let mut puddles: Vec<(u16, V2, V2, u32)> = Vec::new();
        for (i, b) in bits.iter_mut().enumerate() {
            b.life -= DT;
            if b.life <= 0.0 {
                continue;
            }
            let age = 1.0 - b.life / b.max;
            let (pull, drag) = match b.k {
                BitK::Dust => (0.22, 2.6),
                BitK::Chip => (1.0, 0.25),
                BitK::Drop(_) => (1.0, 0.1),
                BitK::Spark => (0.6, 1.1),
                BitK::Ember => (-0.1, 1.6),
                BitK::Smoke | BitK::Steam => (-0.05, 1.3),
                BitK::Flame => (-0.34, 2.4),
                BitK::Fire => (-0.02, 1.5),
                BitK::Cold => (0.05, 1.8),
                BitK::Bubble => (-0.5, 4.0),
                BitK::Star => (0.18, 1.5),
                BitK::Zed | BitK::Note => (-0.04, 1.0),
            };
            b.v.y += grav * pull;
            b.v *= 1.0 - drag * DT;
            if matches!(b.k, BitK::Ember | BitK::Zed | BitK::Note) {
                b.v.x += ((self.time * 5.0 + i as f32).sin()) * 1.6;
            }
            let to = b.p + b.v * DT;
            let ground = self.land.solid(to.x as i32, to.y as i32);
            if !self.fluid.is_empty() && (i + tick) % 3 == 0 {
                let put_out = match b.k {
                    BitK::Fire | BitK::Flame | BitK::Ember | BitK::Spark | BitK::Cold => self.bit_meets_liquid(b.k, to),
                    // A drop falls into something wet and is gone.
                    BitK::Drop(_) => b.life < b.max * 0.8 && self.fluid.at(to).is_some(),
                    _ => false,
                };
                if put_out {
                    if matches!(b.k, BitK::Fire | BitK::Flame) {
                        b.k = BitK::Steam;
                        b.c = 0xdfe8ee;
                        b.size = 2.0;
                    } else {
                        b.life = 0.0;
                        continue;
                    }
                }
            }
            match b.k {
                BitK::Drop(brew) => {
                    if ground {
                        // Some of it stays as a puddle.
                        if b.size > 1.5 && matches!(brew, Brew::Juice | Brew::Water | Brew::Fuel | Brew::Acid) && self.rng.chance(0.12) {
                            puddles.push((liquid::of_brew(brew), b.p - b.v * (DT * 1.5), b.v * 0.3, b.c));
                        }
                        let c = match brew {
                            Brew::Water => 0x2a2030,
                            Brew::Acid => 0x4a8a2a,
                            _ => dim(b.c, 0.8),
                        };
                        let t = match brew {
                            Brew::Water => 0.16,
                            Brew::Fuel => 0.4,
                            _ => 0.62,
                        };
                        for k in 0..(b.size as i32 * 2).max(1) {
                            self.land.stain(to.x as i32 + k - 1, to.y as i32 + (k & 1), c, t);
                        }
                        b.life = 0.0;
                    } else if (i + tick) % 2 == 0 {
                        wet.push((i, brew));
                    }
                }
                BitK::Fire | BitK::Cold => {
                    if ground {
                        b.v = v2(b.v.x * 0.6 + b.v.y * 0.3 * if i & 1 == 0 { 1.0 } else { -1.0 }, -b.v.y.abs() * 0.2);
                    } else if (i + tick) % 3 == 0 {
                        wet.push((i, if b.k == BitK::Fire { Brew::Fuel } else { Brew::Frost }));
                    }
                }
                BitK::Chip | BitK::Spark => {
                    if ground {
                        // A wall if going straight down would have been fine, otherwise a floor.
                        if !self.land.solid(b.p.x as i32, to.y as i32) {
                            b.v.x *= -0.35;
                        } else {
                            b.v.y *= -0.34;
                            b.v.x *= 0.6;
                        }
                        if b.v.len2() < 160.0 {
                            b.v = V2::ZERO;
                        }
                        continue;
                    }
                }
                BitK::Bubble => {
                    if self.in_water(to).is_none() {
                        b.life = 0.0;
                    }
                }
                BitK::Smoke | BitK::Steam | BitK::Flame | BitK::Dust => {
                    if ground {
                        b.v *= 0.5;
                    }
                }
                _ => {}
            }
            b.p = to;
            if b.k == BitK::Fire && age > 0.85 && self.rng.chance(0.25) {
                extra.push(Bit { k: BitK::Smoke, c: 0x3a3440, size: 3.0, life: 0.9, max: 0.9, v: b.v * 0.4, ..*b });
            }
            if matches!(b.k, BitK::Drop(_) | BitK::Chip | BitK::Spark | BitK::Fire | BitK::Star) && !self.map.pools.is_empty() {
                if let Some(q) = self.in_water(b.p) {
                    if liquid::liquids()[self.map.pools[q].k as usize].brew == Brew::Lava {
                        match b.k {
                            BitK::Chip | BitK::Star => (b.k, b.c, b.life, b.v) = (BitK::Flame, lit(0xffb84a, 255), b.life.min(0.5), v2(0.0, -20.0)),
                            BitK::Drop(Brew::Water | Brew::Milk | Brew::Juice) => (b.k, b.c, b.size, b.v) = (BitK::Steam, 0xdfe8ee, 2.0, v2(0.0, -30.0)),
                            _ => b.life = 0.0,
                        }
                    } else if b.k == BitK::Fire || b.k == BitK::Spark {
                        b.k = BitK::Steam;
                        b.c = 0xdfe8ee;
                        b.size = 2.0;
                    } else if matches!(b.k, BitK::Drop(_)) {
                        self.ripple(q, b.p.x, 3.0);
                        b.life = 0.0;
                    } else {
                        b.v *= 0.9;
                    }
                }
            }
        }
        // Drops landing on things.
        for (i, brew) in wet {
            let b = bits[i];
            let fire = b.k == BitK::Fire;
            let cold = b.k == BitK::Cold;
            let from = b.p - b.v * (DT * 2.0);
            let Some(h) = self.phys.raycast(from, b.p + v2(0.01, 0.01), |o| self.objs[o as usize].real()) else { continue };
            let at = from.lerp(b.p, h.t);
            if fire {
                self.warm(h.body, 30.0, 900.0);
                bits[i].v = bits[i].v * 0.35 + h.n * 30.0;
                if self.rng.chance(0.2) {
                    self.phys.impulse(h.body, b.v * 0.02, at);
                }
            } else if cold {
                self.chill(h.body, 0.07);
                bits[i].v = bits[i].v * 0.3 + h.n * 20.0;
            } else {
                self.soak(h.body, brew, at, b.size, b.c);
                bits[i].life = 0.0;
            }
        }
        for (k, p, v, c) in puddles {
            if self.pour(k, p, v, 0.5, 1, 0) > 0 && k == liquid::K_JUICE {
                // Every kind of folk has its own colour.
                if let Some(b) = self.fluid.beads.last_mut() {
                    b.c = c & 0xff_ffff;
                }
            }
        }
        bits.retain(|b| b.life > 0.0);
        // Anything added while the list was borrowed out comes back in.
        bits.append(&mut self.bits);
        bits.extend(extra);
        self.bits = bits;
        self.flashes.retain_mut(|f| {
            f.life -= DT;
            f.life > 0.0
        });
        self.rings.retain_mut(|r| {
            r.life -= DT;
            r.r += r.grow * DT * (r.life / r.max);
            r.life > 0.0
        });
        self.zaps.retain_mut(|z| {
            z.life -= DT;
            z.life > 0.0
        });
    }

    /// Push the water surface down around `x`.
    pub fn ripple(&mut self, pool: usize, x: f32, power: f32) {
        let i = ((x - self.map.pools[pool].x0) / 4.0) as i32;
        for (d, k) in [(-2, 0.3), (-1, 0.7), (0, 1.0), (1, 0.7), (2, 0.3)] {
            if let Some(c) = self.waves[pool].get_mut((i + d) as usize) {
                c.1 = (c.1 + power * k).clamp(-130.0, 130.0);
            }
        }
    }

    /// What splashes out of a pool.
    pub(super) fn pool_drop(&self, q: usize) -> (BitK, u32) {
        let l = &liquid::liquids()[self.map.pools[q].k as usize];
        (BitK::Drop(l.brew), if l.brew == Brew::Water { 0x9fd0f0 } else { lit(l.color, (l.glow * 255.0) as u32) })
    }

    /// Something lies in a pool, but not of water.
    fn steep(&mut self, id: Id, q: usize) {
        let (l, top) = (&liquid::liquids()[self.map.pools[q].k as usize], self.map.pools[q].top);
        match l.brew {
            Brew::Lava => {}
            Brew::Slime | Brew::Honey | Brew::Glue | Brew::Cement => self.wetten(id, 0.5),
            _ => self.wetten(id, 1.0),
        }
        if (id as u64 + self.tick) % 6 != 0 {
            return;
        }
        if l.brew == Brew::Juice {
            if let Some((f, _)) = self.limb(id) {
                let k = &mut self.folks[f];
                k.sap = (k.sap + 0.004).min(1.0);
            }
        }
        let n = (self.objs[id as usize].count as f32 / 120.0).clamp(2.0, 12.0) as usize;
        for _ in 0..n {
            // From some side straight in, until something is there.
            let s = &self.objs[id as usize].spr;
            let (side, at) = (self.rng.below(4), self.rng.f());
            let (x, y) = ((at * s.w as f32) as i32, (at * s.h as f32) as i32);
            let hit = match side {
                0 => (0..s.h).map(|y| (x, y)).find(|p| s.get(p.0, p.1) != 0),
                1 => (0..s.h).rev().map(|y| (x, y)).find(|p| s.get(p.0, p.1) != 0),
                2 => (0..s.w).map(|x| (x, y)).find(|p| s.get(p.0, p.1) != 0),
                _ => (0..s.w).rev().map(|x| (x, y)).find(|p| s.get(p.0, p.1) != 0),
            };
            let Some((x, y)) = hit else { continue };
            let p = self.from_px(id, v2(x as f32 + 0.5, y as f32 + 0.5));
            if p.y > top {
                self.soak(id, l.brew, p, 1.0, l.color);
                if !self.phys.bodies[id as usize].alive || !self.objs[id as usize].real() {
                    return;
                }
            }
        }
    }

    /// If this is a hull that swims the right way up: the dry space in it, seen from its middle, and
    /// how many pixels of water it pushes away with that.
    pub(super) fn hull(&self, id: Id, top: f32) -> Option<(Aabb, f32)> {
        let o = &self.objs[id as usize];
        if !o.item().is_some_and(|i| i.extra.map_or(matches!(i.key, "boat" | "bathtub"), |e| e.hull)) || o.count * 20 < o.full * 19 {
            return None;
        }
        let b = &self.phys.bodies[id as usize];
        let s = &o.spr;
        let solid = |x: i32, y: i32| s.inside(x, y) && s.get(x, y) != 0;
        // The rim is as high as the lower one of its two sides.
        let half = s.w / 2;
        let rim = |l: i32, r: i32| (0..s.h).find(|&y| (l..r).any(|x| solid(x, y))).unwrap_or(s.h);
        let rim = rim(0, half / 2).max(rim(s.w - half / 2, s.w));
        let bed = (rim..s.h).rev().find(|&y| !solid(half, y))? + 1;
        let left = (0..half).rev().find(|&x| solid(x, (rim + bed) / 2)).unwrap_or(0) + 1;
        let right = (half..s.w).find(|&x| solid(x, (rim + bed) / 2)).unwrap_or(s.w);
        let xf = b.xf();
        let at = |x: i32, y: i32| xf.at(v2(x as f32, y as f32) - o.org);
        // Tipped over, or a wave comes over the side.
        if b.rot.c < 0.6 || at(left, rim).y > top + 1.0 || at(right, rim).y > top + 1.0 {
            return None;
        }
        let deep = clamp01((at(half, bed).y - top) / (bed - rim).max(1) as f32);
        let dry = Aabb::new(left as f32 - o.org.x, rim as f32 - 40.0 - o.org.y, right as f32 - o.org.x, bed as f32 - o.org.y);
        Some((dry, (right - left) as f32 * (bed - rim) as f32 * deep))
    }

    /// The insides of all hulls that float on a pool, for the picture.
    pub(super) fn dry_spots(&self, q: &maps::Pool, list: &[(u32, Id)], place: &impl Fn(Id) -> (V2, Rot)) -> Vec<Dry> {
        let mut out = Vec::new();
        for &(_, id) in list {
            let x = self.phys.bodies[id as usize].pos.x;
            if x < q.x0 || x > q.x1 {
                continue;
            }
            let Some((room, _)) = self.hull(id, q.top) else { continue };
            let o = &self.objs[id as usize];
            let (s, half) = (&o.spr, o.spr.w / 2);
            let (rim, bed) = ((room.lo.y + 40.0 + o.org.y).round() as i32, (room.hi.y + o.org.y).round() as i32);
            let solid = |x: i32, y: i32| s.inside(x, y) && s.get(x, y) != 0;
            // From the inner side of one wall to that of the other, benches and all.
            let rows = (rim..bed).map(|y| {
                let l = (0..half).find(|&x| solid(x, y)).and_then(|l| (l..half).find(|&x| !solid(x, y)));
                let r = (half..s.w).rev().find(|&x| solid(x, y)).and_then(|r| (half..r).rev().find(|&x| !solid(x, y)));
                (l.unwrap_or(half), r.map_or(half, |r| r + 1))
            });
            let rows = rows.collect();
            let (p, rot) = place(id);
            out.push(Dry { p, rot, org: o.org, rim, rows, reach: s.w.max(s.h) as f32 });
        }
        out
    }

    /// Buoyancy, drag and waves.
    pub fn run_water(&mut self) {
        for k in 0..self.waves.len() {
            let w = &mut self.waves[k];
            let n = w.len();
            if w.iter().all(|c| c.0.abs() < 0.02 && c.1.abs() < 0.05) {
                w.fill((0.0, 0.0));
            } else {
                for _ in 0..2 {
                    for i in 0..n {
                        let l = w[i.saturating_sub(1)].0;
                        let r = w[(i + 1).min(n - 1)].0;
                        w[i].1 += ((l + r) * 0.5 - w[i].0) * 0.42 * 30.0 * DT * 4.0 - w[i].0 * 0.9 * DT;
                        w[i].1 *= 0.995;
                    }
                    for c in w.iter_mut() {
                        c.0 = (c.0 + c.1 * DT).clamp(-13.0, 13.0);
                    }
                }
            }
            let (x0, x1, top, bottom) = {
                let q = &self.map.pools[k];
                (q.x0, q.x1, q.top, q.bottom)
            };
            let l = &liquid::liquids()[self.map.pools[k].k as usize];
            let water = l.brew == Brew::Water;
            let (thick, (drop, drop_c)) = (if water { 1.0 } else { 1.0 + l.flow.thick * 5.0 }, self.pool_drop(k));
            let area = Aabb::new(x0, top - 2.0, x1, bottom);
            let all = self.phys.bodies_in(area);
            // Boats and tubs keep the water out for as long as their rim is above it.
            let hulls: Vec<(Id, Aabb, f32)> = all.iter().filter_map(|&id| self.hull(id, top).map(|(b, n)| (id, b, n))).collect();
            for id in all {
                if !self.objs[id as usize].real() {
                    continue;
                }
                let bb = self.phys.body_aabb(id);
                let (under, mut low) = self.phys.below(id, top);
                if under <= 0.0 || bb.center().x < x0 || bb.center().x > x1 {
                    continue;
                }
                let hold = hulls.iter().find(|h| h.0 == id).map(|h| h.2);
                // Whoever sits in one stays dry.
                if hold.is_none() && hulls.iter().any(|h| h.1.has(self.phys.bodies[h.0 as usize].xf().inv(bb.center()))) {
                    continue;
                }
                let o = &self.objs[id as usize];
                let count = o.count as f32;
                let already = o.wet;
                if water {
                    self.wetten(id, 1.0);
                } else {
                    self.steep(id, k);
                }
                // It may be gone by now.
                if !self.phys.bodies[id as usize].alive || !self.phys.bodies[id as usize].awake {
                    continue;
                }
                let b = &self.phys.bodies[id as usize];
                // Displaced water, in the same mass-per-pixel units as the materials.
                let air = if self.spongy(id) { 1.0 - already * 0.85 } else { 1.0 };
                let lift = (count * under * air + hold.unwrap_or(0.0)) * 0.036 * l.flow.mass * self.phys.gravity.y;
                let (vel, w, mass, x) = (b.vel, b.w, b.mass, b.pos.x);
                if hold.is_some() {
                    // It rights itself.
                    let b = &mut self.phys.bodies[id as usize];
                    b.torque -= b.rot.s * lift * bb.size().x * 0.6;
                }
                // A hull is trimmed so that it lies level when it is empty, and whoever is awake treads
                // water. Everything else lies down on it.
                if hold.is_some() {
                    low.x = x;
                } else if self.limb(id).is_some_and(|(f, _)| self.folks[f].lit) {
                    low.x = bb.center().x;
                }
                let drag = vel * (-mass * under * 2.4 * thick) - vel * (vel.len() * under * bb.size().x.max(6.0) * 0.0009);
                self.phys.force(id, v2(0.0, -lift), low);
                self.phys.force(id, drag, self.phys.bodies[id as usize].pos);
                self.phys.bodies[id as usize].torque -= w * self.phys.bodies[id as usize].inertia * under * 2.5;
                let fast = vel.y.abs();
                if under < 0.95 && fast > 40.0 {
                    self.ripple(k, x, vel.y * 0.16);
                    if fast > 110.0 && already < 0.5 {
                        let n = (fast * bb.size().x * 0.004).clamp(3.0, 60.0) as usize;
                        for _ in 0..n {
                            let px = self.rng.range(bb.lo.x, bb.hi.x);
                            let v = v2(self.rng.sf() * 60.0, -self.rng.range(0.2, 0.8) * fast);
                            self.bit(drop, v2(px, top - 2.0), v, drop_c, 1.0, 1.6);
                        }
                        self.noise(if thick > 2.4 { Sfx::Splat } else { Sfx::Splash }, v2(x, top), (fast / 420.0).min(1.0), 1.0);
                        if l.brew == Brew::Nitro && fast > 190.0 && self.booms.len() < 6 {
                            let bomb = Bomb { kind: Blast::Fire, fuse: 0.0, radius: 150.0, power: 420.0, touchy: 0.0 };
                            self.booms.push(harm::Pending { at: v2(x, top), bomb, wait: 0.0, pull: 0.0, seeds: 0, spare: None });
                        }
                    }
                }
                if under > 0.9 && self.rng.chance(0.02) {
                    let p = v2(self.rng.range(bb.lo.x, bb.hi.x), bb.center().y);
                    self.bit(BitK::Bubble, p, V2::ZERO, if water { 0xc8e6f8 } else { mix(drop_c, 0xffffff, 0.3) | drop_c & 0xff00_0000 }, 1.0, 3.0);
                }
            }
        }
    }
}
