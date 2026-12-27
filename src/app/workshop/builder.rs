//! Building a place while standing in it.
//!
//! This is another way of looking at the same text the Workshop works on, only that one sees the real
//! world behind it: the ground, the lamps, the things that stand around. Ground is painted in squares
//! and ends up in the drawn map, everything else becomes a line with its numbers. After every change
//! the world is put up again, and time stands still until somebody wants to try it.

use super::chooser::Choice;
use super::easel::ground;
use super::sheets::AIR;
use super::*;
use crate::app::pages::{body, cross};
use crate::app::play::Play;
use crate::app::Pointer;
use crate::game::catalog::{self, find, picture};
use crate::game::liquid::{find_liquid, liquids};
use crate::game::{maps, Game};
use crate::gfx::pix::{mix, Mat, Sprite};
use crate::gfx::terrain::{Terrain, CHUNK};
use crate::math::*;
use crate::mods::item::spot;
use crate::mods::place::{air_pic, decor_pic, skin, wall_pic, Swatch, DECOR, USUAL};

/// What the pointer does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Aid {
    #[default]
    Hand,
    Brush,
    Line,
    Box,
    Fill,
    Eraser,
    Thing,
    Decor,
    Lamp,
    Air,
    Wall,
    Start,
}

pub const AIDS: [(Aid, Icon, &str, &str, &str, Key); 12] = [
    (Aid::Hand, Icon::Hand, "Move", "Drag things, decorations and lamps to where they belong. Click one to change it.", "1", Key::N1),
    (Aid::Brush, Icon::Pencil, "Paint ground", "Q and E change how wide it is. A right click takes what is under the pointer.", "2", Key::N2),
    (Aid::Line, Icon::Stroke, "Line of ground", "Drag from one end to the other.", "3", Key::N3),
    (Aid::Box, Icon::Frame, "Box of ground", "Drag from corner to corner. With Shift it stays hollow.", "4", Key::N4),
    (Aid::Fill, Icon::Bucket, "Fill", "Everything of one kind that hangs together.", "5", Key::N5),
    (Aid::Eraser, Icon::Eraser, "Eraser", "Digs holes, and takes away whatever one clicks on.", "6", Key::N6),
    (Aid::Thing, Icon::Stall, "Things and folk", "They stand there whenever somebody comes to this place.", "7", Key::N7),
    (Aid::Decor, Icon::World, "Decorations", "Trees, windows, furniture. Only to look at.", "8", Key::N8),
    (Aid::Lamp, Icon::Star, "Lamps", "Light for dark places. Click one with the hand to change how far it shines.", "9", Key::N9),
    (Aid::Air, Icon::Flame, "Steam and flames", "Small things that go on and on: smoke, sparks, drips, a waterfall.", "0", Key::N0),
    (Aid::Wall, Icon::Clone, "Back walls", "Drag up a wall that stands behind everything, and it is indoors.", "-", Key::Minus),
    (Aid::Start, Icon::WalkR, "Where one starts", "Click where visitors arrive.", "=", Key::Equals),
];

impl Aid {
    fn paints(self) -> bool {
        matches!(self, Aid::Brush | Aid::Line | Aid::Box | Aid::Fill)
    }
    /// Which shelf at the bottom belongs to it.
    fn shelf(self) -> Option<usize> {
        Some(match self {
            Aid::Brush | Aid::Line | Aid::Box | Aid::Fill => 0,
            Aid::Thing => 1,
            Aid::Decor => 2,
            Aid::Lamp => 3,
            Aid::Air => 4,
            Aid::Wall => 5,
            _ => return None,
        })
    }
    /// The word a line of this kind begins with.
    fn word(self) -> &'static str {
        match self {
            Aid::Thing => "thing",
            Aid::Decor => "decor",
            Aid::Lamp => "lamp",
            Aid::Wall => "room",
            _ => "",
        }
    }
}

/// A few things of one kind to choose from, and the chosen one.
#[derive(Default)]
struct Shelf {
    all: Vec<String>,
    at: usize,
}

impl Shelf {
    fn of(all: &[&str]) -> Shelf {
        Shelf { all: all.iter().map(|s| s.to_string()).collect(), at: 0 }
    }
    fn now(&self) -> &str {
        self.all.get(self.at).map_or("", |s| s.as_str())
    }
    fn take(&mut self, v: &str) {
        self.at = self.all.iter().position(|x| x == v).unwrap_or_else(|| {
            self.all.insert(0, v.to_string());
            0
        });
    }
}

/// What is chosen: a line of the text, or a letter of the drawn map.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pick {
    Line(usize),
    Cell(i32, i32),
}

/// Something one can take hold of.
#[derive(Clone)]
struct Mark {
    pick: Pick,
    key: String,
    value: String,
    title: String,
    /// All corners it is made of, or just the spot it is at.
    pts: Vec<V2>,
    lo: V2,
    hi: V2,
    pic: Option<Arc<Sprite>>,
}

impl Mark {
    fn wide(&self) -> bool {
        matches!(self.key.as_str(), "room" | "pool" | "block")
    }
    fn corners(&self) -> bool {
        matches!(self.key.as_str(), "ground" | "shape")
    }
    fn area(&self) -> f32 {
        let d = self.hi - self.lo;
        // Whatever is far behind only gets the pointer if nothing else wants it.
        d.x * d.y * if self.wide() || self.corners() { 40.0 } else { 1.0 }
    }
}

enum Busy {
    Pan,
    Stroke { c: char, last: (i32, i32) },
    Shape { from: V2 },
    Move { from: V2 },
    /// One corner of something.
    Corner(usize),
    /// Finding one's way on the small map.
    Map,
}

/// The place as squares.
#[derive(Clone, Default)]
struct Plan {
    w: i32,
    h: i32,
    n: f32,
    cells: Vec<char>,
    /// There is a drawn map already.
    drawn: bool,
    /// How far the world begins outside of what is written down.
    o: V2,
    /// What the letters stand for.
    letters: Vec<(char, String, Swatch)>,
}

impl Plan {
    fn has(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && x < self.w && y < self.h
    }
    fn at(&self, x: i32, y: i32) -> char {
        if self.has(x, y) { self.cells[(y * self.w + x) as usize] } else { NONE }
    }
    fn put(&mut self, x: i32, y: i32, c: char) {
        if self.has(x, y) {
            self.cells[(y * self.w + x) as usize] = c;
        }
    }
    fn cell(&self, p: V2) -> (i32, i32) {
        ((p.x / self.n).floor() as i32, (p.y / self.n).floor() as i32)
    }
    fn blob(&mut self, x: i32, y: i32, size: i32, c: char) {
        let r = size as f32 * 0.5;
        for j in 0..size {
            for i in 0..size {
                let d = v2(i as f32 + 0.5 - r, j as f32 + 0.5 - r);
                if size < 3 || d.len() <= r + 0.1 {
                    self.put(x + i - (size - 1) / 2, y + j - (size - 1) / 2, c);
                }
            }
        }
    }
    fn stroke(&mut self, a: (i32, i32), b: (i32, i32), size: i32, c: char) {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let n = dx.abs().max(dy.abs()).max(1);
        for i in 0..=n {
            let t = i as f32 / n as f32;
            self.blob(a.0 + (dx as f32 * t).round() as i32, a.1 + (dy as f32 * t).round() as i32, size, c);
        }
    }
    fn frame(&mut self, a: (i32, i32), b: (i32, i32), hollow: bool, c: char) {
        let (x0, x1, y0, y1) = (a.0.min(b.0).max(0), a.0.max(b.0).min(self.w - 1), a.1.min(b.1).max(0), a.1.max(b.1).min(self.h - 1));
        for y in y0..=y1 {
            for x in x0..=x1 {
                if !hollow || x == x0 || x == x1 || y == y0 || y == y1 {
                    self.put(x, y, c);
                }
            }
        }
    }
    fn flood(&mut self, x: i32, y: i32, c: char) {
        let old = self.at(x, y);
        if !self.has(x, y) || old == c {
            return;
        }
        let mut todo = vec![(x, y)];
        while let Some((x, y)) = todo.pop() {
            if self.has(x, y) && self.at(x, y) == old {
                self.put(x, y, c);
                todo.extend([(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]);
            }
        }
    }
    fn rows(&self) -> Vec<String> {
        self.cells.chunks(self.w.max(1) as usize).map(|r| r.iter().collect()).collect()
    }
    fn look(&self, c: char) -> &Swatch {
        self.letters.iter().find(|l| l.0 == c).map_or(&Swatch::Nothing, |l| &l.2)
    }
    /// Ground and liquids fill their squares. Everything else only stands there.
    fn filled(&self, c: char) -> bool {
        matches!(self.look(c), Swatch::Ground(_) | Swatch::Liquid(_))
    }
}

pub struct Site {
    /// Which place it is.
    key: String,
    pub(super) aid: Aid,
    shelves: [Shelf; 6],
    /// How wide the brush is, in squares.
    wide: i32,
    grid: bool,
    /// Things find the ground by themselves.
    stand: bool,
    /// Light everywhere, however dark the place is.
    bright: bool,
    /// The pointer is over something one can take hold of.
    hot: bool,
    /// The world has grown at its left or upper end, so everything in it has moved by this much.
    shift: V2,
    pub(super) panel: bool,
    pick: Option<Pick>,
    busy: Option<Busy>,
    /// What the text says, taken apart, and how often it and the looks had changed by then.
    seen: Option<(usize, u32, u32)>,
    plan: Plan,
    marks: Vec<Mark>,
    /// The world as it stands: which section, and which round.
    built: Option<(usize, u32)>,
    wait: f32,
    /// All of it, very small.
    small: Sprite,
    /// Where the right button went down.
    right: Option<V2>,
}

impl Default for Site {
    fn default() -> Site {
        Site {
            key: String::new(),
            aid: Aid::Hand,
            shelves: [
                Shelf::of(&["soil", "rock", "planks", "brick", "concrete", "plate", "dune", "tiles", "snow", "ice", "cobble", "water", "lava"]),
                Shelf::of(&["crate", "barrel", "pumpkin", "table", "chair", "sofa", "keg", "ladder", "lantern", "cart", "boat", "piano"]),
                Shelf::of(&["tree", "bush", "flowers", "rock", "fence", "bench", "street lamp", "window", "door", "bookcase", "poster", "crystals"]),
                Shelf::of(&["200 yellow", "200 orange flicker", "240 white", "200 light blue", "140 red", "140 green", "160 purple pulse"]),
                Shelf::of(&["steam", "smoke", "sparks", "drips", "bubbles", "flame", "waterfall"]),
                Shelf::of(&["boards", "bricks", "plaster", "paper green", "tiles", "plates", "rough", "wavy"]),
            ],
            wide: 2,
            grid: true,
            stand: true,
            bright: false,
            hot: false,
            shift: V2::ZERO,
            panel: false,
            pick: None,
            busy: None,
            seen: None,
            plan: Plan::default(),
            marks: vec![],
            built: None,
            wait: 0.0,
            small: Sprite::default(),
            right: None,
        }
    }
}

const NONE: char = '.';
/// Pixels a place grows by with one click.
const STEP: f32 = 256.0;

/// Where the numbers of its spot begin. Names come before them, sizes after.
fn numbers(key: &str, words: &[&str]) -> Option<usize> {
    let is = |i: usize| words.get(i).is_some_and(|w| w.parse::<f32>().is_ok());
    let mut all = (0..words.len()).filter(|&i| is(i) && is(i + 1));
    if matches!(key, "thing" | "decor" | "picture") { all.next_back() } else { all.next() }
}

fn show_number(x: f32) -> String {
    format!("{}", x.round() as i32)
}

/// The same line, somewhere else.
fn moved(key: &str, value: &str, d: V2) -> String {
    let shift = |part: &str| {
        let words: Vec<&str> = part.split_whitespace().collect();
        let Some(i) = numbers(key, &words) else { return part.trim().to_string() };
        let mut out: Vec<String> = words.iter().map(|w| w.to_string()).collect();
        for (j, d) in [(i, d.x), (i + 1, d.y)] {
            out[j] = show_number(words[j].parse::<f32>().unwrap_or(0.0) + d);
        }
        out.join(" ")
    };
    if matches!(key, "ground" | "shape") { value.split(',').map(shift).collect::<Vec<_>>().join(", ") } else { shift(value) }
}

/// The same line with one of its corners somewhere else.
fn bent(key: &str, value: &str, which: usize, p: V2) -> String {
    if matches!(key, "ground" | "shape") {
        let mut parts: Vec<String> = value.split(',').map(|s| s.trim().to_string()).collect();
        if let Some(part) = parts.get_mut(which) {
            if let Some(q) = spot(part) {
                *part = moved("pool", part, p - v2(q.0, q.1));
            }
        }
        return parts.join(", ");
    }
    let mut words: Vec<String> = value.split_whitespace().map(|s| s.to_string()).collect();
    if let (Some(q), true) = (spot(value), words.len() >= 4) {
        words[2] = show_number((p.x - q.0).max(16.0));
        words[3] = show_number((p.y - q.1).max(16.0));
    }
    words.join(" ")
}

/// Put a word at the end, or take it out if it is there.
fn toggled(value: &str, word: &str) -> String {
    let mut words: Vec<&str> = value.split_whitespace().collect();
    match words.iter().rposition(|w| *w == word) {
        Some(i) => {
            words.remove(i);
        }
        None => words.push(word),
    }
    words.join(" ")
}

/// Where the colour stands in a line about light, walls or steam, and how many words it takes.
fn colour_at(key: &str, words: &[&str]) -> (usize, usize) {
    let n = words.iter().take_while(|w| number(w).is_some()).count();
    let at = if key == "room" { words.len().min(5) } else { n };
    let len = (1..=4).rev().find(|&k| words.get(at..at + k).is_some_and(|w| colour(&w.join(" ")).is_some())).unwrap_or(0);
    (at, len)
}

/// The same line in another colour.
fn tinted(key: &str, value: &str, v: &str) -> String {
    let words: Vec<&str> = value.split_whitespace().collect();
    let (at, len) = colour_at(key, &words);
    [&words[..at], &[v], &words[at + len..]].concat().join(" ")
}

/// Something else in the same spot.
fn swapped(key: &str, value: &str, v: &str) -> String {
    let words: Vec<&str> = value.split_whitespace().collect();
    match key {
        "room" => [&words[..words.len().min(4)], &[v], words.get(5..).unwrap_or(&[])].concat().join(" "),
        "thing" | "decor" | "picture" => [&[v], &words[numbers(key, &words).unwrap_or(words.len())..]].concat().join(" "),
        _ => {
            let n = words.iter().rposition(|w| number(w.trim_end_matches(',')).is_some()).map_or(0, |i| i + 1);
            [&words[..n], &[v]].concat().join(" ")
        }
    }
}

/// The same line with another number near its beginning. Those before it get written down as well.
fn dialled(value: &str, which: usize, usual: &[f32], to: f32) -> String {
    let mut words: Vec<String> = value.split_whitespace().map(|w| w.to_string()).collect();
    let mut n = words.iter().take_while(|w| number(w).is_some()).count();
    while n <= which {
        words.insert(n, show_number(usual.get(n).copied().unwrap_or(0.0)));
        n += 1;
    }
    words[which] = show_number(to);
    words.join(" ")
}

/// How bright it is in front of a wall, in percent, and which word says so.
fn light_of(value: &str) -> (f32, usize, bool) {
    let words: Vec<&str> = value.split_whitespace().collect();
    let (at, len) = colour_at("room", &words);
    let said = words.get(at + len).and_then(|w| number(w));
    (said.map_or(80.0, |x| if x > 3.0 { x } else { x * 100.0 }), at + len, said.is_some())
}

fn lit_up(value: &str, percent: f32) -> String {
    let mut words: Vec<String> = value.split_whitespace().map(|w| w.to_string()).collect();
    let (_, at, said) = light_of(value);
    let new = format!("{}%", percent.round().max(4.0));
    if said { words[at] = new } else { words.insert(at, new) }
    words.join(" ")
}

/// How large steam and the like is if nobody says so, and how far it goes.
fn usual_air(key: &str) -> [f32; 4] {
    let (size, far) = match key {
        "steam" => (5.0, 74.0),
        "smoke" => (8.0, 170.0),
        "sparks" => (1.0, 90.0),
        "drips" => (2.0, 200.0),
        "bubbles" => (5.0, 200.0),
        "waterfall" => (16.0, 200.0),
        _ => (8.0, 0.0),
    };
    [0.0, 0.0, size, far]
}

/// What a letter says, written as a line of its own.
fn as_line(value: &str, foot: V2, n: f32) -> Option<(String, String)> {
    let (word, rest) = value.trim().split_once(char::is_whitespace)?;
    let at = |p: V2| format!("{} {}", show_number(p.x), show_number(p.y));
    Some(match word {
        "lamp" | "light" => ("lamp".into(), format!("{} {}", at(foot - v2(0.0, n * 0.5)), rest.trim())),
        "thing" | "decor" => {
            let mut words: Vec<&str> = rest.split_whitespace().collect();
            let tail = words.iter().rposition(|w| !matches!(*w, "left" | "fixed")).map_or(0, |i| i + 1);
            let tail = words.split_off(tail);
            (word.into(), format!("{} {} {}", words.join(" "), at(foot), tail.join(" ")).trim().to_string())
        }
        _ => return None,
    })
}

/// The size of a PNG file.
fn png_size(d: &[u8]) -> Option<V2> {
    let n = |i: usize| Some(u32::from_be_bytes(d.get(i..i + 4)?.try_into().ok()?) as f32);
    Some(v2(n(16)?, n(20)?))
}

/// Draw something of the world, however far away one is.
fn blow(c: &mut Canvas, s: &Sprite, x: f32, y: f32, z: f32, fade: u32) {
    let (x0, y0) = (x.floor() as i32, y.floor() as i32);
    let (w, h) = ((s.w as f32 * z).ceil() as i32, (s.h as f32 * z).ceil() as i32);
    for j in (-y0).max(0)..h.min(c.h - y0) {
        for i in (-x0).max(0)..w.min(c.w - x0) {
            let p = s.get((i as f32 / z) as i32, (j as f32 / z) as i32);
            if p != 0 {
                c.dot(x0 + i, y0 + j, fade << 24 | p & 0xff_ffff);
            }
        }
    }
}

/// The whole world on a stamp.
fn shrunk(g: &Game, w: i32, h: i32) -> Sprite {
    let mut s = Sprite::new(w, h);
    let b = g.map.bounds;
    let land: &Terrain = &g.land;
    for y in 0..h {
        for x in 0..w {
            let p = v2((x as f32 + 0.5) / w as f32 * b.x, (y as f32 + 0.5) / h as f32 * b.y);
            let (px, py) = (p.x as i32, p.y as i32);
            let i = (py.rem_euclid(CHUNK) * CHUNK + px.rem_euclid(CHUNK)) as usize;
            let ch = land.chunk(px.div_euclid(CHUNK), py.div_euclid(CHUNK));
            let solid = ch.and_then(|c| c.col.as_ref()).map_or(0, |c| c[i]) & 0xff_ffff;
            let back = ch.and_then(|c| c.back.as_ref()).map_or(0, |c| c[i]) & 0xff_ffff;
            let pool = g.map.pools.iter().find(|q| p.x > q.x0 && p.x < q.x1 && p.y > q.top && p.y < q.bottom);
            let c = if solid != 0 {
                solid
            } else if let Some(q) = pool {
                liquids()[q.k as usize].color
            } else if back != 0 {
                mix(back, 0x33264a, 0.35)
            } else {
                0x4a5a8a
            };
            s.put(x, y, c.max(1), Mat::Wood);
        }
    }
    s
}

impl Workshop {
    /// Go and build this place.
    pub fn site(&mut self, m: &Mod, n: usize) {
        self.begin(m);
        self.at = Some(n);
        self.down = 0;
        self.settle();
        let key = self.page.sections.get(n).map_or(String::new(), |s| s.key.clone());
        let old = std::mem::take(&mut self.site);
        // In the same place one goes on with what one had in hand.
        self.site = if old.key == key { Site { pick: None, busy: None, seen: None, built: None, ..old } } else { Site { key, ..Site::default() } };
    }

    /// The place that was built last, by its key.
    pub fn place(&self) -> Option<&str> {
        Some(self.site.key.as_str()).filter(|k| self.page.sections.iter().any(|s| s.kind == Kind::Place && s.key == *k))
    }

    /// Write down a new place. Gives its key.
    pub fn found(&mut self, m: &mut Mod, name: &str, lines: &[String]) -> String {
        self.begin(m);
        let key = self.free_key(Kind::Place, name);
        let mut at = None;
        self.change(m, 0, |m| at = Some(m.doc.add(Kind::Place, &key, lines)));
        self.at = at;
        self.settle();
        key
    }

    /// Take something out of the mod. Gives its name and its text.
    pub fn scrap(&mut self, m: &mut Mod, n: usize) -> Option<(String, String)> {
        self.begin(m);
        let s = self.page.sections.get(n)?;
        let name = s.get("name").map_or_else(|| title_of(&s.key), |n| n.to_string());
        let text = m.doc.lines[s.line..s.end].join("\n") + "\n";
        self.change(m, 0, |m| m.doc.cut(n));
        Some((name, text))
    }

    /// What the pointer looks like while it is over the world.
    pub fn pointer(&self) -> Pointer {
        match (self.site.aid, &self.site.busy) {
            (Aid::Hand, Some(Busy::Pan | Busy::Move { .. } | Busy::Corner(_))) => Pointer::Fist,
            (Aid::Hand, _) if self.site.hot => Pointer::Open,
            (Aid::Hand, _) => Pointer::Arrow,
            (a, _) => AIDS.iter().find(|i| i.0 == a).map_or(Pointer::Arrow, |i| Pointer::With(i.1)),
        }
    }

    /// Choose what the pointer does, for scripts and keys.
    pub fn aid(&mut self, a: Aid) {
        self.site.aid = a;
        self.site.busy = None;
        if a != Aid::Hand {
            self.site.pick = None;
        }
    }

    /// Step back from whatever one is about to do. False if there was nothing.
    pub fn rest(&mut self) -> bool {
        let s = &mut self.site;
        let some = s.busy.is_some() || s.pick.is_some() || s.aid != Aid::Hand;
        s.seen = s.seen.filter(|_| s.busy.is_none());
        (s.busy, s.pick, s.aid) = (None, None, Aid::Hand);
        some
    }

    /// The number of an item, by any of its names.
    fn item_no(&self, id: &str, word: &str) -> Option<u16> {
        let low = word.trim().to_lowercase();
        let key = low.replace(' ', "_");
        let game = key.strip_prefix("game/");
        let own = if game.is_none() { find(&format!("{id}/{key}")) } else { None };
        own.or_else(|| find(game.unwrap_or(&key))).or_else(|| find(word.trim())).or_else(|| catalog::items().iter().position(|i| i.name.to_lowercase() == low).map(|i| i as u16))
    }

    /// What a word of the text looks like: `soil`, `thing crate`, `lamp 200 yellow`.
    fn face(&self, id: &str, value: &str) -> Swatch {
        let v = value.trim();
        let (word, rest) = v.split_once(char::is_whitespace).unwrap_or((v, ""));
        match word {
            "nothing" | "air" | "empty" | "" => return Swatch::Nothing,
            "start" => return Swatch::Start,
            "thing" => {
                let words: Vec<&str> = rest.split_whitespace().filter(|w| !matches!(*w, "left" | "fixed")).collect();
                let left = rest.split_whitespace().any(|w| w == "left");
                return self.item_no(id, &words.join(" ")).map_or(Swatch::Nothing, |i| {
                    let p = picture(i);
                    Swatch::Picture(if left { Arc::new(p.mirrored()) } else { p.clone() })
                });
            }
            "decor" => {
                let low = rest.trim().to_lowercase();
                return DECOR.iter().position(|d| d.0 == low).map_or(Swatch::Nothing, |k| Swatch::Picture(decor_pic(k).clone()));
            }
            "lamp" | "light" => {
                let words: Vec<&str> = rest.split_whitespace().collect();
                let r = words.first().and_then(|w| w.parse().ok()).unwrap_or(200.0);
                let names = words.iter().position(|w| w.parse::<f32>().is_err()).map_or(&[][..], |i| &words[i..]);
                let c = (1..=names.len()).rev().find_map(|n| colour(&names[..n].join(" ")));
                return Swatch::Lamp(r, c.unwrap_or(0xffcf8a));
            }
            _ => {}
        }
        if let Some(k) = skin(v) {
            return Swatch::Ground(k);
        }
        let key = v.to_lowercase().replace(' ', "_");
        let key = key.strip_prefix("game/").unwrap_or(&key);
        let k = find_liquid(&format!("{id}/{key}")).or_else(|| find_liquid(key)).or_else(|| liquids().iter().position(|l| l.name.eq_ignore_ascii_case(v)).map(|k| k as u16));
        k.map_or(Swatch::Nothing, |k| Swatch::Liquid(liquids()[k as usize].color))
    }

    // ---- reading ------------------------------------------------------------------------

    fn survey(&mut self, m: &Mod) {
        let Some(i) = self.at else { return };
        if self.site.busy.is_some() || self.site.seen == Some((i, self.round, self.looks)) {
            return;
        }
        let Some(s) = self.page.sections.get(i) else { return };
        self.site.seen = Some((i, self.round, self.looks));
        let n = s.get("tile size").and_then(number).unwrap_or(32.0).clamp(8.0, 128.0).round();
        let (dw, dh) = (s.rows.iter().map(|r| r.1.chars().count()).max().unwrap_or(0) as i32, s.rows.len() as i32);
        let said = s.get("size").and_then(spot).map(|p| v2(p.0, p.1));
        let size = said.unwrap_or(if dw > 0 { V2::ZERO } else { v2(4096.0, 2048.0) }).max(v2(512.0, 384.0)).min(v2(8064.0, 4096.0));
        let whole = |size: f32, d: i32| if d as f32 * n >= size { d } else { ((size / n).floor() as i32).max(d) };
        let (w, h) = (whole(size.x, dw), whole(size.y, dh));
        let mut cells = vec![NONE; (w * h) as usize];
        for (y, (_, row)) in s.rows.iter().enumerate() {
            for (x, c) in row.chars().enumerate().filter(|c| c.1 != ' ') {
                cells[y * w as usize + x] = c;
            }
        }
        let mut letters: Vec<(char, String, Swatch)> = vec![];
        for set in s.sets.iter().filter(|x| x.key.starts_with("tile ") && x.key != "tile size") {
            let Some(c) = set.which().chars().next() else { continue };
            letters.retain(|l| l.0 != c);
            letters.push((c, set.value.clone(), self.face(&m.id, &set.value)));
        }
        for (c, v) in USUAL {
            if !letters.iter().any(|l| l.0 == c) {
                letters.push((c, v.to_string(), self.face(&m.id, v)));
            }
        }
        let o = v2(if s.get("walls").and_then(yes) == Some(false) { 0.0 } else { 64.0 }, 0.0);
        let plan = Plan { w, h, n, cells, drawn: dw > 0, o, letters };

        let mut marks = vec![];
        for set in &s.sets {
            let words: Vec<&str> = set.value.split_whitespace().collect();
            let mut pts: Vec<V2> = vec![];
            let mut pic = None;
            let mut title = title_of(&set.key);
            let (lo, hi) = match set.key.as_str() {
                "ground" | "shape" => {
                    pts.extend(set.value.split(',').filter_map(spot).map(|p| v2(p.0, p.1)));
                    if pts.len() < 2 {
                        continue;
                    }
                    let lo = pts.iter().fold(pts[0], |a, b| a.min(*b));
                    let hi = pts.iter().fold(pts[0], |a, b| a.max(*b));
                    (lo, if set.key == "ground" { v2(hi.x, h as f32 * n) } else { hi })
                }
                "thing" | "decor" | "picture" | "lamp" | "room" | "pool" | "block" | "start" | "steam" | "smoke" | "sparks" | "drips" | "bubbles" | "flame" | "waterfall" => {
                    let Some(k) = numbers(&set.key, &words) else { continue };
                    let f = |j: usize| words.get(j).and_then(|w| w.parse::<f32>().ok());
                    let p = v2(f(k).unwrap_or(0.0), f(k + 1).unwrap_or(0.0));
                    pts.push(p);
                    let size = match set.key.as_str() {
                        "thing" | "decor" => {
                            let name = words[..k].join(" ");
                            title = title_of(&name.rsplit('/').next().unwrap_or(&name).replace(' ', "_"));
                            let left = if words[k..].contains(&"left") { " left" } else { "" };
                            match self.face(&m.id, &format!("{} {name}{left}", set.key)) {
                                Swatch::Picture(p) => {
                                    let size = v2(p.w as f32, p.h as f32);
                                    pic = Some(p);
                                    size
                                }
                                _ => v2(24.0, 24.0),
                            }
                        }
                        "picture" => m.file(&words[..k].join(" ")).and_then(png_size).unwrap_or(v2(32.0, 32.0)),
                        "start" => v2(44.0, 90.0),
                        _ => V2::ZERO,
                    };
                    match set.key.as_str() {
                        "room" | "pool" | "block" => (p, p + v2(f(k + 2).unwrap_or(16.0), f(k + 3).unwrap_or(16.0))),
                        "start" => (p - v2(22.0, 10.0), p + v2(22.0, 80.0)),
                        _ if size == V2::ZERO => (p - v2(9.0, 9.0), p + v2(9.0, 9.0)),
                        _ => (p - v2(size.x * 0.5, size.y), p + v2(size.x * 0.5, 0.0)),
                    }
                }
                _ => continue,
            };
            marks.push(Mark { pick: Pick::Line(set.line), key: set.key.clone(), value: set.value.clone(), title, pts, lo, hi, pic });
        }
        let has_start = s.get("start").is_some();
        for y in 0..plan.h {
            for x in 0..plan.w {
                let c = plan.at(x, y);
                if c == NONE || plan.filled(c) {
                    continue;
                }
                let Some((_, value, look)) = plan.letters.iter().find(|l| l.0 == c) else { continue };
                let foot = v2((x as f32 + 0.5) * n, (y + 1) as f32 * n);
                if matches!(look, Swatch::Start) {
                    if !has_start {
                        marks.push(Mark { pick: Pick::Cell(x, y), key: "start".into(), value: String::new(), title: "Start".into(), pts: vec![foot - v2(0.0, 80.0)], lo: foot - v2(22.0, 90.0), hi: foot + v2(22.0, 0.0), pic: None });
                    }
                    continue;
                }
                let Some((key, value)) = as_line(value, foot, n) else { continue };
                let (size, pic) = match look {
                    Swatch::Picture(p) => (v2(p.w as f32, p.h as f32), Some(p.clone())),
                    _ => (v2(18.0, 18.0), None),
                };
                let foot = if key == "lamp" { foot - v2(0.0, n * 0.5 - 9.0) } else { foot };
                let words: Vec<&str> = value.split_whitespace().collect();
                let title = if key == "lamp" { "Lamp".into() } else { title_of(&words[..numbers(&key, &words).unwrap_or(1)].join("_")) };
                marks.push(Mark { pick: Pick::Cell(x, y), key, value, title, pts: vec![foot], lo: foot - v2(size.x * 0.5, size.y), hi: foot + v2(size.x * 0.5, 0.0), pic });
            }
        }
        (self.site.plan, self.site.marks) = (plan, marks);
        if self.site.pick.is_some_and(|p| !self.site.marks.iter().any(|m| m.pick == p)) {
            self.site.pick = None;
        }
    }

    /// Put the world up the way the text says.
    fn raise(&mut self, s: &mut Shared, n: usize) {
        let Some(i) = self.at else { return };
        self.site.built = Some((i, self.round));
        let Some(map) = crate::mods::preview(s.mods, n, i) else { return };
        let no = maps::find(map.key).unwrap_or(s.play.map);
        maps::changed();
        let mut g = Game::new(map);
        if self.site.bright {
            g.map.ambient = [1.0; 3];
            g.map.rooms.iter_mut().for_each(|r| r.1 = [1.0; 3]);
        }
        g.furnish();
        let b = g.map.bounds;
        let k = (112.0 / b.x).min(60.0 / b.y);
        self.site.small = shrunk(&g, (b.x * k) as i32, (b.y * k) as i32);
        let mut p = Play::with(g, no);
        p.succeed(s.play);
        p.at += std::mem::replace(&mut self.site.shift, V2::ZERO);
        *s.play = p;
    }

    // ---- writing ------------------------------------------------------------------------

    fn chosen(&self) -> Option<&Mark> {
        let p = self.site.pick?;
        self.site.marks.iter().find(|m| m.pick == p)
    }

    /// The letter for some ground or liquid, and whether it has to be explained first.
    fn letter(&self, v: &str) -> (char, bool) {
        let p = &self.site.plan;
        if let Some(l) = p.letters.iter().find(|l| l.1.trim().eq_ignore_ascii_case(v)) {
            return (l.0, false);
        }
        let free = |c: &char| !p.letters.iter().any(|l| l.0 == *c) && !p.cells.contains(c);
        let first = v.chars().next().filter(|c| c.is_ascii_alphabetic());
        let c = first.into_iter().chain(first.map(|c| c.to_ascii_uppercase())).chain('a'..='z').chain('A'..='Z').chain('0'..='9').chain('\u{c0}'..='\u{ff}').find(free);
        (c.unwrap_or('z'), true)
    }

    /// Write down what was painted.
    fn keep_plan(&mut self, m: &mut Mod) {
        let Some(i) = self.at else { return };
        let rows = self.site.plan.rows();
        let v = self.site.shelves[0].now().to_string();
        // Whoever paints over the spot where visitors arrive doesn't want to lose it.
        let plan = &self.site.plan;
        let start = self.site.marks.iter().filter(|k| k.key == "start").find_map(|k| if let Pick::Cell(x, y) = k.pick { Some((x, y, k.pts[0])) } else { None });
        let lost = start.filter(|&(x, y, _)| !matches!(plan.look(plan.at(x, y)), Swatch::Start)).map(|(x, y, p)| {
            let up = (0..=y).find(|d| (0..3).all(|k| !plan.filled(plan.at(x, y - d - k)))).unwrap_or(0);
            format!("{} {}", show_number(p.x), show_number((p.y - up as f32 * plan.n).max(8.0)))
        });
        // Only what is really used gets a line.
        let used = self.site.plan.letters.iter().find(|l| self.site.plan.cells.contains(&l.0) && l.1 == v && !self.explained(l.0)).map(|l| l.0);
        self.change(m, 0, |m| {
            if let Some(c) = used {
                m.doc.set(Some(i), &format!("tile {c}"), Some(&v));
            }
            m.doc.draw(i, &rows);
            if let Some(p) = &lost {
                m.doc.set(Some(i), "start", Some(p));
            }
        });
    }

    /// Does the text or the game itself say what this letter stands for?
    fn explained(&self, c: char) -> bool {
        let told = self.at.and_then(|i| self.page.sections.get(i)).is_some_and(|s| s.sets.iter().any(|x| x.key.starts_with("tile ") && x.which().chars().eq([c])));
        told || USUAL.iter().any(|u| u.0 == c)
    }

    /// Change one line. Letters of the map become a line first.
    fn rewrite(&mut self, m: &mut Mod, what: u64, f: impl FnOnce(&str) -> String) {
        let (Some(i), Some(mark)) = (self.at, self.chosen().cloned()) else { return };
        let new = f(&mark.value);
        match mark.pick {
            Pick::Line(line) => self.change(m, what, |m| m.doc.put(line, Some(&new))),
            Pick::Cell(x, y) => {
                self.site.plan.put(x, y, NONE);
                let rows = self.site.plan.rows();
                let mut at = 0;
                self.change(m, what, |m| {
                    m.doc.draw(i, &rows);
                    at = m.doc.more(i, &mark.key, &new);
                });
                self.site.pick = Some(Pick::Line(at));
            }
        }
        self.site.seen = None;
    }

    /// Something else instead of what is chosen, or only another colour.
    pub(super) fn swap(&mut self, m: &mut Mod, colour: bool, v: &str) {
        let Some(key) = self.chosen().map(|k| k.key.clone()) else { return };
        self.rewrite(m, 0, |old| if colour { tinted(&key, old, v) } else { swapped(&key, old, v) });
    }

    fn remove(&mut self, m: &mut Mod, pick: Pick) {
        let Some(i) = self.at else { return };
        match pick {
            Pick::Line(line) => self.change(m, 0, |m| m.doc.put(line, None)),
            Pick::Cell(x, y) => {
                self.site.plan.put(x, y, NONE);
                let rows = self.site.plan.rows();
                self.change(m, 0, |m| m.doc.draw(i, &rows));
            }
        }
        (self.site.pick, self.site.seen) = (None, None);
    }

    fn write_more(&mut self, m: &mut Mod, key: &str, v: &str) {
        let Some(i) = self.at else { return };
        let mut at = 0;
        self.change(m, 0, |m| at = m.doc.more(i, key, v));
        self.site.pick = Some(Pick::Line(at));
        self.site.seen = None;
    }

    fn begin_at(&mut self, m: &mut Mod, p: V2) {
        let Some(i) = self.at else { return };
        let mut plan = self.site.plan.clone();
        let marks: Vec<(i32, i32)> = self.site.marks.iter().filter(|k| k.key == "start").filter_map(|k| if let Pick::Cell(x, y) = k.pick { Some((x, y)) } else { None }).collect();
        marks.iter().for_each(|&(x, y)| plan.put(x, y, NONE));
        let rows = plan.rows();
        self.change(m, 0, |m| {
            if !marks.is_empty() {
                m.doc.draw(i, &rows);
            }
            m.doc.set(Some(i), "start", Some(&format!("{} {}", show_number(p.x), show_number(p.y.max(8.0)))));
        });
        self.site.seen = None;
    }

    /// Make the world larger or smaller on one side: left, right, top, bottom.
    fn grow(&mut self, m: &mut Mod, side: usize, more: bool) -> Result<(), &'static str> {
        let Some((i, sec)) = self.at.and_then(|i| Some((i, self.page.sections.get(i)?))) else { return Ok(()) };
        if sec.get("furniture").is_some() && matches!(side, 0 | 2) {
            return Err("The furniture was kept as it stands. Make room on the right or at the bottom");
        }
        let old = &self.site.plan;
        let k = (STEP / old.n).round().max(1.0) as i32 * if more { 1 } else { -1 };
        let mut by = [0; 4];
        by[side] = k;
        let (w, h) = (old.w + by[0] + by[1], old.h + by[2] + by[3]);
        let size = v2(w as f32, h as f32) * old.n;
        if size.x > 8064.0 || size.y > 4096.0 {
            return Err("It can't get any larger");
        }
        if size.x < 1024.0 || size.y < 720.0 {
            return Err("It can't get any smaller");
        }
        // Ground goes on where it was cut off, everything else doesn't.
        let mut cells = Vec::with_capacity((w * h) as usize);
        for y in 0..h {
            for x in 0..w {
                let (a, b) = (x - by[0], y - by[2]);
                let c = old.at(a.clamp(0, old.w - 1), b.clamp(0, old.h - 1));
                cells.push(if old.has(a, b) || old.filled(c) { c } else { NONE });
            }
        }
        let d = v2(by[0] as f32, by[2] as f32) * old.n;
        let new = Plan { w, h, cells, ..old.clone() };
        let lines: Vec<(usize, String)> = if d == V2::ZERO { vec![] } else { self.site.marks.iter().filter_map(|k| if let Pick::Line(l) = k.pick { Some((l, moved(&k.key, &k.value, d))) } else { None }).collect() };
        let horizon = sec.get("horizon").and_then(number).filter(|_| d.y != 0.0).map(|h| show_number(h + d.y));
        let said = sec.get("size").is_some() || !old.drawn;
        self.change(m, 0, |m| {
            for (l, v) in &lines {
                m.doc.put(*l, Some(v));
            }
            if let Some(h) = horizon {
                m.doc.set(Some(i), "horizon", Some(&h));
            }
            if said {
                m.doc.set(Some(i), "size", Some(&format!("{} {}", show_number(size.x), show_number(size.y))));
            }
            if new.drawn {
                m.doc.draw(i, &new.rows());
            }
        });
        self.site.shift += d;
        self.site.seen = None;
        Ok(())
    }

    /// The player picked something from one of the lists.
    pub(super) fn bring(&mut self, shelf: usize, v: &str) {
        if let Some(s) = self.site.shelves.get_mut(shelf) {
            s.take(v);
        }
    }

    pub(super) fn list_shelf(&mut self, ui: &mut Ui, m: &Mod, k: usize) {
        let own = Own { id: &m.id, page: &self.page, look: &self.look };
        let (title, all): (&str, Vec<Choice>) = match k {
            0 => {
                let mut v = vec![chooser::head("Ground")];
                v.extend(chooser::grounds());
                v.extend(chooser::liquids(own, None).into_iter().map(|c| if c.name == "Of the game" { chooser::head("Liquids") } else { c }));
                ("Paint with what?", v)
            }
            1 => ("What shall stand there?", chooser::items(own, None, true)),
            2 => ("Which decoration?", chooser::decors()),
            3 => ("Which light?", chooser::colours().into_iter().map(|c| Choice { value: format!("200 {}", c.value), ..c }).collect()),
            4 => ("What comes out there?", chooser::airs()),
            _ => ("What is the wall made of?", chooser::walls()),
        };
        self.list = Some((Want::Shelf(k), Chooser::new(ui, title, all)));
    }

    // ---- the page -----------------------------------------------------------------------

    pub(super) fn build(&mut self, ui: &mut Ui, s: &mut Shared, n: usize) {
        let mine = |s: &Section, key: &str| s.kind == Kind::Place && s.key == key;
        // Somebody may have looked at other things in the mod meanwhile, or called it something else.
        if !self.at.and_then(|i| self.page.sections.get(i)).is_some_and(|s| mine(s, &self.site.key)) {
            match self.page.sections.iter().position(|s| mine(s, &self.site.key)) {
                Some(i) => self.at = Some(i),
                None if self.kind() == Some(Kind::Place) => self.site.key = self.page.sections[self.at.unwrap_or(0)].key.clone(),
                None => {
                    s.asks.push(Ask::Back);
                    return;
                }
            }
            self.settle();
        }
        self.survey(&s.mods[n]);
        let round = self.at.map(|i| (i, self.round));
        if self.site.built != round && !matches!(self.site.busy, Some(Busy::Stroke { .. })) {
            // Whoever is typing or dragging a slider makes many small changes.
            self.site.wait += ui.dt.max(1e-3);
            if self.site.wait > if self.field.is_some() { 0.3 } else { 0.0 } {
                self.site.wait = 0.0;
                self.raise(s, n);
            }
        }
        let over = self.list.is_some();
        ui.mute = over;
        let k = s.scale;
        // The panels get the pointer first, but they are drawn last.
        let hover = self.plot_out(ui, s, k);
        self.site.hot = hover.is_some() || self.corner(self.under_pointer(s), 4.0 * k / s.play.zoom.max(0.01)).is_some();
        self.head_line(ui, s, n);
        self.tools_left(ui);
        self.shelf_below(ui, s, n);
        if self.site.panel {
            self.about(ui, s, n);
        } else {
            self.chosen_card(ui, s, n);
            self.small_map(ui, s);
        }
        let free = !ui.over && !over;
        self.keys(ui, s, n, over);
        let typing = ui.focus != 0;
        s.play.steer(s.inp, &mut ui.wheel, !typing && !over, free, ui.dt);
        self.act(ui, s, n, free, hover);
    }

    /// Where the pointer is, in the numbers of the text.
    fn under_pointer(&self, s: &Shared) -> V2 {
        s.play.to_world(s.inp.at) - self.site.plan.o
    }

    /// The spot something would stand if it was put here. `me` is the thing itself, if it is there already.
    fn foothold(&self, s: &Shared, p: V2, key: &str, me: Option<Pick>) -> V2 {
        let p = v2(p.x.round(), p.y.round());
        let far = match key {
            "thing" => 400,
            "decor" => 40,
            _ => return p,
        };
        if !self.site.stand || s.inp.down(Key::Shift) {
            return p;
        }
        let (x, y) = ((p.x + self.site.plan.o.x) as i32, p.y as i32);
        let solid = |d: i32| s.play.g.land.solid(x, y + d);
        if solid(0) {
            // Out of the ground, if that isn't far.
            return (1..64).find(|&d| !solid(-d)).map_or(p, |d| v2(p.x, (y - d + 1) as f32));
        }
        let ground = (1..far).find(|&d| solid(d));
        // Things stand on each other, too.
        let under = |m: &&Mark| key == "thing" && m.key == "thing" && Some(m.pick) != me && p.x > m.lo.x && p.x < m.hi.x && m.lo.y > p.y;
        let top = self.site.marks.iter().filter(under).map(|m| (m.lo.y - p.y) as i32).min().filter(|d| *d < far);
        ground.into_iter().chain(top).min().map_or(p, |d| v2(p.x, (y + d) as f32))
    }

    /// How far something moves if one lets go of it now.
    fn way(&self, s: &Shared, m: &Mark, d: V2, slack: f32) -> V2 {
        if d.len() <= slack {
            return V2::ZERO;
        }
        if m.pts.len() != 1 || m.value.split_whitespace().any(|w| w == "fixed") {
            return d;
        }
        self.foothold(s, m.pts[0] + d, &m.key, Some(m.pick)) - m.pts[0]
    }

    /// The mark under the pointer.
    fn under(&self, p: V2, slack: f32) -> Option<&Mark> {
        let hits = self.site.marks.iter().filter(|m| {
            if m.key == "ground" {
                return m.pts.windows(2).any(|w| p.x >= w[0].x && p.x <= w[1].x && (lerp(w[0].y, w[1].y, (p.x - w[0].x) / (w[1].x - w[0].x).max(1.0)) - p.y).abs() < slack * 2.0);
            }
            p.x >= m.lo.x - slack && p.x <= m.hi.x + slack && p.y >= m.lo.y - slack && p.y <= m.hi.y + slack
        });
        hits.min_by(|a, b| a.area().total_cmp(&b.area()))
    }

    /// Which corner of the chosen thing is under the pointer.
    fn corner(&self, p: V2, slack: f32) -> Option<usize> {
        let m = self.chosen()?;
        if m.wide() {
            return ((m.hi - p).len() < slack * 1.5).then_some(0);
        }
        m.corners().then(|| m.pts.iter().position(|q| (*q - p).len() < slack * 1.5)).flatten()
    }

    /// Everything that is drawn on top of the world.
    fn plot_out(&mut self, ui: &mut Ui, s: &Shared, k: f32) -> Option<Pick> {
        let (o, z) = (self.site.plan.o, s.play.zoom / k);
        let to = |p: V2| {
            let q = s.play.to_window(p + o) / k;
            (q.x.round() as i32, q.y.round() as i32)
        };
        let boxed = |a: V2, b: V2| {
            let (a, b) = (to(a), to(b));
            rect(a.0, a.1, (b.0 - a.0).max(1), (b.1 - a.1).max(1))
        };
        let plan = &self.site.plan;
        let (cw, ch) = (ui.c.w, ui.c.h);
        let (lo, hi) = (plan.cell(s.play.to_world(V2::ZERO) - o), plan.cell(s.play.to_world(v2(cw as f32, ch as f32) * k) - o));
        let (x0, x1, y0, y1) = (lo.0.max(0), hi.0.min(plan.w - 1), lo.1.max(0), hi.1.min(plan.h - 1));
        let size = plan.n * z;
        if self.site.grid && self.site.aid.shelf().is_none_or(|k| k == 0) && self.site.aid != Aid::Start && size >= 5.0 {
            for x in x0..=x1 + 1 {
                let q = to(v2(x as f32 * plan.n, 0.0));
                ui.c.rect(rect(q.0, to(V2::ZERO).1.max(0), 1, ch.min(to(v2(0.0, plan.h as f32 * plan.n)).1) - to(V2::ZERO).1.max(0)), alpha(0xffffff, if x % 8 == 0 { 34 } else { 13 }));
            }
            for y in y0..=y1 + 1 {
                let q = to(v2(0.0, y as f32 * plan.n));
                ui.c.rect(rect(q.0.max(0), q.1, cw.min(to(v2(plan.w as f32 * plan.n, 0.0)).0) - q.0.max(0), 1), alpha(0xffffff, if y % 8 == 0 { 34 } else { 13 }));
            }
        }
        // Where the world ends.
        let all = boxed(V2::ZERO, v2(plan.w as f32, plan.h as f32) * plan.n);
        ui.c.frame(rect(all.x - 1, all.y - 1, all.w + 2, all.h + 2), alpha(0xffc070, 120));

        let p = self.under_pointer(s);
        let slack = 4.0 / z;
        // Whatever isn't in the world yet.
        let shape = match (&self.site.busy, self.site.aid) {
            (Some(Busy::Stroke { c, .. }), _) => Some(*c),
            (Some(Busy::Shape { .. }), a) if a.paints() => Some(self.letter(self.site.shelves[0].now()).0),
            _ => None,
        };
        if shape.is_some() {
            let mut new = plan.clone();
            if let Some(Busy::Shape { from }) = self.site.busy {
                self.lay_shape(&mut new, from, p, s.inp.down(Key::Shift));
            }
            let old = self.at.and_then(|i| self.page.sections.get(i)).map(|s| &s.rows);
            let was = |x: i32, y: i32| old.and_then(|r| r.get(y as usize)).and_then(|r| r.1.chars().nth(x as usize)).filter(|c| *c != ' ').unwrap_or(NONE);
            for y in y0..=y1 {
                for x in x0..=x1 {
                    let c = new.at(x, y);
                    if c == NONE && new.at(x, y) == plan.at(x, y) && !matches!(self.site.busy, Some(Busy::Stroke { .. })) {
                        continue;
                    }
                    if c == was(x, y) {
                        continue;
                    }
                    let q = boxed(v2(x as f32, y as f32) * plan.n, v2(x as f32 + 1.0, y as f32 + 1.0) * plan.n);
                    match new.look(c) {
                        Swatch::Ground(k) => ui.c.rect(q, solid(ground(*k, new.at(x, y - 1) == NONE).1)),
                        Swatch::Liquid(k) => ui.c.rect(q, alpha(*k, 200)),
                        _ => ui.c.rect(q, alpha(0x1c1428, 170)),
                    }
                }
            }
        }
        let hover = if self.site.aid == Aid::Hand && !ui.over { self.under(p, slack).map(|m| m.pick) } else { None };
        for m in &self.site.marks {
            let lit = self.site.pick == Some(m.pick);
            let d = match self.site.busy {
                Some(Busy::Move { from }) if lit => self.way(s, m, p - from, slack),
                _ => V2::ZERO,
            };
            let q = boxed(m.lo + d, m.hi + d);
            if q.x > cw || q.y > ch || q.x + q.w < 0 || q.y + q.h < 0 {
                continue;
            }
            let on = hover == Some(m.pick) && self.site.busy.is_none();
            if d != V2::ZERO {
                if let Some(pic) = &m.pic {
                    blow(&mut ui.c, pic, q.x as f32, q.y as f32, z, 190);
                }
            }
            let edge = alpha(if lit { 0xffd75e } else { 0xffffff }, if lit { 255 } else { 170 });
            match m.key.as_str() {
                "start" => {
                    ui.icon(Icon::WalkR, q.x + q.w / 2 - 4, q.y + q.h / 2 - 6, solid(pal::GLOW));
                    ui.c.frame(q, alpha(pal::GLOW, if lit || on { 255 } else { 110 }));
                }
                "lamp" | "steam" | "smoke" | "sparks" | "drips" | "bubbles" | "flame" | "waterfall" => {
                    let c = (q.x + q.w / 2, q.y + q.h / 2);
                    ui.c.soft(rect(c.0 - 8, c.1 - 8, 16, 16), alpha(INK, 150));
                    self.badge(ui, &m.key, &m.value, c);
                    if lit || on {
                        ui.c.frame(rect(c.0 - 9, c.1 - 9, 18, 18), edge);
                    }
                    if lit && m.key == "lamp" {
                        let r = m.value.split_whitespace().nth(2).and_then(|w| w.parse::<f32>().ok()).unwrap_or(200.0) * z;
                        for i in 0..64 {
                            let a = i as f32 / 64.0 * std::f32::consts::TAU;
                            ui.c.dot(c.0 + (a.cos() * r) as i32, c.1 + (a.sin() * r) as i32, edge);
                        }
                    }
                }
                "ground" | "shape" if lit || on || self.site.aid == Aid::Hand => {
                    let mut pts = m.pts.clone();
                    pts.iter_mut().for_each(|q| *q += d);
                    if let (Some(Busy::Corner(i)), true) = (&self.site.busy, lit) {
                        pts[*i] = p;
                    }
                    let c = if lit || on { edge } else { alpha(0xffffff, 70) };
                    let n = pts.len();
                    for i in 0..if m.key == "shape" { n } else { n - 1 } {
                        let (a, b) = (to(pts[i]), to(pts[(i + 1) % n]));
                        ui.c.line(a.0, a.1, b.0, b.1, c);
                    }
                    for q in &pts {
                        let q = to(*q);
                        ui.c.rect(rect(q.0 - 2, q.1 - 2, 5, 5), INK);
                        ui.c.rect(rect(q.0 - 1, q.1 - 1, 3, 3), c);
                    }
                }
                _ if lit || on => {
                    let mut q = q;
                    if m.wide() {
                        if let (Some(Busy::Corner(_)), true) = (&self.site.busy, lit) {
                            q = boxed(m.lo, p.max(m.lo + v2(16.0, 16.0)));
                        }
                        if lit {
                            ui.c.rect(rect(q.x + q.w - 3, q.y + q.h - 3, 6, 6), INK);
                            ui.c.rect(rect(q.x + q.w - 2, q.y + q.h - 2, 4, 4), edge);
                        }
                    }
                    ui.c.frame(rect(q.x - 1, q.y - 1, q.w + 2, q.h + 2), edge);
                }
                _ => {}
            }
        }
        if !ui.over && !ui.mute && self.site.busy.is_none() {
            self.ghost(ui, s, p, z, &to);
        }
        if let (Some(Busy::Shape { from }), Aid::Wall) = (&self.site.busy, self.site.aid) {
            let (a, b) = self.whole(*from, p);
            let q = boxed(a, b);
            ui.c.rect(q, alpha(0xffc070, 60));
            ui.c.frame(q, solid(0xffc070));
        }
        hover
    }

    /// A lamp or some steam, seen from outside of the world.
    fn badge(&self, ui: &mut Ui, key: &str, value: &str, c: (i32, i32)) {
        match air_pic(key) {
            Some(p) => ui.c.sprite(p, c.0 - 7, c.1 - 7),
            None => {
                let words: Vec<&str> = value.split_whitespace().collect();
                let (at, len) = colour_at(key, &words);
                let tint = words.get(at..at + len).and_then(|w| colour(&w.join(" "))).unwrap_or(0xffcf8a);
                ui.icon(Icon::Star, c.0 - 5, c.1 - 5, solid(mix(tint, 0xffffff, 0.3)));
            }
        }
    }

    /// What a click would put down.
    fn ghost(&self, ui: &mut Ui, s: &Shared, p: V2, z: f32, to: &dyn Fn(V2) -> (i32, i32)) {
        let plan = &self.site.plan;
        let aid = self.site.aid;
        let now = aid.shelf().map_or("", |k| self.site.shelves[k].now());
        match aid {
            Aid::Brush | Aid::Eraser => {
                let (x, y) = plan.cell(p);
                let r = (self.site.wide - 1) / 2;
                let (a, b) = (to(v2((x - r) as f32, (y - r) as f32) * plan.n), to(v2((x - r + self.site.wide) as f32, (y - r + self.site.wide) as f32) * plan.n));
                ui.c.frame(rect(a.0, a.1, b.0 - a.0, b.1 - a.1), if aid == Aid::Brush { solid(0xffd75e) } else { solid(0xff8a7a) });
            }
            Aid::Line | Aid::Box | Aid::Fill => {
                let (x, y) = plan.cell(p);
                let (a, b) = (to(v2(x as f32, y as f32) * plan.n), to(v2(x as f32 + 1.0, y as f32 + 1.0) * plan.n));
                ui.c.frame(rect(a.0, a.1, b.0 - a.0, b.1 - a.1), solid(0xffd75e));
            }
            Aid::Thing | Aid::Decor => {
                let foot = self.foothold(s, p, aid.word(), None);
                if let Swatch::Picture(pic) = self.face(&self.id, &format!("{} {now}", aid.word())) {
                    let q = to(foot - v2((pic.w / 2) as f32, pic.h as f32));
                    blow(&mut ui.c, &pic, q.0 as f32, q.1 as f32, z, 170);
                }
            }
            Aid::Lamp | Aid::Air => {
                let q = to(p);
                if aid == Aid::Lamp { self.badge(ui, "lamp", &format!("0 0 {now}"), q) } else { self.badge(ui, now, "", q) }
            }
            Aid::Start => {
                let q = to(p);
                ui.icon(Icon::WalkR, q.0 - 4, q.1 - 12, solid(pal::GLOW));
            }
            _ => {}
        }
    }

    /// Two corners on whole squares, the left upper one first.
    fn whole(&self, a: V2, b: V2) -> (V2, V2) {
        let n = self.site.plan.n;
        let (lo, hi) = (a.min(b), a.max(b));
        (v2((lo.x / n).floor() * n, (lo.y / n).floor() * n), v2((hi.x / n).ceil() * n, (hi.y / n).ceil() * n))
    }

    fn lay_shape(&self, plan: &mut Plan, from: V2, to: V2, shift: bool) {
        let c = self.letter(self.site.shelves[0].now()).0;
        let (a, b) = (plan.cell(from), plan.cell(to));
        if self.site.aid == Aid::Line { plan.stroke(a, b, self.site.wide, c) } else { plan.frame(a, b, shift, c) }
    }

    /// Clicks and drags on the world.
    fn act(&mut self, ui: &mut Ui, s: &mut Shared, n: usize, free: bool, hover: Option<Pick>) {
        let p = self.under_pointer(s);
        let slack = 4.0 * s.scale / s.play.zoom.max(0.01);
        // A right click that didn't move the view takes what is there.
        if s.inp.rhit && free {
            self.site.right = Some(s.inp.at);
        }
        if s.inp.rup {
            if self.site.right.take().is_some_and(|q| (q - s.inp.at).len() < 5.0) {
                self.borrow(ui, p, slack);
            }
        }
        let m = &mut s.mods[n];
        if ui.hit && free {
            ui.hit = false;
            ui.focus = 0;
            let ink = self.site.shelves[0].now().to_string();
            let cell = self.site.plan.cell(p);
            match self.site.aid {
                Aid::Hand => {
                    if let Some(i) = self.corner(p, slack) {
                        self.site.busy = Some(Busy::Corner(i));
                    } else if hover.is_some() {
                        self.site.pick = hover;
                        self.site.busy = Some(Busy::Move { from: p });
                        ui.sounds.push(Sfx::Tap);
                    } else {
                        self.site.pick = None;
                        self.site.busy = Some(Busy::Pan);
                    }
                }
                Aid::Brush | Aid::Eraser => {
                    let rub = self.site.aid == Aid::Eraser;
                    let small = self.under(p, 0.0).filter(|k| !k.wide() && k.key != "ground" && k.key != "start").map(|k| k.pick);
                    if let (true, Some(k), false) = (rub, small, self.site.plan.filled(self.site.plan.at(cell.0, cell.1))) {
                        self.remove(m, k);
                        ui.sounds.push(Sfx::Erase);
                        return;
                    }
                    let c = if rub { NONE } else { self.teach(&ink) };
                    self.site.plan.stroke(cell, cell, self.site.wide, c);
                    self.site.busy = Some(Busy::Stroke { c, last: cell });
                }
                Aid::Line | Aid::Box => {
                    self.teach(&ink);
                    self.site.busy = Some(Busy::Shape { from: p });
                }
                Aid::Wall => self.site.busy = Some(Busy::Shape { from: p }),
                Aid::Fill => {
                    let c = self.teach(&ink);
                    self.site.plan.flood(cell.0, cell.1, c);
                    self.keep_plan(m);
                    ui.sounds.push(Sfx::Splat);
                }
                Aid::Thing | Aid::Decor | Aid::Lamp => {
                    let aid = self.site.aid;
                    let v = self.site.shelves[aid.shelf().unwrap_or(1)].now().to_string();
                    let q = {
                        let s = &*s;
                        self.foothold(s, p, aid.word(), None)
                    };
                    let at = format!("{} {}", show_number(q.x), show_number(q.y));
                    let line = if aid == Aid::Lamp { format!("{at} {v}") } else { format!("{v} {at}") };
                    self.write_more(&mut s.mods[n], aid.word(), &line);
                    ui.sounds.push(Sfx::Spawn);
                }
                Aid::Air => {
                    let v = self.site.shelves[4].now().to_string();
                    self.write_more(m, &v, &format!("{} {}", show_number(p.x), show_number(p.y)));
                    ui.sounds.push(Sfx::Spawn);
                }
                Aid::Start => {
                    self.begin_at(m, p - v2(0.0, 80.0));
                    ui.sounds.push(Sfx::Spawn);
                }
            }
            return;
        }
        if ui.down {
            match self.site.busy {
                Some(Busy::Pan) => s.play.push(s.inp.moved),
                Some(Busy::Stroke { c, last }) => {
                    let cell = self.site.plan.cell(p);
                    if cell != last {
                        self.site.plan.stroke(last, cell, self.site.wide, c);
                        self.site.busy = Some(Busy::Stroke { c, last: cell });
                    }
                }
                _ => {}
            }
            return;
        }
        let d = match (&self.site.busy, self.chosen()) {
            (Some(Busy::Move { from }), Some(k)) => self.way(s, k, p - *from, slack),
            _ => V2::ZERO,
        };
        let m = &mut s.mods[n];
        match self.site.busy.take() {
            Some(Busy::Stroke { .. }) => {
                self.keep_plan(m);
                ui.sounds.push(Sfx::Tap);
            }
            Some(Busy::Shape { from }) => {
                if self.site.aid == Aid::Wall {
                    let (a, b) = self.whole(from, p);
                    if (b - a).x >= self.site.plan.n * 2.0 && (b - a).y >= self.site.plan.n * 2.0 {
                        let v = self.site.shelves[5].now().to_string();
                        self.write_more(m, "room", &format!("{} {} {} {} {v}", show_number(a.x), show_number(a.y), show_number(b.x - a.x), show_number(b.y - a.y)));
                    }
                } else {
                    let mut plan = self.site.plan.clone();
                    self.lay_shape(&mut plan, from, p, s.inp.down(Key::Shift));
                    self.site.plan = plan;
                    self.keep_plan(m);
                }
                ui.sounds.push(Sfx::Tap);
            }
            Some(Busy::Move { .. }) if d != V2::ZERO => {
                match self.chosen().map(|k| (k.key.clone(), k.pick, k.pts[0])) {
                    Some((key, Pick::Cell(..), at)) if key == "start" => self.begin_at(m, at + d),
                    Some((key, ..)) => self.rewrite(m, 0, |v| moved(&key, v, d)),
                    None => {}
                }
                ui.sounds.push(Sfx::Tap);
            }
            Some(Busy::Corner(i)) => {
                if let Some(key) = self.chosen().map(|k| k.key.clone()) {
                    self.rewrite(m, 0, |v| bent(&key, v, i, p));
                }
            }
            _ => {}
        }
    }

    /// Make sure there is a letter for this, and say which.
    fn teach(&mut self, v: &str) -> char {
        let (c, new) = self.letter(v);
        if new {
            let look = self.face(&self.id, v);
            self.site.plan.letters.push((c, v.to_string(), look));
        }
        c
    }

    /// Go on with whatever is under the pointer.
    fn borrow(&mut self, ui: &mut Ui, p: V2, slack: f32) {
        let small = self.under(p, slack).filter(|m| !m.wide() && !m.corners()).cloned();
        if let Some(m) = small {
            let words: Vec<&str> = m.value.split_whitespace().collect();
            let Some(k) = numbers(&m.key, &words) else { return };
            let (aid, v) = match m.key.as_str() {
                "thing" => (Aid::Thing, words[..k].join(" ")),
                "decor" => (Aid::Decor, words[..k].join(" ")),
                "lamp" => (Aid::Lamp, words[k + 2..].join(" ")),
                key if AIR.contains(&key) => (Aid::Air, key.to_string()),
                _ => return,
            };
            self.aid(aid);
            self.bring(aid.shelf().unwrap_or(1), &v);
        } else {
            let (x, y) = self.site.plan.cell(p);
            let c = self.site.plan.at(x, y);
            if !self.site.plan.filled(c) {
                let wall = self.site.marks.iter().filter(|m| m.key == "room" && p.x > m.lo.x && p.x < m.hi.x && p.y > m.lo.y && p.y < m.hi.y).min_by(|a, b| a.area().total_cmp(&b.area()));
                let Some(v) = wall.map(|m| m.value.split_whitespace().skip(4).collect::<Vec<_>>().join(" ")) else { return };
                self.aid(Aid::Wall);
                self.bring(5, &v);
                ui.sounds.push(Sfx::Tap);
                return;
            }
            let Some(v) = self.site.plan.letters.iter().find(|l| l.0 == c).map(|l| l.1.clone()) else { return };
            self.bring(0, &v);
            if !self.site.aid.paints() {
                self.aid(Aid::Brush);
            }
        }
        ui.sounds.push(Sfx::Tap);
    }

    fn keys(&mut self, ui: &mut Ui, s: &mut Shared, n: usize, over: bool) {
        if over || ui.focus != 0 {
            return;
        }
        if s.inp.down(Key::Ctrl) {
            return;
        }
        if let Some(a) = AIDS.iter().find(|a| s.inp.hit(a.5)) {
            self.aid(a.0);
            ui.sounds.push(Sfx::Tap);
        }
        if s.inp.hit(Key::Q) {
            self.site.wide = (self.site.wide - 1).max(1);
        }
        if s.inp.hit(Key::E) {
            self.site.wide = (self.site.wide + 1).min(12);
        }
        if s.inp.hit(Key::G) {
            self.site.grid = !self.site.grid;
        }
        if s.inp.hit(Key::L) {
            self.light_up(ui);
        }
        if s.inp.hit(Key::Tab) {
            self.site.panel = !self.site.panel;
        }
        if s.inp.hit(Key::Enter) {
            s.asks.push(Ask::Back);
        }
        let m = &mut s.mods[n];
        if let Some(mark) = self.chosen().cloned() {
            if (s.inp.hit(Key::Delete) || s.inp.hit(Key::Back)) && mark.key != "start" {
                self.remove(m, mark.pick);
                ui.sounds.push(Sfx::Erase);
            } else if s.inp.hit(Key::F) && mark.key == "thing" {
                self.rewrite(m, 0, |v| toggled(v, "left"));
            } else if s.inp.hit(Key::C) && mark.key != "start" {
                self.write_more(m, &mark.key, &moved(&mark.key, &mark.value, v2(48.0, 0.0)));
                ui.sounds.push(Sfx::Spawn);
            }
        }
    }

    /// Light everywhere, or only where it belongs.
    fn light_up(&mut self, ui: &mut Ui) {
        self.site.bright = !self.site.bright;
        self.site.built = None;
        ui.sounds.push(Sfx::Tap);
    }

    // ---- everything around it -----------------------------------------------------------

    fn head_line(&mut self, ui: &mut Ui, s: &mut Shared, n: usize) {
        let w = ui.c.w;
        ui.area(rect(0, 0, w, 21));
        ui.c.rect(rect(0, 0, w, 21), alpha(0x241a34, 235));
        ui.c.rect(rect(0, 21, w, 1), INK);
        let name = self.at.and_then(|i| self.page.sections.get(i)).map_or(String::new(), |x| x.get("name").map_or_else(|| title_of(&x.key), |n| n.to_string()));
        let mut x = w - 4;
        x -= 62;
        if ui.button(uid("site try"), rect(x, 2, 62, 17), "Try it out", Look::Pumpkin) {
            s.asks.push(Ask::Back);
        }
        if ui.area(rect(x, 2, 62, 17)) {
            ui.say("Try it out", "Time goes on, and you are in it. M leads back here.", "Enter", rect(x, 2, 62, 17));
        }
        x -= 66;
        if ui.button(uid("site about"), rect(x, 2, 62, 17), "Sky and all", if self.site.panel { Look::Pumpkin } else { Look::Plum }) {
            self.site.panel = !self.site.panel;
        }
        if ui.area(rect(x, 2, 62, 17)) {
            ui.say("Sky and all", "Its name, how large it is, sky, light, weather, sound, gravity and more.", "Tab", rect(x, 2, 62, 17));
        }
        let on = [false, false, self.site.grid, self.site.stand, self.site.bright];
        for (i, (icon, tip, words, key)) in [(Icon::Undo, "Undo", "", "Ctrl+Z"), (Icon::Redo, "Do it again", "", "Ctrl+Y"), (Icon::Frame, "Squares", "Show the squares the ground is made of.", "G"), (Icon::Down, "Stand on the ground", "New things look for the ground below them. Hold Shift to put one in mid-air.", ""), (Icon::Lens, "See in the dark", "Light everywhere, but only while you build.", "L")].into_iter().enumerate() {
            let q = rect(x - 106 + i as i32 * 20, 2, 18, 17);
            if ui.tool(nid("site top", i), q, icon, on[i], (tip, words, key)) {
                match i {
                    0 | 1 => {
                        self.travel(ui, &mut s.mods[n], i == 0);
                        (self.site.pick, self.site.busy, self.site.seen) = (None, None, None);
                    }
                    2 => self.site.grid = !self.site.grid,
                    3 => self.site.stand = !self.site.stand,
                    _ => self.light_up(ui),
                }
            }
        }
        let room = x - 112;
        ui.icon(Icon::World, 6, 5, solid(pal::AMBER));
        ui.c.label(21, 7, &cut(&name, room - 26), TEXT);
        let mut left = 26 + font::width(&cut(&name, room - 26)) + 8;
        let first = self.trouble(self.at).next().map(|p| p.text.clone());
        if let Some(text) = first {
            let q = rect(left, 4, 14, 14);
            ui.c.soft(q, solid(0xc8403a));
            ui.c.centered(q.x + 7, q.y + 3, "!", TEXT);
            if ui.area(q) {
                ui.say("Something isn't right", &text, "", q);
            }
            left += 20;
        }
        if room - left > 60 {
            let mine = &s.mods[n];
            ui.c.text(left, 7, &cut(&format!("in {}", mine.name()), room - left), DIM);
        }
    }

    fn tools_left(&mut self, ui: &mut Ui) {
        let r = rect(3, 26, 42, 6 * 20 + 4);
        ui.panel(r);
        ui.area(r);
        for (i, a) in AIDS.iter().enumerate() {
            let k = i as i32;
            let q = rect(r.x + 2 + k % 2 * 20, r.y + 2 + k / 2 * 20, 18, 18);
            if ui.tool(nid("site tool", i), q, a.1, self.site.aid == a.0, (a.2, a.3, a.4)) {
                self.aid(a.0);
            }
        }
        if matches!(self.site.aid, Aid::Brush | Aid::Line | Aid::Eraser) {
            let r = rect(3, r.y + r.h + 4, 42, 30);
            ui.panel(r);
            ui.area(r);
            ui.c.centered(r.x + 21, r.y + 4, &format!("Size {}", self.site.wide), TEXT);
            let v = ui.slider(uid("site wide"), rect(r.x + 5, r.y + 18, 32, 8), (self.site.wide - 1) as f32 / 11.0);
            self.site.wide = 1 + (v * 11.0).round() as i32;
        }
    }

    fn shelf_below(&mut self, ui: &mut Ui, s: &mut Shared, n: usize) {
        let y = ui.c.h - 26;
        let Some(k) = self.site.aid.shelf() else {
            let words = match self.site.aid {
                Aid::Eraser => "Drag over ground to dig. Click on anything else to take it away.",
                Aid::Start => "Click where one arrives.",
                _ => "Drag what you like to move. Right button moves the view, the wheel zooms. H shows all keys.",
            };
            let w = font::width(words) + 14;
            ui.c.soft(rect((ui.c.w - w) / 2, y + 7, w, 14), alpha(0x120d18, 170));
            ui.c.text((ui.c.w - w) / 2 + 7, y + 10, words, TEXT);
            return;
        };
        let id = s.mods[n].id.clone();
        let count = (self.site.shelves[k].all.len() as i32).min((ui.c.w - 110) / 21);
        let wide = count * 21 + 48;
        let r = rect((ui.c.w - wide) / 2, y, wide, 24);
        ui.panel(r);
        ui.area(r);
        let mut go = None;
        for i in 0..count as usize {
            let v = self.site.shelves[k].all[i].clone();
            let q = rect(r.x + 3 + i as i32 * 21, r.y + 2, 20, 20);
            let b = nid("site shelf", i);
            if ui.press(b, q) {
                go = Some(i);
            }
            let (lit, on) = (self.site.shelves[k].at == i, ui.hover(b, q));
            ui.c.soft(q, INK);
            ui.c.soft(q.inset(1), solid(if lit { 0xef7e2c } else if on { 0x614682 } else { 0x3a2a50 }));
            let word = ["", "thing ", "decor ", "lamp ", "", ""][k];
            let inside = q.inset(2);
            match (k, self.face(&id, &format!("{word}{v}"))) {
                (4, _) => {
                    if let Some(p) = air_pic(&v) {
                        ui.c.sprite(p, inside.x + 1, inside.y + 1);
                    }
                }
                (5, _) => {
                    if let Some(p) = wall_pic(&v) {
                        ui.c.sprite(&p, inside.x, inside.y);
                    }
                }
                (_, Swatch::Ground(g)) => ui.c.sprite_in(&ground(g, true).0, inside, 255),
                (_, Swatch::Liquid(c)) => ui.c.rect(inside, solid(c)),
                (_, Swatch::Lamp(_, c)) => {
                    ui.c.rect(inside, solid(0x1c1428));
                    ui.c.soft(rect(q.x + 5, q.y + 5, 10, 10), alpha(c, 110));
                    ui.c.soft(rect(q.x + 7, q.y + 7, 6, 6), solid(c));
                }
                (_, Swatch::Picture(p)) => ui.c.sprite_in(&p, inside, 255),
                _ => {
                    ui.c.text(q.x + 7, q.y + 6, "?", DIM);
                }
            }
            if on {
                let name = if k == 3 { v.split_once(' ').map_or(v.clone(), |x| title_of(&x.1.replace(' ', "_"))) } else { title_of(&v.rsplit('/').next().unwrap_or(&v).replace(' ', "_")) };
                ui.say(&name, "", "", q);
            }
        }
        if let Some(i) = go {
            self.site.shelves[k].at = i;
            ui.sounds.push(Sfx::Tap);
        }
        if ui.button(uid("site more"), rect(r.x + r.w - 43, r.y + 3, 40, 18), "More", Look::Pumpkin) {
            self.list_shelf(ui, &s.mods[n], k);
        }
    }

    /// Everything about the whole place, and how large it is.
    fn about(&mut self, ui: &mut Ui, s: &mut Shared, n: usize) {
        let w = (ui.c.w / 2).min(270);
        let r = rect(ui.c.w - w - 3, 26, w, ui.c.h - 56);
        ui.panel(r);
        ui.area(r);
        let p = &self.site.plan;
        let size = format!("{} by {}", (p.w as f32 * p.n) as i32, (p.h as f32 * p.n) as i32);
        ui.c.label(r.x + 7, r.y + 7, "Size", solid(0xffc070));
        ui.c.text(r.x + 34, r.y + 7, &size, TEXT);
        let mut go = None;
        for (i, name) in ["Left", "Right", "Top", "Bottom"].into_iter().enumerate() {
            let x = r.x + 5 + i as i32 * ((w - 10) / 4);
            let y = r.y + 19;
            for (j, sign) in ["-", "+"].into_iter().enumerate() {
                let q = rect(x + j as i32 * 14, y, 13, 14);
                if ui.button(nid("site grow", i * 2 + j), q, sign, Look::Plum) {
                    go = Some((i, j == 1));
                }
                if ui.area(q) {
                    ui.say(if j == 1 { "More room" } else { "Less room" }, &format!("{name}, by {} pixels", STEP as i32), "", q);
                }
            }
            ui.c.text(x + 30, y + 3, &cut(name, (w - 10) / 4 - 30), DIM);
        }
        if let Some((side, more)) = go {
            if let Err(e) = self.grow(&mut s.mods[n], side, more) {
                s.asks.push(Ask::Nope(e.into()));
            }
        }
        self.details(ui, s, n, rect(r.x + 3, r.y + 37, r.w - 6, r.h - 40));
    }

    /// What one can do with the chosen thing.
    fn chosen_card(&mut self, ui: &mut Ui, s: &mut Shared, n: usize) {
        let Some(mark) = self.chosen().cloned().filter(|_| self.site.aid == Aid::Hand || self.site.busy.is_none()) else { return };
        let key = mark.key.as_str();
        let (lamp, wall, air) = (key == "lamp", key == "room", AIR.contains(&key));
        let start = key == "start";
        let buttons = [(!start && !lamp && !air, if wall { "Another pattern" } else { "Something else" }), (lamp || wall || air && key != "flame" && key != "sparks", "Another colour"), (lamp, "")];
        // Name, which number it is, from where to where, what it is if nobody says so.
        let usual = usual_air(key);
        let mut dials: Vec<(&str, usize, f32, f32, f32)> = vec![];
        if lamp {
            dials.push(("Shines", 2, 40.0, 600.0, 200.0));
        }
        if air {
            dials.push(("Size", 2, 1.0, 40.0, usual[2]));
            if usual[3] > 0.0 {
                dials.push(("Reach", 3, 10.0, 1000.0, usual[3]));
            }
        }
        let w = 118;
        let rows = buttons.iter().filter(|b| b.0).count() as i32 * 18 + (dials.len() as i32 + wall as i32) * 13;
        let r = rect(ui.c.w - w - 3, 26, w, if start { 34 } else { 39 + rows });
        ui.panel(r);
        ui.area(r);
        ui.c.label(r.x + 6, r.y + 6, &cut(&mark.title, w - 12), solid(pal::CREAM));
        if start {
            ui.c.text(r.x + 6, r.y + 19, "Visitors arrive here", DIM);
            return;
        }
        let m = &mut s.mods[n];
        let has = |word: &str| mark.value.split_whitespace().any(|w| w == word);
        let mut all: Vec<(Icon, bool, (&str, &str, &'static str), u8)> = vec![];
        if key == "thing" {
            all.push((Icon::Flip, has("left"), ("Turn around", "", "F"), 0));
            all.push((Icon::Pin, has("fixed"), ("Nail it down", "It stays exactly where it is, even in mid-air.", ""), 1));
        }
        if matches!(key, "decor" | "picture") {
            all.push((Icon::Star, has("front"), ("In front", "In front of everything, instead of behind it.", ""), 2));
        }
        all.push((Icon::Clone, false, ("One more", "", "C"), 3));
        all.push((Icon::Trash, false, ("Take it away", "", "Del"), 4));
        let mut go = None;
        for (i, (icon, lit, tip, what)) in all.into_iter().enumerate() {
            if ui.tool(nid("site chosen", i), rect(r.x + 5 + i as i32 * 21, r.y + 18, 19, 17), icon, lit, tip) {
                go = Some(what);
            }
        }
        let mut y = r.y + 38;
        const BEATS: [(&str, &str); 6] = [("steady", "Steady"), ("flicker", "Like a flame"), ("blink", "Blinks"), ("pulse", "Slowly"), ("faulty", "Broken"), ("night", "At night")];
        let beat = BEATS.iter().position(|b| has(b.0)).unwrap_or(0);
        for (i, (_, name)) in buttons.iter().enumerate().filter(|b| b.1 .0) {
            if ui.button(nid("site other", i), rect(r.x + 5, y, w - 10, 16), if i == 2 { BEATS[beat].1 } else { name }, Look::Plum) {
                go = Some(5 + i as u8);
            }
            y += 18;
        }
        let words: Vec<&str> = mark.value.split_whitespace().collect();
        for (i, (name, which, lo, hi, other)) in dials.into_iter().enumerate() {
            let old = words.iter().take_while(|w| number(w).is_some()).nth(which).and_then(|w| number(w)).unwrap_or(other);
            ui.c.text(r.x + 6, y + 1, name, TEXT);
            // Small numbers need a finer hand than large ones.
            let t = ((old - lo) / (hi - lo)).clamp(0.0, 1.0).sqrt();
            let id = nid("site dial", i);
            let t2 = ui.slider(id, rect(r.x + 42, y + 1, w - 50, 8), t);
            let new = (lo + (hi - lo) * t2 * t2).round();
            if (t2 - t).abs() > 1e-4 && new != old {
                self.rewrite(m, id, |v| dialled(v, which, &[0.0, 0.0, if lamp { 200.0 } else { usual[2] }, usual[3]], new));
            }
            y += 13;
        }
        if wall {
            let (old, ..) = light_of(&mark.value);
            ui.c.text(r.x + 6, y + 1, "Light", TEXT);
            let id = uid("site light");
            let new = (ui.slider(id, rect(r.x + 42, y + 1, w - 50, 8), old / 140.0) * 140.0).round().max(4.0);
            if (new - old).abs() >= 1.0 {
                self.rewrite(m, id, |v| lit_up(v, new));
            }
        }
        match go {
            Some(0) => self.rewrite(m, 0, |v| toggled(v, "left")),
            Some(1) => self.rewrite(m, 0, |v| toggled(v, "fixed")),
            Some(2) => self.rewrite(m, 0, |v| toggled(v, "front")),
            Some(3) => {
                self.write_more(m, &mark.key, &moved(&mark.key, &mark.value, v2(48.0, 0.0)));
                ui.sounds.push(Sfx::Spawn);
            }
            Some(4) => {
                self.remove(m, mark.pick);
                ui.sounds.push(Sfx::Erase);
            }
            Some(5) => {
                let all = self.list_for(m, &mark.key);
                self.list = Some((Want::Swap(false), Chooser::new(ui, "What instead?", all)));
            }
            Some(6) => self.list = Some((Want::Swap(true), Chooser::new(ui, "Which colour?", chooser::colours()))),
            Some(7) => {
                let next = BEATS[(beat + 1) % BEATS.len()].0;
                self.rewrite(m, 0, |v| {
                    let kept: Vec<&str> = v.split_whitespace().filter(|w| !BEATS.iter().any(|b| b.0 == *w) && *w != "at").collect();
                    if next == "steady" { kept.join(" ") } else { format!("{} {next}", kept.join(" ")) }
                });
            }
            _ => {}
        }
    }
    /// The whole place on a stamp. A click leads there.
    fn small_map(&mut self, ui: &mut Ui, s: &mut Shared) {
        let (w, h) = (self.site.small.w, self.site.small.h);
        if w == 0 {
            return;
        }
        let r = rect(ui.c.w - w - 9, ui.c.h - h - 34, w + 6, h + 6);
        ui.panel(r);
        ui.c.sprite(&self.site.small, r.x + 3, r.y + 3);
        let b = s.play.g.map.bounds;
        let to = |p: V2| (r.x + 3 + (p.x / b.x * w as f32) as i32, r.y + 3 + (p.y / b.y * h as f32) as i32);
        for m in self.site.marks.iter().filter(|m| m.key == "thing" || m.key == "start") {
            let q = to(m.pts[0] + self.site.plan.o);
            ui.c.dot(q.0, (q.1 - 1).max(r.y + 3), solid(if m.key == "start" { 0x7af06a } else { 0xffd75e }));
        }
        let (a, z) = (to(s.play.at - s.play.half()), to(s.play.at + s.play.half()));
        let old = ui.c.narrow(r.inset(3));
        ui.c.frame(rect(a.0, a.1, (z.0 - a.0).max(3), (z.1 - a.1).max(3)), TEXT);
        ui.c.set_clip(old);
        if ui.press(uid("site map"), r) {
            self.site.busy = Some(Busy::Map);
        }
        if ui.down && matches!(self.site.busy, Some(Busy::Map)) {
            s.play.at = v2((ui.m.0 - r.x - 3) as f32 / w as f32 * b.x, (ui.m.1 - r.y - 3) as f32 / h as f32 * b.y);
        }
    }
}

/// The list of keys for whoever is building.
pub fn keys(ui: &mut Ui, s: &mut Shared) {
    const KEYS: [(&str, &str); 18] = [
        ("Left button", "Use the tool"),
        ("Right button", "Drag to look around"),
        ("Right click", "Go on with what is there"),
        ("Wheel", "Closer, further away"),
        ("W A S D", "Look around, Shift is faster"),
        ("1 to =", "The tools on the left"),
        ("Q  E", "Narrower or wider brush"),
        ("Shift", "Hollow boxes, things in mid-air"),
        ("G", "Squares on, or off"),
        ("L", "Light, to see in the dark"),
        ("C", "One more of what is chosen"),
        ("F", "Turn it around"),
        ("Del", "Take it away"),
        ("Tab", "Sky, size and all the rest"),
        ("Ctrl Z", "Undo, and Y does it again"),
        ("Enter", "Try it out. M leads back"),
        ("H", "This list"),
        ("Esc", "Put away, menu"),
    ];
    let half = KEYS.len().div_ceil(2) as i32;
    let r = middle(ui, 470, 56 + half * 17);
    let inner = body(ui, r, "Building a place");
    cross(ui, rect(r.x, r.y + 11, r.w, r.h), s.asks);
    for (i, (k, what)) in KEYS.iter().enumerate() {
        let i = i as i32;
        let (x, y) = (inner.x + i / half * 230, inner.y + i % half * 17);
        let mut kx = x;
        for part in k.split("  ") {
            kx += ui.keycap(kx, y, part) + 3;
        }
        ui.c.text(x + 76, y + 2, what, TEXT);
    }
}

#[cfg(test)]
mod tests;
