//! Building places: what every tool writes down, and whether the world looks like it.

use super::super::super::pages::Page as Leaf;
use super::super::super::*;
use super::super::tests::Rig;
use super::*;
use crate::game::tests::places::{faults, restless};
use crate::mods::lab;

/// Where the mod with places of one's own lies.
const MINE: &str = "My Places";

/// Start a new place and stand in it, with a trowel in hand.
fn site(name: &str, kind: usize, size: usize) -> Rig {
    let mut r = Rig::new(name);
    r.a.set.learnt = 99;
    r.ask(Chore::Found { name: "Over There".into(), kind, size, seed: 7 });
    r.run(60);
    assert_eq!(r.a.pages, [Leaf::Builder]);
    assert!(!r.a.title);
    r
}

impl Rig {
    fn site(&mut self) -> &mut Site {
        &mut self.shop().site
    }
    /// The place the way it is written down.
    fn sec(&mut self) -> Section {
        let s = self.shop();
        s.page.sections[s.at.expect("nothing is chosen")].clone()
    }
    fn lines(&mut self, key: &str) -> Vec<String> {
        self.sec().sets.iter().filter(|s| s.key == key).map(|s| s.value.clone()).collect()
    }
    fn fine(&mut self) {
        let n = self.no(MINE);
        let look = inspect(&self.a.mods, n);
        assert!(look.problems.is_empty(), "{:?}\n{}", look.problems, self.text(MINE));
    }
    /// Look at this spot, in the numbers of the text, and point at it.
    fn look(&mut self, p: V2) {
        self.a.play.at = p + self.site().plan.o;
        self.run(2);
        self.over(p);
    }
    fn over(&mut self, p: V2) {
        let p = p + self.site().plan.o;
        let q = self.a.play.to_window(p);
        assert!(q.x > 46.0 && q.x < 520.0 && q.y > 24.0 && q.y < 330.0, "{p:?} is at {q:?} in the window, where the panels are");
        self.a.pointer_moved(q.x, q.y);
        self.run(1);
    }
    fn hold(&mut self, on: bool) {
        self.a.button(Button::Left, on);
        self.run(1);
    }
    fn press(&mut self) {
        self.hold(true);
        self.hold(false);
        self.run(2);
    }
    fn pull(&mut self, a: V2, b: V2) {
        self.over(a);
        self.hold(true);
        self.over(a.lerp(b, 0.5));
        self.over(b);
        self.hold(false);
        self.run(2);
    }
    fn solid(&mut self, p: V2) -> bool {
        let q = p + self.site().plan.o;
        self.a.play.g.land.solid(q.x as i32, q.y as i32)
    }
    /// Point at a button and click it.
    #[track_caller]
    fn find(&mut self, id: u64) {
        let r = self.a.ui.spots.iter().find(|s| s.0 == id).expect("there is no such button").1;
        let (x, y) = (r.x + r.w / 2, r.y + r.h / 2);
        self.a.pointer_moved(x as f32 + 0.5, y as f32 + 0.5);
        self.run(1);
        assert_eq!(self.a.ui.hot, id, "something else is on top of the button at {r:?}");
        self.click(x, y);
    }
    /// The middle of the drawn map, some squares above the ground there.
    fn above(&mut self, squares: i32) -> V2 {
        let p = &self.site().plan;
        let x = p.w / 2;
        let y = (0..p.h).find(|&y| p.filled(p.at(x, y))).expect("no ground");
        v2((x as f32 + 0.5) * p.n, (y as f32 - squares as f32 + 0.5) * p.n)
    }
}

#[test]
fn every_new_place_is_sound() {
    let _alone = lab::alone();
    for (kind, (name, about)) in GROUNDS.iter().enumerate() {
        assert!(!about.is_empty());
        for size in 0..SIZES.len() {
            for seed in [1, 7, 4242] {
                let mut m = Mod::new("x", "name = X\n");
                m.doc.add(Kind::Place, "there", &plot(kind, size, seed, "There"));
                let all = [m];
                let look = inspect(&all, 0);
                assert!(look.problems.is_empty(), "{name}, size {size}, seed {seed}: {:?}", look.problems);
                let map = crate::mods::preview(&all, 0, 0).expect("no place");
                let mut bad = faults(&map);
                // The larger ones are made the same way, and take their time.
                if size == 0 {
                    bad.extend(restless(map));
                }
                assert!(bad.is_empty(), "{name}, size {size}, seed {seed}: {bad:#?}");
            }
        }
        // Other numbers, other hills. Rooms are what they are.
        if !matches!(*name, "Empty" | "House" | "Hall") {
            assert_ne!(plot(kind, 1, 1, "A"), plot(kind, 1, 2, "A"), "{name} is always the same");
        }
        assert_eq!(plot(kind, 1, 5, "A"), plot(kind, 1, 5, "A"));
    }
}

#[test]
fn shelves_are_full_of_real_things() {
    let _quiet = lab::quiet();
    let w = Workshop::new("x");
    let words = ["", "thing ", "decor ", "lamp ", "", ""];
    for (k, shelf) in Site::default().shelves.iter().enumerate() {
        assert!(shelf.all.len() > 4);
        for v in &shelf.all {
            let there = match k {
                4 => air_pic(v).is_some_and(|p| p.count() > 10),
                5 => wall_pic(v).is_some(),
                _ => !matches!(w.face("x", &format!("{}{v}", words[k])), Swatch::Nothing),
            };
            assert!(there, "shelf {k} has a {v}, and nobody knows what that is");
        }
    }
    // Every tool has a key and a picture of its own.
    for (i, a) in AIDS.iter().enumerate() {
        assert!(AIDS[..i].iter().all(|b| a.0 != b.0 && a.5 != b.5 && a.4 != b.4 && a.1 as usize != b.1 as usize), "{:?}", a.0);
    }
}

#[test]
fn lines_keep_whatever_else_they_say() {
    let d = v2(10.0, -20.0);
    for (key, old, new) in [
        ("thing", "crate 700 1500 left fixed", "crate 710 1480 left fixed"),
        ("thing", "rubber duck 3 700 1500", "rubber duck 3 710 1480"),
        ("decor", "street lamp 700 1500 front", "street lamp 710 1480 front"),
        ("lamp", "400 1100 250 light blue flicker", "410 1080 250 light blue flicker"),
        ("room", "300 1200 400 200 bricks brown 60%", "310 1180 400 200 bricks brown 60%"),
        ("ground", "0 1500, 900 1400, 2000 1500 snow", "10 1480, 910 1380, 2010 1480 snow"),
        ("steam", "900 1500 6 80 white", "910 1480 6 80 white"),
    ] {
        assert_eq!(moved(key, old, d), new);
    }
    assert_eq!(bent("room", "300 1200 400 200 bricks brown 60%", 0, v2(500.0, 1500.0)), "300 1200 200 300 bricks brown 60%");
    assert_eq!(bent("ground", "0 1500, 900 1400, 2000 1500 snow", 2, v2(1800.0, 1600.0)), "0 1500, 900 1400, 1800 1600 snow");
    assert_eq!(toggled("crate 7 15", "left"), "crate 7 15 left");
    assert_eq!(toggled("crate 7 15 left fixed", "left"), "crate 7 15 fixed");
    assert_eq!(tinted("lamp", "400 1100 250 light blue flicker", "dark red"), "400 1100 250 dark red flicker");
    assert_eq!(tinted("lamp", "400 1100 250 flicker", "red"), "400 1100 250 red flicker");
    assert_eq!(tinted("room", "3 12 400 200 bricks 60%", "green"), "3 12 400 200 bricks green 60%");
    assert_eq!(tinted("room", "3 12 400 200 bricks light green 60% yellow", "brown"), "3 12 400 200 bricks brown 60% yellow");
    assert_eq!(tinted("steam", "9 15", "white"), "9 15 white");
    assert_eq!(swapped("room", "3 12 400 200 bricks brown 60%", "dots"), "3 12 400 200 dots brown 60%");
    assert_eq!(swapped("room", "3 12 400 200 bricks", "dots"), "3 12 400 200 dots");
    assert_eq!(swapped("thing", "rubber duck 700 1500 left", "crate"), "crate 700 1500 left");
    assert_eq!(swapped("ground", "0 1500, 900 1400, 2000 1500 snow", "ice"), "0 1500, 900 1400, 2000 1500 ice");
    assert_eq!(swapped("pool", "0 1500 300 200 water", "lava"), "0 1500 300 200 lava");
    assert_eq!(dialled("9 15 white", 3, &usual_air("smoke"), 90.0), "9 15 8 90 white");
    assert_eq!(dialled("9 15 6 80 white", 2, &usual_air("smoke"), 7.0), "9 15 7 80 white");
    assert_eq!(lit_up("3 12 400 200 bricks brown", 35.0), "3 12 400 200 bricks brown 35%");
    assert_eq!(lit_up("3 12 400 200 bricks brown 60% red", 35.0), "3 12 400 200 bricks brown 35% red");
    assert_eq!((light_of("3 12 400 200 bricks 0.5").0, light_of("3 12 400 200 bricks").0), (50.0, 80.0));
    assert_eq!(as_line("thing rubber duck left", v2(50.0, 64.0), 32.0), Some(("thing".into(), "rubber duck 50 64 left".into())));
    assert_eq!(as_line("lamp 200 yellow", v2(50.0, 64.0), 32.0), Some(("lamp".into(), "50 48 200 yellow".into())));
    assert_eq!(as_line("rock", V2::ZERO, 32.0), None);
}

#[test]
fn ground_is_painted_and_taken_away() {
    let _alone = lab::alone();
    let mut r = site("site-ground", 0, 0);
    r.fine();
    assert!(!r.file("mods/My Places/mod.txt").is_empty(), "a new place is on disk at once");
    let p = r.above(5);
    r.look(p);
    assert!(!r.solid(p));

    // One dab of the brush, two squares wide.
    r.tap(Key::N2);
    assert_eq!(r.site().aid, Aid::Brush);
    r.site().shelves[0].take("brick");
    r.press();
    assert!(r.solid(p), "there is no brick in the world");
    assert_eq!(r.site().plan.cells.iter().filter(|c| **c == 'b').count(), 4);
    r.fine();
    r.with_ctrl(Key::Z);
    r.run(2);
    assert!(!r.solid(p) && !r.text(MINE).contains("bb"));
    r.with_ctrl(Key::Y);
    r.run(2);
    assert!(r.solid(p));

    // The eraser takes it away again.
    r.tap(Key::N6);
    r.site().wide = 4;
    r.press();
    assert!(!r.solid(p));

    // A line from here to there, and it shows while the button is down.
    r.tap(Key::N3);
    r.site().wide = 1;
    r.site().shelves[0].take("planks");
    let (a, b) = (p - v2(96.0, 0.0), p + v2(96.0, 0.0));
    r.pull(a, b);
    assert!([a, p, b].iter().all(|q| r.solid(*q)) && !r.solid(p - v2(0.0, 40.0)));

    // A box, hollow while Shift is down.
    r.tap(Key::N6);
    r.site().wide = 8;
    r.pull(a, b);
    r.tap(Key::N4);
    r.a.key(Key::Shift, true, false);
    let (a, b) = (p + v2(-96.0, -64.0), p + v2(96.0, 64.0));
    r.pull(a, b);
    r.a.key(Key::Shift, false, false);
    assert!(r.solid(a) && r.solid(b) && !r.solid(p));
    // Fill it with something that needs a letter of its own.
    r.tap(Key::N5);
    r.site().shelves[0].take("cobble");
    r.over(p);
    r.press();
    assert!(r.solid(p) && !r.solid(a - v2(64.0, 0.0)), "it stays in the box");
    assert!(r.text(MINE).contains("tile c = concrete") || r.text(MINE).contains("= cobble"), "{}", r.text(MINE));
    r.fine();

    // A right click takes what is there.
    r.tap(Key::N1);
    r.over(p);
    r.a.button(Button::Right, true);
    r.run(1);
    r.a.button(Button::Right, false);
    r.run(1);
    assert_eq!((r.site().aid, r.site().shelves[0].now()), (Aid::Brush, "cobble"));

    // Water, too.
    r.site().shelves[0].take("water");
    let n = r.a.play.g.map.pools.len();
    r.site().wide = 1;
    r.over(p);
    r.press();
    assert_eq!(r.a.play.g.map.pools.len(), n + 1);
    r.fine();
}

#[test]
fn whoever_arrives_still_has_a_start() {
    let _alone = lab::alone();
    let mut r = site("site-start", 11, 0);
    let there = |r: &mut Rig| r.site().marks.iter().find(|m| m.key == "start").map(|m| m.pts[0]);
    let at = there(&mut r).expect("no start");
    r.look(at);
    // Bury it.
    r.tap(Key::N2);
    r.site().wide = 8;
    r.over(at + v2(0.0, 60.0));
    r.press();
    let new = there(&mut r).expect("the start is gone");
    assert!((new.x - at.x).abs() < 40.0);
    r.run(30);
    let bad = faults(&r.a.play.g.map);
    assert!(bad.iter().all(|b| !b.contains("start")), "{bad:?}");
    // Put it somewhere else.
    let to = r.above(3) + v2(150.0, 0.0);
    r.tap(Key::Equals);
    r.over(to);
    r.press();
    let new = there(&mut r).unwrap();
    assert!((new - (to - v2(0.0, 80.0))).len() < 3.0, "{new:?} {to:?}");
    assert_eq!(r.site().marks.iter().filter(|m| m.key == "start").count(), 1);
    r.fine();
}

#[test]
fn things_stand_on_the_ground_and_on_each_other() {
    let _alone = lab::alone();
    let mut r = site("site-things", 11, 0);
    let p = r.above(4);
    r.look(p);
    r.tap(Key::N7);
    r.site().shelves[1].take("crate");
    r.press();
    let on_ground = r.lines("thing");
    assert_eq!(on_ground.len(), 1);
    let foot = r.site().marks.iter().find(|m| m.key == "thing").unwrap().clone();
    assert!((foot.pts[0].x - p.x).abs() < 1.0 && foot.pts[0].y > p.y + 60.0 && foot.lo.y > p.y, "it hangs in the air: {:?}", foot.pts);
    assert!(r.solid(foot.pts[0] + v2(0.0, 2.0)));
    assert_eq!(r.a.play.g.ids().count(), 1);
    // The next one lands on top.
    r.press();
    let mut all: Vec<Mark> = r.site().marks.iter().filter(|m| m.key == "thing").cloned().collect();
    all.sort_by(|a, b| a.lo.y.total_cmp(&b.lo.y));
    assert_eq!(all.len(), 2);
    assert!((all[0].hi.y - all[1].lo.y).abs() < 2.0, "{:?} on {:?}", all[0].hi, all[1].lo);
    // And one with Shift stays where it is put.
    r.over(p + v2(100.0, 0.0));
    r.a.key(Key::Shift, true, false);
    r.press();
    r.a.key(Key::Shift, false, false);
    assert!(r.lines("thing").iter().any(|l| l.ends_with(&show_number(p.y))), "{:?}", r.lines("thing"));

    // Drag it down with the hand. It falls the rest of the way.
    r.tap(Key::N1);
    r.pull(p + v2(100.0, -8.0), p + v2(140.0, 10.0));
    let k = r.site().marks.iter().filter(|m| m.key == "thing").max_by(|a, b| a.lo.x.total_cmp(&b.lo.x)).unwrap().clone();
    assert!((k.pts[0].x - p.x - 140.0).abs() < 2.0 && (k.pts[0].y - foot.pts[0].y).abs() < 2.0, "{:?}", k.pts);
    assert_eq!(r.site().pick, Some(k.pick));
    // Turned around, copied, and thrown away with keys.
    r.tap(Key::F);
    assert!(r.lines("thing").iter().any(|l| l.ends_with("left")));
    r.tap(Key::C);
    assert_eq!(r.lines("thing").len(), 4);
    r.tap(Key::Delete);
    assert_eq!(r.lines("thing").len(), 3);
    for _ in 0..6 {
        r.with_ctrl(Key::Z);
    }
    assert_eq!(r.lines("thing").len(), 1);
    r.fine();
}

#[test]
fn lights_walls_and_steam() {
    let _alone = lab::alone();
    let mut r = site("site-lights", 11, 0);
    let p = r.above(4);
    r.look(p);
    let (lamps, rooms, lives) = (r.a.play.g.map.lamps.len(), r.a.play.g.map.rooms.len(), r.a.play.g.map.lives.len());
    r.tap(Key::N9);
    r.press();
    assert_eq!(r.a.play.g.map.lamps.len(), lamps + 1);
    r.over(p + v2(60.0, 0.0));
    r.tap(Key::N0);
    r.site().shelves[4].take("smoke");
    r.press();
    assert_eq!(r.a.play.g.map.lives.len(), lives + 1);
    r.tap(Key::Minus);
    r.site().shelves[5].take("paper green");
    r.pull(p + v2(-128.0, -96.0), p + v2(-32.0, 32.0));
    assert_eq!(r.a.play.g.map.rooms.len(), rooms + 1);
    r.fine();

    // Everything on the card of the chosen thing.
    r.tap(Key::N1);
    r.over(p + v2(-80.0, -30.0));
    r.press();
    assert_eq!(r.shop().chosen().map(|m| m.key.clone()), Some("room".into()));
    r.click(560, 26 + 38 + 8);
    assert!(r.shop().list.is_some());
    r.a.text("bricks");
    r.run(1);
    r.tap(Key::Enter);
    assert!(r.lines("room").iter().any(|l| l.contains("bricks green")), "{:?}", r.lines("room"));
    r.click(560, 26 + 38 + 18 + 8);
    r.a.text("red");
    r.run(1);
    r.tap(Key::Enter);
    assert!(r.lines("room").iter().any(|l| l.contains("bricks red")), "{:?}", r.lines("room"));
    r.click(610, 26 + 38 + 36 + 5);
    assert!(r.lines("room").iter().any(|l| l.ends_with('%')), "{:?}", r.lines("room"));
    // The lamp.
    r.over(p);
    r.press();
    assert_eq!(r.shop().chosen().map(|m| m.key.clone()), Some("lamp".into()));
    r.click(560, 26 + 38 + 18 + 8);
    assert!(r.lines("lamp").iter().any(|l| l.contains("flicker")), "{:?}", r.lines("lamp"));
    r.click(625, 26 + 38 + 36 + 5);
    r.run(40);
    assert!(r.a.play.g.map.lamps.iter().any(|l| l.r > 400.0), "{:?}", r.lines("lamp"));
    r.fine();
    // A right click takes the wall with its colours, and Delete takes what is chosen.
    r.tap(Key::Delete);
    assert_eq!(r.a.play.g.map.lamps.len(), lamps);
    r.over(p + v2(-80.0, -30.0));
    r.a.button(Button::Right, true);
    r.run(1);
    r.a.button(Button::Right, false);
    r.run(1);
    assert_eq!(r.site().aid, Aid::Wall);
    assert!(r.site().shelves[5].now().starts_with("bricks red"));
}

#[test]
fn a_place_can_grow_on_every_side() {
    let _alone = lab::alone();
    let mut r = site("site-grow", 0, 0);
    let p = r.above(3);
    r.look(p);
    r.tap(Key::N7);
    r.press();
    let n = r.no(MINE);
    for side in 0..4 {
        let (size, at) = (r.a.play.g.map.bounds, r.a.play.at);
        let thing = r.site().marks.iter().find(|m| m.key == "thing").unwrap().pts[0];
        let under = r.solid(thing + v2(0.0, 3.0));
        let mut mods = std::mem::take(&mut r.a.mods);
        r.shop().grow(&mut mods[n], side, true).expect("no room");
        r.a.mods = mods;
        r.run(3);
        let d = [v2(256.0, 0.0), V2::ZERO, v2(0.0, 256.0), V2::ZERO][side];
        let more = if side < 2 { v2(256.0, 0.0) } else { v2(0.0, 256.0) };
        assert_eq!(r.a.play.g.map.bounds, size + more, "side {side}");
        let new = r.site().marks.iter().find(|m| m.key == "thing").unwrap().pts[0];
        assert_eq!(new, thing + d, "side {side}: the thing stays where it stood");
        assert_eq!(r.solid(new + v2(0.0, 3.0)), under);
        assert!((r.a.play.at - at - d).len() < 40.0, "side {side}: the view went {:?}", r.a.play.at - at);
        r.fine();
        let bad = faults(&r.a.play.g.map);
        assert!(bad.is_empty(), "side {side}: {bad:?}");
    }
    // Back again, and never smaller than a place has to be.
    let mut last = Ok(());
    for _ in 0..40 {
        let mut mods = std::mem::take(&mut r.a.mods);
        last = r.shop().grow(&mut mods[n], 1, false);
        r.a.mods = mods;
        r.run(1);
        if last.is_err() {
            break;
        }
    }
    assert!(last.is_err());
    r.run(3);
    assert!(r.a.play.g.map.bounds.x >= 1024.0);
    r.fine();
}

#[test]
#[ignore = "only says how long it takes"]
fn how_long_a_stroke_takes() {
    let _alone = lab::alone();
    for size in 0..4 {
        let mut r = site("site-time", 0, size.min(2));
        let n = r.no(MINE);
        // The last one gets as big as they come.
        for side in if size == 3 { vec![1, 2] } else { vec![] } {
            for _ in 0..40 {
                let mut mods = std::mem::take(&mut r.a.mods);
                let more = r.shop().grow(&mut mods[n], side, true);
                r.a.mods = mods;
                r.run(1);
                if more.is_err() {
                    break;
                }
            }
        }
        let p = r.above(4);
        r.look(p);
        r.tap(Key::N2);
        // While the button is down only squares are drawn. The world follows as soon as it is let go.
        let mut all: Vec<(f32, f32)> = (0..9)
            .map(|i| {
                let q = p + v2(i as f32 * 32.0 - 128.0, 0.0);
                r.over(q);
                let time = |r: &mut Rig, on: bool| {
                    r.a.button(Button::Left, on);
                    let t = std::time::Instant::now();
                    r.run(2);
                    t.elapsed().as_secs_f32() * 1000.0
                };
                let both = (time(&mut r, true), time(&mut r, false));
                assert!(r.solid(q));
                both
            })
            .collect();
        all.sort_by(|a, b| a.1.total_cmp(&b.1));
        let b = r.a.play.g.map.bounds;
        println!("{} x {}: two ticks take {:.1} ms while painting and {:.1} ms afterwards, {:.1} at most", b.x, b.y, all[4].0, all[4].1, all[8].1);
    }
}

#[test]
fn trying_it_out_and_going_on() {
    let _alone = lab::alone();
    let mut r = site("site-try", 0, 0);
    let key = r.a.play.g.map.key;
    let p = r.above(4);
    r.look(p);
    r.tap(Key::N7);
    r.site().shelves[1].take("pumpkin");
    r.press();
    let count = r.a.play.g.ids().count();
    let before = r.a.play.g.folks.len();
    assert!(before >= 1);
    let t = r.a.play.g.time;
    r.run(30);
    assert_eq!(r.a.play.g.time, t, "time stands still while somebody builds");
    r.tap(Key::Enter);
    assert!(r.a.pages.is_empty() && !r.a.title);
    assert_eq!((r.a.play.g.map.key, r.a.play.g.ids().count()), (key, count));
    r.run(30);
    assert!(r.a.play.g.time > t);
    // Whatever happens there has nothing to do with the place itself.
    let at = r.a.play.at;
    r.a.play.g.spawn(find("crate").unwrap(), at, false);
    r.run(10);
    r.tap(Key::M);
    r.run(3);
    assert_eq!(r.a.pages, [Leaf::Builder]);
    assert_eq!(r.a.play.g.ids().count(), count);

    // The menu, the whole mod, and back.
    r.tap(Key::Esc);
    r.tap(Key::Esc);
    assert_eq!(r.a.pages.last(), Some(&Leaf::Pause));
    r.tap(Key::Esc);
    assert_eq!(r.a.pages, [Leaf::Builder]);
    // The next start of the program knows it.
    r.a.farewell();
    let dir = r.dir.clone();
    let copy = std::env::temp_dir().join(format!("squashbox-site-again-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&copy);
    std::fs::create_dir_all(copy.join("mods/My Places")).unwrap();
    std::fs::copy(dir.join("mods/My Places/mod.txt"), copy.join("mods/My Places/mod.txt")).unwrap();
    drop(r);
    let mut r = Rig::again(copy);
    let there = maps::find(key).expect("the place is gone");
    r.a.answer(Ask::Go(Go::Map(there)));
    r.run(60);
    assert_eq!(r.a.play.g.folks.len(), before);
    r.tap(Key::M);
    r.run(60);
    assert_eq!(r.a.pages, [Leaf::Builder], "M leads to the tools there, as it did before");

    // Thrown away, its text can still be found.
    r.a.answer(Ask::Scrap { name: key.into(), what: super::super::super::pages::Rubbish::Place });
    r.run(60);
    assert!(maps::find(key).is_none());
    assert!(r.file("thrown away/Over There.txt").contains("[place over_there]"), "{:?}", std::fs::read_dir(&r.dir).unwrap().flatten().map(|f| f.path()).collect::<Vec<_>>());
}

/// From the title to a place of one's own, only with the pointer and a few letters.
#[test]
fn from_the_title_to_a_new_place() {
    let _alone = lab::alone();
    let mut r = Rig::new("site-title");
    r.a.show(Leaf::Maps);
    r.run(20);
    r.find(uid("map new"));
    r.run(20);
    assert_eq!(r.a.pages.last(), Some(&Leaf::Plot));
    r.a.text("Bean Hill");
    r.run(2);
    r.find(nid("plot", 6));
    r.find(uid("plot go"));
    r.run(60);
    assert_eq!(r.a.pages, [Leaf::Builder]);
    assert_eq!((r.a.play.g.map.name, r.a.play.g.map.key), ("Bean Hill", "My Places/bean_hill"));
    r.fine();
    // A second one goes into the same mod.
    r.ask(Chore::Found { name: "Bean Hill".into(), kind: 0, size: 0, seed: 1 });
    r.run(60);
    assert_ne!(r.a.play.g.map.key, "My Places/bean_hill");
    assert_eq!(r.a.mods.iter().filter(|m| m.id.starts_with(MINE)).count(), 1);
    // The way back leads over the places, where both have a card with a pencil.
    r.a.show(Leaf::Maps);
    r.run(20);
    let id = nid("map tool", maps::find("My Places/bean_hill").unwrap() * 2);
    // Down the list until it comes into view.
    for _ in 0..200 {
        if r.a.ui.spots.iter().any(|s| s.0 == id && s.1.y > 60 && s.1.y < 260) {
            break;
        }
        r.a.wheel(-1);
        r.run(1);
    }
    r.find(id);
    r.run(60);
    assert_eq!((&r.a.pages[..], r.a.play.g.map.key), (&[Leaf::Builder][..], "My Places/bean_hill"));
}

/// Somebody who clicks, drags and types everywhere while building.
fn monkey(name: &str, seed: u64, kind: usize) {
    let mut r = site(name, kind, 0);
    let mut g = Rng::new(seed);
    let keys = [Key::N1, Key::N2, Key::N3, Key::N4, Key::N5, Key::N6, Key::N7, Key::N8, Key::N9, Key::N0, Key::Minus, Key::Equals, Key::Q, Key::E, Key::G, Key::L, Key::C, Key::F, Key::Delete, Key::Tab, Key::Esc, Key::Enter, Key::M, Key::H];
    for step in 0..420 {
        if !r.a.pages.contains(&Leaf::Builder) || r.a.pages.len() > 1 && g.below(6) == 0 {
            r.a.pages.clear();
            let key = maps::places().iter().find(|p| p.key.starts_with(MINE)).map(|p| p.key.to_string());
            match key {
                Some(k) => r.ask(Chore::Build(k)),
                None => r.ask(Chore::Found { name: "Again".into(), kind, size: 0, seed: 3 }),
            }
            r.run(45);
        }
        let anywhere = |g: &mut Rng| (g.below(640) as f32, g.below(360) as f32);
        match g.below(16) {
            0..=4 => {
                let (x, y) = anywhere(&mut g);
                r.click(x as i32, y as i32);
            }
            5..=8 => {
                let b = [Button::Left, Button::Left, Button::Right][g.below(3)];
                let (x, y) = anywhere(&mut g);
                r.a.pointer_moved(x, y);
                r.run(1);
                r.a.button(b, true);
                for _ in 0..3 {
                    r.a.pointer_moved((x + g.range(-120.0, 120.0)).clamp(0.0, 639.0), (y + g.range(-90.0, 90.0)).clamp(0.0, 359.0));
                    r.run(1);
                }
                r.a.button(b, false);
                r.run(1);
            }
            9..=11 => r.tap(keys[g.below(keys.len())]),
            12 => r.with_ctrl([Key::Z, Key::Y][g.below(2)]),
            13 => {
                r.a.wheel(g.below(7) as i32 - 3);
                r.run(1);
            }
            14 => {
                r.a.text(["a", "12", " ", "red", "\"", "|", "#"][g.below(7)]);
                r.run(1);
            }
            _ => r.run(12),
        }
        if step % 30 == 0 {
            if let Some(m) = r.a.mods.iter().find(|m| m.id == MINE) {
                let again = Doc::read(&m.doc.text());
                assert_eq!(again.quiet().sections.len(), m.doc.quiet().sections.len(), "step {step}");
            }
        }
    }
    r.a.farewell();
}

#[test]
fn a_monkey_builds_on_a_meadow() {
    let _alone = lab::alone();
    monkey("site-monkey-1", 1, 0);
}

#[test]
fn a_monkey_builds_a_house() {
    let _alone = lab::alone();
    monkey("site-monkey-2", 2, 4);
}
