//! Switched-off collision and weight, liquids and what they are good for, and the newer half of the
//! file format.

use super::super::liquid::{find_liquid, liquids, Sets, K_NITRO};
use super::*;

fn beads(g: &Game, key: &str) -> usize {
    let k = find_liquid(key).unwrap();
    g.fluid.beads.iter().filter(|b| b.k == k).count()
}

/// A tub with stone walls, filled with something.
fn tub(g: &mut Game, key: &str, x: f32, wide: f32, n: usize) {
    for s in [-1.0, 1.0] {
        let id = put(g, "slab", x + s * (wide * 0.5 + 8.0), 40.0);
        let h = g.objs[id as usize].spr.h as f32;
        g.phys.place(id, v2(x + s * (wide * 0.5 + h * 0.5), FLOOR - g.objs[id as usize].spr.w as f32 * 0.5), std::f32::consts::FRAC_PI_2);
        g.phys.set_pinned(id, true);
    }
    let k = find_liquid(key).unwrap();
    let mut left = n;
    while left > 0 {
        let m = left.min(40);
        g.pour(k, v2(x, FLOOR - 46.0), V2::ZERO, wide * 0.4, m, 0);
        run(g, 0.25);
        left -= m;
    }
}

#[test]
fn without_collision_things_pass_through_each_other() {
    let mut g = arena();
    let crate_ = put(&mut g, "crate", 600.0, 0.0);
    let ball = put(&mut g, "bowling", 600.0, 150.0);
    g.set_ghost(ball, true);
    run(&mut g, 2.0);
    // Through the crate, but not through the floor.
    assert!((pos(&g, ball).x - 600.0).abs() < 2.0 && FLOOR - pos(&g, ball).y < 12.0, "it stopped at {:?}", pos(&g, ball));
    assert!(g.phys.contacts.iter().all(|c| ![(ball, crate_), (crate_, ball)].contains(&(c.ba, c.bb))));
    // Bullets, blasts and blades miss it.
    let gun = put(&mut g, "rifle", 300.0, 0.0);
    g.phys.place(gun, v2(300.0, pos(&g, ball).y), 0.0);
    g.phys.set_pinned(gun, true);
    let who = put(&mut g, "dummy", 900.0, 1.0);
    g.set_ghost(who, true);
    let whole: Vec<u32> = g.folks[0].part.iter().map(|&i| g.objs[i as usize].count).collect();
    g.activate(gun, true);
    g.activate(gun, false);
    let at = pos(&g, who);
    run(&mut g, 0.3);
    g.explode(at + v2(20.0, 0.0), &Bomb { kind: Blast::Fire, fuse: 0.0, radius: 160.0, power: 400.0, touchy: 1e9 });
    run(&mut g, 1.0);
    let now: Vec<u32> = g.folks[0].part.iter().map(|&i| g.objs[i as usize].count).collect();
    assert_eq!(whole, now, "a blast hurt somebody who isn't quite there");
    // And back again: it gets pushed out gently.
    g.set_ghost(ball, false);
    run(&mut g, 2.0);
    assert!((pos(&g, ball).x - pos(&g, crate_).x).abs() > 20.0 || (pos(&g, ball).y - pos(&g, crate_).y).abs() > 20.0, "still inside of each other");
    assert!(g.phys.bodies[ball as usize].vel.len() < 200.0);
}

#[test]
fn without_weight_things_hover_where_they_are() {
    let mut g = arena();
    let anvil = put(&mut g, "anvil", 500.0, 200.0);
    let who = put(&mut g, "pumpkin", 800.0, 150.0);
    let y = [anvil, who].map(|i| pos(&g, i).y);
    let kg = g.phys.bodies[anvil as usize].mass;
    g.set_weightless(anvil, true);
    g.set_weightless(who, true);
    run(&mut g, 4.0);
    assert!((pos(&g, anvil).y - y[0]).abs() < 1.0, "the anvil sank");
    assert!((pos(&g, who).y - y[1]).abs() < 45.0, "somebody drifted off by {}", pos(&g, who).y - y[1]);
    // It still has its mass, and stops by itself when pushed.
    assert_eq!(g.phys.bodies[anvil as usize].mass, kg);
    let p = pos(&g, anvil);
    g.phys.impulse(anvil, v2(kg * 100.0, 0.0), p);
    run(&mut g, 12.0);
    assert!(pos(&g, anvil).x > 600.0 && g.phys.bodies[anvil as usize].vel.len() < 8.0);
    g.set_weightless(anvil, false);
    g.set_weightless(who, false);
    run(&mut g, 3.0);
    assert!(FLOOR - pos(&g, anvil).y < 30.0, "it forgot how to fall");
    let b = &g.phys.bodies[anvil as usize];
    assert!((b.lin_damp - 0.02).abs() < 1e-3 && (b.ang_damp - 0.08).abs() < 1e-3);
    // Pieces of a weightless thing are weightless, too.
    let log = put(&mut g, "log", 1300.0, 200.0);
    g.set_weightless(log, true);
    let (w, h) = (g.objs[log as usize].spr.w as f32, g.objs[log as usize].spr.h as f32);
    g.cut_line(log, v2(w * 0.4, -2.0), v2(w * 0.4, h + 2.0), 1.5);
    run(&mut g, 2.0);
    let bits: Vec<Id> = g.ids().filter(|&i| g.objs[i as usize].count > 60 && (pos(&g, i).x - 1300.0).abs() < 80.0).collect();
    assert!(bits.len() == 2 && bits.iter().all(|&i| FLOOR - pos(&g, i).y > 150.0), "{} pieces", bits.len());
}

#[test]
fn liquids_plants_and_switches_survive_a_save() {
    let m = maps::map(1).bare();
    let (sx, floor) = (m.start.x, m.horizon);
    let mut g = Game::new(m);
    let c = g.spawn(find("crate").unwrap(), v2(sx - 300.0, floor - 100.0), false)[0];
    g.set_ghost(c, true);
    g.set_weightless(c, true);
    for (i, k) in ["water", "lava", "slime"].iter().enumerate() {
        g.pour(find_liquid(k).unwrap(), v2(sx - 150.0 + i as f32 * 120.0, floor - 30.0), V2::ZERO, 12.0, 40, 0);
    }
    g.plant(8, v2(sx + 300.0, floor), NONE, 77);
    g.plant(plant::SNAPPER, v2(sx + 420.0, floor), NONE, 5);
    g.plant(11, v2(sx + 520.0, floor), NONE, 6);
    g.plants[1].turn();
    for _ in 0..26 {
        for p in &mut g.plants {
            p.g = (p.g + 0.05).min(1.0);
        }
        run(&mut g, 0.5);
    }
    g.objs[c as usize].tacky = 0.5;
    let data = g.save(1, V2::ZERO, 300.0);
    let (mut h, ..) = Game::load(&data).expect("unreadable");
    assert_eq!((h.lost, h.ids().count(), h.links.len()), (0, g.ids().count(), g.links.len()));
    let c = h.ids().find(|&i| h.objs[i as usize].key() == "crate").unwrap();
    assert!(h.phys.bodies[c as usize].ghost && h.objs[c as usize].weightless && h.objs[c as usize].tacky > 0.0);
    assert_eq!(h.fluid.beads.len(), g.fluid.beads.len());
    let heat = |g: &Game| g.fluid.beads.iter().filter(|b| b.k == find_liquid("lava").unwrap()).map(|b| b.heat).sum::<f32>();
    assert!((heat(&h) - heat(&g)).abs() < 1.0 && heat(&g) > 5000.0);
    assert_eq!(h.plants.len(), 3);
    // They go on living: nothing falls off, and the bush keeps its fruit.
    let up = |g: &Game| g.plants.iter().map(|p| p.slots.iter().filter(|s| !s.off && (s.who.is_some() || s.fruit.is_some())).count()).collect::<Vec<_>>();
    let before = up(&h);
    assert_eq!(before, up(&g));
    run(&mut h, 3.0);
    assert_eq!(up(&h), before, "limbs fell off after loading");
    let oak = h.get(h.plants[0].slots[0].who.unwrap()).unwrap();
    assert!(h.phys.bodies[oak as usize].rooted && h.phys.bodies[oak as usize].ang.abs() < 0.05);

    // A file from before there were blocks: everything but the extras.
    let ids: Vec<Id> = g.ids().collect();
    let old = g.save_v1(1, &ids);
    let (mut h, ..) = Game::load(&old).expect("old files no longer open");
    assert_eq!((h.ids().count(), h.fluid.beads.len(), h.plants.len()), (g.ids().count(), 0, 0));
    run(&mut h, 1.0);

    // Damage is survived.
    let mut rng = Rng::new(9);
    for _ in 0..60 {
        let mut bad = data.clone();
        for _ in 0..1 + rng.below(5) {
            // Mostly in the blocks at the end.
            let tail = if rng.chance(0.7) { 6000.min(bad.len()) } else { bad.len() };
            let k = bad.len() - 1 - rng.below(tail);
            bad[k] = rng.u32() as u8;
        }
        bad.truncate(bad.len() - rng.below(300));
        if let Some((mut h, ..)) = Game::load(&bad) {
            for _ in 0..3 {
                h.step();
            }
        }
    }
}

/// What it says about each liquid in the stall.
#[test]
fn liquids_do_what_they_promise() {
    let jobs: Vec<(&str, fn() -> Result<(), String>)> = vec![
        ("water", || {
            // Wets things, puts out fires, carries wood.
            let mut g = arena();
            tub(&mut g, "water", 600.0, 110.0, 360);
            let c = put(&mut g, "smallcrate", 600.0, 60.0);
            g.ignite(c);
            run(&mut g, 4.0);
            let o = &g.objs[c as usize];
            let up = FLOOR - pos(&g, c).y;
            (o.fire == 0.0 && o.wet > 0.3 && up > 22.0).then_some(()).ok_or(format!("fire {} wet {} up {up}", o.fire, o.wet))
        }),
        ("milk", || {
            // Soothes sore folk.
            let sore = |key: &str| {
                let mut g = arena();
                let who = put(&mut g, "pumpkin", 600.0, 1.0);
                run(&mut g, 0.5);
                g.folks[0].pain = 1.0;
                let p = pos(&g, who);
                for _ in 0..8 {
                    g.pour(find_liquid(key).unwrap(), p - v2(0.0, 50.0), V2::ZERO, 12.0, 20, 0);
                    run(&mut g, 0.3);
                }
                g.folks[0].pain
            };
            let (with, without) = (sore("milk"), sore("water"));
            (with < without - 0.1).then_some(()).ok_or(format!("pain {with}, with water {without}"))
        }),
        ("juice", || {
            // They soak it up when they are low.
            let mut g = arena();
            let who = put(&mut g, "pumpkin", 600.0, 1.0);
            run(&mut g, 0.5);
            g.folks[0].sap = 0.4;
            let p = pos(&g, who);
            for _ in 0..8 {
                g.pour(2, p - v2(0.0, 50.0), V2::ZERO, 12.0, 20, 0);
                run(&mut g, 0.3);
            }
            let s = g.folks[0].sap;
            (s > 0.55).then_some(()).ok_or(format!("juice went from 0.4 to {s}"))
        }),
        ("slime", || {
            // Slows down whatever falls in.
            let fall = |key: &str| {
                let mut g = arena();
                tub(&mut g, key, 600.0, 110.0, 420);
                let b = put(&mut g, "bowling", 600.0, 110.0);
                let mut t = 0;
                while FLOOR - pos(&g, b).y > 13.0 && t < 600 {
                    run(&mut g, 1.0 / 59.9);
                    t += 1;
                }
                t
            };
            let (slime, water) = (fall("slime"), fall("water"));
            (slime > water + 8).then_some(()).ok_or(format!("{slime} ticks to the bottom, {water} in water"))
        }),
        ("glue", || {
            // Things that got some on them stick to whatever they touch.
            let mut g = arena();
            let a = put(&mut g, "crate", 600.0, 0.0);
            g.pour(4, v2(600.0, pos(&g, a).y - 30.0), V2::ZERO, 10.0, 40, 0);
            run(&mut g, 0.6);
            let b = put(&mut g, "smallcrate", 600.0, 60.0);
            run(&mut g, 1.5);
            let stuck = g.links.iter().any(|l| l.tie == Tie::Bond && [l.a, l.b].contains(&a) && [l.a, l.b].contains(&b));
            let what: Vec<String> = g.links.iter().map(|l| format!("{:?} {} {}", l.tie, l.a, l.b)).collect();
            (stuck && g.links.len() < 12).then_some(()).ok_or(format!("{what:?}, crate {a} at {:?}, small {b} at {:?}, tacky {}, {} beads", pos(&g, a), pos(&g, b), g.objs[a as usize].tacky, beads(&g, "glue")))
        }),
        ("toxic", || {
            // Folk wilt in it.
            let mut g = arena();
            put(&mut g, "pumpkin", 600.0, 1.0);
            tub(&mut g, "toxic", 600.0, 90.0, 240);
            run(&mut g, 8.0);
            let k = &g.folks[0];
            (k.wick < 0.8 || k.hp.iter().any(|&h| h < 0.8)).then_some(()).ok_or(format!("still fine: glow {}", k.wick))
        }),
        ("lava", || {
            // Burns whatever is near, and turns to rock as it cools.
            let mut g = arena();
            let c = put(&mut g, "crate", 600.0, 0.0);
            let c = g.handle(c);
            g.pour(6, v2(600.0, FLOOR - 70.0), V2::ZERO, 12.0, 60, 0);
            run(&mut g, 3.0);
            let burnt = g.get(c).is_none_or(|c| g.objs[c as usize].fire > 0.2 || g.objs[c as usize].count < 600);
            g.pour(0, v2(600.0, FLOOR - 90.0), V2::ZERO, 60.0, 300, 0);
            run(&mut g, 6.0);
            let rock = g.ids().any(|i| g.objs[i as usize].key() == "basalt");
            (burnt && rock).then_some(()).ok_or(format!("burnt {burnt}, rock {rock}"))
        }),
        ("cement", || {
            // Runny at first, hard after ten seconds, holds on to what it touches.
            let mut g = arena();
            tub(&mut g, "cement", 600.0, 90.0, 200);
            let p = put(&mut g, "post", 600.0, 16.0);
            run(&mut g, 6.0);
            let runny = beads(&g, "cement") > 150;
            run(&mut g, 8.0);
            let hard = beads(&g, "cement") == 0 && g.ids().any(|i| g.objs[i as usize].key() == "cement");
            let held = g.links.iter().any(|l| l.tie == Tie::Bond && [l.a, l.b].contains(&p));
            (runny && hard && held).then_some(()).ok_or(format!("runny {runny}, hard {hard}, holds {held}"))
        }),
        ("nitro", || {
            // Goes off when it lands too hard, gets hot or gets shot. Not when poured with care.
            let bang = |how: u8| {
                let mut g = arena();
                let up = if how == 1 { 420.0 } else { 6.0 };
                g.pour(K_NITRO, v2(600.0, FLOOR - up), V2::ZERO, 8.0, 40, 0);
                run(&mut g, 2.2);
                let left = beads(&g, "nitro");
                match how {
                    2 => (0..40).for_each(|_| {
                        g.kindle(v2(600.0, FLOOR - 6.0));
                        g.step();
                    }),
                    3 => {
                        let gun = put(&mut g, "pistol", 600.0, 60.0);
                        g.phys.place(gun, v2(600.0, FLOOR - 60.0), std::f32::consts::FRAC_PI_2);
                        g.phys.set_pinned(gun, true);
                        g.activate(gun, true);
                        run(&mut g, 0.5);
                    }
                    _ => {}
                }
                run(&mut g, 0.5);
                (left, beads(&g, "nitro"))
            };
            let all = [0, 1, 2, 3].map(bang);
            (all[0].1 >= 12 && all[1].0 == 0 && all[2].1 == 0 && all[3].1 == 0).then_some(()).ok_or(format!("{all:?}"))
        }),
        ("oil", || {
            // Swims on water, and burns there.
            let mut g = arena();
            tub(&mut g, "water", 600.0, 100.0, 260);
            g.pour(9, v2(600.0, FLOOR - 80.0), V2::ZERO, 20.0, 50, 0);
            run(&mut g, 5.0);
            let mid = |k: u16| {
                let v: Vec<f32> = g.fluid.beads.iter().filter(|b| b.k == k).map(|b| b.p.y).collect();
                v.iter().sum::<f32>() / v.len().max(1) as f32
            };
            let (oil, water) = (mid(9), mid(0));
            let was = beads(&g, "oil");
            for _ in 0..30 {
                g.kindle(v2(600.0, oil - 3.0));
                g.step();
            }
            run(&mut g, 4.0);
            let left = beads(&g, "oil");
            (oil < water - 4.0 && left * 2 < was).then_some(()).ok_or(format!("oil at {oil}, water at {water}, {was} beads burnt down to {left}"))
        }),
        ("acid", || {
            // Eats its way through nearly everything.
            let mut g = arena();
            let c = put(&mut g, "crate", 600.0, 0.0);
            let n = g.objs[c as usize].count;
            let c = g.handle(c);
            for _ in 0..5 {
                g.pour(10, v2(600.0, FLOOR - 70.0), V2::ZERO, 15.0, 40, 0);
                run(&mut g, 1.0);
            }
            let left = g.get(c).map_or(0, |c| g.objs[c as usize].count);
            (left * 10 < n * 9).then_some(()).ok_or(format!("{n} pixels, {left} left"))
        }),
        ("honey", || {
            // In no hurry at all.
            let reach = |key: &str| {
                let mut g = arena();
                g.pour(find_liquid(key).unwrap(), v2(600.0, FLOOR - 30.0), V2::ZERO, 14.0, 80, 0);
                run(&mut g, 0.8);
                g.fluid.beads.iter().map(|b| (b.p.x - 600.0).abs()).fold(0.0, f32::max)
            };
            let (honey, water) = (reach("honey"), reach("water"));
            (honey * 1.6 < water).then_some(()).ok_or(format!("honey ran {honey}, water {water}"))
        }),
        ("mercury", || {
            // Even an anvil has a hard time sinking in it.
            let mut g = arena();
            tub(&mut g, "mercury", 600.0, 110.0, 420);
            let a = put(&mut g, "anvil", 600.0, 70.0);
            run(&mut g, 4.0);
            let low = g.phys.body_aabb(a).hi.y;
            (FLOOR - low > 6.0).then_some(()).ok_or(format!("{} above the floor", FLOOR - low))
        }),
        ("chill", || {
            // Steams away in seconds and freezes everything it runs over.
            let mut g = arena();
            put(&mut g, "melon", 600.0, 1.0);
            for _ in 0..6 {
                g.pour(13, v2(600.0, FLOOR - 120.0), V2::ZERO, 10.0, 30, 0);
                run(&mut g, 0.4);
            }
            let cold = g.ids().map(|i| g.objs[i as usize].frost).fold(0.0, f32::max);
            run(&mut g, 14.0);
            let left = beads(&g, "chill");
            (cold > 0.5 && left < 20).then_some(()).ok_or(format!("frost {cold}, {left} beads left"))
        }),
    ];
    assert_eq!(jobs.len(), liquid::BASE.len());
    let bad = std::sync::Mutex::new(Vec::new());
    crate::jobs::par_for(jobs.len(), &|i| {
        if let Err(e) = jobs[i].1() {
            bad.lock().unwrap().push(format!("{}: {e}", jobs[i].0));
        }
    });
    let bad = bad.into_inner().unwrap();
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn what_liquids_turn_into_exists() {
    for l in liquids() {
        assert!(l.sets == Sets::Never || find(l.into).is_some(), "{} sets into {:?}", l.key, l.into);
    }
}

/// There is no such thing as too much water, neither poured nor loaded.
#[test]
fn no_end_of_water() {
    let mut g = Game::new(maps::map(maps::find("patch").unwrap()));
    let (at, up) = (g.map.start.x, g.map.horizon - 20.0);
    let made: usize = (0..20_000).map(|i| g.pour(0, v2(at - 500.0 + (i % 200) as f32 * 4.8, up - (i / 200) as f32 * 4.8), V2::ZERO, 0.0, 1, 0)).sum();
    assert_eq!((made, g.fluid.beads.len()), (20_000, 20_000));
    let (h, ..) = Game::load(&g.save(0, V2::ZERO, 360.0)).unwrap();
    assert_eq!(h.fluid.beads.len(), 20_000);
}
