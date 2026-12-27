//! The tab with everything one can say about a thing, line by line, each with a word of help.

use super::chooser::{self, head, one, words, Choice, Pic};
use super::*;
use crate::game::catalog::Act;
use crate::mods::rules::BREWS;
use crate::mods::{folk, item, liquid, place};

/// Where in its line a chosen word goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum How {
    /// It is all there is.
    All,
    /// Before the numbers.
    Front,
    /// Behind them.
    Back,
}

/// The line the cursor is in.
pub struct Field {
    id: u64,
    at: Option<usize>,
    key: &'static str,
    nth: usize,
    /// What was typed so far for a number that has no line yet.
    text: String,
}

type Fields = &'static [(&'static str, &'static str, &'static str)];
type Group = (&'static str, &'static [&'static str]);

const HEAD: Fields = &[
    ("name", "What the mod is called.", "Banana Pack"),
    ("author", "Who made it.", "Somebody"),
    ("about", "What is in it.", "Bananas that do things."),
    ("version", "Count it up before you pass on a newer one.", "1"),
    ("website", "Where one finds out more.", "example.org"),
];

const MOD: &[Group] = &[("The mod itself", &["name", "author", "about", "version", "website"])];
const ITEM: &[Group] = &[
    ("What it is", &["name", "about", "shelf", "like", "replaces"]),
    ("Looks", &["picture", "made of", "tint", "size", "light"]),
    ("Behaves", &["weight", "friction", "bounce", "unbreakable", "hull"]),
    ("In the hand", &["grip", "sharp", "point"]),
    ("Put together", &["part", "wheel", "engine"]),
    ("Shoots", &["gun", "wait", "automatic", "shots", "burst", "spread", "speed", "power", "push", "kick", "sound", "muzzle", "cases"]),
    ("Explodes", &["bomb", "fuse", "reach", "power", "touchy"]),
    ("Has something in it", &["holds", "window", "potion"]),
    ("Remembers", &["number"]),
];
const LIQUID: &[Group] = &[
    ("What it is", &["name", "about", "like", "replaces"]),
    ("Looks", &["colour", "see-through", "glow"]),
    ("Flows", &["thick", "weight", "sticky", "wobbly", "bounce"]),
    ("Does", &["does", "heat", "dries"]),
    ("Turns solid", &["hardens after", "hardens below", "into"]),
];
const FOLK: &[Group] = &[
    ("Who they are", &["name", "about", "like", "alive"]),
    ("Looks", &["skin", "limbs", "inside", "juice", "pattern", "face", "wide", "tall", "picture"]),
    ("Can take", &["tough", "juicy", "leaks", "weight", "friction", "burns", "voice"]),
];
const PLACE: &[Group] = &[
    ("What it is", &["name", "about"]),
    ("World", &["size", "start", "sky", "horizon", "light", "weather", "sound", "echo", "temperature", "clear water", "gravity"]),
    ("Ground", &["walls", "ground", "block", "shape", "pool", "smooth", "tile size"]),
    ("Furniture", &["thing", "decor", "picture", "lamp", "room", "furniture"]),
    ("In the air", &["steam", "smoke", "sparks", "drips", "bubbles", "flame", "waterfall"]),
];

/// Left to the picture tab.
#[cfg(test)]
pub const ELSEWHERE: [&str; 2] = ["colour", "tile"];

pub fn groups(kind: Option<Kind>) -> &'static [Group] {
    match kind {
        None => MOD,
        Some(Kind::Item) => ITEM,
        Some(Kind::Liquid) => LIQUID,
        Some(Kind::Folk) => FOLK,
        Some(Kind::Place) => PLACE,
    }
}

pub fn fields(kind: Option<Kind>) -> Fields {
    match kind {
        None => HEAD,
        Some(Kind::Item) => item::FIELDS,
        Some(Kind::Liquid) => liquid::FIELDS,
        Some(Kind::Folk) => folk::FIELDS,
        Some(Kind::Place) => place::FIELDS,
    }
}

pub const AIR: [&str; 7] = ["steam", "smoke", "sparks", "drips", "bubbles", "flame", "waterfall"];

/// Can there be several lines like this?
pub fn many(kind: Option<Kind>, key: &str) -> bool {
    match kind {
        Some(Kind::Item) => ["part", "wheel", "number"].contains(&key),
        Some(Kind::Place) => ["ground", "block", "shape", "pool", "lamp", "room", "thing", "decor", "picture"].contains(&key) || AIR.contains(&key),
        _ => false,
    }
}

/// Is there a list for it, and where does what one picks from it go?
pub fn listed(kind: Option<Kind>, key: &str) -> Option<How> {
    use How::*;
    Some(match (kind?, key) {
        (_, "like" | "replaces" | "into" | "holds" | "potion" | "does" | "shelf" | "made of" | "gun" | "bomb" | "sound" | "sky" | "walls" | "furniture") => All,
        (Kind::Liquid, "colour") | (Kind::Folk, "skin" | "limbs" | "inside" | "juice" | "pattern" | "picture") | (Kind::Item, "picture") => All,
        (_, "part" | "tint" | "weather" | "thing" | "decor" | "picture") => Front,
        (_, "wheel" | "light" | "ground" | "block" | "shape" | "pool" | "lamp" | "room") => Back,
        (Kind::Place, k) if AIR.contains(&k) => Back,
        _ => return None,
    })
}

pub const SHELVES: &[(&str, &str)] = &[
    ("blades", "Sharp things, blunt things, and drills."),
    ("guns", "Whatever fires something."),
    ("booms", "Whatever goes off."),
    ("machines", "Motors, saws, pumps and so on."),
    ("signals", "Buttons, wires and lamps."),
    ("potions", "Syringes and cans."),
    ("blocks", "To build with."),
    ("things", "Everything else."),
    ("seeds", "Whatever grows."),
    ("mods", "A shelf only for things from mods."),
    ("hidden", "Not on any shelf. For parts of other things, and for what they throw."),
];
pub const GUNS: &[(&str, &str)] = &[
    ("bullets", "Fast and straight."),
    ("pellets", "Many small ones at once."),
    ("nails", "They stay where they hit, and fasten things."),
    ("bolts", "Slower, and they stick out."),
    ("rockets", "They explode where they arrive."),
    ("flame", "Sets fire to what is in front of it."),
    ("lightning", "Jumps to whatever is near."),
    ("beam", "Burns through things."),
    ("frost", "Freezes what is in front of it."),
    ("rail", "Goes through nearly everything."),
    ("harpoon", "On a rope that pulls."),
    ("air", "Blows things away."),
];
pub const BOMBS: &[(&str, &str)] = &[
    ("fire", "A usual explosion."),
    ("cold", "Freezes everything around it."),
    ("implode", "Pulls everything in."),
    ("sparkle", "Fireworks."),
    ("doom", "Far too much of everything."),
    ("blackout", "Nothing breaks, but all machines stop."),
];
pub const WEATHERS: &[(&str, &str)] = &[
    ("snow", "Flakes, inside too if there is no roof."),
    ("rain", "Makes everything wet to look at."),
    ("leaves", "Blown along by the wind."),
    ("dust", "Little motes that hang in the light."),
    ("fireflies", "For warm evenings."),
    ("embers", "For places with a lot of fire."),
    ("none", "Clear skies."),
];
pub const PATTERNS: &[(&str, &str)] = &[
    ("ribs", "Like a pumpkin."),
    ("stripes", "Like a melon."),
    ("bumps", "Like a cucumber."),
    ("smooth", "Like a butternut."),
    ("fibre", "Like a luffa."),
    ("shell", "Like a calabash."),
    ("stitched", "Like a dummy."),
];
pub const WALLS: &[(&str, &str)] = &[
    ("bricks", ""),
    ("boards", ""),
    ("planks", ""),
    ("paper", ""),
    ("dots", ""),
    ("flowers", ""),
    ("diamonds", ""),
    ("tiles", ""),
    ("plaster", ""),
    ("plates", ""),
    ("wavy", ""),
    ("rough", ""),
    ("stones", ""),
    ("glyphs", ""),
    ("panels", ""),
    ("plain", ""),
];
pub const WHEELS: &[(&str, &str)] = &[("small", "For carts."), ("wooden", "With spokes."), ("big", "For trucks."), ("huge", "For tractors.")];

/// Only what the game itself has.
fn of_the_game(all: Vec<Choice>) -> Vec<Choice> {
    let mut mine = false;
    all.into_iter()
        .filter(|c| {
            if c.value.is_empty() {
                mine = c.name == "In this mod" || c.name == "From other mods";
            }
            !mine
        })
        .collect()
}

/// Names of liquids behind a word: `splash milk`.
fn behind(word: &str, title: &str, all: Vec<Choice>) -> Vec<Choice> {
    let more = all.into_iter().filter(|c| !c.value.is_empty()).map(|c| Choice { value: format!("{word} {}", c.value), name: format!("{} {}", title_of(word), c.name), ..c });
    std::iter::once(head(title)).chain(more).collect()
}

enum Sort {
    Line,
    /// Yes or no, and what it is if nobody says anything.
    Switch(bool),
    /// A number that has no name yet.
    New,
}

struct Row {
    key: &'static str,
    nth: usize,
    label: String,
    help: &'static str,
    example: &'static str,
    value: String,
    /// There is such a line already.
    real: bool,
    sort: Sort,
    wrong: Vec<String>,
}

enum Part {
    Head(&'static str),
    Row(Row),
    Bad(Vec<String>),
    /// A file, and how large it is.
    File(String, usize),
}

impl Part {
    fn tall(&self) -> i32 {
        match self {
            Part::Head(_) => 17,
            Part::Row(r) => 18 + if r.wrong.is_empty() { 0 } else { r.wrong.len() as i32 * font::LINE + 3 },
            Part::Bad(l) => l.len() as i32 * font::LINE + 7,
            Part::File(..) => 14,
        }
    }
}

enum Then {
    Write(&'static str, usize, Option<String>),
    List(&'static str, usize),
    Cut(String),
}

impl Workshop {
    /// Is this one of the lines that go by that name?
    fn is(set: &Set, key: &str) -> bool {
        set.key == key || (key == "number" && set.key.starts_with("number "))
    }

    /// The how manieth line of a kind.
    pub(super) fn nth(&self, key: &str, nth: usize) -> Option<&Set> {
        let sets = match self.at {
            None => &self.page.head,
            Some(i) => &self.page.sections.get(i)?.sets,
        };
        if many(self.kind(), key) {
            sets.iter().filter(|s| Self::is(s, key)).nth(nth)
        } else {
            sets.iter().rev().find(|s| s.key == key)
        }
    }

    /// Write a line, whether there is one already or not. None takes it out.
    pub(super) fn enter(&mut self, m: &mut Mod, key: &str, nth: usize, v: Option<&str>) {
        let at = self.at;
        let line = self.nth(key, nth).map(|s| s.line);
        let more = many(self.kind(), key);
        let what = uid(key) ^ nid("line", nth) ^ nid("section", at.map_or(0, |i| i + 1));
        self.change(m, what, |m| match (line, v) {
            (Some(n), v) => m.doc.put(n, v),
            (None, Some(v)) => match at {
                Some(i) if more => {
                    m.doc.more(i, key, v);
                }
                _ => m.doc.set(at, key, Some(v)),
            },
            (None, None) => {}
        });
    }

    /// The cursor has left a line. Nobody needs an empty one, and a new number gets its line now.
    pub(super) fn leave(&mut self, m: &mut Mod) {
        let Some(f) = self.field.take() else { return };
        let here = std::mem::replace(&mut self.at, f.at);
        let typed = f.text.trim();
        if !typed.is_empty() {
            let (name, value) = typed.split_once([' ', '=']).unwrap_or((typed, "0"));
            let (name, value) = (key_of(name), value.trim_matches([' ', '=']).to_string());
            if let (Some(i), false) = (f.at, name.is_empty()) {
                self.change(m, 0, |m| {
                    m.doc.more(i, &format!("number {name}"), if value.is_empty() { "0" } else { &value });
                });
            }
        } else if self.nth(f.key, f.nth).is_some_and(|s| s.value.trim().is_empty()) {
            self.enter(m, f.key, f.nth, None);
        }
        self.at = here.filter(|&i| i < self.page.sections.len());
    }

    /// Has the cursor gone somewhere else?
    pub(super) fn left_line(&self, ui: &Ui) -> bool {
        self.field.as_ref().is_some_and(|f| f.id != ui.focus)
    }

    /// Where new things go, as long as nobody says where: the middle of a picture, or where one starts
    /// in a place.
    pub(super) fn here(&self) -> (i32, i32) {
        let Some((i, s)) = self.at.and_then(|i| Some((i, self.page.sections.get(i)?))) else { return (0, 0) };
        if s.kind != Kind::Place {
            let (w, h) = match self.look.raws.get(i).and_then(|r| r.as_deref()) {
                Some(p) if s.rows.is_empty() => (p.w, p.h),
                _ => (s.rows.iter().map(|r| r.1.trim_end().chars().count()).max().unwrap_or(0) as i32, s.rows.len() as i32),
            };
            return (w / 2, h / 2);
        }
        if let Some(p) = s.get("start").and_then(item::spot) {
            return (p.0 as i32, p.1 as i32);
        }
        let n = s.get("tile size").and_then(number).unwrap_or(32.0);
        let find = |c: char| s.rows.iter().enumerate().find_map(|(y, r)| Some((r.1.chars().position(|x| x == c)?, y)));
        find('@').map_or((400, 400), |(x, y)| (((x as f32 + 0.5) * n) as i32, ((y + 1) as f32 * n) as i32))
    }

    /// The numbers a new line begins with, or ends with.
    fn blank(&self, key: &str) -> String {
        let (x, y) = self.here();
        match key {
            "light" if self.kind() == Some(Kind::Place) => "80%".into(),
            "light" => "150".into(),
            "tint" => "60%".into(),
            "weather" => "40% 20".into(),
            "part" => format!("{x} {y} weld"),
            "wheel" => format!("{x} {}", y * 2),
            "lamp" => format!("{x} {} 200", y - 100),
            "pool" => format!("{x} {} 300 100", y + 8),
            "block" => format!("{x} {} 200 32", y - 120),
            "room" => format!("{} {} 400 200", x - 200, y - 200),
            "shape" => format!("{x} {y}, {} {y}, {} {}", x + 200, x + 100, y - 120),
            "ground" => format!("0 {y}, 2000 {y}, 4000 {y}"),
            k if AIR.contains(&k) => format!("{x} {y} 6"),
            _ => format!("{x} {y}"),
        }
    }

    /// Put what was picked from a list where it belongs, and leave the rest of the line alone.
    pub(super) fn fill(&mut self, m: &mut Mod, key: &str, nth: usize, how: How, v: &str) {
        let old = self.nth(key, nth).map_or(String::new(), |s| s.value.clone());
        let all: Vec<&str> = old.split_whitespace().collect();
        let is_number = |w: &str| number(w.trim_end_matches(',')).is_some();
        let new = match how {
            How::All => v.to_string(),
            How::Front => match all.iter().position(|w| is_number(w)) {
                Some(i) => format!("{v} {}", all[i..].join(" ")),
                None => format!("{v} {}", self.blank(key)),
            },
            How::Back => match all.iter().take_while(|w| is_number(w)).count() {
                0 => format!("{} {v}", self.blank(key)),
                n => format!("{} {v}", all[..n].join(" ").trim_end_matches(',')),
            },
        };
        self.enter(m, key, nth, Some(&new));
        self.stale = 1e-6;
    }

    /// Everything one could write into this line.
    pub(super) fn list_for(&self, m: &Mod, key: &str) -> Vec<Choice> {
        let own = Own { id: &m.id, page: &self.page, look: &self.look };
        let me = self.at;
        let files = |ext: &str| -> Vec<Choice> {
            let all = m.files.iter().filter(|f| f.0.to_lowercase().ends_with(ext));
            all.map(|f| one(&f.0, &f.0, "", Pic::None)).collect()
        };
        match (self.kind(), key) {
            (Some(Kind::Liquid), "like") => chooser::liquids(own, me),
            (Some(Kind::Liquid), "replaces") => of_the_game(chooser::liquids(own, me)),
            (Some(Kind::Folk), "like") => chooser::folk(own, me),
            (_, "like") => chooser::items(own, me, false),
            (_, "replaces") => of_the_game(chooser::items(own, me, false)),
            (_, "part") => chooser::items(own, me, false),
            (_, "into") => chooser::items(own, None, false),
            (_, "thing") => chooser::items(own, None, true),
            (_, "holds" | "pool") => chooser::liquids(own, None),
            (_, "shelf") => words(SHELVES),
            (_, "made of") => chooser::materials(),
            (_, "wheel") => words(WHEELS).into_iter().chain(chooser::items(own, me, false)).collect(),
            (_, "gun") => {
                let mut v = words(GUNS);
                v.extend(behind("liquid", "Sprays a liquid", chooser::liquids(own, None)));
                v.extend(behind("throw", "Throws something", chooser::items(own, me, false)));
                v
            }
            (_, "bomb") => words(BOMBS).into_iter().chain(behind("splash", "Full of a liquid", chooser::liquids(own, None))).collect(),
            (_, "potion" | "does") => {
                // Some of them have two names.
                let first = |n: usize| !BREWS[..n].iter().any(|b| b.1 == BREWS[n].1);
                (0..BREWS.len()).filter(|&n| first(n)).map(|n| one(BREWS[n].0, &title_of(BREWS[n].0), BREWS[n].2, Pic::None)).collect()
            }
            (Some(Kind::Place), "sound") => chooser::sounds(false, true),
            (_, "sound") => chooser::sounds(true, false),
            (_, "sky") => chooser::skies(),
            (_, "walls") => std::iter::once(one("none", "None", "", Pic::None)).chain(chooser::grounds()).collect(),
            (_, "ground" | "block" | "shape") => chooser::grounds(),
            (_, "decor") => chooser::decors(),
            (_, "weather") => words(WEATHERS),
            (_, "pattern") => words(PATTERNS),
            (_, "room") => chooser::walls(),
            (_, "picture") => files(".png"),
            (_, "furniture") => files(".sqsh"),
            _ => chooser::colours(),
        }
    }

    /// Everything on the page, from top to bottom.
    fn parts(&self, m: &Mod, wide: i32) -> Vec<Part> {
        let kind = self.kind();
        let sec = self.at.and_then(|i| self.page.sections.get(i));
        let sets: &[Set] = sec.map_or(&self.page.head, |s| &s.sets);
        let act = self.at.and_then(|i| self.look.acts.get(i).copied().flatten());
        let has = |k: &str| sets.iter().any(|s| Self::is(s, k));
        let gun = matches!(act, Some(Act::Gun(_))) || has("gun");
        let bomb = matches!(act, Some(Act::Bomb(_))) || has("bomb");
        let full = has("holds") || matches!(act, Some(Act::Flask(_) | Act::Tap(_) | Act::Sprinkler(_)));
        let brewed = matches!(act, Some(Act::Inject(_) | Act::Pour(_)));
        let mut v = Vec::new();
        // Whatever is wrong with none of the lines below.
        let shown = |line: usize| sets.iter().any(|s| s.line == line);
        for p in self.trouble(self.at).filter(|p| p.line == 0 || !shown(p.line - 1)) {
            v.push(Part::Bad(font::wrap(&p.text, wide + 60)));
        }
        for (group, keys) in groups(kind) {
            v.push(Part::Head(group));
            for &key in *keys {
                let there = match (*group, key) {
                    ("Shoots", "gun") | ("Explodes", "bomb") => true,
                    ("Shoots", "power") => gun || (has(key) && !bomb),
                    ("Explodes", "power") => bomb && !gun,
                    ("Shoots", _) => gun || has(key),
                    ("Explodes", _) => bomb || has(key),
                    (_, "window") => full || has(key),
                    (_, "potion") => brewed || has(key),
                    _ => true,
                };
                if !there {
                    continue;
                }
                let help = fields(kind).iter().find(|f| f.0 == key || (f.0 == "steam" && AIR.contains(&key)));
                let &(_, help, example) = help.unwrap_or(&(key, "", ""));
                let row = |nth: usize, set: Option<&Set>| Row {
                    key,
                    nth,
                    label: match set {
                        Some(s) if key == "number" => s.which().to_string(),
                        _ => title_of(key),
                    },
                    help,
                    example: if key == "number" && set.is_none() { "lives 3" } else { example },
                    value: set.map_or(String::new(), |s| s.value.clone()),
                    real: set.is_some(),
                    sort: match (kind, key) {
                        (_, "unbreakable" | "hull" | "engine" | "sticky" | "smooth") => Sort::Switch(false),
                        (_, "alive") => Sort::Switch(true),
                        (_, "automatic") => Sort::Switch(matches!(act, Some(Act::Gun(g)) if g.auto)),
                        (_, "cases") => Sort::Switch(matches!(act, Some(Act::Gun(g)) if g.case)),
                        (_, "number") if set.is_none() => Sort::New,
                        _ => Sort::Line,
                    },
                    wrong: set.and_then(|s| self.wrong(s.line)).map_or(vec![], |t| font::wrap(t, wide)),
                };
                if many(kind, key) {
                    let all: Vec<&Set> = sets.iter().filter(|s| Self::is(s, key)).collect();
                    v.extend(all.iter().enumerate().map(|(i, s)| Part::Row(row(i, Some(s)))));
                    v.push(Part::Row(row(all.len(), None)));
                } else {
                    v.push(Part::Row(row(0, sets.iter().rev().find(|s| s.key == key))));
                }
            }
        }
        if kind.is_none() && !m.files.is_empty() {
            v.push(Part::Head("Its files"));
            v.extend(m.files.iter().map(|f| Part::File(f.0.clone(), f.1.len())));
        }
        v
    }

    pub(super) fn details(&mut self, ui: &mut Ui, s: &mut Shared, n: usize, r: Rect) {
        let label = if r.w > 380 { 84 } else { 66 };
        let wide = r.w - label - 40;
        let parts = self.parts(&s.mods[n], wide);
        ui.c.soft(r, alpha(0x1c1428, 150));
        let area = rect(r.x + 5, r.y + 2, r.w - 6, r.h - 4);
        let tall = parts.iter().map(Part::tall).sum::<i32>() + 4;
        let mut down = self.down;
        let roll = ui.roll(area, tall, &mut down);
        let mut y = area.y - down;
        let mut then = None;
        for p in &parts {
            let h = p.tall();
            let away = y + h < area.y || y > area.y + area.h;
            match p {
                Part::Head(t) if !away => {
                    ui.c.label(area.x, y + 5, t, solid(0xffc070));
                    ui.c.rect(rect(area.x + font::width(t) + 5, y + 9, (area.w - font::width(t) - 14).max(0), 1), alpha(0xffc070, 60));
                }
                Part::Bad(lines) if !away => {
                    ui.c.soft(rect(area.x, y + 1, area.w - 8, h - 3), solid(0x5a2030));
                    for (i, l) in lines.iter().enumerate() {
                        ui.c.text(area.x + 5, y + 3 + i as i32 * font::LINE, l, solid(0xffc8b8));
                    }
                }
                Part::File(name, size) if !away => {
                    ui.c.text(area.x + 4, y + 3, &cut(name, area.w - 90), TEXT);
                    let kb = format!("{} kB", size.div_ceil(1024));
                    ui.c.text(area.x + area.w - 26 - font::width(&kb), y + 3, &kb, DIM);
                    if ui.mini(uid(name), rect(area.x + area.w - 22, y, 14, 13), Icon::Trash, ("Take it out", "Nothing can use it any more then. Undo brings it back.")) {
                        then = Some(Then::Cut(name.clone()));
                    }
                }
                Part::Row(row) => {
                    let id = uid(row.key) ^ nid("row", row.nth) ^ nid("of", self.at.map_or(0, |i| i + 1));
                    // The one with the cursor has to notice clicks somewhere else, seen or not.
                    if !away || ui.focus == id {
                        if let Some(t) = self.row(ui, row, id, rect(area.x, y, area.w - 7, h), label) {
                            then = Some(t);
                        }
                    }
                }
                _ => {}
            }
            y += h;
        }
        ui.unroll(uid("details bar"), roll, &mut down);
        self.down = down;
        let m = &mut s.mods[n];
        match then {
            Some(Then::Write(key, nth, v)) => self.enter(m, key, nth, v.as_deref()),
            Some(Then::List(key, nth)) => {
                let all = self.list_for(m, key);
                let title = format!("Choose: {}", title_of(key).to_lowercase());
                let how = listed(self.kind(), key).unwrap_or(How::All);
                self.list = Some((Want::Line(key.to_string(), nth, how), Chooser::new(ui, &title, all)));
            }
            Some(Then::Cut(name)) => self.change(m, 0, |m| {
                Arc::make_mut(&mut m.files).retain(|f| f.0 != name);
            }),
            None => {}
        }
    }

    /// One line with its name, what is in it, and ways to choose or to take it out.
    fn row(&mut self, ui: &mut Ui, row: &Row, id: u64, r: Rect, label: i32) -> Option<Then> {
        let mut then = None;
        let name = rect(r.x, r.y, label - 4, 17);
        ui.c.text(name.x + 3, name.y + 5, &cut(&row.label, name.w - 3), if row.real { TEXT } else { DIM });
        if ui.area(name) {
            ui.say(&row.label, row.help, "", name);
            if item::SPOTS.contains(&row.key) && self.kind() == Some(Kind::Item) {
                ui.note("Easier with the pin in the Picture tab");
            } else if !row.example.is_empty() && !matches!(row.sort, Sort::Switch(_)) {
                ui.note(&format!("Like this: {}", cut(row.example, 150)));
            }
        }
        let x = r.x + label;
        if let Sort::Switch(usual) = row.sort {
            let on = yes(&row.value).unwrap_or(usual);
            let new = ui.switch(id, x, r.y + 3, on);
            if new != on {
                ui.sounds.push(Sfx::Tap);
                then = Some(Then::Write(row.key, row.nth, Some(if new { "yes" } else { "no" }.to_string())));
            }
        } else {
            let line = rect(x, r.y + 1, r.w - label - 17, 15);
            let fresh = matches!(row.sort, Sort::New);
            let mut v = match &self.field {
                Some(f) if fresh && f.id == id => f.text.clone(),
                _ => row.value.clone(),
            };
            let new = ui.line(id, line, &mut v, row.example, !row.wrong.is_empty());
            if ui.focus == id {
                if self.field.as_ref().is_none_or(|f| f.id != id) {
                    self.field = Some(Field { id, at: self.at, key: row.key, nth: row.nth, text: String::new() });
                }
                if ui.enter {
                    ui.enter = false;
                    ui.focus = 0;
                }
            }
            if new && fresh {
                if let Some(f) = &mut self.field {
                    f.text = v;
                }
            } else if new {
                then = Some(Then::Write(row.key, row.nth, Some(v)));
            }
            let side = rect(r.x + r.w - 15, r.y + 1, 15, 15);
            if listed(self.kind(), row.key).is_some() {
                if ui.mini(id ^ 1, side, Icon::Dots, ("Choose from a list", "")) {
                    then = Some(Then::List(row.key, row.nth));
                }
            } else if row.real && many(self.kind(), row.key) && ui.mini(id ^ 2, side, Icon::Trash, ("Take this line out", "")) {
                then = Some(Then::Write(row.key, row.nth, None));
            }
        }
        for (i, l) in row.wrong.iter().enumerate() {
            ui.c.text(x + 2, r.y + 18 + i as i32 * font::LINE, l, solid(0xff9a88));
        }
        then
    }
}
