//! A small immediate-mode toolkit in the game's own style: ink outlines, dark plum panels, painted
//! wood and paper tags. Everything is drawn into one [`Canvas`] every frame.

use super::icons::{art, Icon};
use crate::audio::Sfx;
use crate::gfx::canvas::*;
use crate::gfx::font;
use crate::gfx::pix::*;
use crate::math::*;

/// Names a widget.
pub const fn uid(s: &str) -> u64 {
    let b = s.as_bytes();
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    let mut i = 0;
    while i < b.len() {
        h = (h ^ b[i] as u64).wrapping_mul(0x100_0000_01b3);
        i += 1;
    }
    h
}
/// Names one of several.
pub const fn nid(s: &str, n: usize) -> u64 {
    uid(s) ^ (n as u64 + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    Pumpkin,
    Plum,
    Red,
}

pub struct Tip {
    pub title: String,
    pub body: String,
    /// Something less important below it.
    pub note: String,
    pub key: &'static str,
    /// Keep clear of this.
    pub by: Rect,
    /// Hang to the left of it instead of above.
    pub left: bool,
}

/// Keys that move around in a text, also while they repeat.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Nav {
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
    Delete,
}

#[derive(Default)]
pub struct Ui {
    pub c: Canvas,
    pub m: (i32, i32),
    /// Left button: held, just pressed, just released.
    pub down: bool,
    pub hit: bool,
    pub up: bool,
    /// Right button just pressed.
    pub rhit: bool,
    /// Wheel clicks since the last frame, up is positive.
    pub wheel: i32,
    pub dt: f32,
    pub t: f32,
    /// The pointer is over the interface, so the world leaves it alone.
    pub over: bool,
    /// Ignore the pointer: something on top has it.
    pub mute: bool,
    pub(super) hot: u64,
    was_hot: u64,
    /// Everything one could have clicked on in this frame, for tests.
    #[cfg(test)]
    pub(super) spots: Vec<(u64, Rect)>,
    pub grip: u64,
    pub focus: u64,
    /// Who had it when the frame began, and whether that line was drawn since.
    was_focus: (u64, bool),
    pub typed: String,
    pub back: u32,
    pub enter: bool,
    pub nav: Vec<Nav>,
    /// Which letter of the line with the focus comes right after the cursor.
    pub caret: usize,
    pub tip: Option<Tip>,
    /// What was clicked last, and where: its explanation has done its work.
    known: Option<(u64, (i32, i32))>,
    pub sounds: Vec<Sfx>,
}

pub const TEXT: u32 = solid(0xf6ead0);
pub const DIM: u32 = solid(0xa793b8);
pub const DARK: u32 = solid(0x33221d);
pub const INK: u32 = solid(pal::INK);

/// A window onto something taller, see [`Ui::roll`].
pub struct Roll {
    area: Rect,
    clip: Rect,
    muted: bool,
    tall: i32,
}

impl Ui {
    pub fn begin(&mut self, w: i32, h: i32, dt: f32) {
        self.c.reset(w, h);
        self.dt = dt;
        self.t += dt;
        self.was_hot = self.hot;
        self.hot = 0;
        #[cfg(test)]
        self.spots.clear();
        self.was_focus = (self.focus, false);
        self.over = false;
        self.mute = false;
        self.tip = None;
        if !self.down && !self.up {
            self.grip = 0;
        }
    }

    /// Forget this frame's clicks and typing.
    pub fn end(&mut self) {
        self.hit = false;
        self.up = false;
        self.rhit = false;
        self.wheel = 0;
        self.typed.clear();
        self.back = 0;
        self.enter = false;
        self.nav.clear();
        // A line that is gone can't keep the keyboard.
        if self.was_focus == (self.focus, false) {
            self.focus = 0;
        }
    }

    /// A line that takes letters is on the screen. True if it gets them now.
    pub fn listens(&mut self, id: u64) -> bool {
        self.was_focus.1 |= id == self.was_focus.0;
        self.focus == id
    }

    /// Is the pointer on this area? Also keeps clicks from falling through to the world.
    pub fn area(&mut self, r: Rect) -> bool {
        let on = !self.mute && r.has(self.m.0, self.m.1);
        self.over |= on;
        on
    }

    /// The same for something clickable, with a tick when the pointer arrives.
    pub fn hover(&mut self, id: u64, r: Rect) -> bool {
        #[cfg(test)]
        self.spots.push((id, r));
        let on = self.area(r) && (self.grip == 0 || self.grip == id);
        if on {
            self.hot = id;
            if self.was_hot != id {
                self.sounds.push(Sfx::Hover);
            }
        }
        on
    }

    /// Pressed right now?
    pub fn press(&mut self, id: u64, r: Rect) -> bool {
        if self.hover(id, r) && self.hit {
            self.hit = false;
            self.grip = id;
            return true;
        }
        false
    }

    /// Pressed and let go on the same thing?
    pub fn click(&mut self, id: u64, r: Rect) -> bool {
        self.press(id, r);
        let done = self.up && self.grip == id && r.has(self.m.0, self.m.1) && !self.mute;
        if done {
            self.up = false;
            self.grip = 0;
        }
        done
    }

    /// Everything until [`Ui::unroll`] belongs to something `tall`, of which only `area` can be seen.
    /// `at` is how far down one has gone, and the last four pixels on the right are for the bar.
    pub fn roll(&mut self, area: Rect, tall: i32, at: &mut i32) -> Roll {
        let inside = self.area(area);
        let far = (tall - area.h).max(0);
        if inside && far > 0 && self.wheel != 0 {
            *at -= self.wheel * 30;
            self.wheel = 0;
        }
        *at = (*at).clamp(0, far);
        let r = Roll { area, clip: self.c.narrow(area), muted: self.mute, tall };
        self.mute |= !inside;
        r
    }

    pub fn unroll(&mut self, id: u64, r: Roll, at: &mut i32) {
        self.mute = r.muted;
        self.c.set_clip(r.clip);
        let far = r.tall - r.area.h;
        if far <= 0 || r.area.h < 16 {
            return;
        }
        let bar = rect(r.area.x + r.area.w - 4, r.area.y, 4, r.area.h);
        let long = (r.area.h * r.area.h / r.tall).clamp(10, r.area.h - 4);
        self.press(id, bar);
        if self.grip == id && self.down {
            *at = (self.m.1 - bar.y - long / 2).clamp(0, r.area.h - long) * far / (r.area.h - long);
        }
        self.c.rect(rect(bar.x + 1, bar.y, 3, bar.h), alpha(0x120a10, 200));
        let on = self.hot == id;
        self.c.rect(rect(bar.x + 1, bar.y + (r.area.h - long) * *at / far, 3, long), solid(if on { pal::GLOW } else { pal::AMBER }));
    }

    // ---- surfaces -----------------------------------------------------------------------

    /// The shadow of a box that gets drawn next, and only as much of it as one will see.
    fn shadow(&mut self, r: Rect, dx: i32, dy: i32, dark: u32) {
        for q in [rect(r.x + r.w - 1, r.y, dx + 1, r.h + dy), rect(r.x, r.y + r.h - 1, r.w - 1, dy + 1)] {
            let old = self.c.narrow(q);
            self.c.soft(rect(r.x + dx, r.y + dy, r.w, r.h), alpha(0x0c0812, dark));
            self.c.set_clip(old);
        }
    }

    pub fn panel(&mut self, r: Rect) {
        self.area(r);
        self.shadow(r, 2, 3, 90);
        self.c.soft(r, INK);
        let i = r.inset(1);
        self.c.soft(i, alpha(0x2c203c, 246));
        self.c.rect(rect(i.x + 1, i.y, i.w - 2, 1), solid(0x5d4579));
        self.c.rect(rect(i.x, i.y + 1, 1, i.h - 2), solid(0x44325c));
        self.c.rect(rect(i.x + 1, i.y + i.h - 1, i.w - 2, 1), solid(0x1e162b));
    }

    /// A panel with a heading on an orange ribbon. Returns the space below it.
    pub fn sheet(&mut self, r: Rect, title: &str) -> Rect {
        self.panel(r);
        let bar = rect(r.x + 1, r.y + 1, r.w - 2, 17);
        self.c.soft(bar, solid(0xc85a1e));
        self.c.rect(rect(bar.x + 1, bar.y, bar.w - 2, 1), solid(0xff9f4a));
        self.c.rect(rect(bar.x, bar.y + bar.h - 1, bar.w, 1), solid(0x7a2f18));
        self.c.rect(rect(bar.x, bar.y + bar.h, bar.w, 1), INK);
        self.c.label(bar.x + 7, bar.y + 4, title, TEXT);
        rect(r.x + 8, r.y + 25, r.w - 16, r.h - 33)
    }

    pub fn paper(&mut self, r: Rect) {
        self.shadow(r, 1, 2, 110);
        self.c.soft(r, INK);
        let i = r.inset(1);
        self.c.soft(i, solid(0xf2deb7));
        self.c.rect(rect(i.x + 1, i.y + i.h - 1, i.w - 2, 1), solid(0xc6a274));
        self.c.rect(rect(i.x + 1, i.y, i.w - 2, 1), solid(0xfff3d6));
    }

    // ---- bits and pieces ----------------------------------------------------------------

    /// Draw an icon; plain white ones take the given tint.
    pub fn icon(&mut self, i: Icon, x: i32, y: i32, tint: u32) {
        let s = art(i);
        for j in 0..s.h {
            for k in 0..s.w {
                let c = s.col[(j * s.w + k) as usize];
                if c != 0 {
                    let c = if c == 0xf4f1e4 && s.w <= 9 { tint } else { solid(c) };
                    self.c.dot(x + k, y + j, c);
                }
            }
        }
    }

    /// A key on a keyboard. Returns its width.
    pub fn keycap(&mut self, x: i32, y: i32, s: &str) -> i32 {
        let w = (font::width(s) + 7).max(12);
        self.c.soft(rect(x, y, w, 13), INK);
        self.c.soft(rect(x + 1, y + 1, w - 2, 10), solid(0xf2deb7));
        self.c.rect(rect(x + 2, y + 10, w - 4, 1), solid(0xc6a274));
        self.c.text(x + (w - font::width(s) + 1) / 2, y + 2, s, DARK);
        w
    }

    fn face(&mut self, r: Rect, look: Look, on: bool, held: bool) -> i32 {
        let (light, mid, low) = match look {
            Look::Pumpkin if on => (0xffc070, 0xef7e2c, 0xa8461a),
            Look::Pumpkin => (0xffa84e, 0xdd6a22, 0x923a18),
            Look::Plum if on => (0x9275b8, 0x614682, 0x35264c),
            Look::Plum => (0x7658a0, 0x4a3566, 0x2b1e3e),
            Look::Red if on => (0xff8f7c, 0xd84a40, 0x7f2428),
            Look::Red => (0xe87060, 0xb93a36, 0x6b1f24),
        };
        self.c.soft(r, INK);
        let i = r.inset(1);
        self.c.soft(i, solid(mid));
        if held {
            self.c.rect(rect(i.x + 1, i.y, i.w - 2, 2), solid(low));
            1
        } else {
            self.c.rect(rect(i.x + 1, i.y, i.w - 2, 1), solid(light));
            self.c.rect(rect(i.x + 1, i.y + i.h - 2, i.w - 2, 2), solid(low));
            0
        }
    }

    pub fn button(&mut self, id: u64, r: Rect, text: &str, look: Look) -> bool {
        let done = self.click(id, r);
        let on = self.hot == id;
        let dy = self.face(r, look, on, on && self.down && self.grip == id);
        self.c.centered(r.x + r.w / 2, r.y + (r.h - 9) / 2 + dy, text, TEXT);
        if done {
            self.sounds.push(Sfx::Tap);
        }
        done
    }

    /// A button without a frame, only there when one looks at it.
    pub fn mini(&mut self, id: u64, r: Rect, i: Icon, tip: (&str, &str)) -> bool {
        let done = self.press(id, r);
        let on = self.hot == id;
        if on {
            self.c.soft(r, solid(0x614682));
            self.say(tip.0, tip.1, "", r);
        }
        let s = art(i);
        self.icon(i, r.x + (r.w - s.w) / 2, r.y + (r.h - s.h) / 2, if on { TEXT } else { DIM });
        if done {
            self.sounds.push(Sfx::Tap);
        }
        done
    }

    /// A small square button that reacts the moment it is pressed.
    pub fn tool(&mut self, id: u64, r: Rect, i: Icon, lit: bool, tip: (&str, &str, &'static str)) -> bool {
        let done = self.press(id, r);
        let on = self.hot == id;
        let dy = self.face(r, if lit { Look::Pumpkin } else { Look::Plum }, on, on && self.down && self.grip == id);
        let s = art(i);
        self.icon(i, r.x + (r.w - s.w) / 2, r.y + (r.h - s.h) / 2 + dy, TEXT);
        if on {
            self.say(tip.0, tip.1, tip.2, r);
        }
        if done {
            self.sounds.push(Sfx::Tap);
        }
        done
    }

    pub fn say(&mut self, title: &str, body: &str, key: &'static str, by: Rect) {
        self.tip = Some(Tip { title: title.into(), body: body.into(), note: String::new(), key, by, left: false });
    }

    /// The same, hanging to the left of something tall.
    pub fn say_left(&mut self, title: &str, body: &str, by: Rect) {
        self.tip = Some(Tip { title: title.into(), body: body.into(), note: String::new(), key: "", by, left: true });
    }

    /// Add a small line to what was just said.
    pub fn note(&mut self, s: &str) {
        if let Some(t) = &mut self.tip {
            t.note = s.into();
        }
    }

    /// A handle on a track. Takes and returns 0..1.
    pub fn slider(&mut self, id: u64, r: Rect, v: f32) -> f32 {
        self.press(id, rect(r.x - 3, r.y - 2, r.w + 6, r.h + 4));
        let mut v = clamp01(v);
        if self.grip == id && self.down {
            v = clamp01((self.m.0 - r.x) as f32 / r.w as f32);
        }
        let y = r.y + r.h / 2;
        self.c.soft(rect(r.x - 1, y - 2, r.w + 2, 5), INK);
        self.c.rect(rect(r.x, y - 1, r.w, 3), solid(0x4a3566));
        let x = (v * r.w as f32) as i32;
        self.c.rect(rect(r.x, y - 1, x, 3), solid(0xf59038));
        self.c.rect(rect(r.x, y - 1, x, 1), solid(0xffbe62));
        self.icon(Icon::Knob, r.x + x - 4, y - 4, TEXT);
        v
    }

    /// An on/off switch. Returns the new state.
    pub fn switch(&mut self, id: u64, x: i32, y: i32, on: bool) -> bool {
        let r = rect(x, y, 24, 11);
        let on = on ^ self.click(id, r);
        self.c.soft(r, INK);
        self.c.soft(r.inset(1), solid(if on { 0x5a9140 } else { 0x43305a }));
        let k = rect(if on { x + 13 } else { x + 1 }, y + 1, 10, 9);
        self.c.soft(k, solid(if self.hot == id { 0xffffff } else { 0xf2deb7 }));
        self.c.rect(rect(k.x + 1, k.y + 8, 8, 1), solid(0xc6a274));
        on
    }

    /// A line of text the player can type into.
    pub fn field(&mut self, id: u64, r: Rect, s: &mut String, hint: &str) {
        if self.press(id, r) {
            self.focus = id;
            self.sounds.push(Sfx::Tap);
        } else if self.hit && self.focus == id {
            self.focus = 0;
        }
        let on = self.listens(id);
        if on {
            for ch in self.typed.chars().filter(|c| !c.is_control()) {
                if font::width(s) < r.w - 14 {
                    s.push(ch);
                }
            }
            for _ in 0..self.back {
                s.pop();
            }
        }
        self.c.soft(r, INK);
        self.c.soft(r.inset(1), solid(if on { 0xfff3d6 } else { 0xe0c9a0 }));
        let y = r.y + (r.h - 9) / 2;
        let w = if s.is_empty() && !on {
            self.c.text(r.x + 5, y, hint, solid(0x9a7f5e));
            0
        } else {
            self.c.text(r.x + 5, y, s, DARK)
        };
        if on && (self.t * 2.0).fract() < 0.55 {
            self.c.rect(rect(r.x + 5 + w, y - 1, 1, 9), DARK);
        }
    }

    /// A line of any length that can be changed in the middle, too. Says whether it was.
    pub fn line(&mut self, id: u64, r: Rect, s: &mut String, hint: &str, bad: bool) -> bool {
        let room = r.w - 9;
        let on = self.focus == id;
        let shift = |s: &str, caret: usize| {
            let (x, all) = (font::width(&s.chars().take(caret).collect::<String>()), font::width(s));
            if all <= room { 0 } else { (x - room * 2 / 3).clamp(0, all - room) }
        };
        let was = if on { shift(s, self.caret) } else { 0 };
        if self.press(id, r) {
            self.focus = id;
            self.caret = letter_at(s, self.m.0 - r.x - 4 + was);
            if !on {
                self.sounds.push(Sfx::Tap);
            }
        } else if self.hit && on {
            self.focus = 0;
        }
        let on = self.listens(id);
        let mut new = false;
        if on {
            self.caret = self.caret.min(s.chars().count());
            let byte = |s: &str, n: usize| s.char_indices().nth(n).map_or(s.len(), |c| c.0);
            for ch in self.typed.chars().filter(|c| !c.is_control()) {
                if s.len() < 2000 {
                    s.insert(byte(s, self.caret), ch);
                    self.caret += 1;
                    new = true;
                }
            }
            for _ in 0..self.back {
                if self.caret > 0 {
                    self.caret -= 1;
                    s.remove(byte(s, self.caret));
                    new = true;
                }
            }
            let long = s.chars().count();
            for k in std::mem::take(&mut self.nav) {
                match k {
                    Nav::Left => self.caret = self.caret.saturating_sub(1),
                    Nav::Right => self.caret = (self.caret + 1).min(long),
                    Nav::Home => self.caret = 0,
                    Nav::End => self.caret = long,
                    Nav::Delete if self.caret < s.chars().count() => {
                        s.remove(byte(s, self.caret));
                        new = true;
                    }
                    k => self.nav.push(k),
                }
            }
        }
        self.c.soft(r, if bad { solid(0xe5483f) } else { INK });
        self.c.soft(r.inset(1), solid(if on { 0xfff3d6 } else if s.is_empty() { 0xb9a5a0 } else { 0xe0c9a0 }));
        let y = r.y + (r.h - 9) / 2;
        let old = self.c.narrow(r.inset(2));
        if s.is_empty() && !on {
            self.c.text(r.x + 4, y, hint, solid(0x82707a));
        } else {
            let x = r.x + 4 - if on { shift(s, self.caret) } else { 0 };
            self.c.text(x, y, s, DARK);
            if on && (self.t * 2.0).fract() < 0.55 {
                let to: String = s.chars().take(self.caret).collect();
                let dx = if self.caret == 0 { -1 } else { font::width(&to) };
                self.c.rect(rect(x + dx, y - 1, 1, 10), DARK);
            }
        }
        self.c.set_clip(old);
        new
    }

    /// Wrapped text. Returns the height used.
    pub fn prose(&mut self, x: i32, y: i32, w: i32, s: &str, c: u32) -> i32 {
        let mut n = 0;
        for line in font::wrap(s, w) {
            self.c.text(x, y + n, &line, c);
            n += font::LINE;
        }
        n
    }

    /// Paper tag next to whatever is being pointed at.
    pub fn draw_tip(&mut self) {
        let near = |p: (i32, i32)| (p.0 - self.m.0).abs().max((p.1 - self.m.1).abs()) < 4;
        if self.down {
            self.known = Some((self.hot, self.m));
        } else if self.known.is_some_and(|(id, p)| id != self.hot && !near(p)) {
            self.known = None;
        }
        let Some(t) = self.tip.take().filter(|_| self.known.is_none()) else { return };
        let cap = if t.key.is_empty() { 0 } else { (font::width(t.key) + 7).max(12) + 6 };
        let body = if t.body.is_empty() { Vec::new() } else { font::wrap(&t.body, 170) };
        let note = if t.note.is_empty() { 0 } else { font::LINE + 1 };
        let wide = body.iter().map(|l| font::width(l)).max().unwrap_or(0).max(font::width(&t.title) + cap).max(font::width(&t.note));
        let (w, h) = (wide + 12, 17 + body.len() as i32 * font::LINE + note);
        let (x, y) = if t.left {
            ((t.by.x - w - 5).max(3), (t.by.y + t.by.h / 2 - h / 2).clamp(3, (self.c.h - h - 3).max(3)))
        } else {
            let x = (t.by.x + t.by.w / 2 - w / 2).clamp(3, (self.c.w - w - 3).max(3));
            (x, if t.by.y - h - 5 > 2 { t.by.y - h - 5 } else { t.by.y + t.by.h + 5 })
        };
        self.paper(rect(x, y, w, h));
        self.c.text(x + 6, y + 4, &t.title, solid(0x8a2f12));
        if cap > 0 {
            self.keycap(x + w - cap, y + 2, t.key);
        }
        for (i, l) in body.iter().enumerate() {
            self.c.text(x + 6, y + 14 + i as i32 * font::LINE, l, DARK);
        }
        self.c.text(x + 6, y + 15 + body.len() as i32 * font::LINE, &t.note, solid(0xa38059));
    }
}

/// Draw a sprite shrunk to fit a box, standing on its bottom edge.
pub fn stand_in(c: &mut Canvas, s: &Sprite, r: Rect, fade: u32) {
    if s.w == 0 || s.h == 0 {
        return;
    }
    let k = (s.w as f32 / r.w as f32).max(s.h as f32 / r.h as f32).max(1.0);
    let h = ((s.h as f32 / k) as i32).max(1);
    c.sprite_in(s, rect(r.x, r.y + r.h - h, r.w, h), fade);
}

/// Ease in and out.
pub fn smooth(t: f32) -> f32 {
    let t = clamp01(t);
    t * t * (3.0 - 2.0 * t)
}

/// Between which letters of a line one has to click to get `x` pixels from its start.
pub fn letter_at(s: &str, x: i32) -> usize {
    let mut at = 0;
    for (i, c) in s.chars().enumerate() {
        let w = font::glyph(c).w + 1;
        if x < at + w / 2 {
            return i;
        }
        at += w;
    }
    s.chars().count()
}

/// As much of a text as fits into so many pixels.
pub fn cut(s: &str, wide: i32) -> String {
    if font::width(s) <= wide {
        return s.to_string();
    }
    let mut t = String::new();
    let mut at = font::width("..") + 1;
    for c in s.chars() {
        at += font::glyph(c).w + 1;
        if at > wide {
            break;
        }
        t.push(c);
    }
    t.trim_end().to_string() + ".."
}
