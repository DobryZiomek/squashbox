//! The page with all mods: what there is, what is on, and what is wrong with it.

use super::icons::Icon;
use super::pages::{body, cross, middle, Page, Rubbish, Shared};
use super::ui::*;
use super::{Ask, Chore};
use crate::gfx::canvas::*;
use crate::gfx::font;
use crate::gfx::pix::pal;
use crate::mods::item::title_of;
use crate::mods::text::{Kind, Page as Text};
use crate::mods::{inspect, Home, Look as Sight};

/// What the page remembers.
#[derive(Default)]
pub struct Rack {
    /// The mod on show, by the name of its folder.
    pub which: String,
    scroll: i32,
    down: i32,
    /// A closer look at that one.
    sight: Option<(String, Sight, Text)>,
    /// Name for a new one, while the player is typing it.
    naming: Option<String>,
}

const NAME: u64 = uid("name of a new mod");

impl Rack {
    /// The mods have changed.
    pub fn forget(&mut self) {
        self.sight = None;
    }

    /// Shut whatever is open on top of the page. False if there was nothing.
    pub fn shut(&mut self) -> bool {
        self.naming.take().is_some()
    }
    /// Ask how a new mod is called.
    pub fn ask(&mut self) {
        self.naming = Some(String::new());
    }
}

fn some(n: usize, what: &str) -> String {
    format!("{n} {what}{}", if n == 1 { "" } else { "s" })
}

pub fn show(ui: &mut Ui, s: &mut Shared) {
    let naming = s.rack.naming.is_some();
    let muted = ui.mute;
    ui.mute |= naming;
    let (w, h) = ((ui.c.w - 14).min(600), (ui.c.h - 14).min(330));
    let r = middle(ui, w, h);
    let inner = body(ui, r, "Mods");
    cross(ui, rect(r.x, r.y + 11, r.w, r.h), s.asks);
    if !s.mods.iter().any(|m| m.id == s.rack.which) {
        s.rack.which = s.mods.first().map_or(String::new(), |m| m.id.clone());
        s.rack.forget();
    }

    // ---- all of them, on the left
    let low = r.y + r.h - 25;
    let wide = (inner.w * 2 / 5).min(200);
    let area = rect(inner.x, inner.y, wide, low - 6 - inner.y);
    const ROW: i32 = 27;
    let mut scroll = s.rack.scroll;
    let roll = ui.roll(area, s.mods.len() as i32 * ROW, &mut scroll);
    for (i, m) in s.mods.iter().enumerate() {
        let q = rect(area.x, area.y + i as i32 * ROW - scroll, area.w - 7, ROW - 2);
        if q.y + q.h < area.y || q.y > area.y + area.h {
            continue;
        }
        let lit = m.id == s.rack.which;
        let name = rect(q.x + 32, q.y, q.w - 32, q.h);
        let id = nid("mod", i);
        let go = ui.press(id, name);
        let over = ui.hover(id, name);
        ui.c.soft(q, INK);
        ui.c.soft(q.inset(1), solid(if lit { 0xb0451a } else if over { 0x614682 } else { 0x3a2a50 }));
        if ui.switch(nid("mod on", i), q.x + 4, q.y + 7, m.on) != m.on {
            ui.sounds.push(crate::audio::Sfx::Tap);
            s.asks.push(Ask::Mods(Chore::Flip(m.id.clone())));
        }
        ui.c.label(name.x, q.y + 4, &cut(&m.name(), name.w - 4), if m.on { TEXT } else { DIM });
        let things = m.keys.iter().filter(|k| !k.is_empty()).count();
        let (note, c) = if !m.on {
            ("off".to_string(), DIM)
        } else if !m.problems.is_empty() {
            (some(m.problems.len(), "problem"), solid(0xff9a88))
        } else {
            (some(things, "thing"), if lit { solid(pal::CREAM) } else { DIM })
        };
        ui.c.text(name.x, q.y + 14, &note, c);
        if go {
            ui.sounds.push(crate::audio::Sfx::Tap);
            s.rack.which = m.id.clone();
            s.rack.down = 0;
            s.rack.sight = None;
        }
    }
    ui.unroll(uid("mods bar"), roll, &mut scroll);
    s.rack.scroll = scroll;

    // ---- one of them, on the right
    let side = rect(area.x + wide + 8, inner.y, inner.w - wide - 8, low - 6 - inner.y);
    if let Some(n) = s.mods.iter().position(|m| m.id == s.rack.which) {
        about(ui, s, n, side);
    }

    // ---- what to do with all of them
    let mut x = inner.x;
    for (i, (name, wide, look, tip)) in [
        ("New mod", 62, Look::Pumpkin, "Make things of your own."),
        ("Read again", 70, Look::Plum, "For those who changed the files with another program."),
        ("Folder", 50, Look::Plum, "Where your own mods lie. A mod from somebody else goes in there, too. Or just drop it on this window."),
    ]
    .into_iter()
    .enumerate()
    {
        let b = rect(x, low, wide, 17);
        if ui.button(nid("mods all", i), b, name, look) {
            match i {
                0 => {
                    s.rack.naming = Some(String::new());
                    ui.focus = NAME;
                    ui.caret = 0;
                }
                1 => s.asks.push(Ask::Mods(Chore::Reload)),
                _ => s.asks.push(Ask::Mods(Chore::Folder)),
            }
        }
        if ui.area(b) {
            ui.say(name, tip, "", b);
        }
        x += wide + 4;
    }
    if ui.button(uid("mods done"), rect(inner.x + inner.w - 54, low, 54, 17), "Done", Look::Pumpkin) {
        s.asks.push(Ask::Back);
    }
    ui.mute = muted;
    if naming {
        baptise(ui, s);
    }
}

/// Everything about one mod.
fn about(ui: &mut Ui, s: &mut Shared, n: usize, r: Rect) {
    let m = &s.mods[n];
    if s.rack.sight.as_ref().is_none_or(|x| x.0 != m.id) {
        s.rack.sight = Some((m.id.clone(), inspect(s.mods, n), m.doc.quiet()));
    }
    let Some((_, sight, page)) = &s.rack.sight else { return };
    ui.c.soft(r, alpha(0x1c1428, 150));

    // Buttons along the bottom.
    let own = m.home == Home::Mine;
    let low = r.y + r.h - 20;
    let edit = rect(r.x + 4, low, 68, 16);
    if ui.button(uid("mod edit"), edit, if own { "Workshop" } else { "Change it" }, Look::Pumpkin) {
        s.asks.push(Ask::Mods(Chore::Edit(m.id.clone())));
    }
    if ui.area(edit) {
        let words = if own { "Paint, change and add things." } else { "Makes a copy of your own and opens it in the Workshop. Throw the copy away, and the old one is back." };
        ui.say(if own { "Workshop" } else { "Change it" }, words, "", edit);
    }
    let share = rect(r.x + 76, low, 48, 16);
    if ui.button(uid("mod share"), share, "Share", Look::Plum) {
        s.asks.push(Ask::Mods(Chore::Share(m.id.clone())));
    }
    if ui.area(share) {
        ui.say("Share", "Packs it into one zip file and shows you where that is.", "", share);
    }
    if m.mine && ui.button(uid("mod bin"), rect(r.x + r.w - 72, low, 68, 16), "Throw away", Look::Red) {
        s.asks.push(Ask::Open(Page::Bin { name: m.id.clone(), what: Rubbish::Mod }));
    }

    let area = rect(r.x + 6, r.y + 4, r.w - 8, low - 6 - r.y);
    let across = area.w - 8;
    let name = m.name();
    let mut line: Vec<String> = Vec::new();
    for (key, before) in [("author", "by "), ("version", "version ")] {
        if !page.head(key).is_empty() {
            line.push(format!("{before}{}", page.head(key)));
        }
    }
    let words = font::wrap(page.head("about"), across);
    let site = page.head("website");
    let bad: Vec<Vec<String>> = sight.problems.iter().take(12).map(|p| font::wrap(&if p.line > 0 { format!("Line {}: {}", p.line, p.text) } else { p.text.clone() }, across - 8)).collect();
    const BOX: i32 = 30;
    let cols = (across / BOX).max(1);
    let rows = (page.sections.len() as i32 + cols - 1) / cols;
    let tall = 13 + if line.is_empty() { 0 } else { 11 } + words.len() as i32 * font::LINE + 4 + if site.is_empty() { 0 } else { 11 } + bad.iter().map(|b| b.len() as i32 * font::LINE + 4).sum::<i32>() + rows * BOX + 6;
    let mut down = s.rack.down;
    let roll = ui.roll(area, tall, &mut down);
    let (x, mut y) = (area.x, area.y - down);
    ui.c.label(x, y, &name, solid(pal::GLOW));
    y += 13;
    if !line.is_empty() {
        ui.c.text(x, y, &line.join(", "), DIM);
        y += 11;
    }
    for l in &words {
        ui.c.text(x, y, l, TEXT);
        y += font::LINE;
    }
    if !site.is_empty() {
        ui.c.text(x, y, &cut(site, across), solid(0x9ad0f8));
        y += 11;
    }
    y += 4;
    for b in &bad {
        ui.c.soft(rect(x - 2, y - 2, across + 4, b.len() as i32 * font::LINE + 3), solid(0x5a2030));
        for l in b {
            ui.c.text(x + 2, y, l, solid(0xffc8b8));
            y += font::LINE;
        }
        y += 4;
    }
    for (i, sec) in page.sections.iter().enumerate() {
        let k = i as i32;
        let q = rect(x + k % cols * BOX, y + k / cols * BOX, BOX, BOX).inset(1);
        if q.y + q.h < area.y || q.y > area.y + area.h {
            continue;
        }
        let key = sight.keys.get(i).map_or("", |k| k.as_str());
        let works = m.on && !key.is_empty();
        let id = nid("mod thing", i);
        let go = ui.press(id, q);
        let on = ui.hover(id, q);
        ui.c.soft(q, INK);
        ui.c.soft(q.inset(1), solid(if on { 0x7a5236 } else { 0x43291f }));
        ui.c.soft(q.inset(3), solid(if on { 0x543427 } else { 0x33201c }));
        let card = crate::game::maps::find(key).and_then(|n| s.maps.get(n)).and_then(|c| c.get()).filter(|_| sec.kind == Kind::Place);
        match (sight.pics.get(i).and_then(|p| p.as_deref()), card) {
            (Some(p), _) | (None, Some(p)) => ui.c.sprite_in(p, q.inset(3), if m.on { 255 } else { 120 }),
            _ => ui.icon(if sec.kind == Kind::Place { Icon::World } else { Icon::Dots }, q.x + q.w / 2 - 5, q.y + q.h / 2 - 5, DIM),
        }
        if on {
            let title = sec.get("name").map_or_else(|| title_of(&sec.key), |n| n.to_string());
            ui.say(&title, sec.get("about").unwrap_or(""), "", q);
            if works {
                ui.note(if sec.kind == Kind::Place { "Click to go there" } else { "Click to take it" });
            }
        }
        if go && works {
            let key = if sec.kind == Kind::Liquid { liquid_item(key) } else { key.to_string() };
            s.asks.push(Ask::Mods(Chore::Take(key)));
        }
    }
    ui.unroll(uid("mod bar"), roll, &mut down);
    s.rack.down = down;
}

/// The item on the shelf that stands for a liquid.
pub fn liquid_item(key: &str) -> String {
    use crate::game::catalog::{items, Act};
    let k = crate::game::liquid::find_liquid(key);
    items().iter().find(|i| matches!(i.act, Act::Liquid(n) if Some(n) == k)).map_or(String::new(), |i| i.key.to_string())
}

/// Every new mod needs a name.
fn baptise(ui: &mut Ui, s: &mut Shared) {
    ui.c.rect(rect(0, 0, ui.c.w, ui.c.h), alpha(0x140c1c, 120));
    let r = middle(ui, 230, 94);
    let inner = ui.sheet(r, "A new mod");
    let Some(name) = &mut s.rack.naming else { return };
    ui.c.text(inner.x, inner.y, "What is it called?", TEXT);
    ui.line(NAME, rect(inner.x, inner.y + 13, inner.w, 16), name, "Banana Pack", false);
    let y = r.y + r.h - 26;
    let make = ui.button(uid("mod make"), rect(inner.x, y, 100, 18), "Make it", Look::Pumpkin);
    if make || (ui.enter && ui.focus == NAME) {
        let name = if name.trim().is_empty() { "My Mod".to_string() } else { name.trim().to_string() };
        s.asks.push(Ask::Mods(Chore::New(name)));
        s.rack.naming = None;
        ui.focus = 0;
    } else if ui.button(uid("mod no"), rect(inner.x + inner.w - 100, y, 100, 18), "Never mind", Look::Plum) {
        s.rack.naming = None;
        ui.focus = 0;
    }
}
