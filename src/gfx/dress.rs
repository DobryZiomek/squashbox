//! What a place is dressed up with: painted walls and furniture behind everything, and things that
//! hang in front of it. Nobody can touch any of it. Unlike the backdrop it moves with the ground.
//!
//! A [`Set`] is only a list of what goes where. The pictures are painted when the ground is, all of
//! them side by side, and each one only once however often it is put up.

use super::pix::*;
use crate::jobs;
use crate::math::*;
use std::sync::Arc;

/// As a colour: a hole. Whatever was painted there before is gone, and the backdrop shows through.
pub const CUT: u32 = u32::MAX;

/// Left, top, right and bottom in world pixels. The last two are just outside.
pub type Area = (i32, i32, i32, i32);

type Paint = Arc<dyn Fn(i32, i32) -> u32 + Send + Sync>;
type Shade = Arc<dyn Fn(i32, i32) -> f32 + Send + Sync>;
type Draw = Arc<dyn Fn() -> Sprite + Send + Sync>;

#[derive(Clone)]
enum What {
    /// The colour of every pixel. 0 leaves what is there.
    Paint(Paint),
    /// Makes what is there brighter or darker.
    Shade(Shade),
    Pic { pic: usize, flip: bool, tint: u32, amount: f32 },
}

#[derive(Clone)]
struct Put {
    area: Area,
    front: bool,
    what: What,
}

/// A picture that was ordered.
#[derive(Clone, Copy, Debug)]
pub struct Pic(usize);

#[derive(Clone, Default)]
pub struct Set {
    puts: Vec<Put>,
    draws: Vec<Draw>,
    /// Colour that pictures in the back fade towards, so they don't look like things to grab.
    tone: (u32, f32),
}

impl Set {
    pub fn pic(&mut self, f: impl Fn() -> Sprite + Send + Sync + 'static) -> Pic {
        self.draws.push(Arc::new(f));
        Pic(self.draws.len() - 1)
    }

    /// How many pictures there are in it.
    pub fn count(&self) -> usize {
        self.puts.len()
    }

    /// From now on, pictures in the back are mixed with this colour.
    pub fn tone(&mut self, c: u32, amount: f32) -> &mut Set {
        self.tone = (c, amount);
        self
    }

    fn add(&mut self, p: Pic, x: i32, y: i32, flip: bool, front: bool) -> &mut Set {
        let (tint, amount) = if front { (0, 0.0) } else { self.tone };
        self.puts.push(Put { area: (x, y, x, y), front, what: What::Pic { pic: p.0, flip, tint, amount } });
        self
    }

    /// Hang a picture up in the back. The point is the middle of its bottom edge.
    pub fn put(&mut self, p: Pic, x: i32, y: i32) -> &mut Set {
        self.add(p, x, y, false, false)
    }
    pub fn flipped(&mut self, p: Pic, x: i32, y: i32) -> &mut Set {
        self.add(p, x, y, true, false)
    }
    /// Put a picture in front of everything.
    pub fn front(&mut self, p: Pic, x: i32, y: i32) -> &mut Set {
        self.add(p, x, y, false, true)
    }

    /// Paint something that is used only once.
    pub fn draw(&mut self, x: i32, y: i32, f: impl Fn() -> Sprite + Send + Sync + 'static) -> &mut Set {
        let p = self.pic(f);
        self.put(p, x, y)
    }
    pub fn draw_front(&mut self, x: i32, y: i32, f: impl Fn() -> Sprite + Send + Sync + 'static) -> &mut Set {
        let p = self.pic(f);
        self.front(p, x, y)
    }

    /// Colour an area pixel by pixel.
    pub fn paint(&mut self, area: Area, f: impl Fn(i32, i32) -> u32 + Send + Sync + 'static) -> &mut Set {
        self.puts.push(Put { area, front: false, what: What::Paint(Arc::new(f)) });
        self
    }
    pub fn paint_front(&mut self, area: Area, f: impl Fn(i32, i32) -> u32 + Send + Sync + 'static) -> &mut Set {
        self.puts.push(Put { area, front: true, what: What::Paint(Arc::new(f)) });
        self
    }
    pub fn fill(&mut self, area: Area, c: u32) -> &mut Set {
        self.paint(area, move |_, _| c)
    }
    /// Take out a window.
    pub fn cut(&mut self, area: Area) -> &mut Set {
        self.paint(area, |_, _| CUT)
    }
    pub fn shade(&mut self, area: Area, f: impl Fn(i32, i32) -> f32 + Send + Sync + 'static) -> &mut Set {
        self.puts.push(Put { area, front: false, what: What::Shade(Arc::new(f)) });
        self
    }

    /// Paint all the pictures. With `only`, those that are far away from that part of the map are
    /// left out.
    pub fn done(mut self, only: Option<Aabb>) -> Dressed {
        if let Some(a) = only.map(|a| a.grow(900.0)) {
            self.puts.retain(|p| a.hits(&Aabb::new(p.area.0 as f32, p.area.1 as f32, p.area.2 as f32, p.area.3 as f32)));
        }
        let mut used = vec![false; self.draws.len()];
        for p in &self.puts {
            if let What::Pic { pic, .. } = p.what {
                used[pic] = true;
            }
        }
        let draws = &self.draws;
        let pics: Vec<Sprite> = jobs::map_ranges(draws.len(), 1, |r| r.map(|i| if used[i] { draws[i]() } else { Sprite::default() }).collect::<Vec<_>>()).into_iter().flatten().collect();
        for p in &mut self.puts {
            if let What::Pic { pic, .. } = p.what {
                let (x, y, ..) = p.area;
                let s = &pics[pic];
                let x0 = x - s.w / 2;
                p.area = (x0, y - s.h, x0 + s.w, y);
            }
        }
        Dressed { puts: self.puts, pics }
    }
}

/// Everything painted and ready to be laid over the ground, one square at a time.
pub struct Dressed {
    puts: Vec<Put>,
    pics: Vec<Sprite>,
}

impl Dressed {
    /// The part of a layer that lies in a square with sides of `n` pixels, if there is anything.
    pub fn layer(&self, x0: i32, y0: i32, n: i32, front: bool) -> Option<Box<[u32]>> {
        let mut out: Option<Box<[u32]>> = None;
        for p in &self.puts {
            let (ax, ay, bx, by) = p.area;
            let (l, t, r, b) = (ax.max(x0), ay.max(y0), bx.min(x0 + n), by.min(y0 + n));
            if p.front != front || l >= r || t >= b {
                continue;
            }
            if out.is_none() && matches!(p.what, What::Shade(_)) {
                continue;
            }
            let px = out.get_or_insert_with(|| vec![0; (n * n) as usize].into_boxed_slice());
            for y in t..b {
                let row = &mut px[((y - y0) * n) as usize..((y - y0 + 1) * n) as usize];
                for x in l..r {
                    let at = &mut row[(x - x0) as usize];
                    match &p.what {
                        What::Paint(f) => match f(x, y) {
                            0 => {}
                            CUT => *at = 0,
                            c => *at = c,
                        },
                        What::Shade(f) => {
                            if *at != 0 {
                                *at = dim(*at, f(x, y)).max(1);
                            }
                        }
                        What::Pic { pic, flip, tint, amount } => {
                            let s = &self.pics[*pic];
                            let c = s.get(if *flip { bx - 1 - x } else { x - ax }, y - ay);
                            if c == CUT {
                                *at = 0;
                            } else if c != 0 {
                                // What shines keeps shining.
                                let k = amount * (1.0 - (c >> 24) as f32 / 255.0);
                                *at = if k > 0.0 { mix(c, *tint, k) } else { c };
                            }
                        }
                    }
                }
            }
        }
        out.filter(|px| px.iter().any(|&c| c != 0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layers_are_painted_in_order_and_holes_stay_holes() {
        let mut s = Set::default();
        s.fill((0, 0, 40, 40), 0x112233).cut((10, 10, 20, 20));
        let p = s.pic(|| {
            let mut p = Pix::new(4, 4, Mat::Wood);
            p.rect(0, 0, 4, 4, 0x445566).dot(0, 0, 0x778899);
            p.done()
        });
        s.put(p, 32, 36).flipped(p, 22, 36).front(p, 5, 9).shade((0, 30, 40, 31), |_, _| 0.5);
        let d = s.done(None);
        let back = d.layer(0, 0, 64, false).unwrap();
        let at = |x: usize, y: usize| back[y * 64 + x];
        assert_eq!((at(5, 5), at(15, 15), at(50, 50)), (0x112233, 0, 0));
        // The point given is the middle of the foot.
        assert_eq!((at(30, 32), at(33, 35), at(30, 36)), (0x778899, 0x445566, 0x112233));
        assert_eq!((at(20, 32), at(23, 32)), (0x445566, 0x778899));
        assert_eq!(at(3, 30), 0x081119);
        let front = d.layer(0, 0, 64, true).unwrap();
        assert_eq!((front[5 * 64 + 3], front[0]), (0x778899, 0));
        assert!(d.layer(128, 0, 64, true).is_none() && d.layer(64, 64, 64, false).is_none());
    }
}
