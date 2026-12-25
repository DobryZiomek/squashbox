//! Do rules from mods happen when they should, and do what they say?
//!
//! The test mod has one item for every line of the tables that the Workshop shows and the guide
//! explains. Every one of them has to be tried here: a new line without a scene fails the test.

use super::labels::*;
use super::*;
use crate::audio::Sfx;
use crate::mods::lab::lab;
use crate::mods::rules::{ACTIONS, BREWS, EVENTS, TESTS};

/// One of the numbers a thing remembers.
fn num(g: &Game, id: Id, name: &str) -> f32 {
    let o = obj(g, id);
    let n = o.item().and_then(|i| i.extra).and_then(|e| e.nums.iter().position(|n| *n == name)).unwrap_or_else(|| panic!("{} has no {name}", o.key()));
    o.mind.as_ref().map_or(f32::NAN, |m| m.nums[n])
}

fn said(g: &Game, what: &str) -> bool {
    g.words.iter().any(|w| w.text == what)
}

fn count(g: &Game, key: &str) -> usize {
    g.ids().filter(|&i| obj(g, i).key() == key).count()
}

fn beads(g: &Game, key: &str) -> usize {
    let k = liquid::find_liquid(key).unwrap();
    g.fluid.beads.iter().filter(|b| b.k == k).count()
}

fn use_it(g: &mut Game, id: Id) {
    g.activate(id, true);
    g.step();
    g.activate(id, false);
}

fn there(g: &Game, id: Id, key: &str) -> bool {
    g.phys.bodies[id as usize].alive && obj(g, id).key() == key
}

#[test]
fn every_event_happens_when_it_should() {
    let _lab = lab();
    let mut bad = Vec::new();
    for (i, (event, _)) in EVENTS.iter().enumerate() {
        let key = format!("Lab/ev{i}");
        let mut g = arena();
        // A wire end, a lever, folk and a gun wait at the side until they are needed.
        let id = put(&mut g, &key, 700.0, if event.starts_with("when hit") { 170.0 } else { 0.5 });
        let calm = !matches!(*event, "when spawned" | "always" | "when hit 200");
        let (before, now): (f32, &dyn Fn(&mut Game)) = match *event {
            "when used" => (0.5, &|g| g.activate(id, true)),
            "when switched on" => (0.5, &|g| g.activate(id, true)),
            "when switched off" => (0.5, &|g| {
                g.activate(id, true);
                run(g, 0.2);
                assert!(!said(g, "now"), "it only went on");
                g.activate(id, true);
            }),
            "when hit 200" => (0.3, &|_| {}),
            "when shot" => (0.5, &|g| {
                let gun = aim(g, "pistol", 600.0, FLOOR - 8.0);
                g.activate(gun, true);
            }),
            "when broken" => (0.5, &|g| {
                let p = pos(g, id);
                g.explode(p - v2(14.0, 0.0), &Bomb { kind: Blast::Fire, fuse: 0.0, radius: 120.0, power: 900.0, touchy: 0.0 });
            }),
            "when touched by folk" => (0.5, &|g| {
                put(g, "pumpkin", 700.0, 24.0);
            }),
            "when folk near 80" => (0.5, &|g| {
                put(g, "pumpkin", 650.0, 1.0);
            }),
            "when picked up" => (0.5, &|g| g.grab_at(id, pos(g, id))),
            "when dropped" => (0.5, &|g| {
                g.grab_at(id, pos(g, id));
                run(g, 0.2);
                assert!(!said(g, "now"), "it is still being held");
                g.let_go();
            }),
            "when burning" => (0.5, &|g| {
                g.ignite(id);
            }),
            "when hot 100" => (0.5, &|g| g.warm(id, 160.0, 1000.0)),
            "when cold 0" => (0.5, &|g| g.chill(id, 1.0)),
            "when wet" => (0.5, &|g| {
                for _ in 0..40 {
                    g.wetten(id, 1.0);
                }
            }),
            "when shocked" => (0.5, &|g| g.electrify(id, 1.0)),
            "when signal" => (0.5, &|g| {
                let s = put(g, "lever", 500.0, 0.5);
                wire(g, s, id);
                run(g, 0.3);
                assert!(!said(g, "now"), "a wire alone is no signal");
                g.activate(s, true);
            }),
            "when spawned" | "always" => (0.0, &|_| {}),
            "every 2 seconds" => (1.7, &|_| {}),
            other => panic!("nobody has tried \"{other}\" yet"),
        };
        run(&mut g, before);
        if calm && (said(&g, "now") || num(&g, id, "n") != 0.0) {
            bad.push(format!("{event}: happened too early"));
            continue;
        }
        now(&mut g);
        if until(&mut g, 1.2, |g| said(g, "now")).is_none() {
            bad.push(format!("{event}: never happened"));
            continue;
        }
        if there(&g, id, &key) && !matches!(*event, "always" | "when hit 200" | "when touched by folk") {
            run(&mut g, 0.5);
            if num(&g, id, "n") != 1.0 {
                bad.push(format!("{event}: happened {} times instead of once", num(&g, id, "n")));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn every_action_does_what_it_says() {
    let _lab = lab();
    let mut bad = Vec::new();
    for (i, (action, _)) in ACTIONS.iter().enumerate() {
        let key = format!("Lab/do{i}");
        let mut g = arena();
        let id = put(&mut g, &key, 700.0, 0.5);
        run(&mut g, 0.4);
        let word = action.split(' ').next().unwrap();
        // "them" is whoever holds it.
        let folk = action.ends_with("them");
        if folk {
            put(&mut g, "pumpkin", 640.0, 1.0);
            run(&mut g, 0.3);
            assert!(g.give(id, g.folks[0].part[FORE_R]), "{action}: the pumpkin won't take it");
            run(&mut g, 0.5);
        }
        let hand = |g: &Game| g.folks[0].part[FORE_R];
        if word == "scare" {
            put(&mut g, "pumpkin", 600.0, 1.0);
        }
        let ball = matches!(word, "attract" | "explode" | "blast").then(|| put(&mut g, "ball", 640.0, 0.5));
        let bulb = (word == "signal").then(|| {
            let b = put(&mut g, "bulb", 400.0, 0.5);
            wire(&mut g, id, b);
            b
        });
        let iron = (word == "zap").then(|| put(&mut g, "Lab/steel", 760.0, 0.5));
        match word {
            "douse" => {
                g.ignite(id);
            }
            "brake" => {
                g.phys.place(id, v2(700.0, 700.0), 0.0);
                g.phys.bodies[id as usize].vel = v2(400.0, 0.0);
            }
            "balance" => g.phys.place(id, v2(700.0, 700.0), 0.6),
            "heal" => {
                let h = hand(&g);
                g.hurt(h, 0.5, pos(&g, h), false);
            }
            _ => {}
        }
        run(&mut g, 0.1);
        let (p, was) = (pos(&g, id), obj(&g, id).count);
        let (sore, zest) = if folk { (harm(&g, 0), g.folks[0].zest) } else { (0.0, 0.0) };
        g.noises.clear();
        use_it(&mut g, id);
        let mut ok = match word {
            "say" => said(&g, "Hello"),
            "sound" => heard(&g, Sfx::Bell),
            "light" => !g.flashes.is_empty(),
            "smoke" => g.bits.iter().any(|b| b.k == BitK::Smoke),
            "shake" => g.shake > 0.0,
            "toggle" => obj(&g, id).on,
            "push" => vel(&g, id).y < -200.0,
            "spin" => g.phys.bodies[id as usize].w > 3.0,
            "brake" => (150.0..230.0).contains(&vel(&g, id).x),
            "balance" => g.phys.bodies[id as usize].w < -1.0,
            "burn" => obj(&g, id).fire > 0.0,
            "heat" => obj(&g, id).temp > 55.0,
            "douse" => obj(&g, id).fire <= 0.0,
            "wet" => obj(&g, hand(&g)).wet > 0.8,
            "freeze" => obj(&g, hand(&g)).frost > 0.4,
            "shock" => g.folks[0].jolt > 0.0,
            "give" => g.folks[0].zest > zest,
            "hurt" => harm(&g, 0) > sore + 0.2,
            "heal" => harm(&g, 0) < sore - 0.3,
            "scare" => g.folks[0].fear > 0.2,
            "splash" => beads(&g, "water") > 30,
            "pour" => beads(&g, "milk") > 25 && g.fluid.beads.iter().all(|b| b.p.x > p.x),
            "spawn" => count(&g, "pebble") == 3 && g.ids().filter(|&i| obj(&g, i).key() == "pebble").all(|i| vel(&g, i).y < -150.0),
            "become" => count(&g, "duck") == 1 && count(&g, &key) == 0,
            "weightless" => obj(&g, id).weightless,
            "ghost" => g.phys.bodies[id as usize].ghost,
            "pin" => g.phys.bodies[id as usize].pinned,
            "vanish" => count(&g, &key) == 0,
            "attract" => vel(&g, ball.unwrap()).x > 60.0,
            "zap" => !g.zaps.is_empty() && obj(&g, iron.unwrap()).volt > 0.0,
            "explode" | "blast" | "break" | "crumble" | "signal" | "stick" | "wait" => true,
            "set" => num(&g, id, "count") == 0.0,
            "add" => num(&g, id, "count") == 6.0,
            "roll" => (1.0..=6.0).contains(&num(&g, id, "dice")) && num(&g, id, "dice").fract() == 0.0,
            // Nobody holds it, so nothing happens.
            "if" => num(&g, id, "n") == 0.0,
            _ => panic!("nobody has tried \"{action}\" yet"),
        };
        // Some things take a moment.
        ok &= match word {
            "explode" => until(&mut g, 0.2, |g| heard(g, Sfx::Boom) || heard(g, Sfx::BigBoom)).is_some() && !there(&g, id, &key) && vel(&g, ball.unwrap()).len() > 60.0,
            "blast" => {
                let bang = until(&mut g, 0.2, |g| heard(g, Sfx::Boom) || heard(g, Sfx::BigBoom) || heard(g, Sfx::Pop)).is_some();
                bang && there(&g, id, &key) && obj(&g, id).count == was && vel(&g, ball.unwrap()).len() > 30.0
            }
            "break" => until(&mut g, 0.2, |g| !there(g, id, &key)).is_some(),
            "crumble" => until(&mut g, 0.2, |g| count(g, &key) == 0).is_some(),
            "signal" => {
                let on = until(&mut g, 0.2, |g| obj(g, bulb.unwrap()).input).is_some();
                run(&mut g, 0.7);
                on && !obj(&g, bulb.unwrap()).input
            }
            "stick" => {
                // Up in the air there is nothing to stick to.
                let links = |g: &Game| g.links.len();
                until(&mut g, 0.2, |g| links(g) == 1).is_some() || links(&g) == 1
            }
            "say" => {
                // What it says stays with it.
                let from = g.words[0].at;
                throw(&mut g, id, v2(300.0, -300.0));
                run(&mut g, 0.4);
                let w = &g.words[0];
                (w.at - from).len() > 60.0 && (w.at - pos(&g, id)).len() < 4.0
            }
            "wait" => {
                let early = num(&g, id, "n") != 0.0;
                run(&mut g, 1.2);
                !early && num(&g, id, "n") == 1.0
            }
            "if" => {
                g.grab_at(id, pos(&g, id));
                g.step();
                use_it(&mut g, id);
                num(&g, id, "n") == 1.0
            }
            _ => true,
        };
        if there(&g, id, &key) && !matches!(word, "wait" | "if") && num(&g, id, "n") != 1.0 {
            bad.push(format!("{action}: the rest of the rule didn't happen"));
        }
        if !ok {
            bad.push(format!("{action}: nothing of the kind. {} water, {} milk from x {:.0} on, thing at {:.0}", beads(&g, "water"), beads(&g, "milk"), g.fluid.beads.iter().map(|b| b.p.x).fold(f32::MAX, f32::min), p.x));
        }
        run(&mut g, 0.5);
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn every_condition_is_checked() {
    let _lab = lab();
    let mut bad = Vec::new();
    for (i, (test, _)) in TESTS.iter().enumerate() {
        let key = format!("Lab/if{i}");
        let mut g = arena();
        let up = if *test == "if touching ground" { 120.0 } else { 0.5 };
        let id = put(&mut g, &key, 700.0, up);
        if *test == "if upright" {
            let p = pos(&g, id);
            g.phys.place(id, p - v2(0.0, 40.0), 1.5);
            g.freeze(id, true);
        }
        let lever = (*test == "if signal").then(|| {
            let s = put(&mut g, "lever", 500.0, 0.5);
            wire(&mut g, s, id);
            s
        });
        run(&mut g, 0.5);
        if *test == "if chance 30%" {
            run(&mut g, 19.5);
            // 200 tries.
            let n = num(&g, id, "n");
            if !(35.0..=85.0).contains(&n) {
                bad.push(format!("{test}: {n} of 200"));
            }
            continue;
        }
        if num(&g, id, "n") != 0.0 {
            bad.push(format!("{test}: true too early"));
        }
        match *test {
            "if on" => g.activate(id, true),
            "if held" => g.grab_at(id, pos(&g, id)),
            "if folk near 80" => {
                put(&mut g, "pumpkin", 650.0, 1.0);
            }
            "if touching ground" => {
                until(&mut g, 3.0, |g| pos(g, id).y > FLOOR - 9.0);
            }
            "if burning" => {
                g.ignite(id);
            }
            "if hot 100" => g.warm(id, 200.0, 1000.0),
            "if fast 200" => throw(&mut g, id, v2(0.0, -400.0)),
            "if upright" => {
                let p = pos(&g, id);
                g.phys.place(id, p, 0.0);
            }
            "if night" => g.rules.day = 0.0,
            "if signal" => g.activate(lever.unwrap(), true),
            "if count > 3" => {
                let n = obj(&g, id).item().unwrap().extra.unwrap().nums.iter().position(|n| *n == "count").unwrap();
                g.objs[id as usize].mind.as_mut().unwrap().nums[n] = 4.0;
            }
            other => panic!("nobody has tried \"{other}\" yet"),
        }
        run(&mut g, 0.4);
        if num(&g, id, "n") < 1.0 {
            bad.push(format!("{test}: never true"));
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}
// ---- things from mods, in the middle of everything else --------------------------------------

#[test]
fn guns_from_mods_shoot() {
    let _lab = lab();
    let mut g = arena();
    let gun = aim(&mut g, "Lab/duck_cannon", 400.0, FLOOR - 200.0);
    g.activate(gun, true);
    let out = until(&mut g, 0.3, |g| count(g, "duck") == 1);
    assert!(out.is_some() && heard(&g, Sfx::Squeak));
    let duck = g.ids().find(|&i| obj(&g, i).key() == "duck").unwrap();
    assert!(vel(&g, duck).x > 700.0 && pos(&g, duck).x > 395.0, "{:?} at {:?}", vel(&g, duck), pos(&g, duck));

    let mut g = arena();
    let gun = aim(&mut g, "Lab/goo_gun", 400.0, FLOOR - 100.0);
    g.activate(gun, true);
    run(&mut g, 1.0);
    assert!(beads(&g, "Lab/goo") > 40 && beads(&g, "water") == 0, "{} drops of goo", beads(&g, "Lab/goo"));

    let mut g = arena();
    let gun = aim(&mut g, "Lab/twin_pistol", 400.0, FLOOR - 100.0);
    g.activate(gun, true);
    let mut n = 0;
    for _ in 0..30 {
        g.step();
        n += g.shots.iter().filter(|s| s.age < DT * 1.5).count();
    }
    assert_eq!(n, 4, "two shots, twice");
}

#[test]
fn bombs_and_bottles_from_mods() {
    let _lab = lab();
    let mut g = arena();
    let bomb = put(&mut g, "Lab/chilly", 700.0, 0.5);
    let hot = put(&mut g, "crate", 760.0, 0.5);
    run(&mut g, 0.3);
    throw(&mut g, bomb, v2(0.0, -260.0));
    run(&mut g, 2.0);
    assert!(there(&g, bomb, "Lab/chilly"), "it isn't touchy at all");
    g.activate(bomb, true);
    let t = until(&mut g, 1.0, |g| !there(g, bomb, "Lab/chilly"));
    assert!(t.is_some_and(|t| (0.45..0.6).contains(&t)), "{t:?}");
    run(&mut g, 0.3);
    assert!(obj(&g, hot).frost > 0.3, "frost {}", obj(&g, hot).frost);

    let mut g = arena();
    let bomb = put(&mut g, "Lab/wet_bomb", 700.0, 60.0);
    g.activate(bomb, true);
    run(&mut g, 0.6);
    assert!(beads(&g, "Lab/goo") > 30, "{}", beads(&g, "Lab/goo"));

    let mut g = arena();
    let flask = put(&mut g, "Lab/milk_bottle", 700.0, 500.0);
    assert!(g.objs[flask as usize].holds().is_some());
    until(&mut g, 3.0, |g| beads(g, "milk") > 0).expect("it breaks and spills");
}

#[test]
fn blades_from_mods_stab() {
    let _lab = lab();
    let mut g = guest("pumpkin");
    let c = pos(&g, g.folks[0].part[CHEST]);
    let k = g.spawn(find("Lab/pocket_knife").unwrap(), c - v2(70.0, 0.0), false)[0];
    g.phys.place(k, c - v2(70.0, 0.0), 0.0);
    throw(&mut g, k, v2(900.0, 0.0));
    until(&mut g, 0.3, |g| g.links.iter().any(|l| l.tie == Tie::Stab)).expect("it sticks");
    run(&mut g, 0.3);
    assert!(harm(&g, 0) > 0.05, "{}", harm(&g, 0));
}

#[test]
fn wheels_and_parts_hold_together() {
    let _lab = lab();
    let mut g = arena();
    let car = put(&mut g, "Lab/tiny_truck", 500.0, 12.0);
    assert_eq!(count(&g, "wheel_small"), 2);
    run(&mut g, 1.0);
    let x = pos(&g, car).x;
    g.activate(car, true);
    run(&mut g, 3.0);
    let far = pos(&g, car).x - x;
    assert!(far > 100.0, "it drove {far:.0} px");
    assert_eq!(g.phys.cluster(car).len(), 3, "and lost no wheel");

    let mut g = arena();
    let all = g.spawn(find("Lab/mobile").unwrap(), v2(700.0, FLOOR - 200.0), false);
    let keys: Vec<&str> = all.iter().map(|&i| obj(&g, i).key()).collect();
    assert_eq!(keys, ["Lab/mobile", "bell", "Lab/cube", "Lab/steel"]);
    let (top, bell, side) = (all[0], all[1], all[3]);
    g.freeze(top, true);
    run(&mut g, 2.0);
    let d = pos(&g, bell) - pos(&g, top);
    assert!(d.y > 24.0 && d.x.abs() < 12.0, "the bell hangs below: {d:?}");
    assert!(pos(&g, side).y > pos(&g, top).y + 4.0, "the hinge lets it swing down");
    assert!((pos(&g, all[2]) - pos(&g, top)).len() < 19.0, "the welded one stays where it was");
}

#[test]
fn numbers_waits_and_changes() {
    let _lab = lab();
    let mut g = arena();
    let b = put(&mut g, "Lab/fuse_box", 700.0, 0.5);
    let l = put(&mut g, "bulb", 500.0, 0.5);
    wire(&mut g, b, l);
    run(&mut g, 0.3);
    g.activate(b, true);
    run(&mut g, 0.2);
    assert!(obj(&g, l).input && obj(&g, b).live());
    until(&mut g, 0.6, |g| said(g, "Off again")).expect("after half a second");
    run(&mut g, 0.1);
    assert!(!obj(&g, b).live() && num(&g, b, "offs") == 1.0);

    // Things that turn into each other keep their place, and what they had to say still.
    let a = put(&mut g, "Lab/chain_a", 900.0, 0.5);
    run(&mut g, 0.2);
    let p = pos(&g, a);
    use_it(&mut g, a);
    run(&mut g, 0.1);
    let b = g.ids().find(|&i| obj(&g, i).key() == "Lab/chain_b").expect("it has turned into b");
    assert!(said(&g, "b") && (pos(&g, b) - p).len() < 2.0 && count(&g, "Lab/chain_a") == 0);
    use_it(&mut g, b);
    until(&mut g, 0.4, |g| said(g, "back")).expect("the rule goes on in the new thing");
    assert_eq!((count(&g, "Lab/chain_a"), count(&g, "Lab/chain_b")), (1, 0));

    // The last words of a hive.
    let h = put(&mut g, "Lab/bees", 1200.0, 0.5);
    run(&mut g, 0.2);
    g.shatter(h, pos(&g, h), v2(0.0, 1.0), 3.0);
    until(&mut g, 0.5, |g| said(g, "Bzz")).expect("bees");
    assert_eq!(count(&g, "pebble"), 5);
}

#[test]
fn what_goes_on_all_the_time() {
    let _lab = lab();
    let mut g = arena();
    let v = put(&mut g, "Lab/vent", 700.0, 0.5);
    run(&mut g, 2.0);
    let n = beads(&g, "Lab/goo");
    assert!((80..=130).contains(&n), "{n} drops in two seconds instead of 120");
    assert!(there(&g, v, "Lab/vent"));

    let mut g = arena();
    let m = put(&mut g, "Lab/puller", 700.0, 0.5);
    let b = put(&mut g, "ball", 850.0, 0.5);
    let far = put(&mut g, "ball", 1000.0, 0.5);
    run(&mut g, 1.5);
    assert!((pos(&g, b) - pos(&g, m)).len() < 60.0 && pos(&g, far).x > 980.0);
}

#[test]
fn stuff_from_mods_is_what_it_says() {
    let _lab = lab();
    let mut g = arena();
    let b = put(&mut g, "Lab/rubber_ball", 400.0, 300.0);
    until(&mut g, 2.0, |g| vel(g, b).y < -100.0).expect("it bounces");
    let v = -vel(&g, b).y;
    assert!(v > 330.0, "back up with {v:.0} of 434 px/s");
    let c = put(&mut g, "Lab/steel", 700.0, 0.5);
    g.explode(pos(&g, c) - v2(20.0, 0.0), &Bomb { kind: Blast::Fire, fuse: 0.0, radius: 200.0, power: 2000.0, touchy: 0.0 });
    run(&mut g, 0.5);
    assert_eq!(obj(&g, c).count, 256, "unbreakable");
    let d = put(&mut g, "Lab/big_duck", 1000.0, 0.5);
    let small = put(&mut g, "duck", 1300.0, 0.5);
    let kg = |id: Id| g.phys.bodies[id as usize].mass;
    assert!((kg(d) - 60.0).abs() < 1.0 && kg(small) < 10.0, "{} and {}", kg(d), kg(small));
    g.noises.clear();
    use_it(&mut g, d);
    assert!(heard(&g, Sfx::Squeak), "a duck stays a duck");
    // A lamp shines when it is on, an ember always.
    let (l, e) = (put(&mut g, "Lab/lamp", 1500.0, 0.5), put(&mut g, "Lab/ember", 1700.0, 0.5));
    let shine = |g: &Game, id: Id| {
        let mut all = Vec::new();
        g.shine(id, obj(g, id), pos(g, id), Rot::new(0.0), &mut all);
        all.len()
    };
    assert_eq!((shine(&g, l), shine(&g, e)), (0, 1));
    use_it(&mut g, l);
    assert_eq!(shine(&g, l), 1);
}

#[test]
fn liquids_from_mods() {
    let _lab = lab();
    let mut g = guest("pumpkin");
    let c = pos(&g, g.folks[0].part[HEAD]);
    let goo = liquid::find_liquid("Lab/goo").unwrap();
    for _ in 0..40 {
        g.pour(goo, c - v2(0.0, 40.0), v2(0.0, 60.0), 12.0, 4, 0);
        g.step();
    }
    until(&mut g, 3.0, |g| g.folks[0].zest > 0.5).expect("goo does what zest does");

    // Soup gets hard and turns into cubes.
    let mut g = arena();
    let soup = liquid::find_liquid("Lab/soup").unwrap();
    for i in 0..60 {
        g.pour(soup, v2(690.0 + (i % 6) as f32 * 5.0, FLOOR - 60.0), V2::ZERO, 1.0, 1, 0);
        g.step();
        g.step();
    }
    run(&mut g, 0.5);
    assert!(beads(&g, "Lab/soup") > 40);
    until(&mut g, 8.0, |g| beads(g, "Lab/soup") == 0).expect("it sets");
    assert!(g.ids().any(|i| obj(&g, i).main == Mat::Wood), "and is made of what the cube is made of");
}

#[test]
fn folk_from_mods_stand_and_suffer() {
    let _lab = lab();
    let mut g = arena();
    put(&mut g, "Lab/pear", 500.0, 1.0);
    put(&mut g, "Lab/giant", 1000.0, 1.0);
    run(&mut g, 6.0);
    for (f, name) in ["Lab/pear", "Lab/giant"].iter().enumerate() {
        let (k, c) = (&g.folks[f], chest(&g, f));
        assert_eq!(k.species().key, *name);
        assert!(FLOOR - c.pos.y > k.height * 0.86 && c.ang.abs() < 0.3, "{name} fell over: {:.0} of {:.0}", FLOOR - c.pos.y, k.height);
        assert!(k.lit && k.hp.iter().all(|&h| h > 0.95), "{name}: {:?}", k.hp);
    }
    assert!(g.folks[1].height > g.folks[0].height * 1.2);
    let y = chest(&g, 0).pos.y;
    let gun = aim(&mut g, "rifle", 380.0, y);
    g.activate(gun, true);
    run(&mut g, 0.4);
    assert!(harm(&g, 0) > 0.2);
}

#[test]
fn places_from_mods() {
    let _lab = lab();
    let inside = |g: &Game, p: V2| Aabb::new(0.0, 0.0, g.map.bounds.x, g.map.bounds.y).has(p);
    for key in ["Lab/room", "Lab/yard"] {
        let i = maps::find(key).unwrap();
        let mut g = Game::new(maps::map(i));
        g.furnish();
        let n = g.ids().count();
        assert_eq!(n, if key == "Lab/room" { 1 } else { 2 }, "{key} is furnished");
        run(&mut g, 2.0);
        assert_eq!(g.ids().count(), n);
        for id in g.ids().collect::<Vec<_>>() {
            let b = &g.phys.bodies[id as usize];
            assert!(b.vel.len() < 5.0 && inside(&g, b.pos), "{} at {:?} doing {:?}", obj(&g, id).key(), b.pos, b.vel);
        }
        let folk = g.spawn(find("pumpkin").unwrap(), g.map.start, false);
        run(&mut g, 3.0);
        assert!(g.phys.bodies[folk[1] as usize].alive && inside(&g, pos(&g, folk[1])));
    }
    // Things swim in what is drawn as water.
    let mut g = Game::new(maps::map(maps::find("Lab/room").unwrap()));
    let lake = g.map.pools.iter().find(|p| p.k == 0).unwrap().clone();
    let b = g.spawn(find("ball").unwrap(), v2((lake.x0 + lake.x1) * 0.5, lake.top - 30.0), false)[0];
    run(&mut g, 4.0);
    assert!((pos(&g, b).y - lake.top).abs() < 14.0, "it floats: {} of {}", pos(&g, b).y, lake.top);
}

#[test]
fn minds_are_saved_as_well() {
    let _lab = lab();
    let mut g = Game::new(maps::map(1));
    let floor = 1700.0;
    let at = |g: &mut Game, key: &str, x: f32| {
        let i = find(key).unwrap();
        g.spawn(i, v2(x, floor - 9.0), false)[0]
    };
    let a = at(&mut g, "Lab/fuse_box", 1000.0);
    let e = at(&mut g, "Lab/ev16", 1100.0);
    run(&mut g, 0.2);
    assert_eq!(num(&g, e, "n"), 1.0, "it was spawned");
    g.activate(a, true);
    run(&mut g, 0.2);
    let data = g.save(1, V2::ZERO, 1.0);
    let (mut h, ..) = Game::load(&data).unwrap();
    assert_eq!(h.lost, 0);
    let find_it = |g: &Game, key: &str| g.ids().find(|&i| obj(g, i).key() == key).unwrap();
    assert!(obj(&h, find_it(&h, "Lab/fuse_box")).live());
    until(&mut h, 0.6, |g| said(g, "Off again")).expect("what was waiting goes on after loading");
    run(&mut h, 0.2);
    let a = find_it(&h, "Lab/fuse_box");
    assert!(!obj(&h, a).live() && num(&h, a, "offs") == 1.0);
    assert_eq!(num(&h, find_it(&h, "Lab/ev16"), "n"), 1.0, "loading is no second birth");
    // Keepsakes are new things, though: whatever they do at first, they do again.
    let bits = h.pack(&[find_it(&h, "Lab/ev16")]);
    let new = h.unpack(&bits, v2(200.0, 0.0)).unwrap();
    assert_eq!(new.len(), 1);
}

/// Rules can be anything. The world has to stay in one piece and fast enough whatever they do.
#[test]
fn wild_rules_are_tamed() {
    let _alone = crate::mods::lab::alone();
    let cube = crate::mods::lab::CUBE;
    let text = format!(
        "[item rabbit]\n{cube}always: spawn rabbit 40 random 900\n[item boom]\nunbreakable = yes\n{cube}always: blast 300, spawn boom 9, shake 30\n[item flood]\nunbreakable = yes\n{cube}always: splash lava 300, pour nitro 60 up 900\n[item swap]\n{cube}when spawned: become pop\n[item pop]\n{cube}when spawned: become swap\n[item loud]\n{cube}always: say \"A\", sound Bell, smoke 600, sparks 600, zap 900, shock 5 near 900, push random 4000 near 900, scare 900\nwhen hit 5: signal 1, toggle\nevery 0.01 seconds: wait 5, add n 1000000\n"
    );
    let mut all = [crate::mods::Mod::new("Wild", &text)];
    crate::mods::install(&mut all);
    assert!(all[0].problems.is_empty(), "{:?}", all[0].problems);
    let t0 = crate::jobs::now_us();
    for key in ["rabbit", "boom", "flood", "swap", "loud"] {
        let mut g = arena();
        put(&mut g, "pumpkin", 600.0, 1.0);
        put(&mut g, &format!("Wild/{key}"), 700.0, 30.0);
        for _ in 0..240 {
            g.step();
        }
        sane(&g);
        assert!(g.ids().count() < 5600 && g.later.len() <= 4096 && g.words.len() <= 60, "{key}: {} things", g.ids().count());
    }
    let took = (crate::jobs::now_us() - t0) as f32 / 1e6;
    assert!(took < 60.0, "{took} s");
    crate::mods::uninstall();
}

/// A world with things from a mod that isn't there any more: everything else is still in it.
#[test]
fn worlds_outlive_their_mods() {
    let _alone = crate::mods::lab::alone();
    let mut all = crate::mods::lab::mods();
    crate::mods::install(&mut all);
    let mut g = Game::new(maps::map(1));
    for (i, key) in ["crate", "Lab/cube", "Lab/pear", "Lab/lamp", "duck", "Lab/mobile"].iter().enumerate() {
        g.spawn(find(key).unwrap(), v2(800.0 + i as f32 * 120.0, 1600.0), false);
    }
    let goo = liquid::find_liquid("Lab/goo").unwrap();
    g.pour(goo, v2(600.0, 1600.0), V2::ZERO, 10.0, 8, 0);
    run(&mut g, 0.5);
    let data = g.save(1, V2::ZERO, 1.0);
    let room = {
        let mut g = Game::new(maps::map(maps::find("Lab/room").unwrap()));
        g.spawn(find("crate").unwrap(), v2(400.0, 100.0), false);
        g.save(maps::find("Lab/room").unwrap(), V2::ZERO, 1.0)
    };
    crate::mods::uninstall();
    let (mut h, ..) = Game::load(&data).unwrap();
    let keys: Vec<&str> = h.ids().filter(|&i| obj(&h, i).folk == NONE).map(|i| obj(&h, i).key()).collect();
    assert!(keys.contains(&"crate") && keys.contains(&"duck") && !keys.iter().any(|k| k.starts_with("Lab")), "{keys:?}");
    assert!(h.lost >= 3, "{} lost", h.lost);
    run(&mut h, 1.0);
    // Even the place itself may be gone.
    if let Some((mut h, ..)) = Game::load(&room) {
        run(&mut h, 0.5);
    }
}

/// The Workshop explains every potion, so every one of them has to do something to folk.
#[test]
fn every_potion_works() {
    let state = |g: &Game| -> Vec<(&'static str, f32)> {
        let k = &g.folks[0];
        let all: Vec<&Obj> = k.part.iter().filter(|&&p| p != NONE).map(|&p| obj(g, p)).collect();
        let sum = |f: &dyn Fn(&Obj) -> f32| all.iter().map(|o| f(o)).sum::<f32>();
        vec![
            ("hp", k.hp.iter().sum()),
            ("sap", k.sap),
            ("pain", k.pain),
            ("stun", k.stun),
            ("nap", k.nap),
            ("zest", k.zest),
            ("acid", k.acid),
            ("fizz", k.fizz),
            ("graft", k.graft),
            ("steel", k.steel),
            ("wet", sum(&|o| o.wet)),
            ("oil", sum(&|o| o.oil)),
            ("tacky", sum(&|o| o.tacky)),
            ("frost", sum(&|o| o.frost)),
            ("heat", sum(&|o| o.temp / 200.0)),
            ("light", sum(&|o| o.weightless as u8 as f32)),
        ]
    };
    let after = |brew: Brew| {
        let mut g = arena();
        put(&mut g, "pumpkin", 700.0, 1.0);
        run(&mut g, 0.5);
        (g.folks[0].sap, g.folks[0].pain) = (0.4, 0.8);
        let c = g.folks[0].part[1];
        g.inject(c, brew);
        run(&mut g, 0.8);
        sane(&g);
        state(&g)
    };
    let nothing = after(Brew::Plain);
    let mut idle = Vec::new();
    for (name, brew, about) in BREWS.iter().filter(|b| b.1 != Brew::Plain) {
        let now = after(*brew);
        let diff: Vec<String> = now.iter().zip(&nothing).filter(|(a, b)| (a.1 - b.1).abs() > 0.08).map(|(a, b)| format!("{} {:.2} -> {:.2}", a.0, b.1, a.1)).collect();
        println!("{name}: {} ({about})", diff.join(", "));
        if diff.is_empty() {
            idle.push(*name);
        }
    }
    assert!(idle.is_empty(), "these do nothing: {idle:?}");
}
