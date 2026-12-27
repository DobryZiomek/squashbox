//! Do mods turn into what they say? And does nothing bad ever come out of a bad one?

use super::lab::{self, dot, CUBE};
use super::*;
use crate::game::catalog::{Ammo, Blast, Brew, Knob, Wire};
use crate::game::liquid::Sets;
use crate::gfx::pix::Mat;
use crate::gfx::terrain::Skin;
use crate::math::v2;

/// One mod on its own, with a few files.
fn read_with(text: &str, files: &[(&str, Vec<u8>)]) -> (Mod, Pack, Vec<Place>) {
    let mut m = Mod::new("m", text);
    files.iter().for_each(|(n, d)| m.put(n, d.clone()));
    let mut all = [m];
    let (pack, places) = make(&mut all);
    let [m] = all;
    (m, pack, places)
}

fn item(text: &str) -> Item {
    let (m, pack, _) = read_with(text, &[]);
    assert!(m.problems.is_empty(), "{text}: {:#?}", m.problems);
    pack.items.last().expect(text).clone()
}

#[test]
fn the_lab_is_in_order() {
    let mut all = lab::mods();
    let (pack, places) = make(&mut all);
    for m in &all {
        assert!(m.problems.is_empty(), "{}: {:#?}", m.id, m.problems);
        assert!(m.keys.iter().all(|k| !k.is_empty()), "{:?}", m.keys);
    }
    let get = |k: &str| pack.items.iter().find(|i| i.key == k).unwrap_or_else(|| panic!("no {k}"));
    assert_eq!((get("Lab/cube").name, get("Lab/cube").desc), ("Test Cube", "A cube of wood."));
    assert_eq!(get("Lab/cube").extra.unwrap().from, "Lab");
    let p = &get("annex/cube").extra.unwrap().pic;
    assert_eq!((p.w, p.h), (32, 32), "twice as large as the one it takes after");
    assert_eq!(places.iter().map(|p| p.name).collect::<Vec<_>>(), ["Test Room", "Test Yard"]);
    assert_eq!((pack.liquids.len(), pack.folk.len()), (2, 2));
    let goo = &pack.liquids[0];
    assert_eq!((goo.key, goo.name, goo.brew, goo.color), ("Lab/goo", "Test Goo", Brew::Zest, 0x7a4fa0));
    let soup = &pack.liquids[1];
    assert_eq!((soup.sets, soup.into, soup.flow.mass, soup.heat), (Sets::After(2.0), "Lab/cube", 1.4, 90.0));
    let (pear, giant) = (pack.folk[0].sp, pack.folk[1].sp);
    assert_eq!((pear.name, pear.face, pear.tough, giant.juice, giant.tough), ("Pear", 1, 2.0, 0x4a6cb8, 2.0));
}

/// Whatever the tables show as an example has to be understood without a word of complaint.
#[test]
fn every_example_in_the_tables_works() {
    let files = [("phone.png", dot(24, 16)), ("statue.png", dot(40, 90)), ("home.sqsh", vec![1, 2, 3])];
    let mut bad = Vec::new();
    let mut check = |key: &str, text: String, files: &[(&str, Vec<u8>)]| {
        let (m, ..) = read_with(&text, files);
        if !m.problems.is_empty() {
            bad.push(format!("{key}: {:?}", m.problems));
        }
    };
    for (key, about, example) in item::FIELDS {
        assert!(about.ends_with('.') || about.contains(" = "), "{key}: {about}");
        let base = match *key {
            "wait" | "automatic" | "shots" | "burst" | "spread" | "speed" | "push" | "kick" | "sound" | "muzzle" | "cases" | "power" => "like = pistol\n",
            "fuse" | "reach" | "touchy" => "like = pinecone\n",
            "potion" => "like = shot_nap\n",
            "like" | "replaces" | "picture" => "",
            "window" => "holds = milk\n|gggggggggggggggggggggggg|\n|gggggggggggggggggggggggg|\n",
            _ => CUBE,
        };
        let line = match *key {
            "colour" => format!("colour r = {example}"),
            "number" => format!("number lives = {example}"),
            _ => format!("{key} = {example}"),
        };
        check(key, format!("[item x]\n{base}{line}\n"), &files);
    }
    for (key, _, example) in liquid::FIELDS {
        check(key, format!("[liquid x]\n{key} = {example}\n"), &[]);
    }
    for (key, _, example) in folk::FIELDS {
        let mut files = Vec::new();
        if *key == "picture" {
            let ((w, h), _) = crate::art::folk::layout(&crate::art::folk::doll(&SPECIES[0]));
            files.push(("banana.png", dot(w as usize, h as usize)));
        }
        check(key, format!("[folk x]\n{key} = {example}\n"), &files);
    }
    for (key, _, example) in place::FIELDS {
        let line = if *key == "tile" { format!("tile x = {example}") } else { format!("{key} = {example}") };
        let base = if key.starts_with("tile") || *key == "smooth" { "|..........|\n|xx......xx|\n|##########|\n" } else { "ground = 0 1700, 4000 1700 rock\n" };
        check(key, format!("[place x]\n{base}{}{line}\n", if *key == "tile" { "" } else { "tile x = brick\n" }), &files);
    }
    for (name, ..) in place::SKIES {
        check(name, format!("[place x]\nground = 0 1700, 4000 1700 rock\nsky = {name}\n"), &[]);
    }
    for (name, _) in place::DECOR {
        check(name, format!("[place x]\nground = 0 1700, 4000 1700 rock\ndecor = {name} 700 1700\n"), &[]);
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// A mistake has to be explained on the line it is in, with a hint if there is an obvious one.
#[test]
fn mistakes_are_explained() {
    let mut bad = Vec::new();
    let mut one = |text: &str, line: usize, part: &str| {
        let (m, ..) = read_with(text, &[("broken.png", vec![1, 2, 3]), ("wide.png", dot(500, 10))]);
        let all: Vec<_> = m.problems.iter().map(|p| (p.line, p.text.as_str())).collect();
        if all.len() != 1 || all[0].0 != line || !all[0].1.contains(part) {
            bad.push(format!("{text:?} should say {part:?} in line {line}: {all:?}"));
        }
    };
    let cube = |s: &str| format!("[item x]\n{s}\n{CUBE}");
    one("", 0, "nothing in this mod");
    one("nam = x\n[liquid a]\ncolour = red", 1, "\"name\"");
    one("[item x]\nname = X", 1, "no picture");
    one("[item x]\nlike = dukc", 2, "\"duck\"");
    one("[item x]\nlike = pumpkin", 2, "[folk x]");
    one("[item x]\nlike = plant_oak", 2, "Their seeds can");
    one("[item x]\npicture = nothing.png", 2, "no file called nothing.png");
    one("[item x]\npicture = broken.pn", 2, "\"broken.png\"");
    one("[item x]\npicture = broken.png", 2, "broken.png ");
    one("[item x]\npicture = wide.png", 2, "400 is the most");
    one(&cube("wieght = 3"), 2, "\"weight\"");
    one(&cube("weight = heavy"), 2, "has to be a number");
    one(&cube("weight = 9000"), 2, "from 0.05 to 2500");
    one(&cube("shelf = machins"), 2, "\"machines\"");
    one(&cube("made of = wod"), 2, "\"wood\"");
    one(&cube("tint = purpel"), 2, "\"purple\"");
    one(&cube("colour q9 = red"), 2, "single letter");
    one(&cube("light = yellow"), 2, "how far it shines");
    one(&cube("grip = 3"), 2, "two numbers");
    one(&cube("fuse = 3"), 2, "bomb = fire");
    one(&cube("speed = 3"), 2, "gun = bullets");
    one(&cube("gun = bulets"), 2, "\"bullets\"");
    one(&cube("gun = throw watre"), 2, "\"water");
    one(&cube("gun = throw water"), 2, "is a liquid");
    one(&cube("bomb = fier"), 2, "fire, cold");
    one(&cube("part = duck"), 2, "where");
    one(&cube("part = x 3 3"), 2, "part of itself");
    one(&cube("replaces = nothing_like_it"), 2, "can't take its place");
    one("[item x]\n|r?r|\n|rrr|", 2, "what ? looks like");
    one("[item x]\n|rrr...r|\n|rrr....|", 2, "don't touch the rest");
    one("[item x]\n|...|", 1, "nothing to see");
    one("[item x]\n|r|", 1, "too small");
    let rule = |s: &str| format!("{}{s}\n", cube(""));
    let last = rule("x").lines().count();
    one(&rule("when usd: break"), last, "\"used\"");
    one(&rule("when used: brek"), last, "\"break\"");
    one(&rule("when used: spawn dukc"), last, "\"duck\"");
    one(&rule("when used: spawn milk"), last, "splash or pour");
    one(&rule("when used: splash duck"), last, "no liquid called");
    one(&rule("when used: say"), last, "Say what?");
    one(&rule("when used: sound Bel"), last, "\"Bell\"");
    one(&rule("when used: if chance, break"), last, "How likely");
    one(&rule("when used: if held break"), last, "comma");
    one(&rule("when used: if wet or hot, break"), last, "two rules");
    one(&rule("when folk: break"), last, "when folk near 80");
    one(&rule("when touching water near: break"), last, "at the end");
    one(&rule("every 0 seconds: break"), last, "more than 0");
    one(&rule("when used:"), last, "Nothing happens");
    one(&rule("when used: add 3 4"), last, "needs a name");
    one(&rule("when used: roll dice 6"), last, "From where to where");
    one("[item a]\nlike = duck\n[item b]\nlike = b", 4, "like itself");
    one("[liquid x]\ncolour = grean", 2, "\"green\"");
    one("[liquid x]\nlike = watr", 2, "\"water\"");
    one("[liquid x]\ndoes = zets", 2, "\"zest\"");
    one("[liquid x]\nlike = y\n[liquid y]\nlike = x", 2, "circle");
    one("[liquid x]\nlike = x", 2, "like itself");
    one("[folk x]\nlike = y\n[folk y]\nlike = x", 2, "circle");
    one("[folk x]\nlike = x", 2, "like themselves");
    one("[folk x]\nlike = duck", 2, "no folk called");
    one("[folk x]\npattern = stripe", 2, "\"stripes\"");
    one("[folk x]\npicture = wide.png", 2, "has to be");
    one("[place x]\nname = Empty", 1, "no ground yet");
    let flat = |s: &str| format!("[place x]\nground = 0 1700, 4000 1700 rock\n{s}\n");
    one(&flat("sky = se"), 3, "\"sea\"");
    one(&flat("block = 1 2 3 brick"), 3, "four numbers");
    one(&flat("block = 1 2 30 30 brik"), 3, "\"brick\"");
    one(&flat("shape = 0 0, 10 0, 5 2, 10 10, 0 10 rock"), 3, "no dents");
    one(&flat("sound = Boom"), 3, "goes on");
    one(&flat("thing = crte 3 4"), 3, "\"crate\"");
    one(&flat("thing = crate"), 3, "where it stands");
    one(&flat("decor = tre 3 4"), 3, "\"tree\"");
    one(&flat("thing = brazier 3 4"), 3, "decor instead of thing");
    one(&flat("decor = crate 3 4"), 3, "thing instead of decor");
    one(&flat("decor = lamp 3 4"), 3, "\"street lamp\"");
    one(&flat("decor = lamp 3 4"), 3, " or \"");
    one(&flat("weather = snwo"), 3, "\"snow\"");
    one(&flat("room = 0 0 100 100 brics"), 3, "\"bricks\"");
    one(&flat("furniture = home.sqsh"), 3, "no file");
    one(&flat("size = big"), 3, "two numbers");
    one(&flat("sky = parliament"), 3, "only patch");
    one("[place x]\n|Q###|", 2, "what Q stands for");
    one("[place x]\ntile Q = porridge\n|Q###|", 2, "\"porridge\"");
    one("[place x]\ntile Q = brik\n|....|\n|####|", 2, "\"brick\"");
    assert!(bad.is_empty(), "{bad:#?}");
}

/// Everyday names for skies and sounds work as well.
#[test]
fn other_names_are_known() {
    for (word, name) in [("Night", "patch"), ("desert", "mesas"), ("ocean", "sea"), ("SNOW", "summits"), ("fairground", "fairground")] {
        let (m, _, p) = read_with(&format!("[place x]\nground = 0 1700, 4000 1700 rock\nsky = {word}\nsound = crickets\n"), &[]);
        assert!(m.problems.is_empty(), "{:?}", m.problems);
        let (a, b) = ((p[0].make)(0), place::SKIES.iter().find(|s| s.0 == name).unwrap());
        assert_eq!((a.ambient, a.ambience), (b.2, crate::audio::Sfx::Dusk), "{word}");
    }
}

#[test]
fn circles_are_noticed() {
    let (m, pack, _) = read_with("[item a]\nlike = b\n[item b]\nlike = c\n[item c]\nlike = a\n[item d]\nlike = duck\n", &[]);
    assert_eq!(m.problems.iter().map(|p| p.line).collect::<Vec<_>>(), [2, 4, 6]);
    assert!(m.problems.iter().all(|p| p.text.contains("circle")));
    assert_eq!((pack.items.len(), &m.keys[..]), (1, &["", "", "", "m/d"][..]));
}

#[test]
fn items_take_after_others() {
    use catalog::base;
    let old = |k: &str| base().iter().find(|i| i.key == k).unwrap();
    let gun = |i: &Item| match i.act {
        Act::Gun(g) => g,
        _ => panic!("{} is no gun", i.key),
    };
    // In any order, over several steps, and with the ways of the first one.
    let i = item("[item c]\nlike = b\nspread = 9\n[item b]\nlike = a\nsize = 200%\n[item a]\nlike = pistol\nweight = 3\n");
    let (g, p) = (gun(&i), gun(old("pistol")));
    assert_eq!((g.ammo, g.speed, g.wait, i.kin(), i.fit()), (p.ammo, p.speed, p.wait, "pistol", (2.0, 2.0)));
    assert!((g.spread - 9f32.to_radians()).abs() < 1e-5 && i.extra.unwrap().grip.is_some());
    // Kilograms are kilograms, however large the picture is.
    let e = i.extra.unwrap();
    let kg = crate::game::solid::solid(&e.pic).unwrap().mass * e.heft;
    assert!((2.9..3.1).contains(&kg) || kg > 3.0, "{kg}");
    // A gun with a picture of its own.
    let i = item(&format!("[item x]\ngun = throw duck\nmuzzle = 16 4\nspeed = 777\n{CUBE}"));
    let g = gun(&i);
    assert_eq!((g.ammo, g.speed, g.muzzle), (Ammo::Throw("duck"), 777.0, (16.0, 4.0)));
    assert!(i.extra.unwrap().grip.is_some_and(|g| g.2), "a gun is held so that it can aim");
    let i = item(&format!("[item x]\ngun = liquid milk\n{CUBE}"));
    assert_eq!((gun(&i).ammo, i.holds()), (Ammo::Stream, Some(1)));
    // Bombs, bottles, syringes.
    let i = item(&format!("[item x]\nbomb = splash lava\nfuse = 1\nreach = 77\npower = 88\ntouchy = 120\n{CUBE}"));
    assert!(matches!(i.act, Act::Bomb(b) if b.kind == Blast::Splash(6) && (b.fuse, b.radius, b.power, b.touchy) == (1.0, 77.0, 88.0, 10.0)));
    assert!(matches!(item(&format!("[item x]\nholds = honey\n{CUBE}")).act, Act::Flask(11)));
    assert!(matches!(item("[item x]\nlike = shot_nap\npotion = zest\n").act, Act::Inject(Brew::Zest)));
    // Switches and buttons, from what the rules need.
    let knob = |rules: &str| match item(&format!("[item x]\n{CUBE}{rules}\n")).act {
        Act::Smart { knob, wire } => Some((knob, wire)),
        _ => None,
    };
    assert_eq!(knob(""), None);
    assert_eq!(knob("when hit 20: smoke"), Some((Knob::None, Wire::No)));
    assert_eq!(knob("when used: smoke"), Some((Knob::Push, Wire::No)));
    assert_eq!(knob("when switched on: smoke"), Some((Knob::Switch, Wire::Passes)));
    assert_eq!(knob("light = 100 red"), Some((Knob::Switch, Wire::Passes)));
    assert_eq!(knob("light = 100 red always"), None);
    assert_eq!(knob("when used: toggle"), Some((Knob::Push, Wire::Passes)));
    assert_eq!(knob("when signal: smoke"), Some((Knob::None, Wire::State)));
    assert_eq!(knob("when used: signal 0.5"), Some((Knob::Push, Wire::Sends)));
}

/// Liquids and folk as well, in any order and across mods.
#[test]
fn liquids_and_folk_take_after_others() {
    let ((w, h), _) = crate::art::folk::layout(&crate::art::folk::doll(&SPECIES[2]));
    let mut first = Mod::new("first", "[liquid tea]\nlike = second/coffee\nname = Tea\n[folk twin]\nlike = second/star\nname = Twin\n[folk cousin]\nlike = twin\nskin = blue\n[folk melon]\nlike = melon\ntough = 300%\n");
    first.put("x.png", dot(4, 4));
    let mut second = Mod::new("second", "[liquid coffee]\nlike = mud\nheat = 70\n[liquid mud]\nlike = oil\ncolour = brown\n[liquid water]\nlike = water\nthick = 3\n[folk star]\nlike = melon\npicture = star.png\n");
    second.put("star.png", dot(w as usize, h as usize));
    let mut all = [first, second];
    let (pack, _) = make(&mut all);
    for m in &all {
        assert_eq!(m.problems, [], "{}", m.id);
    }
    // In the order they were written down, because that is what their numbers mean.
    assert_eq!(pack.liquids.iter().map(|l| l.key).collect::<Vec<_>>(), ["first/tea", "second/coffee", "second/mud", "second/water"]);
    let oil = BASE.iter().find(|l| l.key == "oil").unwrap();
    let (tea, water) = (&pack.liquids[0], &pack.liquids[3]);
    assert_eq!((tea.name, tea.brew, tea.heat, tea.color), ("Tea", oil.brew, 70.0, pack.liquids[2].color));
    assert_eq!((water.brew, water.color, water.clear), (BASE[0].brew, BASE[0].color, BASE[0].clear));
    let folk: Vec<_> = pack.folk.iter().map(|k| (k.sp.key, k.sheet.is_some(), k.sp.tough / SPECIES[2].tough)).collect();
    assert_eq!(folk, [("first/twin", true, 1.0), ("first/cousin", false, 1.0), ("first/melon", false, 3.0 / SPECIES[2].tough), ("second/star", true, 1.0)]);
    assert_eq!(SPECIES[2].key, "melon");
    let items: Vec<_> = pack.items.iter().map(|i| i.key).collect();
    assert_eq!(items, ["first/liq_tea", "first/twin", "first/cousin", "first/melon", "second/liq_coffee", "second/liq_mud", "second/liq_water", "second/star"]);
    // What takes the place of something else is what others get from then on.
    let (m, pack, _) = read_with("[liquid soup]\nlike = water\n[liquid water]\nreplaces = water\ncolour = #123456\n", &[]);
    assert_eq!(m.problems, []);
    assert_eq!(pack.liquids.iter().map(|l| (l.key, l.color)).collect::<Vec<_>>(), [("water", 0x123456), ("m/soup", 0x123456)]);
}

#[test]
fn pictures_are_what_they_were_drawn_like() {
    let i = item("[item x]\nmade of = metal\ncolour q = #102030 glass glow 100\n|..qr.|\n|..wr.|\n|..rr.|\n");
    let p = &i.extra.unwrap().pic;
    assert_eq!((p.w, p.h, p.count()), (2, 3, 6), "no empty edges");
    assert_eq!((p.get(0, 0), p.mat_at(0, 0), p.mat_at(1, 0)), (0xff10_2030, Mat::Glass, Mat::Metal));
    // Points stay on the pixel they were set on, even where something was cut off.
    let i = item("[item x]\ngrip = 3 1\nsize = 200%\n|..qr.|\n|..wr.|\n|..rr.|\ncolour q = red\n");
    assert_eq!(i.extra.unwrap().grip, Some((2.0, 2.0, false)));
    // A file, painted over and twice as large.
    let (m, pack, _) = read_with("[item x]\npicture = dot.png\ncolour #d9413f = blue ice\nsize = 2\n", &[("dot.png", dot(5, 4))]);
    assert!(m.problems.is_empty(), "{:?}", m.problems);
    let p = &pack.items[0].extra.unwrap().pic;
    assert_eq!((p.w, p.h, p.get(3, 3) & 0xff_ffff, p.mat_at(3, 3)), (10, 8, 0x4a6cb8, Mat::Ice));
}

#[test]
fn maps_are_what_they_were_drawn_like() {
    let mut all = lab::mods();
    let (_, places) = make(&mut all);
    let m = (places[0].make)(0);
    assert_eq!(m.bounds, v2(1088.0, 416.0));
    let solid = |x: f32, y: f32| m.blocks.iter().find(|b| b.has(v2(x, y))).map(|b| b.skin);
    // Everything lies one wall to the right.
    let at = |x: usize, y: usize| (64.0 + x as f32 * 32.0 + 16.0, y as f32 * 32.0 + 16.0);
    let tile = |x: usize, y: usize| solid(at(x, y).0, at(x, y).1);
    assert_eq!([tile(0, 0), tile(4, 1), tile(1, 9), tile(15, 6), tile(24, 8)], [Some(Skin::Rock), None, Some(Skin::Soil), Some(Skin::Brick), Some(Skin::Rock)]);
    // The corner of the stairs has become a slope: solid in its lower half.
    let (x, y) = at(22, 8);
    assert_eq!((solid(x + 9.0, y + 9.0), solid(x - 9.0, y - 9.0)), (Some(Skin::Rock), None));
    // Two lakes of water and one of goo.
    let names: Vec<&str> = m.pools.iter().map(|p| all_liquids(p.k)).collect();
    assert_eq!(names, ["water", "water", "goo"]);
    let lake = &m.pools[0];
    assert_eq!((lake.x0, lake.x1, lake.bottom), (64.0 + 7.0 * 32.0 + 32.0, 64.0 + 15.0 * 32.0, 12.0 * 32.0));
    assert_eq!((m.props.len(), m.props[0].key, m.lamps.len()), (1, "crate", 1));
    assert_eq!((m.gravity, m.temp, m.air.len()), (0.5, 5.0, 1));
    // The view begins above the spot that was marked.
    assert!((m.start.x - at(4, 4).0).abs() < 1.0 && m.start.y < at(4, 4).1);
    let m = (places[1].make)(0);
    assert_eq!((m.pools.len(), m.props.len(), m.lamps.len() >= 1, m.lives.len()), (1, 2, true, 2));
    assert!(m.props[1].flip && m.props[1].fixed && m.props[0].key == "Lab/cube");
    assert_eq!(m.horizon, 800.0);
}

fn all_liquids(k: u16) -> &'static str {
    match k as usize {
        k if k < BASE.len() => BASE[k].key,
        k if k == BASE.len() => "goo",
        _ => "soup",
    }
}

#[test]
fn mods_live_in_folders_and_zip_files() {
    let dir = std::env::temp_dir().join(format!("squashbox-find-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let (near, mine) = (dir.join("near"), dir.join("mine"));
    let write = |p: PathBuf, d: &[u8]| {
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, d).unwrap();
    };
    let text = |n: &str| format!("name = {n}\n[item duck2]\nlike = duck\n");
    write(near.join("Alpha").join("mod.txt"), text("Alpha near").as_bytes());
    write(near.join("Beta").join("mod.txt"), text("Beta near").as_bytes());
    write(near.join("No Mod").join("readme.txt"), b"hello");
    write(mine.join("alpha").join("MOD.TXT"), text("Alpha mine").as_bytes());
    write(mine.join("alpha").join("pics").join("a.png"), &dot(4, 4));
    write(mine.join("alpha").join("evil.exe"), b"MZ");
    let files: Files = vec![("Gamma/mod.txt".into(), text("Gamma zipped").into_bytes()), ("Gamma/b.png".into(), dot(3, 3)), ("Gamma/.git/x.txt".into(), vec![1])];
    write(mine.join("Gamma 1.2.zip"), &zip(&files));
    write(mine.join("Broken.zip"), b"PK\x03\x04 nothing of value");
    // Notepad likes to save it like this.
    let wide: Vec<u8> = [0xff, 0xfe].into_iter().chain(text("Weite Welt").encode_utf16().flat_map(|c| c.to_le_bytes())).collect();
    write(mine.join("wide").join("mod.txt"), &wide);

    let all = find_all(Some(&near), Some(&mine), &["BETA".to_string()]);
    let all: Vec<&Mod> = all.iter().filter(|m| m.home != Home::Game).collect();
    let names: Vec<String> = all.iter().map(|m| m.name()).collect();
    assert_eq!(names, ["Alpha mine", "Beta near", "Gamma zipped", "Weite Welt"]);
    assert_eq!(all.iter().map(|m| m.on).collect::<Vec<_>>(), [true, false, true, true]);
    assert_eq!(all[0].files.iter().map(|f| f.0.as_str()).collect::<Vec<_>>(), ["pics/a.png"], "only what a mod can use");
    assert_eq!((all[2].id.as_str(), all[2].files.len(), all[2].home.clone()), ("Gamma 1.2", 1, Home::Near));

    // Passing one on and getting it back.
    let again = from_zip("alpha", &all[0].zipped()).unwrap();
    assert_eq!((again.doc.clone(), again.files.clone()), (all[0].doc.clone(), all[0].files.clone()));
    let _ = std::fs::remove_dir_all(&dir);
}

/// Nobody has to be able to write perfectly, and some people are nasty. Whatever is in a mod, the
/// game goes on.
#[test]
fn nonsense_never_hurts() {
    let text = lab::text();
    crate::jobs::par_for(160, &|seed| {
        let mut all = [Mod::new("odd", &lab::nonsense(seed as u64 + 1)), Mod::new("", "[item ]\n[place a]\n|@|"), Mod::new("Lab", &text)];
        all[0].put("dot.png", dot(3, 3));
        let (pack, places) = make(&mut all);
        for i in &pack.items {
            assert!(!i.key.is_empty() && i.key.len() < 255);
            if let Some(e) = i.extra.filter(|_| !matches!(i.act, Act::Folk(_) | Act::Liquid(_))) {
                let s = crate::game::solid::solid(&e.pic).unwrap();
                let kg = s.mass * e.heft;
                assert!(kg.is_finite() && (0.04..2600.0).contains(&kg), "{}: {kg} kg", i.key);
            }
        }
        for p in places {
            let m = (p.make)(0);
            assert!(m.bounds.x <= 8192.0 && m.bounds.y <= 4096.0 && m.start.is_finite());
        }
    });
}
#[test]
fn a_look_shows_everything_and_leaves_nothing_behind() {
    let mods = lab::mods();
    // The second one only makes sense together with the first.
    let l = inspect(&mods, 1);
    assert!(l.problems.is_empty(), "{:?}", l.problems);
    assert_eq!((l.pics.len(), l.keys[0].as_str()), (2, "annex/cube"));
    let p = l.pics[0].as_ref().unwrap();
    assert_eq!((p.w, p.h), (32, 32));
    assert_eq!(l.raws[0].as_ref().map(|p| (p.w, p.h)), Some((16, 16)), "before it was made larger");

    let mut m = Mod::new("m", "[item a]\npicture = dot.png\ngun = nails\n[folk f]\nlike = melon\n[liquid l]\ncolour = red\n[place p]\ntile x = thing a\ntile y = brick\n|xy#~|\n[item bad]\n");
    m.put("dot.png", dot(9, 7));
    m.on = false;
    let l = inspect(&[mods[0].clone(), m, mods[1].clone()], 1);
    assert_eq!(l.problems.len(), 1, "{:?}", l.problems);
    assert_eq!(l.keys, ["m/a", "m/f", "m/l", "m/p", ""]);
    assert_eq!(l.pics.iter().map(|p| p.is_some()).collect::<Vec<_>>(), [true, true, true, false, false]);
    assert!(matches!(l.acts[0], Some(Act::Gun(_))));
    assert_eq!(l.raws[0].as_ref().map(|p| (p.w, p.h)), Some((9, 7)));
    let sheet = crate::art::folk::layout(&crate::art::folk::doll(&SPECIES[2])).0;
    assert_eq!(l.raws[1].as_ref().map(|p| (p.w, p.h)), Some(sheet));
    let what = |c: char| l.tiles[3].iter().find(|t| t.0 == c).map(|t| &t.1);
    assert!(matches!(what('x'), Some(place::Swatch::Picture(p)) if p.w == 9));
    assert!(matches!(what('y'), Some(place::Swatch::Ground(Skin::Brick))));
    assert!(matches!(what('~'), Some(place::Swatch::Liquid(_))) && what('q').is_none());

    let t = std::time::Instant::now();
    for _ in 0..20 {
        inspect(&mods, 0);
    }
    println!("a look at {} things takes {:.2} ms", mods[0].doc.quiet().sections.len(), t.elapsed().as_secs_f32() * 50.0);
}

#[test]
fn spots_on_pictures_can_be_moved() {
    use item::{spot, with_spot};
    assert_eq!(spot("6 9 aimed"), Some((6.0, 9.0)));
    assert_eq!(spot("party horn 2 10.5 4 rope 10 40"), Some((2.0, 10.5)));
    assert_eq!((spot("bell"), spot("3"), spot("")), (None, None, None));
    assert_eq!(with_spot("bell 10, 4 rope 10 40", (7.0, 8.0)), "bell 7 8 rope 10 40");
    assert_eq!(with_spot("bell", (7.0, 8.5)), "bell 7 8.5");
    assert_eq!(with_spot("", (1.0, 2.0)), "1 2");
}

/// File names in a mod come from strangers, and they get written into the player's folder.
#[test]
fn nobody_gets_out_of_the_folder() {
    for bad in [
        "../x.png", "a/../../x.png", "/etc/x.png", "\\x.png", "a\\..\\x.png", "C:/x.png", "c:x.png", "a//x.png", ".hidden.png", "a/.git/x.png", "con.png", "a/NUL.txt", "lpt1.png", "x.png ", "x.exe", "x", "", "a/x.png/", "__MACOSX/x.png",
        "x\0.png", "x\n.png", "x?.png", "a*/x.png", "x.png:evil.png", "dir./x.png", "dir /x.png",
    ] {
        assert!(!wanted(bad), "{bad:?} is fine?");
    }
    assert!(!wanted(&format!("{}.png", "x".repeat(300))));
    for good in ["mod.txt", "x.png", "pictures/My Duck.PNG", "żółw.png", "furniture/home.sqsh", "x.y.png", "console.png", "computer.png"] {
        assert!(wanted(good), "{good:?} isn't fine?");
    }
    // The same goes for whatever is in a zip file.
    let files: Files = vec![("mod.txt".into(), b"name = X\n[item a]\nlike = duck\n".to_vec()), ("../../evil.png".into(), vec![1]), ("sub/ok.png".into(), lab::dot(4, 4))];
    let m = from_zip("x", &crate::zip::zip(&files)).expect("a mod");
    assert_eq!(m.files.iter().map(|f| f.0.as_str()).collect::<Vec<_>>(), ["sub/ok.png"]);
    // And whatever a mod itself says about files.
    let mut m = Mod::new("x", "name = X\n[item a]\npicture = ../../secret.png\nmade of = wood\n");
    m.put("ok.png", lab::dot(4, 4));
    assert_eq!(inspect(&[m], 0).problems.len(), 1);
}
