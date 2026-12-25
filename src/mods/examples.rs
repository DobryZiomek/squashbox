//! The mods that come with the game have to do what they promise, as they are what people learn from.

use super::*;
use crate::game::catalog::{find, items, Act};
use crate::game::*;
use crate::gfx::terrain::{Block, Skin};
use crate::math::{v2, V2};

const FLOOR: f32 = 1000.0;

/// One of the examples, or all of them, really in the game. Nobody else has mods while this runs.
fn examples(which: &str) -> std::sync::RwLockWriteGuard<'static, ()> {
    let g = lab::alone();
    let mut all = find_all(None, None, &[]);
    assert_eq!(all.len(), EXAMPLES.len());
    all.retain(|m| which.is_empty() || m.id == which);
    assert!(!all.is_empty());
    install(&mut all);
    for m in &all {
        assert!(m.problems.is_empty(), "{}: {:#?}", m.id, m.problems);
    }
    g
}

fn hall() -> Game {
    let mut m = maps::map(1).bare();
    m.bounds = v2(2048.0, 1200.0);
    m.blocks = vec![Block::rect(0.0, FLOOR, 2048.0, 1200.0, Skin::Concrete), Block::rect(0.0, 0.0, 32.0, FLOOR, Skin::Tiles), Block::rect(2016.0, 0.0, 2048.0, FLOOR, Skin::Tiles)];
    Game::new(m)
}

/// Put something `up` pixels above the floor.
fn put(g: &mut Game, key: &str, x: f32, up: f32) -> Id {
    let i = find(key).unwrap_or_else(|| panic!("no item called {key}"));
    let h = crate::game::catalog::picture(i).h as f32;
    g.spawn(i, v2(x, FLOOR - up - h * 0.5), false)[0]
}

fn run(g: &mut Game, s: f32) {
    for _ in 0..(s * 60.0) as usize {
        g.step();
    }
}

fn all(g: &Game, key: &str) -> Vec<Id> {
    g.ids().filter(|&i| g.objs[i as usize].key() == key).collect()
}

/// Wait until something of this kind is there, and say how long it took.
fn until(g: &mut Game, key: &str, s: f32) -> f32 {
    for i in 0..(s * 60.0) as usize {
        if !all(g, key).is_empty() {
            return i as f32 / 60.0;
        }
        g.step();
    }
    panic!("no {key} after {s} s");
}

fn drops(g: &Game, key: &str) -> usize {
    let k = crate::game::liquid::find_liquid(key).unwrap_or_else(|| panic!("no liquid called {key}"));
    g.fluid.beads.iter().filter(|b| b.k == k).count()
}

/// Pour water over whatever stands there.
fn shower(g: &mut Game, x: f32) {
    for i in 0..45 {
        g.pour(0, v2(x + (i % 5) as f32 * 6.0 - 12.0, FLOOR - 90.0), v2(0.0, 120.0), 4.0, 2, 1);
        g.step();
    }
}

fn said(g: &Game, what: &str) -> bool {
    g.words.iter().any(|w| w.text.contains(what))
}

#[test]
fn breakfast_is_ready() {
    let _alone = examples("Kitchen Chaos");
    let k = |s: &str| format!("Kitchen Chaos/{s}");
    let mut g = hall();
    // Bread on a stove turns into toast, and after that it is too late.
    let stove = put(&mut g, &k("stove"), 500.0, 0.0);
    put(&mut g, &k("bread"), 500.0, 46.0);
    run(&mut g, 2.0);
    assert_eq!(all(&g, &k("bread")).len(), 1, "nobody switched it on yet");
    g.activate(stove, true);
    let a = until(&mut g, &k("toast"), 30.0);
    let b = until(&mut g, &k("burnt_toast"), 40.0);
    println!("toast after {a:.1} s, burnt {b:.1} s later");
    assert!((1.0..15.0).contains(&a) && (2.0..25.0).contains(&b));

    // The toaster throws two.
    let mut g = hall();
    let t = put(&mut g, &k("toaster"), 500.0, 0.0);
    run(&mut g, 0.5);
    g.activate(t, true);
    run(&mut g, 0.8);
    assert_eq!(all(&g, &k("toast")).len(), 0);
    run(&mut g, 0.6);
    let up = all(&g, &k("toast"));
    assert!(up.len() == 2 && up.iter().all(|&i| g.phys.bodies[i as usize].pos.y < FLOOR - 60.0));

    // Eggs break into batter, and batter turns into something to eat.
    let mut g = hall();
    for i in 0..5 {
        put(&mut g, &k("egg"), 400.0 + i as f32 * 22.0, 260.0);
    }
    run(&mut g, 1.6);
    assert!(all(&g, &k("egg")).len() <= 1 && drops(&g, &k("batter")) > 30, "{} eggs, {} drops", all(&g, &k("egg")).len(), drops(&g, &k("batter")));
    run(&mut g, 11.0);
    assert!(drops(&g, &k("batter")) < 10, "{} drops are still liquid", drops(&g, &k("batter")));
}

#[test]
fn dinner_is_served() {
    let _alone = examples("Kitchen Chaos");
    let k = |s: &str| format!("Kitchen Chaos/{s}");
    // The cooker on the stove warns everybody, and then there is soup everywhere.
    let mut g = hall();
    let stove = put(&mut g, &k("stove"), 500.0, 0.0);
    put(&mut g, &k("cooker"), 500.0, 46.0);
    run(&mut g, 1.0);
    g.activate(stove, true);
    let (mut t, mut warned) = (0.0, false);
    while !all(&g, &k("cooker")).is_empty() && t < 60.0 {
        g.step();
        t += DT;
        warned |= said(&g, "!!!");
    }
    run(&mut g, 0.2);
    println!("the cooker took {t:.1} s, {} drops", drops(&g, &k("pea_soup")));
    assert!(warned && (4.0..45.0).contains(&t) && drops(&g, &k("pea_soup")) > 40);

    // The cake grants a wish, and it can be thrown.
    let mut g = hall();
    let c = put(&mut g, &k("cake"), 500.0, 0.0);
    run(&mut g, 0.5);
    g.activate(c, true);
    run(&mut g, 0.2);
    assert!(said(&g, "wish"));
    run(&mut g, 1.5);
    assert!(said(&g, "birthday") && all(&g, &k("cake")).len() == 1);
    g.phys.wake(c);
    g.phys.bodies[c as usize].vel = v2(400.0, -400.0);
    run(&mut g, 3.5);
    assert!(all(&g, &k("cake")).is_empty() && drops(&g, &k("cream")) > 10);

    // The hat stays on a head, even when its owner falls over.
    let mut g = hall();
    let p = put(&mut g, "pumpkin", 500.0, 0.0);
    run(&mut g, 0.6);
    let head = g.phys.bodies[g.folks[0].part[0] as usize].pos;
    let hat = g.spawn(find(&k("chef_hat")).unwrap(), head - v2(0.0, 40.0), false)[0];
    run(&mut g, 1.0);
    g.phys.impulse(p, v2(900.0, 0.0), head);
    run(&mut g, 2.0);
    let (a, b) = (g.phys.bodies[hat as usize].pos, g.phys.bodies[g.folks[0].part[0] as usize].pos);
    assert!((a - b).len() < 34.0, "the hat is {:.0} px away", (a - b).len());

    // Pepper makes them jump, and ketchup is a kind of juice.
    let mut g = hall();
    let p = put(&mut g, "pumpkin", 500.0, 0.0);
    let mill = put(&mut g, &k("pepper_mill"), 440.0, 0.0);
    run(&mut g, 0.6);
    let y = g.phys.bodies[p as usize].pos.y;
    g.activate(mill, true);
    let mut top = y;
    for _ in 0..80 {
        g.step();
        top = top.min(g.phys.bodies[p as usize].pos.y);
    }
    assert!(top < y - 25.0, "only {:.0} px", y - top);
}

#[test]
fn the_lab_does_what_it_says() {
    let _alone = examples("Mad Lab");
    let k = |s: &str| format!("Mad Lab/{s}");
    // The bomb introduces itself, counts and goes off.
    let mut g = hall();
    let b = put(&mut g, &k("polite_bomb"), 500.0, 0.0);
    run(&mut g, 0.4);
    g.activate(b, true);
    let mut heard = Vec::new();
    let mut t = 0.0;
    while !all(&g, &k("polite_bomb")).is_empty() && t < 12.0 {
        for w in g.words.iter() {
            if heard.last() != Some(&w.text) {
                heard.push(w.text.clone());
            }
        }
        g.step();
        t += DT;
    }
    println!("{heard:?} after {t:.1} s");
    let n = heard.len();
    assert!(n >= 5 && heard[0].contains("bomb") && heard[n - 4..n - 1] == ["3", "2", "1"].map(String::from) && heard[n - 1].contains("excuse"));
    assert!((4.0..8.0).contains(&t));

    // Water calms it down, and then it starts again from the beginning.
    let mut g = hall();
    let b = put(&mut g, &k("polite_bomb"), 500.0, 0.0);
    run(&mut g, 0.4);
    g.activate(b, true);
    run(&mut g, 3.2);
    shower(&mut g, 500.0);
    run(&mut g, 8.0);
    assert_eq!(all(&g, &k("polite_bomb")).len(), 1, "it went off although it was wet");
    assert!(!g.objs[b as usize].on);

    // Two signals are swallowed, the third one gets through.
    let mut g = hall();
    let b = put(&mut g, "button", 400.0, 0.0);
    let c = put(&mut g, &k("counter"), 480.0, 0.0);
    let l = put(&mut g, "bulb", 560.0, 0.0);
    run(&mut g, 0.3);
    let mid = |g: &Game, i: Id| g.phys.bodies[i as usize].pos;
    for (x, y) in [(b, c), (c, l)] {
        let (p, q) = (mid(&g, x), mid(&g, y));
        assert!(g.tie(Tie::Wire, x, y, p, q, true));
    }
    let mut lit = Vec::new();
    for _ in 0..6 {
        g.activate(b, true);
        let mut on = false;
        for _ in 0..70 {
            g.step();
            on |= g.objs[l as usize].on || g.objs[l as usize].input;
        }
        lit.push(on);
    }
    assert_eq!(lit, [false, false, true, false, false, true]);

    // The brain knows many answers, and it wants to get out.
    let mut g = hall();
    let j = put(&mut g, &k("brain_jar"), 500.0, 0.0);
    run(&mut g, 0.3);
    let mut answers = std::collections::BTreeSet::new();
    for _ in 0..40 {
        g.activate(j, true);
        run(&mut g, 0.1);
        answers.extend(g.words.iter().map(|w| w.text.clone()));
        run(&mut g, 0.2);
    }
    assert!(answers.len() >= 6, "{answers:?}");
    g.phys.wake(j);
    g.phys.bodies[j as usize].vel = v2(0.0, -700.0);
    run(&mut g, 5.0);
    assert!(all(&g, &k("brain_jar")).is_empty() && all(&g, &k("brain")).len() == 1 && drops(&g, &k("brine")) > 8);

    // All six things the button can do happen sooner or later, and none of them breaks the button.
    let mut seen = std::collections::BTreeSet::new();
    for seed in 0..40u32 {
        let mut g = hall();
        g.rng = crate::math::Rng::new(seed as u64 + 1);
        let b = put(&mut g, &k("button"), 500.0, 0.0);
        run(&mut g, 0.2);
        g.activate(b, true);
        run(&mut g, 1.6);
        seen.extend(g.words.iter().map(|w| w.text.clone()));
        run(&mut g, 1.5);
        assert_eq!(all(&g, &k("button")).len(), 1);
    }
    assert_eq!(seen.len(), 6, "{seen:?}");
}

#[test]
fn the_labs_machines_work() {
    let _alone = examples("Mad Lab");
    let k = |s: &str| format!("Mad Lab/{s}");
    let chest = |g: &Game| g.phys.bodies[g.folks[0].part[1] as usize].pos;
    let hurt = |g: &Game| g.folks[0].hp.iter().fold(0.0, |a, h| a + 1.0 - h);

    // The pylon strikes whoever comes near, but only when it is on.
    let mut g = hall();
    let p = put(&mut g, &k("pylon"), 500.0, 0.0);
    put(&mut g, "pumpkin", 640.0, 0.0);
    run(&mut g, 3.0);
    let before = hurt(&g);
    g.activate(p, true);
    run(&mut g, 4.0);
    println!("pylon: {before:.2} -> {:.2}", hurt(&g));
    assert!(before < 0.05 && hurt(&g) > 0.2);

    // The robot follows, in both directions, and it can't swim.
    for from in [260.0, 940.0] {
        let mut g = hall();
        let r = put(&mut g, &k("robot"), from, 6.0);
        put(&mut g, "pumpkin", 600.0, 0.0);
        run(&mut g, 1.0);
        let at = |g: &Game| g.phys.bodies[r as usize].pos.x;
        assert!((at(&g) - from).abs() < 12.0, "it sets off without being asked");
        g.activate(r, true);
        run(&mut g, 7.0);
        println!("robot: {from} -> {:.0}, folk at {:.0}", at(&g), chest(&g).x);
        assert!((at(&g) - chest(&g).x).abs() < 90.0);
        let x = at(&g);
        shower(&mut g, x);
        run(&mut g, 2.5);
        assert!(all(&g, &k("robot")).is_empty(), "it can swim");
    }

    // The vat makes one of us at a time, and they are fine.
    let mut g = hall();
    let v = put(&mut g, &k("vat"), 500.0, 0.0);
    run(&mut g, 0.3);
    for n in 1..=2 {
        g.activate(v, true);
        run(&mut g, 0.5);
        g.activate(v, true);
        run(&mut g, 4.0);
        assert_eq!(g.folks.iter().filter(|f| f.part.iter().any(|&p| p != crate::phys::NONE)).count(), n);
    }
    assert!(g.folks.iter().all(|f| f.hp.iter().all(|&h| h > 0.6)), "{:?}", g.folks.iter().map(|f| f.hp).collect::<Vec<_>>());

    // The crystal stops a falling thing in the air, and lets go of it again.
    let mut g = hall();
    let s = put(&mut g, &k("stasis"), 500.0, 0.0);
    let c = put(&mut g, "crate", 560.0, 170.0);
    g.step();
    g.activate(s, true);
    run(&mut g, 1.0);
    let y = g.phys.bodies[c as usize].pos.y;
    run(&mut g, 1.5);
    assert!((g.phys.bodies[c as usize].pos.y - y).abs() < 0.5 && y < FLOOR - 120.0, "it fell to {:.0}", FLOOR - y);
    run(&mut g, 2.5);
    assert!(g.phys.bodies[c as usize].pos.y > FLOOR - 40.0, "it still hangs there");

    // The hole gets everything, and then it is gone.
    let mut g = hall();
    let h = put(&mut g, &k("hole"), 500.0, 0.0);
    let c = put(&mut g, "smallcrate", 700.0, 0.0);
    run(&mut g, 0.5);
    g.activate(h, true);
    run(&mut g, 3.0);
    assert!((g.phys.bodies[c as usize].pos.x - 500.0).abs() < 60.0);
    run(&mut g, 4.0);
    assert!(all(&g, &k("hole")).is_empty());

    // Everybody who steps on the plate leaves, and says goodbye.
    let mut g = hall();
    put(&mut g, &k("plate"), 500.0, 0.0);
    run(&mut g, 0.3);
    put(&mut g, "pumpkin", 500.0, 24.0);
    let (mut top, mut bye) = (FLOOR, false);
    for _ in 0..90 {
        g.step();
        top = top.min(chest(&g).y);
        bye |= said(&g, "Goodbye");
    }
    println!("plate: {:.0} px high", FLOOR - top);
    assert!(bye && top < FLOOR - 260.0);

    // One dart is enough.
    let mut g = hall();
    let a = put(&mut g, "pumpkin", 420.0, 0.0);
    put(&mut g, "pumpkin", 640.0, 0.0);
    run(&mut g, 0.6);
    let gun = g.spawn(find(&k("dart_gun")).unwrap(), g.phys.bodies[a as usize].pos + v2(24.0, 0.0), false)[0];
    g.phys.set_pinned(gun, true);
    g.phys.place(gun, v2(470.0, FLOOR - 44.0), 0.0);
    g.activate(gun, true);
    g.step();
    g.activate(gun, false);
    run(&mut g, 4.0);
    println!("dart: {} on the way, {:?}", all(&g, &k("dart")).len(), g.folks[1].nap);
    assert!(all(&g, &k("dart")).len() == 1 && g.folks[1].nap > 0.0);

    // Gold runs, cools down and is gold again.
    let mut g = hall();
    let m = crate::game::liquid::find_liquid(&k("melt")).unwrap();
    for _ in 0..30 {
        g.pour(m, v2(500.0, 940.0), v2(0.0, 60.0), 8.0, 4, 1);
        g.step();
    }
    let n = drops(&g, &k("melt"));
    run(&mut g, 30.0);
    println!("gold: {n} drops, {} after a while, {} things", drops(&g, &k("melt")), g.ids().count());
    assert!(n > 30 && drops(&g, &k("melt")) * 4 < n && g.ids().count() > 0);
}
#[test]
fn everything_in_the_sky_flies() {
    let _alone = examples("Sky Harbour");
    let k = |s: &str| format!("Sky Harbour/{s}");
    let at = |g: &Game, i: Id| g.phys.bodies[i as usize].pos;
    let chest = |g: &Game, f: usize| g.phys.bodies[g.folks[f].part[1] as usize].pos;

    // The airship carries four without sinking much, and takes them along.
    let mut g = hall();
    let i = find(&k("airship")).unwrap();
    let a = g.spawn(i, v2(500.0, 620.0), false)[0];
    g.step();
    let boat = at(&g, a);
    // The floor of the boat is 16 pixels above its lower end.
    let floor = g.phys.body_aabb(a).hi.y - 16.0;
    for x in [-42.0, -18.0, 26.0, 48.0] {
        let h = crate::game::catalog::picture(find("pumpkin").unwrap()).h as f32;
        g.spawn(find("pumpkin").unwrap(), v2(g.phys.body_aabb(a).lo.x + 96.0 + x, floor - h * 0.5 - 1.0), false);
    }
    run(&mut g, 4.0);
    let sunk = at(&g, a).y - boat.y;
    println!("airship: {sunk:.0} px lower after 4 s with four folk in it, turned by {:.2}", g.phys.bodies[a as usize].ang);
    assert!((-4.0..60.0).contains(&sunk) && g.phys.bodies[a as usize].ang.abs() < 0.12);
    g.activate(a, true);
    run(&mut g, 5.0);
    let far = at(&g, a).x - boat.x;
    let aboard = (0..4).filter(|&f| (chest(&g, f).x - at(&g, a).x).abs() < 80.0 && (chest(&g, f).y - at(&g, a).y).abs() < 110.0).count();
    println!("airship: {far:.0} px ahead after 5 s, {aboard} on board");
    assert!(far > 200.0 && aboard >= 3 && g.phys.bodies[a as usize].ang.abs() < 0.2);

    // One can stand on a cloud, and climb on clouds out of a can.
    let mut g = hall();
    put(&mut g, &k("cloud"), 500.0, 300.0);
    put(&mut g, "pumpkin", 500.0, 352.0);
    run(&mut g, 4.0);
    assert!((chest(&g, 0).y - (FLOOR - 346.0)).abs() < 60.0, "the cloud lets them fall: {:.0}", FLOOR - chest(&g, 0).y);
    let mut g = hall();
    let c = put(&mut g, &k("cloud_can"), 500.0, 0.0);
    run(&mut g, 0.2);
    g.activate(c, true);
    run(&mut g, 1.0);
    assert_eq!(all(&g, &k("puff")).len(), 1);
    run(&mut g, 14.0);
    assert_eq!(all(&g, &k("puff")).len(), 0);

    // The thundercloud finds somebody, stays above them, rains and strikes.
    let mut g = hall();
    let c = put(&mut g, &k("thundercloud"), 300.0, 300.0);
    put(&mut g, "pumpkin", 900.0, 0.0);
    let (mut struck, mut low) = (0, 0.0f32);
    for i in 0..1200 {
        g.step();
        struck += (g.folks[0].jolt > 0.6) as i32;
        if i > 600 {
            low = low.max(at(&g, c).y);
        }
    }
    println!("thundercloud: {:.0} px away, at least {:.0} px up, struck for {struck} ticks, {} drops", (at(&g, c).x - chest(&g, 0).x).abs(), FLOOR - low, drops(&g, "water"));
    assert!((at(&g, c).x - chest(&g, 0).x).abs() < 220.0 && FLOOR - low > 90.0 && struck > 0 && drops(&g, "water") > 20);

    // Pigeons stay in the air, and don't leave.
    let mut g = hall();
    for i in 0..6 {
        put(&mut g, &k("pigeon"), 500.0 + i as f32 * 160.0, 500.0);
    }
    run(&mut g, 25.0);
    let birds: Vec<Id> = all(&g, &k("pigeon")).into_iter().chain(all(&g, &k("pigeon_down"))).collect();
    println!("pigeons: {:?}", birds.iter().map(|&i| (at(&g, i).x as i32, (FLOOR - at(&g, i).y) as i32)).collect::<Vec<_>>());
    assert_eq!(birds.len(), 6);
    assert!(birds.iter().filter(|&&i| at(&g, i).y < FLOOR - 40.0 && at(&g, i).y > 0.0).count() >= 5);
    assert!(birds.iter().all(|&i| g.phys.bodies[i as usize].ang.abs() < 0.8), "they fly on their backs");

    // Balloons let the package down gently, and it holds presents.
    let mut g = hall();
    let c = put(&mut g, &k("care_package"), 500.0, 500.0);
    let mut fast = 0.0f32;
    let mut t = 0.0;
    while at(&g, c).y < FLOOR - 24.0 && t < 30.0 {
        g.step();
        t += DT;
        fast = fast.max(g.phys.bodies[c as usize].vel.y);
    }
    println!("package: down after {t:.1} s, at most {fast:.0} px/s");
    assert!((2.5..25.0).contains(&t) && fast < 260.0 && all(&g, &k("care_package")).len() == 1);
    let open = |g: &Game| all(g, &k("care_package")).is_empty() && all(g, "bandage").len() == 2 && all(g, "duck").len() == 1;
    g.activate(c, true);
    run(&mut g, 0.5);
    assert!(open(&g), "it can't be opened by hand");
    // Without its balloons it comes down faster, and opens by itself.
    let mut g = hall();
    put(&mut g, &k("care_package"), 500.0, 420.0);
    run(&mut g, 0.3);
    for b in all(&g, "balloon") {
        g.activate(b, true);
    }
    run(&mut g, 4.0);
    assert!(open(&g), "it survives the fall");

    // The beanie lifts its owner for a while.
    let mut g = hall();
    put(&mut g, "pumpkin", 500.0, 0.0);
    run(&mut g, 0.6);
    let head = at(&g, g.folks[0].part[0]);
    let b = g.spawn(find(&k("beanie")).unwrap(), head - v2(0.0, 34.0), false)[0];
    run(&mut g, 0.8);
    let y = chest(&g, 0).y;
    g.activate(b, true);
    let mut top = y;
    for _ in 0..540 {
        g.step();
        top = top.min(chest(&g, 0).y);
    }
    println!("beanie: {:.0} px high", y - top);
    assert!(y - top > 150.0 && chest(&g, 0).y > FLOOR - 80.0, "{:.0} px high, {:.0} at the end", y - top, FLOOR - chest(&g, 0).y);

    // The anchor holds, and comes out again.
    let mut g = hall();
    let a = put(&mut g, &k("anchor"), 500.0, 90.0);
    run(&mut g, 2.0);
    assert!(g.phys.bodies[a as usize].pinned);
    let y = at(&g, a).y;
    g.activate(a, true);
    run(&mut g, 0.3);
    assert!(at(&g, a).y < y - 20.0);
    run(&mut g, 3.0);
    assert!(g.phys.bodies[a as usize].pinned);

    // What the cannon delivers is alive and flies on.
    let mut g = hall();
    let c = put(&mut g, &k("pigeon_post"), 300.0, 200.0);
    g.phys.set_pinned(c, true);
    run(&mut g, 0.2);
    g.activate(c, true);
    g.step();
    g.activate(c, false);
    run(&mut g, 4.0);
    let birds: Vec<Id> = all(&g, &k("pigeon")).into_iter().chain(all(&g, &k("pigeon_down"))).collect();
    assert!(birds.len() == 1 && at(&g, birds[0]).x > 420.0 && at(&g, birds[0]).y < FLOOR - 30.0, "{:?}", birds.iter().map(|&i| at(&g, i)).collect::<Vec<_>>());

    // Lightning comes out of the bottle, three times.
    let mut g = hall();
    put(&mut g, "pumpkin", 620.0, 0.0);
    let b = put(&mut g, &k("bottle"), 500.0, 150.0);
    let mut bolts = 0;
    let mut was = 0;
    for _ in 0..150 {
        g.step();
        bolts += (g.zaps.len() > was) as i32;
        was = g.zaps.len();
    }
    println!("bottle: {bolts} bolts, pain {:.2}", g.folks[0].pain);
    assert!(bolts >= 3 && all(&g, &k("bottle")).is_empty() && g.folks[0].hp.iter().any(|&h| h < 0.97), "{b}");
}
/// Everything that is on the shelf can be used, and every place can be visited.
#[test]
fn examples_are_fit_for_use() {
    let _alone = examples("");
    let base = crate::game::catalog::base().len();
    assert!(items().len() > base + 40);
    for (n, it) in items().iter().enumerate().skip(base) {
        assert!(!it.name.is_empty() && it.desc.len() > 8, "{} needs a word of explanation", it.key);
        let mut g = hall();
        put(&mut g, "pumpkin", 580.0, 0.0);
        if let Act::Liquid(k) = it.act {
            g.pour(k, v2(500.0, 900.0), V2::ZERO, 10.0, 40, 0);
        } else {
            let ids = g.spawn(n as u16, v2(500.0, 900.0), false);
            assert!(!ids.is_empty(), "{}", it.key);
            run(&mut g, 0.4);
            g.activate(ids[0], true);
        }
        run(&mut g, 3.0);
        assert!(g.ids().all(|i| g.phys.bodies[i as usize].pos.is_finite()), "{}", it.key);
    }
    for i in maps::own()..maps::count() {
        let m = maps::map(i);
        let start = m.start;
        let mut g = Game::new(m);
        g.furnish();
        let n = g.ids().count();
        assert!(!g.phys.solid_at(start), "{}: one looks into the ground", maps::places()[i].key);
        run(&mut g, 4.0);
        assert!(n > 0 && g.ids().count() * 10 >= n * 8, "{}: {n} things, {} after a while", maps::places()[i].key, g.ids().count());
    }
}