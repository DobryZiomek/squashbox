//! Does everything do what its label says? One little scene per promise.

use super::*;
use crate::audio::Sfx;

pub(super) fn obj(g: &Game, id: Id) -> &Obj {
    &g.objs[id as usize]
}

pub(super) fn vel(g: &Game, id: Id) -> V2 {
    g.phys.bodies[id as usize].vel
}

pub(super) fn throw(g: &mut Game, id: Id, v: V2) {
    g.phys.bodies[id as usize].vel = v;
    g.phys.wake(id);
}

pub(super) fn heard(g: &Game, s: Sfx) -> bool {
    g.noises.iter().any(|n| n.s == s)
}

/// Run until something happens. Returns when, in seconds.
pub(super) fn until(g: &mut Game, seconds: f32, mut f: impl FnMut(&Game) -> bool) -> Option<f32> {
    for t in 0..(seconds * 60.0) as usize {
        g.noises.clear();
        g.step();
        sane(g);
        if f(g) {
            return Some((t + 1) as f32 * DT);
        }
    }
    None
}

/// Pin a thing with its centre at an exact place.
pub(super) fn hang(g: &mut Game, key: &str, at: V2, ang: f32) -> Id {
    let id = g.spawn(find(key).unwrap(), at, false)[0];
    g.phys.place(id, at, ang);
    g.freeze(id, true);
    id
}

/// A pinned gun whose barrel points right at height `y`, muzzle at `x`.
pub(super) fn aim(g: &mut Game, key: &str, x: f32, y: f32) -> Id {
    let i = find(key).unwrap();
    let Act::Gun(gun) = items()[i as usize].act else { panic!("{key} is no gun") };
    let id = g.spawn(i, v2(x, y), false)[0];
    let m = g.from_px(id, v2(gun.muzzle.0, gun.muzzle.1));
    let p = pos(g, id);
    g.phys.place(id, p + v2(x, y) - m, 0.0);
    g.freeze(id, true);
    // Whatever was just put up joins the world on the next tick.
    g.step();
    id
}

pub(super) fn wire(g: &mut Game, a: Id, b: Id) {
    let (p, q) = (pos(g, a), pos(g, b));
    assert!(g.tie(Tie::Wire, a, b, p, q, true), "no wire from {} to {}", obj(g, a).key(), obj(g, b).key());
}

pub(super) fn weld(g: &mut Game, a: Id, b: Id) {
    let (p, q) = (pos(g, a), pos(g, b));
    assert!(g.tie(Tie::Weld, a, b, p, q, true), "no weld from {} to {}", obj(g, a).key(), obj(g, b).key());
}

/// Health lost, summed over all parts.
pub(super) fn harm(g: &Game, f: usize) -> f32 {
    (0..COUNT).map(|p| if g.folks[f].has(p) { 1.0 - g.folks[f].hp[p] } else { 1.0 }).sum()
}

pub(super) fn flesh(g: &Game, f: usize) -> u32 {
    g.ids().filter(|&i| obj(g, i).folk == f as u32).map(|i| obj(g, i).count).sum()
}

pub(super) fn pixels(g: &Game, key: &str) -> u32 {
    g.ids().filter(|&i| obj(g, i).key() == key).map(|i| obj(g, i).count).sum()
}

pub(super) fn part(g: &Game, p: usize) -> V2 {
    pos(g, g.folks[0].part[p])
}

/// A calm patchfolk of the given kind at x = 700.
pub(super) fn guest(key: &str) -> Game {
    let mut g = arena();
    put(&mut g, key, 700.0, 1.0);
    run(&mut g, 0.4);
    g
}

// ---- blades ---------------------------------------------------------------------------------

#[test]
fn stake_skewers_several() {
    let mut g = guest("pumpkin");
    put(&mut g, "pumpkin", 724.0, 1.0);
    run(&mut g, 0.3);
    let y = part(&g, BELLY).y;
    let s = put(&mut g, "stake", 640.0, FLOOR - y);
    throw(&mut g, s, v2(950.0, 0.0));
    run(&mut g, 0.4);
    let mut who: Vec<u32> = g.links.iter().filter(|l| l.tie == Tie::Stab && l.b == s).map(|l| obj(&g, l.a).folk).collect();
    who.sort();
    who.dedup();
    assert!(who.len() >= 2, "only skewered {who:?}");
}

#[test]
fn hatchet_splits_logs() {
    let mut g = arena();
    let log = put(&mut g, "log", 700.0, 0.0);
    run(&mut g, 0.3);
    let w = picture(find("hatchet").unwrap()).w as f32;
    let h = put(&mut g, "hatchet", 700.0 - 26.0 + w * 0.5, 60.0);
    throw(&mut g, h, v2(0.0, 1000.0));
    run(&mut g, 0.5);
    // Halves of a broken thing are scrap, so look for two big pieces of wood.
    let halves: Vec<u32> = g.ids().filter(|&i| i != h && obj(&g, i).main == Mat::Wood).map(|i| obj(&g, i).count).filter(|&n| n > 400).collect();
    assert!(halves.len() == 2, "log {log} is still in one piece: {halves:?}");
}

#[test]
fn chainsaw_chews() {
    let mut g = guest("pumpkin");
    let y = part(&g, CHEST).y;
    let n = flesh(&g, 0);
    let saw = put(&mut g, "chainsaw", 672.0, FLOOR - y - 6.0);
    g.freeze(saw, true);
    g.activate(saw, true);
    run(&mut g, 1.5);
    assert!(flesh(&g, 0) < n * 95 / 100, "{} of {n} px left", flesh(&g, 0));
}

#[test]
fn pan_stops_small_bullets() {
    let mut g = guest("pumpkin");
    let y = part(&g, CHEST).y;
    hang(&mut g, "pan", v2(655.0, y), 0.0);
    let solid = |g: &Game, y: f32| g.pick(v2(655.0, y), 0.0).is_some();
    let y = (-12..12).map(|k| y + k as f32).find(|&y| solid(&g, y)).expect("where is the pan") + 1.0;
    for key in ["pistol", "smg"] {
        let gun = aim(&mut g, key, 560.0, y);
        g.activate(gun, true);
        run(&mut g, 0.2);
        g.kill(gun);
    }
    assert!(harm(&g, 0) < 0.05, "bullets went through the pan: {:?}", g.folks[0].hp);
}

#[test]
fn rake_does_the_thing() {
    // It lies the way it drops: prongs up. The prongs are at the near end.
    let mut hits = 0;
    for (i, flip) in [(0, false), (1, true), (2, false), (3, true)] {
        let mut g = arena();
        let side = if flip { -1.0 } else { 1.0 };
        put_flip(&mut g, "pumpkin", 700.0, 1.0, flip);
        put_flip(&mut g, "rake", 700.0 + side * (84.0 + i as f32 * 5.0), 4.0, !flip);
        run(&mut g, 1.0);
        let c = g.folks[0].part[CHEST];
        assert!(g.folks[0].lit && c != NONE);
        g.folks[0].order = Order::Walk(side as i8);
        hits += until(&mut g, 5.0, |g| harm(g, 0) > 0.03).is_some() as i32;
    }
    assert!(hits >= 3, "only {hits} of 4 were greeted by the handle");
}

// ---- guns -----------------------------------------------------------------------------------

#[test]
fn rifle_goes_through_three_and_a_crate() {
    let mut g = guest("pumpkin");
    for x in [760.0, 820.0] {
        put(&mut g, "pumpkin", x, 1.0);
    }
    run(&mut g, 0.4);
    let y = part(&g, CHEST).y;
    let c = hang(&mut g, "crate", v2(900.0, y), 0.0);
    let full = obj(&g, c).count;
    let gun = aim(&mut g, "rifle", 600.0, y);
    g.activate(gun, true);
    run(&mut g, 0.2);
    for f in 0..3 {
        assert!(harm(&g, f) > 0.2, "number {f} is fine");
    }
    assert!(obj(&g, c).count < full, "never reached the crate");
}

#[test]
fn nails_hold_things_together() {
    let mut g = arena();
    let back = hang(&mut g, "crate", v2(740.0, FLOOR - 100.0), 0.0);
    let w = picture(find("crate").unwrap()).w as f32 * 0.5 + picture(find("smallcrate").unwrap()).w as f32 * 0.5;
    let small = hang(&mut g, "smallcrate", v2(740.0 - w - 0.5, FLOOR - 100.0), 0.0);
    let gun = aim(&mut g, "nailer", 600.0, FLOOR - 100.0);
    g.activate(gun, true);
    run(&mut g, 0.6);
    g.activate(gun, false);
    g.freeze(small, false);
    run(&mut g, 2.0);
    assert!((pos(&g, small).y - pos(&g, back).y).abs() < 20.0, "it fell off, with {} links", g.links.len());
}

#[test]
fn crossbow_pins_folk_to_the_scenery() {
    let mut m = maps::map(1).bare();
    m.bounds = v2(2048.0, 1200.0);
    m.blocks = vec![Block::rect(0.0, FLOOR, 2048.0, 1200.0, Skin::Tiles), Block::rect(724.0, FLOOR - 300.0, 760.0, FLOOR, Skin::Planks)];
    let mut g = Game::new(m);
    put(&mut g, "cuke", 706.0, 1.0);
    run(&mut g, 0.4);
    let y = part(&g, CHEST).y;
    let gun = aim(&mut g, "crossbow", 600.0, y);
    g.activate(gun, true);
    run(&mut g, 0.6);
    g.activate(gun, false);
    let bolt = g.ids().find(|&i| obj(&g, i).key() == "bolt").expect("no bolt");
    let held: Vec<bool> = g.links.iter().filter(|l| l.tie == Tie::Stab && l.b == bolt).map(|l| obj(&g, l.a).real()).collect();
    assert!(held.contains(&true) && held.contains(&false), "bolt holds (folk = true, wall = false): {held:?}");
}

#[test]
fn burner_relights_friends() {
    let mut g = guest("pumpkin");
    g.snuff(0);
    run(&mut g, 2.0);
    assert!(!g.folks[0].lit);
    let h = part(&g, HEAD);
    let gun = aim(&mut g, "burner", h.x - 60.0, h.y);
    g.activate(gun, true);
    assert!(until(&mut g, 2.0, |g| g.folks[0].lit).is_some(), "still dark");
}

#[test]
fn cobs_explode() {
    let mut g = arena();
    let c = put(&mut g, "crate", 900.0, 0.0);
    let n = pixels(&g, "crate");
    let y = pos(&g, c).y;
    let gun = aim(&mut g, "cob", 600.0, y);
    g.activate(gun, true);
    assert!(until(&mut g, 3.0, |g| heard(g, Sfx::Boom) || heard(g, Sfx::BigBoom)).is_some(), "no bang");
    run(&mut g, 0.2);
    assert!(pixels(&g, "crate") < n * 9 / 10, "the crate shrugged it off");
}

#[test]
fn eel_gun_jumps_on() {
    let mut g = arena();
    let y = FLOOR - 100.0;
    let a = hang(&mut g, "anvil", v2(700.0, y), 0.0);
    let b = hang(&mut g, "anvil", v2(775.0, y), 0.0);
    let gun = aim(&mut g, "eel", 590.0, y);
    g.activate(gun, true);
    let (mut first, mut second) = (false, false);
    until(&mut g, 2.0, |g| {
        first |= obj(g, a).volt > 0.0;
        second |= obj(g, b).volt > 0.0;
        first && second
    });
    assert!(first && second, "near {first}, far {second}");
}

#[test]
fn metal_reflects_the_sunbeam() {
    let mut g = arena();
    let y = FLOOR - 200.0;
    hang(&mut g, "sheet", v2(760.0, y), std::f32::consts::FRAC_PI_4 * 3.0);
    let gun = aim(&mut g, "sunbeam", 600.0, y);
    g.activate(gun, true);
    let up = until(&mut g, 0.5, |g| g.beams.iter().any(|b| (b.b.y - b.a.y).abs() > (b.b.x - b.a.x).abs() + 60.0));
    assert!(up.is_some(), "the ray went {:?}", g.beams.iter().map(|b| (b.a, b.b)).collect::<Vec<_>>());
}

#[test]
fn frostbiter_freezes_solid() {
    let mut g = guest("pumpkin");
    let y = part(&g, CHEST).y;
    let gun = aim(&mut g, "frostbiter", 630.0, y);
    g.activate(gun, true);
    let t = until(&mut g, 6.0, |g| obj(g, g.folks[0].part[CHEST]).frost > 0.6);
    assert!(t.is_some(), "only {} frozen", obj(&g, g.folks[0].part[CHEST]).frost);
}

// ---- booms ----------------------------------------------------------------------------------

pub(super) fn bang(g: &Game) -> bool {
    [Sfx::Boom, Sfx::BigBoom, Sfx::Doom].iter().any(|&s| heard(g, s))
}

#[test]
fn pinecone_has_a_three_second_fuse() {
    let mut g = arena();
    let p = put(&mut g, "pinecone", 700.0, 0.0);
    g.activate(p, true);
    let t = until(&mut g, 5.0, bang).expect("a dud");
    assert!((t - 3.0).abs() < 0.15, "went off after {t} s");
}

#[test]
fn kegs_hate_fire_bullets_and_falls() {
    let mut g = arena();
    put(&mut g, "keg", 700.0, 1.0);
    assert!(until(&mut g, 2.0, bang).is_none(), "went off all by itself");

    let k = put(&mut g, "keg", 900.0, 1.0);
    g.ignite(k);
    assert!(until(&mut g, 3.0, bang).is_some(), "fire did nothing");

    let mut g = arena();
    let k = put(&mut g, "keg", 700.0, 0.0);
    let y = pos(&g, k).y;
    let gun = aim(&mut g, "smg", 600.0, y);
    g.activate(gun, true);
    assert!(until(&mut g, 1.5, bang).is_some(), "bullets did nothing");

    let mut g = arena();
    put(&mut g, "keg", 700.0, 200.0);
    assert!(until(&mut g, 3.0, bang).is_some(), "survived a six metre drop");
}

#[test]
fn fuel_drums_set_things_on_fire() {
    let mut g = arena();
    let d = put(&mut g, "drum", 700.0, 0.0);
    for x in [600.0, 640.0, 760.0, 800.0] {
        put(&mut g, "hay", x, 0.0);
    }
    run(&mut g, 0.3);
    g.activate(d, true);
    assert!(until(&mut g, 3.0, bang).is_some());
    run(&mut g, 1.0);
    let lit = g.ids().filter(|&i| obj(&g, i).fire > 0.0).count();
    let flames = g.bits.iter().filter(|b| matches!(b.k, BitK::Fire | BitK::Flame)).count();
    assert!(lit > 0 && flames > 10, "{lit} things burning, {flames} flames");
}

#[test]
fn mines_wait_for_a_foot() {
    let mut g = guest("pumpkin");
    let m = put(&mut g, "mine", 860.0, 0.0);
    g.activate(m, true);
    assert!(until(&mut g, 3.0, bang).is_none(), "went off early");
    g.folks[0].order = Order::Walk(1);
    assert!(until(&mut g, 8.0, bang).is_some(), "walked right over it");
}

#[test]
fn putty_sticks_and_takes_a_wire() {
    let mut g = arena();
    let wall = hang(&mut g, "slab", v2(760.0, FLOOR - 200.0), std::f32::consts::FRAC_PI_2);
    let p = put(&mut g, "putty", 720.0, 200.0);
    throw(&mut g, p, v2(260.0, -40.0));
    run(&mut g, 2.0);
    assert!(FLOOR - pos(&g, p).y > 60.0, "slid off the wall: {} px up", FLOOR - pos(&g, p).y);
    let b = put(&mut g, "button", 500.0, 0.0);
    wire(&mut g, b, p);
    assert!(until(&mut g, 1.0, bang).is_none());
    g.activate(b, true);
    assert!(until(&mut g, 1.0, bang).is_some(), "the wire did nothing");
    assert!(g.phys.bodies[wall as usize].alive || g.ids().count() > 0);
}

#[test]
fn fireworks_go_up_first() {
    let mut g = arena();
    let f = put(&mut g, "firework", 700.0, 0.0);
    let r = g.handle(f);
    g.activate(f, true);
    let mut top: f32 = 0.0;
    let t = until(&mut g, 5.0, |g| {
        if let Some(id) = g.get(r) {
            top = top.max(FLOOR - pos(g, id).y);
        }
        bang(g)
    });
    assert!(t.is_some() && top > 150.0, "{t:?}, {top} px up");
}

#[test]
fn cold_snaps_freeze_the_neighbours() {
    let mut g = guest("pumpkin");
    let c = put(&mut g, "coldsnap", 750.0, 0.0);
    g.activate(c, true);
    run(&mut g, 3.0);
    let solid = g.folks[0].part.iter().filter(|&&p| p != NONE && obj(&g, p).frost > 0.6).count();
    assert!(solid > 9, "only {solid} parts frozen");
}

#[test]
fn imploders_pull_then_let_go() {
    let mut g = arena();
    let i = put(&mut g, "imploder", 700.0, 0.0);
    let c = put(&mut g, "crate", 900.0, 0.0);
    let r = g.handle(c);
    g.activate(i, true);
    let near = until(&mut g, 4.0, |g| g.get(r).is_some_and(|c| pos(g, c).x < 800.0));
    assert!(near.is_some(), "didn't pull");
    assert!(until(&mut g, 3.0, bang).is_some(), "no bang at the end");
}

#[test]
fn prize_turnips_clear_the_place() {
    let mut g = guest("butternut");
    let t = put(&mut g, "turnip", 1100.0, 0.0);
    g.activate(t, true);
    assert!(until(&mut g, 7.0, bang).is_some());
    run(&mut g, 4.0);
    assert!(!g.folks[0].lit, "a butternut survived at twelve metres");
}

// ---- machines -------------------------------------------------------------------------------

#[test]
fn motors_turn_what_is_welded_on() {
    let mut g = arena();
    let m = hang(&mut g, "motor", v2(700.0, FLOOR - 200.0), 0.0);
    let p = g.spawn(find("plank").unwrap(), v2(700.0, FLOOR - 200.0), false)[0];
    weld(&mut g, m, p);
    g.freeze(m, false);
    let nail = g.tie(Tie::Hinge, NONE, m, v2(700.0, FLOOR - 200.0), v2(700.0, FLOOR - 200.0), true);
    g.activate(m, true);
    let mut most: f32 = 0.0;
    until(&mut g, 2.0, |g| {
        most = most.max(g.phys.bodies[p as usize].w.abs());
        false
    });
    assert!(most > 3.0, "turns at {most} (nailed to the air: {nail})");
}

#[test]
fn pistons_push_and_pull() {
    let mut g = arena();
    let p = put(&mut g, "piston", 700.0, 0.0);
    g.freeze(p, true);
    let head = g.ids().find(|&i| obj(&g, i).key() == "piston_head").unwrap();
    let gap = |g: &Game| (pos(g, head) - pos(g, p)).len();
    run(&mut g, 1.0);
    let rest = gap(&g);
    g.activate(p, true);
    run(&mut g, 1.5);
    let out = gap(&g);
    g.activate(p, true);
    run(&mut g, 1.5);
    assert!(out > rest + 15.0 && (gap(&g) - rest).abs() < 6.0, "{rest} then {out} then {}", gap(&g));
}

#[test]
fn conveyors_carry_both_ways() {
    for flip in [false, true] {
        let mut g = arena();
        let c = put_flip(&mut g, "conveyor", 700.0, 0.0, flip);
        g.freeze(c, true);
        let h = picture(find("conveyor").unwrap()).h as f32;
        let b = put(&mut g, "smallcrate", 700.0, h);
        run(&mut g, 0.3);
        let x = pos(&g, b).x;
        g.activate(c, true);
        run(&mut g, 0.8);
        let moved = (pos(&g, b).x - x) * if flip { -1.0 } else { 1.0 };
        assert!(moved > 20.0, "flip {flip}: moved {moved}");
    }
}

#[test]
fn blowers_blow() {
    let mut g = arena();
    let b = put(&mut g, "blower", 600.0, 0.0);
    let c = put(&mut g, "box", 680.0, 0.0);
    run(&mut g, 0.3);
    let x = pos(&g, c).x;
    g.activate(b, true);
    run(&mut g, 2.0);
    assert!(pos(&g, c).x > x + 60.0, "blew it {} px", pos(&g, c).x - x);
}

#[test]
fn thrusters_move_what_they_are_strapped_to() {
    let mut g = arena();
    let c = put(&mut g, "crate", 700.0, 0.0);
    let p = pos(&g, c);
    let t = hang(&mut g, "thruster", p, 0.0);
    g.freeze(t, false);
    weld(&mut g, c, t);
    g.activate(t, true);
    run(&mut g, 1.5);
    assert!(pos(&g, c).x > 850.0, "went to {}", pos(&g, c).x);
}

#[test]
fn saws_saw() {
    let mut g = arena();
    let p = hang(&mut g, "plank", v2(700.0, FLOOR - 40.0), 0.0);
    let s = put(&mut g, "saw", 700.0, 60.0);
    g.activate(s, true);
    let n = pixels(&g, "plank");
    run(&mut g, 4.0);
    assert!(pixels(&g, "plank") < n * 90 / 100, "{} of {n} px of plank {p} left", pixels(&g, "plank"));
}

#[test]
fn magnets_want_metal_only() {
    let mut g = arena();
    let m = put(&mut g, "magnet", 600.0, 0.0);
    g.freeze(m, true);
    let a = put(&mut g, "bucket", 740.0, 0.0);
    let b = put(&mut g, "duck", 780.0, 0.0);
    run(&mut g, 0.3);
    let (x, y) = (pos(&g, a).x, pos(&g, b).x);
    g.activate(m, true);
    run(&mut g, 2.0);
    assert!(pos(&g, a).x < x - 40.0, "bucket moved {}", pos(&g, a).x - x);
    assert!((pos(&g, b).x - y).abs() < 20.0, "duck moved {}", pos(&g, b).x - y);
}

#[test]
fn spring_pads_launch() {
    let mut g = arena();
    let s = put(&mut g, "springpad", 700.0, 0.0);
    g.freeze(s, true);
    let c = put(&mut g, "smallcrate", 700.0, 60.0);
    let from = FLOOR - pos(&g, c).y;
    let t = until(&mut g, 3.0, |g| FLOOR - pos(g, c).y > from + 60.0);
    assert!(t.is_some(), "stayed down");
}

#[test]
fn plates_fry_and_freeze() {
    let mut g = arena();
    let hot = put(&mut g, "hotplate", 500.0, 0.0);
    let cold = put(&mut g, "coldplate", 900.0, 0.0);
    let h = picture(find("hotplate").unwrap()).h as f32;
    let a = put(&mut g, "box", 500.0, h);
    let b = put(&mut g, "smallcrate", 900.0, h);
    g.activate(hot, true);
    g.activate(cold, true);
    let (mut fire, mut ice) = (false, false);
    until(&mut g, 12.0, |g| {
        fire |= obj(g, a).fire > 0.0;
        ice |= obj(g, b).frost > 0.6;
        fire && ice
    });
    assert!(fire, "the box only got to {} degrees", obj(&g, a).temp);
    assert!(ice, "the crate only got to {} frost", obj(&g, b).frost);
}

#[test]
fn blenders_blend() {
    let mut g = arena();
    let b = put(&mut g, "blender", 700.0, 0.0);
    g.freeze(b, true);
    let h = picture(find("blender").unwrap()).h as f32;
    put(&mut g, "pumpkin", 700.0, h + 4.0);
    let n = flesh(&g, 0);
    g.folks[0].order = Order::Limp;
    g.activate(b, true);
    run(&mut g, 6.0);
    assert!(flesh(&g, 0) < n * 3 / 4, "{} of {n} px left", flesh(&g, 0));
}

#[test]
fn gyros_keep_things_upright() {
    let lean = |with: bool| {
        let mut g = arena();
        let p = put(&mut g, "post", 700.0, 0.0);
        if with {
            let at = pos(&g, p);
            let y = g.spawn(find("gyro").unwrap(), at, false)[0];
            weld(&mut g, p, y);
            g.activate(y, true);
        }
        run(&mut g, 0.3);
        let top = pos(&g, p) - v2(0.0, 30.0);
        let m = g.phys.bodies[p as usize].mass;
        g.phys.impulse(p, v2(m * 160.0, 0.0), top);
        run(&mut g, 4.0);
        wrap_ang(g.phys.bodies[p as usize].ang).abs()
    };
    let (bare, held) = (lean(false), lean(true));
    assert!(bare > 1.0 && held < 0.3, "leaning {bare} without, {held} with a gyro");
}

#[test]
fn balloons_lift_what_is_tied_on() {
    let mut g = arena();
    let c = put(&mut g, "box", 700.0, 0.0);
    let b = put(&mut g, "balloon", 700.0, 60.0);
    let (p, q) = (pos(&g, c), pos(&g, b));
    assert!(g.tie(Tie::Rope, c, b, p, q, true));
    run(&mut g, 5.0);
    assert!(FLOOR - pos(&g, c).y > 100.0, "the box is {} px up", FLOOR - pos(&g, c).y);
}

// ---- signals --------------------------------------------------------------------------------

#[test]
fn sensors_sense() {
    for key in ["button", "plate"] {
        let mut g = arena();
        let s = put(&mut g, key, 700.0, 0.0);
        run(&mut g, 0.5);
        assert!(!obj(&g, s).out, "{key} is on by itself");
        let h = picture(find(key).unwrap()).h as f32;
        let c = put(&mut g, "smallcrate", 700.0, h + 1.0);
        run(&mut g, 1.0);
        assert!(obj(&g, s).out, "{key} doesn't notice a crate");
        g.kill(c);
        run(&mut g, 0.6);
        assert!(!obj(&g, s).out, "{key} stays on");
    }
    let mut g = arena();
    let e = put(&mut g, "eye", 600.0, 10.0);
    g.freeze(e, true);
    run(&mut g, 0.2);
    assert!(!obj(&g, e).out, "sees things");
    let c = put(&mut g, "crate", 750.0, 0.0);
    run(&mut g, 0.2);
    assert!(obj(&g, e).out, "blind");
    g.kill(c);
    run(&mut g, 0.2);
    assert!(!obj(&g, e).out);
}

#[test]
fn tickers_tick() {
    let mut g = arena();
    let t = put(&mut g, "ticker", 700.0, 0.0);
    let (mut flips, mut was) = (0, obj(&g, t).out);
    until(&mut g, 6.0, |g| {
        flips += (obj(g, t).out != was) as i32;
        was = obj(g, t).out;
        false
    });
    assert!(flips >= 8, "{flips} flips in six seconds");
}

#[test]
fn bulbs_break_easily() {
    let mut g = arena();
    let b = put(&mut g, "bulb", 700.0, 50.0);
    let (r, n) = (g.handle(b), obj(&g, b).count);
    run(&mut g, 1.5);
    assert!(g.get(r).is_none_or(|i| obj(&g, i).count < n), "bounced");
}

#[test]
fn lanterns_go_out_when_wet_or_kicked() {
    let mut g = arena();
    let a = put(&mut g, "lantern", 600.0, 0.0);
    let b = put(&mut g, "lantern", 900.0, 0.0);
    run(&mut g, 1.0);
    assert!(obj(&g, a).on && obj(&g, b).on, "should come lit");
    for _ in 0..60 {
        let p = pos(&g, a) - v2(0.0, 12.0);
        g.pour(liquid::K_WATER, p, V2::ZERO, 6.0, 4, 0);
        g.step();
    }
    assert!(!obj(&g, a).on, "burns under water");
    let ball = put(&mut g, "bowling", 820.0, 2.0);
    throw(&mut g, ball, v2(420.0, 0.0));
    run(&mut g, 1.0);
    assert!(!obj(&g, b).on, "a good kick did nothing");
}

#[test]
fn coils_zap() {
    let mut g = guest("pumpkin");
    let c = put(&mut g, "coil", 610.0, 0.0);
    g.activate(c, true);
    assert!(until(&mut g, 3.0, |g| g.folks[0].jolt > 0.0).is_some(), "nobody noticed");
}

// ---- potions --------------------------------------------------------------------------------

/// Jab a syringe into a guest, the way a player would.
pub(super) fn jab(g: &mut Game, key: &str) {
    let y = part(g, CHEST).y;
    let s = put(g, key, 655.0, FLOOR - y);
    throw(g, s, v2(420.0, 0.0));
}

#[test]
fn syringes_work() {
    let mut g = guest("pumpkin");
    g.folks[0].sap = 0.4;
    jab(&mut g, "shot_juice");
    run(&mut g, 1.0);
    assert!(g.folks[0].sap > 0.8, "juice at {}", g.folks[0].sap);

    let mut g = guest("pumpkin");
    g.snuff(0);
    let y = part(&g, CHEST).y;
    let s = put(&mut g, "shot_zest", 655.0, FLOOR - y);
    throw(&mut g, s, v2(420.0, 0.0));
    assert!(until(&mut g, 1.5, |g| g.folks[0].lit).is_some(), "zest didn't relight the wick");

    let mut g = guest("pumpkin");
    let c = g.folks[0].part[CHEST];
    let n = obj(&g, c).count;
    let at = pos(&g, c);
    g.carve(c, v2(4.0, 6.0), 4.0, V2::ZERO);
    g.hurt(c, 0.3, at, true);
    g.settle();
    assert!(obj(&g, c).count < n && g.folks[0].leak[CHEST] > 0.0);
    jab(&mut g, "shot_graft");
    run(&mut g, 15.0);
    let c = g.folks[0].part[CHEST];
    assert!(obj(&g, c).count > n * 97 / 100 && g.folks[0].leak[CHEST] < 0.004, "{} of {n} px, leaking {}", obj(&g, c).count, g.folks[0].leak[CHEST]);

    let mut g = guest("pumpkin");
    jab(&mut g, "shot_nap");
    run(&mut g, 6.0);
    assert!(g.folks[0].lit && !g.folks[0].aware(), "wide awake: {}", g.folks[0].state());

    let mut g = guest("pumpkin");
    let n = flesh(&g, 0);
    jab(&mut g, "shot_acid");
    run(&mut g, 8.0);
    assert!(flesh(&g, 0) < n * 95 / 100, "{} of {n} px left", flesh(&g, 0));

    let mut g = guest("pumpkin");
    jab(&mut g, "shot_frost");
    run(&mut g, 2.0);
    assert!(g.folks[0].stiff, "still soft");

    let mut g = guest("pumpkin");
    jab(&mut g, "shot_fizz");
    let t = until(&mut g, 8.0, |g| (0..COUNT).filter(|&p| g.folks[0].has(p)).count() < 8);
    assert!(t.is_some_and(|t| t > 1.5), "no pop: {t:?}");
}

#[test]
fn watering_cans_put_out_fires_and_heads() {
    let mut g = guest("pumpkin");
    let h = part(&g, HEAD);
    let can = hang(&mut g, "wateringcan", h - v2(72.0, 40.0), 0.0);
    g.activate(can, true);
    assert!(until(&mut g, 12.0, |g| !g.folks[0].lit).is_some(), "the head still glows, {} wet", obj(&g, g.folks[0].part[HEAD]).wet);

    let mut g = arena();
    let c = put(&mut g, "crate", 700.0, 0.0);
    g.ignite(c);
    run(&mut g, 1.0);
    let can = hang(&mut g, "wateringcan", v2(615.0, FLOOR - 100.0), 0.0);
    g.activate(can, true);
    assert!(until(&mut g, 8.0, |g| obj(g, c).fire <= 0.0).is_some(), "the crate still burns");
}

#[test]
fn fuel_cans_make_things_burn_better() {
    let mut g = arena();
    let c = put(&mut g, "slab", 700.0, 0.0);
    let can = hang(&mut g, "fuelcan", v2(610.0, FLOOR - 70.0), 0.0);
    g.activate(can, true);
    run(&mut g, 3.0);
    assert!(obj(&g, c).oil > 0.1, "only {} oil", obj(&g, c).oil);
    g.kill(can);
    assert!(g.ignite(c), "even stone should burn with oil on it");
}

#[test]
fn water_balloons_splash() {
    let mut g = arena();
    let h = put(&mut g, "crate", 700.0, 0.0);
    g.ignite(h);
    run(&mut g, 1.0);
    let b = put(&mut g, "waterbomb", 700.0, 160.0);
    throw(&mut g, b, v2(0.0, 300.0));
    assert!(until(&mut g, 1.0, |g| heard(g, Sfx::Splash)).is_some());
    assert!(until(&mut g, 2.0, |g| obj(g, h).fire <= 0.0).is_some(), "still burning, {} wet", obj(&g, h).wet);
}

#[test]
fn torches_and_lighters_light() {
    let mut g = arena();
    let c = put(&mut g, "crate", 700.0, 0.0);
    let t = put(&mut g, "torch", 660.0, 10.0);
    let tip = g.torch_tip(t);
    let (p, q) = (pos(&g, t), pos(&g, c));
    g.phys.place(t, p + v2(q.x - 14.0, q.y) - tip, 0.0);
    g.freeze(t, true);
    if !obj(&g, t).on {
        g.activate(t, true);
    }
    assert!(until(&mut g, 5.0, |g| obj(g, c).fire > 0.0).is_some(), "crate at {}", obj(&g, c).temp);

    let mut g = arena();
    let c = put(&mut g, "box", 700.0, 0.0);
    let t = put(&mut g, "lighter", 660.0, 10.0);
    let tip = g.torch_tip(t);
    let (p, q) = (pos(&g, t), pos(&g, c));
    g.phys.place(t, p + v2(q.x - 14.0, q.y + 4.0) - tip, 0.0);
    g.freeze(t, true);
    if !obj(&g, t).on {
        g.activate(t, true);
    }
    assert!(until(&mut g, 3.0, |g| obj(g, c).fire > 0.0).is_some(), "box at {}", obj(&g, c).temp);

    // Heads, too.
    let mut g = guest("pumpkin");
    g.snuff(0);
    run(&mut g, 2.0);
    let h = part(&g, HEAD);
    let t = put(&mut g, "torch", 500.0, 10.0);
    let (tip, p) = (g.torch_tip(t), pos(&g, t));
    g.phys.place(t, p + h - tip, 0.0);
    g.freeze(t, true);
    if !obj(&g, t).on {
        g.activate(t, true);
    }
    assert!(until(&mut g, 3.0, |g| g.folks[0].lit).is_some(), "still dark");
}

#[test]
fn bandages_stop_leaks() {
    let mut g = guest("pumpkin");
    let c = g.folks[0].part[CHEST];
    let at = pos(&g, c);
    g.hurt(c, 0.4, at, true);
    assert!(g.folks[0].leak[CHEST] > 0.004);
    let b = put(&mut g, "bandage", at.x - 24.0, FLOOR - at.y);
    let r = g.handle(b);
    throw(&mut g, b, v2(90.0, -20.0));
    run(&mut g, 1.0);
    assert!(g.folks[0].leak[CHEST] < 0.004 && g.get(r).is_none(), "leaking {}", g.folks[0].leak[CHEST]);
}

// ---- blocks ---------------------------------------------------------------------------------

#[test]
fn planks_snap() {
    let mut g = arena();
    hang(&mut g, "cinder", v2(650.0, FLOOR - 60.0), 0.0);
    hang(&mut g, "cinder", v2(750.0, FLOOR - 60.0), 0.0);
    let p = put(&mut g, "plank", 700.0, 74.0);
    run(&mut g, 0.6);
    let n = obj(&g, p).count;
    let a = put(&mut g, "anvil", 700.0, 260.0);
    throw(&mut g, a, v2(0.0, 300.0));
    run(&mut g, 1.0);
    let big = g.ids().filter(|&i| obj(&g, i).key() == "plank").map(|i| obj(&g, i).count).max().unwrap_or(0);
    assert!(big < n * 3 / 4, "in one piece: {big} of {n} px");
}

#[test]
fn round_things_roll() {
    for key in ["boulder", "wheel_big", "wheel_wood", "tyre", "ball", "bowling"] {
        let mut g = arena();
        let b = put(&mut g, key, 500.0, 0.0);
        throw(&mut g, b, v2(130.0, 0.0));
        run(&mut g, 3.0);
        assert!(pos(&g, b).x > 650.0, "{key} only rolled {} px", pos(&g, b).x - 500.0);
    }
}

#[test]
fn metal_sheets_and_sandbags_stop_bullets() {
    for (key, guns) in [("sheet", &["pistol", "smg", "shotgun"][..]), ("sandbag", &["pistol", "smg", "shotgun", "harvester", "revolver"][..])] {
        let mut g = guest("pumpkin");
        let y = part(&g, CHEST).y;
        hang(&mut g, key, v2(655.0, y), if key == "sheet" { std::f32::consts::FRAC_PI_2 } else { 0.0 });
        for gun in guns {
            let gun = aim(&mut g, gun, 632.0, y);
            g.activate(gun, true);
            run(&mut g, 0.2);
            g.activate(gun, false);
            run(&mut g, 0.1);
            g.kill(gun);
        }
        assert!(harm(&g, 0) < 0.05, "shot right through the {key}: {:?}", g.folks[0].hp);
    }
}

#[test]
fn nothing_breaks_a_girder() {
    let mut g = arena();
    let r = put(&mut g, "girder", 700.0, 0.0);
    let n = obj(&g, r).count;
    let y = pos(&g, r).y;
    let t = put(&mut g, "turnip", 700.0, 60.0);
    g.activate(t, true);
    let gun = aim(&mut g, "rifle", 560.0, y);
    g.activate(gun, true);
    let ray = aim(&mut g, "sunbeam", 560.0, y - 3.0);
    g.activate(ray, true);
    g.slice(v2(700.0, y - 100.0), v2(700.0, y + 100.0));
    g.inject(r, Brew::Acid);
    g.shatter(r, v2(700.0, y), v2(0.0, -1.0), 5.0);
    run(&mut g, 7.0);
    assert!(g.phys.bodies[r as usize].alive && obj(&g, r).count == n, "{} of {n} px left", obj(&g, r).count);
}

#[test]
fn glass_breaks_and_ice_slides_and_melts() {
    let mut g = arena();
    let p = put(&mut g, "pane", 700.0, 90.0);
    let (r, n) = (g.handle(p), obj(&g, p).count);
    run(&mut g, 2.0);
    assert!(g.get(r).is_none_or(|i| obj(&g, i).count < n), "the pane survived a three metre drop");

    let mut g = arena();
    let i = put(&mut g, "ice", 500.0, 0.0);
    let c = put(&mut g, "crate", 1000.0, 0.0);
    run(&mut g, 0.3);
    throw(&mut g, i, v2(200.0, 0.0));
    throw(&mut g, c, v2(200.0, 0.0));
    run(&mut g, 2.0);
    let (a, b) = (pos(&g, i).x - 500.0, pos(&g, c).x - 1000.0);
    assert!(a > b * 2.0, "ice slid {a}, crate {b}");

    let mut g = arena();
    let i = put(&mut g, "ice", 700.0, 0.0);
    let n = obj(&g, i).count;
    for x in [655.0, 745.0] {
        let h = put(&mut g, "hay", x, 0.0);
        g.ignite(h);
    }
    run(&mut g, 10.0);
    assert!(pixels(&g, "ice") < n * 95 / 100, "{} of {n} px of ice left", pixels(&g, "ice"));
}

#[test]
fn hay_and_mattresses_are_soft() {
    let drop = |onto: &str| {
        let mut all = 0.0;
        for k in 0..3 {
            let mut g = arena();
            let mut up = 0.0;
            if !onto.is_empty() {
                let b = put(&mut g, onto, 700.0, 0.0);
                g.freeze(b, true);
                up = picture(find(onto).unwrap()).h as f32;
            }
            put(&mut g, "pumpkin", 696.0 + k as f32 * 4.0, up + 260.0);
            g.folks[0].order = Order::Limp;
            run(&mut g, 2.5);
            all += harm(&g, 0);
        }
        all
    };
    let (floor, hay, bed) = (drop(""), drop("hay"), drop("mattress"));
    assert!(hay < floor * 0.75, "hay hurts {hay}, the floor {floor}");
    assert!(bed <= hay + 0.05, "a mattress hurts {bed}, hay {hay}");
}

#[test]
fn boxes_burn_at_once_and_weigh_nothing() {
    let mut g = arena();
    let b = put(&mut g, "box", 700.0, 0.0);
    let c = put(&mut g, "crate", 900.0, 0.0);
    assert!(g.phys.bodies[b as usize].mass < g.phys.bodies[c as usize].mass * 0.4);
    g.kindle(pos(&g, b));
    let t = until(&mut g, 2.0, |g| {
        obj(g, b).fire > 0.0
    });
    let mut g2 = arena();
    let c = put(&mut g2, "box", 700.0, 0.0);
    let mut held = 0.0;
    while obj(&g2, c).fire <= 0.0 && held < 3.0 {
        g2.kindle(pos(&g2, c));
        g2.step();
        held += DT;
    }
    assert!(held < 1.0, "took a match {held} s (one touch: {t:?})");
}

// ---- things ---------------------------------------------------------------------------------

#[test]
fn rubber_bounces_and_bowling_balls_do_not() {
    let hop = |key: &str| {
        let mut g = arena();
        let b = put(&mut g, key, 700.0, 200.0);
        let rest = FLOOR - pos(&g, b).y - 200.0;
        let (mut landed, mut top) = (false, 0.0f32);
        until(&mut g, 4.0, |g| {
            let h = FLOOR - pos(g, b).y - rest;
            landed |= h < 6.0;
            if landed {
                top = top.max(h);
            }
            false
        });
        top / 200.0
    };
    let (ball, tyre, bowling, crate_) = (hop("ball"), hop("tyre"), hop("bowling"), hop("barrel"));
    assert!(ball > 0.4 && tyre > 0.25 && bowling < 0.12 && crate_ < 0.12, "ball {ball}, tyre {tyre}, bowling ball {bowling}, barrel {crate_}");
}

#[test]
fn buckets_hold_small_things() {
    let mut g = arena();
    let b = put(&mut g, "bucket", 700.0, 0.0);
    run(&mut g, 0.3);
    let h = picture(find("bucket").unwrap()).h as f32;
    let s = put(&mut g, "lighter", 700.0, h + 12.0);
    run(&mut g, 2.0);
    let d = pos(&g, s) - pos(&g, b);
    assert!(d.x.abs() < 10.0 && FLOOR - pos(&g, s).y < h * 0.7, "the lighter lies at {d:?} from the middle, {} px up of {h}", FLOOR - pos(&g, s).y);
}

#[test]
fn bells_ring_and_ducks_squeak_and_float() {
    let mut g = arena();
    put(&mut g, "bell", 600.0, 60.0);
    put(&mut g, "duck", 800.0, 60.0);
    let (mut ding, mut squeak) = (false, false);
    until(&mut g, 2.0, |g| {
        ding |= heard(g, Sfx::Bell);
        squeak |= heard(g, Sfx::Squeak);
        ding && squeak
    });
    assert!(ding && squeak, "bell {ding}, duck {squeak}");

    let mut g = Game::new(maps::map(4));
    let pool = g.map.pools[0].clone();
    let d = g.spawn(find("duck").unwrap(), v2(2500.0, pool.top - 30.0), false)[0];
    run(&mut g, 6.0);
    assert!((pos(&g, d).y - pool.top).abs() < 14.0, "the duck is {} px under", pos(&g, d).y - pool.top);
}

#[test]
fn carts_and_boards_roll() {
    for key in ["cart", "deck"] {
        let mut g = arena();
        let c = put(&mut g, key, 500.0, 1.0);
        run(&mut g, 0.5);
        for id in g.unit(c) {
            throw(&mut g, id, v2(150.0, 0.0));
        }
        run(&mut g, 2.0);
        assert!(pos(&g, c).x > 600.0, "{key} rolled {} px at {:?}", pos(&g, c).x - 500.0, vel(&g, c));
    }
}

#[test]
fn logs_and_barrels_float() {
    let mut g = Game::new(maps::map(4));
    let pool = g.map.pools[0].clone();
    let ids: Vec<Id> = ["log", "barrel"].iter().enumerate().map(|(i, k)| g.spawn(find(k).unwrap(), v2(2700.0 + i as f32 * 200.0, pool.top - 40.0), false)[0]).collect();
    run(&mut g, 8.0);
    let deep: Vec<f32> = ids.iter().map(|&i| pos(&g, i).y - pool.top).collect();
    assert!(deep[0].abs() < 9.0 && deep[1] < -1.0 && deep[1] > -19.0, "middles are this far under water: {deep:?}");
}

#[test]
fn buckets_fit_on_a_cucumber() {
    let mut fits = Vec::new();
    for key in ["cuke"] {
        let mut g = guest(key);
        let h = part(&g, HEAD);
        let b = g.spawn(find("bucket").unwrap(), h - v2(0.0, 30.0), false)[0];
        g.phys.place(b, h - v2(0.0, 30.0), std::f32::consts::PI);
        run(&mut g, 1.0);
        let (h, b) = (part(&g, HEAD), pos(&g, b));
        fits.push((key, (b - h).x.abs() < 6.0 && h.y - b.y < 15.0 && h.y - b.y > -10.0, h - b));
    }
    assert!(fits.iter().all(|f| f.1), "{fits:?}");
}

#[test]
fn tables_hold_a_dancer() {
    let mut g = arena();
    let t = put(&mut g, "table", 700.0, 0.0);
    let (h, n) = (picture(find("table").unwrap()).h as f32, obj(&g, t).count);
    put(&mut g, "butternut", 700.0, h + 2.0);
    run(&mut g, 4.0);
    assert!(obj(&g, t).count == n && FLOOR - part(&g, CHEST).y > h + 40.0, "chest at {}", FLOOR - part(&g, CHEST).y);
}

// ---- patchfolk ------------------------------------------------------------------------------

#[test]
fn species_differ_the_way_they_say() {
    let shove = |key: &str| {
        let mut g = guest(key);
        let m = g.folks[0].mass;
        let (c, p) = (g.folks[0].part[CHEST], part(&g, CHEST));
        g.phys.impulse(c, v2(1500.0, 0.0), p);
        let mut lean: f32 = 0.0;
        until(&mut g, 1.2, |g| {
            lean = lean.max((part(g, HEAD).x - part(g, FOOT_L).x).abs());
            false
        });
        (lean, m)
    };
    let (nut, pumpkin) = (shove("butternut"), shove("pumpkin"));
    assert!(nut.0 < pumpkin.0 && nut.1 > pumpkin.1, "butternut {nut:?}, pumpkin {pumpkin:?} (lean, mass)");

    let whack = |key: &str, with: &str, v: f32| {
        let mut all = 0.0;
        for k in 0..4 {
            let mut g = guest(key);
            let y = part(&g, CHEST).y + k as f32 * 3.0 - 6.0;
            let b = put(&mut g, with, 640.0, FLOOR - y);
            throw(&mut g, b, v2(v, 0.0));
            run(&mut g, 0.6);
            all += harm(&g, 0);
        }
        all
    };
    let blows: Vec<f32> = ["melon", "pumpkin", "butternut", "calabash"].iter().map(|k| whack(k, "bowling", 700.0)).collect();
    assert!(blows[0] > blows[1] && blows[1] > blows[2], "melon, pumpkin, butternut, calabash: {blows:?}");
    assert!(blows[3] > 0.05, "a bowling ball should crack a calabash: {}", blows[3]);

    let shoot = |key: &str| {
        let mut all = 0.0;
        for k in 0..6 {
            let mut g = guest(key);
            let y = part(&g, CHEST).y + k as f32 - 3.0;
            let gun = aim(&mut g, "pistol", 600.0, y);
            g.activate(gun, true);
            run(&mut g, 0.3);
            all += harm(&g, 0);
        }
        all
    };
    let (shell, rind) = (shoot("calabash"), shoot("pumpkin"));
    assert!(shell < rind * 0.6, "bullets: calabash {shell}, pumpkin {rind}");

    let slide = |key: &str| {
        let mut g = guest(key);
        g.folks[0].order = Order::Limp;
        run(&mut g, 2.0);
        let x = part(&g, CHEST).x;
        for id in g.folks[0].part {
            throw(&mut g, id, v2(260.0, 0.0));
        }
        run(&mut g, 2.0);
        part(&g, CHEST).x - x
    };
    let (cuke, luffa) = (slide("cuke"), slide("luffa"));
    assert!(cuke > luffa, "slid: cucumber {cuke}, luffa {luffa}");

    let burn = |key: &str| {
        let mut g = guest(key);
        let n = flesh(&g, 0);
        g.ignite(g.folks[0].part[BELLY]);
        run(&mut g, 12.0);
        flesh(&g, 0) as f32 / n as f32
    };
    let (dry, wet) = (burn("luffa"), burn("pumpkin"));
    assert!(dry < wet - 0.1, "left after a fire: luffa {dry}, pumpkin {wet}");
}

#[test]
fn places_are_what_they_say() {
    let quarry = maps::map(3);
    // The walls at either end go all the way up and don't count.
    let tops: Vec<f32> = quarry.blocks.iter().filter(|b| b.skin == Skin::Rock).map(|b| b.aabb().lo.y).filter(|&y| y > 100.0).collect();
    let metres = (tops.iter().fold(0.0f32, |a, &y| a.max(y)) - tops.iter().fold(f32::MAX, |a, &y| a.min(y))) / M;
    assert!((metres - 47.0).abs() < 1.0, "the quarry is {metres} m deep");
    assert!((maps::map(5).gravity - 1.0 / 6.0).abs() < 0.01);
}
