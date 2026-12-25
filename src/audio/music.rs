//! Three original tunes, written as text and played by a tiny band of synthesised instruments.
//!
//! Notes look like `f#5.3`: name, octave, length in steps. `-` is a rest, `|` is only for reading.

use super::synth::*;
use crate::jobs;
use crate::math::*;
use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tune {
    /// Title screen: a crooked little waltz.
    Patchwork,
    /// Sandbox: slow, spacious, a bit lonely.
    HollowHours,
    /// Sandbox, livelier.
    Juice,
}

impl Tune {
    pub const ALL: [Tune; 3] = [Tune::Patchwork, Tune::HollowHours, Tune::Juice];
    pub fn title(self) -> &'static str {
        match self {
            Tune::Patchwork => "Patchwork",
            Tune::HollowHours => "Hollow Hours",
            Tune::Juice => "Juice",
        }
    }
}

#[derive(Clone, Copy)]
enum Voice {
    Celesta,
    Kalimba,
    Pluck,
    Bass,
    Reed,
    Pad,
    Chip,
    Kick,
    Snare,
    Brush,
    Hat,
    Block,
}

#[derive(Clone, Copy)]
struct Note {
    at: f32,
    len: f32,
    hz: f32,
    vel: f32,
    pan: f32,
    v: Voice,
}

fn hz(midi: f32) -> f32 {
    440.0 * ((midi - 69.0) / 12.0).exp2()
}

/// `f#5` to a MIDI number.
fn pitch(s: &str) -> Option<f32> {
    let b = s.as_bytes();
    let base = match b.first()? {
        b'c' => 0,
        b'd' => 2,
        b'e' => 4,
        b'f' => 5,
        b'g' => 7,
        b'a' => 9,
        b'b' => 11,
        _ => return None,
    };
    let (shift, rest) = match b.get(1) {
        Some(b'#') => (1, &s[2..]),
        Some(b'b') => (-1, &s[2..]),
        _ => (0, &s[1..]),
    };
    Some((base + shift + (rest.parse::<i32>().ok()? + 1) * 12) as f32)
}

/// Read a melody: (start step, length in steps, midi pitch).
fn melody(text: &str) -> Vec<(f32, f32, f32)> {
    let mut at = 0.0;
    let mut out = Vec::new();
    for tok in text.split_whitespace().filter(|t| *t != "|") {
        let (name, len) = tok.split_once('.').unwrap_or((tok, "1"));
        let len: f32 = len.parse().unwrap_or(1.0);
        if let Some(p) = pitch(name) {
            out.push((at, len, p));
        }
        at += len;
    }
    out
}

/// Chord name to root and intervals.
fn chord(s: &str) -> (f32, Vec<f32>) {
    let cut = if s.as_bytes().get(1).is_some_and(|c| *c == b'#' || *c == b'b') { 2 } else { 1 };
    let root = pitch(&format!("{}3", s[..cut].to_lowercase())).unwrap_or(48.0);
    let iv: &[i32] = match &s[cut..] {
        "m" => &[0, 3, 7],
        "m7" => &[0, 3, 7, 10],
        "7" => &[0, 4, 7, 10],
        "maj7" => &[0, 4, 7, 11],
        "sus" => &[0, 5, 7],
        _ => &[0, 4, 7],
    };
    (root, iv.iter().map(|x| *x as f32).collect())
}

impl Note {
    /// The first sample.
    fn begins(&self) -> usize {
        (self.at * RATE) as usize
    }
}

struct Song {
    notes: Vec<Note>,
    step: f32,
    rng: Rng,
}

impl Song {
    fn new(step: f32, seed: u64) -> Song {
        Song { notes: Vec::new(), step, rng: Rng::new(seed) }
    }
    /// Add a note at a step, with a human amount of sloppiness.
    fn hit(&mut self, v: Voice, step: f32, len: f32, midi: f32, vel: f32, pan: f32) {
        let late = self.rng.f() * 0.009;
        let vel = vel * self.rng.range(0.88, 1.06);
        self.notes.push(Note { at: step * self.step + late, len: len * self.step, hz: hz(midi), vel, pan, v });
    }
    fn tune(&mut self, v: Voice, from: f32, text: &str, shift: f32, vel: f32, pan: f32) {
        for (at, len, p) in melody(text) {
            self.hit(v, from + at, len, p + shift, vel, pan);
        }
    }

    /// Mix every instrument down to 16-bit stereo. The tail wraps around so the loop is seamless.
    fn render(&self, steps: f32, room: f32, level: f32) -> Vec<i16> {
        let total = (steps * self.step * RATE) as usize;
        // Many short stretches at the same time, each only as long as its own notes ring, then add
        // them together.
        let mut notes: Vec<&Note> = self.notes.iter().collect();
        notes.sort_by(|a, b| a.at.total_cmp(&b.at));
        let size = notes.len().div_ceil(48).max(1);
        let parts = jobs::map_ranges(notes.len(), size, |r| {
            let from = notes[r.start].begins();
            let mut out = Vec::new();
            for n in &notes[r] {
                play(n, &mut out, from);
            }
            (from, out)
        });
        let mut mix = vec![0.0f32; total * 2];
        for (from, out) in parts {
            for (i, f) in out.chunks_exact(2).enumerate() {
                let j = (from + i) % total * 2;
                mix[j] += f[0];
                mix[j + 1] += f[1];
            }
        }
        // Run the room twice so its tail is already ringing when the loop starts over.
        let mut hall = Hall::new(0.8);
        for pass in 0..2 {
            for i in 0..total {
                let (l, r) = hall.run(mix[i * 2], mix[i * 2 + 1]);
                if pass == 1 {
                    mix[i * 2] += l * room;
                    mix[i * 2 + 1] += r * room;
                }
            }
        }
        let peak = mix.iter().fold(1e-6f32, |a, x| a.max(x.abs()));
        let k = level / peak;
        mix.iter().map(|x| ((x * k * 1.35).tanh() * 0.93 * 32767.0) as i16).collect()
    }
}

/// Add a note to a stretch of stereo sound that begins at `from` and grows as needed.
fn play(n: &Note, out: &mut Vec<f32>, from: usize) {
    let start = n.begins() - from;
    let (gl, gr) = (((1.0 - n.pan) * 0.5).sqrt(), ((1.0 + n.pan) * 0.5).sqrt());
    let mut put = |i: usize, x: f32| {
        let j = (start + i) * 2;
        if j + 2 > out.len() {
            out.resize(j + 2 + RATE as usize / 2 * 2, 0.0);
        }
        out[j] += x * gl * n.vel;
        out[j + 1] += x * gr * n.vel;
    };
    let mut rng = Rng::new((n.at * 977.0) as u64 + n.hz as u64);
    let sec = |s: f32| (s * RATE) as usize;
    match n.v {
        Voice::Celesta | Voice::Kalimba => {
            let soft = matches!(n.v, Voice::Kalimba);
            let (parts, dec): (&[(f32, f32, f32)], f32) =
                if soft { (&[(1.0, 0.8, 1.0), (2.0, 0.12, 0.6), (5.42, 0.1, 0.12), (8.9, 0.04, 0.06)], 1.5) } else { (&[(1.0, 0.7, 1.0), (4.0, 0.24, 0.45), (2.0, 0.18, 0.7), (9.2, 0.07, 0.1)], 1.1) };
            for &(k, a, d) in parts {
                let d = dec * d;
                for i in 0..sec(d * 1.9) {
                    let t = i as f32 / RATE;
                    put(i, (n.hz * k * t * TAU).sin() * a * env(t, 0.001, d));
                }
            }
        }
        Voice::Pluck => {
            // Karplus-Strong: a burst of noise going round a shrinking loop.
            let len = (RATE / n.hz) as usize;
            let frac = RATE / n.hz - len as f32;
            let mut line: Vec<f32> = (0..len + 2).map(|_| rng.sf()).collect();
            for k in 0..3 {
                let _ = k;
                for i in 1..line.len() {
                    line[i] = line[i] * 0.55 + line[i - 1] * 0.45;
                }
            }
            let hold = n.len + 0.12;
            let m = line.len();
            let mut p = 0;
            for i in 0..sec(hold + 0.35) {
                let t = i as f32 / RATE;
                let (a, b) = (line[p], line[(p + 1) % m]);
                let x = a + (b - a) * (1.0 - frac);
                let keep = if t > hold { 0.96 } else { 0.9965 };
                line[p] = (a * 0.52 + b * 0.48) * keep;
                p = (p + 1) % (m - 1);
                put(i, x * 1.1);
            }
        }
        Voice::Bass => {
            let mut p = 0.0f32;
            for i in 0..sec(n.len + 0.16) {
                let t = i as f32 / RATE;
                p = (p + n.hz / RATE).fract();
                let body = (p * TAU).sin() + 0.34 * Wave::Tri.at((p * 2.0).fract());
                let rel = (1.0 - (t - n.len).max(0.0) / 0.16).clamp(0.0, 1.0);
                put(i, (body * 1.3).tanh() * (0.55 + 0.45 * (-t * 5.0).exp()) * (t * 260.0).min(1.0) * rel * 0.8);
            }
        }
        Voice::Reed => {
            let mut f = Svf::default();
            let mut p = [0.0f32, 0.3];
            for i in 0..sec(n.len + 0.12) {
                let t = i as f32 / RATE;
                let wob = 1.0 + (t * 33.0).sin() * 0.0025;
                p[0] = (p[0] + n.hz * wob / RATE).fract();
                p[1] = (p[1] + n.hz * 1.004 / RATE).fract();
                let x = Wave::Pulse.at(p[0]) + Wave::Pulse.at(p[1]);
                let rel = (1.0 - (t - n.len).max(0.0) / 0.12).clamp(0.0, 1.0);
                put(i, f.run(x, 1500.0 + n.hz, 0.9).0 * (t * 28.0).min(1.0) * rel * 0.3);
            }
        }
        Voice::Pad => {
            let mut f = [Svf::default(); 2];
            let mut p = [0.1f32, 0.5, 0.8, 0.3];
            let det = [0.996, 1.0, 1.0045, 0.5];
            for i in 0..sec(n.len + 1.4) {
                let t = i as f32 / RATE;
                let mut x = 0.0;
                for k in 0..4 {
                    p[k] = (p[k] + n.hz * det[k] / RATE).fract();
                    x += Wave::Saw.at(p[k]) * [0.3, 0.3, 0.3, 0.2][k];
                }
                let cut = 420.0 + 500.0 * (t * 0.7).sin().abs() + n.hz * 0.8;
                let once = f[0].run(x, cut, 0.8).0;
                let y = f[1].run(once, cut * 1.4, 0.7).0;
                let rel = (1.0 - (t - n.len).max(0.0) / 1.4).clamp(0.0, 1.0);
                put(i, y * (t / 0.7).min(1.0) * rel * rel * 0.5);
            }
        }
        Voice::Chip => {
            let mut p = 0.0f32;
            let mut f = Svf::default();
            for i in 0..sec(n.len + 0.1) {
                let t = i as f32 / RATE;
                let vib = 1.0 + if t > 0.13 { (t * 36.0).sin() * 0.006 } else { 0.0 };
                p = (p + n.hz * vib / RATE).fract();
                let duty = 0.3 + 0.12 * (t * 5.0).sin();
                let x = if p < duty { 0.8 } else { -0.5 };
                let rel = (1.0 - (t - n.len * 0.86).max(0.0) / 0.1).clamp(0.0, 1.0);
                put(i, f.run(x, 3200.0, 0.8).0 * (0.6 + 0.4 * (-t * 8.0).exp()) * (t * 500.0).min(1.0) * rel * 0.5);
            }
        }
        Voice::Kick => {
            let mut p = 0.0f32;
            for i in 0..sec(0.32) {
                let t = i as f32 / RATE;
                p += (44.0 + 130.0 * (-t * 32.0).exp()) / RATE;
                put(i, ((p * TAU).sin() * 1.5).tanh() * env(t, 0.001, 0.2) + rng.sf() * 0.2 * (-t * 400.0).exp());
            }
        }
        Voice::Snare => {
            let mut f = Svf::default();
            for i in 0..sec(0.26) {
                let t = i as f32 / RATE;
                let x = f.run(rng.sf(), 2300.0, 0.7);
                put(i, (x.1 + x.2 * 0.5) * env(t, 0.0008, 0.13) * 0.9 + (t * 185.0 * TAU).sin() * env(t, 0.001, 0.07) * 0.6);
            }
        }
        Voice::Brush => {
            let mut f = Svf::default();
            for i in 0..sec(0.3) {
                let t = i as f32 / RATE;
                put(i, f.run(rng.sf(), 3400.0, 0.7).1 * env(t, 0.028, 0.13) * 0.55);
            }
        }
        Voice::Hat => {
            let mut f = Svf::default();
            for i in 0..sec(n.len.min(0.2) + 0.04) {
                let t = i as f32 / RATE;
                put(i, f.run(rng.sf(), 8200.0, 0.8).2 * env(t, 0.0005, n.len.min(0.2) * 0.6) * 0.4);
            }
        }
        Voice::Block => {
            for i in 0..sec(0.09) {
                let t = i as f32 / RATE;
                put(i, ((n.hz * t * TAU).sin() + 0.5 * (n.hz * 2.7 * t * TAU).sin()) * env(t, 0.0006, 0.035) * 0.6);
            }
        }
    }
}

/// A small feedback-delay reverb, also used by the mixer.
pub struct Hall {
    lines: [Vec<f32>; 4],
    at: [usize; 4],
    damp: [f32; 4],
    pub keep: f32,
}

impl Hall {
    pub fn new(keep: f32) -> Hall {
        Hall { lines: [1487, 1811, 2239, 2777].map(|n| vec![0.0; n]), at: [0; 4], damp: [0.0; 4], keep }
    }
    #[inline]
    pub fn run(&mut self, l: f32, r: f32) -> (f32, f32) {
        let mut d = [0.0f32; 4];
        for i in 0..4 {
            let x = self.lines[i][self.at[i]];
            self.damp[i] += (x - self.damp[i]) * 0.42;
            d[i] = self.damp[i] * self.keep;
        }
        // Householder mixing keeps the energy while scattering it between the lines.
        let s = (d[0] + d[1] + d[2] + d[3]) * 0.5;
        let input = [l, r, l * 0.6 - r * 0.6, l * 0.4 + r * 0.4];
        for i in 0..4 {
            let n = self.lines[i].len();
            self.lines[i][self.at[i]] = d[i] - s + input[i] * 0.5;
            self.at[i] = if self.at[i] + 1 == n { 0 } else { self.at[i] + 1 };
        }
        (d[0] + d[2] * 0.7, d[1] + d[3] * 0.7)
    }
}

/// Render a whole tune as interleaved stereo at [`RATE`].
pub fn render(t: Tune) -> Vec<i16> {
    match t {
        Tune::Patchwork => patchwork(),
        Tune::HollowHours => hollow_hours(),
        Tune::Juice => juice(),
    }
}

fn patchwork() -> Vec<i16> {
    // 3/4, six eighth-note steps to a bar.
    let mut s = Song::new(60.0 / 104.0 / 2.0, 1);
    let a = "Dm Dm Gm Gm A7 A7 Dm A7 Dm D7 Gm Bb Dm A7 Dm Dm";
    let b = "F C F C Bb F Gm A7 F C Dm Bb Gm A7 Dm A7";
    let tune_a = "d5.2 f5.1 a5.2 g#5.1 | a5.3 f5.1 e5.1 d5.1 | g5.2 bb5.1 a5.1 g5.1 f5.1 | d5.4 -.2 |
        e5.2 g5.1 c#5.2 e5.1 | a4.3 c#5.1 e5.1 g5.1 | f5.2 e5.1 d5.3 | a4.2 b4.1 c#5.1 e5.2 |
        d5.2 f5.1 a5.2 d6.1 | c6.3 a5.1 f#5.2 | bb5.2 a5.1 g5.2 d5.1 | f5.4 d5.1 f5.1 |
        a5.2 g#5.1 a5.1 f5.1 d5.1 | e5.2 c#5.1 a4.2 g5.1 | f5.1 e5.1 d5.4 | d5.3 -.3";
    let tune_b = "c5.2 a5.1 a5.2 g5.1 | g5.4 e5.1 g5.1 | f5.2 c5.1 f5.1 g5.1 a5.1 | g5.5 -.1 |
        bb5.2 d6.1 d6.2 bb5.1 | a5.4 f5.2 | g5.2 a5.1 bb5.1 g5.1 d5.1 | c#5.3 e5.3 |
        c5.2 a5.1 a5.1 bb5.1 a5.1 | g5.3 e5.3 | f5.2 d5.1 a4.2 d5.1 | f5.4 d5.2 |
        bb4.2 d5.1 g5.2 bb5.1 | a5.2 g5.1 e5.1 c#5.1 a4.1 | d5.4 f5.1 e5.1 | c#5.3 e5.2 g5.1";
    let form = [(a, tune_a), (b, tune_b), (a, tune_a), (b, tune_b)];
    let mut bar = 0.0;
    for (round, (chords, tune)) in form.into_iter().enumerate() {
        let from = bar * 6.0;
        s.tune(Voice::Celesta, from, tune, if round == 2 { 12.0 } else { 0.0 }, 0.42, 0.18);
        if round >= 2 {
            s.tune(Voice::Reed, from, tune, -12.0, 0.36, -0.3);
        }
        for c in chords.split_whitespace() {
            let (root, iv) = chord(c);
            let at = bar * 6.0;
            // Oom-pah-pah, with the bass swapping between root and fifth.
            let low = if bar as i32 % 2 == 0 { root - 12.0 } else { root - 5.0 };
            s.hit(Voice::Bass, at, 1.6, low, 0.62, 0.0);
            for beat in [2.0, 4.0] {
                for (k, i) in iv.iter().take(3).enumerate() {
                    s.hit(Voice::Pluck, at + beat, 0.9, root + 12.0 + i, 0.26, -0.35 + k as f32 * 0.1);
                }
                s.hit(Voice::Brush, at + beat, 1.0, 60.0, if round == 0 { 0.16 } else { 0.24 }, 0.25);
            }
            if round > 0 {
                s.hit(Voice::Kick, at, 1.0, 36.0, 0.34, 0.0);
                s.hit(Voice::Block, at + if bar as i32 % 4 == 3 { 5.0 } else { 4.0 }, 1.0, 84.0, 0.16, 0.5);
            }
            if round % 2 == 1 {
                for (k, i) in iv.iter().take(3).enumerate() {
                    s.hit(Voice::Pad, at, 5.6, root + 12.0 + i, 0.16, -0.5 + k as f32 * 0.5);
                }
            }
            bar += 1.0;
        }
    }
    s.render(bar * 6.0, 0.5, 0.86)
}

fn hollow_hours() -> Vec<i16> {
    // Slow 4/4, eight steps to a bar.
    let mut s = Song::new(60.0 / 74.0 / 2.0, 2);
    let tune = "a4.3 c5.1 e5.4 | -.2 d5.1 c5.1 g4.4 | a4.3 c5.1 f5.2 e5.2 | -.4 c5.2 a4.2 |
        g4.3 c5.1 e5.3 d5.1 | d5.4 b4.4 | f5.2 e5.1 d5.1 a4.4 | g#4.4 b4.2 e5.2 |
        e5.3 d5.1 c5.2 a4.2 | g4.6 -.2 | a4.1 c5.1 e5.2 a5.4 | g5.3 d5.1 b4.4 |
        f5.3 e5.1 f5.1 e5.1 d5.2 | c5.4 a4.4 | b4.3 g#4.1 e4.4 | -.8";
    let verse = "Am7 Am7 Fmaj7 Fmaj7 C G Dm7 E7 Am7 C Fmaj7 G Dm7 Am E7 E7";
    let bridge = "Fmaj7 Fmaj7 C C Dm7 Dm7 Am7 E7";
    let form: [(&str, u32); 4] = [("Am7 Am7 Fmaj7 E7", 0), (verse, 1), (bridge, 2), (verse, 3)];
    let mut bar = 0.0;
    for (chords, kind) in form {
        if kind & 1 == 1 {
            s.tune(Voice::Kalimba, bar * 8.0, tune, 12.0, 0.4, 0.15);
            if kind == 3 {
                s.tune(Voice::Celesta, bar * 8.0 + 0.5, tune, 24.0, 0.09, -0.6);
            }
        }
        for c in chords.split_whitespace() {
            let (root, iv) = chord(c);
            let at = bar * 8.0;
            let low = if root > 53.0 { root - 24.0 } else { root - 12.0 };
            for (k, i) in iv.iter().enumerate() {
                s.hit(Voice::Pad, at, 7.8, root + 12.0 + i, 0.2, -0.6 + k as f32 * 0.4);
            }
            s.hit(Voice::Bass, at, 3.0, low, 0.5, 0.0);
            s.hit(Voice::Bass, at + 5.0, 1.0, low + 7.0, 0.3, 0.0);
            // Broken chords ripple under everything, thinner during the tune.
            let order = [0usize, 2, 1, 3, 2, 1, 3, 2];
            for (k, &o) in order.iter().enumerate() {
                let i = iv.get(o).copied().unwrap_or(12.0);
                if kind & 1 == 0 || k % 2 == 1 {
                    s.hit(Voice::Pluck, at + k as f32, 1.6, root + 12.0 + i, if kind & 1 == 0 { 0.2 } else { 0.12 }, -0.45);
                }
            }
            if kind > 0 {
                s.hit(Voice::Kick, at, 1.0, 36.0, 0.26, 0.0);
                s.hit(Voice::Brush, at + 4.0, 1.0, 60.0, 0.22, 0.2);
                s.hit(Voice::Kick, at + 5.0, 1.0, 36.0, 0.14, 0.0);
                for k in [2.0, 6.0, 7.0] {
                    s.hit(Voice::Hat, at + k, 0.2, 60.0, 0.09, 0.4);
                }
            }
            bar += 1.0;
        }
    }
    s.render(bar * 8.0, 0.75, 0.82)
}

fn juice() -> Vec<i16> {
    // 4/4, sixteen steps to a bar.
    let mut s = Song::new(60.0 / 138.0 / 4.0, 3);
    let lead_a = "e5.3 g5.3 b5.2 a5.2 g5.2 e5.4 | -.2 e5.2 d5.2 e5.2 g5.4 e5.2 d5.2 |
        b4.3 d5.3 g5.2 f#5.2 g5.2 d5.4 | c#5.3 e5.3 a5.2 g5.2 e5.2 c#5.4 |
        e5.3 g5.3 b5.2 d6.2 b5.2 a5.4 | g5.2 a5.2 g5.2 e5.2 d5.4 e5.4 |
        e5.3 g5.3 c6.2 b5.2 a5.2 g5.4 | f#5.3 d#5.3 b4.2 a5.4 f#5.4";
    let lead_b = "g5.6 e5.2 g5.4 c6.4 | a5.6 f#5.2 a5.4 d6.4 | b5.8 g5.4 e5.4 | -.4 e5.2 g5.2 a5.2 b5.6 |
        c6.6 b5.2 a5.4 g5.4 | a5.6 g5.2 f#5.4 d5.4 | d#5.4 f#5.4 a5.4 b5.4 | b5.2 a5.2 f#5.2 d#5.2 b4.8";
    let a = "Em Em G A Em Em C B7";
    let b = "C D Em Em C D B7 B7";
    let form: [(&str, Option<&str>, i32); 6] = [(a, None, 0), (a, Some(lead_a), 1), (b, Some(lead_b), 2), (a, Some(lead_a), 3), (a, None, 1), (b, Some(lead_b), 2)];
    let mut bar = 0.0;
    for (chords, lead, kind) in form {
        if let Some(l) = lead {
            s.tune(Voice::Chip, bar * 16.0, l, 0.0, 0.3, 0.12);
            if kind == 3 {
                s.tune(Voice::Celesta, bar * 16.0, l, 12.0, 0.16, -0.4);
            }
        }
        for (n, c) in chords.split_whitespace().enumerate() {
            let (root, iv) = chord(c);
            let at = bar * 16.0;
            let low = if root > 52.0 { root - 24.0 } else { root - 12.0 };
            for (k, i) in [0.0, 12.0, 0.0, 7.0, 0.0, 12.0, 10.0, 7.0].into_iter().enumerate() {
                let i = if i == 10.0 && iv.len() < 4 { 12.0 } else { i };
                s.hit(Voice::Bass, at + k as f32 * 2.0, 1.4, low + i, 0.5, 0.0);
            }
            for k in [2.0, 5.0, 8.0, 11.0, 14.0] {
                for (j, i) in iv.iter().take(3).enumerate() {
                    s.hit(Voice::Pluck, at + k, 1.0, root + 12.0 + i, 0.2, -0.5 + j as f32 * 0.12);
                }
            }
            if kind >= 2 {
                for (j, i) in iv.iter().enumerate() {
                    s.hit(Voice::Pad, at, 15.0, root + 12.0 + i, 0.1, 0.6 - j as f32 * 0.4);
                }
            }
            for k in [0.0, 6.0, 8.0] {
                s.hit(Voice::Kick, at + k, 1.0, 36.0, 0.55, 0.0);
            }
            if kind > 0 {
                s.hit(Voice::Snare, at + 4.0, 1.0, 60.0, 0.4, 0.05);
                s.hit(Voice::Snare, at + 12.0, 1.0, 60.0, 0.42, 0.05);
                if n == 7 {
                    for k in [13.0, 14.0, 15.0] {
                        s.hit(Voice::Snare, at + k, 1.0, 60.0, 0.2 + (k - 12.0) * 0.07, 0.05);
                    }
                }
            }
            for k in 0..8 {
                s.hit(Voice::Hat, at + k as f32 * 2.0, if k % 4 == 3 { 1.6 } else { 0.4 }, 60.0, if k % 2 == 1 { 0.24 } else { 0.14 }, 0.35);
            }
            if n % 2 == 1 {
                s.hit(Voice::Block, at + 10.0, 1.0, 86.0, 0.2, -0.5);
                s.hit(Voice::Block, at + 13.0, 1.0, 81.0, 0.2, -0.5);
            }
            bar += 1.0;
        }
    }
    s.render(bar * 16.0, 0.3, 0.86)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn note_names_parse() {
        assert_eq!(pitch("a4"), Some(69.0));
        assert_eq!(pitch("f#5"), Some(78.0));
        assert_eq!(pitch("bb4"), Some(70.0));
        assert_eq!(pitch("-"), None);
        assert!((hz(69.0) - 440.0).abs() < 0.01);
    }

    #[test]
    fn melodies_fill_their_bars() {
        // Every bar between two `|` must have the same length, or the band drifts apart.
        for (src, len) in [(patch_src(), 6.0), (hollow_src(), 8.0), (juice_src(), 16.0)] {
            for bar in src {
                let n: f32 = bar.split_whitespace().map(|t| t.split_once('.').map_or(1.0, |x| x.1.parse::<f32>().unwrap())).sum();
                assert_eq!(n, len, "bar {bar:?}");
            }
        }
    }

    /// Pull the quoted tunes out of this file so the test checks what is really played.
    fn quoted(from: &str, to: &str) -> Vec<String> {
        let src = include_str!("music.rs");
        let body = src.split(from).nth(1).unwrap().split(to).next().unwrap();
        body.split('"').skip(1).step_by(2).filter(|s| s.contains('|')).flat_map(|s| s.split('|').map(|b| b.trim().to_string()).collect::<Vec<_>>()).collect()
    }
    fn patch_src() -> Vec<String> {
        quoted("fn patchwork()", "fn hollow_hours()")
    }
    fn hollow_src() -> Vec<String> {
        quoted("fn hollow_hours()", "fn juice()")
    }
    fn juice_src() -> Vec<String> {
        quoted("fn juice()", "#[cfg(test)]")
    }
}
