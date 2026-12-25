//! Turns pictures into physical things: collision shapes, mass and balance all come from pixels.

use crate::gfx::pix::*;
use crate::math::*;
use crate::phys::Poly;

pub struct Solid {
    pub polys: Vec<Poly>,
    pub mass: f32,
    pub inertia: f32,
    /// Centre of mass in sprite pixels. The polygons are relative to it.
    pub org: V2,
    pub main: Mat,
    pub count: u32,
}

/// Hulls are accepted once this much of their area is really filled.
const FULL: f32 = 0.86;
const MOST: usize = 12;

/// Column extents of a pixel region: for every column with pixels, its first and last row + 1.
struct Lines {
    at: Vec<(i32, i32, i32)>,
    /// Pixels in all lines before each one.
    sum: Vec<u32>,
}

impl Lines {
    /// `turned` swaps the axes, which gives row extents instead.
    fn of(s: &Sprite, r: [i32; 4], turned: bool) -> Lines {
        let [x0, y0, x1, y1] = r;
        let (mut at, mut sum) = (Vec::new(), vec![0]);
        let (a0, a1, b0, b1) = if turned { (y0, y1, x0, x1) } else { (x0, x1, y0, y1) };
        for a in a0..a1 {
            let full = |b: i32| {
                let (x, y) = if turned { (b, a) } else { (a, b) };
                s.mat[(y * s.w + x) as usize] != 0
            };
            if let Some(lo) = (b0..b1).find(|&b| full(b)) {
                let hi = (b0..b1).rev().find(|&b| full(b)).unwrap_or(lo) + 1;
                at.push((a, lo, hi));
                sum.push(sum[sum.len() - 1] + (lo..hi).filter(|&b| full(b)).count() as u32);
            }
        }
        Lines { at, sum }
    }

    /// Area of the convex hull of lines `range`.
    fn hull_area(&self, range: std::ops::Range<usize>) -> f32 {
        let l = &self.at[range];
        if l.is_empty() {
            return 0.0;
        }
        // Lower and upper chains over the pixel corners, already sorted along the axis.
        let chain = |sign: i32| {
            let mut h: Vec<(i32, i32)> = Vec::with_capacity(l.len() * 2);
            for &(a, lo, hi) in l {
                let v = if sign < 0 { lo } else { hi };
                for a in [a, a + 1] {
                    if let Some(last) = h.last_mut() {
                        if last.0 == a {
                            // Same column edge seen from both sides: keep the outer corner.
                            if (v - last.1) * sign > 0 {
                                last.1 = v;
                                let p = h.pop().unwrap_or((a, v));
                                push(&mut h, p, sign);
                            }
                            continue;
                        }
                    }
                    push(&mut h, (a, v), sign);
                }
            }
            h.windows(2).map(|w| (w[1].0 - w[0].0) as f32 * (w[0].1 + w[1].1) as f32 * 0.5).sum::<f32>()
        };
        chain(1) - chain(-1)
    }
}

fn push(h: &mut Vec<(i32, i32)>, p: (i32, i32), sign: i32) {
    while h.len() >= 2 {
        let (a, b) = (h[h.len() - 2], h[h.len() - 1]);
        let turn = (b.0 - a.0) * (p.1 - b.1) - (b.1 - a.1) * (p.0 - b.0);
        if turn * sign >= 0 {
            h.pop();
        } else {
            break;
        }
    }
    h.push(p);
}

fn hull_of(s: &Sprite, r: [i32; 4]) -> Option<Poly> {
    let l = Lines::of(s, r, false);
    let mut pts = Vec::with_capacity(l.at.len() * 4);
    for &(x, lo, hi) in &l.at {
        for x in [x, x + 1] {
            pts.push(v2(x as f32, lo as f32));
            pts.push(v2(x as f32, hi as f32));
        }
    }
    Poly::hull(&mut pts)
}

/// Cover a region with convex pieces, splitting where it saves the most empty space.
fn cover(s: &Sprite, r: [i32; 4], depth: u32, out: &mut Vec<Poly>) {
    let (cols, rows) = (Lines::of(s, r, false), Lines::of(s, r, true));
    if cols.at.is_empty() {
        return;
    }
    // Shrink to what is really there.
    let r = [cols.at[0].0, rows.at[0].0, cols.at[cols.at.len() - 1].0 + 1, rows.at[rows.at.len() - 1].0 + 1];
    let whole = cols.hull_area(0..cols.at.len());
    let count = cols.sum[cols.at.len()];
    let accept = |out: &mut Vec<Poly>| {
        out.extend(hull_of(s, r));
    };
    if depth == 0 || count as f32 >= whole * FULL || whole - (count as f32) < 9.0 || out.len() + 1 >= MOST {
        return accept(out);
    }
    let mut best = (whole * 0.96, 0usize, false);
    for (lines, turned) in [(&cols, false), (&rows, true)] {
        let n = lines.at.len();
        let step = (n / 40).max(1);
        for k in (1..n).step_by(step) {
            let cost = lines.hull_area(0..k) + lines.hull_area(k..n);
            if cost < best.0 {
                best = (cost, k, turned);
            }
        }
    }
    if best.1 == 0 && (count as f32) < whole * 0.7 {
        // Rings and frames: no single cut helps yet, so peel off the biggest solid side.
        let mut most = 0.0;
        for (lines, turned) in [(&cols, false), (&rows, true)] {
            let n = lines.at.len();
            for k in 1..n {
                for part in [0..k, k..n] {
                    let area = lines.hull_area(part.clone());
                    let full = (lines.sum[part.end] - lines.sum[part.start]) as f32;
                    if full > most && full >= area * 0.95 {
                        most = full;
                        best = (whole, k, turned);
                    }
                }
            }
        }
    }
    if best.1 == 0 {
        return accept(out);
    }
    if best.2 {
        let y = rows.at[best.1].0;
        cover(s, [r[0], r[1], r[2], y], depth - 1, out);
        cover(s, [r[0], y, r[2], r[3]], depth - 1, out);
    } else {
        let x = cols.at[best.1].0;
        cover(s, [r[0], r[1], x, r[3]], depth - 1, out);
        cover(s, [x, r[1], r[2], r[3]], depth - 1, out);
    }
}

/// Is the picture a clean disc?
fn is_round(s: &Sprite) -> bool {
    if s.w != s.h || s.w < 7 {
        return false;
    }
    let r = s.w as f32 * 0.5;
    for y in 0..s.h {
        for x in 0..s.w {
            let d = (x as f32 + 0.5 - r).span(y as f32 + 0.5 - r);
            let full = s.mat[(y * s.w + x) as usize] != 0;
            if (full && d > r + 0.4) || (!full && d < r - 1.3) {
                return false;
            }
        }
    }
    true
}

/// Work out everything physics needs to know about a picture. `None` when nothing is left of it.
pub fn solid(s: &Sprite) -> Option<Solid> {
    let mut per = [0u32; 16];
    let (mut mass, mut c) = (0.0f32, V2::ZERO);
    let dens: [f32; 16] = std::array::from_fn(|i| Mat::from_u8(i as u8).info().density);
    for y in 0..s.h {
        for x in 0..s.w {
            let m = s.mat[(y * s.w + x) as usize];
            if m != 0 {
                let d = dens[(m & 15) as usize];
                per[(m & 15) as usize] += 1;
                mass += d;
                c += v2(x as f32 + 0.5, y as f32 + 0.5) * d;
            }
        }
    }
    let count: u32 = per.iter().sum();
    if count == 0 || mass <= 0.0 {
        return None;
    }
    let mut org = c * (1.0 / mass);
    let round = is_round(s);
    if round {
        org = v2(s.w as f32 * 0.5, s.h as f32 * 0.5);
    }
    let mut inertia = 0.0;
    for y in 0..s.h {
        for x in 0..s.w {
            let m = s.mat[(y * s.w + x) as usize];
            if m != 0 {
                inertia += dens[(m & 15) as usize] * ((v2(x as f32 + 0.5, y as f32 + 0.5) - org).len2() + 0.17);
            }
        }
    }
    let mut polys = Vec::new();
    if round {
        polys.push(Poly::circle(V2::ZERO, s.w as f32 * 0.5));
    } else {
        cover(s, [0, 0, s.w, s.h], 5, &mut polys);
        for p in &mut polys {
            p.shift(-org);
        }
    }
    if polys.is_empty() {
        polys.push(Poly::circle(V2::ZERO, 1.0));
    }
    let mut main = (0..16).max_by_key(|&i| per[i]).unwrap_or(0);
    // What holds a window together is its frame, not the glass.
    if main == Mat::Glass as usize && per[main] * 10 < per.iter().sum::<u32>() * 6 {
        main = (0..16).filter(|&i| i != Mat::Glass as usize).max_by_key(|&i| per[i]).unwrap_or(main);
    }
    Some(Solid { polys, mass, inertia, org, main: Mat::from_u8(main as u8), count })
}

/// Label connected groups of pixels (diagonals count). Returns the labels (0 = empty) and sizes.
pub fn pieces(s: &Sprite) -> (Vec<u16>, Vec<u32>) {
    let mut lab = vec![0u16; s.mat.len()];
    let mut sizes = Vec::new();
    let mut todo: Vec<(i32, i32)> = Vec::new();
    for y in 0..s.h {
        for x in 0..s.w {
            let i = (y * s.w + x) as usize;
            if s.mat[i] == 0 || lab[i] != 0 {
                continue;
            }
            let id = sizes.len() as u16 + 1;
            let mut n = 0;
            lab[i] = id;
            todo.push((x, y));
            while let Some((x, y)) = todo.pop() {
                n += 1;
                for dy in -1..=1 {
                    for dx in -1..=1 {
                        let (a, b) = (x + dx, y + dy);
                        if s.inside(a, b) {
                            let j = (b * s.w + a) as usize;
                            if s.mat[j] != 0 && lab[j] == 0 {
                                lab[j] = id;
                                todo.push((a, b));
                            }
                        }
                    }
                }
            }
            sizes.push(n);
        }
    }
    (lab, sizes)
}

/// Copy one labelled piece into its own tightly cropped sprite. Returns it and its offset.
pub fn extract(s: &Sprite, lab: &[u16], id: u16) -> (Sprite, i32, i32) {
    let (mut x0, mut y0, mut x1, mut y1) = (s.w, s.h, 0, 0);
    for y in 0..s.h {
        for x in 0..s.w {
            if lab[(y * s.w + x) as usize] == id {
                x0 = x0.min(x);
                y0 = y0.min(y);
                x1 = x1.max(x + 1);
                y1 = y1.max(y + 1);
            }
        }
    }
    let mut o = Sprite::new((x1 - x0).max(0), (y1 - y0).max(0));
    for y in y0..y1 {
        for x in x0..x1 {
            let i = (y * s.w + x) as usize;
            if lab[i] == id {
                let j = ((y - y0) * o.w + x - x0) as usize;
                o.col[j] = s.col[i];
                o.mat[j] = s.mat[i];
            }
        }
    }
    (o, x0, y0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::catalog::*;

    #[test]
    fn every_item_becomes_a_sensible_solid() {
        let mut bad = Vec::new();
        for (i, it) in base().iter().enumerate() {
            if matches!(it.act, Act::Folk(_)) {
                continue;
            }
            let s = picture(i as u16);
            let b = solid(s).unwrap();
            if !(0.05..2500.0).contains(&b.mass) || b.polys.len() > MOST {
                bad.push(format!("{}: {} kg in {} shapes", it.key, b.mass, b.polys.len()));
            }
            // The shapes must cover the picture without claiming much empty space around it.
            let (mut miss, mut extra, mut full) = (0, 0, 0);
            for y in -2..s.h + 2 {
                for x in -2..s.w + 2 {
                    let p = v2(x as f32 + 0.5, y as f32 + 0.5) - b.org;
                    let covered = b.polys.iter().any(|q| q.has(p));
                    let solid = s.get(x, y) != 0;
                    full += solid as i32;
                    miss += (solid && !covered) as i32;
                    extra += (!solid && covered) as i32;
                }
            }
            if miss * 12 > full {
                bad.push(format!("{}: {miss} of {full} pixels uncovered", it.key));
            }
            if extra * 100 > full * 62 {
                bad.push(format!("{}: {extra} empty pixels covered, {full} full, {} shapes", it.key, b.polys.len()));
            }
            let (_, sizes) = pieces(s);
            if sizes.len() != 1 {
                bad.push(format!("{} is drawn in loose pieces {sizes:?}", it.key));
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }

    #[test]
    fn a_ring_splits_in_two_when_cut() {
        let mut p = Pix::new(20, 20, Mat::Wood);
        p.rect(0, 0, 20, 20, 0x808080).cut(0, 9, 20, 1);
        let s = p.done();
        let (lab, sizes) = pieces(&s);
        assert_eq!(sizes, vec![180, 200]);
        let (low, x, y) = extract(&s, &lab, 2);
        assert_eq!((low.w, low.h, x, y), (20, 10, 0, 10));
    }

    #[test]
    fn hull_area_matches_simple_shapes() {
        let mut p = Pix::new(12, 7, Mat::Wood);
        p.rect(0, 0, 12, 7, 0x808080);
        let s = p.done();
        let l = Lines::of(&s, [0, 0, 12, 7], false);
        assert_eq!(l.hull_area(0..12), 84.0);
        let mut p = Pix::new(10, 10, Mat::Wood);
        p.rect(0, 0, 10, 2, 0x808080).rect(0, 0, 2, 10, 0x808080);
        let s = p.done();
        // An L: the hull closes the corner with a triangle.
        let a = Lines::of(&s, [0, 0, 10, 10], false).hull_area(0..10);
        assert!((a - (100.0 - 32.0)).abs() < 0.6, "{a}");
    }
}
