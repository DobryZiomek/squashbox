//! One little scene per promise, for everything that came with version 0.3.

use super::labels::*;
use super::*;
use crate::audio::Sfx;
use std::f32::consts::{FRAC_PI_2, PI};

fn beads(g: &Game, key: &str) -> usize {
    let k = liquid::find_liquid(key).unwrap();
    g.fluid.beads.iter().filter(|b| b.k == k).count()
}

fn count(g: &Game, key: &str) -> usize {
    g.ids().filter(|&i| obj(g, i).key() == key).count()
}

fn one(g: &Game, key: &str) -> Option<Id> {
    g.ids().find(|&i| obj(g, i).key() == key)
}

/// Is it still what it was? The pieces of a broken thing have no name.
fn there(g: &Game, id: Id, key: &str) -> bool {
    g.phys.bodies[id as usize].alive && obj(g, id).key() == key
}

/// Put a thing so that one point of its picture lies exactly at a place.
fn lay(g: &mut Game, key: &str, px: (f32, f32), at: V2, ang: f32) -> Id {
    let id = g.spawn(find(key).unwrap(), at, false)[0];
    g.phys.place(id, at, ang);
    let m = g.from_px(id, v2(px.0, px.1));
    g.phys.place(id, at + at - m, ang);
    id
}

/// Shots that left a barrel on this very tick.
fn fresh(g: &Game) -> Vec<V2> {
    g.shots.iter().filter(|s| s.age < DT * 1.5).map(|s| s.v).collect()
}

/// Pour a puddle between two walls that nothing gets through.
fn tub(g: &mut Game, key: &str, x: f32, wide: f32, n: usize) {
    for s in [-1.0, 1.0] {
        let w = g.spawn(find("girder").unwrap(), v2(x + s * (wide * 0.5 + 6.0), FLOOR - 40.0), false)[0];
        g.phys.place(w, v2(x + s * (wide * 0.5 + 6.0), FLOOR - 40.0), FRAC_PI_2);
        g.freeze(w, true);
    }
    let k = liquid::find_liquid(key).unwrap();
    for i in 0..n {
        let c = v2(x - wide * 0.5 + 8.0 + (i as f32 * 5.0) % (wide - 16.0), FLOOR - 8.0 - (i as f32 * 5.0 / (wide - 16.0)).floor() * 5.0);
        g.pour(k, c, V2::ZERO, 0.5, 1, 0);
    }
}

/// Hold a switch down.
fn power(g: &mut Game, id: Id) -> Id {
    let b = hang(g, "battery", v2(80.0, 200.0), 0.0);
    wire(g, b, id);
    b
}

// ---- in the hand ----------------------------------------------------------------------------

/// Nobody topples over just because they were given something from the stall.
#[test]
fn armed_folk_stay_on_their_feet() {
    let mut bad = Vec::new();
    // The strongest, the average and the lightest.
    for who in ["pumpkin", "calabash", "luffa"] {
        for (i, it) in catalog::base().iter().enumerate() {
            if !matches!(it.cat, Cat::Blades | Cat::Guns) || grip(it.key).is_none() {
                continue;
            }
            let mut g = guest(who);
            let hand = g.folks[0].part[FORE_R];
            let at = pos(&g, hand);
            let id = g.spawn(i as u16, at, false)[0];
            if !g.give(id, hand) {
                bad.push(format!("{who} can't hold the {}", it.key));
                continue;
            }
            let tall = FLOOR - part(&g, HEAD).y;
            run(&mut g, 2.5);
            let now = FLOOR - part(&g, HEAD).y;
            if now < tall * 0.8 {
                bad.push(format!("{who} with {}: {:.1} kg, head at {now:.0} of {tall:.0}", it.key, g.phys.bodies[id as usize].mass));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

// ---- blades ---------------------------------------------------------------------------------

#[test]
fn cleavers_take_things_off() {
    let mut g = guest("pumpkin");
    let arm = part(&g, FORE_L);
    let c = put(&mut g, "cleaver", 690.0, FLOOR - arm.y + 90.0);
    let p = arm - v2(6.0, 40.0);
    g.phys.place(c, p, 0.0);
    throw(&mut g, c, v2(0.0, 900.0));
    let n = g.folks[0].whole.count_ones();
    run(&mut g, 0.5);
    let f = &g.folks[0];
    assert!(f.whole.count_ones() < n || harm(&g, 0) > 0.8, "one chop did {:.2}", harm(&g, 0));
}

#[test]
fn sabres_draw_juice() {
    let mut g = guest("pumpkin");
    let y = part(&g, CHEST).y;
    let s = put(&mut g, "sabre", 650.0, FLOOR - y);
    g.phys.place(s, v2(664.0, y - 30.0), 0.6);
    throw(&mut g, s, v2(500.0, 420.0));
    run(&mut g, 0.3);
    assert!(g.folks[0].leak.iter().sum::<f32>() > 0.02, "not a drop");
}

#[test]
fn spears_run_folk_through() {
    let mut g = guest("pumpkin");
    let y = part(&g, CHEST).y;
    let s = put(&mut g, "spear", 620.0, FLOOR - y);
    throw(&mut g, s, v2(700.0, 0.0));
    run(&mut g, 0.4);
    assert!(g.links.iter().any(|l| l.tie == Tie::Stab && l.b == s), "no spear in anybody");
}

#[test]
fn battle_axes_cut_either_way_round() {
    for ang in [0.0, PI] {
        let mut g = guest("pumpkin");
        let y = part(&g, CHEST).y;
        let a = put(&mut g, "battleaxe", 640.0, FLOOR - y);
        // Edge first from the side, once with each of its two edges.
        g.phys.place(a, v2(640.0, y + if ang == 0.0 { 10.0 } else { -10.0 }), -FRAC_PI_2 + ang);
        let n = flesh(&g, 0);
        throw(&mut g, a, v2(620.0, 0.0));
        run(&mut g, 0.25);
        assert!(harm(&g, 0) > 0.25, "{ang}: harm {:.2}, {} of {n} px", harm(&g, 0), flesh(&g, 0));
    }
}

/// The same blow with both, on the same stone.
#[test]
fn pickaxes_crack_stone_that_sledgehammers_only_tickle() {
    let mut left = Vec::new();
    for key in ["sledge", "pickaxe"] {
        let mut g = arena();
        let b = put(&mut g, "boulder", 700.0, 0.0);
        run(&mut g, 0.4);
        let top = g.phys.body_aabb(b).lo.y;
        // Head first, with the handle lying flat.
        let t = lay(&mut g, key, if key == "pickaxe" { (35.5, 29.5) } else { (40.0, 20.0) }, v2(700.0, top - 12.0), 0.0);
        throw(&mut g, t, v2(0.0, 520.0));
        let full = obj(&g, b).count;
        run(&mut g, 0.5);
        left.push(if there(&g, b, "boulder") { obj(&g, b).count as f32 / full as f32 } else { 0.0 });
    }
    assert!(left[0] > 0.9 && left[1] < 0.8, "left of the boulder: {left:?}");
}

#[test]
fn crowbars_undo_things() {
    let mut g = arena();
    let a = put(&mut g, "crate", 700.0, 0.0);
    let b = put(&mut g, "crate", 700.0, 33.0);
    weld(&mut g, a, b);
    let c = put(&mut g, "crowbar", 560.0, 50.0);
    throw(&mut g, c, v2(420.0, -40.0));
    run(&mut g, 0.7);
    assert!(g.links.is_empty(), "still welded");
}

#[test]
fn wrenches_switch_machines() {
    let mut g = arena();
    let m = put(&mut g, "blower", 700.0, 0.0);
    run(&mut g, 0.3);
    let w = put(&mut g, "wrench", 700.0, 90.0);
    throw(&mut g, w, v2(0.0, 260.0));
    assert!(until(&mut g, 1.0, |g| obj(g, m).on).is_some(), "the blower stays off");
}

#[test]
fn spiked_bats_leave_leaks() {
    let mut leaks = Vec::new();
    for key in ["bat", "spikebat", "flail_ball"] {
        let mut g = guest("pumpkin");
        let y = part(&g, CHEST).y;
        let b = put(&mut g, key, 650.0, FLOOR - y);
        g.phys.place(b, v2(660.0, y), FRAC_PI_2);
        throw(&mut g, b, v2(330.0, 0.0));
        run(&mut g, 0.2);
        leaks.push(g.folks[0].leak.iter().sum::<f32>());
    }
    assert!(leaks[0] < 0.01 && leaks[1] > 0.03 && leaks[2] > 0.03, "{leaks:?}");
}

#[test]
fn flails_come_with_a_ball_that_follows() {
    let mut g = arena();
    let h = put(&mut g, "flail", 600.0, 200.0);
    let b = one(&g, "flail_ball").expect("no ball");
    let p = pos(&g, h);
    g.grab_at(h, p);
    g.grab.as_mut().unwrap().target = p + v2(420.0, 0.0);
    run(&mut g, 1.6);
    assert!((pos(&g, h) - pos(&g, b)).len() < 70.0 && pos(&g, b).x > 900.0, "ball at {:?}", pos(&g, b));
    run(&mut g, 4.0);
    assert!(pos(&g, b).y > pos(&g, h).y + 15.0, "it doesn't hang: ball {:?}, handle {:?}", pos(&g, b), pos(&g, h));
}

#[test]
fn throwing_stars_land_point_first_however_they_are_thrown() {
    let mut stuck = 0;
    for k in 0..12 {
        let mut g = arena();
        let w = put(&mut g, "crate", 800.0, 0.0);
        g.freeze(w, true);
        let s = put(&mut g, "star", 700.0, 8.0);
        let p = pos(&g, s);
        g.phys.place(s, p, k as f32 * 0.52);
        g.phys.bodies[s as usize].w = k as f32 * 3.0 - 16.0;
        throw(&mut g, s, v2(700.0, -20.0));
        run(&mut g, 0.4);
        stuck += g.links.iter().any(|l| l.tie == Tie::Stab && l.b == s) as i32;
    }
    assert!(stuck >= 11, "only {stuck} of 12 stuck");
}

#[test]
fn boomerangs_come_back() {
    let mut g = arena();
    let b = put(&mut g, "boomerang", 700.0, 300.0);
    let from = pos(&g, b);
    throw(&mut g, b, v2(520.0, -60.0));
    let (mut far, mut back) = (0.0f32, f32::MAX);
    for _ in 0..150 {
        g.step();
        sane(&g);
        far = far.max(pos(&g, b).x - from.x);
        if far > 200.0 {
            back = back.min((pos(&g, b) - from).len());
        }
    }
    assert!(far > 200.0 && back < 90.0, "flew {far:.0} px and came back to within {back:.0}");
    // Dropped, it is only a piece of wood.
    let mut g = arena();
    let b = put(&mut g, "boomerang", 700.0, 60.0);
    run(&mut g, 4.0);
    assert!((pos(&g, b).x - 700.0).abs() < 25.0 && !g.phys.bodies[b as usize].awake, "it went to {:?}", pos(&g, b));
}

#[test]
fn drills_go_through_stone_and_steel() {
    for key in ["slab", "sheet"] {
        let mut g = arena();
        let w = hang(&mut g, key, v2(760.0, 900.0), FRAC_PI_2);
        g.step();
        let edge = g.phys.body_aabb(w).lo.x;
        let y = pos(&g, w).y;
        let d = lay(&mut g, "drill", (49.0, 5.5), v2(edge - 0.5, y + 2.0), 0.0);
        let n = obj(&g, w).count;
        let p = pos(&g, d);
        g.grab_at(d, p);
        g.brace();
        run(&mut g, 0.3);
        assert_eq!(obj(&g, w).count, n, "{key}: it drills without being switched on");
        g.activate(d, true);
        for k in 0..240 {
            g.grab.as_mut().unwrap().target = p + v2(k as f32 * 0.12, 0.0);
            g.step();
            sane(&g);
        }
        // Look through the hole.
        let far = g.phys.body_aabb(w).hi.x + 4.0;
        let open = (-3..=3).any(|k| (0..60).all(|x| !g.has_near(w, v2(edge - 2.0 + x as f32 / 60.0 * (far - edge), y + 2.0 + k as f32), 0)));
        assert!(open, "{key}: only {} px gone", n - obj(&g, w).count);
    }
}

#[test]
fn zap_sticks_jolt() {
    let mut g = guest("pumpkin");
    let y = part(&g, CHEST).y;
    let edge = g.phys.body_aabb(g.folks[0].part[CHEST]).lo.x;
    let z = lay(&mut g, "zapstick", (43.0, 3.5), v2(edge - 0.5, y), 0.0);
    g.freeze(z, true);
    run(&mut g, 0.2);
    assert!(g.folks[0].jolt <= 0.0, "it was off");
    g.activate(z, true);
    assert!(until(&mut g, 0.5, |g| g.folks[0].jolt > 0.0).is_some(), "nothing happened");
}

#[test]
fn branding_irons_glow_and_burn() {
    let mut g = guest("pumpkin");
    let y = part(&g, CHEST).y;
    let edge = g.phys.body_aabb(g.folks[0].part[CHEST]).lo.x;
    let z = lay(&mut g, "brand", (48.0, 6.5), v2(edge - 0.5, y), 0.0);
    g.freeze(z, true);
    run(&mut g, 0.3);
    let t = obj(&g, g.folks[0].part[CHEST]).temp;
    assert!(t < 25.0);
    g.activate(z, true);
    run(&mut g, 3.0);
    let c = g.folks[0].part[CHEST];
    assert!(harm(&g, 0) > 0.02 || obj(&g, c).temp > 60.0, "{:.2}, {} degrees", harm(&g, 0), obj(&g, c).temp);
}

// ---- guns -----------------------------------------------------------------------------------

/// Fire a pinned gun for a while at nobody. Returns how many shots left it and how wide they went.
fn volley(key: &str, seconds: f32) -> (usize, f32) {
    let mut g = arena();
    let id = aim(&mut g, key, 400.0, 500.0);
    g.activate(id, true);
    let (mut n, mut wide) = (0, 0.0f32);
    for _ in 0..(seconds * 60.0) as usize {
        g.step();
        for v in fresh(&g) {
            n += 1;
            wide = wide.max((v.y / v.x).abs());
        }
    }
    (n, wide)
}

#[test]
fn guns_fire_the_way_their_labels_say() {
    assert_eq!(volley("pistol", 0.4).0, 1);
    assert_eq!(volley("pocket", 0.4).0, 1);
    assert_eq!(volley("burst", 0.5).0, 3, "three peas a pull");
    assert_eq!(volley("musket", 2.0).0, 1, "a musket has to be loaded again");
    let (n, wide) = volley("sawnoff", 0.4);
    assert_eq!(n, 12);
    assert!(wide > 0.1 && wide > volley("shotgun", 0.4).1, "they agree too much: {wide}");
    assert!(volley("autopistol", 1.0).0 >= 18);
    assert!(volley("chopper", 1.0).0 >= 11);
    assert!(volley("combine", 1.0).0 >= 35);
    // Pull after pull.
    let mut g = arena();
    let id = aim(&mut g, "burst", 400.0, 500.0);
    let mut n = 0;
    for k in 0..120 {
        if k % 40 == 0 {
            g.activate(id, true);
            g.activate(id, false);
            g.activate(id, true);
        }
        g.step();
        n += fresh(&g).len();
    }
    assert_eq!(n, 9);
}

#[test]
fn muskets_smoke() {
    let smoke = |key: &str| {
        let mut g = arena();
        let id = aim(&mut g, key, 400.0, 500.0);
        g.activate(id, true);
        run(&mut g, 0.05);
        g.bits.iter().filter(|b| b.k == fx::BitK::Smoke).count()
    };
    assert!(smoke("musket") > smoke("rifle") + 8, "{} against {}", smoke("musket"), smoke("rifle"));
}

#[test]
fn big_crow_goes_through_a_truck() {
    let mut g = arena();
    let t = put(&mut g, "truck", 900.0, 2.0);
    run(&mut g, 0.5);
    // Through the doors, not along the frame.
    let y = g.phys.body_aabb(t).lo.y + 22.0;
    let id = aim(&mut g, "bigcrow", 500.0, y);
    put(&mut g, "melon", 1100.0, 1.0);
    run(&mut g, 0.3);
    let n = flesh(&g, 0);
    g.activate(id, true);
    run(&mut g, 0.2);
    assert!(harm(&g, 0) > 0.05 || flesh(&g, 0) < n, "whoever stood behind the truck is fine: {:?}", g.shots);
}

#[test]
fn rail_guns_charge_and_then_nothing_stops_them() {
    let mut g = arena();
    let id = aim(&mut g, "railgun", 300.0, FLOOR - 45.0);
    let mut wall = Vec::new();
    for (i, k) in ["girder", "armour", "brickwall", "safe", "sheet"].into_iter().enumerate() {
        let w = put(&mut g, k, 500.0 + i as f32 * 90.0, 0.0);
        if k == "girder" || k == "sheet" {
            g.phys.place(w, v2(500.0 + i as f32 * 90.0, FLOOR - 50.0), FRAC_PI_2);
        }
        g.freeze(w, true);
        wall.push(w);
    }
    put(&mut g, "melon", 1050.0, 1.0);
    run(&mut g, 0.3);
    g.activate(id, true);
    g.step();
    g.activate(id, false);
    run(&mut g, 0.5);
    assert!(harm(&g, 0) < 0.01 && g.shots.is_empty(), "it didn't charge");
    run(&mut g, 0.5);
    assert!(harm(&g, 0) > 0.5, "only {:.2} behind five walls", harm(&g, 0));
}

#[test]
fn slingshots_break_windows_and_nothing_else() {
    let mut g = arena();
    let w = put(&mut g, "pane", 800.0, 0.0);
    let f = put(&mut g, "window", 1100.0, 0.0);
    g.freeze(w, true);
    g.freeze(f, true);
    run(&mut g, 0.1);
    let (n, m) = (obj(&g, w).count, obj(&g, f).count);
    for id in [w, f] {
        let (x, y) = (g.phys.body_aabb(id).lo.x, pos(&g, id).y);
        let s = aim(&mut g, "slingshot", x - 90.0, y - 14.0);
        g.activate(s, true);
        run(&mut g, 0.8);
    }
    assert!(!there(&g, w, "pane") || obj(&g, w).count < n, "the pane is whole");
    assert!(there(&g, f, "window") && obj(&g, f).count < m * 9 / 10, "the window lost {} of {m} px", m - obj(&g, f).count);
    let mut g = guest("pumpkin");
    let y = part(&g, CHEST).y;
    let s = aim(&mut g, "slingshot", 500.0, y - 8.0);
    g.activate(s, true);
    run(&mut g, 0.8);
    assert!(harm(&g, 0) < 0.35, "a pebble did {:.2}", harm(&g, 0));
}

#[test]
fn popcorn_is_harmless_and_everywhere() {
    let mut g = guest("pumpkin");
    let y = part(&g, CHEST).y;
    let s = aim(&mut g, "popper", 560.0, y);
    g.activate(s, true);
    run(&mut g, 3.0);
    assert!(count(&g, "popcorn") > 30, "{} pieces", count(&g, "popcorn"));
    assert!(harm(&g, 0) < 0.02, "popcorn did {:.3}", harm(&g, 0));
    g.activate(s, false);
    run(&mut g, 13.0);
    assert_eq!(count(&g, "popcorn"), 0, "somebody has to sweep it up");
}

#[test]
fn launchers_throw_things_that_are_lit() {
    let mut g = arena();
    let s = aim(&mut g, "pinelauncher", 400.0, 700.0);
    g.activate(s, true);
    run(&mut g, 0.3);
    let p = one(&g, "pinecone").expect("no pinecone");
    assert!(obj(&g, p).on && pos(&g, p).x > 520.0, "{:?}", pos(&g, p));
    assert!(until(&mut g, 2.5, |g| heard(g, Sfx::Boom) || heard(g, Sfx::BigBoom)).is_some(), "a dud");

    let mut g = arena();
    let c = put(&mut g, "crate", 700.0, 0.0);
    g.freeze(c, true);
    let s = aim(&mut g, "flaregun", 600.0, FLOOR - 16.0);
    g.activate(s, true);
    run(&mut g, 1.0);
    let f = one(&g, "flareshell").expect("no flare");
    assert!(g.links.iter().any(|l| l.b == f), "it doesn't stick");
    run(&mut g, 4.0);
    assert!(!there(&g, c, "crate") || obj(&g, c).fire > 0.0, "it doesn't burn: {} degrees, {} away", obj(&g, c).temp, (pos(&g, c) - pos(&g, f)).len());
    run(&mut g, 12.0);
    assert_eq!(count(&g, "flareshell"), 0, "it burns for ever");
}

#[test]
fn harpoons_stay_on_the_line() {
    let mut g = guest("pumpkin");
    let y = part(&g, CHEST).y;
    let h = aim(&mut g, "harpoon", 480.0, y);
    g.activate(h, true);
    g.activate(h, false);
    g.activate(h, true);
    run(&mut g, 0.6);
    let b = one(&g, "harpoon_bolt").expect("no bolt");
    assert!(g.links.iter().any(|l| l.tie == Tie::Stab && l.b == b), "it bounced off");
    // Pull.
    let x = part(&g, CHEST).x;
    g.freeze(h, false);
    let p = pos(&g, h);
    g.grab_at(h, p);
    for k in 0..90 {
        g.grab.as_mut().unwrap().target = p - v2(k as f32 * 3.0, 0.0);
        g.step();
        sane(&g);
    }
    assert!(part(&g, CHEST).x < x - 60.0, "nobody came along: {} from {x}", part(&g, CHEST).x);
    // A second bolt cuts the first line.
    g.activate(h, true);
    run(&mut g, 0.5);
    assert!(g.links.iter().filter(|l| l.tie == Tie::Rope).count() <= 1);
}

#[test]
fn soakers_squirt_whatever_they_are_filled_with() {
    let mut g = arena();
    let s = aim(&mut g, "soaker", 500.0, 800.0);
    g.activate(s, true);
    run(&mut g, 1.0);
    assert!(beads(&g, "water") > 60, "{} beads", beads(&g, "water"));
    let far = g.fluid.beads.iter().map(|b| b.p.x).fold(0.0, f32::max);
    assert!(far > 650.0, "it only dribbles: {far:.0}");
    g.objs[s as usize].fill = liquid::find_liquid("slime").unwrap();
    run(&mut g, 0.5);
    assert!(beads(&g, "slime") > 20);
}

#[test]
fn air_cannons_knock_over_and_break_nothing() {
    let mut g = guest("pumpkin");
    let c = put(&mut g, "box", 760.0, 0.0);
    let w = put(&mut g, "chair", 820.0, 0.0);
    run(&mut g, 0.3);
    let y = part(&g, CHEST).y;
    let s = aim(&mut g, "aircannon", 660.0, y);
    let all = g.ids().count();
    let x = [pos(&g, c).x, pos(&g, w).x, part(&g, CHEST).x];
    g.activate(s, true);
    let mut low = f32::MAX;
    for _ in 0..90 {
        g.step();
        sane(&g);
        low = low.min(FLOOR - part(&g, HEAD).y);
    }
    assert!(pos(&g, c).x > x[0] + 30.0 && part(&g, CHEST).x > x[2] + 15.0, "nothing moved");
    assert!(low < 60.0, "still standing: {low}");
    assert!(g.ids().count() == all && harm(&g, 0) < 0.35, "something broke: {} of {all}, {:.2}", g.ids().count(), harm(&g, 0));
}

#[test]
fn cannons_roll_and_kick() {
    let mut g = arena();
    let c = put(&mut g, "cannon", 700.0, 2.0);
    run(&mut g, 0.8);
    let x = pos(&g, c).x;
    let wall = put(&mut g, "crate", 1100.0, 0.0);
    g.activate(c, true);
    run(&mut g, 1.2);
    assert_eq!(count(&g, "cannonball"), 1);
    assert!(pos(&g, c).x < x - 15.0, "no kick: {:.0}", pos(&g, c).x - x);
    assert!(!there(&g, wall, "crate") || pos(&g, wall).x > 1110.0, "the ball stopped at a crate");
}

#[test]
fn turrets_shoot_who_they_see() {
    let mut g = guest("pumpkin");
    let t = put(&mut g, "turret", 420.0, 0.0);
    run(&mut g, 0.6);
    assert!(harm(&g, 0) < 0.01, "it shoots while it is off");
    g.activate(t, true);
    run(&mut g, 2.0);
    assert!(harm(&g, 0) > 0.3, "it missed: {:.2}", harm(&g, 0));

    // Not through walls, and not through smoke.
    for cover in ["wall", "smoke"] {
        let mut g = guest("pumpkin");
        let t = put(&mut g, "turret", 420.0, 0.0);
        if cover == "wall" {
            let w = put(&mut g, "armour", 560.0, 0.0);
            g.freeze(w, true);
        } else {
            let s = put(&mut g, "smokepot", 560.0, 0.0);
            run(&mut g, 0.3);
            g.activate(s, true);
        }
        run(&mut g, 0.5);
        g.activate(t, true);
        run(&mut g, 2.0);
        assert!(harm(&g, 0) < 0.05, "{cover}: {:.2}", harm(&g, 0));
    }
}

// ---- booms ----------------------------------------------------------------------------------

#[test]
fn nitro_bottles_want_to_be_put_down_gently() {
    let mut g = arena();
    let b = put(&mut g, "nitrobottle", 700.0, 3.0);
    run(&mut g, 2.0);
    assert!(there(&g, b, "nitrobottle"), "it went off by itself");
    let mut g = arena();
    put(&mut g, "nitrobottle", 700.0, 240.0);
    assert!(until(&mut g, 2.0, |g| heard(g, Sfx::Boom) || heard(g, Sfx::BigBoom)).is_some(), "it can be dropped");
}

#[test]
fn fire_bottles_need_a_light() {
    for lit in [false, true] {
        let mut g = arena();
        let c = put(&mut g, "crate", 700.0, 0.0);
        run(&mut g, 0.2);
        let b = put(&mut g, "firebottle", 700.0, 260.0);
        if lit {
            g.activate(b, true);
            assert!(obj(&g, b).on);
        }
        run(&mut g, 1.5);
        assert!(!there(&g, b, "firebottle"), "the bottle is whole");
        assert!(beads(&g, "oil") > 5 || lit, "nothing came out");
        run(&mut g, 2.5);
        let burns = !there(&g, c, "crate") || obj(&g, c).fire > 0.0;
        assert_eq!(burns, lit);
    }
}

#[test]
fn pomegranates_burst_twice() {
    let mut g = arena();
    let p = put(&mut g, "pomegranate", 900.0, 0.0);
    g.activate(p, true);
    let first = until(&mut g, 4.0, |g| heard(g, Sfx::Boom)).expect("a dud");
    assert_eq!(count(&g, "pomseed"), 8);
    let mut bangs = 0;
    for _ in 0..180 {
        g.noises.clear();
        g.step();
        sane(&g);
        bangs += g.noises.iter().filter(|n| n.s == Sfx::Boom).count();
    }
    assert!((2.4..2.7).contains(&first) && bangs >= 5 && count(&g, "pomseed") == 0, "{first}, then {bangs}");
}

#[test]
fn burr_bombs_stick_and_give_two_seconds() {
    let mut g = arena();
    let c = put(&mut g, "crate", 800.0, 0.0);
    g.freeze(c, true);
    let b = put(&mut g, "sticky", 700.0, 12.0);
    throw(&mut g, b, v2(420.0, -30.0));
    run(&mut g, 0.7);
    assert!(g.links.iter().any(|l| l.b == b && l.a == c), "it fell off");
    run(&mut g, 2.0);
    assert!(there(&g, b, "sticky"), "nobody pressed it");
    g.activate(b, true);
    let t = until(&mut g, 3.0, |g| heard(g, Sfx::Boom)).expect("a dud");
    assert!((1.9..2.1).contains(&t), "after {t}");
}

#[test]
fn gas_bottles_fly_and_blow_up() {
    let mut g = arena();
    let b = put(&mut g, "gasbottle", 700.0, 0.0);
    run(&mut g, 0.4);
    let y = pos(&g, b).y;
    let p = aim(&mut g, "pistol", 600.0, y);
    g.activate(p, true);
    run(&mut g, 0.8);
    assert!(there(&g, b, "gasbottle") && (pos(&g, b) - v2(700.0, y)).len() > 120.0, "it stays at {:?}", pos(&g, b));
    run(&mut g, 6.0);
    assert!(!obj(&g, b).on && !obj(&g, b).live(), "it never runs out");

    let mut g = arena();
    let b = put(&mut g, "gasbottle", 700.0, 0.0);
    let h = put(&mut g, "hay", 740.0, 0.0);
    run(&mut g, 0.3);
    g.ignite(h);
    assert!(until(&mut g, 25.0, |g| heard(g, Sfx::BigBoom)).is_some(), "fire doesn't bother it");
    assert!(!there(&g, b, "gasbottle"));
}

#[test]
fn smoke_pots_last_fifteen_seconds() {
    let mut g = arena();
    let s = put(&mut g, "smokepot", 700.0, 0.0);
    g.activate(s, true);
    run(&mut g, 14.0);
    assert!(obj(&g, s).on && g.bits.iter().filter(|b| b.k == fx::BitK::Smoke).count() > 150);
    run(&mut g, 2.0);
    assert!(!obj(&g, s).on);
}

#[test]
fn blackouts_stop_machines_for_ten_seconds() {
    let mut g = arena();
    let near = put(&mut g, "motor", 800.0, 0.0);
    let far = put(&mut g, "motor", 1700.0, 0.0);
    let gun = put(&mut g, "rifle", 860.0, 0.0);
    for m in [near, far] {
        g.activate(m, true);
    }
    let b = put(&mut g, "blackout", 700.0, 0.0);
    run(&mut g, 0.3);
    g.activate(b, true);
    run(&mut g, 2.0);
    assert!(!obj(&g, near).live() && obj(&g, far).live() && obj(&g, near).on);
    assert!(obj(&g, gun).dead <= 0.0 || !electric(&obj(&g, gun).act()), "powder needs no plug");
    run(&mut g, 7.0);
    assert!(!obj(&g, near).live());
    // A fuse of a second and a half, and then ten.
    run(&mut g, 3.0);
    assert!(obj(&g, near).live(), "it never came back");
}

#[test]
fn splash_bombs_splash() {
    for (bomb, what) in [("lavabomb", "lava"), ("gluebomb", "glue")] {
        let mut g = arena();
        let b = put(&mut g, bomb, 900.0, 0.0);
        g.activate(b, true);
        run(&mut g, 2.6);
        let x: Vec<f32> = g.fluid.beads.iter().map(|b| b.p.x).collect();
        let (lo, hi) = x.iter().fold((f32::MAX, 0.0f32), |s, &x| (s.0.min(x), s.1.max(x)));
        assert!(beads(&g, what) > 25 && hi - lo > 130.0, "{bomb}: {} beads over {:.0} px", beads(&g, what), hi - lo);
    }
    // Nobody goes anywhere.
    let mut g = guest("pumpkin");
    let b = put(&mut g, "gluebomb", 740.0, 0.0);
    g.activate(b, true);
    run(&mut g, 4.0);
    assert!(g.links.iter().any(|l| l.tie == Tie::Bond), "nobody is stuck");
    assert!((chest(&g, 0).pos.x - 700.0).abs() < 90.0, "somebody went a long way: {:?}", chest(&g, 0).pos);
}

// ---- machines -------------------------------------------------------------------------------

#[test]
fn taps_run_and_drains_swallow() {
    let mut g = arena();
    let t = hang(&mut g, "tap", v2(700.0, 900.0), 0.0);
    g.activate(t, true);
    run(&mut g, 1.0);
    let n = beads(&g, "water");
    assert!(n > 30, "{n} beads");
    g.activate(t, false);
    g.activate(t, true);
    g.objs[t as usize].fill = 6;
    run(&mut g, 0.6);
    assert_eq!(beads(&g, "lava"), 0, "switched off");

    let mut g = arena();
    put(&mut g, "drain", 700.0, 0.0);
    tub(&mut g, "milk", 700.0, 70.0, 120);
    run(&mut g, 6.0);
    assert!(beads(&g, "milk") < 40, "{} beads left", beads(&g, "milk"));
}

#[test]
fn pumps_move_liquid_from_behind_to_the_front() {
    let mut g = arena();
    tub(&mut g, "juice", 620.0, 90.0, 260);
    run(&mut g, 0.5);
    let p = hang(&mut g, "pump", v2(668.0, FLOOR - 42.0), 0.0);
    // The wall of the tub is in the way of the pump, so put it through.
    g.step();
    let before = beads(&g, "juice");
    g.activate(p, true);
    run(&mut g, 4.0);
    let right = g.fluid.beads.iter().filter(|b| b.p.x > 700.0).count();
    assert!(right > 40, "only {right} of {before} came out in front");
    assert!(beads(&g, "juice") <= before, "it makes juice out of nothing");
}

#[test]
fn sprinklers_rain_all_around() {
    let mut g = arena();
    let s = put(&mut g, "sprinkler", 900.0, 0.0);
    g.activate(s, true);
    run(&mut g, 4.0);
    let (l, r) = (g.fluid.beads.iter().filter(|b| b.p.x < 860.0).count(), g.fluid.beads.iter().filter(|b| b.p.x > 940.0).count());
    assert!(l > 15 && r > 15, "{l} left, {r} right");
}

/// Shoes that nobody takes off again.
/// Things lie as deep in the water as their weight says, whatever their shape.
#[test]
fn things_float_as_deep_as_they_should() {
    let mut bad = Vec::new();
    for key in ["duck", "ball", "float", "crate", "plank", "barrel", "log"] {
        let mut g = arena();
        tub(&mut g, "water", 700.0, 300.0, 1300);
        run(&mut g, 1.0);
        let id = g.spawn(find(key).unwrap(), v2(700.0, FLOOR - 130.0), false)[0];
        run(&mut g, 5.0);
        // How many pixels too deep it lies, over two seconds.
        let area: f32 = g.phys.body_shapes(id).map(|s| s.poly.mass(1.0).mass).sum();
        let right = g.phys.bodies[id as usize].mass / area / 0.0357;
        let mut offs = Vec::new();
        for _ in 0..24 {
            run(&mut g, 0.0834);
            let (x, reach) = (pos(&g, id).x, g.phys.bodies[id as usize].reach);
            let tops: Vec<f32> = (0..26)
                .map(|k| 570.0 + k as f32 * 10.5)
                .filter(|at| (at - x).abs() > reach + 6.0)
                .map(|at| g.fluid.beads.iter().filter(|q| (q.p.x - at).abs() < 5.3).map(|q| q.p.y).fold(FLOOR, f32::min) - 2.0)
                .collect();
            let top = tops.iter().sum::<f32>() / tops.len() as f32;
            let bb = g.phys.body_aabb(id);
            let points = (0..900).map(|k| v2(lerp(bb.lo.x, bb.hi.x, (k % 30) as f32 / 29.0), lerp(bb.lo.y, bb.hi.y, (k / 30) as f32 / 29.0)));
            let there: Vec<V2> = points.filter(|&p| g.phys.solid_by(p) == Some(id)).collect();
            let share = there.iter().filter(|p| p.y > top).count() as f32 / there.len() as f32;
            offs.push((share - right) * area / bb.size().x);
        }
        let off = offs.iter().sum::<f32>() / 24.0;
        let bobs = offs.iter().fold(0.0f32, |a, o| a.max((o - off).abs()));
        let b = &g.phys.bodies[id as usize];
        println!("{key}: {:.0}% as heavy as water, lies {off:.1} px too deep, bobs {bobs:.1} px, tilt {:.2}, awake {}", right * 100.0, b.ang, b.awake);
        if off.abs() > 2.0 || bobs > 5.0 || (key == "float" && b.ang.abs() > 0.3) {
            bad.push(format!("{key}: {off:.1} px too deep, bobs {bobs:.1} px, tilt {:.2}", b.ang));
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}
#[test]
fn feet_in_cement_stay_there() {
    for (seconds, free) in [(1.0, true), (14.0, false)] {
        let mut g = guest("pumpkin");
        tub(&mut g, "cement", 700.0, 70.0, 160);
        run(&mut g, seconds);
        // The tub goes, the cement stays.
        for w in g.ids().filter(|&i| obj(&g, i).key() == "girder").collect::<Vec<_>>() {
            g.kill(w);
        }
        let x = chest(&g, 0).pos.x;
        g.folks[0].order = Order::Walk(1);
        run(&mut g, 5.0);
        let far = chest(&g, 0).pos.x - x;
        println!("after {seconds} s they get {far:.0} px far");
        assert_eq!(far > 20.0, free, "after {seconds} s they got {far} px far");
    }
}

#[test]
fn mixers_pour_cement() {
    let mut g = arena();
    let m = put(&mut g, "mixer", 700.0, 0.0);
    g.activate(m, true);
    run(&mut g, 1.0);
    assert!(beads(&g, "cement") > 25);
}

#[test]
fn servos_swing_a_quarter_and_back() {
    let mut g = arena();
    let s = hang(&mut g, "servo", v2(700.0, 700.0), 0.0);
    let arm = one(&g, "servo_arm").unwrap();
    run(&mut g, 0.5);
    let a0 = g.phys.bodies[arm as usize].ang;
    let c = put(&mut g, "smallcrate", 900.0, 0.0);
    let _ = c;
    g.activate(s, true);
    run(&mut g, 1.5);
    let a1 = g.phys.bodies[arm as usize].ang;
    assert!((a0 - a1 - FRAC_PI_2).abs() < 0.12, "{a0} to {a1}");
    g.activate(s, true);
    run(&mut g, 1.5);
    assert!((g.phys.bodies[arm as usize].ang - a0).abs() < 0.12);
}

#[test]
fn winches_reel_in_and_flipped_ones_let_out() {
    for flip in [false, true] {
        let mut g = arena();
        let w = g.spawn(find("winch").unwrap(), v2(700.0, 500.0), flip)[0];
        g.freeze(w, true);
        let c = g.spawn(find("crate").unwrap(), v2(700.0, 700.0), false)[0];
        let (a, b) = (v2(700.0, 500.0), v2(700.0, 690.0));
        assert!(g.tie(Tie::Rope, w, c, a, b, true));
        run(&mut g, 1.0);
        let y = pos(&g, c).y;
        g.activate(w, true);
        run(&mut g, 1.2);
        let went = pos(&g, c).y - y;
        assert!(if flip { went > 50.0 } else { went < -50.0 }, "flip {flip}: moved {went:.0}");
    }
}

#[test]
fn rotors_lift_what_is_built_under_them() {
    let mut g = arena();
    let c = put(&mut g, "crate", 900.0, 0.0);
    let r = put(&mut g, "rotor", 900.0, 32.0);
    weld(&mut g, c, r);
    run(&mut g, 0.4);
    let y = pos(&g, c).y;
    g.activate(r, true);
    run(&mut g, 3.5);
    let up = y - pos(&g, c).y;
    assert!(up > 120.0, "rose {up:.0}");
    assert!(g.phys.bodies[c as usize].ang.abs() < 0.5, "it tipped over: {}", g.phys.bodies[c as usize].ang);
}

#[test]
fn hover_pads_float_and_carry() {
    for load in [None, Some("melon"), Some("safe")] {
        let mut g = arena();
        let h = put(&mut g, "hoverpad", 900.0, 0.0);
        run(&mut g, 0.2);
        if let Some(k) = load {
            let c = put(&mut g, if k == "melon" { "crate" } else { k }, 900.0, 13.0);
            weld(&mut g, h, c);
        }
        run(&mut g, 0.4);
        g.activate(h, true);
        run(&mut g, 2.5);
        let mut span = (f32::MAX, 0.0f32);
        for _ in 0..60 {
            g.step();
            sane(&g);
            let up = FLOOR - pos(&g, h).y;
            span = (span.0.min(up), span.1.max(up));
        }
        assert!(span.0 > 22.0 && span.1 < 95.0, "{load:?}: between {:.0} and {:.0} px up", span.0, span.1);
    }
    // Loose cargo counts, too.
    let mut g = arena();
    let h = put(&mut g, "hoverpad", 900.0, 0.0);
    run(&mut g, 0.2);
    put(&mut g, "crate", 900.0, 13.0);
    g.activate(h, true);
    run(&mut g, 2.5);
    let up = FLOOR - pos(&g, h).y;
    assert!((22.0..95.0).contains(&up), "{up:.0} px up with a loose crate");
}

#[test]
fn levitators_lift_gently() {
    let mut g = arena();
    let l = put(&mut g, "levitator", 700.0, 0.0);
    let c = put(&mut g, "smallcrate", 700.0, 18.0);
    run(&mut g, 0.3);
    let y = pos(&g, c).y;
    g.activate(l, true);
    let mut fast = 0.0f32;
    for _ in 0..240 {
        g.step();
        sane(&g);
        fast = fast.max(vel(&g, c).len());
    }
    assert!(y - pos(&g, c).y > 80.0 && fast < 130.0, "rose {:.0} at up to {fast:.0}", y - pos(&g, c).y);
}

#[test]
fn vacuums_swallow_small_things_and_liquids() {
    let mut g = arena();
    let v = put(&mut g, "vacuum", 700.0, 0.0);
    g.freeze(v, true);
    let a = put(&mut g, "duck", 800.0, 0.0);
    let big = put(&mut g, "crate", 860.0, 0.0);
    g.pour(0, v2(770.0, FLOOR - 10.0), V2::ZERO, 12.0, 30, 0);
    run(&mut g, 0.3);
    let n = beads(&g, "water");
    g.activate(v, true);
    run(&mut g, 4.0);
    assert!(!there(&g, a, "duck"), "the duck is still there");
    assert!(there(&g, big, "crate") && pos(&g, big).x < 850.0, "crates don't even come closer: {:?}", pos(&g, big));
    assert!(beads(&g, "water") < n / 2, "{} of {n} beads left", beads(&g, "water"));
}

#[test]
fn heat_lamps_melt_boil_and_burn() {
    let mut g = arena();
    let l = put(&mut g, "heatlamp", 640.0, 0.0);
    g.freeze(l, true);
    let i = put(&mut g, "ice", 720.0, 0.0);
    let n = obj(&g, i).count;
    g.activate(l, true);
    run(&mut g, 8.0);
    assert!(!there(&g, i, "ice") || obj(&g, i).count < n * 9 / 10, "the ice doesn't mind");
    let mut g = arena();
    let l = put(&mut g, "heatlamp", 640.0, 0.0);
    g.freeze(l, true);
    let h = put(&mut g, "hay", 710.0, 0.0);
    g.activate(l, true);
    assert!(until(&mut g, 12.0, |g| obj(g, h).fire > 0.0).is_some(), "hay doesn't catch");
}

#[test]
fn teleporters_come_in_pairs() {
    let mut g = arena();
    let a = put(&mut g, "teleporter", 600.0, 0.0);
    run(&mut g, 0.2);
    let c = put(&mut g, "crate", 600.0, 16.0);
    run(&mut g, 2.0);
    assert!((pos(&g, c).x - 600.0).abs() < 20.0, "one is enough?");
    let b = put(&mut g, "teleporter", 1200.0, 0.0);
    run(&mut g, 1.2);
    assert!((pos(&g, c).x - 1200.0).abs() < 30.0, "at {:?}", pos(&g, c));
    // And back again.
    run(&mut g, 2.6);
    assert!((pos(&g, c).x - 600.0).abs() < 30.0, "at {:?}", pos(&g, c));
    let _ = (a, b);

    // Folk arrive in one piece.
    let mut g = arena();
    put(&mut g, "teleporter", 600.0, 0.0);
    put(&mut g, "teleporter", 1200.0, 0.0);
    run(&mut g, 0.2);
    put(&mut g, "pumpkin", 600.0, 16.0);
    let came = until(&mut g, 4.0, |g| (part(g, CHEST).x - 1200.0).abs() < 60.0);
    assert!(came.is_some(), "nobody arrived");
    run(&mut g, 0.3);
    assert!(harm(&g, 0) < 0.05 && g.folks[0].whole.count_ones() as usize == COUNT);
}

#[test]
fn shredders_make_confetti() {
    let mut g = arena();
    let s = put(&mut g, "shredder", 900.0, 0.0);
    g.freeze(s, true);
    let c = put(&mut g, "smallcrate", 900.0, 60.0);
    run(&mut g, 1.0);
    let n = obj(&g, c).count;
    assert!(there(&g, c, "smallcrate"));
    g.activate(s, true);
    run(&mut g, 6.0);
    let left: u32 = g.ids().filter(|&i| obj(&g, i).main == Mat::Wood).map(|i| obj(&g, i).count).sum();
    assert!(left < n / 3, "{left} of {n} px left");
}

// ---- signals --------------------------------------------------------------------------------

#[test]
fn gates_count_their_wires() {
    for (key, want) in [("gate_or", [false, true, true]), ("gate_xor", [false, true, false])] {
        for on in 0..3 {
            let mut g = arena();
            let gate = put(&mut g, key, 700.0, 0.0);
            for k in 0..2 {
                let l = put(&mut g, "lever", 500.0 + k as f32 * 60.0, 0.0);
                wire(&mut g, l, gate);
                if k < on {
                    g.activate(l, true);
                }
            }
            run(&mut g, 0.3);
            assert_eq!(obj(&g, gate).out, want[on], "{key} with {on} on");
        }
    }
}

#[test]
fn delays_and_pulses() {
    let mut g = arena();
    let (l, d) = (put(&mut g, "lever", 500.0, 0.0), put(&mut g, "delay", 600.0, 0.0));
    wire(&mut g, l, d);
    run(&mut g, 0.2);
    g.activate(l, true);
    let t = until(&mut g, 3.0, |g| obj(g, d).out).expect("it never comes out");
    assert!((0.9..1.15).contains(&t), "after {t}");
    g.activate(l, true);
    let t = until(&mut g, 3.0, |g| !obj(g, d).out).expect("it never goes out");
    assert!((0.9..1.15).contains(&t), "after {t}");

    let mut g = arena();
    let (l, p) = (put(&mut g, "lever", 500.0, 0.0), put(&mut g, "pulse", 600.0, 0.0));
    wire(&mut g, l, p);
    run(&mut g, 0.2);
    g.activate(l, true);
    let mut on = 0;
    for _ in 0..60 {
        g.step();
        on += obj(&g, p).out as i32;
    }
    assert!((4..=10).contains(&on), "on for {on} ticks");
}

#[test]
fn radios_talk_on_one_channel() {
    let mut g = arena();
    let l = put(&mut g, "lever", 400.0, 0.0);
    let all: Vec<Id> = (0..3).map(|k| put(&mut g, "radio", 600.0 + k as f32 * 300.0, 0.0)).collect();
    g.objs[all[2] as usize].dial = gear2::from_notch(4, gear2::CHANNELS);
    wire(&mut g, l, all[0]);
    run(&mut g, 0.2);
    assert!(!obj(&g, all[1]).out);
    g.activate(l, true);
    run(&mut g, 0.2);
    assert!(obj(&g, all[1]).out && !obj(&g, all[2]).out);
    g.activate(l, true);
    run(&mut g, 0.2);
    assert!(!obj(&g, all[1]).out, "it keeps talking to itself");
}

#[test]
fn key_switches_follow_their_key() {
    for k in 0..gear2::KEYS.len() {
        let mut g = arena();
        let s = put(&mut g, "keys", 700.0, 0.0);
        g.objs[s as usize].dial = gear2::from_notch(k, gear2::KEYS.len());
        for bits in 0..64u8 {
            g.keys = bits;
            g.step();
            assert_eq!(obj(&g, s).out, bits >> k & 1 != 0, "{} with {bits:b}", gear2::KEYS[k]);
        }
    }
}

#[test]
fn heat_eyes_see_fire_and_floats_feel_water() {
    let mut g = arena();
    let e = put(&mut g, "heateye", 600.0, 0.0);
    let h = put(&mut g, "hay", 720.0, 0.0);
    run(&mut g, 0.3);
    assert!(!obj(&g, e).out);
    g.ignite(h);
    assert!(until(&mut g, 1.0, |g| obj(g, e).out).is_some(), "it doesn't see the fire");

    let mut g = arena();
    let f = put(&mut g, "float", 700.0, 0.0);
    run(&mut g, 0.3);
    assert!(!obj(&g, f).out);
    tub(&mut g, "slime", 700.0, 80.0, 300);
    run(&mut g, 1.0);
    assert!(obj(&g, f).out, "it doesn't notice");

    let mut g = arena();
    let f = put(&mut g, "float", 700.0, 0.0);
    tub(&mut g, "water", 700.0, 80.0, 300);
    run(&mut g, 3.0);
    assert!(obj(&g, f).out, "it doesn't notice water");
    assert!(pos(&g, f).y < FLOOR - 50.0, "it lies on the bottom: {:?}", pos(&g, f));
}

#[test]
fn dynamos_run_on_wheels_and_chimes_have_notes() {
    let mut g = arena();
    let w = hang(&mut g, "dynamo", v2(700.0, 700.0), 0.0);
    g.freeze(w, false);
    let p = pos(&g, w);
    assert!(g.tie(Tie::Hinge, NONE, w, p, p, true));
    run(&mut g, 0.5);
    assert!(!obj(&g, w).out);
    g.phys.bodies[w as usize].w = 9.0;
    g.phys.wake(w);
    run(&mut g, 0.1);
    assert!(obj(&g, w).out);

    let mut g = arena();
    let (b, c) = (put(&mut g, "button", 500.0, 0.0), put(&mut g, "chime", 700.0, 0.0));
    wire(&mut g, b, c);
    run(&mut g, 0.3);
    let mut heard_at = Vec::new();
    for k in [0, 7, 14] {
        g.objs[c as usize].dial = gear2::from_notch(k, 15);
        g.activate(b, true);
        for _ in 0..40 {
            g.noises.clear();
            g.step();
            heard_at.extend(g.noises.iter().filter(|n| n.s == Sfx::Chime).map(|n| n.pitch));
        }
    }
    assert_eq!(heard_at.len(), 3, "{heard_at:?}");
    assert!((heard_at[1] / heard_at[0] - 2.0).abs() < 0.01 && (heard_at[2] / heard_at[0] - 4.0).abs() < 0.01, "not two octaves: {heard_at:?}");
}

// ---- potions --------------------------------------------------------------------------------

#[test]
fn steel_syringes_turn_bullets_and_blades() {
    let mut hurt = Vec::new();
    for steel in [false, true] {
        let mut g = guest("pumpkin");
        if steel {
            let c = g.folks[0].part[CHEST];
            g.inject(c, Brew::Steel);
        }
        let y = part(&g, CHEST).y;
        let r = aim(&mut g, "rifle", 560.0, y);
        g.activate(r, true);
        run(&mut g, 0.4);
        let k = put(&mut g, "machete", 640.0, FLOOR - y);
        g.phys.place(k, v2(650.0, y - 6.0), 0.0);
        throw(&mut g, k, v2(700.0, 0.0));
        run(&mut g, 0.4);
        hurt.push(harm(&g, 0));
        if steel {
            assert!(!g.links.iter().any(|l| l.tie == Tie::Stab), "a blade went in");
            run(&mut g, 31.0);
            assert!(g.folks[0].steel <= 0.0, "it never wears off");
        }
    }
    assert!(hurt[1] < 0.15 && hurt[0] > hurt[1] * 3.0, "{hurt:?}");
}

#[test]
fn float_syringes_take_the_weight_off() {
    let mut g = arena();
    let c = put(&mut g, "crate", 700.0, 60.0);
    g.inject(c, Brew::Float);
    run(&mut g, 1.0);
    assert!(FLOOR - pos(&g, c).y > 60.0, "it fell");
    let mut g = guest("pumpkin");
    let b = g.folks[0].part[BELLY];
    g.inject(b, Brew::Float);
    let all = g.folks[0].part;
    assert!(all.iter().all(|&p| obj(&g, p).weightless));
}

#[test]
fn jars_hold_what_you_pick_until_they_break() {
    let mut g = arena();
    let j = put(&mut g, "jar", 700.0, 0.0);
    g.objs[j as usize].fill = liquid::find_liquid("toxic").unwrap();
    g.show_fill(j);
    run(&mut g, 1.0);
    assert_eq!(g.fluid.beads.len(), 0);
    let p = pos(&g, j);
    g.shatter(j, p, v2(0.0, -1.0), 1.0);
    run(&mut g, 0.3);
    assert!(beads(&g, "toxic") > 15, "{} beads", beads(&g, "toxic"));
}

// ---- building -------------------------------------------------------------------------------

#[test]
fn boards_roll_down_ramps() {
    let mut g = arena();
    let w = put_flip(&mut g, "wedge", 700.0, 0.0, true);
    g.freeze(w, true);
    let d = put(&mut g, "deck", 684.0, 46.0);
    run(&mut g, 2.5);
    assert!(pos(&g, d).x > 800.0, "it stays at {:?}", pos(&g, d));
}

#[test]
fn sliding_doors_open_while_told_to() {
    for up in [false, true] {
        let mut g = arena();
        let h = hang(&mut g, "hatch", v2(700.0, 700.0), if up { -FRAC_PI_2 } else { 0.0 });
        run(&mut g, 0.6);
        let panel = one(&g, "hatch_panel").unwrap();
        let long = |g: &Game| (pos(g, h) - pos(g, panel)).len();
        let shut = long(&g);
        let b = power(&mut g, h);
        run(&mut g, 1.2);
        let open = long(&g);
        assert!(shut > 60.0 && open < 12.0, "{shut:.0} shut, {open:.0} open");
        let k = g.links.iter().position(|l| l.a == b).unwrap();
        g.untie(k);
        run(&mut g, 1.4);
        assert!((long(&g) - shut).abs() < 4.0, "it stays open: {:.0}", long(&g));
    }
}

#[test]
fn thin_glass_breaks_and_thick_glass_takes_a_knock() {
    let drop_on = |key: &str, v: f32| {
        let mut g = arena();
        let w = put(&mut g, key, 700.0, 0.0);
        run(&mut g, 0.3);
        let n = obj(&g, w).count;
        let top = g.phys.body_aabb(w).lo.y;
        let b = put(&mut g, "brick", 700.0, FLOOR - top + 12.0);
        throw(&mut g, b, v2(0.0, v));
        run(&mut g, 0.4);
        if there(&g, w, key) { obj(&g, w).count as f32 / n as f32 } else { 0.0 }
    };
    assert!(drop_on("glassblock", 150.0) > 0.95, "one knock was enough");
    assert!(drop_on("glassblock", 900.0) < 0.8, "it takes anything");
}

#[test]
fn armour_turns_every_bullet() {
    for gun in ["pistol", "rifle", "bigcrow"] {
        let mut g = arena();
        let a = put(&mut g, "armour", 800.0, 0.0);
        g.freeze(a, true);
        let y = pos(&g, a).y;
        let r = aim(&mut g, gun, 600.0, y);
        put(&mut g, "pumpkin", 900.0, 1.0);
        g.activate(r, true);
        run(&mut g, 0.5);
        assert!(harm(&g, 0) < 0.01, "{gun} went through");
    }
}

#[test]
fn vats_hold_lava_and_acid() {
    for key in ["lava", "acid"] {
        let mut g = arena();
        let v = put(&mut g, "vat", 700.0, 0.0);
        run(&mut g, 0.2);
        let n = obj(&g, v).count;
        let k = liquid::find_liquid(key).unwrap();
        for i in 0..30 {
            g.pour(k, v2(670.0 + i as f32 * 2.0, FLOOR - 40.0), V2::ZERO, 4.0, 3, 0);
            g.step();
        }
        run(&mut g, 6.0);
        assert_eq!(obj(&g, v).count, n, "{key} ate the vat");
        let out = g.fluid.beads.iter().filter(|b| (b.p.x - 700.0).abs() > 56.0).count();
        assert!(out < 5, "{out} beads of {key} got out");
    }
}

#[test]
fn tanks_tubs_and_pipes_lead_water() {
    for key in ["tank", "bathtub"] {
        let mut g = arena();
        put(&mut g, key, 700.0, 0.0);
        run(&mut g, 0.3);
        for i in 0..120 {
            g.pour(0, v2(670.0 + (i * 7 % 60) as f32, FLOOR - 56.0), v2(0.0, 40.0), 1.0, 1, 0);
            g.step();
        }
        run(&mut g, 3.0);
        let inside = g.fluid.beads.iter().filter(|b| (b.p.x - 700.0).abs() < 48.0 && b.p.y < FLOOR - 4.0).count();
        assert!(inside > 75, "{key} holds {inside} beads of {}", g.fluid.beads.len());
    }
    // Two pipes in a row, a little downhill.
    let mut g = arena();
    let (mid, turn) = (v2(750.0, 850.0), Rot::new(0.12));
    for k in 0..2 {
        for id in g.spawn(find("pipe").unwrap(), v2(700.0 + k as f32 * 100.0, 850.0), false) {
            let p = pos(&g, id);
            g.phys.place(id, mid + turn.mul(p - mid), 0.12);
            g.freeze(id, true);
        }
    }
    g.step();
    for _ in 0..200 {
        g.pour(0, mid + turn.mul(v2(-92.0, 13.0)), turn.mul(v2(120.0, 0.0)), 2.0, 1, 0);
        g.step();
    }
    run(&mut g, 4.0);
    let far = g.fluid.beads.iter().filter(|b| b.p.x > 840.0).count();
    assert!(far > 30, "only {far} of {} came out at the far end", g.fluid.beads.len());
}

#[test]
fn funnels_narrow() {
    let mut g = arena();
    let f = g.spawn(find("funnel").unwrap(), v2(700.0, 800.0), false);
    let mid: V2 = f.iter().fold(V2::ZERO, |s, &i| s + pos(&g, i)) * (1.0 / f.len() as f32);
    for &i in &f {
        g.freeze(i, true);
    }
    g.step();
    for i in 0..50 {
        g.pour(0, v2(mid.x - 24.0 + i as f32, mid.y - 30.0), V2::ZERO, 2.0, 2, 0);
        g.step();
    }
    let mut out = Vec::new();
    for _ in 0..120 {
        g.step();
        out.extend(g.fluid.beads.iter().filter(|b| (b.p.y - (mid.y + 40.0)).abs() < 3.0).map(|b| (b.p.x - mid.x).abs()));
    }
    assert!(out.len() > 30, "it is blocked");
    let wide = out.iter().filter(|&&x| x > 18.0).count();
    assert!(wide * 10 < out.len(), "{wide} of {} missed the hole", out.len());
}

#[test]
fn bridges_and_chains_hang_together() {
    for (key, n) in [("bridge", 8), ("chain", 8)] {
        let mut g = arena();
        let all = g.spawn(find(key).unwrap(), v2(700.0, 700.0), false);
        assert_eq!(all.len(), n);
        run(&mut g, 0.02);
        let ends = [all[0], all[n - 1]];
        for e in ends {
            let p = pos(&g, e);
            assert!(g.tie(Tie::Hinge, NONE, e, p, p, true));
        }
        run(&mut g, 1.0);
        let c = g.spawn(find("smallcrate").unwrap(), v2(700.0, 660.0), false)[0];
        run(&mut g, 2.0);
        let low = all.iter().map(|&i| pos(&g, i).y).fold(0.0, f32::max);
        assert!(low < 800.0, "{key} came apart: {low}");
        assert!(key == "chain" || pos(&g, c).y < 800.0, "the crate fell through");
    }
}

#[test]
fn arches_carry_a_safe_with_two_underneath() {
    let mut g = arena();
    let a = put(&mut g, "arch", 800.0, 0.0);
    let s = put(&mut g, "safe", 800.0, 101.0);
    for x in [784.0, 816.0] {
        put(&mut g, "butternut", x, 1.0);
    }
    let n = obj(&g, a).count;
    run(&mut g, 4.0);
    assert!(obj(&g, a).count == n && FLOOR - pos(&g, s).y > 110.0, "it gave way");
    for f in 0..2 {
        assert!(harm(&g, f) < 0.05 && FLOOR - pos(&g, g.folks[f].part[HEAD]).y > 45.0, "number {f} has no room: {:.2}, head at {:.0}", harm(&g, f), FLOOR - pos(&g, g.folks[f].part[HEAD]).y);
    }
}

#[test]
fn scaffolds_stack() {
    let mut g = arena();
    let all: Vec<Id> = (0..3).map(|k| put(&mut g, "scaffold", 700.0, k as f32 * 85.0)).collect();
    run(&mut g, 4.0);
    let top = FLOOR - pos(&g, all[2]).y;
    assert!(top > 190.0, "the top one is at {top:.0}");
}

// ---- things ---------------------------------------------------------------------------------

#[test]
fn tractors_climb_over_things() {
    let mut g = arena();
    let t = put(&mut g, "tractor", 500.0, 2.0);
    for x in [760.0, 800.0] {
        let b = put(&mut g, "brick", x, 0.0);
        g.freeze(b, true);
    }
    run(&mut g, 0.6);
    g.activate(t, true);
    run(&mut g, 6.0);
    assert!(pos(&g, t).x > 950.0, "stuck at {:?}", pos(&g, t));
}

#[test]
fn umbrellas_slow_a_fall() {
    let mut fall = Vec::new();
    for key in ["umbrella", "box"] {
        let mut g = arena();
        let u = g.spawn(find(key).unwrap(), v2(700.0, 200.0), false)[0];
        run(&mut g, 1.4);
        fall.push(vel(&g, u).y);
    }
    assert!(fall[0] < 170.0 && fall[1] > 300.0, "{fall:?}");
}

#[test]
fn pianos_play_and_crash() {
    let mut g = arena();
    let p = put(&mut g, "piano", 700.0, 0.0);
    run(&mut g, 0.6);
    g.activate(p, true);
    let mut notes = 0;
    for _ in 0..240 {
        g.noises.clear();
        g.step();
        notes += g.noises.iter().filter(|n| n.s == Sfx::Piano).count();
    }
    assert!(notes >= 8, "{notes} notes");
    let mut g = arena();
    put(&mut g, "piano", 700.0, 300.0);
    let mut most = 0;
    for _ in 0..180 {
        g.noises.clear();
        g.step();
        most = most.max(g.noises.iter().filter(|n| n.s == Sfx::Piano).count());
    }
    assert!(most >= 4, "it lands without a sound: {most}");
}

#[test]
fn street_lamps_are_lit_and_safes_are_heavy() {
    let mut g = arena();
    let l = put(&mut g, "streetlamp", 700.0, 0.0);
    assert!(obj(&g, l).live());
    let heavy = put(&mut g, "safe", 900.0, 0.0);
    let m = g.phys.bodies[heavy as usize].mass;
    let more: Vec<_> = catalog::base().iter().filter(|i| i.cat == Cat::Things && i.key != "safe").map(|i| i.key).filter(|k| {
        let mut g = arena();
        put(&mut g, k, 700.0, 0.0);
        g.ids().map(|i| g.phys.bodies[i as usize].mass).sum::<f32>() > m
    }).collect();
    assert!(more.len() <= 3, "{m} kg, but {more:?} weigh more");
}

#[test]
fn dominoes_fall_in_a_row() {
    let mut g = arena();
    let all: Vec<Id> = (0..12).map(|k| put(&mut g, "domino", 600.0 + k as f32 * 26.0, 0.0)).collect();
    run(&mut g, 1.0);
    let up = all.iter().filter(|&&i| g.phys.bodies[i as usize].ang.abs() < 0.2).count();
    assert_eq!(up, 12, "they don't even stand");
    let top = g.phys.body_aabb(all[0]).lo.y;
    let (p, m) = (pos(&g, all[0]), g.phys.bodies[all[0] as usize].mass);
    g.phys.wake(all[0]);
    g.phys.impulse(all[0], v2(m * 60.0, 0.0), v2(p.x, top + 2.0));
    run(&mut g, 4.0);
    let down = all.iter().filter(|&&i| g.phys.bodies[i as usize].ang.abs() > 0.7).count();
    assert!(down >= 11, "{down} fell");
}

#[test]
fn wrecking_balls_swing_and_wreck() {
    let mut g = arena();
    let all = g.spawn(find("wrecker").unwrap(), v2(700.0, 900.0), false);
    let ball = all[0];
    let top = *all.last().unwrap();
    let p = pos(&g, top);
    assert!(g.tie(Tie::Hinge, NONE, top, p, p, true));
    run(&mut g, 0.5);
    let b = pos(&g, ball);
    let c = hang(&mut g, "crate", b + v2(52.0, 0.0), 0.0);
    g.grab_at(ball, b);
    g.grab.as_mut().unwrap().target = b + v2(-70.0, -40.0);
    run(&mut g, 1.5);
    g.let_go();
    let n = obj(&g, c).count;
    run(&mut g, 1.5);
    assert!(!there(&g, c, "crate") || obj(&g, c).count < n, "the crate is fine");
}

/// Whatever comes into a liquid spinning or flying loses its swing there. It never gets thrown out
/// with more than it brought along, whatever shape it has.
#[test]
fn liquids_never_speed_anything_up() {
    let energy = |g: &Game, id: Id| {
        let b = &g.phys.bodies[id as usize];
        0.5 * b.mass * b.vel.len2() + 0.5 * b.inertia * b.w * b.w + b.mass * g.phys.gravity.y * (FLOOR - b.pos.y).max(0.0)
    };
    let mut bad = Vec::new();
    for liquid in ["water", "slime", "lava", "cement"] {
        let mut full = arena();
        tub(&mut full, liquid, 1000.0, 400.0, 900);
        run(&mut full, 0.6);
        let kept = full.save(0, V2::ZERO, 360.0);
        for key in ["crate", "plank", "boulder", "duck", "bowling", "sheet", "bucket"] {
            for (w, v) in [(60.0, V2::ZERO), (180.0, V2::ZERO), (-150.0, v2(700.0, 900.0)), (100.0, v2(-300.0, 200.0))] {
                let mut g = Game::load(&kept).unwrap().0;
                g.rules.unbreakable = true;
                let id = put(&mut g, key, 1000.0, 50.0);
                (g.phys.bodies[id as usize].w, g.phys.bodies[id as usize].vel) = (w, v);
                // Something light may come up again.
                let lift = g.phys.bodies[id as usize].mass * g.phys.gravity.y * 15.0;
                // One tick of trembling isn't being flung about.
                let (was, mut most) = (energy(&g, id), 0.0f32);
                let mut last = was;
                for _ in 0..60 {
                    g.step();
                    let now = energy(&g, id);
                    most = most.max(now.min(last));
                    last = now;
                }
                if most > was * 1.08 + lift {
                    bad.push(format!("{key} in {liquid}, turning {w}, flying {v:?}: {:.2} times as much", most / was));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{} of 112: {bad:#?}", bad.len());
}

/// Lava, nitroglycerine, cement and slime in one trough, and twenty folk to fall in. This once spun
/// two tangled bits up to a few billion turns, and the game stood still over all the sparks.
#[test]
fn the_worst_soup_stays_sane() {
    let mut g = arena();
    for (n, key) in ["lava", "nitro", "cement", "slime"].into_iter().enumerate() {
        let x = 600.0 + 220.0 * n as f32;
        tub(&mut g, key, x, 200.0, 500);
        for i in 0..5 {
            g.spawn(find(["pumpkin", "calabash", "luffa"][(n + i) % 3]).unwrap(), v2(x - 80.0 + 40.0 * i as f32, FLOOR - 190.0 - 30.0 * (i % 2) as f32), i % 2 == 0);
        }
    }
    let most = (250.0 * crate::math::M, 0.25 * PI * crate::phys::SUBSTEPS as f32 / DT);
    for t in 0..420 {
        let before = crate::jobs::now_us();
        g.step();
        let took = (crate::jobs::now_us() - before) as f32 / 1000.0;
        for id in g.ids() {
            let b = &g.phys.bodies[id as usize];
            assert!(b.pos.is_finite() && b.vel.len() <= most.0 * 1.01 && b.w.abs() <= most.1 * 1.01, "tick {t}: {:?} at {:?} flies {:?}, spins {}", g.objs[id as usize].key(), b.pos, b.vel, b.w);
        }
        assert!(took < 400.0, "tick {t} took {took} ms");
    }
    let fast = g.ids().filter(|&id| g.phys.bodies[id as usize].vel.len() > 900.0).count();
    assert!(fast == 0, "{fast} things still race about after seven seconds");
}

/// No matter how hard something hits, there is only so much to see of it.
#[test]
fn sparks_have_an_end() {
    let mut g = arena();
    let t = crate::jobs::now_us();
    g.spray(BitK::Spark, v2(700.0, 700.0), V2::ZERO, 100.0, usize::MAX, 0xffffff, 0.5);
    g.smoke(v2(700.0, 700.0), usize::MAX, 3.0, 2.0, 0x808080);
    g.step();
    assert!(crate::jobs::now_us() - t < 1.0e6, "this took ages");
    sane(&g);
}

/// Hollow things swim in poured water as well, as long as nothing gets in.
#[test]
fn boats_swim_in_poured_water() {
    for (key, wide, guest) in [("boat", 230.0, false), ("bathtub", 170.0, false), ("boat", 230.0, true)] {
        let mut g = arena();
        tub(&mut g, "water", 700.0, wide, (wide * 70.0 / 17.0) as usize);
        run(&mut g, 2.0);
        let deep = g.fluid.beads.iter().map(|b| b.p.y).fold(FLOOR, f32::min);
        let b = g.spawn(find(key).unwrap(), v2(700.0, deep - 24.0), false)[0];
        run(&mut g, 2.0);
        if guest {
            g.spawn(find("pumpkin").unwrap(), v2(700.0, g.phys.body_aabb(b).hi.y - 10.0 - 34.0), false);
        }
        run(&mut g, 6.0);
        let (a, lean) = (g.phys.body_aabb(b), g.phys.bodies[b as usize].ang);
        let inside = g.fluid.beads.iter().filter(|p| a.has(p.p) && !g.phys.solid_at(p.p)).count();
        println!("{key}, guest {guest}: {:.0} px above the ground, leans {lean:.2}, {inside} drops in its box, water {:.0} px deep", FLOOR - a.hi.y, FLOOR - deep);
        assert!(FLOOR - a.hi.y > 12.0, "the {key} lies on the ground");
        assert!(lean.abs() < 0.3, "the {key} leans {lean}");
    }
}
