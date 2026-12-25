//! The graphics card has to come to the same results as the processor. On computers without a card
//! there is nothing to compare, and these pass.

use super::paint::Easel;
use squashbox_core::app::play::Play;
use squashbox_core::game::{catalog::find, liquid, maps, Game, DT};
use squashbox_core::gfx::canvas::{rect, Canvas};
use squashbox_core::gfx::view::Paper;
use squashbox_core::math::*;
use squashbox_core::phys::fluid::mill::{self, Answer, Job, Mill};
use squashbox_core::phys::fluid::{Bead, Fluid};
use squashbox_core::phys::{BodyDef, Poly, World};

const W: usize = 960;
const H: usize = 540;

/// Every place, with folk, things, all liquids, fire and smoke in it.
#[test]
fn both_paint_the_same() {
    let Some(mut card) = Easel::new(None) else { return println!("no graphics card here") };
    println!("{}", card.card.name);
    let mut bad = Vec::new();
    let keep = std::env::var("SQUASHBOX_COMPARE").ok();
    for m in 0..maps::places().len() {
        let mut g = Game::new(maps::map(m));
        g.furnish();
        let at = g.map.start;
        for (i, key) in ["pumpkin", "crate", "melon", "keg", "hay", "smallcrate"].iter().enumerate() {
            let ids = g.spawn(find(key).unwrap(), at + v2(i as f32 * 44.0 - 130.0, -70.0), i % 2 == 0);
            if *key == "hay" {
                g.ignite(ids[0]);
            }
        }
        for k in 0..liquid::liquids().len() {
            g.pour(k as u16, at + v2(k as f32 * 36.0 - 220.0, -150.0), V2::ZERO, 14.0, 40, 0);
        }
        for _ in 0..50 {
            g.step();
        }
        let mut p = Play::with(g, m);
        let mut ui = Canvas::default();
        ui.reset(W as i32 / 2, H as i32 / 2);
        ui.rect(rect(10, 10, 120, 40), 0x80402060);
        ui.text(20, 20, "Half and half", 0xffffffff);
        for tall in [180.0, 270.0, 500.0] {
            p.at = at + v2(0.0, -80.0);
            (p.level, p.tall) = (0.0, tall);
            let mut a = vec![0u32; W * H];
            p.paint(&mut a, W, H, &ui, 2, false);
            p.paint_on(Paper::Brush(&mut card), W, H, &ui, 2, false);
            let b = card.read();
            assert!(card.card.ok(), "the card gave up");
            let off = |x: u32, y: u32| [0, 8, 16].iter().map(|s| (x >> s & 255).abs_diff(y >> s & 255)).max().unwrap();
            let wrong = a.iter().zip(&b).filter(|(x, y)| off(**x, **y) > 12).count();
            let share = wrong as f32 / a.len() as f32;
            if let Some(d) = keep.as_ref().filter(|_| share > 0.002) {
                let diff: Vec<u32> = a.iter().zip(&b).map(|(x, y)| if off(*x, *y) > 12 { 0xff0000 } else { x >> 2 & 0x3f3f3f }).collect();
                for (n, px) in [("cpu", &a), ("gpu", &b), ("diff", &diff)] {
                    std::fs::write(format!("{d}/{m}-{tall}-{n}.png"), squashbox_core::gfx::png::encode(W, H, px)).unwrap();
                }
            }
            println!("{:<12} {tall}: {:.3}% of the pixels differ", maps::places()[m].key, share * 100.0);
            if share > 0.004 {
                bad.push(format!("{} at {tall}: {:.2}%", maps::places()[m].key, share * 100.0));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// There is only one place for a mill, so these take turns.
static TURN: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Asks the card every time, and keeps count.
struct Always(super::flow::Pump, std::sync::Arc<std::sync::atomic::AtomicUsize>);

impl Mill for Always {
    fn turn(&mut self, job: &Job, out: &mut Answer) -> bool {
        self.1.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let ok = self.0.turn(job, out);
        // The game would go on without it, and nobody would notice.
        assert!(ok, "no answer for {} beads", job.run.len());
        ok
    }

    fn greedy(&self) -> bool {
        true
    }
}

/// A single tick, bead by bead: the same start has to lead to the same end.
#[test]
fn both_push_the_same() {
    let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    let instance = super::instance();
    let Some((card, _)) = super::Card::find(&instance, None) else { return println!("no graphics card here") };
    let pump = super::flow::Pump::new(card.clone());
    // Too small a card is fine, but a mistake of ours isn't.
    assert!(card.ok(), "the card turned the shaders down");
    let Some(pump) = pump else { return println!("this card can't") };
    let asked = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let mut bad = Vec::new();
    // Everything at once, on a floor, with things floating in it and falling into it.
    let mut g = Game::new(maps::map(0));
    let at = g.map.start;
    for k in 0..liquid::liquids().len() {
        for i in 0..500 {
            g.pour(k as u16, at + v2(k as f32 * 60.0 - 380.0 + (i % 12) as f32 * 4.7, -60.0 - (i / 12) as f32 * 4.7), V2::ZERO, 0.0, 1, 0);
        }
    }
    for i in 0..10 {
        g.spawn(find(["crate", "pumpkin", "keg", "smallcrate"][i % 4]).unwrap(), at + v2(i as f32 * 60.0 - 300.0, -330.0), false);
    }
    let mut pump = Some(Always(pump, asked.clone()));
    for round in 0..12 {
        for _ in 0..15 {
            g.step();
        }
        // The same world twice, by way of a save.
        let data = g.save(0, V2::ZERO, 360.0);
        let twin = || Game::load(&data).unwrap().0;
        let (mut a, mut b) = (twin(), twin());
        let flows: Vec<_> = liquid::liquids().iter().map(|l| l.flow).collect();
        a.fluid.stir_all();
        b.fluid.stir_all();
        a.phys.step(DT);
        a.fluid.step(&mut a.phys, &flows, DT);
        mill::hire(pump.take().map(|p| Box::new(p) as Box<dyn Mill>));
        let before = asked.load(std::sync::atomic::Ordering::Relaxed);
        b.phys.step(DT);
        b.fluid.step(&mut b.phys, &flows, DT);
        assert!(asked.load(std::sync::atomic::Ordering::Relaxed) > before, "nobody asked the card");
        assert!(card.ok(), "the card gave up");
        mill::hire(None);
        pump = super::flow::Pump::new(card.clone()).map(|p| Always(p, asked.clone()));
        let n = a.fluid.beads.len();
        assert_eq!(n, b.fluid.beads.len());
        let mut far: Vec<f32> = a.fluid.beads.iter().zip(&b.fluid.beads).map(|(x, y)| (x.p - y.p).len()).collect();
        far.sort_by(f32::total_cmp);
        let kinds = a.fluid.beads.iter().zip(&b.fluid.beads).filter(|(x, y)| x.k != y.k).count();
        // What the liquid did to things shows in the step after. A bead at a corner may go either
        // way, so allow for what one or two of them can do.
        let bodies = a.phys.press.len().abs_diff(b.phys.press.len());
        a.phys.step(DT);
        b.phys.step(DT);
        let apart = a.phys.bodies.iter().zip(&b.phys.bodies).filter(|(x, _)| x.alive).map(|(x, y)| ((x.vel - y.vel).len() * x.mass).max((x.w - y.w).abs() * x.inertia.sqrt() * x.mass.sqrt())).fold(0.0, f32::max);
        println!("{round}: {n} beads, 99% within {:.4} px, furthest {:.3}, {kinds} of another kind, touches {} and {}, {} bodies pushed, pushes {apart:.3} apart", far[n * 99 / 100], far[n - 1], a.fluid.touches.len(), b.fluid.touches.len(), a.phys.press.len());
        if far[n * 99 / 100] > 0.02 || far[n * 999 / 1000] > 0.6 || kinds > n / 200 || bodies > 0 || apart > 2.0 || a.fluid.touches.len().abs_diff(b.fluid.touches.len()) > 10 + n / 200 {
            bad.push(round);
        }
    }
    assert!(bad.is_empty(), "not the same in rounds {bad:?}");
}

const GAP: f32 = 4.4;
const WEIGHT: f32 = 0.6;

/// Many ticks in a row: nothing leaks, nothing gets lost, and wood floats while iron doesn't.
#[test]
fn the_card_holds_water() {
    let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    let instance = super::instance();
    let Some((card, _)) = super::Card::find(&instance, None) else { return println!("no graphics card here") };
    let run = |on: bool| {
        let asked = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let pump = super::flow::Pump::new(card.clone());
        assert!(card.ok(), "the card turned the shaders down");
        if on {
            let Some(p) = pump else { return None };
            mill::hire(Some(Box::new(Always(p, asked.clone()))));
        }
        // A tub on the ground.
        let b = Aabb::new(0.0, 0.0, 1200.0, 800.0);
        let (mut w, mut f) = (World::new(b), Fluid::new(b));
        for r in [Poly::rect(200.0, 600.0, 800.0, 620.0), Poly::rect(200.0, 300.0, 210.0, 600.0), Poly::rect(790.0, 300.0, 800.0, 600.0)] {
            w.add_body(&BodyDef { polys: &[r], is_static: true, ..Default::default() });
        }
        let flows: Vec<_> = liquid::liquids().iter().map(|l| l.flow).collect();
        for i in 0..5000 {
            f.add(Bead::new(v2(230.0 + (i % 110) as f32 * 4.9, 590.0 - (i / 110) as f32 * 4.9), V2::ZERO, 0, 0x3366cc));
        }
        let things: Vec<u32> = [(350.0, 0.3), (600.0, 5.0)].iter().map(|&(x, d)| {
            // It weighs so many times as much as the water it takes the place of.
            let m = 900.0 * d * WEIGHT / (GAP * GAP * 0.87);
            w.add_body(&BodyDef { pos: v2(x, 300.0), mass: m, inertia: m * 150.0, polys: &[Poly::rect(-15.0, -15.0, 15.0, 15.0)], ..Default::default() })
        }).collect();
        let mut calm = 0;
        for _ in 0..900 {
            w.step(DT);
            f.step(&mut w, &flows, DT);
            calm += (f.awake < 1500) as usize;
        }
        mill::hire(None);
        assert!(card.ok(), "the card gave up");
        let out = f.beads.iter().filter(|b| b.p.y > 612.0 || b.p.x < 205.0 || b.p.x > 795.0).count();
        let mut ys: Vec<f32> = f.beads.iter().map(|b| b.p.y).collect();
        ys.sort_by(f32::total_cmp);
        let top = ys[ys.len() / 50];
        let y = |k: usize| w.bodies[things[k] as usize].pos.y;
        println!("card {on}: asked {} times, {} beads, {out} outside, calm for {calm} ticks, surface at {top:.1}, wood at {:.1}, iron at {:.1}", asked.load(std::sync::atomic::Ordering::Relaxed), f.beads.len(), y(0), y(1));
        assert_eq!((f.beads.len(), out), (5000, 0));
        assert!(!on || asked.load(std::sync::atomic::Ordering::Relaxed) + calm == 900, "left out without a reason");
        Some((top, y(0), y(1)))
    };
    let (Some(a), Some(b)) = (run(false), run(true)) else { return println!("this card can't") };
    assert!((a.0 - b.0).abs() < 4.0 && (a.1 - b.1).abs() < 8.0 && (a.2 - b.2).abs() < 4.0, "{a:?} against {b:?}");
}

/// The way it is in the game: one card moves the liquid and paints it, turn by turn.
#[test]
fn one_card_does_both() {
    let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    let Some(mut easel) = Easel::new(None) else { return println!("no graphics card here") };
    let asked = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let Some(pump) = super::flow::Pump::new(easel.card.clone()) else { return println!("this card can't") };
    mill::hire(Some(Box::new(Always(pump, asked.clone()))));
    let mut p = Play::with(Game::new(maps::map(0)), 0);
    let at = p.g.map.start;
    p.at = at + v2(0.0, -80.0);
    (p.level, p.tall) = (0.0, 270.0);
    let mut ui = Canvas::default();
    ui.reset(W as i32 / 2, H as i32 / 2);
    for i in 0..240 {
        for k in 0..8 {
            p.g.pour(0, at + v2(k as f32 * 40.0 - 140.0, -200.0), v2(0.0, 400.0), 14.0, 5, 0);
        }
        p.g.step();
        p.paint_on(Paper::Brush(&mut easel), W, H, &ui, 2, false);
        assert!(easel.card.ok(), "the card gave up after {i} pictures");
    }
    mill::hire(None);
    let seen = easel.read();
    let mut plain = vec![0u32; W * H];
    p.paint(&mut plain, W, H, &ui, 2, false);
    let off = |x: u32, y: u32| [0, 8, 16].iter().map(|s| (x >> s & 255).abs_diff(y >> s & 255)).max().unwrap();
    let wrong = plain.iter().zip(&seen).filter(|(x, y)| off(**x, **y) > 12).count();
    let asked = asked.load(std::sync::atomic::Ordering::Relaxed);
    println!("{} beads, the card moved them {asked} times, {wrong} pixels differ", p.g.fluid.beads.len());
    assert!(asked > 100, "nobody asked the card");
    assert!(wrong < W * H / 250, "{wrong} pixels differ");
}