//! Lists to pick something from: items, colours, sounds, things a rule can do and so on.

use super::easel::ground;
use crate::app::icons::Icon;
use crate::app::ui::*;
use crate::audio::Sfx;
use crate::game::catalog::{self, Act, Cat};
use crate::game::liquid;
use crate::gfx::canvas::*;
use crate::gfx::font;
use crate::gfx::pix::{Mat, Sprite};
use crate::gfx::terrain::Skin;
use crate::mods::item::title_of;
use crate::mods::place::{air_pic, decor_pic, wall_pic, DECOR, SKIES};
use crate::mods::rules::{ACTIONS, EVENTS, TESTS};
use crate::mods::text::{material_name, Kind, Page, COLOURS, MATERIALS};
use crate::mods::Look;
use std::sync::Arc;

/// What one sees next to a name. Pictures of the game's own things get painted when they are shown.
#[derive(Clone)]
pub enum Pic {
    None,
    Item(u16),
    Own(Arc<Sprite>),
    Colour(u32),
    Ground(Skin),
    Decor(usize),
    /// Can be listened to.
    Sound(Sfx),
}

#[derive(Clone)]
pub struct Choice {
    /// What gets written down. Nothing for a heading.
    pub value: String,
    pub name: String,
    pub note: String,
    pub pic: Pic,
}

pub fn head(name: &str) -> Choice {
    Choice { value: String::new(), name: name.into(), note: String::new(), pic: Pic::None }
}

pub fn one(value: &str, name: &str, note: &str, pic: Pic) -> Choice {
    Choice { value: value.into(), name: name.into(), note: note.into(), pic }
}

/// Plain words, with a line about each.
pub fn words(all: &[(&str, &str)]) -> Vec<Choice> {
    all.iter().map(|(v, note)| one(v, v, note, Pic::None)).collect()
}

/// What became of the list this frame.
pub enum Answer {
    Nothing,
    Shut,
    Take(String),
}

pub struct Chooser {
    title: String,
    query: String,
    scroll: i32,
    all: Vec<Choice>,
}

const SEARCH: u64 = uid("chooser search");

impl Chooser {
    pub fn new(ui: &mut Ui, title: &str, all: Vec<Choice>) -> Chooser {
        ui.focus = SEARCH;
        ui.caret = 0;
        ui.sounds.push(Sfx::Open);
        Chooser { title: title.into(), query: String::new(), scroll: 0, all }
    }

    pub fn show(&mut self, ui: &mut Ui) -> Answer {
        ui.c.rect(rect(0, 0, ui.c.w, ui.c.h), alpha(0x140c1c, 130));
        ui.over = true;
        let wide = self.all.iter().any(|c| !c.note.is_empty());
        let (w, h) = ((ui.c.w - 20).min(if wide { 400 } else { 396 }), (ui.c.h - 14).min(300));
        let r = rect((ui.c.w - w) / 2, (ui.c.h - h) / 2, w, h);
        let inner = ui.sheet(r, &self.title);
        let mut done = Answer::Nothing;
        if ui.mini(uid("chooser cross"), rect(r.x + r.w - 17, r.y + 3, 14, 13), Icon::Close, ("Never mind", "")) {
            done = Answer::Shut;
        }
        if ui.line(SEARCH, rect(inner.x, inner.y, inner.w, 15), &mut self.query, "Search", false) {
            self.scroll = 0;
        }
        let q = self.query.trim().to_lowercase();
        let hit = |c: &Choice| !c.value.is_empty() && [&c.name, &c.value, &c.note].iter().any(|t| t.to_lowercase().contains(&q));
        let mut list: Vec<&Choice> = self.all.iter().filter(|c| q.is_empty() || hit(c)).collect();
        if !q.is_empty() {
            list.sort_by_key(|c| (!c.name.to_lowercase().starts_with(&q), !c.name.to_lowercase().contains(&q)));
        }
        if ui.enter && !q.is_empty() {
            if let Some(c) = list.first() {
                done = Answer::Take(c.value.clone());
            }
        }

        let area = rect(inner.x, inner.y + 19, inner.w, inner.h - 19);
        let (cols, ch) = if wide { (1, 23) } else { ((area.w / 122).max(1), 19) };
        let cw = (area.w - 6) / cols;
        let (mut n, mut y) = (0, 0);
        let mut spots = Vec::with_capacity(list.len());
        for c in &list {
            if c.value.is_empty() {
                y += if n > 0 { ch } else { 0 };
                n = 0;
                spots.push((0, y));
                y += 15;
            } else {
                spots.push((n * cw, y));
                n += 1;
                if n == cols {
                    n = 0;
                    y += ch;
                }
            }
        }
        y += if n > 0 { ch } else { 0 };
        let roll = ui.roll(area, y, &mut self.scroll);
        for (i, (c, (x, y))) in list.iter().zip(spots).enumerate() {
            let r = rect(area.x + x, area.y + y - self.scroll, cw - 2, ch - 1);
            if r.y + r.h < area.y || r.y > area.y + area.h {
                continue;
            }
            if c.value.is_empty() {
                ui.c.label(r.x + 2, r.y + 4, &c.name, solid(0xffc070));
                continue;
            }
            let id = nid("choice", i);
            // Sounds can be tried out without taking them.
            let ear = rect(r.x, r.y, 18, r.h);
            let listen = matches!(c.pic, Pic::Sound(_)) && ui.area(ear);
            if listen {
                if let (true, Pic::Sound(s)) = (ui.press(id, ear), &c.pic) {
                    ui.sounds.push(*s);
                }
            } else if ui.press(id, r) {
                ui.sounds.push(Sfx::Tap);
                done = Answer::Take(c.value.clone());
            }
            let on = ui.hover(id, r);
            ui.c.soft(r, solid(if on && !listen { 0x614682 } else { 0x3a2a50 }));
            let b = rect(r.x + 2, r.y + 1, 17, r.h - 2);
            let has = draw_pic(ui, &c.pic, b, listen);
            let x = r.x + if has { 22 } else { 5 };
            let room = r.x + r.w - x - 3;
            if wide {
                ui.c.text(x, r.y + 2, &cut(&c.name, room), TEXT);
                ui.c.text(x, r.y + 12, &cut(&c.note, room), DIM);
                if on && font::width(&c.note) > room {
                    ui.say(&c.name, &c.note, "", r);
                }
            } else {
                ui.c.text(x, r.y + 5, &cut(&c.name, room), TEXT);
            }
        }
        if list.is_empty() {
            ui.c.text(area.x + 4, area.y + 6, "Nothing like that here.", DIM);
        }
        ui.unroll(uid("chooser bar"), roll, &mut self.scroll);
        done
    }
}

/// Draw it into a box. False if there is nothing to see.
fn draw_pic(ui: &mut Ui, p: &Pic, b: Rect, lit: bool) -> bool {
    match p {
        Pic::None => return false,
        Pic::Item(i) => ui.c.sprite_in(catalog::picture(*i), b, 255),
        Pic::Own(s) => ui.c.sprite_in(s, b, 255),
        Pic::Colour(c) => {
            ui.c.soft(rect(b.x + 1, b.y + 2, 14, b.h - 4), INK);
            ui.c.soft(rect(b.x + 2, b.y + 3, 12, b.h - 6), solid(*c));
        }
        Pic::Ground(k) => {
            let old = ui.c.narrow(b);
            ui.c.sprite(&ground(*k, true).0, b.x, b.y);
            ui.c.set_clip(old);
        }
        Pic::Decor(k) => ui.c.sprite_in(decor_pic(*k), b, 255),
        Pic::Sound(_) => ui.icon(Icon::Go, b.x + 5, b.y + b.h / 2 - 4, if lit { TEXT } else { solid(0xffc070) }),
    }
    true
}

// ---- what there is to choose from -----------------------------------------------------------

/// What the mod at hand has itself.
#[derive(Clone, Copy)]
pub struct Own<'a> {
    pub id: &'a str,
    pub page: &'a Page,
    pub look: &'a Look,
}

impl Own<'_> {
    fn of(&self, kinds: &[Kind], but: Option<usize>) -> Vec<Choice> {
        let all = self.page.sections.iter().enumerate().filter(|(i, s)| kinds.contains(&s.kind) && Some(*i) != but);
        let mut v: Vec<Choice> = all
            .map(|(i, s)| {
                let pic = self.look.pics.get(i).cloned().flatten().map_or(Pic::None, Pic::Own);
                Choice { value: s.key.clone(), name: s.get("name").map_or_else(|| title_of(&s.key), |n| n.into()), note: String::new(), pic }
            })
            .collect();
        if !v.is_empty() {
            v.insert(0, head("In this mod"));
        }
        v
    }

    /// How to call something the game has. The mod may have used that name for something else.
    fn of_game(&self, kinds: &[Kind], key: &str) -> String {
        if self.page.sections.iter().any(|s| kinds.contains(&s.kind) && s.key == key) { format!("game/{key}") } else { key.to_string() }
    }

    /// Whether somebody else's thing can be reached under this key.
    fn other(&self, key: &str) -> bool {
        key.split_once('/').is_some_and(|k| !k.0.eq_ignore_ascii_case(self.id))
    }
}

/// Every item one can speak of. Folk count as items if one wants to put them somewhere, but not if
/// something shall be like them, and nothing can be like itself.
pub fn items(own: Own, me: Option<usize>, folk: bool) -> Vec<Choice> {
    let mut v = own.of(if folk { &[Kind::Item, Kind::Folk] } else { &[Kind::Item] }, me);
    let base = catalog::base();
    let mut shelf = |name: &str, cat: Cat| {
        let hits = base.iter().enumerate().filter(|(_, i)| i.cat == cat && (folk || !matches!(i.act, Act::Folk(_) | Act::Plant(_))));
        let all: Vec<Choice> = hits.map(|(n, i)| one(&own.of_game(&[Kind::Item, Kind::Folk], i.key), i.name, "", Pic::Item(n as u16))).collect();
        if !all.is_empty() {
            v.push(head(name));
            v.extend(all);
        }
    };
    for cat in Cat::SHOWN {
        if !matches!(cat, Cat::Liquids | Cat::Mods) {
            shelf(cat.name(), cat);
        }
    }
    shelf("Not on any shelf", Cat::Hidden);
    let more = catalog::items().iter().enumerate().skip(base.len()).filter(|(_, i)| own.other(i.key) && !matches!(i.act, Act::Liquid(_)) && (folk || !matches!(i.act, Act::Folk(_))));
    let more: Vec<Choice> = more.map(|(n, i)| one(i.key, i.name, "", Pic::Item(n as u16))).collect();
    if !more.is_empty() {
        v.push(head("From other mods"));
        v.extend(more);
    }
    v
}

/// Folk to take after.
pub fn folk(own: Own, me: Option<usize>) -> Vec<Choice> {
    let mut v = own.of(&[Kind::Folk], me);
    v.push(head("Of the game"));
    v.extend(catalog::base().iter().enumerate().filter(|(_, i)| matches!(i.act, Act::Folk(_))).map(|(n, i)| one(&own.of_game(&[Kind::Item, Kind::Folk], i.key), i.name, "", Pic::Item(n as u16))));
    v
}

pub fn liquids(own: Own, me: Option<usize>) -> Vec<Choice> {
    let mut v = own.of(&[Kind::Liquid], me);
    let shown = |k: usize| catalog::items().iter().position(|i| matches!(i.act, Act::Liquid(x) if x as usize == k)).map_or(Pic::None, |i| Pic::Item(i as u16));
    v.push(head("Of the game"));
    v.extend(liquid::BASE.iter().enumerate().map(|(k, l)| one(&own.of_game(&[Kind::Liquid], l.key), l.name, "", shown(k))));
    let more: Vec<Choice> = liquid::liquids().iter().enumerate().skip(liquid::BASE.len()).filter(|(_, l)| own.other(l.key)).map(|(k, l)| one(l.key, l.name, "", shown(k))).collect();
    if !more.is_empty() {
        v.push(head("From other mods"));
        v.extend(more);
    }
    v
}

pub fn colours() -> Vec<Choice> {
    let mut seen = Vec::new();
    let mut v = Vec::new();
    for (name, c) in COLOURS {
        if !seen.contains(&c) {
            seen.push(c);
            v.push(one(name, name, "", Pic::Colour(c)));
        }
    }
    v
}

/// What it means for a thing to be made of something, from what the physics knows about it.
fn about_material(m: Mat) -> String {
    let i = m.info();
    let mut s = vec![format!("{:.0} kg for 1,000 pixels.", i.density * 1000.0)];
    let mut say = |yes: bool, what: &str| {
        if yes {
            s.push(what.to_string());
        }
    };
    say(i.tough < 40.0, "Shatters easily.");
    say((40.0..100.0).contains(&i.tough), "Breaks easily.");
    say((100.0..1000.0).contains(&i.tough), "Breaks under hard blows.");
    say(!i.tough.is_finite(), "Never breaks from a blow.");
    say(i.rest > 0.5, "Bounces.");
    say(i.fric < 0.2, "Slippery.");
    say(i.conducts, "Lets electricity through.");
    if i.ignite.is_finite() {
        s.push(format!("Burns from {:.0} degrees on.", i.ignite));
    }
    s.join(" ")
}

pub fn materials() -> Vec<Choice> {
    let mut seen = Vec::new();
    let mut v = Vec::new();
    for (_, m, c) in MATERIALS {
        if !seen.contains(&m) {
            seen.push(m);
            v.push(one(material_name(m), material_name(m), &about_material(m), Pic::Colour(c)));
        }
    }
    v
}

pub fn grounds() -> Vec<Choice> {
    Skin::ALL.into_iter().map(|k| one(k.name(), &title_of(k.name()), "", Pic::Ground(k))).collect()
}

/// Walls that stand in the back.
pub fn walls() -> Vec<Choice> {
    super::sheets::WALLS.iter().map(|(v, _)| one(v, &title_of(v), "", wall_pic(v).map_or(Pic::None, Pic::Own))).collect()
}

/// Steam, flames and everything else that goes on and on.
pub fn airs() -> Vec<Choice> {
    super::sheets::AIR.iter().map(|v| one(v, &title_of(v), "", air_pic(v).cloned().map_or(Pic::None, Pic::Own))).collect()
}

/// The long list of decorations in pieces: the first one of each, and what they have in common.
const GROUPS: [(&str, &str); 14] = [
    ("tree", "Plants and rocks"),
    ("fence", "Farm and harbour"),
    ("snowman", "Winter and fairground"),
    ("tool wall", "All sorts"),
    ("window", "In the street"),
    ("stairs", "At home"),
    ("vessel", "Works and laboratory"),
    ("tombstone", "Graveyard and manor"),
    ("stained glass", "Castle"),
    ("palm", "Jungle and volcano"),
    ("porthole", "In space"),
    ("coral", "On the sea floor"),
    ("desk", "Office and building site"),
    ("cat", "Giant kitchen"),
];

pub fn decors() -> Vec<Choice> {
    let mut v = Vec::with_capacity(DECOR.len() + GROUPS.len());
    for (k, d) in DECOR.iter().enumerate() {
        v.extend(GROUPS.iter().find(|g| g.0 == d.0).map(|g| head(g.1)));
        v.push(one(d.0, &title_of(&d.0.replace(' ', "_")), "", Pic::Decor(k)));
    }
    v
}

pub fn skies() -> Vec<Choice> {
    SKIES.iter().map(|s| one(s.0, &title_of(s.0), "", Pic::None)).collect()
}

/// Sounds one hears once, and those that go on and on.
pub fn sounds(once: bool, on: bool) -> Vec<Choice> {
    let mut v = Vec::new();
    for (want, name, looped) in [(once, "Once", false), (on, "Goes on and on", true)] {
        if want {
            v.push(head(name));
            v.extend(Sfx::ALL.iter().filter(|s| s.looped() == looped).map(|&s| one(s.name(), s.name(), "", Pic::Sound(s))));
        }
    }
    v
}

/// Everything a letter of a map can stand for.
pub fn tiles(own: Own) -> Vec<Choice> {
    let mut v = vec![head("Marks and lights"), one("start", "Where one starts", "", Pic::None)];
    for (value, name, c) in [("lamp 200 yellow", "Yellow lamp", 0xffd84a), ("lamp 200 orange", "Orange lamp", 0xf59038), ("lamp 200 light blue", "Cold lamp", 0xb8d0f0), ("lamp 140 red", "Red lamp", 0xd9413f), ("lamp 140 green", "Green lamp", 0x4a9a3f)] {
        v.push(one(value, name, "", Pic::Colour(c)));
    }
    v.push(head("Ground"));
    v.extend(grounds());
    v.extend(liquids(own, None).into_iter().map(|c| if c.name == "Of the game" { head("Liquids") } else { c }));
    v.extend(decors().into_iter().map(|c| if c.value.is_empty() { head(&format!("Decorations: {}", c.name)) } else { Choice { value: format!("decor {}", c.value), ..c } }));
    v.extend(items(own, None, true).into_iter().map(|c| if c.value.is_empty() { c } else { Choice { value: format!("thing {}", c.value), ..c } }));
    v
}

pub fn events() -> Vec<Choice> {
    words(EVENTS)
}

/// Steps of a rule: what to do, and on which condition the rest of it happens.
pub fn steps() -> Vec<Choice> {
    let mut v = vec![head("Do something")];
    v.extend(words(ACTIONS).into_iter().filter(|c| c.value != "if held"));
    v.push(head("Go on only if"));
    v.extend(words(TESTS));
    v
}
