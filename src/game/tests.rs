//! Does the sandbox behave? These play out little scenes and check what happened.

use super::folk::Order;
use super::*;
use crate::art::folk::part::*;
use crate::gfx::terrain::{Block, Skin};

mod extras;
mod gadgets;
mod hands;
mod labels;
pub(crate) mod places;
mod rules;

/// Flat test ground at y = 1000, 2048 px wide.
const FLOOR: f32 = 1000.0;

fn arena() -> Game {
    arena_of(Skin::Tiles)
}

fn arena_of(floor: Skin) -> Game {
    let mut m = maps::map(1).bare();
    m.bounds = v2(2048.0, 1200.0);
    m.blocks = vec![
        Block::rect(0.0, FLOOR, 2048.0, 1200.0, floor),
        Block::rect(0.0, 0.0, 32.0, FLOOR, Skin::Tiles),
        Block::rect(2016.0, 0.0, 2048.0, FLOOR, Skin::Tiles),
    ];
    Game::new(m)
}

fn put(g: &mut Game, key: &str, x: f32, up: f32) -> Id {
    put_flip(g, key, x, up, false)
}

/// Spawn with the bottom of the picture `up` pixels above the floor.
fn put_flip(g: &mut Game, key: &str, x: f32, up: f32, flip: bool) -> Id {
    let i = find(key).unwrap();
    let h = picture(i).h as f32;
    // Folk pictures have a small margin under the soles.
    let pad = if matches!(items()[i as usize].act, Act::Folk(_)) { 4.0 } else { 0.0 };
    g.spawn(i, v2(x, FLOOR - up - h * 0.5 + pad), flip)[0]
}

fn run(g: &mut Game, seconds: f32) {
    for _ in 0..(seconds * 60.0) as usize {
        g.step();
        sane(g);
    }
}

fn sane(g: &Game) {
    for id in g.ids() {
        let b = &g.phys.bodies[id as usize];
        assert!(b.pos.is_finite() && b.vel.is_finite() && b.ang.is_finite(), "{} went to {:?} at tick {}", g.objs[id as usize].key(), b.pos, g.tick);
        assert!(b.vel.len() < 40_000.0, "{} is doing {:?} at tick {}", g.objs[id as usize].key(), b.vel, g.tick);
    }
}

fn chest(g: &Game, f: usize) -> &Body {
    &g.phys.bodies[g.folks[f].part[CHEST] as usize]
}

fn pos(g: &Game, id: Id) -> V2 {
    g.phys.bodies[id as usize].pos
}

#[test]
fn every_species_stands_quietly() {
    let mut g = arena();
    for s in 0..7 {
        put(&mut g, items()[s].key, 200.0 + s as f32 * 250.0, 1.0);
    }
    let x: Vec<f32> = (0..7).map(|f| chest(&g, f).pos.x).collect();
    run(&mut g, 6.0);
    let mut bad = Vec::new();
    for f in 0..7 {
        let (k, c) = (&g.folks[f], chest(&g, f));
        let tall = FLOOR - c.pos.y;
        if tall < k.height * 0.88 || c.ang.abs() > 0.3 || (c.pos.x - x[f]).abs() > 20.0 {
            bad.push(format!("{}: {:.0} of {:.0} px tall, leaning {:.2}, moved {:.0}", k.species().key, tall, k.height, c.ang, c.pos.x - x[f]));
        }
        if k.species().living && (!k.lit || k.pain > 0.05 || k.hp.iter().any(|&h| h < 0.95)) {
            bad.push(format!("{} got hurt just standing there: {:?}", k.species().key, k.hp));
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn a_shoved_folk_gets_back_up() {
    let mut bad = Vec::new();
    for (s, push) in [(0, 260.0), (0, -260.0), (1, 260.0), (2, -240.0), (3, 260.0), (5, 240.0)] {
        let mut g = arena();
        put(&mut g, items()[s].key, 900.0, 1.0);
        run(&mut g, 0.5);
        for p in g.folks[0].part {
            let b = &g.phys.bodies[p as usize];
            let lever = (FLOOR - b.pos.y) / 70.0;
            let (m, at) = (b.mass, b.pos);
            g.phys.impulse(p, v2(push * lever * m, 0.0), at);
        }
        let mut lowest = f32::MAX;
        for _ in 0..90 {
            g.step();
            lowest = lowest.min(FLOOR - chest(&g, 0).pos.y);
        }
        let mut up = None;
        for t in 0..900 {
            g.step();
            if FLOOR - chest(&g, 0).pos.y > g.folks[0].height * 0.86 && chest(&g, 0).ang.abs() < 0.35 {
                up = Some(t);
                break;
            }
        }
        if up.is_none() {
            bad.push(format!("{} pushed {push}: fell to {lowest:.0}, now {:.0} of {:.0}, state {}", items()[s].key, FLOOR - chest(&g, 0).pos.y, g.folks[0].height, g.folks[0].state()));
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn folk_walk_both_ways() {
    let mut bad = Vec::new();
    for s in 0..6 {
        for dir in [1i8, -1] {
            let mut g = arena();
            put(&mut g, items()[s].key, 1000.0, 1.0);
            run(&mut g, 0.3);
            g.folks[0].order = Order::Walk(dir);
            run(&mut g, 5.0);
            let d = (chest(&g, 0).pos.x - 1000.0) * dir as f32;
            let tall = (FLOOR - chest(&g, 0).pos.y) / g.folks[0].height;
            if d < 110.0 || tall < 0.8 {
                bad.push(format!("{} walking {dir}: got {d:.0} px, {:.0}% upright", items()[s].key, tall * 100.0));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn turning_around_keeps_them_on_their_feet() {
    let mut g = arena();
    let id = put(&mut g, "pumpkin", 600.0, 1.0);
    run(&mut g, 0.5);
    g.flip(id);
    assert!(g.folks[0].flip);
    run(&mut g, 3.0);
    assert!(FLOOR - chest(&g, 0).pos.y > g.folks[0].height * 0.88);
    assert!((0..COUNT).all(|p| g.folks[0].has(p)), "something fell off");
}

#[test]
fn a_rifle_shot_goes_straight_through() {
    let mut g = arena();
    put(&mut g, "pumpkin", 700.0, 1.0);
    put(&mut g, "pumpkin", 780.0, 1.0);
    run(&mut g, 0.5);
    let head = g.folks[0].part[HEAD];
    let y = pos(&g, head).y;
    let gun = put(&mut g, "rifle", 560.0, FLOOR - y - 4.0);
    g.freeze(gun, true);
    let whole = [0, 1].map(|f| g.objs[g.folks[f].part[HEAD] as usize].count);
    g.activate(gun, true);
    run(&mut g, 0.5);
    for f in 0..2 {
        let k = &g.folks[f];
        assert!(k.hp[HEAD] < 0.6, "head {f} still at {}", k.hp[HEAD]);
        assert!(k.leak[HEAD] > 0.0 || !k.has(HEAD), "no leak");
        assert!(g.objs[k.part[HEAD] as usize].count < whole[f], "no hole in head {f}");
    }
    run(&mut g, 20.0);
    assert!(!g.folks[0].lit, "shrugged off a rifle: {} wick {}", g.folks[0].state(), g.folks[0].wick);
}

#[test]
fn metal_sheets_stop_small_bullets() {
    let mut g = arena();
    put(&mut g, "pumpkin", 800.0, 1.0);
    let wall = put(&mut g, "girder", 640.0, 40.0);
    g.phys.place(wall, v2(700.0, FLOOR - 70.0), std::f32::consts::FRAC_PI_2);
    g.freeze(wall, true);
    let gun = put(&mut g, "smg", 600.0, 60.0);
    g.freeze(gun, true);
    g.activate(gun, true);
    run(&mut g, 2.0);
    assert!(g.folks[0].hp.iter().all(|&h| h > 0.99), "bullets got through a girder: {:?}", g.folks[0].hp);
}

#[test]
fn knives_stick_in_and_can_be_pulled_out() {
    let mut g = arena();
    put(&mut g, "pumpkin", 700.0, 1.0);
    run(&mut g, 0.4);
    let c = g.folks[0].part[CHEST];
    let at = pos(&g, c);
    let knife = put(&mut g, "knife", 640.0, FLOOR - at.y);
    g.phys.bodies[knife as usize].vel = v2(620.0, 0.0);
    run(&mut g, 0.3);
    let stab = g.links.iter().find(|l| l.tie == Tie::Stab && l.b == knife).expect("the knife bounced off").clone();
    assert!(stab.depth > 4.0, "only {} px deep", stab.depth);
    assert_eq!(g.objs[stab.a as usize].folk, 0);
    let p = pos(&g, knife);
    g.grab_at(knife, p);
    for k in 0..90 {
        g.grab.as_mut().unwrap().target = p + v2(-4.0 * k as f32, -10.0);
        g.step();
    }
    assert!(!g.links.iter().any(|l| l.tie == Tie::Stab), "couldn't pull it out");
    assert!(g.folks[0].leak.iter().any(|&l| l > 0.0));
}

#[test]
fn a_fast_machete_takes_things_off() {
    let mut cut = 0;
    for i in 0..6 {
        let mut g = arena();
        put(&mut g, "pumpkin", 700.0, 1.0);
        run(&mut g, 0.3);
        let head = g.folks[0].part[HEAD];
        let y = pos(&g, head).y + 5.0 + i as f32 * 4.0;
        let m = put(&mut g, "machete", 600.0, FLOOR - y);
        g.phys.bodies[m as usize].vel = v2(900.0, 0.0);
        g.phys.bodies[m as usize].w = 14.0;
        run(&mut g, 0.6);
        let f = &g.folks[0];
        cut += ((0..COUNT).any(|p| !f.has(p)) || f.leak.iter().sum::<f32>() > 0.03) as i32;
    }
    assert!(cut >= 4, "only {cut} of 6 swings did real harm");
}

#[test]
fn falls_hurt_more_from_higher_up() {
    let drop = |h: f32| {
        let mut g = arena();
        put(&mut g, "pumpkin", 700.0, h);
        run(&mut g, 4.0);
        let k = &g.folks[0];
        k.hp.iter().sum::<f32>() - (0..COUNT).filter(|&p| !k.has(p)).count() as f32
    };
    let (low, mid, high) = (drop(12.0), drop(230.0), drop(780.0));
    assert!(low > 13.3, "hopping down hurts: {low}");
    assert!(mid < low - 0.2, "a 7 m fall did nothing: {mid} against {low}");
    assert!(high < mid - 1.0, "a 24 m fall was no worse: {high} against {mid}");
}

#[test]
fn crates_survive_a_shelf_but_not_a_cliff() {
    let pieces = |h: f32, key: &str| {
        let mut g = arena();
        put(&mut g, key, 700.0, h);
        run(&mut g, 3.0);
        g.ids().count()
    };
    assert_eq!(pieces(50.0, "crate"), 1);
    assert!(pieces(900.0, "crate") > 1, "a crate survived 28 m");
    assert!(pieces(160.0, "pane") > 2, "glass survived 5 m");
    assert_eq!(pieces(700.0, "girder"), 1);
    assert_eq!(pieces(700.0, "ball"), 1);
}

#[test]
fn a_stack_of_crates_stays_put() {
    let mut g = arena();
    let ids: Vec<Id> = (0..10).map(|i| put(&mut g, "crate", 700.0, i as f32 * 34.0)).collect();
    run(&mut g, 5.0);
    for (i, &id) in ids.iter().enumerate() {
        let p = pos(&g, id);
        assert!((p.x - 700.0).abs() < 4.0 && (p.y - (FLOOR - 17.0 - i as f32 * 34.0)).abs() < 5.0, "crate {i} wandered to {p:?}");
    }
    assert_eq!(g.phys.awake.len(), 0, "still awake");
}

#[test]
fn dynamite_wrecks_the_neighbourhood_and_sets_off_the_next() {
    let mut g = arena();
    let d = put(&mut g, "dynamite", 700.0, 0.0);
    put(&mut g, "keg", 790.0, 0.0);
    put(&mut g, "pumpkin", 640.0, 1.0);
    for i in 0..4 {
        put(&mut g, "crate", 860.0 + i as f32 * 36.0, 0.0);
    }
    run(&mut g, 0.4);
    g.activate(d, true);
    run(&mut g, 6.0);
    assert!(!g.ids().any(|i| matches!(g.objs[i as usize].key(), "dynamite" | "keg")), "something didn't go off");
    let k = &g.folks[0];
    assert!(!k.here || !k.lit || k.hp.iter().sum::<f32>() < 8.0, "the pumpkin is fine: {:?}", k.hp);
}

#[test]
fn ropes_hold_and_springs_bounce() {
    let mut g = arena();
    let hook = v2(700.0, 600.0);
    let c = put(&mut g, "crate", 700.0, 250.0);
    let p = pos(&g, c);
    assert!(g.tie(Tie::Rope, NONE, c, hook, p, true));
    let long = (p - hook).len();
    run(&mut g, 4.0);
    assert!(((pos(&g, c) - hook).len() - long).abs() < 3.0);
    let b = put(&mut g, "ball", 1000.0, 300.0);
    let q = pos(&g, b);
    assert!(g.tie(Tie::Spring, NONE, b, q - v2(0.0, 60.0), q, true));
    run(&mut g, 4.0);
    assert!(pos(&g, b).y < FLOOR - 200.0, "the spring let go");
    // Cutting the rope drops the crate.
    g.slice(v2(650.0, 640.0), v2(750.0, 640.0));
    run(&mut g, 2.0);
    assert!(pos(&g, c).y > FLOOR - 40.0, "it still hangs at {:?}", pos(&g, c));
}

#[test]
fn signals_run_through_gates() {
    let mut g = arena();
    let mut x = 100.0;
    let mut add = |g: &mut Game, k: &str| {
        x += 60.0;
        put(g, k, x, 0.0)
    };
    let (bat, lever, not, and, latch, lamp, lamp2) = (add(&mut g, "battery"), add(&mut g, "lever"), add(&mut g, "gate_not"), add(&mut g, "gate_and"), add(&mut g, "latch"), add(&mut g, "bulb"), add(&mut g, "bulb"));
    let wire = |g: &mut Game, a, b| {
        let (p, q) = (pos(g, a), pos(g, b));
        g.tie(Tie::Wire, a, b, p, q, true)
    };
    // battery & lever -> and -> lamp;  lever -> not -> latch -> lamp2
    assert!(wire(&mut g, bat, and) && wire(&mut g, lever, and) && wire(&mut g, and, lamp));
    assert!(wire(&mut g, lever, not) && wire(&mut g, not, latch) && wire(&mut g, latch, lamp2));
    assert!(!wire(&mut g, lamp, bat), "wired into a battery");
    run(&mut g, 0.3);
    let lit = |g: &Game, l: Id| g.objs[l as usize].live();
    assert!(!lit(&g, lamp));
    let before = lit(&g, lamp2);
    g.activate(lever, true);
    run(&mut g, 0.3);
    assert!(lit(&g, lamp), "AND should be on");
    assert_eq!(lit(&g, lamp2), before, "a falling edge must not flip the latch");
    g.activate(lever, true);
    run(&mut g, 0.3);
    assert!(!lit(&g, lamp));
    assert_ne!(lit(&g, lamp2), before, "a rising edge must flip it");
}

#[test]
fn water_snuffs_and_a_torch_relights() {
    let mut g = arena();
    let id = put(&mut g, "pumpkin", 700.0, 1.0);
    run(&mut g, 0.3);
    for _ in 0..260 {
        g.wetten(id, 1.0);
        g.step();
    }
    assert!(!g.folks[0].lit, "still burning under water");
    // Dries off, then someone holds a torch to it.
    g.objs[id as usize].wet = 0.0;
    for _ in 0..90 {
        g.warm(id, 12.0, 300.0);
        g.step();
    }
    assert!(g.folks[0].lit, "wouldn't light again");
    run(&mut g, 12.0);
    assert!(FLOOR - chest(&g, 0).pos.y > g.folks[0].height * 0.8, "never got back up");
}

/// Everybody floats at first. A luffa drinks for a few seconds, then goes under and stays wet.
#[test]
fn luffas_are_sponges() {
    let mut g = Game::new(maps::map(4));
    let pool = g.map.pools[0].clone();
    for (i, k) in ["pumpkin", "luffa"].iter().enumerate() {
        g.spawn(find(k).unwrap(), v2(2400.0 + i as f32 * 300.0, pool.top - 40.0), false);
    }
    // All of a body, because some part of it is always out of the water.
    let deep = |g: &Game, f: usize| g.folks[f].part.iter().map(|&i| pos(g, i).y - pool.top).sum::<f32>() / 14.0;
    let wet = |g: &Game, f: usize| g.folks[f].part.iter().map(|&i| g.objs[i as usize].wet).fold(0.0, f32::max);
    run(&mut g, 2.0);
    let early = [deep(&g, 0), deep(&g, 1)];
    assert!(wet(&g, 0) > 0.95 && wet(&g, 1) < 0.5, "a luffa should fill slowly: {} and {}", wet(&g, 0), wet(&g, 1));
    assert!(early[1] < early[0], "a dry luffa should ride higher: {early:?}");
    run(&mut g, 14.0);
    let late = [deep(&g, 0), deep(&g, 1)];
    assert!(late[0] < 90.0, "pumpkins float, this one is {} down", late[0]);
    assert!(late[1] > late[0] + 80.0, "a full luffa should sink: {late:?}");
    // Out of the water again.
    for f in 0..2 {
        for id in g.folks[f].part {
            let b = &mut g.phys.bodies[id as usize];
            b.pos += v2(-1700.0, -late[f] - 200.0);
        }
    }
    run(&mut g, 25.0);
    assert!(wet(&g, 1) > wet(&g, 0) + 0.3, "a luffa should stay wet longer: {} and {}", wet(&g, 0), wet(&g, 1));
}

#[test]
fn frozen_things_shatter() {
    let mut g = arena();
    put(&mut g, "pumpkin", 700.0, 1.0);
    run(&mut g, 0.3);
    for id in g.folks[0].part {
        g.chill(id, 3.0);
    }
    run(&mut g, 0.3);
    assert!(g.folks[0].stiff);
    let n = g.ids().count();
    let c = pos(&g, g.folks[0].part[CHEST]);
    let s = put(&mut g, "bowling", 560.0, FLOOR - c.y);
    g.phys.bodies[s as usize].vel = v2(900.0, -20.0);
    run(&mut g, 1.0);
    assert!(g.ids().count() > n + 3, "just {} pieces from {n}", g.ids().count());
}

#[test]
fn wood_burns_down_and_metal_does_not() {
    let mut g = arena();
    let c = put(&mut g, "crate", 700.0, 0.0);
    let s = put(&mut g, "anvil", 900.0, 0.0);
    assert!(g.ignite(c));
    assert!(!g.ignite(s));
    let n = g.objs[c as usize].count;
    run(&mut g, 14.0);
    let left: u32 = g.ids().filter(|&i| i != s).map(|i| g.objs[i as usize].count).sum();
    assert!(left < n * 3 / 4, "{left} of {n} pixels left");
}

#[test]
fn trucks_drive_and_presses_press() {
    let mut g = arena();
    let t = put(&mut g, "truck", 300.0, 2.0);
    run(&mut g, 1.0);
    g.activate(t, true);
    run(&mut g, 2.5);
    assert!(pos(&g, t).x > 600.0, "the truck got to {}", pos(&g, t).x);

    let mut g = arena();
    let p = put(&mut g, "press", 700.0, 0.0);
    let m = put(&mut g, "ball", 700.0, 22.0);
    run(&mut g, 0.5);
    let plate = g.ids().find(|&i| g.objs[i as usize].key() == "press_plate").unwrap();
    let y = pos(&g, plate).y;
    g.activate(p, true);
    run(&mut g, 3.0);
    assert!(pos(&g, plate).y > y + 8.0, "plate moved {}", pos(&g, plate).y - y);
    let _ = m;
}

#[test]
fn folk_hold_and_fire_guns() {
    for flip in [false, true] {
        let mut g = arena();
        put_flip(&mut g, "pumpkin", 700.0, 1.0, flip);
        let gun = put(&mut g, "harvester", 700.0, 90.0);
        run(&mut g, 0.1);
        let hand = g.folks[0].part[FORE_R];
        assert!(g.give(gun, hand));
        run(&mut g, 2.0);
        assert_eq!(g.holder(gun), Some(hand));
        assert_eq!(g.objs[gun as usize].flip, flip);
        let a = wrap_ang(g.phys.bodies[gun as usize].ang).abs();
        assert!(a < 0.5, "aims at {a}");
        assert!(FLOOR - chest(&g, 0).pos.y > g.folks[0].height * 0.85, "too heavy");
        g.activate(g.folks[0].part[CHEST], true);
        let mut shots = 0;
        for _ in 0..60 {
            g.step();
            shots += g.shots.iter().filter(|s| s.age < DT * 1.5).count();
        }
        assert!(shots >= 5, "fired {shots}");
        assert_eq!(g.folks[0].hp[HEAD], 1.0, "shot themselves");
    }
}

#[test]
fn a_saved_world_comes_back_the_same() {
    let mut g = arena();
    let a = put(&mut g, "pumpkin", 700.0, 1.0);
    let c = put(&mut g, "crate", 800.0, 0.0);
    let t = put(&mut g, "truck", 1200.0, 2.0);
    let gun = put(&mut g, "pistol", 700.0, 90.0);
    let hand = g.folks[0].part[FORE_R];
    g.give(gun, hand);
    let (p, q) = (pos(&g, c), pos(&g, t));
    g.tie(Tie::Rope, c, t, p, q, true);
    g.carve(c, v2(5.0, 5.0), 6.0, V2::ZERO);
    g.hurt(a, 0.3, p, true);
    run(&mut g, 1.0);
    let ids: Vec<Id> = g.ids().collect();
    let data = g.pack(&ids);
    let mut h = arena();
    let back = h.unpack(&data, V2::ZERO).expect("unreadable");
    assert_eq!(back.len(), ids.len());
    for (&i, &j) in ids.iter().zip(&back) {
        assert_eq!(g.objs[i as usize].kind, h.objs[j as usize].kind);
        assert!((pos(&g, i) - pos(&h, j)).len() < 0.01);
        assert!((g.phys.bodies[i as usize].mass - h.phys.bodies[j as usize].mass).abs() < 0.01 * g.phys.bodies[i as usize].mass, "{} changed weight", g.objs[i as usize].key());
        assert_eq!(*g.objs[i as usize].spr, *h.objs[j as usize].spr);
    }
    assert_eq!(g.links.len(), h.links.len());
    assert_eq!(h.folks.len(), 1);
    assert!((h.folks[0].hp[HEAD] - g.folks[0].hp[HEAD]).abs() < 1e-6);
    run(&mut h, 3.0);
    assert!((0..COUNT).all(|p| h.folks[0].has(p)), "the copy fell apart");
    assert!(FLOOR - chest(&h, 0).pos.y > h.folks[0].height * 0.8, "the copy fell over");
    // Damaged files are refused, not crashed on.
    let mut rng = Rng::new(5);
    for _ in 0..400 {
        let mut bad = data.clone();
        for _ in 0..1 + rng.below(4) {
            let k = rng.below(bad.len());
            bad[k] = rng.u32() as u8;
        }
        bad.truncate(1 + rng.below(bad.len()));
        let _ = arena().unpack(&bad, V2::ZERO);
        let _ = arena().restore(&bad);
    }
}

/// A blade in the ground stays there through a save, but a copy put down elsewhere is loose.
#[test]
fn a_blade_in_the_ground_is_remembered() {
    // Blades go into soil, but not into tiles.
    let mut g = arena_of(Skin::Soil);
    let knife = put(&mut g, "knife", 900.0, 60.0);
    // Point down, and thrown hard.
    let p = pos(&g, knife);
    g.phys.place(knife, p, std::f32::consts::FRAC_PI_2);
    g.phys.bodies[knife as usize].vel = v2(0.0, 900.0);
    run(&mut g, 1.0);
    let stuck = |g: &Game, id: Id| g.links.iter().any(|l| l.tie == Tie::Stab && l.b == id && g.objs[l.a as usize].kind == Kind::Land);
    assert!(stuck(&g, knife), "it bounced off the ground");
    let ids: Vec<Id> = g.ids().collect();
    let data = g.pack(&ids);
    let mut h = arena_of(Skin::Soil);
    let back = h.restore(&data).expect("unreadable");
    assert!(stuck(&h, back[0]), "it came loose in the file");
    run(&mut h, 2.0);
    assert!(stuck(&h, back[0]), "it fell out afterwards");
    assert!((pos(&h, back[0]) - pos(&g, knife)).len() < 1.0);
    let copy = h.unpack(&data, v2(200.0, -80.0)).expect("unreadable")[0];
    assert!(!stuck(&h, copy), "a copy in the air holds on to the ground");
}

/// Every single item: spawn both ways round, switch on, knock about, look for nonsense.
#[test]
fn nothing_blows_up_the_physics() {
    crate::jobs::par_for(catalog::own(), &|i| {
        for flip in [false, true] {
            let mut g = arena();
            // Liquids are no objects: nothing comes back for them.
            let id = g.spawn(i as u16, v2(700.0, FLOOR - 140.0), flip).first().copied().unwrap_or(NONE);
            let there = |g: &Game| id != NONE && g.objs[id as usize].real();
            run(&mut g, 1.0);
            if there(&g) {
                g.activate(id, true);
            }
            put(&mut g, "pumpkin", 730.0, 1.0);
            put(&mut g, "crate", 650.0, 60.0);
            run(&mut g, 4.0);
            if there(&g) {
                g.flip(id);
            }
            run(&mut g, 1.0);
        }
    });
}

/// A toddler at the controls.
#[test]
fn chaos() {
    crate::jobs::par_for(16, &|seed| {
        let mut g = Game::new(maps::map(seed % maps::own()));
        let mut rng = Rng::new(seed as u64 + 100);
        let home = g.map.start;
        for tick in 0..1500 {
            if tick % 6 == 0 {
                let ids: Vec<Id> = g.ids().collect();
                let at = home + v2(rng.sf() * 300.0, rng.sf() * 160.0 - 60.0);
                let any = |rng: &mut Rng| if ids.is_empty() { None } else { Some(ids[rng.below(ids.len())]) };
                match rng.below(20) {
                    0..=6 if ids.len() < 400 => {
                        g.spawn(rng.below(catalog::own()) as u16, at, rng.chance(0.5));
                    }
                    7 => any(&mut rng).into_iter().for_each(|i| g.activate(i, true)),
                    8 => any(&mut rng).into_iter().for_each(|i| g.flip(i)),
                    9 => {
                        if let Some(i) = any(&mut rng) {
                            let p = g.phys.bodies[i as usize].pos;
                            g.grab_at(i, p);
                        }
                    }
                    10 => g.let_go(),
                    11 | 12 => {
                        if let (Some(a), Some(b)) = (any(&mut rng), any(&mut rng)) {
                            let t = [Tie::Rope, Tie::Rod, Tie::Spring, Tie::Weld, Tie::Hinge, Tie::Wire][rng.below(6)];
                            let (p, q) = (g.phys.bodies[a as usize].pos, g.phys.bodies[b as usize].pos);
                            g.tie(t, a, b, p, q, false);
                        }
                    }
                    13 => {
                        let b = home + v2(rng.sf() * 300.0, rng.sf() * 100.0);
                        g.slice(at, b);
                    }
                    14 => {
                        any(&mut rng).map(|i| g.ignite(i));
                    }
                    15 => {
                        if let Some(i) = any(&mut rng) {
                            g.electrify(i, 1.0);
                            g.freeze(i, rng.chance(0.5));
                        }
                    }
                    16 => {
                        if let (Some(i), Some(h)) = (any(&mut rng), g.hand_near(at, 400.0)) {
                            g.give(i, h);
                        }
                    }
                    17 => any(&mut rng).into_iter().for_each(|i| g.kill_set(i)),
                    18 => {
                        let some: Vec<Id> = ids.iter().copied().filter(|_| rng.chance(0.2)).collect();
                        let data = g.pack(&some);
                        if ids.len() < 400 {
                            g.unpack(&data, v2(rng.sf() * 80.0, -60.0)).expect("own data unreadable");
                        }
                    }
                    _ => {
                        let brew = [Brew::Acid, Brew::Fizz, Brew::Graft, Brew::Zest, Brew::Nap, Brew::Frost][rng.below(6)];
                        any(&mut rng).into_iter().for_each(|i| g.inject(i, brew));
                    }
                }
                if let Some(m) = &mut g.grab {
                    m.target = at;
                    m.turn = rng.sf();
                }
            }
            g.step();
            if tick % 10 == 0 {
                sane(&g);
                consistent(&g);
            }
        }
    });
}

/// Internal bookkeeping still adds up.
fn consistent(g: &Game) {
    for l in &g.links {
        for e in [l.a, l.b] {
            assert!(e == NONE || g.phys.bodies[e as usize].alive, "{:?} hangs on a dead body", l.tie);
        }
        if l.tie != Tie::Wire {
            let j = &g.phys.joints[l.joint as usize];
            assert!(j.alive && j.gen == l.jgen, "{:?} without its joint", l.tie);
            assert!((j.a, j.b) == (l.a, l.b), "{:?} link {:?} but joint {:?}", l.tie, (l.a, l.b), (j.a, j.b));
        }
    }
    for (f, k) in g.folks.iter().enumerate() {
        for p in 0..COUNT {
            if k.here && k.part[p] != NONE {
                let o = &g.objs[k.part[p] as usize];
                assert!(o.real() && o.folk == f as u32 && o.part as usize == p, "folk {f} part {p} is something else");
            }
        }
    }
}

/// Building and wrecking things for hours must not make the world any bigger.
#[test]
fn slots_are_used_again() {
    let mut g = arena();
    let mut sizes = Vec::new();
    for round in 0..60 {
        let ids: Vec<Id> = ["pumpkin", "truck", "crate", "melon", "cart", "hay", "dynamite"].iter().enumerate().map(|(i, k)| put(&mut g, k, 200.0 + i as f32 * 240.0, 2.0)).collect();
        for w in ids.windows(2) {
            let (p, q) = (pos(&g, w[0]), pos(&g, w[1]));
            g.tie(if round % 2 == 0 { Tie::Rope } else { Tie::Wire }, w[0], w[1], p, q, true);
        }
        g.hurt(ids[0], 2.0, pos(&g, ids[0]), true);
        g.ignite(ids[5]);
        g.activate(ids[6], true);
        run(&mut g, if round % 6 == 0 { 5.0 } else { 0.2 });
        g.clear();
        run(&mut g, 0.05);
        assert_eq!(g.ids().count(), 0);
        sizes.push([g.phys.bodies.len(), g.phys.joints.len(), g.objs.len(), g.folks.len(), g.links.len()]);
    }
    for (k, (a, b)) in sizes[19].iter().zip(sizes[59]).enumerate() {
        assert!(b <= a + a / 4, "list {k} keeps growing: {a} after 20 rounds, {b} after 60");
    }
}

#[test]
#[ignore = "prints a list"]
fn print_sizes() {
    let mut s = String::new();
    for (i, it) in catalog::base().iter().enumerate() {
        let p = picture(i as u16);
        s += &format!("{} {}x{}  ", it.key, p.w, p.h);
    }
    println!("{s}");
}
