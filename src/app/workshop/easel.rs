//! The tab for painting: things pixel by pixel, folk part by part, and places tile by tile.
//!
//! Whatever is on the easel comes from the text and goes back there when a stroke is done. Only the
//! sheets of folk are kept in picture files, because nobody could read that many letters.

use super::chooser::{one, Pic};
use super::*;
use crate::app::Input;
use crate::game::catalog::{self, Act};
use crate::gfx::pix::{dim, Mat, Sprite};
use crate::gfx::terrain::{patch, Skin};
use crate::mods::item::{paints, spot, usual_letter, with_spot, LARGEST, SPOTS};
use crate::mods::place::{Swatch, USUAL};
use std::collections::HashMap;
use std::sync::OnceLock;

/// A square of some ground, with open air above it or without, and the colour it has from afar.
pub fn ground(k: Skin, top: bool) -> &'static (Sprite, u32) {
    static ALL: OnceLock<Vec<OnceLock<(Sprite, u32)>>> = OnceLock::new();
    let all = ALL.get_or_init(|| (0..Skin::ALL.len() * 2).map(|_| OnceLock::new()).collect());
    let i = Skin::ALL.iter().position(|x| *x == k).unwrap_or(0);
    all[i * 2 + top as usize].get_or_init(|| {
        let s = patch(k, 32, top);
        let sum = |by: u32| s.col.iter().map(|c| c >> by & 255).sum::<u32>() / s.col.len() as u32;
        let c = sum(16) << 16 | sum(8) << 8 | sum(0);
        (s, c)
    })
}

/// Draw a picture as large as this, without smoothing anything.
fn blow(c: &mut Canvas, s: &Sprite, r: Rect, view: Rect, fade: u32) {
    if s.w == 0 || s.h == 0 {
        return;
    }
    for y in (view.y - r.y).max(0)..r.h.min(view.y + view.h - r.y) {
        for x in (view.x - r.x).max(0)..r.w.min(view.x + view.w - r.x) {
            let p = s.get(x * s.w / r.w, y * s.h / r.h);
            if p != 0 {
                c.dot(r.x + x, r.y + y, fade << 24 | p & 0xff_ffff);
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Tool {
    #[default]
    Pencil,
    Eraser,
    Fill,
    Dropper,
    Line,
    Box,
    Move,
    Spots,
}

type Info = (Tool, Icon, &'static str, &'static str, &'static str, Key);
const TOOLS: [Info; 8] = [
    (Tool::Pencil, Icon::Pencil, "Pencil", "The right button wipes away.", "P", Key::P),
    (Tool::Eraser, Icon::Eraser, "Eraser", "", "E", Key::E),
    (Tool::Fill, Icon::Bucket, "Fill", "Everything of one kind that hangs together.", "F", Key::F),
    (Tool::Dropper, Icon::Dropper, "Take from the picture", "And go on painting with it.", "D", Key::D),
    (Tool::Line, Icon::Stroke, "Line", "", "L", Key::L),
    (Tool::Box, Icon::Frame, "Box", "With Shift only its edge.", "B", Key::B),
    (Tool::Move, Icon::Hand, "Move", "All of it at once. The middle button moves the view.", "V", Key::V),
    (Tool::Spots, Icon::Pin, "Spots", "Where the hand goes, where shots come out, and what is fastened to it.", "S", Key::S),
];

/// What a letter stands for.
pub(super) enum Pot {
    Paint(Paint),
    Tile(Swatch),
    Ink(u32),
}

impl Pot {
    fn colour(&self) -> u32 {
        match self {
            Pot::Paint(p) => p.colour.unwrap_or(0xd84a9a),
            Pot::Ink(c) | Pot::Tile(Swatch::Liquid(c) | Swatch::Lamp(_, c)) => *c,
            Pot::Tile(Swatch::Ground(k)) => ground(*k, false).1,
            Pot::Tile(_) => 0x8a7a9a,
        }
    }
}

#[derive(Default)]
enum Board {
    #[default]
    Empty,
    /// Letters from the text.
    Letters,
    /// All parts of somebody, with a letter of our own for every colour.
    Inks,
    /// A finished picture. One can look at it, and put spots on it.
    Shown(Arc<Sprite>),
}

enum Busy {
    Pan { from: (i32, i32), at: (f32, f32) },
    Stroke { right: bool, ink: char, last: (i32, i32) },
    Shape { from: (i32, i32) },
    Move { from: (i32, i32) },
    Spot { line: usize, to: (f32, f32) },
}

#[derive(Default)]
pub struct Easel {
    /// What is on it, and how often text and looks had changed when it was read.
    of: Option<(String, u32, u32)>,
    board: Board,
    pub(super) w: i32,
    h: i32,
    pub(super) cells: Vec<char>,
    pub(super) pots: Vec<(char, Pot)>,
    /// All colours a sheet ever had, so that the same letter always means the same one.
    inks: Vec<u32>,
    pub(super) pot: char,
    pub(super) tool: Tool,
    mirror: bool,
    pub(super) zoom: usize,
    /// The spot of the picture in the middle of the view.
    at: (f32, f32),
    /// Step back until one sees all of it.
    fit: bool,
    /// Where it was on the screen last.
    pub(super) view: Rect,
    busy: Option<Busy>,
    /// The way it was when the stroke began.
    before: Vec<char>,
    scroll: i32,
}

const BOARD: u64 = uid("easel");
const EMPTY: char = '.';
/// Pixels of the screen for one of the picture.
pub(super) const LEVELS: [i32; 13] = [1, 2, 3, 4, 5, 6, 8, 10, 12, 16, 20, 24, 32];
/// Letters for colours of a sheet start here, where no alphabet has any.
const INKS: u32 = 0xf_0000;

const RAMPS: [[u32; 5]; 24] = [
    pal::CRIMSON, pal::MELON, pal::BRICK, pal::ORANGE, pal::FLESH, pal::BRASS, pal::STRAW, pal::OLIVE, pal::GREEN, pal::PINE, pal::TEAL, pal::GLASS, pal::ICE, pal::BLUE, pal::PLUM, pal::RUBBER, pal::IRON, pal::STEEL, pal::STONE, pal::CLOTH, pal::PAPER, pal::TAN, pal::WOOD, pal::BROWN,
];

/// Can the text say something about this letter?
fn nameable(c: char) -> bool {
    !matches!(c, '#' | '=' | '"' | '|' | EMPTY) && !c.is_whitespace()
}

fn ink_letter(k: usize) -> char {
    char::from_u32(INKS + k.min(0xfff0) as u32).unwrap_or('k')
}

impl Easel {
    fn has(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && x < self.w && y < self.h
    }

    fn cell(&self, x: i32, y: i32) -> char {
        if self.has(x, y) { self.cells[(y * self.w + x) as usize] } else { EMPTY }
    }

    fn put(&mut self, x: i32, y: i32, c: char) {
        for x in std::iter::once(x).chain(self.mirror.then_some(self.w - 1 - x)) {
            if self.has(x, y) {
                self.cells[(y * self.w + x) as usize] = c;
            }
        }
    }

    fn stroke(&mut self, a: (i32, i32), b: (i32, i32), c: char) {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let n = dx.abs().max(dy.abs()).max(1);
        for i in 0..=n {
            let t = i as f32 / n as f32;
            self.put(a.0 + (dx as f32 * t).round() as i32, a.1 + (dy as f32 * t).round() as i32, c);
        }
    }

    fn block(&mut self, a: (i32, i32), b: (i32, i32), edge: bool, c: char) {
        let (x0, x1, y0, y1) = (a.0.min(b.0), a.0.max(b.0), a.1.min(b.1), a.1.max(b.1));
        for y in y0.max(0)..=y1.min(self.h - 1) {
            for x in x0.max(0)..=x1.min(self.w - 1) {
                if !edge || x == x0 || x == x1 || y == y0 || y == y1 {
                    self.put(x, y, c);
                }
            }
        }
    }

    fn flood(&mut self, x: i32, y: i32, c: char) {
        let old = self.cell(x, y);
        if !self.has(x, y) || old == c {
            return;
        }
        let mut todo = vec![(x, y)];
        while let Some((x, y)) = todo.pop() {
            if self.has(x, y) && self.cell(x, y) == old {
                self.cells[(y * self.w + x) as usize] = c;
                todo.extend([(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]);
            }
        }
    }

    fn shift(&mut self, dx: i32, dy: i32) {
        for y in 0..self.h {
            for x in 0..self.w {
                let (a, b) = (x - dx, y - dy);
                self.cells[(y * self.w + x) as usize] = if self.has(a, b) { self.before[(b * self.w + a) as usize] } else { EMPTY };
            }
        }
    }

    fn rows(&self) -> Vec<String> {
        self.cells.chunks(self.w.max(1) as usize).map(|r| r.iter().collect()).collect()
    }

    /// Where on the screen the left top corner of the picture is.
    pub(super) fn origin(&self, view: Rect) -> (i32, i32) {
        let z = LEVELS[self.zoom] as f32;
        (view.x + view.w / 2 - (self.at.0 * z).round() as i32, view.y + view.h / 2 - (self.at.1 * z).round() as i32)
    }

    fn see_all(&mut self, view: Rect) {
        self.zoom = LEVELS.iter().rposition(|z| z * self.w <= view.w - 12 && z * self.h <= view.h - 12).unwrap_or(0);
        self.at = (self.w as f32 * 0.5, self.h as f32 * 0.5);
        self.fit = false;
    }

    fn look(&self, c: char) -> Option<&Pot> {
        self.pots.iter().find(|p| p.0 == c).map(|p| &p.1)
    }

    /// The letter for a colour of a sheet.
    fn ink(&mut self, c: u32) -> char {
        let k = self.inks.iter().position(|x| *x == c).unwrap_or_else(|| {
            self.inks.push(c);
            self.inks.len() - 1
        });
        ink_letter(k)
    }

    /// Put the sheet of somebody on it.
    fn sheet(&mut self, w: i32, h: i32, px: impl Iterator<Item = Option<u32>>) {
        let mut known: HashMap<u32, char> = HashMap::new();
        let mut cells = Vec::with_capacity((w * h).max(0) as usize);
        for p in px {
            cells.push(match p {
                None => EMPTY,
                Some(c) => match known.get(&c) {
                    Some(&k) => k,
                    None => {
                        let k = self.ink(c);
                        known.insert(c, k);
                        k
                    }
                },
            });
        }
        (self.w, self.h, self.cells, self.board) = (w, h, cells, Board::Inks);
    }

    /// The letter most of it is painted with.
    fn most(&self) -> Option<char> {
        let mut n: HashMap<char, usize> = HashMap::new();
        self.cells.iter().filter(|c| **c != EMPTY).for_each(|c| *n.entry(*c).or_default() += 1);
        n.into_iter().max_by_key(|&(c, n)| (n, c)).map(|x| x.0)
    }
}

/// Something that happened on the board and has to be written down.
enum Then {
    /// It was painted on, and all of it moved so far.
    Drawn(i32, i32),
    Spot(usize, (f32, f32)),
}

impl Workshop {
    fn section(&self) -> Option<(usize, &Section)> {
        self.at.and_then(|i| Some((i, self.page.sections.get(i)?)))
    }

    /// Put the chosen thing on the easel, or look at it again if it has changed.
    fn set_up(&mut self, m: &Mod) {
        let Some((i, s)) = self.at.and_then(|i| Some((i, self.page.sections.get(i)?))) else {
            self.easel = Easel::default();
            return;
        };
        let whose = format!("{} {}", s.kind.word(), s.key);
        let e = &mut self.easel;
        let same = e.of.as_ref().is_some_and(|o| o.0 == whose);
        if same && (e.busy.is_some() || e.of.as_ref().is_some_and(|o| (o.1, o.2) == (self.round, self.looks))) {
            return;
        }
        if !same {
            *e = Easel { tool: e.tool, mirror: e.mirror, fit: true, ..Easel::default() };
            if s.kind != Kind::Item && e.tool == Tool::Spots {
                e.tool = Tool::Pencil;
            }
        }
        e.of = Some((whose, self.round, self.looks));
        let raw = self.look.raws.get(i).cloned().flatten();
        e.board = Board::Empty;
        e.pots.clear();
        if s.kind == Kind::Folk {
            let file = s.get("picture").and_then(|p| m.file(&p.replace('\\', "/"))).and_then(|d| png::decode(d).ok());
            if let Some(p) = file {
                e.sheet(p.w as i32, p.h as i32, p.px.iter().map(|c| (c >> 24 >= 128).then_some(c & 0xff_ffff)));
            } else if let Some(p) = raw {
                e.sheet(p.w, p.h, p.col.iter().map(|c| (*c != 0).then_some(c & 0xff_ffff)));
            }
        } else if !s.rows.is_empty() {
            let rows: Vec<Vec<char>> = s.rows.iter().map(|r| r.1.chars().map(|c| if c == ' ' { EMPTY } else { c }).collect()).collect();
            let w = rows.iter().map(Vec::len).max().unwrap_or(0).max(1);
            e.cells = rows.iter().flat_map(|r| (0..w).map(|x| r.get(x).copied().unwrap_or(EMPTY))).collect();
            (e.w, e.h, e.board) = (w as i32, rows.len() as i32, Board::Letters);
        } else if let (Kind::Item, Some(p)) = (s.kind, raw) {
            (e.w, e.h) = (p.w, p.h);
            e.cells = vec![EMPTY; (p.w * p.h) as usize];
            e.board = Board::Shown(p);
        }

        // What there is to paint with.
        match s.kind {
            Kind::Item => {
                let (known, _) = paints(s, &mut Notes::default());
                let told: Vec<char> = s.sets.iter().filter(|x| x.key.starts_with("colour ")).filter_map(|x| x.which().chars().next().filter(|_| x.which().chars().count() == 1)).collect();
                let usual = "rRoOyYgGcCbBvVpPnNtTkKaAwWsSiI".chars();
                let mut all: Vec<char> = Vec::new();
                for c in told.into_iter().chain(usual).chain(e.cells.iter().copied().filter(|c| *c != EMPTY)) {
                    if !all.contains(&c) {
                        all.push(c);
                    }
                }
                e.pots = all
                    .into_iter()
                    .map(|c| {
                        let usual = usual_letter(c);
                        let p = known.get(&c).map(|p| Paint { colour: p.colour.or(usual.and_then(|u| u.colour)), ..*p });
                        (c, Pot::Paint(p.or(usual).unwrap_or_default()))
                    })
                    .collect();
            }
            Kind::Place => e.pots = self.look.tiles.get(i).map_or(vec![], |t| t.iter().map(|(c, w)| (*c, Pot::Tile(w.clone()))).collect()),
            _ => {
                let mut n: HashMap<char, usize> = HashMap::new();
                e.cells.iter().filter(|c| **c != EMPTY).for_each(|c| *n.entry(*c).or_default() += 1);
                n.entry(e.pot).or_default();
                let all = e.inks.iter().enumerate().map(|(k, c)| (ink_letter(k), *c)).filter(|x| n.contains_key(&x.0));
                e.pots = all.map(|(c, x)| (c, Pot::Ink(x))).collect();
                // Next to each other if they look like it.
                e.pots.sort_by_key(|p| {
                    let c = p.1.colour();
                    let (r, g, b) = ((c >> 16 & 255) as i32, (c >> 8 & 255) as i32, (c & 255) as i32);
                    let (hi, lo) = (r.max(g).max(b), r.min(g).min(b));
                    let hue = if hi - lo < 16 { 7 } else if hi == r { (g > b) as i32 + 1 } else if hi == g { 3 + (b > r) as i32 } else { 5 };
                    (hue, hi)
                });
            }
        }
        if e.look(e.pot).is_none() {
            let first = e.pots.first().map_or('k', |p| p.0);
            e.pot = e.most().filter(|c| e.look(*c).is_some()).unwrap_or(first);
        }
    }

    /// Write what is on the easel into the mod.
    fn store_board(&mut self, m: &mut Mod, what: u64, dx: i32, dy: i32) {
        let Some((i, s)) = self.section() else { return };
        let e = &self.easel;
        if let Board::Inks = e.board {
            let mut p = Sprite::new(e.w, e.h);
            for (k, c) in e.cells.iter().enumerate().filter(|c| *c.1 != EMPTY) {
                let ink = e.inks.get((*c as u32).wrapping_sub(INKS) as usize).copied().unwrap_or(0xd84a9a);
                p.put(k as i32 % e.w, k as i32 / e.w, ink, Mat::Rind);
            }
            // A file of its own, or a copy would change together with this one.
            let mine = |n: &str| !self.page.sections.iter().enumerate().any(|(k, s)| k != i && s.get("picture").is_some_and(|p| p.eq_ignore_ascii_case(n)));
            let now = s.get("picture").filter(|p| p.to_lowercase().ends_with(".png") && mine(p)).map(|p| p.replace('\\', "/"));
            let names = std::iter::once(format!("{}.png", s.key)).chain((2..).map(|k| format!("{}_{k}.png", s.key)));
            let file = now.or_else(|| names.into_iter().find(|n| mine(n) && m.file(n).is_none())).unwrap_or_default();
            self.change(m, what, |m| {
                m.put(&file, png::cutout(&p));
                m.doc.set(Some(i), "picture", Some(&file));
            });
            return;
        }
        let rows = e.rows();
        let spots: Vec<(usize, String)> = if (dx, dy) == (0, 0) || s.kind != Kind::Item {
            vec![]
        } else {
            let all = s.sets.iter().filter(|x| SPOTS.contains(&x.key.as_str()));
            all.filter_map(|x| spot(&x.value).map(|p| (x.line, with_spot(&x.value, (p.0 + dx as f32, p.1 + dy as f32))))).collect()
        };
        self.change(m, what, |m| {
            for (line, v) in &spots {
                m.doc.put(*line, Some(v));
            }
            m.doc.draw(i, &rows);
        });
    }

    pub(super) fn painting(&mut self, ui: &mut Ui, s: &mut Shared, n: usize, r: Rect) {
        self.set_up(&s.mods[n]);
        let kind = self.kind();
        self.tools(ui, s.inp, kind, rect(r.x, r.y, 18, r.h));
        self.board(ui, s, n, rect(r.x + 20, r.y, r.w - 20 - 105, r.h));
        let side = rect(r.x + r.w - 103, r.y, 103, r.h);
        ui.c.soft(side, alpha(0x1c1428, 150));
        let side = rect(side.x + 3, side.y + 3, side.w - 4, side.h - 5);
        match kind {
            Some(Kind::Item) if self.easel.tool == Tool::Spots => self.spots(ui, s, n, side),
            _ => self.pots(ui, s, n, side),
        }
    }

    fn tools(&mut self, ui: &mut Ui, inp: &Input, kind: Option<Kind>, r: Rect) {
        let e = &mut self.easel;
        // A key only means a tool while nobody is typing.
        let keys = ui.focus == 0 && !ui.mute && !inp.down(Key::Ctrl);
        let mut y = r.y;
        for (k, (tool, icon, name, words, key, at)) in TOOLS.into_iter().enumerate() {
            if tool == Tool::Spots && kind != Some(Kind::Item) {
                continue;
            }
            if ui.tool(nid("easel tool", k), rect(r.x, y, 18, 17), icon, e.tool == tool, (name, words, key)) || (keys && inp.hit(at)) {
                e.tool = tool;
                e.busy = None;
            }
            y += 19;
        }
        if kind != Some(Kind::Folk) {
            if ui.tool(uid("easel mirror"), rect(r.x, y, 18, 17), Icon::Mirror, e.mirror, ("Mirror", "Paints both halves at once.", "X")) || (keys && inp.hit(Key::X)) {
                e.mirror = !e.mirror;
            }
            y += 19;
        } else {
            e.mirror = false;
        }
        if ui.tool(uid("easel fit"), rect(r.x, y, 18, 17), Icon::Lens, false, ("See all of it", "The wheel brings it closer.", "0")) || (keys && inp.hit(Key::N0)) {
            e.fit = true;
        }
    }

    fn board(&mut self, ui: &mut Ui, s: &mut Shared, n: usize, area: Rect) {
        ui.c.soft(area, INK);
        let view = area.inset(1);
        ui.c.rect(view, solid(0x191224));
        let Some((i, sec)) = self.at.and_then(|i| Some((i, self.page.sections.get(i)?))) else { return };
        let (kind, tile) = (sec.kind, sec.get("tile size").and_then(number).unwrap_or(32.0).clamp(8.0, 128.0));
        let e = &mut self.easel;
        if let Board::Empty = e.board {
            return self.blank_board(ui, s, n, view, kind);
        }
        e.view = view;
        if e.fit {
            e.see_all(view);
        }

        // ---- moving the view
        let over = ui.area(view);
        if over && ui.wheel != 0 {
            let (o, z) = (e.origin(view), LEVELS[e.zoom] as f32);
            let p = ((ui.m.0 - o.0) as f32 / z, (ui.m.1 - o.1) as f32 / z);
            e.zoom = (e.zoom as i32 + ui.wheel.signum()).clamp(0, LEVELS.len() as i32 - 1) as usize;
            let z = LEVELS[e.zoom] as f32;
            e.at = (p.0 - (ui.m.0 - view.x - view.w / 2) as f32 / z, p.1 - (ui.m.1 - view.y - view.h / 2) as f32 / z);
            ui.wheel = 0;
        }
        e.at = (e.at.0.clamp(0.0, e.w as f32), e.at.1.clamp(0.0, e.h as f32));
        let z = LEVELS[e.zoom];
        let o = e.origin(view);
        let cell = ((ui.m.0 - o.0).div_euclid(z), (ui.m.1 - o.1).div_euclid(z));
        let near = |p: (f32, f32)| (o.0 + (p.0 * z as f32).round() as i32, o.1 + (p.1 * z as f32).round() as i32);

        // ---- what the player does
        let mut then = None;
        let press = ui.press(BOARD, view);
        let right = over && s.inp.rhit && e.busy.is_none();
        let canvas = !matches!(e.board, Board::Shown(_));
        if (over && s.inp.mhit) || (press && s.inp.down(Key::Space)) {
            e.busy = Some(Busy::Pan { from: ui.m, at: e.at });
        } else if press && e.tool == Tool::Spots {
            let far = |p: (f32, f32)| {
                let q = near(p);
                (q.0 - ui.m.0).abs().max((q.1 - ui.m.1).abs())
            };
            let all = sec.sets.iter().filter(|x| SPOTS.contains(&x.key.as_str())).filter_map(|x| Some((x.line, spot(&x.value)?)));
            let hit = all.min_by_key(|x| far(x.1)).filter(|x| far(x.1) <= 9);
            e.busy = match hit {
                Some((line, to)) => Some(Busy::Spot { line, to }),
                None => Some(Busy::Pan { from: ui.m, at: e.at }),
            };
        } else if (press || right) && !canvas {
            e.busy = Some(Busy::Pan { from: ui.m, at: e.at });
        } else if press || right {
            e.before = e.cells.clone();
            let tool = if right { Tool::Eraser } else { e.tool };
            match tool {
                Tool::Pencil | Tool::Eraser => e.busy = Some(Busy::Stroke { right, ink: if tool == Tool::Eraser { EMPTY } else { e.pot }, last: cell }),
                Tool::Line | Tool::Box => e.busy = Some(Busy::Shape { from: cell }),
                Tool::Move => e.busy = Some(Busy::Move { from: cell }),
                Tool::Fill => {
                    let ink = e.pot;
                    e.flood(cell.0, cell.1, ink);
                    if e.mirror {
                        e.flood(e.w - 1 - cell.0, cell.1, ink);
                    }
                    then = Some(Then::Drawn(0, 0));
                }
                _ => {
                    let c = e.cell(cell.0, cell.1);
                    if c != EMPTY {
                        (e.pot, e.tool) = (c, Tool::Pencil);
                        ui.sounds.push(Sfx::Tap);
                    }
                }
            }
        }
        if let Some(mut b) = e.busy.take() {
            let held = match &b {
                Busy::Pan { .. } => s.inp.mid || ui.down,
                Busy::Stroke { right: true, .. } => s.inp.right,
                _ => ui.down,
            };
            match &mut b {
                Busy::Pan { from, at } => e.at = (at.0 - (ui.m.0 - from.0) as f32 / z as f32, at.1 - (ui.m.1 - from.1) as f32 / z as f32),
                Busy::Stroke { ink, last, .. } => {
                    e.stroke(*last, cell, *ink);
                    *last = cell;
                }
                Busy::Shape { from } => {
                    e.cells.clone_from(&e.before);
                    let ink = e.pot;
                    if e.tool == Tool::Line {
                        e.stroke(*from, cell, ink);
                    } else {
                        e.block(*from, cell, s.inp.down(Key::Shift), ink);
                    }
                }
                Busy::Move { from } => e.shift(cell.0 - from.0, cell.1 - from.1),
                Busy::Spot { to, .. } => *to = (((ui.m.0 - o.0) as f32 / z as f32).round().clamp(-200.0, 600.0), ((ui.m.1 - o.1) as f32 / z as f32).round().clamp(-200.0, 600.0)),
            }
            if held {
                e.busy = Some(b);
            } else {
                then = match b {
                    Busy::Pan { .. } => None,
                    Busy::Move { from } => Some(Then::Drawn(cell.0 - from.0, cell.1 - from.1)),
                    Busy::Spot { line, to } => Some(Then::Spot(line, to)),
                    _ => Some(Then::Drawn(0, 0)),
                };
            }
        }

        // ---- the picture
        let old = ui.c.narrow(view);
        let all = rect(o.0, o.1, e.w * z, e.h * z);
        ui.c.frame(rect(all.x - 1, all.y - 1, all.w + 2, all.h + 2), solid(0x5d4579));
        checks(&mut ui.c, all, view, kind == Kind::Place, z);
        let (x0, x1) = (((view.x - o.0).div_euclid(z)).clamp(0, e.w), ((view.x + view.w - o.0).div_euclid(z) + 1).clamp(0, e.w));
        let (y0, y1) = (((view.y - o.1).div_euclid(z)).clamp(0, e.h), ((view.y + view.h - o.1).div_euclid(z) + 1).clamp(0, e.h));
        if let Board::Shown(p) = &e.board {
            blow(&mut ui.c, p, all, view, 255);
        } else {
            let looks: HashMap<char, &Pot> = e.pots.iter().map(|p| (p.0, &p.1)).collect();
            let solid_at = |x: i32, y: i32| matches!(looks.get(&e.cell(x, y)), Some(Pot::Tile(Swatch::Ground(_))));
            for y in y0..y1 {
                let mut x = x0;
                while x < x1 {
                    let c = e.cell(x, y);
                    if c == EMPTY {
                        x += 1;
                        continue;
                    }
                    let q = rect(o.0 + x * z, o.1 + y * z, z, z);
                    match looks.get(&c) {
                        Some(Pot::Tile(w)) => stamp(&mut ui.c, w, q, view, !solid_at(x, y - 1), e.cell(x, y - 1) == c),
                        Some(p) => {
                            // As much of a row as there is of the same paint.
                            let from = x;
                            while x + 1 < x1 && e.cell(x + 1, y) == c {
                                x += 1;
                            }
                            ui.c.rect(rect(q.x, q.y, (x + 1 - from) * z, z), solid(p.colour()));
                        }
                        None => {
                            ui.c.rect(q, solid(0xd84a9a));
                            if z >= 10 {
                                ui.c.centered(q.x + z / 2, q.y + (z - 9) / 2, c.encode_utf8(&mut [0; 4]), TEXT);
                            }
                        }
                    }
                    x += 1;
                }
            }
            // Things and decorations stand on their tiles and reach far beyond them.
            for y in (y0 - 6).max(0)..(y1 + 14).min(e.h) {
                for x in (x0 - 6).max(0)..(x1 + 6).min(e.w) {
                    let c = e.cell(x, y);
                    match looks.get(&c) {
                        Some(Pot::Tile(Swatch::Picture(p))) => {
                            let k = z as f32 / tile;
                            let (w, h) = (((p.w as f32 * k) as i32).max(2), ((p.h as f32 * k) as i32).max(2));
                            blow(&mut ui.c, p, rect(o.0 + x * z + z / 2 - w / 2, o.1 + (y + 1) * z - h, w, h), view, 255);
                        }
                        Some(Pot::Tile(Swatch::Start)) => ui.icon(Icon::WalkR, o.0 + x * z + z / 2 - 4, o.1 + (y + 1) * z - 10, solid(pal::GLOW)),
                        _ => {}
                    }
                }
            }
        }
        if e.mirror && canvas {
            for y in (view.y..view.y + view.h).step_by(4) {
                ui.c.rect(rect(o.0 + e.w * z / 2, y, 1, 2), alpha(pal::GLOW, 160));
            }
        }
        if over && canvas && e.has(cell.0, cell.1) && !matches!(e.busy, Some(Busy::Pan { .. })) {
            ui.c.frame(rect(o.0 + cell.0 * z - 1, o.1 + cell.1 * z - 1, z + 2, z + 2), alpha(0xffffff, 170));
        }

        // ---- spots
        if kind == Kind::Item && e.tool == Tool::Spots {
            let size = sec.get("size").and_then(|v| number(v).map(|x| if x >= 10.0 || v.contains('%') { x / 100.0 } else { x })).filter(|x| *x > 0.0).unwrap_or(1.0);
            for set in sec.sets.iter().filter(|x| SPOTS.contains(&x.key.as_str())) {
                let Some(mut p) = spot(&set.value) else { continue };
                let mine = matches!(&e.busy, Some(Busy::Spot { line, .. }) if *line == set.line);
                if let Some(Busy::Spot { to, .. }) = e.busy.as_ref().filter(|_| mine) {
                    p = *to;
                }
                let q = near(p);
                if let Some(pic) = fastened(&self.page, &self.look, set) {
                    let (w, h) = ((pic.w as f32 * z as f32 / size) as i32, (pic.h as f32 * z as f32 / size) as i32);
                    blow(&mut ui.c, pic, rect(q.0 - w / 2, q.1 - h / 2, w, h), view, 120);
                }
                if set.key == "window" {
                    let all: Vec<f32> = set.value.split_whitespace().filter_map(number).collect();
                    if let [_, _, w, h] = all[..] {
                        ui.c.frame(rect(q.0, q.1, (w * z as f32) as i32, (h * z as f32) as i32), solid(0x6fe0e8));
                    }
                }
                let on = mine || (over && (q.0 - ui.m.0).abs().max((q.1 - ui.m.1).abs()) <= 6);
                let c = solid(if on { 0xffffff } else { pal::GLOW });
                for (r, c) in [(1, INK), (0, c)] {
                    ui.c.rect(rect(q.0 - 4 - r, q.1 - r, 9 + 2 * r, 1 + 2 * r), c);
                    ui.c.rect(rect(q.0 - r, q.1 - 4 - r, 1 + 2 * r, 9 + 2 * r), c);
                }
                ui.c.label(q.0 + 7, q.1 - 9, &title_of(&set.key), c);
            }
        }
        if over {
            let p = if e.tool == Tool::Spots { (((ui.m.0 - o.0) as f32 / z as f32).round() as i32, ((ui.m.1 - o.1) as f32 / z as f32).round() as i32) } else { cell };
            ui.c.label(view.x + 4, view.y + view.h - 12, &format!("{}, {}", p.0, p.1), TEXT);
        }
        ui.c.set_clip(old);

        let m = &mut s.mods[n];
        match then {
            Some(Then::Drawn(dx, dy)) if self.easel.cells != self.easel.before => self.store_board(m, 0, dx, dy),
            Some(Then::Spot(line, to)) => {
                let new = self.page.sections[i].sets.iter().find(|x| x.line == line).map(|x| with_spot(&x.value, to));
                if let Some(v) = new {
                    self.change(m, 0, |m| m.doc.put(line, Some(&v)));
                }
            }
            _ => {}
        }
        // A finished picture has to be taken apart first.
        if !canvas && self.easel.tool != Tool::Spots {
            let q = rect(view.x + view.w / 2 - 50, view.y + view.h - 24, 100, 18);
            if ui.button(uid("easel trace"), q, "Paint over it", Look::Pumpkin) {
                self.trace(m);
                ui.sounds.push(Sfx::Splat);
            }
            if ui.area(q) {
                ui.say("Paint over it", "This picture comes from a file or from another thing. Makes a drawing of your own from it.", "", q);
            }
        }
    }

    /// Nothing to see yet. Offer to begin.
    fn blank_board(&mut self, ui: &mut Ui, s: &mut Shared, n: usize, view: Rect, kind: Kind) {
        let (words, name) = match kind {
            Kind::Item => ("There is no picture yet. Paint one, or drop a PNG file on this window.", "Paint one"),
            Kind::Place => ("There is no map yet, only what the Details say. You can draw one, tile by tile.", "Draw a map"),
            _ => ("There is nothing to see yet. Have a look at the problems first.", ""),
        };
        let w = (view.w - 30).min(200);
        let y = view.y + view.h / 2 - 30;
        let h = ui.prose(view.x + (view.w - w) / 2, y, w, words, DIM);
        if name.is_empty() || !ui.button(uid("easel begin"), rect(view.x + view.w / 2 - 45, y + h + 8, 90, 18), name, Look::Pumpkin) {
            return;
        }
        let Some(i) = self.at else { return };
        let rows: Vec<String> = if kind == Kind::Item {
            vec![".".repeat(24); 24]
        } else {
            (0..24).map(|y| (0..64).map(|x| if y >= 20 { '#' } else if (x, y) == (32, 19) { '@' } else { EMPTY }).collect()).collect()
        };
        self.change(&mut s.mods[n], 0, |m| {
            m.doc.set(Some(i), "picture", None);
            m.doc.draw(i, &rows);
        });
        self.stale = 1e-6;
        self.easel.of = None;
    }

    // ---- the pots -----------------------------------------------------------------------

    fn pots(&mut self, ui: &mut Ui, s: &mut Shared, n: usize, r: Rect) {
        let Some((i, sec)) = self.section() else { return };
        let kind = sec.kind;
        let c = self.easel.pot;
        // The words the text has for this pot.
        let word = if kind == Kind::Place { "tile" } else { "colour" };
        let said = sec.sets.iter().rev().find(|x| x.key.starts_with(word) && x.key != "tile size" && x.which().chars().eq([c])).map(|x| x.value.clone());
        let usual = USUAL.iter().find(|u| u.0 == c && kind == Kind::Place).map(|u| u.1.to_string());
        let e = &mut self.easel;
        if matches!(e.board, Board::Empty | Board::Shown(_)) {
            let words = match kind {
                Kind::Item => "Its picture comes from somewhere else. With \"Paint over it\" you get all its colours to work with.\n\nThe pin shows where hands, shots and other parts go. That works at once.",
                _ => "Once there is a map, the pots with all kinds of ground are here.",
            };
            ui.prose(r.x + 2, r.y + 2, r.w - 6, words, DIM);
            return;
        }
        let low = match kind {
            Kind::Item => 122,
            Kind::Place => 62,
            _ => 78,
        };
        const POT: i32 = 16;
        const COLS: i32 = 6;
        let area = rect(r.x, r.y, r.w, r.h - low);
        let rows = (e.pots.len() as i32 + 1 + COLS - 1) / COLS;
        let mut scroll = e.scroll;
        let roll = ui.roll(area, rows * POT, &mut scroll);
        let (mut pick, mut add) = (None, false);
        for k in 0..=e.pots.len() {
            let q = rect(area.x + k as i32 % COLS * POT, area.y + k as i32 / COLS * POT - scroll, POT, POT).inset(1);
            if q.y + q.h < area.y || q.y > area.y + area.h {
                continue;
            }
            let id = nid("pot", k);
            let go = ui.press(id, q);
            let on = ui.hover(id, q);
            let Some((l, p)) = e.pots.get(k) else {
                ui.c.soft(q, solid(if on { 0x614682 } else { 0x3a2a50 }));
                ui.icon(Icon::Plus, q.x + 3, q.y + 3, TEXT);
                if on {
                    ui.say("Another one", if kind == Kind::Place { "Any ground, liquid, thing, lamp or decoration." } else { "Starts out like the chosen one." }, "", q);
                }
                add |= go;
                continue;
            };
            ui.c.soft(q, if *l == c { solid(pal::GLOW) } else if on { solid(0xffffff) } else { INK });
            let b = q.inset(if *l == c { 2 } else { 1 });
            match p {
                Pot::Tile(w) => {
                    ui.c.rect(b, solid(0x2b3a55));
                    let old = ui.c.narrow(b);
                    match w {
                        Swatch::Picture(p) => ui.c.sprite_in(p, b, 255),
                        Swatch::Start => ui.icon(Icon::WalkR, b.x + 1, b.y + 1, solid(pal::GLOW)),
                        w => stamp(&mut ui.c, w, b, b, true, false),
                    }
                    ui.c.set_clip(old);
                }
                p => {
                    ui.c.rect(b, solid(p.colour()));
                    if matches!(p, Pot::Paint(p) if p.glow > 0) {
                        ui.c.rect(rect(b.x + b.w - 4, b.y + 1, 3, 3), solid(0xffffff));
                    }
                }
            }
            if on && kind != Kind::Folk {
                ui.say(&format!("Letter {l}"), "", "", q);
            }
            if go {
                pick = Some(*l);
                ui.sounds.push(Sfx::Tap);
            }
        }
        ui.unroll(uid("pots bar"), roll, &mut scroll);
        e.scroll = scroll;
        if let Some(l) = pick {
            e.pot = l;
            if matches!(e.tool, Tool::Eraser | Tool::Dropper | Tool::Move) {
                e.tool = Tool::Pencil;
            }
        }

        // ---- the chosen one
        let mut y = r.y + r.h - low + 3;
        let (paint, colour) = match e.look(c) {
            Some(Pot::Paint(p)) => (*p, p.colour.unwrap_or(0xd84a9a)),
            Some(p) => (Paint::default(), p.colour()),
            None => (Paint::default(), 0xd84a9a),
        };
        let wide = r.w - 3;
        let mut write: Option<String> = None;
        let (mut list, mut tint) = (None, None);
        let id = nid("pot line", c as usize);
        if kind == Kind::Place {
            let mut v = said.or(usual).unwrap_or_default();
            ui.c.text(r.x + 1, y + 4, &format!("{c} is"), DIM);
            let x = r.x + 6 + font::width(&format!("{c} is"));
            if ui.line(id, rect(x, y, r.x + wide - 16 - x, 15), &mut v, "brick", false) {
                write = Some(v);
            }
            if ui.mini(uid("pot list"), rect(r.x + wide - 15, y, 15, 15), Icon::Dots, ("Choose from a list", "")) {
                list = Some(Want::Tile(Some(c)));
            }
            y += 19;
        } else {
            let mut v = if kind == Kind::Folk { format!("#{:06x}", colour & 0xff_ffff) } else { said.unwrap_or_else(|| paint.write()) };
            if kind == Kind::Folk {
                ui.c.text(r.x + 2, y + 4, &v, DIM);
                ui.c.soft(rect(r.x + 54, y, wide - 54, 15), INK);
                ui.c.rect(rect(r.x + 55, y + 1, wide - 56, 13), solid(colour));
            } else if ui.line(id, rect(r.x, y, wide, 15), &mut v, "red metal glow 50", false) {
                write = Some(v);
            }
            y += 18;
            // All colours of the game, from dark to bright.
            let q = rect(r.x, y, 24 * 4 + 2, 5 * 7 + 2);
            ui.c.rect(q, INK);
            for (x, ramp) in RAMPS.iter().enumerate() {
                for (k, c) in ramp.iter().enumerate() {
                    ui.c.rect(rect(q.x + 1 + x as i32 * 4, q.y + 1 + k as i32 * 7, 4, 7), solid(*c));
                }
            }
            let id = uid("palette");
            ui.press(id, q);
            if ui.grip == id && ui.down {
                let (x, k) = ((ui.m.0 - q.x - 1) / 4, (ui.m.1 - q.y - 1) / 7);
                tint = Some(RAMPS[x.clamp(0, 23) as usize][k.clamp(0, 4) as usize]);
            }
            y += 41;
        }
        if kind == Kind::Item {
            let stuff = paint.mat.map_or("as the rest", material_name);
            let q = rect(r.x, y, wide, 16);
            if ui.button(uid("pot stuff"), q, stuff, Look::Plum) {
                list = Some(Want::Stuff);
            }
            if ui.area(q) {
                ui.say("What it is made of", "Weight, sound, how it breaks and whether it burns, all come from the pixels.", "", q);
            }
            y += 19;
            ui.c.text(r.x + 1, y, "Glow", DIM);
            let old = paint.glow as f32 / 255.0;
            let new = ui.slider(uid("pot glow"), rect(r.x + 30, y - 1, wide - 36, 10), old);
            if (new - old).abs() > 0.004 {
                let p = Paint { glow: (new * 255.0) as u32, ..paint };
                write = Some(p.write());
            }
            y += 14;
        }
        let (mut dw, mut dh, mut fresh) = (0, 0, false);
        if kind == Kind::Folk {
            let q = rect(r.x, y, wide, 16);
            fresh = ui.button(uid("folk fresh"), q, "Start again", Look::Plum);
            if ui.area(q) {
                ui.say("Start again", "Back to the template, which follows the colours and sizes in the Details.", "", q);
            }
        } else {
            let step = if s.inp.down(Key::Shift) { 8 } else { 1 };
            for (k, (name, now)) in [("Wide", e.w), ("High", e.h)].into_iter().enumerate() {
                let y = y + k as i32 * 14;
                ui.c.text(r.x + 1, y + 3, name, DIM);
                let less = ui.mini(nid("less", k), rect(r.x + 36, y, 14, 13), Icon::Left, ("Smaller", "With Shift, eight at once."));
                ui.c.centered(r.x + 63, y + 3, &now.to_string(), TEXT);
                let more = ui.mini(nid("more", k), rect(r.x + 76, y, 14, 13), Icon::Right, ("Larger", "With Shift, eight at once."));
                let d = more as i32 * step - less as i32 * step;
                if k == 0 { dw = d } else { dh = d }
            }
        }

        // ---- and what comes of it
        let m = &mut s.mods[n];
        if let Some(c24) = tint {
            if kind == Kind::Folk {
                if c24 != colour {
                    let new = self.easel.ink(c24);
                    self.easel.cells.iter_mut().filter(|x| **x == c).for_each(|x| *x = new);
                    self.easel.pot = new;
                    self.store_board(m, uid("ink"), 0, 0);
                }
            } else if Some(c24) != paint.colour {
                write = Some(Paint { colour: Some(c24), ..paint }.write());
            }
        }
        if let Some(v) = write {
            self.explain(m, word, c, &v);
        }
        if add {
            match kind {
                Kind::Place => list = Some(Want::Tile(None)),
                Kind::Folk => {
                    // A little darker, or it would be the same pot.
                    let new = self.easel.ink(dim(colour, 0.94) & 0xff_ffff);
                    self.easel.pot = new;
                    self.easel.of = None;
                    self.set_up(m);
                    self.easel.pot = new;
                }
                _ => {
                    let new = self.free_letter(None);
                    let v = Paint { colour: Some(colour), ..paint }.write();
                    self.change(m, 0, |m| m.doc.set(Some(i), &format!("colour {new}"), Some(&v)));
                    self.easel.pot = new;
                    self.easel.scroll = 0;
                }
            }
        }
        if fresh {
            self.change(m, 0, |m| m.doc.set(Some(i), "picture", None));
            self.stale = 1e-6;
        }
        if (dw, dh) != (0, 0) {
            self.resize(m, dw, dh);
        }
        match list {
            Some(Want::Stuff) => {
                let mut all = chooser::materials();
                all.insert(0, one("-", "as the rest", "", Pic::None));
                self.list = Some((Want::Stuff, Chooser::new(ui, "What is it made of?", all)));
            }
            Some(want) => {
                let all = chooser::tiles(Own { id: &m.id, page: &self.page, look: &self.look });
                self.list = Some((want, Chooser::new(ui, "What is there?", all)));
            }
            None => {}
        }
    }

    /// Say what a letter stands for. Some of them mean something else in the text, so they get
    /// another one first.
    pub(super) fn explain(&mut self, m: &mut Mod, word: &str, c: char, v: &str) {
        let Some(i) = self.at else { return };
        let mut c = c;
        if !nameable(c) {
            let new = self.free_letter(None);
            self.easel.cells.iter_mut().filter(|x| **x == c).for_each(|x| *x = new);
            self.store_board(m, 0, 0, 0);
            c = new;
        }
        self.change(m, nid(word, c as usize), |m| m.doc.set(Some(i), &format!("{word} {c}"), Some(v)));
        self.easel.pot = c;
        self.stale = 0.12;
    }

    /// A letter that means nothing yet.
    fn free_letter(&self, hint: Option<char>) -> char {
        let e = &self.easel;
        let told = |c: char| self.section().is_some_and(|s| s.1.sets.iter().any(|x| (x.key.starts_with("colour ") || x.key.starts_with("tile ")) && x.which().chars().eq([c])));
        let free = |c: &char| nameable(*c) && !e.cells.contains(c) && !told(*c) && !USUAL.iter().any(|u| u.0 == *c);
        let plain = hint.into_iter().chain('a'..='z').chain('A'..='Z').chain('0'..='9').chain("!$%&()*+,-/:;<>?@^_{}~".chars()).chain('\u{c0}'..='\u{ff}');
        // Letters that look like something by themselves are better left alone.
        let odd = plain.clone().find(|c| free(c) && usual_letter(*c).is_none());
        odd.or_else(|| plain.clone().find(free)).unwrap_or('z')
    }

    fn resize(&mut self, m: &mut Mod, dw: i32, dh: i32) {
        let Some((_, s)) = self.section() else { return };
        let (most_w, most_h) = if s.kind == Kind::Place {
            let n = s.get("tile size").and_then(number).unwrap_or(32.0).clamp(8.0, 128.0);
            ((8064.0 / n) as i32, (4096.0 / n) as i32)
        } else {
            (LARGEST, LARGEST)
        };
        let e = &mut self.easel;
        let (w, h) = ((e.w + dw).clamp(1, most_w), (e.h + dh).clamp(1, most_h));
        let new = (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).map(|(x, y)| e.cell(x, y)).collect();
        (e.w, e.h, e.cells) = (w, h, new);
        self.store_board(m, uid("size"), 0, 0);
    }

    /// Turn a finished picture into letters. The rarest colours give way if there are too many.
    pub(super) fn trace(&mut self, m: &mut Mod) {
        let Some((i, s)) = self.section() else { return };
        let Board::Shown(p) = &self.easel.board else { return };
        const LETTERS: &str = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
        let mut n: HashMap<(u32, u8), usize> = HashMap::new();
        let mut stuff = [0usize; 256];
        for (c, k) in p.col.iter().zip(&p.mat).filter(|x| *x.1 != 0) {
            *n.entry((*c, *k)).or_default() += 1;
            stuff[*k as usize] += 1;
        }
        let mut all: Vec<((u32, u8), usize)> = n.into_iter().collect();
        all.sort_by_key(|x| (usize::MAX - x.1, x.0));
        let kept: Vec<(u32, u8)> = all.iter().take(LETTERS.len()).map(|x| x.0).collect();
        let far = |a: (u32, u8), b: (u32, u8)| {
            let d = |by: u32| (a.0 >> by & 255) as i32 - (b.0 >> by & 255) as i32;
            d(16) * d(16) * 3 + d(8) * d(8) * 6 + d(0) * d(0) + d(24) * d(24) + if a.1 == b.1 { 0 } else { 9000 }
        };
        let to: HashMap<(u32, u8), char> = all.iter().filter_map(|x| Some((x.0, (0..kept.len()).min_by_key(|&k| far(x.0, kept[k]))?))).filter_map(|(c, k)| Some((c, LETTERS.chars().nth(k)?))).collect();
        let rows: Vec<String> = (0..p.h).map(|y| (0..p.w).map(|x| if p.mat_at(x, y) == Mat::None { EMPTY } else { to.get(&(p.col[(y * p.w + x) as usize], p.mat[(y * p.w + x) as usize])).copied().unwrap_or(EMPTY) }).collect()).collect();
        // What most of it is made of only has to be said once.
        let main = (1..256).max_by_key(|&k| (stuff[k], 256 - k)).unwrap_or(0) as u8;
        let mat = |k: u8| Mat::ALL.iter().copied().find(|x| *x as u8 == k).unwrap_or(Mat::Wood);
        let inks: Vec<(char, String)> = LETTERS.chars().zip(&kept).map(|(l, &(c, k))| (l, Paint { colour: Some(c & 0xff_ffff), mat: (k != main).then(|| mat(k)), glow: c >> 24 }.write())).collect();
        let old: Vec<usize> = s.sets.iter().rev().filter(|x| x.key == "picture" || x.key.starts_with("colour ")).map(|x| x.line).collect();
        self.change(m, 0, |m| {
            for line in old {
                m.doc.put(line, None);
            }
            m.doc.set(Some(i), "made of", Some(material_name(mat(main))));
            for (l, v) in &inks {
                m.doc.set(Some(i), &format!("colour {l}"), Some(v));
            }
            m.doc.draw(i, &rows);
        });
        self.easel.of = None;
    }

    // ---- what was picked from a list ------------------------------------------------------

    pub(super) fn stuff(&mut self, m: &mut Mod, v: &str) {
        let c = self.easel.pot;
        let Some(Pot::Paint(p)) = self.easel.look(c) else { return };
        let new = Paint { mat: material(v), ..*p };
        self.explain(m, "colour", c, &new.write());
    }

    pub(super) fn tile(&mut self, m: &mut Mod, c: Option<char>, v: &str) {
        let c = c.unwrap_or_else(|| {
            // One that sounds like it, if there is one.
            let word = v.split_whitespace().last().unwrap_or("x");
            self.free_letter(word.rsplit('/').next().and_then(|w| w.chars().next()))
        });
        self.explain(m, "tile", c, v);
        self.easel.tool = if self.easel.tool == Tool::Fill { Tool::Fill } else { Tool::Pencil };
        self.stale = 1e-6;
    }

    pub(super) fn fasten(&mut self, m: &mut Mod, v: &str) {
        let Some(i) = self.at else { return };
        let (x, y) = self.here();
        self.change(m, 0, |m| {
            m.doc.more(i, "part", &format!("{v} {x} {y} weld"));
        });
        self.stale = 1e-6;
    }

    // ---- spots --------------------------------------------------------------------------

    fn spots(&mut self, ui: &mut Ui, s: &mut Shared, n: usize, r: Rect) {
        let Some((i, sec)) = self.section() else { return };
        let act = self.look.acts.get(i).copied().flatten();
        let all: Vec<(usize, String, String)> = sec.sets.iter().filter(|x| SPOTS.contains(&x.key.as_str())).map(|x| (x.line, x.key.clone(), x.value.clone())).collect();
        let has = |k: &str| all.iter().any(|x| x.1 == k);
        let mut y = r.y;
        ui.c.label(r.x + 1, y + 1, "Spots", solid(0xffc070));
        y += 13;
        let (mut cut_out, mut add) = (None, None);
        let room = ((r.h - 13 - 74) / 14).max(2) as usize;
        for (line, key, value) in all.iter().take(room) {
            let bad = self.wrong(*line).map(String::from);
            let q = rect(r.x, y, r.w - 18, 13);
            ui.c.text(q.x + 2, q.y + 2, &cut(&format!("{} {value}", title_of(key)), q.w - 2), if bad.is_some() { solid(0xff9a88) } else { TEXT });
            if ui.area(q) {
                ui.say(&title_of(key), bad.as_deref().unwrap_or(value), "", q);
            }
            if ui.mini(nid("spot cut", *line), rect(r.x + r.w - 17, y, 14, 13), Icon::Trash, ("Take it off", "")) {
                cut_out = Some(*line);
            }
            y += 14;
        }
        if all.len() > room {
            ui.c.text(r.x + 2, y + 1, &format!("and {} more", all.len() - room), DIM);
        } else if all.is_empty() {
            ui.prose(r.x + 1, y, r.w - 4, "Drag a mark to where it belongs.", DIM);
        }
        let gun = matches!(act, Some(Act::Gun(_)));
        let full = matches!(act, Some(Act::Flask(_) | Act::Tap(_) | Act::Sprinkler(_)));
        let (x, y) = self.here();
        let new = [
            ("Grip", "grip", !has("grip"), format!("{x} {y}{}", if gun { " aimed" } else { "" }), "Where a hand holds it."),
            ("Tip", "point", !has("point"), format!("{} {y} right 12", x * 2), "Where it stabs."),
            ("Muzzle", "muzzle", gun && !has("muzzle"), format!("{} {y}", x * 2), "Where the shots come out."),
            ("Window", "window", full && !has("window"), format!("{} {} 8 8", x - 4, y - 4), "Where one sees what is in it."),
            ("Part", "part", true, String::new(), "Another item that is fastened to it."),
            ("Wheel", "wheel", true, format!("{x} {} small", y * 2), "It rolls. With an engine it drives."),
        ];
        let top = r.y + r.h - 60;
        ui.c.text(r.x + 1, top - 12, "Put on:", DIM);
        for (k, (name, key, can, value, words)) in new.into_iter().filter(|x| x.2).enumerate() {
            debug_assert!(can);
            let k = k as i32;
            let q = rect(r.x + k % 2 * 50, top + k / 2 * 19, 48, 17);
            if ui.button(uid(key) ^ 77, q, name, Look::Plum) {
                add = Some((key, value));
            }
            if ui.area(q) {
                ui.say(name, words, "", q);
            }
        }
        let m = &mut s.mods[n];
        if let Some(line) = cut_out {
            self.change(m, 0, |m| m.doc.put(line, None));
        }
        match add {
            Some(("part", _)) => {
                let all = chooser::items(Own { id: &m.id, page: &self.page, look: &self.look }, self.at, false);
                self.list = Some((Want::Part, Chooser::new(ui, "Fasten what to it?", all)));
            }
            Some((key @ "wheel", v)) => self.change(m, 0, |m| {
                m.doc.more(i, key, &v);
            }),
            Some((key, v)) => self.change(m, 0, |m| m.doc.set(Some(i), key, Some(&v))),
            None => {}
        }
    }
}

/// What a `part` or a `wheel` looks like.
fn fastened<'a>(page: &Page, look: &'a Sight, set: &Set) -> Option<&'a Sprite> {
    let is_number = |w: &&str| number(w).is_some();
    let words: Vec<&str> = set.value.split_whitespace().collect();
    let name = match set.key.as_str() {
        "part" => words.iter().take_while(|w| !is_number(w)).copied().collect::<Vec<_>>().join(" "),
        "wheel" => match words.iter().skip_while(|w| is_number(w)).copied().collect::<Vec<_>>().join(" ").as_str() {
            "" | "small" => "wheel_small".into(),
            "wooden" => "wheel_wood".into(),
            "big" => "wheel_big".into(),
            "huge" => "wheel_huge".into(),
            w => w.to_string(),
        },
        _ => return None,
    };
    let low = name.to_lowercase();
    let own = page.sections.iter().position(|s| s.kind == Kind::Item && (s.key == key_of(&low) || s.get("name").is_some_and(|n| n.to_lowercase() == low)));
    if let Some(p) = own.and_then(|i| look.pics.get(i)?.as_deref()) {
        return Some(p);
    }
    let i = catalog::items().iter().position(|i| i.key.eq_ignore_ascii_case(&low) || i.name.to_lowercase() == low)?;
    Some(catalog::picture(i as u16))
}

/// The nothing behind a picture.
fn checks(c: &mut Canvas, all: Rect, view: Rect, map: bool, z: i32) {
    let (x0, x1) = (all.x.max(view.x), (all.x + all.w).min(view.x + view.w));
    let (y0, y1) = (all.y.max(view.y), (all.y + all.h).min(view.y + view.h));
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    if map {
        c.rect(rect(x0, y0, x1 - x0, y1 - y0), solid(0x2b3a55));
        // A line now and then, to count by.
        let step = z * 8;
        for x in (all.x..x1).step_by(step as usize).filter(|x| *x >= x0) {
            c.rect(rect(x, y0, 1, y1 - y0), alpha(0xffffff, 18));
        }
        for y in (all.y..y1).step_by(step as usize).filter(|y| *y >= y0) {
            c.rect(rect(x0, y, x1 - x0, 1), alpha(0xffffff, 18));
        }
        return;
    }
    c.rect(rect(x0, y0, x1 - x0, y1 - y0), solid(0x3b3048));
    const N: i32 = 6;
    for y in (y0 - all.y) / N..=(y1 - 1 - all.y) / N {
        for x in ((x0 - all.x) / N..=(x1 - 1 - all.x) / N).filter(|x| (x + y) % 2 == 0) {
            let (a, b) = ((all.x + x * N).max(x0), (all.y + y * N).max(y0));
            c.rect(rect(a, b, (all.x + (x + 1) * N).min(x1) - a, (all.y + (y + 1) * N).min(y1) - b), solid(0x453958));
        }
    }
}

/// One tile of a map. `top`: there is air above it, `deep`: more of the same is.
fn stamp(c: &mut Canvas, w: &Swatch, q: Rect, view: Rect, top: bool, deep: bool) {
    match w {
        Swatch::Ground(k) if q.w >= 8 => blow(c, &ground(*k, top).0, q, view, 255),
        Swatch::Ground(k) => {
            c.rect(q, solid(ground(*k, false).1));
            if top {
                c.rect(rect(q.x, q.y, q.w, (q.h / 4).max(1)), solid(ground(*k, true).0.get(5, 0) & 0xff_ffff));
            }
        }
        Swatch::Liquid(x) => {
            c.rect(q, alpha(*x, 215));
            if !deep {
                c.rect(rect(q.x, q.y, q.w, (q.h / 6).max(1)), alpha(0xffffff, 120));
            }
        }
        Swatch::Lamp(_, x) => {
            let m = (q.x + q.w / 2, q.y + q.h / 2);
            for (r, a) in [(9, 26), (6, 40), (4, 70)] {
                c.soft(rect(m.0 - r, m.1 - r, r * 2, r * 2), alpha(*x, a));
            }
            c.soft(rect(m.0 - 2, m.1 - 2, 4, 4), solid(*x));
        }
        _ => {}
    }
}
