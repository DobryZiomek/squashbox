//! The interface layer: a transparent pixel canvas drawn over the world at its own scale.

use super::font;
use super::pix::Sprite;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

pub const fn rect(x: i32, y: i32, w: i32, h: i32) -> Rect {
    Rect { x, y, w, h }
}

impl Rect {
    pub fn has(&self, x: i32, y: i32) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.w && y < self.y + self.h
    }
    pub fn inset(&self, m: i32) -> Rect {
        rect(self.x + m, self.y + m, self.w - 2 * m, self.h - 2 * m)
    }
    fn cut(&self, o: Rect) -> Rect {
        let (x0, y0) = (self.x.max(o.x), self.y.max(o.y));
        let (x1, y1) = ((self.x + self.w).min(o.x + o.w), (self.y + self.h).min(o.y + o.h));
        rect(x0, y0, (x1 - x0).max(0), (y1 - y0).max(0))
    }
}

/// Lay one colour, neither quite opaque nor quite clear, over another.
#[inline]
fn over(d: u32, c: u32) -> u32 {
    let (a, da) = (c >> 24, d >> 24);
    if da == 0 {
        return c;
    }
    if da == 255 {
        // The usual case, and one without slow divisions.
        let f = |s: u32| ((c >> s & 255) * a + (d >> s & 255) * (255 - a)) / 255 << s;
        return 0xff00_0000 | f(16) | f(8) | f(0);
    }
    let keep = da * (255 - a) / 255;
    let oa = a + keep;
    let f = |s: u32| ((c >> s & 255) * a + (d >> s & 255) * keep) / oa << s;
    oa << 24 | f(16) | f(8) | f(0)
}

/// Opaque colour from 0xRRGGBB.
pub const fn solid(c: u32) -> u32 {
    c & 0xff_ffff | 0xff00_0000
}
/// Colour with opacity 0..255.
pub const fn alpha(c: u32, a: u32) -> u32 {
    c & 0xff_ffff | a << 24
}

#[derive(Default)]
pub struct Canvas {
    pub w: i32,
    pub h: i32,
    /// 0xAARRGGBB, not premultiplied.
    pub px: Vec<u32>,
    clip: Rect,
}

impl Canvas {
    pub fn reset(&mut self, w: i32, h: i32) {
        self.w = w;
        self.h = h;
        self.px.clear();
        self.px.resize((w * h) as usize, 0);
        self.clip = rect(0, 0, w, h);
    }
    pub fn set_clip(&mut self, r: Rect) {
        self.clip = r.cut(rect(0, 0, self.w, self.h));
    }
    /// Leave out even more than already gets left out. Returns what `set_clip` needs to undo it.
    pub fn narrow(&mut self, r: Rect) -> Rect {
        let new = r.cut(self.clip);
        std::mem::replace(&mut self.clip, new)
    }
    pub fn no_clip(&mut self) {
        self.clip = rect(0, 0, self.w, self.h);
    }

    #[inline]
    fn blend(&mut self, i: usize, c: u32) {
        match c >> 24 {
            255 => self.px[i] = c,
            0 => {}
            _ => self.px[i] = over(self.px[i], c),
        }
    }
    #[inline]
    pub fn dot(&mut self, x: i32, y: i32, c: u32) {
        if self.clip.has(x, y) {
            self.blend((y * self.w + x) as usize, c);
        }
    }
    pub fn rect(&mut self, r: Rect, c: u32) {
        let r = r.cut(self.clip);
        if r.w <= 0 || c >> 24 == 0 {
            return;
        }
        for y in r.y..r.y + r.h {
            let from = (y * self.w + r.x) as usize;
            let row = &mut self.px[from..from + r.w as usize];
            if c >> 24 == 255 {
                row.fill(c);
            } else {
                row.iter_mut().for_each(|d| *d = over(*d, c));
            }
        }
    }
    pub fn frame(&mut self, r: Rect, c: u32) {
        self.rect(rect(r.x, r.y, r.w, 1), c);
        self.rect(rect(r.x, r.y + r.h - 1, r.w, 1), c);
        self.rect(rect(r.x, r.y + 1, 1, r.h - 2), c);
        self.rect(rect(r.x + r.w - 1, r.y + 1, 1, r.h - 2), c);
    }
    /// A filled box with its corner pixels nibbled off.
    pub fn soft(&mut self, r: Rect, c: u32) {
        self.rect(rect(r.x + 1, r.y, r.w - 2, 1), c);
        self.rect(rect(r.x, r.y + 1, r.w, r.h - 2), c);
        self.rect(rect(r.x + 1, r.y + r.h - 1, r.w - 2, 1), c);
    }
    pub fn line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, c: u32) {
        let n = (x1 - x0).abs().max((y1 - y0).abs()).max(1);
        for i in 0..=n {
            self.dot(x0 + (x1 - x0) * i / n, y0 + (y1 - y0) * i / n, c);
        }
    }

    pub fn text(&mut self, x: i32, y: i32, s: &str, c: u32) -> i32 {
        let mut cx = x;
        for ch in s.chars() {
            let g = font::glyph(ch);
            for (j, &row) in g.rows.iter().enumerate() {
                for i in 0..g.w {
                    if row >> (g.w - 1 - i) & 1 != 0 {
                        self.dot(cx + i, y + j as i32, c);
                    }
                }
            }
            cx += g.w + 1;
        }
        cx - x
    }
    /// Text with a one-pixel drop shadow, readable over anything.
    pub fn label(&mut self, x: i32, y: i32, s: &str, c: u32) -> i32 {
        self.text(x + 1, y + 1, s, alpha(0x120d18, 190));
        self.text(x, y, s, c)
    }
    pub fn centered(&mut self, x: i32, y: i32, s: &str, c: u32) {
        self.label(x - font::width(s) / 2, y, s, c);
    }

    pub fn sprite(&mut self, s: &Sprite, x: i32, y: i32) {
        for j in 0..s.h {
            for i in 0..s.w {
                let c = s.col[(j * s.w + i) as usize];
                if c != 0 {
                    self.dot(x + i, y + j, solid(c));
                }
            }
        }
    }
    /// Draw centred in a box, shrunk if it doesn't fit. Big sprites are averaged down so thin
    /// details survive.
    pub fn sprite_in(&mut self, s: &Sprite, r: Rect, fade: u32) {
        if s.w == 0 || s.h == 0 {
            return;
        }
        let k = (s.w as f32 / r.w as f32).max(s.h as f32 / r.h as f32).max(1.0);
        let (w, h) = (((s.w as f32 / k) as i32).max(1), ((s.h as f32 / k) as i32).max(1));
        let (ox, oy) = (r.x + (r.w - w) / 2, r.y + (r.h - h) / 2);
        for y in 0..h {
            for x in 0..w {
                let (x0, x1) = ((x as f32 * k) as i32, (((x + 1) as f32 * k).ceil() as i32).min(s.w));
                let (y0, y1) = ((y as f32 * k) as i32, (((y + 1) as f32 * k).ceil() as i32).min(s.h));
                let (mut sum, mut n, mut all) = ([0u32; 3], 0, 0);
                for j in y0..y1 {
                    for i in x0..x1 {
                        let c = s.col[(j * s.w + i) as usize];
                        all += 1;
                        if c != 0 {
                            n += 1;
                            sum[0] += c >> 16 & 255;
                            sum[1] += c >> 8 & 255;
                            sum[2] += c & 255;
                        }
                    }
                }
                if n * 5 >= all * 2 && n > 0 {
                    self.dot(ox + x, oy + y, fade << 24 | (sum[0] / n) << 16 | (sum[1] / n) << 8 | sum[2] / n);
                }
            }
        }
    }

    /// Blend one canvas row over a row of the window.
    pub fn overlay_row(&self, y: usize, scale: usize, row: &mut [u32]) {
        let w = self.w as usize;
        let src = &self.px[y * w..(y + 1) * w];
        for (chunk, &c) in row.chunks_mut(scale).zip(src) {
            let a = c >> 24;
            if a == 0 {
                continue;
            }
            if a == 255 {
                chunk.fill(c & 0xff_ffff);
            } else {
                for d in chunk {
                    let f = |s: u32| ((c >> s & 255) * a + (*d >> s & 255) * (255 - a)) / 255 << s;
                    *d = f(16) | f(8) | f(0);
                }
            }
        }
    }
}
