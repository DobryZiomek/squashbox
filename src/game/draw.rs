//! Turns the state of the game into drawing operations.

use super::*;
use crate::art::folk::{face, part::*};
use crate::gfx::backdrop::Backdrop;
use crate::gfx::view::*;

/// Buffers kept between frames.
#[derive(Default)]
pub struct Painter {
    list: Vec<(u32, Id)>,
    faces: Vec<(Id, Sprite)>,
    dots: Vec<Dot>,
    lights: Vec<Light>,
    blobs: Vec<Blob>,
}

/// What to show and how.
pub struct Frame<'a> {
    pub back: &'a Backdrop,
    /// Top-left corner, whole pixels.
    pub cam: V2,
    /// How far we are between the last two ticks, 0..1.
    pub alpha: f32,
    pub hover: Option<Id>,
    /// Drawn over the world: tool previews and the like.
    pub extra: &'a [Op<'a>],
}

const WATER: u32 = 0x2f6f9c;

/// A letter or digit on a thing, three dots wide and five high.
fn glyph(c: u8, at: &dyn Fn(f32, f32) -> V2, x: f32, y: f32, color: u32, dots: &mut Vec<Dot>) {
    const ROWS: [(u8, [u8; 5]); 15] = [
        (b'1', [2, 6, 2, 2, 7]),
        (b'2', [7, 1, 7, 4, 7]),
        (b'3', [7, 1, 3, 1, 7]),
        (b'4', [5, 5, 7, 1, 1]),
        (b'5', [7, 4, 7, 1, 7]),
        (b'6', [7, 4, 7, 5, 7]),
        (b'7', [7, 1, 2, 2, 2]),
        (b'8', [7, 5, 7, 5, 7]),
        (b'9', [7, 5, 7, 1, 7]),
        (b'J', [1, 1, 1, 5, 7]),
        (b'K', [5, 5, 6, 5, 5]),
        (b'L', [4, 4, 4, 4, 7]),
        (b'U', [5, 5, 5, 5, 7]),
        (b'I', [7, 2, 2, 2, 7]),
        (b'O', [7, 5, 5, 5, 7]),
    ];
    let Some((_, rows)) = ROWS.iter().find(|r| r.0 == c) else { return };
    for (j, row) in rows.iter().enumerate() {
        for i in 0..3 {
            if row >> (2 - i) & 1 != 0 {
                dots.push(Dot { p: at(x + i as f32 + 0.5, y + j as f32 + 0.5), size: 1, c: color });
            }
        }
    }
}

impl Game {
    pub fn draw(&self, view: &mut View, fr: &Frame, pt: &mut Painter) {
        self.show((view.w, view.h), fr, pt, &mut |s| view.render(s));
    }

    /// Gather everything in sight and hand it to somebody who can paint.
    pub fn show(&self, size: (i32, i32), fr: &Frame, pt: &mut Painter, paint: &mut dyn FnMut(&Scene)) {
        let (cam, alpha) = (fr.cam, fr.alpha);
        let seen = Aabb::new(cam.x - 8.0, cam.y - 8.0, cam.x + size.0 as f32 + 8.0, cam.y + size.1 as f32 + 8.0);
        let Painter { list, faces, dots, lights, blobs } = pt;
        list.clear();
        faces.clear();
        dots.clear();
        lights.clear();
        for (i, o) in self.objs.iter().enumerate() {
            if o.real() {
                let b = &self.phys.bodies[i];
                if seen.hits(&Aabb::around(b.pos, b.reach + 6.0)) {
                    list.push((o.z, i as Id));
                }
            }
        }
        list.sort_unstable();
        for &(_, id) in list.iter() {
            if let Some((f, HEAD)) = self.limb(id) {
                let (k, o) = (&self.folks[f], &self.objs[id as usize]);
                let flicker = 0.92 + 0.08 * (self.time * 11.0 + f as f32 * 2.0).sin();
                let side = if k.flip { -1.0 } else { 1.0 };
                let glow = if k.species().living { (k.wick * 1.1).min(1.0) * flicker } else { 0.0 };
                faces.push((id, face(&o.spr, k.species().face, k.mood, glow, (k.look * 1.4 + side * 0.8).round() as i32)));
            }
        }

        let place = |id: Id| {
            let b = &self.phys.bodies[id as usize];
            (b.pos0.lerp(b.pos, alpha), Rot::new(lerp(b.ang0, b.ang, alpha)))
        };
        let dry: Vec<Vec<Dry>> = self.map.pools.iter().map(|q| self.dry_spots(q, list, &place)).collect();
        let mut ops: Vec<Op> = Vec::with_capacity(list.len() + self.bits.len() / 2 + 64);
        self.draw_toys(&seen, &mut ops);
        let mut next_face = 0;
        for &(z, id) in list.iter() {
            let o = &self.objs[id as usize];
            let (p, rot) = place(id);
            let (tint, amount, glow) = self.tone(id, o);
            let pid = id::body(z >> 4, z & 15);
            ops.push(Op::Spr { s: &o.spr, p, org: o.org, rot, id: pid, tint, amount, glow });
            if faces.get(next_face).is_some_and(|f| f.0 == id) {
                let keep = if amount > 90 { amount / 3 } else { 0 };
                ops.push(Op::Spr { s: &faces[next_face].1, p, org: o.org, rot, id: pid, tint, amount: keep, glow: 0 });
                next_face += 1;
            }
            self.trim(id, o, p, rot, &mut ops, dots);
            self.shine(id, o, p, rot, lights);
        }
        self.draw_links(&place, &seen, &mut ops, dots);
        for (k, q) in self.map.pools.iter().enumerate() {
            if seen.hits(&Aabb::new(q.x0, q.top - 20.0, q.x1, q.bottom)) {
                let l = &liquid::liquids()[q.k as usize];
                let water = l.brew == Brew::Water;
                let look = Wet { clear: if water { self.map.clear } else { (l.clear * 1.3).min(1.0) }, glow: (l.glow * 255.0) as u8, molten: l.brew == Brew::Lava };
                ops.push(Op::Water { x0: q.x0, x1: q.x1, top: q.top, bottom: q.bottom, waves: &self.waves[k], c: if water { WATER } else { l.color }, look, dry: &dry[k] });
                if l.glow > 0.1 {
                    let c = if look.molten { [0.62, 0.26, 0.07] } else { let (r, g, b) = rgb(l.color); [r, g, b].map(|c| c as f32 / 255.0 * 0.6 * l.glow) };
                    let mut x = q.x0.max(((seen.lo.x - 160.0) / 90.0).floor() * 90.0);
                    while x < q.x1.min(seen.hi.x + 160.0) {
                        lights.push(Light { p: v2(x, q.top - 6.0), r: 170.0, c });
                        x += 90.0;
                    }
                }
            }
        }
        self.draw_lives(&seen, &mut ops, dots, lights);
        self.draw_weather(&seen, &mut ops, dots, lights);
        self.draw_fx(alpha, &seen, &mut ops, dots, lights);
        self.draw_liquid(alpha, &seen, blobs, lights);
        self.draw_lamps(&seen, lights);
        ops.extend_from_slice(fr.extra);
        // Nights are blue and dim rather than black.
        let day = clamp01(self.rules.day);
        let night = [lerp(0.16, 1.0, day), lerp(0.16, 1.0, day), lerp(0.3, 1.0, day)];
        let a = self.map.ambient;
        // Rooms have lamps, they don't get quite as dark.
        let dusk = lerp(0.45, 1.0, day);
        let rooms: Vec<(Aabb, [f32; 3])> = self.map.rooms.iter().filter(|r| r.0.hits(&seen)).map(|r| (r.0, r.1.map(|c| c * dusk))).collect();
        paint(&Scene {
            cam,
            back: fr.back,
            blobs,
            land: &self.land,
            ops: &ops,
            dots,
            lights,
            ambient: [a[0] * night[0], a[1] * night[1], a[2] * night[2]],
            rooms: &rooms,
            sky: night,
            time: self.time,
            hover: fr.hover.map_or(0, |h| id::body(self.objs[h as usize].z >> 4, 0) >> 4),
        });
    }

    /// Colour wash over a whole sprite: the strongest effect wins.
    fn tone(&self, id: Id, o: &Obj) -> (u32, u8, u8) {
        let (mut c, mut a, mut glow) = (0, 0.0f32, 0.0f32);
        let mut wash = |t: u32, k: f32| {
            if k > a {
                c = t;
                a = k;
            }
        };
        let flick = hash2(id as i32, (self.time * 20.0) as i32, 4);
        if self.phys.bodies[id as usize].ghost {
            // Things that let everything pass look the part.
            wash(0x9ab4e8, 0.42);
        }
        if o.wet > 0.05 {
            wash(0x24365e, o.wet * 0.24);
        }
        if o.oil > 0.05 {
            wash(0x2a1c14, o.oil * 0.34);
        }
        if o.folk != NONE {
            let k = &self.folks[o.folk as usize];
            if k.species().living {
                wash(0xd4ccbc, (1.0 - k.sap.min(1.0)) * 0.42);
            }
            if k.steel > 0.0 {
                // The last few seconds flicker, so nobody is caught out.
                let k = if k.steel > 4.0 || flick > 0.4 { 0.6 } else { 0.2 };
                wash(mix(0x8b98b4, 0xe8eef8, 0.4 + 0.3 * (self.time * 2.0 + id as f32 * 0.7).sin()), k);
            }
        }
        if o.dead > 0.0 && electric(&o.act()) {
            wash(0x121828, 0.4);
        }
        if o.fire > 0.05 {
            wash(0xff7a24, (0.12 + 0.1 * flick) * o.fire.min(1.0));
        }
        if o.frost > 0.03 && o.main != Mat::Ice {
            wash(0xc4ecfb, o.frost * 0.66);
        }
        if o.temp > 330.0 && matches!(o.main, Mat::Metal | Mat::Heavy | Mat::Stone) {
            let k = ((o.temp - 330.0) / 480.0).min(0.85);
            wash(mix(0xa8241a, 0xffb648, k * k), k);
            glow = glow.max(k);
        }
        if o.volt > 0.05 {
            wash(0xc8f8ff, o.volt * (0.25 + 0.4 * flick));
            glow = glow.max(o.volt * 0.5 * flick);
        }
        let live = o.live();
        match o.act() {
            Act::Lamp if live => {
                wash(0xfff3c0, 0.62);
                glow = 1.0;
            }
            Act::Lantern if !o.on => wash(0x201828, 0.45),
            Act::Siren if live => {
                let k = (o.t * 9.0).sin() * 0.5 + 0.5;
                wash(0xff6a5a, 0.2 + k * 0.4);
                glow = 0.4 + k * 0.6;
            }
            Act::Not | Act::And | Act::Latch | Act::Ticker | Act::Or | Act::Xor | Act::Delay | Act::Pulse | Act::HeatEye | Act::Float | Act::Dynamo if o.out => {
                wash(0xffe9a0, 0.3);
                glow = glow.max(0.7);
            }
            Act::Plate(t) if live => {
                wash(if t > 0.0 { 0xff5a2a } else { 0x9ae6ff }, 0.34);
                glow = glow.max(0.5);
            }
            Act::Coil if live => glow = glow.max(0.35 + 0.3 * flick),
            Act::HeatLamp if live => {
                wash(0xff6a3a, 0.3);
                glow = glow.max(0.5);
            }
            Act::Flare if o.on => {
                wash(0xff5a4a, 0.5 + 0.3 * flick);
                glow = 1.0;
            }
            Act::Bomb(b) if o.on && b.fuse > 0.1 => {
                // Blink faster as time runs out.
                let k = ((o.t * o.t.max(0.2).recip().sqrt() * 14.0).sin() > 0.2) as i32 as f32;
                wash(0xffffff, 0.32 * k);
            }
            Act::Mine if o.on && (o.t * 1.2).fract() < 0.1 => wash(0xff4a3a, 0.35),
            _ => {}
        }
        (c, (a.clamp(0.0, 1.0) * 255.0) as u8, (glow.clamp(0.0, 1.0) * 255.0) as u8)
    }

    /// Moving details on top of machines.
    fn trim<'a>(&self, id: Id, o: &Obj, p: V2, rot: Rot, ops: &mut Vec<Op<'a>>, dots: &mut Vec<Dot>) {
        let at = |x: f32, y: f32| p + rot.mul(o.pt((x, y)) - o.org);
        match o.act() {
            Act::Lever => {
                let side = if o.on { 0.75 } else { -0.75 };
                let q = at(10.0, 13.0);
                let knob = q + rot.mul(Rot::new(side).mul(v2(0.0, -11.0)));
                ops.push(Op::Line { a: q, b: knob, c: 0x9aa1b3, wide: 2 });
                ops.push(Op::Puff { p: knob, r: 3.2, c: if o.on { lit(0x8ff08a, 160) } else { 0xb93a36 }, fill: 1.0 });
            }
            Act::Conveyor => {
                let run = (o.t * 85.0 * if o.flip { -1.0 } else { 1.0 }).rem_euclid(12.0);
                for k in 0..8 {
                    let x = 8.0 + k as f32 * 12.0 + run;
                    ops.push(Op::Line { a: at(x, 1.0), b: at(x + 3.0, 1.0), c: 0x8b8a99, wide: 1 });
                    ops.push(Op::Line { a: at(112.0 - x, 16.8), b: at(109.0 - x, 16.8), c: 0x4f4e5c, wide: 1 });
                }
            }
            Act::Blower if o.live() => {
                let a = V2::from_ang(self.time * 24.0) * 5.0;
                let q = at(12.0, 17.0);
                ops.push(Op::Line { a: q - a, b: q + a, c: 0xffe8c2, wide: 1 });
                ops.push(Op::Line { a: q - a.perp(), b: q + a.perp(), c: 0xffe8c2, wide: 1 });
            }
            Act::Gyro if o.live() => {
                let a = V2::from_ang(o.t) * 6.5;
                let q = at(12.0, 12.0);
                ops.push(Op::Line { a: q - a, b: q + a, c: lit(0x8ff0b0, 200), wide: 1 });
            }
            Act::Spring if o.hit > 0.0 => {
                let up = o.hit * 9.0;
                for x in [6.0, 15.0, 23.0, 32.0] {
                    ops.push(Op::Line { a: at(x, 0.0), b: at(x, -up), c: 0x9aa1b3, wide: 1 });
                }
                ops.push(Op::Line { a: at(1.0, -up), b: at(37.0, -up), c: 0xdd5c48, wide: 2 });
            }
            Act::Bomb(b) if o.on && b.kind != Blast::Fire => {
                // Where it is on the real picture, not on the one it takes after.
                dots.push(Dot { p: p + rot.mul(v2(o.spr.w as f32 * 0.5, 3.0) - o.org), size: 2, c: lit(0xff4a3a, 255) });
            }
            Act::Brand if o.t > 0.1 => {
                let k = o.t;
                let c = lit(mix(0x7a2418, 0xffc060, k * k), (k * 230.0) as u8 as u32);
                ops.push(Op::Line { a: at(46.0, 1.5), b: at(46.0, 11.5), c, wide: 4 });
            }
            Act::Rotor if o.t > 0.05 => {
                // Blades seen from the side: long, short, long.
                let half = 49.0 * (self.time * (4.0 + 30.0 * o.t)).cos().abs().max(0.12);
                ops.push(Op::Line { a: at(50.0 - half, 3.5), b: at(50.0 + half, 3.5), c: 0xe8edf6, wide: 2 });
            }
            Act::Winch => {
                let run = (o.t * 26.0).rem_euclid(6.0);
                for k in 0..3 {
                    let y = 6.0 + k as f32 * 6.0 + run;
                    if y < 21.0 {
                        ops.push(Op::Line { a: at(12.0, y), b: at(28.0, y), c: 0x6e4d2c, wide: 1 });
                    }
                }
            }
            Act::Shredder => {
                for (x, way) in [(29.0, 1.0), (51.0, -1.0)] {
                    for k in 0..3 {
                        let a = V2::from_ang(o.t * 4.0 * way + k as f32 * std::f32::consts::PI / 3.0);
                        ops.push(Op::Line { a: at(x - a.x * 9.0, 30.0 - a.y * 7.0), b: at(x + a.x * 9.0, 30.0 + a.y * 7.0), c: 0x4c5265, wide: 1 });
                    }
                }
            }
            Act::Tap(_) if o.kin() == "mixer" => {
                for k in 0..4 {
                    let a = V2::from_ang(o.t * 3.0 + k as f32 * std::f32::consts::FRAC_PI_2);
                    let q = v2(26.0 + a.x * 13.0, 26.0 + a.y * 12.0);
                    ops.push(Op::Line { a: at(q.x, q.y), b: at(q.x + a.x * 5.0, q.y + a.y * 4.0), c: 0x5a606e, wide: 2 });
                }
            }
            Act::Pump if o.t > 0.5 => {
                let c = liquid::liquids().get(o.fill as usize).map_or(0x3f86b8, |l| l.color);
                ops.push(Op::Puff { p: at(31.0, 15.0), r: 1.2 + 2.6 * (o.t / 40.0).min(1.0), c, fill: 1.0 });
            }
            Act::Radio => {
                let d = gear2::notch(o.dial, gear2::CHANNELS) + 1;
                let c = if o.live() || o.out { lit(0xa8ffb8, 255) } else { lit(0x4a9a6a, 90) };
                glyph(d as u8 + b'0', &at, 18.0, 15.0, c, dots);
            }
            Act::Keys => {
                let k = gear2::KEYS[gear2::notch(o.dial, gear2::KEYS.len())].as_bytes()[0];
                glyph(k, &at, 10.5, 4.0, if o.on { lit(0xffe27a, 255) } else { 0x2c2634 }, dots);
            }
            Act::Chime if o.hit > 0.0 => {
                let x = 7.0 + 6.0 * o.crush;
                ops.push(Op::Line { a: at(x, 8.0), b: at(x, 18.0), c: lit(0xffffff, (o.hit * 200.0) as u32), wide: 2 });
            }
            Act::Turret => {
                dots.push(Dot { p: at(20.0, 14.0), size: 2, c: if !o.live() { 0x3a2430 } else if o.cool > 0.0 { lit(0xff4a3a, 255) } else { lit(0x8ff08a, 200) } });
            }
            Act::Gas if o.fill == gear2::EMPTY => {
                dots.push(Dot { p: at(9.0, 3.0), size: 2, c: 0x2a2430 });
            }
            _ => {}
        }
        if self.phys.bodies[id as usize].pinned {
            // A drawing pin.
            let q = p + v2(0.0, -1.0);
            ops.push(Op::Line { a: q, b: q + v2(2.0, 5.0), c: 0x9aa1b3, wide: 1 });
            ops.push(Op::Puff { p: q - v2(0.5, 1.5), r: 2.6, c: lit(0xd9413f, 90), fill: 1.0 });
            dots.push(Dot { p: q - v2(1.0, 2.0), size: 1, c: lit(0xffc8b8, 120) });
        }
    }

    /// Paint the window of a jar, tap or tank in the colour of what is in it.
    pub fn show_fill(&mut self, id: Id) {
        let o = &self.objs[id as usize];
        let Some(k) = o.holds() else { return };
        let l = &liquid::liquids()[k as usize];
        let (window, flip) = (o.item().and_then(|i| i.window()), o.flip);
        crate::art::props2::fill_window(Arc::make_mut(&mut self.objs[id as usize].spr), window, flip, l.color, l.glow);
    }

    /// Light given off by an object.
    pub(super) fn shine(&self, id: Id, o: &Obj, p: V2, rot: Rot, lights: &mut Vec<Light>) {
        let flick = 0.9 + 0.1 * (self.time * 13.0 + id as f32).sin();
        let mut add = |p: V2, r: f32, c: [f32; 3], k: f32| {
            if k > 0.02 && lights.len() < 160 {
                lights.push(Light { p, r, c: c.map(|x| x * k) });
            }
        };
        if let Some((f, HEAD)) = self.limb(id) {
            let k = &self.folks[f];
            if k.lit {
                add(p, 46.0 + 46.0 * k.wick.min(1.0), [0.62, 0.38, 0.14], k.wick.min(1.0) * flick);
            }
        }
        if o.fire > 0.08 {
            add(p, 52.0 + (o.count as f32).sqrt() * 2.2, [1.0, 0.56, 0.2], o.fire.min(1.0) * flick);
        }
        if o.temp > 480.0 && matches!(o.main, Mat::Metal | Mat::Heavy) {
            add(p, 60.0, [0.6, 0.25, 0.08], ((o.temp - 480.0) / 400.0).min(1.0));
        }
        let live = o.live();
        if let Some(l) = o.item().and_then(|i| i.extra).and_then(|e| e.light) {
            if l.always || live {
                add(p, l.r, l.c, flick);
            }
        }
        match o.act() {
            Act::Lamp if live && o.item().is_some_and(|i| i.extra.is_some_and(|e| e.light.is_some())) => {}
            Act::Lamp if live => add(if o.kin() == "streetlamp" { p + rot.mul(o.pt((32.0, 14.0)) - o.org) } else { p }, 250.0, [1.15, 1.02, 0.74], 1.0),
            Act::HeatLamp if live => add(p + rot.mul(o.pt((44.0, 15.0)) - o.org), 150.0, [1.2, 0.42, 0.18], flick),
            Act::Flare if o.on => add(p, 240.0, [1.5, 0.28, 0.24], flick),
            Act::Brand if o.t > 0.3 => add(p + rot.mul(o.pt((47.0, 6.5)) - o.org), 60.0, [0.9, 0.4, 0.15], o.t),
            Act::Teleport if live => add(p - v2(0.0, 10.0), 90.0, [0.62, 0.3, 0.95], 0.5 + o.t),
            Act::Levitator if live => add(p - v2(0.0, 20.0), 120.0, [0.5, 0.75, 0.3], 0.8 * flick),
            Act::Hover if live => add(p + v2(0.0, 12.0), 80.0, [0.2, 0.7, 0.8], flick),
            Act::Turret if live => add(p, 60.0, if o.cool > 0.0 { [0.9, 0.2, 0.15] } else { [0.2, 0.6, 0.25] }, 0.6),
            Act::Flask(_) if o.on => add(p - v2(0.0, 12.0), 90.0, [1.0, 0.6, 0.25], flick),
            Act::Lantern if o.on => add(p, 190.0, [1.0, 0.7, 0.34], flick),
            Act::Siren if live => {
                let a = o.t * 9.0;
                add(p + v2(a.cos() * 34.0, -6.0), 120.0, [1.2, 0.2, 0.16], 0.55 + 0.45 * a.sin());
            }
            Act::Torch if o.on => add(p + rot.mul(o.pt((28.0, 1.0)) - o.org), 150.0, [1.0, 0.62, 0.26], flick),
            Act::Lighter if o.on => add(p - v2(0.0, 6.0), 70.0, [0.9, 0.55, 0.25], flick * 0.8),
            Act::Plant(super::plant::GLOW) => add(p, 40.0 + (o.count as f32).sqrt() * 5.0, [0.16, 0.62, 0.54], 0.5 + 0.08 * (self.time * 1.7 + id as f32).sin()),
            Act::Coil if live => add(p - v2(0.0, 22.0), 110.0, [0.5, 0.4, 0.95], flick * 0.8),
            Act::Plate(t) if live => add(p - v2(0.0, 6.0), 80.0, if t > 0.0 { [0.8, 0.3, 0.1] } else { [0.2, 0.5, 0.7] }, 0.8),
            _ => {}
        }
    }

    fn draw_links<'a>(&'a self, place: &dyn Fn(Id) -> (V2, Rot), seen: &Aabb, ops: &mut Vec<Op<'a>>, dots: &mut Vec<Dot>) {
        let end = |id: Id, l: V2| {
            if id == NONE {
                l
            } else {
                let (p, r) = place(id);
                p + r.mul(l)
            }
        };
        let mut line = |a: V2, b: V2, c: u32, wide: i32| ops.push(Op::Line { a, b, c, wide });
        for l in &self.links {
            if matches!(l.tie, Tie::Grip | Tie::Stab) {
                continue;
            }
            let (a, b) = (end(l.a, l.la), end(l.b, l.lb));
            if !seen.hits(&Aabb { lo: a.min(b), hi: a.max(b) }.grow(40.0)) {
                continue;
            }
            let d = b - a;
            let long = d.len();
            match l.tie {
                Tie::Rope | Tie::Wire => {
                    // Slack hangs down.
                    let full = if l.tie == Tie::Wire { long * 1.04 + 5.0 } else { self.phys.joints[l.joint as usize].len.1 };
                    let sag = ((full * full - long * long).max(0.0).sqrt() * 0.5).min(full * 0.5);
                    let n = ((long + sag) / 7.0).ceil().clamp(2.0, 60.0) as usize;
                    let at = |k: usize| {
                        let t = k as f32 / n as f32;
                        a + d * t + v2(0.0, sag * 4.0 * t * (1.0 - t) * if l.tie == Tie::Wire { 0.6 } else { 0.85 })
                    };
                    let live = l.tie == Tie::Wire && self.objs[l.a as usize].out;
                    let mut p = at(0);
                    for k in 1..=n {
                        let q = at(k);
                        if l.tie == Tie::Rope {
                            line(p, q, pal::INK, 4);
                            line(p, q, if k % 2 == 0 { 0xd6b078 } else { 0xa67c48 }, 2);
                        } else {
                            line(p + v2(0.0, 1.0), q + v2(0.0, 1.0), pal::INK, 1);
                            line(p, q, if live { lit(0xffe27a, 230) } else { 0x9c3a4a }, 1);
                        }
                        p = q;
                    }
                    if l.tie == Tie::Wire {
                        if live {
                            // A pulse runs along so the direction is obvious.
                            let t = (self.time * 1.6).fract();
                            let q = a + d * t + v2(0.0, sag * 2.4 * t * (1.0 - t));
                            dots.push(Dot { p: q, size: 3, c: lit(0xffffff, 255) });
                        }
                        dots.push(Dot { p: a, size: 3, c: 0xe4b955 });
                        dots.push(Dot { p: b, size: 3, c: 0xccd1da });
                    }
                }
                Tie::Rod => {
                    line(a, b, pal::INK, 4);
                    line(a, b, 0x9aa1b3, 2);
                }
                Tie::Spring => {
                    let n = ((long / 5.0) as usize).clamp(6, 40);
                    let side = d.norm().perp() * 3.5;
                    let mut p = a;
                    for k in 1..=n {
                        let t = k as f32 / n as f32;
                        let q = a + d * t + if k == n { V2::ZERO } else if k % 2 == 0 { side } else { -side };
                        line(p + v2(0.0, 1.0), q + v2(0.0, 1.0), pal::INK, 1);
                        line(p, q, if k % 2 == 0 { 0xccd1da } else { 0x6d7489 }, 1);
                        p = q;
                    }
                }
                Tie::Weld => {
                    dots.push(Dot { p: b, size: 3, c: pal::INK });
                    dots.push(Dot { p: b, size: 1, c: 0xccd1da });
                }
                Tie::Bond if l.a != NONE => dots.push(Dot { p: b, size: 2, c: 0xf2e2b0 }),
                Tie::Hinge => {
                    dots.push(Dot { p: b, size: 5, c: pal::INK });
                    dots.push(Dot { p: b, size: 3, c: 0xe4b955 });
                    dots.push(Dot { p: b, size: 1, c: pal::INK });
                }
                _ => {}
            }
        }
    }

    fn draw_liquid(&self, alpha: f32, seen: &Aabb, blobs: &mut Vec<Blob>, lights: &mut Vec<Light>) {
        blobs.clear();
        if self.fluid.is_empty() {
            return;
        }
        let all = liquid::liquids();
        let looks: Vec<(f32, f32, u32)> = all.iter().map(|l| (l.clear, l.flow.thick.min(0.7) + 0.12, (l.glow * 255.0) as u32)).collect();
        let back = (1.0 - alpha) * DT;
        // One lamp per patch of shining liquid.
        let mut patches: std::collections::HashMap<(i32, i32), (V2, [f32; 3], f32)> = std::collections::HashMap::new();
        let near = Aabb { lo: seen.lo - v2(0.0, 150.0), hi: seen.hi };
        for b in &self.fluid.beads {
            if b.k == fluid::GONE || !near.has(b.p) {
                continue;
            }
            let (clear, gloss, glow) = looks[b.k as usize];
            let l = &all[b.k as usize];
            let mut c = b.c & 0xff_ffff | glow << 24;
            let mut shine = l.glow;
            if l.brew == Brew::Lava {
                c = liquid::lava_color(b.heat);
                shine = (c >> 24) as f32 / 255.0;
            } else if b.heat > 250.0 && l.burns() {
                c = lit(mix(c, 0xffa03a, 0.4), 150);
                shine = 0.7;
            }
            blobs.push(Blob { p: b.p - b.v * back, c, clear, gloss });
            if shine > 0.1 {
                let e = patches.entry(((b.p.x / 44.0) as i32, (b.p.y / 44.0) as i32)).or_insert((V2::ZERO, [0.0; 3], 0.0));
                let (r, g, b_) = rgb(c);
                e.0 += b.p;
                e.1 = [e.1[0] + r as f32 * shine, e.1[1] + g as f32 * shine, e.1[2] + b_ as f32 * shine];
                e.2 += 1.0;
            }
        }
        let mut all: Vec<_> = patches.into_values().filter(|p| p.2 > 2.0).collect();
        all.sort_by(|a, b| b.2.total_cmp(&a.2));
        for (p, c, n) in all.into_iter().take(90) {
            let k = (n / 40.0).min(1.0).sqrt();
            lights.push(Light { p: p * (1.0 / n), r: 50.0 + 60.0 * k, c: c.map(|v| v / n / 255.0 * 0.4 * k) });
        }
    }

    fn draw_fx(&self, alpha: f32, seen: &Aabb, ops: &mut Vec<Op>, dots: &mut Vec<Dot>, lights: &mut Vec<Light>) {
        let back = (1.0 - alpha) * DT;
        for r in &self.rings {
            let t = r.life / r.max;
            ops.push(Op::Ring { p: r.p, r: r.r, thick: 2.0 + 7.0 * t, c: r.c, fill: t * 0.8 });
        }
        // Fire is painted in layers, red below and yellow on top, so many small flames melt into
        // one big one. Smoke goes behind all of it.
        let mut glows = 0;
        let (mut mid, mut core) = (Vec::new(), Vec::new());
        for b in &self.bits {
            let p = b.p - b.v * back;
            let t = b.life / b.max;
            match b.k {
                BitK::Smoke | BitK::Steam if seen.has(p) => {
                    let r = b.size * (1.0 + (1.0 - t) * 1.1);
                    ops.push(Op::Puff { p, r, c: b.c, fill: (t * 1.2).min(1.0) * if b.k == BitK::Steam { 0.42 } else { 0.6 } });
                }
                _ => {}
            }
        }
        for b in &self.bits {
            if !matches!(b.k, BitK::Flame | BitK::Fire) {
                continue;
            }
            let p = b.p - b.v * back;
            if !seen.has(p) {
                continue;
            }
            let t = b.life / b.max;
            let grow = if b.k == BitK::Fire { 0.7 + (1.0 - t) * 1.7 } else { 0.5 + t * 0.8 };
            let r = (b.size * grow).max(0.9);
            // The tip trails upwards, a little against the wind.
            let tip = v2(-b.v.x * 0.02, -r * 0.95).clamp_len(r * 1.1);
            let (outer, fill) = if t > 0.42 { (0xe8531f, 1.0) } else if t > 0.2 { (0xb8341d, 0.8) } else { (0x6e2622, 0.55) };
            ops.push(Op::Puff { p, r, c: lit(outer, 255), fill });
            if t > 0.2 {
                ops.push(Op::Puff { p: p + tip, r: r * 0.58, c: lit(outer, 255), fill });
                mid.push(Op::Puff { p: p + v2(0.0, r * 0.16), r: r * 0.7, c: lit(0xff962c, 255), fill: 1.0 });
                mid.push(Op::Puff { p: p + tip * 0.62, r: r * 0.36, c: lit(0xff962c, 255), fill: 1.0 });
            }
            if t > 0.5 {
                core.push(Op::Puff { p: p + v2(0.0, r * 0.3), r: r * 0.42, c: lit(if t > 0.8 { 0xfff2b0 } else { 0xffd45c }, 255), fill: 1.0 });
            }
            if b.k == BitK::Fire {
                glows += 1;
                if glows % 14 == 1 && lights.len() < 170 {
                    lights.push(Light { p, r: 80.0, c: [0.55, 0.32, 0.12] });
                }
            }
        }
        ops.append(&mut mid);
        ops.append(&mut core);
        for b in &self.bits {
            let p = b.p - b.v * back;
            if !seen.has(p) {
                continue;
            }
            let t = b.life / b.max;
            let size = b.size as i32;
            match b.k {
                BitK::Smoke | BitK::Steam | BitK::Flame | BitK::Fire => {}
                BitK::Dust => {
                    if t > 0.25 || bayer(p.x as i32, p.y as i32) < t * 4.0 {
                        dots.push(Dot { p, size, c: b.c });
                    }
                }
                BitK::Chip | BitK::Drop(_) => dots.push(Dot { p, size, c: b.c }),
                BitK::Spark => {
                    let c = if t > 0.5 { b.c } else { mix(0xc0401a, b.c & 0xff_ffff, t * 2.0) | 0xff00_0000 };
                    ops.push(Op::Line { a: p - b.v * 0.012, b: p, c, wide: 1 });
                }
                BitK::Ember => dots.push(Dot { p, size, c: if t > 0.4 { b.c } else { lit(0xa8341c, 200) } }),
                BitK::Star => {
                    let twinkle = hash2((p.x * 0.5) as i32, (self.time * 18.0) as i32, 6) > 0.25;
                    if t > 0.35 || twinkle {
                        dots.push(Dot { p, size: if t < 0.4 { 1 } else { size }, c: b.c });
                    }
                }
                BitK::Cold => ops.push(Op::Puff { p, r: b.size * (0.8 + (1.0 - t) * 2.2), c: lit(b.c, 40), fill: t * 0.5 }),
                BitK::Bubble => {
                    if b.size > 1.5 {
                        ops.push(Op::Ring { p, r: b.size, thick: 1.0, c: b.c, fill: 1.0 });
                    } else {
                        dots.push(Dot { p, size: 1, c: b.c });
                    }
                }
                BitK::Zed | BitK::Note => {
                    const Z: [&[u8]; 5] = [b"####", b"..#.", b".#..", b"####", b"...."];
                    const N: [&[u8]; 5] = [b".##.", b".#.#", b".#..", b"##..", b"##.."];
                    for (y, row) in if b.k == BitK::Zed { Z } else { N }.iter().enumerate() {
                        for (x, &c) in row.iter().enumerate() {
                            if c == b'#' {
                                dots.push(Dot { p: p + v2(x as f32, y as f32), size: 1, c: lit(b.c, 150) });
                            }
                        }
                    }
                }
            }
        }
        for s in &self.shots {
            let d = s.v.norm();
            let gone = (s.p - s.tail).len().min(46.0);
            let p = s.p - s.v * back;
            let big = s.full > 500.0;
            ops.push(Op::Line { a: p - d * gone, b: p, c: lit(0xffb84a, 200), wide: if big { 2 } else { 1 } });
            ops.push(Op::Line { a: p - d * gone * 0.4, b: p, c: lit(0xfff6d0, 255), wide: if big { 2 } else { 1 } });
        }
        for b in &self.beams {
            if b.wide > 1 {
                ops.push(Op::Line { a: b.a, b: b.b, c: lit(b.c, 200), wide: b.wide });
                lights.push(Light { p: b.a.lerp(b.b, 0.02), r: 70.0, c: [0.5, 0.45, 0.25] });
            } else {
                ops.push(Op::Line { a: b.a, b: b.b, c: lit(b.c, 255), wide: 1 });
            }
        }
        for z in &self.zaps {
            for w in z.pts.windows(2) {
                ops.push(Op::Line { a: w[0], b: w[1], c: lit(0x6fd8ff, 255), wide: 2 });
            }
            for w in z.pts.windows(2) {
                ops.push(Op::Line { a: w[0], b: w[1], c: lit(0xf4ffff, 255), wide: 1 });
            }
        }
        for f in &self.flashes {
            let k = (f.life / f.max).min(1.0);
            if seen.hits(&Aabb::around(f.p, f.r)) {
                lights.push(Light { p: f.p, r: f.r * (0.7 + 0.3 * k), c: f.c.map(|x| x * k) });
            }
        }
    }
}
