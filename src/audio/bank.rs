//! Recipes for every sound effect. All of them are rendered in parallel when the game starts.

use super::synth::{Band::*, Wave::*, *};
use crate::jobs;

macro_rules! sounds {
    ($($name:ident $takes:literal $looped:literal),* $(,)?) => {
        /// Every sound the game can make.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        #[repr(u8)]
        pub enum Sfx { $($name),* }
        impl Sfx {
            pub const ALL: &'static [Sfx] = &[$(Sfx::$name),*];
            /// How many different takes exist, so repeats don't sound identical.
            pub fn takes(self) -> usize { match self { $(Sfx::$name => $takes),* } }
            pub fn looped(self) -> bool { match self { $(Sfx::$name => $looped),* } }
            pub fn name(self) -> &'static str { match self { $(Sfx::$name => stringify!($name)),* } }
        }
    };
}

sounds! {
    // Knocks, by material.
    Wood 3 false, Metal 3 false, Stone 3 false, Glass 2 false, Rubber 2 false, Soft 2 false,
    Rind 3 false, Heavy 2 false, Ice 2 false, Paper 2 false,
    // Things giving way.
    WoodBreak 2 false, StoneBreak 2 false, GlassBreak 2 false, IceBreak 2 false, Crunch 3 false, Snap 2 false,
    Squish 3 false, Splat 2 false, Squirt 2 false, Drip 3 false, Splash 2 false, Stab 2 false, Slice 2 false,
    // Guns.
    Pistol 2 false, Revolver 2 false, Smg 2 false, Shotgun 2 false, Rifle 2 false, Harvester 2 false, Thresher 2 false,
    Nail 2 false, Bow 1 false, Cob 1 false, Arc 2 false, Beam 1 false, Click 1 false, Ricochet 3 false, Casing 2 false,
    // Bangs.
    Boom 2 false, BigBoom 1 false, Doom 1 false, Implode 1 false, Freeze 2 false, Pop 2 false, Whistle 1 false,
    // Voices.
    Ouch 4 false, Yell 3 false, Sigh 2 false, Hum 3 false,
    // Gadgets.
    Button 1 false, Relay 2 false, Boing 2 false, Bell 1 false, Squeak 2 false, Beep 1 false, Zap 3 false, Inject 1 false,
    Ignite 2 false, Quench 2 false, Sizzle 2 false, Clunk 1 false, Connect 1 false,
    // Interface.
    Hover 1 false, Tap 1 false, Open 1 false, Close 1 false, Spawn 2 false, Erase 1 false, Pin 1 false, Nope 1 false,
    Undo 1 false, Save 1 false, Slow 1 false, Fast 1 false,
    // Loops.
    Fire 1 true, Motor 1 true, Saw 1 true, Chainsaw 1 true, Thrust 1 true, Air 1 true, Buzz 1 true, Belt 1 true,
    Siren 1 true, Fuse 1 true, Flame 1 true, Ray 1 true, Frost 1 true, Blend 1 true, Scrape 1 true, Pour 1 true,
    Dusk 1 true, Cave 1 true, Wind 1 true, Birds 1 true, Room 1 true, Space 1 true, Under 1 true,
    // Version 0.3. The number of a sound seeds its noise, so new ones go to the end.
    Musket 1 false, Rail 1 false, Charge 1 false, Sling 2 false, Puff 1 false, Cannon 1 false, Warp 1 false, Piano 1 false,
    Chime 1 false, Dark 1 false, Gurgle 2 false,
    Hiss 1 true, Chop 1 true, Grind 1 true, City 1 true, Furnace 1 true, Sea 1 true,
}

pub struct Bank {
    clips: Vec<Vec<i16>>,
    /// First clip and number of takes per sound.
    at: Vec<(u32, u32)>,
}

impl Bank {
    pub fn render() -> Bank {
        let mut list = Vec::new();
        let mut at = Vec::new();
        for &s in Sfx::ALL {
            at.push((list.len() as u32, s.takes() as u32));
            list.extend((0..s.takes()).map(|t| (s, t as u32)));
        }
        let clips = jobs::map_ranges(list.len(), 1, |r| r.map(|i| make(list[i].0, list[i].1)).collect::<Vec<_>>()).into_iter().flatten().collect();
        Bank { clips, at }
    }
    pub fn clip(&self, i: u32) -> &[i16] {
        &self.clips[i as usize]
    }
    /// Index of one take.
    pub fn pick(&self, s: Sfx, roll: u32) -> u32 {
        let (a, n) = self.at[s as usize];
        a + roll % n
    }
    pub fn bytes(&self) -> usize {
        self.clips.iter().map(|c| c.len() * 2).sum()
    }
}

/// Knocking on something: a click, a thump and its own ringing partials.
fn knock(b: &mut Buf, base: f32, ratios: &[f32], amps: f32, dec: f32, click: f32, thump: f32) {
    let modes: Vec<(f32, f32, f32)> =
        ratios.iter().enumerate().map(|(i, r)| (base * r * b.rng.range(0.97, 1.03), amps / (1.0 + i as f32 * 0.7), dec / (1.0 + i as f32 * 0.5))).collect();
    b.ring(0.0, &modes);
    b.hiss(0.0, 0.0004, 0.012, click, click * 0.6, 0.8, 0.7, Mid);
    if thump > 0.0 {
        b.tone(0.0, 0.001, 0.07, thump * 1.8, thump, Sine, 0.7);
    }
}

/// A gunshot: crack, body and a tail that rolls away.
fn shot(b: &mut Buf, crack: f32, body: f32, len: f32, dirt: f32) {
    b.hiss(0.0, 0.0002, 0.022, crack, crack * 0.4, 0.6, 1.6, High);
    b.hiss(0.0, 0.0006, len * 0.35, crack * 0.6, body * 1.6, 0.8, 1.3, Low);
    b.tone(0.0, 0.0008, len * 0.22, body * 3.2, body * 0.7, Sine, 1.3);
    b.drive(dirt);
    b.hiss(0.02, 0.01, len, crack * 0.22, 160.0, 0.6, 0.35, Low);
}

fn boom(b: &mut Buf, len: f32, base: f32) {
    b.hiss(0.0, 0.0005, 0.05, 5200.0, 800.0, 0.6, 1.4, High);
    b.hiss(0.0, 0.002, len * 0.55, 2400.0, 70.0, 0.7, 2.0, Low);
    b.tone(0.0, 0.001, len * 0.5, base * 3.0, base * 0.55, Sine, 1.7);
    b.drive(2.4);
    b.hiss(0.05, 0.06, len, 620.0, 60.0, 0.6, 0.8, Low);
    b.crackle(0.12, len * 0.8, 46.0, 300.0, 2600.0, 0.14);
}

fn noise_loop(b: &mut Buf, f: impl Fn(f32, &mut crate::math::Rng, &mut [Svf; 3]) -> f32) {
    let mut s = [Svf::default(); 3];
    for i in 0..b.v.len() {
        b.v[i] = f(i as f32 / RATE, &mut b.rng, &mut s);
    }
}

/// Render one take of one sound.
pub fn make(s: Sfx, take: u32) -> Vec<i16> {
    let tk = take as f32;
    let seed = s as u32 * 16 + take;
    let new = |sec: f32| Buf::new(sec, seed);
    let mut b;
    match s {
        Sfx::Wood => {
            b = new(0.35);
            knock(&mut b, 310.0 + tk * 55.0, &[1.0, 2.57, 4.1, 5.9], 0.9, 0.055, 2600.0, 120.0);
            b.norm(0.7);
        }
        Sfx::Metal => {
            b = new(1.0);
            knock(&mut b, 720.0 + tk * 170.0, &[1.0, 1.48, 2.32, 3.14, 4.4, 5.9], 0.7, 0.34, 5200.0, 0.0);
            b.norm(0.55);
        }
        Sfx::Stone => {
            b = new(0.3);
            knock(&mut b, 520.0 + tk * 90.0, &[1.0, 1.9, 3.3], 0.4, 0.028, 1800.0, 95.0);
            b.crackle(0.004, 0.09, 150.0, 900.0, 3000.0, 0.16).norm(0.75);
        }
        Sfx::Glass => {
            b = new(0.5);
            knock(&mut b, 2300.0 + tk * 420.0, &[1.0, 1.72, 2.6, 3.7], 0.6, 0.12, 7600.0, 0.0);
            b.norm(0.42);
        }
        Sfx::Rubber => {
            b = new(0.3);
            b.tone(0.0, 0.002, 0.09, 230.0 + tk * 40.0, 88.0, Sine, 1.0).hiss(0.0, 0.001, 0.03, 700.0, 300.0, 0.8, 0.5, Low).norm(0.7);
        }
        Sfx::Soft => {
            b = new(0.3);
            b.hiss(0.0, 0.003, 0.07, 620.0 + tk * 120.0, 180.0, 0.7, 1.0, Low).tone(0.0, 0.002, 0.05, 130.0, 70.0, Sine, 0.5).norm(0.55);
        }
        Sfx::Rind => {
            // A knuckle on a pumpkin: hollow and low.
            b = new(0.4);
            knock(&mut b, 172.0 + tk * 24.0, &[1.0, 1.62, 2.75], 1.0, 0.075, 1100.0, 82.0);
            b.norm(0.8);
        }
        Sfx::Heavy => {
            b = new(1.6);
            knock(&mut b, 205.0 + tk * 38.0, &[1.0, 2.13, 3.41, 4.87, 6.3], 0.9, 0.5, 3000.0, 60.0);
            b.drive(1.3).norm(0.85);
        }
        Sfx::Ice => {
            b = new(0.3);
            knock(&mut b, 1500.0 + tk * 260.0, &[1.0, 1.41, 2.2], 0.6, 0.05, 6200.0, 0.0);
            b.crackle(0.0, 0.05, 160.0, 3000.0, 7000.0, 0.14).norm(0.5);
        }
        Sfx::Paper => {
            b = new(0.25);
            b.hiss(0.0, 0.002, 0.05, 1500.0, 700.0, 0.8, 0.8, Mid).tone(0.0, 0.001, 0.05, 190.0 + tk * 30.0, 110.0, Sine, 0.7).norm(0.55);
        }
        Sfx::WoodBreak => {
            b = new(0.7);
            b.hiss(0.0, 0.0005, 0.05, 3200.0, 900.0, 0.8, 1.3, Mid).crackle(0.0, 0.32, 130.0, 260.0, 2300.0, 0.6);
            b.ring(0.02, &[(240.0, 0.7, 0.07), (510.0, 0.5, 0.05)]).ring(0.09 + tk * 0.03, &[(330.0, 0.6, 0.06), (820.0, 0.3, 0.04)]);
            b.norm(0.85);
        }
        Sfx::StoneBreak => {
            b = new(0.9);
            b.hiss(0.0, 0.001, 0.16, 1700.0, 260.0, 0.7, 1.3, Low).tone(0.0, 0.001, 0.12, 150.0, 55.0, Sine, 0.9);
            b.crackle(0.02, 0.62, 110.0, 380.0, 2200.0, 0.34 + tk * 0.05).norm(0.9);
        }
        Sfx::GlassBreak => {
            b = new(1.1);
            b.hiss(0.0, 0.0004, 0.07, 9000.0, 4200.0, 0.7, 0.8, High).crackle(0.0, 0.75, 120.0, 2300.0, 8800.0, 0.44);
            for i in 0..9 {
                let (t, f) = (b.rng.f() * 0.35, b.rng.range(1900.0, 6200.0));
                b.ring(t, &[(f, 0.3, 0.14), (f * 1.53, 0.18, 0.1)]);
                let _ = i;
            }
            b.norm(0.72);
        }
        Sfx::IceBreak => {
            b = new(0.7);
            b.hiss(0.0, 0.0004, 0.05, 6500.0, 2100.0, 0.8, 1.0, Mid).crackle(0.0, 0.4, 150.0, 1400.0, 6400.0, 0.5);
            b.tone(0.0, 0.0005, 0.12, 900.0 + tk * 200.0, 240.0, Tri, 0.5).norm(0.75);
        }
        Sfx::Crunch => {
            // Rind splitting: dry cracks over a wet thud.
            b = new(0.6);
            b.crackle(0.0, 0.18, 170.0, 420.0, 2400.0, 0.62).tone(0.0, 0.001, 0.1, 210.0 - tk * 20.0, 62.0, Sine, 1.0);
            b.hiss(0.0, 0.001, 0.07, 2300.0, 500.0, 0.9, 0.9, Mid).hiss(0.04, 0.02, 0.12, 900.0, 260.0, 2.4, 0.6, Mid).norm(0.9);
        }
        Sfx::Snap => {
            b = new(0.35);
            b.hiss(0.0, 0.0002, 0.018, 4200.0, 1500.0, 0.9, 1.6, Mid).ring(0.0, &[(690.0 + tk * 110.0, 0.9, 0.035), (1580.0, 0.6, 0.02)]);
            b.crackle(0.005, 0.07, 180.0, 700.0, 3000.0, 0.4).norm(0.85);
        }
        Sfx::Squish => {
            b = new(0.5);
            for i in 0..5 {
                let t = i as f32 * 0.03 + b.rng.f() * 0.02;
                let f = b.rng.range(260.0, 620.0);
                let up = f * b.rng.range(1.3, 2.4);
                b.hiss(t, 0.006, 0.045, f, up, 5.0, 0.8, Mid);
            }
            b.hiss(0.0, 0.004, 0.1, 1400.0, 300.0, 0.8, 0.5, Low).tone(0.0, 0.004, 0.08, 140.0, 70.0 + tk * 8.0, Sine, 0.6).norm(0.75);
        }
        Sfx::Splat => {
            b = new(0.7);
            b.hiss(0.0, 0.001, 0.13, 2600.0, 280.0, 1.2, 1.5, Low).tone(0.0, 0.001, 0.1, 190.0, 48.0, Sine, 1.0);
            for _ in 0..8 {
                let (t, f) = (0.04 + b.rng.f() * 0.26, b.rng.range(420.0, 1500.0));
                b.hiss(t, 0.004, 0.035, f, f * 1.8, 6.0, 0.6, Mid);
            }
            b.norm(0.92);
        }
        Sfx::Squirt => {
            b = new(0.5);
            b.hiss(0.0, 0.02, 0.17, 1500.0, 3300.0 + tk * 500.0, 2.4, 0.8, Mid).hiss(0.03, 0.02, 0.1, 700.0, 1500.0, 4.0, 0.5, Mid).norm(0.42);
        }
        Sfx::Drip => {
            b = new(0.2);
            let f = 620.0 + tk * 210.0;
            b.tone(0.0, 0.002, 0.045, f, f * 2.3, Sine, 1.0).hiss(0.0, 0.0005, 0.006, 5000.0, 3000.0, 1.0, 0.3, Mid).norm(0.32);
        }
        Sfx::Splash => {
            b = new(1.0);
            b.hiss(0.0, 0.004, 0.3, 2600.0, 700.0, 0.8, 1.2, Mid).hiss(0.05, 0.05, 0.4, 5200.0, 2600.0, 0.7, 0.35, High);
            for _ in 0..14 {
                let (t, f) = (0.05 + b.rng.f() * 0.5, b.rng.range(400.0, 1500.0 + tk * 300.0));
                b.tone(t, 0.003, 0.03, f, f * 1.8, Sine, 0.16);
            }
            b.norm(0.72);
        }
        Sfx::Stab => {
            b = new(0.35);
            b.hiss(0.0, 0.001, 0.03, 4200.0, 2000.0, 1.4, 0.8, Mid).hiss(0.012, 0.004, 0.09, 800.0, 260.0, 3.0, 1.3, Mid).tone(0.01, 0.001, 0.05, 160.0 + tk * 25.0, 70.0, Sine, 0.8).norm(0.75);
        }
        Sfx::Slice => {
            b = new(0.4);
            b.hiss(0.0, 0.016, 0.07, 3000.0, 7800.0, 2.6, 1.0, Mid).hiss(0.05, 0.004, 0.09, 1300.0, 380.0, 2.2, 1.0, Mid).ring(0.02, &[(3100.0 + tk * 300.0, 0.12, 0.12)]).norm(0.7);
        }

        Sfx::Pistol => {
            b = new(0.7);
            shot(&mut b, 3600.0 + tk * 300.0, 130.0, 0.34, 1.9);
            b.norm(0.86);
        }
        Sfx::Revolver => {
            b = new(1.0);
            shot(&mut b, 3000.0 + tk * 200.0, 96.0, 0.55, 2.4);
            b.norm(0.95);
        }
        Sfx::Smg => {
            b = new(0.4);
            shot(&mut b, 4300.0 + tk * 400.0, 170.0, 0.18, 1.8);
            b.ring(0.012, &[(1900.0, 0.12, 0.03)]).norm(0.72);
        }
        Sfx::Shotgun => {
            b = new(1.2);
            shot(&mut b, 2500.0 + tk * 200.0, 78.0, 0.62, 2.8);
            b.hiss(0.0, 0.002, 0.2, 1500.0, 300.0, 0.6, 0.6, Low).norm(0.97);
        }
        Sfx::Rifle => {
            b = new(1.6);
            shot(&mut b, 4100.0 + tk * 200.0, 88.0, 0.9, 2.8);
            b.echo(0.21, 0.2).norm(0.97);
        }
        Sfx::Harvester => {
            b = new(0.6);
            shot(&mut b, 3400.0 + tk * 300.0, 120.0, 0.28, 2.3);
            b.norm(0.84);
        }
        Sfx::Thresher => {
            b = new(0.35);
            shot(&mut b, 3000.0 + tk * 400.0, 150.0, 0.14, 2.0);
            b.norm(0.72);
        }
        Sfx::Nail => {
            b = new(0.3);
            b.hiss(0.0, 0.0006, 0.05, 6000.0, 2200.0, 0.8, 1.2, Mid).ring(0.0, &[(1240.0 + tk * 160.0, 0.5, 0.04), (2900.0, 0.4, 0.03)]).tone(0.0, 0.001, 0.05, 210.0, 90.0, Sine, 0.8).norm(0.62);
        }
        Sfx::Bow => {
            b = new(0.6);
            b.tone(0.0, 0.0008, 0.22, 210.0, 150.0, Saw, 0.5).ring(0.0, &[(300.0, 0.7, 0.08), (640.0, 0.3, 0.05)]).hiss(0.004, 0.01, 0.1, 2600.0, 900.0, 1.0, 0.7, Mid).low(3200.0).norm(0.7);
        }
        Sfx::Cob => {
            b = new(1.2);
            b.hiss(0.0, 0.002, 0.18, 1800.0, 240.0, 0.7, 1.5, Low).tone(0.0, 0.001, 0.16, 240.0, 62.0, Sine, 1.4).drive(1.8).hiss(0.06, 0.06, 0.5, 2800.0, 700.0, 0.7, 0.4, Mid).norm(0.92);
        }
        Sfx::Arc | Sfx::Zap => {
            b = new(0.55);
            let base = if s == Sfx::Arc { 92.0 } else { 128.0 + tk * 24.0 };
            let mut p = 0.0f32;
            let mut gate = 0.0f32;
            for i in 0..b.v.len() {
                let t = i as f32 / RATE;
                if i % 90 == 0 {
                    gate = if b.rng.chance(0.62) { b.rng.range(0.3, 1.0) } else { 0.0 };
                }
                p = (p + base * (1.0 + 0.4 * (t * 47.0).sin()) / RATE).fract();
                b.v[i] = (Saw.at(p) * 0.6 + b.rng.sf() * 0.8) * gate * env(t, 0.001, 0.3);
            }
            b.high(900.0).hiss(0.0, 0.0003, 0.03, 8000.0, 3000.0, 0.7, 1.0, High).norm(0.62);
        }
        Sfx::Beam => {
            b = new(0.5);
            b.tone(0.0, 0.002, 0.24, 2400.0, 340.0, Saw, 0.5).tone(0.0, 0.002, 0.24, 2420.0, 330.0, Square, 0.35).low(4200.0).norm(0.55);
        }
        Sfx::Click => {
            b = new(0.12);
            b.ring(0.0, &[(2100.0, 0.7, 0.016), (3400.0, 0.4, 0.012)]).ring(0.035, &[(1500.0, 0.6, 0.02)]).norm(0.4);
        }
        Sfx::Ricochet => {
            b = new(0.6);
            let f = 2700.0 + tk * 700.0;
            b.tone(0.0, 0.001, 0.28, f, f * 0.42, Sine, 0.6).tone(0.0, 0.001, 0.22, f * 1.51, f * 0.6, Tri, 0.22).hiss(0.0, 0.0003, 0.015, 7000.0, 4000.0, 0.9, 1.0, Mid).norm(0.42);
        }
        Sfx::Casing => {
            b = new(0.4);
            let f = 3800.0 + tk * 600.0;
            b.ring(0.0, &[(f, 0.6, 0.06), (f * 1.37, 0.4, 0.05)]).ring(0.09, &[(f * 1.02, 0.35, 0.05), (f * 1.4, 0.2, 0.04)]).ring(0.15, &[(f * 0.99, 0.18, 0.04)]).norm(0.2);
        }

        Sfx::Boom => {
            b = new(1.9);
            boom(&mut b, 0.9, 62.0 + tk * 8.0);
            b.norm(0.97);
        }
        Sfx::BigBoom => {
            b = new(3.2);
            boom(&mut b, 1.6, 44.0);
            b.echo(0.31, 0.22).norm(1.0);
        }
        Sfx::Doom => {
            b = new(7.0);
            boom(&mut b, 3.4, 30.0);
            b.hiss(0.2, 0.7, 3.2, 420.0, 45.0, 0.7, 2.4, Low).tone(0.0, 0.01, 3.0, 58.0, 21.0, Sine, 1.6).drive(1.5).echo(0.43, 0.3).norm(1.0);
        }
        Sfx::Implode => {
            b = new(2.0);
            b.tone(0.0, 0.7, 0.12, 60.0, 900.0, Sine, 0.8).hiss(0.0, 0.7, 0.1, 200.0, 5200.0, 1.2, 0.8, Mid).tone(0.78, 0.002, 0.5, 170.0, 30.0, Sine, 1.8).hiss(0.78, 0.002, 0.3, 1500.0, 90.0, 0.8, 1.4, Low).drive(1.4).norm(0.95);
        }
        Sfx::Freeze => {
            b = new(1.0);
            b.hiss(0.0, 0.02, 0.4, 7000.0, 3200.0, 0.9, 0.6, High).crackle(0.0, 0.7, 120.0, 2600.0, 9000.0, 0.3);
            b.ring(0.05, &[(1870.0 + tk * 300.0, 0.2, 0.4), (2790.0, 0.14, 0.3)]).norm(0.6);
        }
        Sfx::Pop => {
            b = new(0.25);
            b.hiss(0.0, 0.0002, 0.025, 5200.0, 1200.0, 0.7, 1.4, Low).tone(0.0, 0.0004, 0.04, 480.0 + tk * 120.0, 130.0, Sine, 1.0).norm(0.85);
        }
        Sfx::Whistle => {
            b = new(1.4);
            b.tone(0.0, 0.08, 0.8, 1900.0, 3400.0, Sine, 0.4).hiss(0.0, 0.05, 0.8, 2400.0, 4200.0, 3.0, 0.5, Mid).norm(0.42);
        }

        // Vowel shapes: ah (700,1150,2500), oh (480,850,2400), ee (300,2200,2900), uh (560,1100,2350)
        Sfx::Ouch => {
            b = new(0.34);
            let p = 190.0 + tk * 34.0;
            let from: [f32; 3] = [[700.0, 1150.0, 2500.0], [560.0, 1100.0, 2350.0], [480.0, 850.0, 2400.0], [620.0, 1500.0, 2500.0]][take as usize % 4];
            b.voice(0.0, 0.2 + tk * 0.025, &[p * 1.5, p * 1.15, p * 0.72], &[from, [420.0, 780.0, 2300.0]], 0.22, 1.0);
            b.tone(0.0, 0.004, 0.06, p * 0.9, p * 0.5, Sine, 0.12).norm(0.66);
        }
        Sfx::Yell => {
            b = new(0.95);
            let p = 270.0 + tk * 60.0;
            b.voice(0.0, 0.72 + tk * 0.1, &[p, p * 1.75, p * 1.9, p * 1.5, p * 0.9], &[[620.0, 1250.0, 2500.0], [820.0, 1350.0, 2700.0], [760.0, 1200.0, 2600.0], [480.0, 900.0, 2400.0]], 0.16, 1.0);
            b.norm(0.7);
        }
        Sfx::Sigh => {
            b = new(1.1);
            let p = 170.0 - tk * 22.0;
            b.voice(0.0, 0.95, &[p * 1.2, p, p * 0.75, p * 0.5], &[[600.0, 1050.0, 2400.0], [460.0, 850.0, 2300.0], [330.0, 700.0, 2200.0]], 0.55, 1.0);
            b.norm(0.55);
        }
        Sfx::Hum => {
            // Small talk.
            b = new(0.5);
            let p = 180.0 + tk * 30.0;
            b.voice(0.0, 0.15, &[p, p * 1.25], &[[360.0, 1900.0, 2700.0], [600.0, 1200.0, 2500.0]], 0.1, 0.8);
            b.voice(0.17, 0.2, &[p * 1.3, p * (0.85 + tk * 0.2)], &[[480.0, 850.0, 2400.0], [330.0, 760.0, 2300.0]], 0.1, 0.8);
            b.norm(0.36);
        }

        Sfx::Button => {
            b = new(0.2);
            b.ring(0.0, &[(620.0, 0.8, 0.03), (1500.0, 0.5, 0.02)]).ring(0.055, &[(880.0, 0.4, 0.025)]).norm(0.5);
        }
        Sfx::Relay => {
            b = new(0.12);
            b.ring(0.0, &[(1700.0 + tk * 500.0, 0.8, 0.014), (3300.0, 0.5, 0.01)]).norm(0.26);
        }
        Sfx::Boing => {
            b = new(0.7);
            let mut p = 0.0f32;
            for i in 0..b.v.len() {
                let t = i as f32 / RATE;
                let hz = (150.0 + tk * 40.0) * (1.0 + t * 1.6) * (1.0 + 0.36 * (t * 118.0).sin() * (-t * 5.0).exp());
                p = (p + hz / RATE).fract();
                b.v[i] = Tri.at(p) * env(t, 0.002, 0.42);
            }
            b.norm(0.55);
        }
        Sfx::Bell => {
            b = new(3.0);
            b.ring(0.0, &[(523.0, 0.7, 1.5), (1046.5, 0.5, 1.1), (1257.0, 0.4, 0.9), (1570.0, 0.35, 0.7), (2093.0, 0.3, 0.5), (2820.0, 0.15, 0.3)]).hiss(0.0, 0.0003, 0.01, 6000.0, 3000.0, 1.0, 0.5, Mid).norm(0.62);
        }
        Sfx::Squeak => {
            b = new(0.35);
            b.voice(0.0, 0.2, &[620.0 + tk * 90.0, 980.0, 760.0], &[[900.0, 1900.0, 3100.0], [1200.0, 2400.0, 3300.0]], 0.08, 1.0).norm(0.55);
        }
        Sfx::Beep => {
            b = new(0.12);
            b.tone(0.0, 0.002, 0.06, 1660.0, 1660.0, Square, 0.7).norm(0.28);
        }
        Sfx::Inject => {
            b = new(0.45);
            b.hiss(0.0, 0.03, 0.18, 2600.0, 1200.0, 2.6, 0.7, Mid).ring(0.0, &[(2700.0, 0.2, 0.02)]).tone(0.04, 0.03, 0.14, 240.0, 520.0, Sine, 0.4).norm(0.45);
        }
        Sfx::Ignite => {
            b = new(0.8);
            b.hiss(0.0, 0.03, 0.4, 480.0, 1500.0 + tk * 300.0, 0.8, 1.3, Low).crackle(0.0, 0.35, 90.0, 900.0, 4200.0, 0.3).norm(0.62);
        }
        Sfx::Quench => {
            b = new(1.1);
            b.hiss(0.0, 0.015, 0.6, 7600.0 - tk * 1200.0, 2900.0, 0.8, 0.9, High).norm(0.5);
        }
        Sfx::Sizzle => {
            b = new(0.6);
            b.hiss(0.0, 0.02, 0.32, 5200.0, 3800.0 + tk * 700.0, 1.1, 0.6, High).crackle(0.0, 0.42, 140.0, 2600.0, 7000.0, 0.22).norm(0.34);
        }
        Sfx::Clunk => {
            b = new(0.4);
            b.ring(0.0, &[(310.0, 0.9, 0.06), (760.0, 0.5, 0.05), (1900.0, 0.3, 0.05)]).tone(0.0, 0.001, 0.06, 150.0, 80.0, Sine, 0.8).norm(0.62);
        }
        Sfx::Connect => {
            b = new(0.25);
            b.ring(0.0, &[(980.0, 0.7, 0.03), (2400.0, 0.4, 0.02)]).ring(0.07, &[(1470.0, 0.8, 0.05), (2940.0, 0.3, 0.03)]).norm(0.42);
        }

        Sfx::Hover => {
            b = new(0.05);
            b.ring(0.0, &[(1250.0, 0.6, 0.012)]).norm(0.1);
        }
        Sfx::Tap => {
            b = new(0.1);
            b.ring(0.0, &[(840.0, 0.8, 0.025), (1680.0, 0.4, 0.015)]).norm(0.3);
        }
        Sfx::Open => {
            b = new(0.25);
            b.ring(0.0, &[(523.0, 0.7, 0.05)]).ring(0.045, &[(784.0, 0.7, 0.08), (1568.0, 0.2, 0.04)]).norm(0.3);
        }
        Sfx::Close => {
            b = new(0.25);
            b.ring(0.0, &[(784.0, 0.7, 0.05)]).ring(0.045, &[(523.0, 0.7, 0.08), (1046.0, 0.2, 0.04)]).norm(0.3);
        }
        Sfx::Spawn => {
            b = new(0.25);
            b.tone(0.0, 0.003, 0.07, 240.0 + tk * 50.0, 620.0, Sine, 0.9).hiss(0.0, 0.002, 0.03, 1500.0, 2600.0, 1.0, 0.3, Mid).norm(0.45);
        }
        Sfx::Erase => {
            b = new(0.35);
            b.tone(0.0, 0.004, 0.11, 560.0, 130.0, Sine, 0.8).hiss(0.0, 0.01, 0.12, 2600.0, 600.0, 1.0, 0.4, Mid).norm(0.4);
        }
        Sfx::Pin => {
            b = new(0.3);
            b.ring(0.0, &[(1320.0, 0.7, 0.05), (2640.0, 0.4, 0.04), (3960.0, 0.2, 0.03)]).norm(0.32);
        }
        Sfx::Nope => {
            b = new(0.3);
            b.tone(0.0, 0.002, 0.07, 190.0, 180.0, Square, 0.5).tone(0.1, 0.002, 0.09, 150.0, 140.0, Square, 0.5).low(1800.0).norm(0.3);
        }
        Sfx::Undo => {
            b = new(0.3);
            for (i, f) in [784.0, 659.0, 523.0].into_iter().enumerate() {
                b.ring(i as f32 * 0.05, &[(f, 0.7, 0.05)]);
            }
            b.norm(0.32);
        }
        Sfx::Save => {
            b = new(0.7);
            for (i, f) in [523.0, 659.0, 784.0, 1046.5].into_iter().enumerate() {
                b.ring(i as f32 * 0.07, &[(f, 0.7, 0.14), (f * 2.0, 0.2, 0.08)]);
            }
            b.norm(0.38);
        }
        Sfx::Slow => {
            b = new(0.6);
            b.tone(0.0, 0.01, 0.34, 420.0, 110.0, Tri, 0.8).low(1400.0).norm(0.4);
        }
        Sfx::Fast => {
            b = new(0.5);
            b.tone(0.0, 0.01, 0.26, 130.0, 440.0, Tri, 0.8).low(1800.0).norm(0.4);
        }

        // ---- loops -----------------------------------------------------------------------
        Sfx::Fire => {
            b = new(3.6);
            noise_loop(&mut b, |t, r, f| {
                let sway = 0.7 + 0.3 * (t * 5.3).sin() * (t * 2.1).cos();
                f[0].run(r.sf(), 340.0 * sway + 120.0, 0.7).0 * 1.5 * sway + f[1].run(r.sf(), 2400.0, 0.7).1 * 0.1
            });
            for _ in 0..70 {
                let (t, hz, a) = (b.rng.f() * 3.4, b.rng.range(700.0, 4600.0), b.rng.f().powi(3) * 1.1);
                b.ring(t, &[(hz, a, 0.008), (hz * 0.5, a * 0.7, 0.012)]);
            }
            b.seamless(0.5).norm(0.42);
            return b.pcm();
        }
        Sfx::Motor => {
            b = new(1.2);
            // Whole numbers of cycles per second loop without a seam.
            for i in 0..b.v.len() {
                let t = i as f32 / RATE;
                b.v[i] = Saw.at((t * 72.0).fract()) * 0.4 + Tri.at((t * 144.0).fract()) * 0.4 + (t * TAU * 575.0).sin() * 0.09 * (1.0 + (t * TAU * 24.0).sin());
            }
            b.low(1500.0).join(0.2).norm(0.32);
            return b.pcm();
        }
        Sfx::Saw => {
            b = new(1.2);
            for i in 0..b.v.len() {
                let t = i as f32 / RATE;
                b.v[i] = Saw.at((t * 330.0).fract()) * 0.3 + Square.at((t * 662.0).fract()) * 0.16 + (t * TAU * 1986.0).sin() * 0.14 + b.rng.sf() * 0.05;
            }
            b.high(260.0).join(0.2).norm(0.28);
            return b.pcm();
        }
        Sfx::Chainsaw => {
            b = new(1.2);
            for i in 0..b.v.len() {
                let t = i as f32 / RATE;
                let puff = Pulse.at((t * 94.0).fract());
                b.v[i] = puff * 0.7 + Saw.at((t * 188.0).fract()) * 0.4 + b.rng.sf() * 0.3 * (0.4 + puff.max(0.0)) + Square.at((t * 47.0).fract()) * 0.25;
            }
            b.drive(1.7).low(3600.0).join(0.2).norm(0.5);
            return b.pcm();
        }
        Sfx::Thrust | Sfx::Flame => {
            b = new(2.6);
            let thick = s == Sfx::Thrust;
            noise_loop(&mut b, |t, r, f| {
                let w = 1.0 + 0.16 * (t * 31.0).sin() + 0.1 * (t * 73.0).sin();
                f[0].run(r.sf(), if thick { 420.0 } else { 900.0 } * w, 0.8).0 * 1.6 + f[1].run(r.sf(), if thick { 1500.0 } else { 3000.0 }, 0.6).1 * 0.35
            });
            b.drive(1.5).seamless(0.4).norm(0.5);
            return b.pcm();
        }
        Sfx::Air | Sfx::Pour | Sfx::Frost => {
            b = new(2.4);
            let (hz, q) = match s {
                Sfx::Air => (780.0, 0.8),
                Sfx::Pour => (1900.0, 1.2),
                _ => (4200.0, 1.4),
            };
            noise_loop(&mut b, |t, r, f| f[0].run(r.sf(), hz * (1.0 + 0.12 * (t * 9.0).sin()), q).1 * (0.85 + 0.15 * (t * 21.0).sin()));
            if s == Sfx::Pour {
                for _ in 0..40 {
                    let (t, f) = (b.rng.f() * 2.2, b.rng.range(500.0, 1700.0));
                    b.tone(t, 0.003, 0.03, f, f * 1.7, Sine, 0.2);
                }
            }
            b.seamless(0.4).norm(0.32);
            return b.pcm();
        }
        Sfx::Buzz => {
            b = new(1.2);
            for i in 0..b.v.len() {
                let t = i as f32 / RATE;
                let flick = 0.7 + 0.3 * ((t * 23.0).fract() * 7.0).sin();
                b.v[i] = (Saw.at((t * 100.0).fract()) + Square.at((t * 200.0).fract()) * 0.5) * flick + b.rng.sf() * 0.16;
            }
            b.high(500.0).join(0.2).norm(0.26);
            return b.pcm();
        }
        Sfx::Belt => {
            b = new(1.2);
            noise_loop(&mut b, |t, r, f| f[0].run(r.sf(), 300.0, 0.9).0 * 0.9 + Tri.at((t * 48.0).fract()) * 0.25);
            for i in 0..10 {
                b.ring(i as f32 * 0.125, &[(900.0, 0.25, 0.012), (460.0, 0.3, 0.02)]);
            }
            b.join(0.2).norm(0.3);
            return b.pcm();
        }
        Sfx::Siren => {
            b = new(2.2);
            let mut p = 0.0f32;
            for i in 0..b.v.len() {
                let t = i as f32 / RATE;
                let hz = 640.0 + 210.0 * (t * std::f32::consts::PI).sin();
                p = (p + hz / RATE).fract();
                b.v[i] = Square.at(p) * 0.5 + Tri.at(p) * 0.4;
            }
            b.low(2300.0).join(0.2).norm(0.34);
            return b.pcm();
        }
        Sfx::Fuse => {
            b = new(2.0);
            noise_loop(&mut b, |t, r, f| f[0].run(r.sf(), 6200.0, 1.0).1 * (0.7 + 0.3 * (t * 61.0).sin()));
            b.crackle(0.0, 1.9, 60.0, 3000.0, 8000.0, 0.3).seamless(0.2).norm(0.24);
            return b.pcm();
        }
        Sfx::Ray => {
            b = new(1.2);
            for i in 0..b.v.len() {
                let t = i as f32 / RATE;
                b.v[i] = Saw.at((t * 220.0).fract()) * 0.4 + Saw.at((t * 223.0).fract()) * 0.4 + (t * TAU * 1760.0).sin() * 0.12;
            }
            b.low(2600.0).join(0.2).norm(0.24);
            return b.pcm();
        }
        Sfx::Blend => {
            b = new(1.2);
            for i in 0..b.v.len() {
                let t = i as f32 / RATE;
                b.v[i] = Saw.at((t * 182.0).fract()) * 0.5 + Square.at((t * 364.0).fract()) * 0.24 + b.rng.sf() * 0.28;
            }
            b.low(4600.0).join(0.2).norm(0.46);
            return b.pcm();
        }
        Sfx::Scrape => {
            b = new(1.6);
            noise_loop(&mut b, |t, r, f| f[0].run(r.sf(), 1300.0, 0.9).1 * (0.6 + 0.4 * (t * 47.0).sin()) + f[1].run(r.sf(), 380.0, 0.9).0 * 0.6);
            b.seamless(0.3).norm(0.3);
            return b.pcm();
        }

        // ---- places ----------------------------------------------------------------------
        Sfx::Wind | Sfx::Dusk | Sfx::Birds => {
            b = new(11.0);
            noise_loop(&mut b, |t, r, f| {
                let gust = 0.55 + 0.25 * (t * 0.571).sin() + 0.2 * (t * 1.31 + 1.0).sin();
                f[0].run(r.sf(), 260.0 + 340.0 * gust, 0.9).0 * gust * 0.9
            });
            if s == Sfx::Dusk {
                // Crickets: short bursts of chirps, two of them answering each other.
                for (start, hz, amp) in [(0.4, 4300.0, 0.045), (1.0, 4720.0, 0.03)] {
                    let mut t = start;
                    while t < 10.2 {
                        for k in 0..5 {
                            b.tone(t + k as f32 * 0.047, 0.006, 0.022, hz, hz * 0.985, Sine, amp);
                        }
                        t += 0.9 + b.rng.f() * 0.9;
                    }
                }
                for t in [3.1, 8.0] {
                    // An owl, far away.
                    b.tone(t, 0.06, 0.2, 410.0, 385.0, Sine, 0.05).tone(t + 0.42, 0.05, 0.4, 400.0, 350.0, Sine, 0.055);
                }
            }
            if s == Sfx::Birds {
                for _ in 0..13 {
                    let (t, f, n) = (b.rng.f() * 9.6, b.rng.range(2300.0, 4200.0), 2 + b.rng.below(4));
                    for k in 0..n {
                        let g = f * b.rng.range(0.85, 1.25);
                        let to = g * b.rng.range(0.75, 1.35);
                        b.tone(t + k as f32 * 0.09, 0.012, 0.04, g, to, Sine, 0.045);
                    }
                }
            }
            b.seamless(1.0).norm(if s == Sfx::Wind { 0.34 } else { 0.28 });
            return b.pcm();
        }
        Sfx::Cave => {
            b = new(11.0);
            noise_loop(&mut b, |t, r, f| f[0].run(r.sf(), 130.0 + 30.0 * (t * 0.57).sin(), 1.0).0 * 0.9);
            for _ in 0..9 {
                let (t, f) = (b.rng.f() * 9.0, b.rng.range(600.0, 1300.0));
                for k in 0..4 {
                    b.tone(t + k as f32 * 0.17, 0.002, 0.05, f, f * 2.0, Sine, 0.13 * 0.45f32.powi(k));
                }
            }
            b.seamless(1.0).norm(0.3);
            return b.pcm();
        }
        Sfx::Room => {
            b = new(4.0);
            noise_loop(&mut b, |_, r, f| f[0].run(r.sf(), 190.0, 0.8).0);
            for i in 0..b.v.len() {
                b.v[i] += (i as f32 / RATE * TAU * 100.0).sin() * 0.03;
            }
            b.seamless(0.5).norm(0.12);
            return b.pcm();
        }
        Sfx::Space => {
            b = new(12.0);
            noise_loop(&mut b, |t, r, f| f[0].run(r.sf(), 90.0 + 26.0 * (t * 0.52).sin(), 2.0).0 * 0.6 + f[1].run(r.sf(), 700.0 + 300.0 * (t * 0.26).sin(), 14.0).1 * 0.05);
            b.seamless(1.5).norm(0.22);
            return b.pcm();
        }
        Sfx::Under => {
            b = new(5.0);
            noise_loop(&mut b, |t, r, f| f[0].run(r.sf(), 240.0 + 60.0 * (t * 2.1).sin(), 1.6).0);
            b.seamless(0.7).norm(0.36);
            return b.pcm();
        }

        // ---- version 0.3 -----------------------------------------------------------------
        Sfx::Musket => {
            b = new(2.0);
            shot(&mut b, 2100.0, 64.0, 0.95, 2.7);
            b.hiss(0.0, 0.002, 0.3, 900.0, 180.0, 0.6, 0.7, Low).echo(0.24, 0.18).norm(0.97);
        }
        Sfx::Rail => {
            b = new(1.6);
            b.tone(0.0, 0.0005, 0.3, 3400.0, 110.0, Saw, 0.8).hiss(0.0, 0.0003, 0.22, 8000.0, 900.0, 0.7, 1.4, High).tone(0.0, 0.001, 0.45, 170.0, 30.0, Sine, 1.6);
            b.drive(2.0).echo(0.17, 0.22).norm(0.95);
        }
        Sfx::Charge => {
            b = new(0.9);
            b.tone(0.0, 0.62, 0.06, 130.0, 1900.0, Saw, 0.4).tone(0.0, 0.62, 0.06, 134.0, 1960.0, Square, 0.25).low(3600.0).norm(0.4);
        }
        Sfx::Sling => {
            b = new(0.3);
            b.tone(0.0, 0.001, 0.07, 350.0 + tk * 40.0, 150.0, Tri, 0.8).hiss(0.0, 0.002, 0.04, 1800.0, 700.0, 1.2, 0.5, Mid).norm(0.5);
        }
        Sfx::Puff => {
            b = new(0.9);
            b.hiss(0.0, 0.004, 0.25, 1400.0, 160.0, 0.7, 1.6, Low).tone(0.0, 0.002, 0.2, 130.0, 45.0, Sine, 1.2).hiss(0.03, 0.08, 0.4, 2400.0, 600.0, 0.8, 0.35, Mid).norm(0.9);
        }
        Sfx::Cannon => {
            b = new(2.6);
            boom(&mut b, 1.2, 50.0);
            b.hiss(0.0, 0.0004, 0.06, 4200.0, 1200.0, 0.7, 1.2, High).echo(0.26, 0.22).norm(1.0);
        }
        Sfx::Warp => {
            b = new(1.0);
            b.tone(0.0, 0.02, 0.24, 300.0, 1800.0, Sine, 0.5).tone(0.05, 0.02, 0.24, 450.0, 2700.0, Tri, 0.3).ring(0.25, &[(2093.0, 0.3, 0.3), (3136.0, 0.2, 0.25)]).norm(0.5);
        }
        Sfx::Piano => {
            // Middle C. Everything else is played faster or slower.
            b = new(2.4);
            b.ring(0.0, &[(261.6, 0.9, 0.8), (523.4, 0.5, 0.6), (785.9, 0.34, 0.42), (1049.4, 0.2, 0.3), (1314.0, 0.13, 0.2), (1581.0, 0.08, 0.15), (263.0, 0.4, 0.7)]);
            b.hiss(0.0, 0.0006, 0.014, 2400.0, 800.0, 0.8, 0.5, Mid).norm(0.6);
        }
        Sfx::Chime => {
            b = new(1.6);
            b.ring(0.0, &[(1046.5, 0.9, 0.55), (2878.0, 0.34, 0.2), (5600.0, 0.12, 0.07)]).hiss(0.0, 0.0003, 0.006, 7000.0, 4000.0, 1.0, 0.4, Mid).norm(0.5);
        }
        Sfx::Dark => {
            b = new(1.4);
            b.tone(0.0, 0.002, 0.5, 900.0, 36.0, Saw, 0.5).tone(0.0, 0.002, 0.5, 450.0, 28.0, Square, 0.3).low(2600.0).hiss(0.0, 0.001, 0.1, 3000.0, 500.0, 0.8, 0.6, Mid).norm(0.72);
        }
        Sfx::Gurgle => {
            b = new(0.6);
            for i in 0..7 {
                let (t, f) = (i as f32 * 0.06 + b.rng.f() * 0.03, b.rng.range(160.0, 400.0 + tk * 90.0));
                b.tone(t, 0.004, 0.05, f, f * 1.7, Sine, 0.5);
            }
            b.norm(0.42);
        }
        Sfx::Hiss => {
            b = new(1.8);
            noise_loop(&mut b, |t, r, f| f[0].run(r.sf(), 5200.0, 0.8).1 * (0.9 + 0.1 * (t * 33.0).sin()) + f[1].run(r.sf(), 1700.0, 0.8).1 * 0.3);
            b.seamless(0.3).norm(0.3);
            return b.pcm();
        }
        Sfx::Chop => {
            // Blades going round: a soft thud with every turn.
            b = new(1.0);
            noise_loop(&mut b, |t, r, f| {
                let beat = (1.0 - (t * 14.0).fract()).powi(3);
                f[0].run(r.sf(), 260.0 + 300.0 * beat, 0.9).0 * (0.25 + beat) + Saw.at((t * 70.0).fract()) * 0.06
            });
            b.join(0.2).norm(0.42);
            return b.pcm();
        }
        Sfx::Grind => {
            b = new(1.2);
            noise_loop(&mut b, |t, r, f| f[0].run(r.sf(), 700.0, 1.2).1 * (0.5 + 0.5 * Square.at((t * 25.0).fract())) + Saw.at((t * 50.0).fract()) * 0.3 + f[1].run(r.sf(), 180.0, 0.9).0 * 0.6);
            b.drive(1.4).join(0.2).norm(0.4);
            return b.pcm();
        }
        Sfx::City => {
            // Far-off traffic, and once in a while a horn.
            b = new(12.0);
            noise_loop(&mut b, |t, r, f| {
                let wave = 0.6 + 0.4 * (t * 0.52).sin() * (t * 1.05).cos();
                f[0].run(r.sf(), 170.0 + 120.0 * wave, 0.9).0 * wave + f[1].run(r.sf(), 900.0, 0.8).1 * 0.05 * wave
            });
            for (t, hz) in [(2.6, 370.0), (2.95, 370.0), (8.1, 294.0)] {
                b.tone(t, 0.03, 0.16, hz, hz, Tri, 0.05).tone(t, 0.03, 0.16, hz * 1.26, hz * 1.26, Tri, 0.04);
            }
            b.seamless(1.0).norm(0.26);
            return b.pcm();
        }
        Sfx::Furnace => {
            b = new(9.0);
            noise_loop(&mut b, |t, r, f| {
                let breath = 0.7 + 0.3 * (t * 0.7).sin();
                f[0].run(r.sf(), 120.0 + 90.0 * breath, 1.1).0 * 1.2 * breath + f[1].run(r.sf(), 520.0, 0.9).1 * 0.12
            });
            for _ in 0..16 {
                let (t, hz) = (b.rng.f() * 8.0, b.rng.range(300.0, 900.0));
                b.tone(t, 0.01, 0.06, hz * 0.5, hz, Sine, 0.08);
            }
            for t in [2.2, 6.4] {
                b.ring(t, &[(212.0, 0.12, 0.5), (455.0, 0.07, 0.4), (731.0, 0.04, 0.3)]);
            }
            b.seamless(1.0).norm(0.32);
            return b.pcm();
        }
        Sfx::Sea => {
            // Waves rolling in, and two gulls.
            b = new(12.0);
            noise_loop(&mut b, |t, r, f| {
                let roll = 0.5 + 0.5 * (t * std::f32::consts::TAU / 6.0).sin();
                f[0].run(r.sf(), 240.0 + 900.0 * roll * roll, 0.8).0 * (0.25 + 0.75 * roll * roll) + f[1].run(r.sf(), 3200.0, 0.7).1 * 0.1 * roll.powi(4)
            });
            for (t, hz) in [(3.4, 1250.0), (3.8, 1180.0), (4.25, 1120.0), (9.3, 1400.0), (9.6, 1330.0)] {
                b.tone(t, 0.04, 0.12, hz, hz * 0.72, Tri, 0.045);
            }
            b.seamless(1.0).norm(0.3);
            return b.pcm();
        }
    }
    b.done()
}

use std::f32::consts::TAU;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sound_renders_and_is_audible() {
        let b = Bank::render();
        for &s in Sfx::ALL {
            for t in 0..s.takes() as u32 {
                let c = b.clip(b.pick(s, t));
                let peak = c.iter().map(|x| (*x as i32).abs()).max().unwrap_or(0);
                assert!(c.len() > 400, "{s:?} is too short");
                assert!(peak > 1500, "{s:?} is silent ({peak})");
            }
        }
        assert!(b.bytes() < 24 << 20);
    }

    #[test]
    fn loops_join_up() {
        for &s in Sfx::ALL.iter().filter(|s| s.looped()) {
            let c = make(s, 0);
            // The jump across the seam must not be bigger than the steps found inside the clip.
            let inner = c.windows(2).map(|w| (w[1] as i32 - w[0] as i32).abs()).max().unwrap();
            let seam = (c[0] as i32 - c[c.len() - 1] as i32).abs();
            assert!(seam <= inner, "{s:?}: seam {seam}, inner {inner}");
        }
    }
}
