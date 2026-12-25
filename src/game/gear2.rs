//! The machines, tools and signals that came with version 0.3, and everything that is put
//! together from several pieces.

use super::gear::Now;
use super::*;
use crate::art::folk::part::*;
use std::f32::consts::{FRAC_PI_2, PI};

/// Keys a key switch can listen to.
pub const KEYS: [&str; 6] = ["J", "K", "L", "U", "I", "O"];
/// How many channels a radio has.
pub const CHANNELS: usize = 9;
/// What a chime can play, in half-steps from the lowest note: two octaves without the black keys.
const NOTES: [i32; 15] = [0, 2, 4, 5, 7, 9, 11, 12, 14, 16, 17, 19, 21, 23, 24];
/// Seconds a smoke pot lasts, a flare burns, and a punctured gas bottle flies.
const SMOKE: f32 = 15.0;
const FLARE: f32 = 14.0;
const GAS: f32 = 4.5;
/// What is left in a gas bottle once it has flown.
pub const EMPTY: u16 = 1;

/// Remember where a gas bottle was hit, in its own pixels.
pub fn hole(p: V2) -> u128 {
    1 << 32 | (p.x.clamp(0.0, 999.0) as u128) << 16 | p.y.clamp(0.0, 999.0) as u128
}

/// Which of `n` steps a slider stands on.
pub fn notch(dial: f32, n: usize) -> usize {
    let t = 0.5 + dial.max(0.01).ln() / (2.0 * 3.0f32.ln());
    ((clamp01(t) * n as f32) as usize).min(n - 1)
}

/// The slider in the middle of step `k` of `n`.
pub fn from_notch(k: usize, n: usize) -> f32 {
    ((((k as f32 + 0.5) / n as f32) - 0.5) * 2.0 * 3.0f32.ln()).exp()
}

/// Name of the note a chime plays.
pub fn note_name(dial: f32) -> &'static str {
    ["C", "D", "E", "F", "G", "A", "B", "C'", "D'", "E'", "F'", "G'", "A'", "B'", "C''"][notch(dial, NOTES.len())]
}

fn pitch(half_steps: i32) -> f32 {
    2f32.powf(half_steps as f32 / 12.0)
}

impl Game {
    // ---- putting things together --------------------------------------------------------

    /// Add the other pieces of a composite thing. `id` is its main piece, already in the world.
    pub(super) fn compose(&mut self, key: &str, id: Id, pos: V2, flip: bool, all: &mut Vec<Id>) {
        let side = if flip { -1.0 } else { 1.0 };
        let (w, h) = (self.objs[id as usize].spr.w as f32, self.objs[id as usize].spr.h as f32);
        let (fx, fy) = self.objs[id as usize].fit();
        let at = |x: f32, y: f32| pos + v2((x * fx - w * 0.5) * side, y * fy - h * 0.5);
        let z = self.objs[id as usize].z;
        let own = self.objs[id as usize].key();
        match key {
            "flail" => {
                let Some(b) = self.make_item("flail_ball", flip, at(45.0, 2.5)) else { return };
                if self.tie(Tie::Rope, id, b, at(29.0, 2.5), at(45.0, 2.5), true) {
                    // Made to be swung as hard as anybody can.
                    let j = self.links.last().unwrap().joint;
                    self.phys.joints[j as usize].break_force = 2.0e7;
                }
                all.push(b);
            }
            "cannon" => all.extend(self.axle(id, "wheel_wood", at(44.0, 23.0), 0.0, 1.0)),
            "turret" => {
                let Some(head) = self.make_item("turret_head", flip, at(30.5, 1.5)) else { return };
                let mut j = self.phys.pin_at(id, head, at(20.5, 3.0));
                j.spring = Some(Spring { hz: 6.0, zeta: 1.0, target: 0.0, max: 6.0e6 });
                j.tag = TAG_GEAR;
                self.phys.add_joint(j);
                self.objs[head as usize].z = z + 1;
                all.push(head);
            }
            "servo" => {
                let Some(arm) = self.make_item("servo_arm", flip, at(40.0, 14.0)) else { return };
                let mut j = self.phys.pin_at(id, arm, at(14.0, 14.0));
                j.spring = Some(Spring { hz: 5.0, zeta: 1.0, target: 0.0, max: 9.0e6 });
                j.tag = TAG_GEAR;
                self.phys.add_joint(j);
                self.objs[arm as usize].z = z + 1;
                all.push(arm);
            }
            "hatch" => {
                let Some(panel) = self.make_item("hatch_panel", flip, at(102.0, 8.0)) else { return };
                let p = at(102.0, 8.0);
                let mut j = Joint::new(JKind::Slide, id, panel);
                j.la = self.phys.to_local(id, p);
                j.lb = self.phys.to_local(panel, p);
                j.axis = v2(side, 0.0);
                j.lock = true;
                j.limit = Some((-62.0, 0.0));
                j.motor = Some((90.0, 2.0e6));
                j.tag = TAG_GEAR;
                self.phys.add_joint(j);
                self.objs[panel as usize].z = z - 1;
                all.push(panel);
            }
            "pipe" => {
                let Some(low) = self.make_item("pipe_low", flip, at(50.0, 29.5)) else { return };
                self.fuse(id, low, at(50.0, 16.5));
                all.push(low);
            }
            "funnel" => {
                let Some(other) = self.make_item(own, !flip, at(67.0, 25.0)) else { return };
                self.fuse(id, other, at(43.0, 40.0));
                all.push(other);
            }
            "bridge" => self.string(id, own, 8, 24.0 * fx, flip, pos, 1.4e6, all),
            "chain" => self.string(id, own, 8, 10.0 * fx, flip, pos, 6.0e6, all),
            "wrecker" => {
                let (mut last, mut p) = (id, at(21.0, 2.0));
                for _ in 0..7 {
                    let Some(l) = self.make_item("chain", flip, p) else { return };
                    self.phys.place(l, p - v2(0.0, 5.0), FRAC_PI_2);
                    let mut j = self.phys.pin_at(last, l, p);
                    j.tag = TAG_GEAR;
                    j.break_force = 9.0e6;
                    self.phys.add_joint(j);
                    all.push(l);
                    last = l;
                    p.y -= 10.0;
                }
            }
            "keys" => self.objs[id as usize].dial = from_notch(0, KEYS.len()),
            "radio" => self.objs[id as usize].dial = from_notch(0, CHANNELS),
            _ => {}
        }
    }

    /// Hold two pieces together as if they were one.
    fn fuse(&mut self, a: Id, b: Id, p: V2) {
        let mut j = self.phys.pin_at(a, b, p);
        j.lock = true;
        j.tag = TAG_GEAR;
        self.phys.add_joint(j);
    }

    /// A row of `n` equal pieces around `mid`, each hinged to the one before.
    #[allow(clippy::too_many_arguments)]
    fn string(&mut self, id: Id, key: &str, n: usize, step: f32, flip: bool, mid: V2, strong: f32, all: &mut Vec<Id>) {
        let dir = if flip { -step } else { step };
        let from = mid - v2(dir * (n - 1) as f32 * 0.5, 0.0);
        self.phys.place(id, from + (self.phys.bodies[id as usize].pos - mid), 0.0);
        let mut last = id;
        for k in 1..n {
            let p = from + v2(dir * k as f32, 0.0);
            let Some(b) = self.make_item(key, flip, p) else { return };
            let mut j = self.phys.pin_at(last, b, p - v2(dir * 0.5, 0.0));
            j.tag = TAG_GEAR;
            j.break_force = strong;
            self.phys.add_joint(j);
            all.push(b);
            last = b;
        }
    }

    // ---- small helpers ------------------------------------------------------------------

    /// Is there a pixel of `v` within `r` of a point?
    pub fn has_near(&self, v: Id, p: V2, r: i32) -> bool {
        let q = self.to_px(v, p);
        let (x, y) = (q.x.floor() as i32, q.y.floor() as i32);
        let s = &self.objs[v as usize].spr;
        (-r..=r).any(|b| (-r..=r).any(|a| s.get(x + a, y + b) != 0))
    }

    /// What the tip of a tool touches, not counting whoever holds it.
    fn at_tip(&self, id: Id, tip: V2, r: i32) -> Vec<Id> {
        let holder = self.holder(id).map(|h| self.objs[h as usize].folk);
        let near = self.phys.solid_in(Aabb::around(tip, r as f32 + 1.0));
        let ok = |v: Id| {
            let o = &self.objs[v as usize];
            v != id && o.real() && !self.joined(id, v) && (o.folk == NONE || Some(o.folk) != holder) && self.has_near(v, tip, r)
        };
        near.into_iter().filter(|&v| ok(v)).collect()
    }

    /// The gear joint that leads from a machine to its moving piece.
    fn gear_joint(&self, id: Id) -> Option<u32> {
        self.phys.bodies[id as usize].joints.iter().copied().find(|&j| {
            let j = &self.phys.joints[j as usize];
            j.tag == TAG_GEAR && j.a == id
        })
    }

    /// Has the player got hold of it, or is it tied to something or held by somebody?
    fn held(&self, id: Id) -> bool {
        self.grab.as_ref().is_some_and(|g| g.body == id) || self.links.iter().any(|l| l.a == id || l.b == id)
    }

    /// Smoke between two points.
    fn smoky(&self, a: V2, b: V2) -> bool {
        self.objs.iter().enumerate().any(|(i, o)| {
            o.on && matches!(o.act(), Act::Smoke) && {
                let p = self.phys.bodies[i].pos - v2(0.0, 30.0);
                let d = b - a;
                let t = clamp01((p - a).dot(d) / d.len2().max(1.0));
                (a + d * t - p).len() < 75.0
            }
        })
    }

    /// The nearest living patchfolk that can be seen from a point.
    fn look_out(&self, from: V2, reach: f32, skip: &[Id]) -> Option<V2> {
        let mut best = (reach, None);
        for (f, k) in self.folks.iter().enumerate() {
            if !k.here || !k.lit || !k.species().living {
                continue;
            }
            for p in [CHEST, HEAD] {
                let id = k.part[p];
                if id == NONE {
                    continue;
                }
                let q = self.phys.bodies[id as usize].pos;
                let d = (q - from).len();
                if d >= best.0 {
                    continue;
                }
                let wall = self.phys.raycast(from, q, |o| !skip.contains(&o) && self.objs[o as usize].folk != f as u32 && !matches!(self.objs[o as usize].main, Mat::Glass));
                if wall.is_none() && !self.smoky(from, q) {
                    best = (d, Some(q));
                    break;
                }
            }
        }
        best.1
    }

    /// The glass goes, and what was in it comes out. `hard` = how fast it hit something.
    pub fn spill(&mut self, id: Id, hard: f32) {
        let Some(k) = self.objs[id as usize].holds() else { return };
        self.broke(id);
        let (at, vel) = (self.phys.bodies[id as usize].pos, self.phys.bodies[id as usize].vel);
        let o = &self.objs[id as usize];
        let lit = o.on || o.fire > 0.1;
        let n = (o.count as usize / 9).clamp(20, 60);
        self.kill(id);
        self.noise(Sfx::GlassBreak, at, 0.8, 1.15);
        self.spray(BitK::Chip, at, vel * 0.3, 130.0, 16, 0xd5f2ec, 1.4);
        for _ in 0..n {
            let v = vel * 0.35 + self.rng.in_disc() * 95.0 + v2(0.0, -20.0);
            self.pour(k, at, v, 9.0, 1, 0);
        }
        let l = &liquid::liquids()[k as usize];
        let mut near = Vec::new();
        self.fluid.near(at, 16.0, |i, b| near.extend((b.k == k).then_some(i)));
        if lit && l.burns() {
            for &i in &near {
                self.fluid.beads[i].heat = 520.0;
            }
            self.noise(Sfx::Ignite, at, 0.7, 0.9);
            self.flash(at, 120.0, [1.1, 0.7, 0.3], 0.25);
        }
        if l.brew == Brew::Nitro && (lit || hard > 230.0) {
            if let Some(&i) = near.first() {
                self.bang(i);
            }
        }
    }

    // ---- every tick ---------------------------------------------------------------------

    pub(super) fn gadget(&mut self, id: Id, act: Act, n: &Now) {
        let i = id as usize;
        let &Now { edge, live, side, dial, pos, rot, vel, ahead, up } = n;
        match act {
            // ---- tools -------------------------------------------------------------------
            Act::Drill => {
                if !live {
                    return;
                }
                self.objs[i].t += DT;
                self.hum(Sfx::Saw, id, pos, 0.42, 1.5);
                if self.tick % 3 != 0 {
                    return;
                }
                let tip = self.from_px(id, self.objs[i].pt((49.0, 5.5)));
                let p = tip + ahead * 1.2;
                if self.land.solid(p.x as i32, p.y as i32) {
                    self.spray(BitK::Dust, p, -ahead * 60.0, 50.0, 2, 0x9a969e, 0.6);
                    return;
                }
                for v in self.at_tip(id, p, 3) {
                    // The hole goes on from where it ends, as deep as the bit is long.
                    let deep = (0..18).map(|k| p + ahead * k as f32).find(|&q| self.has_near(v, q, 0)).unwrap_or(p);
                    let q = self.to_px(v, deep);
                    let main = self.objs[v as usize].main;
                    let hard = matches!(main, Mat::Metal | Mat::Heavy | Mat::Stone);
                    if hard {
                        self.spray(BitK::Spark, p, -ahead * 90.0, 90.0, 2, lit(0xffd75e, 255), 0.35);
                    }
                    if main == Mat::Glass {
                        self.shatter(v, p, -ahead, 1.0);
                        continue;
                    }
                    let gone = if hard && self.rng.chance(0.45) { 0 } else { self.carve(v, q, if hard { 2.2 } else { 2.9 }, -ahead * 90.0) };
                    if gone > 0 {
                        // The bit pulls itself in.
                        let m = self.phys.bodies[i].mass;
                        self.phys.impulse(id, ahead * (m * 9.0), pos);
                        if let Some((f, _)) = self.limb(v) {
                            let sp = self.folks[f].species();
                            self.hurt(v, 0.06, p, true);
                            self.gush(p, -ahead * 60.0, 80.0, 4, sp.juice, sp.living);
                        }
                        self.phys.wake(v);
                    }
                }
            }
            Act::Zapper => {
                if !live {
                    return;
                }
                let tip = self.from_px(id, self.objs[i].pt((43.0, 3.5)));
                self.hum(Sfx::Buzz, id, pos, 0.25, 1.4);
                if self.rng.chance(0.3) {
                    let (a, b) = (self.from_px(id, self.objs[i].pt((43.0, 1.0))), self.from_px(id, self.objs[i].pt((43.0, 6.0))));
                    self.zap_line(a, b);
                }
                if self.objs[i].cool > 0.0 {
                    return;
                }
                for v in self.at_tip(id, tip, 4) {
                    self.electrify(v, 1.0);
                    self.objs[i].cool = 0.4;
                    self.noise(Sfx::Zap, tip, 0.6, 1.0);
                    self.flash(tip, 80.0, [0.5, 0.7, 1.0], 0.1);
                    if self.limb(v).is_some() {
                        self.hurt(v, 0.03, tip, false);
                    }
                }
            }
            Act::Brand => {
                let o = &mut self.objs[i];
                let wet = o.wet > 0.5;
                o.t = approach(o.t, if live && !wet { 1.0 } else { 0.0 }, DT * if live { 0.6 } else { 0.25 });
                let hot = o.t;
                if hot < 0.35 {
                    return;
                }
                let tip = self.from_px(id, self.objs[i].pt((48.0, 6.5)));
                if self.tick % 4 == 0 {
                    for v in self.at_tip(id, tip, 4) {
                        self.warm(v, 34.0 * hot, 640.0 * hot);
                        let q = self.to_px(v, tip);
                        for _ in 0..3 {
                            let s = q + self.rng_disc(4.0);
                            self.singe(v, s);
                        }
                        if self.limb(v).is_some() {
                            self.hurt(v, 0.012, tip, false);
                        }
                        if self.rng.chance(0.25) {
                            self.noise(Sfx::Sizzle, tip, 0.5, 1.0);
                            self.bit(BitK::Smoke, tip, v2(0.0, -26.0), 0x8a8494, 2.0, 0.9);
                        }
                    }
                }
            }
            Act::Boomerang => {
                let speed = vel.len();
                let free = self.phys.bodies[i].awake && speed > 60.0 && !self.held(id);
                let hit = free && self.phys.contacts.iter().any(|c| (c.ba == id || c.bb == id) && c.p[0].sep < 0.5);
                let o = &mut self.objs[i];
                if !free {
                    o.t = 0.0;
                    return;
                }
                if o.t == 0.0 {
                    if speed < 230.0 {
                        return;
                    }
                    // Which way it will turn: always over the top.
                    o.crush = -vel.x.signum();
                }
                if hit || o.t < 0.0 || o.t > 2.6 {
                    o.t = -1.0;
                    return;
                }
                o.t += DT;
                let (t, way) = (o.t, o.crush);
                let b = &mut self.phys.bodies[i];
                if (0.5..0.85).contains(&t) {
                    b.vel = Rot::new(way * (PI + 0.2) * DT / 0.35).mul(b.vel);
                }
                b.w = approach(b.w, way * 21.0, DT * 90.0);
                let lift = self.phys.gravity.y * b.mass * b.grav;
                self.phys.force(id, v2(0.0, -lift), pos);
                if self.tick % 9 == 0 {
                    self.noise(Sfx::Sling, pos, 0.16, 0.6);
                }
            }

            // ---- guns and booms ----------------------------------------------------------
            Act::Turret => {
                let Some(k) = self.gear_joint(id) else { return };
                let head = self.phys.joints[k as usize].b;
                let h = head as usize;
                if live && (self.tick + id as u64) % 6 == 0 {
                    let from = self.phys.bodies[h].pos;
                    if let Some(p) = self.look_out(from, 640.0 * dial, &[id, head]) {
                        let a = (p - from).ang() - if side < 0.0 { PI } else { 0.0 };
                        self.objs[i].t = a;
                        self.objs[i].cool = 0.3;
                        if !self.objs[i].was && self.objs[i].hush <= 0.0 {
                            self.objs[i].hush = 2.0;
                            self.noise(Sfx::Beep, from, 0.5, 1.2);
                        }
                    }
                }
                let seen = live && self.objs[i].cool > 0.0;
                let now = self.phys.bodies[h].ang - self.phys.bodies[i].ang;
                // Without anything to shoot at, it looks around. Switched off, it hangs its head.
                let want = if seen { self.objs[i].t - self.phys.bodies[i].ang } else if live { (self.time * 0.9 + id as f32).sin() * 0.35 } else { 0.3 * side };
                let off = wrap_ang(want - now);
                if let Some(s) = &mut self.phys.joints[k as usize].spring {
                    s.target = now + off.clamp(-0.5, 0.5);
                }
                if live {
                    self.phys.wake(head);
                }
                self.objs[h].on = seen && off.abs() < 0.09;
            }
            Act::Flask(_) => {
                let burns = self.objs[i].holds().is_some_and(|k| liquid::liquids()[k as usize].burns());
                let o = &mut self.objs[i];
                if o.on && (o.wet > 0.5 || !burns) {
                    o.on = false;
                    return self.noise(Sfx::Quench, pos, 0.5, 1.2);
                }
                o.on |= burns && o.fire > 0.1;
                if !o.on {
                    return;
                }
                let tip = self.from_px(id, v2(self.objs[i].spr.w as f32 * 0.5, 1.0));
                if self.rng.chance(0.5) {
                    let size = self.rng.range(1.6, 2.8);
                    self.bit(BitK::Flame, tip, vel * 0.5 + v2(self.rng_disc(8.0).x, -20.0), lit(0xffb84a, 255), size, 0.35);
                }
                self.flash(tip, 60.0, [0.8, 0.5, 0.2], 0.04);
            }
            Act::Smoke => {
                if !live {
                    return;
                }
                let o = &mut self.objs[i];
                o.t += DT;
                if o.t > SMOKE {
                    (o.on, o.t) = (false, 0.0);
                    return;
                }
                let top = pos + up * (o.spr.h as f32 * 0.5);
                for _ in 0..2 {
                    let v = up * self.rng.range(30.0, 90.0) + self.rng.in_disc() * 46.0;
                    let size = self.rng.range(7.0, 13.0);
                    let c = if self.rng.chance(0.5) { 0xb8b2c0 } else { 0x9a94a4 };
                    self.bit(BitK::Smoke, top, v, c, size, 4.2);
                }
                self.hum(Sfx::Hiss, id, pos, 0.4, 0.8);
            }
            Act::Gas => {
                let o = &mut self.objs[i];
                if o.fire > 0.05 || o.temp > 240.0 {
                    return if o.fill == EMPTY { () } else { self.set_off(id, 0.0) };
                }
                if edge && o.fill != EMPTY {
                    o.on = true;
                }
                if !o.on {
                    return;
                }
                o.t += DT;
                if o.t > GAS || o.fill == EMPTY {
                    (o.on, o.t, o.fill) = (false, 0.0, EMPTY);
                    return;
                }
                let left = 1.0 - o.t / GAS;
                // Out of the valve on top, or out of the hole somebody made.
                let (w, h) = (o.spr.w as f32, o.spr.h as f32);
                let (px, out) = if o.past >> 32 == 1 {
                    let p = v2((o.past >> 16 & 0xffff) as f32, (o.past & 0xffff) as f32);
                    let end = p.y < 5.0 || p.y > h - 4.0;
                    (p, if end { v2(0.0, (p.y - h * 0.5).signum()) } else { v2((p.x - w * 0.5).signum(), 0.35).norm() })
                } else {
                    (v2(w * 0.5, 1.0), v2((self.time * 6.0 + id as f32).sin() * 0.5, -1.0).norm())
                };
                let (valve, out) = (self.from_px(id, px), rot.mul(out));
                let m = self.phys.bodies[i].mass;
                self.phys.force(id, -out * (m * (900.0 + 900.0 * left)), valve);
                for _ in 0..3 {
                    let v = out * self.rng.range(180.0, 340.0) + self.rng.in_disc() * 60.0 + vel * 0.4;
                    self.bit(BitK::Steam, valve, v, 0xe4ecf2, 2.4, 0.5);
                }
                self.hum(Sfx::Hiss, id, pos, 0.8, 0.8 + left * 0.5);
                // One spark is enough.
                if self.tick % 6 == 0 && self.phys.solid_in(Aabb::around(valve, 20.0)).iter().any(|&v| v != id && self.objs[v as usize].fire > 0.1) {
                    self.set_off(id, 0.02);
                }
            }
            Act::Flare => {
                if !self.objs[i].on {
                    self.objs[i].on = edge;
                    return;
                }
                self.objs[i].t += DT;
                if self.objs[i].t > FLARE {
                    return self.dust(id);
                }
                self.cling(id);
                let hot = pos + ahead * 4.0;
                if self.rng.chance(0.7) {
                    let v = ahead * 40.0 + self.rng.in_disc() * 60.0;
                    self.bit(BitK::Spark, hot, v, lit(0xff6a5a, 255), 1.0, 0.4);
                }
                if self.rng.chance(0.25) {
                    self.bit(BitK::Smoke, hot, v2(0.0, -24.0), 0x9a6a70, 2.6, 1.4);
                }
                if self.tick % 5 == 0 {
                    for v in self.phys.solid_in(Aabb::around(hot, 5.0)) {
                        if v != id && self.objs[v as usize].real() {
                            self.warm(v, 24.0, 600.0);
                        }
                    }
                }
                self.hum(Sfx::Fuse, id, pos, 0.5, 0.8);
            }

            // ---- liquids -----------------------------------------------------------------
            Act::Tap(_) => {
                let Some(k) = self.objs[i].holds() else { return };
                if !live {
                    return;
                }
                let (w, h) = (self.objs[i].spr.w as f32, self.objs[i].spr.h as f32);
                let (p, d) = match self.objs[i].kin() {
                    "tap" => ((24.5, 21.0), (0.0, 1.0)),
                    "mixer" => ((70.0, 28.0), (0.9, 0.4)),
                    _ => ((w, h * 0.5), (1.0, 0.0)),
                };
                let at = self.from_px(id, self.objs[i].pt(p));
                let dir = rot.mul(self.objs[i].dir(d));
                self.stream(k, at + dir * 3.0, dir, 0.9 * dial, 0);
                self.objs[i].t += DT * dial;
                let thick = liquid::liquids()[k as usize].flow.thick;
                self.hum(Sfx::Pour, id, at, 0.4, if thick > 0.3 { 0.6 } else { 1.0 });
            }
            Act::Drain => {
                if !live || self.fluid.is_empty() {
                    return;
                }
                let mut gone = 0;
                for x in [5.0, 14.0, 23.0, 32.0, 41.0] {
                    let p = self.from_px(id, self.objs[i].pt((x, 0.0))) + up * 2.5;
                    gone += self.wipe(p, 6.5);
                }
                if gone > 0 {
                    self.fluid.stir(Aabb::around(pos + up * 14.0, 34.0));
                    if self.rng.chance(0.12) {
                        self.noise(Sfx::Gurgle, pos, 0.5, 1.0);
                    }
                }
            }
            Act::Pump => {
                if !live {
                    return;
                }
                let inlet = self.from_px(id, self.objs[i].pt((0.0, 21.5))) - ahead * 4.0;
                let outlet = self.from_px(id, self.objs[i].pt((46.0, 4.0))) + ahead * 4.0;
                self.hum(Sfx::Motor, id, pos, 0.3, 0.7 + 0.2 * dial);
                self.objs[i].out = true;
                if self.objs[i].t < 40.0 {
                    let mut got = Vec::new();
                    let mut pull = Vec::new();
                    self.fluid.near(inlet, 30.0, |j, b| {
                        let far = (b.p - inlet).len();
                        if far < 10.0 && got.len() < 4 {
                            got.push((j, b.k));
                        } else {
                            pull.push(j);
                        }
                    });
                    for j in pull {
                        let b = &mut self.fluid.beads[j];
                        b.v += (inlet - b.p).norm() * (34.0 * dial);
                    }
                    for &(j, k) in &got {
                        let o = &mut self.objs[i];
                        if o.t < 0.5 || o.fill == k {
                            o.fill = k;
                            o.t += 1.0;
                            self.fluid.remove(j);
                        }
                    }
                    if !got.is_empty() {
                        self.fluid.stir(Aabb::around(inlet, 34.0));
                    } else if let Some(k) = self.in_water(inlet).map(|q| self.map.pools[q].k) {
                        let o = &mut self.objs[i];
                        if o.t < 0.5 || o.fill == k {
                            o.fill = k;
                            o.t += 2.4 * dial;
                        }
                    }
                }
                let (t, k) = (self.objs[i].t, self.objs[i].fill);
                if t >= 1.0 && (k as usize) < liquid::liquids().len() {
                    let made = self.stream(k, outlet, (ahead + up * 0.2).norm(), (2.4 * dial).min(t), 0);
                    self.objs[i].t = (t - made as f32).max(0.0);
                    self.hum(Sfx::Pour, id ^ 0x4000_0000, outlet, 0.4, 0.9);
                }
            }
            Act::Sprinkler(_) => {
                let Some(k) = self.objs[i].holds() else { return };
                if !live {
                    return;
                }
                for s in [-1.0, 1.0] {
                    if !self.rng.chance((0.34 * dial).min(1.0)) {
                        continue;
                    }
                    let nozzle = self.from_px(id, self.objs[i].pt((11.0 + 8.0 * s, 0.0))) + up * 4.0;
                    let lean = 0.55 + 0.5 * (self.time * 2.3 + s).sin();
                    let speed = self.rng.range(230.0, 330.0) * dial.sqrt();
                    self.pour(k, nozzle, rot.mul(v2(s * lean, -0.9)).norm() * speed + vel, 1.0, 1, 0);
                }
                self.hum(Sfx::Hiss, id, pos, 0.22, 1.2);
            }

            // ---- machines ----------------------------------------------------------------
            Act::Servo => {
                let Some(k) = self.gear_joint(id) else { return };
                let o = &mut self.objs[i];
                let was = o.t;
                o.t = approach(o.t, live as u8 as f32, DT * 1.5 * dial);
                if o.t == was {
                    return;
                }
                let turn = -o.t * FRAC_PI_2 * side;
                if let Some(s) = &mut self.phys.joints[k as usize].spring {
                    s.target = turn;
                }
                let arm = self.phys.joints[k as usize].b;
                self.phys.wake(arm);
                self.phys.wake(id);
                self.hum(Sfx::Motor, id, pos, 0.3, 1.3);
            }
            Act::Winch => {
                if !live {
                    return;
                }
                let step = 70.0 * dial * DT * -side;
                let mut moved = false;
                for k in 0..self.links.len() {
                    let l = &self.links[k];
                    if l.tie != Tie::Rope || (l.a != id && l.b != id) {
                        continue;
                    }
                    let other = if l.a == id { l.b } else { l.a };
                    let j = &mut self.phys.joints[l.joint as usize];
                    let new = (j.len.1 + step).clamp(14.0, 2000.0);
                    if new != j.len.1 {
                        j.len.1 = new;
                        moved = true;
                        if other != NONE {
                            self.phys.wake(other);
                        }
                    }
                }
                if moved {
                    self.objs[i].t += DT * dial * side;
                    self.phys.wake(id);
                    self.hum(Sfx::Motor, id, pos, 0.4, 0.6);
                }
            }
            Act::Rotor => {
                let o = &mut self.objs[i];
                o.t = approach(o.t, live as u8 as f32, DT * 0.8);
                let spin = o.t;
                if spin < 0.02 {
                    if self.phys.bodies[i].drive.k > 0.0 {
                        self.phys.bodies[i].drive = Drive::default();
                    }
                    return;
                }
                self.phys.wake(id);
                let rise = vel.dot(up);
                let lift = spin * spin * 46_000.0 * dial * (1.0 - rise / 420.0).clamp(0.1, 1.4);
                self.phys.force(id, up * lift, pos);
                // Wants to stay level, but not badly.
                let b = &mut self.phys.bodies[i];
                b.drive = Drive { k: 2.4e6 * spin, d: 3.4e5 * spin, max: 1.6e6 * spin, target: 0.0 };
                b.torque -= b.w * b.inertia * 1.5;
                if self.tick % 2 == 0 {
                    let p = pos + rot.mul(v2(self.rng.sf() * 46.0, 14.0));
                    self.bit(BitK::Dust, p, -up * 260.0 * spin, 0xcfd6e2, 1.0, 0.5);
                }
                for (v, f) in self.cone(id, pos - up * 14.0, -up, 170.0, 44.0) {
                    if self.objs[v as usize].set != self.objs[i].set && !self.joined(id, v) {
                        let b = &self.phys.bodies[v as usize];
                        let (p, m) = (b.pos, b.mass.min(12.0));
                        self.phys.force(v, -up * (m * 420.0 * f * spin), p);
                    }
                }
                self.hum(Sfx::Chop, id, pos, 0.55 * spin, 0.6 + 0.4 * spin * dial.sqrt());
            }
            Act::Shredder => {
                if !live {
                    return;
                }
                self.objs[i].t += DT * 3.0;
                self.hum(Sfx::Grind, id, pos, 0.4, 0.9);
                self.phys.wake(id);
                let mid = self.from_px(id, self.objs[i].pt((40.0, 14.0)));
                let mut fed = false;
                for v in self.phys.solid_in(Aabb::around(mid, 34.0)) {
                    if v == id || !self.objs[v as usize].real() || self.joined(id, v) {
                        continue;
                    }
                    // Which of its pixels lie on the rollers?
                    let teeth: Vec<V2> = (0..12).map(|k| self.from_px(id, self.objs[i].pt((18.0 + k as f32 * 4.0, 20.5)))).filter(|&p| self.has_near(v, p, 2)).collect();
                    let b = &self.phys.bodies[v as usize];
                    let (p, m) = (b.pos, b.mass);
                    let inside = self.to_px(id, p);
                    let wide = self.objs[i].spr.w as f32;
                    if (wide * 0.1..wide * 0.9).contains(&inside.x) && inside.y > -30.0 && !b.is_static && !b.pinned {
                        self.phys.force(v, -up * (m * 420.0).min(9.0e4), p);
                    }
                    if teeth.is_empty() || self.tick % 2 != 0 {
                        continue;
                    }
                    fed = true;
                    let main = self.objs[v as usize].main;
                    let hard = matches!(main, Mat::Metal | Mat::Heavy | Mat::Stone);
                    let k = self.rng.below(teeth.len());
                    let p = teeth[k];
                    if hard {
                        self.spray(BitK::Spark, p, up * 90.0, 90.0, 2, lit(0xffd75e, 255), 0.4);
                    }
                    if hard && self.rng.chance(0.6) {
                        continue;
                    }
                    let q = self.to_px(v, p + up * 1.5);
                    self.carve(v, q, if hard { 2.6 } else { 3.8 }, up * 150.0);
                    if let Some((f, _)) = self.limb(v) {
                        let sp = self.folks[f].species();
                        self.hurt(v, 0.12, p, true);
                        self.gush(p, up * 90.0, 110.0, 6, sp.juice, sp.living);
                    }
                    self.phys.wake(v);
                }
                if fed && self.rng.chance(0.3) {
                    self.noise(Sfx::Crunch, pos, 0.4, 1.2);
                }
            }
            Act::Hover => {
                if !live {
                    if self.phys.bodies[i].drive.k > 0.0 {
                        self.phys.bodies[i].drive = Drive::default();
                    }
                    return;
                }
                // Everything it is part of, and everything that stands on that.
                let mut all = self.phys.cluster(id);
                for _ in 0..4 {
                    let n = all.len();
                    for k in 0..self.phys.contacts.len() {
                        let c = &self.phys.contacts[k];
                        for (a, b) in [(c.ba, c.bb), (c.bb, c.ba)] {
                            let (p, q) = (&self.phys.bodies[a as usize], &self.phys.bodies[b as usize]);
                            if all.contains(&a) && !all.contains(&b) && q.movable() && q.pos.y < p.pos.y - 1.0 {
                                all.extend(self.phys.cluster(b));
                            }
                        }
                    }
                    if all.len() == n || n > 120 {
                        break;
                    }
                }
                all.sort_unstable();
                all.dedup();
                let load: f32 = all.iter().map(|&c| self.phys.bodies[c as usize].mass * self.phys.bodies[c as usize].grav).sum::<f32>().min(700.0);
                let high = 56.0 * dial;
                let from = pos + v2(0.0, 5.0);
                let hit = self.phys.raycast(from, from + v2(0.0, high * 2.0), |o| !all.contains(&o));
                self.phys.wake(id);
                if let Some(h) = hit {
                    // Like a spring that is tuned to whatever it carries.
                    let over = high * (1.0 - h.t * 2.0);
                    let g = self.phys.gravity.y;
                    let near = ((1.0 - h.t) * 4.0).min(1.0);
                    let push = (g + over * 46.0 + vel.y * 11.0).clamp(0.0, g * 3.0 + 200.0) * near;
                    self.phys.force(id, v2(0.0, -push * load), pos);
                }
                let b = &mut self.phys.bodies[i];
                b.drive = Drive { k: 2.4e6 + load * 2.0e4, d: 3.6e5 + load * 4.0e3, max: 2.4e6 + load * 3.0e4, target: 0.0 };
                self.objs[i].t += DT;
                if self.rng.chance(0.4) {
                    let p = pos + rot.mul(v2(self.rng.sf() * 22.0, 7.0));
                    self.bit(BitK::Spark, p, v2(self.rng_disc(12.0).x, 70.0), lit(0x7af0ff, 200), 1.0, 0.35);
                }
                self.hum(Sfx::Air, id, pos, 0.3, 1.3);
            }
            Act::Teleport => {
                if !live {
                    return;
                }
                let other = |g: &Game, j: Id| j != id && matches!(g.objs[j as usize].act(), Act::Teleport) && g.objs[j as usize].live();
                let mut ready = Vec::new();
                for v in self.phys.solid_in(Aabb::around(pos + up * 9.0, 21.0)) {
                    let (o, b) = (&self.objs[v as usize], &self.phys.bodies[v as usize]);
                    let q = rot.inv_mul(b.pos - pos);
                    let wide = self.objs[i].spr.w as f32 * 0.5 + 2.0;
                    if v != id && o.real() && o.port <= 0.0 && b.movable() && q.y < 0.0 && q.x.abs() < wide && self.on_pad(id, v) && !self.joined(id, v) {
                        ready.push(v);
                    }
                }
                let o = &mut self.objs[i];
                o.t = if ready.is_empty() { (o.t - DT * 2.0).max(0.0) } else { o.t + DT };
                if o.t < 0.6 {
                    if !ready.is_empty() && self.rng.chance(0.5) {
                        let p = pos + rot.mul(v2(self.rng.sf() * 22.0, -6.0));
                        self.bit(BitK::Star, p, up * 60.0, lit(0xd08cff, 255), 1.0, 0.6);
                    }
                    return;
                }
                self.objs[i].t = 0.0;
                let next = (id + 1..self.objs.len() as Id).chain(0..id).find(|&j| other(self, j));
                let Some(to) = next else { return self.noise(Sfx::Nope, pos, 0.4, 1.0) };
                for v in ready {
                    if self.phys.bodies[v as usize].alive && self.objs[v as usize].port <= 0.0 {
                        self.beam_over(id, to, v);
                    }
                }
            }
            Act::HeatLamp => {
                if !live {
                    return;
                }
                let mouth = self.from_px(id, self.objs[i].pt((33.0, 15.0)));
                let far = 230.0 * dial.sqrt();
                self.hum(Sfx::Buzz, id, pos, 0.16, 0.6);
                if self.tick % 3 == 0 {
                    for (v, f) in self.cone(id, mouth, ahead, far, 18.0) {
                        self.warm(v, 15.0 * dial * (0.3 + f), 420.0 + 180.0 * dial);
                    }
                    for b in &mut self.fluid.beads {
                        let d = b.p - mouth;
                        let x = d.dot(ahead);
                        if x > 0.0 && x < far && d.cross(ahead).abs() < 18.0 + x * 0.25 {
                            b.heat += 5.0 * dial * (1.0 - x / far);
                        }
                    }
                    self.fluid.stir(Aabb::around(mouth + ahead * (far * 0.5), far * 0.5));
                }
                if self.rng.chance(0.25) {
                    let p = mouth + ahead * self.rng.range(10.0, far * 0.7) + self.rng_disc(16.0);
                    self.bit(BitK::Dust, p, ahead * 24.0 + v2(0.0, -14.0), 0xffa070, 1.0, 0.8);
                }
            }
            Act::Vacuum => {
                if !live {
                    return;
                }
                let mouth = self.from_px(id, self.objs[i].pt((60.0, 16.0)));
                self.hum(Sfx::Air, id, pos, 0.55, 1.5);
                for (v, f) in self.cone(id, mouth, ahead, 230.0 * dial.sqrt(), 24.0) {
                    let b = &self.phys.bodies[v as usize];
                    let (d, far) = (mouth - b.pos).norm_len();
                    let (p, m, size) = (b.pos, b.mass, b.reach);
                    let drag = b.vel * (m.min(30.0) * 1.2 * f);
                    self.phys.force(v, d * (m.min(30.0) * 1900.0 * dial * f * f) - drag, p);
                    let o = &self.objs[v as usize];
                    if far < 16.0 + size * 0.5 && size < 17.0 && o.proof == false && self.phys.bodies[v as usize].joints.is_empty() {
                        self.kill(v);
                        self.objs[i].hit = 1.0;
                        self.noise(Sfx::Pop, mouth, 0.6, 0.7);
                    }
                }
                let mut gone = Vec::new();
                let mut pull = Vec::new();
                self.fluid.near(mouth + ahead * 26.0, 44.0, |j, b| if (b.p - mouth).len() < 15.0 { gone.push(j) } else { pull.push(j) });
                for j in pull {
                    let b = &mut self.fluid.beads[j];
                    b.v += (mouth - b.p).norm() * (46.0 * dial);
                }
                if !gone.is_empty() {
                    if self.rng.chance(0.1) {
                        self.noise(Sfx::Gurgle, mouth, 0.5, 1.2);
                    }
                    self.fluid.stir(Aabb::around(mouth + ahead * 26.0, 46.0));
                }
                for j in gone {
                    self.fluid.remove(j);
                }
                for b in &mut self.bits {
                    let d = mouth - b.p;
                    if d.dot(ahead) < 0.0 && d.len2() < 120.0 * 120.0 {
                        b.v += d.norm() * 26.0;
                    }
                }
                let p = mouth + ahead * self.rng.range(60.0, 150.0) + ahead.perp() * self.rng.range(-36.0, 36.0);
                self.bit(BitK::Dust, p, (mouth - p) * 3.0, 0xcfd6e2, 1.0, 0.33);
            }
            Act::Levitator => {
                if !live {
                    return;
                }
                let high = 240.0 * dial;
                let a = self.phys.gravity.y;
                self.hum(Sfx::Ray, id, pos, 0.22, 0.5);
                let area = Aabb { lo: pos, hi: pos }.union(&Aabb::around(pos + up * high, 24.0)).grow(6.0);
                for v in self.phys.solid_in(area) {
                    let b = &self.phys.bodies[v as usize];
                    if v == id || !b.movable() || self.joined(id, v) {
                        continue;
                    }
                    let q = b.pos - pos;
                    let (x, y) = (q.cross(up), q.dot(up));
                    if !(4.0..high).contains(&y) || x.abs() > 27.0 {
                        continue;
                    }
                    // Up at a stroll, then hang there.
                    let want = ((high * 0.72 - y) * 1.2).clamp(-60.0, 60.0);
                    let sideways = up.perp();
                    let along = q.dot(sideways);
                    let f = up * (a * b.grav + (want - b.vel.dot(up)) * 6.0) - sideways * (along * 5.0 + b.vel.dot(sideways) * 2.4);
                    let (p, m) = (b.pos, b.mass);
                    self.phys.force(v, f * m, p);
                    self.phys.wake(v);
                }
                if self.rng.chance(0.6) {
                    let p = pos + rot.mul(v2(self.rng.sf() * 20.0, -8.0));
                    self.bit(BitK::Spark, p, up * 90.0, lit(0xc8f07a, 180), 1.0, 1.2);
                }
            }
            Act::Hatch => {
                let Some(k) = self.gear_joint(id) else { return };
                let want = if live { -110.0 * dial } else { 110.0 * dial };
                let j = &mut self.phys.joints[k as usize];
                if j.motor.is_none_or(|m| m.0 != want) {
                    let first = j.motor.is_none_or(|m| m.0.signum() == want.signum());
                    j.motor = Some((want, 2.0e6));
                    let panel = j.b;
                    self.phys.wake(panel);
                    self.phys.wake(id);
                    if !first {
                        self.noise(Sfx::Clunk, pos, 0.7, if live { 1.1 } else { 0.9 });
                    }
                }
            }

            // ---- signals -----------------------------------------------------------------
            Act::Or => {
                let o = &mut self.objs[i];
                (o.out, o.on) = (o.input, o.input);
            }
            Act::Xor => {
                let o = &mut self.objs[i];
                o.out = o.hot % 2 == 1;
                o.on = o.out;
            }
            Act::Delay => {
                let o = &mut self.objs[i];
                // 128 notches for the whole wait, however long that is.
                o.t += 128.0 * DT / dial;
                while o.t >= 1.0 {
                    o.past = o.past << 1 | o.input as u128;
                    o.t -= 1.0;
                }
                o.out = o.past >> 127 != 0;
                o.on = o.out;
            }
            Act::Pulse => {
                let o = &mut self.objs[i];
                o.t = if edge { 0.12 } else { (o.t - DT).max(0.0) };
                o.out = o.t > 0.0;
                o.on = o.out;
            }
            Act::Radio => {
                let bit = 1 << notch(dial, CHANNELS);
                if live {
                    self.air[0] |= bit;
                    if self.objs[i].cool <= 0.0 {
                        self.objs[i].cool = 0.5;
                        self.ring(pos - v2(0.0, 14.0), 3.0, 60.0, 0x8ff0b0, 0.4);
                    }
                }
                // A sender hears itself, too: that way one radio can start a whole chain.
                self.objs[i].out = self.air[1] & bit != 0;
            }
            Act::Keys => {
                let on = self.keys >> notch(dial, KEYS.len()) & 1 != 0;
                if on != self.objs[i].on {
                    self.noise(Sfx::Button, pos, 0.4, if on { 1.2 } else { 1.0 });
                }
                self.objs[i].on = on;
                self.objs[i].out = on;
            }
            Act::HeatEye => {
                if (self.tick + id as u64) % 4 == 0 {
                    let from = pos + ahead * 8.0;
                    let far = 300.0 * dial;
                    let warm = |g: &Game, v: Id| {
                        let o = &g.objs[v as usize];
                        o.fire > 0.05 || o.temp > 80.0 || (o.on && matches!(o.act(), Act::Torch | Act::Lighter | Act::Flare | Act::Lantern))
                    };
                    let mut on = self.cone(id, from, ahead, far, 12.0).iter().any(|&(v, _)| warm(self, v) && self.phys.raycast(from, self.phys.bodies[v as usize].pos, |o| o != id && o != v && self.phys.bodies[o as usize].is_static).is_none());
                    on |= !self.fluid.is_empty() && self.fluid.beads.iter().any(|b| {
                        let d = b.p - from;
                        let x = d.dot(ahead);
                        b.k != fluid::GONE && b.heat > 200.0 && x > 0.0 && x < far && d.cross(ahead).abs() < 12.0 + x * 0.25
                    });
                    if on && !self.objs[i].on {
                        self.noise(Sfx::Beep, pos, 0.35, 1.6);
                    }
                    self.objs[i].on = on;
                }
                self.objs[i].out = self.objs[i].on;
            }
            Act::Float => {
                if (self.tick + id as u64) % 5 == 0 {
                    let low = v2(pos.x, pos.y + 5.0);
                    let mut n = 0;
                    self.fluid.near(low, 17.0, |_, _| n += 1);
                    let on = self.in_water(low).is_some() || n > 5;
                    if on != self.objs[i].on {
                        self.noise(Sfx::Relay, pos, 0.3, if on { 1.2 } else { 1.0 });
                    }
                    self.objs[i].on = on;
                }
                self.objs[i].out = self.objs[i].on;
            }
            Act::Dynamo => {
                let on = self.phys.bodies[i].awake && self.phys.bodies[i].w.abs() > 1.6;
                let o = &mut self.objs[i];
                // Doesn't flicker when it only just turns.
                o.t = if on { 0.15 } else { (o.t - DT).max(0.0) };
                o.on = o.t > 0.0;
                o.out = o.on;
            }
            Act::Chime => {
                if edge {
                    self.ding(id);
                }
            }

            // ---- things ------------------------------------------------------------------
            Act::Umbrella => {
                let into = vel.dot(up);
                if into < -30.0 {
                    let drag = (into * into * 1.1).min(90_000.0);
                    let top = self.from_px(id, v2(self.objs[i].spr.w as f32 * 0.5, 9.0));
                    self.phys.force(id, up * drag, top);
                }
            }
            Act::Piano => {
                if !live || self.objs[i].cool > 0.0 {
                    return;
                }
                // A tune that wanders up and down five notes.
                const FIVE: [i32; 12] = [-12, -10, -8, -5, -3, 0, 2, 4, 7, 9, 12, 14];
                let o = &mut self.objs[i];
                let step = [-2.0, -1.0, 1.0, 1.0, 2.0][self.rng.below(5)];
                o.crush = (o.crush + step).clamp(0.0, 11.0);
                if o.crush == 0.0 {
                    o.crush = 5.0;
                }
                let k = o.crush as usize;
                o.cool = [0.2, 0.2, 0.4][self.rng.below(3)] / dial;
                self.noise(Sfx::Piano, pos, 0.7, pitch(FIVE[k]));
                if self.rng.chance(0.3) {
                    self.noise(Sfx::Piano, pos, 0.5, pitch(FIVE[k.saturating_sub(4)] - 12));
                }
                let c = [0xffd75e, 0xf07c8c, 0x9dd8f0, 0xb8e07a][self.rng.below(4)];
                let p = pos + rot.mul(v2(self.rng.sf() * 34.0, -36.0));
                self.bit(BitK::Note, p, v2(self.rng_disc(14.0).x, -24.0), c, 1.0, 2.2);
            }
            _ => {}
        }
    }

    /// One note.
    pub(super) fn ding(&mut self, id: Id) {
        let i = id as usize;
        let k = notch(self.objs[i].dial, NOTES.len());
        let pos = self.phys.bodies[i].pos;
        self.objs[i].hit = 1.0;
        self.objs[i].crush = (k % 5) as f32;
        self.noise(Sfx::Chime, pos, 0.8, pitch(NOTES[k] - 12));
        let c = [0xffd75e, 0xf07c8c, 0x9dd8f0, 0xb8e07a][k % 4];
        self.bit(BitK::Note, pos - v2(0.0, 16.0), v2(self.rng_disc(10.0).x, -26.0), c, 1.0, 1.4);
    }

    /// Does something lie on a machine? Things that sleep have no contacts, so look at the pixels.
    fn on_pad(&self, pad: Id, v: Id) -> bool {
        let w = self.objs[pad as usize].spr.w as f32;
        (0..9).any(|k| self.has_near(v, self.from_px(pad, v2(w * (0.1 + 0.1 * k as f32), -1.5)), 2))
    }

    /// Take something and all that hangs on it from one teleporter to another.
    fn beam_over(&mut self, from: Id, to: Id, v: Id) {
        let all = self.phys.cluster(v);
        if all.contains(&from) || all.contains(&to) || all.iter().any(|&b| !self.phys.bodies[b as usize].movable()) {
            return;
        }
        let mut area = self.phys.body_aabb(all[0]);
        for &b in &all[1..] {
            area = area.union(&self.phys.body_aabb(b));
        }
        let (a, b) = (self.phys.bodies[from as usize].pos, self.phys.bodies[to as usize].pos);
        let up = self.phys.bodies[to as usize].rot.mul(v2(0.0, -1.0));
        // Feet first if it stands the right way up, otherwise by the middle.
        let foot = if up.y < -0.7 { v2(area.center().x, area.hi.y) } else { area.center() - up * (area.size().len() * 0.5) };
        let shift = b + up * 8.0 - foot;
        for &c in &all {
            let (p, ang) = (self.phys.bodies[c as usize].pos, self.phys.bodies[c as usize].ang);
            self.phys.place(c, p + shift, ang);
            self.phys.wake(c);
            self.objs[c as usize].port = 1.4;
        }
        for (p, pitch) in [(a, 1.0), (b, 1.25)] {
            self.noise(Sfx::Warp, p, 0.7, pitch);
            self.flash(p, 150.0, [0.9, 0.5, 1.2], 0.3);
            self.spray(BitK::Star, p - v2(0.0, 20.0), v2(0.0, -30.0), 110.0, 26, lit(0xe0a8ff, 255), 0.8);
        }
    }

    /// Burn a mark into a single pixel.
    fn singe(&mut self, id: Id, p: V2) {
        let (x, y) = (p.x.floor() as i32, p.y.floor() as i32);
        let s = &self.objs[id as usize].spr;
        if s.inside(x, y) && s.mat[(y * s.w + x) as usize] != 0 {
            let i = (y * s.w + x) as usize;
            let s = Arc::make_mut(&mut self.objs[id as usize].spr);
            s.col[i] = mix(s.col[i] & 0xff_ffff, 0x231a1e, 0.5).max(1);
        }
    }
}