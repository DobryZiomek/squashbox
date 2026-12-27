//! The title screen and every full-size menu.

use super::hud;
use super::icons::Icon;
use super::logo;
use super::play::{Play, CARD};
use super::plot::{self, Plot};
use super::store::{ago, Settings};
use super::ui::*;
use super::modlist::{self, Rack};
use super::workshop::{self, Workshop};
use super::{Ask, Chore, Go, Input};
use crate::audio::{Sfx, Tune};
use crate::game::maps;
use crate::gfx::canvas::*;
use crate::gfx::font;
use crate::gfx::pix::*;
use crate::mods::{Home, Mod};
use std::sync::{Arc, OnceLock};
use std::time::SystemTime;

#[derive(Clone, Debug, PartialEq)]
pub enum Page {
    Pause,
    Maps,
    Scenes,
    Settings,
    Help,
    Mods,
    Workshop,
    /// A new place begins.
    Plot,
    /// Building a place, right in the middle of it.
    Builder,
    /// Really throw this away?
    Bin { name: String, what: Rubbish },
}

/// Things one can throw away.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rubbish {
    Scene,
    Keepsake,
    Mod,
    /// One place of a mod, by its key.
    Place,
}

/// A saved scene in the list.
pub struct Card {
    pub name: String,
    pub when: SystemTime,
    pub pic: Option<Sprite>,
    pub map: usize,
}

pub struct Shared<'a> {
    pub set: &'a mut Settings,
    pub cards: &'a [Card],
    pub maps: &'a [Arc<OnceLock<Sprite>>],
    /// Name being typed for a new scene.
    pub name: &'a mut String,
    /// Seed for a place that gets made up from one.
    pub number: &'a mut String,
    pub scroll: &'a mut i32,
    pub playing: bool,
    pub here: usize,
    /// What the place we are in was made from, if it was made up.
    pub seed: u32,
    pub mods: &'a mut Vec<Mod>,
    pub rack: &'a mut Rack,
    pub shop: &'a mut Option<Box<Workshop>>,
    pub plot: &'a mut Plot,
    /// Somebody is building the place that can be seen, whatever is open on top of that.
    pub building: bool,
    pub play: &'a mut Play,
    /// Window pixels per interface pixel.
    pub scale: f32,
    pub inp: &'a Input,
    pub asks: &'a mut Vec<Ask>,
}

/// Darken whatever is behind a menu.
pub(super) fn shade(ui: &mut Ui) {
    let r = rect(0, 0, ui.c.w, ui.c.h);
    ui.c.rect(r, alpha(0x140c1c, 150));
    ui.over = true;
}

pub(super) fn middle(ui: &Ui, w: i32, h: i32) -> Rect {
    rect((ui.c.w - w) / 2, ((ui.c.h - h) / 2).max(2), w, h)
}

/// A small cross in the corner of a sheet.
pub(super) fn cross(ui: &mut Ui, r: Rect, asks: &mut Vec<Ask>) {
    let q = rect(r.x + r.w - 17, r.y + 2, 14, 14);
    if ui.click(uid("cross"), q) {
        asks.push(Ask::Back);
    }
    let on = ui.area(q);
    ui.icon(Icon::Close, q.x + 3, q.y + 4, if on { solid(0xffffff) } else { solid(0xffd0a0) });
}

/// So many seconds after the title has appeared, its buttons are where they belong.
pub const READY: f32 = 1.75;

pub fn title(ui: &mut Ui, age: f32, resume: bool, asks: &mut Vec<Ask>) {
    let (w, h) = (ui.c.w, ui.c.h);
    let y = (h / 4).max(logo::HIGH + 14);
    logo::draw(&mut ui.c, w / 2, y, age);
    let show = smooth((age - 1.5) * 2.0);
    if show > 0.0 {
        let a = (show * 255.0) as u32;
        let s = "A sandbox full of living gourds and bad ideas";
        let x = w / 2 - font::width(s) / 2;
        ui.c.text(x + 1, y + 15, s, alpha(0x120d18, a * 3 / 4));
        ui.c.text(x, y + 14, s, alpha(0xffe8c2, a));
    }
    let mut list: Vec<(&str, Ask, Look)> = vec![("Play", Ask::Open(Page::Maps), Look::Pumpkin)];
    if resume {
        list.push(("Continue", Ask::Go(Go::Resume), Look::Pumpkin));
    }
    list.extend([
        ("Scenes", Ask::Open(Page::Scenes), Look::Plum),
        ("Mods", Ask::Open(Page::Mods), Look::Plum),
        ("Settings", Ask::Open(Page::Settings), Look::Plum),
        ("Keys", Ask::Open(Page::Help), Look::Plum),
        ("Quit", Ask::Go(Go::Quit), Look::Plum),
    ]);
    let n = list.len() as i32;
    let cols = if w >= n * 78 + 20 { n } else { (n + 1) / 2 };
    let rows = (n + cols - 1) / cols;
    let rise = ((1.0 - smooth((age - READY) * 1.8 + 1.0)) * 80.0) as i32;
    for (i, (name, ask, look)) in list.into_iter().enumerate() {
        let i = i as i32;
        let x = w / 2 - cols * 39 + i % cols * 78;
        let r = rect(x + 3, h - 24 - (rows - i / cols) * 24 + rise, 72, 20);
        if ui.button(nid("title", i as usize), r, name, look) {
            asks.push(ask);
        }
    }
    let v = concat!("v", env!("CARGO_PKG_VERSION"));
    ui.c.label(5, h - 12, v, alpha(0xf6ead0, 170));
    let s = "Free and open source";
    ui.c.label(w - font::width(s) - 5, h - 12, s, alpha(0xf6ead0, 170));
}

pub fn show(ui: &mut Ui, page: &Page, s: &mut Shared) {
    if *page != Page::Builder {
        shade(ui);
    }
    match page {
        Page::Pause => pause(ui, s),
        Page::Maps => pick_map(ui, s),
        Page::Scenes => scenes(ui, s),
        Page::Settings => settings(ui, s),
        Page::Help => help(ui, s),
        Page::Mods => modlist::show(ui, s),
        Page::Workshop => workshop::show(ui, s),
        Page::Plot => plot::show(ui, s),
        Page::Builder => workshop::build(ui, s),
        Page::Bin { name, what } => bin(ui, s, name, *what),
    }
}

fn pause(ui: &mut Ui, s: &mut Shared) {
    let place = maps::places();
    let mut list: Vec<(&str, Ask, Look)> = vec![
        ("Back to it", Ask::Back, Look::Pumpkin),
        ("Scenes", Ask::Open(Page::Scenes), Look::Plum),
        ("Other places", Ask::Open(Page::Maps), Look::Plum),
        ("Mods", Ask::Open(Page::Mods), Look::Plum),
        ("Settings", Ask::Open(Page::Settings), Look::Plum),
        ("Keys", Ask::Open(Page::Help), Look::Plum),
        ("Title screen", Ask::Go(Go::Title), Look::Plum),
        ("Quit", Ask::Go(Go::Quit), Look::Red),
    ];
    // In a place the player made, whatever stands around can stay there for good.
    let here = place.get(s.here).map_or("", |p| p.key);
    if s.building {
        list[0] = ("Back to building", Ask::Back, Look::Pumpkin);
        list[1] = ("The whole mod", Ask::Open(Page::Workshop), Look::Plum);
    } else if s.playing {
        if s.mods.iter().any(|m| m.home == Home::Mine && m.keys.contains(&here)) {
            list.insert(3, ("Keep as furniture", Ask::Mods(Chore::Furnish), Look::Plum));
        }
        // Only those of mods are made of words. Whoever is somewhere else can begin a new one.
        list.insert(3, if s.mods.iter().any(|m| m.keys.contains(&here)) { ("Edit this place", Ask::Mods(Chore::Build(here.into())), Look::Pumpkin) } else { ("Make a place", Ask::Open(Page::Plot), Look::Plum) });
    }
    let made_up = place.get(s.here).filter(|p| s.playing && p.wild);
    let r = middle(ui, 142, 46 + list.len() as i32 * 22 + if made_up.is_some() { 14 } else { 0 });
    let mut inner = body(ui, r, "Having a breather");
    if let Some(p) = made_up {
        ui.c.centered(r.x + r.w / 2, inner.y, &format!("{}, seed {}", p.name, s.seed), DIM);
        inner.y += 14;
    }
    for (i, (name, ask, look)) in list.into_iter().enumerate() {
        if ui.button(nid("pause", i), rect(inner.x, inner.y + i as i32 * 22, inner.w, 18), name, look) {
            s.asks.push(ask);
        }
    }
}

/// A sheet hanging under its own little awning.
pub(super) fn body(ui: &mut Ui, r: Rect, title: &str) -> Rect {
    let mut inner = ui.sheet(rect(r.x, r.y + 10, r.w, r.h - 10), "");
    hud::awning(ui, r.x - 4, r.y - 6, r.w + 8);
    // The cloth covers the ribbon's top edge, so the heading moves down a little.
    ui.c.label(r.x + 8, r.y + 14, title, TEXT);
    inner.y += 2;
    inner.h -= 2;
    inner
}

fn picture(ui: &mut Ui, r: Rect, pic: Option<&Sprite>) {
    match pic {
        Some(p) => ui.c.sprite(p, r.x, r.y),
        None => {
            ui.c.rect(r, solid(0x43305a));
            let dots = ["", ".", "..", "..."][(ui.t * 3.0) as usize % 4];
            ui.c.centered(r.x + r.w / 2, r.y + r.h / 2 - 5, dots, DIM);
        }
    }
}

/// A framed picture with a name under it.
fn frame(ui: &mut Ui, id: u64, r: Rect, pic: Option<&Sprite>, name: &str, note: &str, lit: bool) -> bool {
    let go = ui.click(id, r);
    let on = ui.hover(id, r);
    ui.c.soft(r, INK);
    ui.c.soft(r.inset(1), solid(if on { 0xdd6a22 } else if lit { 0x7658a0 } else { 0x43305a }));
    picture(ui, rect(r.x + 3, r.y + 3, CARD.0, CARD.1), pic);
    ui.c.rect(rect(r.x + 3, r.y + 3 + CARD.1, CARD.0, 1), INK);
    ui.c.label(r.x + 6, r.y + CARD.1 + 6, name, TEXT);
    ui.c.label(r.x + r.w - 6 - font::width(note), r.y + CARD.1 + 6, note, solid(if on { 0xffe0b0 } else { 0xa793b8 }));
    if go {
        ui.sounds.push(Sfx::Tap);
    }
    go
}

const FW: i32 = CARD.0 + 6;
const FH: i32 = CARD.1 + 18;

fn pick_map(ui: &mut Ui, s: &mut Shared) {
    let all = maps::places();
    let cols = ((ui.c.w - 30) / (FW + 6)).clamp(1, 4);
    // One more for a new one.
    let rows = (all.len() as i32 + cols) / cols;
    let r = middle(ui, cols * (FW + 6) + 18, (rows * (FH + 6) + 80).min(ui.c.h - 26));
    let inner = body(ui, r, "Where to?");
    cross(ui, rect(r.x, r.y + 11, r.w, r.h), s.asks);
    let mut words = "Pick a place. Everything you save remembers where it belongs.";
    let mut tools: Vec<(Rect, Icon, bool, bool)> = vec![];

    // Whoever likes a place that was made up can come back to it, or send the seed to a friend.
    let line = r.y + r.h - 36;
    if let Some((i, w)) = all.iter().enumerate().find(|p| p.1.wild) {
        let label = format!("Seed for {}:", w.name);
        let x = r.x + (r.w - font::width(&label) - 160) / 2;
        ui.c.label(x, line + 4, &label, DIM);
        let x = x + font::width(&label) + 6;
        ui.field(uid("wild number"), rect(x, line, 96, 17), s.number, "surprise me");
        if ui.tool(uid("dice"), rect(x + 100, line, 18, 17), Icon::Dice, false, ("Roll", "Get a new seed. Any word can be one, too.", "")) {
            *s.number = any_number().to_string();
        }
        let typed = ui.enter && ui.focus == uid("wild number");
        if ui.button(uid("wild go"), rect(x + 122, line, 32, 17), "Go", Look::Pumpkin) || typed {
            ui.focus = 0;
            s.asks.push(Ask::Go(Go::Wild(i, number(s.number))));
        }
    }

    let area = rect(inner.x, inner.y, inner.w, line - 6 - inner.y);
    let far = (rows * (FH + 6) - 6 - area.h).max(0);
    if ui.wheel != 0 {
        *s.scroll -= ui.wheel * 40;
        ui.wheel = 0;
    }
    *s.scroll = (*s.scroll).clamp(0, far);
    ui.c.set_clip(area);
    let inside = area.has(ui.m.0, ui.m.1);
    let muted = ui.mute;
    let q = rect(area.x, area.y - *s.scroll, FW, FH);
    if q.y + q.h >= area.y {
        ui.mute = muted || !inside;
        if new_one(ui, q) {
            s.asks.push(Ask::Open(Page::Plot));
        }
        if inside && q.has(ui.m.0, ui.m.1) {
            words = "Build one yourself, right in the game. No typing needed.";
        }
    }
    for (i, p) in all.iter().enumerate() {
        let k = i as i32 + 1;
        let q = rect(area.x + k % cols * (FW + 6), area.y + k / cols * (FH + 6) - *s.scroll, FW, FH);
        if q.y + q.h < area.y || q.y > area.y + area.h {
            continue;
        }
        ui.mute = muted || !inside;
        // Those of mods can be changed, and the player's own ones can go as well.
        let owner = s.mods.iter().find(|m| m.keys.contains(&p.key));
        let near = ui.area(q);
        for (j, (icon, tip)) in [(Icon::Pencil, "Change it"), (Icon::Trash, "Throw it away")].into_iter().enumerate().take(owner.map_or(0, |m| 1 + (m.home == Home::Mine) as usize)) {
            let b = rect(q.x + q.w - 20 - j as i32 * 17, q.y + 5, 15, 15);
            if ui.click(nid("map tool", i * 2 + j), b) {
                s.asks.push(if j == 0 { Ask::Mods(Chore::Build(p.key.into())) } else { Ask::Open(Page::Bin { name: p.key.into(), what: Rubbish::Place }) });
            }
            if ui.area(b) {
                ui.say(tip, "", "", b);
            }
            tools.push((b, icon, near, ui.area(b)));
        }
        // The card itself has nothing to say while the pointer is on one of those.
        ui.mute |= tools.iter().any(|t| t.3);
        let note = if p.wild { "always new" } else { "" };
        if frame(ui, nid("map", i), q, s.maps.get(i).and_then(|m| m.get()), p.name, note, s.playing && s.here == i) {
            s.asks.push(Ask::Go(if p.wild { Go::Wild(i, number(s.number)) } else { Go::Map(i) }));
        }
        for (b, icon, near, on) in tools.drain(..) {
            ui.c.soft(b, alpha(pal::INK, if near { 255 } else { 150 }));
            ui.c.soft(b.inset(1), if on { solid(0xef7e2c) } else { alpha(0x3a2a50, if near { 255 } else { 150 }) });
            ui.icon(icon, b.x + 3, b.y + 3, if near { TEXT } else { alpha(0xf6ead0, 170) });
        }
        if inside && q.has(ui.m.0, ui.m.1) {
            words = p.desc;
        }
    }
    ui.mute = muted;
    ui.c.no_clip();
    if far > 0 {
        let long = (area.h * area.h / (area.h + far)).max(12);
        let bar = rect(r.x + r.w - 6, area.y, 3, area.h);
        ui.c.rect(bar, alpha(0x120a10, 200));
        ui.c.rect(rect(bar.x, area.y + (area.h - long) * *s.scroll / far, 3, long), solid(pal::AMBER));
    }
    ui.c.centered(r.x + r.w / 2, r.y + r.h - 14, words, solid(pal::CREAM));
}

/// The card that isn't a place yet.
fn new_one(ui: &mut Ui, r: Rect) -> bool {
    let id = uid("map new");
    let go = ui.click(id, r);
    let on = ui.hover(id, r);
    ui.c.soft(r, INK);
    ui.c.soft(r.inset(1), solid(if on { 0xef7e2c } else { 0xc85a1e }));
    let q = rect(r.x + 3, r.y + 3, CARD.0, CARD.1);
    // Squared paper, waiting for ideas.
    ui.c.rect(q, solid(0x2f4668));
    for x in (4..q.w).step_by(8) {
        ui.c.rect(rect(q.x + x, q.y, 1, q.h), alpha(0xa8c8ec, if x % 32 == 4 { 70 } else { 28 }));
    }
    for y in (3..q.h).step_by(8) {
        ui.c.rect(rect(q.x, q.y + y, q.w, 1), alpha(0xa8c8ec, if y % 32 == 3 { 70 } else { 28 }));
    }
    let (cx, cy) = (q.x + q.w / 2, q.y + q.h / 2);
    for (w, h) in [(25, 7), (7, 25)] {
        ui.c.rect(rect(cx - w / 2 - 1, cy - h / 2 - 1, w + 2, h + 2), INK);
    }
    for (w, h) in [(25, 7), (7, 25)] {
        ui.c.rect(rect(cx - w / 2, cy - h / 2, w, h), solid(pal::AMBER));
    }
    ui.c.rect(rect(q.x, q.y + q.h, q.w, 1), INK);
    ui.c.label(r.x + 6, r.y + CARD.1 + 6, "Make a place", TEXT);
    if go {
        ui.sounds.push(Sfx::Tap);
    }
    go
}

/// Some number nobody expects.
fn any_number() -> u32 {
    let t = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(7, |d| d.subsec_nanos() ^ d.as_secs() as u32);
    1 + (t.wrapping_mul(2_654_435_761) >> 7) % 99_999
}

/// What the player typed. Words work as well.
fn number(s: &str) -> u32 {
    let s = s.trim();
    match s.parse::<u32>() {
        _ if s.is_empty() => any_number(),
        Ok(n) => n.max(1),
        Err(_) => 1 + s.to_lowercase().bytes().fold(2_166_136_261u32, |h, b| (h ^ b as u32).wrapping_mul(16_777_619)) % 99_999,
    }
}

fn scenes(ui: &mut Ui, s: &mut Shared) {
    let cols = ((ui.c.w - 30) / (FW + 6)).clamp(1, 3);
    let top = if s.playing { 26 } else { 0 };
    let r = middle(ui, cols * (FW + 6) + 18, (ui.c.h - 26).min(330));
    let inner = body(ui, r, "Scenes");
    cross(ui, rect(r.x, r.y + 11, r.w, r.h), s.asks);
    if s.playing {
        ui.field(uid("scene name"), rect(inner.x, inner.y, inner.w - 92, 17), s.name, "Name for this scene");
        let enter = ui.enter && ui.focus == uid("scene name");
        if ui.button(uid("save scene"), rect(inner.x + inner.w - 86, inner.y, 86, 17), "Save this one", Look::Pumpkin) || enter {
            s.asks.push(Ask::Save(s.name.clone()));
            ui.focus = 0;
        }
    }
    let area = rect(inner.x, inner.y + top, inner.w, inner.h - top);
    if s.cards.is_empty() {
        let text = if s.playing { "Nothing saved yet. Give this scene a name and keep it." } else { "Nothing saved yet. Build something first." };
        ui.c.centered(area.x + area.w / 2, area.y + area.h / 2 - 8, text, DIM);
        return;
    }
    let rows = (s.cards.len() as i32 + cols - 1) / cols;
    let far = (rows * (FH + 6) - area.h).max(0);
    if ui.wheel != 0 {
        *s.scroll -= ui.wheel * 40;
        ui.wheel = 0;
    }
    *s.scroll = (*s.scroll).clamp(0, far);
    ui.c.set_clip(area);
    let inside = area.has(ui.m.0, ui.m.1);
    for (i, c) in s.cards.iter().enumerate() {
        let k = i as i32;
        let q = rect(area.x + k % cols * (FW + 6), area.y + k / cols * (FH + 6) - *s.scroll, FW, FH);
        if q.y + q.h < area.y || q.y > area.y + area.h {
            continue;
        }
        ui.mute = !inside;
        let x = rect(q.x + q.w - 17, q.y + 4, 13, 13);
        let bin = ui.click(nid("bin", i), x);
        let over = ui.area(x);
        let mut name = c.name.clone();
        let note = ago(c.when);
        while font::width(&name) + font::width(&note) > FW - 18 && name.chars().count() > 4 {
            name.pop();
        }
        let near = ui.area(q);
        ui.mute |= over;
        let go = frame(ui, nid("scene", i), q, c.pic.as_ref(), &name, &note, false);
        if near {
            ui.c.soft(x, INK);
            ui.c.soft(x.inset(1), solid(if over { 0xd84a40 } else { 0x8a2a2e }));
            ui.icon(Icon::Trash, x.x + 2, x.y + 2, TEXT);
        }
        if bin {
            s.asks.push(Ask::Open(Page::Bin { name: c.name.clone(), what: Rubbish::Scene }));
        } else if go && !over {
            s.asks.push(Ask::Go(Go::Scene(c.name.clone())));
        }
        ui.mute = false;
    }
    ui.c.no_clip();
    if far > 0 {
        let long = (area.h * area.h / (rows * (FH + 6))).max(14);
        let bar = rect(r.x + r.w - 6, area.y, 3, area.h);
        ui.c.rect(bar, alpha(0x120a10, 200));
        ui.c.rect(rect(bar.x, area.y + (area.h - long) * *s.scroll / far, 3, long), solid(pal::AMBER));
    }
}

fn settings(ui: &mut Ui, s: &mut Shared) {
    let r = middle(ui, 268, 253);
    let inner = body(ui, r, "Settings");
    cross(ui, rect(r.x, r.y + 11, r.w, r.h), s.asks);
    let x = inner.x;
    let far = inner.x + inner.w;
    let mut y = inner.y;
    let line = |ui: &mut Ui, y: i32, name: &str| {
        ui.c.text(x, y, name, TEXT);
        ui.c.rect(rect(x, y + 12, inner.w, 1), alpha(0x5d4579, 110));
    };
    let set = &mut *s.set;
    for (i, (name, v)) in [("Volume", &mut set.master), ("Effects", &mut set.effects), ("Music", &mut set.music)].into_iter().enumerate() {
        line(ui, y, name);
        ui.c.text(far - 24, y, &format!("{:.0}%", *v * 100.0), DIM);
        *v = ui.slider(nid("volume", i), rect(x + 106, y, 110, 8), *v);
        y += 17;
    }
    line(ui, y, "Tune while playing");
    let tune = match set.tune {
        0 => Tune::HollowHours.title(),
        1 => Tune::Juice.title(),
        _ => "No music",
    };
    if ui.button(uid("tune"), rect(far - 96, y - 3, 96, 14), tune, Look::Plum) {
        set.tune = (set.tune + 1) % 3;
    }
    y += 17;
    line(ui, y, "Interface size");
    let size = ["Smaller", "Automatic", "Larger"][(set.size + 1).clamp(0, 2) as usize];
    if ui.button(uid("size"), rect(far - 96, y - 3, 96, 14), size, Look::Plum) {
        set.size = if set.size >= 1 { -1 } else { set.size + 1 };
    }
    y += 17;
    line(ui, y, "Loose bits stay for");
    ui.c.text(far - 24, y, &format!("{:.0}s", set.debris), DIM);
    set.debris = 5.0 + 115.0 * ui.slider(uid("debris"), rect(x + 106, y, 110, 8), (set.debris - 5.0) / 115.0);
    y += 17;
    for (i, (name, on)) in [
        ("Whole screen (F11)", &mut set.full),
        ("Screen shakes", &mut set.shake),
        ("Juice everywhere", &mut set.juice),
        ("Speed figures (F3)", &mut set.figures),
        ("Use the graphics card", &mut set.card),
    ]
    .into_iter()
    .enumerate()
    {
        line(ui, y, name);
        let was = *on;
        *on = ui.switch(nid("switch", i), far - 25, y - 1, *on);
        if was != *on {
            ui.sounds.push(Sfx::Tap);
        }
        y += 17;
    }
    if ui.button(uid("hints again"), rect(x, r.y + r.h - 25, 104, 16), "Show hints again", Look::Plum) {
        set.learnt = 0;
        s.asks.push(Ask::Hints);
    }
    if ui.button(uid("done"), rect(far - 64, r.y + r.h - 25, 64, 16), "Done", Look::Pumpkin) {
        s.asks.push(Ask::Back);
    }
}

fn help(ui: &mut Ui, s: &mut Shared) {
    if s.building {
        return workshop::keys(ui, s);
    }
    const KEYS: [(&str, &str); 27] = [
        ("Left button", "Drag, place, use the tool"),
        ("Right button", "Menu. Drag to look around"),
        ("Wheel", "Closer, further away"),
        ("W A S D", "Look around, Shift is faster"),
        ("A  D", "Turn what you hold (Q E, too)"),
        ("Q", "Another one of the last thing"),
        ("F", "Use it. Hold to keep firing"),
        ("R", "Turn around"),
        ("G", "Freeze. Shift: the whole thing"),
        ("N", "Collision off, or on again"),
        ("B", "Weight off, or on again"),
        ("C", "Copy, then click to place"),
        ("X", "Delete"),
        ("J  K  L", "Work key switches (U I O, too)"),
        ("Z", "Undo"),
        ("Tab", "Open or close the stall"),
        ("1 to =", "Tools on the belt"),
        ("Space", "Stop time"),
        (".", "One tick at a time"),
        ("T", "Slow motion"),
        ("M", "Mods and the Workshop"),
        ("F5  F9", "Quick save, quick load"),
        ("F3", "Speed figures"),
        ("F11", "Whole screen"),
        ("F12", "Take a picture"),
        ("H", "This list"),
        ("Esc", "Put away, back, menu"),
    ];
    let half = KEYS.len().div_ceil(2) as i32;
    let step = if ui.c.h < 56 + half * 17 { 15 } else { 17 };
    let r = middle(ui, 470, 56 + half * step);
    let inner = body(ui, r, "Keys");
    cross(ui, rect(r.x, r.y + 11, r.w, r.h), s.asks);
    for (i, (k, what)) in KEYS.iter().enumerate() {
        let i = i as i32;
        let (x, y) = (inner.x + i / half * 230, inner.y + i % half * step);
        let mut kx = x;
        // Separate caps for separate keys.
        for part in k.split("  ") {
            kx += ui.keycap(kx, y, part) + 3;
        }
        ui.c.text(x + 76, y + 2, what, TEXT);
    }
}

fn bin(ui: &mut Ui, s: &mut Shared, name: &str, what: Rubbish) {
    let (r, words) = match what {
        Rubbish::Place => (middle(ui, 236, 98), "will be taken out of its mod. Its text goes to a folder called \u{ab}thrown away\u{bb}."),
        Rubbish::Mod => (middle(ui, 236, 98), "will be moved to a folder called \u{ab}thrown away\u{bb}. Everything from it vanishes from the game."),
        _ => (middle(ui, 216, 88), "will be gone for good."),
    };
    let inner = body(ui, r, "Throw it away?");
    let title = if what == Rubbish::Place { maps::places().iter().find(|p| p.key == name).map_or(name, |p| p.name) } else { name };
    ui.prose(inner.x, inner.y, inner.w, &format!("\u{ab}{title}\u{bb} {words}").replace(['\u{ab}', '\u{bb}'], "\""), TEXT);
    let y = r.y + r.h - 27;
    if ui.button(uid("bin yes"), rect(inner.x, y, 92, 18), "Throw away", Look::Red) {
        s.asks.push(Ask::Scrap { name: name.to_string(), what });
    }
    if ui.button(uid("bin no"), rect(inner.x + inner.w - 92, y, 92, 18), "Keep it", Look::Plum) {
        s.asks.push(Ask::Back);
    }
}
