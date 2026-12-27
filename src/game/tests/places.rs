//! The places themselves: does the ground hold, is there room to stand, does the furniture stay put,
//! and does a seed always grow the same country?

use super::*;
use crate::game::maps::{map, map_no, Map};
use crate::gfx::dress::Set;

/// Which side of its edges a point is on: inside if it is always the same one.
fn has(b: &Block, p: V2) -> bool {
    let n = b.pts.len();
    let mut signs = (0..n).map(|i| (b.pts[(i + 1) % n] - b.pts[i]).cross(p - b.pts[i]));
    let first = signs.next().unwrap();
    signs.all(|s| s * first > 0.0)
}

fn rock(m: &Map, p: V2) -> bool {
    m.blocks.iter().any(|b| has(b, p))
}

/// What must be true of every place, no matter who built it.
pub(crate) fn faults(m: &Map) -> Vec<String> {
    let mut bad = Vec::new();
    let size = m.bounds;
    if !(size.is_finite() && size.x >= 1024.0 && size.y >= 720.0 && size.x <= 8192.0 && size.y <= 8192.0) {
        bad.push(format!("it measures {size:?}"));
    }
    let world = Aabb { lo: v2(-80.0, -80.0), hi: size + v2(80.0, 80.0) };
    for (i, b) in m.blocks.iter().enumerate() {
        let n = b.pts.len();
        if !(3..=8).contains(&n) {
            bad.push(format!("block {i} has {n} corners"));
            continue;
        }
        if let Some(p) = b.pts.iter().find(|p| !p.is_finite() || !world.has(**p)) {
            bad.push(format!("block {i} ({:?}) has a corner at {p:?}", b.skin));
            continue;
        }
        let turn: Vec<f32> = (0..n).map(|k| (b.pts[(k + 1) % n] - b.pts[k]).cross(b.pts[(k + 2) % n] - b.pts[(k + 1) % n])).collect();
        if turn.iter().any(|&t| t > 1.0) && turn.iter().any(|&t| t < -1.0) {
            bad.push(format!("block {i} ({:?}) is not convex: {:?}", b.skin, b.pts));
        }
        let area: f32 = (0..n).map(|k| b.pts[k].cross(b.pts[(k + 1) % n])).sum::<f32>().abs() * 0.5;
        if area < 4.0 {
            bad.push(format!("block {i} ({:?}) is only {area:.1} px²: {:?}", b.skin, b.pts));
        }
    }
    // Ground everywhere, so that nothing falls out of the world.
    for x in (24..size.x as i32 - 24).step_by(24) {
        if !(0..size.y as i32 / 8).any(|y| rock(m, v2(x as f32 + 0.3, size.y - y as f32 * 8.0 - 0.7))) {
            bad.push(format!("there is no ground at x = {x}"));
        }
    }
    let s = m.start;
    if !world.has(s) {
        bad.push(format!("one starts out there: {s:?}"));
    }
    for (dx, dy) in [(0.0, 0.0), (-22.0, 0.0), (22.0, 0.0), (-22.0, -44.0), (22.0, -44.0), (0.0, 30.0)] {
        if rock(m, s + v2(dx, dy)) {
            bad.push(format!("the start is walled up {dx} {dy} from the middle"));
        }
    }
    if !(0..60).any(|i| rock(m, s + v2(0.0, i as f32 * 8.0))) {
        bad.push("there is nothing to stand on at the start".into());
    }
    for p in &m.pools {
        if !(p.x0 < p.x1 && p.top < p.bottom && world.has(v2(p.x0, p.top)) && world.has(v2(p.x1, p.bottom)) && (p.k as usize) < liquid::liquids().len()) {
            bad.push(format!("a strange pool: {p:?}"));
        }
    }
    for p in &m.props {
        if find(p.key).is_none() {
            bad.push(format!("nobody knows what a {} is", p.key));
        }
        if !p.p.is_finite() || !world.has(p.p) {
            bad.push(format!("a {} stands at {:?}", p.key, p.p));
        }
    }
    for c in &m.cast {
        if find(c.0).is_none() {
            bad.push(format!("nobody knows who {} is", c.0));
        }
    }
    for l in &m.lamps {
        if !l.p.is_finite() || !world.has(l.p) || !(l.r > 0.0 && l.r < 2000.0) {
            bad.push(format!("a lamp at {:?} shines {} px", l.p, l.r));
        }
    }
    if let Some(l) = m.lives.iter().find(|l| !l.p.is_finite() || !l.go.is_finite() || !world.has(l.p)) {
        bad.push(format!("{:?} at {:?}", l.k, l.p));
    }
    if !(m.gravity > 0.0 && m.gravity <= 3.0 && m.temp.is_finite() && m.ambient.iter().all(|c| (0.0..=1.5).contains(c))) {
        bad.push(format!("gravity {}, {} degrees, light {:?}", m.gravity, m.temp, m.ambient));
    }
    bad
}

#[test]
fn every_place_is_sound() {
    let mut bad = Vec::new();
    for i in 0..maps::own() {
        let m = map(i);
        for f in faults(&m) {
            bad.push(format!("{}: {f}", m.key));
        }
        if m.name.is_empty() || m.desc.is_empty() || maps::find(m.key) != Some(i) {
            bad.push(format!("place {i} is not on the map"));
        }
    }
    assert!(bad.is_empty(), "{} faults: {:#?}", bad.len(), &bad[..bad.len().min(40)]);
}

#[test]
fn every_seed_grows_a_sound_place() {
    let wild = maps::find("wild").unwrap();
    let bad = std::sync::Mutex::new(Vec::new());
    crate::jobs::par_for(60, &|i| {
        // Small numbers, big numbers, and what words turn into.
        let seed = if i < 40 { i as u32 + 1 } else { (i as u32).wrapping_mul(0x9e37_79b9) };
        for f in faults(&map_no(wild, seed)) {
            bad.lock().unwrap().push(format!("seed {seed}: {f}"));
        }
    });
    let bad = bad.into_inner().unwrap();
    assert!(bad.is_empty(), "{} faults: {:#?}", bad.len(), &bad[..bad.len().min(40)]);
}

/// Every last picture in it gets painted here, and the sky behind it too.
#[test]
fn every_place_can_be_painted() {
    let wild = maps::find("wild").unwrap();
    crate::jobs::par_for(wild + 36, &|i| {
        let m = if i < wild { map(i) } else { map_no(wild, (i as u32 * 7919).wrapping_mul(0x9e37_79b9)) };
        let sky = (m.back)(m.horizon);
        assert!(!sky.layers.is_empty(), "{} has nothing behind it", m.title());
        let g = Game::new(m);
        assert_eq!(g.toys.len(), g.map.toys.len());
        assert!(g.toys.iter().all(|t| t.count() > 0), "{} has a toy nobody can see", g.map.title());
    });
}

#[test]
fn a_seed_always_grows_the_same_place() {
    let wild = maps::find("wild").unwrap();
    let print = |m: &Map| {
        let mut s = format!("{:?} {:?} {:?} {:?} {:?}", m.start, m.pools, m.props, m.gravity, m.temp);
        for b in &m.blocks {
            s += &format!("{:?} {:?}", b.skin, b.pts);
        }
        s
    };
    let mut seen = Vec::new();
    for seed in 1..=24 {
        let (a, b) = (map_no(wild, seed), map_no(wild, seed));
        assert_eq!(a.number, seed);
        let a = print(&a);
        assert!(a == print(&b), "seed {seed} grows two places");
        assert!(!seen.contains(&a), "seed {seed} grows what another one grew before");
        seen.push(a);
    }
    // Every other place is what it is.
    assert_eq!(map_no(1, 77).number, 0);
}

/// A saved world only knows the number of the land it is in, and people tell each other theirs. So a
/// number has to grow the same land on every system, and in every version to come.
#[test]
fn everybody_gets_the_same_land() {
    let wild = maps::find("wild").unwrap();
    let (mut what, mut whereabouts) = (0xcbf2_9ce4_8422_2325u64, 0.0f64);
    for seed in (1..=40).chain([4711, 0x9e37_79b9, u32::MAX]) {
        let m = map_no(wild, seed);
        let mut s = format!("{} {} {:?} {:?}", m.pools.len(), m.lamps.len(), m.gravity, m.temp);
        for b in &m.blocks {
            s += &format!(" {:?} {}", b.skin, b.pts.len());
            whereabouts += b.pts.iter().map(|p| p.x as f64 + p.y as f64).sum::<f64>();
        }
        for p in &m.props {
            s += &format!(" {}", p.key);
            whereabouts += p.p.x as f64 + p.p.y as f64;
        }
        what = s.bytes().fold(what, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3));
    }
    // Whoever wants the land to change on purpose: worlds that were saved there change with it.
    assert_eq!(what, 16868356926895243259, "other ground, or other things on it");
    assert!((whereabouts - 67475186.0).abs() < 2.0, "it lies elsewhere: {whereabouts}");
}

#[test]
fn wild_places_can_be_saved() {
    let wild = maps::find("wild").unwrap();
    let mut g = Game::new(map_no(wild, 4711));
    let at = g.map.start;
    let c = g.spawn(find("crate").unwrap(), at, false)[0];
    run(&mut g, 1.0);
    let data = g.save(wild, at, 1.0);
    assert_eq!(Game::peek(&data).unwrap().0, wild);
    let (h, i, ..) = Game::load(&data).expect("unreadable");
    assert_eq!((i, h.map.number, h.map.key), (wild, 4711, "wild"));
    assert_eq!(h.map.blocks.len(), g.map.blocks.len());
    let there = h.ids().find(|&id| h.objs[id as usize].key() == "crate").expect("the crate is gone");
    assert!((pos(&h, there) - pos(&g, c)).len() < 2.0);
}

/// Furnish a place, wait, and see what did not stay where it was put.
pub(crate) fn restless(m: Map) -> Vec<String> {
    let name = m.title();
    let water = m.pools.clone();
    let mut g = Game::new(Map { set: Set::default(), toys: vec![], ..m });
    g.furnish();
    let put: Vec<(Id, V2, u32)> = g.ids().map(|i| (i, pos(&g, i), g.objs[i as usize].count)).collect();
    let mut bad = Vec::new();
    let mut fast = vec![0.0f32; g.objs.len()];
    for _ in 0..150 {
        g.step();
        sane(&g);
        for &(i, ..) in &put {
            fast[i as usize] = fast[i as usize].max(vel(&g, i).len());
        }
    }
    for (i, was, count) in put {
        let o = &g.objs[i as usize];
        if !g.phys.bodies[i as usize].alive {
            bad.push(format!("{name}: something at {was:?} broke or vanished"));
            continue;
        }
        let now = pos(&g, i);
        let swims = water.iter().any(|p| now.x > p.x0 && now.x < p.x1 && now.y > p.top - 40.0);
        let far = (now - was).len();
        if o.count < count || (far > 26.0 || fast[i as usize] > 150.0) && !swims {
            bad.push(format!("{name}: {} at {:.0},{:.0} went {far:.0} px to {:.0},{:.0}, at most {:.0} px/s, {} of {count} px left", o.key(), was.x, was.y, now.x, now.y, fast[i as usize], o.count));
        }
    }
    bad
}

fn vel(g: &Game, id: Id) -> V2 {
    g.phys.bodies[id as usize].vel
}

#[test]
fn furniture_stays_where_it_is() {
    let bad = std::sync::Mutex::new(Vec::new());
    crate::jobs::par_for(maps::own() - 1, &|i| bad.lock().unwrap().extend(restless(map(i))));
    let bad = bad.into_inner().unwrap();
    assert!(bad.is_empty(), "{} things moved: {:#?}", bad.len(), &bad[..bad.len().min(60)]);
}

#[test]
fn furniture_stays_in_wild_places_too() {
    let wild = maps::find("wild").unwrap();
    let bad = std::sync::Mutex::new(Vec::new());
    crate::jobs::par_for(40, &|i| bad.lock().unwrap().extend(restless(map_no(wild, i as u32 + 1))));
    let bad = bad.into_inner().unwrap();
    assert!(bad.is_empty(), "{} things moved: {:#?}", bad.len(), &bad[..bad.len().min(60)]);
}

/// Somebody who arrives has to be able to stand there.
#[test]
fn one_can_stand_at_every_start() {
    let mut bad = Vec::new();
    let wild = maps::find("wild").unwrap();
    let all = (0..wild).map(|i| (i, 1)).chain((1..=20).map(|n| (wild, n)));
    for (i, n) in all {
        let m = map_no(i, n);
        let name = m.title();
        let s = m.start;
        let y = (0..80).map(|k| s.y + k as f32 * 4.0).find(|&y| rock(&m, v2(s.x, y))).unwrap_or(s.y);
        let mut g = Game::new(Map { set: Set::default(), toys: vec![], props: vec![], ..m });
        g.spawn(find("pumpkin").unwrap(), v2(s.x, y - 44.0), false);
        run(&mut g, 4.0);
        let (f, c) = (&g.folks[0], chest(&g, 0));
        if !f.lit || f.pain > 0.3 || c.ang.abs() > 0.6 || (c.pos.x - s.x).abs() > 60.0 {
            bad.push(format!("{name}: lit {}, pain {:.2}, leaning {:.2}, {:.0} px away", f.lit, f.pain, c.ang, c.pos.x - s.x));
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn boats_swim_in_ponds_and_keep_their_guests_dry() {
    let m = map(4).title();
    let pond = map(4);
    let top = pond.pools[0].top;
    let mut bad = Vec::new();
    for (key, guests) in [("boat", &[][..]), ("bathtub", &[]), ("boat", &["luffa"]), ("boat", &["pumpkin"]), ("bathtub", &["pumpkin"]), ("boat", &["pumpkin", "luffa"]), ("boat", &["cuke", "melon"])] {
        let mut g = Game::new(Map { set: Set::default(), toys: vec![], props: vec![], ..pond.clone() });
        let b = g.spawn(find(key).unwrap(), v2(2900.0, top - 8.0), false)[0];
        run(&mut g, 1.0);
        for (i, who) in guests.iter().enumerate() {
            let h = picture(find(who).unwrap()).h as f32;
            let (deck, x) = (g.phys.body_aabb(b).hi.y - 10.0, pos(&g, b).x + if guests.len() == 2 { 44.0 * i as f32 - 22.0 } else { 0.0 });
            g.spawn(find(who).unwrap(), v2(x, deck - h * 0.5 - 1.0), i > 0);
        }
        run(&mut g, 7.0);
        let a = g.phys.body_aabb(b);
        let (lean, v) = (g.phys.bodies[b as usize].ang, vel(&g, b).len());
        println!("{key} with {guests:?}: {:.0} of {:.0} px under water, leans {lean:.2}, moves {v:.0}", a.hi.y - top, a.size().y);
        if a.hi.y < top + 2.0 || a.lo.y > top - 8.0 || g.hull(b, top).is_none() || lean.abs() > if guests.is_empty() { 0.08 } else { 0.3 } || v > 30.0 {
            bad.push(format!("{m}: the {key} with {guests:?} is at {:.0} to {:.0}, the water at {top:.0}, leans {lean:.2}, moves {v:.0}", a.lo.y, a.hi.y));
        }
        for (i, who) in guests.iter().enumerate() {
            let c = chest(&g, i).pos;
            if !g.folks[i].lit || c.y > top || (c.x - pos(&g, b).x).abs() > 80.0 {
                bad.push(format!("{who} went overboard from the {key} with {guests:?}: {c:?}, lit {}", g.folks[i].lit));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// Long things lie down on the water, whichever way they fall in, and just as deep as they are heavy.
#[test]
fn what_floats_on_a_pond_lies_flat() {
    let pond = map(4);
    let top = pond.pools[0].top;
    let mut bad = Vec::new();
    for key in ["log", "plank", "beam", "post"] {
        for tilt in [0.1, 0.6, 1.3, 2.4] {
            let mut g = Game::new(Map { set: Set::default(), toys: vec![], props: vec![], ..pond.clone() });
            let id = g.spawn(find(key).unwrap(), v2(2900.0, top - 60.0), false)[0];
            let (p, size) = (pos(&g, id), g.phys.body_aabb(id).size());
            g.phys.place(id, p, tilt);
            run(&mut g, 10.0);
            let b = &g.phys.bodies[id as usize];
            // How far from lying on its long side, whichever way round.
            let lean = if size.x > size.y { b.rot.s } else { b.rot.c }.abs();
            let (under, _) = g.phys.below(id, top);
            let right = b.mass / (g.objs[id as usize].count as f32 * 0.036);
            println!("{key} at {tilt}: leans {lean:.2}, {:.0} % under water instead of {:.0}, moves {:.1}", under * 100.0, right * 100.0, b.vel.len());
            if lean > 0.12 || (under - right.min(1.0)).abs() > 0.08 || b.vel.len() > 6.0 {
                bad.push(format!("{key} dropped at {tilt} leans {lean:.2} and is {under:.2} under water, not {right:.2}"));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// With a hole in it, it goes down like everything else made of planks and iron.
#[test]
fn a_boat_on_its_side_fills_up() {
    let pond = map(4);
    let top = pond.pools[0].top;
    let mut g = Game::new(Map { set: Set::default(), toys: vec![], props: vec![], ..pond });
    let b = g.spawn(find("bathtub").unwrap(), v2(2900.0, top + 60.0), false)[0];
    run(&mut g, 6.0);
    let low = g.phys.body_aabb(b).hi.y;
    assert!(low > top + 200.0, "an iron bathtub full of water swims at {low:.0}");
}
