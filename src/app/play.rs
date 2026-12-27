//! One running sandbox: the world, the camera, and everything the player's hand is doing.

use super::icons::Icon;
use super::ui::Ui;
use super::{Ask, Input, Key};
use crate::art::folk::{face, part::*};
use crate::audio::Sfx;
use crate::game::catalog::*;
use crate::game::draw::{Frame, Painter};
use crate::game::folk::{grip_of, Order};
use crate::game::fx::BitK;
use crate::game::*;
use crate::gfx::backdrop::Backdrop;
use crate::gfx::canvas::Canvas;
use crate::gfx::pix::*;
use crate::gfx::view::*;
use crate::math::*;
use crate::phys::NONE;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    Hand,
    Rope,
    Rod,
    Spring,
    Weld,
    Hinge,
    Wire,
    Cut,
    Fire,
    Water,
    Zap,
    Broom,
}

pub struct ToolInfo {
    pub tool: Tool,
    pub icon: Icon,
    pub name: &'static str,
    pub desc: &'static str,
    pub key: &'static str,
    pub code: Key,
}

const fn t(tool: Tool, icon: Icon, name: &'static str, desc: &'static str, key: &'static str, code: Key) -> ToolInfo {
    ToolInfo { tool, icon, name, desc, key, code }
}

pub static BELT: [ToolInfo; 12] = [
    t(Tool::Hand, Icon::Hand, "Hand", "Drag things around. A and D turn whatever you hold.", "1", Key::N1),
    t(Tool::Rope, Icon::Rope, "Rope", "Drag from one thing to another. Let go over nothing to hang it in mid-air.", "2", Key::N2),
    t(Tool::Rod, Icon::Rod, "Rod", "Keeps two things exactly this far apart.", "3", Key::N3),
    t(Tool::Spring, Icon::Spring, "Spring", "Stretches, and pulls back.", "4", Key::N4),
    t(Tool::Weld, Icon::Weld, "Weld", "Click where two things overlap to fuse them, or drag from one to the other.", "5", Key::N5),
    t(Tool::Hinge, Icon::Hinge, "Hinge", "Like a weld, but it still turns. Over a single thing it nails it to the air.", "6", Key::N6),
    t(Tool::Wire, Icon::Wire, "Signal wire", "Drag from a battery, button or sensor to a machine.", "7", Key::N7),
    t(Tool::Cut, Icon::Cut, "Shears", "Draw a line. Whatever it crosses comes apart.", "8", Key::N8),
    t(Tool::Fire, Icon::Fire, "Match", "Hold it on something until it burns.", "9", Key::N9),
    t(Tool::Water, Icon::Drop, "Water", "Puts out fires. Heads, too.", "0", Key::N0),
    t(Tool::Zap, Icon::Zap, "Spark", "Lightning from your fingertip.", "-", Key::Minus),
    t(Tool::Broom, Icon::Broom, "Broom", "Sweeps away whatever you drag it over.", "=", Key::Equals),
];

impl Tool {
    pub fn tie(self) -> Option<Tie> {
        Some(match self {
            Tool::Rope => Tie::Rope,
            Tool::Rod => Tie::Rod,
            Tool::Spring => Tie::Spring,
            Tool::Weld => Tie::Weld,
            Tool::Hinge => Tie::Hinge,
            Tool::Wire => Tie::Wire,
            _ => return None,
        })
    }
}

/// A copied or kept contraption.
pub struct Clip {
    pub name: String,
    /// Name of the mod it came with. Empty for the player's own.
    pub from: String,
    data: Vec<u8>,
    pub pic: Sprite,
    /// Where its middle was in the world it came from.
    mid: V2,
}

impl Clip {
    pub fn take(g: &Game, ids: &[Id], name: String) -> Option<Clip> {
        let (pic, mid) = portrait(g, ids)?;
        Some(Clip { name, from: String::new(), data: g.pack(ids), pic, mid })
    }

    pub fn bytes(&self) -> Vec<u8> {
        let mut v = b"KEEP".to_vec();
        v.extend(self.mid.x.to_le_bytes());
        v.extend(self.mid.y.to_le_bytes());
        v.extend(&self.data);
        v
    }

    /// Rebuild from a file. `bench` is an empty world to put it together in.
    pub fn load(file: &[u8], name: String, bench: &mut Game) -> Option<Clip> {
        if file.get(..4)? != b"KEEP" {
            return None;
        }
        let f = |i: usize| Some(f32::from_le_bytes(file.get(i..i + 4)?.try_into().ok()?)).filter(|x| x.is_finite());
        let mid = v2(f(4)?, f(8)?);
        let data = file[12..].to_vec();
        bench.clear();
        let ids = bench.unpack(&data, bench.map.bounds * 0.5 - mid)?;
        let (pic, _) = portrait(bench, &ids)?;
        bench.clear();
        Some(Clip { name, from: String::new(), data, pic, mid })
    }
}

/// What a click on an empty spot puts down.
#[derive(Clone)]
pub enum Pick {
    Item(u16),
    Clip(Arc<Clip>),
}

impl Pick {
    pub fn pic(&self) -> &Sprite {
        match self {
            Pick::Item(i) => picture(*i),
            Pick::Clip(c) => &c.pic,
        }
    }
    pub fn name(&self) -> &str {
        match self {
            Pick::Item(i) => items()[*i as usize].name,
            Pick::Clip(c) => &c.name,
        }
    }
    pub fn same(&self, o: &Pick) -> bool {
        match (self, o) {
            (Pick::Item(a), Pick::Item(b)) => a == b,
            (Pick::Clip(a), Pick::Clip(b)) => Arc::ptr_eq(a, b),
            _ => false,
        }
    }
}

/// Something the player did that can be taken back.
enum Deed {
    Made(Vec<Ref>, String),
    Tied(Tie, Id, Id, u32),
    Gone(Vec<u8>, String),
    Poured(u32, &'static str),
}

/// One end of a rope that is still being drawn.
#[derive(Clone, Copy)]
struct Anchor {
    who: Option<Ref>,
    local: V2,
    at: V2,
}

#[derive(Clone, Copy, Debug)]
pub struct Menu {
    pub at: (i32, i32),
    pub who: Option<Ref>,
    /// A rope or wire: its joint's generation and both ends.
    pub link: Option<(Tie, u32, Id, Id)>,
    pub born: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cmd {
    Use,
    Freeze,
    FreezeAll,
    /// Collision and weight on or off.
    Ghost,
    Float,
    /// Fill it with this liquid.
    Fill(u16),
    Flip,
    Copy,
    Keep,
    Give,
    Drop,
    Left,
    Right,
    Stay,
    Sit,
    Limp,
    Mend,
    Untie,
    Ignite,
    Follow,
    Delete,
    Snip,
}

/// Things the player has tried, for the first hints.
pub mod did {
    pub const CHOSE: u32 = 1;
    pub const PLACED: u32 = 2;
    pub const DRAGGED: u32 = 4;
    pub const GAVE: u32 = 8;
    pub const USED: u32 = 16;
    pub const MENU: u32 = 32;
    pub const TURNED: u32 = 64;
}

pub struct Play {
    pub g: Game,
    pub map: usize,
    back: Backdrop,
    view: View,
    pt: Painter,
    /// Middle of the picture, in the world.
    pub at: V2,
    /// Window pixels per world pixel now, and where it is heading.
    pub zoom: f32,
    pub level: f32,
    /// Rows of world to show at first, whatever the size of the window.
    pub tall: f32,
    /// Keep this world point under that window pixel while zooming.
    pivot: Option<(V2, V2)>,
    glide: V2,
    win: V2,
    pub paused: bool,
    pub slow: bool,
    once: bool,
    acc: f32,
    clock: f32,
    pub tool: Tool,
    pub pick: Option<Pick>,
    pub last: Option<Pick>,
    /// Beads a tick that come out when pouring.
    pub flow: f32,
    /// Number of the pour that is going on.
    stroke: u32,
    pub flip: bool,
    ghost: Option<Sprite>,
    from: Option<Anchor>,
    busy: f32,
    held_for: f32,
    /// For how long the thing in hand has been turning.
    turning: f32,
    /// A and D, if they have turned something and are still down.
    spent: [bool; 2],
    pub hover: Option<Id>,
    using: Option<Ref>,
    pan: Option<(V2, bool)>,
    pub menu: Option<Menu>,
    deeds: Vec<Deed>,
    pub follow: Option<Ref>,
    slash: Option<(V2, V2, f32)>,
    pub did: u32,
    /// Speed figures: microseconds for the last frame's ticks and drawing.
    pub step_us: f32,
    pub draw_us: f32,
}

impl Play {
    pub fn new(map: usize) -> Play {
        Play::with(Game::new(maps::map(map)), map)
    }

    /// Go to a place and find it furnished.
    pub fn visit(map: usize, number: u32) -> Play {
        let mut p = Play::with(Game::new(maps::map_no(map, number)), map);
        p.g.furnish();
        p
    }

    pub fn with(g: Game, map: usize) -> Play {
        let back = (g.map.back)(g.map.horizon);
        let at = g.map.start;
        Play {
            g,
            map,
            back,
            view: View::default(),
            pt: Painter::default(),
            at,
            zoom: 0.0,
            level: 0.0,
            tall: 360.0,
            pivot: None,
            glide: V2::ZERO,
            win: v2(1280.0, 720.0),
            paused: false,
            slow: false,
            once: false,
            acc: 0.0,
            clock: 0.0,
            tool: Tool::Hand,
            pick: None,
            last: None,
            flow: 4.0,
            stroke: 0,
            flip: false,
            ghost: None,
            from: None,
            busy: 0.0,
            held_for: 0.0,
            turning: 0.0,
            spent: [false; 2],
            hover: None,
            using: None,
            pan: None,
            menu: None,
            deeds: Vec::new(),
            follow: None,
            slash: None,
            did: 0,
            step_us: 0.0,
            draw_us: 0.0,
        }
    }

    /// Go on where somebody else left off in the same place.
    pub fn succeed(&mut self, old: &Play) {
        (self.at, self.zoom, self.level, self.tall, self.win) = (old.at, old.zoom, old.level, old.tall, old.win);
        (self.paused, self.slow, self.tool, self.flow, self.flip) = (old.paused, old.slow, old.tool, old.flow, old.flip);
        (self.did, self.clock) = (old.did, old.clock);
    }

    // ---- camera -------------------------------------------------------------------------

    pub fn to_world(&self, px: V2) -> V2 {
        self.at + (px - self.win * 0.5) / self.zoom.max(0.01)
    }
    pub fn to_window(&self, p: V2) -> V2 {
        (p - self.at) * self.zoom + self.win * 0.5
    }
    /// Half of what is visible, in world pixels.
    pub fn half(&self) -> V2 {
        self.win * (0.5 / self.zoom.max(0.01))
    }

    fn levels(&self) -> (f32, f32) {
        // Never draw more than about 1080 rows of world, however big the window is.
        let low = (self.win.y / 1080.0).ceil().max(1.0);
        (low, (self.win.y / 100.0).floor().max(low + 1.0))
    }

    /// Follow, glide, zoom and stay inside the map.
    fn look(&mut self, w: usize, h: usize, dt: f32) {
        self.win = v2(w as f32, h as f32);
        let (low, high) = self.levels();
        if self.level == 0.0 {
            self.level = (self.win.y / self.tall).round().clamp(low, high);
            self.zoom = self.level;
        }
        self.level = self.level.clamp(low, high);
        if let Some(r) = self.follow {
            match self.g.get(r) {
                Some(id) => {
                    let p = self.g.phys.bodies[id as usize].pos;
                    self.at = self.at.lerp(p, 1.0 - (-dt * 7.0).exp());
                }
                None => self.follow = None,
            }
        }
        self.at += self.glide * dt;
        let gap = (self.level / self.zoom).ln();
        if gap.abs() < 0.004 {
            self.zoom = self.level;
        } else {
            self.zoom *= (gap * (1.0 - (-dt * 18.0).exp())).exp();
        }
        if let Some((p, px)) = self.pivot {
            self.at = p - (px - self.win * 0.5) / self.zoom;
            if self.zoom == self.level {
                self.pivot = None;
            }
        }
        let (half, b) = (self.half(), self.g.map.bounds);
        let keep = |x: f32, h: f32, b: f32| if b > h * 2.0 { x.clamp(h, b - h) } else { b * 0.5 };
        self.at = v2(keep(self.at.x, half.x, b.x), keep(self.at.y, half.y, b.y));
    }

    fn zoom_by(&mut self, clicks: i32, px: V2) {
        let (low, high) = self.levels();
        let old = self.level;
        for _ in 0..clicks.abs().min(6) {
            // Single steps close in are tiny, so skip a few when far zoomed.
            let step = (self.level / 5.0).floor().max(1.0);
            self.level = (self.level + step * clicks.signum() as f32).clamp(low, high);
        }
        if self.level != old {
            self.pivot = Some((self.to_world(px), px));
        }
    }

    /// Look around while somebody else has the pointer and the keys. `free`: the pointer is over the
    /// world.
    pub fn steer(&mut self, inp: &Input, wheel: &mut i32, keys: bool, free: bool, dt: f32) {
        if free && *wheel != 0 {
            self.zoom_by(*wheel, inp.at);
            *wheel = 0;
        }
        if free && (inp.rhit || inp.mhit) {
            self.pan = Some((inp.at, true));
        }
        if keys && !inp.down(Key::Ctrl) {
            let on = |a: Key, b: Key| (inp.down(a) || inp.down(b)) as i32 as f32;
            let dir = v2(on(Key::D, Key::Right) - on(Key::A, Key::Left), on(Key::S, Key::Down) - on(Key::W, Key::Up));
            if dir != V2::ZERO {
                self.pivot = None;
                self.at += dir.norm() * (self.win.y / self.zoom.max(0.01) * if inp.down(Key::Shift) { 3.2 } else { 1.4 } * dt);
            }
        }
    }

    /// Drag the world along with the pointer.
    pub fn push(&mut self, by: V2) {
        self.pivot = None;
        self.at -= by / self.zoom.max(0.01);
    }

    // ---- time ---------------------------------------------------------------------------

    /// Run as many ticks as `dt` seconds call for.
    pub fn advance(&mut self, dt: f32, run: bool) {
        let t0 = crate::jobs::now_us();
        self.clock += dt;
        if let Some(s) = &mut self.slash {
            s.2 -= dt * 5.0;
            if s.2 <= 0.0 {
                self.slash = None;
            }
        }
        if std::mem::take(&mut self.once) {
            self.g.step();
        } else if run && !self.paused {
            self.acc += dt * if self.slow { 0.18 } else { 1.0 };
            let mut n = 0;
            while self.acc >= DT && n < 5 {
                self.g.step();
                self.acc -= DT;
                n += 1;
            }
            // Falling behind: let the world slow down instead of piling up work.
            self.acc = self.acc.min(DT);
        }
        self.step_us += ((crate::jobs::now_us() - t0) as f32 - self.step_us) * 0.1;
    }

    /// Carry whatever is held while time stands still.
    fn carry(&mut self, p: V2, turn: f32, dt: f32) {
        let Some(gr) = &self.g.grab else { return };
        let (id, local) = (gr.body, gr.local);
        let held = self.g.phys.to_world(id, local);
        let shift = p - held;
        let a = turn * dt;
        if shift.len2() < 0.01 && a == 0.0 {
            return;
        }
        let rot = Rot::new(a);
        for b in self.g.phys.cluster(id) {
            let b0 = &self.g.phys.bodies[b as usize];
            let (q, ang) = (p + rot.mul(b0.pos - held), b0.ang + a);
            self.g.phys.place(b, q, ang);
            self.g.phys.bodies[b as usize].vel = V2::ZERO;
            self.g.phys.bodies[b as usize].w = 0.0;
        }
        if a != 0.0 {
            if let Some(gr) = &mut self.g.grab {
                gr.hold = None;
            }
            self.g.brace();
        }
    }

    // ---- doing things -------------------------------------------------------------------

    pub fn choose(&mut self, p: Option<Pick>) {
        self.ghost = None;
        if let Some(p) = &p {
            self.last = Some(p.clone());
            self.did |= did::CHOSE;
        }
        self.pick = p;
        self.tool = Tool::Hand;
        self.from = None;
    }

    pub fn equip(&mut self, t: Tool) {
        self.choose(None);
        self.tool = t;
        self.drop_grab();
    }

    fn note(&mut self, d: Deed) {
        self.deeds.push(d);
        let mut bytes = 0;
        let keep = self.deeds.iter().rev().take(80).take_while(|d| {
            bytes += if let Deed::Gone(b, _) = d { b.len() } else { 0 };
            bytes < 48 << 20
        });
        let n = keep.count().max(1);
        self.deeds.drain(..self.deeds.len() - n);
    }

    pub fn can_undo(&self) -> bool {
        !self.deeds.is_empty()
    }

    /// Take back the latest deed that still means anything.
    pub fn undo(&mut self) -> Option<String> {
        while let Some(d) = self.deeds.pop() {
            match d {
                Deed::Made(refs, name) => {
                    let mut live: Vec<Id> = refs.iter().filter_map(|&r| self.g.get(r)).collect();
                    live.extend(refs.iter().flat_map(|&r| self.g.grown_from(r)));
                    if live.is_empty() {
                        continue;
                    }
                    self.wipe(&live);
                    return Some(format!("Took back: {name}"));
                }
                Deed::Tied(tie, a, b, jgen) => {
                    let k = self.g.links.iter().position(|l| l.tie == tie && l.a == a && l.b == b && (tie == Tie::Wire || l.jgen == jgen));
                    let Some(k) = k else { continue };
                    self.g.untie(k);
                    return Some("Untied it again".into());
                }
                Deed::Poured(stroke, name) => {
                    if self.g.unpour(stroke) {
                        return Some(format!("Took back: {name}"));
                    }
                }
                Deed::Gone(data, name) => {
                    let wet = self.g.fluid.beads.len();
                    if self.g.restore(&data).is_some_and(|v| !v.is_empty()) || self.g.fluid.beads.len() > wet {
                        return Some(format!("Brought back: {name}"));
                    }
                }
            }
        }
        None
    }

    /// Remove objects with a bit of dust.
    fn wipe(&mut self, ids: &[Id]) {
        for &id in ids {
            if self.g.objs[id as usize].real() {
                let p = self.g.phys.bodies[id as usize].pos;
                let n = if ids.len() > 60 { 1 } else { 4 };
                self.g.spray(BitK::Dust, p, v2(0.0, -8.0), 34.0, n, 0xd8cbb8, 0.7);
                self.g.kill(id);
            }
        }
    }

    /// The liquid in hand, if there is one.
    pub fn pouring(&self) -> Option<u16> {
        match self.pick {
            Some(Pick::Item(i)) => match items()[i as usize].act {
                Act::Liquid(k) => Some(k),
                _ => None,
            },
            _ => None,
        }
    }

    /// One tick of pouring.
    fn pour(&mut self, k: u16, p: V2, asks: &mut Vec<Ask>) {
        // On top of what already lies there rather than inside of it, however deep that is.
        let mut q = p;
        while q.y > 6.0 {
            if self.g.fluid.at(q).is_none_or(|i| self.g.fluid.beads[i].v.y > 45.0) {
                break;
            }
            q.y -= 3.0;
        }
        // Whatever finds no room there starts a bit further up, so that all of it comes out.
        let mut left = self.flow;
        for _ in 0..12 {
            left -= self.g.stream(k, q, v2(0.0, 1.0), left, self.stroke) as f32;
            q.y -= 8.0;
            if left < 1.0 || q.y < 6.0 || self.g.land.solid(q.x as i32, q.y as i32) || self.g.phys.solid_at(q) {
                break;
            }
        }
        asks.push(Ask::Hum(Sfx::Pour));
    }

    pub fn name_of(&self, id: Id) -> String {
        if let Some((f, part)) = self.g.limb(id) {
            let k = &self.g.folks[f];
            return if k.has(part) { k.species().name.into() } else { format!("Loose {}", NAMES[part]) };
        }
        let o = &self.g.objs[id as usize];
        match o.kind {
            Kind::Item(i) => items()[i as usize].name.into(),
            Kind::Part => "Loose piece".into(),
            _ => format!("Bit of {}", o.main.info().name),
        }
    }

    pub fn erase(&mut self, id: Id) {
        let all = self.g.family(id);
        let name = self.name_of(id);
        let data = self.g.pack(&all);
        self.note(Deed::Gone(data, name));
        self.wipe(&all);
    }

    pub fn sweep(&mut self) -> usize {
        let all: Vec<Id> = self.g.ids().collect();
        if !all.is_empty() || !self.g.fluid.is_empty() {
            let data = self.g.pack_all();
            self.note(Deed::Gone(data, "everything".into()));
            self.wipe(&all);
            self.g.clear();
        }
        all.len()
    }

    /// Everything connected to an object, ropes and all.
    fn whole(&self, id: Id) -> Vec<Id> {
        let mut all = self.g.phys.cluster(id);
        // Wires don't pull on anything, but they belong to the machine.
        loop {
            let n = all.len();
            for l in &self.g.links {
                if l.tie == Tie::Wire {
                    for (x, y) in [(l.a, l.b), (l.b, l.a)] {
                        if all.contains(&x) && !all.contains(&y) {
                            all.extend(self.g.phys.cluster(y));
                        }
                    }
                }
            }
            all.sort_unstable();
            all.dedup();
            if all.len() == n {
                break;
            }
        }
        all.retain(|&i| self.g.objs[i as usize].real());
        all
    }

    pub fn clip(&self, id: Id) -> Option<Clip> {
        let all = self.whole(id);
        let name = if all.len() == self.g.family(id).len() { self.name_of(id) } else { "Contraption".into() };
        Clip::take(&self.g, &all, name)
    }

    /// Put the chosen thing into the world. If the spot is inside the ground it goes on top.
    pub fn place(&mut self, p: V2, hold: bool) {
        let Some(pick) = self.pick.clone().or_else(|| self.last.clone()) else { return };
        if let Pick::Item(i) = pick {
            if let Act::Liquid(k) = items()[i as usize].act {
                // A bucketful at once.
                self.stroke = self.g.fresh();
                if self.g.pour(k, p, V2::ZERO, 20.0, 60, self.stroke) > 0 {
                    self.note(Deed::Poured(self.stroke, items()[i as usize].name));
                }
                return;
            }
        }
        let (w, h) = (pick.pic().w as f32, pick.pic().h as f32);
        let foot = h * 0.5 - if matches!(&pick, Pick::Item(i) if matches!(items()[*i as usize].act, Act::Folk(_))) { 4.0 } else { 0.0 };
        let mut q = p;
        let inside = |q: V2| [-0.3, 0.0, 0.3].iter().any(|k| self.g.land.solid((q.x + w * k) as i32, (q.y + foot - 1.0) as i32));
        let mut n = 0;
        while inside(q) && n < 700 {
            q.y -= 1.0;
            n += 1;
        }
        let ids = match &pick {
            Pick::Item(i) => self.g.spawn(*i, q, self.flip),
            Pick::Clip(c) => {
                let ids = self.g.unpack(&c.data, q - c.mid).unwrap_or_default();
                if self.flip {
                    self.g.mirror(&ids, q.x);
                }
                ids
            }
        };
        if ids.is_empty() {
            return;
        }
        for _ in 0..7 {
            let o = v2(self.g.rng.sf() * w * 0.4, self.g.rng.sf() * h * 0.4);
            self.g.bit(BitK::Dust, q + o, o.norm() * 24.0, 0xe8dcc8, 1.0, 0.5);
        }
        let refs = ids.iter().map(|&i| self.g.handle(i)).collect();
        self.note(Deed::Made(refs, pick.name().to_string()));
        self.did |= did::PLACED;
        if hold {
            let near = self.g.pick_if(p, 6.0, |i| ids.contains(&i)).unwrap_or(ids[0]);
            self.g.grab_at(near, p);
            self.held_for = 0.0;
        }
    }

    pub fn drop_grab(&mut self) {
        self.g.let_go();
        self.held_for = 0.0;
    }

    /// The free hand the held item would go to if it were let go now.
    fn taker(&self, p: V2) -> Option<(Id, Id)> {
        let gr = self.g.grab.as_ref()?;
        let o = &self.g.objs[gr.body as usize];
        let (gx, gy, _) = grip_of(o)?;
        if self.held_for < 0.12 || self.g.holder(gr.body).is_some() {
            return None;
        }
        let grip = self.g.from_px(gr.body, o.pt((gx, gy)));
        // Whoever it is being offered to takes it from further away, too.
        let far: f32 = if gr.lent.is_some() { 30.0 } else { 0.0 };
        let hand = self.g.hand_near(grip, far.max(17.0)).or_else(|| self.g.hand_near(p, far.max(11.0)))?;
        Some((gr.body, hand))
    }

    fn anchor(&self, p: V2) -> Anchor {
        match self.g.pick(p, 4.0) {
            Some(id) => Anchor { who: Some(self.g.handle(id)), local: self.g.phys.to_local(id, p), at: p },
            None => Anchor { who: None, local: p, at: p },
        }
    }

    fn spot(&self, a: &Anchor) -> V2 {
        a.who.and_then(|r| self.g.get(r)).map_or(a.at, |id| self.g.phys.to_world(id, a.local))
    }

    /// Let go of the second end of a rope, weld, wire...
    fn finish_tie(&mut self, tie: Tie, a: Anchor, p: V2) -> Result<(), &'static str> {
        let ia = a.who.and_then(|r| self.g.get(r));
        if a.who.is_some() && ia.is_none() {
            return Err("It's gone");
        }
        let pa = self.spot(&a);
        let near = (p - pa).len() < 6.0;
        let mut ib = self.g.pick(p, 4.0);
        if matches!(tie, Tie::Weld | Tie::Hinge) {
            if near || ib == ia {
                // A click joins whatever lies on top of each other right there.
                let folk = ia.map_or(NONE, |i| self.g.objs[i as usize].folk);
                ib = self.g.pick_if(p, 2.0, |i| Some(i) != ia && (folk == NONE || self.g.objs[i as usize].folk != folk));
            }
        } else if near {
            return Err("Drag from one thing to another");
        } else if ia.is_some() && ia == ib {
            return Err("Both ends are on the same thing");
        }
        if ia.is_none() && ib.is_none() {
            return Err("Nothing to tie there");
        }
        let (x, y) = (ia.unwrap_or(NONE), ib.unwrap_or(NONE));
        let done = self.g.tie(tie, x, y, pa, p, false) || (tie == Tie::Wire && self.g.tie(tie, y, x, p, pa, false));
        if !done {
            return Err(if tie == Tie::Wire { "Wires run from a signal part to a machine" } else { "That doesn't hold" });
        }
        if let Some(l) = self.g.links.last() {
            let d = Deed::Tied(l.tie, l.a, l.b, l.jgen);
            self.note(d);
        }
        Ok(())
    }

    pub fn target(&self) -> Option<Id> {
        self.g.grab.as_ref().map(|g| g.body).or(self.hover)
    }

    /// Carry out a menu entry.
    pub fn obey(&mut self, c: Cmd, m: &Menu, asks: &mut Vec<Ask>) {
        if c == Cmd::Snip {
            if let Some((tie, jgen, a, b)) = m.link {
                if let Some(k) = self.g.links.iter().position(|l| l.tie == tie && l.jgen == jgen && l.a == a && l.b == b) {
                    self.g.untie(k);
                    asks.push(Ask::Sound(Sfx::Snap));
                }
            }
            return;
        }
        let Some(id) = m.who.and_then(|r| self.g.get(r)) else { return };
        let f = self.g.limb(id).map(|x| x.0);
        let order = |p: &mut Play, o: Order| {
            if let Some(f) = f {
                p.g.folks[f].order = o;
                p.g.phys.wake(id);
            }
        };
        match c {
            Cmd::Use => {
                self.g.activate(id, true);
                self.g.activate(id, false);
            }
            Cmd::Freeze => {
                let on = !self.g.phys.bodies[id as usize].pinned;
                self.g.freeze(id, on);
            }
            Cmd::FreezeAll => {
                let on = !self.g.phys.bodies[id as usize].pinned;
                for i in self.g.unit(id) {
                    self.g.phys.set_pinned(i, on);
                }
                self.g.freeze(id, on);
            }
            Cmd::Ghost => {
                let on = !self.g.phys.bodies[id as usize].ghost;
                self.g.set_ghost(id, on);
                asks.push(Ask::Sound(Sfx::Pin));
                asks.push(Ask::Say(format!("{}: collision {}", self.name_of(id), if on { "off" } else { "on" })));
            }
            Cmd::Float => {
                let on = !self.g.objs[id as usize].weightless;
                self.g.set_weightless(id, on);
                asks.push(Ask::Sound(Sfx::Pin));
                asks.push(Ask::Say(format!("{}: weight {}", self.name_of(id), if on { "off" } else { "on" })));
            }
            Cmd::Fill(k) => {
                self.g.objs[id as usize].fill = k;
                self.g.show_fill(id);
                self.g.phys.wake(id);
                asks.push(Ask::Sound(Sfx::Drip));
            }
            Cmd::Flip => self.g.flip(id),
            Cmd::Copy => {
                if let Some(c) = self.clip(id) {
                    asks.push(Ask::Say(format!("Copied: {}", c.name)));
                    self.choose(Some(Pick::Clip(Arc::new(c))));
                }
            }
            Cmd::Keep => {
                if let Some(c) = self.clip(id) {
                    asks.push(Ask::Keep(c));
                }
            }
            Cmd::Give => {
                let p = self.g.phys.bodies[id as usize].pos;
                match self.g.hand_near(p, 260.0) {
                    Some(h) if self.g.give(id, h) => self.did |= did::GAVE,
                    _ => asks.push(Ask::Nope("Nobody nearby has a free hand".into())),
                }
            }
            Cmd::Drop => {
                if let Some(f) = f {
                    self.g.drop_held(f);
                }
            }
            Cmd::Left => order(self, Order::Walk(-1)),
            Cmd::Right => order(self, Order::Walk(1)),
            Cmd::Stay => order(self, Order::Idle),
            Cmd::Sit => order(self, Order::Sit),
            Cmd::Limp => order(self, Order::Limp),
            Cmd::Mend => {
                if let Some(f) = f {
                    self.g.mend(f);
                    asks.push(Ask::Sound(Sfx::Connect));
                }
            }
            Cmd::Untie => {
                let n: usize = self.g.unit(id).into_iter().map(|i| self.g.untie_all(i)).sum();
                asks.push(if n > 0 { Ask::Sound(Sfx::Snap) } else { Ask::Nope("Nothing is tied to it".into()) });
            }
            Cmd::Ignite => {
                if !self.g.ignite(id) {
                    asks.push(Ask::Nope("That won't burn".into()));
                }
            }
            Cmd::Follow => self.follow = if self.follow.is_some() { None } else { Some(self.g.handle(id)) },
            Cmd::Delete => {
                self.erase(id);
                asks.push(Ask::Sound(Sfx::Erase));
            }
            Cmd::Snip => {}
        }
    }

    // ---- one frame of input -------------------------------------------------------------

    /// `full` is false on the title screen, where only the hand works.
    pub fn control(&mut self, ui: &mut Ui, inp: &Input, full: bool, w: usize, h: usize, asks: &mut Vec<Ask>) {
        let dt = ui.dt;
        self.look(w, h, dt);
        let free = !ui.over && !ui.mute;
        let hands = ui.focus == 0 && !ui.mute;
        let keys = full && hands;
        self.g.keys = 0;
        if keys && !inp.down(Key::Ctrl) {
            for (i, k) in [Key::J, Key::K, Key::L, Key::U, Key::I, Key::O].into_iter().enumerate() {
                self.g.keys |= (inp.down(k) as u8) << i;
            }
        }

        // A and D turn whatever is in hand. Once it is gone, a key that is still down from that
        // doesn't suddenly move the camera.
        let held = self.g.grab.is_some();
        for (s, k) in self.spent.iter_mut().zip([Key::A, Key::D]) {
            *s = inp.down(k) && (*s || held);
        }
        let way = if held && hands {
            let on = |a: Key, b: Key| (inp.down(a) || inp.down(b)) as i32 as f32;
            on(Key::D, Key::E) - on(Key::A, Key::Q)
        } else {
            0.0
        };
        self.turning = if way == 0.0 { 0.0 } else { self.turning + dt };
        let turn = way * tools::turning(self.turning);

        // Camera.
        let dir = if keys {
            let [a, d] = [(Key::A, 0), (Key::D, 1)].map(|(k, i)| inp.down(k) && !self.spent[i]);
            let on = |a: bool, b: Key| (a || inp.down(b)) as i32 as f32;
            v2(on(d, Key::Right) - on(a, Key::Left), on(inp.down(Key::S), Key::Down) - on(inp.down(Key::W), Key::Up))
        } else {
            V2::ZERO
        };
        if dir != V2::ZERO {
            self.follow = None;
            self.pivot = None;
        }
        let speed = self.win.y / self.zoom * if inp.down(Key::Shift) { 3.2 } else { 1.4 };
        self.glide = self.glide.lerp(dir.norm() * speed, 1.0 - (-dt * 14.0).exp());
        if full && free && ui.wheel != 0 {
            self.zoom_by(ui.wheel, inp.at);
            ui.wheel = 0;
        }
        if full && (inp.rhit || inp.mhit) && free {
            self.pan = Some((inp.at, inp.mhit));
        }
        if let Some((start, moved)) = &mut self.pan {
            if (inp.at - *start).len() > 5.0 {
                *moved = true;
            }
            let moved = *moved;
            if moved {
                self.at -= inp.moved / self.zoom;
                self.follow = None;
                self.pivot = None;
            }
            if !inp.right && !inp.mid {
                self.pan = None;
                if !moved && inp.rup {
                    self.open_menu(ui, inp);
                }
            }
        }

        let p = self.to_world(inp.at);
        self.g.cursor = p;
        self.hover = if self.g.grab.is_some() || !free || self.pan.is_some_and(|q| q.1) { None } else { self.g.pick(p, 3.0) };

        if keys {
            self.keyboard(inp, p, asks);
        }

        if ui.hit && free {
            ui.hit = false;
            ui.focus = 0;
            self.press(p, asks);
        }
        if ui.down {
            self.hold(p, dt, asks);
        }
        if let Some(g) = &mut self.g.grab {
            g.target = p;
            g.turn = turn;
            self.held_for += dt;
            if self.held_for > 0.35 {
                self.did |= did::DRAGGED;
            }
            if self.turning > 0.3 {
                self.did |= did::TURNED;
            }
        }
        if self.paused {
            self.carry(p, turn, dt);
        }
        if ui.up {
            self.release(p, asks);
        }
    }

    fn open_menu(&mut self, ui: &Ui, inp: &Input) {
        let p = self.to_world(inp.at);
        let m = |who, link| Some(Menu { at: ui.m, who, link, born: ui.t });
        if let Some(id) = self.g.pick(p, 3.0) {
            self.menu = m(Some(self.g.handle(id)), None);
        } else if let Some(k) = self.g.link_at(p, 6.0) {
            let l = &self.g.links[k];
            self.menu = m(None, Some((l.tie, l.jgen, l.a, l.b)));
        } else if self.pick.is_some() || self.tool != Tool::Hand {
            self.choose(None);
            return;
        } else {
            return;
        }
        self.did |= did::MENU;
    }

    fn keyboard(&mut self, inp: &Input, p: V2, asks: &mut Vec<Ask>) {
        if !inp.down(Key::Ctrl) {
            for t in &BELT {
                if inp.hit(t.code) {
                    self.equip(t.tool);
                    asks.push(Ask::Sound(Sfx::Tap));
                }
            }
        }
        if inp.hit(Key::Space) {
            self.pause(asks);
        }
        if inp.hit(Key::T) {
            self.slow = !self.slow;
            asks.push(Ask::Sound(if self.slow { Sfx::Slow } else { Sfx::Fast }));
        }
        if inp.hit(Key::Dot) {
            self.paused = true;
            self.once = true;
        }
        if inp.hit(Key::Z) {
            match self.undo() {
                Some(s) => asks.extend([Ask::Sound(Sfx::Undo), Ask::Say(s)]),
                None => asks.push(Ask::Nope("Nothing to undo".into())),
            }
        }
        let on = self.target();
        if inp.hit(Key::F) {
            if let Some(id) = on {
                self.g.activate(id, true);
                self.using = Some(self.g.handle(id));
                self.did |= did::USED;
            }
        }
        if inp.up(Key::F) {
            if let Some(id) = self.using.take().and_then(|r| self.g.get(r)) {
                self.g.activate(id, false);
            }
        }
        if inp.hit(Key::R) {
            match on {
                Some(id) => self.g.flip(id),
                None => {
                    self.flip = !self.flip;
                    self.ghost = None;
                    asks.push(Ask::Sound(Sfx::Tap));
                }
            }
        }
        if inp.hit(Key::X) || inp.hit(Key::Delete) {
            if let Some(id) = on {
                self.erase(id);
                asks.push(Ask::Sound(Sfx::Erase));
            }
        }
        if inp.hit(Key::G) {
            if let Some(id) = on {
                let m = Menu { at: (0, 0), who: Some(self.g.handle(id)), link: None, born: 0.0 };
                self.obey(if inp.down(Key::Shift) { Cmd::FreezeAll } else { Cmd::Freeze }, &m, asks);
            }
        }
        for (key, cmd) in [(Key::N, Cmd::Ghost), (Key::B, Cmd::Float)] {
            if let Some(id) = on.filter(|_| inp.hit(key)) {
                let m = Menu { at: (0, 0), who: Some(self.g.handle(id)), link: None, born: 0.0 };
                self.obey(cmd, &m, asks);
            }
        }
        if inp.hit(Key::C) {
            if let Some(id) = on {
                let m = Menu { at: (0, 0), who: Some(self.g.handle(id)), link: None, born: 0.0 };
                self.drop_grab();
                self.obey(Cmd::Copy, &m, asks);
            }
        }
        if inp.hit(Key::Q) && self.g.grab.is_none() {
            if self.last.is_some() {
                self.place(p, false);
                asks.push(Ask::Sound(Sfx::Spawn));
            } else {
                asks.push(Ask::Nope("Choose something from the stall first".into()));
            }
        }
    }

    pub fn pause(&mut self, asks: &mut Vec<Ask>) {
        self.paused = !self.paused;
        asks.push(Ask::Sound(if self.paused { Sfx::Slow } else { Sfx::Fast }));
    }

    fn press(&mut self, p: V2, asks: &mut Vec<Ask>) {
        self.busy = 0.0;
        match self.tool {
            Tool::Hand => {
                if let Some(k) = self.pouring() {
                    self.stroke = self.g.fresh();
                    self.note(Deed::Poured(self.stroke, liquid::liquids()[k as usize].name));
                    self.did |= did::PLACED;
                    self.busy = 1.0;
                } else if let Some(id) = self.hover {
                    self.g.grab_at(id, p);
                    self.held_for = 0.0;
                } else if self.pick.is_some() {
                    self.place(p, true);
                    asks.push(Ask::Sound(Sfx::Spawn));
                }
            }
            Tool::Cut => self.from = Some(Anchor { who: None, local: p, at: p }),
            Tool::Water => {
                self.stroke = self.g.fresh();
                self.note(Deed::Poured(self.stroke, "Water"));
                self.busy = 1.0;
            }
            t if t.tie().is_some() => self.from = Some(self.anchor(p)),
            _ => self.busy = 1.0,
        }
    }

    /// Tools that keep working while the button is down.
    fn hold(&mut self, p: V2, dt: f32, asks: &mut Vec<Ask>) {
        if self.busy <= 0.0 {
            return;
        }
        self.busy += dt * 60.0;
        while self.busy >= 2.0 {
            self.busy -= 1.0;
            match self.tool {
                Tool::Fire => self.g.kindle(p),
                Tool::Water => self.pour(liquid::K_WATER, p, asks),
                Tool::Hand => match self.pouring() {
                    Some(k) => self.pour(k, p, asks),
                    None => return,
                },
                Tool::Zap => {
                    if self.g.rng.chance(0.16) {
                        self.g.spark(p);
                    }
                }
                Tool::Broom => {
                    if self.g.wipe(p, 13.0) > 0 {
                        asks.push(Ask::Hum(Sfx::Pour));
                    }
                    if let Some(id) = self.g.pick(p, 4.0) {
                        self.erase(id);
                        asks.push(Ask::Sound(Sfx::Erase));
                    }
                    return;
                }
                _ => {}
            }
        }
    }

    fn release(&mut self, p: V2, asks: &mut Vec<Ask>) {
        self.busy = 0.0;
        if let Some(a) = self.from.take() {
            if let Some(tie) = self.tool.tie() {
                if let Err(why) = self.finish_tie(tie, a, p) {
                    asks.push(Ask::Nope(why.into()));
                }
            } else if (p - a.at).len() > 3.0 {
                self.g.slice(a.at, p);
                self.g.settle();
                self.slash = Some((a.at, p, 1.0));
            }
        }
        if let Some((item, hand)) = self.taker(p) {
            if self.g.give(item, hand) {
                self.did |= did::GAVE;
            }
        }
        self.drop_grab();
    }

    /// Forget half-finished gestures, for when a menu opens or the window loses focus.
    pub fn relax(&mut self) {
        self.from = None;
        self.busy = 0.0;
        self.pan = None;
        self.glide = V2::ZERO;
        if let Some(id) = self.using.take().and_then(|r| self.g.get(r)) {
            self.g.activate(id, false);
        }
        self.drop_grab();
    }

    // ---- picture ------------------------------------------------------------------------

    pub fn paint(&mut self, out: &mut [u32], w: usize, h: usize, ui: &Canvas, scale: usize, previews: bool) {
        self.paint_on(Paper::Pixels(out), w, h, ui, scale, previews);
    }

    pub fn paint_on(&mut self, out: Paper, w: usize, h: usize, ui: &Canvas, scale: usize, previews: bool) {
        let t0 = crate::jobs::now_us();
        if self.level == 0.0 {
            // The first picture of a new place comes before the first look at the controls.
            self.look(w, h, 0.0);
        }
        let mut tl = self.at - self.half();
        if self.g.rules.shake && self.g.shake > 0.05 {
            let k = self.g.shake.min(14.0);
            tl += v2((self.clock * 71.0).sin() * k, (self.clock * 83.0).cos() * k * 0.8);
        }
        let cam = v2(tl.x.floor(), tl.y.floor());
        let off = (tl - cam) * self.zoom;
        let off = v2(off.x.round(), off.y.round());
        let size = ((w as f32 / self.zoom).ceil() as i32 + 2, (h as f32 / self.zoom).ceil() as i32 + 2);

        let p = self.g.cursor;
        let mut ops: Vec<Op> = Vec::new();
        let idle = self.g.grab.is_none() && self.pan.is_none();
        let ring = |p: V2, r: f32, c: u32| Op::Ring { p, r, thick: 1.5, c, fill: 1.0 };
        if previews {
            if self.ghost.is_none() && self.pick.is_some() {
                self.ghost = self.pick.as_ref().map(|k| holes(k.pic(), self.flip));
            }
            let liquid = self.pouring();
            if let Some(k) = liquid.filter(|_| idle && self.tool == Tool::Hand) {
                // How wide the stream will be.
                let c = mix(liquid::liquids()[k as usize].color, 0xffffff, 0.35);
                ops.push(ring(p, 4.0 + self.flow * 0.9, lit(c, 200)));
            }
            if let (Some(g), true) = (&self.ghost, liquid.is_none() && idle && self.hover.is_none() && self.tool == Tool::Hand) {
                let org = v2(g.w as f32, g.h as f32) * 0.5;
                ops.push(Op::Spr { s: g, p: v2(p.x.round(), p.y.round()), org, rot: Rot::new(0.0), id: id::AIR, tint: 0xfff0c8, amount: 80, glow: 110 });
            }
            if let Some(a) = &self.from {
                let q = self.spot(a);
                let (c, wide) = match self.tool {
                    Tool::Rope => (lit(0xd6b078, 160), 2),
                    Tool::Rod => (lit(0xccd1da, 160), 2),
                    Tool::Spring => (lit(0xccd1da, 160), 1),
                    Tool::Wire => (lit(0xff7a6a, 220), 1),
                    Tool::Cut => (lit(0xffffff, 255), 1),
                    _ => (lit(0xffd75e, 220), 1),
                };
                ops.push(Op::Line { a: q, b: p, c, wide });
                ops.push(ring(q, 4.0, c));
                ops.push(ring(p, 4.0, c));
            } else if self.busy > 0.0 && self.tool != Tool::Hand {
                let c = match self.tool {
                    Tool::Water => 0x9ad0f8,
                    Tool::Zap => 0xd0e4ff,
                    Tool::Broom => 0xffc0a0,
                    _ => 0xffd75e,
                };
                ops.push(ring(p, 5.0, lit(c, 200)));
            }
            if let Some((_, hand)) = self.taker(p) {
                let o = &self.g.objs[hand as usize];
                let palm = self.g.from_px(hand, v2(o.spr.w as f32 * 0.5, o.spr.h as f32 - 3.5));
                let r = 7.0 + (self.clock * 9.0).sin();
                ops.push(ring(palm, r, lit(0xffe9b0, 255)));
            }
            if let Some(gr) = &self.g.grab {
                let q = self.g.phys.to_world(gr.body, gr.local);
                if (q - p).len() > 9.0 {
                    ops.push(Op::Line { a: q, b: p, c: lit(0xf6ead0, 110), wide: 1 });
                }
                ops.push(ring(q, 2.6, lit(0xf6ead0, 200)));
            }
        }
        if let Some((a, b, k)) = self.slash {
            ops.push(Op::Line { a, b, c: lit(mix(0xffb545, 0xffffff, k), 255), wide: 1 + (k * 2.0) as i32 });
        }
        let hover = if previews { self.hover } else { None };
        let alpha = clamp01(self.acc / DT);
        let (frame, fit) = (Frame { back: &self.back, cam, alpha, hover, extra: &ops }, Fit { zoom: self.zoom, off });
        match out {
            Paper::Pixels(out) => {
                self.view.resize(size.0, size.1);
                self.g.draw(&mut self.view, &frame, &mut self.pt);
                present(out, w, h, &self.view, fit, ui, scale);
            }
            Paper::Brush(b) => self.g.show(size, &frame, &mut self.pt, &mut |s| b.paint(s, size, (w, h), fit, ui, scale)),
        }
        self.draw_us += ((crate::jobs::now_us() - t0) as f32 - self.draw_us) * 0.1;
    }

    /// A small picture of what the camera sees.
    pub fn snapshot(&mut self) -> Sprite {
        snapshot(&self.g, &self.back, self.at)
    }
}

/// Size of the pictures on map and scene cards.
pub const CARD: (i32, i32) = (148, 74);

pub fn snapshot(g: &Game, back: &Backdrop, at: V2) -> Sprite {
    const K: i32 = 4;
    let (w, h) = (CARD.0 * K, CARD.1 * K);
    let mut view = View::default();
    view.resize(w, h);
    let b = g.map.bounds;
    let cam = v2((at.x - w as f32 * 0.5).clamp(0.0, b.x - w as f32).round(), (at.y - h as f32 * 0.5).clamp(0.0, b.y - h as f32).round());
    g.draw(&mut view, &Frame { back, cam, alpha: 1.0, hover: None, extra: &[] }, &mut Painter::default());
    let mut s = Sprite::new(CARD.0, CARD.1);
    for y in 0..CARD.1 {
        for x in 0..CARD.0 {
            let mut sum = [0u32; 3];
            for j in 0..K {
                for i in 0..K {
                    let c = view.out[((y * K + j) * w + x * K + i) as usize];
                    sum[0] += c >> 16 & 255;
                    sum[1] += c >> 8 & 255;
                    sum[2] += c & 255;
                }
            }
            let n = (K * K) as u32;
            s.col[(y * CARD.0 + x) as usize] = ((sum[0] / n) << 16 | (sum[1] / n) << 8 | sum[2] / n).max(1);
        }
    }
    s
}

/// Every other pixel taken out, for a see-through look.
fn holes(s: &Sprite, flip: bool) -> Sprite {
    let mut s = if flip { s.mirrored() } else { s.clone() };
    for y in 0..s.h {
        for x in 0..s.w {
            if (x + y) & 1 == 0 {
                s.clear(x, y);
            }
        }
    }
    s
}

/// Paint a group of objects into one sprite. Also returns where its middle is in the world.
pub fn portrait(g: &Game, ids: &[Id]) -> Option<(Sprite, V2)> {
    let mut list: Vec<(u32, Id)> = ids.iter().filter(|&&i| g.objs[i as usize].real()).map(|&i| (g.objs[i as usize].z, i)).collect();
    list.sort_unstable();
    let mut area: Option<Aabb> = None;
    for &(_, i) in &list {
        let a = g.phys.body_aabb(i);
        area = Some(area.map_or(a, |b| b.union(&a)));
    }
    let a = area?.grow(2.0);
    let o = v2(a.lo.x.floor(), a.lo.y.floor());
    let size = a.hi - o;
    if !size.is_finite() {
        return None;
    }
    let (w, h) = ((size.x.ceil() as i32).clamp(1, 1600), (size.y.ceil() as i32).clamp(1, 1200));
    let mut out = Sprite::new(w, h);
    let mut stamp = |s: &Sprite, p: V2, org: V2, rot: Rot| {
        let r = v2(s.w as f32, s.h as f32).len();
        for y in ((p.y - r) as i32).max(0)..((p.y + r) as i32 + 1).min(h) {
            for x in ((p.x - r) as i32).max(0)..((p.x + r) as i32 + 1).min(w) {
                let q = rot.inv_mul(v2(x as f32 + 0.5, y as f32 + 0.5) - p) + org;
                let c = s.get(q.x.floor() as i32, q.y.floor() as i32);
                if c != 0 {
                    out.put(x, y, c, Mat::Wood);
                }
            }
        }
    };
    for (_, i) in list {
        let (ob, b) = (&g.objs[i as usize], &g.phys.bodies[i as usize]);
        stamp(&ob.spr, b.pos - o, ob.org, b.rot);
        if let Some((f, HEAD)) = g.limb(i) {
            let k = &g.folks[f];
            let glow = if k.species().living { k.wick.min(1.0) } else { 0.0 };
            stamp(&face(&ob.spr, k.species().face, k.mood, glow, 0), b.pos - o, ob.org, b.rot);
        }
    }
    Some((out, o + v2(w as f32, h as f32) * 0.5))
}

/// Stand things on the floor of a world, `x` pixels from `x0` and `up` above the ground.
struct Props<'a> {
    g: &'a mut Game,
    x0: f32,
}

impl Props<'_> {
    fn put(&mut self, key: &str, x: f32, up: f32, flip: bool) -> Id {
        let i = find(key).expect("no such item");
        let pad = if matches!(items()[i as usize].act, Act::Folk(_)) { 4.0 } else { 0.0 };
        let y = self.g.map.horizon - up - tall(key) * 0.5 + pad;
        self.g.spawn(i, v2(self.x0 + x, y), flip)[0]
    }
}

fn tall(key: &str) -> f32 {
    picture(find(key).expect("no such item")).h as f32
}

/// The scene behind the title: a lantern party in the patch.
pub fn party() -> Play {
    let mut p = Play::new(0);
    let x0 = 3000.0;
    p.at = v2(x0, p.g.map.horizon - 104.0);
    p.g.rules.day = 0.3;
    p.g.rules.debris = 600.0;
    let mut s = Props { g: &mut p.g, x0 };
    // Two tall posts with a string of bulbs between them.
    let post = tall("post");
    let mut tops = [NONE; 2];
    for (top, x) in tops.iter_mut().zip([-206.0, 206.0]) {
        for k in 0..2 {
            *top = s.put("post", x, post * k as f32, false);
            s.g.phys.set_pinned(*top, true);
        }
    }
    let battery = s.put("battery", -176.0, 0.0, false);
    s.put("luffa", -292.0, 0.0, false);
    s.put("hay", -246.0, 0.0, false);
    s.put("butternut", -132.0, 0.0, false);
    s.put("pumpkin", -66.0, 0.0, false);
    s.put("crate", 0.0, 0.0, false);
    s.put("horn", 0.0, tall("crate"), false);
    s.put("duck", 32.0, 0.0, true);
    s.put("melon", 80.0, 0.0, true);
    s.put("cuke", 142.0, 0.0, true);
    s.put("barrel", 240.0, 0.0, false);
    s.put("lantern", 240.0, tall("barrel"), false);
    s.put("calabash", 288.0, 0.0, true);
    let bulbs: Vec<Id> = (0..5).map(|i| s.put("bulb", -120.0 + i as f32 * 60.0, 130.0, false)).collect();
    let g = &mut p.g;
    let end = |g: &Game, id: Id| g.phys.bodies[id as usize].pos - v2(0.0, post * 0.5 - 5.0);
    let (a, b) = (end(g, tops[0]), end(g, tops[1]));
    let (mut from, mut power) = ((tops[0], a), (battery, g.phys.bodies[battery as usize].pos));
    for (i, &id) in bulbs.iter().enumerate() {
        let t = (i + 1) as f32 / 6.0;
        let at = a.lerp(b, t) + v2(0.0, 26.0 * 4.0 * t * (1.0 - t));
        g.phys.place(id, at, 0.0);
        let hook = at - v2(0.0, tall("bulb") * 0.5 - 1.0);
        g.tie(Tie::Rope, from.0, id, from.1, hook, true);
        // Each bulb passes the current on to the next.
        g.tie(Tie::Wire, power.0, id, power.1, hook, true);
        from = (id, hook);
        power = from;
    }
    g.tie(Tie::Rope, from.0, tops[1], from.1, b, true);
    for _ in 0..90 {
        g.step();
    }
    g.noises.clear();
    p
}

/// A postcard from every map, with somebody in it.
pub fn postcard(i: usize) -> Sprite {
    let m = maps::map(i);
    let back = (m.back)(m.horizon);
    let at = m.card.unwrap_or(m.start);
    let cast = m.cast.clone();
    // Only the part that is in the picture gets painted.
    let mut g = Game::part_of(m, Some(Aabb::around(at, CARD.0 as f32 * 2.0 + 70.0)));
    g.furnish();
    // Where the horizon is far above or below, they stand on whatever is under the middle.
    let far = (g.map.horizon - at.y).abs() > (CARD.1 * 2) as f32;
    let floor = |g: &Game, x: f32| (0..200).map(|i| at.y + i as f32 * 2.0).find(|&y| g.map.blocks.iter().any(|b| b.has(v2(x, y))));
    let mut s = Props { x0: at.x, g: &mut g };
    for (k, x, up, flip) in cast {
        let lift = if far { floor(s.g, at.x + x).map_or(0.0, |y| s.g.map.horizon - y) } else { 0.0 };
        s.put(k, x, up + lift, flip);
    }
    for _ in 0..24 {
        g.step();
    }
    snapshot(&g, &back, at - v2(0.0, 6.0))
}