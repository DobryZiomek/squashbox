//! What flows: the liquids one can pour, and what they do to the world and to each other.

use super::*;
use crate::phys::fluid::{Bead, Flow, GAP, GONE, MOST, RAD};

/// When and how a liquid turns solid.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sets {
    Never,
    /// This many seconds after it was poured.
    After(f32),
    /// Once it is colder than this many degrees.
    Below(f32),
}

#[derive(Clone, Debug)]
pub struct Liquid {
    pub key: &'static str,
    pub name: &'static str,
    pub desc: &'static str,
    pub color: u32,
    /// How much one sees through it, and how much it shines by itself, 0 to 1.
    pub clear: f32,
    pub glow: f32,
    pub flow: Flow,
    /// What it does to things it touches.
    pub brew: Brew,
    /// Degrees C when it is poured.
    pub heat: f32,
    /// About how many seconds a lone drop lasts.
    pub dry: f32,
    pub sets: Sets,
    /// Key of the item it turns into. That one lends its material and colours.
    pub into: &'static str,
}

const WATER: Flow = Flow { mass: 1.0, thick: 0.08, stiff: 0.0, stiffen: 0.0, grip: 0.02, cling: 0.0, pull: 0.02, blend: 0.1, sticky: false };

const NONE_SET: Liquid = Liquid { key: "", name: "", desc: "", color: 0, clear: 0.0, glow: 0.0, flow: WATER, brew: Brew::Plain, heat: 20.0, dry: 20.0, sets: Sets::Never, into: "" };

/// The game's own. Never change the order, the catalogue counts on it.
pub const BASE: &[Liquid] = &[
    Liquid { key: "water", name: "Water", desc: "Wets things, puts out fires, carries wood.", color: 0x3f86b8, clear: 0.62, brew: Brew::Water, sets: Sets::Below(-4.0), into: "icelump", ..NONE_SET },
    Liquid { key: "milk", name: "Milk", desc: "Fresh from the farm. Soothes sore folk.", color: 0xf0e8d8, clear: 0.05, flow: Flow { mass: 1.03, thick: 0.1, ..WATER }, brew: Brew::Milk, sets: Sets::Below(-6.0), into: "icelump", ..NONE_SET },
    Liquid { key: "juice", name: "Juice", desc: "What patchfolk run on. They soak it up when they are low.", color: 0xf08a1f, clear: 0.22, flow: Flow { mass: 1.05, thick: 0.1, ..WATER }, brew: Brew::Juice, sets: Sets::Below(-6.0), into: "icelump", ..NONE_SET },
    Liquid {
        key: "slime",
        name: "Slime",
        desc: "Thick and wobbly. Slows down whatever falls in.",
        color: 0x62c83e,
        clear: 0.34,
        flow: Flow { mass: 1.1, thick: 0.5, stiff: 0.03, grip: 0.4, cling: 0.1, pull: 0.22, blend: 0.02, ..WATER },
        brew: Brew::Slime,
        dry: 60.0,
        ..NONE_SET
    },
    Liquid {
        key: "glue",
        name: "Glue",
        desc: "Things that got some on them stick to whatever they touch.",
        color: 0xf2e2b0,
        clear: 0.1,
        flow: Flow { mass: 1.15, thick: 0.62, stiff: 0.02, grip: 0.95, cling: 0.2, pull: 0.25, blend: 0.02, sticky: true, ..WATER },
        brew: Brew::Glue,
        dry: 90.0,
        ..NONE_SET
    },
    Liquid { key: "toxic", name: "Toxic Waste", desc: "Glows in the dark. Folk wilt in it, plants go wild.", color: 0x9ed622, clear: 0.2, glow: 0.5, flow: Flow { mass: 1.2, thick: 0.16, blend: 0.04, ..WATER }, brew: Brew::Toxic, dry: 60.0, ..NONE_SET },
    Liquid {
        key: "lava",
        name: "Lava",
        desc: "Melts, burns and lights up whatever is near. Turns to rock as it cools.",
        color: 0xff7a1e,
        glow: 1.0,
        flow: Flow { mass: 2.6, thick: 0.45, stiff: 0.012, grip: 0.5, pull: 0.08, blend: 0.0, ..WATER },
        brew: Brew::Lava,
        heat: 1150.0,
        dry: 400.0,
        sets: Sets::Below(720.0),
        into: "basalt",
        ..NONE_SET
    },
    Liquid {
        key: "cement",
        name: "Cement",
        desc: "Runny at first, hard as stone after ten seconds. Holds on to what it touches.",
        color: 0x9a979c,
        flow: Flow { mass: 2.2, thick: 0.4, stiff: 0.012, stiffen: 0.007, grip: 0.7, pull: 0.1, blend: 0.02, sticky: true, ..WATER },
        brew: Brew::Cement,
        dry: 400.0,
        sets: Sets::After(10.0),
        into: "cement",
        ..NONE_SET
    },
    Liquid { key: "nitro", name: "Nitroglycerine", desc: "Goes off when it lands too hard, gets hot or gets shot.", color: 0xeedc86, clear: 0.4, flow: Flow { mass: 1.6, thick: 0.14, blend: 0.03, ..WATER }, brew: Brew::Nitro, dry: 120.0, ..NONE_SET },
    Liquid { key: "oil", name: "Lamp Oil", desc: "Swims on water, and burns there as well.", color: 0x6b4a1c, clear: 0.28, flow: Flow { mass: 0.78, thick: 0.13, blend: 0.03, ..WATER }, brew: Brew::Fuel, dry: 60.0, ..NONE_SET },
    Liquid { key: "acid", name: "Acid", desc: "Eats its way through nearly everything.", color: 0x8aff3a, clear: 0.45, glow: 0.22, flow: Flow { mass: 1.15, thick: 0.08, ..WATER }, brew: Brew::Acid, dry: 14.0, ..NONE_SET },
    Liquid { key: "honey", name: "Honey", desc: "In no hurry at all.", color: 0xe0941c, clear: 0.3, flow: Flow { mass: 1.4, thick: 0.86, stiff: 0.008, grip: 0.8, cling: 0.08, pull: 0.2, blend: 0.02, ..WATER }, brew: Brew::Honey, dry: 120.0, ..NONE_SET },
    Liquid { key: "mercury", name: "Quicksilver", desc: "Metal that runs. Even an anvil has a hard time sinking in it.", color: 0xb4bccb, flow: Flow { mass: 5.6, thick: 0.05, grip: 0.0, pull: 0.3, blend: 0.0, ..WATER }, brew: Brew::Mercury, dry: 400.0, ..NONE_SET },
    Liquid { key: "chill", name: "Liquid Cold", desc: "Steams away in seconds and freezes everything it runs over.", color: 0xbfeaf6, clear: 0.5, glow: 0.12, flow: Flow { mass: 0.85, thick: 0.05, blend: 0.0, ..WATER }, brew: Brew::Frost, heat: -190.0, dry: 5.0, ..NONE_SET },
];

impl Liquid {
    /// Can roots drink it?
    pub fn good_for_plants(&self) -> bool {
        matches!(self.brew, Brew::Water | Brew::Milk | Brew::Juice | Brew::Plain | Brew::Toxic | Brew::Slime)
    }
}

pub const K_WATER: u16 = 0;
pub const K_JUICE: u16 = 2;
pub const K_NITRO: u16 = 8;
pub const K_OIL: u16 = 9;

pub fn liquids() -> &'static [Liquid] {
    &book().liquids
}

pub fn find_liquid(key: &str) -> Option<u16> {
    liquids().iter().position(|l| l.key == key).map(|i| i as u16)
}

/// The liquid that goes with something a can or a syringe holds.
pub fn of_brew(b: Brew) -> u16 {
    liquids().iter().position(|l| l.brew == b).unwrap_or(0) as u16
}

/// Lava from freshly poured to nearly rock.
pub fn lava_color(heat: f32) -> u32 {
    let t = clamp01((heat - 700.0) / 450.0);
    let c = if t > 0.6 { mix(0xff7a1e, 0xffd45a, (t - 0.6) * 2.5) } else { mix(0x7a1c12, 0xff7a1e, t / 0.6) };
    lit(c, (120.0 + 135.0 * t) as u32)
}

/// Bangs per tick, at most.
const BANGS: usize = 6;
/// Every bead gets its turn at chemistry once in this many ticks.
const TURN: usize = 8;

impl Liquid {
    pub fn burns(&self) -> bool {
        self.brew == Brew::Fuel
    }
    /// Would it put out a fire?
    fn quenches(&self) -> bool {
        matches!(self.brew, Brew::Water | Brew::Milk | Brew::Juice | Brew::Slime | Brew::Cement | Brew::Honey)
    }
}

impl Game {
    /// Pour up to `n` beads around a point. Returns how many there was room for.
    pub fn pour(&mut self, k: u16, at: V2, v: V2, spread: f32, n: usize, stroke: u32) -> usize {
        let mut made = 0;
        for _ in 0..n {
            let p = at + self.rng.in_disc() * spread;
            made += self.drop_in(k, p, v, stroke) as usize;
        }
        made
    }

    /// One tick of a steady stream of about `n` beads a tick, just wide and fast enough to let them
    /// all out.
    pub fn stream(&mut self, k: u16, at: V2, dir: V2, n: f32, stroke: u32) -> usize {
        let r = 3.0 + 0.9 * n;
        let v = dir * (n / (2.0 * r / GAP) * GAP * 0.87 / DT).clamp(70.0, 460.0);
        let want = n as usize + self.rng.chance(n.fract()) as usize;
        let mut made = 0;
        for _ in 0..want * 2 {
            if made < want {
                let p = at + dir.perp() * (self.rng.sf() * r) + v * (DT * self.rng.f());
                made += self.drop_in(k, p, v, stroke) as usize;
            }
        }
        made
    }

    /// Whatever still lies in front of a spout has to make room for what comes next.
    pub fn push_along(&mut self, at: V2, dir: V2, speed: f32, r: f32) {
        let mid = at + dir * 5.0;
        let mut near = Vec::new();
        self.fluid.near(mid, r, |i, b| {
            if b.k != GONE && b.v.dot(dir) < speed {
                near.push(i);
            }
        });
        if !near.is_empty() {
            self.fluid.stir(Aabb::around(mid, r));
        }
        for i in near {
            let b = &mut self.fluid.beads[i];
            b.v += dir * (speed - b.v.dot(dir));
        }
    }

    /// Add a single bead if there is room for it.
    fn drop_in(&mut self, k: u16, p: V2, v: V2, stroke: u32) -> bool {
        let l = &liquids()[k as usize];
        if self.land.solid(p.x as i32, p.y as i32) || self.in_water(p).is_some() {
            return false;
        }
        // Full already? Beads that start on top of each other would burst apart.
        let mut close = false;
        self.fluid.near(p, GAP * 0.62, |_, _| close = true);
        if close || self.phys.solid_at(p) {
            return false;
        }
        if self.fluid.beads.len() >= MOST {
            self.recycle();
        }
        let c = mix(l.color, if self.rng.chance(0.5) { 0xffffff } else { 0x000000 }, self.rng.f() * 0.07);
        let mut b = Bead::new(p, v + self.rng.in_disc() * 6.0, k, c);
        b.heat = l.heat;
        b.pour = stroke;
        self.fluid.add(b);
        true
    }

    /// Too much of it: take out one of the oldest beads around.
    fn recycle(&mut self) {
        let n = self.fluid.beads.len();
        let old = (0..24).map(|_| self.rng.below(n)).filter(|&i| self.fluid.beads[i].k != GONE).max_by(|&a, &b| self.fluid.beads[a].age.total_cmp(&self.fluid.beads[b].age));
        if let Some(i) = old {
            self.fluid.remove(i);
        }
    }

    /// Take back a pour. Returns whether anything was left of it.
    pub fn unpour(&mut self, stroke: u32) -> bool {
        let all: Vec<usize> = (0..self.fluid.beads.len()).filter(|&i| self.fluid.beads[i].pour == stroke && self.fluid.beads[i].k != GONE).collect();
        for &i in &all {
            self.fluid.remove(i);
        }
        !all.is_empty()
    }

    /// Wipe up everything around a point.
    pub fn wipe(&mut self, p: V2, r: f32) -> usize {
        let mut all = Vec::new();
        self.fluid.near(p, r, |i, _| all.push(i));
        for &i in &all {
            self.fluid.remove(i);
        }
        all.len()
    }

    /// The liquid at a point, if any.
    pub fn liquid_at(&self, p: V2) -> Option<u16> {
        let mut best = (f32::MAX, None);
        self.fluid.near(p, 4.5, |_, b| {
            let d = (b.p - p).len2();
            if d < best.0 {
                best = (d, Some(b.k));
            }
        });
        best.1
    }

    // ---- one tick -----------------------------------------------------------------------

    pub(super) fn run_liquid(&mut self) {
        if !self.fluid.idle() {
            let mut f = std::mem::take(&mut self.fluid);
            f.step(&mut self.phys, &book().flows, DT);
            self.fluid = f;
            self.run_touches();
            self.react();
            if self.tick % 15 == 0 {
                self.harden();
            }
        }
        self.run_tacky();
    }

    /// Beads against bodies.
    fn run_touches(&mut self) {
        let touches = std::mem::take(&mut self.fluid.touches);
        let all = liquids();
        // Fastest contact per body, for the splash.
        let mut splash: Vec<(Id, f32, u32, u32)> = Vec::new();
        let mut bangs = 0;
        for t in &touches {
            let i = t.bead as usize;
            let b = self.fluid.beads[i];
            if b.k == GONE {
                continue;
            }
            let l = &all[b.k as usize];
            if l.brew == Brew::Nitro && t.v > 190.0 && bangs < BANGS {
                bangs += 1;
                self.bang(i);
                continue;
            }
            // A blob of glue that touches two things at once holds them together.
            if l.brew == Brew::Glue && t.v < 60.0 && (i as u64 + self.tick) % 6 == 0 {
                let mut other = None;
                self.fluid.near(b.p, 8.0, |j, o| {
                    if other.is_none() && o.k == b.k {
                        let a = touches.partition_point(|x| (x.bead as usize) < j);
                        let mut on = touches[a..].iter().take_while(|x| x.bead as usize == j);
                        other = on.find(|x| x.body != t.body).map(|x| (x.body, o.p));
                    }
                });
                if let Some((with, p)) = other {
                    self.bond(with, t.body, (b.p + p) * 0.5);
                }
            }
            let id = t.body;
            if t.v > 130.0 {
                match splash.iter_mut().find(|s| s.0 == id) {
                    Some(s) => {
                        s.1 = s.1.max(t.v);
                        s.2 += 1;
                    }
                    None => splash.push((id, t.v, 1, t.bead)),
                }
            }
            if !self.objs[id as usize].real() {
                continue;
            }
            if (i as u64 + self.tick) % 6 == 0 {
                self.wash(id, l, i);
            }
        }
        for (id, v, n, i) in splash {
            let o = &mut self.objs[id as usize];
            if n < 3 || o.hush > 0.0 {
                continue;
            }
            o.hush = 0.12;
            let b = self.fluid.beads[i as usize];
            let l = &all[(b.k as usize).min(all.len() - 1)];
            let thick = l.flow.thick;
            let s = if thick > 0.3 { Sfx::Splat } else { Sfx::Splash };
            let soft = if self.objs[id as usize].real() { 1.0 } else { 0.5 };
            self.noise(s, b.p, (v / 480.0 * (n as f32 / 9.0).min(1.0)).min(1.0) * soft, 1.15 - l.flow.mass.min(3.0) * 0.12);
        }
        self.fluid.touches = touches;
    }

    /// The pixel of a thing that is closest to a bead lying against it.
    fn skin_near(&self, id: Id, p: V2) -> V2 {
        let s = &self.objs[id as usize].spr;
        let q = self.to_px(id, p);
        let (x, y) = (q.x.floor() as i32, q.y.floor() as i32);
        let mut best = (f32::MAX, q);
        for j in y - 4..=y + 4 {
            for i in x - 4..=x + 4 {
                if s.get(i, j) != 0 {
                    let c = v2(i as f32 + 0.5, j as f32 + 0.5);
                    let d = (c - q).len2();
                    if d < best.0 {
                        best = (d, c);
                    }
                }
            }
        }
        self.from_px(id, best.1)
    }

    /// One contact between a body and a bead, some ten times a second each.
    fn wash(&mut self, id: Id, l: &Liquid, i: usize) {
        let b = self.fluid.beads[i];
        let fire = self.objs[id as usize].fire;
        if fire > 0.0 && l.burns() {
            self.fluid.beads[i].heat = 500.0;
        }
        if fire > 0.05 && l.brew == Brew::Nitro {
            return self.bang(i);
        }
        let at = self.skin_near(id, b.p);
        self.soak(id, l.brew, at, 1.0, b.c);
        match l.brew {
            Brew::Acid if !matches!(self.objs[id as usize].main, Mat::Glass) && self.rng.chance(0.12) => self.fluid.remove(i),
            Brew::Lava => {
                self.fluid.beads[i].heat -= 5.0;
                if self.rng.chance(0.04) {
                    self.noise(Sfx::Sizzle, b.p, 0.35, 0.8);
                }
            }
            Brew::Juice => {
                // Drink up.
                if let Some((f, _)) = self.limb(id) {
                    let k = &mut self.folks[f];
                    if k.lit && k.species().living && k.sap < 0.97 && self.rng.chance(0.3) {
                        k.sap += 0.012;
                        self.fluid.remove(i);
                    }
                }
            }
            _ => {}
        }
    }

    /// What happens inside a liquid, and between two of them.
    fn react(&mut self) {
        let all = liquids();
        let n = self.fluid.beads.len();
        let odds = TURN as f32 * DT;
        let (mut bangs, mut burning, mut hiss) = (0, 0, 0);
        let mut i = self.tick as usize % TURN;
        while i < n {
            let at = i;
            i += TURN;
            let b = self.fluid.beads[at];
            if b.k == GONE {
                continue;
            }
            let l = &all[b.k as usize];
            // A pool that came with the place takes it in.
            if !self.map.pools.is_empty() {
                if let Some(q) = self.in_water(b.p) {
                    self.fluid.beads[at].k = GONE;
                    self.ripple(q, b.p.x, 4.0);
                    let into = &all[self.map.pools[q].k as usize];
                    if into.brew == Brew::Lava {
                        // Whatever it was, it goes up in steam or in flames.
                        if l.brew == Brew::Nitro {
                            let bomb = Bomb { kind: Blast::Fire, fuse: 0.0, radius: 60.0, power: 160.0, touchy: 0.0 };
                            self.booms.push(harm::Pending { at: b.p, bomb, wait: 0.0, pull: 0.0, seeds: 0, spare: None });
                        } else if l.burns() {
                            self.bit(BitK::Fire, b.p, v2(0.0, -40.0), lit(0xffb84a, 255), 3.0, 0.7);
                        } else if l.brew != Brew::Lava {
                            self.steam(b.p, 2);
                            hiss += 1;
                        }
                    } else if l.brew == Brew::Lava {
                        self.steam(b.p, 4);
                        self.bit(BitK::Chip, b.p, V2::ZERO, 0x3a343c, 2.0, 2.0);
                        hiss += 1;
                    }
                    continue;
                }
            }
            let crowd = b.crowd();
            let lone = crowd < 0.3;
            if lone && self.rng.chance(odds / l.dry) {
                self.leave_mark(b.p, b.c, l);
                self.fluid.remove(at);
                continue;
            }
            // Back to the temperature of the room, sooner at the edge than in the middle.
            let edge = (1.1 - crowd).clamp(0.05, 1.0);
            let mut heat = b.heat;
            match l.brew {
                Brew::Lava => heat -= odds * (7.0 + 130.0 * edge * edge),
                Brew::Frost => heat += odds * 6.0,
                _ if heat > 250.0 && l.burns() => {}
                _ => heat += (self.map.temp - heat) * (odds * 0.12),
            }
            // Meeting something else.
            let hot = l.brew == Brew::Lava;
            let cold = l.brew == Brew::Frost;
            let flame = l.burns() && heat > 250.0;
            if hot || cold || flame || heat > 90.0 {
                let mut near = [0usize; 6];
                let mut m = 0;
                self.fluid.near(b.p, 7.5, |j, o| {
                    if m < near.len() && j != at && (o.k != b.k || flame) {
                        near[m] = j;
                        m += 1;
                    }
                });
                for &j in &near[..m] {
                    let o = self.fluid.beads[j];
                    let ol = &all[o.k as usize];
                    if ol.brew == Brew::Nitro && (hot || flame) {
                        self.fluid.beads[j].heat = 900.0;
                    } else if ol.burns() && (hot || flame) {
                        self.fluid.beads[j].heat = o.heat.max(420.0);
                    } else if hot && ol.quenches() {
                        // Rock and steam.
                        heat -= 150.0;
                        self.steam(o.p, 1);
                        self.fluid.remove(j);
                        hiss += 1;
                    } else if flame && ol.quenches() && self.rng.chance(0.25) && o.p.y < b.p.y {
                        // Poured on top it smothers the fire. From below it can't.
                        heat = 60.0;
                        self.steam(o.p, 1);
                    } else if cold && ol.brew != Brew::Frost {
                        self.fluid.beads[j].heat = o.heat - if ol.brew == Brew::Lava { 90.0 } else { 14.0 };
                        heat += 4.0;
                    }
                }
            }
            if self.fluid.beads[at].k == GONE {
                continue;
            }
            self.fluid.beads[at].heat = heat;
            match l.brew {
                Brew::Nitro if heat > 170.0 => {
                    if bangs < BANGS {
                        bangs += 1;
                        self.bang(at);
                    }
                }
                Brew::Frost => {
                    if self.rng.chance(0.1) {
                        self.bit(BitK::Cold, b.p, v2(self.rng_disc(14.0).x, -8.0), 0xd6f6ff, 1.5, 0.9);
                    }
                    if self.rng.chance(odds / 14.0) {
                        self.fluid.remove(at);
                    }
                }
                Brew::Toxic if crowd < 0.8 && self.rng.chance(0.004) => self.bit(BitK::Bubble, b.p - v2(0.0, 3.0), v2(0.0, -14.0), lit(0xc8f05a, 120), 2.0, 0.7),
                Brew::Lava if edge > 0.2 && self.rng.chance(0.006) => self.bit(BitK::Ember, b.p, v2(self.rng_disc(26.0).x, -46.0), lit(0xffa03a, 255), 1.0, 1.2),
                _ if flame => {
                    burning += 1;
                    if crowd < 0.95 {
                        let v = v2(self.rng.sf() * 9.0, -self.rng.range(12.0, 34.0));
                        let size = self.rng.range(1.8, 3.6);
                        self.bit(BitK::Flame, b.p, v, lit(0xffb84a, 255), size, 0.55);
                        if self.rng.chance(0.08) {
                            self.bit(BitK::Smoke, b.p - v2(0.0, 8.0), v2(0.0, -26.0), 0x453d48, 3.0, 1.5);
                        }
                        if burning % 4 == 1 {
                            for id in self.phys.solid_in(Aabb::around(b.p, 5.0)) {
                                self.warm(id, 22.0, 640.0);
                            }
                        }
                        if self.rng.chance(odds / 3.5) {
                            self.fluid.remove(at);
                        }
                    }
                }
                _ if heat > 115.0 && l.quenches() => {
                    self.steam(b.p, 1);
                    self.fluid.remove(at);
                }
                _ => {}
            }
        }
        if burning > 0 {
            let p = self.cursor;
            let near = self.fluid.beads.iter().filter(|b| b.k != GONE && all[b.k as usize].burns() && b.heat > 250.0).map(|b| b.p).min_by(|a, b| (*a - p).len2().total_cmp(&(*b - p).len2()));
            if let Some(q) = near {
                self.hum(Sfx::Fire, 920_000, q, (0.2 + burning as f32 * 0.03).min(0.9), 0.9);
            }
        }
        if hiss > 0 && self.rng.chance(0.3) {
            self.noise(Sfx::Quench, self.cursor.lerp(self.fluid.beads.first().map_or(self.cursor, |b| b.p), 0.5), 0.35, 0.9);
        }
    }

    fn steam(&mut self, p: V2, n: usize) {
        for _ in 0..n {
            let v = v2(self.rng.sf() * 16.0, -self.rng.range(16.0, 46.0));
            self.bit(BitK::Steam, p, v, 0xdfe4ec, 3.0, 1.2);
        }
    }

    /// The last drop dries up and leaves a stain.
    fn leave_mark(&mut self, p: V2, c: u32, l: &Liquid) {
        let t = match l.brew {
            Brew::Water | Brew::Frost => 0.12,
            _ => 0.5,
        };
        let c = if l.brew == Brew::Water { 0x2a2030 } else { dim(c & 0xff_ffff, 0.8) };
        for (dx, dy) in [(0, 3), (1, 3), (-1, 3), (0, 4), (2, 3)] {
            self.land.stain(p.x as i32 + dx, p.y as i32 + dy, c, t);
        }
    }

    // ---- nitroglycerine -----------------------------------------------------------------

    /// A bead of nitroglycerine goes off, and the ones right next to it with it. The blast then
    /// sets off the next ones, so a big puddle goes up in a wave.
    pub fn bang(&mut self, i: usize) {
        let p = self.fluid.beads[i].p;
        let all = liquids();
        let mut part = vec![i];
        self.fluid.near(p, 14.0, |j, b| {
            if part.len() < 12 && j != i && all[b.k as usize].brew == Brew::Nitro {
                part.push(j);
            }
        });
        let n = part.len() as f32;
        let mid = part.iter().fold(V2::ZERO, |a, &j| a + self.fluid.beads[j].p) * (1.0 / n);
        for j in part {
            self.fluid.remove(j);
        }
        let bomb = Bomb { kind: Blast::Fire, fuse: 0.0, radius: 58.0 + 9.0 * n, power: 150.0 + 27.0 * n, touchy: 0.0 };
        self.booms.push(harm::Pending { at: mid, bomb, wait: 0.0, pull: 0.0, seeds: 0, spare: None });
    }

    /// A blast throws liquids about, and sets off what burns.
    pub(super) fn blast_liquid(&mut self, at: V2, b: &Bomb) {
        if self.fluid.is_empty() {
            return;
        }
        let all = liquids();
        let (r, pow) = (b.radius, b.power);
        let hot = matches!(b.kind, Blast::Fire | Blast::Doom);
        let mut near = Vec::new();
        self.fluid.near(at, r, |i, _| near.push(i));
        for i in near {
            let q = &mut self.fluid.beads[i];
            let (d, l) = (q.p - at).norm_len();
            let f = 1.0 - l / r;
            let out = if b.kind == Blast::Pull { d * -0.4 } else { (d + v2(0.0, -0.35)).norm() };
            q.v = (q.v + out * (pow * 2.0 * f * f / all[q.k as usize].flow.mass.sqrt())).clamp_len(900.0);
            let l = &all[q.k as usize];
            if hot && l.brew == Brew::Nitro && f > 0.15 {
                q.heat = 900.0;
            } else if hot && l.burns() && f > 0.3 {
                q.heat = 500.0;
            } else if b.kind == Blast::Cold {
                q.heat -= 90.0 * f;
            }
        }
        self.fluid.stir(Aabb::around(at, r));
    }

    /// Fire, sparks and freezing mist meet a liquid. Returns whether they went out.
    pub(super) fn bit_meets_liquid(&mut self, k: BitK, p: V2) -> bool {
        let Some(i) = self.fluid.at(p) else { return false };
        let l = &liquids()[self.fluid.beads[i].k as usize];
        match k {
            BitK::Fire | BitK::Flame | BitK::Ember | BitK::Spark => {
                if l.brew == Brew::Nitro {
                    // Decorative flames are too many to let every one of them count.
                    if k != BitK::Flame || self.rng.chance(0.1) {
                        self.fluid.beads[i].heat = 900.0;
                    }
                } else if l.burns() {
                    if k == BitK::Fire || self.rng.chance(0.15) {
                        self.fluid.beads[i].heat = 450.0;
                    }
                } else if l.quenches() {
                    if k == BitK::Fire {
                        self.fluid.beads[i].heat += 6.0;
                    }
                    return k != BitK::Flame;
                }
                false
            }
            BitK::Cold => {
                self.fluid.beads[i].heat -= if l.brew == Brew::Lava { 40.0 } else { 4.0 };
                false
            }
            _ => false,
        }
    }

    // ---- getting hard -------------------------------------------------------------------

    /// Cement that is old enough, lava that is cold enough and water that froze become solid things.
    fn harden(&mut self) {
        let all = liquids();
        let n = self.fluid.beads.len();
        let ready = |b: &Bead| match all[b.k as usize].sets {
            Sets::Never => false,
            // Cement decides as a whole, see below.
            Sets::After(_) => true,
            Sets::Below(t) => b.heat < t,
        };
        let mut seen = vec![false; n];
        for i in 0..n {
            let b = self.fluid.beads[i];
            if seen[i] || b.k == GONE || !ready(&b) {
                continue;
            }
            // Everything of its kind that hangs together, up to a handy size.
            let mut part = vec![i];
            seen[i] = true;
            let mut k = 0;
            let (mut lo, mut hi) = (b.p, b.p);
            while k < part.len() && part.len() < 700 {
                let p = self.fluid.beads[part[k]].p;
                k += 1;
                self.fluid.near(p, 7.2, |j, o| {
                    let (a, z) = (lo.min(o.p), hi.max(o.p));
                    if !seen[j] && o.k == b.k && ready(o) && z.x - a.x < 210.0 && z.y - a.y < 210.0 {
                        seen[j] = true;
                        (lo, hi) = (a, z);
                        part.push(j);
                    }
                });
            }
            let m = part.len() as f32;
            let beads = &self.fluid.beads;
            let speed = part.iter().map(|&j| beads[j].v.len()).sum::<f32>() / m;
            let go = match all[b.k as usize].sets {
                Sets::After(t) => {
                    let age = part.iter().map(|&j| beads[j].age).sum::<f32>() / m;
                    age > t && (speed < 14.0 || age > t * 2.5)
                }
                // Not in crumbs, unless it is stone cold.
                Sets::Below(t) => speed < 60.0 && (part.len() >= 14 || part.iter().map(|&j| beads[j].heat).sum::<f32>() / m < t - 110.0),
                Sets::Never => false,
            };
            if go {
                self.solidify(&part, b.k, lo, hi);
            }
        }
    }

    /// Turn beads into an object of the same shape.
    fn solidify(&mut self, part: &[usize], k: u16, lo: V2, hi: V2) {
        let l = &liquids()[k as usize];
        let Some(item) = find(l.into) else { return };
        let like = picture(item);
        if part.len() < 4 {
            // Not worth an object. Leaves a crumb.
            for &i in part {
                let b = self.fluid.beads[i];
                let c = like.col[like.col.len() / 2];
                self.bit(BitK::Chip, b.p, b.v, if c == 0 { b.c } else { c }, 2.0, 3.0);
                self.fluid.remove(i);
            }
            return;
        }
        const PAD: f32 = 5.0;
        let (ox, oy) = ((lo.x - PAD).floor(), (lo.y - PAD).floor());
        let (w, h) = ((hi.x + PAD - ox).ceil() as i32 + 1, (hi.y + PAD - oy).ceil() as i32 + 1);
        let mut field = vec![0.0f32; (w * h) as usize];
        for &i in part {
            let p = self.fluid.beads[i].p - v2(ox, oy);
            crate::gfx::view::stamp(p, |x, y, f| {
                if x >= 0 && y >= 0 && x < w && y < h {
                    field[(y * w + x) as usize] += f;
                }
            });
        }
        let mut s = Sprite::new(w, h);
        let mat = like.mat.iter().copied().find(|&m| m != 0).map_or(Mat::Stone, Mat::from_u8);
        // Shades of the item's own picture, from dark to bright.
        let mut tones: Vec<u32> = like.col.iter().copied().filter(|&c| c != 0).collect();
        tones.sort_unstable_by_key(|&c| {
            let (r, g, b) = rgb(c);
            r * 3 + g * 6 + b
        });
        tones.dedup();
        let edge = crate::gfx::view::EDGE;
        // It has the shape of the room between the things around it, not of the things as well.
        let near: Vec<(Xf, Id)> = self.phys.solid_in(Aabb { lo, hi }.grow(PAD)).into_iter().map(|id| (self.phys.bodies[id as usize].xf(), id)).collect();
        let taken = |p: V2| near.iter().any(|&(xf, id)| self.phys.body_shapes(id).any(|s| s.poly.has(xf.inv(p))));
        let blue = l.brew != Brew::Water && mat == Mat::Ice;
        for y in 0..h {
            for x in 0..w {
                let f = field[(y * w + x) as usize];
                let (wx, wy) = (ox as i32 + x, oy as i32 + y);
                if f < edge || self.land.solid(wx, wy) || taken(v2(wx as f32 + 0.5, wy as f32 + 0.5)) {
                    continue;
                }
                let top = y == 0 || field[((y - 1) * w + x) as usize] < edge;
                let g = noise2(wx as f32 * 0.13, wy as f32 * 0.13, 5) * 0.5 + noise2(wx as f32 * 0.5, wy as f32 * 0.5, 9) * 0.35 + if top { 0.3 } else { 0.08 };
                let mut c = tones[((g.clamp(0.0, 0.99) + (bayer(x, y) - 0.5) * 0.12).clamp(0.0, 0.99) * tones.len() as f32) as usize];
                if blue {
                    // Frozen milk stays white, frozen juice orange.
                    c = mix(c, l.color, 0.6);
                }
                s.put(x, y, c, mat);
            }
        }
        // Whatever is stuck in it.
        let mut held: Vec<(Id, V2)> = Vec::new();
        let sticky = l.flow.sticky;
        if sticky {
            for id in self.phys.solid_in(Aabb { lo, hi }.grow(RAD + 3.0)) {
                if self.phys.bodies[id as usize].ghost {
                    continue;
                }
                let xf = self.phys.bodies[id as usize].xf();
                let mut best = (4.6, V2::ZERO);
                for &i in part {
                    let p = self.fluid.beads[i].p;
                    let q = xf.inv(p);
                    for sh in self.phys.body_shapes(id) {
                        let g = sh.poly.gap(q).0;
                        if g < best.0 {
                            best = (g, p);
                        }
                    }
                }
                if best.0 < 4.6 {
                    held.push((id, best.1));
                }
            }
        }
        let v = part.iter().fold(V2::ZERO, |a, &i| a + self.fluid.beads[i].v) * (1.0 / part.len() as f32);
        for &i in part {
            self.fluid.remove(i);
        }
        let mid = v2(ox + w as f32 * 0.5, oy + h as f32 * 0.5);
        // Loose bits next to the main piece would be separate things. Leave them out.
        let (lab, sizes) = solid::pieces(&s);
        let Some(big) = (0..sizes.len()).max_by_key(|&i| sizes[i]) else { return };
        for (i, &p) in lab.iter().enumerate() {
            if p != 0 && p as usize != big + 1 {
                s.col[i] = 0;
                s.mat[i] = 0;
            }
        }
        let Some(id) = self.make(Kind::Item(item), Arc::new(s), false, mid, 0.0) else { return };
        self.objs[id as usize].set = self.fresh();
        self.phys.bodies[id as usize].vel = v;
        if mat == Mat::Ice {
            self.objs[id as usize].temp = -20.0;
        } else if l.brew == Brew::Lava {
            self.objs[id as usize].temp = 230.0;
        }
        held.truncate(9);
        for (to, p) in held {
            self.tie(Tie::Bond, to, id, p, p, true);
        }
        let s = match mat {
            Mat::Ice => Sfx::Freeze,
            _ => Sfx::Stone,
        };
        self.noise(s, mid, 0.35, 0.8);
    }

    // ---- glue ---------------------------------------------------------------------------

    /// Hold two things together where they touch.
    fn bond(&mut self, a: Id, b: Id, at: V2) {
        if a == b || self.phys.bodies[a as usize].is_static && self.phys.bodies[b as usize].is_static || !self.phys.bodies[a as usize].alive || !self.phys.bodies[b as usize].alive {
            return;
        }
        let (x, y) = (&self.objs[a as usize], &self.objs[b as usize]);
        if x.folk != NONE && x.folk == y.folk || x.set != 0 && x.set == y.set || self.joined(a, b) {
            return;
        }
        if (self.phys.bodies[a as usize].vel - self.phys.bodies[b as usize].vel).len() > 90.0 {
            return;
        }
        // The land goes first, like everything it is tied to.
        let (a, b) = if self.phys.bodies[b as usize].is_static { (b, a) } else { (a, b) };
        if self.phys.bodies[a as usize].is_static {
            // Two drops at either end hold as well as a hundred.
            let mut n = 0;
            for &j in &self.phys.bodies[b as usize].joints {
                let j = &self.phys.joints[j as usize];
                if j.lock && j.other(b) == NONE {
                    n += 1;
                    if n > 1 || (j.la - at).len() < 14.0 {
                        return;
                    }
                }
            }
        }
        self.tie(Tie::Bond, a, b, at, at, true);
        self.noise(Sfx::Squish, at, 0.45, 1.3);
    }

    /// Things with glue on them stick to whatever they come to rest against.
    fn run_tacky(&mut self) {
        let mut any = false;
        for o in &mut self.objs {
            if o.tacky > 0.0 {
                o.tacky = (o.tacky - DT * 0.05).max(0.0);
                any = true;
            }
        }
        if !any || self.tick % 5 != 0 {
            return;
        }
        let mut jobs = Vec::new();
        for c in &self.phys.contacts {
            let sticky = self.objs[c.ba as usize].tacky.max(self.objs[c.bb as usize].tacky);
            if sticky > 0.25 && c.p[0].sep < 0.8 {
                let p = self.phys.bodies[c.ba as usize].pos0 + c.p[0].ra;
                jobs.push((c.ba, c.bb, p));
            }
        }
        for (a, b, p) in jobs.into_iter().take(24) {
            let held = |id: Id| self.grab.as_ref().is_some_and(|g| g.body == id);
            if held(a) || held(b) {
                continue;
            }
            self.bond(a, b, p);
        }
    }

    /// Slow something down that is stuck in thick stuff.
    pub(super) fn bog(&mut self, id: Id, k: f32) {
        let b = &mut self.phys.bodies[id as usize];
        b.vel *= 1.0 - k;
        b.w *= 1.0 - k;
    }

    /// Everything a bullet goes through between two points: it slows down and sets off what goes off.
    pub(super) fn shot_meets_liquid(&mut self, s: &mut harm::Shot, from: V2) {
        if self.fluid.is_empty() {
            return;
        }
        let d = s.p - from;
        let n = (d.len() / 7.0).ceil().clamp(1.0, 24.0) as usize;
        let mut inside = false;
        for k in 1..=n {
            let p = from + d * (k as f32 / n as f32);
            let Some(i) = self.fluid.at(p) else {
                inside = false;
                continue;
            };
            let b = self.fluid.beads[i];
            let l = &liquids()[b.k as usize];
            if l.brew == Brew::Nitro {
                self.bang(i);
                continue;
            }
            let v = s.v.norm() * 90.0;
            self.fluid.beads[i].v = (b.v + v + v2(0.0, -40.0)).clamp_len(500.0);
            self.fluid.stir(Aabb::around(p, 8.0));
            s.e *= 0.965;
            s.v *= 0.982;
            if !inside {
                inside = true;
                self.spray(BitK::Drop(Brew::Plain), p, v2(0.0, -70.0) - s.v.norm() * 30.0, 50.0, 4, b.c & 0xff_ffff, 0.7);
            }
        }
        if s.v.len2() < 260.0 * 260.0 {
            s.e = 0.0;
        }
    }
}
