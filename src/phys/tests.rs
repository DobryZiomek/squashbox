use super::*;

const DT: f32 = 1.0 / 60.0;

pub fn arena() -> World {
    let mut w = World::new(Aabb::new(0.0, 0.0, 4096.0, 2048.0));
    let floor = [Poly::rect(0.0, 0.0, 4096.0, 200.0)];
    w.add_body(&BodyDef { pos: v2(0.0, 1800.0), polys: &floor, is_static: true, ..Default::default() });
    w
}

pub fn crate_at(w: &mut World, x: f32, y: f32, s: f32) -> u32 {
    let p = Poly::rect(-s / 2.0, -s / 2.0, s / 2.0, s / 2.0);
    let m = p.mass(0.03);
    w.add_body(&BodyDef { pos: v2(x, y), mass: m.mass, inertia: m.inertia, polys: &[p], ..Default::default() })
}

fn run(w: &mut World, steps: usize) {
    for _ in 0..steps {
        w.step(DT);
    }
}

#[test]
fn hull_of_a_square_is_a_square() {
    let mut pts: Vec<V2> = (0..=10).flat_map(|x| (0..=10).map(move |y| v2(x as f32, y as f32))).collect();
    let p = Poly::hull(&mut pts).unwrap();
    assert_eq!(p.n, 4);
    let m = p.mass(1.0);
    assert!((m.mass - 100.0).abs() < 1e-3);
    assert!((m.center - v2(5.0, 5.0)).len() < 1e-3);
    // Inertia of a square about its centre is m * s^2 / 6.
    assert!((m.inertia - 100.0 * 100.0 / 6.0).abs() < 0.5);
}

#[test]
fn hull_is_capped_at_eight_corners() {
    let mut pts: Vec<V2> = (0..64).map(|i| V2::from_ang(i as f32 * std::f32::consts::TAU / 64.0) * 20.0).collect();
    let p = Poly::hull(&mut pts).unwrap();
    assert!(p.n <= 8 && p.n >= 6);
    for i in 0..p.n {
        let e = p.v[(i + 1) % p.n] - p.v[i];
        assert!(e.dot(p.nrm[i]).abs() < 1e-3, "normals are perpendicular to edges");
        assert!(p.nrm[i].dot(p.v[i]) > 0.0, "normals point outwards");
    }
}

#[test]
fn grid_finds_exactly_the_overlaps() {
    let mut rng = Rng::new(7);
    let mut g = Grid::new(Aabb::new(0.0, 0.0, 1000.0, 1000.0));
    let boxes: Vec<Entry> = (0..400)
        .map(|i| {
            let p = v2(rng.range(-50.0, 1050.0), rng.range(-50.0, 1050.0));
            Entry { b: Aabb::around(p, rng.range(1.0, 90.0)), shape: i, body: i }
        })
        .collect();
    g.rebuild(&boxes);
    for q in &boxes {
        let mut got = Vec::new();
        g.query(&q.b, |e| got.push(e.shape));
        let n = got.len();
        got.sort_unstable();
        got.dedup();
        assert_eq!(n, got.len(), "no duplicates");
        let want: Vec<u32> = boxes.iter().filter(|e| e.b.hits(&q.b)).map(|e| e.shape).collect();
        assert_eq!(got, want);
    }
}

#[test]
fn box_comes_to_rest_on_the_floor_and_sleeps() {
    let mut w = arena();
    let b = crate_at(&mut w, 500.0, 1600.0, 32.0);
    run(&mut w, 240);
    let bottom = w.bodies[b as usize].pos.y + 16.0;
    assert!((bottom - 1800.0).abs() < 0.6, "bottom at {bottom}");
    assert!(!w.bodies[b as usize].awake);
}

#[test]
fn tall_stack_stays_up() {
    let mut w = arena();
    let ids: Vec<u32> = (0..12).map(|i| crate_at(&mut w, 800.0, 1784.0 - i as f32 * 32.0, 32.0)).collect();
    run(&mut w, 600);
    for (i, &b) in ids.iter().enumerate() {
        let p = w.bodies[b as usize].pos;
        assert!((p.x - 800.0).abs() < 3.0, "crate {i} drifted to {}", p.x);
        assert!((p.y - (1784.0 - i as f32 * 32.0)).abs() < 4.0, "crate {i} at height {}", p.y);
    }
}

#[test]
fn hitting_a_sleeping_crate_moves_it() {
    let mut w = arena();
    let b = crate_at(&mut w, 800.0, 1784.0, 32.0);
    run(&mut w, 200);
    assert!(!w.bodies[b as usize].awake);
    let ball = Poly::circle(V2::ZERO, 8.0);
    let k = w.add_body(&BodyDef { pos: v2(700.0, 1784.0), vel: v2(900.0, 0.0), mass: 20.0, inertia: 600.0, polys: &[ball], ..Default::default() });
    w.bodies[k as usize].grav = 0.0;
    let before = 20.0 * 900.0;
    let mut peak = 0.0f32;
    for _ in 0..30 {
        w.step(DT);
        peak = peak.max(w.bodies[b as usize].vel.x);
    }
    assert!(peak > 50.0, "crate barely moved: {peak}");
    let after = 20.0 * w.bodies[k as usize].vel.x + w.bodies[b as usize].mass * w.bodies[b as usize].vel.x;
    assert!(after < before * 1.01, "momentum was created: {before} -> {after}");
}

#[test]
fn removing_the_bottom_of_a_sleeping_stack_wakes_the_top() {
    let mut w = arena();
    let lo = crate_at(&mut w, 800.0, 1784.0, 32.0);
    let hi = crate_at(&mut w, 800.0, 1752.0, 32.0);
    run(&mut w, 200);
    assert!(!w.bodies[hi as usize].awake);
    w.remove_body(lo);
    run(&mut w, 120);
    assert!((w.bodies[hi as usize].pos.y - 1784.0).abs() < 1.0);
}

#[test]
fn pendulum_keeps_its_length() {
    let mut w = arena();
    let b = crate_at(&mut w, 600.0, 1000.0, 10.0);
    let mut j = Joint::new(JKind::Pin, NONE, b);
    j.la = v2(500.0, 1000.0);
    j.lb = v2(-100.0, 0.0);
    w.add_joint(j);
    let (mut worst, mut lowest) = (0.0f32, 0.0f32);
    for _ in 0..300 {
        w.step(DT);
        let p = w.to_world(b, v2(-100.0, 0.0));
        worst = worst.max((p - v2(500.0, 1000.0)).len());
        lowest = lowest.max(w.bodies[b as usize].pos.y);
    }
    assert!(worst < 0.5, "pin drifted by {worst}");
    assert!(lowest > 1095.0, "should swing through the bottom, reached {lowest}");
}

#[test]
fn rope_never_stretches_and_can_go_slack() {
    let mut w = arena();
    let b = crate_at(&mut w, 500.0, 1010.0, 16.0);
    let mut j = Joint::new(JKind::Dist, NONE, b);
    j.la = v2(500.0, 1000.0);
    j.len = (0.0, 120.0);
    w.add_joint(j);
    let mut longest = 0.0f32;
    for _ in 0..300 {
        w.step(DT);
        longest = longest.max((w.bodies[b as usize].pos - v2(500.0, 1000.0)).len());
    }
    assert!(longest < 124.0, "rope stretched to {longest}");
    assert!((w.bodies[b as usize].pos.y - 1120.0).abs() < 2.0);
}

#[test]
fn weld_holds_and_snaps_when_overloaded() {
    let mut w = arena();
    let a = crate_at(&mut w, 600.0, 1000.0, 32.0);
    let b = crate_at(&mut w, 632.0, 1000.0, 32.0);
    w.set_pinned(a, true);
    let mut j = w.pin_at(a, b, v2(616.0, 1000.0));
    j.lock = true;
    let id = w.add_joint(j);
    run(&mut w, 120);
    let p = w.bodies[b as usize].pos;
    assert!((p - v2(632.0, 1000.0)).len() < 2.0, "weld sagged to {p:?}");
    w.joints[id as usize].break_force = w.bodies[b as usize].mass * w.gravity.y * 0.5;
    run(&mut w, 1);
    assert_eq!(w.broken.len(), 1, "the snap is reported once");
    assert!(!w.joints[id as usize].alive);
    run(&mut w, 60);
    assert!(w.bodies[b as usize].pos.y > 1100.0, "should have fallen");
}

#[test]
fn piston_pushes_along_its_axis_only() {
    let mut w = arena();
    let a = crate_at(&mut w, 600.0, 1000.0, 32.0);
    let b = crate_at(&mut w, 640.0, 1000.0, 32.0);
    w.set_pinned(a, true);
    let mut j = Joint::new(JKind::Slide, a, b);
    j.lock = true;
    j.limit = Some((40.0, 100.0));
    j.motor = Some((60.0, 1e6));
    w.add_joint(j);
    run(&mut w, 180);
    let p = w.bodies[b as usize].pos;
    assert!((p.x - 700.0).abs() < 1.5, "travel {}", p.x);
    assert!((p.y - 1000.0).abs() < 1.5, "slid off its rail: {}", p.y);
}

#[test]
fn fast_bodies_do_not_leave_the_map() {
    let mut w = arena();
    let ids: Vec<u32> = (0..20)
        .map(|i| {
            let b = crate_at(&mut w, 200.0 + i as f32 * 60.0, 1500.0, 6.0);
            w.bodies[b as usize].vel = v2(0.0, 4000.0);
            b
        })
        .collect();
    run(&mut w, 60);
    for b in ids {
        assert!(w.bodies[b as usize].pos.y < 1801.0, "tunnelled to {}", w.bodies[b as usize].pos.y);
    }
}

#[test]
fn conveyor_moves_things() {
    let mut w = arena();
    let belt = [Poly::rect(0.0, 0.0, 600.0, 16.0)];
    let k = w.add_body(&BodyDef { pos: v2(1000.0, 1500.0), polys: &belt, is_static: true, ..Default::default() });
    w.set_belt(k, 80.0);
    let b = crate_at(&mut w, 1100.0, 1480.0, 20.0);
    run(&mut w, 120);
    let x = w.bodies[b as usize].pos.x;
    assert!(x > 1180.0, "belt carried it to {x}");
}

#[test]
fn drive_holds_a_limb_against_gravity() {
    let mut w = arena();
    let p = Poly::rect(-20.0, -3.0, 20.0, 3.0);
    let m = p.mass(0.04);
    let b = w.add_body(&BodyDef { pos: v2(520.0, 1000.0), mass: m.mass, inertia: m.inertia, polys: &[p], ..Default::default() });
    let mut j = Joint::new(JKind::Pin, NONE, b);
    j.la = v2(500.0, 1000.0);
    j.lb = v2(-20.0, 0.0);
    w.add_joint(j);
    w.bodies[b as usize].drive = Drive { k: 4e6, d: 2e5, max: 1e7, target: 0.0 };
    run(&mut w, 120);
    assert!(w.bodies[b as usize].ang.abs() < 0.05, "sagged to {}", w.bodies[b as usize].ang);
}

#[test]
fn rays_hit_in_order() {
    let mut w = arena();
    for i in 0..5 {
        crate_at(&mut w, 300.0 + 100.0 * i as f32, 1784.0, 20.0);
    }
    run(&mut w, 1);
    let mut hits = Vec::new();
    w.raycast_all(v2(100.0, 1784.0), v2(900.0, 1784.0), &mut hits);
    assert_eq!(hits.len(), 5);
    assert!(hits.windows(2).all(|h| h[0].t < h[1].t));
    assert!((hits[0].t * 800.0 + 100.0 - 290.0).abs() < 1.0);
}

/// All instruction sets must agree on what physics looks like.
#[test]
fn a_big_pile_stays_sane() {
    let mut w = arena();
    let wall = [Poly::rect(0.0, 0.0, 40.0, 1400.0)];
    for x in [900.0, 1500.0] {
        w.add_body(&BodyDef { pos: v2(x, 400.0), polys: &wall, is_static: true, ..Default::default() });
    }
    let mut rng = Rng::new(3);
    let mut ids = Vec::new();
    for i in 0..600 {
        let s = rng.range(10.0, 26.0);
        ids.push(crate_at(&mut w, 960.0 + (i % 18) as f32 * 29.0, 1700.0 - (i / 18) as f32 * 29.0, s));
    }
    run(&mut w, 600);
    for b in ids {
        let b = &w.bodies[b as usize];
        assert!(b.pos.y < 1800.0 && b.pos.x > 930.0 && b.pos.x < 1510.0, "escaped to {:?}", b.pos);
        assert!(b.vel.len() < 40.0, "still jittering at {}", b.vel.len());
    }
}

/// Bits that are pinned together while they are stuck in each other, and spin like mad. That may take
/// a moment to sort out, but it must never get worse.
#[test]
fn tangled_things_calm_down() {
    let mut w = arena();
    let a = crate_at(&mut w, 1000.0, 1770.0, 20.0);
    let b = crate_at(&mut w, 1006.0, 1764.0, 12.0);
    let c = crate_at(&mut w, 994.0, 1764.0, 7.0);
    for (x, y, p) in [(a, b, v2(1012.0, 1758.0)), (a, c, v2(988.0, 1758.0)), (b, c, v2(1000.0, 1750.0))] {
        let mut j = Joint::new(JKind::Pin, x, y);
        j.la = p - w.bodies[x as usize].pos;
        j.lb = p - w.bodies[y as usize].pos;
        w.add_joint(j);
    }
    for (id, spin) in [(a, 2.0e4), (b, -3.0e4), (c, 4.0e9)] {
        w.bodies[id as usize].w = spin;
        w.bodies[id as usize].vel = v2(spin.signum() * 900.0, -500.0);
    }
    let turn = 0.25 * std::f32::consts::PI * SUBSTEPS as f32 * 60.0;
    for t in 0..900 {
        run(&mut w, 1);
        for id in [a, b, c] {
            let b = &w.bodies[id as usize];
            assert!(b.pos.is_finite() && b.w.abs() <= turn * 1.01 && b.vel.len() <= 250.0 * M * 1.01, "tick {t}: spins {}, flies {:?}", b.w, b.vel);
        }
    }
    for id in [a, b, c] {
        let b = &w.bodies[id as usize];
        assert!(b.w.abs() < 20.0 && b.vel.len() < 200.0, "still at it: spins {}, flies {:?}", b.w, b.vel);
    }
}
