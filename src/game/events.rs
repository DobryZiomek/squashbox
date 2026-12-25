//! What things from mods do by themselves: when this happens, do that.
//!
//! The rules of an item are plain data. Once a tick everything that has some looks at itself,
//! compares that with what it remembers from the tick before, and does what follows from it.

use super::folk::PARENT;
use super::*;
use crate::art::folk::part::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Rule {
    pub when: When,
    pub then: Vec<Do>,
}

/// Whoever a rule is about.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Whom {
    /// Anybody with some life in them, and straw dummies.
    Folk,
    Ground,
    /// Any object that isn't folk.
    Things,
    Anything,
    /// An item, or one kind of folk, by key.
    Item(&'static str),
    Made(Mat),
    Liquid(u16),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum When {
    Spawned,
    Used,
    On,
    Off,
    /// A signal arrives.
    Signal,
    Grabbed,
    Dropped,
    /// Harder than this many pixels a second.
    Hit(f32),
    Shot,
    Broken,
    Burning,
    Hot(f32),
    Cold(f32),
    Wet,
    Shocked,
    Touched(Whom),
    Near(Whom, f32),
    /// Seconds.
    Every(f32),
    Always,
}

/// Directions. The first four never change, the next four turn with the thing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    Up,
    Down,
    Left,
    Right,
    Ahead,
    Back,
    Top,
    Bottom,
    Random,
    /// Towards the nearest folk, a spot above their heads, the mouse, or whoever set off the rule.
    Folk,
    Over,
    Mouse,
    Them,
    /// Away from this thing, and towards it.
    Away,
    Here,
}

/// How far above a head things stay that fly over folk.
const OVER: f32 = 90.0;

/// Who feels an effect.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum At {
    Me,
    /// Whoever set off the rule, holds the thing or touches it.
    Them,
    Near(f32),
    Folk(f32),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Effect {
    Heat(f32),
    Burn,
    Douse,
    Wet,
    Freeze,
    Shock(f32),
    /// Hundredths of a limb's health.
    Hurt(f32),
    Heal(f32),
    Give(Brew),
    Push(Way, f32),
    /// Radians a second.
    Spin(f32),
    /// Which part of its speed is left.
    Brake(f32),
    /// How firmly it is turned upright, as a share of a second.
    Balance(f32),
    /// Switches of the player's own, to one side or the other.
    Weightless(Option<bool>),
    Ghost(Option<bool>),
    Pin(Option<bool>),
    Break,
    Vanish,
    Dust,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cmp {
    Less,
    Same,
    More,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Test {
    On,
    Signal,
    Held,
    Wet,
    Burning,
    Frozen,
    Hot(f32),
    Cold(f32),
    /// Pixels a second.
    Fast(f32),
    Upright,
    Night,
    Chance(f32),
    Near(Whom, f32),
    Touching(Whom),
    Number(u8, Cmp, f32),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Do {
    /// Go on only if this is so, or isn't.
    If(bool, Test),
    Wait(f32),
    /// Go off like a bomb, which is the end of the thing.
    Explode(Bomb),
    /// The same, but the thing itself stays unharmed.
    Blast(Bomb),
    Splash(u16, f32),
    Pour(u16, f32, Way, f32),
    Spawn { key: &'static str, n: u32, way: Way, speed: f32, lit: bool },
    Become(&'static str),
    To(At, Effect),
    /// Everything within so many pixels gets faster by this much a second. Below zero: away from it.
    Attract(f32, f32),
    Zap(f32),
    Light(f32, [f32; 3], f32),
    /// Dots of a colour. Less than one: only now and then.
    Bits(BitK, f32, u32),
    Say(&'static str),
    Sound(Sfx, f32, f32),
    Shake(f32),
    /// On, off or the other way round.
    Turn(Option<bool>),
    /// Send a signal for so many seconds.
    Send(f32),
    Stick,
    Scare(f32),
    Set(u8, f32),
    Add(u8, f32),
    /// A whole number from the first to the second.
    Roll(u8, f32, f32),
}

/// How many numbers a thing can keep in mind.
pub const NUMBERS: usize = 6;

/// What a thing with rules remembers.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mind {
    /// Ticks since it came into the world.
    pub age: u32,
    /// One bit per rule: was its condition true a tick ago?
    pub was: u64,
    pub nums: [f32; NUMBERS],
    /// Seconds for which it goes on sending a signal.
    pub send: f32,
    /// Seconds until it feels the next knock.
    pub sore: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum What {
    Used,
    Hit(f32),
    Shot,
}

/// Something that has just happened to a thing with rules.
#[derive(Clone, Copy, Debug)]
pub struct News {
    who: Ref,
    what: What,
    by: Option<Ref>,
}

/// Where a rule is being carried out, and for whom. The thing itself may be gone by then.
#[derive(Clone, Copy, Debug)]
pub struct Scene {
    pub me: Option<Ref>,
    pub item: u16,
    pub at: V2,
    pub vel: V2,
    pub rot: Rot,
    pub flip: bool,
    /// Half its width and height.
    pub half: V2,
    pub by: Option<Ref>,
}

/// The rest of a rule that has to wait.
#[derive(Clone, Copy, Debug)]
pub struct Later {
    pub left: f32,
    pub rule: u16,
    pub step: u16,
    pub sc: Scene,
}

/// Something said out loud.
#[derive(Clone, Debug)]
pub struct Word {
    pub who: Option<Ref>,
    /// The middle of whoever says it, and how far up the words float.
    pub at: V2,
    pub up: f32,
    pub text: String,
    pub left: f32,
}

/// Rules can make at most this many things a tick, and none at all once the world is full.
const BIRTHS: usize = 40;
const FULL: usize = 5000;

impl Game {
    /// Let a thing with rules know what happened to it.
    pub(super) fn tell(&mut self, id: Id, what: What, by: Id) {
        if self.objs[id as usize].mind.is_some() && self.news.len() < 4096 {
            let by = (by != NONE && self.objs[by as usize].real()).then(|| self.handle(by));
            self.news.push(News { who: self.handle(id), what, by });
        }
    }

    /// It is about to stop being what it was.
    pub(super) fn broke(&mut self, id: Id) {
        let o = &self.objs[id as usize];
        let (Kind::Item(item), true) = (o.kind, o.mind.is_some()) else { return };
        let sc = self.scene(id, item, None);
        for (k, r) in items()[item as usize].rules().iter().enumerate() {
            if r.when == When::Broken {
                self.later.push(Later { left: 0.0, rule: k as u16, step: 0, sc });
            }
        }
        // It breaks only once.
        self.objs[id as usize].mind = None;
    }

    /// Take up a rule again that was waiting when the world was saved.
    pub(super) fn go_on_later(&mut self, id: Id, rule: u16, step: u16, left: f32, by: Option<Ref>) {
        if let Kind::Item(item) = self.objs[id as usize].kind {
            let sc = self.scene(id, item, by);
            self.later.push(Later { left, rule, step, sc });
        }
    }

    fn scene(&self, id: Id, item: u16, by: Option<Ref>) -> Scene {
        let (b, o) = (&self.phys.bodies[id as usize], &self.objs[id as usize]);
        let half = v2(o.spr.w as f32, o.spr.h as f32) * 0.5;
        // The middle of its picture, not the point it balances on.
        let at = b.pos + b.rot.mul(half - o.org);
        Scene { me: Some(self.handle(id)), item, at, vel: b.vel, rot: b.rot, flip: o.flip, half, by }
    }

    pub(super) fn run_rules(&mut self) {
        self.births = 0;
        if !book().ruled {
            return;
        }
        let mut words = std::mem::take(&mut self.words);
        words.retain_mut(|w| {
            w.left -= DT;
            // They go along with whoever said them.
            if let Some(id) = w.who.and_then(|r| self.get(r)) {
                let (o, b) = (&self.objs[id as usize], &self.phys.bodies[id as usize]);
                let half = v2(o.spr.w as f32, o.spr.h as f32) * 0.5;
                (w.at, w.up) = (b.pos + b.rot.mul(half - o.org), reach(half, b.rot, v2(0.0, -1.0)));
            }
            w.left > 0.0
        });
        self.words = words;
        let mut news = std::mem::take(&mut self.news);
        news.sort_by_key(|n| n.who.id);
        let who: Vec<Id> = self.objs.iter().enumerate().filter(|(_, o)| o.mind.is_some() && matches!(o.kind, Kind::Item(_))).map(|(i, _)| i as Id).collect();
        let feels = |id: Id| self.objs[id as usize].item().and_then(|i| i.extra).is_some_and(|e| e.feels);
        // Everything that touches something with a sense for it.
        let mut touch: Vec<(Id, Id)> = Vec::new();
        if who.iter().any(|&id| feels(id)) {
            let bumps = self.phys.contacts.iter().filter(|c| c.p[0].sep < 1.0 || c.p[0].tot > 0.0).map(|c| (c.ba, c.bb));
            for (a, b) in bumps.chain(self.stuck()) {
                for (a, b) in [(a, b), (b, a)] {
                    if self.objs[a as usize].mind.is_some() {
                        touch.push((a, b));
                    }
                }
            }
            touch.sort_unstable();
        }
        let mut now: Vec<(Id, u16, usize, Option<Ref>)> = Vec::new();
        for id in who {
            let Kind::Item(item) = self.objs[id as usize].kind else { continue };
            let mut m = self.objs[id as usize].mind.take().unwrap_or_default();
            let me = self.handle(id);
            let news = &news[news.partition_point(|n| n.who.id < id)..news.partition_point(|n| n.who.id <= id)];
            let touch = &touch[touch.partition_point(|t| t.0 < id)..touch.partition_point(|t| t.0 <= id)];
            for (k, r) in items()[item as usize].rules().iter().enumerate().take(64) {
                let heard = news.iter().filter(|n| n.who == me);
                let (fires, by) = match r.when {
                    When::Spawned => (m.age == 0, None),
                    When::Always => (true, None),
                    When::Every(s) => (m.age > 0 && m.age % ((s / DT).round() as u32).max(1) == 0, None),
                    When::Used => (heard.clone().any(|n| n.what == What::Used), None),
                    When::Hit(v) => {
                        let hit = heard.clone().find(|n| matches!(n.what, What::Hit(x) if x >= v)).filter(|_| m.sore <= 0.0);
                        (hit.is_some(), hit.and_then(|n| n.by))
                    }
                    When::Shot => {
                        let shot = heard.clone().find(|n| n.what == What::Shot);
                        (shot.is_some(), shot.and_then(|n| n.by))
                    }
                    When::Broken => (false, None),
                    ref w => {
                        // These hold for a while and only count when they begin.
                        let was = m.was >> k & 1 != 0;
                        let (is, by) = self.so(id, w, touch).unwrap_or((was, None));
                        m.was = m.was & !(1 << k) | (is as u64) << k;
                        // Nobody has let go of what was never held.
                        let first = m.age == 0 && matches!(w, When::Off | When::Dropped);
                        (is && !was && !first, by.map(|b| self.handle(b)))
                    }
                };
                if fires {
                    now.push((id, item, k, by));
                }
            }
            if news.iter().any(|n| n.who == me && matches!(n.what, What::Hit(_))) && m.sore <= 0.0 {
                m.sore = 0.12;
            }
            m.age = m.age.saturating_add(1);
            m.sore = (m.sore - DT).max(0.0);
            if m.send > 0.0 {
                m.send -= DT;
                self.objs[id as usize].out = true;
            }
            self.objs[id as usize].mind = Some(m);
        }
        for (id, item, k, by) in now {
            if self.objs[id as usize].kind == Kind::Item(item) {
                let sc = self.scene(id, item, by);
                self.carry_out(k, 0, sc);
            }
        }
        // Whatever these add has to wait for the next tick, so nothing can go round in circles.
        for mut l in std::mem::take(&mut self.later) {
            l.left -= DT;
            if l.left > 0.0 {
                self.later.push(l);
            } else {
                self.carry_out(l.rule as usize, l.step as usize, l.sc);
            }
        }
    }

    /// Is this so right now, and because of whom? None = can't tell this tick.
    fn so(&self, id: Id, w: &When, touch: &[(Id, Id)]) -> Option<(bool, Option<Id>)> {
        let o = &self.objs[id as usize];
        let turn = (self.tick + id as u64) % 4 == 0;
        Some(match *w {
            When::On => (o.live(), None),
            When::Off => (!o.live(), None),
            When::Signal => (o.input, None),
            When::Grabbed | When::Dropped => {
                let hand = self.holder(id);
                let held = hand.is_some() || self.grab.as_ref().is_some_and(|g| g.body == id);
                (held == (*w == When::Grabbed), hand)
            }
            When::Burning => (o.fire > 0.1, None),
            When::Hot(t) => (o.temp >= t, None),
            When::Cold(t) => (o.temp <= t, None),
            When::Wet => (o.wet > 0.5, None),
            When::Shocked => (o.volt > 0.3, None),
            When::Touched(Whom::Liquid(k)) => {
                if !turn {
                    return None;
                }
                (self.in_liquid(id, k), None)
            }
            When::Touched(whom) => {
                // Whatever sleeps has no contacts, and nothing about them has changed either. The same
                // goes for the ground and what is pinned in front of it.
                let b = &self.phys.bodies[id as usize];
                if (!b.awake && touch.is_empty()) || (b.pinned && whom == Whom::Ground) {
                    return None;
                }
                let by = touch.iter().map(|t| t.1).find(|&b| self.is(b, whom));
                (by.is_some(), by.filter(|&b| self.objs[b as usize].real()))
            }
            When::Near(whom, r) => {
                if !turn {
                    return None;
                }
                let by = self.nearest(id, self.phys.bodies[id as usize].pos, whom, r);
                (by.is_some(), by)
            }
            _ => (false, None),
        })
    }

    /// Is a body one of those?
    fn is(&self, id: Id, whom: Whom) -> bool {
        let o = &self.objs[id as usize];
        let folk = self.limb(id).map(|(f, _)| &self.folks[f]);
        match whom {
            Whom::Folk => folk.is_some_and(|k| k.lit || !k.species().living),
            Whom::Ground => o.kind == Kind::Land,
            Whom::Things => o.real() && folk.is_none(),
            Whom::Anything => o.real(),
            Whom::Item(key) => folk.map_or(o.key(), |k| k.species().key) == key,
            Whom::Made(m) => o.real() && o.main == m,
            Whom::Liquid(_) => false,
        }
    }

    /// The nearest one of those around a point, not counting the thing `me` itself.
    fn nearest(&self, me: Id, at: V2, whom: Whom, r: f32) -> Option<Id> {
        let mut best = (r, None);
        let set = if me == NONE { 0 } else { self.objs[me as usize].set };
        let mut look = |id: Id| {
            let o = &self.objs[id as usize];
            if id == me || !o.real() || (set != 0 && o.set == set) || !self.is(id, whom) {
                return;
            }
            let bb = self.phys.body_aabb(id);
            let d = (v2(at.x.clamp(bb.lo.x, bb.hi.x), at.y.clamp(bb.lo.y, bb.hi.y)) - at).len();
            if d < best.0 {
                best = (d, Some(id));
            }
        };
        if whom == Whom::Folk {
            for k in self.folks.iter().filter(|k| k.here) {
                k.part.iter().filter(|&&p| p != NONE).for_each(|&p| look(p));
            }
        } else {
            self.phys.solid_in(Aabb::around(at, r)).into_iter().for_each(look);
        }
        best.1
    }

    fn in_liquid(&self, id: Id, k: u16) -> bool {
        let bb = self.phys.body_aabb(id).grow(3.0);
        let mut yes = self.map.pools.iter().any(|p| p.k == k && bb.hits(&Aabb::new(p.x0, p.top, p.x1, p.bottom)));
        if !yes && !self.fluid.is_empty() {
            self.fluid.near(bb.center(), bb.size().len() * 0.5, |_, b| yes |= b.k == k && bb.has(b.p));
        }
        yes
    }

    fn check(&mut self, t: Test, sc: &Scene) -> bool {
        let me = sc.me.and_then(|r| self.get(r));
        let near = |g: &Game, whom: Whom, r: f32| g.nearest(me.unwrap_or(NONE), sc.at, whom, r).is_some();
        match t {
            Test::Night => return self.rules.day < 0.5,
            Test::Chance(p) => return self.rng.chance(p),
            Test::Near(Whom::Liquid(_), _) => return false,
            Test::Near(whom, r) => return near(self, whom, r),
            Test::Fast(v) => return sc.vel.len() >= v,
            _ => {}
        }
        // Everything else is about the thing itself.
        let Some(id) = me else { return false };
        let o = &self.objs[id as usize];
        match t {
            Test::On => o.live(),
            Test::Signal => o.input,
            Test::Held => self.holder(id).is_some() || self.grab.as_ref().is_some_and(|g| g.body == id),
            Test::Wet => o.wet > 0.5,
            Test::Burning => o.fire > 0.1,
            Test::Frozen => o.frost > 0.6,
            Test::Hot(t) => o.temp >= t,
            Test::Cold(t) => o.temp <= t,
            Test::Upright => sc.rot.mul(v2(0.0, -1.0)).y < -0.7,
            Test::Touching(Whom::Liquid(k)) => self.in_liquid(id, k),
            Test::Touching(whom) => self.touching(id).into_iter().any(|b| self.is(b, whom)),
            Test::Number(n, cmp, x) => {
                let v = o.mind.as_ref().map_or(0.0, |m| m.nums[n as usize % NUMBERS]);
                match cmp {
                    Cmp::Less => v < x,
                    Cmp::Same => (v - x).abs() < 0.001,
                    Cmp::More => v > x,
                }
            }
            _ => false,
        }
    }

    fn touching(&self, id: Id) -> Vec<Id> {
        let bumps = self.phys.contacts.iter().filter(|c| c.p[0].sep < 1.0 || c.p[0].tot > 0.0).map(|c| (c.ba, c.bb));
        bumps.chain(self.stuck()).filter(|&(a, b)| a == id || b == id).map(|(a, b)| if a == id { b } else { a }).collect()
    }

    /// Two that are stuck to or in each other don't push each other any more, but they do touch.
    fn stuck(&self) -> impl Iterator<Item = (Id, Id)> + '_ {
        let set = |id: Id| self.objs[id as usize].set;
        let ties = self.links.iter().filter(|l| matches!(l.tie, Tie::Stab | Tie::Bond | Tie::Weld) && l.a != NONE && l.b != NONE);
        ties.map(|l| (l.a, l.b)).filter(move |&(a, b)| set(a) == 0 || set(a) != set(b))
    }

    fn way(&mut self, w: Way, sc: &Scene) -> V2 {
        let side = if sc.flip { -1.0 } else { 1.0 };
        let to = |p: Option<V2>| p.map_or(v2(0.0, -1.0), |p| (p - sc.at).norm());
        match w {
            Way::Up => v2(0.0, -1.0),
            Way::Down => v2(0.0, 1.0),
            Way::Left => v2(-1.0, 0.0),
            Way::Right => v2(1.0, 0.0),
            Way::Ahead => sc.rot.mul(v2(side, 0.0)),
            Way::Back => sc.rot.mul(v2(-side, 0.0)),
            Way::Top => sc.rot.mul(v2(0.0, -1.0)),
            Way::Bottom => sc.rot.mul(v2(0.0, 1.0)),
            Way::Random => V2::from_ang(self.rng.f() * std::f32::consts::TAU),
            Way::Mouse => to(Some(self.cursor)),
            Way::Folk => {
                let me = sc.me.and_then(|r| self.get(r)).unwrap_or(NONE);
                to(self.nearest(me, sc.at, Whom::Folk, 2000.0).map(|i| self.phys.bodies[i as usize].pos))
            }
            Way::Over => {
                let me = sc.me.and_then(|r| self.get(r)).unwrap_or(NONE);
                let folk = self.nearest(me, sc.at, Whom::Folk, 2000.0).and_then(|i| self.limb(i)).map(|(f, _)| &self.folks[f]);
                let top = folk.and_then(|k| k.part.iter().filter(|&&p| p != NONE).map(|&p| self.phys.bodies[p as usize].pos).min_by(|a, b| a.y.total_cmp(&b.y)));
                // Slower the closer it gets, so that it stays there. Nobody around: it stays where it is.
                top.map_or(V2::ZERO, |p| (p - v2(0.0, OVER + sc.half.y) - sc.at) * (1.0 / 60.0)).clamp_len(1.0)
            }
            Way::Them | Way::Here => to(self.them(sc).map(|i| self.phys.bodies[i as usize].pos)),
            Way::Away => -to(self.them(sc).map(|i| self.phys.bodies[i as usize].pos)),
        }
    }

    /// Whoever set off the rule, else whoever holds the thing, else a folk that touches it.
    fn them(&self, sc: &Scene) -> Option<Id> {
        let by = sc.by.and_then(|r| self.get(r));
        let me = sc.me.and_then(|r| self.get(r));
        by.or_else(|| me.and_then(|id| self.holder(id))).or_else(|| me.and_then(|id| self.touching(id).into_iter().find(|&b| self.is(b, Whom::Folk))))
    }

    /// Everyone an effect is meant for. With `whole`, folk count once instead of limb by limb.
    fn targets(&self, at: At, sc: &Scene, whole: bool) -> Vec<Id> {
        let me = sc.me.and_then(|r| self.get(r));
        let r = match at {
            At::Me => return me.into_iter().collect(),
            At::Them => return self.them(sc).into_iter().collect(),
            At::Near(r) | At::Folk(r) => r,
        };
        let mut all: Vec<(f32, Id)> = Vec::new();
        for id in self.phys.solid_in(Aabb::around(sc.at, r)) {
            let o = &self.objs[id as usize];
            let mine = me.is_some_and(|m| m == id || (o.set != 0 && self.objs[m as usize].set == o.set));
            if !o.real() || mine || (matches!(at, At::Folk(_)) && self.limb(id).is_none()) {
                continue;
            }
            let bb = self.phys.body_aabb(id);
            let d = (v2(sc.at.x.clamp(bb.lo.x, bb.hi.x), sc.at.y.clamp(bb.lo.y, bb.hi.y)) - sc.at).len();
            if d < r {
                all.push((d, id));
            }
        }
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut seen: Vec<u32> = Vec::new();
        all.retain(|&(_, id)| {
            let f = self.objs[id as usize].folk;
            let new = !whole || f == NONE || !seen.contains(&f);
            seen.push(f);
            new
        });
        all.into_iter().take(60).map(|a| a.1).collect()
    }

    /// Do what a rule says, from one of its steps on.
    fn carry_out(&mut self, rule: usize, from: usize, mut sc: Scene) {
        let Some(it) = items().get(sc.item as usize) else { return };
        let Some(r) = it.rules().get(rule) else { return };
        for (k, step) in r.then.iter().enumerate().skip(from) {
            // It may have moved since, or be gone.
            let me = sc.me.and_then(|r| self.get(r));
            if let Some(id) = me {
                sc = self.scene(id, sc.item, sc.by);
            }
            // What goes on all the time still does single things only ten times a second.
            let single = matches!(step, Do::Blast(_) | Do::Zap(_) | Do::Spawn { .. });
            if single && r.when == When::Always && (self.tick + sc.me.map_or(0, |m| m.id as u64)) % 6 != 0 {
                continue;
            }
            match *step {
                Do::If(yes, t) => {
                    if self.check(t, &sc) != yes {
                        return;
                    }
                }
                Do::Wait(s) => {
                    if self.later.len() < 4096 {
                        self.later.push(Later { left: s, rule: rule as u16, step: k as u16 + 1, sc });
                    }
                    return;
                }
                Do::Explode(b) => {
                    if let Some(id) = me {
                        self.kill_set(id);
                    }
                    self.go_off(sc.at, b, None);
                }
                Do::Blast(b) => self.go_off(sc.at, b, sc.me),
                Do::Splash(l, n) => {
                    let whole = n as usize + self.rng.chance(n.fract()) as usize;
                    let turn = self.rng.f() * 6.28;
                    for i in 0..whole {
                        let d = V2::from_ang(turn + i as f32 * 2.4);
                        let far = (i as f32 / n.max(1.0)).sqrt();
                        self.pour(l, sc.at + d * (4.0 + far * (sc.half.len() + n.sqrt() * 2.0)), sc.vel * 0.5 + d * (60.0 + 200.0 * far) + v2(0.0, -70.0), 2.0, 1, 0);
                    }
                    if n > 4.0 {
                        self.noise(Sfx::Splash, sc.at, (0.3 + n / 80.0).min(0.9), 1.0);
                    }
                }
                Do::Pour(l, n, way, speed) => {
                    let d = self.way(way, &sc);
                    let at = sc.at + d * (reach(sc.half, sc.rot, d) + 3.0);
                    let v = sc.vel * 0.6 + d * speed;
                    let whole = n as usize + self.rng.chance(n.fract()) as usize;
                    // Three drops side by side, or as many as it takes to let that much through all the
                    // time. The rest goes behind them.
                    let steady = r.when == When::Always;
                    let wide = if steady { (n / DT * 4.6 / speed.max(40.0)).ceil().clamp(3.0, 11.0) as usize } else { 3 };
                    let turn = if steady { self.tick as usize } else { 1 };
                    if steady {
                        self.push_along(at, d, speed, wide as f32 * 2.3 + 5.0);
                    }
                    for i in 0..whole {
                        let far = at + d * ((i / wide) as f32 * 4.6);
                        if i % wide == 0 && i > 0 && self.phys.solid_at(far) {
                            break;
                        }
                        let lane = ((i + turn) % wide) as f32 - (wide - 1) as f32 * 0.5;
                        let v = v + self.rng.in_disc() * (8.0 + speed * 0.06);
                        let p = far + d.perp() * (lane * 4.6);
                        (0..5).any(|k| self.pour(l, p + d * (k as f32 * 4.6), v, 0.6, 1, 0) > 0);
                    }
                    self.hum(Sfx::Pour, sc.me.map_or(900_001, |m| m.id), at, 0.4, 1.0);
                }
                Do::Spawn { key, n, way, speed, lit } => {
                    for i in 0..n {
                        self.give_birth(&sc, key, way, speed, lit, (i, n));
                    }
                }
                Do::Become(key) => {
                    let Some(new) = me.and_then(|id| self.turn_into(id, key)) else { continue };
                    sc.me = Some(self.handle(new));
                }
                Do::To(at, e) => {
                    let limbwise = matches!(e, Effect::Heat(_) | Effect::Burn | Effect::Douse | Effect::Wet | Effect::Freeze);
                    for id in self.targets(at, &sc, !limbwise) {
                        match e {
                            // Once has to be felt. Again and again adds up by itself.
                            Effect::Shock(x) if r.when != When::Always => self.shock(id, x),
                            _ => self.affect(id, e, at, &sc),
                        }
                    }
                }
                Do::Attract(r, v) => {
                    for id in self.targets(At::Near(r), &sc, false) {
                        let b = &self.phys.bodies[id as usize];
                        if !b.movable() {
                            continue;
                        }
                        let (d, l) = (sc.at - b.pos).norm_len();
                        let (m, p) = (b.mass, b.pos);
                        self.phys.wake(id);
                        self.phys.impulse(id, d * (v * DT * m * (1.3 - l / r).clamp(0.2, 1.0)), p);
                    }
                }
                Do::Zap(far) => {
                    let skip: Vec<Id> = me.map_or(vec![], |id| self.phys.cluster(id));
                    let hit = self.arc(sc.at, V2::ZERO, far, &skip);
                    if hit.is_empty() {
                        let d = V2::from_ang(self.rng.f() * 6.28) * (far * 0.3).min(40.0);
                        self.zap_line(sc.at, sc.at + d);
                    } else if r.when != When::Always {
                        for (hop, id) in hit.into_iter().enumerate() {
                            self.shock(id, 1.0 - hop as f32 * 0.2);
                        }
                    }
                }
                Do::Light(r, c, s) => self.flash(sc.at, r, c, s),
                Do::Bits(k, n, c) => {
                    let n = n as u32 + self.rng.chance(n.fract()) as u32;
                    self.puff_of(k, n, c, &sc);
                }
                Do::Say(text) => self.say(text, &sc),
                Do::Sound(s, vol, pitch) => {
                    if s.looped() {
                        self.hum(s, sc.me.map_or(900_002, |m| m.id), sc.at, vol, pitch);
                    } else if r.when != When::Always || (self.tick + sc.me.map_or(0, |m| m.id as u64)) % 10 == 0 {
                        self.noise(s, sc.at, vol, pitch);
                    }
                }
                Do::Shake(n) => self.jolt(n),
                Do::Turn(to) => {
                    let Some(id) = me else { continue };
                    let o = &mut self.objs[id as usize];
                    let new = to.map_or(!o.on, |t| t != o.input);
                    match o.act() {
                        // These need more than a switch.
                        Act::Bomb(_) | Act::Button | Act::Spring | Act::Smoke | Act::Gas | Act::Flare | Act::Bell | Act::Duck | Act::Chime if new && !o.on => self.work(id, true, sc.at),
                        _ => o.on = new,
                    }
                    self.phys.wake(id);
                }
                Do::Send(s) => {
                    if let Some(m) = me.and_then(|id| self.objs[id as usize].mind.as_mut()) {
                        m.send = m.send.max(s);
                    }
                }
                Do::Stick => {
                    if let Some(id) = me {
                        self.cling(id);
                    }
                }
                // Twice as bad as a mere bang.
                Do::Scare(r) => (0..2).for_each(|_| self.scare(sc.at, r, me.unwrap_or(NONE))),
                Do::Set(n, _) | Do::Add(n, _) | Do::Roll(n, ..) => {
                    let dice = self.rng.f();
                    if let Some(m) = me.and_then(|id| self.objs[id as usize].mind.as_mut()) {
                        let v = &mut m.nums[n as usize % NUMBERS];
                        let new = match *step {
                            Do::Add(_, x) => *v + x,
                            Do::Roll(_, a, b) => (a + dice * (b - a + 1.0)).floor().clamp(a, b),
                            Do::Set(_, x) => x,
                            _ => *v,
                        };
                        *v = new.clamp(-1e6, 1e6);
                    }
                }
            }
        }
    }

    fn go_off(&mut self, at: V2, bomb: Bomb, spare: Option<Ref>) {
        let pull = if bomb.kind == Blast::Pull { 1.1 } else { 0.0 };
        if pull > 0.0 {
            self.noise(Sfx::Implode, at, 1.0, 1.0);
        }
        // Bangs are the most expensive of all things to make.
        self.births += 5;
        if self.booms.len() < 200 && self.births < BIRTHS * 2 {
            self.booms.push(harm::Pending { at, bomb, wait: 0.0, pull, seeds: 0, spare });
        }
    }

    /// One effect on one body.
    fn affect(&mut self, id: Id, e: Effect, at: At, sc: &Scene) {
        if !self.phys.bodies[id as usize].alive || !self.objs[id as usize].real() {
            return;
        }
        let p = self.phys.bodies[id as usize].pos;
        match e {
            Effect::Heat(d) if d >= 0.0 => self.warm(id, d, 1200.0),
            Effect::Heat(d) => {
                let o = &mut self.objs[id as usize];
                o.temp = (o.temp + d).max(-190.0);
                if o.temp < -10.0 {
                    self.chill(id, -d / 120.0);
                }
            }
            Effect::Burn => {
                self.ignite(id);
            }
            Effect::Douse => self.douse(id),
            Effect::Wet => {
                let o = &mut self.objs[id as usize];
                o.wet = o.wet.max(0.95);
                self.wetten(id, 1.0);
            }
            Effect::Freeze => self.chill(id, 1.6),
            Effect::Shock(x) => self.electrify(id, x),
            Effect::Hurt(x) => {
                if let Some((f, part)) = self.limb(id) {
                    self.hurt(id, x / 100.0, p, false);
                    if x >= 10.0 {
                        self.cry(f, Sfx::Ouch, 0.8);
                        self.bruise(id, p, (x * 0.2) as usize);
                    }
                    // A blow to a hand doesn't kill, however hard: pass some of it on.
                    let up = PARENT[part];
                    let body = self.folks[f].part[up];
                    if x > 100.0 && up != part && body != NONE {
                        self.hurt(body, (x - 100.0) / 150.0, p, false);
                    }
                }
            }
            Effect::Heal(x) => {
                let Some((f, _)) = self.limb(id) else { return };
                let k = &mut self.folks[f];
                for i in 0..COUNT {
                    if k.part[i] != NONE {
                        k.hp[i] = (k.hp[i] + x / 100.0).min(1.0);
                        k.leak[i] = (k.leak[i] - x / 400.0).max(0.0);
                    }
                }
                k.pain = (k.pain - x / 100.0).max(0.0);
                k.sap = (k.sap + x / 200.0).min(1.0);
                self.bit(BitK::Star, p - v2(0.0, 8.0), v2(0.0, -20.0), lit(0x9dff9a, 200), 1.0, 0.8);
            }
            Effect::Give(b) => self.inject(id, b),
            Effect::Push(way, v) => {
                // As seen from the thing: away from it is another direction for everybody.
                let out = (p - sc.at).norm();
                let d = match (way, at) {
                    (Way::Away, At::Me) | (Way::Here, At::Me) => self.way(way, sc),
                    (Way::Away, _) => out,
                    (Way::Here, _) => -out,
                    _ => self.way(way, sc),
                };
                // Folk go in one piece.
                let all = match self.limb(id) {
                    Some((f, _)) => self.folks[f].part.iter().copied().filter(|&i| i != NONE).collect(),
                    None => vec![id],
                };
                for i in all {
                    let b = &self.phys.bodies[i as usize];
                    if b.movable() {
                        let (m, p) = (b.mass, b.pos);
                        self.phys.wake(i);
                        self.phys.impulse(i, d * (v * m), p);
                    }
                }
            }
            Effect::Spin(w) => {
                if self.phys.bodies[id as usize].movable() {
                    self.phys.wake(id);
                    let b = &mut self.phys.bodies[id as usize];
                    b.w = (b.w + if sc.flip { -w } else { w }).clamp(-60.0, 60.0);
                }
            }
            Effect::Brake(keep) => {
                // Folk go in one piece here, too.
                let all = match self.limb(id) {
                    Some((f, _)) => self.folks[f].part.iter().copied().filter(|&i| i != NONE).collect(),
                    None => vec![id],
                };
                for i in all {
                    let b = &mut self.phys.bodies[i as usize];
                    b.vel = b.vel * keep;
                    b.w *= keep;
                }
            }
            Effect::Balance(k) => {
                let id = self.limb(id).map_or(id, |(f, _)| self.folks[f].part[CHEST]);
                if id != NONE && self.phys.bodies[id as usize].movable() {
                    let b = &mut self.phys.bodies[id as usize];
                    let a = b.ang - (b.ang / std::f32::consts::TAU).round() * std::f32::consts::TAU;
                    b.w -= (a * 42.0 + b.w * 9.0) * k;
                    if a.abs() > 0.03 {
                        self.phys.wake(id);
                    }
                }
            }
            Effect::Weightless(to) => {
                let on = to.unwrap_or(!self.objs[id as usize].weightless);
                self.set_weightless(id, on);
            }
            Effect::Ghost(to) => {
                let on = to.unwrap_or(!self.phys.bodies[id as usize].ghost);
                self.set_ghost(id, on);
            }
            Effect::Pin(to) => {
                let on = to.unwrap_or(!self.phys.bodies[id as usize].pinned);
                self.freeze(id, on);
            }
            Effect::Break => match self.limb(id) {
                Some(_) => self.burst(id, p),
                None => {
                    // Whatever is left of it afterwards is no longer the thing it was.
                    let o = &mut self.objs[id as usize];
                    if !o.proof && !self.rules.unbreakable {
                        o.full = o.full.max(o.count * 2);
                        let n = self.rng.in_disc().norm();
                        self.shatter(id, p, n, 2.4);
                    }
                }
            },
            Effect::Vanish => self.kill_set(id),
            Effect::Dust => {
                self.noise(Sfx::Soft, p, 0.6, 0.8);
                let all = match self.limb(id) {
                    Some((f, _)) => self.folks[f].part.iter().copied().filter(|&i| i != NONE).collect(),
                    None => vec![id],
                };
                all.into_iter().for_each(|i| self.dust(i));
            }
        }
    }

    /// Bring something new into the world, next to the thing in whose rules it says so.
    fn give_birth(&mut self, sc: &Scene, key: &str, way: Way, speed: f32, lit: bool, (i, n): (u32, u32)) {
        if self.births >= BIRTHS || self.phys.stats.bodies as usize > FULL {
            return;
        }
        let Some(item) = find(key) else { return };
        let mut d = self.way(way, sc);
        if n > 1 && way != Way::Random {
            // Several of them fan out.
            d = Rot::new((i as f32 / (n - 1) as f32 - 0.5) * 0.9 + self.rng.sf() * 0.08).mul(d);
        }
        let pic = picture(item);
        let size = v2(pic.w as f32, pic.h as f32) * 0.5;
        // Things that are thrown fly the way the thrower points.
        let turned = matches!(way, Way::Ahead | Way::Back | Way::Top | Way::Bottom);
        let rot = if turned { sc.rot } else { Rot::new(0.0) };
        let at = sc.at + d * (reach(sc.half, sc.rot, d) + reach(size, rot, d) + 1.5);
        let made = self.spawn(item, at, sc.flip != (way == Way::Back));
        self.births += made.len().max(1);
        for &id in &made {
            if turned && made.len() == 1 {
                let (p, a) = (self.phys.bodies[id as usize].pos, sc.rot.ang());
                let p = at + sc.rot.mul(p - at);
                self.phys.place(id, p, a);
            }
            self.phys.bodies[id as usize].vel = sc.vel + d * speed;
        }
        if let (true, Some(&id)) = (lit, made.first()) {
            self.activate(id, true);
        }
    }

    /// Swap a thing for another one that takes its place: same spot, same speed, same ropes, same
    /// hand, and just as weightless or untouchable.
    pub fn turn_into(&mut self, id: Id, key: &str) -> Option<Id> {
        let item = find(key)?;
        let sc = self.scene(id, item, None);
        let b = &self.phys.bodies[id as usize];
        let (ang, w, pinned) = (b.ang, b.w, b.pinned);
        let o = &self.objs[id as usize];
        let (temp, wet, z) = (o.temp, o.wet, o.z);
        let (light, ghost) = (o.weightless, self.phys.bodies[id as usize].ghost);
        let hand = self.holder(id);
        let held = self.grab.as_ref().filter(|g| g.body == id).map(|g| self.phys.to_world(id, g.local));
        let mut ties = Vec::new();
        for l in self.links.iter().filter(|l| (l.a == id || l.b == id) && !matches!(l.tie, Tie::Grip | Tie::Stab)) {
            let (a, b) = self.ends(l);
            ties.push((l.tie, l.a, l.b, a, b));
        }
        let old = self.handle(id);
        self.kill_set(id);
        self.births += 1;
        let made = self.spawn(item, sc.at, sc.flip);
        let &new = made.first()?;
        for &i in &made {
            if made.len() == 1 {
                let p = self.phys.bodies[i as usize].pos;
                self.phys.place(i, sc.at + sc.rot.mul(p - sc.at), ang);
                self.phys.bodies[i as usize].w = w;
            }
            self.phys.bodies[i as usize].vel = sc.vel;
            self.phys.set_pinned(i, pinned);
        }
        let o = &mut self.objs[new as usize];
        (o.temp, o.wet, o.z) = (temp, wet, z);
        if light {
            self.set_weightless(new, true);
        }
        if ghost {
            self.set_ghost(new, true);
        }
        for (tie, a, b, pa, pb) in ties {
            let swap = |i: Id| if i == old.id { new } else { i };
            // The other end may have gone with the old one.
            let there = |g: &Game, i: Id| i == NONE || (g.phys.bodies[i as usize].alive && g.objs[i as usize].kind != Kind::Gone);
            let (a, b) = (swap(a), swap(b));
            if there(self, a) && there(self, b) && a != b {
                self.tie(tie, a, b, pa, pb, true);
            }
        }
        if let Some(h) = hand {
            self.give(new, h);
        }
        if let Some(p) = held {
            self.grab_at(new, p);
        }
        Some(new)
    }

    /// A little show of dots around the thing.
    fn puff_of(&mut self, k: BitK, n: u32, c: u32, sc: &Scene) {
        for _ in 0..n.min(120) {
            let o = v2(self.rng.sf() * sc.half.x, self.rng.sf() * sc.half.y) * 0.8;
            let p = sc.at + sc.rot.mul(o);
            let out = self.rng.in_disc();
            let (v, size, life) = match k {
                BitK::Smoke => (out * 12.0 + v2(0.0, -16.0), self.rng.range(2.0, 4.5), 1.6),
                BitK::Flame => (out * 8.0 + v2(0.0, -24.0), self.rng.range(2.0, 4.0), 0.5),
                BitK::Bubble | BitK::Zed | BitK::Note => (out * 14.0 + v2(0.0, -22.0), 2.0, 1.6),
                BitK::Star => (out * 70.0, self.rng.range(1.0, 2.0), 1.0),
                BitK::Dust => (out * 40.0 + v2(0.0, -8.0), self.rng.range(1.0, 2.0), 0.9),
                BitK::Chip => (out * 110.0 + v2(0.0, -40.0), 1.0, 1.5),
                _ => (out * 120.0 + v2(0.0, -20.0), 1.0, 0.5),
            };
            self.bit(k, p, sc.vel * 0.5 + v, c, size, life);
        }
    }

    fn say(&mut self, text: &str, sc: &Scene) {
        let mut s = text.to_string();
        let mind = sc.me.and_then(|r| self.get(r)).and_then(|id| self.objs[id as usize].mind.as_ref());
        if let (Some(m), Some(e)) = (mind, items()[sc.item as usize].extra) {
            // {name} stands for one of its numbers.
            for (n, name) in e.nums.iter().enumerate().take(NUMBERS) {
                let v = m.nums[n];
                s = s.replace(&format!("{{{name}}}"), &if v.fract() == 0.0 { format!("{v:.0}") } else { format!("{v:.1}") });
            }
        }
        self.words.retain(|w| w.who.is_none() || w.who != sc.me);
        if self.words.len() < 60 {
            let left = 1.3 + s.chars().count() as f32 * 0.06;
            self.words.push(Word { who: sc.me, at: sc.at, up: reach(sc.half, sc.rot, v2(0.0, -1.0)), text: s, left });
        }
    }
}

/// How far a box of this half size reaches in a direction.
fn reach(half: V2, rot: Rot, d: V2) -> f32 {
    let q = rot.inv_mul(d);
    q.x.abs() * half.x + q.y.abs() * half.y
}
