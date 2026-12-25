//! Broadphase: a flat uniform grid rebuilt with a counting sort. No pointers, no trees.

use crate::math::*;

pub const CELL: f32 = 32.0;

#[derive(Clone, Copy, Debug, Default)]
pub struct Entry {
    pub b: Aabb,
    pub shape: u32,
    pub body: u32,
}

pub struct Grid {
    org: V2,
    pub cols: i32,
    pub rows: i32,
    start: Vec<u32>,
    items: Vec<Entry>,
}

impl Grid {
    pub fn new(bounds: Aabb) -> Grid {
        let s = bounds.size();
        let cols = (s.x / CELL).ceil().max(1.0) as i32;
        let rows = (s.y / CELL).ceil().max(1.0) as i32;
        Grid { org: bounds.lo, cols, rows, start: vec![0; (cols * rows) as usize + 2], items: Vec::new() }
    }

    #[inline(always)]
    pub fn cell_of(&self, p: V2) -> (i32, i32) {
        // `as i32` saturates, so far-away and broken coordinates still land on an edge cell.
        let x = ((p.x - self.org.x) * (1.0 / CELL)) as i32;
        let y = ((p.y - self.org.y) * (1.0 / CELL)) as i32;
        (x.clamp(0, self.cols - 1), y.clamp(0, self.rows - 1))
    }

    #[inline(always)]
    pub fn range(&self, b: &Aabb) -> (i32, i32, i32, i32) {
        let (x0, y0) = self.cell_of(b.lo);
        let (x1, y1) = self.cell_of(b.hi);
        (x0, y0, x1, y1)
    }

    #[inline(always)]
    pub fn cell(&self, x: i32, y: i32) -> &[Entry] {
        let c = (y * self.cols + x) as usize;
        &self.items[self.start[c] as usize..self.start[c + 1] as usize]
    }

    /// Replace the whole grid's contents.
    pub fn rebuild(&mut self, entries: &[Entry]) {
        let cells = (self.cols * self.rows) as usize;
        self.start.fill(0);
        // Count each cell into the slot after it, so the prefix sum gives every cell's end.
        let mut total = 0u32;
        for e in entries {
            let (x0, y0, x1, y1) = self.range(&e.b);
            for y in y0..=y1 {
                for x in x0..=x1 {
                    self.start[(y * self.cols + x) as usize + 1] += 1;
                    total += 1;
                }
            }
        }
        for c in 0..cells {
            self.start[c + 1] += self.start[c];
        }
        self.items.clear();
        self.items.resize(total as usize, Entry::default());
        // Walk backwards so each cell keeps insertion order.
        for e in entries.iter().rev() {
            let (x0, y0, x1, y1) = self.range(&e.b);
            for y in y0..=y1 {
                for x in x0..=x1 {
                    let c = (y * self.cols + x) as usize;
                    self.start[c + 1] -= 1;
                    self.items[self.start[c + 1] as usize] = *e;
                }
            }
        }
        // Shift the starts back down by one cell.
        for c in 0..cells {
            self.start[c] = self.start[c + 1];
        }
        self.start[cells] = total;
        self.start[cells + 1] = total;
    }

    /// Visit every entry whose box overlaps `b` exactly once.
    #[inline]
    pub fn query(&self, b: &Aabb, mut f: impl FnMut(&Entry)) {
        let (x0, y0, x1, y1) = self.range(b);
        for y in y0..=y1 {
            for x in x0..=x1 {
                for e in self.cell(x, y) {
                    if e.b.hits(b) && self.cell_of(e.b.lo.max(b.lo)) == (x, y) {
                        f(e);
                    }
                }
            }
        }
    }

    /// Visit entries in every cell a segment passes through. May repeat an entry.
    pub fn walk(&self, a: V2, b: V2, mut f: impl FnMut(&Entry)) {
        let (mut x, mut y) = self.cell_of(a);
        let (ex, ey) = self.cell_of(b);
        let d = b - a;
        let (sx, sy) = (if d.x >= 0.0 { 1 } else { -1 }, if d.y >= 0.0 { 1 } else { -1 });
        let inv = v2(if d.x.abs() > 1e-9 { 1.0 / d.x } else { f32::MAX }, if d.y.abs() > 1e-9 { 1.0 / d.y } else { f32::MAX });
        let edge = |c: i32, s: i32, o: f32| o + (c + (s > 0) as i32) as f32 * CELL;
        let mut tx = if d.x.abs() > 1e-9 { (edge(x, sx, self.org.x) - a.x) * inv.x } else { f32::MAX };
        let mut ty = if d.y.abs() > 1e-9 { (edge(y, sy, self.org.y) - a.y) * inv.y } else { f32::MAX };
        let (dtx, dty) = ((CELL * inv.x).abs(), (CELL * inv.y).abs());
        for _ in 0..(self.cols + self.rows + 4) {
            for e in self.cell(x, y) {
                f(e);
            }
            if (x, y) == (ex, ey) {
                break;
            }
            if tx < ty {
                x += sx;
                tx += dtx;
            } else {
                y += sy;
                ty += dty;
            }
            if x < 0 || y < 0 || x >= self.cols || y >= self.rows {
                break;
            }
        }
    }
}
