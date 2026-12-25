//! One compact binary format for saving worlds, copying things and undoing deletions.
//!
//! Untouched pictures are stored by name. Damaged ones keep their exact pixels, run-length coded.
//! What was added to the game later is kept in blocks behind the rest. Each block says how long it
//! is, so whoever doesn't know one can step over it, and files without any are still fine.

use super::events::{Later, Mind};
use super::folk::{Folk, Order};
use super::liquid::{find_liquid, liquids};
use super::plant::{Plant, Slot};
use super::*;
use crate::art::folk::part::COUNT;
use crate::phys::fluid::{Bead, GONE, MOST};
use std::collections::HashMap;

const MAGIC: &[u8; 4] = b"SQSH";
/// Version 1 had no number for the map in its header, and no blocks.
const VERSION: u16 = 2;

/// Kinds of blocks.
const STATES: u8 = 1;
const LIQUIDS: u8 = 2;
const PLANTS: u8 = 3;
/// What rules still have to do after a wait.
const LATER: u8 = 4;
/// Kinds of extra state an object can have.
const FLAGS: u8 = 1;
const TACKY: u8 = 2;
/// Key of the liquid something was filled with.
const FILLED: u8 = 3;
const DEAD: u8 = 4;
const PAST: u8 = 5;
/// On the chest of somebody with steel for skin.
const STEEL: u8 = 6;
const SPENT: u8 = 7;
/// What something with rules remembers.
const MIND: u8 = 8;

#[derive(Default)]
struct Pen(Vec<u8>);

impl Pen {
    fn u8(&mut self, x: u8) {
        self.0.push(x);
    }
    fn flag(&mut self, x: bool) {
        self.0.push(x as u8);
    }
    fn u16(&mut self, x: u16) {
        self.0.extend(x.to_le_bytes());
    }
    fn u32(&mut self, x: u32) {
        self.0.extend(x.to_le_bytes());
    }
    fn f(&mut self, x: f32) {
        self.0.extend(x.to_le_bytes());
    }
    fn v(&mut self, p: V2) {
        self.f(p.x);
        self.f(p.y);
    }
    fn s(&mut self, s: &str) {
        self.u8(s.len() as u8);
        self.0.extend(s.as_bytes());
    }
}

struct Eye<'a> {
    d: &'a [u8],
    at: usize,
}

impl Eye<'_> {
    fn take<const N: usize>(&mut self) -> Option<[u8; N]> {
        let r = self.d.get(self.at..self.at + N)?.try_into().ok()?;
        self.at += N;
        Some(r)
    }
    fn u8(&mut self) -> Option<u8> {
        self.take::<1>().map(|x| x[0])
    }
    fn flag(&mut self) -> Option<bool> {
        self.u8().map(|x| x != 0)
    }
    fn u16(&mut self) -> Option<u16> {
        self.take().map(u16::from_le_bytes)
    }
    fn u32(&mut self) -> Option<u32> {
        self.take().map(u32::from_le_bytes)
    }
    /// Rejects anything that isn't a sane number, so a damaged file can't poison the physics.
    fn f(&mut self) -> Option<f32> {
        let x = f32::from_le_bytes(self.take()?);
        (!x.is_nan()).then_some(x)
    }
    fn v(&mut self) -> Option<V2> {
        let p = v2(self.f()?, self.f()?);
        p.is_finite().then_some(p)
    }
    fn s(&mut self) -> Option<String> {
        let n = self.u8()? as usize;
        String::from_utf8(self.some(n)?.d.to_vec()).ok()
    }
    /// The next `n` bytes by themselves.
    fn some(&mut self, n: usize) -> Option<Eye<'_>> {
        let d = self.d.get(self.at..self.at.checked_add(n)?)?;
        self.at += n;
        Some(Eye { d, at: 0 })
    }
    fn done(&self) -> bool {
        self.at >= self.d.len()
    }
}

/// What a saved world starts with.
struct Head {
    map: usize,
    /// Which one of the places that get made up from a number.
    number: u32,
    cam: V2,
    zoom: f32,
}

fn head(r: &mut Eye) -> Option<Head> {
    if &r.take::<4>()? != MAGIC {
        return None;
    }
    let version = r.u16()?;
    if !(1..=VERSION).contains(&version) {
        return None;
    }
    let key = r.s()?;
    r.u8()?;
    let number = if version > 1 { r.u32()? } else { 0 };
    let map = maps::find(&key)?;
    Some(Head { map, number, cam: r.v()?, zoom: r.f()? })
}

fn write_pixels(w: &mut Pen, s: &Sprite) {
    w.u16(s.w as u16);
    w.u16(s.h as u16);
    let mut i = 0;
    while i < s.col.len() {
        let (c, m) = (s.col[i], s.mat[i]);
        let mut n = 1;
        while i + n < s.col.len() && n < 255 && s.col[i + n] == c && s.mat[i + n] == m {
            n += 1;
        }
        w.u8(n as u8);
        w.u8(m);
        if m != 0 {
            w.u32(c);
        }
        i += n;
    }
}

fn read_pixels(r: &mut Eye) -> Option<Sprite> {
    let (w, h) = (r.u16()? as i32, r.u16()? as i32);
    if w == 0 || h == 0 || w > 512 || h > 512 {
        return None;
    }
    let mut s = Sprite::new(w, h);
    let mut i = 0;
    while i < s.col.len() {
        let n = r.u8()? as usize;
        let m = r.u8()?;
        let c = if m != 0 { r.u32()? } else { 0 };
        if n == 0 || i + n > s.col.len() {
            return None;
        }
        s.col[i..i + n].fill(c);
        s.mat[i..i + n].fill(m);
        i += n;
    }
    Some(s)
}

fn opt2(w: &mut Pen, x: Option<(f32, f32)>) {
    w.flag(x.is_some());
    if let Some((a, b)) = x {
        w.f(a);
        w.f(b);
    }
}

fn read2(r: &mut Eye) -> Option<Option<(f32, f32)>> {
    Some(if r.flag()? { Some((r.f()?, r.f()?)) } else { None })
}

/// Marks a piece of the map as one end of a connection. Maps are always built in the same order, so
/// a piece of ground is known by its number.
const LAND: u32 = 0x4000_0000;

const TIES: [Tie; 9] = [Tie::Rope, Tie::Rod, Tie::Spring, Tie::Weld, Tie::Hinge, Tie::Wire, Tie::Grip, Tie::Stab, Tie::Bond];

impl Game {
    /// Write a selection of objects with everything that connects them.
    pub fn pack(&self, ids: &[Id]) -> Vec<u8> {
        let mut w = self.pack_things(ids);
        self.pack_blocks(&mut w, ids, false);
        w.0
    }

    /// Write everything there is, liquids included.
    pub fn pack_all(&self) -> Vec<u8> {
        let ids: Vec<Id> = self.ids().collect();
        let mut w = self.pack_things(&ids);
        self.pack_blocks(&mut w, &ids, true);
        w.0
    }

    fn pack_blocks(&self, w: &mut Pen, ids: &[Id], wet: bool) {
        let slot: HashMap<Id, u32> = ids.iter().enumerate().map(|(i, &id)| (id, i as u32)).collect();
        let place = |r: Option<Ref>| r.and_then(|r| self.get(r)).and_then(|i| slot.get(&i)).copied().unwrap_or(NONE);
        let mut all: Vec<(u8, Pen)> = Vec::new();

        // Whatever is special about single objects.
        let mut b = Pen::default();
        for (i, &id) in ids.iter().enumerate() {
            let (o, body) = (&self.objs[id as usize], &self.phys.bodies[id as usize]);
            let mut extras: Vec<(u8, Vec<u8>)> = Vec::new();
            let flags = body.ghost as u8 | (o.weightless as u8) << 1 | (body.rooted as u8) << 2;
            if flags != 0 {
                extras.push((FLAGS, vec![flags]));
            }
            if o.tacky > 0.0 {
                extras.push((TACKY, o.tacky.to_le_bytes().to_vec()));
            }
            if matches!(o.act(), Act::Gas) {
                if o.fill == gear2::EMPTY {
                    extras.push((SPENT, Vec::new()));
                }
            } else if let Some(l) = liquids().get(o.fill as usize) {
                extras.push((FILLED, l.key.as_bytes().to_vec()));
            }
            if o.dead > 0.0 {
                extras.push((DEAD, o.dead.to_le_bytes().to_vec()));
            }
            if o.past != 0 {
                extras.push((PAST, o.past.to_le_bytes().to_vec()));
            }
            if let Some(m) = &o.mind {
                let mut x = Pen::default();
                x.u32(m.age);
                x.u32(m.was as u32);
                x.u32((m.was >> 32) as u32);
                for v in m.nums.iter().chain([&m.send, &m.sore]) {
                    x.f(*v);
                }
                extras.push((MIND, x.0));
            }
            if o.folk != NONE && o.part as usize == crate::art::folk::part::CHEST && self.folks[o.folk as usize].steel > 0.0 {
                extras.push((STEEL, self.folks[o.folk as usize].steel.to_le_bytes().to_vec()));
            }
            if !extras.is_empty() {
                b.u32(i as u32);
                b.u8(extras.len() as u8);
                for (tag, data) in extras {
                    b.u8(tag);
                    b.u8(data.len() as u8);
                    b.0.extend(data);
                }
            }
        }
        if !b.0.is_empty() {
            all.push((STATES, b));
        }

        // Beads taken out this very moment are still in the list.
        let beads: Vec<&Bead> = self.fluid.beads.iter().filter(|b| wet && b.k != GONE).collect();
        if !beads.is_empty() {
            let mut kinds: Vec<u16> = beads.iter().map(|b| b.k).collect();
            kinds.sort_unstable();
            kinds.dedup();
            let mut b = Pen::default();
            b.u16(kinds.len() as u16);
            for &k in &kinds {
                b.s(liquids()[k as usize].key);
            }
            b.u32(beads.len() as u32);
            for x in beads {
                b.u16(kinds.binary_search(&x.k).unwrap_or(0) as u16);
                b.v(x.p);
                b.v(x.v);
                b.u32(x.c);
                b.f(x.heat);
                b.f(x.age);
            }
            all.push((LIQUIDS, b));
        }

        let plants: Vec<&Plant> = self.plants.iter().filter(|p| place(p.slots[0].who) != NONE).collect();
        if !plants.is_empty() {
            let mut b = Pen::default();
            b.u32(plants.len() as u32);
            for p in plants {
                b.u8(p.kind);
                b.u32(p.seed);
                b.f(p.g);
                b.f(p.water);
                b.flag(p.odd);
                b.flag(p.flip);
                b.u16(p.slots.len() as u16);
                for s in &p.slots {
                    b.u32(place(s.who));
                    b.u32(place(s.fruit));
                    b.u32(s.count);
                    b.f(s.t);
                    b.u8(s.step);
                    b.u8(s.stunted as u8 | (s.off as u8) << 1 | (s.open as u8) << 2 | (s.left as u8) << 3);
                }
            }
            all.push((PLANTS, b));
        }

        let later: Vec<(u32, &Later)> = self.later.iter().map(|l| (place(l.sc.me), l)).filter(|l| l.0 != NONE).collect();
        if !later.is_empty() {
            let mut b = Pen::default();
            b.u32(later.len() as u32);
            for (who, l) in later {
                b.u32(who);
                b.u16(l.rule);
                b.u16(l.step);
                b.f(l.left);
                b.u32(place(l.sc.by));
            }
            all.push((LATER, b));
        }

        w.u8(all.len() as u8);
        for (kind, b) in all {
            w.u8(kind);
            w.u32(b.0.len() as u32);
            w.0.extend(b.0);
        }
    }

    /// `ids` has a place for every object in the data, [`NONE`] for those that couldn't be made.
    fn read_blocks(&mut self, r: &mut Eye, ids: &[Id], shift: V2) -> Option<()> {
        if r.done() {
            return Some(());
        }
        for _ in 0..r.u8()? {
            let kind = r.u8()?;
            let long = r.u32()? as usize;
            let mut b = r.some(long)?;
            match kind {
                STATES => {
                    while !b.done() {
                        let id = ids.get(b.u32()? as usize).copied().unwrap_or(NONE);
                        for _ in 0..b.u8()? {
                            let tag = b.u8()?;
                            let n = b.u8()? as usize;
                            let mut x = b.some(n)?;
                            if id == NONE {
                                continue;
                            }
                            match tag {
                                FLAGS => {
                                    let f = x.u8()?;
                                    self.phys.bodies[id as usize].ghost = f & 1 != 0;
                                    self.objs[id as usize].weightless = f & 2 != 0;
                                    self.phys.bodies[id as usize].rooted = f & 4 != 0;
                                }
                                TACKY => self.objs[id as usize].tacky = clamp01(x.f()?),
                                FILLED => match find_liquid(std::str::from_utf8(x.d).ok()?) {
                                    Some(k) => self.objs[id as usize].fill = k,
                                    None => self.lost += 1,
                                },
                                DEAD => self.objs[id as usize].dead = x.f()?.clamp(0.0, 60.0),
                                PAST => self.objs[id as usize].past = u128::from_le_bytes(x.take()?),
                                SPENT => self.objs[id as usize].fill = gear2::EMPTY,
                                MIND => {
                                    let mut m = Mind { age: x.u32()?, was: x.u32()? as u64 | (x.u32()? as u64) << 32, ..Default::default() };
                                    for v in m.nums.iter_mut().chain([&mut m.send, &mut m.sore]) {
                                        *v = x.f()?.clamp(-1e6, 1e6);
                                    }
                                    if let Some(old) = &mut self.objs[id as usize].mind {
                                        **old = m;
                                    }
                                }
                                STEEL => {
                                    let (t, f) = (x.f()?.clamp(0.0, 60.0), self.objs[id as usize].folk);
                                    if let Some(k) = self.folks.get_mut(f as usize) {
                                        k.steel = t;
                                    }
                                }
                                _ => {}
                            }
                        }
                    }
                }
                LIQUIDS => {
                    let mut kinds = Vec::new();
                    for _ in 0..b.u16()? {
                        kinds.push(find_liquid(&b.s()?));
                    }
                    self.lost += kinds.iter().filter(|k| k.is_none()).count() as u32;
                    for _ in 0..b.u32()? {
                        let k = *kinds.get(b.u16()? as usize)?;
                        let (p, v, c, heat, age) = (b.v()?, b.v()?, b.u32()?, b.f()?, b.f()?);
                        if let Some(k) = k.filter(|_| self.fluid.beads.len() < MOST) {
                            let mut x = Bead::new(p + shift, v, k, c);
                            (x.heat, x.age) = (heat, age);
                            self.fluid.add(x);
                        }
                    }
                }
                PLANTS => {
                    for _ in 0..b.u32()? {
                        let (kind, seed, g, water, odd, flip) = (b.u8()?, b.u32()?, b.f()?, b.f()?, b.flag()?, b.flag()?);
                        let mut slots = Vec::new();
                        for _ in 0..b.u16()? {
                            let mut who = || {
                                let i = b.u32()?;
                                Some(ids.get(i as usize).copied().filter(|&i| i != NONE).map(|i| self.handle(i)))
                            };
                            let (who, fruit) = (who()?, who()?);
                            let (count, t, step, f) = (b.u32()?, b.f()?, b.u8()?, b.u8()?);
                            slots.push(Slot { who, fruit, count, t, step, stunted: f & 1 != 0, off: f & 2 != 0, open: f & 4 != 0, left: f & 8 != 0 });
                        }
                        if kind as usize >= plant::KINDS.len() {
                            continue;
                        }
                        let mut p = Plant::new(kind, seed);
                        if flip {
                            p.turn();
                        }
                        if slots.len() == p.slots.len() {
                            (p.g, p.water, p.odd, p.slots) = (clamp01(g), clamp01(water), odd, slots);
                            self.plants.push(p);
                        }
                    }
                }
                LATER => {
                    for _ in 0..b.u32()?.min(4096) {
                        let (me, rule, step, left, by) = (b.u32()?, b.u16()?, b.u16()?, b.f()?, b.u32()?);
                        let who = |i: u32| ids.get(i as usize).copied().filter(|&i| i != NONE);
                        if let Some(id) = who(me) {
                            let by = who(by).map(|i| self.handle(i));
                            self.go_on_later(id, rule, step, left.clamp(0.0, 3600.0), by);
                        }
                    }
                }
                _ => {}
            }
        }
        Some(())
    }

    fn pack_things(&self, ids: &[Id]) -> Pen {
        let mut w = Pen::default();
        let slot: HashMap<Id, u32> = ids.iter().enumerate().map(|(i, &id)| (id, i as u32)).collect();
        let land = |id: Id| self.objs[id as usize].kind == Kind::Land;
        let known = |id: Id| id == NONE || slot.contains_key(&id) || land(id);
        let at = |id: Id| match slot.get(&id) {
            _ if id == NONE => NONE,
            Some(&i) => i,
            None if land(id) => LAND | id,
            None => NONE - 1,
        };
        let mut folks: Vec<u32> = Vec::new();
        for &id in ids {
            let f = self.objs[id as usize].folk;
            if f != NONE && !folks.contains(&f) {
                folks.push(f);
            }
        }
        w.u32(ids.len() as u32);
        for &id in ids {
            let (o, b) = (&self.objs[id as usize], &self.phys.bodies[id as usize]);
            match o.kind {
                Kind::Item(i) => {
                    w.u8(1);
                    w.s(items()[i as usize].key);
                }
                Kind::Part => w.u8(2),
                _ => w.u8(3),
            }
            w.u32(folks.iter().position(|&f| f == o.folk).map_or(NONE, |i| i as u32));
            w.u8(o.part);
            w.flag(o.flip);
            let clean = match o.kind {
                Kind::Item(i) => Arc::ptr_eq(&o.spr, if o.flip { picture_flipped(i) } else { picture(i) }),
                Kind::Part if o.folk != NONE => {
                    let d = doll(self.folks[o.folk as usize].species);
                    Arc::ptr_eq(&o.spr, &if o.flip { &d.2 } else { &d.1 }[o.part as usize])
                }
                _ => false,
            };
            w.flag(clean);
            if !clean {
                write_pixels(&mut w, &o.spr);
            }
            w.u32(o.full);
            w.u32(o.z);
            w.u32(o.set);
            // What is only being offered to somebody belongs to nobody yet.
            let lent = self.grab.as_ref().and_then(|g| g.lent).filter(|l| self.get(l.0) == Some(id));
            w.u32(lent.map_or(b.group, |l| l.1));
            w.v(b.pos);
            w.f(b.ang);
            w.v(b.vel);
            w.f(b.w);
            w.flag(b.pinned);
            for x in [b.lin_damp, b.ang_damp, b.grav, o.heft, o.temp, o.wet, o.oil, o.fire, o.frost, o.t, o.dial, o.life, o.crush, o.drip] {
                w.f(x);
            }
            w.u32(o.sap);
            w.flag(o.on);
            w.flag(o.out);
        }
        let mut joints: Vec<u32> = ids.iter().flat_map(|&i| self.phys.bodies[i as usize].joints.iter().copied()).collect();
        joints.sort_unstable();
        joints.dedup();
        joints.retain(|&j| {
            let j = &self.phys.joints[j as usize];
            j.kind != JKind::Mouse && known(j.a) && known(j.b)
        });
        w.u32(joints.len() as u32);
        for &j in &joints {
            let j = &self.phys.joints[j as usize];
            w.u8(match j.kind {
                JKind::Pin => 0,
                JKind::Dist => 1,
                _ => 2,
            });
            w.u32(at(j.a));
            w.u32(at(j.b));
            w.v(j.la);
            w.v(j.lb);
            w.f(j.ref_ang);
            w.flag(j.lock);
            opt2(&mut w, j.limit);
            opt2(&mut w, j.motor);
            w.flag(j.spring.is_some());
            if let Some(s) = j.spring {
                for x in [s.hz, s.zeta, s.target, s.max] {
                    w.f(x);
                }
            }
            w.f(j.len.0);
            w.f(j.len.1);
            w.v(j.axis);
            w.f(j.break_force);
            w.f(j.break_torque);
            w.flag(j.collide);
            w.u32(j.tag);
        }
        let links: Vec<&Link> = self.links.iter().filter(|l| known(l.a) && known(l.b)).collect();
        w.u32(links.len() as u32);
        for l in links {
            w.u8(TIES.iter().position(|&t| t == l.tie).unwrap_or(0) as u8);
            w.u32(at(l.a));
            w.u32(at(l.b));
            w.v(l.la);
            w.v(l.lb);
            w.u32(joints.iter().position(|&j| j == l.joint).map_or(NONE, |i| i as u32));
            w.f(l.depth);
        }
        w.u32(folks.len() as u32);
        for &f in &folks {
            let k = &self.folks[f as usize];
            w.s(k.species().key);
            for p in 0..COUNT {
                w.u32(at(k.part[p]));
                w.u32(joints.iter().position(|&j| j == k.joint[p]).map_or(NONE, |i| i as u32));
                w.v(k.socket[p]);
                w.f(k.hp[p]);
                w.f(k.leak[p]);
                w.v(k.wound[p]);
            }
            w.flag(k.flip);
            w.flag(k.lit);
            w.flag(k.stiff);
            w.u32(k.group);
            for x in [k.height, k.wick, k.sap, k.seed, k.pain, k.stun, k.zest, k.nap, k.acid, k.fizz, k.graft] {
                w.f(x);
            }
            w.u8(match k.order {
                Order::Idle => 0,
                Order::Walk(d) => if d < 0 { 1 } else { 2 },
                Order::Sit => 3,
                Order::Limp => 4,
            });
        }
        w
    }

    /// Bring packed objects back, moved by `shift`. What was stuck in the ground comes out of it.
    pub fn unpack(&mut self, data: &[u8], shift: V2) -> Option<Vec<Id>> {
        let mut r = Eye { d: data, at: 0 };
        self.read_objects(&mut r, shift, false)
    }

    /// Put packed objects back exactly where they were on this map, stuck in the ground if they were.
    pub fn restore(&mut self, data: &[u8]) -> Option<Vec<Id>> {
        let mut r = Eye { d: data, at: 0 };
        self.read_objects(&mut r, V2::ZERO, true)
    }

    fn read_objects(&mut self, r: &mut Eye, shift: V2, same_place: bool) -> Option<Vec<Id>> {
        let n = r.u32()? as usize;
        if n > 200_000 {
            return None;
        }
        let mut ids: Vec<Id> = Vec::new();
        let mut folk_of: Vec<(Id, u32)> = Vec::new();
        let mut names: HashMap<u32, u32> = HashMap::new();
        // Species come after the objects in the file, so parts wait for their pictures.
        struct Raw {
            kind: Kind,
            folk: u32,
            part: u8,
            flip: bool,
            spr: Option<Arc<Sprite>>,
            full: u32,
            z: u32,
            set: u32,
            group: u32,
            pos: V2,
            ang: f32,
            vel: V2,
            w: f32,
            pinned: bool,
            x: [f32; 14],
            sap: u32,
            on: bool,
            out: bool,
        }
        let mut raws = Vec::new();
        for _ in 0..n {
            let kind = match r.u8()? {
                1 => match find(&r.s()?) {
                    Some(i) => Kind::Item(i),
                    None => {
                        self.lost += 1;
                        Kind::Gone
                    }
                },
                2 => Kind::Part,
                _ => Kind::Scrap,
            };
            let (folk, part, flip) = (r.u32()?, r.u8()?, r.flag()?);
            let spr = if r.flag()? {
                match kind {
                    Kind::Item(i) => Some(if flip { picture_flipped(i) } else { picture(i) }.clone()),
                    _ => None,
                }
            } else {
                Some(Arc::new(read_pixels(r)?))
            };
            let (full, z, set, group) = (r.u32()?, r.u32()?, r.u32()?, r.u32()?);
            let (pos, ang, vel, w, pinned) = (r.v()?, r.f()?, r.v()?, r.f()?, r.flag()?);
            let mut x = [0.0; 14];
            for v in &mut x {
                *v = r.f()?;
            }
            raws.push(Raw { kind, folk, part, flip, spr, full, z, set, group, pos, ang, vel, w, pinned, x, sap: r.u32()?, on: r.flag()?, out: r.flag()? });
        }
        let nj = r.u32()? as usize;
        let mut joints = Vec::new();
        for _ in 0..nj {
            let kind = match r.u8()? {
                0 => JKind::Pin,
                1 => JKind::Dist,
                _ => JKind::Slide,
            };
            let mut j = Joint::new(kind, r.u32()?, r.u32()?);
            j.la = r.v()?;
            j.lb = r.v()?;
            j.ref_ang = r.f()?;
            j.lock = r.flag()?;
            j.limit = read2(r)?;
            j.motor = read2(r)?;
            if r.flag()? {
                j.spring = Some(Spring { hz: r.f()?, zeta: r.f()?, target: r.f()?, max: r.f()? });
            }
            j.len = (r.f()?, r.f()?);
            j.axis = r.v()?;
            j.break_force = r.f()?;
            j.break_torque = r.f()?;
            j.collide = r.flag()?;
            j.tag = r.u32()?;
            joints.push(j);
        }
        let nl = r.u32()? as usize;
        let mut links = Vec::new();
        for _ in 0..nl {
            let tie = *TIES.get(r.u8()? as usize)?;
            links.push(Link { tie, a: r.u32()?, b: r.u32()?, la: r.v()?, lb: r.v()?, joint: r.u32()?, jgen: 0, depth: r.f()? });
        }
        let nf = r.u32()? as usize;
        let mut folks = Vec::new();
        for _ in 0..nf {
            let key = r.s()?;
            let mut k = Folk::blank();
            // Somebody has to stand in for those nobody knows any more.
            k.species = find_species(&key).unwrap_or_else(|| {
                self.lost += 1;
                0
            });
            k.here = true;
            for p in 0..COUNT {
                k.part[p] = r.u32()?;
                k.joint[p] = r.u32()?;
                k.socket[p] = r.v()?;
                k.hp[p] = r.f()?;
                k.leak[p] = r.f()?;
                k.wound[p] = r.v()?;
            }
            k.flip = r.flag()?;
            k.lit = r.flag()?;
            k.stiff = r.flag()?;
            k.group = r.u32()?;
            for x in [&mut k.height, &mut k.wick, &mut k.sap, &mut k.seed, &mut k.pain, &mut k.stun, &mut k.zest, &mut k.nap, &mut k.acid, &mut k.fizz, &mut k.graft] {
                *x = r.f()?;
            }
            k.order = match r.u8()? {
                1 => Order::Walk(-1),
                2 => Order::Walk(1),
                3 => Order::Sit,
                4 => Order::Limp,
                _ => Order::Idle,
            };
            folks.push(k);
        }

        // Everything read fine; now build it. Groups and sets get new numbers so copies don't
        // get tangled up with the originals.
        let mut renew = |g: &mut Game, old: u32| -> u32 {
            if old == 0 {
                0
            } else {
                *names.entry(old).or_insert_with(|| g.fresh())
            }
        };
        let base = self.order + 1;
        let low = raws.iter().map(|o| o.z >> 4).min().unwrap_or(0);
        for o in raws {
            let spr = match (o.spr, o.kind) {
                (Some(s), _) => s,
                (None, Kind::Part) => {
                    let d = doll(folks.get(o.folk as usize)?.species);
                    if o.flip { &d.2 } else { &d.1 }.get(o.part as usize)?.clone()
                }
                _ => {
                    ids.push(NONE);
                    continue;
                }
            };
            if o.kind == Kind::Gone || o.part as usize >= COUNT {
                ids.push(NONE);
                continue;
            }
            let Some(id) = self.make(o.kind, spr, o.flip, V2::ZERO, 0.0) else {
                ids.push(NONE);
                continue;
            };
            self.phys.place(id, o.pos + shift, o.ang);
            let group = renew(self, o.group);
            let set = renew(self, o.set);
            let heft = o.x[3].clamp(0.01, 100.0);
            let b = &mut self.phys.bodies[id as usize];
            b.vel = o.vel;
            b.w = o.w;
            b.group = group;
            [b.lin_damp, b.ang_damp, b.grav] = [o.x[0], o.x[1], o.x[2]];
            let (m, i) = (b.mass * heft, b.inertia * heft);
            self.phys.set_mass(id, m, i);
            let q = &mut self.objs[id as usize];
            q.set = set;
            q.part = o.part;
            q.full = o.full.max(1);
            q.z = ((base + (o.z >> 4) - low) << 4) | (o.z & 15);
            self.order = self.order.max(q.z >> 4);
            q.heft = heft;
            [q.temp, q.wet, q.oil, q.fire, q.frost, q.t, q.dial, q.life, q.crush, q.drip] = [o.x[4], o.x[5], o.x[6], o.x[7], o.x[8], o.x[9], o.x[10], o.x[11], o.x[12], o.x[13]];
            q.sap = o.sap;
            q.on = o.on;
            q.out = o.out;
            if let Some(m) = &mut q.mind {
                // Older than new, and nothing begins just because it was loaded.
                (m.age, m.was) = (1, u64::MAX);
            }
            if o.folk != NONE {
                folk_of.push((id, o.folk));
            }
            if o.pinned {
                self.phys.set_pinned(id, true);
            }
            ids.push(id);
        }
        let lands = self.objs.iter().take_while(|o| o.kind == Kind::Land).count() as u32;
        let get = |i: u32| match i {
            NONE => Some(NONE),
            _ if i & LAND != 0 => Some(i & !LAND).filter(|&l| same_place && l < lands),
            _ => ids.get(i as usize).copied().filter(|&x| x != NONE),
        };
        let mut made = Vec::new();
        for mut j in joints {
            let world = j.a == NONE;
            let (Some(a), Some(b)) = (get(j.a), get(j.b)) else {
                made.push(NONE);
                continue;
            };
            if b == NONE {
                made.push(NONE);
                continue;
            }
            j.a = a;
            j.b = b;
            if world {
                j.la += shift;
            }
            if world && j.tag == TAG_STEM && !same_place {
                // Plants take root where they are put, if there is anything to take root in.
                let hit = self.phys.raycast(j.la - v2(0.0, 5.0), j.la + v2(0.0, 14.0), |o| !ids.contains(&o));
                let Some(h) = hit else {
                    made.push(NONE);
                    continue;
                };
                if self.objs[h.body as usize].real() {
                    j.la = self.phys.to_local(h.body, j.la);
                    j.ref_ang -= self.phys.bodies[h.body as usize].ang;
                    j.a = h.body;
                }
            }
            made.push(self.phys.add_joint(j));
        }
        for mut l in links {
            let (Some(a), Some(b)) = (get(l.a), get(l.b)) else { continue };
            if b == NONE {
                continue;
            }
            if l.a == NONE {
                l.la += shift;
            }
            l.a = a;
            l.b = b;
            l.joint = made.get(l.joint as usize).copied().unwrap_or(NONE);
            if l.joint != NONE {
                l.jgen = self.phys.joints[l.joint as usize].gen;
            } else if l.tie != Tie::Wire {
                continue;
            }
            for e in [l.a, l.b] {
                if e != NONE {
                    self.objs[e as usize].wired = true;
                }
            }
            self.links.push(l);
        }
        let mut home = Vec::new();
        for mut k in folks {
            for p in 0..COUNT {
                k.part[p] = get(k.part[p]).unwrap_or(NONE);
                k.joint[p] = made.get(k.joint[p] as usize).copied().unwrap_or(NONE);
            }
            k.group = renew(self, k.group);
            let f = match self.folks.iter().position(|x| !x.here) {
                Some(i) => {
                    self.folks[i] = k;
                    i
                }
                None => {
                    self.folks.push(k);
                    self.folks.len() - 1
                }
            };
            home.push(f as u32);
        }
        for (id, f) in folk_of {
            let f = *home.get(f as usize)?;
            self.objs[id as usize].folk = f;
            let (fric, rest) = self.surface(id);
            self.phys.set_surface(id, fric, rest);
        }
        for f in home {
            self.regroup(f);
        }
        // Damage in here costs the extras, not the whole world.
        let _ = self.read_blocks(r, &ids, shift);
        for &id in ids.iter().filter(|&&i| i != NONE) {
            // Limbs without a plant are just greenery.
            if matches!(self.objs[id as usize].act(), Act::Plant(_)) && self.plant_at(id).is_none() {
                self.wither(id);
            }
        }
        ids.retain(|&i| i != NONE);
        Some(ids)
    }

    /// The whole world, map and all.
    pub fn save(&mut self, map: usize, cam: V2, zoom: f32) -> Vec<u8> {
        // Whatever was hit this very moment falls apart first.
        self.settle();
        let mut w = Pen::default();
        w.0.extend(MAGIC);
        w.u16(VERSION);
        w.s(self.map.key);
        w.u8(map as u8);
        w.u32(self.map.number);
        w.v(cam);
        w.f(zoom);
        w.f(self.rules.gravity);
        w.f(self.rules.day);
        w.flag(self.rules.wander);
        w.flag(self.rules.unbreakable);
        w.0.extend(self.pack_all());
        w.0
    }

    /// A file as version 0.1 and 0.2 of the game wrote them.
    #[cfg(test)]
    pub fn save_v1(&self, map: usize, ids: &[Id]) -> Vec<u8> {
        let mut w = Pen::default();
        w.0.extend(MAGIC);
        w.u16(1);
        w.s(self.map.key);
        w.u8(map as u8);
        w.v(V2::ZERO);
        for x in [360.0, self.rules.gravity, self.rules.day] {
            w.f(x);
        }
        w.flag(false);
        w.flag(false);
        w.0.extend(self.pack_things(ids).0);
        w.0
    }

    /// Which map, camera position and zoom a save belongs to.
    pub fn peek(data: &[u8]) -> Option<(usize, V2, f32)> {
        head(&mut Eye { d: data, at: 0 }).map(|h| (h.map, h.cam, h.zoom))
    }

    pub fn load(data: &[u8]) -> Option<(Game, usize, V2, f32)> {
        let mut r = Eye { d: data, at: 0 };
        let Head { map, number, cam, zoom } = head(&mut r)?;
        let mut g = Game::new(maps::map_no(map, number));
        g.rules.gravity = r.f()?.clamp(-4.0, 4.0);
        g.rules.day = clamp01(r.f()?);
        g.rules.wander = r.flag()?;
        g.rules.unbreakable = r.flag()?;
        g.read_objects(&mut r, V2::ZERO, true)?;
        Some((g, map, cam, zoom))
    }
}
