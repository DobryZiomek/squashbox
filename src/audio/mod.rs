//! Sound: a bank of synthesised effects, a small band, and the mixer that plays them.
//!
//! The game thread fills a [`Desk`] once per frame; the sound card's thread owns the [`Mixer`] and
//! picks the desk's contents up whenever it can get the lock without waiting.

pub mod bank;
pub mod music;
pub mod synth;

pub use bank::{Bank, Sfx};
pub use music::Tune;

use crate::math::*;
use music::Hall;
use std::sync::{Arc, Mutex, OnceLock};
use synth::RATE;

/// Play something once.
#[derive(Clone, Copy, Debug)]
pub struct Shot {
    pub s: Sfx,
    /// -1 (left) to 1 (right).
    pub pan: f32,
    pub vol: f32,
    pub pitch: f32,
    /// 1 = clear, towards 0 = muffled by distance.
    pub clear: f32,
}

/// Keep something playing for as long as it is listed. `key` tells voices apart.
#[derive(Clone, Copy, Debug)]
pub struct Hold {
    pub key: u32,
    pub s: Sfx,
    pub pan: f32,
    pub vol: f32,
    pub pitch: f32,
}

/// What the game wants to hear.
#[derive(Default)]
pub struct Desk {
    pub shots: Vec<Shot>,
    pub holds: Vec<Hold>,
    pub tune: Option<Tune>,
    /// Volumes, 0..1.
    pub master: f32,
    pub effects: f32,
    pub music: f32,
    /// World speed: slow motion drops the pitch.
    pub speed: f32,
    /// Echo strength of the current place.
    pub room: f32,
    /// 0 = normal, 1 = head under water or paused.
    pub muffle: f32,
    /// A gramophone somewhere in the world: volume and pan.
    pub gramophone: Option<(f32, f32)>,
    fresh: bool,
}

impl Desk {
    pub fn commit(&mut self) {
        self.fresh = true;
    }

    /// Nothing more to hear, until somebody asks for something again.
    pub fn hush(&mut self) {
        self.shots.clear();
        self.holds.clear();
        (self.tune, self.gramophone) = (None, None);
        self.commit();
    }
}

pub type SharedDesk = Arc<Mutex<Desk>>;

struct Voice {
    clip: u32,
    at: f64,
    step: f64,
    gain: [f32; 2],
    want: [f32; 2],
    /// Low-pass amount and state.
    clear: f32,
    lp: f32,
    key: Option<u32>,
    listed: bool,
}

const VOICES: usize = 56;

pub struct Mixer {
    desk: SharedDesk,
    bank: Arc<OnceLock<Bank>>,
    tunes: [Arc<OnceLock<Vec<i16>>>; 3],
    voices: Vec<Voice>,
    hall: Hall,
    rng: Rng,
    shots: Vec<Shot>,
    holds: Vec<Hold>,
    tune: Option<Tune>,
    /// Play position and loudness of each tune, so they cross-fade.
    song: [(f64, f32); 3],
    gram: (f64, f32, f32, f32, Hall),
    gram_want: Option<(f32, f32)>,
    vol: [f32; 3],
    speed: f32,
    room: f32,
    muffle: f32,
    duck: f32,
    out_lp: [f32; 2],
}

impl Mixer {
    /// Starts rendering all sounds in the background and returns straight away.
    pub fn new(desk: SharedDesk) -> Mixer {
        let bank = Arc::new(OnceLock::new());
        let tunes: [Arc<OnceLock<Vec<i16>>>; 3] = Default::default();
        #[cfg(not(target_arch = "wasm32"))]
        {
            let (b, t) = (bank.clone(), tunes.clone());
            std::thread::spawn(move || {
                let _ = b.set(Bank::render());
                for (i, t) in t.iter().enumerate() {
                    let _ = t.set(music::render(Tune::ALL[i]));
                }
            });
        }
        #[cfg(target_arch = "wasm32")]
        let _ = bank.set(Bank::render());
        Mixer {
            desk,
            bank,
            tunes,
            voices: Vec::new(),
            hall: Hall::new(0.7),
            rng: Rng::new(5),
            shots: Vec::new(),
            holds: Vec::new(),
            tune: None,
            song: [(0.0, 0.0); 3],
            gram: (0.0, 0.0, 0.0, 0.0, Hall::new(0.5)),
            gram_want: None,
            vol: [0.0; 3],
            speed: 1.0,
            room: 0.1,
            muffle: 0.0,
            duck: 1.0,
            out_lp: [0.0; 2],
        }
    }

    fn take_orders(&mut self, rate: f32) {
        let Some(bank) = self.bank.get() else { return };
        if let Ok(mut d) = self.desk.try_lock() {
            if d.fresh {
                d.fresh = false;
                std::mem::swap(&mut self.shots, &mut d.shots);
                std::mem::swap(&mut self.holds, &mut d.holds);
                d.shots.clear();
                d.holds.clear();
                self.tune = d.tune;
                self.vol = [d.master, d.effects, d.music];
                self.speed = d.speed;
                self.room = d.room;
                self.muffle = d.muffle;
                self.gram_want = d.gramophone;
            } else {
                return;
            }
        } else {
            return;
        }
        let pan = |vol: f32, p: f32| {
            let p = p.clamp(-1.0, 1.0) * 0.8;
            [vol * (1.0 - p).min(1.0), vol * (1.0 + p).min(1.0)]
        };
        let base = RATE as f64 / rate as f64;
        for s in self.shots.drain(..) {
            let g = pan(s.vol, s.pan);
            let clip = bank.pick(s.s, self.rng.u32() >> 8);
            let step = base * (s.pitch * self.rng.range(0.95, 1.06)) as f64;
            self.voices.push(Voice { clip, at: 0.0, step, gain: g, want: g, clear: s.clear, lp: 0.0, key: None, listed: true });
        }
        for v in &mut self.voices {
            v.listed = v.key.is_none();
        }
        for h in self.holds.drain(..) {
            let clip = bank.pick(h.s, 0);
            let g = pan(h.vol, h.pan);
            let step = base * h.pitch as f64;
            match self.voices.iter_mut().find(|v| v.key == Some(h.key) && v.clip == clip) {
                Some(v) => {
                    v.want = g;
                    v.step = step;
                    v.listed = true;
                }
                None => {
                    // Start loops at a random point so two machines don't hum in lockstep.
                    let at = self.rng.f() as f64 * bank.clip(clip).len() as f64;
                    self.voices.push(Voice { clip, at, step, gain: [0.0; 2], want: g, clear: 1.0, lp: 0.0, key: Some(h.key), listed: true });
                }
            }
        }
        for v in &mut self.voices {
            if !v.listed {
                v.want = [0.0; 2];
            }
        }
        // Too much going on: drop whatever is quietest.
        if self.voices.len() > VOICES {
            self.voices.sort_by(|a, b| {
                let f = |v: &Voice| v.want[0] + v.want[1] + if v.key.is_some() { 0.25 } else { 0.0 };
                f(b).total_cmp(&f(a))
            });
            self.voices.truncate(VOICES);
        }
    }

    /// Fill an interleaved stereo buffer.
    pub fn fill(&mut self, out: &mut [f32], rate: f32) {
        self.take_orders(rate);
        out.fill(0.0);
        let frames = out.len() / 2;
        let Some(bank) = self.bank.get() else { return };
        let dt = 1.0 / rate;

        let sfx = self.vol[0] * self.vol[1];
        let smooth = 1.0 - (-dt * 90.0f32).exp();
        let speed = self.speed.clamp(0.05, 2.0) as f64;
        for v in &mut self.voices {
            let clip = bank.clip(v.clip);
            let n = clip.len();
            let looped = v.key.is_some();
            let k = 0.06 + 0.94 * v.clear * v.clear;
            // Slow motion bends pitch down, but not all the way or it turns to mud.
            let step = v.step * (0.35 + 0.65 * speed);
            for f in out.chunks_exact_mut(2) {
                let i = v.at as usize;
                if i + 1 >= n {
                    if !looped {
                        break;
                    }
                    v.at -= (n - 1) as f64;
                    continue;
                }
                let t = (v.at - i as f64) as f32;
                let (a, b) = (clip[i] as f32, clip[i + 1] as f32);
                v.lp += (a + (b - a) * t - v.lp) * k;
                let x = v.lp * (1.0 / 32768.0) * sfx;
                v.gain[0] += (v.want[0] - v.gain[0]) * smooth;
                v.gain[1] += (v.want[1] - v.gain[1]) * smooth;
                f[0] += x * v.gain[0];
                f[1] += x * v.gain[1];
                v.at += step;
            }
        }
        self.voices.retain(|v| {
            let n = bank.clip(v.clip).len();
            if v.key.is_some() {
                v.listed || v.gain[0] + v.gain[1] > 0.0005
            } else {
                (v.at as usize) + 1 < n
            }
        });

        // Reverb on effects only; music brings its own.
        for f in out.chunks_exact_mut(2) {
            let (l, r) = self.hall.run(f[0], f[1]);
            f[0] += l * self.room;
            f[1] += r * self.room;
        }

        let music = self.vol[0] * self.vol[2] * 0.55;
        for (k, tune) in Tune::ALL.into_iter().enumerate() {
            let want = if self.tune == Some(tune) { 1.0 } else { 0.0 };
            if want == 0.0 && self.song[k].1 < 0.001 {
                self.song[k] = (0.0, 0.0);
                continue;
            }
            let Some(pcm) = self.tunes[k].get() else { continue };
            let fade = dt / 1.6;
            for f in out.chunks_exact_mut(2) {
                let s = &mut self.song[k];
                s.1 += (want - s.1).clamp(-fade, fade);
                let (l, r) = stereo(pcm, &mut s.0, (RATE / rate) as f64);
                f[0] += l * s.1 * music;
                f[1] += r * s.1 * music;
            }
        }

        // The gramophone plays "Juice" through a tin horn.
        let want = self.gram_want.unwrap_or((0.0, 0.0));
        if want.0 > 0.0 || self.gram.1 > 0.001 {
            if let Some(pcm) = self.tunes[2].get() {
                let mut hp = self.gram.2;
                let mut lp = self.gram.3;
                for f in out.chunks_exact_mut(2) {
                    self.gram.1 += (want.0 - self.gram.1) * smooth * 0.2;
                    let (l, r) = stereo(pcm, &mut self.gram.0, (RATE / rate) as f64 * (0.35 + 0.65 * speed));
                    let x = (l + r) * 0.5 + self.rng.sf() * 0.004;
                    hp += (x - hp) * 0.09;
                    lp += (((x - hp) * 2.4).tanh() - lp) * 0.34;
                    let (a, b) = self.gram.4.run(lp, lp);
                    let g = self.gram.1 * sfx * 0.8;
                    f[0] += (lp + a * 0.2) * g * (1.0 - want.1.max(0.0) * 0.8);
                    f[1] += (lp + b * 0.2) * g * (1.0 + want.1.min(0.0) * 0.8);
                }
                self.gram.2 = hp;
                self.gram.3 = lp;
            }
        }

        // A limiter that ducks everything for a moment instead of clipping.
        let open = 1.0 - self.muffle.clamp(0.0, 1.0) * 0.93;
        for i in 0..frames {
            let f = &mut out[i * 2..i * 2 + 2];
            let peak = f[0].abs().max(f[1].abs());
            let need = if peak > 0.9 { 0.9 / peak } else { 1.0 };
            if need < self.duck {
                self.duck = need;
            } else {
                self.duck += (1.0 - self.duck) * dt * 5.0;
            }
            for c in 0..2 {
                let x = f[c] * self.duck;
                self.out_lp[c] += (x - self.out_lp[c]) * open;
                f[c] = if open > 0.999 { x } else { self.out_lp[c] };
            }
        }
    }

    pub fn ready(&self) -> bool {
        self.bank.get().is_some()
    }
}

#[inline]
fn stereo(pcm: &[i16], at: &mut f64, step: f64) -> (f32, f32) {
    let n = pcm.len() / 2;
    let i = *at as usize % n;
    let j = (i + 1) % n;
    let t = (*at - at.floor()) as f32;
    *at += step;
    if *at >= n as f64 {
        *at -= n as f64;
    }
    let f = |c: usize| {
        let (a, b) = (pcm[i * 2 + c] as f32, pcm[j * 2 + c] as f32);
        (a + (b - a) * t) * (1.0 / 32768.0)
    };
    (f(0), f(1))
}

/// Write a 16-bit WAV file, for listening to sounds outside the game.
pub fn save_wav(path: &str, channels: u16, pcm: &[i16]) -> std::io::Result<()> {
    let bytes = (pcm.len() * 2) as u32;
    let rate = RATE as u32;
    let mut v = Vec::with_capacity(pcm.len() * 2 + 44);
    v.extend(b"RIFF");
    v.extend((36 + bytes).to_le_bytes());
    v.extend(b"WAVEfmt ");
    v.extend(16u32.to_le_bytes());
    v.extend(1u16.to_le_bytes());
    v.extend(channels.to_le_bytes());
    v.extend(rate.to_le_bytes());
    v.extend((rate * channels as u32 * 2).to_le_bytes());
    v.extend((channels * 2).to_le_bytes());
    v.extend(16u16.to_le_bytes());
    v.extend(b"data");
    v.extend(bytes.to_le_bytes());
    v.extend(pcm.iter().flat_map(|x| x.to_le_bytes()));
    std::fs::write(path, v)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Run the real mixer for a while with a busy desk and make sure nothing blows up.
    #[test]
    fn mixer_stays_finite_and_in_range() {
        let desk: SharedDesk = Default::default();
        let mut m = Mixer::new(desk.clone());
        while !m.ready() {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        let mut buf = vec![0.0f32; 1024];
        let mut loud = 0.0f32;
        for k in 0..260u32 {
            {
                let mut d = desk.lock().unwrap();
                (d.master, d.effects, d.music, d.speed, d.room) = (1.0, 1.0, 1.0, if k > 120 { 0.2 } else { 1.0 }, 0.4);
                for j in 0..6 {
                    let s = Sfx::ALL[((k * 6 + j) as usize) % Sfx::ALL.len()];
                    if s.looped() {
                        d.holds.push(Hold { key: s as u32, s, pan: 0.3, vol: 0.8, pitch: 1.0 });
                    } else {
                        d.shots.push(Shot { s, pan: -0.5, vol: 1.0, pitch: 1.0, clear: 1.0 });
                    }
                }
                d.commit();
            }
            m.fill(&mut buf, 48000.0);
            for x in &buf {
                assert!(x.is_finite());
                loud = loud.max(x.abs());
            }
        }
        assert!(loud > 0.2 && loud <= 1.0, "peak {loud}");
        assert!(m.voices.len() <= VOICES);
        // With an empty desk everything fades out, at normal speed within the longest clip.
        for _ in 0..900 {
            let mut d = desk.lock().unwrap();
            d.speed = 1.0;
            d.commit();
            drop(d);
            m.fill(&mut buf, 48000.0);
        }
        assert!(m.voices.is_empty(), "{} voices left", m.voices.len());
    }

    /// Loudness of a second of sound with nothing but a gramophone (or not even that).
    #[test]
    fn gramophone_plays_and_slows_down() {
        let desk: SharedDesk = Default::default();
        let mut m = Mixer::new(desk.clone());
        while m.tunes[2].get().is_none() {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        let mut second = |gram: Option<(f32, f32)>, speed: f32| {
            let from = m.gram.0;
            let (mut buf, mut sum) = (vec![0.0f32; 1024], 0.0);
            for _ in 0..94 {
                {
                    let mut d = desk.lock().unwrap();
                    (d.master, d.effects, d.music, d.speed, d.gramophone) = (1.0, 1.0, 1.0, speed, gram);
                    d.commit();
                }
                m.fill(&mut buf, 48000.0);
                sum += buf.iter().map(|x| x * x).sum::<f32>();
            }
            ((sum / (94.0 * 1024.0)).sqrt(), m.gram.0 - from)
        };
        let silence = second(None, 1.0).0;
        second(Some((0.8, 0.0)), 1.0);
        let (loud, far) = second(Some((0.8, 0.0)), 1.0);
        second(Some((0.8, 0.0)), 0.25);
        let slow = second(Some((0.8, 0.0)), 0.25).1;
        second(None, 1.0);
        let after = second(None, 1.0).0;
        assert!(loud > 0.03 && silence < 0.001 && after < 0.002, "on {loud}, before {silence}, after {after}");
        assert!(slow > 0.0 && slow < far * 0.7, "played {far} samples a second, {slow} in slow motion");
    }
}
