//! Machines, guns, gadgets and the signals that run them.

use super::harm::Shot;
use super::*;
use crate::art::folk::part::*;

/// Seconds between the shots of one burst.
const RATTLE: f32 = 0.055;
/// How much line there is on a harpoon gun.
const LINE: f32 = 420.0;
/// Seconds a rail gun hums before it lets go.
const CHARGE: f32 = 0.7;

/// What a machine needs to know about its own moment.
#[derive(Clone, Copy)]
pub(super) struct Now {
    /// A signal has just arrived.
    pub edge: bool,
    pub live: bool,
    pub side: f32,
    pub dial: f32,
    pub pos: V2,
    pub rot: Rot,
    pub vel: V2,
    pub ahead: V2,
    pub up: V2,
}

impl Game {
    /// Pass signals along the wires.
    pub(super) fn run_signals(&mut self) {
        // What the radios said on the last tick is heard on this one.
        self.air = [0, self.air[0]];
        for o in &mut self.objs {
            if o.wired || o.input || o.was {
                o.was = o.input;
                o.input = false;
                o.hot = 0;
                o.ins = 0;
                o.wired = false;
            }
        }
        for k in 0..self.links.len() {
            let l = &self.links[k];
            if l.tie != Tie::Wire {
                continue;
            }
            let (a, b) = (l.a as usize, l.b as usize);
            let live = self.objs[a].out;
            self.objs[a].wired = true;
            let o = &mut self.objs[b];
            o.wired = true;
            o.ins = o.ins.saturating_add(1);
            if live {
                o.hot = o.hot.saturating_add(1);
                o.input = true;
            }
        }
    }

    /// Player presses (or lets go of) "use" on something.
    pub fn activate(&mut self, id: Id, down: bool) {
        let o = &self.objs[id as usize];
        if !o.real() {
            return;
        }
        let at = self.phys.bodies[id as usize].pos;
        if let Some((f, _)) = self.limb(id) {
            return self.use_held(f, down);
        }
        if down {
            self.tell(id, events::What::Used, NONE);
        }
        self.work(id, down, at);
    }

    /// The same, without its own rules hearing about it.
    pub(super) fn work(&mut self, id: Id, down: bool, at: V2) {
        let act = self.objs[id as usize].act();
        match act {
            Act::Gun(_) => self.objs[id as usize].on = down,
            _ if !down => {}
            Act::Smart { knob, .. } if knob != Knob::Switch => {}
            Act::Bomb(b) => {
                if !self.objs[id as usize].on {
                    self.objs[id as usize].on = true;
                    self.objs[id as usize].t = b.fuse;
                    self.noise(if b.kind == Blast::Fire { Sfx::Ignite } else { Sfx::Beep }, at, 0.6, 1.0);
                }
            }
            Act::Button => {
                self.objs[id as usize].t = 0.3;
                self.noise(Sfx::Button, at, 0.7, 1.0);
            }
            Act::Duck => self.noise(Sfx::Squeak, at, 0.8, 1.0),
            Act::Bell => self.noise(Sfx::Bell, at, 0.9, 1.0),
            Act::WaterBomb | Act::Balloon => self.pop(id),
            Act::Torch | Act::Lighter | Act::Lantern => {
                let o = &mut self.objs[id as usize];
                o.on = !o.on && o.wet < 0.5;
                let s = if o.on { Sfx::Ignite } else { Sfx::Quench };
                self.noise(s, at, 0.5, 1.2);
            }
            Act::Spring => {
                self.objs[id as usize].t = 1.0;
            }
            Act::Chime => self.ding(id),
            Act::Flask(_) => {
                let burns = self.objs[id as usize].holds().is_some_and(|k| liquid::liquids()[k as usize].burns());
                let o = &mut self.objs[id as usize];
                if !burns {
                    // Off with the cork, the hard way.
                    self.spill(id, 0.0);
                } else if o.on {
                    o.on = false;
                    self.noise(Sfx::Quench, at, 0.5, 1.2);
                } else if o.wet < 0.5 {
                    o.on = true;
                    self.noise(Sfx::Ignite, at, 0.6, 1.2);
                }
            }
            Act::Gas if self.objs[id as usize].fill == gear2::EMPTY => self.noise(Sfx::Click, at, 0.5, 0.8),
            Act::Smoke | Act::Gas | Act::Flare => {
                let o = &mut self.objs[id as usize];
                if !o.on {
                    o.on = true;
                    self.phys.wake(id);
                    self.noise(if matches!(act, Act::Gas) { Sfx::Clunk } else { Sfx::Ignite }, at, 0.6, 1.2);
                }
            }
            _ if usable(&act) => {
                let o = &mut self.objs[id as usize];
                o.on = !o.on;
                let s = if matches!(act, Act::Lever) { Sfx::Clunk } else { Sfx::Relay };
                let pitch = if o.on { 1.1 } else { 0.9 };
                self.phys.wake(id);
                self.noise(s, at, 0.6, pitch);
            }
            _ => {}
        }
    }

    /// Use whatever a folk is holding, or give it a friendly poke.
    fn use_held(&mut self, f: usize, down: bool) {
        let k = &self.folks[f];
        let hands = [k.part[FORE_R], k.part[FORE_L]];
        let held: Vec<Id> = self.links.iter().filter(|l| l.tie == Tie::Grip && hands.contains(&l.a) && l.a != NONE).map(|l| l.b).collect();
        if held.is_empty() {
            if down {
                self.cry(f, Sfx::Hum, 0.6);
            }
            return;
        }
        for id in held {
            let act = self.objs[id as usize].act();
            if usable(&act) {
                self.activate(id, down);
            } else if down {
                self.folks[f].swing = 0.5;
            }
        }
    }

    pub(super) fn run_gear(&mut self) {
        for i in 0..self.objs.len() {
            let Kind::Item(k) = self.objs[i].kind else { continue };
            let act = items()[k as usize].act;
            if matches!(act, Act::Plain) {
                if self.objs[i].cool > 0.0 {
                    self.objs[i].cool -= DT;
                }
                continue;
            }
            self.gear(i as Id, act);
        }
        self.run_cutters();
    }

    /// Nearest things in front of an object: used by fans and magnets.
    pub(super) fn cone(&self, id: Id, at: V2, dir: V2, long: f32, wide: f32) -> Vec<(Id, f32)> {
        let mid = at + dir * (long * 0.5);
        let mut v = Vec::new();
        for n in self.phys.solid_in(Aabb::around(mid, long * 0.5 + wide)) {
            if n == id || !self.phys.bodies[n as usize].movable() {
                continue;
            }
            let d = self.phys.bodies[n as usize].pos - at;
            let (x, y) = (d.dot(dir), d.cross(dir).abs());
            if x > -10.0 && x < long && y < wide + x * 0.25 {
                v.push((n, 1.0 - x.max(0.0) / long));
            }
        }
        v
    }

    fn gear(&mut self, id: Id, act: Act) {
        let i = id as usize;
        let o = &mut self.objs[i];
        o.cool = (o.cool - DT).max(0.0);
        if o.volt > 0.3 {
            o.input = true;
        }
        if o.dead > 0.0 {
            o.dead -= DT;
            if electric(&act) {
                // Not even a light. It carries on where it stopped once the power is back.
                o.out = false;
                return self.sag(id, &act);
            }
        }
        let edge = o.input && !o.was;
        let live = o.live();
        let powered = o.on || o.input;
        let (flip, dial, frozen) = (o.flip, o.dial, o.frost > 0.6);
        let side = if flip { -1.0 } else { 1.0 };
        let b = &self.phys.bodies[i];
        let (pos, rot, vel) = (b.pos, b.rot, b.vel);
        let ahead = rot.mul(v2(side, 0.0));
        let up = rot.mul(v2(0.0, -1.0));
        if live && !b.awake && matches!(act, Act::Motor | Act::Piston | Act::Conveyor | Act::Thruster | Act::Saw | Act::Press | Act::Blender | Act::Truck) {
            self.phys.wake(id);
        }
        self.objs[i].out = live;
        match act {
            // What leaves it is up to its rules, and they have their say later in this tick.
            Act::Smart { wire: Wire::Sends, .. } => self.objs[i].out = false,
            Act::Smart { wire: Wire::State, .. } => self.objs[i].out = powered && self.objs[i].on,
            Act::Gun(g) => {
                let fire = if g.auto { powered } else { edge || self.objs[i].on };
                if g.ammo == Ammo::Harpoon {
                    self.pay_out(id);
                }
                if self.objs[i].t > 0.0 && (g.burst > 1 || g.ammo == Ammo::Rail) {
                    // Between the first shot of a burst and its last, or still charging.
                    let o = &mut self.objs[i];
                    o.t -= DT;
                    if g.ammo == Ammo::Rail {
                        let done = 1.0 - o.t / CHARGE;
                        let tip = self.from_px(id, self.objs[i].pt(g.muzzle));
                        self.flash(tip, 40.0 + 60.0 * done, [0.3 * done, 0.7 * done, 1.1 * done], 0.04);
                        if self.rng.chance(done) {
                            let v = self.rng.in_disc() * 40.0;
                            self.bit(BitK::Spark, tip + v * 0.3, -v, lit(0x8af0ff, 255), 1.0, 0.25);
                        }
                        if self.objs[i].t <= 0.0 {
                            self.shoot(id, &g);
                        }
                    } else {
                        let left = |t: f32| (t / RATTLE - 1e-3).ceil().max(0.0);
                        if left(o.t) < left(o.t + DT) {
                            self.shoot(id, &g);
                        }
                    }
                    if !g.auto {
                        self.objs[i].on = false;
                    }
                    self.objs[i].out = powered;
                    return;
                }
                if fire && self.objs[i].cool <= 0.0 && !frozen && g.ammo == Ammo::Rail {
                    self.objs[i].cool = g.wait + CHARGE;
                    self.objs[i].t = CHARGE;
                    self.objs[i].on = false;
                    self.noise(Sfx::Charge, pos, 0.6, 1.0);
                } else if fire && self.objs[i].cool <= 0.0 && !frozen {
                    if self.objs[i].wet > 0.8 && matches!(g.ammo, Ammo::Flame) {
                        self.noise(Sfx::Click, pos, 0.4, 1.0);
                        self.objs[i].cool = 0.3;
                    } else {
                        self.objs[i].cool = g.wait;
                        if g.burst > 1 {
                            self.objs[i].t = (g.burst - 1) as f32 * RATTLE;
                        }
                        self.shoot(id, &g);
                    }
                    if !g.auto {
                        self.objs[i].on = false;
                    }
                }
                self.objs[i].out = powered;
            }
            Act::Bomb(b) => {
                let o = &mut self.objs[i];
                if edge && !o.on {
                    o.on = true;
                    o.t = b.fuse.min(0.4);
                }
                if matches!(o.kin(), "putty" | "sticky") && (!o.on || o.kin() == "sticky") {
                    self.cling(id);
                }
                let o = &mut self.objs[i];
                if !o.on {
                    return;
                }
                if o.wet > 0.7 && b.kind == Blast::Fire {
                    // Wet fuses go out.
                    o.on = false;
                    return self.noise(Sfx::Quench, pos, 0.5, 1.3);
                }
                o.t -= DT;
                let left = o.t;
                let key = o.kin();
                if left <= 0.0 {
                    return self.set_off(id, 0.0);
                }
                let tip = match key {
                    "firework" => {
                        // Lift-off.
                        if left < b.fuse - 0.35 {
                            let m = self.phys.bodies[i].mass;
                            self.phys.force(id, up * m * 1500.0 - vel * m * 0.6, pos);
                            let w = self.phys.bodies[i].w;
                            self.phys.bodies[i].torque -= w * self.phys.bodies[i].inertia * 5.0;
                            let tail = pos - up * 18.0;
                            for _ in 0..3 {
                                let c = lit(0xffd06a, 255);
                                let v = -up * 120.0 + self.rng.in_disc() * 26.0 + vel * 0.3;
                                self.bit(BitK::Spark, tail, v, c, 1.0, 0.5);
                            }
                            self.bit(BitK::Smoke, tail, -up * 20.0, 0x8a8494, 2.5, 1.0);
                            if self.objs[i].cool <= 0.0 && left > b.fuse - 0.45 {
                                self.objs[i].cool = 9.0;
                                self.noise(Sfx::Whistle, pos, 0.8, 1.0);
                            }
                        }
                        -up * 20.0
                    }
                    "cobshell" => {
                        let v = self.phys.bodies[i].vel;
                        self.bit(BitK::Smoke, pos - v * 0.012, v * 0.1, 0x8a8494, 2.6, 0.8);
                        self.bit(BitK::Flame, pos - v * 0.012, v * 0.2, lit(0xffb84a, 255), 2.2, 0.2);
                        // Fly nose first.
                        let want = v.ang() + if flip { std::f32::consts::PI } else { 0.0 };
                        let b = &mut self.phys.bodies[i];
                        b.w = wrap_ang(want - b.ang) * 14.0;
                        return;
                    }
                    "turnip" | "coldsnap" | "imploder" | "putty" | "sticky" | "blackout" => {
                        let beat = if left < 1.0 { 0.12 } else { 0.5 };
                        if self.objs[i].cool <= 0.0 {
                            self.objs[i].cool = beat;
                            self.noise(Sfx::Beep, pos, 0.7, if left < 1.0 { 1.5 } else { 1.0 });
                            self.flash(pos, 50.0, [0.9, 0.2, 0.15], 0.1);
                        }
                        return;
                    }
                    _ => up * (self.objs[i].spr.h as f32 * 0.5),
                };
                if self.rng.chance(0.7) {
                    let v = up * 20.0 + self.rng.in_disc() * 45.0;
                    self.bit(BitK::Spark, pos + tip, v, lit(0xffd75e, 255), 1.0, 0.25);
                }
                self.flash(pos + tip, 34.0, [0.7, 0.45, 0.15], 0.04);
                self.hum(Sfx::Fuse, id, pos, 0.5, 1.0);
            }
            Act::Mine => {
                // Armed: goes off when anything but its resting place touches it.
                if edge {
                    return self.set_off(id, 0.0);
                }
                if !self.objs[i].on {
                    self.objs[i].t = 0.0;
                    return;
                }
                self.objs[i].t += DT;
                let t = self.objs[i].t;
                if t > 1.0 && (t * 1.2).fract() < 0.1 {
                    self.flash(pos + up * 4.0, 26.0, [0.9, 0.15, 0.1], 0.05);
                }
                if t > 1.2 {
                    let near = self.phys.solid_in(Aabb::around(pos + up * 6.0, 9.0));
                    if near.iter().any(|&n| n != id && self.objs[n as usize].real() && self.objs[n as usize].act_bombless() && self.phys.bodies[n as usize].mass > 1.0) {
                        self.noise(Sfx::Click, pos, 0.8, 1.0);
                        self.set_off(id, 0.08);
                    }
                }
            }
            Act::Chainsaw => {
                if live {
                    let j = self.rng.in_disc() * self.phys.bodies[i].mass * 9.0;
                    self.phys.impulse(id, j, pos);
                    self.hum(Sfx::Chainsaw, id, pos, 0.7, 1.0);
                    if self.rng.chance(0.2) {
                        let p = self.from_px(id, self.objs[i].pt((8.0, 3.0)));
                        self.bit(BitK::Smoke, p, v2(0.0, -14.0), 0x6d6678, 1.6, 0.8);
                    }
                }
            }
            Act::Motor | Act::Saw => {
                let saw = matches!(act, Act::Saw);
                if live {
                    let want = side * dial * if saw { 26.0 } else { 11.0 };
                    let cluster: f32 = if saw { self.phys.bodies[i].inertia } else { self.phys.cluster(id).iter().map(|&c| self.phys.bodies[c as usize].inertia + self.phys.bodies[c as usize].mass * (self.phys.bodies[c as usize].pos - pos).len2()).sum() };
                    let b = &mut self.phys.bodies[i];
                    let t = (want - b.w) * cluster.min(4.0e6) * if saw { 10.0 } else { 7.0 };
                    b.torque += t.clamp(-1.6e8, 1.6e8);
                    let speed = (b.w / want).abs().min(1.4);
                    self.hum(if saw { Sfx::Saw } else { Sfx::Motor }, id, pos, 0.45, 0.6 + speed * 0.4);
                }
            }
            Act::Piston => {
                for j in self.phys.bodies[i].joints.clone() {
                    let j = &mut self.phys.joints[j as usize];
                    if j.tag == TAG_GEAR && j.a == id {
                        let want = if live { 95.0 * dial } else { -95.0 * dial };
                        if j.motor.is_none_or(|m| m.0 != want) {
                            j.motor = Some((want, 3.0e6));
                            let head = j.b;
                            self.phys.wake(head);
                            self.noise(Sfx::Clunk, pos, 0.7, if live { 1.1 } else { 0.9 });
                        }
                    }
                }
            }
            Act::Press => {
                for j in self.phys.bodies[i].joints.clone() {
                    let j = &mut self.phys.joints[j as usize];
                    if j.tag == TAG_GEAR && j.a == id {
                        let want = if live { 34.0 * dial } else { -60.0 };
                        if j.motor.is_none_or(|m| m.0 != want) {
                            j.motor = Some((want, 5.0e6));
                            let head = j.b;
                            self.phys.wake(head);
                            self.noise(Sfx::Clunk, pos, 0.8, 0.8);
                        }
                    }
                }
                if live {
                    self.hum(Sfx::Motor, id, pos, 0.4, 0.6);
                }
            }
            Act::Blender => {
                for j in self.phys.bodies[i].joints.clone() {
                    let j = &mut self.phys.joints[j as usize];
                    if j.tag == TAG_GEAR && j.a == id {
                        j.motor = Some(if live { (30.0 * dial * side, 9.0e6) } else { (0.0, 3.0e4) });
                    }
                }
                if live {
                    self.hum(Sfx::Blend, id, pos, 0.7, 0.7 + dial * 0.3);
                }
            }
            Act::Conveyor => {
                self.phys.set_belt(id, if live { side * dial * 85.0 } else { 0.0 });
                if live {
                    self.objs[i].t += DT * dial * side;
                    if self.tick % 20 == 0 {
                        self.phys.wake_touching(id);
                    }
                    self.hum(Sfx::Belt, id, pos, 0.35, 0.8 + dial * 0.2);
                }
            }
            Act::Blower => {
                if !live {
                    return;
                }
                let mouth = pos + ahead * 14.0;
                for (n, f) in self.cone(id, mouth, ahead, 250.0, 22.0) {
                    let b = &self.phys.bodies[n as usize];
                    let gust = ahead * (520.0 * dial * f) - b.vel * 0.6;
                    let size = b.reach.clamp(3.0, 30.0) * 16.0;
                    let force = gust * (size * f).min(b.mass * 9.0);
                    let at = b.pos;
                    self.phys.force(n, force, at);
                    if self.objs[n as usize].fire > 0.0 && self.rng.chance(0.02) {
                        self.objs[n as usize].fire = (self.objs[n as usize].fire + 0.1).min(1.5);
                    }
                }
                let area = Aabb::around(mouth + ahead * 110.0, 130.0);
                for b in &mut self.bits {
                    if area.has(b.p) {
                        b.v += ahead * (16.0 * dial);
                    }
                }
                let off = ahead.perp() * self.rng.range(-15.0, 15.0);
                self.bit(BitK::Dust, mouth + off, ahead * 330.0 * dial, 0xcfd6e2, 1.0, 0.7);
                self.push_back(id, -ahead * 900.0 * dial);
                self.hum(Sfx::Air, id, pos, 0.5, 0.8 + dial * 0.25);
            }
            Act::Thruster => {
                if !live {
                    return;
                }
                let m: f32 = 24.0;
                self.phys.force(id, ahead * (m * 1500.0 * dial), pos);
                let tail = self.from_px(id, self.objs[i].pt((1.0, 11.0)));
                for _ in 0..2 {
                    let v = vel - ahead * (330.0 * dial) + self.rng.in_disc() * 36.0;
                    let k = if self.rng.chance(0.3) { BitK::Fire } else { BitK::Flame };
                    self.bit(k, tail, v, lit(0xffb84a, 255), 3.0, 0.3);
                }
                self.flash(tail, 90.0, [1.0, 0.6, 0.25], 0.04);
                self.hum(Sfx::Thrust, id, pos, 0.7, 0.85 + dial * 0.15);
            }
            Act::Magnet => {
                if !live {
                    return;
                }
                let mouth = pos + ahead * 14.0;
                for (n, f) in self.cone(id, mouth, ahead, 230.0, 60.0) {
                    if !matches!(self.objs[n as usize].main, Mat::Metal | Mat::Heavy) {
                        continue;
                    }
                    let b = &self.phys.bodies[n as usize];
                    let d = (mouth - b.pos).norm();
                    let force = d * (b.mass * 2600.0 * dial * f * f).min(9.0e5) - b.vel * b.mass * f;
                    let at = b.pos;
                    self.phys.force(n, force, at);
                    self.push_back(id, -force);
                }
                self.hum(Sfx::Buzz, id, pos, 0.35, 0.7);
            }
            Act::Spring => {
                let armed = self.objs[i].cool <= 0.0;
                let push = edge || self.objs[i].t > 0.5;
                self.objs[i].t = 0.0;
                if armed {
                    let top = pos + up * 7.0;
                    let mut any = false;
                    for n in self.phys.solid_in(Aabb::around(top, 19.0)) {
                        let b = &self.phys.bodies[n as usize];
                        if n == id || !b.movable() || (b.pos - pos).dot(up) < 4.0 || self.objs[n as usize].set == self.objs[i].set && self.objs[i].set != 0 {
                            continue;
                        }
                        let fall = -(b.vel - vel).dot(up);
                        if fall < -30.0 && !push {
                            continue;
                        }
                        any = true;
                        // Launch the whole contraption, not just the bit that touched.
                        for c in self.phys.cluster(n) {
                            if c == id {
                                continue;
                            }
                            let b = &mut self.phys.bodies[c as usize];
                            let along = b.vel.dot(up);
                            b.vel += up * (560.0 * dial.sqrt() - along).max(0.0);
                            self.phys.wake(c);
                        }
                    }
                    if any {
                        self.objs[i].cool = 0.3;
                        self.objs[i].hit = 1.0;
                        self.noise(Sfx::Boing, pos, 0.8, 1.0);
                    } else if push {
                        self.objs[i].hit = 1.0;
                        self.noise(Sfx::Boing, pos, 0.4, 1.3);
                    }
                }
            }
            Act::Plate(temp) => {
                if !live || self.tick % 3 != 0 {
                    return;
                }
                let area = self.phys.body_aabb(id).grow(3.0);
                for n in self.phys.solid_in(area) {
                    if n == id || !self.objs[n as usize].real() {
                        continue;
                    }
                    if temp > 0.0 {
                        self.warm(n, 26.0 * dial, temp * (0.7 + dial * 0.3));
                        if self.objs[n as usize].wet > 0.1 || self.limb(n).is_some() {
                            if self.rng.chance(0.2) {
                                let p = self.phys.bodies[n as usize].pos;
                                self.bit(BitK::Steam, p, v2(0.0, -30.0), 0xdfe4ec, 2.0, 0.8);
                            }
                            if self.rng.chance(0.05) {
                                self.noise(Sfx::Sizzle, pos, 0.4, 1.0);
                            }
                        }
                    } else {
                        self.chill(n, 0.06 * dial);
                    }
                }
                if temp < 0.0 && self.rng.chance(0.3) {
                    let p = pos + rot.mul(v2(self.rng.sf() * 22.0, -7.0));
                    self.bit(BitK::Cold, p, up * 12.0, 0xd6f6ff, 1.0, 0.7);
                }
            }
            Act::Gyro => {
                let mut mass = 0.0;
                if live {
                    for c in self.phys.cluster(id) {
                        mass += self.phys.bodies[c as usize].mass;
                    }
                }
                let b = &mut self.phys.bodies[i];
                b.drive = if live { Drive { k: 3.0e6 + mass * 9.0e4, d: 4.0e5 + mass * 9.0e3, max: (2.0e6 + mass * 6.0e4) * dial, target: 0.0 } } else { Drive::default() };
                if live {
                    self.objs[i].t += DT * 9.0;
                }
            }
            Act::Balloon => {
                let b = &self.phys.bodies[i];
                if b.awake {
                    let g = self.phys.gravity.y;
                    let lift = (b.mass + 15.0 * dial) * g + if g < 60.0 { 300.0 } else { 0.0 };
                    let top = pos + up * 6.0;
                    let room = clamp01((pos.y - 40.0) / 200.0);
                    self.phys.force(id, v2(0.0, -lift * room), top);
                }
            }
            Act::Battery => self.objs[i].out = true,
            Act::Button | Act::Pad => {
                let o = &mut self.objs[i];
                o.t = (o.t - DT).max(0.0);
                let w = o.spr.w as f32 * 0.5;
                let mut on = o.t > 0.0;
                if !on {
                    let area = self.phys.body_aabb(id).grow(1.5);
                    for n in self.phys.solid_in(area) {
                        let b = &self.phys.bodies[n as usize];
                        if n == id || b.is_static || self.joined(id, n) {
                            continue;
                        }
                        let bb = self.phys.body_aabb(n);
                        let near = v2(pos.x.clamp(bb.lo.x, bb.hi.x), pos.y.clamp(bb.lo.y, bb.hi.y));
                        let d = near - pos;
                        if d.dot(up) > 1.0 && d.cross(up).abs() < w && b.mass > 0.4 {
                            on = true;
                            break;
                        }
                    }
                }
                let was = self.objs[i].on;
                self.objs[i].on = on;
                self.objs[i].out = on;
                if on != was {
                    self.noise(Sfx::Button, pos, 0.5, if on { 1.1 } else { 0.9 });
                }
            }
            Act::Lever => {
                if edge {
                    self.objs[i].on = !self.objs[i].on;
                }
                self.objs[i].out = self.objs[i].on;
            }
            Act::Eye => {
                let from = pos + ahead * 9.0;
                let far = from + ahead * (420.0 * dial);
                let hit = self.phys.raycast(from, far, |n| n != id);
                let end = hit.map_or(far, |h| from.lerp(far, h.t));
                let on = hit.is_some_and(|h| self.objs[h.body as usize].real());
                self.beams.push(Beam { a: from, b: end, c: if on { 0xff5a4a } else { 0x9a2a3a }, wide: 1 });
                if on && !self.objs[i].out {
                    self.noise(Sfx::Beep, pos, 0.35, 1.4);
                }
                self.objs[i].on = on;
                self.objs[i].out = on;
            }
            Act::Ticker => {
                let o = &mut self.objs[i];
                let stop = o.input;
                if !stop {
                    o.t += DT * dial;
                }
                let on = o.t.fract() < 0.5 && !stop;
                if on != o.on {
                    o.on = on;
                    self.noise(Sfx::Relay, pos, 0.18, if on { 1.3 } else { 1.1 });
                }
                self.objs[i].out = on;
            }
            Act::Not => {
                let o = &mut self.objs[i];
                o.out = !o.input;
                o.on = o.out;
            }
            Act::And => {
                let o = &mut self.objs[i];
                o.out = o.ins > 0 && o.hot == o.ins;
                o.on = o.out;
            }
            Act::Latch => {
                if edge {
                    self.objs[i].on = !self.objs[i].on;
                    self.noise(Sfx::Relay, pos, 0.4, 1.0);
                }
                self.objs[i].out = self.objs[i].on;
            }
            Act::Horn if live && self.rng.chance(0.045) => {
                let c = [0xffd75e, 0xf07c8c, 0x9dd8f0, 0xb8e07a][self.rng.below(4)];
                let p = self.from_px(id, self.objs[i].pt((36.0, 8.0)));
                self.bit(BitK::Note, p, ahead * 22.0 + v2(0.0, -18.0), c, 1.0, 2.4);
            }
            Act::Siren if live => {
                self.objs[i].t += DT;
                self.hum(Sfx::Siren, id, pos, 0.6, dial);
            }
            Act::Coil => {
                if !live {
                    return;
                }
                self.hum(Sfx::Buzz, id, pos, 0.45, 1.0);
                if self.objs[i].cool <= 0.0 {
                    self.objs[i].cool = self.rng.range(0.1, 0.32) / dial;
                    let top = pos + up * (24.0 * self.objs[i].fit().1);
                    self.arc(top, V2::ZERO, 135.0 * dial.sqrt(), &[id]);
                }
            }
            Act::Pour(brew) => {
                // Tips out when activated, or when tilted enough.
                let (spout, dir) = match self.objs[i].kin() {
                    "wateringcan" => ((35.0, 3.0), (0.9, -0.35)),
                    _ => ((17.0, 2.0), (0.8, -0.6)),
                };
                let at = self.from_px(id, self.objs[i].pt(spout));
                let d = rot.mul(self.objs[i].dir(dir));
                if powered || d.y > 0.45 {
                    let rose = matches!(brew, Brew::Water);
                    let v = vel * 0.6 + d * self.rng.range(95.0, 150.0) + self.rng.in_disc() * if rose { 26.0 } else { 9.0 };
                    if !rose || self.tick % 2 == 0 {
                        self.pour(liquid::of_brew(brew), at + d * 3.0, v, 1.5, 1, 0);
                    }
                    if rose {
                        let v = vel * 0.6 + d * self.rng.range(95.0, 150.0) + self.rng.in_disc() * 30.0;
                        let c = if self.rng.chance(0.4) { 0xc8e6f8 } else { brew.color() };
                        self.bit(BitK::Drop(brew), at, v, c, 1.0, 2.0);
                    }
                    self.hum(Sfx::Pour, id, pos, 0.4, 1.0);
                }
            }
            Act::Torch | Act::Lighter => {
                let o = &mut self.objs[i];
                if o.on && o.wet > 0.5 {
                    o.on = false;
                    self.noise(Sfx::Quench, pos, 0.5, 1.2);
                }
                if !self.objs[i].on {
                    if self.objs[i].fire > 0.1 {
                        self.objs[i].on = true;
                    }
                    return;
                }
                let tip = self.torch_tip(id);
                let big = matches!(act, Act::Torch);
                if self.rng.chance(if big { 0.55 } else { 0.25 }) {
                    let v = vel * 0.5 + v2(self.rng.sf() * 7.0, -18.0);
                    let size = if big { self.rng.range(2.0, 3.6) } else { 1.4 };
                    self.bit(BitK::Flame, tip, v, lit(0xffb84a, 255), size, 0.4);
                }
                if self.tick % 3 == 0 {
                    for n in self.phys.solid_in(Aabb::around(tip - v2(0.0, 4.0), if big { 7.0 } else { 4.0 })) {
                        if n != id && self.objs[n as usize].real() && !self.joined(id, n) {
                            self.warm(n, if big { 34.0 } else { 20.0 }, 700.0);
                        }
                    }
                }
            }
            Act::Lantern => {
                let o = &mut self.objs[i];
                if o.on && o.wet > 0.6 {
                    o.on = false;
                    self.noise(Sfx::Quench, pos, 0.5, 1.2);
                }
                self.objs[i].out = self.objs[i].on;
            }
            Act::Bandage => {
                if self.tick % 4 != 0 {
                    return;
                }
                let area = self.phys.body_aabb(id).grow(2.0);
                for n in self.phys.solid_in(area) {
                    let Some((f, p)) = self.limb(n) else { continue };
                    if self.folks[f].leak[p] < 0.004 && self.folks[f].hp[p] > 0.9 {
                        continue;
                    }
                    self.folks[f].leak[p] = 0.0;
                    self.folks[f].hp[p] = (self.folks[f].hp[p] + 0.35).min(1.0);
                    self.wrap_wound(n);
                    self.noise(Sfx::Connect, pos, 0.6, 1.0);
                    return self.kill(id);
                }
            }
            Act::Truck => {
                let want = if live { side * dial * 13.0 } else { 0.0 };
                for j in self.phys.bodies[i].joints.clone() {
                    let j = &mut self.phys.joints[j as usize];
                    if j.tag == TAG_GEAR && j.a == id {
                        j.motor = Some((want, if live { 1.5e6 } else { 3.0e5 }));
                    }
                }
                if live {
                    let fast = clamp01(vel.len() / 380.0);
                    let tractor = self.objs[i].kin() == "tractor";
                    self.hum(Sfx::Motor, id, pos, 0.55, if tractor { 0.4 } else { 0.7 } + fast * 0.7);
                    if self.rng.chance(0.3) {
                        let p = self.from_px(id, self.objs[i].pt(if tractor { (84.0, 1.0) } else { (2.0, 46.0) }));
                        let v = if tractor { v2(0.0, -34.0) } else { -ahead * 26.0 + v2(0.0, -8.0) };
                        self.bit(BitK::Smoke, p, v, 0x77707f, 2.0, 1.1);
                    }
                }
            }
            _ => self.gadget(id, act, &Now { edge, live, side, dial, pos, rot, vel, ahead, up }),
        }
    }

    /// The power has gone: motors let go, brakes don't.
    fn sag(&mut self, id: Id, act: &Act) {
        let i = id as usize;
        match act {
            Act::Conveyor => self.phys.set_belt(id, 0.0),
            Act::Gyro | Act::Rotor | Act::Hover => {
                self.phys.bodies[i].drive = Drive::default();
                if matches!(act, Act::Rotor) {
                    self.objs[i].t = 0.0;
                }
            }
            Act::Truck | Act::Blender => {
                for j in self.phys.bodies[i].joints.clone() {
                    let j = &mut self.phys.joints[j as usize];
                    if j.tag == TAG_GEAR && j.a == id {
                        j.motor = Some((0.0, 3.0e4));
                    }
                }
            }
            Act::Turret => {
                for j in self.phys.bodies[i].joints.clone() {
                    let head = self.phys.joints[j as usize].b;
                    if self.phys.joints[j as usize].tag == TAG_GEAR && head != id {
                        self.objs[head as usize].on = false;
                    }
                }
            }
            _ => {}
        }
        if self.rng.chance(0.015) {
            let p = self.phys.bodies[i].pos + self.rng_disc(6.0);
            self.spray(BitK::Spark, p, v2(0.0, -20.0), 50.0, 3, lit(0x9ab8ff, 255), 0.3);
        }
    }

    /// Putty sticks to the first thing it touches, until somebody pulls it off.
    pub(super) fn cling(&mut self, id: Id) {
        let b = &self.phys.bodies[id as usize];
        if !b.awake || b.pinned || self.grab.as_ref().is_some_and(|g| g.body == id) {
            return;
        }
        if self.links.iter().any(|l| l.tie != Tie::Wire && (l.a == id || l.b == id)) {
            return;
        }
        // Something fast may have bounced off already: it still counts.
        let touch = |c: &&crate::phys::Contact| (c.ba == id || c.bb == id) && (c.p[0].sep < 1.0 || c.p[0].tot > 0.0);
        let Some(c) = self.phys.contacts.iter().find(touch) else { return };
        let other = if c.ba == id { c.bb } else { c.ba };
        if !self.phys.bodies[other as usize].alive {
            return;
        }
        let p = self.phys.bodies[c.ba as usize].pos0 + c.p[0].ra;
        self.tie(Tie::Weld, other, id, p, p, true);
        self.noise(Sfx::Squish, p, 0.5, 1.4);
    }

    /// Reaction force on a machine, but never enough to make it fly off by itself.
    fn push_back(&mut self, id: Id, f: V2) {
        let b = &self.phys.bodies[id as usize];
        let lim = b.mass * self.phys.gravity.y.abs().max(60.0) * 0.35;
        let at = b.pos;
        if b.awake {
            self.phys.force(id, f.clamp_len(lim), at);
        }
    }

    pub fn torch_tip(&self, id: Id) -> V2 {
        let o = &self.objs[id as usize];
        let p = if matches!(o.act(), Act::Torch) { (29.0, 3.0) } else { (3.0, 0.0) };
        self.from_px(id, o.pt(p))
    }

    /// Are these two connected by any joint?
    pub fn joined(&self, a: Id, b: Id) -> bool {
        self.phys.bodies[a as usize].joints.iter().any(|&j| self.phys.joints[j as usize].other(a) == b)
    }

    /// Cover broken skin with gauze.
    fn wrap_wound(&mut self, id: Id) {
        let s = Arc::make_mut(&mut self.objs[id as usize].spr);
        for y in 0..s.h {
            for x in 0..s.w {
                let i = (y * s.w + x) as usize;
                if s.mat[i] & crate::art::folk::SCAR != 0 {
                    s.col[i] = if (x + y) % 3 == 0 { 0xd6cdae } else { 0xf0ead6 };
                }
            }
        }
    }

    // ---- shooting -----------------------------------------------------------------------

    fn shoot(&mut self, id: Id, g: &Gun) {
        let o = &self.objs[id as usize];
        let b = &self.phys.bodies[id as usize];
        let at = self.from_px(id, o.pt(g.muzzle));
        let dir = b.rot.mul(v2(if o.flip { -1.0 } else { 1.0 }, 0.0));
        let (vel, flip) = (b.vel, o.flip);
        match g.ammo {
            Ammo::Bullet | Ammo::Nail => {
                for _ in 0..g.count {
                    let v = Rot::new(self.rng.sf() * g.spread).mul(dir) * g.speed * self.rng.range(0.96, 1.04);
                    // Start a little inside the barrel so point-blank shots still connect.
                    let p = at - dir * 5.0;
                    self.shots.push(Shot { p, v, e: g.energy, full: g.energy, push: g.push, ammo: g.ammo, from: id, age: 0.0, tail: at });
                }
                if g.ammo == Ammo::Bullet {
                    let big = (g.energy * g.count as f32 / 300.0).sqrt().clamp(0.7, 2.0);
                    self.flash(at + dir * 5.0, 70.0 * big, [1.3, 0.95, 0.45], 0.05);
                    for i in 0..(5.0 * big) as usize {
                        let v = dir * (60.0 + 50.0 * i as f32) + self.rng.in_disc() * 30.0 + vel;
                        self.bit(BitK::Flame, at + dir * (1.0 + i as f32 * 1.7), v, lit(0xffe08a, 255), (3.4 - i as f32 * 0.4).max(1.0) * big, 0.05);
                    }
                    self.bit(BitK::Smoke, at + dir * 4.0, dir * 30.0 + v2(0.0, -12.0), 0x8a8494, 1.8 * big, 0.7);
                    if g.sfx == Sfx::Musket {
                        // Black powder: nobody sees what they hit.
                        for k in 0..18 {
                            let v = dir * self.rng.range(20.0, 190.0) + self.rng.in_disc() * 34.0 + v2(0.0, -10.0);
                            let (size, life) = (self.rng.range(4.0, 8.5), self.rng.range(1.2, 2.6));
                            self.bit(BitK::Smoke, at + dir * 6.0, v, if k % 2 == 0 { 0xb8b2c0 } else { 0x9a94a4 }, size, life);
                        }
                    }
                }
                if g.case {
                    let port = self.from_px(id, self.objs[id as usize].pt((g.muzzle.0 * 0.45, g.muzzle.1)));
                    let v = vel - dir * self.rng.range(20.0, 60.0) + v2(0.0, -self.rng.range(90.0, 150.0));
                    let c = if g.count > 1 { 0xc0423a } else { 0xe0b04a };
                    self.bit(BitK::Chip, port, v, c, if g.energy > 250.0 || g.count > 1 { 2.0 } else { 1.0 }, 3.0);
                    if self.rng.chance(0.35) {
                        self.noise(Sfx::Casing, port, 0.12, 1.0);
                    }
                }
            }
            Ammo::Bolt | Ammo::Rocket => {
                let key = if g.ammo == Ammo::Bolt { "bolt" } else { "cobshell" };
                if let Some(n) = self.make_item(key, flip, at + dir * if g.ammo == Ammo::Bolt { 12.0 } else { 9.0 }) {
                    let ang = self.phys.bodies[id as usize].ang;
                    let p = self.phys.bodies[n as usize].pos;
                    self.phys.place(n, p, ang);
                    self.phys.bodies[n as usize].vel = vel + dir * g.speed;
                    // Don't trip over the launcher.
                    let group = self.phys.bodies[id as usize].group;
                    self.phys.bodies[n as usize].group = group;
                    if g.ammo == Ammo::Rocket {
                        self.objs[n as usize].on = true;
                        self.objs[n as usize].t = 9.0;
                        self.phys.bodies[n as usize].grav = 0.25;
                        self.flash(at, 80.0, [1.2, 0.8, 0.4], 0.08);
                        self.smoke(at, 5, 4.0, 3.0, 0x8a8494);
                    } else {
                        self.objs[n as usize].life = 60.0;
                    }
                }
            }
            Ammo::Flame | Ammo::Frost => {
                let fire = g.ammo == Ammo::Flame;
                for _ in 0..2 {
                    let v = vel * 0.7 + Rot::new(self.rng.sf() * g.spread).mul(dir) * g.speed * self.rng.range(0.8, 1.15);
                    if fire {
                        self.bit(BitK::Fire, at, v, lit(0xffb84a, 255), 3.0, 0.75);
                    } else {
                        self.bit(BitK::Cold, at, v, 0xd6f6ff, 2.0, 0.7);
                    }
                }
                if fire {
                    self.flash(at + dir * 20.0, 100.0, [0.9, 0.55, 0.2], 0.05);
                }
                self.hum(g.sfx, id, at, 0.7, 1.0);
            }
            Ammo::Arc => {
                let hold: Vec<Id> = self.phys.cluster(id);
                if self.arc(at, dir, 190.0, &hold).is_empty() {
                    // Nothing in range: a harmless crackle.
                    let end = at + Rot::new(self.rng.sf() * 0.5).mul(dir) * self.rng.range(30.0, 70.0);
                    self.zap_line(at, end);
                    self.noise(Sfx::Zap, at, 0.35, 1.3);
                }
            }
            Ammo::Beam => self.ray(id, at, dir),
            Ammo::Throw(key) => self.throw(id, key, g, at, dir),
            Ammo::Stream => {
                let k = self.objs[id as usize].holds().unwrap_or(liquid::K_WATER);
                let d = Rot::new(self.rng.sf() * g.spread).mul(dir);
                self.stream(k, at + dir * 3.0, d, 2.6 * self.objs[id as usize].dial, 0);
                self.hum(Sfx::Pour, id, at, 0.5, 1.3);
            }
            Ammo::Rail => {
                self.shots.push(Shot { p: at - dir * 5.0, v: dir * g.speed, e: g.energy, full: g.energy, push: g.push, ammo: g.ammo, from: id, age: 0.0, tail: at });
                self.flash(at + dir * 8.0, 170.0, [0.6, 1.2, 1.6], 0.1);
                self.spray(BitK::Spark, at, dir * 120.0, 90.0, 14, lit(0x8af0ff, 255), 0.4);
            }
            Ammo::Harpoon => self.harpoon(id, g, at, dir),
            Ammo::Puff => self.puff(id, at, dir),
        }
        if !matches!(g.ammo, Ammo::Flame | Ammo::Frost | Ammo::Beam | Ammo::Arc | Ammo::Stream) {
            let wob = self.rng.range(0.96, 1.04);
            let quiet = matches!(g.ammo, Ammo::Throw("pebble" | "popcorn"));
            self.noise(g.sfx, at, if g.auto { 0.7 } else { 0.9 }, wob);
            if !quiet {
                self.scare(at, 260.0, id);
            }
        }
        if g.kick > 0.0 {
            self.phys.impulse(id, -dir * g.kick, at);
        }
    }

    /// Send an item on its way. Whatever has a fuse gets lit first.
    fn throw(&mut self, id: Id, key: &str, g: &Gun, at: V2, dir: V2) {
        let flip = self.objs[id as usize].flip;
        let Some(n) = self.make_item(key, flip, at) else { return };
        let i = n as usize;
        let key = self.objs[i].kin();
        let (ang, vel, group) = (self.phys.bodies[id as usize].ang, self.phys.bodies[id as usize].vel, self.phys.bodies[id as usize].group);
        // Far enough out that nothing gets stuck in the barrel.
        let p = at + dir * (self.objs[i].spr.w as f32 * 0.5 + 2.5).min(14.0);
        self.phys.place(n, p, ang);
        let d = Rot::new(self.rng.sf() * g.spread).mul(dir);
        self.phys.bodies[i].vel = vel + d * (g.speed * self.rng.range(0.96, 1.04));
        self.phys.bodies[i].w = if matches!(key, "popcorn" | "pebble") { self.rng.sf() * 14.0 } else { 0.0 };
        self.phys.bodies[i].group = group;
        let o = &mut self.objs[i];
        match o.act() {
            Act::Bomb(b) => {
                o.on = true;
                o.t = b.fuse.min(2.2);
            }
            Act::Flare => o.on = true,
            _ if key == "popcorn" => o.life = 12.0,
            _ if key == "pebble" => o.life = 20.0,
            _ => {}
        }
        if key == "cannonball" {
            self.flash(at + dir * 8.0, 190.0, [1.5, 1.0, 0.5], 0.08);
            self.smoke(at + dir * 8.0, 14, 9.0, 6.0, 0x9a94a4);
            for k in 0..14 {
                let v = dir * (90.0 + 40.0 * k as f32) + self.rng.in_disc() * 60.0;
                self.bit(BitK::Flame, at + dir * (k as f32 * 2.0), v, lit(0xffd98a, 255), 5.0, 0.09);
            }
            self.jolt(5.0);
        } else if !matches!(key, "pebble" | "popcorn") {
            self.flash(at + dir * 4.0, 70.0, [1.1, 0.7, 0.35], 0.06);
            self.smoke(at, 4, 3.0, 2.6, 0x8a8494);
        }
    }

    /// The reel lets go of as much line as a flying harpoon needs.
    fn pay_out(&mut self, id: Id) {
        let Some(l) = self.links.iter().find(|l| l.tie == Tie::Rope && l.a == id && l.b != NONE && self.objs[l.b as usize].kin() == "harpoon_bolt") else { return };
        let (a, b) = self.ends(l);
        let (far, d) = ((b - a).len(), (b - a).norm());
        let fast = (self.phys.bodies[l.b as usize].vel - self.phys.bodies[id as usize].vel).dot(d);
        let j = &mut self.phys.joints[l.joint as usize];
        let need = far + fast * DT * 1.5 + 6.0;
        if fast > 120.0 && j.len.1 < need {
            j.len.1 = need.min(LINE);
        }
    }

    /// A bolt on a line. The next one cuts the old line.
    fn harpoon(&mut self, id: Id, g: &Gun, at: V2, dir: V2) {
        for k in (0..self.links.len()).rev() {
            let l = &self.links[k];
            if l.tie == Tie::Rope && l.a == id && l.b != NONE && self.objs[l.b as usize].kin() == "harpoon_bolt" {
                self.untie(k);
            }
        }
        let flip = self.objs[id as usize].flip;
        let Some(n) = self.make_item("harpoon_bolt", flip, at + dir * 12.0) else { return };
        let i = n as usize;
        let (ang, vel, group) = (self.phys.bodies[id as usize].ang, self.phys.bodies[id as usize].vel, self.phys.bodies[id as usize].group);
        let p = self.phys.bodies[i].pos;
        self.phys.place(n, p, ang);
        self.phys.bodies[i].vel = vel + dir * g.speed;
        self.phys.bodies[i].group = group;
        let tail = self.from_px(n, self.objs[i].pt((1.0, 2.5)));
        // The line comes out below the muzzle.
        let reel = self.from_px(id, self.objs[id as usize].pt(if self.objs[id as usize].kin() == "harpoon" { (30.0, 12.0) } else { g.muzzle }));
        if self.tie(Tie::Rope, id, n, reel, tail, true) {
            let j = self.links.last().unwrap().joint;
            self.phys.joints[j as usize].len = (0.0, (tail - reel).len() + g.speed * DT * 1.5 + 6.0);
        }
        self.smoke(at, 3, 3.0, 2.4, 0x8a8494);
    }

    /// Air, all at once.
    fn puff(&mut self, id: Id, at: V2, dir: V2) {
        let mine = self.phys.cluster(id);
        for (n, f) in self.cone(id, at, dir, 270.0, 34.0) {
            if mine.contains(&n) {
                continue;
            }
            let b = &self.phys.bodies[n as usize];
            let (p, m, size) = (b.pos, b.mass, b.reach);
            // Big light things fly, small heavy things stay.
            let push = (400.0 * f.sqrt()).min(size * 900.0 / m.max(0.2)) * m;
            self.phys.impulse(n, (dir + v2(0.0, -0.25)) * push, p);
            if let Some((k, _)) = self.limb(n) {
                self.folks[k].fall = self.folks[k].fall.max(1.2);
            }
            let o = &mut self.objs[n as usize];
            if o.fire > 0.0 && o.fire < 0.8 {
                // Like a birthday cake.
                o.fire = 0.0;
            }
        }
        for b in &mut self.fluid.beads {
            let d = b.p - at;
            let x = d.dot(dir);
            if x > -4.0 && x < 200.0 && d.cross(dir).abs() < 26.0 + x * 0.25 {
                b.v += (dir + v2(0.0, -0.3)) * (330.0 * (1.0 - x / 220.0));
            }
        }
        self.fluid.stir(Aabb::around(at + dir * 100.0, 130.0));
        for k in 0..26 {
            let v = dir * self.rng.range(200.0, 620.0) + self.rng.in_disc() * 90.0;
            let c = if k % 3 == 0 { 0xffffff } else { 0xcfd6e2 };
            self.bit(BitK::Dust, at + dir * 4.0, v, c, 1.0, 0.45);
        }
        self.ring(at + dir * 20.0, 6.0, 46.0, 0xe6ecf4, 0.22);
    }

    /// Everyone nearby who can still hear gets nervous.
    pub fn scare(&mut self, at: V2, r: f32, by: Id) {
        let holder = self.links.iter().find(|l| l.tie == Tie::Grip && l.b == by).map(|l| self.objs[l.a as usize].folk);
        for f in 0..self.folks.len() {
            let head = self.folks[f].part[HEAD];
            if self.folks[f].here && head != NONE && holder != Some(f as u32) {
                let d = (self.phys.bodies[head as usize].pos - at).len();
                if d < r {
                    self.folks[f].fear = (self.folks[f].fear + 0.3 * (1.0 - d / r)).min(1.0);
                }
            }
        }
    }

    /// Lightning to the nearest thing that conducts, and on from there.
    pub fn arc(&mut self, from: V2, dir: V2, reach: f32, skip: &[Id]) -> Vec<Id> {
        let mut at = from;
        let mut aim = dir;
        let mut seen = skip.to_vec();
        let mut hit = Vec::new();
        for hop in 0..4 {
            let far = reach * if hop == 0 { 1.0 } else { 0.5 };
            let mut best: Option<(f32, Id, V2)> = None;
            for n in self.phys.solid_in(Aabb::around(at, far)) {
                let o = &self.objs[n as usize];
                if !o.real() || seen.contains(&n) || !(o.main.info().conducts || o.wet > 0.3) {
                    continue;
                }
                let bb = self.phys.body_aabb(n);
                let mid = bb.center();
                let q = v2(at.x.clamp(bb.lo.x, bb.hi.x), at.y.clamp(bb.lo.y, bb.hi.y)).lerp(mid, 0.15);
                let (d, l) = (q - at).norm_len();
                if l > far || (hop == 0 && aim != V2::ZERO && d.dot(aim) < 0.55) {
                    continue;
                }
                let score = l * (1.4 - if aim == V2::ZERO { 0.0 } else { d.dot(aim) * 0.6 }) * self.rng.range(0.8, 1.2);
                if best.is_none_or(|b| score < b.0) {
                    best = Some((score, n, q));
                }
            }
            let Some((_, n, q)) = best else { break };
            hit.push(n);
            self.zap_line(at, q);
            self.noise(Sfx::Zap, q, 0.6, 1.0);
            self.electrify(n, 1.0 - hop as f32 * 0.18);
            seen.push(n);
            if let Some((f, _)) = self.limb(n) {
                seen.extend(self.folks[f].part);
            }
            aim = (q - at).norm();
            at = q;
        }
        hit
    }

    /// The Sunbeam: burns, cuts, and bounces off metal.
    fn ray(&mut self, id: Id, mut at: V2, mut dir: V2) {
        let mut skip = id;
        let mut heat = 1.0;
        for _ in 0..6 {
            let far = at + dir * 1400.0;
            let hit = self.phys.raycast(at, far, |n| n != skip);
            let end = hit.map_or(far, |h| at.lerp(far, h.t));
            self.beams.push(Beam { a: at, b: end, c: 0xfff2a8, wide: 3 });
            self.beams.push(Beam { a: at, b: end, c: 0xffffff, wide: 1 });
            let Some(h) = hit else { break };
            self.flash(end, 60.0, [1.0, 0.8, 0.4], 0.04);
            if self.rng.chance(0.6) {
                self.spray(BitK::Spark, end, h.n * 30.0, 60.0, 1, lit(0xffe9a0, 255), 0.35);
            }
            if !self.objs[h.body as usize].real() {
                let p = end + dir;
                self.land.stain(p.x as i32, p.y as i32, 0x1a141c, 0.3);
                break;
            }
            let main = self.objs[h.body as usize].main;
            if matches!(main, Mat::Metal | Mat::Glass) && heat > 0.3 {
                self.warm(h.body, 4.0, 420.0);
                if main == Mat::Glass {
                    // Straight through, a little bent.
                    at = end + dir * 8.0;
                    skip = h.body;
                    heat *= 0.8;
                    continue;
                }
                dir = (dir - h.n * (2.0 * dir.dot(h.n))).norm();
                at = end + h.n * 0.6;
                skip = NONE;
                heat *= 0.8;
                continue;
            }
            self.warm(h.body, 12.0 * heat, 900.0);
            if self.tick % 2 == 0 {
                let p = self.to_px(h.body, end + dir * 1.5);
                let d = self.phys.bodies[h.body as usize].rot.inv_mul(dir);
                let deep = 3.0 * heat;
                self.cut_line(h.body, p - d * 2.0, p + d * deep, 0.7);
                self.hurt(h.body, 0.05 * heat, end, true);
                self.char_near(h.body, p);
            }
            break;
        }
        self.hum(Sfx::Ray, id, at, 0.6, 1.0);
    }

    /// Blacken the rim of a burn.
    fn char_near(&mut self, id: Id, p: V2) {
        for _ in 0..5 {
            let q = p + self.rng.in_disc() * 3.5;
            let (x, y) = (q.x.floor() as i32, q.y.floor() as i32);
            let s = &self.objs[id as usize].spr;
            if s.inside(x, y) && s.mat[(y * s.w + x) as usize] != 0 {
                let i = (y * s.w + x) as usize;
                let s = Arc::make_mut(&mut self.objs[id as usize].spr);
                s.col[i] = mix(s.col[i] & 0xff_ffff, 0x231a1e, 0.6).max(1);
            }
        }
    }

    // ---- things that chew ---------------------------------------------------------------

    /// Saws, chainsaws and blender blades eat whatever they touch.
    fn run_cutters(&mut self) {
        let mut jobs: Vec<(Id, Id, V2, V2)> = Vec::new();
        for c in &self.phys.contacts {
            for (a, b, n) in [(c.ba, c.bb, c.n), (c.bb, c.ba, -c.n)] {
                let Kind::Item(k) = self.objs[a as usize].kind else { continue };
                let teeth = match items()[k as usize].act {
                    Act::Saw => self.phys.bodies[a as usize].w.abs() > 8.0,
                    Act::Chainsaw => self.objs[a as usize].live(),
                    Act::Rotor => self.objs[a as usize].t > 0.5,
                    Act::Plain => items()[k as usize].kin() == "blender_blade" && self.phys.bodies[a as usize].w.abs() > 8.0,
                    _ => false,
                };
                if !teeth || c.p[0].sep > 1.5 {
                    continue;
                }
                let p = self.phys.bodies[c.ba as usize].pos0 + c.p[0].ra;
                jobs.push((a, b, p, n));
            }
        }
        for (a, b, p, n) in jobs {
            if !self.phys.bodies[a as usize].alive || !self.phys.bodies[b as usize].alive {
                continue;
            }
            let act = self.objs[a as usize].act();
            if matches!(act, Act::Chainsaw) {
                // Only the bar cuts.
                let q = self.to_px(a, p);
                let x = if self.objs[a as usize].flip { self.objs[a as usize].spr.w as f32 - q.x } else { q.x };
                if x < 19.0 * self.objs[a as usize].fit().0 {
                    continue;
                }
            }
            if matches!(act, Act::Rotor) && self.to_px(a, p).y > 7.0 * self.objs[a as usize].fit().1 {
                // The foot is harmless.
                continue;
            }
            let run = n.perp() * if self.objs[a as usize].flip { -1.0 } else { 1.0 };
            if !self.objs[b as usize].real() {
                if self.rng.chance(0.4) {
                    let c = self.ground(b).map_or(0x9a969e, crate::gfx::terrain::Skin::dust);
                    self.spray(BitK::Dust, p, run * 90.0, 50.0, 1, c, 0.6);
                }
                continue;
            }
            let main = self.objs[b as usize].main;
            if matches!(main, Mat::Metal | Mat::Heavy | Mat::Stone) || self.objs[b as usize].proof {
                self.spray(BitK::Spark, p, run * 160.0, 80.0, 2, lit(0xffd75e, 255), 0.4);
                let m = self.phys.bodies[b as usize].mass.min(12.0);
                self.phys.impulse(b, run * m * 14.0, p);
                continue;
            }
            if self.objs[b as usize].hush < -0.03 || self.tick % 2 == 0 {
                let deep = match main {
                    Mat::Wood | Mat::Ice => 1.9,
                    Mat::Glass => {
                        self.shatter(b, p, n, 1.0);
                        continue;
                    }
                    _ => 2.8,
                };
                let q = self.to_px(b, p + n * 1.2);
                let gone = self.carve(b, q, deep, run * 130.0);
                if gone > 0 {
                    if let Some((f, _)) = self.limb(b) {
                        let sp = self.folks[f].species();
                        self.hurt(b, 0.055, p, true);
                        self.gush(p, run * 120.0, 90.0, 5, sp.juice, sp.living);
                        if self.rng.chance(0.15) {
                            self.noise(Sfx::Squish, p, 0.5, 1.0);
                        }
                    } else if self.rng.chance(0.1) {
                        self.noise(Sfx::Wood, p, 0.3, 1.4);
                    }
                }
                let m = self.phys.bodies[b as usize].mass.min(8.0);
                self.phys.impulse(b, run * m * 7.0, p);
            }
        }
    }
}

impl Obj {
    fn act_bombless(&self) -> bool {
        !matches!(self.act(), Act::Mine)
    }
}

