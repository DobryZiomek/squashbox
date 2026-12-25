//! Items from mods: what they look like, what they are made of and what they can do.

use super::rules::{blast_kind, brew, glow, no_sound, sound, Reader, BREWS};
use super::text::*;
use super::{keep, Attic, Names};
use crate::game::catalog::{self, *};
use crate::game::events::{Do, Rule, Test, When, Whom};
use crate::game::solid;
use crate::gfx::pix::{dim, lit, mix, rgb, Mat, Sprite};
use crate::gfx::png;
use crate::math::*;
use crate::zip::Files;
use std::collections::HashMap;
use std::sync::Arc;

/// Pictures can't be wider or taller than this.
pub const LARGEST: i32 = 400;

/// All there is to write about an item: name, what it means, and an example.
pub const FIELDS: &[(&str, &str, &str)] = &[
    ("name", "What it is called on the shelf.", "Banana Phone"),
    ("about", "A sentence for the card that explains it.", "Ripe for a call."),
    ("shelf", "Where it is found: blades, guns, booms, machines, signals, potions, blocks, things, mods, or hidden.", "things"),
    ("like", "Everything about it comes from this item, unless you say otherwise.", "pistol"),
    ("replaces", "It takes the place of this item of the game.", "duck"),
    ("picture", "A PNG file from the mod's folder. Or draw it with | bars |.", "phone.png"),
    ("made of", "What all of it is made of: wood, metal, stone, glass, rubber, cloth, ice, paper, powder, coal, straw, rind, pulp, vine core or solid iron.", "metal"),
    ("tint", "Colours the whole picture. A number behind it says how strongly.", "purple 60%"),
    ("size", "Larger or smaller than the picture.", "200%"),
    ("weight", "In kilograms. Otherwise its pixels decide.", "12"),
    ("friction", "0 is ice, 1 is rubber.", "0.5"),
    ("bounce", "0 stays down, 1 comes all the way back.", "0.8"),
    ("unbreakable", "yes or no.", "yes"),
    ("hull", "Keeps water out, so that it floats like a boat. yes or no.", "yes"),
    ("light", "It shines: how far, and which colour. With \"always\" even when it is off.", "150 yellow"),
    ("grip", "Where a hand holds it. With \"aimed\" it points where folk look.", "6 9 aimed"),
    ("sharp", "Cuts what it hits: 1 is a knife, 3 is an axe.", "1.5"),
    ("point", "Stabs: where the tip is, which way it points and how deep it goes.", "30 2 right 20"),
    ("part", "Another item on it: which, where, and weld, hinge, wheel, rope or spring. Two more numbers say which of its own points goes there, or where the rope ends. \"behind\" puts it behind.", "bell 10 4 rope 10 40"),
    ("wheel", "A wheel at this spot: small, wooden, big, huge or an item.", "20 30 big"),
    ("engine", "Drives its wheels when it is used. yes or no.", "yes"),
    ("gun", "Fires bullets, pellets, nails, bolts, rockets, flame, lightning, beam, frost, rail, harpoon, air, throw ITEM or liquid LIQUID.", "throw duck"),
    ("wait", "Seconds between two shots.", "0.2"),
    ("automatic", "Goes on for as long as one holds it. yes or no.", "yes"),
    ("shots", "How many fly out at once.", "3"),
    ("burst", "How many follow each other for one pull.", "3"),
    ("spread", "How far they stray to either side, in degrees.", "4"),
    ("speed", "Of what flies out, in pixels a second. A pistol has 2900.", "1200"),
    ("power", "Of a gun: how much it goes through. A pistol has 170, a rifle 980. Of a bomb: how hard it hits, 330 for a pinecone.", "400"),
    ("push", "How hard its shots push. A pistol has 520.", "900"),
    ("kick", "How hard it kicks back. A pistol has 260.", "300"),
    ("sound", "What a shot sounds like.", "Pop"),
    ("muzzle", "Where the shots come out.", "24 3"),
    ("cases", "Throws out empty shells. yes or no.", "no"),
    ("bomb", "It explodes: fire, cold, implode, sparkle, doom, blackout or splash LIQUID.", "fire"),
    ("fuse", "Seconds from using it to the bang.", "3"),
    ("reach", "How far the bang reaches, in pixels. A pinecone has 135.", "200"),
    ("touchy", "Goes off by itself when it bumps into something this fast. \"no\" for never.", "300"),
    ("holds", "The liquid in it. Without anything else it is a thing that spills it when it breaks.", "milk"),
    ("window", "Where one sees that liquid: left, top, width, height.", "4 6 10 12"),
    ("potion", "What a syringe is filled with.", "zest"),
    ("number", "A number it remembers, with its name and what it starts with: number lives = 3", "3"),
    ("colour", "Which colour and material a letter of the drawing has. With \"glow 50\" at the end it shines.", "red metal"),
];

/// What the letters of a drawing look like if nobody says anything else.
pub fn usual_letter(c: char) -> Option<Paint> {
    let (colour, mat) = match c.to_ascii_lowercase() {
        'r' => (0xd9413f, None),
        'o' => (0xf59038, None),
        'y' => (0xffd84a, None),
        'g' => (0x4a9a3f, None),
        'c' => (0x6fe0e8, None),
        'b' => (0x4a6cb8, None),
        'v' => (0x8f5ad0, None),
        'p' => (0xf07c8c, None),
        'n' => (0x6f4a35, None),
        't' => (0xcf9a58, None),
        'k' => (0x1a1423, None),
        'w' => (0xf4f1e4, None),
        'a' => (0x8b8a93, None),
        's' => (0x9aa1b3, Some(Mat::Metal)),
        'i' => (0xc4e8f4, Some(Mat::Ice)),
        _ => return None,
    };
    // The same in capitals, only darker.
    let colour = if c.is_ascii_uppercase() { dim(colour, 0.66) & 0xff_ffff } else { colour };
    Some(Paint { colour: Some(colour), mat, glow: 0 })
}

/// The picture of a thing, and how its own points have to be moved and stretched to stay where they
/// are on it.
pub struct Drawn {
    pub pic: Sprite,
    pub shift: V2,
    pub size: f32,
}

impl Drawn {
    pub fn at(&self, p: (f32, f32)) -> (f32, f32) {
        ((p.0 - self.shift.x) * self.size, (p.1 - self.shift.y) * self.size)
    }
}

/// The colours a section gives to letters and to other colours.
pub fn paints(s: &Section, notes: &mut Notes) -> (HashMap<char, Paint>, Vec<(u32, Paint)>) {
    let (mut letters, mut swaps) = (HashMap::new(), Vec::new());
    for set in s.sets.iter().filter(|x| x.key.starts_with("colour ")) {
        let paint = match Paint::read(&set.value) {
            Ok(p) => p,
            Err(e) => {
                notes.add(set.line, e);
                continue;
            }
        };
        let which = set.which();
        let mut c = which.chars();
        if let Some(old) = colour(which).filter(|_| which.starts_with('#')) {
            swaps.push((old, paint));
        } else if let (Some(c), None) = (c.next(), c.next()) {
            letters.insert(c, paint);
        } else {
            notes.add(set.line, format!("\"{which}\" has to be a single letter of the drawing, or a colour like #ff8800"));
        }
    }
    (letters, swaps)
}

/// Read a drawing or a picture file, before anything is done to it.
pub fn raw(s: &Section, files: &Files, like: Option<&Sprite>, notes: &mut Notes) -> Option<Sprite> {
    let (letters, swaps) = paints(s, notes);
    let all = s.set("made of").and_then(|m| {
        let found = material(&m.value);
        if found.is_none() {
            notes.add(m.line, format!("There is no material called {}{}", m.value, did_you_mean(&m.value, MATERIALS.iter().map(|m| m.0))));
        }
        found
    });
    let usual = all.unwrap_or(Mat::Wood);
    if !s.rows.is_empty() {
        let w = s.rows.iter().map(|r| r.1.trim_end().chars().count()).max().unwrap_or(0) as i32;
        let h = s.rows.len() as i32;
        if w > LARGEST || h > LARGEST {
            notes.add(s.rows[0].0, format!("This drawing is too large. {LARGEST} pixels is the most"));
            return None;
        }
        let mut pic = Sprite::new(w, h);
        let mut strange = String::new();
        for (y, (line, row)) in s.rows.iter().enumerate() {
            for (x, c) in row.trim_end().chars().enumerate().filter(|c| !matches!(c.1, ' ' | '.')) {
                let known = letters.get(&c).copied();
                let p = match (known, usual_letter(c)) {
                    (Some(p), other) => Paint { colour: p.colour.or(other.and_then(|o| o.colour)), ..p },
                    (None, Some(p)) => p,
                    (None, None) => {
                        if !strange.contains(c) {
                            strange.push(c);
                            notes.add(*line, format!("Nobody said what {c} looks like. Write something like: colour {c} = red"));
                        }
                        Paint { colour: Some(0xd84a9a), mat: None, glow: 0 }
                    }
                };
                pic.put(x as i32, y as i32, lit(p.colour.unwrap_or(0xd84a9a), p.glow), p.mat.unwrap_or(usual));
            }
        }
        return Some(pic);
    }
    let swap = |c: u32, m: Mat| {
        let c24 = c & 0xff_ffff;
        match swaps.iter().rev().find(|x| x.0 == c24) {
            Some((_, p)) => (if p.glow > 0 || p.colour.is_some() { lit(p.colour.unwrap_or(c24), p.glow) } else { c }, p.mat.unwrap_or(m)),
            None => (c, m),
        }
    };
    if let Some(file) = s.set("picture").filter(|p| !p.value.is_empty()) {
        let name = file.value.replace('\\', "/");
        let Some((_, data)) = files.iter().find(|f| f.0.eq_ignore_ascii_case(&name)) else {
            let near = did_you_mean(&name, files.iter().map(|f| f.0.as_str()).filter(|f| f.to_lowercase().ends_with(".png")));
            notes.add(file.line, format!("There is no file called {name} in the folder of this mod{near}"));
            return None;
        };
        let p = match png::decode(data) {
            Ok(p) => p,
            Err(e) => {
                notes.add(file.line, format!("{name} {e}"));
                return None;
            }
        };
        if p.w as i32 > LARGEST || p.h as i32 > LARGEST {
            notes.add(file.line, format!("{name} is {} by {} pixels. {LARGEST} is the most", p.w, p.h));
            return None;
        }
        let mut pic = Sprite::new(p.w as i32, p.h as i32);
        for (i, &c) in p.px.iter().enumerate().filter(|c| c.1 >> 24 >= 128) {
            let (c, m) = swap(c & 0xff_ffff, usual);
            pic.put((i % p.w) as i32, (i / p.w) as i32, c, m);
        }
        return Some(pic);
    }
    let mut pic = like?.clone();
    for y in 0..pic.h {
        for x in 0..pic.w {
            let m = pic.mat_at(x, y);
            if m != Mat::None {
                let (c, m) = swap(pic.get(x, y), all.unwrap_or(m));
                pic.put(x, y, c, m);
            }
        }
    }
    Some(pic)
}

/// The finished picture of a thing.
pub fn drawing(s: &Section, files: &Files, like: Option<&Sprite>, notes: &mut Notes) -> Option<Drawn> {
    let mut pic = raw(s, files, like, notes)?;
    if let Some(t) = s.set("tint") {
        let mut w = Words::of(&t.value);
        match w.take(colour) {
            Some(c) => {
                let k = (w.number().unwrap_or(75.0) / 100.0).clamp(0.0, 1.0);
                // Highlights show the shape, but a dark colour has to stay a dark one.
                let (r, g, b) = rgb(c);
                let shine = ((r as f32 * 0.3 + g as f32 * 0.59 + b as f32 * 0.11) / 128.0).min(1.0) * 1.5;
                for x in pic.col.iter_mut().filter(|x| **x != 0) {
                    let (r, g, b) = rgb(*x);
                    let light = (r as f32 * 0.3 + g as f32 * 0.59 + b as f32 * 0.11) / 255.0;
                    let new = if light < 0.55 { mix(dim(c, 0.25), c, light / 0.55) } else { mix(c, 0xffffff, (light - 0.55) * shine) };
                    *x = lit(mix(*x & 0xff_ffff, new & 0xff_ffff, k), *x >> 24);
                }
            }
            None => notes.add(t.line, format!("There is no colour called {}{}", w.peek(), did_you_mean(w.peek(), COLOURS.iter().map(|c| c.0)))),
        }
    }
    let mut size = 1.0;
    if let Some(z) = s.set("size") {
        match number(&z.value) {
            // 2 and 200% are the same thing.
            Some(x) if x > 0.0 => size = if x >= 10.0 || z.value.contains('%') { x / 100.0 } else { x },
            _ => notes.add(z.line, "The size has to be a number, like 200%"),
        }
    }
    // Loose bits would only fall off at the first knock.
    let (lab, sizes) = solid::pieces(&pic);
    let Some(big) = (0..sizes.len()).max_by_key(|&i| (sizes[i], usize::MAX - i)) else {
        notes.add(s.line, "There is nothing to see in this picture");
        return None;
    };
    if sizes.len() > 1 {
        let rest: u32 = sizes.iter().sum::<u32>() - sizes[big];
        notes.add(s.rows.first().map_or(s.line, |r| r.0), format!("{rest} pixels of the picture don't touch the rest. They are left out"));
    }
    let (cut, x0, y0) = solid::extract(&pic, &lab, big as u16 + 1);
    pic = cut;
    let most = LARGEST as f32 / pic.w.max(pic.h) as f32;
    if size > most {
        notes.add(s.set("size").map_or(s.line, |z| z.line), format!("That is too large. {LARGEST} pixels is the most"));
        size = most;
    }
    if size != 1.0 {
        let (w, h) = (((pic.w as f32 * size).round() as i32).clamp(1, LARGEST), ((pic.h as f32 * size).round() as i32).clamp(1, LARGEST));
        let mut new = Sprite::new(w, h);
        for y in 0..h {
            for x in 0..w {
                let (a, b) = (((x as f32 + 0.5) / size) as i32, ((y as f32 + 0.5) / size) as i32);
                let (a, b) = (a.min(pic.w - 1), b.min(pic.h - 1));
                let m = pic.mat_at(a, b);
                if m != Mat::None {
                    new.put(x, y, pic.get(a, b), m);
                }
            }
        }
        pic = new;
    }
    if pic.count() < 4 {
        notes.add(s.line, "It is too small. A thing needs at least four pixels");
        return None;
    }
    Some(Drawn { pic, shift: v2(x0 as f32, y0 as f32), size })
}

/// A shelf by its name.
pub fn shelf(s: &str) -> Option<Cat> {
    let s = s.to_lowercase();
    Some(match s.as_str() {
        "blades" | "blade" | "bats" | "melee" => Cat::Blades,
        "guns" | "gun" | "firearms" => Cat::Guns,
        "booms" | "boom" | "bombs" | "explosives" => Cat::Booms,
        "machines" | "machine" => Cat::Machines,
        "signals" | "signal" => Cat::Signals,
        "potions" | "potion" => Cat::Potions,
        "blocks" | "block" | "building" => Cat::Blocks,
        "things" | "thing" => Cat::Things,
        "seeds" | "seed" => Cat::Seeds,
        "mods" | "mod" => Cat::Mods,
        "hidden" | "none" | "no" => Cat::Hidden,
        _ => return Cat::SHOWN.into_iter().find(|c| c.name().eq_ignore_ascii_case(&s) && !matches!(c, Cat::Folk | Cat::Liquids)),
    })
}

/// Reads the values of one section, and complains about those that make no sense.
pub struct Sheet<'a> {
    pub s: &'a Section,
    pub notes: &'a mut Notes,
}

impl Sheet<'_> {
    pub fn num(&mut self, key: &str, lo: f32, hi: f32) -> Option<f32> {
        let set = self.s.set(key)?;
        match number(&set.value) {
            Some(x) if x >= lo && x <= hi => Some(x),
            Some(x) => {
                self.notes.add(set.line, format!("{key} has to be from {lo} to {hi}"));
                Some(x.clamp(lo, hi))
            }
            None => {
                self.notes.add(set.line, format!("{key} has to be a number"));
                None
            }
        }
    }
    /// A share, written as 30%, 30 or 0.3.
    pub fn share(&mut self, key: &str, most: f32) -> Option<f32> {
        let set = self.s.set(key)?;
        let x = self.num(key, 0.0, most * 100.0)?;
        Some(if x <= most && !set.value.contains('%') && x < 5.0 { x } else { x / 100.0 })
    }
    pub fn yes(&mut self, key: &str) -> Option<bool> {
        let set = self.s.set(key)?;
        let v = yes(&set.value);
        if v.is_none() {
            self.notes.add(set.line, format!("{key} is either yes or no"));
        }
        v
    }
    pub fn text(&mut self, key: &str, most: usize) -> Option<String> {
        self.s.get(key).filter(|v| !v.is_empty()).map(|v| v.chars().take(most).collect())
    }
    pub fn paint(&mut self, key: &str) -> Option<u32> {
        let set = self.s.set(key)?;
        let c = colour(&set.value);
        if c.is_none() {
            self.notes.add(set.line, format!("There is no colour called {}{}", set.value, did_you_mean(&set.value, COLOURS.iter().map(|c| c.0))));
        }
        c
    }
    /// Complain about lines nobody asked for.
    pub fn strangers(&mut self, known: &[&str], more: &[&str]) {
        for set in &self.s.sets {
            let first = set.key.split(' ').next().unwrap_or("");
            if !known.contains(&set.key.as_str()) && !more.contains(&first) {
                self.notes.add(set.line, format!("I don't know what \"{}\" means here{}", set.raw, did_you_mean(&set.key, known.iter().copied())));
            }
        }
    }
}

/// Two numbers in a row.
pub fn pair(w: &mut Words) -> Option<(f32, f32)> {
    let x = w.number()?;
    w.eat_any(&["x", "by", "to"]);
    Some((x, w.number()?))
}

/// Lines that begin with a spot on the picture, or have one after a name.
pub const SPOTS: [&str; 6] = ["grip", "muzzle", "point", "window", "part", "wheel"];

/// Where in a line its spot is written: the first two numbers next to each other.
fn spot_in(value: &str) -> Option<((f32, f32), std::ops::Range<usize>)> {
    let mut last: Option<(f32, usize, usize)> = None;
    let mut at = 0;
    for word in value.split([' ', ',', '\t']) {
        let range = at..at + word.len();
        at = range.end + 1;
        if word.is_empty() {
            continue;
        }
        match (word.parse::<f32>().ok().filter(|x| x.is_finite()), last) {
            (Some(y), Some((x, a, _))) => return Some(((x, y), a..range.end)),
            (n, _) => last = n.map(|x| (x, range.start, range.end)),
        }
    }
    None
}

pub fn spot(value: &str) -> Option<(f32, f32)> {
    spot_in(value).map(|s| s.0)
}

/// The same line with its spot somewhere else.
pub fn with_spot(value: &str, p: (f32, f32)) -> String {
    match spot_in(value) {
        Some((_, r)) => format!("{}{} {}{}", &value[..r.start], p.0, p.1, &value[r.end..]),
        None => format!("{} {} {}", value.trim(), p.0, p.1).trim().to_string(),
    }
}

/// The name on the shelf for something nobody gave one.
pub fn title_of(key: &str) -> String {
    let words: Vec<String> = key.split(['_', '-']).filter(|w| !w.is_empty()).map(|w| w[..1].to_uppercase() + &w[1..]).collect();
    words.join(" ")
}

/// Another item to take after, with its unharmed picture.
pub struct Model {
    pub item: Item,
    pub pic: Sprite,
}

pub struct Cx<'a> {
    pub names: Names<'a>,
    pub files: &'a Files,
    /// Name of the mod.
    pub from: &'static str,
    pub attic: &'a Attic,
}

/// Make an item from what is written about it. Its key is known already, so others can count on it.
pub fn read(s: &Section, key: &'static str, model: Option<&Model>, cx: &Cx, notes: &mut Notes) -> Option<Item> {
    let known: Vec<&str> = FIELDS.iter().map(|f| f.0).collect();
    let d = drawing(s, cx.files, model.map(|m| &m.pic), notes);
    if d.is_none() && ["picture", "like", "replaces"].iter().all(|k| s.set(k).is_none()) && s.rows.is_empty() {
        notes.add(s.line, "It has no picture. Draw one with | bars |, name a PNG file with \"picture =\", or say what it is \"like =\"");
    }
    let mut sh = Sheet { s, notes };
    sh.strangers(&known, &["colour", "number"]);
    // Without a picture it can't be made, but one still wants to hear about all the other mistakes.
    let lost = d.is_none();
    if lost && model.is_none() && ["like", "replaces"].iter().any(|k| s.set(k).is_some()) {
        return None;
    }
    let d = d.unwrap_or_else(|| {
        let mut pic = Sprite::new(16, 16);
        (0..256).for_each(|i| pic.put(i % 16, i / 16, 0xcf9a58, Mat::Wood));
        Drawn { pic, shift: v2(0.0, 0.0), size: 1.0 }
    });
    let pic = &d.pic;
    let Some(body) = solid::solid(pic) else {
        sh.notes.add(s.line, "Nothing can be made of this picture");
        return None;
    };

    // Whose ways it has, and how much larger it is than that one.
    let old = model.and_then(|m| m.item.extra);
    let mut kin = model.map_or("", |m| m.item.kin());
    let mut fit = model.map_or((1.0, 1.0), |m| {
        let f = m.item.fit();
        (f.0 * pic.w as f32 / m.pic.w.max(1) as f32, f.1 * pic.h as f32 / m.pic.h.max(1) as f32)
    });
    let mut act = model.map_or(Act::Plain, |m| m.item.act);

    if sh.yes("engine") == Some(true) && !matches!(act, Act::Truck) {
        act = Act::Truck;
        kin = "";
        fit = (pic.w as f32 / 150.0, pic.h as f32 / 54.0);
    }

    let point = |sh: &mut Sheet, key: &str| -> Option<(f32, f32)> {
        let set = sh.s.set(key)?;
        let p = pair(&mut Words::of(&set.value));
        if p.is_none() {
            sh.notes.add(set.line, format!("{key} needs two numbers: how far from the left, and how far from the top"));
        }
        p.map(|p| d.at(p))
    };

    // ---- guns
    let mut fill = old.and_then(|e| e.fill);
    if let Some(set) = s.set("gun") {
        let mut w = Words::of(&set.value);
        match gun(&mut w, &cx.names) {
            Ok((g, tank)) => {
                let mut g = g;
                kin = if g.ammo == Ammo::Harpoon { "harpoon" } else { "" };
                fit = (1.0, 1.0);
                g.muzzle = tip(pic);
                act = Act::Gun(g);
                fill = tank.or(fill);
            }
            Err(e) => sh.notes.add(set.line, e),
        }
    }
    if let Act::Gun(g) = &mut act {
        let set = |x: &mut f32, v: Option<f32>| *x = v.unwrap_or(*x);
        set(&mut g.wait, sh.num("wait", 0.0, 60.0).map(|x| x.max(0.016)));
        set(&mut g.spread, sh.num("spread", 0.0, 180.0).map(f32::to_radians));
        set(&mut g.speed, sh.num("speed", 10.0, 200_000.0));
        set(&mut g.energy, sh.num("power", 0.0, 100_000.0));
        set(&mut g.push, sh.num("push", 0.0, 50_000.0));
        set(&mut g.kick, sh.num("kick", 0.0, 100_000.0));
        g.auto = sh.yes("automatic").unwrap_or(g.auto);
        g.case = sh.yes("cases").unwrap_or(g.case);
        g.count = sh.num("shots", 1.0, 40.0).map_or(g.count, |x| x as u32);
        g.burst = sh.num("burst", 1.0, 20.0).map_or(g.burst, |x| x as u8);
        if let Some(set) = s.set("sound") {
            match sound(&set.value) {
                Some(x) => g.sfx = x,
                None => sh.notes.add(set.line, no_sound(&set.value)),
            }
        }
        if let Some(p) = point(&mut sh, "muzzle") {
            g.muzzle = (p.0 / fit.0, p.1 / fit.1);
        }
    }

    // ---- bombs
    if let Some(set) = s.set("bomb") {
        let mut w = Words::of(&set.value);
        let kind = if yes(&set.value) == Some(true) { Ok(Some(Blast::Fire)) } else { blast_kind(&mut w, &cx.names) };
        match kind {
            Ok(Some(kind)) => {
                let usual = match kind {
                    Blast::Cold => (190.0, 120.0),
                    Blast::Pull => (330.0, 560.0),
                    Blast::Sparkle => (100.0, 170.0),
                    Blast::Doom => (900.0, 1500.0),
                    Blast::Splash(_) => (90.0, 240.0),
                    Blast::Dark => (420.0, 0.0),
                    Blast::Fire => (135.0, 330.0),
                };
                act = Act::Bomb(Bomb { kind, fuse: 3.0, radius: usual.0, power: usual.1, touchy: 34.0 });
                (kin, fit) = ("", (1.0, 1.0));
            }
            Ok(None) => sh.notes.add(set.line, format!("I don't know bombs of the kind \"{}\". There are fire, cold, implode, sparkle, doom, blackout and splash LIQUID", set.value)),
            Err(e) => sh.notes.add(set.line, e),
        }
    }
    if let Act::Bomb(b) = &mut act {
        b.fuse = sh.num("fuse", 0.0, 600.0).unwrap_or(b.fuse);
        b.radius = sh.num("reach", 5.0, 1500.0).unwrap_or(b.radius);
        b.power = sh.num("power", 0.0, 3000.0).unwrap_or(b.power);
        if s.get("touchy").and_then(yes) == Some(false) {
            b.touchy = 1e9;
        } else if let Some(v) = sh.num("touchy", 1.0, 100_000.0) {
            b.touchy = v / 12.0;
        }
    }

    // Lines that do nothing for a thing like this.
    const GUN: [&str; 10] = ["wait", "automatic", "shots", "burst", "spread", "speed", "push", "kick", "muzzle", "cases"];
    const BOMB: [&str; 3] = ["fuse", "reach", "touchy"];
    for set in &s.sets {
        let k = set.key.as_str();
        let (gun, bomb) = (matches!(act, Act::Gun(_)), matches!(act, Act::Bomb(_)));
        if (!gun && GUN.contains(&k)) || (!gun && k == "sound") {
            sh.notes.add(set.line, format!("\"{k}\" is only for guns. Say what it fires first, like \"gun = bullets\""));
        } else if !bomb && BOMB.contains(&k) {
            sh.notes.add(set.line, format!("\"{k}\" is only for bombs. Say which kind it is first, like \"bomb = fire\""));
        } else if !gun && !bomb && k == "power" {
            sh.notes.add(set.line, "\"power\" is only for guns and bombs. Write \"gun = bullets\" or \"bomb = fire\" as well");
        }
    }

    // ---- what is in it
    if let Some(set) = s.set("holds") {
        match cx.names.a_liquid(&mut Words::of(&set.value)) {
            Ok(k) => {
                match &mut act {
                    Act::Flask(x) | Act::Tap(x) | Act::Sprinkler(x) => *x = k,
                    Act::Plain => act = Act::Flask(k),
                    Act::Gun(g) if g.ammo == Ammo::Stream => {}
                    _ => sh.notes.add(set.line, "Things like that can't hold any liquid"),
                }
                fill = Some(k);
            }
            Err(e) => sh.notes.add(set.line, e),
        }
    }
    if let Some(set) = s.set("potion") {
        match (brew(&set.value), &mut act) {
            (Some(b), Act::Inject(x) | Act::Pour(x)) => *x = b,
            (Some(_), _) => sh.notes.add(set.line, "Only syringes and cans have a potion in them. Say \"like = shot_zest\" as well"),
            (None, _) => sh.notes.add(set.line, format!("There is no potion called {}{}", set.value, did_you_mean(&set.value, BREWS.iter().map(|b| b.0)))),
        }
    }
    let own_picture = !s.rows.is_empty() || s.get("picture").is_some();
    let mut window = model.filter(|_| !own_picture).and_then(|m| m.item.window()).map(|(x, y, w, h)| {
        let (x, y) = d.at((x as f32, y as f32));
        (x as i32, y as i32, ((w as f32 * d.size) as i32).max(1), ((h as f32 * d.size) as i32).max(1))
    });
    if let Some(set) = s.set("window") {
        let mut w = Words::of(&set.value);
        match (pair(&mut w), pair(&mut w)) {
            (Some(p), Some(q)) => {
                let p = d.at(p);
                window = Some((p.0 as i32, p.1 as i32, ((q.0 * d.size) as i32).clamp(1, LARGEST), ((q.1 * d.size) as i32).clamp(1, LARGEST)));
            }
            _ => sh.notes.add(set.line, "window needs four numbers: left, top, width and height"),
        }
    }

    // ---- edges, tips and handles
    let own = |p: (f32, f32)| (p.0 / fit.0, p.1 / fit.1);
    let mut blade = model.and_then(|m| old.map_or_else(|| catalog::blade(m.item.key), |e| e.blade)).map(|b| Blade { len: b.len * fit.0, ..b });
    if let Some(x) = sh.num("sharp", 0.0, 20.0) {
        blade = match blade {
            Some(b) => Some(Blade { edge: x, ..b }),
            None if x > 0.0 => Some(Blade { tip: own((pic.w as f32, pic.h as f32 * 0.5)), dir: (1.0, 0.0), len: 0.0, edge: x }),
            None => None,
        };
    }
    if let Some(set) = s.set("point") {
        if yes(&set.value) == Some(false) {
            blade = blade.map(|b| Blade { len: 0.0, ..b });
        } else {
            let mut w = Words::of(&set.value);
            match pair(&mut w) {
                Some(p) => {
                    let dir = towards(&mut w).unwrap_or((1.0, 0.0));
                    let len = w.number().unwrap_or(12.0).clamp(1.0, 200.0) * d.size;
                    blade = Some(Blade { tip: own(d.at(p)), dir, len, edge: blade.map_or(0.0, |b| b.edge) });
                    if !w.done() {
                        sh.notes.add(set.line, format!("I don't understand \"{}\" at the end", w.rest()));
                    }
                }
                None => sh.notes.add(set.line, "point needs two numbers, a direction and how deep it goes, like this: 30 2 right 20"),
            }
        }
    }
    let mut grip = model.and_then(|m| old.map_or_else(|| catalog::grip(m.item.key), |e| e.grip));
    if s.get("gun").is_some() {
        // Somewhere below the back half of it.
        let p = nearest(pic, v2(pic.w as f32 * 0.25, pic.h as f32 * 0.8));
        grip = Some((p.x, p.y, true));
    }
    if let Some(set) = s.set("grip") {
        if yes(&set.value) == Some(false) {
            grip = None;
        } else {
            let mut w = Words::of(&set.value);
            match pair(&mut w) {
                Some(p) => {
                    let p = own(d.at(p));
                    let aimed = w.eat_any(&["aimed", "aims", "aim"]) || matches!(act, Act::Gun(_));
                    grip = Some((p.0, p.1, aimed));
                }
                None => sh.notes.add(set.line, "grip needs two numbers: how far from the left, and how far from the top"),
            }
        }
    }

    // ---- weight, touch and light
    let mut heft = model.map_or(1.0, |m| old.map_or_else(|| catalog::heft(m.item.key), |e| e.heft));
    if let Some(kg) = sh.num("weight", 0.05, 2500.0) {
        heft = kg / body.mass.max(1e-3);
    }
    let kg = body.mass * heft;
    if !(0.05..=2500.0).contains(&kg) {
        heft *= kg.clamp(0.05, 2500.0) / kg.max(1e-6);
    }
    let mut light = old.and_then(|e| e.light);
    if let Some(set) = s.set("light") {
        let mut w = Words::of(&set.value);
        if yes(&set.value) == Some(false) {
            light = None;
        } else if let Some(r) = w.number() {
            let c = w.take(colour).unwrap_or(0xffe8c2);
            light = Some(Glow { r: r.clamp(4.0, 800.0), c: glow(c, 1.1), always: w.eat_any(&["always", "steady"]) });
            if !w.done() {
                sh.notes.add(set.line, format!("I don't understand \"{}\" at the end", w.rest()));
            }
        } else {
            sh.notes.add(set.line, "light needs to know how far it shines, and in which colour: light = 150 yellow");
        }
    }

    // ---- what is fastened to it
    let mut parts = old.map_or(vec![], |e| e.parts.clone());
    for p in &mut parts {
        // Those of the other one move along if the picture is larger.
        if let Some(m) = model {
            let k = (pic.w as f32 / m.pic.w.max(1) as f32, pic.h as f32 / m.pic.h.max(1) as f32);
            p.at = (p.at.0 * k.0, p.at.1 * k.1);
            if matches!(p.how, Fix::Rope | Fix::Spring) {
                p.by = p.by.map(|b| (b.0 * k.0, b.1 * k.1));
            }
        }
    }
    let mut mine = Vec::new();
    for set in s.sets.iter().filter(|x| x.key == "part" || x.key == "wheel") {
        let wheel = set.key == "wheel";
        let mut w = Words::of(&set.value);
        match joined(&mut w, wheel, &cx.names) {
            Ok(mut p) => {
                p.at = d.at(p.at);
                if matches!(p.how, Fix::Rope | Fix::Spring) {
                    p.by = p.by.map(|b| d.at(b));
                }
                if p.key == key {
                    sh.notes.add(set.line, "It can't be a part of itself");
                } else {
                    mine.push(p);
                }
            }
            Err(e) => sh.notes.add(set.line, e),
        }
    }
    if !mine.is_empty() {
        parts = mine;
    }
    if parts.len() > 24 {
        sh.notes.add(s.line, "That is too much for one thing. Only the first 24 parts count");
        parts.truncate(24);
    }
    let wheels = parts.iter().any(|p| p.how == Fix::Wheel);

    // ---- what it does by itself
    let mut rd = Reader { names: &cx.names, nums: vec![] };
    let mut rules: Vec<Rule> = Vec::new();
    let mut start = Vec::new();
    for set in s.sets.iter().filter(|x| x.key.starts_with("number ")) {
        match (rd.slot(set.which()), number(&set.value)) {
            (Ok(n), Some(x)) => start.push(Do::Set(n, x)),
            (Ok(_), None) => sh.notes.add(set.line, "It has to start with a number, like this: number lives = 3"),
            (Err(e), _) => sh.notes.add(set.line, e),
        }
    }
    if !start.is_empty() {
        rules.push(Rule { when: When::Spawned, then: start });
    }
    // Names of numbers can be used before the line that sets them.
    for r in &s.rules {
        for (_, t) in &r.steps {
            let mut w = Words::of(t);
            if w.eat_any(&["set", "add", "roll"]) {
                let _ = rd.slot(w.peek());
            }
        }
    }
    for r in &s.rules {
        rules.extend(rd.rule(r, sh.notes));
    }
    if s.rules.is_empty() && rules.is_empty() {
        if let Some(e) = old {
            rules = e.rules.clone();
            rd.nums = e.nums.iter().map(|n| n.to_string()).collect();
        }
    }
    if rules.len() > 64 {
        sh.notes.add(s.line, "That is too much for one thing. Only the first 64 rules count");
        rules.truncate(64);
    }
    let any = |f: &dyn Fn(&Rule) -> bool| rules.iter().any(f);
    let does = |f: &dyn Fn(&Do) -> bool| rules.iter().any(|r| r.then.iter().any(f));
    let switch = any(&|r| matches!(r.when, When::On | When::Off)) || does(&|d| matches!(d, Do::Turn(_) | Do::If(_, Test::On))) || light.is_some_and(|l| !l.always);
    let used = any(&|r| r.when == When::Used);
    // If a rule does the switching, using it must not switch it as well.
    let by_rule = any(&|r| r.when == When::Used && r.then.iter().any(|d| matches!(d, Do::Turn(_))));
    let wire = if does(&|d| matches!(d, Do::Send(_))) {
        Wire::Sends
    } else if any(&|r| r.when == When::Signal) || does(&|d| matches!(d, Do::If(_, Test::Signal))) {
        Wire::State
    } else if switch {
        Wire::Passes
    } else {
        Wire::No
    };
    if matches!(act, Act::Plain | Act::Smart { .. }) && (!rules.is_empty() || switch) {
        act = Act::Smart { knob: if switch && !by_rule { Knob::Switch } else if used { Knob::Push } else { Knob::None }, wire };
    }
    let feels = any(&|r| matches!(r.when, When::Touched(w) if !matches!(w, Whom::Liquid(_))));

    let extra = Extra {
        from: cx.from,
        kin,
        fit,
        blade,
        grip,
        window,
        fill,
        heft,
        proof: sh.yes("unbreakable").unwrap_or_else(|| model.is_some_and(|m| old.map_or(matches!(m.item.key, "girder" | "vat"), |e| e.proof))),
        hull: sh.yes("hull").unwrap_or_else(|| model.is_some_and(|m| old.map_or(matches!(m.item.key, "boat" | "bathtub"), |e| e.hull))),
        fric: sh.num("friction", 0.0, 3.0).or(old.and_then(|e| e.fric)),
        rest: sh.share("bounce", 1.0).or(old.and_then(|e| e.rest)),
        light,
        parts,
        wheels,
        rules,
        nums: rd.nums.iter().map(|n| keep(n)).collect(),
        feels,
        pic: Arc::new(d.pic),
    };
    let cat = match s.set("shelf") {
        Some(set) => shelf(&set.value).unwrap_or_else(|| {
            let all = ["blades", "guns", "booms", "machines", "signals", "potions", "seeds", "blocks", "things", "mods", "hidden"];
            sh.notes.add(set.line, format!("There is no shelf called {}{}", set.value, did_you_mean(&set.value, all)));
            Cat::Mods
        }),
        None => Cat::Mods,
    };
    let short = key.rsplit('/').next().unwrap_or(key);
    let (name, desc) = (sh.text("name", 40).unwrap_or_else(|| title_of(short)), sh.text("about", 200).unwrap_or_default());
    if lost {
        return None;
    }
    Some(Item { key, name: keep(&name), cat, desc: keep(&desc), act, extra: Some(cx.attic.lend(extra)) })
}

/// What a gun fires, with the numbers of the game's own gun that does the same. And what is in its
/// tank, if it has one.
fn gun(w: &mut Words, names: &Names) -> Result<(Gun, Option<u16>), String> {
    let of = |key: &str| {
        catalog::base().iter().find(|i| i.key == key).and_then(|i| match i.act {
            Act::Gun(g) => Some(g),
            _ => None,
        })
    };
    let kinds: [(&[&str], &str); 13] = [
        (&["bullets", "bullet", "yes"], "pistol"),
        (&["pellets", "shot"], "shotgun"),
        (&["nails", "nail"], "nailer"),
        (&["bolts", "bolt", "arrows"], "crossbow"),
        (&["rockets", "rocket"], "cob"),
        (&["flame", "flames", "fire"], "burner"),
        (&["lightning", "electricity"], "eel"),
        (&["beam", "ray", "laser"], "sunbeam"),
        (&["frost", "cold", "ice"], "frostbiter"),
        (&["rail"], "railgun"),
        (&["harpoon", "harpoons"], "harpoon"),
        (&["air", "wind", "puff"], "aircannon"),
        (&["liquid"], "soaker"),
    ];
    let word = w.peek().to_string();
    if w.eat_any(&["throw", "throws", "items"]) {
        let key = names.an_item(w)?;
        let g = of("pinelauncher").ok_or("")?;
        return Ok((Gun { ammo: Ammo::Throw(key), ..g }, None));
    }
    for (all, key) in kinds {
        if w.eat_any(all) {
            let g = of(key).ok_or("")?;
            let tank = if g.ammo == Ammo::Stream && !w.done() { Some(names.a_liquid(w)?) } else { None };
            return if w.done() { Ok((g, tank)) } else { Err(format!("I don't understand \"{}\" at the end", w.rest())) };
        }
    }
    // The way one of the game's guns does it.
    if let Some(g) = w.take(|s| names.item(s)).and_then(of) {
        return Ok((g, None));
    }
    let all = kinds.iter().flat_map(|k| k.0.iter().copied()).chain(["throw"]);
    Err(format!("I don't know guns that fire \"{word}\"{}", did_you_mean(&word, all)))
}

/// The far end of a gun: halfway up the rightmost part of its upper half.
fn tip(s: &Sprite) -> (f32, f32) {
    for x in (0..s.w).rev() {
        let mut ys = (0..s.h).filter(|&y| s.get(x, y) != 0);
        if let Some(a) = ys.next() {
            // Only the topmost piece of that column counts.
            let mut b = a;
            while b + 1 < s.h && s.get(x, b + 1) != 0 {
                b += 1;
            }
            return (x as f32 + 1.0, (a + b) as f32 * 0.5 + 0.5);
        }
    }
    (s.w as f32, s.h as f32 * 0.5)
}

/// The pixel closest to a point.
fn nearest(s: &Sprite, q: V2) -> V2 {
    let all = (0..s.h).flat_map(|y| (0..s.w).map(move |x| (x, y))).filter(|&(x, y)| s.get(x, y) != 0).map(|(x, y)| v2(x as f32 + 0.5, y as f32 + 0.5));
    all.min_by(|a, b| (*a - q).len2().total_cmp(&(*b - q).len2())).unwrap_or(q)
}

/// A direction on a picture.
fn towards(w: &mut Words) -> Option<(f32, f32)> {
    const S: f32 = std::f32::consts::FRAC_1_SQRT_2;
    let all: [(&[&str], (f32, f32)); 9] = [
        (&["up right", "right up"], (S, -S)),
        (&["down right", "right down"], (S, S)),
        (&["up left", "left up"], (-S, -S)),
        (&["down left", "left down"], (-S, S)),
        (&["right", "ahead"], (1.0, 0.0)),
        (&["left", "back"], (-1.0, 0.0)),
        (&["up"], (0.0, -1.0)),
        (&["down"], (0.0, 1.0)),
        (&["around", "all around", "everywhere"], (0.0, 0.0)),
    ];
    all.iter().find(|d| w.eat_any(d.0)).map(|d| d.1)
}

fn joined(w: &mut Words, wheel: bool, names: &Names) -> Result<Joined, String> {
    let mut key = if wheel { "wheel_big" } else { names.an_item(w)? };
    let Some(at) = pair(w) else {
        return Err(if wheel { "wheel needs to know where: how far from the left, and how far from the top" } else { "part needs to know where: part = bell 10 4" }.into());
    };
    let mut p = Joined { key, at, by: None, how: if wheel { Fix::Wheel } else { Fix::Weld }, behind: false };
    while !w.done() {
        if wheel && w.eat("small") {
            key = "wheel_small";
        } else if wheel && w.eat_any(&["wooden", "wood"]) {
            key = "wheel_wood";
        } else if wheel && w.eat("big") {
            key = "wheel_big";
        } else if wheel && w.eat("huge") {
            key = "wheel_huge";
        } else if w.eat_any(&["weld", "welded", "fixed"]) {
            p.how = Fix::Weld;
        } else if w.eat_any(&["hinge", "hinged"]) {
            p.how = Fix::Hinge;
        } else if w.eat("wheel") {
            p.how = Fix::Wheel;
        } else if w.eat("rope") {
            p.how = Fix::Rope;
        } else if w.eat("spring") {
            p.how = Fix::Spring;
        } else if w.eat("behind") {
            p.behind = true;
        } else if w.eat_any(&["in front", "front"]) {
            p.behind = false;
        } else if let Some(by) = pair(w) {
            p.by = Some(by);
        } else if let Some(k) = w.take(|s| names.item(s)).filter(|_| wheel) {
            key = k;
        } else {
            return Err(format!("I don't understand \"{}\" here{}", w.peek(), did_you_mean(w.peek(), ["weld", "hinge", "wheel", "rope", "spring", "behind"])));
        }
    }
    p.key = key;
    Ok(p)
}

/// Five shades of one colour, dark to bright.
pub fn shades(c: u32) -> [u32; 5] {
    [dim(c, 0.42) & 0xff_ffff, dim(c, 0.68) & 0xff_ffff, c & 0xff_ffff, mix(c, 0xffffff, 0.28) & 0xff_ffff, mix(c, 0xffffff, 0.55) & 0xff_ffff]
}
