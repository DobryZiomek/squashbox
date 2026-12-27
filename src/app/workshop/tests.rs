//! Tests of the Workshop, and of mods that come and go while the game is running.

use super::super::store::Store;
use super::super::{pages::Page as Leaf, *};
use super::*;
use crate::game::catalog::{find, items};
use crate::math::Rng;
use crate::mods::lab;
use std::path::PathBuf;

/// The interface at its usual size, one to one.
const W: usize = 640;
const H: usize = 360;

/// The whole program with mods, in a folder of its own.
pub(super) struct Rig {
    pub(super) a: App,
    buf: Vec<u32>,
    pub(super) dir: PathBuf,
}

impl Rig {
    pub(super) fn new(name: &str) -> Rig {
        let dir = std::env::temp_dir().join(format!("squashbox-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        Rig::again(dir)
    }
    /// Start the program once more, with whatever is in the folder.
    pub(super) fn again(dir: PathBuf) -> Rig {
        let a = App::with_mods(Store::at(dir.clone()), SharedDesk::default(), None);
        let mut r = Rig { a, buf: vec![0; W * H], dir };
        r.run(40);
        r
    }
    pub(super) fn run(&mut self, frames: usize) {
        for _ in 0..frames {
            self.a.frame(W, H, 1.0 / 60.0, &mut self.buf);
        }
    }
    pub(super) fn ask(&mut self, c: Chore) {
        self.a.answer(Ask::Mods(c));
        self.run(3);
    }
    pub(super) fn tap(&mut self, k: Key) {
        self.a.key(k, true, false);
        self.run(1);
        self.a.key(k, false, false);
        self.run(1);
    }
    pub(super) fn with_ctrl(&mut self, k: Key) {
        self.a.key(Key::Ctrl, true, false);
        self.tap(k);
        self.a.key(Key::Ctrl, false, false);
        self.run(1);
    }
    /// Click somewhere on the interface.
    pub(super) fn click(&mut self, x: i32, y: i32) {
        self.a.pointer_moved(x as f32 + 0.5, y as f32 + 0.5);
        self.run(1);
        self.a.button(Button::Left, true);
        self.run(1);
        self.a.button(Button::Left, false);
        self.run(1);
    }
    pub(super) fn file(&self, name: &str) -> String {
        std::fs::read_to_string(self.dir.join(name)).unwrap_or_default()
    }
    pub(super) fn no(&self, id: &str) -> usize {
        self.a.mods.iter().position(|m| m.id == id).unwrap_or_else(|| panic!("no mod called {id}"))
    }
    pub(super) fn text(&self, id: &str) -> String {
        self.a.mods[self.no(id)].doc.text()
    }
    pub(super) fn shop(&mut self) -> &mut Workshop {
        self.a.shop.as_mut().expect("the Workshop is shut")
    }
}

impl Drop for Rig {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

const PACK: &str = "name = Pack\nauthor = Me\n\n[item brick]\nname = Odd Brick\nmade of = stone\n|aaaaaaaa|\n|abbbbbba|\n|abbbbbba|\n|aaaaaaaa|\ncolour a = red\ncolour b = orange\n\n[liquid goo]\nname = Goo\ncolour = green\n\n[folk aubergine]\nname = Aubergine\nlike = butternut\nskin = purple\n\n[place den]\nname = Den\n|##########################|\n|#........................#|\n|#...@.........x..........#|\n|##########################|\ntile x = thing brick\n";

#[test]
fn starters_have_no_problems() {
    for name in ["Banana Pack", "a", "= # \"x\"", "[item x]", "", "when used: explode"] {
        let m = [Mod::new("x", &starter(name))];
        let look = inspect(&m, 0);
        assert!(look.problems.is_empty(), "{name:?}: {:?}\n{}", look.problems, m[0].doc.text());
        assert_eq!(look.keys, ["x/hello_box"]);
    }
    for f in [starters::room, starters::land, starters::cave] {
        let mut m = Mod::new("x", "name = X\n");
        m.doc.add(Kind::Place, "there", &f("There"));
        let look = inspect(&[m.clone()], 0);
        assert!(look.problems.is_empty(), "{:?}\n{}", look.problems, m.doc.text());
    }
    let mut m = Mod::new("x", "name = X\n");
    m.doc.add(Kind::Item, "it", &starters::thing("It"));
    assert!(inspect(&[m], 0).problems.is_empty());
}

#[test]
fn every_line_there_is_can_be_filled_in() {
    for kind in [None, Some(Kind::Item), Some(Kind::Liquid), Some(Kind::Folk), Some(Kind::Place)] {
        let shown: Vec<&str> = sheets::groups(kind).iter().flat_map(|g| g.1).copied().collect();
        for (key, ..) in sheets::fields(kind) {
            assert!(shown.contains(key) || sheets::ELSEWHERE.contains(key), "{kind:?}: one can't fill in {key}");
        }
        for key in shown {
            assert!(sheets::fields(kind).iter().any(|f| f.0 == key) || ["smoke", "sparks", "drips", "bubbles", "flame", "waterfall"].contains(&key), "{kind:?}: there is no {key}");
        }
    }
}

#[test]
fn a_running_world_survives_new_mods() {
    let _alone = lab::alone();
    let mut r = Rig::new("reload");
    std::fs::create_dir_all(r.dir.join("mods/Pack")).unwrap();
    std::fs::write(r.dir.join("mods/Pack/mod.txt"), PACK).unwrap();
    r.a.answer(Ask::Go(Go::Map(1)));
    r.run(50);
    assert!(find("Pack/brick").is_none());
    let at = r.a.play.at;
    let spot = |dx: f32| at + crate::math::v2(dx, -40.0);
    r.a.play.g.spawn(find("pumpkin").unwrap(), spot(0.0), false);
    r.a.play.g.spawn(find("crate").unwrap(), spot(80.0), false);
    r.a.play.choose(Some(Pick::Item(find("pistol").unwrap())));
    r.run(30);
    let before = r.a.play.g.ids().count();

    r.ask(Chore::Reload);
    let n = r.no("Pack");
    assert!(r.a.mods[n].problems.is_empty(), "{:?}", r.a.mods[n].problems);
    assert_eq!(r.a.play.g.ids().count(), before, "nothing of the world gets lost");
    assert!((r.a.play.at - at).len() < 2.0, "the view stays where it was");
    assert!(matches!(&r.a.play.pick, Some(Pick::Item(i)) if items()[*i as usize].key == "pistol"));
    assert!(!r.a.title);

    // Something of the mod stands around, and then the mod goes away.
    let brick = find("Pack/brick").expect("the mod is in the game now");
    r.a.play.g.spawn(brick, spot(-80.0), false);
    r.a.play.g.spawn(find("Pack/aubergine").unwrap(), spot(-160.0), false);
    r.a.play.choose(Some(Pick::Item(brick)));
    r.run(20);
    let all = r.a.play.g.ids().count();
    r.ask(Chore::Flip("Pack".into()));
    assert!(find("Pack/brick").is_none() && r.a.play.pick.is_none());
    assert!(r.a.play.g.ids().count() < all && r.a.play.g.ids().count() >= before);
    assert_eq!(r.a.set.off, ["Pack"]);
    r.run(60);
    r.ask(Chore::Flip("Pack".into()));
    assert!(find("Pack/brick").is_some() && r.a.set.off.is_empty());

    // Standing in a place that vanishes leads back to the title, and the way back stays open.
    let den = crate::game::maps::find("Pack/den").unwrap();
    r.a.answer(Ask::Go(Go::Map(den)));
    r.run(50);
    assert_eq!(r.a.play.map, den);
    assert!(r.a.play.g.ids().count() >= 1, "the brick of the map stands there");
    r.ask(Chore::Flip("Pack".into()));
    assert!(r.a.title && crate::game::maps::find("Pack/den").is_none());
    assert!(!r.a.resume, "there is nowhere to go back to right now");
    r.run(30);
    r.ask(Chore::Flip("Pack".into()));
    assert!(r.a.resume);
    r.a.answer(Ask::Go(Go::Resume));
    r.run(50);
    assert!(!r.a.title);
    assert_eq!(crate::game::maps::places()[r.a.play.map].key, "Pack/den");

    // Whatever was switched off stays off, even if it isn't there for a while.
    r.ask(Chore::Flip("Pack".into()));
    std::fs::rename(r.dir.join("mods/Pack"), r.dir.join("elsewhere")).unwrap();
    r.ask(Chore::Reload);
    assert!(!r.a.mods.iter().any(|m| m.id == "Pack"));
    std::fs::rename(r.dir.join("elsewhere"), r.dir.join("mods/Pack")).unwrap();
    r.ask(Chore::Reload);
    let n = r.no("Pack");
    assert!(!r.a.mods[n].on);
}

#[test]
fn a_mod_is_made_kept_shared_and_thrown_away() {
    let _alone = lab::alone();
    let mut r = Rig::new("shop");
    let examples = r.a.mods.len();
    r.ask(Chore::New("Banana: Pack".into()));
    let id = "Banana- Pack";
    assert_eq!(r.a.pages.last(), Some(&Leaf::Workshop));
    assert!(r.file("mods/Banana- Pack/mod.txt").starts_with("name = Banana: Pack\n"));
    assert!(find("Banana- Pack/hello_box").is_some());

    // Change something, and it is on disk a moment later.
    r.shop().turn(Some(0), Tab::Text);
    r.run(2);
    assert_eq!(r.a.ui.focus, writer::TEXT_ID, "one can type at once");
    r.tap(Key::End);
    r.tap(Key::Enter);
    r.a.text("weight = 77");
    r.run(2);
    assert!(r.text(id).contains("[item hello_box]\nweight = 77\n"), "{}", r.text(id));
    r.run(60 * 4);
    assert!(r.file("mods/Banana- Pack/mod.txt").contains("weight = 77"));
    r.with_ctrl(Key::Z);
    assert!(!r.text(id).contains("weight = 77"));
    r.with_ctrl(Key::Y);
    assert!(r.text(id).contains("weight = 77"));

    // Try it: it is in the hand, in a place to play in.
    r.ask(Chore::Try(Kind::Item, "hello_box".into()));
    r.run(60);
    assert!(!r.a.title && r.a.pages.is_empty());
    assert!(matches!(&r.a.play.pick, Some(Pick::Item(i)) if items()[*i as usize].key == "Banana- Pack/hello_box"));
    r.tap(Key::M);
    assert_eq!(r.a.pages.last(), Some(&Leaf::Workshop), "M leads back");
    r.tap(Key::M);
    assert!(r.a.pages.is_empty());

    // One file to pass on. Somebody else drops it on the window.
    r.ask(Chore::Share(id.into()));
    let zip = r.dir.join("shared/Banana- Pack.zip");
    assert!(zip.exists());
    assert_eq!(r.a.open.take(), Some(r.dir.join("shared")));
    let other = r.dir.join("From a friend.zip");
    std::fs::copy(&zip, &other).unwrap();
    r.a.dropped(&other);
    r.run(3);
    assert!(r.dir.join("mods/From a friend.zip").exists());
    assert_eq!(r.a.mods.len(), examples + 2);
    let weight = |key: &str| items()[find(key).unwrap() as usize].extra.unwrap().heft;
    assert_eq!(weight("From a friend/hello_box"), weight("Banana- Pack/hello_box"));

    // What isn't one's own gets copied before it is changed.
    r.ask(Chore::Edit("From a friend".into()));
    assert!(r.dir.join("mods/From a friend/mod.txt").exists());
    let n = r.no("From a friend");
    assert_eq!(r.a.mods[n].home, Home::Mine);
    r.a.pages.clear();

    // Throwing it away only puts it aside.
    r.a.answer(Ask::Scrap { name: "From a friend".into(), what: Rubbish::Mod });
    r.run(3);
    assert!(!r.dir.join("mods/From a friend").exists());
    assert!(r.dir.join("thrown away/From a friend/mod.txt").exists());
    let n = r.no("From a friend");
    assert_eq!(r.a.mods[n].home, Home::Near, "the zip file is still there");
    r.a.answer(Ask::Scrap { name: "From a friend".into(), what: Rubbish::Mod });
    r.run(3);
    assert!(!r.dir.join("mods/From a friend.zip").exists() && r.dir.join("thrown away/From a friend.zip").exists());
    assert_eq!(r.a.mods.len(), examples + 1);

    // An example comes back when its copy goes.
    let first = r.a.mods.iter().find(|m| m.home == Home::Game).unwrap().id.clone();
    r.ask(Chore::Edit(first.clone()));
    let n = r.no(&first);
    assert_eq!(r.a.mods[n].home, Home::Mine);
    r.a.answer(Ask::Scrap { name: first.clone(), what: Rubbish::Mod });
    r.run(3);
    let n = r.no(&first);
    assert_eq!(r.a.mods[n].home, Home::Game);

    // The next time everything is as it was.
    r.a.farewell();
    let dir = std::mem::take(&mut r.dir);
    let r = Rig::again(dir);
    assert!(r.text(id).contains("weight = 77"));
}

#[test]
fn furniture_stays_with_its_place() {
    let _alone = lab::alone();
    let mut r = Rig::new("furniture");
    std::fs::create_dir_all(r.dir.join("mods/Pack")).unwrap();
    std::fs::write(r.dir.join("mods/Pack/mod.txt"), PACK).unwrap();
    r.ask(Chore::Reload);
    let den = crate::game::maps::find("Pack/den").unwrap();
    r.a.answer(Ask::Go(Go::Map(den)));
    r.run(50);
    let at = r.a.play.at;
    r.a.play.g.spawn(find("crate").unwrap(), at, false);
    r.run(60);
    let n = r.a.play.g.ids().count();
    assert_eq!(n, 2, "a brick from the map and a crate");
    r.ask(Chore::Furnish);
    let text = r.text("Pack");
    assert!(text.contains("furniture = den.sqsh"), "{text}");
    assert!(!text.contains("|#...@.........x"), "the brick is part of the furniture now: {text}");
    assert!(r.dir.join("mods/Pack/den.sqsh").exists());
    assert_eq!(r.a.play.g.ids().count(), n, "the world goes on as it was");
    // Everybody who comes here from now on finds it like that.
    let den = crate::game::maps::find("Pack/den").unwrap();
    r.a.answer(Ask::Go(Go::Map(den)));
    r.run(50);
    assert_eq!(r.a.play.g.ids().count(), n);
}

/// Changing one thing in the Workshop must not take long while a world is running.
#[test]
#[ignore = "only says how long it takes"]
fn how_long_a_reload_takes() {
    let _alone = lab::alone();
    let mut r = Rig::new("time");
    r.a.answer(Ask::Go(Go::Map(6)));
    r.run(60);
    for (what, n) in [("as it is", 0), ("with 60 folk", 60)] {
        for i in 0..n {
            let at = r.a.play.at + crate::math::v2(i as f32 * 12.0 - 360.0, -80.0);
            r.a.play.g.spawn(find("pumpkin").unwrap(), at, false);
        }
        let mut all: Vec<f32> = (0..12)
            .map(|_| {
                let t = std::time::Instant::now();
                r.a.reload();
                let ms = t.elapsed().as_secs_f32() * 1000.0;
                r.run(2);
                ms
            })
            .collect();
        all.sort_by(f32::total_cmp);
        println!("{what}: {} things, {:.1} ms usually, {:.1} ms at worst", r.a.play.g.ids().count(), all[6], all[11]);
    }
    let took = |r: &mut Rig, what: &str, n: usize, f: &mut dyn FnMut(&mut Rig)| {
        let t = std::time::Instant::now();
        (0..n).for_each(|_| f(r));
        println!("{what}: {:.2} ms", t.elapsed().as_secs_f32() * 1000.0 / n as f32);
    };
    let mut r = Rig::new("time2");
    std::fs::create_dir_all(r.dir.join("mods/Pack")).unwrap();
    std::fs::write(r.dir.join("mods/Pack/mod.txt"), PACK).unwrap();
    r.ask(Chore::Reload);
    r.run(60);
    took(&mut r, "a frame of the title", 60, &mut |r| r.run(1));
    for page in [Leaf::Help, Leaf::Mods, Leaf::Maps, Leaf::Settings] {
        let what = format!("a frame of {page:?}");
        r.a.show(page);
        r.run(30);
        took(&mut r, &what, 60, &mut |r| r.run(1));
        r.a.pages.clear();
    }
    r.ask(Chore::Edit("Pack".into()));
    r.run(60);
    for (i, tab) in [(0, Tab::Picture), (0, Tab::Details), (0, Tab::Rules), (0, Tab::Text), (3, Tab::Picture)] {
        r.shop().turn(Some(i), tab);
        took(&mut r, &format!("a frame of {tab:?} {i}"), 60, &mut |r| r.run(1));
    }
    let n = r.no("Pack");
    took(&mut r, "a look at everything", 20, &mut |r| drop(inspect(&r.a.mods, n)));
    took(&mut r, "writing it down", 20, &mut |r| {
        r.a.mods[n].doc.put(1, Some("Somebody"));
        r.a.mods[n].doc.put(1, Some("Me"));
        r.a.store.write("mods/Pack/x.txt", b"Hello");
    });
    took(&mut r, "a reload on the title", 10, &mut |r| r.a.reload());
}

/// Somebody who clicks and types everywhere.
fn monkey(name: &str, seed: u64, moves: usize) {
    let mut r = Rig::new(name);
    let mut g = Rng::new(seed);
    std::fs::create_dir_all(r.dir.join("mods/Pack")).unwrap();
    std::fs::write(r.dir.join("mods/Pack/mod.txt"), PACK).unwrap();
    r.ask(Chore::Reload);
    r.ask(Chore::Edit("Pack".into()));
    const WORDS: [&str; 24] = ["a", "duck", "12", " ", "\"", "#", "=", "|", "[item ", "]", ":", ",", "when used", "explode 100", "red metal", "say \"", "Pack/brick", "%", ".", "-5", "1e9", "\u{e9}", "[place x]", "like = brick"];
    for step in 0..moves {
        // Never mind what has become of the page before.
        if r.a.pages.last() != Some(&Leaf::Workshop) {
            r.a.pages.clear();
            let id = r.a.shop.as_ref().map_or("Pack".to_string(), |s| s.id.clone());
            r.ask(Chore::Edit(id));
        }
        match g.below(20) {
            0..=9 => {
                let (x, y) = (g.below(W) as i32, g.below(H) as i32);
                r.click(x, y);
            }
            10 | 11 => {
                // Drag something, with any button.
                let b = [Button::Left, Button::Right, Button::Middle][g.below(3)];
                r.a.button(b, true);
                for _ in 0..3 {
                    r.a.pointer_moved(g.below(W) as f32, g.below(H) as f32);
                    r.run(1);
                }
                r.a.button(b, false);
                r.run(1);
            }
            12..=14 => {
                let w = WORDS[g.below(WORDS.len())];
                r.a.text(w);
                r.run(1);
            }
            15 => {
                let keys = [Key::Enter, Key::Back, Key::Delete, Key::Left, Key::Right, Key::Up, Key::Down, Key::Home, Key::End, Key::Esc, Key::P, Key::F, Key::B, Key::X, Key::V, Key::S];
                r.tap(keys[g.below(keys.len())]);
            }
            16 => r.with_ctrl([Key::Z, Key::Y, Key::S][g.below(3)]),
            17 => {
                r.a.wheel(g.below(7) as i32 - 3);
                r.run(1);
            }
            18 => {
                let n = r.shop().page.sections.len();
                let at = g.below(n + 1).checked_sub(1);
                let tab = [Tab::Picture, Tab::Details, Tab::Rules, Tab::Text][g.below(4)];
                r.shop().turn(at, tab);
                r.run(1);
            }
            _ => r.run(20),
        }
        if step % 40 == 0 {
            let id = r.shop().id.clone();
            if let Some(m) = r.a.mods.iter().find(|m| m.id == id) {
                let again = Doc::read(&m.doc.text());
                assert_eq!(again.quiet().sections.len(), m.doc.quiet().sections.len(), "step {step}");
            }
        }
    }
    r.a.farewell();
}

#[test]
fn a_monkey_in_the_workshop_1() {
    let _alone = lab::alone();
    monkey("shop-monkey-1", 1, 700);
}

#[test]
fn a_monkey_in_the_workshop_2() {
    let _alone = lab::alone();
    monkey("shop-monkey-2", 2, 700);
}

/// The middle of one pixel of whatever is on the easel.
fn cell(r: &mut Rig, x: i32, y: i32) -> (i32, i32) {
    let e = &r.shop().easel;
    let (o, z) = (e.origin(e.view), easel::LEVELS[e.zoom]);
    (o.0 + x * z + z / 2, o.1 + y * z + z / 2)
}

/// Press the button on one pixel, go to another and let go.
fn drag(r: &mut Rig, b: Button, from: (i32, i32), to: (i32, i32)) {
    for (i, p) in [from, to].into_iter().enumerate() {
        let q = cell(r, p.0, p.1);
        r.a.pointer_moved(q.0 as f32 + 0.5, q.1 as f32 + 0.5);
        r.run(1);
        if i == 0 {
            r.a.button(b, true);
            r.run(1);
        }
    }
    r.a.button(b, false);
    r.run(2);
}

/// A mod with this text, open in the Workshop.
fn open(name: &str, text: &str) -> Rig {
    let mut r = Rig::new(name);
    r.a.bring_mod("Pack", text);
    r.run(40);
    r
}

fn problems(r: &mut Rig) -> Vec<Problem> {
    r.run(30);
    r.shop().look.problems.clone()
}

#[test]
fn painting_changes_the_text() {
    let _alone = lab::alone();
    let mut r = open("paint", PACK);
    let row = |r: &Rig, y: usize| r.a.mods[r.no("Pack")].doc.quiet().sections[0].rows[y].1.clone();
    r.shop().turn(Some(0), Tab::Picture);
    r.run(2);
    assert_eq!(row(&r, 1), "abbbbbba");
    // A line with the pencil, in the colour it is mostly painted with.
    assert_eq!(r.shop().easel.pot, 'a', "it starts with what there is most of");
    drag(&mut r, Button::Left, (1, 1), (3, 1));
    assert_eq!(row(&r, 1), "aaaabbba");
    // The right button wipes away, undo brings back.
    drag(&mut r, Button::Right, (6, 1), (6, 2));
    assert_eq!((row(&r, 1), row(&r, 2)), ("aaaabb.a".into(), "abbbbb.a".into()));
    r.with_ctrl(Key::Z);
    r.with_ctrl(Key::Z);
    assert_eq!((row(&r, 1), row(&r, 2)), ("abbbbbba".into(), "abbbbbba".into()));
    // Fill, box, mirror and moving everything.
    r.tap(Key::F);
    drag(&mut r, Button::Left, (3, 1), (3, 1));
    assert_eq!(row(&r, 2), "aaaaaaaa");
    r.with_ctrl(Key::Z);
    r.tap(Key::P);
    r.tap(Key::X);
    drag(&mut r, Button::Left, (1, 1), (1, 1));
    assert_eq!(row(&r, 1), "aabbbbaa");
    r.tap(Key::X);
    r.with_ctrl(Key::Z);
    r.tap(Key::V);
    drag(&mut r, Button::Left, (2, 1), (3, 1));
    assert_eq!(row(&r, 1), ".abbbbbb");
    r.with_ctrl(Key::Z);
    r.tap(Key::B);
    drag(&mut r, Button::Left, (0, 0), (7, 3));
    assert_eq!(row(&r, 1), "aaaaaaaa");
    r.with_ctrl(Key::Z);
    assert_eq!(problems(&mut r), []);
    // Another colour for everything that is painted with one pot.
    r.shop().easel.tool = easel::Tool::Pencil;
    let i = r.no("Pack");
    let mut shop = r.a.shop.take().unwrap();
    shop.easel.pot = 'b';
    shop.explain(&mut r.a.mods[i], "colour", 'b', "teal metal");
    r.a.shop = Some(shop);
    assert!(r.text("Pack").contains("colour b = teal metal"));
    assert_eq!(problems(&mut r), []);
}

#[test]
fn a_finished_picture_can_be_painted_over() {
    let _alone = lab::alone();
    let mut r = open("trace", "name = T\n[item gun]\nlike = rifle\ntint = teal 40%\ngrip = 12 9 aimed\n[item duck]\nlike = duck\n[item stove]\nlike = lantern\n");
    for i in 0..3 {
        r.shop().turn(Some(i), Tab::Picture);
        r.run(20);
        let before = r.shop().look.raws[i].clone().unwrap_or_else(|| panic!("no picture of thing {i}"));
        let n = r.no("Pack");
        let mut shop = r.a.shop.take().unwrap();
        shop.trace(&mut r.a.mods[n]);
        r.a.shop = Some(shop);
        assert_eq!(problems(&mut r), [], "{}", r.text("Pack"));
        let after = crate::mods::item::raw(&r.shop().page.sections[i], &Default::default(), None, &mut Notes::default()).expect("gone");
        assert_eq!((after.w, after.h), (before.w, before.h));
        for (k, (a, b)) in after.col.iter().zip(&before.col).enumerate() {
            let far = [16, 8, 0].iter().map(|s| ((a >> s & 255) as i32 - (b >> s & 255) as i32).abs()).max().unwrap();
            assert!((*a == 0) == (*b == 0) && far < 40, "thing {i}, pixel {k}: {a:x} instead of {b:x}");
            assert_eq!(after.mat[k], before.mat[k], "thing {i}, pixel {k} is made of something else");
        }
    }
}

#[test]
fn folk_places_and_spots_can_be_painted() {
    let _alone = lab::alone();
    let mut r = open("easel", PACK);
    // Somebody new gets a sheet of their own as soon as one touches it.
    r.shop().turn(Some(2), Tab::Picture);
    r.run(3);
    let old = r.shop().easel.cells.clone();
    let (w, mid) = (r.shop().easel.w, old.iter().position(|c| *c != '.').unwrap() as i32);
    let (x, y) = (mid % w, mid / w);
    let other = r.shop().easel.pots.iter().map(|p| p.0).find(|c| *c != old[mid as usize]).unwrap();
    r.shop().easel.pot = other;
    drag(&mut r, Button::Left, (x, y), (x, y));
    let i = r.no("Pack");
    assert!(r.a.mods[i].file("aubergine.png").is_some() && r.text("Pack").contains("picture = aubergine.png"));
    assert_eq!(problems(&mut r), []);
    assert_eq!(r.shop().easel.cells.iter().zip(&old).filter(|(a, b)| a != b).count(), 1, "one pixel and nothing else");
    r.with_ctrl(Key::Z);
    let i = r.no("Pack");
    assert!(r.a.mods[i].file("aubergine.png").is_none() && !r.text("Pack").contains("picture ="));

    // A map.
    r.shop().turn(Some(3), Tab::Picture);
    r.run(3);
    r.shop().easel.pot = '=';
    drag(&mut r, Button::Left, (4, 1), (9, 1));
    assert!(r.text("Pack").contains("|#...======......"), "{}", r.text("Pack"));
    let n = r.no("Pack");
    let mut shop = r.a.shop.take().unwrap();
    // This letter can't be explained in the text, so another one takes its place.
    shop.explain(&mut r.a.mods[n], "tile", '=', "porridge");
    shop.tile(&mut r.a.mods[n], None, "thing crate");
    r.a.shop = Some(shop);
    let bad = problems(&mut r);
    assert!(bad.len() == 1 && bad[0].text.contains("porridge"), "{bad:?}");
    let c = r.shop().easel.pot;
    drag(&mut r, Button::Left, (12, 2), (12, 2));
    assert!(r.text("Pack").contains(&format!("tile {c} = thing crate")));

    // Spots are dragged to where they belong, and move along with the picture.
    let mut r = open("spots", "name = S\n[item stick]\ngrip = 2 2 aimed\npoint = 9 1 right 6\n|nnnnnnnnnn..|\n|nnnnnnnnnn..|\n|nnnnnnnnnn..|\n");
    r.tap(Key::S);
    assert_eq!(r.shop().easel.tool, easel::Tool::Spots);
    let near = |r: &mut Rig, x: f32, y: f32| {
        let e = &r.shop().easel;
        let (o, z) = (e.origin(e.view), easel::LEVELS[e.zoom] as f32);
        (o.0 as f32 + x * z + 0.5, o.1 as f32 + y * z + 0.5)
    };
    let (a, b) = (near(&mut r, 2.0, 2.0), near(&mut r, 5.0, 1.0));
    r.a.pointer_moved(a.0, a.1);
    r.run(1);
    r.a.button(Button::Left, true);
    r.run(1);
    r.a.pointer_moved(b.0, b.1);
    r.run(2);
    r.a.button(Button::Left, false);
    r.run(2);
    assert!(r.text("Pack").contains("grip = 5 1 aimed"), "{}", r.text("Pack"));
    r.tap(Key::V);
    drag(&mut r, Button::Left, (3, 1), (5, 1));
    let t = r.text("Pack");
    assert!(t.contains("grip = 7 1 aimed") && t.contains("point = 11 1 right 6") && t.contains("|..nnnnnnnnnn|"), "{t}");
}

#[test]
fn pictures_can_be_dropped_on_it() {
    let _alone = lab::alone();
    let mut r = open("drop", PACK);
    let file = r.dir.join("My Pic.png");
    std::fs::create_dir_all(&r.dir).unwrap();
    std::fs::write(&file, lab::dot(20, 12)).unwrap();
    r.shop().turn(Some(0), Tab::Picture);
    r.a.dropped(&file);
    r.run(3);
    let t = r.text("Pack");
    assert!(t.contains("picture = My Pic.png") && !t.contains("|abbbbbba|"), "{t}");
    assert_eq!(problems(&mut r), []);
    // Not everything is a picture.
    std::fs::write(&file, b"nothing").unwrap();
    r.a.dropped(&file);
    r.a.dropped(&r.dir.join("missing.zip"));
    r.a.dropped(&r.dir.clone());
    r.run(3);
    assert_eq!(r.text("Pack"), t);
    // The picture is on disk soon, and gone from there after it was taken out again.
    r.run(60 * 4);
    assert!(r.dir.join("mods/Pack/My Pic.png").exists());
    r.with_ctrl(Key::Z);
    r.run(60 * 4);
    assert!(!r.dir.join("mods/Pack/My Pic.png").exists() && r.dir.join("thrown away/My Pic.png").exists());
}

/// Whatever one picks from any list makes sense right away.
#[test]
fn every_choice_fits() {
    let _alone = lab::alone();
    let more = "\n[item blaster]\nlike = pistol\n\n[item bang]\nlike = dynamite\n\n[item needle]\nlike = shot_zest\n\n[item flask]\nlike = jar\n";
    let mut r = open("choices", &format!("{PACK}{more}"));
    let n = r.no("Pack");
    r.a.mods[n].put("dot.png", lab::dot(20, 12));
    let mut shop = r.a.shop.take().unwrap();
    let mut m = r.a.mods[n].clone();
    // The lists also offer what the other mods bring along.
    let mut all = r.a.mods.clone();
    assert_eq!(inspect(&all, n).problems, []);
    let whole = m.doc.clone();
    let mut bad: Vec<String> = Vec::new();
    let mut tried = 0;
    let mut check = |m: &Mod, what: String| {
        tried += 1;
        all[n] = m.clone();
        if let Some(p) = inspect(&all, n).problems.first() {
            bad.push(format!("{what}: {}", p.text));
        }
    };
    let (gun, bomb) = (["gun", "sound"], ["bomb"]);
    for (i, only) in [(0, None), (1, None), (2, None), (3, None), (4, Some(&gun[..])), (5, Some(&bomb[..])), (6, Some(&["potion"][..])), (7, Some(&["holds"][..]))] {
        let kind = Some(whole.quiet().sections[i].kind);
        for key in sheets::groups(kind).iter().flat_map(|g| g.1) {
            let Some(how) = sheets::listed(kind, key) else { continue };
            // Lines that only make sense for guns and the like, a sheet for somebody, and furniture need more than that.
            let special = ["sound", "potion", "gun", "bomb"].contains(key) && kind == Some(Kind::Item);
            if only.map_or(special || (kind == Some(Kind::Folk) && *key == "picture"), |o| !o.contains(key)) {
                continue;
            }
            m.doc = whole.clone();
            shop.after(&m, 0.0);
            shop.at = Some(i);
            for c in shop.list_for(&m, key).iter().filter(|c| !c.value.is_empty()) {
                m.doc = whole.clone();
                shop.after(&m, 0.0);
                shop.fill(&mut m, key, 0, how, &c.value);
                let there = shop.page.sections[i].get(key).is_some_and(|v| v.contains(&c.value));
                assert!(there, "{key}: nothing happened with {}", c.value);
                check(&m, format!("{kind:?} {key} = {}", c.value));
            }
        }
    }
    // Rules, step by step.
    for (k, c) in chooser::events().iter().enumerate() {
        m.doc = whole.clone();
        shop.at = Some(0);
        shop.after(&m, 0.0);
        shop.begin_with(&mut r.a.ui, &mut m, 0, &c.value);
        shop.go_on_with(&mut r.a.ui, &mut m, 0, 0, "say \"Hello\"");
        assert_eq!(m.doc.quiet().sections[0].rules.len(), 1, "{} {k}", c.value);
        check(&m, format!("{} -> say", c.value));
    }
    for c in chooser::steps().iter().filter(|c| !c.value.is_empty()) {
        m.doc = whole.clone();
        shop.at = Some(0);
        shop.after(&m, 0.0);
        shop.begin_with(&mut r.a.ui, &mut m, 0, "when used");
        shop.go_on_with(&mut r.a.ui, &mut m, 0, 0, &c.value);
        if c.value.starts_with("if ") {
            shop.go_on_with(&mut r.a.ui, &mut m, 0, 1, "explode 100");
        }
        check(&m, format!("when used -> {}", c.value));
    }
    // And everything a map can be made of.
    m.doc = whole.clone();
    shop.at = Some(3);
    shop.tab = Tab::Picture;
    shop.after(&m, 0.0);
    for c in chooser::tiles(Own { id: &m.id, page: &whole.quiet(), look: &shop.look }).iter().filter(|c| !c.value.is_empty()) {
        m.doc = whole.clone();
        m.doc.set(Some(3), "tile x", Some(&c.value));
        check(&m, format!("tile x = {}", c.value));
    }
    println!("{tried} choices");
    assert!(tried > 1500, "only {tried} choices");
    assert!(bad.is_empty(), "{} of {tried}:\n{}", bad.len(), bad.join("\n"));
}

/// Everything a mod brings along stays in memory for good, so that nothing that still points there
/// can go wrong. Somebody who works on a mod for a whole evening must not notice. This prints a
/// line and waits after every hundred rounds, for whoever measures it from outside.
#[test]
#[ignore = "only for measuring memory"]
fn what_reloads_leave_behind() {
    let _alone = lab::alone();
    let mut r = Rig::new("memory");
    for (id, text) in [("Pack", PACK.to_string()), ("Lab", lab::text())] {
        std::fs::create_dir_all(r.dir.join("mods").join(id)).unwrap();
        std::fs::write(r.dir.join("mods").join(id).join("mod.txt"), text).unwrap();
    }
    r.a.answer(Ask::Go(Go::Map(0)));
    r.run(60);
    for i in 0..5 {
        println!("{} rounds", i * 100);
        std::thread::sleep(std::time::Duration::from_millis(700));
        for _ in 0..100 {
            r.a.reload();
            r.run(1);
        }
    }
    println!("500 rounds");
    std::thread::sleep(std::time::Duration::from_millis(700));
}

/// Try out every example in a text, and look for what its links lead to. Counts the mods and the rules.
fn examples_work(file: &str, text: &str) -> (usize, usize) {
    let (mut n, mut rules, mut bad) = (0, 0, Vec::new());
    let mut rest = text;
    while let Some(i) = rest.find("```") {
        let line = text[..text.len() - rest.len() + i].lines().count() + 1;
        let (head, body) = rest[i + 3..].split_once('\n').unwrap();
        let end = body.find("```").unwrap();
        let block = &body[..end];
        rest = &body[end + 3..];
        let mut all = Vec::new();
        match head {
            "mod" => {
                n += 1;
                all.push(Mod::new("guide", block));
            }
            "rules" => {
                rules += 1;
                all.push(Mod::new("guide", &format!("[item x]\n{}{block}", lab::CUBE)));
            }
            "" | "sh" | "text" => continue,
            _ => panic!("{file}, line {line}: what is {head}?"),
        }
        crate::mods::make(&mut all);
        bad.extend(all[0].problems.iter().map(|p| format!("{file}, line {}: {}", line + p.line, p.text)));
    }
    assert!(bad.is_empty(), "{bad:#?}");
    // Every link inside of it leads somewhere.
    let anchors: Vec<String> = text.lines().filter(|l| l.starts_with('#')).map(|l| l.trim_start_matches('#').trim().to_lowercase().chars().filter(|c| c.is_alphanumeric() || " -".contains(*c)).collect::<String>().replace(' ', "-")).collect();
    for (i, _) in text.match_indices("](#") {
        let to = &text[i + 3..i + text[i..].find(')').unwrap()];
        assert!(anchors.iter().any(|a| a == to), "{file}: nothing is called {to}");
    }
    // And those to other files, where they are around.
    let here = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for (i, _) in text.match_indices("](").filter(|_| here.exists()) {
        let to = &text[i + 2..i + text[i..].find(')').unwrap()];
        assert!(to.starts_with("http") || to.starts_with('#') || here.join(to).exists(), "{file}: there is no {to}");
    }
    (n, rules)
}

/// Everything the guide shows as an example has to work, and its lists have to be the ones of the game.
#[test]
fn the_guide_is_right() {
    let _alone = lab::alone();
    let text = guide::GUIDE;
    let now = guide::fresh(text).unwrap();
    let old = text.lines().zip(now.lines()).position(|(a, b)| a != b);
    assert!(text == now, "run this: squashbox --guide MODDING.md (line {:?})", old.map(|l| l + 1));
    let (n, rules) = examples_work("MODDING.md", text);
    assert!(n > 9 && rules > 5, "{n} mods, {rules} rules");
    assert!(text.lines().all(|l| l.is_ascii()), "the guide can only have simple letters");
    assert_eq!(examples_work("README.md", include_str!("../../../README.md")), (0, 1));
    examples_work("DESIGN.md", include_str!("../../../docs/DESIGN.md"));
}

/// The button that opens the folder with the mods puts the guide there as well.
#[test]
fn the_guide_lies_with_the_mods() {
    let _alone = lab::alone();
    let mut r = Rig::new("guide");
    let at = r.dir.join("mods").join(guide::FILE);
    r.ask(Chore::Folder);
    let text = std::fs::read_to_string(&at).unwrap();
    assert!(text.starts_with("# Making mods") && text.contains("Seconds between two shots"));
    assert!(!text.contains("<!--") && !text.contains("\n\n\n"));
    // It is no mod.
    r.ask(Chore::Reload);
    assert!(!r.a.mods.iter().any(|m| m.id.contains("How")));
    // An old one is written again, one that belongs to somebody is not.
    std::fs::write(&at, text.replace("Seconds between two shots", "Something old")).unwrap();
    r.ask(Chore::Folder);
    assert_eq!(std::fs::read_to_string(&at).unwrap(), text);
    std::fs::write(&at, "My own notes\n").unwrap();
    r.ask(Chore::Folder);
    assert_eq!(std::fs::read_to_string(&at).unwrap(), "My own notes\n");
}
