//! A mod for tests. It has an item for every way a rule can begin, for everything one can do and
//! for every condition, and a bit of everything else.

use super::rules::{ACTIONS, EVENTS, TESTS};
use super::*;
use crate::math::Rng;
use std::cell::RefCell;
use std::rc::{Rc, Weak};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{RwLock, RwLockReadGuard, RwLockWriteGuard};

static GATE: RwLock<()> = RwLock::new(());
static IN: AtomicBool = AtomicBool::new(false);

/// The game has the test mods in it for as long as somebody holds on to this.
pub fn lab() -> RwLockReadGuard<'static, ()> {
    loop {
        let g = GATE.read().unwrap_or_else(PoisonError::into_inner);
        if IN.load(Ordering::Acquire) {
            return g;
        }
        drop(g);
        let _alone = GATE.write().unwrap_or_else(PoisonError::into_inner);
        if !IN.load(Ordering::Acquire) {
            let mut all = mods();
            install(&mut all);
            for m in &all {
                assert!(m.problems.is_empty(), "{}: {:#?}", m.id, m.problems);
            }
            IN.store(true, Ordering::Release);
        }
    }
}

/// For a test that puts other mods into the game: nobody else is using any.
pub fn alone() -> RwLockWriteGuard<'static, ()> {
    let g = GATE.write().unwrap_or_else(PoisonError::into_inner);
    IN.store(false, Ordering::Release);
    g
}

type Quiet = RwLockReadGuard<'static, ()>;

/// Whatever mods there are now stay for as long as somebody holds on to this. One test can have as
/// many of them as it likes.
pub fn quiet() -> Rc<Quiet> {
    thread_local!(static MINE: RefCell<Weak<Quiet>> = const { RefCell::new(Weak::new()) });
    MINE.with(|m| {
        if let Some(g) = m.borrow().upgrade() {
            return g;
        }
        let g = Rc::new(GATE.read().unwrap_or_else(PoisonError::into_inner));
        *m.borrow_mut() = Rc::downgrade(&g);
        g
    })
}

pub fn mods() -> Vec<Mod> {
    let mut m = Mod::new("Lab", &text());
    m.put("dot.png", dot(24, 16));
    m.put("tree.png", dot(60, 90));
    vec![m, Mod::new("annex", "name = Annex\n[item cube]\nname = Another Cube\nlike = lab/cube\nsize = 200%\n[item lever]\nlike = lever\nname = Loud Lever\nwhen switched on: say \"Clack\"\n")]
}

/// A little picture file.
pub fn dot(w: usize, h: usize) -> Vec<u8> {
    crate::gfx::png::encode(w, h, &vec![0xffd9_413f; w * h])
}

pub const CUBE: &str = "|RRRRRRRRRRRRRRRR|\n|RrrrrrrrrrrrrrrR|\n|RrrrrrrrrrrrrrrR|\n|RrryyrrrrrryyrrR|\n|RrryyrrrrrryyrrR|\n|RrrrrrrrrrrrrrrR|\n|RrrrrrrrrrrrrrrR|\n|RrrrrrrrrrrrrrrR|\n|RrrrrrrrrrrrrrrR|\n|RrryrrrrrrrryrrR|\n|RrryyrrrrrryyrrR|\n|RrrryyyyyyyyrrrR|\n|RrrrrrrrrrrrrrrR|\n|RrrrrrrrrrrrrrrR|\n|RrrrrrrrrrrrrrrR|\n|RRRRRRRRRRRRRRRR|\n";

pub fn text() -> String {
    let mut t = String::from("name = Lab\nauthor = Nobody\nabout = Only for tests.\n\n");
    for (i, (e, _)) in EVENTS.iter().enumerate() {
        t += &format!("[item ev{i}]\nweight = 8\ngrip = 8 8\nnumber n = 0\n{CUBE}{e}: add n 1, say \"now\"\n\n");
    }
    for (i, (a, _)) in ACTIONS.iter().enumerate() {
        t += &format!("[item do{i}]\nweight = 8\ngrip = 8 8\nnumber n = 0\nnumber count = 5\n{CUBE}when used: {a}, add n 1\n\n");
    }
    for (i, (c, _)) in TESTS.iter().enumerate() {
        t += &format!("[item if{i}]\nweight = 8\ngrip = 8 8\nnumber n = 0\nnumber count = 2\n{CUBE}every 0.1 seconds: {c}, add n 1\n\n");
    }
    t + &include_str!("lab.txt").replace("| cube |\n", CUBE).replace("| cube |\r\n", CUBE)
}

/// What somebody might write who has never read how it goes, or who wants to break something. Every
/// other one is a whole mod with some damage.
pub fn nonsense(seed: u64) -> String {
    let text = text();
    let lines: Vec<&str> = text.lines().collect();
    let mut r = Rng::new(seed);
    if seed % 2 == 1 {
        let mut new: Vec<String> = lines.iter().map(|l| l.to_string()).collect();
        for _ in 0..r.below(56) + 5 {
            let at = r.below(new.len());
            match r.below(12) {
                0 => {
                    new.remove(at);
                }
                1 => new.insert(at, lines[r.below(lines.len())].to_string()),
                2 => new[at] = String::new(),
                _ => new[at] = damage(&new[at], &lines, &mut r, 1),
            }
        }
        return new.join("\n");
    }
    let new: Vec<String> = (0..r.below(120) + 5).map(|_| damage(lines[r.below(lines.len())], &lines, &mut r, 0)).collect();
    new.join("\n")
}

fn damage(line: &str, lines: &[&str], r: &mut Rng, least: usize) -> String {
    let mut l = line.to_string();
    for _ in 0..least + r.below(4) {
        let mut c: Vec<char> = l.chars().collect();
        let at = r.below(c.len() + 1);
        match r.below(8) {
            0 if at < c.len() => {
                c.remove(at);
            }
            1 => c.insert(at, ['|', '[', ']', '=', ':', '"', '#', ',', '-', '9', '.', '\u{df}', '\u{202e}', ' '][r.below(14)]),
            2 => c.extend("99999999999999999999".chars()),
            3 => c.truncate(at),
            4 => c.extend(lines[r.below(lines.len())].chars()),
            5 => c = c.iter().map(|c| if c.is_ascii_digit() { (b'0' + r.below(10) as u8) as char } else { *c }).collect(),
            6 => c = c.iter().map(|c| if c.is_ascii_digit() { '-' } else { *c }).collect(),
            _ => {}
        }
        l = c.into_iter().collect();
    }
    l
}
