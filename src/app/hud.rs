//! What surrounds the world while playing: the market stall, the tool belt, the signpost with the
//! clock, the card about whatever is being pointed at, the menu on things, and the first hints.

use super::icons::{art, Icon};
use super::pages::Page;
use super::play::*;
use super::store::Settings;
use super::ui::*;
use super::Ask;
use crate::art::folk::part::*;
use crate::audio::Sfx;
use crate::game::catalog::*;
use crate::game::folk::{grip_of, Order};
use crate::game::*;
use crate::gfx::canvas::*;
use crate::gfx::font;
use crate::gfx::pix::*;
use crate::math::*;
use crate::phys::NONE;
use std::sync::Arc;

/// The stall everything is taken from.
pub struct Stall {
    pub open: bool,
    slide: f32,
    /// Which shelf: one per category, then the player's own keepsakes.
    pub shelf: usize,
    pub query: String,
    scroll: i32,
    pub keeps: Vec<Arc<Clip>>,
    /// Something is being dragged out.
    lifted: bool,
}

/// What is on a shelf.
#[derive(Clone, Copy, PartialEq)]
enum Shelf {
    Of(Cat),
    Keeps,
}

/// All shelves that have something to show, in order. The keepsakes come last.
fn shelves() -> Vec<Shelf> {
    Cat::SHOWN.iter().filter(|&&c| c != Cat::Mods || items().iter().any(|i| i.cat == c)).map(|&c| Shelf::Of(c)).chain([Shelf::Keeps]).collect()
}
pub const STALL_W: i32 = 166;

impl Default for Stall {
    fn default() -> Self {
        Stall { open: true, slide: 0.0, shelf: 0, query: String::new(), scroll: 0, keeps: Vec::new(), lifted: false }
    }
}

impl Stall {
    /// Width it takes up right now.
    pub fn taken(&self) -> i32 {
        (smooth(self.slide) * (STALL_W + 4) as f32) as i32
    }

    pub fn toggle(&mut self, ui: &mut Ui) {
        self.open = !self.open;
        ui.sounds.push(if self.open { Sfx::Open } else { Sfx::Close });
    }

    pub fn show(&mut self, ui: &mut Ui, p: &mut Play, asks: &mut Vec<Ask>) {
        self.slide = approach(self.slide, if self.open { 1.0 } else { 0.0 }, ui.dt * 5.5);
        let (w, h) = (ui.c.w, ui.c.h);
        if self.slide < 1.0 {
            // The shutter handle peeks out while the stall is closed.
            let x = w - 32 + (smooth(self.slide) * 40.0) as i32;
            if ui.tool(uid("stall"), rect(x, 6, 27, 20), Icon::Stall, false, ("The stall", "Everything you can put into the world.", "Tab")) {
                self.toggle(ui);
            }
        }
        if self.slide <= 0.0 {
            return;
        }
        let x = w - (smooth(self.slide) * (STALL_W + 3) as f32) as i32;

        let shelves = shelves();
        self.shelf = self.shelf.min(shelves.len() - 1);
        let shelf = shelves[self.shelf];

        // What is on offer?
        let q = self.query.trim().to_lowercase();
        let searching = !q.is_empty();
        let goods: Vec<Pick> = if searching {
            let hits = |i: &Item| i.cat != Cat::Hidden && (i.name.to_lowercase().contains(&q) || i.cat.name().to_lowercase().contains(&q) || i.desc.to_lowercase().contains(&q));
            let mut v: Vec<u16> = (0..items().len() as u16).filter(|&i| hits(&items()[i as usize])).collect();
            // Names that start with what was typed go first.
            v.sort_by_key(|&i| !items()[i as usize].name.to_lowercase().starts_with(&q));
            let mine = self.keeps.iter().filter(|k| k.name.to_lowercase().contains(&q)).map(|k| Pick::Clip(k.clone()));
            v.into_iter().map(Pick::Item).chain(mine).collect()
        } else {
            match shelf {
                Shelf::Keeps => self.keeps.iter().map(|k| Pick::Clip(k.clone())).collect(),
                Shelf::Of(cat) => (0..items().len() as u16).filter(|&i| items()[i as usize].cat == cat).map(Pick::Item).collect(),
            }
        };
        let folk = !searching && self.shelf == 0;
        let (cols, cw, ch) = if folk { (3, 50, 68) } else { (5, 30, 30) };
        let rows = (goods.len() as i32 + cols - 1) / cols;
        let full = (rows * ch).max(ch);
        let head = 90;
        let room = (h - 10 - head - 10).max(ch);
        let grid = rect(x + 8, 5 + head, cols * cw, full.min(room));
        let all = rect(x, 5, STALL_W, head + grid.h + 9);
        let on = ui.area(all);

        // Back board and posts.
        ui.c.rect(rect(x + 5, 14, STALL_W - 10, all.h - 12), alpha(0x2a1d1c, 244));
        for y in (28..all.h).step_by(13) {
            ui.c.rect(rect(x + 5, y, STALL_W - 10, 1), alpha(0x1c1214, 160));
        }
        for px in [x + 2, x + STALL_W - 7] {
            ui.c.rect(rect(px, 14, 5, all.h - 11), INK);
            ui.c.rect(rect(px + 1, 14, 3, all.h - 12), solid(pal::WOOD[1]));
            ui.c.rect(rect(px + 1, 14, 1, all.h - 12), solid(pal::WOOD[3]));
        }
        // Counter along the bottom.
        ui.c.soft(rect(x - 1, all.y + all.h - 6, STALL_W + 2, 7), INK);
        ui.c.rect(rect(x, all.y + all.h - 5, STALL_W, 5), solid(pal::WOOD[2]));
        ui.c.rect(rect(x, all.y + all.h - 5, STALL_W, 1), solid(pal::WOOD[4]));
        ui.c.rect(rect(x, all.y + all.h - 1, STALL_W, 1), solid(pal::WOOD[0]));
        awning(ui, x - 2, 5, STALL_W + 4);

        // Shelves to choose from.
        let across = if shelves.len() > 12 { 7 } else { 6 };
        let wide = 150 / across;
        for (i, &sh) in shelves.iter().enumerate() {
            let r = rect(x + 8 + (i as i32 % across) * wide, 25 + (i as i32 / across) * 20, wide, 20).inset(1);
            let lit = self.shelf == i && !searching;
            let id = nid("shelf", i);
            let hot = ui.hover(id, r);
            let go = ui.press(id, r);
            ui.c.soft(r, INK);
            ui.c.soft(r.inset(1), solid(if lit { 0xdd6a22 } else if hot { 0x6b4430 } else { 0x43291f }));
            ui.c.rect(rect(r.x + 2, r.y + 1, r.w - 4, 1), solid(if lit { 0xffa84e } else { 0x6b4430 }));
            match sh {
                Shelf::Keeps => ui.icon(Icon::Star, r.x + r.w / 2 - 4, r.y + 4, solid(pal::GLOW)),
                Shelf::Of(c) => {
                    if let Some(k) = find(c.icon()).or_else(|| items().iter().position(|i| i.cat == c).map(|i| i as u16)) {
                        let pic = if i == 0 { &doll(0).0.sprites[HEAD] } else { &**picture(k) };
                        ui.c.sprite_in(pic, r.inset(2), 255);
                    }
                }
            }
            if hot {
                ui.say_left(shelf_name(sh), "", rect(x, r.y, STALL_W, r.h));
            }
            if go {
                self.shelf = i;
                self.query.clear();
                self.scroll = 0;
                ui.focus = 0;
                ui.sounds.push(Sfx::Tap);
            }
        }

        // Name of the shelf, search field.
        let name = if searching { "Searching for".to_string() } else { shelf_name(shelf).to_string() };
        ui.c.label(x + 10, 68, &name, solid(pal::CREAM));
        let count = goods.len().to_string();
        ui.c.label(x + STALL_W - 11 - font::width(&count), 68, &count, solid(0xb98556));
        ui.field(uid("search"), rect(x + 8, 78, 136, 14), &mut self.query, "Search");
        // The cross takes back one thing at a time: first the search, then the stall.
        let what = if searching { ("Clear the search", "", "") } else { ("Close the stall", "", "Tab") };
        if ui.tool(uid("shut"), rect(x + 145, 78, 13, 14), Icon::Close, false, what) {
            if searching {
                self.query.clear();
                self.scroll = 0;
                ui.focus = 0;
                ui.sounds.push(Sfx::Tap);
            } else {
                self.toggle(ui);
            }
        }

        // Goods.
        let far = (full - grid.h).max(0);
        if on && ui.wheel != 0 {
            self.scroll -= ui.wheel * ch;
            ui.wheel = 0;
        }
        self.scroll = self.scroll.clamp(0, far);
        ui.c.set_clip(grid);
        for (i, g) in goods.iter().enumerate() {
            let i = i as i32;
            let r = rect(grid.x + i % cols * cw, grid.y + i / cols * ch - self.scroll, cw, ch).inset(1);
            if r.y + r.h < grid.y || r.y > grid.y + grid.h {
                continue;
            }
            let id = nid("good", i as usize) ^ (self.shelf as u64) << 32;
            let seen = grid.has(ui.m.0, ui.m.1);
            let hot = seen && ui.hover(id, r);
            let lit = p.pick.as_ref().is_some_and(|k| k.same(g));
            ui.c.soft(r, INK);
            ui.c.soft(r.inset(1), solid(if lit { 0xb0451a } else if hot { 0x7a5236 } else { 0x43291f }));
            ui.c.soft(r.inset(3), solid(if lit { 0x7a2a1c } else if hot { 0x543427 } else { 0x33201c }));
            if lit {
                ui.c.frame(r, solid(pal::AMBER));
            }
            if folk {
                stand_in(&mut ui.c, g.pic(), rect(r.x + 3, r.y + 2, r.w - 6, r.h - 14), 255);
                ui.c.centered(r.x + r.w / 2, r.y + r.h - 11, &cut(first_word(g.name()), r.w - 2), TEXT);
            } else {
                ui.c.sprite_in(g.pic(), r.inset(3), 255);
            }
            if !hot {
                continue;
            }
            match g {
                Pick::Item(k) => {
                    let i = &items()[*k as usize];
                    ui.say_left(g.name(), i.desc, rect(x, r.y, STALL_W, r.h));
                    ui.note(i.extra.map_or("", |e| e.from));
                }
                Pick::Clip(c) => {
                    let words = if c.from.is_empty() { "One of your keepsakes. Right-click to throw it away." } else { "" };
                    ui.say_left(g.name(), words, rect(x, r.y, STALL_W, r.h));
                    ui.note(&c.from);
                }
            }
            if ui.press(id, r) {
                p.choose(if lit { None } else { Some(g.clone()) });
                self.lifted = !lit;
                ui.focus = 0;
                ui.sounds.push(Sfx::Tap);
            }
            if ui.rhit {
                if let Pick::Clip(c) = g {
                    if c.from.is_empty() {
                        asks.push(Ask::Bin(c.name.clone()));
                    }
                }
            }
        }
        ui.c.no_clip();
        if far > 0 {
            let bar = rect(grid.x + grid.w - 1, grid.y, 3, grid.h);
            ui.c.rect(bar, alpha(0x120a10, 200));
            let long = (grid.h * grid.h / full).max(12);
            ui.c.rect(rect(bar.x, grid.y + (grid.h - long) * self.scroll / far, 3, long), solid(pal::AMBER));
        }
        if goods.is_empty() {
            let text = if searching { "Nothing like that here." } else { "Right-click something you built and choose Keep." };
            ui.prose(grid.x + 4, grid.y + 4, grid.w - 8, text, solid(0xb98556));
        }

        // Dragged out of the stall and dropped somewhere: put it there.
        if self.lifted && !ui.down {
            self.lifted = false;
            if ui.up && !on && p.pick.is_some() && !ui.over {
                p.place(p.g.cursor, false);
                ui.sounds.push(Sfx::Spawn);
            }
        }
    }
}

fn first_word(s: &str) -> &str {
    s.split(' ').next().unwrap_or(s)
}

fn shelf_name(s: Shelf) -> &'static str {
    match s {
        Shelf::Keeps => "Keepsakes",
        Shelf::Of(c) => c.name(),
    }
}

/// Striped cloth with a scalloped edge.
pub fn awning(ui: &mut Ui, x: i32, y: i32, w: i32) {
    let n = (w / 13).max(1);
    ui.c.rect(rect(x, y, w, 2), INK);
    ui.c.rect(rect(x, y + 1, w, 2), solid(pal::WOOD[2]));
    for i in 0..n {
        let (a, b) = (x + w * i / n, x + w * (i + 1) / n);
        let (hi, mid, low) = if i % 2 == 0 { (0xf59038, 0xdd6a22, 0xa8461a) } else { (0xfff3d6, 0xecd9b0, 0xc6a274) };
        for (k, cut) in [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 2, 4].into_iter().enumerate() {
            let k = k as i32;
            let c = if k < 2 { hi } else if k < 8 { mid } else { low };
            ui.c.rect(rect(a + cut, y + 3 + k, b - a - cut * 2, 1), solid(c));
            if cut > 0 {
                ui.c.dot(a + cut - 1, y + 3 + k, INK);
                ui.c.dot(b - cut, y + 3 + k, INK);
            }
        }
        ui.c.rect(rect(a + 5, y + 16, b - a - 10, 1), INK);
    }
    ui.c.rect(rect(x - 1, y, 1, 13), INK);
    ui.c.rect(rect(x + w, y, 1, 13), INK);
}

/// The belt of tools along the bottom edge.
pub fn belt(ui: &mut Ui, p: &mut Play, right: i32) {
    let n = BELT.len() as i32;
    let w = n * 22 + 10;
    let x = ((ui.c.w - right - w) / 2).max(4);
    let y = ui.c.h - 30;
    let r = rect(x, y, w, 26);
    ui.area(r);
    // Leather with stitches and a buckle hole at either end.
    ui.c.soft(rect(x + 1, y + 2, w, 26), alpha(0x0c0812, 90));
    ui.c.soft(r, INK);
    ui.c.soft(r.inset(1), solid(0x6f4a35));
    ui.c.rect(rect(x + 2, y + 1, w - 4, 1), solid(0x96694a));
    ui.c.rect(rect(x + 2, y + 24, w - 4, 1), solid(0x4a2f27));
    for i in (x + 4..x + w - 4).step_by(5) {
        ui.c.rect(rect(i, y + 2, 2, 1), solid(0xd9ab78));
        ui.c.rect(rect(i, y + 23, 2, 1), solid(0xb98556));
    }
    for (i, t) in BELT.iter().enumerate() {
        let r = rect(x + 6 + i as i32 * 22, y + 3, 20, 20);
        if ui.tool(nid("belt", i), r, t.icon, p.tool == t.tool && p.pick.is_none(), (t.name, t.desc, t.key)) {
            p.equip(t.tool);
        }
    }
    // Whatever is about to be placed sits just above the belt.
    if let Some(k) = p.pick.clone() {
        let name = k.name().to_string();
        let liquid = p.pouring().is_some();
        let long = font::width(&name);
        let w = long + 40 + if liquid { 74 } else { 0 };
        let r = rect(ui.c.w / 2 - right / 2 - w / 2, y - 23, w, 19);
        ui.paper(r);
        ui.c.sprite_in(k.pic(), rect(r.x + 3, r.y + 2, 18, 15), 255);
        ui.c.text(r.x + 24, r.y + 5, &name, DARK);
        let on = ui.area(r);
        if liquid {
            // From a trickle to a deluge. Squared, so that small amounts are still easy to set.
            const MOST: f32 = 100.0;
            let at = ((p.flow - 1.0) / (MOST - 1.0)).max(0.0).sqrt();
            let to = ui.slider(uid("flow"), rect(r.x + 31 + long, r.y + 6, 66, 8), at);
            if to != at {
                p.flow = 1.0 + (MOST - 1.0) * to * to;
            }
            if on {
                ui.say("How much", "Hold the mouse button in the world to pour.", "", r);
            }
        }
        if ui.click(uid("unpick"), rect(r.x + r.w - 14, r.y + 2, 12, 15)) {
            p.choose(None);
            ui.sounds.push(Sfx::Tap);
        }
        ui.icon(Icon::Close, r.x + r.w - 11, r.y + 6, solid(0x9a5a3a));
    }
}

/// Time, undo and world settings, on a board in the top left corner.
pub fn signpost(ui: &mut Ui, p: &mut Play, rules_open: &mut bool, asks: &mut Vec<Ask>) {
    let n = 6;
    let r = rect(5, 5, n * 20 + 7, 24);
    ui.area(r);
    ui.c.soft(rect(r.x + 1, r.y + 2, r.w, r.h), alpha(0x0c0812, 90));
    ui.c.soft(r, INK);
    ui.c.soft(r.inset(1), solid(pal::WOOD[1]));
    ui.c.rect(rect(r.x + 2, r.y + 1, r.w - 4, 1), solid(pal::WOOD[3]));
    ui.c.rect(rect(r.x + 2, r.y + 11, r.w - 4, 1), solid(pal::WOOD[0]));
    for x in [r.x + 2, r.x + r.w - 4] {
        ui.c.rect(rect(x, r.y + 5, 2, 2), solid(pal::STEEL[3]));
        ui.c.rect(rect(x, r.y + 17, 2, 2), solid(pal::STEEL[3]));
    }
    let at = |i: i32| rect(r.x + 5 + i * 20, r.y + 3, 18, 18);
    let (icon, tip) = if p.paused { (Icon::Go, "Go on") } else { (Icon::Pause, "Stop time") };
    if ui.tool(uid("pause"), at(0), icon, p.paused, (tip, "Things can still be moved and built while time stands still.", "Space")) {
        p.pause(asks);
    }
    if ui.tool(uid("slow"), at(1), Icon::Slow, p.slow, ("Slow motion", "", "T")) {
        p.slow = !p.slow;
        ui.sounds.push(if p.slow { Sfx::Slow } else { Sfx::Fast });
    }
    if ui.tool(uid("undo"), at(2), Icon::Undo, false, ("Undo", "Takes back whatever you made, tied or removed last.", "Z")) {
        match p.undo() {
            Some(s) => {
                ui.sounds.push(Sfx::Undo);
                asks.push(Ask::Say(s));
            }
            None => asks.push(Ask::Nope("Nothing to undo".into())),
        }
    }
    if ui.tool(uid("sweep"), at(3), Icon::Trash, false, ("Sweep up", "Removes everything. Undo brings it back.", "")) {
        if p.sweep() > 0 {
            ui.sounds.push(Sfx::Erase);
            asks.push(Ask::Say("All swept up".into()));
        } else {
            asks.push(Ask::Nope("It's empty already".into()));
        }
    }
    if ui.tool(uid("world"), at(4), Icon::World, *rules_open, ("World", "Gravity, daylight and house rules.", "")) {
        *rules_open = !*rules_open;
    }
    if ui.tool(uid("menu"), at(5), Icon::Gear, false, ("Menu", "Save, load, settings, other places.", "Esc")) {
        asks.push(Ask::Menu);
    }
    if *rules_open {
        rules(ui, p, rect(r.x, r.y + r.h + 4, 168, 104));
    }
}

fn rules(ui: &mut Ui, p: &mut Play, r: Rect) {
    ui.panel(r);
    let g = &mut p.g.rules;
    let x = r.x + 8;
    let row = |i: i32| r.y + 8 + i * 15;
    let text = match g.gravity {
        v if v.abs() < 0.04 => "none".to_string(),
        v if v < 0.0 => format!("{:.1}\u{d7} up", -v),
        v => format!("{v:.1}\u{d7}"),
    };
    ui.c.text(x, row(0), "Gravity", TEXT);
    ui.c.text(r.x + r.w - 32, row(0), &text, DIM);
    // -1 to 3 with a soft notch at normal and at nothing.
    let v = ui.slider(uid("gravity"), rect(x + 48, row(0), 70, 8), (g.gravity + 1.0) / 4.0) * 4.0 - 1.0;
    if (v - g.gravity).abs() > 1e-3 {
        g.gravity = [0.0, 1.0].into_iter().find(|n| (v - n).abs() < 0.09).unwrap_or(v);
    }
    ui.c.text(x, row(1), "Daylight", TEXT);
    ui.c.text(r.x + r.w - 32, row(1), &format!("{:.0}%", g.day * 100.0), DIM);
    g.day = ui.slider(uid("day"), rect(x + 48, row(1), 70, 8), g.day);
    for (i, (name, on)) in [("Folk wander about", &mut g.wander), ("Nothing breaks", &mut g.unbreakable)].into_iter().enumerate() {
        let y = row(2 + i as i32) + 1;
        ui.c.text(x, y, name, TEXT);
        *on = ui.switch(nid("rule", i), r.x + r.w - 33, y - 1, *on);
    }
    if ui.button(uid("reset rules"), rect(x, r.y + r.h - 23, 74, 16), "Back to normal", Look::Plum) {
        let old = *g;
        *g = Rules { juice: old.juice, shake: old.shake, debris: old.debris, ..Rules::default() };
    }
}

/// Everything worth knowing about the thing under the pointer.
pub fn card(ui: &mut Ui, p: &Play, right: i32) {
    let Some(id) = p.target() else { return };
    // In a small window the belt reaches into this corner, so the card sits above it.
    let lift = if (ui.c.w - right - (BELT.len() as i32 * 22 + 10)) / 2 < 145 { 30 } else { 0 };
    if !p.g.objs[id as usize].real() {
        return;
    }
    let o = &p.g.objs[id as usize];
    let name = p.name_of(id);
    let bar = |ui: &mut Ui, x: i32, y: i32, what: &str, v: f32, c: u32| {
        ui.c.text(x, y, what, DIM);
        ui.c.rect(rect(x + 30, y + 1, 48, 5), INK);
        ui.c.rect(rect(x + 31, y + 2, 46, 3), solid(0x43305a));
        let w = (clamp01(v) * 46.0).round() as i32;
        ui.c.rect(rect(x + 31, y + 2, w, 3), solid(c));
        ui.c.rect(rect(x + 31, y + 2, w, 1), solid(mix(c, 0xffffff, 0.35)));
    };
    let warmth = |t: f32| if t > 60.0 { 0xff9a5a } else if t < 0.0 { 0x9ad0f8 } else { 0xa793b8 };
    if let Some((f, _)) = p.g.limb(id).filter(|&(f, part)| p.g.folks[f].has(part)) {
        let k = &p.g.folks[f];
        let sp = k.species();
        let r = rect(5, ui.c.h - 67 - lift, 134, 62);
        ui.panel(r);
        figure(ui, p, f, r.x + 6, r.y + 8, id);
        let x = r.x + 42;
        ui.c.text(x, r.y + 6, &name, TEXT);
        ui.c.text(x, r.y + 16, k.state(), solid(if !sp.living || k.lit { pal::AMBER } else { 0x8a7a94 }));
        if sp.living {
            bar(ui, x, r.y + 28, "Glow", k.wick, pal::GLOW);
            bar(ui, x, r.y + 38, "Juice", k.sap, sp.juice);
        }
        let notes = switched(p, id);
        if !notes.is_empty() {
            ui.c.text(x + 34, r.y + 49, &notes.join(", "), solid(pal::AMBER));
        }
        let t = k.part.iter().filter(|&&i| i != NONE).map(|&i| p.g.objs[i as usize].temp).fold(20.0f32, |a, t| if (t - 20.0).abs() > (a - 20.0).abs() { t } else { a });
        ui.c.text(x, r.y + 49, &format!("{t:.0}\u{b0}C"), solid(warmth(t)));
        return;
    }
    let state = if o.fire > 0.05 {
        "On fire"
    } else if o.frost > 0.6 {
        "Frozen"
    } else if p.g.phys.bodies[id as usize].pinned {
        "Held in place"
    } else if o.live() && usable(&o.act()) {
        "Running"
    } else if o.oil > 0.2 {
        "Soaked in oil"
    } else if o.wet > 0.4 {
        "Wet"
    } else if let Some(pl) = p.g.plant_at(id).filter(|pl| pl.g < 1.0) {
        if pl.water > 0.0 { "Growing well" } else { "Growing, thirsty" }
    } else {
        ""
    };
    let mut notes = switched(p, id);
    if !state.is_empty() {
        notes.insert(0, state);
    }
    let notes = notes.join(", ");
    let kg = p.g.phys.bodies[id as usize].mass;
    let left = format!("{kg:.0} kg  {:.0}\u{b0}C", o.temp);
    let w = (font::width(&name) + 16).max(font::width(&left) + font::width(&notes) + 24).max(104);
    let r = rect(5, ui.c.h - 35 - lift, w, 30);
    ui.panel(r);
    ui.c.text(r.x + 7, r.y + 6, &name, TEXT);
    ui.c.text(r.x + 7, r.y + 17, &left, solid(warmth(o.temp)));
    let x = r.x + 7 + font::width(&left) + 8;
    ui.c.text(x, r.y + 17, &notes, solid(pal::AMBER));
}

/// What the player has switched off about a thing.
fn switched(p: &Play, id: Id) -> Vec<&'static str> {
    let ghost = p.g.phys.bodies[id as usize].ghost.then_some("no collision");
    let light = p.g.objs[id as usize].weightless.then_some("no weight");
    ghost.into_iter().chain(light).collect()
}

/// Little figure that shows how each part is doing.
fn figure(ui: &mut Ui, p: &Play, f: usize, x: i32, y: i32, on: Id) {
    const BOX: [(i32, i32, i32, i32); COUNT] = [
        (10, 0, 10, 9),
        (10, 10, 10, 6),
        (10, 16, 10, 5),
        (10, 21, 10, 4),
        (21, 10, 4, 7),
        (21, 17, 4, 7),
        (5, 10, 4, 7),
        (5, 17, 4, 7),
        (16, 26, 4, 7),
        (16, 33, 4, 7),
        (16, 40, 6, 3),
        (10, 26, 4, 7),
        (10, 33, 4, 7),
        (8, 40, 6, 3),
    ];
    let k = &p.g.folks[f];
    for (i, &(bx, by, w, h)) in BOX.iter().enumerate() {
        let r = rect(x + bx, y + by, w, h);
        ui.c.rect(rect(r.x - 1, r.y - 1, w + 2, h + 2), INK);
        if !k.has(i) {
            ui.c.rect(r, solid(0x33264a));
            continue;
        }
        let hp = clamp01(k.hp[i]);
        let c = if hp > 0.5 { mix(0xffd75e, 0x74a748, (hp - 0.5) * 2.0) } else { mix(0xb93a36, 0xffd75e, hp * 2.0) };
        ui.c.rect(r, solid(c));
        ui.c.rect(rect(r.x, r.y, w, 1), solid(mix(c, 0xffffff, 0.3)));
        if k.leak[i] > 0.01 && (ui.t * 3.0).fract() < 0.5 {
            ui.c.rect(rect(r.x + w / 2 - 1, r.y + h / 2 - 1, 2, 2), solid(k.species().juice));
        }
        if k.part[i] == on {
            ui.c.frame(rect(r.x - 1, r.y - 1, w + 2, h + 2), solid(pal::CREAM));
        }
    }
    if k.has(HEAD) && k.lit {
        let c = solid(0x3a1a10);
        for ex in [12, 17] {
            ui.c.rect(rect(x + ex, y + 3, 2, 2), c);
        }
        ui.c.rect(rect(x + 12, y + 6, 6, 1), c);
    }
}

/// What the slider of a thing changes, if anything.
fn dialled(a: &Act, dial: f32) -> Option<String> {
    Some(match a {
        Act::Motor | Act::Piston | Act::Conveyor | Act::Saw | Act::Blender | Act::Ticker | Act::Truck | Act::Servo | Act::Winch | Act::Hatch | Act::Piano => "Speed".into(),
        Act::Eye | Act::HeatEye | Act::Turret => "Range".into(),
        Act::Hover | Act::Levitator => "Height".into(),
        Act::Blower | Act::Thruster | Act::Magnet | Act::Spring | Act::Plate(_) | Act::Press | Act::Balloon | Act::Siren | Act::Coil | Act::Tap(_) | Act::Sprinkler(_) | Act::Pump | Act::Rotor | Act::HeatLamp | Act::Vacuum => "Strength".into(),
        Act::Gun(g) if g.ammo == Ammo::Stream => "Strength".into(),
        Act::Delay => format!("{dial:.1} s"),
        Act::Radio => format!("Channel {}", gear2::notch(dial, gear2::CHANNELS) + 1),
        Act::Keys => format!("Key {}", gear2::KEYS[gear2::notch(dial, gear2::KEYS.len())]),
        Act::Chime => format!("Note {}", gear2::note_name(dial)),
        _ => return None,
    })
}

/// The menu on a thing. Returns the area it covers.
pub fn menu(ui: &mut Ui, p: &mut Play, asks: &mut Vec<Ask>) -> Option<Rect> {
    let m = p.menu?;
    let mut list: Vec<(Icon, String, Cmd)> = Vec::new();
    let mut add = |i: Icon, s: &str, c: Cmd| list.push((i, s.to_string(), c));
    let title;
    let mut dial = None;
    let mut tank = None;
    if let Some((tie, jgen, a, b)) = m.link {
        if !p.g.links.iter().any(|l| l.tie == tie && l.jgen == jgen && l.a == a && l.b == b) {
            p.menu = None;
            return None;
        }
        title = match tie {
            Tie::Rope => "Rope",
            Tie::Rod => "Rod",
            Tie::Spring => "Spring",
            Tie::Weld => "Weld",
            Tie::Hinge => "Hinge",
            Tie::Bond => "Glue",
            _ => "Signal wire",
        }
        .to_string();
        add(Icon::Untie, "Remove it", Cmd::Snip);
    } else {
        let Some(id) = m.who.and_then(|r| p.g.get(r)) else {
            p.menu = None;
            return None;
        };
        title = p.name_of(id);
        let o = &p.g.objs[id as usize];
        let act = o.act();
        let pinned = p.g.phys.bodies[id as usize].pinned;
        let folk = p.g.limb(id).filter(|&(f, part)| p.g.folks[f].has(part));
        if let Some((f, _)) = folk {
            let k = &p.g.folks[f];
            if k.held.iter().any(|&h| h != NONE) {
                add(Icon::Power, "Use what they hold", Cmd::Use);
                add(Icon::Down, "Let go of it", Cmd::Drop);
            }
            if k.species().living {
                match k.order {
                    Order::Walk(_) => add(Icon::Pause, "Stand still", Cmd::Stay),
                    _ => {
                        add(Icon::WalkL, "Walk left", Cmd::Left);
                        add(Icon::WalkR, "Walk right", Cmd::Right);
                    }
                }
                if k.order == Order::Sit { add(Icon::Go, "Get up", Cmd::Stay) } else { add(Icon::Sit, "Sit down", Cmd::Sit) }
                if k.order == Order::Limp { add(Icon::Go, "Wake up", Cmd::Stay) } else { add(Icon::Limp, "Go limp", Cmd::Limp) }
            }
            add(Icon::Heal, "Patch up", Cmd::Mend);
        } else {
            if usable(&act) {
                let name = match act {
                    Act::Gun(_) => "Fire",
                    Act::Bomb(_) => "Set it off",
                    Act::Button | Act::Duck => "Press",
                    Act::Bell | Act::Chime => "Ring",
                    Act::Balloon | Act::WaterBomb => "Pop",
                    Act::Flask(_) if !o.holds().is_some_and(|k| liquid::liquids()[k as usize].burns()) => "Break it",
                    Act::Flask(_) if o.on => "Put it out",
                    Act::Flask(_) | Act::Smoke | Act::Flare => "Light it",
                    Act::Gas => "Open the valve",
                    Act::Piano if o.on => "Stop playing",
                    Act::Piano => "Play",
                    _ if o.on => "Switch off",
                    _ => "Switch on",
                };
                add(Icon::Power, name, Cmd::Use);
            }
            if grip_of(o).is_some() && p.g.holder(id).is_none() {
                add(Icon::Give, "Hand it over", Cmd::Give);
            }
            dial = dialled(&act, o.dial).map(|s| (id, s));
            if o.holds().is_some() && o.item().is_some_and(|i| i.refills()) {
                tank = Some(id);
            }
        }
        add(Icon::Pin, if pinned { "Unfreeze" } else { "Freeze in place" }, Cmd::Freeze);
        if folk.is_some() {
            add(Icon::Pin, if pinned { "Unfreeze all" } else { "Freeze all" }, Cmd::FreezeAll);
        }
        add(Icon::Ghost, if p.g.phys.bodies[id as usize].ghost { "Collision on" } else { "Collision off" }, Cmd::Ghost);
        add(Icon::Feather, if o.weightless { "Weight on" } else { "Weight off" }, Cmd::Float);
        add(Icon::Flip, "Turn around", Cmd::Flip);
        add(Icon::Flame, "Set alight", Cmd::Ignite);
        if p.g.links.iter().any(|l| !matches!(l.tie, Tie::Grip | Tie::Stab) && p.g.unit(id).iter().any(|&i| l.a == i || l.b == i)) {
            add(Icon::Untie, "Untie", Cmd::Untie);
        }
        add(Icon::Clone, "Copy", Cmd::Copy);
        add(Icon::Star, "Keep", Cmd::Keep);
        add(Icon::Lens, if p.follow.is_some() { "Stop following" } else { "Follow" }, Cmd::Follow);
        add(Icon::Trash, "Delete", Cmd::Delete);
    }

    let cols = if list.len() > 5 { 2 } else { 1 };
    let rows = (list.len() as i32 + cols - 1) / cols;
    const CW: i32 = 100;
    let w = (cols * CW + 8).max(font::width(&title) + 20);
    let drops = if tank.is_some() { liquid::liquids().len() as i32 } else { 0 };
    let across = (w - 12) / 14;
    let drop_rows = (drops + across - 1) / across;
    let h = 20 + rows * 14 + 5 + if dial.is_some() { 15 } else { 0 } + if drops > 0 { drop_rows * 14 + 3 } else { 0 };
    let grow = smooth((ui.t - m.born) * 9.0);
    let r = rect((m.at.0 + 4).min(ui.c.w - w - 4).max(4), (m.at.1 - 10).min(ui.c.h - h - 4).max(4), w, (h as f32 * (0.4 + 0.6 * grow)) as i32);
    ui.panel(r);
    ui.c.rect(rect(r.x + 1, r.y + 1, r.w - 2, 13), solid(0xc85a1e));
    ui.c.rect(rect(r.x + 1, r.y + 14, r.w - 2, 1), INK);
    ui.c.label(r.x + 6, r.y + 3, &title, TEXT);
    if grow < 0.6 {
        return Some(r);
    }
    let mut y = r.y + 18;
    if let Some(id) = tank {
        let now = p.g.objs[id as usize].holds();
        for k in 0..drops {
            let q = rect(r.x + 6 + k % across * 14, y + k / across * 14, 13, 13);
            let l = &liquid::liquids()[k as usize];
            let key = nid("fill", k as usize);
            let go = ui.press(key, q);
            let on = now == Some(k as u16);
            let over = ui.hover(key, q);
            ui.c.soft(q, if on { solid(pal::CREAM) } else if over { solid(0x8a6ab0) } else { INK });
            ui.c.soft(rect(q.x + 1, q.y + 1, 11, 11), solid(l.color));
            ui.c.rect(rect(q.x + 3, q.y + 3, 3, 1), solid(mix(l.color, 0xffffff, 0.6)));
            if over {
                ui.say(l.name, l.desc, "", q);
            }
            if go {
                p.obey(Cmd::Fill(k as u16), &m, asks);
            }
        }
        y += drop_rows * 14 + 3;
    }
    if let Some((id, name)) = dial {
        ui.c.text(r.x + 7, y + 2, &name, DIM);
        let o = &mut p.g.objs[id as usize];
        // The middle is normal, the ends are a third and three times as strong.
        let v = 0.5 + o.dial.max(0.01).ln() / (2.0 * 3f32.ln());
        let n = ui.slider(uid("dial"), rect(r.x + 58, y + 2, r.w - 72, 8), v);
        if (n - v).abs() > 1e-3 {
            let n = if (n - 0.5).abs() < 0.04 { 0.5 } else { n };
            o.dial = 3f32.powf(2.0 * n - 1.0);
            p.g.phys.wake(id);
        }
        y += 15;
    }
    for (i, (icon, name, cmd)) in list.into_iter().enumerate() {
        let (cx, cy) = (i as i32 / rows, i as i32 % rows);
        let q = rect(r.x + 4 + cx * CW, y + cy * 14, CW - 1, 13);
        let id = nid("menu", i);
        let go = ui.press(id, q);
        if ui.hover(id, q) || go {
            ui.c.soft(q, solid(if cmd == Cmd::Delete { 0x8a2a2e } else { 0x614682 }));
        }
        let s = art(icon);
        ui.icon(icon, q.x + 3 + (9 - s.w) / 2, q.y + 2, solid(if cmd == Cmd::Delete { 0xff9a88 } else { pal::AMBER }));
        ui.c.text(q.x + 16, q.y + 3, &name, TEXT);
        if go {
            ui.sounds.push(Sfx::Tap);
            p.menu = None;
            p.obey(cmd, &m, asks);
            return Some(r);
        }
    }
    Some(r)
}

/// What to try first. Each hint goes away once it has been followed.
pub fn hints(ui: &mut Ui, p: &Play, set: &mut Settings, right: i32) {
    const STEPS: [(&str, &str, u32); 7] = [
        ("Tab", "opens the stall. Pick somebody from it.", did::CHOSE),
        ("Click", "an empty spot to put them down.", did::PLACED),
        ("Drag", "them around, or give them a good throw.", did::DRAGGED),
        ("Drop", "a blade or gun onto a hand and they will hold it.", did::GAVE),
        ("F", "uses whatever you point at. Hold it to keep firing.", did::USED),
        ("Right-click", "anything for more.", did::MENU),
        ("A or D", "turns whatever you hold. H shows every key.", did::TURNED),
    ];
    while (set.learnt as usize) < STEPS.len() && p.did & STEPS[set.learnt as usize].2 != 0 {
        set.learnt += 1;
        ui.sounds.push(Sfx::Tap);
        if set.learnt as usize == STEPS.len() {
            ui.sounds.push(Sfx::Save);
        }
    }
    let Some((key, text, _)) = STEPS.get(set.learnt as usize) else { return };
    let w = font::width(key) + 13 + font::width(text) + 48;
    let bob = ((ui.t * 2.4).sin() * 1.4).round() as i32;
    let r = rect((ui.c.w - right - w) / 2, 34 + bob, w, 21);
    ui.area(r);
    ui.paper(r);
    let k = ui.keycap(r.x + 6, r.y + 4, key);
    ui.c.text(r.x + 11 + k, r.y + 6, text, DARK);
    let n = format!("{}/{}", set.learnt + 1, STEPS.len());
    ui.c.text(r.x + r.w - 32, r.y + 6, &n, solid(0xa38059));
    let x = rect(r.x + r.w - 14, r.y + 4, 11, 13);
    if ui.click(uid("no hints"), x) {
        set.learnt = STEPS.len() as u32;
        ui.sounds.push(Sfx::Close);
    }
    if ui.area(x) {
        ui.say("No more hints", "", "", x);
    }
    ui.icon(Icon::Close, x.x + 2, x.y + 3, solid(0x9a5a3a));
}

/// What things say out loud, in bubbles above them. `k` = window pixels for one of ours.
pub fn words(ui: &mut Ui, p: &Play, k: f32) {
    let (w, h) = (ui.c.w, ui.c.h);
    for s in &p.g.words {
        let q = p.to_window(s.at - v2(0.0, s.up)) / k;
        if q.x < -60.0 || q.y < -20.0 || q.x > w as f32 + 60.0 || q.y > h as f32 + 40.0 {
            continue;
        }
        let lines = font::wrap(&s.text, 150);
        let wide = lines.iter().map(|l| font::width(l)).max().unwrap_or(0) + 11;
        let high = lines.len() as i32 * font::LINE + 7;
        let fade = (clamp01(s.left * 3.0) * 255.0) as u32;
        let (qx, qy) = (q.x as i32, q.y as i32);
        let r = rect((qx - wide / 2).clamp(3, (w - wide - 3).max(3)), (qy - high - 7).max(3), wide, high);
        ui.c.soft(r, alpha(pal::INK, fade));
        ui.c.soft(r.inset(1), alpha(0xfff6e0, fade));
        // The little tail that says who it was.
        let tail = qx.clamp(r.x + 5, r.x + r.w - 6);
        for (i, n) in [3, 2, 1, 0].into_iter().enumerate() {
            let y = r.y + r.h - 1 + i as i32;
            ui.c.rect(rect(tail - n - 1, y, n * 2 + 3, 1), alpha(pal::INK, fade));
            ui.c.rect(rect(tail - n, y, n * 2 + 1, 1), alpha(0xfff6e0, if i == 3 { 0 } else { fade }));
        }
        for (i, l) in lines.iter().enumerate() {
            ui.c.text(r.x + 6, r.y + 4 + i as i32 * font::LINE, l, alpha(0x33221d, fade));
        }
    }
}

/// Small signs: time stopped, slow motion, following. And the way back to the Workshop.
pub fn signs(ui: &mut Ui, p: &Play, shop: bool, asks: &mut Vec<Ask>) {
    let mut x = 140;
    if shop {
        let s = "Workshop";
        let r = rect(x, 9, font::width(s) + 27, 15);
        let go = ui.click(uid("to the workshop"), r);
        let on = ui.hover(uid("to the workshop"), r);
        ui.c.soft(r, INK);
        ui.c.soft(r.inset(1), solid(if on { 0xef7e2c } else { 0xc85a1e }));
        ui.keycap(r.x + 2, r.y + 1, "M");
        ui.c.label(r.x + 20, r.y + 3, s, TEXT);
        if go {
            asks.push(Ask::Open(Page::Workshop));
        }
        x += r.w + 3;
    }
    let mut tag = |ui: &mut Ui, s: &str, c: u32| {
        let w = font::width(s) + 12;
        ui.c.soft(rect(x, 9, w, 15), INK);
        ui.c.soft(rect(x + 1, 10, w - 2, 13), solid(c));
        ui.c.label(x + 6, 12, s, TEXT);
        x += w + 3;
    };
    if p.paused && (ui.t * 1.6).fract() < 0.75 {
        tag(ui, "Time stopped", 0xb93a36);
    } else if p.slow && !p.paused {
        tag(ui, "Slow motion", 0x4a6cb8);
    }
    if p.follow.is_some() {
        tag(ui, "Following", 0x46805a);
    }
}

/// Speed figures.
pub fn figures(ui: &mut Ui, p: &Play, fps: f32, frame_us: f32) {
    let s = &p.g.phys.stats;
    let bodies = p.g.ids().count();
    let lines = [
        format!("{fps:.0} frames a second"),
        format!("{:.2} ms a frame", frame_us / 1000.0),
        format!("{:.2} ms ticks ({:.2} physics)", p.step_us / 1000.0, p.g.cost.phys / 1000.0),
        format!("{:.2} ms picture", p.draw_us / 1000.0),
        format!("{bodies} things, {} moving", s.awake),
        format!("{} contacts, {} bits", s.contacts, p.g.bits.len()),
    ];
    let w = lines.iter().map(|l| font::width(l)).max().unwrap_or(0) + 10;
    let r = rect(5, 34, w, lines.len() as i32 * 10 + 7);
    ui.c.soft(r, alpha(0x120d18, 170));
    for (i, l) in lines.iter().enumerate() {
        ui.c.text(r.x + 5, r.y + 4 + i as i32 * 10, l, solid(0xd8f0c8));
    }
}
