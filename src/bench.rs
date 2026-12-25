//! Repeatable performance measurements. Run with `squashbox --bench`.

use crate::app::play::Play;
use crate::game::catalog::{self, find, items, picture, Act, Cat};
use crate::game::folk::Order;
use crate::game::liquid::find_liquid;
use crate::game::{maps, Game, PARTS};
use crate::gfx::canvas::Canvas;
use crate::jobs;
use crate::math::*;
use crate::mods;
use crate::phys::*;

const DT: f32 = 1.0 / 60.0;

fn floor_world() -> World {
    let mut w = World::new(Aabb::new(0.0, 0.0, 8192.0, 4096.0));
    let floor = [Poly::rect(0.0, 0.0, 8192.0, 200.0)];
    w.add_body(&BodyDef { pos: v2(0.0, 3800.0), polys: &floor, is_static: true, ..Default::default() });
    let wall = [Poly::rect(0.0, 0.0, 64.0, 3000.0)];
    for x in [1500.0, 5300.0] {
        w.add_body(&BodyDef { pos: v2(x, 800.0), polys: &wall, is_static: true, ..Default::default() });
    }
    w
}

/// Average milliseconds per step while everything is awake.
fn measure(name: &str, w: &mut World, settle: usize, steps: usize) {
    for b in &mut w.bodies {
        b.no_sleep = true;
    }
    for _ in 0..settle {
        w.step(DT);
    }
    let (mut broad, mut narrow, mut solve, mut worst) = (0.0, 0.0, 0.0, 0.0f32);
    let t0 = jobs::now_us();
    for _ in 0..steps {
        w.step(DT);
        broad += w.stats.broad_us;
        narrow += w.stats.narrow_us;
        solve += w.stats.solve_us;
        worst = worst.max(w.stats.total_us);
    }
    let ms = (jobs::now_us() - t0) as f32 / 1000.0 / steps as f32;
    let per = 1.0 / (steps as f32 * 1000.0);
    println!(
        "{name:<38} {:>6} bodies {:>6} contacts  {ms:>7.3} ms/step  (broad {:.2}, narrow {:.2}, solve {:.2}, worst {:.2})  = {:.0} steps/s",
        w.stats.awake,
        w.stats.contacts,
        broad * per,
        narrow * per,
        solve * per,
        worst / 1000.0,
        1000.0 / ms
    );
}

fn pile(n: usize) -> World {
    let mut w = floor_world();
    let mut rng = Rng::new(5);
    for i in 0..n {
        let s = rng.range(12.0, 28.0);
        let p = if i % 4 == 0 { Poly::circle(V2::ZERO, s * 0.5) } else { Poly::rect(-s / 2.0, -s / 3.0, s / 2.0, s / 3.0) };
        let m = p.mass(0.03);
        let at = v2(1620.0 + (i % 120) as f32 * 30.0, 3700.0 - (i / 120) as f32 * 30.0);
        w.add_body(&BodyDef { pos: at, mass: m.mass, inertia: m.inertia, polys: &[p], ..Default::default() });
    }
    w
}

pub fn physics() {
    println!("SIMD: {}, threads: {}", simd_name(), jobs::threads());
    measure("1,000 mixed shapes, piled", &mut pile(1000), 200, 200);
    measure("5,000 mixed shapes, piled", &mut pile(5000), 200, 200);
    measure("10,000 mixed shapes, piled", &mut pile(10000), 200, 120);
    let mut w = pile(10000);
    for _ in 0..2000 {
        w.step(DT);
        if w.awake.is_empty() {
            break;
        }
    }
    w.step(DT);
    w.step(DT);
    println!("10,000 settled shapes: {} awake, {:.3} ms/step", w.awake.len(), w.stats.total_us / 1000.0);
}

// ---- the whole game ---------------------------------------------------------------------

fn put(g: &mut Game, key: &str, x: f32, up: f32, flip: bool) -> Vec<u32> {
    let i = find(key).expect("no such item");
    let foot = if matches!(items()[i as usize].act, Act::Folk(_)) { 4.0 } else { 0.0 };
    let at = v2(g.map.start.x + x, g.map.horizon - up - picture(i).h as f32 * 0.5 + foot);
    g.spawn(i, at, flip)
}

/// So many drops of a liquid, side by side and layer by layer.
fn flood(g: &mut Game, key: &str, x: f32, up: f32, wide: f32, n: usize) {
    let k = find_liquid(key).expect("no such liquid");
    let row = (wide / 4.8) as usize;
    for i in 0..n {
        let p = v2(g.map.start.x + x + (i % row) as f32 * 4.8, g.map.horizon - up - (i / row) as f32 * 4.8);
        g.pour(k, p, V2::ZERO, 0.0, 1, 1);
    }
}

const FOLK: [&str; 6] = ["pumpkin", "butternut", "melon", "cuke", "luffa", "calabash"];

type Build = fn(&mut Game);

/// What it is called, which place it is in, and what gets built there.
const SCENES: [(&str, &str, Build); 10] = [
    ("60 patchfolk walking about", "patch", |g| {
        for i in 0..60 {
            put(g, FOLK[i % 6], i as f32 * 30.0 - 900.0, 0.0, i % 2 == 0);
        }
        for (i, f) in g.folks.iter_mut().enumerate() {
            f.order = Order::Walk(if i % 2 == 0 { -1 } else { 1 });
        }
    }),
    ("200 patchfolk in a heap", "patch", |g| {
        for i in 0..200 {
            put(g, FOLK[i % 6], (i % 20) as f32 * 24.0 - 240.0, 40.0 + (i / 20) as f32 * 70.0, i % 2 == 0);
        }
    }),
    ("1,500 crates and ten powder kegs", "patch", |g| {
        for i in 0..1500 {
            put(g, if i % 3 == 0 { "crate" } else { "smallcrate" }, (i % 60) as f32 * 38.0 - 1140.0, (i / 60) as f32 * 38.0, false);
        }
        for i in 0..10 {
            let id = put(g, "keg", i as f32 * 220.0 - 1000.0, 980.0, false)[0];
            g.activate(id, true);
        }
    }),
    ("150 hay bales on fire", "patch", |g| {
        for i in 0..150 {
            let id = put(g, "hay", (i % 30) as f32 * 56.0 - 840.0, (i / 30) as f32 * 34.0, false)[0];
            g.ignite(id);
        }
    }),
    ("20 rifles against 40 patchfolk", "patch", |g| {
        for i in 0..20 {
            let side = i % 2 == 0;
            let id = put(g, "smg", if side { -620.0 } else { 620.0 }, 12.0 + (i / 2) as f32 * 14.0, !side)[0];
            g.phys.set_pinned(id, true);
            g.activate(id, true);
        }
        for i in 0..40 {
            put(g, FOLK[i % 6], i as f32 * 22.0 - 430.0, 0.0, i % 2 == 0);
        }
    }),
    ("11,000 drops of water, 60 crates", "patch", |g| {
        for i in 0..60 {
            put(g, "smallcrate", (i % 20) as f32 * 40.0 - 400.0, 700.0 + (i / 20) as f32 * 40.0, false);
        }
        flood(g, "water", -300.0, 10.0, 600.0, 11_000);
    }),
    ("Lava, nitro, cement, slime, 20 folk", "shed", |g| {
        for (i, k) in ["lava", "nitro", "cement", "slime"].into_iter().enumerate() {
            flood(g, k, i as f32 * 260.0 - 520.0, 120.0, 200.0, 1500);
        }
        for i in 0..20 {
            put(g, FOLK[i % 6], i as f32 * 50.0 - 500.0, 0.0, i % 2 == 0);
        }
    }),
    ("260 seeds, and water for them", "farm", |g| {
        let all: Vec<&str> = catalog::base().iter().filter(|i| matches!(i.act, Act::Seed(_))).map(|i| i.key).collect();
        for i in 0..260 {
            put(g, all[i % all.len()], i as f32 * 8.0 - 1040.0, 4.0, false);
        }
        flood(g, "water", -1000.0, 60.0, 2000.0, 3000);
    }),
    ("80 patchfolk downtown", "downtown", |g| {
        for i in 0..80 {
            put(g, FOLK[i % 6], i as f32 * 24.0 - 960.0, 0.0, i % 2 == 0);
        }
        for (i, f) in g.folks.iter_mut().enumerate() {
            f.order = Order::Walk(if i % 2 == 0 { -1 } else { 1 });
        }
    }),
    ("Everything on the shelves, once", "patch", |g| {
        let all: Vec<&str> = catalog::base().iter().filter(|i| i.cat != Cat::Hidden && !matches!(i.act, Act::Liquid(_))).map(|i| i.key).collect();
        for (i, k) in all.into_iter().enumerate() {
            put(g, k, (i % 30) as f32 * 64.0 - 960.0, 10.0 + (i / 30) as f32 * 90.0, false);
        }
    }),
];

/// Everything from the three mods that come with the game, five times. All of it follows rules.
fn modded(g: &mut Game) {
    let all: Vec<&str> = items()[catalog::own()..].iter().filter(|i| !matches!(i.act, Act::Liquid(_))).map(|i| i.key).collect();
    for i in 0..all.len() * 5 {
        put(g, all[i % all.len()], (i % 40) as f32 * 50.0 - 1000.0, 10.0 + (i / 40) as f32 * 90.0, false);
    }
}

/// Rules, physics, sparks and pictures together, in scenes heavier than anyone should build.
pub fn game() {
    println!("SIMD: {}, threads: {}. Times in milliseconds; a frame at 60 Hz has 16.7.", simd_name(), jobs::threads());
    println!("{:<38}{:>7}{:>7} |{:>7}{:>7}{:>7} |{:>8}{:>8}{:>8} |{:>6}  busiest parts", "", "things", "awake", "step", "p99", "worst", "720p", "1080p", "far out", "save");
    for (name, place, build) in SCENES {
        scene(name, place, build);
    }
    mods::install(&mut mods::find_all(None, None, &[]));
    scene("All things of three mods, five times", "patch", modded);
    mods::uninstall();
}

/// Build it, let it run for five seconds, look at it, and save it.
fn scene(name: &str, place: &str, build: Build) {
    let place = maps::find(place).expect("no such place");
    let mut g = Game::new(maps::map(place));
    g.furnish();
    build(&mut g);
    let mut times = Vec::new();
    let mut parts = [0.0f32; PARTS.len()];
    let mut awake = 0;
    for _ in 0..300 {
        g.step();
        g.noises.clear();
        times.push(g.cost.total / 1000.0);
        for (a, b) in parts.iter_mut().zip(&g.cost.parts) {
            *a += b / 1000.0;
        }
        awake = awake.max(g.phys.stats.awake);
    }
    let things = g.ids().count();
    let mean = times.iter().sum::<f32>() / times.len() as f32;
    times.sort_by(f32::total_cmp);
    let mut p = Play::with(g, place);
    p.at = v2(p.g.map.start.x, p.g.map.horizon - 120.0);
    let mut draw = |w: usize, h: usize, tall: f32| {
        (p.level, p.tall) = (0.0, tall);
        let mut ui = Canvas::default();
        ui.reset(w.div_ceil(h / 360) as i32, 360);
        let mut out = vec![0u32; w * h];
        p.paint(&mut out, w, h, &ui, h / 360, false);
        let t = jobs::now_us();
        for _ in 0..40 {
            p.paint(&mut out, w, h, &ui, h / 360, false);
        }
        (jobs::now_us() - t) as f32 / 40_000.0
    };
    let (a, b, c) = (draw(1280, 720, 360.0), draw(1920, 1080, 360.0), draw(1920, 1080, 1080.0));
    let t = jobs::now_us();
    for _ in 0..10 {
        std::hint::black_box(p.g.save(place, p.at, 360.0));
    }
    let save = (jobs::now_us() - t) / 10_000.0;
    let mut by: Vec<usize> = (0..parts.len()).collect();
    by.sort_by(|&a, &b| parts[b].total_cmp(&parts[a]));
    let top: Vec<String> = by.iter().take(3).map(|&i| format!("{} {:.2}", PARTS[i], parts[i] / 300.0)).collect();
    println!("{name:<38}{things:>7}{awake:>7} |{mean:>7.2}{:>7.2}{:>7.2} |{a:>8.2}{b:>8.2}{c:>8.2} |{save:>6.2}  {}", times[times.len() * 99 / 100], times[times.len() - 1], top.join(", "));
}
