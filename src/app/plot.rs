//! The page a new place begins on: what it is called, and what it starts out as.

use super::pages::{body, cross, middle, Shared};
use super::ui::*;
use super::workshop::{plan, plot, GROUNDS, SIZES};
use super::icons::Icon;
use super::{Ask, Chore};
use crate::audio::Sfx;
use crate::gfx::canvas::*;
use crate::gfx::font;
use crate::gfx::pix::{pal, Sprite};

pub const NAME: u64 = uid("name of a new place");
const PIC: (i32, i32) = (86, 34);

/// Everything one has chosen so far.
pub struct Plot {
    pub name: String,
    pub kind: usize,
    pub size: usize,
    /// Another one means other hills.
    pub seed: u32,
    /// Plans of all of them, and which size and seed those are for.
    pics: Vec<Sprite>,
    of: (usize, u32),
}

impl Default for Plot {
    fn default() -> Plot {
        Plot { name: String::new(), kind: 0, size: 1, seed: 1, pics: vec![], of: (0, 0) }
    }
}

impl Plot {
    fn go(&self, s: &mut Shared) {
        let name = if self.name.trim().is_empty() { format!("My {}", GROUNDS[self.kind].0) } else { self.name.trim().to_string() };
        s.asks.push(Ask::Mods(Chore::Found { name, kind: self.kind, size: self.size, seed: self.seed }));
    }
}

pub fn show(ui: &mut Ui, s: &mut Shared) {
    let r = middle(ui, 392, 272);
    let inner = body(ui, r, "A place of your own");
    cross(ui, rect(r.x, r.y + 11, r.w, r.h), s.asks);
    let mut p = std::mem::take(s.plot);
    if p.of != (p.size, p.seed) || p.pics.is_empty() {
        p.pics = (0..GROUNDS.len()).map(|k| plan(&plot(k, p.size, p.seed, ""), PIC.0, PIC.1)).collect();
        p.of = (p.size, p.seed);
    }
    ui.c.text(inner.x, inner.y + 4, "What is it called?", TEXT);
    ui.line(NAME, rect(inner.x + 94, inner.y, inner.w - 94, 16), &mut p.name, &format!("My {}", GROUNDS[p.kind].0), false);
    let mut go = ui.enter && ui.focus == NAME;

    let (w, h) = ((inner.w - 9) / 4, PIC.1 + 17);
    for (i, (name, _)) in GROUNDS.iter().enumerate() {
        let k = i as i32;
        let q = rect(inner.x + k % 4 * (w + 3), inner.y + 21 + k / 4 * (h + 3), w, h);
        let id = nid("plot", i);
        if ui.click(id, q) {
            p.kind = i;
            ui.sounds.push(Sfx::Tap);
        }
        let on = ui.hover(id, q);
        ui.c.soft(q, INK);
        ui.c.soft(q.inset(1), solid(if p.kind == i { 0xdd6a22 } else if on { 0x7658a0 } else { 0x43305a }));
        let x = q.x + (w - PIC.0) / 2;
        ui.c.rect(rect(x - 1, q.y + 2, PIC.0 + 2, PIC.1 + 2), INK);
        ui.c.sprite(&p.pics[i], x, q.y + 3);
        ui.c.centered(q.x + w / 2, q.y + PIC.1 + 6, name, TEXT);
    }
    let y = inner.y + 21 + 3 * (h + 3) + 2;
    ui.c.text(inner.x, y + 4, "Size", TEXT);
    let mut x = inner.x + 26;
    for (i, (name, tw, th)) in SIZES.iter().enumerate() {
        let q = rect(x, y, font::width(name) + 14, 16);
        if ui.button(nid("plot size", i), q, name, if p.size == i { Look::Pumpkin } else { Look::Plum }) {
            p.size = i;
        }
        if ui.area(q) {
            ui.say(name, &format!("{} by {} pixels. It can always grow later.", tw * 32, th * 32), "", q);
        }
        x += q.w + 3;
    }
    if ui.tool(uid("plot dice"), rect(x + 3, y, 18, 16), Icon::Dice, false, ("Roll again", "Other hills, other trees.", "")) {
        p.seed = p.seed.wrapping_mul(7919).wrapping_add(104_729) % 99_991 + 1;
        ui.sounds.push(Sfx::Tap);
    }
    let words = GROUNDS[p.kind].1;
    ui.c.text((x + 28).max(inner.x + inner.w - font::width(words)), y + 4, words, solid(pal::CREAM));
    let y = r.y + r.h - 26;
    if ui.button(uid("plot no"), rect(inner.x, y, 76, 18), "Never mind", Look::Plum) {
        s.asks.push(Ask::Back);
    }
    go |= ui.button(uid("plot go"), rect(inner.x + inner.w - 92, y, 92, 18), "Start building", Look::Pumpkin);
    if go {
        ui.focus = 0;
        p.go(s);
    }
    *s.plot = p;
}
