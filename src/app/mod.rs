//! The game as the player sees it, independent of any particular window or sound system.
//!
//! A shell feeds in the mouse, keys and time, calls [`App::frame`] with a buffer of window pixels,
//! and plays whatever the [`Mixer`](crate::audio::Mixer) at the other end of `desk` produces.

mod chores;
pub mod hud;
pub mod icons;
pub mod logo;
pub mod modlist;
pub mod pages;
pub mod play;
pub mod plot;
pub mod store;
pub mod ui;
pub mod workshop;

#[cfg(test)]
mod tests;

use crate::audio::{Hold, Sfx, SharedDesk, Shot, Tune};
use crate::game::catalog::{self, Act};
use crate::game::{maps, Game};
use crate::gfx::canvas::*;
use crate::gfx::font;
use crate::gfx::pix::*;
use crate::gfx::view::Paper;
use crate::jobs::now_us;
use crate::math::*;
use crate::mods::text::Kind;
use crate::mods::{self, Home, Mod};
use icons::{art, Icon};
use modlist::Rack;
use pages::{Card, Page, Rubbish};
use play::{Clip, Pick, Play, Tool};
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock, PoisonError, RwLock};
use store::{Settings, Store};
use ui::*;
use workshop::Workshop;

macro_rules! keys {
    ($($k:ident),* $(,)?) => {
        /// Keys the game listens to, by position on the keyboard.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        #[repr(u8)]
        pub enum Key { $($k),* }
        impl Key {
            pub const ALL: &'static [Key] = &[$(Key::$k),*];
        }
    };
}

keys! {
    A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P, Q, R, S, T, U, V, W, X, Y, Z,
    N0, N1, N2, N3, N4, N5, N6, N7, N8, N9, Minus, Equals, Dot,
    Space, Tab, Esc, Enter, Back, Delete, Left, Right, Up, Down, F3, F5, F9, F11, F12, Shift, Ctrl, Home, End,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    Left,
    Right,
    Middle,
}

/// Everything besides the left button, which belongs to [`Ui`].
pub struct Input {
    /// Pointer in window pixels, and how far it came since the last frame.
    pub at: V2,
    pub moved: V2,
    was: V2,
    pub right: bool,
    pub rhit: bool,
    pub rup: bool,
    pub mid: bool,
    pub mhit: bool,
    held: [bool; 64],
    hits: Vec<Key>,
    ups: Vec<Key>,
}

impl Default for Input {
    fn default() -> Self {
        Input { at: V2::ZERO, moved: V2::ZERO, was: V2::ZERO, right: false, rhit: false, rup: false, mid: false, mhit: false, held: [false; 64], hits: Vec::new(), ups: Vec::new() }
    }
}

impl Input {
    pub fn down(&self, k: Key) -> bool {
        self.held[k as usize]
    }
    pub fn hit(&self, k: Key) -> bool {
        self.hits.contains(&k)
    }
    pub fn up(&self, k: Key) -> bool {
        self.ups.contains(&k)
    }
}

/// Things parts of the interface want done by the whole.
pub enum Ask {
    Say(String),
    /// The same with a sour note.
    Nope(String),
    Sound(Sfx),
    /// Keep a sound going this frame.
    Hum(Sfx),
    Open(Page),
    Back,
    Menu,
    Go(Go),
    Keep(Clip),
    /// Ask before throwing a keepsake away.
    Bin(String),
    Scrap { name: String, what: Rubbish },
    Save(String),
    Hints,
    Mods(Chore),
}

/// Things to do about mods. They go by the names of their folders.
#[derive(Clone, Debug, PartialEq)]
pub enum Chore {
    /// Switch it on, or off.
    Flip(String),
    /// Start one that is called like this.
    New(String),
    /// Open it in the Workshop. What isn't the player's own gets copied first.
    Edit(String),
    /// Pack it into a single file.
    Share(String),
    /// See what is in the folders now.
    Reload,
    Folder,
    /// Write down what was changed in the Workshop.
    Store,
    /// Put everything from the Workshop into the game, and take this into the hand or go there.
    Try(Kind, String),
    /// Take a thing into the hand, or go to a place.
    Take(String),
    /// Whatever stands around here belongs to this place from now on.
    Furnish,
    /// Begin a new place: its name, what it starts out as, and which of its many faces it has.
    Found { name: String, kind: usize, size: usize, seed: u32 },
    /// Change the place with this key while standing in it.
    Build(String),
}

/// Leaving for somewhere else.
#[derive(Clone, Debug, PartialEq)]
pub enum Go {
    Map(usize),
    /// The same, but to build there.
    Build(usize),
    /// A place that is made up from this number.
    Wild(usize, u32),
    Scene(String),
    /// Where the player left off last time.
    Resume,
    Quick,
    Title,
    Quit,
}

/// What the mouse pointer should look like.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pointer {
    Arrow,
    Open,
    Fist,
    With(Icon),
}

struct Toast {
    text: String,
    age: f32,
    bad: bool,
}

impl Toast {
    /// Seconds it stays. The more there is to read, the longer.
    fn life(&self) -> f32 {
        (1.4 + self.text.len() as f32 * 0.04).clamp(2.6, 6.0)
    }
}

pub struct App {
    pub ui: Ui,
    pub inp: Input,
    pub set: Settings,
    kept: Settings,
    pub store: Store,
    pub desk: SharedDesk,
    pub quit: bool,
    pub play: Play,
    title: bool,
    pages: Vec<Page>,
    pub stall: hud::Stall,
    rules: bool,
    toasts: Vec<Toast>,
    wipe: Option<(f32, Option<Go>)>,
    cards: Vec<Card>,
    maps: Vec<Postcard>,
    name: String,
    /// What the player typed for a place that is made up from a number.
    number: String,
    scroll: i32,
    resume: bool,
    age: f32,
    hum: Option<Sfx>,
    fps: f32,
    frame_us: f32,
    /// Seconds since the world was last put away safely.
    unsaved: f32,
    /// Keep the next frame as a picture.
    snap: bool,
    /// Everybody's mods, and where to look for more besides the player's own folder.
    mods: Vec<Mod>,
    near: Option<PathBuf>,
    rack: Rack,
    shop: Option<Box<Workshop>>,
    plot: plot::Plot,
    /// The key of something to take into the hand after the curtain.
    hand: Option<String>,
    /// A folder the shell should show the player.
    pub open: Option<PathBuf>,
}

const SCENE: &str = "sqsh";
const KEEP: &str = "sqkp";
const LAST: &str = "last.sqsh";
const QUICK: &str = "quick.sqsh";
/// Seconds between autosaves.
const SAFE: f32 = 60.0;

type Postcard = Arc<OnceLock<Sprite>>;

/// Whoever paints postcards holds on to this for as long as one takes, so that nobody swaps what is
/// on it meanwhile. It counts how often the mods have changed.
static BRUSH: RwLock<u32> = RwLock::new(0);

/// Put all mods that are switched on into the game.
fn install(all: &mut [Mod]) {
    let mut n = BRUSH.write().unwrap_or_else(PoisonError::into_inner);
    mods::install(all);
    *n += 1;
}

/// Pictures for the map cards, one for every place. They get painted while the title is up, the ones of
/// the game's own places only once.
fn postcards() -> Vec<Postcard> {
    fn paint(from: usize, n: usize, own: bool) -> Vec<Postcard> {
        let cards: Vec<Postcard> = (0..n).map(|_| Arc::default()).collect();
        let list = cards.clone();
        let round = *BRUSH.read().unwrap_or_else(PoisonError::into_inner);
        let work = move || {
            for (i, slot) in list.iter().enumerate() {
                let now = BRUSH.read().unwrap_or_else(PoisonError::into_inner);
                // Places of mods can be gone by now, and others are painting the new ones.
                if !own && *now != round {
                    return;
                }
                let _ = slot.set(play::postcard(from + i));
            }
        };
        if cfg!(target_arch = "wasm32") {
            work();
        } else if n > 0 {
            std::thread::spawn(work);
        }
        cards
    }
    static OWN: OnceLock<Vec<Postcard>> = OnceLock::new();
    let own = maps::own();
    let mut all = OWN.get_or_init(|| paint(0, own, true)).clone();
    all.extend(paint(own, maps::count().saturating_sub(own), false));
    all
}

fn read_settings(store: &Store) -> Settings {
    store.read("settings.txt").map_or_else(Settings::default, |t| Settings::read(&String::from_utf8_lossy(&t)))
}

/// Everything for the shelf of keepsakes: what is on disk, what could never be written there and is
/// only in `old`, and what mods bring along.
fn keepsakes(store: &Store, mods: &[Mod], old: &[Arc<Clip>]) -> Vec<Arc<Clip>> {
    let mut bench = Game::new(maps::blank());
    let list = store.list("keepsakes", KEEP);
    let mut all = Vec::new();
    for c in old.iter().filter(|c| c.from.is_empty() && !list.iter().any(|e| e.name == c.name)) {
        all.push(Clip::load(&c.bytes(), c.name.clone(), &mut bench).map_or_else(|| c.clone(), Arc::new));
    }
    for e in list {
        let clip = store.read(&format!("keepsakes/{}.{KEEP}", e.name)).and_then(|d| Clip::load(&d, e.name, &mut bench));
        all.extend(clip.map(Arc::new));
    }
    for m in mods.iter().filter(|m| m.on) {
        for (file, data) in m.files.iter() {
            let Some(name) = file.rsplit('/').next().and_then(|n| n.strip_suffix(".sqkp")) else { continue };
            let Some(mut clip) = Clip::load(data, name.to_string(), &mut bench) else { continue };
            clip.from = m.name();
            all.push(Arc::new(clip));
        }
    }
    all
}

impl App {
    /// Whether all pictures of places are painted.
    pub fn cards_ready(&self) -> bool {
        self.maps.iter().all(|m| m.get().is_some())
    }

    pub fn new(store: Store, desk: SharedDesk) -> App {
        let set = read_settings(&store);
        let mut stall = hud::Stall::default();
        stall.keeps = keepsakes(&store, &[], &[]);
        let resume = store.read(LAST).is_some_and(|d| Game::peek(&d).is_some());
        App {
            ui: Ui::default(),
            inp: Input::default(),
            kept: set.clone(),
            set,
            store,
            desk,
            quit: false,
            play: play::party(),
            title: true,
            pages: Vec::new(),
            stall,
            rules: false,
            toasts: Vec::new(),
            wipe: Some((0.5, None)),
            cards: Vec::new(),
            maps: postcards(),
            name: String::new(),
            number: String::new(),
            scroll: 0,
            resume,
            age: 0.0,
            hum: None,
            fps: 60.0,
            frame_us: 0.0,
            unsaved: 0.0,
            snap: false,
            mods: Vec::new(),
            near: None,
            rack: Rack::default(),
            shop: None,
            plot: plot::Plot::default(),
            hand: None,
            open: None,
        }
    }

    /// The same with mods: the examples, those in the folder `near`, and the player's own.
    pub fn with_mods(store: Store, desk: SharedDesk, near: Option<PathBuf>) -> App {
        let mut all = mods::find_all(near.as_deref(), store.mods().as_deref(), &read_settings(&store).off);
        install(&mut all);
        let mut a = App::new(store, desk);
        a.stall.keeps = keepsakes(&a.store, &all, &[]);
        (a.mods, a.near) = (all, near);
        a
    }

    /// Start a mod in the Workshop. This and the next few are for scripts.
    pub fn begin_mod(&mut self, name: &str) {
        self.chore(Chore::New(name.into()));
    }

    /// The same with a mod that is finished already.
    pub fn bring_mod(&mut self, id: &str, text: &str) {
        self.mods.insert(0, Mod::new(id, text));
        self.reload();
        self.chore(Chore::Edit(id.into()));
    }

    /// And with one of the examples.
    pub fn open_mod(&mut self, id: &str) {
        self.chore(Chore::Edit(id.into()));
    }

    /// Begin a new place, and build there. Also for scripts.
    pub fn begin_place(&mut self, name: &str, kind: usize, size: usize, seed: u32) {
        self.chore(Chore::Found { name: name.into(), kind, size, seed });
    }

    /// Take one of the tools for building.
    pub fn aid(&mut self, a: workshop::Aid) {
        if let Some(s) = &mut self.shop {
            s.aid(a);
        }
    }

    pub fn plot_mut(&mut self) -> &mut plot::Plot {
        &mut self.plot
    }

    /// Show one corner of the Workshop, once it has had a moment to read the mod.
    pub fn show_shop(&mut self, at: Option<usize>, tab: workshop::Tab) {
        if let Some(s) = &mut self.shop {
            s.turn(at, tab);
        }
    }

    /// Open one of the lists the Workshop has, or ask for the name of a new mod.
    pub fn show_list(&mut self, which: &str) {
        if which == "name" {
            return self.rack.ask();
        }
        let n = self.shop.as_ref().and_then(|s| self.mods.iter().position(|m| m.id == s.id));
        if let (Some(n), Some(s)) = (n, &mut self.shop) {
            s.list(&mut self.ui, &self.mods[n], which);
        }
    }

    // ---- input from the shell -----------------------------------------------------------

    pub fn pointer_moved(&mut self, x: f32, y: f32) {
        self.inp.at = v2(x, y);
    }

    pub fn button(&mut self, b: Button, down: bool) {
        match b {
            Button::Left => {
                self.ui.hit |= down;
                self.ui.up |= !down && self.ui.down;
                self.ui.down = down;
            }
            Button::Right => {
                self.inp.rhit |= down;
                self.inp.rup |= !down && self.inp.right;
                self.inp.right = down;
                self.ui.rhit |= down;
            }
            Button::Middle => {
                self.inp.mhit |= down;
                self.inp.mid = down;
            }
        }
    }

    pub fn wheel(&mut self, clicks: i32) {
        self.ui.wheel += clicks;
    }

    /// `again` = the keyboard repeating a key that is being held.
    pub fn key(&mut self, k: Key, down: bool, again: bool) {
        if down {
            match k {
                Key::Back => self.ui.back += 1,
                Key::Enter => self.ui.enter = true,
                Key::Left => self.ui.nav.push(Nav::Left),
                Key::Right => self.ui.nav.push(Nav::Right),
                Key::Up => self.ui.nav.push(Nav::Up),
                Key::Down => self.ui.nav.push(Nav::Down),
                Key::Home => self.ui.nav.push(Nav::Home),
                Key::End => self.ui.nav.push(Nav::End),
                Key::Delete => self.ui.nav.push(Nav::Delete),
                _ => {}
            }
            if !again && !self.inp.held[k as usize] {
                self.inp.hits.push(k);
            }
        } else if self.inp.held[k as usize] {
            self.inp.ups.push(k);
        }
        self.inp.held[k as usize] = down;
    }

    pub fn text(&mut self, s: &str) {
        // On a Mac, shortcuts arrive as letters, too.
        if self.inp.down(Key::Ctrl) && s.chars().all(|c| c.is_ascii_alphabetic()) {
            return;
        }
        self.ui.typed.push_str(s);
    }

    /// The window lost the keyboard: nothing is being held any more.
    pub fn unfocus(&mut self) {
        for &k in Key::ALL {
            if self.inp.held[k as usize] {
                self.key(k, false, false);
            }
        }
        for b in [Button::Left, Button::Right, Button::Middle] {
            self.button(b, false);
        }
    }

    /// The game can't be seen, so it shouldn't be heard either. The next frame brings everything back.
    pub fn hush(&mut self) {
        if let Ok(mut d) = self.desk.lock() {
            d.hush();
        }
    }

    /// Go straight to a map, for scripts.
    pub fn visit(&mut self, map: usize) {
        self.answer(Ask::Go(Go::Map(map)));
    }

    /// Go back to the title, for scripts.
    pub fn leave(&mut self) {
        self.answer(Ask::Go(Go::Title));
    }

    /// Open a page, for scripts.
    pub fn show(&mut self, p: Page) {
        self.answer(Ask::Open(p));
    }

    /// Called once when the program ends.
    pub fn farewell(&mut self) {
        self.remember();
        self.write_down();
        self.keep_settings();
    }

    // ---- one frame ----------------------------------------------------------------------

    /// Window pixels per interface pixel.
    pub fn scale(&self, w: usize, h: usize) -> usize {
        let auto = ((h as f32 / 360.0).round() as i32).min((w as f32 / 470.0) as i32).max(1);
        (auto + self.set.size).max(1) as usize
    }

    pub fn frame(&mut self, w: usize, h: usize, dt: f32, out: &mut [u32]) {
        if out.len() >= w * h {
            self.frame_on(w, h, dt, Paper::Pixels(out));
        }
    }

    /// One picture, wherever it goes.
    pub fn frame_on(&mut self, w: usize, h: usize, dt: f32, mut out: Paper) {
        if w == 0 || h == 0 {
            return;
        }
        let t0 = now_us();
        if dt > 0.0 {
            self.fps += (1.0 / dt - self.fps) * (dt * 2.0).min(0.2);
        }
        let dt = dt.clamp(0.0, 0.1);
        self.age += dt;
        let s = self.scale(w, h);
        self.inp.moved = self.inp.at - self.inp.was;
        self.inp.was = self.inp.at;
        self.ui.m = ((self.inp.at.x / s as f32).floor() as i32, (self.inp.at.y / s as f32).floor() as i32);
        self.ui.begin(w.div_ceil(s) as i32, h.div_ceil(s) as i32, dt);

        let mut asks = Vec::new();
        self.shortcuts(&mut asks);
        let busy = self.wipe.is_some();
        let covered = !self.pages.is_empty() || busy;
        let building = self.building();
        self.ui.mute = covered;
        if building {
            // Whoever builds has other tools, and all of the window for them.
        } else if self.title {
            // Nobody has to sit through the show: a click puts everything in its place, and counts.
            if self.ui.hit && !covered {
                self.age = self.age.max(pages::READY);
            }
            pages::title(&mut self.ui, self.age, self.resume, &mut asks);
        } else {
            hud::words(&mut self.ui, &self.play, s as f32);
            self.hud(&mut asks);
        }
        if let Some(page) = self.pages.last().cloned() {
            self.ui.mute = busy;
            let mut sh = pages::Shared {
                set: &mut self.set,
                cards: &self.cards,
                maps: &self.maps,
                name: &mut self.name,
                number: &mut self.number,
                scroll: &mut self.scroll,
                playing: !self.title,
                here: self.play.map,
                seed: self.play.g.map.number,
                mods: &mut self.mods,
                rack: &mut self.rack,
                shop: &mut self.shop,
                plot: &mut self.plot,
                building,
                play: &mut self.play,
                scale: s as f32,
                inp: &self.inp,
                asks: &mut asks,
            };
            pages::show(&mut self.ui, &page, &mut sh);
        }
        self.ui.mute = covered;
        self.play.control(&mut self.ui, &self.inp, !self.title, w, h, &mut asks);
        let r = &mut self.play.g.rules;
        (r.juice, r.shake) = (self.set.juice, self.set.shake);
        if !self.title {
            r.debris = self.set.debris;
        }
        let run = self.title || !covered;
        self.play.advance(dt, run);

        self.toasts(dt);
        self.ui.mute = false;
        self.ui.draw_tip();
        self.hum = None;
        for a in asks {
            self.answer(a);
        }
        self.curtain(dt);
        self.hear(covered && !self.title);
        let again = match &mut out {
            Paper::Pixels(p) => Paper::Pixels(p),
            Paper::Brush(b) => Paper::Brush(&mut **b),
        };
        self.play.paint_on(again, w, h, &self.ui.c, s, !covered);
        if std::mem::take(&mut self.snap) {
            match out {
                Paper::Pixels(p) => self.photograph(p, w, h),
                // What a graphics card painted is hard to get back, so paint this one again.
                Paper::Brush(_) => {
                    let mut p = vec![0; w * h];
                    self.play.paint(&mut p, w, h, &self.ui.c, s, !covered);
                    self.photograph(&p, w, h);
                }
            }
        }
        if run && !self.title {
            self.unsaved += dt;
        }
        // Not in the middle of a throw, where even a short stutter would show.
        if self.unsaved > SAFE && self.play.g.grab.is_none() {
            self.autosave();
        }
        self.ui.end();
        self.inp.hits.clear();
        self.inp.ups.clear();
        (self.inp.rhit, self.inp.rup, self.inp.mhit) = (false, false, false);
        if self.set != self.kept && !self.ui.down {
            self.keep_settings();
        }
        self.frame_us += ((now_us() - t0) as f32 - self.frame_us) * 0.1;
    }

    fn shortcuts(&mut self, asks: &mut Vec<Ask>) {
        if self.wipe.is_some() {
            return;
        }
        let hits = self.inp.hits.clone();
        let hit = |k: Key| hits.contains(&k);
        if hit(Key::F11) || (hit(Key::Enter) && self.inp.down(Key::Ctrl)) {
            self.set.full = !self.set.full;
        }
        if hit(Key::F12) {
            self.snap = true;
        }
        if hit(Key::F3) {
            self.set.figures = !self.set.figures;
        }
        let typing = self.ui.focus != 0;
        // The Workshop has small windows of its own, and those go first.
        let shop = self.shop.as_mut().filter(|_| matches!(self.pages.last(), Some(Page::Workshop | Page::Builder)));
        if hit(Key::Esc) && shop.is_some_and(|s| s.shut(&mut self.ui)) {
            return;
        }
        if hit(Key::Esc) && !typing && self.pages.last() == Some(&Page::Builder) {
            if !self.shop.as_mut().is_some_and(|s| s.rest()) {
                asks.push(Ask::Menu);
            }
            return;
        }
        if hit(Key::Esc) && self.pages.last() == Some(&Page::Mods) && self.rack.shut() {
            self.ui.focus = 0;
            self.ui.sounds.push(Sfx::Close);
            return;
        }
        if hit(Key::Esc) {
            if typing {
                self.ui.focus = 0;
                self.stall.query.clear();
            } else if !self.pages.is_empty() {
                asks.push(Ask::Back);
            } else if self.title {
            } else if self.play.menu.is_some() {
                self.play.menu = None;
            } else if self.rules {
                self.rules = false;
            } else if self.play.pick.is_some() || self.play.tool != Tool::Hand {
                self.play.choose(None);
            } else {
                asks.push(Ask::Menu);
            }
            return;
        }
        if !typing && hit(Key::M) {
            match self.pages.last() {
                Some(Page::Workshop | Page::Mods | Page::Builder) => asks.push(Ask::Back),
                None => asks.push(self.back_to().map_or(Ask::Open(Page::Mods), |b| b.1)),
                _ => {}
            }
        }
        if self.title {
            return;
        }
        if hit(Key::F5) {
            let ok = self.write_scene(QUICK);
            asks.push(if ok { Ask::Say("Saved. F9 brings it back".into()) } else { Ask::Nope("Could not write the file".into()) });
            if ok {
                asks.push(Ask::Sound(Sfx::Save));
            }
        }
        if hit(Key::F9) {
            asks.push(if self.store.read(QUICK).is_some() { Ask::Go(Go::Quick) } else { Ask::Nope("No quick save yet".into()) });
        }
        if self.pages.is_empty() && hit(Key::Tab) {
            self.ui.focus = 0;
            self.stall.toggle(&mut self.ui);
        }
        if !typing && hit(Key::H) {
            asks.push(if self.pages.last() == Some(&Page::Help) { Ask::Back } else { Ask::Open(Page::Help) });
        }
    }

    /// Is somebody building the place we are in?
    fn building(&self) -> bool {
        self.pages.contains(&Page::Builder)
    }

    /// Where M leads to: the place one is trying out, or the mod one was working on. With nothing on
    /// the bench, a place of one's own waits for its builder.
    fn back_to(&self) -> Option<(&'static str, Ask)> {
        let here = maps::places().get(self.play.map).map_or("", |p| p.key);
        let build = match &self.shop {
            Some(shop) => shop.place().is_some_and(|k| here.strip_prefix(shop.id.as_str()).and_then(|r| r.strip_prefix('/')) == Some(k)),
            None => self.mods.iter().any(|m| m.home == Home::Mine && m.keys.contains(&here)),
        };
        if build && !self.title {
            return Some(("Build", Ask::Mods(Chore::Build(here.into()))));
        }
        self.shop.as_ref().map(|_| ("Workshop", Ask::Open(Page::Workshop)))
    }

    fn hud(&mut self, asks: &mut Vec<Ask>) {
        let back = self.back_to();
        let ui = &mut self.ui;
        let covered = ui.mute;
        // The menu floats above everything else, so it gets the pointer first.
        let over = self.play.menu.is_some() && !covered;
        if over {
            let before = (ui.hit, ui.rhit);
            let spot = hud::menu(ui, &mut self.play, asks);
            let inside = spot.is_some_and(|r| r.has(ui.m.0, ui.m.1));
            if (before.0 || before.1) && !inside && self.play.menu.is_some_and(|m| m.born < ui.t - ui.dt * 1.5) {
                self.play.menu = None;
            }
            ui.mute = inside;
        }
        let right = self.stall.taken();
        hud::signs(ui, &self.play, back, asks);
        if self.set.figures {
            hud::figures(ui, &self.play, self.fps, self.frame_us);
        }
        hud::card(ui, &self.play, right);
        hud::belt(ui, &mut self.play, right);
        hud::hints(ui, &self.play, &mut self.set, right);
        hud::signpost(ui, &mut self.play, &mut self.rules, asks);
        self.stall.show(ui, &mut self.play, asks);
        if over && self.play.menu.is_some() {
            // Draw it again so it ends up on top. It takes no clicks this time.
            let (hit, up) = (std::mem::take(&mut ui.hit), std::mem::take(&mut ui.up));
            ui.mute = false;
            hud::menu(ui, &mut self.play, asks);
            (ui.hit, ui.up) = (hit, up);
        }
        ui.mute = covered;
    }

    fn toasts(&mut self, dt: f32) {
        for t in &mut self.toasts {
            t.age += dt;
        }
        self.toasts.retain(|t| t.age < t.life());
        let ui = &mut self.ui;
        let right = if self.title || self.pages.contains(&Page::Builder) { 0 } else { self.stall.taken() };
        let mut y = ui.c.h - 78;
        for t in self.toasts.iter().rev().take(3) {
            let a = (smooth(t.age * 8.0) * smooth((t.life() - t.age) * 4.0) * 255.0) as u32;
            let lines = font::wrap(&t.text, ui.c.w - right - 40);
            let more = (lines.len() as i32 - 1) * 10;
            let w = lines.iter().map(|l| font::width(l)).max().unwrap_or(0) + 16;
            let r = rect((ui.c.w - right - w) / 2, y - more + ((1.0 - smooth(t.age * 8.0)) * 6.0) as i32, w, 15 + more);
            ui.c.soft(r, alpha(pal::INK, a));
            ui.c.soft(r.inset(1), alpha(if t.bad { 0x7f2428 } else { 0x2c5b48 }, a));
            for (i, l) in lines.iter().enumerate() {
                ui.c.text(r.x + 8, r.y + 3 + i as i32 * 10, l, alpha(0xf6ead0, a));
            }
            y -= 18 + more;
        }
    }

    fn say(&mut self, text: String, bad: bool) {
        // Repeating oneself just refreshes the sign.
        self.toasts.retain(|t| t.text != text);
        self.toasts.push(Toast { text, age: 0.0, bad });
    }

    fn answer(&mut self, a: Ask) {
        match a {
            Ask::Say(s) => self.say(s, false),
            Ask::Nope(s) => {
                self.say(s, true);
                self.ui.sounds.push(Sfx::Nope);
            }
            Ask::Sound(s) => self.ui.sounds.push(s),
            Ask::Hum(s) => self.hum = Some(s),
            Ask::Open(p) => self.open(p),
            Ask::Menu => self.open(Page::Pause),
            Ask::Back => {
                match self.pages.pop() {
                    Some(Page::Workshop) => self.write_down(),
                    Some(Page::Builder) => self.try_place(),
                    _ => {}
                }
                self.ui.focus = 0;
                self.ui.sounds.push(Sfx::Close);
            }
            Ask::Go(g) => {
                if self.wipe.is_none() {
                    self.ui.focus = 0;
                    self.play.relax();
                    self.wipe = Some((0.0, Some(g)));
                }
            }
            Ask::Keep(mut c) => {
                c.name = self.free_name("keepsakes", KEEP, &c.name);
                let ok = self.store.write(&format!("keepsakes/{}.{KEEP}", c.name), &c.bytes());
                let note = if ok { format!("Kept: {}. It's on the last shelf", c.name) } else { "Kept until you quit".to_string() };
                self.say(note, false);
                self.ui.sounds.push(Sfx::Save);
                self.stall.keeps.insert(0, Arc::new(c));
            }
            Ask::Bin(name) => self.open(Page::Bin { name, what: Rubbish::Keepsake }),
            Ask::Scrap { name, what } => {
                self.pages.pop();
                match what {
                    Rubbish::Scene => {
                        self.store.remove(&format!("scenes/{name}.{SCENE}"));
                        self.cards.retain(|c| c.name != name);
                    }
                    Rubbish::Keepsake => {
                        self.store.remove(&format!("keepsakes/{name}.{KEEP}"));
                        self.stall.keeps.retain(|k| k.name != name || !k.from.is_empty());
                        if matches!(&self.play.pick, Some(Pick::Clip(c)) if c.name == name) {
                            self.play.choose(None);
                        }
                    }
                    Rubbish::Mod => self.scrap_mod(&name),
                    Rubbish::Place => self.scrap_place(&name),
                }
                self.ui.sounds.push(Sfx::Erase);
            }
            Ask::Mods(c) => self.chore(c),
            Ask::Save(name) => {
                let name = store::file_name(&name);
                if self.write_scene(&format!("scenes/{name}.{SCENE}")) {
                    self.say(format!("Saved as {name}"), false);
                    self.ui.sounds.push(Sfx::Save);
                    self.read_cards();
                } else {
                    self.answer(Ask::Nope("Could not write the file".into()));
                }
            }
            Ask::Hints => {
                self.play.did = 0;
                self.ui.sounds.push(Sfx::Save);
            }
        }
    }

    fn open(&mut self, p: Page) {
        self.play.relax();
        self.play.menu = None;
        self.ui.focus = 0;
        self.ui.sounds.push(Sfx::Open);
        // What has been read by now would only be in the way.
        for t in self.toasts.iter_mut().filter(|t| t.age > 0.0) {
            t.age = t.age.max(t.life() - 0.25);
        }
        if p == Page::Scenes {
            self.read_cards();
            self.scroll = 0;
            let place = self.play.g.map.title();
            self.name = self.free_name("scenes", SCENE, &place);
        } else if p == Page::Maps {
            self.scroll = 0;
        } else if p == Page::Workshop {
            self.pages.retain(|p| *p != Page::Workshop);
        } else if p == Page::Plot {
            self.plot.name.clear();
            self.plot.seed = (now_us() as u64 % 99_991) as u32 + 1;
            (self.ui.focus, self.ui.caret) = (plot::NAME, 0);
        }
        self.pages.push(p);
    }

    /// `name`, or `name 2`, `name 3`... whichever isn't taken yet.
    fn free_name(&self, sub: &str, ext: &str, name: &str) -> String {
        let name = store::file_name(name);
        let list = self.store.list(sub, ext);
        let taken = |n: &str| list.iter().any(|e| e.name.eq_ignore_ascii_case(n)) || (ext == KEEP && self.stall.keeps.iter().any(|k| k.name == n));
        if !taken(&name) {
            return name;
        }
        (2..).map(|i| format!("{name} {i}")).find(|n| !taken(n)).unwrap_or(name)
    }

    // ---- scenes -------------------------------------------------------------------------

    fn write_scene(&mut self, file: &str) -> bool {
        let p = &mut self.play;
        let data = p.g.save(p.map, p.at, p.half().y * 2.0);
        self.store.write(file, &store::with_picture(data, &p.snapshot()))
    }

    /// The same as leaving, but without anybody noticing: a power cut costs a minute at most.
    fn autosave(&mut self) {
        self.unsaved = 0.0;
        let p = &mut self.play;
        if p.g.ids().next().is_some() {
            let data = p.g.save(p.map, p.at, p.half().y * 2.0);
            self.store.write_later(LAST, data);
            self.resume = true;
        }
    }

    /// Keep what is on the screen as a picture.
    fn photograph(&mut self, px: &[u32], w: usize, h: usize) {
        let name = self.free_name("pictures", "png", self.play.g.map.name);
        let ok = self.store.write(&format!("pictures/{name}.png"), &crate::gfx::png::encode(w, h, px));
        self.answer(if ok { Ask::Say(format!("Picture saved: {name}")) } else { Ask::Nope("Could not write the file".into()) });
        if ok {
            self.ui.sounds.push(Sfx::Save);
        }
    }

    fn read_cards(&mut self) {
        let list = self.store.list("scenes", SCENE);
        self.cards = list
            .into_iter()
            .take(120)
            .filter_map(|e| {
                let d = self.store.read(&format!("scenes/{}.{SCENE}", e.name))?;
                let (map, ..) = Game::peek(&d)?;
                let pic = store::picture_in(&d).filter(|p| (p.w, p.h) == play::CARD);
                Some(Card { name: e.name, when: e.when, pic, map })
            })
            .collect();
    }

    /// Keep the current world for the next visit.
    fn remember(&mut self) {
        if !self.title && self.play.g.ids().next().is_some() {
            self.resume = self.write_scene(LAST) || self.resume;
        }
    }

    fn keep_settings(&mut self) {
        self.store.write("settings.txt", self.set.write().as_bytes());
        self.kept = self.set.clone();
    }

    fn load(&mut self, file: &str) -> bool {
        let Some((g, map, at, tall)) = self.store.read(file).and_then(|d| Game::load(&d)) else {
            self.answer(Ask::Nope("That file can't be read".into()));
            return false;
        };
        let lost = g.lost;
        let mut p = Play::with(g, map);
        p.at = at;
        p.tall = tall.clamp(60.0, 1100.0);
        self.enter(p);
        self.missing(lost);
        true
    }

    /// Tell the player why a saved world has gaps.
    fn missing(&mut self, lost: u32) {
        match lost {
            0 => {}
            1 => self.say("Something is missing here. Its mod is gone, or off".into(), true),
            n => self.say(format!("{n} things are missing here. Their mod is gone, or off"), true),
        }
    }

    fn enter(&mut self, mut p: Play) {
        p.did = self.play.did;
        if !self.title {
            p.last = self.play.last.clone();
        }
        self.play = p;
        self.unsaved = 0.0;
        self.title = false;
        self.pages.clear();
        self.rules = false;
        self.age = 0.0;
        if let Some(i) = self.hand.take().and_then(|k| catalog::find(&k)) {
            self.play.choose(Some(Pick::Item(i)));
        }
    }

    pub fn travel(&mut self, g: Go) {
        if self.building() {
            // Everybody shall find the place the way it was left.
            self.write_down();
            self.reload();
        }
        match g {
            Go::Build(i) => {
                self.remember();
                self.enter(Play::visit(i, 1));
                self.pages.push(Page::Builder);
            }
            Go::Map(i) => {
                self.remember();
                self.enter(Play::visit(i, 1));
            }
            Go::Wild(i, number) => {
                self.remember();
                self.enter(Play::visit(i, number));
                self.answer(Ask::Say(format!("{}, seed {number}", self.play.g.map.name)));
            }
            Go::Scene(name) => {
                self.remember();
                self.load(&format!("scenes/{name}.{SCENE}"));
            }
            Go::Resume => {
                self.load(LAST);
            }
            Go::Quick => {
                self.load(QUICK);
            }
            Go::Title => {
                self.remember();
                self.play = play::party();
                self.title = true;
                self.pages.clear();
                self.age = 0.0;
            }
            Go::Quit => self.quit = true,
        }
    }

    /// Fade through dark while the world changes behind it.
    fn curtain(&mut self, dt: f32) {
        let Some((t, go)) = &mut self.wipe else { return };
        *t += dt * 2.4;
        let k = 1.0 - (*t * 2.0 - 1.0).abs();
        if *t >= 0.5 && go.is_some() {
            let g = go.take().unwrap_or(Go::Title);
            *t = 0.5;
            self.travel(g);
        } else if *t >= 1.0 {
            self.wipe = None;
            return;
        }
        let k = if self.quit { 1.0 } else { clamp01(k * 1.15) };
        let c = &mut self.ui.c;
        for y in 0..c.h {
            for x in 0..c.w {
                // Falls like a curtain of leaves: lower rows come later.
                let late = y as f32 / c.h as f32 * 0.35;
                if bayer(x, y) < k * 1.35 - late {
                    c.px[(y * c.w + x) as usize] = INK;
                }
            }
        }
    }

    // ---- sound --------------------------------------------------------------------------

    fn hear(&mut self, still: bool) {
        let p = &mut self.play;
        let (at, half) = (p.at, p.half());
        // Seen from far away, things sound further away too.
        let near = (300.0 / half.y.max(1.0)).clamp(0.35, 1.0).sqrt();
        let place = |q: V2| {
            let d = q - at;
            let far = (d.x.abs() / half.x).max(d.y.abs() / half.y);
            let vol = near / (1.0 + ((far - 0.7).max(0.0) * 1.5).powi(2));
            (vol, (d.x / half.x).clamp(-1.4, 1.4) / 1.4, 1.0 / (1.0 + (far - 1.0).max(0.0)))
        };
        let quiet = still || p.paused;
        let Ok(mut d) = self.desk.lock() else { return };
        if d.shots.len() > 90 {
            d.shots.clear();
        }
        for n in p.g.noises.drain(..) {
            let (v, pan, clear) = place(n.p);
            if v * n.vol > 0.012 {
                d.shots.push(Shot { s: n.s, pan, vol: v * n.vol, pitch: n.pitch, clear });
            }
        }
        self.ui.sounds.dedup();
        for s in self.ui.sounds.drain(..) {
            let vol = if s == Sfx::Hover { 0.16 } else { 0.5 };
            d.shots.push(Shot { s, pan: 0.0, vol, pitch: 1.0, clear: 1.0 });
        }
        d.holds.clear();
        d.gramophone = None;
        if !quiet {
            for h in &p.g.hums {
                let (v, pan, _) = place(h.p);
                if v * h.vol > 0.012 {
                    d.holds.push(Hold { key: h.key, s: h.s, pan, vol: v * h.vol, pitch: h.pitch });
                }
            }
            let horn = p.g.ids().filter(|&i| matches!(p.g.objs[i as usize].act(), Act::Horn) && p.g.objs[i as usize].live());
            d.gramophone = horn.map(|i| place(p.g.phys.bodies[i as usize].pos)).map(|(v, pan, _)| (v, pan)).max_by(|a, b| a.0.total_cmp(&b.0));
        }
        if let Some(s) = self.hum {
            d.holds.push(Hold { key: u32::MAX - 1, s, pan: 0.0, vol: 0.4, pitch: 1.0 });
        }
        d.holds.push(Hold { key: u32::MAX, s: p.g.map.ambience, pan: 0.0, vol: if still { 0.1 } else { 0.28 }, pitch: 1.0 });
        (d.master, d.effects, d.music) = (self.set.master, self.set.effects, self.set.music);
        // The gramophone gets the floor to itself.
        if d.gramophone.is_some_and(|g| g.0 > 0.25) {
            d.music *= 0.25;
        }
        d.tune = if self.title {
            Some(Tune::Patchwork)
        } else {
            match self.set.tune {
                0 => Some(Tune::HollowHours),
                1 => Some(Tune::Juice),
                _ => None,
            }
        };
        d.speed = if p.slow && !p.paused { 0.25 } else { 1.0 };
        d.room = p.g.map.room;
        d.muffle = if still { 0.6 } else { 0.0 };
        d.commit();
    }

    // ---- pointer ------------------------------------------------------------------------

    pub fn pointer(&self) -> Pointer {
        if self.pages.last() == Some(&Page::Builder) && !self.ui.over {
            return self.shop.as_ref().map_or(Pointer::Arrow, |s| s.pointer());
        }
        if !self.pages.is_empty() || self.ui.over {
            return Pointer::Arrow;
        }
        if self.play.g.grab.is_some() {
            return Pointer::Fist;
        }
        if self.play.tool != Tool::Hand {
            let t = play::BELT.iter().find(|t| t.tool == self.play.tool);
            return t.map_or(Pointer::Arrow, |t| Pointer::With(t.icon));
        }
        if self.play.hover.is_some() {
            Pointer::Open
        } else {
            Pointer::Arrow
        }
    }
}

/// Draw a pointer. Also returns the pixel that points.
pub fn pointer_art(p: Pointer) -> (Sprite, (i32, i32)) {
    match p {
        Pointer::Arrow => (art(Icon::Arrow).clone(), (0, 0)),
        Pointer::Open => (art(Icon::Hand).clone(), (6, 6)),
        Pointer::Fist => (art(Icon::Fist).clone(), (6, 5)),
        Pointer::With(i) => {
            let (a, b) = (art(Icon::Arrow), art(i));
            let mut s = Sprite::new(9 + b.w, 10 + b.h);
            for (src, ox, oy) in [(b, 9, 10), (a, 0, 0)] {
                for y in 0..src.h {
                    for x in 0..src.w {
                        if src.get(x, y) != 0 {
                            s.put(ox + x, oy + y, src.get(x, y), Mat::Wood);
                        }
                    }
                }
            }
            (s, (0, 0))
        }
    }
}
