//! What new things start out as, so that nobody has to begin with an empty page.

use super::easel::ground;
use crate::gfx::pix::{bayer, mix, Mat, Sprite};
use crate::math::*;
use crate::mods::place::{skin, USUAL};

/// A box with a face. It works at once, and it is easy to paint over.
const BOX: [&str; 16] = [
    "TTTTTTTTTTTTTTTT",
    "TttttttttttttttT",
    "TttttttttttttttT",
    "TttttttttttttttT",
    "TttkktttttkktttT",
    "TttkktttttkktttT",
    "TttttttttttttttT",
    "TttttttttttttttT",
    "TttttttttttttttT",
    "TttktttttttktttT",
    "TtttktttttktttnT",
    "TttttkkkkktttttT",
    "TttttttttttttttT",
    "TttttttttttttnnT",
    "TnnnnnnnnnnnnnnT",
    "TTTTTTTTTTTTTTTT",
];

fn lines(all: &[&str]) -> Vec<String> {
    all.iter().map(|s| s.to_string()).collect()
}

/// The text of a new mod.
pub fn starter(name: &str) -> String {
    let name = name.replace(['"', '\n', '\r'], " ");
    let mut t = format!("name = {}\nversion = 1\n\n[item hello_box]\nabout = Your first thing. Use it and see what happens.\n", name.trim());
    t += "made of = wood\n";
    BOX.iter().for_each(|r| t += &format!("|{r}|\n"));
    t + "when used:\n    say \"Hello! I am new here.\"\n    push up 200\n    sound Pop\n"
}

pub fn thing(name: &str) -> Vec<String> {
    let mut v = vec![format!("name = {name}"), "made of = wood".to_string()];
    // Room to paint on all sides of a little something.
    v.extend((0..24).map(|y| {
        let row: String = (0..24).map(|x| if (8..16).contains(&x) && (8..16).contains(&y) { if x == 8 || y == 8 || x == 15 || y == 15 { 'T' } else { 't' } } else { '.' }).collect();
        format!("|{row}|")
    }));
    v.extend(lines(&["when used:", "    say \"Hello!\""]));
    v
}

/// A drawn map with these rows of letters.
fn map(name: &str, head: &[&str], w: i32, h: i32, f: impl Fn(i32, i32) -> char) -> Vec<String> {
    let mut v = vec![format!("name = {name}")];
    v.extend(lines(head));
    v.extend((0..h).map(|y| format!("|{}|", (0..w).map(|x| f(x, y)).collect::<String>())));
    v
}

pub fn room(name: &str) -> Vec<String> {
    let (w, h) = (52, 17);
    let head = [
        "about = A room of your own.",
        "sky = shed",
        "walls = brick",
        "sound = Room",
        "room = 0 32 1664 480 planks",
        "tile l = lamp 260 yellow",
        "tile h = decor hanging lamp",
        "tile w = decor window",
        "tile x = thing crate",
    ];
    map(name, &head, w, h, |x, y| match (x, y) {
        (_, 0) | (_, 15..) => 'b',
        (8 | 25 | 42, 3) => 'l',
        (8 | 25 | 42, 2) => 'h',
        (15 | 34, 9) => 'w',
        (30..=38, 11) => '=',
        (26, 14) => '@',
        (45 | 46, 14) => 'x',
        _ => '.',
    })
}

pub fn land(name: &str) -> Vec<String> {
    let (w, h) = (110, 34);
    let head = [
        "about = Open land, and all of it yours.",
        "sky = farmland",
        "smooth = yes",
        "sound = Birds",
        "tile f = decor tree",
        "tile g = decor bush",
        "tile d = decor flowers",
    ];
    let hill = |x: i32| {
        let t = x as f32;
        24 - ((t * 0.09).sin() * 2.4 + (t * 0.031 + 1.0).sin() * 3.0) as i32
    };
    map(name, &head, w, h, move |x, y| {
        let g = hill(x);
        // A pond in the lowest spot.
        let pond = (78..92).contains(&x);
        match y {
            _ if pond && y >= 28 && (79..91).contains(&x) && y < 31 => '~',
            _ if pond && y > 27 => '%',
            _ if pond => '.',
            _ if y >= g + 7 => '#',
            _ if y >= g => '%',
            _ if y == g - 1 && x == 55 => '@',
            _ if y == g - 1 && x % 23 == 9 => 'f',
            _ if y == g - 1 && x % 17 == 4 => 'g',
            _ if y == g - 1 && x % 13 == 7 => 'd',
            _ => '.',
        }
    })
}

pub fn cave(name: &str) -> Vec<String> {
    let (w, h) = (96, 36);
    let head = [
        "about = Mind your head.",
        "sky = cavern",
        "light = 45% light blue",
        "smooth = yes",
        "sound = Cave",
        "echo = 80%",
        "tile l = lamp 220 orange",
        "tile b = decor brazier",
        "tile m = decor glowing mushroom",
        "tile t = decor stalactite",
        "tile c = decor crystals",
    ];
    let floor = |x: i32| 26 + ((x as f32 * 0.13).sin() * 1.8 + (x as f32 * 0.05).cos() * 2.0) as i32;
    let roof = |x: i32| 8 + ((x as f32 * 0.17 + 2.0).sin() * 2.2 + (x as f32 * 0.06).sin() * 2.4) as i32;
    map(name, &head, w, h, move |x, y| {
        let (f, r) = (floor(x), roof(x));
        match y {
            _ if y >= f || y <= r => '#',
            _ if y == f - 1 && x == 48 => '@',
            _ if y == f - 1 && x % 24 == 12 => 'b',
            _ if y == f - 3 && x % 24 == 12 => 'l',
            _ if y == f - 1 && x % 11 == 5 => 'm',
            _ if y == f - 1 && x % 29 == 3 => 'c',
            _ if y == r + 4 && x % 13 == 8 => 't',
            _ => '.',
        }
    })
}

// ---- places to start from ---------------------------------------------------------------

/// What a new place can start out as, and a word about each.
pub const GROUNDS: [(&str, &str); 12] = [
    ("Meadow", "Soft hills, trees and a pond."),
    ("Mountains", "Rocks to climb, and to fall from."),
    ("Islands", "Sand, and a lot of water between it."),
    ("Cave", "Dark, with a few lamps. Mind your head."),
    ("House", "Two floors, a cellar and a garden."),
    ("Hall", "Bright, bare and indoors. For science."),
    ("Winter", "Snow, and a lake that is frozen over."),
    ("Moon", "A sixth of the weight, and craters."),
    ("Desert", "Red rocks with a gap between them."),
    ("Swamp", "Shallow water, dead trees and fireflies."),
    ("Up high", "Islands in the air. Don't look down."),
    ("Empty", "Flat ground, and nothing else at all."),
];

/// How large one can be, in tiles.
pub const SIZES: [(&str, i32, i32); 3] = [("Small", 64, 30), ("Medium", 120, 42), ("Large", 220, 60)];

/// A map that is being drawn.
struct Draft {
    w: i32,
    h: i32,
    cells: Vec<char>,
    seed: u32,
}

impl Draft {
    fn at(&self, x: i32, y: i32) -> char {
        if x < 0 || y < 0 || x >= self.w || y >= self.h { '.' } else { self.cells[(y * self.w + x) as usize] }
    }
    fn put(&mut self, x: i32, y: i32, c: char) {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            self.cells[(y * self.w + x) as usize] = c;
        }
    }
    /// A box, both corners included.
    fn fill(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, c: char) {
        for y in y0..=y1 {
            for x in x0..=x1 {
                self.put(x, y, c);
            }
        }
    }
    fn dice(&self, x: i32, k: i32) -> f32 {
        hash2(x, k, self.seed ^ 0x51ab)
    }
    /// Where the ground begins in every column: around `mid`, and up to `high` above and below that.
    fn hills(&self, mid: f32, high: f32, wide: f32) -> Vec<i32> {
        let n = |x: f32, k: u32| fbm(x, 4.3, 2, self.seed ^ k);
        (0..self.w)
            .map(|x| {
                let t = x as f32 / wide;
                (mid + (0.5 - n(t, 17)) * 2.6 * high).round().clamp(4.0, self.h as f32 - 5.0) as i32
            })
            .collect()
    }
    /// Solid ground below these heights: a coat of one kind over something else.
    fn earth(&mut self, tops: &[i32], coat: char, thick: i32, below: char) {
        for (x, &t) in tops.iter().enumerate() {
            for y in t..self.h {
                self.put(x as i32, y, if y < t + thick { coat } else { below });
            }
        }
    }
    /// Dig a bowl and fill it. Gives the row of its surface.
    fn pond(&mut self, tops: &[i32], at: i32, half: i32, deep: i32, c: char) -> i32 {
        let top = tops[at.clamp(0, self.w - 1) as usize];
        for x in at - half..=at + half {
            let u = (x - at) as f32 / (half as f32 + 0.6);
            for y in top..top + (deep as f32 * (1.0 - u * u)).ceil() as i32 {
                self.put(x, y, c);
            }
        }
        top
    }
    /// Something that stands on the ground, if there is room for it.
    fn stand(&mut self, tops: &[i32], x: i32, c: char) {
        if x > 0 && x < self.w - 1 {
            let y = tops[x as usize] - 1;
            if self.at(x, y) == '.' && !matches!(self.at(x, y + 1), '.' | '~') {
                self.put(x, y, c);
            }
        }
    }
    /// Many of them, `gap` tiles apart or so, but none too near to where one starts.
    fn sow(&mut self, tops: &[i32], gap: i32, k: i32, c: char) {
        let mut x = 2 + (self.dice(k, 1) * gap as f32) as i32;
        while x < self.w - 2 {
            if (x - self.w / 2).abs() > 2 {
                self.stand(tops, x, c);
            }
            x += (gap as f32 * (0.55 + 0.9 * self.dice(x, k))).max(1.0) as i32;
        }
    }
}

/// Level ground around one spot, with soft ends.
fn level(tops: &mut [i32], at: i32, half: i32, soft: i32) {
    let w = tops.len() as i32;
    let l = tops[at.clamp(0, w - 1) as usize];
    for x in (at - half - soft).max(0)..=(at + half + soft).min(w - 1) {
        let u = clamp01(((x - at).abs() - half) as f32 / (soft as f32 + 1.0));
        let t = tops[x as usize];
        tops[x as usize] = lerp(l as f32, t as f32, u * u * (3.0 - 2.0 * u)).round() as i32;
    }
}

/// The text of a new place.
pub fn plot(kind: usize, size: usize, seed: u32, name: &str) -> Vec<String> {
    let (_, w, h) = SIZES[size.min(SIZES.len() - 1)];
    let mut d = Draft { w, h, cells: vec!['.'; (w * h) as usize], seed };
    let (mid, fh) = (w / 2, h as f32);
    let mut head: Vec<String> = Vec::new();
    let mut say = |all: &[&str]| head.extend(lines(all));
    match GROUNDS[kind.min(GROUNDS.len() - 1)].0 {
        "Meadow" => {
            say(&["sky = farmland", "smooth = yes", "sound = Birds", "tile f = decor tree", "tile g = decor bush", "tile d = decor flowers", "tile r = decor reeds"]);
            let mut tops = d.hills(fh * 0.66, fh * 0.11, 15.0);
            let (at, half) = (w * 3 / 4, 5 + w / 40);
            level(&mut tops, at, half + 1, 6);
            level(&mut tops, mid, 2, 3);
            d.earth(&tops, '%', 6, '#');
            d.pond(&tops, at, half, 4, '~');
            d.stand(&tops, mid, '@');
            d.stand(&tops, at - half - 1, 'r');
            d.stand(&tops, at + half + 1, 'r');
            d.sow(&tops, 13, 3, 'f');
            d.sow(&tops, 11, 4, 'g');
            d.sow(&tops, 7, 5, 'd');
        }
        "Mountains" => {
            say(&["sky = quarry", "smooth = yes", "sound = Wind", "weather = leaves 6% 30", "tile n = snow", "tile f = decor pine", "tile g = decor rock", "tile d = decor grass"]);
            let mut tops = d.hills(fh * 0.52, fh * 0.42, 13.0);
            tops[mid as usize] = (fh * 0.74) as i32;
            level(&mut tops, mid, 4, 7);
            d.earth(&tops, '#', 1, '#');
            for x in 0..w {
                let t = tops[x as usize];
                let near = |k: i32| tops[(x + k).clamp(0, w - 1) as usize];
                if (t as f32) < fh * 0.3 {
                    d.fill(x, t, x, t + 1, 'n');
                } else if (near(1) - near(-1)).abs() <= 1 {
                    d.fill(x, t, x, t + 1, '%');
                }
            }
            d.stand(&tops, mid, '@');
            for x in 2..w - 2 {
                if d.at(x, tops[x as usize]) == '%' && (x - mid).abs() > 2 {
                    let k = d.dice(x, 6);
                    if k < 0.5 {
                        d.stand(&tops, x, if k < 0.24 { 'f' } else if k < 0.34 { 'g' } else { 'd' });
                    }
                }
            }
        }
        "Islands" => {
            say(&["sky = sea", "smooth = yes", "sound = Sea", "walls = dune", "tile f = decor tree", "tile g = decor reeds", "tile d = decor grass", "tile r = decor rock"]);
            let (sea, floor) = ((fh * 0.56) as i32, fh * 0.88);
            // An odd number of them, so that one is in the middle.
            let n = 3 + w / 80 * 2;
            let wide = w as f32 / n as f32;
            let isles: Vec<(f32, f32, f32)> = (0..n)
                .map(|k| {
                    let own = k == n / 2;
                    let cx = (k as f32 + 0.5) * wide + if own { 0.0 } else { (d.dice(k, 7) - 0.5) * wide * 0.3 };
                    (cx, wide * if own { 0.3 } else { 0.18 + 0.14 * d.dice(k, 8) }, sea as f32 - 2.0 - (d.dice(k, 9) * 3.0).floor())
                })
                .collect();
            let tops: Vec<i32> = (0..w)
                .map(|x| {
                    let y = isles.iter().map(|&(cx, half, top)| {
                        let out = ((x as f32 - cx).abs() - half * 0.6).max(0.0) / half;
                        lerp(top, floor, clamp01(out * out * 0.9 + out * 0.35))
                    });
                    (y.fold(floor, f32::min) + (noise2(x as f32 * 0.21, 1.0, seed) - 0.5) * 1.4).round() as i32
                })
                .collect();
            d.earth(&tops, 's', 3, '#');
            for x in 0..w {
                d.fill(x, sea, x, tops[x as usize] - 1, '~');
            }
            d.stand(&tops, mid, '@');
            d.sow(&tops, 9, 3, 'f');
            d.sow(&tops, 6, 4, 'g');
            d.sow(&tops, 6, 5, 'd');
            d.sow(&tops, 14, 6, 'r');
        }
        "Cave" => {
            say(&["sky = cavern", "light = 45% light blue", "smooth = yes", "sound = Cave", "echo = 80%", "tile l = lamp 220 orange flicker", "tile b = decor brazier", "tile m = decor glowing mushroom", "tile t = decor stalactite", "tile c = decor crystals"]);
            let mut floor = d.hills(fh * 0.72, fh * 0.12, 11.0);
            level(&mut floor, mid, 3, 3);
            let roof: Vec<i32> = d.hills(fh * 0.24, fh * 0.13, 9.0).into_iter().zip(&floor).rev().zip(&floor).map(|((r, _), f)| r.min(f - 6)).collect();
            let (at, half) = (w / 5, 4 + w / 50);
            level(&mut floor, at, half + 1, 3);
            d.earth(&floor, '#', 1, '#');
            for x in 0..w {
                d.fill(x, 0, x, roof[x as usize], '#');
            }
            d.pond(&floor, at, half, 3, '~');
            d.stand(&floor, mid, '@');
            for x in (6..w - 4).step_by(17) {
                d.stand(&floor, x, 'b');
                if d.at(x, floor[x as usize] - 1) == 'b' {
                    d.put(x, floor[x as usize] - 3, 'l');
                }
            }
            d.sow(&floor, 9, 4, 'm');
            d.sow(&floor, 21, 5, 'c');
            for x in 3..w - 3 {
                let r = roof[x as usize];
                // Its foot is at the bottom of the tile, so it reaches up to the rock.
                if d.dice(x, 11) < 0.12 && d.at(x, r + 2) == '.' && floor[x as usize] - r > 8 {
                    d.put(x, r + 2, 't');
                }
            }
        }
        "House" => {
            say(&["sky = farmland", "sound = Birds", "tile l = decor hanging lamp", "tile w = decor window", "tile f = decor tree", "tile g = decor bush", "tile d = decor flowers", "tile k = thing table", "tile j = thing chair", "tile o = thing sofa left", "tile x = thing crate", "tile y = decor bookcase", "tile v = decor fence"]);
            // The ground, and a house in the middle of it: cellar, two floors and a roof.
            let g = h - 11;
            let tops = vec![g; w as usize];
            d.earth(&tops, '%', 5, '#');
            let (x0, x1) = (mid - 15, mid + 14);
            d.fill(x0, g - 14, x1, g - 1, '.');
            d.fill(x0, g, x1, g + 7, '#');
            d.fill(x0 + 1, g + 1, x1 - 1, g + 6, '.');
            for x in [x0, x1] {
                d.fill(x, g - 14, x, g - 1, 'b');
                // A door on each side.
                d.fill(x, g - 4, x, g - 1, '.');
            }
            for y in [g - 14, g - 7, g] {
                d.fill(x0, y, x1, y, '=');
            }
            // Ways up and down.
            d.fill(mid - 11, g, mid - 8, g, '.');
            d.fill(mid + 7, g - 7, mid + 10, g - 7, '.');
            let pots = [(mid - 6, g - 10, 'w'), (mid + 4, g - 10, 'w'), (mid + 11, g - 10, 'w'), (mid - 6, g - 3, 'w'), (mid + 11, g - 3, 'w')];
            let lamps = [(mid - 2, g - 12), (mid - 3, g - 5), (mid + 6, g - 5), (mid - 1, g + 2)].map(|(x, y)| (x, y, 'l'));
            let things = [(mid, g - 1, '@'), (mid + 4, g - 1, 'k'), (mid + 7, g - 1, 'j'), (mid - 5, g - 8, 'o'), (mid + 3, g - 8, 'y'), (mid + 5, g + 6, 'x'), (mid + 7, g + 6, 'x'), (mid + 9, g + 6, 'x')];
            pots.into_iter().chain(lamps).chain(things).for_each(|(x, y, c)| d.put(x, y, c));
            let room = |y: i32, high: i32, what: &str| format!("room = {} {} {} {} {what}", x0 * 32, y * 32, (x1 - x0 + 1) * 32, high * 32);
            say(&[&room(g - 14, 8, "paper light blue 85%"), &room(g - 7, 8, "paper yellow 85%"), &room(g, 8, "bricks 60%")]);
            for x in (2..x0 - 1).chain(x1 + 2..w - 2) {
                let k = d.dice(x, 3);
                d.put(x, g - 1, if k < 0.09 { 'f' } else if k < 0.2 { 'g' } else if k < 0.36 { 'd' } else if k < 0.5 { 'v' } else { '.' });
            }
        }
        "Hall" => {
            say(&["sky = shed", "walls = concrete", "sound = Room", "tile r = boxred", "tile u = boxblue", "tile y = boxyellow"]);
            let g = h - 4;
            d.fill(0, g, w, h, 'c');
            d.stand(&vec![g; w as usize], mid, '@');
            // Things to stand on, all at different heights.
            for (i, x) in (6..w - 10).step_by(14).enumerate().filter(|p| (p.1 as i32 - mid).abs() > 6 && (p.1 as i32 + 6 - mid).abs() > 6) {
                let up = 3 + (d.dice(i as i32, 2) * 9.0) as i32;
                if i % 3 == 2 {
                    d.fill(x as i32, g - 2, x as i32 + 1, g - 1, ['r', 'u', 'y'][i / 3 % 3]);
                    d.fill(x as i32 + 2, g - 1, x as i32 + 3, g - 1, ['u', 'y', 'r'][i / 3 % 3]);
                } else {
                    d.fill(x as i32, g - up, x as i32 + 6, g - up, 'm');
                }
            }
        }
        "Winter" => {
            say(&["sky = summits", "smooth = yes", "sound = Wind", "weather = snow 30% 14", "temperature = -8", "walls = snow", "tile n = snow", "tile f = decor snowy pine", "tile g = decor rock", "tile r = decor pine", "tile z = decor snowman"]);
            let mut tops = d.hills(fh * 0.64, fh * 0.14, 16.0);
            let (at, half) = (w * 3 / 4, 6 + w / 26);
            level(&mut tops, at, half + 1, 5);
            level(&mut tops, mid, 2, 3);
            d.earth(&tops, 'n', 3, '#');
            let top = d.pond(&tops, at, half, 5, '~');
            d.fill(at - half, top, at + half, top, 'i');
            d.stand(&tops, mid, '@');
            d.stand(&tops, mid + 7, 'z');
            d.sow(&tops, 8, 3, 'f');
            d.sow(&tops, 15, 4, 'g');
            d.sow(&tops, 17, 5, 'r');
            for x in at - half..=at + half {
                if d.at(x, top - 1) != '.' {
                    d.put(x, top - 1, '.');
                }
            }
        }
        "Moon" => {
            say(&["sky = moon", "smooth = yes", "sound = Space", "gravity = 17%", "temperature = -60", "walls = moon", "tile o = moon", "tile f = decor flag", "tile g = decor lander", "tile d = decor dish", "tile r = decor rock", "tile v = decor solar panel"]);
            let mut tops = d.hills(fh * 0.68, fh * 0.07, 18.0);
            for k in 0..w / 16 {
                let (cx, r) = (8.0 + k as f32 * 16.0 + d.dice(k, 3) * 8.0, 3.0 + 5.0 * d.dice(k, 4));
                if (cx - mid as f32).abs() < r + 5.0 {
                    continue;
                }
                for (x, t) in tops.iter_mut().enumerate() {
                    let u = (x as f32 - cx).abs() / r;
                    // A bowl with a rim.
                    let dig = if u < 1.0 { (1.0 - u * u) * r * 0.7 - 1.0 } else { -(1.0 - (u - 1.0) * 3.0).max(0.0) };
                    *t = (*t + dig.round() as i32).clamp(4, h - 4);
                }
            }
            level(&mut tops, mid, 4, 3);
            d.earth(&tops, 'o', h, 'o');
            d.stand(&tops, mid, '@');
            d.stand(&tops, mid + 5, 'g');
            d.stand(&tops, mid - 4, 'f');
            d.sow(&tops, 37, 6, 'd');
            d.sow(&tops, 31, 7, 'v');
            d.sow(&tops, 9, 8, 'r');
        }
        "Desert" => {
            say(&["sky = mesas", "smooth = yes", "sound = Wind", "weather = dust 25% 30", "temperature = 38", "walls = sand", "tile a = sand", "tile f = decor cactus", "tile g = decor dead tree", "tile r = decor rock", "tile v = decor fence"]);
            // Tables of rock: a few levels, and steep walls between them.
            let low = (fh * 0.72) as i32;
            let step = |x: i32| (noise2(x as f32 / 11.0, 2.0, seed ^ 3) * 4.6 - 1.4).floor().clamp(0.0, 3.0) as i32;
            let mut tops: Vec<i32> = (0..w).map(|x| low - step(x) * h / 9).collect();
            level(&mut tops, mid, 5, 1);
            // The gap, and what is left of a bridge.
            let at = w * 7 / 10;
            level(&mut tops, at, 9, 1);
            let rim = tops[at as usize];
            d.earth(&tops, 'a', h, 'a');
            d.fill(at - 5, rim, at + 5, h - 4, '.');
            for x in at - 5..=at + 5 {
                if d.dice(x, 4) < 0.72 {
                    d.put(x, rim, '=');
                }
            }
            d.stand(&tops, mid, '@');
            d.stand(&tops, at - 7, 'v');
            d.stand(&tops, at + 7, 'v');
            d.sow(&tops, 9, 3, 'f');
            d.sow(&tops, 23, 5, 'g');
            d.sow(&tops, 12, 6, 'r');
        }
        "Swamp" => {
            say(&["sky = pond", "light = 62% light green", "smooth = yes", "sound = Dusk", "weather = fireflies 30%", "walls = swamp", "tile w = swamp", "tile f = decor dead tree", "tile g = decor reeds", "tile d = decor glowing mushroom", "tile r = decor fern", "tile y = decor lilies"]);
            let mut tops = d.hills(fh * 0.62, fh * 0.06, 9.0);
            let ponds: Vec<(i32, i32)> = (0..w / 22).map(|k| (11 + k * 22 + (d.dice(k, 2) * 6.0) as i32, 4 + (d.dice(k, 3) * 5.0) as i32)).filter(|p| (p.0 - mid).abs() > p.1 + 3).collect();
            for p in &ponds {
                level(&mut tops, p.0, p.1 + 1, 2);
            }
            level(&mut tops, mid, 2, 2);
            d.earth(&tops, 'w', 4, '#');
            for p in &ponds {
                let top = d.pond(&tops, p.0, p.1, 3, '~');
                d.put(p.0 - 1, top - 1, 'y');
                d.stand(&tops, p.0 - p.1 - 1, 'g');
                d.stand(&tops, p.0 + p.1 + 1, 'g');
            }
            d.stand(&tops, mid, '@');
            d.sow(&tops, 12, 3, 'f');
            d.sow(&tops, 7, 4, 'r');
            d.sow(&tops, 11, 5, 'd');
        }
        "Up high" => {
            say(&["sky = sea", "sound = Wind", "walls = none", "tile f = decor tree", "tile g = decor bush", "tile d = decor flowers", "tile v = decor vine"]);
            let n = 3 + w / 60 * 2;
            let wide = w as f32 / n as f32;
            let mut tops = vec![0; w as usize];
            for k in 0..n {
                let own = k == n / 2;
                let cx = ((k as f32 + 0.5) * wide) as i32;
                let half = (wide * if own { 0.36 } else { 0.24 + 0.12 * d.dice(k, 2) }) as i32;
                let top = (fh * if own { 0.5 } else { 0.32 + 0.3 * d.dice(k, 3) }) as i32;
                for x in (cx - half).max(0)..=(cx + half).min(w - 1) {
                    let u = (x - cx) as f32 / (half as f32 + 0.7);
                    let deep = (1.0 - u.abs()).powf(0.8) * half as f32 * 0.75 + d.dice(x, 5) * 1.6;
                    let foot = (top + 1 + deep as i32).min(h - 6);
                    d.fill(x, top, x, foot, '#');
                    d.fill(x, top, x, (top + 1).min(foot), '%');
                    tops[x as usize] = top;
                }
            }
            // Boards from one to the next, with a gap here and there.
            for x in 1..w - 1 {
                if tops[x as usize] == 0 {
                    let l = (0..x).rev().find(|&i| tops[i as usize] > 0);
                    let r = (x..w).find(|&i| tops[i as usize] > 0);
                    if let (Some(l), Some(r)) = (l, r) {
                        let (a, b) = (tops[l as usize], tops[r as usize]);
                        let y = lerp(a as f32, b as f32, (x - l) as f32 / (r - l) as f32).round() as i32;
                        if (b - a).abs() <= r - l && d.dice(x, 6) < 0.8 {
                            d.put(x, y, '=');
                        }
                    }
                }
            }
            for x in 0..w {
                d.fill(x, h - 2, x, h - 1, 's');
                d.fill(x, h - 4, x, h - 3, '~');
            }
            for (k, c, gap) in [(3, 'f', 8), (4, 'g', 7), (5, 'd', 5)] {
                let mut x = 1 + k;
                while x < w - 1 {
                    if tops[x as usize] > 0 && (x - mid).abs() > 2 {
                        d.stand(&tops, x, c);
                    }
                    x += (gap as f32 * (0.5 + d.dice(x, k))).max(1.0) as i32;
                }
            }
            d.put(mid, tops[mid as usize] - 1, '@');
        }
        _ => {
            say(&["sky = farmland", "sound = Birds"]);
            let tops = vec![h - 9; w as usize];
            d.earth(&tops, '%', 5, '#');
            d.stand(&tops, mid, '@');
        }
    }
    let mut v = vec![format!("name = {}", name.replace(['"', '\n', '\r'], " ").trim())];
    v.extend(head);
    v.extend(d.cells.chunks(w as usize).map(|r| format!("|{}|", r.iter().collect::<String>())));
    v
}

/// A plan of it, as small as a stamp.
pub fn plan(text: &[String], w: i32, h: i32) -> Sprite {
    let rows: Vec<Vec<char>> = text.iter().filter_map(|l| Some(l.strip_prefix('|')?.strip_suffix('|')?.chars().collect())).collect();
    let set = |k: &str| text.iter().find_map(|l| l.split_once('=').filter(|x| x.0.trim() == k).map(|x| x.1.trim()));
    let mean = |c: char| set(&format!("tile {c}")).or_else(|| USUAL.iter().find(|u| u.0 == c).map(|u| u.1)).unwrap_or("");
    let sky: [u32; 2] = match set("sky").unwrap_or("") {
        "quarry" => [0x7fa6d2, 0xc4d8e4],
        "sea" => [0x4f8cc4, 0xe4dcc8],
        "cavern" => [0x1c1830, 0x3a3256],
        "shed" => [0xc9d0da, 0xe6eaf0],
        "summits" => [0x24386c, 0x9cbcd4],
        "moon" => [0x120e2a, 0x3c2c5c],
        "mesas" => [0x6a5698, 0xf2a064],
        "pond" => [0x587c84, 0xa6c4a4],
        _ => [0x6fb0dc, 0xdcebd8],
    };
    let mut s = Sprite::new(w, h);
    let (tw, th) = (rows.first().map_or(1, |r| r.len()) as f32, rows.len().max(1) as f32);
    let k = tw / w as f32;
    // Cut off some sky if it is too high for the picture.
    let off = th - h as f32 * k;
    let cell = |x: f32, y: f32| rows.get(y.floor().max(0.0) as usize).and_then(|r| r.get(x.floor().max(0.0) as usize)).copied().filter(|_| y >= 0.0).unwrap_or('.');
    let solid = |c: char| skin(mean(c));
    for y in 0..h {
        for x in 0..w {
            let (fx, fy) = ((x as f32 + 0.5) * k, off + (y as f32 + 0.5) * k);
            let c = cell(fx, fy);
            let what = mean(c);
            let px = match (solid(c), what) {
                (Some(g), _) => ground(g, solid(cell(fx, fy - k)).is_none()).1,
                (_, "water") => 0x3f8fd0,
                _ => mix(sky[0], sky[1], clamp01((y as f32 / h as f32) * 1.25 + (bayer(x, y) - 0.5) * 0.2)),
            };
            s.put(x, y, px, Mat::Wood);
        }
    }
    // What stands around is only a dash or a dot.
    for (ty, r) in rows.iter().enumerate() {
        for (tx, &c) in r.iter().enumerate() {
            let what = mean(c);
            let (tall, wide, col) = match what.split_once(' ') {
                Some(("decor", "dead tree")) => (3, 1, 0x4a3a40),
                Some(("decor", "tree")) => (3, 2, 0x2f6a34),
                Some(("decor", n)) if n.ends_with("pine") => (4, 1, 0x24563c),
                Some(("decor", "cactus")) => (3, 1, 0x3c7a3c),
                Some(("decor", "lander" | "dish" | "dome")) => (3, 3, 0xd8dce4),
                Some(("decor", "glowing mushroom")) => (1, 1, 0x78f0d0),
                Some(("decor", "window")) => (2, 2, 0xbfe4f4),
                Some(("decor", "hanging lamp" | "brazier")) | Some(("lamp", _)) => (1, 1, 0xffd070),
                Some(("thing", _)) => (1, 1, 0x7a4a2c),
                _ => continue,
            };
            let (x, y) = (((tx as f32 + 0.5) / k) as i32, ((ty as f32 + 1.0 - off) / k).ceil() as i32);
            for j in 0..tall {
                for i in 0..wide {
                    let (px, py) = (x + i - wide / 2, y - 1 - j);
                    if s.inside(px, py) {
                        s.put(px, py, col, Mat::Wood);
                    }
                }
            }
        }
    }
    s
}
