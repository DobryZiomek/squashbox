//! The tab with the text itself, for whoever likes that better.

use super::*;

#[derive(Default)]
pub struct Writer {
    line: usize,
    /// Letters before the cursor.
    col: usize,
    /// How far down and to the right one has gone, in pixels.
    top: i32,
    side: i32,
    /// The thing the cursor was in.
    of: Option<Option<usize>>,
    /// Bring the cursor back into view.
    look: bool,
}

pub const TEXT_ID: u64 = uid("text of the mod");
const HIGH: i32 = 11;
/// Drawings are easier to read if all their letters are equally wide.
const CELL: i32 = 6;

fn drawn(line: &str) -> bool {
    line.trim_start().starts_with('|')
}

/// How far a letter is from the start of its line.
fn x_of(line: &str, col: usize) -> i32 {
    if drawn(line) {
        return col as i32 * CELL;
    }
    line.chars().take(col).map(|c| font::glyph(c).w + 1).sum()
}

fn col_at(line: &str, x: i32) -> usize {
    if drawn(line) {
        return (((x + CELL / 2) / CELL).max(0) as usize).min(line.chars().count());
    }
    letter_at(line, x)
}

fn byte(s: &str, n: usize) -> usize {
    s.char_indices().nth(n).map_or(s.len(), |c| c.0)
}

fn deep(s: &str) -> usize {
    s.chars().take_while(|c| *c == ' ').count()
}

impl Writer {
    /// Put the cursor at the start of a line, and show it.
    pub fn jump(&mut self, ui: &mut Ui, line: usize) {
        (self.line, self.col, self.side) = (line, 0, 0);
        self.top = (line as i32 - 4) * HIGH;
        self.of = None;
        self.look = true;
        ui.focus = TEXT_ID;
    }

    /// Everything the keyboard does to the text this frame. Says whether it changed.
    fn type_in(&mut self, ui: &mut Ui, d: &mut Doc) -> bool {
        let mut new = false;
        if d.lines.is_empty() {
            d.lines.push(String::new());
        }
        self.line = self.line.min(d.lines.len() - 1);
        self.col = self.col.min(d.lines[self.line].chars().count());
        for c in ui.typed.chars().filter(|c| !c.is_control()) {
            let l = &mut d.lines[self.line];
            if l.len() < 4000 {
                l.insert(byte(l, self.col), c);
                self.col += 1;
                new = true;
            }
        }
        for _ in 0..ui.back {
            let l = &mut d.lines[self.line];
            if self.col > 0 {
                // Four spaces in front of a line go at once, like they came.
                let n = if self.col <= deep(l) && self.col % 4 == 0 { 4 } else { 1 };
                l.replace_range(byte(l, self.col - n)..byte(l, self.col), "");
                self.col -= n;
                new = true;
            } else if self.line > 0 {
                let l = d.lines.remove(self.line);
                self.line -= 1;
                self.col = d.lines[self.line].chars().count();
                d.lines[self.line].push_str(&l);
                new = true;
            }
        }
        if ui.enter {
            ui.enter = false;
            let l = &mut d.lines[self.line];
            let rest = l.split_off(byte(l, self.col));
            // Go on as far to the right, and further below the first line of a rule.
            let n = deep(l) + if bare(l).trim_end().ends_with(':') { 4 } else { 0 };
            self.line += 1;
            self.col = n;
            d.lines.insert(self.line, " ".repeat(n) + rest.trim_start());
            new = true;
        }
        for k in std::mem::take(&mut ui.nav) {
            let long = d.lines[self.line].chars().count();
            let x = x_of(&d.lines[self.line], self.col);
            match k {
                Nav::Left if self.col > 0 => self.col -= 1,
                Nav::Left if self.line > 0 => {
                    self.line -= 1;
                    self.col = usize::MAX;
                }
                Nav::Right if self.col < long => self.col += 1,
                Nav::Right if self.line + 1 < d.lines.len() => (self.line, self.col) = (self.line + 1, 0),
                Nav::Up if self.line > 0 => {
                    self.line -= 1;
                    self.col = col_at(&d.lines[self.line], x);
                }
                Nav::Down if self.line + 1 < d.lines.len() => {
                    self.line += 1;
                    self.col = col_at(&d.lines[self.line], x);
                }
                Nav::Home => {
                    let n = deep(&d.lines[self.line]);
                    self.col = if self.col == n { 0 } else { n };
                }
                Nav::End => self.col = long,
                Nav::Delete if self.col < long => {
                    let l = &mut d.lines[self.line];
                    l.remove(byte(l, self.col));
                    new = true;
                }
                Nav::Delete if self.line + 1 < d.lines.len() => {
                    let l = d.lines.remove(self.line + 1);
                    d.lines[self.line].push_str(&l);
                    new = true;
                }
                _ => {}
            }
            self.col = self.col.min(d.lines[self.line].chars().count());
        }
        new
    }
}

impl Workshop {
    /// Which thing a line belongs to.
    fn owner(&self, line: usize) -> Option<usize> {
        self.page.sections.iter().rposition(|s| s.line <= line)
    }

    pub(super) fn writing(&mut self, ui: &mut Ui, s: &mut Shared, n: usize, r: Rect) {
        let m = &mut s.mods[n];
        // Somebody chose another thing on the left.
        if self.writer.of != Some(self.at) {
            if self.writer.of.is_some() || self.owner(self.writer.line) != self.at {
                let line = self.at.and_then(|i| self.page.sections.get(i)).map_or(0, |s| s.line);
                self.writer.jump(ui, line);
            }
            self.writer.of = Some(self.at);
        }
        const LOW: i32 = 13;
        let area = rect(r.x, r.y, r.w, r.h - LOW);
        let edge = 6 + font::width("8888");
        let w = &mut self.writer;
        ui.c.soft(area, INK);
        let sheet = area.inset(1);
        ui.c.soft(sheet, solid(0x1c1428));
        ui.c.rect(rect(sheet.x, sheet.y, edge - 2, sheet.h), solid(0x281d3a));

        let on = ui.press(TEXT_ID, rect(area.x, area.y, area.w - 5, area.h));
        let before = (w.line, w.col);
        if on {
            w.line = (((ui.m.1 - sheet.y - 2 + w.top) / HIGH).max(0) as usize).min(m.doc.lines.len().saturating_sub(1));
            w.col = col_at(m.doc.lines.get(w.line).map_or("", |l| l), ui.m.0 - sheet.x - edge + w.side);
            ui.focus = TEXT_ID;
        } else if ui.hit && ui.focus == TEXT_ID {
            ui.focus = 0;
        }
        if ui.listens(TEXT_ID) {
            let mut d = m.doc.clone();
            let new = w.type_in(ui, &mut d);
            let at = (w.line, w.col);
            w.look |= new || at != before;
            if new {
                // Line by line, so that undo doesn't take back too much at once.
                self.change(m, nid("typing", at.0), |m| m.doc = d);
                self.stale = 0.5;
            }
            if new || at != before {
                self.at = self.owner(at.0);
                self.writer.of = Some(self.at);
            }
        }

        // Scroll there if one can't see it.
        let w = &mut self.writer;
        let tall = m.doc.lines.len() as i32 * HIGH + 40;
        if std::mem::take(&mut w.look) {
            let y = w.line as i32 * HIGH;
            w.top = w.top.clamp(y - sheet.h + HIGH + 8, y);
            let x = m.doc.lines.get(w.line).map_or(0, |l| x_of(l, w.col));
            let room = sheet.w - edge - 14;
            w.side = w.side.clamp((x - room).max(0), (x - 10).max(0));
        }
        let mut top = w.top;
        let roll = ui.roll(sheet, tall, &mut top);
        let first = (top / HIGH).max(0) as usize;
        let shown = (sheet.h / HIGH + 2) as usize;
        let text = rect(sheet.x + edge, sheet.y, sheet.w - edge - 5, sheet.h);
        for (i, l) in m.doc.lines.iter().enumerate().skip(first).take(shown) {
            let y = sheet.y + 2 + i as i32 * HIGH - top;
            let bad = self.look.problems.iter().any(|p| p.line == i + 1);
            let here = i == self.writer.line && ui.focus == TEXT_ID;
            if bad || here {
                ui.c.rect(rect(text.x - 2, y - 1, text.w + 2, HIGH), if bad { alpha(0xd84a40, 90) } else { alpha(0x8a6da6, 50) });
            }
            let no = (i + 1).to_string();
            ui.c.text(sheet.x + edge - 5 - font::width(&no), y, &no, if bad { solid(0xff9a88) } else { solid(0x7a6690) });
            let old = ui.c.narrow(text);
            colourful(&mut ui.c, text.x - self.writer.side, y, l);
            if here && (ui.t * 2.0).fract() < 0.55 {
                ui.c.rect(rect(text.x - self.writer.side + x_of(l, self.writer.col) - 1, y - 1, 1, 10), solid(pal::GLOW));
            }
            ui.c.set_clip(old);
            if bad && ui.area(rect(text.x, y - 1, text.w, HIGH)) {
                let words = self.wrong(i).unwrap_or("").to_string();
                ui.say(&format!("Line {}", i + 1), &words, "", rect(text.x, y, text.w, HIGH));
            }
        }
        ui.unroll(uid("text bar"), roll, &mut top);
        self.writer.top = top;

        // What is wrong with the line one is in.
        let y = r.y + r.h - LOW + 3;
        match self.wrong(self.writer.line) {
            Some(t) => ui.c.text(r.x + 3, y, &cut(t, r.w - 6), solid(0xff9a88)),
            None => ui.c.text(r.x + 3, y, &cut("Every line is a name = a value, or a rule. The other tabs write the same text.", r.w - 6), DIM),
        };
    }
}

/// One line, with a colour for everything that means something.
fn colourful(c: &mut Canvas, x: i32, y: i32, l: &str) {
    if drawn(l) {
        for (i, ch) in l.chars().enumerate().filter(|c| c.1 != ' ') {
            let ink = match ch {
                '|' => 0x7a6690,
                '.' => 0x4a3c60,
                _ => 0xf6ead0,
            };
            c.text(x + i as i32 * CELL, y, ch.encode_utf8(&mut [0; 4]), solid(ink));
        }
        return;
    }
    let said = bare(l);
    let t = said.trim_start();
    let first = t.split(|c: char| c.is_whitespace() || c == ':').next().unwrap_or("").to_lowercase();
    let (n, ink, rest) = if t.starts_with('[') {
        (said.len(), pal::GLOW, 0xf6ead0)
    } else if ["when", "whenever", "every", "always"].contains(&first.as_str()) {
        (said.find(':').map_or(said.len(), |i| i + 1), 0x9ad0f8, 0xf6ead0)
    } else {
        match said.find('=') {
            Some(i) if deep(said) < 4 => (i + 1, 0xffb070, 0xf6ead0),
            _ => (0, 0, 0xf6ead0),
        }
    };
    let mut at = x;
    for (part, ink) in [(&said[..n], ink), (&said[n..], rest), (&l[said.len()..], 0x7f9a70)] {
        if !part.is_empty() {
            c.text(at, y, part, solid(ink));
            at += part.chars().map(|c| font::glyph(c).w + 1).sum::<i32>();
        }
    }
}
