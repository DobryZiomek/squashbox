//! Vectors, rotations, boxes, random numbers and noise.
//!
//! World units are pixels and y points down, so what you simulate is exactly what you draw.

use std::ops::{Add, AddAssign, Div, Mul, MulAssign, Neg, Sub, SubAssign};

/// Pixels per metre. Only used to pick sensible physical constants.
pub const M: f32 = 32.0;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct V2 {
    pub x: f32,
    pub y: f32,
}

#[inline(always)]
pub const fn v2(x: f32, y: f32) -> V2 {
    V2 { x, y }
}

impl V2 {
    pub const ZERO: V2 = v2(0.0, 0.0);
    #[inline(always)]
    pub fn dot(self, o: V2) -> f32 {
        self.x * o.x + self.y * o.y
    }
    #[inline(always)]
    pub fn cross(self, o: V2) -> f32 {
        self.x * o.y - self.y * o.x
    }
    /// Rotated a quarter turn. `r.perp() * w` is the velocity of point `r` spinning at `w`.
    #[inline(always)]
    pub fn perp(self) -> V2 {
        v2(-self.y, self.x)
    }
    #[inline(always)]
    pub fn len2(self) -> f32 {
        self.dot(self)
    }
    #[inline(always)]
    pub fn len(self) -> f32 {
        self.len2().sqrt()
    }
    /// Unit vector, or zero for a zero vector.
    #[inline(always)]
    pub fn norm(self) -> V2 {
        self.norm_len().0
    }
    #[inline(always)]
    pub fn norm_len(self) -> (V2, f32) {
        let l = self.len();
        if l > 1e-9 {
            (self * (1.0 / l), l)
        } else {
            (V2::ZERO, 0.0)
        }
    }
    #[inline(always)]
    pub fn lerp(self, o: V2, t: f32) -> V2 {
        self + (o - self) * t
    }
    #[inline(always)]
    pub fn min(self, o: V2) -> V2 {
        v2(self.x.min(o.x), self.y.min(o.y))
    }
    #[inline(always)]
    pub fn max(self, o: V2) -> V2 {
        v2(self.x.max(o.x), self.y.max(o.y))
    }
    #[inline(always)]
    pub fn clamp_len(self, m: f32) -> V2 {
        let l = self.len();
        if l > m && l > 0.0 {
            self * (m / l)
        } else {
            self
        }
    }
    #[inline(always)]
    pub fn from_ang(a: f32) -> V2 {
        v2(a.cos(), a.sin())
    }
    #[inline(always)]
    pub fn ang(self) -> f32 {
        self.y.atan2(self.x)
    }
    #[inline(always)]
    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite()
    }
}

impl Add for V2 {
    type Output = V2;
    #[inline(always)]
    fn add(self, o: V2) -> V2 {
        v2(self.x + o.x, self.y + o.y)
    }
}
impl Sub for V2 {
    type Output = V2;
    #[inline(always)]
    fn sub(self, o: V2) -> V2 {
        v2(self.x - o.x, self.y - o.y)
    }
}
impl Div<f32> for V2 {
    type Output = V2;
    #[inline(always)]
    fn div(self, k: f32) -> V2 {
        self * (1.0 / k)
    }
}
impl Mul<f32> for V2 {
    type Output = V2;
    #[inline(always)]
    fn mul(self, s: f32) -> V2 {
        v2(self.x * s, self.y * s)
    }
}
impl Neg for V2 {
    type Output = V2;
    #[inline(always)]
    fn neg(self) -> V2 {
        v2(-self.x, -self.y)
    }
}
impl AddAssign for V2 {
    #[inline(always)]
    fn add_assign(&mut self, o: V2) {
        *self = *self + o;
    }
}
impl SubAssign for V2 {
    #[inline(always)]
    fn sub_assign(&mut self, o: V2) {
        *self = *self - o;
    }
}
impl MulAssign<f32> for V2 {
    #[inline(always)]
    fn mul_assign(&mut self, s: f32) {
        *self = *self * s;
    }
}

/// A rotation stored as cosine and sine.
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub struct Rot {
    pub c: f32,
    pub s: f32,
}

impl Default for Rot {
    fn default() -> Self {
        Rot::ID
    }
}

impl Rot {
    pub const ID: Rot = Rot { c: 1.0, s: 0.0 };
    #[inline(always)]
    pub fn new(a: f32) -> Rot {
        let (s, c) = a.sin_cos();
        Rot { c, s }
    }
    #[inline(always)]
    pub fn mul(self, v: V2) -> V2 {
        v2(self.c * v.x - self.s * v.y, self.s * v.x + self.c * v.y)
    }
    #[inline(always)]
    pub fn inv_mul(self, v: V2) -> V2 {
        v2(self.c * v.x + self.s * v.y, -self.s * v.x + self.c * v.y)
    }
    pub fn ang(self) -> f32 {
        self.s.atan2(self.c)
    }
    /// The rotation that takes `self`'s frame to `o`'s frame.
    #[inline(always)]
    pub fn to(self, o: Rot) -> Rot {
        Rot { c: self.c * o.c + self.s * o.s, s: self.c * o.s - self.s * o.c }
    }
}

/// Position plus rotation.
#[derive(Clone, Copy, Debug, Default)]
pub struct Xf {
    pub p: V2,
    pub q: Rot,
}

impl Xf {
    #[inline(always)]
    pub fn at(self, v: V2) -> V2 {
        self.p + self.q.mul(v)
    }
    #[inline(always)]
    pub fn inv(self, v: V2) -> V2 {
        self.q.inv_mul(v - self.p)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct Aabb {
    pub lo: V2,
    pub hi: V2,
}

impl Aabb {
    pub fn new(x0: f32, y0: f32, x1: f32, y1: f32) -> Aabb {
        Aabb { lo: v2(x0, y0), hi: v2(x1, y1) }
    }
    pub fn around(c: V2, r: f32) -> Aabb {
        Aabb { lo: c - v2(r, r), hi: c + v2(r, r) }
    }
    #[inline(always)]
    pub fn hits(&self, o: &Aabb) -> bool {
        // Bitwise and keeps this branch-free, which matters in the broadphase.
        (self.lo.x <= o.hi.x) & (o.lo.x <= self.hi.x) & (self.lo.y <= o.hi.y) & (o.lo.y <= self.hi.y)
    }
    #[inline(always)]
    pub fn has(&self, p: V2) -> bool {
        p.x >= self.lo.x && p.x <= self.hi.x && p.y >= self.lo.y && p.y <= self.hi.y
    }
    #[inline(always)]
    pub fn union(&self, o: &Aabb) -> Aabb {
        Aabb { lo: self.lo.min(o.lo), hi: self.hi.max(o.hi) }
    }
    #[inline(always)]
    pub fn grow(&self, m: f32) -> Aabb {
        Aabb { lo: self.lo - v2(m, m), hi: self.hi + v2(m, m) }
    }
    pub fn center(&self) -> V2 {
        (self.lo + self.hi) * 0.5
    }
    pub fn size(&self) -> V2 {
        self.hi - self.lo
    }
}

/// Small, fast, seedable random numbers (xoroshiro-style mixing on a 64-bit state).
#[derive(Clone, Debug)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xD1B5_4A32_D192_ED03)
    }
    #[inline]
    pub fn u32(&mut self) -> u32 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        (z >> 32) as u32
    }
    /// 0.0 up to (not including) 1.0
    #[inline]
    pub fn f(&mut self) -> f32 {
        (self.u32() >> 8) as f32 * (1.0 / 16_777_216.0)
    }
    #[inline]
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
    /// -1.0 to 1.0
    #[inline]
    pub fn sf(&mut self) -> f32 {
        self.f() * 2.0 - 1.0
    }
    #[inline]
    pub fn below(&mut self, n: usize) -> usize {
        if n == 0 {
            0
        } else {
            self.u32() as usize % n
        }
    }
    #[inline]
    pub fn chance(&mut self, p: f32) -> bool {
        self.f() < p
    }
    /// A random direction with length up to 1.
    pub fn in_disc(&mut self) -> V2 {
        V2::from_ang(self.f() * std::f32::consts::TAU) * self.f().sqrt()
    }
    pub fn state(&self) -> u64 {
        self.0
    }
    pub fn from_state(s: u64) -> Rng {
        Rng(s)
    }
}

/// Hash two integers to 0..1. The basis for every texture in the game.
#[inline]
pub fn hash2(x: i32, y: i32, seed: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77) ^ seed.wrapping_mul(0xC2B2_AE3D);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^= h >> 15;
    (h >> 8) as f32 * (1.0 / 16_777_216.0)
}

/// Smooth value noise, 0..1.
pub fn noise2(x: f32, y: f32, seed: u32) -> f32 {
    let (fx, fy) = (x.floor(), y.floor());
    let (ix, iy) = (fx as i32, fy as i32);
    let (tx, ty) = (x - fx, y - fy);
    let (sx, sy) = (tx * tx * (3.0 - 2.0 * tx), ty * ty * (3.0 - 2.0 * ty));
    let a = hash2(ix, iy, seed);
    let b = hash2(ix + 1, iy, seed);
    let c = hash2(ix, iy + 1, seed);
    let d = hash2(ix + 1, iy + 1, seed);
    let top = a + (b - a) * sx;
    let bot = c + (d - c) * sx;
    top + (bot - top) * sy
}

/// Several octaves of [`noise2`], 0..1.
pub fn fbm(x: f32, y: f32, octaves: u32, seed: u32) -> f32 {
    let (mut sum, mut amp, mut norm, mut f) = (0.0, 0.5, 0.0, 1.0);
    for i in 0..octaves {
        sum += noise2(x * f, y * f, seed.wrapping_add(i * 101)) * amp;
        norm += amp;
        amp *= 0.5;
        f *= 2.03;
    }
    sum / norm
}

#[inline(always)]
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
#[inline(always)]
pub fn clamp01(x: f32) -> f32 {
    x.clamp(0.0, 1.0)
}
/// Pythagoras. Shorter than the one in the standard library, which has to ask the system: newer Linux
/// ones answer with a function that older ones don't have, and such a program wouldn't start there.
pub trait Span {
    fn span(self, other: f32) -> f32;
}
impl Span for f32 {
    #[inline(always)]
    fn span(self, other: f32) -> f32 {
        (self * self + other * other).sqrt()
    }
}
/// Wrap an angle to -pi..pi.
#[inline]
pub fn wrap_ang(a: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    let r = (a + PI).rem_euclid(TAU) - PI;
    if r.is_finite() {
        r
    } else {
        0.0
    }
}
/// Move `a` towards `b` by at most `d`.
#[inline(always)]
pub fn approach(a: f32, b: f32, d: f32) -> f32 {
    if a < b {
        (a + d).min(b)
    } else {
        (a - d).max(b)
    }
}
