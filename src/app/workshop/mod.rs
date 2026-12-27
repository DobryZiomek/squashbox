//! The Workshop, where players make things of their own without leaving the game.
//!
//! It works on the text of a mod the way somebody with an editor would, line by line. Every tab only
//! shows a part of that text in a handier way, so it doesn't matter who wrote it, or with what.

mod builder;
pub mod chooser;
mod easel;
pub mod guide;
mod sheets;
mod starters;
mod steps;
mod writer;

use super::icons::Icon;
use super::pages::{middle, shade, Shared};
use super::ui::*;
use super::{Ask, Chore, Key};
use crate::audio::Sfx;
use crate::gfx::canvas::*;
use crate::gfx::font;
use crate::gfx::pix::pal;
use crate::gfx::png;
use crate::mods::item::title_of;
use crate::mods::text::*;
use crate::mods::{inspect, Look as Sight, Mod};
use crate::zip::Files;
use chooser::{Answer, Chooser, Own};
use builder::Site;
pub use builder::{keys, Aid};
use easel::Easel;
use sheets::{Field, How};
pub use starters::{plan, plot, starter, GROUNDS, SIZES};
use steps::Chains;
use std::sync::Arc;
use writer::Writer;

/// Ways to look at the same thing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Picture,
    Details,
    Rules,
    Text,
}

fn tabs(kind: Option<Kind>) -> &'static [(Tab, &'static str)] {
    match kind {
        None => &[(Tab::Details, "About it"), (Tab::Text, "Text")],
        Some(Kind::Item) => &[(Tab::Picture, "Picture"), (Tab::Details, "Details"), (Tab::Rules, "Rules"), (Tab::Text, "Text")],
        Some(Kind::Liquid) => &[(Tab::Details, "Details"), (Tab::Text, "Text")],
        Some(Kind::Folk) => &[(Tab::Picture, "Picture"), (Tab::Details, "Details"), (Tab::Text, "Text")],
        Some(Kind::Place) => &[(Tab::Picture, "Map"), (Tab::Details, "Details"), (Tab::Text, "Text")],
    }
}

/// The mod as it was before something was changed.
struct Step {
    doc: Doc,
    files: Arc<Files>,
    at: Option<usize>,
}

/// What a list was opened for.
enum Want {
    /// Something for this line: which key, the how manieth of them, and which part of the line.
    Line(String, usize, How),
    /// How a rule begins.
    When(usize),
    /// One of its steps.
    Step(usize, usize),
    /// A new thing with this name shall be like something else.
    Like(Kind, String),
    /// What the chosen paint is made of.
    Stuff,
    /// What a letter of the map stands for. None is a new one.
    Tile(Option<char>),
    /// Something to fasten to the picture.
    Part,
    /// Something to build a place with, and which shelf it is for.
    Shelf(usize),
    /// What the chosen part of a place shall be instead, or only its colour.
    Swap(bool),
}

pub struct Workshop {
    pub id: String,
    /// The text taken apart, and what came out of it.
    page: Page,
    look: Sight,
    /// Seconds until everything gets a new look, if something has changed.
    stale: f32,
    /// How often anything has changed, and how often it was looked at.
    round: u32,
    looks: u32,
    /// The chosen thing. None is the mod itself.
    at: Option<usize>,
    pub(super) tab: Tab,
    left: i32,
    down: i32,
    past: Vec<Step>,
    future: Vec<Step>,
    /// What was changed last, and when.
    last: (u64, f32),
    now: f32,
    /// How it is on disk.
    saved: Option<(Doc, Arc<Files>)>,
    /// Seconds since the last change that isn't on disk yet.
    idle: f32,
    list: Option<(Want, Chooser)>,
    /// Name of something new, until one has said what it shall be.
    making: Option<String>,
    easel: Easel,
    writer: Writer,
    chains: Chains,
    field: Option<Field>,
    /// The place one stands in while building it.
    site: Site,
}

/// Names of files that have to be written, and of those that have to go.
#[derive(Default)]
pub struct Work {
    pub new: Vec<String>,
    pub gone: Vec<String>,
}

const NAME: u64 = uid("name of a new thing");
/// Changes one can take back.
const STEPS: usize = 200;

pub fn show(ui: &mut Ui, s: &mut Shared) {
    // Taken out for a moment, so that it can borrow everything else.
    let shop = s.shop.take();
    let n = shop.as_ref().and_then(|w| s.mods.iter().position(|m| m.id == w.id));
    let (Some(mut shop), Some(n)) = (shop, n) else {
        s.asks.push(Ask::Back);
        return;
    };
    shop.frame(ui, s, n);
    *s.shop = Some(shop);
}

/// The same for whoever is building a place, in the place itself.
pub fn build(ui: &mut Ui, s: &mut Shared) {
    let shop = s.shop.take();
    let n = shop.as_ref().and_then(|w| s.mods.iter().position(|m| m.id == w.id));
    let (Some(mut shop), Some(n)) = (shop, n) else {
        s.asks.push(Ask::Back);
        return;
    };
    shop.tick(ui, s, n);
    shop.build(ui, s, n);
    shop.lists(ui, s, n);
    *s.shop = Some(shop);
}

impl Workshop {
    pub fn new(id: &str) -> Workshop {
        Workshop {
            id: id.to_string(),
            page: Page::default(),
            look: Sight::default(),
            stale: -1.0,
            round: 0,
            looks: 0,
            at: None,
            tab: Tab::Picture,
            left: 0,
            down: 0,
            past: vec![],
            future: vec![],
            last: (0, 0.0),
            now: 0.0,
            saved: None,
            idle: f32::NEG_INFINITY,
            list: None,
            making: None,
            easel: Easel::default(),
            writer: Writer::default(),
            chains: Chains::default(),
            field: None,
            site: Site::default(),
        }
    }

    // ---- what the program needs to know -------------------------------------------------

    /// Shut whatever is open on top. False if there was nothing.
    pub fn shut(&mut self, ui: &mut Ui) -> bool {
        let open = self.list.take().is_some() | self.making.take().is_some();
        if open {
            ui.focus = 0;
            ui.sounds.push(Sfx::Close);
        }
        open
    }

    /// What isn't on disk yet. None if there is nothing to do at all.
    pub fn unsaved(&self, m: &Mod) -> Option<Work> {
        let (doc, files) = self.saved.as_ref()?;
        let mut work = Work::default();
        if !Arc::ptr_eq(files, &m.files) {
            work.new.extend(m.files.iter().filter(|f| !files.contains(f)).map(|f| f.0.clone()));
            work.gone.extend(files.iter().filter(|f| m.file(&f.0).is_none()).map(|f| f.0.clone()));
        }
        (*doc != m.doc || !work.new.is_empty() || !work.gone.is_empty()).then_some(work)
    }

    /// The mod was read from disk again, and may not be the same any more.
    pub fn refresh(&mut self, m: &Mod) {
        if self.saved.is_some() && self.unsaved(m).is_some() {
            self.past.clear();
            self.future.clear();
            self.after(m, 1e-6);
            self.kept(m);
            self.idle = f32::NEG_INFINITY;
        }
    }

    pub fn kept(&mut self, m: &Mod) {
        self.saved = Some((m.doc.clone(), m.files.clone()));
    }

    /// Everything that stands around in a place goes into a file. The lines and letters that put
    /// something there have done their work then.
    pub fn furnish(&mut self, m: &mut Mod, n: usize, all: Vec<u8>) {
        self.begin(m);
        let Some(s) = self.page.sections.get(n).cloned() else { return };
        self.at = Some(n);
        self.change(m, 0, |m| {
            let file = format!("{}.sqsh", s.key);
            m.put(&file, all);
            let what = |x: &Set| x.value.trim().to_lowercase().starts_with("thing ");
            let letters: Vec<&str> = s.sets.iter().filter(|x| x.key.starts_with("tile ") && what(x)).map(|x| x.which()).collect();
            if !letters.is_empty() {
                let rows: Vec<String> = s.rows.iter().map(|r| letters.iter().fold(r.1.clone(), |r, c| r.replace(c, "."))).collect();
                m.doc.draw(n, &rows);
            }
            for x in m.doc.quiet().sections[n].sets.iter().rev().filter(|x| x.key == "thing") {
                m.doc.put(x.line, None);
            }
            m.doc.set(Some(n), "furniture", Some(&file));
        });
    }

    /// Somebody brought a picture along for the chosen thing.
    pub fn picture(&mut self, m: &mut Mod, name: &str, data: Vec<u8>) -> Result<String, String> {
        self.begin(m);
        let pic = png::decode(&data).map_err(|e| format!("{name} {e}"))?;
        let Some((i, s)) = self.at.and_then(|i| Some((i, self.page.sections.get(i)?.clone()))) else {
            return Err("Choose what this is a picture of first".into());
        };
        let most = crate::mods::item::LARGEST as usize;
        if pic.w > most || pic.h > most {
            return Err(format!("{name} is {} by {} pixels. {most} is the most", pic.w, pic.h));
        }
        if s.kind == Kind::Liquid {
            return Err("Liquids have no picture, only a colour".into());
        }
        self.change(m, 0, |m| {
            m.put(name, data);
            if s.kind == Kind::Place {
                let near = s.get("start").unwrap_or("400 400").to_string();
                m.doc.more(i, "picture", &format!("{name} {near}"));
            } else {
                m.doc.draw(i, &[]);
                m.doc.set(Some(i), "picture", Some(name));
            }
        });
        Ok(format!("{name} is part of the mod now"))
    }

    // ---- changing things ----------------------------------------------------------------

    /// The first look at a mod.
    fn begin(&mut self, m: &Mod) {
        if self.saved.is_none() {
            self.kept(m);
            self.page = m.doc.quiet();
            self.at = if self.page.sections.is_empty() { None } else { Some(0) };
            self.stale = 1e-6;
            self.settle();
        }
    }

    /// Do something to the mod that can be taken back. The same kind of change several times in quick
    /// succession counts as one, except for 0.
    fn change(&mut self, m: &mut Mod, what: u64, f: impl FnOnce(&mut Mod)) {
        let before = Step { doc: m.doc.clone(), files: m.files.clone(), at: self.at };
        f(m);
        if before.doc == m.doc && Arc::ptr_eq(&before.files, &m.files) {
            return;
        }
        if what == 0 || self.last.0 != what || self.now - self.last.1 > 1.5 {
            self.past.push(before);
            if self.past.len() > STEPS {
                self.past.remove(0);
            }
        }
        self.future.clear();
        self.last = (what, self.now);
        self.after(m, 0.35);
    }

    /// Take it apart again. How it looks can wait a moment.
    fn after(&mut self, m: &Mod, wait: f32) {
        self.page = m.doc.quiet();
        self.round = self.round.wrapping_add(1);
        self.stale = wait;
        self.idle = 0.0;
        if self.at.is_some_and(|i| i >= self.page.sections.len()) {
            self.at = self.page.sections.len().checked_sub(1);
        }
        self.settle();
    }

    /// Back in time, or forth again.
    fn travel(&mut self, ui: &mut Ui, m: &mut Mod, back: bool) {
        let Some(new) = (if back { self.past.pop() } else { self.future.pop() }) else {
            ui.sounds.push(Sfx::Nope);
            return;
        };
        let old = Step { doc: std::mem::replace(&mut m.doc, new.doc), files: std::mem::replace(&mut m.files, new.files), at: self.at };
        if back {
            self.future.push(old);
        } else {
            self.past.push(old);
        }
        self.at = new.at;
        self.last = (0, 0.0);
        self.after(m, 1e-6);
        ui.sounds.push(Sfx::Undo);
    }

    /// Show something else.
    fn choose(&mut self, ui: &mut Ui, at: Option<usize>) {
        if self.at != at {
            self.at = at;
            self.down = 0;
            ui.focus = 0;
        }
        self.settle();
    }

    /// Show this side of that thing.
    pub fn turn(&mut self, at: Option<usize>, tab: Tab) {
        self.at = at.filter(|&i| i < self.page.sections.len());
        (self.tab, self.down) = (tab, 0);
        self.settle();
    }

    fn kind(&self) -> Option<Kind> {
        self.at.and_then(|i| self.page.sections.get(i)).map(|s| s.kind)
    }

    /// Not everything has a picture or rules.
    fn settle(&mut self) {
        let all = tabs(self.kind());
        if !all.iter().any(|t| t.0 == self.tab) {
            self.tab = all[0].0;
        }
    }

    /// A short name nobody has yet.
    fn free_key(&self, kind: Kind, name: &str) -> String {
        let key = Some(key_of(name)).filter(|k| !k.is_empty()).unwrap_or_else(|| format!("new_{}", kind.word()));
        // Things and folk share their names.
        let same = |k: Kind| k == kind || (matches!(k, Kind::Item | Kind::Folk) && matches!(kind, Kind::Item | Kind::Folk));
        let taken = |n: &str| self.page.sections.iter().any(|s| same(s.kind) && s.key == n);
        if !taken(&key) {
            return key;
        }
        (2..).map(|i| format!("{key}_{i}")).find(|k| !taken(k)).unwrap_or(key)
    }

    /// Put something new at the end, and show it.
    fn add(&mut self, ui: &mut Ui, m: &mut Mod, kind: Kind, key: &str, lines: &[String]) {
        let mut at = None;
        self.change(m, 0, |m| at = Some(m.doc.add(kind, key, lines)));
        self.stale = 1e-6;
        self.tab = Tab::Picture;
        self.at = None;
        self.choose(ui, at);
        self.left = i32::MAX / 4;
    }

    /// What is wrong with one thing, or with the mod itself.
    fn trouble(&self, at: Option<usize>) -> impl Iterator<Item = &Problem> {
        let range = match at.and_then(|i| self.page.sections.get(i)) {
            Some(s) => s.line + 1..s.end + 1,
            None => 0..self.page.sections.first().map_or(usize::MAX, |s| s.line + 1),
        };
        self.look.problems.iter().filter(move |p| range.contains(&p.line))
    }

    /// What is wrong with one line, counted from 0.
    fn wrong(&self, line: usize) -> Option<&str> {
        // While something is being changed, the old complaints may not fit any more.
        self.look.problems.iter().find(|p| p.line == line + 1).map(|p| p.text.as_str())
    }

    // ---- the page -----------------------------------------------------------------------

    /// What has to be done in every frame, whatever one is looking at.
    fn tick(&mut self, ui: &mut Ui, s: &mut Shared, n: usize) {
        self.begin(&s.mods[n]);
        self.now = ui.t;
        if self.left_line(ui) {
            self.leave(&mut s.mods[n]);
        }
        if self.stale > 0.0 {
            self.stale -= ui.dt.max(1e-4);
            if self.stale <= 0.0 {
                self.look = inspect(s.mods, n);
                self.looks = self.looks.wrapping_add(1);
            }
        }
        self.idle += ui.dt;
        if self.idle > 3.0 {
            self.idle = f32::NEG_INFINITY;
            s.asks.push(Ask::Mods(Chore::Store));
        }
        let over = self.list.is_some() || self.making.is_some();
        if s.inp.down(Key::Ctrl) && !over {
            let shift = s.inp.down(Key::Shift);
            if s.inp.hit(Key::Z) || s.inp.hit(Key::Y) {
                self.travel(ui, &mut s.mods[n], s.inp.hit(Key::Z) && !shift);
            }
            if s.inp.hit(Key::S) {
                s.asks.push(Ask::Mods(Chore::Store));
                s.asks.push(Ask::Say("Saved".into()));
            }
        }
    }

    fn frame(&mut self, ui: &mut Ui, s: &mut Shared, n: usize) {
        self.tick(ui, s, n);
        let over = self.list.is_some() || self.making.is_some();
        shade(ui);
        let muted = ui.mute;
        ui.mute |= over;
        let r = rect(3, 3, ui.c.w - 6, ui.c.h - 6);
        ui.sheet(r, &format!("Workshop: {}", s.mods[n].name()));
        if ui.mini(uid("shop cross"), rect(r.x + r.w - 17, r.y + 3, 14, 13), Icon::Close, ("Back", "Everything is saved by itself.")) {
            s.asks.push(Ask::Back);
        }
        let (top, low) = (r.y + 21, r.y + r.h - 22);
        let wide = if r.w > 560 { 126 } else { 102 };
        self.shelf(ui, rect(r.x + 4, top, wide, low - 3 - top));
        let side = rect(r.x + wide + 9, top, r.w - wide - 13, low - 3 - top);
        let mut x = side.x;
        for (i, &(t, name)) in tabs(self.kind()).iter().enumerate() {
            let q = rect(x, side.y, font::width(name) + 14, 15);
            let id = nid("shop tab", i);
            let go = ui.press(id, q);
            let (lit, on) = (self.tab == t, ui.hover(id, q));
            ui.c.soft(rect(q.x, q.y, q.w, q.h + 1), INK);
            ui.c.soft(rect(q.x + 1, q.y + 1, q.w - 2, q.h), solid(if lit { 0xb0451a } else if on { 0x614682 } else { 0x3a2a50 }));
            ui.c.label(q.x + 7, q.y + 4, name, if lit { TEXT } else { DIM });
            if go {
                self.tab = t;
                self.down = 0;
                ui.focus = 0;
                ui.sounds.push(Sfx::Tap);
            }
            x += q.w + 2;
        }
        let title = match self.at.and_then(|i| self.page.sections.get(i)) {
            Some(x) => x.get("name").map_or_else(|| title_of(&x.key), |n| n.to_string()),
            None => "About this mod".to_string(),
        };
        ui.c.label(x + 6, side.y + 4, &cut(&title, side.x + side.w - x - 8), solid(pal::CREAM));
        let inner = rect(side.x, side.y + 18, side.w, side.h - 18);
        match self.tab {
            Tab::Picture => self.painting(ui, s, n, inner),
            Tab::Details => self.details(ui, s, n, inner),
            Tab::Rules => self.reactions(ui, s, n, inner),
            Tab::Text => self.writing(ui, s, n, inner),
        }
        self.bar(ui, s, n, rect(r.x + 4, low, r.w - 8, 18));
        ui.mute = muted;

        if self.making.is_some() {
            self.nursery(ui, s, n);
        }
        self.lists(ui, s, n);
    }

    /// The list that is open on top, if there is one.
    fn lists(&mut self, ui: &mut Ui, s: &mut Shared, n: usize) {
        ui.mute = false;
        if let Some((want, mut all)) = self.list.take() {
            match all.show(ui) {
                Answer::Nothing => self.list = Some((want, all)),
                Answer::Shut => {
                    ui.focus = 0;
                    ui.sounds.push(Sfx::Close);
                }
                Answer::Take(v) => {
                    ui.focus = 0;
                    self.taken(ui, s, n, want, v);
                }
            }
        }
    }

    /// Everything that is in the mod, on the left.
    fn shelf(&mut self, ui: &mut Ui, r: Rect) {
        const ROW: i32 = 22;
        let area = rect(r.x, r.y, r.w, r.h - 20);
        ui.c.soft(area, alpha(0x1c1428, 150));
        let mut left = self.left;
        let count = self.page.sections.len() as i32 + 1;
        let roll = ui.roll(area, count * ROW, &mut left);
        let mut go = None;
        for k in 0..count {
            let q = rect(area.x + 1, area.y + k * ROW - left, area.w - 6, ROW - 1);
            if q.y + q.h < area.y || q.y > area.y + area.h {
                continue;
            }
            let at = (k as usize).checked_sub(1);
            let id = nid("shop thing", k as usize);
            if ui.press(id, q) {
                go = Some(at);
            }
            let (lit, on) = (self.at == at, ui.hover(id, q));
            ui.c.soft(q, solid(if lit { 0xb0451a } else if on { 0x614682 } else { 0x33264a }));
            let b = rect(q.x + 2, q.y + 1, 19, 19);
            let mut name = "About the mod".to_string();
            match at.and_then(|i| self.page.sections.get(i)) {
                None => ui.icon(Icon::Pencil, b.x + 5, b.y + 5, TEXT),
                Some(x) => {
                    name = x.get("name").map_or_else(|| title_of(&x.key), |n| n.to_string());
                    match self.look.pics.get(k as usize - 1).and_then(|p| p.as_deref()) {
                        Some(p) => ui.c.sprite_in(p, b, 255),
                        None => ui.icon(if x.kind == Kind::Place { Icon::World } else { Icon::Dots }, b.x + 5, b.y + 5, DIM),
                    }
                }
            }
            let bad = self.trouble(at).count();
            ui.c.text(q.x + 24, q.y + 7, &cut(&name, q.w - 26 - if bad > 0 { 6 } else { 0 }), TEXT);
            if bad > 0 {
                ui.c.soft(rect(q.x + q.w - 7, q.y + 7, 6, 6), INK);
                ui.c.soft(rect(q.x + q.w - 6, q.y + 8, 4, 4), solid(0xff6a5a));
            }
        }
        ui.unroll(uid("shop bar"), roll, &mut left);
        self.left = left;
        if let Some(at) = go {
            self.choose(ui, at);
            ui.sounds.push(Sfx::Tap);
        }
        if ui.button(uid("shop new"), rect(r.x, r.y + r.h - 17, r.w, 17), "New thing", Look::Pumpkin) {
            self.making = Some(String::new());
            ui.focus = NAME;
            ui.caret = 0;
        }
    }

    /// The buttons along the bottom.
    fn bar(&mut self, ui: &mut Ui, s: &mut Shared, n: usize, r: Rect) {
        let mut x = r.x;
        if let Some(sec) = self.at.and_then(|i| self.page.sections.get(i)) {
            let (kind, key) = (sec.kind, sec.key.clone());
            let q = rect(x, r.y, 50, 17);
            let place = kind == Kind::Place;
            if ui.button(uid("shop try"), q, if place { "Go there" } else { "Try it" }, Look::Pumpkin) {
                s.asks.push(Ask::Mods(Chore::Try(kind, key.clone())));
            }
            if ui.area(q) {
                ui.say(if place { "Go there" } else { "Try it" }, "Puts everything into the game. M leads back here.", "", q);
            }
            x += 54;
            if place {
                let q = rect(x, r.y, 34, 17);
                if ui.button(uid("shop build"), q, "Build", Look::Pumpkin) {
                    s.asks.push(Ask::Mods(Chore::Build(format!("{}/{key}", self.id))));
                }
                if ui.area(q) {
                    ui.say("Build", "Change it while standing in the middle of it.", "", q);
                }
                x += 38;
            }
        }
        for (i, (icon, tip, key)) in [(Icon::Undo, "Undo", "Ctrl+Z"), (Icon::Redo, "Do it again", "Ctrl+Y")].into_iter().enumerate() {
            if ui.tool(nid("shop undo", i), rect(x, r.y, 18, 17), icon, false, (tip, "", key)) {
                self.travel(ui, &mut s.mods[n], i == 0);
            }
            x += 20;
        }
        x += 4;
        if let Some(i) = self.at {
            if ui.button(uid("shop copy"), rect(x, r.y, 38, 17), "Copy", Look::Plum) {
                self.copy(ui, &mut s.mods[n], i);
            }
            if ui.button(uid("shop cut"), rect(x + 41, r.y, 42, 17), "Delete", Look::Red) {
                self.change(&mut s.mods[n], 0, |m| m.doc.cut(i));
                self.stale = 1e-6;
                s.asks.push(Ask::Say("Gone. Undo brings it back".into()));
                s.asks.push(Ask::Sound(Sfx::Erase));
            }
            x += 88;
        }
        if ui.button(uid("shop done"), rect(r.x + r.w - 44, r.y, 44, 17), "Done", Look::Pumpkin) {
            s.asks.push(Ask::Back);
        }
        let bad = self.look.problems.len();
        let (text, c) = match bad {
            0 => ("No problems".to_string(), solid(0x8ac070)),
            1 => ("1 problem".to_string(), solid(0xff9a88)),
            _ => (format!("{bad} problems"), solid(0xff9a88)),
        };
        let q = rect(x, r.y, (r.x + r.w - 48 - x).min(font::width(&text) + 14), 17);
        let go = bad > 0 && ui.press(uid("shop problems"), q);
        if bad > 0 && ui.hover(uid("shop problems"), q) {
            ui.c.soft(q, solid(0x614682));
            ui.say(&text, &self.look.problems[0].text, "", q);
            ui.note("Click to see where");
        }
        ui.c.text(q.x + 7, q.y + 5, &cut(&text, q.w - 10), c);
        if go {
            let line = self.look.problems[0].line.saturating_sub(1);
            let at = self.page.sections.iter().rposition(|x| x.line <= line).filter(|_| self.look.problems[0].line > 0);
            self.choose(ui, at);
            self.tab = Tab::Text;
            self.writer.jump(ui, line);
            ui.sounds.push(Sfx::Tap);
        }
    }

    fn copy(&mut self, ui: &mut Ui, m: &mut Mod, i: usize) {
        let Some(s) = self.page.sections.get(i) else { return };
        let (kind, key) = (s.kind, self.free_key(s.kind, &s.key));
        let name = s.get("name").map_or_else(|| title_of(&s.key), |n| n.to_string());
        let mut body = Doc { lines: m.doc.body(i) };
        // Lines of the head of a file are written the same way.
        match body.lines.iter().position(|l| bare(l).split_once('=').is_some_and(|x| x.0.trim().eq_ignore_ascii_case("name"))) {
            Some(k) => body.put(k, Some(&format!("{name} 2"))),
            None => body.lines.insert(0, format!("name = {name} 2")),
        }
        self.add(ui, m, kind, &key, &body.lines);
        ui.sounds.push(Sfx::Spawn);
    }

    /// What shall it be?
    fn nursery(&mut self, ui: &mut Ui, s: &mut Shared, n: usize) {
        ui.c.rect(rect(0, 0, ui.c.w, ui.c.h), alpha(0x140c1c, 120));
        let r = middle(ui, 330, 214);
        let inner = ui.sheet(r, "Something new");
        let Some(name) = &mut self.making else { return };
        ui.c.text(inner.x, inner.y + 4, "What is it called?", TEXT);
        ui.line(NAME, rect(inner.x + 94, inner.y, inner.w - 94, 16), name, "Laser Banana", false);
        let name = name.trim().to_string();
        let all: [(Icon, &str, &str); 8] = [
            (Icon::Pencil, "Paint a thing", "Pixel by pixel. Then say what it does."),
            (Icon::Clone, "Like another thing", "Starts as a copy of whatever you pick."),
            (Icon::Drop, "A liquid", "Its colour, how thick it is, what it does."),
            (Icon::WalkR, "Somebody", "Folk with colours and powers of their own."),
            (Icon::Frame, "A room", "Walls, a floor, lamps. Draw the rest."),
            (Icon::World, "Open land", "Hills under a wide sky."),
            (Icon::Down, "A cave", "Deep below, and dark."),
            (Icon::Close, "Never mind", ""),
        ];
        let (w, h) = ((inner.w - 4) / 2, 36);
        let mut go = None;
        for (i, (icon, title, words)) in all.into_iter().enumerate() {
            let k = i as i32;
            let q = rect(inner.x + k % 2 * (w + 4), inner.y + 22 + k / 2 * (h + 3), w, h);
            let id = nid("make", i);
            if ui.click(id, q) {
                go = Some(i);
            }
            let on = ui.hover(id, q);
            ui.c.soft(q, INK);
            ui.c.soft(q.inset(1), solid(if on { 0x614682 } else { 0x3a2a50 }));
            ui.icon(icon, q.x + 7, q.y + 6, solid(pal::AMBER));
            ui.c.label(q.x + 24, q.y + 5, title, TEXT);
            ui.prose(q.x + 24, q.y + 15, w - 28, words, DIM);
        }
        let Some(i) = go else { return };
        ui.sounds.push(Sfx::Tap);
        ui.focus = 0;
        self.making = None;
        let m = &mut s.mods[n];
        let own = Own { id: &m.id, page: &self.page, look: &self.look };
        let list = match i {
            1 => Some((Kind::Item, "Like which thing?", chooser::items(own, None, false))),
            2 => Some((Kind::Liquid, "Like which liquid?", chooser::liquids(own, None))),
            3 => Some((Kind::Folk, "Like whom?", chooser::folk(own, None))),
            _ => None,
        };
        if let Some((kind, title, all)) = list {
            self.list = Some((Want::Like(kind, name), Chooser::new(ui, title, all)));
            return;
        }
        let (kind, usual) = match i {
            0 => (Kind::Item, "New Thing"),
            4 => (Kind::Place, "New Room"),
            5 => (Kind::Place, "New Land"),
            6 => (Kind::Place, "New Cave"),
            _ => return,
        };
        let name = if name.is_empty() { usual.to_string() } else { name };
        let lines = match i {
            0 => starters::thing(&name),
            4 => starters::room(&name),
            5 => starters::land(&name),
            _ => starters::cave(&name),
        };
        let key = self.free_key(kind, &name);
        self.add(ui, m, kind, &key, &lines);
    }

    /// Open one of the lists, for scripts.
    pub fn list(&mut self, ui: &mut Ui, m: &Mod, which: &str) {
        if let Some(k) = which.strip_prefix("shelf ") {
            return self.list_shelf(ui, m, k.parse().unwrap_or(0));
        }
        if let Some((k, v)) = which.strip_prefix("take ").and_then(|t| t.split_once(' ')) {
            return self.bring(k.parse().unwrap_or(0), v);
        }
        let own = Own { id: &m.id, page: &self.page, look: &self.look };
        let (want, title, all) = match which {
            "stuff" => (Want::Stuff, "What is it made of?", chooser::materials()),
            "tile" => (Want::Tile(None), "What is there?", chooser::tiles(own)),
            "when" => (Want::When(0), "When does it happen?", chooser::events()),
            "step" => (Want::Step(0, 0), "What happens then?", chooser::steps()),
            "like" => (Want::Line("like".into(), 0, How::All), "Like which thing?", chooser::items(own, self.at, false)),
            "part" => (Want::Part, "Fasten what to it?", chooser::items(own, self.at, false)),
            _ => {
                self.making = Some(String::new());
                ui.focus = NAME;
                return;
            }
        };
        self.list = Some((want, Chooser::new(ui, title, all)));
    }

    /// The player picked something from a list.
    fn taken(&mut self, ui: &mut Ui, s: &mut Shared, n: usize, want: Want, v: String) {
        let m = &mut s.mods[n];
        match want {
            Want::Line(key, nth, how) => self.fill(m, &key, nth, how, &v),
            Want::When(k) => self.begin_with(ui, m, k, &v),
            Want::Step(k, j) => self.go_on_with(ui, m, k, j, &v),
            Want::Like(kind, name) => {
                let name = if name.is_empty() { format!("My {}", title_of(v.rsplit('/').next().unwrap_or(&v))) } else { name };
                let key = self.free_key(kind, &name);
                self.add(ui, m, kind, &key, &[format!("name = {name}"), format!("like = {v}")]);
            }
            Want::Stuff => self.stuff(m, &v),
            Want::Tile(c) => self.tile(m, c, &v),
            Want::Part => self.fasten(m, &v),
            Want::Shelf(k) => self.bring(k, &v),
            Want::Swap(colour) => self.swap(m, colour, &v),
        }
    }
}

#[cfg(test)]
mod tests;
