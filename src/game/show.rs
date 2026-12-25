//! What blinks, turns, steams and falls from the sky in a place, all by itself. Nobody can touch any
//! of it and nothing of it is remembered: each picture follows from the time alone. So it costs
//! nothing while it is out of view, and it has always been going on for a while when one gets there.

use super::*;
use crate::gfx::view::*;
use std::f32::consts::TAU;

/// How a lamp behaves.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Beat {
    Steady,
    /// A flame.
    Flicker,
    /// On and off, this many seconds for both together.
    Blink(f32),
    /// Slowly brighter and darker again.
    Pulse(f32),
    /// An old tube that works most of the time.
    Faulty,
    /// Only comes on when somebody makes it night.
    Dusk,
}

impl Beat {
    /// Brightness from 0 to 1. The seed keeps neighbours out of step.
    pub fn at(self, t: f32, seed: f32, day: f32) -> f32 {
        match self {
            Beat::Steady => 1.0,
            Beat::Flicker => 0.88 + 0.09 * (t * 9.0 + seed * 40.0).sin() * (t * 5.3 + seed * 90.0).sin() + 0.03 * (t * 23.0 + seed * 9.0).sin(),
            Beat::Blink(s) => ((t / s + seed).fract() < 0.6) as u32 as f32,
            Beat::Pulse(s) => 0.64 + 0.36 * ((t / s + seed) * TAU).sin(),
            Beat::Faulty => {
                let bad = (t * 0.37 + seed * 20.0).sin() > 0.55;
                if hash2((t * 13.0) as i32, (seed * 997.0) as i32, 41) < if bad { 0.45 } else { 0.985 } { 1.0 } else { 0.18 }
            }
            Beat::Dusk => clamp01(1.6 - day * 1.9),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Lamp {
    pub p: V2,
    pub r: f32,
    pub c: [f32; 3],
    pub beat: Beat,
}

/// How a toy moves.
#[derive(Clone, Copy, Debug)]
pub enum Way {
    Still,
    /// Turns, in radians a second.
    Spin(f32),
    /// Swings this far to either side, in this many seconds.
    Swing(f32, f32),
    /// Goes there and comes back.
    Glide(V2, f32),
    /// Goes there, and starts all over again.
    Pass(V2, f32),
    /// Goes around on a circle without turning: how wide, how fast, and where it begins.
    Orbit(f32, f32, f32),
}

/// A picture that moves by itself, behind everything one can touch.
#[derive(Clone)]
pub struct Toy {
    pub pic: Arc<dyn Fn() -> Sprite + Send + Sync>,
    pub p: V2,
    /// Which point of the picture is at `p`, from 0 to 1 across and down.
    pub hold: (f32, f32),
    pub way: Way,
    /// Vanishes while its lamp is off.
    pub beat: Beat,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LiveK {
    Steam,
    Smoke,
    Sparks,
    Drip,
    Bubbles,
    Flame,
    /// Something falling, `size` wide: water, or metal if its colour glows.
    Fall,
}

/// A small thing that goes on and on.
#[derive(Clone, Copy, Debug)]
pub struct Live {
    pub k: LiveK,
    pub p: V2,
    /// Where it goes from there.
    pub go: V2,
    pub size: f32,
    /// Seconds for one round.
    pub every: f32,
    pub c: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AirK {
    Snow,
    Rain,
    Leaves,
    /// Dust in the light.
    Motes,
    Fireflies,
    Embers,
}

/// What floats around in the whole place.
#[derive(Clone, Copy, Debug)]
pub struct Air {
    pub k: AirK,
    /// How much of it, 0 to 1.
    pub n: f32,
    /// Sideways, in pixels a second.
    pub wind: f32,
    pub c: u32,
    /// Inside of rooms as well?
    pub inside: bool,
}

/// A number from 0 to 1 that belongs to a spot.
fn seed_of(p: V2) -> f32 {
    hash2(p.x as i32, p.y as i32, 907)
}

impl Game {
    /// Does weather get there?
    fn open_air(&self, p: V2, inside: bool) -> bool {
        !self.land.solid(p.x as i32, p.y as i32) && (inside || self.map.rooms.iter().all(|r| !r.0.has(p))) && (self.map.pools.is_empty() || self.in_water(p).is_none())
    }

    pub(super) fn draw_lamps(&self, seen: &Aabb, lights: &mut Vec<Light>) {
        let day = clamp01(self.rules.day);
        for l in &self.map.lamps {
            if seen.hits(&Aabb::around(l.p, l.r)) {
                let k = l.beat.at(self.time, seed_of(l.p), day);
                if k > 0.02 {
                    lights.push(Light { p: l.p, r: l.r, c: l.c.map(|c| c * k) });
                }
            }
        }
    }

    pub(super) fn draw_toys<'a>(&'a self, seen: &Aabb, ops: &mut Vec<Op<'a>>) {
        let t = self.time;
        for (toy, s) in self.map.toys.iter().zip(&self.toys) {
            let k = seed_of(toy.p);
            if toy.beat != Beat::Steady && toy.beat.at(t, k, clamp01(self.rules.day)) < 0.5 {
                continue;
            }
            let (mut p, mut a) = (toy.p, 0.0);
            match toy.way {
                Way::Still => {}
                Way::Spin(w) => a = (t * w + k * TAU) % TAU,
                Way::Swing(far, s) => a = far * (t / s * TAU + k * TAU).sin(),
                Way::Glide(go, s) => p += go * (0.5 - 0.5 * ((t / s + k) * TAU).cos()),
                Way::Pass(go, s) => p += go * (t / s + k).fract(),
                Way::Orbit(r, w, from) => p += V2::from_ang((t * w + k * TAU + from) % TAU) * r,
            }
            let org = v2(toy.hold.0 * s.w as f32, toy.hold.1 * s.h as f32);
            if seen.hits(&Aabb::around(p, (s.w as f32).span(s.h as f32))) {
                ops.push(Op::Spr { s, p, org, rot: Rot::new(a), id: id::WALL, tint: 0, amount: 0, glow: 0 });
            }
        }
    }

    pub(super) fn draw_lives(&self, seen: &Aabb, ops: &mut Vec<Op>, dots: &mut Vec<Dot>, lights: &mut Vec<Light>) {
        let t = self.time;
        for l in &self.map.lives {
            let reach = l.go.len() + l.size * 6.0 + 40.0;
            if !seen.hits(&Aabb::around(l.p + l.go * 0.5, reach)) {
                continue;
            }
            let s = seed_of(l.p);
            let si = (s * 9999.0) as i32;
            match l.k {
                LiveK::Steam | LiveK::Smoke => {
                    let n = 8;
                    let much = if l.k == LiveK::Steam { 0.4 } else { 0.62 };
                    for i in 0..n {
                        let f = t / l.every + i as f32 / n as f32 + s;
                        let (round, u) = (f.floor() as i32, f.fract());
                        let h = hash2(round * 16 + i, si, 911);
                        let sway = (t * 1.1 + h * 9.0).sin() * l.size * 0.7 * u;
                        let p = l.p + l.go * (u * (1.25 - 0.25 * u)) + v2(sway, 0.0);
                        ops.push(Op::Puff { p, r: l.size * (0.45 + (0.9 + h * 0.6) * u), c: l.c, fill: (1.0 - u) * much * (u * 7.0).min(1.0) });
                    }
                }
                LiveK::Sparks => {
                    let f = t / l.every + s;
                    let (round, u) = (f.floor() as i32, f.fract() * l.every);
                    // Not on the dot every time.
                    let u = u - hash2(round, si, 919) * l.every * 0.4;
                    if !(0.0..1.1).contains(&u) {
                        continue;
                    }
                    if u < 0.16 {
                        lights.push(Light { p: l.p, r: 90.0, c: [0.8, 0.6, 0.3].map(|c| c * (1.0 - u / 0.16)) });
                    }
                    for i in 0..12 {
                        let (a, b) = (hash2(i, round, 929) - 0.5, hash2(i, round, 937));
                        let v = Rot::new(a * 1.7).mul(l.go) * (0.35 + 0.9 * b);
                        let life = 0.35 + 0.7 * hash2(i, round, 941);
                        if u > life {
                            continue;
                        }
                        let at = |u: f32| l.p + v * u + v2(0.0, 190.0 * u * u);
                        let p = at(u);
                        if !self.land.solid(p.x as i32, p.y as i32) {
                            ops.push(Op::Line { a: at((u - 0.03).max(0.0)), b: p, c: lit(if u < life * 0.5 { 0xffe08a } else { 0xe8722c }, 255), wide: 1 });
                        }
                    }
                }
                LiveK::Drip => {
                    let f = t / l.every + s;
                    let u = f.fract() * l.every;
                    let hang = 0.55;
                    let down = (l.go.y / 157.0).max(0.0).sqrt();
                    if u < hang {
                        dots.push(Dot { p: l.p, size: if u > 0.25 { 2 } else { 1 }, c: l.c });
                    } else if u < hang + down {
                        let k = u - hang;
                        let p = l.p + v2(0.0, 157.0 * k * k);
                        dots.push(Dot { p, size: 1, c: l.c });
                        dots.push(Dot { p: p - v2(0.0, 2.0), size: 1, c: l.c });
                    } else if u < hang + down + 0.3 {
                        let k = u - hang - down;
                        for (x, y) in [(-34.0, -50.0), (0.0, -66.0), (30.0, -46.0)] {
                            dots.push(Dot { p: l.p + l.go + v2(x * k, y * k + 190.0 * k * k), size: 1, c: l.c });
                        }
                    }
                }
                LiveK::Bubbles => {
                    for i in 0..7 {
                        let f = t / l.every * (0.8 + 0.4 * hash2(i, si, 947)) + i as f32 / 7.0;
                        let (round, u) = (f.floor() as i32, f.fract());
                        let h = hash2(round * 8 + i, si, 953);
                        let p = l.p + l.go * u + v2((h - 0.5) * l.size * 2.0 + (t * 3.0 + h * 8.0).sin() * 1.4, 0.0);
                        if h > 0.6 {
                            ops.push(Op::Ring { p, r: 1.0 + h * 1.6, thick: 1.0, c: l.c, fill: 1.0 });
                        } else {
                            dots.push(Dot { p, size: 1, c: l.c });
                        }
                    }
                }
                LiveK::Flame => {
                    let k = l.size;
                    let mut core = Vec::with_capacity(8);
                    for i in 0..7 {
                        let f = t * 1.7 + i as f32 / 7.0 + s;
                        let u = f.fract();
                        let h = hash2(f.floor() as i32 * 8 + i, si, 967) - 0.5;
                        let p = l.p + v2(h * k * (1.0 - u) + (t * 6.0 + i as f32).sin() * k * 0.2 * u, -u * k * 2.3);
                        let r = k * (0.62 - 0.5 * u);
                        ops.push(Op::Puff { p, r, c: lit(if u < 0.6 { 0xe8531f } else { 0xb8341d }, 255), fill: 1.0 - 0.6 * u });
                        if u < 0.55 {
                            core.push(Op::Puff { p: p + v2(0.0, r * 0.3), r: r * 0.62, c: lit(0xff962c, 255), fill: 1.0 });
                        }
                    }
                    for i in 0..3 {
                        let u = (t * 2.1 + i as f32 / 3.0 + s).fract();
                        core.push(Op::Puff { p: l.p + v2(0.0, k * 0.15 - u * k * 0.8), r: k * 0.3 * (1.0 - 0.7 * u), c: lit(0xffe48a, 255), fill: 1.0 });
                    }
                    ops.append(&mut core);
                    let b = Beat::Flicker.at(t, s, 1.0);
                    lights.push(Light { p: l.p - v2(0.0, k), r: 46.0 + k * 12.0, c: [0.85 * b, 0.46 * b, 0.17 * b] });
                }
                LiveK::Fall => {
                    let (w, h) = (l.size as i32, l.go.y);
                    let hot = l.c >> 24 != 0;
                    let shine = l.c & 0xff00_0000;
                    let (body, dark, white) = (l.c & 0xffffff, if hot { 0xb8341d } else { 0x2a5a80 }, if hot { 0xfff0b0 } else { 0xffffff });
                    if hot {
                        for i in 0..(h / 90.0) as i32 + 1 {
                            lights.push(Light { p: l.p + v2(0.0, i as f32 * 90.0), r: 110.0, c: [0.8, 0.42, 0.14] });
                        }
                    }
                    for x in 0..w {
                        let (a, b) = (hash2(x, si, 971), hash2(x, si, 977));
                        let edge = (x.min(w - 1 - x) as f32 / 4.0).min(1.0);
                        let at = l.p + v2(x as f32 - l.size * 0.5, (1.0 - edge) * 6.0 * a);
                        let base = mix(body, dark, if hot { 0.5 * a } else { 0.35 + 0.4 * a }) | shine;
                        ops.push(Op::Line { a: at, b: l.p + v2(x as f32 - l.size * 0.5, h), c: base, wide: 1 });
                        // Streaks that rush down, faster the further they have fallen.
                        for i in 0..3 {
                            let u = (t * (0.62 + 0.3 * b) / (h / 260.0).max(0.4).sqrt() + a + i as f32 / 3.0).fract();
                            let (y0, y1) = (u * u * h, (u + 0.09).min(1.0).powi(2) * h);
                            let p = v2(at.x, l.p.y);
                            ops.push(Op::Line { a: p + v2(0.0, y0), b: p + v2(0.0, y1), c: mix(body, white, 0.25 + 0.6 * b) | shine, wide: 1 });
                        }
                    }
                    for i in 0..6 {
                        let f = t * 0.9 + i as f32 / 6.0;
                        let (h2, u) = (hash2(f.floor() as i32 * 8 + i, si, 983), f.fract());
                        let p = l.p + l.go + v2((h2 - 0.5) * l.size * 1.5, -u * 16.0);
                        ops.push(Op::Puff { p, r: 4.0 + 9.0 * u, c: if hot { 0x5a4a50 } else { 0xdcecf4 }, fill: (1.0 - u) * if hot { 0.25 } else { 0.45 } });
                    }
                }
            }
        }
    }

    pub(super) fn draw_weather(&self, seen: &Aabb, ops: &mut Vec<Op>, dots: &mut Vec<Dot>, lights: &mut Vec<Light>) {
        let t = self.time;
        for (layer, a) in self.map.air.iter().enumerate() {
            // Everything hangs on a grid that moves along, one of it in some of the cells.
            let (cell, fall) = match a.k {
                AirK::Snow => (26.0, 44.0),
                AirK::Rain => (30.0, 620.0),
                AirK::Leaves => (120.0, 24.0),
                AirK::Motes => (46.0, 2.0),
                AirK::Fireflies => (110.0, 0.0),
                AirK::Embers => (80.0, -34.0),
            };
            let off = v2(a.wind * t, fall * t);
            let sd = 1000 + layer as u32 * 31;
            let (x0, x1) = (((seen.lo.x - off.x - 30.0) / cell).floor() as i32, ((seen.hi.x - off.x + 30.0) / cell).ceil() as i32);
            let (y0, y1) = (((seen.lo.y - off.y - 30.0) / cell).floor() as i32, ((seen.hi.y - off.y + 30.0) / cell).ceil() as i32);
            let mut shine = 0;
            for cy in y0..y1 {
                for cx in x0..x1 {
                    let h = hash2(cx, cy, sd);
                    if h >= a.n {
                        continue;
                    }
                    // What is left of the number is as good as a new one.
                    let h = h / a.n;
                    let (hx, hy) = (hash2(cx, cy, sd + 1), hash2(cx, cy, sd + 2));
                    let mut p = v2(cx as f32 + hx, cy as f32 + hy) * cell + off;
                    let slow = t * (0.5 + h) + hy * 40.0;
                    match a.k {
                        AirK::Snow => p.x += slow.sin() * 9.0,
                        AirK::Rain => {}
                        AirK::Leaves => p += v2((slow * 1.6).sin() * 22.0, (slow * 3.2).cos() * 7.0),
                        AirK::Motes => p += v2((slow * 0.7).sin() * 14.0, (slow * 0.5).cos() * 10.0),
                        AirK::Fireflies => p += v2((slow * 0.9).sin() * 40.0, (slow * 1.3).cos() * 24.0),
                        AirK::Embers => p.x += (slow * 2.0).sin() * 12.0,
                    }
                    if !self.open_air(p, a.inside) {
                        continue;
                    }
                    match a.k {
                        AirK::Snow => dots.push(Dot { p, size: 1 + (h > 0.72) as i32, c: a.c }),
                        AirK::Rain => {
                            let d = v2(a.wind, fall) * (0.012 + 0.01 * h);
                            ops.push(Op::Line { a: p - d, b: p, c: a.c, wide: 1 });
                        }
                        AirK::Leaves => {
                            let c = [a.c, mix(a.c, 0xe0a030, 0.5), mix(a.c, 0x803020, 0.4)][(h * 2.99) as usize];
                            let flat = (slow * 3.0).sin() > 0.0;
                            dots.push(Dot { p, size: 2, c });
                            dots.push(Dot { p: p + if flat { v2(2.0, 0.0) } else { v2(1.0, 1.0) }, size: 1 + flat as i32, c });
                        }
                        AirK::Motes => {
                            if (slow * 1.7).sin() > -0.2 {
                                dots.push(Dot { p, size: 1, c: a.c });
                            }
                        }
                        AirK::Fireflies => {
                            let k = (slow * 2.4).sin();
                            if k > 0.0 {
                                dots.push(Dot { p, size: 1 + (k > 0.6) as i32, c: lit(a.c, 255) });
                                shine += 1;
                                if shine < 24 {
                                    let (r, g, b) = rgb(a.c);
                                    lights.push(Light { p, r: 26.0, c: [r, g, b].map(|c| c as f32 / 255.0 * 0.4 * k) });
                                }
                            }
                        }
                        AirK::Embers => dots.push(Dot { p, size: 1, c: lit(a.c, 255) }),
                    }
                }
            }
        }
    }
}
