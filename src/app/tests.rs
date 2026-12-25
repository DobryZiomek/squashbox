//! The whole program without a window: scripted visits and a monkey at the controls.

use super::*;
use crate::game::catalog::{self, find, items};
use crate::jobs::par_for;
use crate::mods::lab;
use play::{Cmd, Menu, Pick, BELT};
use std::sync::Mutex;

const W: usize = 960;
const H: usize = 540;

struct Rig {
    a: App,
    w: usize,
    h: usize,
    buf: Vec<u32>,
    /// Other tests must not swap the mods meanwhile.
    _quiet: std::rc::Rc<std::sync::RwLockReadGuard<'static, ()>>,
}

impl Rig {
    fn new(store: Store) -> Rig {
        Rig::sized(store, W, H)
    }
    fn sized(store: Store, w: usize, h: usize) -> Rig {
        let _quiet = lab::quiet();
        let mut r = Rig { a: App::new(store, SharedDesk::default()), w, h, buf: vec![0; w * h], _quiet };
        r.run(40);
        r
    }
    fn run(&mut self, frames: usize) {
        for _ in 0..frames {
            self.a.frame(self.w, self.h, 1.0 / 60.0, &mut self.buf);
        }
    }
    fn go(&mut self, g: Go) {
        self.a.answer(Ask::Go(g));
        self.run(40);
    }
    fn tap(&mut self, k: Key) {
        self.a.key(k, true, false);
        self.run(1);
        self.a.key(k, false, false);
        self.run(1);
    }
    fn at(&mut self, p: V2) {
        let q = self.a.play.to_window(p);
        self.a.pointer_moved(q.x, q.y);
        self.run(1);
    }
    fn click(&mut self) {
        self.a.button(Button::Left, true);
        self.run(1);
        self.a.button(Button::Left, false);
        self.run(1);
    }
    fn things(&self) -> usize {
        self.a.play.g.ids().count()
    }
}

fn folder(name: &str) -> Store {
    let d = std::env::temp_dir().join(format!("squashbox-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    Store::at(d)
}

fn bin(name: &str) {
    let _ = std::fs::remove_dir_all(std::env::temp_dir().join(format!("squashbox-{name}-{}", std::process::id())));
}

/// Where the palm of the first folk's right hand is.
fn palm(r: &Rig) -> V2 {
    let g = &r.a.play.g;
    let hand = g.folks[0].part[crate::art::folk::part::FORE_R];
    let o = &g.objs[hand as usize];
    g.from_px(hand, v2(o.spr.w as f32 * 0.5, o.spr.h as f32 - 3.5))
}

/// Move the mouse from one place to another within so many frames, in a slight curve.
fn glide(r: &mut Rig, from: V2, to: impl Fn(&Rig) -> V2, frames: usize) {
    for k in 1..=frames {
        let t = k as f32 / frames as f32;
        let p = from.lerp(to(r), t) - v2(0.0, 14.0 * (t * std::f32::consts::PI).sin());
        r.at(p);
    }
}

/// The mouse button held down in one spot: the liquid must keep coming, even once that spot lies
/// deep below the surface.
#[test]
fn pouring_never_stops() {
    let mut r = Rig::new(Store::none());
    r.go(Go::Map(1));
    let (x, floor) = (r.a.play.g.map.start.x, r.a.play.g.map.horizon);
    // A basin that is full to 300 pixels above the mouse.
    let k = crate::game::liquid::K_WATER;
    for i in 0..13_000 {
        let p = v2(x - 100.0 + (i % 42) as f32 * 4.8, floor - 4.0 - (i / 42) as f32 * 4.8);
        r.a.play.g.pour(k, p, V2::ZERO, 0.0, 1, 0);
    }
    let water = items().iter().position(|i| matches!(i.act, catalog::Act::Liquid(l) if l == k)).unwrap();
    r.a.play.choose(Some(Pick::Item(water as u16)));
    r.a.play.flow = 100.0;
    let spot = v2(x, floor - 40.0);
    r.at(spot);
    let before = r.a.play.g.fluid.beads.len();
    r.a.button(Button::Left, true);
    r.run(4);
    let after = r.a.play.g.fluid.beads.len();
    r.a.button(Button::Left, false);
    println!("{before}, then {after}");
    assert!(before > 12_000 && after > before + 200, "{before} drops, and only {after} after pouring");
}

/// Drag every weapon and every tool onto a hand, the way a player does it: hold it somewhere in the
/// middle, move the mouse over to the hand, let go. Nobody runs away from it.
#[test]
fn handing_things_over() {
    let mut r = Rig::sized(Store::none(), 640, 360);
    r.go(Go::Map(1));
    r.a.stall.open = false;
    let all: Vec<u16> = (0..items().len() as u16).filter(|&i| catalog::grip_of(i).is_some()).collect();
    assert!(all.len() > 90);
    let mut pushed = Vec::new();
    for &i in &all {
        let key = items()[i as usize].key;
        r.a.play.g.clear();
        let (x, floor) = (r.a.play.at.x - 60.0, r.a.play.g.map.horizon);
        let put = |r: &mut Rig, i: u16, x: f32, up: f32| r.a.play.g.spawn(i, v2(x, floor - up - catalog::picture(i).h as f32 * 0.5), false)[0];
        let folk = put(&mut r, find("pumpkin").unwrap(), x, -4.0);
        r.run(30);
        let item = put(&mut r, i, x + 80.0, 0.0);
        r.run(15);
        let stood = r.a.play.g.phys.bodies[folk as usize].pos;
        let from = {
            let g = &r.a.play.g;
            let (o, c) = (&g.objs[item as usize], g.phys.bodies[item as usize].pos);
            let all = (0..o.spr.h).flat_map(|y| (0..o.spr.w).map(move |x| (x, y))).filter(|&(x, y)| o.spr.get(x, y) != 0);
            all.map(|(x, y)| g.from_px(item, v2(x as f32 + 0.5, y as f32 + 0.5))).min_by(|a, b| (*a - c).len().total_cmp(&(*b - c).len())).unwrap()
        };
        r.at(from);
        r.a.button(Button::Left, true);
        r.run(4);
        assert!(r.a.play.g.grab.as_ref().is_some_and(|g| g.body == item), "{key} can't be picked up");
        glide(&mut r, from, palm, 26);
        r.run(8);
        pushed.push((r.a.play.g.phys.bodies[folk as usize].pos - stood).len());
        r.a.button(Button::Left, false);
        r.run(2);
        let g = &r.a.play.g;
        // Some blades are curved and go in on the way, and one bomb sticks to whatever it touches.
        let stuck = g.links.iter().any(|l| l.b == item && l.tie == crate::game::Tie::Stab);
        assert!(g.holder(item).is_some() || stuck || key == "sticky", "nobody took the {key}");
    }
    pushed.sort_by(f32::total_cmp);
    assert!(pushed[pushed.len() * 3 / 4] < 6.0, "they get shoved away: {pushed:?}");
}

/// Offered and pulled back again: nobody is bothered, and it bumps into people as before.
#[test]
fn an_offer_withdrawn() {
    let mut r = Rig::sized(Store::none(), 640, 360);
    r.go(Go::Map(1));
    r.a.stall.open = false;
    let (x, floor) = (r.a.play.at.x - 60.0, r.a.play.g.map.horizon);
    let put = |r: &mut Rig, key: &str, x: f32, up: f32| {
        let i = find(key).unwrap();
        r.a.play.g.spawn(i, v2(x, floor - up - catalog::picture(i).h as f32 * 0.5), false)[0]
    };
    let folk = put(&mut r, "pumpkin", x, -4.0);
    let gun = put(&mut r, "chopper", x + 80.0, 0.0);
    r.run(40);
    let stood = r.a.play.g.phys.bodies[folk as usize].pos;
    let group = |r: &Rig| r.a.play.g.phys.bodies[gun as usize].group;
    let from = r.a.play.g.phys.bodies[gun as usize].pos;
    r.at(from);
    r.a.button(Button::Left, true);
    r.run(4);
    assert_eq!(group(&r), 0);
    glide(&mut r, from, palm, 26);
    r.run(4);
    assert_eq!(group(&r), r.a.play.g.folks[0].group, "it should be on offer now");
    // A picture of the scene taken right now knows that it still belongs to nobody.
    let kept = r.a.play.g.save(1, V2::ZERO, 1.0);
    let (again, ..) = crate::game::Game::load(&kept).unwrap();
    let twin = again.ids().find(|&i| again.objs[i as usize].kind == r.a.play.g.objs[gun as usize].kind).unwrap();
    assert_eq!(again.phys.bodies[twin as usize].group, 0);
    let hand = palm(&r);
    glide(&mut r, hand, |_| from - v2(0.0, 60.0), 9);
    r.run(20);
    assert_eq!(group(&r), 0, "it should bump into people again");
    let off = (r.a.play.g.phys.bodies[folk as usize].pos - stood).len();
    assert!(off < 6.0 && !r.a.play.g.folks[0].limp, "shoved by {off}");
    r.a.button(Button::Left, false);
    r.run(2);
    assert!(r.a.play.g.holder(gun).is_none());
}
/// Whoever clicks where a button is going to be doesn't have to wait until it has arrived.
#[test]
fn an_impatient_click() {
    let mut r = Rig::sized(Store::none(), 1280, 720);
    for age in [0.0, 0.3, 0.9, 1.3, 1.6, 3.0] {
        r.a.age = age;
        r.a.pointer_moved(251.0, 642.0);
        r.run(1);
        assert!(r.a.pages.is_empty());
        r.click();
        assert!(r.a.pages.last() == Some(&Page::Maps), "a click after {age} s went nowhere");
        r.a.leave();
        r.run(40);
    }
}

/// Type a word on the page with the places, press Enter, and be there.
#[test]
fn a_word_leads_to_the_wildlands() {
    let mut r = Rig::sized(Store::none(), 1280, 720);
    let mut seeds = Vec::new();
    for word in ["banana", "ship", "banana"] {
        r.a.show(Page::Maps);
        r.run(3);
        r.a.pointer_moved(684.0, 640.0);
        r.run(1);
        r.click();
        assert!(r.a.ui.focus != 0, "the box with the seed is somewhere else");
        r.a.number.clear();
        r.a.text(word);
        r.run(1);
        r.tap(Key::Enter);
        r.run(30);
        assert!(!r.a.title && r.a.pages.is_empty() && r.a.ui.focus == 0);
        assert_eq!(r.a.play.g.map.key, "wild");
        seeds.push(r.a.play.g.map.number);
    }
    assert!(seeds[0] == seeds[2] && seeds[0] != seeds[1], "{seeds:?}");
}

/// The cross next to the search box is there for the search first.
#[test]
fn searching_the_stall() {
    let mut r = Rig::sized(Store::none(), 1280, 720);
    r.go(Go::Map(1));
    let open = |r: &Rig| r.a.stall.open;
    assert!(open(&r) && r.a.stall.query.is_empty());
    let press = |r: &mut Rig, x: f32| {
        r.a.pointer_moved(x, 169.0);
        r.run(2);
        r.click();
        r.run(2);
    };
    press(&mut r, 1090.0);
    r.a.text("tank");
    r.run(2);
    assert_eq!(r.a.stall.query, "tank");
    press(&mut r, 1244.0);
    assert!(open(&r) && r.a.stall.query.is_empty(), "the search should be gone, and the stall still there");
    press(&mut r, 1244.0);
    assert!(!open(&r), "the stall should be closed");
}

#[test]
fn place_drag_undo() {
    let mut r = Rig::new(Store::none());
    r.go(Go::Map(1));
    assert!(!r.a.title && r.things() == 0);
    r.a.play.choose(Some(Pick::Item(find("crate").unwrap())));
    let spot = r.a.play.at + v2(-60.0, 20.0);
    r.at(spot);
    r.click();
    assert_eq!(r.things(), 1, "a click on an empty spot places one thing");
    r.run(60);
    let id = r.a.play.g.ids().next().unwrap();
    let from = r.a.play.g.phys.bodies[id as usize].pos;
    // Drag it: a click on something grabs it even while an item is chosen.
    r.at(from);
    r.a.button(Button::Left, true);
    r.run(2);
    assert!(r.a.play.g.grab.is_some());
    r.at(from + v2(90.0, -50.0));
    r.run(50);
    let now = r.a.play.g.phys.bodies[id as usize].pos;
    assert!((now - from - v2(90.0, -50.0)).len() < 12.0, "should hang at the pointer: {now:?}");
    r.a.button(Button::Left, false);
    r.run(2);
    assert!(r.a.play.g.grab.is_none() && r.things() == 1);
    r.tap(Key::Z);
    assert_eq!(r.things(), 0);
}

/// Click with something chosen and keep the button down: it is in hand right away.
fn hold(r: &mut Rig, key: &str, spot: V2) -> u32 {
    r.a.play.choose(Some(Pick::Item(find(key).unwrap())));
    r.at(spot);
    r.a.button(Button::Left, true);
    r.run(20);
    r.a.play.g.grab.as_ref().expect("nothing in hand").body
}

#[test]
fn a_and_d_turn_what_you_hold() {
    for key in ["crate", "pumpkin", "rifle"] {
        let mut r = Rig::new(Store::none());
        r.go(Go::Map(1));
        let spot = r.a.play.at + v2(0.0, -40.0);
        let id = hold(&mut r, key, spot);
        let ang = |r: &Rig| r.a.play.g.phys.bodies[id as usize].ang;
        let press = |r: &mut Rig, k: Key, frames: usize| {
            r.a.key(k, true, false);
            r.run(frames);
            r.a.key(k, false, false);
            r.run(3);
        };
        let (cam, from) = (r.a.play.at, ang(&r));
        press(&mut r, Key::D, 30);
        let there = ang(&r);
        assert!(there - from > 0.7, "{key}: D only turned it by {}", there - from);
        assert!((r.a.play.at - cam).len() < 0.5, "{key}: the camera moved along");
        // The key is up: it stays the way it is, also while it's carried about.
        let mut worst = 0.0f32;
        for k in 0..150 {
            let k = (k as f32 - 60.0).max(0.0);
            r.at(spot + v2((k * 0.12).sin() * 80.0, (k * 0.07).sin() * 20.0));
            worst = worst.max((ang(&r) - there).abs());
        }
        assert!(worst < 0.07, "{key}: didn't keep still, {worst}");
        press(&mut r, Key::A, 30);
        assert!(ang(&r) < there - 0.7, "{key}: A didn't turn it back");
        // A short tap is a nudge.
        let there = ang(&r);
        press(&mut r, Key::D, 3);
        assert!((0.01..0.15).contains(&(ang(&r) - there)), "{key}: a tap turned it by {}", ang(&r) - there);
        // Let go of it with the key still down: the camera doesn't run off.
        r.a.key(Key::D, true, false);
        r.run(8);
        r.a.button(Button::Left, false);
        r.run(20);
        assert!(r.a.play.g.grab.is_none() && (r.a.play.at - cam).len() < 0.5, "{key}: the camera ran off");
        r.a.key(Key::D, false, false);
        r.run(2);
        // With empty hands the same key looks around.
        press(&mut r, Key::D, 20);
        assert!(r.a.play.at.x > cam.x + 5.0, "{key}: D no longer looks around");
    }
}

#[test]
fn turning_while_time_stands_still() {
    for key in ["plank", "calabash"] {
        let mut r = Rig::new(Store::none());
        r.go(Go::Map(1));
        r.tap(Key::Space);
        let spot = r.a.play.at + v2(0.0, -40.0);
        let id = hold(&mut r, key, spot);
        let ang = |r: &Rig| r.a.play.g.phys.bodies[id as usize].ang;
        let from = ang(&r);
        r.a.key(Key::A, true, false);
        r.run(30);
        r.a.key(Key::A, false, false);
        r.run(1);
        let there = ang(&r);
        assert!(there < from - 0.7, "{key}: turned by {}", there - from);
        r.run(20);
        assert_eq!(ang(&r), there, "{key}: went on turning");
        // Time goes on, and it is still in hand just like that.
        r.tap(Key::Space);
        r.run(90);
        assert!((ang(&r) - there).abs() < 0.06, "{key}: fell over by {}", ang(&r) - there);
    }
}

#[test]
fn deleting_can_be_taken_back() {    let mut r = Rig::new(Store::none());
    r.go(Go::Map(1));
    let at = r.a.play.at;
    r.a.play.choose(Some(Pick::Item(find("pumpkin").unwrap())));
    r.a.play.place(at, false);
    r.a.play.choose(None);
    r.run(30);
    let n = r.things();
    assert_eq!(n, 14);
    let chest = r.a.play.g.folks[0].part[crate::art::folk::part::CHEST];
    let p = r.a.play.g.phys.bodies[chest as usize].pos;
    r.at(p);
    r.tap(Key::X);
    assert_eq!(r.things(), 0);
    r.tap(Key::Z);
    assert_eq!(r.things(), n);
    assert_eq!(r.a.play.sweep(), n);
    r.tap(Key::Z);
    assert_eq!(r.things(), n);
}

#[test]
fn ropes_wires_and_copies() {
    let mut r = Rig::new(Store::none());
    r.go(Go::Map(1));
    let at = r.a.play.at;
    for (k, x) in [("lever", -70.0), ("bulb", 50.0)] {
        r.a.play.choose(Some(Pick::Item(find(k).unwrap())));
        r.a.play.place(at + v2(x, 60.0), false);
    }
    r.run(40);
    let ids: Vec<u32> = r.a.play.g.ids().collect();
    let pos = |r: &Rig, i: usize| r.a.play.g.phys.bodies[ids[i] as usize].pos;
    // Drawn backwards on purpose: wires sort out their own direction.
    r.a.play.equip(Tool::Wire);
    let (a, b) = (pos(&r, 1), pos(&r, 0));
    r.at(a);
    r.a.button(Button::Left, true);
    r.run(1);
    r.at(b);
    r.a.button(Button::Left, false);
    r.run(2);
    assert_eq!(r.a.play.g.links.len(), 1);
    r.a.play.equip(Tool::Hand);
    r.at(b);
    r.tap(Key::F);
    r.run(6);
    assert!(r.a.play.g.objs[ids[1] as usize].live(), "the lever should light the bulb");
    // The copy brings its wire along.
    let keys = |r: &Rig| r.a.play.g.ids().map(|i| r.a.play.g.objs[i as usize].key().to_string()).collect::<Vec<_>>();
    // A chip may have come off in the fall, so only count the things themselves.
    let whole = |r: &Rig| keys(r).iter().filter(|k| !k.is_empty()).count();
    assert_eq!(whole(&r), 2);
    let c = r.a.play.clip(ids[0]).unwrap();
    r.a.play.choose(Some(Pick::Clip(Arc::new(c))));
    r.a.play.place(at + v2(0.0, -60.0), false);
    assert_eq!((whole(&r), r.a.play.g.links.len()), (4, 2));
}

#[test]
fn building_while_time_stands_still() {
    let mut r = Rig::new(Store::none());
    r.go(Go::Map(1));
    let at = r.a.play.at;
    r.a.play.choose(Some(Pick::Item(find("plank").unwrap())));
    r.a.play.place(at, false);
    r.a.play.choose(None);
    r.tap(Key::Space);
    assert!(r.a.play.paused);
    let id = r.a.play.g.ids().next().unwrap();
    let p = r.a.play.g.phys.bodies[id as usize].pos;
    r.at(p);
    r.a.button(Button::Left, true);
    r.run(1);
    r.at(p + v2(40.0, -30.0));
    r.a.key(Key::E, true, false);
    r.run(20);
    r.a.key(Key::E, false, false);
    r.a.button(Button::Left, false);
    r.run(2);
    let b = &r.a.play.g.phys.bodies[id as usize];
    assert!((b.pos - p - v2(40.0, -30.0)).len() < 1.0 && b.ang > 0.5, "{:?} {}", b.pos - p, b.ang);
    let tick = r.a.play.g.tick;
    r.tap(Key::Dot);
    assert_eq!(r.a.play.g.tick, tick + 1);
}

#[test]
fn scenes_and_keepsakes_are_remembered() {
    {
        let mut r = Rig::new(folder("memory"));
        r.go(Go::Map(4));
        let at = r.a.play.at;
        // Next to each other, or the truck would crush the melon.
        for (k, x) in [("melon", -140.0), ("truck", 0.0), ("duck", 120.0)] {
            r.a.play.choose(Some(Pick::Item(find(k).unwrap())));
            r.a.play.place(at + v2(x, 0.0), false);
        }
        r.run(20);
        let n = r.things();
        r.a.answer(Ask::Save("My: scene".into()));
        assert_eq!(r.a.store.list("scenes", SCENE)[0].name, "My- scene");
        let truck = r.a.play.g.ids().find(|&i| r.a.play.g.objs[i as usize].key() == "truck").unwrap();
        let c = r.a.play.clip(truck).unwrap();
        r.a.answer(Ask::Keep(c));
        r.go(Go::Map(0));
        assert_eq!(r.things(), Play::visit(0, 1).g.ids().count());
        r.go(Go::Scene("My- scene".into()));
        assert_eq!((r.things(), r.a.play.map), (n, 4));
        r.tap(Key::F5);
        r.a.play.sweep();
        r.tap(Key::F9);
        r.run(40);
        assert_eq!(r.things(), n);
        r.a.set.master = 0.25;
        r.a.farewell();
    }
    {
        let dir = std::env::temp_dir().join(format!("squashbox-memory-{}", std::process::id()));
        let mut r = Rig::new(Store::at(dir));
        assert_eq!(r.a.set.master, 0.25);
        assert_eq!(r.a.stall.keeps.len(), 1);
        assert!(r.a.resume);
        r.go(Go::Resume);
        assert!(!r.a.title && r.things() > 10);
        r.a.play.sweep();
        r.a.play.choose(Some(Pick::Clip(r.a.stall.keeps[0].clone())));
        let at = r.a.play.at;
        r.a.play.place(at, false);
        assert_eq!(r.things(), 3, "a truck and its two wheels");
    }
    bin("memory");
}

/// Presses everything everywhere. Nothing may panic, whatever happens.
#[test]
fn monkey() {
    let seeds: Vec<u64> = (1..=8).collect();
    let run = |seed: u64| {
        let name = format!("monkey{seed}");
        // The interface has to fit into windows of all shapes.
        let (w, h) = [(480, 270), (960, 540), (640, 360), (700, 1000), (500, 400), (1280, 360), (470, 260), (800, 600)][seed as usize % 8];
        let mut r = Rig::sized(folder(&name), w, h);
        let mut g = Rng::new(seed * 7919);
        if seed % 4 != 0 {
            r.go(Go::Map(seed as usize % maps::own()));
        }
        for n in 0..700 {
            let p = v2(g.range(-5.0, w as f32 + 5.0), g.range(-5.0, h as f32 + 5.0));
            match g.below(12) {
                0..=3 => r.a.pointer_moved(p.x, p.y),
                4 | 5 => r.a.button(Button::Left, g.chance(0.5)),
                6 => r.a.button([Button::Right, Button::Middle][g.below(2)], g.chance(0.5)),
                7 | 8 => {
                    let k = Key::ALL[g.below(Key::ALL.len())];
                    // Escaping to the title every other second would make for a dull test.
                    if k != Key::Esc || g.chance(0.3) {
                        r.a.key(k, g.chance(0.6), g.chance(0.1));
                    }
                }
                9 => r.a.wheel(g.below(5) as i32 - 2),
                10 => {
                    if !r.a.title && r.things() < 260 {
                        let i = g.below(catalog::own()) as u16;
                        r.a.play.choose(Some(Pick::Item(i)));
                    }
                }
                _ => r.a.text(["a", "Z", "%", "\u{17c}"][g.below(4)]),
            }
            if n % 97 == 0 {
                r.a.unfocus();
            }
            r.a.quit = false;
            r.run(1 + g.below(3));
            assert!(r.a.play.at.is_finite() && r.a.play.zoom > 0.0);
        }
        r.a.farewell();
        bin(&name);
    };
    par_for(seeds.len(), &|i| run(seeds[i]));
}
const CMDS: [Cmd; 18] = [
    Cmd::Use,
    Cmd::Freeze,
    Cmd::FreezeAll,
    Cmd::Flip,
    Cmd::Copy,
    Cmd::Keep,
    Cmd::Give,
    Cmd::Drop,
    Cmd::Left,
    Cmd::Right,
    Cmd::Stay,
    Cmd::Sit,
    Cmd::Limp,
    Cmd::Mend,
    Cmd::Untie,
    Cmd::Ignite,
    Cmd::Follow,
    Cmd::Delete,
];

/// Speaks up when a test stops making progress, instead of hanging for ever.
struct Watch(Arc<Mutex<(String, std::time::Instant)>>);

impl Watch {
    fn new() -> Watch {
        let w = Arc::new(Mutex::new((String::new(), std::time::Instant::now())));
        let eye = Arc::downgrade(&w);
        std::thread::spawn(move || {
            while let Some(w) = eye.upgrade() {
                let at = w.lock().unwrap().clone();
                drop(w);
                if at.1.elapsed().as_secs() > 25 {
                    // Straight to the real output, past the test harness, which would swallow it.
                    let _ = std::io::Write::write_all(&mut std::io::stderr(), format!("panicked: stuck at {}\n", at.0).as_bytes());
                    std::process::exit(101);
                }
                std::thread::sleep(std::time::Duration::from_millis(300));
            }
        });
        Watch(w)
    }
    fn at(&self, s: String) {
        *self.0.lock().unwrap() = (s, std::time::Instant::now());
    }
}

fn healthy(p: &mut Play, what: &str) {
    p.g.settle();
    // Nobody may hold on to a joint that is gone or belongs to something else by now.
    for (f, k) in p.g.folks.iter().enumerate().filter(|(_, k)| k.here) {
        for &j in k.joint.iter().filter(|&&j| j != crate::phys::NONE) {
            let jt = &p.g.phys.joints[j as usize];
            assert!(jt.alive && jt.tag == crate::game::TAG_LIMB && p.g.objs[jt.b as usize].folk == f as u32, "{what}: folk {f} holds a stale limb joint");
        }
    }
    for l in &p.g.links {
        if l.tie != crate::game::Tie::Wire {
            let j = &p.g.phys.joints[l.joint as usize];
            assert!(j.alive && j.gen == l.jgen && j.a == l.a && j.b == l.b, "{what}: {:?} without its joint", l.tie);
        }
    }
    for id in p.g.ids() {
        let b = &p.g.phys.bodies[id as usize];
        assert!(b.pos.is_finite() && b.vel.is_finite() && b.ang.is_finite(), "{what}: {} went off to nowhere", p.g.objs[id as usize].key());
    }
    let data = p.g.save(p.map, p.at, 360.0);
    let back = Game::load(&data).unwrap_or_else(|| panic!("{what}: the saved file can't be read"));
    // Whatever has no counterpart in the same spot went missing.
    let spots: Vec<V2> = back.0.ids().map(|i| back.0.phys.bodies[i as usize].pos).collect();
    let lost: Vec<String> = p
        .g
        .ids()
        .filter(|&i| !spots.iter().any(|q| (*q - p.g.phys.bodies[i as usize].pos).len() < 0.01))
        .map(|i| {
            let (o, b) = (&p.g.objs[i as usize], &p.g.phys.bodies[i as usize]);
            let px = o.spr.mat.iter().filter(|&&m| m != 0).count();
            format!("{} {:?} {:?} {}x{} count {} px {px} part {} at {:?} life {}", o.key(), o.kind, o.main, o.spr.w, o.spr.h, o.count, o.part, b.pos, o.life)
        })
        .collect();
    assert!(back.0.ids().count() == p.g.ids().count(), "{what}: {} of {} lost: {}", lost.len(), p.g.ids().count(), lost.join("; "));
    let ties = |g: &Game| {
        let name = |i: u32| if i == crate::phys::NONE { "world".to_string() } else { format!("{:?} {}", g.objs[i as usize].kind, g.objs[i as usize].key()) };
        g.links
            .iter()
            .map(|l| {
                let j = g.phys.joints.get(l.joint as usize).map(|j| (j.alive, j.gen == l.jgen, j.kind, j.a == l.a, j.b == l.b));
                format!("{:?} {} - {} joint {j:?}", l.tie, name(l.a), name(l.b))
            })
            .collect::<Vec<_>>()
    };
    assert!(back.0.links.len() == p.g.links.len(), "{what}: lost a link in the file\nbefore {:#?}\nafter {:#?}", ties(&p.g), ties(&back.0));
}

/// Every menu command on every fourth thing. Four tests, so they can run side by side.
fn every_command_on(part: usize) {
    let _quiet = lab::quiet();
    par_for((catalog::own() - part).div_ceil(4), &|k| {
        let i = part + k * 4;
        let mut p = Play::new(1);
        let mut asks = Vec::new();
        for c in CMDS {
            p.g.clear();
            let at = p.g.map.start;
            for (item, x) in [(i as u16, 0.0), (find("pumpkin").unwrap(), 60.0)] {
                p.choose(Some(Pick::Item(item)));
                p.place(at + v2(x, 0.0), false);
            }
            p.choose(None);
            let run = |p: &mut Play, n: usize| (0..n).for_each(|_| p.advance(1.0 / 60.0, true));
            run(&mut p, 10);
            let Some(id) = p.g.ids().next() else { continue };
            let m = Menu { at: (0, 0), who: Some(p.g.handle(id)), link: None, born: 0.0 };
            for _ in 0..2 {
                p.obey(c, &m, &mut asks);
                run(&mut p, 25);
            }
            healthy(&mut p, &format!("{c:?} on {}", items()[i].key));
        }
    });
}

#[test]
fn every_command_on_every_thing_1() {
    every_command_on(0);
}

#[test]
fn every_command_on_every_thing_2() {
    every_command_on(1);
}

#[test]
fn every_command_on_every_thing_3() {
    every_command_on(2);
}

#[test]
fn every_command_on_every_thing_4() {
    every_command_on(3);
}

/// Ties, cuts, burns, copies, undoes and reloads whatever is lying around.
/// `SQUASHBOX_SOAK=20` makes it work twenty times longer, `SQUASHBOX_FROM=100` starts elsewhere.
#[test]
fn clumsy_builder() {
    let more: usize = std::env::var("SQUASHBOX_SOAK").ok().and_then(|s| s.parse().ok()).unwrap_or(1);
    let from: usize = std::env::var("SQUASHBOX_FROM").ok().and_then(|s| s.parse().ok()).unwrap_or(0);
    par_for(8 * more, &|seed| {
        let seed = from + seed;
        let only: Option<usize> = std::env::var("SQUASHBOX_SEED").ok().and_then(|s| s.parse().ok());
        if only.is_some_and(|s| s != seed) {
            return;
        }
        // This may have to wait for its turn, so only then does the clock start.
        let mut r = Rig::sized(Store::none(), 640, 360);
        let watch = Watch::new();
        r.go(Go::Map(seed % maps::own()));
        let mut g = Rng::new(seed as u64 * 7919 + 31);
        for n in 0..260 {
            let ids: Vec<u32> = r.a.play.g.ids().collect();
            let (at, half) = (r.a.play.at, r.a.play.half() * 0.8);
            let any = |g: &mut Rng, r: &Rig| {
                if ids.is_empty() || g.chance(0.12) {
                    return at + v2(g.sf() * half.x, g.sf() * half.y);
                }
                r.a.play.g.phys.bodies[ids[g.below(ids.len())] as usize].pos + g.in_disc() * 7.0
            };
            let mut asks = Vec::new();
            let what = g.below(12);
            watch.at(format!("seed {seed}, move {n}, kind {what}, {} things, {} links", ids.len(), r.a.play.g.links.len()));
            match what {
                0..=2 if ids.len() < 320 => {
                    r.a.play.choose(Some(Pick::Item(g.below(catalog::own()) as u16)));
                    let p = any(&mut g, &r) - v2(0.0, 30.0);
                    r.a.play.place(p, false);
                    r.a.play.choose(None);
                }
                3..=6 => {
                    let (a, b) = (any(&mut g, &r), any(&mut g, &r));
                    r.a.play.equip(BELT[g.below(BELT.len())].tool);
                    r.at(a);
                    r.a.button(Button::Left, true);
                    let long = 1 + g.below(12);
                    r.run(long);
                    r.at(b);
                    r.a.button(Button::Left, false);
                    r.run(1);
                    r.a.play.equip(Tool::Hand);
                }
                7 | 8 if !ids.is_empty() => {
                    let who = Some(r.a.play.g.handle(ids[g.below(ids.len())]));
                    let c = CMDS[g.below(CMDS.len())];
                    r.a.play.obey(c, &Menu { at: (0, 0), who, link: None, born: 0.0 }, &mut asks);
                }
                9 => drop(r.a.play.undo()),
                10 if !ids.is_empty() && ids.len() < 320 => {
                    if let Some(c) = r.a.play.clip(ids[g.below(ids.len())]) {
                        r.a.play.choose(Some(Pick::Clip(Arc::new(c))));
                        let p = any(&mut g, &r);
                        r.a.play.place(p, false);
                        r.a.play.choose(None);
                    }
                }
                11 if g.chance(0.3) => {
                    let data = r.a.play.g.save(r.a.play.map, at, 360.0);
                    let (world, map, ..) = Game::load(&data).expect("readable");
                    r.a.play = Play::with(world, map);
                }
                _ => {}
            }
            // Never lose sight of the building site.
            r.a.play.follow = None;
            r.a.play.g.rules.debris = 6.0;
            r.run(g.below(5));
            if n % 20 == 0 {
                healthy(&mut r.a.play, &format!("seed {seed}, move {n}"));
            }
        }
    });
}
/// Point at each card on the map page, in windows of all shapes, and see where a click leads.
#[test]
fn every_map_card_opens_its_own_map() {
    let sizes = [(960, 540), (1280, 720), (1920, 1200), (700, 1000), (3440, 1440)];
    par_for(sizes.len(), &|k| {
        let (w, h): (usize, usize) = sizes[k];
        let _quiet = lab::quiet();
        let mut a = App::new(Store::none(), SharedDesk::default());
        let mut buf = vec![0; w * h];
        let mut run = |a: &mut App, n: usize| (0..n).for_each(|_| a.frame(w, h, 1.0 / 60.0, &mut buf));
        run(&mut a, 40);
        a.show(Page::Maps);
        run(&mut a, 40);
        let mut spots = vec![None; maps::own()];
        let step = (h / 14).max(8);
        // The list is long, some of it only comes into view by turning the wheel.
        for turns in (0..40).step_by(2) {
            for y in (0..h).step_by(step) {
                for x in (0..w).step_by(step * 2) {
                    a.pointer_moved(x as f32, y as f32);
                    run(&mut a, 1);
                    if let Some(i) = (0..maps::own()).find(|&i| a.ui.hot == ui::nid("map", i)) {
                        spots[i].get_or_insert((x as f32, y as f32, turns));
                    }
                }
            }
            if spots.iter().all(|s| s.is_some()) {
                break;
            }
            a.wheel(-1);
            a.wheel(-1);
            run(&mut a, 1);
        }
        for (i, s) in spots.iter().enumerate() {
            let (x, y, turns) = s.unwrap_or_else(|| panic!("{w}x{h}: no card for map {i} on the page"));
            // Every card is there. Going to a few of them in every window, and to each in some, will do.
            if (i + k) % sizes.len() != 0 {
                continue;
            }
            a.show(Page::Maps);
            run(&mut a, 3);
            for _ in 0..turns {
                a.wheel(-1);
                run(&mut a, 1);
            }
            // Arrive and press within one frame, like a quick hand does.
            a.pointer_moved(x, y);
            a.button(Button::Left, true);
            a.button(Button::Left, false);
            run(&mut a, 60);
            assert_eq!(a.play.map, i, "{w}x{h}: the card at {x}, {y} led somewhere else");
        }
    });
}
#[test]
fn autosaves_and_pictures_end_up_on_disk() {
    let mut r = Rig::new(folder("auto"));
    r.go(Go::Map(0));
    r.a.play.choose(Some(Pick::Item(find("melon").unwrap())));
    let p = r.a.play.at;
    r.a.play.place(p, false);
    r.a.play.choose(None);
    r.run(30 * 60);
    assert!(r.a.store.read(LAST).is_none(), "saved too early");
    r.run(31 * 60);
    let data = r.a.store.read(LAST).expect("nothing saved after a minute");
    assert_eq!(Game::load(&data).expect("readable").0.ids().count(), r.things());

    r.tap(Key::F12);
    r.tap(Key::F12);
    let list = r.a.store.list("pictures", "png");
    assert_eq!(list.len(), 2, "one picture per press");
    let png = r.a.store.read(&format!("pictures/{}.png", list[0].name)).unwrap();
    assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
    assert_eq!(&png[16..24], &[0, 0, 3, 192, 0, 0, 2, 28], "960 by 540");
    bin("auto");
}
#[test]
fn gramophones_are_heard_while_they_are_on() {
    let mut r = Rig::new(Store::none());
    r.go(Go::Map(1));
    let spot = r.a.play.at;
    let horn = r.a.play.g.spawn(find("horn").unwrap(), spot, false)[0];
    r.run(30);
    let heard = |r: &Rig| r.a.desk.lock().unwrap().gramophone.map_or(0.0, |g| g.0);
    assert_eq!(heard(&r), 0.0, "nobody has switched it on yet");
    r.a.play.g.activate(horn, true);
    r.run(3);
    assert!(heard(&r) > 0.25, "volume {}", heard(&r));
    r.a.play.g.activate(horn, true);
    r.run(3);
    assert_eq!(heard(&r), 0.0, "switched off again");
}

#[test]
fn out_of_sight_is_out_of_earshot() {
    let mut r = Rig::new(Store::none());
    r.go(Go::Map(0));
    let heard = |r: &Rig| {
        let d = r.a.desk.lock().unwrap();
        (d.holds.len(), d.tune.is_some())
    };
    let before = heard(&r);
    assert!(before.0 > 0 && before.1, "a map has wind and music: {before:?}");
    r.a.hush();
    assert_eq!(heard(&r), (0, false));
    r.run(1);
    assert_eq!(heard(&r), before, "and all of it is back with the next frame");
}

#[test]
#[ignore = "only says how long it takes"]
fn what_a_new_world_costs() {
    let took = |what: &str, n: usize, f: &mut dyn FnMut()| {
        let t = std::time::Instant::now();
        (0..n).for_each(|_| f());
        println!("{what}: {:.2} ms", t.elapsed().as_secs_f32() * 1000.0 / n as f32);
    };
    for i in [1, 0, 6] {
        println!("--- place {i}");
        took("map", 10, &mut || drop(crate::game::maps::map(i)));
        let m = crate::game::maps::map(i);
        took("clone", 10, &mut || drop(m.clone()));
        took("Game::new", 10, &mut || drop(Game::new(m.clone())));
        took("Play::new", 5, &mut || drop(Play::new(i)));
        let mut p = Play::new(i);
        took("tick", 200, &mut || p.advance(1.0 / 60.0, true));
        let data = p.g.save(p.map, p.at, 360.0);
        took("save", 20, &mut || drop(p.g.save(p.map, p.at, 360.0)));
        took("load", 10, &mut || drop(Game::load(&data)));
    }
}

/// Mods full of nonsense are really put into the game, and everything in them gets used.
fn odd_mods(from: u64, n: u64) {
    // For a longer look at others: ODD=5000 runs a hundred from there.
    let (from, n) = std::env::var("ODD").ok().and_then(|x| x.parse().ok()).map_or((from, n), |x| (x, 100));
    use crate::mods::{install, lab, uninstall, Mod};
    let _alone = lab::alone();
    let (mut things, mut rooms) = (0, 0);
    for seed in from..from + n {
        let mut all = [Mod::new("odd", &lab::nonsense(seed))];
        all[0].put("dot.png", lab::dot(3, 3));
        all[0].put("tree.png", lab::dot(60, 90));
        install(&mut all);
        let base = crate::game::catalog::base().len();
        let mut floor = maps::blank();
        floor.blocks = vec![crate::gfx::terrain::Block::rect(0.0, 800.0, 1024.0, 1024.0, crate::gfx::terrain::Skin::Concrete)];
        let mut g = Game::new(floor);
        for i in base..items().len() {
            things += 1;
            let ids = g.spawn(i as u16, v2(100.0 + (things * 137 % 800) as f32, 700.0), things % 2 == 0);
            for id in ids {
                g.activate(id, true);
            }
            for _ in 0..12 {
                g.step();
            }
            if g.ids().count() > 400 {
                g.clear();
            }
        }
        for _ in 0..30 {
            g.step();
        }
        assert!(g.ids().all(|i| g.phys.bodies[i as usize].pos.is_finite()), "seed {seed}");
        for p in maps::own()..maps::count() {
            rooms += 1;
            let s = super::play::postcard(p);
            assert!(s.w > 0);
        }
        uninstall();
    }
    println!("{things} things and {rooms} places");
    assert!(things > 500 && rooms > 20);
}
#[test]
fn odd_mods_1() {
    odd_mods(1000, 40);
}
#[test]
fn odd_mods_2() {
    odd_mods(2000, 40);
}
