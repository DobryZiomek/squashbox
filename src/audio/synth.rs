//! A small synthesiser. Every sound in the game is computed from these few building blocks.

use crate::math::*;
use std::f32::consts::TAU;

pub const RATE: f32 = 44100.0;

/// A mono sound being built up.
pub struct Buf {
    pub v: Vec<f32>,
    pub rng: Rng,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Wave {
    Sine,
    Tri,
    Saw,
    Square,
    Pulse,
}

impl Wave {
    /// Value at a phase of 0..1.
    #[inline]
    pub fn at(self, p: f32) -> f32 {
        match self {
            Wave::Sine => (p * TAU).sin(),
            Wave::Tri => 1.0 - 4.0 * (p - 0.5).abs(),
            Wave::Saw => 1.0 - 2.0 * p,
            Wave::Square => (if p < 0.5 { 0.7f32 } else { -0.7 }) + 0.0,
            Wave::Pulse => if p < 0.18 { 1.0 } else { -0.22 },
        }
    }
}

/// Attack time and decay speed (seconds to fall to about 5%).
#[inline]
pub fn env(t: f32, attack: f32, decay: f32) -> f32 {
    let a = if attack > 0.0 { (t / attack).min(1.0) } else { 1.0 };
    a * (-3.0 * (t - attack).max(0.0) / decay).exp()
}

/// State-variable filter: low, band and high outputs at once.
#[derive(Clone, Copy, Default)]
pub struct Svf {
    a: f32,
    b: f32,
}
impl Svf {
    #[inline]
    pub fn run(&mut self, x: f32, hz: f32, q: f32) -> (f32, f32, f32) {
        let g = (std::f32::consts::PI * (hz / RATE).clamp(0.0002, 0.45)).tan();
        let k = 1.0 / q.max(0.3);
        let a1 = 1.0 / (1.0 + g * (g + k));
        let v3 = x - self.b;
        let v1 = a1 * self.a + g * a1 * v3;
        let v2 = self.b + g * v1;
        self.a = 2.0 * v1 - self.a;
        self.b = 2.0 * v2 - self.b;
        (v2, v1, x - k * v1 - v2)
    }
}

fn slide(a: f32, b: f32, t: f32) -> f32 {
    a * (b / a).powf(clamp01(t))
}

impl Buf {
    pub fn new(sec: f32, seed: u32) -> Buf {
        Buf { v: vec![0.0; (sec * RATE) as usize], rng: Rng::new(seed as u64 * 7919 + 13) }
    }
    fn span(&self, at: f32, len: f32) -> std::ops::Range<usize> {
        let a = ((at * RATE) as usize).min(self.v.len());
        a..(a + (len * RATE) as usize).min(self.v.len())
    }

    /// Ringing partials: (frequency, loudness, seconds to fade).
    pub fn ring(&mut self, at: f32, modes: &[(f32, f32, f32)]) -> &mut Self {
        for &(hz, amp, dec) in modes {
            let phase = self.rng.f();
            let r = self.span(at, dec * 2.4);
            for (i, x) in self.v[r].iter_mut().enumerate() {
                let t = i as f32 / RATE;
                *x += (phase * 0.2 + hz * t * TAU).sin() * amp * env(t, 0.0006, dec);
            }
        }
        self
    }

    /// Filtered noise whose band slides from `from` to `to` hertz.
    #[allow(clippy::too_many_arguments)]
    pub fn hiss(&mut self, at: f32, attack: f32, decay: f32, from: f32, to: f32, q: f32, amp: f32, band: Band) -> &mut Self {
        let len = attack + decay * 1.7;
        let r = self.span(at, len);
        let mut f = Svf::default();
        for i in r.clone() {
            let t = (i - r.start) as f32 / RATE;
            let (lo, mid, hi) = f.run(self.rng.sf(), slide(from, to, t / len), q);
            let s = match band {
                Band::Low => lo,
                Band::Mid => mid,
                Band::High => hi,
            };
            self.v[i] += s * amp * env(t, attack, decay);
        }
        self
    }

    /// A tone gliding from `from` to `to` hertz.
    #[allow(clippy::too_many_arguments)]
    pub fn tone(&mut self, at: f32, attack: f32, decay: f32, from: f32, to: f32, w: Wave, amp: f32) -> &mut Self {
        let len = attack + decay * 1.7;
        let r = self.span(at, len);
        let mut p = 0.0f32;
        for (i, x) in self.v[r].iter_mut().enumerate() {
            let t = i as f32 / RATE;
            p = (p + slide(from, to, t / (attack + decay)) / RATE).fract();
            *x += w.at(p) * amp * env(t, attack, decay);
        }
        self
    }

    /// Lots of tiny clicks, like crackling or gravel.
    pub fn crackle(&mut self, at: f32, len: f32, per_sec: f32, lo: f32, hi: f32, amp: f32) -> &mut Self {
        let n = (len * per_sec) as usize;
        for _ in 0..n {
            let f = self.rng.f();
            let t = at + f * f * len;
            let hz = slide(lo, hi, self.rng.f());
            let a = amp * (1.0 - f * 0.8) * self.rng.range(0.3, 1.0);
            let d = self.rng.range(0.004, 0.016);
            self.ring(t, &[(hz, a, d), (hz * 1.7, a * 0.5, d * 0.6)]);
        }
        self
    }

    /// A voice made of a buzz pushed through three vowel resonances.
    #[allow(clippy::too_many_arguments)]
    pub fn voice(&mut self, at: f32, len: f32, pitch: &[f32], vowels: &[[f32; 3]], breath: f32, amp: f32) -> &mut Self {
        let r = self.span(at, len);
        let n = r.len().max(1) as f32;
        let mut f = [Svf::default(); 3];
        let mut p = 0.0f32;
        let along = |v: &[f32], t: f32| {
            let x = t * (v.len() - 1) as f32;
            let i = (x as usize).min(v.len().saturating_sub(2));
            lerp(v[i], v[(i + 1).min(v.len() - 1)], x - i as f32)
        };
        for i in r.clone() {
            let k = (i - r.start) as f32 / n;
            let t = (i - r.start) as f32 / RATE;
            let hz = along(pitch, k) * (1.0 + (t * 38.0).sin() * 0.018);
            p = (p + hz / RATE).fract();
            let src = (Wave::Pulse.at(p) * (1.0 - breath) + self.rng.sf() * breath) * (k * 14.0).min(1.0) * ((1.0 - k) * 5.0).min(1.0);
            let mut out = 0.0;
            for j in 0..3 {
                let hz = along(&vowels.iter().map(|v| v[j]).collect::<Vec<_>>(), k);
                out += f[j].run(src, hz, [6.0, 8.0, 9.0][j]).1 * [1.0, 0.62, 0.3][j];
            }
            self.v[i] += out * amp;
        }
        self
    }

    pub fn drive(&mut self, k: f32) -> &mut Self {
        for x in &mut self.v {
            *x = (*x * k).tanh();
        }
        self
    }
    pub fn low(&mut self, hz: f32) -> &mut Self {
        let mut f = Svf::default();
        for x in &mut self.v {
            *x = f.run(*x, hz, 0.7).0;
        }
        self
    }
    pub fn high(&mut self, hz: f32) -> &mut Self {
        let mut f = Svf::default();
        for x in &mut self.v {
            *x = f.run(*x, hz, 0.7).2;
        }
        self
    }
    pub fn echo(&mut self, time: f32, keep: f32) -> &mut Self {
        let d = (time * RATE) as usize;
        for i in d..self.v.len() {
            self.v[i] += self.v[i - d] * keep;
        }
        self
    }
    /// Like `seamless`, for steady tones that repeat exactly once per kept second.
    pub fn join(&mut self, blend: f32) -> &mut Self {
        let n = ((blend * RATE) as usize).min(self.v.len() / 2);
        let keep = self.v.len() - n;
        for i in 0..n {
            let k = i as f32 / n as f32;
            self.v[i] = self.v[i] * k + self.v[keep + i] * (1.0 - k);
        }
        self.v.truncate(keep);
        self
    }
    /// Make the end of a noisy sound run into its beginning so it can loop.
    pub fn seamless(&mut self, blend: f32) -> &mut Self {
        let n = ((blend * RATE) as usize).min(self.v.len() / 2);
        let keep = self.v.len() - n;
        for i in 0..n {
            let k = i as f32 / n as f32;
            // Equal power, since noise adds up that way.
            self.v[i] = self.v[i] * k.sqrt() + self.v[keep + i] * (1.0 - k).sqrt();
        }
        self.v.truncate(keep);
        self
    }
    /// Bring the loudest sample to `peak`.
    pub fn norm(&mut self, peak: f32) -> &mut Self {
        let m = self.v.iter().fold(1e-6f32, |a, x| a.max(x.abs()));
        let k = peak / m;
        self.v.iter_mut().for_each(|x| *x *= k);
        self
    }
    /// Trim silence, soften the last few milliseconds and convert to 16 bit.
    pub fn done(&mut self) -> Vec<i16> {
        let end = self.v.iter().rposition(|x| x.abs() > 0.0012).map_or(1, |i| i + 1);
        self.v.truncate(end);
        let tail = 300.min(end);
        for i in 0..tail {
            self.v[end - 1 - i] *= i as f32 / tail as f32;
        }
        self.pcm()
    }
    /// Convert without touching the ends, for loops.
    pub fn pcm(&self) -> Vec<i16> {
        self.v.iter().map(|x| (x.clamp(-1.0, 1.0) * 32767.0) as i16).collect()
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Band {
    Low,
    Mid,
    High,
}
