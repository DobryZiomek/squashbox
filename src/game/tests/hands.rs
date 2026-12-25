//! In hand: whatever is held turns when it is told to, and stays exactly as it was left.

use super::*;

/// Full speed of a turn, in radians a second.
const QUICK: f32 = 4.4;

/// How a thing behaved in hand. Angles in degrees.
#[derive(Debug, Default, Clone, Copy)]
struct Seen {
    /// Difference between the turn asked for and the turn made.
    off: f32,
    /// How far it went on after the key was let go, and how fast it still turned a moment later.
    over: f32,
    still: f32,
    /// How far it swung while being waved about, and how far off it was afterwards.
    sway: f32,
    sag: f32,
    /// Spin left after letting go in the middle of a turn.
    spin: f32,
}

/// The point of an object that is furthest from its middle: the hardest place to hold it by.
fn tip(g: &Game, id: Id) -> V2 {
    let o = &g.objs[id as usize];
    let mid = pos(g, id);
    let mut best = (0.0, mid);
    for y in 0..o.spr.h as i32 {
        for x in 0..o.spr.w as i32 {
            if o.spr.get(x, y) != 0 {
                let p = g.from_px(id, v2(x as f32 + 0.5, y as f32 + 0.5));
                if (p - mid).len() > best.0 {
                    best = ((p - mid).len(), p);
                }
            }
        }
    }
    best.1
}

/// Furthest anybody is from the posture that is being held.
fn astray(g: &Game) -> f32 {
    let Some(h) = &g.grab else { return f32::NAN };
    let Some(a) = h.hold else { return f32::NAN };
    let off = |id: Id, want: f32| wrap_ang(g.phys.bodies[id as usize].ang - want).abs().to_degrees();
    h.pose.iter().filter_map(|p| Some(off(g.get(p.0)?, a + p.1?))).fold(off(h.body, a), f32::max)
}

/// How fast all of it goes round as a whole.
fn whirl(g: &Game, id: Id) -> f32 {
    let all: Vec<&Body> = g.unit(id).into_iter().map(|i| &g.phys.bodies[i as usize]).collect();
    let m: f32 = all.iter().map(|b| b.mass).sum();
    let c = all.iter().fold(V2::ZERO, |s, b| s + b.pos * b.mass) * (1.0 / m);
    let v = all.iter().fold(V2::ZERO, |s, b| s + b.vel * b.mass) * (1.0 / m);
    let (i, l) = all.iter().fold((0.0, 0.0), |s, b| (s.0 + b.inertia + b.mass * (b.pos - c).len2(), s.1 + b.inertia * b.w + b.mass * (b.pos - c).cross(b.vel - v)));
    l / i
}

fn turn(g: &mut Game, speed: f32, ticks: usize) {
    for _ in 0..ticks {
        if let Some(h) = &mut g.grab {
            h.turn = speed;
        }
        g.step();
        sane(g);
    }
}

/// Lift it, turn it, wave it about and let it go.
fn handle(g: &mut Game, id: Id, p: V2) -> Seen {
    let mut s = Seen::default();
    let ang = |g: &Game| g.phys.bodies[id as usize].ang;
    g.grab_at(id, p);
    assert!(g.grab.is_some(), "{} can't be held", g.objs[id as usize].key());
    turn(g, 0.0, 30);
    let from = ang(g);
    turn(g, QUICK, 30);
    s.off = (ang(g) - from - QUICK * 0.5).abs().to_degrees();
    for k in 0..45 {
        turn(g, 0.0, 1);
        s.over = s.over.max(astray(g));
        if k == 12 {
            s.still = g.phys.bodies[id as usize].w.abs().to_degrees();
        }
    }
    let home = g.grab.as_ref().unwrap().target;
    for k in 0..120 {
        g.grab.as_mut().unwrap().target = home + v2((k as f32 / 60.0 * 7.5).sin() * 110.0, 0.0);
        turn(g, 0.0, 1);
        s.sway = s.sway.max(astray(g));
    }
    g.grab.as_mut().unwrap().target = home;
    turn(g, 0.0, 45);
    s.sag = astray(g);
    turn(g, -QUICK, 20);
    g.let_go();
    s.spin = whirl(g, id).abs().to_degrees();
    s
}

#[test]
fn things_in_hand_turn_and_then_stay_put() {
    let mut all = Vec::new();
    for (i, item) in catalog::base().iter().enumerate() {
        if matches!(item.act, Act::Folk(_) | Act::Liquid(_)) {
            continue;
        }
        for by_tip in [false, true] {
            let mut g = arena();
            let ids = g.spawn(i as u16, v2(1000.0, 500.0), false);
            let id = ids[0];
            if !g.phys.bodies[id as usize].movable() {
                continue;
            }
            let p = if by_tip { tip(&g, id) } else { pos(&g, id) };
            all.push((item.key, by_tip, handle(&mut g, id, p)));
        }
    }
    let fine = |key: &str, s: &Seen| match key {
        // The ball at the end of it is meant to pull at the hand.
        "flail" => s.off < 5.0 && s.over < 7.0 && s.still < 3.0 && s.sway < 30.0 && s.sag < 6.0 && s.spin < 3.0,
        // Water slops about in it.
        "wateringcan" => s.off <= 4.0 && s.over <= 3.0 && s.still <= 3.0 && s.sway <= 3.0 && s.sag <= 0.5 && s.spin <= 3.0,
        _ => s.off <= 4.0 && s.over <= 3.0 && s.still <= 3.0 && s.sway <= 1.0 && s.sag <= 0.5 && (s.spin <= 3.0 || key == "balloon"),
    };
    let bad: Vec<_> = all.iter().filter(|(key, _, s)| !fine(key, s)).collect();
    assert!(bad.is_empty(), "these didn't do as they were told: {bad:#?}");
    assert!(all.len() > 190, "only tried {}", all.len());
}

#[test]
fn folk_in_hand_turn_in_one_piece() {
    let mut all = Vec::new();
    for s in 0..7 {
        for part in [HEAD, CHEST, FORE_R, SHIN_L, FOOT_R] {
            let mut g = arena();
            put(&mut g, items()[s].key, 1000.0, 1.0);
            run(&mut g, 0.3);
            let id = g.folks[0].part[part];
            let p = pos(&g, id);
            g.grab_at(id, p);
            // Up into the air first.
            for k in 0..60 {
                g.grab.as_mut().unwrap().target = p - v2(0.0, k as f32 * 4.0);
                turn(&mut g, 0.0, 1);
            }
            let p = pos(&g, id);
            all.push((items()[s].key, part, handle(&mut g, id, p)));
        }
    }
    let bad: Vec<_> = all.iter().filter(|(.., s)| s.off > 8.0 || s.over > 12.0 || s.still > 8.0 || s.sway > 5.0 || s.sag > 5.0 || s.spin > 25.0).collect();
    assert!(bad.is_empty(), "these didn't do as they were told: {bad:#?}");
}

/// A stick welded to something a hundred times its weight still goes where it's turned.
#[test]
fn a_light_handle_turns_a_heavy_machine() {
    let mut g = arena();
    let plank = put(&mut g, "plank", 1000.0, 300.0);
    let p = pos(&g, plank);
    let anvil = put(&mut g, "anvil", p.x + 34.0, FLOOR - p.y);
    let q = p + v2(24.0, 0.0);
    assert!(g.tie(Tie::Weld, plank, anvil, q, q, true));
    let at = p - v2(24.0, 0.0);
    let s = handle(&mut g, plank, at);
    assert!(s.off < 6.0 && s.sway < 3.0 && s.sag < 2.0, "{s:?}");
}

/// What comes off a thing in hand is free to fall and tumble like anything else.
#[test]
fn pieces_that_come_off_are_let_go() {
    let mut g = arena();
    let plank = put(&mut g, "plank", 1000.0, 300.0);
    let p = pos(&g, plank);
    g.grab_at(plank, p - v2(20.0, 0.0));
    turn(&mut g, QUICK, 20);
    turn(&mut g, 0.0, 30);
    let before: Vec<Id> = g.ids().collect();
    // Straight across, right through the middle.
    let (c, a) = (pos(&g, plank), g.phys.bodies[plank as usize].ang);
    let n = Rot::new(a).mul(v2(0.0, 40.0));
    assert!(g.slice(c - n, c + n) > 0);
    g.settle();
    turn(&mut g, 0.0, 40);
    let held = g.grab.as_ref().expect("the cut made the hand let go").body;
    let rest: Vec<Id> = g.ids().filter(|&i| i != held && (i == plank || !before.contains(&i))).collect();
    assert!(!rest.is_empty());
    for i in rest {
        let b = &g.phys.bodies[i as usize];
        assert!(b.drive.k == 0.0, "still keeps its angle in mid-air");
        assert!(b.pos.y > c.y + 60.0, "didn't fall: {:?}", b.pos);
    }
    g.let_go();
    assert!(g.ids().all(|i| g.phys.bodies[i as usize].drive.k == 0.0));
}

/// A torn-off limb takes the hand with it, and nobody is left stiff.
#[test]
fn letting_go_makes_nobody_a_statue() {
    let mut g = arena();
    put(&mut g, "pumpkin", 1000.0, 1.0);
    let knife = put(&mut g, "knife", 1020.0, 60.0);
    run(&mut g, 0.3);
    let hand = g.folks[0].part[FORE_R];
    assert!(g.give(knife, hand));
    let p = pos(&g, hand);
    g.grab_at(hand, p);
    turn(&mut g, QUICK, 30);
    assert!(g.grab.as_ref().unwrap().pose.iter().any(|q| g.get(q.0) == Some(knife)), "what they hold turns along");
    turn(&mut g, 0.0, 30);
    assert!(astray(&g) < 5.0);
    g.let_go();
    g.drop_held(0);
    run(&mut g, 0.1);
    assert!(g.phys.bodies[knife as usize].drive.k == 0.0, "the knife still keeps its angle");
    run(&mut g, 4.0);
    let up = wrap_ang(chest(&g, 0).ang).abs().to_degrees();
    assert!(up < 35.0 || g.folks[0].order == Order::Limp || !g.folks[0].aware(), "never got up again: {up}");
}

/// A blade that was turned while it was stuck in somebody still comes out.
#[test]
fn a_turned_knife_can_be_pulled_out() {
    let mut g = arena();
    put(&mut g, "pumpkin", 700.0, 1.0);
    run(&mut g, 0.4);
    let at = pos(&g, g.folks[0].part[CHEST]);
    let knife = put(&mut g, "knife", 640.0, FLOOR - at.y);
    g.phys.bodies[knife as usize].vel = v2(620.0, 0.0);
    run(&mut g, 0.3);
    assert!(g.links.iter().any(|l| l.tie == Tie::Stab && l.b == knife), "the knife bounced off");
    let p = pos(&g, knife);
    g.grab_at(knife, p);
    turn(&mut g, 0.6, 6);
    for k in 0..90 {
        g.grab.as_mut().unwrap().target = p + v2(-4.0 * k as f32, -10.0);
        turn(&mut g, 0.0, 1);
    }
    assert!(!g.links.iter().any(|l| l.tie == Tie::Stab), "couldn't pull it out");
}

/// Turned where they lie, things push themselves up. Nothing gets through the floor, and nothing breaks.
#[test]
fn turning_things_on_the_floor_is_harmless() {
    let mut broken = Vec::new();
    for item in catalog::base().iter().filter(|i| !matches!(i.act, Act::Liquid(_))) {
        for down in [0.0, 10.0] {
            let mut g = arena();
            let id = put(&mut g, item.key, 1000.0, 1.0);
            let folk = !g.folks.is_empty();
            let id = if folk { g.folks[0].part[CHEST] } else { id };
            run(&mut g, 0.5);
            if !g.objs[id as usize].real() || !g.phys.bodies[id as usize].movable() {
                continue;
            }
            let n = g.ids().count();
            let p = pos(&g, id);
            g.grab_at(id, p);
            g.grab.as_mut().unwrap().target = p + v2(0.0, down);
            for way in [1.0, 0.0, -1.0, 1.0] {
                for k in 0..45 {
                    turn(&mut g, way * super::tools::turning(k as f32 * DT), 1);
                }
            }
            for i in g.ids() {
                let q = g.phys.bodies[i as usize].pos;
                assert!(q.y < FLOOR + 2.0, "{} went into the floor: {q:?}", item.key);
            }
            g.let_go();
            if g.ids().count() != n || !g.objs[id as usize].real() {
                broken.push((item.key, down));
            }
        }
    }
    assert!(broken.is_empty(), "{broken:?}");
}