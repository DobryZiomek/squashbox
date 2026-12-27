//! Scripted little scenes, rendered without a window. Good for checking the look of things and for
//! the pictures in the README. Run with `squashbox --shot DIR [scene]`.

use crate::app::pages::Page;
use crate::app::store::Store;
use crate::app::workshop::{Aid, Tab, GROUNDS};
use crate::app::{pointer_art, App, Button, Go, Key};
use crate::game::catalog::*;
use crate::game::draw::{Frame, Painter};
use crate::game::folk::Order;
use crate::game::*;
use crate::gfx::backdrop::Backdrop;
use crate::gfx::png;
use crate::gfx::view::View;
use crate::math::*;
use crate::phys::NONE;
use std::sync::OnceLock;

pub struct Film {
    pub g: Game,
    back: Backdrop,
    view: View,
    pt: Painter,
    /// Middle of the picture.
    pub at: V2,
    pub floor: f32,
}

/// One finished picture.
pub struct Still {
    w: i32,
    h: i32,
    px: Vec<u32>,
}

impl Film {
    pub fn new(map: usize) -> Film {
        Film::of(maps::map(map))
    }

    /// With a map that may be one of many, like the Wildlands.
    fn of(m: maps::Map) -> Film {
        let back = (m.back)(m.horizon);
        let (at, floor) = (m.start, m.horizon);
        Film { g: Game::new(m), back, view: View::default(), pt: Painter::default(), at, floor }
    }

    /// Spawn something `up` pixels above the floor.
    pub fn put(&mut self, key: &str, x: f32, up: f32, flip: bool) -> Id {
        let i = find(key).unwrap_or_else(|| panic!("no item called {key}"));
        let h = picture(i).h as f32;
        let pad = if matches!(items()[i as usize].act, Act::Folk(_)) { 4.0 } else { 0.0 };
        self.g.spawn(i, v2(self.at.x + x, self.floor - up - h * 0.5 + pad), flip)[0]
    }

    pub fn run(&mut self, seconds: f32) {
        for _ in 0..(seconds * 60.0).round() as usize {
            self.g.step();
        }
    }

    pub fn pos(&self, id: Id) -> V2 {
        self.g.phys.bodies[id as usize].pos
    }

    /// Put an item into the near hand of the folk that owns `who`.
    pub fn arm(&mut self, who: Id, key: &str) -> Id {
        let (f, _) = self.g.limb(who).expect("not a folk");
        let hand = self.g.folks[f].part[crate::art::folk::part::FORE_R];
        let p = self.pos(hand);
        let it = self.g.spawn(find(key).unwrap(), p, self.g.folks[f].flip)[0];
        assert!(self.g.give(it, hand), "can't hold {key}");
        it
    }

    pub fn shoot(&mut self, w: i32, h: i32) -> Still {
        self.view.resize(w, h);
        let b = self.g.map.bounds;
        let cam = v2((self.at.x - w as f32 * 0.5).clamp(0.0, (b.x - w as f32).max(0.0)).round(), (self.at.y - h as f32 * 0.5).clamp(0.0, (b.y - h as f32).max(0.0)).round());
        self.g.draw(&mut self.view, &Frame { back: &self.back, cam, alpha: 1.0, hover: None, extra: &[] }, &mut self.pt);
        Still { w, h, px: self.view.out.clone() }
    }
}

/// Lay pictures of one size out in a grid.
pub fn grid(path: &str, cols: usize, stills: &[Still], scale: usize) {
    let s = sheet(cols, stills);
    png::save(path, s.w as usize, s.h as usize, &s.px, scale).expect("could not write the picture");
}

fn sheet(cols: usize, stills: &[Still]) -> Still {
    let (w, h) = (stills[0].w, stills[0].h);
    let rows = stills.len().div_ceil(cols) as i32;
    let (tw, th) = ((w + 2) * cols as i32 - 2, (h + 2) * rows - 2);
    let mut px = vec![0x10_0c14u32; (tw * th) as usize];
    for (i, s) in stills.iter().enumerate() {
        let (ox, oy) = ((i % cols) as i32 * (w + 2), (i / cols) as i32 * (h + 2));
        for y in 0..h {
            let from = (y * w) as usize;
            let to = ((oy + y) * tw + ox) as usize;
            px[to..to + w as usize].copy_from_slice(&s.px[from..from + w as usize]);
        }
    }
    Still { w: tw, h: th, px }
}

type Scene = (&'static str, fn(&str));

pub const SCENES: &[Scene] = &[
    ("arsenal", arsenal),
    ("armoury", armoury),
    ("bombs", bombs),
    ("workshop", workshop),
    ("yard", yard),
    ("furniture", furniture),
    ("switches", switches),
    ("garden", garden),
    ("harvest", harvest),
    ("lineup", lineup),
    ("walk", walk),
    ("getup", getup),
    ("guns", guns),
    ("boom", boom),
    ("machines", machines),
    ("signals", signals),
    ("pond", pond),
    ("fire", fire),
    ("ropes", ropes),
    ("harm", harm),
    ("maps", all_maps),
    ("cards", all_cards),
    ("editor", |p| grid(p, 1, &[pic_editor()], 1)),
    ("liquids", liquids),
    ("pours", pours),
    ("brews", brews),
    ("title", ui_title),
    ("stall", ui_stall),
    ("menus", ui_menus),
    ("pouring", ui_pouring),
    ("shelves", ui_shelves),
    ("places", ui_places),
    ("fillings", ui_fillings),
    ("mods", ui_mods),
    ("shop", ui_shop),
    ("modplay", ui_modplay),
    ("grounds", ui_grounds),
    ("build", ui_build),
];

/// A whole place in broad strips from left to right: `place:KEY`, or `place:KEY:NUMBER:UP:HIGH` with
/// how far above the ground to begin and how much to show. With `:BY` after that, all of it in one
/// picture that is so many times smaller.
fn survey(dir: &str, what: &str) {
    let mut words = what.split(':').skip(1);
    let key = words.next().unwrap_or("patch");
    let mut num = |other: i32| words.next().and_then(|w| w.parse().ok()).unwrap_or(other);
    let (number, up, high, by) = (num(1), num(470), num(760), num(1));
    let i = maps::find(key).unwrap_or_else(|| panic!("no place called {key}"));
    let m = maps::map_no(i, number as u32);
    let start = std::time::Instant::now();
    let wide = m.bounds.x as i32;
    let mut f = Film::of(m);
    f.g.furnish();
    println!("{key}: painted in {} ms", start.elapsed().as_millis());
    f.run(4.0);
    let n = (wide + 1535) / 1536;
    let high = high.min(f.g.map.bounds.y as i32);
    let (w, h) = (wide / by, high / by);
    let mut all = vec![0u32; (w * h) as usize];
    for k in 0..n {
        f.at = v2(k as f32 * 1536.0 + 768.0, f.floor - up as f32 + high as f32 * 0.5);
        let s = f.shoot(1536.min(wide), high);
        if by > 1 {
            // The last one can't go on beyond the end of the world, so it begins earlier.
            let (s, x) = (s.shrink(by), (k * 1536).min(wide - 1536.min(wide)) / by);
            for y in 0..h.min(s.h) {
                let n = s.w.min(w - x) as usize;
                all[(y * w + x) as usize..][..n].copy_from_slice(&s.px[(y * s.w) as usize..][..n]);
            }
            continue;
        }
        png::save(&format!("{dir}/{}_{k}.png", key.rsplit('/').next().unwrap_or(key)), s.w as usize, s.h as usize, &s.px, 1).expect("could not write the picture");
    }
    if by > 1 {
        png::save(&format!("{dir}/{}_all.png", key.rsplit('/').next().unwrap_or(key)), w as usize, h as usize, &all, 1).expect("could not write the picture");
    }
}

/// Four times smaller, to see whole worlds at once: `wilds:FROM:COUNT`, four seeds to a picture.
fn overview(dir: &str, what: &str) {
    let num: Vec<u32> = what.split(':').skip(1).filter_map(|w| w.parse().ok()).collect();
    let (from, count) = (num.first().copied().unwrap_or(1), num.get(1).copied().unwrap_or(4));
    let place = maps::find("wild").expect("no wildlands");
    const W: i32 = 1536;
    const H: i32 = 340;
    let strips: Vec<std::sync::OnceLock<Vec<u32>>> = (0..count).map(|_| Default::default()).collect();
    crate::jobs::par_for(count as usize, &|i| {
        let mut f = Film::of(maps::map_no(place, from + i as u32));
        f.g.furnish();
        f.run(3.0);
        let mut out = vec![0u32; (W * H) as usize];
        for k in 0..4 {
            f.at = v2(k as f32 * 1536.0 + 768.0, f.floor - 860.0 + H as f32 * 2.0);
            let s = f.shoot(W, H * 4).shrink(4);
            for y in 0..H {
                let (to, from) = ((y * W + k * W / 4) as usize, (y * s.w) as usize);
                out[to..to + s.w as usize].copy_from_slice(&s.px[from..from + s.w as usize]);
            }
        }
        let _ = strips[i].set(out);
    });
    for (n, four) in strips.chunks(4).enumerate() {
        let px: Vec<u32> = four.iter().flat_map(|s| s.get().expect("painted").iter().copied()).collect();
        png::save(&format!("{dir}/wilds_{:03}.png", from as usize + n * 4), W as usize, px.len() / W as usize, &px, 1).expect("could not write the picture");
    }
}

/// A mod from a folder with everything it has, at rest and in use: `mod:FOLDER`, or `mod:FOLDER#KEY` for a
/// single thing. Handy for looking at a mod without starting the game again and again.
fn showcase(dir: &str, what: &str) {
    let (folder, one) = what["mod:".len()..].split_once('#').unwrap_or((&what["mod:".len()..], ""));
    let at = std::path::Path::new(folder);
    let id = at.file_name().and_then(|n| n.to_str()).expect("a folder with a mod in it");
    let mut all = [crate::mods::from_folder(id, at).expect("no mod there")];
    crate::mods::install(&mut all);
    for p in &all[0].problems {
        println!("line {}: {}", p.line, p.text);
    }
    let own: Vec<&Item> = items().iter().skip(base().len()).filter(|i| one.is_empty() || i.key.ends_with(&format!("/{one}"))).collect();
    let pics: Vec<(String, crate::gfx::pix::Sprite)> = own.iter().map(|i| (i.name.to_string(), crate::gfx::pix::Sprite::clone(picture(find(i.key).unwrap())))).collect();
    if !pics.is_empty() {
        crate::art::sheet::contact(&format!("{dir}/things.png"), 420, 4, &pics).expect("could not write the picture");
    }
    let rows: Vec<std::sync::OnceLock<Vec<Still>>> = own.iter().map(|_| Default::default()).collect();
    crate::jobs::par_for(own.len(), &|n| {
        let i = own[n];
        let mut f = Film::new(1);
        f.at.y = f.floor - 74.0;
        let mut out = Vec::new();
        let mut snap = |f: &mut Film, t: f32| {
            f.run(t);
            out.push(f.shoot(320, 170));
        };
        let who = match i.act {
            Act::Liquid(k) => {
                basin(&mut f, k as usize, -70.0, 60.0, 60.0);
                f.put("pumpkin", 110.0, 1.0, true)
            }
            Act::Gun(_) if i.extra.is_some_and(|e| e.grip.is_some()) => {
                f.put("melon", 100.0, 1.0, true);
                let w = f.put("pumpkin", -100.0, 1.0, false);
                f.run(0.05);
                f.arm(w, i.key)
            }
            _ => {
                f.put("pumpkin", 72.0, 1.0, true);
                f.put(i.key, -40.0, 4.0, false)
            }
        };
        snap(&mut f, 0.9);
        if !matches!(i.act, Act::Liquid(_)) {
            f.g.activate(who, true);
        }
        snap(&mut f, 0.2);
        snap(&mut f, 1.0);
        snap(&mut f, 3.0);
        let _ = rows[n].set(out);
    });
    for (n, some) in rows.chunks(5).enumerate() {
        let all: Vec<Still> = some.iter().flat_map(|r| r.get().expect("filmed").iter().map(|s| Still { w: s.w, h: s.h, px: s.px.clone() })).collect();
        grid(&format!("{dir}/use_{n}.png"), 4, &all, 1);
    }
    for p in maps::places().iter().skip(maps::own()).filter(|p| one.is_empty() || p.key.ends_with(&format!("/{one}"))) {
        survey(dir, &format!("place:{}", p.key));
    }
    println!("{} things from {id}", own.len());
}

pub fn run(dir: &str, only: Option<&str>) {
    if let Some(what) = only.filter(|o| o.starts_with("mod:")) {
        return showcase(dir, what);
    }
    if let Some(what) = only.filter(|o| o.starts_with("place:")) {
        return survey(dir, what);
    }
    if let Some(what) = only.filter(|o| o.starts_with("wilds:")) {
        return overview(dir, what);
    }
    let list: Vec<&Scene> = SCENES.iter().filter(|s| only.is_none_or(|o| o == s.0)).collect();
    crate::jobs::par_for(list.len(), &|i| (list[i].1)(&format!("{dir}/{}.png", list[i].0)));
    println!("{} scenes in {dir}", list.len());
}

impl Still {
    /// So many times smaller, every pixel the average of what was there.
    fn shrink(&self, by: i32) -> Still {
        let (w, h) = (self.w / by, self.h / by);
        let mut px = Vec::with_capacity((w * h) as usize);
        for (y, x) in (0..h).flat_map(|y| (0..w).map(move |x| (y, x))) {
            let mut sum = [0u32; 3];
            for q in 0..by * by {
                let c = self.px[((y * by + q / by) * self.w + x * by + q % by) as usize];
                sum = [sum[0] + (c >> 16 & 255), sum[1] + (c >> 8 & 255), sum[2] + (c & 255)];
            }
            let [r, g, b] = sum.map(|s| s / (by * by) as u32);
            px.push(r << 16 | g << 8 | b);
        }
        Still { w, h, px }
    }
    /// Only every other pixel, which loses nothing of the interface at twice its size.
    fn half(&self) -> Still {
        let (w, h) = (self.w / 2, self.h / 2);
        let px = (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).map(|(x, y)| self.px[(y * 2 * self.w + x * 2) as usize]).collect();
        Still { w, h, px }
    }
}

/// The whole program, played by a script.
pub struct Stage {
    pub app: App,
    w: usize,
    h: usize,
    buf: Vec<u32>,
}

const SW: usize = 1280;
const SH: usize = 720;

impl Stage {
    pub fn new() -> Stage {
        Stage { app: App::new(Store::none(), Default::default()), w: SW, h: SH, buf: vec![0; SW * SH] }
    }
    /// With mods in it, in a window of any size.
    pub fn modded(w: usize, h: usize) -> Stage {
        Stage { app: App::with_mods(Store::none(), Default::default(), None), w, h, buf: vec![0; w * h] }
    }
    pub fn run(&mut self, seconds: f32) {
        for _ in 0..(seconds * 60.0).round() as usize {
            self.app.frame(self.w, self.h, 1.0 / 60.0, &mut self.buf);
        }
    }
    pub fn go(&mut self, map: usize) {
        self.run(0.5);
        self.app.visit(map);
        self.run(1.0);
    }
    /// Move the pointer, in interface pixels.
    pub fn point(&mut self, x: i32, y: i32) {
        self.app.pointer_moved(x as f32 * 2.0 + 1.0, y as f32 * 2.0 + 1.0);
        self.run(0.05);
    }
    pub fn over(&mut self, p: V2) {
        let q = self.app.play.to_window(p);
        self.app.pointer_moved(q.x, q.y);
        self.run(0.05);
    }
    pub fn click(&mut self, b: Button) {
        self.app.button(b, true);
        self.run(0.034);
        self.app.button(b, false);
        self.run(0.034);
    }
    pub fn tap(&mut self, k: Key) {
        self.app.key(k, true, false);
        self.run(0.034);
        self.app.key(k, false, false);
        self.run(0.034);
    }
    pub fn put(&mut self, key: &str, x: f32, up: f32) -> Id {
        let p = &mut self.app.play;
        let (at, floor) = (p.g.map.start, p.g.map.horizon);
        let i = find(key).expect("no such item");
        p.g.spawn(i, v2(at.x + x, floor - up - picture(i).h as f32 * 0.5), false)[0]
    }
    /// The window as it looks now, pointer included.
    pub fn still(&self) -> Still {
        let mut px = self.buf.clone();
        let (s, (hx, hy)) = pointer_art(self.app.pointer());
        let (mx, my) = (self.app.inp.at.x as i32 / 2 - hx, self.app.inp.at.y as i32 / 2 - hy);
        for y in 0..s.h * 2 {
            for x in 0..s.w * 2 {
                let (u, v, c) = (mx * 2 + x, my * 2 + y, s.get(x / 2, y / 2));
                if c != 0 && u >= 0 && v >= 0 && u < self.w as i32 && v < self.h as i32 {
                    px[v as usize * self.w + u as usize] = c & 0xff_ffff;
                }
            }
        }
        Still { w: self.w as i32, h: self.h as i32, px }
    }
}

// ---- pictures for the README ------------------------------------------------------------

/// The pictures in the README, made by the game itself so they never go stale.
pub fn pictures(dir: &str) {
    let list: [(&str, fn() -> Still); 10] = [
        ("title", pic_title),
        ("mayhem", pic_mayhem),
        ("liquids", pic_liquids),
        ("machine", pic_machine),
        ("garden", pic_garden),
        ("places", pic_places),
        ("editor", pic_editor),
        ("workshop", pic_workshop),
        ("pond", pic_pond),
        ("moon", pic_moon),
    ];
    crate::jobs::par_for(list.len(), &|i| grid(&format!("{dir}/{}.png", list[i].0), 1, &[(list[i].1)()], 1));
    println!("{} pictures in {dir}", list.len());
}

fn pic_title() -> Still {
    let mut s = Stage::new();
    s.point(168, 322);
    s.run(3.7);
    s.still()
}

/// A place with the hints out of the way and nothing in it yet.
fn place(map: usize) -> Stage {
    let mut s = Stage::new();
    s.app.set.learnt = 99;
    s.go(map);
    s
}

fn pic_mayhem() -> Still {
    let mut s = place(0);
    let g = &mut s.app.play.g;
    let mid = g.map.start.x;
    let mut put = |key: &str, x: f32, up: f32, flip: bool| {
        let i = find(key).expect("no such item");
        let foot = if matches!(items()[i as usize].act, Act::Folk(_)) { 4.0 } else { 0.0 };
        g.spawn(i, v2(mid + x, g.map.horizon - up - picture(i).h as f32 * 0.5 + foot), flip)[0]
    };
    let shooter = put("butternut", -262.0, 1.0, false);
    let gun = put("rifle", -240.0, 60.0, false);
    let hay = put("hay", -150.0, 0.0, false);
    put("luffa", -196.0, 1.0, false);
    let tnt = put("dynamite", -8.0, 0.0, false);
    put("pumpkin", -52.0, 1.0, false);
    put("melon", 46.0, 1.0, true);
    put("cuke", 88.0, 1.0, true);
    for i in 0..5 {
        put("crate", 118.0 + (i % 2) as f32 * 35.0, (i / 2) as f32 * 34.0, false);
    }
    put("duck", 134.0, 104.0, true);
    let hand = g.folks[g.limb(shooter).expect("not a folk").0].part[crate::art::folk::part::FORE_R];
    g.give(gun, hand);
    s.run(0.5);
    s.app.play.g.activate(tnt, true);
    s.run(1.2);
    s.app.play.g.ignite(hay);
    s.run(2.75);
    s.app.play.g.activate(gun, true);
    s.run(0.12);
    s.point(300, 120);
    s.still()
}

fn pic_machine() -> Still {
    let mut s = place(2);
    let ids: Vec<Id> = [("battery", -270.0, 0.0), ("lever", -212.0, 0.0), ("gate_and", -160.0, 0.0), ("post", -104.0, 0.0), ("saw", -30.0, 0.0), ("post", 118.0, 0.0), ("siren", 72.0, 0.0), ("lantern", -58.0, 120.0)]
        .into_iter()
        .map(|(k, x, up)| s.put(k, x, up))
        .collect();
    let bulbs: Vec<Id> = (0..4).map(|i| s.put("bulb", -66.0 + i as f32 * 48.0, 96.0)).collect();
    s.put("melon", 26.0, 1.0);
    s.run(0.1);
    let g = &mut s.app.play.g;
    let at = |g: &Game, i: Id| g.phys.bodies[i as usize].pos;
    for p in [ids[3], ids[5]] {
        g.freeze(p, true);
    }
    for i in [ids[0], ids[1], ids[2], ids[6]] {
        g.freeze(i, true);
    }
    s.run(0.3);
    let g = &mut s.app.play.g;
    for (i, &b) in bulbs.iter().enumerate() {
        let q = at(g, b);
        g.tie(Tie::Rope, NONE, b, q - v2(0.0, 70.0), q - v2(0.0, 8.0), true);
        let from = if i == 0 { ids[2] } else { bulbs[i - 1] };
        g.tie(Tie::Wire, from, b, at(g, from), q, true);
    }
    for (a, b) in [(ids[0], ids[2]), (ids[1], ids[2]), (ids[2], ids[4]), (bulbs[3], ids[6])] {
        g.tie(Tie::Wire, a, b, at(g, a), at(g, b), true);
    }
    g.activate(ids[0], true);
    g.activate(ids[1], true);
    s.run(1.4);
    s.point(250, 330);
    s.still()
}

/// Glass tanks, and lava out of thin air.
fn pic_liquids() -> Still {
    let mut s = place(0);
    s.app.play.g.clear();
    let tanks = [("liq_water", -262.0), ("liq_toxic", -160.0), ("liq_milk", -58.0)];
    for (_, x) in tanks {
        let t = s.put("tank", x, 0.0);
        s.app.play.g.freeze(t, true);
    }
    s.run(0.1);
    for (key, x) in tanks {
        let Act::Liquid(k) = items()[find(key).expect("no such liquid") as usize].act else { continue };
        let g = &mut s.app.play.g;
        for i in 0..160 {
            let p = v2(g.map.start.x + x - 36.0 + (i % 16) as f32 * 4.8, g.map.horizon - 9.0 - (i / 16) as f32 * 4.6);
            g.pour(k, p, V2::ZERO, 0.4, 1, 0);
        }
    }
    s.run(1.0);
    for (key, x, up) in [("duck", -270.0, 62.0), ("luffa", -160.0, 62.0), ("ball", -58.0, 62.0), ("smallcrate", 80.0, 0.0), ("smallcrate", 106.0, 0.0), ("smallcrate", 93.0, 24.0), ("pumpkin", 26.0, 0.0)] {
        s.put(key, x, up);
    }
    s.run(0.6);
    s.app.play.choose(Some(crate::app::play::Pick::Item(find("liq_lava").expect("no lava"))));
    s.app.stall.shelf = 7;
    s.point(410, 118);
    s.app.button(Button::Left, true);
    s.run(1.4);
    s.still()
}

/// One of everything that grows, a minute later.
fn pic_garden() -> Still {
    let mut s = place(9);
    let mid = 4930.0 - s.app.play.g.map.start.x;
    s.app.play.at = v2(4930.0, s.app.play.g.map.horizon - 130.0);
    for (seed, x) in [("seed_oak", -236.0), ("seed_pumpkin", -120.0), ("seed_sunflower", -66.0), ("seed_bean", 10.0), ("seed_snapper", 120.0), ("seed_glow", 196.0), ("seed_cactus", 262.0)] {
        s.put(seed, mid + x, 1.0);
    }
    for _ in 0..50 * 60 {
        s.app.play.g.step();
    }
    s.put("cuke", mid + 92.0, 0.0);
    s.put("butternut", mid - 170.0, 0.0);
    s.tap(Key::Tab);
    s.run(0.7);
    s.point(330, 60);
    s.still()
}
/// All places there are, at half their size.
fn pic_places() -> Still {
    // Where to look, how far above the ground, and who is there.
    const VIEWS: [(&str, f32, f32, &str, f32, f32); 24] = [
        ("patch", 3800.0, 120.0, "pumpkin", -90.0, 1.0),
        ("shed", 2540.0, 150.0, "dummy", 0.0, 1.0),
        ("cellar", 1800.0, 230.0, "calabash", 60.0, 255.0),
        ("quarry", 2200.0, 120.0, "butternut", 200.0, 1.0),
        ("pond", 2300.0, 60.0, "luffa", 40.0, 20.0),
        ("moon", 4550.0, 110.0, "melon", 180.0, 1.0),
        ("downtown", 1560.0, 180.0, "cuke", 200.0, 1.0),
        ("foundry", 2290.0, 60.0, "calabash", -90.0, 165.0),
        ("lab", 3480.0, 150.0, "pumpkin", -150.0, 1.0),
        ("farm", 2300.0, 180.0, "melon", -260.0, 1.0),
        ("cave", 3560.0, 130.0, "luffa", 40.0, 1.0),
        ("canyon", 1720.0, 110.0, "cuke", 40.0, 1.0),
        ("frost", 5210.0, 120.0, "butternut", -240.0, 1.0),
        ("harbour", 3230.0, 110.0, "melon", -70.0, 68.0),
        ("fair", 2420.0, 150.0, "pumpkin", 140.0, 1.0),
        ("manor", 2760.0, 150.0, "cuke", 60.0, 1.0),
        ("castle", 3330.0, 140.0, "butternut", 30.0, 1.0),
        ("temple", 3430.0, 130.0, "calabash", -90.0, 1.0),
        ("volcano", 3110.0, 50.0, "luffa", 100.0, 7.0),
        ("orbit", 1010.0, 360.0, "melon", 60.0, 261.0),
        ("reef", 3760.0, -1130.0, "luffa", 40.0, -1229.0),
        ("highrise", 2570.0, 4470.0, "butternut", -84.0, 4393.0),
        ("kitchen", 1660.0, 1010.0, "pumpkin", -176.0, 901.0),
        ("wild", 3350.0, 240.0, "cuke", -60.0, 342.0),
    ];
    let out: Vec<std::sync::OnceLock<Still>> = VIEWS.iter().map(|_| Default::default()).collect();
    crate::jobs::par_for(VIEWS.len(), &|i| {
        let (key, x, up, who, from, high) = VIEWS[i];
        let mut f = Film::of(maps::map_no(maps::find(key).expect("no such place"), 1));
        f.g.furnish();
        f.at.x = x;
        f.put(who, from, high, false);
        if key == "highrise" {
            // Lunch.
            for (k, x) in [("pumpkin", -22.0), ("cuke", 34.0), ("calabash", 86.0)] {
                f.put(k, x, high, x > 0.0);
            }
        }
        f.at.y = f.floor - up;
        f.run(3.0);
        let _ = out[i].set(f.shoot(640, 360).shrink(2));
    });
    let all: Vec<Still> = out.into_iter().filter_map(|s| s.into_inner()).collect();
    let mut s = sheet(4, &all);
    // Thirty-two steps of every colour make a much smaller file, and nobody can tell.
    for c in &mut s.px {
        let step = |shift: u32| (((*c >> shift & 255) * 31 + 127) / 255 * 255 / 31) << shift;
        *c = step(16) | step(8) | step(0);
    }
    s
}

/// Somebody is moving in.
fn pic_editor() -> Still {
    let mut s = Stage::modded(SW, SH);
    s.app.set.learnt = 99;
    s.run(0.8);
    s.app.begin_place("Home Sweet Home", 4, 1, 7);
    s.run(7.0);
    s.point(300, 180);
    s.app.wheel(-3);
    s.run(1.0);
    // Where to click, in the pixels of the interface.
    let mut put = |aid: Aid, shelf: usize, what: &str, x: i32, y: i32| {
        s.app.show_list(&format!("take {shelf} {what}"));
        s.app.aid(aid);
        s.point(x, y);
        s.click(Button::Left);
        s.run(0.1);
    };
    for (what, x, y) in [("window", 320, 70), ("bed", 150, 100), ("portrait", 118, 62), ("wardrobe", 380, 100), ("bookcase", 104, 215), ("fireplace", 262, 215), ("painting", 206, 172), ("window", 330, 172), ("clock", 262, 172), ("barrel rack", 160, 325), ("preserves", 264, 325)] {
        put(Aid::Decor, 2, what, x, y);
    }
    for (what, x, y) in [("pumpkin", 222, 215), ("melon", 352, 215), ("jar", 372, 200), ("cuke", 300, 100), ("barrel", 210, 325)] {
        put(Aid::Thing, 1, what, x, y);
    }
    s.app.show_list("take 2 standing clock");
    s.app.aid(Aid::Decor);
    s.point(470, 214);
    s.run(0.3);
    s.still()
}

fn pic_workshop() -> Still {
    let mut s = Stage::modded(SW, SH);
    s.app.set.learnt = 99;
    s.run(0.8);
    s.app.open_mod("Kitchen Chaos");
    s.run(6.0);
    s.app.show_shop(Some(3), Tab::Picture);
    s.run(0.2);
    s.point(300, 150);
    s.still()
}

fn pic_pond() -> Still {
    let mut s = place(4);
    let (floor, start) = (s.app.play.g.map.horizon, s.app.play.g.map.start.x);
    s.app.play.at = v2(2570.0, floor + 30.0);
    s.tap(Key::Tab);
    for (k, x, up) in [("butternut", 2362.0, 14.0), ("pumpkin", 2654.0, -24.0), ("duck", 2520.0, -20.0), ("log", 2812.0, -20.0), ("luffa", 2790.0, 40.0), ("cuke", 2462.0, 0.0)] {
        s.put(k, x - start, up);
    }
    s.run(1.8);
    s.put("anvil", 2566.0 - start, 0.0);
    s.run(0.8);
    s.point(250, 60);
    s.still()
}

fn pic_moon() -> Still {
    let mut s = place(5);
    for (i, k) in ["pumpkin", "calabash", "melon", "luffa"].into_iter().enumerate() {
        let id = s.put(k, -240.0 + i as f32 * 100.0, 30.0 + (i * 37 % 60) as f32);
        let g = &mut s.app.play.g;
        let f = g.limb(id).expect("not a folk").0;
        for p in g.folks[f].part {
            g.phys.bodies[p as usize].vel = v2(-60.0 + i as f32 * 40.0, -150.0);
        }
    }
    s.put("lantern", -40.0, 0.0);
    s.put("truck", 60.0, 40.0);
    s.run(0.9);
    s.point(250, 60);
    s.still()
}

impl Default for Stage {
    fn default() -> Self {
        Stage::new()
    }
}

fn ui_title(path: &str) {
    let mut s = Stage::new();
    let mut out = Vec::new();
    s.point(300, 200);
    for t in [0.35, 0.35, 0.4, 2.6] {
        s.run(t);
        out.push(s.still());
    }
    grid(path, 2, &out, 1);
}

fn ui_stall(path: &str) {
    let mut s = Stage::new();
    s.go(0);
    let mut out = Vec::new();
    s.point(560, 130);
    out.push(s.still());
    s.click(Button::Left);
    s.point(250, 250);
    s.run(0.3);
    out.push(s.still());
    s.click(Button::Left);
    s.run(1.0);
    // Third shelf, first gun.
    s.point(534, 35);
    s.click(Button::Left);
    s.point(520, 110);
    out.push(s.still());
    s.click(Button::Left);
    s.point(330, 262);
    s.click(Button::Left);
    s.run(0.6);
    s.point(280, 232);
    out.push(s.still());
    grid(path, 2, &out, 1);
}

/// The fullest shelves, and how they scroll.
fn ui_shelves(path: &str) {
    let mut s = Stage::new();
    s.app.set.learnt = 99;
    s.go(1);
    let mut out = Vec::new();
    for shelf in [1, 3, 4, 5, 9, 10] {
        s.app.stall.shelf = shelf;
        s.point(560, 250);
        s.run(0.3);
        s.app.wheel(-3);
        s.run(0.6);
        out.push(s.still());
    }
    grid(path, 3, &out, 1);
}

/// Choosing a place, and one that grew from a seed.
fn ui_places(path: &str) {
    let mut s = Stage::new();
    s.app.set.learnt = 99;
    s.go(0);
    while !s.app.cards_ready() {
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    let mut out = Vec::new();
    s.app.show(Page::Maps);
    s.point(200, 150);
    s.run(1.0);
    out.push(s.still());
    for down in [3, 6, 4, 4] {
        s.app.wheel(-down);
        s.run(0.6);
        out.push(s.still());
    }
    s.app.travel(Go::Wild(maps::find("wild").unwrap(), 2024));
    s.run(1.2);
    out.push(s.still());
    s.tap(Key::Esc);
    s.run(0.4);
    out.push(s.still());
    s.app.show(Page::Help);
    s.run(0.6);
    out.push(s.still());
    grid(path, 2, &out, 1);
}

/// What the Workshop does with folk, liquids, places and pictures from elsewhere. And what mods do in play.
fn ui_shop(path: &str) {
    let text = "name = Film\n\n[item brick]\nname = Odd Brick\nmade of = stone\n|aaaaaaaaaa|\n|abbbbbbbba|\n|abbccccbba|\n|abbbbbbbba|\n|aaaaaaaaaa|\ncolour a = red\ncolour b = orange\ncolour c = yellow glow 120\n\n[item blaster]\nname = Blaster\nlike = rifle\ntint = teal\npower = 300\nburst = 3\npart = bell 26 2 weld\n\n[liquid goo]\nname = Goo\ncolour = green\nglow = 60\nsee-through = 40%\n\n[folk aubergine]\nname = Aubergine\nlike = butternut\nskin = purple\nface = 3\n\n[item broken]\nname = Broken\npicture = nothing.png\nweight = heavy\nwhen used: dance\n\n[place den]\nname = The Den\nsky = night\nsound = crickets\ntile x = thing duck\ntile y = decor hanging lamp\ntile L = lamp 200 yellow\n|################################|\n|#..............................#|\n|#..............................#|\n|#....L...................L.....#|\n|#..............................#|\n|#...........======.............#|\n|#..............................#|\n|#...@....x.......x.............#|\n|####%%%%%####~~~~~~#####bbbbbbb#|\n|####%%%%%####~~~~~~#####bbbbbbb#|\n|################################|\n";
    for (w, h, name) in [(1280, 720, "big"), (960, 540, "small")] {
        let mut s = Stage::modded(w, h);
        s.app.set.learnt = 99;
        s.run(0.8);
        s.app.bring_mod("Film", text);
        s.run(0.8);
        let mut out = Vec::new();
        s.point(w as i32 / 4, h as i32 / 4);
        for (at, tab) in [(0, Tab::Picture), (1, Tab::Picture), (3, Tab::Picture), (5, Tab::Picture), (2, Tab::Details), (4, Tab::Rules), (5, Tab::Details), (4, Tab::Text)] {
            s.app.show_shop(Some(at), tab);
            s.run(0.5);
            out.push(s.still().half());
        }
        // The spots of the rifle, and a few lists to choose from.
        s.app.show_shop(Some(1), Tab::Picture);
        s.run(0.1);
        s.tap(Key::S);
        s.run(0.3);
        out.push(s.still().half());
        let lists: [(usize, Tab, &str); 7] = [(0, Tab::Picture, "stuff"), (5, Tab::Picture, "tile"), (0, Tab::Rules, "when"), (4, Tab::Rules, "step"), (1, Tab::Details, "like"), (1, Tab::Picture, "part"), (0, Tab::Picture, "new")];
        for (at, tab, list) in lists {
            s.app.show_shop(Some(at), tab);
            s.run(0.1);
            s.app.show_list(list);
            s.run(0.4);
            out.push(s.still().half());
            s.tap(Key::Esc);
        }
        s.app.show(Page::Mods);
        s.run(0.4);
        out.push(s.still().half());
        grid(&path.replace(".png", &format!("_{name}.png")), 2, &out, 1);
    }
}

/// Everything a new place can start out as.
fn ui_grounds(path: &str) {
    let mut s = Stage::modded(SW, SH);
    s.app.set.learnt = 99;
    s.run(0.8);
    let mut out = Vec::new();
    s.app.show(Page::Plot);
    s.point(200, 200);
    s.run(0.4);
    out.push(s.still());
    for size in [0, 2] {
        s.app.plot_mut().size = size;
        s.run(0.3);
        out.push(s.still());
    }
    grid(&path.replace(".png", "_page.png"), 2, &out, 1);
    let mut out = Vec::new();
    for kind in 0..GROUNDS.len() {
        s.app.begin_place(GROUNDS[kind].0, kind, 1, 7);
        s.run(1.6);
        s.app.play.level = 1.0;
        s.point(600, 200);
        s.run(1.0);
        out.push(s.still());
    }
    grid(path, 3, &out, 1);
}

/// Building a place with everything there is for it.
fn ui_build(path: &str) {
    let mut s = Stage::modded(SW, SH);
    s.app.set.learnt = 99;
    s.run(0.8);
    let mut out = Vec::new();
    s.app.begin_place("Hilltop", 0, 1, 7);
    s.run(1.6);
    s.point(300, 120);
    s.run(0.3);
    out.push(s.still());
    // A line of planks in the air, and some things on it.
    let t = std::time::Instant::now();
    s.app.aid(Aid::Line);
    s.point(220, 130);
    s.run(0.1);
    s.app.button(Button::Left, true);
    s.run(0.05);
    s.point(420, 130);
    s.run(0.1);
    out.push(s.still());
    s.app.button(Button::Left, false);
    s.run(0.02);
    println!("a stroke: {} ms with everything", t.elapsed().as_millis());
    for (k, aid) in [Aid::Brush, Aid::Thing, Aid::Decor, Aid::Lamp, Aid::Air, Aid::Wall].into_iter().enumerate() {
        s.app.aid(aid);
        s.point(240 + k as i32 * 30, 110);
        s.run(0.1);
        out.push(s.still());
        if aid != Aid::Wall {
            s.click(Button::Left);
            s.run(0.1);
        }
    }
    let mut lists = Vec::new();
    for (list, down) in [("shelf 0", 0), ("shelf 2", 0), ("shelf 2", 22), ("shelf 2", 40), ("shelf 4", 0), ("shelf 5", 0)] {
        s.app.show_list(list);
        s.run(0.1);
        s.app.wheel(-down);
        s.run(0.6);
        lists.push(s.still());
        s.tap(Key::Esc);
        s.run(0.1);
    }
    grid(&path.replace(".png", "_lists.png"), 2, &lists, 1);
    s.app.aid(Aid::Hand);
    s.point(330, 110);
    s.run(0.1);
    s.click(Button::Left);
    s.run(0.2);
    out.push(s.still());
    s.tap(Key::Tab);
    s.run(0.3);
    out.push(s.still());
    s.tap(Key::Tab);
    s.app.show(Page::Help);
    s.run(0.3);
    out.push(s.still());
    s.tap(Key::Esc);
    s.tap(Key::Esc);
    s.tap(Key::Esc);
    s.run(0.3);
    out.push(s.still());
    s.tap(Key::Esc);
    s.tap(Key::M);
    s.run(1.0);
    out.push(s.still());
    s.app.show(Page::Maps);
    s.point(330, 90);
    s.run(1.0);
    out.push(s.still());
    s.app.wheel(-30);
    s.run(1.0);
    out.push(s.still());
    grid(path, 2, &out, 1);
}

/// Playing with a mod: speech bubbles, the way back to the Workshop, its shelf, and all the small sheets.
fn ui_modplay(path: &str) {
    let text = "name = Film\n\n[item brick]\nname = Odd Brick\nabout = It has a mind of its own.\nmade of = stone\n|aaaaaaaaaa|\n|abbbbbbbba|\n|abbccccbba|\n|abbbbbbbba|\n|aaaaaaaaaa|\ncolour a = red\ncolour b = orange\ncolour c = yellow glow 120\nwhen hit: say \"Ouch! Watch where you are going, please.\"\nevery 2 seconds: say \"Hello\"\n\n[item blaster]\nname = Blaster\nabout = Three rounds at once.\nlike = rifle\ntint = teal\nburst = 3\n\n[liquid goo]\nname = Goo\ncolour = green\nglow = 60\nsee-through = 40%\n\n[folk aubergine]\nname = Aubergine\nlike = butternut\nskin = purple\nface = 3\n\n[place den]\nname = The Den\nsky = night\nsound = crickets\ntile x = thing duck\ntile y = decor hanging lamp\ntile L = lamp 200 yellow\n|################################|\n|#..............................#|\n|#..............................#|\n|#....L...................L.....#|\n|#..............................#|\n|#...........======.............#|\n|#..............................#|\n|#...@....x.......x.............#|\n|####%%%%%####~~~~~~#####bbbbbbb#|\n|####%%%%%####~~~~~~#####bbbbbbb#|\n|################################|\n";
    let mut s = Stage::modded(SW, SH);
    s.app.set.learnt = 99;
    s.run(0.8);
    s.app.bring_mod("Film", text);
    s.run(0.8);
    let mut out = Vec::new();
    s.app.visit(maps::find("Film/den").expect("no den"));
    s.run(1.0);
    let at = s.app.play.g.map.start;
    for (key, x, up) in [("Film/brick", 30.0, 40.0), ("Film/aubergine", 90.0, 60.0), ("Film/blaster", 160.0, 40.0), ("Film/brick", 420.0, 90.0)] {
        s.app.play.g.spawn(find(key).expect("no such item"), at + v2(x, -up), false);
    }
    s.app.stall.shelf = crate::game::catalog::Cat::SHOWN.iter().position(|c| *c == Cat::Mods).unwrap_or(0);
    s.point(320, 170);
    s.run(1.3);
    out.push(s.still());
    // The tip of something on the shelf says who made it.
    s.point(493, 110);
    s.run(1.2);
    out.push(s.still());
    s.point(320, 170);
    s.tap(Key::Esc);
    s.run(0.4);
    out.push(s.still());
    s.tap(Key::Esc);
    s.app.show(Page::Bin { name: "Film".into(), what: crate::app::pages::Rubbish::Mod });
    s.run(0.4);
    out.push(s.still());
    s.tap(Key::Esc);
    s.app.show(Page::Mods);
    s.run(0.3);
    s.app.show_list("name");
    s.run(0.4);
    out.push(s.still());
    s.tap(Key::Esc);
    s.tap(Key::Esc);
    s.app.leave();
    s.run(5.0);
    out.push(s.still());
    grid(path, 2, &out, 1);
}

/// The page with all mods and the Workshop, in a usual window and in the smallest one.
fn ui_mods(path: &str) {
    for (w, h, name) in [(1280, 720, "big"), (960, 540, "small")] {
        let mut s = Stage::modded(w, h);
        s.app.set.learnt = 99;
        s.run(0.8);
        s.point(w as i32 / 4, h as i32 / 4 - 30);
        let mut out = vec![s.still().half()];
        s.app.show(Page::Mods);
        s.run(0.4);
        out.push(s.still().half());
        s.app.begin_mod("Banana Pack");
        s.run(0.8);
        out.push(s.still().half());
        for tab in [Tab::Details, Tab::Rules, Tab::Text] {
            s.app.show_shop(Some(0), tab);
            s.run(0.4);
            out.push(s.still().half());
        }
        s.app.show_shop(None, Tab::Details);
        s.run(0.4);
        out.push(s.still().half());
        grid(&path.replace(".png", &format!("_{name}.png")), 2, &out, 1);
    }
}

/// Things that can be filled, and what their menus look like.
fn ui_fillings(path: &str) {
    let mut s = Stage::new();
    s.app.set.learnt = 99;
    s.go(1);
    let mut out = Vec::new();
    for (key, x) in [("jar", -150.0), ("tap", -60.0), ("keys", 20.0), ("chime", 90.0)] {
        let id = s.put(key, x, 0.0);
        s.run(0.5);
        let p = s.app.play.g.phys.bodies[id as usize].pos;
        s.over(p);
        s.click(Button::Right);
        s.run(0.4);
        out.push(s.still());
        s.tap(Key::Esc);
    }
    grid(path, 2, &out, 1);
}

fn ui_pouring(path: &str) {
    let mut s = Stage::new();
    s.app.set.learnt = 99;
    s.go(1);
    let mut out = Vec::new();
    s.app.play.choose(Some(crate::app::play::Pick::Item(find("liq_slime").expect("no slime"))));
    s.app.stall.shelf = 7;
    s.point(250, 150);
    s.app.button(Button::Left, true);
    for x in [250, 252, 256] {
        s.point(x, 150);
        s.run(0.5);
        out.push(s.still());
    }
    s.app.button(Button::Left, false);
    s.tap(Key::Z);
    s.run(0.2);
    s.point(300, 306);
    s.run(0.3);
    out.push(s.still());
    grid(path, 2, &out, 1);
}

fn ui_menus(path: &str) {
    let mut s = Stage::new();
    s.go(0);
    let mut out = Vec::new();
    s.app.set.learnt = 99;
    let id = s.put("melon", -120.0, 0.0);
    let saw = s.put("saw", 0.0, 0.0);
    s.put("crate", -20.0, 60.0);
    s.run(0.8);
    let p = s.app.play.g.phys.bodies[id as usize].pos;
    s.over(p);
    s.click(Button::Right);
    s.run(0.4);
    out.push(s.still());
    s.tap(Key::Esc);
    let p = s.app.play.g.phys.bodies[saw as usize].pos;
    s.over(p);
    s.click(Button::Right);
    s.run(0.4);
    out.push(s.still());
    s.tap(Key::Esc);
    s.tap(Key::Esc);
    s.run(0.2);
    out.push(s.still());
    for page in [Page::Maps, Page::Settings, Page::Help] {
        s.app.show(page);
        s.run(1.2);
        out.push(s.still());
    }
    grid(path, 2, &out, 1);
}

/// Put things side by side, starting at `x`. Returns them.
fn row(f: &mut Film, keys: &[&str], mut x: f32, gap: f32) -> Vec<Id> {
    let mut out = Vec::new();
    for k in keys {
        let (left, w) = match *k {
            "bridge" => (84.0, 192.0),
            "chain" => (33.0, 80.0),
            "hatch" => (0.0, 138.0),
            "flail" => (0.0, 66.0),
            "funnel" => (0.0, 90.0),
            _ => (0.0, picture(find(k).unwrap()).w as f32),
        };
        out.push(f.put(k, x + left + picture(find(k).unwrap()).w as f32 * 0.5, 0.0, false));
        x += w + gap;
    }
    out
}

/// The guns of version 0.3, in good hands.
fn arsenal(path: &str) {
    let all = ["pocket", "handcannon", "autopistol", "chopper", "burst", "musket", "sawnoff", "combine", "bigcrow", "railgun", "slingshot", "popper", "pinelauncher", "flaregun", "harpoon", "soaker", "aircannon", "drill"];
    let mut out = Vec::new();
    for (r, keys) in all.chunks(6).enumerate() {
        let mut f = Film::new(1);
        let mut who = Vec::new();
        for (i, k) in keys.iter().enumerate() {
            let id = f.put(items()[(i + r) % 6].key, -385.0 + i as f32 * 140.0, 1.0, false);
            f.run(0.05);
            f.arm(id, k);
            who.push(id);
        }
        f.run(1.4);
        out.push(f.shoot(880, 200));
        for &w in &who {
            f.g.activate(w, true);
        }
        f.run(if r == 1 { 0.76 } else { 0.1 });
        out.push(f.shoot(880, 200));
    }
    grid(path, 1, &out, 2);
}

/// Blades and tools, lying about and in use.
fn armoury(path: &str) {
    let mut out = Vec::new();
    let mut f = Film::new(1);
    row(&mut f, &["cleaver", "sabre", "spear", "battleaxe", "pickaxe", "crowbar", "wrench", "rollingpin", "spikebat", "flail", "star", "boomerang", "drill", "zapstick", "brand"], -420.0, 10.0);
    f.run(1.0);
    f.at.y += 50.0;
    out.push(f.shoot(880, 160));
    let mut f = Film::new(1);
    f.at.y += 30.0;
    let mut who = Vec::new();
    for (i, k) in ["cleaver", "sabre", "spear", "battleaxe", "pickaxe", "spikebat", "flail", "zapstick", "brand", "umbrella"].iter().enumerate() {
        let id = f.put(items()[i % 6].key, -385.0 + i as f32 * 84.0, 1.0, false);
        f.run(0.05);
        f.arm(id, k);
        who.push(id);
    }
    f.run(0.8);
    for &w in &who {
        f.g.activate(w, true);
    }
    f.run(1.6);
    out.push(f.shoot(880, 200));
    grid(path, 1, &out, 2);
}

fn bombs(path: &str) {
    let mut out = Vec::new();
    let mut f = Film::new(1);
    let all = row(&mut f, &["nitrobottle", "firebottle", "pomegranate", "sticky", "gasbottle", "smokepot", "blackout", "lavabomb", "gluebomb", "jar"], -330.0, 48.0);
    f.run(0.8);
    out.push(f.shoot(880, 240));
    f.g.activate(all[1], true);
    f.g.activate(all[4], true);
    f.g.activate(all[5], true);
    f.run(0.5);
    out.push(f.shoot(880, 240));
    for k in [2, 6, 7, 8] {
        f.g.activate(all[k], true);
    }
    f.run(1.84);
    out.push(f.shoot(880, 240));
    f.run(0.7);
    out.push(f.shoot(880, 240));
    f.run(1.0);
    out.push(f.shoot(880, 240));
    grid(path, 1, &out, 2);
}

/// Machines, first cold, then running.
fn workshop(path: &str) {
    let mut out = Vec::new();
    for keys in [
        &["tap", "pump", "drain", "sprinkler", "mixer", "servo", "winch", "heatlamp", "vacuum"][..],
        &["rotor", "hoverpad", "levitator", "teleporter", "shredder", "turret", "cannon"][..],
        &["gate_or", "gate_xor", "delay", "pulse", "radio", "keys", "heateye", "float", "dynamo", "chime", "streetlamp", "piano"][..],
    ] {
        let mut f = Film::new(1);
        let all = row(&mut f, keys, -400.0, 40.0);
        f.run(0.6);
        for &id in &all {
            if !matches!(f.g.objs[id as usize].act(), Act::Drain | Act::Teleport | Act::Lamp) {
                f.g.activate(id, true);
            }
        }
        f.run(1.1);
        out.push(f.shoot(880, 210));
    }
    grid(path, 1, &out, 2);
}

fn yard(path: &str) {
    let mut out = Vec::new();
    for keys in [
        &["wedge", "stairs", "hatch", "window", "ladder", "scaffold", "fence", "brickwall"][..],
        &["column", "arch", "roof", "armour", "glassblock", "tank", "vat", "pipe"][..],
        &["funnel", "ring", "bridge", "chain", "tractor", "boat"][..],
    ] {
        let mut f = Film::new(1);
        row(&mut f, keys, -400.0, 14.0);
        f.run(1.0);
        out.push(f.shoot(880, 210));
    }
    grid(path, 1, &out, 2);
}

fn furniture(path: &str) {
    let mut out = Vec::new();
    let mut f = Film::new(1);
    row(&mut f, &["umbrella", "piano", "sofa", "bathtub", "fridge", "safe", "streetlamp", "domino", "cannonball"], -400.0, 24.0);
    f.run(1.0);
    out.push(f.shoot(880, 210));
    let mut f = Film::new(1);
    let w = f.put("wrecker", 0.0, 60.0, false);
    f.run(0.1);
    let top = f.g.phys.cluster(w).into_iter().min_by(|&a, &b| f.pos(a).y.total_cmp(&f.pos(b).y)).unwrap();
    let p = f.pos(top);
    f.g.tie(Tie::Rope, NONE, top, p - v2(0.0, 40.0), p, true);
    f.run(0.6);
    f.g.phys.bodies[w as usize].vel.x = 200.0;
    f.run(0.3);
    out.push(f.shoot(880, 210));
    grid(path, 1, &out, 2);
}

fn lineup(path: &str) {
    let mut f = Film::new(0);
    for i in 0..7 {
        f.put(items()[i].key, -255.0 + i as f32 * 85.0, 1.0, i > 3);
    }
    f.run(1.5);
    f.at.y -= 30.0;
    grid(path, 1, &[f.shoot(640, 300)], 2);
}

fn walk(path: &str) {
    let mut out = Vec::new();
    for key in ["pumpkin", "cuke"] {
        let mut f = Film::new(1);
        let id = f.put(key, 0.0, 1.0, false);
        f.run(0.4);
        f.g.folks[0].order = Order::Walk(1);
        f.run(1.2);
        for _ in 0..8 {
            f.run(0.1);
            f.at = v2(f.pos(id).x, f.floor - 45.0);
            out.push(f.shoot(130, 120));
        }
    }
    grid(path, 8, &out, 1);
}

fn getup(path: &str) {
    let mut out = Vec::new();
    for (key, push) in [("pumpkin", 330.0), ("melon", -330.0), ("cuke", 420.0), ("luffa", -300.0)] {
        let mut f = Film::new(1);
        let id = f.put(key, 0.0, 1.0, false);
        f.run(0.4);
        for p in f.g.folks[0].part {
            let (m, at) = (f.g.phys.bodies[p as usize].mass, f.pos(p));
            f.g.phys.impulse(p, v2(push * (f.floor - at.y) / 70.0 * m, 0.0), at);
        }
        for k in 0..12 {
            f.run(if k < 5 { 0.16 } else { 0.4 });
            f.at = v2(f.pos(id).x, f.floor - 45.0);
            out.push(f.shoot(160, 120));
        }
    }
    grid(path, 6, &out, 1);
}

fn guns(path: &str) {
    let mut f = Film::new(1);
    let all = ["pistol", "smg", "shotgun", "rifle", "harvester", "thresher", "nailer", "crossbow", "burner", "cob", "eel", "frostbiter", "bat", "knife", "scythe", "torch"];
    let mut out = Vec::new();
    for row in 0..2 {
        f.g.clear();
        let mut who = Vec::new();
        for i in 0..8 {
            let id = f.put(items()[(i + row) % 6].key, -385.0 + i as f32 * 105.0, 1.0, false);
            f.run(0.05);
            f.arm(id, all[row * 8 + i]);
            who.push(id);
        }
        f.run(1.6);
        for &w in &who {
            f.g.activate(w, true);
        }
        f.run(0.05);
        out.push(f.shoot(880, 200));
    }
    grid(path, 1, &out, 2);
}

fn boom(path: &str) {
    let mut f = Film::new(0);
    let d = f.put("dynamite", 0.0, 0.0, false);
    for (i, x) in [-130.0, -60.0, 70.0, 150.0].into_iter().enumerate() {
        f.put(items()[i].key, x, 1.0, x > 0.0);
    }
    for i in 0..6 {
        f.put("crate", 230.0 + (i % 2) as f32 * 36.0, (i / 2) as f32 * 34.0, false);
    }
    f.put("keg", -210.0, 0.0, false);
    f.run(0.6);
    f.g.activate(d, true);
    f.run(3.95);
    f.at.y -= 40.0;
    let mut out = Vec::new();
    for dt in [0.07, 0.08, 0.2, 0.4, 1.0, 3.0] {
        f.run(dt);
        out.push(f.shoot(620, 300));
    }
    grid(path, 2, &out, 1);
}

fn machines(path: &str) {
    let mut f = Film::new(1);
    let keys = ["motor", "piston", "conveyor", "blower", "thruster", "saw", "magnet", "springpad", "hotplate", "coldplate", "press", "blender", "gyro", "balloon"];
    let mut out = Vec::new();
    for row in keys.chunks(7) {
        f.g.clear();
        let mut x = -370.0;
        for k in row {
            let w = picture(find(k).unwrap()).w as f32;
            let id = f.put(k, x + w * 0.5, 0.0, false);
            if *k == "thruster" || *k == "balloon" {
                f.g.freeze(id, true);
            }
            f.run(0.05);
            f.g.activate(id, true);
            x += w + 34.0;
        }
        f.run(1.0);
        out.push(f.shoot(840, 200));
    }
    f.g.clear();
    let t = f.put("truck", -260.0, 2.0, false);
    f.put("cart", -60.0, 2.0, false);
    f.put("deck", 40.0, 2.0, false);
    f.put("table", 130.0, 0.0, false);
    f.put("chair", 210.0, 0.0, true);
    f.put("horn", 280.0, 0.0, false);
    f.put("bell", 340.0, 0.0, false);
    f.run(0.6);
    f.g.activate(t, true);
    f.run(0.3);
    out.push(f.shoot(840, 200));
    grid(path, 1, &out, 2);
}

fn signals(path: &str) {
    let mut f = Film::new(2);
    let mut last = Vec::new();
    for (i, k) in ["battery", "lever", "gate_and", "gate_not", "latch", "bulb", "siren", "lantern", "coil"].into_iter().enumerate() {
        last.push(f.put(k, -250.0 + i as f32 * 62.0, 0.0, false));
    }
    f.run(0.4);
    let mut wire = |a: usize, b: usize| {
        let (p, q) = (f.pos(last[a]), f.pos(last[b]));
        f.g.tie(Tie::Wire, last[a], last[b], p, q, true);
    };
    wire(0, 2);
    wire(1, 2);
    wire(2, 5);
    wire(2, 6);
    wire(1, 3);
    wire(3, 4);
    wire(2, 8);
    let who = f.put("melon", 285.0, 1.0, true);
    let _ = who;
    f.run(0.5);
    let a = f.shoot(640, 260);
    f.g.activate(last[1], true);
    f.run(0.45);
    let b = f.shoot(640, 260);
    grid(path, 1, &[a, b], 2);
}

fn pond(path: &str) {
    let mut f = Film::new(4);
    f.at = v2(2350.0, f.floor + 20.0);
    f.put("duck", 170.0, 0.0, false);
    f.put("crate", 260.0, 20.0, false);
    f.put("log", 400.0, 20.0, false);
    f.put("anvil", 330.0, 20.0, false);
    f.put("pumpkin", 0.0, 14.0, false);
    f.put("cuke", 230.0, 60.0, true);
    f.run(1.6);
    let a = f.shoot(960, 420);
    f.run(4.0);
    let b = f.shoot(960, 420);
    grid(path, 1, &[a, b], 1);
}

fn fire(path: &str) {
    let mut f = Film::new(0);
    let h = f.put("hay", -60.0, 0.0, false);
    f.put("crate", 0.0, 0.0, false);
    f.put("crate", 0.0, 34.0, false);
    let p = f.put("pumpkin", 60.0, 1.0, false);
    f.put("plank", -140.0, 0.0, false);
    let l = f.put("luffa", 150.0, 1.0, true);
    f.run(0.4);
    f.g.ignite(h);
    f.g.ignite(l);
    let _ = p;
    f.at.y -= 20.0;
    let mut out = Vec::new();
    for dt in [0.8, 2.0, 4.0, 6.0] {
        f.run(dt);
        out.push(f.shoot(620, 260));
    }
    grid(path, 2, &out, 1);
}

fn ropes(path: &str) {
    let mut f = Film::new(1);
    let hook = |f: &Film, x: f32| v2(f.at.x + x, f.floor - 230.0);
    for (i, t) in [Tie::Rope, Tie::Rod, Tie::Spring].into_iter().enumerate() {
        let x = -240.0 + i as f32 * 90.0;
        let c = f.put("crate", x + 20.0, 90.0, false);
        let (p, q) = (hook(&f, x), f.pos(c));
        f.g.tie(t, NONE, c, p, q, true);
    }
    let a = f.put("crate", 60.0, 0.0, false);
    let b = f.put("plank", 85.0, 34.0, false);
    f.run(0.3);
    let p = v2(f.at.x + 60.0, f.floor - 36.0);
    f.g.tie(Tie::Weld, a, b, p, p, true);
    let c = f.put("post", 170.0, 0.0, false);
    let d = f.put("wheel_wood", 170.0, 60.0, false);
    let q = f.pos(d);
    f.g.tie(Tie::Hinge, c, d, q, q, true);
    let who = f.put("cuke", 240.0, 60.0, false);
    let q = f.pos(who);
    f.g.tie(Tie::Rope, NONE, who, q - v2(0.0, 120.0), q, true);
    let fz = f.put("ball", 300.0, 120.0, false);
    f.g.freeze(fz, true);
    f.run(1.0);
    f.at.y -= 20.0;
    grid(path, 1, &[f.shoot(700, 320)], 2);
}

fn harm(path: &str) {
    use crate::art::folk::part::*;
    let mut f = Film::new(1);
    let who: Vec<Id> = (0..6).map(|i| f.put(items()[i].key, -300.0 + i as f32 * 115.0, 1.0, false)).collect();
    f.run(0.5);
    let part = |f: &Film, i: usize, p: usize| f.g.folks[i].part[p];
    // Shot, sliced, stabbed, punched, lost an arm, chewed.
    let head = f.pos(part(&f, 0, HEAD));
    let gun = f.g.spawn(find("rifle").unwrap(), head + v2(-60.0, 2.0), false)[0];
    f.g.freeze(gun, true);
    f.run(0.05);
    f.g.activate(gun, true);
    let c = f.pos(part(&f, 1, BELLY));
    f.g.slice(c + v2(-40.0, -6.0), c + v2(40.0, 8.0));
    let c = f.pos(part(&f, 2, CHEST));
    let k = f.g.spawn(find("knife").unwrap(), c + v2(-40.0, 0.0), false)[0];
    f.g.phys.bodies[k as usize].vel = v2(700.0, 0.0);
    let a = part(&f, 3, ARM_R);
    let p = f.pos(a);
    f.g.slice(p + v2(-12.0, -6.0), p + v2(12.0, -4.0));
    let h = part(&f, 4, HEAD);
    for i in 0..4 {
        f.g.carve(h, v2(6.0 + i as f32 * 4.0, 12.0), 4.0, v2(0.0, -60.0));
    }
    let h = part(&f, 5, CHEST);
    f.g.carve(h, v2(5.0, 6.0), 3.5, v2(60.0, 0.0));
    let _ = who;
    let mut out = Vec::new();
    for dt in [0.12, 0.6, 3.0] {
        f.run(dt);
        out.push(f.shoot(800, 170));
    }
    grid(path, 1, &out, 2);
}

/// Fill a stretch of floor with liquid, between two posts that don't budge.
fn basin(f: &mut Film, k: usize, x0: f32, x1: f32, high: f32) {
    for x in [x0, x1] {
        let p = f.put("post", x, 0.0, false);
        f.g.phys.set_pinned(p, true);
    }
    let n = ((x1 - x0 - 12.0) * high / 19.4) as usize;
    let mut left = n;
    let mut y = f.floor - 8.0;
    while left > 0 && y > f.floor - 400.0 {
        for i in 0..((x1 - x0 - 16.0) / 4.5) as i32 {
            if left > 0 {
                left -= f.g.pour(k as u16, v2(f.at.x + x0 + 9.0 + i as f32 * 4.5, y), V2::ZERO, 0.6, 1, 0);
            }
        }
        y -= 4.5;
    }
}

/// All liquids side by side, each with something in it.
fn liquids(path: &str) {
    let mut out = Vec::new();
    for row in 0..2 {
        let mut f = Film::new(1);
        for i in 0..7 {
            let x = -385.0 + i as f32 * 110.0;
            basin(&mut f, row * 7 + i, x, x + 104.0, 46.0);
        }
        f.run(1.2);
        for i in 0..7 {
            let x = -385.0 + i as f32 * 110.0 + 52.0;
            f.put(["duck", "smallcrate", "ball", "brick", "log", "pumpkin", "bowling"][(i + row) % 7], x, 90.0, false);
        }
        f.at.y = f.floor - 70.0;
        for t in [0.35, 3.0] {
            f.run(t);
            out.push(f.shoot(800, 190));
        }
    }
    grid(path, 1, &out, 2);
}

/// Everything that grows, on its way up.
fn garden(path: &str) {
    let mut f = Film::new(0);
    f.at.y = f.floor - 170.0;
    let seeds = ["seed_pumpkin", "seed_melon", "seed_sunflower", "seed_bean", "seed_oak", "seed_cactus", "seed_snapper", "seed_boom", "seed_glow"];
    let x = [-560.0, -480.0, -400.0, -300.0, -120.0, 60.0, 180.0, 330.0, 440.0];
    for (s, x) in seeds.iter().zip(x) {
        f.put(s, x, 1.0, false);
    }
    let mut out = Vec::new();
    f.run(1.0);
    for t in [1.0, 9.0, 12.0, 16.0, 12.0] {
        f.run(t);
        out.push(f.shoot(1240, 420));
    }
    println!("{} plants, {} objects", f.g.plants.len(), f.g.ids().count());
    grid(path, 1, &out, 1);
}

/// What plants are good for.
fn harvest(path: &str) {
    let mut f = Film::new(0);
    f.at.y = f.floor - 130.0;
    f.put("seed_snapper", -330.0, 1.0, false);
    f.put("seed_cactus", -130.0, 1.0, false);
    f.put("seed_oak", 160.0, 1.0, false);
    f.put("seed_boom", 400.0, 1.0, false);
    f.run(47.0);
    let who = f.put("cuke", -262.0, 1.0, true);
    f.put("butternut", -400.0, 1.0, false);
    f.put("pumpkin", -135.0, 90.0, false);
    f.put("balloon", -120.0, 110.0, false);
    let mut out = Vec::new();
    for t in [0.5, 0.6, 0.6] {
        f.run(t);
        out.push(f.shoot(1000, 300));
    }
    // Fell the tree.
    let trunk = f.g.ids().filter(|&i| f.g.objs[i as usize].key() == "plant_oak").max_by_key(|&i| f.g.objs[i as usize].spr.h).unwrap();
    let foot = f.pos(trunk) + v2(0.0, 30.0);
    let (a, b) = (f.g.to_px(trunk, foot - v2(40.0, 4.0)), f.g.to_px(trunk, foot + v2(40.0, 4.0)));
    f.g.cut_line(trunk, a, b, 1.5);
    let p = f.pos(trunk);
    f.g.phys.impulse(trunk, v2(9000.0, 0.0), p - v2(0.0, 40.0));
    for t in [1.0, 1.2, 1.6] {
        f.run(t);
        out.push(f.shoot(1000, 300));
    }
    let _ = who;
    grid(path, 1, &out, 1);
}

/// Things without collision and without weight, next to ordinary ones.
fn switches(path: &str) {
    let mut out = Vec::new();
    let mut s = Stage::new();
    s.go(1);
    s.app.play.at.y -= 10.0;
    let c = s.put("crate", -140.0, 0.0);
    let who = s.put("pumpkin", -140.0, 1.0);
    s.app.play.g.set_ghost(who, true);
    let _ = c;
    for (k, x, up) in [("anvil", -40.0, 90.0), ("melon", 40.0, 60.0), ("log", 130.0, 120.0), ("truck", 210.0, 0.0)] {
        let id = s.put(k, x, up);
        if k != "truck" {
            s.app.play.g.set_weightless(id, true);
        }
    }
    s.run(2.0);
    let id = s.app.play.g.ids().find(|&i| s.app.play.g.objs[i as usize].key() == "anvil").expect("no anvil");
    let p = s.app.play.g.phys.bodies[id as usize].pos;
    s.over(p);
    s.tap(Key::N);
    s.run(0.4);
    out.push(s.still());
    s.click(Button::Right);
    s.run(0.5);
    out.push(s.still());
    grid(path, 1, &out, 1);
}

/// Liquids doing what they are known for.
fn brews(path: &str) {
    let mut out = Vec::new();
    let mut f = Film::new(1);
    f.at.y = f.floor - 80.0;
    // Cement around a pair of feet, lava into water, burning oil on water, glue, and nitroglycerine.
    let who = f.put("pumpkin", -330.0, 1.0, false);
    basin(&mut f, 7, -380.0, -280.0, 30.0);
    basin(&mut f, 0, -230.0, -130.0, 40.0);
    basin(&mut f, 0, -80.0, 20.0, 30.0);
    basin(&mut f, 8, 230.0, 330.0, 10.0);
    f.put("brick", 280.0, 200.0, false);
    f.run(0.4);
    for _ in 0..60 {
        let p = f.floor - 90.0;
        f.g.pour(6, v2(f.at.x - 180.0, p), V2::ZERO, 6.0, 3, 0);
        f.g.pour(9, v2(f.at.x - 30.0, p), V2::ZERO, 8.0, 3, 0);
        f.g.pour(4, v2(f.at.x + 120.0, p), V2::ZERO, 8.0, 3, 0);
        f.run(1.0 / 60.0);
    }
    out.push(f.shoot(800, 210));
    f.put("crate", 120.0, 70.0, false);
    f.put("smallcrate", 122.0, 140.0, false);
    f.run(1.2);
    let p = v2(f.at.x - 30.0, f.floor - 40.0);
    for _ in 0..20 {
        f.g.kindle(p);
        f.run(1.0 / 60.0);
    }
    out.push(f.shoot(800, 210));
    f.run(3.0);
    out.push(f.shoot(800, 210));
    f.run(11.0);
    out.push(f.shoot(800, 210));
    let _ = who;
    println!("{} beads, {} links, {} objects", f.g.fluid.beads.len(), f.g.links.len(), f.g.ids().count());
    grid(path, 1, &out, 2);
}

/// Liquids on the open floor and over an edge, and what comes of it.
fn pours(path: &str) {
    let mut f = Film::new(1);
    for x in [-300.0, -150.0, 0.0, 150.0, 300.0] {
        let c = f.put("crate", x, 0.0, false);
        f.g.phys.set_pinned(c, true);
    }
    let mut out = Vec::new();
    f.at.y = f.floor - 80.0;
    for k in 0..200 {
        for (i, x) in [-300.0, -150.0, 0.0, 150.0, 300.0].into_iter().enumerate() {
            let p = v2(f.at.x + x + 6.0, f.floor - 130.0);
            f.g.pour([3, 11, 6, 7, 1][i], p, v2(0.0, 60.0), 3.0, 2, 0);
        }
        f.run(1.0 / 60.0);
        if k == 40 || k == 199 {
            out.push(f.shoot(760, 200));
        }
    }
    for t in [8.0, 14.0] {
        f.run(t);
        out.push(f.shoot(760, 200));
    }
    grid(path, 1, &out, 2);
}

/// The postcards of all places.
fn all_cards(path: &str) {
    let made: Vec<OnceLock<Still>> = (0..maps::count()).map(|_| OnceLock::new()).collect();
    crate::jobs::par_for(made.len(), &|i| {
        let s = crate::app::play::postcard(i);
        let _ = made[i].set(Still { w: s.w, h: s.h, px: (0..s.h).flat_map(|y| (0..s.w).map(move |x| (x, y))).map(|(x, y)| s.get(x, y) & 0xff_ffff).collect() });
    });
    let all: Vec<Still> = made.into_iter().map(|s| s.into_inner().unwrap()).collect();
    grid(path, 4, &all, 3);
}

fn all_maps(path: &str) {
    let mut out = Vec::new();
    for i in 0..maps::count() {
        let mut f = Film::new(i);
        f.put("pumpkin", 0.0, 1.0, false);
        f.put("crate", 60.0, 0.0, false);
        f.run(0.8);
        f.at.y -= 60.0;
        out.push(f.shoot(640, 360));
    }
    grid(path, 2, &out, 1);
}
