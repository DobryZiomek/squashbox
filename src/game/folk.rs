//! The patchfolk: putting them together, keeping them on their feet, and what goes on inside.
//!
//! Every limb is a body with a muscle: a spring towards a world angle. Poses are just lists of
//! angles. A folk stays conscious while its wick burns, and the wick needs juice, a working
//! heart-seed and a dry head.

use super::*;
use crate::art::folk::{part::*, Mood, Species};

/// What each part hangs from.
pub const PARENT: [usize; COUNT] = [CHEST, CHEST, CHEST, BELLY, CHEST, ARM_L, CHEST, ARM_R, HIP, THIGH_L, SHIN_L, HIP, THIGH_R, SHIN_R];

/// How far a joint bends, measured as "lower end swings forward": least and most.
const BEND: [(f32, f32); COUNT] = [
    (-0.5, 0.5),
    (0.0, 0.0),
    (-0.3, 0.5),
    (-0.3, 0.5),
    (-1.1, 3.2),
    (-0.05, 2.5),
    (-1.1, 3.2),
    (-0.05, 2.5),
    (-0.6, 2.1),
    (-2.4, 0.05),
    (-0.55, 0.6),
    (-0.6, 2.1),
    (-2.4, 0.05),
    (-0.55, 0.6),
];

/// Pull needed to tear a joint apart, in body weights.
const HOLD: [f32; COUNT] = [46.0, 0.0, 60.0, 60.0, 36.0, 32.0, 36.0, 32.0, 52.0, 44.0, 34.0, 52.0, 44.0, 34.0];

/// Drawing order within one folk, back to front.
pub const LAYER: [u32; COUNT] = [8, 7, 6, 5, 0, 1, 12, 13, 2, 3, 4, 9, 10, 11];

const FEET: u32 = 1 << FOOT_L | 1 << FOOT_R | 1 << SHIN_L | 1 << SHIN_R;

/// What the player told a folk to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Order {
    Idle,
    Walk(i8),
    Sit,
    Limp,
}

#[derive(Clone, Debug)]
pub struct Folk {
    pub species: usize,
    /// Slots get reused; false = nobody lives here.
    pub here: bool,
    /// Main body of each part, [`NONE`] once destroyed.
    pub part: [Id; COUNT],
    /// Joint to the parent, [`NONE`] once severed.
    pub joint: [u32; COUNT],
    /// Where that joint sits in the part's sprite.
    pub socket: [V2; COUNT],
    /// Bit per part still connected to the chest.
    pub whole: u32,
    pub group: u32,
    pub flip: bool,
    pub mass: f32,
    /// Chest centre to soles when standing straight.
    pub height: f32,
    /// The flame: 1 = bright and awake, 0 = out.
    pub wick: f32,
    pub lit: bool,
    pub sap: f32,
    pub seed: f32,
    pub pain: f32,
    pub fear: f32,
    pub stun: f32,
    pub jolt: f32,
    pub hp: [f32; COUNT],
    pub leak: [f32; COUNT],
    /// Where each part is leaking from, relative to its centre.
    pub wound: [V2; COUNT],
    pub zest: f32,
    pub nap: f32,
    pub acid: f32,
    pub fizz: f32,
    pub graft: f32,
    /// Seconds of rind as hard as steel.
    pub steel: f32,
    pub order: Order,
    pub touch: u32,
    pub prop: u32,
    pub stiff: bool,
    /// Muscles off. Hands, feet and head then slide easily, so bodies end up lying flat.
    pub limp: bool,
    /// Seconds since anything, and since the feet, touched ground.
    pub air: f32,
    pub lost: f32,
    pub down: f32,
    pub rise: f32,
    /// Seconds of helpless tumbling left after losing balance.
    pub fall: f32,
    pub stride: f32,
    pub going: f32,
    pub swing: f32,
    /// What the near and the far hand are holding. Refreshed every tick.
    pub held: [Id; 2],
    pub mood: Mood,
    pub blink: f32,
    pub look: f32,
    pub hush: f32,
    pub sting: f32,
}

impl Folk {
    pub fn species(&self) -> &'static Species {
        species(self.species)
    }
    /// The end of a limb that stays with the body when it is cut.
    pub fn socket(&self, part: usize) -> Option<V2> {
        (part != CHEST && self.joint[part] != NONE).then_some(self.socket[part])
    }
    pub fn has(&self, part: usize) -> bool {
        self.whole >> part & 1 != 0
    }
    pub fn aware(&self) -> bool {
        self.lit && self.wick > 0.22 && self.stun <= 0.0 && self.has(HEAD) && !self.stiff
    }
    fn legs(&self) -> f32 {
        let leg = |a: usize, b: usize| if self.has(a) && self.has(b) { self.hp[a].min(self.hp[b]) } else { 0.0 };
        let (l, r) = (leg(THIGH_L, SHIN_L), leg(THIGH_R, SHIN_R));
        l.max(r) * 0.7 + l.min(r) * 0.3
    }
    /// Short description of how they are doing.
    pub fn state(&self) -> &'static str {
        if !self.species().living {
            return "Made of straw";
        }
        if !self.lit {
            return "Snuffed out";
        }
        if self.stiff {
            return "Frozen stiff";
        }
        if self.nap > 0.1 || self.stun > 0.0 || self.wick < 0.22 {
            return "Out cold";
        }
        if self.jolt > 0.0 {
            return "Electrified";
        }
        if self.fear > 0.5 {
            return "Terrified";
        }
        if self.pain > 0.45 {
            return "In agony";
        }
        if self.pain > 0.12 || self.sap < 0.6 {
            return "Hurting";
        }
        "Doing fine"
    }
}

impl Game {
    /// Build a folk standing upright, with the middle of its picture at `pos`.
    pub fn spawn_folk(&mut self, s: usize, pos: V2, flip: bool) -> Vec<Id> {
        let (doll, right, left) = doll(s);
        let sp = species(s);
        let size = |i: usize| v2(doll.sprites[i].w as f32, doll.sprites[i].h as f32);
        let long = |i: usize| doll.bottom[i].y - doll.top[i].y;
        // Lay everything out facing right, with the origin between the soles.
        let hip_y = -(size(FOOT_L).y - doll.top[FOOT_L].y) - long(SHIN_L) - long(THIGH_L);
        let mut at = [V2::ZERO; COUNT];
        let mut knot = [V2::ZERO; COUNT];
        at[HIP] = v2(0.0, hip_y) - doll.bottom[HIP];
        at[BELLY] = at[HIP] + doll.top[HIP] - doll.bottom[BELLY];
        at[CHEST] = at[BELLY] + doll.top[BELLY] - doll.bottom[CHEST];
        at[HEAD] = at[CHEST] + doll.top[CHEST] - doll.bottom[HEAD];
        knot[HIP] = at[HIP] + doll.top[HIP];
        knot[BELLY] = at[BELLY] + doll.top[BELLY];
        knot[HEAD] = at[HEAD] + doll.bottom[HEAD];
        for (th, sh, ft, x) in [(THIGH_L, SHIN_L, FOOT_L, doll.hip_gap), (THIGH_R, SHIN_R, FOOT_R, -doll.hip_gap)] {
            knot[th] = v2(x, hip_y);
            knot[sh] = knot[th] + v2(0.0, long(th));
            knot[ft] = knot[sh] + v2(0.0, long(sh));
        }
        for (ar, fo, x) in [(ARM_L, FORE_L, doll.shoulder), (ARM_R, FORE_R, -doll.shoulder)] {
            knot[ar] = v2(x, at[CHEST].y + 3.0);
            knot[fo] = knot[ar] + v2(0.0, long(ar));
        }
        for i in [ARM_L, FORE_L, ARM_R, FORE_R, THIGH_L, SHIN_L, FOOT_L, THIGH_R, SHIN_R, FOOT_R] {
            at[i] = knot[i] - doll.top[i];
        }
        let mirror = |p: V2| if flip { v2(-p.x, p.y) } else { p };
        let base = pos + v2(0.0, 40.0);

        let f = match self.folks.iter().position(|k| !k.here) {
            Some(i) => i,
            None => {
                self.folks.push(Folk::blank());
                self.folks.len() - 1
            }
        };
        let mut k = Folk::blank();
        k.species = s;
        k.here = true;
        k.flip = flip;
        k.group = self.fresh();
        k.lit = sp.living;
        k.wick = if sp.living { 1.0 } else { 0.0 };
        k.blink = self.rng.range(1.0, 5.0);
        k.whole = (1 << COUNT) - 1;
        self.order += 1;
        let z = self.order << 4;
        for i in 0..COUNT {
            let spr = if flip { &left[i] } else { &right[i] }.clone();
            let mid = base + mirror(at[i] + size(i) * 0.5);
            let Some(id) = self.make(Kind::Part, spr, flip, mid, 0.0) else { continue };
            let o = &mut self.objs[id as usize];
            o.folk = f as u32;
            o.part = i as u8;
            o.z = z + LAYER[i];
            o.heft = sp.density;
            o.sap = sp.juice;
            let b = &mut self.phys.bodies[id as usize];
            b.group = k.group;
            b.ang_damp = 0.5;
            let (m, n) = (b.mass * sp.density, b.inertia * sp.density);
            self.phys.set_mass(id, m, n);
            self.phys.set_surface(id, sp.fric, 0.05);
            k.part[i] = id;
            k.mass += m;
            let hook = if i == HEAD { doll.bottom[i] } else { doll.top[i] };
            k.socket[i] = v2(if flip { size(i).x - hook.x } else { hook.x }, hook.y);
        }
        k.height = base.y - self.phys.bodies[k.part[CHEST] as usize].pos.y;
        let weight = k.mass * 9.81 * M;
        for i in 0..COUNT {
            if i == CHEST {
                continue;
            }
            let (a, b) = (k.part[PARENT[i]], k.part[i]);
            let mut j = self.phys.pin_at(a, b, base + mirror(knot[i]));
            let (lo, hi) = BEND[i];
            j.limit = Some(if flip { (lo, hi) } else { (-hi, -lo) });
            // A little friction keeps limp bodies from looking like wet string.
            j.motor = Some((0.0, weight * if matches!(i, BELLY | HIP | HEAD) { 0.35 } else { 0.12 }));
            j.break_force = weight * HOLD[i] * sp.tough.sqrt();
            j.tag = TAG_LIMB;
            k.joint[i] = self.phys.add_joint(j);
        }
        let all = k.part.to_vec();
        self.folks[f] = k;
        all
    }

    /// Which folk part is this, if it still counts as one?
    pub fn limb(&self, id: Id) -> Option<(usize, usize)> {
        let o = &self.objs[id as usize];
        if o.kind != Kind::Part || o.folk == NONE {
            return None;
        }
        let (f, p) = (o.folk as usize, o.part as usize);
        (self.folks[f].part[p] == id).then_some((f, p))
    }

    /// A body belonging to a folk was removed.
    pub(super) fn folk_lost(&mut self, f: u32, id: Id) {
        let k = &mut self.folks[f as usize];
        if let Some(p) = k.part.iter().position(|&x| x == id) {
            k.part[p] = NONE;
            k.joint[p] = NONE;
            k.hp[p] = 0.0;
            for i in 0..COUNT {
                if PARENT[i] == p && i != CHEST {
                    k.joint[i] = NONE;
                }
            }
        }
        if k.part.iter().all(|&p| p == NONE) {
            k.here = false;
            // Crumbs that are still lying around belong to nobody now.
            for o in &mut self.objs {
                if o.folk == f {
                    o.folk = NONE;
                }
            }
        } else {
            self.regroup(f);
        }
    }

    /// Work out what is still attached. Loose bits get their own collision group and go limp.
    pub(super) fn regroup(&mut self, f: u32) {
        // A joint can go without its limb being told, say when the crumb of shoulder it hung on
        // turns to dust. Its number will be handed out again, so forget it right away.
        for j in &mut self.folks[f as usize].joint {
            if *j != NONE && !self.phys.joints[*j as usize].alive {
                *j = NONE;
            }
        }
        let k = &self.folks[f as usize];
        let (group, part) = (k.group, k.part);
        let mut whole = 0;
        let mut mass = 0.0;
        let mut seen: Vec<Id> = Vec::new();
        for start in std::iter::once(CHEST).chain(0..COUNT) {
            let id = part[start];
            if id == NONE || seen.contains(&id) {
                continue;
            }
            let g = if start == CHEST { group } else { self.fresh() };
            let mut todo = vec![id];
            seen.push(id);
            while let Some(b) = todo.pop() {
                self.phys.bodies[b as usize].group = g;
                if start == CHEST {
                    mass += self.phys.bodies[b as usize].mass;
                    if let Some((_, p)) = self.limb(b) {
                        whole |= 1 << p;
                    }
                } else {
                    self.phys.bodies[b as usize].drive = Drive::default();
                }
                for &j in &self.phys.bodies[b as usize].joints {
                    let j = &self.phys.joints[j as usize];
                    let o = j.other(b);
                    if j.tag == TAG_LIMB && !seen.contains(&o) {
                        seen.push(o);
                        todo.push(o);
                    }
                }
            }
        }
        let k = &mut self.folks[f as usize];
        k.whole = whole;
        k.mass = mass.max(1.0);
    }

    /// A limb joint gave way.
    pub(super) fn limb_off(&mut self, j: &Joint) {
        let id = j.b;
        let f = self.objs[id as usize].folk;
        if f == NONE || !self.objs[id as usize].real() {
            return;
        }
        let k = &mut self.folks[f as usize];
        let Some(p) = (0..COUNT).find(|&i| k.part[i] == id && k.joint[i] != NONE) else {
            return self.regroup(f);
        };
        k.joint[p] = NONE;
        let sp = k.species();
        let up = PARENT[p];
        if sp.living {
            let big = if matches!(p, HEAD | BELLY | HIP) { 0.22 } else { 0.1 };
            k.leak[up] += big;
            k.wound[up] = j.la;
            k.pain = (k.pain + 0.35).min(1.2);
            k.fear = 1.0;
        }
        let at = self.phys.to_world(id, j.lb);
        let o = &mut self.objs[id as usize];
        o.drip = 4.0;
        self.regroup(f);
        let vel = self.phys.bodies[id as usize].vel;
        self.gush(at, vel * 0.5, 90.0, 22, sp.juice, sp.living);
        self.noise(Sfx::Snap, at, 0.8, sp.voice);
        self.noise(Sfx::Splat, at, 0.6, 1.0);
        if p != HEAD {
            self.cry(f as usize, Sfx::Yell, 0.9);
        }
        self.touch_up(id);
    }

    /// Spray juice (or straw, for the dummy).
    pub fn gush(&mut self, at: V2, dir: V2, speed: f32, n: usize, c: u32, wet: bool) {
        if !self.rules.juice {
            return self.spray(BitK::Star, at, dir * 0.5, speed * 0.6, n / 3, lit(0xffe9a0, 120), 0.6);
        }
        if wet {
            self.spray(BitK::Drop(Brew::Juice), at, dir, speed, n, c, 2.2);
        } else {
            self.spray(BitK::Dust, at, dir, speed * 0.7, n / 2, c, 1.4);
        }
    }

    pub(super) fn cry(&mut self, f: usize, s: Sfx, vol: f32) {
        let k = &mut self.folks[f];
        let head = k.part[HEAD];
        if !k.lit || !k.has(HEAD) || k.hush > 0.0 || head == NONE || k.wick < 0.2 || k.nap > 0.2 {
            return;
        }
        k.hush = if s == Sfx::Yell { 1.1 } else { 0.45 };
        let pitch = k.species().voice;
        let p = self.phys.bodies[head as usize].pos;
        let wob = self.rng.range(0.94, 1.07);
        self.noise(s, p, vol, pitch * wob);
    }

    /// Injure a part. `dmg` of 1 ruins an ordinary limb.
    pub fn hurt(&mut self, id: Id, dmg: f32, at: V2, sharp: bool) {
        let Some((f, p)) = self.limb(id) else { return };
        if dmg <= 0.0 || self.rules.unbreakable {
            return;
        }
        let k = &mut self.folks[f];
        let sp = k.species();
        let mut dmg = dmg / sp.tough.powf(if sharp { 0.6 } else { 1.0 });
        if k.steel > 0.0 {
            dmg *= 0.08;
        }
        let before = k.hp[p];
        k.hp[p] = (before - dmg).max(0.0);
        if !sp.living {
            if matches!(p, CHEST | HEAD | THIGH_L | THIGH_R | HIP) && dmg > 0.1 {
                k.stun = 1e9;
            }
            return;
        }
        let near = k.has(p);
        let feel = match p {
            HEAD => 0.8,
            CHEST | BELLY | HIP => 0.6,
            _ => 0.4,
        };
        if near {
            k.pain = (k.pain + dmg * feel).min(1.3);
            k.fear = (k.fear + dmg * 0.9).min(1.0);
            k.sting = k.sting.max(0.35 + dmg.min(1.0) * 0.5);
        }
        if sharp {
            k.leak[p] = (k.leak[p] + dmg * 0.1).min(0.35);
            k.wound[p] = self.phys.to_local(id, at);
        } else if dmg > 0.35 {
            k.leak[p] = (k.leak[p] + dmg * 0.035).min(0.3);
            k.wound[p] = self.phys.to_local(id, at);
        }
        if near && p == HEAD {
            k.wick -= dmg * if sharp { 0.9 } else { 0.5 };
            if dmg > 0.12 {
                k.stun = k.stun.max((dmg * 5.0).min(7.0));
            }
        }
        if p == CHEST && dmg > 0.3 {
            k.seed = (k.seed - (dmg - 0.3) * 0.45).max(0.0);
        }
        if near && dmg > 0.05 && k.lit {
            let loud = 0.35 + dmg.min(1.0) * 0.6;
            self.cry(f, if dmg > 0.6 { Sfx::Yell } else { Sfx::Ouch }, loud);
        }
    }

    /// Look at what pixel damage did to a folk's insides.
    pub(super) fn folk_checkup(&mut self, f: u32) {
        let k = &self.folks[f as usize];
        if !k.here {
            return;
        }
        let part = k.part;
        for (p, &id) in part.iter().enumerate() {
            if id == NONE {
                continue;
            }
            let o = &self.objs[id as usize];
            let left = o.count as f32 / o.full.max(1) as f32;
            let k = &mut self.folks[f as usize];
            // A limb with a third of its flesh gone barely works.
            k.hp[p] = k.hp[p].min(clamp01((left - 0.3) / 0.45));
            if p == CHEST {
                k.seed = k.seed.min(clamp01((left - 0.35) / 0.3));
            }
            if p == HEAD && left < 0.42 {
                self.snuff(f as usize);
            }
        }
    }

    /// Put the light out.
    pub fn snuff(&mut self, f: usize) {
        let k = &mut self.folks[f];
        if !k.lit {
            return;
        }
        k.lit = false;
        k.wick = 0.0;
        k.order = Order::Idle;
        let (head, voice) = (k.part[HEAD], k.species().voice);
        if head != NONE {
            let p = self.phys.bodies[head as usize].pos;
            self.smoke(p - v2(0.0, 10.0), 7, 2.0, 2.4, 0x6d6678);
            self.noise(Sfx::Sigh, p, 0.6, voice);
        }
    }

    /// Try to light a snuffed wick again.
    pub fn relight(&mut self, f: usize) -> bool {
        let k = &mut self.folks[f];
        let head = k.part[HEAD];
        if !k.here || k.lit || !k.species().living || !k.has(HEAD) || head == NONE {
            return false;
        }
        let wet = self.objs[head as usize].wet > 0.6;
        if k.sap < 0.18 || k.seed < 0.12 || k.hp[HEAD] < 0.1 || wet {
            return false;
        }
        k.lit = true;
        k.wick = 0.45;
        k.stun = 1.2;
        k.pain *= 0.5;
        k.fear = 0.3;
        let p = self.phys.bodies[head as usize].pos;
        self.phys.wake(head);
        self.noise(Sfx::Ignite, p, 0.7, 1.2);
        self.flash(p, 90.0, [0.9, 0.6, 0.25], 0.5);
        self.spray(BitK::Spark, p, v2(0.0, -40.0), 60.0, 12, lit(0xffd75e, 255), 0.7);
        true
    }

    // ---- every tick ---------------------------------------------------------------------

    pub(super) fn run_folk(&mut self) {
        if self.folks.is_empty() {
            return;
        }
        for k in &mut self.folks {
            k.held = [NONE; 2];
        }
        for i in 0..self.links.len() {
            let l = &self.links[i];
            if l.tie == Tie::Grip {
                let item = l.b;
                if let Some((f, p)) = self.limb(l.a) {
                    self.folks[f].held[(p != FORE_R) as usize] = item;
                }
            }
        }
        let mut seen = vec![false; self.folks.len()];
        for (f, k) in self.folks.iter_mut().enumerate() {
            let c = k.part[CHEST];
            if k.here && c != NONE && self.phys.bodies[c as usize].awake {
                k.touch = 0;
                k.prop = 0;
                seen[f] = true;
            }
        }
        for c in &self.phys.contacts {
            if c.p[..c.count].iter().all(|p| p.pn <= 0.0) {
                continue;
            }
            for (me, n) in [(c.ba, c.n), (c.bb, -c.n)] {
                let o = &self.objs[me as usize];
                if o.folk == NONE {
                    continue;
                }
                let k = &mut self.folks[o.folk as usize];
                if k.part[o.part as usize] == me && seen[o.folk as usize] {
                    k.touch |= 1 << o.part;
                    if n.y > 0.4 {
                        k.prop |= 1 << o.part;
                    }
                }
            }
        }
        for f in 0..self.folks.len() {
            if self.folks[f].here {
                self.vitals(f);
                self.muscles(f);
            }
        }
    }

    fn vitals(&mut self, f: usize) {
        let k = &mut self.folks[f];
        let sp = k.species();
        k.stun = (k.stun - DT).max(0.0);
        k.jolt = (k.jolt - DT).max(0.0);
        k.sting = (k.sting - DT).max(0.0);
        k.hush = (k.hush - DT).max(0.0);
        k.swing = (k.swing - DT).max(0.0);
        k.zest = (k.zest - DT * 0.07).max(0.0);
        k.nap = (k.nap - DT * 0.03).max(0.0);
        k.fear = (k.fear - DT * 0.16).max(0.0);
        k.pain = (k.pain - DT * (0.035 + k.zest * 0.5)).max(0.0);
        let head = k.part[HEAD];
        let parts = k.part;

        // Frozen folk are statues: every joint locks where it is.
        let mut cold = 0.0;
        let mut n = 0.0;
        for &id in &parts {
            if id != NONE {
                cold += self.objs[id as usize].frost;
                n += 1.0;
            }
        }
        let stiff = n > 0.0 && cold / n > if k.stiff { 0.4 } else { 0.62 };
        if stiff != k.stiff {
            k.stiff = stiff;
            for j in k.joint {
                if j != NONE {
                    let a = self.phys.ang_of(self.phys.joints[j as usize].b) - self.phys.ang_of(self.phys.joints[j as usize].a);
                    let j = &mut self.phys.joints[j as usize];
                    j.lock = stiff;
                    j.ref_ang = if stiff { a } else { 0.0 };
                }
            }
        }
        if !sp.living {
            return;
        }

        // Juice.
        let mut out = 0.0;
        for i in 0..COUNT {
            let k = &mut self.folks[f];
            let l = k.leak[i];
            if l <= 0.0 {
                continue;
            }
            k.leak[i] = (l * (1.0 - 0.045 * DT) - 0.0022 * DT).max(0.0);
            if !k.has(i) || parts[i] == NONE {
                continue;
            }
            out += l;
            if k.sap > 0.01 && self.rng.chance((l * 9.0 * (0.25 + k.sap)).min(0.9)) {
                let b = &self.phys.bodies[parts[i] as usize];
                let p = b.xf().at(k.wound[i]);
                let away = (p - b.pos).norm() * (24.0 + l * 260.0) * (0.3 + k.sap);
                let v = b.vel * 0.7 + away + self.rng.in_disc() * 18.0;
                if self.rules.juice {
                    let c = if self.rng.chance(0.3) { mix(sp.juice, 0xffffff, 0.25) } else { sp.juice };
                    let size = if l > 0.05 && self.rng.chance(0.5) { 2.0 } else { 1.0 };
                    self.bit(BitK::Drop(Brew::Juice), p, v, c, size, 3.0);
                }
                if l > 0.02 && self.rng.chance(0.04) {
                    self.noise(Sfx::Drip, p, 0.25, 1.0);
                }
            }
        }
        let k = &mut self.folks[f];
        k.sap = (k.sap - out * sp.leak / sp.volume.max(0.3) * DT).max(0.0);

        // Potions.
        k.steel = (k.steel - DT).max(0.0);
        if k.graft > 0.0 {
            k.graft -= DT * 0.12;
            for i in 0..COUNT {
                k.hp[i] = (k.hp[i] + DT * 0.22).min(1.0);
                k.leak[i] = (k.leak[i] - DT * 0.05).max(0.0);
            }
            k.seed = (k.seed + DT * 0.15).min(1.0);
            k.sap = (k.sap + DT * 0.03).min(1.0);
            self.regrow(f);
        }
        let k = &mut self.folks[f];
        if k.acid > 0.0 {
            k.acid -= DT * 0.1;
            k.pain = (k.pain + DT * 0.5).min(1.2);
            if self.tick % 5 == f as u64 % 5 {
                let i = self.rng.below(COUNT);
                let id = parts[i];
                if id != NONE {
                    let s = &self.objs[id as usize].spr;
                    let p = v2(self.rng.f() * s.w as f32, self.rng.f() * s.h as f32);
                    if self.carve(id, p, 1.7, v2(0.0, 10.0)) > 0 {
                        let w = self.from_px(id, p);
                        self.spray(BitK::Bubble, w, v2(0.0, -20.0), 20.0, 2, lit(0x9aff4a, 90), 0.7);
                        self.hurt(id, 0.06, w, true);
                        self.noise(Sfx::Sizzle, w, 0.2, 1.3);
                    }
                }
            }
        }
        let k = &mut self.folks[f];
        if k.fizz > 0.0 {
            k.fizz += DT * 0.3;
            k.fear = 1.0;
            if self.rng.chance(k.fizz * 0.3) {
                let i = self.rng.below(COUNT);
                if parts[i] != NONE {
                    let p = self.phys.bodies[parts[i] as usize].pos;
                    self.spray(BitK::Bubble, p, v2(0.0, -30.0), 40.0, 2, lit(0xff9ade, 120), 0.6);
                }
            }
            if self.folks[f].fizz > 1.0 {
                self.folks[f].fizz = 0.0;
                self.pop_folk(f);
                return;
            }
        }

        // The wick.
        let k = &mut self.folks[f];
        if k.lit {
            let fed = k.has(HEAD) && head != NONE;
            let supply = if fed { (k.sap * 2.4).min(1.0) * (k.seed * 3.0).min(1.0) } else { 0.0 };
            let soaked = head != NONE && self.objs[head as usize].wet > 0.62;
            let mut goal = supply * (1.0 - 0.5 * k.pain.min(1.0)) + k.zest * 0.4;
            if k.nap > 0.1 {
                goal = goal.min(0.14);
            }
            if supply > 0.3 && !soaked {
                goal = goal.max(0.14);
            }
            if soaked {
                goal = 0.0;
            }
            let rate = if goal < k.wick {
                if soaked || supply <= 0.0 { 0.42 } else { 0.22 }
            } else {
                0.12 + k.zest * 0.6
            };
            k.wick = approach(k.wick.min(1.0), goal.min(1.0), rate * DT);
            if soaked && head != NONE && self.rng.chance(0.2) {
                let p = self.phys.bodies[head as usize].pos;
                self.bit(BitK::Steam, p - v2(0.0, 8.0), v2(0.0, -24.0), 0xcfd8e2, 2.0, 0.8);
            }
            if self.folks[f].wick <= 0.0 {
                self.snuff(f);
            }
        }

        // Slow natural healing, and the odd remark.
        let k = &mut self.folks[f];
        if k.lit && k.sap > 0.4 {
            for h in &mut k.hp {
                if *h > 0.05 {
                    *h = (*h + DT * 0.006).min(1.0);
                }
            }
            k.sap = (k.sap + DT * 0.002).min(1.0);
        }
        if k.lit && k.stun <= 0.0 && k.nap > 0.1 && head != NONE && self.rng.chance(0.02) {
            let p = self.phys.bodies[head as usize].pos - v2(0.0, 12.0);
            self.bit(BitK::Zed, p, v2(8.0, -16.0), 0xe8e0ff, 1.0, 2.2);
        }
        let k = &mut self.folks[f];
        k.blink -= DT;
        if k.blink < -0.12 {
            k.blink = self.rng.range(1.4, 6.0);
        }
        let burning = parts.iter().any(|&p| p != NONE && self.objs[p as usize].fire > 0.1);
        if burning {
            k.fear = 1.0;
            k.pain = (k.pain + DT * 0.12).min(1.2);
        }
        let idle = k.aware() && k.pain < 0.05 && k.fear < 0.05 && k.touch != 0;
        if burning && self.rng.chance(0.012) {
            self.cry(f, Sfx::Yell, 0.8);
        } else if idle && self.rng.chance(0.0007) {
            self.cry(f, Sfx::Hum, 0.3);
        }
        self.set_mood(f, burning);
    }

    fn set_mood(&mut self, f: usize, burning: bool) {
        let k = &self.folks[f];
        let head = k.part[HEAD];
        let fall = if head != NONE { self.phys.bodies[head as usize].vel.len() } else { 0.0 };
        let mood = if !k.lit {
            Mood::Dead
        } else if k.nap > 0.1 || k.stun > 0.0 || k.wick < 0.22 {
            Mood::Asleep
        } else if burning || k.jolt > 0.0 || (k.air > 0.2 && fall > 260.0) {
            Mood::Scared
        } else if k.sting > 0.0 {
            Mood::Hurt
        } else if k.blink < 0.0 {
            Mood::Blink
        } else if k.fear > 0.35 {
            Mood::Scared
        } else if k.pain > 0.3 {
            Mood::Hurt
        } else if k.pain > 0.06 || k.sap < 0.7 {
            Mood::Calm
        } else {
            Mood::Happy
        };
        let look = if head != NONE {
            let d = self.cursor.x - self.phys.bodies[head as usize].pos.x;
            if d.abs() < 420.0 { (d / 60.0).clamp(-1.0, 1.0) } else { 0.0 }
        } else {
            0.0
        };
        let k = &mut self.folks[f];
        k.mood = mood;
        k.look = approach(k.look, look, DT * 6.0);
    }

    /// Grow back missing pixels next to healthy ones.
    fn regrow(&mut self, f: usize) {
        let k = &self.folks[f];
        let (s, flip, parts) = (k.species, k.flip, k.part);
        let (_, right, left) = doll(s);
        for (i, &id) in parts.iter().enumerate() {
            if id == NONE || !self.folks[f].has(i) {
                continue;
            }
            let whole = if flip { &left[i] } else { &right[i] };
            let o = &self.objs[id as usize];
            if (o.spr.w, o.spr.h) != (whole.w, whole.h) || **whole == *o.spr {
                continue;
            }
            let (w, h) = (whole.w, whole.h);
            let mut grown = 0;
            for _ in 0..24 {
                let (x, y) = (self.rng.below(w as usize) as i32, self.rng.below(h as usize) as i32);
                let at = (y * w + x) as usize;
                let o = &self.objs[id as usize];
                if whole.mat[at] == 0 || (o.spr.mat[at] == whole.mat[at] && o.spr.col[at] == whole.col[at]) {
                    continue;
                }
                let beside = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|d| o.spr.get(x + d.0, y + d.1) != 0);
                if o.spr.mat[at] != 0 || beside {
                    let missing = o.spr.mat[at] == 0;
                    let s = Arc::make_mut(&mut self.objs[id as usize].spr);
                    s.mat[at] = whole.mat[at];
                    s.col[at] = whole.col[at];
                    grown += missing as i32;
                }
            }
            if grown > 0 {
                self.touch_up(id);
            }
        }
    }

    /// Too much fizz.
    fn pop_folk(&mut self, f: usize) {
        let k = &self.folks[f];
        let (parts, joints, sp) = (k.part, k.joint, k.species());
        let chest = parts[CHEST];
        if chest == NONE {
            return;
        }
        let at = self.phys.bodies[chest as usize].pos;
        for (i, &j) in joints.iter().enumerate() {
            if j != NONE && self.rng.chance(if i == HEAD { 0.9 } else { 0.6 }) {
                let jt = self.phys.joints[j as usize].clone();
                self.phys.remove_joint(j);
                self.limb_off(&jt);
            }
        }
        for (i, &id) in parts.iter().enumerate() {
            if id != NONE && self.objs[id as usize].real() {
                let away = (self.phys.bodies[id as usize].pos - at + self.rng.in_disc() * 8.0).norm();
                let p = self.phys.bodies[id as usize].pos;
                let m = self.phys.bodies[id as usize].mass;
                let v = self.rng.range(180.0, 420.0);
                self.phys.impulse(id, away * m * v - v2(0.0, m * 90.0), p + self.rng.in_disc() * 3.0);
                if matches!(i, CHEST | BELLY) {
                    let mid = v2(self.objs[id as usize].spr.w as f32, self.objs[id as usize].spr.h as f32) * 0.5;
                    self.carve(id, mid, 4.5, V2::ZERO);
                    self.hurt(id, 1.5, p, true);
                }
            }
        }
        self.gush(at, v2(0.0, -60.0), 330.0, 140, sp.juice, true);
        self.spray(BitK::Star, at, V2::ZERO, 220.0, 40, lit(0xff9ade, 160), 0.8);
        self.noise(Sfx::Pop, at, 1.0, 0.8);
        self.noise(Sfx::Splat, at, 1.0, 0.8);
        self.jolt(2.0);
    }

    // ---- muscles ------------------------------------------------------------------------

    fn slack(&mut self, f: usize) {
        for id in self.folks[f].part.into_iter().chain(self.folks[f].held) {
            if id != NONE {
                self.phys.bodies[id as usize].drive.k = 0.0;
            }
        }
        self.set_limp(f, true);
    }

    fn set_limp(&mut self, f: usize, limp: bool) {
        let k = &mut self.folks[f];
        if k.limp == limp {
            return;
        }
        k.limp = limp;
        let fric = k.species().fric * if limp { 0.25 } else { 1.0 };
        for p in [HEAD, FORE_L, FORE_R, SHIN_L, SHIN_R, FOOT_L, FOOT_R] {
            let id = self.folks[f].part[p];
            if id != NONE {
                self.phys.set_surface(id, fric, 0.05);
            }
        }
    }

    /// Pull every limb towards a pose. Angles are "lower end forward" for limbs and "top forward"
    /// for the torso and head.
    fn pose(&mut self, f: usize, p: &[f32; COUNT], power: f32) {
        self.set_limp(f, false);
        let k = &self.folks[f];
        let side = if k.flip { -1.0 } else { 1.0 };
        let weight = k.mass * 9.81 * M;
        let (parts, hp, held) = (k.part, k.hp, k.held);
        for i in 0..COUNT {
            let id = parts[i];
            if id == NONE || !self.folks[f].has(i) {
                continue;
            }
            let (stiff, most) = match i {
                HEAD => (14.0, 5.0),
                CHEST | BELLY | HIP => (60.0, 20.0),
                ARM_L | ARM_R => (9.0, 4.0),
                FORE_L | FORE_R => (7.0, 3.0),
                FOOT_L | FOOT_R => (10.0, 5.0),
                _ => (66.0, 22.0),
            };
            let torso = matches!(i, HEAD | CHEST | BELLY | HIP);
            let s = power * hp[i].max(if torso { 0.3 } else { 0.0 });
            let b = &mut self.phys.bodies[id as usize];
            b.drive = Drive { k: weight * stiff * s, d: weight * stiff * s * 0.06, max: weight * most * s, target: if torso { side * p[i] } else { -side * p[i] } };
        }
        // Arms are far too light to steer a heavy tool by themselves, so the tool gets its own
        // drive, and its weight is handed straight to the chest.
        let chest = parts[CHEST];
        let g = self.phys.gravity.y;
        for (it, (a, r)) in held.into_iter().zip([(ARM_R, FORE_R), (ARM_L, FORE_L)]) {
            if it == NONE || chest == NONE || !self.phys.bodies[it as usize].movable() {
                continue;
            }
            let s = if self.folks[f].has(r) { hp[a].min(hp[r]) * (power * 1.4).min(1.0) } else { 0.0 };
            let aimed = grip_of(&self.objs[it as usize]).is_some_and(|g| g.2);
            let b = &mut self.phys.bodies[it as usize];
            let turn = if aimed { std::f32::consts::FRAC_PI_2 } else { 0.0 } - p[r];
            b.drive = Drive { k: b.inertia * 700.0 * s, d: b.inertia * 45.0 * s, max: b.mass * 314.0 * 90.0 * s, target: side * turn };
            let (m, at) = (b.mass * b.grav, b.pos);
            let up = v2(0.0, m * g * 0.92 * s);
            self.phys.force(it, -up, at);
            let at = self.phys.bodies[chest as usize].pos;
            self.phys.force(chest, up, at);
        }
    }

    /// How hard this gets pulled down. Muscles never count on nothing at all.
    fn heavy(&self, id: Id) -> f32 {
        (self.phys.gravity.y * self.phys.bodies[id as usize].grav).abs().max(40.0)
    }

    /// Whether somebody uses their legs to get along.
    fn wade(&mut self, f: usize, on: bool) {
        for p in THIGH_L..=FOOT_R {
            let id = self.folks[f].part[p];
            if id != NONE {
                self.phys.bodies[id as usize].wading = on;
            }
        }
    }

    fn muscles(&mut self, f: usize) {
        self.wade(f, false);
        let k = &self.folks[f];
        let chest = k.part[CHEST];
        if chest == NONE {
            return self.slack(f);
        }
        let sp = k.species();
        let held = self.grab.as_ref().is_some_and(|g| self.objs[g.body as usize].folk == f as u32);
        let awake = self.phys.bodies[chest as usize].awake;
        let side = if k.flip { -1.0 } else { 1.0 };
        let lean = wrap_ang(self.phys.bodies[chest as usize].ang) * side;
        let able = if sp.living { k.aware() } else { k.stun <= 0.0 && lean.abs() < 0.6 && !k.stiff };

        if k.jolt > 0.0 && !k.stiff {
            // Every muscle fires at once.
            let mut p = [0.0; COUNT];
            for (i, v) in p.iter_mut().enumerate() {
                *v = self.rng.sf() * if i < 4 { 0.35 } else { 1.0 } + if (THIGH_L..).contains(&i) { 0.0 } else { 0.5 };
            }
            self.phys.wake(chest);
            return self.pose(f, &p, 0.6);
        }
        if !able || k.order == Order::Limp {
            return self.slack(f);
        }
        // Lying about is no reason to doze off, as long as there are legs to stand on.
        let fallen = sp.living && lean.abs() > 0.9 && k.order != Order::Sit && k.legs() > 0.15;
        let busy = fallen || k.going != 0.0 || k.swing > 0.0 || k.fear > 0.0 || matches!(k.order, Order::Walk(_)) || self.rules.wander;
        if !awake && !busy {
            return;
        }
        if !awake && (fallen || k.swing > 0.0 || matches!(k.order, Order::Walk(_)) || k.fear > 0.3) {
            self.phys.wake(chest);
        }

        // Bookkeeping: how long since we last stood on something?
        let k = &mut self.folks[f];
        k.air = if k.touch != 0 { 0.0 } else { k.air + DT };
        k.lost = if k.prop & FEET & k.whole != 0 { 0.0 } else { k.lost + DT };
        let vigor = clamp01(k.wick * 1.25 + 0.05).max(if sp.living { 0.0 } else { 0.9 }) * (1.0 - k.pain.min(1.0) * 0.35) + k.zest * 0.3;
        let legs = k.legs();
        let hold = self.grips(f);
        let g = self.heavy(chest);
        let k = &mut self.folks[f];
        // Whatever they carry counts towards what the legs have to lift.
        let mass = k.mass + hold.iter().flatten().map(|h| h.1).sum::<f32>().min(k.mass * 1.5);
        let weight = mass * g;
        let (height, touch) = (k.height, k.touch);
        let t = self.time + f as f32 * 1.7;
        let b = &self.phys.bodies[chest as usize];
        let (cp, cv) = (b.pos, b.vel);

        // What the arms do on top of whatever else is going on.
        let arms = |p: &mut [f32; COUNT], swing: f32| {
            for (h, (a, r)) in [(ARM_R, FORE_R), (ARM_L, FORE_L)].into_iter().enumerate() {
                match hold[h].map(|h| h.0) {
                    Some(true) => {
                        p[a] = 1.25;
                        p[r] = std::f32::consts::FRAC_PI_2;
                    }
                    Some(false) if swing > 0.0 => {
                        // Wind up, then strike.
                        let up = swing > 0.28;
                        p[a] = if up { 2.9 } else { 0.7 };
                        p[r] = if up { 3.4 } else { 0.9 };
                    }
                    Some(false) => {
                        p[a] = 0.35;
                        p[r] = 1.0;
                    }
                    None => {}
                }
            }
        };
        let swing = self.folks[f].swing;

        if held {
            let k = &mut self.folks[f];
            k.down = 0.0;
            k.rise = 0.0;
            k.going = 0.0;
            let mut p = [0.0; COUNT];
            p[ARM_L] = 0.4;
            p[ARM_R] = 0.3;
            p[FORE_L] = 0.7;
            p[FORE_R] = 0.6;
            p[THIGH_L] = 0.25;
            p[THIGH_R] = 0.1;
            p[SHIN_L] = -0.3;
            p[SHIN_R] = -0.2;
            arms(&mut p, swing);
            return self.pose(f, &p, 0.05 * vigor);
        }

        let k = &mut self.folks[f];
        if k.fall > 0.0 {
            // Off balance: flap about and go down.
            k.fall = if lean.abs() > 1.2 { 0.0 } else { k.fall - DT };
            k.down = 0.0;
            k.rise = 0.0;
            k.going = 0.0;
            let mut p = [0.0; COUNT];
            p[ARM_L] = 1.6 + (t * 15.0).sin() * 1.2;
            p[ARM_R] = 1.6 + (t * 15.0 + 2.2).sin() * 1.2;
            p[FORE_L] = p[ARM_L] + 0.3;
            p[FORE_R] = p[ARM_R] + 0.3;
            p[THIGH_L] = 0.5;
            p[THIGH_R] = 0.1;
            p[SHIN_L] = -0.2;
            p[SHIN_R] = -0.5;
            return self.pose(f, &p, 0.035);
        }

        let k = &self.folks[f];
        let grounded = k.lost < 0.12 && legs > 0.15;
        if grounded && lean.abs() < 1.0 && (k.rise <= 0.0 || k.rise >= 1.0) {
            return self.stand(f, vigor * (0.45 + 0.55 * legs), lean, mass, &arms);
        }
        if k.air > 0.22 {
            // Falling: windmill.
            let k = &mut self.folks[f];
            k.down = 0.0;
            k.rise = 0.0;
            let fast = clamp01(cv.len() / 380.0);
            let mut p = [0.0; COUNT];
            p[ARM_L] = 1.7 + (t * 13.0).sin() * 1.1 * fast;
            p[ARM_R] = 1.7 + (t * 13.0 + 2.4).sin() * 1.1 * fast;
            p[FORE_L] = p[ARM_L] + 0.4;
            p[FORE_R] = p[ARM_R] + 0.4;
            p[THIGH_L] = 0.35 + (t * 9.0).sin() * 0.55 * fast;
            p[THIGH_R] = 0.35 - (t * 9.0).sin() * 0.55 * fast;
            p[SHIN_L] = p[THIGH_L] - 0.6;
            p[SHIN_R] = p[THIGH_R] - 0.6;
            arms(&mut p, swing);
            if cv.y > 430.0 {
                k.fear = 1.0;
                self.cry(f, Sfx::Yell, 0.9);
            }
            return self.pose(f, &p, 0.1 * vigor);
        }

        // On the floor. Rest a moment, then get up if the legs still work.
        let k = &mut self.folks[f];
        k.down += DT;
        k.going = 0.0;
        if k.order == Order::Sit || legs <= 0.15 || !sp.living {
            let mut p = [0.0; COUNT];
            p[CHEST] = 0.05;
            p[BELLY] = 0.0;
            p[HIP] = 0.0;
            p[THIGH_L] = 1.5;
            p[THIGH_R] = 1.4;
            p[SHIN_L] = 0.4;
            p[SHIN_R] = 0.3;
            p[ARM_L] = 0.3;
            p[ARM_R] = 0.2;
            p[FORE_L] = 0.8;
            p[FORE_R] = 0.7;
            arms(&mut p, swing);
            let tired = if sp.living { 0.22 } else { 0.0 };
            return self.pose(f, &p, tired * vigor);
        }
        let calm = cv.len() < 60.0;
        if k.rise <= 0.0 {
            if k.down > 0.7 && calm {
                k.rise = 0.001;
            }
            return self.slack(f);
        }
        k.rise += DT * (0.55 + 0.5 * vigor);
        let r = k.rise.min(1.0);
        if k.rise > 1.35 {
            // Didn't work out. Catch breath and try again.
            k.rise = 0.0;
            k.down = -0.6;
            return;
        }
        let e = r * r * (3.0 - 2.0 * r);
        let mut p = [0.0; COUNT];
        p[HEAD] = 0.3 * (1.0 - e);
        p[CHEST] = 0.75 * (1.0 - e);
        p[BELLY] = 0.6 * (1.0 - e);
        p[HIP] = 0.45 * (1.0 - e);
        p[THIGH_L] = 1.75 * (1.0 - e);
        p[THIGH_R] = 1.35 * (1.0 - e);
        p[SHIN_L] = -0.75 * (1.0 - e);
        p[SHIN_R] = -1.0 * (1.0 - e);
        p[ARM_L] = 1.1 * (1.0 - e);
        p[ARM_R] = 0.9 * (1.0 - e);
        p[FORE_L] = p[ARM_L] + 0.3;
        p[FORE_R] = p[ARM_R] + 0.3;
        arms(&mut p, swing);
        self.pose(f, &p, vigor * (0.35 + 0.65 * e));
        if touch != 0 {
            // Push up from the ground below.
            let me = f as u32;
            let hit = self.phys.raycast(cp, cp + v2(0.0, height * 1.25), |o| self.objs[o as usize].folk != me);
            if let Some(h) = hit {
                let gap = h.t * height * 1.25;
                let want = height * (0.3 + 0.68 * e);
                let lift = ((want - gap) * weight * 0.09 + weight * 0.75 + cv.y * mass * 7.0).clamp(0.0, weight * 1.8) * vigor;
                self.phys.force(chest, v2(-cv.x * mass * 2.0, -lift), cp);
            }
        }
    }

    /// Stay upright, step when off balance, and walk when told to.
    fn stand(&mut self, f: usize, vigor: f32, lean: f32, mass: f32, arms: &dyn Fn(&mut [f32; COUNT], f32)) {
        let k = &self.folks[f];
        let chest = k.part[CHEST];
        let weight = mass * self.heavy(chest);
        let side = if k.flip { -1.0 } else { 1.0 };
        let b = &self.phys.bodies[chest as usize];
        let (cp, cv) = (b.pos, b.vel);
        let (mut fx, mut low, mut n) = (0.0, f32::MIN, 0.0);
        for (ft, sh) in [(FOOT_L, SHIN_L), (FOOT_R, SHIN_R)] {
            let i = if k.has(ft) { ft } else { sh };
            if k.has(i) && k.part[i] != NONE {
                let bb = self.phys.body_aabb(k.part[i]);
                fx += self.phys.bodies[k.part[i] as usize].pos.x;
                low = low.max(bb.hi.y);
                n += 1.0;
            }
        }
        if n == 0.0 {
            return self.slack(f);
        }
        let off = cp.x - fx / n;
        let burning = k.fear >= 0.99 && k.part.iter().any(|&p| p != NONE && self.objs[p as usize].fire > 0.15);
        let cower = k.fear > 0.55 && !burning && k.order == Order::Idle;

        // Decide where to go.
        let mut want: f32 = match k.order {
            Order::Walk(d) => d as f32,
            _ => 0.0,
        };
        if burning {
            want = if ((self.time * 0.9 + f as f32).sin()) > 0.0 { 1.9 } else { -1.9 };
        } else if want == 0.0 && self.rules.wander && !cower && k.pain < 0.3 {
            let slot = hash2((self.time / 3.7) as i32 + f as i32 * 31, k.species as i32, 5);
            want = if slot > 0.86 { 0.7 } else if slot < 0.14 { -0.7 } else { 0.0 };
        }
        let trip = off + cv.x * 0.22;
        if (off + (cv.x - k.going * 58.0) * 0.22).abs() > 27.0 {
            // Too far gone to catch with a step.
            self.folks[f].fall = 0.6;
            return;
        }
        if want == 0.0 && trip.abs() > if k.going != 0.0 { 3.0 } else { 7.5 } {
            want = trip.signum() * (0.5 + trip.abs() * 0.04).min(1.7);
        }
        want *= 1.0 + k.zest * 0.8;

        // Turn to face the way we are walking.
        if want.abs() > 0.6 && want.signum() != side && lean.abs() < 0.3 && (matches!(k.order, Order::Walk(_)) || burning || self.rules.wander) && trip.abs() < 9.0 && self.turn(f) {
            return;
        }

        let k = &mut self.folks[f];
        k.down = 0.0;
        k.rise = 0.0;
        k.going = approach(k.going, want, DT * 5.0);
        if k.going.abs() < 0.02 {
            k.going = 0.0;
        }
        let go = k.going * side;
        let gait = go.abs().min(1.0);
        self.wade(f, gait > 0.0);
        let k = &mut self.folks[f];
        k.stride += (cv.x * side * 0.105 + go * 2.4) * DT;
        let (s, c) = k.stride.sin_cos();
        let deep = if cower { 0.55 } else { 0.0 };
        let mut p = [0.0; COUNT];
        let bend = go.clamp(-1.5, 1.5) * 0.07;
        p[HEAD] = bend * 0.5 + deep * 0.5;
        p[CHEST] = bend + deep * 0.8;
        p[BELLY] = bend + deep * 0.5;
        p[HIP] = bend * 0.5 + deep * 0.2;
        let sweep = 0.52 * gait * go.signum();
        let knee = 0.95 * gait;
        for (th, sh, ft, s, c) in [(THIGH_L, SHIN_L, FOOT_L, s, c), (THIGH_R, SHIN_R, FOOT_R, -s, -c)] {
            let fwd = s * sweep;
            // The leg travelling forward folds so its foot clears the ground.
            let fold = (c * go.signum()).max(0.0) * knee;
            p[th] = fwd + fold * 0.45 + deep * 1.5 + 0.02;
            p[sh] = p[th] - fold - deep * 2.7 - 0.02;
            p[ft] = (p[sh] * 0.25).clamp(-0.3, 0.3);
        }
        p[ARM_L] = 0.08 - s * 0.5 * gait;
        p[ARM_R] = 0.05 + s * 0.5 * gait;
        p[FORE_L] = p[ARM_L] + 0.16 + gait * 0.3;
        p[FORE_R] = p[ARM_R] + 0.16 + gait * 0.3;
        if burning {
            p[ARM_L] = 2.6 + (self.time * 17.0).sin() * 0.4;
            p[ARM_R] = 2.6 - (self.time * 17.0).sin() * 0.4;
            p[FORE_L] = p[ARM_L] + 0.3;
            p[FORE_R] = p[ARM_R] + 0.3;
        } else if cower {
            p[ARM_L] = 1.9;
            p[ARM_R] = 1.8;
            p[FORE_L] = 3.3;
            p[FORE_R] = 3.2;
        }
        let swing = k.swing;
        let height = k.height * (1.0 - deep * 0.42);
        arms(&mut p, swing);
        self.pose(f, &p, vigor);

        // Help from above: most of the weight, a push towards balance, and a push along.
        let sag = cp.y - (low - height);
        let lift = (weight * 0.5 + sag * weight * 0.07 + cv.y * mass * 6.0).clamp(0.0, weight * 1.05);
        let steer = (go * side * 58.0 - cv.x) * mass * 7.0;
        let hold = if k_idle(want) { -off * weight * 0.055 - cv.x * mass * 3.0 } else { steer };
        let push = hold.clamp(-weight * 0.42, weight * 0.42);
        self.phys.force(chest, v2(push, -lift) * vigor.min(1.0), cp);
    }

    /// Face the other way. Only works while nothing foreign is stuck to the body.
    pub fn turn(&mut self, f: usize) -> bool {
        let k = &self.folks[f];
        let ids: Vec<Id> = (0..COUNT).filter(|&i| k.has(i)).map(|i| k.part[i]).filter(|&p| p != NONE).collect();
        let mut all = ids.clone();
        for l in &self.links {
            if ids.contains(&l.a) != ids.contains(&l.b) {
                if l.tie != Tie::Grip && l.tie != Tie::Stab {
                    return false;
                }
                let other = if ids.contains(&l.a) { l.b } else { l.a };
                if self.limb(other).is_some() {
                    return false;
                }
                all.push(other);
            }
        }
        let chest = k.part[CHEST];
        if chest == NONE {
            return false;
        }
        self.mirror(&all, self.phys.bodies[chest as usize].pos.x);
        true
    }

    /// For the near and far hand: is what it holds aimed, and how heavy is it?
    fn grips(&self, f: usize) -> [Option<(bool, f32)>; 2] {
        self.folks[f].held.map(|id| (id != NONE).then(|| (grip_of(&self.objs[id as usize]).is_some_and(|g| g.2), self.phys.bodies[id as usize].mass)))
    }
}

fn k_idle(want: f32) -> bool {
    want == 0.0
}

/// Grip point of whatever this object is.
pub fn grip_of(o: &Obj) -> Option<(f32, f32, bool)> {
    match o.kind {
        Kind::Item(i) => catalog::grip_of(i),
        _ => None,
    }
}

impl Folk {
    pub(super) fn blank() -> Folk {
        Folk {
            species: 0,
            here: false,
            part: [NONE; COUNT],
            joint: [NONE; COUNT],
            socket: [V2::ZERO; COUNT],
            whole: 0,
            group: 0,
            flip: false,
            mass: 0.0,
            height: 50.0,
            wick: 0.0,
            lit: false,
            sap: 1.0,
            seed: 1.0,
            pain: 0.0,
            fear: 0.0,
            stun: 0.0,
            jolt: 0.0,
            hp: [1.0; COUNT],
            leak: [0.0; COUNT],
            wound: [V2::ZERO; COUNT],
            zest: 0.0,
            nap: 0.0,
            acid: 0.0,
            fizz: 0.0,
            graft: 0.0,
            steel: 0.0,
            order: Order::Idle,
            touch: 0,
            prop: 0,
            stiff: false,
            limp: false,
            air: 0.0,
            lost: 0.0,
            down: 0.0,
            rise: 0.0,
            fall: 0.0,
            stride: 0.0,
            going: 0.0,
            swing: 0.0,
            held: [NONE; 2],
            mood: Mood::Happy,
            blink: 2.0,
            look: 0.0,
            hush: 0.0,
            sting: 0.0,
        }
    }
}
